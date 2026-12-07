---
id: casez-mux-if-emit
title: CasezMux uses a native casez decoder before its procedural data chain
answers:
  - "how do I turn on casez_mux_if_emit_prob"
  - "which gates become a CasezMux if chain"
  - "why does the projected CasezMux still emit a casez decoder"
  - "why did the wildcard chain previously use masked equality"
  - "what happens when the selector contains X or Z"
  - "what is num_emitted_casez_mux_if_chains"
  - "what does tool_matrix --casez-mux-if-gate prove"
  - "how is the CasezMux if chain tested in four-state simulation"
date: 2026-06-23
status: current
tags: [structured-emission, if-else-if, casez-mux, always-comb, four-state, emission, downstream, matrix-gate, introspection]
evidence: src/ir/casez_mux_if_emit.rs (annotate_casez_mux_if_gates); src/emit/sv.rs (GateOp::CasezMux decoder); src/metrics.rs (num_emitted_casez_mux_if_chains); src/matrix_scenarios.rs (casez_mux_if_focus_config); src/matrix_runner.rs (emitted_casez_mux_if, saw_casez_mux_if_emit); tests/diff_sim.rs (casez_if_projection_matches_all_four_state_vectors); docs/decisions/0140-preserve-four-state-casezmux-selection.md; book/src/structured-emission.md (The ninth surface)
reverify: 'mkdir -p .cache/scratch && out=$(mktemp -d .cache/scratch/casez-priority.XXXXXX) && TMPDIR="$PWD/$out" ./target/release/anvil --seed 0 --min-inputs 2 --max-inputs 2 --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 --max-depth 4 --flop-prob 0 --case-mux-prob 0 --casez-mux-prob 1 --casez-mux-if-emit-prob 1 > "$out/mod_0_0000.sv" && rg -Fq "casez (" "$out/mod_0_0000.sv" && rg -Fq "else if (__anvil_casez_arm_" "$out/mod_0_0000.sv" && TMPDIR="$PWD/$out" iverilog -g2012 -o "$out/module.vvp" "$out/mod_0_0000.sv"'
---

# CasezMux decoder and priority chain

Set `--casez-mux-if-emit-prob` or `casez_mux_if_emit_prob` in a JSON config.
The probability defaults to `0.0`, which keeps the direct `casez` rendering.
The pass rolls once per eligible dynamic `CasezMux`, excludes sibling-marked
nodes, and skips constant selectors and modules with width parameters.
The annotation leaves the flat IR and its identity unchanged.

The projected block tests the original patterns in a native `casez`
decoder. It writes the first matching arm's positive ordinal or zero for
the default. The `if`/`else if` chain compares that ordinal and assigns
the corresponding data to the gate's existing variable. An optional
`if_chain_qualifier` applies to the ordinal comparisons. The decoder
retains first-match priority when a selector's `Z` makes several patterns
eligible. An `X` in a `?` position matches that pattern bit. An `X` in a
position with a binary label fails that arm.

The original masked-equality rendering shipped under decision `0029`.
A `Z` in a cared-about selector bit can make that equality unknown.
Decision `0140` replaced those comparisons with the native decoder.
The maintained Icarus regression compares native and projected outputs
for all 65,536 four-state vectors over the two four-bit inputs. Build the
release `anvil` and have Icarus on PATH for the compact example above.

`num_emitted_casez_mux_if_chains` counts retained projections. It was
introduced in introspection schema `1.17`. The `--casez-mux-if-gate` recipe
uses `casez_mux_prob = 0.9` and disables the earlier `comb_mux_prob` and
`case_mux_prob` choices. The gate checks a retained chain accepted by
Verilator and the selected Yosys plan or plans. Add `--yosys-mode both
--iverilog-compile` to run the four downstream checks used in the original
`anvil-casez-mux-if-gate-r1` bank.

See [[preserve-four-state-casezmux-selection]] for current selection semantics,
[[structured-emission-ninth-surface-casez-mux-masked-priority-chain]] for the
original experiment, and [[case-mux-if-emit]] for the plain equality form.
