# anvil-emit-surface-interaction-r2

Evidence digest — decision [`0030`](../decisions/0030-durable-closure-evidence-citations.md).
Derived from the run's `tool_matrix_report.json` by `scripts/evidence_digest.sh`; the
corpus itself is not tracked (bulk), this digest is.

- bank: `anvil-emit-surface-interaction-r2`
- claim: The TENTH structured-emission surface joins the interaction gate: all NINE non-version-gated surfaces co-occur in one downstream-accepted module, and all TEN with the version-gated soft_union overlay — the measurement that earned raising ALL_EMIT_SURFACES 8 to 9 and its version-gated sibling 9 to 10.
- owning_leaf: `STRUCTURED-EMISSION-EXPANSION-2.1b.5`
- commit: `dd1ad82bbc16`
- date: `2026-08-27`
- command: `cargo run --release --bin tool_matrix -- --emit-surface-interaction-gate --yosys-mode both --iverilog-compile --out .cache/anvil-sandbox/anvil-emit-surface-interaction-r2`
- report_sha256: `7b1b283e22e206da6e4cc8ef080a79db9bf89348a2d10e081e35a1cee6331fcd`
- coverage_gaps: `[]` — none

## Run shape

- scenario_set: `emit-surface-interaction`
- artifact_kind: `module`
- base_seed: `0`
- scenarios: `5` × `4` per scenario = **`20` units**
- yosys_mode: `both`

## Tool columns

| column | pass | fail |
| --- | --- | --- |
| Verilator | 20 | 0 |
| Yosys without-abc | 16 | 0 |
| Yosys with-abc | 16 | 0 |
| Icarus compile | 16 | 0 |
| sv2v | 0 | 0 |
| slang | 0 | 0 |

## Coverage facts lit

- `saw_all_emit_surfaces_in_one_module`
- `saw_all_emit_surfaces_with_version_gated_in_one_module`
- `saw_case_mux`
- `saw_case_mux_if_emit`
- `saw_casez_mux`
- `saw_casez_mux_if_emit`
- `saw_comb_mux_encoded`
- `saw_comb_mux_one_hot`
- `saw_comb_only_module`
- `saw_combinational_function_emit`
- `saw_combinational_task_emit`
- `saw_cone_function_emit`
- `saw_for_fold`
- `saw_generate_loop_emit`
- `saw_multi_output_task_emit`
- `saw_multi_surface_emit_interaction`
- `saw_mux_if_emit`
- `saw_nested_generate_loop_emit`
- `saw_priority_encoder`
- `saw_semantic_gate_merge`
- `saw_variable_shift`

## Re-verification

Re-run `command` above at commit `dd1ad82bbc16`. The numbers here are what a clean
re-run must reproduce; a divergence is a finding, not a stale digest.
Later commits may legitimately produce different numbers — that is why the
commit is recorded alongside them.
