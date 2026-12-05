# Slice sources with an existing reader

- bank: `anvil-slice-read-source-gate-r1`
- claim: The slice-source selector chooses a source another gate reads and retains downstream acceptance.
- owning_leaf: `UNUSED-BITS-OF-SIGNAL.2b`
- commit: `a54c6d7c5a9f`
- date: `2026-11-06`
- command: `cargo run --release --bin tool_matrix -- --slice-read-source-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-slice-read-source-gate-r1`
- report_sha256: `531f6fd33ebb977ea7d6acc5eb3fcd82f612c4222f49007d02a38d0a60f564e8`
- coverage_gaps: `[]`

## Observed result

Four combinational modules per construction strategy at seed zero used
`slice_read_source_prob` at `1.0`. The `saw_slice_read_source` fact fired.
All 12 modules passed Verilator, both Yosys plans and Icarus compile
without warnings.
