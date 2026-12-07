---
id: nested-generate-loop-emit
title: How ANVIL emits a two-level (nested) `generate for` — the `nested_generate_loop_emit_prob` replication emit-projection
answers:
  - "how do I make ANVIL emit a nested generate for loop"
  - "how do I turn on nested_generate_loop_emit_prob"
  - "how do I get ANVIL to print a generate scope inside a generate scope"
  - "which replications qualify for nested generate-loop emission"
  - "why does ANVIL factor the replication count instead of looking for a nested replication"
  - "what is num_emitted_nested_generate_loops"
  - "what does tool_matrix --nested-generate-loop-gate prove"
  - "why is the nested generate coverage fact metric-keyed rather than text-keyed"
  - "why do generate_loop_emit_prob and nested_generate_loop_emit_prob interact"
  - "why did my nested generate loop knob emit nothing"
  - "where is nested generate-loop emission implemented"
  - "does nested generate-loop emission change the emitted RTL behaviour"
date: 2026-08-27
status: current
tags: [structured-emission, generate, genvar, nested, emission, knob, downstream, valid-by-construction, rules-first, matrix-gate, introspection, metric-keyed]
evidence: src/ir/nested_generate_loop.rs (balanced_factors, nested_factors, annotate_nested_generate_loop_gates); src/config.rs (nested_generate_loop_emit_prob); src/gen/mod.rs (generate_module + generate_design rolls, run LAST of the ten); src/emit/sv.rs (nested_generate_loop_gate, render_nested_generate_loop_block, the two-level block + assign suppression); src/metrics.rs (num_emitted_nested_generate_loops); src/introspect/mod.rs (the current schema and module_metrics payload); src/matrix_plan.rs (--nested-generate-loop-gate, ScenarioSet::NestedGenerateLoopSweep); src/matrix_runner.rs (ModuleReport.emitted_nested_generate_loop, saw_nested_generate_loop_emit); book/src/structured-emission.md; docs/decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md; docs/evidence/anvil-nested-generate-loop-gate-r1.md
reverify: 'mkdir -p .cache/scratch && run=$(mktemp -d .cache/scratch/nested-loop.XXXXXXXX) && cargo run --quiet -- --seed 4 --nested-generate-loop-emit-prob 1.0 > "$run/mod_4_0000.sv" && grep -q __ngen_inner "$run/mod_4_0000.sv" && verilator --lint-only "$run/mod_4_0000.sv" && cargo run --quiet -- --seed 4 --nested-generate-loop-emit-prob 1.0 --introspect > "$run/metrics.json" && python3 -c "import json,sys; m=json.load(open(sys.argv[1]))[\"introspection\"][\"module_metrics\"]; n=m[\"num_emitted_nested_generate_loops\"]; g=m[\"num_emitted_generate_loops\"]; assert n>0 and g==0,(n,g); print(\"nested\",n,\"single\",g)" "$run/metrics.json"'
---

# `STRUCTURED-EMISSION-EXPANSION-2.1b` — the two-level (nested) `generate for` emit-projection

ANVIL's **tenth richer-structured emission surface**
(decision [`0105`](../decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md))
re-renders a selected `{K{x}}` replication as a **`for` inside a `for`** — a nested
generate region with two `genvar`s and the hierarchical block names
`<wire>__ngen[i].<wire>__ngen_inner[j]` — instead of an inline
`assign <wire> = {K{x}};`. The nesting is the part that is new downstream: a tool
that has ingested many flat generate loops has not necessarily ingested a
generate scope inside a generate scope.

- **Turn it on:** `--nested-generate-loop-emit-prob` (or `Config::nested_generate_loop_emit_prob`
  in a `--config` JSON; default `0.0` ⇒ byte-identical; validated `0.0..=1.0`).
- **What qualifies — the count is FACTORED, the source is not searched.** The
  gen-time pass `crate::ir::nested_generate_loop::annotate_nested_generate_loop_gates`
  rolls the probability per *qualifying* candidate and marks winners in
  `Module.nested_generate_loop_gates` (`BTreeSet<NodeId>`; an emitter-surface
  annotation only). A candidate is exactly
  [[generate-loop-emit]]'s candidate — reusing `generate_loop::gate_qualifies`
  rather than re-implementing it — **intersected with** *"the replication count
  `K` factors as `A·B` with `A, B ≥ 2`"*. `balanced_factors` picks the largest
  divisor `A ≤ √K` (`4 → 2·2`, `6 → 2·3`, `12 → 3·4`), fixed so one
  `(seed, knobs)` renders one canonical text. A **prime** `K` has no two-level
  rendering and is not a candidate. Phase-5 `param_env` modules are skipped.
- **Why not a replication OF a replication.** That was the pinned design and it
  was superseded **on measurement**: `{N{{M{x}}}}` is **0 of 3,789** emitted
  replications (0 of 595 in the flat lane), where a composite count covers
  **264 of 595** there — and the emitted text is the same construct either way,
  because a re-rendering surface is defined by what it *emits*, not by the IR
  shape it was recognised from. The pinned rendering also read the *innermost*
  lane, which stranded the inner wire into a `verilator -Wall` `UNUSEDSIGNAL`
  delta; the factorisation body reads the lane the loop still references, so the
  hazard stops existing rather than being guarded.
- **Rendering (`src/emit/sv.rs`):** `genvar <wire>__ngi; genvar <wire>__ngj;
  generate for (ngi < A) begin : <wire>__ngen for (ngj < B) begin :
  <wire>__ngen_inner <body>; end end endgenerate`, where `<body>` is
  `assign <wire>[ngi*B + ngj] = <x>;` for a **1-bit lane** and
  `assign <wire>[ngi*(B*LW) + ngj*LW +: LW] = <x>;` for `LW > 1` (the
  second surface's own decision-`0015` convention). The per-gate assign loop
  `continue`s past a marked gate, so the inline `{K{x}}` assign is suppressed.
- **Behaviour-preserving:** group `g = ngi*B + ngj` enumerates `[0, K)` exactly
  once, so the doubly-unrolled loop tiles `[0, K·LW)` with `K` copies of the
  lane — which is what `{K{x}}` means. A lib proof checks that tiling for every
  factorable `K < 64` and `LW < 6`; Yosys cell counts are identical ON vs OFF for
  12/12 modules and Icarus agrees 12/12 at 20,000 vectors with a firing negative
  control.
- **Earlier passes can claim the same replication.** This surface's candidate
  set is [[generate-loop-emit]]'s intersected with composite `K`. The single-level
  loop pass comes first. Function and task projections can also claim these
  gates. With default steering and both loop probabilities at `1.0`, the
  single-level pass claims the available replications first. Raise the nested
  knob on its own to see two-level loops.
- **Introspection:** `Metrics::num_emitted_nested_generate_loops`
  (`= m.nested_generate_loop_gates.len()`) surfaces in `--introspect`
  `module_metrics`. The field was introduced in schema `1.30`, and default-off reads `0`. It is a
  **separate key** from `num_emitted_generate_loops` on purpose — the two passes
  mark disjoint gate sets, so one count could not say *which* surface fired.
- **Downstream gate:** `tool_matrix --nested-generate-loop-gate`
  (`ScenarioSet::NestedGenerateLoopSweep`) forces the knob to `1.0` over comb-only
  DUTs across all three construction strategies, **leaving
  `generate_loop_emit_prob` at `0.0`** (the shared pool again), and lights
  `saw_nested_generate_loop_emit` only when the module is accepted by Verilator
  **and** a clean Yosys. Banked clean on its first run:
  [`anvil-nested-generate-loop-gate-r1`](../evidence/anvil-nested-generate-loop-gate-r1.md)
  — 3 scenarios / 12 modules / 7 emitting / 22 blocks / `coverage_gaps = []` /
  `12/0` Verilator + both Yosys modes + Icarus.
- **Detection is METRIC-KEYED, and that is forced rather than preferred.** The
  surface *does* add identifier tokens (`__ngi` / `__ngj` / `__ngen`), so a text
  scan looks workable. It is still wrong, because the fact it must not be
  confused with is its own sibling: **a nested block contains the very `generate`
  keyword the single-level surface used to be detected by.** Measured on this
  gate's own bank, **7 of 12** emitted files contain `generate` and none of them
  emitted a single-level loop — under the retired text predicate the second
  surface's `saw_generate_loop_emit` would have lit on a run where that surface
  emitted nothing. Both facts are now read off their exact metrics, which are over
  disjoint marks by construction. The general test for the next surface is not
  *"do I emit a distinctive token?"* but *"could a sibling's output contain my
  token, or mine theirs?"*

See [[generate-loop-emit]] for the single-level sibling this one shares a pool
with, [[combinational-function-emit]] for the first surface, and
`book/src/structured-emission.md` for the user-facing walk-through.

Correction dated 2026-12-07. The former description called the two loops the
only overlapping projections and pinned its check to the schema that introduced
the metric. A seed-4 comparison confirmed that functions and tasks can claim
the same replication. The command now reads the maintained metric fields.
