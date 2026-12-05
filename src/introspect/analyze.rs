//! Derived-relation analysis surface (`SEMANTIC-INTROSPECTION-EXPANSION.2b.1`).
//!
//! The first *behavioral-adjacent* introspection query: the transitive
//! **combinational** fan-in **support cone** of a target. It answers
//! *"what does this output structurally depend on?"* — a relation derived by
//! pure post-hoc traversal of the already-emitted IR, never a behavioral
//! oracle and never a shadow simulator (the permanent ceiling fixed by
//! decision `0004` and restated in decision `0011`).
//!
//! # Invariant SCHEMA-DERIVED (inherited from `0004`/`0011`)
//!
//! This module computes **zero new generator truth**. A [`SupportCone`] is a
//! pure function of the `Module`/`Design` the generator already produced —
//! the same graph `metrics::compute` already walks. There is **no IR field
//! and no generator change**: the analysis is the `coverage_gaps`
//! project-don't-recompute precedent applied to dependency relations.
//!
//! # What the cone is (and where it stops)
//!
//! Starting from the node that drives a target, the analysis walks the fan-in
//! and classifies every reachable leaf:
//!
//! * [`Node::Gate`] — an internal node; its operands are recursed into. Counts
//!   toward `cone_nodes` and combinational `cone_depth`.
//! * [`Node::PrimaryInput`] — a leaf; the input **port name** is recorded in
//!   `support_inputs`.
//! * [`Node::FlopQ`] — a **register-boundary** leaf: the flop id is recorded in
//!   `support_flops` and the walk *stops* (a clock edge breaks the
//!   combinational path). The combinational cone feeding that flop's `D` is a
//!   separate, addressable target (`"flop:<id>"`).
//! * [`Node::InstanceOutput`] — a leaf: the cone **stops at the instance
//!   boundary** (decision `0011` Q3). The child output is recorded in
//!   `support_instance_outputs` as `"<instance>.<port>"`; recursing through the
//!   child is a future query kind.
//! * [`Node::Constant`] — a leaf that is *not* a support source (a constant
//!   depends on nothing); it still counts toward `cone_nodes`.
//! * [`Node::MemRead`] / [`Node::FsmOut`] — **opaque registered leaves**
//!   (default-off `memory_prob`/`fsm_prob`, so absent from the default DUT).
//!   Like `FlopQ` they break the combinational path, but the `.2a` cone shape
//!   has no memory/FSM support list, so they **terminate** the cone (counted in
//!   `cone_nodes`, recorded in no list). The memory side of that boundary is now
//!   surfaced by a *separate* query, [`QUERY_MEMORY_PROVENANCE`]
//!   (`SEMANTIC-INTROSPECTION-EXPANSION.7`): it does not recurse *through* a
//!   `MemRead` (the stored contents stay a register boundary) but reports the
//!   support cones of the memory's *input* ports. The FSM side of that boundary
//!   is likewise surfaced by [`QUERY_FSM_PROVENANCE`]
//!   (`SEMANTIC-INTROSPECTION-EXPANSION.8`): it does not recurse *through* an
//!   `FsmOut` (the registered state stays a register boundary) but reports the
//!   support cone of the FSM's one generated input, its transition-select cone
//!   `sel` (the transition/output table *values* stay out of scope — that is
//!   state-machine behaviour, not a relation).
//!
//! # Targets and addressing (decision `0011` Q1)
//!
//! * `target = None` ⇒ one cone per **output port**, in declaration order.
//! * `target = Some("<output port name>")` ⇒ that output's cone.
//! * `target = Some("flop:<id>")` ⇒ the combinational cone feeding that flop's
//!   `D` input.
//! * An unresolvable target ⇒ **no cone** (an empty `results` vec). The MCP
//!   `analyze` tool (`.2b.2`) maps that to JSON-RPC `-32602`; a *resolvable*
//!   target always yields exactly one cone, even when its support sets are
//!   empty (e.g. an undriven output or a `d = None` flop), so empty-`results`
//!   means "unknown target", never "known but empty".
//!
//! # Determinism
//!
//! Every support list is collected in a `BTreeSet` and emitted as a sorted
//! `Vec`, and outputs are visited in declaration order, so a
//! [`DerivedAnalysis`] is a byte-stable function of its inputs — the same
//! determinism contract the rest of the introspection surface holds.

use crate::ir::{
    Design, Flop, FlopKind, FlopMux, Fsm, FsmEncoding, GateOp, Instance, InstanceId, InstanceRole,
    MemKind, Memory, Module, Node, NodeId, PortId, ResetKind,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// The query-kind string for the first derived query: the transitive
/// combinational fan-in support cone of a target.
pub const QUERY_OUTPUT_SUPPORT: &str = "output_support";

/// The query-kind string for the second derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.3`): the transitive combinational
/// fan-**out** reach of a source — the exact dual of [`QUERY_OUTPUT_SUPPORT`].
/// Served by [`module_input_reach`] / [`design_input_reach`] and dispatched by
/// the MCP `analyze` tool (`.3b.2`); listed in [`supported_query_kinds`].
pub const QUERY_INPUT_REACH: &str = "input_reach";

/// The query-kind string for the third derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.4`): per-flop **reset/data provenance** —
/// is each flop reset-defined vs data-driven, and how is its next state built?
/// A direct projection of [`Module::flops`](Module) (no graph walk). Served by
/// [`module_flop_provenance`] / [`design_flop_provenance`], dispatched by the MCP
/// `analyze` tool (`.4b.2`); listed in [`supported_query_kinds`].
pub const QUERY_FLOP_RESET_PROVENANCE: &str = "flop_reset_provenance";

/// The query-kind string for the fourth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.5`): per-module **reachability** from the
/// design top — which modules in a [`Design`] are reachable from `design.top`
/// over the `Module.instances[].module` instance-graph edges, each module's
/// minimum depth from the top, the distinct child module names it directly
/// instantiates, and its direct instance count. A pure projection of
/// [`Design::modules`](Design) + the instance edges (no gate-graph walk — the
/// only query whose home is the whole design rather than one module's node
/// graph). Served by [`design_module_reachability`] / [`module_module_reachability`],
/// dispatched by the MCP `analyze` tool (`.5b.2`); listed in
/// [`supported_query_kinds`].
pub const QUERY_MODULE_REACHABILITY: &str = "module_reachability";

/// The query-kind string for the fifth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.6`): the per-module **register-to-register
/// dependency graph** — for each flop, which flops' `Q` feed its `D` cone (its
/// direct register **predecessors**), which flops' `D` cones its own `Q` feeds (its
/// direct register **successors**), and whether it feeds itself (a self-feedback
/// register — a counter/accumulator). The register-level analog of
/// [`QUERY_MODULE_REACHABILITY`] (a graph over a node class), but reusing the
/// existing gate-graph support/reach machinery rather than the module table: a
/// direct register-graph edge `A → B` (`B ∈ depends_on_flops(A)`) means `B`'s `Q`
/// feeds `A`'s `D` through pure combinational logic (one register-stage hop). The
/// first query beyond decision `0011`'s four named kinds (the lane's "open-ended
/// breadth" clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_flop_dependencies`] / [`design_flop_dependencies`], dispatched by the
/// MCP `analyze` tool (`.6b.2`); listed in [`supported_query_kinds`].
pub const QUERY_FLOP_DEPENDENCIES: &str = "flop_dependencies";

/// The query-kind string for the sixth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.7`): per-inferrable-memory **port
/// provenance** — for each [`Memory`] block, its structural shape (address/data
/// width, `kind`, single-port flag) plus the [`SupportCone`] of each of its four
/// driving ports: the read address (`raddr`), write address (`waddr`), write data
/// (`wdata`), and write enable (`we`). It is the query that **opens the documented
/// opaque-`MemRead`-leaf boundary**: the five prior queries terminate the
/// combinational cone at a [`Node::MemRead`] (recorded in no support list), while
/// `memory_provenance` reports what drives the memory's *input* ports — without
/// recursing *through* the memory's stored contents (still a register boundary,
/// like a flop `Q`). Each port cone is built by the **same** [`build_cone`]
/// machinery `output_support` uses (one walker — full-factorization). The second
/// query beyond decision `0011`'s four named kinds (the lane's "open-ended breadth"
/// clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_memory_provenance`] / [`design_memory_provenance`], dispatched by the
/// MCP `analyze` tool (`.7b.2`); listed in [`supported_query_kinds`].
pub const QUERY_MEMORY_PROVENANCE: &str = "memory_provenance";

/// The query-kind string for the seventh derived query: per-generated-encoding-FSM
/// **provenance**. For each [`Fsm`] block it reports the FSM's structural shape
/// (`num_states`, `encoding`, `state_width`, `sel_width`, `out_width`, `is_mealy`)
/// plus the support cone of its one generated input port — the transition-select
/// cone `sel`. It is the **direct sibling of [`QUERY_MEMORY_PROVENANCE`]**: the
/// query that **opens the documented opaque-`FsmOut`-leaf boundary**, exactly as
/// `memory_provenance` opened the `MemRead` boundary. The six prior queries
/// terminate the combinational cone at a [`Node::FsmOut`] (recorded in no support
/// list), while `fsm_provenance` reports what drives the FSM's `sel` input — without
/// recursing *through* the FSM's registered state (still a register boundary, like a
/// flop `Q`) and without surfacing the transition/output table *values* (that is the
/// construction-time-resolved state-machine behaviour, the `0004`/`0011`
/// no-behavioural-oracle non-goal). The `sel` cone is built by the **same**
/// [`build_cone`] machinery `output_support` uses (one walker — full-factorization).
/// The third query beyond decision `0011`'s four named kinds (the lane's "open-ended
/// breadth" clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_fsm_provenance`] / [`design_fsm_provenance`], dispatched by the MCP
/// `analyze` tool (`.8b.2`); listed in [`supported_query_kinds`].
pub const QUERY_FSM_PROVENANCE: &str = "fsm_provenance";

/// The query-kind string for the eighth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.9`): per-node **immediate (1-hop) driver
/// adjacency**. For each [`Node`] it reports the node's kind, bit width, gate `op`
/// (for a [`Node::Gate`]), and the list of its direct operand drivers (each a
/// [`NodeRef`] — operand id + kind + a resolved handle), in **operand order**. It is
/// the **atomic node-level primitive complementing the transitive
/// [`QUERY_OUTPUT_SUPPORT`] cone**: where a support cone collapses the whole fan-in to
/// its boundary leaves (primary inputs / flop `Q`s / instance outputs) and records
/// neither the interior [`Node::Gate`]s it passed through nor their ops,
/// `node_drivers` exposes the node-level fan-in graph **one hop at a time** and
/// surfaces each node's [`GateOp`] — genuinely new information no prior query carries.
/// An agent can re-issue it for each operand that is itself a `Gate`, walking the DAG
/// hop by hop and reconstructing any cone itself. The fourth query beyond decision
/// `0011`'s four named kinds (the lane's "open-ended breadth" clause), under the same
/// `0004`/`0011` SCHEMA-DERIVED ceiling. Served by [`module_node_drivers`] /
/// [`design_node_drivers`], dispatched by the MCP `analyze` tool (`.9b.2`); listed in
/// [`supported_query_kinds`]. Its dual `node_readers` (immediate fan-out) is a natural
/// future sibling.
pub const QUERY_NODE_DRIVERS: &str = "node_drivers";

/// The query-kind string for the ninth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.10`): per-node **immediate (1-hop) reader
/// adjacency** — the **exact transpose of [`QUERY_NODE_DRIVERS`]**. For each [`Node`]
/// it reports the node's kind, bit width, gate `op` (for a [`Node::Gate`]), and the
/// list of nodes that list it as a direct operand — its immediate **readers** — each a
/// [`NodeRef`], in ascending reader node-id order. Where `node_drivers` walks operand
/// edges **forward** (*"what drives this node?"*), `node_readers` inverts the same edge
/// set (*"which nodes read this node?"*), so the two satisfy the provable duality
/// `B ∈ node_drivers(A) ⇔ A ∈ node_readers(B)` (they cannot drift — the node-level
/// analog of [`QUERY_INPUT_REACH`] ↔ [`QUERY_OUTPUT_SUPPORT`], restricted to the
/// node-operand relation). With both queries an agent walks the construction DAG in
/// **either direction** one hop at a time. `node_readers` reports **only node-to-node
/// operand fan-out**: a node that drives a module output port or a flop `D` — but is no
/// gate's operand — has an empty `readers` (output-port / flop-`D` drives are not
/// operand edges), exactly symmetric with `node_drivers` reporting only operand fan-in.
/// The fifth query beyond decision `0011`'s four named kinds (the lane's "open-ended
/// breadth" clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_node_readers`] / [`design_node_readers`], dispatched by the MCP `analyze`
/// tool (`.10b.2`); listed in [`supported_query_kinds`].
pub const QUERY_NODE_READERS: &str = "node_readers";

/// The query-kind string for the tenth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.11`): per-child-instance **provenance**. For each
/// child instance in a design's top, it reports the instance's structural facts
/// (name / instantiated child module / [`InstanceRole`]) plus the [`SupportCone`] of each
/// of the child module's **output ports**, **built inside the child module's own node
/// graph**. It is the **third opaque-leaf boundary-opener**, completing the trilogy with
/// [`QUERY_MEMORY_PROVENANCE`] (opens [`Node::MemRead`]) and [`QUERY_FSM_PROVENANCE`] (opens
/// [`Node::FsmOut`]): the three opaque leaves the support walker ([`build_cone`]'s
/// [`visit`]) terminates a cone at are `MemRead`, `FsmOut`, and [`Node::InstanceOutput`].
/// `memory_provenance`/`fsm_provenance` opened the first two by reporting the *parent-side*
/// cones feeding the block's input ports; a child instance is a whole *sub-module*, so this
/// query opens the `InstanceOutput` boundary the matching way — by reporting **what drives
/// each child output inside the child** (its child input ports, its child flops, its
/// grand-child instance outputs). That makes it the **first and only derived query that
/// crosses the module boundary** (every prior query lives in one module's node graph), which
/// is exactly why it is **Design-only**: a bare [`Module`] carries the `InstanceOutput`
/// leaves but not the child module definitions needed to descend, so only a [`Design`]
/// (carrying `design.modules`) can answer it; [`module_instance_provenance`] is the
/// degenerate no-child-definitions case (instances with empty cones). Each child output cone
/// is built by the **same** [`build_cone`] machinery `output_support` uses — only the
/// [`Module`] it walks changes (the child, not the analyzed top) — full-factorization. The
/// sixth query beyond decision `0011`'s four named kinds (the lane's "open-ended breadth"
/// clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_instance_provenance`] / [`design_instance_provenance`], dispatched by the MCP
/// `analyze` tool (`.11b.2`); listed in [`supported_query_kinds`].
pub const QUERY_INSTANCE_PROVENANCE: &str = "instance_provenance";

/// The query-kind string for the eleventh derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.12`): per-child-instance **input bindings**. For each
/// child instance in a design's top, it reports the instance's structural facts (name /
/// instantiated child module / [`InstanceRole`]) plus, for each of the child's **input ports**,
/// the **parent node** ([`NodeRef`]) that drives it — read directly from the instance's
/// `inputs: Vec<(PortId, NodeId)>` binding table. It is the **parent-side dual of
/// [`QUERY_INSTANCE_PROVENANCE`]**: where `instance_provenance` *descends into the child* to
/// report the support cone of each child **output** (in the child's own terms), this query
/// *ascends to the parent* to report what drives each child **input** (in the parent's terms).
/// The two bracket the instance boundary on both sides — chaining `instance_input_bindings →
/// instance_provenance` traces a parent signal across the module boundary through a child output
/// and back, closing the loop the opaque [`Node::InstanceOutput`] leaf hides.
///
/// Unlike `instance_provenance` (Design-only, because the child output cone lives *inside* the
/// child), this query's value — the parent driver — lives in the **parent's** node graph, so the
/// single-module variant [`module_instance_input_bindings`] is **not** degenerate: it resolves
/// real bindings, and only the child input **port name** (which needs the child definition)
/// degrades to a `"port<id>"` fallback. The seventh query beyond decision `0011`'s four named
/// kinds (the lane's "open-ended breadth" clause), under the same `0004`/`0011` SCHEMA-DERIVED
/// ceiling. Served by [`module_instance_input_bindings`] / [`design_instance_input_bindings`],
/// dispatched by the MCP `analyze` tool (`.12b.2`); listed in [`supported_query_kinds`].
pub const QUERY_INSTANCE_INPUT_BINDINGS: &str = "instance_input_bindings";

/// The query-kind string for the twelfth derived query
/// (`SEMANTIC-INTROSPECTION-EXPANSION.13`): one representative **longest combinational
/// fan-in path** of a target. For an output port (or a flop `D` cone addressed
/// `"flop:<id>"`, the **same target namespace as [`QUERY_OUTPUT_SUPPORT`]**), it reports the
/// ordered chain of interior [`Node::Gate`] nodes — each with its [`GateOp`] — from the
/// target's driver down to a boundary leaf, the chain that **realizes the
/// [`SupportCone::cone_depth`] `output_support` already reports as a scalar**. It is the
/// **witness for that scalar depth** and the **transitive complement to
/// [`QUERY_NODE_DRIVERS`]**: where `output_support` collapses the whole fan-in to its
/// boundary leaves (recording neither the interior gates it passed through nor their ops)
/// and `node_drivers` exposes only a single node's *immediate (1-hop)* operands,
/// `longest_path` returns the full ordered chain of interior gates realizing the deepest
/// path — genuinely new information no prior query carries (an ordered transitive path, not
/// a set or a 1-hop view).
///
/// It is **structural gate-depth, NOT a timing critical path**: ANVIL has no delay model, so
/// the "longest" path is the maximum count of `Gate` nodes on any fan-in chain (the exact
/// quantity `cone_depth` reports), with no per-gate delay / wire-load / technology-mapping
/// notion. It is named `longest_path` (not `critical_path`) to keep that honest — the
/// `0004`/`0011` structure-first ceiling forbids a behavioural/timing oracle. By construction
/// `longest_path(t).depth == output_support(t).cone_depth` for the same target (the path
/// length **is** the cone depth — the two cannot drift). The path terminates at exactly the
/// boundary leaves [`build_cone`]'s [`visit`] stops at (primary input / flop `Q` / instance
/// output / `MemRead` / `FsmOut` / constant), resolved through the **same** [`node_ref_of`]
/// helper. The eighth query beyond decision `0011`'s four named kinds (the lane's "open-ended
/// breadth" clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_longest_path`] / [`design_longest_path`], dispatched by the MCP `analyze` tool
/// (`.13b.2`); listed in [`supported_query_kinds`].
pub const QUERY_LONGEST_PATH: &str = "longest_path";

/// The `node_reach` derived-query kind: for a node addressed `"node:<id>"`, the
/// **transitive combinational fan-out** of that node — the boundary sinks it
/// reaches (`reaches_outputs` output ports + `reaches_flops` flop `D` cones).
/// The **forward-transitive corner** completing the node-addressed driver/reader
/// × 1-hop/transitive matrix ([`QUERY_NODE_DRIVERS`] = backward 1-hop,
/// [`QUERY_NODE_READERS`] = forward 1-hop, [`QUERY_LONGEST_PATH`] = backward
/// transitive): the **transitive complement to `node_readers`**, mirroring how
/// `longest_path` is the transitive complement to `node_drivers`. The
/// node-addressed generalization of [`QUERY_INPUT_REACH`] (which is seeded only
/// at cone-leaf sources), with the provable consistency
/// `node_reach("node:<PrimaryInput-of-i>") == input_reach(i)`. The ninth query
/// beyond decision `0011`'s four named kinds (the lane's "open-ended breadth"
/// clause), under the same `0004`/`0011` SCHEMA-DERIVED ceiling. Served by
/// [`module_node_reach`] / [`design_node_reach`], dispatched by the MCP `analyze`
/// tool (`.14b.2`); listed in [`supported_query_kinds`].
pub const QUERY_NODE_REACH: &str = "node_reach";

/// The `reach_path` derived-query kind: for a start node addressed `"node:<id>"`,
/// one representative **longest combinational fan-out path** — the ordered chain
/// of interior [`Node::Gate`] nodes from the node *forward* to a boundary **sink**
/// (an output port, or a flop `D` addressed `"flop:<id>"`). The
/// **forward-transitive witness**: the forward complement to [`QUERY_LONGEST_PATH`]
/// (the backward fan-in witness) and the **path-witness for [`QUERY_NODE_REACH`]**
/// (the forward fan-out *set*) — `node_reach` reports *which* sinks a node reaches,
/// `reach_path` reports the longest gate-chain *to* one of them, exactly as
/// `longest_path` is the chain realizing `output_support`'s scalar `cone_depth`.
/// Single-endpoint `"node:<id>"` (the `node_reach` namespace ⇒ no MCP signature
/// change); the `sink` is in the `output_support`/`longest_path` target namespace,
/// so `reach_path(n).sink` chains straight into a follow-up `longest_path` /
/// `output_support`. Structural gate-depth, **not** timing (the `longest_path`
/// honesty boundary). The tenth query beyond decision `0011`'s four named kinds
/// (the lane's "open-ended breadth" clause), under the same `0004`/`0011`
/// SCHEMA-DERIVED ceiling. Served by [`module_reach_path`] / [`design_reach_path`],
/// dispatched by the MCP `analyze` tool (`.15b.2`); listed in
/// [`supported_query_kinds`].
pub const QUERY_REACH_PATH: &str = "reach_path";

/// Every derived-query kind the MCP `analyze` tool answers today. The tool
/// rejects any `query` not in this set with `-32602`. A kind appears here
/// **only once its `run_analyze` dispatch is wired**, so the registry and the
/// dispatch never disagree. All four named kinds from decision `0011` are now
/// delivered; further kinds slot in the same way without changing the document
/// shape.
pub fn supported_query_kinds() -> &'static [&'static str] {
    &[
        QUERY_OUTPUT_SUPPORT,
        QUERY_INPUT_REACH,
        QUERY_FLOP_RESET_PROVENANCE,
        QUERY_MODULE_REACHABILITY,
        QUERY_FLOP_DEPENDENCIES,
        QUERY_MEMORY_PROVENANCE,
        QUERY_FSM_PROVENANCE,
        QUERY_NODE_DRIVERS,
        QUERY_NODE_READERS,
        QUERY_INSTANCE_PROVENANCE,
        QUERY_INSTANCE_INPUT_BINDINGS,
        QUERY_LONGEST_PATH,
        QUERY_NODE_REACH,
        QUERY_REACH_PATH,
    ]
}

/// The result of one derived-relation query over an artifact: a list of
/// per-target [`SupportCone`]s. A pure post-hoc projection of the emitted IR
/// (invariant SCHEMA-DERIVED) — no new computed truth.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedAnalysis {
    /// The query kind (e.g. [`QUERY_OUTPUT_SUPPORT`] or [`QUERY_INPUT_REACH`]).
    pub query: String,
    /// The [`QUERY_OUTPUT_SUPPORT`] payload: one [`SupportCone`] per resolved
    /// target. Empty iff an explicit `target` did not resolve (the MCP layer
    /// maps that to `-32602`), or iff this is an `input_reach` analysis.
    pub results: Vec<SupportCone>,
    /// The [`QUERY_INPUT_REACH`] payload: one [`ReachResult`] per resolved
    /// source. A **second parallel vec** rather than a tagged enum so the
    /// `output_support` document stays byte-identical — `skip_serializing_if`
    /// omits the key entirely on a support analysis (where it is always empty),
    /// so only an `input_reach` document carries it. Each query populates
    /// exactly one of `results` / `reach_results` / `flop_provenance`; the
    /// `query` field is the discriminator.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reach_results: Vec<ReachResult>,
    /// The [`QUERY_FLOP_RESET_PROVENANCE`] payload: one [`FlopProvenance`] per
    /// flop. A **third** parallel vec, same rationale as `reach_results`:
    /// `skip_serializing_if` keeps the `output_support` / `input_reach`
    /// documents byte-identical (the key is omitted unless this is a
    /// `flop_reset_provenance` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flop_provenance: Vec<FlopProvenance>,
    /// The [`QUERY_MODULE_REACHABILITY`] payload: one [`ModuleReachability`] per
    /// module in the design. A **fourth** parallel vec, same rationale as
    /// `reach_results` / `flop_provenance`: `skip_serializing_if` keeps the
    /// `output_support` / `input_reach` / `flop_reset_provenance` documents
    /// byte-identical (the key is omitted unless this is a `module_reachability`
    /// analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub module_reachability: Vec<ModuleReachability>,
    /// The [`QUERY_FLOP_DEPENDENCIES`] payload: one [`FlopDependencies`] per flop.
    /// A **fifth** parallel vec, same rationale as `reach_results` /
    /// `flop_provenance` / `module_reachability`: `skip_serializing_if` keeps the
    /// four prior query documents byte-identical (the key is omitted unless this is
    /// a `flop_dependencies` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flop_dependencies: Vec<FlopDependencies>,
    /// The [`QUERY_MEMORY_PROVENANCE`] payload: one [`MemoryProvenance`] per
    /// inferrable memory block. A **sixth** parallel vec, same rationale as the
    /// prior four: `skip_serializing_if` keeps the five prior query documents
    /// byte-identical (the key is omitted unless this is a `memory_provenance`
    /// analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub memory_provenance: Vec<MemoryProvenance>,
    /// The [`QUERY_FSM_PROVENANCE`] payload: one [`FsmProvenance`] per
    /// generated-encoding FSM block. A **seventh** parallel vec, same rationale as
    /// the prior five: `skip_serializing_if` keeps the six prior query documents
    /// byte-identical (the key is omitted unless this is a `fsm_provenance`
    /// analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fsm_provenance: Vec<FsmProvenance>,
    /// The [`QUERY_NODE_DRIVERS`] payload: one [`NodeDrivers`] per IR node. An
    /// **eighth** parallel vec, same rationale as the prior six: `skip_serializing_if`
    /// keeps the seven prior query documents byte-identical (the key is omitted unless
    /// this is a `node_drivers` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub node_drivers: Vec<NodeDrivers>,
    /// The [`QUERY_NODE_READERS`] payload: one [`NodeReaders`] per IR node — the exact
    /// transpose of `node_drivers`. A **ninth** parallel vec, same rationale as the
    /// prior seven: `skip_serializing_if` keeps the eight prior query documents
    /// byte-identical (the key is omitted unless this is a `node_readers` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub node_readers: Vec<NodeReaders>,
    /// The [`QUERY_INSTANCE_PROVENANCE`] payload: one [`InstanceProvenance`] per child
    /// instance in the design's top. A **tenth** parallel vec, same rationale as the prior
    /// eight (`reach_results` … `node_readers`): `skip_serializing_if` keeps the nine prior
    /// query documents byte-identical (the key is omitted unless this is an
    /// `instance_provenance` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instance_provenance: Vec<InstanceProvenance>,
    /// The [`QUERY_INSTANCE_INPUT_BINDINGS`] payload: one [`InstanceInputBindings`] per child
    /// instance in the design's top. An **eleventh** parallel vec, same rationale as the prior
    /// nine (`reach_results` … `instance_provenance`): `skip_serializing_if` keeps the ten prior
    /// query documents byte-identical (the key is omitted unless this is an
    /// `instance_input_bindings` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instance_input_bindings: Vec<InstanceInputBindings>,
    /// The [`QUERY_LONGEST_PATH`] payload: one [`LongestPath`] per resolved target. A
    /// **twelfth** parallel vec, same rationale as the prior ten (`reach_results` …
    /// `instance_input_bindings`): `skip_serializing_if` keeps the eleven prior query
    /// documents byte-identical (the key is omitted unless this is a `longest_path`
    /// analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub longest_path: Vec<LongestPath>,
    /// The [`QUERY_NODE_REACH`] payload: one [`NodeReach`] per IR node — the transitive
    /// combinational fan-out (the boundary sinks each node reaches). A **thirteenth** parallel
    /// vec, same rationale as the prior eleven (`reach_results` … `longest_path`):
    /// `skip_serializing_if` keeps the twelve prior query documents byte-identical (the key is
    /// omitted unless this is a `node_reach` analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub node_reach: Vec<NodeReach>,
    /// The [`QUERY_REACH_PATH`] payload: one [`ReachPath`] per resolved start node — the
    /// **forward-transitive witness** (one representative longest combinational fan-out gate-chain
    /// from the node to a boundary sink). A **fourteenth** parallel vec, same rationale as the
    /// prior twelve (`reach_results` … `node_reach`): `skip_serializing_if` keeps the thirteen
    /// prior query documents byte-identical (the key is omitted unless this is a `reach_path`
    /// analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reach_path: Vec<ReachPath>,
}

/// The transitive **combinational** fan-in support of one target (an output
/// port, or a flop `D` addressed as `"flop:<id>"`). See the module docs for
/// the exact leaf classification and stopping rules.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportCone {
    /// The resolved target this cone is for: an output **port name**, or
    /// `"flop:<id>"` for a flop `D` cone.
    pub target: String,
    /// Primary-input **port names** the target combinationally depends on
    /// (sorted, deduplicated).
    pub support_inputs: Vec<String>,
    /// Flop ids whose `Q` the target combinationally depends on (sorted). The
    /// cone stops at each — the cone feeding the flop is `target = "flop:<id>"`.
    pub support_flops: Vec<u32>,
    /// Child-instance outputs the target depends on, as `"<instance>.<port>"`
    /// (sorted). The cone stops at the instance boundary.
    pub support_instance_outputs: Vec<String>,
    /// Number of distinct IR nodes in the transitive fan-in (root + internal
    /// gates + reached leaves).
    pub cone_nodes: usize,
    /// Maximum number of combinational steps from the driver to a leaf.
    /// `0` when the driver is a leaf or the target is undriven.
    pub cone_depth: usize,
}

/// The transitive combinational fan-**out** of one source — the dual of a
/// [`SupportCone`]. It answers *"what does this source structurally reach?"*:
/// the outputs whose support cone contains the source, and the flops whose `D`
/// cone contains it. Computed by **inverting** the support relation
/// ([`module_input_reach`]), so by construction a source `X` reaches a target
/// `T` iff `T`'s [`SupportCone`] lists `X` — the two queries cannot drift.
///
/// The `target` field is the reach **source** this result is about (an input
/// port name, a flop `Q` addressed `"flop:<id>"`, or a child-instance output
/// `"<instance>.<port>"`). It is named `target` for document-shape uniformity
/// with [`SupportCone`] — every derived-query result shares one "the entity
/// this result is about" key; the `query` kind sets its direction.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachResult {
    /// The reach **source** this result is about: an input port name, a flop
    /// `Q` (`"flop:<id>"`), or a child-instance output (`"<instance>.<port>"`).
    pub target: String,
    /// Output **port names** the source combinationally reaches (sorted,
    /// deduplicated) — i.e. the outputs whose support cone contains the source.
    pub reaches_outputs: Vec<String>,
    /// Flop ids whose data or enable cone the source reaches (sorted).
    pub reaches_flops: Vec<u32>,
    /// Total fan-out target count: `reaches_outputs.len() + reaches_flops.len()`.
    pub fanout_targets: usize,
}

/// The reset/data **provenance** of one flop — a direct projection of the
/// `Flop` the generator already built ([`module_flop_provenance`]). It answers
/// *is this register reset-defined or data-driven, and how is its next state
/// constructed?* The enum-valued fields are mapped to stable strings so the
/// wire shape survives an internal enum gaining variants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlopProvenance {
    /// The flop id (addressed `"flop:<id>"`).
    pub flop: u32,
    /// Register width in bits.
    pub width: u32,
    /// Whether the flop has a reset (`reset_kind != none`).
    pub has_reset: bool,
    /// `"none"` | `"sync"` | `"async"` (from `Flop::reset_kind`).
    pub reset_kind: String,
    /// The reset value as a **decimal string** (from `Flop::reset_val`, a
    /// `u128`). A string, not a number, so 128-bit values round-trip exactly
    /// across any JSON consumer. Only meaningful when `has_reset`.
    pub reset_value: String,
    /// What `D` becomes when no mux select is asserted: `"zero"`
    /// (`FlopKind::ZeroDefault`) | `"hold"` (`FlopKind::QFeedback`).
    pub default_behavior: String,
    /// The D-mux structure: `"none"` (direct cone) | `"one_hot"` | `"encoded"`
    /// (from `Flop::mux`).
    pub mux_kind: String,
    /// Number of mux arms: `0` for `none`, the arm count for `one_hot`, the
    /// data-slot count for `encoded`.
    pub mux_arms: usize,
    /// Whether the flop has a `D` cone (`Flop::d.is_some()`); a dead/undriven
    /// flop has none.
    pub has_d: bool,
    /// The one-bit condition for capturing D, when the flop has an enable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_node: Option<NodeId>,
}

/// Where one module sits in a design's instance graph — the
/// [`QUERY_MODULE_REACHABILITY`] payload. A pure projection of
/// [`Design::modules`](Design) + the `Module.instances[].module` edges: whether
/// the module is reachable from `design.top`, its minimum instance-graph distance
/// from the top, the distinct child module names it directly instantiates (its
/// local out-edges), and its total direct instance count.
///
/// Both [`InstanceRole`](crate::ir::InstanceRole) kinds (`PlannedChild` and
/// `ParentCone` helper instances) are genuine instance edges, so both are
/// traversed for reachability and both contribute to `instantiates` /
/// `instance_count`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleReachability {
    /// The module name (the entity this entry is about).
    pub module: String,
    /// Whether the module is reachable from `design.top` via the instance graph.
    pub reachable: bool,
    /// The minimum instance-graph distance from `design.top` (`0` for the top
    /// itself). Present iff `reachable`; omitted for an unreachable module, for
    /// which a distance is undefined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<usize>,
    /// The distinct child **module names** this module directly instantiates
    /// (sorted, deduplicated) — its local out-edges in the instance graph.
    /// Present for every module, reachable or not (a local structural fact).
    pub instantiates: Vec<String>,
    /// The total number of direct child instances (`Module::instances` length);
    /// `>= instantiates.len()` when a child module is instantiated more than once.
    pub instance_count: usize,
}

/// One flop's place in a module's **register-to-register dependency graph** — the
/// [`QUERY_FLOP_DEPENDENCIES`] payload. A pure projection of the existing
/// support/reach machinery: the cone feeding this flop's `D` (its `support_flops`
/// are the predecessors) and the transpose (the flops this flop's `Q` reaches are
/// the successors). Every edge is a **direct** register-graph edge — one
/// register-stage hop through pure combinational logic — because the underlying
/// support cone is transitive combinational and stops at every register boundary.
///
/// Honest framing: each edge is individually derivable from `output_support` /
/// `input_reach` on a `"flop:<id>"` target, but no single one of those returns the
/// whole register graph; per the agent-API audience rule (decision `0011` /
/// `feedback_api_for_agents_not_humans`) this is the complete register-graph **view**
/// in one query — a relation over the emitted IR, never behaviour.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlopDependencies {
    /// The flop id (addressed `"flop:<id>"`, the entity this entry is about).
    pub flop: u32,
    /// Direct register **predecessors**: flop ids whose `Q` feeds this flop's `D`
    /// cone, i.e. this flop's D-cone `support_flops` (sorted, deduplicated).
    pub depends_on_flops: Vec<u32>,
    /// Direct register **successors**: flop ids whose `D` cone this flop's `Q`
    /// feeds, i.e. the transpose of `depends_on_flops` across the module (sorted,
    /// deduplicated).
    pub driven_flops: Vec<u32>,
    /// Whether this flop feeds **itself** (`flop ∈ depends_on_flops`): its `Q`
    /// reaches its own `D` through pure combinational logic — the structural marker
    /// of a self-feedback register (a counter / accumulator / running-state flop).
    pub self_dependent: bool,
}

/// One inferrable memory block's **port provenance** — the
/// [`QUERY_MEMORY_PROVENANCE`] payload. A pure projection of the [`Memory`] the
/// generator already built: its structural shape plus the [`SupportCone`] of each
/// of its driving ports. It answers *what drives this memory's read address,
/// write address, write data and enables?* — opening the boundary the opaque
/// [`Node::MemRead`] leaf hides from the other queries' cones, without recursing
/// *through* the memory's stored contents (a register boundary).
///
/// Each `*_support` field is built by the **same** [`build_cone`] machinery
/// `output_support` uses, so a memory port cone classifies its leaves exactly like
/// an output cone (primary inputs / flop `Q`s / child-instance outputs; opaque
/// `MemRead`/`FsmOut` terminate it) and each port's `target` is `"mem:<id>.<port>"`.
/// For a `SinglePort` memory the read and write addresses are the *same* node, so the
/// two address cones carry **identical support** (only their `target` labels —
/// `.raddr` vs `.waddr` — differ); `single_port` flags this.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryProvenance {
    /// The memory id (addressed `"mem:<id>"`, the entity this entry is about).
    pub mem: u32,
    /// Address width in bits (`Memory::addr_width`).
    pub addr_width: u32,
    /// Data (word) width in bits (`Memory::data_width`).
    pub data_width: u32,
    /// Stable string from [`MemKind`]. The current values are `"single_port"`,
    /// `"simple_dual_port"`, `"async_read"`, `"byte_write"`, and `"true_dual_port"`.
    pub kind: String,
    /// Whether the read and write addresses are the same cone
    /// (`MemKind::SinglePort`) ⇒ `read_addr_support == write_addr_support`.
    pub single_port: bool,
    /// Support cone feeding the first read address; cone `target`
    /// `"mem:<id>.raddr"`.
    pub read_addr_support: SupportCone,
    /// Support cone feeding the address of the first write port; cone `target`
    /// `"mem:<id>.waddr"`.
    pub write_addr_support: SupportCone,
    /// Support cone feeding the data of the first write port; cone `target`
    /// `"mem:<id>.wdata"`.
    pub write_data_support: SupportCone,
    /// Support cone feeding the enable of the first write port; cone `target`
    /// `"mem:<id>.we"`.
    pub write_enable_support: SupportCone,
    /// Support cone feeding the byte enables, when present. Its target is `"mem:<id>.byte_en"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_enable_support: Option<SupportCone>,
    /// The second port of a true dual-port memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port_b: Option<MemoryPortProvenance>,
}

/// Input support for the second read/write port of a true dual-port memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryPortProvenance {
    /// Support for the port's shared read/write address (`"mem:<id>.addr_b"`).
    pub address_support: SupportCone,
    /// Support for write data (`"mem:<id>.wdata_b"`).
    pub write_data_support: SupportCone,
    /// Support for write enable (`"mem:<id>.we_b"`).
    pub write_enable_support: SupportCone,
}

/// [`QUERY_FSM_PROVENANCE`] payload. A pure projection of the [`Fsm`] the generator
/// already built: its structural shape plus the [`SupportCone`] of its one generated
/// input port, the transition-select cone `sel`. It answers *what drives this FSM's
/// state transitions (and, for a Mealy FSM, its output decode)?* — opening the
/// boundary the opaque [`Node::FsmOut`] leaf hides from the other queries' cones,
/// without recursing *through* the FSM's registered state (a register boundary, like
/// a flop `Q`) and without surfacing the transition/output table *values* (the
/// construction-time-resolved state-machine behaviour — a deliberate boundary, the
/// [`MemoryProvenance`] precedent of not recursing through stored contents).
///
/// An FSM has exactly **one** generated input cone (`sel`) — unlike a memory's four
/// ports — because its transition/output tables are construction-time *constants*
/// (`Vec<u32>` / `Vec<u128>`), not [`NodeId`] cones. The `sel_support` field is built
/// by the **same** [`build_cone`] machinery `output_support` uses, so it classifies
/// its leaves exactly like an output cone (primary inputs / flop `Q`s / child-instance
/// outputs; opaque `MemRead`/`FsmOut` terminate it) and its `target` is
/// `"fsm:<id>.sel"`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FsmProvenance {
    /// The FSM id (addressed `"fsm:<id>"`, the entity this entry is about).
    pub fsm: u32,
    /// Number of states (`>= 1`; reset state is index 0), from [`Fsm::num_states`].
    pub num_states: u32,
    /// `"binary"` | `"one_hot"` | `"gray"`, from [`FsmEncoding`]. Mapped to a stable
    /// string so the wire shape survives the enum gaining variants.
    pub encoding: String,
    /// Width of the encoded `state_q` register ([`FsmEncoding::state_width`] for this
    /// encoding + state count).
    pub state_width: u32,
    /// Whether the state and next-state variables are declared with an enum type.
    #[serde(default)]
    pub state_declared_as_enum: bool,
    /// Width of the transition-select cone `sel` (its `1 << sel_width` values index
    /// the transition/output tables), from [`Fsm::sel_width`].
    pub sel_width: u32,
    /// Width of the registered output (`Node::FsmOut.width` == [`Fsm::out_width`]).
    pub out_width: u32,
    /// Whether the output is **Mealy** (a combinational decode over `(state_q, sel)`)
    /// vs **Moore** (state only), from [`Fsm::is_mealy`]. The FSM analog of
    /// [`MemoryProvenance::single_port`] — a one-bit structural output-shape flag.
    pub is_mealy: bool,
    /// Support cone feeding the transition-select input `sel` (`Fsm::sel`); cone
    /// `target` `"fsm:<id>.sel"`. The one generated input cone of an FSM.
    pub sel_support: SupportCone,
}

/// One IR node's **immediate (1-hop) driver adjacency** — the [`QUERY_NODE_DRIVERS`]
/// payload. A pure projection of one entry of [`Module::nodes`](Module): the node's
/// kind, bit width, gate `op` (for a [`Node::Gate`]), and the list of its direct
/// operand [`NodeRef`]s. Unlike a [`SupportCone`] (which collapses the transitive
/// fan-in to its boundary leaves and never names an interior gate or its op), this is
/// the **one-hop** relation for **every** node — the atomic primitive the cone queries
/// are built from.
///
/// `drivers` are kept in **operand order** (not sorted, unlike the cone support lists),
/// because operand order is semantically meaningful (`a - b` ≠ `b - a`; a `Mux`'s
/// `[sel, a, b]`); it is still deterministic, because the underlying operand `Vec` is.
/// A leaf node (every variant except `Gate`) has an empty `drivers` and no `op`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeDrivers {
    /// The node id (its index in [`Module::nodes`](Module); addressed `"node:<id>"`,
    /// the entity this entry is about).
    pub node: u32,
    /// The node's kind: `"primary_input"` | `"constant"` | `"flop_q"` | `"mem_read"` |
    /// `"fsm_out"` | `"instance_output"` | `"gate"` (the seven [`Node`] variants,
    /// mapped to stable strings so the wire shape survives the enum gaining variants).
    pub kind: String,
    /// For a [`Node::Gate`], its [`GateOp`] as a stable string (e.g. `"and"`, `"mux"`,
    /// `"slice"`); omitted (`None`) for every leaf node. The base op name only — the
    /// parameterized variants' params (`Slice { hi, lo }`,
    /// `ForFold { kind, trip_count, chunk_width }`) are a documented future extension.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// Present when the gate result is declared as an enum.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub result_declared_as_enum: bool,
    /// The node's bit width ([`Node::width`]).
    pub width: u32,
    /// The node's **immediate** operand drivers, in operand order: one [`NodeRef`] per
    /// operand of a [`Node::Gate`]; empty for a leaf node.
    pub drivers: Vec<NodeRef>,
}

/// A reference to one operand node within a [`NodeDrivers`] entry — the operand's id,
/// kind, and a resolved handle. A `NodeRef` carries enough to both re-address the
/// operand (`node` / `"node:<id>"`) and recognise it (`name`) without a second query.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeRef {
    /// The operand node id (addressed `"node:<id>"`).
    pub node: u32,
    /// The operand node kind (same vocabulary as [`NodeDrivers::kind`]).
    pub kind: String,
    /// A resolved, usable handle for the operand: a primary-input **port name**, a flop
    /// `Q` `"flop:<id>"`, a memory read `"mem:<id>"`, an FSM output `"fsm:<id>"`, a
    /// child-instance output `"<instance>.<port>"`, or `"node:<id>"` for an interior
    /// gate / constant (which has no external handle). Always a usable address string —
    /// the lane's resolve-handles convention ([`SupportCone`] never records a raw id).
    pub name: String,
}

/// One IR node's **immediate (1-hop) reader adjacency** — the [`QUERY_NODE_READERS`]
/// payload, the **exact transpose of [`NodeDrivers`]**. A pure projection of
/// [`Module::nodes`](Module): the subject node's kind, bit width, gate `op` (for a
/// [`Node::Gate`]), and the list of nodes that list it as a direct operand — its
/// immediate **readers** — each a [`NodeRef`]. Where a [`NodeDrivers`] reports a node's
/// fan-**in** (its operands), this reports its fan-**out** (its consumers), so by
/// construction `B ∈ node_drivers(A).drivers` ⇔ `A ∈ node_readers(B).readers`.
///
/// `node`/`kind`/`op`/`width` describe the **subject** node (mirroring [`NodeDrivers`]
/// field-for-field, so the two documents are visually symmetric). `readers` are kept in
/// **ascending reader node-id order — sorted and deduplicated** (unlike [`NodeDrivers`],
/// whose `drivers` are in operand order): a node's readers are a *set* with no inherent
/// order, and a reader that lists the subject as an operand more than once (e.g. `x & x`)
/// appears **exactly once**. Readers are always [`Node::Gate`]s (only a gate has
/// operands), so each reader's [`NodeRef`] has `kind = "gate"` and `name = "node:<id>"`
/// (an interior gate has no external handle), resolved through the **same** [`node_ref_of`]
/// helper `node_drivers` uses (full-factorization).
///
/// **Boundary (deliberate, symmetric with `node_drivers`):** only node-to-node operand
/// fan-out is reported. A node that drives a module output port or a flop `D` — but is no
/// gate's operand — has an **empty `readers`** (those are not operand edges); use
/// [`QUERY_INPUT_REACH`] for the cone-level fan-out to outputs / flop-D cones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeReaders {
    /// The subject node id (its index in [`Module::nodes`](Module); addressed
    /// `"node:<id>"`, the entity this entry is about).
    pub node: u32,
    /// The subject node's kind (same vocabulary as [`NodeDrivers::kind`]).
    pub kind: String,
    /// For a [`Node::Gate`] subject, its [`GateOp`] as a stable string; omitted (`None`)
    /// for every leaf node (the [`NodeDrivers::op`] convention).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// The subject node's bit width ([`Node::width`]).
    pub width: u32,
    /// The node's **immediate** readers — the nodes that list this node as a direct
    /// operand — as [`NodeRef`]s in **ascending node-id order** (sorted, deduplicated);
    /// empty for a node no gate reads.
    pub readers: Vec<NodeRef>,
}

/// One child instance's **provenance** — the [`QUERY_INSTANCE_PROVENANCE`] payload. For a
/// child instance in the design's top, its structural facts plus the [`SupportCone`] of each
/// of the child module's output ports, **built inside the child module's own node graph**. It
/// answers *what, inside this child, drives each of its outputs?* — opening the boundary the
/// opaque [`Node::InstanceOutput`] leaf hides from the other queries' cones (which stop at the
/// instance boundary and record `"<instance>.<port>"` as a leaf).
///
/// Each cone in `output_support` is built by the **same** [`build_cone`] machinery
/// `output_support` uses — only the [`Module`] it walks is the child, not the analyzed top —
/// so it classifies its leaves exactly like an output cone, but in the **child's** terms (the
/// child module's input port names, the child's flop ids, the child's grand-child instance
/// outputs). Each cone's `target` is `"<instance>.<child-output-port-name>"` — the exact name
/// [`format_instance_leaf_design`] gives that leaf elsewhere — tying the provenance back to the
/// opaque leaf the other queries surface.
///
/// **Scope boundary (deliberate, the `memory_provenance` "report cones, let the agent chain"
/// precedent):** it does not map a child-input support leaf back to the parent node that drives
/// it through the instance's input bindings, and it descends **exactly one level** (a grand-child
/// instance output is a [`SupportCone`] leaf, not recursed). Both are future extensions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceProvenance {
    /// The child instance **name** (the entity this entry is about, addressed `"<instance>"`).
    pub instance: String,
    /// The child **module name** this instance instantiates ([`Instance::module`]).
    pub module: String,
    /// Stable role name (`"planned_child"`, `"parent_cone"` or `"no_port_child"`).
    pub role: String,
    /// One [`SupportCone`] per child **output port**, in the child's output declaration order,
    /// each built **inside the child module's graph** with `target =
    /// "<instance>.<child-output-port-name>"`. Empty when the child module is not found in the
    /// design (defensive) or has no output ports.
    pub output_support: Vec<SupportCone>,
}

/// One child instance's **input bindings** — the [`QUERY_INSTANCE_INPUT_BINDINGS`] payload, the
/// **parent-side dual of [`InstanceProvenance`]**. For a child instance in the design's top, its
/// structural facts plus, for each of the child's bound **input ports**, the **parent node**
/// ([`NodeRef`]) that drives it through the instance's `inputs` binding table. It answers *what,
/// in the parent, feeds each of this child's inputs?* — the mirror of `instance_provenance`'s
/// *what, inside this child, drives each of its outputs?*. An agent that saw `"<instance>.<port>"`
/// as an opaque support leaf can now (a) ask `instance_provenance` for the child's output cone
/// and (b) ask `instance_input_bindings` for the parent node behind each child input that cone
/// bottoms out at — composing the two into a full cross-boundary trace.
///
/// Each binding's `driver` is resolved in the **parent's** node graph through the same
/// [`node_ref_of`] helper `node_drivers` uses, so a binding to a parent input shows
/// `name = "<parent-input>"`, a parent flop `Q` shows `"flop:<id>"`, a **sibling instance
/// output** shows `"<sibling>.<port>"`, and a parent interior gate / constant shows
/// `"node:<id>"`.
///
/// **Scope boundary (deliberate, the `node_drivers` one-hop precedent):** the `driver` is the
/// **immediate (1-hop)** parent node, not its transitive cone — chain [`QUERY_OUTPUT_SUPPORT`] /
/// [`QUERY_NODE_DRIVERS`] on `driver.node` for the full parent support. The query reports
/// **every** binding in the instance's `inputs` table faithfully — for a clocked child that
/// includes the control ports (`clk`/`rst_n`), bound to the parent's matching `clk`/`rst_n`
/// (a `primary_input` driver); the query does not filter them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceInputBindings {
    /// The child instance **name** (the entity this entry is about, addressed `"<instance>"`).
    pub instance: String,
    /// The child **module name** this instance instantiates ([`Instance::module`]).
    pub module: String,
    /// Stable role name (`"planned_child"`, `"parent_cone"` or `"no_port_child"`).
    pub role: String,
    /// One [`InstanceInputBinding`] per **bound** child input port (every entry of the instance's
    /// `inputs` table), in **ascending child PortId** order. Empty only when the instance binds no
    /// inputs at all. A clocked child's `clk`/`rst_n` bindings are reported alongside its data
    /// inputs — the query does not filter control ports.
    pub input_bindings: Vec<InstanceInputBinding>,
}

/// One child input port's binding — a child input port paired with the **parent node** that
/// drives it (the [`InstanceInputBindings::input_bindings`] element).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceInputBinding {
    /// The child **input port**: its resolved name `"<child-input-port-name>"` in a design
    /// (looked up in the child definition), or the `"port<id>"` fallback in a bare module (no
    /// child def to name it) — the [`format_instance_leaf_module`] `"port<id>"` convention.
    pub port: String,
    /// The **parent** node driving this child input, resolved in the parent's graph through the
    /// shared [`node_ref_of`] helper (a parent input name, a parent flop `"flop:<id>"`, a sibling
    /// instance output `"<sibling>.<port>"`, or a parent `"node:<id>"` interior gate / constant).
    pub driver: NodeRef,
}

/// One representative **longest combinational fan-in path** of a target — the
/// [`QUERY_LONGEST_PATH`] payload. For an output port (or a flop `D` cone `"flop:<id>"`), the
/// ordered chain of interior [`Node::Gate`] nodes from the target's driver down to a boundary
/// leaf, the chain that **realizes the [`SupportCone::cone_depth`]** `output_support` reports
/// as a scalar.
///
/// `path` is the interior-gate chain (each a [`PathStep`]), ordered from the **driver** (the
/// root gate) toward the leaf — `path[i+1]` is the chosen operand of `path[i]`. `leaf` is the
/// first **non-gate** node reached (a primary input / flop `Q` / instance output / `MemRead` /
/// `FsmOut` / constant), resolved through the same [`node_ref_of`] helper, so the path stops at
/// exactly the boundary leaves [`build_cone`]'s [`visit`] stops at. The chain is made unique
/// (byte-stable) by a deterministic tie-break: at each gate, descend into the operand of
/// **maximum gate-depth, ties broken by smallest operand node id**.
///
/// `depth == path.len() == output_support(target).cone_depth` by construction (the path length
/// **is** the cone depth). For an output driven directly by a leaf, `path` is empty and `leaf`
/// is that leaf (`depth = 0`); for an **undriven** target, `path` is empty and `leaf` is `None`
/// (`depth = 0`). Depth is structural and uses no delay model.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LongestPath {
    /// The resolved target this path is for: an output **port name**, or `"flop:<id>"` for a
    /// flop `D` cone (the [`SupportCone`] / `output_support` target namespace).
    pub target: String,
    /// The number of combinational steps (== `path.len()` ==
    /// [`SupportCone::cone_depth`] for the same target). `0` when the driver is itself a leaf
    /// or the target is undriven.
    pub depth: usize,
    /// The combinational steps from the target's driver to the leaf.
    /// Empty when the driver is a boundary leaf or the target is undriven.
    pub path: Vec<PathStep>,
    /// The terminal boundary leaf the path ends at, as a resolved [`NodeRef`] (a primary input
    /// name, a flop `"flop:<id>"`, an instance output `"<instance>.<port>"`, a memory
    /// `"mem:<id>"`, an FSM `"fsm:<id>"`, or a constant `"node:<id>"`). `None` iff the target is
    /// **undriven** (no root to walk from).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leaf: Option<NodeRef>,
}

/// One combinational step on a [`LongestPath`] or [`ReachPath`]. The node ID
/// addresses the operation for a follow-up [`QUERY_NODE_DRIVERS`] query.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathStep {
    /// Index in [`Module::nodes`](Module), re-addressable as
    /// `"node:<id>"`).
    pub node: u32,
    /// The gate's [`GateOp`] as a stable string or `"async_read"` for a continuous memory read.
    pub op: String,
    /// The operation's bit width ([`Node::width`]).
    pub width: u32,
}

/// One node's **transitive combinational fan-out** — the [`QUERY_NODE_REACH`] payload. For a
/// node addressed `"node:<id>"`, the boundary **sinks** it reaches through pure combinational
/// logic: the output ports it drives (`reaches_outputs`) and the flops whose `D` cone it feeds
/// (`reaches_flops`), plus their total (`fanout_targets`). It is the **forward-transitive corner**
/// completing the node-addressed driver/reader × 1-hop/transitive matrix ([`NodeDrivers`] =
/// backward 1-hop, [`NodeReaders`] = forward 1-hop, [`LongestPath`] = backward transitive): the
/// **transitive complement to `node_readers`** (one hop → the whole forward closure), mirroring how
/// `longest_path` is the transitive complement to `node_drivers`.
///
/// `node`/`kind`/`op`/`width` describe the **subject** node (mirroring [`NodeReaders`]
/// field-for-field, so a `node_reach` entry is visually a `node_readers` entry with the immediate
/// readers swapped for the transitive reach). `reaches_outputs`/`reaches_flops`/`fanout_targets`
/// are the [`ReachResult`] payload, field-for-field — `node_reach` is the **node-addressed
/// generalization of [`QUERY_INPUT_REACH`]** (which is seeded only at cone-leaf sources and
/// computed by inverting cones), with the provable consistency
/// `node_reach("node:<PrimaryInput-of-i>").{reaches_outputs, reaches_flops} ==
/// input_reach(i).{reaches_outputs, reaches_flops}`.
///
/// **Boundary (deliberate, symmetric with `input_reach`):** the reach sinks are output ports and
/// flop `D` cones only — *not* child-instance inputs (the inverse of `input_reach`'s sink set). A
/// node that only feeds an instance input therefore reaches nothing here; chain
/// [`QUERY_INSTANCE_INPUT_BINDINGS`] → [`QUERY_INSTANCE_PROVENANCE`] to cross the module boundary.
/// The **register boundary is automatic**: a flop is not a [`Node::Gate`], so it contributes no
/// reader edge — the forward walk records the flop `D` sink and never crosses into the next stage's
/// `Q`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeReach {
    /// The subject node id (its index in [`Module::nodes`](Module); addressed `"node:<id>"`, the
    /// entity this entry is about).
    pub node: u32,
    /// The subject node's kind (same vocabulary as [`NodeReaders::kind`]).
    pub kind: String,
    /// For a [`Node::Gate`] subject, its [`GateOp`] as a stable string; omitted (`None`) for every
    /// leaf node (the [`NodeReaders::op`] convention).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// The subject node's bit width ([`Node::width`]).
    pub width: u32,
    /// Output **port names** the node combinationally reaches — the outputs whose driving node is
    /// in the node's forward closure (sorted, deduplicated). The [`ReachResult::reaches_outputs`]
    /// payload, node-addressed.
    pub reaches_outputs: Vec<String>,
    /// Flop ids whose `D` cone the node combinationally reaches — the flops whose `D` node is in
    /// the node's forward closure (sorted). The [`ReachResult::reaches_flops`] payload,
    /// node-addressed.
    pub reaches_flops: Vec<u32>,
    /// Total fan-out sink count: `reaches_outputs.len() + reaches_flops.len()`.
    pub fanout_targets: usize,
}

/// One node's representative **longest combinational fan-out path** — the
/// [`QUERY_REACH_PATH`] payload. For a start node addressed `"node:<id>"`, the ordered chain of
/// interior [`Node::Gate`] nodes from the node *forward* to a boundary **sink** (an output port,
/// or a flop `D`), the chain that realizes the node's deepest forward gate-distance to a sink.
///
/// It is the **forward mirror of [`LongestPath`]** ([`QUERY_LONGEST_PATH`]): where `longest_path`
/// walks fan-**in** from a target down to a leaf [`NodeRef`], `reach_path` walks fan-**out** from a
/// node up to a sink. The queried `target` becomes the queried [`ReachPath::node`]; the terminal
/// fan-in `leaf: NodeRef` (one IR node) becomes the terminal fan-out [`ReachPath::sink`] — a
/// `String` in the `output_support`/`longest_path` target namespace, because a fan-out boundary is
/// an output port (a port, not a node) or a flop `D`-sink (the flop, not the driving gate), and the
/// target string is exactly how a follow-up `longest_path`/`output_support` re-addresses it.
///
/// It is the **path-witness for [`NodeReach`]** ([`QUERY_NODE_REACH`]): `node_reach` reports the
/// *set* of sinks a node reaches; `reach_path` reports the longest gate-chain *to* one of them,
/// with the provable consistency `reach_path(n).sink.is_some() == (node_reach(n).fanout_targets >
/// 0)` and `sink ∈ node_reach(n)`'s sink set. `depth == path.len()` by construction. The
/// **register boundary is automatic** (the [`NodeReach`] rule): a flop is not a [`Node::Gate`], so
/// it adds no reader edge — the forward walk records the `"flop:<id>"` sink and never crosses
/// `D → Q`. It is **structural gate-depth, NOT a timing critical path** (no delay model).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachPath {
    /// The start (subject) node id this path is from (its index in [`Module::nodes`](Module);
    /// addressed `"node:<id>"`).
    pub node: u32,
    /// The number of combinational steps (== `path.len()`). A direct boundary sink or an
    /// unreachable sink gives zero depth.
    pub depth: usize,
    /// The combinational steps from the start node toward the sink. The first
    /// step is the start operation itself or its first combinational reader.
    pub path: Vec<PathStep>,
    /// The boundary sink the path ends at, in the `output_support`/`longest_path` target namespace:
    /// an output **port name**, or `"flop:<id>"` for a flop `D` sink. `None` iff the node reaches
    /// no boundary sink (≡ `node_reach(node).fanout_targets == 0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sink: Option<String>,
}

/// Compute the output-support analysis for a single [`Module`].
///
/// `target = None` ⇒ a cone per output port. Instance-output leaves are named
/// `"<instance>.port<id>"` here because a bare module carries no child
/// definitions to resolve the child port name; use [`design_support_cones`]
/// for fully-resolved `"<instance>.<port-name>"` leaves. (Leaf DUT modules
/// have no instances, so this fallback is rarely exercised in practice.)
pub fn module_support_cones(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    support_cones_with(m, target, &fmt)
}

/// Compute the output-support analysis for the **top** module of a
/// [`Design`], resolving each child-instance-output leaf to its
/// `"<instance>.<child-output-port-name>"` form via the design's module table.
/// Returns an empty analysis when the named top module is absent.
pub fn design_support_cones(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_OUTPUT_SUPPORT.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    support_cones_with(top, target, &fmt)
}

/// Compute the `input_reach` analysis for a single [`Module`]: the transitive
/// combinational fan-**out** of each source (the dual of
/// [`module_support_cones`]).
///
/// `target = None` ⇒ a [`ReachResult`] per source (every input port, then every
/// flop `Q`, then every child-instance output present in the IR). An explicit,
/// resolvable `target` (an input port name, `"flop:<id>"`, or
/// `"<instance>.<port>"`) yields exactly one result — even when it reaches
/// nothing; an unresolvable target yields none (→ `-32602` at the MCP layer).
/// Instance-output leaves are named `"<instance>.port<id>"` here; use
/// [`design_input_reach`] for fully-resolved child port names.
pub fn module_input_reach(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    input_reach_with(m, target, &fmt)
}

/// Compute the `input_reach` analysis for the **top** module of a [`Design`],
/// resolving each child-instance-output source/leaf to its
/// `"<instance>.<child-output-port-name>"` form. Returns an empty analysis when
/// the named top module is absent.
pub fn design_input_reach(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_INPUT_REACH.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    input_reach_with(top, target, &fmt)
}

/// Compute the `flop_reset_provenance` analysis for a single [`Module`]: the
/// per-flop reset/data provenance (a direct projection of [`Module::flops`](Module)).
///
/// `target = None` ⇒ a [`FlopProvenance`] per flop, in ascending id order.
/// `target = Some("flop:<id>")` ⇒ that one flop; any other string (or an
/// out-of-range id) ⇒ no result (→ `-32602` at the MCP layer). A module with no
/// flops + `target = None` ⇒ an empty `flop_provenance` (the honest "no flops"
/// answer, not an error).
pub fn module_flop_provenance(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    flop_provenance_with(m, target)
}

/// Compute the `flop_reset_provenance` analysis for the **top** module of a
/// [`Design`]. Returns an empty analysis when the named top module is absent.
/// (Per-child-module flop provenance is a future extension; like the other
/// queries this operates on the top module.)
pub fn design_flop_provenance(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_FLOP_RESET_PROVENANCE.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    flop_provenance_with(top, target)
}

/// Compute the `module_reachability` analysis for a [`Design`]: which modules are
/// reachable from `design.top` via the instance graph, with each module's minimum
/// depth from the top, the distinct child module names it instantiates, and its
/// direct instance count.
///
/// `target = None` ⇒ one [`ModuleReachability`] per module in `design.modules`, in
/// ascending module-name order (deterministic, independent of the modules-vec /
/// instance order). `target = Some("<module name>")` ⇒ that one module's entry (it
/// must be a module in `design.modules`); an unknown name ⇒ no result (→ `-32602`
/// at the MCP layer). The top module is `reachable` at `depth = Some(0)`.
///
/// Defensive edge case: if `design.top` is not a module in `design.modules` (a
/// malformed design — a real ANVIL design always names a present top), the BFS
/// finds nothing and every module is reported `reachable: false`. This is the
/// honest, complete enumeration; unlike the other `design_*` builders (which
/// analyze the top module and early-return empty when it is absent),
/// `module_reachability` is a whole-module-table query, so it still answers for
/// every module that is present.
pub fn design_module_reachability(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    // Index the module table by name and BFS the instance graph from the top,
    // recording each reachable module's minimum depth. Both `InstanceRole` kinds
    // are real edges. A child name with no matching module is a recorded out-edge
    // that cannot be traversed (defensive — never panics on a malformed design).
    let by_name: HashMap<&str, &Module> = design
        .modules
        .iter()
        .map(|m| (m.name.as_str(), m))
        .collect();
    let mut depth: HashMap<&str, usize> = HashMap::new();
    if by_name.contains_key(design.top.as_str()) {
        let mut queue: VecDeque<&str> = VecDeque::new();
        depth.insert(design.top.as_str(), 0);
        queue.push_back(design.top.as_str());
        while let Some(name) = queue.pop_front() {
            let Some(&d) = depth.get(name) else { continue };
            let Some(m) = by_name.get(name).copied() else {
                continue;
            };
            // Distinct child names, visited in sorted order (min-depth BFS is
            // order-independent; sorting removes any doubt about determinism).
            let children: BTreeSet<&str> = m.instances.iter().map(|i| i.module.as_str()).collect();
            for child in children {
                if by_name.contains_key(child) && !depth.contains_key(child) {
                    depth.insert(child, d + 1);
                    queue.push_back(child);
                }
            }
        }
    }
    // Emit one entry per module, sorted by name (the determinism contract).
    let mut modules: Vec<&Module> = design.modules.iter().collect();
    modules.sort_by(|a, b| a.name.cmp(&b.name));
    let mut module_reachability = Vec::new();
    for m in modules {
        if let Some(t) = target {
            if m.name != t {
                continue;
            }
        }
        module_reachability.push(reachability_of(m, depth.get(m.name.as_str()).copied()));
    }
    DerivedAnalysis {
        query: QUERY_MODULE_REACHABILITY.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability,
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `module_reachability` analysis for a single [`Module`] — the
/// **degenerate one-node case**. A bare module carries no child definitions to
/// traverse (the "no child defs" boundary the module variant of every query
/// hits — cf. [`format_instance_leaf_module`]), so the instance graph is a single
/// node rooted at the module itself: one [`ModuleReachability`] for `m`
/// (`reachable = true`, `depth = Some(0)`, its own distinct instantiated child
/// names + instance count). Full module-graph reachability needs a [`Design`];
/// use [`design_module_reachability`].
///
/// `target = None` or `target = Some(&m.name)` ⇒ that one entry; any other target
/// ⇒ no result (→ `-32602` at the MCP layer).
pub fn module_module_reachability(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let include = match target {
        None => true,
        Some(t) => t == m.name,
    };
    let module_reachability = if include {
        vec![reachability_of(m, Some(0))]
    } else {
        Vec::new()
    };
    DerivedAnalysis {
        query: QUERY_MODULE_REACHABILITY.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability,
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `flop_dependencies` analysis for a single [`Module`]: the
/// register-to-register dependency graph (per flop, its direct register
/// predecessors / successors / self-feedback flag).
///
/// `target = None` ⇒ a [`FlopDependencies`] per flop, in ascending id order.
/// `target = Some("flop:<id>")` ⇒ that one flop's entry (even if it has no
/// register predecessor/successor — an empty-edges entry, not an error); any other
/// string (or an out-of-range id) ⇒ no result (→ `-32602` at the MCP layer). A
/// module with no flops + `target = None` ⇒ an empty `flop_dependencies` (the
/// honest "no flops" answer). The whole register graph is always built first (a
/// flop's successors require every flop's cone), then the requested entries are
/// emitted — the same "compute-all-then-filter" shape [`input_reach_with`] holds.
pub fn module_flop_dependencies(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    flop_dependencies_with(m, target, &fmt)
}

/// Compute the `flop_dependencies` analysis for the **top** module of a
/// [`Design`]. Returns an empty analysis when the named top module is absent.
/// (Per-child-module flop dependencies are a future extension; like
/// `flop_reset_provenance` this operates on the top module.)
pub fn design_flop_dependencies(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_FLOP_DEPENDENCIES.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    flop_dependencies_with(top, target, &fmt)
}

/// Shared driver for [`module_flop_dependencies`] / [`design_flop_dependencies`]:
/// build the whole register graph, then emit the requested [`FlopDependencies`].
///
/// Step 1 reuses the **same** cone machinery `output_support` uses: each flop's
/// data and enable `support_flops` are its direct register **predecessors**. Step 2 takes
/// the transpose of that relation (`B ∈ depends_on(A)` ⇔ `A ∈ driven(B)`) to get
/// successors — exactly the inversion [`input_reach_with`] performs, restricted to
/// flop sources/targets — so the two directions cannot drift and there is no second
/// walker / re-derived boundary rule. `self_dependent` is `flop ∈ depends_on_flops`
/// (a register whose `Q` feeds its own data or enable combinationally). Cost is
/// `O(flops × cone)`, bounded by module size (a read-only analysis).
fn flop_dependencies_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let mut flops: Vec<&Flop> = m.flops.iter().collect();
    flops.sort_by_key(|f| f.id); // deterministic, independent of vec order

    // 1. Predecessors: each flop's update support_flops. 2. Successors: the
    //    transpose. Sorted sets ⇒ deterministic bytes.
    let mut predecessors: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut successors: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for f in &flops {
        let cone = build_cone(m, format!("flop:{}", f.id), f.update_inputs(), fmt);
        let preds: BTreeSet<u32> = cone.support_flops.iter().copied().collect();
        for &p in &preds {
            successors.entry(p).or_default().insert(f.id);
        }
        predecessors.insert(f.id, preds);
    }

    let make = |f: &Flop| -> FlopDependencies {
        let depends_on_flops: Vec<u32> = predecessors
            .get(&f.id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        let driven_flops: Vec<u32> = successors
            .get(&f.id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        let self_dependent = depends_on_flops.contains(&f.id);
        FlopDependencies {
            flop: f.id,
            depends_on_flops,
            driven_flops,
            self_dependent,
        }
    };

    let mut flop_dependencies = Vec::new();
    match target {
        None => flop_dependencies.extend(flops.iter().map(|f| make(f))),
        Some(t) => {
            // Only `"flop:<id>"` is a valid target; anything else (or an
            // out-of-range id) ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t.strip_prefix("flop:").and_then(|r| r.parse::<u32>().ok()) {
                if let Some(f) = flops.iter().find(|f| f.id == id) {
                    flop_dependencies.push(make(f));
                }
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_FLOP_DEPENDENCIES.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies,
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `memory_provenance` analysis for a single [`Module`]: the per-memory
/// port provenance (its structural shape and the support cone of each driving port).
///
/// `target = None` ⇒ a [`MemoryProvenance`] per memory, in ascending id order.
/// `target = Some("mem:<id>")` ⇒ that one memory's entry; any other string (or an
/// out-of-range id) ⇒ no result (→ `-32602` at the MCP layer). A module with no
/// memories + `target = None` ⇒ an empty `memory_provenance` (the honest "no
/// memories" answer; `memory_prob` is default-off, so the default DUT hits this).
/// Instance-output support in a port cone is named `"<instance>.port<id>"` here;
/// use [`design_memory_provenance`] for fully-resolved child port names.
pub fn module_memory_provenance(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    memory_provenance_with(m, target, &fmt)
}

/// Compute the `memory_provenance` analysis for the **top** module of a [`Design`],
/// resolving each instance-output leaf in a port cone to its
/// `"<instance>.<child-output-port-name>"` form. Returns an empty analysis when the
/// named top module is absent. (Per-child-module memory provenance is a future
/// extension; like `flop_reset_provenance` this operates on the top module.)
pub fn design_memory_provenance(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_MEMORY_PROVENANCE.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    memory_provenance_with(top, target, &fmt)
}

/// Shared driver for [`module_memory_provenance`] / [`design_memory_provenance`]:
/// project `m.memories` (ascending id) into [`MemoryProvenance`]s, building each
/// port's [`SupportCone`] with the **same** [`build_cone`] machinery
/// `output_support` uses (one walker — full-factorization). The
/// `we`/`waddr`/`wdata`/`raddr` cones are plain [`NodeId`]s (never `None`), so each
/// port cone is rooted at `Some(node)`. A `SinglePort` memory's `raddr` *is* its
/// `waddr` node, so its read/write address cones are identical by construction
/// (flagged by `single_port`).
fn memory_provenance_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let mut mems: Vec<&Memory> = m.memories.iter().collect();
    mems.sort_by_key(|mem| mem.id); // deterministic, independent of vec order

    let make = |mem: &Memory| -> MemoryProvenance {
        let port_cone = |label: &str, node: Option<NodeId>| {
            build_cone(m, format!("mem:{}.{}", mem.id, label), node, fmt)
        };
        let kind = match mem.kind {
            MemKind::SinglePort => "single_port",
            MemKind::SimpleDualPort => "simple_dual_port",
            MemKind::AsyncRead => "async_read",
            MemKind::ByteWrite => "byte_write",
            MemKind::TrueDualPort => "true_dual_port",
        };
        let write = mem.write_ports.first();
        MemoryProvenance {
            mem: mem.id,
            addr_width: mem.addr_width,
            data_width: mem.data_width,
            kind: kind.to_string(),
            single_port: matches!(mem.kind, MemKind::SinglePort),
            read_addr_support: port_cone("raddr", mem.read_addresses.first().copied()),
            write_addr_support: port_cone("waddr", write.map(|port| port.address)),
            write_data_support: port_cone("wdata", write.map(|port| port.data)),
            write_enable_support: port_cone("we", write.map(|port| port.enable)),
            byte_enable_support: write
                .and_then(|port| port.byte_enable)
                .map(|mask| port_cone("byte_en", Some(mask))),
            port_b: mem.write_ports.get(1).map(|port| MemoryPortProvenance {
                address_support: port_cone("addr_b", Some(port.address)),
                write_data_support: port_cone("wdata_b", Some(port.data)),
                write_enable_support: port_cone("we_b", Some(port.enable)),
            }),
        }
    };

    let mut memory_provenance = Vec::new();
    match target {
        None => memory_provenance.extend(mems.iter().map(|mem| make(mem))),
        Some(t) => {
            // Only the `"mem:<id>"` form is a valid target here; anything else
            // (or an out-of-range id) ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t.strip_prefix("mem:").and_then(|r| r.parse::<u32>().ok()) {
                if let Some(mem) = mems.iter().find(|mem| mem.id == id) {
                    memory_provenance.push(make(mem));
                }
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_MEMORY_PROVENANCE.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance,
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `fsm_provenance` analysis for a single [`Module`]: the per-FSM
/// provenance (its structural shape + the support cone of its one generated input
/// port, the transition-select cone `sel`).
///
/// `target = None` ⇒ a [`FsmProvenance`] per FSM, in ascending id order.
/// `target = Some("fsm:<id>")` ⇒ that one FSM's entry; any other string (or an
/// out-of-range id) ⇒ no result (→ `-32602` at the MCP layer). A module with no
/// FSMs + `target = None` ⇒ an empty `fsm_provenance` (the honest "no FSMs" answer;
/// `fsm_prob` is default-off, so the default DUT hits this). Instance-output support
/// in the `sel` cone is named `"<instance>.port<id>"` here; use
/// [`design_fsm_provenance`] for fully-resolved child port names.
pub fn module_fsm_provenance(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    fsm_provenance_with(m, target, &fmt)
}

/// Compute the `fsm_provenance` analysis for the **top** module of a [`Design`],
/// resolving each instance-output leaf in the `sel` cone to its
/// `"<instance>.<child-output-port-name>"` form. Returns an empty analysis when the
/// named top module is absent. (Per-child-module FSM provenance is a future
/// extension; like `flop_reset_provenance` / `memory_provenance` this operates on the
/// top module.)
pub fn design_fsm_provenance(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_FSM_PROVENANCE.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    fsm_provenance_with(top, target, &fmt)
}

/// Shared driver for [`module_fsm_provenance`] / [`design_fsm_provenance`]: project
/// `m.fsms` (ascending id) into [`FsmProvenance`]s, building each FSM's one `sel`
/// support cone with the **same** [`build_cone`] machinery `output_support` uses (one
/// walker — full-factorization). `Fsm::sel` is a plain [`NodeId`] (never `None`), so
/// the cone is rooted at `Some(node)`. The structural fields are a direct projection
/// of the [`Fsm`] (`FsmEncoding` → a stable string + [`FsmEncoding::state_width`]);
/// the transition/output table *values* are deliberately not surfaced (state-machine
/// behaviour, not a relation).
fn fsm_provenance_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let mut fsms: Vec<&Fsm> = m.fsms.iter().collect();
    fsms.sort_by_key(|fsm| fsm.id); // deterministic, independent of vec order

    let make = |fsm: &Fsm| -> FsmProvenance {
        let encoding = match fsm.encoding {
            FsmEncoding::Binary => "binary",
            FsmEncoding::OneHot => "one_hot",
            FsmEncoding::Gray => "gray",
        };
        FsmProvenance {
            fsm: fsm.id,
            num_states: fsm.num_states,
            encoding: encoding.to_string(),
            state_width: fsm.encoding.state_width(fsm.num_states),
            state_declared_as_enum: m.fsm_state_enum,
            sel_width: fsm.sel_width,
            out_width: fsm.out_width,
            is_mealy: fsm.is_mealy(),
            sel_support: build_cone(m, format!("fsm:{}.sel", fsm.id), Some(fsm.sel), fmt),
        }
    };

    let mut fsm_provenance = Vec::new();
    match target {
        None => fsm_provenance.extend(fsms.iter().map(|fsm| make(fsm))),
        Some(t) => {
            // Only the `"fsm:<id>"` form is a valid target here; anything else
            // (or an out-of-range id) ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t.strip_prefix("fsm:").and_then(|r| r.parse::<u32>().ok()) {
                if let Some(fsm) = fsms.iter().find(|fsm| fsm.id == id) {
                    fsm_provenance.push(make(fsm));
                }
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_FSM_PROVENANCE.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance,
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `node_drivers` analysis for a single [`Module`]: per-node immediate
/// (1-hop) driver adjacency (each node's kind, width, gate `op`, and its direct
/// operand [`NodeRef`]s in operand order).
///
/// `target = None` ⇒ one [`NodeDrivers`] per node in [`Module::nodes`](Module), in
/// ascending node-id (= index) order — the whole node-level fan-in adjacency.
/// `target = Some("node:<id>")` ⇒ that one node's entry (a **leaf** node yields a
/// known-but-empty `drivers`, not an error); any other string, or an out-of-range id
/// (`id >= nodes.len()`), ⇒ no result (→ `-32602` at the MCP layer). Instance-output
/// operand handles are named `"<instance>.port<id>"` here; use [`design_node_drivers`]
/// for fully-resolved child port names.
pub fn module_node_drivers(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    node_drivers_with(m, target, &fmt)
}

/// Compute the `node_drivers` analysis for the **top** module of a [`Design`],
/// resolving each instance-output operand handle to its
/// `"<instance>.<child-output-port-name>"` form. Returns an empty analysis when the
/// named top module is absent. (Per-child-module node drivers are a future extension;
/// like the other gate-graph queries this operates on the top module.)
pub fn design_node_drivers(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_NODE_DRIVERS.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    node_drivers_with(top, target, &fmt)
}

/// Shared driver for [`module_node_drivers`] / [`design_node_drivers`]: a single
/// one-hop pass over `m.nodes` — no transitive walk / no DFS / no memoization (the
/// purest projection alongside `flop_reset_provenance`; the `visit` walker is for the
/// transitive cone queries). Each node maps to a [`NodeDrivers`] whose `drivers` are
/// its direct combinational operands in order, resolved through [`node_ref_of`].
fn node_drivers_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let make = |id: usize, node: &Node| -> NodeDrivers {
        let op = match node {
            Node::Gate { op, .. } => Some(gate_op_str(op).to_string()),
            _ => None,
        };
        let drivers = m
            .combinational_operands(node)
            .iter()
            .map(|&operand| node_ref_of(m, operand, fmt))
            .collect();
        NodeDrivers {
            node: id as u32,
            kind: node_kind_str(node).to_string(),
            op,
            result_declared_as_enum: crate::emit::sv::emits_enum_case_result(m, node),
            width: node.width(),
            drivers,
        }
    };

    let mut node_drivers = Vec::new();
    match target {
        None => {
            for (id, node) in m.nodes.iter().enumerate() {
                node_drivers.push(make(id, node));
            }
        }
        Some(t) => {
            // Only the `"node:<id>"` form is a valid target; anything else (or an
            // out-of-range id) ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t
                .strip_prefix("node:")
                .and_then(|r| r.parse::<usize>().ok())
            {
                if let Some(node) = m.nodes.get(id) {
                    node_drivers.push(make(id, node));
                }
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_NODE_DRIVERS.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers,
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `node_readers` analysis for a single [`Module`]: per-node immediate
/// (1-hop) reader adjacency (each node's kind, width, gate `op`, and the [`NodeRef`]s of
/// the nodes that read it, in ascending node-id order) — the exact transpose of
/// [`module_node_drivers`].
///
/// `target = None` ⇒ one [`NodeReaders`] per node in [`Module::nodes`](Module), in
/// ascending node-id (= index) order — the whole node-level fan-out adjacency.
/// `target = Some("node:<id>")` ⇒ that one node's entry (a node **no gate reads** yields a
/// known-but-empty `readers`, not an error); any other string, or an out-of-range id
/// (`id >= nodes.len()`), ⇒ no result (→ `-32602` at the MCP layer). Instance-output
/// operand handles are named `"<instance>.port<id>"` here; use [`design_node_readers`]
/// for fully-resolved child port names.
pub fn module_node_readers(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    node_readers_with(m, target, &fmt)
}

/// Compute the `node_readers` analysis for the **top** module of a [`Design`], resolving
/// each instance-output operand handle to its `"<instance>.<child-output-port-name>"`
/// form. Returns an empty analysis when the named top module is absent. (Per-child-module
/// node readers are a future extension; like the other gate-graph queries this operates on
/// the top module.)
pub fn design_node_readers(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return DerivedAnalysis {
            query: QUERY_NODE_READERS.to_string(),
            results: Vec::new(),
            reach_results: Vec::new(),
            flop_provenance: Vec::new(),
            module_reachability: Vec::new(),
            flop_dependencies: Vec::new(),
            memory_provenance: Vec::new(),
            fsm_provenance: Vec::new(),
            node_drivers: Vec::new(),
            node_readers: Vec::new(),
            instance_provenance: Vec::new(),
            instance_input_bindings: Vec::new(),
            longest_path: Vec::new(),
            node_reach: Vec::new(),
            reach_path: Vec::new(),
        };
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    node_readers_with(top, target, &fmt)
}

/// Shared driver for [`module_node_readers`] / [`design_node_readers`]: build the reader
/// index by **transposing the operand relation** (one pass over `m.nodes` — for each
/// [`Node::Gate`], record it as a reader of each of its operands), then emit the requested
/// [`NodeReaders`]. The transpose of [`node_drivers_with`]; the
/// `BTreeMap<u32, BTreeSet<u32>>` keeps every node's readers sorted + deduplicated +
/// deterministic for free (the `x & x` double-operand case collapses to one reader). Pure:
/// reads `m.nodes` only, no IR/generator change.
fn combinational_reader_index(m: &Module) -> BTreeMap<NodeId, BTreeSet<NodeId>> {
    let mut index: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
    for (reader, node) in m.nodes.iter().enumerate() {
        for &operand in m.combinational_operands(node) {
            index.entry(operand).or_default().insert(reader as NodeId);
        }
    }
    index
}

fn node_readers_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let index = combinational_reader_index(m);

    let make = |id: usize, node: &Node| -> NodeReaders {
        let op = match node {
            Node::Gate { op, .. } => Some(gate_op_str(op).to_string()),
            _ => None,
        };
        let reader_refs = index
            .get(&(id as u32))
            .into_iter()
            .flatten()
            .map(|&r| node_ref_of(m, r, fmt))
            .collect();
        NodeReaders {
            node: id as u32,
            kind: node_kind_str(node).to_string(),
            op,
            width: node.width(),
            readers: reader_refs,
        }
    };

    let mut node_readers = Vec::new();
    match target {
        None => {
            for (id, node) in m.nodes.iter().enumerate() {
                node_readers.push(make(id, node));
            }
        }
        Some(t) => {
            // Only the `"node:<id>"` form is a valid target; anything else (or an
            // out-of-range id) ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t
                .strip_prefix("node:")
                .and_then(|r| r.parse::<usize>().ok())
            {
                if let Some(node) = m.nodes.get(id) {
                    node_readers.push(make(id, node));
                }
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_NODE_READERS.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers,
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `instance_provenance` analysis for a single [`Module`] — the **degenerate
/// "no child definitions" case**. A bare module records its `instances` (name / module /
/// role) but carries no child [`Module`] bodies to descend into, so each instance gets one
/// [`InstanceProvenance`] with an **empty** `output_support` (the
/// [`format_instance_leaf_module`] "no child def" / [`module_module_reachability`] degenerate
/// precedent). A leaf DUT module has no instances, so a single-artifact DUT run returns an
/// empty analysis; the real, cone-bearing query is [`design_instance_provenance`].
///
/// `target = None` ⇒ one entry per instance, in ascending instance **name** order.
/// `target = Some("<instance-name>")` ⇒ that one instance's entry; any other string ⇒ no
/// entry (→ `-32602` at the MCP layer).
pub fn module_instance_provenance(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let mut instances: Vec<&Instance> = m.instances.iter().collect();
    instances.sort_by(|a, b| a.name.cmp(&b.name));
    let mut entries = Vec::new();
    for inst in instances {
        if let Some(t) = target {
            if inst.name != t {
                continue;
            }
        }
        entries.push(InstanceProvenance {
            instance: inst.name.clone(),
            module: inst.module.clone(),
            role: instance_role_str(inst.role).to_string(),
            output_support: Vec::new(),
        });
    }
    instance_provenance_analysis(entries)
}

/// Compute the `instance_provenance` analysis for the **top** module of a [`Design`] — the
/// real query. For each child instance in the top, look up its child [`Module`] in
/// `design.modules` and build the [`SupportCone`] of each of the child's output ports **inside
/// the child module's own node graph** (reusing [`build_cone`] unchanged, with the child's own
/// [`format_instance_leaf_design`] fmt resolving the child's grand-child instance leaves).
/// Returns an empty analysis when the named top module is absent; a child module not found in
/// the design table yields an entry with empty `output_support` (defensive — never panics on a
/// malformed design).
///
/// `target = None` ⇒ one entry per top instance, ascending instance **name**.
/// `target = Some("<instance-name>")` ⇒ that one instance's entry (a child with no output
/// ports ⇒ a known-but-empty `output_support`); any other string ⇒ no entry (→ `-32602`).
pub fn design_instance_provenance(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return instance_provenance_analysis(Vec::new());
    };
    // The child-definition table — the descent boundary a bare module cannot cross.
    let by_name: HashMap<&str, &Module> = design
        .modules
        .iter()
        .map(|m| (m.name.as_str(), m))
        .collect();
    let mut instances: Vec<&Instance> = top.instances.iter().collect();
    instances.sort_by(|a, b| a.name.cmp(&b.name));
    let mut entries = Vec::new();
    for inst in instances {
        if let Some(t) = target {
            if inst.name != t {
                continue;
            }
        }
        let mut output_support = Vec::new();
        if let Some(child) = by_name.get(inst.module.as_str()).copied() {
            // Walk the CHILD's graph; its own instance-output leaves resolve through the
            // child's `format_instance_leaf_design`. `build_cone` is reused unchanged — only
            // the module it walks changes (the child, not the analyzed top).
            let child_fmt =
                |i: InstanceId, p: PortId| format_instance_leaf_design(design, child, i, p);
            for out in &child.outputs {
                output_support.push(build_cone(
                    child,
                    format!("{}.{}", inst.name, out.name),
                    driver_of_port(child, out.id),
                    &child_fmt,
                ));
            }
        }
        entries.push(InstanceProvenance {
            instance: inst.name.clone(),
            module: inst.module.clone(),
            role: instance_role_str(inst.role).to_string(),
            output_support,
        });
    }
    instance_provenance_analysis(entries)
}

/// Wrap an `instance_provenance` result vec in a [`DerivedAnalysis`] with every other parallel
/// result vec empty (the `query` field is the discriminator — the established factoring of the
/// final literal, like the `*_with` drivers).
fn instance_provenance_analysis(instance_provenance: Vec<InstanceProvenance>) -> DerivedAnalysis {
    DerivedAnalysis {
        query: QUERY_INSTANCE_PROVENANCE.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance,
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `instance_input_bindings` analysis for a single [`Module`] — the **non-degenerate**
/// single-module variant (the contrast with [`module_instance_provenance`]). Each child input's
/// parent driver lives in **this** module's node graph, so the bindings are fully resolved even
/// without child definitions; the only thing a bare module cannot do is *name* the child input
/// port, so each `port` falls back to `"port<id>"` (the [`format_instance_leaf_module`]
/// convention). A leaf DUT module has no instances ⇒ an empty analysis.
///
/// `target = None` ⇒ one entry per instance, ascending instance **name**; bindings ascending
/// child PortId. `target = Some("<instance-name>")` ⇒ that one instance's entry; any other
/// string ⇒ no entry (→ `-32602` at the MCP layer).
pub fn module_instance_input_bindings(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    let mut instances: Vec<&Instance> = m.instances.iter().collect();
    instances.sort_by(|a, b| a.name.cmp(&b.name));
    let mut entries = Vec::new();
    for inst in instances {
        if let Some(t) = target {
            if inst.name != t {
                continue;
            }
        }
        let mut bound: Vec<(PortId, NodeId)> = inst.inputs.clone();
        bound.sort_by_key(|(p, _)| *p);
        let input_bindings = bound
            .into_iter()
            .map(|(port, node)| InstanceInputBinding {
                port: format!("port{port}"),
                driver: node_ref_of(m, node, &fmt),
            })
            .collect();
        entries.push(InstanceInputBindings {
            instance: inst.name.clone(),
            module: inst.module.clone(),
            role: instance_role_str(inst.role).to_string(),
            input_bindings,
        });
    }
    instance_input_bindings_analysis(entries)
}

/// Compute the `instance_input_bindings` analysis for the **top** module of a [`Design`] — the
/// **parent-side dual** of [`design_instance_provenance`]. For each child instance in the top, for
/// each `(child_port_id, parent_node_id)` in `instance.inputs`, the parent driver is resolved in
/// the **top's** node graph via [`node_ref_of`] (so a child input bound to a sibling instance
/// output resolves to `"<sibling>.<port>"`) and the child input **port name** is resolved via the
/// child definition (fallback `"port<id>"`). The child-definition table is consulted **only** to
/// name the port — the value (the parent driver) needs no descent. Returns an empty analysis when
/// the named top module is absent.
///
/// `target = None` ⇒ one entry per top instance, ascending instance **name**; bindings ascending
/// child PortId. `target = Some("<instance-name>")` ⇒ that one instance's entry (an instance with
/// no data bindings ⇒ a known-but-empty `input_bindings`); any other string ⇒ no entry
/// (→ `-32602`).
pub fn design_instance_input_bindings(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return instance_input_bindings_analysis(Vec::new());
    };
    // The child-definition table — consulted only to NAME each child input port; the parent
    // driver is resolved in the top's own graph (no descent).
    let by_name: HashMap<&str, &Module> = design
        .modules
        .iter()
        .map(|m| (m.name.as_str(), m))
        .collect();
    let top_fmt =
        |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    let mut instances: Vec<&Instance> = top.instances.iter().collect();
    instances.sort_by(|a, b| a.name.cmp(&b.name));
    let mut entries = Vec::new();
    for inst in instances {
        if let Some(t) = target {
            if inst.name != t {
                continue;
            }
        }
        let child = by_name.get(inst.module.as_str()).copied();
        let mut bound: Vec<(PortId, NodeId)> = inst.inputs.clone();
        bound.sort_by_key(|(p, _)| *p);
        let input_bindings = bound
            .into_iter()
            .map(|(port, node)| {
                let name = child
                    .and_then(|c| c.inputs.iter().find(|p| p.id == port))
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| format!("port{port}"));
                InstanceInputBinding {
                    port: name,
                    driver: node_ref_of(top, node, &top_fmt),
                }
            })
            .collect();
        entries.push(InstanceInputBindings {
            instance: inst.name.clone(),
            module: inst.module.clone(),
            role: instance_role_str(inst.role).to_string(),
            input_bindings,
        });
    }
    instance_input_bindings_analysis(entries)
}

/// Wrap an `instance_input_bindings` result vec in a [`DerivedAnalysis`] with every other parallel
/// result vec empty (the `query` field is the discriminator — the established factoring of the
/// final literal, like [`instance_provenance_analysis`]).
fn instance_input_bindings_analysis(
    instance_input_bindings: Vec<InstanceInputBindings>,
) -> DerivedAnalysis {
    DerivedAnalysis {
        query: QUERY_INSTANCE_INPUT_BINDINGS.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings,
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `longest_path` analysis for a single [`Module`]: one representative longest
/// combinational fan-in [`LongestPath`] per resolved target.
///
/// `target = None` ⇒ one path per output port, in declaration order (the
/// [`module_support_cones`] convention). `target = Some("<output port name>")` /
/// `Some("flop:<id>")` ⇒ that one target's longest path (a resolvable-but-undriven target ⇒
/// one result with empty `path` + `leaf: None`); any other string ⇒ no result (→ `-32602` at
/// the MCP layer). Instance-output leaves are named `"<instance>.port<id>"` here; use
/// [`design_longest_path`] for fully-resolved child port names.
pub fn module_longest_path(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_module(m, inst, port);
    longest_path_with(m, target, &fmt)
}

/// Compute the `longest_path` analysis for the **top** module of a [`Design`], resolving each
/// terminal instance-output leaf to its `"<instance>.<child-output-port-name>"` form. Returns
/// an empty analysis when the named top module is absent. (Like the other gate-graph queries
/// this operates on the top module; per-child-module longest paths are a future extension.)
pub fn design_longest_path(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return longest_path_analysis(Vec::new());
    };
    let fmt = |inst: InstanceId, port: PortId| format_instance_leaf_design(design, top, inst, port);
    longest_path_with(top, target, &fmt)
}

/// Shared driver for [`module_longest_path`] / [`design_longest_path`]: enumerate the requested
/// target(s) exactly like [`support_cones_with`] (one per output port for `None`, else the one
/// resolved target), and build each [`LongestPath`] via [`build_longest_path`]. Pure: reads the
/// existing node graph only, no IR/generator change.
fn longest_path_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let mut paths: Vec<LongestPath> = Vec::new();
    match target {
        None => {
            // One path per output port, in declaration order (deterministic).
            for p in &m.outputs {
                let root = driver_of_port(m, p.id);
                paths.push(build_longest_path(m, p.name.clone(), root, fmt));
            }
        }
        Some(t) => {
            // An explicit, resolvable target yields exactly one path; an unresolvable
            // target yields none (→ `-32602` at the MCP layer).
            if let Some((canonical, roots)) = resolve_target(m, t) {
                paths.push(build_longest_path(
                    m,
                    canonical,
                    roots.into_iter().flatten(),
                    fmt,
                ));
            }
        }
    }
    longest_path_analysis(paths)
}

/// Build one [`LongestPath`] for `target` from its driving nodes.
///
/// Two pure passes over the existing graph:
/// 1. [`node_depth`] — the memoized max gate-depth of every node reachable from `root` (the
///    **same recurrence** [`visit`] returns as `cone_depth`).
/// 2. A greedy descent from `root`: at each [`Node::Gate`] push a [`PathStep`] and descend into
///    the operand of **maximum depth, ties broken by smallest operand node id** (a total order ⇒
///    a unique, byte-stable path); stop at the first non-gate ⇒ that node is the `leaf`.
///
/// By construction `path.len() == node_depth(root) == output_support(target).cone_depth`. A
/// malformed operand-less `Gate` is a path terminus with `leaf: None` (well-formed IR never
/// produces one).
fn build_longest_path(
    m: &Module,
    target: String,
    roots: impl IntoIterator<Item = NodeId>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> LongestPath {
    // Pass 1: max gate-depth per node (mirrors `visit`'s depth recurrence exactly).
    let mut depth_memo: HashMap<NodeId, usize> = HashMap::new();
    let Some(root) = roots.into_iter().max_by_key(|&node| {
        (
            node_depth(m, node, &mut depth_memo),
            std::cmp::Reverse(node),
        )
    }) else {
        // Undriven target: nothing to walk.
        return LongestPath {
            target,
            depth: 0,
            path: Vec::new(),
            leaf: None,
        };
    };
    // Pass 2: greedy max-depth descent, deterministic tie-break (smallest operand node id).
    let mut path: Vec<PathStep> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut cur = root;
    let leaf = loop {
        let Some(node) = m.nodes.get(cur as usize) else {
            break None;
        };
        if !seen.insert(cur) {
            break None;
        }
        let Some(op) = combinational_op_name(m, node) else {
            break Some(node_ref_of(m, cur, fmt));
        };
        path.push(PathStep {
            node: cur,
            op: op.to_string(),
            width: node.width(),
        });
        let next = m
            .combinational_operands(node)
            .iter()
            .copied()
            .max_by_key(|&operand| {
                (
                    depth_memo.get(&operand).copied().unwrap_or(0),
                    std::cmp::Reverse(operand),
                )
            });
        match next {
            Some(n) => cur = n,
            None => break None,
        }
    };
    LongestPath {
        target,
        depth: path.len(),
        path,
        leaf,
    }
}

/// The same combinational depth as [`visit`], without collecting leaf support.
fn node_depth(m: &Module, n: NodeId, memo: &mut HashMap<NodeId, usize>) -> usize {
    if let Some(&d) = memo.get(&n) {
        return d;
    }
    memo.insert(n, 0);
    let depth = m.nodes.get(n as usize).map_or(0, |node| {
        let max_child = m
            .combinational_operands(node)
            .iter()
            .map(|&operand| node_depth(m, operand, memo))
            .max()
            .unwrap_or(0);
        max_child + usize::from(combinational_op_name(m, node).is_some())
    });
    memo.insert(n, depth);
    depth
}

/// Wrap a `longest_path` result vec in a [`DerivedAnalysis`] (the `query`-discriminated
/// document; the other eleven payload vecs empty).
fn longest_path_analysis(longest_path: Vec<LongestPath>) -> DerivedAnalysis {
    DerivedAnalysis {
        query: QUERY_LONGEST_PATH.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path,
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Compute the `node_reach` analysis for a single [`Module`]: per-node **transitive
/// combinational fan-out** — for each node, the boundary sinks (output ports + flop `D` cones) it
/// reaches. The forward-transitive complement to [`module_node_readers`].
///
/// `target = None` ⇒ one [`NodeReach`] per node in [`Module::nodes`](Module), ascending node-id
/// (= index) order. `target = Some("node:<id>")` ⇒ that one node's reach (a node that reaches no
/// boundary sink yields known-but-empty `reaches_*`, not an error); any other string, or an
/// out-of-range id, ⇒ no result (→ `-32602` at the MCP layer).
pub fn module_node_reach(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    node_reach_with(m, target)
}

/// Compute the `node_reach` analysis for the **top** module of a [`Design`]. Returns an empty
/// analysis when the named top module is absent. (Like the other gate-graph queries this operates
/// on the top module; the sinks are plain output-port names + flop ids, so — unlike
/// `node_drivers`/`node_readers` — no instance-leaf `fmt` closure is needed.)
pub fn design_node_reach(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return node_reach_analysis(Vec::new());
    };
    node_reach_with(top, target)
}

/// Shared driver for [`module_node_reach`] / [`design_node_reach`]: build the reader index by
/// transposing the operand relation (the **same** pass [`node_readers_with`] builds), then, per
/// requested node, walk its **forward closure** over that index and classify the boundary sinks it
/// reaches — output ports whose driver is in the closure ([`driver_of_port`] over [`Module::outputs`])
/// and flops whose `D` is in the closure ([`Module::flops`]). The register boundary is automatic: a
/// flop is not a [`Node::Gate`], so it adds no reader edge — the walk never crosses a flop `D` into
/// the next stage's `Q`. Pure: reads `m.nodes` / `m.outputs` / `m.drives` / `m.flops` only, no
/// IR/generator change.
fn node_reach_with(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let index = combinational_reader_index(m);

    let make = |id: usize, node: &Node| -> NodeReach {
        // Forward closure of `id` over the reader index (includes `id` itself, so a node that
        // directly drives an output / flop-D counts as reaching it).
        let mut seen: BTreeSet<u32> = BTreeSet::new();
        seen.insert(id as u32);
        let mut stack = vec![id as u32];
        while let Some(n) = stack.pop() {
            if let Some(readers) = index.get(&n) {
                for &r in readers {
                    if seen.insert(r) {
                        stack.push(r);
                    }
                }
            }
        }
        // Classify output and flop update sinks whose driver is in the closure.
        let mut reaches_outputs: BTreeSet<String> = BTreeSet::new();
        for p in &m.outputs {
            if let Some(d) = driver_of_port(m, p.id) {
                if seen.contains(&d) {
                    reaches_outputs.insert(p.name.clone());
                }
            }
        }
        let mut reaches_flops: BTreeSet<u32> = BTreeSet::new();
        for f in &m.flops {
            if f.update_inputs().any(|node| seen.contains(&node)) {
                reaches_flops.insert(f.id);
            }
        }
        let reaches_outputs: Vec<String> = reaches_outputs.into_iter().collect();
        let reaches_flops: Vec<u32> = reaches_flops.into_iter().collect();
        let fanout_targets = reaches_outputs.len() + reaches_flops.len();
        let op = match node {
            Node::Gate { op, .. } => Some(gate_op_str(op).to_string()),
            _ => None,
        };
        NodeReach {
            node: id as u32,
            kind: node_kind_str(node).to_string(),
            op,
            width: node.width(),
            reaches_outputs,
            reaches_flops,
            fanout_targets,
        }
    };

    let mut node_reach = Vec::new();
    match target {
        None => {
            for (id, node) in m.nodes.iter().enumerate() {
                node_reach.push(make(id, node));
            }
        }
        Some(t) => {
            // Only the `"node:<id>"` form is a valid target; anything else (or an out-of-range id)
            // ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t
                .strip_prefix("node:")
                .and_then(|r| r.parse::<usize>().ok())
            {
                if let Some(node) = m.nodes.get(id) {
                    node_reach.push(make(id, node));
                }
            }
        }
    }
    node_reach_analysis(node_reach)
}

/// Wrap a `node_reach` vec in a [`DerivedAnalysis`] (the `node_reach` query document; every other
/// result vec empty).
fn node_reach_analysis(node_reach: Vec<NodeReach>) -> DerivedAnalysis {
    DerivedAnalysis {
        query: QUERY_NODE_REACH.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach,
        reach_path: Vec::new(),
    }
}

/// Compute the `reach_path` analysis for a single [`Module`]: per-node one representative **longest
/// combinational fan-out path** — for each node, the ordered interior-`Gate` chain from it forward
/// to a boundary sink. The forward-transitive **witness** for [`module_node_reach`].
///
/// `target = None` ⇒ one [`ReachPath`] per node in [`Module::nodes`](Module), ascending node-id
/// (= index) order. `target = Some("node:<id>")` ⇒ that one node's path (a node that reaches no
/// boundary sink yields a known-but-empty path with `sink: None`, not an error); any other string,
/// or an out-of-range id, ⇒ no result (→ `-32602` at the MCP layer).
pub fn module_reach_path(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    reach_path_with(m, target)
}

/// Compute the `reach_path` analysis for the **top** module of a [`Design`]. Returns an empty
/// analysis when the named top module is absent. (Like [`design_node_reach`] this operates on the
/// top module; the sinks are plain output-port names + flop ids and `PathStep` carries node ids +
/// ops, so — unlike `node_drivers`/`node_readers` — no instance-leaf `fmt` closure is needed.)
pub fn design_reach_path(design: &Design, target: Option<&str>) -> DerivedAnalysis {
    let Some(top) = design.modules.iter().find(|m| m.name == design.top) else {
        return reach_path_analysis(Vec::new());
    };
    reach_path_with(top, target)
}

/// Shared driver for [`module_reach_path`] / [`design_reach_path`]: build the reader index by
/// transposing the operand relation (the **same** pass [`node_reach_with`] builds), then, per
/// requested node, build one [`ReachPath`] via [`build_reach_path`]. The per-gate forward-height
/// memo is shared across all nodes for the `None` (all-nodes) case. Pure: reads `m.nodes` /
/// `m.outputs` / `m.drives` / `m.flops` only, no IR/generator change.
fn reach_path_with(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let index = combinational_reader_index(m);
    // Sink-aware forward gate-height memo (shared across nodes; the gate reader-graph is a DAG, so
    // the recurrence terminates).
    let mut memo: HashMap<NodeId, usize> = HashMap::new();

    let mut reach_path = Vec::new();
    match target {
        None => {
            for id in 0..m.nodes.len() {
                reach_path.push(build_reach_path(m, id as NodeId, &index, &mut memo));
            }
        }
        Some(t) => {
            // Only the `"node:<id>"` form is a valid target; anything else (or an out-of-range id)
            // ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t
                .strip_prefix("node:")
                .and_then(|r| r.parse::<usize>().ok())
            {
                if id < m.nodes.len() {
                    reach_path.push(build_reach_path(m, id as NodeId, &index, &mut memo));
                }
            }
        }
    }
    reach_path_analysis(reach_path)
}

/// Build one [`ReachPath`] for start node `start`: greedily descend the forward (reader) graph from
/// `start`'s entry operation along the reader of maximum [`reach_height`] at
/// each step. Ties use the smallest reader ID. The path ends at a boundary sink.
///
/// A combinational start is its own entry when it reaches a sink. A leaf starts
/// at its deepest reader. A direct leaf-to-sink path has an empty `path` and a
/// named sink.
fn build_reach_path(
    m: &Module,
    start: NodeId,
    reader_index: &BTreeMap<u32, BTreeSet<u32>>,
    memo: &mut HashMap<NodeId, usize>,
) -> ReachPath {
    let is_operation = m
        .nodes
        .get(start as usize)
        .and_then(|node| combinational_op_name(m, node))
        .is_some();
    // Choose the first combinational operation on a path to a sink.
    let entry: Option<NodeId> = if is_operation {
        // The start operation belongs to the path when it reaches a sink.
        (reach_height(m, start, reader_index, memo) > 0).then_some(start)
    } else {
        // A leaf begins with its deepest reader. Ties use the smallest reader ID.
        reader_index
            .get(&start)
            .and_then(|rs| {
                rs.iter()
                    .copied()
                    .map(|r| (reach_height(m, r, reader_index, memo), r))
                    .filter(|&(h, _)| h > 0)
                    .max_by(|&(ha, ra), &(hb, rb)| ha.cmp(&hb).then_with(|| rb.cmp(&ra)))
            })
            .map(|(_, r)| r)
    };

    let Some(entry) = entry else {
        // `start` may still drive a sink directly (a leaf-to-output/flop
        // bind with no gate between); `pick_sink` is `None` when it reaches nothing.
        return ReachPath {
            node: start,
            depth: 0,
            path: Vec::new(),
            sink: pick_sink(m, start),
        };
    };

    // Greedy forward descent from the entry operation.
    let mut path: Vec<PathStep> = Vec::new();
    let mut cur = entry;
    let sink = loop {
        let h = reach_height(m, cur, reader_index, memo);
        let Some(node) = m.nodes.get(cur as usize) else {
            break pick_sink(m, cur);
        };
        let Some(op) = combinational_op_name(m, node) else {
            break pick_sink(m, cur);
        };
        path.push(PathStep {
            node: cur,
            op: op.to_string(),
            width: node.width(),
        });
        if h <= 1 {
            // The final operation drives a sink.
            break pick_sink(m, cur);
        }
        // Continue to the reader that realizes the remaining height (`h - 1`), ties →
        // smallest reader node id (a total order ⇒ unique + byte-stable). Such a reader exists
        // because `reach_height(cur) == h > 1` came from a reader continuation.
        let next = reader_index.get(&cur).and_then(|rs| {
            rs.iter()
                .copied()
                .filter(|&r| reach_height(m, r, reader_index, memo) == h - 1)
                .min()
        });
        match next {
            Some(r) => cur = r,
            None => break pick_sink(m, cur),
        }
    };

    ReachPath {
        node: start,
        depth: path.len(),
        path,
        sink,
    }
}

/// Number of steps on the longest path from operation `g` to a boundary sink,
/// including `g`. Zero means no sink is reachable. Each continuation decreases
/// the remaining height by one.
fn reach_height(
    m: &Module,
    g: NodeId,
    reader_index: &BTreeMap<u32, BTreeSet<u32>>,
    memo: &mut HashMap<NodeId, usize>,
) -> usize {
    if let Some(&h) = memo.get(&g) {
        return h;
    }
    // Guard against re-entrancy on a (well-formed-IR-impossible) cycle: a DAG never revisits `g`
    // mid-recursion, but seeding `0` keeps a malformed cyclic graph terminating + bounded.
    memo.insert(g, 0);
    let readers: Vec<u32> = reader_index
        .get(&g)
        .map(|rs| rs.iter().copied().collect())
        .unwrap_or_default();
    let mut cont = 0usize;
    for r in readers {
        cont = cont.max(reach_height(m, r, reader_index, memo));
    }
    let h = if cont > 0 {
        1 + cont
    } else if drives_sink(m, g) {
        1
    } else {
        0
    };
    memo.insert(g, h);
    h
}

/// Whether node `n` drives a **boundary sink** directly: it is the driver of some output port, or
/// it drives a flop's data or enable input. The forward-walk terminal predicate (the `node_reach` sink set,
/// node-side).
fn drives_sink(m: &Module, n: NodeId) -> bool {
    m.outputs.iter().any(|p| driver_of_port(m, p.id) == Some(n))
        || m.flops
            .iter()
            .any(|f| f.update_inputs().any(|node| node == n))
}

/// The single representative boundary **sink** node `n` drives, in the `output_support` /
/// `longest_path` target namespace (so it re-addresses a follow-up query): the
/// lexicographically-smallest output **port name** with driver `n`, else `"flop:<id>"` for the
/// smallest flop id with data or enable node `n`, else `None`. Used for both the terminal
/// gate and the direct-leaf case.
fn pick_sink(m: &Module, n: NodeId) -> Option<String> {
    if let Some(name) = m
        .outputs
        .iter()
        .filter(|p| driver_of_port(m, p.id) == Some(n))
        .map(|p| p.name.clone())
        .min()
    {
        return Some(name);
    }
    m.flops
        .iter()
        .filter(|f| f.update_inputs().any(|node| node == n))
        .map(|f| f.id)
        .min()
        .map(|id| format!("flop:{id}"))
}

/// Wrap a `reach_path` vec in a [`DerivedAnalysis`] (the `reach_path` query document; every other
/// result vec empty).
fn reach_path_analysis(reach_path: Vec<ReachPath>) -> DerivedAnalysis {
    DerivedAnalysis {
        query: QUERY_REACH_PATH.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path,
    }
}

/// The stable string name of an [`InstanceRole`].
fn instance_role_str(role: InstanceRole) -> &'static str {
    match role {
        InstanceRole::PlannedChild => "planned_child",
        InstanceRole::ParentCone => "parent_cone",
        InstanceRole::NoPortChild => "no_port_child",
    }
}

/// The stable string kind of a [`Node`] (mirrors the seven variants).
fn node_kind_str(node: &Node) -> &'static str {
    match node {
        Node::PrimaryInput { .. } => "primary_input",
        Node::Constant { .. } => "constant",
        Node::FlopQ { .. } => "flop_q",
        Node::MemRead { .. } => "mem_read",
        Node::FsmOut { .. } => "fsm_out",
        Node::InstanceOutput { .. } => "instance_output",
        Node::Gate { .. } => "gate",
    }
}

/// The stable string name of a [`GateOp`] (base op name only; the parameterized
/// variants' params are a documented future extension).
fn combinational_op_name(m: &Module, node: &Node) -> Option<&'static str> {
    match node {
        Node::Gate { op, .. } => Some(gate_op_str(op)),
        Node::MemRead { .. } if !m.combinational_operands(node).is_empty() => Some("async_read"),
        _ => None,
    }
}

fn gate_op_str(op: &GateOp) -> &'static str {
    match op {
        GateOp::And => "and",
        GateOp::Or => "or",
        GateOp::Xor => "xor",
        GateOp::Not => "not",
        GateOp::Add => "add",
        GateOp::Sub => "sub",
        GateOp::Mul => "mul",
        GateOp::Eq => "eq",
        GateOp::Neq => "neq",
        GateOp::Lt => "lt",
        GateOp::Gt => "gt",
        GateOp::Le => "le",
        GateOp::Ge => "ge",
        GateOp::Mux => "mux",
        GateOp::CaseMux => "case_mux",
        GateOp::CasezMux => "casez_mux",
        GateOp::ForFold { .. } => "for_fold",
        GateOp::Slice { .. } => "slice",
        GateOp::Concat => "concat",
        GateOp::RedAnd => "red_and",
        GateOp::RedOr => "red_or",
        GateOp::RedXor => "red_xor",
        GateOp::Shl => "shl",
        GateOp::Shr => "shr",
        GateOp::Signed(op) => op.name(),
        GateOp::Guarded(op) => op.name(),
        GateOp::Power(exponent) => exponent.name(),
        GateOp::Logic(op) => op.name(),
        GateOp::BitQuery(op) => op.name(),
    }
}

/// Build a [`NodeRef`] for operand node `id`: its kind plus a resolved handle. A
/// defensive out-of-bounds id (a well-formed IR never has one, but the read-mostly
/// surface must not panic) resolves to a `"node:<id>"` ref of kind `"node"`.
fn node_ref_of(m: &Module, id: NodeId, fmt: &dyn Fn(InstanceId, PortId) -> String) -> NodeRef {
    let (kind, name) = match m.nodes.get(id as usize) {
        Some(node @ Node::PrimaryInput { port, .. }) => {
            (node_kind_str(node), input_port_name(m, *port))
        }
        Some(node @ Node::FlopQ { flop, .. }) => (node_kind_str(node), format!("flop:{flop}")),
        Some(node @ Node::MemRead { mem, read_port, .. }) => {
            let name = if *read_port == 0 {
                format!("mem:{mem}")
            } else {
                format!("mem:{mem}.{read_port}")
            };
            (node_kind_str(node), name)
        }
        Some(node @ Node::FsmOut { fsm, .. }) => (node_kind_str(node), format!("fsm:{fsm}")),
        Some(node @ Node::InstanceOutput { instance, port, .. }) => {
            (node_kind_str(node), fmt(*instance, *port))
        }
        // A constant / interior gate has no external handle ⇒ address it by node id.
        Some(node @ (Node::Constant { .. } | Node::Gate { .. })) => {
            (node_kind_str(node), format!("node:{id}"))
        }
        None => ("node", format!("node:{id}")),
    };
    NodeRef {
        node: id,
        kind: kind.to_string(),
        name,
    }
}

/// Build one [`ModuleReachability`] for `m`. `depth` is `Some(d)` (the BFS
/// distance from the top) when the module is reachable, `None` when it is not;
/// `reachable` is `depth.is_some()`.
fn reachability_of(m: &Module, depth: Option<usize>) -> ModuleReachability {
    ModuleReachability {
        module: m.name.clone(),
        reachable: depth.is_some(),
        depth,
        instantiates: distinct_instantiated(m),
        instance_count: m.instances.len(),
    }
}

/// The distinct child module names a module directly instantiates (sorted,
/// deduplicated) — its local out-edges in the instance graph. Includes both
/// `PlannedChild` and `ParentCone` helper instances (both are real edges).
fn distinct_instantiated(m: &Module) -> Vec<String> {
    m.instances
        .iter()
        .map(|i| i.module.clone())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

/// Shared driver for [`module_flop_provenance`] / [`design_flop_provenance`]:
/// project `m.flops` (ascending id) into [`FlopProvenance`]s, honouring the
/// requested `target`.
fn flop_provenance_with(m: &Module, target: Option<&str>) -> DerivedAnalysis {
    let mut flops: Vec<&Flop> = m.flops.iter().collect();
    flops.sort_by_key(|f| f.id); // deterministic, independent of vec order

    let mut flop_provenance = Vec::new();
    match target {
        None => flop_provenance.extend(flops.iter().map(|f| flop_provenance_of(f))),
        Some(t) => {
            // Only the `"flop:<id>"` form is a valid target here; anything else
            // (or an out-of-range id) ⇒ no result ⇒ `-32602` at the MCP layer.
            if let Some(id) = t.strip_prefix("flop:").and_then(|r| r.parse::<u32>().ok()) {
                if let Some(f) = flops.iter().find(|f| f.id == id) {
                    flop_provenance.push(flop_provenance_of(f));
                }
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_FLOP_RESET_PROVENANCE.to_string(),
        results: Vec::new(),
        reach_results: Vec::new(),
        flop_provenance,
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Project one [`Flop`] into its [`FlopProvenance`] (enums → stable strings).
fn flop_provenance_of(f: &Flop) -> FlopProvenance {
    let reset_kind = match f.reset_kind {
        ResetKind::None => "none",
        ResetKind::Sync => "sync",
        ResetKind::Async => "async",
    };
    let default_behavior = match f.kind {
        FlopKind::ZeroDefault => "zero",
        FlopKind::QFeedback => "hold",
    };
    let (mux_kind, mux_arms) = match &f.mux {
        FlopMux::None => ("none", 0),
        FlopMux::OneHot(arms) => ("one_hot", arms.len()),
        FlopMux::Encoded { data, .. } => ("encoded", data.len()),
    };
    FlopProvenance {
        flop: f.id,
        width: f.width,
        has_reset: f.reset_kind != ResetKind::None,
        reset_kind: reset_kind.to_string(),
        reset_value: f.reset_val.to_string(),
        default_behavior: default_behavior.to_string(),
        mux_kind: mux_kind.to_string(),
        mux_arms,
        has_d: f.d.is_some(),
        enable_node: f.enable,
    }
}

/// Shared driver: resolve the requested target(s) within `m` and build a cone
/// for each, formatting instance-output leaves through `fmt`.
fn support_cones_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    let mut results = Vec::new();
    match target {
        None => {
            // One cone per output port, in declaration order (deterministic).
            for p in &m.outputs {
                let root = driver_of_port(m, p.id);
                results.push(build_cone(m, p.name.clone(), root, fmt));
            }
        }
        Some(t) => {
            // An explicit, resolvable target yields exactly one cone; an
            // unresolvable target yields none (→ `-32602` at the MCP layer).
            if let Some((canonical, roots)) = resolve_target(m, t) {
                results.push(build_cone(m, canonical, roots.into_iter().flatten(), fmt));
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_OUTPUT_SUPPORT.to_string(),
        results,
        reach_results: Vec::new(),
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// The fan-out reach accumulated for one source: the outputs and flop `D`-cones
/// it lands in. Sorted on emission (`BTreeSet`) ⇒ deterministic bytes.
#[derive(Default)]
struct ReachAccum {
    outputs: BTreeSet<String>,
    flops: BTreeSet<u32>,
}

/// Shared driver for [`module_input_reach`] / [`design_input_reach`]: invert
/// the support relation and emit a [`ReachResult`] per requested source.
///
/// The reach of a source is **defined** as the transpose of the support cones:
/// a source `X` reaches target `T` iff `T`'s [`SupportCone`] lists `X`. So we
/// build every target's cone with the **same** machinery `output_support` uses
/// (no second walker, no re-derived boundary rules) and bucket each target
/// under the sources it depends on. Cost is `O(targets × cone)`, bounded by
/// module size — acceptable for a read-only analysis (a shared reverse-index is
/// a noted future optimization, not first-cut).
fn input_reach_with(
    m: &Module,
    target: Option<&str>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> DerivedAnalysis {
    // 1. Invert: each output / flop-D cone's support feeds the reach of its
    //    sources. Keyed by source string; values accumulate in sorted sets.
    let mut reach: HashMap<String, ReachAccum> = HashMap::new();
    for p in &m.outputs {
        let cone = build_cone(m, p.name.clone(), driver_of_port(m, p.id), fmt);
        for src in cone_support_keys(&cone) {
            reach.entry(src).or_default().outputs.insert(p.name.clone());
        }
    }
    for f in &m.flops {
        let cone = build_cone(m, format!("flop:{}", f.id), f.update_inputs(), fmt);
        for src in cone_support_keys(&cone) {
            reach.entry(src).or_default().flops.insert(f.id);
        }
    }

    // 2. The canonical, deterministic source universe (so an explicit target is
    //    resolvable iff it is a real source, and `None` is complete).
    let universe = source_universe(m, fmt);

    // 3. Emit. `None` ⇒ one result per source (incl. sources that reach
    //    nothing). An explicit, resolvable source ⇒ exactly one result; an
    //    unresolvable one ⇒ none (→ `-32602` at the MCP layer), exactly mirroring
    //    the `output_support` "unknown target vs known-but-empty" contract.
    let mut reach_results = Vec::new();
    match target {
        None => {
            for src in &universe {
                reach_results.push(make_reach_result(src, reach.get(src)));
            }
        }
        Some(t) => {
            if universe.iter().any(|s| s == t) {
                reach_results.push(make_reach_result(t, reach.get(t)));
            }
        }
    }
    DerivedAnalysis {
        query: QUERY_INPUT_REACH.to_string(),
        results: Vec::new(),
        reach_results,
        flop_provenance: Vec::new(),
        module_reachability: Vec::new(),
        flop_dependencies: Vec::new(),
        memory_provenance: Vec::new(),
        fsm_provenance: Vec::new(),
        node_drivers: Vec::new(),
        node_readers: Vec::new(),
        instance_provenance: Vec::new(),
        instance_input_bindings: Vec::new(),
        longest_path: Vec::new(),
        node_reach: Vec::new(),
        reach_path: Vec::new(),
    }
}

/// Every reach **source** named in a cone's support: input port names, flop
/// `Q`s as `"flop:<id>"`, and child-instance outputs verbatim. (A flop in a
/// cone's `support_flops` is the flop's `Q` — so as a reach source it is keyed
/// `"flop:<id>"`, the same boundary the `output_support` D-cone target uses,
/// with the direction set by the query kind.)
fn cone_support_keys(cone: &SupportCone) -> Vec<String> {
    let mut keys = Vec::with_capacity(
        cone.support_inputs.len() + cone.support_flops.len() + cone.support_instance_outputs.len(),
    );
    keys.extend(cone.support_inputs.iter().cloned());
    keys.extend(cone.support_flops.iter().map(|f| format!("flop:{f}")));
    keys.extend(cone.support_instance_outputs.iter().cloned());
    keys
}

/// The canonical, deterministic source universe of a module: every declared
/// input port (declaration order), then every flop `Q` as `"flop:<id>"`
/// (ascending id), then every child-instance output present in the IR (sorted
/// resolved name). Declared control ports (`clk`/`rst_n`) appear too and simply
/// show empty combinational reach — the honest dual of `output_support`'s
/// "one cone per declared output, even undriven".
fn source_universe(m: &Module, fmt: &dyn Fn(InstanceId, PortId) -> String) -> Vec<String> {
    let mut universe: Vec<String> = m.inputs.iter().map(|p| p.name.clone()).collect();
    let mut flop_ids: Vec<u32> = m.flops.iter().map(|f| f.id).collect();
    flop_ids.sort_unstable();
    universe.extend(flop_ids.into_iter().map(|id| format!("flop:{id}")));
    let mut insts: BTreeSet<String> = BTreeSet::new();
    for node in &m.nodes {
        if let Node::InstanceOutput { instance, port, .. } = node {
            insts.insert(fmt(*instance, *port));
        }
    }
    universe.extend(insts);
    universe
}

/// Build one [`ReachResult`] for `src` from its accumulated reach (or empty).
fn make_reach_result(src: &str, accum: Option<&ReachAccum>) -> ReachResult {
    let (reaches_outputs, reaches_flops): (Vec<String>, Vec<u32>) = match accum {
        Some(a) => (
            a.outputs.iter().cloned().collect(),
            a.flops.iter().copied().collect(),
        ),
        None => (Vec::new(), Vec::new()),
    };
    let fanout_targets = reaches_outputs.len() + reaches_flops.len();
    ReachResult {
        target: src.to_string(),
        reaches_outputs,
        reaches_flops,
        fanout_targets,
    }
}

/// The node driving output port `port`, if the module drives it.
fn driver_of_port(m: &Module, port: PortId) -> Option<NodeId> {
    m.drives
        .iter()
        .find(|(pid, _)| *pid == port)
        .map(|(_, n)| *n)
}

/// Resolve a target string to its canonical name and driving nodes.
/// * `"flop:<id>"` ⇒ that flop's data and optional enable, if the id exists.
/// * an output **port name** ⇒ its driving node (which may be absent).
///
/// Returns `None` only when the target is genuinely unknown (an unrecognised
/// name, or a `"flop:<id>"` whose id has no flop), so the caller can tell
/// "unknown target" from "known target, empty cone".
fn resolve_target(m: &Module, target: &str) -> Option<(String, [Option<NodeId>; 2])> {
    if let Some(rest) = target.strip_prefix("flop:") {
        let id: u32 = rest.parse().ok()?;
        let flop = m.flops.iter().find(|f| f.id == id)?;
        return Some((format!("flop:{id}"), [flop.d, flop.enable]));
    }
    let p = m.outputs.iter().find(|p| p.name == target)?;
    Some((p.name.clone(), [driver_of_port(m, p.id), None]))
}

/// Build one [`SupportCone`] for `target` by visiting each of its drivers.
fn build_cone(
    m: &Module,
    target: String,
    roots: impl IntoIterator<Item = NodeId>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> SupportCone {
    let mut inputs: BTreeSet<String> = BTreeSet::new();
    let mut flops: BTreeSet<u32> = BTreeSet::new();
    let mut insts: BTreeSet<String> = BTreeSet::new();
    let mut visited: BTreeSet<NodeId> = BTreeSet::new();
    let mut depth_memo: HashMap<NodeId, usize> = HashMap::new();
    let cone_depth = roots
        .into_iter()
        .map(|root| {
            visit(
                m,
                root,
                &mut inputs,
                &mut flops,
                &mut insts,
                &mut visited,
                &mut depth_memo,
                fmt,
            )
        })
        .max()
        .unwrap_or(0);
    SupportCone {
        target,
        support_inputs: inputs.into_iter().collect(),
        support_flops: flops.into_iter().collect(),
        support_instance_outputs: insts.into_iter().collect(),
        cone_nodes: visited.len(),
        cone_depth,
    }
}

/// Memoized post-order fan-in DFS. Returns the combinational depth of
/// node `n`; collects support leaves and the visited-node set as a side
/// effect. Memoization (`depth_memo`) makes a shared DAG node cost O(1) on
/// revisit, and leaf inserts are idempotent (`BTreeSet`), so the result is
/// independent of traversal order.
#[allow(clippy::too_many_arguments)]
fn visit(
    m: &Module,
    n: NodeId,
    inputs: &mut BTreeSet<String>,
    flops: &mut BTreeSet<u32>,
    insts: &mut BTreeSet<String>,
    visited: &mut BTreeSet<NodeId>,
    depth_memo: &mut HashMap<NodeId, usize>,
    fmt: &dyn Fn(InstanceId, PortId) -> String,
) -> usize {
    if let Some(&d) = depth_memo.get(&n) {
        return d;
    }
    if !visited.insert(n) {
        return 0;
    }
    // Defensive: a well-formed IR never references a missing node, but the
    // read-mostly introspection surface must not panic on a malformed one.
    let depth = match m.nodes.get(n as usize) {
        None => 0,
        Some(Node::PrimaryInput { port, .. }) => {
            inputs.insert(input_port_name(m, *port));
            0
        }
        // A constant is a leaf but depends on nothing — not a support source.
        Some(Node::Constant { .. }) => 0,
        // Register boundary: record the flop, stop (clock edge breaks the path).
        Some(Node::FlopQ { flop, .. }) => {
            flops.insert(*flop);
            0
        }
        Some(Node::FsmOut { .. }) => 0,
        // Instance boundary: record the child output, do not recurse.
        Some(Node::InstanceOutput { instance, port, .. }) => {
            insts.insert(fmt(*instance, *port));
            0
        }
        Some(node @ (Node::Gate { .. } | Node::MemRead { .. })) => {
            let max_child = m
                .combinational_operands(node)
                .iter()
                .map(|&operand| visit(m, operand, inputs, flops, insts, visited, depth_memo, fmt))
                .max()
                .unwrap_or(0);
            max_child + usize::from(combinational_op_name(m, node).is_some())
        }
    };
    depth_memo.insert(n, depth);
    depth
}

/// The declared name of input `port`, or a `port#<id>` fallback if absent.
fn input_port_name(m: &Module, port: PortId) -> String {
    m.inputs
        .iter()
        .find(|p| p.id == port)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| format!("port#{port}"))
}

/// The declared name of instance `inst`, or an `inst<id>` fallback.
fn instance_name(m: &Module, inst: InstanceId) -> String {
    m.instances
        .iter()
        .find(|i| i.id == inst)
        .map(|i| i.name.clone())
        .unwrap_or_else(|| format!("inst{inst}"))
}

/// Module-only instance-output leaf: `"<instance>.port<id>"` (no child def to
/// resolve the port name against).
fn format_instance_leaf_module(m: &Module, inst: InstanceId, port: PortId) -> String {
    format!("{}.port{}", instance_name(m, inst), port)
}

/// Design instance-output leaf: `"<instance>.<child-output-port-name>"`,
/// resolved via the design's module table; falls back to `"<instance>.port<id>"`
/// when the child def or port is not found.
fn format_instance_leaf_design(
    design: &Design,
    parent: &Module,
    inst: InstanceId,
    port: PortId,
) -> String {
    let name = instance_name(parent, inst);
    if let Some(i) = parent.instances.iter().find(|i| i.id == inst) {
        if let Some(child) = design.modules.iter().find(|c| c.name == i.module) {
            if let Some(p) = child.outputs.iter().find(|p| p.id == port) {
                return format!("{name}.{}", p.name);
            }
        }
    }
    format!("{name}.port{port}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::types::{
        Direction, Flop, FlopKind, FlopMux, Instance, InstanceRole, MuxArm, ResetKind,
    };
    use crate::ir::{Design, Module, Node, Port};

    fn port(id: u32, name: &str, width: u32, dir: Direction) -> Port {
        Port {
            id,
            name: name.into(),
            width,
            dir,
        }
    }

    /// `y = (a & b) | c`. Exact combinational support + counts + depth.
    #[test]
    fn combinational_support_cone_is_exact() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c
        m.drives.push((3, 4)); // output port 3 (y) <- node 4

        let analysis = module_support_cones(&m, Some("y"));
        assert_eq!(analysis.query, QUERY_OUTPUT_SUPPORT);
        assert_eq!(analysis.results.len(), 1);
        let cone = &analysis.results[0];
        assert_eq!(cone.target, "y");
        assert_eq!(cone.support_inputs, vec!["a", "b", "c"]); // sorted
        assert!(cone.support_flops.is_empty());
        assert!(cone.support_instance_outputs.is_empty());
        assert_eq!(cone.cone_nodes, 5); // a,b,c,and,or
        assert_eq!(cone.cone_depth, 2); // or -> and -> input
    }

    /// A `FlopQ` is a register-boundary support leaf: it is recorded in
    /// `support_flops` and the walk does NOT cross it, so an input that only
    /// feeds the flop's D side is absent from the output's cone — but is
    /// present in the `"flop:<id>"` cone.
    #[test]
    fn flop_q_is_a_boundary_leaf_not_recursed_through() {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 8, Direction::In)); // feeds output directly
        m.inputs.push(port(3, "b", 8, Direction::In)); // feeds the flop D only
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 1 = b (D side)
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 2 = Q of flop 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 2], // a ^ Q
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(1), // D = b
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((4, 3)); // y <- a ^ Q

        // Output cone: stops at the flop; `b` (D-only) is absent.
        let out = module_support_cones(&m, Some("y"));
        let cone = &out.results[0];
        assert_eq!(cone.support_inputs, vec!["a"]);
        assert_eq!(cone.support_flops, vec![0]);
        assert_eq!(cone.cone_nodes, 3); // a, Q, xor
        assert_eq!(cone.cone_depth, 1);

        // Flop D cone: the combinational cone feeding the flop's D = just `b`.
        let dcone = module_support_cones(&m, Some("flop:0"));
        assert_eq!(dcone.results.len(), 1);
        let d = &dcone.results[0];
        assert_eq!(d.target, "flop:0");
        assert_eq!(d.support_inputs, vec!["b"]);
        assert!(d.support_flops.is_empty());
        assert_eq!(d.cone_nodes, 1);
        assert_eq!(d.cone_depth, 0); // D is directly a primary input
    }

    /// A `Constant` operand is counted in `cone_nodes` but is not a support
    /// source.
    #[test]
    fn constant_is_counted_but_not_a_support_source() {
        let mut m = Module {
            name: "k".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0xFF,
        }); // 1 = const
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = a & 0xFF
        m.drives.push((1, 2));

        let cone = &module_support_cones(&m, Some("y")).results[0];
        assert_eq!(cone.support_inputs, vec!["a"]);
        assert_eq!(cone.cone_nodes, 3); // a, const, and
        assert_eq!(cone.cone_depth, 1);
    }

    /// `MemRead`/`FsmOut` are opaque registered leaves: they terminate the
    /// cone (counted, recorded in no support list — the documented boundary).
    #[test]
    fn opaque_mem_read_terminates_the_cone() {
        let mut m = Module {
            name: "mem".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::MemRead {
            mem: 0,
            read_port: 0,
            width: 8,
        }); // 1 = opaque mem read
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = a ^ memread
        m.drives.push((1, 2));

        let cone = &module_support_cones(&m, Some("y")).results[0];
        assert_eq!(cone.support_inputs, vec!["a"]);
        assert!(cone.support_flops.is_empty());
        assert!(cone.support_instance_outputs.is_empty());
        assert_eq!(cone.cone_nodes, 3); // a, memread, xor (memread counted)
    }

    /// `target = None` ⇒ one cone per output, in declaration order.
    #[test]
    fn absent_target_yields_one_cone_per_output() {
        let mut m = Module {
            name: "two".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.outputs.push(port(2, "y0", 8, Direction::Out));
        m.outputs.push(port(3, "y1", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.drives.push((2, 0)); // y0 <- a
        m.drives.push((3, 1)); // y1 <- b

        let analysis = module_support_cones(&m, None);
        assert_eq!(analysis.results.len(), 2);
        assert_eq!(analysis.results[0].target, "y0");
        assert_eq!(analysis.results[0].support_inputs, vec!["a"]);
        assert_eq!(analysis.results[1].target, "y1");
        assert_eq!(analysis.results[1].support_inputs, vec!["b"]);
    }

    /// An unknown target (or an out-of-range `flop:<id>`) resolves to no cone;
    /// a *known* target with an empty cone still yields one cone.
    #[test]
    fn unknown_target_yields_no_cone() {
        let mut m = Module {
            name: "u".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((1, 0));

        assert!(module_support_cones(&m, Some("nope")).results.is_empty());
        assert!(module_support_cones(&m, Some("flop:0")).results.is_empty());
        // Known output, but undriven ⇒ one (empty) cone, not zero.
        let mut undriven = m.clone();
        undriven.drives.clear();
        let r = module_support_cones(&undriven, Some("y"));
        assert_eq!(r.results.len(), 1);
        assert!(r.results[0].support_inputs.is_empty());
        assert_eq!(r.results[0].cone_nodes, 0);
        assert_eq!(r.results[0].cone_depth, 0);
    }

    /// A design's child-instance output is a named support leaf: the cone
    /// stops at the instance boundary and resolves `"<instance>.<port-name>"`.
    #[test]
    fn design_resolves_child_instance_output_port_name() {
        // Child: out port "o" driven by input "a".
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In));
        child.outputs.push(port(1, "o", 8, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        child.drives.push((1, 0));

        // Top: instantiates child as "u0"; top output "y" <- u0.o ^ top input p.
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "p", 8, Direction::In));
        top.outputs.push(port(1, "y", 8, Direction::Out));
        top.instances.push(Instance {
            id: 0,
            name: "u0".into(),
            module: "child".into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![(0, 0)], // child port 0 <- top node 0 (set below)
            param_bindings: vec![],
        });
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = p
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1, // child's output port id ("o")
            width: 8,
        }); // 1 = u0.o
        top.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = p ^ u0.o
        top.drives.push((1, 2));

        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let cone = &design_support_cones(&design, Some("y")).results[0];
        assert_eq!(cone.support_inputs, vec!["p"]);
        assert_eq!(cone.support_instance_outputs, vec!["u0.o"]); // resolved name
        assert!(cone.support_flops.is_empty());
        assert_eq!(cone.cone_nodes, 3); // p, u0.o, xor
        assert_eq!(cone.cone_depth, 1);
    }

    /// The analysis is byte-stable: identical inputs ⇒ identical JSON, and the
    /// support vectors are sorted.
    #[test]
    fn analysis_is_deterministic_and_sorted() {
        let mut m = Module {
            name: "det".into(),
            ..Module::default()
        };
        // Inputs deliberately declared out of alphabetical order.
        m.inputs.push(port(0, "zebra", 8, Direction::In));
        m.inputs.push(port(1, "alpha", 8, Direction::In));
        m.inputs.push(port(2, "mike", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 1, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.drives.push((3, 3));

        let a = module_support_cones(&m, None);
        let b = module_support_cones(&m, None);
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        assert_eq!(a.results[0].support_inputs, vec!["alpha", "mike", "zebra"]);
    }

    /// Shared DAG nodes are counted once (memoization), and a re-converging
    /// fan-in does not double-count or change depth.
    #[test]
    fn shared_fanin_is_counted_once() {
        let mut m = Module {
            name: "share".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1 = ~a
            // y = (~a) ^ (~a): both operands share node 1.
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![1, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2
        m.drives.push((1, 2));

        let cone = &module_support_cones(&m, Some("y")).results[0];
        assert_eq!(cone.support_inputs, vec!["a"]);
        assert_eq!(cone.cone_nodes, 3); // a, ~a, xor — node 1 counted once
        assert_eq!(cone.cone_depth, 2); // xor -> not -> input
    }

    /// `y = (a & b) | c`. `input_reach` is the exact transpose of
    /// `output_support`: each input reaches `y`, and `X ∈ support(Y) ⇔ Y ∈
    /// reach(X)`.
    #[test]
    fn input_reach_is_the_transpose_of_output_support() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c
        m.drives.push((3, 4));

        // Each input reaches exactly `y`, no flop.
        for name in ["a", "b", "c"] {
            let r = module_input_reach(&m, Some(name));
            assert_eq!(r.query, QUERY_INPUT_REACH);
            assert!(r.results.is_empty()); // input_reach populates reach_results, not results
            assert_eq!(r.reach_results.len(), 1);
            let rr = &r.reach_results[0];
            assert_eq!(rr.target, name);
            assert_eq!(rr.reaches_outputs, vec!["y"]);
            assert!(rr.reaches_flops.is_empty());
            assert_eq!(rr.fanout_targets, 1);
        }

        // Transpose property over the support cone of `y`.
        let support = module_support_cones(&m, Some("y")).results[0]
            .support_inputs
            .clone();
        for name in ["a", "b", "c"] {
            let reaches_y = module_input_reach(&m, Some(name)).reach_results[0]
                .reaches_outputs
                .contains(&"y".to_string());
            assert_eq!(support.contains(&name.to_string()), reaches_y);
        }
    }

    /// A flop `Q` as a reach source fans out to the outputs it drives; an input
    /// that only feeds a flop `D` reaches that flop (not the output past it).
    /// The exact dual of `flop_q_is_a_boundary_leaf_not_recursed_through`.
    #[test]
    fn flop_q_source_and_flop_d_side_source_are_duals() {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 8, Direction::In)); // feeds output directly
        m.inputs.push(port(3, "b", 8, Direction::In)); // feeds the flop D only
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 1 = b (D side)
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 2 = Q of flop 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 2], // a ^ Q
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(1), // D = b
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((4, 3)); // y <- a ^ Q

        // `a` reaches `y` only.
        let a = &module_input_reach(&m, Some("a")).reach_results[0];
        assert_eq!(a.reaches_outputs, vec!["y"]);
        assert!(a.reaches_flops.is_empty());
        assert_eq!(a.fanout_targets, 1);

        // `flop:0` is the Q as a source: it reaches `y`, no flop D-cone.
        let q = &module_input_reach(&m, Some("flop:0")).reach_results[0];
        assert_eq!(q.target, "flop:0");
        assert_eq!(q.reaches_outputs, vec!["y"]);
        assert!(q.reaches_flops.is_empty());
        assert_eq!(q.fanout_targets, 1);

        // `b` feeds the flop D only: it reaches flop 0, not `y` (the cone stops
        // at the register boundary).
        let b = &module_input_reach(&m, Some("b")).reach_results[0];
        assert!(b.reaches_outputs.is_empty());
        assert_eq!(b.reaches_flops, vec![0]);
        assert_eq!(b.fanout_targets, 1);

        // `target = None` ⇒ one result per source, in canonical order, and the
        // control ports (clk/rst_n) show empty combinational reach.
        let all = module_input_reach(&m, None);
        let targets: Vec<&str> = all
            .reach_results
            .iter()
            .map(|r| r.target.as_str())
            .collect();
        assert_eq!(targets, vec!["clk", "rst_n", "a", "b", "flop:0"]);
        let clk = &all.reach_results[0];
        assert_eq!(clk.target, "clk");
        assert!(clk.reaches_outputs.is_empty() && clk.reaches_flops.is_empty());
        assert_eq!(clk.fanout_targets, 0);
    }

    /// An unknown reach source (or an out-of-range `flop:<id>`) yields no
    /// result (→ `-32602` at the MCP layer); a *known* source that reaches
    /// nothing still yields exactly one (empty) result.
    #[test]
    fn unknown_reach_source_yields_no_result() {
        let mut m = Module {
            name: "u".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((1, 0));

        assert!(module_input_reach(&m, Some("nope"))
            .reach_results
            .is_empty());
        assert!(module_input_reach(&m, Some("flop:0"))
            .reach_results
            .is_empty()); // no flop 0
        let a = module_input_reach(&m, Some("a"));
        assert_eq!(a.reach_results.len(), 1);
        assert_eq!(a.reach_results[0].reaches_outputs, vec!["y"]);
    }

    /// In a design, a child-instance output is a first-class reach **source**:
    /// the dual of `design_resolves_child_instance_output_port_name`.
    #[test]
    fn design_instance_output_is_a_reach_source() {
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In));
        child.outputs.push(port(1, "o", 8, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        child.drives.push((1, 0));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "p", 8, Direction::In));
        top.outputs.push(port(1, "y", 8, Direction::Out));
        top.instances.push(Instance {
            id: 0,
            name: "u0".into(),
            module: "child".into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![(0, 0)],
            param_bindings: vec![],
        });
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = p
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 8,
        }); // 1 = u0.o
        top.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = p ^ u0.o
        top.drives.push((1, 2));

        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };

        let io = design_input_reach(&design, Some("u0.o"));
        assert_eq!(io.reach_results.len(), 1);
        assert_eq!(io.reach_results[0].target, "u0.o");
        assert_eq!(io.reach_results[0].reaches_outputs, vec!["y"]);
        assert_eq!(
            design_input_reach(&design, Some("p")).reach_results[0].reaches_outputs,
            vec!["y"]
        );
        // `None` enumerates the input then the instance output.
        let all = design_input_reach(&design, None);
        let targets: Vec<&str> = all
            .reach_results
            .iter()
            .map(|r| r.target.as_str())
            .collect();
        assert_eq!(targets, vec!["p", "u0.o"]);
    }

    /// `input_reach` is byte-stable and its reach vectors are sorted.
    #[test]
    fn input_reach_is_deterministic_and_sorted() {
        let mut m = Module {
            name: "det".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        // Outputs deliberately declared out of alphabetical order; `a` drives both.
        m.outputs.push(port(1, "zebra", 8, Direction::Out));
        m.outputs.push(port(2, "alpha", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.drives.push((1, 0)); // zebra <- a
        m.drives.push((2, 0)); // alpha <- a

        let rr = &module_input_reach(&m, Some("a")).reach_results[0];
        assert_eq!(rr.reaches_outputs, vec!["alpha", "zebra"]); // sorted
        assert_eq!(rr.fanout_targets, 2);

        let a = module_input_reach(&m, None);
        let b = module_input_reach(&m, None);
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    /// The byte-identical guarantee: an `output_support` analysis serializes
    /// **without** a `reach_results` key (`skip_serializing_if`), so existing
    /// `output_support` documents are unchanged; an `input_reach` analysis
    /// carries `reach_results` and an empty `results: []`.
    #[test]
    fn output_support_document_omits_reach_results_key() {
        let mut m = Module {
            name: "k".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((1, 0));

        let support = serde_json::to_value(module_support_cones(&m, None)).unwrap();
        assert!(support.as_object().unwrap().get("reach_results").is_none());

        let reach = serde_json::to_value(module_input_reach(&m, None)).unwrap();
        assert!(reach.as_object().unwrap().contains_key("reach_results"));
        assert_eq!(reach["results"].as_array().unwrap().len(), 0);
    }

    /// `flop_reset_provenance` projects each flop's fields exactly, maps every
    /// enum to its stable string, and emits flops in ascending id order.
    #[test]
    fn flop_provenance_projects_each_flop_field() {
        let mut m = Module {
            name: "fp".into(),
            ..Module::default()
        };
        // flop 1 pushed before flop 0 to prove ascending-id ordering.
        m.flops.push(Flop {
            id: 1,
            width: 4,
            d: None, // ⇒ has_d false
            q: 0,
            reset_val: 0,
            reset_kind: ResetKind::None,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(0),
            q: 1,
            reset_val: 5,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::OneHot(vec![MuxArm { data: 0, sel: 1 }, MuxArm { data: 0, sel: 1 }]),
        });

        let a = module_flop_provenance(&m, None);
        assert_eq!(a.query, QUERY_FLOP_RESET_PROVENANCE);
        assert!(a.results.is_empty() && a.reach_results.is_empty());
        assert_eq!(a.flop_provenance.len(), 2);

        let f0 = &a.flop_provenance[0]; // ascending id ⇒ flop 0 first
        assert_eq!(f0.flop, 0);
        assert_eq!(f0.width, 8);
        assert!(f0.has_reset);
        assert_eq!(f0.reset_kind, "async");
        assert_eq!(f0.reset_value, "5");
        assert_eq!(f0.default_behavior, "zero");
        assert_eq!(f0.mux_kind, "one_hot");
        assert_eq!(f0.mux_arms, 2);
        assert!(f0.has_d);

        let f1 = &a.flop_provenance[1];
        assert_eq!(f1.flop, 1);
        assert!(!f1.has_reset);
        assert_eq!(f1.reset_kind, "none");
        assert_eq!(f1.default_behavior, "hold"); // QFeedback
        assert_eq!(f1.mux_kind, "none");
        assert_eq!(f1.mux_arms, 0);
        assert!(!f1.has_d);
    }

    /// `target = "flop:<id>"` addresses one flop; an unknown target (bad id or
    /// non-flop string) yields no result (→ `-32602` at the MCP layer). Also
    /// covers the `sync` reset kind and the `encoded` mux arm count.
    #[test]
    fn flop_provenance_target_and_unknown_target() {
        let mut m = Module {
            name: "fp2".into(),
            ..Module::default()
        };
        m.flops.push(Flop {
            id: 3,
            width: 1,
            d: Some(0),
            q: 1,
            reset_val: 1,
            reset_kind: ResetKind::Sync,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::Encoded {
                sel: 0,
                data: vec![0, 0, 0],
            },
        });

        let one = module_flop_provenance(&m, Some("flop:3"));
        assert_eq!(one.flop_provenance.len(), 1);
        let f = &one.flop_provenance[0];
        assert_eq!(f.flop, 3);
        assert_eq!(f.reset_kind, "sync");
        assert_eq!(f.reset_value, "1");
        assert_eq!(f.mux_kind, "encoded");
        assert_eq!(f.mux_arms, 3); // data.len()

        assert!(module_flop_provenance(&m, Some("flop:9"))
            .flop_provenance
            .is_empty());
        assert!(module_flop_provenance(&m, Some("nope"))
            .flop_provenance
            .is_empty());
    }

    /// A flopless module + `target = None` yields an empty (not errored)
    /// provenance — the honest "no flops" answer.
    #[test]
    fn flopless_module_yields_empty_provenance() {
        let m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        let a = module_flop_provenance(&m, None);
        assert_eq!(a.query, QUERY_FLOP_RESET_PROVENANCE);
        assert!(a.flop_provenance.is_empty());
    }

    /// A `flop_reset_provenance` analysis serializes `flop_provenance` and omits
    /// `reach_results` (`skip_serializing_if`), keeping the other queries'
    /// documents byte-identical.
    #[test]
    fn flop_provenance_document_omits_the_other_query_vecs() {
        let mut m = Module {
            name: "fp3".into(),
            ..Module::default()
        };
        m.flops.push(Flop {
            id: 0,
            width: 1,
            d: None,
            q: 0,
            reset_val: 0,
            reset_kind: ResetKind::None,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        let v = serde_json::to_value(module_flop_provenance(&m, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("flop_provenance"));
        assert!(obj.get("reach_results").is_none()); // skip_serializing_if
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty
    }

    /// The design variant projects the **top** module's flops.
    #[test]
    fn design_flop_provenance_projects_the_top_module() {
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.flops.push(Flop {
            id: 0,
            width: 2,
            d: Some(0),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });
        let child = Module {
            name: "child".into(),
            ..Module::default()
        };
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let a = design_flop_provenance(&design, None);
        assert_eq!(a.flop_provenance.len(), 1);
        assert_eq!(a.flop_provenance[0].flop, 0);
        assert_eq!(a.flop_provenance[0].default_behavior, "hold");
        assert_eq!(a.flop_provenance[0].reset_kind, "async");
    }

    // --- module_reachability (`SEMANTIC-INTROSPECTION-EXPANSION.5b.1`) ---

    /// A `PlannedChild` instance named `name` of child module `module`.
    fn inst(id: u32, name: &str, module: &str) -> Instance {
        Instance {
            id,
            name: name.into(),
            module: module.into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![],
            param_bindings: vec![],
        }
    }

    /// A bare module with the given name and instance list.
    fn mod_with(name: &str, instances: Vec<Instance>) -> Module {
        Module {
            name: name.into(),
            instances,
            ..Module::default()
        }
    }

    /// BFS reachability over a multi-level design: min depth, sorted output,
    /// distinct/sorted `instantiates`, multi-instance `instance_count`, and an
    /// unreachable (orphan) module with no depth.
    #[test]
    fn design_module_reachability_bfs_depth_and_edges() {
        // top -> a (x2), b ; a -> c ; orphan unreachable.
        let top = mod_with(
            "top",
            vec![
                inst(0, "u_a0", "a"),
                inst(1, "u_a1", "a"), // a instantiated twice
                inst(2, "u_b", "b"),
            ],
        );
        let a = mod_with("a", vec![inst(0, "u_c", "c")]);
        let b = mod_with("b", vec![]);
        let c = mod_with("c", vec![]);
        let orphan = mod_with("orphan", vec![]);
        // modules pushed deliberately out of alphabetical order.
        let design = Design {
            top: "top".into(),
            modules: vec![top, c, orphan, b, a],
        };

        let an = design_module_reachability(&design, None);
        assert_eq!(an.query, QUERY_MODULE_REACHABILITY);
        // Only the module_reachability vec is populated.
        assert!(
            an.results.is_empty() && an.reach_results.is_empty() && an.flop_provenance.is_empty()
        );
        // One entry per module, sorted by name.
        let names: Vec<&str> = an
            .module_reachability
            .iter()
            .map(|r| r.module.as_str())
            .collect();
        assert_eq!(names, vec!["a", "b", "c", "orphan", "top"]);

        let by = |n: &str| {
            an.module_reachability
                .iter()
                .find(|r| r.module == n)
                .unwrap()
        };
        // top: reachable, depth 0, instantiates {a,b} (sorted/deduped), 3 instances.
        let t = by("top");
        assert!(t.reachable);
        assert_eq!(t.depth, Some(0));
        assert_eq!(t.instantiates, vec!["a", "b"]);
        assert_eq!(t.instance_count, 3); // a, a, b — count > distinct
                                         // a: depth 1, instantiates {c}.
        let ra = by("a");
        assert!(ra.reachable);
        assert_eq!(ra.depth, Some(1));
        assert_eq!(ra.instantiates, vec!["c"]);
        assert_eq!(ra.instance_count, 1);
        // b: depth 1, no children.
        let rb = by("b");
        assert_eq!(rb.depth, Some(1));
        assert!(rb.instantiates.is_empty());
        assert_eq!(rb.instance_count, 0);
        // c: depth 2 (top -> a -> c).
        let rc = by("c");
        assert!(rc.reachable);
        assert_eq!(rc.depth, Some(2));
        // orphan: unreachable, no depth.
        let ro = by("orphan");
        assert!(!ro.reachable);
        assert_eq!(ro.depth, None);
        assert!(ro.instantiates.is_empty());
    }

    /// An explicit module-name target yields that one entry; an unknown name
    /// yields none (→ `-32602` at the MCP layer).
    #[test]
    fn design_module_reachability_target_and_unknown() {
        let top = mod_with("top", vec![inst(0, "u_a", "a")]);
        let a = mod_with("a", vec![]);
        let design = Design {
            top: "top".into(),
            modules: vec![top, a],
        };

        let one = design_module_reachability(&design, Some("a"));
        assert_eq!(one.module_reachability.len(), 1);
        assert_eq!(one.module_reachability[0].module, "a");
        assert_eq!(one.module_reachability[0].depth, Some(1));

        assert!(design_module_reachability(&design, Some("nope"))
            .module_reachability
            .is_empty());
    }

    /// The module variant is the degenerate one-node case: one entry for the
    /// module itself (reachable, depth 0, its own instantiated children).
    #[test]
    fn module_module_reachability_is_a_degenerate_one_node() {
        let m = mod_with(
            "solo",
            vec![
                inst(0, "u_x0", "x"),
                inst(1, "u_x1", "x"), // x twice
                inst(2, "u_y", "y"),
            ],
        );
        let an = module_module_reachability(&m, None);
        assert_eq!(an.query, QUERY_MODULE_REACHABILITY);
        assert_eq!(an.module_reachability.len(), 1);
        let e = &an.module_reachability[0];
        assert_eq!(e.module, "solo");
        assert!(e.reachable);
        assert_eq!(e.depth, Some(0));
        assert_eq!(e.instantiates, vec!["x", "y"]); // sorted, deduped
        assert_eq!(e.instance_count, 3);

        // target = the module itself ⇒ the entry; any other ⇒ none.
        assert_eq!(
            module_module_reachability(&m, Some("solo"))
                .module_reachability
                .len(),
            1
        );
        assert!(module_module_reachability(&m, Some("x"))
            .module_reachability
            .is_empty());
    }

    /// A `module_reachability` document serializes `module_reachability` (and the
    /// always-present empty `results`), omits the other two query vecs, and omits
    /// `depth` only on an unreachable module.
    #[test]
    fn module_reachability_document_omits_the_other_query_vecs() {
        let design = Design {
            top: "top".into(),
            modules: vec![mod_with("top", vec![]), mod_with("orphan", vec![])],
        };
        let v = serde_json::to_value(design_module_reachability(&design, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("module_reachability"));
        assert!(obj.get("reach_results").is_none()); // skip_serializing_if
        assert!(obj.get("flop_provenance").is_none()); // skip_serializing_if
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty

        let entries = v["module_reachability"].as_array().unwrap();
        let top_e = entries.iter().find(|e| e["module"] == "top").unwrap();
        assert_eq!(top_e["reachable"], true);
        assert_eq!(top_e["depth"], 0); // reachable ⇒ depth present
        let orphan_e = entries.iter().find(|e| e["module"] == "orphan").unwrap();
        assert_eq!(orphan_e["reachable"], false);
        assert!(orphan_e.as_object().unwrap().get("depth").is_none()); // omitted
    }

    /// `module_reachability` is byte-stable, the output is sorted by module name,
    /// and `instantiates` is sorted within each entry.
    #[test]
    fn module_reachability_is_deterministic_and_sorted() {
        // Children + modules deliberately declared out of alphabetical order.
        let top = mod_with(
            "top",
            vec![
                inst(0, "u_z", "zebra"),
                inst(1, "u_a", "alpha"),
                inst(2, "u_m", "mike"),
            ],
        );
        let design = Design {
            top: "top".into(),
            modules: vec![
                mod_with("mike", vec![]),
                top,
                mod_with("zebra", vec![]),
                mod_with("alpha", vec![]),
            ],
        };
        let a = design_module_reachability(&design, None);
        let b = design_module_reachability(&design, None);
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        let names: Vec<&str> = a
            .module_reachability
            .iter()
            .map(|r| r.module.as_str())
            .collect();
        assert_eq!(names, vec!["alpha", "mike", "top", "zebra"]);
        let top_e = a
            .module_reachability
            .iter()
            .find(|r| r.module == "top")
            .unwrap();
        assert_eq!(top_e.instantiates, vec!["alpha", "mike", "zebra"]);
    }

    /// Defensive: a malformed design whose `top` is absent from the module table
    /// still enumerates every present module (all `reachable: false`), with
    /// `instantiates` as the honest local out-edge fact.
    #[test]
    fn design_module_reachability_absent_top_reports_all_unreachable() {
        let design = Design {
            top: "ghost".into(),
            modules: vec![
                mod_with("a", vec![inst(0, "u_b", "b")]),
                mod_with("b", vec![]),
            ],
        };
        let an = design_module_reachability(&design, None);
        assert_eq!(an.module_reachability.len(), 2); // still enumerates present modules
        for e in &an.module_reachability {
            assert!(!e.reachable);
            assert_eq!(e.depth, None);
        }
        let a = an
            .module_reachability
            .iter()
            .find(|r| r.module == "a")
            .unwrap();
        assert_eq!(a.instantiates, vec!["b"]);
    }

    // --- flop_dependencies (`SEMANTIC-INTROSPECTION-EXPANSION.6b.1`) ---

    /// A module with a 2-stage register pipeline (`b → [f0] → [f1] → y`) plus a
    /// self-feedback counter (`[f2] = f2 ^ 1`). Exercises predecessors,
    /// successors (the transpose), and `self_dependent` in one shape.
    fn seq_pipeline_counter() -> Module {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "b", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = b
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 1 = Q0
        m.nodes.push(Node::FlopQ { flop: 1, width: 8 }); // 2 = Q1
        m.nodes.push(Node::FlopQ { flop: 2, width: 8 }); // 3 = Q2
        m.nodes.push(Node::Constant { width: 8, value: 1 }); // 4 = 1
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![3, 4], // Q2 ^ 1 — Q2 feeds its own D
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 5
        let mk = |id, d, q| Flop {
            id,
            width: 8,
            d: Some(d),
            q,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        };
        m.flops.push(mk(0, 0, 1)); // D = b
        m.flops.push(mk(1, 1, 2)); // D = Q0
        m.flops.push(mk(2, 5, 3)); // D = Q2 ^ 1 (self-feedback)
        m.drives.push((3, 2)); // y <- Q1
        m
    }

    /// Exact predecessors / successors / `self_dependent`, ascending-id order.
    #[test]
    fn flop_dependencies_pipeline_and_self_feedback() {
        let m = seq_pipeline_counter();
        let a = module_flop_dependencies(&m, None);
        assert_eq!(a.query, QUERY_FLOP_DEPENDENCIES);
        assert_eq!(a.flop_dependencies.len(), 3);
        let ids: Vec<u32> = a.flop_dependencies.iter().map(|e| e.flop).collect();
        assert_eq!(ids, vec![0, 1, 2]); // ascending id

        let f0 = &a.flop_dependencies[0];
        assert!(f0.depends_on_flops.is_empty()); // D = b (a primary input)
        assert_eq!(f0.driven_flops, vec![1]); // Q0 feeds flop 1's D
        assert!(!f0.self_dependent);

        let f1 = &a.flop_dependencies[1];
        assert_eq!(f1.depends_on_flops, vec![0]); // D = Q0
        assert!(f1.driven_flops.is_empty());
        assert!(!f1.self_dependent);

        let f2 = &a.flop_dependencies[2];
        assert_eq!(f2.depends_on_flops, vec![2]); // D = Q2 ^ 1
        assert_eq!(f2.driven_flops, vec![2]);
        assert!(f2.self_dependent); // a self-feedback register
    }

    /// `B ∈ depends_on(A)` ⇔ `A ∈ driven(B)` — predecessors and successors are
    /// exact transposes, so the two directions cannot drift.
    #[test]
    fn flop_dependencies_predecessors_and_successors_are_transposes() {
        let m = seq_pipeline_counter();
        let a = module_flop_dependencies(&m, None);
        let by_id: std::collections::HashMap<u32, &FlopDependencies> =
            a.flop_dependencies.iter().map(|e| (e.flop, e)).collect();
        for e in &a.flop_dependencies {
            for &p in &e.depends_on_flops {
                assert!(
                    by_id[&p].driven_flops.contains(&e.flop),
                    "flop {} depends on {p} but {p} does not drive {0}",
                    e.flop
                );
            }
            for &s in &e.driven_flops {
                assert!(by_id[&s].depends_on_flops.contains(&e.flop));
            }
        }
    }

    /// `"flop:<id>"` addressing: a resolvable flop ⇒ exactly one entry (its
    /// successors still correct because the whole graph is built before
    /// filtering); a known flop with no predecessor ⇒ an empty-edges entry;
    /// unknown / out-of-range / malformed ⇒ no entry (→ `-32602`).
    #[test]
    fn flop_dependencies_target_and_unknown() {
        let m = seq_pipeline_counter();
        let one = module_flop_dependencies(&m, Some("flop:2"));
        assert_eq!(one.flop_dependencies.len(), 1);
        assert_eq!(one.flop_dependencies[0].flop, 2);
        assert!(one.flop_dependencies[0].self_dependent);
        assert_eq!(one.flop_dependencies[0].driven_flops, vec![2]);

        let f0 = module_flop_dependencies(&m, Some("flop:0"));
        assert_eq!(f0.flop_dependencies.len(), 1);
        assert!(f0.flop_dependencies[0].depends_on_flops.is_empty());

        assert!(module_flop_dependencies(&m, Some("flop:99"))
            .flop_dependencies
            .is_empty());
        assert!(module_flop_dependencies(&m, Some("nope"))
            .flop_dependencies
            .is_empty());
        assert!(module_flop_dependencies(&m, Some("flop:abc"))
            .flop_dependencies
            .is_empty());
    }

    /// A flopless module ⇒ an empty `flop_dependencies` (the honest "no flops"
    /// answer, not an error).
    #[test]
    fn flopless_module_yields_empty_flop_dependencies() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((1, 0));
        assert!(module_flop_dependencies(&m, None)
            .flop_dependencies
            .is_empty());
    }

    /// A `flop_dependencies` document omits the other four query vecs
    /// (`skip_serializing_if`), and an `output_support` document omits
    /// `flop_dependencies` ⇒ the prior documents stay byte-identical.
    #[test]
    fn flop_dependencies_document_omits_the_other_query_vecs() {
        let m = seq_pipeline_counter();
        let v = serde_json::to_value(module_flop_dependencies(&m, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("flop_dependencies"));
        assert!(obj.get("reach_results").is_none());
        assert!(obj.get("flop_provenance").is_none());
        assert!(obj.get("module_reachability").is_none());
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty

        let sup = serde_json::to_value(module_support_cones(&m, None)).unwrap();
        assert!(sup.as_object().unwrap().get("flop_dependencies").is_none());
    }

    /// The design variant projects the **top** module's register graph; an
    /// absent top ⇒ an empty analysis.
    #[test]
    fn design_flop_dependencies_projects_the_top_module() {
        let top = seq_pipeline_counter();
        let child = Module {
            name: "child".into(),
            ..Module::default()
        };
        let design = Design {
            top: "seq".into(),
            modules: vec![top, child],
        };
        let a = design_flop_dependencies(&design, None);
        assert_eq!(a.flop_dependencies.len(), 3);
        assert_eq!(a.flop_dependencies[2].driven_flops, vec![2]);

        let ghost = Design {
            top: "ghost".into(),
            modules: vec![Module {
                name: "child".into(),
                ..Module::default()
            }],
        };
        assert!(design_flop_dependencies(&ghost, None)
            .flop_dependencies
            .is_empty());
    }

    // --- memory_provenance (`SEMANTIC-INTROSPECTION-EXPANSION.7b.1`) ---

    /// A `SimpleDualPort` memory whose four ports are driven by distinct sources:
    /// `raddr <- ra`, `waddr <- wa`, `wdata <- wd ^ Q0` (an input + a flop `Q`),
    /// `we <- const`. Exercises an exact per-port support cone incl. a flop-`Q`
    /// support and an empty (constant) cone, the structural fields, and the port
    /// `target` labels.
    fn dual_port_mem_module() -> Module {
        let mut m = Module {
            name: "mem".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "ra", 4, Direction::In));
        m.inputs.push(port(3, "wa", 4, Direction::In));
        m.inputs.push(port(4, "wd", 8, Direction::In));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 }); // 0 = ra
        m.nodes.push(Node::PrimaryInput { port: 3, width: 4 }); // 1 = wa
        m.nodes.push(Node::PrimaryInput { port: 4, width: 8 }); // 2 = wd
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 3 = Q0
        m.nodes.push(Node::Constant { width: 1, value: 1 }); // 4 = we const
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![2, 3], // wd ^ Q0
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 5 = wdata cone
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(2), // D = wd (so the flop is well-formed; not under test here)
            q: 3,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.memories.push(Memory {
            id: 0,
            addr_width: 4,
            data_width: 8,
            kind: MemKind::SimpleDualPort,
            write_ports: vec![crate::ir::MemoryWritePort {
                enable: 4,  // constant ⇒ empty support
                address: 1, // wa
                data: 5,    // wd ^ Q0
                byte_enable: None,
            }],
            read_addresses: vec![0], // ra
        });
        m
    }

    /// Each port's support cone is exact (incl. a flop-`Q` support + an empty
    /// constant cone), the structural fields project `Memory`, and the cone
    /// `target`s are `"mem:<id>.<port>"`.
    #[test]
    fn async_memory_address_is_part_of_combinational_analysis() {
        use crate::ir::{validate::validate, DepSet};

        let mut m = dual_port_mem_module();
        let read = m.nodes.len() as NodeId;
        m.nodes.push(Node::MemRead {
            mem: 0,
            read_port: 0,
            width: 8,
        });
        let address = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Xor,
            operands: vec![0, 1],
            width: 4,
            deps: DepSet::union(&[&DepSet::from_port(2), &DepSet::from_port(3)]),
        });
        m.memories[0].kind = MemKind::AsyncRead;
        m.memories[0].read_addresses[0] = address;
        let deps = m.memory_read_dependencies(0, 0);
        assert_eq!(
            deps,
            DepSet::union(&[
                &DepSet::from_mem_virtual(0, 0),
                &DepSet::from_port(2),
                &DepSet::from_port(3),
            ])
        );
        let output = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![read],
            width: 8,
            deps,
        });
        m.outputs.push(port(5, "rdata", 8, Direction::Out));
        m.drives.push((5, output));
        validate(&m).unwrap();

        let support = &module_support_cones(&m, Some("rdata")).results[0];
        assert_eq!(support.support_inputs, ["ra", "wa"]);
        assert_eq!(support.cone_depth, 3);
        assert_eq!(crate::metrics::compute(&m).max_gate_depth, 3);

        let drivers = module_node_drivers(&m, Some(&format!("node:{read}")));
        assert_eq!(drivers.node_drivers[0].drivers[0].node, address);
        let readers = module_node_readers(&m, Some(&format!("node:{address}")));
        assert_eq!(readers.node_readers[0].readers[0].node, read);
        let reach = module_node_reach(&m, Some("node:0"));
        assert_eq!(reach.node_reach[0].reaches_outputs, ["rdata"]);

        let longest = module_longest_path(&m, Some("rdata"));
        let longest = &longest.longest_path[0];
        assert_eq!(longest.depth, 3);
        assert_eq!(
            longest
                .path
                .iter()
                .map(|step| step.node)
                .collect::<Vec<_>>(),
            [output, read, address]
        );
        assert_eq!(longest.path[1].op, "async_read");
        let forward = module_reach_path(&m, Some("node:0"));
        let forward = &forward.reach_path[0];
        assert_eq!(forward.depth, 3);
        assert_eq!(
            forward
                .path
                .iter()
                .map(|step| step.node)
                .collect::<Vec<_>>(),
            [address, read, output]
        );

        m.memories[0].kind = MemKind::SimpleDualPort;
        let registered = module_support_cones(&m, Some("rdata"));
        assert!(registered.results[0].support_inputs.is_empty());
        assert_eq!(registered.results[0].cone_depth, 1);
    }

    #[test]
    fn memory_provenance_projects_ports_and_support() {
        let m = dual_port_mem_module();
        let a = module_memory_provenance(&m, None);
        assert_eq!(a.query, QUERY_MEMORY_PROVENANCE);
        // Only the memory_provenance vec is populated.
        assert!(a.results.is_empty() && a.reach_results.is_empty() && a.flop_provenance.is_empty());
        assert_eq!(a.memory_provenance.len(), 1);

        let mp = &a.memory_provenance[0];
        assert_eq!(mp.mem, 0);
        assert_eq!(mp.addr_width, 4);
        assert_eq!(mp.data_width, 8);
        assert_eq!(mp.kind, "simple_dual_port");
        assert!(!mp.single_port);

        // Read address: depends on `ra` only.
        assert_eq!(mp.read_addr_support.target, "mem:0.raddr");
        assert_eq!(mp.read_addr_support.support_inputs, vec!["ra"]);
        assert!(mp.read_addr_support.support_flops.is_empty());

        // Write address: depends on `wa` only.
        assert_eq!(mp.write_addr_support.target, "mem:0.waddr");
        assert_eq!(mp.write_addr_support.support_inputs, vec!["wa"]);

        // Write data: `wd ^ Q0` ⇒ input `wd` + flop 0; one gate deep.
        assert_eq!(mp.write_data_support.target, "mem:0.wdata");
        assert_eq!(mp.write_data_support.support_inputs, vec!["wd"]);
        assert_eq!(mp.write_data_support.support_flops, vec![0]);
        assert_eq!(mp.write_data_support.cone_depth, 1);

        // Write enable: a constant ⇒ no support source (counted as one cone node).
        assert_eq!(mp.write_enable_support.target, "mem:0.we");
        assert!(mp.write_enable_support.support_inputs.is_empty());
        assert!(mp.write_enable_support.support_flops.is_empty());
        assert_eq!(mp.write_enable_support.cone_nodes, 1);
    }

    /// A `SinglePort` memory shares one address node, so the read and write address
    /// cones carry identical support (only their `target` labels differ), and
    /// `single_port` is set.
    #[test]
    fn memory_provenance_single_port_shares_address() {
        let mut m = Module {
            name: "sp".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.inputs.push(port(1, "d", 8, Direction::In));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 }); // 0 = a (shared addr)
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = d
        m.nodes.push(Node::Constant { width: 1, value: 1 }); // 2 = we
        m.memories.push(Memory {
            id: 0,
            addr_width: 4,
            data_width: 8,
            kind: MemKind::SinglePort,
            write_ports: vec![crate::ir::MemoryWritePort {
                enable: 2,
                address: 0, // shared with raddr
                data: 1,
                byte_enable: None,
            }],
            read_addresses: vec![0], // SAME node as waddr
        });

        let mp = &module_memory_provenance(&m, None).memory_provenance[0];
        assert_eq!(mp.kind, "single_port");
        assert!(mp.single_port);
        // Identical support (same source node), distinct target labels.
        assert_eq!(mp.read_addr_support.support_inputs, vec!["a"]);
        assert_eq!(
            mp.read_addr_support.support_inputs,
            mp.write_addr_support.support_inputs
        );
        assert_eq!(
            mp.read_addr_support.cone_nodes,
            mp.write_addr_support.cone_nodes
        );
        assert_eq!(mp.read_addr_support.target, "mem:0.raddr");
        assert_eq!(mp.write_addr_support.target, "mem:0.waddr");
    }

    /// `target = "mem:<id>"` addresses one memory; an unknown id, a non-`mem:`
    /// string, or a malformed id yields no result (→ `-32602` at the MCP layer).
    #[test]
    fn memory_provenance_target_and_unknown() {
        let m = dual_port_mem_module();
        let one = module_memory_provenance(&m, Some("mem:0"));
        assert_eq!(one.memory_provenance.len(), 1);
        assert_eq!(one.memory_provenance[0].mem, 0);

        assert!(module_memory_provenance(&m, Some("mem:9"))
            .memory_provenance
            .is_empty());
        assert!(module_memory_provenance(&m, Some("nope"))
            .memory_provenance
            .is_empty());
        assert!(module_memory_provenance(&m, Some("mem:abc"))
            .memory_provenance
            .is_empty());
    }

    /// `target = None` ⇒ one entry per memory in ascending id order, regardless of
    /// the `m.memories` vec order.
    #[test]
    fn memory_provenance_none_yields_all_ascending() {
        let mut m = Module {
            name: "two".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 }); // 0 = a
        m.nodes.push(Node::Constant { width: 8, value: 0 }); // 1 = data const
        m.nodes.push(Node::Constant { width: 1, value: 0 }); // 2 = we const
        let mk = |id| Memory {
            id,
            addr_width: 4,
            data_width: 8,
            kind: MemKind::SinglePort,
            write_ports: vec![crate::ir::MemoryWritePort {
                enable: 2,
                address: 0,
                data: 1,
                byte_enable: None,
            }],
            read_addresses: vec![0],
        };
        // Pushed out of order (1 before 0) to prove ascending-id emission.
        m.memories.push(mk(1));
        m.memories.push(mk(0));

        let a = module_memory_provenance(&m, None);
        let ids: Vec<u32> = a.memory_provenance.iter().map(|e| e.mem).collect();
        assert_eq!(ids, vec![0, 1]);
    }

    /// A memoryless module + `target = None` ⇒ an empty (not errored)
    /// `memory_provenance` — the honest "no memories" answer (the default-off
    /// `memory_prob` case).
    #[test]
    fn memoryless_module_yields_empty_memory_provenance() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((1, 0));
        let a = module_memory_provenance(&m, None);
        assert_eq!(a.query, QUERY_MEMORY_PROVENANCE);
        assert!(a.memory_provenance.is_empty());
    }

    /// A `memory_provenance` document serializes `memory_provenance`, omits the
    /// other five query vecs (`skip_serializing_if`), and keeps `results` an empty
    /// array — so an `output_support` document (which omits `memory_provenance`)
    /// stays byte-identical.
    #[test]
    fn memory_provenance_document_omits_the_other_query_vecs() {
        let m = dual_port_mem_module();
        let v = serde_json::to_value(module_memory_provenance(&m, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("memory_provenance"));
        assert!(obj.get("reach_results").is_none());
        assert!(obj.get("flop_provenance").is_none());
        assert!(obj.get("module_reachability").is_none());
        assert!(obj.get("flop_dependencies").is_none());
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty

        let sup = serde_json::to_value(module_support_cones(&m, None)).unwrap();
        assert!(sup.as_object().unwrap().get("memory_provenance").is_none());
    }

    /// The design variant projects the **top** module's memories and resolves an
    /// instance-output leaf in a port cone to `"<instance>.<child-output-port>"`;
    /// an absent top ⇒ an empty analysis.
    #[test]
    fn design_memory_provenance_projects_the_top_module() {
        // Child: out port "o" driven by input "a".
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 4, Direction::In));
        child.outputs.push(port(1, "o", 4, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 4 });
        child.drives.push((1, 0));

        // Top: a memory whose read address is the child instance's output.
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "d", 8, Direction::In));
        top.instances.push(Instance {
            id: 0,
            name: "u0".into(),
            module: "child".into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![],
            param_bindings: vec![],
        });
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = d
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1, // child output "o"
            width: 4,
        }); // 1 = u0.o
        top.nodes.push(Node::Constant { width: 1, value: 0 }); // 2 = we
        top.memories.push(Memory {
            id: 0,
            addr_width: 4,
            data_width: 8,
            kind: MemKind::SimpleDualPort,
            write_ports: vec![crate::ir::MemoryWritePort {
                enable: 2,
                address: 1, // u0.o
                data: 0,    // d
                byte_enable: None,
            }],
            read_addresses: vec![1], // u0.o
        });

        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let a = design_memory_provenance(&design, None);
        assert_eq!(a.memory_provenance.len(), 1);
        let mp = &a.memory_provenance[0];
        // The read-address cone's instance leaf resolves to the child port name.
        assert_eq!(mp.read_addr_support.support_instance_outputs, vec!["u0.o"]);
        assert_eq!(mp.write_data_support.support_inputs, vec!["d"]);

        // Absent top ⇒ empty.
        let ghost = Design {
            top: "ghost".into(),
            modules: vec![Module {
                name: "child".into(),
                ..Module::default()
            }],
        };
        assert!(design_memory_provenance(&ghost, None)
            .memory_provenance
            .is_empty());
    }

    // ---- fsm_provenance (.8b.1) ----

    /// A module with one generated-encoding FSM whose `sel` cone is `s ^ Q0`
    /// (input `s` + flop 0). `encoding`/`mealy` parameterize the shape under test;
    /// `num_states = 4`, `sel_width = 1`, `out_width = 2`.
    fn fsm_module(encoding: FsmEncoding, mealy: bool) -> Module {
        let mut m = Module {
            name: "fsm".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "s", 1, Direction::In));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 1 }); // 0 = s
        m.nodes.push(Node::FlopQ { flop: 0, width: 1 }); // 1 = Q0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 1], // s ^ Q0
            width: 1,
            deps: crate::ir::DepSet::new(),
        }); // 2 = sel cone
        m.flops.push(Flop {
            id: 0,
            width: 1,
            d: Some(0), // D = s (well-formed; not under test here)
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        let num_states = 4u32;
        let sel_width = 1u32;
        let cols = 1usize << sel_width;
        let transitions: Vec<Vec<u32>> = (0..num_states)
            .map(|s| {
                (0..cols)
                    .map(|c| ((s as usize + c) % num_states as usize) as u32)
                    .collect()
            })
            .collect();
        let outputs: Vec<u128> = (0..num_states as u128).collect();
        let mealy_outputs = mealy.then(|| {
            (0..num_states)
                .map(|_| (0..cols).map(|c| c as u128).collect())
                .collect()
        });
        m.fsms.push(Fsm {
            id: 0,
            num_states,
            encoding,
            sel: 2, // s ^ Q0
            sel_width,
            transitions,
            outputs,
            out_width: 2,
            mealy_outputs,
        });
        m
    }

    /// The `sel` support cone is exact (input + flop-`Q` support, one gate deep),
    /// the structural fields project `Fsm`, and the cone `target` is `"fsm:<id>.sel"`.
    #[test]
    fn fsm_provenance_projects_shape_and_sel_support() {
        let m = fsm_module(FsmEncoding::Binary, false);
        let a = module_fsm_provenance(&m, None);
        assert_eq!(a.query, QUERY_FSM_PROVENANCE);
        // Only the fsm_provenance vec is populated.
        assert!(a.results.is_empty() && a.reach_results.is_empty() && a.flop_provenance.is_empty());
        assert!(
            a.module_reachability.is_empty()
                && a.flop_dependencies.is_empty()
                && a.memory_provenance.is_empty()
        );
        assert_eq!(a.fsm_provenance.len(), 1);

        let fp = &a.fsm_provenance[0];
        assert_eq!(fp.fsm, 0);
        assert_eq!(fp.num_states, 4);
        assert_eq!(fp.encoding, "binary");
        assert_eq!(fp.state_width, 2); // ceil(log2 4)
        assert_eq!(fp.sel_width, 1);
        assert_eq!(fp.out_width, 2);
        assert!(!fp.is_mealy);

        // sel = s ^ Q0 ⇒ input `s` + flop 0, one gate deep.
        assert_eq!(fp.sel_support.target, "fsm:0.sel");
        assert_eq!(fp.sel_support.support_inputs, vec!["s"]);
        assert_eq!(fp.sel_support.support_flops, vec![0]);
        assert!(fp.sel_support.support_instance_outputs.is_empty());
        assert_eq!(fp.sel_support.cone_depth, 1);
    }

    /// Each `FsmEncoding` maps to its stable string + the right `state_width`
    /// (Binary/Gray = ceil(log2 n); OneHot = n).
    #[test]
    fn fsm_provenance_encodings_and_state_width() {
        for (enc, name, width) in [
            (FsmEncoding::Binary, "binary", 2u32),
            (FsmEncoding::OneHot, "one_hot", 4u32),
            (FsmEncoding::Gray, "gray", 2u32),
        ] {
            let m = fsm_module(enc, false);
            let fp = &module_fsm_provenance(&m, None).fsm_provenance[0];
            assert_eq!(fp.encoding, name);
            assert_eq!(fp.state_width, width);
        }
    }

    /// A Mealy FSM (`mealy_outputs.is_some()`) sets `is_mealy`; a Moore FSM clears it.
    #[test]
    fn fsm_provenance_mealy_flag() {
        assert!(
            module_fsm_provenance(&fsm_module(FsmEncoding::Binary, true), None).fsm_provenance[0]
                .is_mealy
        );
        assert!(
            !module_fsm_provenance(&fsm_module(FsmEncoding::Binary, false), None).fsm_provenance[0]
                .is_mealy
        );
    }

    /// `target = "fsm:<id>"` addresses one FSM; an unknown id, a non-`fsm:` string,
    /// or a malformed id yields no result (→ `-32602` at the MCP layer).
    #[test]
    fn fsm_provenance_target_and_unknown() {
        let m = fsm_module(FsmEncoding::Binary, false);
        let one = module_fsm_provenance(&m, Some("fsm:0"));
        assert_eq!(one.fsm_provenance.len(), 1);
        assert_eq!(one.fsm_provenance[0].fsm, 0);

        assert!(module_fsm_provenance(&m, Some("fsm:9"))
            .fsm_provenance
            .is_empty());
        assert!(module_fsm_provenance(&m, Some("nope"))
            .fsm_provenance
            .is_empty());
        assert!(module_fsm_provenance(&m, Some("fsm:abc"))
            .fsm_provenance
            .is_empty());
    }

    /// `target = None` ⇒ one entry per FSM in ascending id order, regardless of the
    /// `m.fsms` vec order.
    #[test]
    fn fsm_provenance_none_yields_all_ascending() {
        let mut m = fsm_module(FsmEncoding::Binary, false);
        // Add a second FSM (id 1) reusing the same sel cone, pushed so the vec is
        // already [0]; then insert id 1 at the front to prove ascending emission.
        let second = Fsm {
            id: 1,
            num_states: 2,
            encoding: FsmEncoding::OneHot,
            sel: 2,
            sel_width: 1,
            transitions: vec![vec![0, 1], vec![1, 0]],
            outputs: vec![0, 1],
            out_width: 2,
            mealy_outputs: None,
        };
        m.fsms.insert(0, second); // vec order now [1, 0]
        let a = module_fsm_provenance(&m, None);
        let ids: Vec<u32> = a.fsm_provenance.iter().map(|e| e.fsm).collect();
        assert_eq!(ids, vec![0, 1]);
    }

    /// An FSM-less module + `target = None` ⇒ an empty (not errored) `fsm_provenance`
    /// — the honest "no FSMs" answer (the default-off `fsm_prob` case).
    #[test]
    fn fsmless_module_yields_empty_fsm_provenance() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((1, 0));
        let a = module_fsm_provenance(&m, None);
        assert_eq!(a.query, QUERY_FSM_PROVENANCE);
        assert!(a.fsm_provenance.is_empty());
    }

    /// A `fsm_provenance` document serializes `fsm_provenance`, omits the other six
    /// query vecs (`skip_serializing_if`), and keeps `results` an empty array — so an
    /// `output_support` document (which omits `fsm_provenance`) stays byte-identical.
    #[test]
    fn fsm_provenance_document_omits_the_other_query_vecs() {
        let m = fsm_module(FsmEncoding::Binary, false);
        let v = serde_json::to_value(module_fsm_provenance(&m, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("fsm_provenance"));
        assert!(obj.get("reach_results").is_none());
        assert!(obj.get("flop_provenance").is_none());
        assert!(obj.get("module_reachability").is_none());
        assert!(obj.get("flop_dependencies").is_none());
        assert!(obj.get("memory_provenance").is_none());
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty

        let sup = serde_json::to_value(module_support_cones(&m, None)).unwrap();
        assert!(sup.as_object().unwrap().get("fsm_provenance").is_none());
    }

    /// The design variant projects the **top** module's FSMs and resolves an
    /// instance-output leaf in the `sel` cone to `"<instance>.<child-output-port>"`;
    /// an absent top ⇒ an empty analysis.
    #[test]
    fn design_fsm_provenance_projects_the_top_module() {
        // Child: out port "o" driven by input "a".
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 1, Direction::In));
        child.outputs.push(port(1, "o", 1, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        child.drives.push((1, 0));

        // Top: an FSM whose `sel` is the child instance's output.
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "clk", 1, Direction::In));
        top.inputs.push(port(1, "rst_n", 1, Direction::In));
        top.clock = Some(0);
        top.reset = Some(1);
        top.instances.push(Instance {
            id: 0,
            name: "u0".into(),
            module: "child".into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![],
            param_bindings: vec![],
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1, // child output "o"
            width: 1,
        }); // 0 = u0.o
        top.fsms.push(Fsm {
            id: 0,
            num_states: 2,
            encoding: FsmEncoding::Binary,
            sel: 0, // u0.o
            sel_width: 1,
            transitions: vec![vec![0, 1], vec![1, 0]],
            outputs: vec![0, 1],
            out_width: 1,
            mealy_outputs: None,
        });

        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let a = design_fsm_provenance(&design, None);
        assert_eq!(a.fsm_provenance.len(), 1);
        let fp = &a.fsm_provenance[0];
        assert_eq!(fp.sel_support.target, "fsm:0.sel");
        assert_eq!(fp.sel_support.support_instance_outputs, vec!["u0.o"]);
        assert!(fp.sel_support.support_inputs.is_empty());

        // Absent top ⇒ empty.
        let ghost = Design {
            top: "ghost".into(),
            modules: vec![Module {
                name: "child".into(),
                ..Module::default()
            }],
        };
        assert!(design_fsm_provenance(&ghost, None)
            .fsm_provenance
            .is_empty());
    }

    // ---- node_drivers (`SEMANTIC-INTROSPECTION-EXPANSION.9`) -------------------

    /// `y = (a & b) | c`: a Gate's `drivers` are its operands **in operand order**,
    /// each classified + resolved (an interior gate ⇒ `"node:<id>"`, an input ⇒ its
    /// port name); a leaf node has empty `drivers` and no `op`; `None` ⇒ one entry per
    /// node, ascending id; deterministic.
    #[test]
    fn node_drivers_gate_operands_in_order_with_kinds_and_names() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c
        m.drives.push((3, 4));

        let a = module_node_drivers(&m, None);
        assert_eq!(a.query, QUERY_NODE_DRIVERS);
        assert_eq!(a.node_drivers.len(), 5); // one per node
        for (i, nd) in a.node_drivers.iter().enumerate() {
            assert_eq!(nd.node, i as u32); // ascending id == index
        }

        // node 4 = Or((a&b), c): op "or", operands in order [3 (gate), 2 (input c)].
        let or = &a.node_drivers[4];
        assert_eq!(or.kind, "gate");
        assert_eq!(or.op.as_deref(), Some("or"));
        assert_eq!(or.width, 8);
        let or_refs: Vec<(u32, &str, &str)> = or
            .drivers
            .iter()
            .map(|r| (r.node, r.kind.as_str(), r.name.as_str()))
            .collect();
        assert_eq!(
            or_refs,
            vec![(3, "gate", "node:3"), (2, "primary_input", "c")]
        );

        // node 3 = And(a, b): op "and", operands [0=a, 1=b] with resolved input names.
        let and = &a.node_drivers[3];
        assert_eq!(and.op.as_deref(), Some("and"));
        assert_eq!(
            and.drivers
                .iter()
                .map(|r| r.name.clone())
                .collect::<Vec<_>>(),
            vec!["a", "b"]
        );

        // node 0 = primary input a: a leaf ⇒ empty drivers, no op.
        let leaf = &a.node_drivers[0];
        assert_eq!(leaf.kind, "primary_input");
        assert!(leaf.op.is_none());
        assert!(leaf.drivers.is_empty());

        // Deterministic.
        assert_eq!(a, module_node_drivers(&m, None));
    }

    /// Operand order is preserved for a non-commutative op (a `Mux`'s `[sel, a, b]`),
    /// the `GateOp` maps to a stable string, and a flop-`Q` operand resolves to
    /// `"flop:<id>"`.
    #[test]
    fn node_drivers_preserves_operand_order_and_resolves_flop_q() {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "sel", 1, Direction::In));
        m.inputs.push(port(3, "a", 8, Direction::In));
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 1 }); // 0 = sel
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 1 = a
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 2 = Q
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Mux,
            operands: vec![0, 1, 2], // sel ? a : Q
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(3),
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((4, 3));

        let one = module_node_drivers(&m, Some("node:3"));
        assert_eq!(one.node_drivers.len(), 1);
        let mux = &one.node_drivers[0];
        assert_eq!(mux.node, 3);
        assert_eq!(mux.op.as_deref(), Some("mux"));
        let refs: Vec<(u32, &str, &str)> = mux
            .drivers
            .iter()
            .map(|r| (r.node, r.kind.as_str(), r.name.as_str()))
            .collect();
        assert_eq!(
            refs,
            vec![
                (0, "primary_input", "sel"),
                (1, "primary_input", "a"),
                (2, "flop_q", "flop:0"),
            ]
        );
    }

    /// Operand handles resolve for the remaining leaf classes: a constant ⇒
    /// `"node:<id>"` (no external handle), a memory read ⇒ `"mem:<id>"`, an FSM output
    /// ⇒ `"fsm:<id>"`; each is itself a leaf entry (empty drivers, no op).
    #[test]
    fn node_drivers_resolves_constant_mem_and_fsm_operand_handles() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.outputs.push(port(0, "y", 8, Direction::Out));
        m.nodes.push(Node::Constant { width: 8, value: 5 }); // 0
        m.nodes.push(Node::MemRead {
            mem: 2,
            read_port: 0,
            width: 8,
        }); // 1
        m.nodes.push(Node::FsmOut { fsm: 4, width: 8 }); // 2
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Add,
            operands: vec![0, 1, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3
        m.drives.push((0, 3));

        let nd = module_node_drivers(&m, None).node_drivers;
        assert_eq!(nd[0].kind, "constant");
        assert!(nd[0].op.is_none());
        assert!(nd[0].drivers.is_empty());
        assert_eq!(nd[1].kind, "mem_read");
        assert_eq!(nd[2].kind, "fsm_out");

        let add = &nd[3];
        assert_eq!(add.op.as_deref(), Some("add"));
        let refs: Vec<(&str, &str)> = add
            .drivers
            .iter()
            .map(|r| (r.kind.as_str(), r.name.as_str()))
            .collect();
        assert_eq!(
            refs,
            vec![
                ("constant", "node:0"),
                ("mem_read", "mem:2"),
                ("fsm_out", "fsm:4"),
            ]
        );
    }

    /// `"node:<id>"` resolves to exactly one entry (even a leaf — known-but-empty);
    /// an out-of-range id or a malformed target ⇒ no entry (→ `-32602` at the MCP
    /// layer).
    #[test]
    fn node_drivers_target_and_unknown() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.outputs.push(port(1, "y", 4, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 }); // 0
        m.drives.push((1, 0));

        // Resolvable leaf target ⇒ one known-but-empty entry (NOT an error).
        let one = module_node_drivers(&m, Some("node:0"));
        assert_eq!(one.node_drivers.len(), 1);
        assert_eq!(one.node_drivers[0].node, 0);
        assert!(one.node_drivers[0].drivers.is_empty());

        // Out-of-range id, and malformed / wrong-vocabulary targets ⇒ none.
        for bad in ["node:99", "node:nope", "node:", "flop:0", "y", "0"] {
            assert!(
                module_node_drivers(&m, Some(bad)).node_drivers.is_empty(),
                "target {bad:?} should resolve to no entry"
            );
        }
    }

    /// The `node_drivers` document omits the other seven query vecs (and a leaf entry
    /// omits `op`); `output_support` omits `node_drivers` ⇒ prior documents
    /// byte-identical.
    #[test]
    fn node_drivers_document_omits_the_other_query_vecs() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 });
        let v = serde_json::to_value(module_node_drivers(&m, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("node_drivers"));
        assert!(obj.get("reach_results").is_none());
        assert!(obj.get("flop_provenance").is_none());
        assert!(obj.get("module_reachability").is_none());
        assert!(obj.get("flop_dependencies").is_none());
        assert!(obj.get("memory_provenance").is_none());
        assert!(obj.get("fsm_provenance").is_none());
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty
                                                                 // The lone leaf node entry omits the `op` key.
        assert!(v["node_drivers"][0]
            .as_object()
            .unwrap()
            .get("op")
            .is_none());

        let sup = serde_json::to_value(module_support_cones(&m, None)).unwrap();
        assert!(sup.as_object().unwrap().get("node_drivers").is_none());
    }

    /// The design variant resolves an instance-output operand handle to
    /// `"<instance>.<child-output-port>"` (the module variant falls back to
    /// `"<instance>.port<id>"`); an absent top ⇒ an empty analysis.
    #[test]
    fn design_node_drivers_resolves_instance_output_operand() {
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 1, Direction::In));
        child.outputs.push(port(1, "o", 1, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        child.drives.push((1, 0));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 1, Direction::In));
        top.outputs.push(port(1, "y", 1, Direction::Out));
        top.instances.push(Instance {
            id: 0,
            name: "u0".into(),
            module: "child".into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![],
            param_bindings: vec![],
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1, // child output "o"
            width: 1,
        }); // 0 = u0.o
        top.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 1 = a
        top.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![1, 0], // a ^ u0.o
            width: 1,
            deps: crate::ir::DepSet::new(),
        }); // 2
        top.drives.push((1, 2));

        // Module variant: no child def ⇒ "<instance>.port<id>" fallback.
        let m_xor = &module_node_drivers(&top, Some("node:2")).node_drivers[0];
        assert_eq!(m_xor.drivers[1].name, "u0.port1");

        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let d_xor = &design_node_drivers(&design, Some("node:2")).node_drivers[0];
        assert_eq!(d_xor.op.as_deref(), Some("xor"));
        assert_eq!(d_xor.drivers[1].kind, "instance_output");
        assert_eq!(d_xor.drivers[1].name, "u0.o"); // resolved child output port name

        // Absent top ⇒ empty.
        let ghost = Design {
            top: "ghost".into(),
            modules: vec![],
        };
        assert!(design_node_drivers(&ghost, None).node_drivers.is_empty());
    }

    // ---- node_readers (`SEMANTIC-INTROSPECTION-EXPANSION.10`) -------------------

    /// The defining proof: `node_readers` is the **exact transpose** of `node_drivers` —
    /// for every pair, `B ∈ node_drivers(A).drivers` ⇔ `A ∈ node_readers(B).readers`.
    /// Also: a node read by several gates lists its readers ascending; a gate that only
    /// drives an output (no gate reads it) has empty `readers` (the operand-only boundary);
    /// the subject node's `kind`/`op`/`width` mirror `node_drivers`.
    #[test]
    fn node_readers_is_the_exact_transpose_of_node_drivers() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c   — drives output y
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 5 = (a&b) ^ c   — read by nothing
        m.drives.push((3, 4));

        let nr = module_node_readers(&m, None);
        assert_eq!(nr.query, QUERY_NODE_READERS);
        assert_eq!(nr.node_readers.len(), 6); // one per node
        for (i, x) in nr.node_readers.iter().enumerate() {
            assert_eq!(x.node, i as u32); // ascending id == index
        }

        // node 3 = And(a,b): subject fields mirror node_drivers; read by 4 (Or) and 5
        // (Xor), ascending. Each reader is a gate addressed "node:<id>".
        let n3 = &nr.node_readers[3];
        assert_eq!(n3.kind, "gate");
        assert_eq!(n3.op.as_deref(), Some("and"));
        assert_eq!(n3.width, 8);
        assert_eq!(
            n3.readers
                .iter()
                .map(|r| (r.node, r.kind.as_str(), r.name.as_str()))
                .collect::<Vec<_>>(),
            vec![(4, "gate", "node:4"), (5, "gate", "node:5")]
        );

        // node 4 drives the output but no gate reads it ⇒ empty readers (the boundary).
        assert!(nr.node_readers[4].readers.is_empty());
        // node 2 = c is read by both 4 and 5.
        assert_eq!(
            nr.node_readers[2]
                .readers
                .iter()
                .map(|r| r.node)
                .collect::<Vec<_>>(),
            vec![4, 5]
        );

        // The transpose invariant, both directions.
        let nd = module_node_drivers(&m, None).node_drivers;
        let nr_v = &nr.node_readers;
        for a in &nd {
            for dref in &a.drivers {
                assert!(
                    nr_v[dref.node as usize]
                        .readers
                        .iter()
                        .any(|r| r.node == a.node),
                    "node {} drives {} but {} not in readers({})",
                    a.node,
                    dref.node,
                    a.node,
                    dref.node
                );
            }
        }
        for b in nr_v {
            for rref in &b.readers {
                assert!(
                    nd[rref.node as usize]
                        .drivers
                        .iter()
                        .any(|d| d.node == b.node),
                    "node {} reads {} but {} not in drivers({})",
                    rref.node,
                    b.node,
                    b.node,
                    rref.node
                );
            }
        }

        // Deterministic.
        assert_eq!(nr, module_node_readers(&m, None));
    }

    /// A gate reading the same node twice (`x & x`, operands `[0, 0]`) lists that node as a
    /// reader **once** (deduped — `readers` is a set of reader nodes), while
    /// `node_drivers` keeps both operand slots.
    #[test]
    fn node_readers_dedups_a_double_operand_reader() {
        let mut m = Module {
            name: "dup".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.outputs.push(port(1, "y", 4, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 }); // 0 = a
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 0], // a & a
            width: 4,
            deps: crate::ir::DepSet::new(),
        }); // 1
        m.drives.push((1, 1));

        // node 0's readers: gate 1, exactly once.
        let readers0 = &module_node_readers(&m, Some("node:0")).node_readers[0].readers;
        assert_eq!(readers0.iter().map(|r| r.node).collect::<Vec<_>>(), vec![1]);
        // …whereas node_drivers keeps both operand slots.
        assert_eq!(
            module_node_drivers(&m, Some("node:1")).node_drivers[0]
                .drivers
                .len(),
            2
        );
    }

    /// `"node:<id>"` resolves to exactly one entry (even a node with no readers —
    /// known-but-empty); an out-of-range id or a malformed target ⇒ no entry
    /// (→ `-32602` at the MCP layer).
    #[test]
    fn node_readers_target_and_unknown() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.outputs.push(port(1, "y", 4, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 }); // 0 — read by gate 1
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 4,
            deps: crate::ir::DepSet::new(),
        }); // 1 — drives output, no reader
        m.drives.push((1, 1));

        // Resolvable target with no readers ⇒ one known-but-empty entry (NOT an error).
        let one = module_node_readers(&m, Some("node:1"));
        assert_eq!(one.node_readers.len(), 1);
        assert_eq!(one.node_readers[0].node, 1);
        assert!(one.node_readers[0].readers.is_empty());

        // Out-of-range id, and malformed / wrong-vocabulary targets ⇒ none.
        for bad in ["node:99", "node:nope", "node:", "flop:0", "y", "0"] {
            assert!(
                module_node_readers(&m, Some(bad)).node_readers.is_empty(),
                "target {bad:?} should resolve to no entry"
            );
        }
    }

    /// The `node_readers` document omits the other eight query vecs (and a leaf entry with
    /// no readers omits `op`); `output_support` / `node_drivers` omit `node_readers` ⇒
    /// prior documents byte-identical.
    #[test]
    fn node_readers_document_omits_the_other_query_vecs() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 });
        let v = serde_json::to_value(module_node_readers(&m, None)).unwrap();
        let obj = v.as_object().unwrap();
        assert!(obj.contains_key("node_readers"));
        assert!(obj.get("node_drivers").is_none());
        assert!(obj.get("reach_results").is_none());
        assert!(obj.get("flop_provenance").is_none());
        assert!(obj.get("module_reachability").is_none());
        assert!(obj.get("flop_dependencies").is_none());
        assert!(obj.get("memory_provenance").is_none());
        assert!(obj.get("fsm_provenance").is_none());
        assert_eq!(obj["results"].as_array().unwrap().len(), 0); // always present, empty
                                                                 // The lone leaf node (no readers) omits the `op` key.
        assert!(v["node_readers"][0]
            .as_object()
            .unwrap()
            .get("op")
            .is_none());

        // The prior documents omit `node_readers`.
        let sup = serde_json::to_value(module_support_cones(&m, None)).unwrap();
        assert!(sup.as_object().unwrap().get("node_readers").is_none());
        let drv = serde_json::to_value(module_node_drivers(&m, None)).unwrap();
        assert!(drv.as_object().unwrap().get("node_readers").is_none());
    }

    /// The design variant runs on the top module: an `InstanceOutput` subject node lists
    /// the gate that reads it (a reader is always a gate ⇒ `"node:<id>"`); an absent top ⇒
    /// an empty analysis.
    #[test]
    fn design_node_readers_top_module_and_absent_top() {
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 1, Direction::In));
        child.outputs.push(port(1, "o", 1, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        child.drives.push((1, 0));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 1, Direction::In));
        top.outputs.push(port(1, "y", 1, Direction::Out));
        top.instances.push(Instance {
            id: 0,
            name: "u0".into(),
            module: "child".into(),
            role: InstanceRole::PlannedChild,
            inputs: vec![],
            param_bindings: vec![],
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 1,
        }); // 0 = u0.o
        top.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 1 = a
        top.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![1, 0], // a ^ u0.o
            width: 1,
            deps: crate::ir::DepSet::new(),
        }); // 2
        top.drives.push((1, 2));

        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let nr = design_node_readers(&design, None).node_readers;
        // node 0 = u0.o (an instance_output) is read by the xor gate (node 2).
        assert_eq!(nr[0].kind, "instance_output");
        assert_eq!(
            nr[0]
                .readers
                .iter()
                .map(|r| (r.node, r.kind.as_str(), r.name.as_str()))
                .collect::<Vec<_>>(),
            vec![(2, "gate", "node:2")]
        );
        // node 2 (the xor) drives the output only ⇒ no readers.
        assert!(nr[2].readers.is_empty());

        // Absent top ⇒ empty.
        let ghost = Design {
            top: "ghost".into(),
            modules: vec![],
        };
        assert!(design_node_readers(&ghost, None).node_readers.is_empty());
    }

    // ---- instance_provenance (`SEMANTIC-INTROSPECTION-EXPANSION.11b.1`) ----

    /// A combinational child: input `"a"` (port 0) → output `"o"` (port 1) `= a`.
    fn ip_child(name: &str) -> Module {
        let mut child = Module {
            name: name.into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In));
        child.outputs.push(port(1, "o", 8, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        child.drives.push((1, 0));
        child
    }

    fn ip_instance(id: u32, name: &str, module: &str, role: InstanceRole) -> Instance {
        Instance {
            id,
            name: name.into(),
            module: module.into(),
            role,
            inputs: vec![],
            param_bindings: vec![],
        }
    }

    /// The load-bearing proof: `instance_provenance` **descends into the child module** — the
    /// reported cone lives in the *child's* terms (its input port "a"), not the parent's.
    #[test]
    fn instance_provenance_descends_into_the_child_module() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };

        let ip = design_instance_provenance(&design, None).instance_provenance;
        assert_eq!(ip.len(), 1);
        assert_eq!(ip[0].instance, "u0");
        assert_eq!(ip[0].module, "c");
        assert_eq!(ip[0].role, "planned_child");
        assert_eq!(ip[0].output_support.len(), 1);
        let cone = &ip[0].output_support[0];
        assert_eq!(cone.target, "u0.o"); // tied to the InstanceOutput leaf name
        assert_eq!(cone.support_inputs, vec!["a"]); // the CHILD's input — cone is in the child
        assert!(cone.support_flops.is_empty());
        assert!(cone.support_instance_outputs.is_empty());
        assert_eq!(cone.cone_nodes, 1); // just the child's input node
        assert_eq!(cone.cone_depth, 0);
    }

    /// Entries are ordered by ascending instance **name**, independent of `instances` vec order.
    #[test]
    fn instance_provenance_orders_instances_by_name() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u1", "c", InstanceRole::PlannedChild));
        top.instances
            .push(ip_instance(1, "u0", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let ip = design_instance_provenance(&design, None).instance_provenance;
        assert_eq!(
            ip.iter().map(|e| e.instance.as_str()).collect::<Vec<_>>(),
            vec!["u0", "u1"]
        );
    }

    /// A child with **no output ports** ⇒ a known-but-empty `output_support` (NOT `-32602`).
    #[test]
    fn instance_provenance_child_with_no_outputs_is_known_but_empty() {
        let mut child = Module {
            name: "c".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In)); // no outputs
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let ip = design_instance_provenance(&design, Some("u0")).instance_provenance;
        assert_eq!(ip.len(), 1);
        assert!(ip[0].output_support.is_empty());
    }

    /// A `ParentCone` helper instance maps to the `"parent_cone"` role string.
    #[test]
    fn instance_provenance_maps_the_parent_cone_role() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "h0", "c", InstanceRole::ParentCone));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let ip = design_instance_provenance(&design, None).instance_provenance;
        assert_eq!(ip[0].role, "parent_cone");
    }

    /// `target = None` ⇒ all instances; `Some(name)` ⇒ that one; an unknown name ⇒ none.
    #[test]
    fn instance_provenance_target_selects_one_and_unknown_is_none() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        top.instances
            .push(ip_instance(1, "u1", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        assert_eq!(
            design_instance_provenance(&design, None)
                .instance_provenance
                .len(),
            2
        );
        let one = design_instance_provenance(&design, Some("u1")).instance_provenance;
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].instance, "u1");
        assert!(design_instance_provenance(&design, Some("nope"))
            .instance_provenance
            .is_empty());
    }

    /// The single-module variant is the degenerate "no child definitions" case: instances are
    /// listed with empty cones; a leaf module (no instances) ⇒ an empty analysis.
    #[test]
    fn module_instance_provenance_is_the_degenerate_no_child_defs_case() {
        let mut m = Module {
            name: "bare".into(),
            ..Module::default()
        };
        m.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        let ip = module_instance_provenance(&m, None).instance_provenance;
        assert_eq!(ip.len(), 1);
        assert_eq!(ip[0].instance, "u0");
        assert_eq!(ip[0].module, "c");
        assert!(ip[0].output_support.is_empty()); // no child def to descend into

        let leaf = Module {
            name: "leaf".into(),
            ..Module::default()
        };
        assert!(module_instance_provenance(&leaf, None)
            .instance_provenance
            .is_empty());
    }

    /// An absent top module ⇒ an empty analysis.
    #[test]
    fn design_instance_provenance_absent_top_is_empty() {
        let ghost = Design {
            top: "ghost".into(),
            modules: vec![],
        };
        assert!(design_instance_provenance(&ghost, None)
            .instance_provenance
            .is_empty());
    }

    /// The child cone classifies the child's **own** register boundary: a child output fed by a
    /// child flop `Q` records that child flop, with the cone stopping at the clock edge.
    #[test]
    fn instance_provenance_child_cone_records_child_flop_boundary() {
        let mut child = Module {
            name: "c".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "clk", 1, Direction::In));
        child.inputs.push(port(1, "rst_n", 1, Direction::In));
        child.inputs.push(port(2, "a", 8, Direction::In));
        child.outputs.push(port(3, "o", 8, Direction::Out));
        child.clock = Some(0);
        child.reset = Some(1);
        child.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        child.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 1 = Q
        child.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(0),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        child.drives.push((3, 1)); // o <- Q
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let ip = design_instance_provenance(&design, Some("u0")).instance_provenance;
        let cone = &ip[0].output_support[0];
        assert_eq!(cone.target, "u0.o");
        assert_eq!(cone.support_flops, vec![0]); // cone stops at the child's flop Q
        assert!(cone.support_inputs.is_empty()); // "a" feeds the flop D, not the output cone
    }

    /// An `instance_provenance` document serializes `instance_provenance` and omits the eight
    /// `skip_serializing_if` sibling vecs; an `output_support` document omits `instance_provenance`.
    #[test]
    fn instance_provenance_serialization_omits_the_other_query_vecs() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let json = serde_json::to_string(&design_instance_provenance(&design, None)).unwrap();
        assert!(json.contains("\"instance_provenance\""));
        for k in [
            "\"reach_results\"",
            "\"flop_provenance\"",
            "\"module_reachability\"",
            "\"flop_dependencies\"",
            "\"memory_provenance\"",
            "\"fsm_provenance\"",
            "\"node_drivers\"",
            "\"node_readers\"",
        ] {
            assert!(!json.contains(k), "instance_provenance doc must omit {k}");
        }
        let oc = serde_json::to_string(&design_support_cones(&design, None)).unwrap();
        assert!(!oc.contains("\"instance_provenance\""));
    }

    /// Identical inputs ⇒ identical serialized output (byte-stable).
    #[test]
    fn instance_provenance_is_deterministic() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances
            .push(ip_instance(0, "u1", "c", InstanceRole::PlannedChild));
        top.instances
            .push(ip_instance(1, "u0", "c", InstanceRole::PlannedChild));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let a = serde_json::to_string(&design_instance_provenance(&design, None)).unwrap();
        let b = serde_json::to_string(&design_instance_provenance(&design, None)).unwrap();
        assert_eq!(a, b);
    }

    // ---- instance_input_bindings (`SEMANTIC-INTROSPECTION-EXPANSION.12b.1`) ----

    /// A child with two named inputs (`ci0` port 0, `ci1` port 1) and one output (`o` port 2).
    /// `instance_input_bindings` never descends, so the child needs only its port table.
    fn iib_child(name: &str) -> Module {
        let mut child = Module {
            name: name.into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "ci0", 8, Direction::In));
        child.inputs.push(port(1, "ci1", 8, Direction::In));
        child.outputs.push(port(2, "o", 8, Direction::Out));
        child
    }

    fn iib_instance(id: u32, name: &str, module: &str, inputs: Vec<(u32, u32)>) -> Instance {
        Instance {
            id,
            name: name.into(),
            module: module.into(),
            role: InstanceRole::PlannedChild,
            inputs,
            param_bindings: vec![],
        }
    }

    /// The load-bearing proof: `instance_input_bindings` reports the **parent** node behind each
    /// child input — a parent input *and* a sibling instance output, resolved in the top's graph.
    #[test]
    fn instance_input_bindings_resolve_the_parent_driver_across_the_boundary() {
        let child = iib_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // node 0 = parent input a
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 2,
            width: 8,
        }); // node 1 = sibling s0's output o
        top.instances.push(iib_instance(0, "s0", "c", vec![])); // sibling, a binding source
                                                                // u0 binds ci0 (port 0) <- parent input a (node 0); ci1 (port 1) <- sibling output (node 1)
        top.instances
            .push(iib_instance(1, "u0", "c", vec![(0, 0), (1, 1)]));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };

        let iib = design_instance_input_bindings(&design, Some("u0")).instance_input_bindings;
        assert_eq!(iib.len(), 1);
        assert_eq!(iib[0].instance, "u0");
        assert_eq!(iib[0].module, "c");
        assert_eq!(iib[0].role, "planned_child");
        assert_eq!(iib[0].input_bindings.len(), 2);
        // ci0 <- parent input "a" (resolved child input name + parent driver)
        assert_eq!(iib[0].input_bindings[0].port, "ci0");
        assert_eq!(iib[0].input_bindings[0].driver.name, "a");
        assert_eq!(iib[0].input_bindings[0].driver.kind, "primary_input");
        assert_eq!(iib[0].input_bindings[0].driver.node, 0);
        // ci1 <- sibling instance output "s0.o" (the cross-boundary parent-side handle)
        assert_eq!(iib[0].input_bindings[1].port, "ci1");
        assert_eq!(iib[0].input_bindings[1].driver.name, "s0.o");
        assert_eq!(iib[0].input_bindings[1].driver.kind, "instance_output");
        assert_eq!(iib[0].input_bindings[1].driver.node, 1);
    }

    /// The contrast with `instance_provenance` (degenerate-empty module variant): the module
    /// variant carries **real** bindings (the parent driver lives in the bare module's graph);
    /// only the child input port *name* degrades to `"port<id>"`.
    #[test]
    fn instance_input_bindings_module_variant_is_non_degenerate() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // node 0 = a
        m.instances.push(iib_instance(0, "u0", "c", vec![(0, 0)]));

        let iib = module_instance_input_bindings(&m, None).instance_input_bindings;
        assert_eq!(iib.len(), 1);
        assert_eq!(iib[0].input_bindings.len(), 1);
        // child port name degrades to "port<id>" (no child def) ...
        assert_eq!(iib[0].input_bindings[0].port, "port0");
        // ... but the parent driver IS resolved (the non-degenerate property)
        assert_eq!(iib[0].input_bindings[0].driver.name, "a");
        assert_eq!(iib[0].input_bindings[0].driver.kind, "primary_input");
    }

    /// Entries are ordered by ascending instance **name**, and each instance's bindings by
    /// ascending child **PortId**, independent of the `inputs` vec order.
    #[test]
    fn instance_input_bindings_order_instances_by_name_and_bindings_by_port() {
        let child = iib_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // node 0
                                                                  // u1 declared first; u0 binds its ports in REVERSE vec order (port 1 then port 0)
        top.instances.push(iib_instance(0, "u1", "c", vec![(0, 0)]));
        top.instances
            .push(iib_instance(1, "u0", "c", vec![(1, 0), (0, 0)]));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let iib = design_instance_input_bindings(&design, None).instance_input_bindings;
        assert_eq!(
            iib.iter().map(|e| e.instance.as_str()).collect::<Vec<_>>(),
            vec!["u0", "u1"] // sorted by name
        );
        // u0's bindings sorted by child PortId ⇒ ci0 (port 0) before ci1 (port 1)
        assert_eq!(
            iib[0]
                .input_bindings
                .iter()
                .map(|b| b.port.as_str())
                .collect::<Vec<_>>(),
            vec!["ci0", "ci1"]
        );
    }

    /// An instance whose `inputs` table is empty ⇒ a known-but-empty `input_bindings` (NOT
    /// `-32602`).
    #[test]
    fn instance_input_bindings_no_bindings_is_known_but_empty() {
        let child = iib_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.instances.push(iib_instance(0, "u0", "c", vec![]));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let iib = design_instance_input_bindings(&design, Some("u0")).instance_input_bindings;
        assert_eq!(iib.len(), 1);
        assert!(iib[0].input_bindings.is_empty());
    }

    /// `target = None` ⇒ all instances; `Some(name)` ⇒ that one; an unknown name ⇒ none.
    #[test]
    fn instance_input_bindings_target_selects_one_and_unknown_is_none() {
        let child = iib_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        top.instances.push(iib_instance(0, "u0", "c", vec![(0, 0)]));
        top.instances.push(iib_instance(1, "u1", "c", vec![(0, 0)]));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        assert_eq!(
            design_instance_input_bindings(&design, None)
                .instance_input_bindings
                .len(),
            2
        );
        let one = design_instance_input_bindings(&design, Some("u1")).instance_input_bindings;
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].instance, "u1");
        assert!(design_instance_input_bindings(&design, Some("nope"))
            .instance_input_bindings
            .is_empty());
    }

    /// An absent top module ⇒ an empty analysis (the `design_*` precedent).
    #[test]
    fn instance_input_bindings_absent_top_is_empty() {
        let ghost = Design {
            top: "missing".into(),
            modules: vec![iib_child("c")],
        };
        assert!(design_instance_input_bindings(&ghost, None)
            .instance_input_bindings
            .is_empty());
    }

    /// An `instance_input_bindings` document serializes `instance_input_bindings` and omits the
    /// ten `skip_serializing_if` sibling vecs; an `output_support` document omits this one.
    #[test]
    fn instance_input_bindings_serialization_omits_the_other_query_vecs() {
        let child = iib_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        top.instances.push(iib_instance(0, "u0", "c", vec![(0, 0)]));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let json = serde_json::to_string(&design_instance_input_bindings(&design, None)).unwrap();
        assert!(json.contains("\"instance_input_bindings\""));
        for k in [
            "\"reach_results\"",
            "\"flop_provenance\"",
            "\"module_reachability\"",
            "\"flop_dependencies\"",
            "\"memory_provenance\"",
            "\"fsm_provenance\"",
            "\"node_drivers\"",
            "\"node_readers\"",
            "\"instance_provenance\"",
        ] {
            assert!(
                !json.contains(k),
                "instance_input_bindings doc must omit {k}"
            );
        }
        let oc = serde_json::to_string(&design_support_cones(&design, None)).unwrap();
        assert!(!oc.contains("\"instance_input_bindings\""));
    }

    /// Identical inputs ⇒ identical serialized output (byte-stable).
    #[test]
    fn instance_input_bindings_is_deterministic() {
        let child = iib_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        top.instances.push(iib_instance(0, "u1", "c", vec![(0, 0)]));
        top.instances
            .push(iib_instance(1, "u0", "c", vec![(1, 0), (0, 0)]));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let a = serde_json::to_string(&design_instance_input_bindings(&design, None)).unwrap();
        let b = serde_json::to_string(&design_instance_input_bindings(&design, None)).unwrap();
        assert_eq!(a, b);
    }

    // ----- longest_path (.13b.1) -----

    /// The load-bearing consistency proof: `longest_path(t).depth ==
    /// output_support(t).cone_depth`, the path is ordered root→leaf, and the deterministic
    /// tie-break (smallest operand id) picks the input `"a"` leaf. `y = (a & b) | c`.
    #[test]
    fn longest_path_realizes_the_output_support_cone_depth() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c
        m.drives.push((3, 4)); // y <- node 4

        let lp = module_longest_path(&m, Some("y"));
        assert_eq!(lp.query, QUERY_LONGEST_PATH);
        assert_eq!(lp.longest_path.len(), 1);
        let p = &lp.longest_path[0];
        assert_eq!(p.target, "y");
        // depth equals the output_support cone_depth for the same target (cannot drift).
        let cone = module_support_cones(&m, Some("y"));
        assert_eq!(p.depth, cone.results[0].cone_depth);
        assert_eq!(p.depth, 2);
        // ordered root→leaf: Or (node 4) then And (node 3), each with its op.
        assert_eq!(p.path.len(), 2);
        assert_eq!(p.path[0].node, 4);
        assert_eq!(p.path[0].op, "or");
        assert_eq!(p.path[0].width, 8);
        assert_eq!(p.path[1].node, 3);
        assert_eq!(p.path[1].op, "and");
        // tie-break at the And (operands [0,1], equal depth) → smallest id 0 = "a".
        let leaf = p.leaf.as_ref().expect("a driven path has a leaf");
        assert_eq!(leaf.node, 0);
        assert_eq!(leaf.kind, "primary_input");
        assert_eq!(leaf.name, "a");
    }

    /// The tie-break is **smallest operand node id**, not largest: a root gate with two
    /// equal-depth operand gates (ids 2 and 3) descends into node 2, and the inner tie (0 vs 1)
    /// picks input `"a"`. A reversed tie-break would yield node 3 / leaf `"b"`.
    #[test]
    fn longest_path_tie_break_picks_the_smallest_operand_id() {
        let mut m = Module {
            name: "tie".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.outputs.push(port(9, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = a & b (depth 1)
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a | b (depth 1)
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![2, 3],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) ^ (a|b) (depth 2)
        m.drives.push((9, 4)); // y <- node 4

        let p = &module_longest_path(&m, Some("y")).longest_path[0];
        assert_eq!(p.depth, 2);
        assert_eq!(p.path[0].node, 4); // xor (root)
        assert_eq!(p.path[1].node, 2); // tie 2 vs 3 (both depth 1) → 2 (smaller)
        assert_eq!(p.path[1].op, "and");
        assert_eq!(p.leaf.as_ref().unwrap().name, "a"); // inner tie 0 vs 1 → 0
    }

    /// The path stops at a register boundary: an output whose deepest chain ends at a flop `Q`
    /// reports that `Q` as the terminal leaf (`"flop:<id>"`), exactly where `visit` stops the
    /// cone. `y = a | (Q & Q)`; the `Q` side (depth 2) wins over `a` (depth 0).
    #[test]
    fn longest_path_terminates_at_a_flop_q_boundary() {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 8, Direction::In));
        m.outputs.push(port(9, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 1 = Q of flop 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![1, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = Q & Q (depth 1)
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![0, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a | (Q&Q) (depth 2)
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(0),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((9, 3)); // y <- node 3

        let p = &module_longest_path(&m, Some("y")).longest_path[0];
        // depth still equals the output_support cone_depth.
        assert_eq!(
            p.depth,
            module_support_cones(&m, Some("y")).results[0].cone_depth
        );
        assert_eq!(p.depth, 2);
        assert_eq!(p.path[0].node, 3); // or
        assert_eq!(p.path[1].node, 2); // and (depth 1 > a's depth 0)
        let leaf = p.leaf.as_ref().unwrap();
        assert_eq!(leaf.kind, "flop_q");
        assert_eq!(leaf.name, "flop:0");
    }

    /// A design `longest_path` resolves a terminal instance-output leaf to its child port name
    /// (`"u0.o"`); the bare-module variant degrades the unresolvable child port to `"u0.port1"`.
    #[test]
    fn design_longest_path_terminates_at_an_instance_output_leaf() {
        let child = ip_child("c"); // output "o" = port 1
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.outputs.push(port(9, "y", 8, Direction::Out));
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 8,
        }); // 0 = u0.o
        top.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1 = io & io (depth 1)
        top.instances
            .push(ip_instance(0, "u0", "c", InstanceRole::PlannedChild));
        top.drives.push((9, 1)); // y <- node 1
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };

        let p = &design_longest_path(&design, Some("y")).longest_path[0];
        assert_eq!(p.depth, 1);
        assert_eq!(p.path[0].node, 1);
        let leaf = p.leaf.as_ref().unwrap();
        assert_eq!(leaf.kind, "instance_output");
        assert_eq!(leaf.name, "u0.o"); // resolved via the child def

        // The bare-module variant cannot name the child port → "u0.port1".
        let top_only = &design.modules[0];
        let pm = &module_longest_path(top_only, Some("y")).longest_path[0];
        assert_eq!(pm.leaf.as_ref().unwrap().name, "u0.port1");
    }

    /// A resolvable but **undriven** output yields one result with an empty path + `leaf: None`,
    /// `depth: 0` — known-but-empty, NOT an error.
    #[test]
    fn longest_path_undriven_target_is_known_but_empty() {
        let mut m = Module {
            name: "u".into(),
            ..Module::default()
        };
        m.outputs.push(port(0, "y", 8, Direction::Out)); // declared, never driven
        let lp = module_longest_path(&m, Some("y"));
        assert_eq!(lp.longest_path.len(), 1);
        let p = &lp.longest_path[0];
        assert_eq!(p.target, "y");
        assert_eq!(p.depth, 0);
        assert!(p.path.is_empty());
        assert!(p.leaf.is_none());
    }

    /// `target = None` ⇒ one `LongestPath` per output in declaration order (incl. an undriven
    /// one); an unknown target — a bad name or a `"flop:<id>"` with no such flop — ⇒ no result
    /// (→ `-32602` at the MCP layer).
    #[test]
    fn longest_path_none_lists_all_outputs_and_unknown_is_none() {
        let mut m = Module {
            name: "two".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "driven", 8, Direction::Out));
        m.outputs.push(port(2, "undriven", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.drives.push((1, 0)); // driven <- a (a leaf root)

        let all = module_longest_path(&m, None);
        assert_eq!(all.longest_path.len(), 2);
        assert_eq!(all.longest_path[0].target, "driven");
        assert_eq!(all.longest_path[0].depth, 0); // a is a leaf root
        assert_eq!(all.longest_path[0].leaf.as_ref().unwrap().name, "a");
        assert!(all.longest_path[0].path.is_empty());
        assert_eq!(all.longest_path[1].target, "undriven");
        assert!(all.longest_path[1].leaf.is_none());
        // unknown targets ⇒ no result.
        assert!(module_longest_path(&m, Some("nope"))
            .longest_path
            .is_empty());
        assert!(module_longest_path(&m, Some("flop:7"))
            .longest_path
            .is_empty());
    }

    /// A `longest_path` document serializes the `longest_path` key and omits the other ten
    /// `skip_serializing_if` query vecs (`results` is always present); an `output_support`
    /// document omits `longest_path`.
    #[test]
    fn longest_path_serialization_omits_the_other_query_vecs() {
        let mut m = Module {
            name: "s".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.drives.push((1, 1));
        let json = serde_json::to_string(&module_longest_path(&m, Some("y"))).unwrap();
        assert!(json.contains("\"longest_path\""));
        for k in [
            "\"reach_results\"",
            "\"flop_provenance\"",
            "\"module_reachability\"",
            "\"flop_dependencies\"",
            "\"memory_provenance\"",
            "\"fsm_provenance\"",
            "\"node_drivers\"",
            "\"node_readers\"",
            "\"instance_provenance\"",
            "\"instance_input_bindings\"",
        ] {
            assert!(!json.contains(k), "longest_path doc must omit {k}");
        }
        let oc = serde_json::to_string(&module_support_cones(&m, Some("y"))).unwrap();
        assert!(!oc.contains("\"longest_path\""));
    }

    /// Identical inputs ⇒ identical serialized output (byte-stable).
    #[test]
    fn longest_path_is_deterministic() {
        let mut m = Module {
            name: "d".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.outputs.push(port(9, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![2, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.drives.push((9, 3));
        let a = serde_json::to_string(&module_longest_path(&m, None)).unwrap();
        let b = serde_json::to_string(&module_longest_path(&m, None)).unwrap();
        assert_eq!(a, b);
    }

    /// The **load-bearing** consistency proof: for each input port `i`, the forward reach of its
    /// `PrimaryInput` node equals `input_reach(i)` — the forward walk and the inversion-based
    /// reach agree. Also proves the reach is **transitive** (input `a`'s 1-hop reader is the inner
    /// `And`, NOT an output driver; the output driver `Or` is reached at depth 2) and that a
    /// **dead** node (an unused input) reaches nothing. `y = (a & b) | c`; `d` is unused.
    #[test]
    fn node_reach_matches_input_reach_for_each_input_node() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.inputs.push(port(3, "d", 8, Direction::In)); // unused (dead)
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 5 = d (dead)
        m.drives.push((4, 4)); // y <- node 4

        // node 0 (a): reaches y transitively (1-hop reader is node 3 = And, not an output driver;
        // the output driver node 4 = Or is reached at depth 2).
        let nr = module_node_reach(&m, Some("node:0"));
        assert_eq!(nr.query, QUERY_NODE_REACH);
        assert_eq!(nr.node_reach.len(), 1);
        let a = &nr.node_reach[0];
        assert_eq!(a.node, 0);
        assert_eq!(a.kind, "primary_input");
        assert!(a.op.is_none());
        assert_eq!(a.reaches_outputs, vec!["y"]);
        assert!(a.reaches_flops.is_empty());
        assert_eq!(a.fanout_targets, 1);

        // Consistency: node_reach(PrimaryInput-of-i) == input_reach(i) for each input.
        for (node_id, name) in [(0u32, "a"), (1, "b"), (2, "c"), (5, "d")] {
            let viafwd = &module_node_reach(&m, Some(&format!("node:{node_id}"))).node_reach[0];
            let viainv = &module_input_reach(&m, Some(name)).reach_results[0];
            assert_eq!(
                viafwd.reaches_outputs, viainv.reaches_outputs,
                "outputs mismatch for {name}"
            );
            assert_eq!(
                viafwd.reaches_flops, viainv.reaches_flops,
                "flops mismatch for {name}"
            );
        }

        // Dead node (d, node 5): reaches nothing.
        let d = &module_node_reach(&m, Some("node:5")).node_reach[0];
        assert!(d.reaches_outputs.is_empty());
        assert!(d.reaches_flops.is_empty());
        assert_eq!(d.fanout_targets, 0);
    }

    /// The **register boundary** is automatic: a node feeding a flop `D` records the flop as a sink
    /// and the walk does NOT cross into the flop's `Q` downstream. `b` feeds flop 0's `D`; the flop
    /// `Q` feeds `y = a ^ Q`. So `b` reaches flop 0 but NOT `y`; `Q` reaches `y` but no flop. Also
    /// proves consistency with `input_reach` on the `"flop:<id>"` source.
    #[test]
    fn node_reach_records_the_flop_d_sink_and_stops_at_the_register_boundary() {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 8, Direction::In));
        m.inputs.push(port(3, "b", 8, Direction::In)); // feeds the flop D only
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 1 = b (D side)
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 2 = Q of flop 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 2], // a ^ Q
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(1), // D = b
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((4, 3)); // y <- a ^ Q

        // b (node 1): reaches flop 0 (its D), but NOT y (the register breaks the path).
        let b = &module_node_reach(&m, Some("node:1")).node_reach[0];
        assert!(
            b.reaches_outputs.is_empty(),
            "b must not reach y across the flop"
        );
        assert_eq!(b.reaches_flops, vec![0]);
        assert_eq!(b.fanout_targets, 1);

        // Q (node 2): reaches y, but no flop (the walk does not return from Q to b's flop).
        let q = &module_node_reach(&m, Some("node:2")).node_reach[0];
        assert_eq!(q.kind, "flop_q");
        assert_eq!(q.reaches_outputs, vec!["y"]);
        assert!(q.reaches_flops.is_empty());

        // Consistency: input_reach("b") (D-side source) == node_reach(b); input_reach("flop:0")
        // (the Q as a reach source) == node_reach(Q).
        let irb = &module_input_reach(&m, Some("b")).reach_results[0];
        assert_eq!(b.reaches_outputs, irb.reaches_outputs);
        assert_eq!(b.reaches_flops, irb.reaches_flops);
        let irq = &module_input_reach(&m, Some("flop:0")).reach_results[0];
        assert_eq!(q.reaches_outputs, irq.reaches_outputs);
        assert_eq!(q.reaches_flops, irq.reaches_flops);
    }

    /// A node reaching **both** an output and a flop `D` reports `fanout_targets = 2`. `a` directly
    /// drives output `y` AND is flop 0's `D`.
    #[test]
    fn node_reach_multi_sink_counts_both() {
        let mut m = Module {
            name: "multi".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 8, Direction::In));
        m.outputs.push(port(3, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 1 = Q (unused downstream)
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(0), // D = a
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((3, 0)); // y <- a (directly)

        let a = &module_node_reach(&m, Some("node:0")).node_reach[0];
        assert_eq!(a.reaches_outputs, vec!["y"]);
        assert_eq!(a.reaches_flops, vec![0]);
        assert_eq!(a.fanout_targets, 2);
    }

    /// The sink boundary is **symmetric with `input_reach`**: an instance-input-only node reaches
    /// nothing (a child input is not a reach sink). Top input `x` feeds only `u0`'s input; `z`
    /// drives output `y`. `node_reach(x)` is empty; `node_reach(z)` reaches `y`; both agree with
    /// `input_reach`.
    #[test]
    fn node_reach_instance_input_only_node_reaches_nothing() {
        let child = ip_child("c"); // input "a" = port 0
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "x", 8, Direction::In));
        top.inputs.push(port(1, "z", 8, Direction::In));
        top.outputs.push(port(2, "y", 8, Direction::Out));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = x (feeds instance input only)
        top.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = z (drives y)
        let mut u0 = ip_instance(0, "u0", "c", InstanceRole::PlannedChild);
        u0.inputs = vec![(0, 0)]; // child input port 0 <- top node 0 (x)
        top.instances.push(u0);
        top.drives.push((2, 1)); // y <- z
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };

        let x = &design_node_reach(&design, Some("node:0")).node_reach[0];
        assert!(
            x.reaches_outputs.is_empty(),
            "x feeds only an instance input → no sink"
        );
        assert!(x.reaches_flops.is_empty());
        assert_eq!(x.fanout_targets, 0);
        let z = &design_node_reach(&design, Some("node:1")).node_reach[0];
        assert_eq!(z.reaches_outputs, vec!["y"]);

        // Agrees with input_reach on the design top.
        assert!(design_input_reach(&design, Some("x")).reach_results[0]
            .reaches_outputs
            .is_empty());
        assert_eq!(
            design_input_reach(&design, Some("z")).reach_results[0].reaches_outputs,
            vec!["y"]
        );
    }

    /// `target = None` ⇒ one `NodeReach` per node in ascending node-id order; an unknown target —
    /// a bad string or an out-of-range `"node:<id>"` — ⇒ no result (→ `-32602` at the MCP layer).
    #[test]
    fn node_reach_none_lists_all_nodes_and_unknown_is_none() {
        let mut m = Module {
            name: "n".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1
        m.drives.push((1, 1)); // y <- ~a

        let all = module_node_reach(&m, None);
        assert_eq!(all.node_reach.len(), 2);
        assert_eq!(all.node_reach[0].node, 0);
        assert_eq!(all.node_reach[1].node, 1);
        assert_eq!(all.node_reach[1].op.as_deref(), Some("not"));
        // both reach y.
        assert_eq!(all.node_reach[0].reaches_outputs, vec!["y"]);
        assert_eq!(all.node_reach[1].reaches_outputs, vec!["y"]);
        // unknown targets ⇒ no result.
        assert!(module_node_reach(&m, Some("node:999"))
            .node_reach
            .is_empty());
        assert!(module_node_reach(&m, Some("nope")).node_reach.is_empty());
    }

    /// A `node_reach` document serializes the `node_reach` key and omits the other twelve
    /// `skip_serializing_if` query vecs (`results` is always present); a `longest_path` document
    /// omits `node_reach`.
    #[test]
    fn node_reach_serialization_omits_the_other_query_vecs() {
        let mut m = Module {
            name: "s".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.drives.push((1, 1));
        let json = serde_json::to_string(&module_node_reach(&m, Some("node:0"))).unwrap();
        assert!(json.contains("\"node_reach\""));
        for k in [
            "\"reach_results\"",
            "\"flop_provenance\"",
            "\"module_reachability\"",
            "\"flop_dependencies\"",
            "\"memory_provenance\"",
            "\"fsm_provenance\"",
            "\"node_drivers\"",
            "\"node_readers\"",
            "\"instance_provenance\"",
            "\"instance_input_bindings\"",
            "\"longest_path\"",
        ] {
            assert!(!json.contains(k), "node_reach doc must omit {k}");
        }
        let lp = serde_json::to_string(&module_longest_path(&m, Some("y"))).unwrap();
        assert!(!lp.contains("\"node_reach\""));
    }

    /// The design variant operates on the named top; an absent top ⇒ an empty analysis.
    #[test]
    fn design_node_reach_top_module_and_absent_top() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.outputs.push(port(1, "y", 8, Direction::Out));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        top.drives.push((1, 0));
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let nr = design_node_reach(&design, Some("node:0"));
        assert_eq!(nr.node_reach.len(), 1);
        assert_eq!(nr.node_reach[0].reaches_outputs, vec!["y"]);

        let absent = Design {
            top: "ghost".into(),
            modules: design.modules.clone(),
        };
        let empty = design_node_reach(&absent, None);
        assert_eq!(empty.query, QUERY_NODE_REACH);
        assert!(empty.node_reach.is_empty());
    }

    /// Identical inputs ⇒ identical serialized output (byte-stable).
    #[test]
    fn node_reach_is_deterministic() {
        let mut m = Module {
            name: "d".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.outputs.push(port(9, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.drives.push((9, 2));
        let a = serde_json::to_string(&module_node_reach(&m, None)).unwrap();
        let b = serde_json::to_string(&module_node_reach(&m, None)).unwrap();
        assert_eq!(a, b);
    }

    // ---- reach_path (.15b.1): the forward-transitive WITNESS ----

    /// The set of sinks `node_reach(n)` reports, as strings in the `output_support`/`longest_path`
    /// target namespace (`reaches_outputs` ∪ `{ "flop:<id>" }`) — the set `reach_path(n).sink` must
    /// be a member of.
    fn node_reach_sink_set(nr: &NodeReach) -> std::collections::BTreeSet<String> {
        let mut s: std::collections::BTreeSet<String> =
            nr.reaches_outputs.iter().cloned().collect();
        for f in &nr.reaches_flops {
            s.insert(format!("flop:{f}"));
        }
        s
    }

    /// The headline cross-check: `reach_path` is the forward-chain witness for `node_reach`. On
    /// `(a&b)|c` (+ a dead input `d`), `reach_path(a)` is the 2-gate chain `and → or → y`, and for
    /// every node `reach_path(n).sink.is_some() == (node_reach(n).fanout_targets > 0)` and the
    /// chosen `sink` is a member of `node_reach(n)`'s sink set.
    #[test]
    fn reach_path_realizes_node_reach_with_a_forward_chain() {
        let mut m = Module {
            name: "comb".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.inputs.push(port(2, "c", 8, Direction::In));
        m.inputs.push(port(3, "d", 8, Direction::In)); // unused (dead)
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1 = b
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 2 = c
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = a & b
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Or,
            operands: vec![3, 2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 4 = (a&b) | c
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 5 = d (dead)
        m.drives.push((4, 4)); // y <- node 4

        // reach_path(a): the 2-gate forward chain and(3) → or(4) → sink "y".
        let rp = module_reach_path(&m, Some("node:0"));
        assert_eq!(rp.query, QUERY_REACH_PATH);
        assert_eq!(rp.reach_path.len(), 1);
        let a = &rp.reach_path[0];
        assert_eq!(a.node, 0);
        assert_eq!(a.depth, 2);
        assert_eq!(a.depth, a.path.len()); // depth == path.len()
        assert_eq!(
            a.path.iter().map(|s| s.node).collect::<Vec<_>>(),
            vec![3, 4]
        );
        assert_eq!(
            a.path.iter().map(|s| s.op.as_str()).collect::<Vec<_>>(),
            vec!["and", "or"]
        );
        assert_eq!(a.sink.as_deref(), Some("y"));

        // The dead input reaches no sink ⇒ empty path, sink None.
        let d = &module_reach_path(&m, Some("node:5")).reach_path[0];
        assert_eq!(d.depth, 0);
        assert!(d.path.is_empty());
        assert!(d.sink.is_none());

        // Cross-check every node: sink.is_some() ⟺ node_reach.fanout_targets > 0, and a present
        // sink is a member of node_reach's sink set.
        for id in 0..m.nodes.len() as u32 {
            let t = format!("node:{id}");
            let rp = &module_reach_path(&m, Some(&t)).reach_path[0];
            let nr = &module_node_reach(&m, Some(&t)).node_reach[0];
            assert_eq!(
                rp.sink.is_some(),
                nr.fanout_targets > 0,
                "node {id}: sink-presence vs node_reach fanout disagree"
            );
            if let Some(sink) = &rp.sink {
                assert!(
                    node_reach_sink_set(nr).contains(sink),
                    "node {id}: sink {sink} not in node_reach's sink set"
                );
            }
            assert_eq!(rp.depth, rp.path.len(), "node {id}: depth != path.len()");
        }
    }

    /// The **register boundary** is automatic (the `node_reach` rule): a node feeding a flop `D`
    /// terminates at the `"flop:<id>"` sink and the walk does not cross `D → Q`. `b` feeds flop 0's
    /// `D` only ⇒ `reach_path(b)` = empty path, sink `"flop:0"`; `Q` feeds `y = a ^ Q` ⇒
    /// `reach_path(Q)` = the 1-gate chain `xor → y`.
    #[test]
    fn reach_path_records_the_flop_d_sink_and_stops_at_the_register_boundary() {
        let mut m = Module {
            name: "seq".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 8, Direction::In));
        m.inputs.push(port(3, "b", 8, Direction::In)); // feeds the flop D only
        m.outputs.push(port(4, "y", 8, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // 0 = a
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 }); // 1 = b (D side)
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 2 = Q of flop 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Xor,
            operands: vec![0, 2], // a ^ Q
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(1), // D = b
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((4, 3)); // y <- a ^ Q

        // b (node 1): reaches flop 0's D directly, no interior gate ⇒ empty path, sink "flop:0".
        let b = &module_reach_path(&m, Some("node:1")).reach_path[0];
        assert_eq!(b.depth, 0);
        assert!(b.path.is_empty());
        assert_eq!(b.sink.as_deref(), Some("flop:0"));

        // Q (node 2): the chain xor(3) → y; does not cross back to b's flop.
        let q = &module_reach_path(&m, Some("node:2")).reach_path[0];
        assert_eq!(q.depth, 1);
        assert_eq!(q.path.iter().map(|s| s.node).collect::<Vec<_>>(), vec![3]);
        assert_eq!(q.path[0].op, "xor");
        assert_eq!(q.sink.as_deref(), Some("y"));

        // a (node 0): the chain xor(3) → y as well (a ^ Q drives y).
        let a = &module_reach_path(&m, Some("node:0")).reach_path[0];
        assert_eq!(a.depth, 1);
        assert_eq!(a.sink.as_deref(), Some("y"));
    }

    /// A leaf that drives a boundary sink **directly** (no interior gate) ⇒ `depth 0`, empty `path`,
    /// `sink` Some — the forward analog of `longest_path`'s 0-depth leaf-driven output.
    #[test]
    fn reach_path_leaf_directly_driving_an_output_is_zero_depth() {
        let mut m = Module {
            name: "pass".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.drives.push((1, 0)); // y <- a (directly, no gate)

        let a = &module_reach_path(&m, Some("node:0")).reach_path[0];
        assert_eq!(a.depth, 0);
        assert!(a.path.is_empty());
        assert_eq!(a.sink.as_deref(), Some("y"));
        // Consistent with node_reach (a reaches y).
        assert!(module_node_reach(&m, Some("node:0")).node_reach[0].fanout_targets > 0);
    }

    /// The descent picks the **longest** forward chain and `depth == path.len()`. Input `a` fans out
    /// to a 1-gate path (`not → y1`) and a 2-gate path (`not → not → y2`); `reach_path(a)` follows
    /// the length-2 path to `y2` (while `node_reach(a)` reaches *both* outputs).
    #[test]
    fn reach_path_picks_the_longest_chain_and_depth_equals_path_len() {
        let mut m = Module {
            name: "fan".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y1", 8, Direction::Out));
        m.outputs.push(port(2, "y2", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1 = ~a  (drives y1; 1-gate path)
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = ~a  (feeds node 3)
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![2],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 3 = ~(~a) (drives y2; the 2-gate path a→2→3)
        m.drives.push((1, 1)); // y1 <- node 1
        m.drives.push((2, 3)); // y2 <- node 3

        let a = &module_reach_path(&m, Some("node:0")).reach_path[0];
        assert_eq!(a.depth, 2);
        assert_eq!(a.depth, a.path.len());
        assert_eq!(
            a.path.iter().map(|s| s.node).collect::<Vec<_>>(),
            vec![2, 3]
        );
        assert_eq!(a.sink.as_deref(), Some("y2")); // the LONGER chain's sink, not y1
                                                   // node_reach sees BOTH outputs (a set), reach_path picks the longest chain (one).
        let nr = &module_node_reach(&m, Some("node:0")).node_reach[0];
        assert_eq!(nr.reaches_outputs, vec!["y1", "y2"]);
        assert!(node_reach_sink_set(nr).contains(a.sink.as_ref().unwrap()));
    }

    /// The tie-break is **smallest reader node id** (a total order ⇒ byte-stable). Input `a` fans out
    /// to two equal-length 1-gate paths (`node 1 → y1`, `node 2 → y2`); the entry gate is the
    /// smaller id (node 1 ⇒ sink `"y1"`). Also asserts serialized determinism.
    #[test]
    fn reach_path_tie_break_is_smallest_reader_id() {
        let mut m = Module {
            name: "tie".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y1", 8, Direction::Out));
        m.outputs.push(port(2, "y2", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1 = ~a (drives y1)
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 2 = ~a (drives y2)
        m.drives.push((1, 1)); // y1 <- node 1
        m.drives.push((2, 2)); // y2 <- node 2

        let a = &module_reach_path(&m, Some("node:0")).reach_path[0];
        assert_eq!(a.depth, 1);
        assert_eq!(a.path[0].node, 1); // smaller reader id wins the tie
        assert_eq!(a.sink.as_deref(), Some("y1"));

        let x = serde_json::to_string(&module_reach_path(&m, None)).unwrap();
        let y = serde_json::to_string(&module_reach_path(&m, None)).unwrap();
        assert_eq!(x, y);
    }

    /// `target = None` ⇒ one `ReachPath` per node ascending node-id; an unknown target — a bad
    /// string or an out-of-range `"node:<id>"` — ⇒ no result (→ `-32602` at the MCP layer).
    #[test]
    fn reach_path_none_lists_all_nodes_and_unknown_is_none() {
        let mut m = Module {
            name: "n".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1 = ~a
        m.drives.push((1, 1)); // y <- ~a

        let all = module_reach_path(&m, None);
        assert_eq!(all.reach_path.len(), 2);
        assert_eq!(all.reach_path[0].node, 0);
        assert_eq!(all.reach_path[1].node, 1);
        // a (node 0): the 1-gate chain not(1) → y.
        assert_eq!(all.reach_path[0].sink.as_deref(), Some("y"));
        assert_eq!(
            all.reach_path[0]
                .path
                .iter()
                .map(|s| s.node)
                .collect::<Vec<_>>(),
            vec![1]
        );
        // the gate (node 1): its own 1-gate chain → y.
        assert_eq!(all.reach_path[1].sink.as_deref(), Some("y"));

        assert!(module_reach_path(&m, Some("node:999"))
            .reach_path
            .is_empty());
        assert!(module_reach_path(&m, Some("nope")).reach_path.is_empty());
    }

    /// A `reach_path` document serializes the `reach_path` key and omits the other thirteen
    /// `skip_serializing_if` query vecs (`results` is always present); a `node_reach` document omits
    /// `reach_path`.
    #[test]
    fn reach_path_serialization_omits_the_other_query_vecs() {
        let mut m = Module {
            name: "s".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "y", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        });
        m.drives.push((1, 1));
        let json = serde_json::to_string(&module_reach_path(&m, Some("node:0"))).unwrap();
        assert!(json.contains("\"reach_path\""));
        for k in [
            "\"reach_results\"",
            "\"flop_provenance\"",
            "\"module_reachability\"",
            "\"flop_dependencies\"",
            "\"memory_provenance\"",
            "\"fsm_provenance\"",
            "\"node_drivers\"",
            "\"node_readers\"",
            "\"instance_provenance\"",
            "\"instance_input_bindings\"",
            "\"longest_path\"",
            "\"node_reach\"",
        ] {
            assert!(!json.contains(k), "reach_path doc must omit {k}");
        }
        let nr = serde_json::to_string(&module_node_reach(&m, Some("node:0"))).unwrap();
        assert!(!nr.contains("\"reach_path\""));
    }

    /// The design variant operates on the named top; an absent top ⇒ an empty analysis.
    #[test]
    fn design_reach_path_top_module_and_absent_top() {
        let child = ip_child("c");
        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.outputs.push(port(1, "y", 8, Direction::Out));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        top.nodes.push(Node::Gate {
            op: crate::ir::GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: crate::ir::DepSet::new(),
        }); // 1 = ~a
        top.drives.push((1, 1)); // y <- ~a
        let design = Design {
            top: "top".into(),
            modules: vec![top, child],
        };
        let rp = design_reach_path(&design, Some("node:0"));
        assert_eq!(rp.reach_path.len(), 1);
        assert_eq!(rp.reach_path[0].sink.as_deref(), Some("y"));
        assert_eq!(rp.reach_path[0].depth, 1);

        let absent = Design {
            top: "ghost".into(),
            modules: design.modules.clone(),
        };
        let empty = design_reach_path(&absent, None);
        assert_eq!(empty.query, QUERY_REACH_PATH);
        assert!(empty.reach_path.is_empty());
    }
}
