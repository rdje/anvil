---
id: flat-lane-motif-metrics
title: A flat run reports its own FSM / memory / packed-aggregate motifs — and `fsms_merged` is not a presence count
answers:
  - "how do I tell whether a generated module contains an FSM"
  - "how do I tell whether a generated module contains a memory"
  - "how do I tell whether a module used a packed aggregate interface"
  - "why does --introspect report no FSM metric on a single-module run"
  - "why is there no design_metrics section in my introspection document"
  - "what is num_fsms"
  - "what is num_memories"
  - "what is num_packed_aggregate_groups"
  - "what is the difference between num_fsms and num_fsm_modules"
  - "why is fsms_merged zero when my module has an FSM"
  - "why does fsm_prob=1.0 with memory_prob=1.0 build no FSM"
  - "why does aggregate_array_prob not raise the array-packed count"
  - "which introspection schema added the motif presence metrics"
date: 2026-08-15
status: current
tags: [introspection, metrics, fsm, memory, aggregate, schema, gotcha, queryability, coverage]
evidence: src/metrics.rs (Metrics::num_fsms / num_mealy_fsms / num_memories / num_packed_aggregate_groups / num_array_packed_aggregate_groups; the private motif_counts helper both compute and compute_design read; the motif_counts_agree_with_design_module_counts_for_* proofs); src/introspect/mod.rs (SCHEMA_VERSION); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.2 + the per-bump changelog); book/src/knobs.md "Per-module and per-design motif metrics are different questions"; book/src/api-introspection.md "Motif presence is on module_metrics"; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md (the .16 leaf); docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (the .5a measurement that found it)
reverify: 'cargo run --quiet -- --seed 3 --count 1 --fsm-prob 1.0 --introspect > .cache/scratch/km-fsm.json && python3 -c "import json;m=json.load(open(\".cache/scratch/km-fsm.json\"))[\"introspection\"][\"module_metrics\"];assert m[\"num_fsms\"]>0, m[\"num_fsms\"];assert m[\"fsms_merged\"]==0;print(\"num_fsms\",m[\"num_fsms\"],\"fsms_merged\",m[\"fsms_merged\"])"'
---

# The metric you want is per-**module**; the one that used to exist is per-**design**

ANVIL counts the three richer motifs at two levels, and they answer different
questions:

| level | struct | field | question |
| --- | --- | --- | --- |
| per-module | `Metrics` | `num_fsms`, `num_mealy_fsms`, `num_memories`, `num_packed_aggregate_groups`, `num_array_packed_aggregate_groups` | how many does **this module** carry? |
| per-design | `DesignMetrics` | `num_fsm_modules`, `num_mealy_fsm_modules`, `num_memory_modules`, `num_packed_aggregate_modules`, `num_array_packed_aggregate_modules` | how many **modules** carry at least one? |

Until introspection schema `1.29` only the per-design half existed. That left a
real hole in the **default** lane: a non-hierarchical run produces a `Module`,
not a `Design`, so its introspection document carries **no `design_metrics`
section at all**. A flat `--fsm-prob 1.0` run emitted a genuine FSM and
`--introspect` named no metric for it — measured at
`CAPABILITY-BREADTH-EXPANSION.5a` (`2026-08-14`).

```bash
cargo run --quiet -- --seed 3 --count 1 --fsm-prob 1.0 --introspect
#   "num_fsms": 1, "num_mealy_fsms": 0, ...
cargo run --quiet -- --seed 3 --count 1 --aggregate-prob 1.0 --introspect
#   "num_packed_aggregate_groups": 2      <- both interface sides projected
```

## `fsms_merged` is a dedup statistic, and it terminates your search

`Metrics` has exactly one other `fsm`-shaped field, and it is not the one you
want: **`fsms_merged` counts duplicate FSM blocks the state-sharing pass merged
*away***. It reads `0` on a module carrying a perfectly real FSM.

This is why the gap survived so long — a grep for `fsm` over the struct returns
a hit, the hit returns a plausible number, and the fact is still absent. **A
field that matches your search and answers a different question is worse than no
field**, because it stops you looking.

## The aggregate counts are SIDES, not a presence bit

A module carries at most one `AggregateLayout`, whose `inputs` and `outputs`
groups are *independently* optional. So `num_packed_aggregate_groups` is `0`,
`1` or `2` and tells you *which half* of the interface was projected —
information the per-design field cannot express.
`num_array_packed_aggregate_groups` is then `0` or the whole side count, because
`kind` (`StructPacked` vs `ArrayPacked`) belongs to the layout rather than the
side.

## Two knob interactions that will make you think a motif is broken

Both are generator facts, not defects, and both silently produce a zero:

- **`memory_prob` rolls before `fsm_prob` and returns early on a hit.** So
  `--memory-prob 1.0 --fsm-prob 1.0` builds memories and **no FSM at all**. Use
  a fractional `memory_prob` to see both in one run.
- **`ArrayPacked` needs a uniform-width group.** So `--aggregate-array-prob 1.0`
  at the default mixed widths yields `num_array_packed_aggregate_groups == 0`.
  Set `--min-width == --max-width`.

Both cost a real test its meaning: the first version of the cross-level
consistency proof raised every motif knob at once, built zero FSMs, and compared
`0 == 0` on the FSM leg. `scripts/negative_control.sh` caught it by zeroing
`num_fsm_modules` and observing the proof stay **silent**. Each leg now
configures the motif it tests and asserts its own non-vacuity — see
[[negative-control-carrier]] and the `feedback_full_factorization` note below.

## The two levels cannot disagree

They are two facts, not two copies, so this is **not** a `docs/decisions/0033`
shadow — that rule requires *derivable ∧ growth-coupled ∧ **silent***, and both
levels are recomputed from the IR on every run, so neither can go stale.

What *would* have been a duplicated mechanism is the predicate. Both levels read
presence through one private `metrics::motif_counts(&Module)` helper —
`compute` copies its counts, `compute_design` tests them for non-zero — and the
`motif_counts_agree_with_design_module_counts_for_*` proofs assert each
`num_*_modules` equals the number of modules whose per-module count is non-zero,
on all five legs, each negative-controlled.

Related: [[fsm-mealy-outputs]] · [[introspection-schema-bump-classification]]
