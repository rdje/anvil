//! Scenario recipes shared by the matrix CLI and planner.

use crate::config::{
    ConstructionStrategy, CountRange, FactorizationLevel, HierarchyChildSourceMode, IdentityMode,
    IfChainQualifier, InstanceConnectionStyle, IntegerOutputType, MemoryForm, OutputGenerateForm,
    SvVersion, WidthParameterType, STRUCTURED_EMISSION_MAX_PROB,
    STRUCTURED_EMISSION_MAX_SELECTOR_PROB,
};
use crate::Config;
use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub config: Config,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioSet {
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
    /// Force CasezMux if chains across the three construction strategies and
    /// require the downstream acceptance fact.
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

/// `EMIT-SURFACE-INTERACTION-GATE.3` (decision `0032`) — the number of
/// distinct emit-projections that must co-occur in one accepted module for
/// the **strong** interaction fact: **every non-version-gated surface**.
///
/// **`8 → 9` at `STRUCTURED-EMISSION-EXPANSION-2.1b.5`, on measurement rather than
/// on symmetry.** `.1b.2` added the tenth surface's `emitted_*` boolean and
/// deliberately left it out of `distinct_emit_surfaces`, because enrolling it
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
pub const ALL_EMIT_SURFACES: usize = 9;

/// `EMIT-SURFACE-INTERACTION-GATE.3` — every non-version-gated surface **plus** the
/// version-gated `soft_union` overlay, for the 2023 Verilator-only scenario.
/// `9 → 10` at `STRUCTURED-EMISSION-EXPANSION-2.1b.5`; measured reachable on **2 of
/// 4** modules of that scenario, `max_distinct_emit_surfaces = 10`.
pub const ALL_EMIT_SURFACES_WITH_VERSION_GATED: usize = 10;

pub fn build_scenarios(base_seed: u64, scenario_set: ScenarioSet) -> Result<Vec<Scenario>> {
    let mut scenarios = scenarios_at_seed(0, scenario_set)?;
    for scenario in &mut scenarios {
        scenario.config.seed = base_seed
            .checked_add(scenario.config.seed)
            .with_context(|| {
                format!("base seed exceeds u64 range for scenario {}", scenario.name)
            })?;
    }
    Ok(scenarios)
}

fn scenarios_at_seed(base_seed: u64, scenario_set: ScenarioSet) -> Result<Vec<Scenario>> {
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

pub fn make_scenario(name: &str, description: &str, config: Config) -> Result<Scenario> {
    config.validate().map_err(|err| anyhow::anyhow!("{err}"))?;
    Ok(Scenario {
        name: name.to_string(),
        description: description.to_string(),
        config,
    })
}

pub fn relaxed_default_config(strategy: ConstructionStrategy, seed: u64) -> Config {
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

pub fn share_heavy_comb_only_config(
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

pub fn with_hierarchy_wrapper(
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

pub fn with_recursive_hierarchy_profile(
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

pub fn memory_form_cases() -> impl Iterator<Item = (ConstructionStrategy, MemoryForm, &'static str)>
{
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

pub struct EmissionCountCase<Counts = (usize, usize)> {
    pub name: &'static str,
    pub description: &'static str,
    pub config: Config,
    /// Expected counts in the first artifact.
    pub counts: Counts,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct DataTypeCounts {
    pub fsm_enums: usize,
    pub case_enums: usize,
    pub bit_outputs: usize,
    pub integer_outputs: BTreeMap<String, usize>,
    pub direct_arrays: usize,
    pub output_unions: usize,
}

pub fn data_type_cases(seed: u64) -> Vec<EmissionCountCase<DataTypeCounts>> {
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
pub struct SystemFunctionCounts {
    pub bits: usize,
    pub clog2: usize,
    pub countones: usize,
    pub onehot: usize,
    pub onehot0: usize,
}

pub fn system_function_cases(seed: u64) -> Vec<EmissionCountCase<SystemFunctionCounts>> {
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
pub struct PreprocessorCounts {
    pub macro_invocations: usize,
    pub macro_scopes: usize,
    pub inline_headers: usize,
    pub include_directives: usize,
    pub keep_attributes: usize,
    pub module_preambles: usize,
    pub module_footers: usize,
}

pub fn preprocessor_cases(seed: u64) -> [EmissionCountCase<PreprocessorCounts>; 3] {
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
pub struct ParameterPackageCounts {
    pub parameter_types: BTreeMap<String, usize>,
    pub unbased_selectors: BTreeMap<String, usize>,
    pub power_width_packages: usize,
    pub qualified_power_widths: usize,
}

pub fn parameter_package_cases(seed: u64) -> Vec<EmissionCountCase<ParameterPackageCounts>> {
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
pub struct IfQualifierCounts {
    pub plain_chains: usize,
    pub casez_chains: usize,
    pub qualifiers: BTreeMap<String, usize>,
}

pub fn if_qualifier_cases(seed: u64) -> Vec<EmissionCountCase<IfQualifierCounts>> {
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
    let casez = Config {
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
        description: "Unqualified casez-decoded chains accepted by Icarus and the synthesis tools",
        config: casez.clone(),
        counts: IfQualifierCounts {
            casez_chains: 4,
            ..IfQualifierCounts::default()
        },
    }];
    for (qualifier, label, plain_name, casez_name) in [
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
        for (name, config, plain_chains, casez_chains) in [
            (plain_name, plain.clone(), 1, 0),
            (casez_name, casez.clone(), 0, 4),
        ] {
            cases.push(EmissionCountCase {
                name,
                description: "Qualified procedural chains accepted by Verilator and Yosys; Icarus skips unsupported syntax",
                config: Config { if_chain_qualifier: qualifier, ..config },
                counts: IfQualifierCounts {
                    plain_chains,
                    casez_chains,
                    qualifiers: BTreeMap::from([(label.to_owned(), plain_chains + casez_chains)]),
                },
            });
        }
    }
    cases
}

pub fn instance_array_cases(seed: u64) -> [EmissionCountCase; 4] {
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

pub fn gate_primitive_cases(seed: u64) -> [EmissionCountCase; 3] {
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

pub fn no_port_module_cases(seed: u64) -> [EmissionCountCase; 4] {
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

pub fn defparam_cases(seed: u64) -> [EmissionCountCase; 4] {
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

pub const HIERARCHY_SYNTAX_SPLIT_CASE: &str = "hierarchy_syntax_case_split";
pub const HIERARCHY_SYNTAX_GROUPED_CASE: &str = "hierarchy_syntax_case_grouped";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HierarchySyntaxCounts {
    pub output_ifs: usize,
    pub output_cases: usize,
    pub inline_genvars: usize,
    pub bare_constructs: usize,
    pub non_ansi_headers: usize,
    pub named_overrides: usize,
    pub positional_overrides: usize,
    pub implicit_connections: usize,
    pub wildcard_connections: usize,
    pub positional_connections: usize,
    pub open_positional_connections: usize,
}

pub fn hierarchy_syntax_cases(seed: u64) -> [EmissionCountCase<HierarchySyntaxCounts>; 9] {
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

/// Generate a CasezMux projection scenario per construction strategy.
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
                "{strategy_label} strategy, node-id + e-graph, comb-only DUT with native casez decoders and procedural if chains."
            ),
            casez_mux_if_focus_config(strategy, seed),
        )?);
    }

    Ok(scenarios)
}

/// Force projection on dynamic CasezMux gates in a combinational DUT.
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

/// `CAPABILITY-BREADTH-EXPANSION.4b.2b` — which case qualifier a scenario forces.
/// A gate scenario turns on exactly one, because the annotation pass rolls
/// `unique` first and **skips** the `priority` roll on a hit: with both at `1.0`
/// `priority` would have a fire rate of `0/0` and light nothing (decision `0044`,
/// resolved at `.4a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateCaseQualifier {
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
pub enum GateSelectorKind {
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
/// Tool plans are per qualifier (see `scenario_emits_unique_case_qualifier`).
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
/// targeted kind is biased and every earlier-rolling selector knob is
/// forced to zero. The unique CasezMux cases leave more room for non-Z
/// selector operators, since a nested CasezMux can pass Z through.
///
/// The chain projections stay at their `0.0` default here: a chain-projected gate
/// emits no `case` keyword, so leaving them live would shrink the candidate pool
/// for no gain. The co-occurrence scenario turns them on deliberately, which is a
/// different question ([`case_qualifier_co_occurrence_config`]).
pub fn case_qualifier_focus_config(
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
    let mut config = Config {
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
    };
    if matches!(
        (qualifier, selector),
        (GateCaseQualifier::Unique, GateSelectorKind::CasezMux)
    ) {
        config.casez_mux_prob = 0.6;
        // The sequential anchor needs one more level to retain a
        // dynamic selector after bounded cleanup folds sliced cones.
        config.max_depth = if strategy == ConstructionStrategy::Sequential {
            5
        } else {
            4
        };
    }
    config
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
pub fn case_qualifier_co_occurrence_config(seed: u64) -> Config {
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
pub fn sv_version_year_slug(version: SvVersion) -> &'static str {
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
fn construction_strategy_name(strategy: ConstructionStrategy) -> &'static str {
    match strategy {
        ConstructionStrategy::Sequential => "Sequential",
        ConstructionStrategy::Shuffled => "Shuffled",
        ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst => "Interleaved",
    }
}

pub fn strategy_slug(strategy: ConstructionStrategy) -> &'static str {
    match strategy {
        ConstructionStrategy::Sequential => "seq",
        ConstructionStrategy::Shuffled => "shuf",
        ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst => "int",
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

pub fn factorization_level_slug(level: FactorizationLevel) -> &'static str {
    factorization_level_name(level)
}

pub fn share_prob_label(share_prob: f64) -> String {
    format!("{share_prob:.1}")
}

fn share_prob_slug(share_prob: f64) -> String {
    share_prob_label(share_prob).replace('.', "p")
}

pub fn scenario_set_slug(scenario_set: ScenarioSet) -> &'static str {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix_plan::GATES;

    #[test]
    fn shifting_recipes_preserves_existing_configs_at_ordinary_seeds() {
        for gate in GATES {
            for base_seed in [0, 7, 42] {
                let expected = scenarios_at_seed(base_seed, gate.scenario_set).unwrap();
                let actual = build_scenarios(base_seed, gate.scenario_set).unwrap();
                assert_eq!(
                    serde_json::to_value(actual).unwrap(),
                    serde_json::to_value(expected).unwrap(),
                    "{} at seed {base_seed}",
                    gate.flag,
                );
            }
        }
    }

    #[test]
    fn scenario_seed_range_accepts_last_valid_start_and_rejects_overflow() {
        let set = ScenarioSet::Default;
        let max_offset = build_scenarios(0, set)
            .unwrap()
            .into_iter()
            .map(|scenario| scenario.config.seed)
            .max()
            .unwrap();
        let last_valid = u64::MAX - max_offset;
        let scenarios = build_scenarios(last_valid, set).unwrap();
        assert!(scenarios
            .iter()
            .any(|scenario| scenario.config.seed == u64::MAX));
        let error = build_scenarios(last_valid + 1, set).unwrap_err();
        assert!(
            error.to_string().contains("seed exceeds u64 range"),
            "{error}"
        );
    }
}
