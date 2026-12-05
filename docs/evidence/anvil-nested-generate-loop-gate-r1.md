# Nested replication loops

- bank: `anvil-nested-generate-loop-gate-r1`
- claim: Generated nested replication loops fire across all three construction strategies and pass downstream acceptance.
- owning_leaf: `STRUCTURED-EMISSION-EXPANSION-2.1b.2`
- commit: `f9e9b59b234d`
- date: `2026-08-27`
- command: `cargo run --release --bin tool_matrix -- --nested-generate-loop-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-nested-generate-loop-gate-r1`
- report_sha256: `bdff31b3dd084c74d0481bc0a0771684097a52597ed8405bfec3e17e60e55442`
- coverage_gaps: `[]`

## Observed result

Four modules per strategy at seed zero passed Verilator, both Yosys
plans and Icarus compile, for 12 modules in each tool column. The
coverage fact came from the nested-loop metric, which distinguishes
nested loops from single-level loops with the same `generate` spelling.
