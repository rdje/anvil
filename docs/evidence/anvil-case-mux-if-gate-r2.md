# Case-mux priority chains

- bank: `anvil-case-mux-if-gate-r2`
- claim: Generated priority chains over case muxes fire and pass downstream acceptance.
- owning_leaf: `EVIDENCE-BANK-DURABILITY.5`
- commit: `45cb334010b8`
- date: `2026-07-30`
- command: `cargo run --release --bin tool_matrix -- --case-mux-if-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-case-mux-if-gate-r2`
- report_sha256: `d789b736203df27cb2807728dd1a3de03a25056528caca755da277bf061137cf`
- coverage_gaps: `[]`

## Observed result

The seed-zero sweep generated four modules for each of the three
construction strategies. The `saw_case_mux_if_emit` fact fired. All 12
modules passed Verilator, both Yosys synthesis plans and Icarus compile.
This run supports the [case-mux projection](../decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md).
