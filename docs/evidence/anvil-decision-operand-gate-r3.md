# Dynamic decision operands

- bank: `anvil-decision-operand-gate-r3`
- claim: Biasing decision operands toward dynamic values retains structured gates in emitted RTL that downstream tools accept.
- owning_leaf: `UNUSED-BITS-OF-SIGNAL.4a3b2`
- commit: `c82054349a03`
- date: `2026-11-06`
- command: `cargo run --release --bin tool_matrix -- --decision-operand-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-decision-operand-gate-r3`
- report_sha256: `ec9a8c8d61a8124acebca21f9402e6f60063e33767ec3c0c741fe24687a43f20`
- coverage_gaps: `[]`

## Observed result

Nine seed-zero scenarios covered the three construction strategies and
three structured motifs with `dynamic_decision_operand_prob` at `1.0`.
Their 36 modules retained structured gates without static folding. All 36
passed Verilator, both Yosys plans and Icarus compile without warnings.
