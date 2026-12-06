//! MCP projections of the shared matrix gate registry and planner.

use crate::matrix_plan::{self, DEFAULT_BASE_SEED, DEFAULT_MODULES_PER_SCENARIO, GATES};
use crate::matrix_scenarios::scenario_set_slug;
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) const GATE_CATALOG_URI: &str = "anvil://catalog/matrix-gates";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanArgs {
    gate: Option<String>,
    base_seed: Option<u64>,
    modules_per_scenario: Option<usize>,
    #[serde(default)]
    fail_on_coverage_gap: bool,
}

pub(super) fn input_schema() -> Value {
    let flags: Vec<_> = GATES.iter().map(|gate| gate.flag).collect();
    json!({
        "type": "object",
        "properties": {
            "gate": {
                "type": "string", "enum": flags,
                "description": "Optional focused gate, using its CLI flag. Omit for the default matrix."
            },
            "base_seed": { "type": "integer", "minimum": 0, "default": DEFAULT_BASE_SEED },
            "modules_per_scenario": {
                "type": "integer", "minimum": 1, "default": DEFAULT_MODULES_PER_SCENARIO
            },
            "fail_on_coverage_gap": { "type": "boolean", "default": false },
        },
        "additionalProperties": false
    })
}

pub(super) fn gate_catalog() -> Value {
    let gates: Vec<_> = GATES
        .iter()
        .map(|gate| {
            json!({
                "flag": gate.flag,
                "scenario_set": scenario_set_slug(gate.scenario_set),
                "unit_floor": gate.unit_floor,
            })
        })
        .collect();
    json!({ "gates": gates })
}

pub(super) fn preview(args: &Value) -> Result<String, String> {
    let args = PlanArgs::deserialize(args).map_err(|e| format!("invalid matrix arguments: {e}"))?;
    let gate = args
        .gate
        .as_deref()
        .map(|flag| {
            GATES
                .iter()
                .find(|gate| gate.flag == flag)
                .ok_or_else(|| format!("unknown matrix gate `{flag}`"))
        })
        .transpose()?;
    let base_seed = args.base_seed.unwrap_or(DEFAULT_BASE_SEED);
    let requested = args
        .modules_per_scenario
        .unwrap_or(DEFAULT_MODULES_PER_SCENARIO);
    let plan = matrix_plan::build_plan(base_seed, requested, args.fail_on_coverage_gap, gate)
        .map_err(|e| e.to_string())?;
    let scenarios: Vec<_> = plan
        .scenarios
        .iter()
        .map(|scenario| {
            let kind = if scenario.config.effective_hierarchy_depth_range().is_some() {
                "design"
            } else {
                "module"
            };
            json!({
                "name": scenario.name,
                "description": scenario.description,
                "seed": scenario.config.seed,
                "kind": kind,
            })
        })
        .collect();
    serde_json::to_string_pretty(&json!({
        "gate": gate.map(|gate| gate.flag),
        "scenario_set": scenario_set_slug(plan.scenario_set),
        "base_seed": base_seed,
        "requested_modules_per_scenario": requested,
        "modules_per_scenario": plan.run.modules_per_scenario,
        "scenario_count": scenarios.len(),
        "total_modules": plan.run.total_modules,
        "fail_on_coverage_gap": plan.run.fail_on_coverage_gap,
        "scenarios": scenarios,
    }))
    .map_err(|e| format!("serialize matrix plan: {e}"))
}
