use anvil::config::{
    ConstructionStrategy, CountRange, FactorizationLevel, HierarchyChildSourceMode, IdentityMode,
    InstanceConnectionStyle, IntegerOutputType, MemoryForm, OutputGenerateForm, SvVersion,
    WidthParameterType,
};
use anvil::downstream::{AcceptanceTool, ValidateOptions, YosysMode};
use anvil::umbrella::{ArtifactLane, FrontendLane, MicrodesignLane};
use anvil::{Config, Generator};
use anyhow::Context;
use clap::{Parser, Subcommand, ValueEnum};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;
use tracing::info;

/// Artifact lane selector (`PHASE-9-MULTI-ARTIFACT-UMBRELLA.2c`).
///
/// `dut` (the default) is the L1 DUT RTL lane; the entire historical
/// CLI surface + every book example + every CI gate depend on
/// `--artifact dut` being byte-identical to today. `microdesign`
/// (Phase 7) and `frontend` (Phase 8) are the oracle-backed lanes;
/// each emits its `.sv` to stdout (or to `<out>/<top>.sv`) and its
/// expected-facts JSON manifest to stderr (or to `<out>/<top>.json`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, ValueEnum)]
enum ArtifactKind {
    /// L1 — DUT RTL lane (Phases 1–6). Default. Byte-identical to
    /// the historical no-flag invocation.
    #[default]
    Dut,
    /// L2 — oracle-backed micro-design lane (Phase 7).
    Microdesign,
    /// L3 — source-level frontend / elaboration accept lane
    /// (Phase 8).
    Frontend,
}

/// Trace verbosity (UVM-style). `none` disables tracing entirely.
///
/// Level ordering: `none` < `low` < `medium` < `high` < `debug`.
/// `high` and `debug` both map to `tracing::LevelFilter::TRACE`,
/// but `debug` additionally enables the `trace_verbose!` events
/// (every intern, every op pick, every branch) via the crate's
/// `set_trace_debug` flag. At `high`, those events are suppressed
/// to keep the output readable.
#[derive(Copy, Clone, Debug, ValueEnum)]
enum TraceLevel {
    /// No tracing. `off` accepted as an alias.
    #[value(alias = "off")]
    None,
    Low,
    Medium,
    High,
    Debug,
}

impl TraceLevel {
    fn to_level_filter(self) -> tracing::level_filters::LevelFilter {
        use tracing::level_filters::LevelFilter;
        match self {
            TraceLevel::None => LevelFilter::OFF,
            TraceLevel::Low => LevelFilter::INFO,
            TraceLevel::Medium => LevelFilter::DEBUG,
            TraceLevel::High => LevelFilter::TRACE,
            TraceLevel::Debug => LevelFilter::TRACE,
        }
    }

    /// True at `debug` only — super-verbose `trace_verbose!` events.
    fn debug_verbose(self) -> bool {
        matches!(self, TraceLevel::Debug)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ChildInstancesPerDepthArg {
    depth: u32,
    range: CountRange,
}

fn parse_child_instances_per_depth_arg(s: &str) -> Result<ChildInstancesPerDepthArg, String> {
    let (depth_text, range_text) = s
        .split_once('=')
        .ok_or_else(|| "expected DEPTH=MIN:MAX".to_string())?;
    let depth = depth_text
        .parse::<u32>()
        .map_err(|_| format!("invalid depth `{depth_text}`"))?;
    let (min_text, max_text) = range_text
        .split_once(':')
        .ok_or_else(|| "expected DEPTH=MIN:MAX".to_string())?;
    let min = min_text
        .parse::<u32>()
        .map_err(|_| format!("invalid min `{min_text}`"))?;
    let max = max_text
        .parse::<u32>()
        .map_err(|_| format!("invalid max `{max_text}`"))?;
    Ok(ChildInstancesPerDepthArg {
        depth,
        range: CountRange { min, max },
    })
}

/// Parse one `--steer <key>=<weight>` argument into a `(key, weight)` pair
/// (`COVERAGE-STEERED-GENERATION.2c.1`). The `key` is left as a string — whether
/// it is a knob name or a steering category is classified later by
/// `SteeringConfig::set_weight` (in `resolve_config`), which is where the
/// unknown-key error surfaces. Here we only enforce the `key=weight` shape and a
/// parseable weight; the finite/non-negative range check is the config
/// validator's job. Keys contain no `=`, so a plain `split_once('=')` is exact.
fn parse_steer_arg(s: &str) -> Result<(String, f64), String> {
    let (key, value) = s
        .split_once('=')
        .ok_or_else(|| format!("expected <key>=<weight>, got `{s}`"))?;
    let key = key.trim();
    if key.is_empty() {
        return Err(format!("empty steer key in `{s}`"));
    }
    let weight = value
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("invalid steer weight `{value}` in `{s}`"))?;
    Ok((key.to_string(), weight))
}

#[derive(Parser, Debug)]
#[command(name = "anvil", version, about = "Random synthesizable RTL generator")]
struct Cli {
    /// Optional subcommand (`BUG-HUNT-ORCHESTRATION.2d`). When omitted
    /// (`None`), the historical flat-flag generate path runs unchanged —
    /// `anvil --seed N …` is byte-identical to every prior invocation, so the
    /// `snapshots` / `book_examples` gates are untouched. The only subcommand is
    /// `hunt` (the turnkey downstream bug-hunt loop).
    #[command(subcommand)]
    command: Option<Commands>,

    /// Artifact lane to generate
    /// (`PHASE-9-MULTI-ARTIFACT-UMBRELLA.2c`). The default `dut`
    /// preserves byte-identical behaviour with every historical
    /// invocation + the entire CI-gated book.
    #[arg(long, value_enum, default_value_t = ArtifactKind::Dut)]
    artifact: ArtifactKind,

    /// Number of parameter/localparam decls for the microdesign /
    /// frontend lanes. Ignored by `--artifact dut`.
    #[arg(long, default_value_t = 5)]
    lane_n_params: usize,

    /// Number of child instances in the frontend lane's top module.
    /// Ignored by `--artifact dut` and `--artifact microdesign`.
    #[arg(long, default_value_t = 2)]
    lane_n_children: usize,

    /// RNG seed (deterministic output in seed + knobs).
    #[arg(long, default_value_t = 0)]
    seed: u64,

    /// Number of DUT modules or designs to generate. Microdesign and frontend require 1.
    #[arg(long, default_value_t = 1)]
    count: usize,

    /// Output directory. If omitted and count == 1, writes to stdout.
    #[arg(long)]
    out: Option<PathBuf>,

    /// Load knobs from a JSON file; CLI flags override individual fields.
    #[arg(long)]
    config: Option<PathBuf>,

    /// Print effective knobs as JSON and exit.
    #[arg(long)]
    dump_config: bool,

    /// Emit the agent-introspection JSON document
    /// (`AGENT-INTROSPECTION-MCP.3`) to stdout instead of the
    /// SystemVerilog, for a single-artifact run (no `--out`, `--count 1`).
    /// The document is derived strictly from existing metrics/config (see
    /// `docs/AGENT_INTROSPECTION_SCHEMA.md`); default off ⇒ byte-identical.
    #[arg(long)]
    introspect: bool,

    #[arg(long)]
    min_inputs: Option<u32>,
    #[arg(long)]
    max_inputs: Option<u32>,
    #[arg(long)]
    min_outputs: Option<u32>,
    #[arg(long)]
    max_outputs: Option<u32>,
    #[arg(long)]
    min_width: Option<u32>,
    #[arg(long)]
    max_width: Option<u32>,
    #[arg(long)]
    max_depth: Option<u32>,
    /// Per-forced-leaf probability of reusing an existing
    /// matching-width pool signal instead of emitting a fresh
    /// constant. Higher values bias leaf decisions toward sharing.
    #[arg(long)]
    terminal_reuse_prob: Option<f64>,
    /// Per-forced-leaf probability of emitting a fresh constant when
    /// no matching-width signal exists. When this misses, leaf
    /// construction falls back to a width-adapter from an existing
    /// dep-bearing source if one exists.
    #[arg(long)]
    constant_prob: Option<f64>,
    /// Probability of choosing a signed operation at a scalar gate decision.
    #[arg(long)]
    signed_arithmetic_prob: Option<f64>,
    /// Probability of choosing guarded division, remainder, square or cube for a two- through eight-bit scalar gate.
    #[arg(long)]
    guarded_arithmetic_prob: Option<f64>,
    /// Probability of choosing a logical, negated reduction, XNOR or case comparison gate.
    #[arg(long)]
    extended_logic_prob: Option<f64>,
    /// Per-gate probability of a bit-count or one-hot query at an eligible width.
    #[arg(long)]
    bit_query_prob: Option<f64>,
    #[arg(long)]
    flop_prob: Option<f64>,
    #[arg(long)]
    share_prob: Option<f64>,
    #[arg(long)]
    max_flops_per_module: Option<u32>,
    #[arg(long)]
    min_mux_arms: Option<u32>,
    #[arg(long)]
    max_mux_arms: Option<u32>,
    #[arg(long)]
    flop_qfeedback_prob: Option<f64>,
    /// Probability of synchronous reset on an ordinary flop.
    #[arg(long)]
    flop_sync_reset_prob: Option<f64>,
    /// Probability that an ordinary flop has no reset.
    #[arg(long)]
    flop_resetless_prob: Option<f64>,
    /// Probability of a data-input enable on an ordinary flop.
    #[arg(long)]
    flop_enable_prob: Option<f64>,
    /// Use active-high reset ports throughout the DUT.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    active_high_reset: bool,
    /// Use falling-edge clock ports throughout the DUT.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    falling_edge_clock: bool,
    #[arg(long)]
    flop_mux_encoding_prob: Option<f64>,
    #[arg(long)]
    min_gate_arity: Option<u32>,
    #[arg(long)]
    max_gate_arity: Option<u32>,
    #[arg(long)]
    comb_mux_prob: Option<f64>,
    #[arg(long)]
    comb_mux_encoding_prob: Option<f64>,
    /// Construction strategy: sequential, shuffled, interleaved
    /// (default), or graph-first. `graph-first` is a deprecated alias
    /// for `interleaved`. See `book/src/construction-strategies.md`.
    #[arg(long, value_enum)]
    construction_strategy: Option<ConstructionStrategy>,
    /// Legacy knob retained for backward-compatible configs. The
    /// retired speculative `graph-first` builder used this as its
    /// pool-growth target; the current live interleaved/default path
    /// ignores it.
    #[arg(long)]
    graph_first_pool_size: Option<u32>,
    /// Per-op probability (when build_cone picks Add / Sub / Mul) of
    /// emitting the linear-combination compound motif instead of a
    /// standard operator. See `book/src/structural-rules.md` "Roles of
    /// constants in RTL".
    #[arg(long)]
    coefficient_prob: Option<f64>,
    /// Minimum coefficient value for the linear-combination motif.
    #[arg(long)]
    min_coefficient: Option<u32>,
    /// Maximum coefficient value for the linear-combination motif.
    #[arg(long)]
    max_coefficient: Option<u32>,
    /// Relative weight for bitwise ops (And/Or/Xor/Not) in `pick_gate`.
    #[arg(long)]
    gate_bitwise_weight: Option<u32>,
    /// Relative weight for arithmetic ops (Add/Sub/Mul) in `pick_gate`.
    #[arg(long)]
    gate_arith_weight: Option<u32>,
    /// Relative weight for structural ops (Mux) in `pick_gate`.
    #[arg(long)]
    gate_struct_weight: Option<u32>,
    /// Relative weight for comparison ops (Eq/Neq/Lt/Gt/Le/Ge) in
    /// `pick_gate` when the target width is 1.
    #[arg(long)]
    gate_compare_weight: Option<u32>,
    /// Relative weight for reduction ops (RedAnd/RedOr/RedXor) in
    /// `pick_gate` when the target width is 1.
    #[arg(long)]
    gate_reduce_weight: Option<u32>,
    /// Per-shift probability that the shift amount is a constant
    /// literal instead of a recursively-generated signal (barrel
    /// shifter). Real designs bias heavily toward constant.
    #[arg(long)]
    const_shift_amount_prob: Option<f64>,
    /// Minimum constant shift amount.
    #[arg(long)]
    min_shift_amount: Option<u32>,
    /// Maximum constant shift amount. Clamped to `W-1` for a W-bit value.
    #[arg(long)]
    max_shift_amount: Option<u32>,
    /// Relative weight for Shl/Shr in pick_gate.
    #[arg(long)]
    gate_shift_weight: Option<u32>,
    /// Per-comparison probability that the RHS is a constant
    /// comparand instead of a recursive signal cone. Additive to
    /// signal-vs-signal comparisons.
    #[arg(long)]
    const_comparand_prob: Option<f64>,
    /// Minimum constant comparand value.
    #[arg(long)]
    min_comparand: Option<u32>,
    /// Maximum constant comparand value (clamped to 2^K - 1 for the
    /// chosen internal operand width K).
    #[arg(long)]
    max_comparand: Option<u32>,
    /// Per-emission probability of a priority-encoder block at a
    /// compatible target width.
    #[arg(long)]
    priority_encoder_prob: Option<f64>,
    /// Per-emission probability of a combinational `always_comb case`
    /// block. The block uses one encoded select bus and an explicit
    /// default-to-zero arm.
    #[arg(long)]
    case_mux_prob: Option<f64>,
    /// Use named enum members as the literal results of generated case muxes.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    enum_case_outputs: bool,
    /// Per-emission probability of a combinational `always_comb casez`
    /// block. The block uses wildcard patterns plus an explicit
    /// default-to-zero arm.
    #[arg(long)]
    casez_mux_prob: Option<f64>,
    /// Per-emission probability of a combinational statically bounded
    /// `always_comb for`-fold block over packed chunks.
    #[arg(long)]
    for_fold_prob: Option<f64>,
    /// Probability of swapping a structured gate's **constant** decision
    /// operand (the `case`/`casez` selector, or the for-fold source) for a signal
    /// that carries data dependencies. After cleanup, the repair needs a safe
    /// existing source of the same width. Default `0.0` disables the repair.
    #[arg(long)]
    dynamic_decision_operand_prob: Option<f64>,
    /// Probability that a selectable `Slice` takes as its source a signal something
    /// other than a slice already reads, when one is wide enough, so its unread bits
    /// are not dead. Default `0.0` keeps DUT output byte-identical.
    #[arg(long)]
    slice_read_source_prob: Option<f64>,

    /// Legacy exact hierarchy depth. `0` keeps the Phase 1/2/3
    /// leaf-module path. `1` enables the legacy exact depth-1 wrapper
    /// slice. New bounded recursive hierarchy should use
    /// `--min-hierarchy-depth` / `--max-hierarchy-depth` instead.
    #[arg(long)]
    hierarchy_depth: Option<u32>,

    /// Minimum hierarchy depth for bounded recursive hierarchy mode.
    /// Must be paired with `--max-hierarchy-depth`.
    #[arg(long)]
    min_hierarchy_depth: Option<u32>,

    /// Maximum hierarchy depth for bounded recursive hierarchy mode.
    /// Must be paired with `--min-hierarchy-depth`.
    #[arg(long)]
    max_hierarchy_depth: Option<u32>,

    /// Number of leaf modules in the pre-generated library when
    /// `--hierarchy-depth 1` is enabled.
    #[arg(long)]
    num_leaf_modules: Option<u32>,

    /// Number of child instances the current Phase 4 top wrapper
    /// should instantiate. `0` preserves the legacy wrapper behavior:
    /// instantiate every generated leaf definition exactly once.
    #[arg(long)]
    num_child_instances: Option<u32>,

    /// How Phase 4 parents source child module definitions: from a
    /// reusable library or as fresh per-instance modules.
    #[arg(long, value_enum)]
    hierarchy_child_source_mode: Option<HierarchyChildSourceMode>,

    /// Minimum child-instance count for each non-leaf module in
    /// bounded recursive hierarchy mode. Must be paired with
    /// `--max-child-instances-per-module`.
    #[arg(long)]
    min_child_instances_per_module: Option<u32>,

    /// Maximum child-instance count for each non-leaf module in
    /// bounded recursive hierarchy mode. Must be paired with
    /// `--min-child-instances-per-module`.
    #[arg(long)]
    max_child_instances_per_module: Option<u32>,

    /// Override the child-instance range at a specific parent depth in
    /// bounded recursive hierarchy mode. Repeat this flag as needed.
    /// Depth `0` is the top module, depth `1` its direct children, and
    /// so on. Format: `DEPTH=MIN:MAX`.
    #[arg(long, value_parser = parse_child_instances_per_depth_arg)]
    child_instances_per_depth: Vec<ChildInstancesPerDepthArg>,

    /// Probability that a parent binds a child data input from a
    /// previously-instantiated sibling output when one is available.
    /// The resulting parent-side sibling routing is always acyclic:
    /// only earlier child outputs may feed later child inputs.
    #[arg(long)]
    hierarchy_sibling_route_prob: Option<f64>,

    /// Probability that a parent binds a later child data input through
    /// a local parent flop whose D input is driven by an earlier
    /// sibling output.
    #[arg(long)]
    hierarchy_registered_sibling_route_prob: Option<f64>,

    /// Probability that a direct registered sibling route mixes parent
    /// data-port support into the flop D side before driving the later
    /// child input.
    #[arg(long)]
    hierarchy_registered_sibling_mixed_support_prob: Option<f64>,

    /// Probability that a parent binds a later child data input through
    /// parent-local combinational logic over already-available parent
    /// sources, then one local parent flop. The logic can mix parent
    /// data inputs with earlier sibling outputs and can chain through
    /// earlier parent flops when those are live.
    #[arg(long)]
    hierarchy_registered_child_input_cone_prob: Option<f64>,

    /// Probability that a parent binds a child data input through a
    /// local combinational cone over already-available parent sources
    /// (parent data inputs, earlier sibling outputs, and earlier
    /// parent-side route gates).
    #[arg(long)]
    hierarchy_child_input_cone_prob: Option<f64>,

    /// Probability that a parent-composed child-input cone or
    /// parent-output cone instantiates an extra child module as an
    /// internal parent-cone source.
    #[arg(long)]
    hierarchy_parent_cone_instance_prob: Option<f64>,

    /// Maximum number of parent-cone helper child instances one hierarchy
    /// parent may instantiate. Default 1 preserves the first helper
    /// slice; 0 disables helper insertion regardless of probability.
    #[arg(long)]
    max_parent_cone_instances_per_module: Option<u32>,

    /// Probability that parent-side hierarchy cones may emit local
    /// parent flops. Applies to parent output cones and
    /// parent-composed child-input cones.
    #[arg(long)]
    hierarchy_parent_flop_prob: Option<f64>,

    /// Maximum number of times a given AST (gate expression / constant)
    /// may be materialised as a named node in one module. Default 1 =
    /// strict uniqueness (CSE). Higher N permits N copies; `u32::MAX`
    /// effectively disables deduplication. See
    /// `book/src/structural-rules.md`.
    #[arg(long)]
    max_ast_instances: Option<u32>,

    /// Equal-branch mux policy. Positive values keep equal branches
    /// during mux assembly. `1.0` also allows them in generic mux gates.
    #[arg(long)]
    mux_arm_duplication_rate: Option<f64>,

    /// Allow repeated Add/Mul operands at operand-unique and above
    /// with 1.0. Values below 1.0, including the default 0.0, keep
    /// operand uniqueness at those levels. Weaker levels can emit
    /// repeated operands at any rate.
    #[arg(long)]
    operand_duplication_rate: Option<f64>,

    /// Factorization level along the sharing/dedup chain.
    /// Values: `none` / `cse` / `operand-unique` / `commutative` /
    /// `associative` / `constant-fold` / `peephole` / `e-graph`
    /// (default request). `e-graph` is the theoretical ceiling;
    /// `effective()` clamps it to the highest implemented layer
    /// today. See `book/src/structural-rules.md` Rule 21c.
    #[arg(long, value_enum)]
    factorization_level: Option<FactorizationLevel>,
    /// Coarse identity mode: `node-id` (default) means NodeId is
    /// expression identity and keeps the factorization ladder live;
    /// `relaxed` disables the ladder entirely and allocates fresh
    /// NodeIds for every AST.
    #[arg(long, value_enum)]
    identity_mode: Option<IdentityMode>,
    /// Target IEEE 1800 SystemVerilog standard (`2012` / `2017` /
    /// `2023`). Default `2012` is the honest floor: ANVIL's current
    /// emitted subset is 1800-2012-valid, so the default reproduces
    /// today's output byte-for-byte. Down-gating is a guarantee (never
    /// emit a construct newer than the target); up-opting newer
    /// standards' distinctive constructs lands in a later slice
    /// (`SV-VERSION-TARGETING.3`). See `book/src/knobs.md`.
    #[arg(long, value_enum)]
    sv_version: Option<SvVersion>,
    /// Convenience alias for `--identity-mode node-id
    /// --factorization-level e-graph`: request the strongest
    /// currently-available identity/factorization mode.
    #[arg(
        long,
        conflicts_with_all = ["no_full_factorization", "identity_mode", "factorization_level"],
        action = clap::ArgAction::SetTrue
    )]
    full_factorization: bool,
    /// Convenience alias for `--identity-mode relaxed
    /// --factorization-level none`: disable the factorization ladder
    /// and allocate fresh NodeIds for every AST.
    #[arg(
        long,
        conflicts_with_all = ["full_factorization", "identity_mode", "factorization_level"],
        action = clap::ArgAction::SetTrue
    )]
    no_full_factorization: bool,

    /// Trace verbosity: `none` / `low` / `medium` / `high` / `debug`.
    /// Output goes to stderr (or `--trace-file`). `none` (default)
    /// compiles to near-zero overhead. `debug` adds super-verbose
    /// per-intern / per-branch events beyond what `high` shows.
    #[arg(long, value_enum, default_value_t = TraceLevel::None)]
    trace: TraceLevel,

    /// Route trace output to a file instead of stderr.
    #[arg(long)]
    trace_file: Option<PathBuf>,

    /// Print per-module metrics (JSON) to stderr in addition to
    /// writing them into manifest.json for multi-file runs. Always
    /// recorded in the manifest; this flag only affects stderr
    /// visibility.
    #[arg(long)]
    metrics: bool,

    /// Abort a bulk `--out` run with code 99 if process RSS is at or above
    /// this many MiB before starting a module or design. Default 0 disables
    /// sampling. Stderr reports the reason, seed, and effective knobs.
    #[arg(long)]
    max_rss_mb: Option<u64>,

    /// Abort a bulk `--out` run with code 99 if host used RAM is at or
    /// above this percentage (1–100) before starting a module or design.
    /// Default 0 disables sampling.
    #[arg(long)]
    ram_abort_pct: Option<u32>,

    // KNOB-ERGONOMICS-AND-PRESETS.2b.1 — a curated `--profile` preset plus the
    // 16 previously-config-file-only knobs promoted to CLI flags (decision
    // `0021`). Explicit flags here override a `--profile` preset; not passing one
    // leaves the preset / `--config` / default value intact (all `Option`, or a
    // `SetTrue` bool mapped to `Some(true)` only when present).
    /// Apply a curated knob preset before explicit flags
    /// (`arithmetic-heavy` / `deep-hierarchy` / `structured-emission-max` /
    /// `sv2023-upopts`). Explicit flags override the preset. See
    /// `book/src/knobs.md` and the `anvil://catalog/presets` MCP resource.
    #[arg(long, value_name = "NAME")]
    profile: Option<String>,
    /// Bias construction-time coverage steering: repeatable
    /// `--steer <key>=<weight>` where key is a knob name (e.g. `flop_prob`) or a
    /// steering category (`state`/`selectors`/`datapath`/`terminals`/`sharing`/
    /// `hierarchy`) and weight is a non-negative multiplier (`>1` emphasizes,
    /// `<1` de-emphasizes, `1` neutral). Layers on top of `--config`/`--profile`
    /// (explicit wins per key); default none ⇒ DUT byte-identical. The ergonomic
    /// shim over `Config.steering` (`COVERAGE-STEERED-GENERATION.2c.1`,
    /// decision `0023`).
    #[arg(long = "steer", value_name = "KEY=WEIGHT", value_parser = parse_steer_arg)]
    steer: Vec<(String, f64)>,
    /// Per-qualifying-gate probability of the `function automatic` emit-projection.
    #[arg(long)]
    function_emit_prob: Option<f64>,
    /// Per-qualifying-replication probability of the `generate for` emit-projection.
    #[arg(long)]
    generate_loop_emit_prob: Option<f64>,
    /// Declare genvars inline in emitted generate for headers.
    #[arg(long)]
    inline_genvar: bool,
    /// Omit explicit generate region delimiters around selected DUT constructs.
    #[arg(long)]
    bare_generate: bool,
    /// Per-qualifying-gate probability of the `task automatic` emit-projection.
    #[arg(long)]
    task_emit_prob: Option<f64>,
    /// Per-qualifying-cone probability of the whole-cone `function automatic` emit-projection.
    #[arg(long)]
    cone_function_emit_prob: Option<f64>,
    /// Per-leader probability of the multi-output `task automatic` emit-projection (a co-supported gate pair).
    #[arg(long)]
    multi_output_task_emit_prob: Option<f64>,
    /// Per-qualifying-mux probability of the procedural `always_comb` if/else emit-projection.
    #[arg(long)]
    mux_if_emit_prob: Option<f64>,
    /// Per-qualifying-CaseMux probability of the procedural `always_comb` if/else-if priority-chain emit-projection.
    #[arg(long)]
    case_mux_if_emit_prob: Option<f64>,
    /// Per-qualifying-CasezMux probability of selecting data with an if chain after a casez decoder.
    #[arg(long)]
    casez_mux_if_emit_prob: Option<f64>,
    /// Per-qualifying-replication (composite count) probability of the two-level nested `generate for` loop emit-projection.
    #[arg(long)]
    nested_generate_loop_emit_prob: Option<f64>,
    /// Probability of prefixing a provably disjoint direct case or casez statement with `unique`.
    #[arg(long)]
    unique_case_prob: Option<f64>,
    /// Per-qualifying-case/casez-statement probability of the IEEE 1800-2017 §12.5.3 `priority` qualifier (asserts full); rolled only when `unique` did not fire.
    #[arg(long)]
    priority_case_prob: Option<f64>,
    /// Qualifier for eligible procedural case-mux if chains.
    #[arg(long, value_enum)]
    if_chain_qualifier: Option<anvil::config::IfChainQualifier>,
    /// Per-low-bits-slice probability of the IEEE 1800-2023 `union soft` up-opt (needs `--sv-version 2023`).
    #[arg(long)]
    soft_union_slice_prob: Option<f64>,
    /// Per-module probability of width parameterization (Phase 5).
    #[arg(long)]
    width_parameterization_prob: Option<f64>,
    /// Declaration type for generated DUT width parameters.
    #[arg(long, value_enum)]
    width_parameter_type: Option<WidthParameterType>,
    /// Emit child width parameter overrides in the declared positional slot.
    #[arg(long)]
    positional_param_overrides: bool,
    /// Render validated width overrides as scalar defparam statements.
    #[arg(long)]
    defparam_overrides: bool,
    /// Separate DUT port names in the header from declarations in the body.
    #[arg(long)]
    non_ansi_ports: bool,
    /// Declare ordinary DUT output ports as packed two-state bits.
    #[arg(long)]
    two_state_outputs: bool,
    /// Select a native integer declaration for matching fixed-width DUT outputs.
    #[arg(long, value_enum)]
    integer_output_type: Option<IntegerOutputType>,
    /// Select named, implicit, wildcard or positional DUT child associations.
    #[arg(long, value_enum)]
    instance_connection_style: Option<InstanceConnectionStyle>,
    /// Group adjacent compatible DUT child instances into instance arrays.
    #[arg(long)]
    instance_arrays: bool,
    /// Write one SystemVerilog file per hierarchical DUT under the output directory.
    #[arg(long)]
    group_design_modules: bool,
    /// Render eligible bitwise DUT gates using SystemVerilog primitives.
    #[arg(long)]
    gate_primitives: bool,
    /// Add one empty, portless child to each hierarchical DUT top.
    #[arg(long)]
    no_port_module: bool,
    /// Per-module probability of packed-struct aggregate emission (Phase 5b).
    #[arg(long)]
    aggregate_prob: Option<f64>,
    /// Per-module probability of packed-array aggregate emission.
    #[arg(long)]
    aggregate_array_prob: Option<f64>,
    /// Declare eligible multidimensional packed-array ports directly.
    #[arg(long)]
    direct_packed_array_ports: bool,
    /// Per-module probability of an inferrable memory block (Phase 6).
    #[arg(long)]
    memory_prob: Option<f64>,
    /// Form to emit when --memory-prob selects a memory leaf.
    #[arg(long, value_enum)]
    memory_form: Option<MemoryForm>,
    /// Emit DUT output assignments directly or in a generate-if or generate-case region.
    #[arg(long, value_enum)]
    output_generate_form: Option<OutputGenerateForm>,
    /// Spell the one-bit output generate selector as an unbased zero or one.
    #[arg(long)]
    unbased_output_select: bool,
    /// Drive each DUT output through an equal-width packed union.
    #[arg(long)]
    packed_union_output_drives: bool,
    /// Derive output forwarding widths with an elaboration-time $bits query.
    #[arg(long)]
    output_bits_width: bool,
    /// Declare concrete guarded power table widths in module-specific packages.
    #[arg(long)]
    package_power_widths: bool,
    /// Emit DUT output assignments through locally defined preprocessor macros.
    #[arg(long)]
    output_assignment_macros: bool,
    /// Bundle output assignment macro definitions in a companion header under --out.
    #[arg(long)]
    output_assignment_include: bool,
    /// Emit compilation directives around each generated DUT module definition.
    #[arg(long)]
    module_compilation_directives: bool,
    /// Mark the first eligible module-scope gate signal with a synthesis keep attribute.
    #[arg(long)]
    keep_gate_signal: bool,
    /// Per-module probability of a generated-encoding FSM block (Phase 6).
    #[arg(long)]
    fsm_prob: Option<f64>,
    /// Given a generated FSM, probability its output is Mealy (decode over
    /// the current state and input) rather than Moore (CAPABILITY-BREADTH-EXPANSION.2b).
    #[arg(long)]
    fsm_mealy_prob: Option<f64>,
    /// Render generated FSM state and next-state variables as an enum.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    fsm_state_enum: bool,
    /// Per-module probability of multi-clock CDC promotion.
    #[arg(long)]
    multi_clock_prob: Option<f64>,
    /// Destination-domain flop count in a generated CDC synchronizer chain (>= 2).
    #[arg(long)]
    cdc_synchronizer_stages: Option<u32>,
    /// Enable the opt-in structural hierarchy module-dedup pass.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    hierarchy_module_dedup: bool,
    /// Enable the opt-in bounded-semantic hierarchy module-dedup pass.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    hierarchy_semantic_module_dedup: bool,
    /// Enable the opt-in bounded-sequential whole-module dedup pass.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    hierarchy_sequential_module_dedup: bool,
    /// Enable the opt-in bounded bisimulation flop-merge pass.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    bisimulation_flop_merge: bool,
}

/// ANVIL subcommands (`BUG-HUNT-ORCHESTRATION.2d`). ANVIL is flat-flag by
/// default; a subcommand is opt-in and never perturbs the default generate path.
#[derive(Subcommand, Debug)]
enum Commands {
    /// Turnkey downstream bug-hunt: fuzz a deterministic seed sweep, run the
    /// vetted tools on each artifact, detect any reject/warning (and, with
    /// `--diff-sim`, a cross-simulator trace mismatch) on legal-by-construction
    /// RTL, auto-minimize each failure, and print a JSON `HuntReport`. A thin
    /// shim over the same `hunt::run` the MCP `hunt` tool uses (decision `0017`);
    /// `--out DIR` additionally drops a self-contained reproducer bundle per
    /// finding.
    Hunt(HuntCommand),
}

/// The `anvil hunt` arguments — the CLI projection of `hunt::HuntRequest`.
#[derive(Parser, Debug)]
struct HuntCommand {
    /// Base seed of the sweep (it fuzzes `seed .. seed + seeds`).
    #[arg(long, default_value_t = 0)]
    seed: u64,

    /// Number of consecutive seeds to fuzz.
    #[arg(long, default_value_t = 16, value_parser = clap::value_parser!(u32).range(1..))]
    seeds: u32,

    /// Knob profile: a full `Config` JSON (as emitted by `anvil --dump-config`).
    /// Omit for defaults. The sweep stamps each seed into it.
    #[arg(long)]
    config: Option<PathBuf>,

    /// A curated knob preset, layered on `--config` exactly as the top-level
    /// `--profile` is. The GitHub Action's `profile` input is this flag.
    #[arg(long)]
    profile: Option<String>,

    /// Vetted downstream tools to run (repeat the flag or comma-separate;
    /// default `verilator,yosys`). A fixed allow-list — no arbitrary binaries.
    #[arg(long, value_enum, value_delimiter = ',')]
    tools: Vec<AcceptanceTool>,

    /// Yosys synthesis mode when `yosys` is selected.
    #[arg(long, value_enum, default_value_t = YosysMode::WithoutAbc)]
    yosys_mode: YosysMode,

    /// Do not auto-minimize failures (minimize is on by default).
    #[arg(long)]
    no_minimize: bool,

    /// Per-failure ceiling on minimize oracle (`validate`) evaluations.
    #[arg(long, default_value_t = 200, value_parser = clap::value_parser!(u32).range(1..))]
    budget: u32,

    /// Also run the cross-simulator agreement check (iverilog vs verilator) on
    /// each downstream-clean artifact; a post-reset trace mismatch is a finding.
    #[arg(long)]
    diff_sim: bool,

    /// Compare the selected tools' acceptance results. A disagreement reports
    /// `detection=acceptance_divergence` with the per-tool verdicts. Tool deadlines
    /// stay separate. Disagreement and timeout findings keep the original artifact.
    #[arg(long)]
    divergence: bool,

    /// Write a self-contained reproducer bundle directory per finding under DIR
    /// (the human-CLI convenience). Omit to report findings without on-disk
    /// bundles — the MCP `hunt` tool always omits it and serves artifacts from
    /// its cache instead.
    #[arg(long)]
    out: Option<PathBuf>,
}

fn write_stdout(args: std::fmt::Arguments<'_>) -> io::Result<()> {
    let mut output = io::stdout().lock();
    match output.write_fmt(args).and_then(|()| output.flush()) {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    init_tracing(&cli)?;

    // BUG-HUNT-ORCHESTRATION.2d — subcommand dispatch (ANVIL's first subcommand).
    // When no subcommand is given (`cli.command == None`), the historical
    // flat-flag generate path below runs entirely unchanged ⇒ byte-identical
    // default (`snapshots` / `book_examples` untouched).
    if let Some(Commands::Hunt(hunt)) = &cli.command {
        return run_hunt_command(hunt);
    }

    // PHASE-9-MULTI-ARTIFACT-UMBRELLA.2c — lane dispatch.
    //
    // `--artifact dut` (the default) falls through to the historical
    // DUT lane path below, BYTE-IDENTICAL to today's behaviour
    // (`BOOK-EXAMPLES-RUNNABLE` + every CI gate depend on this).
    // `--artifact microdesign` and `--artifact frontend` short-circuit
    // here into the umbrella's trait-dispatched path.
    if cli.artifact != ArtifactKind::Dut {
        return run_non_dut_lane(&cli);
    }

    let base = if let Some(path) = &cli.config {
        let text = std::fs::read_to_string(path)?;
        serde_json::from_str::<Config>(&text)?
    } else {
        Config::default()
    };
    // KNOB-ERGONOMICS-AND-PRESETS.2b.1 — one shared resolver (decision `0021`):
    // base (default | --config) -> --profile preset -> explicit flags -> seed,
    // then validate. With no `--profile` and no promoted flags this is exactly
    // the historical default|--config -> apply_cli_overrides -> seed path, so the
    // default DUT output stays byte-identical (`tests/snapshots.rs` untouched).
    let cfg =
        anvil::config::resolve_config(base, cli.profile.as_deref(), &cli_overrides(&cli), cli.seed)
            .map_err(|e| anyhow::anyhow!("{}", e))?;

    if cli.dump_config {
        write_stdout(format_args!("{}\n", serde_json::to_string_pretty(&cfg)?))?;
        return Ok(());
    }

    // AGENT-INTROSPECTION-MCP.3 — the introspection surface is a
    // single-artifact stdout view; reject it for multi-artifact / --out runs
    // so the contract stays unambiguous (and the default --out path stays
    // byte-identical, never reaching this surface).
    if cli.introspect && (cli.out.is_some() || cli.count != 1) {
        anyhow::bail!(
            "--introspect requires a single-artifact stdout run (omit --out and use --count 1)"
        );
    }
    if cfg.output_assignment_include && cli.out.is_none() && !cli.introspect {
        anyhow::bail!(
            "--output-assignment-include requires --out DIR to write the companion header"
        );
    }

    info!(seed = cli.seed, count = cli.count, "🚀 anvil start");
    let mut gen = Generator::new(cfg.clone());
    let hierarchical = cfg.effective_hierarchy_depth_range().is_some();

    match (&cli.out, cli.count) {
        (None, 1) => {
            if hierarchical {
                let design = gen.generate_design();
                anvil::ir::validate::validate_design(&design)
                    .map_err(|e| anyhow::anyhow!("{}", e))?;
                if cli.introspect {
                    let doc = anvil::introspect::design_document(cli.seed, &cfg, &design);
                    write_stdout(format_args!("{}\n", doc.to_json_pretty()?))?;
                } else {
                    let design_metrics = anvil::metrics::compute_design(&design);
                    write_stdout(format_args!(
                        "{}",
                        anvil::emit::to_sv_design_versioned(&design, cfg.sv_version)
                    ))?;
                    if cli.metrics {
                        eprintln!("{}", serde_json::to_string_pretty(&design_metrics)?);
                        for (_, metrics) in anvil::metrics::compute_design_modules(&design) {
                            eprintln!("{}", serde_json::to_string_pretty(&metrics)?);
                        }
                    }
                }
            } else {
                let m = gen.generate_module();
                if cli.introspect {
                    let doc = anvil::introspect::module_document(cli.seed, &cfg, &m);
                    write_stdout(format_args!("{}\n", doc.to_json_pretty()?))?;
                } else {
                    let metrics = anvil::metrics::compute(&m);
                    write_stdout(format_args!(
                        "{}",
                        anvil::emit::to_sv_versioned(&m, cfg.sv_version)
                    ))?;
                    if cli.metrics {
                        eprintln!("{}", serde_json::to_string_pretty(&metrics)?);
                    }
                }
            }
        }
        (Some(dir), n) => {
            std::fs::create_dir_all(dir)?;
            if hierarchical && cfg.group_design_modules {
                std::fs::create_dir_all(dir.join(anvil::manifest::GROUPED_DESIGN_DIR))?;
            }
            // Stream the manifest array element-by-element so peak
            // metadata memory stays O(1) in `--count` instead of
            // O(`--count`) (`WORKLOAD-MEMORY-SAFETY.2`). The `.sv` files
            // were already streamed (generate → emit → write → drop);
            // the leak was the accumulate-then-`to_string_pretty`
            // metadata `Vec`. Output is byte-identical — proven by
            // `anvil::manifest`'s `streamed_matches_reference` test.
            let seed = cli.seed;
            let metrics_to_stderr = cli.metrics;
            // WORKLOAD-MEMORY-SAFETY.4 — opt-in internal RAM/RSS governor.
            // Disabled by default (`check()` short-circuits to `None`
            // before any OS read), so the default `--out` loop is
            // byte-identical and consumes RNG identically. When armed it
            // is sampled BETWEEN units (decline-to-start-more), never
            // mid-cone — it stops the run cleanly rather than mutilating
            // a built module.
            let guard = anvil::mem_guard::MemGuard::from_config(&cfg);
            let mut scalars = serde_json::Map::new();
            scalars.insert("seed".to_string(), serde_json::json!(seed));
            scalars.insert("config".to_string(), serde_json::to_value(&cfg)?);
            if cfg.output_assignment_include {
                let grouped = hierarchical && cfg.group_design_modules;
                let relative = anvil::manifest::output_assignment_header_path(grouped);
                std::fs::write(
                    dir.join(&relative),
                    anvil::emit::OUTPUT_ASSIGNMENT_HEADER_SOURCE,
                )?;
                scalars.insert("include_files".to_string(), serde_json::json!([relative]));
            }
            let manifest_file =
                std::io::BufWriter::new(std::fs::File::create(dir.join("manifest.json"))?);
            let write_result: std::io::Result<()> = if hierarchical {
                let mut design_index = 0usize;
                anvil::manifest::write_streamed_manifest(
                    manifest_file,
                    &scalars,
                    "designs",
                    std::iter::from_fn(|| {
                        if design_index >= n {
                            return None;
                        }
                        // Governor checkpoint: abort before starting the
                        // next design if a prior one ballooned us past the
                        // ceiling (WORKLOAD-MEMORY-SAFETY.4).
                        if let Some(reason) = guard.check() {
                            return Some(Err(std::io::Error::new(
                                std::io::ErrorKind::OutOfMemory,
                                anvil::mem_guard::abort_message(&reason, seed, &cfg),
                            )));
                        }
                        let idx = design_index;
                        design_index += 1;
                        Some((|| -> std::io::Result<serde_json::Value> {
                            let design = gen.generate_design();
                            anvil::ir::validate::validate_design(&design)
                                .map_err(|e| std::io::Error::other(e.to_string()))?;
                            let design_metrics = anvil::metrics::compute_design(&design);
                            let grouped_sv_path = cfg
                                .group_design_modules
                                .then(|| anvil::manifest::grouped_design_sv_path(&design.top));
                            if let Some(path) = &grouped_sv_path {
                                let file = std::fs::File::create(dir.join(path))?;
                                anvil::emit::write_sv_design_versioned(
                                    &design,
                                    cfg.sv_version,
                                    std::io::BufWriter::new(file),
                                )?;
                            }
                            let mut modules = Vec::new();
                            for (module, metrics) in anvil::metrics::compute_design_modules(&design)
                            {
                                let fname = if let Some(path) = &grouped_sv_path {
                                    path.clone()
                                } else {
                                    let name = format!("{}.sv", module.name);
                                    std::fs::write(
                                        dir.join(&name),
                                        anvil::emit::to_sv_in_design_versioned(
                                            module,
                                            &design,
                                            cfg.sv_version,
                                        ),
                                    )?;
                                    name
                                };
                                modules.push(serde_json::json!({
                                    "file": fname,
                                    "name": module.name,
                                    "metrics": metrics,
                                }));
                                if metrics_to_stderr {
                                    if let Ok(s) = serde_json::to_string_pretty(&metrics) {
                                        eprintln!("{s}");
                                    }
                                }
                            }
                            if metrics_to_stderr {
                                if let Ok(s) = serde_json::to_string_pretty(&design_metrics) {
                                    eprintln!("{s}");
                                }
                            }
                            let mut entry = serde_json::json!({
                                "index": idx,
                                "top": design.top,
                                "metrics": design_metrics,
                                "modules": modules,
                            });
                            if let Some(path) = grouped_sv_path {
                                entry["grouped_sv_path"] = serde_json::json!(path);
                            }
                            Ok(entry)
                        })())
                    }),
                )
            } else {
                let mut i = 0usize;
                anvil::manifest::write_streamed_manifest(
                    manifest_file,
                    &scalars,
                    "modules",
                    std::iter::from_fn(|| {
                        if i >= n {
                            return None;
                        }
                        // Governor checkpoint: abort before starting the
                        // next module if a prior one ballooned us past the
                        // ceiling (WORKLOAD-MEMORY-SAFETY.4).
                        if let Some(reason) = guard.check() {
                            return Some(Err(std::io::Error::new(
                                std::io::ErrorKind::OutOfMemory,
                                anvil::mem_guard::abort_message(&reason, seed, &cfg),
                            )));
                        }
                        let idx = i;
                        i += 1;
                        Some((|| -> std::io::Result<serde_json::Value> {
                            let m = gen.generate_module();
                            let metrics = anvil::metrics::compute(&m);
                            let fname = format!("mod_{}_{:04}.sv", seed, idx);
                            std::fs::write(
                                dir.join(&fname),
                                anvil::emit::to_sv_versioned(&m, cfg.sv_version),
                            )?;
                            if metrics_to_stderr {
                                if let Ok(s) = serde_json::to_string_pretty(&metrics) {
                                    eprintln!("{s}");
                                }
                            }
                            Ok(serde_json::json!({
                                "file": fname,
                                "name": m.name,
                                "metrics": metrics,
                            }))
                        })())
                    }),
                )
            };
            if let Err(e) = write_result {
                if e.kind() == std::io::ErrorKind::OutOfMemory {
                    // Clean governor abort (WORKLOAD-MEMORY-SAFETY.4):
                    // deterministic non-zero exit code 99 (matching
                    // scripts/ram_guard.sh's convention) plus the
                    // seed + effective-knobs message on stderr.
                    eprintln!("{e}");
                    std::process::exit(99);
                }
                return Err(e.into());
            }
        }
        (None, _) => {
            anyhow::bail!("--out is required when --count > 1");
        }
    }

    info!("✅ anvil done");
    Ok(())
}

/// Build a [`HuntRequest`](anvil::hunt::HuntRequest) from the `anvil hunt`
/// arguments — the CLI projection. Factored out of [`run_hunt_command`] so the
/// argument mapping is unit-testable without running a tool. Configuration
/// starts from `--config` or defaults, then applies `--profile` and `--seed`.
/// [`ValidateOptions::default`] resolves the sandbox through
/// [`anvil::paths::sandbox_root`]. `--out` selects the on-disk `bundle_root`,
/// and an empty `--tools` falls back to `verilator` and `yosys`.
fn build_hunt_request(args: &HuntCommand) -> anyhow::Result<anvil::hunt::HuntRequest> {
    let base = match &args.config {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("read config {}", path.display()))?;
            serde_json::from_str::<Config>(&text)
                .with_context(|| format!("parse config {}", path.display()))?
        }
        None => Config::default(),
    };
    // The same resolver the top-level command uses, so a preset layers the same way.
    // With no profile this is the seed stamp and `validate` it always was.
    let cfg = anvil::config::resolve_config(
        base,
        args.profile.as_deref(),
        &anvil::config::Overrides::default(),
        args.seed,
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;

    let tools = if args.tools.is_empty() {
        ValidateOptions::default().tools
    } else {
        args.tools.clone()
    };

    Ok(anvil::hunt::HuntRequest {
        base_seed: args.seed,
        seeds: args.seeds,
        config: cfg,
        validate: ValidateOptions {
            tools,
            yosys_mode: args.yosys_mode,
            ..ValidateOptions::default()
        },
        minimize: !args.no_minimize,
        max_oracle_calls: args.budget,
        diff_sim: args.diff_sim,
        // `ACCEPTANCE-DIVERGENCE-HUNTING.2d` — the acceptance-divergence axis
        // (default-off ⇒ this shim stays byte-identical unless `--divergence`).
        divergence: args.divergence,
        bundle_root: args.out.clone(),
    })
}

/// Run the `anvil hunt` subcommand (`BUG-HUNT-ORCHESTRATION.2d`): a thin shim
/// over [`anvil::hunt::run`]. It builds the request from the CLI args, runs the
/// deterministic sweep, and prints the `HuntReport` as pretty JSON to stdout.
/// The MCP `hunt` tool and this CLI are both shims over the *same* `hunt::run`
/// (decision `0017`: the CLI is never a superset of the API). `--out` directs
/// the on-disk reproducer bundle the MCP path leaves to the agent's resource
/// fetches.
fn run_hunt_command(args: &HuntCommand) -> anyhow::Result<()> {
    let req = build_hunt_request(args)?;
    let report = anvil::hunt::run(&req)?;
    write_stdout(format_args!("{}\n", serde_json::to_string_pretty(&report)?))?;
    // Stdout is the report, and the exit stays 0, so this is the one place a
    // person running it by hand sees that a check they asked for did not happen.
    if let Some(notice) = report
        .summary
        .diff_sim
        .as_ref()
        .and_then(|d| d.not_run_notice(&report.verdicts))
    {
        eprintln!("anvil hunt: {notice}");
    }
    for notice in report.tools_not_run_notices() {
        eprintln!("anvil hunt: {notice}");
    }
    Ok(())
}

/// Wire a `tracing` subscriber. Output is deterministic: no timestamps,
/// no thread IDs, no ANSI colours — just `LEVEL module::path message`
/// (plus any structured fields). This keeps trace output diffable
/// across runs with the same `(seed, knobs)`.
/// PHASE-9-MULTI-ARTIFACT-UMBRELLA.2c — dispatch to the
/// microdesign / frontend lanes via the `ArtifactLane` trait.
///
/// Called only when `cli.artifact != Dut`. The DUT path stays
/// byte-identical to today's invocation pattern (the load-bearing
/// `BOOK-EXAMPLES-RUNNABLE` + CI-gate contract).
///
/// Emits the lane's `.sv` to stdout (or to `<out>/<top>.sv` if
/// `--out` is set) and the lane's elaborated-facts JSON manifest to
/// stderr (or to `<out>/<top>.json` if `--out` is set). Lane-scoped
/// knobs come from `--lane-n-params` (default 5) and
/// `--lane-n-children` (default 2; frontend only).
fn run_non_dut_lane(cli: &Cli) -> anyhow::Result<()> {
    let lane: Box<dyn ArtifactLane> = match cli.artifact {
        ArtifactKind::Dut => unreachable!("dispatched only when !Dut"),
        ArtifactKind::Microdesign => Box::new(MicrodesignLane::new(cli.lane_n_params)),
        ArtifactKind::Frontend => {
            Box::new(FrontendLane::new(cli.lane_n_params, cli.lane_n_children))
        }
    };
    if cli.count != 1 {
        anyhow::bail!("--artifact {} requires --count 1", lane.name());
    }
    info!(
        seed = cli.seed,
        artifact = ?cli.artifact,
        lane = lane.name(),
        "🚀 anvil start (non-DUT lane)"
    );
    let artifact = lane
        .generate(cli.seed)
        .map_err(|e| anyhow::anyhow!("lane {} generate failed: {:?}", lane.name(), e))?;
    match &cli.out {
        None => {
            // SV → stdout (matches the historical DUT default
            // behaviour for `count == 1` and no `--out`).
            write_stdout(format_args!("{}", artifact.sv))?;
            // Manifest → stderr so it doesn't contaminate stdout
            // pipelines.
            if let Some(manifest) = &artifact.manifest {
                eprintln!("{}", manifest);
            }
        }
        Some(dir) => {
            std::fs::create_dir_all(dir)?;
            // The filename stem is the lane builder's own top name
            // (`LaneArtifact::top`) — never re-parsed from the SV
            // text, which named the frontend lane's files after its
            // first-emitted child stub (`LANE-OUT-FILENAME.1`).
            let top = &artifact.top;
            std::fs::write(dir.join(format!("{top}.sv")), &artifact.sv)?;
            if let Some(manifest) = &artifact.manifest {
                std::fs::write(dir.join(format!("{top}.json")), manifest)?;
            }
        }
    }
    Ok(())
}

fn init_tracing(cli: &Cli) -> anyhow::Result<()> {
    use tracing_subscriber::fmt;
    // Enable super-verbose `trace_verbose!` events at --trace debug.
    anvil::set_trace_debug(cli.trace.debug_verbose());
    let filter = cli.trace.to_level_filter();
    let builder = fmt()
        .with_max_level(filter)
        .with_target(true)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_ansi(false)
        .without_time();
    if let Some(path) = &cli.trace_file {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)?;
        builder.with_writer(std::sync::Mutex::new(file)).init();
    } else {
        builder.with_writer(std::io::stderr).init();
    }
    Ok(())
}

fn cli_overrides(cli: &Cli) -> anvil::config::Overrides {
    let child_instances_per_module_by_depth =
        (!cli.child_instances_per_depth.is_empty()).then(|| {
            cli.child_instances_per_depth
                .iter()
                .map(|entry| (entry.depth, entry.range))
                .collect::<BTreeMap<_, _>>()
        });
    anvil::config::Overrides {
        min_inputs: cli.min_inputs,
        max_inputs: cli.max_inputs,
        min_outputs: cli.min_outputs,
        max_outputs: cli.max_outputs,
        min_width: cli.min_width,
        max_width: cli.max_width,
        max_depth: cli.max_depth,
        terminal_reuse_prob: cli.terminal_reuse_prob,
        constant_prob: cli.constant_prob,
        signed_arithmetic_prob: cli.signed_arithmetic_prob,
        guarded_arithmetic_prob: cli.guarded_arithmetic_prob,
        extended_logic_prob: cli.extended_logic_prob,
        bit_query_prob: cli.bit_query_prob,
        flop_prob: cli.flop_prob,
        share_prob: cli.share_prob,
        max_flops_per_module: cli.max_flops_per_module,
        min_mux_arms: cli.min_mux_arms,
        max_mux_arms: cli.max_mux_arms,
        flop_qfeedback_prob: cli.flop_qfeedback_prob,
        flop_sync_reset_prob: cli.flop_sync_reset_prob,
        flop_resetless_prob: cli.flop_resetless_prob,
        flop_enable_prob: cli.flop_enable_prob,
        active_high_reset: cli.active_high_reset.then_some(true),
        falling_edge_clock: cli.falling_edge_clock.then_some(true),
        flop_mux_encoding_prob: cli.flop_mux_encoding_prob,
        min_gate_arity: cli.min_gate_arity,
        max_gate_arity: cli.max_gate_arity,
        comb_mux_prob: cli.comb_mux_prob,
        comb_mux_encoding_prob: cli.comb_mux_encoding_prob,
        construction_strategy: cli.construction_strategy,
        identity_mode: if cli.no_full_factorization {
            Some(IdentityMode::Relaxed)
        } else if cli.full_factorization {
            Some(IdentityMode::NodeId)
        } else {
            cli.identity_mode
        },
        sv_version: cli.sv_version,
        graph_first_pool_size: cli.graph_first_pool_size,
        coefficient_prob: cli.coefficient_prob,
        min_coefficient: cli.min_coefficient,
        max_coefficient: cli.max_coefficient,
        gate_bitwise_weight: cli.gate_bitwise_weight,
        gate_arith_weight: cli.gate_arith_weight,
        gate_struct_weight: cli.gate_struct_weight,
        gate_compare_weight: cli.gate_compare_weight,
        gate_reduce_weight: cli.gate_reduce_weight,
        const_shift_amount_prob: cli.const_shift_amount_prob,
        min_shift_amount: cli.min_shift_amount,
        max_shift_amount: cli.max_shift_amount,
        gate_shift_weight: cli.gate_shift_weight,
        const_comparand_prob: cli.const_comparand_prob,
        min_comparand: cli.min_comparand,
        max_comparand: cli.max_comparand,
        priority_encoder_prob: cli.priority_encoder_prob,
        case_mux_prob: cli.case_mux_prob,
        enum_case_outputs: cli.enum_case_outputs.then_some(true),
        casez_mux_prob: cli.casez_mux_prob,
        dynamic_decision_operand_prob: cli.dynamic_decision_operand_prob,
        slice_read_source_prob: cli.slice_read_source_prob,
        for_fold_prob: cli.for_fold_prob,
        max_ast_instances: cli.max_ast_instances,
        mux_arm_duplication_rate: cli.mux_arm_duplication_rate,
        operand_duplication_rate: cli.operand_duplication_rate,
        factorization_level: if cli.no_full_factorization {
            Some(FactorizationLevel::None)
        } else if cli.full_factorization {
            Some(FactorizationLevel::EGraph)
        } else {
            cli.factorization_level
        },
        hierarchy_depth: cli.hierarchy_depth,
        num_leaf_modules: cli.num_leaf_modules,
        num_child_instances: cli.num_child_instances,
        hierarchy_child_source_mode: cli.hierarchy_child_source_mode,
        min_hierarchy_depth: cli.min_hierarchy_depth,
        max_hierarchy_depth: cli.max_hierarchy_depth,
        min_child_instances_per_module: cli.min_child_instances_per_module,
        max_child_instances_per_module: cli.max_child_instances_per_module,
        child_instances_per_module_by_depth,
        hierarchy_sibling_route_prob: cli.hierarchy_sibling_route_prob,
        hierarchy_registered_sibling_route_prob: cli.hierarchy_registered_sibling_route_prob,
        hierarchy_registered_sibling_mixed_support_prob: cli
            .hierarchy_registered_sibling_mixed_support_prob,
        hierarchy_registered_child_input_cone_prob: cli.hierarchy_registered_child_input_cone_prob,
        hierarchy_child_input_cone_prob: cli.hierarchy_child_input_cone_prob,
        hierarchy_parent_cone_instance_prob: cli.hierarchy_parent_cone_instance_prob,
        max_parent_cone_instances_per_module: cli.max_parent_cone_instances_per_module,
        hierarchy_parent_flop_prob: cli.hierarchy_parent_flop_prob,
        max_rss_mb: cli.max_rss_mb,
        ram_abort_pct: cli.ram_abort_pct,
        // KNOB-ERGONOMICS-AND-PRESETS.2b.1 — the 16 promoted knobs. The four
        // dedup/identity bools are `SetTrue` flags ⇒ map a present flag to
        // `Some(true)` and an absent flag to `None` (so it never clobbers a
        // preset / config value with a spurious `false`).
        function_emit_prob: cli.function_emit_prob,
        generate_loop_emit_prob: cli.generate_loop_emit_prob,
        inline_genvar: cli.inline_genvar.then_some(true),
        bare_generate: cli.bare_generate.then_some(true),
        task_emit_prob: cli.task_emit_prob,
        cone_function_emit_prob: cli.cone_function_emit_prob,
        multi_output_task_emit_prob: cli.multi_output_task_emit_prob,
        mux_if_emit_prob: cli.mux_if_emit_prob,
        case_mux_if_emit_prob: cli.case_mux_if_emit_prob,
        casez_mux_if_emit_prob: cli.casez_mux_if_emit_prob,
        nested_generate_loop_emit_prob: cli.nested_generate_loop_emit_prob,
        unique_case_prob: cli.unique_case_prob,
        priority_case_prob: cli.priority_case_prob,
        if_chain_qualifier: cli.if_chain_qualifier,
        soft_union_slice_prob: cli.soft_union_slice_prob,
        width_parameterization_prob: cli.width_parameterization_prob,
        width_parameter_type: cli.width_parameter_type,
        positional_param_overrides: cli.positional_param_overrides.then_some(true),
        defparam_overrides: cli.defparam_overrides.then_some(true),
        non_ansi_ports: cli.non_ansi_ports.then_some(true),
        two_state_outputs: cli.two_state_outputs.then_some(true),
        integer_output_type: cli.integer_output_type,
        instance_connection_style: cli.instance_connection_style,
        instance_arrays: cli.instance_arrays.then_some(true),
        group_design_modules: cli.group_design_modules.then_some(true),
        gate_primitives: cli.gate_primitives.then_some(true),
        no_port_module: cli.no_port_module.then_some(true),
        aggregate_prob: cli.aggregate_prob,
        aggregate_array_prob: cli.aggregate_array_prob,
        direct_packed_array_ports: cli.direct_packed_array_ports.then_some(true),
        memory_prob: cli.memory_prob,
        memory_form: cli.memory_form,
        output_generate_form: cli.output_generate_form,
        unbased_output_select: cli.unbased_output_select.then_some(true),
        packed_union_output_drives: cli.packed_union_output_drives.then_some(true),
        output_bits_width: cli.output_bits_width.then_some(true),
        package_power_widths: cli.package_power_widths.then_some(true),
        output_assignment_macros: cli.output_assignment_macros.then_some(true),
        output_assignment_include: cli.output_assignment_include.then_some(true),
        module_compilation_directives: cli.module_compilation_directives.then_some(true),
        keep_gate_signal: cli.keep_gate_signal.then_some(true),
        fsm_prob: cli.fsm_prob,
        fsm_mealy_prob: cli.fsm_mealy_prob,
        fsm_state_enum: cli.fsm_state_enum.then_some(true),
        multi_clock_prob: cli.multi_clock_prob,
        cdc_synchronizer_stages: cli.cdc_synchronizer_stages,
        hierarchy_module_dedup: cli.hierarchy_module_dedup.then_some(true),
        hierarchy_semantic_module_dedup: cli.hierarchy_semantic_module_dedup.then_some(true),
        hierarchy_sequential_module_dedup: cli.hierarchy_sequential_module_dedup.then_some(true),
        bisimulation_flop_merge: cli.bisimulation_flop_merge.then_some(true),
        steer: cli.steer.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- BUG-HUNT-ORCHESTRATION.2d: the `anvil hunt` subcommand --------------

    /// The historical flat-flag invocation parses with **no** subcommand, so the
    /// existing generate path runs unchanged — the byte-identical-default guard
    /// at the parse level.
    #[test]
    fn flat_default_invocation_has_no_subcommand() {
        let cli = Cli::parse_from(["anvil", "--seed", "42"]);
        assert!(cli.command.is_none());
        assert_eq!(cli.seed, 42);
    }

    #[test]
    fn single_artifact_lanes_reject_other_counts() {
        for lane in ["microdesign", "frontend"] {
            for count in ["0", "2"] {
                let cli = Cli::parse_from(["anvil", "--artifact", lane, "--count", count]);
                let error = run_non_dut_lane(&cli).expect_err("unsupported artifact count");
                assert_eq!(
                    error.to_string(),
                    format!("--artifact {lane} requires --count 1")
                );
            }
        }
    }

    // --- KNOB-ERGONOMICS-AND-PRESETS.2b.1: promoted CLI flags + --profile -----

    /// A promoted prob flag flows into `Overrides` when passed, and stays `None`
    /// (never clobbers) when absent; the `--profile` value is captured.
    #[test]
    fn promoted_prob_flag_and_profile_parse_into_overrides() {
        let cli = Cli::parse_from([
            "anvil",
            "--profile",
            "structured-emission-max",
            "--function-emit-prob",
            "1.0",
        ]);
        assert_eq!(cli.profile.as_deref(), Some("structured-emission-max"));
        let o = cli_overrides(&cli);
        assert_eq!(o.function_emit_prob, Some(1.0));
        // an un-passed promoted knob stays None
        assert_eq!(o.memory_prob, None);
    }

    /// COVERAGE-STEERED-GENERATION.2c.1 — repeatable `--steer KEY=WEIGHT` parses
    /// into `Overrides.steer` and resolves into `Config.steering` (knob name →
    /// per_knob, category → per_category); no `--steer` ⇒ empty steering.
    #[test]
    fn steer_flag_parses_and_resolves_into_steering() {
        let cli = Cli::parse_from(["anvil", "--steer", "state=4.0", "--steer", "flop_prob=2.0"]);
        let o = cli_overrides(&cli);
        assert_eq!(
            o.steer,
            vec![("state".to_string(), 4.0), ("flop_prob".to_string(), 2.0)]
        );
        let cfg =
            anvil::config::resolve_config(anvil::config::Config::default(), None, &o, 1).unwrap();
        assert_eq!(cfg.steering.per_category.get("state"), Some(&4.0));
        assert_eq!(cfg.steering.per_knob.get("flop_prob"), Some(&2.0));

        // No --steer ⇒ empty steer vec ⇒ empty steering (DUT byte-identical).
        let plain = cli_overrides(&Cli::parse_from(["anvil", "--seed", "1"]));
        assert!(plain.steer.is_empty());
    }

    #[test]
    fn parse_steer_arg_accepts_pair_and_rejects_malformed() {
        assert_eq!(
            parse_steer_arg("state=4.0").unwrap(),
            ("state".to_string(), 4.0)
        );
        // trims whitespace.
        assert_eq!(
            parse_steer_arg(" flop_prob = 0.5 ").unwrap(),
            ("flop_prob".to_string(), 0.5)
        );
        // missing '=' and a non-numeric weight both error (CLI-time).
        assert!(parse_steer_arg("state").is_err());
        assert!(parse_steer_arg("state=high").is_err());
        assert!(parse_steer_arg("=4.0").is_err());
    }

    /// A `SetTrue` dedup bool maps to `Some(true)` only when present, else `None`
    /// (so it never overrides a preset/config value with a spurious `false`).
    #[test]
    fn promoted_dedup_bool_flag_maps_to_some_true_only_when_present() {
        let on = Cli::parse_from(["anvil", "--hierarchy-module-dedup"]);
        assert_eq!(cli_overrides(&on).hierarchy_module_dedup, Some(true));

        let off = Cli::parse_from(["anvil", "--seed", "1"]);
        assert_eq!(cli_overrides(&off).hierarchy_module_dedup, None);
        assert_eq!(cli_overrides(&off).bisimulation_flop_merge, None);
    }

    /// `anvil hunt` with every flag set parses into the expected `HuntCommand`.
    #[test]
    fn hunt_subcommand_parses_all_flags() {
        let cli = Cli::parse_from([
            "anvil",
            "hunt",
            "--seed",
            "5",
            "--seeds",
            "3",
            "--tools",
            "verilator,iverilog",
            "--yosys-mode",
            "both",
            "--no-minimize",
            "--budget",
            "10",
            "--diff-sim",
            "--divergence",
            "--out",
            "anvil-hunt",
        ]);
        let Some(Commands::Hunt(h)) = cli.command else {
            panic!("expected a hunt subcommand");
        };
        assert_eq!(h.seed, 5);
        assert_eq!(h.seeds, 3);
        assert_eq!(
            h.tools,
            vec![AcceptanceTool::Verilator, AcceptanceTool::Iverilog]
        );
        assert_eq!(h.yosys_mode, YosysMode::Both);
        assert!(h.no_minimize);
        assert_eq!(h.budget, 10);
        assert!(h.diff_sim);
        assert!(h.divergence);
        assert_eq!(h.out, Some(PathBuf::from("anvil-hunt")));
    }

    /// `anvil hunt` with no flags carries the documented defaults (seed 0,
    /// 16 seeds, minimize on, budget 200, no diff-sim, no bundle, default tools).
    #[test]
    fn hunt_subcommand_defaults() {
        let cli = Cli::parse_from(["anvil", "hunt"]);
        let Some(Commands::Hunt(h)) = cli.command else {
            panic!("expected a hunt subcommand");
        };
        assert_eq!(h.seed, 0);
        assert_eq!(h.seeds, 16);
        assert!(h.tools.is_empty()); // empty ⇒ the verilator+yosys default at build time
        assert_eq!(h.yosys_mode, YosysMode::WithoutAbc);
        assert!(!h.no_minimize);
        assert_eq!(h.budget, 200);
        assert!(!h.diff_sim);
        assert!(!h.divergence);
        assert!(h.out.is_none());
    }

    /// `--seeds 0` is rejected by the clap range (the sweep must fuzz ≥ 1 seed).
    #[test]
    fn hunt_rejects_zero_seeds() {
        assert!(Cli::try_parse_from(["anvil", "hunt", "--seeds", "0"]).is_err());
    }

    /// The arg → `HuntRequest` mapping (no tool run): the seed is stamped into
    /// the knob profile, an empty `--tools` becomes the `verilator`+`yosys`
    /// default, `--no-minimize`/`--budget`/`--diff-sim`/`--out` map through.
    #[test]
    /// The preset layers the way it does on the top-level command, and the sweep's
    /// seed still wins.
    fn hunt_profile_layers_like_the_top_level_flag() {
        let cli = Cli::try_parse_from([
            "anvil",
            "hunt",
            "--seed",
            "9",
            "--profile",
            "arithmetic-heavy",
        ])
        .expect("parse");
        let Some(Commands::Hunt(args)) = cli.command else {
            panic!("expected the hunt subcommand");
        };
        let req = build_hunt_request(&args).expect("build request");
        let expected = anvil::config::resolve_config(
            Config::default(),
            Some("arithmetic-heavy"),
            &anvil::config::Overrides::default(),
            9,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_string(&req.config).unwrap(),
            serde_json::to_string(&expected).unwrap()
        );
        assert_ne!(
            serde_json::to_string(&req.config).unwrap(),
            serde_json::to_string(&Config {
                seed: 9,
                ..Config::default()
            })
            .unwrap(),
            "the preset changed nothing"
        );
    }

    #[test]
    fn build_hunt_request_maps_args_to_request() {
        let args = HuntCommand {
            seed: 9,
            seeds: 4,
            config: None,
            profile: None,
            tools: vec![], // empty ⇒ the default tool set
            yosys_mode: YosysMode::Both,
            no_minimize: true,
            budget: 12,
            diff_sim: true,
            divergence: true,
            out: Some(PathBuf::from("anvil-hunt-out")),
        };
        let req = build_hunt_request(&args).expect("build request");
        assert_eq!(req.base_seed, 9);
        assert_eq!(req.seeds, 4);
        assert_eq!(req.config.seed, 9); // the sweep seed is stamped into the profile
        assert_eq!(req.validate.tools, ValidateOptions::default().tools);
        assert_eq!(req.validate.yosys_mode, YosysMode::Both);
        assert!(!req.minimize); // --no-minimize
        assert_eq!(req.max_oracle_calls, 12);
        assert!(req.diff_sim);
        assert!(req.divergence); // --divergence
        assert_eq!(req.bundle_root, Some(PathBuf::from("anvil-hunt-out")));
    }

    #[test]
    fn identity_mode_cli_parses_directly() {
        let cli = Cli::parse_from(["anvil", "--identity-mode", "relaxed"]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.identity_mode, Some(IdentityMode::Relaxed));
        assert_eq!(overrides.factorization_level, None);
    }

    #[test]
    fn full_factorization_alias_sets_identity_mode_and_egraph_request() {
        let cli = Cli::parse_from(["anvil", "--full-factorization"]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.identity_mode, Some(IdentityMode::NodeId));
        assert_eq!(
            overrides.factorization_level,
            Some(FactorizationLevel::EGraph)
        );
    }

    #[test]
    fn no_full_factorization_alias_sets_relaxed_and_none() {
        let cli = Cli::parse_from(["anvil", "--no-full-factorization"]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.identity_mode, Some(IdentityMode::Relaxed));
        assert_eq!(
            overrides.factorization_level,
            Some(FactorizationLevel::None)
        );
    }

    #[test]
    fn explicit_factorization_level_still_parses_directly() {
        let cli = Cli::parse_from(["anvil", "--factorization-level", "peephole"]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.identity_mode, None);
        assert_eq!(
            overrides.factorization_level,
            Some(FactorizationLevel::Peephole)
        );
    }

    #[test]
    fn newly_exposed_cli_knobs_round_trip_into_overrides() {
        let cli = Cli::parse_from([
            "anvil",
            "--terminal-reuse-prob",
            "0.25",
            "--constant-prob",
            "0.4",
            "--gate-bitwise-weight",
            "9",
            "--gate-arith-weight",
            "8",
            "--gate-struct-weight",
            "7",
            "--gate-compare-weight",
            "6",
            "--gate-reduce-weight",
            "5",
            "--case-mux-prob",
            "0.2",
            "--casez-mux-prob",
            "0.3",
            "--for-fold-prob",
            "0.4",
            "--hierarchy-depth",
            "1",
            "--num-leaf-modules",
            "4",
            "--num-child-instances",
            "7",
            "--hierarchy-child-source-mode",
            "on-demand",
            "--min-hierarchy-depth",
            "2",
            "--max-hierarchy-depth",
            "3",
            "--min-child-instances-per-module",
            "2",
            "--max-child-instances-per-module",
            "5",
            "--child-instances-per-depth",
            "0=4:4",
            "--child-instances-per-depth",
            "1=2:3",
            "--hierarchy-registered-sibling-route-prob",
            "0.8",
            "--hierarchy-registered-sibling-mixed-support-prob",
            "0.7",
            "--hierarchy-registered-child-input-cone-prob",
            "0.85",
            "--hierarchy-child-input-cone-prob",
            "0.75",
            "--hierarchy-parent-cone-instance-prob",
            "0.55",
            "--max-parent-cone-instances-per-module",
            "3",
            "--hierarchy-parent-flop-prob",
            "0.6",
        ]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.terminal_reuse_prob, Some(0.25));
        assert_eq!(overrides.constant_prob, Some(0.4));
        assert_eq!(overrides.gate_bitwise_weight, Some(9));
        assert_eq!(overrides.gate_arith_weight, Some(8));
        assert_eq!(overrides.gate_struct_weight, Some(7));
        assert_eq!(overrides.gate_compare_weight, Some(6));
        assert_eq!(overrides.gate_reduce_weight, Some(5));
        assert_eq!(overrides.case_mux_prob, Some(0.2));
        assert_eq!(overrides.casez_mux_prob, Some(0.3));
        assert_eq!(overrides.for_fold_prob, Some(0.4));
        assert_eq!(overrides.hierarchy_depth, Some(1));
        assert_eq!(overrides.num_leaf_modules, Some(4));
        assert_eq!(overrides.num_child_instances, Some(7));
        assert_eq!(
            overrides.hierarchy_child_source_mode,
            Some(HierarchyChildSourceMode::OnDemand)
        );
        assert_eq!(overrides.min_hierarchy_depth, Some(2));
        assert_eq!(overrides.max_hierarchy_depth, Some(3));
        assert_eq!(overrides.min_child_instances_per_module, Some(2));
        assert_eq!(overrides.max_child_instances_per_module, Some(5));
        assert_eq!(
            overrides.child_instances_per_module_by_depth,
            Some(BTreeMap::from([
                (0, CountRange { min: 4, max: 4 }),
                (1, CountRange { min: 2, max: 3 }),
            ]))
        );
        assert_eq!(overrides.hierarchy_registered_sibling_route_prob, Some(0.8));
        assert_eq!(
            overrides.hierarchy_registered_sibling_mixed_support_prob,
            Some(0.7)
        );
        assert_eq!(
            overrides.hierarchy_registered_child_input_cone_prob,
            Some(0.85)
        );
        assert_eq!(overrides.hierarchy_child_input_cone_prob, Some(0.75));
        assert_eq!(overrides.hierarchy_parent_cone_instance_prob, Some(0.55));
        assert_eq!(overrides.max_parent_cone_instances_per_module, Some(3));
        assert_eq!(overrides.hierarchy_parent_flop_prob, Some(0.6));
    }

    #[test]
    fn memory_governor_cli_knobs_round_trip_into_overrides() {
        let cli = Cli::parse_from(["anvil", "--max-rss-mb", "8192", "--ram-abort-pct", "90"]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.max_rss_mb, Some(8192));
        assert_eq!(overrides.ram_abort_pct, Some(90));
    }

    #[test]
    fn memory_governor_defaults_to_off_when_flags_absent() {
        let cli = Cli::parse_from(["anvil", "--seed", "1"]);
        let overrides = cli_overrides(&cli);
        assert_eq!(overrides.max_rss_mb, None);
        assert_eq!(overrides.ram_abort_pct, None);
    }
}
