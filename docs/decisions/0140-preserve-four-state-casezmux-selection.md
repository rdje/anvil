---
id: preserve-four-state-casezmux-selection
title: Preserve four-state CasezMux selection before the if chain
answers:
  - "how does a projected CasezMux handle Z in its selector"
  - "why does a CasezMux if chain contain a casez decoder"
date: 2026-12-06
status: accepted
tags: [emission, casez, four-state, qualifiers]
evidence: docs/tasks/CAPABILITY-BREADTH-EXPANSION.md (.10), src/emit/sv.rs and tests/fixtures/casez_if_four_state.sv
reverify: 'cargo test --test diff_sim casez_if_projection_matches_all_four_state_vectors -- --ignored'
---

# 0140 — Preserve four-state CasezMux selection before the if chain

## Context

The masked equality projection from [decision 0029](0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md)
preserved selection for binary inputs. Icarus reproduced 18,164 output
differences across 65,536 four-state input vectors in the seed-zero DUT.
A Z in a cared-about selector bit acts as a wildcard in the native `casez`
statement. The masked equality can evaluate to X and skip that arm.

## Decision

Keep the native `casez` patterns in their original order and decode the
first matching arm to an integer ordinal. Use zero for the default and
distinct positive ordinals for the arms. The existing procedural `if`
chain selects data using that ordinal and keeps the original default.

This replaces the masked predicates from decision 0029. It also supplies
the disjoint-condition proof required by
[decision 0139](0139-qualify-complete-and-disjoint-procedural-if-chains.md).
The decoder chooses one value even when raw patterns overlap. The `if`
chain compares distinct constants and ends in `else`. Its qualifier
applies to the ordinal comparisons.

## Consequences

The generator keeps its projection probability, gate markers, output
widths, and default source. The tool gate still checks actual retained
chains. The maintained Icarus regression generates both sources through
the CLI and compares every four-state vector of the two four-bit inputs.
