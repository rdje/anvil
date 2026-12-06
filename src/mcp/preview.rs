use crate::config::{Config, ConstructionStrategy};
use crate::introspect::{self, analyze};
use serde_json::{json, Value};

const QUERIES: &[&str] = &[
    analyze::QUERY_OUTPUT_SUPPORT,
    analyze::QUERY_INPUT_REACH,
    analyze::QUERY_NODE_DRIVERS,
    analyze::QUERY_NODE_READERS,
    analyze::QUERY_LONGEST_PATH,
    analyze::QUERY_NODE_REACH,
    analyze::QUERY_REACH_PATH,
];

pub(super) fn config(seed: u64) -> Config {
    Config {
        seed,
        max_depth: 2,
        max_inputs: 2,
        max_outputs: 1,
        flop_prob: 0.0,
        share_prob: 0.0,
        construction_strategy: ConstructionStrategy::Sequential,
        ..Config::default()
    }
}

pub(super) fn tool_description(name: &str) -> Option<&'static str> {
    match name {
        "generate" => {
            Some("Generate and cache one small SystemVerilog DUT using the supplied seed.")
        }
        "introspect" => Some("Return construction facts and resource URIs for a small seeded DUT."),
        "analyze" => Some("Return a structural relation for a small seeded DUT."),
        _ => None,
    }
}

pub(super) fn restrict_tools(tools: &mut Vec<Value>) {
    tools.retain_mut(|tool| {
        let name = tool["name"].as_str().expect("listed tool has a name");
        let Some(description) = tool_description(name) else {
            return false;
        };
        let mut properties = json!({
            "seed": { "type": "integer", "minimum": 0, "maximum": u64::MAX }
        });
        if name == "analyze" {
            properties["query"] = json!({
                "type": "string", "enum": QUERIES, "default": analyze::QUERY_OUTPUT_SUPPORT
            });
            properties["target"] = json!({ "type": "string" });
        }
        tool["description"] = json!(description);
        tool["inputSchema"] = json!({
            "type": "object", "properties": properties,
            "required": ["seed"], "additionalProperties": false
        });
        true
    });
}

pub(super) fn check_arguments(name: &str, arguments: &Value) -> Result<(), &'static str> {
    let Some(arguments) = arguments.as_object() else {
        return Err("preview arguments must be an object");
    };
    if arguments.get("seed").and_then(Value::as_u64).is_none() {
        return Err("preview requires an unsigned 64-bit integer seed");
    }
    for (field, value) in arguments {
        match field.as_str() {
            "seed" => {}
            "query" if name == "analyze" => {
                if !value.as_str().is_some_and(|query| QUERIES.contains(&query)) {
                    return Err("unsupported preview analysis query");
                }
            }
            "target" if name == "analyze" && value.is_string() => {}
            _ => return Err("argument is not available in the generation preview"),
        }
    }
    Ok(())
}

pub(super) fn allows_artifact_resource(uri: &str) -> bool {
    super::parse_artifact_uri(uri).is_some_and(|(_, part)| {
        matches!(
            part,
            introspect::ARTIFACT_PART_SV | introspect::ARTIFACT_PART_INTROSPECTION
        ) || part.starts_with(introspect::ARTIFACT_PART_ANALYSIS_PREFIX)
    })
}
