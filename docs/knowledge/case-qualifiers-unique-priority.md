---
id: case-qualifiers-unique-priority
title: How ANVIL emits `unique` / `priority` case qualifiers — a decoration, not a tenth emit-projection
answers:
  - "how do I make ANVIL emit a unique case statement"
  - "how do I make ANVIL emit a priority case statement"
  - "how do I turn on unique_case_prob"
  - "how do I turn on priority_case_prob"
  - "which knob adds the unique keyword to a case statement"
  - "is the case qualifier one of the structured emission surfaces"
  - "why is unique_case_prob not in the emission steering category"
  - "what is num_emitted_unique_cases"
  - "what is num_emitted_priority_cases"
  - "what does the case-qualifier-gate prove"
  - "why does the case-qualifier gate skip Icarus for unique"
  - "what does vvp.tgt sorry: Case unique/unique0 qualities are ignored mean"
  - "is it safe for ANVIL to emit a unique case"
  - "how does ANVIL know the case statement is full and parallel"
  - "why does ANVIL always emit a default arm"
date: 2026-08-01
status: current
tags: [case-qualifier, unique, priority, emission, knob, assertion, downstream, valid-by-construction, matrix-gate, introspection, gotcha]
evidence: src/ir/case_qualifier.rs (CaseQualifier + gate_qualifies + annotate_case_qualifiers + the FULL/PARALLEL property test and its firing negative controls); src/ir/types.rs (Module.case_qualifiers); src/emit/sv.rs (the qualifier prefix on the two UNPROJECTED case/casez branches); src/config.rs (unique_case_prob / priority_case_prob + the "case_qualifier" knob_group arm); src/ir/knob_id.rs (the `qualifiers` steering category); src/metrics.rs (num_emitted_unique_cases / num_emitted_priority_cases); src/bin/tool_matrix.rs (ScenarioSet::CaseQualifierSweep, --case-qualifier-gate, scenario_emits_unique_case_qualifier); docs/evidence/anvil-case-qualifier-gate-r1.md; docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md; book/src/structured-emission.md "A different kind of thing: case qualifiers"
reverify: 'set -o pipefail; cargo run --quiet --release -- --seed 7 --flop-prob 0 --comb-mux-prob 0 --case-mux-prob 0.5 --casez-mux-prob 0.5 --unique-case-prob 1 --priority-case-prob 1 --introspect | python3 -c "import json,sys; i=json.load(sys.stdin)[\"introspection\"]; m=i[\"module_metrics\"]; f=i[\"coverage_readout\"][\"knob_fire_rates\"]; counts=[(m[\"num_emitted_\"+q+\"_cases\"], f[q+\"_case_prob\"][\"attempts\"], f[q+\"_case_prob\"][\"fires\"]) for q in (\"unique\", \"priority\")]; assert counts == [(4,4,4),(3,3,3)], counts; print(counts)"'
---

# A qualifier decorates a rendering; it does not replace one

`unique_case_prob` / `priority_case_prob` (both default `0.0`) prefix an IEEE 1800-2017
§12.5.3 keyword onto the `case` / `casez` statement a dynamic-selector `CaseMux` /
`CasezMux` **already** emits. Strip the keyword and the output is byte-identical.

That one sentence explains every design choice that looks surprising:

- **It is not a tenth emit-projection.** The nine `*_emit_prob` surfaces each *replace* how
  a gate renders and compete under mutual exclusion. This one claims nothing they want.
- **Its `KnobId`s live in a `qualifiers` steering category, not `emission`.** A qualifier
  claims only the gates the projections *declined*, so the two families are
  **anti-correlated** — one `--steer emission=2.0` over both would average a self-cancelling
  mixture. (`.4a` proposed `emission`; a `tests/pipeline.rs` guard pinning
  `emission.len() == 9` caught it, and the guard was right.)
- **Its knobs deliberately do not end in `_emit_prob`.** That name shape would have routed
  them into the `structured_emission` `knob_group`, and the decision-`0032` preset drift test
  derives `--profile structured-emission-max`'s expected set from that group — silently
  conscripting the qualifiers into the preset and costing it its Icarus column.

## Why emitting an assertion is safe here

A case qualifier is an assertion about which arms can match. The emitter
always supplies the default arm. The pass establishes uniqueness before it
can select `unique`.

| property | asserted by | why it holds |
| --- | --- | --- |
| **FULL** (some `case_item` matches) | `priority` and `unique` | `emit/sv.rs` writes a `default:` arm for **every** `CaseMux`/`CasezMux` that renders as a statement, and `default` is itself a `case_item` |
| **PARALLEL** (at most one explicit arm matches) | `unique` | Explicit labels must fit the selector and be pairwise exclusive. A multi-arm `CasezMux` also requires a selector proven unable to produce Z. |

The focused tests in `src/ir/case_qualifier.rs` cover the default arm,
disjoint labels, and the selector restriction. The latter follows the
four-state proof in [decision 0141](../decisions/0141-prove-direct-case-uniqueness-over-four-state-selectors.md).

## Two operational gotchas

1. **`unique` has first choice on gates with a uniqueness proof.** A direct
   gate that has yet to receive a qualifier can still roll `priority`. The
   telemetry fires match the emitted counts for both knobs. The seed-7
   example uses both probabilities at `1.0` and reports four `unique`
   attempts and three `priority` attempts, all of which fire.
2. **Icarus is a recorded no-op for `unique`, and `first_tool_warning` would have missed
   it.** `iverilog`/`vvp` exits `0` but prints `vvp.tgt sorry: Case unique/unique0 qualities
   are ignored.` once per qualified block — which does **not** contain the substring
   `warning:`, so the shared classifier passes it by lexical accident. The gate splits the
   tool plan (a second boolean gating the Icarus column alone) instead of re-classifying a
   mechanism every other gate depends on. It is **not** the `verilator_only` reduction: that
   drops Yosys too, and Yosys is this construct's strongest evidence — **identical
   synthesized cell counts** with and without the qualifier.

## Proving it yourself

The `reverify` command checks the emitted metrics, attempts, and fires for
the seed-7 module. To check the RTL, generate the same seed with both knobs
disabled and compare the files after stripping the qualifier prefixes. The
2026-12-07 both-enabled corpus of eight modules emitted 88 `unique` and 47
`priority` statements. Each file matched its disabled counterpart after
prefix removal.

Banked: [`anvil-case-qualifier-gate-r1`](../evidence/anvil-case-qualifier-gate-r1.md) — 52
modules, 359 qualified statements, `coverage_gaps = []`, Verilator 52/0, both Yosys modes
52/0, Icarus 28/0 (exactly the non-`unique` modules).

Related: [[introspection-schema-bump-classification]] · [[doctrine-enforcement]]
