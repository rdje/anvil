//! Generator entry points. See `book/src/algorithm.md`.

pub mod cone;
pub mod hierarchy;
#[cfg(test)]
mod invariant_tests;
pub mod module;
/// `MULTI-CLOCK-CDC.3a` / `SIGNOFF-SURFACE-EXPANSION.1` —
/// synchronizer construction primitive for cross-clock-domain
/// signals. Per `MULTI-CLOCK-CDC.1`'s design + the rules-first
/// generation doctrine (`feedback_rules_first_generation.md`), the
/// synchronizer is constructed in place when the generator makes a
/// domain-crossing decision; never via a post-pass filter. The
/// default chain is 2 stages; `Config::cdc_synchronizer_stages >= 3`
/// opts into the N-flop variant.
pub mod multi_clock;
pub mod pool;

use crate::config::{Config, FactorizationLevel, IdentityMode};
use crate::ir::{Design, KnobId, Module, ModuleInterfaceProfile};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

fn generated_clock_name(falling_edge: bool) -> &'static str {
    if falling_edge {
        "clk_n"
    } else {
        "clk"
    }
}

fn generated_reset_name(active_high: bool) -> &'static str {
    if active_high {
        "rst"
    } else {
        "rst_n"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GeneratorCheckpoint {
    pub next_module_index: u64,
    pub stream: u64,
    pub word_pos_lo: u64,
    pub word_pos_hi: u64,
}

impl GeneratorCheckpoint {
    #[inline]
    fn from_word_pos(word_pos: u128, stream: u64, next_module_index: u64) -> Self {
        Self {
            next_module_index,
            stream,
            word_pos_lo: word_pos as u64,
            word_pos_hi: (word_pos >> 64) as u64,
        }
    }

    #[inline]
    fn word_pos(&self) -> u128 {
        (u128::from(self.word_pos_hi) << 64) | u128::from(self.word_pos_lo)
    }
}

pub struct Generator {
    pub(crate) rng: ChaCha8Rng,
    pub(crate) cfg: Config,
    next_module_index: u64,
    pub(crate) active_flop_knob: KnobId,
    /// Scratch counters for knob rolls made *before* the module they describe
    /// exists (`COVERAGE-STEERED-GENERATION.4b.1`). Drained into that module
    /// by [`Generator::drain_pending_rolls`]. Empty on the default path.
    pending_knob_rolls: crate::ir::KnobRollCounters,
    #[cfg(test)]
    checked_ir_boundaries: Option<std::collections::BTreeMap<&'static str, usize>>,
}

impl Generator {
    pub fn new(cfg: Config) -> Self {
        let rng = ChaCha8Rng::seed_from_u64(cfg.seed);
        Self {
            rng,
            cfg,
            next_module_index: 0,
            active_flop_knob: KnobId::FlopProb,
            pending_knob_rolls: crate::ir::KnobRollCounters::default(),
            #[cfg(test)]
            checked_ir_boundaries: None,
        }
    }

    /// Roll one construction-time knob against `m`, applying this
    /// generator's coverage-steering prior and recording the attempt +
    /// outcome. **The one generator-side entry point for a knob roll**
    /// (`COVERAGE-STEERED-GENERATION.3b`, decision `0034`).
    ///
    /// A shim over the crate's single primitive,
    /// [`crate::ir::knob_roll::roll_knob_into`], which owns both the prior
    /// and the telemetry write. It lives on `Generator` — not privately in
    /// `gen::cone` as it did before `.3b` — because that privacy is what
    /// pushed `gen::hierarchy` into forking seven unsteered copies of the
    /// same roll, leaving `--steer hierarchy=<weight>` a silent no-op for two
    /// months. Every generator module reaches the same roll from here.
    pub(crate) fn roll_knob(&mut self, m: &mut Module, knob: KnobId, prob: f64) -> bool {
        crate::ir::knob_roll::roll_knob_into(
            &mut m.knob_rolls,
            &self.cfg.steering,
            &mut self.rng,
            knob,
            prob,
        )
    }

    /// Roll a knob whose decision is made **before the module it describes
    /// exists** (`COVERAGE-STEERED-GENERATION.4b.1`, decision `0035`).
    ///
    /// `width_parameterization_prob`, `memory_prob` and `fsm_prob` each choose
    /// *which builder to call*, and each builder returns a different `Module` —
    /// so there is nothing to record into at the moment of the roll. The
    /// outcome goes into a scratch counter here and is moved into the finished
    /// module by [`Generator::drain_pending_rolls`].
    ///
    /// Splitting roll-from-record at the *call site* is exactly what decision
    /// `0034` forbids, so the split lives inside the guarded module instead:
    /// `pending_knob_rolls` can only be filled by the one primitive, and only
    /// `ir::knob_roll::KnobRollCounters::absorb` can move it.
    pub(crate) fn roll_knob_pending(&mut self, knob: KnobId, prob: f64) -> bool {
        crate::ir::knob_roll::roll_knob_into(
            &mut self.pending_knob_rolls,
            &self.cfg.steering,
            &mut self.rng,
            knob,
            prob,
        )
    }

    /// Move any [`roll_knob_pending`](Generator::roll_knob_pending) outcomes
    /// into the module they described. A no-op when nothing is pending, which
    /// is the default path (every motif knob defaults to `0.0`, and the
    /// `> 0.0` guards mean no roll happens at all).
    pub(crate) fn drain_pending_rolls(&mut self, m: &mut Module) {
        if !self.pending_knob_rolls.is_empty() {
            m.knob_rolls.absorb(&mut self.pending_knob_rolls);
        }
    }

    pub fn generate_module(&mut self) -> Module {
        self.generate_module_with_clock_promotion(true)
    }

    fn generate_module_with_clock_promotion(&mut self, promote_clocks: bool) -> Module {
        let idx = self.reserve_module_index();
        let mut m = module::generate_leaf_module(self, idx);
        // `MULTI-CLOCK-CDC.3b.2` — the single-module path
        // (`tool_matrix`'s per-scenario flow) also needs the
        // multi-clock promotion pass. `generate_design` applies
        // it after dedup + the parameterization / aggregate
        // passes; here we apply it inline since the single-module
        // flow has no design-level passes to interleave with.
        // Default `multi_clock_prob = 0.0` ⇒ skip ⇒ byte-identical.
        if promote_clocks {
            self.maybe_promote_clock_domains(&mut m);
        }
        // `PHASE-5B-AGGREGATES.3` — THE PACKED-AGGREGATE PROJECTION IN THE
        // SINGLE-MODULE LANE, which it never reached before.
        //
        // The roll existed only in `generate_design`, so `--aggregate-prob 1.0`
        // was INERT for a non-hierarchical run: measured at
        // `CAPABILITY-BREADTH-EXPANSION.5a` over seeds 1..12, **0 of 12** emitted
        // a `struct packed` and **0 of 12** even recorded a roll ATTEMPT in the
        // `--introspect` coverage readout — exit 0, no diagnostic. The same knob
        // with hierarchy on fired in 10 of 12. `book/src/knobs.md` documents the
        // knob as the per-module probability that a finalized **non-instantiated**
        // module's ports are folded, and a single-module run is exactly that case,
        // so the documentation and the code disagreed rather than the scope being
        // narrow.
        //
        // `.2.1`'s scaffold scoping is PRESERVED, not bypassed: the design-lane
        // call site skips modules some other module instantiates, because a
        // projected child changes its port surface while the parent-side
        // connection still uses the flat names. A module generated here has no
        // instantiator BY CONSTRUCTION, so that guard has nothing to exclude —
        // and the pass's other two guards (idempotence, and skipping Phase 5
        // parameterized modules) live INSIDE `annotate_aggregate_with_kind`, so
        // this lane inherits them rather than restating them.
        //
        // Ordered before `soft_union` to match `generate_design`'s pass order.
        // Default `aggregate_prob = 0.0` ⇒ no roll ⇒ byte-identical stream +
        // output, so `tests/snapshots.rs` is untouched.
        if self.cfg.aggregate_prob > 0.0 {
            let p = self.cfg.aggregate_prob;
            let array_p = self.cfg.aggregate_array_prob;
            if self.roll_knob(&mut m, KnobId::AggregateProb, p) {
                let prefer_array =
                    array_p > 0.0 && self.roll_knob(&mut m, KnobId::AggregateArrayProb, array_p);
                crate::ir::aggregate::annotate_aggregate_with_kind(&mut m, prefer_array);
            }
            #[cfg(test)]
            self.check_module_ir("module aggregate ports", &m);
        }
        // `SV-VERSION-TARGETING.3b.2` — opt-in: mark proper low-bits `Slice`
        // gates for the IEEE-1800-2023 `union soft` overlay (the emitter only
        // realizes it when the target also permits 2023). Default
        // `soft_union_slice_prob = 0.0` ⇒ no roll ⇒ byte-identical stream +
        // output. Mirrors the `aggregate_prob` call-site roll.
        if self.cfg.soft_union_slice_prob > 0.0 {
            let p = self.cfg.soft_union_slice_prob;
            crate::ir::soft_union::annotate_soft_union_slices(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module union soft", &m);
        }
        // `STRUCTURED-EMISSION-EXPANSION.2b.1` — opt-in combinational
        // `function automatic` emit-projection marker (decision `0012`).
        // Runs AFTER soft_union so the `union soft` marks are visible and
        // excluded (the two emit-projections are mutually exclusive on a
        // gate). Default `function_emit_prob = 0.0` ⇒ no roll ⇒
        // byte-identical stream + output. Mirrors the soft_union call-site
        // roll.
        if self.cfg.function_emit_prob > 0.0 {
            let p = self.cfg.function_emit_prob;
            crate::ir::function_emit::annotate_function_emit_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module function emission", &m);
        }
        // `STRUCTURED-EMISSION-EXPANSION.4b` — opt-in `generate for` loop
        // emit-projection marker for `{N{x}}` 1-bit-lane replications
        // (decision `0013`). Runs AFTER function_emit so an already
        // function-emit-marked replication is excluded (the two
        // emit-projections are mutually exclusive on a gate). Default
        // `generate_loop_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical stream
        // + output. Mirrors the function_emit call-site roll.
        if self.cfg.generate_loop_emit_prob > 0.0 {
            let p = self.cfg.generate_loop_emit_prob;
            crate::ir::generate_loop::annotate_generate_loop_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module generate loop", &m);
        }
        // `STRUCTURED-EMISSION-EXPANSION.6b.1` — opt-in combinational
        // `task automatic` emit-projection marker (decision `0014`). Runs
        // AFTER function_emit and generate_loop so an already-marked gate is
        // excluded (the emit-projections are mutually exclusive on a gate).
        // Default `task_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical stream +
        // output. Mirrors the generate_loop call-site roll.
        if self.cfg.task_emit_prob > 0.0 {
            let p = self.cfg.task_emit_prob;
            crate::ir::task_emit::annotate_task_emit_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module task emission", &m);
        }
        // `STRUCTURED-EMISSION-EXPANSION.12b` — opt-in multi-output combinational
        // `task automatic` emit-projection marker (decision `0025`). Runs AFTER
        // the four single-gate projections (so their marks are excluded) and
        // BEFORE cone_function (which excludes these members). Default
        // `multi_output_task_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical stream +
        // output. Mirrors the task_emit call-site roll.
        if self.cfg.multi_output_task_emit_prob > 0.0 {
            let p = self.cfg.multi_output_task_emit_prob;
            crate::ir::multi_output_task_emit::annotate_multi_output_task_groups(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module multi-output task", &m);
        }
        // `STRUCTURED-EMISSION-EXPANSION.10b` — opt-in multi-gate-cone
        // `function automatic` emit-projection marker (decision `0016`). Runs
        // AFTER task_emit, so every mark made before it is visible and excluded
        // (a sibling-marked gate is never a cone root or absorbed interior).
        // It is not the last projection and has not been since the seventh
        // surface landed — the later passes exclude ITS marks, which is what
        // keeps the projections mutually exclusive in both directions.
        // Default `cone_function_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical
        // stream + output. Mirrors the task_emit call-site roll.
        if self.cfg.cone_function_emit_prob > 0.0 {
            let p = self.cfg.cone_function_emit_prob;
            crate::ir::cone_function_emit::annotate_cone_function_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module cone function", &m);
        }
        // `STRUCTURED-EMISSION-EXPANSION.15b` — opt-in procedural `always_comb`
        // `if`/`else` emit-projection marker for 2:1 `Mux` gates (decision
        // `0027`). Runs AFTER cone_function, so every mark made before it is
        // visible and excluded; the passes after it exclude its marks in turn,
        // which is what makes the projections mutually exclusive on a gate.
        // Default `mux_if_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical
        // stream + output. Mirrors the cone_function call-site roll.
        if self.cfg.mux_if_emit_prob > 0.0 {
            let p = self.cfg.mux_if_emit_prob;
            crate::ir::mux_if_emit::annotate_mux_if_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module mux if", &m);
        }

        // `STRUCTURED-EMISSION-EXPANSION.17b` — mark dynamic-selector `CaseMux`
        // gates for the procedural `always_comb` `if`/`else if` priority-chain
        // projection (decision `0028`). Runs AFTER mux_if, so every mark made
        // before it is visible and excluded; the passes after it exclude its
        // marks in turn, which is what makes the projections mutually exclusive
        // on a gate. Default `case_mux_if_emit_prob = 0.0` ⇒ no roll ⇒
        // byte-identical stream + output. Mirrors the mux_if call-site roll.
        if self.cfg.case_mux_if_emit_prob > 0.0 {
            let p = self.cfg.case_mux_if_emit_prob;
            crate::ir::case_mux_if_emit::annotate_case_mux_if_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module case mux if", &m);
        }

        // `STRUCTURED-EMISSION-EXPANSION.19b` — mark dynamic-selector `CasezMux`
        // gates for the procedural `always_comb` `if`/`else if` **masked**
        // priority-chain projection (decision `0029`). Runs AFTER case_mux_if,
        // so every mark made before it is visible and excluded; nested_generate_loop
        // runs after it and excludes its marks, which is what makes the
        // projections mutually exclusive on a gate. Default
        // `casez_mux_if_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical stream +
        // output. Mirrors the case_mux_if call-site roll.
        if self.cfg.casez_mux_if_emit_prob > 0.0 {
            let p = self.cfg.casez_mux_if_emit_prob;
            crate::ir::casez_mux_if_emit::annotate_casez_mux_if_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module casez mux if", &m);
        }

        // `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — mark `{K{x}}` replication
        // gates with a COMPOSITE count for the TWO-LEVEL `generate for`
        // projection (the tenth surface, decision `0105`). Runs LAST of the ten
        // projections, so every sibling mark is visible and excluded — and here,
        // unlike the ninth surface's, that exclusion is NON-VACUOUS and one arm
        // of it is load-bearing: this surface's candidates are exactly
        // `generate_loop`'s intersected with "composite K", so only the ordering
        // keeps a gate from being claimed twice. Default
        // `nested_generate_loop_emit_prob = 0.0` ⇒ no roll ⇒ byte-identical
        // stream + output. Mirrors the generate_loop call-site roll.
        if self.cfg.nested_generate_loop_emit_prob > 0.0 {
            let p = self.cfg.nested_generate_loop_emit_prob;
            crate::ir::nested_generate_loop::annotate_nested_generate_loop_gates(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module nested generate loop", &m);
        }

        // `CAPABILITY-BREADTH-EXPANSION.4b.1` — mark dynamic-selector
        // `CaseMux`/`CasezMux` gates with an IEEE 1800-2017 §12.5.3 `unique` /
        // `priority` **case qualifier** (decision `0044`). Runs LAST, and here
        // the ordering is load-bearing rather than conventional: this pass
        // excludes gates the eighth and ninth surfaces already claimed, and a
        // claimed gate renders as an `if`/`else if` chain with no `case`
        // keyword to prefix — the lane's first NON-VACUOUS exclusion, so both
        // chain sets must already be populated. Not a tenth projection: a
        // qualifier decorates the statement the emitter writes anyway.
        // Both knobs default `0.0` ⇒ no roll ⇒ byte-identical stream + output.
        if self.cfg.unique_case_prob > 0.0 || self.cfg.priority_case_prob > 0.0 {
            let (u, p) = (self.cfg.unique_case_prob, self.cfg.priority_case_prob);
            crate::ir::case_qualifier::annotate_case_qualifiers(
                &mut m,
                &self.cfg.steering,
                &mut self.rng,
                u,
                p,
            );
            #[cfg(test)]
            self.check_module_ir("module case qualifiers", &m);
        }
        m
    }

    pub fn generate_module_with_interface_profile(
        &mut self,
        interface_profile: Option<&ModuleInterfaceProfile>,
    ) -> Module {
        self.generate_profiled_module(interface_profile, true)
    }

    fn generate_profiled_module(
        &mut self,
        interface_profile: Option<&ModuleInterfaceProfile>,
        promote_clocks: bool,
    ) -> Module {
        let idx = self.reserve_module_index();
        let mut m =
            module::generate_leaf_module_with_interface_profile(self, idx, interface_profile);
        if promote_clocks {
            self.maybe_promote_clock_domains(&mut m);
        }
        m
    }

    fn maybe_promote_clock_domains(&mut self, module: &mut Module) {
        let probability = self.cfg.multi_clock_prob;
        if probability > 0.0 && self.roll_knob(module, KnobId::MultiClockProb, probability) {
            let _ = multi_clock::promote_to_multi_clock_with_stages(
                module,
                self.cfg.cdc_synchronizer_stages,
            );
            #[cfg(test)]
            self.check_module_ir("module clock domains", module);
        }
    }

    pub(crate) fn reserve_module_index(&mut self) -> u64 {
        let idx = self.next_module_index;
        self.next_module_index += 1;
        idx
    }

    pub(crate) fn module_name(&self, index: u64) -> String {
        format!("mod_{}_{:04}", self.cfg.seed, index)
    }

    pub fn checkpoint(&self) -> GeneratorCheckpoint {
        GeneratorCheckpoint::from_word_pos(
            self.rng.get_word_pos(),
            self.rng.get_stream(),
            self.next_module_index,
        )
    }

    pub fn restore_checkpoint(&mut self, checkpoint: &GeneratorCheckpoint) {
        self.rng = ChaCha8Rng::seed_from_u64(self.cfg.seed);
        self.rng.set_stream(checkpoint.stream);
        self.rng.set_word_pos(checkpoint.word_pos());
        self.next_module_index = checkpoint.next_module_index;
    }

    pub fn generate_design(&mut self) -> Design {
        let mut design = if self.cfg.effective_hierarchy_depth_range().is_none() {
            let m = self.generate_module();
            let name = m.name.clone();
            Design {
                top: name,
                modules: vec![m],
            }
        } else {
            hierarchy::generate_design(self)
        };
        #[cfg(test)]
        self.check_design_ir("design hierarchy bindings", &design);
        if self.cfg.hierarchy_module_dedup {
            crate::ir::dedup::dedup_modules(&mut design);
            #[cfg(test)]
            self.check_design_ir("design structural deduplication", &design);
        }
        if self.cfg.hierarchy_semantic_module_dedup
            && self.cfg.identity_mode == IdentityMode::NodeId
            && self.cfg.effective_factorization_level() >= FactorizationLevel::EGraph
        {
            crate::ir::dedup::dedup_semantic_modules(&mut design);
            #[cfg(test)]
            self.check_design_ir("design semantic deduplication", &design);
        }
        // `IDENTITY-DEEPENING.3b.2b.1` — opt-in bounded whole-leaf-module
        // sequential-equivalence dedup (decision `0008`). The sequential
        // generalization of the combinational pass above; runs after it, gated
        // identically (node-id / e-graph). Default-off (`default = false`) ⇒
        // every existing design byte-identical.
        if self.cfg.hierarchy_sequential_module_dedup
            && self.cfg.identity_mode == IdentityMode::NodeId
            && self.cfg.effective_factorization_level() >= FactorizationLevel::EGraph
        {
            crate::ir::dedup::dedup_sequential_modules(&mut design);
            #[cfg(test)]
            self.check_design_ir("design sequential deduplication", &design);
        }
        // Phase 5: opt-in post-construction width-parameterization
        // annotation. The opt-in *decision* is taken once at
        // construction time by the rules-first
        // `build_parameterizable_leaf` lane (no RNG draw here, so no
        // double-roll). Default-off (prob 0.0) skips the pass entirely
        // → every module byte-identical. Runs after dedup so it
        // annotates surviving modules; the idempotent guard skips
        // modules the constructor lane already annotated, and
        // organically-generated modules are ~never width-generic so
        // they are left untouched.
        if self.cfg.width_parameterization_prob > 0.0 {
            for module in &mut design.modules {
                crate::ir::param::annotate_parameterized(module, &self.cfg);
            }
            #[cfg(test)]
            self.check_design_ir("design parameter widths", &design);
        }
        // Phase 5b: opt-in post-construction packed-aggregate emitter
        // projection (`PHASE-5B-AGGREGATES.2.1`). The per-module
        // *decision* is rolled here via the seeded generator RNG
        // (reproducible; never `thread_rng`) so `0 < p < 1` is a real
        // Bernoulli choice; `annotate_aggregate` itself is non-rolling.
        // Runs after dedup + the param pass; the pass skips
        // parameterized modules (`.2.1` scoping) and modules with no
        // eligible same-direction data-port group. Default-off (prob
        // 0.0) skips entirely → every module byte-identical.
        // `MULTI-CLOCK-CDC.3b` — opt-in post-construction
        // multi-clock promotion pass. Per `.1`'s design + the
        // rules-first-generation doctrine
        // (`feedback_rules_first_generation.md`), the
        // synchronizer is constructed in place by
        // `multi_clock::promote_to_multi_clock` (which calls the
        // `.3a` primitive); there is no post-pass filter.
        // Default-off (`multi_clock_prob == 0.0`) skips entirely
        // ⇒ every module byte-identical to pre-`.3b` ANVIL —
        // verified by the load-bearing book/snapshot/lib tests.
        // The per-module Bernoulli roll uses the seeded
        // generator RNG (reproducible; never `thread_rng`),
        // mirroring the `aggregate_prob` pattern below.
        // `PHASE-4-HIERARCHY.4` — the set of modules some other module
        // instantiates. Hoisted here because BOTH post-construction passes
        // below need it and for the same reason; two copies of one walk is
        // what `feedback_full_factorization` forbids.
        let instantiated: std::collections::BTreeSet<String> = design
            .modules
            .iter()
            .flat_map(|m| m.instances.iter().map(|i| i.module.clone()))
            .collect();
        if self.cfg.multi_clock_prob > 0.0 {
            for module in &mut design.modules {
                // `PHASE-4-HIERARCHY.4` — SKIP AN INSTANTIATED CHILD, exactly
                // as the aggregate pass below does and for the identical
                // reason. `promote_to_multi_clock_with_stages` APPENDS two
                // input ports (`clk_b` / `rst_n_b`) at `max(port id) + 1`;
                // the parent must bind those ports. The hierarchy planner
                // binds one shared clock and reset for each child and has
                // already fixed its instance lists by this point.
                //
                // MEASURED at `CAPABILITY-BREADTH-EXPANSION.5c`: 1 of 96 seeds
                // (1.0 %) of the campaign's `all-live` profile, which is the
                // first configuration to run hierarchy TOGETHER WITH this pass.
                // The same seed PANICS rather than erroring through
                // `anvil hunt`, because `generate_dut_artifact` emits without
                // validating -- a separate defect owned by
                // `SIGNOFF-AUTOMATION-EXPANSION.4`.
                //
                // THE GUARD PRECEDES THE ROLL, which is deliberate and follows
                // the aggregate pass: rolling first and skipping after would
                // record a fire that emits nothing -- the telemetry-vs-reality
                // divergence `CAPABILITY-BREADTH-EXPANSION.4a` rejected. The
                // cost is stated rather than hidden: multi-clock no longer
                // fires on hierarchy children, only on the never-instantiated
                // top and in the single-module lane (which `generate_module`
                // owns and where every repo-owned multi-clock gate runs).
                if instantiated.contains(&module.name) {
                    continue;
                }
                self.maybe_promote_clock_domains(module);
            }
            #[cfg(test)]
            self.check_design_ir("design clock domains", &design);
        }
        if self.cfg.aggregate_prob > 0.0 {
            let p = self.cfg.aggregate_prob;
            // AGGREGATE-ARRAY-PACKING.3: a second, conditional seeded
            // roll selects a packed *array* over a packed `struct` when
            // the projected group is uniform-width. Guarded by `> 0.0`
            // so the default (`aggregate_array_prob == 0.0`) draws
            // nothing extra from the RNG ⇒ byte-identical stream + output.
            let array_p = self.cfg.aggregate_array_prob;
            // `.2.1` scaffold scoping: only project modules that are
            // **not instantiated** by any other module. A projected
            // child would change its emitted port surface while the
            // parent-side instance connection still uses the flat port
            // names; rewriting parent-side aggregate connections is
            // deferred to a later `.2.x` sub-slice. Single-module
            // designs and the (never-instantiated) top are eligible;
            // hierarchy children are left flat. Soundness-scoped in
            // the same spirit as Phase 5's planned-child loop.
            // `PHASE-4-HIERARCHY.4` reuses the hoisted `instantiated` set above
            // rather than recomputing this identical walk.
            for module in &mut design.modules {
                if instantiated.contains(&module.name) {
                    // Legacy library modules can acquire a layout before their
                    // eventual role is known. Keep their planned flat binding.
                    module.aggregate_layout = None;
                    continue;
                }
                if self.roll_knob(module, KnobId::AggregateProb, p) {
                    let prefer_array = array_p > 0.0
                        && self.roll_knob(module, KnobId::AggregateArrayProb, array_p);
                    crate::ir::aggregate::annotate_aggregate_with_kind(module, prefer_array);
                }
            }
            #[cfg(test)]
            self.check_design_ir("design aggregate ports", &design);
        }
        // `SV-VERSION-TARGETING.3b.2` — opt-in `union soft` low-bits-`Slice`
        // overlay marker (design path), mirroring the single-module roll in
        // `generate_module`. Default `soft_union_slice_prob = 0.0` ⇒ no roll ⇒
        // every module byte-identical. The emitter only realizes the overlay
        // when the target permits 2023; below 2023 a marked gate down-gates to
        // the plain slice.
        if self.cfg.soft_union_slice_prob > 0.0 {
            let p = self.cfg.soft_union_slice_prob;
            for module in &mut design.modules {
                crate::ir::soft_union::annotate_soft_union_slices(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design union soft", &design);
        }
        // `STRUCTURED-EMISSION-EXPANSION.2b.1` — opt-in combinational
        // `function automatic` emit-projection marker (design path),
        // mirroring the single-module roll in `generate_module`. Runs AFTER
        // soft_union so the `union soft` marks are excluded. Default
        // `function_emit_prob = 0.0` ⇒ no roll ⇒ every module
        // byte-identical.
        if self.cfg.function_emit_prob > 0.0 {
            let p = self.cfg.function_emit_prob;
            for module in &mut design.modules {
                crate::ir::function_emit::annotate_function_emit_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design function emission", &design);
        }
        // `STRUCTURED-EMISSION-EXPANSION.4b` — opt-in `generate for` loop
        // emit-projection marker (design path), mirroring the single-module
        // roll in `generate_module`. Runs AFTER function_emit so an already
        // function-emit-marked replication is excluded. Default
        // `generate_loop_emit_prob = 0.0` ⇒ no roll ⇒ every module
        // byte-identical.
        if self.cfg.generate_loop_emit_prob > 0.0 {
            let p = self.cfg.generate_loop_emit_prob;
            for module in &mut design.modules {
                crate::ir::generate_loop::annotate_generate_loop_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design generate loop", &design);
        }
        // `STRUCTURED-EMISSION-EXPANSION.6b.1` — opt-in combinational
        // `task automatic` emit-projection marker (design path), mirroring the
        // single-module roll in `generate_module`. Runs AFTER function_emit
        // and generate_loop so an already-marked gate is excluded. Default
        // `task_emit_prob = 0.0` ⇒ no roll ⇒ every module byte-identical.
        if self.cfg.task_emit_prob > 0.0 {
            let p = self.cfg.task_emit_prob;
            for module in &mut design.modules {
                crate::ir::task_emit::annotate_task_emit_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design task emission", &design);
        }
        // `STRUCTURED-EMISSION-EXPANSION.12b` — opt-in multi-output combinational
        // `task automatic` emit-projection marker (design path), mirroring the
        // single-module roll in `generate_module`. Runs after the four single-gate
        // projections and before cone_function. Default
        // `multi_output_task_emit_prob = 0.0` ⇒ no roll ⇒ every module
        // byte-identical.
        if self.cfg.multi_output_task_emit_prob > 0.0 {
            let p = self.cfg.multi_output_task_emit_prob;
            for module in &mut design.modules {
                crate::ir::multi_output_task_emit::annotate_multi_output_task_groups(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design multi-output task", &design);
        }
        // `STRUCTURED-EMISSION-EXPANSION.10b` — opt-in multi-gate-cone
        // `function automatic` emit-projection marker (design path), mirroring
        // the single-module roll in `generate_module`. Runs AFTER task_emit, so
        // every mark made before it is visible and excluded. Default
        // `cone_function_emit_prob = 0.0` ⇒ no roll ⇒ every module
        // byte-identical.
        if self.cfg.cone_function_emit_prob > 0.0 {
            let p = self.cfg.cone_function_emit_prob;
            for module in &mut design.modules {
                crate::ir::cone_function_emit::annotate_cone_function_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design cone function", &design);
        }
        // `STRUCTURED-EMISSION-EXPANSION.15b` — the design-path mirror of the
        // single-module roll in `generate_module`. Runs AFTER cone_function, so
        // every mark made before it is visible and excluded. Default
        // `mux_if_emit_prob = 0.0` ⇒ no
        // roll ⇒ every module byte-identical.
        if self.cfg.mux_if_emit_prob > 0.0 {
            let p = self.cfg.mux_if_emit_prob;
            for module in &mut design.modules {
                crate::ir::mux_if_emit::annotate_mux_if_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design mux if", &design);
        }

        // `STRUCTURED-EMISSION-EXPANSION.17b` — the design-path mirror of the
        // single-module roll in `generate_module`. Runs AFTER mux_if, so every
        // mark made before it is visible and excluded. Default
        // `case_mux_if_emit_prob = 0.0`
        // ⇒ no roll ⇒ every module byte-identical.
        if self.cfg.case_mux_if_emit_prob > 0.0 {
            let p = self.cfg.case_mux_if_emit_prob;
            for module in &mut design.modules {
                crate::ir::case_mux_if_emit::annotate_case_mux_if_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design case mux if", &design);
        }

        // `STRUCTURED-EMISSION-EXPANSION.19b` — the design-path mirror of the
        // single-module roll in `generate_module`. Runs AFTER case_mux_if, so
        // every mark made before it is visible and excluded. Default
        // `casez_mux_if_emit_prob = 0.0`
        // ⇒ no roll ⇒ every module byte-identical.
        if self.cfg.casez_mux_if_emit_prob > 0.0 {
            let p = self.cfg.casez_mux_if_emit_prob;
            for module in &mut design.modules {
                crate::ir::casez_mux_if_emit::annotate_casez_mux_if_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design casez mux if", &design);
        }

        // `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — the design-path mirror of the
        // single-module roll in `generate_module`. Runs LAST of the ten
        // projections so every sibling mark is visible and excluded. Default
        // `nested_generate_loop_emit_prob = 0.0` ⇒ no roll ⇒ every module
        // byte-identical.
        if self.cfg.nested_generate_loop_emit_prob > 0.0 {
            let p = self.cfg.nested_generate_loop_emit_prob;
            for module in &mut design.modules {
                crate::ir::nested_generate_loop::annotate_nested_generate_loop_gates(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design nested generate loop", &design);
        }

        // `CAPABILITY-BREADTH-EXPANSION.4b.1` — the design-path mirror of the
        // single-module roll in `generate_module`. Runs LAST so both chain sets
        // are populated and their gates excluded (this pass's exclusion is the
        // lane's first non-vacuous one). Both knobs default `0.0` ⇒ no roll ⇒
        // every module byte-identical.
        if self.cfg.unique_case_prob > 0.0 || self.cfg.priority_case_prob > 0.0 {
            let (u, p) = (self.cfg.unique_case_prob, self.cfg.priority_case_prob);
            for module in &mut design.modules {
                crate::ir::case_qualifier::annotate_case_qualifiers(
                    module,
                    &self.cfg.steering,
                    &mut self.rng,
                    u,
                    p,
                );
            }
            #[cfg(test)]
            self.check_design_ir("design case qualifiers", &design);
        }
        for module in &mut design.modules {
            module.width_parameter_type = self.cfg.width_parameter_type;
            module.if_chain_qualifier = self.cfg.if_chain_qualifier;
            module.output_generate_form = self.cfg.output_generate_form;
            module.unbased_output_select = self.cfg.unbased_output_select;
            module.packed_union_output_drives = self.cfg.packed_union_output_drives;
            module.output_bits_width = self.cfg.output_bits_width;
            module.package_power_widths = self.cfg.package_power_widths;
            module.output_assignment_macros = self.cfg.output_assignment_macros;
            module.output_assignment_include = self.cfg.output_assignment_include;
            module.module_compilation_directives = self.cfg.module_compilation_directives;
            module.keep_gate_signal = self.cfg.keep_gate_signal;
            module.inline_genvar = self.cfg.inline_genvar;
            module.bare_generate = self.cfg.bare_generate;
            module.positional_param_overrides = self.cfg.positional_param_overrides;
            module.defparam_overrides = self.cfg.defparam_overrides;
            module.non_ansi_ports = self.cfg.non_ansi_ports;
            module.two_state_outputs = self.cfg.two_state_outputs;
            module.integer_output_type = self.cfg.integer_output_type;
            module.direct_packed_array_ports = self.cfg.direct_packed_array_ports;
            module.instance_connection_style = self.cfg.instance_connection_style;
            module.instance_arrays = self.cfg.instance_arrays;
            module.gate_primitives = self.cfg.gate_primitives;
            module.enum_case_outputs = self.cfg.enum_case_outputs;
        }
        if self.cfg.no_port_module && self.cfg.effective_hierarchy_depth_range().is_some() {
            hierarchy::add_no_port_child(&mut design);
            #[cfg(test)]
            self.check_design_ir("design with portless child", &design);
        }
        design
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit;

    #[test]
    fn module_directives_cover_every_generated_definition() {
        let config = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            no_port_module: true,
            module_compilation_directives: true,
            ..Config::default()
        };
        let design = Generator::new(config).generate_design();
        crate::ir::validate::validate_design(&design).unwrap();
        assert!(design.modules.iter().any(|module| module.omit_port_list));
        for module in &design.modules {
            let source = emit::to_sv_in_design(module, &design);
            assert!(source.contains(&format!("`line 1 \"{}.sv\" 0\n", module.name)));
            assert!(
                source.ends_with("endmodule\n`endcelldefine\n`resetall\n`default_nettype wire\n")
            );
        }
        assert_eq!(
            crate::metrics::compute_design(&design).num_emitted_module_directive_blocks,
            design.modules.len()
        );
    }

    /// `PHASE-4-HIERARCHY.4` — the post-binding pass can promote an unused
    /// library definition. Instantiated children keep their bound interfaces.
    #[test]
    fn multi_clock_promotion_after_binding_never_invalidates_a_design() {
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 1,
            multi_clock_prob: 1.0,
            flop_prob: 1.0,
            min_width: 1,
            max_width: 1,
            ..Config::default()
        };
        let design = Generator::new(cfg).generate_design();
        let top = design
            .modules
            .iter()
            .find(|module| module.name == design.top)
            .unwrap();
        let [instance] = top.instances.as_slice() else {
            panic!("the fixture requires one instantiated leaf");
        };
        let child = design
            .modules
            .iter()
            .find(|module| module.name == instance.module)
            .unwrap();
        assert!(child.clock_domains.is_empty());
        let unused = design
            .modules
            .iter()
            .find(|module| module.name != design.top && module.name != instance.module)
            .unwrap();
        assert_eq!(unused.clock_domains.len(), 2);
        crate::ir::validate::validate_design(&design).unwrap();
    }

    #[test]
    fn instantiated_library_modules_keep_their_planned_flat_ports() {
        let cfg = Config {
            seed: 42,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            min_inputs: 2,
            max_inputs: 2,
            min_outputs: 2,
            max_outputs: 2,
            min_width: 2,
            max_width: 2,
            max_depth: 1,
            flop_prob: 0.0,
            aggregate_prob: 1.0,
            aggregate_array_prob: 1.0,
            direct_packed_array_ports: true,
            ..Config::default()
        };
        let design = Generator::new(cfg).generate_design();
        let top = design
            .modules
            .iter()
            .find(|module| module.name == design.top)
            .unwrap();
        assert_eq!(top.instances.len(), 2);
        assert_eq!(
            crate::metrics::compute_design(&design).num_emitted_direct_packed_array_ports,
            2
        );
        for instance in &top.instances {
            let child = design
                .modules
                .iter()
                .find(|module| module.name == instance.module)
                .unwrap();
            assert!(child.aggregate_layout.is_none(), "{}", child.name);
        }
        crate::ir::validate::validate_design(&design).unwrap();
    }

    /// `PHASE-5B-AGGREGATES.3` — the packed-aggregate projection reaches the
    /// DEFAULT single-module lane, which it never did before.
    ///
    /// The roll lived only in `generate_design`, so `--aggregate-prob 1.0` was
    /// INERT for a non-hierarchical run. Measured at
    /// `CAPABILITY-BREADTH-EXPANSION.5a` over seeds 1..12: **0 of 12** emitted a
    /// `struct packed` and **0 of 12** even recorded a roll ATTEMPT, exit 0, no
    /// diagnostic — while `book/src/knobs.md` documented the knob as firing on a
    /// finalized **non-instantiated** module, which is exactly a single-module run.
    /// After the repair: **9 of 12** emit and **12 of 12** roll.
    ///
    /// DELETE-THE-SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): remove the
    /// `aggregate_prob` block from `generate_module` and this FAILS — no seed
    /// produces a layout.
    #[test]
    fn aggregate_projection_reaches_the_single_module_lane() {
        let fired = (1..=12u64)
            .filter(|&seed| {
                let cfg = Config {
                    seed,
                    aggregate_prob: 1.0,
                    ..Config::default()
                };
                Generator::new(cfg)
                    .generate_module()
                    .aggregate_layout
                    .is_some()
            })
            .count();
        assert!(
            fired > 0,
            "aggregate_prob = 1.0 produced no packed aggregate in the single-module \
             lane; the projection is not reaching it (PHASE-5B-AGGREGATES.3)"
        );

        // The default-off half: the knob at 0.0 must leave every module untouched,
        // which is what keeps `tests/snapshots.rs` byte-identical.
        let off = (1..=12u64)
            .filter(|&seed| {
                let cfg = Config {
                    seed,
                    ..Config::default()
                };
                Generator::new(cfg)
                    .generate_module()
                    .aggregate_layout
                    .is_some()
            })
            .count();
        assert_eq!(off, 0, "default-off must project nothing");
    }

    #[test]
    fn checkpoint_round_trip_reproduces_next_module() {
        let cfg = Config::default();
        let mut baseline = Generator::new(cfg.clone());
        let _ = baseline.generate_module();
        let checkpoint = baseline.checkpoint();
        let expected = emit::to_sv(&baseline.generate_module());

        let mut restored = Generator::new(cfg);
        restored.restore_checkpoint(&checkpoint);
        let actual = emit::to_sv(&restored.generate_module());

        assert_eq!(actual, expected);
    }

    /// `MULTI-CLOCK-CDC.3b` — end-to-end: `multi_clock_prob = 1.0`
    /// plus a sequential-favoring config produces a design whose
    /// modules (at least one) carry K=2 clock domains and a 2-flop
    /// synchronizer, emitting two `always_ff` blocks in SV.
    /// Defaults (`multi_clock_prob = 0.0`) skip the pass; this
    /// test explicitly opts in.
    #[test]
    fn generate_design_with_multi_clock_prob_one_promotes_at_least_one_module() {
        // Sequential-favoring config so the generated module
        // has at least one flop driving a 1-bit output (the
        // promotion pass's eligibility predicate).
        let cfg = Config {
            seed: 42,
            multi_clock_prob: 1.0,
            flop_prob: 1.0,
            // Force narrow outputs so the 1-bit-only first-cut
            // promotion has a target.
            min_width: 1,
            max_width: 1,
            ..Config::default()
        };
        let mut gen = Generator::new(cfg);
        let design = gen.generate_design();
        // At least one module should have been promoted: K=2
        // clock domains + at least one flop in domain 1.
        let promoted_count = design
            .modules
            .iter()
            .filter(|m| {
                m.clock_domains.len() >= 2 && m.flops.iter().any(|f| m.flop_domain(f.id) == 1)
            })
            .count();
        assert!(
            promoted_count >= 1,
            "expected at least one promoted module; got {promoted_count} \
             (modules={})",
            design.modules.len()
        );
        // Emit must produce two `always_ff` blocks for the
        // promoted module.
        for m in &design.modules {
            if m.clock_domains.len() < 2 {
                continue;
            }
            let sv = emit::to_sv(m);
            let n_blocks = sv.matches("always_ff @(").count();
            assert!(
                n_blocks >= 2,
                "promoted module emit should have ≥2 always_ff blocks; got {n_blocks}:\n{sv}"
            );
            assert!(
                sv.contains("always_ff @(posedge clk_b or negedge rst_n_b)"),
                "promoted module emit missing domain B always_ff:\n{sv}"
            );
        }
    }

    #[test]
    fn multi_clock_promotion_keeps_instantiated_children_single_clock() {
        use crate::config::HierarchyChildSourceMode::{Library, OnDemand};

        for recursive in [false, true] {
            for source in [Library, OnDemand] {
                let mut cfg = Config {
                    seed: 42,
                    multi_clock_prob: 1.0,
                    flop_prob: 1.0,
                    min_width: 1,
                    max_width: 1,
                    hierarchy_child_source_mode: source,
                    ..Config::default()
                };
                if recursive {
                    cfg.min_hierarchy_depth = 2;
                    cfg.max_hierarchy_depth = 2;
                    cfg.min_child_instances_per_module = 2;
                    cfg.max_child_instances_per_module = 2;
                } else {
                    cfg.hierarchy_depth = 1;
                    cfg.num_child_instances = 2;
                    if source == Library {
                        cfg.num_leaf_modules = 2;
                    }
                }
                cfg.validate().unwrap();
                let design = Generator::new(cfg).generate_design();
                let children: std::collections::BTreeSet<_> = design
                    .modules
                    .iter()
                    .flat_map(|m| m.instances.iter().map(|instance| instance.module.as_str()))
                    .collect();
                assert!(!children.is_empty());
                for child in design
                    .modules
                    .iter()
                    .filter(|m| children.contains(m.name.as_str()))
                {
                    assert!(
                        child.clock_domains.is_empty(),
                        "{}: {source:?}, recursive={recursive}",
                        child.name
                    );
                }
                crate::ir::validate::validate_design(&design).unwrap();
            }
        }
    }

    #[test]
    fn generated_domains_use_the_declared_clock_and_reset_ports() {
        for (falling_edge_clock, edge, clocks) in [
            (false, "posedge", ["clk", "clk_b"]),
            (true, "negedge", ["clk_n", "clk_n_b"]),
        ] {
            let cfg = Config {
                seed: 42,
                active_high_reset: true,
                falling_edge_clock,
                multi_clock_prob: 1.0,
                flop_prob: 1.0,
                min_width: 1,
                max_width: 1,
                ..Config::default()
            };
            let module = Generator::new(cfg.clone()).generate_module();
            crate::ir::validate::validate(&module).unwrap();
            assert_eq!(module.clock_domains.len(), 2);
            let sv = emit::to_sv(&module);
            for (domain, (clock, reset)) in module
                .clock_domains
                .iter()
                .zip(clocks.into_iter().zip(["rst", "rst_b"]))
            {
                assert_eq!(
                    module.clock_uses_falling_edge(domain.clk),
                    falling_edge_clock
                );
                assert!(module.reset_is_active_high(domain.rst_n));
                assert_eq!(module.input_port(domain.clk).unwrap().name, clock);
                assert_eq!(module.input_port(domain.rst_n).unwrap().name, reset);
                assert!(sv.contains(&format!("@({edge} {clock} or posedge {reset})")));
            }

            let design = Generator::new(Config {
                hierarchy_depth: 1,
                num_leaf_modules: 2,
                num_child_instances: 2,
                ..cfg
            })
            .generate_design();
            crate::ir::validate::validate_design(&design).unwrap();
            let sv = emit::to_sv_design(&design);
            let clock = clocks[0];
            assert!(sv.contains(&format!(".{clock}({clock})")));
            assert!(sv.contains(".rst(rst)"));
            assert!(!sv.contains("rst_n"));
        }
    }

    #[test]
    fn profiled_standalone_promotion_keeps_its_data_input_shape() {
        let cfg = Config {
            seed: 42,
            multi_clock_prob: 1.0,
            flop_prob: 1.0,
            min_width: 1,
            max_width: 1,
            ..Config::default()
        };
        let profile = ModuleInterfaceProfile {
            data_input_widths: vec![1; 3],
            output_widths: vec![1; 4],
        };
        let m = Generator::new(cfg).generate_module_with_interface_profile(Some(&profile));
        assert_eq!(m.clock_domains.len(), 2);
        assert_eq!(m.emitted_data_input_ports().count(), 3);
        let design = Design {
            top: m.name.clone(),
            modules: vec![m],
        };
        crate::ir::validate::validate_design(&design).unwrap();
    }

    /// `MULTI-CLOCK-CDC.3b` — backward-compat: default
    /// `multi_clock_prob = 0.0` produces zero promotions, and
    /// the generated design is byte-identical to a separate
    /// generator run with the same seed (a regression guard on
    /// the promotion pass's idempotent skip).
    #[test]
    fn default_multi_clock_prob_zero_skips_promotion_entirely() {
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        assert_eq!(cfg.multi_clock_prob, 0.0);
        let mut gen = Generator::new(cfg.clone());
        let design = gen.generate_design();
        for m in &design.modules {
            assert!(
                m.clock_domains.is_empty(),
                "default multi_clock_prob should produce no clock_domains entries; \
                 got {} for module {}",
                m.clock_domains.len(),
                m.name
            );
            assert!(
                m.flop_domains.is_empty(),
                "default multi_clock_prob should produce no flop_domains entries"
            );
        }
        // Same seed, same config → byte-identical SV.
        let mut gen2 = Generator::new(cfg);
        let design2 = gen2.generate_design();
        assert_eq!(design.modules.len(), design2.modules.len());
        for (a, b) in design.modules.iter().zip(design2.modules.iter()) {
            assert_eq!(emit::to_sv(a), emit::to_sv(b));
        }
    }
}
