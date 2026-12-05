# Unique and priority case qualifiers

- bank: `anvil-case-qualifier-gate-r1`
- claim: Both qualifiers coexist with the other case-mux projections and pass downstream acceptance on the supported paths.
- owning_leaf: `CAPABILITY-BREADTH-EXPANSION.4b.2b`
- commit: `955e387`
- date: `2026-08-01`
- command: `cargo run --release --bin tool_matrix -- --case-qualifier-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-case-qualifier-gate-r1`
- report_sha256: `6ea6468dd258642b40fdb2fadc9bb61ca04c3c9cb95a957f85207b31f95f9752`
- coverage_gaps: `[]`

## Observed result

The seed-zero run emitted 173 `unique` and 186 `priority` statements
across 52 modules, covering both selector kinds and all three construction
strategies. It observed a qualifier beside an if-chain on separate gates.
All 52 passed Verilator and both Yosys plans. Icarus compiled the 28
non-unique modules. The gate recorded an accepting no-op for the 24
unique modules.

The run preceded its banking commit. The saved report named parent
`c1cc6a1ff1f9`. The revision above contains the newly added gate and
is the revision to use for a fresh run.
