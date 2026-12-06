//! Gate registry and deterministic matrix planning shared by CLI and MCP.

use crate::downstream::{netlist_equiv, YosysMode};
use crate::matrix_scenarios::{build_scenarios, Scenario, ScenarioSet};
use anyhow::{bail, ensure, Context, Result};
use clap::Parser;
use serde::Serialize;
use std::cell::OnceCell;
use std::path::PathBuf;

pub const DEFAULT_BASE_SEED: u64 = 0;
pub const DEFAULT_MODULES_PER_SCENARIO: usize = 1;

pub const PHASE1_MIN_TOTAL_MODULES: usize = 1000;
const PHASE2_SHARE_MIN_TOTAL_MODULES: usize = 216;
const PHASE3_STRUCTURED_MIN_TOTAL_MODULES: usize = 210;
const PHASE4_HIERARCHY_MIN_DESIGNS_PER_SCENARIO: usize = 4;
const SIGNOFF_KNOB_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const SV_VERSION_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 2;
pub const FUNCTION_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const CONE_FUNCTION_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const MULTI_OUTPUT_TASK_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const CASEZ_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const CASE_QUALIFIER_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const EMIT_SURFACE_INTERACTION_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const NESTED_GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const DECISION_OPERAND_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;
pub const SLICE_READ_SOURCE_SWEEP_MIN_UNITS_PER_SCENARIO: usize = 4;

#[derive(Parser, Debug)]
#[command(
    name = "tool_matrix",
    version,
    about = "Generate a reproducible ANVIL scenario matrix and run Verilator/Yosys on it"
)]
#[doc(hidden)]
pub struct Cli {
    /// Output directory. Each scenario gets its own subdirectory.
    #[arg(long)]
    pub out: Option<PathBuf>,

    /// Base seed used to derive deterministic per-scenario seeds.
    #[arg(long, default_value_t = DEFAULT_BASE_SEED)]
    pub base_seed: u64,

    /// Number of modules to generate per scenario.
    #[arg(long, default_value_t = DEFAULT_MODULES_PER_SCENARIO)]
    pub modules_per_scenario: usize,

    /// Elevate the run to the repo-owned Phase 1 gate:
    /// require full coverage and at least 1000 generated modules total.
    #[arg(long)]
    pub phase1_gate: bool,

    /// Elevate the run to the repo-owned Phase 2 sharing gate:
    /// run the representative share_prob sweep and require its coverage.
    #[arg(long)]
    pub phase2_share_gate: bool,

    /// Elevate the run to the repo-owned Phase 3 structured-surface
    /// gate: run the representative structured-surface matrix and
    /// require its coverage.
    #[arg(long)]
    pub phase3_structured_gate: bool,

    /// Elevate the run to the repo-owned Phase 4 hierarchy gate:
    /// run the representative hierarchy matrix and require its
    /// coverage.
    #[arg(long)]
    pub phase4_hierarchy_gate: bool,

    /// Elevate the run to the repo-owned signoff knob-sweep gate
    /// (`SIGNOFF-AUTOMATION-EXPANSION.2b`): run the focused
    /// richer-knob-sweep matrix (operand/mux-arm duplication,
    /// array-packed aggregate, memory×fsm interplay) and require its
    /// four coverage facts.
    #[arg(long)]
    pub signoff_knob_sweep_gate: bool,

    /// Require synchronous reset, active-high async reset, falling-edge, resetless and enabled flop coverage.
    #[arg(long)]
    pub flop_forms_gate: bool,

    /// Require every signed scalar operation in each construction strategy.
    #[arg(long)]
    pub signed_operators_gate: bool,

    /// Require guarded division, remainder, square and cube in each construction strategy.
    #[arg(long)]
    pub guarded_arithmetic_gate: bool,

    /// Require every extended logic operation in each construction strategy.
    #[arg(long)]
    pub extended_logic_gate: bool,

    /// Require retained data type declarations and acceptance in all four tool columns.
    #[arg(long)]
    pub data_types_gate: bool,

    /// Require retained system function calls and acceptance in all four tool columns.
    #[arg(long)]
    pub system_functions_gate: bool,

    /// Require retained compiler directives, assignment macros, and synthesis attributes.
    #[arg(long)]
    pub preprocessor_gate: bool,

    /// Require retained DUT width parameters, unbased selectors, and package constants.
    #[arg(long)]
    pub parameter_package_gate: bool,

    /// Require retained procedural if qualifiers with their supported tool plans.
    #[arg(long)]
    pub if_qualifiers_gate: bool,

    /// Require each memory form and its inferred port layout in all three construction strategies.
    #[arg(long)]
    pub memory_forms_gate: bool,

    /// Require instance arrays in clocked, recursive and specialized DUTs.
    #[arg(long)]
    pub instance_arrays_gate: bool,

    /// Require scalar and vector bitwise primitive emission.
    #[arg(long)]
    pub gate_primitives_gate: bool,

    /// Require portless DUT children and matched controls.
    #[arg(long)]
    pub no_port_modules_gate: bool,

    /// Require defparam bindings and compatible array grouping.
    #[arg(long)]
    pub defparam_gate: bool,

    /// Require DUT hierarchy syntax and matching grouped and split sources.
    #[arg(long)]
    pub hierarchy_syntax_gate: bool,

    /// Elevate the run to the repo-owned per-version SystemVerilog gate
    /// (`SV-VERSION-TARGETING.2b.2b`): sweep the three IEEE 1800 targets
    /// (2012/2017/2023) over a focused corpus, run Verilator in the
    /// matching `--language 1800-20xx` standard mode, and require a
    /// per-version `saw_sv_version_*_targeted_acceptance` coverage fact.
    #[arg(long)]
    pub sv_version_gate: bool,

    /// Elevate the run to the repo-owned combinational `function
    /// automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.2b.2b`):
    /// force `function_emit_prob = 1.0` over comb-only DUTs across the
    /// three construction strategies and require the
    /// `saw_combinational_function_emit` coverage fact, proving the
    /// emitted functions are accepted warning-clean by Verilator + both
    /// Yosys modes (+ Icarus when `--iverilog-compile` is also set).
    #[arg(long)]
    pub function_emit_gate: bool,

    /// Elevate the run to the repo-owned `generate for` loop emit gate
    /// (`STRUCTURED-EMISSION-EXPANSION.4b.2b`): force
    /// `generate_loop_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_generate_loop_emit`
    /// coverage fact, proving the emitted loops are accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is
    /// also set).
    #[arg(long)]
    pub generate_loop_gate: bool,

    /// Elevate the run to the repo-owned combinational `task automatic`
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION.6b.2b`): force
    /// `task_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_combinational_task_emit`
    /// coverage fact, proving the emitted tasks are accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is
    /// also set).
    #[arg(long)]
    pub task_emit_gate: bool,

    /// Elevate the run to the repo-owned multi-gate-cone `function automatic`
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION.10b.2`): force
    /// `cone_function_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_cone_function_emit`
    /// coverage fact, proving the emitted cone functions are accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is also set).
    #[arg(long)]
    pub cone_function_gate: bool,

    /// Elevate the run to the repo-owned multi-output combinational
    /// `task automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.12b.2b`): force
    /// `multi_output_task_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_multi_output_task_emit`
    /// coverage fact, proving the emitted multi-output tasks are accepted
    /// warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is also set).
    #[arg(long)]
    pub multi_output_task_gate: bool,

    /// Elevate the run to the repo-owned procedural `always_comb` `if`/`else`
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION.15b.2`): force
    /// `mux_if_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_mux_if_emit` coverage fact,
    /// proving the emitted procedural conditionals are accepted warning-clean by
    /// Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is also
    /// set).
    #[arg(long)]
    pub mux_if_gate: bool,

    /// Elevate the run to the repo-owned procedural `always_comb` `if`/`else if`
    /// **priority-chain** emit gate (`STRUCTURED-EMISSION-EXPANSION.17b.2b`): force
    /// `case_mux_if_emit_prob = 1.0` over `case_mux_prob`-biased comb-only DUTs
    /// across the three construction strategies and require the
    /// `saw_case_mux_if_emit` coverage fact, proving the eighth richer-structured
    /// emission surface (the N-way `CaseMux` priority chain; decision `0028`) is
    /// accepted warning-clean by Verilator + both Yosys modes (+ Icarus when
    /// `--iverilog-compile` is also set).
    #[arg(long)]
    pub case_mux_if_gate: bool,

    /// Require CasezMux if chains across all three construction strategies.
    /// The gate forces the projection and checks Verilator, both Yosys modes,
    /// and Icarus when requested. See decision 0140 for the decoder.
    #[arg(long)]
    pub casez_mux_if_gate: bool,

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
    pub case_qualifier_gate: bool,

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
    pub emit_surface_interaction_gate: bool,

    /// Elevate the run to the repo-owned **two-level (nested) `generate for`**
    /// emit gate (`STRUCTURED-EMISSION-EXPANSION-2.1b.2`): force
    /// `nested_generate_loop_emit_prob = 1.0` over comb-only DUTs across the three
    /// construction strategies and require the `saw_nested_generate_loop_emit`
    /// coverage fact, proving the tenth richer-structured emission surface (a
    /// `{K{x}}` replication with a composite `K = A*B` rendered as a `for` inside a
    /// `for`; decision `0105`) is accepted warning-clean by Verilator + both Yosys
    /// modes (+ Icarus when `--iverilog-compile` is also set).
    #[arg(long)]
    pub nested_generate_loop_gate: bool,

    /// Elevate the run to the repo-owned **dynamic decision operand** gate
    /// (`UNUSED-BITS-OF-SIGNAL.4a3b`): force `dynamic_decision_operand_prob = 1.0`
    /// over comb-only DUTs biased to each structured block motif across the three
    /// construction strategies. Requires a downstream-accepted module holding a
    /// structured gate, and **fails on any statically folded one**, because this
    /// knob adds no emitted construct and its whole claim is that absence.
    #[arg(long)]
    pub decision_operand_gate: bool,

    /// Elevate the run to the repo-owned **slice read source** gate
    /// (`UNUSED-BITS-OF-SIGNAL.2b`): force `slice_read_source_prob = 1.0` over comb-only
    /// DUTs across the three construction strategies, and require a downstream-accepted
    /// module in which a selectable `Slice` really took a source something else reads.
    #[arg(long)]
    pub slice_read_source_gate: bool,

    /// Print the built-in scenario list and exit.
    #[arg(long)]
    pub list_scenarios: bool,

    /// Skip Verilator.
    #[arg(long)]
    pub skip_verilator: bool,

    /// Skip Yosys.
    #[arg(long)]
    pub skip_yosys: bool,

    /// Verilator executable to run.
    #[arg(long, default_value = "verilator")]
    pub verilator_bin: String,

    /// Yosys executable to run.
    #[arg(long, default_value = "yosys")]
    pub yosys_bin: String,

    /// Opt-in Icarus Verilog compile/elaboration acceptance column.
    /// When enabled, each generated artifact is compiled with
    /// `iverilog -g2012` after the normal Verilator/Yosys checks.
    /// This is lighter than `--diff-sim`: it proves an additional
    /// open-source simulator/frontend can compile the emitted SV, but
    /// it does not run a testbench or compare traces.
    #[arg(long)]
    pub iverilog_compile: bool,

    /// Icarus Verilog executable to run when `--iverilog-compile` is set.
    #[arg(long, default_value = "iverilog")]
    pub iverilog_bin: String,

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
    pub sv2v: bool,

    /// `sv2v` executable to run when `--sv2v` is set.
    #[arg(long, default_value = "sv2v")]
    pub sv2v_bin: String,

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
    pub slang: bool,

    /// `slang` executable to run when `--slang` is set.
    #[arg(long, default_value = "slang")]
    pub slang_bin: String,

    /// Yosys synthesis mode: keep the current no-ABC path, run the
    /// warning-clean ABC-enabled harness path, or run both.
    #[arg(long, value_enum, default_value_t = YosysMode::WithoutAbc)]
    pub yosys_mode: YosysMode,

    /// Return non-zero if the matrix misses intended coverage.
    #[arg(long)]
    pub fail_on_coverage_gap: bool,

    /// Resume from per-module checkpoints in --out when present.
    #[arg(long)]
    pub resume: bool,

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
    pub diff_sim: bool,

    /// Opt-in RTL-against-netlist column (`TRUST-HARDENING.8c`). When set, each
    /// unit Verilator and Yosys both accepted is asked whether any output can
    /// differ from its own netlist, within `--netlist-equiv-cycles` of reset, on
    /// both synthesis plans. An unresolved timeout gets 64 sampled simulation steps.
    /// Candidate differences are checked in Icarus and Verilator.
    /// It runs `scripts/rtl_netlist_equiv.py`, which holds the verdicts, so it is
    /// slow, needs a checkout and `python3`, and is a friendly no-op without them.
    #[arg(long)]
    pub netlist_equiv: bool,

    /// How many cycles from reset `--netlist-equiv` proves. The bound is part of
    /// the answer, and the report carries it.
    #[arg(long, default_value_t = 4)]
    pub netlist_equiv_cycles: u32,

    /// Seconds the solver gets for each `--netlist-equiv` question.
    #[arg(long, default_value_t = 30)]
    pub netlist_equiv_limit: u32,

    /// The script `--netlist-equiv` runs.
    #[arg(long, default_value = netlist_equiv::DEFAULT_SCRIPT)]
    pub netlist_equiv_script: PathBuf,

    /// The interpreter that runs `--netlist-equiv-script`.
    #[arg(long, default_value = "python3")]
    pub netlist_equiv_python: String,

    /// Runner availability is shared by the instruments, resume and unit checks in this run.
    #[arg(skip)]
    pub netlist_equiv_absence: OnceCell<Option<String>>,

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
    pub divergence: bool,
}

/// How a gate raises the unit count, since the two shapes are not
/// interchangeable: the Phase 1/2/3 gates specify a **total** corpus size and
/// divide it across however many scenarios their set happens to hold, while
/// every later gate specifies a **per-scenario** floor directly (the
/// `PHASE4-HIERARCHY` lesson — a stale total budget silently weakened the gate
/// when its scenario count grew).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "scope", content = "units", rename_all = "snake_case")]
pub enum UnitFloor {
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
/// severe one was `fail_on_coverage_gap` — `tool_matrix`'s `bail!` is gated on
/// it, so a gate missing from that chain would **run, compute its coverage gaps,
/// ignore them, and exit `0`**. A gate that cannot fail is worse than no gate:
/// its clean exit gets banked as a committed closure digest (decision `0030`)
/// and cited as closure evidence in the live docs. That is the only
/// *false-green* site the decision `0033` audit found anywhere in the repo.
///
/// A gate is now declared **once**, here. [`select_gate`] and
/// [`plan_units`] both read this table, so neither can fall behind it, and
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
pub struct GateSpec {
    /// The CLI flag exactly as clap renders it. Also the source of the
    /// `MatrixReport` field name (`--phase1-gate` ⇒ `phase1_gate`) and of the
    /// mutual-exclusion message, so neither is separately enumerated.
    pub flag: &'static str,
    /// Reads this gate's own `Cli` field. A fn pointer rather than a field
    /// offset so the table stays a plain `static` with no macro.
    pub enabled: fn(&Cli) -> bool,
    /// The scenario set this gate selects.
    pub scenario_set: ScenarioSet,
    /// The unit floor this gate raises the run to.
    pub unit_floor: UnitFloor,
}

pub static GATES: &[GateSpec] = &[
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

/// Look up a gate by the spelling advertised on the CLI.
pub fn gate_for_flag(flag: &str) -> Option<&'static GateSpec> {
    GATES.iter().find(|gate| gate.flag == flag)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunPlan {
    pub modules_per_scenario: usize,
    pub fail_on_coverage_gap: bool,
    pub total_modules: usize,
}

/// A complete matrix plan with the effective units and ordered scenarios.
#[derive(Debug)]
pub struct MatrixPlan {
    pub scenario_set: ScenarioSet,
    pub scenarios: Vec<Scenario>,
    pub run: RunPlan,
}

/// Resolve the CLI's exclusive gate selection from the shared registry.
#[doc(hidden)]
pub fn select_gate(cli: &Cli) -> Result<Option<&'static GateSpec>> {
    let mut enabled = GATES.iter().filter(|gate| (gate.enabled)(cli));
    let selected = enabled.next();
    if enabled.next().is_some() {
        let flags: Vec<&str> = GATES.iter().map(|gate| gate.flag).collect();
        let (last, rest) = flags.split_last().expect("GATES is non-empty");
        bail!("{}, and {last} are mutually exclusive", rest.join(", "));
    }
    Ok(selected)
}

/// Compute the requested matrix using a gate selected from the registry.
pub fn build_plan(
    base_seed: u64,
    requested_units: usize,
    fail_on_coverage_gap: bool,
    gate: Option<&GateSpec>,
) -> Result<MatrixPlan> {
    let scenario_set = gate.map_or(ScenarioSet::Default, |gate| gate.scenario_set);
    let scenarios = build_scenarios(base_seed, scenario_set)?;
    let run = plan_units(requested_units, fail_on_coverage_gap, gate, scenarios.len())?;
    Ok(MatrixPlan {
        scenario_set,
        scenarios,
        run,
    })
}

/// Apply the selected gate's floor and coverage policy to a nonempty scenario set.
pub fn plan_units(
    requested_units: usize,
    fail_on_coverage_gap: bool,
    gate: Option<&GateSpec>,
    scenario_count: usize,
) -> Result<RunPlan> {
    ensure!(
        scenario_count > 0,
        "matrix must contain at least one scenario"
    );
    ensure!(requested_units > 0, "--modules-per-scenario must be >= 1");
    let gate_floor = gate.map_or(1, |gate| match gate.unit_floor {
        UnitFloor::TotalAtLeast(total) => total.div_ceil(scenario_count),
        UnitFloor::PerScenario(per) => per,
    });
    let modules_per_scenario = requested_units.max(gate_floor);
    let total_modules = modules_per_scenario
        .checked_mul(scenario_count)
        .context("matrix total units exceed the supported count")?;
    Ok(RunPlan {
        modules_per_scenario,
        fail_on_coverage_gap: fail_on_coverage_gap || gate.is_some(),
        total_modules,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_rejects_total_unit_overflow() {
        let count = build_plan(0, 1, false, None).unwrap().scenarios.len();
        let largest_valid = usize::MAX / count;
        let plan = build_plan(0, largest_valid, false, None).unwrap();
        assert_eq!(plan.run.total_modules, largest_valid * count);
        let error = build_plan(0, largest_valid + 1, false, None).unwrap_err();
        assert!(error.to_string().contains("total units exceed"), "{error}");
    }
}
