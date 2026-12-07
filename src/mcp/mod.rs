//! Read-only in-process MCP server (`AGENT-INTROSPECTION-MCP.4`).
//!
//! A thin, dependency-light **JSON-RPC 2.0** dispatcher that exposes ANVIL's
//! deterministic generator to an AI agent over the MCP stdio transport
//! (newline-delimited JSON, one message per line). It is the read-only half
//! of the agent lane: it serves construction-truth, it does not run external
//! tools (that is `.5`) and it never mutates generator state.
//!
//! Design (decision `0004`, schema `docs/AGENT_INTROSPECTION_SCHEMA.md`):
//!
//! - **Beside the core.** This lives in its own module + `anvil-mcp` bin; the
//!   default `anvil` build and the `--artifact dut` byte-identical contract
//!   are unaffected. The generator kernel learns nothing about MCP.
//! - **Pure dispatch, testable without a process.** [`McpServer::handle`]
//!   maps a JSON-RPC request `Value` to an optional response `Value`
//!   (notifications return `None`). The `anvil-mcp` bin is a thin stdio loop
//!   over [`McpServer::handle_line`]. So the whole protocol surface is unit
//!   tested in-process.
//! - **Determinism → content-addressed cache.** Artifacts are pure functions
//!   of `(seed, knobs, lane, version)`, so `generate` caches by the
//!   introspection document's content-addressed `run_id` and `resources/read`
//!   serves the cached `.sv` / introspection document back. No nonces.
//! - **Pure/safe tools only.** `generate`, `introspect`, `dump_config` — all
//!   side-effect-free. No filesystem writes, no shell, no external tools.
//!
//! Scope: `.4` landed the DUT lane, the three pure tools, resources over the
//! cache, and the static catalogs (`knobs`, `lanes`, and — since
//! `DOWNSTREAM-ADAPTER-EXPANSION.2a.2` — `adapters`, the discoverable downstream
//! adapter catalog). `.5` adds the controlled
//! tools that *do* run external tools, sandboxed: `validate` (`.5.2`) and the
//! `minimize` delta-debugger (`.5.3`), both over [`crate::downstream`] and
//! audit-logged to the `anvil://audit/log` resource.

use crate::config::{Config, MemoryForm};
use crate::divergence::{self, DivergenceOptions};
use crate::downstream::{self, AcceptanceTool, MinimizeOptions, ValidateOptions, YosysMode};
use crate::generation_trace::{self, TraceLevel};
use crate::hunt::{self, HuntReport, HuntRequest};
use crate::introspect;
use crate::introspect::target::{preview_target, FsmOutput, TargetPreview, TargetRequest};
use crate::mem_guard::MemGuard;
use crate::request_budget;
use crate::umbrella::{self, ArtifactLane};
use crate::{emit, Generator};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::Duration;

/// Optional hand-rolled HTTP/1.1 transport beside the default stdio loop
/// (`AGENT-MCP-EXPANSION.4b`). It drives the same [`McpServer::handle_line`]
/// dispatcher; see the module for the framing/security contract.
mod http;
mod matrix;
mod preview;
mod protocol;
mod result_schema;
mod stdio;
pub use http::{resolve_http_addr, serve_http, serve_http_with_server, HttpPolicy, HTTP_TOKEN_ENV};
pub use stdio::{serve_stdio, serve_stdio_with_server};

/// Default `n_params` for the non-DUT lanes over MCP, matching the
/// `--lane-n-params` CLI default (`AGENT-MCP-EXPANSION.3b`).
const DEFAULT_LANE_N_PARAMS: usize = 5;
/// Default `n_children` for the frontend lane over MCP, matching the
/// `--lane-n-children` CLI default.
const DEFAULT_LANE_N_CHILDREN: usize = 2;

/// MCP protocol version returned to clients that use `initialize`.
pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// JSON-RPC: method not found.
const METHOD_NOT_FOUND: i64 = -32601;
/// JSON-RPC: invalid params.
const INVALID_PARAMS: i64 = -32602;
// ANVIL application errors are outside the JSON-RPC reserved range.
const SERVER_BUSY: i64 = 1001;
const REQUEST_TIMED_OUT: i64 = 1002;
const BUSY_MESSAGE: &str = "server busy. Retry after the active workload completes.";
const MAX_HUNT_SEEDS: u32 = 256;
const DEFAULT_HUNT_SEEDS: u32 = 16;
const MAX_BATCH_ARTIFACTS: usize = 8;
const MAX_BATCH_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_VALIDATION_TOOLS: [AcceptanceTool; 2] =
    [AcceptanceTool::Verilator, AcceptanceTool::Yosys];

enum RequestClass {
    Metadata,
    Artifact,
    Downstream,
}

impl RequestClass {
    fn for_tool(name: &str) -> Self {
        match name {
            "generate" | "generate_batch" | "plan_target" | "introspect" | "analyze"
            | "coverage" | "coverage_gaps" => Self::Artifact,
            "validate" | "matrix_run" | "minimize" | "hunt" | "divergence" => Self::Downstream,
            _ => Self::Metadata,
        }
    }

    fn timeout(&self) -> Duration {
        Duration::from_secs(match self {
            Self::Metadata => 30,
            Self::Artifact => 120,
            Self::Downstream => 600,
        })
    }
}

/// One cached artifact, keyed by its content-addressed `run_id`.
#[derive(Debug, Clone)]
struct CachedArtifact {
    kind: String,
    top: String,
    sv: Arc<String>,
    /// The full introspection document (schema-conformant), as a JSON value.
    document: Arc<String>,
    /// The lane's expected-facts manifest JSON, for the non-DUT lanes
    /// (`AGENT-MCP-EXPANSION.3b`). `None` for the DUT lane (it has no
    /// semantic manifest — its check plan is synth-acceptance, not parity).
    /// Served read-only as the `anvil://artifact/<run_id>/manifest` resource.
    manifest: Option<Arc<String>>,
    /// Whether this DUT publishes the static output assignment header.
    has_output_assignment_header: bool,
    /// Derived-relation analysis documents for this artifact, keyed by query
    /// kind (`SEMANTIC-INTROSPECTION-EXPANSION.2b.2`). Populated lazily by the
    /// pure `analyze` tool; each is served read-only as
    /// `anvil://artifact/<run_id>/analysis/<query>`.
    analyses: BTreeMap<String, Arc<Value>>,
}

impl CachedArtifact {
    fn dut(sv: String, doc: &introspect::IntrospectionDocument) -> io::Result<Self> {
        Ok(Self {
            kind: doc.artifact.kind.clone(),
            top: doc.artifact.top.clone().unwrap_or_default(),
            sv: Arc::new(sv),
            document: Arc::new(serde_json::to_string_pretty(&serde_json::to_value(doc)?)?),
            manifest: None,
            has_output_assignment_header: !doc.artifact.include_files.is_empty(),
            analyses: BTreeMap::new(),
        })
    }
}

#[derive(Debug, Default)]
struct ArtifactCache {
    standalone: BTreeMap<String, CachedArtifact>,
    // Atomically replaced by each complete batch.
    batch: BTreeMap<String, CachedArtifact>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GenerateBatchArgs {
    count: usize,
    seed: Option<u64>,
    config: Option<Config>,
    profile: Option<String>,
}

#[derive(Debug, Default)]
struct SharedState {
    cache: Mutex<ArtifactCache>,
    /// Append-only audit records for controlled tool calls, exposed through
    /// the `anvil://audit/log` resource.
    audit: Mutex<Vec<Arc<Value>>>,
    workload: Mutex<()>,
}

impl SharedState {
    fn try_workload(&self) -> Option<MutexGuard<'_, ()>> {
        match self.workload.try_lock() {
            Ok(slot) => Some(slot),
            // This mutex only admits work. It protects no data to recover.
            Err(TryLockError::Poisoned(slot)) => Some(slot.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }
}

/// JSON-RPC dispatcher. HTTP connections share the cache, audit log and workload
/// slot while each connection keeps its own protocol handling state.
#[derive(Debug, Default)]
pub struct McpServer {
    shared: Arc<SharedState>,
    initialized: bool,
    /// The client came over a network transport, so it does not get to name files
    /// on this machine (decision `0133`).
    network_client: bool,
    generation_preview: bool,
}

impl McpServer {
    pub fn new() -> Self {
        Self::default()
    }

    /// A server whose clients arrive over a network transport. It offers the same
    /// tools, and refuses arguments that name files on this machine.
    pub fn for_network() -> Self {
        Self {
            network_client: true,
            ..Self::default()
        }
    }

    /// A restricted single-artifact worker for the generation preview.
    pub fn generation_preview() -> Self {
        Self {
            generation_preview: true,
            ..Self::default()
        }
    }

    fn for_connection(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
            initialized: false,
            network_client: self.network_client,
            generation_preview: self.generation_preview,
        }
    }

    fn record_audit(&self, record: Value) {
        let record = Arc::new(record);
        self.shared.audit.lock().expect("audit lock").push(record);
    }

    fn cached_artifact(&self, run_id: &str) -> Option<CachedArtifact> {
        let cache = self.shared.cache.lock().expect("cache lock");
        cache
            .standalone
            .get(run_id)
            .or_else(|| cache.batch.get(run_id))
            .cloned()
    }

    /// Drive one line of the stdio transport: parse a JSON-RPC message,
    /// dispatch it, and return the serialized response line (or `None` for a
    /// notification / blank line). A parse error yields a JSON-RPC parse-error
    /// response with a null id, per JSON-RPC 2.0.
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }
        match protocol::parse_request(trimmed) {
            Ok(req) => self.handle(&req).map(|response| response.to_string()),
            Err(error) => Some(error.to_string()),
        }
    }

    /// Pure JSON-RPC dispatch. Returns `Some(response)` for a request (a
    /// message carrying an `id`), `None` for a notification.
    pub fn handle(&mut self, req: &Value) -> Option<Value> {
        if protocol::is_stateless_request(req) {
            self.handle_stateless(req)
        } else {
            self.handle_legacy(req)
        }
    }

    fn handle_stateless(&mut self, req: &Value) -> Option<Value> {
        let id = req.get("id")?;
        if let Some(error) = protocol::validate_stateless_request(req, id) {
            return Some(error);
        }
        Some(self.handle_checked_stateless(req, id))
    }

    fn handle_checked_stateless(&self, req: &Value, id: &Value) -> Value {
        let method = req["method"].as_str().expect("validated method");
        let mut response = self.dispatch_request(method, id.clone(), &req["params"], true);
        protocol::decorate_result(method, &mut response, Self::server_identity());
        response
    }

    fn handle_legacy(&mut self, req: &Value) -> Option<Value> {
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let id = req.get("id").cloned();

        // Notifications (no id) get no response; we still process the one we
        // care about (`notifications/initialized`).
        if id.is_none() {
            if method == "notifications/initialized" {
                self.initialized = true;
            }
            return None;
        }
        Some(self.dispatch_request(method, id.unwrap(), &req["params"], false))
    }

    fn dispatch_request(&self, method: &str, id: Value, params: &Value, stateless: bool) -> Value {
        let class = if method == "tools/call" {
            RequestClass::for_tool(params["name"].as_str().unwrap_or(""))
        } else {
            RequestClass::Metadata
        };
        let timeout_id = id.clone();
        let response = request_budget::within(class.timeout(), || match method {
            protocol::DISCOVER if stateless => {
                let mut description = self.server_description();
                description["supportedVersions"] = json!(protocol::SUPPORTED_VERSIONS);
                ok(id, description)
            }
            "initialize" if !stateless => self.on_initialize(id),
            "ping" if !stateless => ok(id, json!({})),
            "tools/list" => ok(id, self.tools_list()),
            "tools/call" => self.tools_call(id, params, stateless, class),
            "resources/list" => ok(id, self.resources_list()),
            "resources/templates/list" => ok(id, resource_templates(self.generation_preview)),
            "resources/read" => self.resources_read(id, params),
            "prompts/list" if !self.generation_preview => ok(id, prompts_list()),
            "prompts/get" if !self.generation_preview => prompts_get(id, params),
            other => err(id, METHOD_NOT_FOUND, &format!("method not found: {other}")),
        });
        response.unwrap_or_else(|failure| {
            if method == "tools/call" {
                ok(timeout_id, tool_error(&failure.to_string()))
            } else {
                err(timeout_id, REQUEST_TIMED_OUT, request_budget::EXPIRED)
            }
        })
    }

    fn server_identity() -> Value {
        json!({ "name": "anvil-mcp", "version": introspect::anvil_version() })
    }

    fn on_initialize(&self, id: Value) -> Value {
        let mut description = self.server_description();
        description["protocolVersion"] = json!(PROTOCOL_VERSION);
        description["serverInfo"] = Self::server_identity();
        ok(id, description)
    }

    fn server_description(&self) -> Value {
        if self.generation_preview {
            return json!({
                "capabilities": { "tools": {}, "resources": {} },
                "instructions": "ANVIL generation preview. Use an integer seed to generate, introspect or analyze a small DUT. Read the cached artifact via the returned resource URIs. The next seed replaces the current artifact."
            });
        }
        // The vetted-tool list the instructions quote, derived from the closed
        // adapter registry (`SHADOW-ENUMERATION-SWEEP.6`) rather than retyped —
        // this sentence had already fallen three adapters behind it.
        let adapter_ids = registered_adapter_ids().join(" / ");
        json!({
                "capabilities": { "tools": {}, "resources": {}, "prompts": {} },
                "instructions": format!(
                    "ANVIL agent-introspection. Pure tools: generate, generate_batch, matrix_plan, introspect, \
                     dump_config (construction-truth derived from existing \
                     metrics/config; no side effects); coverage_gaps projects the \
                     already-computed coverage-gap list out of a recorded \
                     tool_matrix_report.json (inline or by path) so the agent can \
                     target unexercised surfaces — read-only, no recompute. \
                     analyze answers derived-RELATION queries over the DUT IR \
                     graph (output_support = an output's transitive combinational \
                     fan-in support cone: its primary inputs, flop Qs, and \
                     child-instance outputs; input_reach = the dual fan-out, which \
                     outputs and flop D-cones a source reaches; \
                     flop_reset_provenance = per-flop reset/data provenance; \
                     module_reachability = which modules are reachable from the \
                     design top via the instance graph; flop_dependencies = the \
                     register-to-register dependency graph; memory_provenance = \
                     per inferrable memory its shape + the support cone of each of \
                     its read/write address, write-data, and write-enable ports; \
                     fsm_provenance = per generated-encoding FSM its shape + the \
                     support cone of its transition-select sel input; node_drivers \
                     = per IR node its immediate 1-hop driver adjacency, kind, \
                     gate op, and operands; node_readers = the exact transpose, per \
                     IR node its immediate 1-hop readers; instance_provenance \
                     (design-only) = per child instance its module/role + the support \
                     cone of each child output port built inside the child module's \
                     graph; instance_input_bindings = the parent-side dual, per child \
                     instance the parent node driving each child input port; \
                     longest_path = one representative longest combinational fan-in \
                     path per target, the gate chain realizing output_support's \
                     cone_depth; node_reach = the transitive complement to \
                     node_readers, a node's transitive combinational fan-OUT — the \
                     output ports + flop D cones it reaches; reach_path = the forward \
                     complement to longest_path / the path-witness for node_reach, one \
                     representative longest combinational fan-OUT gate-chain from a \
                     node to a boundary sink) by \
                     pure traversal — relations, not behaviour. \
                     Controlled tools: validate \
                     runs the vetted downstream tools ({adapter_ids}) on a \
                     (seed, knobs) artifact inside a sandboxed temp \
                     dir — a fixed allow-list, no arbitrary shell; minimize \
                     delta-debugs a failing (seed, knobs) to a smaller reproducer \
                     using validate as the oracle (deterministic, budget-bounded, \
                     seed held fixed). matrix_run validates a bounded matrix plan with \
                     the registered validators and returns its report. These tools audit \
                     completed calls (see the \
                     anvil://audit/log resource). Artifacts and static catalogs \
                     are exposed as resources. Workflow prompts (prompts/list, \
                     prompts/get) package the agent loops: find_downstream_bug, \
                     close_coverage_gap, minimize_reproducer, triage_tool_failures, \
                     explain_artifact — each renders an ordered chain over the tools \
                     above."
                ),
        })
    }

    fn tools_list(&self) -> Value {
        // The `tools` allow-list every controlled tool advertises, derived once
        // from the closed adapter registry (`SHADOW-ENUMERATION-SWEEP.6`) so a
        // new adapter cannot ship unadvertised. See [`registered_adapter_ids`].
        let adapter_ids = registered_adapter_ids();
        let knob_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "RNG seed (deterministic output)." },
                "config": { "type": "object",
                            "description": "Full effective Config (as emitted by dump_config). Omit for defaults." },
                "profile": { "type": "string",
                             "description": "Apply a curated knob preset on top of `config`/defaults \
                                             (see anvil://catalog/presets). Resolution: config -> profile -> seed." }
            },
            "additionalProperties": false
        });
        let mut batch_schema = knob_schema.clone();
        batch_schema["properties"]["count"] = json!({
            "type": "integer", "minimum": 1, "maximum": MAX_BATCH_ARTIFACTS,
            "description": "Number of positions to generate from one seeded DUT stream."
        });
        batch_schema["required"] = json!(["count"]);
        // generate/introspect accept a `lane` arg (`AGENT-MCP-EXPANSION.3b`):
        // `dut` (default) takes `config`; the non-DUT lanes take scoped knobs
        // (`n_params`/`n_children`) instead. `dump_config`/`validate`/
        // `minimize` stay DUT-only on `knob_schema`/`validate_schema`.
        let introspect_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "RNG seed (deterministic output)." },
                "lane": {
                    "type": "string",
                    "enum": ["dut", "microdesign", "frontend"],
                    "description": "Artifact lane (default dut). microdesign/frontend take \
                                    n_params/n_children instead of config."
                },
                "config": { "type": "object",
                            "description": "DUT lane only: full effective Config (as emitted by \
                                            dump_config). Omit for defaults." },
                "profile": { "type": "string",
                             "description": "DUT lane only: apply a curated knob preset on top of \
                                             `config`/defaults (see anvil://catalog/presets)." },
                "n_params": { "type": "integer", "minimum": 0,
                              "description": "microdesign/frontend lanes: parameter/localparam count \
                                              (default 5)." },
                "n_children": { "type": "integer", "minimum": 0,
                                "description": "frontend lane: child-instance count (default 2)." }
            },
            "additionalProperties": false
        });
        let mut generate_schema = introspect_schema.clone();
        generate_schema["properties"]["trace"] = json!({
            "type": "string",
            "enum": ["none", "off", "low", "medium", "high", "debug"],
            "default": "none",
            "description": format!("Include generation trace text in the result. The text is \
                                    limited to {} UTF-8 bytes; truncated reports if more events were emitted.",
                                    generation_trace::CAPTURE_LIMIT),
        });
        let validate_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "RNG seed (deterministic output)." },
                "config": { "type": "object",
                            "description": "Full effective Config (as emitted by dump_config). Omit for defaults." },
                "tools": {
                    "type": "array",
                    "items": { "type": "string", "enum": adapter_ids },
                    "description": "Vetted downstream tools to run (default: verilator + yosys). \
                                    A fixed allow-list — no arbitrary commands or binary paths."
                },
                "yosys_mode": {
                    "type": "string",
                    "enum": ["without-abc", "with-abc", "both"],
                    "description": "Yosys synthesis mode when yosys is selected (default without-abc)."
                }
            },
            "additionalProperties": false
        });
        // divergence (`ACCEPTANCE-DIVERGENCE-HUNTING.2d`): same input shape as
        // `validate` — it runs the *same* tools on the *same* single
        // `(seed, config)` artifact, then classifies whether they disagreed.
        // (To sweep many seeds for divergences, use `hunt` with divergence=true.)
        let divergence_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "RNG seed (deterministic output)." },
                "config": { "type": "object",
                            "description": "Full effective Config (as emitted by dump_config). Omit for defaults." },
                "tools": {
                    "type": "array",
                    "items": { "type": "string", "enum": adapter_ids },
                    "description": "Vetted downstream tools to compare (default: verilator + yosys). \
                                    >= 2 labelled tools must run for a divergence to be possible \
                                    (yosys_mode=both alone yields two labels). A fixed allow-list."
                },
                "yosys_mode": {
                    "type": "string",
                    "enum": ["without-abc", "with-abc", "both"],
                    "description": "Yosys synthesis mode when yosys is selected (default without-abc). \
                                    `both` contributes two labelled verdicts, so a without-abc-vs- \
                                    with-abc disagreement is itself a divergence."
                }
            },
            "additionalProperties": false
        });
        let minimize_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "RNG seed (held fixed; it pins the reproducer)." },
                "config": { "type": "object",
                            "description": "Full effective Config (as emitted by dump_config). Omit for defaults." },
                "tools": {
                    "type": "array",
                    "items": { "type": "string", "enum": adapter_ids },
                    "description": "Vetted downstream tools used as the failure oracle \
                                    (default: verilator + yosys). A fixed allow-list."
                },
                "yosys_mode": {
                    "type": "string",
                    "enum": ["without-abc", "with-abc", "both"],
                    "description": "Yosys synthesis mode when yosys is selected (default without-abc)."
                },
                "max_oracle_calls": {
                    "type": "integer", "minimum": 1,
                    "description": "Hard ceiling on validate evaluations (default 200). Bounds the search."
                }
            },
            "additionalProperties": false
        });
        let coverage_gaps_schema = json!({
            "type": "object",
            "properties": {
                "report": {
                    "type": "object",
                    "description": "A recorded tool_matrix report (the parsed tool_matrix_report.json). \
                                    Inline form — no filesystem access. Provide this OR report_path."
                },
                "report_path": {
                    "type": "string",
                    "description": "Path to a recorded report, whose file name must be \
                                    tool_matrix_report.json. The file is read and parsed read-only, \
                                    never executed. Refused over HTTP, where a client passes `report` \
                                    instead. Provide this OR report."
                }
            },
            "additionalProperties": false
        });
        // analyze (`SEMANTIC-INTROSPECTION-EXPANSION.2b.2`): the pure
        // derived-relation query over the DUT IR graph. Takes the DUT
        // `(seed, config)` plus a `query` kind and an optional `target`.
        let analyze_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "RNG seed (deterministic output)." },
                "config": { "type": "object",
                            "description": "DUT lane only: full effective Config (as emitted by \
                                            dump_config). Omit for defaults." },
                "query": {
                    "type": "string",
                    "enum": ["output_support", "input_reach", "flop_reset_provenance", "module_reachability", "flop_dependencies", "memory_provenance", "fsm_provenance", "node_drivers", "node_readers", "instance_provenance", "instance_input_bindings", "longest_path", "node_reach", "reach_path"],
                    "description": "Derived-relation query kind. output_support (default): each \
                                    target's transitive combinational fan-in support cone. \
                                    input_reach: the dual fan-out — which outputs and flop D-cones \
                                    a source structurally reaches. flop_reset_provenance: per-flop \
                                    reset/data provenance (reset kind/value, zero-vs-hold default, \
                                    mux kind/arms). module_reachability: which modules in a design \
                                    are reachable from the top via the instance graph (per-module \
                                    reachable/depth/instantiates/instance_count). flop_dependencies: \
                                    the register-to-register dependency graph (per flop its direct \
                                    register predecessors/successors + a self-feedback flag). \
                                    memory_provenance: per inferrable memory its shape (addr/data \
                                    width, kind, single_port) + the support cone of each of its four \
                                    driving ports (read/write address, write data, write enable). \
                                    fsm_provenance: per generated-encoding FSM its shape (num_states, \
                                    encoding, state_width, sel_width, out_width, is_mealy) + the \
                                    support cone of its transition-select input sel. node_drivers: \
                                    per IR node its immediate (1-hop) driver adjacency — kind, width, \
                                    gate op (for a gate), and the list of its direct operand drivers \
                                    (each operand's id + kind + resolved handle) in operand order. \
                                    node_readers: the exact transpose of node_drivers — per IR node \
                                    its immediate (1-hop) readers (the nodes that list it as a direct \
                                    operand), in ascending node-id order. instance_provenance \
                                    (design-only): for each child instance in the top, its module/role \
                                    + the support cone of each child output port built inside the child \
                                    module's graph (opening the opaque InstanceOutput leaf). \
                                    instance_input_bindings: the parent-side dual of \
                                    instance_provenance — for each child instance, its module/role + the \
                                    parent node (id/kind/handle) driving each child input port (read \
                                    from the instance's input bindings). longest_path: for a target \
                                    (an output port name or \"flop:<id>\", the output_support \
                                    namespace), one representative longest combinational fan-in path — \
                                    the ordered chain of interior gates (each with its op) realizing \
                                    output_support's cone_depth, terminating at a boundary leaf; \
                                    structural gate-depth, NOT timing (depth == output_support \
                                    cone_depth). node_reach: the transitive complement to node_readers \
                                    — for a node (\"node:<id>\"), its transitive combinational fan-OUT, \
                                    the boundary sinks it reaches (the output ports it drives + the flop \
                                    D cones it feeds + their total); the node-addressed generalization \
                                    of input_reach. reach_path: the forward complement to longest_path \
                                    / the path-witness for node_reach — for a node (\"node:<id>\"), one \
                                    representative longest combinational fan-OUT path, the ordered gate \
                                    chain from the node to a boundary sink (an output port or \
                                    \"flop:<id>\"), with sink in the output_support/longest_path \
                                    namespace; structural gate-depth, NOT timing. An \
                                    unknown kind is rejected with -32602."
                },
                "target": {
                    "type": "string",
                    "description": "Optional target. output_support: an output port name, or \
                                    \"flop:<id>\" for a flop D cone (omit for every output). \
                                    input_reach: a source — an input port name, \"flop:<id>\" (a \
                                    flop Q), or \"<instance>.<port>\" (omit for every source). \
                                    flop_reset_provenance: \"flop:<id>\" (omit for every flop). \
                                    module_reachability: a module name (omit for every module). \
                                    flop_dependencies: \"flop:<id>\" (omit for every flop). \
                                    memory_provenance: \"mem:<id>\" (omit for every memory). \
                                    fsm_provenance: \"fsm:<id>\" (omit for every FSM). \
                                    node_drivers / node_readers / node_reach / reach_path: \
                                    \"node:<id>\" (omit for \
                                    every node). instance_provenance / instance_input_bindings: a child \
                                    instance NAME (omit for every \
                                    instance). longest_path: an output port name or \"flop:<id>\" \
                                    (the output_support namespace; omit for every output). An \
                                    unknown target is rejected with -32602."
                }
            },
            "additionalProperties": false
        });
        // hunt (`BUG-HUNT-ORCHESTRATION.2c`): the turnkey fuzz → detect →
        // minimize loop over the DUT lane. A controlled tool — it runs the
        // vetted downstream tools, so it inherits validate's allow-list /
        // OS-temp sandbox / RAM-guard / audit discipline.
        let hunt_schema = json!({
            "type": "object",
            "properties": {
                "seed": { "type": "integer", "minimum": 0,
                          "description": "Base seed of the sweep (default: the config's seed). \
                                          The sweep fuzzes seed .. seed+seeds." },
                "seeds": { "type": "integer", "minimum": 1, "maximum": MAX_HUNT_SEEDS,
                           "default": DEFAULT_HUNT_SEEDS,
                           "description": "Number of consecutive seeds to validate." },
                "profile": { "type": "string",
                             "description": "A curated knob preset, layered on `config`. See \
                                             anvil://catalog/presets." },
                "config": { "type": "object",
                            "description": "Full effective Config (as emitted by dump_config) — the \
                                            knob profile every seed is generated under. Omit for defaults." },
                "tools": {
                    "type": "array",
                    "items": { "type": "string", "enum": adapter_ids },
                    "description": "Vetted downstream tools to run (default: verilator + yosys). \
                                    A fixed allow-list — no arbitrary commands or binary paths."
                },
                "yosys_mode": {
                    "type": "string",
                    "enum": ["without-abc", "with-abc", "both"],
                    "description": "Yosys synthesis mode when yosys is selected (default without-abc)."
                },
                "minimize": {
                    "type": "boolean",
                    "description": "Auto-minimize each failure to a smaller reproducer (default true)."
                },
                "max_oracle_calls": {
                    "type": "integer", "minimum": 1,
                    "description": "Per-failure ceiling on minimize validate evaluations (default 200)."
                },
                "diff_sim": {
                    "type": "boolean",
                    "description": "Also run the cross-simulator agreement check (iverilog vs verilator) \
                                    on each downstream-clean artifact; a post-reset trace disagreement is \
                                    a finding (default false). If a simulator is absent the seed stays \
                                    clean and was not compared: read summary.diff_sim.n_not_run."
                },
                "divergence": {
                    "type": "boolean",
                    "description": "Compare the selected tools' acceptance results (default false). \
                                    A disagreement reports detection=acceptance_divergence with a \
                                    DivergenceReport. Tool deadlines stay separate. Disagreement and \
                                    timeout findings keep the original artifact."
                }
            },
            "additionalProperties": false
        });
        let pure_annotations = json!({ "readOnlyHint": true, "openWorldHint": false });
        let controlled_annotations = json!({
            "readOnlyHint": false,
            "destructiveHint": false,
            "idempotentHint": false,
            "openWorldHint": true,
        });
        let mut result = json!({
            "tools": [
                {
                    "name": "generate",
                    "title": "Generate Artifact",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::generate(),
                    "description": "Generate an artifact for (seed, lane, knobs) and cache it; \
                                    returns its content-addressed run_id and resource URIs. \
                                    lane=dut (default) uses config; lane=microdesign/frontend use \
                                    n_params/n_children and also expose a manifest resource.",
                    "inputSchema": generate_schema,
                },
                {
                    "name": "generate_batch",
                    "title": "Generate DUT Batch",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::generate_batch(MAX_BATCH_ARTIFACTS),
                    "description": format!(
                        "Advance one seeded DUT generator through count positions, like CLI --count. \
                         Returns ordered artifact summaries with stream indices and resource URIs. \
                         Each complete batch replaces the previous batch. SystemVerilog and \
                         introspection together are limited to {MAX_BATCH_BYTES} bytes."
                    ),
                    "inputSchema": batch_schema,
                },
                {
                    "name": "plan_target",
                    "title": "Preview Structural Target",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::plan_target(),
                    "description": "Draft an effective DUT config, generate one preview, and compare \
                                    the requested structure with the observed circuit. A missed bound \
                                    keeps the preview available. Read the SystemVerilog URI in \
                                    introspection.artifact.sv.",
                    "inputSchema": target_request_schema(),
                },
                {
                    "name": "matrix_plan",
                    "title": "Preview Matrix Plan",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::matrix_plan(),
                    "description": "Preview the default matrix or one registered gate. Returns the \
                                    ordered scenarios and their seeds, the effective unit count and \
                                    the coverage-gap policy. See anvil://catalog/matrix-gates for \
                                    the scenario sets and unit floors.",
                    "inputSchema": matrix::input_schema(),
                },
                {
                    "name": "matrix_run",
                    "title": "Validate Matrix Plan",
                    "annotations": controlled_annotations,
                    "outputSchema": result_schema::matrix_run(),
                    "description": format!(
                        "Validate the default matrix or one registered gate. Effective plans \
                         may contain up to {} units. Gates retain their required validators. \
                         Returns an overall verdict and the ordinary matrix report from a \
                         temporary workspace. The JSON result is limited to {} bytes.",
                        crate::matrix_runner::MAX_ORDINARY_MATRIX_UNITS,
                        matrix::MAX_REPORT_BYTES,
                    ),
                    "inputSchema": matrix::run_input_schema(&validate_schema),
                },
                {
                    "name": "introspect",
                    "title": "Inspect Artifact",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::document("introspection"),
                    "description": "Return the versioned introspection document for \
                                    (seed, lane, knobs): config echo + metrics (dut), or the lane \
                                    manifest resource pointer (microdesign/frontend). Derived from \
                                    existing facts; the schema_version field carries the version.",
                    "inputSchema": introspect_schema,
                },
                {
                    "name": "dump_config",
                    "title": "Read Effective Configuration",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::config(),
                    "description": "Return the effective Config for (seed, config) after validation.",
                    "inputSchema": knob_schema,
                },
                {
                    "name": "validate",
                    "title": "Validate Artifact",
                    "annotations": controlled_annotations,
                    "outputSchema": result_schema::validate(),
                    "description": format!(
                        "Generate the (seed, config) DUT artifact into a sandboxed temp dir \
                         and run the selected vetted downstream tools \
                         ({}) \
                         on it; returns structured per-tool reports + an overall verdict. \
                         Audit-logged; no arbitrary shell.",
                        adapter_ids.join("/")
                    ),
                    "inputSchema": validate_schema,
                },
                {
                    "name": "minimize",
                    "title": "Minimize Failing Artifact",
                    "annotations": controlled_annotations,
                    "outputSchema": result_schema::minimize(),
                    "description": "Delta-debug a failing (seed, config) to a smaller failing reproducer \
                                    using validate as the failure oracle: shrink size bounds and disable \
                                    optional motifs while a downstream tool still rejects the artifact. \
                                    Deterministic, seed held fixed, budget-bounded; audit-logged. \
                                    Reports reproduced_initial=false (and shrinks nothing) when the \
                                    output is downstream-clean.",
                    "inputSchema": minimize_schema,
                },
                {
                    "name": "coverage_gaps",
                    "title": "Read Coverage Gaps",
                    "annotations": { "readOnlyHint": true, "openWorldHint": true },
                    "outputSchema": result_schema::coverage_gaps(),
                    "description": "Project the already-computed coverage-gap list from a recorded \
                                    tool_matrix_report.json (inline `report` or `report_path`): returns \
                                    the recorded coverage_gaps array, a gap_count, the dark `saw_*` \
                                    coverage facts (recorded booleans that are still false), and the \
                                    downstream tool pass/fail. Pure read — no generation, no tool spawn, \
                                    no recompute; the single gap computation stays in tool_matrix.",
                    "inputSchema": coverage_gaps_schema,
                },
                {
                    "name": "analyze",
                    "title": "Analyze Artifact Structure",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::document("analysis"),
                    "description": "Answer a derived-RELATION query over the DUT (seed, config) IR by \
                                    pure post-hoc graph traversal — relations, not behaviour (no shadow \
                                    simulator). query=output_support (default) returns each target's \
                                    transitive combinational fan-in support cone (the primary inputs, \
                                    flop Qs, and child-instance outputs it depends on, plus cone size and \
                                    combinational depth); query=input_reach returns the dual fan-out \
                                    (which outputs and flop D-cones each source reaches); \
                                    query=flop_reset_provenance returns per-flop reset/data provenance \
                                    (reset kind/value, zero-vs-hold default, mux kind/arms, has_d); \
                                    query=module_reachability returns which modules in a design are \
                                    reachable from the top via the instance graph (per-module \
                                    reachable/depth/instantiates/instance_count); \
                                    query=flop_dependencies returns the register-to-register dependency \
                                    graph (per flop its direct register predecessors, successors, and a \
                                    self-feedback flag); \
                                    query=memory_provenance returns per inferrable memory its shape \
                                    (addr/data width, kind, single_port) plus the support cone of each \
                                    of its four driving ports (read address, write address, write data, \
                                    write enable) — opening the boundary the opaque MemRead leaf hides; \
                                    query=fsm_provenance returns per generated-encoding FSM its shape \
                                    (num_states, encoding, state_width, sel_width, out_width, is_mealy) \
                                    plus the support cone of its transition-select input sel — opening \
                                    the boundary the opaque FsmOut leaf hides; \
                                    query=node_drivers returns per IR node its immediate (1-hop) driver \
                                    adjacency (kind, width, gate op, and its direct operand drivers — \
                                    each operand's id, kind, and resolved handle — in operand order) — \
                                    the atomic node-level primitive under the transitive support cone, \
                                    surfacing each node's gate op; \
                                    query=node_readers returns the exact transpose of node_drivers — \
                                    per IR node its immediate (1-hop) readers (the nodes that list it as \
                                    a direct operand), in ascending node-id order, so an agent can walk \
                                    the construction DAG in either direction one hop at a time; \
                                    query=instance_provenance (design-only) returns, per child instance \
                                    in the top, its module/role + the support cone of each child output \
                                    port built inside the child module's graph — opening the boundary the \
                                    opaque InstanceOutput leaf hides (the only query that crosses the \
                                    module boundary); \
                                    query=instance_input_bindings returns the parent-side dual — per child \
                                    instance, its module/role + the parent node driving each child input \
                                    port (read from the instance's input bindings), so chaining it with \
                                    instance_provenance traces a parent signal across the module boundary; \
                                    query=longest_path returns, for a target (an output port or \
                                    \"flop:<id>\"), one representative longest combinational fan-in path — \
                                    the ordered chain of interior gates (each with its op) realizing \
                                    output_support's cone_depth, ending at a boundary leaf (the witness \
                                    for the scalar cone_depth; structural gate-depth, NOT timing); \
                                    query=node_reach returns, for a node (\"node:<id>\"), its transitive \
                                    combinational fan-OUT — the boundary sinks it reaches (output ports + \
                                    flop D cones + their total) — the transitive complement to node_readers \
                                    and the node-addressed generalization of input_reach; \
                                    query=reach_path returns, for a node (\"node:<id>\"), one representative \
                                    longest combinational fan-OUT path — the ordered gate chain from the \
                                    node to a boundary sink (an output port or \"flop:<id>\") — the forward \
                                    complement to longest_path and the path-witness for node_reach \
                                    (structural gate-depth, NOT timing). \
                                    target = an output port name or \"flop:<id>\" for output_support, a \
                                    source (input name / \"flop:<id>\" Q / \"<instance>.<port>\") for \
                                    input_reach, \"flop:<id>\" for flop_reset_provenance, a module \
                                    name for module_reachability, \"flop:<id>\" for flop_dependencies, \
                                    \"mem:<id>\" for memory_provenance, \"fsm:<id>\" for \
                                    fsm_provenance, \"node:<id>\" for node_drivers / node_readers / \
                                    node_reach / reach_path, a \
                                    child instance name for instance_provenance / instance_input_bindings, \
                                    or an output port name / \"flop:<id>\" for longest_path \
                                    (omit for all). \
                                    Unknown query/target -> -32602. Cached + exposed as \
                                    anvil://artifact/<run_id>/analysis/<query>.",
                    "inputSchema": analyze_schema,
                },
                {
                    "name": "coverage",
                    "title": "Measure Artifact Coverage",
                    "annotations": pure_annotations,
                    "outputSchema": result_schema::document("coverage"),
                    "description": "Return the achieved-coverage readout for the DUT (seed, config): the \
                                    per-knob AND per-category empirical fire rates (fires/attempts) from \
                                    the run's construction-time roll telemetry, plus the gate-kind, \
                                    operand-arity, and combinational-depth histograms (for a hierarchy \
                                    design, aggregated across all child modules). The READ half of \
                                    coverage-steered generation (decision 0023): an outer \
                                    measure->derive->re-steer loop reads this to compute the next \
                                    steering config. SCHEMA-DERIVED from the metrics ANVIL already \
                                    records (no new truth, no tool spawn); the same readout is also \
                                    embedded in the introspect document's coverage_readout section. \
                                    DUT lane only.",
                    "inputSchema": knob_schema,
                },
                {
                    "name": "hunt",
                    "title": "Run Seed Sweep",
                    "annotations": controlled_annotations,
                    "outputSchema": result_schema::hunt(),
                    "description": "Turnkey downstream bug-hunt: fuzz a deterministic seed sweep over the \
                                    DUT (seed, config) knob profile, run the vetted tools on each artifact, \
                                    detect any reject/warning (and, with diff_sim, a cross-simulator trace \
                                    mismatch) on legal-by-construction RTL, auto-minimize each failure, and \
                                    return a structured HuntReport (per-seed verdicts + failures + summary). \
                                    A thin shim over the hunt loop — no detector or minimizer of its own. \
                                    Each failing run_id is cached so anvil://artifact/<run_id>/{sv, \
                                    introspection} resolve for the reproducer; sandboxed + audit-logged; \
                                    no arbitrary shell.",
                    "inputSchema": hunt_schema,
                },
                {
                    "name": "divergence",
                    "title": "Compare Tool Acceptance",
                    "annotations": controlled_annotations,
                    "outputSchema": result_schema::divergence(),
                    "description": "Acceptance-divergence detector: generate the (seed, config) DUT \
                                    artifact, run the selected vetted tools on it, and classify whether \
                                    they DISAGREE on its legality (one accepts while another warns/rejects \
                                    — on legal-by-construction RTL, a real downstream-tool bug). Returns a \
                                    DivergenceReport (per-tool accept/warn/reject verdicts + the classified \
                                    divergences). The complement of diff_sim's cross-simulator trace axis. \
                                    Each divergent run_id is cached so anvil://artifact/<run_id>/{sv, \
                                    introspection} resolve; sandboxed + audit-logged; no arbitrary shell. \
                                    (Sweep many seeds via hunt with divergence=true.)",
                    "inputSchema": divergence_schema,
                },
            ]
        });
        if self.generation_preview {
            preview::restrict_tools(result["tools"].as_array_mut().expect("tool array"));
        }
        result
    }

    fn tools_call(&self, id: Value, params: &Value, stateless: bool, class: RequestClass) -> Value {
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        let arguments = params.get("arguments");
        if self.generation_preview {
            if preview::tool_description(name).is_none() {
                let message = "tool is not available in the generation preview";
                return if stateless {
                    err(id, INVALID_PARAMS, message)
                } else {
                    ok(id, tool_error(message))
                };
            }
            if let Err(message) = preview::check_arguments(name, arguments.unwrap_or(&Value::Null))
            {
                return ok(id, tool_error(message));
            }
        }
        let _slot = match class {
            RequestClass::Artifact | RequestClass::Downstream => match self.shared.try_workload() {
                Some(slot) => Some(slot),
                None => return ok(id, tool_error(BUSY_MESSAGE)),
            },
            RequestClass::Metadata => None,
        };
        let args = arguments.cloned().unwrap_or(json!({}));

        if name == "generate_batch" {
            return match self.run_generate_batch(&args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            };
        }
        if name == "plan_target" {
            return match self.run_plan_target(&args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            };
        }
        if name == "matrix_plan" {
            return match matrix::preview(&args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            };
        }
        if name == "matrix_run" {
            return match matrix::run(self, &args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            };
        }

        // `coverage_gaps` (`AGENT-MCP-EXPANSION.2`) is a pure projection of a
        // recorded tool_matrix report; it takes no `(seed, config)`, so it is
        // dispatched before the knob parse those tools share.
        if name == "coverage_gaps" {
            return match project_coverage_gaps(&args, self.network_client) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            };
        }

        // Lane routing (`AGENT-MCP-EXPANSION.3b`): `generate`/`introspect`
        // accept a `lane` arg (default `dut`). The non-DUT lanes
        // (`microdesign`/`frontend`) take scoped knobs (`n_params`/
        // `n_children`), not the DUT `Config`, so they branch before the
        // shared `config_from_args` parse. The default `dut` lane falls
        // through to the unchanged DUT path below ⇒ byte-identical.
        let lane = args
            .get("lane")
            .and_then(Value::as_str)
            .unwrap_or(introspect::LANE_DUT);
        if name == "generate" {
            return match self.run_generate(lane, &args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            };
        }
        if name == "introspect" && lane != introspect::LANE_DUT {
            let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(0);
            return match self.build_and_cache_lane(lane, seed, &args) {
                Ok((_run_id, doc)) => match serde_json::to_string_pretty(&doc) {
                    Ok(t) => ok(id, tool_json(&t)),
                    Err(e) => ok(id, tool_error(&format!("serialize: {e}"))),
                },
                Err(e) => ok(id, tool_error(&e)),
            };
        }

        // analyze (`SEMANTIC-INTROSPECTION-EXPANSION.2b.2`) queries the DUT IR
        // graph; the non-DUT lanes (microdesign/frontend) carry no gate graph,
        // so reject a non-DUT lane cleanly before the DUT knob parse below.
        if name == "analyze" && lane != introspect::LANE_DUT {
            return ok(
                id,
                tool_error(&format!(
                    "analyze applies to the dut IR lane only (got lane `{lane}`)"
                )),
            );
        }

        // coverage (`COVERAGE-STEERED-GENERATION.2b`) projects the DUT run's
        // roll telemetry + histograms; the non-DUT lanes carry no `Metrics`, so
        // reject a non-DUT lane cleanly, same as `analyze`.
        if name == "coverage" && lane != introspect::LANE_DUT {
            return ok(
                id,
                tool_error(&format!(
                    "coverage applies to the dut lane only (got lane `{lane}`)"
                )),
            );
        }

        let (seed, cfg) = match self.tool_config(&args) {
            Ok(pair) => pair,
            Err(e) => return ok(id, tool_error(&e)),
        };

        match name {
            "analyze" => self.run_analyze(id, seed, &cfg, &args),
            "coverage" => self.run_coverage(id, seed, &cfg),
            "dump_config" => match serde_json::to_string_pretty(&cfg) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&format!("serialize config: {e}"))),
            },
            "introspect" => {
                let artifact = build_artifact(seed, &cfg).and_then(|(sv, doc)| {
                    self.cache_artifact_with_sv(&doc, || Ok(sv))?;
                    Ok(doc)
                });
                let doc = match artifact {
                    Ok(doc) => doc,
                    Err(e) => return ok(id, tool_error(&e.to_string())),
                };
                match serde_json::to_string_pretty(&doc) {
                    Ok(text) => ok(id, tool_json(&text)),
                    Err(e) => ok(id, tool_error(&format!("serialize document: {e}"))),
                }
            }
            "validate" => match self.run_validate(seed, &cfg, &args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            },
            "minimize" => match self.run_minimize(seed, &cfg, &args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            },
            "hunt" => match self.run_hunt(seed, &cfg, &args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            },
            "divergence" => match self.run_divergence(seed, &cfg, &args) {
                Ok(text) => ok(id, tool_json(&text)),
                Err(e) => ok(id, tool_error(&e)),
            },
            other if stateless => err(id, INVALID_PARAMS, &format!("unknown tool: {other}")),
            other => ok(id, tool_error(&format!("unknown tool: {other}"))),
        }
    }

    fn tool_config(&self, args: &Value) -> Result<(u64, Config), String> {
        if self.generation_preview {
            let seed = args["seed"].as_u64().expect("validated preview seed");
            Ok((seed, preview::config(seed)))
        } else {
            config_from_args(args)
        }
    }

    fn run_plan_target(&self, args: &Value) -> Result<String, String> {
        if !args.is_object() {
            return Err("structural target arguments must be a JSON object".into());
        }
        let target =
            TargetRequest::deserialize(args).map_err(|e| format!("invalid target: {e}"))?;
        request_budget::check().map_err(|e| e.to_string())?;
        let TargetPreview {
            report,
            systemverilog,
        } = preview_target(&target).map_err(|e| e.to_string())?;
        request_budget::check().map_err(|e| e.to_string())?;
        let response =
            serde_json::to_string_pretty(&report).map_err(|e| format!("serialize preview: {e}"))?;
        self.cache_artifact_with_sv(&report.introspection, || Ok(systemverilog))
            .map_err(|e| e.to_string())?;
        Ok(response)
    }

    fn run_generate(&self, lane: &str, args: &Value) -> Result<String, String> {
        let level = match args.get("trace") {
            Some(trace) => {
                TraceLevel::deserialize(trace).map_err(|e| format!("invalid trace level: {e}"))?
            }
            None => TraceLevel::None,
        };
        let (summary, trace) =
            generation_trace::capture(level, || self.generation_summary(lane, args));
        let mut summary = summary?;
        if let Some(trace) = trace {
            summary["trace"] = json!(trace);
        }
        serde_json::to_string_pretty(&summary).map_err(|e| format!("serialize summary: {e}"))
    }

    fn generation_summary(&self, lane: &str, args: &Value) -> Result<Value, String> {
        if lane != introspect::LANE_DUT {
            let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(0);
            tracing::info!(seed, lane, "building artifact lane");
            let (run_id, doc) = self.build_and_cache_lane(lane, seed, args)?;
            return Ok(lane_generate_summary(lane, &run_id, &doc));
        }

        let (seed, cfg) = self.tool_config(args)?;
        let (sv, doc) = build_artifact(seed, &cfg).map_err(|e| e.to_string())?;
        self.cache_artifact_with_sv(&doc, || Ok(sv))
            .map_err(|e| e.to_string())?;
        Ok(dut_generate_summary(&doc))
    }

    fn run_generate_batch(&self, args: &Value) -> Result<String, String> {
        let args = GenerateBatchArgs::deserialize(args)
            .map_err(|e| format!("invalid batch arguments: {e}"))?;
        if !(1..=MAX_BATCH_ARTIFACTS).contains(&args.count) {
            return Err(format!("count must be between 1 and {MAX_BATCH_ARTIFACTS}"));
        }
        let (seed, cfg) = resolve_tool_config(
            args.config.unwrap_or_default(),
            args.profile.as_deref(),
            args.seed,
        )?;
        let mut generator = Generator::new(cfg.clone());
        let guard = MemGuard::from_config(&cfg);
        let mut batch = BTreeMap::new();
        let mut summary = Vec::with_capacity(args.count);
        let mut bytes = 0;
        for index in 0..args.count {
            if let Some(reason) = guard.check() {
                return Err(format!(
                    "batch generation stopped before position {index}: {reason}"
                ));
            }
            let (sv, doc) =
                build_artifact_at(seed, &cfg, &mut generator, index).map_err(|e| e.to_string())?;
            let artifact = CachedArtifact::dut(sv, &doc).map_err(|e| e.to_string())?;
            bytes += artifact.sv.len() + artifact.document.len();
            if bytes > MAX_BATCH_BYTES {
                return Err(format!(
                    "batch resource size exceeds {MAX_BATCH_BYTES} bytes"
                ));
            }
            let mut item = dut_generate_summary(&doc);
            item["stream_index"] = json!(index);
            summary.push(item);
            batch.insert(doc.request.run_id, artifact);
            request_budget::progress("Generated a batch artifact.");
        }
        let text = serde_json::to_string_pretty(&json!({
            "seed": seed,
            "artifacts": summary,
        }))
        .map_err(|e| format!("serialize batch summary: {e}"))?;
        request_budget::check().map_err(|e| e.to_string())?;
        let previous = std::mem::replace(
            &mut self.shared.cache.lock().expect("cache lock").batch,
            batch,
        );
        drop(previous);
        Ok(text)
    }

    /// The controlled `validate` tool (`AGENT-INTROSPECTION-MCP.5.2`): run the
    /// selected vetted downstream tools on the `(seed, cfg)` artifact in a
    /// sandboxed temp dir, audit-log the call, and return the structured
    /// report. The sandbox root and tool binaries are fixed here (the OS temp
    /// dir / the standard names) — the agent controls only *which* vetted tools
    /// run and the Yosys mode; there is no arbitrary-path or arbitrary-command
    /// surface.
    fn run_validate(&self, seed: u64, cfg: &Config, args: &Value) -> Result<String, String> {
        let opts = ValidateOptions {
            tools: parse_validate_tools(args)?,
            yosys_mode: parse_yosys_mode_arg(args)?,
            ..ValidateOptions::default()
        };
        let report = downstream::validate_for_mcp(seed, cfg, &opts).map_err(|e| e.to_string())?;

        // Audit-log the reproducible call: the run_id, the seed, and the exact
        // command line of every tool spawned (the verdict too, for triage).
        self.record_audit(json!({
            "tool": "validate",
            "run_id": report.run_id,
            "seed": seed,
            "lane": report.lane,
            "kind": report.kind,
            "top": report.top,
            "commands": report
                .tools
                .iter()
                .map(|t| t.argv.join(" "))
                .collect::<Vec<_>>(),
            "ok": report.ok,
            "declined": report.declined,
        }));

        serde_json::to_string_pretty(&report).map_err(|e| format!("serialize report: {e}"))
    }

    /// The controlled `minimize` tool (`AGENT-INTROSPECTION-MCP.5.3`):
    /// delta-debug the failing `(seed, cfg)` to a smaller failing reproducer,
    /// using the sandboxed `validate` oracle on every candidate. Same
    /// guardrails as `validate` (fixed tool allow-list, fixed OS-temp sandbox,
    /// no arbitrary shell or path) plus a hard oracle-call budget so the search
    /// is bounded. The reproducible call — the minimized config's content
    /// address, the knob reductions, the spent budget, and the surviving tool
    /// command lines — is audit-logged.
    fn run_minimize(&self, seed: u64, cfg: &Config, args: &Value) -> Result<String, String> {
        let max_oracle_calls = parse_max_oracle_calls(args)?;
        let opts = MinimizeOptions {
            validate: ValidateOptions {
                tools: parse_validate_tools(args)?,
                yosys_mode: parse_yosys_mode_arg(args)?,
                ..ValidateOptions::default()
            },
            max_oracle_calls,
        };
        let report = downstream::minimize(seed, cfg, &opts).map_err(|e| e.to_string())?;

        // Audit-log the reproducible call: the minimized config's content
        // address, the seed, what was reduced, the budget spent, and — when the
        // failure survived — the exact command line of every tool that still
        // rejects the minimized artifact.
        let minimized_run_id = introspect::content_run_id("dut", seed, &report.minimized_config);
        let commands: Vec<String> = report
            .final_validation
            .as_ref()
            .map(|r| r.tools.iter().map(|t| t.argv.join(" ")).collect())
            .unwrap_or_default();
        self.record_audit(json!({
            "tool": "minimize",
            "seed": seed,
            "lane": "dut",
            "reproduced_initial": report.reproduced_initial,
            "minimized_run_id": minimized_run_id,
            "reductions": report
                .reductions
                .iter()
                .map(|r| r.knob.clone())
                .collect::<Vec<_>>(),
            "oracle_calls": report.oracle_calls,
            "budget_exhausted": report.budget_exhausted,
            "declined": report.declined,
            "commands": commands,
        }));

        serde_json::to_string_pretty(&report).map_err(|e| format!("serialize report: {e}"))
    }

    /// The controlled `hunt` tool (`BUG-HUNT-ORCHESTRATION.2c`): the turnkey
    /// downstream bug-hunt — fuzz a deterministic seed sweep, run the vetted
    /// tools on each `(seed, cfg)` artifact, detect any reject/warning (and the
    /// optional cross-simulator mismatch), auto-minimize each failure, and return
    /// the structured [`HuntReport`](crate::hunt::HuntReport). A thin shim over
    /// [`hunt::run`] (decision `0018`); it adds no detection and no minimizer of
    /// its own. Same guardrails as `validate`/`minimize` — the fixed tool
    /// allow-list, the OS-temp sandbox (never agent-supplied, decision `0004`),
    /// the RAM guard, and the audit log — inherited by composing through them.
    ///
    /// The MCP path writes **no on-disk reproducer bundle** (`bundle_root =
    /// None`): instead, each failing `run_id` is cached so the existing
    /// `anvil://artifact/<run_id>/{sv,introspection}` resource reads resolve (the
    /// MCP-native artifact mechanism, exactly like `generate`/`introspect` — the
    /// agent never supplies a filesystem path). The on-disk bundle directory is
    /// the `anvil hunt --out` CLI convenience (`.2d`).
    fn run_hunt(&self, seed: u64, cfg: &Config, args: &Value) -> Result<String, String> {
        let req = HuntRequest {
            base_seed: seed,
            seeds: parse_hunt_seeds(args)?,
            config: cfg.clone(),
            validate: ValidateOptions {
                tools: parse_validate_tools(args)?,
                yosys_mode: parse_yosys_mode_arg(args)?,
                ..ValidateOptions::default()
            },
            minimize: parse_bool_arg(args, "minimize", true)?,
            max_oracle_calls: parse_max_oracle_calls(args)?,
            diff_sim: parse_bool_arg(args, "diff_sim", false)?,
            // Acceptance-divergence axis (`ACCEPTANCE-DIVERGENCE-HUNTING.2d`):
            // when set, a finding whose tools disagree is refined to
            // `detection=acceptance_divergence` (default-off ⇒ byte-identical).
            divergence: parse_bool_arg(args, "divergence", false)?,
            // The MCP path never writes an on-disk bundle (decision `0004`: the
            // agent supplies no filesystem path); reproducer artifacts are served
            // from the cache as `anvil://…` resources instead.
            bundle_root: None,
        };
        let report = hunt::run(&req).map_err(|e| e.to_string())?;
        self.publish_hunt_report(cfg, &report)
    }

    fn publish_hunt_report(&self, cfg: &Config, report: &HuntReport) -> Result<String, String> {
        self.cache_hunt_failures(cfg, report)
            .map_err(|e| e.to_string())?;

        // Audit-log the sweep: the parameters + summary + each finding's seed /
        // run_id / failing tool / detection kind.
        self.record_audit(json!({
            "tool": "hunt",
            "base_seed": report.base_seed,
            "seeds": report.seeds,
            "lane": report.lane,
            "n_clean": report.summary.n_clean,
            "n_failures": report.summary.n_failures,
            "n_declined": report.summary.n_declined,
            "n_reproduced": report.summary.n_reproduced,
            "diff_sim": report.summary.diff_sim,
            "failures": report
                .failures
                .iter()
                .map(|f| {
                    json!({
                        "seed": f.seed,
                        "run_id": f.run_id,
                        "failing_tool": f.failing_tool,
                        "detection": f.detection,
                    })
                })
                .collect::<Vec<_>>(),
        }));

        serde_json::to_string_pretty(report).map_err(|e| format!("serialize report: {e}"))
    }

    /// Cache each finding's emitted RTL and any confirmed smaller reproducer.
    /// Regeneration from `(seed, knobs)` uses the same content address.
    fn cache_hunt_failures(&self, base_cfg: &Config, report: &HuntReport) -> io::Result<()> {
        for f in &report.failures {
            request_budget::check()?;
            // Introspection calls the emitter. An invalid circuit never has RTL.
            if f.detection == hunt::GENERATOR_INVALID_ARTIFACT {
                continue;
            }
            // The originally-detected artifact: the base knob profile stamped
            // with this finding's seed (the sweep's per-iteration config).
            let mut original = base_cfg.clone();
            original.seed = f.seed;
            self.cache_artifact(&downstream::introspect_dut_artifact(f.seed, &original))?;

            // The minimized reproducer, when minimize confirmed it still fails.
            if let Some(m) = &f.minimized {
                if m.reproduced_initial {
                    request_budget::check()?;
                    self.cache_artifact(&downstream::introspect_dut_artifact(
                        f.seed,
                        &m.minimized_config,
                    ))?;
                }
            }
        }
        Ok(())
    }

    /// The controlled `divergence` tool (`ACCEPTANCE-DIVERGENCE-HUNTING.2d`): the
    /// acceptance-divergence detector. Generate the `(seed, cfg)` DUT artifact into
    /// a sandboxed temp dir, run the selected vetted tools on it, and classify
    /// whether they **disagree** on its legality (one accepts while another
    /// warns/rejects — on legal-by-construction RTL, a real downstream-tool bug).
    /// A thin shim over [`divergence::run`] (decision `0019`); it adds no detector
    /// of its own and composes the *same* hardened `downstream::validate`
    /// orchestration, so it inherits `validate`'s allow-list / OS-temp sandbox /
    /// RAM-guard discipline (decision `0004`). When the artifact diverged, its
    /// content-addressed `run_id` is cached so
    /// `anvil://artifact/<run_id>/{sv,introspection}` resolve for the reproducer
    /// (the MCP-native artifact mechanism — the agent supplies no filesystem path).
    /// The reproducible call is audit-logged.
    fn run_divergence(&self, seed: u64, cfg: &Config, args: &Value) -> Result<String, String> {
        let opts = DivergenceOptions {
            validate: ValidateOptions {
                tools: parse_validate_tools(args)?,
                yosys_mode: parse_yosys_mode_arg(args)?,
                ..ValidateOptions::default()
            },
            // The MCP `divergence` tool drives the multi-tool same-version axis;
            // the tool-version-vs-version specs (`.2e`) are a library surface, not
            // yet exposed over MCP (a caller-supplied-binary surface needs its own
            // allow-list decision — recorded for `.2f`/follow-up).
            tool_specs: vec![],
        };
        let report = divergence::run(seed, cfg, &opts).map_err(|e| e.to_string())?;

        // Cache the divergent artifact's run_id (its content address) so the agent
        // can read anvil://artifact/<run_id>/{sv,introspection} for the reproducer.
        // Only when it diverged — the all-agree steady state is not a finding.
        if report.diverged {
            request_budget::check().map_err(|e| e.to_string())?;
            self.cache_artifact(&downstream::introspect_dut_artifact(seed, cfg))
                .map_err(|e| e.to_string())?;
        }

        // Audit-log the reproducible call: the run_id, the seed, the per-tool
        // verdicts, and the classified divergences (for triage).
        self.record_audit(json!({
            "tool": "divergence",
            "run_id": report.run_id,
            "seed": seed,
            "lane": report.lane,
            "kind": report.kind,
            "top": report.top,
            "diverged": report.diverged,
            "verdicts": serde_json::to_value(&report.verdicts).unwrap_or(Value::Null),
            "divergences": serde_json::to_value(&report.divergences).unwrap_or(Value::Null),
            "declined": report.declined,
        }));

        serde_json::to_string_pretty(&report).map_err(|e| format!("serialize report: {e}"))
    }

    /// The pure `analyze` tool (`SEMANTIC-INTROSPECTION-EXPANSION.2b.2`):
    /// answer a derived-relation query over the DUT `(seed, cfg)` IR graph.
    /// Pure — it regenerates the artifact (deterministic) and traverses the IR;
    /// no filesystem, no spawn (unlike `validate`/`minimize`). Returns the full
    /// JSON-RPC response: a tool result carrying the
    /// [`DerivedAnalysisDocument`](introspect::DerivedAnalysisDocument), or a
    /// `-32602` protocol error for an unknown query kind or target (the
    /// `prompts/get` validation precedent). The analysis is cached under
    /// `anvil://artifact/<run_id>/analysis/<query>`.
    fn run_analyze(&self, id: Value, seed: u64, cfg: &Config, args: &Value) -> Value {
        let query = args
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or(introspect::analyze::QUERY_OUTPUT_SUPPORT);
        if !introspect::analyze::supported_query_kinds().contains(&query) {
            return err(
                id,
                INVALID_PARAMS,
                &format!(
                    "unknown query kind `{query}`; supported: {:?}",
                    introspect::analyze::supported_query_kinds()
                ),
            );
        }
        let target = args.get("target").and_then(Value::as_str);

        // Regenerate the artifact (deterministic ⇒ the same one the run_id
        // addresses) and project the requested relation off its IR graph. The
        // `query` is already validated against `supported_query_kinds()` above,
        // so the `_` arm is `output_support` (the only other supported kind).
        let mut gen = Generator::new(cfg.clone());
        let (analysis, doc) = if cfg.effective_hierarchy_depth_range().is_some() {
            let design = gen.generate_design();
            if request_budget::check().is_err() {
                return ok(id, tool_error(request_budget::EXPIRED));
            }
            let analysis = match query {
                introspect::analyze::QUERY_INPUT_REACH => {
                    introspect::analyze::design_input_reach(&design, target)
                }
                introspect::analyze::QUERY_FLOP_RESET_PROVENANCE => {
                    introspect::analyze::design_flop_provenance(&design, target)
                }
                introspect::analyze::QUERY_MODULE_REACHABILITY => {
                    introspect::analyze::design_module_reachability(&design, target)
                }
                introspect::analyze::QUERY_FLOP_DEPENDENCIES => {
                    introspect::analyze::design_flop_dependencies(&design, target)
                }
                introspect::analyze::QUERY_MEMORY_PROVENANCE => {
                    introspect::analyze::design_memory_provenance(&design, target)
                }
                introspect::analyze::QUERY_FSM_PROVENANCE => {
                    introspect::analyze::design_fsm_provenance(&design, target)
                }
                introspect::analyze::QUERY_NODE_DRIVERS => {
                    introspect::analyze::design_node_drivers(&design, target)
                }
                introspect::analyze::QUERY_NODE_READERS => {
                    introspect::analyze::design_node_readers(&design, target)
                }
                introspect::analyze::QUERY_INSTANCE_PROVENANCE => {
                    introspect::analyze::design_instance_provenance(&design, target)
                }
                introspect::analyze::QUERY_INSTANCE_INPUT_BINDINGS => {
                    introspect::analyze::design_instance_input_bindings(&design, target)
                }
                introspect::analyze::QUERY_LONGEST_PATH => {
                    introspect::analyze::design_longest_path(&design, target)
                }
                introspect::analyze::QUERY_NODE_REACH => {
                    introspect::analyze::design_node_reach(&design, target)
                }
                introspect::analyze::QUERY_REACH_PATH => {
                    introspect::analyze::design_reach_path(&design, target)
                }
                _ => introspect::analyze::design_support_cones(&design, target),
            };
            let doc = introspect::design_document(seed, cfg, &design);
            (analysis, doc)
        } else {
            let m = gen.generate_module();
            if request_budget::check().is_err() {
                return ok(id, tool_error(request_budget::EXPIRED));
            }
            let analysis = match query {
                introspect::analyze::QUERY_INPUT_REACH => {
                    introspect::analyze::module_input_reach(&m, target)
                }
                introspect::analyze::QUERY_FLOP_RESET_PROVENANCE => {
                    introspect::analyze::module_flop_provenance(&m, target)
                }
                introspect::analyze::QUERY_MODULE_REACHABILITY => {
                    introspect::analyze::module_module_reachability(&m, target)
                }
                introspect::analyze::QUERY_FLOP_DEPENDENCIES => {
                    introspect::analyze::module_flop_dependencies(&m, target)
                }
                introspect::analyze::QUERY_MEMORY_PROVENANCE => {
                    introspect::analyze::module_memory_provenance(&m, target)
                }
                introspect::analyze::QUERY_FSM_PROVENANCE => {
                    introspect::analyze::module_fsm_provenance(&m, target)
                }
                introspect::analyze::QUERY_NODE_DRIVERS => {
                    introspect::analyze::module_node_drivers(&m, target)
                }
                introspect::analyze::QUERY_NODE_READERS => {
                    introspect::analyze::module_node_readers(&m, target)
                }
                introspect::analyze::QUERY_INSTANCE_PROVENANCE => {
                    introspect::analyze::module_instance_provenance(&m, target)
                }
                introspect::analyze::QUERY_INSTANCE_INPUT_BINDINGS => {
                    introspect::analyze::module_instance_input_bindings(&m, target)
                }
                introspect::analyze::QUERY_LONGEST_PATH => {
                    introspect::analyze::module_longest_path(&m, target)
                }
                introspect::analyze::QUERY_NODE_REACH => {
                    introspect::analyze::module_node_reach(&m, target)
                }
                introspect::analyze::QUERY_REACH_PATH => {
                    introspect::analyze::module_reach_path(&m, target)
                }
                _ => introspect::analyze::module_support_cones(&m, target),
            };
            let doc = introspect::module_document(seed, cfg, &m);
            (analysis, doc)
        };

        // An explicit but unresolvable target yields no result (a resolvable
        // target always yields exactly one, even when empty), so surface it as
        // `-32602` — matching `prompts/get`'s unknown-argument handling. Each
        // query populates exactly one result vec, so check the one this kind fills.
        if let Some(t) = target {
            let empty = match query {
                introspect::analyze::QUERY_INPUT_REACH => analysis.reach_results.is_empty(),
                introspect::analyze::QUERY_FLOP_RESET_PROVENANCE => {
                    analysis.flop_provenance.is_empty()
                }
                introspect::analyze::QUERY_MODULE_REACHABILITY => {
                    analysis.module_reachability.is_empty()
                }
                introspect::analyze::QUERY_FLOP_DEPENDENCIES => {
                    analysis.flop_dependencies.is_empty()
                }
                introspect::analyze::QUERY_MEMORY_PROVENANCE => {
                    analysis.memory_provenance.is_empty()
                }
                introspect::analyze::QUERY_FSM_PROVENANCE => analysis.fsm_provenance.is_empty(),
                introspect::analyze::QUERY_NODE_DRIVERS => analysis.node_drivers.is_empty(),
                introspect::analyze::QUERY_NODE_READERS => analysis.node_readers.is_empty(),
                introspect::analyze::QUERY_INSTANCE_PROVENANCE => {
                    analysis.instance_provenance.is_empty()
                }
                introspect::analyze::QUERY_INSTANCE_INPUT_BINDINGS => {
                    analysis.instance_input_bindings.is_empty()
                }
                introspect::analyze::QUERY_LONGEST_PATH => analysis.longest_path.is_empty(),
                introspect::analyze::QUERY_NODE_REACH => analysis.node_reach.is_empty(),
                introspect::analyze::QUERY_REACH_PATH => analysis.reach_path.is_empty(),
                _ => analysis.results.is_empty(),
            };
            if empty {
                return err(
                    id,
                    INVALID_PARAMS,
                    &format!("unknown target `{t}` for query `{query}`"),
                );
            }
        }

        let analysis_doc = introspect::derived_analysis_document(&doc, analysis);
        // Cache the base artifact (so its sv/introspection resources exist) and
        // stash the analysis under anvil://artifact/<run_id>/analysis/<query>.
        let run_id = match self.cache_artifact(&doc) {
            Ok(run_id) => run_id,
            Err(e) => return ok(id, tool_error(&e.to_string())),
        };
        let analysis_value = serde_json::to_value(&analysis_doc).unwrap_or(Value::Null);
        if request_budget::check().is_err() {
            return ok(id, tool_error(request_budget::EXPIRED));
        }
        let previous = self
            .shared
            .cache
            .lock()
            .expect("cache lock")
            .standalone
            .get_mut(&run_id)
            .expect("base artifact just cached")
            .analyses
            .insert(query.to_string(), Arc::new(analysis_value));
        drop(previous);
        match analysis_doc.to_json_pretty() {
            Ok(text) => ok(id, tool_json(&text)),
            Err(e) => ok(id, tool_error(&format!("serialize analysis: {e}"))),
        }
    }

    /// The pure `coverage` tool (`COVERAGE-STEERED-GENERATION.2b`): return the
    /// achieved-coverage readout for the DUT `(seed, cfg)` artifact. Pure — it
    /// regenerates the artifact (deterministic ⇒ the same one the `run_id`
    /// addresses) and reuses the readout already embedded in its introspection
    /// document (one projection, not two — `feedback_full_factorization`), then
    /// wraps it in the introspection envelope as a
    /// [`CoverageDocument`](introspect::CoverageDocument). The base artifact is
    /// cached so its `sv` / `introspection` resources resolve. No filesystem, no
    /// spawn (unlike `validate` / `minimize`).
    fn run_coverage(&self, id: Value, seed: u64, cfg: &Config) -> Value {
        let (sv, doc) = match build_artifact(seed, cfg) {
            Ok(artifact) => artifact,
            Err(e) => return ok(id, tool_error(&e.to_string())),
        };
        // The readout is computed once, inside `module_document` /
        // `design_document`, and embedded in the document — reuse it rather than
        // recompute, so the standalone `coverage` document and the embedded
        // `coverage_readout` section can never disagree.
        let readout = doc
            .introspection
            .coverage_readout
            .clone()
            .unwrap_or_default();
        let coverage_doc = introspect::coverage_document(&doc, readout);
        if let Err(e) = self.cache_artifact_with_sv(&doc, || Ok(sv)) {
            return ok(id, tool_error(&e.to_string()));
        }
        match coverage_doc.to_json_pretty() {
            Ok(text) => ok(id, tool_json(&text)),
            Err(e) => ok(id, tool_error(&format!("serialize coverage: {e}"))),
        }
    }

    /// Build the artifact for `(seed, cfg)`, store it in the content-addressed
    /// cache keyed by the document's `run_id`, and return that `run_id`.
    fn cache_artifact(&self, doc: &introspect::IntrospectionDocument) -> io::Result<String> {
        self.cache_artifact_with_sv(doc, || rebuild_sv_for(doc))
    }

    fn cache_artifact_with_sv(
        &self,
        doc: &introspect::IntrospectionDocument,
        sv: impl FnOnce() -> io::Result<String>,
    ) -> io::Result<String> {
        request_budget::check()?;
        let run_id = doc.request.run_id.clone();
        // Only the admitted workload writes. Build and serialize before taking
        // the lock so content readers can continue during generation.
        if !self
            .shared
            .cache
            .lock()
            .expect("cache lock")
            .standalone
            .contains_key(&run_id)
        {
            let artifact = CachedArtifact::dut(sv()?, doc)?;
            request_budget::check()?;
            let mut cache = self.shared.cache.lock().expect("cache lock");
            if self.generation_preview {
                cache.standalone.clear();
            }
            cache.standalone.insert(run_id.clone(), artifact);
        }
        request_budget::progress("Generated artifact is available.");
        Ok(run_id)
    }

    /// Build + cache a non-DUT lane artifact (`microdesign` / `frontend`)
    /// and return `(run_id, introspection document)`
    /// (`AGENT-MCP-EXPANSION.3b`). Routes through the umbrella
    /// [`ArtifactLane`], whose `generate(seed)` IS the same rules-first
    /// generator the Phase 7/8 parity gates validated — no second generator
    /// path. The lane's manifest is cached and exposed as the
    /// `anvil://artifact/<run_id>/manifest` resource; the introspection
    /// document points at it (schema §6.6) rather than inlining it.
    fn build_and_cache_lane(
        &self,
        lane: &str,
        seed: u64,
        args: &Value,
    ) -> Result<(String, Value), String> {
        let (artifact, knobs, kind) = generate_lane_artifact(lane, seed, args)?;
        request_budget::check().map_err(|e| e.to_string())?;
        // Non-DUT lanes always carry a manifest (typed `Some` in the umbrella).
        let manifest = artifact
            .manifest
            .clone()
            .ok_or_else(|| format!("lane `{lane}` produced no manifest"))?;
        // Parse the manifest once: the parsed facts are inlined in the payload
        // (schema §6.5) and the raw string is served as the manifest resource.
        let manifest_facts: Value = serde_json::from_str(&manifest)
            .map_err(|e| format!("lane `{lane}` manifest is not valid JSON: {e}"))?;
        let top = manifest_top(&manifest);
        let run_id = introspect::content_run_id_for_knobs(lane, seed, &knobs.to_string());
        let doc = introspect::manifest_lane_document(
            lane,
            kind,
            seed,
            &knobs,
            top.as_deref(),
            &run_id,
            artifact.sv.len(),
            &manifest_facts,
            manifest.len(),
        );
        let artifact = CachedArtifact {
            kind: kind.to_string(),
            top: top.unwrap_or_default(),
            sv: Arc::new(artifact.sv),
            document: Arc::new(
                serde_json::to_string_pretty(&doc)
                    .map_err(|e| format!("serialize document: {e}"))?,
            ),
            manifest: Some(Arc::new(manifest)),
            has_output_assignment_header: false,
            analyses: BTreeMap::new(),
        };
        request_budget::check().map_err(|e| e.to_string())?;
        {
            self.shared
                .cache
                .lock()
                .expect("cache lock")
                .standalone
                .entry(run_id.clone())
                .or_insert(artifact);
        }
        request_budget::progress("Generated artifact is available.");
        Ok((run_id, doc))
    }

    fn resources_list(&self) -> Value {
        let mut resources = vec![
            json!({
                "uri": "anvil://catalog/knobs",
                "name": "knob catalog (default Config)",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "anvil://catalog/lanes",
                "name": "artifact lane catalog",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "anvil://catalog/adapters",
                "name": "downstream adapter catalog (id/binary/present/supports_facts)",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "anvil://catalog/presets",
                "name": "knob preset registry (--profile bundles: name/description/overrides)",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "anvil://catalog/knob-schema",
                "name": "per-knob catalog (name/group/type/default/validation/cli_flag/config_only)",
                "mimeType": "application/json",
            }),
            json!({
                "uri": matrix::GATE_CATALOG_URI,
                "name": "matrix gate catalog (flag/scenario_set/unit_floor)",
                "mimeType": "application/json",
            }),
            json!({
                "uri": "anvil://audit/log",
                "name": "validate audit log",
                "mimeType": "application/json",
            }),
        ];
        let artifacts = {
            let cache = self.shared.cache.lock().expect("cache lock");
            let mut artifacts = cache.batch.clone();
            artifacts.extend(cache.standalone.clone());
            artifacts
        };
        for (run_id, art) in &artifacts {
            resources.push(json!({
                "uri": introspect::artifact_resource_uri(run_id, introspect::ARTIFACT_PART_SV),
                "name": format!("{} {} SystemVerilog", art.kind, art.top),
                "mimeType": "text/x-systemverilog",
            }));
            resources.push(json!({
                "uri": introspect::artifact_resource_uri(
                    run_id,
                    introspect::ARTIFACT_PART_INTROSPECTION,
                ),
                "name": format!("{} {} introspection", art.kind, art.top),
                "mimeType": "application/json",
            }));
            // Non-DUT lanes (`AGENT-MCP-EXPANSION.3b`) carry an expected-facts
            // manifest, exposed as its own resource (schema §6.6).
            if art.manifest.is_some() {
                resources.push(json!({
                    "uri": introspect::artifact_resource_uri(
                        run_id,
                        introspect::ARTIFACT_PART_MANIFEST,
                    ),
                    "name": format!("{} {} expected-facts manifest", art.kind, art.top),
                    "mimeType": "application/json",
                }));
            }
            if art.has_output_assignment_header {
                resources.push(json!({
                    "uri": introspect::output_assignment_header_uri(run_id),
                    "name": emit::OUTPUT_ASSIGNMENT_HEADER,
                    "mimeType": "text/x-systemverilog",
                }));
            }
            // Derived-relation analyses (`SEMANTIC-INTROSPECTION-EXPANSION.2b.2`).
            for query in art.analyses.keys() {
                resources.push(json!({
                    "uri": artifact_analysis_uri(run_id, query),
                    "name": format!("{} {} {query} analysis", art.kind, art.top),
                    "mimeType": "application/json",
                }));
            }
        }
        if self.generation_preview {
            resources.retain(|entry| {
                entry["uri"]
                    .as_str()
                    .is_some_and(preview::allows_artifact_resource)
            });
        }
        json!({ "resources": resources })
    }

    fn resources_read(&self, id: Value, params: &Value) -> Value {
        let uri = match params.get("uri").and_then(Value::as_str) {
            Some(u) => u,
            None => return err(id, INVALID_PARAMS, "resources/read requires a `uri`"),
        };
        if self.generation_preview && !preview::allows_artifact_resource(uri) {
            return err(
                id,
                INVALID_PARAMS,
                "resource is not available in the generation preview",
            );
        }

        let (mime, text) = match uri {
            "anvil://catalog/knobs" => (
                "application/json",
                serde_json::to_string_pretty(&Config::default()).unwrap_or_default(),
            ),
            "anvil://catalog/lanes" => (
                "application/json",
                serde_json::to_string_pretty(&json!({
                    "default": "dut",
                    "lanes": [
                        { "name": "dut", "description": "DUT synthesizable RTL (Phases 1-6)." },
                        { "name": "microdesign", "description": "Oracle-backed micro-design (Phase 7)." },
                        { "name": "frontend", "description": "Source-level frontend/elaboration accept (Phase 8)." },
                    ]
                }))
                .unwrap_or_default(),
            ),
            // The downstream adapter catalog
            // (`DOWNSTREAM-ADAPTER-EXPANSION.2a.2`, decision `0017`): a
            // SCHEMA-DERIVED projection of the closed `downstream::adapters()`
            // registry + a live install-state probe, so an agent can discover
            // which downstream tools exist and which are installed over the API
            // alone. A missing tool reports `present: false` (a friendly no-op
            // everywhere it is used), never a hard failure.
            "anvil://catalog/adapters" => {
                // This particular read probes live binaries. Share the slot
                // used by tools so probes never overlap another workload.
                let Some(_slot) = self.shared.try_workload() else {
                    return err(id, SERVER_BUSY, BUSY_MESSAGE);
                };
                (
                    "application/json",
                    serde_json::to_string_pretty(&json!({
                        "adapters": downstream::adapter_catalog(),
                    }))
                    .unwrap_or_default(),
                )
            }
            // KNOB-ERGONOMICS-AND-PRESETS.2b.2a — the preset registry projected
            // for discovery (decision `0017`): each `--profile` bundle's name,
            // description, and the exact knob overrides it sets.
            "anvil://catalog/presets" => (
                "application/json",
                serde_json::to_string_pretty(&crate::config::presets_catalog()).unwrap_or_default(),
            ),
            // KNOB-ERGONOMICS-AND-PRESETS.2b.2b — the SCHEMA-DERIVED per-knob
            // catalog (decision `0017`): name/group/type/default/validation +
            // whether the knob has a CLI flag, projected from the `Config` /
            // `Overrides` serde shape. The raw `anvil://catalog/knobs` (a bare
            // `Config::default()` dump) is kept untouched alongside it.
            "anvil://catalog/knob-schema" => (
                "application/json",
                serde_json::to_string_pretty(&json!({ "knobs": crate::config::knob_catalog() }))
                    .unwrap_or_default(),
            ),
            matrix::GATE_CATALOG_URI => (
                "application/json",
                serde_json::to_string_pretty(&matrix::gate_catalog()).unwrap_or_default(),
            ),
            "anvil://audit/log" => {
                let records = self.shared.audit.lock().expect("audit lock").clone();
                let records: Vec<_> = records.iter().map(Arc::as_ref).collect();
                ("application/json", serde_json::to_string_pretty(&records).unwrap_or_default())
            }
            other => match parse_artifact_uri(other) {
                Some((run_id, part)) => match self.cached_artifact(run_id) {
                    Some(art) if part == introspect::ARTIFACT_PART_SV => {
                        ("text/x-systemverilog", art.sv.as_ref().clone())
                    }
                    Some(art)
                        if art.has_output_assignment_header
                            && part.strip_prefix(introspect::ARTIFACT_PART_INCLUDE_PREFIX)
                                == Some(emit::OUTPUT_ASSIGNMENT_HEADER) =>
                    {
                        ("text/x-systemverilog", emit::OUTPUT_ASSIGNMENT_HEADER_SOURCE.to_string())
                    }
                    Some(art) if part == introspect::ARTIFACT_PART_INTROSPECTION => (
                        "application/json",
                        art.document.as_ref().clone(),
                    ),
                    Some(art) if part == introspect::ARTIFACT_PART_MANIFEST => match &art.manifest {
                        Some(m) => ("application/json", m.as_ref().clone()),
                        None => {
                            return err(
                                id,
                                INVALID_PARAMS,
                                &format!("artifact `{other}` has no manifest (DUT lane)"),
                            )
                        }
                    },
                    // `anvil://artifact/<run_id>/analysis/<query>`
                    // (`SEMANTIC-INTROSPECTION-EXPANSION.2b.2`).
                    Some(art) if part.starts_with(introspect::ARTIFACT_PART_ANALYSIS_PREFIX) => {
                        let query = part
                            .strip_prefix(introspect::ARTIFACT_PART_ANALYSIS_PREFIX)
                            .unwrap_or("");
                        match art.analyses.get(query) {
                            Some(a) => (
                                "application/json",
                                serde_json::to_string_pretty(a.as_ref()).unwrap_or_default(),
                            ),
                            None => {
                                return err(
                                    id,
                                    INVALID_PARAMS,
                                    &format!(
                                        "no `{query}` analysis for `{other}` (call analyze first)"
                                    ),
                                )
                            }
                        }
                    }
                    Some(_) => {
                        return err(id, INVALID_PARAMS, &format!("unknown artifact part in `{other}`"))
                    }
                    None => {
                        return err(
                            id,
                            INVALID_PARAMS,
                            &format!("no cached artifact for `{other}` (generate or replay it first)"),
                        )
                    }
                },
                None => return err(id, INVALID_PARAMS, &format!("unknown resource uri `{other}`")),
            },
        };

        ok(
            id,
            json!({ "contents": [ { "uri": uri, "mimeType": mime, "text": text } ] }),
        )
    }
}

/// Decode tool arguments into `(seed, validated Config)`. `config` (when
/// present) must be a **full** effective Config (as emitted by `dump_config`),
/// because `Config` has no partial-deserialize defaults; omit it for the
/// defaults. `seed` overrides `config.seed`.
fn config_from_args(args: &Value) -> Result<(u64, Config), String> {
    let base = match args.get("config") {
        Some(c) if !c.is_null() => serde_json::from_value::<Config>(c.clone())
            .map_err(|e| format!("invalid config: {e}"))?,
        _ => Config::default(),
    };
    resolve_tool_config(
        base,
        args.get("profile").and_then(Value::as_str),
        args.get("seed").and_then(Value::as_u64),
    )
}

fn target_request_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "seed": { "type": "integer", "minimum": 0, "maximum": u64::MAX, "default": 0 },
            "memory_form": {
                "enum": [MemoryForm::Legacy, MemoryForm::AsyncRead, MemoryForm::ByteWrite,
                         MemoryForm::TrueDualPort, null],
                "description": "Standalone memory form. Choose at most one memory or FSM motif."
            },
            "fsm_output": {
                "enum": [FsmOutput::Moore, FsmOutput::Mealy, null],
                "description": "Standalone state machine output style."
            },
            "hierarchy": {
                "type": "boolean", "default": false,
                "description": "Preview the deep-hierarchy preset. Combine this goal only with seed."
            },
            "stateful_logic": {
                "type": "boolean", "default": false,
                "description": "Add XOR logic around the selected memory or state machine."
            },
            "output_width": {
                "type": ["integer", "null"], "minimum": 1, "maximum": u32::MAX,
                "description": "Desired width in bits of each standalone output."
            },
            "num_outputs": {
                "type": ["integer", "null"], "minimum": 0, "maximum": u32::MAX,
                "description": "Desired count of standalone output ports."
            },
            "max_gates": {
                "type": ["integer", "null"], "minimum": 0, "maximum": usize::MAX,
                "description": "Compare the observed standalone gate count with this upper bound."
            },
            "max_gate_depth": {
                "type": ["integer", "null"], "minimum": 0, "maximum": u32::MAX,
                "description": "Compare standalone combinational gate depth with this upper bound."
            },
            "min_fanout": {
                "type": ["integer", "null"], "minimum": 0, "maximum": usize::MAX,
                "description": "Compare the largest observed standalone fanout with this lower bound."
            }
        }
    })
}

fn resolve_tool_config(
    base: Config,
    profile: Option<&str>,
    seed: Option<u64>,
) -> Result<(u64, Config), String> {
    let seed = seed.unwrap_or(base.seed);
    // KNOB-ERGONOMICS-AND-PRESETS.2b.2a — the MCP `profile` input routes through
    // the SAME shared resolver the CLI uses (`resolve_config`): `config` is the
    // full base, the named preset layers on top. The MCP first cut has no
    // per-knob explicit overrides above the preset (so `Overrides::default()`),
    // matching decision `0021`. An unknown profile surfaces as a tool error.
    let cfg =
        crate::config::resolve_config(base, profile, &crate::config::Overrides::default(), seed)
            .map_err(|e| e.to_string())?;
    Ok((seed, cfg))
}

/// Generate a non-DUT lane artifact through the umbrella
/// [`ArtifactLane`] (`AGENT-MCP-EXPANSION.3b`). Returns the
/// [`LaneArtifact`](umbrella::LaneArtifact), the scoped-knob echo (a
/// deterministic JSON object fed to the content address + the introspection
/// `request.knobs`), and the artifact `kind`. The lane impls IS the same
/// rules-first generator the Phase 7/8 parity gates validated — no second
/// generator path is introduced.
fn generate_lane_artifact(
    lane: &str,
    seed: u64,
    args: &Value,
) -> Result<(umbrella::LaneArtifact, Value, &'static str), String> {
    match lane {
        introspect::LANE_MICRODESIGN => {
            let n_params = parse_usize_arg(args, "n_params", DEFAULT_LANE_N_PARAMS)?;
            let knobs = json!({ "n_params": n_params });
            let artifact = umbrella::MicrodesignLane::new(n_params)
                .generate(seed)
                .map_err(|e| format!("microdesign lane error: {e:?}"))?;
            Ok((artifact, knobs, "microdesign"))
        }
        introspect::LANE_FRONTEND => {
            let n_params = parse_usize_arg(args, "n_params", DEFAULT_LANE_N_PARAMS)?;
            let n_children = parse_usize_arg(args, "n_children", DEFAULT_LANE_N_CHILDREN)?;
            let knobs = json!({ "n_params": n_params, "n_children": n_children });
            let artifact = umbrella::FrontendLane::new(n_params, n_children)
                .generate(seed)
                .map_err(|e| format!("frontend lane error: {e:?}"))?;
            Ok((artifact, knobs, "frontend"))
        }
        other => Err(format!(
            "unknown lane '{other}': allowed = dut, microdesign, frontend"
        )),
    }
}

/// Parse an optional non-negative integer tool argument, defaulting when
/// absent/null. A non-integer (or negative) value is a clean error, never a
/// silent default.
fn parse_usize_arg(args: &Value, key: &str, default: usize) -> Result<usize, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v
                .as_u64()
                .ok_or_else(|| format!("`{key}` must be a non-negative integer"))?;
            usize::try_from(n).map_err(|_| format!("`{key}` is too large"))
        }
    }
}

/// Read the `top` module name out of a lane's expected-facts manifest JSON.
/// Both non-DUT manifests carry a `top: String`; absent/non-string ⇒ `None`.
/// A plain key read of an already-built manifest — no recomputation.
fn manifest_top(manifest_json: &str) -> Option<String> {
    serde_json::from_str::<Value>(manifest_json)
        .ok()?
        .get("top")?
        .as_str()
        .map(str::to_string)
}

/// Build the `generate`-tool summary for a non-DUT lane artifact: the same
/// shape the DUT `generate` returns, plus the `manifest` resource URI.
fn lane_generate_summary(lane: &str, run_id: &str, doc: &Value) -> Value {
    json!({
        "run_id": run_id,
        "lane": lane,
        "kind": doc["artifact"]["kind"],
        "top": doc["artifact"]["top"],
        "resources": {
            "sv": introspect::artifact_resource_uri(run_id, introspect::ARTIFACT_PART_SV),
            "introspection": introspect::artifact_resource_uri(
                run_id,
                introspect::ARTIFACT_PART_INTROSPECTION,
            ),
            "manifest": introspect::artifact_resource_uri(
                run_id,
                introspect::ARTIFACT_PART_MANIFEST,
            ),
        }
    })
}

fn dut_generate_summary(doc: &introspect::IntrospectionDocument) -> Value {
    let run_id = &doc.request.run_id;
    let mut summary = json!({
        "run_id": run_id,
        "lane": doc.lane,
        "kind": doc.artifact.kind,
        "top": doc.artifact.top,
        "resources": {
            "sv": doc.artifact.sv.uri,
            "introspection": introspect::artifact_resource_uri(
                run_id,
                introspect::ARTIFACT_PART_INTROSPECTION,
            ),
        },
    });
    if let Some(path) = &doc.artifact.grouped_sv_path {
        summary["grouped_sv_path"] = json!(path);
    }
    if !doc.artifact.include_files.is_empty() {
        let includes: BTreeMap<_, _> = doc
            .artifact
            .include_files
            .iter()
            .map(|(name, resource)| (name, &resource.uri))
            .collect();
        summary["resources"]["include_files"] = json!(includes);
    }
    summary
}

/// Build the DUT artifact and its introspection document for `(seed, cfg)`.
/// Mirrors the CLI single-artifact dispatch (`hierarchical` ⇒ design).
fn build_artifact(
    seed: u64,
    cfg: &Config,
) -> io::Result<(String, introspect::IntrospectionDocument)> {
    build_artifact_at(seed, cfg, &mut Generator::new(cfg.clone()), 0)
}

fn build_artifact_at(
    seed: u64,
    cfg: &Config,
    generator: &mut Generator,
    stream_index: usize,
) -> io::Result<(String, introspect::IntrospectionDocument)> {
    request_budget::check()?;
    if cfg.effective_hierarchy_depth_range().is_some() {
        let design = generator.generate_design();
        request_budget::check()?;
        crate::ir::validate::validate_design(&design)
            .map_err(|e| io::Error::other(e.to_string()))?;
        let sv = emit::to_sv_design_versioned(&design, cfg.sv_version);
        request_budget::check()?;
        let doc = introspect::design_document_at(seed, cfg, &design, stream_index, sv.len());
        Ok((sv, doc))
    } else {
        let m = generator.generate_module();
        request_budget::check()?;
        let sv = emit::to_sv_versioned(&m, cfg.sv_version);
        request_budget::check()?;
        let doc = introspect::module_document_at(seed, cfg, &m, stream_index, sv.len());
        Ok((sv, doc))
    }
}

/// Re-derive the emitted SV for a cached document by regenerating from its
/// request echo. Replay the preceding generator positions when needed.
fn rebuild_sv_for(doc: &introspect::IntrospectionDocument) -> io::Result<String> {
    let cfg = &doc.request.knobs;
    let index = doc
        .request
        .stream_index
        .map_or(0, std::num::NonZeroUsize::get);
    let mut generator = Generator::new(cfg.clone());
    for _ in 0..index {
        request_budget::check()?;
        if cfg.effective_hierarchy_depth_range().is_some() {
            generator.generate_design();
        } else {
            generator.generate_module();
        }
    }
    let (sv, _) = build_artifact_at(doc.request.seed, cfg, &mut generator, index)?;
    Ok(sv)
}

/// Parse `anvil://artifact/<run_id>/<part>` into `(run_id, part)`.
fn parse_artifact_uri(uri: &str) -> Option<(&str, &str)> {
    let rest = uri.strip_prefix("anvil://artifact/")?;
    rest.split_once('/')
}

fn artifact_analysis_uri(run_id: &str, query: &str) -> String {
    let part = format!("{}{query}", introspect::ARTIFACT_PART_ANALYSIS_PREFIX);
    introspect::artifact_resource_uri(run_id, &part)
}

fn resource_templates(generation_preview: bool) -> Value {
    let run_id = "{run_id}";
    let entries = [
        (
            introspect::artifact_resource_uri(run_id, introspect::ARTIFACT_PART_SV),
            "Artifact SystemVerilog",
            "Emitted SystemVerilog for a cached artifact.",
            "text/x-systemverilog",
        ),
        (
            introspect::artifact_resource_uri(run_id, introspect::ARTIFACT_PART_INTROSPECTION),
            "Artifact introspection",
            "Versioned introspection document for a cached artifact.",
            "application/json",
        ),
        (
            introspect::artifact_resource_uri(run_id, introspect::ARTIFACT_PART_MANIFEST),
            "Artifact manifest",
            "Expected-facts manifest for a cached microdesign or frontend artifact.",
            "application/json",
        ),
        (
            introspect::output_assignment_header_uri(run_id),
            "Output assignment header",
            "Companion header for a cached DUT that uses the output assignment include.",
            "text/x-systemverilog",
        ),
        (
            artifact_analysis_uri(run_id, "{query}"),
            "Artifact analysis",
            "Latest completed analysis for this cached artifact and query. Call analyze first.",
            "application/json",
        ),
    ];
    let templates: Vec<_> = entries
        .into_iter()
        .filter(|(uri, ..)| !generation_preview || preview::allows_artifact_resource(uri))
        .map(|(uri, name, description, mime)| {
            json!({ "uriTemplate": uri, "name": name, "description": description, "mimeType": mime })
        })
        .collect();
    json!({ "resourceTemplates": templates })
}

/// Parse the agent-facing `yosys_mode` string into a [`YosysMode`]. Returns
/// `None` for anything off the fixed set so the tool reports a clean error.
fn parse_yosys_mode(s: &str) -> Option<YosysMode> {
    match s {
        "without-abc" => Some(YosysMode::WithoutAbc),
        "with-abc" => Some(YosysMode::WithAbc),
        "both" => Some(YosysMode::Both),
        _ => None,
    }
}

/// The ids of the vetted downstream adapters, **derived** from the closed
/// [`downstream::adapters`] registry — the one authoritative set
/// (`DOWNSTREAM-ADAPTER-EXPANSION`, decision `0020`).
///
/// Every agent-facing surface that spells the allow-list out reads this instead
/// of repeating it: the controlled tools' `tools` argument schemas, the
/// unknown-tool error in [`parse_validate_tools`], the `validate` tool
/// description, and the server `instructions`.
///
/// Before `SHADOW-ENUMERATION-SWEEP.6` those were seven hand-written copies of
/// one five-entry list, and two of them had **already fallen behind** the
/// registry — the `instructions` named three adapters and `validate`'s
/// description four, so an agent reading the API was told less than the API
/// accepts. That is the decision-`0033` shadow-enumeration failure mode
/// (derivable ∧ growth-coupled ∧ silent) landing against decision `0017`'s
/// API-first mandate: a capability an agent can invoke must be a capability the
/// API advertises. Deriving is repair **R1** — the copies stop existing, so a
/// sixth adapter advertises itself.
fn registered_adapter_ids() -> Vec<&'static str> {
    downstream::adapters().iter().map(|a| a.id()).collect()
}

fn parse_acceptance_tool(name: &str) -> Result<AcceptanceTool, String> {
    AcceptanceTool::from_name(name).ok_or_else(|| {
        let allowed = registered_adapter_ids().join(", ");
        format!("unknown tool '{name}': allowed = {allowed}")
    })
}

/// Parse the shared `tools` argument into the fixed [`AcceptanceTool`] allow-list.
fn parse_validate_tools(args: &Value) -> Result<Vec<AcceptanceTool>, String> {
    match args.get("tools") {
        None | Some(Value::Null) => Ok(DEFAULT_VALIDATION_TOOLS.to_vec()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                let name = item
                    .as_str()
                    .ok_or_else(|| "`tools` entries must be strings".to_string())?;
                parse_acceptance_tool(name)
            })
            .collect(),
        Some(_) => Err("`tools` must be an array of tool names".to_string()),
    }
}

/// Parse the shared `yosys_mode` argument used by both `validate` and
/// `minimize`. Absent ⇒ `without-abc`; off-set ⇒ a clean error.
fn parse_yosys_mode_arg(args: &Value) -> Result<YosysMode, String> {
    parse_yosys_selection(args.get("yosys_mode").and_then(Value::as_str))
}

fn parse_yosys_selection(mode: Option<&str>) -> Result<YosysMode, String> {
    match mode {
        None => Ok(YosysMode::WithoutAbc),
        Some(s) => parse_yosys_mode(s).ok_or_else(|| {
            format!("unknown yosys_mode '{s}': allowed = without-abc, with-abc, both")
        }),
    }
}

/// Parse the optional `max_oracle_calls` minimize budget — shared by the
/// `minimize` and `hunt` tools so the bound has one parser. Absent/null ⇒ the
/// [`MinimizeOptions`] default (200); otherwise a positive integer that fits
/// `u32` (a bad value ⇒ a clean error the caller maps to a tool error).
fn parse_max_oracle_calls(args: &Value) -> Result<u32, String> {
    match args.get("max_oracle_calls") {
        None | Some(Value::Null) => Ok(MinimizeOptions::default().max_oracle_calls),
        Some(v) => {
            let n = v
                .as_u64()
                .ok_or_else(|| "`max_oracle_calls` must be a positive integer".to_string())?;
            if n == 0 {
                return Err("`max_oracle_calls` must be >= 1".to_string());
            }
            u32::try_from(n).map_err(|_| "`max_oracle_calls` is too large".to_string())
        }
    }
}

/// Parse the MCP sweep length. The CLI has its own range.
fn parse_hunt_seeds(args: &Value) -> Result<u32, String> {
    match args.get("seeds") {
        None | Some(Value::Null) => Ok(DEFAULT_HUNT_SEEDS),
        Some(v) => {
            let n = v
                .as_u64()
                .ok_or_else(|| "`seeds` must be a positive integer".to_string())?;
            if n == 0 {
                return Err("`seeds` must be >= 1".to_string());
            }
            if n > u64::from(MAX_HUNT_SEEDS) {
                return Err(format!("`seeds` must be <= {MAX_HUNT_SEEDS}"));
            }
            Ok(n as u32)
        }
    }
}

/// Parse an optional boolean tool argument; absent/null ⇒ `default`, a non-bool
/// ⇒ a clean error (mapped to a `-32602`-style tool error by the caller).
fn parse_bool_arg(args: &Value, key: &str, default: bool) -> Result<bool, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("`{key}` must be a boolean")),
    }
}

/// The pure `coverage_gaps` tool (`AGENT-MCP-EXPANSION.2`, decision `0005`):
/// project the *already-computed* coverage-gap list out of a recorded
/// `tool_matrix_report.json`. It relays facts `tool_matrix` recorded — it
/// never regenerates an artifact, never spawns a downstream tool, and never
/// recomputes coverage. The single gap computation stays in `tool_matrix`
/// (`compute_coverage_gaps`), so this adapter cannot become a second source of
/// truth. The report is supplied inline (`report`, zero filesystem) or by path
/// (`report_path`, a plain read of the JSON file — never executed).
fn project_coverage_gaps(args: &Value, network_client: bool) -> Result<String, String> {
    let report = load_coverage_report(args, network_client)?;
    let projection = coverage_gaps_projection(&report)?;
    serde_json::to_string_pretty(&projection).map_err(|e| format!("serialize projection: {e}"))
}

/// The only file `report_path` reads: the name `tool_matrix` writes. Without this a
/// client could ask about any file, since even the error says whether it exists and
/// where parsing stopped (decision `0133`).
const REPORT_FILE_NAME: &str = "tool_matrix_report.json";

/// Resolve the recorded report `Value` from exactly one of `report` (inline) or
/// `report_path` (a JSON file read). A network client cannot use the path form, and
/// a local one can only name a file called [`REPORT_FILE_NAME`]. The inline form
/// needs no filesystem at all.
fn load_coverage_report(args: &Value, network_client: bool) -> Result<Value, String> {
    let inline = args.get("report").filter(|v| !v.is_null());
    let path = args
        .get("report_path")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    match (inline, path) {
        (Some(_), Some(_)) => {
            Err("provide exactly one of `report` or `report_path`, not both".to_string())
        }
        (Some(report), None) => Ok(report.clone()),
        (None, Some(_)) if network_client => Err(
            "report_path is refused over HTTP: a network client does not name files on this \
             machine. Pass the report inline as `report`."
                .to_string(),
        ),
        (None, Some(path))
            if std::path::Path::new(path)
                .file_name()
                .and_then(|name| name.to_str())
                != Some(REPORT_FILE_NAME) =>
        {
            Err(format!(
                "report_path must name a file called {REPORT_FILE_NAME}, which is what \
                 tool_matrix writes"
            ))
        }
        (None, Some(path)) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read report_path `{path}`: {e}"))?;
            serde_json::from_str(&text)
                .map_err(|e| format!("report_path `{path}` is not valid JSON: {e}"))
        }
        (None, None) => Err("provide a recorded tool_matrix report: either `report` \
                             (inline JSON) or `report_path` (a path to tool_matrix_report.json)"
            .to_string()),
    }
}

/// Build the read-only projection of a recorded `MatrixReport`: the recorded
/// `coverage_gaps` array plus run metadata, the downstream tool pass/fail, and
/// the **dark** coverage facts — the recorded `saw_*` booleans that are still
/// `false`. Every value is read straight from the recorded report via key
/// lookup (never by mirroring the bin-private `CoverageSummary` struct, which
/// grows on nearly every hierarchy slice), so this stays decoupled and adds no
/// new computed truth.
fn coverage_gaps_projection(report: &Value) -> Result<Value, String> {
    let gaps = report
        .get("coverage_gaps")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            "not a tool_matrix report: missing a `coverage_gaps` array (run \
             `tool_matrix --out DIR` and pass its tool_matrix_report.json)"
                .to_string()
        })?;
    let gap_count = gaps.len();

    // Dark coverage facts: recorded `saw_*` booleans that are still false.
    // This is a filter over recorded values, not a new computation. Sorted for
    // deterministic output regardless of the serde_json map backing.
    let mut dark: Vec<String> = Vec::new();
    if let Some(cov) = report.get("coverage").and_then(Value::as_object) {
        for (key, val) in cov {
            if key.starts_with("saw_") && val.as_bool() == Some(false) {
                dark.push(key.clone());
            }
        }
    }
    dark.sort();

    let pick = |k: &str| report.get(k).cloned().unwrap_or(Value::Null);
    Ok(json!({
        "scenario_set": pick("scenario_set"),
        "scenario_count": pick("scenario_count"),
        "total_modules": pick("total_modules"),
        "artifact_kind": pick("artifact_kind"),
        "yosys_mode": pick("yosys_mode"),
        "coverage_gaps": gaps.clone(),
        "gap_count": gap_count,
        "clean": gap_count == 0,
        "dark_coverage_facts": dark,
        "tool_summary": pick("tool_summary"),
    }))
}

// --- Agent-workflow prompts (`AGENT-INTROSPECTION-MCP.6`) --------------------
//
// MCP *prompts* are the third protocol primitive (beside tools + resources):
// named, parameterized workflow templates the agent fetches with `prompts/get`
// and then executes by calling this server's tools in the order the rendered
// message lays out. Each prompt here packages one bug-hunting loop end-to-end
// over the *existing* tools/resources — it adds no new capability and computes
// no new truth; it is pure guidance text, instantiated with the caller's sample
// arguments. The five workflows are exactly those named in decision `0004`.

/// One declared argument of a workflow prompt (MCP `PromptArgument`).
struct PromptArg {
    name: &'static str,
    description: &'static str,
    required: bool,
}

/// A pure prompt renderer: argument map -> ordered `(role, text)` messages.
type PromptRender = fn(&BTreeMap<String, String>) -> Vec<(&'static str, String)>;

/// A workflow prompt: its name, one-line description, declared arguments, and a
/// pure renderer that instantiates the workflow messages from those arguments.
struct PromptSpec {
    name: &'static str,
    description: &'static str,
    args: &'static [PromptArg],
    render: PromptRender,
}

impl PromptSpec {
    /// The MCP `Prompt` descriptor returned by `prompts/list`.
    fn descriptor(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "arguments": self
                .args
                .iter()
                .map(|a| json!({
                    "name": a.name,
                    "description": a.description,
                    "required": a.required,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

/// The fixed registry of agent-workflow prompts (order is the `prompts/list`
/// order). One owner so the prompt set cannot drift from the dispatch.
static PROMPTS: &[PromptSpec] = &[
    PromptSpec {
        name: "find_downstream_bug",
        description: "Autonomous loop: generate valid-by-construction RTL, validate it against the vetted downstream tools, and on a rejection minimize it to a reproducer.",
        args: &[
            PromptArg { name: "seed", description: "RNG seed to start from (default 42).", required: false },
            PromptArg { name: "tools", description: "Comma-separated downstream tools (default verilator,yosys).", required: false },
            PromptArg { name: "yosys_mode", description: "Yosys mode: without-abc | with-abc | both (default without-abc).", required: false },
        ],
        render: render_find_downstream_bug,
    },
    PromptSpec {
        name: "close_coverage_gap",
        description: "Raise the generation knob(s) that light a currently-dark coverage surface, then confirm the metric is non-zero and still downstream-clean.",
        args: &[
            PromptArg { name: "target", description: "The coverage surface / metric to exercise (e.g. saw_fsm_design).", required: true },
            PromptArg { name: "seed", description: "RNG seed (default 42).", required: false },
        ],
        render: render_close_coverage_gap,
    },
    PromptSpec {
        name: "minimize_reproducer",
        description: "Shrink a failing (seed, knobs) to a minimal downstream reproducer (seed held fixed; deterministic, budget-bounded).",
        args: &[
            PromptArg { name: "seed", description: "The failing seed (held fixed — it pins the reproducer).", required: true },
            PromptArg { name: "tools", description: "Comma-separated oracle tools (default verilator,yosys).", required: false },
            PromptArg { name: "yosys_mode", description: "Yosys mode: without-abc | with-abc | both (default without-abc).", required: false },
        ],
        render: render_minimize_reproducer,
    },
    PromptSpec {
        name: "triage_tool_failures",
        description: "Validate a (seed, knobs) artifact, then classify which downstream tool/mode rejected it and extract the actionable diagnostic.",
        args: &[
            PromptArg { name: "seed", description: "RNG seed (default 42).", required: false },
            PromptArg { name: "tools", description: "Comma-separated downstream tools (default verilator,yosys).", required: false },
            PromptArg { name: "yosys_mode", description: "Yosys mode: without-abc | with-abc | both (default without-abc).", required: false },
        ],
        render: render_triage_tool_failures,
    },
    PromptSpec {
        name: "explain_artifact",
        description: "Explain a generated artifact from construction-truth (recorded metrics/provenance), not by parsing the emitted SV.",
        args: &[
            PromptArg { name: "seed", description: "RNG seed (default 42).", required: false },
        ],
        render: render_explain_artifact,
    },
];

/// `prompts/list`: the static registry of agent-workflow prompts.
fn prompts_list() -> Value {
    json!({ "prompts": PROMPTS.iter().map(PromptSpec::descriptor).collect::<Vec<_>>() })
}

/// `prompts/get`: instantiate one workflow's messages from its arguments.
/// Validates the prompt name, the argument value types (MCP prompt arguments
/// are strings), and that every declared-required argument is present, before
/// rendering — so a malformed request is a clean JSON-RPC error, never a panic.
fn prompts_get(id: Value, params: &Value) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let spec = match PROMPTS.iter().find(|p| p.name == name) {
        Some(s) => s,
        None => return err(id, INVALID_PARAMS, &format!("unknown prompt: {name}")),
    };

    // Collect the (string-valued) arguments, per the MCP prompt contract.
    let mut argmap = BTreeMap::new();
    if let Some(obj) = params.get("arguments").and_then(Value::as_object) {
        for (k, v) in obj {
            match v.as_str() {
                Some(s) => {
                    argmap.insert(k.clone(), s.to_string());
                }
                None => {
                    return err(
                        id,
                        INVALID_PARAMS,
                        &format!("prompt argument `{k}` must be a string"),
                    )
                }
            }
        }
    }

    // Every declared-required argument must be present.
    for a in spec.args {
        if a.required && !argmap.contains_key(a.name) {
            return err(
                id,
                INVALID_PARAMS,
                &format!("prompt `{name}` requires argument `{}`", a.name),
            );
        }
    }

    let messages: Vec<Value> = (spec.render)(&argmap)
        .into_iter()
        .map(|(role, text)| json!({ "role": role, "content": { "type": "text", "text": text } }))
        .collect();
    ok(
        id,
        json!({ "description": spec.description, "messages": messages }),
    )
}

/// Fetch a prompt argument or its default.
fn prompt_arg(args: &BTreeMap<String, String>, key: &str, default: &str) -> String {
    args.get(key)
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

/// Render a comma-separated `tools` argument as a JSON array literal for the
/// workflow text, e.g. `verilator, iverilog` -> `["verilator", "iverilog"]`.
fn prompt_tools_array(args: &BTreeMap<String, String>, default: &str) -> String {
    let raw = prompt_arg(args, "tools", default);
    let items: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\""))
        .collect();
    format!("[{}]", items.join(", "))
}

fn render_find_downstream_bug(args: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    let seed = prompt_arg(args, "seed", "42");
    let tools = prompt_tools_array(args, "verilator,yosys");
    let mode = prompt_arg(args, "yosys_mode", "without-abc");
    let text = format!(
        "Hunt for a downstream-tool bug with ANVIL's valid-by-construction RTL. \
ANVIL is the oracle: any rejection of its output is a candidate downstream-tool bug, never an ANVIL bug — and you must never mutate or repair the RTL.\n\
\n\
Run this tool chain in order:\n\
1. `generate` {{ \"seed\": {seed} }} -> note `run_id`; read `anvil://artifact/<run_id>/sv` if you want the source.\n\
2. `validate` {{ \"seed\": {seed}, \"tools\": {tools}, \"yosys_mode\": \"{mode}\" }} -> inspect `ok` and the per-tool reports.\n\
3. If `ok` is false (a vetted tool rejected valid-by-construction RTL): call `minimize` {{ \"seed\": {seed}, \"tools\": {tools}, \"yosys_mode\": \"{mode}\" }} to shrink (seed, knobs) to a minimal reproducer, then read `anvil://audit/log` for the exact reproducible command lines.\n\
4. If `ok` is true: the artifact is downstream-clean — pick another seed and repeat."
    );
    vec![("user", text)]
}

fn render_close_coverage_gap(args: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    let seed = prompt_arg(args, "seed", "42");
    let target = prompt_arg(args, "target", "<coverage target>");
    let text = format!(
        "Drive a generation knob so a currently-dark coverage surface ({target}) is exercised — rules-first: light it by construction, never by post-hoc filtering.\n\
\n\
Run this tool chain in order:\n\
1. Read the `anvil://catalog/knobs` resource for the default Config and the knob taxonomy.\n\
2. `dump_config` {{ \"seed\": {seed} }} -> the effective Config baseline.\n\
3. Raise the knob(s) that gate {target} (e.g. set the owning motif probability to 1.0) and call `introspect` {{ \"seed\": {seed}, \"config\": <edited config> }} -> confirm the matching metric under `introspection.module_metrics` / `introspection.design_metrics` is now non-zero.\n\
4. `validate` {{ \"seed\": {seed}, \"config\": <edited config> }} -> confirm the newly-exercised surface is still downstream-clean."
    );
    vec![("user", text)]
}

fn render_minimize_reproducer(args: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    let seed = prompt_arg(args, "seed", "<failing seed>");
    let tools = prompt_tools_array(args, "verilator,yosys");
    let mode = prompt_arg(args, "yosys_mode", "without-abc");
    let text = format!(
        "Shrink a failing (seed, knobs) to a minimal downstream reproducer. The seed is held fixed (it pins the reproducer); only knobs shrink. The search is deterministic and budget-bounded.\n\
\n\
Run this tool chain in order:\n\
1. `minimize` {{ \"seed\": {seed}, \"config\": <the failing Config from dump_config>, \"tools\": {tools}, \"yosys_mode\": \"{mode}\" }} (optionally cap the search with \"max_oracle_calls\").\n\
2. Inspect `reproduced_initial` (false => the case is downstream-clean, nothing to minimize), `reductions` (which knobs shrank), and `final_validation` (the surviving failing-tool reports).\n\
3. Read `anvil://audit/log` for the minimized `run_id` and the reproducible command lines."
    );
    vec![("user", text)]
}

fn render_triage_tool_failures(args: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    let seed = prompt_arg(args, "seed", "42");
    let tools = prompt_tools_array(args, "verilator,yosys");
    let mode = prompt_arg(args, "yosys_mode", "without-abc");
    let text = format!(
        "Classify which downstream tool/mode rejected an artifact and extract the actionable diagnostic.\n\
\n\
Run this tool chain in order:\n\
1. `validate` {{ \"seed\": {seed}, \"tools\": {tools}, \"yosys_mode\": \"{mode}\" }}.\n\
2. For each entry in `tools[]`, read `ok`, `tool`, `argv` (the exact command line), and the captured output; identify the first failing tool and its message. A top-level `declined` verdict means the RAM guard stopped the run, not a tool failure.\n\
3. Read `anvil://audit/log` to recover the reproducible (run_id, seed, command lines).\n\
4. Summarize: tool, mode, failure class, and the next step (usually hand off to the `minimize_reproducer` workflow)."
    );
    vec![("user", text)]
}

fn render_explain_artifact(args: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    let seed = prompt_arg(args, "seed", "42");
    let text = format!(
        "Explain a generated artifact from construction-truth — ANVIL records structure/provenance by construction, so read those facts instead of parsing the SV.\n\
\n\
Run this tool chain in order:\n\
1. `generate` {{ \"seed\": {seed} }} -> `run_id`, `kind`, `top`.\n\
2. `introspect` {{ \"seed\": {seed} }} -> read `artifact`, `config`, and `introspection.module_metrics` / `introspection.design_metrics`; these are ground truth.\n\
3. `resources/read` `anvil://artifact/<run_id>/sv` -> the emitted SystemVerilog, if you need the source.\n\
4. Summarize: lane, top module, width/depth/flop/motif structure, and which knobs shaped it. Do not claim whole-module intended behavior — ANVIL generates legal structure, not a spec."
    );
    vec![("user", text)]
}

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn err(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// MCP tool success: the canonical JSON text and its structured object.
fn tool_json(text: &str) -> Value {
    let data: serde_json::Map<String, Value> = match serde_json::from_str(text) {
        Ok(data) => data,
        Err(e) => return tool_error(&format!("tool result is not a JSON object: {e}")),
    };
    let mut result = json!({
        "content": [ { "type": "text", "text": text } ],
        "isError": false,
    });
    result["structuredContent"] = Value::Object(data);
    result
}

/// MCP tool failure: text content with `isError: true` (a tool-level error,
/// not a JSON-RPC protocol error).
fn tool_error(message: &str) -> Value {
    json!({ "content": [ { "type": "text", "text": message } ], "isError": true })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(id: i64, method: &str, params: Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
    }

    fn call(server: &mut McpServer, id: i64, tool: &str, args: Value) -> Value {
        server
            .handle(&req(
                id,
                "tools/call",
                json!({ "name": tool, "arguments": args }),
            ))
            .unwrap()
    }

    fn tool_text_of(resp: &Value) -> String {
        resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn initialize_reports_server_info_and_protocol() {
        let mut s = McpServer::new();
        let resp = s.handle(&req(0, "initialize", json!({}))).unwrap();
        assert_eq!(resp["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert_eq!(resp["result"]["serverInfo"]["name"], "anvil-mcp");
        assert!(resp["result"]["capabilities"]["tools"].is_object());
        assert!(resp["result"]["capabilities"]["resources"].is_object());
    }

    #[test]
    fn generation_preview_enforces_its_catalog_and_evicts_the_previous_artifact() {
        let mut server = McpServer::generation_preview().for_connection();
        let description = server.handle(&req(1, "initialize", json!({}))).unwrap();
        assert!(description["result"]["capabilities"]
            .get("prompts")
            .is_none());
        let discovery = server
            .handle(&req(2, protocol::DISCOVER, stateless_params(json!({}))))
            .unwrap();
        assert_eq!(
            discovery["result"]["capabilities"],
            description["result"]["capabilities"]
        );
        let listing = server.handle(&req(3, "tools/list", json!({}))).unwrap();
        let tools = listing["result"]["tools"].as_array().unwrap();
        let names: Vec<_> = tools
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(names, ["generate", "introspect", "analyze"]);
        assert!(tools
            .iter()
            .all(|tool| tool["inputSchema"]["required"] == json!(["seed"])));
        assert!(tools
            .iter()
            .all(|tool| tool["inputSchema"]["properties"].get("config").is_none()));
        let templates = server
            .handle(&req(4, "resources/templates/list", json!({})))
            .unwrap();
        assert_eq!(
            templates["result"]["resourceTemplates"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            server.handle(&req(5, "prompts/list", json!({}))).unwrap()["error"]["code"],
            METHOD_NOT_FOUND
        );
        let catalog = server
            .handle(&req(
                6,
                "resources/read",
                json!({ "uri": "anvil://catalog/adapters" }),
            ))
            .unwrap();
        assert_eq!(catalog["error"]["code"], INVALID_PARAMS);

        assert_eq!(
            call(&mut server, 7, "validate", json!({ "seed": 42 }))["result"]["isError"],
            true
        );
        for args in [
            json!({}),
            json!({ "seed": -1 }),
            json!({ "seed": 42, "config": {} }),
            json!({ "seed": 42, "lane": "frontend" }),
            json!({ "seed": 42, "trace": "high" }),
        ] {
            assert_eq!(
                call(&mut server, 8, "generate", args)["result"]["isError"],
                true
            );
        }
        assert_eq!(
            call(
                &mut server,
                9,
                "analyze",
                json!({
                    "seed": 42, "query": "module_reachability",
                })
            )["result"]["isError"],
            true
        );

        let generated = call(&mut server, 10, "generate", json!({ "seed": 42 }));
        let descriptor: Value = serde_json::from_str(&tool_text_of(&generated)).unwrap();
        let uri = &descriptor["resources"]["sv"];
        let first = server
            .handle(&req(11, "resources/read", json!({ "uri": uri })))
            .unwrap();
        assert!(first["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("module mod_42_0000"));

        let inspected = call(&mut server, 12, "introspect", json!({ "seed": 42 }));
        let inspected: Value = serde_json::from_str(&tool_text_of(&inspected)).unwrap();
        assert_eq!(inspected["request"]["run_id"], descriptor["run_id"]);
        assert_eq!(inspected["request"]["knobs"]["max_depth"], 2);

        let analysis = call(
            &mut server,
            13,
            "analyze",
            json!({ "seed": 42, "query": "output_support" }),
        );
        assert_eq!(analysis["result"]["isError"], false);
        let analysis_uri =
            artifact_analysis_uri(descriptor["run_id"].as_str().unwrap(), "output_support");
        let cached = server
            .handle(&req(14, "resources/read", json!({ "uri": analysis_uri })))
            .unwrap();
        let cached: Value =
            serde_json::from_str(cached["result"]["contents"][0]["text"].as_str().unwrap())
                .unwrap();
        let returned: Value = serde_json::from_str(&tool_text_of(&analysis)).unwrap();
        assert_eq!(cached, returned);

        assert_eq!(
            call(&mut server, 15, "generate", json!({ "seed": 7 }))["result"]["isError"],
            false
        );
        let previous = server
            .handle(&req(16, "resources/read", json!({ "uri": uri })))
            .unwrap();
        assert_eq!(previous["error"]["code"], INVALID_PARAMS);
        let current = server
            .handle(&req(17, "resources/list", json!({})))
            .unwrap();
        assert_eq!(current["result"]["resources"].as_array().unwrap().len(), 2);
    }

    // --- KNOB-ERGONOMICS-AND-PRESETS.2b.2a: presets resource + profile input --

    /// `anvil://catalog/presets` lists the four presets, each with only the
    /// knobs it sets (unset overrides filtered).
    #[test]
    fn presets_catalog_resource_lists_the_four_presets() {
        let mut s = McpServer::new();
        let resp = s
            .handle(&req(
                1,
                "resources/read",
                json!({ "uri": "anvil://catalog/presets" }),
            ))
            .unwrap();
        let text = resp["result"]["contents"][0]["text"].as_str().unwrap();
        let v: Value = serde_json::from_str(text).unwrap();
        let presets = v["presets"].as_array().unwrap();
        assert_eq!(presets.len(), 4);
        let names: Vec<&str> = presets
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"arithmetic-heavy"));
        assert!(names.contains(&"sv2023-upopts"));
        let sem = presets
            .iter()
            .find(|p| p["name"] == "structured-emission-max")
            .unwrap();
        assert_eq!(
            sem["overrides"]["function_emit_prob"],
            crate::config::STRUCTURED_EMISSION_MAX_PROB
        );
        assert!(sem["overrides"].get("seed").is_none());
    }

    /// `anvil://catalog/knob-schema` lists every knob with its metadata.
    #[test]
    fn knob_schema_resource_lists_knobs_with_metadata() {
        let mut s = McpServer::new();
        let resp = s
            .handle(&req(
                1,
                "resources/read",
                json!({ "uri": "anvil://catalog/knob-schema" }),
            ))
            .unwrap();
        let text = resp["result"]["contents"][0]["text"].as_str().unwrap();
        let v: Value = serde_json::from_str(text).unwrap();
        let knobs = v["knobs"].as_array().unwrap();
        assert!(
            knobs.len() >= 80,
            "expected the full knob surface, got {}",
            knobs.len()
        );
        let fe = knobs
            .iter()
            .find(|k| k["name"] == "function_emit_prob")
            .unwrap();
        assert_eq!(fe["cli_flag"], true);
        assert_eq!(fe["group"], "structured_emission");
        assert_eq!(fe["config_only"], false);
        let memory = knobs.iter().find(|k| k["name"] == "memory_form").unwrap();
        assert_eq!(memory["default"], "legacy");
        assert_eq!(memory["cli_option"], "--memory-form");
        let steering = knobs.iter().find(|k| k["name"] == "steering").unwrap();
        assert_eq!(steering["default"], json!({}));
        assert_eq!(steering["cli_option"], "--steer");
    }

    /// The MCP `profile` input applies the preset through the shared resolver.
    #[test]
    fn dump_config_with_profile_applies_the_preset() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            1,
            "dump_config",
            json!({ "seed": 1, "profile": "structured-emission-max" }),
        );
        let cfg: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        let p = crate::config::STRUCTURED_EMISSION_MAX_PROB;
        assert_eq!(cfg["function_emit_prob"], p);
        assert_eq!(cfg["task_emit_prob"], p);
        assert_eq!(cfg["seed"], 1);
    }

    /// An unknown MCP `profile` is a clean tool error listing the valid names.
    #[test]
    fn dump_config_with_unknown_profile_errors() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            1,
            "dump_config",
            json!({ "seed": 1, "profile": "nope" }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown profile"));
    }

    /// No `profile` ⇒ the default config is unchanged (byte-identical default).
    #[test]
    fn dump_config_without_profile_is_unchanged() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 1, "dump_config", json!({ "seed": 1 }));
        let cfg: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(cfg["function_emit_prob"], 0.0);
    }

    #[test]
    fn initialized_notification_has_no_response() {
        let mut s = McpServer::new();
        let n = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        assert!(s.handle(&n).is_none());
        assert!(s.initialized);
    }

    fn stateless_params(mut params: Value) -> Value {
        params["_meta"] = json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        params
    }

    #[test]
    fn stateless_discovery_validates_metadata_without_a_handshake() {
        let mut server = McpServer::new();
        let valid = stateless_params(json!({}));
        let reply = server
            .handle(&req(1, "server/discover", valid.clone()))
            .unwrap();
        let result = &reply["result"];
        assert_eq!(result["resultType"], "complete");
        assert_eq!(
            result["supportedVersions"],
            json!(["2026-07-28", "2024-11-05"])
        );
        assert_eq!(
            result["capabilities"],
            json!({ "tools": {}, "resources": {}, "prompts": {} })
        );
        assert_eq!(
            result["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
            "anvil-mcp"
        );
        assert_eq!(result["ttlMs"], 0);
        assert_eq!(result["cacheScope"], "private");

        let mut missing_capabilities = valid.clone();
        missing_capabilities["_meta"]
            .as_object_mut()
            .unwrap()
            .remove("io.modelcontextprotocol/clientCapabilities");
        let mut invalid_identity = valid.clone();
        invalid_identity["_meta"]["io.modelcontextprotocol/clientInfo"] =
            json!({ "name": "client" });
        for invalid in [json!({}), missing_capabilities, invalid_identity] {
            let reply = server.handle(&req(2, "server/discover", invalid)).unwrap();
            assert_eq!(reply["error"]["code"], INVALID_PARAMS);
        }

        let mut unsupported = valid;
        unsupported["_meta"]["io.modelcontextprotocol/protocolVersion"] = json!("2025-11-25");
        let reply = server
            .handle(&req(3, "server/discover", unsupported))
            .unwrap();
        assert_eq!(reply["error"]["code"], -32022);
        assert_eq!(reply["error"]["data"]["requested"], "2025-11-25");
        assert_eq!(
            reply["error"]["data"]["supported"],
            result["supportedVersions"]
        );
        assert!(!server.initialized);
    }

    #[test]
    fn stateless_requests_share_application_results_with_legacy_requests() {
        let mut server = McpServer::new();
        for (method, params, cacheable) in [
            ("tools/list", json!({}), true),
            (
                "tools/call",
                json!({ "name": "dump_config", "arguments": { "seed": 42 } }),
                false,
            ),
            ("resources/list", json!({}), true),
            ("resources/templates/list", json!({}), true),
            (
                "resources/read",
                json!({ "uri": "anvil://catalog/knobs" }),
                true,
            ),
            ("prompts/list", json!({}), true),
        ] {
            let modern = server
                .handle(&req(1, method, stateless_params(params.clone())))
                .unwrap();
            let legacy = server.handle(&req(2, method, params)).unwrap();
            let mut modern_result = modern["result"].as_object().unwrap().clone();
            assert_eq!(
                modern_result.remove("resultType").unwrap(),
                "complete",
                "{method}"
            );
            assert_eq!(
                modern_result.remove("ttlMs"),
                cacheable.then(|| json!(0)),
                "{method}"
            );
            assert_eq!(
                modern_result.remove("cacheScope"),
                cacheable.then(|| json!("private")),
                "{method}"
            );
            assert!(modern_result.remove("_meta").is_some(), "{method}");
            assert_eq!(
                &modern_result,
                legacy["result"].as_object().unwrap(),
                "{method}"
            );
        }

        for method in ["initialize", "ping", "missing/method"] {
            let reply = server
                .handle(&req(3, method, stateless_params(json!({}))))
                .unwrap();
            assert_eq!(reply["error"]["code"], METHOD_NOT_FOUND, "{method}");
        }
        let legacy = server.handle(&req(4, "initialize", json!({}))).unwrap();
        assert_eq!(legacy["result"]["protocolVersion"], "2024-11-05");
        assert!(legacy["result"].get("resultType").is_none());
    }

    #[test]
    fn stateless_unknown_tool_is_a_protocol_error() {
        let mut server = McpServer::new();
        let params = json!({ "name": "unregistered_tool" });
        let current = server
            .handle(&req(1, "tools/call", stateless_params(params.clone())))
            .unwrap();
        assert_eq!(current["error"]["code"], INVALID_PARAMS);
        assert_eq!(
            current["error"]["message"],
            "unknown tool: unregistered_tool"
        );
        let legacy = server.handle(&req(2, "tools/call", params)).unwrap();
        assert_eq!(legacy["result"]["isError"], true);
        assert_eq!(tool_text_of(&legacy), "unknown tool: unregistered_tool");
        assert!(server.shared.audit.lock().unwrap().is_empty());
    }

    #[test]
    fn artifact_templates_expand_to_listed_and_readable_resources() {
        let mut server = McpServer::new();
        let list = req(1, "resources/templates/list", json!({}));
        let empty_cache = server.handle(&list).unwrap();
        let templates = empty_cache["result"]["resourceTemplates"]
            .as_array()
            .unwrap();
        assert_eq!(templates.len(), 5);

        let design_config = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            group_design_modules: true,
            output_assignment_include: true,
            ..Config::default()
        };
        let dut = call(
            &mut server,
            2,
            "generate",
            json!({ "seed": 42, "config": design_config }),
        );
        let frontend = call(&mut server, 3, "generate", json!({ "lane": "frontend" }));
        let analysis = call(&mut server, 4, "analyze", json!({ "seed": 7 }));
        let run_ids = [
            dut["result"]["structuredContent"]["run_id"]
                .as_str()
                .unwrap(),
            frontend["result"]["structuredContent"]["run_id"]
                .as_str()
                .unwrap(),
            analysis["result"]["structuredContent"]["request"]["run_id"]
                .as_str()
                .unwrap(),
        ];
        assert_eq!(server.handle(&list).unwrap(), empty_cache);

        let catalog = server.handle(&req(5, "resources/list", json!({}))).unwrap();
        let resources = catalog["result"]["resources"].as_array().unwrap();
        let mut patterns = std::collections::BTreeSet::new();
        for template in templates {
            let pattern = template["uriTemplate"].as_str().unwrap();
            assert!(pattern.contains("{run_id}") && patterns.insert(pattern));
            let resource = run_ids
                .iter()
                .map(|run_id| {
                    pattern
                        .replace("{run_id}", run_id)
                        .replace("{query}", "output_support")
                })
                .find_map(|uri| resources.iter().find(|resource| resource["uri"] == uri))
                .unwrap_or_else(|| panic!("no concrete resource for template {pattern}"));
            let reply = server
                .handle(&req(6, "resources/read", json!({ "uri": resource["uri"] })))
                .unwrap();
            let content = &reply["result"]["contents"][0];
            assert_eq!(content["uri"], resource["uri"], "{reply}");
            assert_eq!(content["mimeType"], template["mimeType"]);
            assert!(!content["text"].as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn tools_list_has_the_pure_tools_and_controlled_tools() {
        let mut s = McpServer::new();
        let resp = s.handle(&req(1, "tools/list", json!({}))).unwrap();
        let names: Vec<&str> = resp["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec![
                "generate",
                "generate_batch",
                "plan_target",
                "matrix_plan",
                "matrix_run",
                "introspect",
                "dump_config",
                "validate",
                "minimize",
                "coverage_gaps",
                "analyze",
                "coverage",
                "hunt",
                "divergence"
            ]
        );
    }

    #[test]
    fn listed_tools_describe_their_structured_results() {
        let mut server = McpServer::new();
        let listed = server.handle(&req(1, "tools/list", json!({}))).unwrap();
        let tools = listed["result"]["tools"].as_array().unwrap();
        let cases = [
            ("generate", json!({ "trace": "low" }), true),
            ("generate_batch", json!({ "count": 2 }), true),
            ("plan_target", json!({ "seed": 7, "output_width": 4 }), true),
            ("matrix_plan", json!({ "gate": "--phase1-gate" }), true),
            (
                "matrix_run",
                json!({ "plan": { "gate": "--no-port-modules-gate" } }),
                false,
            ),
            ("introspect", json!({ "lane": "frontend" }), true),
            ("dump_config", json!({}), true),
            ("validate", json!({ "tools": [] }), false),
            ("minimize", json!({ "tools": [] }), false),
            (
                "coverage_gaps",
                json!({ "report": { "coverage_gaps": [] } }),
                true,
            ),
            ("analyze", json!({}), true),
            ("coverage", json!({}), true),
            ("hunt", json!({ "tools": [], "seeds": 1 }), false),
            ("divergence", json!({ "tools": [] }), false),
        ];
        assert_eq!(tools.len(), cases.len());
        for (index, (name, args, read_only)) in cases.into_iter().enumerate() {
            let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
            assert!(!tool["title"].as_str().unwrap().trim().is_empty(), "{name}");
            assert_eq!(tool["annotations"]["readOnlyHint"], read_only, "{name}");
            if !read_only {
                assert_eq!(tool["annotations"]["destructiveHint"], false, "{name}");
            }
            let schema = &tool["outputSchema"];
            assert_eq!(schema["type"], "object", "{name}");
            let required = schema["required"].as_array().unwrap();
            assert!(!required.is_empty(), "{name}");

            let response = call(&mut server, index as i64 + 2, name, args);
            let result = &response["result"];
            assert_eq!(result["isError"], false, "{name}: {response}");
            let payload = &result["structuredContent"];
            assert!(payload.is_object(), "{name}");
            let text: Value = serde_json::from_str(&tool_text_of(&response)).unwrap();
            assert_eq!(payload, &text, "{name}");
            for field in required {
                let field = field.as_str().unwrap();
                assert!(payload.get(field).is_some(), "{name} missing {field}");
                assert!(
                    schema["properties"].get(field).is_some(),
                    "{name} lacks the schema for {field}"
                );
            }
        }
    }

    #[test]
    fn matrix_plan_projects_the_shared_gate_floor_and_catalog() {
        let mut server = McpServer::new();
        let ungated = call(&mut server, 1, "matrix_plan", json!({ "base_seed": 42 }));
        let plain = &ungated["result"]["structuredContent"];
        assert_eq!(plain["gate"], Value::Null);
        assert_eq!(plain["total_modules"], 17);
        assert_eq!(plain["scenarios"][0]["seed"], 42);
        assert_eq!(plain["fail_on_coverage_gap"], false);

        let gated = call(
            &mut server,
            2,
            "matrix_plan",
            json!({ "gate": "--phase1-gate", "base_seed": 42, "modules_per_scenario": 2 }),
        );
        let plan = &gated["result"]["structuredContent"];
        assert_eq!(plan["gate"], "--phase1-gate");
        assert_eq!(plan["scenario_set"], "default");
        assert_eq!(plan["requested_modules_per_scenario"], 2);
        assert_eq!(plan["modules_per_scenario"], 59);
        assert_eq!(plan["total_modules"], 1003);
        assert_eq!(plan["scenarios"], plain["scenarios"]);
        assert_eq!(plan["fail_on_coverage_gap"], true);

        let resource = server
            .handle(&req(
                3,
                "resources/read",
                json!({ "uri": matrix::GATE_CATALOG_URI }),
            ))
            .unwrap();
        let catalog: Value =
            serde_json::from_str(resource["result"]["contents"][0]["text"].as_str().unwrap())
                .unwrap();
        let listed = server.handle(&req(4, "tools/list", json!({}))).unwrap();
        let definition = listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "matrix_plan")
            .unwrap();
        let choices = &definition["inputSchema"]["properties"]["gate"]["enum"];
        let run_definition = listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "matrix_run")
            .unwrap();
        assert_eq!(
            run_definition["inputSchema"]["properties"]["plan"],
            definition["inputSchema"],
        );
        let flags: Vec<_> = catalog["gates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|gate| &gate["flag"])
            .collect();
        assert_eq!(json!(flags), *choices);
        assert_eq!(
            catalog["gates"][0]["unit_floor"],
            json!({ "scope": "total_at_least", "units": 1000 })
        );

        for args in [
            json!({ "gate": "--absent-gate" }),
            json!({ "modules_per_scenario": 0 }),
            json!({ "base_seed": u64::MAX }),
            json!({ "out": "local-path" }),
        ] {
            let reply = call(&mut server, 5, "matrix_plan", args);
            assert_eq!(reply["result"]["isError"], true, "{reply}");
        }
    }

    #[test]
    fn matrix_run_enforces_admission_and_checked_arguments() {
        let mut server = McpServer::new();
        let shared = Arc::clone(&server.shared);
        let slot = shared.try_workload().unwrap();
        let busy = call(&mut server, 1, "matrix_run", json!({}));
        assert_eq!(tool_text_of(&busy), BUSY_MESSAGE);
        drop(slot);

        for (args, expected) in [
            (json!({"plan": {"gate": "--phase1-gate"}}), "1003 units"),
            (
                json!({"plan": {"gate": "--missing"}}),
                "unknown matrix gate",
            ),
            (json!({"plan": {"out": "custom"}}), "unknown field `out`"),
            (json!({"resume": true}), "unknown field `resume`"),
            (json!({"tools": []}), "select at least one"),
            (json!({"tools": ["unknown"]}), "unknown tool 'unknown'"),
            (json!({"yosys_mode": 7}), "invalid matrix run arguments"),
        ] {
            let reply = call(&mut server, 2, "matrix_run", args);
            assert_eq!(reply["result"]["isError"], true, "{reply}");
            assert!(tool_text_of(&reply).contains(expected), "{reply}");
        }
        assert!(server.shared.audit.lock().unwrap().is_empty());
    }

    #[test]
    fn coverage_returns_readout_consistent_with_introspect() {
        let mut s = McpServer::new();
        // A default comb DUT module ⇒ a coverage readout over its roll telemetry.
        let resp = call(&mut s, 1, "coverage", json!({ "seed": 7 }));
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["lane"], "dut");
        // The readout carries the per-knob + per-category rates and the three
        // construct histograms.
        let cov = &doc["coverage"];
        for key in [
            "knob_fire_rates",
            "category_fire_rates",
            "gate_kind_histogram",
            "gate_operand_count_histogram",
            "gate_depth_histogram",
        ] {
            assert!(cov.get(key).is_some(), "coverage readout missing `{key}`");
        }

        // The standalone `coverage` document and the embedded `coverage_readout`
        // section are the SAME projection (no drift): introspect the same run.
        let intro = call(&mut s, 2, "introspect", json!({ "seed": 7 }));
        let intro_doc: Value = serde_json::from_str(&tool_text_of(&intro)).unwrap();
        assert_eq!(
            doc["coverage"],
            intro_doc["introspection"]["coverage_readout"]
        );

        // The base artifact is cached so its sv/introspection resources resolve.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                3,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/sv") }),
            ))
            .unwrap();
        assert!(read["result"]["contents"][0]["text"].is_string());
    }

    #[test]
    fn coverage_rejects_non_dut_lane() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            1,
            "coverage",
            json!({ "seed": 1, "lane": "microdesign" }),
        );
        let text = tool_text_of(&resp);
        assert!(
            text.contains("dut lane only"),
            "expected a non-DUT rejection, got: {text}"
        );
    }

    #[test]
    fn analyze_returns_output_support_cone_and_caches_it() {
        let mut s = McpServer::new();
        // A default comb DUT module ⇒ a support cone per output.
        let resp = call(&mut s, 1, "analyze", json!({ "seed": 7 }));
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["lane"], "dut");
        assert_eq!(doc["analysis"]["query"], "output_support");
        let results = doc["analysis"]["results"].as_array().unwrap();
        assert!(
            !results.is_empty(),
            "a comb DUT has at least one output cone"
        );
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();

        // The analysis is cached + served as a resource.
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/output_support") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "output_support");

        // resources/list advertises the analysis resource.
        let list = s.handle(&req(3, "resources/list", json!({}))).unwrap();
        let uris: Vec<&str> = list["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["uri"].as_str().unwrap())
            .collect();
        assert!(
            uris.contains(&format!("anvil://artifact/{run_id}/analysis/output_support").as_str())
        );
    }

    #[test]
    fn analyze_returns_input_reach_relation_and_caches_it() {
        let mut s = McpServer::new();
        // query=input_reach ⇒ the dual fan-out, carried in `reach_results`.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "query": "input_reach" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "input_reach");
        // input_reach populates reach_results, not results.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        let reach = doc["analysis"]["reach_results"].as_array().unwrap();
        assert!(
            !reach.is_empty(),
            "a comb DUT has at least one input source"
        );
        // Cached + served under the input_reach query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/input_reach") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "input_reach");
    }

    #[test]
    fn analyze_returns_flop_reset_provenance_and_caches_it() {
        let mut s = McpServer::new();
        // flop_prob = 1.0 makes the DUT very likely to carry flops; the routing
        // + schema + caching assertions below hold regardless of flop count.
        let cfg = Config {
            seed: 7,
            flop_prob: 1.0,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "flop_reset_provenance" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "flop_reset_provenance");
        // The other queries' vecs are not populated by this kind.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("reach_results").is_none());
        // Cached + served under the flop_reset_provenance query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/flop_reset_provenance") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "flop_reset_provenance");
    }

    #[test]
    fn analyze_flop_reset_provenance_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        // No DUT has flop id 99999 ⇒ an unresolvable target ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "query": "flop_reset_provenance", "target": "flop:99999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_flop_dependencies_and_caches_it() {
        let mut s = McpServer::new();
        // flop_prob = 1.0 makes the DUT very likely to carry flops; the routing
        // + schema + caching assertions below hold regardless of flop count.
        let cfg = Config {
            seed: 7,
            flop_prob: 1.0,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "flop_dependencies" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "flop_dependencies");
        // The other queries' vecs are not populated by this kind.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("reach_results").is_none());
        assert!(doc["analysis"].get("module_reachability").is_none());
        // Cached + served under the flop_dependencies query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/flop_dependencies") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "flop_dependencies");
    }

    #[test]
    fn analyze_flop_dependencies_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        // No DUT has flop id 99999 ⇒ an unresolvable target ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "query": "flop_dependencies", "target": "flop:99999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_memory_provenance_and_caches_it() {
        let mut s = McpServer::new();
        // memory_prob = 1.0 makes the DUT likely to carry an inferrable memory; the
        // routing + schema + caching assertions below hold regardless of memory count.
        let cfg = Config {
            seed: 7,
            memory_prob: 1.0,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "memory_provenance" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "memory_provenance");
        // The other queries' vecs are not populated by this kind.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("reach_results").is_none());
        assert!(doc["analysis"].get("flop_dependencies").is_none());
        // Cached + served under the memory_provenance query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/memory_provenance") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "memory_provenance");
    }

    #[test]
    fn analyze_memory_provenance_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        // No DUT has memory id 99999 ⇒ an unresolvable target ⇒ -32602.
        let cfg = Config {
            seed: 7,
            memory_prob: 1.0,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "memory_provenance", "target": "mem:99999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_fsm_provenance_and_caches_it() {
        let mut s = McpServer::new();
        // fsm_prob = 1.0 makes the DUT likely to carry a generated-encoding FSM; the
        // routing + schema + caching assertions below hold regardless of FSM count.
        let cfg = Config {
            seed: 7,
            fsm_prob: 1.0,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "fsm_provenance" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "fsm_provenance");
        // The other queries' vecs are not populated by this kind.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("reach_results").is_none());
        assert!(doc["analysis"].get("memory_provenance").is_none());
        // Cached + served under the fsm_provenance query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/fsm_provenance") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "fsm_provenance");
    }

    #[test]
    fn analyze_fsm_provenance_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        // No DUT has FSM id 99999 ⇒ an unresolvable target ⇒ -32602.
        let cfg = Config {
            seed: 7,
            fsm_prob: 1.0,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "fsm_provenance", "target": "fsm:99999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_node_drivers_and_caches_it() {
        let mut s = McpServer::new();
        // Every DUT has IR nodes, so node_drivers always returns a non-empty adjacency.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_drivers" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "node_drivers");
        let nds = doc["analysis"]["node_drivers"].as_array().unwrap();
        assert!(!nds.is_empty()); // a real DUT has nodes
                                  // Node ids are the ascending 0..len index.
        for (i, nd) in nds.iter().enumerate() {
            assert_eq!(nd["node"].as_u64(), Some(i as u64));
        }
        // At least one gate node carries an `op` + a non-empty operand-driver list.
        assert!(nds.iter().any(|nd| nd["kind"] == "gate"
            && nd.get("op").is_some()
            && !nd["drivers"].as_array().unwrap().is_empty()));
        // The other queries' vecs are not populated by this kind.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("reach_results").is_none());
        assert!(doc["analysis"].get("fsm_provenance").is_none());
        // Cached + served under the node_drivers query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/node_drivers") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "node_drivers");
    }

    #[test]
    fn analyze_node_drivers_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        // No DUT has node id 999999 ⇒ an out-of-range target ⇒ -32602.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_drivers", "target": "node:999999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_node_readers_and_caches_it() {
        let mut s = McpServer::new();
        // Every DUT has IR nodes, so node_readers always returns a non-empty adjacency.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_readers" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["analysis"]["query"], "node_readers");
        let nrs = doc["analysis"]["node_readers"].as_array().unwrap();
        assert!(!nrs.is_empty()); // a real DUT has nodes
                                  // Node ids are the ascending 0..len index.
        for (i, nr) in nrs.iter().enumerate() {
            assert_eq!(nr["node"].as_u64(), Some(i as u64));
        }
        // At least one node is read by a gate ⇒ a non-empty readers list; every reader
        // list is ascending + deduped and every reader is a gate (only gates have operands).
        assert!(nrs
            .iter()
            .any(|nr| !nr["readers"].as_array().unwrap().is_empty()));
        for nr in nrs {
            let readers = nr["readers"].as_array().unwrap();
            let ids: Vec<u64> = readers
                .iter()
                .map(|r| r["node"].as_u64().unwrap())
                .collect();
            let mut sorted = ids.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(ids, sorted, "readers must be ascending + deduped");
            assert!(readers.iter().all(|r| r["kind"] == "gate"));
        }
        // The other queries' vecs are not populated by this kind.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("node_drivers").is_none());
        assert!(doc["analysis"].get("reach_results").is_none());
        // Cached + served under the node_readers query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/node_readers") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "node_readers");
    }

    #[test]
    fn analyze_node_readers_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        // No DUT has node id 999999 ⇒ an out-of-range target ⇒ -32602.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_readers", "target": "node:999999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_unknown_query_is_invalid_params() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 1, "analyze", json!({ "seed": 7, "query": "nope" }));
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_input_reach_unknown_source_is_invalid_params() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "query": "input_reach", "target": "no_such_input" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "target": "no_such_output" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
        assert_eq!(
            resp["error"]["message"],
            "unknown target `no_such_output` for query `output_support`"
        );
    }

    #[test]
    fn analyze_rejects_non_dut_lane() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "lane": "microdesign" }),
        );
        // A tool-level error (isError), not a JSON-RPC protocol error.
        assert_eq!(resp["result"]["isError"], true);
    }

    /// `MCP-ARTIFACT-URI-RESOLUTION.1` — EVERY PUBLISHED ARTIFACT URI IS FOLLOWED,
    /// never reconstructed.
    ///
    /// This is the test whose absence let the defect ship. Every other resource test in
    /// this file `format!`s the URI it is about to read, which proves the *resolver*
    /// works and says nothing about whether a *document* points at something real — and
    /// the `ArtifactDescriptor` pointed at `…/<top>.sv`, which the resolver has never
    /// accepted, through `analyze`, `introspect` and the CLI's `--introspect` alike.
    ///
    /// So this one takes each URI out of the document that published it and feeds that
    /// exact string back, which is the only thing an agent can do with a pointer. It
    /// covers both descriptor mint sites: the module lane and — via a hierarchy config —
    /// the design lane, which had the same bug and no test of its own.
    #[test]
    fn every_published_artifact_uri_resolves() {
        fn follow(server: &mut McpServer, id: i64, uri: &str, what: &str) -> String {
            let resp = server
                .handle(&req(id, "resources/read", json!({ "uri": uri })))
                .unwrap();
            assert!(
                resp.get("error").is_none(),
                "{what} published `{uri}`, which resources/read refused: {:?}",
                resp.get("error"),
            );
            resp["result"]["contents"][0]["text"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        }

        let mut s = McpServer::new();

        // (1) `introspect` — a module artifact.
        let doc: Value = serde_json::from_str(&tool_text_of(&call(
            &mut s,
            1,
            "introspect",
            json!({"seed": 7}),
        )))
        .unwrap();
        let uri = doc["artifact"]["sv"]["uri"].as_str().unwrap().to_string();
        let sv = follow(&mut s, 2, &uri, "introspect's artifact.sv.uri");
        assert!(
            sv.contains("module "),
            "the SV resource is the emitted module"
        );
        assert_eq!(
            doc["artifact"]["sv"]["bytes"].as_u64().unwrap() as usize,
            sv.len(),
            "the descriptor's size hint must describe the resource it points at",
        );

        // (2) `analyze` — the same descriptor, reached through the other tool.
        let doc: Value = serde_json::from_str(&tool_text_of(&call(
            &mut s,
            3,
            "analyze",
            json!({ "seed": 7, "query": "node_drivers" }),
        )))
        .unwrap();
        let uri = doc["artifact"]["sv"]["uri"].as_str().unwrap().to_string();
        assert!(follow(&mut s, 4, &uri, "analyze's artifact.sv.uri").contains("module "));

        // (3) `generate` — publishes its pointers under `resources`, not `artifact`.
        let gen: Value = serde_json::from_str(&tool_text_of(&call(
            &mut s,
            5,
            "generate",
            json!({"seed": 7}),
        )))
        .unwrap();
        for key in ["sv", "introspection"] {
            let uri = gen["resources"][key].as_str().unwrap().to_string();
            assert!(!follow(&mut s, 6, &uri, "generate's resources").is_empty());
        }

        // (4) THE DESIGN LANE — the second descriptor mint site, which had the same
        // defect and, until now, no test that followed anything it published.
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let doc: Value = serde_json::from_str(&tool_text_of(&call(
            &mut s,
            7,
            "introspect",
            json!({ "seed": 42, "config": serde_json::to_value(&cfg).unwrap() }),
        )))
        .unwrap();
        assert_eq!(doc["artifact"]["kind"], "design");
        let uri = doc["artifact"]["sv"]["uri"].as_str().unwrap().to_string();
        assert!(follow(&mut s, 8, &uri, "the DESIGN artifact.sv.uri").contains("module "));

        // (5) AND EVERY URI `resources/list` ADVERTISES, for the artifacts now cached —
        // the surface that was right all along, asserted so the two cannot swap places.
        let list = s.handle(&req(9, "resources/list", json!({}))).unwrap();
        let advertised: Vec<String> = list["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["uri"].as_str().unwrap().to_string())
            .filter(|u| u.starts_with("anvil://artifact/"))
            .collect();
        assert!(
            !advertised.is_empty(),
            "artifacts were cached, so they are advertised"
        );
        for (n, uri) in advertised.iter().enumerate() {
            follow(&mut s, 100 + n as i64, uri, "resources/list");
        }
    }

    #[test]
    fn analyze_on_a_design_routes_through_design_cones() {
        let mut s = McpServer::new();
        // A hierarchy config ⇒ a design artifact ⇒ design_support_cones.
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["artifact"]["kind"], "design");
        assert_eq!(doc["analysis"]["query"], "output_support");
        assert!(!doc["analysis"]["results"].as_array().unwrap().is_empty());
    }

    #[test]
    fn analyze_returns_module_reachability_and_caches_it() {
        let mut s = McpServer::new();
        // A hierarchy config ⇒ a design artifact ⇒ design_module_reachability.
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json, "query": "module_reachability" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["artifact"]["kind"], "design");
        assert_eq!(doc["analysis"]["query"], "module_reachability");
        // module_reachability populates its own vec; the others are empty/omitted.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("reach_results").is_none());
        assert!(doc["analysis"].get("flop_provenance").is_none());
        let mods = doc["analysis"]["module_reachability"].as_array().unwrap();
        assert!(!mods.is_empty(), "a hierarchy design has >= 1 module");
        // The declared top module is reachable at depth 0.
        let top_name = doc["artifact"]["top"].as_str().unwrap();
        let top = mods.iter().find(|m| m["module"] == top_name).unwrap();
        assert_eq!(top["reachable"], true);
        assert_eq!(top["depth"], 0);
        // Cached + served under the module_reachability query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/module_reachability") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "module_reachability");
    }

    #[test]
    fn analyze_module_reachability_unknown_module_is_invalid_params() {
        let mut s = McpServer::new();
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        // No module in the design is named "no_such_module" ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json, "query": "module_reachability", "target": "no_such_module" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_instance_provenance_and_caches_it() {
        let mut s = McpServer::new();
        // A hierarchy config ⇒ a design artifact ⇒ design_instance_provenance descends
        // into the child modules.
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json, "query": "instance_provenance" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["artifact"]["kind"], "design");
        assert_eq!(doc["analysis"]["query"], "instance_provenance");
        // instance_provenance populates its own vec; the others are empty/omitted.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("module_reachability").is_none());
        assert!(doc["analysis"].get("node_readers").is_none());
        let ips = doc["analysis"]["instance_provenance"].as_array().unwrap();
        assert!(!ips.is_empty(), "a hierarchy top instantiates >= 1 child");
        let first = &ips[0];
        assert!(!first["instance"].as_str().unwrap().is_empty());
        assert!(!first["module"].as_str().unwrap().is_empty());
        let role = first["role"].as_str().unwrap();
        assert!(role == "planned_child" || role == "parent_cone");
        // A child leaf has >= 1 output port ⇒ >= 1 cone, named "<instance>.<port>".
        let cones = first["output_support"].as_array().unwrap();
        assert!(!cones.is_empty());
        let inst = first["instance"].as_str().unwrap();
        assert!(cones[0]["target"]
            .as_str()
            .unwrap()
            .starts_with(&format!("{inst}.")));
        // Cached + served under the instance_provenance query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/instance_provenance") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "instance_provenance");
    }

    #[test]
    fn analyze_instance_provenance_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        // No instance in the top is named "no_such_instance" ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json, "query": "instance_provenance", "target": "no_such_instance" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_instance_input_bindings_and_caches_it() {
        let mut s = McpServer::new();
        // A hierarchy config ⇒ a design artifact ⇒ design_instance_input_bindings reads the
        // top instances' input bindings.
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json, "query": "instance_input_bindings" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["artifact"]["kind"], "design");
        assert_eq!(doc["analysis"]["query"], "instance_input_bindings");
        // instance_input_bindings populates its own vec; the others are empty/omitted.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("instance_provenance").is_none());
        assert!(doc["analysis"].get("node_readers").is_none());
        let iibs = doc["analysis"]["instance_input_bindings"]
            .as_array()
            .unwrap();
        assert!(!iibs.is_empty(), "a hierarchy top instantiates >= 1 child");
        // Each instance carries its facts; across them at least one child input is bound, and
        // every binding resolves to a parent node (id + kind + handle).
        let mut total_bindings = 0;
        for ib in iibs {
            assert!(!ib["instance"].as_str().unwrap().is_empty());
            assert!(!ib["module"].as_str().unwrap().is_empty());
            let role = ib["role"].as_str().unwrap();
            assert!(role == "planned_child" || role == "parent_cone");
            for b in ib["input_bindings"].as_array().unwrap() {
                assert!(!b["port"].as_str().unwrap().is_empty());
                assert!(b["driver"]["node"].is_number());
                assert!(!b["driver"]["kind"].as_str().unwrap().is_empty());
                assert!(!b["driver"]["name"].as_str().unwrap().is_empty());
                total_bindings += 1;
            }
        }
        assert!(
            total_bindings >= 1,
            "a depth-1 hierarchy routes >= 1 parent source into a child input"
        );
        // Cached + served under the instance_input_bindings query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/instance_input_bindings") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "instance_input_bindings");
    }

    #[test]
    fn analyze_instance_input_bindings_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        // The generated instance is named "u_0".
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 42, "config": cfg_json, "query": "instance_input_bindings", "target": "u0" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
        assert_eq!(
            resp["error"]["message"],
            "unknown target `u0` for query `instance_input_bindings`"
        );
    }

    #[test]
    fn analyze_returns_longest_path_and_caches_it() {
        let mut s = McpServer::new();
        // A default single-module DUT ⇒ module_longest_path over its output cones.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "longest_path" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["artifact"]["kind"], "module");
        assert_eq!(doc["analysis"]["query"], "longest_path");
        // longest_path populates its own vec; the others are empty/omitted.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("node_drivers").is_none());
        assert!(doc["analysis"].get("instance_input_bindings").is_none());
        let lps = doc["analysis"]["longest_path"].as_array().unwrap();
        assert!(!lps.is_empty(), "a DUT has >= 1 output");
        let mut saw_a_real_chain = false;
        for lp in lps {
            assert!(!lp["target"].as_str().unwrap().is_empty());
            let depth = lp["depth"].as_u64().unwrap() as usize;
            let path = lp["path"].as_array().unwrap();
            // The witnessing chain has exactly `depth` gate steps.
            assert_eq!(path.len(), depth, "depth == path length");
            for step in path {
                assert!(step["node"].is_number());
                assert!(!step["op"].as_str().unwrap().is_empty());
                assert!(step["width"].is_number());
            }
            // A generated output is always driven ⇒ a terminal leaf is present.
            assert!(lp["leaf"]["node"].is_number());
            assert!(!lp["leaf"]["kind"].as_str().unwrap().is_empty());
            assert!(!lp["leaf"]["name"].as_str().unwrap().is_empty());
            if depth >= 1 {
                saw_a_real_chain = true;
            }
        }
        assert!(
            saw_a_real_chain,
            "a non-trivial DUT has >= 1 multi-gate output cone"
        );
        // Cached + served under the longest_path query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/longest_path") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "longest_path");
    }

    #[test]
    fn analyze_longest_path_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        // No output named "no_such_output" ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "longest_path", "target": "no_such_output" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_node_reach_and_caches_it() {
        let mut s = McpServer::new();
        // A default single-module DUT ⇒ module_node_reach over every IR node.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_reach" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["artifact"]["kind"], "module");
        assert_eq!(doc["analysis"]["query"], "node_reach");
        // node_reach populates its own vec; the others are empty/omitted.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("node_readers").is_none());
        assert!(doc["analysis"].get("longest_path").is_none());
        let nrs = doc["analysis"]["node_reach"].as_array().unwrap();
        assert!(!nrs.is_empty(), "a DUT has >= 1 IR node");
        let mut saw_a_node_reaching_an_output = false;
        for nr in nrs {
            assert!(nr["node"].is_number());
            assert!(!nr["kind"].as_str().unwrap().is_empty());
            assert!(nr["width"].is_number());
            let outs = nr["reaches_outputs"].as_array().unwrap();
            let flops = nr["reaches_flops"].as_array().unwrap();
            // fanout_targets is the total sink count.
            assert_eq!(
                nr["fanout_targets"].as_u64().unwrap() as usize,
                outs.len() + flops.len(),
                "fanout_targets == reaches_outputs + reaches_flops"
            );
            if !outs.is_empty() {
                saw_a_node_reaching_an_output = true;
            }
        }
        assert!(
            saw_a_node_reaching_an_output,
            "a DUT has >= 1 driven output ⇒ some node reaches it"
        );
        // Cached + served under the node_reach query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/node_reach") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "node_reach");
    }

    #[test]
    fn analyze_node_reach_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        // No node with id 999999 ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_reach", "target": "node:999999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    #[test]
    fn analyze_returns_reach_path_and_caches_it() {
        let mut s = McpServer::new();
        // A default single-module DUT ⇒ module_reach_path over every IR node.
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "reach_path" }),
        );
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["artifact"]["kind"], "module");
        assert_eq!(doc["analysis"]["query"], "reach_path");
        // reach_path populates its own vec; the others are empty/omitted.
        assert!(doc["analysis"]["results"].as_array().unwrap().is_empty());
        assert!(doc["analysis"].get("node_reach").is_none());
        assert!(doc["analysis"].get("longest_path").is_none());
        let rps = doc["analysis"]["reach_path"].as_array().unwrap();
        assert!(!rps.is_empty(), "a DUT has >= 1 IR node");
        let mut saw_a_node_reaching_a_sink = false;
        for rp in rps {
            assert!(rp["node"].is_number());
            // depth == path.len() for every entry (the witness invariant).
            let path_len = rp["path"].as_array().unwrap().len();
            assert_eq!(
                rp["depth"].as_u64().unwrap() as usize,
                path_len,
                "depth == path.len()"
            );
            // A present sink lives in the output_support/longest_path target namespace; an absent
            // sink means the node reaches nothing (empty path).
            if rp.get("sink").is_some() {
                saw_a_node_reaching_a_sink = true;
            }
        }
        assert!(
            saw_a_node_reaching_a_sink,
            "a DUT has >= 1 driven output ⇒ some node has a forward path to a sink"
        );
        // Cross-check against node_reach on the same artifact: a node has a reach_path sink iff its
        // node_reach fanout_targets > 0 (the headline consistency invariant).
        let nr_resp = call(
            &mut s,
            2,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "node_reach" }),
        );
        let nr_doc: Value = serde_json::from_str(&tool_text_of(&nr_resp)).unwrap();
        let nrs = nr_doc["analysis"]["node_reach"].as_array().unwrap();
        assert_eq!(rps.len(), nrs.len(), "one entry per node either way");
        let mut mismatches = 0;
        for (rp, nr) in rps.iter().zip(nrs.iter()) {
            let has_sink = rp.get("sink").is_some();
            let reaches = nr["fanout_targets"].as_u64().unwrap() > 0;
            if has_sink != reaches {
                mismatches += 1;
            }
        }
        assert_eq!(
            mismatches, 0,
            "reach_path.sink.is_some() must agree with node_reach.fanout_targets > 0 for every node"
        );
        // Cached + served under the reach_path query key.
        let run_id = doc["request"]["run_id"].as_str().unwrap().to_string();
        let read = s
            .handle(&req(
                3,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/analysis/reach_path") }),
            ))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let cached: Value = serde_json::from_str(text).unwrap();
        assert_eq!(cached["analysis"]["query"], "reach_path");
    }

    #[test]
    fn analyze_reach_path_unknown_target_is_invalid_params() {
        let mut s = McpServer::new();
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        // No node with id 999999 ⇒ -32602.
        let resp = call(
            &mut s,
            1,
            "analyze",
            json!({ "seed": 7, "config": cfg_json, "query": "reach_path", "target": "node:999999" }),
        );
        assert_eq!(resp["error"]["code"].as_i64(), Some(INVALID_PARAMS));
    }

    /// A recorded `tool_matrix_report.json` fragment with the exact shape the
    /// projection reads: the computed `coverage_gaps`, the `coverage` object
    /// (with both lit and dark `saw_*` facts), run metadata, and a tool summary.
    fn sample_report() -> Value {
        json!({
            "scenario_set": "Phase4Hierarchy",
            "scenario_count": 210,
            "total_modules": 840,
            "artifact_kind": "design",
            "yosys_mode": "both",
            "coverage_gaps": ["missing gate category shift", "matrix never produced a comb-only module"],
            "coverage": {
                "saw_hierarchy_design": true,
                "saw_fsm_design": false,
                "saw_inferrable_memory_design": false,
                "construction_strategies": ["sequential", "shuffled"]
            },
            "tool_summary": {
                "verilator_passed": 838,
                "verilator_failed": 2
            }
        })
    }

    #[test]
    fn coverage_gaps_projects_a_recorded_report_inline() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            40,
            "coverage_gaps",
            json!({ "report": sample_report() }),
        );
        assert_eq!(resp["result"]["isError"], false);
        let out: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        // The recorded gap list is relayed verbatim (no recompute).
        assert_eq!(
            out["coverage_gaps"],
            json!([
                "missing gate category shift",
                "matrix never produced a comb-only module"
            ])
        );
        assert_eq!(out["gap_count"], 2);
        assert_eq!(out["clean"], false);
        assert_eq!(out["scenario_set"], "Phase4Hierarchy");
        assert_eq!(out["total_modules"], 840);
        assert_eq!(out["tool_summary"]["verilator_failed"], 2);
        // Dark facts = recorded `saw_*` booleans that are still false, sorted;
        // lit facts and non-`saw_` fields are excluded.
        assert_eq!(
            out["dark_coverage_facts"],
            json!(["saw_fsm_design", "saw_inferrable_memory_design"])
        );
    }

    #[test]
    fn coverage_gaps_reads_a_recorded_report_from_path() {
        // Per-process, so a second concurrent `cargo test` on this clone
        // cannot remove the file between this write and the read below
        // (`CI-GATE-HEALTH.10`).
        let dir = crate::paths::process_scratch("anvil-mcp-coverage-gaps-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(REPORT_FILE_NAME);
        std::fs::write(&path, serde_json::to_string(&sample_report()).unwrap()).unwrap();

        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            41,
            "coverage_gaps",
            json!({ "report_path": path.to_str().unwrap() }),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(resp["result"]["isError"], false);
        let out: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(out["gap_count"], 2);
        assert_eq!(out["artifact_kind"], "design");
    }

    /// The shared parser honours `profile` on every tool, so the `hunt` schema has to
    /// advertise it, or an agent reading the schema never learns it can.
    #[test]
    fn the_hunt_schema_advertises_profile() {
        let mut s = McpServer::new();
        let resp = s
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
            .unwrap();
        let list: Value = serde_json::from_str(&resp).unwrap();
        let hunt = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "hunt")
            .unwrap();
        assert!(hunt["inputSchema"]["properties"]["profile"].is_object());
    }

    /// `report_path` answers only for the file `tool_matrix` writes. It used to open
    /// anything, and its errors said whether a file existed and where parsing stopped.
    #[test]
    fn coverage_gaps_report_path_reads_only_a_report_file() {
        let mut s = McpServer::new();
        for path in ["Cargo.toml", "/etc/hosts", "tool_matrix_report.json.bak"] {
            let resp = call(&mut s, 42, "coverage_gaps", json!({ "report_path": path }));
            assert_eq!(resp["result"]["isError"], true);
            let text = tool_text_of(&resp);
            assert!(text.contains(REPORT_FILE_NAME), "{path}: {text}");
            assert!(
                !text.contains("not valid JSON"),
                "{path} was opened: {text}"
            );
        }
    }

    /// A network client cannot name a file at all, including a real report, and it
    /// keeps the inline form.
    #[test]
    fn coverage_gaps_report_path_is_refused_for_a_network_client() {
        let dir = crate::paths::process_scratch("anvil-mcp-coverage-gaps-network-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(REPORT_FILE_NAME);
        std::fs::write(&path, serde_json::to_string(&sample_report()).unwrap()).unwrap();

        let mut s = McpServer::for_network();
        let resp = call(
            &mut s,
            43,
            "coverage_gaps",
            json!({ "report_path": path.to_str().unwrap() }),
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("refused over HTTP"));

        let inline = call(
            &mut s,
            44,
            "coverage_gaps",
            json!({ "report": sample_report() }),
        );
        assert_eq!(inline["result"]["isError"], false);
    }

    #[test]
    fn coverage_gaps_reports_clean_when_no_gaps() {
        let mut report = sample_report();
        report["coverage_gaps"] = json!([]);
        let mut s = McpServer::new();
        let resp = call(&mut s, 42, "coverage_gaps", json!({ "report": report }));
        let out: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(out["gap_count"], 0);
        assert_eq!(out["clean"], true);
    }

    #[test]
    fn coverage_gaps_errors_on_missing_report() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 43, "coverage_gaps", json!({}));
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("provide a recorded tool_matrix report"));
    }

    #[test]
    fn coverage_gaps_errors_on_both_inline_and_path() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            44,
            "coverage_gaps",
            json!({ "report": sample_report(), "report_path": ".cache/anvil-sandbox/x.json" }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("exactly one"));
    }

    #[test]
    fn coverage_gaps_errors_when_report_is_not_a_matrix_report() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            45,
            "coverage_gaps",
            json!({ "report": json!({ "unrelated": true }) }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("missing a `coverage_gaps` array"));
    }

    #[test]
    fn generate_microdesign_lane_round_trips_and_serves_manifest() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            50,
            "generate",
            json!({ "seed": 1, "lane": "microdesign" }),
        );
        assert_eq!(resp["result"]["isError"], false);
        let summary: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(summary["lane"], "microdesign");
        assert_eq!(summary["kind"], "microdesign");
        let run_id = summary["run_id"].as_str().unwrap().to_string();
        // The manifest resource is advertised and readable.
        let manifest_uri = summary["resources"]["manifest"].as_str().unwrap();
        assert_eq!(manifest_uri, format!("anvil://artifact/{run_id}/manifest"));
        let read = s
            .handle(&req(51, "resources/read", json!({ "uri": manifest_uri })))
            .unwrap();
        let text = read["result"]["contents"][0]["text"].as_str().unwrap();
        let manifest: Value = serde_json::from_str(text).unwrap();
        // The served manifest IS the lane's expected-facts manifest verbatim
        // (same `top` the generator emitted) — no recomputation.
        assert_eq!(manifest["top"], summary["top"]);
        assert!(manifest.get("params").is_some());
    }

    #[test]
    fn introspect_frontend_lane_points_at_manifest_resource() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            52,
            "introspect",
            json!({ "seed": 12345, "lane": "frontend", "n_params": 4, "n_children": 2 }),
        );
        assert_eq!(resp["result"]["isError"], false);
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["lane"], "frontend");
        assert_eq!(doc["artifact"]["kind"], "frontend");
        assert_eq!(
            doc["request"]["knobs"],
            json!({ "n_params": 4, "n_children": 2 })
        );
        // Per schema §5/§6.5 the manifest is INLINED in the payload under
        // `frontend_manifest` (small + stable), AND also pointed at by the
        // `artifact.manifest` resource (§4). DUT-only payload is absent.
        let run_id = doc["request"]["run_id"].as_str().unwrap();
        assert_eq!(
            doc["artifact"]["manifest"]["uri"],
            format!("anvil://artifact/{run_id}/manifest")
        );
        let inlined = doc["introspection"]["frontend_manifest"].clone();
        assert!(inlined.is_object(), "frontend_manifest must be inlined");
        assert_eq!(inlined["top"], doc["artifact"]["top"]);
        assert!(inlined.get("instances").is_some());
        assert!(doc["introspection"].get("module_metrics").is_none());
        // The inlined facts equal the served manifest resource (one source).
        let manifest_uri = doc["artifact"]["manifest"]["uri"].as_str().unwrap();
        let read = s
            .handle(&req(59, "resources/read", json!({ "uri": manifest_uri })))
            .unwrap();
        let served: Value =
            serde_json::from_str(read["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(inlined, served);
    }

    #[test]
    fn non_dut_lane_run_id_is_deterministic_and_knob_sensitive() {
        let mut s = McpServer::new();
        let a = call(
            &mut s,
            53,
            "introspect",
            json!({ "seed": 7, "lane": "microdesign", "n_params": 5 }),
        );
        let b = call(
            &mut s,
            54,
            "introspect",
            json!({ "seed": 7, "lane": "microdesign", "n_params": 5 }),
        );
        let c = call(
            &mut s,
            55,
            "introspect",
            json!({ "seed": 7, "lane": "microdesign", "n_params": 6 }),
        );
        let id = |r: &Value| {
            serde_json::from_str::<Value>(&tool_text_of(r)).unwrap()["request"]["run_id"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert_eq!(id(&a), id(&b)); // same (seed, lane, knobs) ⇒ same address
        assert_ne!(id(&a), id(&c)); // differing scoped knobs ⇒ different address
    }

    #[test]
    fn unknown_lane_is_a_tool_error() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 56, "generate", json!({ "seed": 1, "lane": "nope" }));
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown lane 'nope'"));
    }

    #[test]
    fn default_dut_lane_generate_has_no_manifest_resource() {
        // The default lane (omitted / "dut") is the unchanged DUT path: a
        // module/design artifact with no manifest resource.
        let mut s = McpServer::new();
        let resp = call(&mut s, 57, "generate", json!({ "seed": 7 }));
        let summary: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(summary["lane"], "dut");
        assert!(summary["resources"].get("manifest").is_none());
        // Reading a manifest resource for a DUT artifact is a clean
        // JSON-RPC error (the DUT lane has no manifest).
        let run_id = summary["run_id"].as_str().unwrap();
        let read = s
            .handle(&req(
                58,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/manifest") }),
            ))
            .unwrap();
        assert!(read["error"].is_object());
        assert!(read["error"]["message"]
            .as_str()
            .unwrap()
            .contains("has no manifest"));
    }

    #[test]
    fn introspect_tool_round_trips_to_the_schema_document() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 2, "introspect", json!({ "seed": 42 }));
        assert_eq!(resp["result"]["isError"], false);
        let doc: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(doc["schema_version"], "1.75");
        assert_eq!(doc["lane"], "dut");
        assert_eq!(doc["request"]["seed"], 42);
        // Matches the introspect surface exactly (same construction-truth).
        let cfg = Config {
            seed: 42,
            ..Config::default()
        };
        let mut gen = Generator::new(cfg.clone());
        let m = gen.generate_module();
        let direct = serde_json::to_value(introspect::module_document(42, &cfg, &m)).unwrap();
        assert_eq!(doc, direct);
    }

    #[test]
    fn generation_trace_is_bounded_and_scoped_to_one_call() {
        let mut server = McpServer::new();
        let mut generate = |args| {
            let reply = call(&mut server, 1, "generate", args);
            assert_eq!(reply["result"]["isError"], false, "{reply}");
            serde_json::from_str::<Value>(&tool_text_of(&reply)).unwrap()
        };
        let plain = generate(json!({ "seed": 1 }));
        let mut previous_bytes = 0;
        for level in ["low", "medium", "high", "debug"] {
            let args = json!({ "seed": 1, "trace": level });
            let mut traced = generate(args.clone());
            assert_eq!(traced, generate(args));
            let trace = traced.as_object_mut().unwrap().remove("trace").unwrap();
            assert_eq!(plain, traced);
            let text = trace["text"].as_str().unwrap();
            assert!(
                text.contains("anvil::gen"),
                "missing generator events at {level}"
            );
            assert!(text.ends_with('\n'));
            assert!(text.len() <= generation_trace::CAPTURE_LIMIT);
            let truncated = matches!(level, "high" | "debug");
            assert_eq!(trace["truncated"], truncated);
            if level != "debug" {
                assert!(text.len() > previous_bytes);
            }
            previous_bytes = text.len();
            assert_eq!(text.contains("intern_constant new"), level == "debug");
        }
        assert_eq!(plain, generate(json!({ "seed": 1, "trace": "off" })));
        assert_eq!(plain, generate(json!({ "seed": 1 })));

        let invalid = call(
            &mut server,
            2,
            "generate",
            json!({ "seed": 37, "trace": true }),
        );
        assert_eq!(invalid["result"]["isError"], true);
        assert!(tool_text_of(&invalid).contains("invalid trace level"));
        assert_eq!(server.shared.cache.lock().unwrap().standalone.len(), 1);
    }

    #[test]
    fn generate_batch_preserves_stream_identity_and_replaces_only_complete_batches() {
        let mut server = McpServer::new();
        let single = call(&mut server, 1, "generate", json!({ "seed": 42 }));
        let batch = call(
            &mut server,
            2,
            "generate_batch",
            json!({ "seed": 42, "count": 2 }),
        );
        assert_eq!(batch["result"]["isError"], false, "{batch}");
        let items = batch["result"]["structuredContent"]["artifacts"]
            .as_array()
            .unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["stream_index"], 0);
        assert_eq!(
            items[0]["run_id"],
            single["result"]["structuredContent"]["run_id"]
        );
        assert_eq!(items[1]["stream_index"], 1);
        assert_ne!(items[0]["run_id"], items[1]["run_id"]);
        let get_resource = |server: &mut McpServer, uri: &Value| {
            server
                .handle(&req(3, "resources/read", json!({ "uri": uri })))
                .unwrap()
        };
        let uri = &items[1]["resources"]["introspection"];
        let resource = get_resource(&mut server, uri);
        let document: introspect::IntrospectionDocument =
            serde_json::from_str(resource["result"]["contents"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(document.request.seed, 42);
        assert_eq!(document.request.stream_index.unwrap().get(), 1);
        assert_eq!(
            document.request.run_id,
            items[1]["run_id"].as_str().unwrap()
        );
        assert_eq!(
            document.artifact.sv.uri,
            items[1]["resources"]["sv"].as_str().unwrap()
        );
        let sv = get_resource(&mut server, &items[1]["resources"]["sv"]);
        assert_eq!(
            rebuild_sv_for(&document).unwrap(),
            sv["result"]["contents"][0]["text"].as_str().unwrap(),
        );

        let larger = call(
            &mut server,
            4,
            "generate_batch",
            json!({ "seed": 42, "count": 3 }),
        );
        assert_eq!(larger["result"]["isError"], false, "{larger}");
        assert_eq!(
            &larger["result"]["structuredContent"]["artifacts"]
                .as_array()
                .unwrap()[..2],
            items,
        );
        for args in [
            json!({}),
            json!({ "count": 0 }),
            json!({ "count": MAX_BATCH_ARTIFACTS + 1 }),
            json!({ "count": 2, "lane": "frontend" }),
        ] {
            let invalid = call(&mut server, 5, "generate_batch", args);
            assert_eq!(invalid["result"]["isError"], true, "{invalid}");
        }
        let control = Arc::new(request_budget::RequestControl::default());
        let cancelled = request_budget::with_control(
            Arc::clone(&control),
            Some(Box::new(move |_, _| {
                control.cancel();
                Ok(())
            })),
            || {
                call(
                    &mut server,
                    6,
                    "generate_batch",
                    json!({ "seed": 43, "count": 2 }),
                )
            },
        )
        .unwrap();
        assert_eq!(cancelled["result"]["isError"], true, "{cancelled}");
        assert_eq!(get_resource(&mut server, uri), resource);

        let list = server.handle(&req(7, "resources/list", json!({}))).unwrap();
        assert_eq!(
            list["result"]["resources"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|resource| resource["uri"] == items[0]["resources"]["sv"])
                .count(),
            1,
        );
        let replacement = call(
            &mut server,
            8,
            "generate_batch",
            json!({ "seed": 43, "count": 1 }),
        );
        assert_eq!(replacement["result"]["isError"], false, "{replacement}");
        assert!(get_resource(&mut server, uri)["error"].is_object());
        assert!(get_resource(&mut server, &items[0]["resources"]["sv"])["result"].is_object());
    }

    #[test]
    fn generate_then_read_resources_round_trips() {
        let mut s = McpServer::new();
        let gen_resp = call(&mut s, 3, "generate", json!({ "seed": 7 }));
        let summary: Value = serde_json::from_str(&tool_text_of(&gen_resp)).unwrap();
        let run_id = summary["run_id"].as_str().unwrap().to_string();
        assert_eq!(summary["kind"], "module");

        // resources/list now includes this artifact + the static catalogs.
        let list = s.handle(&req(4, "resources/list", json!({}))).unwrap();
        let uris: Vec<String> = list["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["uri"].as_str().unwrap().to_string())
            .collect();
        assert!(uris.contains(&"anvil://catalog/knobs".to_string()));
        assert!(uris.contains(&format!("anvil://artifact/{run_id}/sv")));

        // resources/read the SV: non-empty SystemVerilog.
        let sv_resp = s
            .handle(&req(
                5,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/sv") }),
            ))
            .unwrap();
        let sv = sv_resp["result"]["contents"][0]["text"].as_str().unwrap();
        assert!(sv.contains("module "));

        // resources/read the introspection document.
        let doc_resp = s
            .handle(&req(
                6,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/introspection") }),
            ))
            .unwrap();
        let doc: Value =
            serde_json::from_str(doc_resp["result"]["contents"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(doc["schema_version"], "1.75");
    }

    #[test]
    fn dump_config_returns_effective_config() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 7, "dump_config", json!({ "seed": 9 }));
        let cfg: Config = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(cfg.seed, 9);
    }

    #[test]
    fn catalog_resources_are_readable() {
        let mut s = McpServer::new();
        let resp = s
            .handle(&req(
                8,
                "resources/read",
                json!({ "uri": "anvil://catalog/knobs" }),
            ))
            .unwrap();
        let cfg: Config =
            serde_json::from_str(resp["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(cfg.seed, Config::default().seed);
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2a.2` — the adapter catalog is listed and
    /// readable, projecting the closed registry as `{id, binary, present,
    /// supports_facts}` so an agent can discover the downstream tools over the
    /// API alone (decision `0017`). `present` is environment-dependent (a live
    /// probe), so the test asserts the *shape*, not which tools are installed.
    #[test]
    fn adapter_catalog_resource_lists_the_registry() {
        let mut s = McpServer::new();
        // The catalog is advertised in resources/list.
        let listed = s.handle(&req(1, "resources/list", json!({}))).unwrap();
        let uris: Vec<&str> = listed["result"]["resources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| r["uri"].as_str())
            .collect();
        assert!(uris.contains(&"anvil://catalog/adapters"));

        // It reads back as the five registered adapters (the three originals then
        // the new adapters `sv2v`, `slang`), in registry order, each with the four
        // projected fields.
        let resp = s
            .handle(&req(
                2,
                "resources/read",
                json!({ "uri": "anvil://catalog/adapters" }),
            ))
            .unwrap();
        let body: Value =
            serde_json::from_str(resp["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        let entries = body["adapters"].as_array().unwrap();
        let ids: Vec<&str> = entries.iter().filter_map(|a| a["id"].as_str()).collect();
        assert_eq!(ids, vec!["verilator", "yosys", "iverilog", "sv2v", "slang"]);
        for entry in entries {
            assert!(entry["binary"].is_string());
            assert!(entry["present"].is_boolean());
            // slang is the first fact-bearing adapter (`extract_facts` JSON-AST);
            // the others are accept/warn/reject only.
            let expects_facts = entry["id"] == json!("slang");
            assert_eq!(entry["supports_facts"], json!(expects_facts));
        }
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2b.1` — the new `sv2v` adapter is selectable
    /// through the same `tools` arg the validate/divergence/minimize/hunt controlled
    /// tools share (decision `0017` API-completeness): `parse_validate_tools` maps it
    /// onto the allow-list, and an unknown name is still a clean error that names the
    /// allowed set (now including `sv2v`).
    #[test]
    fn parse_validate_tools_accepts_sv2v_and_rejects_unknown() {
        assert_eq!(
            parse_validate_tools(&json!({ "tools": ["verilator", "sv2v"] })).unwrap(),
            vec![AcceptanceTool::Verilator, AcceptanceTool::Sv2v]
        );
        let err = parse_validate_tools(&json!({ "tools": ["nope"] })).unwrap_err();
        assert!(
            err.contains("sv2v"),
            "the allow-list error must name sv2v: {err}"
        );
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.1` — the fact-bearing `slang` adapter is
    /// selectable through the same `tools` arg (decision `0017` API-completeness),
    /// and the allow-list error now names it too.
    #[test]
    fn parse_validate_tools_accepts_slang() {
        assert_eq!(
            parse_validate_tools(&json!({ "tools": ["verilator", "slang"] })).unwrap(),
            vec![AcceptanceTool::Verilator, AcceptanceTool::Slang]
        );
        let err = parse_validate_tools(&json!({ "tools": ["nope"] })).unwrap_err();
        assert!(
            err.contains("slang"),
            "the allow-list error must name slang: {err}"
        );
    }

    /// `SHADOW-ENUMERATION-SWEEP.6` (decision `0033`, repair **R1** + its **R3**
    /// guard) — every controlled tool that takes a `tools` argument must
    /// advertise the **whole** closed adapter registry in its JSON-schema
    /// `enum`, in registry order.
    ///
    /// The four `enum`s used to be hand-typed copies of one five-entry list, so
    /// a sixth adapter would have been selectable by `validate`/`hunt`/
    /// `divergence` yet invisible to an agent reading the schema — an
    /// API-contract divergence against decision `0017`, and one the compiler
    /// cannot see (they were string literals inside a JSON blob). The expected
    /// set is derived from [`downstream::adapters`] here too, so this guard
    /// introduces no second list; it exists to catch a *future* tool that
    /// retypes the array instead of reading [`registered_adapter_ids`].
    #[test]
    fn every_controlled_tool_schema_advertises_the_whole_adapter_registry() {
        let expected: Vec<Value> = downstream::adapters()
            .iter()
            .map(|a| json!(a.id()))
            .collect();
        let listed = McpServer::new().tools_list();
        let mut checked = 0usize;
        for tool in listed["tools"].as_array().unwrap() {
            let name = tool["name"].as_str().unwrap();
            let Some(tools_arg) = tool["inputSchema"]["properties"].get("tools") else {
                continue;
            };
            let advertised = tools_arg["items"]["enum"].as_array().unwrap_or_else(|| {
                panic!("tool `{name}` takes a `tools` argument with no string `enum` allow-list")
            });
            assert_eq!(
                advertised, &expected,
                "tool `{name}` advertises a `tools` allow-list that is not the adapter registry"
            );
            checked += 1;
        }
        // Anti-decay: a walk that silently matches nothing would pass vacuously.
        // Keep the walk non-vacuous if a controlled schema stops advertising `tools`.
        assert!(
            checked >= 5,
            "expected at least five controlled tools to advertise a `tools` \
             allow-list, found {checked}"
        );
    }

    /// `SHADOW-ENUMERATION-SWEEP.6` — the two agent-facing **prose** surfaces
    /// that spell the allow-list out must name every registered adapter.
    ///
    /// This is the guard that caught a **live** defect rather than a latent one:
    /// before the fix the server `instructions` named three adapters and
    /// `validate`'s description four, against a registry of five. Prose is a
    /// contract too — it is what an agent reads before it ever inspects a
    /// schema — so it derives from the registry like the `enum`s do.
    #[test]
    fn agent_facing_prose_names_every_registered_adapter() {
        let mut s = McpServer::new();
        let init = s.handle(&req(1, "initialize", json!({}))).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap().to_string();
        let listed = s.tools_list();
        let validate_description = listed["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == json!("validate"))
            .expect("the validate tool must be listed")["description"]
            .as_str()
            .unwrap()
            .to_string();
        for id in registered_adapter_ids() {
            assert!(
                instructions.contains(id),
                "the server instructions must name every vetted adapter; missing `{id}`"
            );
            assert!(
                validate_description.contains(id),
                "validate's description must name every vetted adapter; missing `{id}`"
            );
        }
    }

    /// `SHADOW-ENUMERATION-SWEEP.6` — the off-allow-list error must name every
    /// registered adapter, so a rejected agent is told the *whole* set it may
    /// choose from. Generalizes the two per-adapter assertions above
    /// (`sv2v`/`slang`), which stay as the landing-slice regression pins.
    #[test]
    fn the_unknown_tool_error_names_every_registered_adapter() {
        let err = parse_validate_tools(&json!({ "tools": ["nope"] })).unwrap_err();
        for id in registered_adapter_ids() {
            assert!(
                err.contains(id),
                "the allow-list error must name every vetted adapter; missing `{id}`: {err}"
            );
        }
    }

    #[test]
    fn unknown_method_is_a_jsonrpc_error() {
        let mut s = McpServer::new();
        let resp = s.handle(&req(9, "no/such/method", json!({}))).unwrap();
        assert_eq!(resp["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn unknown_resource_uri_is_an_error() {
        let mut s = McpServer::new();
        let resp = s
            .handle(&req(10, "resources/read", json!({ "uri": "anvil://nope" })))
            .unwrap();
        assert_eq!(resp["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn invalid_config_is_a_tool_error_not_a_panic() {
        let mut s = McpServer::new();
        // min_width > max_width fails Config::validate().
        let bad = json!({ "seed": 0, "config": { "min_width": 99, "max_width": 1 } });
        let resp = call(&mut s, 11, "introspect", bad);
        // Full-config deserialize fails (missing fields) OR validate fails;
        // either way it is a clean tool error, never a panic.
        assert_eq!(resp["result"]["isError"], true);
        assert!(resp["result"].get("structuredContent").is_none());
    }

    #[test]
    fn handle_line_round_trips_json_text() {
        let mut s = McpServer::new();
        let out = s
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
            .unwrap();
        assert!(out.contains("\"generate\""));
        // A blank line is ignored.
        assert!(s.handle_line("   ").is_none());
        // A malformed line yields a parse-error response, not a panic.
        let perr = s.handle_line("{not json").unwrap();
        assert!(perr.contains("-32700"));
    }

    #[test]
    fn generate_run_id_is_deterministic() {
        let mut s = McpServer::new();
        let a = tool_text_of(&call(&mut s, 1, "generate", json!({ "seed": 5 })));
        let b = tool_text_of(&call(&mut s, 2, "generate", json!({ "seed": 5 })));
        let ra: Value = serde_json::from_str(&a).unwrap();
        let rb: Value = serde_json::from_str(&b).unwrap();
        assert_eq!(ra["run_id"], rb["run_id"]);
    }

    #[test]
    fn validate_tool_no_tools_round_trips_and_audits() {
        let mut s = McpServer::new();
        // Audit log starts empty.
        let empty = s
            .handle(&req(
                20,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let log: Value =
            serde_json::from_str(empty["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(log.as_array().unwrap().len(), 0);

        // `tools: []` exercises the generate+sandbox path without needing any
        // external tool present — portable.
        let resp = call(&mut s, 21, "validate", json!({ "seed": 7, "tools": [] }));
        assert_eq!(resp["result"]["isError"], false);
        let report: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(report["lane"], "dut");
        assert_eq!(report["kind"], "module");
        assert_eq!(report["ok"], true);
        assert!(report["declined"].is_null());
        assert_eq!(report["tools"].as_array().unwrap().len(), 0);

        // The call was audit-logged with its reproducible run_id.
        let after = s
            .handle(&req(
                22,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let log: Value =
            serde_json::from_str(after["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        let entries = log.as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["tool"], "validate");
        assert_eq!(entries[0]["run_id"], report["run_id"]);
        assert_eq!(entries[0]["seed"], 7);
    }

    #[test]
    fn validate_tool_rejects_unknown_tool_name() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            23,
            "validate",
            json!({ "seed": 0, "tools": ["bash"] }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown tool"));
        // A rejected call must not be audit-logged (it never ran).
        let log = s
            .handle(&req(
                24,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(entries.as_array().unwrap().len(), 0);
    }

    #[test]
    fn validate_tool_rejects_unknown_yosys_mode() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            25,
            "validate",
            json!({ "seed": 0, "tools": [], "yosys_mode": "turbo" }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown yosys_mode"));
    }

    #[test]
    fn minimize_tool_no_repro_round_trips_and_audits() {
        let mut s = McpServer::new();
        // `tools: []` ⇒ the validate oracle is vacuously ok ⇒ nothing
        // reproduces. Portable: needs no external tool present.
        let resp = call(&mut s, 30, "minimize", json!({ "seed": 7, "tools": [] }));
        assert_eq!(resp["result"]["isError"], false);
        let report: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(report["seed"], 7);
        assert_eq!(report["reproduced_initial"], false);
        assert_eq!(report["reductions"].as_array().unwrap().len(), 0);
        assert_eq!(report["oracle_calls"], 1);
        assert!(report["final_validation"].is_null());

        // The call was audit-logged as a minimize entry.
        let log = s
            .handle(&req(
                31,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        let entries = entries.as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["tool"], "minimize");
        assert_eq!(entries[0]["seed"], 7);
        assert_eq!(entries[0]["reproduced_initial"], false);
    }

    #[test]
    fn minimize_tool_rejects_unknown_tool_name() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            32,
            "minimize",
            json!({ "seed": 0, "tools": ["rm -rf /"] }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown tool"));
    }

    #[test]
    fn minimize_tool_rejects_zero_budget() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            33,
            "minimize",
            json!({ "seed": 0, "tools": [], "max_oracle_calls": 0 }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("max_oracle_calls"));
    }

    // --- The controlled `hunt` tool (`BUG-HUNT-ORCHESTRATION.2c`) -------------

    /// `tools: []` makes every seed downstream-clean (vacuously), so a hunt
    /// sweep round-trips a `HuntReport` with all-clean verdicts and is recorded
    /// as one top-level `hunt` audit entry — no external tool needed (portable).
    #[test]
    fn hunt_tool_no_tools_sweep_round_trips_and_audits() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            40,
            "hunt",
            json!({ "seed": 7, "seeds": 3, "tools": [] }),
        );
        assert_eq!(resp["result"]["isError"], false);
        let report: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(report["lane"], "dut");
        assert_eq!(report["base_seed"], 7);
        assert_eq!(report["seeds"], 3);
        assert_eq!(report["verdicts"].as_array().unwrap().len(), 3);
        assert!(report["failures"].as_array().unwrap().is_empty());
        assert_eq!(report["summary"]["n_clean"], 3);
        assert_eq!(report["summary"]["n_failures"], 0);

        // The sweep is recorded as a single top-level `hunt` audit entry.
        let log = s
            .handle(&req(
                41,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        let entries = entries.as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["tool"], "hunt");
        assert_eq!(entries[0]["base_seed"], 7);
        assert_eq!(entries[0]["seeds"], 3);
        assert_eq!(entries[0]["n_failures"], 0);
    }

    #[test]
    fn hunt_publishes_findings_and_caches_only_available_artifacts() {
        let mut server = McpServer::new();
        let cfg = Config::default();
        // Supply the report that generation would yield if its IR failed
        // validation, without maintaining a deliberately broken generator.
        let finding = |seed, tool: &str, detection: &str, detail: &str| hunt::HuntFailure {
            seed,
            run_id: introspect::content_run_id(
                "dut",
                seed,
                &Config {
                    seed,
                    ..cfg.clone()
                },
            ),
            failing_tool: tool.to_string(),
            failing_argv: Vec::new(),
            first_error: Some(detail.to_string()),
            detection: detection.to_string(),
            minimized: None,
            diff_sim: None,
            divergence: None,
            bundle: None,
        };
        let failures = vec![
            finding(7, "anvil", "generator_invalid_artifact", "invalid circuit"),
            finding(8, "iverilog", "reject", "diagnostic from a downstream tool"),
        ];
        let report = HuntReport {
            base_seed: 7,
            seeds: 2,
            lane: "dut".to_string(),
            verdicts: failures
                .iter()
                .map(|failure| hunt::HuntVerdict {
                    seed: failure.seed,
                    run_id: failure.run_id.clone(),
                    ok: false,
                    declined: None,
                    diff_sim: None,
                    tools_not_run: Vec::new(),
                })
                .collect(),
            failures,
            summary: hunt::HuntSummary {
                n_seeds: 2,
                n_clean: 0,
                n_failures: 2,
                n_declined: 0,
                n_reproduced: 0,
                diff_sim: None,
                tools_not_run: BTreeMap::new(),
            },
        };
        let read = |server: &mut McpServer, uri: &str| {
            server
                .handle(&req(42, "resources/read", json!({ "uri": uri })))
                .unwrap()
        };
        let ordinary_run_id = &report.failures[1].run_id;
        let ordinary_uri = format!("anvil://artifact/{ordinary_run_id}/sv");
        let before = read(&mut server, &ordinary_uri);
        assert_eq!(before["error"]["code"], INVALID_PARAMS);

        let serialized = server.publish_hunt_report(&cfg, &report).unwrap();
        let published: Value = serde_json::from_str(&serialized).unwrap();
        assert_eq!(published["failures"][0]["first_error"], "invalid circuit");
        assert_eq!(published["failures"][1]["detection"], "reject");
        let invalid = read(
            &mut server,
            &format!("anvil://artifact/{}/sv", report.failures[0].run_id),
        );
        assert_eq!(invalid["error"]["code"], INVALID_PARAMS);
        let ordinary = read(&mut server, &ordinary_uri);
        let sv = ordinary["result"]["contents"][0]["text"].as_str().unwrap();
        assert!(sv.contains("module "));
        let introspection = read(
            &mut server,
            &format!("anvil://artifact/{ordinary_run_id}/introspection"),
        );
        let doc: Value = serde_json::from_str(
            introspection["result"]["contents"][0]["text"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(doc["request"]["run_id"], ordinary_run_id.as_str());

        let audit = read(&mut server, "anvil://audit/log");
        let entries: Value =
            serde_json::from_str(audit["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(entries[0]["failures"].as_array().unwrap().len(), 2);
        assert_eq!(
            entries[0]["failures"][0]["detection"],
            "generator_invalid_artifact"
        );
    }

    // ===============================================================
    // ACCEPTANCE-DIVERGENCE-HUNTING.2d — the MCP `divergence` controlled
    // tool + the `hunt` divergence axis. `tools: []` exercises the
    // generate+sandbox path with no external tool present (portable); the
    // real-tool e2e gate is `.2f`.
    // ===============================================================

    /// `tools: []` runs the generate+sandbox path with no tool spawned, so the
    /// `divergence` tool round-trips a `DivergenceReport` with no verdicts and
    /// `diverged=false` (the all-agree steady state), recorded as one top-level
    /// `divergence` audit entry — no external tool needed (portable).
    #[test]
    fn divergence_tool_no_tools_round_trips_and_audits() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 60, "divergence", json!({ "seed": 7, "tools": [] }));
        assert_eq!(resp["result"]["isError"], false);
        let report: Value = serde_json::from_str(&tool_text_of(&resp)).unwrap();
        assert_eq!(report["lane"], "dut");
        assert_eq!(report["kind"], "module");
        assert_eq!(report["diverged"], false);
        assert_eq!(report["verdicts"].as_array().unwrap().len(), 0);
        assert!(report["divergences"].as_array().unwrap().is_empty());

        // The call is recorded as one top-level `divergence` audit entry with the
        // reproducible run_id.
        let log = s
            .handle(&req(
                61,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        let entries = entries.as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["tool"], "divergence");
        assert_eq!(entries[0]["run_id"], report["run_id"]);
        assert_eq!(entries[0]["seed"], 7);
        assert_eq!(entries[0]["diverged"], false);
    }

    /// The `divergence` tool inherits the fixed tool allow-list: an unknown tool
    /// name is a clean tool error and is not audit-logged (it never ran).
    #[test]
    fn divergence_tool_rejects_unknown_tool_name() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 62, "divergence", json!({ "tools": ["bash"] }));
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown tool"));
        let log = s
            .handle(&req(
                63,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert!(entries.as_array().unwrap().is_empty());
    }

    /// `divergence` is exposed in `tools/list` with the documented input schema
    /// (the decision-`0017` API-completeness gate: the action is MCP-invocable).
    #[test]
    fn divergence_tool_is_listed_with_its_schema() {
        let mut s = McpServer::new();
        let resp = s.handle(&req(64, "tools/list", json!({}))).unwrap();
        let tool = resp["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == "divergence")
            .expect("divergence tool listed");
        let props = &tool["inputSchema"]["properties"];
        assert!(props.get("seed").is_some());
        assert!(props.get("tools").is_some());
        assert!(props.get("yosys_mode").is_some());
    }

    /// The `hunt` tool accepts the new `divergence` axis arg (a bool); a
    /// non-boolean value is rejected cleanly (the `diff_sim` precedent).
    #[test]
    fn hunt_tool_accepts_divergence_axis_flag() {
        let mut s = McpServer::new();
        let ok = call(
            &mut s,
            65,
            "hunt",
            json!({ "seed": 7, "seeds": 1, "tools": [], "divergence": true }),
        );
        assert_eq!(ok["result"]["isError"], false);
        let bad = call(
            &mut s,
            66,
            "hunt",
            json!({ "tools": [], "divergence": "yes" }),
        );
        assert_eq!(bad["result"]["isError"], true);
        assert!(tool_text_of(&bad).contains("divergence"));
    }

    /// The `hunt` tool inherits the fixed tool allow-list: an unknown tool name
    /// is a clean tool error and is not audit-logged (it never ran).
    #[test]
    fn hunt_tool_rejects_unknown_tool_name() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 42, "hunt", json!({ "tools": ["bash"] }));
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("unknown tool"));
        let log = s
            .handle(&req(
                43,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert!(entries.as_array().unwrap().is_empty());
    }

    /// `seeds: 0` is rejected (the sweep must fuzz at least one seed).
    #[test]
    fn hunt_tool_rejects_zero_seeds() {
        let mut s = McpServer::new();
        let resp = call(&mut s, 44, "hunt", json!({ "seeds": 0, "tools": [] }));
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("seeds"));
    }

    #[test]
    fn hunt_seed_limit_matches_the_tool_schema() {
        assert_eq!(parse_hunt_seeds(&json!({})), Ok(DEFAULT_HUNT_SEEDS));
        assert_eq!(
            parse_hunt_seeds(&json!({ "seeds": 256 })),
            Ok(MAX_HUNT_SEEDS)
        );
        let mut server = McpServer::new();
        let reply = call(&mut server, 1, "hunt", json!({ "seeds": 257, "tools": [] }));
        assert_eq!(reply["result"]["isError"], true);
        assert_eq!(tool_text_of(&reply), "`seeds` must be <= 256");
        let catalog = server.tools_list();
        let hunt = catalog["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "hunt")
            .unwrap();
        let seeds = &hunt["inputSchema"]["properties"]["seeds"];
        assert_eq!(seeds["maximum"], MAX_HUNT_SEEDS);
        assert_eq!(seeds["default"], DEFAULT_HUNT_SEEDS);
        assert!(server.shared.audit.lock().unwrap().is_empty());
    }

    #[test]
    fn hunt_tool_rejects_non_boolean_flags() {
        let mut s = McpServer::new();
        let resp = call(
            &mut s,
            45,
            "hunt",
            json!({ "tools": [], "diff_sim": "yes" }),
        );
        assert_eq!(resp["result"]["isError"], true);
        assert!(tool_text_of(&resp).contains("diff_sim"));
    }

    // --- Agent-workflow prompts (`AGENT-INTROSPECTION-MCP.6`) ----------------

    fn prompt_get(server: &mut McpServer, id: i64, name: &str, args: Value) -> Value {
        server
            .handle(&req(
                id,
                "prompts/get",
                json!({ "name": name, "arguments": args }),
            ))
            .unwrap()
    }

    fn prompt_text(resp: &Value) -> String {
        resp["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn initialize_advertises_prompts_capability() {
        let mut s = McpServer::new();
        let resp = s.handle(&req(0, "initialize", json!({}))).unwrap();
        assert!(resp["result"]["capabilities"]["prompts"].is_object());
    }

    #[test]
    fn prompts_list_lists_the_five_workflows() {
        let mut s = McpServer::new();
        let resp = s.handle(&req(1, "prompts/list", json!({}))).unwrap();
        let prompts = resp["result"]["prompts"].as_array().unwrap();
        let names: Vec<&str> = prompts
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            vec![
                "find_downstream_bug",
                "close_coverage_gap",
                "minimize_reproducer",
                "triage_tool_failures",
                "explain_artifact",
            ]
        );
        // Each declares a description and an arguments list.
        for p in prompts {
            assert!(p["description"].as_str().unwrap().len() > 10);
            assert!(p["arguments"].is_array());
        }
    }

    #[test]
    fn prompts_get_renders_each_workflow_tool_chain() {
        let mut s = McpServer::new();

        // find_downstream_bug names generate -> validate -> minimize.
        let text = prompt_text(&prompt_get(
            &mut s,
            2,
            "find_downstream_bug",
            json!({ "seed": "42" }),
        ));
        assert!(text.contains("`generate`"));
        assert!(text.contains("`validate`"));
        assert!(text.contains("`minimize`"));
        assert!(text.contains("\"seed\": 42"));

        // explain_artifact names generate -> introspect -> the sv resource.
        let text = prompt_text(&prompt_get(
            &mut s,
            3,
            "explain_artifact",
            json!({ "seed": "7" }),
        ));
        assert!(text.contains("`generate`"));
        assert!(text.contains("`introspect`"));
        assert!(text.contains("anvil://artifact/<run_id>/sv"));
        assert!(text.contains("\"seed\": 7"));

        // triage_tool_failures names validate + the audit log.
        let text = prompt_text(&prompt_get(&mut s, 4, "triage_tool_failures", json!({})));
        assert!(text.contains("`validate`"));
        assert!(text.contains("anvil://audit/log"));

        // minimize_reproducer (seed required) names minimize + audit log.
        let text = prompt_text(&prompt_get(
            &mut s,
            5,
            "minimize_reproducer",
            json!({ "seed": "9" }),
        ));
        assert!(text.contains("`minimize`"));
        assert!(text.contains("\"seed\": 9"));
        assert!(text.contains("anvil://audit/log"));

        // close_coverage_gap (target required) names the knobs catalog + introspect.
        let text = prompt_text(&prompt_get(
            &mut s,
            6,
            "close_coverage_gap",
            json!({ "target": "saw_fsm_design" }),
        ));
        assert!(text.contains("anvil://catalog/knobs"));
        assert!(text.contains("`introspect`"));
        assert!(text.contains("saw_fsm_design"));
    }

    #[test]
    fn prompts_get_substitutes_the_tools_array() {
        let mut s = McpServer::new();
        let text = prompt_text(&prompt_get(
            &mut s,
            2,
            "find_downstream_bug",
            json!({ "tools": "verilator, iverilog" }),
        ));
        assert!(text.contains("[\"verilator\", \"iverilog\"]"));
    }

    #[test]
    fn prompts_get_enforces_required_args_and_unknown_name() {
        let mut s = McpServer::new();
        // close_coverage_gap requires `target`.
        let r = prompt_get(&mut s, 2, "close_coverage_gap", json!({ "seed": "1" }));
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        // minimize_reproducer requires `seed`.
        let r = prompt_get(&mut s, 3, "minimize_reproducer", json!({}));
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        // Unknown prompt name.
        let r = prompt_get(&mut s, 4, "no_such_prompt", json!({}));
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        // Non-string argument value is rejected (MCP prompt args are strings).
        let r = s
            .handle(&req(
                5,
                "prompts/get",
                json!({ "name": "explain_artifact", "arguments": { "seed": 42 } }),
            ))
            .unwrap();
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn each_workflow_tool_chain_runs_end_to_end_on_a_sample() {
        // The external-tool legs are exercised with `tools: []` so every chain
        // runs portably (no verilator/yosys needed); the validate/minimize
        // sandbox + oracle path still executes. This proves each prompt's named
        // chain is a real, runnable sequence against this very server.
        let mut s = McpServer::new();

        // explain_artifact: generate -> introspect -> resources/read sv.
        let gen = call(&mut s, 1, "generate", json!({ "seed": 42 }));
        let summary: Value = serde_json::from_str(&tool_text_of(&gen)).unwrap();
        let run_id = summary["run_id"].as_str().unwrap().to_string();
        let intro = call(&mut s, 2, "introspect", json!({ "seed": 42 }));
        assert_eq!(intro["result"]["isError"], false);
        let sv = s
            .handle(&req(
                3,
                "resources/read",
                json!({ "uri": format!("anvil://artifact/{run_id}/sv") }),
            ))
            .unwrap();
        assert!(sv["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("module "));

        // find_downstream_bug / triage_tool_failures: generate -> validate (ok).
        let val = call(&mut s, 4, "validate", json!({ "seed": 42, "tools": [] }));
        let report: Value = serde_json::from_str(&tool_text_of(&val)).unwrap();
        assert_eq!(report["ok"], true);

        // minimize_reproducer: minimize (no repro on downstream-clean output).
        let min = call(&mut s, 5, "minimize", json!({ "seed": 42, "tools": [] }));
        let mreport: Value = serde_json::from_str(&tool_text_of(&min)).unwrap();
        assert_eq!(mreport["reproduced_initial"], false);

        // close_coverage_gap: dump_config -> introspect surfaces the metrics block.
        let cfg = call(&mut s, 6, "dump_config", json!({ "seed": 42 }));
        assert_eq!(cfg["result"]["isError"], false);
        let doc: Value = serde_json::from_str(&tool_text_of(&intro)).unwrap();
        assert!(doc["introspection"]["module_metrics"].is_object());

        // The validate + minimize legs were audit-logged (chain observability).
        let log = s
            .handle(&req(
                7,
                "resources/read",
                json!({ "uri": "anvil://audit/log" }),
            ))
            .unwrap();
        let entries: Value =
            serde_json::from_str(log["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(entries.as_array().unwrap().len(), 2);
    }
}
