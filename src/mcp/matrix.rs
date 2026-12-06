//! MCP planning and bounded validation over the shared matrix runner.

use super::{parse_acceptance_tool, parse_yosys_selection, McpServer, DEFAULT_VALIDATION_TOOLS};
use crate::matrix_plan::{self, DEFAULT_BASE_SEED, DEFAULT_MODULES_PER_SCENARIO, GATES};
use crate::matrix_runner::{prepare_ordinary_matrix, OrdinaryMatrixOptions};
use crate::matrix_scenarios::scenario_set_slug;
use crate::{paths, request_budget};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) const GATE_CATALOG_URI: &str = "anvil://catalog/matrix-gates";
pub(super) const MAX_REPORT_BYTES: usize = 8 * 1024 * 1024;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanArgs {
    gate: Option<String>,
    base_seed: Option<u64>,
    modules_per_scenario: Option<usize>,
    #[serde(default)]
    fail_on_coverage_gap: bool,
}

impl PlanArgs {
    fn base_seed(&self) -> u64 {
        self.base_seed.unwrap_or(DEFAULT_BASE_SEED)
    }

    fn requested_units(&self) -> usize {
        self.modules_per_scenario
            .unwrap_or(DEFAULT_MODULES_PER_SCENARIO)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunArgs {
    plan: Option<PlanArgs>,
    tools: Option<Vec<String>>,
    yosys_mode: Option<String>,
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

pub(super) fn run_input_schema(validate_schema: &Value) -> Value {
    let mut tools = validate_schema["properties"]["tools"].clone();
    tools["minItems"] = json!(1);
    json!({
        "type": "object",
        "properties": {
            "plan": input_schema(),
            "tools": tools,
            "yosys_mode": validate_schema["properties"]["yosys_mode"],
        },
        "additionalProperties": false
    })
}

pub(super) fn preview(args: &Value) -> Result<String, String> {
    let args = PlanArgs::deserialize(args).map_err(|e| format!("invalid matrix arguments: {e}"))?;
    let gate = args
        .gate
        .as_deref()
        .map(|flag| {
            matrix_plan::gate_for_flag(flag).ok_or_else(|| format!("unknown matrix gate `{flag}`"))
        })
        .transpose()?;
    let base_seed = args.base_seed();
    let requested = args.requested_units();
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

pub(super) fn run(server: &McpServer, args: &Value) -> Result<String, String> {
    let args =
        RunArgs::deserialize(args).map_err(|e| format!("invalid matrix run arguments: {e}"))?;
    let plan = args.plan.unwrap_or_default();
    let tools = match args.tools {
        Some(names) => names
            .iter()
            .map(|name| parse_acceptance_tool(name))
            .collect::<Result<Vec<_>, _>>()?,
        None => DEFAULT_VALIDATION_TOOLS.to_vec(),
    };
    let options = OrdinaryMatrixOptions {
        gate: plan.gate.as_deref(),
        base_seed: plan.base_seed(),
        modules_per_scenario: plan.requested_units(),
        fail_on_coverage_gap: plan.fail_on_coverage_gap,
        tools: &tools,
        yosys_mode: parse_yosys_selection(args.yosys_mode.as_deref())?,
    };
    let prepared = prepare_ordinary_matrix(&options).map_err(|e| e.to_string())?;
    let workspace =
        MatrixWorkspace::create().map_err(|e| format!("create matrix workspace: {e}"))?;
    let invocation = prepared.run(&workspace.0);
    let prefix = format!(
        "{}{sep}",
        workspace.0.display(),
        sep = std::path::MAIN_SEPARATOR
    );
    let outcome = invocation.map_err(|e| e.to_string().replace(&prefix, ""))?;

    let mut report = serde_json::to_value(outcome.report).map_err(|e| e.to_string())?;
    make_workspace_paths_relative(&mut report, &prefix);
    let result = json!({ "ok": outcome.ok, "report": report });
    let text = serde_json::to_string(&result).map_err(|e| e.to_string())?;
    if text.len() > MAX_REPORT_BYTES {
        return Err(format!("matrix result exceeds {MAX_REPORT_BYTES} bytes"));
    }
    request_budget::check().map_err(|e| e.to_string())?;
    server.record_audit(json!({
        "tool": "matrix_run",
        "gate": options.gate,
        "base_seed": options.base_seed,
        "total_modules": result["report"]["total_modules"],
        "ok": outcome.ok,
    }));
    Ok(text)
}

fn make_workspace_paths_relative(value: &mut Value, prefix: &str) {
    match value {
        Value::String(text) if text.contains(prefix) => *text = text.replace(prefix, ""),
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| make_workspace_paths_relative(value, prefix)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|value| make_workspace_paths_relative(value, prefix)),
        _ => {}
    }
}

struct MatrixWorkspace(PathBuf);

impl MatrixWorkspace {
    fn create() -> anyhow::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = paths::sandbox_root();
        fs::create_dir_all(&root)?;
        loop {
            request_budget::check()?;
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = root.join(paths::process_scoped(&format!("mcp-matrix-{id}")));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }
}

impl Drop for MatrixWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
