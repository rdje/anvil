# Structured emission interaction with nine surfaces

- bank: `anvil-emit-surface-interaction-r1`
- claim: Compatible structured emission projections co-occur within downstream-accepted modules.
- owning_leaf: `EMIT-SURFACE-INTERACTION-GATE.3`
- commit: `401d72de3425`
- date: `2026-07-30`
- command: `cargo run --release --bin tool_matrix -- --emit-surface-interaction-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-emit-surface-interaction-r1`
- report_sha256: `996fae2885e7e31e7700d65c64d120b29bff297e48c75c7790f14b929f58d386`
- coverage_gaps: `[]`

## Observed result

At seed zero, each module of the three universal scenarios used eight
surfaces. The Verilator-only 2023 scenario used nine, and the saturation
scenario used three as predicted by the pass ordering. Verilator passed
20 modules. Both Yosys plans and Icarus compile passed all 16 modules in
their applicable scenarios. The gate recorded the two full co-occurrence
facts.

The recorded revision was corrected after the run to identify the
commit containing the gate instead of the earlier derivation's parent.
