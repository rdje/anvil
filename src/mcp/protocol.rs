//! Request-scoped versioning and result metadata for modern MCP messages.

use super::{err, INVALID_PARAMS, PROTOCOL_VERSION};
use serde_json::{json, Value};

pub(super) const STATELESS_VERSION: &str = "2026-07-28";
pub(super) const DISCOVER: &str = "server/discover";
pub(super) const SUPPORTED_VERSIONS: [&str; 2] = [STATELESS_VERSION, PROTOCOL_VERSION];
pub(super) const INVALID_REQUEST: i64 = -32600;
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const CLIENT_INFO_KEY: &str = "io.modelcontextprotocol/clientInfo";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";

pub(super) fn parse_request(text: &str) -> Result<Value, Value> {
    serde_json::from_str(text)
        .map_err(|error| err(Value::Null, -32700, &format!("parse error: {error}")))
}

pub(super) fn request_version(request: &Value) -> Option<&str> {
    request["params"]["_meta"][VERSION_KEY].as_str()
}

pub(super) fn is_stateless_request(request: &Value) -> bool {
    let meta = &request["params"]["_meta"];
    request["method"] == DISCOVER
        || [VERSION_KEY, CAPABILITIES_KEY, CLIENT_INFO_KEY]
            .iter()
            .any(|key| meta.get(key).is_some())
}

pub(super) fn validate_stateless_request(request: &Value, id: &Value) -> Option<Value> {
    if request["jsonrpc"] != "2.0" || !request["method"].is_string() || !valid_identifier(id) {
        return Some(err(
            Value::Null,
            INVALID_REQUEST,
            "invalid JSON-RPC request",
        ));
    }
    let meta = &request["params"]["_meta"];
    let Some(version) = request_version(request) else {
        return Some(err(
            id.clone(),
            INVALID_PARAMS,
            "params._meta must include a protocol version string",
        ));
    };
    if version != STATELESS_VERSION {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32022,
                "message": "Unsupported protocol version",
                "data": { "requested": version, "supported": SUPPORTED_VERSIONS },
            },
        }));
    }
    if !meta[CAPABILITIES_KEY].is_object() {
        return Some(err(
            id.clone(),
            INVALID_PARAMS,
            "params._meta must include a client capabilities object",
        ));
    }
    if let Some(info) = meta.get(CLIENT_INFO_KEY) {
        if !info["name"].is_string() || !info["version"].is_string() {
            return Some(err(
                id.clone(),
                INVALID_PARAMS,
                "clientInfo must include name and version strings",
            ));
        }
    }
    None
}

pub(super) fn valid_identifier(value: &Value) -> bool {
    value.is_string() || value.as_f64().is_some_and(|number| number.fract() == 0.0)
}

pub(super) fn progress_token(request: &Value) -> Option<&Value> {
    request["params"]["_meta"]
        .get("progressToken")
        .filter(|token| valid_identifier(token))
}

pub(super) fn progress_notification(token: &Value, completed: u64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/progress",
        "params": { "progressToken": token, "progress": completed, "message": message },
    })
}

pub(super) fn decorate_result(method: &str, response: &mut Value, server_info: Value) {
    let Some(result) = response.get_mut("result") else {
        return;
    };
    result["resultType"] = json!("complete");
    result["_meta"][SERVER_INFO_KEY] = server_info;
    if matches!(
        method,
        DISCOVER
            | "tools/list"
            | "prompts/list"
            | "resources/list"
            | "resources/read"
            | "resources/templates/list"
    ) {
        result["ttlMs"] = json!(0);
        result["cacheScope"] = json!("private");
    }
}
