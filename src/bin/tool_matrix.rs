use anvil::config::{
    ConstructionStrategy, CountRange, FactorizationLevel, HierarchyChildSourceMode, IdentityMode,
    IfChainQualifier, InstanceConnectionStyle, IntegerOutputType, MemoryForm, OutputGenerateForm,
    SvVersion, WidthParameterType, STRUCTURED_EMISSION_MAX_PROB,
    STRUCTURED_EMISSION_MAX_SELECTOR_PROB,
};
// AGENT-INTROSPECTION-MCP.5.1 — the hardened downstream-tool invocations live in
// the library (`anvil::downstream`) so the agent `validate`/`minimize` tools
// reuse the same vetted command lines. `DOWNSTREAM-ADAPTER-EXPANSION.2a.3` routes
// this binary's per-unit acceptance columns through the closed `Adapter` registry
// too (`AcceptanceTool::adapter().run(&AdapterRunCx{..})`) rather than calling the
// `run_*` primitives directly — byte-identical, because each built-in adapter
// delegates verbatim to those primitives, so the serialized `ToolInvocation`
// shape (and banked reports + `--resume`) stay unchanged.
use anvil::downstream::{
    escape_for_double_quotes, run_tool, tool_verdict, tool_version, yosys_mode_slug,
    AcceptanceTool, AdapterFacts, AdapterRunCx, AdapterTarget, ToolInvocation, ToolVerdict,
    ValidateReport, YosysMode,
};
// ACCEPTANCE-DIVERGENCE-HUNTING.2c.2 — the opt-in acceptance-divergence column
// reuses the one shared detector in `anvil::divergence`: `classify_report`
// projects the per-tool invocations this binary already ran into accept/warn/
// reject verdicts and classifies any disagreement. There is one classifier (the
// hunt loop shares it); this binary adds no second copy.
use anvil::divergence::{self, DivergenceReport};
// BUG-HUNT-ORCHESTRATION.2a — the per-module diff-sim run+compare pipeline
// (the `DiffSimReport` + the SV-text-driven testbench + the dual-simulator
// run+compare) now lives in `anvil::diff_sim` so the bug-hunt loop (decision
// `0018`) and the acceptance-divergence lane reuse the same hardened surface.
// This binary `use`s the report type; the serialized shape is unchanged.
use anvil::diff_sim::DiffSimReport;
use anvil::downstream::netlist_equiv::{
    self, Instruments, NetlistEquivReport, NetlistEquivSummary,
};
use anvil::metrics::{DesignMetrics, Metrics};
use anvil::{Config, Design, Generator, GeneratorCheckpoint};
use anyhow::{bail, ensure, Context, Result};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const PHASE1_MIN_TOTAL_MODULES: usize = 1000;
const PHASE2_SHARE_MIN_TOTAL_MODULES: usize = 216;
const PHASE3_STRUCTURED_MIN_TOTAL_MODULES: usize = 210;
const PHASE4_HIERARCHY_MIN_DESIGNS_PER_SCENARIO: usize = 4;
const SIGNOFF_KNOB_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const SV_VERSION_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 2;
const FUNCTION_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const CONE_FUNCTION_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const MULTI_OUTPUT_TASK_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const CASEZ_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const EMIT_SURFACE_INTERACTION_MIN_UNITS_PER_SCENARIO: usize = 4;
const NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
const SLICE_READ_SOURCE_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;

/// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — the number of
/// distinct emit-projections that must co-occur in one accepted module for
/// the **strong** interaction fact: **every non-version-gated surface**.
///
/// **`8 → 9` at `STRUCTURED-EMISSION-EXPANSION-2.1b.5`, on measurement rather than
/// on symmetry.** `.1b.2` added the tenth surface's `emitted_*` boolean and
/// deliberately left it out of [`distinct_emit_surfaces`], because enrolling it
/// raises a *gated* threshold to a co-occurrence nobody had observed. `.1b.5`
/// observed it: with `nested_generate_loop_emit_prob` added to
/// `all_emit_surfaces_focus_config`, the three universal scenarios reach **9**
/// distinct surfaces in one accepted module — on **2 to 3 of 4** modules each, on
/// every construction strategy — and the 2023 scenario reaches **10**.
///
/// **The names carry no number any more, and that is the point.** The sibling
/// constant was `ALL_NINE_EMIT_SURFACES` holding `9`; a tenth surface made the name
/// wrong before the value was. A number in an identifier goes stale on every
/// addition and nothing checks it — the failure
/// [[a-test-name-can-encode-the-wrong-variable]] records.
const ALL_EMIT_SURFACES: usize = 9;

/// `EMIT-SURFACE-INTERACTION-GATE.3` — every non-version-gated surface **plus** the
/// version-gated `soft_union` overlay, for the 2023 Verilator-only scenario.
/// `9 → 10` at `STRUCTURED-EMISSION-EXPANSION-2.1b.5`; measured reachable on **2 of
/// 4** modules of that scenario, `max_distinct_emit_surfaces = 10`.
const ALL_EMIT_SURFACES_WITH_VERSION_GATED: usize = 10;

#[derive(Parser, Debug)]
#[command(
    name = "tool_matrix",
    version,
    about = "Generate a reproducible ANVIL scenario matrix and run Verilator/Yosys on it"
)]
struct Cli {
    /// Output directory. Each scenario gets its own subdirectory.
    #[arg(long)]
    out: Option<PathBuf>,

    /// Base seed used to derive deterministic per-scenario seeds.
    #[arg(long, default_value_t = 0)]
    base_seed: u64,

    /// Number of modules to generate per scenario.
    #[arg(long, default_value_t = 1)]
    modules_per_scenario: usize,

    /// Elevate the run to the repo-owned Phase 1 gate:
    /// require full coverage and at least 1000 generated modules total.
    #[arg(long)]
    phase1_gate: bool,

    /// Elevate the run to the repo-owned Phase 2 sharing gate:
    /// run the representative share_prob sweep and require its coverage.
    #[arg(long)]
    phase2_share_gate: bool,

    /// Elevate the run to the repo-owned Phase 3 structured-surface
    /// gate: run the representative structured-surface matrix and
    /// require its coverage.
    #[arg(long)]
    phase3_structured_gate: bool,

    /// Elevate the run to the repo-owned Phase 4 hierarchy gate:
    /// run the representative hierarchy matrix and require its
    /// coverage.
    #[arg(long)]
    phase4_hierarchy_gate: bool,

    /// Elevate the run to the repo-owned signoff knob-sweep gate
    /// (`SIGNOFF-AUTOMATION-EXPANSION.2b`): run the focused
    /// richer-knob-sweep matrix (operand/mux-arm duplication,
    /// array-packed aggregate, memory×fsm interplay) and require its
    /// four coverage facts.
    #[arg(long)]
    signoff_knob_sweep_gate: bool,

    /// Require synchronous reset, active-high async reset, falling-edge, resetless and enabled flop coverage.
    #[arg(long)]
    flop_forms_gate: bool,

    /// Require every signed scalar operation in each construction strategy.
    #[arg(long)]
    signed_operators_gate: bool,

    /// Require guarded division, remainder, square and cube in each construction strategy.
    #[arg(long)]
    guarded_arithmetic_gate: bool,

    /// Require every extended logic operation in each construction strategy.
    #[arg(long)]
    extended_logic_gate: bool,

    /// Require retained data type declarations and acceptance in all four tool columns.
    #[arg(long)]
    data_types_gate: bool,

    /// Require retained system function calls and acceptance in all four tool columns.
    #[arg(long)]
    system_functions_gate: bool,

    /// Require retained compiler directives, assignment macros, and synthesis attributes.
    #[arg(long)]
    preprocessor_gate: bool,

    /// Require retained DUT width parameters, unbased selectors, and package constants.
    #[arg(long)]
    parameter_package_gate: bool,

    /// Require retained procedural if qualifiers with their supported tool plans.
    #[arg(long)]
    if_qualifiers_gate: bool,

    /// Require each memory form and its inferred port layout in all three construction strategies.
    #[arg(long)]
    memory_forms_gate: bool,

    /// Require instance arrays in clocked, recursive and specialized DUTs.
    #[arg(long)]
    instance_arrays_gate: bool,

    /// Require scalar and vector bitwise primitive emission.
    #[arg(long)]
    gate_primitives_gate: bool,

    /// Require portless DUT children and matched controls.
    #[arg(long)]
    no_port_modules_gate: bool,

    /// Require defparam bindings and compatible array grouping.
    #[arg(long)]
    defparam_gate: bool,

    /// Require DUT hierarchy syntax and matching grouped and split sources.
    #[arg(long)]
    hierarchy_syntax_gate: bool,

    /// Elevate the run to the repo-owned per-version SystemVerilog gate
    /// (`SV-VERSION-TARGETING.2b.2b`): sweep the three IEEE 1800 targets
    /// (2012/2017/2023) over a focused corpus, run Verilator in the
    /// matching `--language 1800-20xx` standard mode, and require a
    /// per-version `saw_sv_version_*_targeted_acceptance` coverage fact.
    #[arg(long)]
    sv_version_gate: bool,

    /// Elevate the run to the repo-owned combinational `function
    /// automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.2b.2b`):
    /// force `function_emit_prob = 1.0` over comb-only DUTs across the
    /// three construction strategies and require the
    /// `saw_combinational_function_emit` coverage fact, proving the
    /// emitted functions are accepted warning-clean by Verilator + both
    /// Yosys modes (+ Icarus when `--iverilog-compile` is also set).
    #[arg(long)]
    function_emit_gate: bool,

    /// Elevate the run to the repo-owned `generate for` loop emit gate
    /// (`STRUCTURED-EMISSION-EXPANSION.4b.2b`): force
    /// `generate_loop_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_generate_loop_emit`
    /// coverage fact, proving the emitted loops are accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is
    /// also set).
    #[arg(long)]
    generate_loop_gate: bool,

    /// Elevate the run to the repo-owned combinational `task automatic`
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION.6b.2b`): force
    /// `task_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_combinational_task_emit`
    /// coverage fact, proving the emitted tasks are accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is
    /// also set).
    #[arg(long)]
    task_emit_gate: bool,

    /// Elevate the run to the repo-owned multi-gate-cone `function automatic`
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION.10b.2`): force
    /// `cone_function_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_cone_function_emit`
    /// coverage fact, proving the emitted cone functions are accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is also set).
    #[arg(long)]
    cone_function_gate: bool,

    /// Elevate the run to the repo-owned multi-output combinational
    /// `task automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.12b.2b`): force
    /// `multi_output_task_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_multi_output_task_emit`
    /// coverage fact, proving the emitted multi-output tasks are accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is also set).
    #[arg(long)]
    multi_output_task_gate: bool,

    /// Elevate the run to the repo-owned procedural `always_comb` `if`/`else`
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION.15b.2`): force
    /// `mux_if_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_mux_if_emit` coverage fact,
    /// proving the emitted procedural conditionals are accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is also
    /// set).
    #[arg(long)]
    mux_if_gate: bool,

    /// Elevate the run to the repo-owned procedural `always_comb` `if`/`else if`
    /// **priority-chain** emit gate (`STRUCTURED-EMISSION-EXPANSION.17b.2b`): force
    /// `case_mux_if_emit_prob = 1.0` over `case_mux_prob`-biased comb-only DUTs
    /// across the three construction strategies and require the
    /// `saw_case_mux_if_emit` coverage fact, proving the eighth richer-structured
    /// emission surface (the N-way `CaseMux` priority chain; decision `0028`) is
    /// accepted warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is also set).
    #[arg(long)]
    case_mux_if_gate: bool,

    /// Elevate the run to the repo-owned procedural `always_comb` `if`/`else if`
    /// **masked priority-chain** emit gate (`STRUCTURED-EMISSION-EXPANSION.19b.2b`):
    /// force `casez_mux_if_emit_prob = 1.0` over `casez_mux_prob`-biased comb-only
    /// DUTs across the three construction strategies and require the
    /// `saw_casez_mux_if_emit` coverage fact, proving the ninth richer-structured
    /// emission surface (the N-way wildcard `CasezMux` masked priority chain;
    /// decision `0029`) is accepted warning-clean by Verilator + both Yosys modes
    /// (+ Icarus when `--iverilog-compile` is also set).
    #[arg(long)]
    casez_mux_if_gate: bool,

    /// Elevate the run to the repo-owned **case-qualifier** gate
    /// (`CAPABILITY-BREADTH-EXPANSION.4b.2b`, decision `0044`): force
    /// `unique_case_prob` / `priority_case_prob = 1.0` over `case_mux_prob`- and
    /// `casez_mux_prob`-biased comb-only DUTs across the three construction
    /// strategies, plus one **co-occurrence** scenario where the eighth/ninth
    /// surfaces also fire, and require the `saw_unique_case_qualifier`,
    /// `saw_priority_case_qualifier` and `saw_case_qualifier_beside_if_chain`
    /// coverage facts.
    ///
    /// Unlike every gate above it, the subject is not a *rendering* but an
    /// **assertion** — the qualifier decorates the `case`/`casez` statement the
    /// module already emits — so the tool plan is **per qualifier**: `priority` and
    /// the co-occurrence scenario run the full Verilator + both Yosys modes (+
    /// Icarus when `--iverilog-compile` is set) plan, while `unique` scenarios run
    /// Verilator + both Yosys with **Icarus a recorded accepting no-op** (it exits
    /// `0` but prints `vvp.tgt sorry: Case unique/unique0 qualities are ignored.`
    /// per block).
    #[arg(long)]
    case_qualifier_gate: bool,

    /// Elevate the run to the repo-owned **emit-surface interaction** gate
    /// (`EMIT-SURFACE-INTERACTION-GATE.3`, decision `0032`): prove the ten
    /// structured-emission surfaces are downstream-clean **in combination**, which
    /// no single-surface gate can — each of those leaves the other nine knobs at
    /// `0.0`, so the passes' mutual-exclusion predicates always see an empty sibling
    /// set. Five scenarios: three comb-only DUTs (one per construction strategy)
    /// with all nine non-version-gated `*_emit_prob` at the shared intermediate
    /// probability, so several surfaces co-occur in one module; one **saturation**
    /// scenario at `1.0`, where every later pass sees a *full* sibling set and must
    /// skip; and one Verilator-only IEEE 1800-2023 scenario adding the tenth
    /// (`soft_union`). Requires `saw_multi_surface_emit_interaction`,
    /// `saw_all_emit_surfaces_in_one_module`, and
    /// `saw_all_emit_surfaces_with_version_gated_in_one_module`.
    #[arg(long)]
    emit_surface_interaction_gate: bool,

    /// Elevate the run to the repo-owned **two-level (nested) `generate for`**
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION-2.1b.2`): force
    /// `nested_generate_loop_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_nested_generate_loop_emit`
    /// coverage fact, proving the tenth richer-structured emission surface (a
    /// `{K{x}}` replication with a composite `K = A*B` rendered as a `for` inside a
    /// `for`; decision `0105`) is accepted warning-clean by Verilator + both Yosys
    /// modes (+ Icarus when `--iverilog-compile` is also set).
    #[arg(long)]
    nested_generate_loop_gate: bool,

    /// Elevate the run to the repo-owned **dynamic decision operand** gate
    /// (`UNUSED-BITS-OF-SIGNAL.4a3b`): force `dynamic_decision_operand_prob = 1.0`
    /// over comb-only DUTs biased to each structured block motif across the three
    /// construction strategies. Requires a downstream-accepted module holding a
    /// structured gate, and **fails on any statically folded one**, because this
    /// knob adds no emitted construct and its whole claim is that absence.
    #[arg(long)]
    decision_operand_gate: bool,

    /// Elevate the run to the repo-owned **slice read source** gate
    /// (`UNUSED-BITS-OF-SIGNAL.2b`): force `slice_read_source_prob = 1.0` over comb-only
    /// DUTs across the three construction strategies, and require a downstream-accepted
    /// module in which a selectable `Slice` really took a source something else reads.
    #[arg(long)]
    slice_read_source_gate: bool,

    /// Print the built-in scenario list and exit.
    #[arg(long)]
    list_scenarios: bool,

    /// Skip Verilator.
    #[arg(long)]
    skip_verilator: bool,

    /// Skip Yosys.
    #[arg(long)]
    skip_yosys: bool,

    /// Verilator executable to run.
    #[arg(long, default_value = "verilator")]
    verilator_bin: String,

    /// Yosys executable to run.
    #[arg(long, default_value = "yosys")]
    yosys_bin: String,

    /// Opt-in Icarus Verilog compile/elaboration acceptance column.
    /// When enabled, each generated artifact is compiled with
    /// `iverilog -g2012` after the normal Verilator/Yosys checks.
    /// This is lighter than `--diff-sim`: it proves an additional
    /// open-source simulator/frontend can compile the emitted SV, but
    /// it does not run a testbench or compare traces.
    #[arg(long)]
    iverilog_compile: bool,

    /// Icarus Verilog executable to run when `--iverilog-compile` is set.
    #[arg(long, default_value = "iverilog")]
    iverilog_bin: String,

    /// Opt-in `sv2v` SystemVerilog→Verilog-2005 transpile acceptance
    /// column (`DOWNSTREAM-ADAPTER-EXPANSION.2b.2`, decision `0020`).
    /// When enabled, each generated artifact is transpiled with `sv2v`
    /// after the normal Verilator/Yosys checks: a clean transpile
    /// accepts, a non-zero exit or a warning is a finding. Like
    /// `--iverilog-compile`, this is an acceptance gate, not a
    /// behavioural testbench — the transpiled Verilog is discarded.
    /// `sv2v` is absent on most hosts; when so this column is a
    /// friendly no-op (the run records a spawn failure, never a panic).
    #[arg(long)]
    sv2v: bool,

    /// `sv2v` executable to run when `--sv2v` is set.
    #[arg(long, default_value = "sv2v")]
    sv2v_bin: String,

    /// Opt-in `slang` SystemVerilog elaboration acceptance column
    /// (`DOWNSTREAM-ADAPTER-EXPANSION.2c.2a`, decision `0020`). When
    /// enabled, each generated artifact is elaborated with `slang`
    /// after the normal Verilator/Yosys checks: a clean elaboration
    /// accepts, a non-zero exit or a warning is a finding. Like
    /// `--iverilog-compile` / `--sv2v`, this is an acceptance gate, not a
    /// behavioural testbench. `slang` is the first *fact-bearing* adapter
    /// (it also dumps a `--ast-json` view); surfacing those facts is
    /// `.2c.2b`. `slang` is absent on most hosts; when so this column is a
    /// friendly no-op (a presence probe records no column, never a panic).
    #[arg(long)]
    slang: bool,

    /// `slang` executable to run when `--slang` is set.
    #[arg(long, default_value = "slang")]
    slang_bin: String,

    /// Yosys synthesis mode: keep the current no-ABC path, run the
    /// warning-clean ABC-enabled harness path, or run both.
    #[arg(long, value_enum, default_value_t = YosysMode::WithoutAbc)]
    yosys_mode: YosysMode,

    /// Return non-zero if the matrix misses intended coverage.
    #[arg(long)]
    fail_on_coverage_gap: bool,

    /// Resume from per-module checkpoints in --out when present.
    #[arg(long)]
    resume: bool,

    /// Opt-in cross-simulator differential gate
    /// (`DIFFERENTIAL-SIMULATION.3b.2`). When set, every scenario
    /// selected by the per-axis subset selector
    /// (combinational/sequential-flop/hierarchy/memory/fsm; capped
    /// K=5) gets an iverilog↔verilator byte-equal-trace check after
    /// Verilator and Yosys are both clean. Triggers the
    /// `saw_design_with_cross_simulator_agreement` coverage fact
    /// when at least one DUT in the subset passes. Friendly no-op
    /// when either simulator is absent (`tools_present()` probe).
    #[arg(long)]
    diff_sim: bool,

    /// Opt-in RTL-against-netlist column (`TRUST-HARDENING.8c`). When set, each
    /// unit Verilator and Yosys both accepted is asked whether any output can
    /// differ from its own netlist, within `--netlist-equiv-cycles` of reset, on
    /// both synthesis plans. An unresolved timeout gets 64 sampled simulation steps.
    /// Candidate differences are checked in Icarus and Verilator.
    /// It runs `scripts/rtl_netlist_equiv.py`, which holds the verdicts, so it is
    /// slow, needs a checkout and `python3`, and is a friendly no-op without them.
    #[arg(long)]
    netlist_equiv: bool,

    /// How many cycles from reset `--netlist-equiv` proves. The bound is part of
    /// the answer, and the report carries it.
    #[arg(long, default_value_t = 4)]
    netlist_equiv_cycles: u32,

    /// Seconds the solver gets for each `--netlist-equiv` question.
    #[arg(long, default_value_t = 30)]
    netlist_equiv_limit: u32,

    /// The script `--netlist-equiv` runs.
    #[arg(long, default_value = netlist_equiv::DEFAULT_SCRIPT)]
    netlist_equiv_script: PathBuf,

    /// The interpreter that runs `--netlist-equiv-script`.
    #[arg(long, default_value = "python3")]
    netlist_equiv_python: String,

    /// Runner availability is shared by the instruments, resume and unit checks in this run.
    #[arg(skip)]
    netlist_equiv_absence: OnceCell<Option<String>>,

    /// Opt-in acceptance-divergence column
    /// (`ACCEPTANCE-DIVERGENCE-HUNTING.2c.2`, decision `0019`). When
    /// set, every unit in the per-axis subset (the same
    /// `select_diff_sim_subset` / `classify_diff_sim_axis` selector,
    /// capped K=5) gets a `DivergenceReport`: each tool the matrix
    /// **already ran** is projected to an accept/warn/reject verdict and
    /// any disagreement is classified (`accept_reject` / `accept_warn` /
    /// `warn_reject`). Unlike `--diff-sim` it spawns **no** extra tool —
    /// it is a pure projection of the existing per-unit invocations — so
    /// it does **not** require the tools to be clean first (a divergence
    /// is most interesting exactly when one tool rejects what another
    /// accepts). Lights the **opportunistic** `saw_acceptance_divergence`
    /// fact — never a required coverage gate, because all-agree is the
    /// valid-by-construction steady state.
    #[arg(long)]
    divergence: bool,
}

#[derive(Debug, Clone, Serialize)]
struct Scenario {
    name: String,
    description: String,
    config: Config,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ModuleReport {
    file: String,
    name: String,
    metrics: Metrics,
    verilator: Option<ToolInvocation>,
    yosys: Vec<ToolInvocation>,
    /// `SIGNOFF-SURFACE-EXPANSION.3` — opt-in Icarus Verilog
    /// compile/elaboration acceptance column. `None` unless
    /// `--iverilog-compile` was set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    iverilog_compile: Option<ToolInvocation>,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` — opt-in `sv2v`
    /// SystemVerilog→Verilog-2005 transpile acceptance column. `None`
    /// unless `--sv2v` was set. Like `iverilog_compile`, the field is
    /// off the wire when `None`, so default runs stay byte-identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sv2v: Option<ToolInvocation>,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — opt-in `slang` elaboration
    /// acceptance column. `None` unless `--slang` was set; off the wire
    /// when `None`, so default runs stay byte-identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slang: Option<ToolInvocation>,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2b` — the SCHEMA-DERIVED facts the
    /// `slang` column's `--ast-json` produced (top/ports/instances), via the
    /// `extract_facts` hook. `None` unless the `slang` column ran and produced
    /// a parseable AST; off the wire when `None`, so default runs stay
    /// byte-identical. Never a behavioural oracle — a projection of slang's
    /// own AST (decision `0004`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slang_facts: Option<AdapterFacts>,
    /// `DIFFERENTIAL-SIMULATION.3b.2` — opt-in cross-simulator
    /// byte-equal-trace report. `None` when `--diff-sim` was not
    /// set OR this scenario was not in the per-axis subset OR
    /// Verilator/Yosys were not both clean. `Some(DiffSimReport)`
    /// records the gate outcome and (on mismatch) a retained
    /// counterexample per the Phase-7 doctrine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    diff_sim: Option<DiffSimReport>,
    /// `TRUST-HARDENING.8c` — the opt-in RTL-against-netlist column. `None` unless
    /// `--netlist-equiv` was set, its tools are present, and Verilator and Yosys
    /// were both clean on this module. Off the wire when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    netlist_equiv: Option<NetlistEquivReport>,
    /// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — opt-in acceptance-divergence
    /// column (decision `0019`). `None` unless `--divergence` was set AND this
    /// scenario was in the per-axis subset. `Some(DivergenceReport)` records the
    /// accept/warn/reject verdict of each tool the matrix already ran on this
    /// module and any classified disagreement — a pure projection of the
    /// existing per-tool invocations (no extra tool spawn), so it is populated
    /// regardless of whether the tools accepted. Mirrors the `diff_sim` column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    divergence: Option<DivergenceReport>,
    /// `SV-VERSION-TARGETING.3b.2b` — `true` iff this module's emitted SV
    /// carries the IEEE 1800-2023 `union soft` up-opt overlay (the
    /// `soft_union_slice_prob` low-bits-slice rendering). Lights the
    /// `saw_sv_version_2023_soft_union_upopt` coverage fact. Such a module
    /// runs Verilator-only — Yosys/Icarus reject the `union soft` syntax and
    /// are a recorded no-op (decision `0010`).
    #[serde(default)]
    emitted_soft_union_overlay: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.2b.2b` — `true` iff this module's
    /// emitted SV carries at least one combinational `function automatic`
    /// emit-projection (the `function_emit_prob` rendering of a marked
    /// combinational gate; decision `0012`). Detected from the emitted SV
    /// text, mirroring the `emitted_soft_union_overlay` precedent. Lights
    /// the `saw_combinational_function_emit` coverage fact when the module
    /// is also accepted by the downstream tools. Unlike the `union soft`
    /// overlay, a synthesizable function is accepted by every tool, so
    /// such a module runs the full Verilator + Yosys (+ Icarus) plan.
    #[serde(default)]
    emitted_combinational_function: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.4b.2b` — `true` iff this module's
    /// emitted SV carries at least one `generate for` loop emit-projection
    /// (the `generate_loop_emit_prob` rendering of a marked `{N{x}}`
    /// replication; decision `0013`). Detected from the emitted SV text
    /// (`generate`/`genvar`), mirroring the `emitted_combinational_function`
    /// precedent. Lights the `saw_generate_loop_emit` coverage fact when the
    /// module is also accepted by the downstream tools. Like a function (and
    /// unlike the `union soft` overlay), a `generate for` is universally
    /// synthesizable, so such a module runs the full Verilator + Yosys (+
    /// Icarus) plan.
    #[serde(default)]
    emitted_generate_loop: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.6b.2b` — `true` iff this module's
    /// emitted SV carries at least one combinational `task automatic`
    /// emit-projection (the `task_emit_prob` rendering of a marked
    /// combinational gate; decision `0014`). Detected from the emitted SV
    /// text (`task automatic`), mirroring the `emitted_combinational_function`
    /// precedent. Lights the `saw_combinational_task_emit` coverage fact when
    /// the module is also accepted by the downstream tools. Like a function
    /// (and unlike the `union soft` overlay), a combinational `task` is
    /// universally synthesizable, so such a module runs the full Verilator +
    /// Yosys (+ Icarus) plan.
    #[serde(default)]
    emitted_combinational_task: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.10b.2` — `true` iff this module's
    /// emitted SV carries at least one multi-gate-cone `function automatic`
    /// emit-projection (the `cone_function_emit_prob` rendering of a marked
    /// combinational cone; decision `0016`). Detected from the emitted SV text
    /// (the `<root>__cf(` call/decl token, distinct from the single-gate
    /// `function_emit` `<wire>__f(` surface), mirroring the
    /// `emitted_combinational_task` precedent. Lights the
    /// `saw_cone_function_emit` coverage fact when the module is also accepted
    /// by the downstream tools. Like a single-gate function, a cone function is
    /// universally synthesizable, so such a module runs the full Verilator +
    /// Yosys (+ Icarus) plan.
    #[serde(default)]
    emitted_cone_function: bool,

    /// `STRUCTURED-EMISSION-EXPANSION.12b.2b` — whether this module's emitted SV
    /// carries at least one multi-output combinational `task automatic`
    /// emit-projection (the `multi_output_task_emit_prob` rendering of a
    /// co-supported gate pair; decision `0025`). Detected from the emitted SV text
    /// (the `<leader>__mt(` call/decl token, distinct from the single-gate
    /// `task_emit` `<wire>__t(` and the cone `<root>__cf(` surfaces). Lights the
    /// `saw_multi_output_task_emit` coverage fact when the module is also accepted
    /// by the downstream tools. Like a single-gate task, a multi-output task is
    /// universally synthesizable, so such a module runs the full Verilator + Yosys
    /// (+ Icarus) plan.
    #[serde(default)]
    emitted_multi_output_task: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.15b.2` — `true` iff this module's emitted SV
    /// carries at least one procedural `always_comb` `if`/`else` emit-projection
    /// of a 2:1 `Mux` gate (the `mux_if_emit_prob` rendering; decision `0027`).
    /// Detected from the emitted SV text (the `<wire>__cv` output-var token,
    /// distinct from the single-gate `function_emit` `<wire>__f(` / `task_emit`
    /// `<wire>__t(` / `<wire>__tv`, the multi-output `<leader>__mt(` / `<wire>__mtv`,
    /// and the cone `<root>__cf(` surfaces). Lights the `saw_mux_if_emit` coverage
    /// fact when the module is also accepted by the downstream tools. Like a
    /// single-gate task, a procedural `always_comb if/else` is universally
    /// synthesizable, so such a module runs the full Verilator + Yosys (+ Icarus)
    /// plan.
    #[serde(default)]
    emitted_mux_if: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.17b.2b` — `true` iff this module emitted at
    /// least one procedural `always_comb` `if`/`else if` **priority-chain**
    /// emit-projection of a dynamic-selector `CaseMux` gate (the
    /// `case_mux_if_emit_prob` rendering; decision `0028`). Unlike the sibling
    /// surfaces, this one introduces **no new identifier token** — a marked
    /// `CaseMux` is already an `always_comb`-written `logic` var, so only the body
    /// swaps `case…endcase` → `if…else if` over the same operand refs. Detecting it
    /// by scanning for `if (… == …)` would also match FSM decode blocks, so this is
    /// **metric-keyed**: `module_metrics.num_emitted_case_mux_if_chains > 0` (exact
    /// — the annotation pass excludes constant-selector `CaseMux`). Lights the
    /// `saw_case_mux_if_emit` coverage fact when the module is also accepted by the
    /// downstream tools. Like a single-gate task, a procedural `always_comb`
    /// `if`/`else if` chain is universally synthesizable, so such a module runs the
    /// full Verilator + Yosys (+ Icarus) plan.
    #[serde(default)]
    emitted_case_mux_if: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.19b.2b` — `true` iff this module emitted at
    /// least one procedural `always_comb` `if`/`else if` **masked priority-chain**
    /// emit-projection of a dynamic-selector `CasezMux` gate (the
    /// `casez_mux_if_emit_prob` rendering; decision `0029`). Like the eighth surface,
    /// this one introduces **no new identifier token** — a marked `CasezMux` is
    /// already an `always_comb`-written `logic` var, so only the body swaps
    /// `casez…endcase` → masked `if`/`else if` (`(sel & care) == val` tests) over the
    /// same operand refs. Detecting it by scanning text would also match the
    /// bare-equality `CaseMux` chain, so this is **metric-keyed**:
    /// `module_metrics.num_emitted_casez_mux_if_chains > 0` (exact — the annotation
    /// pass excludes constant-selector `CasezMux`). Lights the
    /// `saw_casez_mux_if_emit` coverage fact when the module is also accepted by the
    /// downstream tools. Like a single-gate task, a procedural `always_comb`
    /// `if`/`else if` chain is universally synthesizable, so such a module runs the
    /// full Verilator + Yosys (+ Icarus) plan.
    #[serde(default)]
    emitted_casez_mux_if: bool,
    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — `true` iff this module emitted at
    /// least one **two-level (nested)** `generate for` loop emit-projection of a
    /// `{K{x}}` replication whose count factors as `A*B`, `A, B >= 2` (the
    /// `nested_generate_loop_emit_prob` rendering; decision `0105`).
    ///
    /// **Metric-keyed, and here that is forced rather than preferred.** This surface
    /// does add tokens (`__ngi` / `__ngj` / `__ngen`), but the fact it must not be
    /// confused with is its own sibling: the single-level surface is detected by the
    /// `generate` keyword, which a nested block **also contains**. A text predicate
    /// would therefore light each surface's fact from the other's output. So both
    /// are read off their exact metrics instead —
    /// `module_metrics.num_emitted_nested_generate_loops > 0` here, and
    /// `num_emitted_generate_loops` for the sibling — and the two annotation passes
    /// mark disjoint gate sets by construction (the nested pass runs last of the ten
    /// and excludes every earlier mark). Lights the `saw_nested_generate_loop_emit`
    /// coverage fact when the module is also accepted by the downstream tools. A
    /// nested `generate` region is universally synthesizable, so such a module runs
    /// the full Verilator + Yosys (+ Icarus) plan.
    #[serde(default)]
    emitted_nested_generate_loop: bool,
    /// `UNUSED-BITS-OF-SIGNAL.4a3b` — `case_mux` + `casez_mux` + `for_fold` gates
    /// present in the finished module, from `Metrics::gates_by_kind`. The denominator
    /// for `statically_folded_structured_gates`: the built counters include gates
    /// later passes removed, so dividing by them flatters the share.
    #[serde(default)]
    structured_gates_present: u32,
    /// `UNUSED-BITS-OF-SIGNAL.4a3b` — how many of those the emitter resolves away at
    /// emit time, from the `num_statically_folded_*` metrics, which are derived through
    /// the emitter's own predicate rather than approximated here.
    #[serde(default)]
    statically_folded_structured_gates: u32,
    /// `UNUSED-BITS-OF-SIGNAL.2b` — selectable `Slice` gates that took a source something
    /// else reads, from the knob's own fire count. The knob rolls only when such a source
    /// exists, so this counts slices rather than chances.
    #[serde(default)]
    slice_read_sources_taken: u64,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — `true` iff this module emitted at
    /// least one `case` / `casez` statement carrying the IEEE 1800-2017 §12.5.3
    /// **`unique`** qualifier (the `unique_case_prob` decoration; decision `0044`).
    ///
    /// Unlike every `emitted_*` above it, this one records an **assertion**, not a
    /// rendering: the statement is byte-for-byte what it would have been plus a
    /// keyword. Detection is **metric-keyed**:
    /// `module_metrics.num_emitted_unique_cases > 0` (exact — the annotation pass
    /// excludes constant-selector gates, which the emitter statically collapses,
    /// and chain-projected gates, which emit no `case` keyword). A text scan for
    /// `unique ` was available and rejected — decision `0028`'s metric-keyed rule
    /// exists precisely so a gate's evidence does not depend on an emitter's
    /// spelling.
    ///
    /// Such a module runs Verilator + both Yosys modes; Icarus is a recorded
    /// accepting no-op (see [`scenario_emits_unique_case_qualifier`]).
    #[serde(default)]
    emitted_unique_case_qualifier: bool,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — `true` iff this module emitted at
    /// least one `case` / `casez` statement carrying the IEEE 1800-2017 §12.5.3
    /// **`priority`** qualifier (the `priority_case_prob` decoration; decision
    /// `0044`). Metric-keyed off `module_metrics.num_emitted_priority_cases > 0`,
    /// exact on the same argument as `emitted_unique_case_qualifier`.
    ///
    /// The weaker assertion — FULL only, first-match semantics — and silent on
    /// every installed tool, so such a module runs the **full** three-tool plan.
    #[serde(default)]
    emitted_priority_case_qualifier: bool,
}

// `DiffSimReport` (the per-module diff-sim outcome) now lives in
// `anvil::diff_sim` (imported above) — moved in `BUG-HUNT-ORCHESTRATION.2a`
// alongside the run+compare pipeline so the bug-hunt loop reuses it. The serde
// shape is unchanged, so `tool_matrix_report.json` stays byte-identical.

#[derive(Debug, Clone, Serialize, Deserialize)]
struct EmittedModuleReport {
    file: String,
    name: String,
    metrics: Metrics,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct HierarchyFacts {
    library_modules: usize,
    top_instances: usize,
    unique_instantiated_modules: usize,
    reused_child_definition: bool,
    underinstantiated_library: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ModuleCheckpoint {
    #[serde(default)]
    skip_verilator: bool,
    #[serde(default)]
    skip_yosys: bool,
    #[serde(default)]
    iverilog_compile: bool,
    #[serde(default)]
    sv2v: bool,
    #[serde(default)]
    slang: bool,
    #[serde(default)]
    netlist_equiv_bound: Option<(u32, u32)>,
    yosys_mode: String,
    runtime_fingerprint: Option<String>,
    sv_hash: Option<String>,
    generator_checkpoint: Option<GeneratorCheckpoint>,
    report: ModuleReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DesignReport {
    index: usize,
    top: String,
    files: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grouped_sv_path: Option<String>,
    modules: Vec<EmittedModuleReport>,
    #[serde(default)]
    hierarchy: HierarchyFacts,
    #[serde(default)]
    metrics: DesignMetrics,
    verilator: Option<ToolInvocation>,
    yosys: Vec<ToolInvocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    iverilog_compile: Option<ToolInvocation>,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` — opt-in `sv2v` transpile
    /// column (the design-level counterpart of `ModuleReport.sv2v`).
    /// `None` unless `--sv2v` was set; off the wire when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sv2v: Option<ToolInvocation>,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — opt-in `slang` elaboration
    /// column (the design-level counterpart of `ModuleReport.slang`).
    /// `None` unless `--slang` was set; off the wire when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slang: Option<ToolInvocation>,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2b` — the SCHEMA-DERIVED facts the
    /// `slang` column's `--ast-json` produced (the design-level counterpart of
    /// `ModuleReport.slang_facts`). `None` unless the `slang` column ran and
    /// produced a parseable AST; off the wire when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slang_facts: Option<AdapterFacts>,
    /// `TRUST-HARDENING.8c` — the opt-in RTL-against-netlist column (the design-level
    /// counterpart of `ModuleReport.netlist_equiv`). Off the wire when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    netlist_equiv: Option<NetlistEquivReport>,
    /// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — opt-in acceptance-divergence
    /// column (decision `0019`); the design-level counterpart of
    /// `ModuleReport.divergence`. `None` unless `--divergence` was set AND this
    /// scenario was in the per-axis subset; otherwise `Some(DivergenceReport)`
    /// projecting the verdict of each tool the matrix already ran on the design.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    divergence: Option<DivergenceReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DesignFileHash {
    file: String,
    hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DesignCheckpoint {
    #[serde(default)]
    skip_verilator: bool,
    #[serde(default)]
    skip_yosys: bool,
    #[serde(default)]
    iverilog_compile: bool,
    #[serde(default)]
    sv2v: bool,
    #[serde(default)]
    slang: bool,
    #[serde(default)]
    netlist_equiv_bound: Option<(u32, u32)>,
    yosys_mode: String,
    runtime_fingerprint: Option<String>,
    files: Vec<DesignFileHash>,
    generator_checkpoint: Option<GeneratorCheckpoint>,
    report: DesignReport,
}

/// `TRUST-HARDENING.8c` — the run-level half of the column.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct NetlistEquivRun {
    cycles: u32,
    limit_s: u32,
    instruments: Instruments,
}

#[derive(Debug, Clone, Serialize, Default)]
struct ToolSummary {
    verilator_passed: usize,
    verilator_failed: usize,
    yosys_without_abc_passed: usize,
    yosys_without_abc_failed: usize,
    yosys_with_abc_passed: usize,
    yosys_with_abc_failed: usize,
    iverilog_compile_passed: usize,
    iverilog_compile_failed: usize,
    sv2v_passed: usize,
    sv2v_failed: usize,
    slang_passed: usize,
    slang_failed: usize,
    /// Artifact-level acceptance scope by tool or Yosys synthesis plan.
    acceptance: BTreeMap<&'static str, AcceptanceCounts>,
    /// `TRUST-HARDENING.8c` — the column's tally. `None`, and off the wire, when it did not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    netlist_equiv: Option<NetlistEquivSummary>,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
struct AcceptanceCounts {
    completed: usize,
    accepted: usize,
    warned: usize,
    rejected: usize,
    incomplete: usize,
    not_run: usize,
}

impl AcceptanceCounts {
    fn record(&mut self, invocation: Option<&ToolInvocation>) {
        match invocation.map(tool_verdict) {
            Some(ToolVerdict::Accept) => self.accepted += 1,
            Some(ToolVerdict::Warn) => self.warned += 1,
            Some(ToolVerdict::Reject) => self.rejected += 1,
            Some(
                ToolVerdict::Crash
                | ToolVerdict::Timeout
                | ToolVerdict::Interrupted
                | ToolVerdict::NotStarted,
            ) => self.incomplete += 1,
            None => self.not_run += 1,
        }
        self.completed = self.accepted + self.warned + self.rejected;
    }

    fn merge(&mut self, other: &Self) {
        self.completed += other.completed;
        self.accepted += other.accepted;
        self.warned += other.warned;
        self.rejected += other.rejected;
        self.incomplete += other.incomplete;
        self.not_run += other.not_run;
    }
}

#[derive(Debug, Clone, Serialize, Default)]
struct AggregateMetrics {
    modules: usize,
    total_nodes: usize,
    total_gates: usize,
    total_flops: usize,
    total_sync_reset_flops: usize,
    total_active_high_async_reset_flops: usize,
    total_falling_edge_flops: usize,
    total_resetless_flops: usize,
    total_enabled_flops: usize,
    total_shared_nodes: usize,
    total_priority_encoder_blocks: u64,
    total_comb_muxes_one_hot: u64,
    total_comb_muxes_encoded: u64,
    total_case_mux_blocks: u64,
    total_casez_mux_blocks: u64,
    total_for_fold_blocks: u64,
    total_semantic_gates_merged: u64,
    total_flops_merged: u64,
    total_fsms_merged: u64,
    gates_by_kind: BTreeMap<String, u64>,
    knob_roll_attempts: BTreeMap<String, u64>,
    knob_roll_fires: BTreeMap<String, u64>,
}

/// `Deserialize` + `#[serde(default)]` are derived solely for
/// `SHADOW-ENUMERATION-SWEEP.4`'s second guard leg, which needs to build a
/// **single-fact** summary per field without a per-field literal (that literal
/// would be a 149-entry shadow of this struct). They are inert for the run
/// path: nothing deserializes a `CoverageSummary`, and neither derive changes
/// a single byte of the emitted `tool_matrix_report.json`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct CoverageSummary {
    construction_strategies: BTreeSet<String>,
    identity_modes: BTreeSet<String>,
    factorization_levels: BTreeSet<String>,
    share_prob_values: BTreeSet<String>,
    hierarchy_depths: BTreeSet<String>,
    hierarchy_leaf_module_counts: BTreeSet<String>,
    hierarchy_child_instance_counts: BTreeSet<String>,
    hierarchy_child_source_modes: BTreeSet<String>,
    hierarchy_child_instance_override_profiles: BTreeSet<String>,
    gate_categories: BTreeSet<String>,
    gate_kinds: BTreeSet<String>,
    knob_attempts_seen: BTreeSet<String>,
    knob_fires_seen: BTreeSet<String>,
    saw_hierarchy_design: bool,
    saw_multifile_design: bool,
    saw_instance_module: bool,
    saw_instance_output_node: bool,
    saw_reused_child_definition: bool,
    saw_underinstantiated_library: bool,
    saw_on_demand_child_sourcing: bool,
    saw_profiled_child_interface_synthesis: bool,
    saw_hierarchy_sibling_routing: bool,
    saw_hierarchy_registered_sibling_routing: bool,
    saw_hierarchy_registered_sibling_mixed_support_routing: bool,
    saw_recursive_hierarchy_registered_sibling_mixed_support_routing: bool,
    saw_hierarchy_direct_sibling_parent_cone_instance_routing: bool,
    saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing: bool,
    saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing: bool,
    saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing: bool,
    saw_hierarchy_registered_parent_composed_routing: bool,
    saw_hierarchy_registered_mixed_support_routing: bool,
    saw_recursive_hierarchy_registered_mixed_support_routing: bool,
    saw_hierarchy_registered_multistage_routing: bool,
    saw_recursive_hierarchy_registered_multistage_routing: bool,
    saw_recursive_hierarchy_registered_multistage_mixed_support_routing: bool,
    saw_hierarchy_registered_multistage_sibling_routing: bool,
    saw_recursive_hierarchy_registered_multistage_sibling_routing: bool,
    saw_hierarchy_registered_multistage_parent_cone_instance_routing: bool,
    saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing: bool,
    saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing: bool,
    saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing:
        bool,
    saw_hierarchy_parent_composed_parent_cone_instance_flop_routing: bool,
    saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing: bool,
    saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing: bool,
    saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing: bool,
    saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing: bool,
    saw_hierarchy_registered_parent_cone_instance_routing: bool,
    saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing: bool,
    saw_hierarchy_parent_composed_child_inputs: bool,
    saw_hierarchy_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_mixed_support_child_inputs: bool,
    saw_hierarchy_parent_cone_instance_routing: bool,
    saw_hierarchy_parent_cone_instance_mixed_support_routing: bool,
    saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing: bool,
    saw_hierarchy_parent_cone_instance_outputs: bool,
    saw_recursive_hierarchy_parent_cone_instance_outputs: bool,
    saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs: bool,
    saw_hierarchy_parent_cone_instance_flop_outputs: bool,
    saw_recursive_hierarchy_parent_cone_instance_flop_outputs: bool,
    saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs: bool,
    saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs: bool,
    saw_multiple_parent_cone_instances_per_parent: bool,
    saw_recursive_multiple_parent_cone_instances_per_parent: bool,
    saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs: bool,
    saw_recursive_multiple_parent_cone_instances_per_parent_through_flops: bool,
    saw_hierarchy_parent_local_flops: bool,
    saw_recursive_hierarchy: bool,
    saw_per_depth_branching_metrics: bool,
    saw_mixed_leaf_depth_hierarchy: bool,
    saw_hierarchy_parent_composition: bool,
    saw_hierarchy_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_stateful_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_parent_local_flops: bool,
    saw_recursive_hierarchy_depth_3_parent_local_flops: bool,
    saw_recursive_hierarchy_depth_3_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_3_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_4_parent_local_flops: bool,
    saw_recursive_hierarchy_depth_4_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_4_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_5_parent_local_flops: bool,
    saw_recursive_hierarchy_depth_5_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_5_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_6_parent_local_flops: bool,
    saw_recursive_hierarchy_depth_6_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_6_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_7_parent_local_flops: bool,
    saw_recursive_hierarchy_depth_7_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_depth_7_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs: bool,
    saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs: bool,
    saw_recursive_hierarchy_three_stage_registered_parent_composed_chain: bool,
    saw_recursive_parent_cone_helper_budget_5: bool,
    saw_recursive_hierarchy_canonical_module_signature_diversity: bool,
    saw_design_with_structurally_duplicate_modules: bool,
    saw_recursive_hierarchy_module_dedup_active: bool,
    saw_width_parameterized_design: bool,
    saw_packed_aggregate_design: bool,
    saw_inferrable_memory_design: bool,
    saw_fsm_design: bool,
    /// `CAPABILITY-BREADTH-EXPANSION.2b.2b` (decision `0024`) — at least one
    /// design carried a **Mealy** FSM module
    /// (`fsm_mealy_prob > 0` && `num_mealy_fsm_modules > 0`). Proves the
    /// default-off Mealy output extension (an input-dependent `(state_q, sel)`
    /// output decode over the existing Phase-6 `Fsm` block) fires by
    /// construction and is downstream-clean — distinct from `saw_fsm_design`,
    /// which the Moore-only `phase6_fsm` scenario already lights. Mealy is
    /// universally synthesizable, so its gate runs the full multi-tool plan.
    saw_mealy_fsm_design: bool,
    saw_sync_reset_flops: bool,
    saw_active_high_async_reset_flops: bool,
    saw_falling_edge_flops: bool,
    saw_resetless_flops: bool,
    saw_enabled_flops: bool,
    /// `SIGNOFF-AUTOMATION-EXPANSION.2b` — at least one module carried
    /// an `Add`/`Mul` operator gate with a duplicated operand slot
    /// (`num_operator_gates_with_duplicate_operands > 0`). Proves the
    /// `operand_duplication_rate` knob fired by construction.
    saw_operand_duplication: bool,
    /// `SIGNOFF-AUTOMATION-EXPANSION.2b` — at least one module carried
    /// a degenerate 2-to-1 mux whose two data arms are the same
    /// `NodeId` (`num_muxes_degenerate > 0`). Proves the
    /// `mux_arm_duplication_rate` knob fired by construction.
    saw_mux_arm_duplication: bool,
    /// `SIGNOFF-AUTOMATION-EXPANSION.2b` — at least one design carried a
    /// packed-array aggregate module
    /// (`num_array_packed_aggregate_modules` positive). Proves the
    /// `aggregate_array_prob` knob selected the `ArrayPacked` projection
    /// (the deferred `AGGREGATE-ARRAY-PACKING.4b` matrix instrumentation).
    saw_array_packed_aggregate_design: bool,
    /// `SIGNOFF-AUTOMATION-EXPANSION.2b` — at least one design carried a
    /// memory module **and** an FSM module in the same design
    /// (`num_memory_modules > 0 && num_fsm_modules > 0`). Proves the
    /// memory×fsm interplay that the single-knob `phase6_*` axes cannot:
    /// per-leaf memory-vs-FSM selection is mutually exclusive, so this
    /// needs `memory_prob ∈ (0,1)` + `fsm_prob = 1.0`.
    saw_memory_fsm_interplay_design: bool,
    /// `SV-VERSION-TARGETING.2b.2b` — at least one version-targeted
    /// artifact was accepted by the downstream tools in the matching
    /// standard mode (Verilator `--language 1800-20xx` + Yosys `-sv`).
    /// The umbrella fact: true iff any of the three per-version
    /// sub-facts below is true. Only lit under the `--sv-version-gate`
    /// run (the only run that sets the Verilator `--language` selector).
    saw_sv_version_targeted_acceptance: bool,
    /// `SV-VERSION-TARGETING.2b.2b` — an IEEE 1800-2012-targeted artifact
    /// was accepted by Verilator `--language 1800-2012` + Yosys `-sv`.
    saw_sv_version_2012_targeted_acceptance: bool,
    /// `SV-VERSION-TARGETING.2b.2b` — an IEEE 1800-2017-targeted artifact
    /// was accepted by Verilator `--language 1800-2017` + Yosys `-sv`.
    saw_sv_version_2017_targeted_acceptance: bool,
    /// `SV-VERSION-TARGETING.2b.2b` — an IEEE 1800-2023-targeted artifact
    /// was accepted by Verilator `--language 1800-2023` + Yosys `-sv`.
    saw_sv_version_2023_targeted_acceptance: bool,
    /// `SV-VERSION-TARGETING.3b.2b` — at least one IEEE 1800-2023-targeted
    /// module emitted the `union soft` low-bits-slice up-opt overlay
    /// (`soft_union_slice_prob`) and it was accepted by Verilator
    /// `--language 1800-2023`. Distinct from
    /// `saw_sv_version_2023_targeted_acceptance` (which requires Yosys-clean):
    /// Yosys/Icarus reject the `union soft` syntax and are a recorded no-op
    /// (decision `0010`), so this fact requires only Verilator matching-mode
    /// acceptance of a *genuinely emitted* overlay.
    saw_sv_version_2023_soft_union_upopt: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.2b.2b` — at least one module emitted
    /// a combinational `function automatic` emit-projection
    /// (`function_emit_prob`; decision `0012`) **and** that module was
    /// accepted by the downstream tools (Verilator success + Yosys clean;
    /// Icarus when enabled is enforced via the tool-summary bail). Proves
    /// the first richer-structured surface fires by construction and is
    /// downstream-clean, not just that the knob was requested.
    saw_combinational_function_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.4b.2b` — at least one module emitted a
    /// `generate for` loop emit-projection (`generate_loop_emit_prob`;
    /// decision `0013`) **and** that module was accepted by the downstream
    /// tools (Verilator success + Yosys clean; Icarus when enabled is enforced
    /// via the tool-summary bail). Proves the second richer-structured surface
    /// fires by construction and is downstream-clean, not just that the knob
    /// was requested.
    saw_generate_loop_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.6b.2b` — at least one module emitted a
    /// combinational `task automatic` emit-projection (`task_emit_prob`;
    /// decision `0014`) **and** that module was accepted by the downstream
    /// tools (Verilator success + Yosys clean; Icarus when enabled is enforced
    /// via the tool-summary bail). Proves the third richer-structured surface
    /// fires by construction and is downstream-clean, not just that the knob
    /// was requested.
    saw_combinational_task_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.10b.2` — at least one module emitted a
    /// multi-gate-cone `function automatic` emit-projection
    /// (`cone_function_emit_prob`; decision `0016`) **and** that module was
    /// accepted by the downstream tools (Verilator success + Yosys clean;
    /// Icarus when enabled is enforced via the tool-summary bail). Proves the
    /// fifth richer-structured surface fires by construction and is
    /// downstream-clean, not just that the knob was requested.
    saw_cone_function_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.12b.2b` — at least one module emitted a
    /// multi-output combinational `task automatic` emit-projection
    /// (`multi_output_task_emit_prob`; decision `0025`) **and** that module was
    /// accepted by the downstream tools (Verilator success + Yosys clean; Icarus
    /// when enabled is enforced via the tool-summary bail). Proves the sixth
    /// richer-structured surface fires by construction and is downstream-clean,
    /// not just that the knob was requested.
    saw_multi_output_task_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.15b.2` — at least one module emitted a
    /// procedural `always_comb` `if`/`else` emit-projection of a 2:1 `Mux`
    /// (`mux_if_emit_prob`; decision `0027`) **and** that module was accepted by
    /// the downstream tools (Verilator success + Yosys clean; Icarus when enabled
    /// is enforced via the tool-summary bail). Proves the seventh richer-structured
    /// surface (the first procedural-conditional one) fires by construction and is
    /// downstream-clean, not just that the knob was requested.
    saw_mux_if_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.17b.2b` — at least one module emitted a
    /// procedural `always_comb` `if`/`else if` **priority-chain** emit-projection
    /// of a dynamic-selector `CaseMux` (`case_mux_if_emit_prob`; decision `0028`)
    /// **and** that module was accepted by the downstream tools (Verilator success
    /// plus Yosys clean; Icarus when enabled is enforced via the tool-summary bail).
    /// Proves the eighth richer-structured surface (the N-way `CaseMux` priority
    /// chain) fires by construction and is downstream-clean, not just that the knob
    /// was requested.
    saw_case_mux_if_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.19b.2b` — at least one module emitted a
    /// procedural `always_comb` `if`/`else if` **masked priority-chain**
    /// emit-projection of a dynamic-selector `CasezMux` (`casez_mux_if_emit_prob`;
    /// decision `0029`) **and** that module was accepted by the downstream tools
    /// (Verilator success plus Yosys clean; Icarus when enabled is enforced via the
    /// tool-summary bail). Proves the ninth richer-structured surface (the N-way
    /// wildcard `CasezMux` masked priority chain) fires by construction and is
    /// downstream-clean, not just that the knob was requested.
    saw_casez_mux_if_emit: bool,
    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — at least one module emitted a
    /// **two-level (nested)** `generate for` loop emit-projection
    /// (`nested_generate_loop_emit_prob`; decision `0105`) **and** that module was
    /// accepted by the downstream tools (Verilator success plus Yosys clean; Icarus
    /// when enabled is enforced via the tool-summary bail). Proves the tenth
    /// richer-structured surface fires by construction and is downstream-clean, not
    /// just that the knob was requested.
    saw_nested_generate_loop_emit: bool,
    /// `UNUSED-BITS-OF-SIGNAL.4a3b` — at least one downstream-accepted module holds a
    /// structured gate and none of its structured gates is statically folded. Proves
    /// the population the decision-operand knob acts on was really there.
    saw_structured_gate_with_no_static_fold: bool,
    /// `UNUSED-BITS-OF-SIGNAL.4a3b` — at least one module, accepted or not, holds a
    /// statically folded structured gate. Informational on other runs and a **gap** on
    /// `--decision-operand-gate`, where the knob's claim is that this never happens.
    saw_static_fold: bool,
    /// `UNUSED-BITS-OF-SIGNAL.2b` — at least one downstream-accepted module holds a
    /// selectable `Slice` that took a source something else reads. Proves the knob fired,
    /// which no emitted token could, since it changes which operand a slice is given.
    saw_slice_read_source: bool,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — at least one module emitted a
    /// `case` / `casez` statement carrying the IEEE 1800-2017 §12.5.3 **`unique`**
    /// qualifier (`unique_case_prob`; decision `0044`) **and** that module was
    /// accepted by the downstream tools.
    ///
    /// The acceptance bar is Verilator success **plus** Yosys clean, exactly like
    /// its nine siblings — but for a different reason. For a projection, Yosys
    /// proves the *shape* synthesizes. Here the shape was never in doubt; Yosys
    /// proves the **assertion changes nothing**, which is the claim that matters
    /// for a construct whose whole point is that it is free. Icarus is excluded
    /// from the bar by construction (it is a recorded no-op for `unique`), not by
    /// omission.
    saw_unique_case_qualifier: bool,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — the `priority` half: at least one
    /// module emitted a `priority`-qualified `case` / `casez` statement
    /// (`priority_case_prob`; decision `0044`) and was downstream-accepted. Same
    /// Verilator + Yosys bar; unlike `unique` this one also runs Icarus, which is
    /// silent on `priority`.
    saw_priority_case_qualifier: bool,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — the fact that makes the qualifier
    /// pass's **non-vacuous** exclusion real: at least one downstream-accepted
    /// module carried **both** a case qualifier and an eighth/ninth-surface
    /// `if`/`else if` chain.
    ///
    /// Every other sibling exclusion in the lane is vacuous by target type (no two
    /// passes want the same gate kind). This one bites: a gate the chain surfaces
    /// claimed renders as an `if`/`else if` chain and has **no `case` keyword to
    /// prefix**, so the qualifier pass must skip exactly those and claim the rest.
    /// Without a module in which both populations are non-empty, that predicate is
    /// written, unit-tested, and never exercised end-to-end — the hole decision
    /// `0032` was opened to close, reproduced one construct later.
    saw_case_qualifier_beside_if_chain: bool,
    /// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — at least one
    /// **downstream-accepted** module carried `>= 2` distinct structured-emission
    /// surfaces at once. This is the invariant under test at its robust floor: with
    /// two surfaces live in one module, the later pass's mutual-exclusion predicate
    /// evaluated against a **non-empty** sibling set — the thing every
    /// single-surface gate structurally cannot exercise, because each leaves the
    /// other nine knobs at `0.0`.
    saw_multi_surface_emit_interaction: bool,
    /// `EMIT-SURFACE-INTERACTION-GATE.3` — at least one downstream-accepted module
    /// carried **all nine** non-version-gated surfaces simultaneously. The strong
    /// bar: measured reachable on all three construction strategies with margin, so
    /// it is a real requirement rather than a brittle one.
    saw_all_emit_surfaces_in_one_module: bool,
    /// `EMIT-SURFACE-INTERACTION-GATE.3` — at least one Verilator-accepted module
    /// carried **all ten** surfaces, i.e. the nine plus the version-gated
    /// `union soft` overlay at an IEEE 1800-2023 target. Verilator-only by
    /// construction: Yosys/Icarus reject `union soft` (decision `0010`), so this
    /// fact must not require Yosys the way its two siblings do.
    saw_all_emit_surfaces_with_version_gated_in_one_module: bool,
    /// `EMIT-SURFACE-INTERACTION-GATE.3` — the largest number of distinct
    /// structured-emission surfaces observed together in a single
    /// downstream-accepted module. Recorded (not gated) so the achieved strength of
    /// an interaction run is visible in the report without making the gate brittle.
    max_distinct_emit_surfaces: usize,
    /// `DIFFERENTIAL-SIMULATION.3b.2` — at least one DUT in the
    /// `--diff-sim` per-axis subset achieved byte-equal post-reset
    /// traces across iverilog 13.0 and verilator 5.046. The
    /// first gate to assert downstream-tool *semantic* agreement
    /// on ANVIL output, complementing the existing
    /// parse/synth/lint columns.
    saw_design_with_cross_simulator_agreement: bool,
    /// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — at least one unit in the
    /// `--divergence` subset had two enabled tools disagree on its
    /// acceptance (one accepted while another warned or rejected). This is
    /// an **opportunistic** fact: on valid-by-construction RTL the steady
    /// state is that all tools agree, so a divergence is a genuine
    /// downstream-tool bug — the thing the lane exists to *surface*. It is
    /// therefore **never** a required coverage gate (`compute_coverage_gaps`
    /// never demands it); a gate requiring it would fail on clean output,
    /// which is the normal case (decision `0019`).
    saw_acceptance_divergence: bool,
    /// `MULTI-CLOCK-CDC.3b.2` — at least one DUT carried more
    /// than one declared clock domain
    /// (`Module.clock_domains.len() >= 2`). Lit when the
    /// `multi_clock_prob` scenario fires and the
    /// `promote_to_multi_clock` pass successfully adds a second
    /// domain.
    saw_multi_clock_design: bool,
    /// `MULTI-CLOCK-CDC.3b.2` — at least one DUT carried a
    /// exact 2-flop synchronizer chain. Distinct from
    /// `saw_multi_clock_design`: a module could declare K=2
    /// domains without any synchronizer if the promotion-pass
    /// decline path fired. Both facts together prove the
    /// by-construction synchronizer rule actually executed.
    saw_cdc_2_flop_synchronizer: bool,
    /// `SIGNOFF-SURFACE-EXPANSION.1` — at least one DUT carried a
    /// CDC synchronizer chain with three or more destination-domain
    /// stages. This proves the N-flop synchronizer primitive beyond
    /// the default 2-flop chain.
    saw_cdc_nflop_synchronizer: bool,
    saw_comb_only_module: bool,
    saw_sequential_module: bool,
    saw_priority_encoder: bool,
    saw_comb_mux_one_hot: bool,
    saw_comb_mux_encoded: bool,
    saw_case_mux: bool,
    saw_casez_mux: bool,
    saw_for_fold: bool,
    saw_variable_shift: bool,
    saw_flop_mux_one_hot: bool,
    saw_flop_mux_encoded: bool,
    saw_semantic_gate_merge: bool,
    saw_flop_merge: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScenarioSet {
    Default,
    Phase2Share,
    Phase3Structured,
    Phase4Hierarchy,
    /// `SIGNOFF-AUTOMATION-EXPANSION.2b` — the focused richer-knob-sweep
    /// gate. Promotes the four genuinely-unswept generator knobs
    /// (`operand_duplication_rate`, `mux_arm_duplication_rate`,
    /// `aggregate_array_prob`, and the memory×fsm interplay) into
    /// explicit first-class scenario axes so they fire by construction,
    /// not by chance (ROADMAP steering gap 3). Each is a depth-1 wrapper
    /// design across all three construction strategies.
    SignoffKnobSweep,
    FlopForms,
    SignedOperators,
    GuardedArithmetic,
    ExtendedLogic,
    DataTypes,
    SystemFunctions,
    Preprocessor,
    ParameterPackage,
    IfQualifiers,
    MemoryForms,
    InstanceArrays,
    GatePrimitives,
    NoPortModules,
    Defparam,
    HierarchySyntax,
    /// `SV-VERSION-TARGETING.2b.2b` — the repo-owned per-version
    /// acceptance gate. Sweeps the three IEEE 1800 emission targets
    /// (2012/2017/2023) over a focused comb-leaf / seq-leaf / recursive
    /// hierarchy-design corpus and runs Verilator in the matching
    /// `--language 1800-20xx` standard mode (via the `.2b.2a` selector),
    /// proving each version-targeted corpus is accepted in the matching
    /// tool standard mode. Default `Sv2012` emission is byte-identical to
    /// today; the gate's value is the per-version downstream acceptance
    /// axis, not output divergence (divergence arrives with the future
    /// up-opting leaf `.3`).
    SvVersionSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.2b.2b` — the repo-owned combinational
    /// `function automatic` emit gate. Forces `function_emit_prob = 1.0`
    /// over a comb-only single-module DUT across all three construction
    /// strategies, so every qualifying combinational gate is rendered as a
    /// behaviour-preserving `function automatic` over its direct operands
    /// (decision `0012`). Proves the first richer-structured emission
    /// surface is accepted warning-clean by Verilator + both Yosys modes
    /// (+ Icarus when `--iverilog-compile` is set), gated on the
    /// `saw_combinational_function_emit` coverage fact. Default
    /// `function_emit_prob = 0.0` emission stays byte-identical; the gate
    /// is the opt-in proof axis for the non-default surface.
    FunctionEmitSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.4b.2b` — the repo-owned `generate for`
    /// loop emit gate. Forces `generate_loop_emit_prob = 1.0` over a comb-only
    /// single-module DUT across all three construction strategies, so every
    /// qualifying `{N{x}}` 1-bit-lane replication is rendered as a
    /// behaviour-preserving single-level `generate for` loop (decision
    /// `0013`). Proves the second richer-structured emission surface is
    /// accepted warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is set), gated on the `saw_generate_loop_emit`
    /// coverage fact. Default `generate_loop_emit_prob = 0.0` emission stays
    /// byte-identical; the gate is the opt-in proof axis for the non-default
    /// surface.
    GenerateLoopSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.6b.2b` — the repo-owned combinational
    /// `task automatic` emit gate. Forces `task_emit_prob = 1.0` over a
    /// comb-only single-module DUT across all three construction strategies,
    /// so every qualifying combinational gate is rendered as a
    /// behaviour-preserving `task automatic` over its direct operands, called
    /// from `always_comb` into a `<wire>__tv` output var (decision `0014`).
    /// Proves the third richer-structured emission surface is accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is set), gated on the `saw_combinational_task_emit`
    /// coverage fact. Default `task_emit_prob = 0.0` emission stays
    /// byte-identical; the gate is the opt-in proof axis for the non-default
    /// surface.
    TaskEmitSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.10b.2` — the repo-owned multi-gate-cone
    /// `function automatic` emit gate. Forces `cone_function_emit_prob = 1.0`
    /// over a comb-only single-module DUT across all three construction
    /// strategies, so every qualifying combinational cone (a root gate plus its
    /// single-use interior gates) is rendered as one behaviour-preserving
    /// `function automatic` over the cone's boundary leaves (decision `0016`).
    /// Proves the fifth richer-structured emission surface is accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is set), gated on the `saw_cone_function_emit`
    /// coverage fact. Default `cone_function_emit_prob = 0.0` emission stays
    /// byte-identical; the gate is the opt-in proof axis for the non-default
    /// surface.
    ConeFunctionSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.12b.2b` — the repo-owned multi-output
    /// combinational `task automatic` emit gate. Forces
    /// `multi_output_task_emit_prob = 1.0` over a comb-only single-module DUT
    /// across all three construction strategies, so every qualifying co-supported,
    /// fan-in-independent gate pair is co-emitted as one multi-output
    /// `task automatic` with deduplicated input formals (decision `0025`). Proves
    /// the sixth richer-structured emission surface is accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is set),
    /// gated on the `saw_multi_output_task_emit` coverage fact. Default
    /// `multi_output_task_emit_prob = 0.0` emission stays byte-identical; the gate
    /// is the opt-in proof axis for the non-default surface.
    MultiOutputTaskSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.15b.2` — the repo-owned procedural
    /// `always_comb` `if`/`else` emit gate. Forces `mux_if_emit_prob = 1.0` over a
    /// comb-only single-module DUT across all three construction strategies, so
    /// every qualifying 2:1 `Mux` gate is rendered as a behaviour-preserving
    /// procedural `if`/`else` block writing a `<wire>__cv` output var (decision
    /// `0027`). Proves the seventh richer-structured emission surface (the first
    /// procedural-conditional one) is accepted warning-clean by Verilator + both
    /// Yosys modes (+ Icarus when `--iverilog-compile` is set), gated on the
    /// `saw_mux_if_emit` coverage fact. Default `mux_if_emit_prob = 0.0` emission
    /// stays byte-identical; the gate is the opt-in proof axis for the non-default
    /// surface.
    MuxIfSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.17b.2b` — the repo-owned procedural
    /// `always_comb` `if`/`else if` **priority-chain** emit gate. Forces
    /// `case_mux_if_emit_prob = 1.0` over a `case_mux_prob`-biased comb-only
    /// single-module DUT across all three construction strategies, so every
    /// qualifying dynamic-selector `CaseMux` gate is rendered as a
    /// behaviour-preserving `if`/`else if` priority chain instead of the parallel
    /// `case` statement (decision `0028`). Proves the eighth richer-structured
    /// emission surface (the first N-way procedural priority chain) is accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is set), gated on the `saw_case_mux_if_emit` coverage
    /// fact. Default `case_mux_if_emit_prob = 0.0` emission stays byte-identical;
    /// the gate is the opt-in proof axis for the non-default surface.
    CaseMuxIfSweep,
    /// `STRUCTURED-EMISSION-EXPANSION.19b.2b` — the repo-owned procedural
    /// `always_comb` `if`/`else if` **masked priority-chain** emit gate. Forces
    /// `casez_mux_if_emit_prob = 1.0` over a `casez_mux_prob`-biased comb-only
    /// single-module DUT across all three construction strategies, so every
    /// qualifying dynamic-selector `CasezMux` gate is rendered as a
    /// behaviour-preserving masked `if`/`else if` priority chain (`(sel & care) ==
    /// val` tests) instead of the parallel `casez` statement (decision `0029`).
    /// Proves the ninth richer-structured emission surface (the masked N-way
    /// procedural priority chain) is accepted warning-clean by Verilator + both
    /// Yosys modes (+ Icarus when `--iverilog-compile` is set), gated on the
    /// `saw_casez_mux_if_emit` coverage fact. Default `casez_mux_if_emit_prob = 0.0`
    /// emission stays byte-identical; the gate is the opt-in proof axis for the
    /// non-default surface.
    CasezMuxIfSweep,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` (decision `0044`) — the repo-owned
    /// **case-qualifier** gate, and the first gate whose subject is an
    /// **assertion** rather than a rendering.
    ///
    /// Every emit gate above proves *"the downstream tool ingests this shape"*.
    /// A qualifier changes no shape: `unique` / `priority` prefix the `case` /
    /// `casez` statement the module already emits and make a claim a simulator
    /// checks at runtime and a synthesizer may act on. So the question this gate
    /// asks is different — *"does the tool accept the claim, and does it say
    /// anything about it?"* — and that is why the plan is per qualifier.
    ///
    /// **13 scenarios.** `{unique, priority}` × `{case_mux-biased,
    /// casez_mux-biased}` × three construction strategies (12), plus **one
    /// co-occurrence scenario** where `case_mux_if_emit_prob` /
    /// `casez_mux_if_emit_prob` are also live at `0.25`. That thirteenth is not
    /// decoration: the annotation pass excludes gates the eighth/ninth surfaces
    /// already claimed (a chain has no `case` keyword to prefix), and it is the
    /// lane's **only non-vacuous** sibling exclusion. Without a scenario in which
    /// both fire, that predicate would be written, unit-tested and **never
    /// exercised end-to-end** — the exact hole decision `0032` was opened to close.
    ///
    /// **Per-qualifier tool plans.** `priority` and the co-occurrence scenario run
    /// the full Verilator + both Yosys modes (+ Icarus) plan. `unique` scenarios
    /// drop **only** the Icarus column, which is a recorded accepting no-op: Icarus
    /// exits `0` but prints `vvp.tgt sorry: Case unique/unique0 qualities are
    /// ignored.` once per qualified block. Deliberately **not** routed through
    /// `verilator_only`, which would also drop both Yosys modes — and Yosys is this
    /// surface's strongest column, since identical synthesized cell counts are the
    /// synthesis-side statement that an assertion which holds gives the synthesizer
    /// no new freedom.
    ///
    /// Both knobs default `0.0` ⇒ DUT emission is byte-identical; the gate is the
    /// opt-in proof axis.
    CaseQualifierSweep,
    /// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — the repo-owned
    /// **emit-surface interaction** gate: the only set that runs the structured
    /// emission surfaces *together*.
    ///
    /// Every single-surface gate above sets exactly one `*_emit_prob` to `1.0` and
    /// leaves the rest at `0.0`, so the ten annotation passes' mutual-exclusion
    /// predicates always evaluate against an **empty** sibling set. That exclusion
    /// is the entire soundness argument for stacking ten overlapping projections
    /// onto one gate graph, and it had never been exercised end-to-end.
    ///
    /// Five scenarios, covering both extremes of the same invariant:
    /// - three comb-only DUTs (one per construction strategy) with all nine
    ///   non-version-gated surfaces at `STRUCTURED_EMISSION_MAX_PROB`, so each pass
    ///   claims some gates and leaves others — several surfaces co-occur in one
    ///   module (measured: all nine, on every strategy);
    /// - one **saturation** scenario with all nine at `1.0`, where every later
    ///   pass sees a *full* sibling set and must skip — the exact inverse of the
    ///   always-empty case, and the reason "all knobs on" emits *fewer* shapes;
    /// - one Verilator-only IEEE 1800-2023 scenario adding the tenth surface
    ///   (`soft_union`), kept separate because Yosys/Icarus reject that syntax
    ///   (decision `0010`) and it adds no exclusion pressure of its own.
    ///
    /// Gated on `saw_multi_surface_emit_interaction`,
    /// `saw_all_emit_surfaces_in_one_module`, and
    /// `saw_all_emit_surfaces_with_version_gated_in_one_module`. Every surface stays default-off
    /// ⇒ DUT emission is byte-identical; the gate is the opt-in proof axis.
    EmitSurfaceInteraction,
    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — the repo-owned **two-level
    /// (nested) `generate for`** emit gate. Forces
    /// `nested_generate_loop_emit_prob = 1.0` over a comb-only single-module DUT
    /// across all three construction strategies, so every qualifying `{K{x}}`
    /// replication whose count factors as `A*B` (`A, B >= 2`) is rendered as a
    /// behaviour-preserving `for` inside a `for` over the same lane (decision
    /// `0105`). Proves the tenth richer-structured emission surface — and the
    /// first **nested generate region**, with two genvars and hierarchical block
    /// names — is accepted warning-clean by Verilator + both Yosys modes (+ Icarus
    /// when `--iverilog-compile` is set), gated on the
    /// `saw_nested_generate_loop_emit` coverage fact.
    ///
    /// The single-level `generate_loop_emit_prob` stays at its `0.0` default here,
    /// which is not decoration: the two surfaces share one candidate pool and the
    /// nested pass excludes whatever the single-level pass already claimed, so
    /// leaving it off is what keeps the composite-count replications available to
    /// this surface. Default `nested_generate_loop_emit_prob = 0.0` emission stays
    /// byte-identical; the gate is the opt-in proof axis for the non-default
    /// surface.
    NestedGenerateLoopSweep,
    /// `UNUSED-BITS-OF-SIGNAL.4a3b` — the repo-owned **dynamic decision operand** gate.
    /// Forces `dynamic_decision_operand_prob = 1.0` over comb-only DUTs biased to one
    /// structured block motif at a time, across all three construction strategies.
    ///
    /// **This surface adds no emitted construct**, so unlike every other gate here it
    /// cannot be proved by seeing a token. It changes which operand an existing block
    /// gets, and its claim is an absence: no structured gate is statically folded.
    /// So the coverage contract has two halves, a structured gate must be present and
    /// accepted, and any fold anywhere is a gap. Default
    /// `dynamic_decision_operand_prob = 0.0` emission stays byte-identical.
    DecisionOperandSweep,
    /// `UNUSED-BITS-OF-SIGNAL.2b` — the repo-owned **slice read source** gate. Forces
    /// `slice_read_source_prob = 1.0` over a comb-only DUT with the structured gate bucket
    /// raised, so selectable slices are common, across all three construction strategies.
    /// Like the decision-operand gate this surface adds no emitted construct, so the fact
    /// reads the knob's fire count. Default `0.0` emission stays byte-identical.
    SliceReadSourceSweep,
}

#[derive(Debug, Clone, Serialize, Default)]
struct ShareSweepBucket {
    scenarios: usize,
    modules: usize,
    total_nodes: usize,
    total_shared_nodes: usize,
    avg_nodes_per_module: f64,
    shared_node_fraction: f64,
}

#[derive(Debug, Clone, Serialize, Default)]
struct ShareSweepSummary {
    buckets: BTreeMap<String, ShareSweepBucket>,
}

#[derive(Debug, Clone, Serialize)]
struct ScenarioReport {
    name: String,
    description: String,
    out_dir: String,
    config: Config,
    artifact_kind: String,
    aggregate: AggregateMetrics,
    coverage: CoverageSummary,
    tool_summary: ToolSummary,
    modules: Vec<ModuleReport>,
    designs: Vec<DesignReport>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    memory_inference: Vec<InferredMemoryShape>,
}

#[derive(Debug, Clone, Serialize)]
struct InferredMemoryShape {
    module: String,
    data_width: usize,
    read_ports: usize,
    write_ports: usize,
    clocked_reads: usize,
    clocked_writes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    byte_enable_groups: Option<usize>,
}

/// `Default` is derived solely so `matrix_report_records_every_registered_gate_flag`
/// (`SHADOW-ENUMERATION-SWEEP.3`) can serialize a report without hand-writing a
/// literal — a literal would itself be a shadow of this struct. It is never
/// constructed by the run path, which always fills every field explicitly (and
/// is E0063-enforced in doing so).
#[derive(Debug, Clone, Default, Serialize)]
struct MatrixReport {
    base_seed: u64,
    modules_per_scenario: usize,
    scenario_count: usize,
    total_modules: usize,
    scenario_set: String,
    artifact_kind: String,
    phase1_gate: bool,
    phase2_share_gate: bool,
    phase3_structured_gate: bool,
    phase4_hierarchy_gate: bool,
    #[serde(default)]
    signoff_knob_sweep_gate: bool,
    flop_forms_gate: bool,
    signed_operators_gate: bool,
    #[serde(default)]
    guarded_arithmetic_gate: bool,
    extended_logic_gate: bool,
    #[serde(default)]
    data_types_gate: bool,
    #[serde(default)]
    system_functions_gate: bool,
    #[serde(default)]
    preprocessor_gate: bool,
    #[serde(default)]
    parameter_package_gate: bool,
    #[serde(default)]
    if_qualifiers_gate: bool,
    memory_forms_gate: bool,
    instance_arrays_gate: bool,
    gate_primitives_gate: bool,
    #[serde(default)]
    no_port_modules_gate: bool,
    #[serde(default)]
    defparam_gate: bool,
    #[serde(default)]
    hierarchy_syntax_gate: bool,
    /// `SV-VERSION-TARGETING.2b.2b` — whether `--sv-version-gate` drove
    /// this run. When `true`, every scenario carries a non-default
    /// `sv_version` only via the sweep, Verilator ran in the matching
    /// `--language` mode, and the `saw_sv_version_*_targeted_acceptance`
    /// facts are enforced under `coverage_gaps`.
    #[serde(default)]
    sv_version_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.2b.2b` — whether `--function-emit-gate`
    /// drove this run. When `true`, every scenario forced
    /// `function_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_combinational_function_emit` fact is enforced under
    /// `coverage_gaps`.
    #[serde(default)]
    function_emit_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.4b.2b` — whether `--generate-loop-gate`
    /// drove this run. When `true`, every scenario forced
    /// `generate_loop_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_generate_loop_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    generate_loop_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.6b.2b` — whether `--task-emit-gate`
    /// drove this run. When `true`, every scenario forced
    /// `task_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_combinational_task_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    task_emit_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.10b.2` — whether `--cone-function-gate`
    /// drove this run. When `true`, every scenario forced
    /// `cone_function_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_cone_function_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    cone_function_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.12b.2b` — whether `--multi-output-task-gate`
    /// drove this run. When `true`, every scenario forced
    /// `multi_output_task_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_multi_output_task_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    multi_output_task_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.15b.2` — whether `--mux-if-gate`
    /// drove this run. When `true`, every scenario forced
    /// `mux_if_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_mux_if_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    mux_if_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.17b.2b` — whether `--case-mux-if-gate`
    /// drove this run. When `true`, every scenario forced
    /// `case_mux_if_emit_prob = 1.0` over `case_mux_prob`-biased comb-only DUTs and
    /// the `saw_case_mux_if_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    case_mux_if_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION.19b.2b` — whether `--casez-mux-if-gate`
    /// drove this run. When `true`, every scenario forced
    /// `casez_mux_if_emit_prob = 1.0` over `casez_mux_prob`-biased comb-only DUTs and
    /// the `saw_casez_mux_if_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    casez_mux_if_gate: bool,
    /// `CAPABILITY-BREADTH-EXPANSION.4b.2b` (decision `0044`) — whether
    /// `--case-qualifier-gate` drove this run. When `true`, every scenario forced a
    /// case qualifier at `1.0` over selector-biased comb-only DUTs (one scenario
    /// also leaving the eighth/ninth chain surfaces live), and the three facts
    /// `saw_unique_case_qualifier`, `saw_priority_case_qualifier` and
    /// `saw_case_qualifier_beside_if_chain` are enforced under `coverage_gaps`.
    #[serde(default)]
    case_qualifier_gate: bool,
    /// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — whether
    /// `--emit-surface-interaction-gate` drove this run. When `true`, every
    /// scenario turned on ALL nine non-version-gated `*_emit_prob` at once (one
    /// scenario also the tenth), and the three co-occurrence facts
    /// (`saw_multi_surface_emit_interaction`,
    /// `saw_all_emit_surfaces_in_one_module`,
    /// `saw_all_emit_surfaces_with_version_gated_in_one_module`) are enforced under
    /// `coverage_gaps`.
    #[serde(default)]
    emit_surface_interaction_gate: bool,
    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — whether
    /// `--nested-generate-loop-gate` drove this run. When `true`, every scenario
    /// forced `nested_generate_loop_emit_prob = 1.0` over comb-only DUTs and the
    /// `saw_nested_generate_loop_emit` fact is enforced under `coverage_gaps`.
    #[serde(default)]
    nested_generate_loop_gate: bool,
    /// `UNUSED-BITS-OF-SIGNAL.4a3b` — whether `--decision-operand-gate` drove this run.
    /// When `true`, every scenario forced `dynamic_decision_operand_prob = 1.0` and a
    /// statically folded structured gate is a `coverage_gaps` entry.
    #[serde(default)]
    decision_operand_gate: bool,
    /// `UNUSED-BITS-OF-SIGNAL.2b` — whether `--slice-read-source-gate` drove this run.
    #[serde(default)]
    slice_read_source_gate: bool,
    yosys_mode: String,
    coverage: CoverageSummary,
    coverage_gaps: Vec<String>,
    share_sweep: Option<ShareSweepSummary>,
    tool_summary: ToolSummary,
    scenarios: Vec<ScenarioReport>,
    /// `SIGNOFF-SURFACE-EXPANSION.3` — whether
    /// `--iverilog-compile` was set for this run. When `false`, no
    /// module/design report carries an `iverilog_compile` invocation.
    #[serde(default)]
    iverilog_compile_enabled: bool,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` — whether `--sv2v` was set
    /// for this run. When `false`, no module/design report carries an
    /// `sv2v` invocation.
    #[serde(default)]
    sv2v_enabled: bool,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — whether `--slang` was set
    /// for this run. When `false`, no module/design report carries a
    /// `slang` invocation.
    #[serde(default)]
    slang_enabled: bool,
    /// `TRUST-HARDENING.8c` — what the small designs said, and the bound the column
    /// asked for. `None`, and off the wire, unless the column ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    netlist_equiv: Option<NetlistEquivRun>,
    /// `DIFFERENTIAL-SIMULATION.3b.2` — whether `--diff-sim` was
    /// set for this run. When `false`, `diff_sim_subset` is empty
    /// and no `ModuleReport.diff_sim` is populated.
    #[serde(default)]
    diff_sim_enabled: bool,
    /// `DIFFERENTIAL-SIMULATION.3b.2` — the per-axis subset of
    /// scenario names selected by `select_diff_sim_subset`. The
    /// report is self-describing: a reader can see which scenarios
    /// were actually gated by the diff-sim column.
    #[serde(default)]
    diff_sim_subset: Vec<String>,
    /// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — whether `--divergence` was
    /// set for this run. When `false`, `divergence_subset` is empty and no
    /// `ModuleReport`/`DesignReport.divergence` is populated.
    #[serde(default)]
    divergence_enabled: bool,
    /// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — the per-axis subset of
    /// scenario names selected by `select_diff_sim_subset` (shared with the
    /// diff-sim column) for the acceptance-divergence column. Self-describing:
    /// a reader can see which scenarios carried a `divergence` report.
    #[serde(default)]
    divergence_subset: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RunPlan {
    modules_per_scenario: usize,
    fail_on_coverage_gap: bool,
    total_modules: usize,
}

#[derive(Debug, Clone)]
struct ModulePaths {
    module_index: usize,
    file: String,
    stem: String,
    sv_path: PathBuf,
    checkpoint_path: PathBuf,
}

#[derive(Debug, Clone)]
struct PreparedModule {
    paths: ModulePaths,
    name: String,
    metrics: Metrics,
    sv_text: String,
    sv_hash: String,
}

#[derive(Debug, Clone)]
struct DesignPaths {
    checkpoint_path: PathBuf,
}

#[derive(Debug, Clone)]
struct PreparedDesignFile {
    file: String,
    sv_path: PathBuf,
    sv_text: String,
    sv_hash: String,
}

#[derive(Debug, Clone)]
struct PreparedDesign {
    paths: DesignPaths,
    index: usize,
    top: String,
    hierarchy: HierarchyFacts,
    metrics: DesignMetrics,
    grouped_sv_path: Option<String>,
    modules: Vec<EmittedModuleReport>,
    files: Vec<PreparedDesignFile>,
}

fn main() -> Result<()> {
    let mut cli = Cli::parse();
    if cli.modules_per_scenario == 0 {
        bail!("--modules-per-scenario must be >= 1");
    }
    let runtime_fingerprint = current_runtime_fingerprint().ok();
    let scenario_set = select_scenario_set(&cli)?;

    let scenarios = build_scenarios(cli.base_seed, scenario_set)?;
    if cli.list_scenarios {
        for scenario in &scenarios {
            println!("{}: {}", scenario.name, scenario.description);
        }
        return Ok(());
    }
    ensure!(
        !cli.memory_forms_gate || !cli.skip_yosys,
        "--memory-forms-gate requires Yosys memory inference"
    );
    ensure!(
        !cli.extended_logic_gate || !(cli.skip_verilator || cli.skip_yosys),
        "--extended-logic-gate requires Verilator and Yosys"
    );
    if matches!(
        scenario_set,
        ScenarioSet::DataTypes
            | ScenarioSet::SystemFunctions
            | ScenarioSet::Preprocessor
            | ScenarioSet::ParameterPackage
            | ScenarioSet::IfQualifiers
    ) {
        ensure!(
            !(cli.skip_verilator || cli.skip_yosys),
            "--{}-gate requires Verilator, both Yosys plans and Icarus",
            scenario_set_slug(scenario_set)
        );
        cli.iverilog_compile = true;
        cli.yosys_mode = YosysMode::Both;
    }
    ensure!(
        !cli.instance_arrays_gate || !(cli.skip_verilator || cli.skip_yosys),
        "--instance-arrays-gate requires Verilator and Yosys"
    );
    ensure!(
        !cli.gate_primitives_gate || !(cli.skip_verilator || cli.skip_yosys),
        "--gate-primitives-gate requires Verilator and Yosys"
    );
    ensure!(
        !cli.no_port_modules_gate || !(cli.skip_verilator || cli.skip_yosys),
        "--no-port-modules-gate requires Verilator and Yosys"
    );
    ensure!(
        !cli.defparam_gate || !(cli.skip_verilator || cli.skip_yosys),
        "--defparam-gate requires Verilator and Yosys"
    );
    ensure!(
        !cli.hierarchy_syntax_gate || !(cli.skip_verilator || cli.skip_yosys),
        "--hierarchy-syntax-gate requires Verilator and Yosys"
    );

    let plan = derive_run_plan(&cli, scenarios.len());

    let out_dir = cli
        .out
        .as_ref()
        .context("--out is required unless --list-scenarios is used")?;

    std::fs::create_dir_all(out_dir)
        .with_context(|| format!("create output directory {}", out_dir.display()))?;

    // `DIFFERENTIAL-SIMULATION.3b.2` — compute the per-axis
    // subset once and persist it as a sentinel file
    // (`<out>/.diff-sim-subset`). `materialize_prepared_module`
    // reads this sentinel to decide whether to run the diff-sim
    // column for the scenario it is processing. The sentinel
    // pattern keeps the existing per-scenario API stable.
    let diff_sim_subset: Vec<String> = if cli.diff_sim {
        select_diff_sim_subset(&scenarios)
    } else {
        Vec::new()
    };
    if cli.diff_sim {
        std::fs::write(out_dir.join(".diff-sim-subset"), diff_sim_subset.join("\n"))
            .with_context(|| format!("write diff-sim subset sentinel in {}", out_dir.display()))?;
    }

    // `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — the acceptance-divergence column
    // reuses the *same* per-axis subset selector (`classify_diff_sim_axis`) as
    // diff-sim, but is gated by its own `--divergence` flag and its own
    // `.divergence-subset` sentinel (the two columns are independent). The
    // sentinel keeps the per-scenario materialization API stable, exactly as
    // the diff-sim sentinel does.
    let divergence_subset: Vec<String> = if cli.divergence {
        select_diff_sim_subset(&scenarios)
    } else {
        Vec::new()
    };
    if cli.divergence {
        std::fs::write(
            out_dir.join(".divergence-subset"),
            divergence_subset.join("\n"),
        )
        .with_context(|| format!("write divergence subset sentinel in {}", out_dir.display()))?;
    }

    // `SV-VERSION-TARGETING.2b.2b` — only the per-version gate runs the
    // downstream tools in the matching `--language 1800-20xx` standard
    // mode and lights the per-version acceptance facts. Every other run
    // leaves `version_targeted` false, so Verilator keeps today's
    // byte-identical argv (`language: None`).
    let version_targeted = scenario_set == ScenarioSet::SvVersionSweep;

    // `TRUST-HARDENING.8c` — the small designs hold this column's floor, once per run,
    // before any unit is asked. A wrong answer stops the run here.
    let netlist_equiv_run = match netlist_equiv_runner(&cli) {
        Some(runner) => {
            let work = out_dir.join(".netlist-equiv-instruments");
            let instruments = runner
                .instruments(&work)
                .context("--netlist-equiv cannot hold its floor")?;
            let _ = std::fs::remove_dir_all(&work);
            for bug in &instruments.known_tool_bugs {
                println!("tool_matrix: this host's tools carry a known bug: {bug}");
            }
            Some(NetlistEquivRun {
                cycles: runner.cycles,
                limit_s: runner.limit_s,
                instruments,
            })
        }
        None => {
            if cli.netlist_equiv {
                println!(
                    "tool_matrix: --netlist-equiv asked for and no column recorded: {}",
                    netlist_equiv_absent(&cli).unwrap_or_default()
                );
            }
            None
        }
    };

    let mut scenario_reports = Vec::with_capacity(scenarios.len());
    let mut global_tool_summary = ToolSummary::default();
    let mut global_coverage = CoverageSummary::default();

    for scenario in scenarios {
        let report = run_scenario(
            &scenario,
            &cli,
            &plan,
            out_dir,
            runtime_fingerprint.as_deref(),
            version_targeted,
        )?;
        merge_tool_summary(&mut global_tool_summary, &report.tool_summary);
        merge_coverage(&mut global_coverage, &report.coverage);
        scenario_reports.push(report);
    }

    let share_sweep = (scenario_set == ScenarioSet::Phase2Share)
        .then(|| summarize_share_sweep(&scenario_reports));
    let mut coverage_gaps =
        compute_coverage_gaps(scenario_set, &global_coverage, share_sweep.as_ref());
    if let Some(required_kinds) = required_scenario_gate_kinds(scenario_set) {
        coverage_gaps.extend(
            scenario_reports.iter().flat_map(|report| {
                missing_gate_kinds(&report.name, &report.coverage, required_kinds)
            }),
        );
    }
    if scenario_set == ScenarioSet::MemoryForms {
        coverage_gaps.extend(memory_form_coverage_gaps(&scenario_reports));
    }
    if scenario_set == ScenarioSet::InstanceArrays {
        coverage_gaps.extend(instance_array_coverage_gaps(
            cli.base_seed,
            &scenario_reports,
        ));
    }
    if scenario_set == ScenarioSet::GatePrimitives {
        coverage_gaps.extend(gate_primitive_coverage_gaps(
            cli.base_seed,
            &scenario_reports,
        ));
    }
    if scenario_set == ScenarioSet::NoPortModules {
        coverage_gaps.extend(no_port_module_coverage_gaps(
            cli.base_seed,
            &scenario_reports,
        ));
    }
    if scenario_set == ScenarioSet::Defparam {
        coverage_gaps.extend(defparam_coverage_gaps(cli.base_seed, &scenario_reports));
    }
    if scenario_set == ScenarioSet::HierarchySyntax {
        coverage_gaps.extend(hierarchy_syntax_gaps(cli.base_seed, &scenario_reports));
        if let Err(error) = check_grouped_hierarchy_sources(&scenario_reports, out_dir) {
            coverage_gaps.push(error.to_string());
        }
    }
    let emission_gaps = match scenario_set {
        ScenarioSet::DataTypes => Some(emitted_source_count_gaps(
            &data_type_cases(cli.base_seed),
            &scenario_reports,
            out_dir,
        )),
        ScenarioSet::SystemFunctions => Some(emitted_source_count_gaps(
            &system_function_cases(cli.base_seed),
            &scenario_reports,
            out_dir,
        )),
        ScenarioSet::Preprocessor => {
            Some(preprocessor_gaps(cli.base_seed, &scenario_reports, out_dir))
        }
        ScenarioSet::ParameterPackage => Some(emitted_source_count_gaps(
            &parameter_package_cases(cli.base_seed),
            &scenario_reports,
            out_dir,
        )),
        ScenarioSet::IfQualifiers => Some(emitted_source_count_gaps(
            &if_qualifier_cases(cli.base_seed),
            &scenario_reports,
            out_dir,
        )),
        _ => None,
    };
    if let Some(emission_gaps) = emission_gaps {
        coverage_gaps.extend(emission_gaps);
        let expected_icarus = if scenario_set == ScenarioSet::IfQualifiers {
            plan.modules_per_scenario
        } else {
            plan.total_modules
        };
        coverage_gaps.extend(required_clean_tool_gaps(
            &global_tool_summary,
            plan.total_modules,
            expected_icarus,
        ));
    }
    let report = MatrixReport {
        base_seed: cli.base_seed,
        modules_per_scenario: plan.modules_per_scenario,
        scenario_count: scenario_reports.len(),
        total_modules: plan.total_modules,
        scenario_set: scenario_set_slug(scenario_set).to_string(),
        artifact_kind: artifact_kind_slug(scenario_set).to_string(),
        phase1_gate: cli.phase1_gate,
        phase2_share_gate: cli.phase2_share_gate,
        phase3_structured_gate: cli.phase3_structured_gate,
        phase4_hierarchy_gate: cli.phase4_hierarchy_gate,
        signoff_knob_sweep_gate: cli.signoff_knob_sweep_gate,
        flop_forms_gate: cli.flop_forms_gate,
        signed_operators_gate: cli.signed_operators_gate,
        guarded_arithmetic_gate: cli.guarded_arithmetic_gate,
        extended_logic_gate: cli.extended_logic_gate,
        data_types_gate: cli.data_types_gate,
        system_functions_gate: cli.system_functions_gate,
        preprocessor_gate: cli.preprocessor_gate,
        parameter_package_gate: cli.parameter_package_gate,
        if_qualifiers_gate: cli.if_qualifiers_gate,
        memory_forms_gate: cli.memory_forms_gate,
        instance_arrays_gate: cli.instance_arrays_gate,
        gate_primitives_gate: cli.gate_primitives_gate,
        no_port_modules_gate: cli.no_port_modules_gate,
        defparam_gate: cli.defparam_gate,
        hierarchy_syntax_gate: cli.hierarchy_syntax_gate,
        sv_version_gate: cli.sv_version_gate,
        function_emit_gate: cli.function_emit_gate,
        generate_loop_gate: cli.generate_loop_gate,
        task_emit_gate: cli.task_emit_gate,
        cone_function_gate: cli.cone_function_gate,
        multi_output_task_gate: cli.multi_output_task_gate,
        mux_if_gate: cli.mux_if_gate,
        case_mux_if_gate: cli.case_mux_if_gate,
        casez_mux_if_gate: cli.casez_mux_if_gate,
        case_qualifier_gate: cli.case_qualifier_gate,
        emit_surface_interaction_gate: cli.emit_surface_interaction_gate,
        nested_generate_loop_gate: cli.nested_generate_loop_gate,
        decision_operand_gate: cli.decision_operand_gate,
        slice_read_source_gate: cli.slice_read_source_gate,
        yosys_mode: yosys_mode_slug(cli.yosys_mode).to_string(),
        coverage: global_coverage,
        coverage_gaps,
        share_sweep,
        tool_summary: global_tool_summary,
        scenarios: scenario_reports,
        iverilog_compile_enabled: cli.iverilog_compile,
        sv2v_enabled: cli.sv2v,
        slang_enabled: cli.slang,
        netlist_equiv: netlist_equiv_run,
        diff_sim_enabled: cli.diff_sim,
        diff_sim_subset,
        divergence_enabled: cli.divergence,
        divergence_subset,
    };

    let report_path = out_dir.join("tool_matrix_report.json");
    std::fs::write(&report_path, serde_json::to_string_pretty(&report)?)
        .with_context(|| format!("write {}", report_path.display()))?;

    println!(
        "tool_matrix: {} scenarios, {} {}/scenario, report {}",
        report.scenario_count,
        report.modules_per_scenario,
        report.artifact_kind,
        report_path.display()
    );
    println!("tool_matrix: total modules = {}", report.total_modules);
    println!(
        "tool_matrix: Verilator pass/fail = {}/{}, Yosys without-abc pass/fail = {}/{}, Yosys with-abc pass/fail = {}/{}, Icarus compile pass/fail = {}/{}, sv2v pass/fail = {}/{}, slang pass/fail = {}/{}",
        report.tool_summary.verilator_passed,
        report.tool_summary.verilator_failed,
        report.tool_summary.yosys_without_abc_passed,
        report.tool_summary.yosys_without_abc_failed,
        report.tool_summary.yosys_with_abc_passed,
        report.tool_summary.yosys_with_abc_failed,
        report.tool_summary.iverilog_compile_passed,
        report.tool_summary.iverilog_compile_failed,
        report.tool_summary.sv2v_passed,
        report.tool_summary.sv2v_failed,
        report.tool_summary.slang_passed,
        report.tool_summary.slang_failed
    );
    for (tool, counts) in &report.tool_summary.acceptance {
        println!(
            "tool_matrix: {tool} acceptance: {} completed ({} accepted, {} warned, {} rejected), {} incomplete, {} not run",
            counts.completed,
            counts.accepted,
            counts.warned,
            counts.rejected,
            counts.incomplete,
            counts.not_run,
        );
    }
    if let Some(share_sweep) = &report.share_sweep {
        for (share_prob, bucket) in &share_sweep.buckets {
            println!(
                "tool_matrix: share_prob={} -> scenarios={}, modules={}, total_nodes={}, total_shared_nodes={}, avg_nodes/module={:.2}, shared_node_fraction={:.4}",
                share_prob,
                bucket.scenarios,
                bucket.modules,
                bucket.total_nodes,
                bucket.total_shared_nodes,
                bucket.avg_nodes_per_module,
                bucket.shared_node_fraction
            );
        }
    }
    if !report.coverage_gaps.is_empty() {
        println!(
            "tool_matrix: coverage gaps detected ({}): {}",
            report.coverage_gaps.len(),
            report.coverage_gaps.join("; ")
        );
    }

    if let (Some(run), Some(summary)) = (&report.netlist_equiv, &report.tool_summary.netlist_equiv)
    {
        println!(
            "tool_matrix: netlist-equiv {}",
            summary.line(run.cycles, run.limit_s)
        );
        if let Some(failure) = summary.failure() {
            println!("tool_matrix: netlist-equiv cannot read as clean: {failure}");
        }
    }
    if report.tool_summary.any_failed() {
        bail!(
            "tool_matrix detected downstream-tool failures; see {}",
            report_path.display()
        );
    }
    if plan.fail_on_coverage_gap && !report.coverage_gaps.is_empty() {
        bail!(
            "tool_matrix detected coverage gaps; see {}",
            report_path.display()
        );
    }

    Ok(())
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn hash_bytes(bytes: &[u8]) -> String {
    format!("{:016x}", fnv1a64(bytes))
}

fn hash_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)
        .with_context(|| format!("read {}", path.display()))?;
    Ok(hash_bytes(&buf))
}

fn current_runtime_fingerprint() -> Result<String> {
    let exe = std::env::current_exe().context("resolve current tool_matrix executable")?;
    hash_file(&exe)
}

/// How a gate raises the unit count, since the two shapes are not
/// interchangeable: the Phase 1/2/3 gates specify a **total** corpus size and
/// divide it across however many scenarios their set happens to hold, while
/// every later gate specifies a **per-scenario** floor directly (the
/// `PHASE4-HIERARCHY` lesson — a stale total budget silently weakened the gate
/// when its scenario count grew).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitFloor {
    /// Raise the per-scenario count until the whole sweep generates at least
    /// this many units in total.
    TotalAtLeast(usize),
    /// Raise every scenario to at least this many units, independent of the
    /// scenario count.
    PerScenario(usize),
}

/// One registered `tool_matrix` gate — **the single declaration of a gate**
/// (`SHADOW-ENUMERATION-SWEEP.3`, decision `0033`).
///
/// **Why this table exists.** Before it, adding a gate meant editing the same
/// growing set of flags in seven places, and five of them were **silent** on
/// omission: the run-plan unit floor, the `fail_on_coverage_gap` or-chain, the
/// mutual-exclusion sum, the scenario-set selector, and the `bail!` prose. The
/// severe one was `fail_on_coverage_gap` — [`run_matrix`]'s `bail!` is gated on
/// it, so a gate missing from that chain would **run, compute its coverage gaps,
/// ignore them, and exit `0`**. A gate that cannot fail is worse than no gate:
/// its clean exit gets banked as a committed closure digest (decision `0030`)
/// and cited as closure evidence in the live docs. That is the only
/// *false-green* site the decision `0033` audit found anywhere in the repo.
///
/// A gate is now declared **once**, here. [`select_scenario_set`] and
/// [`derive_run_plan`] both read this table, so neither can fall behind it, and
/// `fail_on_coverage_gap` is derived from *"some registered gate is enabled"*
/// rather than from a parallel disjunction that has to be remembered.
///
/// The table itself cannot fall behind the CLI either:
/// `every_cli_gate_flag_is_registered` derives the expected flag set from
/// clap's own `Cli` metadata — decision `0033`'s **R3** rung, and the
/// `knob_catalog_classifies_every_field` pattern — so a `*_gate` flag that
/// exists on `Cli` but not here fails the build. No second hand-written list.
///
/// `--phase1-gate` deliberately maps to [`ScenarioSet::Default`]: it raises the
/// corpus size and arms the coverage-gap check over the *built-in* scenario set
/// rather than selecting a dedicated one.
struct GateSpec {
    /// The CLI flag exactly as clap renders it. Also the source of the
    /// `MatrixReport` field name (`--phase1-gate` ⇒ `phase1_gate`) and of the
    /// mutual-exclusion message, so neither is separately enumerated.
    flag: &'static str,
    /// Reads this gate's own `Cli` field. A fn pointer rather than a field
    /// offset so the table stays a plain `static` with no macro.
    enabled: fn(&Cli) -> bool,
    /// The scenario set this gate selects.
    scenario_set: ScenarioSet,
    /// The unit floor this gate raises the run to.
    unit_floor: UnitFloor,
}

static GATES: &[GateSpec] = &[
    GateSpec {
        flag: "--phase1-gate",
        enabled: |c| c.phase1_gate,
        scenario_set: ScenarioSet::Default,
        unit_floor: UnitFloor::TotalAtLeast(PHASE1_MIN_TOTAL_MODULES),
    },
    GateSpec {
        flag: "--phase2-share-gate",
        enabled: |c| c.phase2_share_gate,
        scenario_set: ScenarioSet::Phase2Share,
        unit_floor: UnitFloor::TotalAtLeast(PHASE2_SHARE_MIN_TOTAL_MODULES),
    },
    GateSpec {
        flag: "--phase3-structured-gate",
        enabled: |c| c.phase3_structured_gate,
        scenario_set: ScenarioSet::Phase3Structured,
        unit_floor: UnitFloor::TotalAtLeast(PHASE3_STRUCTURED_MIN_TOTAL_MODULES),
    },
    GateSpec {
        flag: "--phase4-hierarchy-gate",
        enabled: |c| c.phase4_hierarchy_gate,
        scenario_set: ScenarioSet::Phase4Hierarchy,
        unit_floor: UnitFloor::PerScenario(PHASE4_HIERARCHY_MIN_DESIGNS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--signoff-knob-sweep-gate",
        enabled: |c| c.signoff_knob_sweep_gate,
        scenario_set: ScenarioSet::SignoffKnobSweep,
        unit_floor: UnitFloor::PerScenario(SIGNOFF_KNOB_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--flop-forms-gate",
        enabled: |c| c.flop_forms_gate,
        scenario_set: ScenarioSet::FlopForms,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--signed-operators-gate",
        enabled: |c| c.signed_operators_gate,
        scenario_set: ScenarioSet::SignedOperators,
        unit_floor: UnitFloor::PerScenario(2),
    },
    GateSpec {
        flag: "--guarded-arithmetic-gate",
        enabled: |c| c.guarded_arithmetic_gate,
        scenario_set: ScenarioSet::GuardedArithmetic,
        unit_floor: UnitFloor::PerScenario(2),
    },
    GateSpec {
        flag: "--extended-logic-gate",
        enabled: |c| c.extended_logic_gate,
        scenario_set: ScenarioSet::ExtendedLogic,
        unit_floor: UnitFloor::PerScenario(2),
    },
    GateSpec {
        flag: "--data-types-gate",
        enabled: |c| c.data_types_gate,
        scenario_set: ScenarioSet::DataTypes,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--system-functions-gate",
        enabled: |c| c.system_functions_gate,
        scenario_set: ScenarioSet::SystemFunctions,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--preprocessor-gate",
        enabled: |c| c.preprocessor_gate,
        scenario_set: ScenarioSet::Preprocessor,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--parameter-package-gate",
        enabled: |c| c.parameter_package_gate,
        scenario_set: ScenarioSet::ParameterPackage,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--if-qualifiers-gate",
        enabled: |c| c.if_qualifiers_gate,
        scenario_set: ScenarioSet::IfQualifiers,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--memory-forms-gate",
        enabled: |c| c.memory_forms_gate,
        scenario_set: ScenarioSet::MemoryForms,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--instance-arrays-gate",
        enabled: |c| c.instance_arrays_gate,
        scenario_set: ScenarioSet::InstanceArrays,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--gate-primitives-gate",
        enabled: |c| c.gate_primitives_gate,
        scenario_set: ScenarioSet::GatePrimitives,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--no-port-modules-gate",
        enabled: |c| c.no_port_modules_gate,
        scenario_set: ScenarioSet::NoPortModules,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--defparam-gate",
        enabled: |c| c.defparam_gate,
        scenario_set: ScenarioSet::Defparam,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--hierarchy-syntax-gate",
        enabled: |c| c.hierarchy_syntax_gate,
        scenario_set: ScenarioSet::HierarchySyntax,
        unit_floor: UnitFloor::PerScenario(1),
    },
    GateSpec {
        flag: "--sv-version-gate",
        enabled: |c| c.sv_version_gate,
        scenario_set: ScenarioSet::SvVersionSweep,
        unit_floor: UnitFloor::PerScenario(SV_VERSION_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--function-emit-gate",
        enabled: |c| c.function_emit_gate,
        scenario_set: ScenarioSet::FunctionEmitSweep,
        unit_floor: UnitFloor::PerScenario(FUNCTION_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--generate-loop-gate",
        enabled: |c| c.generate_loop_gate,
        scenario_set: ScenarioSet::GenerateLoopSweep,
        unit_floor: UnitFloor::PerScenario(GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--task-emit-gate",
        enabled: |c| c.task_emit_gate,
        scenario_set: ScenarioSet::TaskEmitSweep,
        unit_floor: UnitFloor::PerScenario(TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--cone-function-gate",
        enabled: |c| c.cone_function_gate,
        scenario_set: ScenarioSet::ConeFunctionSweep,
        unit_floor: UnitFloor::PerScenario(CONE_FUNCTION_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--multi-output-task-gate",
        enabled: |c| c.multi_output_task_gate,
        scenario_set: ScenarioSet::MultiOutputTaskSweep,
        unit_floor: UnitFloor::PerScenario(MULTI_OUTPUT_TASK_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--mux-if-gate",
        enabled: |c| c.mux_if_gate,
        scenario_set: ScenarioSet::MuxIfSweep,
        unit_floor: UnitFloor::PerScenario(MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--case-mux-if-gate",
        enabled: |c| c.case_mux_if_gate,
        scenario_set: ScenarioSet::CaseMuxIfSweep,
        unit_floor: UnitFloor::PerScenario(CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--casez-mux-if-gate",
        enabled: |c| c.casez_mux_if_gate,
        scenario_set: ScenarioSet::CasezMuxIfSweep,
        unit_floor: UnitFloor::PerScenario(CASEZ_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--case-qualifier-gate",
        enabled: |c| c.case_qualifier_gate,
        scenario_set: ScenarioSet::CaseQualifierSweep,
        unit_floor: UnitFloor::PerScenario(CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--emit-surface-interaction-gate",
        enabled: |c| c.emit_surface_interaction_gate,
        scenario_set: ScenarioSet::EmitSurfaceInteraction,
        unit_floor: UnitFloor::PerScenario(EMIT_SURFACE_INTERACTION_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--nested-generate-loop-gate",
        enabled: |c| c.nested_generate_loop_gate,
        scenario_set: ScenarioSet::NestedGenerateLoopSweep,
        unit_floor: UnitFloor::PerScenario(NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--decision-operand-gate",
        enabled: |c| c.decision_operand_gate,
        scenario_set: ScenarioSet::DecisionOperandSweep,
        unit_floor: UnitFloor::PerScenario(DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
    GateSpec {
        flag: "--slice-read-source-gate",
        enabled: |c| c.slice_read_source_gate,
        scenario_set: ScenarioSet::SliceReadSourceSweep,
        unit_floor: UnitFloor::PerScenario(SLICE_READ_SOURCE_SWEEP_MIN_UNITS_PER_SCENARIO),
    },
];

/// The registered gates this invocation enabled, in [`GATES`] order.
fn enabled_gates(cli: &Cli) -> impl Iterator<Item = &'static GateSpec> + '_ {
    GATES.iter().filter(|gate| (gate.enabled)(cli))
}

/// The `MatrixReport` field name a gate's flag maps to (`--phase1-gate` ⇒
/// `phase1_gate`). Derived so the report's gate fields are not a second list.
#[cfg(test)]
fn gate_report_field(flag: &str) -> String {
    flag.trim_start_matches("--").replace('-', "_")
}

fn derive_run_plan(cli: &Cli, scenario_count: usize) -> RunPlan {
    let gate = enabled_gates(cli).next();
    let gate_modules_per_scenario = gate.map_or(1, |gate| match gate.unit_floor {
        UnitFloor::TotalAtLeast(total) => total.div_ceil(scenario_count),
        UnitFloor::PerScenario(per) => per,
    });
    let modules_per_scenario = cli.modules_per_scenario.max(gate_modules_per_scenario);
    let total_modules = modules_per_scenario * scenario_count;
    RunPlan {
        modules_per_scenario,
        // Derived, not enumerated: **any** registered gate arms the
        // coverage-gap `bail!`. This is the line that used to be a
        // fifteen-term disjunction, and omitting a term from it produced a
        // gate that could not fail (decision `0033`, severity S3).
        fail_on_coverage_gap: cli.fail_on_coverage_gap || gate.is_some(),
        total_modules,
    }
}

fn select_scenario_set(cli: &Cli) -> Result<ScenarioSet> {
    let mut enabled = enabled_gates(cli);
    let selected = enabled.next();
    if enabled.next().is_some() {
        let flags: Vec<&str> = GATES.iter().map(|gate| gate.flag).collect();
        let (last, rest) = flags.split_last().expect("GATES is non-empty");
        bail!("{}, and {last} are mutually exclusive", rest.join(", "));
    }
    Ok(selected.map_or(ScenarioSet::Default, |gate| gate.scenario_set))
}

fn build_scenarios(base_seed: u64, scenario_set: ScenarioSet) -> Result<Vec<Scenario>> {
    let scenarios = match scenario_set {
        ScenarioSet::Default => build_default_scenarios(base_seed)?,
        ScenarioSet::Phase2Share => build_phase2_share_scenarios(base_seed)?,
        ScenarioSet::Phase3Structured => build_phase3_structured_scenarios(base_seed)?,
        ScenarioSet::Phase4Hierarchy => build_phase4_hierarchy_scenarios(base_seed)?,
        ScenarioSet::SignoffKnobSweep => build_signoff_knob_sweep_scenarios(base_seed)?,
        ScenarioSet::FlopForms => build_flop_forms_scenarios(base_seed)?,
        ScenarioSet::SignedOperators => build_signed_operator_scenarios(base_seed)?,
        ScenarioSet::GuardedArithmetic => build_guarded_arithmetic_scenarios(base_seed)?,
        ScenarioSet::ExtendedLogic => build_extended_logic_scenarios(base_seed)?,
        ScenarioSet::DataTypes => emission_count_scenarios(data_type_cases(base_seed))?,
        ScenarioSet::SystemFunctions => emission_count_scenarios(system_function_cases(base_seed))?,
        ScenarioSet::Preprocessor => emission_count_scenarios(preprocessor_cases(base_seed))?,
        ScenarioSet::ParameterPackage => {
            emission_count_scenarios(parameter_package_cases(base_seed))?
        }
        ScenarioSet::IfQualifiers => emission_count_scenarios(if_qualifier_cases(base_seed))?,
        ScenarioSet::MemoryForms => build_memory_form_scenarios(base_seed)?,
        ScenarioSet::InstanceArrays => emission_count_scenarios(instance_array_cases(base_seed))?,
        ScenarioSet::GatePrimitives => emission_count_scenarios(gate_primitive_cases(base_seed))?,
        ScenarioSet::NoPortModules => emission_count_scenarios(no_port_module_cases(base_seed))?,
        ScenarioSet::Defparam => emission_count_scenarios(defparam_cases(base_seed))?,
        ScenarioSet::HierarchySyntax => {
            emission_count_scenarios(hierarchy_syntax_cases(base_seed))?
        }
        ScenarioSet::SvVersionSweep => build_sv_version_sweep_scenarios(base_seed)?,
        ScenarioSet::FunctionEmitSweep => build_function_emit_sweep_scenarios(base_seed)?,
        ScenarioSet::GenerateLoopSweep => build_generate_loop_sweep_scenarios(base_seed)?,
        ScenarioSet::TaskEmitSweep => build_task_emit_sweep_scenarios(base_seed)?,
        ScenarioSet::ConeFunctionSweep => build_cone_function_sweep_scenarios(base_seed)?,
        ScenarioSet::MultiOutputTaskSweep => build_multi_output_task_sweep_scenarios(base_seed)?,
        ScenarioSet::MuxIfSweep => build_mux_if_sweep_scenarios(base_seed)?,
        ScenarioSet::CaseMuxIfSweep => build_case_mux_if_sweep_scenarios(base_seed)?,
        ScenarioSet::CasezMuxIfSweep => build_casez_mux_if_sweep_scenarios(base_seed)?,
        ScenarioSet::CaseQualifierSweep => build_case_qualifier_sweep_scenarios(base_seed)?,
        ScenarioSet::EmitSurfaceInteraction => build_emit_surface_interaction_scenarios(base_seed)?,
        ScenarioSet::NestedGenerateLoopSweep => {
            build_nested_generate_loop_sweep_scenarios(base_seed)?
        }
        ScenarioSet::DecisionOperandSweep => build_decision_operand_sweep_scenarios(base_seed)?,
        ScenarioSet::SliceReadSourceSweep => build_slice_read_source_sweep_scenarios(base_seed)?,
    };

    let mut seen = BTreeSet::new();
    for scenario in &scenarios {
        if !seen.insert(scenario.name.clone()) {
            bail!("duplicate scenario name {}", scenario.name);
        }
    }

    Ok(scenarios)
}

fn build_default_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut next_seed = base_seed;

    scenarios.push(make_scenario(
        "int_relaxed_none_default",
        "Interleaved default knobs with relaxed identity mode and no factorization.",
        relaxed_default_config(ConstructionStrategy::Interleaved, next_seed),
    )?);
    next_seed += 1;

    for level in [
        FactorizationLevel::None,
        FactorizationLevel::Cse,
        FactorizationLevel::OperandUnique,
        FactorizationLevel::Commutative,
        FactorizationLevel::Associative,
        FactorizationLevel::ConstantFold,
        FactorizationLevel::Peephole,
        FactorizationLevel::EGraph,
    ] {
        let name = format!("int_nodeid_{}_default", factorization_level_slug(level));
        let description = format!(
            "Interleaved default knobs with node-id identity mode at {}.",
            factorization_level_name(level)
        );
        scenarios.push(make_scenario(
            &name,
            &description,
            nodeid_default_config(ConstructionStrategy::Interleaved, level, next_seed),
        )?);
        next_seed += 1;
    }

    for strategy in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ] {
        let share_name = format!(
            "{}_nodeid_egraph_share_heavy_comb_only",
            strategy_slug(strategy)
        );
        let share_desc = format!(
            "{} strategy, node-id + e-graph, combinational share-heavy profile.",
            construction_strategy_name(strategy)
        );
        scenarios.push(make_scenario(
            &share_name,
            &share_desc,
            share_heavy_comb_only_config(strategy, next_seed, 0.9),
        )?);
        next_seed += 1;

        let motif_name = format!("{}_nodeid_egraph_motif_heavy_seq", strategy_slug(strategy));
        let motif_desc = format!(
            "{} strategy, node-id + e-graph, sequential motif-heavy profile.",
            construction_strategy_name(strategy)
        );
        scenarios.push(make_scenario(
            &motif_name,
            &motif_desc,
            motif_heavy_sequential_config(strategy, next_seed, 0.4),
        )?);
        next_seed += 1;
    }

    // `MULTI-CLOCK-CDC.3b.2` / `SIGNOFF-SURFACE-EXPANSION.1` —
    // multi-clock scenarios. Force `multi_clock_prob = 1.0` + a
    // sequential + narrow-output profile so the promotion pass has an
    // eligible target. The first scenario preserves the exact 2-stage
    // path; the second proves the N-stage path.
    scenarios.push(make_scenario(
        "int_multi_clock_2flop_sync",
        "Interleaved with multi_clock_prob=1.0 + flop_prob=1.0 + min/max-width=1 — exercises the MULTI-CLOCK-CDC.3b promote_to_multi_clock pass; lights saw_multi_clock_design + saw_cdc_2_flop_synchronizer.",
        multi_clock_focus_config(ConstructionStrategy::Interleaved, next_seed),
    )?);
    next_seed += 1;
    scenarios.push(make_scenario(
        "int_multi_clock_3flop_sync",
        "Interleaved with multi_clock_prob=1.0 + cdc_synchronizer_stages=3 + flop_prob=1.0 + min/max-width=1 — exercises the SIGNOFF-SURFACE-EXPANSION.1 N-flop synchronizer path; lights saw_cdc_nflop_synchronizer.",
        multi_clock_nflop_focus_config(ConstructionStrategy::Interleaved, next_seed, 3),
    )?);

    Ok(scenarios)
}

/// `MULTI-CLOCK-CDC.3b.2` — config for the multi-clock scenario
/// in the default sweep. Sequential-favoring (flop_prob=1.0) +
/// narrow outputs (min/max width = 1) so the promotion pass's
/// 1-bit-flop-driven-output eligibility predicate matches; the
/// new ports the pass allocates are bog-standard inputs and
/// don't disturb Verilator/Yosys cleanliness on the existing
/// columns.
fn multi_clock_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    let mut cfg = relaxed_default_config(strategy, seed);
    cfg.multi_clock_prob = 1.0;
    cfg.flop_prob = 1.0;
    cfg.min_width = 1;
    cfg.max_width = 1;
    cfg
}

fn multi_clock_nflop_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
    stages: u32,
) -> Config {
    let mut cfg = multi_clock_focus_config(strategy, seed);
    cfg.cdc_synchronizer_stages = stages;
    cfg
}

fn build_phase2_share_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut next_seed = base_seed;

    for strategy in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ] {
        for share_prob in [0.0, 0.3, 0.9] {
            let share_slug = share_prob_slug(share_prob);
            let share_label = share_prob_label(share_prob);

            let comb_name = format!(
                "{}_nodeid_egraph_comb_share{}",
                strategy_slug(strategy),
                share_slug
            );
            let comb_desc = format!(
                "{} strategy, node-id + e-graph, combinational sharing sweep at share_prob={}.",
                construction_strategy_name(strategy),
                share_label
            );
            scenarios.push(make_scenario(
                &comb_name,
                &comb_desc,
                share_heavy_comb_only_config(strategy, next_seed, share_prob),
            )?);
            next_seed += 1;

            let seq_name = format!(
                "{}_nodeid_egraph_seq_share{}",
                strategy_slug(strategy),
                share_slug
            );
            let seq_desc = format!(
                "{} strategy, node-id + e-graph, sequential sharing sweep at share_prob={}.",
                construction_strategy_name(strategy),
                share_label
            );
            scenarios.push(make_scenario(
                &seq_name,
                &seq_desc,
                motif_heavy_sequential_config(strategy, next_seed, share_prob),
            )?);
            next_seed += 1;
        }
    }

    Ok(scenarios)
}

fn build_phase3_structured_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut next_seed = base_seed;

    for strategy in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ] {
        let strategy_label = construction_strategy_name(strategy);
        let strategy_slug = strategy_slug(strategy);

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_comb_mux"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused combinational mux surface."
            ),
            phase3_comb_mux_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_case_mux"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused procedural case-mux surface."
            ),
            phase3_case_mux_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_casez_mux"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused procedural casez-mux surface."
            ),
            phase3_casez_mux_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_for_fold"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused bounded for-fold surface."
            ),
            phase3_for_fold_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_priority_encoder"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused priority-encoder surface."
            ),
            phase3_priority_encoder_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_flop_mix"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused sequential flop / flop-mux surface."
            ),
            phase3_flop_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;

        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_phase3_slice_concat_varshift"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, focused selectable Slice/Concat plus variable-shift surface."
            ),
            phase3_slice_concat_varshift_focus_config(strategy, next_seed),
        )?);
        next_seed += 1;
    }

    Ok(scenarios)
}

fn build_phase4_hierarchy_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut next_seed = base_seed;

    for strategy in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ] {
        let strategy_label = construction_strategy_name(strategy);
        let strategy_slug = strategy_slug(strategy);

        for (name_suffix, description_suffix, config) in [
            (
                "phase4_hier2_inst2_comb",
                "depth-1 hierarchy with 2 leaf modules, 2 child instances, and exact child/library cardinality with combinational share-heavy children",
                phase4_hierarchy_comb_focus_config(strategy, next_seed, 2, 2),
            ),
            (
                "phase4_hier2_inst4_seq",
                "depth-1 hierarchy with 2 leaf modules, 4 child instances, and reused child definitions with sequential motif-heavy children",
                phase4_hierarchy_seq_focus_config(strategy, next_seed + 1, 2, 4),
            ),
            (
                "phase4_hier4_inst2_comb",
                "depth-1 hierarchy with 4 leaf modules, 2 child instances, and an under-instantiated library with combinational share-heavy children",
                phase4_hierarchy_comb_focus_config(strategy, next_seed + 2, 4, 2),
            ),
            (
                "phase4_recur_d2_b2to3_comb",
                "bounded recursive hierarchy at exact depth 2 with child-instance fallback range [2:3] and combinational share-heavy leaves",
                phase4_recursive_comb_focus_config(strategy, next_seed + 3),
            ),
            (
                "phase4_recur_profile_d2_top4_mid2_seq",
                "bounded recursive hierarchy at exact depth 2 with depth-specific branching override top=4 and depth1=2 plus sequential motif-heavy leaves",
                phase4_recursive_profile_seq_focus_config(strategy, next_seed + 4),
            ),
            (
                "phase4_recur_d2to3_b2_mixed_comb",
                "bounded recursive hierarchy with leaf depths inside [2:3], exact child-instance count 2, and combinational share-heavy leaves so the realized tree mixes shallow and deep branches",
                phase4_recursive_mixed_depth_comb_focus_config(strategy, next_seed + 5),
            ),
            (
                "phase4_recur_d2_b2_ondemand_comb",
                "bounded recursive hierarchy at exact depth 2 with exact child-instance count 2 and fresh on-demand child synthesis per instance slot",
                phase4_recursive_ondemand_comb_focus_config(strategy, next_seed + 6),
            ),
            (
                "phase4_hier2_inst4_parent_state",
                "depth-1 hierarchy with combinational children and explicit parent-local flop state in the hierarchy layer",
                phase4_hierarchy_parent_state_focus_config(strategy, next_seed + 7),
            ),
            (
                "phase4_hier2_inst4_registered_sibling_state",
                "depth-1 hierarchy with combinational children and registered child-to-child routing through parent-local state",
                phase4_hierarchy_registered_sibling_state_focus_config(strategy, next_seed + 8),
            ),
            (
                "phase4_hier2_inst4_registered_sibling_multistage_state",
                "depth-1 hierarchy with combinational children and registered child-to-child routing that chains through earlier parent-local state",
                phase4_hierarchy_registered_sibling_multistage_state_focus_config(
                    strategy,
                    next_seed + 9,
                ),
            ),
            (
                "phase4_hier2_inst4_registered_sibling_mixed_support_state",
                "depth-1 hierarchy with direct registered sibling-routed child inputs whose parent-local D paths mix parent data ports with sibling instance outputs",
                phase4_hierarchy_registered_sibling_mixed_support_focus_config(
                    strategy,
                    next_seed + 33,
                ),
            ),
            (
                "phase4_recur_d2_registered_sibling_mixed_support_state",
                "bounded recursive hierarchy at exact depth 2 where non-top direct registered sibling-routed child inputs mix parent data ports with sibling instance outputs",
                phase4_recursive_registered_sibling_mixed_support_focus_config(
                    strategy,
                    next_seed + 34,
                ),
            ),
            (
                "phase4_recur_d2_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 2 where non-top unregistered parent-composed child-input cones mix parent data ports with sibling instance outputs without helper instances",
                phase4_recursive_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 35,
                ),
            ),
            (
                "phase4_recur_d2_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-output cones mix parent data ports with child outputs without helper instances or parent-local state",
                phase4_recursive_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 36,
                ),
            ),
            (
                "phase4_recur_d2_stateful_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-output cones mix parent data ports, child outputs, and parent-local Qs without helper instances",
                phase4_recursive_stateful_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 37,
                ),
            ),
            (
                "phase4_recur_d2_stateful_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 2 where non-top unregistered parent-composed child-input cones mix parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_stateful_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 38,
                ),
            ),
            (
                "phase4_recur_d2_parent_state",
                "bounded recursive hierarchy at exact depth 2 where non-top parents own local flops without helper instances, sibling routing, registered routing, or parent-composed child-input cones",
                phase4_recursive_parent_state_focus_config(strategy, next_seed + 39),
            ),
            (
                "phase4_recur_d3_parent_state",
                "bounded recursive hierarchy at exact depth 3 where non-top parents at two intermediate layers own local flops without helper instances, sibling routing, registered routing, or parent-composed child-input cones",
                phase4_recursive_d3_parent_state_focus_config(strategy, next_seed + 40),
            ),
            (
                "phase4_recur_d3_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 3 where non-top unregistered parent-composed child-input cones at two intermediate layers mix parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d3_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 41,
                ),
            ),
            (
                "phase4_recur_d3_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 3 where non-top parent-output cones at two intermediate layers mix parent data ports with child outputs without helper instances or parent-local state",
                phase4_recursive_d3_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 42,
                ),
            ),
            (
                "phase4_recur_d3_stateful_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 3 where non-top parent-output cones at two intermediate layers mix parent data ports, child outputs, and parent-local Qs without helper instances",
                phase4_recursive_d3_stateful_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 43,
                ),
            ),
            (
                "phase4_recur_d3_stateful_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 3 where non-top unregistered parent-composed child-input cones at two intermediate layers mix parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_d3_stateful_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 44,
                ),
            ),
            (
                "phase4_recur_d4_parent_state",
                "bounded recursive hierarchy at exact depth 4 where non-top parents at three intermediate layers own local flops without helper instances, sibling routing, registered routing, or parent-composed child-input cones",
                phase4_recursive_d4_parent_state_focus_config(strategy, next_seed + 45),
            ),
            (
                "phase4_recur_d4_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 4 where non-top unregistered parent-composed child-input cones at three intermediate layers mix parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d4_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 46,
                ),
            ),
            (
                "phase4_recur_d4_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 4 where non-top parent-output cones at three intermediate layers mix parent data ports with child outputs without helper instances or parent-local state",
                phase4_recursive_d4_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 47,
                ),
            ),
            (
                "phase4_recur_d4_stateful_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 4 where non-top parent-output cones at three intermediate layers mix parent data ports, child outputs, and parent-local Qs without helper instances",
                phase4_recursive_d4_stateful_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 48,
                ),
            ),
            (
                "phase4_recur_d4_stateful_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 4 where non-top unregistered parent-composed child-input cones at three intermediate layers mix parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_d4_stateful_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 49,
                ),
            ),
            (
                "phase4_recur_d5_parent_state",
                "bounded recursive hierarchy at exact depth 5 where non-top parents at four intermediate layers own local flops without helper instances, sibling routing, registered routing, or parent-composed child-input cones",
                phase4_recursive_d5_parent_state_focus_config(strategy, next_seed + 50),
            ),
            (
                "phase4_recur_d5_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 5 where non-top unregistered parent-composed child-input cones at four intermediate layers mix parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d5_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 51,
                ),
            ),
            (
                "phase4_recur_d5_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 5 where non-top parent outputs at four intermediate layers compose parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d5_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 52,
                ),
            ),
            (
                "phase4_recur_d5_stateful_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 5 where non-top parent outputs at four intermediate layers compose parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_d5_stateful_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 53,
                ),
            ),
            (
                "phase4_recur_d5_stateful_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 5 where non-top unregistered parent-composed child-input cones at four intermediate layers mix parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_d5_stateful_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 54,
                ),
            ),
            (
                "phase4_recur_d6_parent_state",
                "bounded recursive hierarchy at exact depth 6 where non-top parents at five intermediate layers own local flops without helper instances, sibling routing, registered routing, or parent-composed child-input cones",
                phase4_recursive_d6_parent_state_focus_config(strategy, next_seed + 55),
            ),
            (
                "phase4_recur_d6_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 6 where non-top unregistered parent-composed child-input cones at five intermediate layers mix parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d6_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 56,
                ),
            ),
            (
                "phase4_recur_d6_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 6 where non-top parent outputs at five intermediate layers compose parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d6_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 57,
                ),
            ),
            (
                "phase4_recur_d6_stateful_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 6 where non-top parent outputs at five intermediate layers compose parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_d6_stateful_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 58,
                ),
            ),
            (
                "phase4_recur_d6_stateful_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 6 where non-top unregistered parent-composed child-input cones at five intermediate layers mix parent data ports, sibling instance outputs, and parent-local Qs without helper instances (2,2 calibrated)",
                phase4_recursive_d6_stateful_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 59,
                ),
            ),
            (
                "phase4_recur_d7_parent_state",
                "bounded recursive hierarchy at exact depth 7 where non-top parents at six intermediate layers own local flops without helper instances, sibling routing, registered routing, or parent-composed child-input cones",
                phase4_recursive_d7_parent_state_focus_config(strategy, next_seed + 60),
            ),
            (
                "phase4_recur_d7_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 7 where non-top unregistered parent-composed child-input cones at six intermediate layers mix parent data ports with sibling instance outputs without helper instances or parent-local state (2,2 calibrated)",
                phase4_recursive_d7_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 61,
                ),
            ),
            (
                "phase4_recur_d7_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 7 where non-top parent outputs at six intermediate layers compose parent data ports with sibling instance outputs without helper instances or parent-local state",
                phase4_recursive_d7_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 62,
                ),
            ),
            (
                "phase4_recur_d7_stateful_parent_port_composed_output",
                "bounded recursive hierarchy at exact depth 7 where non-top parent outputs at six intermediate layers compose parent data ports, sibling instance outputs, and parent-local Qs without helper instances",
                phase4_recursive_d7_stateful_parent_port_composed_output_focus_config(
                    strategy,
                    next_seed + 63,
                ),
            ),
            (
                "phase4_recur_d7_stateful_parent_composed_mixed_support_child_input",
                "bounded recursive hierarchy at exact depth 7 where non-top unregistered parent-composed child-input cones at six intermediate layers mix parent data ports, sibling instance outputs, and parent-local Qs without helper instances (2,2 calibrated)",
                phase4_recursive_d7_stateful_parent_composed_mixed_support_focus_config(
                    strategy,
                    next_seed + 64,
                ),
            ),
            (
                "phase4_recur_d3_registered_three_stage_parent_composed_chain",
                "bounded recursive hierarchy at exact depth 3 where non-top registered parent-composed child-input bindings chain through at least three parent-local flop stages without helper instances",
                phase4_recursive_registered_three_stage_parent_composed_chain_focus_config(
                    strategy,
                    next_seed + 65,
                ),
            ),
            (
                "phase4_recur_d2_parent_cone_instance_budget5",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-composed child-input cones can spend a five-helper parent-cone budget below the top parent",
                phase4_recursive_parent_cone_instance_budget_5_focus_config(
                    strategy,
                    next_seed + 66,
                ),
            ),
            (
                "phase4_recur_d2_canonical_module_signatures",
                "bounded recursive hierarchy at exact depth 2 used to anchor canonical-module-signature instrumentation in the matrix (first slice of hierarchy-aware identity)",
                phase4_recursive_canonical_module_signature_focus_config(
                    strategy,
                    next_seed + 67,
                ),
            ),
            (
                "phase4_hier1_structurally_duplicate_modules",
                "depth-1 wrapper-lane scenario with 4 tightly-constrained 1-in/1-out/width-1 leaf modules that collapse to a single canonical signature — proves the planner can emit structurally-duplicate Module definitions (HIERARCHY-AWARE-IDENTITY.2)",
                phase4_hierarchy_structurally_duplicate_modules_focus_config(
                    strategy,
                    next_seed + 68,
                ),
            ),
            (
                "phase4_hier1_module_dedup_active",
                "depth-1 wrapper-lane scenario identical to phase4_hier1_structurally_duplicate_modules but with hierarchy_module_dedup = true; proves the post-finalisation dedup pass collapses duplicates downstream-clean (HIERARCHY-AWARE-IDENTITY.4)",
                phase4_hierarchy_module_dedup_active_focus_config(strategy, next_seed + 69),
            ),
            (
                "phase5_width_parameterized",
                "depth-1 wrapper, library mode, width_parameterization_prob = 1.0: the library leaves are built by the rules-first parameterizable constructor and instantiated with per-instance #(.W(v)) overrides. Proves Phase 5 parameterized designs are downstream-clean (PHASE-5-PARAMETERIZATION.2.4)",
                phase5_width_parameterization_focus_config(strategy, next_seed + 70),
            ),
            (
                "phase5b_packed_aggregate",
                "depth-1 wrapper, library mode, aggregate_prob = 1.0: the never-instantiated top wrapper is given a packed-struct emitter projection (data ports folded into one aggregate port + boundary alias wires); leaves stay flat (scaffold scope). Proves Phase 5b packed-aggregate designs are downstream-clean (PHASE-5B-AGGREGATES.2.3)",
                phase5b_packed_aggregate_focus_config(strategy, next_seed + 71),
            ),
            (
                "phase6_inferrable_memory",
                "depth-1 wrapper, library mode, memory_prob = 1.0: the rules-first library leaves are inferrable-memory blocks (synchronous write + registered read) instantiated by the wrapper. Proves Phase 6 inferrable-memory designs are downstream-clean (PHASE-6-ADVANCED-MOTIFS.2.3)",
                phase6_inferrable_memory_focus_config(strategy, next_seed + 72),
            ),
            (
                "phase6_fsm",
                "depth-1 wrapper, library mode, fsm_prob = 1.0: the rules-first library leaves are generated-encoding Moore FSM blocks (encoding-derived state constants + async-reset state register + next-state/Moore case decode) instantiated by the wrapper. Proves Phase 6 generated-encoding FSM designs are downstream-clean (PHASE-6-ADVANCED-MOTIFS.3.4)",
                phase6_fsm_focus_config(strategy, next_seed + 73),
            ),
            (
                "phase6_mealy_fsm",
                "depth-1 wrapper, library mode, fsm_prob = 1.0 + fsm_mealy_prob = 1.0: the rules-first library FSM leaves carry the default-off Mealy output extension (an input-dependent (state_q, sel) output decode mirroring the transition table; the state register stays Moore-clocked). Proves Mealy FSM designs are downstream-clean (CAPABILITY-BREADTH-EXPANSION.2b.2b, decision 0024)",
                phase6_mealy_fsm_focus_config(strategy, next_seed + 74),
            ),
            (
                "phase4_recur_d2_registered_sibling_multistage_state",
                "bounded recursive hierarchy at exact depth 2 where non-top direct registered sibling-routed child inputs chain through earlier parent-local state without helper instances",
                phase4_recursive_registered_sibling_multistage_state_focus_config(
                    strategy,
                    next_seed + 32,
                ),
            ),
            (
                "phase4_hier2_inst4_direct_sibling_parent_cone_instance",
                "depth-1 hierarchy with direct sibling-routed child inputs that instantiate helper children as internal parent-cone sources",
                phase4_hierarchy_direct_sibling_parent_cone_instance_focus_config(
                    strategy,
                    next_seed + 10,
                ),
            ),
            (
                "phase4_recur_d2_direct_sibling_parent_cone_instance",
                "bounded recursive hierarchy at exact depth 2 where non-top direct sibling-routed child inputs instantiate helper children as internal parent-cone sources",
                phase4_recursive_direct_sibling_parent_cone_instance_focus_config(
                    strategy,
                    next_seed + 22,
                ),
            ),
            (
                "phase4_recur_d2_direct_registered_sibling_parent_cone_instance_state",
                "bounded recursive hierarchy at exact depth 2 where non-top direct registered sibling-routed child inputs instantiate helper children as internal parent-cone sources",
                phase4_recursive_direct_registered_sibling_parent_cone_instance_focus_config(
                    strategy,
                    next_seed + 23,
                ),
            ),
            (
                "phase4_hier2_inst4_direct_registered_sibling_parent_cone_instance_state",
                "depth-1 hierarchy with direct registered sibling-routed child inputs whose parent-local D paths instantiate helper children as internal parent-cone sources",
                phase4_hierarchy_direct_registered_sibling_parent_cone_instance_focus_config(
                    strategy,
                    next_seed + 11,
                ),
            ),
            (
                "phase4_hier2_inst4_registered_sibling_parent_cone_instance_multistage_state",
                "depth-1 hierarchy with direct registered sibling-routed child inputs that chain helper-sourced parent-local Qs through later parent-local state",
                phase4_hierarchy_registered_sibling_parent_cone_instance_multistage_focus_config(
                    strategy,
                    next_seed + 18,
                ),
            ),
            (
                "phase4_recur_d2_registered_sibling_parent_cone_instance_multistage_state",
                "bounded recursive hierarchy at exact depth 2 where non-top direct registered sibling-routed child inputs chain helper-sourced parent-local Qs through later parent-local state",
                phase4_recursive_registered_sibling_parent_cone_instance_multistage_focus_config(
                    strategy,
                    next_seed + 25,
                ),
            ),
            (
                "phase4_hier2_inst4_registered_child_input_cone_state",
                "depth-1 hierarchy with combinational children and registered child-input routing through parent-composed logic plus parent-local state",
                phase4_hierarchy_registered_child_input_cone_state_focus_config(
                    strategy,
                    next_seed + 12,
                ),
            ),
            (
                "phase4_recur_d2_registered_mixed_child_input_state",
                "bounded recursive hierarchy at exact depth 2 where non-top registered parent-composed child-input D cones mix parent data ports with child outputs",
                phase4_recursive_registered_mixed_child_input_state_focus_config(
                    strategy,
                    next_seed + 30,
                ),
            ),
            (
                "phase4_recur_d2_registered_multistage_child_input_state",
                "bounded recursive hierarchy at exact depth 2 where non-top registered parent-composed child-input D cones chain through earlier parent-local Qs without helper instances",
                phase4_recursive_registered_multistage_child_input_state_focus_config(
                    strategy,
                    next_seed + 31,
                ),
            ),
            (
                "phase4_recur_d2_registered_parent_cone_instance_state",
                "bounded recursive hierarchy at exact depth 2 where non-top registered parent-composed child-input D cones instantiate helper children as internal parent-cone sources",
                phase4_recursive_registered_parent_cone_instance_focus_config(
                    strategy,
                    next_seed + 24,
                ),
            ),
            (
                "phase4_hier2_inst4_parent_cone_instance",
                "depth-1 hierarchy with combinational children and parent-composed child-input cones that instantiate helper children as internal parent-cone sources",
                phase4_hierarchy_parent_cone_instance_focus_config(strategy, next_seed + 13),
            ),
            (
                "phase4_hier2_inst4_parent_output_cone_instance",
                "depth-1 hierarchy with combinational children and parent-output cones that instantiate helper children as internal parent-cone sources",
                phase4_hierarchy_parent_output_cone_instance_focus_config(
                    strategy,
                    next_seed + 14,
                ),
            ),
            (
                "phase4_recur_d2_parent_output_cone_instance",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-output cones instantiate helper children as internal parent-cone sources",
                phase4_recursive_parent_output_cone_instance_focus_config(
                    strategy,
                    next_seed + 27,
                ),
            ),
            (
                "phase4_hier2_inst4_parent_output_cone_instance_state",
                "depth-1 hierarchy with combinational children and parent-output cones that route helper children through parent-local state",
                phase4_hierarchy_parent_output_cone_instance_state_focus_config(
                    strategy,
                    next_seed + 15,
                ),
            ),
            (
                "phase4_recur_d2_parent_output_cone_instance_state",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-output cones route helper children through parent-local state",
                phase4_recursive_parent_output_cone_instance_state_focus_config(
                    strategy,
                    next_seed + 28,
                ),
            ),
            (
                "phase4_hier2_inst4_parent_cone_instance_budget3",
                "depth-1 hierarchy with combinational children and a three-helper parent-cone instance budget",
                phase4_hierarchy_parent_cone_instance_budget_focus_config(
                    strategy,
                    next_seed + 16,
                ),
            ),
            (
                "phase4_recur_d2_parent_cone_instance_budget3",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-composed child-input cones can spend a three-helper parent-cone budget",
                phase4_recursive_parent_cone_instance_budget_focus_config(
                    strategy,
                    next_seed + 29,
                ),
            ),
            (
                "phase4_hier2_inst4_registered_parent_cone_instance_state",
                "depth-1 hierarchy with combinational children and registered parent-composed child-input cones that instantiate helper children as internal parent-cone sources",
                phase4_hierarchy_registered_parent_cone_instance_focus_config(
                    strategy,
                    next_seed + 17,
                ),
            ),
            (
                "phase4_hier2_inst4_registered_parent_cone_instance_multistage_state",
                "depth-1 hierarchy with registered parent-composed child-input cones that chain helper-sourced parent-local Qs through later parent-composed logic",
                phase4_hierarchy_registered_parent_cone_instance_multistage_focus_config(
                    strategy,
                    next_seed + 19,
                ),
            ),
            (
                "phase4_recur_d2_registered_parent_cone_instance_multistage_state",
                "bounded recursive hierarchy at exact depth 2 where non-top registered parent-composed child-input D cones chain helper-sourced parent-local Qs through later parent-composed logic",
                phase4_recursive_registered_parent_cone_instance_multistage_focus_config(
                    strategy,
                    next_seed + 26,
                ),
            ),
            (
                "phase4_hier2_inst4_parent_cone_instance_state",
                "depth-1 hierarchy with parent-composed child-input helper routes through parent-local state",
                phase4_hierarchy_parent_cone_instance_state_focus_config(
                    strategy,
                    next_seed + 20,
                ),
            ),
            (
                "phase4_recur_d2_parent_cone_instance_state",
                "bounded recursive hierarchy at exact depth 2 where non-top parent-composed child-input helper routes pass through parent-local state",
                phase4_recursive_parent_cone_instance_state_focus_config(
                    strategy,
                    next_seed + 21,
                ),
            ),
        ] {
            scenarios.push(make_scenario(
                &format!("{strategy_slug}_nodeid_egraph_{name_suffix}"),
                &format!(
                    "{strategy_label} strategy, node-id + e-graph, {description_suffix}."
                ),
                config,
            )?);
        }
        next_seed += 38;
    }

    Ok(scenarios)
}

fn make_scenario(name: &str, description: &str, config: Config) -> Result<Scenario> {
    config.validate().map_err(|err| anyhow::anyhow!("{err}"))?;
    Ok(Scenario {
        name: name.to_string(),
        description: description.to_string(),
        config,
    })
}

fn relaxed_default_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::Relaxed,
        factorization_level: FactorizationLevel::None,
        ..Config::default()
    }
}

fn nodeid_default_config(
    strategy: ConstructionStrategy,
    level: FactorizationLevel,
    seed: u64,
) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: level,
        ..Config::default()
    }
}

fn share_heavy_comb_only_config(
    strategy: ConstructionStrategy,
    seed: u64,
    share_prob: f64,
) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        flop_prob: 0.0,
        share_prob,
        terminal_reuse_prob: 0.9,
        constant_prob: 0.05,
        max_depth: 8,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

fn motif_heavy_sequential_config(
    strategy: ConstructionStrategy,
    seed: u64,
    share_prob: f64,
) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        flop_prob: 0.45,
        share_prob,
        terminal_reuse_prob: 0.6,
        constant_prob: 0.15,
        coefficient_prob: 0.6,
        const_shift_amount_prob: 0.95,
        const_comparand_prob: 0.75,
        priority_encoder_prob: 0.25,
        case_mux_prob: 0.25,
        casez_mux_prob: 0.25,
        for_fold_prob: 0.25,
        comb_mux_prob: 0.35,
        gate_shift_weight: 3,
        gate_compare_weight: 3,
        gate_reduce_weight: 2,
        min_inputs: 3,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        min_width: 1,
        max_width: 16,
        max_depth: 7,
        ..Config::default()
    }
}

fn hierarchy_focused_sequential_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    let mut cfg = motif_heavy_sequential_config(strategy, seed, 0.3);
    cfg.flop_prob = 0.3;
    cfg.terminal_reuse_prob = 0.5;
    cfg.constant_prob = 0.1;
    cfg.coefficient_prob = 0.25;
    cfg.const_shift_amount_prob = 0.8;
    cfg.const_comparand_prob = 0.6;
    cfg.priority_encoder_prob = 0.05;
    cfg.case_mux_prob = 0.1;
    cfg.casez_mux_prob = 0.1;
    cfg.for_fold_prob = 0.1;
    cfg.comb_mux_prob = 0.2;
    cfg.min_inputs = 2;
    cfg.max_inputs = 4;
    cfg.min_outputs = 1;
    cfg.max_outputs = 3;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 4;
    cfg.min_mux_arms = 2;
    cfg.max_mux_arms = 4;
    cfg
}

fn phase3_base_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        share_prob: 0.5,
        terminal_reuse_prob: 0.8,
        constant_prob: 0.05,
        min_inputs: 3,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        min_width: 2,
        max_width: 16,
        max_depth: 6,
        min_mux_arms: 2,
        max_mux_arms: 5,
        ..Config::default()
    }
}

fn phase3_comb_mux_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 0.0,
        comb_mux_prob: 1.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 0.0,
        gate_bitwise_weight: 0,
        gate_arith_weight: 0,
        gate_struct_weight: 1,
        gate_compare_weight: 0,
        gate_reduce_weight: 0,
        gate_shift_weight: 0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        ..phase3_base_config(strategy, seed)
    }
}

fn phase3_case_mux_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 1.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 0.0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        ..phase3_base_config(strategy, seed)
    }
}

fn phase3_casez_mux_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 1.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 0.0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        ..phase3_base_config(strategy, seed)
    }
}

fn phase3_for_fold_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 1.0,
        priority_encoder_prob: 0.0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        min_width: 2,
        max_width: 8,
        ..phase3_base_config(strategy, seed)
    }
}

fn phase3_priority_encoder_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 1.0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        constant_prob: 0.0,
        gate_bitwise_weight: 0,
        gate_arith_weight: 0,
        gate_struct_weight: 1,
        gate_compare_weight: 0,
        gate_reduce_weight: 0,
        gate_shift_weight: 0,
        min_width: 2,
        max_width: 3,
        min_mux_arms: 3,
        max_mux_arms: 5,
        ..phase3_base_config(strategy, seed)
    }
}

fn phase3_flop_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 1.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 0.0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        share_prob: 0.4,
        terminal_reuse_prob: 0.6,
        min_width: 2,
        max_width: 16,
        max_depth: 5,
        ..phase3_base_config(strategy, seed)
    }
}

fn phase3_slice_concat_varshift_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 0.0,
        coefficient_prob: 0.0,
        const_shift_amount_prob: 0.0,
        const_comparand_prob: 0.0,
        share_prob: 0.0,
        terminal_reuse_prob: 1.0,
        constant_prob: 0.0,
        gate_bitwise_weight: 0,
        gate_arith_weight: 0,
        gate_struct_weight: 1,
        gate_compare_weight: 0,
        gate_reduce_weight: 0,
        gate_shift_weight: 2,
        min_inputs: 2,
        max_inputs: 4,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 4,
        max_width: 8,
        max_depth: 4,
        ..phase3_base_config(strategy, seed)
    }
}

fn with_hierarchy_wrapper(
    mut cfg: Config,
    num_leaf_modules: u32,
    num_child_instances: u32,
) -> Config {
    cfg.hierarchy_depth = 1;
    cfg.num_leaf_modules = num_leaf_modules;
    cfg.num_child_instances = num_child_instances;
    cfg
}

fn with_recursive_hierarchy(
    mut cfg: Config,
    min_depth: u32,
    max_depth: u32,
    min_child_instances: u32,
    max_child_instances: u32,
) -> Config {
    cfg.min_hierarchy_depth = min_depth;
    cfg.max_hierarchy_depth = max_depth;
    cfg.min_child_instances_per_module = min_child_instances;
    cfg.max_child_instances_per_module = max_child_instances;
    cfg
}

fn with_recursive_hierarchy_profile(
    mut cfg: Config,
    min_depth: u32,
    max_depth: u32,
    min_child_instances: u32,
    max_child_instances: u32,
    child_instances_per_depth: BTreeMap<u32, CountRange>,
) -> Config {
    cfg = with_recursive_hierarchy(
        cfg,
        min_depth,
        max_depth,
        min_child_instances,
        max_child_instances,
    );
    cfg.child_instances_per_module_by_depth = child_instances_per_depth;
    cfg
}

fn with_hierarchy_child_source_mode(
    mut cfg: Config,
    source_mode: HierarchyChildSourceMode,
) -> Config {
    cfg.hierarchy_child_source_mode = source_mode;
    cfg
}

fn phase4_hierarchy_comb_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
    num_leaf_modules: u32,
    num_child_instances: u32,
) -> Config {
    let mut cfg = with_hierarchy_wrapper(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        num_leaf_modules,
        num_child_instances,
    );
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg
}

fn phase4_hierarchy_seq_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
    num_leaf_modules: u32,
    num_child_instances: u32,
) -> Config {
    let mut cfg = with_hierarchy_wrapper(
        hierarchy_focused_sequential_config(strategy, seed),
        num_leaf_modules,
        num_child_instances,
    );
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg
}

fn phase4_recursive_comb_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        3,
    );
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg
}

fn phase4_recursive_profile_seq_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    let mut cfg = with_recursive_hierarchy_profile(
        hierarchy_focused_sequential_config(strategy, seed),
        2,
        2,
        1,
        3,
        BTreeMap::from([
            (0, CountRange { min: 4, max: 4 }),
            (1, CountRange { min: 2, max: 2 }),
        ]),
    );
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg
}

fn phase4_recursive_mixed_depth_comb_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        3,
        2,
        2,
    );
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg
}

fn phase4_recursive_ondemand_comb_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_hierarchy_child_source_mode(
        with_recursive_hierarchy(
            share_heavy_comb_only_config(strategy, seed, 0.9),
            2,
            2,
            2,
            2,
        ),
        HierarchyChildSourceMode::OnDemand,
    );
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg
}

fn phase4_recursive_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_stateful_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_parent_composed_mixed_support_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg
}

fn phase4_recursive_parent_state_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d3_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        3,
        3,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d3_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        3,
        3,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d3_stateful_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d3_parent_port_composed_output_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d3_stateful_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d3_parent_composed_mixed_support_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg
}

fn phase4_recursive_d4_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        4,
        4,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d4_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        4,
        4,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d4_stateful_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d4_parent_port_composed_output_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d4_stateful_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d4_parent_composed_mixed_support_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg
}

fn phase4_recursive_d4_parent_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        4,
        4,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d5_parent_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        5,
        5,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d7_parent_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        7,
        7,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d7_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // Calibration: depth-7 mixed-support cells use 2,2 child-instance bounds
    // (depths 3-5 used 4,4; depth 6 dropped to 2,2). At depth 7 the 4,4 tree
    // would grow to ~5461 internal occurrences, far beyond a safe-slice
    // budget for downstream-clean tools. 2,2/depth-7 yields 127 occurrences
    // and proves the mixed-support surface at exact depth 7 cleanly.
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        7,
        7,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d7_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        7,
        7,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d7_stateful_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d7_parent_port_composed_output_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d7_stateful_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // Calibration: built atop r79's 2,2 child-instance helper for the same
    // safe-slice reason as r77 at depth 6. depths 3-5 used 4,4 for stateful
    // mixed-support cells; at 4,4/depth-7 the gate would explode beyond a
    // safe slice. Closes the depth-7 sweep.
    let mut cfg = phase4_recursive_d7_parent_composed_mixed_support_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg
}

fn phase4_hierarchy_module_dedup_active_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // HIERARCHY-AWARE-IDENTITY.4 anchor scenario. Identical to
    // phase4_hierarchy_structurally_duplicate_modules_focus_config but
    // with hierarchy_module_dedup enabled. The dedup pass collapses
    // the 4 library leaves to 1 surviving leaf, leaving the top + 1
    // leaf = 2 modules total, all structurally distinct
    // (num_distinct == num_modules). Both scenarios stay in the bank
    // so the before/after comparison is visible.
    let mut cfg = phase4_hierarchy_structurally_duplicate_modules_focus_config(strategy, seed);
    cfg.hierarchy_module_dedup = true;
    cfg
}

fn phase5_width_parameterization_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // PHASE-5-PARAMETERIZATION.2.4 anchor scenario. Legacy depth-1
    // wrapper, library child-sourcing (default), shaped exactly like
    // the dedup anchor (4 leaves / 4 instances) so the matrix's
    // leaf/child shape-coverage sets are unperturbed. With
    // `width_parameterization_prob = 1.0` each library leaf is built
    // by the rules-first `build_parameterizable_leaf` constructor (a
    // width-homogeneous combinational leaf), and the parent
    // instantiates them with per-instance in-range `#(.W(v))`
    // overrides (`min_width`/`max_width` span a real range). All
    // hierarchy-routing probabilities are 0.0; the leaves are purely
    // combinational. Suffix `phase5_width_parameterized` is in the
    // matrix unit-test exception list at the bottom of this file.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        width_parameterization_prob: 1.0,
        min_width: 2,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn phase5b_packed_aggregate_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // PHASE-5B-AGGREGATES.2.3 anchor scenario. Shaped EXACTLY like the
    // phase5 / dedup anchor (depth-1 wrapper, library child-sourcing,
    // 4 leaves / 4 instances, all hierarchy-routing probabilities 0.0,
    // purely combinational) so the matrix's leaf/child/range/source
    // shape-coverage sets are unperturbed — only the scenario and
    // module counts grow. The single difference from
    // `phase5_width_parameterization_focus_config` is
    // `aggregate_prob = 1.0` instead of width parameterization: the
    // never-instantiated top wrapper is given a packed-struct emitter
    // projection (the library leaves are instantiated, so the `.2.1`
    // scaffold scope correctly leaves them flat). Suffix
    // `phase5b_packed_aggregate` is in the matrix unit-test exception
    // list at the bottom of this file.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        aggregate_prob: 1.0,
        min_width: 2,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn phase6_inferrable_memory_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // PHASE-6-ADVANCED-MOTIFS.2.3 anchor scenario. Shaped EXACTLY like the
    // phase5 / dedup anchor (depth-1 wrapper, library child-sourcing,
    // 4 leaves / 4 instances, all hierarchy-routing probabilities 0.0,
    // purely combinational) so the matrix's leaf/child/range/source
    // shape-coverage sets are unperturbed — only the scenario and
    // module counts grow. The single difference from
    // `phase5_width_parameterization_focus_config` is
    // `memory_prob = 1.0` instead of width parameterization: the
    // rules-first library leaves are inferrable-memory blocks
    // (synchronous write + registered read) instantiated by the
    // wrapper. Suffix `phase6_inferrable_memory` is in the matrix
    // unit-test exception list at the bottom of this file.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        memory_prob: 1.0,
        min_width: 2,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn phase6_fsm_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // PHASE-6-ADVANCED-MOTIFS.3.4a anchor scenario. Shaped EXACTLY
    // like the phase6_inferrable_memory / phase5 / dedup anchor
    // (depth-1 wrapper, library child-sourcing, 4 leaves / 4
    // instances, all hierarchy-routing probabilities 0.0, purely
    // combinational) so the matrix's leaf/child/range/source
    // shape-coverage sets are unperturbed — only the scenario and
    // module counts grow. The single difference from
    // `phase6_inferrable_memory_focus_config` is `fsm_prob = 1.0`
    // instead of `memory_prob`: the rules-first library leaves are
    // generated-encoding Moore FSM blocks instantiated by the
    // wrapper. Suffix `phase6_fsm` is in the matrix unit-test
    // exception list at the bottom of this file.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        fsm_prob: 1.0,
        min_width: 2,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn phase6_mealy_fsm_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // CAPABILITY-BREADTH-EXPANSION.2b.2b anchor scenario (decision 0024).
    // Shaped EXACTLY like `phase6_fsm_focus_config` (depth-1 wrapper,
    // library child-sourcing, 4 leaves / 4 instances, all hierarchy-routing
    // probabilities 0.0, purely combinational scaffold) so the matrix's
    // leaf/child/range/source shape-coverage sets are unperturbed — only the
    // scenario and module counts grow. The single difference from
    // `phase6_fsm_focus_config` is the added `fsm_mealy_prob = 1.0`: the
    // rules-first library FSM leaves get the default-off **Mealy** output
    // extension (the input-dependent `(state_q, sel)` output decode), so each
    // FSM leaf is a Mealy FSM. `fsm_prob = 1.0` stays — Mealy is a sub-mode of
    // the FSM block, so the block must be built first. Mealy is universally
    // synthesizable, so this runs the full multi-tool plan. Suffix
    // `phase6_mealy_fsm` is in the matrix unit-test exception list at the
    // bottom of this file.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        fsm_prob: 1.0,
        fsm_mealy_prob: 1.0,
        min_width: 2,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn signoff_operand_duplication_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // SIGNOFF-AUTOMATION-EXPANSION.2b anchor scenario for the
    // `operand_duplication_rate` knob (ROADMAP steering gap 3 — make a
    // previously-implicit knob fire by construction). Single-module DUT
    // (no hierarchy): arithmetic-only gate weights so every operator
    // gate is `Add`/`Mul`, a tiny terminal pool (1-2 inputs, no
    // constants, reuse-only) and a 3-4 operand arity so the operand
    // picker frequently re-draws the same `NodeId`, and
    // `operand_duplication_rate = 1.0` so those duplicates are kept
    // instead of re-rolled. Lights `saw_operand_duplication` via the
    // post-hoc `num_operator_gates_with_duplicate_operands` metric;
    // `flop_prob` stays at its default so the cone is large enough to
    // hit the duplication path. Downstream-clean (`a + a` / `a * a`).
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        operand_duplication_rate: 1.0,
        gate_arith_weight: 8,
        gate_bitwise_weight: 0,
        gate_struct_weight: 0,
        gate_compare_weight: 0,
        gate_reduce_weight: 0,
        gate_shift_weight: 0,
        min_inputs: 1,
        max_inputs: 2,
        constant_prob: 0.0,
        terminal_reuse_prob: 1.0,
        min_width: 2,
        max_width: 4,
        min_gate_arity: 3,
        max_gate_arity: 4,
        coefficient_prob: 0.0,
        ..Config::default()
    }
}

fn signoff_mux_arm_duplication_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // SIGNOFF-AUTOMATION-EXPANSION.2b anchor scenario for the
    // `mux_arm_duplication_rate` knob. Single-module DUT: comb-mux-only
    // structured gate weights, forced 2-arm encoded comb muxes
    // (`comb_mux_prob = comb_mux_encoding_prob = 1.0`,
    // `min_mux_arms = max_mux_arms = 2`), and a tiny 1-bit/2-bit
    // terminal pool so the chained-ternary arm and its running tail
    // collapse to the same `NodeId`, producing the degenerate
    // `(sel)?(x):(x)` form once `mux_arm_duplication_rate = 1.0` permits
    // it. Lights `saw_mux_arm_duplication` via `num_muxes_degenerate`;
    // `flop_prob` stays at its default so the cone is rich enough.
    // Downstream-clean (a redundant select Verilator/Yosys fold away).
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        mux_arm_duplication_rate: 1.0,
        comb_mux_prob: 1.0,
        comb_mux_encoding_prob: 1.0,
        min_mux_arms: 2,
        max_mux_arms: 2,
        gate_struct_weight: 8,
        gate_bitwise_weight: 0,
        gate_arith_weight: 0,
        gate_compare_weight: 0,
        gate_reduce_weight: 0,
        gate_shift_weight: 0,
        min_inputs: 1,
        max_inputs: 2,
        constant_prob: 0.0,
        terminal_reuse_prob: 1.0,
        min_width: 1,
        max_width: 2,
        ..Config::default()
    }
}

fn signoff_array_packed_aggregate_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // SIGNOFF-AUTOMATION-EXPANSION.2b anchor for `aggregate_array_prob`
    // — the deferred `AGGREGATE-ARRAY-PACKING.4b` matrix instrumentation.
    // Shaped like the `phase5b_packed_aggregate` anchor (depth-1
    // wrapper, library child-sourcing, 4 leaves / 4 instances, all
    // hierarchy-routing probabilities 0.0, combinational) but with
    // `aggregate_array_prob = 1.0` on top of `aggregate_prob = 1.0` and
    // a UNIFORM data-port width (`min_width == max_width`): `ArrayPacked`
    // is a faithful projection only over a uniform-width group
    // (`src/ir/aggregate.rs`), so a non-uniform group would fall back to
    // `StructPacked`. Lights `saw_array_packed_aggregate_design` via
    // `num_array_packed_aggregate_modules`.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        aggregate_prob: 1.0,
        aggregate_array_prob: 1.0,
        min_width: 8,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn signoff_memory_fsm_interplay_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    // SIGNOFF-AUTOMATION-EXPANSION.2b anchor for the memory×fsm
    // interplay. Shaped like the `phase6_*` anchors (depth-1 wrapper,
    // library child-sourcing, hierarchy-routing probabilities 0.0) but
    // proves a memory module AND an FSM module coexist in ONE design —
    // which the single-knob `phase6_inferrable_memory` / `phase6_fsm`
    // axes cannot. Per-leaf memory-vs-FSM selection in
    // `src/gen/module.rs` is mutually exclusive (memory is rolled first
    // and returns early), so `memory_prob = 1.0` would yield no FSM
    // leaf: this uses `memory_prob = 0.5` + `fsm_prob = 1.0` over 6
    // leaves so roughly half roll memory and the rest fall through to
    // the always-firing FSM roll. Lights
    // `saw_memory_fsm_interplay_design` via `num_memory_modules > 0 &&
    // num_fsm_modules > 0`.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 6,
        num_child_instances: 6,
        memory_prob: 0.5,
        fsm_prob: 1.0,
        min_width: 2,
        max_width: 8,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

/// `SIGNOFF-AUTOMATION-EXPANSION.2b` — the focused richer-knob-sweep
/// scenario set. Promotes the four genuinely-unswept generator knobs
/// into explicit first-class axes, one focused scenario per knob across
/// all three construction strategies (so the universal
/// construction-strategy coverage check is satisfied). Two are
/// single-module DUTs (`operand_duplication_rate`,
/// `mux_arm_duplication_rate`) and two are depth-1 wrapper designs
/// (`aggregate_array_prob`, memory×fsm interplay); the matrix routes
/// each per its config.
fn build_signoff_knob_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut next_seed = base_seed;

    for strategy in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ] {
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        for (name_suffix, description_suffix, config) in [
            (
                "signoff_operand_duplication",
                "operand_duplication_rate = 1.0 over an arithmetic-only tiny-pool DUT — promotes the previously-unswept Add/Mul operand-duplication knob to an explicit axis (lights saw_operand_duplication)",
                signoff_operand_duplication_focus_config(strategy, next_seed),
            ),
            (
                "signoff_mux_arm_duplication",
                "mux_arm_duplication_rate = 1.0 over a 2-arm comb-mux tiny-pool DUT — promotes the previously-unswept degenerate-mux knob to an explicit axis (lights saw_mux_arm_duplication)",
                signoff_mux_arm_duplication_focus_config(strategy, next_seed + 1),
            ),
            (
                "signoff_array_packed_aggregate",
                "depth-1 wrapper, aggregate_prob = aggregate_array_prob = 1.0 over uniform-width data ports — promotes the deferred array-packed-aggregate knob to an explicit axis (lights saw_array_packed_aggregate_design)",
                signoff_array_packed_aggregate_focus_config(strategy, next_seed + 2),
            ),
            (
                "signoff_memory_fsm_interplay",
                "depth-1 wrapper, memory_prob = 0.5 + fsm_prob = 1.0 over 6 leaves — proves a memory module and an FSM module coexist in one design (lights saw_memory_fsm_interplay_design)",
                signoff_memory_fsm_interplay_focus_config(strategy, next_seed + 3),
            ),
        ] {
            scenarios.push(make_scenario(
                &format!("{strategy_slug}_nodeid_egraph_{name_suffix}"),
                &format!("{strategy_label} strategy, node-id + e-graph, {description_suffix}."),
                config,
            )?);
        }
        next_seed += 4;
    }

    Ok(scenarios)
}

fn build_flop_forms_scenarios(seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    for strategy in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ] {
        let baseline = Config {
            seed,
            construction_strategy: strategy,
            flop_prob: 1.0,
            max_flops_per_module: 4,
            max_depth: 4,
            ..Config::default()
        };
        scenarios.push(make_scenario(
            &format!("{}_sync_reset_flops", strategy_slug(strategy)),
            "Ordinary flop cones with active-low synchronous reset.",
            Config {
                flop_sync_reset_prob: 1.0,
                ..baseline.clone()
            },
        )?);
        scenarios.push(make_scenario(
            &format!("{}_active_high_async_reset_flops", strategy_slug(strategy)),
            "Ordinary flop cones with active-high asynchronous reset.",
            Config {
                active_high_reset: true,
                ..baseline.clone()
            },
        )?);
        scenarios.push(make_scenario(
            &format!("{}_falling_edge_flops", strategy_slug(strategy)),
            "Ordinary flop cones with falling-edge clocks.",
            Config {
                falling_edge_clock: true,
                ..baseline.clone()
            },
        )?);
        scenarios.push(make_scenario(
            &format!("{}_resetless_flops", strategy_slug(strategy)),
            "Ordinary flop cones with clock-only state.",
            Config {
                flop_resetless_prob: 1.0,
                ..baseline.clone()
            },
        )?);
        scenarios.push(make_scenario(
            &format!("{}_enabled_flops", strategy_slug(strategy)),
            "Ordinary flop cones with an explicit data-input enable.",
            Config {
                flop_enable_prob: 1.0,
                ..baseline
            },
        )?);
    }
    Ok(scenarios)
}

fn build_signed_operator_scenarios(seed: u64) -> Result<Vec<Scenario>> {
    [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .map(|strategy| {
        make_scenario(
            &format!("{}_signed_operators", strategy_slug(strategy)),
            "Mixed-width combinational cones with signed scalar generation enabled.",
            Config {
                min_outputs: 48,
                max_outputs: 48,
                // One-bit targets admit signed comparison. Wider targets admit
                // the other signed operators.
                min_width: 1,
                signed_arithmetic_prob: 1.0,
                ..scalar_operator_focus_config(seed, strategy)
            },
        )
    })
    .collect()
}

fn build_guarded_arithmetic_scenarios(seed: u64) -> Result<Vec<Scenario>> {
    [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .map(|strategy| {
        make_scenario(
            &format!("{}_guarded_arithmetic", strategy_slug(strategy)),
            "Mixed-width combinational cones with guarded arithmetic enabled.",
            Config {
                min_outputs: 24,
                max_outputs: 24,
                min_width: 2,
                guarded_arithmetic_prob: 1.0,
                ..scalar_operator_focus_config(seed, strategy)
            },
        )
    })
    .collect()
}

fn build_extended_logic_scenarios(seed: u64) -> Result<Vec<Scenario>> {
    [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .map(|strategy| {
        make_scenario(
            &format!("{}_extended_logic", strategy_slug(strategy)),
            "Mixed-width clocked DUTs with logical, reduction, XNOR and case comparison operators.",
            Config {
                min_outputs: 8,
                max_outputs: 8,
                min_width: 1,
                flop_prob: 0.3,
                extended_logic_prob: 0.65,
                ..scalar_operator_focus_config(seed, strategy)
            },
        )
    })
    .collect()
}

fn memory_form_cases() -> impl Iterator<Item = (ConstructionStrategy, MemoryForm, &'static str)> {
    [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .flat_map(|strategy| {
        [
            (MemoryForm::AsyncRead, "async_read"),
            (MemoryForm::ByteWrite, "byte_write"),
            (MemoryForm::TrueDualPort, "true_dual_port"),
        ]
        .into_iter()
        .map(move |(form, name)| (strategy, form, name))
    })
}

fn build_memory_form_scenarios(seed: u64) -> Result<Vec<Scenario>> {
    memory_form_cases()
        .map(|(strategy, memory_form, name)| {
            make_scenario(
                &format!("{}_memory_{name}", strategy_slug(strategy)),
                "A single 24-bit memory with the requested port layout.",
                Config {
                    seed,
                    construction_strategy: strategy,
                    min_width: 24,
                    max_width: 24,
                    memory_prob: 1.0,
                    memory_form,
                    ..Config::default()
                },
            )
        })
        .collect()
}

struct EmissionCountCase<Counts = (usize, usize)> {
    name: &'static str,
    description: &'static str,
    config: Config,
    /// Expected counts in the first artifact.
    counts: Counts,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct DataTypeCounts {
    fsm_enums: usize,
    case_enums: usize,
    bit_outputs: usize,
    integer_outputs: BTreeMap<String, usize>,
    direct_arrays: usize,
    output_unions: usize,
}

fn data_type_cases(seed: u64) -> Vec<EmissionCountCase<DataTypeCounts>> {
    let comb = Config {
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 2,
        max_width: 2,
        max_depth: 1,
        flop_prob: 0.0,
        ..Config::default()
    };
    let mut cases = vec![
        EmissionCountCase {
            name: "data_type_fsm_state_enum",
            description: "Typed state and next state for an ordinary FSM",
            config: Config {
                seed: seed.wrapping_add(42),
                min_width: 4,
                max_width: 8,
                fsm_prob: 1.0,
                fsm_state_enum: true,
                ..Config::default()
            },
            counts: DataTypeCounts {
                fsm_enums: 1,
                ..DataTypeCounts::default()
            },
        },
        EmissionCountCase {
            name: "data_type_case_result_enum",
            description: "Literal-valued case results declared as enums",
            config: Config {
                seed: seed.wrapping_add(42),
                min_width: 4,
                max_width: 4,
                min_outputs: 3,
                max_outputs: 3,
                max_depth: 3,
                flop_prob: 0.0,
                comb_mux_prob: 0.0,
                case_mux_prob: 1.0,
                enum_case_outputs: true,
                ..Config::default()
            },
            counts: DataTypeCounts {
                case_enums: 4,
                ..DataTypeCounts::default()
            },
        },
        EmissionCountCase {
            name: "data_type_bit_outputs",
            description: "Parameterized two-state outputs declared in the body",
            config: Config {
                seed: seed.wrapping_add(42),
                non_ansi_ports: true,
                width_parameterization_prob: 1.0,
                two_state_outputs: true,
                ..comb.clone()
            },
            counts: DataTypeCounts {
                bit_outputs: 3,
                ..DataTypeCounts::default()
            },
        },
        EmissionCountCase {
            name: "data_type_grouped_arrays_and_unions",
            description: "Direct packed-array ports and packed output unions in one hierarchy file",
            config: Config {
                seed: seed.wrapping_add(42),
                hierarchy_depth: 1,
                num_leaf_modules: 2,
                num_child_instances: 2,
                no_port_module: true,
                group_design_modules: true,
                aggregate_prob: 1.0,
                aggregate_array_prob: 1.0,
                direct_packed_array_ports: true,
                output_generate_form: OutputGenerateForm::Case,
                packed_union_output_drives: true,
                ..comb.clone()
            },
            counts: DataTypeCounts {
                direct_arrays: 2,
                output_unions: 8,
                ..DataTypeCounts::default()
            },
        },
    ];
    cases.extend(
        [
            ("data_type_byte", "byte", IntegerOutputType::Byte, 8),
            (
                "data_type_shortint",
                "shortint",
                IntegerOutputType::Shortint,
                16,
            ),
            ("data_type_int", "int", IntegerOutputType::Int, 32),
            (
                "data_type_longint",
                "longint",
                IntegerOutputType::Longint,
                64,
            ),
            (
                "data_type_integer",
                "integer",
                IntegerOutputType::Integer,
                32,
            ),
        ]
        .into_iter()
        .map(
            |(name, keyword, integer_output_type, width)| EmissionCountCase {
                name,
                description:
                    "Native integer output with its fixed width and explicit unsigned signing",
                config: Config {
                    seed,
                    min_width: width,
                    max_width: width,
                    integer_output_type,
                    ..comb.clone()
                },
                counts: DataTypeCounts {
                    integer_outputs: BTreeMap::from([(keyword.to_owned(), 2)]),
                    ..DataTypeCounts::default()
                },
            },
        ),
    );
    cases
}

#[derive(Debug, Default, PartialEq, Eq)]
struct SystemFunctionCounts {
    bits: usize,
    clog2: usize,
    countones: usize,
    onehot: usize,
    onehot0: usize,
}

fn system_function_cases(seed: u64) -> Vec<EmissionCountCase<SystemFunctionCounts>> {
    let mut cases = vec![EmissionCountCase {
        name: "elaboration_width_queries",
        description: "Output width queries and guarded power table widths",
        config: Config {
            seed,
            min_inputs: 2,
            max_inputs: 2,
            min_outputs: 2,
            max_outputs: 2,
            min_width: 4,
            max_width: 4,
            max_depth: 4,
            flop_prob: 0.0,
            guarded_arithmetic_prob: 1.0,
            output_bits_width: true,
            ..Config::default()
        },
        counts: SystemFunctionCounts {
            bits: 2,
            clog2: 2,
            ..SystemFunctionCounts::default()
        },
    }];
    cases.extend(
        [
            (
                "seq_bit_queries",
                ConstructionStrategy::Sequential,
                42,
                15,
                5,
                9,
            ),
            (
                "shuf_bit_queries",
                ConstructionStrategy::Shuffled,
                43,
                36,
                14,
                20,
            ),
            (
                "interleaved_bit_queries",
                ConstructionStrategy::Interleaved,
                42,
                31,
                23,
                30,
            ),
        ]
        .into_iter()
        .map(
            |(name, construction_strategy, offset, countones, onehot, onehot0)| EmissionCountCase {
                name,
                description: "Population count and one-hot queries in ordinary DUT cones",
                config: Config {
                    seed: seed.wrapping_add(offset),
                    construction_strategy,
                    min_inputs: 4,
                    max_inputs: 4,
                    min_outputs: 8,
                    max_outputs: 8,
                    min_width: 1,
                    max_width: 4,
                    max_depth: 4,
                    bit_query_prob: 0.75,
                    ..Config::default()
                },
                counts: SystemFunctionCounts {
                    countones,
                    onehot,
                    onehot0,
                    ..SystemFunctionCounts::default()
                },
            },
        ),
    );
    cases
}

#[derive(Debug, Default, PartialEq, Eq)]
struct PreprocessorCounts {
    macro_invocations: usize,
    macro_scopes: usize,
    inline_headers: usize,
    include_directives: usize,
    keep_attributes: usize,
    module_preambles: usize,
    module_footers: usize,
}

fn preprocessor_cases(seed: u64) -> [EmissionCountCase<PreprocessorCounts>; 3] {
    let flat = Config {
        seed: seed.wrapping_add(42),
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 4,
        max_width: 4,
        max_depth: 2,
        flop_prob: 0.0,
        keep_gate_signal: true,
        ..Config::default()
    };
    [
        EmissionCountCase {
            name: "inline_assignment_macros",
            description: "Nested output macros with in-source definitions and one kept wire",
            config: Config {
                output_assignment_macros: true,
                ..flat.clone()
            },
            counts: PreprocessorCounts {
                macro_invocations: 2,
                macro_scopes: 1,
                inline_headers: 1,
                keep_attributes: 1,
                ..PreprocessorCounts::default()
            },
        },
        EmissionCountCase {
            name: "included_assignment_macros",
            description: "A compilation directive block and a companion macro header in a flat DUT",
            config: Config {
                output_assignment_include: true,
                module_compilation_directives: true,
                ..flat.clone()
            },
            counts: PreprocessorCounts {
                macro_invocations: 2,
                macro_scopes: 1,
                include_directives: 1,
                keep_attributes: 1,
                module_preambles: 1,
                module_footers: 1,
                ..PreprocessorCounts::default()
            },
        },
        EmissionCountCase {
            name: "grouped_assignment_includes",
            description: "Grouped output, one shared header, and a wrapped portless child",
            config: Config {
                hierarchy_depth: 1,
                num_leaf_modules: 2,
                num_child_instances: 2,
                no_port_module: true,
                group_design_modules: true,
                output_generate_form: OutputGenerateForm::Case,
                output_assignment_include: true,
                module_compilation_directives: true,
                ..flat
            },
            counts: PreprocessorCounts {
                macro_invocations: 16,
                macro_scopes: 3,
                inline_headers: 0,
                include_directives: 3,
                keep_attributes: 3,
                module_preambles: 4,
                module_footers: 4,
            },
        },
    ]
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ParameterPackageCounts {
    parameter_types: BTreeMap<String, usize>,
    unbased_selectors: BTreeMap<String, usize>,
    power_width_packages: usize,
    qualified_power_widths: usize,
}

fn parameter_package_cases(seed: u64) -> Vec<EmissionCountCase<ParameterPackageCounts>> {
    let parameter_cases = [
        (
            "int_width_parameter",
            WidthParameterType::Int,
            "int",
            0,
            "'1",
        ),
        (
            "untyped_width_parameter",
            WidthParameterType::Untyped,
            "untyped",
            1,
            "'1",
        ),
        (
            "logic_width_parameter",
            WidthParameterType::Logic,
            "logic",
            2,
            "'0",
        ),
    ];
    let mut cases: Vec<_> = parameter_cases
        .into_iter()
        .map(
            |(name, width_parameter_type, label, offset, selector)| EmissionCountCase {
                name,
                description: "Width parameter declaration with an unbased generate-if selector",
                config: Config {
                    seed: seed.wrapping_add(offset),
                    min_width: 2,
                    max_width: 8,
                    max_depth: 2,
                    flop_prob: 0.0,
                    width_parameterization_prob: 1.0,
                    width_parameter_type,
                    non_ansi_ports: width_parameter_type == WidthParameterType::Logic,
                    output_generate_form: OutputGenerateForm::If,
                    unbased_output_select: true,
                    ..Config::default()
                },
                counts: ParameterPackageCounts {
                    parameter_types: BTreeMap::from([(label.to_owned(), 1)]),
                    unbased_selectors: BTreeMap::from([(selector.to_owned(), 1)]),
                    ..ParameterPackageCounts::default()
                },
            },
        )
        .collect();
    cases.push(EmissionCountCase {
        name: "packaged_power_widths",
        description:
            "Qualified table widths with compilation directives and a generate-case selector",
        config: Config {
            seed,
            min_inputs: 2,
            max_inputs: 2,
            min_outputs: 2,
            max_outputs: 2,
            min_width: 4,
            max_width: 4,
            max_depth: 4,
            flop_prob: 0.0,
            guarded_arithmetic_prob: 1.0,
            package_power_widths: true,
            module_compilation_directives: true,
            output_generate_form: OutputGenerateForm::Case,
            unbased_output_select: true,
            ..Config::default()
        },
        counts: ParameterPackageCounts {
            unbased_selectors: BTreeMap::from([("'1".to_owned(), 1)]),
            power_width_packages: 1,
            qualified_power_widths: 2,
            ..ParameterPackageCounts::default()
        },
    });
    cases
}

#[derive(Debug, Default, PartialEq, Eq)]
struct IfQualifierCounts {
    plain_chains: usize,
    masked_chains: usize,
    qualifiers: BTreeMap<String, usize>,
}

fn if_qualifier_cases(seed: u64) -> Vec<EmissionCountCase<IfQualifierCounts>> {
    let common = Config {
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 4,
        max_width: 4,
        flop_prob: 0.0,
        ..Config::default()
    };
    let plain = Config {
        seed: seed.wrapping_add(42),
        max_depth: 3,
        case_mux_prob: 0.8,
        case_mux_if_emit_prob: 1.0,
        ..common.clone()
    };
    let masked = Config {
        seed,
        max_depth: 4,
        case_mux_prob: 0.0,
        casez_mux_prob: 1.0,
        casez_mux_if_emit_prob: 1.0,
        ..common
    };
    // This first combinational case also supplies the Icarus-compatible
    // artifact when optional differential simulation selects the first axis.
    let mut cases = vec![EmissionCountCase {
        name: "unqualified_masked_if",
        description: "Unqualified masked chains accepted by Icarus and the synthesis tools",
        config: masked.clone(),
        counts: IfQualifierCounts {
            masked_chains: 4,
            ..IfQualifierCounts::default()
        },
    }];
    for (qualifier, label, plain_name, masked_name) in [
        (
            IfChainQualifier::Unique,
            "unique",
            "unique_plain_if",
            "unique_masked_if",
        ),
        (
            IfChainQualifier::Priority,
            "priority",
            "priority_plain_if",
            "priority_masked_if",
        ),
        (
            IfChainQualifier::Unique0,
            "unique0",
            "unique0_plain_if",
            "unique0_masked_if",
        ),
    ] {
        for (name, config, plain_chains, masked_chains) in [
            (plain_name, plain.clone(), 1, 0),
            (masked_name, masked.clone(), 0, 4),
        ] {
            cases.push(EmissionCountCase {
                name,
                description: "Qualified procedural chains accepted by Verilator and Yosys; Icarus skips unsupported syntax",
                config: Config { if_chain_qualifier: qualifier, ..config },
                counts: IfQualifierCounts {
                    plain_chains,
                    masked_chains,
                    qualifiers: BTreeMap::from([(label.to_owned(), plain_chains + masked_chains)]),
                },
            });
        }
    }
    cases
}

fn instance_array_cases(seed: u64) -> [EmissionCountCase; 4] {
    let common = Config {
        instance_arrays: true,
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 4,
        max_width: 4,
        max_depth: 3,
        max_flops_per_module: 1,
        flop_prob: 1.0,
        ..Config::default()
    };
    let specialized = Config {
        hierarchy_depth: 1,
        num_leaf_modules: 1,
        num_child_instances: 5,
        width_parameterization_prob: 1.0,
        positional_param_overrides: true,
        flop_prob: 0.0,
        max_width: 8,
        ..common.clone()
    };
    [
        EmissionCountCase {
            name: "instance_array_clocked",
            description: "Two clocked array elements with wildcard clock and reset bindings.",
            config: Config {
                seed,
                hierarchy_depth: 1,
                num_leaf_modules: 1,
                num_child_instances: 4,
                instance_connection_style: InstanceConnectionStyle::Wildcard,
                ..common.clone()
            },
            counts: (1, 2),
        },
        EmissionCountCase {
            name: "instance_array_recursive",
            description: "Recursive array with non-ANSI declarations and positional bindings.",
            config: Config {
                seed: seed.wrapping_add(1),
                min_hierarchy_depth: 2,
                max_hierarchy_depth: 2,
                min_child_instances_per_module: 3,
                max_child_instances_per_module: 3,
                non_ansi_ports: true,
                instance_connection_style: InstanceConnectionStyle::Positional,
                ..common
            },
            counts: (1, 2),
        },
        EmissionCountCase {
            name: "instance_array_specialized",
            description: "Three array elements with one shared width override.",
            config: Config {
                seed: seed.wrapping_add(7),
                ..specialized.clone()
            },
            counts: (1, 3),
        },
        EmissionCountCase {
            name: "instance_array_incompatible",
            description: "Children with different width overrides remain scalar.",
            config: Config {
                seed: seed.wrapping_add(42),
                min_outputs: 1,
                num_child_instances: 3,
                ..specialized
            },
            counts: (0, 0),
        },
    ]
}

fn gate_primitive_cases(seed: u64) -> [EmissionCountCase; 3] {
    let vector = Config {
        seed: seed.wrapping_add(5),
        gate_primitives: true,
        min_inputs: 3,
        max_inputs: 3,
        min_outputs: 4,
        max_outputs: 4,
        min_width: 4,
        max_width: 4,
        max_depth: 4,
        flop_prob: 0.0,
        ..Config::default()
    };
    [
        EmissionCountCase {
            name: "gate_primitive_scalar",
            description: "Scalar primitives with one lane per declaration.",
            config: Config {
                seed: seed.wrapping_add(1),
                min_width: 1,
                max_width: 1,
                ..vector.clone()
            },
            counts: (3, 3),
        },
        EmissionCountCase {
            name: "gate_primitive_vector",
            description: "Bitwise AND, OR, XOR and NOT in four-bit generated lanes.",
            config: vector.clone(),
            counts: (5, 20),
        },
        EmissionCountCase {
            name: "gate_primitive_expression",
            description: "The same four-bit DUT with ordinary expression drivers.",
            config: Config {
                gate_primitives: false,
                ..vector
            },
            counts: (0, 0),
        },
    ]
}

fn no_port_module_cases(seed: u64) -> [EmissionCountCase; 4] {
    let common = Config {
        seed,
        no_port_module: true,
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 4,
        max_width: 4,
        max_depth: 3,
        max_flops_per_module: 1,
        ..Config::default()
    };
    let clocked = Config {
        hierarchy_depth: 1,
        num_leaf_modules: 1,
        num_child_instances: 4,
        flop_prob: 1.0,
        instance_connection_style: InstanceConnectionStyle::Wildcard,
        instance_arrays: true,
        ..common.clone()
    };
    [
        EmissionCountCase {
            name: "no_port_child_clocked",
            description:
                "Portless leaf beside clocked children with wildcard bindings and arrays enabled.",
            config: clocked.clone(),
            counts: (1, 1),
        },
        EmissionCountCase {
            name: "no_port_child_recursive",
            description: "Portless leaf in recursive hierarchy with non-ANSI and positional forms.",
            config: Config {
                seed: seed.wrapping_add(1),
                min_hierarchy_depth: 2,
                max_hierarchy_depth: 2,
                min_child_instances_per_module: 3,
                max_child_instances_per_module: 3,
                flop_prob: 1.0,
                non_ansi_ports: true,
                instance_connection_style: InstanceConnectionStyle::Positional,
                instance_arrays: true,
                ..common.clone()
            },
            counts: (1, 1),
        },
        EmissionCountCase {
            name: "no_port_child_disabled",
            description: "The same clocked hierarchy with portless emission disabled.",
            config: Config {
                no_port_module: false,
                ..clocked
            },
            counts: (0, 0),
        },
        EmissionCountCase {
            name: "no_port_child_flat",
            description: "A flat DUT with portless emission enabled.",
            config: Config {
                flop_prob: 0.0,
                ..common
            },
            counts: (0, 0),
        },
    ]
}

fn defparam_cases(seed: u64) -> [EmissionCountCase; 4] {
    let common = Config {
        seed: seed.wrapping_add(42),
        defparam_overrides: true,
        width_parameterization_prob: 1.0,
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 1,
        max_outputs: 2,
        min_width: 4,
        max_width: 8,
        max_depth: 3,
        flop_prob: 0.0,
        hierarchy_depth: 1,
        num_leaf_modules: 1,
        num_child_instances: 3,
        ..Config::default()
    };
    let grouped = Config {
        seed: seed.wrapping_add(7),
        min_outputs: 2,
        num_child_instances: 5,
        instance_arrays: true,
        positional_param_overrides: true,
        ..common.clone()
    };
    [
        EmissionCountCase {
            name: "defparam_scalar",
            description: "Three validated widths rendered as scalar defparam statements.",
            config: common.clone(),
            counts: (3, 0),
        },
        EmissionCountCase {
            name: "defparam_array_scalar",
            description: "Defparam targets stay scalar when instance arrays are enabled.",
            config: grouped.clone(),
            counts: (5, 0),
        },
        EmissionCountCase {
            name: "defparam_array_direct",
            description: "The same widths with positional overrides and an array declaration.",
            config: Config {
                defparam_overrides: false,
                ..grouped
            },
            counts: (0, 1),
        },
        EmissionCountCase {
            name: "defparam_mixed_array",
            description: "Scalar defparam targets alongside an unparameterized array.",
            config: Config {
                seed,
                min_outputs: 2,
                num_leaf_modules: 3,
                num_child_instances: 12,
                width_parameterization_prob: 0.5,
                instance_arrays: true,
                no_port_module: true,
                ..common
            },
            counts: (2, 1),
        },
    ]
}

const HIERARCHY_SYNTAX_SPLIT_CASE: &str = "hierarchy_syntax_case_split";
const HIERARCHY_SYNTAX_GROUPED_CASE: &str = "hierarchy_syntax_case_grouped";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct HierarchySyntaxCounts {
    output_ifs: usize,
    output_cases: usize,
    inline_genvars: usize,
    bare_constructs: usize,
    non_ansi_headers: usize,
    named_overrides: usize,
    positional_overrides: usize,
    implicit_connections: usize,
    wildcard_connections: usize,
    positional_connections: usize,
    open_positional_connections: usize,
}

fn hierarchy_syntax_cases(seed: u64) -> [EmissionCountCase<HierarchySyntaxCounts>; 9] {
    let common = Config {
        seed: seed.wrapping_add(42),
        min_inputs: 2,
        max_inputs: 2,
        min_outputs: 2,
        max_outputs: 2,
        min_width: 4,
        max_width: 4,
        max_depth: 3,
        max_flops_per_module: 1,
        flop_prob: 0.0,
        ..Config::default()
    };
    let replication = Config {
        seed: seed.wrapping_add(4),
        min_inputs: 3,
        max_inputs: 5,
        min_outputs: 1,
        max_width: 8,
        constant_prob: 0.0,
        inline_genvar: true,
        ..common.clone()
    };
    let nested = Config {
        hierarchy_depth: 1,
        num_leaf_modules: 2,
        num_child_instances: 2,
        non_ansi_ports: true,
        bare_generate: true,
        nested_generate_loop_emit_prob: 1.0,
        output_generate_form: OutputGenerateForm::Case,
        ..replication.clone()
    };
    let nested_counts = HierarchySyntaxCounts {
        output_cases: 3,
        inline_genvars: 2,
        bare_constructs: 5,
        non_ansi_headers: 3,
        ..HierarchySyntaxCounts::default()
    };
    let parameterized = Config {
        hierarchy_depth: 1,
        num_leaf_modules: 1,
        num_child_instances: 3,
        width_parameterization_prob: 1.0,
        min_outputs: 1,
        max_width: 8,
        ..common.clone()
    };
    let clocked = Config {
        hierarchy_depth: 1,
        num_leaf_modules: 2,
        num_child_instances: 2,
        flop_prob: 1.0,
        ..common.clone()
    };
    [
        EmissionCountCase {
            name: "hierarchy_syntax_output_if",
            description: "One bare output generate-if.",
            config: Config {
                min_outputs: 1,
                max_outputs: 1,
                max_depth: 2,
                comb_mux_prob: 0.0,
                output_generate_form: OutputGenerateForm::If,
                bare_generate: true,
                ..common.clone()
            },
            counts: HierarchySyntaxCounts {
                output_ifs: 1,
                bare_constructs: 1,
                ..HierarchySyntaxCounts::default()
            },
        },
        EmissionCountCase {
            name: "hierarchy_syntax_inline_genvar",
            description: "One inline genvar in an explicit replication region.",
            config: Config {
                generate_loop_emit_prob: 1.0,
                ..replication
            },
            counts: HierarchySyntaxCounts {
                inline_genvars: 1,
                ..HierarchySyntaxCounts::default()
            },
        },
        EmissionCountCase {
            name: HIERARCHY_SYNTAX_SPLIT_CASE,
            description: "Bare cases and nested loops in split non-ANSI definitions.",
            config: nested.clone(),
            counts: nested_counts,
        },
        EmissionCountCase {
            name: HIERARCHY_SYNTAX_GROUPED_CASE,
            description: "The same non-ANSI definitions in one grouped file.",
            config: Config {
                group_design_modules: true,
                ..nested
            },
            counts: nested_counts,
        },
        EmissionCountCase {
            name: "hierarchy_syntax_named_width",
            description: "Three named parameter overrides with ANSI headers.",
            config: parameterized.clone(),
            counts: HierarchySyntaxCounts {
                named_overrides: 3,
                ..HierarchySyntaxCounts::default()
            },
        },
        EmissionCountCase {
            name: "hierarchy_syntax_positional_width",
            description: "Three positional parameter overrides with non-ANSI headers.",
            config: Config {
                positional_param_overrides: true,
                non_ansi_ports: true,
                ..parameterized
            },
            counts: HierarchySyntaxCounts {
                non_ansi_headers: 2,
                positional_overrides: 3,
                ..HierarchySyntaxCounts::default()
            },
        },
        EmissionCountCase {
            name: "hierarchy_syntax_implicit",
            description: "Implicit names for clock and reset bindings.",
            config: Config {
                instance_connection_style: InstanceConnectionStyle::Implicit,
                ..clocked.clone()
            },
            counts: HierarchySyntaxCounts {
                implicit_connections: 4,
                ..HierarchySyntaxCounts::default()
            },
        },
        EmissionCountCase {
            name: "hierarchy_syntax_wildcard",
            description: "Wildcard tokens for the same clocked hierarchy.",
            config: Config {
                instance_connection_style: InstanceConnectionStyle::Wildcard,
                ..clocked
            },
            counts: HierarchySyntaxCounts {
                wildcard_connections: 2,
                ..HierarchySyntaxCounts::default()
            },
        },
        EmissionCountCase {
            name: "hierarchy_syntax_positional_ports",
            description: "Positional lists with a trailing open slot.",
            config: Config {
                seed: seed.wrapping_add(2),
                hierarchy_depth: 1,
                num_leaf_modules: 2,
                num_child_instances: 3,
                max_width: 8,
                instance_connection_style: InstanceConnectionStyle::Positional,
                ..common
            },
            counts: HierarchySyntaxCounts {
                positional_connections: 12,
                open_positional_connections: 1,
                ..HierarchySyntaxCounts::default()
            },
        },
    ]
}

fn emission_count_scenarios<Counts>(
    cases: impl IntoIterator<Item = EmissionCountCase<Counts>>,
) -> Result<Vec<Scenario>> {
    cases
        .into_iter()
        .map(|case| make_scenario(case.name, case.description, case.config))
        .collect()
}

fn scalar_operator_focus_config(seed: u64, strategy: ConstructionStrategy) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        min_inputs: 6,
        max_inputs: 6,
        max_width: 8,
        max_depth: 4,
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.0,
        for_fold_prob: 0.0,
        priority_encoder_prob: 0.0,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.2b.2b` — the repo-owned combinational
/// `function automatic` emit gate. For each of the three construction
/// strategies it emits one comb-only single-module DUT with
/// `function_emit_prob = 1.0`, so every qualifying combinational gate
/// (non-structured, non-`Slice`, non-soft_union, >= 1 operand) is
/// rendered as a behaviour-preserving `function automatic` over its
/// direct operands (decision `0012`). The caller (`--function-emit-gate`)
/// runs the full Verilator + both Yosys modes (+ Icarus when
/// `--iverilog-compile` is set) plan and requires the
/// `saw_combinational_function_emit` coverage fact, proving the first
/// richer-structured emission surface is accepted warning-clean.
///
/// Default `function_emit_prob = 0.0` emission is byte-identical to
/// today; the gate forces the non-default knob, exactly like the
/// `--signoff-knob-sweep-gate` template forces its previously-unswept
/// knobs.
fn build_function_emit_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_function_emit"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with function_emit_prob = 1.0 — projects every qualifying combinational gate to a behaviour-preserving `function automatic` over its direct operands (decision 0012; lights saw_combinational_function_emit)."
            ),
            function_emit_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.2b.2b` anchor config for the
/// combinational `function automatic` emit-projection. A comb-only
/// (`flop_prob = 0.0`) single-module DUT shaped like
/// `share_heavy_comb_only_config` (node-id + e-graph, rich combinational
/// cone) with `function_emit_prob = 1.0` so the gen-time
/// `annotate_function_emit_gates` pass marks every qualifying gate and the
/// emitter renders each as a `function automatic`. node-id + e-graph keeps
/// the cone shapes canonical. Downstream-clean across Verilator + both
/// Yosys modes + Icarus (the live surface was banked clean at
/// `anvil-fe-r2/`).
fn function_emit_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        function_emit_prob: 1.0,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.9,
        constant_prob: 0.05,
        max_depth: 8,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.4b.2b` — the repo-owned `generate for`
/// loop emit gate. For each of the three construction strategies it emits
/// one comb-only single-module DUT with `generate_loop_emit_prob = 1.0`, so
/// every qualifying `{N{x}}` 1-bit-lane replication (the common one-hot
/// `{W{sel}}` mux-mask idiom) is rendered as a behaviour-preserving
/// single-level `generate for` loop (decision `0013`). The caller
/// (`--generate-loop-gate`) runs the full Verilator + both Yosys modes (+
/// Icarus when `--iverilog-compile` is set) plan and requires the
/// `saw_generate_loop_emit` coverage fact, proving the second
/// richer-structured emission surface is accepted warning-clean.
///
/// Default `generate_loop_emit_prob = 0.0` emission is byte-identical to
/// today; the gate forces the non-default knob, exactly like the
/// `--function-emit-gate` template.
fn build_generate_loop_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_generate_loop"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with generate_loop_emit_prob = 1.0 — projects every qualifying {{N{{x}}}} 1-bit-lane replication to a behaviour-preserving single-level `generate for` loop (decision 0013; lights saw_generate_loop_emit)."
            ),
            generate_loop_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.4b.2b` anchor config for the `generate for`
/// loop emit-projection. A comb-only (`flop_prob = 0.0`) single-module DUT
/// shaped like `function_emit_focus_config` (node-id + e-graph, rich
/// combinational cone) with `generate_loop_emit_prob = 1.0` so the gen-time
/// `annotate_generate_loop_gates` pass marks every qualifying `{N{x}}`
/// 1-bit-lane replication and the emitter renders each as a `generate for`
/// loop. The rich combinational cone produces the one-hot `{W{sel}}`
/// mux-mask broadcasts that are the index-regular source; an empirical probe
/// lit a loop on every interleaved seed and the great majority of
/// shuffled/sequential seeds, and with 4 modules/scenario × 3 strategies the
/// `saw_generate_loop_emit` fact lights robustly. Downstream-clean across
/// Verilator + both Yosys modes + Icarus (the live surface was banked clean
/// at `anvil-gl-r1/`).
fn generate_loop_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        generate_loop_emit_prob: 1.0,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.9,
        constant_prob: 0.05,
        max_depth: 8,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.6b.2b` — the repo-owned combinational
/// `task automatic` emit gate. For each of the three construction strategies
/// it emits one comb-only single-module DUT with `task_emit_prob = 1.0`, so
/// every qualifying combinational gate is rendered as a behaviour-preserving
/// `task automatic` over its direct operands, called from `always_comb` into a
/// `<wire>__tv` output var (decision `0014`). The caller (`--task-emit-gate`)
/// runs the full Verilator + both Yosys modes (+ Icarus when
/// `--iverilog-compile` is set) plan and requires the
/// `saw_combinational_task_emit` coverage fact, proving the third
/// richer-structured emission surface is accepted warning-clean.
///
/// Default `task_emit_prob = 0.0` emission is byte-identical to today; the gate
/// forces the non-default knob, exactly like the `--function-emit-gate` /
/// `--generate-loop-gate` templates.
fn build_task_emit_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_task_emit"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with task_emit_prob = 1.0 — projects every qualifying combinational gate to a behaviour-preserving `task automatic` over its direct operands, called from always_comb (decision 0014; lights saw_combinational_task_emit)."
            ),
            task_emit_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.6b.2b` anchor config for the combinational
/// `task automatic` emit-projection. The task surface shares the
/// `function_emit` candidate set (any non-structured, non-`Slice` combinational
/// gate), so this is the `function_emit_focus_config` shape (a comb-only,
/// `flop_prob = 0.0`, node-id + e-graph rich combinational cone) with
/// `task_emit_prob = 1.0` instead — so the gen-time `annotate_task_emit_gates`
/// pass marks every qualifying gate and the emitter renders each as a
/// `task automatic` + `always_comb` call + passthrough `assign`. Downstream-clean
/// across Verilator + both Yosys modes + Icarus (the live surface was banked
/// clean at `anvil-te-r1/`).
fn task_emit_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        task_emit_prob: 1.0,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.9,
        constant_prob: 0.05,
        max_depth: 8,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.10b.2` — the repo-owned multi-gate-cone
/// `function automatic` emit gate. For each of the three construction
/// strategies it emits one comb-only single-module DUT with
/// `cone_function_emit_prob = 1.0`, so every qualifying combinational cone (a
/// root gate plus its single-use interior gates) is rendered as one
/// behaviour-preserving `function automatic` over the cone's boundary leaves,
/// with one function-local per absorbed interior gate (decision `0016`). The
/// caller (`--cone-function-gate`) runs the full Verilator + both Yosys modes
/// (+ Icarus when `--iverilog-compile` is set) plan and requires the
/// `saw_cone_function_emit` coverage fact, proving the fifth richer-structured
/// emission surface is accepted warning-clean.
///
/// Default `cone_function_emit_prob = 0.0` emission is byte-identical to today;
/// the gate forces the non-default knob, exactly like the `--function-emit-gate`
/// / `--task-emit-gate` templates.
fn build_cone_function_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_cone_function"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with cone_function_emit_prob = 1.0 — projects every qualifying combinational cone (root + single-use interior gates) to one behaviour-preserving `function automatic` over the cone's boundary leaves (decision 0016; lights saw_cone_function_emit)."
            ),
            cone_function_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.10b.2` anchor config for the multi-gate-cone
/// `function automatic` emit-projection. Like the `function_emit` /
/// `task_emit` focus configs this is a comb-only (`flop_prob = 0.0`), node-id +
/// e-graph rich combinational cone with `cone_function_emit_prob = 1.0`, so the
/// gen-time `annotate_cone_function_gates` pass marks every qualifying cone and
/// the emitter renders each as a multi-statement `function automatic` + call.
/// One deliberate deviation from the `task_emit_focus_config` shape: a lower
/// `terminal_reuse_prob` (the default `0.3` instead of `0.9`). The cone surface
/// absorbs only **single-use** interior gates, and heavier terminal reuse drives
/// more CSE-induced sharing (multi-use interiors that stay boundary params), so
/// the lower reuse keeps single-use interior gates plentiful and the surface
/// reliably fires. Downstream-clean across Verilator + both Yosys modes + Icarus
/// (the live surface was banked clean at `anvil-cf-sweep/`).
fn cone_function_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        cone_function_emit_prob: 1.0,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.3,
        constant_prob: 0.05,
        max_depth: 8,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.12b.2b` scenario builder for the multi-output
/// combinational `task automatic` emit-projection (decision `0025`). One comb-only
/// `multi_output_task_emit_prob = 1.0` DUT per construction strategy; the caller
/// (`--multi-output-task-gate`) runs the full Verilator + both Yosys modes (+
/// Icarus when `--iverilog-compile` is set) plan and requires the
/// `saw_multi_output_task_emit` coverage fact, proving the sixth richer-structured
/// emission surface is accepted warning-clean.
///
/// Default `multi_output_task_emit_prob = 0.0` emission is byte-identical to today;
/// the gate forces the non-default knob, exactly like the `--cone-function-gate`
/// template.
fn build_multi_output_task_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_multi_output_task"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with multi_output_task_emit_prob = 1.0 — co-emits every qualifying co-supported, fan-in-independent gate pair as one multi-output `task automatic` with deduplicated input formals (decision 0025; lights saw_multi_output_task_emit)."
            ),
            multi_output_task_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.12b.2b` anchor config for the multi-output
/// `task automatic` emit-projection. A comb-only (`flop_prob = 0.0`), node-id +
/// e-graph DUT with `multi_output_task_emit_prob = 1.0`, so the gen-time
/// `annotate_multi_output_task_groups` pass groups every qualifying co-supported
/// pair and the emitter renders each as one multi-output `task automatic` + call.
/// The surface fires only on a co-supported *independent* pair (a fanout signal
/// feeding two sibling gates that don't feed each other), so — unlike the
/// `cone_function_focus_config` — this sets a **high** `terminal_reuse_prob`
/// (`0.6`, so gates reuse shared input terminals → co-support) and a **shallow**
/// `max_depth` (`2`, keeping siblings fan-in-independent) with `min_outputs >= 2`.
/// Downstream-clean across Verilator + both Yosys modes + Icarus (the live surface
/// was banked clean at `anvil-mo-sweep/`).
fn multi_output_task_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        multi_output_task_emit_prob: 1.0,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.6,
        constant_prob: 0.1,
        max_depth: 2,
        min_inputs: 4,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.15b.2` scenario builder for the procedural
/// `always_comb` `if`/`else` emit-projection of a 2:1 `Mux` (decision `0027`).
/// One comb-only `mux_if_emit_prob = 1.0` DUT per construction strategy; the caller
/// (`--mux-if-gate`) runs the full Verilator + both Yosys modes (+ Icarus when
/// `--iverilog-compile` is set) plan and requires the `saw_mux_if_emit` coverage
/// fact, proving the seventh richer-structured emission surface (the first
/// procedural-conditional one) is accepted warning-clean.
///
/// Default `mux_if_emit_prob = 0.0` emission is byte-identical to today; the gate
/// forces the non-default knob, exactly like the `--multi-output-task-gate`
/// template.
fn build_mux_if_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_mux_if"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with mux_if_emit_prob = 1.0 — re-expresses every qualifying 2:1 `Mux` gate as a behaviour-preserving procedural `always_comb` `if`/`else` block writing a `<wire>__cv` output var (decision 0027; lights saw_mux_if_emit)."
            ),
            mux_if_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.15b.2` anchor config for the procedural
/// `always_comb` `if`/`else` emit-projection. A comb-only (`flop_prob = 0.0`),
/// node-id + e-graph DUT with `mux_if_emit_prob = 1.0`, so the gen-time
/// `annotate_mux_if_gates` pass marks every qualifying 2:1 `Mux` and the emitter
/// renders each as a procedural `if`/`else` block. The surface fires only on a
/// plain `GateOp::Mux` (3-operand ternary), so this is **Mux-biased**: it forces
/// the comb-mux block (`comb_mux_prob = 0.9`) down its **encoded chained-ternary**
/// path (`comb_mux_encoding_prob = 1.0`), which builds plain `Mux` gates — the
/// one-hot path instead emits `AND`/`OR` and would yield no `Mux`. Downstream-clean
/// across Verilator + both Yosys modes + Icarus (the live surface was banked clean
/// at `anvil-muxif-genproof.*`).
fn mux_if_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        mux_if_emit_prob: 1.0,
        flop_prob: 0.0,
        comb_mux_prob: 0.9,
        comb_mux_encoding_prob: 1.0,
        constant_prob: 0.1,
        max_depth: 3,
        min_inputs: 4,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.17b.2b` scenario builder for the procedural
/// `always_comb` `if`/`else if` **priority-chain** emit-projection of a
/// dynamic-selector `CaseMux` (decision `0028`). One comb-only
/// `case_mux_if_emit_prob = 1.0` DUT per construction strategy; the caller
/// (`--case-mux-if-gate`) runs the full Verilator + both Yosys modes (+ Icarus
/// when `--iverilog-compile` is set) plan and requires the `saw_case_mux_if_emit`
/// coverage fact, proving the eighth richer-structured emission surface (the first
/// N-way procedural priority chain) is accepted warning-clean.
///
/// Default `case_mux_if_emit_prob = 0.0` emission is byte-identical to today; the
/// gate forces the non-default knob, exactly like the `--mux-if-gate` template.
fn build_case_mux_if_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_case_mux_if"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with case_mux_if_emit_prob = 1.0 — re-expresses every qualifying dynamic-selector `CaseMux` gate as a behaviour-preserving procedural `always_comb` `if`/`else if` priority chain over the same operand refs (decision 0028; lights saw_case_mux_if_emit)."
            ),
            case_mux_if_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.17b.2b` anchor config for the procedural
/// `always_comb` `if`/`else if` priority-chain emit-projection. A comb-only
/// (`flop_prob = 0.0`), node-id + e-graph DUT with `case_mux_if_emit_prob = 1.0`,
/// so the gen-time `annotate_case_mux_if_gates` pass marks every qualifying
/// dynamic-selector `CaseMux` and the emitter renders each as an `if`/`else if`
/// priority chain. The surface fires only on a `GateOp::CaseMux` whose selector is
/// a generated (dynamic) cone, so this is **`case_mux_prob`-biased**: it forces the
/// structured `case`-mux block (`case_mux_prob = 0.9`). Unlike the `--mux-if-gate`
/// template there is **no encoding-path trap** — a `CaseMux` selector is dynamic by
/// construction, so no `comb_mux_encoding_prob` steering is needed (and
/// `comb_mux_prob` is left at its low default so the `case`-mux roll, which is
/// guarded behind it, still fires). Downstream-clean across Verilator + both Yosys
/// modes + Icarus.
fn case_mux_if_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        case_mux_if_emit_prob: 1.0,
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.9,
        constant_prob: 0.1,
        max_depth: 3,
        min_inputs: 4,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.19b.2b` scenario builder for the procedural
/// `always_comb` `if`/`else if` **masked priority-chain** emit-projection of a
/// dynamic-selector `CasezMux` (decision `0029`). One comb-only
/// `casez_mux_if_emit_prob = 1.0` DUT per construction strategy; the caller
/// (`--casez-mux-if-gate`) runs the full Verilator + both Yosys modes (+ Icarus
/// when `--iverilog-compile` is set) plan and requires the `saw_casez_mux_if_emit`
/// coverage fact, proving the ninth richer-structured emission surface (the masked
/// N-way procedural priority chain) is accepted warning-clean.
///
/// Default `casez_mux_if_emit_prob = 0.0` emission is byte-identical to today; the
/// gate forces the non-default knob, exactly like the `--case-mux-if-gate` template.
fn build_casez_mux_if_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_casez_mux_if"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with casez_mux_if_emit_prob = 1.0 — re-expresses every qualifying dynamic-selector `CasezMux` gate as a behaviour-preserving procedural `always_comb` `if`/`else if` masked priority chain ((sel & care) == val) over the same operand refs (decision 0029; lights saw_casez_mux_if_emit)."
            ),
            casez_mux_if_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION.19b.2b` anchor config for the procedural
/// `always_comb` `if`/`else if` masked priority-chain emit-projection. A comb-only
/// (`flop_prob = 0.0`), node-id + e-graph DUT with `casez_mux_if_emit_prob = 1.0`,
/// so the gen-time `annotate_casez_mux_if_gates` pass marks every qualifying
/// dynamic-selector `CasezMux` and the emitter renders each as a masked `if`/`else
/// if` priority chain. The surface fires only on a `GateOp::CasezMux` whose selector
/// is a generated (dynamic) cone, so this is **`casez_mux_prob`-biased**: it forces
/// the structured `casez`-mux block (`casez_mux_prob = 0.9`). The `casez`-mux roll
/// is guarded behind **both** the earlier-rolling comb-mux (`comb_mux_prob`) and
/// `case`-mux (`case_mux_prob`) rolls (`src/gen/cone.rs`), each of which would
/// short-circuit it, so **both** are forced to `0.0`. Downstream-clean across
/// Verilator + both Yosys modes + Icarus.
fn casez_mux_if_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        casez_mux_if_emit_prob: 1.0,
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.0,
        casez_mux_prob: 0.9,
        constant_prob: 0.1,
        max_depth: 3,
        min_inputs: 4,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `STRUCTURED-EMISSION-EXPANSION-2.1b.2` scenario builder for the **two-level
/// (nested)** `generate for` emit-projection of a `{K{x}}` replication whose count
/// factors as `A*B` with `A, B >= 2` (decision `0105`). One comb-only
/// `nested_generate_loop_emit_prob = 1.0` DUT per construction strategy; the caller
/// (`--nested-generate-loop-gate`) runs the full Verilator + both Yosys modes (+
/// Icarus when `--iverilog-compile` is set) plan and requires the
/// `saw_nested_generate_loop_emit` coverage fact, proving the tenth
/// richer-structured emission surface — the first **nested generate region**, with
/// two genvars and hierarchical block names — is accepted warning-clean.
///
/// Default `nested_generate_loop_emit_prob = 0.0` emission is byte-identical to
/// today; the gate forces the non-default knob, exactly like the
/// `--generate-loop-gate` template it is modelled on.
fn build_nested_generate_loop_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_nodeid_egraph_nested_generate_loop"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with nested_generate_loop_emit_prob = 1.0 — projects every qualifying {{K{{x}}}} replication whose count factors as A*B (A,B >= 2) to a behaviour-preserving TWO-LEVEL `generate for` loop over the same lane (decision 0105; lights saw_nested_generate_loop_emit)."
            ),
            nested_generate_loop_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// `STRUCTURED-EMISSION-EXPANSION-2.1b.2` anchor config for the two-level
/// `generate for` emit-projection. The `generate_loop_focus_config` shape — a
/// comb-only (`flop_prob = 0.0`), node-id + e-graph DUT with a rich combinational
/// cone, which is what produces the `{K{x}}` broadcasts both `generate` surfaces
/// feed on — with `nested_generate_loop_emit_prob = 1.0` so the gen-time
/// `annotate_nested_generate_loop_gates` pass marks every qualifying replication
/// with a **composite** count and the emitter renders each as a `for` inside a
/// `for`.
///
/// **`generate_loop_emit_prob` is left at its `0.0` default, and that is the one
/// deliberate deviation from the template.** The two surfaces share one candidate
/// pool — a nested candidate is a single-level candidate whose `K` factors — and
/// the nested pass runs last and excludes whatever the single-level pass already
/// claimed. Raising both would hand most of the pool to the earlier pass and starve
/// the surface under test. Every sibling single-surface gate zeroes its competitors
/// for the same reason (`casez_mux_if_focus_config` zeroes two selector knobs).
///
/// Reach is measured, not assumed (`.1b.1`, re-runnable via
/// `scripts/reverify_0105.sh` leg 2): **264 of 595** flat-lane replications carry a
/// composite count and **10 of 12** default-config forced seeds already emit a
/// nested block, so with 4 modules/scenario × 3 strategies the
/// `saw_nested_generate_loop_emit` fact lights with margin.
fn nested_generate_loop_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        nested_generate_loop_emit_prob: 1.0,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.9,
        constant_prob: 0.05,
        max_depth: 8,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `UNUSED-BITS-OF-SIGNAL.4a3b` — the structured block motifs the decision-operand gate
/// biases toward, one per scenario: `(slug, case_mux_prob, casez_mux_prob, for_fold_prob)`.
/// One at a time because the motif rolls are sequential, so a `case_mux_prob` of `1.0`
/// would starve the two after it.
const DECISION_OPERAND_MOTIFS: [(&str, f64, f64, f64); 3] = [
    ("case_mux", 1.0, 0.0, 0.0),
    ("casez_mux", 0.0, 1.0, 0.0),
    ("for_fold", 0.0, 0.0, 1.0),
];

/// `UNUSED-BITS-OF-SIGNAL.4a3b` scenario builder: one comb-only DUT per structured motif
/// per construction strategy, with `dynamic_decision_operand_prob = 1.0`. The caller
/// (`--decision-operand-gate`) runs the full Verilator + both Yosys modes (+ Icarus when
/// `--iverilog-compile` is set) plan and fails on any statically folded structured gate.
fn build_decision_operand_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (motif_index, (motif, case_p, casez_p, fold_p)) in
        DECISION_OPERAND_MOTIFS.into_iter().enumerate()
    {
        for (strategy_index, strategy) in [
            ConstructionStrategy::Sequential,
            ConstructionStrategy::Shuffled,
            ConstructionStrategy::Interleaved,
        ]
        .into_iter()
        .enumerate()
        {
            let seed = base_seed + (motif_index * 3 + strategy_index) as u64;
            let strategy_slug = strategy_slug(strategy);
            let strategy_label = construction_strategy_name(strategy);
            scenarios.push(make_scenario(
                &format!("{strategy_slug}_{motif}_decision_operand"),
                &format!(
                    "{strategy_label} strategy, comb-only DUT biased to {motif} with \
                     dynamic_decision_operand_prob=1.0"
                ),
                decision_operand_focus_config(strategy, seed, case_p, casez_p, fold_p),
            )?);
        }
    }

    Ok(scenarios)
}

/// `UNUSED-BITS-OF-SIGNAL.4a3b` anchor config for the decision-operand gate: the shape of
/// the knob's own elimination test, comb-only with shallow cones so the structured block
/// is a large share of each module, at default identity and factorization because the
/// cleanup passes that can bring a constant back are part of what is under test.
fn decision_operand_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
    case_mux_prob: f64,
    casez_mux_prob: f64,
    for_fold_prob: f64,
) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        dynamic_decision_operand_prob: 1.0,
        case_mux_prob,
        casez_mux_prob,
        for_fold_prob,
        comb_mux_prob: 0.0,
        priority_encoder_prob: 0.0,
        flop_prob: 0.0,
        max_depth: 3,
        min_mux_arms: 2,
        max_mux_arms: 4,
        ..Config::default()
    }
}

/// `UNUSED-BITS-OF-SIGNAL.2b` scenario builder: one comb-only DUT per construction strategy
/// with `slice_read_source_prob = 1.0`. The caller (`--slice-read-source-gate`) runs the
/// full Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is set) plan.
fn build_slice_read_source_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_slice_read_source"),
            &format!(
                "{strategy_label} strategy, comb-only DUT with the structured bucket raised and \
                 slice_read_source_prob=1.0"
            ),
            slice_read_source_focus_config(strategy, seed),
        )?);
    }
    Ok(scenarios)
}

/// `UNUSED-BITS-OF-SIGNAL.2b` anchor config: comb-only, with `gate_struct_weight` raised
/// because `pick_structured_gate` is the only place a selectable `Slice` comes from, at
/// default factorization because the cleanup passes that can remove a qualifying reader are
/// part of what is under test.
fn slice_read_source_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        slice_read_source_prob: 1.0,
        gate_struct_weight: 8,
        flop_prob: 0.0,
        max_depth: 6,
        min_inputs: 4,
        max_inputs: 8,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `UNUSED-BITS-OF-SIGNAL.2b` — the slices that took a read source in a finished module.
fn slice_read_sources_taken(metrics: &anvil::metrics::Metrics) -> u64 {
    metrics
        .knob_roll_fires
        .get("slice_read_source_prob")
        .copied()
        .unwrap_or(0)
}

/// `UNUSED-BITS-OF-SIGNAL.4a3b` — `(present, statically folded)` structured gates in a
/// finished module. `gates_by_kind` is the denominator because the `num_*_blocks` counters
/// count gates built, including ones later passes removed. A `ForFold` is keyed by its fold
/// kind (`for_fold_xor` and so on), which is why this matches a prefix.
fn structured_gate_counts(metrics: &anvil::metrics::Metrics) -> (u32, u32) {
    let present = metrics
        .gates_by_kind
        .iter()
        .filter(|(kind, _)| {
            matches!(kind.as_str(), "case_mux" | "casez_mux") || kind.starts_with("for_fold")
        })
        .map(|(_, count)| *count as u32)
        .sum();
    let folded = metrics.num_statically_folded_case_mux_blocks
        + metrics.num_statically_folded_casez_mux_blocks
        + metrics.num_statically_folded_for_fold_blocks;
    (present, folded)
}

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — which case qualifier a scenario forces.
/// A gate scenario turns on exactly one, because the annotation pass rolls
/// `unique` first and **skips** the `priority` roll on a hit: with both at `1.0`
/// `priority` would have a fire rate of `0/0` and light nothing (decision `0044`,
/// resolved at `.4a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GateCaseQualifier {
    Unique,
    Priority,
}

impl GateCaseQualifier {
    /// The scenario-name fragment.
    fn slug(self) -> &'static str {
        match self {
            GateCaseQualifier::Unique => "unique",
            GateCaseQualifier::Priority => "priority",
        }
    }
}

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — which selector kind a scenario biases
/// towards, so both statement forms the qualifier can decorate are proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GateSelectorKind {
    /// `case (sel)` — the bare-equality `CaseMux` block.
    CaseMux,
    /// `casez (sel)` — the wildcard `CasezMux` block.
    CasezMux,
}

impl GateSelectorKind {
    fn slug(self) -> &'static str {
        match self {
            GateSelectorKind::CaseMux => "case_mux",
            GateSelectorKind::CasezMux => "casez_mux",
        }
    }

    /// The emitted statement keyword this selector kind produces.
    fn statement(self) -> &'static str {
        match self {
            GateSelectorKind::CaseMux => "case",
            GateSelectorKind::CasezMux => "casez",
        }
    }
}

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` scenario builder for the `unique` /
/// `priority` **case qualifiers** (decision `0044`) — the first gate whose subject
/// is an assertion rather than a rendering.
///
/// **13 scenarios**, in two groups:
///
/// - **12 single-qualifier scenarios**: `{unique, priority}` × `{case_mux-biased,
///   casez_mux-biased}` × three construction strategies. One qualifier per
///   scenario, never both — the pass rolls `unique` first and skips the `priority`
///   roll on a hit, so a both-on scenario would give `priority` a `0/0` rate and
///   light nothing. Both selector kinds, because `unique` on a `casez` is the
///   stronger claim (its arms are wildcard patterns, so PARALLEL is a real property
///   rather than a tautology over distinct integer labels).
/// - **1 co-occurrence scenario**: both selector kinds live *and*
///   `case_mux_if_emit_prob` / `casez_mux_if_emit_prob` at `0.25`, so the chain
///   surfaces claim some gates and the qualifier claims the rest. This is the only
///   scenario in which the pass's **non-vacuous** exclusion — a chain-projected
///   gate has no `case` keyword to prefix — is exercised end-to-end, and it lights
///   `saw_case_qualifier_beside_if_chain`.
///
/// Tool plans are per qualifier (see [`scenario_emits_unique_case_qualifier`]).
/// Both knobs default `0.0`, so DUT emission is byte-identical; the gate is the
/// opt-in proof axis.
fn build_case_qualifier_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut index = 0u64;

    for qualifier in [GateCaseQualifier::Unique, GateCaseQualifier::Priority] {
        for selector in [GateSelectorKind::CaseMux, GateSelectorKind::CasezMux] {
            for strategy in [
                ConstructionStrategy::Sequential,
                ConstructionStrategy::Shuffled,
                ConstructionStrategy::Interleaved,
            ] {
                let seed = base_seed + index;
                index += 1;
                let strategy_slug = strategy_slug(strategy);
                let strategy_label = construction_strategy_name(strategy);
                scenarios.push(make_scenario(
                    &format!(
                        "{strategy_slug}_nodeid_egraph_{}_{}_qualifier",
                        selector.slug(),
                        qualifier.slug()
                    ),
                    &format!(
                        "{strategy_label} strategy, node-id + e-graph, comb-only DUT with {}_case_prob = 1.0 over a {}_prob-biased shape — prefixes every qualifying dynamic-selector `{}` statement with the IEEE 1800-2017 §12.5.3 `{}` qualifier, an ASSERTION over a rendering that is otherwise unchanged (decision 0044; lights saw_{}_case_qualifier).",
                        qualifier.slug(),
                        selector.slug(),
                        selector.statement(),
                        qualifier.slug(),
                        qualifier.slug()
                    ),
                    case_qualifier_focus_config(strategy, seed, qualifier, selector),
                )?);
            }
        }
    }

    // The thirteenth: the qualifier beside the chain projections it excludes.
    scenarios.push(make_scenario(
        "interleaved_nodeid_egraph_case_qualifier_beside_if_chain",
        "Interleaved strategy, node-id + e-graph, comb-only DUT with BOTH selector kinds live, priority_case_prob = 1.0 and case_mux_if_emit_prob = casez_mux_if_emit_prob = 0.25 — the eighth/ninth surfaces re-express a quarter of the selector gates as `if`/`else if` chains, which have no `case` keyword to prefix, so the qualifier pass must skip exactly those and claim the rest. The lane's only NON-VACUOUS sibling exclusion, exercised end-to-end (decision 0044; lights saw_case_qualifier_beside_if_chain).",
        case_qualifier_co_occurrence_config(base_seed + index),
    )?);

    Ok(scenarios)
}

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` anchor config for one single-qualifier
/// scenario: a comb-only (`flop_prob = 0.0`), node-id + e-graph DUT biased towards
/// one selector kind with one qualifier knob at `1.0`, so
/// `annotate_case_qualifiers` marks every qualifying gate and the emitter writes
/// the keyword prefix.
///
/// **The selector-knob calibration is the load-bearing part**, and it is the same
/// short-circuit-chain problem the eighth and ninth surfaces solved: the cone
/// builder rolls `comb_mux_prob`, then `case_mux_prob`, then `casez_mux_prob`, and
/// an earlier hit short-circuits the later rolls (`src/gen/cone.rs`). So the
/// targeted kind is biased to `0.9` and **every earlier-rolling selector knob is
/// forced to `0.0`** — otherwise the targeted block never gets its draw and the
/// scenario is silently vacuous.
///
/// The chain projections stay at their `0.0` default here: a chain-projected gate
/// emits no `case` keyword, so leaving them live would shrink the candidate pool
/// for no gain. The co-occurrence scenario turns them on deliberately, which is a
/// different question ([`case_qualifier_co_occurrence_config`]).
fn case_qualifier_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
    qualifier: GateCaseQualifier,
    selector: GateSelectorKind,
) -> Config {
    let (case_mux_prob, casez_mux_prob) = match selector {
        // `case_mux_prob` rolls before `casez_mux_prob`, so biasing it is enough;
        // `casez` is zeroed for symmetry with the sibling gates' explicitness.
        GateSelectorKind::CaseMux => (0.9, 0.0),
        GateSelectorKind::CasezMux => (0.0, 0.9),
    };
    let (unique_case_prob, priority_case_prob) = match qualifier {
        GateCaseQualifier::Unique => (1.0, 0.0),
        GateCaseQualifier::Priority => (0.0, 1.0),
    };
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        unique_case_prob,
        priority_case_prob,
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob,
        casez_mux_prob,
        constant_prob: 0.1,
        max_depth: 3,
        min_inputs: 4,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` anchor config for the **thirteenth**
/// scenario — the one that makes the qualifier pass's exclusion non-vacuous.
///
/// Both selector kinds are live so both chain surfaces have candidates, and both
/// chain knobs sit at `0.25` rather than `1.0`: at `1.0` every selector gate would
/// be projected to a chain and the qualifier would claim **nothing**, proving the
/// exclusion but losing the co-occurrence. A quarter leaves both populations
/// non-empty in the same module, which is what the fact
/// `saw_case_qualifier_beside_if_chain` asserts.
///
/// `priority` rather than `unique` so this scenario keeps the **full three-tool
/// plan** — the co-occurrence is worth proving against Icarus too, and `unique`
/// would drop that column for a reason unrelated to the exclusion under test.
fn case_qualifier_co_occurrence_config(seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: ConstructionStrategy::Interleaved,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        priority_case_prob: 1.0,
        case_mux_if_emit_prob: 0.25,
        casez_mux_if_emit_prob: 0.25,
        flop_prob: 0.0,
        comb_mux_prob: 0.0,
        case_mux_prob: 0.5,
        casez_mux_prob: 0.9,
        constant_prob: 0.1,
        max_depth: 3,
        min_inputs: 4,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — the repo-owned
/// emit-surface **interaction** gate. Five scenarios that, unlike every
/// single-surface gate, run the structured-emission projections *together*:
///
/// 1. `{strategy}_all_emit_surfaces` × 3 — comb-only DUTs with all nine
///    non-version-gated surfaces at `STRUCTURED_EMISSION_MAX_PROB`. Each pass
///    claims some gates and leaves others, so several surfaces land in one
///    module and every later pass evaluates its exclusion predicate against a
///    **non-empty** sibling set for the first time.
/// 2. `all_emit_surfaces_saturated` — the same shape with all nine at `1.0`.
///    Here `function_emit` (second in the chain) claims every admissible gate
///    and the later passes must skip *everything*: the opposite extreme of the
///    same invariant, and the configuration that proves "all knobs on" emits
///    fewer shapes, not more.
/// 3. `all_emit_surfaces_with_version_gated_sv2023` — the nine plus the version-gated tenth
///    (`soft_union_slice_prob = 1.0` at `--sv-version 2023`). Verilator-only:
///    `scenario_emits_soft_union_overlay` drives the existing `verilator_only`
///    plan, so Yosys/Icarus are a recorded no-op (decision `0010`).
///
/// The caller (`--emit-surface-interaction-gate`) runs the full Verilator + both
/// Yosys modes (+ Icarus when `--iverilog-compile` is set) plan on 1–2 and
/// requires the three co-occurrence facts. Every surface stays default-off ⇒ DUT
/// emission byte-identical; the gate is the opt-in proof axis.
fn build_emit_surface_interaction_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();

    for (index, strategy) in [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ]
    .into_iter()
    .enumerate()
    {
        let seed = base_seed + index as u64;
        let strategy_slug = strategy_slug(strategy);
        let strategy_label = construction_strategy_name(strategy);
        scenarios.push(make_scenario(
            &format!("{strategy_slug}_all_emit_surfaces"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with ALL {ALL_EMIT_SURFACES} non-version-gated *_emit_prob at the shared intermediate probability — several structured-emission surfaces co-occur in one module, so each pass's mutual-exclusion predicate sees a non-empty sibling set for the first time (decision 0032; lights saw_multi_surface_emit_interaction and saw_all_emit_surfaces_in_one_module)."
            ),
            all_emit_surfaces_focus_config(strategy, seed, STRUCTURED_EMISSION_MAX_PROB),
        )?);
    }

    // The saturation extreme: every surface at 1.0, so every pass after
    // `function_emit` sees a FULL sibling set and skips. Interleaved matches the
    // rest of the sweep; the three strategies above own strategy breadth.
    scenarios.push(make_scenario(
        "all_emit_surfaces_saturated",
        &format!(
            "Interleaved strategy, comb-only DUT with all {ALL_EMIT_SURFACES} *_emit_prob at 1.0 — the saturation extreme: `function_emit` claims every admissible gate and every later pass must skip against a FULL sibling set. Proves the exclusion predicates hold under maximum contention, and is the measured reason all-knobs-on emits fewer distinct shapes than an intermediate probability (decision 0032)."
        ),
        all_emit_surfaces_focus_config(ConstructionStrategy::Interleaved, base_seed + 3, 1.0),
    )?);

    // The ninth surface, kept separate: `soft_union` is version-gated and
    // Yosys/Icarus reject the syntax, so folding it into the scenarios above
    // would cost them two acceptance columns for a surface that is disjoint by
    // target type (`Slice`) and adds no exclusion pressure.
    scenarios.push(make_scenario(
        "all_emit_surfaces_with_version_gated_sv2023",
        &format!(
            "Interleaved strategy, comb-only DUT targeting IEEE 1800-2023 with all {ALL_EMIT_SURFACES} non-version-gated *_emit_prob at the shared intermediate probability PLUS soft_union_slice_prob = 1.0 — all {ALL_EMIT_SURFACES_WITH_VERSION_GATED} structured-emission surfaces in one module. Verilator-only under --language 1800-2023; Yosys/Icarus reject `union soft` and are a recorded no-op (decision 0010). Lights saw_all_emit_surfaces_with_version_gated_in_one_module."
        ),
        all_emit_surfaces_with_version_gated_focus_config(base_seed + 4),
    )?);

    Ok(scenarios)
}

/// `EMIT-SURFACE-INTERACTION-GATE.3` anchor config — a comb-only
/// (`flop_prob = 0.0`), node-id + e-graph DUT with **all nine** non-version-gated
/// `*_emit_prob` set to `prob`.
///
/// Two shaping decisions, both load-bearing:
///
/// - **`prob` is a parameter, not a constant.** At
///   `STRUCTURED_EMISSION_MAX_PROB` each pass leaves gates for the next and the
///   surfaces co-occur; at `1.0` the first pass takes everything. The gate runs
///   both, because they exercise opposite ends of the same exclusion invariant.
/// - **All three selector knobs are live.** Three of the nine surfaces project a
///   `Mux` / `CaseMux` / `CasezMux`, and the single-surface gates each *zero* the
///   others to guarantee saturation of their own — a trick that cannot be applied
///   to three surfaces at once. Here all three roll at
///   `STRUCTURED_EMISSION_MAX_SELECTOR_PROB` so all three kinds of selector block
///   get built somewhere in the module, which is what lets all nine surfaces
///   appear together.
fn all_emit_surfaces_focus_config(strategy: ConstructionStrategy, seed: u64, prob: f64) -> Config {
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        function_emit_prob: prob,
        generate_loop_emit_prob: prob,
        task_emit_prob: prob,
        multi_output_task_emit_prob: prob,
        cone_function_emit_prob: prob,
        mux_if_emit_prob: prob,
        case_mux_if_emit_prob: prob,
        casez_mux_if_emit_prob: prob,
        nested_generate_loop_emit_prob: prob,
        comb_mux_prob: STRUCTURED_EMISSION_MAX_SELECTOR_PROB,
        case_mux_prob: STRUCTURED_EMISSION_MAX_SELECTOR_PROB,
        casez_mux_prob: STRUCTURED_EMISSION_MAX_SELECTOR_PROB,
        flop_prob: 0.0,
        terminal_reuse_prob: 0.6,
        constant_prob: 0.05,
        max_depth: 6,
        min_inputs: 6,
        max_inputs: 8,
        min_outputs: 3,
        max_outputs: 4,
        ..Config::default()
    }
}

/// `EMIT-SURFACE-INTERACTION-GATE.3` — the tenth-surface variant: the nine-surface
/// anchor plus the version-gated `union soft` up-opt at an IEEE 1800-2023 target.
/// Setting `soft_union_slice_prob > 0.0` is what makes
/// `scenario_emits_soft_union_overlay` classify this scenario Verilator-only, so
/// Yosys/Icarus are skipped as a recorded no-op (decision `0010`) without any
/// gate-specific plumbing.
fn all_emit_surfaces_with_version_gated_focus_config(seed: u64) -> Config {
    Config {
        sv_version: SvVersion::Sv2023,
        soft_union_slice_prob: 1.0,
        ..all_emit_surfaces_focus_config(
            ConstructionStrategy::Interleaved,
            seed,
            STRUCTURED_EMISSION_MAX_PROB,
        )
    }
}

/// `SV-VERSION-TARGETING.2b.2b` — bare-year slug for an `SvVersion`,
/// used in scenario names (`sv2017_comb_egraph`).
fn sv_version_year_slug(version: SvVersion) -> &'static str {
    match version {
        SvVersion::Sv2012 => "2012",
        SvVersion::Sv2017 => "2017",
        SvVersion::Sv2023 => "2023",
    }
}

/// `SV-VERSION-TARGETING.2b.2b` — the repo-owned per-version acceptance
/// matrix. For each of the three IEEE 1800 targets (2012/2017/2023) it
/// emits a focused, deterministic corpus — a combinational e-graph leaf,
/// a sequential motif leaf, and a recursive depth-2 hierarchy design —
/// each carrying `Config::sv_version` set to that target. The caller
/// (`--sv-version-gate`) runs Verilator in the matching
/// `--language 1800-20xx` standard mode (via the `.2b.2a` selector), so
/// the gate proves each version-targeted corpus is *accepted in the
/// matching tool standard mode*, lighting the per-version
/// `saw_sv_version_*_targeted_acceptance` facts.
///
/// All artifact kinds use the `Interleaved` strategy: the gate's
/// contract is per-version acceptance, not construction-strategy breadth
/// (the other gates own that), so `compute_coverage_gaps` returns early
/// for this set without the strategy/motif/category checks.
///
/// The first nine scenarios (3 targets × {comb leaf, seq leaf, recursive
/// hierarchy design}) are byte-identical across the three targets — the
/// current subset is a 2012/2017/2023 common floor — so their value is
/// the per-version downstream acceptance axis, not output divergence.
/// `SV-VERSION-TARGETING.3b.2b` adds a tenth scenario, the **up-opt**:
/// a slice-heavy 2023-targeted leaf with `soft_union_slice_prob = 1.0`
/// that genuinely diverges — every qualifying proper low-bits `Slice`
/// renders the IEEE 1800-2023 `union soft` overlay. That scenario runs
/// Verilator-only (Yosys/Icarus reject the `union soft` syntax → a
/// recorded no-op per decision `0010`) and lights the dedicated
/// `saw_sv_version_2023_soft_union_upopt` fact.
fn build_sv_version_sweep_scenarios(base_seed: u64) -> Result<Vec<Scenario>> {
    let mut scenarios = Vec::new();
    let mut next_seed = base_seed;
    let strategy = ConstructionStrategy::Interleaved;
    let strategy_label = construction_strategy_name(strategy);

    for version in [SvVersion::Sv2012, SvVersion::Sv2017, SvVersion::Sv2023] {
        let year = sv_version_year_slug(version);
        let std = version.ieee_standard();

        let mut comb = share_heavy_comb_only_config(strategy, next_seed, 0.9);
        comb.sv_version = version;
        scenarios.push(make_scenario(
            &format!("sv{year}_comb_egraph"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph combinational leaf targeting IEEE {std}; proves the version-targeted combinational corpus is accepted by Verilator --language {std} + Yosys -sv."
            ),
            comb,
        )?);

        let mut seq = motif_heavy_sequential_config(strategy, next_seed + 1, 0.4);
        seq.sv_version = version;
        scenarios.push(make_scenario(
            &format!("sv{year}_seq_motif"),
            &format!(
                "{strategy_label} strategy, node-id + e-graph sequential motif leaf targeting IEEE {std}; proves the version-targeted sequential corpus is accepted in the matching tool standard mode."
            ),
            seq,
        )?);

        let mut hier =
            phase4_recursive_canonical_module_signature_focus_config(strategy, next_seed + 2);
        hier.sv_version = version;
        scenarios.push(make_scenario(
            &format!("sv{year}_hier_recursive"),
            &format!(
                "{strategy_label} strategy, recursive depth-2 hierarchy design targeting IEEE {std}; proves the version-targeted multi-file design path emits and is accepted in the matching tool standard mode."
            ),
            hier,
        )?);

        next_seed += 3;
    }

    // `SV-VERSION-TARGETING.3b.2b` — the up-opt scenario. A single
    // slice-heavy 2023-targeted leaf with `soft_union_slice_prob = 1.0`
    // genuinely diverges from the common floor: every qualifying proper
    // low-bits `Slice` renders the IEEE 1800-2023 `union soft` overlay.
    // Verilator-only (Yosys/Icarus reject the syntax → recorded no-op,
    // decision `0010`); lights `saw_sv_version_2023_soft_union_upopt`.
    scenarios.push(make_scenario(
        "sv2023_soft_union_upopt",
        &format!(
            "{strategy_label} strategy, slice-heavy combinational leaf targeting IEEE 1800-2023 with soft_union_slice_prob=1.0; proves the live `union soft` low-bits-slice up-opt is emitted and accepted by Verilator --language 1800-2023. Yosys/Icarus reject the syntax and are a recorded no-op (decision 0010)."
        ),
        soft_union_upopt_config(next_seed),
    )?);

    Ok(scenarios)
}

/// `SV-VERSION-TARGETING.3b.2b` — the up-opt scenario config. The proven
/// `.3b.2a` slice-heavy recipe: a high structured-gate weight + wide
/// widths make proper low-bits `Slice` gates plentiful, and
/// `soft_union_slice_prob = 1.0` marks every qualifying one, so the
/// `Sv2023` target reliably emits the `union soft` overlay (banked clean
/// at 159 overlays / 7 seeds in `tests/sv_version_downstream.rs`).
/// `Interleaved` matches the rest of the sweep.
fn soft_union_upopt_config(seed: u64) -> Config {
    Config {
        seed,
        construction_strategy: ConstructionStrategy::Interleaved,
        sv_version: SvVersion::Sv2023,
        soft_union_slice_prob: 1.0,
        gate_struct_weight: 10,
        gate_bitwise_weight: 1,
        gate_arith_weight: 1,
        min_width: 4,
        max_width: 16,
        max_depth: 5,
        min_inputs: 3,
        max_inputs: 6,
        min_outputs: 2,
        max_outputs: 4,
        ..Config::default()
    }
}

fn phase4_hierarchy_structurally_duplicate_modules_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // HIERARCHY-AWARE-IDENTITY.2 anchor scenario. Tight 1-in / 1-out /
    // width-1 / max_depth-1 leaves collapse to a single canonical
    // structure, so all four library leaves share a canonical signature
    // and `num_structurally_duplicate_module_pairs > 0`. This gives the
    // future dedup pass (H-A-I.4) a live example to exercise.
    //
    // Intentionally does NOT inherit from `share_heavy_comb_only_config`
    // — that helper sets `min_inputs = 4`, which would make leaves
    // structurally diverse and defeat the test. This scenario is the
    // one Phase 4 hierarchy scenario whose hierarchy-routing
    // probabilities are all 0.0 by design; its suffix
    // `phase4_hier1_structurally_duplicate_modules` is in the matrix
    // unit-test exception list at the bottom of this file.
    Config {
        seed,
        construction_strategy: strategy,
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        hierarchy_depth: 1,
        num_leaf_modules: 4,
        num_child_instances: 4,
        min_inputs: 1,
        max_inputs: 1,
        min_outputs: 1,
        max_outputs: 1,
        min_width: 1,
        max_width: 1,
        flop_prob: 0.0,
        hierarchy_sibling_route_prob: 0.0,
        hierarchy_registered_sibling_route_prob: 0.0,
        hierarchy_registered_child_input_cone_prob: 0.0,
        hierarchy_child_input_cone_prob: 0.0,
        hierarchy_parent_cone_instance_prob: 0.0,
        hierarchy_parent_flop_prob: 0.0,
        max_flops_per_module: 0,
        terminal_reuse_prob: 1.0,
        constant_prob: 0.0,
        max_depth: 1,
        ..Config::default()
    }
}

fn phase4_recursive_canonical_module_signature_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // First slice of hierarchy-aware identity (PNT-3): a vanilla
    // recursive hierarchy at depth 2 with 4,4 children, exercised purely
    // to anchor canonical_module_signatures instrumentation in the
    // matrix. The metric is computed for every design, so every
    // scenario contributes; this scenario is just an explicit gate-time
    // anchor for the new fact. Future slices will use the same
    // instrumentation to dedupe Design::modules when
    // IdentityMode::NodeId is active.
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_parent_cone_instance_budget_5_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // Extends the budget-3 helper config to budget 5. Uses 4,4 child
    // instances at depth 2 so that each parent has ~4 children x ~2
    // inputs = 8 child-input decision sites where helper allocation can
    // fire; that demand comfortably saturates a budget of 5 helpers per
    // parent. Mirrors r83 in style: a single-axis extension (helper
    // budget instead of chain depth) above the closed depth-3..7 sweeps.
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 5;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_registered_three_stage_parent_composed_chain_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // Pushes the existing 2-stage registered parent-composed chain
    // subcase to chain length >= 3. The planner does not have a knob
    // that forces a particular chain length; instead this config gives
    // the planner enough flop budget and cone depth that chain-length-3
    // structures emerge naturally below the top across all
    // ConstructionStrategy values. Depth 3 with 4,4 children gives
    // multiple non-top internal parents per design, max_flops=128 lets
    // each parent allocate enough parent-local Qs, and max_depth=8
    // widens the registered child-input D-cones so they can reach back
    // through two prior Qs.
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        3,
        3,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 128;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 8;
    cfg
}

fn phase4_recursive_d6_parent_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        6,
        6,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d6_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // Calibration: depth-6 mixed-support cells use 2,2 child-instance bounds
    // (depths 3-5 used 4,4). At 4,4/depth-6 the design is ~1365 internal
    // module occurrences and the downstream-clean gate takes hours per
    // scenario. 2,2/depth-6 yields 63 occurrences and still proves the
    // mixed-support surface at exact depth 6.
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        6,
        6,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d6_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        6,
        6,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d6_stateful_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d6_parent_port_composed_output_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d6_stateful_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    // Calibration: built atop r74's 2,2 child-instance helper for the same
    // safe-slice reason. depths 3-5 used 4,4 for stateful mixed-support
    // cells; at 4,4/depth-6 the gate would take many hours per scenario.
    let mut cfg = phase4_recursive_d6_parent_composed_mixed_support_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg
}

fn phase4_recursive_d5_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        5,
        5,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d5_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        5,
        5,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_d5_stateful_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d5_parent_port_composed_output_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_d5_stateful_parent_composed_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_d5_parent_composed_mixed_support_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg
}

fn phase4_recursive_d3_parent_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        3,
        3,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}
fn phase4_recursive_stateful_parent_port_composed_output_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_parent_port_composed_output_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_hierarchy_parent_state_focus_config(strategy: ConstructionStrategy, seed: u64) -> Config {
    let mut cfg = phase4_hierarchy_comb_focus_config(strategy, seed, 2, 4);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 8;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_registered_sibling_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_comb_focus_config(strategy, seed, 2, 4);
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 1.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_registered_sibling_multistage_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_registered_sibling_state_focus_config(strategy, seed);
    cfg.flop_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}

fn phase4_hierarchy_registered_sibling_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_registered_sibling_state_focus_config(strategy, seed);
    cfg.flop_prob = 0.0;
    cfg.hierarchy_registered_sibling_mixed_support_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}
fn phase4_recursive_registered_sibling_mixed_support_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 1.0;
    cfg.hierarchy_registered_sibling_mixed_support_prob = 1.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_registered_sibling_multistage_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 1.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_direct_sibling_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_comb_focus_config(strategy, seed, 2, 4);
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 3;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_direct_registered_sibling_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_direct_sibling_parent_cone_instance_focus_config(strategy, seed);
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 1.0;
    cfg.max_flops_per_module = 8;
    cfg
}

fn phase4_recursive_direct_sibling_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 1.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 3;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_direct_registered_sibling_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_direct_sibling_parent_cone_instance_focus_config(strategy, seed);
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 1.0;
    cfg.max_flops_per_module = 8;
    cfg
}

fn phase4_hierarchy_registered_sibling_parent_cone_instance_multistage_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_direct_registered_sibling_parent_cone_instance_focus_config(
        strategy, seed,
    );
    cfg.flop_prob = 0.0;
    cfg.max_parent_cone_instances_per_module = 1;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}

fn phase4_recursive_registered_sibling_parent_cone_instance_multistage_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_direct_registered_sibling_parent_cone_instance_focus_config(
        strategy, seed,
    );
    cfg.min_child_instances_per_module = 4;
    cfg.max_child_instances_per_module = 4;
    cfg.flop_prob = 0.0;
    cfg.max_parent_cone_instances_per_module = 1;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}

fn phase4_hierarchy_registered_child_input_cone_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_comb_focus_config(strategy, seed, 2, 4);
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_registered_mixed_child_input_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_registered_multistage_child_input_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        4,
        4,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 0.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_comb_focus_config(strategy, seed, 2, 4);
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_parent_cone_instance_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_parent_cone_instance_focus_config(strategy, seed);
    cfg.max_parent_cone_instances_per_module = 1;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_parent_cone_instance_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 1;
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_hierarchy_parent_output_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_comb_focus_config(strategy, seed, 2, 4);
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_recursive_parent_output_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 3;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_parent_output_cone_instance_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_parent_output_cone_instance_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_recursive_parent_output_cone_instance_state_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_parent_output_cone_instance_focus_config(strategy, seed);
    cfg.hierarchy_parent_flop_prob = 1.0;
    cfg.max_flops_per_module = 64;
    cfg.min_width = 1;
    cfg.max_width = 8;
    cfg.max_depth = 1;
    cfg
}

fn phase4_hierarchy_parent_cone_instance_budget_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_parent_cone_instance_focus_config(strategy, seed);
    cfg.max_parent_cone_instances_per_module = 3;
    cfg
}

fn phase4_recursive_parent_cone_instance_budget_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 0.0;
    cfg.hierarchy_child_input_cone_prob = 1.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 3;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_registered_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_registered_child_input_cone_state_focus_config(strategy, seed);
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 3;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}

fn phase4_recursive_registered_parent_cone_instance_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = with_recursive_hierarchy(
        share_heavy_comb_only_config(strategy, seed, 0.9),
        2,
        2,
        2,
        2,
    );
    cfg.flop_prob = 0.0;
    cfg.hierarchy_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_sibling_route_prob = 0.0;
    cfg.hierarchy_registered_child_input_cone_prob = 1.0;
    cfg.hierarchy_child_input_cone_prob = 0.0;
    cfg.hierarchy_parent_cone_instance_prob = 1.0;
    cfg.max_parent_cone_instances_per_module = 3;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.max_flops_per_module = 8;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg.max_depth = 4;
    cfg
}

fn phase4_hierarchy_registered_parent_cone_instance_multistage_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_hierarchy_registered_parent_cone_instance_focus_config(strategy, seed);
    cfg.flop_prob = 0.0;
    cfg.max_parent_cone_instances_per_module = 1;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}

fn phase4_recursive_registered_parent_cone_instance_multistage_focus_config(
    strategy: ConstructionStrategy,
    seed: u64,
) -> Config {
    let mut cfg = phase4_recursive_registered_parent_cone_instance_focus_config(strategy, seed);
    cfg.min_child_instances_per_module = 4;
    cfg.max_child_instances_per_module = 4;
    cfg.flop_prob = 0.0;
    cfg.max_parent_cone_instances_per_module = 1;
    cfg.hierarchy_parent_flop_prob = 0.0;
    cfg.terminal_reuse_prob = 1.0;
    cfg.constant_prob = 0.0;
    cfg
}

/// `SV-VERSION-TARGETING.2b.2b` — the Verilator `--language 1800-20xx`
/// selector for a scenario. `Some(std)` only under the per-version gate
/// (`version_targeted`), where downstream tools run in the matching
/// standard mode; `None` for every other run, preserving today's
/// byte-identical Verilator argv.
fn verilator_language_for(scenario: &Scenario, version_targeted: bool) -> Option<&'static str> {
    version_targeted.then(|| scenario.config.sv_version.ieee_standard())
}

/// `SV-VERSION-TARGETING.3b.2b` — true iff this scenario's emission carries
/// the IEEE 1800-2023 `union soft` up-opt overlay: `soft_union_slice_prob`
/// is on **and** the target permits 2023 (below 2023 the overlay down-gates
/// to a plain slice every tool accepts). Yosys/Icarus reject the `union
/// soft` syntax (no 1800 selector, fixed subset), so such a scenario runs
/// Verilator-only — Yosys/Icarus are a *recorded no-op* (decision `0010`).
/// The tool plan is therefore a pure function of the scenario config, not a
/// separate flag.
fn scenario_emits_soft_union_overlay(scenario: &Scenario) -> bool {
    scenario.config.soft_union_slice_prob > 0.0
        && scenario.config.sv_version.permits(SvVersion::Sv2023)
}

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` (decision `0044`) — true iff this
/// scenario's emission can carry the IEEE 1800-2017 §12.5.3 **`unique`** case
/// qualifier. Such a module runs Verilator + both Yosys modes but **not** Icarus:
/// `iverilog`/`vvp` exits `0` and prints `vvp.tgt sorry: Case unique/unique0
/// qualities are ignored.` once per qualified block — an accepting no-op, recorded
/// here rather than run.
///
/// **A second boolean beside `verilator_only`, deliberately not a widening of it.**
/// The two reductions are different: `verilator_only` drops Yosys *and* Icarus (the
/// `union soft` syntax neither accepts), this drops Icarus *alone*. Collapsing them
/// would cost every `unique` scenario both Yosys modes — and Yosys is this
/// surface's strongest column, because identical synthesized cell counts with and
/// without the qualifier are the synthesis-side statement that an assertion which
/// holds gives the synthesizer no new freedom.
///
/// **And not a widening of `downstream::first_tool_warning` either.** That
/// classifier matches `warning:` on the Icarus arm, and the `sorry:` note does not
/// contain it — so Icarus would in fact pass this corpus, *by lexical accident*.
/// Teaching a shared classifier about `sorry:` to serve one scenario would change
/// the wrong mechanism for every gate that depends on it
/// (`feedback_full_factorization`).
///
/// `priority` is unaffected: it is silent on every installed tool, so a `priority`
/// scenario runs the full plan. Like the `soft_union` predicate this is a pure
/// function of the scenario config, not a separate flag.
fn scenario_emits_unique_case_qualifier(scenario: &Scenario) -> bool {
    scenario.config.unique_case_prob > 0.0
}

/// Decision 0139. Icarus rejects raw qualified procedural if syntax.
fn scenario_emits_qualified_if_chain(scenario: &Scenario) -> bool {
    let config = &scenario.config;
    config.if_chain_qualifier != IfChainQualifier::None
        && (config.case_mux_if_emit_prob > 0.0 || config.casez_mux_if_emit_prob > 0.0)
}

fn run_scenario(
    scenario: &Scenario,
    cli: &Cli,
    plan: &RunPlan,
    out_root: &Path,
    runtime_fingerprint: Option<&str>,
    version_targeted: bool,
) -> Result<ScenarioReport> {
    let scenario_dir = out_root.join(&scenario.name);
    if let Some(relative) = scenario_assignment_header(&scenario.config) {
        let header = scenario_dir.join(relative);
        if cli.resume && header.exists() {
            check_assignment_header(&header)?;
        } else {
            let directory = header
                .parent()
                .context("missing assignment include directory")?;
            fs::create_dir_all(directory)?;
            anvil::emit::write_output_assignment_header(directory)?;
        }
    }
    if scenario.config.effective_hierarchy_depth_range().is_some() {
        return run_design_scenario(
            scenario,
            cli,
            plan,
            out_root,
            runtime_fingerprint,
            version_targeted,
        );
    }

    run_module_scenario(
        scenario,
        cli,
        plan,
        out_root,
        runtime_fingerprint,
        version_targeted,
    )
}

fn scenario_assignment_header(config: &Config) -> Option<String> {
    config.output_assignment_include.then(|| {
        anvil::manifest::output_assignment_header_path(
            config.group_design_modules && config.effective_hierarchy_depth_range().is_some(),
        )
    })
}

fn check_assignment_header(path: &Path) -> Result<()> {
    let source = fs::read_to_string(path)
        .with_context(|| format!("read assignment include {}", path.display()))?;
    ensure!(
        source == anvil::emit::OUTPUT_ASSIGNMENT_HEADER_SOURCE,
        "assignment include differs from the bundled header at {}",
        path.display()
    );
    Ok(())
}

fn infer_memory_shape(
    cli: &Cli,
    scenario_dir: &Path,
    scenario: &Scenario,
    module: &ModuleReport,
) -> Result<InferredMemoryShape> {
    let rtl = scenario_dir.join(&module.file);
    let stem = format!("{}.memory-inference", module.name);
    let json_path = scenario_dir.join(format!("{stem}.json"));
    // Keep an incomplete tool run from consuming a previous run's output.
    std::fs::write(&json_path, b"")?;
    let source = escape_for_double_quotes(&rtl);
    let json = escape_for_double_quotes(&json_path);
    let script = format!(
        "read_verilog -sv \"{source}\"; hierarchy -check; proc; opt; memory -nomap; \
         opt_clean; check -assert; write_json \"{json}\""
    );
    let invocation = run_tool(
        "yosys",
        &cli.yosys_bin,
        vec!["-Q".into(), "-T".into(), "-p".into(), script],
        scenario_dir,
        &stem,
    )?;
    ensure!(
        invocation.success,
        "{}: Yosys memory inference failed for {}: {}",
        scenario.name,
        module.name,
        invocation.error.as_deref().unwrap_or("see inference logs")
    );
    let facts = serde_json::from_slice(&std::fs::read(&json_path)?)
        .with_context(|| format!("read Yosys memory inference in {}", json_path.display()))?;
    check_memory_inference_json(
        &facts,
        &module.name,
        scenario.config.memory_form,
        scenario.config.min_width as usize,
    )
    .with_context(|| format!("{}: inferred memory in {}", scenario.name, module.name))
}

fn check_memory_inference_json(
    netlist: &serde_json::Value,
    top: &str,
    form: MemoryForm,
    width: usize,
) -> Result<InferredMemoryShape> {
    let (read_ports, write_ports, clocked_reads, read_mask): (usize, usize, usize, usize) =
        match form {
            MemoryForm::AsyncRead => (1, 1, 0, 0),
            MemoryForm::ByteWrite => (1, 1, 1, 1),
            MemoryForm::TrueDualPort => (2, 2, 2, 3),
            MemoryForm::Legacy => bail!("memory inference requires an explicit form"),
        };
    let module = &netlist["modules"][top];
    let cells = module["cells"]
        .as_object()
        .context("missing inferred cells")?;
    let mut memories = cells.values().filter(|cell| cell["type"] == "$mem_v2");
    let memory = memories
        .next()
        .context("expected one inferred $mem_v2 cell")?;
    ensure!(
        memories.next().is_none(),
        "expected one inferred $mem_v2 cell"
    );

    let parameter = |key| -> Result<usize> {
        let bits = memory["parameters"][key]
            .as_str()
            .with_context(|| format!("missing memory parameter {key}"))?;
        usize::from_str_radix(bits, 2).with_context(|| format!("invalid memory parameter {key}"))
    };
    for (key, expected) in [
        ("WIDTH", width),
        ("RD_PORTS", read_ports),
        ("WR_PORTS", write_ports),
        ("RD_CLK_ENABLE", read_mask),
        ("WR_CLK_ENABLE", (1 << write_ports) - 1),
        ("WR_CLK_POLARITY", (1 << write_ports) - 1),
    ] {
        let actual = parameter(key)?;
        ensure!(
            actual == expected,
            "memory {key} is {actual}, expected {expected}"
        );
    }
    if clocked_reads > 0 {
        ensure!(
            parameter("RD_CLK_POLARITY")? == read_mask,
            "registered reads must use the rising clock edge"
        );
        ensure!(
            parameter("RD_TRANSPARENCY_MASK")? == 0 && parameter("RD_COLLISION_X_MASK")? == 0,
            "registered reads must sample the old word"
        );
    }

    let clock = module["ports"]["clk"]["bits"][0]
        .as_u64()
        .context("missing module clock")?;
    let connection = |key| {
        memory["connections"][key]
            .as_array()
            .with_context(|| format!("missing memory connection {key}"))
    };
    for (key, ports) in [("WR_CLK", write_ports), ("RD_CLK", clocked_reads)] {
        if ports > 0 {
            let clocks = connection(key)?;
            ensure!(
                clocks.len() == ports && clocks.iter().all(|bit| bit.as_u64() == Some(clock)),
                "memory {key} must use the shared module clock"
            );
        }
    }
    if form == MemoryForm::TrueDualPort {
        let address_width = parameter("ABITS")?;
        let addresses = connection("RD_ADDR")?;
        ensure!(
            address_width > 0 && addresses.len() == address_width.saturating_mul(2),
            "expected two full read addresses"
        );
        let (a, b) = addresses.split_at(address_width);
        ensure!(a != b, "true dual-port read addresses must remain distinct");
    }

    let byte_enable_groups = if form == MemoryForm::ByteWrite {
        let enables = connection("WR_EN")?;
        ensure!(
            enables.len() == width && width.is_multiple_of(8),
            "expected a write enable for each word bit"
        );
        let mut lane_enables = BTreeSet::new();
        for byte in enables.as_chunks::<8>().0 {
            let lane = byte[0]
                .as_u64()
                .context("byte write enable must be a wire")?;
            ensure!(
                byte.iter().all(|bit| bit.as_u64() == Some(lane)),
                "a byte must share one write enable"
            );
            ensure!(
                lane_enables.insert(lane),
                "each byte must have a distinct write enable"
            );
        }
        Some(lane_enables.len())
    } else {
        None
    };

    Ok(InferredMemoryShape {
        module: top.to_string(),
        data_width: width,
        read_ports,
        write_ports,
        clocked_reads,
        clocked_writes: write_ports,
        byte_enable_groups,
    })
}

fn run_module_scenario(
    scenario: &Scenario,
    cli: &Cli,
    plan: &RunPlan,
    out_root: &Path,
    runtime_fingerprint: Option<&str>,
    version_targeted: bool,
) -> Result<ScenarioReport> {
    let scenario_dir = out_root.join(&scenario.name);
    std::fs::create_dir_all(&scenario_dir)
        .with_context(|| format!("create scenario directory {}", scenario_dir.display()))?;

    // `SV-VERSION-TARGETING.2b.2b` — under the per-version gate, run
    // Verilator in the scenario's matching `--language 1800-20xx` mode;
    // otherwise keep today's byte-identical argv (`None`).
    let verilator_language = verilator_language_for(scenario, version_targeted);
    // `SV-VERSION-TARGETING.3b.2b` — a `union soft` up-opt scenario runs
    // Verilator-only; Yosys/Icarus are a recorded no-op for it.
    let verilator_only = scenario_emits_soft_union_overlay(scenario);
    // `CAPABILITY-BREADTH-EXPANSION.4b.2b` — a `unique` case-qualifier scenario
    // drops the Icarus column ONLY (an accepting `sorry:` no-op); Verilator and
    // both Yosys modes still run. A separate boolean, not a widening of
    // `verilator_only`, which drops a different pair of columns.
    let iverilog_no_op = scenario_emits_unique_case_qualifier(scenario)
        || scenario_emits_qualified_if_chain(scenario);

    let mut generator = Generator::new(scenario.config.clone());
    let mut modules = Vec::with_capacity(plan.modules_per_scenario);

    for module_index in 0..plan.modules_per_scenario {
        if let Some(report) = resume_existing_module(
            &mut generator,
            scenario,
            cli,
            &scenario_dir,
            module_index,
            runtime_fingerprint,
            verilator_language,
            verilator_only,
            iverilog_no_op,
        )? {
            modules.push(report);
            continue;
        }

        let prepared = prepare_module(&mut generator, scenario, &scenario_dir, module_index)?;
        let generator_checkpoint = generator.checkpoint();
        modules.push(materialize_prepared_module(
            cli,
            &scenario_dir,
            prepared,
            &generator_checkpoint,
            runtime_fingerprint,
            true,
            verilator_language,
            verilator_only,
            iverilog_no_op,
        )?);
    }

    let memory_inference = if cli.memory_forms_gate {
        modules
            .iter()
            .map(|module| infer_memory_shape(cli, &scenario_dir, scenario, module))
            .collect::<Result<Vec<_>>>()?
    } else {
        Vec::new()
    };

    write_scenario_manifest(&scenario_dir, scenario, &modules)?;

    let aggregate = aggregate_metrics(&modules);
    let coverage = summarize_coverage(scenario, &modules, version_targeted);
    let tool_summary = summarize_tools(&modules);

    Ok(ScenarioReport {
        name: scenario.name.clone(),
        description: scenario.description.clone(),
        out_dir: scenario_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&scenario.name)
            .to_string(),
        config: scenario.config.clone(),
        artifact_kind: "module".to_string(),
        aggregate,
        coverage,
        tool_summary,
        modules,
        designs: Vec::new(),
        memory_inference,
    })
}

fn run_design_scenario(
    scenario: &Scenario,
    cli: &Cli,
    plan: &RunPlan,
    out_root: &Path,
    runtime_fingerprint: Option<&str>,
    version_targeted: bool,
) -> Result<ScenarioReport> {
    let scenario_dir = out_root.join(&scenario.name);
    std::fs::create_dir_all(&scenario_dir)
        .with_context(|| format!("create scenario directory {}", scenario_dir.display()))?;

    // The scenario chooses the emission target and, under the version gate,
    // the matching Verilator language mode.
    let verilator_language = verilator_language_for(scenario, version_targeted);

    let mut generator = Generator::new(scenario.config.clone());
    let mut designs = Vec::with_capacity(plan.modules_per_scenario);

    for design_index in 0..plan.modules_per_scenario {
        if let Some(report) = resume_existing_design(
            &mut generator,
            cli,
            &scenario_dir,
            design_index,
            runtime_fingerprint,
            &scenario.config,
            verilator_language,
        )? {
            designs.push(report);
            continue;
        }

        let prepared = prepare_design(
            &mut generator,
            &scenario_dir,
            design_index,
            &scenario.config,
        )?;
        let generator_checkpoint = generator.checkpoint();
        designs.push(materialize_prepared_design(
            cli,
            &prepared,
            &generator_checkpoint,
            runtime_fingerprint,
            true,
            verilator_language,
        )?);
    }

    write_design_scenario_manifest(&scenario_dir, scenario, &designs)?;

    let aggregate = aggregate_design_metrics(&designs);
    let coverage = summarize_design_coverage(scenario, &designs, version_targeted);
    let tool_summary = summarize_design_tools(&designs);

    Ok(ScenarioReport {
        name: scenario.name.clone(),
        description: scenario.description.clone(),
        out_dir: scenario_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&scenario.name)
            .to_string(),
        config: scenario.config.clone(),
        artifact_kind: "design".to_string(),
        aggregate,
        coverage,
        tool_summary,
        modules: Vec::new(),
        designs,
        memory_inference: Vec::new(),
    })
}

// `verilator_only` (`SV-VERSION-TARGETING.3b.2b`) joins the existing
// downstream-tool plumbing; mirrors the wide-plumbing `#[allow]` already
// used across the generator (e.g. `gen/hierarchy.rs`).
#[allow(clippy::too_many_arguments)]
fn resume_existing_module(
    generator: &mut Generator,
    scenario: &Scenario,
    cli: &Cli,
    scenario_dir: &Path,
    module_index: usize,
    runtime_fingerprint: Option<&str>,
    verilator_language: Option<&str>,
    verilator_only: bool,
    iverilog_no_op: bool,
) -> Result<Option<ModuleReport>> {
    if !cli.resume {
        return Ok(None);
    }

    let paths = module_paths(scenario_dir, scenario.config.seed, module_index)?;
    let checkpoint = load_module_checkpoint(&paths.checkpoint_path)?;
    if !paths.sv_path.exists() && checkpoint.is_none() {
        return Ok(None);
    }

    if let Some(ref checkpoint) = checkpoint {
        if let Some(report) =
            try_fast_resume_checkpoint(generator, cli, &paths, checkpoint, runtime_fingerprint)?
        {
            return Ok(Some(report));
        }
    }

    let prepared = prepare_module_with_paths(generator, scenario, paths)?;
    if let Some(checkpoint) = checkpoint {
        if checkpoint_matches_cli(&checkpoint, cli) {
            let mut report = checkpoint.report;
            validate_checkpoint_against_prepared(&report, &prepared)?;
            report.metrics = prepared.metrics.clone();
            let generator_checkpoint = generator.checkpoint();
            write_module_checkpoint(
                cli,
                &prepared.paths.checkpoint_path,
                &report,
                &generator_checkpoint,
                runtime_fingerprint,
                &prepared.sv_hash,
            )?;
            return Ok(Some(report));
        }
    }

    if !prepared.paths.sv_path.exists() {
        bail!(
            "cannot resume {}: checkpoint exists but {} is missing",
            prepared.paths.file,
            prepared.paths.sv_path.display()
        );
    }

    validate_legacy_sv_against_prepared(&prepared)?;
    let generator_checkpoint = generator.checkpoint();
    materialize_prepared_module(
        cli,
        scenario_dir,
        prepared,
        &generator_checkpoint,
        runtime_fingerprint,
        false,
        verilator_language,
        verilator_only,
        iverilog_no_op,
    )
    .map(Some)
}

fn resume_existing_design(
    generator: &mut Generator,
    cli: &Cli,
    scenario_dir: &Path,
    design_index: usize,
    runtime_fingerprint: Option<&str>,
    config: &Config,
    verilator_language: Option<&str>,
) -> Result<Option<DesignReport>> {
    if !cli.resume {
        return Ok(None);
    }

    let paths = design_paths(scenario_dir, design_index);
    let Some(checkpoint) = load_design_checkpoint(&paths.checkpoint_path)? else {
        return Ok(None);
    };
    ensure!(
        checkpoint.report.grouped_sv_path.is_some() == config.group_design_modules,
        "resume mismatch for design {}: checkpoint uses a different source layout",
        checkpoint.report.top
    );

    if let Some(report) = try_fast_resume_design_checkpoint(
        generator,
        cli,
        scenario_dir,
        &checkpoint,
        runtime_fingerprint,
    )? {
        return Ok(Some(report));
    }

    let prepared = prepare_design(generator, scenario_dir, design_index, config)?;
    validate_checkpoint_against_prepared_design(&checkpoint.report, &prepared)?;
    validate_design_files_against_prepared(&prepared)?;

    let generator_checkpoint = generator.checkpoint();
    let report = if checkpoint_matches_design_cli(&checkpoint, cli) {
        let mut report = checkpoint.report;
        report.hierarchy = prepared.hierarchy.clone();
        report.metrics = prepared.metrics.clone();
        report.modules = prepared.modules.clone();
        report
    } else {
        run_design_tools(cli, &prepared, verilator_language)?
    };
    write_design_checkpoint(
        cli,
        &prepared.paths.checkpoint_path,
        &report,
        &generator_checkpoint,
        runtime_fingerprint,
        &prepared.files,
    )?;
    Ok(Some(report))
}

fn write_scenario_manifest(
    scenario_dir: &Path,
    scenario: &Scenario,
    modules: &[ModuleReport],
) -> Result<()> {
    let manifest_modules: Vec<_> = modules
        .iter()
        .map(|module| {
            serde_json::json!({
                "file": module.file,
                "name": module.name,
                "metrics": module.metrics,
            })
        })
        .collect();

    let mut manifest = serde_json::json!({
        "scenario": {
            "name": scenario.name,
            "description": scenario.description,
        },
        "seed": scenario.config.seed,
        "config": scenario.config,
        "modules": manifest_modules,
    });
    if let Some(relative) = scenario_assignment_header(&scenario.config) {
        manifest["include_files"] = serde_json::json!([relative]);
    }

    let manifest_path = scenario_dir.join("manifest.json");
    std::fs::write(&manifest_path, serde_json::to_string_pretty(&manifest)?)
        .with_context(|| format!("write {}", manifest_path.display()))?;
    Ok(())
}

fn write_design_scenario_manifest(
    scenario_dir: &Path,
    scenario: &Scenario,
    designs: &[DesignReport],
) -> Result<()> {
    let manifest_designs: Vec<_> = designs
        .iter()
        .map(|design| {
            let modules: Vec<_> = design
                .modules
                .iter()
                .map(|module| {
                    serde_json::json!({
                        "file": module.file,
                        "name": module.name,
                        "metrics": module.metrics,
                    })
                })
                .collect();
            let mut record = serde_json::json!({
                "index": design.index,
                "top": design.top,
                "files": design.files,
                "hierarchy": design.hierarchy,
                "metrics": design.metrics,
                "modules": modules,
            });
            if let Some(path) = &design.grouped_sv_path {
                record["grouped_sv_path"] = serde_json::json!(path);
            }
            record
        })
        .collect();

    let mut manifest = serde_json::json!({
        "scenario": {
            "name": scenario.name,
            "description": scenario.description,
        },
        "seed": scenario.config.seed,
        "config": scenario.config,
        "designs": manifest_designs,
    });
    if let Some(relative) = scenario_assignment_header(&scenario.config) {
        manifest["include_files"] = serde_json::json!([relative]);
    }

    let manifest_path = scenario_dir.join("manifest.json");
    std::fs::write(&manifest_path, serde_json::to_string_pretty(&manifest)?)
        .with_context(|| format!("write {}", manifest_path.display()))?;
    Ok(())
}

fn module_paths(scenario_dir: &Path, seed: u64, module_index: usize) -> Result<ModulePaths> {
    let file = format!("mod_{}_{:04}.sv", seed, module_index);
    let sv_path = scenario_dir.join(&file);
    let stem = sv_path
        .file_stem()
        .and_then(|s| s.to_str())
        .context("scenario file stem not valid UTF-8")?
        .to_string();
    let checkpoint_path = scenario_dir.join(format!("{stem}.module-report.json"));
    Ok(ModulePaths {
        module_index,
        file,
        stem,
        sv_path,
        checkpoint_path,
    })
}

fn design_paths(scenario_dir: &Path, design_index: usize) -> DesignPaths {
    DesignPaths {
        checkpoint_path: scenario_dir.join(format!("design_{design_index:04}.design-report.json")),
    }
}

fn prepare_module(
    generator: &mut Generator,
    scenario: &Scenario,
    scenario_dir: &Path,
    module_index: usize,
) -> Result<PreparedModule> {
    let paths = module_paths(scenario_dir, scenario.config.seed, module_index)?;
    prepare_module_with_paths(generator, scenario, paths)
}

fn prepare_design(
    generator: &mut Generator,
    scenario_dir: &Path,
    design_index: usize,
    config: &Config,
) -> Result<PreparedDesign> {
    let paths = design_paths(scenario_dir, design_index);
    let design = generator.generate_design();
    anvil::ir::validate::validate_design(&design).map_err(|err| anyhow::anyhow!("{err}"))?;
    prepared_design_from_design(paths, design_index, &design, scenario_dir, config)
}

fn prepared_design_from_design(
    paths: DesignPaths,
    design_index: usize,
    design: &Design,
    scenario_dir: &Path,
    config: &Config,
) -> Result<PreparedDesign> {
    let metrics = anvil::metrics::compute_design(design);
    let hierarchy = hierarchy_facts_from_design(design, design_index, &metrics)?;
    let grouped_sv_path = config
        .group_design_modules
        .then(|| anvil::manifest::grouped_design_sv_path(&design.top));
    let mut modules = Vec::with_capacity(design.modules.len());
    let mut files = Vec::new();
    for (module, metrics) in anvil::metrics::compute_design_modules(design) {
        let file = if let Some(path) = &grouped_sv_path {
            path.clone()
        } else {
            let file = format!("{}.sv", module.name);
            let sv_text = anvil::emit::to_sv_in_design_versioned(module, design, config.sv_version);
            files.push(prepare_design_file(scenario_dir, &file, sv_text));
            file
        };
        modules.push(EmittedModuleReport {
            file,
            name: module.name.clone(),
            metrics,
        });
    }
    if let Some(file) = &grouped_sv_path {
        let sv_text = anvil::emit::to_sv_design_versioned(design, config.sv_version);
        files.push(prepare_design_file(scenario_dir, file, sv_text));
    }
    if !modules.iter().any(|module| module.name == design.top) {
        bail!(
            "design {} missing top module {} in emitted module set",
            design_index,
            design.top
        );
    }
    Ok(PreparedDesign {
        paths,
        index: design_index,
        top: design.top.clone(),
        hierarchy,
        metrics,
        grouped_sv_path,
        modules,
        files,
    })
}

fn prepare_design_file(scenario_dir: &Path, file: &str, sv_text: String) -> PreparedDesignFile {
    let sv_hash = hash_bytes(sv_text.as_bytes());
    PreparedDesignFile {
        file: file.into(),
        sv_path: scenario_dir.join(file),
        sv_text,
        sv_hash,
    }
}

fn hierarchy_facts_from_design(
    design: &Design,
    design_index: usize,
    metrics: &DesignMetrics,
) -> Result<HierarchyFacts> {
    let top = design
        .modules
        .iter()
        .find(|module| module.name == design.top)
        .with_context(|| format!("design {design_index} missing top module {}", design.top))?;
    let top_instances = top.instances.len();

    Ok(HierarchyFacts {
        library_modules: metrics.num_library_modules,
        top_instances,
        unique_instantiated_modules: metrics.num_unique_instantiated_modules,
        reused_child_definition: metrics
            .instantiated_module_histogram
            .values()
            .any(|&count| count > 1),
        underinstantiated_library: metrics.num_unused_module_definitions > 0,
    })
}

fn prepare_module_with_paths(
    generator: &mut Generator,
    scenario: &Scenario,
    paths: ModulePaths,
) -> Result<PreparedModule> {
    let module = generator.generate_module();
    let metrics = anvil::metrics::compute(&module);
    // `SV-VERSION-TARGETING.2b.2b` — emit at the scenario's target.
    // Byte-identical to `to_sv` at the `Sv2012` floor every non-gate
    // scenario uses (the current subset is a 2012/2017/2023 common floor).
    let sv_text = anvil::emit::to_sv_versioned(&module, scenario.config.sv_version);
    let sv_hash = hash_bytes(sv_text.as_bytes());
    Ok(PreparedModule {
        paths,
        name: module.name,
        metrics,
        sv_text,
        sv_hash,
    })
}

fn materialize_prepared_design(
    cli: &Cli,
    prepared: &PreparedDesign,
    generator_checkpoint: &GeneratorCheckpoint,
    runtime_fingerprint: Option<&str>,
    write_sv: bool,
    verilator_language: Option<&str>,
) -> Result<DesignReport> {
    if write_sv {
        if prepared.grouped_sv_path.is_some() {
            let directory = prepared.files[0]
                .sv_path
                .parent()
                .context("missing grouped source directory")?;
            std::fs::create_dir_all(directory).with_context(|| {
                format!("create grouped source directory {}", directory.display())
            })?;
        }
        for file in &prepared.files {
            std::fs::write(&file.sv_path, &file.sv_text)
                .with_context(|| format!("write {}", file.sv_path.display()))?;
        }
    }

    let report = run_design_tools(cli, prepared, verilator_language)?;
    write_design_checkpoint(
        cli,
        &prepared.paths.checkpoint_path,
        &report,
        generator_checkpoint,
        runtime_fingerprint,
        &prepared.files,
    )?;
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn materialize_prepared_module(
    cli: &Cli,
    scenario_dir: &Path,
    prepared: PreparedModule,
    generator_checkpoint: &GeneratorCheckpoint,
    runtime_fingerprint: Option<&str>,
    write_sv: bool,
    verilator_language: Option<&str>,
    verilator_only: bool,
    iverilog_no_op: bool,
) -> Result<ModuleReport> {
    if write_sv {
        std::fs::write(&prepared.paths.sv_path, &prepared.sv_text)
            .with_context(|| format!("write {}", prepared.paths.sv_path.display()))?;
    }

    // `SV-VERSION-TARGETING.3b.2b` — real evidence the IEEE 1800-2023
    // `union soft` overlay was actually emitted (not just requested by the
    // knob): the emitted SV text carries it. Drives the up-opt coverage
    // fact, and is honest about emission even if a seed produced no
    // qualifying slice.
    let emitted_soft_union_overlay = prepared.sv_text.contains("union soft");

    // `STRUCTURED-EMISSION-EXPANSION.2b.2b` — real evidence the
    // combinational `function automatic` emit-projection was actually
    // emitted (not just requested by `function_emit_prob`): the emitted
    // SV text carries the declaration. Mirrors the
    // `emitted_soft_union_overlay` precedent and stays honest even if a
    // seed produced no qualifying gate.
    let emitted_combinational_function = prepared.sv_text.contains("function automatic");

    // `STRUCTURED-EMISSION-EXPANSION.4b.2b`, **re-keyed at
    // `STRUCTURED-EMISSION-EXPANSION-2.1b.2`** — real evidence the single-level
    // `generate for` loop emit-projection was actually emitted (not just requested
    // by `generate_loop_emit_prob`).
    //
    // This read `prepared.sv_text.contains("generate")` until the **tenth** surface
    // landed, and that text predicate stopped being able to tell the two `generate`
    // surfaces apart: a two-level block emits the same `generate` keyword, so a
    // nested-only module lit this flag — and with it `saw_generate_loop_emit` and a
    // `distinct_emit_surfaces` member — for a surface that never fired. Re-keyed off
    // the exact `num_emitted_generate_loops` count (`= generate_loop_gates.len()`),
    // the same repair the eighth and ninth surfaces shipped with. The two annotation
    // passes mark disjoint gate sets (the nested pass runs last and excludes every
    // earlier mark), so the two counts can never both be lit by one gate.
    let emitted_generate_loop = prepared.metrics.num_emitted_generate_loops > 0;

    // `STRUCTURED-EMISSION-EXPANSION.6b.2b` — real evidence the combinational
    // `task automatic` emit-projection was actually emitted (not just requested
    // by `task_emit_prob`): the emitted SV text carries the declaration.
    // Mirrors the `emitted_combinational_function` precedent and stays honest
    // even if a seed produced no qualifying gate.
    let emitted_combinational_task = prepared.sv_text.contains("task automatic");

    // `STRUCTURED-EMISSION-EXPANSION.10b.2` — real evidence the multi-gate-cone
    // `function automatic` emit-projection was actually emitted (not just
    // requested by `cone_function_emit_prob`): the emitted SV text carries a
    // `<root>__cf(` token (the cone-function decl + call). This is distinct from
    // the single-gate `function_emit` `<wire>__f(` surface, so it stays honest
    // even when both knobs are off or a seed produced no qualifying cone.
    let emitted_cone_function = prepared.sv_text.contains("__cf(");
    let emitted_multi_output_task = prepared.sv_text.contains("__mt(");

    // `STRUCTURED-EMISSION-EXPANSION.15b.2` — real evidence the procedural
    // `always_comb` `if`/`else` emit-projection was actually emitted (not just
    // requested by `mux_if_emit_prob`): the emitted SV text carries a `<wire>__cv`
    // output-var token (the `logic [W-1:0] <wire>__cv;` decl + the `always_comb
    // if/else` writing it + the passthrough `assign <wire> = <wire>__cv;`). This is
    // distinct from the `__f(` / `__t(` / `__tv` / `__mt(` / `__mtv` / `__cf(`
    // surfaces, so it stays honest even when the knob is off or a seed produced no
    // qualifying `Mux`.
    let emitted_mux_if = prepared.sv_text.contains("__cv");

    // `STRUCTURED-EMISSION-EXPANSION.17b.2b` — real evidence the procedural
    // `always_comb` `if`/`else if` priority-chain emit-projection was actually
    // emitted (not just requested by `case_mux_if_emit_prob`). This surface
    // introduces **no new identifier token** — a marked `CaseMux` is already an
    // `always_comb`-written `logic` var, so only the body swaps `case…endcase` →
    // `if…else if` over the same operand refs. A text scan for `if (… == …)` would
    // also match FSM decode blocks, so detection is **metric-keyed** off the exact
    // `num_emitted_case_mux_if_chains` count (`= case_mux_if_gates.len()`; the
    // annotation pass excludes constant-selector `CaseMux`, so the count never
    // over-reports). Stays honest even when the knob is off or a seed produced no
    // qualifying dynamic-selector `CaseMux`.
    let emitted_case_mux_if = prepared.metrics.num_emitted_case_mux_if_chains > 0;

    // `STRUCTURED-EMISSION-EXPANSION.19b.2b` — real evidence the procedural
    // `always_comb` `if`/`else if` masked priority-chain emit-projection was actually
    // emitted (not just requested by `casez_mux_if_emit_prob`). Like the eighth
    // surface this introduces **no new identifier token** — a marked `CasezMux` is
    // already an `always_comb`-written `logic` var, so only the body swaps
    // `casez…endcase` → masked `if…else if`. A text scan would also match the
    // bare-equality `CaseMux` chain, so detection is **metric-keyed** off the exact
    // `num_emitted_casez_mux_if_chains` count (`= casez_mux_if_gates.len()`; the
    // annotation pass excludes constant-selector `CasezMux`, so the count never
    // over-reports). Stays honest even when the knob is off or a seed produced no
    // qualifying dynamic-selector `CasezMux`.
    let emitted_casez_mux_if = prepared.metrics.num_emitted_casez_mux_if_chains > 0;

    // `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — real evidence the **two-level
    // (nested)** `generate for` emit-projection was actually emitted (not just
    // requested by `nested_generate_loop_emit_prob`). This surface *does* add
    // identifier tokens (`__ngi` / `__ngj` / `__ngen`), so unlike the eighth and
    // ninth a text scan would work against today's emitter — but it would be the
    // wrong instrument for the same reason the metric exists: the fact it must not
    // be confused with is its own sibling, and `generate` is common to both
    // renderings. Keyed off the exact `num_emitted_nested_generate_loops` count
    // (`= nested_generate_loop_gates.len()`), so the two `generate` facts are read
    // from disjoint marks rather than from overlapping text.
    let emitted_nested_generate_loop = prepared.metrics.num_emitted_nested_generate_loops > 0;

    // `UNUSED-BITS-OF-SIGNAL.4a3b` — the decision-operand gate's evidence. This surface
    // adds no construct, so the proof is two counts rather than a token.
    let (structured_gates_present, statically_folded_structured_gates) =
        structured_gate_counts(&prepared.metrics);
    let slice_read_sources_taken = slice_read_sources_taken(&prepared.metrics);

    // `CAPABILITY-BREADTH-EXPANSION.4b.2b` — real evidence a case **qualifier** was
    // actually emitted (not just requested by `unique_case_prob` /
    // `priority_case_prob`).
    //
    // Unlike the two chains above, this construct DOES add a token, so a text scan
    // for `unique case (` would work against today's emitter — measured: the words
    // `unique` and `priority` appear nowhere else in generated SV. It is still the
    // wrong instrument, for a reason that does not depend on that measurement
    // holding: the metric already carries this fact **exactly**, so a text scan
    // would be a *second* source of truth for it — decision `0033`'s shadow, whose
    // failure mode is silent divergence rather than a visible break. It would also
    // couple the gate to the emitter's spelling, so a change to the prefix would
    // turn the gate green-and-blind instead of red. Keyed off the exact
    // `num_emitted_{unique,priority}_cases` counts, exact because the annotation
    // pass excludes both statically-collapsed and chain-projected gates.
    let emitted_unique_case_qualifier = prepared.metrics.num_emitted_unique_cases > 0;
    let emitted_priority_case_qualifier = prepared.metrics.num_emitted_priority_cases > 0;

    let (verilator, yosys, iverilog_compile, sv2v, slang, slang_facts) = run_module_tools(
        cli,
        scenario_dir,
        &prepared.paths.sv_path,
        &prepared.paths.stem,
        verilator_language,
        verilator_only,
        iverilog_no_op,
    )?;

    // `DIFFERENTIAL-SIMULATION.3b.2` — opt-in diff-sim column.
    // Runs only when `--diff-sim` is set AND Verilator+Yosys are
    // both clean on this module (the existing "downstream tools
    // already accepted the SV" precondition from `.3a`). The
    // per-axis subset selector is applied at scenario-level by the
    // caller via `diff_sim_runs_for_scenario`; here we trust
    // `cli.diff_sim` AND a precondition check.
    let diff_sim = if cli.diff_sim
        && tool_invocation_ok(verilator.as_ref())
        && all_yosys_invocations_ok(&yosys)
        && scenario_in_diff_sim_subset(scenario_dir)
    {
        Some(run_diff_sim_for_module(
            scenario_dir,
            &prepared.paths.stem,
            &prepared.name,
            &prepared.sv_text,
        ))
    } else {
        None
    };

    // `TRUST-HARDENING.8c` — the opt-in RTL-against-netlist column, on a module both
    // Verilator and Yosys accepted. The first module of each scenario also plants a
    // mismatch, since a proof means nothing unless one here could have failed.
    let netlist_equiv = if netlist_equiv_inputs_ok(verilator.as_ref(), &yosys) {
        run_netlist_equiv(
            cli,
            scenario_dir,
            &prepared.paths.stem,
            std::slice::from_ref(&prepared.paths.sv_path),
            prepared.paths.module_index == 0,
        )?
    } else {
        None
    };

    // `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — classify the tools just run on this
    // module for acceptance divergence (a pure projection; no extra spawn).
    let divergence = unit_divergence(
        cli,
        scenario_dir,
        "module",
        &prepared.name,
        verilator.as_ref(),
        &yosys,
        iverilog_compile.as_ref(),
        sv2v.as_ref(),
        slang.as_ref(),
    );

    let report = ModuleReport {
        file: prepared.paths.file.clone(),
        name: prepared.name,
        metrics: prepared.metrics,
        verilator,
        yosys,
        iverilog_compile,
        sv2v,
        slang,
        slang_facts,
        diff_sim,
        netlist_equiv,
        divergence,
        emitted_soft_union_overlay,
        emitted_combinational_function,
        emitted_generate_loop,
        emitted_combinational_task,
        emitted_cone_function,
        emitted_multi_output_task,
        emitted_mux_if,
        emitted_case_mux_if,
        emitted_casez_mux_if,
        emitted_nested_generate_loop,
        structured_gates_present,
        statically_folded_structured_gates,
        slice_read_sources_taken,
        emitted_unique_case_qualifier,
        emitted_priority_case_qualifier,
    };
    write_module_checkpoint(
        cli,
        &prepared.paths.checkpoint_path,
        &report,
        generator_checkpoint,
        runtime_fingerprint,
        &prepared.sv_hash,
    )?;
    Ok(report)
}

/// `DIFFERENTIAL-SIMULATION.3b.2` — true when the prior tool
/// invocation succeeded. Helper around the `success` bit so the
/// precondition reads cleanly. `None` means the tool was skipped
/// (`--skip-verilator`), which still satisfies the precondition —
/// there is no Verilator failure to gate on.
fn tool_invocation_ok(inv: Option<&ToolInvocation>) -> bool {
    match inv {
        Some(t) => t.success,
        None => true,
    }
}

/// `DIFFERENTIAL-SIMULATION.3b.2` — every recorded Yosys
/// invocation must succeed (the `WithoutAbc`/`WithAbc`/`Both`
/// modes produce 1 or 2 invocations). Empty Vec satisfies the
/// precondition (`--skip-yosys`).
fn all_yosys_invocations_ok(invocations: &[ToolInvocation]) -> bool {
    invocations.iter().all(|t| t.success)
}

/// `DIFFERENTIAL-SIMULATION.3b.2` — read the diff-sim subset
/// sentinel file written by `run_matrix`. The matrix computes the
/// per-axis subset once at top level and persists the chosen names
/// to `<scenario_dir>/../.diff-sim-subset`; this helper checks
/// whether the current scenario's directory is in it. The sentinel
/// pattern keeps `materialize_prepared_module`'s signature stable
/// (it already takes `scenario_dir` and doesn't see the broader
/// scenario list).
fn scenario_in_diff_sim_subset(scenario_dir: &Path) -> bool {
    scenario_in_named_subset(scenario_dir, ".diff-sim-subset")
}

/// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — the divergence-column counterpart of
/// `scenario_in_diff_sim_subset`, reading the parallel `.divergence-subset`
/// sentinel written by `main` when `--divergence` is set. Shares the
/// membership logic via `scenario_in_named_subset`.
fn scenario_in_divergence_subset(scenario_dir: &Path) -> bool {
    scenario_in_named_subset(scenario_dir, ".divergence-subset")
}

/// Shared per-axis-subset membership check used by both the diff-sim column
/// (`.diff-sim-subset`) and the acceptance-divergence column
/// (`.divergence-subset`). The matrix computes each per-axis subset once at top
/// level and persists the chosen scenario names to `<out>/<sentinel_name>`;
/// this checks whether `scenario_dir`'s own directory name is in it. The
/// sentinel pattern keeps the per-scenario materialization signatures stable
/// (they already take `scenario_dir` and don't see the broader scenario list).
fn scenario_in_named_subset(scenario_dir: &Path, sentinel_name: &str) -> bool {
    let Some(parent) = scenario_dir.parent() else {
        return false;
    };
    let sentinel = parent.join(sentinel_name);
    let Ok(contents) = std::fs::read_to_string(&sentinel) else {
        // Defensive: if the sentinel is missing, evaluate the column for
        // EVERY scenario rather than silently skipping (the user explicitly
        // opted in with the column's flag). This also makes the column path
        // testable from focused unit/integration tests that don't go through
        // `run_matrix`.
        return true;
    };
    let Some(name) = scenario_dir.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    contents.lines().any(|line| line.trim() == name)
}

/// `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — the per-unit acceptance-divergence
/// column. Unlike `--diff-sim`, this spawns **no** extra tool: it is a pure
/// projection of the tool invocations the matrix **already ran**, so it does
/// **not** require Verilator/Yosys to be clean first — a divergence is most
/// interesting exactly when one tool rejects what another accepts. Gated by
/// `--divergence` + the shared per-axis subset (`.divergence-subset`). It
/// assembles the already-run invocations into a [`ValidateReport`] and
/// classifies it through the **one** shared detector
/// `divergence::classify_report` (the same classifier the hunt loop uses — no
/// second copy, the full-factorization doctrine). Returns `None` when the
/// column is off / the scenario is out of subset / no tool ran on the unit.
///
/// The `run_id` is the unit's `top` name (a stable per-report identifier);
/// the matrix retains the actual `.sv` on disk per the reproducer policy, so it
/// does not content-address here.
// One collector parameter per acceptance column (Verilator / Yosys /
// iverilog-compile / sv2v) on top of cli + scenario_dir + kind + top. The
// per-column arguments are intentional — it checks the off/out-of-subset cases
// *before* assembling, so the default path clones nothing.
#[allow(clippy::too_many_arguments)]
fn unit_divergence(
    cli: &Cli,
    scenario_dir: &Path,
    kind: &str,
    top: &str,
    verilator: Option<&ToolInvocation>,
    yosys: &[ToolInvocation],
    iverilog_compile: Option<&ToolInvocation>,
    sv2v: Option<&ToolInvocation>,
    slang: Option<&ToolInvocation>,
) -> Option<DivergenceReport> {
    if !cli.divergence || !scenario_in_divergence_subset(scenario_dir) {
        return None;
    }
    let mut tools: Vec<ToolInvocation> = Vec::new();
    if let Some(v) = verilator {
        tools.push(v.clone());
    }
    tools.extend(yosys.iter().cloned());
    if let Some(i) = iverilog_compile {
        tools.push(i.clone());
    }
    if let Some(s) = sv2v {
        tools.push(s.clone());
    }
    if let Some(s) = slang {
        tools.push(s.clone());
    }
    if tools.is_empty() {
        return None;
    }
    let ok = tools.iter().all(|inv| inv.success);
    let report = ValidateReport {
        run_id: top.to_string(),
        lane: "dut".to_string(),
        kind: kind.to_string(),
        top: top.to_string(),
        sandbox: scenario_dir.display().to_string(),
        tools,
        ok,
        declined: None,
        tools_not_run: Vec::new(),
    };
    Some(divergence::classify_report(&report))
}

/// `BUG-HUNT-ORCHESTRATION.2a` — per-module diff-sim wrapper. The
/// run+compare pipeline (port parse → testbench → dual-simulator run
/// → trace compare) now lives in `anvil::diff_sim::run_agreement`; this
/// computes the per-module work dir and delegates. The behaviour (and the
/// emitted `tb.sv` / `DiffSimReport`) is byte-identical to the prior in-binary
/// implementation.
fn run_diff_sim_for_module(
    scenario_dir: &Path,
    stem: &str,
    top_name: &str,
    sv_text: &str,
) -> DiffSimReport {
    let dir = scenario_dir.join(format!("{stem}-diff-sim"));
    anvil::diff_sim::run_agreement(&dir, top_name, sv_text, anvil::diff_sim::DIFF_SIM_VECTORS)
}

/// `DIFFERENTIAL-SIMULATION.3b.2` — per-axis subset selector per
/// `.3a`'s design. Picks the first scenario per major axis
/// (memory → fsm → hierarchy → sequential-flop → combinational),
/// capped at K=5, deterministic. The diff-sim column runs only
/// on the returned scenario names. Per-axis is preferred over
/// random-N because it preserves curated coverage shape; rejected
/// hand-curated lists because they'd require updating per new
/// scenario set.
fn select_diff_sim_subset(scenarios: &[Scenario]) -> Vec<String> {
    let mut picked: Vec<String> = Vec::new();
    let mut axes_seen: BTreeSet<&'static str> = BTreeSet::new();
    for scenario in scenarios {
        if picked.len() >= 5 {
            break;
        }
        let axis = classify_diff_sim_axis(&scenario.config);
        if axes_seen.insert(axis) {
            picked.push(scenario.name.clone());
        }
    }
    picked
}

/// `DIFFERENTIAL-SIMULATION.3b.2` — bucket a scenario into one of
/// the five major axes per `.3a`'s design. Most-specific first:
/// a memory scenario also has flops, so the `memory` axis takes
/// precedence over `sequential-flop`.
fn classify_diff_sim_axis(cfg: &Config) -> &'static str {
    if cfg.memory_prob > 0.0 {
        "memory"
    } else if cfg.fsm_prob > 0.0 {
        "fsm"
    } else if cfg.effective_hierarchy_depth_range().is_some() {
        "hierarchy"
    } else if cfg.flop_prob > 0.0 {
        "sequential-flop"
    } else {
        "combinational"
    }
}

/// The per-module acceptance columns [`run_module_tools`] produces, in report
/// order: Verilator (one invocation), Yosys (1–2 per [`YosysMode`]), the opt-in
/// Icarus compile column, and the opt-in `sv2v` transpile column
/// (`DOWNSTREAM-ADAPTER-EXPANSION.2b.2`). Factored into an alias to keep the
/// signature readable (clippy `type_complexity`).
type ModuleToolColumns = (
    Option<ToolInvocation>,
    Vec<ToolInvocation>,
    Option<ToolInvocation>,
    Option<ToolInvocation>,
    Option<ToolInvocation>,
    Option<AdapterFacts>,
);

fn run_module_tools(
    cli: &Cli,
    scenario_dir: &Path,
    sv_path: &Path,
    stem: &str,
    verilator_language: Option<&str>,
    // `SV-VERSION-TARGETING.3b.2b` — a `union soft` up-opt module runs
    // Verilator-only: Yosys/Icarus reject the syntax and are a recorded
    // no-op (empty Yosys vec / `None` Icarus), decision `0010`.
    verilator_only: bool,
    // `CAPABILITY-BREADTH-EXPANSION.4b.2b` — a `unique` case-qualifier module
    // drops the **Icarus column only**: `vvp` exits 0 but prints
    // `vvp.tgt sorry: Case unique/unique0 qualities are ignored.` per block, an
    // accepting no-op recorded rather than run (decision `0044`). Verilator and
    // both Yosys modes still run — Yosys is this surface's strongest column, so
    // routing it through `verilator_only` would have thrown that away.
    iverilog_no_op: bool,
) -> Result<ModuleToolColumns> {
    // Dispatch each fixed column through the closed adapter registry
    // (`DOWNSTREAM-ADAPTER-EXPANSION.2a.3`, decision `0020`) instead of calling
    // the `run_*` primitives directly. Byte-identical: each built-in adapter's
    // `run` delegates verbatim to the same primitive with the same binary /
    // out_dir / Yosys mode / `--language` selector, so the fixed
    // verilator/yosys/iverilog_compile columns — and banked reports + `--resume`
    // — are unchanged. Routing through the registry is the bridge that makes a
    // new acceptance column (`sv2v`, `.2b`) a near-one-line registry add.
    let target = AdapterTarget::Module { sv_path, stem };
    let run_column = |tool: AcceptanceTool,
                      binary: &str,
                      language: Option<&str>|
     -> Result<Vec<ToolInvocation>> {
        let cx = AdapterRunCx {
            binary,
            out_dir: scenario_dir,
            target,
            yosys_mode: cli.yosys_mode,
            language,
        };
        tool.adapter().run(&cx)
    };

    let verilator = if cli.skip_verilator {
        None
    } else {
        run_column(
            AcceptanceTool::Verilator,
            &cli.verilator_bin,
            verilator_language,
        )?
        .into_iter()
        .next()
    };

    let yosys = if cli.skip_yosys || verilator_only {
        Vec::new()
    } else {
        run_column(AcceptanceTool::Yosys, &cli.yosys_bin, None)?
    };

    let iverilog_compile = if cli.iverilog_compile && !verilator_only && !iverilog_no_op {
        run_column(AcceptanceTool::Iverilog, &cli.iverilog_bin, None)?
            .into_iter()
            .next()
    } else {
        None
    };

    // `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` — the opt-in sv2v transpile column.
    // Skipped for `union soft` up-opt modules alongside Yosys/Icarus (sv2v
    // targets Verilog and does not accept the SV-2023 `union soft` syntax), and
    // a **friendly no-op** when sv2v is absent: a presence probe (decision
    // `0020`, the diff-sim `tools_present()` precedent) means a requested-but-
    // missing sv2v records no column and never bails the run.
    let sv2v = if cli.sv2v && !verilator_only && tool_version(&cli.sv2v_bin).is_some() {
        run_column(AcceptanceTool::Sv2v, &cli.sv2v_bin, None)?
            .into_iter()
            .next()
    } else {
        None
    };

    // `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — the opt-in slang elaboration column,
    // mirroring sv2v: skipped for `union soft` up-opt modules (slang would accept
    // 2023 syntax, but the column stays aligned with the other added adapters), and
    // a **friendly no-op** when slang is absent (a `tool_version` presence probe so a
    // requested-but-missing slang records no column and never bails the run).
    // `.2c.2b` — built with an explicit cx (vs the `run_column` closure) so the same
    // cx feeds the `extract_facts` hook after the run, projecting the
    // `<stem>.slang.json` `--ast-json` side file into SCHEMA-DERIVED facts.
    let (slang, slang_facts) =
        if cli.slang && !verilator_only && tool_version(&cli.slang_bin).is_some() {
            let cx = AdapterRunCx {
                binary: &cli.slang_bin,
                out_dir: scenario_dir,
                target,
                yosys_mode: cli.yosys_mode,
                language: None,
            };
            let adapter = AcceptanceTool::Slang.adapter();
            let inv = adapter.run(&cx)?.into_iter().next();
            let facts = inv.as_ref().and_then(|i| adapter.extract_facts(&cx, i));
            (inv, facts)
        } else {
            (None, None)
        };

    Ok((verilator, yosys, iverilog_compile, sv2v, slang, slang_facts))
}

/// `TRUST-HARDENING.8c` — the bound a resumed unit must have been asked under.
fn netlist_equiv_bound(cli: &Cli) -> Option<(u32, u32)> {
    cli.netlist_equiv
        .then_some((cli.netlist_equiv_cycles, cli.netlist_equiv_limit))
}

fn netlist_equiv_runner_for(cli: &Cli) -> netlist_equiv::Runner {
    netlist_equiv::Runner {
        python: cli.netlist_equiv_python.clone(),
        script: cli.netlist_equiv_script.clone(),
        // The script finds its tools on `PATH`, so that is what has to be checked, and
        // `--yosys-bin` does not reach it.
        yosys: "yosys".to_string(),
        cycles: cli.netlist_equiv_cycles,
        limit_s: cli.netlist_equiv_limit,
    }
}

/// What keeps a requested column from running, if anything.
fn netlist_equiv_absent(cli: &Cli) -> Option<&str> {
    cli.netlist_equiv_absence
        .get_or_init(|| netlist_equiv_runner_for(cli).missing())
        .as_deref()
}

/// The column's runner, if it was asked for and can run.
fn netlist_equiv_runner(cli: &Cli) -> Option<netlist_equiv::Runner> {
    (cli.netlist_equiv && netlist_equiv_absent(cli).is_none())
        .then(|| netlist_equiv_runner_for(cli))
}

fn netlist_equiv_inputs_ok(verilator: Option<&ToolInvocation>, yosys: &[ToolInvocation]) -> bool {
    tool_invocation_ok(verilator) && !yosys.is_empty() && all_yosys_invocations_ok(yosys)
}

/// One unit's cell. A finding keeps its working files beside the report, since a
/// counterexample is only useful with the design that gave it, and anything else removes them.
fn run_netlist_equiv(
    cli: &Cli,
    scenario_dir: &Path,
    stem: &str,
    files: &[PathBuf],
    plant: bool,
) -> Result<Option<NetlistEquivReport>> {
    let Some(runner) = netlist_equiv_runner(cli) else {
        return Ok(None);
    };
    let work = scenario_dir.join(format!("{stem}.netlist-equiv"));
    let report = runner.unit(files, &work, plant)?;
    let keep = report
        .rows
        .iter()
        .any(|row| row.verdict == netlist_equiv::EquivVerdict::Counterexample);
    if !keep {
        let _ = std::fs::remove_dir_all(&work);
    }
    Ok(Some(report))
}

fn run_design_tools(
    cli: &Cli,
    prepared: &PreparedDesign,
    verilator_language: Option<&str>,
) -> Result<DesignReport> {
    let sv_paths: Vec<_> = prepared
        .files
        .iter()
        .map(|file| file.sv_path.clone())
        .collect();
    let files: Vec<_> = prepared
        .files
        .iter()
        .map(|file| file.file.clone())
        .collect();
    let scenario_dir = prepared
        .paths
        .checkpoint_path
        .parent()
        .context("prepared design missing scenario directory")?;

    // Dispatch each fixed column through the closed adapter registry
    // (`DOWNSTREAM-ADAPTER-EXPANSION.2a.3`, decision `0020`), exactly as
    // `run_module_tools` does for the leaf path. Byte-identical: each built-in
    // adapter delegates verbatim to the same `run_*_design` primitive, so the
    // fixed verilator/yosys/iverilog_compile design columns — and banked reports
    // + `--resume` — are unchanged.
    let target = AdapterTarget::Design {
        sv_paths: &sv_paths,
        top: &prepared.top,
    };
    let run_column = |tool: AcceptanceTool,
                      binary: &str,
                      language: Option<&str>|
     -> Result<Vec<ToolInvocation>> {
        let cx = AdapterRunCx {
            binary,
            out_dir: scenario_dir,
            target,
            yosys_mode: cli.yosys_mode,
            language,
        };
        tool.adapter().run(&cx)
    };

    let verilator = if cli.skip_verilator {
        None
    } else {
        run_column(
            AcceptanceTool::Verilator,
            &cli.verilator_bin,
            verilator_language,
        )?
        .into_iter()
        .next()
    };

    let yosys = if cli.skip_yosys {
        Vec::new()
    } else {
        run_column(AcceptanceTool::Yosys, &cli.yosys_bin, None)?
    };

    let iverilog_compile = if cli.iverilog_compile {
        run_column(AcceptanceTool::Iverilog, &cli.iverilog_bin, None)?
            .into_iter()
            .next()
    } else {
        None
    };

    // `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` — the opt-in sv2v transpile column;
    // a friendly no-op when sv2v is absent (presence probe, decision `0020`).
    let sv2v = if cli.sv2v && tool_version(&cli.sv2v_bin).is_some() {
        run_column(AcceptanceTool::Sv2v, &cli.sv2v_bin, None)?
            .into_iter()
            .next()
    } else {
        None
    };

    // `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — the opt-in slang elaboration column
    // (design-level), mirroring sv2v; a friendly no-op when slang is absent.
    // `.2c.2b` — an explicit cx feeds the `extract_facts` hook after the run,
    // projecting the design's `<top>.slang.json` `--ast-json` side file.
    let (slang, slang_facts) = if cli.slang && tool_version(&cli.slang_bin).is_some() {
        let cx = AdapterRunCx {
            binary: &cli.slang_bin,
            out_dir: scenario_dir,
            target,
            yosys_mode: cli.yosys_mode,
            language: None,
        };
        let adapter = AcceptanceTool::Slang.adapter();
        let inv = adapter.run(&cx)?.into_iter().next();
        let facts = inv.as_ref().and_then(|i| adapter.extract_facts(&cx, i));
        (inv, facts)
    } else {
        (None, None)
    };

    // `TRUST-HARDENING.8c` — the opt-in RTL-against-netlist column, on the whole design.
    let netlist_equiv = if netlist_equiv_inputs_ok(verilator.as_ref(), &yosys) {
        run_netlist_equiv(
            cli,
            scenario_dir,
            &prepared.top,
            &sv_paths,
            prepared.index == 0,
        )?
    } else {
        None
    };

    // `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — classify the tools just run on this
    // design for acceptance divergence (a pure projection; no extra spawn).
    let divergence = unit_divergence(
        cli,
        scenario_dir,
        "design",
        &prepared.top,
        verilator.as_ref(),
        &yosys,
        iverilog_compile.as_ref(),
        sv2v.as_ref(),
        slang.as_ref(),
    );

    Ok(DesignReport {
        index: prepared.index,
        top: prepared.top.clone(),
        files,
        grouped_sv_path: prepared.grouped_sv_path.clone(),
        modules: prepared.modules.clone(),
        hierarchy: prepared.hierarchy.clone(),
        metrics: prepared.metrics.clone(),
        verilator,
        yosys,
        iverilog_compile,
        sv2v,
        slang,
        slang_facts,
        netlist_equiv,
        divergence,
    })
}

fn write_module_checkpoint(
    cli: &Cli,
    path: &Path,
    report: &ModuleReport,
    generator_checkpoint: &GeneratorCheckpoint,
    runtime_fingerprint: Option<&str>,
    sv_hash: &str,
) -> Result<()> {
    let checkpoint = ModuleCheckpoint {
        skip_verilator: cli.skip_verilator,
        skip_yosys: cli.skip_yosys,
        iverilog_compile: cli.iverilog_compile,
        sv2v: cli.sv2v,
        slang: cli.slang,
        netlist_equiv_bound: netlist_equiv_bound(cli),
        yosys_mode: yosys_mode_slug(cli.yosys_mode).to_string(),
        runtime_fingerprint: runtime_fingerprint.map(str::to_owned),
        sv_hash: Some(sv_hash.to_string()),
        generator_checkpoint: Some(generator_checkpoint.clone()),
        report: report.clone(),
    };
    std::fs::write(path, serde_json::to_string_pretty(&checkpoint)?)
        .with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

fn write_design_checkpoint(
    cli: &Cli,
    path: &Path,
    report: &DesignReport,
    generator_checkpoint: &GeneratorCheckpoint,
    runtime_fingerprint: Option<&str>,
    sources: &[PreparedDesignFile],
) -> Result<()> {
    let files = sources
        .iter()
        .map(|source| DesignFileHash {
            file: source.file.clone(),
            hash: source.sv_hash.clone(),
        })
        .collect();
    let checkpoint = DesignCheckpoint {
        skip_verilator: cli.skip_verilator,
        skip_yosys: cli.skip_yosys,
        iverilog_compile: cli.iverilog_compile,
        sv2v: cli.sv2v,
        slang: cli.slang,
        netlist_equiv_bound: netlist_equiv_bound(cli),
        yosys_mode: yosys_mode_slug(cli.yosys_mode).to_string(),
        runtime_fingerprint: runtime_fingerprint.map(str::to_owned),
        files,
        generator_checkpoint: Some(generator_checkpoint.clone()),
        report: report.clone(),
    };
    std::fs::write(path, serde_json::to_string_pretty(&checkpoint)?)
        .with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

fn load_module_checkpoint(path: &Path) -> Result<Option<ModuleCheckpoint>> {
    if !path.exists() {
        return Ok(None);
    }

    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    match serde_json::from_str::<ModuleCheckpoint>(&text) {
        Ok(checkpoint) => Ok(Some(checkpoint)),
        Err(_) => Ok(None),
    }
}

fn load_design_checkpoint(path: &Path) -> Result<Option<DesignCheckpoint>> {
    if !path.exists() {
        return Ok(None);
    }

    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    match serde_json::from_str::<DesignCheckpoint>(&text) {
        Ok(checkpoint) => Ok(Some(checkpoint)),
        Err(_) => Ok(None),
    }
}

fn equiv_checkpoint_is_current(
    report: Option<&NetlistEquivReport>,
    cli: &Cli,
    inputs_ok: bool,
) -> bool {
    if !cli.netlist_equiv {
        return true;
    }
    let Some(report) = report else {
        // A missing runner leaves the column absent even for accepted RTL.
        return !inputs_ok || netlist_equiv_absent(cli).is_some();
    };
    if cli.netlist_equiv_script != Path::new(netlist_equiv::DEFAULT_SCRIPT) {
        return true;
    }
    // Older confirmed design rows lack synthesis checkpoints. Keep their evidence
    // if this run cannot refresh it. The source-inversion control has no pass to name.
    let missing_localization = report.rows.iter().any(|row| {
        row.replay.as_ref().is_some_and(|replay| {
            replay.verdict == netlist_equiv::ReplayVerdict::Confirmed
                && replay.localization.is_none()
        })
    });
    if missing_localization && inputs_ok && netlist_equiv_absent(cli).is_none() {
        return false;
    }
    // Older timeouts predate module settlement or sampled simulation. Ask those rows again.
    report.rows.iter().chain(report.control.iter()).all(|row| {
        row.verdict != netlist_equiv::EquivVerdict::Timeout
            || (row.simulation.is_some()
                && row
                    .hierarchical
                    .as_ref()
                    .is_some_and(|local| local.first_difference.is_none()))
    })
}

fn checkpoint_matches_cli(checkpoint: &ModuleCheckpoint, cli: &Cli) -> bool {
    checkpoint.skip_verilator == cli.skip_verilator
        && checkpoint.skip_yosys == cli.skip_yosys
        && checkpoint.iverilog_compile == cli.iverilog_compile
        && checkpoint.sv2v == cli.sv2v
        && checkpoint.slang == cli.slang
        && checkpoint.netlist_equiv_bound == netlist_equiv_bound(cli)
        && equiv_checkpoint_is_current(
            checkpoint.report.netlist_equiv.as_ref(),
            cli,
            netlist_equiv_inputs_ok(
                checkpoint.report.verilator.as_ref(),
                &checkpoint.report.yosys,
            ),
        )
        && checkpoint.yosys_mode == yosys_mode_slug(cli.yosys_mode)
}

fn checkpoint_matches_design_cli(checkpoint: &DesignCheckpoint, cli: &Cli) -> bool {
    checkpoint.skip_verilator == cli.skip_verilator
        && checkpoint.skip_yosys == cli.skip_yosys
        && checkpoint.iverilog_compile == cli.iverilog_compile
        && checkpoint.sv2v == cli.sv2v
        && checkpoint.slang == cli.slang
        && checkpoint.netlist_equiv_bound == netlist_equiv_bound(cli)
        && equiv_checkpoint_is_current(
            checkpoint.report.netlist_equiv.as_ref(),
            cli,
            netlist_equiv_inputs_ok(
                checkpoint.report.verilator.as_ref(),
                &checkpoint.report.yosys,
            ),
        )
        && checkpoint.yosys_mode == yosys_mode_slug(cli.yosys_mode)
}

fn try_fast_resume_checkpoint(
    generator: &mut Generator,
    cli: &Cli,
    paths: &ModulePaths,
    checkpoint: &ModuleCheckpoint,
    runtime_fingerprint: Option<&str>,
) -> Result<Option<ModuleReport>> {
    if !checkpoint_matches_cli(checkpoint, cli) {
        return Ok(None);
    }
    let expected_fingerprint = match runtime_fingerprint {
        Some(fingerprint) => fingerprint,
        None => return Ok(None),
    };
    if checkpoint.runtime_fingerprint.as_deref() != Some(expected_fingerprint) {
        return Ok(None);
    }
    let generator_checkpoint = match checkpoint.generator_checkpoint.as_ref() {
        Some(state) => state,
        None => return Ok(None),
    };
    let expected_sv_hash = match checkpoint.sv_hash.as_deref() {
        Some(hash) => hash,
        None => return Ok(None),
    };
    if !paths.sv_path.exists() {
        return Ok(None);
    }
    if checkpoint.report.file != paths.file {
        return Ok(None);
    }
    let existing_sv_hash = hash_file(&paths.sv_path)?;
    if existing_sv_hash != expected_sv_hash {
        return Ok(None);
    }

    generator.restore_checkpoint(generator_checkpoint);
    Ok(Some(checkpoint.report.clone()))
}

fn try_fast_resume_design_checkpoint(
    generator: &mut Generator,
    cli: &Cli,
    scenario_dir: &Path,
    checkpoint: &DesignCheckpoint,
    runtime_fingerprint: Option<&str>,
) -> Result<Option<DesignReport>> {
    if !checkpoint_matches_design_cli(checkpoint, cli) {
        return Ok(None);
    }
    let expected_fingerprint = match runtime_fingerprint {
        Some(fingerprint) => fingerprint,
        None => return Ok(None),
    };
    if checkpoint.runtime_fingerprint.as_deref() != Some(expected_fingerprint) {
        return Ok(None);
    }
    let generator_checkpoint = match checkpoint.generator_checkpoint.as_ref() {
        Some(state) => state,
        None => return Ok(None),
    };
    for file in &checkpoint.files {
        let path = scenario_dir.join(&file.file);
        if !path.exists() {
            return Ok(None);
        }
        let existing_hash = hash_file(&path)?;
        if existing_hash != file.hash {
            return Ok(None);
        }
    }

    generator.restore_checkpoint(generator_checkpoint);
    Ok(Some(checkpoint.report.clone()))
}

fn validate_checkpoint_against_prepared(
    report: &ModuleReport,
    prepared: &PreparedModule,
) -> Result<()> {
    validate_legacy_sv_against_prepared(prepared)?;
    if report.file != prepared.paths.file {
        bail!(
            "resume mismatch for {}: checkpoint file {}, expected {}",
            prepared.paths.file,
            report.file,
            prepared.paths.file
        );
    }
    if report.name != prepared.name {
        bail!(
            "resume mismatch for {}: checkpoint module {}, expected {}",
            prepared.paths.file,
            report.name,
            prepared.name
        );
    }
    Ok(())
}

fn validate_checkpoint_against_prepared_design(
    report: &DesignReport,
    prepared: &PreparedDesign,
) -> Result<()> {
    if report.index != prepared.index {
        bail!(
            "resume mismatch for design {}: checkpoint index {}, expected {}",
            prepared.top,
            report.index,
            prepared.index
        );
    }
    if report.top != prepared.top {
        bail!(
            "resume mismatch for design {}: checkpoint top {}, expected {}",
            prepared.index,
            report.top,
            prepared.top
        );
    }
    if report.grouped_sv_path != prepared.grouped_sv_path
        || !prepared
            .files
            .iter()
            .map(|file| &file.file)
            .eq(&report.files)
    {
        bail!(
            "resume mismatch for design {}: checkpoint file set differs from regenerated design",
            prepared.top
        );
    }
    if report.modules.len() != prepared.modules.len() {
        bail!(
            "resume mismatch for design {}: checkpoint module count {}, expected {}",
            prepared.top,
            report.modules.len(),
            prepared.modules.len()
        );
    }
    for (reported, expected) in report.modules.iter().zip(&prepared.modules) {
        if reported.file != expected.file || reported.name != expected.name {
            bail!(
                "resume mismatch for design {}: checkpoint module {} / {} differs from regenerated {} / {}",
                prepared.top,
                reported.file,
                reported.name,
                expected.file,
                expected.name
            );
        }
    }
    Ok(())
}

fn validate_legacy_sv_against_prepared(prepared: &PreparedModule) -> Result<()> {
    let existing = std::fs::read_to_string(&prepared.paths.sv_path)
        .with_context(|| format!("read {}", prepared.paths.sv_path.display()))?;
    if existing != prepared.sv_text {
        bail!(
            "resume mismatch for {}: existing SV differs from regenerated module",
            prepared.paths.file
        );
    }
    Ok(())
}

fn validate_design_files_against_prepared(prepared: &PreparedDesign) -> Result<()> {
    for file in &prepared.files {
        let existing = std::fs::read_to_string(&file.sv_path)
            .with_context(|| format!("read {}", file.sv_path.display()))?;
        if existing != file.sv_text {
            bail!(
                "resume mismatch for design {}: existing SV differs from regenerated source {}",
                prepared.top,
                file.file
            );
        }
    }
    Ok(())
}

fn aggregate_metrics(modules: &[ModuleReport]) -> AggregateMetrics {
    let mut aggregate = AggregateMetrics::default();
    for module in modules {
        accumulate_metrics(&mut aggregate, &module.metrics);
    }
    aggregate
}

fn aggregate_design_metrics(designs: &[DesignReport]) -> AggregateMetrics {
    let mut aggregate = AggregateMetrics::default();
    for design in designs {
        for module in &design.modules {
            accumulate_metrics(&mut aggregate, &module.metrics);
        }
    }
    aggregate
}

fn summarize_tools(modules: &[ModuleReport]) -> ToolSummary {
    let mut summary = ToolSummary::default();
    for module in modules {
        accumulate_tool_summary(
            &mut summary,
            module.verilator.as_ref(),
            &module.yosys,
            module.iverilog_compile.as_ref(),
            module.sv2v.as_ref(),
            module.slang.as_ref(),
        );
        accumulate_netlist_equiv(&mut summary, module.netlist_equiv.as_ref());
    }
    summary
}

fn summarize_design_tools(designs: &[DesignReport]) -> ToolSummary {
    let mut summary = ToolSummary::default();
    for design in designs {
        accumulate_tool_summary(
            &mut summary,
            design.verilator.as_ref(),
            &design.yosys,
            design.iverilog_compile.as_ref(),
            design.sv2v.as_ref(),
            design.slang.as_ref(),
        );
        accumulate_netlist_equiv(&mut summary, design.netlist_equiv.as_ref());
    }
    summary
}

/// `SV-VERSION-TARGETING.2b.2b` — record that a `sv_version`-targeted
/// artifact was accepted in the matching tool standard mode. Lights the
/// per-version sub-fact plus the umbrella fact.
fn light_sv_version_acceptance(coverage: &mut CoverageSummary, sv_version: SvVersion) {
    coverage.saw_sv_version_targeted_acceptance = true;
    match sv_version {
        SvVersion::Sv2012 => coverage.saw_sv_version_2012_targeted_acceptance = true,
        SvVersion::Sv2017 => coverage.saw_sv_version_2017_targeted_acceptance = true,
        SvVersion::Sv2023 => coverage.saw_sv_version_2023_targeted_acceptance = true,
    }
}

fn summarize_coverage(
    scenario: &Scenario,
    modules: &[ModuleReport],
    version_targeted: bool,
) -> CoverageSummary {
    let mut coverage = CoverageSummary::default();
    seed_scenario_coverage(&mut coverage, scenario);

    for module in modules {
        accumulate_module_coverage(&mut coverage, &module.metrics);
        // `DIFFERENTIAL-SIMULATION.3b.2` — the cross-simulator
        // agreement fact fires when at least one DUT actually ran
        // the diff-sim gate AND its traces matched byte-for-byte.
        // Modules outside the `--diff-sim` subset have
        // `diff_sim = None` and contribute nothing.
        if let Some(diff) = &module.diff_sim {
            if diff.ran && diff.success {
                coverage.saw_design_with_cross_simulator_agreement = true;
            }
        }
        // `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — the opportunistic
        // acceptance-divergence fact fires when a unit in the `--divergence`
        // subset had two enabled tools disagree. Never a required gate
        // (all-agree is the valid-by-construction steady state, decision
        // `0019`); units outside the subset have `divergence = None` and
        // contribute nothing.
        if let Some(div) = &module.divergence {
            if div.diverged {
                coverage.saw_acceptance_divergence = true;
            }
        }
        // `MULTI-CLOCK-CDC.3b.2` / `SIGNOFF-SURFACE-EXPANSION.1`
        // — multi-clock facts surface via the per-module Metrics
        // fields populated by `anvil::metrics::compute`.
        // Module-level only — the design-level path uses
        // `summarize_design_coverage`.
        if module.metrics.num_clock_domains >= 2 {
            coverage.saw_multi_clock_design = true;
        }
        if module.metrics.num_cdc_2_flop_synchronizers >= 1 {
            coverage.saw_cdc_2_flop_synchronizer = true;
        }
        if module.metrics.max_cdc_synchronizer_stages >= 3 {
            coverage.saw_cdc_nflop_synchronizer = true;
        }
        // `SV-VERSION-TARGETING.2b.2b` — only the per-version gate runs
        // Verilator in the matching `--language` mode, so the acceptance
        // fact is honest only when `version_targeted`. Require Verilator
        // to have actually run and succeeded plus Yosys to have actually
        // run and stayed clean — `!yosys.is_empty()` guards against a
        // Verilator-only `union soft` up-opt module (empty Yosys vec)
        // vacuously lighting this Yosys-requiring fact.
        if version_targeted
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            light_sv_version_acceptance(&mut coverage, scenario.config.sv_version);
        }
        // `SV-VERSION-TARGETING.3b.2b` — the 2023 `union soft` up-opt fact:
        // a genuinely-emitted overlay (proven from the SV text) accepted by
        // Verilator `--language 1800-2023`. Yosys/Icarus reject the syntax
        // and are a recorded no-op (decision `0010`), so this fact requires
        // only matching-mode Verilator acceptance — never Yosys.
        if version_targeted
            && scenario.config.sv_version == SvVersion::Sv2023
            && module.emitted_soft_union_overlay
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
        {
            coverage.saw_sv_version_2023_soft_union_upopt = true;
        }
        // `STRUCTURED-EMISSION-EXPANSION.2b.2b` — the combinational
        // `function automatic` emit fact: a genuinely-emitted function
        // (proven from the SV text) accepted by the downstream tools.
        // Unlike the `union soft` overlay, a synthesizable function is
        // accepted by every tool, so this fact requires Verilator success
        // **and** Yosys clean (`!yosys.is_empty()` guards the vacuous
        // empty-vec case). Icarus acceptance, when `--iverilog-compile` is
        // set, is enforced separately via the tool-summary `any_failed`
        // bail.
        if module.emitted_combinational_function
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_combinational_function_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.4b.2b` — a genuinely-emitted
        // `generate for` loop (proven from the SV text) accepted by the
        // downstream tools. Like a function (and unlike the `union soft`
        // overlay), a `generate for` is universally synthesizable, so this
        // fact requires Verilator success **and** Yosys clean
        // (`!yosys.is_empty()` guards the vacuous empty-vec case). Icarus
        // acceptance, when `--iverilog-compile` is set, is enforced separately
        // via the tool-summary `any_failed` bail.
        if module.emitted_generate_loop
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_generate_loop_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.6b.2b` — a genuinely-emitted
        // combinational `task automatic` (proven from the SV text) accepted by
        // the downstream tools. Like a function (and unlike the `union soft`
        // overlay), a combinational `task` is universally synthesizable, so this
        // fact requires Verilator success **and** Yosys clean
        // (`!yosys.is_empty()` guards the vacuous empty-vec case). Icarus
        // acceptance, when `--iverilog-compile` is set, is enforced separately
        // via the tool-summary `any_failed` bail.
        if module.emitted_combinational_task
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_combinational_task_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.10b.2` — a genuinely-emitted
        // multi-gate-cone `function automatic` (proven from the SV text)
        // accepted by the downstream tools. Like a single-gate function (and
        // unlike the `union soft` overlay), a cone function is universally
        // synthesizable, so this fact requires Verilator success **and** Yosys
        // clean (`!yosys.is_empty()` guards the vacuous empty-vec case). Icarus
        // acceptance, when `--iverilog-compile` is set, is enforced separately
        // via the tool-summary `any_failed` bail.
        if module.emitted_cone_function
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_cone_function_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.12b.2b` — a genuinely-emitted multi-output
        // combinational `task automatic` (proven from the SV text) accepted by the
        // downstream tools. Like a single-gate task, a multi-output task is
        // universally synthesizable, so this fact requires Verilator success
        // **and** Yosys clean (`!yosys.is_empty()` guards the vacuous empty-vec
        // case). Icarus acceptance, when `--iverilog-compile` is set, is enforced
        // separately via the tool-summary `any_failed` bail.
        if module.emitted_multi_output_task
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_multi_output_task_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.15b.2` — a genuinely-emitted procedural
        // `always_comb` `if`/`else` projection of a 2:1 `Mux` (proven from the SV
        // text) accepted by the downstream tools. Like a single-gate task, a
        // procedural conditional is universally synthesizable, so this fact
        // requires Verilator success **and** Yosys clean (`!yosys.is_empty()`
        // guards the vacuous empty-vec case). Icarus acceptance, when
        // `--iverilog-compile` is set, is enforced separately via the tool-summary
        // `any_failed` bail.
        if module.emitted_mux_if
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_mux_if_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.17b.2b` — a genuinely-emitted procedural
        // `always_comb` `if`/`else if` priority-chain projection of a
        // dynamic-selector `CaseMux` (proven from the exact
        // `num_emitted_case_mux_if_chains` metric, not a text token) accepted by the
        // downstream tools. Like a single-gate task, a procedural priority chain is
        // universally synthesizable, so this fact requires Verilator success **and**
        // Yosys clean (`!yosys.is_empty()` guards the vacuous empty-vec case). Icarus
        // acceptance, when `--iverilog-compile` is set, is enforced separately via
        // the tool-summary `any_failed` bail.
        if module.emitted_case_mux_if
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_case_mux_if_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION.19b.2b` — a genuinely-emitted procedural
        // `always_comb` `if`/`else if` masked priority-chain projection of a
        // dynamic-selector `CasezMux` (proven from the exact
        // `num_emitted_casez_mux_if_chains` metric, not a text token) accepted by the
        // downstream tools. Like a single-gate task, a procedural priority chain is
        // universally synthesizable, so this fact requires Verilator success **and**
        // Yosys clean (`!yosys.is_empty()` guards the vacuous empty-vec case). Icarus
        // acceptance, when `--iverilog-compile` is set, is enforced separately via
        // the tool-summary `any_failed` bail.
        if module.emitted_casez_mux_if
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_casez_mux_if_emit = true;
        }

        // `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — a genuinely-emitted **two-level
        // (nested)** `generate for` projection of a composite-count `{K{x}}`
        // replication (proven from the exact `num_emitted_nested_generate_loops`
        // metric, not the `generate` keyword its single-level sibling also emits)
        // accepted by the downstream tools. Like a single-level `generate for`, a
        // nested generate region is universally synthesizable, so this fact requires
        // Verilator success **and** Yosys clean (`!yosys.is_empty()` guards the
        // vacuous empty-vec case). Icarus acceptance, when `--iverilog-compile` is
        // set, is enforced separately via the tool-summary `any_failed` bail.
        if module.emitted_nested_generate_loop
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_nested_generate_loop_emit = true;
        }

        // `UNUSED-BITS-OF-SIGNAL.4a3b` — the two halves of the decision-operand gate. A
        // fold counts whether or not the tools accepted the module, because the knob's
        // claim is about the IR and a rejected module does not excuse it. The positive
        // half needs acceptance like every other surface fact here.
        if module.statically_folded_structured_gates > 0 {
            coverage.saw_static_fold = true;
        } else if module.structured_gates_present > 0
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_structured_gate_with_no_static_fold = true;
        }

        // `UNUSED-BITS-OF-SIGNAL.2b` — the knob's fire count on an accepted module. Its
        // fires are slices rather than chances, because it rolls only when a source exists.
        if module.slice_read_sources_taken > 0
            && module
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys)
        {
            coverage.saw_slice_read_source = true;
        }

        // `CAPABILITY-BREADTH-EXPANSION.4b.2b` — a genuinely-emitted case
        // qualifier (proven from the exact `num_emitted_{unique,priority}_cases`
        // metrics, not a text token) on a module the downstream tools accepted.
        //
        // The bar is Verilator success + Yosys clean, as for every sibling fact
        // (`!yosys.is_empty()` guards the vacuous empty-vec case). Icarus, when
        // `--iverilog-compile` is set, is enforced separately via the tool-summary
        // `any_failed` bail for `priority`; for `unique` it is a recorded no-op and
        // never ran, which is why it is not part of this bar.
        let downstream_accepted = module
            .verilator
            .as_ref()
            .map(|t| t.success)
            .unwrap_or(false)
            && !module.yosys.is_empty()
            && all_yosys_invocations_ok(&module.yosys);
        if module.emitted_unique_case_qualifier && downstream_accepted {
            coverage.saw_unique_case_qualifier = true;
        }
        if module.emitted_priority_case_qualifier && downstream_accepted {
            coverage.saw_priority_case_qualifier = true;
        }
        // The co-occurrence fact: a qualifier AND a chain in the same accepted
        // module, i.e. the qualifier pass demonstrably skipped the gates the
        // eighth/ninth surfaces had claimed and still found others to claim.
        if (module.emitted_unique_case_qualifier || module.emitted_priority_case_qualifier)
            && (module.emitted_case_mux_if || module.emitted_casez_mux_if)
            && downstream_accepted
        {
            coverage.saw_case_qualifier_beside_if_chain = true;
        }

        // `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — surface
        // **co-occurrence**, projected from the ten per-module `emitted_*` booleans
        // this report already computes. No new identifier token and no new emitted
        // truth: the eighth surface's metric-keyed precedent, taken one step further
        // to a pure count over facts that already exist.
        let distinct = distinct_emit_surfaces(module);
        let verilator_ok = module
            .verilator
            .as_ref()
            .map(|t| t.success)
            .unwrap_or(false);
        // The two universal facts take the sibling-gate acceptance bar: Verilator
        // success AND Yosys clean (`!yosys.is_empty()` guards the vacuous case).
        let accepted_everywhere =
            verilator_ok && !module.yosys.is_empty() && all_yosys_invocations_ok(&module.yosys);
        if accepted_everywhere {
            if distinct >= 2 {
                coverage.saw_multi_surface_emit_interaction = true;
            }
            if distinct >= ALL_EMIT_SURFACES {
                coverage.saw_all_emit_surfaces_in_one_module = true;
            }
            coverage.max_distinct_emit_surfaces = coverage.max_distinct_emit_surfaces.max(distinct);
        }
        // The ten-surface fact is **Verilator-only** on purpose: the tenth surface
        // is the IEEE 1800-2023 `union soft` overlay, which Yosys and Icarus reject
        // (decision `0010`), so requiring Yosys here would make the fact
        // unreachable by construction.
        if verilator_ok && distinct >= ALL_EMIT_SURFACES_WITH_VERSION_GATED {
            coverage.saw_all_emit_surfaces_with_version_gated_in_one_module = true;
            coverage.max_distinct_emit_surfaces = coverage.max_distinct_emit_surfaces.max(distinct);
        }
    }

    coverage
}

/// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — how many distinct
/// structured-emission surfaces this module actually emitted.
///
/// A pure projection of the ten `emitted_*` **projection** booleans `ModuleReport`
/// already carries: **no new identifier token, no new metric, no new emitted truth.**
/// Each of those booleans is itself either a text-token or a metric-keyed proof that
/// the surface fired, so the count inherits their honesty — a knob that was requested
/// but produced no qualifying gate contributes nothing.
///
/// **`emitted_nested_generate_loop` joined at `STRUCTURED-EMISSION-EXPANSION-2.1b.5`,
/// on measurement.** `.1b.2` added that boolean and left it out on purpose, because
/// enrolling it raises [`ALL_EMIT_SURFACES`] and
/// [`ALL_EMIT_SURFACES_WITH_VERSION_GATED`] — both *gated* thresholds — to a
/// co-occurrence nobody had observed. It is observed now: `9` in one accepted module
/// on every universal scenario, `10` on the 2023 one.
///
/// The two case-qualifier booleans stay out for a different and already-settled
/// reason: a qualifier *decorates* a rendering instead of replacing one, so it is not
/// a surface (`CAPABILITY-BREADTH-EXPANSION.4a`).
///
/// Deliberately computed here rather than stored on `ModuleReport`: that struct is
/// also the `--resume` checkpoint payload, and a derived scalar has no business
/// widening a persisted schema.
fn distinct_emit_surfaces(module: &ModuleReport) -> usize {
    usize::from(module.emitted_soft_union_overlay)
        + usize::from(module.emitted_combinational_function)
        + usize::from(module.emitted_generate_loop)
        + usize::from(module.emitted_combinational_task)
        + usize::from(module.emitted_cone_function)
        + usize::from(module.emitted_multi_output_task)
        + usize::from(module.emitted_mux_if)
        + usize::from(module.emitted_case_mux_if)
        + usize::from(module.emitted_casez_mux_if)
        + usize::from(module.emitted_nested_generate_loop)
}

fn summarize_design_coverage(
    scenario: &Scenario,
    designs: &[DesignReport],
    version_targeted: bool,
) -> CoverageSummary {
    let mut coverage = CoverageSummary::default();
    seed_scenario_coverage(&mut coverage, scenario);

    for design in designs {
        coverage.saw_hierarchy_design = true;
        // `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` — opportunistic
        // acceptance-divergence fact (design-level; see `summarize_coverage`).
        // Never a required gate (decision `0019`).
        if let Some(div) = &design.divergence {
            if div.diverged {
                coverage.saw_acceptance_divergence = true;
            }
        }
        // `SV-VERSION-TARGETING.2b.2b` — version-targeted design accepted
        // in the matching tool standard mode (see `summarize_coverage`).
        if version_targeted
            && design
                .verilator
                .as_ref()
                .map(|t| t.success)
                .unwrap_or(false)
            && all_yosys_invocations_ok(&design.yosys)
        {
            light_sv_version_acceptance(&mut coverage, scenario.config.sv_version);
        }
        coverage.saw_multifile_design |= design.files.len() > 1;
        coverage.saw_reused_child_definition |= design.hierarchy.reused_child_definition;
        coverage.saw_underinstantiated_library |= design.hierarchy.underinstantiated_library;
        coverage.saw_on_demand_child_sourcing |= scenario.config.uses_on_demand_child_sourcing()
            && design.metrics.num_reused_instance_slots == 0
            && design.metrics.num_unused_module_definitions == 0
            && design.metrics.num_single_use_instantiated_modules
                == design.metrics.num_unique_instantiated_modules;
        coverage.saw_profiled_child_interface_synthesis |=
            scenario.config.uses_on_demand_child_sourcing()
                && design.metrics.num_profiled_instance_slots == design.metrics.num_instances
                && design.metrics.profiled_instance_fraction == 1.0;
        coverage.saw_hierarchy_sibling_routing |=
            design.metrics.child_input_bindings_from_instance_outputs > 0
                || design.metrics.child_input_bindings_from_mixed_support > 0;
        coverage.saw_hierarchy_registered_sibling_routing |= design
            .metrics
            .child_input_bindings_from_registered_instance_outputs
            > 0;
        coverage.saw_hierarchy_registered_sibling_mixed_support_routing |=
            scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario
                    .config
                    .hierarchy_registered_sibling_mixed_support_prob
                    > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_sibling_mixed_support
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_mixed_support
                    == 0;
        coverage.saw_recursive_hierarchy_registered_sibling_mixed_support_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario
                    .config
                    .hierarchy_registered_sibling_mixed_support_prob
                    > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_registered_sibling_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_sibling_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_mixed_support
                    == 0;
        coverage.saw_hierarchy_direct_sibling_parent_cone_instance_routing |=
            scenario.config.hierarchy_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.child_input_bindings_from_instance_outputs > 0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design.metrics.child_input_bindings_from_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing |=
            scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0;
        coverage.saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0;
        coverage.saw_hierarchy_registered_parent_composed_routing |=
            scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    > 0;
        coverage.saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_parent_cone_instances;
        coverage.saw_hierarchy_registered_mixed_support_routing |=
            scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_mixed_support
                    > 0;
        coverage.saw_recursive_hierarchy_registered_mixed_support_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_registered_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_registered_multistage_routing |=
            scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_logic
                    > 0;
        coverage.saw_recursive_hierarchy_registered_multistage_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_registered_multistage_mixed_support_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_registered_multistage_sibling_routing |=
            scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_instance_outputs
                    > 0;
        coverage.saw_recursive_hierarchy_registered_multistage_sibling_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_logic
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_registered_multistage_parent_cone_instance_routing |=
            scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_cone_instances
                    > 0;
        coverage.saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob > 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_instance_outputs
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_instance_outputs
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_cone_instances
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_logic
                    == 0;
        coverage
            .saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing |=
            scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances
                    > 0;
        coverage
            .saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_multistage_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_parent_composed_parent_cone_instance_flop_routing |=
            scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances_through_parent_flops
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances_through_parent_flops
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_cone_instances_through_parent_flops
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing |=
            scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instance_flop_mixed_support
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    == 0;
        coverage
            .saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instance_flop_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_cone_instance_flop_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    == 0;
        coverage.saw_hierarchy_registered_parent_cone_instance_routing |= design
            .metrics
            .child_input_bindings_from_registered_parent_cone_instances
            > 0;
        coverage.saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instance_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_parent_cone_instance_mixed_support;
        coverage.saw_hierarchy_parent_composed_child_inputs |= design
            .metrics
            .child_input_bindings_from_parent_composed_logic
            > 0;
        coverage.saw_hierarchy_mixed_support_child_inputs |=
            scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > 0
                && design.metrics.child_input_bindings_from_mixed_support > 0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0;
        coverage.saw_recursive_hierarchy_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.child_input_bindings_from_mixed_support
                    > design.metrics.top_child_input_bindings_from_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_mixed_support
                    == 0;
        coverage.saw_hierarchy_parent_cone_instance_routing |= design
            .metrics
            .child_input_bindings_from_parent_cone_instances
            > 0;
        coverage.saw_hierarchy_parent_cone_instance_mixed_support_routing |=
            scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instance_mixed_support
                    > 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instance_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_cone_instance_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances_through_parent_flops
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instance_mixed_support
                    == 0;
        coverage.saw_hierarchy_parent_cone_instance_outputs |= design
            .metrics
            .hierarchy_outputs_reaching_parent_cone_instances
            > 0;
        coverage.saw_recursive_hierarchy_parent_cone_instance_outputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances
                    > design.metrics.top_outputs_reaching_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops
                    == 0;
        coverage.saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instance_mixed_support
                    > design
                        .metrics
                        .top_outputs_reaching_parent_cone_instance_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops
                    == 0;
        coverage.saw_hierarchy_parent_cone_instance_flop_outputs |= design
            .metrics
            .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops
            > 0;
        coverage.saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs |= design
            .metrics
            .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops_with_mixed_support
            > 0;
        coverage.saw_recursive_hierarchy_parent_cone_instance_flop_outputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops
                    > design
                        .metrics
                        .top_outputs_reaching_parent_cone_instances_through_parent_flops
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops_with_mixed_support
                    > design
                        .metrics
                        .top_outputs_reaching_parent_cone_instances_through_parent_flops_with_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_multiple_parent_cone_instances_per_parent |=
            design.metrics.max_parent_cone_instances_per_internal_module > 1;
        coverage.saw_recursive_multiple_parent_cone_instances_per_parent |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.max_parent_cone_instances_per_module > 1
                && design.metrics.max_parent_cone_instances_per_internal_module
                    >= scenario.config.max_parent_cone_instances_per_module as usize
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances
                    > design.metrics.top_outputs_reaching_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && scenario.config.max_parent_cone_instances_per_module > 1
                && design.metrics.max_parent_cone_instances_per_internal_module
                    >= scenario.config.max_parent_cone_instances_per_module as usize
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_cone_instances
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances_through_parent_flops
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_recursive_multiple_parent_cone_instances_per_parent_through_flops |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && scenario.config.max_parent_cone_instances_per_module > 1
                && design.metrics.max_parent_cone_instances_per_internal_module
                    >= scenario.config.max_parent_cone_instances_per_module as usize
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops
                    > design
                        .metrics
                        .top_outputs_reaching_parent_cone_instances_through_parent_flops
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances_through_parent_flops
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_cone_instances
                    == 0;
        coverage.saw_hierarchy_parent_local_flops |=
            design.metrics.hierarchy_parent_local_flops > 0;
        coverage.saw_recursive_hierarchy_parent_local_flops |=
            design.metrics.realized_max_leaf_depth > 1
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.internal_module_occurrences_with_local_flops > 0;
        coverage.saw_recursive_hierarchy_depth_3_parent_local_flops |=
            design.metrics.realized_max_leaf_depth >= 3
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.internal_module_occurrences_with_local_flops > 0;
        coverage.saw_recursive_hierarchy_depth_3_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 3
                && design.metrics.child_input_bindings_from_mixed_support
                    > design.metrics.top_child_input_bindings_from_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_3_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 3
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops == 0;
        coverage.saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 3
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_outputs_through_parent_flops
                    > design
                        .metrics
                        .top_parent_port_composed_outputs_through_parent_flops
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage
            .saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 3
                && design
                    .metrics
                    .child_input_bindings_from_stateful_parent_composed_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_stateful_parent_composed_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_4_parent_local_flops |=
            design.metrics.realized_max_leaf_depth >= 4
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.internal_module_occurrences_with_local_flops > 0;
        coverage.saw_recursive_hierarchy_depth_4_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 4
                && design.metrics.child_input_bindings_from_mixed_support
                    > design.metrics.top_child_input_bindings_from_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_4_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 4
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops == 0;
        coverage.saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 4
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_outputs_through_parent_flops
                    > design
                        .metrics
                        .top_parent_port_composed_outputs_through_parent_flops
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage
            .saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 4
                && design
                    .metrics
                    .child_input_bindings_from_stateful_parent_composed_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_stateful_parent_composed_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_5_parent_local_flops |=
            design.metrics.realized_max_leaf_depth >= 5
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.internal_module_occurrences_with_local_flops > 0;
        coverage.saw_recursive_hierarchy_depth_5_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 5
                && design.metrics.child_input_bindings_from_mixed_support
                    > design.metrics.top_child_input_bindings_from_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_5_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 5
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops == 0;
        coverage.saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 5
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_outputs_through_parent_flops
                    > design
                        .metrics
                        .top_parent_port_composed_outputs_through_parent_flops
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage
            .saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 5
                && design
                    .metrics
                    .child_input_bindings_from_stateful_parent_composed_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_stateful_parent_composed_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_6_parent_local_flops |=
            design.metrics.realized_max_leaf_depth >= 6
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.internal_module_occurrences_with_local_flops > 0;
        coverage.saw_recursive_hierarchy_depth_6_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 6
                && design.metrics.child_input_bindings_from_mixed_support
                    > design.metrics.top_child_input_bindings_from_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_6_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 6
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops == 0;
        coverage.saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 6
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_outputs_through_parent_flops
                    > design
                        .metrics
                        .top_parent_port_composed_outputs_through_parent_flops
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage
            .saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 6
                && design
                    .metrics
                    .child_input_bindings_from_stateful_parent_composed_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_stateful_parent_composed_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_7_parent_local_flops |=
            design.metrics.realized_max_leaf_depth >= 7
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.internal_module_occurrences_with_local_flops > 0;
        coverage.saw_recursive_hierarchy_depth_7_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 7
                && design.metrics.child_input_bindings_from_mixed_support
                    > design.metrics.top_child_input_bindings_from_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_depth_7_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 7
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops == 0;
        coverage.saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth >= 7
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_outputs_through_parent_flops
                    > design
                        .metrics
                        .top_parent_port_composed_outputs_through_parent_flops
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage
            .saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth >= 7
                && design
                    .metrics
                    .child_input_bindings_from_stateful_parent_composed_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_stateful_parent_composed_mixed_support
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_hierarchy_three_stage_registered_parent_composed_chain |=
            design.metrics.realized_max_leaf_depth > 1
                && design
                    .metrics
                    .child_input_bindings_from_registered_three_stage_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_registered_three_stage_parent_composed_logic
                && design.metrics.hierarchy_parent_cone_instances == 0;
        coverage.saw_recursive_parent_cone_helper_budget_5 |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_parent_cone_instance_prob > 0.0
                && scenario.config.max_parent_cone_instances_per_module >= 5
                && design.metrics.max_parent_cone_instances_per_internal_module >= 5
                && design.metrics.hierarchy_parent_cone_instances
                    > design.metrics.top_parent_cone_instances;
        coverage.saw_recursive_hierarchy_canonical_module_signature_diversity |=
            design.metrics.realized_max_leaf_depth > 1
                && design.metrics.canonical_module_signatures.len() == design.metrics.num_modules
                && design
                    .metrics
                    .canonical_module_signatures
                    .iter()
                    .all(|sig| *sig != 0)
                && design.metrics.num_distinct_module_signatures >= 2;
        coverage.saw_design_with_structurally_duplicate_modules |=
            design.metrics.num_structurally_duplicate_module_pairs > 0
                && design.metrics.num_distinct_module_signatures < design.metrics.num_modules;
        coverage.saw_recursive_hierarchy_module_dedup_active |=
            scenario.config.hierarchy_module_dedup
                && design.metrics.num_modules >= 2
                && design.metrics.num_structurally_duplicate_module_pairs == 0
                && design.metrics.num_distinct_module_signatures == design.metrics.num_modules;
        coverage.saw_width_parameterized_design |= scenario.config.width_parameterization_prob
            > 0.0
            && design.metrics.num_width_parameterized_modules > 0
            && design.metrics.num_param_override_instances > 0;
        coverage.saw_packed_aggregate_design |=
            scenario.config.aggregate_prob > 0.0 && design.metrics.num_packed_aggregate_modules > 0;
        coverage.saw_inferrable_memory_design |=
            scenario.config.memory_prob > 0.0 && design.metrics.num_memory_modules > 0;
        coverage.saw_fsm_design |=
            scenario.config.fsm_prob > 0.0 && design.metrics.num_fsm_modules > 0;
        coverage.saw_mealy_fsm_design |=
            scenario.config.fsm_mealy_prob > 0.0 && design.metrics.num_mealy_fsm_modules > 0;
        coverage.saw_array_packed_aggregate_design |= scenario.config.aggregate_array_prob > 0.0
            && design.metrics.num_array_packed_aggregate_modules > 0;
        coverage.saw_memory_fsm_interplay_design |= scenario.config.memory_prob > 0.0
            && scenario.config.fsm_prob > 0.0
            && design.metrics.num_memory_modules > 0
            && design.metrics.num_fsm_modules > 0;
        coverage.saw_recursive_hierarchy |= design.metrics.realized_max_leaf_depth > 1;
        coverage.saw_per_depth_branching_metrics |=
            design.metrics.avg_child_instances_by_parent_depth.len() > 1;
        coverage.saw_mixed_leaf_depth_hierarchy |=
            design.metrics.realized_min_leaf_depth < design.metrics.realized_max_leaf_depth;
        coverage.saw_hierarchy_parent_composition |=
            design.metrics.hierarchy_parent_composed_outputs > 0;
        coverage.saw_hierarchy_parent_port_composed_outputs |=
            design.metrics.hierarchy_parent_port_composed_outputs > 0;
        coverage.saw_recursive_hierarchy_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && scenario.config.hierarchy_parent_flop_prob == 0.0
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_output_fraction
                    > 0.0
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops == 0
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_stateful_parent_port_composed_outputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design.metrics.hierarchy_parent_composed_outputs
                    > design.metrics.top_parent_composed_outputs
                && design.metrics.hierarchy_parent_port_composed_outputs
                    > design.metrics.top_parent_port_composed_outputs
                && design
                    .metrics
                    .hierarchy_parent_port_composed_outputs_through_parent_flops
                    > design
                        .metrics
                        .top_parent_port_composed_outputs_through_parent_flops
                && design
                    .metrics
                    .hierarchy_parent_port_composed_parent_flop_output_fraction
                    > 0.0
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .hierarchy_outputs_reaching_parent_cone_instances
                    == 0;
        coverage.saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs |=
            design.metrics.realized_max_leaf_depth > 1
                && scenario.config.hierarchy_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_sibling_route_prob == 0.0
                && scenario.config.hierarchy_registered_child_input_cone_prob == 0.0
                && scenario.config.hierarchy_child_input_cone_prob > 0.0
                && scenario.config.hierarchy_parent_cone_instance_prob == 0.0
                && scenario.config.hierarchy_parent_flop_prob > 0.0
                && design.metrics.hierarchy_parent_cone_instances == 0
                && design
                    .metrics
                    .child_input_bindings_from_parent_cone_instances
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_instance_outputs
                    == 0
                && design
                    .metrics
                    .child_input_bindings_from_registered_parent_composed_logic
                    == 0
                && design.metrics.hierarchy_parent_local_flops > design.metrics.top_local_flops
                && design
                    .metrics
                    .child_input_bindings_from_parent_composed_logic
                    > design
                        .metrics
                        .top_child_input_bindings_from_parent_composed_logic
                && design
                    .metrics
                    .child_input_bindings_from_stateful_parent_composed_mixed_support
                    > design
                        .metrics
                        .top_child_input_bindings_from_stateful_parent_composed_mixed_support
                && design
                    .metrics
                    .stateful_parent_composed_mixed_support_child_input_binding_fraction
                    > 0.0;
        for module in &design.modules {
            accumulate_module_coverage(&mut coverage, &module.metrics);
        }
    }

    coverage
}

fn merge_tool_summary(dst: &mut ToolSummary, src: &ToolSummary) {
    dst.verilator_passed += src.verilator_passed;
    dst.verilator_failed += src.verilator_failed;
    dst.yosys_without_abc_passed += src.yosys_without_abc_passed;
    dst.yosys_without_abc_failed += src.yosys_without_abc_failed;
    dst.yosys_with_abc_passed += src.yosys_with_abc_passed;
    dst.yosys_with_abc_failed += src.yosys_with_abc_failed;
    dst.iverilog_compile_passed += src.iverilog_compile_passed;
    dst.iverilog_compile_failed += src.iverilog_compile_failed;
    dst.sv2v_passed += src.sv2v_passed;
    dst.sv2v_failed += src.sv2v_failed;
    dst.slang_passed += src.slang_passed;
    dst.slang_failed += src.slang_failed;
    for (&tool, counts) in &src.acceptance {
        dst.acceptance.entry(tool).or_default().merge(counts);
    }
    if let Some(from) = &src.netlist_equiv {
        dst.netlist_equiv
            .get_or_insert_with(NetlistEquivSummary::default)
            .merge(from);
    }
}

fn merge_coverage(dst: &mut CoverageSummary, src: &CoverageSummary) {
    dst.construction_strategies
        .extend(src.construction_strategies.iter().cloned());
    dst.identity_modes
        .extend(src.identity_modes.iter().cloned());
    dst.factorization_levels
        .extend(src.factorization_levels.iter().cloned());
    dst.share_prob_values
        .extend(src.share_prob_values.iter().cloned());
    dst.hierarchy_depths
        .extend(src.hierarchy_depths.iter().cloned());
    dst.hierarchy_leaf_module_counts
        .extend(src.hierarchy_leaf_module_counts.iter().cloned());
    dst.hierarchy_child_instance_counts
        .extend(src.hierarchy_child_instance_counts.iter().cloned());
    dst.hierarchy_child_source_modes
        .extend(src.hierarchy_child_source_modes.iter().cloned());
    dst.hierarchy_child_instance_override_profiles.extend(
        src.hierarchy_child_instance_override_profiles
            .iter()
            .cloned(),
    );
    dst.gate_categories
        .extend(src.gate_categories.iter().cloned());
    dst.gate_kinds.extend(src.gate_kinds.iter().cloned());
    dst.knob_attempts_seen
        .extend(src.knob_attempts_seen.iter().cloned());
    dst.knob_fires_seen
        .extend(src.knob_fires_seen.iter().cloned());
    dst.saw_hierarchy_design |= src.saw_hierarchy_design;
    dst.saw_multifile_design |= src.saw_multifile_design;
    dst.saw_instance_module |= src.saw_instance_module;
    dst.saw_instance_output_node |= src.saw_instance_output_node;
    dst.saw_reused_child_definition |= src.saw_reused_child_definition;
    dst.saw_underinstantiated_library |= src.saw_underinstantiated_library;
    dst.saw_on_demand_child_sourcing |= src.saw_on_demand_child_sourcing;
    dst.saw_profiled_child_interface_synthesis |= src.saw_profiled_child_interface_synthesis;
    dst.saw_hierarchy_sibling_routing |= src.saw_hierarchy_sibling_routing;
    dst.saw_hierarchy_registered_sibling_routing |= src.saw_hierarchy_registered_sibling_routing;
    dst.saw_hierarchy_registered_sibling_mixed_support_routing |=
        src.saw_hierarchy_registered_sibling_mixed_support_routing;
    dst.saw_recursive_hierarchy_registered_sibling_mixed_support_routing |=
        src.saw_recursive_hierarchy_registered_sibling_mixed_support_routing;
    dst.saw_hierarchy_direct_sibling_parent_cone_instance_routing |=
        src.saw_hierarchy_direct_sibling_parent_cone_instance_routing;
    dst.saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing |=
        src.saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing;
    dst.saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing |=
        src.saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing;
    dst.saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing |=
        src.saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing;
    dst.saw_hierarchy_registered_parent_composed_routing |=
        src.saw_hierarchy_registered_parent_composed_routing;
    dst.saw_hierarchy_registered_mixed_support_routing |=
        src.saw_hierarchy_registered_mixed_support_routing;
    dst.saw_recursive_hierarchy_registered_mixed_support_routing |=
        src.saw_recursive_hierarchy_registered_mixed_support_routing;
    dst.saw_hierarchy_registered_multistage_routing |=
        src.saw_hierarchy_registered_multistage_routing;
    dst.saw_recursive_hierarchy_registered_multistage_routing |=
        src.saw_recursive_hierarchy_registered_multistage_routing;
    dst.saw_recursive_hierarchy_registered_multistage_mixed_support_routing |=
        src.saw_recursive_hierarchy_registered_multistage_mixed_support_routing;
    dst.saw_hierarchy_registered_multistage_sibling_routing |=
        src.saw_hierarchy_registered_multistage_sibling_routing;
    dst.saw_recursive_hierarchy_registered_multistage_sibling_routing |=
        src.saw_recursive_hierarchy_registered_multistage_sibling_routing;
    dst.saw_hierarchy_registered_multistage_parent_cone_instance_routing |=
        src.saw_hierarchy_registered_multistage_parent_cone_instance_routing;
    dst.saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing |=
        src.saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing;
    dst.saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing |=
        src.saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing;
    dst.saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing |=
        src.saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing;
    dst.saw_hierarchy_parent_composed_parent_cone_instance_flop_routing |=
        src.saw_hierarchy_parent_composed_parent_cone_instance_flop_routing;
    dst.saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing |=
        src.saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing;
    dst.saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing |=
        src.saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing;
    dst.saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing |=
        src.saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing;
    dst.saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing |=
        src.saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing;
    dst.saw_hierarchy_registered_parent_cone_instance_routing |=
        src.saw_hierarchy_registered_parent_cone_instance_routing;
    dst.saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing |=
        src.saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing;
    dst.saw_hierarchy_parent_composed_child_inputs |=
        src.saw_hierarchy_parent_composed_child_inputs;
    dst.saw_hierarchy_mixed_support_child_inputs |= src.saw_hierarchy_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_mixed_support_child_inputs;
    dst.saw_hierarchy_parent_cone_instance_routing |=
        src.saw_hierarchy_parent_cone_instance_routing;
    dst.saw_hierarchy_parent_cone_instance_mixed_support_routing |=
        src.saw_hierarchy_parent_cone_instance_mixed_support_routing;
    dst.saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing |=
        src.saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing;
    dst.saw_hierarchy_parent_cone_instance_outputs |=
        src.saw_hierarchy_parent_cone_instance_outputs;
    dst.saw_recursive_hierarchy_parent_cone_instance_outputs |=
        src.saw_recursive_hierarchy_parent_cone_instance_outputs;
    dst.saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs |=
        src.saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs;
    dst.saw_hierarchy_parent_cone_instance_flop_outputs |=
        src.saw_hierarchy_parent_cone_instance_flop_outputs;
    dst.saw_recursive_hierarchy_parent_cone_instance_flop_outputs |=
        src.saw_recursive_hierarchy_parent_cone_instance_flop_outputs;
    dst.saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs |=
        src.saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs;
    dst.saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs |=
        src.saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs;
    dst.saw_multiple_parent_cone_instances_per_parent |=
        src.saw_multiple_parent_cone_instances_per_parent;
    dst.saw_recursive_multiple_parent_cone_instances_per_parent |=
        src.saw_recursive_multiple_parent_cone_instances_per_parent;
    dst.saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs |=
        src.saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs;
    dst.saw_recursive_multiple_parent_cone_instances_per_parent_through_flops |=
        src.saw_recursive_multiple_parent_cone_instances_per_parent_through_flops;
    dst.saw_hierarchy_parent_local_flops |= src.saw_hierarchy_parent_local_flops;
    dst.saw_recursive_hierarchy |= src.saw_recursive_hierarchy;
    dst.saw_per_depth_branching_metrics |= src.saw_per_depth_branching_metrics;
    dst.saw_mixed_leaf_depth_hierarchy |= src.saw_mixed_leaf_depth_hierarchy;
    dst.saw_hierarchy_parent_composition |= src.saw_hierarchy_parent_composition;
    dst.saw_hierarchy_parent_port_composed_outputs |=
        src.saw_hierarchy_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_stateful_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_stateful_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_parent_local_flops |=
        src.saw_recursive_hierarchy_parent_local_flops;
    dst.saw_recursive_hierarchy_depth_3_parent_local_flops |=
        src.saw_recursive_hierarchy_depth_3_parent_local_flops;
    dst.saw_recursive_hierarchy_depth_3_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_3_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_3_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_3_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_4_parent_local_flops |=
        src.saw_recursive_hierarchy_depth_4_parent_local_flops;
    dst.saw_recursive_hierarchy_depth_4_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_4_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_4_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_4_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_5_parent_local_flops |=
        src.saw_recursive_hierarchy_depth_5_parent_local_flops;
    dst.saw_recursive_hierarchy_depth_5_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_5_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_5_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_5_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_6_parent_local_flops |=
        src.saw_recursive_hierarchy_depth_6_parent_local_flops;
    dst.saw_recursive_hierarchy_depth_6_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_6_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_6_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_6_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_7_parent_local_flops |=
        src.saw_recursive_hierarchy_depth_7_parent_local_flops;
    dst.saw_recursive_hierarchy_depth_7_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_7_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_depth_7_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_7_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs |=
        src.saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs;
    dst.saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs |=
        src.saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs;
    dst.saw_recursive_hierarchy_three_stage_registered_parent_composed_chain |=
        src.saw_recursive_hierarchy_three_stage_registered_parent_composed_chain;
    dst.saw_recursive_parent_cone_helper_budget_5 |= src.saw_recursive_parent_cone_helper_budget_5;
    dst.saw_recursive_hierarchy_canonical_module_signature_diversity |=
        src.saw_recursive_hierarchy_canonical_module_signature_diversity;
    dst.saw_design_with_structurally_duplicate_modules |=
        src.saw_design_with_structurally_duplicate_modules;
    dst.saw_recursive_hierarchy_module_dedup_active |=
        src.saw_recursive_hierarchy_module_dedup_active;
    dst.saw_width_parameterized_design |= src.saw_width_parameterized_design;
    dst.saw_packed_aggregate_design |= src.saw_packed_aggregate_design;
    dst.saw_inferrable_memory_design |= src.saw_inferrable_memory_design;
    dst.saw_fsm_design |= src.saw_fsm_design;
    dst.saw_mealy_fsm_design |= src.saw_mealy_fsm_design;
    dst.saw_sync_reset_flops |= src.saw_sync_reset_flops;
    dst.saw_active_high_async_reset_flops |= src.saw_active_high_async_reset_flops;
    dst.saw_falling_edge_flops |= src.saw_falling_edge_flops;
    dst.saw_resetless_flops |= src.saw_resetless_flops;
    dst.saw_enabled_flops |= src.saw_enabled_flops;
    dst.saw_operand_duplication |= src.saw_operand_duplication;
    dst.saw_mux_arm_duplication |= src.saw_mux_arm_duplication;
    dst.saw_array_packed_aggregate_design |= src.saw_array_packed_aggregate_design;
    dst.saw_memory_fsm_interplay_design |= src.saw_memory_fsm_interplay_design;
    dst.saw_sv_version_targeted_acceptance |= src.saw_sv_version_targeted_acceptance;
    dst.saw_sv_version_2012_targeted_acceptance |= src.saw_sv_version_2012_targeted_acceptance;
    dst.saw_sv_version_2017_targeted_acceptance |= src.saw_sv_version_2017_targeted_acceptance;
    dst.saw_sv_version_2023_targeted_acceptance |= src.saw_sv_version_2023_targeted_acceptance;
    dst.saw_sv_version_2023_soft_union_upopt |= src.saw_sv_version_2023_soft_union_upopt;
    dst.saw_combinational_function_emit |= src.saw_combinational_function_emit;
    dst.saw_generate_loop_emit |= src.saw_generate_loop_emit;
    dst.saw_combinational_task_emit |= src.saw_combinational_task_emit;
    dst.saw_cone_function_emit |= src.saw_cone_function_emit;
    dst.saw_multi_output_task_emit |= src.saw_multi_output_task_emit;
    dst.saw_mux_if_emit |= src.saw_mux_if_emit;
    dst.saw_case_mux_if_emit |= src.saw_case_mux_if_emit;
    dst.saw_casez_mux_if_emit |= src.saw_casez_mux_if_emit;
    dst.saw_nested_generate_loop_emit |= src.saw_nested_generate_loop_emit;
    dst.saw_structured_gate_with_no_static_fold |= src.saw_structured_gate_with_no_static_fold;
    dst.saw_static_fold |= src.saw_static_fold;
    dst.saw_slice_read_source |= src.saw_slice_read_source;
    dst.saw_unique_case_qualifier |= src.saw_unique_case_qualifier;
    dst.saw_priority_case_qualifier |= src.saw_priority_case_qualifier;
    dst.saw_case_qualifier_beside_if_chain |= src.saw_case_qualifier_beside_if_chain;
    // `EMIT-SURFACE-INTERACTION-GATE.3` — the three co-occurrence facts union like
    // every sibling fact; the achieved-strength scalar takes the max.
    dst.saw_multi_surface_emit_interaction |= src.saw_multi_surface_emit_interaction;
    dst.saw_all_emit_surfaces_in_one_module |= src.saw_all_emit_surfaces_in_one_module;
    dst.saw_all_emit_surfaces_with_version_gated_in_one_module |=
        src.saw_all_emit_surfaces_with_version_gated_in_one_module;
    dst.max_distinct_emit_surfaces = dst
        .max_distinct_emit_surfaces
        .max(src.max_distinct_emit_surfaces);
    dst.saw_design_with_cross_simulator_agreement |= src.saw_design_with_cross_simulator_agreement;
    dst.saw_acceptance_divergence |= src.saw_acceptance_divergence;
    dst.saw_multi_clock_design |= src.saw_multi_clock_design;
    dst.saw_cdc_2_flop_synchronizer |= src.saw_cdc_2_flop_synchronizer;
    dst.saw_cdc_nflop_synchronizer |= src.saw_cdc_nflop_synchronizer;
    dst.saw_comb_only_module |= src.saw_comb_only_module;
    dst.saw_sequential_module |= src.saw_sequential_module;
    dst.saw_priority_encoder |= src.saw_priority_encoder;
    dst.saw_comb_mux_one_hot |= src.saw_comb_mux_one_hot;
    dst.saw_comb_mux_encoded |= src.saw_comb_mux_encoded;
    dst.saw_case_mux |= src.saw_case_mux;
    dst.saw_casez_mux |= src.saw_casez_mux;
    dst.saw_for_fold |= src.saw_for_fold;
    dst.saw_variable_shift |= src.saw_variable_shift;
    dst.saw_flop_mux_one_hot |= src.saw_flop_mux_one_hot;
    dst.saw_flop_mux_encoded |= src.saw_flop_mux_encoded;
    dst.saw_semantic_gate_merge |= src.saw_semantic_gate_merge;
    dst.saw_flop_merge |= src.saw_flop_merge;
}

fn seed_scenario_coverage(coverage: &mut CoverageSummary, scenario: &Scenario) {
    coverage
        .construction_strategies
        .insert(construction_strategy_slug(scenario.config.construction_strategy).to_string());
    coverage
        .identity_modes
        .insert(identity_mode_slug(scenario.config.identity_mode).to_string());
    coverage
        .factorization_levels
        .insert(factorization_level_slug(scenario.config.factorization_level).to_string());
    coverage
        .share_prob_values
        .insert(share_prob_label(scenario.config.share_prob));
    if let Some((min_depth, max_depth)) = scenario.config.effective_hierarchy_depth_range() {
        let depth_label = if min_depth == max_depth {
            min_depth.to_string()
        } else {
            format!("{min_depth}:{max_depth}")
        };
        coverage.hierarchy_depths.insert(depth_label);
        coverage.hierarchy_child_source_modes.insert(
            hierarchy_child_source_mode_slug(scenario.config.hierarchy_child_source_mode)
                .to_string(),
        );
        coverage
            .hierarchy_leaf_module_counts
            .insert(scenario.config.num_leaf_modules.to_string());
        if let Some((min_instances, max_instances)) =
            scenario.config.effective_child_instance_range()
        {
            let child_label = if min_instances == max_instances {
                min_instances.to_string()
            } else {
                format!("{min_instances}:{max_instances}")
            };
            coverage.hierarchy_child_instance_counts.insert(child_label);
        }
        if let Some(profile) = child_instances_override_profile_label(
            &scenario.config.child_instances_per_module_by_depth,
        ) {
            coverage
                .hierarchy_child_instance_override_profiles
                .insert(profile);
        }
    }
}

fn hierarchy_child_source_mode_slug(mode: HierarchyChildSourceMode) -> &'static str {
    match mode {
        HierarchyChildSourceMode::Library => "library",
        HierarchyChildSourceMode::OnDemand => "on-demand",
    }
}

fn child_instances_override_profile_label(overrides: &BTreeMap<u32, CountRange>) -> Option<String> {
    if overrides.is_empty() {
        None
    } else {
        Some(
            overrides
                .iter()
                .map(|(depth, range)| format!("{depth}={}:{}", range.min, range.max))
                .collect::<Vec<_>>()
                .join(","),
        )
    }
}

fn accumulate_metrics(aggregate: &mut AggregateMetrics, metrics: &Metrics) {
    aggregate.modules += 1;
    aggregate.total_nodes += metrics.num_nodes;
    aggregate.total_gates += metrics.num_gates;
    aggregate.total_flops += metrics.num_flops;
    aggregate.total_sync_reset_flops += metrics.num_sync_reset_flops;
    aggregate.total_active_high_async_reset_flops += metrics.num_active_high_async_reset_flops;
    aggregate.total_falling_edge_flops += metrics.num_falling_edge_flops;
    aggregate.total_resetless_flops += metrics.num_resetless_flops;
    aggregate.total_enabled_flops += metrics.num_enabled_flops;
    aggregate.total_shared_nodes += metrics.num_shared_nodes;
    aggregate.total_priority_encoder_blocks += u64::from(metrics.num_priority_encoder_blocks);
    aggregate.total_comb_muxes_one_hot += u64::from(metrics.num_comb_muxes_one_hot);
    aggregate.total_comb_muxes_encoded += u64::from(metrics.num_comb_muxes_encoded);
    aggregate.total_case_mux_blocks += u64::from(metrics.num_case_mux_blocks);
    aggregate.total_casez_mux_blocks += u64::from(metrics.num_casez_mux_blocks);
    aggregate.total_for_fold_blocks += u64::from(metrics.num_for_fold_blocks);
    aggregate.total_semantic_gates_merged += u64::from(metrics.semantic_gates_merged);
    aggregate.total_flops_merged += u64::from(metrics.flops_merged);
    aggregate.total_fsms_merged += u64::from(metrics.fsms_merged);

    merge_usize_count_map_into_u64(&mut aggregate.gates_by_kind, &metrics.gates_by_kind);
    merge_count_map(
        &mut aggregate.knob_roll_attempts,
        &metrics.knob_roll_attempts,
    );
    merge_count_map(&mut aggregate.knob_roll_fires, &metrics.knob_roll_fires);
}

/// `TRUST-HARDENING.8c` — stays `None`, and off the wire, until a unit carries the column.
fn accumulate_netlist_equiv(summary: &mut ToolSummary, report: Option<&NetlistEquivReport>) {
    if let Some(report) = report {
        summary
            .netlist_equiv
            .get_or_insert_with(NetlistEquivSummary::default)
            .add(report);
    }
}

fn accumulate_tool_summary(
    summary: &mut ToolSummary,
    verilator: Option<&ToolInvocation>,
    yosys: &[ToolInvocation],
    iverilog_compile: Option<&ToolInvocation>,
    sv2v: Option<&ToolInvocation>,
    slang: Option<&ToolInvocation>,
) {
    let yosys_plan = |name| yosys.iter().find(|invocation| invocation.tool == name);
    for (tool, invocation) in [
        ("verilator", verilator),
        ("yosys-without-abc", yosys_plan("yosys-without-abc")),
        ("yosys-with-abc", yosys_plan("yosys-with-abc")),
        ("iverilog-compile", iverilog_compile),
        ("sv2v", sv2v),
        ("slang", slang),
    ] {
        summary
            .acceptance
            .entry(tool)
            .or_default()
            .record(invocation);
    }
    if let Some(verilator) = verilator {
        if verilator.success {
            summary.verilator_passed += 1;
        } else {
            summary.verilator_failed += 1;
        }
    }
    for yosys in yosys {
        match yosys.tool.as_str() {
            "yosys-without-abc" => {
                if yosys.success {
                    summary.yosys_without_abc_passed += 1;
                } else {
                    summary.yosys_without_abc_failed += 1;
                }
            }
            "yosys-with-abc" => {
                if yosys.success {
                    summary.yosys_with_abc_passed += 1;
                } else {
                    summary.yosys_with_abc_failed += 1;
                }
            }
            _ => {}
        }
    }
    if let Some(iverilog_compile) = iverilog_compile {
        if iverilog_compile.success {
            summary.iverilog_compile_passed += 1;
        } else {
            summary.iverilog_compile_failed += 1;
        }
    }
    if let Some(sv2v) = sv2v {
        if sv2v.success {
            summary.sv2v_passed += 1;
        } else {
            summary.sv2v_failed += 1;
        }
    }
    if let Some(slang) = slang {
        if slang.success {
            summary.slang_passed += 1;
        } else {
            summary.slang_failed += 1;
        }
    }
}

fn accumulate_module_coverage(coverage: &mut CoverageSummary, metrics: &Metrics) {
    coverage.saw_sync_reset_flops |= metrics.num_sync_reset_flops > 0;
    coverage.saw_active_high_async_reset_flops |= metrics.num_active_high_async_reset_flops > 0;
    coverage.saw_falling_edge_flops |= metrics.num_falling_edge_flops > 0;
    coverage.saw_resetless_flops |= metrics.num_resetless_flops > 0;
    coverage.saw_enabled_flops |= metrics.num_enabled_flops > 0;
    if metrics.num_flops == 0 {
        coverage.saw_comb_only_module = true;
    } else {
        coverage.saw_sequential_module = true;
    }

    coverage.saw_instance_module |= metrics.num_instances > 0;
    coverage.saw_instance_output_node |= metrics.num_instance_outputs > 0;
    coverage.saw_priority_encoder |= metrics.num_priority_encoder_blocks > 0;
    coverage.saw_comb_mux_one_hot |= metrics.num_comb_muxes_one_hot > 0;
    coverage.saw_comb_mux_encoded |= metrics.num_comb_muxes_encoded > 0;
    coverage.saw_case_mux |= metrics.num_case_mux_blocks > 0;
    coverage.saw_casez_mux |= metrics.num_casez_mux_blocks > 0;
    coverage.saw_for_fold |= metrics.num_for_fold_blocks > 0;
    coverage.saw_variable_shift |= metrics.num_variable_shift_gates > 0;
    coverage.saw_operand_duplication |= metrics.num_operator_gates_with_duplicate_operands > 0;
    coverage.saw_mux_arm_duplication |= metrics.num_muxes_degenerate > 0;
    coverage.saw_flop_mux_one_hot |= metrics.flops_mux_one_hot > 0;
    coverage.saw_flop_mux_encoded |= metrics.flops_mux_encoded > 0;
    coverage.saw_semantic_gate_merge |= metrics.semantic_gates_merged > 0;
    coverage.saw_flop_merge |= metrics.flops_merged > 0;

    for gate_kind in metrics.gates_by_kind.keys() {
        coverage.gate_kinds.insert(gate_kind.clone());
        coverage
            .gate_categories
            .insert(gate_kind_category(gate_kind).to_string());
    }
    for knob in metrics.knob_roll_attempts.keys() {
        coverage.knob_attempts_seen.insert(knob.clone());
    }
    for knob in metrics.knob_roll_fires.keys() {
        coverage.knob_fires_seen.insert(knob.clone());
    }
}

fn summarize_share_sweep(scenarios: &[ScenarioReport]) -> ShareSweepSummary {
    let mut summary = ShareSweepSummary::default();
    for scenario in scenarios {
        let share_prob = share_prob_label(scenario.config.share_prob);
        let bucket = summary.buckets.entry(share_prob).or_default();
        bucket.scenarios += 1;
        bucket.modules += scenario.aggregate.modules;
        bucket.total_nodes += scenario.aggregate.total_nodes;
        bucket.total_shared_nodes += scenario.aggregate.total_shared_nodes;
    }
    for bucket in summary.buckets.values_mut() {
        if bucket.modules > 0 {
            bucket.avg_nodes_per_module = bucket.total_nodes as f64 / bucket.modules as f64;
        }
        if bucket.total_nodes > 0 {
            bucket.shared_node_fraction =
                bucket.total_shared_nodes as f64 / bucket.total_nodes as f64;
        }
    }
    summary
}

fn required_scenario_gate_kinds(scenario_set: ScenarioSet) -> Option<&'static [&'static str]> {
    match scenario_set {
        ScenarioSet::SignedOperators => Some(&[
            "signed_resize",
            "signed_lt",
            "ashl",
            "ashr",
            "signed_add",
            "signed_sub",
            "signed_mul",
            "signed_neg",
        ]),
        ScenarioSet::GuardedArithmetic => Some(&["guarded_div", "guarded_rem", "square", "cube"]),
        ScenarioSet::ExtendedLogic => Some(&[
            "logical_and",
            "logical_or",
            "red_nand",
            "red_nor",
            "red_xnor",
            "xnor",
            "case_eq",
            "case_neq",
        ]),
        _ => None,
    }
}

fn missing_gate_kinds(
    scenario: &str,
    coverage: &CoverageSummary,
    required_kinds: &[&str],
) -> Vec<String> {
    required_kinds
        .iter()
        .filter(|kind| !coverage.gate_kinds.contains(**kind))
        .map(|kind| format!("{scenario} never retained {kind}"))
        .collect()
}

fn memory_form_retained(form: MemoryForm, metrics: &Metrics) -> bool {
    let expected = match form {
        MemoryForm::AsyncRead => [1, 0, 0],
        MemoryForm::ByteWrite => [0, 1, 0],
        MemoryForm::TrueDualPort => [0, 0, 1],
        MemoryForm::Legacy => return false,
    };
    metrics.num_memories == 1
        && [
            metrics.num_async_read_memories,
            metrics.num_byte_write_memories,
            metrics.num_true_dual_port_memories,
        ] == expected
}

fn memory_form_coverage_gaps(scenarios: &[ScenarioReport]) -> Vec<String> {
    let mut gaps = Vec::new();
    for (strategy, form, name) in memory_form_cases() {
        let report = scenarios.iter().find(|report| {
            report.config.construction_strategy == strategy && report.config.memory_form == form
        });
        if report.is_none_or(|report| {
            report.modules.is_empty()
                || report
                    .modules
                    .iter()
                    .any(|module| !memory_form_retained(form, &module.metrics))
        }) {
            gaps.push(format!(
                "{} must retain one {name} memory per module",
                strategy_slug(strategy)
            ));
        }
    }
    gaps
}

fn instance_array_coverage_gaps(seed: u64, scenarios: &[ScenarioReport]) -> Vec<String> {
    emission_count_gaps(
        instance_array_cases(seed),
        scenarios,
        ("array declarations", "elements"),
        "design",
        |report| {
            let metrics = &report.designs.first()?.metrics;
            Some((
                metrics.num_emitted_instance_arrays,
                metrics.num_emitted_instance_array_elements,
            ))
        },
    )
}

fn gate_primitive_coverage_gaps(seed: u64, scenarios: &[ScenarioReport]) -> Vec<String> {
    emission_count_gaps(
        gate_primitive_cases(seed),
        scenarios,
        ("primitive declarations", "lanes"),
        "module",
        |report| {
            let metrics = &report.modules.first()?.metrics;
            Some((
                metrics.num_emitted_gate_primitives,
                metrics.num_elaborated_gate_primitive_lanes,
            ))
        },
    )
}

fn no_port_module_coverage_gaps(seed: u64, scenarios: &[ScenarioReport]) -> Vec<String> {
    emission_count_gaps(
        no_port_module_cases(seed),
        scenarios,
        ("portless module headers", "portless instances"),
        "artifact",
        |report| {
            if let Some(design) = report.designs.first() {
                Some((
                    design.metrics.num_emitted_no_port_module_headers,
                    design.metrics.num_emitted_no_port_instances,
                ))
            } else {
                let metrics = &report.modules.first()?.metrics;
                Some((
                    metrics.num_emitted_no_port_module_headers,
                    metrics.num_emitted_no_port_instances,
                ))
            }
        },
    )
}

fn defparam_coverage_gaps(seed: u64, scenarios: &[ScenarioReport]) -> Vec<String> {
    emission_count_gaps(
        defparam_cases(seed),
        scenarios,
        ("defparam statements", "instance arrays"),
        "design",
        |report| {
            let metrics = &report.designs.first()?.metrics;
            Some((
                metrics.num_emitted_defparam_overrides,
                metrics.num_emitted_instance_arrays,
            ))
        },
    )
}

fn hierarchy_syntax_counts<'a>(
    modules: impl IntoIterator<Item = &'a Metrics>,
) -> HierarchySyntaxCounts {
    let mut counts = HierarchySyntaxCounts::default();
    for m in modules {
        counts.output_ifs += m.num_emitted_output_generate_ifs;
        counts.output_cases += m.num_emitted_output_generate_cases;
        counts.inline_genvars += m.num_emitted_inline_genvars;
        counts.bare_constructs += m.num_emitted_bare_generate_constructs;
        counts.non_ansi_headers += m.num_emitted_non_ansi_port_headers;
        counts.named_overrides += m.num_emitted_named_param_overrides;
        counts.positional_overrides += m.num_emitted_positional_param_overrides;
        counts.implicit_connections += m.num_emitted_implicit_named_connections;
        counts.wildcard_connections += m.num_emitted_wildcard_connections;
        counts.positional_connections += m.num_emitted_positional_connections;
        counts.open_positional_connections += m.num_emitted_open_positional_connections;
    }
    counts
}

fn first_hierarchy_syntax_counts(report: &ScenarioReport) -> Option<HierarchySyntaxCounts> {
    if let Some(design) = report.designs.first() {
        return Some(hierarchy_syntax_counts(
            design.modules.iter().map(|m| &m.metrics),
        ));
    }
    let module = report.modules.first()?;
    Some(hierarchy_syntax_counts(std::iter::once(&module.metrics)))
}

fn hierarchy_syntax_gaps(seed: u64, scenarios: &[ScenarioReport]) -> Vec<String> {
    hierarchy_syntax_cases(seed)
        .into_iter()
        .filter_map(|case| {
            let actual = scenarios
                .iter()
                .find(|report| report.name == case.name)
                .and_then(first_hierarchy_syntax_counts);
            (actual != Some(case.counts)).then(|| {
                format!(
                    "{} expects {:?}, observed {actual:?}",
                    case.name, case.counts
                )
            })
        })
        .collect()
}

trait EmissionCounts: Default + PartialEq + std::fmt::Debug {
    fn add_metrics(&mut self, metrics: &Metrics);
    fn add_source(&mut self, source: &str);
}

impl EmissionCounts for DataTypeCounts {
    fn add_metrics(&mut self, metrics: &Metrics) {
        self.fsm_enums += metrics.num_emitted_fsm_state_enums;
        self.case_enums += metrics.num_emitted_case_result_enums;
        self.bit_outputs += metrics.num_emitted_two_state_output_ports;
        self.direct_arrays += metrics.num_emitted_direct_packed_array_ports;
        self.output_unions += metrics.num_emitted_packed_output_unions;
        for (keyword, count) in &metrics.native_integer_output_ports_by_type {
            *self.integer_outputs.entry(keyword.clone()).or_default() += count;
        }
    }

    fn add_source(&mut self, source: &str) {
        for line in source.lines() {
            let mut words = line.split_whitespace();
            match (words.next(), words.next(), words.next()) {
                (Some("typedef"), Some("enum"), Some("logic")) => self.fsm_enums += 1,
                (Some("enum"), Some("logic"), _) => self.case_enums += 1,
                (Some("output"), Some("bit"), _) => self.bit_outputs += 1,
                (Some("input" | "output"), Some("logic"), Some(ranges))
                    if ranges.contains("][") =>
                {
                    self.direct_arrays += 1;
                }
                (
                    Some("output"),
                    Some(keyword @ ("byte" | "shortint" | "int" | "longint" | "integer")),
                    Some("unsigned"),
                ) => {
                    *self.integer_outputs.entry(keyword.to_owned()).or_default() += 1;
                }
                (Some("union"), Some("packed"), Some("{")) => self.output_unions += 1,
                _ => {}
            }
        }
    }
}

impl EmissionCounts for SystemFunctionCounts {
    fn add_metrics(&mut self, metrics: &Metrics) {
        self.bits += metrics.num_emitted_bits_width_queries;
        self.clog2 += metrics.num_emitted_clog2_width_queries;
        self.countones += metrics.gates_by_kind.get("countones").copied().unwrap_or(0);
        self.onehot += metrics.gates_by_kind.get("onehot").copied().unwrap_or(0);
        self.onehot0 += metrics.gates_by_kind.get("onehot0").copied().unwrap_or(0);
    }

    fn add_source(&mut self, source: &str) {
        for line in source.lines() {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            self.bits += code.matches("$bits(").count();
            self.clog2 += code.matches("$clog2(").count();
            self.countones += code.matches("$countones(").count();
            self.onehot += code.matches("$onehot(").count();
            self.onehot0 += code.matches("$onehot0(").count();
        }
    }
}

impl EmissionCounts for PreprocessorCounts {
    fn add_metrics(&mut self, metrics: &Metrics) {
        self.macro_invocations += metrics.num_emitted_output_assignment_macros;
        self.include_directives += metrics.num_emitted_output_assignment_includes;
        if metrics.num_emitted_output_assignment_macros > 0 {
            self.macro_scopes += 1;
            self.inline_headers += usize::from(metrics.num_emitted_output_assignment_includes == 0);
        }
        self.keep_attributes += metrics.num_emitted_keep_attributes;
        self.module_preambles += metrics.num_emitted_module_directive_blocks;
        self.module_footers += metrics.num_emitted_module_directive_blocks;
    }

    fn add_source(&mut self, source: &str) {
        let include = format!("`include \"{}\"", anvil::emit::OUTPUT_ASSIGNMENT_HEADER);
        for line in source.lines().map(str::trim_start) {
            self.macro_invocations += usize::from(line.starts_with("`ANVIL_DUT_ASSIGN "));
            self.macro_scopes += usize::from(line == "`undef ANVIL_DUT_ASSIGN");
            self.include_directives += usize::from(line == include);
            self.keep_attributes += usize::from(line.starts_with("(* keep *) "));
        }
        self.inline_headers += source
            .matches(anvil::emit::OUTPUT_ASSIGNMENT_HEADER_SOURCE)
            .count();
        let preamble =
            "`resetall\n`default_nettype none\n`timescale 1ns/1ps\n`celldefine\n`line 1 \"";
        self.module_preambles += source
            .match_indices(preamble)
            .filter(|(index, prefix)| {
                source[index + prefix.len()..]
                    .lines()
                    .next()
                    .is_some_and(|location| location.ends_with(".sv\" 0"))
            })
            .count();
        self.module_footers += source
            .matches("`endcelldefine\n`resetall\n`default_nettype wire\n")
            .count();
    }
}

impl EmissionCounts for ParameterPackageCounts {
    fn add_metrics(&mut self, metrics: &Metrics) {
        for (kind, count) in &metrics.width_parameter_declarations_by_type {
            *self.parameter_types.entry(kind.clone()).or_default() += count;
        }
        for (literal, count) in &metrics.unbased_output_select_literals {
            *self.unbased_selectors.entry(literal.clone()).or_default() += count;
        }
        self.power_width_packages += metrics.num_emitted_power_width_packages;
        self.qualified_power_widths += metrics.num_emitted_package_power_width_references;
    }

    fn add_source(&mut self, source: &str) {
        let mut current_package = None;
        let mut declared_widths = BTreeSet::new();
        for line in source.lines() {
            let tokens: Vec<_> = line.split_whitespace().collect();
            match tokens.as_slice() {
                ["parameter", "int", _, "=", width] if width.parse::<u32>().is_ok() => {
                    *self.parameter_types.entry("int".to_owned()).or_default() += 1;
                }
                ["parameter", _, "=", width] if width.parse::<u32>().is_ok() => {
                    *self
                        .parameter_types
                        .entry("untyped".to_owned())
                        .or_default() += 1;
                }
                ["parameter", "logic", "signed", "[31:0]", _, "=", width]
                    if width.parse::<u32>().is_ok() =>
                {
                    *self.parameter_types.entry("logic".to_owned()).or_default() += 1;
                }
                ["localparam", "logic", "ANVIL_OUTPUT_SELECT", "=", literal @ ("'0;" | "'1;")] => {
                    *self
                        .unbased_selectors
                        .entry(literal.trim_end_matches(';').to_owned())
                        .or_default() += 1;
                }
                ["package", name] => {
                    current_package = name.strip_suffix(';');
                    self.power_width_packages += usize::from(current_package.is_some());
                }
                ["endpackage"] => current_package = None,
                ["localparam", "int", name, "=", value] => {
                    if let (Some(package), Some(width)) =
                        (current_package, name.strip_prefix("WIDTH_"))
                    {
                        if value.strip_suffix(';') == Some(width) && width.parse::<u32>().is_ok() {
                            declared_widths.insert((package, *name));
                        }
                    }
                }
                ["localparam", "int", entries, "=", "1", "<<", reference] => {
                    let width = entries
                        .strip_prefix("__anvil_power_")
                        .and_then(|name| name.strip_suffix("_entries"));
                    let qualified = reference
                        .strip_suffix(';')
                        .and_then(|item| item.split_once("::"));
                    if let (Some(width), Some((package, name))) = (width, qualified) {
                        if name.strip_prefix("WIDTH_") == Some(width)
                            && declared_widths.contains(&(package, name))
                        {
                            self.qualified_power_widths += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl EmissionCounts for IfQualifierCounts {
    fn add_metrics(&mut self, metrics: &Metrics) {
        self.plain_chains += metrics.num_emitted_case_mux_if_chains;
        self.masked_chains += metrics.num_emitted_casez_mux_if_chains;
        for (qualifier, count) in &metrics.if_chain_qualifiers_by_kind {
            *self.qualifiers.entry(qualifier.clone()).or_default() += count;
        }
    }

    fn add_source(&mut self, source: &str) {
        for line in source.lines() {
            let Some((prefix, body)) = line.trim_start().split_once("if (") else {
                continue;
            };
            if !matches!(prefix, "" | "unique " | "priority " | "unique0 ") {
                continue;
            }
            let Some((_, assignment)) = body.rsplit_once(") ") else {
                continue;
            };
            let Some((target, _)) = assignment.split_once(" = ") else {
                continue;
            };
            if target.starts_with("case_mux_") {
                self.plain_chains += 1;
            } else if target.starts_with("casez_mux_") {
                self.masked_chains += 1;
            } else {
                continue;
            }
            if !prefix.is_empty() {
                *self
                    .qualifiers
                    .entry(prefix.trim_end().to_owned())
                    .or_default() += 1;
            }
        }
    }
}

fn preprocessor_gaps(seed: u64, reports: &[ScenarioReport], out_dir: &Path) -> Vec<String> {
    let cases = preprocessor_cases(seed);
    let mut gaps = emitted_source_count_gaps(&cases, reports, out_dir);
    for case in &cases {
        if let Some(relative) = scenario_assignment_header(&case.config) {
            let path = out_dir.join(case.name).join(relative);
            if let Err(error) = check_assignment_header(&path) {
                gaps.push(format!("{}: {error:#}", case.name));
            }
        }
    }
    gaps
}

fn check_emission_count_case<Counts: EmissionCounts>(
    case: &EmissionCountCase<Counts>,
    report: &ScenarioReport,
    out_dir: &Path,
) -> Result<()> {
    let mut metrics = Counts::default();
    let files = if let Some(design) = report.designs.first() {
        for module in &design.modules {
            metrics.add_metrics(&module.metrics);
        }
        design.files.as_slice()
    } else {
        let module = report.modules.first().context("missing module report")?;
        metrics.add_metrics(&module.metrics);
        std::slice::from_ref(&module.file)
    };
    ensure!(
        metrics == case.counts,
        "expected {:?} in first artifact metrics, observed {metrics:?}",
        case.counts
    );
    let mut source = Counts::default();
    for file in files {
        let path = Path::new(file);
        ensure!(
            path.components()
                .all(|part| matches!(part, std::path::Component::Normal(_))),
            "expected a scenario-relative SystemVerilog file, observed {file}"
        );
        let path = out_dir.join(case.name).join(path);
        source.add_source(
            &fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?,
        );
    }
    ensure!(
        source == metrics,
        "source counts {source:?} differ from metrics {metrics:?}"
    );
    Ok(())
}

fn emitted_source_count_gaps<Counts: EmissionCounts>(
    cases: &[EmissionCountCase<Counts>],
    scenarios: &[ScenarioReport],
    out_dir: &Path,
) -> Vec<String> {
    cases
        .iter()
        .filter_map(|case| {
            let result = scenarios
                .iter()
                .find(|report| report.name == case.name)
                .context("missing scenario")
                .and_then(|report| check_emission_count_case(case, report, out_dir));
            result
                .err()
                .map(|error| format!("{}: {error:#}", case.name))
        })
        .collect()
}

fn required_clean_tool_gaps(
    summary: &ToolSummary,
    expected: usize,
    expected_icarus: usize,
) -> Vec<String> {
    [
        ("verilator", expected),
        ("yosys-without-abc", expected),
        ("yosys-with-abc", expected),
        ("iverilog-compile", expected_icarus),
    ]
    .into_iter()
    .filter_map(|(column, expected_accepted)| {
        let acceptance = summary.acceptance.get(column);
        let accepted = acceptance.map_or(0, |row| row.accepted);
        let skipped = acceptance.map_or(0, |row| row.not_run);
        let expected_skipped = expected - expected_accepted;
        if accepted != expected_accepted {
            return Some(format!(
                "{column} accepted {accepted} DUTs without warnings, expected {expected_accepted}"
            ));
        }
        (skipped != expected_skipped)
            .then(|| format!("{column} skipped {skipped} DUTs, expected {expected_skipped}"))
    })
    .collect()
}

fn check_grouped_hierarchy_sources(scenarios: &[ScenarioReport], out_dir: &Path) -> Result<()> {
    let split = scenarios
        .iter()
        .find(|report| report.name == HIERARCHY_SYNTAX_SPLIT_CASE)
        .context("missing split hierarchy syntax scenario")?;
    let grouped = scenarios
        .iter()
        .find(|report| report.name == HIERARCHY_SYNTAX_GROUPED_CASE)
        .context("missing grouped hierarchy syntax scenario")?;
    ensure!(
        !split.designs.is_empty() && split.designs.len() == grouped.designs.len(),
        "split and grouped hierarchy scenarios require matching designs"
    );
    let split_dir = out_dir.join(HIERARCHY_SYNTAX_SPLIT_CASE);
    let grouped_dir = out_dir.join(HIERARCHY_SYNTAX_GROUPED_CASE);
    for (split, grouped) in split.designs.iter().zip(&grouped.designs) {
        let expected_path = anvil::manifest::grouped_design_sv_path(&split.top);
        ensure!(
            split.top == grouped.top
                && grouped.grouped_sv_path.as_deref() == Some(expected_path.as_str())
                && grouped.files.as_slice() == std::slice::from_ref(&expected_path),
            "{} requires one grouped source at {expected_path} with the same top",
            grouped.top
        );
        ensure!(
            split.grouped_sv_path.is_none()
                && split.modules.len() > 1
                && split.modules.len() == split.files.len()
                && split.modules.len() == grouped.modules.len()
                && split.metrics == grouped.metrics
                && split
                    .modules
                    .iter()
                    .zip(&split.files)
                    .zip(&grouped.modules)
                    .all(|((module, file), grouped_module)| module.file == *file
                        && module.name == grouped_module.name
                        && module.metrics == grouped_module.metrics
                        && grouped_module.file == expected_path),
            "{} requires the same definitions and metrics in the split and grouped reports",
            grouped.top
        );
        let mut combined = String::new();
        for (index, file) in split.files.iter().enumerate() {
            let path = split_dir.join(file);
            let source = std::fs::read_to_string(&path)
                .with_context(|| format!("read split source {}", path.display()))?;
            if index != 0 {
                combined.push_str("\n\n");
            }
            combined.push_str(&source);
        }
        let path = grouped_dir.join(expected_path);
        let source = std::fs::read_to_string(&path)
            .with_context(|| format!("read grouped source {}", path.display()))?;
        ensure!(
            source == combined,
            "{} grouped source differs from the split definitions in order",
            grouped.top
        );
    }
    Ok(())
}

fn emission_count_gaps(
    cases: impl IntoIterator<Item = EmissionCountCase>,
    scenarios: &[ScenarioReport],
    count_names: (&str, &str),
    artifact_kind: &str,
    counts: impl Fn(&ScenarioReport) -> Option<(usize, usize)>,
) -> Vec<String> {
    cases
        .into_iter()
        .filter_map(|case| {
            let actual = scenarios
                .iter()
                .find(|report| report.name == case.name)
                .and_then(&counts);
            let (first, second) = case.counts;
            let (first_name, second_name) = count_names;
            (actual != Some(case.counts)).then(|| {
                format!(
                    "{} expects {first_name} = {first} and {second_name} = {second} in its first {artifact_kind} (observed {actual:?})",
                    case.name
                )
            })
        })
        .collect()
}

fn compute_coverage_gaps(
    scenario_set: ScenarioSet,
    coverage: &CoverageSummary,
    share_sweep: Option<&ShareSweepSummary>,
) -> Vec<String> {
    let mut gaps = Vec::new();

    if matches!(
        scenario_set,
        ScenarioSet::InstanceArrays
            | ScenarioSet::GatePrimitives
            | ScenarioSet::NoPortModules
            | ScenarioSet::Defparam
            | ScenarioSet::HierarchySyntax
            | ScenarioSet::DataTypes
            | ScenarioSet::SystemFunctions
            | ScenarioSet::Preprocessor
            | ScenarioSet::ParameterPackage
            | ScenarioSet::IfQualifiers
    ) {
        // These corpora check specific elaboration shapes in scenario reports.
        return gaps;
    }

    // `SV-VERSION-TARGETING.2b.2b` — the per-version acceptance gate's
    // sole contract is to prove each targeted IEEE 1800 standard's corpus
    // is accepted in the matching tool standard mode (Verilator
    // `--language 1800-20xx` + Yosys `-sv`). Construction-strategy / motif
    // / category breadth is intentionally out of scope (the other gates
    // own it), so return before the strategy loop and check exactly the
    // per-version acceptance facts.
    if scenario_set == ScenarioSet::SvVersionSweep {
        for (lit, std) in [
            (
                coverage.saw_sv_version_2012_targeted_acceptance,
                "1800-2012",
            ),
            (
                coverage.saw_sv_version_2017_targeted_acceptance,
                "1800-2017",
            ),
            (
                coverage.saw_sv_version_2023_targeted_acceptance,
                "1800-2023",
            ),
        ] {
            if !lit {
                gaps.push(format!(
                    "matrix never proved sv_version {std} targeted acceptance (Verilator --language {std} + Yosys -sv clean on a {std}-targeted artifact)"
                ));
            }
        }
        if !coverage.saw_sv_version_targeted_acceptance {
            gaps.push("matrix never proved any sv_version targeted acceptance".to_string());
        }
        // `SV-VERSION-TARGETING.3b.2b` — the up-opt fact. Requires a
        // genuinely-emitted IEEE 1800-2023 `union soft` overlay accepted by
        // Verilator `--language 1800-2023` (Yosys/Icarus recorded no-op).
        if !coverage.saw_sv_version_2023_soft_union_upopt {
            gaps.push(
                "matrix never proved the 2023 `union soft` up-opt (Verilator --language 1800-2023 accepted a generated `union soft` overlay; Yosys/Icarus recorded no-op)".to_string(),
            );
        }
        return gaps;
    }

    for strategy in ["sequential", "shuffled", "interleaved"] {
        if !coverage.construction_strategies.contains(strategy) {
            gaps.push(format!("missing construction strategy {strategy}"));
        }
    }

    if required_scenario_gate_kinds(scenario_set).is_some()
        || scenario_set == ScenarioSet::MemoryForms
    {
        // The required operations and memory forms are checked in the scenario reports.
        return gaps;
    }

    if scenario_set == ScenarioSet::FlopForms {
        if !coverage.saw_sync_reset_flops {
            gaps.push("matrix never retained a flop with synchronous reset".to_string());
        }
        if !coverage.saw_active_high_async_reset_flops {
            gaps.push(
                "matrix never retained a flop with active-high asynchronous reset".to_string(),
            );
        }
        if !coverage.saw_falling_edge_flops {
            gaps.push("matrix never retained a falling-edge flop".to_string());
        }
        if !coverage.saw_resetless_flops {
            gaps.push("matrix never retained a resetless flop".to_string());
        }
        if !coverage.saw_enabled_flops {
            gaps.push("matrix never retained a flop with an explicit enable".to_string());
        }
        return gaps;
    }

    // `SIGNOFF-AUTOMATION-EXPANSION.2b` — the focused richer-knob-sweep
    // gate's sole contract is to prove the four promoted unswept knobs
    // fire by construction. The broad motif/identity/category richness
    // the other sets enforce below is intentionally out of scope here,
    // so check exactly the four facts (plus the universal
    // construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::SignoffKnobSweep {
        if !coverage.saw_operand_duplication {
            gaps.push(
                "matrix never proved operand_duplication_rate (an Add/Mul gate with a duplicated operand)".to_string(),
            );
        }
        if !coverage.saw_mux_arm_duplication {
            gaps.push(
                "matrix never proved mux_arm_duplication_rate (a degenerate 2-to-1 mux with equal arms)".to_string(),
            );
        }
        if !coverage.saw_array_packed_aggregate_design {
            gaps.push(
                "matrix never proved aggregate_array_prob (an array-packed aggregate module)"
                    .to_string(),
            );
        }
        if !coverage.saw_memory_fsm_interplay_design {
            gaps.push(
                "matrix never proved memory×fsm interplay (a memory module and an FSM module in one design)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.2b.2b` — the combinational `function
    // automatic` emit gate's sole contract is to prove the first
    // richer-structured emission surface fires by construction and is
    // downstream-accepted. The broad motif/identity/category richness the
    // other sets enforce below is intentionally out of scope (this is a
    // focused capability gate), so check exactly the one fact (plus the
    // universal construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::FunctionEmitSweep {
        if !coverage.saw_combinational_function_emit {
            gaps.push(
                "matrix never proved function_emit_prob (a combinational `function automatic` emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.4b.2b` — the `generate for` loop emit
    // gate's sole contract is to prove the second richer-structured emission
    // surface fires by construction and is downstream-accepted. Like the
    // function-emit gate above, the broad motif/identity/category richness
    // the other sets enforce below is intentionally out of scope, so check
    // exactly the one fact (plus the universal construction-strategy coverage
    // above) and return.
    if scenario_set == ScenarioSet::GenerateLoopSweep {
        if !coverage.saw_generate_loop_emit {
            gaps.push(
                "matrix never proved generate_loop_emit_prob (a `generate for` loop emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.6b.2b` — the combinational `task automatic`
    // emit gate's sole contract is to prove the third richer-structured emission
    // surface fires by construction and is downstream-accepted. Like the
    // function-emit / generate-loop gates above, the broad motif/identity/category
    // richness the other sets enforce below is intentionally out of scope, so
    // check exactly the one fact (plus the universal construction-strategy
    // coverage above) and return.
    if scenario_set == ScenarioSet::TaskEmitSweep {
        if !coverage.saw_combinational_task_emit {
            gaps.push(
                "matrix never proved task_emit_prob (a combinational `task automatic` emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.10b.2` — the multi-gate-cone `function
    // automatic` emit gate's sole contract is to prove the fifth
    // richer-structured emission surface fires by construction and is
    // downstream-accepted. Like the function-emit / generate-loop / task-emit
    // gates above, the broad motif/identity/category richness the other sets
    // enforce below is intentionally out of scope, so check exactly the one fact
    // (plus the universal construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::ConeFunctionSweep {
        if !coverage.saw_cone_function_emit {
            gaps.push(
                "matrix never proved cone_function_emit_prob (a multi-gate-cone `function automatic` emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.12b.2b` — the multi-output combinational
    // `task automatic` emit gate's sole contract is to prove the sixth
    // richer-structured emission surface fires by construction and is
    // downstream-accepted. Like the cone-function gate above, the broad
    // motif/identity/category richness the other sets enforce below is
    // intentionally out of scope, so check exactly the one fact (plus the
    // universal construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::MultiOutputTaskSweep {
        if !coverage.saw_multi_output_task_emit {
            gaps.push(
                "matrix never proved multi_output_task_emit_prob (a multi-output `task automatic` emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.15b.2` — the procedural `always_comb`
    // `if`/`else` emit gate's sole contract is to prove the seventh
    // richer-structured emission surface (the first procedural-conditional one)
    // fires by construction and is downstream-accepted. Like the cone-function and
    // multi-output-task gates above, the broad motif/identity/category richness the
    // other sets enforce below is intentionally out of scope, so check exactly the
    // one fact (plus the universal construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::MuxIfSweep {
        if !coverage.saw_mux_if_emit {
            gaps.push(
                "matrix never proved mux_if_emit_prob (a procedural `always_comb` `if`/`else` emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.17b.2b` — the procedural `always_comb`
    // `if`/`else if` priority-chain emit gate's sole contract is to prove the eighth
    // richer-structured emission surface (the first N-way procedural priority chain)
    // fires by construction and is downstream-accepted. Like the mux-if gate above,
    // the broad motif/identity/category richness the other sets enforce below is
    // intentionally out of scope, so check exactly the one fact (plus the universal
    // construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::CaseMuxIfSweep {
        if !coverage.saw_case_mux_if_emit {
            gaps.push(
                "matrix never proved case_mux_if_emit_prob (a procedural `always_comb` `if`/`else if` priority-chain emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION.19b.2b` — the procedural `always_comb`
    // `if`/`else if` masked priority-chain emit gate's sole contract is to prove the
    // ninth richer-structured emission surface (the masked N-way procedural priority
    // chain) fires by construction and is downstream-accepted. Like the case-mux-if
    // gate above, the broad motif/identity/category richness the other sets enforce
    // below is intentionally out of scope, so check exactly the one fact (plus the
    // universal construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::CasezMuxIfSweep {
        if !coverage.saw_casez_mux_if_emit {
            gaps.push(
                "matrix never proved casez_mux_if_emit_prob (a procedural `always_comb` `if`/`else if` masked priority-chain emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `STRUCTURED-EMISSION-EXPANSION-2.1b.2` — the two-level (nested) `generate for`
    // emit gate's sole contract is to prove the tenth richer-structured emission
    // surface fires by construction and is downstream-accepted. Like every
    // single-surface gate above, the broad motif/identity/category richness the other
    // sets enforce below is intentionally out of scope, so check exactly the one fact
    // (plus the universal construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::NestedGenerateLoopSweep {
        if !coverage.saw_nested_generate_loop_emit {
            gaps.push(
                "matrix never proved nested_generate_loop_emit_prob (a two-level `generate for` loop emit-projection accepted by Verilator + Yosys)".to_string(),
            );
        }
        return gaps;
    }

    // `UNUSED-BITS-OF-SIGNAL.4a3b` — the decision-operand gate's contract is an absence,
    // so it has two conditions and neither can stand alone. Without a structured gate
    // present and accepted, *no folds* would be vacuous. And any fold falsifies the knob's
    // claim, on an accepted module or not.
    if scenario_set == ScenarioSet::DecisionOperandSweep {
        if !coverage.saw_structured_gate_with_no_static_fold {
            gaps.push(
                "matrix never proved dynamic_decision_operand_prob (a downstream-accepted \
                 module holding a structured gate with no static fold)"
                    .to_string(),
            );
        }
        if coverage.saw_static_fold {
            gaps.push(
                "dynamic_decision_operand_prob=1.0 left a statically folded structured gate"
                    .to_string(),
            );
        }
        return gaps;
    }

    // `UNUSED-BITS-OF-SIGNAL.2b` — the slice-read-source gate's sole contract: the knob
    // fired on a module the downstream tools accepted.
    if scenario_set == ScenarioSet::SliceReadSourceSweep {
        if !coverage.saw_slice_read_source {
            gaps.push(
                "matrix never proved slice_read_source_prob (a downstream-accepted module \
                 where a selectable Slice took a source something else reads)"
                    .to_string(),
            );
        }
        return gaps;
    }

    // `CAPABILITY-BREADTH-EXPANSION.4b.2b` (decision `0044`) — the case-qualifier
    // gate's sole contract is that both qualifiers fire by construction, are
    // downstream-accepted, and co-occur with the chain surfaces they exclude. The
    // broad motif/identity/category richness the other sets enforce below is out of
    // scope, so check exactly the three facts (plus the universal
    // construction-strategy coverage above) and return.
    if scenario_set == ScenarioSet::CaseQualifierSweep {
        if !coverage.saw_unique_case_qualifier {
            gaps.push(
                "matrix never proved unique_case_prob (a `unique`-qualified `case`/`casez` statement accepted by Verilator + Yosys; Icarus is a recorded no-op for `unique`)".to_string(),
            );
        }
        if !coverage.saw_priority_case_qualifier {
            gaps.push(
                "matrix never proved priority_case_prob (a `priority`-qualified `case`/`casez` statement accepted by Verilator + Yosys)".to_string(),
            );
        }
        if !coverage.saw_case_qualifier_beside_if_chain {
            gaps.push(
                "matrix never proved a case qualifier BESIDE an if/else-if chain, so the qualifier pass's only non-vacuous exclusion (a chain-projected gate has no `case` keyword to prefix) was never exercised end-to-end".to_string(),
            );
        }
        return gaps;
    }

    // `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — the interaction gate's
    // sole contract is that the structured-emission surfaces are downstream-clean
    // **in combination**, and that they genuinely co-occur. The broad
    // motif/identity/category richness the other sets enforce below is out of scope
    // (this gate owns interaction, not breadth), so check exactly the three
    // co-occurrence facts (plus the universal construction-strategy coverage above)
    // and return.
    if scenario_set == ScenarioSet::EmitSurfaceInteraction {
        if !coverage.saw_multi_surface_emit_interaction {
            gaps.push(
                "matrix never proved emit-surface interaction (no downstream-accepted module carried >= 2 distinct structured-emission surfaces, so no mutual-exclusion predicate ever saw a non-empty sibling set)".to_string(),
            );
        }
        if !coverage.saw_all_emit_surfaces_in_one_module {
            gaps.push(format!(
                "matrix never proved all {ALL_EMIT_SURFACES} non-version-gated emit surfaces in one downstream-accepted module (max observed: {})",
                coverage.max_distinct_emit_surfaces
            ));
        }
        if !coverage.saw_all_emit_surfaces_with_version_gated_in_one_module {
            gaps.push(format!(
                "matrix never proved all {ALL_EMIT_SURFACES_WITH_VERSION_GATED} emit surfaces in one Verilator-accepted module (the {ALL_EMIT_SURFACES} non-version-gated plus the IEEE 1800-2023 `union soft` overlay; Yosys/Icarus reject that syntax and are a recorded no-op)"
            ));
        }
        return gaps;
    }

    match scenario_set {
        ScenarioSet::Default => {
            for mode in ["relaxed", "node-id"] {
                if !coverage.identity_modes.contains(mode) {
                    gaps.push(format!("missing identity mode {mode}"));
                }
            }
            for level in [
                "none",
                "cse",
                "operand-unique",
                "commutative",
                "associative",
                "constant-fold",
                "peephole",
                "e-graph",
            ] {
                if !coverage.factorization_levels.contains(level) {
                    gaps.push(format!("missing factorization level {level}"));
                }
            }
        }
        ScenarioSet::Phase2Share => {
            if !coverage.identity_modes.contains("node-id") {
                gaps.push("missing identity mode node-id".to_string());
            }
            if !coverage.factorization_levels.contains("e-graph") {
                gaps.push("missing factorization level e-graph".to_string());
            }
            for share_prob in ["0.0", "0.3", "0.9"] {
                if !coverage.share_prob_values.contains(share_prob) {
                    gaps.push(format!("missing share_prob scenario {share_prob}"));
                }
            }
        }
        ScenarioSet::Phase3Structured => {
            if !coverage.identity_modes.contains("node-id") {
                gaps.push("missing identity mode node-id".to_string());
            }
            if !coverage.factorization_levels.contains("e-graph") {
                gaps.push("missing factorization level e-graph".to_string());
            }
        }
        ScenarioSet::Phase4Hierarchy => {
            if !coverage.identity_modes.contains("node-id") {
                gaps.push("missing identity mode node-id".to_string());
            }
            if !coverage.factorization_levels.contains("e-graph") {
                gaps.push("missing factorization level e-graph".to_string());
            }
            if !coverage.hierarchy_depths.contains("1") {
                gaps.push("missing hierarchy depth 1".to_string());
            }
            if !coverage.hierarchy_depths.contains("2") {
                gaps.push("missing recursive hierarchy depth 2".to_string());
            }
            if !coverage.hierarchy_depths.contains("2:3") {
                gaps.push("missing mixed recursive hierarchy depth range 2:3".to_string());
            }
            for leaf_count in ["2", "4"] {
                if !coverage.hierarchy_leaf_module_counts.contains(leaf_count) {
                    gaps.push(format!("missing num_leaf_modules scenario {leaf_count}"));
                }
            }
            for child_count in ["2", "4", "2:3", "1:3"] {
                if !coverage
                    .hierarchy_child_instance_counts
                    .contains(child_count)
                {
                    gaps.push(format!("missing child-instance profile {child_count}"));
                }
            }
            for source_mode in ["library", "on-demand"] {
                if !coverage.hierarchy_child_source_modes.contains(source_mode) {
                    gaps.push(format!("missing hierarchy child-source mode {source_mode}"));
                }
            }
            if !coverage
                .hierarchy_child_instance_override_profiles
                .contains("0=4:4,1=2:2")
            {
                gaps.push(
                    "missing per-depth child-instance override profile 0=4:4,1=2:2".to_string(),
                );
            }
        }
        // Unreachable: the focused knob-sweep, sv-version, function-emit,
        // generate-loop, task-emit, and cone-function gates return above.
        ScenarioSet::SignoffKnobSweep
        | ScenarioSet::FlopForms
        | ScenarioSet::SignedOperators
        | ScenarioSet::GuardedArithmetic
        | ScenarioSet::ExtendedLogic
        | ScenarioSet::MemoryForms
        | ScenarioSet::InstanceArrays
        | ScenarioSet::GatePrimitives
        | ScenarioSet::NoPortModules
        | ScenarioSet::Defparam
        | ScenarioSet::HierarchySyntax
        | ScenarioSet::DataTypes
        | ScenarioSet::SystemFunctions
        | ScenarioSet::Preprocessor
        | ScenarioSet::ParameterPackage
        | ScenarioSet::IfQualifiers
        | ScenarioSet::SvVersionSweep
        | ScenarioSet::FunctionEmitSweep
        | ScenarioSet::GenerateLoopSweep
        | ScenarioSet::TaskEmitSweep
        | ScenarioSet::ConeFunctionSweep
        | ScenarioSet::MultiOutputTaskSweep
        | ScenarioSet::MuxIfSweep
        | ScenarioSet::CaseMuxIfSweep
        | ScenarioSet::CasezMuxIfSweep
        | ScenarioSet::CaseQualifierSweep
        | ScenarioSet::EmitSurfaceInteraction
        | ScenarioSet::NestedGenerateLoopSweep
        | ScenarioSet::DecisionOperandSweep
        | ScenarioSet::SliceReadSourceSweep => {}
    }

    let required_categories: &[&str] = match scenario_set {
        ScenarioSet::Default | ScenarioSet::Phase2Share => &[
            "arithmetic",
            "bitwise",
            "compare",
            "reduce",
            "shift",
            "structural",
        ],
        ScenarioSet::Phase3Structured => &["shift", "structural"],
        ScenarioSet::Phase4Hierarchy => &[
            "arithmetic",
            "bitwise",
            "compare",
            "reduce",
            "shift",
            "structural",
        ],
        // Unreachable: the focused knob-sweep, sv-version, function-emit,
        // generate-loop, task-emit, and cone-function gates return above.
        ScenarioSet::SignoffKnobSweep
        | ScenarioSet::FlopForms
        | ScenarioSet::SignedOperators
        | ScenarioSet::GuardedArithmetic
        | ScenarioSet::ExtendedLogic
        | ScenarioSet::MemoryForms
        | ScenarioSet::InstanceArrays
        | ScenarioSet::GatePrimitives
        | ScenarioSet::NoPortModules
        | ScenarioSet::Defparam
        | ScenarioSet::HierarchySyntax
        | ScenarioSet::DataTypes
        | ScenarioSet::SystemFunctions
        | ScenarioSet::Preprocessor
        | ScenarioSet::ParameterPackage
        | ScenarioSet::IfQualifiers
        | ScenarioSet::SvVersionSweep
        | ScenarioSet::FunctionEmitSweep
        | ScenarioSet::GenerateLoopSweep
        | ScenarioSet::TaskEmitSweep
        | ScenarioSet::ConeFunctionSweep
        | ScenarioSet::MultiOutputTaskSweep
        | ScenarioSet::MuxIfSweep
        | ScenarioSet::CaseMuxIfSweep
        | ScenarioSet::CasezMuxIfSweep
        | ScenarioSet::CaseQualifierSweep
        | ScenarioSet::EmitSurfaceInteraction
        | ScenarioSet::NestedGenerateLoopSweep
        | ScenarioSet::DecisionOperandSweep
        | ScenarioSet::SliceReadSourceSweep => &[],
    };
    for &category in required_categories {
        if !coverage.gate_categories.contains(category) {
            gaps.push(format!("missing gate category {category}"));
        }
    }

    if !coverage.saw_comb_only_module {
        gaps.push("matrix never produced a comb-only module".to_string());
    }
    if !coverage.saw_sequential_module {
        gaps.push("matrix never produced a sequential module".to_string());
    }
    if !coverage.saw_priority_encoder {
        gaps.push("matrix never emitted a priority-encoder block".to_string());
    }
    if !coverage.saw_comb_mux_one_hot {
        gaps.push("matrix never emitted a combinational one-hot mux block".to_string());
    }
    if !coverage.saw_comb_mux_encoded {
        gaps.push("matrix never emitted a combinational encoded mux block".to_string());
    }
    if !coverage.saw_case_mux {
        gaps.push("matrix never emitted a combinational case mux block".to_string());
    }
    if !coverage.saw_casez_mux {
        gaps.push("matrix never emitted a combinational casez mux block".to_string());
    }
    if !coverage.saw_for_fold {
        gaps.push("matrix never emitted a combinational for-fold block".to_string());
    }
    if scenario_set == ScenarioSet::Default && !coverage.saw_multi_clock_design {
        gaps.push("matrix never emitted an opt-in multi-clock module".to_string());
    }
    if scenario_set == ScenarioSet::Default && !coverage.saw_cdc_2_flop_synchronizer {
        gaps.push("matrix never emitted an exact 2-flop CDC synchronizer".to_string());
    }
    if scenario_set == ScenarioSet::Default && !coverage.saw_cdc_nflop_synchronizer {
        gaps.push("matrix never emitted an N-flop CDC synchronizer".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_hierarchy_design {
        gaps.push("matrix never emitted a hierarchy design".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_multifile_design {
        gaps.push("matrix never emitted a multi-file hierarchy design".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_instance_module {
        gaps.push("matrix never emitted a module with child instances".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_instance_output_node {
        gaps.push("matrix never emitted an instance-output node".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_reused_child_definition {
        gaps.push(
            "matrix never reused a child module definition across multiple instances".to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_underinstantiated_library {
        gaps.push("matrix never left generated leaf definitions unused by the wrapper".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_on_demand_child_sourcing {
        gaps.push("matrix never proved on-demand child sourcing structurally".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_profiled_child_interface_synthesis
    {
        gaps.push("matrix never proved exact profiled child-interface synthesis".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_hierarchy_sibling_routing {
        gaps.push("matrix never proved sibling-routed hierarchy child inputs".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_sibling_routing
    {
        gaps.push(
            "matrix never proved registered sibling-routed hierarchy child inputs".to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_sibling_mixed_support_routing
    {
        gaps.push(
            "matrix never proved direct registered sibling-routed child input bindings mixing parent ports with sibling outputs"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_sibling_mixed_support_routing
    {
        gaps.push(
            "matrix never proved recursive non-top direct registered sibling-routed child input bindings mixing parent ports with sibling outputs"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_direct_sibling_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved direct sibling-routed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved recursive non-top direct sibling-routed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved direct registered sibling-routed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved recursive non-top direct registered sibling-routed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_parent_composed_routing
    {
        gaps.push(
            "matrix never proved registered parent-composed hierarchy child input bindings"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_mixed_support_routing
    {
        gaps.push(
            "matrix never proved registered hierarchy child input bindings mixing parent ports with child outputs"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_mixed_support_routing
    {
        gaps.push(
            "matrix never proved recursive non-top registered hierarchy child input bindings mixing parent ports with child outputs"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_multistage_routing
    {
        gaps.push(
            "matrix never proved multi-stage registered parent-composed hierarchy child input bindings"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_multistage_routing
    {
        gaps.push(
            "matrix never proved recursive non-top multi-stage registered parent-composed hierarchy child input bindings without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_multistage_mixed_support_routing
    {
        gaps.push(
            "matrix never proved recursive non-top multi-stage registered mixed-support hierarchy child input bindings without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_multistage_sibling_routing
    {
        gaps.push(
            "matrix never proved multi-stage registered sibling-routed hierarchy child input bindings"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_multistage_sibling_routing
    {
        gaps.push(
            "matrix never proved recursive non-top multi-stage registered sibling-routed hierarchy child input bindings without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_multistage_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved multi-stage registered sibling-routed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved recursive non-top multi-stage registered sibling-routed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved multi-stage registered parent-composed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved recursive non-top multi-stage registered parent-composed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_composed_parent_cone_instance_flop_routing
    {
        gaps.push(
            "matrix never proved parent-composed child inputs sourced from parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing
    {
        gaps.push(
            "matrix never proved recursive non-top parent-composed child inputs sourced from parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing
    {
        gaps.push(
            "matrix never proved parent-composed child inputs mixed parent ports with parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing
    {
        gaps.push(
            "matrix never proved recursive non-top parent-composed child inputs mixed parent ports with parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_registered_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved registered parent-composed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved recursive non-top registered parent-composed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing
    {
        gaps.push(
            "matrix never proved recursive non-top registered parent-cone helper child input bindings mixed with parent ports"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_composed_child_inputs
    {
        gaps.push("matrix never proved parent-composed hierarchy child input bindings".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved parent-composed child input bindings mixing parent ports with sibling outputs without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive non-top parent-composed child input bindings mixing parent ports with sibling outputs without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_cone_instance_routing
    {
        gaps.push(
            "matrix never proved parent-composed child inputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_cone_instance_mixed_support_routing
    {
        gaps.push(
            "matrix never proved parent-composed child inputs mixed parent ports with parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing
    {
        gaps.push(
            "matrix never proved recursive non-top parent-composed child inputs mixed parent ports with parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_cone_instance_outputs
    {
        gaps.push(
            "matrix never proved parent outputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_cone_instance_outputs
    {
        gaps.push(
            "matrix never proved recursive non-top parent outputs sourced from parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs
    {
        gaps.push(
            "matrix never proved recursive non-top parent outputs mixed parent ports with parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_cone_instance_flop_outputs
    {
        gaps.push(
            "matrix never proved parent outputs sourced from parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_cone_instance_flop_outputs
    {
        gaps.push(
            "matrix never proved recursive non-top parent outputs sourced from parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs
    {
        gaps.push(
            "matrix never proved parent outputs mixed parent ports with parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs
    {
        gaps.push(
            "matrix never proved recursive non-top parent outputs mixed parent ports with parent-cone helper instances through parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_multiple_parent_cone_instances_per_parent
    {
        gaps.push(
            "matrix never proved multiple parent-cone helper instances in one hierarchy parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_multiple_parent_cone_instances_per_parent
    {
        gaps.push(
            "matrix never proved recursive non-top parents can spend multiple parent-cone helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs
    {
        gaps.push(
            "matrix never proved recursive non-top parents can spend multiple parent-cone helper instances on child-input bindings"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_multiple_parent_cone_instances_per_parent_through_flops
    {
        gaps.push(
            "matrix never proved recursive non-top parents can spend multiple parent-cone helper instances through parent-output flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_hierarchy_parent_local_flops {
        gaps.push("matrix never proved local parent flops in hierarchy modules".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_recursive_hierarchy {
        gaps.push("matrix never emitted a recursive hierarchy design".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_per_depth_branching_metrics {
        gaps.push("matrix never reported per-depth branching metrics".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_mixed_leaf_depth_hierarchy {
        gaps.push("matrix never realized mixed shallow/deep recursive leaf depths".to_string());
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_hierarchy_parent_composition {
        gaps.push(
            "matrix never emitted hierarchy outputs composed above instance outputs".to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_hierarchy_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never emitted hierarchy outputs mixing parent ports with child outputs"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive non-top hierarchy outputs mixing parent ports with child outputs without helper instances or parent-local state"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_stateful_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive non-top hierarchy outputs mixing parent ports, child outputs, and parent-local Qs without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive non-top hierarchy unregistered parent-composed child inputs mixing parent ports, child outputs, and parent-local Qs without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_parent_local_flops
    {
        gaps.push(
            "matrix never proved recursive non-top hierarchy parent-local flops below the top parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_3_parent_local_flops
    {
        gaps.push(
            "matrix never proved recursive depth-3 hierarchy parent-local flops below the top parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_3_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-3 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_3_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-3 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local state"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-3 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-3 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_4_parent_local_flops
    {
        gaps.push(
            "matrix never proved recursive depth-4 hierarchy parent-local flops below the top parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_4_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-4 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_4_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-4 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local state"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-4 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-4 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_5_parent_local_flops
    {
        gaps.push(
            "matrix never proved recursive depth-5 hierarchy parent-local flops below the top parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_5_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-5 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_5_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-5 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-5 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-5 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_6_parent_local_flops
    {
        gaps.push(
            "matrix never proved recursive depth-6 hierarchy parent-local flops below the top parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_6_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-6 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_6_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-6 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-6 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-6 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_7_parent_local_flops
    {
        gaps.push(
            "matrix never proved recursive depth-7 hierarchy parent-local flops below the top parent"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_7_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-7 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_7_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-7 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local flops"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs
    {
        gaps.push(
            "matrix never proved recursive depth-7 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage
            .saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs
    {
        gaps.push(
            "matrix never proved recursive depth-7 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_three_stage_registered_parent_composed_chain
    {
        gaps.push(
            "matrix never proved recursive non-top registered parent-composed child-input bindings chaining through at least three parent-local flop stages without helper instances"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_parent_cone_helper_budget_5
    {
        gaps.push(
            "matrix never proved a recursive non-top internal parent saturating a parent-cone helper budget of 5 helpers"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_canonical_module_signature_diversity
    {
        gaps.push(
            "matrix never proved a recursive hierarchy design with at least two distinct canonical module signatures (first slice of hierarchy-aware identity instrumentation)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_design_with_structurally_duplicate_modules
    {
        gaps.push(
            "matrix never proved a design where the planner emitted structurally-duplicate Module definitions (HIERARCHY-AWARE-IDENTITY.2 — the future dedup pass needs at least one live example to exercise)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy
        && !coverage.saw_recursive_hierarchy_module_dedup_active
    {
        gaps.push(
            "matrix never proved a design where the module-dedup pass ran and produced a duplicate-free survivor set (HIERARCHY-AWARE-IDENTITY.4)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_width_parameterized_design {
        gaps.push(
            "matrix never proved a downstream-clean design with a width-parameterized module instantiated via #(.W(v)) (PHASE-5-PARAMETERIZATION.2.4)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_packed_aggregate_design {
        gaps.push(
            "matrix never proved a downstream-clean design with a packed-aggregate emitter projection (PHASE-5B-AGGREGATES.2.3)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_inferrable_memory_design {
        gaps.push(
            "matrix never proved a downstream-clean design with an inferrable memory (PHASE-6-ADVANCED-MOTIFS.2.3)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_fsm_design {
        gaps.push(
            "matrix never proved a downstream-clean design with a generated-encoding FSM (PHASE-6-ADVANCED-MOTIFS.3.4)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase4Hierarchy && !coverage.saw_mealy_fsm_design {
        gaps.push(
            "matrix never proved a downstream-clean design with a Mealy FSM (input-dependent (state_q, sel) output decode) (CAPABILITY-BREADTH-EXPANSION.2b.2b)"
                .to_string(),
        );
    }
    if scenario_set == ScenarioSet::Phase3Structured && !coverage.gate_kinds.contains("slice") {
        gaps.push("matrix never emitted a selectable slice gate".to_string());
    }
    if scenario_set == ScenarioSet::Phase3Structured && !coverage.gate_kinds.contains("concat") {
        gaps.push("matrix never emitted a selectable concat gate".to_string());
    }
    if scenario_set == ScenarioSet::Phase3Structured && !coverage.saw_variable_shift {
        gaps.push("matrix never emitted a variable shift".to_string());
    }
    if !coverage.saw_flop_mux_one_hot {
        gaps.push("matrix never emitted a one-hot flop mux".to_string());
    }
    if !coverage.saw_flop_mux_encoded {
        gaps.push("matrix never emitted an encoded flop mux".to_string());
    }

    let required_knobs: &[&str] = match scenario_set {
        ScenarioSet::Default => &[
            "comb_mux_prob",
            "case_mux_prob",
            "casez_mux_prob",
            "for_fold_prob",
            "coefficient_prob",
            "const_comparand_prob",
            "const_shift_amount_prob",
            "flop_prob",
            "priority_encoder_prob",
            "share_prob",
            "terminal_reuse_prob",
        ],
        ScenarioSet::Phase2Share => &["share_prob", "terminal_reuse_prob", "flop_prob"],
        ScenarioSet::Phase3Structured => &[
            "flop_prob",
            "flop_mux_encoding_prob",
            "comb_mux_prob",
            "comb_mux_encoding_prob",
            "case_mux_prob",
            "casez_mux_prob",
            "for_fold_prob",
            "priority_encoder_prob",
            "const_shift_amount_prob",
        ],
        ScenarioSet::Phase4Hierarchy => &[
            "flop_prob",
            "share_prob",
            "terminal_reuse_prob",
            "comb_mux_prob",
            "case_mux_prob",
            "casez_mux_prob",
            "for_fold_prob",
            "priority_encoder_prob",
            "hierarchy_sibling_route_prob",
            "hierarchy_registered_sibling_route_prob",
            "hierarchy_registered_sibling_mixed_support_prob",
            "hierarchy_registered_child_input_cone_prob",
            "hierarchy_child_input_cone_prob",
            "hierarchy_parent_cone_instance_prob",
            "hierarchy_parent_flop_prob",
        ],
        // Unreachable: the focused knob-sweep, sv-version, function-emit,
        // generate-loop, task-emit, and cone-function gates return above.
        ScenarioSet::SignoffKnobSweep
        | ScenarioSet::FlopForms
        | ScenarioSet::SignedOperators
        | ScenarioSet::GuardedArithmetic
        | ScenarioSet::ExtendedLogic
        | ScenarioSet::MemoryForms
        | ScenarioSet::InstanceArrays
        | ScenarioSet::GatePrimitives
        | ScenarioSet::NoPortModules
        | ScenarioSet::Defparam
        | ScenarioSet::HierarchySyntax
        | ScenarioSet::DataTypes
        | ScenarioSet::SystemFunctions
        | ScenarioSet::Preprocessor
        | ScenarioSet::ParameterPackage
        | ScenarioSet::IfQualifiers
        | ScenarioSet::SvVersionSweep
        | ScenarioSet::FunctionEmitSweep
        | ScenarioSet::GenerateLoopSweep
        | ScenarioSet::TaskEmitSweep
        | ScenarioSet::ConeFunctionSweep
        | ScenarioSet::MultiOutputTaskSweep
        | ScenarioSet::MuxIfSweep
        | ScenarioSet::CaseMuxIfSweep
        | ScenarioSet::CasezMuxIfSweep
        | ScenarioSet::CaseQualifierSweep
        | ScenarioSet::EmitSurfaceInteraction
        | ScenarioSet::NestedGenerateLoopSweep
        | ScenarioSet::DecisionOperandSweep
        | ScenarioSet::SliceReadSourceSweep => &[],
    };
    for &knob in required_knobs {
        if !coverage.knob_attempts_seen.contains(knob) {
            gaps.push(format!("matrix never reached decision sites for {knob}"));
        }
    }

    if scenario_set == ScenarioSet::Phase2Share {
        let Some(summary) = share_sweep else {
            gaps.push("phase2-share coverage missing share sweep summary".to_string());
            return gaps;
        };
        let low = summary
            .buckets
            .get("0.0")
            .map(|bucket| bucket.shared_node_fraction);
        let mid = summary
            .buckets
            .get("0.3")
            .map(|bucket| bucket.shared_node_fraction);
        let high = summary
            .buckets
            .get("0.9")
            .map(|bucket| bucket.shared_node_fraction);
        match (low, mid, high) {
            (Some(low), Some(mid), Some(high)) => {
                if !(low < mid && mid < high) {
                    gaps.push(format!(
                        "share sweep did not increase shared-node fraction monotonically: 0.0={low:.4}, 0.3={mid:.4}, 0.9={high:.4}"
                    ));
                }
            }
            _ => gaps
                .push("phase2-share coverage missing one or more share sweep buckets".to_string()),
        }
    }

    gaps
}

fn merge_count_map<T>(dst: &mut BTreeMap<String, T>, src: &BTreeMap<String, T>)
where
    T: Copy + Default + std::ops::AddAssign<T>,
{
    for (key, value) in src {
        let entry = dst.entry(key.clone()).or_default();
        *entry += *value;
    }
}

fn merge_usize_count_map_into_u64(dst: &mut BTreeMap<String, u64>, src: &BTreeMap<String, usize>) {
    for (key, value) in src {
        let entry = dst.entry(key.clone()).or_default();
        *entry += *value as u64;
    }
}

fn gate_kind_category(gate_kind: &str) -> &'static str {
    match gate_kind {
        "and" | "or" | "xor" | "not" | "xnor" => "bitwise",
        "add" | "sub" | "mul" | "signed_add" | "signed_sub" | "signed_mul" | "signed_neg"
        | "guarded_div" | "guarded_rem" | "square" | "cube" => "arithmetic",
        "eq" | "neq" | "lt" | "gt" | "le" | "ge" | "signed_lt" | "case_eq" | "case_neq" => {
            "compare"
        }
        "red_and" | "red_or" | "red_xor" | "red_nand" | "red_nor" | "red_xnor" | "countones"
        | "onehot" | "onehot0" => "reduce",
        "logical_and" | "logical_or" => "logical",
        "shl" | "shr" | "ashl" | "ashr" => "shift",
        "mux" | "case_mux" | "casez_mux" | "for_fold_xor" | "for_fold_or" | "for_fold_and"
        | "for_fold_add" | "slice" | "concat" | "signed_resize" => "structural",
        _ => "other",
    }
}

fn construction_strategy_name(strategy: ConstructionStrategy) -> &'static str {
    match strategy {
        ConstructionStrategy::Sequential => "Sequential",
        ConstructionStrategy::Shuffled => "Shuffled",
        ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst => "Interleaved",
    }
}

fn construction_strategy_slug(strategy: ConstructionStrategy) -> &'static str {
    match strategy {
        ConstructionStrategy::Sequential => "sequential",
        ConstructionStrategy::Shuffled => "shuffled",
        ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst => "interleaved",
    }
}

fn strategy_slug(strategy: ConstructionStrategy) -> &'static str {
    match strategy {
        ConstructionStrategy::Sequential => "seq",
        ConstructionStrategy::Shuffled => "shuf",
        ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst => "int",
    }
}

fn identity_mode_slug(mode: IdentityMode) -> &'static str {
    match mode {
        IdentityMode::Relaxed => "relaxed",
        IdentityMode::NodeId => "node-id",
    }
}

fn factorization_level_name(level: FactorizationLevel) -> &'static str {
    match level {
        FactorizationLevel::None => "none",
        FactorizationLevel::Cse => "cse",
        FactorizationLevel::OperandUnique => "operand-unique",
        FactorizationLevel::Commutative => "commutative",
        FactorizationLevel::Associative => "associative",
        FactorizationLevel::ConstantFold => "constant-fold",
        FactorizationLevel::Peephole => "peephole",
        FactorizationLevel::EGraph => "e-graph",
    }
}

fn factorization_level_slug(level: FactorizationLevel) -> &'static str {
    factorization_level_name(level)
}

fn share_prob_label(share_prob: f64) -> String {
    format!("{share_prob:.1}")
}

fn share_prob_slug(share_prob: f64) -> String {
    share_prob_label(share_prob).replace('.', "p")
}

fn scenario_set_slug(scenario_set: ScenarioSet) -> &'static str {
    match scenario_set {
        ScenarioSet::Default => "default",
        ScenarioSet::Phase2Share => "phase2-share",
        ScenarioSet::Phase3Structured => "phase3-structured",
        ScenarioSet::Phase4Hierarchy => "phase4-hierarchy",
        ScenarioSet::SignoffKnobSweep => "signoff-knob-sweep",
        ScenarioSet::FlopForms => "flop-forms",
        ScenarioSet::SignedOperators => "signed-operators",
        ScenarioSet::GuardedArithmetic => "guarded-arithmetic",
        ScenarioSet::ExtendedLogic => "extended-logic",
        ScenarioSet::MemoryForms => "memory-forms",
        ScenarioSet::InstanceArrays => "instance-arrays",
        ScenarioSet::GatePrimitives => "gate-primitives",
        ScenarioSet::NoPortModules => "no-port-modules",
        ScenarioSet::Defparam => "defparam",
        ScenarioSet::HierarchySyntax => "hierarchy-syntax",
        ScenarioSet::DataTypes => "data-types",
        ScenarioSet::SystemFunctions => "system-functions",
        ScenarioSet::Preprocessor => "preprocessor",
        ScenarioSet::ParameterPackage => "parameter-package",
        ScenarioSet::IfQualifiers => "if-qualifiers",
        ScenarioSet::SvVersionSweep => "sv-version-sweep",
        ScenarioSet::FunctionEmitSweep => "function-emit-sweep",
        ScenarioSet::GenerateLoopSweep => "generate-loop-sweep",
        ScenarioSet::TaskEmitSweep => "task-emit-sweep",
        ScenarioSet::ConeFunctionSweep => "cone-function-sweep",
        ScenarioSet::MultiOutputTaskSweep => "multi-output-task-sweep",
        ScenarioSet::MuxIfSweep => "mux-if-sweep",
        ScenarioSet::CaseMuxIfSweep => "case-mux-if-sweep",
        ScenarioSet::CasezMuxIfSweep => "casez-mux-if-sweep",
        ScenarioSet::CaseQualifierSweep => "case-qualifier-sweep",
        ScenarioSet::EmitSurfaceInteraction => "emit-surface-interaction",
        ScenarioSet::NestedGenerateLoopSweep => "nested-generate-loop-sweep",
        ScenarioSet::DecisionOperandSweep => "decision-operand-sweep",
        ScenarioSet::SliceReadSourceSweep => "slice-read-source-sweep",
    }
}

fn artifact_kind_slug(scenario_set: ScenarioSet) -> &'static str {
    match scenario_set {
        ScenarioSet::Phase4Hierarchy | ScenarioSet::InstanceArrays | ScenarioSet::Defparam => {
            "design"
        }
        // The knob-sweep, sv-version, function-emit, generate-loop, task-emit,
        // and cone-function sets are mixed or single-module DUTs, like the
        // Default set; report the coarse "module" label and let each
        // per-scenario report carry its own module/design routing.
        ScenarioSet::Default
        | ScenarioSet::Phase2Share
        | ScenarioSet::Phase3Structured
        | ScenarioSet::SignoffKnobSweep
        | ScenarioSet::FlopForms
        | ScenarioSet::SignedOperators
        | ScenarioSet::GuardedArithmetic
        | ScenarioSet::ExtendedLogic
        | ScenarioSet::MemoryForms
        | ScenarioSet::GatePrimitives
        | ScenarioSet::NoPortModules
        | ScenarioSet::HierarchySyntax
        | ScenarioSet::DataTypes
        | ScenarioSet::SystemFunctions
        | ScenarioSet::Preprocessor
        | ScenarioSet::ParameterPackage
        | ScenarioSet::IfQualifiers
        | ScenarioSet::SvVersionSweep
        | ScenarioSet::FunctionEmitSweep
        | ScenarioSet::GenerateLoopSweep
        | ScenarioSet::TaskEmitSweep
        | ScenarioSet::ConeFunctionSweep
        | ScenarioSet::MultiOutputTaskSweep
        | ScenarioSet::MuxIfSweep
        | ScenarioSet::CaseMuxIfSweep
        | ScenarioSet::CasezMuxIfSweep
        | ScenarioSet::CaseQualifierSweep
        | ScenarioSet::EmitSurfaceInteraction
        | ScenarioSet::NestedGenerateLoopSweep
        | ScenarioSet::DecisionOperandSweep
        | ScenarioSet::SliceReadSourceSweep => "module",
    }
}

impl ToolSummary {
    fn yosys_failed(&self) -> usize {
        self.yosys_without_abc_failed + self.yosys_with_abc_failed
    }

    fn iverilog_failed(&self) -> usize {
        self.iverilog_compile_failed
    }

    fn any_failed(&self) -> bool {
        self.verilator_failed > 0
            || self.yosys_failed() > 0
            || self.iverilog_failed() > 0
            || self.sv2v_failed > 0
            || self.slang_failed > 0
            || self
                .netlist_equiv
                .as_ref()
                .is_some_and(|summary| summary.failure().is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    const TEST_RUNTIME_FINGERPRINT: &str = "test-runtime";

    fn test_cli() -> Cli {
        Cli {
            out: None,
            base_seed: 0,
            modules_per_scenario: 1,
            phase1_gate: false,
            phase2_share_gate: false,
            phase3_structured_gate: false,
            phase4_hierarchy_gate: false,
            signoff_knob_sweep_gate: false,
            flop_forms_gate: false,
            signed_operators_gate: false,
            guarded_arithmetic_gate: false,
            extended_logic_gate: false,
            data_types_gate: false,
            system_functions_gate: false,
            preprocessor_gate: false,
            parameter_package_gate: false,
            if_qualifiers_gate: false,
            memory_forms_gate: false,
            instance_arrays_gate: false,
            gate_primitives_gate: false,
            no_port_modules_gate: false,
            defparam_gate: false,
            hierarchy_syntax_gate: false,
            sv_version_gate: false,
            function_emit_gate: false,
            generate_loop_gate: false,
            task_emit_gate: false,
            cone_function_gate: false,
            multi_output_task_gate: false,
            mux_if_gate: false,
            case_mux_if_gate: false,
            casez_mux_if_gate: false,
            case_qualifier_gate: false,
            emit_surface_interaction_gate: false,
            nested_generate_loop_gate: false,
            decision_operand_gate: false,
            slice_read_source_gate: false,
            list_scenarios: false,
            skip_verilator: false,
            skip_yosys: false,
            verilator_bin: "verilator".to_string(),
            yosys_bin: "yosys".to_string(),
            iverilog_compile: false,
            iverilog_bin: "iverilog".to_string(),
            sv2v: false,
            sv2v_bin: "sv2v".to_string(),
            slang: false,
            slang_bin: "slang".to_string(),
            yosys_mode: YosysMode::WithoutAbc,
            fail_on_coverage_gap: false,
            resume: false,
            diff_sim: false,
            netlist_equiv: false,
            netlist_equiv_cycles: 4,
            netlist_equiv_limit: 30,
            netlist_equiv_script: PathBuf::from(netlist_equiv::DEFAULT_SCRIPT),
            netlist_equiv_python: "python3".to_string(),
            netlist_equiv_absence: OnceCell::new(),
            divergence: false,
        }
    }

    #[test]
    fn flop_forms_gate_requires_all_retained_forms() {
        let cli = Cli::try_parse_from(["tool_matrix", "--flop-forms-gate"]).expect("parse gate");
        let set = select_scenario_set(&cli).expect("select gate");
        assert_eq!(set, ScenarioSet::FlopForms);
        let scenarios = build_scenarios(44, set).expect("build scenarios");
        assert_eq!(scenarios.len(), 15);

        let mut enabled = CoverageSummary::default();
        let mut disabled = CoverageSummary::default();
        for scenario in &scenarios {
            let mut generator = Generator::new(scenario.config.clone());
            let metrics = anvil::metrics::compute(&generator.generate_module());
            assert!(metrics.num_flops > 0, "{}", scenario.name);
            let expected = |enabled| if enabled { metrics.num_flops } else { 0 };
            assert_eq!(
                metrics.num_sync_reset_flops,
                expected(scenario.config.flop_sync_reset_prob == 1.0)
            );
            assert_eq!(
                metrics.num_active_high_async_reset_flops,
                expected(scenario.config.active_high_reset)
            );
            assert_eq!(
                metrics.num_falling_edge_flops,
                expected(scenario.config.falling_edge_clock)
            );
            assert_eq!(
                metrics.num_resetless_flops,
                expected(scenario.config.flop_resetless_prob == 1.0)
            );
            assert_eq!(
                metrics.num_enabled_flops,
                expected(scenario.config.flop_enable_prob == 1.0)
            );
            seed_scenario_coverage(&mut enabled, scenario);
            accumulate_module_coverage(&mut enabled, &metrics);

            let mut config = scenario.config.clone();
            config.flop_sync_reset_prob = 0.0;
            config.active_high_reset = false;
            config.falling_edge_clock = false;
            config.flop_resetless_prob = 0.0;
            config.flop_enable_prob = 0.0;
            let mut generator = Generator::new(config);
            let metrics = anvil::metrics::compute(&generator.generate_module());
            assert!(metrics.num_flops > 0, "{}", scenario.name);
            assert_eq!(metrics.num_sync_reset_flops, 0);
            assert_eq!(metrics.num_active_high_async_reset_flops, 0);
            assert_eq!(metrics.num_falling_edge_flops, 0);
            assert_eq!(metrics.num_resetless_flops, 0);
            assert_eq!(metrics.num_enabled_flops, 0);
            seed_scenario_coverage(&mut disabled, scenario);
            accumulate_module_coverage(&mut disabled, &metrics);
        }

        assert!(compute_coverage_gaps(set, &enabled, None).is_empty());
        assert_eq!(
            compute_coverage_gaps(set, &disabled, None),
            [
                "matrix never retained a flop with synchronous reset",
                "matrix never retained a flop with active-high asynchronous reset",
                "matrix never retained a falling-edge flop",
                "matrix never retained a resetless flop",
                "matrix never retained a flop with an explicit enable",
            ]
        );
    }

    #[test]
    fn signed_operators_gate_checks_retention_per_strategy() {
        let cli = Cli::try_parse_from(["tool_matrix", "--signed-operators-gate"]).unwrap();
        let set = select_scenario_set(&cli).unwrap();
        assert_eq!(set, ScenarioSet::SignedOperators);
        let required = required_scenario_gate_kinds(set).unwrap();
        for seed in [0, 42] {
            let scenarios = build_scenarios(seed, set).unwrap();
            let plan = derive_run_plan(&cli, scenarios.len());
            assert_eq!(plan.total_modules, 6);
            for scenario in scenarios {
                let mut generator = Generator::new(scenario.config.clone());
                let mut coverage = CoverageSummary::default();
                for _ in 0..plan.modules_per_scenario {
                    let module = generator.generate_module();
                    anvil::ir::validate::validate(&module)
                        .unwrap_or_else(|error| panic!("seed {seed}, {}: {error}", scenario.name));
                    let metrics = anvil::metrics::compute(&module);
                    assert!(metrics.num_signed_gates > 0, "{}", scenario.name);
                    accumulate_module_coverage(&mut coverage, &metrics);
                }
                let gaps = missing_gate_kinds(&scenario.name, &coverage, required);
                assert!(gaps.is_empty(), "{gaps:?}");
                assert!(!coverage.gate_categories.contains("other"));

                coverage.gate_kinds.remove("signed_lt");
                assert_eq!(
                    missing_gate_kinds(&scenario.name, &coverage, required),
                    [format!("{} never retained signed_lt", scenario.name)]
                );

                let mut config = scenario.config;
                config.signed_arithmetic_prob = 0.0;
                let mut generator = Generator::new(config);
                let mut unsigned = CoverageSummary::default();
                for _ in 0..plan.modules_per_scenario {
                    let metrics = anvil::metrics::compute(&generator.generate_module());
                    assert_eq!(metrics.num_signed_gates, 0, "{}", scenario.name);
                    accumulate_module_coverage(&mut unsigned, &metrics);
                }
                assert_eq!(
                    missing_gate_kinds(&scenario.name, &unsigned, required).len(),
                    8
                );
            }
        }
    }

    #[test]
    fn memory_inference_rejects_wrong_timing_and_aliased_bytes() {
        let enables: Vec<_> = (3..6).flat_map(|lane| [lane; 8]).collect();
        let inference = serde_json::json!({
            "modules": {
                "dut": {
                    "ports": { "clk": { "bits": [2] } },
                    "cells": {
                        "mem_0": {
                            "type": "$mem_v2",
                            "parameters": {
                                "WIDTH": "11000", "RD_PORTS": "1", "WR_PORTS": "1",
                                "RD_CLK_ENABLE": "1", "WR_CLK_ENABLE": "1",
                                "RD_CLK_POLARITY": "1", "WR_CLK_POLARITY": "1",
                                "RD_TRANSPARENCY_MASK": "0", "RD_COLLISION_X_MASK": "0"
                            },
                            "connections": { "WR_CLK": [2], "RD_CLK": [2], "WR_EN": enables }
                        }
                    }
                }
            }
        });
        let check = |netlist: &serde_json::Value| {
            check_memory_inference_json(netlist, "dut", MemoryForm::ByteWrite, 24)
        };
        let shape = check(&inference).unwrap();
        assert_eq!(shape.byte_enable_groups, Some(3));

        for flag in ["RD_TRANSPARENCY_MASK", "RD_COLLISION_X_MASK"] {
            let mut wrong_timing = inference.clone();
            wrong_timing["modules"]["dut"]["cells"]["mem_0"]["parameters"][flag] = "1".into();
            assert!(check(&wrong_timing)
                .unwrap_err()
                .to_string()
                .contains("sample the old word"));
        }

        let mut aliased = inference;
        let enables = &mut aliased["modules"]["dut"]["cells"]["mem_0"]["connections"]["WR_EN"];
        enables.as_array_mut().unwrap()[8..16].fill(3.into());
        assert!(check(&aliased)
            .unwrap_err()
            .to_string()
            .contains("distinct write enable"));
    }

    #[test]
    fn memory_forms_gate_requires_each_form_in_each_strategy() {
        let cli = Cli::try_parse_from(["tool_matrix", "--memory-forms-gate"]).unwrap();
        let set = select_scenario_set(&cli).unwrap();
        assert_eq!(set, ScenarioSet::MemoryForms);
        let scenarios = build_scenarios(42, set).unwrap();
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(plan.total_modules, 9);
        assert!(plan.fail_on_coverage_gap);
        assert_eq!(memory_form_coverage_gaps(&[]).len(), 9);

        for scenario in scenarios {
            let form = scenario.config.memory_form;
            let module = Generator::new(scenario.config).generate_module();
            anvil::ir::validate::validate(&module).unwrap();
            let metrics = anvil::metrics::compute(&module);
            assert!(memory_form_retained(form, &metrics), "{}", scenario.name);
            assert!(!memory_form_retained(form, &Metrics::default()));
            assert!(!memory_form_retained(MemoryForm::Legacy, &metrics));
        }
    }

    #[test]
    fn guarded_arithmetic_gate_checks_retention_per_strategy() {
        let cli = Cli::try_parse_from(["tool_matrix", "--guarded-arithmetic-gate"]).unwrap();
        let set = select_scenario_set(&cli).unwrap();
        assert_eq!(set, ScenarioSet::GuardedArithmetic);
        let required = required_scenario_gate_kinds(set).unwrap();
        for seed in [0, 42] {
            let scenarios = build_scenarios(seed, set).unwrap();
            let plan = derive_run_plan(&cli, scenarios.len());
            assert_eq!(plan.total_modules, 6);
            assert!(plan.fail_on_coverage_gap);
            for mut scenario in scenarios {
                let mut generator = Generator::new(scenario.config.clone());
                let mut coverage = CoverageSummary::default();
                for _ in 0..plan.modules_per_scenario {
                    let module = generator.generate_module();
                    anvil::ir::validate::validate(&module)
                        .unwrap_or_else(|error| panic!("seed {seed}, {}: {error}", scenario.name));
                    let metrics = anvil::metrics::compute(&module);
                    assert!(
                        metrics.num_guarded_arithmetic_gates > 0,
                        "{}",
                        scenario.name
                    );
                    accumulate_module_coverage(&mut coverage, &metrics);
                }
                let gaps = missing_gate_kinds(&scenario.name, &coverage, required);
                assert!(gaps.is_empty(), "{gaps:?}");
                assert!(!coverage.gate_categories.contains("other"));
                for &kind in required {
                    assert_eq!(gate_kind_category(kind), "arithmetic");
                    assert!(coverage.gate_kinds.remove(kind));
                    assert_eq!(
                        missing_gate_kinds(&scenario.name, &coverage, required),
                        [format!("{} never retained {kind}", scenario.name)]
                    );
                    coverage.gate_kinds.insert(kind.to_string());
                }

                scenario.config.guarded_arithmetic_prob = 0.0;
                let mut generator = Generator::new(scenario.config);
                let mut disabled = CoverageSummary::default();
                for _ in 0..plan.modules_per_scenario {
                    let metrics = anvil::metrics::compute(&generator.generate_module());
                    assert_eq!(metrics.num_guarded_arithmetic_gates, 0, "{}", scenario.name);
                    accumulate_module_coverage(&mut disabled, &metrics);
                }
                assert_eq!(
                    missing_gate_kinds(&scenario.name, &disabled, required).len(),
                    4
                );
            }
        }
    }

    #[test]
    fn extended_logic_gate_checks_retention_per_strategy() {
        let cli = Cli::try_parse_from(["tool_matrix", "--extended-logic-gate"]).unwrap();
        let set = select_scenario_set(&cli).unwrap();
        assert_eq!(set, ScenarioSet::ExtendedLogic);
        let required = required_scenario_gate_kinds(set).unwrap();
        let scenarios = build_scenarios(42, set).unwrap();
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(plan.total_modules, 6);
        assert!(plan.fail_on_coverage_gap);

        for mut scenario in scenarios {
            let mut generator = Generator::new(scenario.config.clone());
            let mut coverage = CoverageSummary::default();
            for _ in 0..plan.modules_per_scenario {
                let module = generator.generate_module();
                anvil::ir::validate::validate(&module).unwrap();
                let metrics = anvil::metrics::compute(&module);
                assert!(metrics.num_extended_logic_gates > 0, "{}", scenario.name);
                accumulate_module_coverage(&mut coverage, &metrics);
            }
            let gaps = missing_gate_kinds(&scenario.name, &coverage, required);
            assert!(gaps.is_empty(), "{gaps:?}");
            assert!(!coverage.gate_categories.contains("other"));

            assert!(coverage.gate_kinds.remove("case_eq"));
            assert_eq!(
                missing_gate_kinds(&scenario.name, &coverage, required),
                [format!("{} never retained case_eq", scenario.name)]
            );

            scenario.config.extended_logic_prob = 0.0;
            let mut generator = Generator::new(scenario.config);
            let mut disabled = CoverageSummary::default();
            for _ in 0..plan.modules_per_scenario {
                let metrics = anvil::metrics::compute(&generator.generate_module());
                assert_eq!(metrics.num_extended_logic_gates, 0, "{}", scenario.name);
                accumulate_module_coverage(&mut disabled, &metrics);
            }
            assert_eq!(
                missing_gate_kinds(&scenario.name, &disabled, required).len(),
                8
            );
        }
    }

    #[test]
    fn data_type_gate_matches_source_and_metrics_for_every_case() {
        let cli = Cli::try_parse_from(["tool_matrix", "--data-types-gate"]).unwrap();
        let set = select_scenario_set(&cli).unwrap();
        assert_eq!(set, ScenarioSet::DataTypes);
        let cases = data_type_cases(0);
        let plan = derive_run_plan(&cli, cases.len());
        assert_eq!(plan.total_modules, 9);
        assert!(plan.fail_on_coverage_gap);

        for case in cases {
            let mut generator = Generator::new(case.config.clone());
            let mut metrics = DataTypeCounts::default();
            let sv = if case.config.effective_hierarchy_depth_range().is_some() {
                let design = generator.generate_design();
                anvil::ir::validate::validate_design(&design).unwrap();
                for (_, summary) in anvil::metrics::compute_design_modules(&design) {
                    metrics.add_metrics(&summary);
                }
                anvil::emit::to_sv_design_versioned(&design, case.config.sv_version)
            } else {
                let module = generator.generate_module();
                anvil::ir::validate::validate(&module).unwrap();
                metrics.add_metrics(&anvil::metrics::compute(&module));
                anvil::emit::to_sv_versioned(&module, case.config.sv_version)
            };
            let mut actual = DataTypeCounts::default();
            actual.add_source(&sv);
            assert_eq!(metrics, case.counts, "{}", case.name);
            assert_eq!(actual, metrics, "{}", case.name);

            if case.name == "data_type_integer" {
                let mut changed = DataTypeCounts::default();
                changed.add_source(&sv.replace("output integer unsigned", "output int unsigned"));
                assert_eq!(
                    changed.integer_outputs,
                    BTreeMap::from([("int".to_owned(), 2)])
                );
                assert_ne!(changed, metrics);
            }
        }
    }

    #[test]
    fn system_function_gate_matches_source_and_metrics_for_every_case() {
        let cli = Cli::try_parse_from(["tool_matrix", "--system-functions-gate"]).unwrap();
        assert_eq!(
            select_scenario_set(&cli).unwrap(),
            ScenarioSet::SystemFunctions
        );
        let cases = system_function_cases(0);
        let plan = derive_run_plan(&cli, cases.len());
        assert_eq!(plan.total_modules, 4);
        assert!(plan.fail_on_coverage_gap);

        for case in cases {
            let module = Generator::new(case.config.clone()).generate_module();
            anvil::ir::validate::validate(&module).unwrap();
            let sv = anvil::emit::to_sv_versioned(&module, case.config.sv_version);
            let mut metrics = SystemFunctionCounts::default();
            metrics.add_metrics(&anvil::metrics::compute(&module));
            let mut source = SystemFunctionCounts::default();
            source.add_source(&sv);
            assert_eq!(metrics, case.counts, "{}", case.name);
            assert_eq!(source, metrics, "{}", case.name);

            if case.name == "seq_bit_queries" {
                let mut changed = SystemFunctionCounts::default();
                changed.add_source(&sv.replacen("$onehot(", "$onehot0(", 1));
                assert_eq!(changed.onehot, source.onehot - 1);
                assert_eq!(changed.onehot0, source.onehot0 + 1);
                assert_ne!(changed, metrics);
            }
        }
    }

    #[test]
    fn preprocessor_gate_detects_a_changed_compilation_directive() {
        let cli = Cli::try_parse_from(["tool_matrix", "--preprocessor-gate"]).unwrap();
        assert_eq!(
            select_scenario_set(&cli).unwrap(),
            ScenarioSet::Preprocessor
        );
        let cases = preprocessor_cases(0);
        let plan = derive_run_plan(&cli, cases.len());
        assert_eq!(plan.total_modules, 3);
        assert!(plan.fail_on_coverage_gap);

        let case = &cases[1];
        let module = Generator::new(case.config.clone()).generate_module();
        let mut metrics = PreprocessorCounts::default();
        metrics.add_metrics(&anvil::metrics::compute(&module));
        assert_eq!(metrics, case.counts);
        let sv = anvil::emit::to_sv_versioned(&module, case.config.sv_version);
        let mut original = PreprocessorCounts::default();
        original.add_source(&sv);
        assert_eq!(original, metrics);

        let mut changed = PreprocessorCounts::default();
        changed.add_source(&sv.replace("`timescale 1ns/1ps", "`timescale 10ns/1ns"));
        assert_eq!(changed.module_preambles, 0);
        assert_eq!(changed.module_footers, 1);
        assert_ne!(changed, metrics);
    }

    #[test]
    fn parameter_package_gate_detects_a_changed_package_width() {
        let cli = Cli::try_parse_from(["tool_matrix", "--parameter-package-gate"]).unwrap();
        assert_eq!(
            select_scenario_set(&cli).unwrap(),
            ScenarioSet::ParameterPackage
        );
        let cases = parameter_package_cases(0);
        let plan = derive_run_plan(&cli, cases.len());
        assert_eq!(plan.total_modules, 4);
        assert!(plan.fail_on_coverage_gap);

        for case in cases {
            let module = Generator::new(case.config.clone()).generate_module();
            anvil::ir::validate::validate(&module).unwrap();
            let mut metrics = ParameterPackageCounts::default();
            metrics.add_metrics(&anvil::metrics::compute(&module));
            assert_eq!(metrics, case.counts, "{}", case.name);
            let sv = anvil::emit::to_sv_versioned(&module, case.config.sv_version);
            let mut source = ParameterPackageCounts::default();
            source.add_source(&sv);
            assert_eq!(source, metrics, "{}", case.name);

            if case.name == "packaged_power_widths" {
                let mut changed = ParameterPackageCounts::default();
                changed.add_source(&sv.replacen(
                    "localparam int WIDTH_3 = 3;",
                    "localparam int WIDTH_3 = 1;",
                    1,
                ));
                assert_eq!(changed.power_width_packages, source.power_width_packages);
                assert_eq!(
                    changed.qualified_power_widths,
                    source.qualified_power_widths - 1
                );
                assert_ne!(changed, metrics);
            }
        }
    }

    #[test]
    fn if_qualifier_gate_checks_retained_keywords_and_icarus_plan() {
        let cli = Cli::try_parse_from(["tool_matrix", "--if-qualifiers-gate"]).unwrap();
        assert_eq!(
            select_scenario_set(&cli).unwrap(),
            ScenarioSet::IfQualifiers
        );
        let scenarios = build_scenarios(0, ScenarioSet::IfQualifiers).unwrap();
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(plan.total_modules, 7);
        assert!(plan.fail_on_coverage_gap);
        assert_eq!(
            select_diff_sim_subset(&scenarios),
            ["unqualified_masked_if"]
        );
        assert_eq!(
            scenarios
                .iter()
                .filter(|case| scenario_emits_qualified_if_chain(case))
                .count(),
            6
        );
        assert!(!scenario_emits_qualified_if_chain(&scenarios[0]));

        for case in if_qualifier_cases(0) {
            let module = Generator::new(case.config.clone()).generate_module();
            anvil::ir::validate::validate(&module).unwrap();
            let mut metrics = IfQualifierCounts::default();
            metrics.add_metrics(&anvil::metrics::compute(&module));
            assert_eq!(metrics, case.counts, "{}", case.name);
            let sv = anvil::emit::to_sv_versioned(&module, case.config.sv_version);
            let mut source = IfQualifierCounts::default();
            source.add_source(&sv);
            assert_eq!(source, metrics, "{}", case.name);

            if case.name == "unique0_masked_if" {
                let mut changed = IfQualifierCounts::default();
                changed.add_source(&sv.replacen("unique0 if (", "if (", 1));
                assert_eq!(changed.masked_chains, metrics.masked_chains);
                assert_eq!(changed.qualifiers.get("unique0"), Some(&3));
                assert_ne!(changed, metrics);
            }
        }
    }

    #[test]
    fn emission_gates_require_clean_acceptance_in_each_tool_column() {
        let mut summary = ToolSummary::default();
        assert_eq!(required_clean_tool_gaps(&summary, 1, 1).len(), 4);
        for column in [
            "verilator",
            "yosys-without-abc",
            "yosys-with-abc",
            "iverilog-compile",
        ] {
            summary.acceptance.insert(
                column,
                AcceptanceCounts {
                    accepted: 1,
                    completed: 1,
                    ..AcceptanceCounts::default()
                },
            );
        }
        assert!(required_clean_tool_gaps(&summary, 1, 1).is_empty());
        let iverilog = summary.acceptance.get_mut("iverilog-compile").unwrap();
        iverilog.accepted = 0;
        iverilog.warned = 1;
        assert_eq!(
            required_clean_tool_gaps(&summary, 1, 1),
            ["iverilog-compile accepted 0 DUTs without warnings, expected 1"]
        );
    }

    fn temp_test_dir(label: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time went backwards")
            .as_nanos();
        let dir = anvil::paths::sandbox_root().join(format!(
            "anvil-tool-matrix-{label}-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn scenario_names_are_unique() {
        let scenarios = build_scenarios(7, ScenarioSet::Default).expect("build scenarios");
        let mut names = BTreeSet::new();
        for scenario in scenarios {
            assert!(names.insert(scenario.name));
        }
    }

    #[test]
    fn matrix_covers_every_factorization_rung() {
        let scenarios = build_scenarios(0, ScenarioSet::Default).expect("build scenarios");
        let mut levels = BTreeSet::new();
        let mut saw_relaxed = false;
        for scenario in scenarios {
            if scenario.config.identity_mode == IdentityMode::Relaxed {
                saw_relaxed = true;
            }
            levels.insert(factorization_level_slug(
                scenario.config.factorization_level,
            ));
        }
        assert!(saw_relaxed);
        assert_eq!(
            levels,
            BTreeSet::from([
                "none",
                "cse",
                "operand-unique",
                "commutative",
                "associative",
                "constant-fold",
                "peephole",
                "e-graph",
            ])
        );
    }

    #[test]
    fn matrix_covers_all_construction_strategies() {
        let scenarios = build_scenarios(0, ScenarioSet::Default).expect("build scenarios");
        let mut strategies = BTreeSet::new();
        for scenario in scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
        }
        assert_eq!(
            strategies,
            BTreeSet::from(["interleaved", "sequential", "shuffled"])
        );
    }

    #[test]
    fn coverage_gaps_detect_missing_categories() {
        let coverage = CoverageSummary::default();
        let gaps = compute_coverage_gaps(ScenarioSet::Default, &coverage, None);
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("missing construction strategy sequential")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("missing gate category arithmetic")));
        assert!(gaps.iter().any(|gap| gap.contains("priority-encoder")));
        assert!(gaps.iter().any(|gap| gap.contains("multi-clock module")));
        assert!(gaps.iter().any(|gap| gap.contains("2-flop CDC")));
        assert!(gaps.iter().any(|gap| gap.contains("N-flop CDC")));
    }

    // --- SHADOW-ENUMERATION-SWEEP.4 (decision `0033`): the coverage merger ----

    /// Every [`CoverageSummary`] fact set to a non-default value — the fixture
    /// for the two `merge_coverage` guards below.
    ///
    /// **Deliberately exhaustive** (no `..Default::default()`), which makes it
    /// decision `0033`'s rung **R2**: adding a field to `CoverageSummary`
    /// without adding it here is an `E0063` compile error, so the fixture
    /// cannot fall behind the struct it populates. That is what keeps these
    /// guards from being a 149-entry hand-maintained list — the compiler
    /// maintains it. The values carry no meaning; they only differ from
    /// `default()`.
    fn every_coverage_fact_set() -> CoverageSummary {
        CoverageSummary {
            construction_strategies: BTreeSet::from(["probe".to_string()]),
            identity_modes: BTreeSet::from(["probe".to_string()]),
            factorization_levels: BTreeSet::from(["probe".to_string()]),
            share_prob_values: BTreeSet::from(["probe".to_string()]),
            hierarchy_depths: BTreeSet::from(["probe".to_string()]),
            hierarchy_leaf_module_counts: BTreeSet::from(["probe".to_string()]),
            hierarchy_child_instance_counts: BTreeSet::from(["probe".to_string()]),
            hierarchy_child_source_modes: BTreeSet::from(["probe".to_string()]),
            hierarchy_child_instance_override_profiles: BTreeSet::from(["probe".to_string()]),
            gate_categories: BTreeSet::from(["probe".to_string()]),
            gate_kinds: BTreeSet::from(["probe".to_string()]),
            knob_attempts_seen: BTreeSet::from(["probe".to_string()]),
            knob_fires_seen: BTreeSet::from(["probe".to_string()]),
            saw_hierarchy_design: true,
            saw_multifile_design: true,
            saw_instance_module: true,
            saw_instance_output_node: true,
            saw_reused_child_definition: true,
            saw_underinstantiated_library: true,
            saw_on_demand_child_sourcing: true,
            saw_profiled_child_interface_synthesis: true,
            saw_hierarchy_sibling_routing: true,
            saw_hierarchy_registered_sibling_routing: true,
            saw_hierarchy_registered_sibling_mixed_support_routing: true,
            saw_recursive_hierarchy_registered_sibling_mixed_support_routing: true,
            saw_hierarchy_direct_sibling_parent_cone_instance_routing: true,
            saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing: true,
            saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing: true,
            saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing: true,
            saw_hierarchy_registered_parent_composed_routing: true,
            saw_hierarchy_registered_mixed_support_routing: true,
            saw_recursive_hierarchy_registered_mixed_support_routing: true,
            saw_hierarchy_registered_multistage_routing: true,
            saw_recursive_hierarchy_registered_multistage_routing: true,
            saw_recursive_hierarchy_registered_multistage_mixed_support_routing: true,
            saw_hierarchy_registered_multistage_sibling_routing: true,
            saw_recursive_hierarchy_registered_multistage_sibling_routing: true,
            saw_hierarchy_registered_multistage_parent_cone_instance_routing: true,
            saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing: true,
            saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing: true,
            saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing: true,
            saw_hierarchy_parent_composed_parent_cone_instance_flop_routing: true,
            saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing: true,
            saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing: true,
            saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing: true,
            saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing: true,
            saw_hierarchy_registered_parent_cone_instance_routing: true,
            saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing: true,
            saw_hierarchy_parent_composed_child_inputs: true,
            saw_hierarchy_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_mixed_support_child_inputs: true,
            saw_hierarchy_parent_cone_instance_routing: true,
            saw_hierarchy_parent_cone_instance_mixed_support_routing: true,
            saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing: true,
            saw_hierarchy_parent_cone_instance_outputs: true,
            saw_recursive_hierarchy_parent_cone_instance_outputs: true,
            saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs: true,
            saw_hierarchy_parent_cone_instance_flop_outputs: true,
            saw_recursive_hierarchy_parent_cone_instance_flop_outputs: true,
            saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs: true,
            saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs: true,
            saw_multiple_parent_cone_instances_per_parent: true,
            saw_recursive_multiple_parent_cone_instances_per_parent: true,
            saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs: true,
            saw_recursive_multiple_parent_cone_instances_per_parent_through_flops: true,
            saw_hierarchy_parent_local_flops: true,
            saw_recursive_hierarchy: true,
            saw_per_depth_branching_metrics: true,
            saw_mixed_leaf_depth_hierarchy: true,
            saw_hierarchy_parent_composition: true,
            saw_hierarchy_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_stateful_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_parent_local_flops: true,
            saw_recursive_hierarchy_depth_3_parent_local_flops: true,
            saw_recursive_hierarchy_depth_3_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_3_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_4_parent_local_flops: true,
            saw_recursive_hierarchy_depth_4_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_4_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_5_parent_local_flops: true,
            saw_recursive_hierarchy_depth_5_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_5_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_6_parent_local_flops: true,
            saw_recursive_hierarchy_depth_6_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_6_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_7_parent_local_flops: true,
            saw_recursive_hierarchy_depth_7_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_depth_7_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs: true,
            saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs: true,
            saw_recursive_hierarchy_three_stage_registered_parent_composed_chain: true,
            saw_recursive_parent_cone_helper_budget_5: true,
            saw_recursive_hierarchy_canonical_module_signature_diversity: true,
            saw_design_with_structurally_duplicate_modules: true,
            saw_recursive_hierarchy_module_dedup_active: true,
            saw_width_parameterized_design: true,
            saw_packed_aggregate_design: true,
            saw_inferrable_memory_design: true,
            saw_fsm_design: true,
            saw_mealy_fsm_design: true,
            saw_sync_reset_flops: true,
            saw_active_high_async_reset_flops: true,
            saw_falling_edge_flops: true,
            saw_resetless_flops: true,
            saw_enabled_flops: true,
            saw_operand_duplication: true,
            saw_mux_arm_duplication: true,
            saw_array_packed_aggregate_design: true,
            saw_memory_fsm_interplay_design: true,
            saw_sv_version_targeted_acceptance: true,
            saw_sv_version_2012_targeted_acceptance: true,
            saw_sv_version_2017_targeted_acceptance: true,
            saw_sv_version_2023_targeted_acceptance: true,
            saw_sv_version_2023_soft_union_upopt: true,
            saw_combinational_function_emit: true,
            saw_generate_loop_emit: true,
            saw_combinational_task_emit: true,
            saw_cone_function_emit: true,
            saw_multi_output_task_emit: true,
            saw_mux_if_emit: true,
            saw_case_mux_if_emit: true,
            saw_casez_mux_if_emit: true,
            saw_nested_generate_loop_emit: true,
            saw_structured_gate_with_no_static_fold: true,
            saw_static_fold: true,
            saw_slice_read_source: true,
            saw_unique_case_qualifier: true,
            saw_priority_case_qualifier: true,
            saw_case_qualifier_beside_if_chain: true,
            saw_multi_surface_emit_interaction: true,
            saw_all_emit_surfaces_in_one_module: true,
            saw_all_emit_surfaces_with_version_gated_in_one_module: true,
            max_distinct_emit_surfaces: 9,
            saw_design_with_cross_simulator_agreement: true,
            saw_acceptance_divergence: true,
            saw_multi_clock_design: true,
            saw_cdc_2_flop_synchronizer: true,
            saw_cdc_nflop_synchronizer: true,
            saw_comb_only_module: true,
            saw_sequential_module: true,
            saw_priority_encoder: true,
            saw_comb_mux_one_hot: true,
            saw_comb_mux_encoded: true,
            saw_case_mux: true,
            saw_casez_mux: true,
            saw_for_fold: true,
            saw_variable_shift: true,
            saw_flop_mux_one_hot: true,
            saw_flop_mux_encoded: true,
            saw_semantic_gate_merge: true,
            saw_flop_merge: true,
        }
    }

    /// `SHADOW-ENUMERATION-SWEEP.4` (decision `0033`, severity **S1**) —
    /// [`merge_coverage`] unions **every** `CoverageSummary` field.
    ///
    /// **The defect this guards.** `merge_coverage` hand-merges 149 fields.
    /// A forgotten line compiles cleanly, and that fact then never unions
    /// across scenarios. Decision `0033` §3 measured the blast radius honestly:
    /// every merge is monotone (`135 |=` + `13 extend` + `1 max`), so the
    /// omission can only **under**-report, and 134 of the 149 fields are read
    /// by [`compute_coverage_gaps`] — whose gaps are all `if !coverage.saw_x`
    /// — so a forgotten merge there yields a *spurious* gap and the gate bails
    /// **loudly**. The genuinely silent surface is the 15 ungated facts, several
    /// of which `ROADMAP.md`/`USER_GUIDE.md` cite as Phase-4 hierarchy
    /// evidence. Hence S1, not
    /// S3 — but a guard that costs one test and needs no per-field list is
    /// still worth having.
    ///
    /// Leg 1: merging a fully-set source into `default()` must reproduce the
    /// source exactly. Compared through serde, so no field is named here.
    #[test]
    fn merge_coverage_unions_every_coverage_fact() {
        let src = every_coverage_fact_set();
        let mut dst = CoverageSummary::default();
        merge_coverage(&mut dst, &src);

        let expected = serde_json::to_value(&src).expect("serialize src");
        let merged = serde_json::to_value(&dst).expect("serialize dst");
        let (expected, merged) = match (expected, merged) {
            (serde_json::Value::Object(a), serde_json::Value::Object(b)) => (a, b),
            _ => panic!("CoverageSummary is not a JSON object"),
        };

        assert!(
            expected.len() > 100,
            "the fixture projected only {} facts — the probe has stopped \
             measuring anything and must be repaired, not deleted",
            expected.len()
        );
        let dropped: Vec<&String> = expected
            .keys()
            .filter(|key| expected.get(key.as_str()) != merged.get(key.as_str()))
            .collect();
        assert!(
            dropped.is_empty(),
            "merge_coverage never unions these facts across scenarios: {dropped:?}"
        );
    }

    /// Leg 2 — [`merge_coverage`] unions each fact into **its own** field.
    ///
    /// Leg 1 cannot see a cross-wired or leaky merge line
    /// (`dst.a |= src.b`, or a line that also writes a neighbour): with every
    /// source fact set, both fields end up `true` either way. This leg feeds a
    /// **single** fact at a time and asserts exactly that field moved.
    /// `SHADOW-ENUMERATION-SWEEP.5` measured that blind spot rather than
    /// assuming it, and 149 near-identical merge lines with long shared name
    /// prefixes are precisely where the slip is likely.
    ///
    /// The per-field sources are built by serde from the exhaustive fixture, so
    /// this leg introduces no second list either.
    #[test]
    fn merge_coverage_unions_each_fact_into_its_own_field() {
        let full = match serde_json::to_value(every_coverage_fact_set()).unwrap() {
            serde_json::Value::Object(map) => map,
            _ => panic!("CoverageSummary is not a JSON object"),
        };
        let empty = match serde_json::to_value(CoverageSummary::default()).unwrap() {
            serde_json::Value::Object(map) => map,
            _ => panic!("CoverageSummary is not a JSON object"),
        };

        for (fact, value) in &full {
            let mut one = serde_json::Map::new();
            one.insert(fact.clone(), value.clone());
            let src: CoverageSummary = serde_json::from_value(serde_json::Value::Object(one))
                .unwrap_or_else(|err| {
                    panic!("single-fact source for {fact} did not deserialize: {err}")
                });

            let mut dst = CoverageSummary::default();
            merge_coverage(&mut dst, &src);
            let merged = match serde_json::to_value(&dst).unwrap() {
                serde_json::Value::Object(map) => map,
                _ => panic!("CoverageSummary is not a JSON object"),
            };

            let moved: Vec<&String> = empty
                .keys()
                .filter(|key| empty.get(key.as_str()) != merged.get(key.as_str()))
                .collect();
            assert_eq!(
                moved,
                vec![fact],
                "merging only `{fact}` must move only `{fact}`"
            );
        }
    }

    /// `SHADOW-ENUMERATION-SWEEP.3` (decision `0033`, repair rung **R3**) — the
    /// [`GATES`] table cannot fall behind the CLI.
    ///
    /// The expected set is **derived from clap's own `Cli` metadata**, not from a
    /// second hand-written list — the `knob_catalog_classifies_every_field`
    /// pattern. Adding a `*_gate` flag to `Cli` without registering it here
    /// therefore fails the build, which is the whole point: before the table, such
    /// a flag would silently run one unit per scenario, select
    /// `ScenarioSet::Default`, and — worst — leave `fail_on_coverage_gap` unset, so
    /// the gate would compute its coverage gaps, ignore them, and exit `0`.
    #[test]
    fn every_cli_gate_flag_is_registered() {
        use clap::CommandFactory;

        let from_cli: BTreeSet<String> = Cli::command()
            .get_arguments()
            .filter_map(|arg| arg.get_long())
            .filter(|long| long.ends_with("-gate"))
            .map(|long| format!("--{long}"))
            .collect();
        let from_table: BTreeSet<String> = GATES.iter().map(|gate| gate.flag.to_string()).collect();

        assert!(
            !from_cli.is_empty(),
            "the clap-derived gate-flag probe found nothing — it has stopped \
             measuring anything and must be repaired, not deleted"
        );
        assert_eq!(
            from_table,
            from_cli,
            "every --*-gate flag on `Cli` must have exactly one GATES row \
             (missing here: {:?}; stale here: {:?})",
            from_cli.difference(&from_table).collect::<Vec<_>>(),
            from_table.difference(&from_cli).collect::<Vec<_>>()
        );
    }

    /// Each registered gate selects a **distinct** scenario set, so a copy-pasted
    /// row cannot silently route a new gate at an existing gate's scenarios.
    /// `--phase1-gate` is the one gate that legitimately maps to
    /// [`ScenarioSet::Default`] — it raises the corpus size over the built-in set
    /// rather than selecting a dedicated one.
    #[test]
    fn every_registered_gate_selects_a_distinct_scenario_set() {
        let mut seen = BTreeSet::new();
        for gate in GATES {
            assert!(
                seen.insert(scenario_set_slug(gate.scenario_set)),
                "{} reuses scenario set {}",
                gate.flag,
                scenario_set_slug(gate.scenario_set)
            );
        }
        assert_eq!(
            GATES
                .iter()
                .find(|gate| gate.scenario_set == ScenarioSet::Default)
                .map(|gate| gate.flag),
            Some("--phase1-gate"),
            "only --phase1-gate may run over the built-in scenario set"
        );
    }

    /// Every registered gate arms the coverage-gap `bail!` **and** raises the unit
    /// floor above the ungated default — the two properties whose per-gate
    /// enumeration used to be silent on omission. Driven from the table, so it
    /// covers a fifteenth gate and a sixteenth alike.
    #[test]
    fn every_registered_gate_arms_the_coverage_gap_check_and_raises_units() {
        for gate in GATES {
            // The flag is turned on **through clap**, not through a hand-written
            // flag→field switch — which would be a seventh copy of the very set
            // this leaf exists to collapse. It also proves each `GateSpec.flag`
            // string is a real CLI flag rather than a plausible-looking typo.
            let cli = Cli::try_parse_from(["tool_matrix", gate.flag])
                .unwrap_or_else(|err| panic!("{} is not a parseable flag: {err}", gate.flag));

            assert!(
                (gate.enabled)(&cli),
                "{}: the GATES row reads the wrong Cli field",
                gate.flag
            );
            assert_eq!(
                select_scenario_set(&cli).expect("select"),
                gate.scenario_set,
                "{}: selects the wrong scenario set",
                gate.flag
            );

            let scenario_count = build_scenarios(0, gate.scenario_set)
                .expect("build scenarios")
                .len();
            let plan = derive_run_plan(&cli, scenario_count);
            assert!(
                plan.fail_on_coverage_gap,
                "{}: a gate that does not arm the coverage-gap bail! CANNOT FAIL",
                gate.flag
            );
            match gate.unit_floor {
                UnitFloor::TotalAtLeast(total) => assert!(
                    plan.total_modules >= total,
                    "{}: total {} < floor {total}",
                    gate.flag,
                    plan.total_modules
                ),
                UnitFloor::PerScenario(per) => assert!(
                    plan.modules_per_scenario >= per,
                    "{}: per-scenario {} < floor {per}",
                    gate.flag,
                    plan.modules_per_scenario
                ),
            }
        }
    }

    /// The `MatrixReport` records **every** registered gate's flag, so a gate
    /// cannot run without the report saying which gate produced it — the banked
    /// digest reads this field. Derived from the flag (`--phase1-gate` ⇒
    /// `phase1_gate`), so the report's gate fields are not a second list either.
    #[test]
    fn matrix_report_records_every_registered_gate_flag() {
        let report = MatrixReport {
            phase1_gate: true,
            ..MatrixReport::default()
        };
        let value = serde_json::to_value(&report).expect("serialize report");
        let object = value.as_object().expect("report is a JSON object");
        for gate in GATES {
            let field = gate_report_field(gate.flag);
            assert!(
                object.contains_key(&field),
                "{} has no `{field}` field in MatrixReport",
                gate.flag
            );
        }
        assert_eq!(
            object.get("phase1_gate"),
            Some(&serde_json::Value::Bool(true)),
            "the derived field name must address the real report field"
        );
    }

    /// The mutual-exclusion message names every registered flag, derived from the
    /// table rather than retyped — the sixth (cosmetic) site of the same
    /// enumeration.
    #[test]
    fn two_gates_are_rejected_with_a_message_naming_every_registered_flag() {
        let mut cli = test_cli();
        cli.phase1_gate = true;
        cli.mux_if_gate = true;
        let err = select_scenario_set(&cli).expect_err("two gates must be rejected");
        let message = err.to_string();
        for gate in GATES {
            assert!(
                message.contains(gate.flag),
                "the exclusivity message omits {}",
                gate.flag
            );
        }
        assert!(message.ends_with("are mutually exclusive"));
    }

    #[test]
    fn phase1_gate_raises_modules_per_scenario_to_cover_1000_modules() {
        let mut cli = test_cli();
        cli.phase1_gate = true;
        let scenario_count = build_scenarios(0, ScenarioSet::Default)
            .expect("build scenarios")
            .len();

        let plan = derive_run_plan(&cli, scenario_count);
        assert_eq!(
            plan.modules_per_scenario,
            PHASE1_MIN_TOTAL_MODULES.div_ceil(scenario_count)
        );
        assert!(plan.total_modules >= PHASE1_MIN_TOTAL_MODULES);
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn phase1_gate_preserves_larger_explicit_module_count() {
        let mut cli = test_cli();
        cli.phase1_gate = true;
        cli.modules_per_scenario = 100;
        let scenario_count = build_scenarios(0, ScenarioSet::Default)
            .expect("build scenarios")
            .len();

        let plan = derive_run_plan(&cli, scenario_count);
        assert_eq!(plan.modules_per_scenario, 100);
        assert_eq!(plan.total_modules, scenario_count * 100);
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn phase2_share_gate_raises_modules_per_scenario_for_share_sweep() {
        let mut cli = test_cli();
        cli.phase2_share_gate = true;

        let plan = derive_run_plan(&cli, 18);
        assert_eq!(plan.modules_per_scenario, 12);
        assert_eq!(plan.total_modules, 216);
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn phase2_share_matrix_covers_requested_share_prob_levels() {
        let scenarios = build_scenarios(0, ScenarioSet::Phase2Share).expect("build scenarios");
        let mut share_probs = BTreeSet::new();
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            share_probs.insert(share_prob_label(scenario.config.share_prob));
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            assert_eq!(scenario.config.identity_mode, IdentityMode::NodeId);
            assert_eq!(
                scenario.config.factorization_level,
                FactorizationLevel::EGraph
            );
        }
        assert_eq!(scenarios.len(), 18);
        assert_eq!(
            share_probs,
            BTreeSet::from(["0.0".to_string(), "0.3".to_string(), "0.9".to_string()])
        );
        assert_eq!(
            strategies,
            BTreeSet::from(["interleaved", "sequential", "shuffled"])
        );
    }

    #[test]
    fn phase3_structured_gate_raises_modules_per_scenario_for_surface_gate() {
        let mut cli = test_cli();
        cli.phase3_structured_gate = true;

        let plan = derive_run_plan(&cli, 21);
        assert_eq!(plan.modules_per_scenario, 10);
        assert_eq!(plan.total_modules, 210);
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn phase3_structured_matrix_covers_requested_surface_profiles() {
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase3Structured).expect("build phase3 scenarios");
        let mut strategies = BTreeSet::new();
        let mut names = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            names.insert(scenario.name.clone());
            assert_eq!(scenario.config.identity_mode, IdentityMode::NodeId);
            assert_eq!(
                scenario.config.factorization_level,
                FactorizationLevel::EGraph
            );
        }
        assert_eq!(scenarios.len(), 21);
        assert_eq!(names.len(), 21);
        assert_eq!(
            strategies,
            BTreeSet::from(["interleaved", "sequential", "shuffled"])
        );
        for suffix in [
            "phase3_comb_mux",
            "phase3_case_mux",
            "phase3_casez_mux",
            "phase3_for_fold",
            "phase3_priority_encoder",
            "phase3_flop_mix",
            "phase3_slice_concat_varshift",
        ] {
            assert!(
                names.iter().any(|name| name.ends_with(suffix)),
                "expected at least one phase3 scenario ending with {suffix}"
            );
        }
    }

    #[test]
    fn phase3_structured_coverage_requires_slice_concat_and_variable_shift() {
        let coverage = CoverageSummary {
            construction_strategies: BTreeSet::from([
                "interleaved".to_string(),
                "sequential".to_string(),
                "shuffled".to_string(),
            ]),
            identity_modes: BTreeSet::from(["node-id".to_string()]),
            factorization_levels: BTreeSet::from(["e-graph".to_string()]),
            gate_categories: BTreeSet::from(["shift".to_string(), "structural".to_string()]),
            gate_kinds: BTreeSet::from(["mux".to_string()]),
            knob_attempts_seen: BTreeSet::from([
                "flop_prob".to_string(),
                "flop_mux_encoding_prob".to_string(),
                "comb_mux_prob".to_string(),
                "comb_mux_encoding_prob".to_string(),
                "case_mux_prob".to_string(),
                "casez_mux_prob".to_string(),
                "for_fold_prob".to_string(),
                "priority_encoder_prob".to_string(),
                "const_shift_amount_prob".to_string(),
            ]),
            saw_comb_only_module: true,
            saw_sequential_module: true,
            saw_priority_encoder: true,
            saw_comb_mux_one_hot: true,
            saw_comb_mux_encoded: true,
            saw_case_mux: true,
            saw_casez_mux: true,
            saw_for_fold: true,
            saw_flop_mux_one_hot: true,
            saw_flop_mux_encoded: true,
            ..CoverageSummary::default()
        };

        let gaps = compute_coverage_gaps(ScenarioSet::Phase3Structured, &coverage, None);
        assert!(gaps.iter().any(|gap| gap.contains("selectable slice")));
        assert!(gaps.iter().any(|gap| gap.contains("selectable concat")));
        assert!(gaps.iter().any(|gap| gap.contains("variable shift")));
    }

    #[test]
    fn phase4_hierarchy_gate_raises_designs_per_scenario_for_matrix() {
        let mut cli = test_cli();
        cli.phase4_hierarchy_gate = true;
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase4Hierarchy).expect("build phase4 scenarios");

        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(plan.modules_per_scenario, 4);
        assert_eq!(plan.total_modules, 900);
        assert!(plan.fail_on_coverage_gap);
    }

    // ===============================================================
    // SIGNOFF-AUTOMATION-EXPANSION.2b — cargo-portable proofs of the
    // focused richer-knob-sweep gate wiring (scenario set, CLI flag,
    // run-plan, per-knob config shaping, gap requirements). The
    // downstream-clean bank is the repo-owned report, run separately
    // with real tools.
    // ===============================================================

    #[test]
    fn signoff_knob_sweep_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.signoff_knob_sweep_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--signoff-knob-sweep-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.signoff_knob_sweep_gate);
    }

    #[test]
    fn signoff_knob_sweep_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.signoff_knob_sweep_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::SignoffKnobSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::SignoffKnobSweep).expect("build");
        // four knobs x three construction strategies.
        assert_eq!(scenarios.len(), 12);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(plan.modules_per_scenario, 4);
        assert_eq!(plan.total_modules, 48);
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn signoff_knob_sweep_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.signoff_knob_sweep_gate = true;
        cli.phase4_hierarchy_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn signoff_knob_sweep_scenarios_force_each_unswept_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::SignoffKnobSweep).expect("build");
        let mut strategies = BTreeSet::new();
        let (mut operand, mut mux, mut array_agg, mut mem_fsm) = (0, 0, 0, 0);
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            if scenario.name.ends_with("signoff_operand_duplication") {
                operand += 1;
                assert_eq!(cfg.operand_duplication_rate, 1.0);
                assert!(cfg.gate_arith_weight > 0);
                // single-module DUT, not a hierarchy design.
                assert!(cfg.effective_hierarchy_depth_range().is_none());
            } else if scenario.name.ends_with("signoff_mux_arm_duplication") {
                mux += 1;
                assert_eq!(cfg.mux_arm_duplication_rate, 1.0);
                assert_eq!(cfg.min_mux_arms, 2);
                assert_eq!(cfg.max_mux_arms, 2);
                assert!(cfg.effective_hierarchy_depth_range().is_none());
            } else if scenario.name.ends_with("signoff_array_packed_aggregate") {
                array_agg += 1;
                assert_eq!(cfg.aggregate_prob, 1.0);
                assert_eq!(cfg.aggregate_array_prob, 1.0);
                // uniform width is load-bearing for the ArrayPacked projection.
                assert_eq!(cfg.min_width, cfg.max_width);
                assert!(cfg.effective_hierarchy_depth_range().is_some());
            } else if scenario.name.ends_with("signoff_memory_fsm_interplay") {
                mem_fsm += 1;
                // memory_prob strictly in (0,1) + fsm_prob = 1.0 so both
                // leaf kinds coexist despite mutually-exclusive selection.
                assert!(cfg.memory_prob > 0.0 && cfg.memory_prob < 1.0);
                assert_eq!(cfg.fsm_prob, 1.0);
                assert!(cfg.effective_hierarchy_depth_range().is_some());
            } else {
                panic!("unexpected signoff knob-sweep scenario {}", scenario.name);
            }
        }
        assert_eq!((operand, mux, array_agg, mem_fsm), (3, 3, 3, 3));
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn signoff_knob_sweep_gaps_require_exactly_the_four_facts() {
        // All three strategies present, but no fact lit → exactly the
        // four knob-sweep gaps (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::SignoffKnobSweep, &coverage, None);
        assert_eq!(gaps.len(), 4, "unexpected gaps: {gaps:?}");
        assert!(gaps.iter().any(|g| g.contains("operand_duplication_rate")));
        assert!(gaps.iter().any(|g| g.contains("mux_arm_duplication_rate")));
        assert!(gaps.iter().any(|g| g.contains("aggregate_array_prob")));
        assert!(gaps.iter().any(|g| g.contains("memory×fsm interplay")));

        // All four facts lit → no gaps.
        coverage.saw_operand_duplication = true;
        coverage.saw_mux_arm_duplication = true;
        coverage.saw_array_packed_aggregate_design = true;
        coverage.saw_memory_fsm_interplay_design = true;
        let gaps = compute_coverage_gaps(ScenarioSet::SignoffKnobSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.2b.2b — cargo-portable proofs of the
    // repo-owned combinational `function automatic` emit gate wiring (CLI
    // flag, scenario set, run-plan, per-strategy config shaping, gap
    // requirement). The downstream-clean bank is the repo-owned report,
    // run separately with real Verilator + both Yosys modes + Icarus.
    // ===============================================================

    #[test]
    fn function_emit_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.function_emit_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--function-emit-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.function_emit_gate);
    }

    #[test]
    fn function_emit_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.function_emit_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::FunctionEmitSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::FunctionEmitSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            FUNCTION_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * FUNCTION_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn function_emit_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.function_emit_gate = true;
        cli.sv_version_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn function_emit_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::FunctionEmitSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("function_emit"),
                "unexpected function-emit scenario {}",
                scenario.name
            );
            // function_emit_prob forced to 1.0 so every qualifying gate is
            // projected to a `function automatic`.
            assert_eq!(cfg.function_emit_prob, 1.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the
            // first-cut surface projects combinational gates only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn function_emit_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the
        // one function-emit gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::FunctionEmitSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("function_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_combinational_function_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::FunctionEmitSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    #[test]
    fn generate_loop_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.generate_loop_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--generate-loop-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.generate_loop_gate);
    }

    #[test]
    fn generate_loop_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.generate_loop_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::GenerateLoopSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::GenerateLoopSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn generate_loop_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.generate_loop_gate = true;
        cli.function_emit_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn generate_loop_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::GenerateLoopSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("generate_loop"),
                "unexpected generate-loop scenario {}",
                scenario.name
            );
            // generate_loop_emit_prob forced to 1.0 so every qualifying
            // {N{x}} replication is projected to a `generate for` loop.
            assert_eq!(cfg.generate_loop_emit_prob, 1.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the
            // first-cut surface projects combinational replications only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn generate_loop_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the
        // one generate-loop gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::GenerateLoopSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("generate_loop_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_generate_loop_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::GenerateLoopSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.6b.2b — cargo-portable proofs of the
    // repo-owned combinational `task automatic` emit gate wiring (CLI flag,
    // scenario set, run-plan, knob forcing, gap requirement). The
    // downstream-clean bank is the repo-owned report, run separately with
    // real Verilator + Yosys + Icarus.
    // ===============================================================

    #[test]
    fn task_emit_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.task_emit_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--task-emit-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.task_emit_gate);
    }

    #[test]
    fn task_emit_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.task_emit_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::TaskEmitSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::TaskEmitSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn task_emit_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.task_emit_gate = true;
        cli.generate_loop_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn task_emit_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::TaskEmitSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("task_emit"),
                "unexpected task-emit scenario {}",
                scenario.name
            );
            // task_emit_prob forced to 1.0 so every qualifying combinational
            // gate is projected to a `task automatic`.
            assert_eq!(cfg.task_emit_prob, 1.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the
            // first-cut surface projects combinational gates only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn task_emit_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the
        // one task-emit gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::TaskEmitSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("task_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_combinational_task_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::TaskEmitSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.10b.2 — cargo-portable proofs of the
    // repo-owned multi-gate-cone `function automatic` emit gate wiring
    // (CLI flag, scenario-set selection, forced knob, gap enforcement).
    // ===============================================================

    #[test]
    fn cone_function_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.cone_function_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--cone-function-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.cone_function_gate);
    }

    #[test]
    fn cone_function_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.cone_function_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::ConeFunctionSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::ConeFunctionSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            CONE_FUNCTION_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * CONE_FUNCTION_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn cone_function_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.cone_function_gate = true;
        cli.task_emit_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn cone_function_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::ConeFunctionSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("cone_function"),
                "unexpected cone-function scenario {}",
                scenario.name
            );
            // cone_function_emit_prob forced to 1.0 so every qualifying
            // combinational cone is projected to a multi-gate `function
            // automatic`.
            assert_eq!(cfg.cone_function_emit_prob, 1.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the cone
            // surface projects combinational cones only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn cone_function_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the
        // one cone-function gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::ConeFunctionSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("cone_function_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_cone_function_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::ConeFunctionSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.12b.2b — cargo-portable proofs of the
    // repo-owned multi-output combinational `task automatic` emit gate wiring
    // (CLI flag, scenario-set selection, forced knob, gap enforcement).
    // ===============================================================

    #[test]
    fn multi_output_task_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.multi_output_task_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--multi-output-task-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.multi_output_task_gate);
    }

    #[test]
    fn multi_output_task_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.multi_output_task_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::MultiOutputTaskSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::MultiOutputTaskSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            MULTI_OUTPUT_TASK_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * MULTI_OUTPUT_TASK_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn multi_output_task_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.multi_output_task_gate = true;
        cli.cone_function_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn multi_output_task_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::MultiOutputTaskSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("multi_output_task"),
                "unexpected multi-output-task scenario {}",
                scenario.name
            );
            // multi_output_task_emit_prob forced to 1.0 so every qualifying
            // co-supported gate pair is co-emitted as a multi-output `task
            // automatic`.
            assert_eq!(cfg.multi_output_task_emit_prob, 1.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the surface
            // projects combinational gate pairs only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn multi_output_task_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the one
        // multi-output-task gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::MultiOutputTaskSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("multi_output_task_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_multi_output_task_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::MultiOutputTaskSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.15b.2 — cargo-portable proofs of the
    // repo-owned procedural `always_comb` `if`/`else` emit gate wiring
    // (CLI flag, scenario set, run-plan, knob forcing, gap requirement).
    // The downstream-clean bank is the repo-owned report, run separately
    // with real Verilator + Yosys.
    // ===============================================================
    #[test]
    fn mux_if_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.mux_if_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--mux-if-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.mux_if_gate);
    }

    #[test]
    fn mux_if_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.mux_if_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::MuxIfSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::MuxIfSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(plan.total_modules, 3 * MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO);
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn mux_if_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.mux_if_gate = true;
        cli.multi_output_task_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn mux_if_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::MuxIfSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("mux_if"),
                "unexpected mux-if scenario {}",
                scenario.name
            );
            // mux_if_emit_prob forced to 1.0 so every qualifying 2:1 `Mux` is
            // re-expressed as a procedural `always_comb` `if`/`else` block.
            assert_eq!(cfg.mux_if_emit_prob, 1.0);
            // Mux-biased: the comb-mux block is forced (comb_mux_prob high) down
            // its encoded chained-ternary path (comb_mux_encoding_prob = 1.0),
            // which is what builds plain `GateOp::Mux` (3-operand) gates.
            assert_eq!(cfg.comb_mux_encoding_prob, 1.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the surface
            // projects combinational `Mux` gates only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn mux_if_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the one
        // mux-if gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::MuxIfSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("mux_if_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_mux_if_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::MuxIfSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.17b.2b — cargo-portable proofs of the
    // repo-owned procedural `always_comb` `if`/`else if` priority-chain emit
    // gate wiring (CLI flag, scenario set, run-plan, knob forcing, gap
    // requirement). The downstream-clean bank is the repo-owned report, run
    // separately with real Verilator + Yosys.
    // ===============================================================
    #[test]
    fn case_mux_if_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.case_mux_if_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--case-mux-if-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.case_mux_if_gate);
    }

    #[test]
    fn case_mux_if_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.case_mux_if_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::CaseMuxIfSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::CaseMuxIfSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn case_mux_if_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.case_mux_if_gate = true;
        cli.mux_if_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn case_mux_if_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::CaseMuxIfSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("case_mux_if"),
                "unexpected case-mux-if scenario {}",
                scenario.name
            );
            // case_mux_if_emit_prob forced to 1.0 so every qualifying
            // dynamic-selector `CaseMux` is re-expressed as a procedural
            // `always_comb` `if`/`else if` priority chain.
            assert_eq!(cfg.case_mux_if_emit_prob, 1.0);
            // case_mux_prob biased high so the structured `case`-mux block is what
            // gets built; comb_mux_prob is forced to 0.0 so the earlier-rolling
            // comb-mux block never short-circuits the `case`-mux roll.
            assert_eq!(cfg.case_mux_prob, 0.9);
            assert_eq!(cfg.comb_mux_prob, 0.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the surface
            // projects combinational `CaseMux` gates only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn case_mux_if_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the one
        // case-mux-if gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::CaseMuxIfSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("case_mux_if_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_case_mux_if_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::CaseMuxIfSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION.19b.2b — cargo-portable proofs of the
    // repo-owned procedural `always_comb` `if`/`else if` masked priority-chain
    // emit gate wiring (CLI flag, scenario set, run-plan, knob forcing, gap
    // requirement). The downstream-clean bank is the repo-owned report, run
    // separately with real Verilator + Yosys.
    // ===============================================================
    #[test]
    fn casez_mux_if_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.casez_mux_if_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--casez-mux-if-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.casez_mux_if_gate);
    }

    #[test]
    fn casez_mux_if_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.casez_mux_if_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::CasezMuxIfSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::CasezMuxIfSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            CASEZ_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * CASEZ_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn casez_mux_if_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.casez_mux_if_gate = true;
        cli.case_mux_if_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn casez_mux_if_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::CasezMuxIfSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("casez_mux_if"),
                "unexpected casez-mux-if scenario {}",
                scenario.name
            );
            // casez_mux_if_emit_prob forced to 1.0 so every qualifying
            // dynamic-selector `CasezMux` is re-expressed as a procedural
            // `always_comb` `if`/`else if` masked priority chain.
            assert_eq!(cfg.casez_mux_if_emit_prob, 1.0);
            // casez_mux_prob biased high so the structured `casez`-mux block is what
            // gets built; both comb_mux_prob and case_mux_prob are forced to 0.0 so
            // the earlier-rolling comb-mux and case-mux blocks never short-circuit
            // the `casez`-mux roll.
            assert_eq!(cfg.casez_mux_prob, 0.9);
            assert_eq!(cfg.comb_mux_prob, 0.0);
            assert_eq!(cfg.case_mux_prob, 0.0);
            // Comb-only single-module DUT (no flops, no hierarchy): the surface
            // projects combinational `CasezMux` gates only.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    #[test]
    fn casez_mux_if_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the one
        // casez-mux-if gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::CasezMuxIfSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("casez_mux_if_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_casez_mux_if_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::CasezMuxIfSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // UNUSED-BITS-OF-SIGNAL.2b — cargo-portable proofs of the repo-owned slice-read-source
    // gate's wiring, its non-vacuity and that it can fail. The downstream-clean bank is the
    // repo-owned report, run separately with real Verilator + Yosys.
    // ===============================================================
    #[test]
    fn slice_read_source_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.slice_read_source_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--slice-read-source-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.slice_read_source_gate);
    }

    #[test]
    fn slice_read_source_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.slice_read_source_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::SliceReadSourceSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::SliceReadSourceSweep).expect("build");
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            SLICE_READ_SOURCE_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn slice_read_source_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.slice_read_source_gate = true;
        cli.decision_operand_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    /// Each scenario must really fire the knob, or `saw_slice_read_source` is unreachable.
    /// The same scenarios with the knob off must not fire it, or the fact proves nothing.
    #[test]
    fn slice_read_source_sweep_fires_with_the_knob_and_not_without() {
        let scenarios = build_scenarios(0, ScenarioSet::SliceReadSourceSweep).expect("build");
        for scenario in &scenarios {
            assert_eq!(scenario.config.slice_read_source_prob, 1.0);
            assert_eq!(scenario.config.flop_prob, 0.0);
            let mut generator = Generator::new(scenario.config.clone());
            let mut taken = 0u64;
            for _ in 0..SLICE_READ_SOURCE_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                anvil::ir::validate::validate(&module)
                    .expect("slice-read-source anchor module must validate");
                taken += slice_read_sources_taken(&anvil::metrics::compute(&module));
            }
            assert!(
                taken > 0,
                "scenario {} never took a read source",
                scenario.name
            );

            let mut off = scenario.config.clone();
            off.slice_read_source_prob = 0.0;
            let mut generator = Generator::new(off);
            for _ in 0..SLICE_READ_SOURCE_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                assert_eq!(
                    slice_read_sources_taken(&anvil::metrics::compute(&module)),
                    0,
                    "scenario {} fired with the knob off",
                    scenario.name
                );
            }
        }
    }

    #[test]
    fn slice_read_source_gap_requires_the_fact() {
        let mut coverage = CoverageSummary::default();
        for strategy in ["sequential", "shuffled", "interleaved"] {
            coverage
                .construction_strategies
                .insert(strategy.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::SliceReadSourceSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("slice_read_source_prob"));
        coverage.saw_slice_read_source = true;
        let gaps = compute_coverage_gaps(ScenarioSet::SliceReadSourceSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // UNUSED-BITS-OF-SIGNAL.4a3b — cargo-portable proofs of the repo-owned
    // decision-operand gate's wiring, its non-vacuity, and above all that it can
    // FAIL. This surface adds no construct and its claim is an absence, so a gate that
    // could not see a fold would pass on a broken knob. The downstream-clean bank is
    // the repo-owned report, run separately with real Verilator + Yosys.
    // ===============================================================
    #[test]
    fn decision_operand_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.decision_operand_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--decision-operand-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.decision_operand_gate);
    }

    #[test]
    fn decision_operand_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.decision_operand_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::DecisionOperandSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::DecisionOperandSweep).expect("build");
        // three structured motifs x three construction strategies.
        assert_eq!(scenarios.len(), 9);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            9 * DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn decision_operand_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.decision_operand_gate = true;
        cli.generate_loop_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn decision_operand_sweep_scenarios_force_the_knob_over_comb_only_duts() {
        let scenarios = build_scenarios(0, ScenarioSet::DecisionOperandSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert_eq!(cfg.dynamic_decision_operand_prob, 1.0);
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
            let raised = [cfg.case_mux_prob, cfg.casez_mux_prob, cfg.for_fold_prob]
                .iter()
                .filter(|p| **p == 1.0)
                .count();
            assert_eq!(raised, 1, "{}: one motif at a time", scenario.name);
        }
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    /// Every scenario must hold structured gates and fold none of them, or the gate
    /// carries a permanent coverage gap or a permanent false pass.
    #[test]
    fn decision_operand_sweep_scenarios_are_non_vacuous_and_fold_nothing() {
        let scenarios = build_scenarios(0, ScenarioSet::DecisionOperandSweep).expect("build");
        for scenario in &scenarios {
            let mut generator = Generator::new(scenario.config.clone());
            let mut present_total = 0u32;
            for index in 0..DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                anvil::ir::validate::validate(&module)
                    .expect("decision-operand anchor module must validate");
                let (present, folded) = structured_gate_counts(&anvil::metrics::compute(&module));
                assert_eq!(
                    folded, 0,
                    "scenario {} module {index} folded a structured gate with the knob raised",
                    scenario.name
                );
                present_total += present;
            }
            assert!(
                present_total > 0,
                "scenario {} held no structured gate in {} modules, so its zero folds mean nothing",
                scenario.name,
                DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO
            );
        }
    }

    /// THE GATE CAN FAIL. The same scenarios with the knob back at its `0.0` default must
    /// produce the folds the gate forbids, and those folds must reach the gap computation.
    /// Without this, a detector that always read zero would pass everything above.
    #[test]
    fn decision_operand_gate_fires_on_the_same_scenarios_with_the_knob_off() {
        let scenarios = build_scenarios(0, ScenarioSet::DecisionOperandSweep).expect("build");
        let mut folded_total = 0u32;
        for scenario in &scenarios {
            let mut config = scenario.config.clone();
            config.dynamic_decision_operand_prob = 0.0;
            let mut generator = Generator::new(config);
            for _ in 0..DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                let (_, folded) = structured_gate_counts(&anvil::metrics::compute(&module));
                folded_total += folded;
            }
        }
        assert!(
            folded_total > 0,
            "the knob-off control held no fold, so the gate could not have caught one"
        );

        let mut coverage = CoverageSummary {
            saw_structured_gate_with_no_static_fold: true,
            saw_static_fold: true,
            ..CoverageSummary::default()
        };
        for strategy in ["sequential", "shuffled", "interleaved"] {
            coverage
                .construction_strategies
                .insert(strategy.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::DecisionOperandSweep, &coverage, None);
        assert!(
            gaps.iter().any(|g| g.contains("statically folded")),
            "a fold must be a gap: {gaps:?}"
        );

        coverage.saw_static_fold = false;
        let gaps = compute_coverage_gaps(ScenarioSet::DecisionOperandSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");

        coverage.saw_structured_gate_with_no_static_fold = false;
        let gaps = compute_coverage_gaps(ScenarioSet::DecisionOperandSweep, &coverage, None);
        assert!(
            gaps.iter().any(|g| g.contains("never proved")),
            "no structured gate means nothing was proved: {gaps:?}"
        );
    }

    /// Every motif, because a `ForFold`'s metric key carries its fold kind: a lookup of
    /// `for_fold` read zero and made that motif's zero folds vacuous.
    #[test]
    fn structured_gate_counts_read_present_from_the_finished_module() {
        let scenarios = build_scenarios(0, ScenarioSet::DecisionOperandSweep).expect("build");
        for scenario in &scenarios {
            let module = Generator::new(scenario.config.clone()).generate_module();
            let metrics = anvil::metrics::compute(&module);
            let (present, _) = structured_gate_counts(&metrics);
            let from_the_ir = module
                .nodes
                .iter()
                .filter(|n| {
                    matches!(
                        n,
                        anvil::ir::Node::Gate {
                            op: anvil::ir::GateOp::CaseMux
                                | anvil::ir::GateOp::CasezMux
                                | anvil::ir::GateOp::ForFold { .. },
                            ..
                        }
                    )
                })
                .count() as u32;
            assert_eq!(
                present, from_the_ir,
                "{}: the denominator is the finished module's gates",
                scenario.name
            );
        }
    }

    // ===============================================================
    // STRUCTURED-EMISSION-EXPANSION-2.1b.2 — cargo-portable proofs of the
    // repo-owned two-level (nested) `generate for` emit gate's wiring (CLI
    // flag, scenario set, run plan, knob forcing, non-vacuity, gap
    // requirement) plus the negative control for the metric-keyed detection
    // this surface forced. The downstream-clean bank is the repo-owned
    // report, run separately with real Verilator + Yosys.
    // ===============================================================
    #[test]
    fn nested_generate_loop_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.nested_generate_loop_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--nested-generate-loop-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.nested_generate_loop_gate);
    }

    #[test]
    fn nested_generate_loop_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.nested_generate_loop_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::NestedGenerateLoopSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::NestedGenerateLoopSweep).expect("build");
        // one comb-only focus config x three construction strategies.
        assert_eq!(scenarios.len(), 3);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            3 * NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn nested_generate_loop_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.nested_generate_loop_gate = true;
        cli.generate_loop_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn nested_generate_loop_sweep_scenarios_force_the_knob() {
        let scenarios = build_scenarios(0, ScenarioSet::NestedGenerateLoopSweep).expect("build");
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;
            assert!(
                scenario.name.ends_with("nested_generate_loop"),
                "unexpected nested-generate-loop scenario {}",
                scenario.name
            );
            // nested_generate_loop_emit_prob forced to 1.0 so every qualifying
            // composite-count `{K{x}}` replication is re-rendered as a two-level
            // `generate for`.
            assert_eq!(cfg.nested_generate_loop_emit_prob, 1.0);
            // ...and the SINGLE-LEVEL sibling stays off. The two surfaces share one
            // candidate pool and the nested pass excludes whatever the single-level
            // pass already claimed, so raising both would hand most of the pool to
            // the earlier pass and starve the surface under test.
            assert_eq!(cfg.generate_loop_emit_prob, 0.0);
            // Comb-only single-module DUT (no flops, no hierarchy).
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(scenarios.len(), 3);
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
    }

    /// The gate's fact must be **reachable**, not merely required — a scenario set
    /// that never emits the surface turns `saw_nested_generate_loop_emit` into a
    /// permanent coverage gap and the gate into a red light nobody can clear. This
    /// is the failure `.1b.1` was rewritten to avoid: the design `.1a` pinned reached
    /// 0 of 595 flat-lane replications, and this gate is the lane it would have run
    /// in.
    ///
    /// Proved without any downstream tool, so it is cargo-portable: generate every
    /// scenario's full unit floor and require the exact metric the gate keys off to
    /// fire. Whole floor, not the first module — a one-module probe cannot see a
    /// dependency on the floor in either direction.
    #[test]
    fn nested_generate_loop_sweep_scenarios_are_non_vacuous() {
        let scenarios = build_scenarios(0, ScenarioSet::NestedGenerateLoopSweep).expect("build");
        assert_eq!(scenarios.len(), 3);

        for scenario in &scenarios {
            let mut generator = Generator::new(scenario.config.clone());
            let mut emitting = 0usize;
            for index in 0..NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                anvil::ir::validate::validate(&module)
                    .expect("nested-generate-loop anchor module must validate");
                let m = anvil::metrics::compute(&module);
                // The sibling knob is off, so its count must stay at zero in every
                // module — a nonzero one would mean the focus config leaked.
                assert_eq!(
                    m.num_emitted_generate_loops, 0,
                    "scenario {} module {index} marked a single-level loop",
                    scenario.name
                );
                if m.num_emitted_nested_generate_loops > 0 {
                    emitting += 1;
                }
            }
            assert!(
                emitting > 0,
                "scenario {} emitted no two-level `generate for` in {} modules — \
                 saw_nested_generate_loop_emit would be unreachable and the gate \
                 would carry a permanent coverage gap",
                scenario.name,
                NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO
            );
        }
    }

    /// **The negative control for the metric-keyed detection**, in-language so there
    /// is no file mutation to mis-apply (decision `0047` rung R1).
    ///
    /// The retired predicate for the single-level surface was
    /// `sv_text.contains("generate")`. A two-level block emits that same keyword, so
    /// on this surface's own output the retired predicate **fires** while the shipped
    /// metric predicate does **not** — which is exactly the cross-lighting `.1b.2`'s
    /// acceptance forbids. Asserting both halves is what makes this a control rather
    /// than a restatement: if the text ever stopped containing `generate` the first
    /// assertion would fail and the test would stop being about anything.
    #[test]
    fn a_nested_block_must_not_light_the_single_level_generate_fact() {
        let scenarios = build_scenarios(0, ScenarioSet::NestedGenerateLoopSweep).expect("build");
        let mut checked = 0usize;
        for scenario in &scenarios {
            let mut generator = Generator::new(scenario.config.clone());
            for _ in 0..NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                let m = anvil::metrics::compute(&module);
                if m.num_emitted_nested_generate_loops == 0 {
                    continue;
                }
                let sv = anvil::emit::to_sv_versioned(&module, scenario.config.sv_version);
                // The retired text predicate WOULD have fired here...
                assert!(
                    sv.contains("generate"),
                    "a nested block must emit the `generate` keyword, or this control \
                     is not about the cross-lighting it names"
                );
                // ...and the shipped metric predicate does not.
                assert_eq!(
                    m.num_emitted_generate_loops, 0,
                    "a nested-only module lit the SINGLE-LEVEL surface's count"
                );
                checked += 1;
            }
        }
        assert!(
            checked > 0,
            "no module emitted a nested block, so this control proved nothing"
        );
    }

    #[test]
    fn nested_generate_loop_sweep_gaps_require_the_fact() {
        // All three strategies present, but the fact not lit → exactly the one
        // nested-generate-loop gap (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::NestedGenerateLoopSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("nested_generate_loop_emit_prob"));

        // Fact lit → no gaps.
        coverage.saw_nested_generate_loop_emit = true;
        let gaps = compute_coverage_gaps(ScenarioSet::NestedGenerateLoopSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    // ===============================================================
    // CAPABILITY-BREADTH-EXPANSION.4b.2b (decision 0044) — cargo-portable
    // proofs of the repo-owned case-qualifier gate's wiring (CLI flag,
    // scenario set, run plan, per-qualifier knob forcing + selector
    // calibration, the co-occurrence scenario, the per-qualifier tool plan,
    // and the three gap requirements). The downstream-clean bank is the
    // repo-owned report, run separately with real Verilator + Yosys.
    // ===============================================================

    #[test]
    fn case_qualifier_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.case_qualifier_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--case-qualifier-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.case_qualifier_gate);
    }

    #[test]
    fn case_qualifier_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.case_qualifier_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::CaseQualifierSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::CaseQualifierSweep).expect("build");
        // {unique, priority} x {case_mux, casez_mux} x 3 strategies, plus the
        // one co-occurrence scenario.
        assert_eq!(scenarios.len(), 13);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            13 * CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn case_qualifier_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.case_qualifier_gate = true;
        cli.casez_mux_if_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    /// The twelve single-qualifier scenarios force **exactly one** qualifier and
    /// bias **one** selector kind, with every earlier-rolling selector knob
    /// zeroed — the short-circuit-chain calibration that decides whether the
    /// scenario tests anything at all.
    #[test]
    fn case_qualifier_sweep_scenarios_force_one_qualifier_and_calibrate_the_selector() {
        let scenarios = build_scenarios(0, ScenarioSet::CaseQualifierSweep).expect("build");
        let mut strategies = BTreeSet::new();
        let mut shapes = BTreeSet::new();

        for scenario in scenarios.iter().filter(|s| s.name.ends_with("_qualifier")) {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            let cfg = &scenario.config;

            // Exactly one qualifier per scenario: the pass rolls `unique` first
            // and SKIPS the `priority` roll on a hit, so both at 1.0 would give
            // `priority` a 0/0 rate and light nothing.
            let unique = cfg.unique_case_prob;
            let priority = cfg.priority_case_prob;
            assert!(
                (unique == 1.0 && priority == 0.0) || (unique == 0.0 && priority == 1.0),
                "exactly one qualifier must be forced in {}: unique={unique} priority={priority}",
                scenario.name
            );

            // One selector kind biased, the other zeroed — and `comb_mux_prob`
            // always zeroed, because it rolls FIRST and would short-circuit both.
            assert_eq!(cfg.comb_mux_prob, 0.0, "{}", scenario.name);
            let case_mux = cfg.case_mux_prob;
            let casez_mux = cfg.casez_mux_prob;
            assert!(
                (case_mux == 0.9 && casez_mux == 0.0) || (case_mux == 0.0 && casez_mux == 0.9),
                "exactly one selector kind must be biased in {}: case={case_mux} casez={casez_mux}",
                scenario.name
            );

            // The chain projections stay off here: a chain-projected gate has no
            // `case` keyword to prefix, so leaving them live would shrink the
            // candidate pool for nothing. The co-occurrence scenario, checked
            // separately below, turns them on deliberately.
            assert_eq!(cfg.case_mux_if_emit_prob, 0.0, "{}", scenario.name);
            assert_eq!(cfg.casez_mux_if_emit_prob, 0.0, "{}", scenario.name);

            // Comb-only single-module DUT: the qualifier decorates combinational
            // selector statements only.
            assert_eq!(cfg.flop_prob, 0.0, "{}", scenario.name);
            assert!(cfg.effective_hierarchy_depth_range().is_none());

            shapes.insert((
                if unique == 1.0 { "unique" } else { "priority" },
                if case_mux == 0.9 { "case" } else { "casez" },
            ));
        }

        // All four (qualifier x selector) combinations present, on all three
        // strategies — the 12 are a full cross-product, not 12 of one shape.
        assert_eq!(
            shapes,
            BTreeSet::from([
                ("unique", "case"),
                ("unique", "casez"),
                ("priority", "case"),
                ("priority", "casez"),
            ])
        );
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );
        assert_eq!(
            scenarios
                .iter()
                .filter(|s| s.name.ends_with("_qualifier"))
                .count(),
            12
        );
    }

    /// The thirteenth scenario is the one that makes the pass's **non-vacuous**
    /// exclusion real: both chain surfaces live at a *fraction*, so the chains
    /// claim some selector gates and the qualifier claims the rest.
    #[test]
    fn case_qualifier_sweep_has_one_co_occurrence_scenario_with_live_chain_surfaces() {
        let scenarios = build_scenarios(0, ScenarioSet::CaseQualifierSweep).expect("build");
        let co: Vec<&Scenario> = scenarios
            .iter()
            .filter(|s| s.name.ends_with("case_qualifier_beside_if_chain"))
            .collect();
        assert_eq!(co.len(), 1, "exactly one co-occurrence scenario");
        let cfg = &co[0].config;

        // A qualifier IS on...
        assert_eq!(cfg.priority_case_prob, 1.0);
        // ...and so are both chain projections — at a fraction, deliberately. At
        // 1.0 every selector gate would be projected to a chain and the qualifier
        // would claim NOTHING: that proves the exclusion but loses the
        // co-occurrence, which is the fact under test.
        assert!(cfg.case_mux_if_emit_prob > 0.0 && cfg.case_mux_if_emit_prob < 1.0);
        assert!(cfg.casez_mux_if_emit_prob > 0.0 && cfg.casez_mux_if_emit_prob < 1.0);
        // Both selector kinds live, so both chain surfaces have candidates.
        assert!(cfg.case_mux_prob > 0.0);
        assert!(cfg.casez_mux_prob > 0.0);
        assert_eq!(cfg.comb_mux_prob, 0.0);
        // `priority`, not `unique`, so this scenario keeps the FULL three-tool
        // plan — the co-occurrence is worth proving against Icarus too, and
        // `unique` would drop that column for a reason unrelated to the
        // exclusion under test.
        assert_eq!(cfg.unique_case_prob, 0.0);
        assert!(!scenario_emits_unique_case_qualifier(co[0]));
    }

    /// The per-qualifier tool plan: `unique` scenarios drop the Icarus column and
    /// **nothing else**; `priority` and the co-occurrence keep the full plan.
    #[test]
    fn unique_case_qualifier_scenarios_drop_only_the_icarus_column() {
        let scenarios = build_scenarios(0, ScenarioSet::CaseQualifierSweep).expect("build");

        let unique: Vec<&Scenario> = scenarios
            .iter()
            .filter(|s| scenario_emits_unique_case_qualifier(s))
            .collect();
        // Six: {case_mux, casez_mux} x 3 strategies.
        assert_eq!(unique.len(), 6, "the six `unique` scenarios");
        for scenario in &unique {
            assert!(scenario.name.contains("unique"), "{}", scenario.name);
            // NOT routed through `verilator_only` — that would also drop both
            // Yosys modes, and Yosys is this surface's strongest column
            // (identical synthesized cell counts with and without the qualifier).
            assert!(
                !scenario_emits_soft_union_overlay(scenario),
                "a `unique` scenario must not become Verilator-only: {}",
                scenario.name
            );
        }

        // Every other scenario keeps the full three-tool plan.
        for scenario in scenarios
            .iter()
            .filter(|s| !scenario_emits_unique_case_qualifier(s))
        {
            assert!(
                !scenario.name.contains("unique"),
                "only `unique` scenarios reduce the plan: {}",
                scenario.name
            );
        }
        assert_eq!(scenarios.len() - unique.len(), 7);
    }

    #[test]
    fn case_qualifier_sweep_gaps_require_all_three_facts() {
        // All three strategies present, no fact lit → exactly the three
        // case-qualifier gaps (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::CaseQualifierSweep, &coverage, None);
        assert_eq!(gaps.len(), 3, "unexpected gaps: {gaps:?}");
        assert!(gaps.iter().any(|g| g.contains("unique_case_prob")));
        assert!(gaps.iter().any(|g| g.contains("priority_case_prob")));
        assert!(gaps.iter().any(|g| g.contains("non-vacuous exclusion")));

        // Each fact is INDEPENDENTLY required: lighting two still leaves the
        // third as a gap. Without this the gate could pass on partial evidence.
        coverage.saw_unique_case_qualifier = true;
        coverage.saw_priority_case_qualifier = true;
        let gaps = compute_coverage_gaps(ScenarioSet::CaseQualifierSweep, &coverage, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("non-vacuous exclusion"));

        // All three lit → no gaps.
        coverage.saw_case_qualifier_beside_if_chain = true;
        let gaps = compute_coverage_gaps(ScenarioSet::CaseQualifierSweep, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    /// The co-occurrence fact needs **both** populations. A module with only a
    /// qualifier, or only a chain, must not light it — otherwise the twelve
    /// single-qualifier scenarios would satisfy the gate's hardest requirement by
    /// accident and the thirteenth would be decoration.
    #[test]
    fn case_qualifier_beside_chain_fact_needs_both_populations() {
        let scenario = make_scenario("probe", "probe", case_qualifier_co_occurrence_config(0))
            .expect("scenario");

        let accepted = |qualifier: bool, chain: bool| {
            let mut module = module_report_with_no_surfaces();
            module.emitted_priority_case_qualifier = qualifier;
            module.emitted_case_mux_if = chain;
            module.verilator = Some(passing_invocation());
            module.yosys = vec![passing_invocation()];
            summarize_coverage(&scenario, std::slice::from_ref(&module), false)
        };

        assert!(!accepted(true, false).saw_case_qualifier_beside_if_chain);
        assert!(!accepted(false, true).saw_case_qualifier_beside_if_chain);
        let both = accepted(true, true);
        assert!(both.saw_case_qualifier_beside_if_chain);
        // And the co-occurrence module still lights the plain qualifier fact.
        assert!(both.saw_priority_case_qualifier);
    }

    /// Downstream acceptance is part of every qualifier fact: an emitted-but-
    /// rejected module must light nothing. Without this the gate would report
    /// success for RTL a tool refused.
    #[test]
    fn case_qualifier_facts_require_downstream_acceptance() {
        let scenario = make_scenario(
            "probe",
            "probe",
            case_qualifier_focus_config(
                ConstructionStrategy::Sequential,
                0,
                GateCaseQualifier::Unique,
                GateSelectorKind::CaseMux,
            ),
        )
        .expect("scenario");

        let mut module = module_report_with_no_surfaces();
        module.emitted_unique_case_qualifier = true;

        // Verilator absent/failed, or Yosys an empty vec (the vacuous case) ⇒
        // no fact.
        let coverage = summarize_coverage(&scenario, std::slice::from_ref(&module), false);
        assert!(!coverage.saw_unique_case_qualifier);

        module.verilator = Some(passing_invocation());
        let coverage = summarize_coverage(&scenario, std::slice::from_ref(&module), false);
        assert!(
            !coverage.saw_unique_case_qualifier,
            "an empty Yosys vec must not satisfy the bar vacuously"
        );

        module.yosys = vec![passing_invocation()];
        let coverage = summarize_coverage(&scenario, std::slice::from_ref(&module), false);
        assert!(coverage.saw_unique_case_qualifier);
    }

    /// **The non-vacuity proof, and the one that matters most.** Every check
    /// above reads the *config*; this one runs the real `Generator` and asserts
    /// the metrics the gate keys on are actually non-zero.
    ///
    /// Without it the gate could ship fully wired and prove nothing: a scenario
    /// whose selector calibration is wrong builds no qualifying gate, the metric
    /// stays `0`, no fact lights — and that failure would surface only as a
    /// coverage gap in a downstream run needing real Verilator and Yosys, i.e.
    /// **not** in `cargo test` and not in CI.
    ///
    /// It generates `CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO` modules from one
    /// `Generator` per scenario, because that is exactly what a gate run does —
    /// and the distinction is load-bearing rather than pedantic. The co-occurrence
    /// fact holds in only some of a scenario's modules. Probing only the first module
    /// would have reported a false failure here, and (worse, in the other direction) a
    /// one-module probe that happened to pass would have hidden a real dependency on
    /// the unit floor.
    ///
    /// What it asserts is the property, and not a count: the forced qualifier lands on
    /// **every** gate that can take it, and each scenario fires somewhere. This used to
    /// require a qualifier in every module, which was only ever a measurement on these
    /// seeds. `TRUST-HARDENING.37` shifted the stream, and module 3 of
    /// `int_nodeid_egraph_casez_mux_priority_qualifier` came out with 4 `casez` gates
    /// whose selectors are all constant, so they all fold and nothing qualifies, while
    /// the gate's own facts stayed true (`TRUST-HARDENING.48`).
    #[test]
    fn case_qualifier_sweep_scenarios_are_non_vacuous() {
        let scenarios = build_scenarios(0, ScenarioSet::CaseQualifierSweep).expect("build");
        assert_eq!(scenarios.len(), 13);

        let mut co_occurrence_checked = 0usize;
        for scenario in &scenarios {
            let mut generator = Generator::new(scenario.config.clone());
            let mut modules_with_both = 0usize;
            let mut chains_total = 0usize;
            let mut qualified_total = 0usize;
            let single_qualifier = !scenario.name.ends_with("case_qualifier_beside_if_chain");

            for index in 0..CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO {
                let module = generator.generate_module();
                anvil::ir::validate::validate(&module)
                    .expect("case-qualifier anchor module must validate");
                let m = anvil::metrics::compute(&module);

                // The other qualifier never appears: the pass rolls one knob because only one
                // is above `0.0`, so a stray count would mean the focus config leaked.
                let (forced, other) = if scenario.config.unique_case_prob > 0.0 {
                    (m.num_emitted_unique_cases, m.num_emitted_priority_cases)
                } else {
                    (m.num_emitted_priority_cases, m.num_emitted_unique_cases)
                };
                assert_eq!(other, 0, "{}", scenario.name);
                qualified_total += forced;

                // The forced qualifier is at `1.0` and these 12 keep the chain knobs off, so
                // every gate with a dynamic selector takes it, and a constant selector folds
                // to an `assign` with no `case` keyword to prefix.
                if single_qualifier {
                    let takes_a_qualifier = module
                        .nodes
                        .iter()
                        .filter(|n| match n {
                            anvil::ir::Node::Gate {
                                op: anvil::ir::GateOp::CaseMux | anvil::ir::GateOp::CasezMux,
                                operands,
                                ..
                            } => !matches!(
                                module.nodes[operands[0] as usize],
                                anvil::ir::Node::Constant { .. }
                            ),
                            _ => false,
                        })
                        .count();
                    assert_eq!(
                        forced, takes_a_qualifier,
                        "scenario {} module {index}: the qualifier missed a gate that can take it",
                        scenario.name
                    );
                }

                let chains = m.num_emitted_case_mux_if_chains + m.num_emitted_casez_mux_if_chains;
                chains_total += chains;
                if chains > 0
                    && (m.num_emitted_unique_cases > 0 || m.num_emitted_priority_cases > 0)
                {
                    modules_with_both += 1;
                }
            }

            assert!(
                qualified_total > 0,
                "scenario {} emitted no qualifier in any module, so its fact is unreachable \
                 and the gate would carry a permanent coverage gap",
                scenario.name
            );

            if !single_qualifier {
                co_occurrence_checked += 1;
                // BOTH populations non-empty in ONE module: the chain surfaces
                // claimed some selector gates, and the qualifier pass skipped
                // exactly those and still found others to claim. The lane's only
                // non-vacuous exclusion, fired for real.
                assert!(
                    modules_with_both > 0,
                    "the co-occurrence scenario produced no module carrying BOTH a chain                      and a qualifier (chains seen across the scenario: {chains_total}), so                      saw_case_qualifier_beside_if_chain is unreachable"
                );
            } else {
                // The 12 keep the chain knobs off, so a chain here would mean a
                // focus config leaked and the qualifier pool is being eaten.
                assert_eq!(
                    chains_total, 0,
                    "single-qualifier scenario {} must emit no if/else-if chains",
                    scenario.name
                );
            }
        }
        assert_eq!(co_occurrence_checked, 1);
    }

    /// The co-occurrence fact is **per module**, and the co-occurrence scenario
    /// satisfies it in only 2 of its 4 modules — so the gate's unit floor is not a
    /// generic minimum here, it is what makes the hardest of the three facts
    /// reachable at all. `derive_run_plan` takes the `max` of the CLI value and the
    /// floor, so a `--modules-per-scenario 1` run cannot silently drop below it;
    /// this pins that, because the failure mode would otherwise be a confusing
    /// permanent coverage gap rather than an error.
    #[test]
    fn case_qualifier_gate_unit_floor_cannot_be_lowered_from_the_cli() {
        let mut cli = test_cli();
        cli.case_qualifier_gate = true;
        cli.modules_per_scenario = 1;
        let plan = derive_run_plan(&cli, 13);
        assert_eq!(
            plan.modules_per_scenario, CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO,
            "the gate floor must win over a lower CLI value"
        );

        // A higher CLI value still wins, so the floor is a floor and not a pin.
        cli.modules_per_scenario = CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO + 2;
        let plan = derive_run_plan(&cli, 13);
        assert_eq!(
            plan.modules_per_scenario,
            CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO + 2
        );
    }

    /// The exclusion is not merely *non-empty on both sides* — no gate is ever
    /// **both** chain-projected and qualified. The emitted text is the witness: a
    /// qualified statement keeps its `case`/`casez` keyword, so if the pass ever
    /// qualified a chain-projected gate the count of emitted qualified statements
    /// would exceed the metric.
    #[test]
    fn a_chain_projected_gate_is_never_qualified_in_the_co_occurrence_scenario() {
        let config = case_qualifier_co_occurrence_config(0);
        let module = Generator::new(config).generate_module();
        let m = anvil::metrics::compute(&module);
        let sv = anvil::emit::to_sv(&module);

        let qualified_statements = sv
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                l.starts_with("priority case (") || l.starts_with("priority casez (")
            })
            .count();
        assert_eq!(
            qualified_statements, m.num_emitted_priority_cases,
            "every counted qualifier must appear as exactly one emitted statement — \
             a mismatch means the pass qualified a gate that renders as a chain"
        );
        assert!(qualified_statements > 0, "non-vacuous");
    }

    // ===============================================================
    // EMIT-SURFACE-INTERACTION-GATE.3 (decision 0032) — cargo-portable
    // proofs of the emit-surface *interaction* gate's wiring (CLI flag,
    // scenario set, run plan, scenario shaping, the co-occurrence
    // projection, and the gap requirements). The downstream-clean bank is
    // the repo-owned report, run separately with real Verilator + Yosys.
    // ===============================================================

    #[test]
    fn emit_surface_interaction_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.emit_surface_interaction_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--emit-surface-interaction-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.emit_surface_interaction_gate);
    }

    #[test]
    fn emit_surface_interaction_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.emit_surface_interaction_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::EmitSurfaceInteraction
        );
        let scenarios = build_scenarios(0, ScenarioSet::EmitSurfaceInteraction).expect("build");
        // three strategies + the saturation extreme + the ten-surface 2023 scenario.
        assert_eq!(scenarios.len(), 5);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            EMIT_SURFACE_INTERACTION_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            5 * EMIT_SURFACE_INTERACTION_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn emit_surface_interaction_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.emit_surface_interaction_gate = true;
        cli.casez_mux_if_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    /// The load-bearing shaping proof: **every** scenario turns on **every**
    /// non-version-gated surface at once. That is precisely what no sibling gate
    /// does — each of those sets one knob and leaves all the others at `0.0`, so
    /// their mutual-exclusion predicates never see a sibling.
    ///
    /// The surface list is read from
    /// [`anvil::config::non_version_gated_emit_surfaces`] and each scenario's
    /// config is inspected **by name**. It was written out by hand until
    /// `STRUCTURED-EMISSION-EXPANSION-2.3`, and it still listed eight after
    /// `.1b.5` raised the count to nine — so this proof would have passed with
    /// [`all_emit_surfaces_focus_config`] silently dropping the ninth surface.
    /// The anchor config stays a struct literal (it is the *definition*); the
    /// proof is what must not be able to fall behind it.
    #[test]
    fn emit_surface_interaction_scenarios_turn_on_every_surface_together() {
        let scenarios = build_scenarios(0, ScenarioSet::EmitSurfaceInteraction).expect("build");
        let surfaces = anvil::config::non_version_gated_emit_surfaces();
        // THE DENOMINATOR IS ASSERTED: an empty derived set makes every check in
        // the loop vacuous. Nine is the count at `.1b.5`.
        assert!(
            surfaces.len() >= 9,
            "expected at least the nine known non-version-gated surfaces, got {}: {surfaces:?}",
            surfaces.len()
        );
        let mut strategies = BTreeSet::new();
        for scenario in &scenarios {
            let cfg = &scenario.config;
            strategies.insert(construction_strategy_slug(cfg.construction_strategy));
            let json = match serde_json::to_value(cfg).expect("Config serializes") {
                serde_json::Value::Object(m) => m,
                _ => panic!("Config is not a JSON object"),
            };
            let probs: Vec<f64> = surfaces
                .iter()
                .map(|name| {
                    json.get(name)
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or_else(|| panic!("{name} is not a numeric Config field"))
                })
                .collect();
            assert!(
                probs.iter().all(|p| *p > 0.0),
                "{} leaves an emit surface off: {:?}",
                scenario.name,
                surfaces.iter().zip(&probs).collect::<Vec<_>>()
            );
            // They all share one probability — the whole point is that no single
            // surface is privileged over the others.
            assert!(
                probs.windows(2).all(|w| w[0] == w[1]),
                "{} does not use one shared probability: {:?}",
                scenario.name,
                surfaces.iter().zip(&probs).collect::<Vec<_>>()
            );
            // All three selector kinds live, so the three procedural surfaces have
            // candidates. The sibling gates zero the others to force saturation of
            // one; that trick cannot serve three surfaces at once.
            assert_eq!(cfg.comb_mux_prob, STRUCTURED_EMISSION_MAX_SELECTOR_PROB);
            assert_eq!(cfg.case_mux_prob, STRUCTURED_EMISSION_MAX_SELECTOR_PROB);
            assert_eq!(cfg.casez_mux_prob, STRUCTURED_EMISSION_MAX_SELECTOR_PROB);
            // Comb-only single-module DUT: every surface is a combinational
            // projection.
            assert_eq!(cfg.flop_prob, 0.0);
            assert!(cfg.effective_hierarchy_depth_range().is_none());
        }
        assert_eq!(
            strategies,
            BTreeSet::from(["sequential", "shuffled", "interleaved"])
        );

        // The saturation extreme is present and really is at 1.0 — the config where
        // every later pass must skip against a FULL sibling set.
        let saturated = scenarios
            .iter()
            .find(|s| s.name.ends_with("all_emit_surfaces_saturated"))
            .expect("saturation scenario present");
        assert_eq!(saturated.config.function_emit_prob, 1.0);
        assert_eq!(saturated.config.casez_mux_if_emit_prob, 1.0);
        assert_eq!(saturated.config.soft_union_slice_prob, 0.0);

        // The tenth-surface scenario adds `union soft` at a 2023 target, and that is
        // what routes it down the existing Verilator-only plan.
        let with_version_gated = scenarios
            .iter()
            .find(|s| {
                s.name
                    .ends_with("all_emit_surfaces_with_version_gated_sv2023")
            })
            .expect("ten-surface scenario present");
        assert_eq!(with_version_gated.config.soft_union_slice_prob, 1.0);
        assert_eq!(with_version_gated.config.sv_version, SvVersion::Sv2023);
        assert_eq!(
            with_version_gated.config.function_emit_prob,
            STRUCTURED_EMISSION_MAX_PROB
        );
        assert!(scenario_emits_soft_union_overlay(with_version_gated));

        // Only that one scenario is Verilator-only; the other four keep the full
        // Yosys + Icarus columns, which is why `soft_union` is not folded in.
        assert_eq!(
            scenarios
                .iter()
                .filter(|s| scenario_emits_soft_union_overlay(s))
                .count(),
            1
        );
    }

    /// A successful [`ToolInvocation`] — the "this tool accepted the module"
    /// half of every coverage fact's acceptance bar.
    fn passing_invocation() -> ToolInvocation {
        ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: "probe".to_string(),
            argv: vec![],
            success: true,
            exit_code: Some(0),
            stdout_log: None,
            stderr_log: None,
            error: None,
            version: None,
        }
    }

    /// A `ModuleReport` with every emit-surface flag off — the baseline for the
    /// co-occurrence projection.
    fn module_report_with_no_surfaces() -> ModuleReport {
        ModuleReport {
            file: "mod.sv".to_string(),
            name: "mod_0_0000".to_string(),
            metrics: Metrics::default(),
            verilator: None,
            yosys: vec![],
            iverilog_compile: None,
            sv2v: None,
            slang: None,
            slang_facts: None,
            diff_sim: None,
            netlist_equiv: None,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
        }
    }

    /// `distinct_emit_surfaces` is a pure count over the projection `emitted_*`
    /// booleans — no new token, no new metric.
    ///
    /// **The test name carries no number, deliberately.** It was
    /// `distinct_emit_surfaces_counts_the_nine_booleans` until
    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.5` enrolled a tenth, and a count in a test
    /// name goes stale on every addition while nothing checks it —
    /// [[a-test-name-can-encode-the-wrong-variable]].
    #[test]
    fn distinct_emit_surfaces_counts_every_projection_boolean() {
        let mut m = module_report_with_no_surfaces();
        assert_eq!(distinct_emit_surfaces(&m), 0);
        m.emitted_combinational_function = true;
        m.emitted_generate_loop = true;
        assert_eq!(distinct_emit_surfaces(&m), 2);
        m.emitted_combinational_task = true;
        m.emitted_cone_function = true;
        m.emitted_multi_output_task = true;
        m.emitted_mux_if = true;
        m.emitted_case_mux_if = true;
        m.emitted_casez_mux_if = true;
        m.emitted_nested_generate_loop = true;
        assert_eq!(distinct_emit_surfaces(&m), ALL_EMIT_SURFACES);
        m.emitted_soft_union_overlay = true;
        assert_eq!(
            distinct_emit_surfaces(&m),
            ALL_EMIT_SURFACES_WITH_VERSION_GATED
        );
        // A case QUALIFIER is not a projection and must not be counted: it decorates
        // a rendering rather than replacing one (CAPABILITY-BREADTH-EXPANSION.4a).
        // Without this the two qualifier booleans could drift into the count and the
        // gated thresholds would be met by something that emitted no new shape.
        let before = distinct_emit_surfaces(&m);
        m.emitted_unique_case_qualifier = true;
        m.emitted_priority_case_qualifier = true;
        assert_eq!(distinct_emit_surfaces(&m), before);
    }

    #[test]
    fn emit_surface_interaction_gaps_require_the_three_facts() {
        // All three strategies present, no facts lit → exactly the three
        // interaction gaps (no broad-motif gaps leak in).
        let mut coverage = CoverageSummary::default();
        for s in ["sequential", "shuffled", "interleaved"] {
            coverage.construction_strategies.insert(s.to_string());
        }
        let gaps = compute_coverage_gaps(ScenarioSet::EmitSurfaceInteraction, &coverage, None);
        assert_eq!(gaps.len(), 3, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("emit-surface interaction"));
        assert!(gaps[1].contains("non-version-gated emit surfaces"));
        assert!(gaps[2].contains("union soft"));

        // The weak fact alone still leaves the two stronger gaps.
        coverage.saw_multi_surface_emit_interaction = true;
        let gaps = compute_coverage_gaps(ScenarioSet::EmitSurfaceInteraction, &coverage, None);
        assert_eq!(gaps.len(), 2, "unexpected gaps: {gaps:?}");

        // All three lit → no gaps.
        coverage.saw_all_emit_surfaces_in_one_module = true;
        coverage.saw_all_emit_surfaces_with_version_gated_in_one_module = true;
        let gaps = compute_coverage_gaps(ScenarioSet::EmitSurfaceInteraction, &coverage, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    #[test]
    fn merge_coverage_unions_the_interaction_facts_and_maxes_the_scalar() {
        let mut dst = CoverageSummary {
            max_distinct_emit_surfaces: 3,
            ..CoverageSummary::default()
        };
        let src = CoverageSummary {
            saw_multi_surface_emit_interaction: true,
            saw_all_emit_surfaces_in_one_module: true,
            saw_all_emit_surfaces_with_version_gated_in_one_module: true,
            max_distinct_emit_surfaces: 8,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &src);
        assert!(dst.saw_multi_surface_emit_interaction);
        assert!(dst.saw_all_emit_surfaces_in_one_module);
        assert!(dst.saw_all_emit_surfaces_with_version_gated_in_one_module);
        assert_eq!(dst.max_distinct_emit_surfaces, 8);

        // The scalar takes the max, never the last write.
        let smaller = CoverageSummary {
            max_distinct_emit_surfaces: 2,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &smaller);
        assert_eq!(dst.max_distinct_emit_surfaces, 8);
    }

    // ===============================================================
    // SV-VERSION-TARGETING.2b.2b — cargo-portable proofs of the
    // repo-owned per-version acceptance gate wiring (CLI flag, scenario
    // set, run-plan, per-version scenario shaping, Verilator-language
    // selector, gap requirements). The downstream-clean bank is the
    // repo-owned report, run separately with real Verilator + Yosys.
    // ===============================================================

    #[test]
    fn sv_version_gate_flag_defaults_false_and_parses() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.sv_version_gate);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--sv-version-gate",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.sv_version_gate);
    }

    #[test]
    fn sv_version_gate_selects_set_and_raises_units() {
        let mut cli = test_cli();
        cli.sv_version_gate = true;
        assert_eq!(
            select_scenario_set(&cli).expect("select"),
            ScenarioSet::SvVersionSweep
        );
        let scenarios = build_scenarios(0, ScenarioSet::SvVersionSweep).expect("build");
        // three versions x {comb leaf, seq leaf, hierarchy design} = 9,
        // plus the `.3b.2b` 2023 `union soft` up-opt scenario = 10.
        assert_eq!(scenarios.len(), 10);
        let plan = derive_run_plan(&cli, scenarios.len());
        assert_eq!(
            plan.modules_per_scenario,
            SV_VERSION_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert_eq!(
            plan.total_modules,
            10 * SV_VERSION_SWEEP_MIN_UNITS_PER_SCENARIO
        );
        assert!(plan.fail_on_coverage_gap);
    }

    #[test]
    fn sv_version_gate_is_mutually_exclusive_with_other_gates() {
        let mut cli = test_cli();
        cli.sv_version_gate = true;
        cli.signoff_knob_sweep_gate = true;
        assert!(select_scenario_set(&cli).is_err());
    }

    #[test]
    fn sv_version_sweep_scenarios_target_each_version() {
        let scenarios = build_scenarios(0, ScenarioSet::SvVersionSweep).expect("build");
        let mut by_version: BTreeMap<SvVersion, (u32, u32, u32)> = BTreeMap::new();
        for scenario in &scenarios {
            // Every scenario uses the Interleaved strategy (the gate's
            // contract is per-version acceptance, not strategy breadth).
            assert_eq!(
                scenario.config.construction_strategy,
                ConstructionStrategy::Interleaved
            );
            let v = scenario.config.sv_version;
            let entry = by_version.entry(v).or_default();
            let year = sv_version_year_slug(v);
            if scenario.name == format!("sv{year}_comb_egraph") {
                entry.0 += 1;
                assert!(scenario.config.effective_hierarchy_depth_range().is_none());
            } else if scenario.name == format!("sv{year}_seq_motif") {
                entry.1 += 1;
                assert!(scenario.config.effective_hierarchy_depth_range().is_none());
                assert!(scenario.config.flop_prob > 0.0);
            } else if scenario.name == format!("sv{year}_hier_recursive") {
                entry.2 += 1;
                assert!(scenario.config.effective_hierarchy_depth_range().is_some());
            } else if scenario.name == "sv2023_soft_union_upopt" {
                // `.3b.2b` — the up-opt scenario: a 2023-targeted slice-heavy
                // comb leaf that requests the `union soft` overlay. It is NOT
                // part of the per-version (comb/seq/hier) triple, so it does
                // not increment the triple counters.
                assert_eq!(v, SvVersion::Sv2023);
                assert!(scenario.config.soft_union_slice_prob > 0.0);
                assert!(scenario.config.effective_hierarchy_depth_range().is_none());
                assert!(scenario_emits_soft_union_overlay(scenario));
            } else {
                panic!("unexpected sv-version scenario {}", scenario.name);
            }
        }
        assert_eq!(by_version.len(), 3);
        for version in [SvVersion::Sv2012, SvVersion::Sv2017, SvVersion::Sv2023] {
            assert_eq!(
                by_version.get(&version),
                Some(&(1, 1, 1)),
                "missing comb/seq/hier triple for {version:?}"
            );
        }
    }

    #[test]
    fn verilator_language_for_only_targets_under_the_gate() {
        let scenario = make_scenario("sv2017_probe", "probe", {
            let mut cfg = relaxed_default_config(ConstructionStrategy::Interleaved, 0);
            cfg.sv_version = SvVersion::Sv2017;
            cfg
        })
        .expect("scenario");
        // Off the gate: today's byte-identical argv (no `--language`).
        assert_eq!(verilator_language_for(&scenario, false), None);
        // Under the gate: the scenario's matching standard mode.
        assert_eq!(verilator_language_for(&scenario, true), Some("1800-2017"));
    }

    #[test]
    fn sv_version_sweep_gaps_require_each_version_fact() {
        // No fact lit → exactly the three per-version gaps + the umbrella
        // gap + the `.3b.2b` up-opt gap. Crucially, an EMPTY
        // construction-strategy set produces no strategy gaps: the version
        // gate returns before the strategy loop (its contract is per-version
        // acceptance only).
        let coverage = CoverageSummary::default();
        let gaps = compute_coverage_gaps(ScenarioSet::SvVersionSweep, &coverage, None);
        assert_eq!(gaps.len(), 5, "unexpected gaps: {gaps:?}");
        assert!(gaps.iter().any(|g| g.contains("1800-2012")));
        assert!(gaps.iter().any(|g| g.contains("1800-2017")));
        assert!(gaps.iter().any(|g| g.contains("1800-2023")));
        assert!(gaps
            .iter()
            .any(|g| g.contains("any sv_version targeted acceptance")));
        assert!(gaps.iter().any(|g| g.contains("union soft")));

        // All per-version facts (and the umbrella) lit but NOT the up-opt
        // fact → exactly the one up-opt gap remains.
        let mut lit = CoverageSummary::default();
        light_sv_version_acceptance(&mut lit, SvVersion::Sv2012);
        light_sv_version_acceptance(&mut lit, SvVersion::Sv2017);
        light_sv_version_acceptance(&mut lit, SvVersion::Sv2023);
        let gaps = compute_coverage_gaps(ScenarioSet::SvVersionSweep, &lit, None);
        assert_eq!(gaps.len(), 1, "unexpected gaps: {gaps:?}");
        assert!(gaps[0].contains("union soft"));

        // Every fact (per-version + umbrella + up-opt) lit → no gaps, even
        // with no construction strategies recorded.
        lit.saw_sv_version_2023_soft_union_upopt = true;
        let gaps = compute_coverage_gaps(ScenarioSet::SvVersionSweep, &lit, None);
        assert!(gaps.is_empty(), "unexpected gaps: {gaps:?}");
    }

    #[test]
    fn sv_version_sweep_has_verilator_only_soft_union_upopt_scenario() {
        let scenarios = build_scenarios(0, ScenarioSet::SvVersionSweep).expect("build");
        let upopt = scenarios
            .iter()
            .find(|s| s.name == "sv2023_soft_union_upopt")
            .expect("up-opt scenario present");

        // The up-opt scenario targets 2023, requests every qualifying
        // overlay, and is therefore Verilator-only (Yosys/Icarus no-op).
        assert_eq!(upopt.config.sv_version, SvVersion::Sv2023);
        assert_eq!(upopt.config.soft_union_slice_prob, 1.0);
        assert!(scenario_emits_soft_union_overlay(upopt));
        // Under the gate, Verilator runs in the matching 1800-2023 mode.
        assert_eq!(verilator_language_for(upopt, true), Some("1800-2023"));

        // The nine common-floor scenarios are NOT Verilator-only (they run
        // Yosys), and none requests the overlay.
        for s in scenarios
            .iter()
            .filter(|s| s.name != "sv2023_soft_union_upopt")
        {
            assert!(
                !scenario_emits_soft_union_overlay(s),
                "{} unexpectedly flagged as a soft-union overlay scenario",
                s.name
            );
            assert_eq!(s.config.soft_union_slice_prob, 0.0);
        }
    }

    #[test]
    fn phase4_hierarchy_matrix_covers_wrapper_and_recursive_profiles() {
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase4Hierarchy).expect("build phase4 scenarios");
        let mut strategies = BTreeSet::new();
        let mut leaf_counts = BTreeSet::new();
        let mut child_counts = BTreeSet::new();
        let mut child_source_modes = BTreeSet::new();
        let mut override_profiles = BTreeSet::new();
        let mut range_depths = BTreeSet::new();
        let mut names = BTreeSet::new();
        for scenario in &scenarios {
            strategies.insert(construction_strategy_slug(
                scenario.config.construction_strategy,
            ));
            leaf_counts.insert(scenario.config.num_leaf_modules);
            child_counts.insert(
                scenario
                    .config
                    .effective_child_instance_range()
                    .expect("phase4 scenarios should be hierarchical"),
            );
            child_source_modes.insert(hierarchy_child_source_mode_slug(
                scenario.config.hierarchy_child_source_mode,
            ));
            if let Some(profile) = child_instances_override_profile_label(
                &scenario.config.child_instances_per_module_by_depth,
            ) {
                override_profiles.insert(profile);
            }
            range_depths.insert(
                scenario
                    .config
                    .effective_hierarchy_depth_range()
                    .expect("phase4 scenarios should be hierarchical"),
            );
            names.insert(scenario.name.clone());
            assert_eq!(scenario.config.identity_mode, IdentityMode::NodeId);
            assert_eq!(
                scenario.config.factorization_level,
                FactorizationLevel::EGraph
            );
            assert!(
                scenario.config.hierarchy_child_input_cone_prob == 1.0
                    || scenario.config.hierarchy_registered_sibling_route_prob == 1.0
                    || scenario.config.hierarchy_registered_child_input_cone_prob == 1.0
                    || scenario.config.hierarchy_parent_cone_instance_prob == 1.0
                    || scenario
                        .name
                        .ends_with("phase4_recur_d2_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d2_stateful_parent_port_composed_output")
                    || scenario.name.ends_with("phase4_recur_d2_parent_state")
                    || scenario.name.ends_with("phase4_recur_d3_parent_state")
                    || scenario.name.ends_with("phase4_recur_d4_parent_state")
                    || scenario.name.ends_with("phase4_recur_d5_parent_state")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d3_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d3_stateful_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d4_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d4_stateful_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d5_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d5_stateful_parent_port_composed_output")
                    || scenario.name.ends_with("phase4_recur_d6_parent_state")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d6_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d6_stateful_parent_port_composed_output")
                    || scenario.name.ends_with("phase4_recur_d7_parent_state")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d7_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_recur_d7_stateful_parent_port_composed_output")
                    || scenario
                        .name
                        .ends_with("phase4_hier1_structurally_duplicate_modules")
                    || scenario.name.ends_with("phase4_hier1_module_dedup_active")
                    || scenario.name.ends_with("phase5_width_parameterized")
                    || scenario.name.ends_with("phase5b_packed_aggregate")
                    || scenario.name.ends_with("phase6_inferrable_memory")
                    || scenario.name.ends_with("phase6_fsm")
                    || scenario.name.ends_with("phase6_mealy_fsm")
            );
        }
        assert_eq!(scenarios.len(), 225);
        assert_eq!(names.len(), 225);
        assert_eq!(leaf_counts, BTreeSet::from([0, 2, 4]));
        assert_eq!(
            child_counts,
            BTreeSet::from([(1, 3), (2, 2), (2, 3), (4, 4)])
        );
        assert_eq!(child_source_modes, BTreeSet::from(["library", "on-demand"]));
        assert_eq!(
            range_depths,
            BTreeSet::from([
                (1, 1),
                (2, 2),
                (2, 3),
                (3, 3),
                (4, 4),
                (5, 5),
                (6, 6),
                (7, 7)
            ])
        );
        assert_eq!(
            override_profiles,
            BTreeSet::from(["0=4:4,1=2:2".to_string()])
        );
        assert_eq!(
            strategies,
            BTreeSet::from(["interleaved", "sequential", "shuffled"])
        );
        for suffix in [
            "phase4_hier2_inst2_comb",
            "phase4_hier2_inst4_seq",
            "phase4_hier4_inst2_comb",
            "phase4_recur_d2_b2to3_comb",
            "phase4_recur_profile_d2_top4_mid2_seq",
            "phase4_recur_d2to3_b2_mixed_comb",
            "phase4_recur_d2_b2_ondemand_comb",
            "phase4_hier2_inst4_parent_state",
            "phase4_hier2_inst4_registered_sibling_state",
            "phase4_hier2_inst4_registered_sibling_multistage_state",
            "phase4_hier2_inst4_registered_sibling_mixed_support_state",
            "phase4_recur_d2_registered_sibling_mixed_support_state",
            "phase4_recur_d2_parent_composed_mixed_support_child_input",
            "phase4_recur_d2_parent_port_composed_output",
            "phase4_recur_d2_stateful_parent_port_composed_output",
            "phase4_recur_d2_stateful_parent_composed_mixed_support_child_input",
            "phase4_recur_d2_parent_state",
            "phase4_recur_d3_parent_state",
            "phase4_recur_d3_parent_composed_mixed_support_child_input",
            "phase4_recur_d3_parent_port_composed_output",
            "phase4_recur_d3_stateful_parent_port_composed_output",
            "phase4_recur_d3_stateful_parent_composed_mixed_support_child_input",
            "phase4_recur_d4_parent_state",
            "phase4_recur_d4_parent_composed_mixed_support_child_input",
            "phase4_recur_d4_parent_port_composed_output",
            "phase4_recur_d4_stateful_parent_port_composed_output",
            "phase4_recur_d4_stateful_parent_composed_mixed_support_child_input",
            "phase4_recur_d5_parent_state",
            "phase4_recur_d5_parent_composed_mixed_support_child_input",
            "phase4_recur_d5_parent_port_composed_output",
            "phase4_recur_d5_stateful_parent_port_composed_output",
            "phase4_recur_d5_stateful_parent_composed_mixed_support_child_input",
            "phase4_recur_d6_parent_state",
            "phase4_recur_d6_parent_composed_mixed_support_child_input",
            "phase4_recur_d6_parent_port_composed_output",
            "phase4_recur_d6_stateful_parent_port_composed_output",
            "phase4_recur_d6_stateful_parent_composed_mixed_support_child_input",
            "phase4_recur_d7_parent_state",
            "phase4_recur_d7_parent_composed_mixed_support_child_input",
            "phase4_recur_d7_parent_port_composed_output",
            "phase4_recur_d7_stateful_parent_port_composed_output",
            "phase4_recur_d2_registered_sibling_multistage_state",
            "phase4_hier2_inst4_direct_sibling_parent_cone_instance",
            "phase4_recur_d2_direct_sibling_parent_cone_instance",
            "phase4_recur_d2_direct_registered_sibling_parent_cone_instance_state",
            "phase4_hier2_inst4_direct_registered_sibling_parent_cone_instance_state",
            "phase4_hier2_inst4_registered_sibling_parent_cone_instance_multistage_state",
            "phase4_recur_d2_registered_sibling_parent_cone_instance_multistage_state",
            "phase4_hier2_inst4_registered_child_input_cone_state",
            "phase4_recur_d2_registered_mixed_child_input_state",
            "phase4_recur_d2_registered_multistage_child_input_state",
            "phase4_recur_d2_registered_parent_cone_instance_state",
            "phase4_hier2_inst4_parent_cone_instance",
            "phase4_hier2_inst4_parent_output_cone_instance",
            "phase4_recur_d2_parent_output_cone_instance",
            "phase4_hier2_inst4_parent_output_cone_instance_state",
            "phase4_recur_d2_parent_output_cone_instance_state",
            "phase4_hier2_inst4_parent_cone_instance_budget3",
            "phase4_recur_d2_parent_cone_instance_budget3",
            "phase4_hier2_inst4_registered_parent_cone_instance_state",
            "phase4_hier2_inst4_registered_parent_cone_instance_multistage_state",
            "phase4_recur_d2_registered_parent_cone_instance_multistage_state",
            "phase4_hier2_inst4_parent_cone_instance_state",
            "phase4_recur_d2_parent_cone_instance_state",
        ] {
            assert!(
                names.iter().any(|name| name.ends_with(suffix)),
                "expected at least one phase4 scenario ending with {suffix}"
            );
        }
    }

    #[test]
    fn phase5b_packed_aggregate_scenario_is_non_vacuous() {
        // PHASE-5B-AGGREGATES.2.3: the `phase5b_packed_aggregate`
        // anchor must actually produce a packed-aggregate-projected
        // module (the never-instantiated top wrapper), otherwise the
        // `saw_packed_aggregate_design` coverage fact would be
        // unreachable and `.2.4`'s gate would carry a permanent
        // coverage gap. Proven here so the scenario cannot silently go
        // vacuous.
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase4Hierarchy).expect("build phase4 scenarios");
        let mut checked = 0usize;
        let mut projected = 0usize;
        for scenario in &scenarios {
            if !scenario.name.ends_with("phase5b_packed_aggregate") {
                continue;
            }
            checked += 1;
            assert_eq!(scenario.config.aggregate_prob, 1.0);
            let design = Generator::new(scenario.config.clone()).generate_design();
            anvil::ir::validate::validate_design(&design)
                .expect("phase5b anchor design must validate");
            let m = anvil::metrics::compute_design(&design);
            if m.num_packed_aggregate_modules > 0 {
                projected += 1;
            }
        }
        assert!(checked > 0, "phase5b_packed_aggregate scenario must exist");
        assert_eq!(
            projected, checked,
            "every phase5b_packed_aggregate scenario must project ≥1 module \
             (got {projected}/{checked}); the coverage fact would be unreachable"
        );
    }

    #[test]
    fn phase6_inferrable_memory_scenario_is_non_vacuous() {
        // PHASE-6-ADVANCED-MOTIFS.2.3: the `phase6_inferrable_memory`
        // anchor must actually produce ≥1 `Memory`-bearing module
        // (the rules-first library leaves), otherwise the
        // `saw_inferrable_memory_design` coverage fact would be
        // unreachable and `.2.4`'s gate would carry a permanent
        // coverage gap. Proven here so the scenario cannot silently go
        // vacuous.
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase4Hierarchy).expect("build phase4 scenarios");
        let mut checked = 0usize;
        let mut with_memory = 0usize;
        for scenario in &scenarios {
            if !scenario.name.ends_with("phase6_inferrable_memory") {
                continue;
            }
            checked += 1;
            assert_eq!(scenario.config.memory_prob, 1.0);
            let design = Generator::new(scenario.config.clone()).generate_design();
            anvil::ir::validate::validate_design(&design)
                .expect("phase6 anchor design must validate");
            let m = anvil::metrics::compute_design(&design);
            if m.num_memory_modules > 0 {
                with_memory += 1;
            }
        }
        assert!(checked > 0, "phase6_inferrable_memory scenario must exist");
        assert_eq!(
            with_memory, checked,
            "every phase6_inferrable_memory scenario must build ≥1 memory module \
             (got {with_memory}/{checked}); the coverage fact would be unreachable"
        );
    }

    #[test]
    fn phase6_fsm_scenario_is_non_vacuous() {
        // PHASE-6-ADVANCED-MOTIFS.3.4a: the `phase6_fsm` anchor must
        // actually produce ≥1 `Fsm`-bearing module (the rules-first
        // library leaves), otherwise the `saw_fsm_design` coverage
        // fact would be unreachable and `.3.4b`'s gate would carry a
        // permanent coverage gap. Proven here so the scenario cannot
        // silently go vacuous.
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase4Hierarchy).expect("build phase4 scenarios");
        let mut checked = 0usize;
        let mut with_fsm = 0usize;
        for scenario in &scenarios {
            if !scenario.name.ends_with("phase6_fsm") {
                continue;
            }
            checked += 1;
            assert_eq!(scenario.config.fsm_prob, 1.0);
            let design = Generator::new(scenario.config.clone()).generate_design();
            anvil::ir::validate::validate_design(&design)
                .expect("phase6 fsm anchor design must validate");
            let m = anvil::metrics::compute_design(&design);
            if m.num_fsm_modules > 0 {
                with_fsm += 1;
            }
        }
        assert!(checked > 0, "phase6_fsm scenario must exist");
        assert_eq!(
            with_fsm, checked,
            "every phase6_fsm scenario must build ≥1 fsm module \
             (got {with_fsm}/{checked}); the coverage fact would be unreachable"
        );
    }

    #[test]
    fn phase6_mealy_fsm_scenario_is_non_vacuous() {
        // CAPABILITY-BREADTH-EXPANSION.2b.2b (decision 0024): the
        // `phase6_mealy_fsm` anchor must actually produce ≥1 Mealy
        // `Fsm`-bearing module (the rules-first library FSM leaves built
        // with `fsm_mealy_prob = 1.0`), otherwise the `saw_mealy_fsm_design`
        // coverage fact would be unreachable and the gate would carry a
        // permanent coverage gap. Proven here so the scenario cannot
        // silently go vacuous.
        let scenarios =
            build_scenarios(0, ScenarioSet::Phase4Hierarchy).expect("build phase4 scenarios");
        let mut checked = 0usize;
        let mut with_mealy_fsm = 0usize;
        for scenario in &scenarios {
            if !scenario.name.ends_with("phase6_mealy_fsm") {
                continue;
            }
            checked += 1;
            assert_eq!(scenario.config.fsm_prob, 1.0);
            assert_eq!(scenario.config.fsm_mealy_prob, 1.0);
            let design = Generator::new(scenario.config.clone()).generate_design();
            anvil::ir::validate::validate_design(&design)
                .expect("phase6 mealy fsm anchor design must validate");
            let m = anvil::metrics::compute_design(&design);
            if m.num_mealy_fsm_modules > 0 {
                with_mealy_fsm += 1;
            }
        }
        assert!(checked > 0, "phase6_mealy_fsm scenario must exist");
        assert_eq!(
            with_mealy_fsm, checked,
            "every phase6_mealy_fsm scenario must build ≥1 Mealy fsm module \
             (got {with_mealy_fsm}/{checked}); the coverage fact would be unreachable"
        );
    }

    #[test]
    fn phase4_hierarchy_coverage_requires_design_facts() {
        let coverage = CoverageSummary {
            construction_strategies: BTreeSet::from([
                "interleaved".to_string(),
                "sequential".to_string(),
                "shuffled".to_string(),
            ]),
            identity_modes: BTreeSet::from(["node-id".to_string()]),
            factorization_levels: BTreeSet::from(["e-graph".to_string()]),
            hierarchy_depths: BTreeSet::from(["1".to_string()]),
            hierarchy_leaf_module_counts: BTreeSet::from(["2".to_string()]),
            hierarchy_child_instance_counts: BTreeSet::from(["2".to_string()]),
            hierarchy_child_source_modes: BTreeSet::from(["library".to_string()]),
            gate_categories: BTreeSet::from([
                "arithmetic".to_string(),
                "bitwise".to_string(),
                "compare".to_string(),
                "reduce".to_string(),
                "shift".to_string(),
                "structural".to_string(),
            ]),
            knob_attempts_seen: BTreeSet::from([
                "flop_prob".to_string(),
                "share_prob".to_string(),
                "terminal_reuse_prob".to_string(),
                "comb_mux_prob".to_string(),
                "case_mux_prob".to_string(),
                "casez_mux_prob".to_string(),
                "for_fold_prob".to_string(),
                "priority_encoder_prob".to_string(),
            ]),
            saw_comb_only_module: true,
            saw_sequential_module: true,
            saw_priority_encoder: true,
            saw_comb_mux_one_hot: true,
            saw_comb_mux_encoded: true,
            saw_case_mux: true,
            saw_casez_mux: true,
            saw_for_fold: true,
            saw_flop_mux_one_hot: true,
            saw_flop_mux_encoded: true,
            ..CoverageSummary::default()
        };

        let gaps = compute_coverage_gaps(ScenarioSet::Phase4Hierarchy, &coverage, None);
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("recursive hierarchy depth 2")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("mixed recursive hierarchy depth range 2:3")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("num_leaf_modules scenario 4")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("child-instance profile 4")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("child-source mode on-demand")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("per-depth child-instance override profile")));
        assert!(gaps.iter().any(|gap| gap.contains("hierarchy design")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("multi-file hierarchy design")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("module with child instances")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("on-demand child sourcing")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("exact profiled child-interface synthesis")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("sibling-routed hierarchy child inputs")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("registered sibling-routed hierarchy child inputs")));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "direct registered sibling-routed child input bindings mixing parent ports with sibling outputs",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top direct registered sibling-routed child input bindings mixing parent ports with sibling outputs",
            )
        }));
        assert!(gaps.iter().any(|gap| gap.contains(
            "direct sibling-routed child inputs sourced from parent-cone helper instances"
        )));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top direct sibling-routed child inputs sourced from parent-cone helper",
            )
        }));
        assert!(gaps.iter().any(|gap| gap.contains(
            "direct registered sibling-routed child inputs sourced from parent-cone helper instances"
        )));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top direct registered sibling-routed child inputs sourced from parent-cone helper",
            )
        }));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("registered parent-composed hierarchy child input bindings")));
        assert!(gaps.iter().any(
            |gap| gap.contains("registered hierarchy child input bindings mixing parent ports")
        ));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top registered hierarchy child input bindings mixing parent ports",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("multi-stage registered parent-composed hierarchy child input bindings")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top multi-stage registered parent-composed hierarchy child input bindings without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top multi-stage registered mixed-support hierarchy child input bindings without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("multi-stage registered sibling-routed hierarchy child input bindings")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top multi-stage registered sibling-routed hierarchy child input bindings without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "multi-stage registered sibling-routed child inputs sourced from parent-cone helper"
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top multi-stage registered sibling-routed child inputs sourced from parent-cone helper",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "multi-stage registered parent-composed child inputs sourced from parent-cone helper"
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top multi-stage registered parent-composed child inputs sourced from parent-cone helper",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "parent-composed child inputs sourced from parent-cone helper instances through parent-local flops"
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent-composed child inputs sourced from parent-cone helper",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "parent-composed child inputs mixed parent ports with parent-cone helper instances through parent-local flops"
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent-composed child inputs mixed parent ports with parent-cone helper instances through parent-local flops",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("registered parent-composed child inputs sourced from parent-cone helper")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top registered parent-composed child inputs sourced from parent-cone helper",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top registered parent-cone helper child input bindings mixed with parent ports",
            )
        }));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("parent-composed hierarchy child input bindings")));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "parent-composed child input bindings mixing parent ports with sibling outputs without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent-composed child input bindings mixing parent ports with sibling outputs without helper instances",
            )
        }));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("parent-cone helper instances")));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "parent-composed child inputs mixed parent ports with parent-cone helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent-composed child inputs mixed parent ports with parent-cone helper instances",
            )
        }));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("parent outputs sourced from parent-cone helper instances")));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent outputs sourced from parent-cone helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent outputs mixed parent ports with parent-cone helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("parent outputs sourced from parent-cone helper instances through parent-local flops")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent outputs sourced from parent-cone helper instances through parent-local flops",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "parent outputs mixed parent ports with parent-cone helper instances through parent-local flops"
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parent outputs mixed parent ports with parent-cone helper instances through parent-local flops",
            )
        }));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("multiple parent-cone helper instances")));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parents can spend multiple parent-cone helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parents can spend multiple parent-cone helper instances on child-input bindings",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top parents can spend multiple parent-cone helper instances through parent-output flops",
            )
        }));
        assert!(gaps.iter().any(|gap| gap.contains("local parent flops")));
        assert!(gaps.iter().any(|gap| gap.contains("instance-output node")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("reused a child module definition")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("left generated leaf definitions unused")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("recursive hierarchy design")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("per-depth branching metrics")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("mixed shallow/deep recursive leaf depths")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("composed above instance outputs")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("mixing parent ports with child outputs")));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top hierarchy outputs mixing parent ports with child outputs without helper instances or parent-local state",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top hierarchy outputs mixing parent ports, child outputs, and parent-local Qs without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive non-top hierarchy unregistered parent-composed child inputs mixing parent ports, child outputs, and parent-local Qs without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("recursive non-top hierarchy parent-local flops below the top parent")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("recursive depth-3 hierarchy parent-local flops below the top parent")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-3 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-3 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local state",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-3 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-3 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("recursive depth-4 hierarchy parent-local flops below the top parent")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-4 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-4 hierarchy parent outputs mixing parent ports with child outputs below the top parent without helper instances or parent-local state",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-4 hierarchy parent outputs mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-4 hierarchy unregistered parent-composed child-input bindings mixing parent ports, child outputs, and parent-local Qs below the top parent without helper instances",
            )
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains("recursive depth-5 hierarchy parent-local flops below the top parent")
        }));
        assert!(gaps.iter().any(|gap| {
            gap.contains(
                "recursive depth-5 hierarchy unregistered parent-composed child-input bindings mixing parent ports with child outputs below the top parent without helper instances",
            )
        }));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_sibling_route_prob")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_registered_sibling_route_prob")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_registered_sibling_mixed_support_prob")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_registered_child_input_cone_prob")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_child_input_cone_prob")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_parent_cone_instance_prob")));
        assert!(gaps
            .iter()
            .any(|gap| gap.contains("hierarchy_parent_flop_prob")));
    }

    #[test]
    fn phase2_share_coverage_requires_monotonic_shared_node_fraction() {
        let coverage = CoverageSummary {
            construction_strategies: BTreeSet::from([
                "interleaved".to_string(),
                "sequential".to_string(),
                "shuffled".to_string(),
            ]),
            identity_modes: BTreeSet::from(["node-id".to_string()]),
            factorization_levels: BTreeSet::from(["e-graph".to_string()]),
            share_prob_values: BTreeSet::from([
                "0.0".to_string(),
                "0.3".to_string(),
                "0.9".to_string(),
            ]),
            gate_categories: BTreeSet::from([
                "arithmetic".to_string(),
                "bitwise".to_string(),
                "compare".to_string(),
                "reduce".to_string(),
                "shift".to_string(),
                "structural".to_string(),
            ]),
            knob_attempts_seen: BTreeSet::from([
                "share_prob".to_string(),
                "terminal_reuse_prob".to_string(),
                "flop_prob".to_string(),
            ]),
            saw_comb_only_module: true,
            saw_sequential_module: true,
            saw_priority_encoder: true,
            saw_comb_mux_one_hot: true,
            saw_comb_mux_encoded: true,
            saw_case_mux: true,
            saw_casez_mux: true,
            saw_for_fold: true,
            saw_flop_mux_one_hot: true,
            saw_flop_mux_encoded: true,
            ..CoverageSummary::default()
        };
        let summary = ShareSweepSummary {
            buckets: BTreeMap::from([
                (
                    "0.0".to_string(),
                    ShareSweepBucket {
                        scenarios: 6,
                        modules: 72,
                        total_nodes: 7200,
                        total_shared_nodes: 720,
                        avg_nodes_per_module: 100.0,
                        shared_node_fraction: 0.1000,
                    },
                ),
                (
                    "0.3".to_string(),
                    ShareSweepBucket {
                        scenarios: 6,
                        modules: 72,
                        total_nodes: 7200,
                        total_shared_nodes: 648,
                        avg_nodes_per_module: 100.0,
                        shared_node_fraction: 0.0900,
                    },
                ),
                (
                    "0.9".to_string(),
                    ShareSweepBucket {
                        scenarios: 6,
                        modules: 72,
                        total_nodes: 7200,
                        total_shared_nodes: 1008,
                        avg_nodes_per_module: 100.0,
                        shared_node_fraction: 0.1400,
                    },
                ),
            ]),
        };

        let gaps = compute_coverage_gaps(ScenarioSet::Phase2Share, &coverage, Some(&summary));
        assert!(gaps
            .iter()
            .any(|gap| gap
                .contains("share sweep did not increase shared-node fraction monotonically")));
    }

    #[test]
    fn iverilog_compile_cli_flag_defaults_to_false_and_parses_when_set() {
        use clap::Parser;

        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.iverilog_compile);
        assert_eq!(no_flag.iverilog_bin, "iverilog");

        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--iverilog-compile",
            "--iverilog-bin",
            "/opt/homebrew/bin/iverilog",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.iverilog_compile);
        assert_eq!(with_flag.iverilog_bin, "/opt/homebrew/bin/iverilog");
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` — the `--sv2v` opt-in column flag
    /// defaults off (so default runs stay byte-identical) and parses with a
    /// caller-supplied `--sv2v-bin`. (`sv2v` is also a valid `--tools` value —
    /// the `AcceptanceTool` clap `ValueEnum` derives the token `sv2v`.)
    #[test]
    fn sv2v_cli_flag_defaults_to_false_and_parses_when_set() {
        use clap::Parser;

        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.sv2v);
        assert_eq!(no_flag.sv2v_bin, "sv2v");

        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--sv2v",
            "--sv2v-bin",
            "/opt/homebrew/bin/sv2v",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.sv2v);
        assert_eq!(with_flag.sv2v_bin, "/opt/homebrew/bin/sv2v");
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — the `--slang` opt-in column flag
    /// defaults off (so default runs stay byte-identical) and parses with a
    /// caller-supplied `--slang-bin`. (`slang` is also a valid `--tools` value —
    /// the `AcceptanceTool` clap `ValueEnum` derives the token `slang`.)
    #[test]
    fn slang_cli_flag_defaults_to_false_and_parses_when_set() {
        use clap::Parser;

        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.slang);
        assert_eq!(no_flag.slang_bin, "slang");

        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--slang",
            "--slang-bin",
            "/opt/homebrew/bin/slang",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.slang);
        assert_eq!(with_flag.slang_bin, "/opt/homebrew/bin/slang");
    }

    #[test]
    fn summarize_tools_counts_yosys_modes_separately() {
        let modules = vec![ModuleReport {
            file: "mod.sv".to_string(),
            name: "mod_0_0000".to_string(),
            metrics: Metrics::default(),
            verilator: Some(ToolInvocation {
                signal: None,
                timed_out: false,
                internal_fault: false,
                tool: "verilator".to_string(),
                argv: vec![],
                success: true,
                exit_code: Some(0),
                stdout_log: None,
                stderr_log: None,
                error: None,
                version: None,
            }),
            yosys: vec![
                ToolInvocation {
                    signal: None,
                    timed_out: false,
                    internal_fault: false,
                    tool: "yosys-without-abc".to_string(),
                    argv: vec![],
                    success: true,
                    exit_code: Some(0),
                    stdout_log: None,
                    stderr_log: None,
                    error: None,
                    version: None,
                },
                ToolInvocation {
                    signal: None,
                    timed_out: false,
                    internal_fault: false,
                    tool: "yosys-with-abc".to_string(),
                    argv: vec![],
                    success: false,
                    exit_code: Some(1),
                    stdout_log: None,
                    stderr_log: Some("stderr.log".to_string()),
                    error: Some("ABC: Warning: example".to_string()),
                    version: None,
                },
            ],
            iverilog_compile: Some(ToolInvocation {
                signal: None,
                timed_out: false,
                internal_fault: false,
                tool: "iverilog-compile".to_string(),
                argv: vec![],
                success: true,
                exit_code: Some(0),
                stdout_log: None,
                stderr_log: None,
                error: None,
                version: None,
            }),
            sv2v: Some(ToolInvocation {
                signal: None,
                timed_out: false,
                internal_fault: false,
                tool: "sv2v".to_string(),
                argv: vec![],
                success: true,
                exit_code: Some(0),
                stdout_log: None,
                stderr_log: None,
                error: None,
                version: None,
            }),
            slang: Some(ToolInvocation {
                signal: None,
                timed_out: false,
                internal_fault: false,
                tool: "slang".to_string(),
                argv: vec![],
                success: true,
                exit_code: Some(0),
                stdout_log: None,
                stderr_log: None,
                error: None,
                version: None,
            }),
            slang_facts: None,
            diff_sim: None,
            netlist_equiv: None,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
        }];

        let summary = summarize_tools(&modules);
        assert_eq!(summary.verilator_passed, 1);
        assert_eq!(summary.yosys_without_abc_passed, 1);
        assert_eq!(summary.yosys_with_abc_failed, 1);
        assert_eq!(summary.iverilog_compile_passed, 1);
        assert_eq!(summary.sv2v_passed, 1);
        assert_eq!(summary.sv2v_failed, 0);
        // `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a` — slang tallies alongside sv2v.
        assert_eq!(summary.slang_passed, 1);
        assert_eq!(summary.slang_failed, 0);
        assert_eq!(summary.yosys_failed(), 1);
        assert_eq!(summary.iverilog_failed(), 0);
        assert!(summary.any_failed());

        let mut partial = modules[0].clone();
        partial.yosys.truncate(1);
        partial.yosys[0].success = false;
        partial.yosys[0].timed_out = true;
        partial.yosys[0].exit_code = None;
        partial.slang = None;
        let iverilog = partial.iverilog_compile.as_mut().unwrap();
        iverilog.success = false;
        iverilog.error = Some("warning: example".to_string());

        let mut combined = summary;
        merge_tool_summary(&mut combined, &summarize_tools(&[partial]));
        assert_eq!(
            combined.acceptance["yosys-without-abc"],
            AcceptanceCounts {
                completed: 1,
                accepted: 1,
                incomplete: 1,
                ..AcceptanceCounts::default()
            }
        );
        assert_eq!(
            combined.acceptance["yosys-with-abc"],
            AcceptanceCounts {
                completed: 1,
                rejected: 1,
                not_run: 1,
                ..AcceptanceCounts::default()
            }
        );
        assert_eq!(combined.acceptance["iverilog-compile"].warned, 1);
        assert_eq!(combined.acceptance["iverilog-compile"].completed, 2);
        assert_eq!(combined.acceptance["slang"].not_run, 1);
        assert_eq!(combined.iverilog_failed(), 1);
    }

    #[test]
    fn fast_resume_restores_generator_state_for_next_module() {
        let out_root = temp_test_dir("resume-fast");
        let scenario = make_scenario(
            "resume_fast_case",
            "resume fast path test",
            relaxed_default_config(ConstructionStrategy::Interleaved, 17),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let cli = test_cli_resume();
        let mut baseline = Generator::new(scenario.config.clone());
        let prepared0 = prepare_module(&mut baseline, &scenario, &scenario_dir, 0).unwrap();
        fs::write(&prepared0.paths.sv_path, &prepared0.sv_text).unwrap();
        let report0 = ModuleReport {
            file: prepared0.paths.file.clone(),
            name: prepared0.name.clone(),
            metrics: prepared0.metrics.clone(),
            verilator: None,
            iverilog_compile: None,
            sv2v: None,
            slang: None,
            slang_facts: None,
            diff_sim: None,
            netlist_equiv: None,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
            yosys: vec![],
        };
        let checkpoint0 = baseline.checkpoint();
        write_module_checkpoint(
            &cli,
            &prepared0.paths.checkpoint_path,
            &report0,
            &checkpoint0,
            Some(TEST_RUNTIME_FINGERPRINT),
            &prepared0.sv_hash,
        )
        .unwrap();

        let expected1 = prepare_module(&mut baseline, &scenario, &scenario_dir, 1).unwrap();

        let paths0 = module_paths(&scenario_dir, scenario.config.seed, 0).unwrap();
        let checkpoint = load_module_checkpoint(&paths0.checkpoint_path)
            .unwrap()
            .expect("checkpoint");
        let mut resumed = Generator::new(scenario.config.clone());
        let report = try_fast_resume_checkpoint(
            &mut resumed,
            &cli,
            &paths0,
            &checkpoint,
            Some(TEST_RUNTIME_FINGERPRINT),
        )
        .unwrap();
        assert!(report.is_some());

        let actual1 = prepare_module(&mut resumed, &scenario, &scenario_dir, 1).unwrap();
        assert_eq!(actual1.sv_text, expected1.sv_text);

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn fast_resume_rejects_sv_hash_mismatch() {
        let out_root = temp_test_dir("resume-fast-mismatch");
        let scenario = make_scenario(
            "resume_fast_mismatch_case",
            "resume fast path mismatch test",
            relaxed_default_config(ConstructionStrategy::Interleaved, 19),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let cli = test_cli_resume();
        let mut generator = Generator::new(scenario.config.clone());
        let prepared = prepare_module(&mut generator, &scenario, &scenario_dir, 0).unwrap();
        fs::write(&prepared.paths.sv_path, "// tampered\n").unwrap();
        let report = ModuleReport {
            file: prepared.paths.file.clone(),
            name: prepared.name.clone(),
            metrics: prepared.metrics.clone(),
            verilator: None,
            iverilog_compile: None,
            sv2v: None,
            slang: None,
            slang_facts: None,
            diff_sim: None,
            netlist_equiv: None,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
            yosys: vec![],
        };
        let checkpoint = generator.checkpoint();
        write_module_checkpoint(
            &cli,
            &prepared.paths.checkpoint_path,
            &report,
            &checkpoint,
            Some(TEST_RUNTIME_FINGERPRINT),
            &prepared.sv_hash,
        )
        .unwrap();

        let paths = module_paths(&scenario_dir, scenario.config.seed, 0).unwrap();
        let checkpoint = load_module_checkpoint(&paths.checkpoint_path)
            .unwrap()
            .expect("checkpoint");
        let mut resumed = Generator::new(scenario.config.clone());
        let fast_path = try_fast_resume_checkpoint(
            &mut resumed,
            &cli,
            &paths,
            &checkpoint,
            Some(TEST_RUNTIME_FINGERPRINT),
        )
        .unwrap();
        assert!(fast_path.is_none());

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn resume_uses_checkpointed_modules_and_generates_the_rest() {
        let out_root = temp_test_dir("resume-checkpoint");
        let scenario = make_scenario(
            "resume_case",
            "resume test",
            relaxed_default_config(ConstructionStrategy::Interleaved, 11),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let mut generator = Generator::new(scenario.config.clone());
        for module_index in 0..2 {
            let prepared =
                prepare_module(&mut generator, &scenario, &scenario_dir, module_index).unwrap();
            fs::write(&prepared.paths.sv_path, &prepared.sv_text).unwrap();
            let report = ModuleReport {
                file: prepared.paths.file.clone(),
                name: prepared.name,
                metrics: prepared.metrics,
                verilator: None,
                iverilog_compile: None,
                sv2v: None,
                slang: None,
                slang_facts: None,
                yosys: vec![],
                diff_sim: None,
                netlist_equiv: None,
                divergence: None,
                emitted_soft_union_overlay: false,
                emitted_combinational_function: false,
                emitted_generate_loop: false,
                emitted_combinational_task: false,
                emitted_cone_function: false,
                emitted_multi_output_task: false,
                emitted_mux_if: false,
                emitted_case_mux_if: false,
                emitted_casez_mux_if: false,
                emitted_nested_generate_loop: false,
                structured_gates_present: 0,
                statically_folded_structured_gates: 0,
                slice_read_sources_taken: 0,
                emitted_unique_case_qualifier: false,
                emitted_priority_case_qualifier: false,
            };
            let legacy_checkpoint = serde_json::json!({
                "skip_verilator": true,
                "skip_yosys": true,
                "yosys_mode": yosys_mode_slug(YosysMode::WithoutAbc),
                "report": report,
            });
            fs::write(
                &prepared.paths.checkpoint_path,
                serde_json::to_string_pretty(&legacy_checkpoint).unwrap(),
            )
            .unwrap();
        }

        let cli = test_cli_resume();
        let plan = RunPlan {
            modules_per_scenario: 3,
            fail_on_coverage_gap: false,
            total_modules: 3,
        };
        let report = run_scenario(
            &scenario,
            &cli,
            &plan,
            &out_root,
            Some(TEST_RUNTIME_FINGERPRINT),
            false,
        )
        .expect("run scenario");

        assert_eq!(report.modules.len(), 3);
        assert!(scenario_dir.join("mod_11_0000.module-report.json").exists());
        assert!(scenario_dir.join("mod_11_0001.module-report.json").exists());
        assert!(scenario_dir.join("mod_11_0002.module-report.json").exists());
        let upgraded = load_module_checkpoint(&scenario_dir.join("mod_11_0000.module-report.json"))
            .unwrap()
            .expect("upgraded checkpoint");
        assert!(upgraded.generator_checkpoint.is_some());
        assert_eq!(
            upgraded.runtime_fingerprint.as_deref(),
            Some(TEST_RUNTIME_FINGERPRINT)
        );
        assert!(upgraded.sv_hash.is_some());

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn resume_bootstraps_legacy_sv_without_checkpoint() {
        let out_root = temp_test_dir("resume-legacy");
        let scenario = make_scenario(
            "legacy_case",
            "legacy resume test",
            relaxed_default_config(ConstructionStrategy::Interleaved, 13),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let mut generator = Generator::new(scenario.config.clone());
        let prepared = prepare_module(&mut generator, &scenario, &scenario_dir, 0).unwrap();
        fs::write(&prepared.paths.sv_path, &prepared.sv_text).unwrap();

        let cli = test_cli_resume();
        let plan = RunPlan {
            modules_per_scenario: 2,
            fail_on_coverage_gap: false,
            total_modules: 2,
        };
        let report = run_scenario(
            &scenario,
            &cli,
            &plan,
            &out_root,
            Some(TEST_RUNTIME_FINGERPRINT),
            false,
        )
        .expect("run scenario");

        assert_eq!(report.modules.len(), 2);
        assert!(scenario_dir.join("mod_13_0000.module-report.json").exists());
        assert!(scenario_dir.join("mod_13_0001.module-report.json").exists());

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn fast_resume_restores_generator_state_for_next_design() {
        let out_root = temp_test_dir("resume-fast-design");
        let scenario = make_scenario(
            "resume_fast_design_case",
            "resume fast hierarchy path test",
            with_hierarchy_wrapper(
                share_heavy_comb_only_config(ConstructionStrategy::Interleaved, 23, 0.9),
                1,
                1,
            ),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let cli = test_cli_resume();
        let mut baseline = Generator::new(scenario.config.clone());
        let prepared0 = prepare_design(&mut baseline, &scenario_dir, 0, &scenario.config).unwrap();
        for file in &prepared0.files {
            fs::write(&file.sv_path, &file.sv_text).unwrap();
        }
        let report0 = run_design_tools(&cli, &prepared0, None).unwrap();
        let checkpoint0 = baseline.checkpoint();
        write_design_checkpoint(
            &cli,
            &prepared0.paths.checkpoint_path,
            &report0,
            &checkpoint0,
            Some(TEST_RUNTIME_FINGERPRINT),
            &prepared0.files,
        )
        .unwrap();

        let expected1 = prepare_design(&mut baseline, &scenario_dir, 1, &scenario.config).unwrap();

        let checkpoint = load_design_checkpoint(&prepared0.paths.checkpoint_path)
            .unwrap()
            .expect("checkpoint");
        let mut resumed = Generator::new(scenario.config.clone());
        let report = try_fast_resume_design_checkpoint(
            &mut resumed,
            &cli,
            &scenario_dir,
            &checkpoint,
            Some(TEST_RUNTIME_FINGERPRINT),
        )
        .unwrap();
        assert!(report.is_some());

        let actual1 = prepare_design(&mut resumed, &scenario_dir, 1, &scenario.config).unwrap();
        assert_eq!(actual1.top, expected1.top);
        let actual_files: Vec<_> = actual1
            .modules
            .iter()
            .map(|module| module.file.clone())
            .collect();
        let expected_files: Vec<_> = expected1
            .modules
            .iter()
            .map(|module| module.file.clone())
            .collect();
        assert_eq!(actual_files, expected_files);

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn hierarchy_syntax_gate_compares_the_physical_grouped_source() {
        let out_root = temp_test_dir("hierarchy-syntax-source-check");
        let cli = test_cli_resume();
        let plan = derive_run_plan(&cli, 2);
        let reports: Vec<_> = hierarchy_syntax_cases(0)
            .into_iter()
            .filter(|case| {
                matches!(
                    case.name,
                    HIERARCHY_SYNTAX_SPLIT_CASE | HIERARCHY_SYNTAX_GROUPED_CASE
                )
            })
            .map(|case| {
                let scenario = make_scenario(case.name, case.description, case.config).unwrap();
                run_design_scenario(&scenario, &cli, &plan, &out_root, None, false).unwrap()
            })
            .collect();
        check_grouped_hierarchy_sources(&reports, &out_root).unwrap();
        let grouped = reports
            .iter()
            .find(|report| report.name == HIERARCHY_SYNTAX_GROUPED_CASE)
            .unwrap();
        let path = out_root
            .join(&grouped.name)
            .join(&grouped.designs[0].files[0]);
        let mut source = fs::read_to_string(&path).unwrap();
        source.push_str("// extra source line\n");
        fs::write(&path, source).unwrap();
        let error = check_grouped_hierarchy_sources(&reports, &out_root).unwrap_err();
        assert!(error.to_string().contains("grouped source differs"));
        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn grouped_design_reports_and_resumes_one_source_per_design() {
        let out_root = temp_test_dir("grouped-design-resume");
        let mut scenario = make_scenario(
            "grouped_design",
            "combined DUT source",
            Config {
                seed: 42,
                hierarchy_depth: 1,
                num_leaf_modules: 2,
                num_child_instances: 2,
                group_design_modules: true,
                max_depth: 2,
                flop_prob: 0.0,
                ..Config::default()
            },
        )
        .unwrap();
        let scenario_dir = out_root.join(&scenario.name);
        let mut cli = test_cli_resume();
        cli.iverilog_compile = tool_version(&cli.iverilog_bin).is_some();
        let plan = RunPlan {
            modules_per_scenario: 2,
            fail_on_coverage_gap: false,
            total_modules: 2,
        };
        let run = |scenario: &Scenario, fingerprint| {
            run_design_scenario(scenario, &cli, &plan, &out_root, fingerprint, false)
        };
        let report = run(&scenario, Some(TEST_RUNTIME_FINGERPRINT)).unwrap();
        let original = serde_json::to_value(&report.designs).unwrap();
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(scenario_dir.join("manifest.json")).unwrap()).unwrap();
        let mut generator = Generator::new(scenario.config.clone());
        for (index, record) in report.designs.iter().enumerate() {
            let design = generator.generate_design();
            let file = anvil::manifest::grouped_design_sv_path(&design.top);
            assert_eq!(record.top, design.top);
            assert_eq!(record.files.as_slice(), std::slice::from_ref(&file));
            assert_eq!(record.grouped_sv_path.as_deref(), Some(file.as_str()));
            assert_eq!(manifest["designs"][index]["grouped_sv_path"], file);
            assert_eq!(record.modules.len(), design.modules.len());
            assert!(record.modules.len() > 1);
            assert!(record.modules.iter().all(|module| module.file == file));
            assert_eq!(
                fs::read_to_string(scenario_dir.join(&file)).unwrap(),
                anvil::emit::to_sv_design(&design)
            );
            let checkpoint =
                load_design_checkpoint(&design_paths(&scenario_dir, index).checkpoint_path)
                    .unwrap()
                    .unwrap();
            assert_eq!(checkpoint.files.len(), 1);
            assert_eq!(checkpoint.files[0].file, file);
            assert_eq!(
                checkpoint.files[0].hash,
                hash_file(&scenario_dir.join(&file)).unwrap()
            );
            if cli.iverilog_compile {
                assert!(record
                    .iverilog_compile
                    .as_ref()
                    .is_some_and(|inv| inv.success));
            }
        }
        assert!(fs::read_dir(&scenario_dir).unwrap().all(|entry| {
            entry
                .unwrap()
                .path()
                .extension()
                .is_none_or(|ext| ext != "sv")
        }));
        let fast_resume = run(&scenario, Some(TEST_RUNTIME_FINGERPRINT)).unwrap();
        assert_eq!(serde_json::to_value(fast_resume.designs).unwrap(), original);
        let source = scenario_dir.join(&report.designs[0].files[0]);
        let bytes = fs::read(&source).unwrap();
        fs::write(&source, "// changed\n").unwrap();
        let error = run(&scenario, Some(TEST_RUNTIME_FINGERPRINT)).unwrap_err();
        assert!(error
            .to_string()
            .contains("differs from regenerated source"));
        assert_eq!(fs::read_to_string(&source).unwrap(), "// changed\n");
        fs::write(&source, bytes).unwrap();
        let checked_resume = run(&scenario, None).unwrap();
        assert_eq!(
            serde_json::to_value(checked_resume.designs).unwrap(),
            original
        );
        scenario.config.group_design_modules = false;
        let error = run(&scenario, None).unwrap_err();
        assert!(error.to_string().contains("different source layout"));
        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn run_design_tools_reports_design_metrics() {
        let out_root = temp_test_dir("design-metrics-report");
        let scenario = make_scenario(
            "design_metrics_case",
            "design metrics report test",
            with_hierarchy_wrapper(
                share_heavy_comb_only_config(ConstructionStrategy::Interleaved, 29, 0.9),
                2,
                4,
            ),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let mut cli = test_cli();
        cli.skip_verilator = true;
        cli.skip_yosys = true;

        let mut generator = Generator::new(scenario.config.clone());
        let prepared = prepare_design(&mut generator, &scenario_dir, 0, &scenario.config).unwrap();
        let report = run_design_tools(&cli, &prepared, None).unwrap();

        assert_eq!(report.metrics, prepared.metrics);
        assert_eq!(report.metrics.design, report.top);
        assert_eq!(report.metrics.num_instances, report.hierarchy.top_instances);
        assert_eq!(
            report.metrics.num_unique_instantiated_modules,
            report.hierarchy.unique_instantiated_modules
        );

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn recursive_hierarchy_facts_follow_design_metrics() {
        let out_root = temp_test_dir("recursive-hierarchy-facts");
        let mut cfg = share_heavy_comb_only_config(ConstructionStrategy::Interleaved, 31, 0.4);
        cfg.min_inputs = 2;
        cfg.max_inputs = 3;
        cfg.min_outputs = 1;
        cfg.max_outputs = 2;
        cfg.min_width = 1;
        cfg.max_width = 4;
        cfg.max_depth = 3;
        let scenario = make_scenario(
            "recursive_hierarchy_case",
            "recursive hierarchy facts test",
            with_recursive_hierarchy_profile(
                cfg,
                2,
                2,
                1,
                2,
                BTreeMap::from([
                    (0, CountRange { min: 2, max: 2 }),
                    (1, CountRange { min: 1, max: 1 }),
                ]),
            ),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let mut generator = Generator::new(scenario.config.clone());
        let prepared = prepare_design(&mut generator, &scenario_dir, 0, &scenario.config).unwrap();

        assert_eq!(
            prepared.hierarchy.library_modules,
            prepared.metrics.num_library_modules
        );
        assert_eq!(
            prepared.hierarchy.unique_instantiated_modules,
            prepared.metrics.num_unique_instantiated_modules
        );
        assert_eq!(
            prepared.hierarchy.underinstantiated_library,
            prepared.metrics.num_unused_module_definitions > 0
        );
        assert_eq!(
            prepared.hierarchy.reused_child_definition,
            prepared
                .metrics
                .instantiated_module_histogram
                .values()
                .any(|&count| count > 1)
        );

        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn design_manifest_embeds_design_metrics() {
        let out_root = temp_test_dir("design-metrics-manifest");
        let scenario = make_scenario(
            "design_manifest_case",
            "design metrics manifest test",
            with_hierarchy_wrapper(
                share_heavy_comb_only_config(ConstructionStrategy::Interleaved, 31, 0.9),
                4,
                2,
            ),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).expect("create scenario dir");

        let mut cli = test_cli();
        cli.skip_verilator = true;
        cli.skip_yosys = true;

        let mut generator = Generator::new(scenario.config.clone());
        let prepared = prepare_design(&mut generator, &scenario_dir, 0, &scenario.config).unwrap();
        let report = run_design_tools(&cli, &prepared, None).unwrap();

        write_design_scenario_manifest(&scenario_dir, &scenario, std::slice::from_ref(&report))
            .unwrap();

        let manifest: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(scenario_dir.join("manifest.json")).unwrap())
                .unwrap();
        let design = &manifest["designs"][0];
        assert_eq!(
            design["metrics"]["num_instances"].as_u64(),
            Some(report.metrics.num_instances as u64)
        );
        assert_eq!(
            design["metrics"]["num_unused_leaf_modules"].as_u64(),
            Some(report.metrics.num_unused_leaf_modules as u64)
        );
        assert_eq!(
            design["hierarchy"]["top_instances"].as_u64(),
            Some(report.hierarchy.top_instances as u64)
        );
        assert_eq!(design["top"].as_str(), Some(report.top.as_str()));

        let _ = fs::remove_dir_all(out_root);
    }

    fn test_cli_resume() -> Cli {
        let mut cli = test_cli();
        cli.skip_verilator = true;
        cli.skip_yosys = true;
        cli.resume = true;
        cli
    }

    // ===============================================================
    // DIFFERENTIAL-SIMULATION.3b.2 — cargo-portable proofs of the
    // tool_matrix --diff-sim wiring (CLI flag, per-axis subset
    // selector, axis classifier, DUT-port parser, coverage merge,
    // ModuleReport.diff_sim threading). The end-to-end #[ignore]
    // gate lives separately so cargo test stays green tool-less
    // (Phase-1 doctrine).
    // ===============================================================

    #[test]
    fn diff_sim_cli_flag_defaults_to_false_and_parses_when_set() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.diff_sim);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--diff-sim",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.diff_sim);
    }

    #[test]
    fn classify_diff_sim_axis_buckets_each_axis_correctly() {
        let comb = Config {
            memory_prob: 0.0,
            fsm_prob: 0.0,
            flop_prob: 0.0,
            ..Config::default()
        };
        assert_eq!(classify_diff_sim_axis(&comb), "combinational");
        let seq = Config {
            memory_prob: 0.0,
            fsm_prob: 0.0,
            flop_prob: 1.0,
            ..Config::default()
        };
        assert_eq!(classify_diff_sim_axis(&seq), "sequential-flop");
        // Memory and fsm take precedence over flop_prob; they
        // imply sequential state but the bucket name is more
        // specific.
        let mem = Config {
            memory_prob: 0.5,
            ..Config::default()
        };
        assert_eq!(classify_diff_sim_axis(&mem), "memory");
        let fsm = Config {
            memory_prob: 0.0,
            fsm_prob: 0.5,
            ..Config::default()
        };
        assert_eq!(classify_diff_sim_axis(&fsm), "fsm");
    }

    #[test]
    fn select_diff_sim_subset_picks_first_per_axis_and_caps_at_five() {
        // Build a synthetic scenario list covering all 5 axes
        // plus extras of the first axis (combinational) — the
        // selector should pick only the FIRST of each axis.
        let comb = Config {
            memory_prob: 0.0,
            fsm_prob: 0.0,
            flop_prob: 0.0,
            ..Config::default()
        };
        let seq = Config {
            memory_prob: 0.0,
            fsm_prob: 0.0,
            flop_prob: 1.0,
            ..Config::default()
        };
        let mem = Config {
            memory_prob: 0.5,
            ..Config::default()
        };
        let fsm = Config {
            memory_prob: 0.0,
            fsm_prob: 0.5,
            ..Config::default()
        };
        let scenarios = vec![
            Scenario {
                name: "comb-a".to_string(),
                description: "comb-a".to_string(),
                config: comb.clone(),
            },
            Scenario {
                name: "comb-b".to_string(),
                description: "comb-b".to_string(),
                config: comb,
            },
            Scenario {
                name: "seq-flop".to_string(),
                description: "seq-flop".to_string(),
                config: seq,
            },
            Scenario {
                name: "mem".to_string(),
                description: "mem".to_string(),
                config: mem,
            },
            Scenario {
                name: "fsm".to_string(),
                description: "fsm".to_string(),
                config: fsm,
            },
        ];

        let picked = select_diff_sim_subset(&scenarios);
        // First per axis, no duplicates.
        assert!(picked.contains(&"comb-a".to_string()));
        assert!(!picked.contains(&"comb-b".to_string()));
        assert!(picked.contains(&"seq-flop".to_string()));
        assert!(picked.contains(&"mem".to_string()));
        assert!(picked.contains(&"fsm".to_string()));
        assert!(picked.len() <= 5);
    }

    #[test]
    fn diff_sim_subset_against_default_scenarios_is_nonempty_and_capped() {
        let scenarios = build_scenarios(0, ScenarioSet::Default).expect("build scenarios");
        let picked = select_diff_sim_subset(&scenarios);
        assert!(
            !picked.is_empty(),
            "default scenarios must yield at least one axis"
        );
        assert!(picked.len() <= 5, "K=5 cap honored");
        for name in &picked {
            assert!(
                scenarios.iter().any(|s| &s.name == name),
                "picked name {name} must exist in scenarios"
            );
        }
    }

    #[test]
    fn merge_coverage_unions_saw_design_with_cross_simulator_agreement() {
        let mut dst = CoverageSummary::default();
        let src = CoverageSummary {
            saw_design_with_cross_simulator_agreement: true,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &src);
        assert!(dst.saw_design_with_cross_simulator_agreement);
        // Re-merging with `false` source must not flip the dst.
        let zero = CoverageSummary::default();
        merge_coverage(&mut dst, &zero);
        assert!(dst.saw_design_with_cross_simulator_agreement);
    }

    #[test]
    fn summarize_coverage_lights_cross_simulator_agreement_from_any_passing_diff_sim() {
        let scenario = Scenario {
            name: "synthetic".to_string(),
            description: "synthetic".to_string(),
            config: Config::default(),
        };
        let mut modules: Vec<ModuleReport> = (0..3)
            .map(|i| ModuleReport {
                file: format!("mod_{i}.sv"),
                name: format!("mod_{i}"),
                metrics: Metrics::default(),
                verilator: None,
                iverilog_compile: None,
                sv2v: None,
                slang: None,
                slang_facts: None,
                yosys: vec![],
                diff_sim: None,
                netlist_equiv: None,
                divergence: None,
                emitted_soft_union_overlay: false,
                emitted_combinational_function: false,
                emitted_generate_loop: false,
                emitted_combinational_task: false,
                emitted_cone_function: false,
                emitted_multi_output_task: false,
                emitted_mux_if: false,
                emitted_case_mux_if: false,
                emitted_casez_mux_if: false,
                emitted_nested_generate_loop: false,
                structured_gates_present: 0,
                statically_folded_structured_gates: 0,
                slice_read_sources_taken: 0,
                emitted_unique_case_qualifier: false,
                emitted_priority_case_qualifier: false,
            })
            .collect();
        // No DUTs ran diff-sim ⇒ fact stays false.
        let cov0 = summarize_coverage(&scenario, &modules, false);
        assert!(!cov0.saw_design_with_cross_simulator_agreement);
        // One DUT ran but failed ⇒ fact stays false.
        modules[1].diff_sim = Some(DiffSimReport {
            ran: true,
            success: false,
            n_samples: 8,
            skip_reason: String::new(),
            mismatch_excerpt: Some("iverilog | verilator\nA | B\n".to_string()),
            masked_tokens: 0,
            compared_tokens: 8,
            fault: None,
        });
        let cov1 = summarize_coverage(&scenario, &modules, false);
        assert!(!cov1.saw_design_with_cross_simulator_agreement);
        // Another DUT ran AND succeeded ⇒ fact fires.
        modules[2].diff_sim = Some(DiffSimReport {
            ran: true,
            success: true,
            n_samples: 8,
            skip_reason: String::new(),
            mismatch_excerpt: None,
            masked_tokens: 0,
            compared_tokens: 8,
            fault: None,
        });
        let cov2 = summarize_coverage(&scenario, &modules, false);
        assert!(cov2.saw_design_with_cross_simulator_agreement);
    }

    // ===============================================================
    // ACCEPTANCE-DIVERGENCE-HUNTING.2c.2 — cargo-portable proofs of
    // the tool_matrix --divergence column (CLI flag, the pure-projection
    // `unit_divergence` over already-run tools, coverage merge, and the
    // opportunistic `saw_acceptance_divergence` fact). The real-tool
    // end-to-end gate is `.2f` (kept separate so cargo test stays green
    // tool-less — Phase-1 doctrine).
    // ===============================================================

    #[test]
    fn divergence_cli_flag_defaults_to_false_and_parses_when_set() {
        use clap::Parser;
        let no_flag =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(!no_flag.divergence);
        let with_flag = Cli::try_parse_from([
            "tool_matrix",
            "--divergence",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        assert!(with_flag.divergence);
    }

    /// A synthetic `ToolInvocation` for the divergence proofs (no real tool
    /// spawned — the column is a pure projection of already-run invocations).
    fn divergence_test_inv(tool: &str, success: bool, exit_code: Option<i32>) -> ToolInvocation {
        ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: tool.to_string(),
            argv: vec![tool.to_string()],
            success,
            exit_code,
            stdout_log: None,
            stderr_log: None,
            error: if success {
                None
            } else {
                Some(format!("{tool}: not clean"))
            },
            version: None,
        }
    }

    #[test]
    fn unit_divergence_projects_already_run_tools_and_classifies_accept_reject() {
        use clap::Parser;
        // A unique parent with NO `.divergence-subset` sentinel ⇒ the
        // membership check defaults to "evaluate this scenario" (the helper is
        // testable without going through `run_matrix`).
        let parent = temp_test_dir("divergence-unit-proof");
        let scenario_dir = parent.join("scenario");
        let verilator = divergence_test_inv("verilator", true, Some(0));
        let yosys = vec![divergence_test_inv("yosys-without-abc", false, Some(1))];

        // Column off ⇒ no report at all (default-off / byte-identical).
        let off =
            Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).expect("parse");
        assert!(unit_divergence(
            &off,
            &scenario_dir,
            "module",
            "m",
            Some(&verilator),
            &yosys,
            None,
            None,
            None,
        )
        .is_none());

        // Column on ⇒ the tools the matrix already ran are projected and the
        // accept-vs-reject disagreement is classified — no extra tool spawned.
        let on = Cli::try_parse_from([
            "tool_matrix",
            "--divergence",
            "--out",
            ".cache/anvil-sandbox/x",
        ])
        .expect("parse");
        let report = unit_divergence(
            &on,
            &scenario_dir,
            "module",
            "m",
            Some(&verilator),
            &yosys,
            None,
            None,
            None,
        )
        .expect("divergence column populated when enabled and in subset");
        assert_eq!(report.kind, "module");
        assert_eq!(report.top, "m");
        assert_eq!(report.verdicts.len(), 2);
        assert!(report.diverged);
        assert_eq!(report.divergences.len(), 1);
        assert_eq!(report.divergences[0].kind, "accept_reject");
        assert_eq!(
            report.divergences[0].tools,
            vec!["verilator", "yosys-without-abc"]
        );

        let _ = fs::remove_dir_all(&parent);
    }

    #[test]
    fn merge_coverage_unions_saw_acceptance_divergence() {
        let mut dst = CoverageSummary::default();
        let src = CoverageSummary {
            saw_acceptance_divergence: true,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &src);
        assert!(dst.saw_acceptance_divergence);
        // Re-merging with a `false` source must not flip the dst.
        merge_coverage(&mut dst, &CoverageSummary::default());
        assert!(dst.saw_acceptance_divergence);
    }

    #[test]
    fn summarize_coverage_lights_acceptance_divergence_from_a_diverged_module() {
        let scenario = Scenario {
            name: "synthetic".to_string(),
            description: "synthetic".to_string(),
            config: Config::default(),
        };
        let mut modules: Vec<ModuleReport> = (0..2)
            .map(|i| ModuleReport {
                file: format!("mod_{i}.sv"),
                name: format!("mod_{i}"),
                metrics: Metrics::default(),
                verilator: None,
                iverilog_compile: None,
                sv2v: None,
                slang: None,
                slang_facts: None,
                yosys: vec![],
                diff_sim: None,
                netlist_equiv: None,
                divergence: None,
                emitted_soft_union_overlay: false,
                emitted_combinational_function: false,
                emitted_generate_loop: false,
                emitted_combinational_task: false,
                emitted_cone_function: false,
                emitted_multi_output_task: false,
                emitted_mux_if: false,
                emitted_case_mux_if: false,
                emitted_casez_mux_if: false,
                emitted_nested_generate_loop: false,
                structured_gates_present: 0,
                statically_folded_structured_gates: 0,
                slice_read_sources_taken: 0,
                emitted_unique_case_qualifier: false,
                emitted_priority_case_qualifier: false,
            })
            .collect();
        // No unit carries a divergence report ⇒ the opportunistic fact stays
        // false.
        let cov0 = summarize_coverage(&scenario, &modules, false);
        assert!(!cov0.saw_acceptance_divergence);
        // An all-agree report (`diverged == false`) ⇒ still false: all-agree is
        // the valid-by-construction steady state, so it is NOT a finding.
        modules[0].divergence = Some(DivergenceReport {
            run_id: "mod_0".to_string(),
            lane: "dut".to_string(),
            kind: "module".to_string(),
            top: "mod_0".to_string(),
            sandbox: ".cache/anvil-sandbox/s".to_string(),
            verdicts: vec![],
            diverged: false,
            divergences: vec![],
            declined: None,
        });
        let cov1 = summarize_coverage(&scenario, &modules, false);
        assert!(!cov1.saw_acceptance_divergence);
        // A unit whose report diverged ⇒ the opportunistic fact fires.
        modules[1].divergence = Some(DivergenceReport {
            run_id: "mod_1".to_string(),
            lane: "dut".to_string(),
            kind: "module".to_string(),
            top: "mod_1".to_string(),
            sandbox: ".cache/anvil-sandbox/s".to_string(),
            verdicts: vec![],
            diverged: true,
            divergences: vec![divergence::Divergence {
                kind: "accept_reject".to_string(),
                tools: vec!["verilator".to_string(), "yosys-without-abc".to_string()],
            }],
            declined: None,
        });
        let cov2 = summarize_coverage(&scenario, &modules, false);
        assert!(cov2.saw_acceptance_divergence);
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.2b` — the slang column's `extract_facts`
    /// `AdapterFacts` thread into `ModuleReport.slang_facts` and serialize there,
    /// but the field is **off the wire when `None`** (`skip_serializing_if`), so a
    /// default run (slang column off) is byte-identical to a pre-`.2c.2b` report.
    // `TRUST-HARDENING.8c` — the RTL-against-netlist column.

    #[test]
    fn netlist_equiv_flag_defaults_off_and_carries_its_bound_when_set() {
        use clap::Parser;
        let off = Cli::try_parse_from(["tool_matrix", "--out", ".cache/anvil-sandbox/x"]).unwrap();
        assert!(!off.netlist_equiv);
        assert_eq!(netlist_equiv_bound(&off), None);
        assert_eq!((off.netlist_equiv_cycles, off.netlist_equiv_limit), (4, 30));
        let on = Cli::try_parse_from([
            "tool_matrix",
            "--out",
            ".cache/anvil-sandbox/x",
            "--netlist-equiv",
            "--netlist-equiv-cycles",
            "2",
            "--netlist-equiv-limit",
            "9",
        ])
        .unwrap();
        assert_eq!(netlist_equiv_bound(&on), Some((2, 9)));
    }

    fn equiv_report(verdict: netlist_equiv::EquivVerdict) -> NetlistEquivReport {
        NetlistEquivReport {
            cycles: 4,
            limit_s: 30,
            rows: vec![netlist_equiv::EquivRow {
                plan: "without-abc".to_string(),
                verdict,
                seconds: 1.0,
                proved_cycles: 0,
                error: String::new(),
                replay: None,
                hierarchical: None,
                simulation: None,
            }],
            control: Some(netlist_equiv::EquivRow {
                plan: "without-abc".to_string(),
                verdict: netlist_equiv::EquivVerdict::Counterexample,
                seconds: 1.0,
                proved_cycles: 0,
                error: String::new(),
                replay: None,
                hierarchical: None,
                simulation: None,
            }),
        }
    }

    fn module_with_column(column: Option<NetlistEquivReport>) -> ModuleReport {
        ModuleReport {
            file: "mod_0.sv".to_string(),
            name: "mod_0".to_string(),
            metrics: Metrics::default(),
            verilator: None,
            iverilog_compile: None,
            sv2v: None,
            slang: None,
            slang_facts: None,
            yosys: vec![],
            diff_sim: None,
            netlist_equiv: column,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
        }
    }

    #[test]
    fn netlist_equiv_is_off_the_wire_when_it_did_not_run() {
        let off = serde_json::to_value(module_with_column(None)).unwrap();
        assert!(off.get("netlist_equiv").is_none());
        let summary = summarize_tools(&[module_with_column(None)]);
        assert!(serde_json::to_value(&summary)
            .unwrap()
            .get("netlist_equiv")
            .is_none());
        assert!(!summary.any_failed());

        let on = serde_json::to_value(module_with_column(Some(equiv_report(
            netlist_equiv::EquivVerdict::Proved,
        ))))
        .unwrap();
        assert_eq!(on["netlist_equiv"]["cycles"], 4);
        assert_eq!(on["netlist_equiv"]["limit_s"], 30);
        assert_eq!(on["netlist_equiv"]["rows"][0]["verdict"], "proved");
    }

    #[test]
    fn netlist_equiv_tally_decides_whether_a_run_reads_as_clean() {
        let clean = summarize_tools(&[module_with_column(Some(equiv_report(
            netlist_equiv::EquivVerdict::Proved,
        )))]);
        assert!(!clean.any_failed());
        let timeout = summarize_tools(&[module_with_column(Some(equiv_report(
            netlist_equiv::EquivVerdict::Timeout,
        )))]);
        assert!(
            !timeout.any_failed(),
            "a timeout is no answer, not a failure"
        );
        for bad in [
            netlist_equiv::EquivVerdict::Counterexample,
            netlist_equiv::EquivVerdict::Error,
        ] {
            let summary = summarize_tools(&[module_with_column(Some(equiv_report(bad)))]);
            assert!(summary.any_failed(), "{bad:?} read as clean");
        }
        let mut merged = ToolSummary::default();
        merge_tool_summary(&mut merged, &clean);
        merge_tool_summary(&mut merged, &clean);
        assert_eq!(merged.netlist_equiv.unwrap().proved, 2);
    }

    #[test]
    fn netlist_equiv_checkpoint_asked_under_another_bound_is_not_reused() {
        let mut cli = test_cli();
        let checkpoint = ModuleCheckpoint {
            skip_verilator: cli.skip_verilator,
            skip_yosys: cli.skip_yosys,
            iverilog_compile: cli.iverilog_compile,
            sv2v: cli.sv2v,
            slang: cli.slang,
            netlist_equiv_bound: None,
            yosys_mode: yosys_mode_slug(cli.yosys_mode).to_string(),
            runtime_fingerprint: None,
            sv_hash: None,
            generator_checkpoint: None,
            report: module_with_column(None),
        };
        assert!(checkpoint_matches_cli(&checkpoint, &cli));
        cli.netlist_equiv = true;
        assert!(!checkpoint_matches_cli(&checkpoint, &cli));
        let asked = ModuleCheckpoint {
            netlist_equiv_bound: netlist_equiv_bound(&cli),
            ..checkpoint
        };
        assert!(checkpoint_matches_cli(&asked, &cli));
        cli.netlist_equiv_cycles += 1;
        assert!(!checkpoint_matches_cli(&asked, &cli));
    }

    #[test]
    fn netlist_equiv_checkpoint_reasks_timeouts_that_predate_the_fallbacks() {
        let mut cli = test_cli();
        cli.netlist_equiv = true;
        let mut report = equiv_report(netlist_equiv::EquivVerdict::Timeout);
        assert!(!equiv_checkpoint_is_current(Some(&report), &cli, true));

        report.rows[0].hierarchical = Some(netlist_equiv::HierarchicalProof {
            checked: 1,
            proved: 0,
            reason: "local solver timed out".into(),
            first_difference: None,
            refined_unknown: Vec::new(),
        });
        assert!(!equiv_checkpoint_is_current(Some(&report), &cli, true));
        report.rows[0].simulation = Some(netlist_equiv::TimeoutSimulation {
            seed: 0,
            steps: 0,
            seconds: 180.0,
            defined_bits: 0,
            reason: "simulation reached its time budget".into(),
        });
        assert!(equiv_checkpoint_is_current(Some(&report), &cli, true));

        report.rows[0]
            .hierarchical
            .as_mut()
            .unwrap()
            .first_difference = Some("child".into());
        assert!(!equiv_checkpoint_is_current(Some(&report), &cli, true));
        cli.netlist_equiv_script = PathBuf::from("custom-script.py");
        assert!(equiv_checkpoint_is_current(Some(&report), &cli, true));
    }

    #[test]
    fn netlist_equiv_checkpoint_refreshes_confirmations_that_predate_localization() {
        let cli_for_run = |absence| {
            let mut cli = test_cli();
            cli.netlist_equiv = true;
            cli.netlist_equiv_absence.set(absence).unwrap();
            cli
        };
        let ready = cli_for_run(None);
        let unavailable = cli_for_run(Some("script unavailable".into()));
        let mut report = equiv_report(netlist_equiv::EquivVerdict::Counterexample);
        let old_replay = netlist_equiv::EquivReplay {
            verdict: netlist_equiv::ReplayVerdict::Confirmed,
            reason: "differed in both simulators".into(),
            localization: None,
        };
        report.rows[0].replay = Some(old_replay.clone());
        report.control.as_mut().unwrap().replay = Some(old_replay);
        assert!(!equiv_checkpoint_is_current(Some(&report), &ready, true));
        assert!(equiv_checkpoint_is_current(Some(&report), &ready, false));
        assert!(equiv_checkpoint_is_current(
            Some(&report),
            &unavailable,
            true
        ));

        report.rows[0].replay.as_mut().unwrap().localization = Some(
            serde_json::from_str(
                r#"{"verdict":"unavailable","checked":0,"skipped":[],"seconds":180.0}"#,
            )
            .unwrap(),
        );
        assert!(equiv_checkpoint_is_current(Some(&report), &ready, true));
    }

    #[test]
    fn netlist_equiv_resume_refreshes_eligible_checkpoints_when_the_runner_appears() {
        let cli_for_run = |absence| {
            let mut cli = test_cli();
            cli.skip_yosys = false;
            cli.netlist_equiv = true;
            cli.netlist_equiv_script = PathBuf::from("custom-script.py");
            cli.netlist_equiv_absence.set(absence).unwrap();
            cli
        };
        let missing = cli_for_run(Some("script unavailable".into()));
        let ready = cli_for_run(None);
        let module = ModuleCheckpoint {
            skip_verilator: ready.skip_verilator,
            skip_yosys: ready.skip_yosys,
            iverilog_compile: ready.iverilog_compile,
            sv2v: ready.sv2v,
            slang: ready.slang,
            netlist_equiv_bound: netlist_equiv_bound(&ready),
            yosys_mode: yosys_mode_slug(ready.yosys_mode).into(),
            runtime_fingerprint: None,
            sv_hash: None,
            generator_checkpoint: None,
            report: ModuleReport {
                yosys: vec![passing_invocation()],
                ..module_with_column(None)
            },
        };
        let mut design = DesignCheckpoint {
            skip_verilator: module.skip_verilator,
            skip_yosys: module.skip_yosys,
            iverilog_compile: module.iverilog_compile,
            sv2v: module.sv2v,
            slang: module.slang,
            netlist_equiv_bound: module.netlist_equiv_bound,
            yosys_mode: module.yosys_mode.clone(),
            runtime_fingerprint: None,
            files: vec![],
            generator_checkpoint: None,
            report: DesignReport {
                index: 0,
                top: "top".into(),
                files: vec![],
                grouped_sv_path: None,
                modules: vec![],
                hierarchy: HierarchyFacts::default(),
                metrics: DesignMetrics::default(),
                verilator: None,
                yosys: vec![passing_invocation()],
                iverilog_compile: None,
                sv2v: None,
                slang: None,
                slang_facts: None,
                netlist_equiv: None,
                divergence: None,
            },
        };
        assert!(checkpoint_matches_cli(&module, &missing));
        assert!(checkpoint_matches_design_cli(&design, &missing));
        assert!(!checkpoint_matches_cli(&module, &ready));
        assert!(!checkpoint_matches_design_cli(&design, &ready));

        design.report.netlist_equiv = Some(equiv_report(netlist_equiv::EquivVerdict::Proved));
        assert!(checkpoint_matches_design_cli(&design, &ready));
        design.report.netlist_equiv = None;
        design.report.yosys[0].success = false;
        assert!(checkpoint_matches_design_cli(&design, &ready));
    }

    #[test]
    fn netlist_equiv_with_no_script_records_no_column_and_does_not_fail() {
        let dir = temp_test_dir("netlist-equiv-absent");
        let mut cli = test_cli();
        cli.netlist_equiv = true;
        cli.netlist_equiv_script = dir.join("no-such-script.py");
        assert!(netlist_equiv_absent(&cli)
            .unwrap()
            .contains("no-such-script.py"));
        let got = run_netlist_equiv(&cli, &dir, "m", &[dir.join("m.sv")], true).unwrap();
        assert_eq!(got, None);
        let _ = fs::remove_dir_all(dir);
    }

    /// The real script on the real tools, through the design path, since that is the path no
    /// small gate reaches. Absent tools skip it, as for every other column's end-to-end test.
    #[test]
    fn netlist_equiv_runs_for_real_on_a_design_and_reads_what_the_script_says() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut cli = test_cli();
        cli.skip_verilator = false;
        cli.netlist_equiv = true;
        cli.netlist_equiv_script = root.join(netlist_equiv::DEFAULT_SCRIPT);
        // A tight bound, since this runs on every source commit. A plant still answers well
        // inside it, and a proof that does not is `timeout`, which the assert below allows.
        cli.netlist_equiv_cycles = 2;
        cli.netlist_equiv_limit = 3;
        if netlist_equiv_absent(&cli).is_some()
            || anvil::downstream::tool_version("verilator").is_none()
        {
            eprintln!("netlist_equiv end-to-end: tools absent; skip");
            return;
        }
        let out_root = temp_test_dir("netlist-equiv-design");
        let scenario = make_scenario(
            "netlist_equiv_case",
            "netlist equiv test",
            with_hierarchy_wrapper(
                share_heavy_comb_only_config(ConstructionStrategy::Interleaved, 29, 0.9),
                2,
                4,
            ),
        )
        .expect("scenario");
        let scenario_dir = out_root.join(&scenario.name);
        fs::create_dir_all(&scenario_dir).unwrap();
        let mut generator = Generator::new(scenario.config.clone());
        let prepared = prepare_design(&mut generator, &scenario_dir, 0, &scenario.config).unwrap();
        for file in &prepared.files {
            fs::write(&file.sv_path, &file.sv_text).unwrap();
        }
        let report = run_design_tools(&cli, &prepared, None).unwrap();
        let column = report.netlist_equiv.expect("the column ran");
        assert_eq!((column.cycles, column.limit_s), (2, 3));
        assert_eq!(
            column
                .rows
                .iter()
                .map(|r| r.plan.as_str())
                .collect::<Vec<_>>(),
            ["without-abc", "with-abc"]
        );
        assert!(
            column.rows.iter().all(|r| matches!(
                r.verdict,
                netlist_equiv::EquivVerdict::Proved
                    | netlist_equiv::EquivVerdict::ProvedHierarchical
                    | netlist_equiv::EquivVerdict::SimulatedAgree
                    | netlist_equiv::EquivVerdict::Timeout
            )),
            "{column:?}"
        );
        assert_eq!(
            column.control.expect("the first design plants").verdict,
            netlist_equiv::EquivVerdict::Counterexample
        );
        let _ = fs::remove_dir_all(out_root);
    }

    #[test]
    fn slang_facts_serialize_only_when_present() {
        let mut module = ModuleReport {
            file: "mod_0.sv".to_string(),
            name: "mod_0".to_string(),
            metrics: Metrics::default(),
            verilator: None,
            iverilog_compile: None,
            sv2v: None,
            slang: None,
            slang_facts: None,
            yosys: vec![],
            diff_sim: None,
            netlist_equiv: None,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
        };
        // None ⇒ the key is absent from the serialized report (byte-identical).
        let json = serde_json::to_value(&module).unwrap();
        assert!(json.get("slang_facts").is_none());
        // Some ⇒ the SCHEMA-DERIVED projection appears, with slang's own keys
        // (`type` via the `ty` serde rename).
        module.slang_facts = Some(AdapterFacts {
            adapter: "slang".to_string(),
            top: "mod_0".to_string(),
            ports: vec![anvil::downstream::AdapterPortFact {
                name: "a".to_string(),
                direction: "In".to_string(),
                ty: "logic[3:0]".to_string(),
            }],
            instances: vec![anvil::downstream::AdapterInstanceFact {
                name: "u0".to_string(),
                definition: "child".to_string(),
            }],
        });
        let json = serde_json::to_value(&module).unwrap();
        assert_eq!(json["slang_facts"]["adapter"], serde_json::json!("slang"));
        assert_eq!(json["slang_facts"]["top"], serde_json::json!("mod_0"));
        assert_eq!(
            json["slang_facts"]["ports"][0]["type"],
            serde_json::json!("logic[3:0]")
        );
        assert_eq!(
            json["slang_facts"]["instances"][0]["definition"],
            serde_json::json!("child")
        );
    }

    // NOTE: `parse_dut_ports_recognises_anvil_emitter_shape` and
    // `emit_testbench_for_ports_renders_combinational_and_sequential_shapes`
    // moved to `src/diff_sim/mod.rs` with their functions in
    // `BUG-HUNT-ORCHESTRATION.2a`.

    /// `DIFFERENTIAL-SIMULATION.3b.2` end-to-end tool-gated proof:
    /// run the matrix's per-module diff-sim helper against a real
    /// generated DUT and assert the `DiffSimReport` records a
    /// byte-equal trace. `#[ignore]` so `cargo test` stays green
    /// tool-less (Phase-1 doctrine). Run explicitly:
    /// `cargo test --bin tool_matrix -- --ignored
    /// run_diff_sim_for_module_end_to_end_gate`.
    #[test]
    #[ignore]
    fn run_diff_sim_for_module_end_to_end_gate() {
        use anvil::diff_sim;
        if !diff_sim::tools_present() {
            eprintln!(
                "run_diff_sim_for_module_end_to_end_gate: iverilog and/or verilator absent; skip"
            );
            return;
        }
        // Build a small combinational DUT (the diff-sim-portable
        // shape — same as tests/diff_sim.rs's seed=7 combinational
        // case so behavior is known-good per .2b.2's verification).
        let cfg = Config {
            seed: 7,
            flop_prob: 0.0,
            ..Config::default()
        };
        let mut gen = Generator::new(cfg);
        let top = gen.generate_module();
        let sv = anvil::emit::to_sv(&top);
        let dir = anvil::paths::sandbox_root().join(format!(
            "anvil-tool-matrix-diff-sim-e2e-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("create dir");
        // Wire through the matrix's per-module helper.
        let report = run_diff_sim_for_module(&dir, "m_0_0000", &top.name, &sv);
        // Helper diagnostics → easier debugging.
        eprintln!("run_diff_sim_for_module ⇒ {report:?}");
        assert!(
            report.ran,
            "diff-sim should have run; skip_reason={:?}",
            report.skip_reason
        );
        assert!(
            report.success,
            "diff-sim should match byte-for-byte; excerpt={:?}",
            report.mismatch_excerpt
        );
        assert!(report.n_samples > 0, "diff-sim should report sample count");
        // Cleanup.
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ===============================================================
    // MULTI-CLOCK-CDC.3b.2 — cargo-portable proofs of the new
    // multi-clock coverage facts (CoverageSummary fields,
    // merge_coverage union, summarize_coverage lighting, the new
    // default-set scenario builder).
    // ===============================================================

    #[test]
    fn merge_coverage_unions_saw_multi_clock_design() {
        let mut dst = CoverageSummary::default();
        let src = CoverageSummary {
            saw_multi_clock_design: true,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &src);
        assert!(dst.saw_multi_clock_design);
        assert!(!dst.saw_cdc_2_flop_synchronizer);
        // Re-merge with empty source must not clear.
        merge_coverage(&mut dst, &CoverageSummary::default());
        assert!(dst.saw_multi_clock_design);
    }

    #[test]
    fn merge_coverage_unions_saw_cdc_2_flop_synchronizer() {
        let mut dst = CoverageSummary::default();
        let src = CoverageSummary {
            saw_cdc_2_flop_synchronizer: true,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &src);
        assert!(dst.saw_cdc_2_flop_synchronizer);
        assert!(!dst.saw_multi_clock_design);
    }

    #[test]
    fn merge_coverage_unions_saw_cdc_nflop_synchronizer() {
        let mut dst = CoverageSummary::default();
        let src = CoverageSummary {
            saw_cdc_nflop_synchronizer: true,
            ..CoverageSummary::default()
        };
        merge_coverage(&mut dst, &src);
        assert!(dst.saw_cdc_nflop_synchronizer);
        assert!(!dst.saw_cdc_2_flop_synchronizer);
    }

    #[test]
    fn summarize_coverage_lights_multi_clock_facts_from_module_metrics() {
        let scenario = Scenario {
            name: "synthetic".to_string(),
            description: "synthetic".to_string(),
            config: Config::default(),
        };
        // Baseline: K=1 module, no chains → both facts stay false.
        let mut modules: Vec<ModuleReport> = vec![ModuleReport {
            file: "m.sv".into(),
            name: "m".into(),
            metrics: Metrics::default(),
            verilator: None,
            iverilog_compile: None,
            sv2v: None,
            slang: None,
            slang_facts: None,
            yosys: vec![],
            diff_sim: None,
            netlist_equiv: None,
            divergence: None,
            emitted_soft_union_overlay: false,
            emitted_combinational_function: false,
            emitted_generate_loop: false,
            emitted_combinational_task: false,
            emitted_cone_function: false,
            emitted_multi_output_task: false,
            emitted_mux_if: false,
            emitted_case_mux_if: false,
            emitted_casez_mux_if: false,
            emitted_nested_generate_loop: false,
            structured_gates_present: 0,
            statically_folded_structured_gates: 0,
            slice_read_sources_taken: 0,
            emitted_unique_case_qualifier: false,
            emitted_priority_case_qualifier: false,
        }];
        let cov0 = summarize_coverage(&scenario, &modules, false);
        assert!(!cov0.saw_multi_clock_design);
        assert!(!cov0.saw_cdc_2_flop_synchronizer);

        // Promote: num_clock_domains=2 lights saw_multi_clock_design.
        modules[0].metrics.num_clock_domains = 2;
        let cov1 = summarize_coverage(&scenario, &modules, false);
        assert!(cov1.saw_multi_clock_design);
        assert!(!cov1.saw_cdc_2_flop_synchronizer);

        // Add a synchronizer chain → both facts light.
        modules[0].metrics.num_cdc_2_flop_synchronizers = 1;
        let cov2 = summarize_coverage(&scenario, &modules, false);
        assert!(cov2.saw_multi_clock_design);
        assert!(cov2.saw_cdc_2_flop_synchronizer);

        modules[0].metrics.max_cdc_synchronizer_stages = 3;
        let cov3 = summarize_coverage(&scenario, &modules, false);
        assert!(cov3.saw_cdc_nflop_synchronizer);
    }

    #[test]
    fn build_default_scenarios_includes_multi_clock_scenario() {
        let scenarios = build_scenarios(0, ScenarioSet::Default).expect("build scenarios");
        let multi_clock = scenarios
            .iter()
            .find(|s| s.name == "int_multi_clock_2flop_sync")
            .expect("multi-clock scenario should be in the default set");
        assert!(multi_clock.config.multi_clock_prob > 0.0);
        assert_eq!(multi_clock.config.flop_prob, 1.0);
        assert_eq!(multi_clock.config.min_width, 1);
        assert_eq!(multi_clock.config.max_width, 1);
        assert_eq!(multi_clock.config.cdc_synchronizer_stages, 2);
        let nflop = scenarios
            .iter()
            .find(|s| s.name == "int_multi_clock_3flop_sync")
            .expect("N-flop multi-clock scenario should be in the default set");
        assert_eq!(nflop.config.cdc_synchronizer_stages, 3);
    }
}
