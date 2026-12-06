//! Knobs: shape, mix, and termination parameters for the generator.

use crate::ir::KnobId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Strategy for constructing a module's internal logic.
///
/// See `book/src/construction-strategies.md` for the full comparison.
/// `Sequential`, `Shuffled`, and `Interleaved` are live today.
/// `GraphFirst` is retained as a deprecated alias for `Interleaved`
/// so older configs and CLI invocations keep working.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum ConstructionStrategy {
    /// Build cones per-output in declaration order.
    Sequential,
    /// Build cones per-output in a random permutation of declaration order.
    Shuffled,
    /// Build signal-level frames across all cones from one global work
    /// queue, popping a random frame each step. Cones grow in lockstep
    /// so each cone's leaves see gates built by other cones' earlier
    /// frames. Near-symmetric within-module sharing. Blocks (flop,
    /// comb-mux) still build synchronously within one frame step; flop
    /// D-cones are drained synchronously at the end (as today).
    Interleaved,
    /// Deprecated alias for `Interleaved`. The original `GraphFirst`
    /// implementation grew a gate pool speculatively before any
    /// drive-roots were picked, producing 13–27 % orphan gates per
    /// module (Rule 18 violation). Retained for CLI / config-file
    /// backward compatibility only; silently routes to `Interleaved`.
    /// See `book/src/construction-strategies.md`.
    #[serde(alias = "graph-first", alias = "graph_first")]
    GraphFirst,
}

/// Memory form selected when the memory probability fires.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum MemoryForm {
    /// Choose between the existing single-port and simple-dual-port forms.
    #[default]
    Legacy,
    /// Continuous read with an independent address and a clocked write.
    AsyncRead,
    /// Registered read and a write port with one enable per byte.
    ByteWrite,
    /// Two shared-clock read/write ports with B write priority on a shared address.
    TrueDualPort,
}

impl MemoryForm {
    fn is_legacy(&self) -> bool {
        *self == Self::Legacy
    }
}

/// Elaboration form used for the DUT's output assignments.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum OutputGenerateForm {
    /// Drive outputs at module scope.
    #[default]
    Direct,
    /// Select the drivers in a generate-if region.
    If,
    /// Select the drivers in a generate-case region.
    Case,
}

impl OutputGenerateForm {
    fn is_direct(&self) -> bool {
        *self == Self::Direct
    }
}

/// Declaration type for a generated DUT width parameter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum WidthParameterType {
    /// Declare the width parameter as `int`.
    #[default]
    Int,
    /// Infer the parameter type from its decimal default or override.
    Untyped,
    /// Declare the width parameter as a signed 32-bit `logic` vector.
    Logic,
}

impl WidthParameterType {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Int => "int",
            Self::Untyped => "untyped",
            Self::Logic => "logic",
        }
    }
}

/// Base used to write sized integer constants in emitted DUT RTL.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum ConstantLiteralRadix {
    /// Use sized hexadecimal literals, such as `4'ha`.
    #[default]
    Hex,
    /// Use sized binary literals, such as `4'b1010`.
    Binary,
}

/// Qualifier for a procedural case-mux chain with disjoint explicit arms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum IfChainQualifier {
    /// Emit the ordinary if/else-if chain.
    #[default]
    None,
    /// Qualify the chain with `unique`.
    Unique,
    /// Qualify the chain with `priority`.
    Priority,
    /// Qualify the chain with `unique0`.
    Unique0,
}

impl IfChainQualifier {
    pub(crate) fn if_keyword(self) -> &'static str {
        match self {
            Self::None => "if",
            Self::Unique => "unique if",
            Self::Priority => "priority if",
            Self::Unique0 => "unique0 if",
        }
    }
}

/// Native-width declaration to use for matching ordinary DUT outputs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum IntegerOutputType {
    /// Use the ordinary packed-vector declaration.
    #[default]
    Packed,
    /// Use `byte unsigned` for 8-bit outputs.
    Byte,
    /// Use `shortint unsigned` for 16-bit outputs.
    Shortint,
    /// Use `int unsigned` for 32-bit outputs.
    Int,
    /// Use `longint unsigned` for 64-bit outputs.
    Longint,
    /// Use `integer unsigned` for 32-bit outputs.
    Integer,
}

impl IntegerOutputType {
    pub(crate) fn native_shape(self) -> Option<(&'static str, u32)> {
        match self {
            Self::Packed => None,
            Self::Byte => Some(("byte", 8)),
            Self::Shortint => Some(("shortint", 16)),
            Self::Int => Some(("int", 32)),
            Self::Longint => Some(("longint", 64)),
            Self::Integer => Some(("integer", 32)),
        }
    }

    pub(crate) fn width_for_keyword(keyword: &str) -> Option<u32> {
        [
            Self::Byte,
            Self::Shortint,
            Self::Int,
            Self::Longint,
            Self::Integer,
        ]
        .into_iter()
        .filter_map(Self::native_shape)
        .find_map(|(name, width)| (name == keyword).then_some(width))
    }
}

/// Spelling of DUT child port associations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum InstanceConnectionStyle {
    /// Spell every association with its formal name and actual expression.
    #[default]
    Named,
    /// Use `.port` when the actual signal has the same name as the formal.
    Implicit,
    /// Use one `.*` for bound same-name signals and spell the rest explicitly.
    Wildcard,
    /// Use the child's emitted port order, with empty slots for open outputs.
    Positional,
}

impl InstanceConnectionStyle {
    fn is_named(&self) -> bool {
        *self == Self::Named
    }
}

/// Inclusive integer range used for hierarchy-planning bounds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountRange {
    pub min: u32,
    pub max: u32,
}

/// How Phase 4 parents obtain child module definitions.
///
/// `Library` keeps the current reusable-definition story live:
/// parent planning first builds a child library, then instance slots
/// pick from that pool. `OnDemand` instead synthesizes a fresh child
/// definition for each planned instance slot. In the current stronger
/// Phase 4 slice, those fresh children are synthesized against
/// parent-planned exact data-interface profiles rather than choosing
/// their own data boundary locally. This is intentionally orthogonal
/// to hierarchy depth and branching: both the legacy depth-1 wrapper
/// lane and the recursive lane can now choose whether children come
/// from a reusable library or from fresh per-instance synthesis.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum HierarchyChildSourceMode {
    /// Pre-generate a reusable child-definition pool and instantiate
    /// from it.
    #[default]
    Library,
    /// Synthesize a fresh child definition for each planned instance
    /// slot against a parent-planned exact data-interface profile.
    /// Reuse then has to be asked for explicitly in future
    /// hierarchy-aware identity work rather than appearing from the
    /// child planner.
    OnDemand,
}

fn default_hierarchy_child_input_cone_prob() -> f64 {
    0.35
}

fn default_hierarchy_parent_flop_prob() -> f64 {
    0.0
}

fn default_width_parameterization_prob() -> f64 {
    0.0
}

fn default_aggregate_prob() -> f64 {
    0.0
}

fn default_aggregate_array_prob() -> f64 {
    0.0
}

fn default_soft_union_slice_prob() -> f64 {
    0.0
}

fn default_function_emit_prob() -> f64 {
    0.0
}

fn default_generate_loop_emit_prob() -> f64 {
    0.0
}

fn default_task_emit_prob() -> f64 {
    0.0
}

fn default_cone_function_emit_prob() -> f64 {
    0.0
}

fn default_multi_output_task_emit_prob() -> f64 {
    0.0
}

fn default_mux_if_emit_prob() -> f64 {
    0.0
}

fn default_case_mux_if_emit_prob() -> f64 {
    0.0
}

fn default_casez_mux_if_emit_prob() -> f64 {
    0.0
}

fn default_nested_generate_loop_emit_prob() -> f64 {
    0.0
}

fn default_unique_case_prob() -> f64 {
    0.0
}

fn default_priority_case_prob() -> f64 {
    0.0
}

fn default_memory_prob() -> f64 {
    0.0
}

fn default_fsm_prob() -> f64 {
    0.0
}

fn default_fsm_mealy_prob() -> f64 {
    0.0
}

/// `MULTI-CLOCK-CDC.3b` — per-module roll for the multi-clock
/// promotion pass. Defaults to `0.0` so every existing run is
/// byte-identical to pre-`.3b` ANVIL.
fn default_multi_clock_prob() -> f64 {
    0.0
}

fn default_cdc_synchronizer_stages() -> u32 {
    2
}

fn default_hierarchy_registered_sibling_route_prob() -> f64 {
    0.0
}
fn default_hierarchy_registered_sibling_mixed_support_prob() -> f64 {
    0.0
}

fn default_hierarchy_registered_child_input_cone_prob() -> f64 {
    0.0
}

fn default_hierarchy_parent_cone_instance_prob() -> f64 {
    0.0
}

fn default_max_parent_cone_instances_per_module() -> u32 {
    1
}

/// Identity mode — the coarse answer to "what does a `NodeId`
/// mean?".
///
/// This is intentionally orthogonal to `ConstructionStrategy`:
/// construction strategy decides *how* fanin cones are walked and
/// built, while identity mode decides *when* two built expressions
/// must share one `NodeId`.
///
/// `NodeId` (default) means `NodeId` is the identity of an
/// expression — the full-factorization doctrine. The
/// `factorization_level` ladder does not redefine that meaning; it
/// selects how much of that doctrine the current build can
/// currently enforce/prove.
///
/// `Relaxed` disables the identity/factorization ladder entirely:
/// every `intern_gate` / `intern_constant` call allocates a fresh
/// `NodeId` regardless of the requested `factorization_level`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum IdentityMode {
    /// Relaxed identity: disable the factorization ladder and let
    /// every AST materialise as a fresh node. Useful for debugging
    /// downstream CSE-sensitive tooling or measuring the raw
    /// duplication the construction strategy would otherwise
    /// produce.
    #[value(alias = "off")]
    Relaxed,
    /// NodeId = expression identity, i.e. the full-factorization
    /// doctrine. The requested `factorization_level` stays live as
    /// the current-build enforcement/proof-depth dial and is clamped
    /// to the strongest implemented rung by `effective()`.
    #[default]
    #[serde(alias = "nodeid", alias = "node_id")]
    #[value(alias = "nodeid", alias = "node_id")]
    NodeId,
}

/// Progressive factorization dial along the full chain:
/// `none → cse → operand-unique → commutative → associative →
/// constant-fold → peephole → e-graph`. Each level implies all
/// lower ones. Default `e-graph` (theoretical ceiling — the
/// generator activates every layer it knows how to implement;
/// future slices add more without a config change).
///
/// This dial is subordinate to `IdentityMode`: in
/// `IdentityMode::Relaxed` the effective level is forced to `none`
/// regardless of the requested rung.
///
/// See `book/src/structural-rules.md` Rule 21b for the chain,
/// motivation, and "NodeId = identity of an expression" doctrine.
#[derive(
    Debug,
    Copy,
    Clone,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub enum FactorizationLevel {
    /// Weakest implementation rung inside `identity_mode = node-id`.
    /// No dedup of any kind. Every `intern_gate` call creates a
    /// fresh `NodeId`, even for identical ASTs. Useful for
    /// debugging CSE-sensitive downstream tools and for matrix
    /// coverage; not the doctrinal meaning of `NodeId` identity.
    None,
    /// Syntactic CSE: `(op, operands, width)` identifies a node.
    /// Same-key calls share `NodeId` (up to `max_ast_instances`).
    Cse,
    /// CSE + operand uniqueness. No same `NodeId` appears twice
    /// in one operator gate's operand list (per Rule 8 extended).
    OperandUnique,
    /// Commutative normalization on top of operand uniqueness.
    /// Operand lists of `And`/`Or`/`Xor`/`Add`/`Mul` are sorted
    /// ascending before interning, so `a + b` and `b + a` share
    /// identity (Rule 21b).
    Commutative,
    /// Associative flattening on top of commutative normalization.
    /// **Implemented** — at intern time, any operand of an
    /// `And`/`Or`/`Xor`/`Add`/`Mul` gate that is itself a same-op
    /// same-width gate is spliced into the outer operand list, so
    /// `Add(a, Add(b, c))` becomes `Add(a, b, c)` and shares
    /// identity with `Add(a + b + c)` built any other way. Per-op
    /// semantic normalisation: `And`/`Or` dedup (idempotent),
    /// `Xor` pair-cancel, `Add`/`Mul` conservative (skip when
    /// duplicates would result at strict `operand_duplication_rate`
    /// to preserve `x + x = 2x` / `x * x = x²` semantics). Inner
    /// gates orphaned by the splice are cleaned up by
    /// `compact_node_ids` at module finalisation. Fires counted
    /// in `Metrics::flatten_associative_applied`.
    Associative,
    /// Constant folding on top of associative flattening.
    /// **Implemented** as of the ConstantFold slice. Algebraic
    /// identities fire at intern time: `x + 0 → x`, `x * 1 → x`,
    /// `x & 0 → 0`, `x | all_ones → all_ones`, `x ^ 0 → x`,
    /// `x * 0 → 0`, `x & all_ones → x`, `x - 0 → x`,
    /// `x << 0 → x`, `x >> 0 → x`. Fires counted in
    /// `Metrics::fold_identities_applied`.
    ConstantFold,
    /// Peephole rewrite rules on top of constant folding.
    /// **Implemented** as a curated set of local, unambiguous
    /// rewrites: `Not(Not(x)) → x`, fully-constant comparisons
    /// evaluated at intern time, full-width `Slice(hi, 0)` with
    /// `hi + 1 == src_width` returning the source, and single-
    /// operand `Concat → that operand`. Cross-gate algebraic
    /// rewrites like `(a + b) - b = a` are still deferred to the
    /// future e-graph layer. Fires counted in
    /// `Metrics::peephole_rewrites_applied`.
    Peephole,
    /// Theoretical ceiling — semantic equivalence via e-graph.
    /// **Default**, and still the aspiration: every mathematically-
    /// equivalent expression shares one `NodeId`. The full engine is
    /// not here yet, but this rung is now partially live: under
    /// `identity_mode = node-id`, ANVIL runs the full intern-time
    /// ladder plus a bounded post-construction semantic-sharing
    /// fragment for small-support combinational cones. Future slices
    /// can strengthen this rung without requiring users to change
    /// their config — they progressively get tighter factorization
    /// "for free."
    #[default]
    EGraph,
}

impl FactorizationLevel {
    /// Whether this specific layer is implemented today. Every
    /// current rung is live; `effective()` keeps this helper so a
    /// future aspirational rung can be added without accidentally
    /// enabling a layer the generator does not yet implement.
    pub fn is_implemented(self) -> bool {
        matches!(
            self,
            FactorizationLevel::None
                | FactorizationLevel::Cse
                | FactorizationLevel::OperandUnique
                | FactorizationLevel::Commutative
                | FactorizationLevel::Associative
                | FactorizationLevel::ConstantFold
                | FactorizationLevel::Peephole
                | FactorizationLevel::EGraph
        )
    }

    /// Highest layer that is actually implemented in the current
    /// build. Today this is `EGraph`'s bounded semantic fragment; the
    /// walk remains defensive for future ladder extensions.
    pub fn highest_implemented() -> Self {
        // Walk down from EGraph until we find an implemented layer.
        for lvl in [
            FactorizationLevel::EGraph,
            FactorizationLevel::Peephole,
            FactorizationLevel::ConstantFold,
            FactorizationLevel::Associative,
            FactorizationLevel::Commutative,
            FactorizationLevel::OperandUnique,
            FactorizationLevel::Cse,
            FactorizationLevel::None,
        ] {
            if lvl.is_implemented() {
                return lvl;
            }
        }
        FactorizationLevel::None
    }

    /// Effective level: returns the highest *implemented* layer at
    /// or below `self`. Use this at every gating site instead of
    /// comparing `self` directly, so a user request like `EGraph`
    /// activates every live layer today while preserving a clean
    /// fallback path for future aspirational rungs.
    pub fn effective(self) -> Self {
        for lvl in [
            FactorizationLevel::EGraph,
            FactorizationLevel::Peephole,
            FactorizationLevel::ConstantFold,
            FactorizationLevel::Associative,
            FactorizationLevel::Commutative,
            FactorizationLevel::OperandUnique,
            FactorizationLevel::Cse,
            FactorizationLevel::None,
        ] {
            if lvl <= self && lvl.is_implemented() {
                return lvl;
            }
        }
        FactorizationLevel::None
    }
}

/// Target IEEE 1800 SystemVerilog standard for emission
/// (`SV-VERSION-TARGETING`, decision `0009`).
///
/// An opt-in capability gate with two construction-time effects, both
/// rules-first (no generate-then-filter):
/// - **down-gating** (a guarantee): the emitter never emits a construct
///   newer than the target, so output stays valid for a tool/flow pinned
///   to that standard;
/// - **up-opting** (future, `SV-VERSION-TARGETING.3`): a higher target may
///   deliberately emit that standard's distinctive synthesizable
///   constructs, each gated on `target.permits(that_standard)` and proven
///   downstream-clean in the matching tool standard mode.
///
/// `Ord` follows declaration order (`Sv2012 < Sv2017 < Sv2023`) so a
/// capability check reads `target.permits(SvVersion::Sv2017)`.
///
/// **Default `Sv2012`** is the honest floor: ANVIL's entire current emitted
/// subset (`logic` / `always_ff` / `always_comb` / packed `struct` / packed
/// arrays / `typedef` / `localparam`) is valid in IEEE 1800-2012, so the
/// default reproduces today's emission byte-for-byte and down-gating *to the
/// floor* removes nothing. CLI / serde value spelling is the bare year
/// (`--sv-version 2017`; `"sv_version": "2012"`).
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
pub enum SvVersion {
    /// IEEE 1800-2012 — the current emitted floor subset (default).
    #[default]
    #[serde(rename = "2012")]
    #[value(name = "2012")]
    Sv2012,
    /// IEEE 1800-2017.
    #[serde(rename = "2017")]
    #[value(name = "2017")]
    Sv2017,
    /// IEEE 1800-2023.
    #[serde(rename = "2023")]
    #[value(name = "2023")]
    Sv2023,
}

impl SvVersion {
    /// Whether emission targeting `self` permits a construct introduced by
    /// `introduced` — the down-gating capability bound: a construct is legal
    /// only when the target is at least the standard that introduced it.
    /// `union soft` is the one construct introduced after `Sv2012` today, so this
    /// is `true` at every target for every other construct.
    pub fn permits(self, introduced: SvVersion) -> bool {
        self >= introduced
    }

    /// The IEEE 1800 standard label (`"1800-2012"` / `"1800-2017"` /
    /// `"1800-2023"`), e.g. for a downstream tool's language selector
    /// (`SV-VERSION-TARGETING.2b.2`).
    pub fn ieee_standard(self) -> &'static str {
        match self {
            SvVersion::Sv2012 => "1800-2012",
            SvVersion::Sv2017 => "1800-2017",
            SvVersion::Sv2023 => "1800-2023",
        }
    }
}

/// Construction-time coverage-steering target
/// (`COVERAGE-STEERED-GENERATION`, decision `0023`). A declarative,
/// reproducible map from a coverage dimension to a non-negative
/// **emphasis weight**: `> 1.0` up-weights a knob's construction-time
/// prior, `< 1.0` down-weights it, `1.0`/absent = neutral.
///
/// Steering is a **construction-time prior, never a generate-then-filter**
/// (`feedback_rules_first_generation`, the load-bearing doctrine): the
/// weight multiplies the knob probability *before* the single existing
/// `gen_bool` draw at the `roll_knob` site
/// (`effective_prob = clamp01(prob * weight)`), so the RNG draw count is
/// unchanged and there is no rejection path. Output therefore stays
/// byte-stable per `(seed, knobs, steering-config)`, and an empty
/// `SteeringConfig` (the default) makes every weight `1.0` ⇒ the effective
/// probability equals today's `prob.min(1.0)` exactly ⇒ DUT output is
/// byte-identical to the unsteered path.
///
/// Two keying levels, most-specific first:
/// - `per_knob` — keyed by `KnobId::name()` (`"flop_prob"`,
///   `"casez_mux_prob"`, …): steer one knob.
/// - `per_category` — keyed by `KnobId::category()` (`"state"`,
///   `"selectors"`, `"datapath"`, `"terminals"`, `"sharing"`, `"hierarchy"`,
///   `"motifs"`, `"emission"`, `"qualifiers"`): steer a whole family in one entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SteeringConfig {
    /// Per-knob emphasis weights, keyed by `KnobId::name()`. Takes
    /// precedence over `per_category` for the same knob.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_knob: BTreeMap<String, f64>,
    /// Per-category emphasis weights, keyed by `KnobId::category()`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_category: BTreeMap<String, f64>,
}

impl SteeringConfig {
    /// `true` when no steering is configured (both maps empty) — the
    /// neutral default. Used as the `skip_serializing_if` predicate so an
    /// unset steering block is omitted from `--dump-config` /
    /// `--introspect`, keeping them byte-identical when unset.
    pub fn is_empty(&self) -> bool {
        self.per_knob.is_empty() && self.per_category.is_empty()
    }

    /// Deterministic emphasis-weight lookup for one knob: the per-knob
    /// entry if present, else the per-category entry, else the neutral
    /// `1.0`. Pure — no RNG, no mutation.
    pub fn weight(&self, knob: KnobId) -> f64 {
        if let Some(w) = self.per_knob.get(knob.name()) {
            return *w;
        }
        if let Some(w) = self.per_category.get(knob.category()) {
            return *w;
        }
        1.0
    }

    /// The steered effective probability for one `roll_knob` site:
    /// `clamp01(prob * weight(knob))` — the single multiplier applied
    /// before the one existing `gen_bool` draw (rules-first; no filter,
    /// no extra draw). When `self.is_empty()` this short-circuits to
    /// today's exact `prob.min(1.0)`, so the unsteered path is provably
    /// byte-identical.
    pub fn effective_prob(&self, knob: KnobId, prob: f64) -> f64 {
        if self.is_empty() {
            return prob.min(1.0);
        }
        (prob * self.weight(knob)).clamp(0.0, 1.0)
    }

    /// Validate every weight is finite and non-negative. Mirrors the
    /// `Config` probability-range checks; a negative or non-finite weight
    /// is a `ConfigError::SteeringWeight`. `pub` so an agent (or the outer
    /// measure→derive→re-steer loop) can validate a steering-config it built
    /// before handing it to generation (decision `0017`).
    pub fn validate(&self) -> Result<(), ConfigError> {
        for (key, &w) in self.per_knob.iter().chain(self.per_category.iter()) {
            if !w.is_finite() || w < 0.0 {
                return Err(ConfigError::SteeringWeight {
                    key: key.clone(),
                    value: w,
                });
            }
        }
        Ok(())
    }

    /// Set one emphasis weight from a `key=weight` shim (the `--steer` CLI,
    /// `COVERAGE-STEERED-GENERATION.2c.1`). `key` is classified against the fixed
    /// `KnobId` taxonomy: a known **knob name** (`KnobId::name`) lands in
    /// `per_knob`; a known **category** (`KnobId::category`) lands in
    /// `per_category`; anything else is a `ConfigError::UnknownSteerKey`. Knob
    /// names and category names are disjoint, so the classification is
    /// unambiguous. The weight itself is range-checked later by
    /// [`validate`](SteeringConfig::validate) (so a caller can stage several
    /// keys, then validate once). Inserting an existing key overwrites it, so
    /// `--steer` composes with a `--config`/`--profile` steering block.
    pub fn set_weight(&mut self, key: &str, weight: f64) -> Result<(), ConfigError> {
        if KnobId::category_of_name(key).is_some() {
            self.per_knob.insert(key.to_string(), weight);
            Ok(())
        } else if KnobId::all().iter().any(|k| k.category() == key) {
            self.per_category.insert(key.to_string(), weight);
            Ok(())
        } else {
            let mut categories: Vec<&str> = KnobId::all().iter().map(|k| k.category()).collect();
            categories.sort_unstable();
            categories.dedup();
            Err(ConfigError::UnknownSteerKey {
                key: key.to_string(),
                categories: categories.join(", "),
            })
        }
    }
}

/// `KNOB-ERGONOMICS-AND-PRESETS.3` — **an unknown key is an ERROR, never a silent
/// default.** Without `deny_unknown_fields`, `serde` drops a key it does not
/// recognise and the field keeps its `Default`, so a typo produces a run under
/// knobs the author did not choose and an exit code of `0`.
///
/// Measured at `CAPABILITY-BREADTH-EXPANSION.5a`: a config whose `fsm_prob` was
/// typed `fsm_probb` and set to `1.0` emitted output **byte-identical to the
/// default config**, silently. Any experiment driven by a hand-written `--config`
/// was one typo away from measuring the default and reporting it as coverage.
///
/// **The asymmetry is the argument, and it is on this same binary:** `--steer
/// no_such_key=2.0` already exits `1` and names the nine valid categories
/// (`ConfigError::UnknownSteerKey`). This project had already ruled that an
/// unknown key from the user is an error worth naming — on the sibling surface,
/// in the same resolution path. That is what makes the silent case a defect
/// rather than a documented tolerance.
///
/// **THE COMPATIBILITY DIRECTION IS DECIDED, NOT INHERITED.** This makes an
/// *older* binary reject a *newer* `--dump-config`. That is the correct failure:
/// such a file asks for knobs the binary does not have, and honouring it silently
/// would run something the author did not describe. The reverse — an older config
/// read by a newer binary — is unaffected, because the missing fields are filled
/// by `#[serde(default)]` exactly as before, and that is the direction a config
/// file kept beside a pinned release actually travels.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub seed: u64,

    // Structural knobs
    pub min_inputs: u32,
    pub max_inputs: u32,
    pub min_outputs: u32,
    pub max_outputs: u32,
    pub min_width: u32,
    pub max_width: u32,
    pub max_depth: u32,
    /// Per-module construction-time node budget (`WORKLOAD-MEMORY-SAFETY.3`).
    /// Sentinel `0` = unlimited (the default; byte-identical to the
    /// historical unbounded behaviour). When non-zero, cone construction
    /// stops opening new sub-cones once the module's node arena
    /// (`Module::nodes`) reaches this many nodes — steering to existing
    /// terminals (rules-first; it never truncates a finished cone), so a
    /// pathological `(seed, knobs)` cannot grow one module's `Vec<Node>`
    /// without bound. A *soft* ceiling: a bounded number of
    /// terminal/adapter nodes may still be appended to legally close
    /// already-open frames. Its effect is measured by `Metrics::num_nodes`.
    pub max_nodes_per_module: u32,

    /// Opt-in process-RSS abort ceiling in MiB (`WORKLOAD-MEMORY-SAFETY.4`).
    /// Sentinel `0` = off (the default; no sampling ⇒ byte-identical). When
    /// `> 0`, between-unit checkpoints in the `--out` loop abort the run
    /// cleanly (deterministic non-zero exit, a stderr message naming the
    /// seed + effective knobs) once this process's resident set reaches the
    /// ceiling. A process-safety governor, **not** a generation knob: it
    /// never alters emitted RTL (it declines to start more units; it never
    /// truncates a built cone). See `src/mem_guard.rs`.
    #[serde(default)]
    pub max_rss_mb: u64,
    /// Opt-in host used-RAM abort percentage (`WORKLOAD-MEMORY-SAFETY.4`).
    /// Sentinel `0` = off (the default). When in `1..=100`, between-unit
    /// `--out` checkpoints abort once host used RAM reaches it, mirroring
    /// `scripts/ram_guard.sh` (macOS `memory_pressure` / Linux
    /// `/proc/meminfo`). Default-off ⇒ byte-identical. See `src/mem_guard.rs`.
    #[serde(default)]
    pub ram_abort_pct: u32,

    // Probability knobs
    pub flop_prob: f64,
    pub share_prob: f64,
    pub terminal_reuse_prob: f64,
    pub constant_prob: f64,
    pub library_prob: f64,
    /// Probability of choosing a signed operation at a scalar gate decision.
    #[serde(default)]
    pub signed_arithmetic_prob: f64,
    /// Probability of choosing guarded division, remainder, square or cube
    /// at an ordinary two- through eight-bit scalar gate decision.
    #[serde(default)]
    pub guarded_arithmetic_prob: f64,
    /// Probability of choosing a logical, negated reduction, XNOR or case comparison gate.
    #[serde(default)]
    pub extended_logic_prob: f64,
    /// Probability of a bit-count or one-hot query at a compatible result width.
    #[serde(default)]
    pub bit_query_prob: f64,

    // Gate mix (relative weights, not probabilities)
    pub gate_bitwise_weight: u32,
    pub gate_arith_weight: u32,
    pub gate_struct_weight: u32,
    pub gate_compare_weight: u32,
    pub gate_reduce_weight: u32,

    // Operator arity for the associative operators (And/Or/Xor/Add/Mul).
    // N = rand(min_gate_arity, max_gate_arity), inclusive.
    // Arity only applies to operators — blocks (mux, flop) have ports,
    // not arity. Sub is strictly 2-arity (not associative).
    pub min_gate_arity: u32,
    pub max_gate_arity: u32,

    // Coefficient motif: when `build_cone` picks Add or Sub, with
    // probability `coefficient_prob` replace the standard operand
    // recursion with a linear-combination compound:
    //   Add: y = s1*c1 + s2*c2 + ... + sN*cN
    //   Sub: y = s1*c1 - s2*c2 - ... - sN*cN  (left-associative)
    // Each ck is a strictly positive integer drawn from
    // [min_coefficient, max_coefficient]. N is drawn from
    // [min_gate_arity, max_gate_arity]. See `book/src/structural-rules.md`
    // "Roles of constants in RTL".
    pub coefficient_prob: f64,
    pub min_coefficient: u32,
    pub max_coefficient: u32,

    // Shift-amount motif: when `build_cone` picks `Shl` or `Shr`, the
    // shift-amount operand is either a recursive signal sub-cone
    // (variable-amount shift — barrel shifter in hardware) or a
    // constant literal drawn from [min_shift_amount, max_shift_amount]
    // clamped to [0, W-1] for a W-bit value. Real designs
    // overwhelmingly use constant shift amounts, so the default
    // biases strongly toward constant. See
    // `book/src/structural-rules.md` "Roles of constants in RTL".
    pub const_shift_amount_prob: f64,
    pub min_shift_amount: u32,
    pub max_shift_amount: u32,

    // Relative weight for the shifts (Shl/Shr) bucket in `pick_gate`.
    pub gate_shift_weight: u32,

    // Comparand motif: when `build_cone` picks a comparison op
    // (Eq/Neq/Lt/Gt/Le/Ge), with probability `const_comparand_prob`
    // the RHS operand is a constant literal drawn from
    // [min_comparand, max_comparand] (clamped to fit the chosen
    // internal operand width K). Additive to signal-vs-signal
    // comparisons — the LHS is still a signal. No zero-exclusion.
    // See `book/src/structural-rules.md` "Roles of constants in RTL".
    pub const_comparand_prob: f64,
    pub min_comparand: u32,
    pub max_comparand: u32,

    // Priority-encoder block: takes N 1-bit request signals and emits
    // a ceil(log2(N))-bit index of the highest-priority asserted bit
    // (lowest-indexed). Emitted as a chained ternary. N is drawn from
    // `[min_mux_arms, max_mux_arms]` constrained to have
    // `ceil(log2(N))` == the caller's target width. See
    // `book/src/structural-rules.md`.
    pub priority_encoder_prob: f64,

    // Case-mux block: takes one encoded select bus plus M data inputs
    // and emits a procedural `always_comb case (sel)` block with an
    // explicit default to zero. M is drawn from
    // `[max(2, min_mux_arms), max_mux_arms]`; sel width is
    // `ceil(log2(M))`. This is a syntax-surface motif distinct from
    // the expression-level mux tree.
    pub case_mux_prob: f64,
    /// Build literal-valued case results and declare eligible results as enums.
    #[serde(default)]
    pub enum_case_outputs: bool,

    // Casez-mux block: takes one encoded select bus plus M data inputs
    // and emits a procedural `always_comb casez (sel)` block with
    // wildcard patterns and an explicit default to zero. The emitted
    // patterns are generated non-overlapping by construction so the
    // block remains a pure wildcarded mux surface rather than an
    // accidental priority encoder.
    pub casez_mux_prob: f64,

    // For-fold block: takes one packed source bus whose width is
    // `trip_count * chunk_width`, then emits an `always_comb` block
    // with a statically bounded `for (int i = 0; i < N; i++)`
    // accumulator over fixed-size chunks. This is a syntax-surface
    // motif distinct from the expression-level N-ary operators.
    pub for_fold_prob: f64,

    // `UNUSED-BITS-OF-SIGNAL.4a1` (decision `0122`) — chance that a
    // structured gate's *decision operand* (operand 0: the case/casez
    // selector, or the for-fold source) is swapped for a dep-bearing
    // terminal when construction handed it a `Constant`.
    //
    // The emitter resolves such a gate at emit time
    // (`render_static_structured_gate`) and prints only the surviving
    // arm, leaving every other arm declared, driven and read by nobody —
    // 99.2 % of ANVIL's read-nowhere `UNUSEDSIGNAL` class. The operand is
    // chosen *before* the arms, so constraining it here means no arm that
    // will be dropped is ever built: construction-time (α), not an
    // emission-time tree-shake (β, rejected — `book/src/by-construction.md`).
    //
    // The recursive and interleaved builders perform the replacement
    // with `pick_terminal_dep_bearing`. Default `0.0` skips the roll and
    // preserves the default RNG stream and DUT output.
    #[serde(default)]
    pub dynamic_decision_operand_prob: f64,

    // `UNUSED-BITS-OF-SIGNAL.2a` (decision `0131`) — chance that a selectable
    // `Slice` takes as its source a signal something other than a slice already
    // reads, when one is wide enough. `pick_slice_gate` makes every such slice a
    // strict subset of its source, so a fresh source built for it has dead bits
    // the moment it exists, which is nearly all of Verilator's
    // `Bits of signal are not used`. A signal with a full-width reader is never
    // warned. Chosen before the operand is built, so nothing is discarded.
    // Default `0.0` ⇒ no scan and no roll, so DUT output is byte-identical.
    #[serde(default)]
    pub slice_read_source_prob: f64,

    // Sequential bounds
    pub max_flops_per_module: u32,
    pub min_mux_arms: u32,
    pub max_mux_arms: u32,
    pub flop_qfeedback_prob: f64,
    /// Probability that an ordinary generated flop uses synchronous reset.
    #[serde(default)]
    pub flop_sync_reset_prob: f64,
    /// Probability that an ordinary generated flop has no reset.
    #[serde(default)]
    pub flop_resetless_prob: f64,
    /// Probability of a data-input enable on an ordinary generated flop.
    #[serde(default)]
    pub flop_enable_prob: f64,
    /// Use active-high reset ports throughout each generated DUT.
    #[serde(default)]
    pub active_high_reset: bool,
    /// Use falling-edge clock ports throughout each generated DUT.
    #[serde(default)]
    pub falling_edge_clock: bool,
    pub flop_mux_encoding_prob: f64,
    pub comb_mux_prob: f64,
    pub comb_mux_encoding_prob: f64,

    // Hierarchy (Phase 4+)
    pub hierarchy_depth: u32,
    pub num_leaf_modules: u32,
    #[serde(default)]
    pub num_child_instances: u32,
    #[serde(default)]
    pub hierarchy_child_source_mode: HierarchyChildSourceMode,
    #[serde(default)]
    pub min_hierarchy_depth: u32,
    #[serde(default)]
    pub max_hierarchy_depth: u32,
    #[serde(default)]
    pub min_child_instances_per_module: u32,
    #[serde(default)]
    pub max_child_instances_per_module: u32,
    /// Optional per-parent-depth override for recursive hierarchy
    /// branching. Keys are internal parent depths (`0` = top).
    #[serde(default)]
    pub child_instances_per_module_by_depth: BTreeMap<u32, CountRange>,
    /// Probability that a parent binds a child data input from a
    /// previously-instantiated sibling output when one is available.
    /// The sibling-routing graph is always acyclic by construction:
    /// only earlier sibling outputs may feed later sibling inputs.
    /// When the roll misses, the current parent falls back to its
    /// external input boundary.
    pub hierarchy_sibling_route_prob: f64,
    /// Probability that a parent binds a later child data input through
    /// a local parent flop. The first route sources the flop D side
    /// from an earlier sibling output; later routes may also reuse an
    /// earlier parent-local Q as the D source, which creates a
    /// multi-stage registered sibling chain. This is the registered
    /// sibling-routing counterpart to `hierarchy_sibling_route_prob`;
    /// default 0.0 preserves the current combinational direct route
    /// unless explicitly requested.
    #[serde(default = "default_hierarchy_registered_sibling_route_prob")]
    pub hierarchy_registered_sibling_route_prob: f64,
    /// Probability that a direct registered sibling route also mixes a
    /// parent data-port companion into the flop D side before driving
    /// the later child input. This keeps the direct registered
    /// child-to-child route live while exercising parent-port support
    /// in the same D cone. Default 0.0 preserves the original direct
    /// registered sibling structure unless explicitly requested.
    #[serde(default = "default_hierarchy_registered_sibling_mixed_support_prob")]
    pub hierarchy_registered_sibling_mixed_support_prob: f64,
    /// Probability that a parent binds a later child data input through
    /// local parent combinational logic over already-available parent
    /// sources and then one local parent flop. When parent data inputs
    /// and sibling outputs are both live, the route can mix both
    /// supports; when earlier parent flops are available, the route can
    /// also build a multi-stage registered chain. This is the registered
    /// counterpart to `hierarchy_child_input_cone_prob` and proves the
    /// structure: parent source(s) -> parent logic -> parent flop ->
    /// later child input.
    #[serde(default = "default_hierarchy_registered_child_input_cone_prob")]
    pub hierarchy_registered_child_input_cone_prob: f64,
    /// Probability that a parent binds a child data input through a
    /// local combinational cone over already-available parent sources:
    /// current parent data inputs, earlier sibling instance outputs,
    /// and parent-side route gates already built for previous child
    /// bindings. Local parent flops are controlled separately by
    /// `hierarchy_parent_flop_prob`.
    #[serde(default = "default_hierarchy_child_input_cone_prob")]
    pub hierarchy_child_input_cone_prob: f64,
    /// Probability that a parent-composed child-input cone or parent-output
    /// cone may instantiate an extra child module as an internal parent-cone
    /// source before building the cone. Default 0.0 preserves the current
    /// planned child instance set unless this axis is explicitly requested.
    #[serde(default = "default_hierarchy_parent_cone_instance_prob")]
    pub hierarchy_parent_cone_instance_prob: f64,
    /// Maximum number of parent-cone helper child instances one hierarchy
    /// parent may instantiate. Default 1 preserves the first landed helper
    /// slice; set to 0 to disable helper insertion even when
    /// `hierarchy_parent_cone_instance_prob` is non-zero.
    #[serde(default = "default_max_parent_cone_instances_per_module")]
    pub max_parent_cone_instances_per_module: u32,
    /// Probability that parent-side hierarchy cones may emit local
    /// parent flops. This applies to parent output cones and
    /// parent-composed child-input cones. Default 0.0 preserves the
    /// current combinational hierarchy unless explicitly requested.
    #[serde(default = "default_hierarchy_parent_flop_prob")]
    pub hierarchy_parent_flop_prob: f64,

    /// When `true`, the generator runs `crate::ir::dedup::dedup_modules`
    /// after `generate_design` finishes assembling the design's
    /// modules. The pass groups modules by the local signature in
    /// `DesignMetrics.canonical_module_signatures` and the resolved child
    /// definitions and parameter bindings. It keeps one definition per
    /// group and rewrites affected instances to reference the survivor.
    /// The top module always survives. The default is `false`.
    /// First slice: `HIERARCHY-AWARE-IDENTITY.4` — see
    /// `docs/tasks/HIERARCHY-AWARE-IDENTITY.md`.
    #[serde(default)]
    pub hierarchy_module_dedup: bool,

    /// When `true`, the generator runs the bounded semantic module
    /// dedup pass after structural module dedup. The pass is narrower
    /// than an arbitrary module-equivalence engine: it only admits
    /// pure combinational, instance-free, concrete non-top modules
    /// with identical emitted data port IDs/widths and <= 12 bits of
    /// total input support. It is effective only under
    /// `identity_mode = node-id` with effective `factorization_level`
    /// `e-graph`; `identity_mode = relaxed` remains the semantic
    /// off-switch. Default `false` preserves existing hierarchy output.
    /// First slice: `HIERARCHY-SEMANTIC-IDENTITY.1`.
    #[serde(default)]
    pub hierarchy_semantic_module_dedup: bool,

    /// When `true`, finalization runs the opt-in bounded bisimulation
    /// flop-merge pass (`crate::ir::compact::merge_bisimilar_flops`,
    /// `IDENTITY-DEEPENING`, decision `0007`) after the exact
    /// `merge_equivalent_flops` pass. It is a greatest-fixpoint partition
    /// refinement that merges flops proven sequentially equivalent *up to
    /// a state correspondence* — for example mutually-recursive registers
    /// whose D-cones reference each other's `Q` — a class the exact
    /// reset-defined self-hold rule provably cannot prove. It is effective
    /// only under `identity_mode = node-id` with effective
    /// `factorization_level` `e-graph`; `identity_mode = relaxed` remains
    /// the semantic off-switch. Resetless flops are excluded (no reset
    /// base case). Proofs reuse the same 12-bit / 128-node / 131072-work
    /// budget as the semantic gate merge; over-budget cones fall back to
    /// structural identity. `default = false` keeps every existing output
    /// byte-identical. Parallel to `hierarchy_module_dedup` /
    /// `hierarchy_semantic_module_dedup`.
    #[serde(default)]
    pub bisimulation_flop_merge: bool,

    /// When `true`, `generate_design` runs the bounded whole-leaf-module
    /// sequential-equivalence dedup pass
    /// (`crate::ir::dedup::dedup_sequential_modules`, `IDENTITY-DEEPENING`,
    /// decision `0008`) after structural and combinational module dedup. It
    /// proves two stateful *flops-only leaf* modules observationally
    /// (sequentially) equivalent via a cross-module bisimulation — the `.2b`
    /// flop-level greatest-fixpoint partition refinement lifted to the disjoint
    /// union of the two modules' flops, primary inputs unified by
    /// `(PortId, width)` — plus bounded output-cone equality under the resulting
    /// quotient, then rewrites instances of one to the other and prunes the
    /// merged-away definition. It is the sequential generalization of
    /// `hierarchy_semantic_module_dedup` (the zero-flop special case) and
    /// retires nothing. Effective only under `identity_mode = node-id` with
    /// effective `factorization_level` `e-graph`; `identity_mode = relaxed`
    /// stays the semantic off-switch. First cut excludes modules with memories,
    /// FSMs, child instances, parameters, packed aggregates, multiple clock
    /// domains, or any resetless flop (no reset base case). Proofs reuse the
    /// 12-bit / 128-node / 131072-work budget; over-budget candidates fail to
    /// merge (never a guess). `default = false` keeps every existing output
    /// byte-identical. Parallel to `hierarchy_module_dedup` /
    /// `hierarchy_semantic_module_dedup` / `bisimulation_flop_merge`.
    #[serde(default)]
    pub hierarchy_sequential_module_dedup: bool,

    /// Phase 5 (parameterization). Probability that a finalized module
    /// is given a single width `parameter` by the post-construction
    /// `crate::ir::param::parameterize_module` pass. The module body
    /// stays concrete at the chosen design width; the `parameter`
    /// declaration defaults to that design width, so a default
    /// instantiation is byte-identical to the pre-Phase-5 module
    /// (valid by construction). `default = 0.0` keeps every existing
    /// output byte-identical. First slice:
    /// `PHASE-5-PARAMETERIZATION.2.1` — see
    /// `docs/tasks/PHASE-5-PARAMETERIZATION.md` and
    /// `DEVELOPMENT_NOTES.md` "Phase 5 parameterization design".
    #[serde(default = "default_width_parameterization_prob")]
    pub width_parameterization_prob: f64,
    /// Type of the generated width parameter declaration.
    #[serde(default)]
    pub width_parameter_type: WidthParameterType,
    /// Spelling of sized integer constants in emitted DUT RTL.
    #[serde(default)]
    pub constant_literal_radix: ConstantLiteralRadix,

    /// Render child width overrides using the declared positional slot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub positional_param_overrides: bool,

    /// Render validated width overrides as scalar defparam statements.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub defparam_overrides: bool,

    /// Put DUT port names in the header and their declarations in the body.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub non_ansi_ports: bool,

    /// Declare ordinary DUT output ports as packed two-state bits.
    #[serde(default)]
    pub two_state_outputs: bool,

    /// Native integer type for ordinary outputs of the matching fixed width.
    #[serde(default)]
    pub integer_output_type: IntegerOutputType,

    /// Spelling of DUT child port associations.
    #[serde(default, skip_serializing_if = "InstanceConnectionStyle::is_named")]
    pub instance_connection_style: InstanceConnectionStyle,

    /// Group adjacent compatible DUT child instances into instance arrays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub instance_arrays: bool,

    /// Package each hierarchical DUT as a single file in directory output.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub group_design_modules: bool,

    /// Render eligible bitwise operations with SystemVerilog gate primitives.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gate_primitives: bool,

    /// Add one empty, portless child to each hierarchical DUT top.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_port_module: bool,

    /// Phase 5b (synthesizable aggregates). Probability that a
    /// finalized, non-parameterized module with an eligible
    /// same-direction data-port group is given a packed-aggregate
    /// emitter projection by the post-construction
    /// `crate::ir::aggregate::annotate_aggregate` pass. Purely an
    /// emitter-surface regrouping; the flat IR body, validators, CSE
    /// keys and `canonical_module_signature` are all unaffected.
    /// `default = 0.0` keeps every existing output byte-identical.
    /// First slice: `PHASE-5B-AGGREGATES.2.1` — see
    /// `docs/tasks/PHASE-5B-AGGREGATES.md` and `DEVELOPMENT_NOTES.md`
    /// "Phase 5b packed-aggregate emitter projection design".
    #[serde(default = "default_aggregate_prob")]
    pub aggregate_prob: f64,

    /// AGGREGATE-ARRAY-PACKING. Conditional on a module being
    /// aggregate-projected (the `aggregate_prob` roll fired), the
    /// probability that a **uniform-width** projected group is rendered
    /// as a packed *array* (`typedef logic [N-1:0][W-1:0] …`) instead
    /// of a packed `struct`. Only takes effect when every projected
    /// group is internally same-width; otherwise the layout falls back
    /// to `StructPacked`. A packed array is LRM-bit-equivalent to the
    /// field concatenation, so this is a faithful, semantically-empty
    /// regrouping — the flat IR body, validators, CSE keys and
    /// `canonical_module_signature` are all unaffected. `default = 0.0`
    /// keeps every existing output byte-identical (always
    /// `StructPacked`). See `docs/tasks/AGGREGATE-ARRAY-PACKING.md`.
    #[serde(default = "default_aggregate_array_prob")]
    pub aggregate_array_prob: f64,

    /// Declare multidimensional packed-array ports directly in the module.
    #[serde(default)]
    pub direct_packed_array_ports: bool,

    /// `SV-VERSION-TARGETING.3b.2` — the first version-distinctive *up-opt*.
    /// Probability, per *proper low-bits* `Slice` gate
    /// (`GateOp::Slice { hi, lo: 0 }` over a non-constant source narrower
    /// than the source), that the emitter renders it via an internal IEEE
    /// 1800-2023 `union soft` overlay (`u.w = src; gate = u.n`) **iff** the
    /// emission target also permits 2023 (`sv_version >= 2023`); below 2023 a
    /// marked gate down-gates to the plain `src[hi:0]` slice. The overlay is
    /// behaviour-preserving (packed-union members are LSB-aligned, so
    /// `u.n == src[hi:0]`) and genuinely 2023 (heterogeneous-width packed-union
    /// members are legal only as `union soft`, §7.3.1). `default = 0.0` keeps
    /// every existing output byte-identical; the marker is an emitter-surface
    /// annotation only, so the flat IR body / validators / CSE keys /
    /// `canonical_module_signature` are unaffected. Orthogonal to
    /// `--sv-version`: needs *both* `> 0.0` *and* a 2023 target to change
    /// output. See decision `0010` + `docs/tasks/SV-VERSION-TARGETING.md`.
    #[serde(default = "default_soft_union_slice_prob")]
    pub soft_union_slice_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION.2b.1` — the first richer-structured
    /// emission surface (decision `0012`). Probability, per qualifying
    /// combinational gate (any non-structured `Node::Gate` with at least one
    /// operand that is not already a `union soft` slice), that the emitter
    /// renders it as a behaviour-preserving combinational `function automatic`
    /// projection: a `<wire>__f` function over the gate's direct operands plus
    /// a call site, instead of the inline `assign <wire> = <op>;`. Marked at
    /// construction time by the post-construction
    /// `crate::ir::function_emit::annotate_function_emit_gates` pass (the
    /// `soft_union`/`aggregate` emit-projection precedent), an emitter-surface
    /// annotation only — the flat IR body, validators, CSE keys and
    /// `canonical_module_signature` are all unaffected, and no new IR node /
    /// no new computed truth is introduced. The function returns exactly the
    /// gate's value, so the projection is valid by construction (rules-first;
    /// never generate-then-filter). `default = 0.0` keeps every existing
    /// output byte-identical. See decision `0012` +
    /// `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_function_emit_prob")]
    pub function_emit_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION.4b` — the second richer-structured
    /// emission surface (decision `0013`). Probability, per qualifying
    /// replication gate (a `GateOp::Concat` of the `{N{x}}` form — `>= 2`
    /// operands that are all the *same* `NodeId`, with a **1-bit lane** — that
    /// is not already marked for the `function automatic` projection), that the
    /// emitter renders it as a behaviour-preserving single-level `generate for`
    /// loop (`genvar <wire>__gi; generate for (...) assign <wire>[gi] = <x>;
    /// endgenerate`) instead of the inline `assign <wire> = {N{x}};`. The
    /// unrolled loop is byte-equivalent to the inline replication. Marked at
    /// construction time by the post-construction
    /// `crate::ir::generate_loop::annotate_generate_loop_gates` pass (the
    /// `function_emit`/`soft_union` emit-projection precedent), an
    /// emitter-surface annotation only — the flat IR body, validators, CSE keys
    /// and `canonical_module_signature` are all unaffected, and no new IR node /
    /// no new computed truth is introduced. Rules-first (the loop wraps an
    /// already-valid replication; never generate-then-filter). `default = 0.0`
    /// keeps every existing output byte-identical. See decision `0013` +
    /// `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_generate_loop_emit_prob")]
    pub generate_loop_emit_prob: f64,

    /// Declare each emitted generate loop iterator in its `for` header.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inline_genvar: bool,

    /// Omit explicit region delimiters around emitted DUT generate constructs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bare_generate: bool,

    /// `STRUCTURED-EMISSION-EXPANSION.6b.1` — the third richer-structured
    /// emission surface (decision `0014`). Probability, per qualifying
    /// combinational gate (the same candidate set as `function_emit_prob` —
    /// any non-structured, non-`Slice` `Node::Gate` with at least one operand
    /// — that is not already marked for the `function automatic` /
    /// `generate for` / `union soft` projections), that the emitter renders it
    /// as a behaviour-preserving combinational `task automatic` projection: a
    /// `<wire>__t` procedural task over the gate's direct operands, called from
    /// an `always_comb` into a `<wire>__tv` output var, with the gate's net
    /// driven `assign <wire> = <wire>__tv;` — instead of the inline
    /// `assign <wire> = <op>;`. The decision `0012` single-gate parallel, but a
    /// procedural `task` rather than a value-returning `function`. Marked at
    /// construction time by the post-construction
    /// `crate::ir::task_emit::annotate_task_emit_gates` pass (the
    /// `function_emit`/`generate_loop`/`soft_union` emit-projection precedent),
    /// an emitter-surface annotation only — the flat IR body, validators, CSE
    /// keys and `canonical_module_signature` are all unaffected, and no new IR
    /// node / no new computed truth is introduced. The task writes exactly the
    /// gate's value, so the projection is valid by construction (rules-first;
    /// never generate-then-filter). `default = 0.0` keeps every existing output
    /// byte-identical. See decision `0014` +
    /// `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_task_emit_prob")]
    pub task_emit_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION.10b` — the fifth richer-structured
    /// emission surface (decision `0016`). Probability, per qualifying
    /// **combinational cone** (a non-structured, non-`Slice` `Node::Gate`
    /// *root* — the same admissible op set as `function_emit_prob` — whose
    /// combinational fan-in, walked to the support-leaf boundary
    /// [primary inputs / flop `Q`s / instance outputs / constants, exactly the
    /// `output_support` boundary], absorbs `>= 1` interior gate; an interior
    /// gate is absorbed only if it is admissible, **used exactly once in the
    /// module**, and not already marked for a sibling projection), that the
    /// emitter renders the whole cone as a single behaviour-preserving
    /// **multi-gate-cone `function automatic`**: a `<root>__cf` function whose
    /// parameters are the cone's boundary leaves, whose body is a topo-ordered
    /// sequence of function-local `logic` temporaries (one per absorbed interior
    /// gate, constants folded inline as literals), and which returns the root;
    /// the use site becomes a call. The decision `0012` single-gate
    /// `function_emit_prob` deepened from one gate to a whole cone — a genuinely
    /// new shape (function-local declarations + a multi-statement procedural
    /// body). Separate from `function_emit_prob` so the shipped single-gate
    /// surface stays byte-identical. Marked at construction time by the
    /// post-construction
    /// `crate::ir::cone_function_emit::annotate_cone_function_gates` pass (the
    /// `function_emit`/`generate_loop`/`task_emit`/`soft_union` emit-projection
    /// precedent), an emitter-surface annotation only — the flat IR body,
    /// validators, CSE keys and `canonical_module_signature` are all unaffected,
    /// and no new IR node / no new computed truth is introduced. The function
    /// returns exactly the cone's value, so the projection is valid by
    /// construction (rules-first; never generate-then-filter). `default = 0.0`
    /// keeps every existing output byte-identical. See decision `0016` +
    /// `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_cone_function_emit_prob")]
    pub cone_function_emit_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION.12b` (decision `0025`). Per-leader
    /// probability that a co-supported **pair** of qualifying combinational gates
    /// (the same admissible candidate set as `task_emit_prob`) is co-emitted as
    /// one multi-output combinational `task automatic`: the pair shares a
    /// non-constant operand (so the deduplicated task has a shared input formal
    /// feeding both outputs) and is mutually fan-in-independent (so the shared
    /// `always_comb` task call is cycle-free). A behaviour-preserving emit-time
    /// projection — no new IR node / no new computed truth, the
    /// `task_emit`/`cone_function` precedent — mutually exclusive with the eight
    /// other per-gate projections (the pass runs after `task_emit`, before
    /// `cone_function`). Separate from `task_emit_prob` so the shipped single-gate
    /// `task` surface stays byte-identical. `default = 0.0` keeps every existing
    /// output byte-identical (rules-first; never generate-then-filter). See
    /// decision `0025` + `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_multi_output_task_emit_prob")]
    pub multi_output_task_emit_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION.15b` (decision `0027`). Per-qualifying-mux
    /// probability that a 2:1 `GateOp::Mux` gate is rendered as a procedural
    /// `always_comb` `if`/`else` projection — `if (<sel>) <wire>__cv = <a>; else
    /// <wire>__cv = <b>;` writing a `<wire>__cv` output var, the gate's net driven
    /// `assign <wire> = <wire>__cv;` — instead of the inline ternary
    /// `assign <wire> = (<sel>) ? (<a>) : (<b>);`. The first procedural-conditional
    /// construct in the lane (none of the six prior surfaces emits a procedural
    /// `if`/`else`). A behaviour-preserving emit-time projection — no new IR node /
    /// no new computed truth, the `task_emit`/`cone_function` precedent — mutually
    /// exclusive with the eight other per-gate projections (the pass runs after
    /// the six before it and excludes their marks; the three after it exclude
    /// these). Separate from `task_emit_prob` so the shipped
    /// surfaces stay byte-identical. `default = 0.0` keeps every existing output
    /// byte-identical (rules-first; never generate-then-filter). See decision
    /// `0027` + `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_mux_if_emit_prob")]
    pub mux_if_emit_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION.17b` (decision `0028`) — the eighth
    /// richer-structured emit surface. Per *qualifying* dynamic-selector
    /// `CaseMux` gate, the probability the emitter re-renders it as a procedural
    /// `always_comb` `if`/`else if` **priority chain** (`if (sel == W'd0) g =
    /// arm_0; else if … else g = D'h0;`) instead of the parallel `case (sel) …
    /// default` statement. Behaviour-preserving (the `case` labels are distinct
    /// constants, so the priority chain == the parallel match); a `CaseMux` is
    /// already an `always_comb`-written `logic` var, so — unlike the seventh
    /// surface's 2:1 `Mux` — no output-var/passthrough is needed, only the block
    /// body swaps. Behaviour-preserving emit-time projection, no new computed
    /// truth (the `mux_if`/`task_emit` precedent) — mutually exclusive with the
    /// eight other per-gate projections (the pass runs after the seven before it
    /// and excludes their marks; the two after it exclude these). Separate from
    /// `mux_if_emit_prob` so the shipped surfaces stay
    /// byte-identical. `default = 0.0` keeps every existing output byte-identical
    /// (rules-first; never generate-then-filter). See decision `0028` +
    /// `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`.
    #[serde(default = "default_case_mux_if_emit_prob")]
    pub case_mux_if_emit_prob: f64,

    /// Per-qualifying `CasezMux` probability of emitting a procedural data
    /// selection chain after a native first-match decoder. The decoder uses
    /// the original `casez` patterns and emits a distinct ordinal per arm.
    /// The chain preserves the four-state wildcard behavior and default value.
    /// This projection is mutually exclusive with the other per-gate projections
    /// and defaults to `0.0`.
    #[serde(default = "default_casez_mux_if_emit_prob")]
    pub casez_mux_if_emit_prob: f64,

    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — the **tenth** richer-structured
    /// emission surface, and the surface `generate_loop_emit_prob` delivered
    /// rendered one level deeper. Probability, per qualifying replication gate
    /// (a `GateOp::Concat` of the `{K{x}}` form — `>= 2` operands that are all
    /// the *same* `NodeId`, result width exactly `K*LW` — whose replication
    /// count `K` **factors** as `A*B` with `A, B >= 2`, and which no sibling
    /// projection has claimed), that the emitter renders it as a
    /// behaviour-preserving **two-level** `generate for` loop
    /// (`genvar <wire>__ngi, <wire>__ngj; generate for (…) for (…) assign
    /// <wire>[ngi*(B*LW) + ngj*LW +: LW] = <x>; endgenerate`) instead of the
    /// inline `assign <wire> = {K{x}};`. Group `ngi*B + ngj` enumerates
    /// `[0, K)` exactly once, so the doubly-unrolled loop is byte-equivalent to
    /// the inline replication; what is new downstream is the **nested generate
    /// region** — two genvars, a generate scope inside a generate scope, and
    /// the hierarchical block names that come with it.
    ///
    /// A **prime** `K` has no two-level rendering and is simply not a
    /// candidate. The candidate set is therefore exactly
    /// `generate_loop_emit_prob`'s intersected with "composite `K`", which is
    /// why the two surfaces are ordered rather than independent: this pass runs
    /// last and excludes every gate the single-level one already claimed.
    ///
    /// Marked at construction time by the post-construction
    /// `crate::ir::nested_generate_loop::annotate_nested_generate_loop_gates`
    /// pass, which runs **last** of the ten projections, an emitter-surface
    /// annotation only — the flat IR body, validators, CSE keys and
    /// `canonical_module_signature` are all unaffected, and no new IR node / no
    /// new computed truth is introduced. Rules-first (the loop wraps an
    /// already-valid replication; never generate-then-filter). `default = 0.0`
    /// keeps every existing output byte-identical. See decision `0105` +
    /// `docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md`.
    #[serde(default = "default_nested_generate_loop_emit_prob")]
    pub nested_generate_loop_emit_prob: f64,

    /// Probability of prefixing an eligible direct case statement with
    /// `unique`. Its explicit labels must be disjoint, and a multi-arm
    /// `casez` selector must be proven unable to produce Z.
    /// A successful roll claims the gate before the priority roll.
    #[serde(default = "default_unique_case_prob")]
    pub unique_case_prob: f64,

    /// Probability of prefixing an eligible direct case statement with
    /// `priority`. Its default arm covers the unmatched selector values.
    /// It is rolled when the gate did not receive `unique`.
    #[serde(default = "default_priority_case_prob")]
    pub priority_case_prob: f64,

    /// Qualifier for retained procedural case-mux chains with disjoint conditions.
    #[serde(default)]
    pub if_chain_qualifier: IfChainQualifier,

    /// Phase 6 (advanced motifs). Probability that the free-standing
    /// single-module lane builds a rules-first inferrable-memory leaf
    /// (`crate::gen::module::build_memory_leaf`) instead of an
    /// ordinary leaf. `memory_form` selects its port timing and layout.
    /// `default = 0.0` keeps every
    /// existing output byte-identical; mutually exclusive with the
    /// Phase 5 width-parameterization lane. First slice:
    /// `PHASE-6-ADVANCED-MOTIFS.2.1b`.
    #[serde(default = "default_memory_prob")]
    pub memory_prob: f64,

    /// Form to emit when `memory_prob` selects a memory leaf.
    #[serde(default, skip_serializing_if = "MemoryForm::is_legacy")]
    pub memory_form: MemoryForm,

    /// Probability of adding width-preserving logic around a selected memory or FSM.
    #[serde(default)]
    pub stateful_cone_prob: f64,

    /// Elaboration form for the output assignments of each emitted DUT module.
    #[serde(default, skip_serializing_if = "OutputGenerateForm::is_direct")]
    pub output_generate_form: OutputGenerateForm,
    /// Spell the output generate selector as an unbased zero or one.
    #[serde(default)]
    pub unbased_output_select: bool,
    /// Drive each DUT output through an equal-width packed union.
    #[serde(default)]
    pub packed_union_output_drives: bool,
    /// Derive output forwarding widths with an elaboration-time `$bits` query.
    #[serde(default)]
    pub output_bits_width: bool,
    /// Declare concrete power table widths in per-module packages.
    #[serde(default)]
    pub package_power_widths: bool,
    /// Emit DUT output assignments through locally defined preprocessor macros.
    #[serde(default)]
    pub output_assignment_macros: bool,
    /// Bundle output assignment macro definitions in a companion SystemVerilog header.
    #[serde(default)]
    pub output_assignment_include: bool,
    /// Scope compilation directives around generated DUT module definitions.
    #[serde(default)]
    pub module_compilation_directives: bool,
    /// Mark the first eligible module-scope gate signal with a synthesis keep attribute.
    #[serde(default)]
    pub keep_gate_signal: bool,

    /// Phase 6 (advanced motifs). Probability that the free-standing
    /// single-module lane builds a rules-first generated-encoding FSM
    /// block (`crate::gen::module::build_fsm_block`) instead of an
    /// ordinary leaf. The block emits the `.3.1`-probed-clean Moore
    /// FSM template (encoding-derived `localparam` state constants +
    /// an async-reset state register + `always_comb` next-state /
    /// Moore-output `case`s). `default = 0.0` keeps every existing
    /// output byte-identical; mutually exclusive with the Phase 5
    /// width-parameterization and Phase 6 memory lanes. Slice:
    /// `PHASE-6-ADVANCED-MOTIFS.3.2b`.
    #[serde(default = "default_fsm_prob")]
    pub fsm_prob: f64,

    /// `CAPABILITY-BREADTH-EXPANSION.2b` (decision `0024`) — given a
    /// generated FSM (rolled by `fsm_prob`), the probability its output
    /// is **Mealy** (a combinational decode over the current state *and*
    /// current input `sel`) rather than **Moore** (state only). The state
    /// register stays Moore-clocked; only the output decode reads `sel`.
    /// `default = 0.0` keeps the Moore path byte-identical; rolled inside
    /// the `fsm_prob` lane so `fsm_prob == 0.0` draws nothing.
    #[serde(default = "default_fsm_mealy_prob")]
    pub fsm_mealy_prob: f64,

    /// Render generated FSM state and next-state variables as an enum.
    #[serde(default)]
    pub fsm_state_enum: bool,

    /// `MULTI-CLOCK-CDC.3b` — per-module roll for the multi-clock
    /// promotion pass. When fired, a second clock domain is added
    /// to the generated module + one flop-driven output is wrapped
    /// in a by-construction synchronizer chain in the new domain.
    /// `default = 0.0` keeps every existing output byte-identical
    /// to pre-`.3b` ANVIL — the load-bearing default-`dut`
    /// book-runnable contract from Phase 9 is preserved.
    #[serde(default = "default_multi_clock_prob")]
    pub multi_clock_prob: f64,

    /// `SIGNOFF-SURFACE-EXPANSION.1` — number of destination-domain
    /// flops in the generated 1-bit CDC synchronizer chain. Default
    /// `2` preserves the existing `MULTI-CLOCK-CDC` behavior
    /// byte-for-byte. Values `>= 3` opt into the N-flop synchronizer
    /// primitive for higher-MTBF CDC stress.
    #[serde(default = "default_cdc_synchronizer_stages")]
    pub cdc_synchronizer_stages: u32,

    // Clocking (Phase 2+)
    pub use_async_reset: bool,

    // How to schedule cone construction across outputs. See
    // `book/src/construction-strategies.md`.
    pub construction_strategy: ConstructionStrategy,

    /// Identity mode — the coarse answer to "what does a NodeId
    /// mean?". Default `node-id` keeps the factorization ladder
    /// live; `relaxed` disables it entirely and forces fresh
    /// NodeIds even when `factorization_level` requests stronger
    /// sharing. Orthogonal to `construction_strategy`.
    #[serde(default)]
    pub identity_mode: IdentityMode,

    /// Target IEEE 1800 SystemVerilog standard for emission
    /// (`SV-VERSION-TARGETING`, decision `0009`). An opt-in capability
    /// gate: **down-gating** guarantees the emitter never emits a
    /// construct newer than the target; **up-opting** (future `.3`) lets a
    /// higher target deliberately emit that standard's distinctive
    /// synthesizable constructs. Default `Sv2012` is the honest floor — the
    /// current emitted subset is 1800-2012-valid, so the default reproduces
    /// today's emission byte-for-byte (`tests/snapshots.rs` untouched) and
    /// down-gating to the floor removes nothing. Orthogonal to
    /// `identity_mode` / `factorization_level`.
    #[serde(default)]
    pub sv_version: SvVersion,

    /// Former pool-growth target, retained for config compatibility.
    /// Generation ignores this value under every strategy.
    pub graph_first_pool_size: u32,

    /// Repeated Add/Mul operand policy. At effective factorization
    /// level `OperandUnique` and above, values below `1.0` require
    /// distinct operands. Set `1.0` to allow repeats such as `x + x`
    /// and `x * x`. At weaker levels, direct Add/Mul gates can repeat
    /// operands at any setting. Range `[0.0, 1.0]`, default `0.0`.
    pub operand_duplication_rate: f64,

    /// Equal-branch mux policy, in `[0.0, 1.0]`. Mux assembly
    /// collapses `s ? x : x` at the default `0.0` and allows it
    /// at positive settings. Generic mux gates can repeat branches
    /// at `1.0`. Larger muxes build their data cones independently.
    pub mux_arm_duplication_rate: f64,

    /// Factorization level — the rung requested within
    /// `identity_mode == node-id`. Default `e-graph` requests the
    /// strongest semantics the build knows how to provide;
    /// `effective()` maps that request to the strongest implemented
    /// layer at or below it (today the bounded `e-graph` fragment).
    /// Lower settings disable individual layers in order. See
    /// `book/src/structural-rules.md` Rule 21b / 21c.
    ///
    /// Fine-grained knobs (`max_ast_instances`,
    /// `operand_duplication_rate`, `mux_arm_duplication_rate`)
    /// remain in effect at their active level; the factorization
    /// level gates whether a layer contributes at all. When
    /// `identity_mode == relaxed`, the effective level is forced
    /// to `none` regardless of this requested rung.
    pub factorization_level: FactorizationLevel,

    /// Maximum number of times a given AST (gate expression /
    /// constant) may be materialised as a named node in one module.
    /// Default 1 → strict uniqueness (CSE): an expression is named
    /// exactly once and every consumer references that single node.
    /// N > 1 → bounded duplication: up to N named copies before
    /// callers are routed to the most-recent existing instance.
    /// `u32::MAX` → effectively no deduplication.
    ///
    /// When debugging it can be useful to raise this knob to see how
    /// much duplication the construction strategies would naturally
    /// produce; for production seed sweeps, leave it at 1.
    pub max_ast_instances: u32,

    /// Construction-time coverage-steering target
    /// (`COVERAGE-STEERED-GENERATION`, decision `0023`). Default empty ⇒
    /// neutral ⇒ DUT byte-identical. Rides alongside the knobs so it is
    /// `--config`-settable and MCP-settable; an empty block is omitted
    /// from serialization,
    /// keeping `--dump-config` / `--introspect` byte-identical when unset.
    #[serde(default, skip_serializing_if = "SteeringConfig::is_empty")]
    pub steering: SteeringConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            seed: 0,
            min_inputs: 2,
            max_inputs: 8,
            min_outputs: 1,
            max_outputs: 4,
            min_width: 1,
            max_width: 32,
            max_depth: 6,
            // Sentinel 0 = unlimited (byte-identical to the historical
            // unbounded behaviour). Opt in to a real cap via --config.
            // (WORKLOAD-MEMORY-SAFETY.3 — previously 1000 but never
            // enforced; enforcing the old default would have changed
            // output for any module exceeding it.)
            max_nodes_per_module: 0,
            // Sentinel 0 = off on both axes: the internal RAM/RSS
            // governor never samples ⇒ byte-identical default path
            // (WORKLOAD-MEMORY-SAFETY.4).
            max_rss_mb: 0,
            ram_abort_pct: 0,
            flop_prob: 0.15,
            share_prob: 0.3,
            min_gate_arity: 2,
            max_gate_arity: 4,
            coefficient_prob: 0.2,
            min_coefficient: 1,
            max_coefficient: 15,
            const_shift_amount_prob: 0.8,
            min_shift_amount: 0,
            max_shift_amount: 7,
            gate_shift_weight: 1,
            const_comparand_prob: 0.3,
            min_comparand: 0,
            max_comparand: 255,
            priority_encoder_prob: 0.05,
            case_mux_prob: 0.05,
            enum_case_outputs: false,
            casez_mux_prob: 0.05,
            for_fold_prob: 0.05,
            dynamic_decision_operand_prob: 0.0,
            slice_read_source_prob: 0.0,
            max_flops_per_module: 32,
            min_mux_arms: 1,
            max_mux_arms: 4,
            flop_qfeedback_prob: 0.5,
            flop_sync_reset_prob: 0.0,
            flop_resetless_prob: 0.0,
            flop_enable_prob: 0.0,
            active_high_reset: false,
            falling_edge_clock: false,
            flop_mux_encoding_prob: 0.5,
            comb_mux_prob: 0.1,
            comb_mux_encoding_prob: 0.5,
            terminal_reuse_prob: 0.3,
            constant_prob: 0.1,
            library_prob: 0.5,
            signed_arithmetic_prob: 0.0,
            guarded_arithmetic_prob: 0.0,
            extended_logic_prob: 0.0,
            bit_query_prob: 0.0,
            gate_bitwise_weight: 3,
            gate_arith_weight: 2,
            gate_struct_weight: 1,
            gate_compare_weight: 1,
            gate_reduce_weight: 1,
            hierarchy_depth: 0,
            num_leaf_modules: 0,
            num_child_instances: 0,
            hierarchy_child_source_mode: HierarchyChildSourceMode::Library,
            min_hierarchy_depth: 0,
            max_hierarchy_depth: 0,
            min_child_instances_per_module: 0,
            max_child_instances_per_module: 0,
            child_instances_per_module_by_depth: BTreeMap::new(),
            hierarchy_sibling_route_prob: 0.35,
            hierarchy_registered_sibling_route_prob:
                default_hierarchy_registered_sibling_route_prob(),
            hierarchy_registered_sibling_mixed_support_prob:
                default_hierarchy_registered_sibling_mixed_support_prob(),
            hierarchy_registered_child_input_cone_prob:
                default_hierarchy_registered_child_input_cone_prob(),
            hierarchy_child_input_cone_prob: default_hierarchy_child_input_cone_prob(),
            hierarchy_parent_cone_instance_prob: default_hierarchy_parent_cone_instance_prob(),
            max_parent_cone_instances_per_module: default_max_parent_cone_instances_per_module(),
            hierarchy_parent_flop_prob: default_hierarchy_parent_flop_prob(),
            hierarchy_module_dedup: false,
            hierarchy_semantic_module_dedup: false,
            bisimulation_flop_merge: false,
            hierarchy_sequential_module_dedup: false,
            width_parameterization_prob: default_width_parameterization_prob(),
            width_parameter_type: WidthParameterType::default(),
            constant_literal_radix: ConstantLiteralRadix::default(),
            positional_param_overrides: false,
            defparam_overrides: false,
            non_ansi_ports: false,
            two_state_outputs: false,
            integer_output_type: IntegerOutputType::default(),
            instance_connection_style: InstanceConnectionStyle::default(),
            instance_arrays: false,
            group_design_modules: false,
            gate_primitives: false,
            no_port_module: false,
            aggregate_prob: default_aggregate_prob(),
            aggregate_array_prob: default_aggregate_array_prob(),
            direct_packed_array_ports: false,
            soft_union_slice_prob: default_soft_union_slice_prob(),
            function_emit_prob: default_function_emit_prob(),
            generate_loop_emit_prob: default_generate_loop_emit_prob(),
            inline_genvar: false,
            bare_generate: false,
            task_emit_prob: default_task_emit_prob(),
            cone_function_emit_prob: default_cone_function_emit_prob(),
            multi_output_task_emit_prob: default_multi_output_task_emit_prob(),
            mux_if_emit_prob: default_mux_if_emit_prob(),
            case_mux_if_emit_prob: default_case_mux_if_emit_prob(),
            casez_mux_if_emit_prob: default_casez_mux_if_emit_prob(),
            nested_generate_loop_emit_prob: default_nested_generate_loop_emit_prob(),
            unique_case_prob: default_unique_case_prob(),
            priority_case_prob: default_priority_case_prob(),
            if_chain_qualifier: IfChainQualifier::default(),
            memory_prob: default_memory_prob(),
            memory_form: MemoryForm::default(),
            stateful_cone_prob: 0.0,
            output_generate_form: OutputGenerateForm::default(),
            unbased_output_select: false,
            packed_union_output_drives: false,
            output_bits_width: false,
            package_power_widths: false,
            output_assignment_macros: false,
            output_assignment_include: false,
            module_compilation_directives: false,
            keep_gate_signal: false,
            fsm_prob: default_fsm_prob(),
            fsm_mealy_prob: default_fsm_mealy_prob(),
            fsm_state_enum: false,
            multi_clock_prob: default_multi_clock_prob(),
            cdc_synchronizer_stages: default_cdc_synchronizer_stages(),
            use_async_reset: true,
            construction_strategy: ConstructionStrategy::Interleaved,
            identity_mode: IdentityMode::NodeId,
            sv_version: SvVersion::Sv2012,
            graph_first_pool_size: 32,
            mux_arm_duplication_rate: 0.0,
            operand_duplication_rate: 0.0,
            factorization_level: FactorizationLevel::EGraph,
            max_ast_instances: 1,
            steering: SteeringConfig::default(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    /// KNOB-ERGONOMICS-AND-PRESETS.2b.1 — `--profile <name>` (or the MCP
    /// `profile` input) named a preset that is not in the `presets()` registry.
    #[error("unknown profile {name:?}; available presets: {available}")]
    UnknownProfile { name: String, available: String },
    #[error("min_inputs ({0}) > max_inputs ({1})")]
    InputRange(u32, u32),
    #[error("min_outputs ({0}) > max_outputs ({1})")]
    OutputRange(u32, u32),
    #[error("min_width ({0}) > max_width ({1})")]
    WidthRange(u32, u32),
    #[error("byte-write memory needs a whole-byte width of at least 16 bits in {0}..={1}")]
    ByteWriteWidthRange(u32, u32),
    #[error("probability {name} ({value}) outside [0.0, 1.0]")]
    Probability { name: &'static str, value: f64 },
    /// COVERAGE-STEERED-GENERATION.2a — a `steering` emphasis weight is
    /// negative or non-finite (decision `0023`). Weights must be finite
    /// and `>= 0.0` (`> 1.0` up-weights, `< 1.0` down-weights, `0.0`
    /// fully suppresses).
    #[error("steering weight {key:?} ({value}) must be finite and >= 0.0")]
    SteeringWeight { key: String, value: f64 },
    /// COVERAGE-STEERED-GENERATION.2c.1 — a `--steer <key>=<weight>` shim named a
    /// `key` that is neither a known knob name nor a known steering category.
    #[error("unknown steer key {key:?}; expected a knob name or a category ({categories})")]
    UnknownSteerKey { key: String, categories: String },
    #[error("max_depth must be >= 1")]
    DepthTooSmall,
    #[error("min_width must be >= 1")]
    WidthTooSmall,
    #[error("invalid mux arms range: min={0}, max={1} (need 1 <= min <= max)")]
    MuxArmsRange(u32, u32),
    #[error("invalid gate arity range: min={0}, max={1} (need 2 <= min <= max)")]
    GateArityRange(u32, u32),
    #[error("invalid coefficient range: min={0}, max={1} (need 1 <= min <= max)")]
    CoefficientRange(u32, u32),
    #[error(
        "hierarchy_depth ({0}) is not supported yet; current Phase 4 slice supports only 0 or 1"
    )]
    HierarchyDepthUnsupported(u32),
    #[error(
        "hierarchy depth range is invalid: min={min}, max={max} (use both zero for leaf-only mode, or 1 <= min <= max)"
    )]
    HierarchyDepthRange { min: u32, max: u32 },
    #[error("hierarchy_depth > 0 requires num_leaf_modules >= 1 (got {0})")]
    HierarchyRequiresLeafModules(u32),
    #[error(
        "hierarchy_child_source_mode={0:?} requires hierarchy mode; the knob is ignored in leaf-only mode"
    )]
    HierarchyChildSourceRequiresHierarchy(HierarchyChildSourceMode),
    #[error(
        "num_child_instances ({0}) requires hierarchy_depth > 0; the knob is ignored in leaf-only mode"
    )]
    ChildInstancesRequireHierarchy(u32),
    #[error(
        "hierarchy_child_source_mode=on-demand in legacy depth-1 wrapper mode requires num_child_instances >= 1"
    )]
    OnDemandWrapperRequiresChildInstances,
    #[error(
        "child instance range is invalid: min={min}, max={max} (use both zero to keep legacy exact-child-count mode, or 1 <= min <= max)"
    )]
    ChildInstancesRange { min: u32, max: u32 },
    #[error(
        "child instance range override for parent depth {depth} is invalid: min={min}, max={max} (need 1 <= min <= max)"
    )]
    ChildInstancesRangeForDepth { depth: u32, min: u32, max: u32 },
    #[error(
        "child instance per-depth overrides require a global child instance range fallback via --min-child-instances-per-module / --max-child-instances-per-module"
    )]
    ChildInstancesByDepthRequireGlobalRange,
    #[error(
        "child instance per-depth override at parent depth {depth} is outside the valid realized internal-depth range [0:{max_parent_depth}] for max_hierarchy_depth {max_hierarchy_depth}"
    )]
    ChildInstancesByDepthOutOfRange {
        depth: u32,
        max_parent_depth: u32,
        max_hierarchy_depth: u32,
    },
    #[error(
        "hierarchy_depth exact knob ({exact}) conflicts with hierarchy depth range [{min}:{max}]"
    )]
    HierarchyDepthConflict { exact: u32, min: u32, max: u32 },
    #[error(
        "num_child_instances exact knob ({exact}) conflicts with child instance range [{min}:{max}]"
    )]
    ChildInstancesConflict { exact: u32, min: u32, max: u32 },
    #[error(
        "num_leaf_modules ({0}) is only valid in legacy exact depth-1 wrapper mode; recursive range mode plans child libraries on demand"
    )]
    LeafLibraryRequiresLegacyHierarchy(u32),
    #[error(
        "num_leaf_modules ({0}) is only valid when hierarchy_child_source_mode=library in legacy exact depth-1 wrapper mode"
    )]
    LeafLibraryRequiresLibrarySourcing(u32),
    #[error("cdc_synchronizer_stages ({0}) must be >= 2")]
    CdcSynchronizerStagesTooSmall(u32),
    #[error("ram_abort_pct ({0}) must be in 0..=100 (0 = off)")]
    RamAbortPctRange(u32),
}

impl Config {
    pub(crate) fn byte_write_word_bytes(&self) -> std::ops::RangeInclusive<u32> {
        self.min_width.max(16).div_ceil(8)..=self.max_width / 8
    }

    /// Effective factorization level after the coarse identity mode
    /// has been applied.
    pub fn effective_factorization_level(&self) -> FactorizationLevel {
        match self.identity_mode {
            IdentityMode::Relaxed => FactorizationLevel::None,
            IdentityMode::NodeId => self.factorization_level.effective(),
        }
    }

    /// Effective number of child instances in the current Phase 4
    /// wrapper slice. `0` preserves the legacy behavior: instantiate
    /// every generated leaf definition exactly once.
    pub fn effective_num_child_instances(&self) -> u32 {
        if self.num_child_instances == 0 {
            self.num_leaf_modules
        } else {
            self.num_child_instances
        }
    }

    pub fn uses_on_demand_child_sourcing(&self) -> bool {
        self.hierarchy_child_source_mode == HierarchyChildSourceMode::OnDemand
    }

    pub fn uses_hierarchy_range_mode(&self) -> bool {
        self.min_hierarchy_depth > 0
            || self.max_hierarchy_depth > 0
            || self.min_child_instances_per_module > 0
            || self.max_child_instances_per_module > 0
            || !self.child_instances_per_module_by_depth.is_empty()
    }

    pub fn effective_hierarchy_depth_range(&self) -> Option<(u32, u32)> {
        if self.uses_hierarchy_range_mode() {
            Some((self.min_hierarchy_depth, self.max_hierarchy_depth))
        } else if self.hierarchy_depth > 0 {
            Some((self.hierarchy_depth, self.hierarchy_depth))
        } else {
            None
        }
    }

    pub fn effective_child_instance_range(&self) -> Option<(u32, u32)> {
        self.effective_hierarchy_depth_range().map(|_| {
            if self.uses_hierarchy_range_mode() {
                (
                    self.min_child_instances_per_module,
                    self.max_child_instances_per_module,
                )
            } else {
                let exact = self.effective_num_child_instances();
                (exact, exact)
            }
        })
    }

    pub fn effective_child_instance_range_for_parent_depth(
        &self,
        parent_depth: u32,
    ) -> Option<(u32, u32)> {
        if self.uses_hierarchy_range_mode() {
            if let Some(range) = self.child_instances_per_module_by_depth.get(&parent_depth) {
                Some((range.min, range.max))
            } else {
                self.effective_child_instance_range()
            }
        } else {
            self.effective_child_instance_range()
        }
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.min_inputs > self.max_inputs {
            return Err(ConfigError::InputRange(self.min_inputs, self.max_inputs));
        }
        if self.min_outputs > self.max_outputs {
            return Err(ConfigError::OutputRange(self.min_outputs, self.max_outputs));
        }
        if self.min_width > self.max_width {
            return Err(ConfigError::WidthRange(self.min_width, self.max_width));
        }
        if self.min_width < 1 {
            return Err(ConfigError::WidthTooSmall);
        }
        if self.memory_prob > 0.0
            && self.memory_form == MemoryForm::ByteWrite
            && self.byte_write_word_bytes().is_empty()
        {
            return Err(ConfigError::ByteWriteWidthRange(
                self.min_width,
                self.max_width,
            ));
        }
        if self.max_depth < 1 {
            return Err(ConfigError::DepthTooSmall);
        }
        if self.min_mux_arms < 1 || self.max_mux_arms < self.min_mux_arms {
            return Err(ConfigError::MuxArmsRange(
                self.min_mux_arms,
                self.max_mux_arms,
            ));
        }
        if self.min_gate_arity < 2 || self.max_gate_arity < self.min_gate_arity {
            return Err(ConfigError::GateArityRange(
                self.min_gate_arity,
                self.max_gate_arity,
            ));
        }
        if self.min_coefficient < 1 || self.max_coefficient < self.min_coefficient {
            return Err(ConfigError::CoefficientRange(
                self.min_coefficient,
                self.max_coefficient,
            ));
        }
        if self.cdc_synchronizer_stages < 2 {
            return Err(ConfigError::CdcSynchronizerStagesTooSmall(
                self.cdc_synchronizer_stages,
            ));
        }
        if self.ram_abort_pct > 100 {
            return Err(ConfigError::RamAbortPctRange(self.ram_abort_pct));
        }
        if self.uses_hierarchy_range_mode() {
            if self.min_hierarchy_depth == 0 || self.max_hierarchy_depth < self.min_hierarchy_depth
            {
                return Err(ConfigError::HierarchyDepthRange {
                    min: self.min_hierarchy_depth,
                    max: self.max_hierarchy_depth,
                });
            }
            if self.min_child_instances_per_module == 0
                || self.max_child_instances_per_module < self.min_child_instances_per_module
            {
                return Err(ConfigError::ChildInstancesRange {
                    min: self.min_child_instances_per_module,
                    max: self.max_child_instances_per_module,
                });
            }
            if !self.child_instances_per_module_by_depth.is_empty()
                && (self.min_child_instances_per_module == 0
                    || self.max_child_instances_per_module == 0)
            {
                return Err(ConfigError::ChildInstancesByDepthRequireGlobalRange);
            }
            let max_parent_depth = self.max_hierarchy_depth - 1;
            for (&depth, range) in &self.child_instances_per_module_by_depth {
                if range.min == 0 || range.max < range.min {
                    return Err(ConfigError::ChildInstancesRangeForDepth {
                        depth,
                        min: range.min,
                        max: range.max,
                    });
                }
                if depth > max_parent_depth {
                    return Err(ConfigError::ChildInstancesByDepthOutOfRange {
                        depth,
                        max_parent_depth,
                        max_hierarchy_depth: self.max_hierarchy_depth,
                    });
                }
            }
            if self.hierarchy_depth > 0 {
                return Err(ConfigError::HierarchyDepthConflict {
                    exact: self.hierarchy_depth,
                    min: self.min_hierarchy_depth,
                    max: self.max_hierarchy_depth,
                });
            }
            if self.num_child_instances > 0 {
                return Err(ConfigError::ChildInstancesConflict {
                    exact: self.num_child_instances,
                    min: self.min_child_instances_per_module,
                    max: self.max_child_instances_per_module,
                });
            }
            if self.num_leaf_modules > 0 {
                return Err(ConfigError::LeafLibraryRequiresLegacyHierarchy(
                    self.num_leaf_modules,
                ));
            }
        } else {
            if self.hierarchy_depth == 0 && self.uses_on_demand_child_sourcing() {
                return Err(ConfigError::HierarchyChildSourceRequiresHierarchy(
                    self.hierarchy_child_source_mode,
                ));
            }
            if self.hierarchy_depth > 1 {
                return Err(ConfigError::HierarchyDepthUnsupported(self.hierarchy_depth));
            }
            if self.hierarchy_depth > 0 {
                if self.uses_on_demand_child_sourcing() {
                    if self.num_leaf_modules > 0 {
                        return Err(ConfigError::LeafLibraryRequiresLibrarySourcing(
                            self.num_leaf_modules,
                        ));
                    }
                    if self.num_child_instances == 0 {
                        return Err(ConfigError::OnDemandWrapperRequiresChildInstances);
                    }
                } else if self.num_leaf_modules < 1 {
                    return Err(ConfigError::HierarchyRequiresLeafModules(
                        self.num_leaf_modules,
                    ));
                }
            }
            if self.hierarchy_depth == 0 && self.num_child_instances > 0 {
                return Err(ConfigError::ChildInstancesRequireHierarchy(
                    self.num_child_instances,
                ));
            }
        }
        for (name, value) in [
            ("flop_prob", self.flop_prob),
            ("share_prob", self.share_prob),
            ("terminal_reuse_prob", self.terminal_reuse_prob),
            ("constant_prob", self.constant_prob),
            ("library_prob", self.library_prob),
            ("signed_arithmetic_prob", self.signed_arithmetic_prob),
            ("guarded_arithmetic_prob", self.guarded_arithmetic_prob),
            ("extended_logic_prob", self.extended_logic_prob),
            ("bit_query_prob", self.bit_query_prob),
            ("flop_qfeedback_prob", self.flop_qfeedback_prob),
            ("flop_sync_reset_prob", self.flop_sync_reset_prob),
            ("flop_resetless_prob", self.flop_resetless_prob),
            ("flop_enable_prob", self.flop_enable_prob),
            ("flop_mux_encoding_prob", self.flop_mux_encoding_prob),
            ("comb_mux_prob", self.comb_mux_prob),
            ("comb_mux_encoding_prob", self.comb_mux_encoding_prob),
            ("coefficient_prob", self.coefficient_prob),
            ("const_shift_amount_prob", self.const_shift_amount_prob),
            ("const_comparand_prob", self.const_comparand_prob),
            ("priority_encoder_prob", self.priority_encoder_prob),
            ("case_mux_prob", self.case_mux_prob),
            ("casez_mux_prob", self.casez_mux_prob),
            ("for_fold_prob", self.for_fold_prob),
            (
                "dynamic_decision_operand_prob",
                self.dynamic_decision_operand_prob,
            ),
            ("slice_read_source_prob", self.slice_read_source_prob),
            (
                "hierarchy_sibling_route_prob",
                self.hierarchy_sibling_route_prob,
            ),
            (
                "hierarchy_registered_sibling_route_prob",
                self.hierarchy_registered_sibling_route_prob,
            ),
            (
                "hierarchy_registered_sibling_mixed_support_prob",
                self.hierarchy_registered_sibling_mixed_support_prob,
            ),
            (
                "hierarchy_registered_child_input_cone_prob",
                self.hierarchy_registered_child_input_cone_prob,
            ),
            (
                "hierarchy_child_input_cone_prob",
                self.hierarchy_child_input_cone_prob,
            ),
            (
                "hierarchy_parent_cone_instance_prob",
                self.hierarchy_parent_cone_instance_prob,
            ),
            (
                "hierarchy_parent_flop_prob",
                self.hierarchy_parent_flop_prob,
            ),
            ("mux_arm_duplication_rate", self.mux_arm_duplication_rate),
            ("operand_duplication_rate", self.operand_duplication_rate),
            (
                "width_parameterization_prob",
                self.width_parameterization_prob,
            ),
            ("aggregate_prob", self.aggregate_prob),
            ("aggregate_array_prob", self.aggregate_array_prob),
            ("soft_union_slice_prob", self.soft_union_slice_prob),
            ("function_emit_prob", self.function_emit_prob),
            ("generate_loop_emit_prob", self.generate_loop_emit_prob),
            ("task_emit_prob", self.task_emit_prob),
            ("cone_function_emit_prob", self.cone_function_emit_prob),
            (
                "multi_output_task_emit_prob",
                self.multi_output_task_emit_prob,
            ),
            ("mux_if_emit_prob", self.mux_if_emit_prob),
            ("case_mux_if_emit_prob", self.case_mux_if_emit_prob),
            ("casez_mux_if_emit_prob", self.casez_mux_if_emit_prob),
            (
                "nested_generate_loop_emit_prob",
                self.nested_generate_loop_emit_prob,
            ),
            ("unique_case_prob", self.unique_case_prob),
            ("priority_case_prob", self.priority_case_prob),
            ("memory_prob", self.memory_prob),
            ("stateful_cone_prob", self.stateful_cone_prob),
            ("fsm_prob", self.fsm_prob),
            ("fsm_mealy_prob", self.fsm_mealy_prob),
            ("multi_clock_prob", self.multi_clock_prob),
        ] {
            if !(0.0..=1.0).contains(&value) {
                return Err(ConfigError::Probability { name, value });
            }
        }
        self.steering.validate()?;
        Ok(())
    }

    pub fn apply_cli_overrides(&mut self, o: &Overrides) {
        if let Some(v) = o.min_inputs {
            self.min_inputs = v;
        }
        if let Some(v) = o.max_inputs {
            self.max_inputs = v;
        }
        if let Some(v) = o.min_outputs {
            self.min_outputs = v;
        }
        if let Some(v) = o.max_outputs {
            self.max_outputs = v;
        }
        if let Some(v) = o.min_width {
            self.min_width = v;
        }
        if let Some(v) = o.max_width {
            self.max_width = v;
        }
        if let Some(v) = o.max_depth {
            self.max_depth = v;
        }
        if let Some(v) = o.terminal_reuse_prob {
            self.terminal_reuse_prob = v;
        }
        if let Some(v) = o.constant_prob {
            self.constant_prob = v;
        }
        if let Some(v) = o.signed_arithmetic_prob {
            self.signed_arithmetic_prob = v;
        }
        if let Some(v) = o.guarded_arithmetic_prob {
            self.guarded_arithmetic_prob = v;
        }
        if let Some(v) = o.extended_logic_prob {
            self.extended_logic_prob = v;
        }
        if let Some(v) = o.bit_query_prob {
            self.bit_query_prob = v;
        }
        if let Some(v) = o.flop_prob {
            self.flop_prob = v;
        }
        if let Some(v) = o.share_prob {
            self.share_prob = v;
        }
        if let Some(v) = o.max_flops_per_module {
            self.max_flops_per_module = v;
        }
        if let Some(v) = o.min_mux_arms {
            self.min_mux_arms = v;
        }
        if let Some(v) = o.max_mux_arms {
            self.max_mux_arms = v;
        }
        if let Some(v) = o.flop_qfeedback_prob {
            self.flop_qfeedback_prob = v;
        }
        if let Some(v) = o.flop_sync_reset_prob {
            self.flop_sync_reset_prob = v;
        }
        if let Some(v) = o.flop_resetless_prob {
            self.flop_resetless_prob = v;
        }
        if let Some(v) = o.flop_enable_prob {
            self.flop_enable_prob = v;
        }
        if let Some(v) = o.active_high_reset {
            self.active_high_reset = v;
        }
        if let Some(v) = o.falling_edge_clock {
            self.falling_edge_clock = v;
        }
        if let Some(v) = o.flop_mux_encoding_prob {
            self.flop_mux_encoding_prob = v;
        }
        if let Some(v) = o.min_gate_arity {
            self.min_gate_arity = v;
        }
        if let Some(v) = o.max_gate_arity {
            self.max_gate_arity = v;
        }
        if let Some(v) = o.comb_mux_prob {
            self.comb_mux_prob = v;
        }
        if let Some(v) = o.comb_mux_encoding_prob {
            self.comb_mux_encoding_prob = v;
        }
        if let Some(v) = o.construction_strategy {
            self.construction_strategy = v;
        }
        if let Some(v) = o.identity_mode {
            self.identity_mode = v;
        }
        if let Some(v) = o.sv_version {
            self.sv_version = v;
        }
        if let Some(v) = o.graph_first_pool_size {
            self.graph_first_pool_size = v;
        }
        if let Some(v) = o.coefficient_prob {
            self.coefficient_prob = v;
        }
        if let Some(v) = o.min_coefficient {
            self.min_coefficient = v;
        }
        if let Some(v) = o.max_coefficient {
            self.max_coefficient = v;
        }
        if let Some(v) = o.const_shift_amount_prob {
            self.const_shift_amount_prob = v;
        }
        if let Some(v) = o.gate_bitwise_weight {
            self.gate_bitwise_weight = v;
        }
        if let Some(v) = o.gate_arith_weight {
            self.gate_arith_weight = v;
        }
        if let Some(v) = o.gate_struct_weight {
            self.gate_struct_weight = v;
        }
        if let Some(v) = o.gate_compare_weight {
            self.gate_compare_weight = v;
        }
        if let Some(v) = o.gate_reduce_weight {
            self.gate_reduce_weight = v;
        }
        if let Some(v) = o.min_shift_amount {
            self.min_shift_amount = v;
        }
        if let Some(v) = o.max_shift_amount {
            self.max_shift_amount = v;
        }
        if let Some(v) = o.gate_shift_weight {
            self.gate_shift_weight = v;
        }
        if let Some(v) = o.const_comparand_prob {
            self.const_comparand_prob = v;
        }
        if let Some(v) = o.min_comparand {
            self.min_comparand = v;
        }
        if let Some(v) = o.max_comparand {
            self.max_comparand = v;
        }
        if let Some(v) = o.priority_encoder_prob {
            self.priority_encoder_prob = v;
        }
        if let Some(v) = o.case_mux_prob {
            self.case_mux_prob = v;
        }
        if let Some(v) = o.enum_case_outputs {
            self.enum_case_outputs = v;
        }
        if let Some(v) = o.casez_mux_prob {
            self.casez_mux_prob = v;
        }
        if let Some(v) = o.for_fold_prob {
            self.for_fold_prob = v;
        }
        if let Some(v) = o.dynamic_decision_operand_prob {
            self.dynamic_decision_operand_prob = v;
        }
        if let Some(v) = o.slice_read_source_prob {
            self.slice_read_source_prob = v;
        }
        if let Some(v) = o.max_ast_instances {
            self.max_ast_instances = v;
        }
        if let Some(v) = o.mux_arm_duplication_rate {
            self.mux_arm_duplication_rate = v;
        }
        if let Some(v) = o.operand_duplication_rate {
            self.operand_duplication_rate = v;
        }
        if let Some(v) = o.factorization_level {
            self.factorization_level = v;
        }
        if let Some(v) = o.hierarchy_depth {
            self.hierarchy_depth = v;
        }
        if let Some(v) = o.num_leaf_modules {
            self.num_leaf_modules = v;
        }
        if let Some(v) = o.num_child_instances {
            self.num_child_instances = v;
        }
        if let Some(v) = o.hierarchy_child_source_mode {
            self.hierarchy_child_source_mode = v;
        }
        if let Some(v) = o.min_hierarchy_depth {
            self.min_hierarchy_depth = v;
        }
        if let Some(v) = o.max_hierarchy_depth {
            self.max_hierarchy_depth = v;
        }
        if let Some(v) = o.min_child_instances_per_module {
            self.min_child_instances_per_module = v;
        }
        if let Some(v) = o.max_child_instances_per_module {
            self.max_child_instances_per_module = v;
        }
        if let Some(v) = &o.child_instances_per_module_by_depth {
            self.child_instances_per_module_by_depth = v.clone();
        }
        if let Some(v) = o.hierarchy_sibling_route_prob {
            self.hierarchy_sibling_route_prob = v;
        }
        if let Some(v) = o.hierarchy_registered_sibling_route_prob {
            self.hierarchy_registered_sibling_route_prob = v;
        }
        if let Some(v) = o.hierarchy_registered_sibling_mixed_support_prob {
            self.hierarchy_registered_sibling_mixed_support_prob = v;
        }
        if let Some(v) = o.hierarchy_registered_child_input_cone_prob {
            self.hierarchy_registered_child_input_cone_prob = v;
        }
        if let Some(v) = o.hierarchy_child_input_cone_prob {
            self.hierarchy_child_input_cone_prob = v;
        }
        if let Some(v) = o.hierarchy_parent_cone_instance_prob {
            self.hierarchy_parent_cone_instance_prob = v;
        }
        if let Some(v) = o.max_parent_cone_instances_per_module {
            self.max_parent_cone_instances_per_module = v;
        }
        if let Some(v) = o.hierarchy_parent_flop_prob {
            self.hierarchy_parent_flop_prob = v;
        }
        if let Some(v) = o.max_rss_mb {
            self.max_rss_mb = v;
        }
        if let Some(v) = o.ram_abort_pct {
            self.ram_abort_pct = v;
        }
        // KNOB-ERGONOMICS-AND-PRESETS.2b.1 — the 16 promoted knobs.
        if let Some(v) = o.function_emit_prob {
            self.function_emit_prob = v;
        }
        if let Some(v) = o.generate_loop_emit_prob {
            self.generate_loop_emit_prob = v;
        }
        if let Some(v) = o.inline_genvar {
            self.inline_genvar = v;
        }
        if let Some(v) = o.bare_generate {
            self.bare_generate = v;
        }
        if let Some(v) = o.task_emit_prob {
            self.task_emit_prob = v;
        }
        if let Some(v) = o.cone_function_emit_prob {
            self.cone_function_emit_prob = v;
        }
        if let Some(v) = o.multi_output_task_emit_prob {
            self.multi_output_task_emit_prob = v;
        }
        if let Some(v) = o.mux_if_emit_prob {
            self.mux_if_emit_prob = v;
        }
        if let Some(v) = o.case_mux_if_emit_prob {
            self.case_mux_if_emit_prob = v;
        }
        if let Some(v) = o.casez_mux_if_emit_prob {
            self.casez_mux_if_emit_prob = v;
        }
        if let Some(v) = o.nested_generate_loop_emit_prob {
            self.nested_generate_loop_emit_prob = v;
        }
        if let Some(v) = o.unique_case_prob {
            self.unique_case_prob = v;
        }
        if let Some(v) = o.priority_case_prob {
            self.priority_case_prob = v;
        }
        if let Some(v) = o.if_chain_qualifier {
            self.if_chain_qualifier = v;
        }
        if let Some(v) = o.soft_union_slice_prob {
            self.soft_union_slice_prob = v;
        }
        if let Some(v) = o.width_parameterization_prob {
            self.width_parameterization_prob = v;
        }
        if let Some(v) = o.width_parameter_type {
            self.width_parameter_type = v;
        }
        if let Some(v) = o.constant_literal_radix {
            self.constant_literal_radix = v;
        }
        if let Some(v) = o.positional_param_overrides {
            self.positional_param_overrides = v;
        }
        if let Some(v) = o.defparam_overrides {
            self.defparam_overrides = v;
        }
        if let Some(v) = o.non_ansi_ports {
            self.non_ansi_ports = v;
        }
        if let Some(v) = o.two_state_outputs {
            self.two_state_outputs = v;
        }
        if let Some(v) = o.integer_output_type {
            self.integer_output_type = v;
        }
        if let Some(v) = o.instance_connection_style {
            self.instance_connection_style = v;
        }
        if let Some(v) = o.instance_arrays {
            self.instance_arrays = v;
        }
        if let Some(v) = o.group_design_modules {
            self.group_design_modules = v;
        }
        if let Some(v) = o.gate_primitives {
            self.gate_primitives = v;
        }
        if let Some(v) = o.no_port_module {
            self.no_port_module = v;
        }
        if let Some(v) = o.aggregate_prob {
            self.aggregate_prob = v;
        }
        if let Some(v) = o.aggregate_array_prob {
            self.aggregate_array_prob = v;
        }
        if let Some(v) = o.direct_packed_array_ports {
            self.direct_packed_array_ports = v;
        }
        if let Some(v) = o.memory_prob {
            self.memory_prob = v;
        }
        if let Some(v) = o.memory_form {
            self.memory_form = v;
        }
        if let Some(v) = o.stateful_cone_prob {
            self.stateful_cone_prob = v;
        }
        if let Some(v) = o.output_generate_form {
            self.output_generate_form = v;
        }
        if let Some(v) = o.unbased_output_select {
            self.unbased_output_select = v;
        }
        if let Some(v) = o.packed_union_output_drives {
            self.packed_union_output_drives = v;
        }
        if let Some(v) = o.output_bits_width {
            self.output_bits_width = v;
        }
        if let Some(v) = o.package_power_widths {
            self.package_power_widths = v;
        }
        if let Some(v) = o.output_assignment_macros {
            self.output_assignment_macros = v;
        }
        if let Some(v) = o.output_assignment_include {
            self.output_assignment_include = v;
        }
        if let Some(v) = o.module_compilation_directives {
            self.module_compilation_directives = v;
        }
        if let Some(v) = o.keep_gate_signal {
            self.keep_gate_signal = v;
        }
        if let Some(v) = o.fsm_prob {
            self.fsm_prob = v;
        }
        if let Some(v) = o.fsm_mealy_prob {
            self.fsm_mealy_prob = v;
        }
        if let Some(v) = o.fsm_state_enum {
            self.fsm_state_enum = v;
        }
        if let Some(v) = o.multi_clock_prob {
            self.multi_clock_prob = v;
        }
        if let Some(v) = o.cdc_synchronizer_stages {
            self.cdc_synchronizer_stages = v;
        }
        if let Some(v) = o.hierarchy_module_dedup {
            self.hierarchy_module_dedup = v;
        }
        if let Some(v) = o.hierarchy_semantic_module_dedup {
            self.hierarchy_semantic_module_dedup = v;
        }
        if let Some(v) = o.hierarchy_sequential_module_dedup {
            self.hierarchy_sequential_module_dedup = v;
        }
        if let Some(v) = o.bisimulation_flop_merge {
            self.bisimulation_flop_merge = v;
        }
    }
}

// `Serialize` (KNOB-ERGONOMICS-AND-PRESETS.2b.2a) lets a preset's override
// bundle be projected for the `anvil://catalog/presets` resource (decision
// `0017` queryability). All fields are `Option`; the catalog filters the
// `null` (unset) entries so a preset shows only the knobs it actually sets.
#[derive(Debug, Default, Serialize)]
pub struct Overrides {
    pub min_inputs: Option<u32>,
    pub max_inputs: Option<u32>,
    pub min_outputs: Option<u32>,
    pub max_outputs: Option<u32>,
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub max_depth: Option<u32>,
    pub terminal_reuse_prob: Option<f64>,
    pub constant_prob: Option<f64>,
    pub signed_arithmetic_prob: Option<f64>,
    pub guarded_arithmetic_prob: Option<f64>,
    pub extended_logic_prob: Option<f64>,
    pub bit_query_prob: Option<f64>,
    pub flop_prob: Option<f64>,
    pub share_prob: Option<f64>,
    pub max_flops_per_module: Option<u32>,
    pub min_mux_arms: Option<u32>,
    pub max_mux_arms: Option<u32>,
    pub flop_qfeedback_prob: Option<f64>,
    pub flop_sync_reset_prob: Option<f64>,
    pub flop_resetless_prob: Option<f64>,
    pub flop_enable_prob: Option<f64>,
    pub active_high_reset: Option<bool>,
    pub falling_edge_clock: Option<bool>,
    pub flop_mux_encoding_prob: Option<f64>,
    pub min_gate_arity: Option<u32>,
    pub max_gate_arity: Option<u32>,
    pub comb_mux_prob: Option<f64>,
    pub comb_mux_encoding_prob: Option<f64>,
    pub construction_strategy: Option<ConstructionStrategy>,
    pub identity_mode: Option<IdentityMode>,
    pub sv_version: Option<SvVersion>,
    pub graph_first_pool_size: Option<u32>,
    pub coefficient_prob: Option<f64>,
    pub min_coefficient: Option<u32>,
    pub max_coefficient: Option<u32>,
    pub const_shift_amount_prob: Option<f64>,
    pub gate_bitwise_weight: Option<u32>,
    pub gate_arith_weight: Option<u32>,
    pub gate_struct_weight: Option<u32>,
    pub gate_compare_weight: Option<u32>,
    pub gate_reduce_weight: Option<u32>,
    pub min_shift_amount: Option<u32>,
    pub max_shift_amount: Option<u32>,
    pub gate_shift_weight: Option<u32>,
    pub const_comparand_prob: Option<f64>,
    pub min_comparand: Option<u32>,
    pub max_comparand: Option<u32>,
    pub priority_encoder_prob: Option<f64>,
    pub case_mux_prob: Option<f64>,
    pub enum_case_outputs: Option<bool>,
    pub casez_mux_prob: Option<f64>,
    pub for_fold_prob: Option<f64>,
    pub dynamic_decision_operand_prob: Option<f64>,
    pub slice_read_source_prob: Option<f64>,
    pub max_ast_instances: Option<u32>,
    pub mux_arm_duplication_rate: Option<f64>,
    pub operand_duplication_rate: Option<f64>,
    pub factorization_level: Option<FactorizationLevel>,
    pub hierarchy_depth: Option<u32>,
    pub num_leaf_modules: Option<u32>,
    pub num_child_instances: Option<u32>,
    pub hierarchy_child_source_mode: Option<HierarchyChildSourceMode>,
    pub min_hierarchy_depth: Option<u32>,
    pub max_hierarchy_depth: Option<u32>,
    pub min_child_instances_per_module: Option<u32>,
    pub max_child_instances_per_module: Option<u32>,
    pub child_instances_per_module_by_depth: Option<BTreeMap<u32, CountRange>>,
    pub hierarchy_sibling_route_prob: Option<f64>,
    pub hierarchy_registered_sibling_route_prob: Option<f64>,
    pub hierarchy_registered_sibling_mixed_support_prob: Option<f64>,
    pub hierarchy_registered_child_input_cone_prob: Option<f64>,
    pub hierarchy_child_input_cone_prob: Option<f64>,
    pub hierarchy_parent_cone_instance_prob: Option<f64>,
    pub max_parent_cone_instances_per_module: Option<u32>,
    pub hierarchy_parent_flop_prob: Option<f64>,
    pub max_rss_mb: Option<u64>,
    pub ram_abort_pct: Option<u32>,
    // KNOB-ERGONOMICS-AND-PRESETS.2b.1 — the 16 previously-config-file-only
    // knobs promoted to CLI flags (decision `0021`). All `Option`, so an unset
    // flag never clobbers a preset or a `--config` base (explicit-beats-preset).
    pub function_emit_prob: Option<f64>,
    pub generate_loop_emit_prob: Option<f64>,
    pub inline_genvar: Option<bool>,
    pub bare_generate: Option<bool>,
    pub task_emit_prob: Option<f64>,
    pub cone_function_emit_prob: Option<f64>,
    pub multi_output_task_emit_prob: Option<f64>,
    pub mux_if_emit_prob: Option<f64>,
    pub case_mux_if_emit_prob: Option<f64>,
    pub casez_mux_if_emit_prob: Option<f64>,
    pub nested_generate_loop_emit_prob: Option<f64>,
    pub unique_case_prob: Option<f64>,
    pub priority_case_prob: Option<f64>,
    pub if_chain_qualifier: Option<IfChainQualifier>,
    pub soft_union_slice_prob: Option<f64>,
    pub width_parameterization_prob: Option<f64>,
    pub width_parameter_type: Option<WidthParameterType>,
    pub constant_literal_radix: Option<ConstantLiteralRadix>,
    pub positional_param_overrides: Option<bool>,
    pub defparam_overrides: Option<bool>,
    pub non_ansi_ports: Option<bool>,
    pub two_state_outputs: Option<bool>,
    pub integer_output_type: Option<IntegerOutputType>,
    pub instance_connection_style: Option<InstanceConnectionStyle>,
    pub instance_arrays: Option<bool>,
    pub group_design_modules: Option<bool>,
    pub gate_primitives: Option<bool>,
    pub no_port_module: Option<bool>,
    pub aggregate_prob: Option<f64>,
    pub aggregate_array_prob: Option<f64>,
    pub direct_packed_array_ports: Option<bool>,
    pub memory_prob: Option<f64>,
    pub memory_form: Option<MemoryForm>,
    pub stateful_cone_prob: Option<f64>,
    pub output_generate_form: Option<OutputGenerateForm>,
    pub unbased_output_select: Option<bool>,
    pub packed_union_output_drives: Option<bool>,
    pub output_bits_width: Option<bool>,
    pub package_power_widths: Option<bool>,
    pub output_assignment_macros: Option<bool>,
    pub output_assignment_include: Option<bool>,
    pub module_compilation_directives: Option<bool>,
    pub keep_gate_signal: Option<bool>,
    pub fsm_prob: Option<f64>,
    pub fsm_mealy_prob: Option<f64>,
    pub fsm_state_enum: Option<bool>,
    pub multi_clock_prob: Option<f64>,
    pub cdc_synchronizer_stages: Option<u32>,
    pub hierarchy_module_dedup: Option<bool>,
    pub hierarchy_semantic_module_dedup: Option<bool>,
    pub hierarchy_sequential_module_dedup: Option<bool>,
    pub bisimulation_flop_merge: Option<bool>,
    /// COVERAGE-STEERED-GENERATION.2c.1 — `--steer <key>=<weight>` pairs (already
    /// split into `(key, weight)`). Applied last in [`resolve_config`] into
    /// `Config.steering` via [`SteeringConfig::set_weight`], which classifies each
    /// key as a knob name or a steering category. Empty by default ⇒ no steering
    /// ⇒ DUT byte-identical. Not a single-value `Option` like the other overrides
    /// because `--steer` is repeatable (one pair per occurrence).
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub steer: Vec<(String, f64)>,
}

/// A curated `--profile` preset (`KNOB-ERGONOMICS-AND-PRESETS.2b.1`, decision
/// [`0021`]). A preset is a **named bundle of partial knob overrides** — which is
/// exactly what [`Overrides`] already is — so applying a preset reuses the one
/// [`Config::apply_cli_overrides`] applier (no second partial-config type). The
/// [`presets`] table is the single source of truth (enumerable, not opaque
/// closures, so it is API-queryable in `.2b.2`).
#[derive(Debug)]
pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub overrides: Overrides,
}

/// The shared probability every non-version-gated emit-projection gets under the
/// `structured-emission-max` preset (`EMIT-SURFACE-INTERACTION-GATE.2`, decision
/// `0032` — `docs/decisions/0032-emit-surface-interaction-gate.md`, relative to
/// the repository root).
///
/// **Why an intermediate value and not `1.0`.** The ten emit-projections are
/// mutually exclusive on a gate and run in a fixed order, so under saturation
/// *probability is priority, not intensity*: at `1.0`, `function_emit` (second in
/// the chain) claims every admissible gate — a superset of `generate_loop`'s
/// `{N{x}}` `Concat`s, `task_emit`'s candidates, `multi_output_task`'s members,
/// `cone_function`'s roots and interiors, and `mux_if`'s 2:1 `Mux`es — and each
/// later pass correctly finds nothing left. Measured: the pre-`0032` preset set
/// four surfaces to `1.0` and emitted **one**; all eight at `1.0` emits **three**.
///
/// `0.25` is calibrated by **max-min**: it maximises the *least-represented*
/// surface's emitted count (mean per-seed minimum across the eight surfaces over
/// seeds 1–5 is `73.8`, versus `51.4` / `70.2` / `37.0` at `0.15` / `0.35` /
/// `0.50`). At this value a single module typically carries all eight surfaces at
/// once, downstream-clean across Verilator + both Yosys modes + Icarus.
///
/// **The tenth surface joined at `STRUCTURED-EMISSION-EXPANSION-2.1b.1`**, at
/// this same shared value and never at `1.0`. The two numbers above are `0032`'s
/// measurement over **eight** surfaces and are left exactly as measured.
///
/// **THE RECALIBRATION OVER NINE RAN AT `STRUCTURED-EMISSION-EXPANSION-2.1b.4`
/// (`2026-08-27`) AND `0.25` STANDS — but the criterion, not the number, is what
/// the run was about.** Re-runnable:
/// `python3 scripts/structured_emission_max_calibration.py`, whose `--control`
/// reproduces `0032`'s published table exactly before any new figure is read off
/// it. Three findings, each measured over **20** matched seeds:
///
/// 1. **`0.30` scores higher than `0.25` on both criteria and is not separable
///    from it.** Paired over the same seeds: `+4.45` on the eight-surface floor
///    (`t = +1.85`, 4 of 20 seeds *worse*) and `+1.20` on the nine (`t = +2.07`,
///    5 worse, 4 tied). **The two criteria then part company, and the first
///    published version of this note said only the first half.** On the
///    **eight**-surface floor every *other* grid point **is** separated from
///    `0.30` (`|t| = 3.15 … 7.98`), so that criterion discriminates and simply
///    does not discriminate here. On the **nine**-surface floor **nothing is
///    separated**: `|t| = 1.21 / 1.82 / 2.63` against `0.20` / `0.35` / `0.40`,
///    two of them *below* the `2.07` that made `0.25` "not separable". So the
///    nine-surface max-min does not select a grid point **at all** — a sharper
///    form of finding 2, not a weaker one. Either way, moving a shipped constant
///    on a difference its own experiment cannot separate is fitting to a sample.
///    `0032` stepped over `0.30`; the honest statement is that the useful band is
///    `0.25`–`0.30`. Re-runnable:
///    `scripts/structured_emission_max_calibration.py --paired 0.30`
///    (add `--control` for the eight-surface column).
/// 2. **On nine surfaces the max-min stops measuring a probability trade-off.**
///    The floor is pinned by `nested_generate_loop` at *every* grid point, and
///    that surface's isolated ceiling — its knob alone at `1.0` under this
///    preset's shape — is **60.0** against **350.4** for the next smallest and
///    **4,055.0** for the largest. `0032`'s criterion trades probability between
///    surfaces with comparable pools; no `p` closes a **5.8×** population gap, and
///    the nine-surface floor accordingly wanders between `4.5` and `6.0` across
///    the whole grid.
/// 3. **Part of that gap is pool competition, measured rather than argued.**
///    `--silence generate_loop_emit_prob` roughly **doubles** the nested floor
///    (`3.6 → 6.6` at `0.25`) — the two `generate` surfaces share one candidate
///    set and the single-level pass rolls first. The rest is population.
///
/// **What the preset's description may now claim, because it was measured:** at
/// `0.25`, **all nine** non-version-gated surfaces fire in one module on **20 of
/// 20** seeds (the nine-surface per-seed minimum is never `0`). `0.20` and `0.40`
/// each starve a surface to zero on one seed; `0.25`, `0.30` and `0.35` do not.
pub const STRUCTURED_EMISSION_MAX_PROB: f64 = 0.25;

/// The shared selector-block probability the `structured-emission-max` preset
/// applies to `comb_mux_prob` / `case_mux_prob` / `casez_mux_prob` so the three
/// procedural surfaces (`mux_if` / `case_mux_if` / `casez_mux_if`) have candidate
/// gates to project. At the defaults (`0.1` / `0.05` / `0.05`) they would fire
/// only by chance.
pub const STRUCTURED_EMISSION_MAX_SELECTOR_PROB: f64 = 0.35;

/// The curated preset registry (the single source of truth). Deterministic; no
/// randomness. Each preset only sets **existing** knobs — it introduces no new
/// generator behaviour — so a preset is an opt-in re-shaping, and *not* selecting
/// one keeps DUT output byte-identical.
pub fn presets() -> Vec<Preset> {
    vec![
        Preset {
            name: "arithmetic-heavy",
            description: "Datapath bias: heavier arithmetic gate selection, wider \
                          operators, more linear-combination coefficients and \
                          constant comparands.",
            overrides: Overrides {
                gate_arith_weight: Some(6),
                gate_bitwise_weight: Some(1),
                max_gate_arity: Some(6),
                coefficient_prob: Some(0.6),
                const_comparand_prob: Some(0.6),
                ..Default::default()
            },
        },
        Preset {
            name: "deep-hierarchy",
            description: "Bounded recursive hierarchy (depth 2..=3, 2..=3 children \
                          per parent) with sibling routing, parent-composed \
                          child-input cones, and parent-local state.",
            overrides: Overrides {
                min_hierarchy_depth: Some(2),
                max_hierarchy_depth: Some(3),
                min_child_instances_per_module: Some(2),
                max_child_instances_per_module: Some(3),
                hierarchy_sibling_route_prob: Some(0.5),
                hierarchy_child_input_cone_prob: Some(0.5),
                hierarchy_parent_flop_prob: Some(0.3),
                ..Default::default()
            },
        },
        Preset {
            name: "structured-emission-max",
            description: "Maximum structured-surface DIVERSITY: all nine \
                          non-version-gated emit-projections at 0.25, plus the \
                          three selector knobs raised so the procedural surfaces \
                          have candidates, and a constant selector refused so those \
                          candidates stay procedural. Measured at 0.25 over 20 seeds, one \
                          module carries ALL NINE at once on 20 of 20. NOT \
                          1.0-everything — the projections are mutually exclusive \
                          and run in a fixed order, so at 1.0 the first pass claims \
                          every gate and SIX of the nine emit nothing (decision \
                          0032, recalibrated over nine at \
                          STRUCTURED-EMISSION-EXPANSION-2.1b.4).",
            overrides: Overrides {
                function_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                generate_loop_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                task_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                multi_output_task_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                cone_function_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                mux_if_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                case_mux_if_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                casez_mux_if_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                nested_generate_loop_emit_prob: Some(STRUCTURED_EMISSION_MAX_PROB),
                // Shape, not projection: the three procedural surfaces project a
                // `Mux` / `CaseMux` / `CasezMux`, so at the default selector
                // probabilities (0.1 / 0.05 / 0.05) they have almost no candidates
                // and the preset's own surfaces would starve. Raising these is the
                // `deep-hierarchy` precedent — a preset may set structural knobs to
                // make its own surfaces reachable.
                comb_mux_prob: Some(STRUCTURED_EMISSION_MAX_SELECTOR_PROB),
                case_mux_prob: Some(STRUCTURED_EMISSION_MAX_SELECTOR_PROB),
                casez_mux_prob: Some(STRUCTURED_EMISSION_MAX_SELECTOR_PROB),
                // The same precedent again: a selector left constant prints as a plain
                // `assign`, which is no procedural surface at all, and nets reading it
                // never move. Refusing one took moving nets from 9,651 to 19,272 over
                // 4 seeds and 256 vectors (`TRUST-HARDENING.41`).
                dynamic_decision_operand_prob: Some(1.0),
                ..Default::default()
            },
        },
        Preset {
            name: "sv2023-upopts",
            description: "Target IEEE 1800-2023 and emit the version-distinctive \
                          `union soft` low-bits-slice up-opt (Verilator \
                          --language 1800-2023; Yosys/Icarus no-op).",
            overrides: Overrides {
                sv_version: Some(SvVersion::Sv2023),
                soft_union_slice_prob: Some(1.0),
                ..Default::default()
            },
        },
    ]
}

/// The overrides bundle for a named preset, or `None` if the name is unknown.
/// Moves the matched preset's overrides out (no `Clone` needed).
pub fn preset_overrides(name: &str) -> Option<Overrides> {
    presets()
        .into_iter()
        .find(|p| p.name == name)
        .map(|p| p.overrides)
}

/// Comma-joined registry names, for the `UnknownProfile` error message.
pub fn preset_names() -> String {
    presets()
        .iter()
        .map(|p| p.name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// SCHEMA-DERIVED projection of the preset registry for the
/// `anvil://catalog/presets` MCP resource (`KNOB-ERGONOMICS-AND-PRESETS.2b.2a`,
/// decision `0017`). Each preset's `overrides` is serialized with the unset
/// (`null`) knobs filtered out, so it shows only the knobs the preset actually
/// sets — never a recomputed second source of truth, just a projection of the
/// one `presets()` table.
pub fn presets_catalog() -> serde_json::Value {
    let list: Vec<serde_json::Value> = presets()
        .into_iter()
        .map(|p| {
            let overrides = serde_json::to_value(&p.overrides)
                .ok()
                .and_then(|v| match v {
                    serde_json::Value::Object(m) => Some(m),
                    _ => None,
                })
                .map(|m| {
                    m.into_iter()
                        .filter(|(_, v)| !v.is_null())
                        .collect::<serde_json::Map<String, serde_json::Value>>()
                })
                .unwrap_or_default();
            serde_json::json!({
                "name": p.name,
                "description": p.description,
                "overrides": serde_json::Value::Object(overrides),
            })
        })
        .collect();
    serde_json::json!({ "presets": list })
}

/// One row of the SCHEMA-DERIVED knob catalog
/// (`KNOB-ERGONOMICS-AND-PRESETS.2b.2b`, decision `0017`): per-`Config`-field
/// metadata, projected — never a recomputed second source of truth.
#[derive(Debug, Clone, Serialize)]
pub struct KnobInfo {
    pub name: String,
    /// Coarse topical group (prefix-classified from the field name).
    pub group: String,
    /// JSON value kind of the default: `number` / `boolean` / `string` / `object` / …
    pub ty: String,
    pub default: serde_json::Value,
    /// Best-effort validation summary (the authority is `Config::validate`).
    pub validation: String,
    /// Does the knob have a dedicated CLI flag?
    pub cli_flag: bool,
    /// CLI flag spelling, when a flag is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_option: Option<String>,
    /// Is the knob settable only via `--config` JSON / MCP `config` (no CLI flag)?
    pub config_only: bool,
}

/// The coarse topical group for a `Config` field name. Returns `"other"` for an
/// unrecognised field — the `knob_catalog_classifies_every_field` test forbids
/// that, so a new field forces a classification here (the anti-drift gate).
fn knob_group(name: &str) -> &'static str {
    match name {
        "seed" => return "run",
        "max_nodes_per_module" | "max_rss_mb" | "ram_abort_pct" => return "memory_safety",
        "share_prob" | "terminal_reuse_prob" | "constant_prob" | "library_prob" => {
            return "sharing"
        }
        "use_async_reset" | "active_high_reset" | "falling_edge_clock" => return "sequential",
        "construction_strategy" | "graph_first_pool_size" => return "construction",
        "sv_version" => return "sv_version",
        "identity_mode" | "factorization_level" | "bisimulation_flop_merge" => return "identity",
        "operand_duplication_rate" | "mux_arm_duplication_rate" | "max_ast_instances" => {
            return "duplication"
        }
        "width_parameterization_prob"
        | "width_parameter_type"
        | "defparam_overrides"
        | "positional_param_overrides"
        | "output_bits_width"
        | "package_power_widths"
        | "unbased_output_select" => {
            return "parameterization";
        }
        "output_assignment_macros"
        | "output_assignment_include"
        | "module_compilation_directives" => {
            return "preprocessor";
        }
        "keep_gate_signal" => return "attributes",
        "constant_literal_radix" => return "constant_literals",
        "two_state_outputs"
        | "integer_output_type"
        | "packed_union_output_drives"
        | "non_ansi_ports" => return "port_types",
        "bare_generate" | "inline_genvar" | "output_generate_form" => return "generate",
        "group_design_modules"
        | "instance_arrays"
        | "instance_connection_style"
        | "no_port_module" => {
            return "hierarchy";
        }
        "steering" => return "steering",
        "memory_prob" | "memory_form" => return "memory_motif",
        "stateful_cone_prob" => return "stateful_motif",
        "fsm_prob" => return "fsm",
        "fsm_mealy_prob" | "fsm_state_enum" => return "fsm",
        "multi_clock_prob" | "cdc_synchronizer_stages" => return "multi_clock",
        "priority_encoder_prob"
        | "case_mux_prob"
        | "enum_case_outputs"
        | "casez_mux_prob"
        | "for_fold_prob"
        | "dynamic_decision_operand_prob"
        | "slice_read_source_prob" => return "block_motif",
        // `CAPABILITY-BREADTH-EXPANSION.4b.1` — the IEEE 1800-2017 §12.5.3
        // case qualifiers get their **own** group, deliberately not
        // `structured_emission`.
        //
        // They roll per candidate gate exactly like the ten emit-projections,
        // so `*_emit_prob` would have been the natural suffix — and the
        // `name.ends_with("_emit_prob")` rule below would then have routed them
        // into `structured_emission`, whose membership
        // `structured_emission_max_preset_covers_every_non_version_gated_surface`
        // turns into **membership of the `structured-emission-max` preset**.
        // That would have enrolled both qualifiers in a shipped preset by
        // accident, costing it its Icarus column (`unique` draws a `sorry:`
        // note) for a construct that adds nothing to the surface *diversity*
        // the preset exists to maximise (decision `0032`). A qualifier
        // decorates a rendering; it does not replace one.
        "unique_case_prob" | "priority_case_prob" | "if_chain_qualifier" => {
            return "case_qualifier"
        }
        "coefficient_prob" | "min_coefficient" | "max_coefficient" => return "coefficient_motif",
        "const_shift_amount_prob" | "min_shift_amount" | "max_shift_amount" => {
            return "shift_motif"
        }
        "const_comparand_prob" | "min_comparand" | "max_comparand" => return "comparand_motif",
        "signed_arithmetic_prob" => return "signed_arithmetic",
        "guarded_arithmetic_prob" => return "guarded_arithmetic",
        "extended_logic_prob" | "bit_query_prob" | "gate_primitives" => return "datapath",
        "min_inputs" | "max_inputs" | "min_outputs" | "max_outputs" | "min_width" | "max_width"
        | "max_depth" => return "dimensions",
        "min_gate_arity" | "max_gate_arity" => return "gate_arity",
        _ => {}
    }
    if name.ends_with("_module_dedup") {
        return "identity";
    }
    if name.ends_with("_emit_prob") || name == "soft_union_slice_prob" {
        return "structured_emission";
    }
    if name.starts_with("aggregate") || name == "direct_packed_array_ports" {
        return "aggregate";
    }
    if name.starts_with("gate_") && name.ends_with("_weight") {
        return "gate_weights";
    }
    if name.contains("hierarchy")
        || name.contains("child_instances")
        || name == "num_leaf_modules"
        || name == "num_child_instances"
        || name.contains("parent_cone")
    {
        return "hierarchy";
    }
    if name.starts_with("flop")
        || name.contains("mux_arm")
        || name.contains("mux_encoding")
        || name == "comb_mux_prob"
        || name == "max_flops_per_module"
    {
        return "sequential";
    }
    "other"
}

/// The JSON value kind name for the catalog `ty` column.
fn json_type_name(v: &serde_json::Value) -> &'static str {
    match v {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}

/// Best-effort validation summary for the catalog (the authority is
/// `Config::validate`). Probability/rate knobs are `[0.0, 1.0]`; everything else
/// points back at the validator so the catalog never claims a bound it does not
/// enforce.
fn knob_validation(name: &str, default: &serde_json::Value) -> String {
    if (name.ends_with("_prob") || name.ends_with("_rate")) && default.is_number() {
        return "[0.0, 1.0]".to_string();
    }
    match name {
        "cdc_synchronizer_stages" => ">= 2".to_string(),
        "ram_abort_pct" => "0..=100 (0 = off)".to_string(),
        "min_width" => ">= 1".to_string(),
        "max_depth" => ">= 1".to_string(),
        "constant_literal_radix" => "hex or binary".to_string(),
        "memory_form" => cli_choices::<MemoryForm>(),
        "output_generate_form" => cli_choices::<OutputGenerateForm>(),
        "instance_connection_style" => cli_choices::<InstanceConnectionStyle>(),
        "steering" => "named non-negative finite weights".to_string(),
        _ => "see Config::validate()".to_string(),
    }
}

fn cli_choices<T: clap::ValueEnum>() -> String {
    T::value_variants()
        .iter()
        .filter_map(|variant| variant.to_possible_value())
        .map(|value| value.get_name().to_owned())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The SCHEMA-DERIVED knob catalog for the `anvil://catalog/knob-schema` MCP
/// resource (`KNOB-ERGONOMICS-AND-PRESETS.2b.2b`, decision `0017`).
/// Read defaults from the typed configuration, including fields omitted
/// from its compact wire form. CLI overrides supply the standard flag names.
pub fn knob_catalog() -> Vec<KnobInfo> {
    let config = Config::default();
    let mut defaults = serde_json::to_value(&config)
        .ok()
        .and_then(|v| match v {
            serde_json::Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default();
    defaults.extend(
        [
            ("bare_generate", serde_json::json!(config.bare_generate)),
            (
                "defparam_overrides",
                serde_json::json!(config.defparam_overrides),
            ),
            ("gate_primitives", serde_json::json!(config.gate_primitives)),
            (
                "group_design_modules",
                serde_json::json!(config.group_design_modules),
            ),
            ("inline_genvar", serde_json::json!(config.inline_genvar)),
            ("instance_arrays", serde_json::json!(config.instance_arrays)),
            (
                "instance_connection_style",
                serde_json::json!(config.instance_connection_style),
            ),
            ("memory_form", serde_json::json!(config.memory_form)),
            ("no_port_module", serde_json::json!(config.no_port_module)),
            ("non_ansi_ports", serde_json::json!(config.non_ansi_ports)),
            (
                "output_generate_form",
                serde_json::json!(config.output_generate_form),
            ),
            (
                "positional_param_overrides",
                serde_json::json!(config.positional_param_overrides),
            ),
            ("steering", serde_json::json!(config.steering)),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value)),
    );
    let mut cli_keys: std::collections::BTreeSet<String> =
        serde_json::to_value(Overrides::default())
            .ok()
            .and_then(|v| match v {
                serde_json::Value::Object(m) => Some(m.keys().cloned().collect()),
                _ => None,
            })
            .unwrap_or_default();
    cli_keys.insert("seed".to_string()); // CLI-stamped directly, not via Overrides

    let mut out: Vec<KnobInfo> = defaults
        .into_iter()
        .map(|(name, default)| {
            let cli_option = match name.as_str() {
                "child_instances_per_module_by_depth" => Some("--child-instances-per-depth".into()),
                "steering" => Some("--steer".into()),
                _ if cli_keys.contains(&name) => Some(format!("--{}", name.replace('_', "-"))),
                _ => None,
            };
            let cli_flag = cli_option.is_some();
            KnobInfo {
                group: knob_group(&name).to_string(),
                ty: json_type_name(&default).to_string(),
                validation: knob_validation(&name, &default),
                default,
                cli_flag,
                cli_option,
                config_only: !cli_flag,
                name,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The single **version-gated** member of the `structured_emission` knob group.
///
/// `union soft` is IEEE 1800-2023 syntax that Yosys and Icarus reject (decision
/// `0010`), so it is never part of the non-version-gated set the interaction
/// gate and the `structured-emission-max` preset are defined over. The name
/// lives here once instead of being re-typed at every subtraction.
pub const VERSION_GATED_EMIT_SURFACE: &str = "soft_union_slice_prob";

/// The **non-version-gated emit-projection surfaces**, derived from
/// [`knob_catalog`] instead of written down: the `structured_emission` group
/// minus [`VERSION_GATED_EMIT_SURFACE`], sorted by name.
///
/// **Why this exists as one function** (`STRUCTURED-EMISSION-EXPANSION-2.3`):
/// three separate hand-written lists of these knobs had accumulated — the
/// preset-resolution test here, the interaction gate's shaping proof in
/// `tool_matrix`, and the per-surface measurability test in `tests/pipeline.rs`
/// — and all three still listed **eight** after
/// `STRUCTURED-EMISSION-EXPANSION-2.1b.5` raised the count to **nine**, so the
/// ninth surface was asserted by none of them. A tenth surface joins the group
/// automatically by virtue of its `*_emit_prob` name, so a caller reading this
/// cannot fall behind the way a re-typed list does.
///
/// # Panics
///
/// If the group does not contain [`VERSION_GATED_EMIT_SURFACE`]. A rename or a
/// regrouping would turn the subtraction into a silent no-op and hand every
/// caller a set one member too large, which is the failure this function exists
/// to prevent — so it fails loudly rather than quietly widening.
pub fn non_version_gated_emit_surfaces() -> Vec<String> {
    let group: Vec<String> = knob_catalog()
        .into_iter()
        .filter(|k| k.group == "structured_emission")
        .map(|k| k.name)
        .collect();
    assert!(
        group.iter().any(|n| n == VERSION_GATED_EMIT_SURFACE),
        "{VERSION_GATED_EMIT_SURFACE} is not in the structured_emission group \
         {group:?} — it was renamed or regrouped, and subtracting it here would \
         silently be a no-op"
    );
    let mut out: Vec<String> = group
        .into_iter()
        .filter(|n| n != VERSION_GATED_EMIT_SURFACE)
        .collect();
    out.sort();
    out
}

/// The one shared knob resolver used by **both** the CLI and the MCP surface
/// (`KNOB-ERGONOMICS-AND-PRESETS.2b.1`, decision [`0021`]; the CLI is a shim over
/// the same resolution). Precedence, lowest → highest:
///
/// 1. `base` — `Config::default()` or a `--config` / MCP `config` full base.
/// 2. `profile` — the named preset's overrides (layered on top of `base`).
/// 3. `overrides` — the explicit, per-knob CLI flags / MCP overrides (these are
///    `Option`-by-field, so an unset knob never clobbers the preset ⇒ **explicit
///    beats preset**).
/// 4. `seed` — stamped last.
///
/// Then [`Config::validate`]. Determinism: the order is total and independent of
/// CLI argument ordering, so a given `(base, profile, overrides, seed)` resolves
/// to one canonical `Config` ⇒ byte-stable output. With `profile = None` and an
/// empty `overrides`, the result equals `base` with `seed` stamped — the
/// byte-identical default path.
pub fn resolve_config(
    mut base: Config,
    profile: Option<&str>,
    overrides: &Overrides,
    seed: u64,
) -> Result<Config, ConfigError> {
    if let Some(name) = profile {
        let preset = preset_overrides(name).ok_or_else(|| ConfigError::UnknownProfile {
            name: name.to_string(),
            available: preset_names(),
        })?;
        base.apply_cli_overrides(&preset);
        // A preset may carry steering pairs (none do today); apply them before
        // the explicit `--steer` so explicit overrides win on the same key.
        for (key, weight) in &preset.steer {
            base.steering.set_weight(key, *weight)?;
        }
    }
    base.apply_cli_overrides(overrides);
    // COVERAGE-STEERED-GENERATION.2c.1 — the `--steer <key>=<weight>` shim is the
    // last layer before `validate` (explicit beats preset; `validate` then
    // range-checks the merged weights). Empty ⇒ steering untouched ⇒ DUT
    // byte-identical.
    for (key, weight) in &overrides.steer {
        base.steering.set_weight(key, *weight)?;
    }
    base.seed = seed;
    base.validate()?;
    Ok(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::BTreeSet;

    // --- SHADOW-ENUMERATION-SWEEP.5 (decision `0033`): the override applier ----

    /// Every [`Overrides`] field set to a value that differs from
    /// [`Config::default`]'s — the fixture for
    /// `apply_cli_overrides_moves_every_overridable_config_field`.
    ///
    /// **This literal is deliberately exhaustive** (no `..Default::default()`),
    /// which makes it decision `0033`'s rung **R2**: adding a field to
    /// `Overrides` without adding it here is an `E0063` compile error, so the
    /// fixture cannot fall behind the struct it populates. That is what keeps
    /// the guard below from being a second hand-maintained list — the compiler
    /// maintains it.
    ///
    /// The values are uniform by type (`0.937` / `4243` / `true` / a non-default
    /// enum variant), chosen only to differ from every current default; none
    /// carries meaning. `apply_cli_overrides` does no validation, so
    /// out-of-range values are fine and are never fed to `validate`.
    fn every_override_set() -> Overrides {
        Overrides {
            min_inputs: Some(4243),
            max_inputs: Some(4243),
            min_outputs: Some(4243),
            max_outputs: Some(4243),
            min_width: Some(4243),
            max_width: Some(4243),
            max_depth: Some(4243),
            terminal_reuse_prob: Some(0.937),
            constant_prob: Some(0.937),
            signed_arithmetic_prob: Some(0.937),
            guarded_arithmetic_prob: Some(0.631),
            extended_logic_prob: Some(0.497),
            bit_query_prob: Some(0.497),
            flop_prob: Some(0.937),
            share_prob: Some(0.937),
            max_flops_per_module: Some(4243),
            min_mux_arms: Some(4243),
            max_mux_arms: Some(4243),
            flop_qfeedback_prob: Some(0.937),
            flop_sync_reset_prob: Some(0.937),
            flop_resetless_prob: Some(0.937),
            flop_enable_prob: Some(0.937),
            active_high_reset: Some(true),
            falling_edge_clock: Some(true),
            flop_mux_encoding_prob: Some(0.937),
            min_gate_arity: Some(4243),
            max_gate_arity: Some(4243),
            comb_mux_prob: Some(0.937),
            comb_mux_encoding_prob: Some(0.937),
            construction_strategy: Some(ConstructionStrategy::Sequential),
            identity_mode: Some(IdentityMode::Relaxed),
            sv_version: Some(SvVersion::Sv2023),
            graph_first_pool_size: Some(4243),
            coefficient_prob: Some(0.937),
            min_coefficient: Some(4243),
            max_coefficient: Some(4243),
            const_shift_amount_prob: Some(0.937),
            gate_bitwise_weight: Some(4243),
            gate_arith_weight: Some(4243),
            gate_struct_weight: Some(4243),
            gate_compare_weight: Some(4243),
            gate_reduce_weight: Some(4243),
            min_shift_amount: Some(4243),
            max_shift_amount: Some(4243),
            gate_shift_weight: Some(4243),
            const_comparand_prob: Some(0.937),
            min_comparand: Some(4243),
            max_comparand: Some(4243),
            priority_encoder_prob: Some(0.937),
            case_mux_prob: Some(0.937),
            enum_case_outputs: Some(true),
            casez_mux_prob: Some(0.937),
            for_fold_prob: Some(0.937),
            dynamic_decision_operand_prob: Some(0.937),
            slice_read_source_prob: Some(0.937),
            max_ast_instances: Some(4243),
            mux_arm_duplication_rate: Some(0.937),
            operand_duplication_rate: Some(0.937),
            factorization_level: Some(FactorizationLevel::None),
            hierarchy_depth: Some(4243),
            num_leaf_modules: Some(4243),
            num_child_instances: Some(4243),
            hierarchy_child_source_mode: Some(HierarchyChildSourceMode::OnDemand),
            min_hierarchy_depth: Some(4243),
            max_hierarchy_depth: Some(4243),
            min_child_instances_per_module: Some(4243),
            max_child_instances_per_module: Some(4243),
            child_instances_per_module_by_depth: Some(BTreeMap::from([(
                0u32,
                CountRange { min: 2, max: 3 },
            )])),
            hierarchy_sibling_route_prob: Some(0.937),
            hierarchy_registered_sibling_route_prob: Some(0.937),
            hierarchy_registered_sibling_mixed_support_prob: Some(0.937),
            hierarchy_registered_child_input_cone_prob: Some(0.937),
            hierarchy_child_input_cone_prob: Some(0.937),
            hierarchy_parent_cone_instance_prob: Some(0.937),
            max_parent_cone_instances_per_module: Some(4243),
            hierarchy_parent_flop_prob: Some(0.937),
            max_rss_mb: Some(12_648_430),
            ram_abort_pct: Some(4243),
            function_emit_prob: Some(0.937),
            generate_loop_emit_prob: Some(0.937),
            inline_genvar: Some(true),
            bare_generate: Some(true),
            task_emit_prob: Some(0.937),
            cone_function_emit_prob: Some(0.937),
            multi_output_task_emit_prob: Some(0.937),
            mux_if_emit_prob: Some(0.937),
            case_mux_if_emit_prob: Some(0.937),
            casez_mux_if_emit_prob: Some(0.937),
            nested_generate_loop_emit_prob: Some(0.937),
            unique_case_prob: Some(0.937),
            priority_case_prob: Some(0.937),
            if_chain_qualifier: Some(IfChainQualifier::Unique0),
            soft_union_slice_prob: Some(0.937),
            width_parameterization_prob: Some(0.937),
            width_parameter_type: Some(WidthParameterType::Logic),
            constant_literal_radix: Some(ConstantLiteralRadix::Binary),
            positional_param_overrides: Some(true),
            defparam_overrides: Some(true),
            non_ansi_ports: Some(true),
            two_state_outputs: Some(true),
            integer_output_type: Some(IntegerOutputType::Integer),
            instance_connection_style: Some(InstanceConnectionStyle::Implicit),
            instance_arrays: Some(true),
            group_design_modules: Some(true),
            gate_primitives: Some(true),
            no_port_module: Some(true),
            aggregate_prob: Some(0.937),
            aggregate_array_prob: Some(0.937),
            direct_packed_array_ports: Some(true),
            memory_prob: Some(0.937),
            memory_form: Some(MemoryForm::AsyncRead),
            stateful_cone_prob: Some(0.625),
            output_generate_form: Some(OutputGenerateForm::If),
            unbased_output_select: Some(true),
            packed_union_output_drives: Some(true),
            output_bits_width: Some(true),
            package_power_widths: Some(true),
            output_assignment_macros: Some(true),
            output_assignment_include: Some(true),
            module_compilation_directives: Some(true),
            keep_gate_signal: Some(true),
            fsm_prob: Some(0.937),
            fsm_mealy_prob: Some(0.937),
            fsm_state_enum: Some(true),
            multi_clock_prob: Some(0.937),
            cdc_synchronizer_stages: Some(4243),
            hierarchy_module_dedup: Some(true),
            hierarchy_semantic_module_dedup: Some(true),
            hierarchy_sequential_module_dedup: Some(true),
            bisimulation_flop_merge: Some(true),
            steer: vec![("flop_prob".to_string(), 2.0)],
        }
    }

    /// `SHADOW-ENUMERATION-SWEEP.5` (decision `0033`, severity **S2**) —
    /// [`Config::apply_cli_overrides`] applies **every** overridable knob.
    ///
    /// **The defect this guards.** The applier is 87 hand-written
    /// `if let Some(v) = o.x { self.x = v; }` lines shadowing `Overrides`'s
    /// fields. Adding a field and forgetting its line compiles cleanly and
    /// passes every other test — and the knob's `--flag` *and every `--profile`
    /// preset that sets it* then silently do nothing, because presets are
    /// applied through this same applier ([`resolve_config`]). That is exactly
    /// the shape of the decision-`0032` bug, where `structured-emission-max`
    /// set four surfaces and emitted one.
    ///
    /// **The expectation is derived, not listed.** The set of knobs that must
    /// move is computed by intersecting the serde projections of `Overrides`
    /// and `Config` — so a new knob joins the expectation by existing, not by
    /// being remembered here.
    /// `KNOB-ERGONOMICS-AND-PRESETS.3` — an unknown knob key is a NAMED ERROR, not a
    /// silent default.
    ///
    /// Measured at `CAPABILITY-BREADTH-EXPANSION.5a` before the repair: a config whose
    /// `fsm_prob` was typed `fsm_probb` and set to `1.0` produced output **byte-identical
    /// to the default** and exited `0`. Every hand-written `--config` experiment was one
    /// typo away from measuring the default and reporting it as coverage — decision
    /// `0047`'s *the experiment did not run*, arriving through the config rather than
    /// through a mutation, where no mutation-hygiene tool looks.
    ///
    /// DELETE-THE-SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): remove
    /// `#[serde(deny_unknown_fields)]` from `Config` and this test FAILS — the parse
    /// succeeds and the typo is swallowed.
    #[test]
    fn an_unknown_config_key_is_rejected_by_name() {
        let mut json = serde_json::to_value(Config::default()).expect("Config serializes");
        let obj = json.as_object_mut().expect("Config is a JSON object");
        obj.remove("fsm_prob");
        obj.insert("fsm_probb".to_string(), serde_json::json!(1.0));

        let err = serde_json::from_value::<Config>(json)
            .expect_err("a typo'd knob key must not deserialize into a default-valued Config");
        let msg = err.to_string();
        assert!(
            msg.contains("fsm_probb"),
            "the error must NAME the offending key so the fix is obvious, like \
             ConfigError::UnknownSteerKey already does on the --steer surface; got: {msg}"
        );
    }

    /// The near miss that must stay accepted: a config MISSING a field still parses, so
    /// an older `--dump-config` kept beside a pinned release goes on working. That is the
    /// direction such a file actually travels, and `#[serde(default)]` covers it.
    #[test]
    fn a_config_missing_a_field_still_parses() {
        let mut json = serde_json::to_value(Config::default()).expect("Config serializes");
        let fields = json.as_object_mut().expect("object");
        fields.remove("fsm_prob");
        fields.remove("falling_edge_clock");
        fields.remove("flop_resetless_prob");
        fields.remove("flop_enable_prob");
        fields.remove("signed_arithmetic_prob");
        fields.remove("guarded_arithmetic_prob");
        fields.remove("extended_logic_prob");
        fields.remove("bit_query_prob");
        fields.remove("fsm_state_enum");
        fields.remove("enum_case_outputs");
        fields.remove("two_state_outputs");
        fields.remove("integer_output_type");
        fields.remove("direct_packed_array_ports");
        fields.remove("packed_union_output_drives");
        fields.remove("output_bits_width");
        fields.remove("output_assignment_macros");
        fields.remove("output_assignment_include");
        fields.remove("module_compilation_directives");
        fields.remove("keep_gate_signal");
        fields.remove("width_parameter_type");
        fields.remove("constant_literal_radix");
        fields.remove("stateful_cone_prob");
        fields.remove("unbased_output_select");
        fields.remove("package_power_widths");
        fields.remove("if_chain_qualifier");
        let cfg = serde_json::from_value::<Config>(json).expect("a missing knob defaults");
        assert_eq!(cfg.fsm_prob, Config::default().fsm_prob);
        assert!(!cfg.falling_edge_clock);
        assert_eq!(cfg.flop_resetless_prob, 0.0);
        assert_eq!(cfg.flop_enable_prob, 0.0);
        assert_eq!(cfg.signed_arithmetic_prob, 0.0);
        assert_eq!(cfg.guarded_arithmetic_prob, 0.0);
        assert_eq!(cfg.extended_logic_prob, 0.0);
        assert_eq!(cfg.bit_query_prob, 0.0);
        assert!(!cfg.fsm_state_enum);
        assert!(!cfg.enum_case_outputs);
        assert!(!cfg.two_state_outputs);
        assert_eq!(cfg.integer_output_type, IntegerOutputType::Packed);
        assert!(!cfg.direct_packed_array_ports);
        assert!(!cfg.packed_union_output_drives);
        assert!(!cfg.output_bits_width);
        assert!(!cfg.output_assignment_macros);
        assert!(!cfg.output_assignment_include);
        assert!(!cfg.module_compilation_directives);
        assert!(!cfg.keep_gate_signal);
        assert_eq!(cfg.width_parameter_type, WidthParameterType::Int);
        assert_eq!(cfg.constant_literal_radix, ConstantLiteralRadix::Hex);
        assert_eq!(cfg.stateful_cone_prob, 0.0);
        assert!(!cfg.unbased_output_select);
        assert!(!cfg.package_power_widths);
        assert_eq!(cfg.if_chain_qualifier, IfChainQualifier::None);
    }

    #[test]
    fn byte_write_memory_requires_a_whole_byte_width_when_enabled() {
        let mut cfg = Config {
            min_width: 17,
            max_width: 23,
            memory_form: MemoryForm::ByteWrite,
            ..Config::default()
        };
        assert!(cfg.validate().is_ok());
        cfg.memory_prob = 1.0;
        assert!(matches!(
            cfg.validate(),
            Err(ConfigError::ByteWriteWidthRange(17, 23))
        ));
        cfg.max_width = 24;
        assert!(cfg.validate().is_ok());
        assert_eq!(cfg.byte_write_word_bytes(), 3..=3);
    }

    #[test]
    fn apply_cli_overrides_moves_every_overridable_config_field() {
        let overrides = every_override_set();

        let override_keys: BTreeSet<String> = match serde_json::to_value(&overrides).unwrap() {
            serde_json::Value::Object(map) => map.keys().cloned().collect(),
            _ => panic!("Overrides is not a JSON object"),
        };
        let before = match serde_json::to_value(Config::default()).unwrap() {
            serde_json::Value::Object(map) => map,
            _ => panic!("Config is not a JSON object"),
        };

        // `steer` is the one override that is NOT a `Config` field: it is a
        // repeatable list folded into `Config.steering` by `resolve_config`,
        // not a single-value knob. Pinning it by name keeps the "no orphan
        // override" assertion below exact rather than approximate.
        let expected: BTreeSet<&String> = override_keys
            .iter()
            .filter(|key| key.as_str() != "steer")
            .collect();
        assert!(
            expected.len() > 50,
            "the derived expectation collapsed to {} knobs — the probe has \
             stopped measuring anything and must be repaired, not deleted",
            expected.len()
        );

        let mut cfg = Config::default();
        cfg.apply_cli_overrides(&overrides);
        let after = match serde_json::to_value(&cfg).unwrap() {
            serde_json::Value::Object(map) => map,
            _ => panic!("Config is not a JSON object"),
        };

        // A config field such as memory_form may first appear after the override.
        let orphans: Vec<&&String> = expected
            .iter()
            .filter(|key| !before.contains_key(key.as_str()) && !after.contains_key(key.as_str()))
            .collect();
        assert!(
            orphans.is_empty(),
            "these Overrides fields name no Config knob: {orphans:?}"
        );

        let unmoved: Vec<&&String> = expected
            .iter()
            .filter(|key| before.get(key.as_str()) == after.get(key.as_str()))
            .collect();
        assert!(
            unmoved.is_empty(),
            "apply_cli_overrides ignored these knobs — their --flag and any \
             --profile preset that sets them are silently inert: {unmoved:?}"
        );

        // The complement, pinned so the boundary is a decision and not an
        // accident: exactly these four Config knobs are not CLI-overridable.
        // `seed` is stamped last by `resolve_config`; the other three are the
        // documented config-file-only knobs (decision `0021`).
        let not_overridable: BTreeSet<&str> = before
            .keys()
            .map(String::as_str)
            .filter(|key| !override_keys.contains(*key))
            .collect();
        assert_eq!(
            not_overridable,
            BTreeSet::from([
                "library_prob",
                "max_nodes_per_module",
                "seed",
                "use_async_reset"
            ]),
            "the CLI-overridable boundary moved; if that is intended, update \
             this pin and `knob_catalog()`'s cli_flag/config_only partition"
        );
    }

    /// The applier is not cross-wired: one override moves **its own** knob and
    /// nothing else. A copy-paste slip (`if let Some(v) = o.min_width { self.max_width = v }`)
    /// leaves the whole-struct test above green, because both knobs move.
    #[test]
    fn apply_cli_overrides_moves_only_the_knob_it_was_given() {
        let before = match serde_json::to_value(Config::default()).unwrap() {
            serde_json::Value::Object(map) => map,
            _ => panic!("Config is not a JSON object"),
        };

        let mut cfg = Config::default();
        cfg.apply_cli_overrides(&Overrides {
            max_depth: Some(4243),
            ..Overrides::default()
        });
        let after = match serde_json::to_value(&cfg).unwrap() {
            serde_json::Value::Object(map) => map,
            _ => panic!("Config is not a JSON object"),
        };

        let moved: Vec<&String> = before
            .keys()
            .filter(|key| before.get(key.as_str()) != after.get(key.as_str()))
            .collect();
        assert_eq!(
            moved,
            vec!["max_depth"],
            "a single override must move exactly its own knob"
        );
    }

    // --- KNOB-ERGONOMICS-AND-PRESETS.2b.1: presets + the shared resolver ------

    /// The registry has exactly the four curated presets, in order, and every
    /// one resolves to a *valid* `Config` off the default base (so a preset can
    /// never ship knob values that fail `validate`).
    #[test]
    fn presets_registry_has_four_curated_presets_that_all_validate() {
        let names: Vec<&str> = presets().iter().map(|p| p.name).collect();
        assert_eq!(
            names,
            vec![
                "arithmetic-heavy",
                "deep-hierarchy",
                "structured-emission-max",
                "sv2023-upopts",
            ]
        );
        for p in presets() {
            resolve_config(Config::default(), Some(p.name), &Overrides::default(), 0)
                .unwrap_or_else(|e| panic!("preset {} failed to validate: {e}", p.name));
        }
    }

    /// The default resolver path (no profile, no explicit overrides) equals the
    /// default config with only `seed` stamped — the unit-level proxy for the
    /// byte-identical default contract (`tests/snapshots.rs` is the full guard).
    #[test]
    fn resolve_config_default_path_is_default_plus_seed() {
        let got = resolve_config(Config::default(), None, &Overrides::default(), 7).unwrap();
        let expected = Config {
            seed: 7,
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&got).unwrap(),
            serde_json::to_value(&expected).unwrap()
        );
    }

    /// A preset re-shapes the config: `structured-emission-max` turns on
    /// **every** non-version-gated emit-projection knob, at the shared
    /// intermediate probability (decision `0032`).
    ///
    /// The surfaces are read from [`non_version_gated_emit_surfaces`] and the
    /// resolved config is inspected **by name**, because the eight-knob list
    /// this test used to write out by hand stayed at eight when
    /// `STRUCTURED-EMISSION-EXPANSION-2.1b.5` raised the count to nine — so the
    /// ninth surface was asserted by nothing here. Re-typing `8` as `9` would
    /// have reproduced the same drift on the tenth
    /// (`STRUCTURED-EMISSION-EXPANSION-2.3`).
    #[test]
    fn resolve_config_applies_a_preset() {
        let cfg = resolve_config(
            Config::default(),
            Some("structured-emission-max"),
            &Overrides::default(),
            0,
        )
        .unwrap();
        let p = STRUCTURED_EMISSION_MAX_PROB;

        let surfaces = non_version_gated_emit_surfaces();
        // THE DENOMINATOR IS ASSERTED, not assumed: an empty derived set would
        // make the loop below vacuous and this test would pass by checking
        // nothing. Nine is the count at `.1b.5`; a further surface only raises it.
        assert!(
            surfaces.len() >= 9,
            "expected at least the nine known non-version-gated surfaces, got \
             {}: {surfaces:?}",
            surfaces.len()
        );
        let resolved = match serde_json::to_value(&cfg).unwrap() {
            serde_json::Value::Object(m) => m,
            _ => panic!("Config is not a JSON object"),
        };
        for name in &surfaces {
            assert_eq!(
                resolved.get(name).and_then(serde_json::Value::as_f64),
                Some(p),
                "{name} must resolve to the shared intermediate probability \
                 under --profile structured-emission-max"
            );
        }

        // The selector knobs are raised so the three procedural surfaces have
        // candidates; the version-gated surface stays out (owned by
        // `sv2023-upopts`).
        let s = STRUCTURED_EMISSION_MAX_SELECTOR_PROB;
        assert_eq!(cfg.comb_mux_prob, s);
        assert_eq!(cfg.case_mux_prob, s);
        assert_eq!(cfg.casez_mux_prob, s);
        assert_eq!(cfg.soft_union_slice_prob, 0.0);
    }

    /// The **anti-drift gate** for `structured-emission-max` (decision `0032`):
    /// the preset must set *every* knob the knob catalog classifies as
    /// `structured_emission`, minus the version-gated `soft_union_slice_prob`,
    /// and set them all to the same shared probability.
    ///
    /// Derived from the catalog rather than a hardcoded list, so an **eleventh**
    /// surface — which lands in the group automatically by virtue of its
    /// `*_emit_prob` name — cannot silently omit itself from the preset. That is
    /// exactly how surfaces 6–9 went missing before `0032`.
    #[test]
    fn structured_emission_max_preset_covers_every_non_version_gated_surface() {
        // The same derivation every other consumer reads, so the subtraction of
        // the version-gated member exists once (`STRUCTURED-EMISSION-EXPANSION-2.3`).
        let expected: std::collections::BTreeSet<String> =
            non_version_gated_emit_surfaces().into_iter().collect();
        // Sanity: nine is the count at `.1b.5`, and an empty set would make every
        // check below vacuous.
        assert!(
            expected.len() >= 9,
            "expected at least the nine known non-version-gated surfaces, got \
             {}: {expected:?}",
            expected.len()
        );

        let preset = presets()
            .into_iter()
            .find(|p| p.name == "structured-emission-max")
            .expect("structured-emission-max present");
        let set: serde_json::Map<String, serde_json::Value> =
            match serde_json::to_value(&preset.overrides).unwrap() {
                serde_json::Value::Object(m) => m,
                _ => panic!("Overrides is not a JSON object"),
            };
        let covered: std::collections::BTreeSet<String> = set
            .iter()
            .filter(|(k, v)| !v.is_null() && expected.contains(k.as_str()))
            .map(|(k, _)| k.clone())
            .collect();

        let missing: Vec<&String> = expected.difference(&covered).collect();
        assert!(
            missing.is_empty(),
            "structured-emission-max omits emit surfaces {missing:?} — a new \
             surface must join the preset at STRUCTURED_EMISSION_MAX_PROB \
             (decision 0032); appending it at 1.0 would starve its neighbours"
        );

        for name in &expected {
            assert_eq!(
                set[name].as_f64(),
                Some(STRUCTURED_EMISSION_MAX_PROB),
                "{name} must use the shared intermediate probability"
            );
        }
    }

    /// Explicit per-knob overrides beat the preset (the `Option`-by-field
    /// discipline): the preset sets every emit knob to the shared probability, an
    /// explicit override forces one of them to `1.0`.
    #[test]
    fn resolve_config_explicit_override_beats_preset() {
        let overrides = Overrides {
            function_emit_prob: Some(1.0),
            ..Default::default()
        };
        let cfg = resolve_config(
            Config::default(),
            Some("structured-emission-max"),
            &overrides,
            0,
        )
        .unwrap();
        assert_eq!(cfg.function_emit_prob, 1.0);
        // a knob the override did NOT touch keeps the preset value
        assert_eq!(cfg.task_emit_prob, STRUCTURED_EMISSION_MAX_PROB);
    }

    /// An unknown profile name is a clean error that lists the valid names.
    #[test]
    fn resolve_config_unknown_profile_errors_with_available_names() {
        match resolve_config(Config::default(), Some("nope"), &Overrides::default(), 0) {
            Err(ConfigError::UnknownProfile { name, available }) => {
                assert_eq!(name, "nope");
                assert!(available.contains("arithmetic-heavy"));
                assert!(available.contains("sv2023-upopts"));
            }
            other => panic!("expected UnknownProfile, got {other:?}"),
        }
    }

    // Serde passes the accepted field names to a struct deserializer before
    // reading values. The inventory includes inputs elided from default output.
    fn config_field_names() -> &'static [&'static str] {
        struct FieldNames(&'static [&'static str]);

        impl<'de> serde::Deserializer<'de> for &mut FieldNames {
            type Error = serde::de::value::Error;

            fn deserialize_any<V: serde::de::Visitor<'de>>(
                self,
                _: V,
            ) -> Result<V::Value, Self::Error> {
                Err(serde::de::Error::custom("expected struct field names"))
            }

            fn deserialize_struct<V: serde::de::Visitor<'de>>(
                self,
                _: &'static str,
                fields: &'static [&'static str],
                _: V,
            ) -> Result<V::Value, Self::Error> {
                self.0 = fields;
                Err(serde::de::Error::custom("collected struct field names"))
            }

            serde::forward_to_deserialize_any! {
                bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str
                string bytes byte_buf option unit unit_struct newtype_struct
                seq tuple tuple_struct map enum identifier ignored_any
            }
        }

        let mut names = FieldNames(&[]);
        Config::deserialize(&mut names).expect_err("field probing stops before reading values");
        assert!(!names.0.is_empty());
        names.0
    }

    /// The catalog covers the deserializable config fields, including fields
    /// whose default values are omitted from persisted configs.
    #[test]
    fn knob_catalog_classifies_every_field() {
        use std::collections::BTreeSet;

        let catalog = knob_catalog();
        let cfg_keys: BTreeSet<&str> = config_field_names().iter().copied().collect();
        let cat_names: BTreeSet<&str> = catalog.iter().map(|k| k.name.as_str()).collect();
        assert_eq!(
            cat_names, cfg_keys,
            "knob catalog must cover every Config field exactly once"
        );
        assert_eq!(catalog.len(), cfg_keys.len());
        let unclassified: Vec<&str> = catalog
            .iter()
            .filter(|k| k.group == "other")
            .map(|k| k.name.as_str())
            .collect();
        assert!(
            unclassified.is_empty(),
            "unclassified knobs: {unclassified:?}"
        );
        for k in &catalog {
            assert_eq!(k.cli_flag, k.cli_option.is_some(), "{}", k.name);
            assert_ne!(
                k.cli_flag, k.config_only,
                "{}: cli_flag and config_only must be a partition",
                k.name
            );
        }
        // representative spot checks across the cli/config split
        let fe = catalog
            .iter()
            .find(|k| k.name == "function_emit_prob")
            .unwrap();
        assert!(fe.cli_flag);
        assert_eq!(fe.group, "structured_emission");
        assert_eq!(fe.validation, "[0.0, 1.0]");
        assert!(
            catalog
                .iter()
                .find(|k| k.name == "library_prob")
                .unwrap()
                .config_only
        );
        assert!(catalog.iter().find(|k| k.name == "seed").unwrap().cli_flag);
        let memory = catalog.iter().find(|k| k.name == "memory_form").unwrap();
        assert_eq!(memory.default, "legacy");
        assert_eq!(
            memory.validation,
            "legacy, async-read, byte-write, true-dual-port"
        );
        let steering = catalog.iter().find(|k| k.name == "steering").unwrap();
        assert_eq!(steering.default, serde_json::json!({}));
        assert_eq!(steering.cli_option.as_deref(), Some("--steer"));
    }

    /// `presets_catalog()` projects each preset with ONLY the knobs it sets —
    /// the unset (`null`) `Overrides` fields are filtered out (`.2b.2a`).
    #[test]
    fn presets_catalog_filters_unset_overrides() {
        let v = presets_catalog();
        let list = v["presets"].as_array().expect("presets array");
        assert_eq!(list.len(), 4);
        let sem = list
            .iter()
            .find(|p| p["name"] == "structured-emission-max")
            .expect("structured-emission-max present");
        let ovr = sem["overrides"].as_object().expect("overrides object");
        assert_eq!(ovr["function_emit_prob"], STRUCTURED_EMISSION_MAX_PROB);
        // unset knobs are filtered, not serialized as null
        assert!(!ovr.contains_key("seed"));
        assert!(!ovr.contains_key("flop_prob"));
    }

    #[test]
    fn validate_rejects_duplicate_and_mux_rate_probabilities_outside_unit_interval() {
        let mut cfg = Config {
            mux_arm_duplication_rate: 1.5,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::Probability { name, value }) => {
                assert_eq!(name, "mux_arm_duplication_rate");
                assert_eq!(value, 1.5);
            }
            other => panic!("expected mux_arm_duplication_rate probability error, got {other:?}"),
        }

        cfg = Config {
            operand_duplication_rate: -0.1,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::Probability { name, value }) => {
                assert_eq!(name, "operand_duplication_rate");
                assert_eq!(value, -0.1);
            }
            other => {
                panic!("expected operand_duplication_rate probability error, got {other:?}")
            }
        }
    }

    // --- COVERAGE-STEERED-GENERATION.2a: construction-time steering core -----

    #[test]
    fn steering_weight_resolves_per_knob_then_category_then_neutral() {
        let mut steering = SteeringConfig::default();
        steering.per_category.insert("state".to_string(), 3.0);
        steering.per_knob.insert("flop_prob".to_string(), 5.0);

        // per_knob wins over per_category for the same knob.
        assert_eq!(steering.weight(KnobId::FlopProb), 5.0);
        // FlopQFeedbackProb is in category "state" with no per_knob entry.
        assert_eq!(steering.weight(KnobId::FlopQFeedbackProb), 3.0);
        // A knob in an unmentioned category falls back to the neutral 1.0.
        assert_eq!(steering.weight(KnobId::ShareProb), 1.0);
    }

    #[test]
    fn steering_effective_prob_is_byte_exact_at_neutral() {
        // Empty steering short-circuits to today's exact prob.min(1.0).
        let empty = SteeringConfig::default();
        assert!(empty.is_empty());
        for &p in &[0.0_f64, 0.15, 0.3, 0.5, 0.8, 1.0, 1.5] {
            assert_eq!(empty.effective_prob(KnobId::FlopProb, p), p.min(1.0));
        }
        // An explicit neutral weight (1.0) must ALSO be bit-identical to
        // prob.min(1.0) — proving the multiplier math itself is exact at
        // weight 1.0, not merely the is_empty() short-circuit.
        let mut neutral = SteeringConfig::default();
        neutral.per_category.insert("state".to_string(), 1.0);
        assert!(!neutral.is_empty());
        for &p in &[0.0_f64, 0.15, 0.3, 0.5, 0.8, 1.0] {
            assert_eq!(neutral.effective_prob(KnobId::FlopProb, p), p.min(1.0));
        }
    }

    #[test]
    fn steering_effective_prob_clamps_into_unit_interval() {
        let mut steering = SteeringConfig::default();
        steering.per_knob.insert("flop_prob".to_string(), 100.0);
        // 0.15 * 100 = 15.0 -> clamped to 1.0 (rules-first: still one draw).
        assert_eq!(steering.effective_prob(KnobId::FlopProb, 0.15), 1.0);
        steering.per_knob.insert("flop_prob".to_string(), 0.0);
        // 0.15 * 0.0 = 0.0 -> fully suppressed.
        assert_eq!(steering.effective_prob(KnobId::FlopProb, 0.15), 0.0);
    }

    // --- COVERAGE-STEERED-GENERATION.2c.1: the `--steer` shim ------------------

    #[test]
    fn set_weight_classifies_knob_name_vs_category_vs_unknown() {
        let mut s = SteeringConfig::default();
        // A knob name lands in per_knob.
        s.set_weight("flop_prob", 2.0).unwrap();
        assert_eq!(s.per_knob.get("flop_prob"), Some(&2.0));
        assert!(s.per_category.is_empty());
        // A category name lands in per_category.
        s.set_weight("hierarchy", 0.5).unwrap();
        assert_eq!(s.per_category.get("hierarchy"), Some(&0.5));
        // An unknown key errors (and names the categories).
        let err = s.set_weight("not_a_key", 1.0).unwrap_err();
        assert!(matches!(err, ConfigError::UnknownSteerKey { .. }));
        assert!(err.to_string().contains("hierarchy"));
        // Re-setting overwrites (so --steer composes with a preset block).
        s.set_weight("flop_prob", 3.0).unwrap();
        assert_eq!(s.per_knob.get("flop_prob"), Some(&3.0));
    }

    #[test]
    fn resolve_config_applies_steer_overrides() {
        // `--steer state=4 flop_prob=2` fills per_category / per_knob; the merged
        // weights validate; an empty steer leaves steering empty (byte-identical).
        let overrides = Overrides {
            steer: vec![("state".to_string(), 4.0), ("flop_prob".to_string(), 2.0)],
            ..Default::default()
        };
        let cfg = resolve_config(Config::default(), None, &overrides, 7).unwrap();
        assert_eq!(cfg.steering.per_category.get("state"), Some(&4.0));
        assert_eq!(cfg.steering.per_knob.get("flop_prob"), Some(&2.0));

        // No --steer ⇒ steering stays empty ⇒ DUT byte-identical path.
        let plain = resolve_config(Config::default(), None, &Overrides::default(), 7).unwrap();
        assert!(plain.steering.is_empty());
    }

    #[test]
    fn resolve_config_rejects_unknown_steer_key() {
        let overrides = Overrides {
            steer: vec![("bogus".to_string(), 2.0)],
            ..Default::default()
        };
        let err = resolve_config(Config::default(), None, &overrides, 0).unwrap_err();
        assert!(matches!(err, ConfigError::UnknownSteerKey { .. }));
    }

    #[test]
    fn resolve_config_rejects_negative_steer_weight() {
        // A bad weight is caught by validate() after the merge.
        let overrides = Overrides {
            steer: vec![("state".to_string(), -1.0)],
            ..Default::default()
        };
        let err = resolve_config(Config::default(), None, &overrides, 0).unwrap_err();
        assert!(matches!(err, ConfigError::SteeringWeight { .. }));
    }

    #[test]
    fn validate_rejects_negative_or_nonfinite_steering_weight() {
        let mut cfg = Config::default();
        cfg.steering.per_knob.insert("flop_prob".to_string(), -0.5);
        match cfg.validate() {
            Err(ConfigError::SteeringWeight { key, value }) => {
                assert_eq!(key, "flop_prob");
                assert_eq!(value, -0.5);
            }
            other => panic!("expected SteeringWeight rejection, got {other:?}"),
        }

        let mut cfg = Config::default();
        cfg.steering
            .per_category
            .insert("state".to_string(), f64::INFINITY);
        match cfg.validate() {
            Err(ConfigError::SteeringWeight { key, value }) => {
                assert_eq!(key, "state");
                assert!(value.is_infinite());
            }
            other => panic!("expected SteeringWeight rejection for non-finite, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_nonnegative_steering_weights() {
        let mut cfg = Config::default();
        cfg.steering.per_knob.insert("flop_prob".to_string(), 0.0);
        cfg.steering
            .per_category
            .insert("hierarchy".to_string(), 7.5);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn empty_steering_is_omitted_from_serialization() {
        // Byte-identity of --dump-config when unset: a default Config must
        // not serialize a `steering` block at all.
        let json = serde_json::to_string(&Config::default()).expect("serialize default config");
        assert!(
            !json.contains("steering"),
            "default Config must omit the empty steering block; got: {json}"
        );

        // A populated steering block round-trips.
        let mut cfg = Config::default();
        cfg.steering.per_category.insert("state".to_string(), 2.0);
        let json = serde_json::to_string(&cfg).expect("serialize steered config");
        assert!(json.contains("steering"));
        let back: Config = serde_json::from_str(&json).expect("deserialize steered config");
        assert_eq!(back.steering, cfg.steering);

        // A config JSON with no steering key deserializes to empty/neutral.
        let back: Config =
            serde_json::from_str(&serde_json::to_string(&Config::default()).unwrap()).unwrap();
        assert!(back.steering.is_empty());
    }

    #[test]
    fn validate_rejects_cdc_synchronizer_stage_counts_below_two() {
        let cfg = Config {
            cdc_synchronizer_stages: 1,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::CdcSynchronizerStagesTooSmall(stages)) => assert_eq!(stages, 1),
            other => panic!("expected cdc stage-count rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_ram_abort_pct_above_100() {
        let cfg = Config {
            ram_abort_pct: 101,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::RamAbortPctRange(pct)) => assert_eq!(pct, 101),
            other => panic!("expected ram_abort_pct range rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_ram_abort_pct_boundaries_and_off_sentinel() {
        // 0 = off, 100 = full, both valid; the governor knobs default off.
        for pct in [0u32, 1, 88, 100] {
            let cfg = Config {
                ram_abort_pct: pct,
                max_rss_mb: 4096,
                ..Config::default()
            };
            assert!(cfg.validate().is_ok(), "pct {pct} should validate");
        }
        assert_eq!(Config::default().max_rss_mb, 0);
        assert_eq!(Config::default().ram_abort_pct, 0);
    }

    #[test]
    fn effective_factorization_level_respects_identity_mode() {
        let mut cfg = Config {
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            ..Config::default()
        };
        assert_eq!(
            cfg.effective_factorization_level(),
            FactorizationLevel::EGraph
        );

        cfg.identity_mode = IdentityMode::Relaxed;
        assert_eq!(
            cfg.effective_factorization_level(),
            FactorizationLevel::None
        );
    }

    #[test]
    fn sv_version_defaults_to_floor_and_orders_and_permits_correctly() {
        // Default is the honest floor — the byte-identical contract.
        assert_eq!(SvVersion::default(), SvVersion::Sv2012);
        assert_eq!(Config::default().sv_version, SvVersion::Sv2012);

        // Declaration order is the standard order, so `permits` is "target
        // is at least the introducing standard".
        assert!(SvVersion::Sv2012 < SvVersion::Sv2017);
        assert!(SvVersion::Sv2017 < SvVersion::Sv2023);

        // Down-gating bound: a 2012 target permits only 2012 constructs;
        // a 2023 target permits everything; a construct's own standard is
        // always permitted by itself.
        assert!(SvVersion::Sv2012.permits(SvVersion::Sv2012));
        assert!(!SvVersion::Sv2012.permits(SvVersion::Sv2017));
        assert!(!SvVersion::Sv2012.permits(SvVersion::Sv2023));
        assert!(SvVersion::Sv2017.permits(SvVersion::Sv2012));
        assert!(SvVersion::Sv2017.permits(SvVersion::Sv2017));
        assert!(!SvVersion::Sv2017.permits(SvVersion::Sv2023));
        assert!(SvVersion::Sv2023.permits(SvVersion::Sv2012));
        assert!(SvVersion::Sv2023.permits(SvVersion::Sv2023));

        assert_eq!(SvVersion::Sv2012.ieee_standard(), "1800-2012");
        assert_eq!(SvVersion::Sv2017.ieee_standard(), "1800-2017");
        assert_eq!(SvVersion::Sv2023.ieee_standard(), "1800-2023");
    }

    #[test]
    fn sv_version_serde_uses_bare_year_spelling_and_defaults_when_absent() {
        // Bare-year spelling on the wire (dump-config / introspection).
        assert_eq!(
            serde_json::to_string(&SvVersion::Sv2017).unwrap(),
            "\"2017\""
        );
        assert_eq!(
            serde_json::from_str::<SvVersion>("\"2023\"").unwrap(),
            SvVersion::Sv2023
        );

        // Backward-compat (`#[serde(default)]`): an old full config JSON
        // that predates the field — every other key present, `sv_version`
        // absent — still deserializes, falling back to the floor.
        let mut v = serde_json::to_value(Config::default()).unwrap();
        v.as_object_mut().unwrap().remove("sv_version");
        assert!(
            v.get("sv_version").is_none(),
            "sv_version must be absent for this test to be meaningful"
        );
        let cfg: Config = serde_json::from_value(v).unwrap();
        assert_eq!(cfg.sv_version, SvVersion::Sv2012);
    }

    #[test]
    fn validate_rejects_unsupported_hierarchy_depth() {
        let cfg = Config {
            hierarchy_depth: 2,
            num_leaf_modules: 2,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::HierarchyDepthUnsupported(depth)) => assert_eq!(depth, 2),
            other => panic!("expected hierarchy depth rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_zero_leaf_count_when_hierarchy_enabled() {
        let cfg = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 0,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::HierarchyRequiresLeafModules(count)) => assert_eq!(count, 0),
            other => panic!("expected hierarchy leaf-count rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_child_instance_count_without_hierarchy() {
        let cfg = Config {
            hierarchy_depth: 0,
            num_child_instances: 3,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::ChildInstancesRequireHierarchy(count)) => assert_eq!(count, 3),
            other => panic!("expected child-instance-count rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_on_demand_hierarchy_knob_without_hierarchy() {
        let cfg = Config {
            hierarchy_child_source_mode: HierarchyChildSourceMode::OnDemand,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::HierarchyChildSourceRequiresHierarchy(mode)) => {
                assert_eq!(mode, HierarchyChildSourceMode::OnDemand);
            }
            other => panic!("expected hierarchy child-source rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_on_demand_wrapper_without_explicit_child_instances() {
        let cfg = Config {
            hierarchy_depth: 1,
            hierarchy_child_source_mode: HierarchyChildSourceMode::OnDemand,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::OnDemandWrapperRequiresChildInstances) => {}
            other => panic!("expected on-demand wrapper child-count rejection, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_leaf_library_knob_in_on_demand_wrapper_mode() {
        let cfg = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 4,
            hierarchy_child_source_mode: HierarchyChildSourceMode::OnDemand,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::LeafLibraryRequiresLibrarySourcing(count)) => {
                assert_eq!(count, 2);
            }
            other => panic!("expected on-demand leaf-library rejection, got {other:?}"),
        }
    }

    #[test]
    fn effective_num_child_instances_preserves_legacy_zero_as_leaf_count() {
        let cfg = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 4,
            num_child_instances: 0,
            ..Config::default()
        };
        assert_eq!(cfg.effective_num_child_instances(), 4);

        let cfg = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 4,
            num_child_instances: 7,
            ..Config::default()
        };
        assert_eq!(cfg.effective_num_child_instances(), 7);

        let cfg = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 0,
            num_child_instances: 5,
            hierarchy_child_source_mode: HierarchyChildSourceMode::OnDemand,
            ..Config::default()
        };
        assert_eq!(cfg.effective_num_child_instances(), 5);
    }

    #[test]
    fn effective_hierarchy_ranges_support_legacy_exact_and_new_bounded_modes() {
        let legacy = Config {
            hierarchy_depth: 1,
            num_leaf_modules: 4,
            num_child_instances: 7,
            ..Config::default()
        };
        assert_eq!(legacy.effective_hierarchy_depth_range(), Some((1, 1)));
        assert_eq!(legacy.effective_child_instance_range(), Some((7, 7)));

        let ranged = Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 4,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 5,
            child_instances_per_module_by_depth: BTreeMap::from([(
                1,
                CountRange { min: 4, max: 4 },
            )]),
            ..Config::default()
        };
        assert_eq!(ranged.effective_hierarchy_depth_range(), Some((2, 4)));
        assert_eq!(ranged.effective_child_instance_range(), Some((2, 5)));
        assert_eq!(
            ranged.effective_child_instance_range_for_parent_depth(0),
            Some((2, 5))
        );
        assert_eq!(
            ranged.effective_child_instance_range_for_parent_depth(1),
            Some((4, 4))
        );
    }

    #[test]
    fn validate_accepts_bounded_recursive_hierarchy_ranges() {
        let cfg = Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 3,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 4,
            child_instances_per_module_by_depth: BTreeMap::from([
                (0, CountRange { min: 4, max: 4 }),
                (1, CountRange { min: 2, max: 2 }),
            ]),
            ..Config::default()
        };
        cfg.validate()
            .expect("bounded recursive hierarchy range should be valid");
    }

    #[test]
    fn validate_rejects_conflicting_exact_and_range_hierarchy_knobs() {
        let cfg = Config {
            hierarchy_depth: 1,
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 3,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 4,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::HierarchyDepthConflict { exact, min, max }) => {
                assert_eq!(exact, 1);
                assert_eq!(min, 2);
                assert_eq!(max, 3);
            }
            other => panic!("expected hierarchy depth conflict, got {other:?}"),
        }

        let cfg = Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 3,
            num_child_instances: 5,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 4,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::ChildInstancesConflict { exact, min, max }) => {
                assert_eq!(exact, 5);
                assert_eq!(min, 2);
                assert_eq!(max, 4);
            }
            other => panic!("expected child instance conflict, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_invalid_hierarchy_ranges() {
        let cfg = Config {
            min_hierarchy_depth: 0,
            max_hierarchy_depth: 2,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 4,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::HierarchyDepthRange { min, max }) => {
                assert_eq!(min, 0);
                assert_eq!(max, 2);
            }
            other => panic!("expected hierarchy depth range rejection, got {other:?}"),
        }

        let cfg = Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 3,
            min_child_instances_per_module: 0,
            max_child_instances_per_module: 4,
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::ChildInstancesRange { min, max }) => {
                assert_eq!(min, 0);
                assert_eq!(max, 4);
            }
            other => panic!("expected child instance range rejection, got {other:?}"),
        }

        let cfg = Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 3,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 4,
            child_instances_per_module_by_depth: BTreeMap::from([(
                3,
                CountRange { min: 2, max: 2 },
            )]),
            ..Config::default()
        };
        match cfg.validate() {
            Err(ConfigError::ChildInstancesByDepthOutOfRange {
                depth,
                max_parent_depth,
                max_hierarchy_depth,
            }) => {
                assert_eq!(depth, 3);
                assert_eq!(max_parent_depth, 2);
                assert_eq!(max_hierarchy_depth, 3);
            }
            other => panic!("expected per-depth range rejection, got {other:?}"),
        }
    }
}
