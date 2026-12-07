---
id: signoff-knob-sweep-gate
title: The signoff knob-sweep gate checks four realized coverage facts across twelve scenarios
answers:
  - "what does tool_matrix --signoff-knob-sweep-gate do"
  - "which generator knobs does the signoff knob-sweep gate cover"
  - "how does ANVIL prove operand_duplication_rate fired"
  - "which metric proves mux_arm_duplication_rate fired"
  - "how does ANVIL prove aggregate_array_prob selected an array-packed aggregate"
  - "how does ANVIL prove a memory module and an FSM module in one design"
  - "what is num_operator_gates_with_duplicate_operands"
  - "which saw_* facts does the signoff knob-sweep gate require"
  - "why is the mux-arm-duplication scenario a single-module DUT not a wrapper design"
  - "where is the banked signoff knob-sweep report"
date: 2026-06-15
status: current
tags: [signoff, tool-matrix, coverage, adversarial, sweep, duplication, aggregate, memory, fsm]
evidence: src/matrix_scenarios.rs (build_signoff_knob_sweep_scenarios); src/matrix_plan.rs (GATES, plan_units); src/matrix_runner.rs (configure_gate_tools, merge_coverage, compute_coverage_gaps); src/metrics.rs (num_operator_gates_with_duplicate_operands); docs/tasks/SIGNOFF-AUTOMATION-EXPANSION.md (.2b, .5, .6); book/src/recipes.md (Check the four focused knob settings)
reverify: 'mkdir -p .cache/scratch && out=$(mktemp -d .cache/scratch/signoff-knob-sweep.XXXXXX) && TMPDIR="$PWD/$out" ./target/release/tool_matrix --signoff-knob-sweep-gate --skip-verilator --skip-yosys --out "$out" && python3 -c ''import json,sys; r=json.load(open(sys.argv[1])); assert r["scenario_count"] == 12 and r["total_modules"] == 48 and r["coverage_gaps"] == []; assert all(r["coverage"]["saw_" + name] for name in ("operand_duplication", "mux_arm_duplication", "array_packed_aggregate_design", "memory_fsm_interplay_design")); assert r["tool_summary"]["acceptance"]["verilator"]["not_run"] == 48'' "$out/tool_matrix_report.json"'
---

# `tool_matrix --signoff-knob-sweep-gate` (SIGNOFF-AUTOMATION-EXPANSION.2b)

The opt-in `ScenarioSet::SignoffKnobSweep` selects four recipes for each
construction strategy, twelve in all, and runs at least four units per
recipe. This gate is mutually exclusive with the other matrix gates.
It enables coverage-gap failure and requires all three construction
strategies and the four facts in the combined report. Per-scenario
observations appear in `scenarios[].coverage`.

| Knob | Scenario shape | Coverage fact | Proving metric |
|---|---|---|---|
| `operand_duplication_rate` | single-module DUT, arithmetic-only tiny pool | `saw_operand_duplication` | `num_operator_gates_with_duplicate_operands` counts signed and unsigned adds and multiplies with a repeated operand slot |
| `mux_arm_duplication_rate` | single-module DUT, 2-arm comb-mux tiny pool, **default `flop_prob`** | `saw_mux_arm_duplication` | `num_muxes_degenerate` |
| `aggregate_array_prob` | depth-1 wrapper, `aggregate_prob=1.0` and `aggregate_array_prob=1.0`, starting widths fixed at 8 bits | `saw_array_packed_aggregate_design` | `num_array_packed_aggregate_modules` |
| memory×fsm interplay | depth-1 wrapper, `memory_prob=0.5`+`fsm_prob=1.0`, 6 leaves | `saw_memory_fsm_interplay_design` | `num_memory_modules > 0 && num_fsm_modules > 0` |

The two duplication recipes use single-module DUTs. The mux recipe keeps
the default `flop_prob` so the builder reaches equal-arm muxes. Memory
selection precedes FSM selection for each leaf. A fractional `memory_prob`
and `fsm_prob=1.0` let both kinds coexist in one design.

For `aggregate_array_prob`, each emitted group must be uniform. At base
seed zero, live-input cleanup leaves mixed-width ports in all four
interleaved wrappers. The other strategies supply the combined array
fact. The repair is tracked under `SIGNOFF-AUTOMATION-EXPANSION.6`.

Build the release `tool_matrix` from the current revision before running
the coverage check above. The June 15 `.2b` record preserves the original
48 completed clean checks in each column at `anvil-signoff-knob-sweep-r1`.
For a current downstream run, install Verilator and Yosys, add
`--yosys-mode both`, and check `tool_summary.acceptance` for completion.
See [[signoff-automation-first-increment]] (decision `0006`).
