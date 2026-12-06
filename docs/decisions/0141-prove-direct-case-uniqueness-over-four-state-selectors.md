---
id: prove-direct-case-uniqueness-over-four-state-selectors
title: Prove direct case uniqueness over four-state selectors
answers:
  - "when can ANVIL emit unique casez on a four-state selector"
  - "can a Z selector bit cause two casez labels to match"
date: 2026-12-06
status: accepted
tags: [emission, casez, four-state, qualifiers]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.11), src/ir/case_qualifier.rs
reverify: 'cargo test --lib casez_uniqueness_requires_a_non_z_selector_and_disjoint_patterns'
---

# 0141 — Prove direct case uniqueness over four-state selectors

The proof in [decision 0044](0044-capability-breadth-unique-priority-case-qualifiers.md)
established disjoint CasezMux labels for binary selectors. The seed-zero
regression uses a selector derived from a primary-input slice.
Icarus confirms that selector `3'b0z0` matches both `3'b00?` and `3'b01?`.
A direct `unique casez` would assert that only one matches.

Roll `unique` only when the explicit labels fit the selector and are
pairwise exclusive. A multi-arm CasezMux needs a selector operation whose
result excludes Z, such as bitwise AND, and labels that disagree on a bit
both care about. Match selection stays in the original statement.
`priority` remains eligible for direct dynamic selectors without a uniqueness proof.

Use the same eligibility rule for annotation, emitted qualifiers and
metrics. A skipped `unique` attempt produces no fire. The existing
if-chain qualifier contract still uses the first-match decoder from
[decision 0140](0140-preserve-four-state-casezmux-selection.md).
