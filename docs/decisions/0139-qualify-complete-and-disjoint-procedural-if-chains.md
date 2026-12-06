---
id: qualify-complete-and-disjoint-procedural-if-chains
title: Qualify only complete and disjoint procedural if chains
answers:
  - "how does ANVIL prove procedural if conditions are disjoint"
  - "which tools accept unique if, priority if and unique0 if"
date: 2026-12-06
status: accepted
tags: [emission, qualifiers, if-chain, downstream]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.7k.1), src/emit/sv.rs and src/ir/casez_mux_if_emit.rs
reverify: 'cargo test --lib if_chain_qualifiers_require_disjoint_conditions'
---

# 0139 — Qualify only complete and disjoint procedural if chains

## Context

[Decision 0044](0044-capability-breadth-unique-priority-case-qualifiers.md)
identified the procedural `CaseMux` and `CasezMux` projections as follow-up
surfaces. Their existing final `else` assignment supplies the result when
no explicit condition is true.

## Decision

The default `if_chain_qualifier` is `none`. When asked to emit `unique`,
`priority`, or `unique0`, qualify only a retained procedural chain whose
explicit conditions are pairwise disjoint. Each plain label fits the
selector width. For masked conditions, every pair must disagree on a bit
both conditions check. That conflict also rules out two simultaneously true
conditions when other selector bits are X or Z. Keep the existing plain
chain for overlapping conditions and retain its first-match behavior.

The qualifier changes only the first keyword. Its operands, assignments,
and final `else` stay the same. The same selection drives introspection
counts. Constant-selector folds emit neither a chain nor a qualifier.

The legacy masked projection can differ from native `casez` on selectors
with cared-about Z bits. Its first-match parity repair is tracked in
`CAPABILITY-BREADTH-EXPANSION.10`. The qualifier applies to the conditions
that the procedural chain emits today.

## Consequences

Verilator 5.054 lint and Yosys 0.68+post synthesis accepted all three raw
qualified forms in a two-condition reference with a final `else`. Icarus
Verilog 13.0 accepted the plain reference and rejected each raw qualifier
at the first `if`. The focused tool plan uses Verilator and both Yosys
plans for qualified sources and records the Icarus column as skipped.
The unqualified control keeps the Icarus column. The plan is owned by
`CAPABILITY-BREADTH-EXPANSION.7k.2`.
