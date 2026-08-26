# anvil-nested-generate-loop-gate-r1

Evidence digest — decision [`0030`](../decisions/0030-durable-closure-evidence-citations.md).
Derived from the run's `tool_matrix_report.json` by `scripts/evidence_digest.sh`; the
corpus itself is not tracked (bulk), this digest is.

- bank: `anvil-nested-generate-loop-gate-r1`
- claim: The tenth structured-emission surface (the two-level nested `generate for`, decision 0105) fires by construction and is downstream-clean, with the coverage fact read METRIC-KEYED so the single-level sibling's `generate` keyword cannot light it.
- owning_leaf: `STRUCTURED-EMISSION-EXPANSION-2.1b.2`
- commit: `512d0b416818`
- date: `2026-08-27`
- command: `cargo run --release --bin tool_matrix -- --nested-generate-loop-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-nested-generate-loop-gate-r1`
- report_sha256: `bdff31b3dd084c74d0481bc0a0771684097a52597ed8405bfec3e17e60e55442`
- coverage_gaps: `[]` — none

## Run shape

- scenario_set: `nested-generate-loop-sweep`
- artifact_kind: `module`
- base_seed: `0`
- scenarios: `3` × `4` per scenario = **`12` units**
- yosys_mode: `both`

## Tool columns

| column | pass | fail |
| --- | --- | --- |
| Verilator | 12 | 0 |
| Yosys without-abc | 12 | 0 |
| Yosys with-abc | 12 | 0 |
| Icarus compile | 12 | 0 |
| sv2v | 0 | 0 |
| slang | 0 | 0 |

## Coverage facts lit

- `saw_case_mux`
- `saw_casez_mux`
- `saw_comb_mux_encoded`
- `saw_comb_mux_one_hot`
- `saw_comb_only_module`
- `saw_for_fold`
- `saw_nested_generate_loop_emit`
- `saw_priority_encoder`
- `saw_semantic_gate_merge`
- `saw_variable_shift`

## Re-verification

Re-run `command` above at commit `512d0b416818`. The numbers here are what a clean
re-run must reproduce; a divergence is a finding, not a stale digest.
Later commits may legitimately produce different numbers — that is why the
commit is recorded alongside them.
