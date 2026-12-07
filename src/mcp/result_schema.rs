//! Stable fields in MCP structured tool results.
//!
//! Nested reports and introspection payloads can grow additively. These
//! schemas describe the envelope and the fields clients route on.

use serde_json::{json, Value};

fn object(properties: Value, optional: &[&str]) -> Value {
    let required: Vec<_> = properties
        .as_object()
        .expect("schema properties must be an object")
        .keys()
        .filter(|field| !optional.contains(&field.as_str()))
        .collect();
    json!({ "type": "object", "properties": properties, "required": required })
}

pub(super) fn generate() -> Value {
    object(
        json!({
            "run_id": { "type": "string" },
            "lane": { "enum": ["dut", "microdesign", "frontend"] },
            "kind": { "type": "string" },
            "top": { "type": ["string", "null"] },
            "grouped_sv_path": { "type": "string" },
            "resources": object(json!({
                "sv": { "type": "string" },
                "introspection": { "type": "string" },
                "manifest": { "type": "string" },
                "include_files": { "type": "object", "additionalProperties": { "type": "string" } },
            }), &["manifest", "include_files"]),
            "trace": object(json!({
                "text": { "type": "string" },
                "truncated": { "type": "boolean" },
            }), &[]),
        }),
        &["grouped_sv_path", "trace"],
    )
}

pub(super) fn generate_batch(max_artifacts: usize) -> Value {
    let mut artifact = generate();
    artifact["properties"]["lane"] = json!({ "const": "dut" });
    artifact["properties"]["stream_index"] =
        json!({ "type": "integer", "minimum": 0, "maximum": max_artifacts - 1 });
    artifact["required"]
        .as_array_mut()
        .expect("generate schema required fields")
        .push(json!("stream_index"));
    object(
        json!({
            "seed": { "type": "integer", "minimum": 0 },
            "artifacts": {
                "type": "array", "minItems": 1, "maxItems": max_artifacts, "items": artifact,
            },
        }),
        &[],
    )
}

pub(super) fn document(section: &str) -> Value {
    object(
        json!({
            "schema_version": { "type": "string" },
            "anvil_version": { "type": "string" },
            "lane": { "type": "string" },
            "request": { "type": "object" },
            "artifact": { "type": "object" },
            "warnings": { "type": "array", "items": { "type": "string" } },
            (section): { "type": "object" },
        }),
        &[],
    )
}

pub(super) fn plan_target() -> Value {
    object(
        json!({
            "target": { "type": "object" },
            "checks": {
                "type": "array",
                "items": object(json!({
                    "property": { "type": "string" },
                    "requested": {},
                    "observed": {},
                    "met": { "type": "boolean" },
                }), &[]),
            },
            "introspection": document("introspection"),
        }),
        &[],
    )
}

pub(super) fn matrix_plan() -> Value {
    object(
        json!({
            "gate": { "type": ["string", "null"] },
            "scenario_set": { "type": "string" },
            "base_seed": { "type": "integer", "minimum": 0 },
            "requested_modules_per_scenario": { "type": "integer", "minimum": 1 },
            "modules_per_scenario": { "type": "integer", "minimum": 1 },
            "scenario_count": { "type": "integer", "minimum": 1 },
            "total_modules": { "type": "integer", "minimum": 1 },
            "fail_on_coverage_gap": { "type": "boolean" },
            "scenarios": {
                "type": "array",
                "items": object(json!({
                    "name": { "type": "string" },
                    "description": { "type": "string" },
                    "seed": { "type": "integer", "minimum": 0 },
                    "kind": { "enum": ["module", "design"] },
                }), &[]),
            },
        }),
        &[],
    )
}

pub(super) fn matrix_run() -> Value {
    object(
        json!({
            "ok": { "type": "boolean" },
            "report": object(json!({
                "base_seed": { "type": "integer", "minimum": 0 },
                "scenario_set": { "type": "string" },
                "total_modules": { "type": "integer", "minimum": 1 },
                "coverage_gaps": { "type": "array", "items": { "type": "string" } },
                "tool_summary": { "type": "object" },
                "scenarios": { "type": "array", "items": { "type": "object" } },
            }), &[]),
        }),
        &[],
    )
}

pub(super) fn config() -> Value {
    object(json!({ "seed": { "type": "integer", "minimum": 0 } }), &[])
}

pub(super) fn coverage_gaps() -> Value {
    // The projected metadata and gap entries keep whatever types the caller's
    // recorded report supplies. Only the derived count and flags are typed.
    object(
        json!({
            "scenario_set": {},
            "scenario_count": {},
            "total_modules": {},
            "artifact_kind": {},
            "yosys_mode": {},
            "tool_summary": {},
            "coverage_gaps": { "type": "array" },
            "gap_count": { "type": "integer", "minimum": 0 },
            "clean": { "type": "boolean" },
            "dark_coverage_facts": { "type": "array", "items": { "type": "string" } },
        }),
        &[],
    )
}

pub(super) fn validate() -> Value {
    object(
        json!({
            "run_id": { "type": "string" },
            "lane": { "type": "string" },
            "kind": { "type": "string" },
            "top": { "type": "string" },
            "sandbox": { "type": "string" },
            "tools": { "type": "array", "items": { "type": "object" } },
            "ok": { "type": "boolean" },
            "declined": { "type": ["string", "null"] },
            "tools_not_run": { "type": "array", "items": { "type": "object" } },
        }),
        &["tools_not_run"],
    )
}

pub(super) fn minimize() -> Value {
    object(
        json!({
            "seed": { "type": "integer", "minimum": 0 },
            "reproduced_initial": { "type": "boolean" },
            "minimized_config": config(),
            "reductions": { "type": "array", "items": { "type": "object" } },
            "oracle_calls": { "type": "integer", "minimum": 0 },
            "budget_exhausted": { "type": "boolean" },
            "declined": { "type": ["string", "null"] },
            "final_validation": { "anyOf": [validate(), { "type": "null" }] },
        }),
        &[],
    )
}

pub(super) fn hunt() -> Value {
    object(
        json!({
            "base_seed": { "type": "integer", "minimum": 0 },
            "seeds": { "type": "integer", "minimum": 1 },
            "lane": { "type": "string" },
            "verdicts": { "type": "array", "items": { "type": "object" } },
            "failures": { "type": "array", "items": { "type": "object" } },
            "summary": { "type": "object" },
        }),
        &[],
    )
}

pub(super) fn divergence() -> Value {
    object(
        json!({
            "run_id": { "type": "string" },
            "lane": { "type": "string" },
            "kind": { "type": "string" },
            "top": { "type": "string" },
            "sandbox": { "type": "string" },
            "verdicts": { "type": "array", "items": { "type": "object" } },
            "diverged": { "type": "boolean" },
            "divergences": { "type": "array", "items": { "type": "object" } },
            "declined": { "type": "string" },
        }),
        &["declined"],
    )
}
