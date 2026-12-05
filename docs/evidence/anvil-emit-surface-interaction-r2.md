# Structured emission interaction with ten surfaces

- bank: `anvil-emit-surface-interaction-r2`
- claim: The nested replication-loop projection participates in the full structured-emission interaction gate.
- owning_leaf: `STRUCTURED-EMISSION-EXPANSION-2.1b.5`
- commit: `124cd7a8f208`
- date: `2026-08-27`
- command: `cargo run --release --bin tool_matrix -- --emit-surface-interaction-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-emit-surface-interaction-r2`
- report_sha256: `7b1b283e22e206da6e4cc8ef080a79db9bf89348a2d10e081e35a1cee6331fcd`
- coverage_gaps: `[]`

## Observed result

The seed-zero run found all nine widely supported projections in the
same accepted module and all ten with the 2023 `union soft` overlay.
Verilator passed all 20 modules. Both Yosys plans and Icarus compile
passed 16 modules in their applicable scenarios. This result supports
the increase from eight to nine universal surfaces.
