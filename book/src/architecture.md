# Architecture of the Rust Implementation

> **Reading an evidence-bank citation.** A bare `anvil-<name>` below names the
> **run** that produced a result, not a directory you can open. Banks cited
> before decision `0030` lived under the OS temp dir and are **gone**; they are
> listed as historical breadcrumbs in `docs/evidence/INVENTORY.md` §1, and the
> way to re-verify one is to re-run its named gate command. Banks recorded since
> `0030` carry a committed digest in `docs/evidence/`.

## Crate layout

```text
src/
├── main.rs          # CLI entry point (clap-derived); Cargo's
│                    # default run target is `anvil`, so plain
│                    # cargo run -- ... invokes this generator even
│                    # with src/bin/tool_matrix.rs present. Covers every
│                    # motif knob as a dedicated flag; wires the
│                    # tracing-subscriber from --trace <level> and
│                    # --trace-file.
├── lib.rs           # public API, re-exports Config, Generator, Module,
│                    # Design.
│                    # Trace infrastructure: TRACE_DEBUG AtomicBool,
│                    # set_trace_debug(bool), trace_verbose! macro
│                    # (gates tracing::trace! behind the debug flag so
│                    # --trace debug is strictly more verbose than high).
├── metrics.rs       # Post-hoc structural metrics walker.
│                    # compute(&Module) → Metrics { size, per-kind counts,
│                    # fanout stats, depth histogram, block counters,
│                    # AST-instance saturation, operand-arity distribution,
│                    # ... }. Serde-serializable.
├── config.rs        # Config struct + serde + CLI overlay + validation.
│                    # ConstructionStrategy enum (Sequential / Shuffled /
│                    # Interleaved / GraphFirst — the last a silent alias
│                    # for Interleaved). IdentityMode enum (`relaxed`
│                    # vs `node-id`) plus FactorizationLevel along the
│                    # chain none → cse → operand-unique →
│                    # commutative → associative → constant-fold →
│                    # peephole → e-graph (default request; bounded
│                    # semantic fragment live at the top rung).
├── ir/
│   ├── mod.rs       # re-exports.
│   ├── types.rs     # Module, Port, Node, GateOp (with Hash derive),
│   │                # Flop, FlopKind, FlopMux, MuxArm, DepSet,
│   │                # Design, Instance.
│   │                # Module
│   │                # carries construction-time dedup tables
│   │                # (gate_instances, const_instances), per-module
│   │                # knob mirrors (max_ast_instances,
│   │                # mux_arm_duplication_rate,
│   │                # operand_duplication_rate, identity_mode,
│   │                # factorization_level),
│   │                # and live counters (fold_identities_applied,
│   │                # peephole_rewrites_applied,
│   │                # flatten_associative_applied, flops_merged,
│   │                # fsms_merged, semantic_gates_merged,
│   │                # nodes_compacted,
│   │                # block-build counters, knob_rolls).
│   │                # API: intern_gate() runs the full factorization
│   │                # ladder (flatten_associative → commutative sort →
│   │                # fold_constants → apply_peephole → CSE dedup)
│   │                # and returns (NodeId, is_new). intern_constant()
│   │                # is the constant analogue. Inline unit tests
│   │                # pin each layer's contract.
│   ├── knob_id.rs   # the STEERING TAXONOMY, not circuit IR: which
│   │                # generator decisions are steerable, what each is
│   │                # called on the wire, and which coverage family it
│   │                # belongs to. One `knob_ids!` macro table generates
│   │                # `enum KnobId` plus all()/name()/category(), so a
│   │                # new knob is one row and the four cannot disagree.
│   ├── knob_roll.rs # KnobRollCounters + roll_knob_into, the crate's
│   │                # ONLY steering-aware roll primitive: it applies the
│   │                # steering prior and records the attempt/fire in one
│   │                # place. Its writers are private to this module, so a
│   │                # second, unsteered primitive does not compile.
│   ├── compact.rs   # Post-construction finalisation helpers:
│   │                # bounded semantic gate merge + endpoint-aware
│   │                # flop merge after D-cones exist,
│   │                # plus compact_node_ids BFS from roots dropping
│   │                # unreachable gates and remapping NodeIds across
│   │                # m.nodes / m.drives / m.flops / dedup tables.
│   │                # Keeps orphan-producing rewrites Rule-18-clean at
│   │                # module finalisation. Inline unit tests.
│   └── validate.rs  # invariant + canonical-state + per-gate shape
│                    # checker, plus design-level hierarchy
│                    # validation; inline unit tests.
├── gen/
│   ├── mod.rs       # Generator struct, public entry points.
│   ├── cone.rs      # fanin-cone recursion (combinational + sequential);
│   │                # DAG-sharing fork; flop-mux assembly (one-hot,
│   │                # encoded); priority-encoder, comb-mux, linear-
│   │                # combination, const-shift, const-comparand motifs;
│   │                # snapshot/rollback for Rule 18 α enforcement;
│   │                # interleaved frame machine with existing-operand
│   │                # anti-collapse fallback; pick_terminal tiers
│   │                # (+ pick_terminal_dep_bearing strict variant);
│   │                # inline unit tests.
│   ├── module.rs    # leaf-module generator (clk/rst_n reservation,
│   │                # pool seeding, output cones, worklist drain,
│   │                # Rule 18 safety-net orphan audit).
│   ├── hierarchy.rs # current Phase 4 slice: legacy exact depth-1
│   │                # wrapper lane plus bounded recursive lane.
│   │                # Both now also expose explicit child sourcing
│   │                # (library vs on-demand), and both build
│   │                # parent-side layers over child InstanceOutput
│   │                # leaves, sibling-routed child-input binding,
│   │                # parent-composed child-input binding,
│   │                # helper-instance sources, and optional local
│   │                # parent flops.
│   └── pool.rs      # SignalPool (width-indexed, cloneable for rewind).
└── emit/
    ├── mod.rs       # re-exports.
    └── sv.rs        # IR -> SystemVerilog. Dumb serialiser per doctrine —
                     # no filtering, no reachability checks. build_names
                     # assigns each gate a <kind>_<N> name (Rule 12);
                     # flops are flop_<id>; also emits design-aware
                     # child-module instantiations. Inline unit tests.
```

Phase 4 is `done` (closed `2026-05-16` by the `PHASE-4-HIERARCHY.3`
scope-cut against explicit `ROADMAP.md` exit criteria; closing artifact
r87, `coverage_gaps = []`, 840/0): `src/gen/hierarchy.rs` owns both the
older exact depth-1 wrapper lane and the newer bounded recursive
hierarchy lane. The older wrapper-baseline surface has a repo-owned closure gate
in `tool_matrix`, and current HEAD now extends hierarchy with both
parent-side composition, bounded recursive tree planning, mixed-depth
leaf shaping inside a requested depth interval, and depth-specific
branching overrides, plus real child-input routing surfaces,
helper-instance sources for parent-composed child-input cones, direct
sibling routes, direct registered sibling routes, registered child-input
D cones, and parent-output cones, and an explicit local-parent-state
axis.

## Bounded-memory generation (the resource envelope)

ANVIL writes each artifact and its manifest entry as it completes,
keeping only the current entry in memory. An optional node budget steers
cone construction and an optional governor can stop the batch at an
output checkpoint.

1. **Streamed directory output** (`src/manifest.rs`). For `--out DIR`
   runs the `manifest.json` array is written element-by-element, so peak
   metadata memory is O(1) in `--count` instead of O(`--count`). The
   `.sv` files were always streamed (generate → emit → write → drop). The
   bytes on disk are byte-identical to the previous accumulate-then-print
   path.
2. **Per-module construction node budget** (`max_nodes_per_module`,
   config-only; see [Knobs](knobs.md)). After reaching the budget, cone
   construction steers toward existing terminals. Closing open cones
   can still add nodes, so this is a soft budget for one module's node
   arena. Set it to `0` for unlimited construction, the default.
3. **Process RAM/RSS governor** (`src/mem_guard.rs`; `--max-rss-mb` /
   `--ram-abort-pct`). Before starting each module or design in the
   `--out` loop, it samples the process RSS and/or the host's used RAM.
   A sample at or above the configured threshold stops the run with
   exit code `99` and reports the reason, seed, and effective knobs.
   Completed RTL remains on disk. The OS reads are best-effort (Linux
   `/proc`, macOS `ps` and `memory_pressure`). Both knobs default to `0`,
   which disables sampling.

Memory can grow during construction of a module or design. Use
`scripts/ram_guard.sh` to poll the host while the job runs, and size the
workload for the available headroom between polls. See [Knobs](knobs.md)
and the "Resource-safe runs" section of `USER_GUIDE.md` for examples.
The guard launches the workload in its own process group. Its memory checks
stay with the supervisor, and crossing the threshold stops the workload group
with guard exit code `99`.

## Dependency direction

```text
main  ->  lib  ->  gen  ->  ir
                    |        ^
                    v        |
                   emit -----+
```

- `ir` has zero dependencies on other modules.
- `gen` depends on `ir` (builds IR).
- `emit` depends on `ir` (reads IR).
- `gen` and `emit` do not depend on each other.
- `main` wires it all together.
- `src/bin/tool_matrix.rs` delegates to `src/matrix_runner.rs`. The library
  runner uses the crate API to generate a curated scenario matrix, run
  Verilator/Yosys/Icarus acceptance checks, and assemble a report for
  the caller. The CLI saves
  it and applies the exit rule. MCP's `matrix_run` uses the ordinary runner
  in-process, checks its request budget between generated units, and
  returns the report from a temporary workspace. Yosys is an explicit harness
  axis: the binary can run the
  current stable `synth -noabc` path, the explicit ABC-enabled
  `synth -noabc; abc -script "+strash;dretime;map"; opt -fast; check` path, or both as
  separate sub-runs per generated file. Icarus is opt-in through
  `--iverilog-compile`, which shells `iverilog -g2012` and records a
  warning-clean compile/elaboration result without running a testbench.

This means `ir` can be tested in isolation, `emit` can be tested with
hand-constructed IRs (no need to invoke the generator), and `gen` can
be tested by inspecting the IR it produces without ever emitting SV.

## Is the current codebase suited to the goal?

Yes, as a foundation.

The present decomposition already matches ANVIL's problem:

- `gen` constructs typed IR rather than text;
- `ir/types.rs` provides one combinational identity chokepoint;
- `ir/compact.rs` owns post-drain state/reachability finalisation;
- `ir/validate.rs` owns the invariant contract; and
- `emit/sv.rs` stays dumb and therefore honest.

That is the correct architectural shape for a signoff-grade legal-RTL
generator. What remains is to keep four steering gaps explicit rather
than accidental:

1. **Feature breadth**
   The current engine is still centered on the leaf-module generator in
   `src/gen/module.rs`, with a live hierarchy planner above it in
   `src/gen/hierarchy.rs`. Richer structured ops and the current
   hierarchy slice are now real generator surfaces; parameterization,
   aggregates, memories, FSMs, and the multi-artifact lanes are real
   surfaces too. The five post-phase follow-up trees registered on
   2026-06-05 are now closed or explicitly bounded at their current
   proof/tool limits, so future breadth work should start from a new
   task-tree leaf rather than treating the old frontier as still open.
2. **`NodeId` as identity**
   Full factorization is only partially realized today. Combinational
   identity flows through `Module::intern_gate`, a bounded semantic
   gate-merge fragment now lives at the `e-graph` rung after
   construction, endpoint-aware duplicate flops merge after drain, and
   deterministic duplicate FSM blocks merge when their selector proof
   and table/encoding/output signatures match. Broader state
   equivalence is still incomplete; current memories deliberately stay
   instance-local because their array contents are not reset-defined,
   and hierarchy identity remains structural-only beyond the current
   canonical module-signature dedup pass.
3. **Tool-clean industrialization**
   Internal tests are strong, and a repo-owned `tool_matrix` harness
   now exists. Its current focused smoke matrix is green across four
   enabled columns: 17/0 in Verilator, 17/0 in Yosys without ABC, 17/0
   in Yosys with ABC, and 17/0 in the opt-in Icarus Verilog
   compile/elaboration column. The harness treats warnings as failures,
   so "green" means no errors and no warnings. It has explicit Yosys
   mode selection (`without-abc`, `with-abc`, or `both`) and an
   explicit `--iverilog-compile` acceptance column. The Yosys
   ABC-enabled path names its own short script (`strash; dretime; map`,
   which is what the `abc -fast` flag ran before Yosys removed it) rather
   than using ABC's default. The default first emitted a non-actionable
   warning bucket on extracted combinational subnetworks, and on Yosys 0.68
   it took 495 seconds on a 58-line generated module, against 0.30 seconds
   for the short script, to remove 21 of 13,977 AND gates. The path to
   the current green state needed construction-time comparison proofs,
   a post-construction exact-value cleanup pass on the settled graph,
   a repo-owned ABC script choice, and static structured-gate lowering
   in the emitter so constant-controlled case/casez/for-fold blocks do
   not produce empty-sensitivity `always_comb` warnings. That evidence
   layer must keep growing with each new motif family until the larger
   phase-exit sweeps are equally boring.
4. **Structure-first doctrine**
   The codebase is intentionally optimized for structural legitimacy and
   synthesizability, not for proving whole-module intended behavior.
   The missing work is more legal interaction richness, not a bundled
   oracle.

## Key types at a glance

```rust,ignore
// ir/types.rs
pub struct Module {
    pub name: String,
    pub inputs: Vec<Port>,
    pub outputs: Vec<Port>,
    pub clock: Option<PortId>,
    pub reset: Option<PortId>,
    pub nodes: Vec<Node>,
    pub flops: Vec<Flop>,
    pub drives: Vec<(PortId, NodeId)>,
    // Construction-time CSE tables:
    gate_instances:  HashMap<(GateOp, Vec<NodeId>, u32), Vec<NodeId>>,
    const_instances: HashMap<(u32, u128),              Vec<NodeId>>,
    // Per-module knob mirrors:
    pub max_ast_instances:        u32,
    pub mux_arm_duplication_rate: f64,
    pub operand_duplication_rate: f64,
    pub identity_mode:            IdentityMode,
    pub factorization_level:      FactorizationLevel,
    // Block-build live counters:
    pub priority_encoder_built:  u32,
    pub comb_mux_one_hot_built:  u32,
    pub comb_mux_encoded_built:  u32,
    pub case_mux_built:          u32,
    pub casez_mux_built:         u32,
    pub for_fold_built:          u32,
    // Factorization-layer live counters:
    pub fold_identities_applied:     u64,
    pub peephole_rewrites_applied:   u64,
    pub flatten_associative_applied: u64,
    pub flops_merged:                u32,
    pub fsms_merged:                 u32,
    pub semantic_gates_merged:       u32,
    pub nodes_compacted:             u32,
    // Per-knob probability-roll counters:
    pub knob_rolls:                  KnobRollCounters,
}
impl Module {
    /// Single chokepoint for gate creation. Runs the full
    /// effective identity mode in order: associative flattening →
    /// commutative sort → constant fold → peephole → CSE, with
    /// `identity_mode = Relaxed` forcing the effective level to
    /// `None`. See `book/src/factorization.md` for the
    /// layer-by-layer view.
    pub fn intern_gate(&mut self, op, operands, width, deps) -> (NodeId, bool);
    pub fn intern_constant(&mut self, width, value) -> (NodeId, bool);

    // (Layer helpers, `pub(crate)`):
    //   fn flatten_associative(&mut self, op, operands, width) -> Option<(NodeId, bool)>;
    //   fn fold_constants     (&mut self, op, operands, width) -> Option<(NodeId, bool)>;
    //   fn apply_peephole     (&mut self, op, operands, width) -> Option<(NodeId, bool)>;
}

// ir/compact.rs
/// Post-construction bounded semantic gate-sharing pass. Under
/// `identity_mode = node-id` with effective level `>= e-graph`,
/// merges same-width combinational cones proven equivalent over
/// the same canonical leaf endpoints, within the current
/// support/node/work proof budget.
pub fn merge_equivalent_gates(m: &mut Module) -> u32;

/// Post-remap associative normalization pass. Re-runs the live
/// Associative layer on the settled graph after remap-producing
/// cleanup passes have changed which already-built node an
/// operand points at.
pub fn flatten_posthoc_associative_gates(m: &mut Module) -> u32;

/// Post-drain endpoint-preserving state-sharing pass. Under
/// `identity_mode = node-id` with effective level `>= cse`,
/// merges flops with equal `width`, reset, and equal D-cone
/// meaning over the same canonical leaf endpoints.
/// Returns the number of duplicate flops removed
/// (`Metrics::flops_merged`).
pub fn merge_equivalent_flops(m: &mut Module) -> u32;

/// Post-construction deterministic FSM-sharing pass. Under
/// `identity_mode = node-id` with effective level `>= cse`,
/// merges generated FSM blocks with equal selector proof,
/// encoding, transition table, Moore-output table, and output
/// width. Returns the number of duplicate FSMs removed
/// (`Metrics::fsms_merged`).
pub fn merge_equivalent_fsms(m: &mut Module) -> u32;

/// Post-construction BFS-reachability pass. Drops unreachable
/// gates, remaps every `NodeId` holder across `m.nodes` /
/// `m.drives` / `m.flops` / dedup tables. Called at the end of
/// `generate_leaf_module`. Returns the count of removed nodes
/// (surfaced via `Metrics::nodes_compacted`).
pub fn compact_node_ids(m: &mut Module) -> u32;

// ir/knob_id.rs — per-probability-roll telemetry + steering taxonomy.
// One table generates the enum and all three projections, so the
// authoritative list of knobs is the table itself; read it there
// rather than from a copy that can fall behind.
knob_ids! {
    /// `Config::flop_prob` — per-depth chance that a leaf is a flop block.
    FlopProb => "flop_prob", "state";
    /// `Config::share_prob` — chance of a DAG-sharing fork at operand slots.
    ShareProb => "share_prob", "sharing";
    // … one row per steerable knob, grouped by coverage category …
}
// expands to:
pub enum KnobId { FlopProb, ShareProb, /* … */ }
impl KnobId {
    pub fn all() -> &'static [KnobId];      // every knob, in table order
    pub fn name(&self) -> &'static str;     // the wire key in Metrics
    pub fn category(&self) -> &'static str; // the coverage family
}

// ir/knob_roll.rs — the one steering-aware roll primitive.
pub struct KnobRollCounters { /* private attempts/fires maps */ }
impl KnobRollCounters {
    pub fn attempts(&self) -> &HashMap<KnobId, u64>;  // read-only
    pub fn fires(&self)    -> &HashMap<KnobId, u64>;  // read-only
}
/// Applies the steering prior, draws once, records the attempt and the
/// fire. The only writer of the counters — a second roll primitive that
/// skipped the prior would not compile.
pub fn roll_knob_into(c: &mut KnobRollCounters, s: &SteeringConfig,
                      rng: &mut impl Rng, knob: KnobId, prob: f64) -> bool;

pub enum Node {
    PrimaryInput{..}, Constant{..}, FlopQ{..}, InstanceOutput{..}, Gate{..}
}
pub enum GateOp {
    And, Or, Xor, Not,              // bitwise (Not is unary)
    Add, Sub, Mul,                  // arithmetic
    Eq, Neq, Lt, Gt, Le, Ge,        // comparisons (1-bit output)
    Mux,                            // [sel, a, b]
    CaseMux, CasezMux,              // procedural combinational cases
    ForFold { kind, trip_count, chunk_width }, // bounded always_comb for
    Slice { hi: u32, lo: u32 },
    Concat,                         // variadic
    RedAnd, RedOr, RedXor,          // unary reductions (1-bit output)
    Shl, Shr,                       // [value, amount]
}
pub enum FlopKind { ZeroDefault, QFeedback }
pub enum FlopMux { None, OneHot(Vec<MuxArm>), Encoded { sel, data } }
pub struct Flop { id, width, d, q, reset_val, reset_kind, enable, kind, mux }
pub struct DepSet(BTreeSet<u32>);

// config.rs
pub enum ConstructionStrategy { Sequential, Shuffled, Interleaved, GraphFirst }
pub enum IdentityMode { Relaxed, NodeId }
pub enum FactorizationLevel {
    None, Cse, OperandUnique, Commutative,
    Associative, ConstantFold, Peephole, EGraph,
}

// gen/mod.rs
pub struct Generator { rng: ChaCha8Rng, cfg: Config, ... }
impl Generator {
    pub fn new(cfg: Config) -> Self;
    pub fn generate_module(&mut self) -> Module;
    pub fn generate_design(&mut self) -> Design;   // depth-0 leaf, exact depth-1 wrapper, or bounded recursive hierarchy
}

// metrics.rs
pub struct Metrics { /* ~25 public fields; see module doc */ }
pub fn compute(m: &Module) -> Metrics;
pub struct DesignMetrics {
    /* hierarchy composition facts, canonical/semantic module signatures */
}
pub fn compute_design(d: &Design) -> DesignMetrics;

// emit/sv.rs
pub fn to_sv(m: &Module) -> String;
pub fn to_sv_in_design(m: &Module, design: &Design) -> String;
pub fn to_sv_design(design: &Design) -> String;

// lib.rs
pub fn set_trace_debug(enabled: bool);
pub fn trace_debug_enabled() -> bool;
#[macro_export] macro_rules! trace_verbose { ... }
```

## Signed scalar expressions in the IR

The DUT generator uses unsigned operator semantics by default. The opt-in
signed arithmetic design in `CAPABILITY-BREADTH-EXPANSION.7b` keeps the graph's
fixed-width bit vectors and gives the new operators explicit signed
interpretation. A signed operation reads the sign bit at the operand's
declared width, and its result is an ordinary bit vector at the result
width. The surrounding expression can then apply its own conversion.

For example, `5'($signed(4'h8))` widens the two's-complement value `-8`
to `5'h18`. Widening the unsigned value `4'h8` gives `5'h08` instead.
In a signed comparison, both operands have the same width. A mixed
comparison reserves one extra bit above the unsigned operand and
zero-extends it before entering the signed expression. This keeps a
nonnegative value nonnegative even when its original high bit is set.

```systemverilog
wire signed [4:0] signed_a = 5'($signed(a));  // a has four bits
wire signed [4:0] nonnegative_b = $signed({1'b0, b});
assign less = signed_a < nonnegative_b;
assign shifted = $unsigned($signed(a) >>> amount);
```

The last expression returns the original width of `a`. A right shift by
at least that width produces all sign bits. A left shift past the width
produces all zero bits. A subsequent unsigned consumer reads the
ordinary result bits, including in an unsigned ternary. The unsigned
interval proof treats a signed result as unknown at its width until a
sound transfer for those result bits is available.

The authored test fixture exercises those casts, arithmetic shifts,
narrowing, comparison and fixed-width negation. The fixture accepts every
four-bit `a`, `b` and shift amount with both ternary selector values.

<!-- book-test: skip — runs an authored simulator fixture in the repository checkout -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/signed-contract-XXXXXX)
export TMPDIR="$PWD/$out"
iverilog -g2012 -DANVIL_SIGNED_CONTRACT_TEST -s signed_scalar_contract_tb \
  -o "$out/reference.vvp" tests/fixtures/signed_scalar_contract.sv
vvp "$out/reference.vvp"
```

The example runs the SystemVerilog reference directly. Authored IR
supports the signed resize, comparison, shifts, arithmetic and negation
that it demonstrates.
[IEEE SystemVerilog standard](https://ieeexplore.ieee.org/document/10458102)

## Development doctrine: task-tree ownership of code

Every project change has an owning task-tree leaf before work starts.
This applies to source, tests, documentation, workflow configuration,
and maintenance operations such as artifact cleanup.

Why the project works this way: task-tree ownership measurably
improved code review and code quality over the earlier ad-hoc /
linear cadence. Each tree (`docs/tasks/<TREE>.md`, indexed in
`docs/TASK_TREE.md`) carries the recursive breakdown, the current
*frontier* (the next eligible leaf), recorded decisions and blockers,
acceptance criteria, and a 1:1 leaf↔commit mapping. The effect is that
every behavioural change is scoped, justified, and reviewable *before*
it lands, and a session can be paused and resumed without loss.

Before publishing, ANVIL checks outgoing commits for generated artifacts and
verifies attribution. When a pending commit needs repair, the audit also
checks references to the affected revisions in the book and task records.
Decision `0137` records the owner's approval to prepare one clean copy of
the unpublished range. The workflow retains its original local commits,
verifies the copy on the published base and uses an ordinary fast-forward.
The replay audit compared all 320 authored trees against their originals,
checked attribution and verified that the outgoing range adds no generated
blobs. Active book and tooling references use the corresponding revisions
in the clean history. The candidate was published by fast-forward
from the audited base. The pinned local suite and hosted CI, Action
self-test and mdBook deployment all passed for the published commit.

Routine artifact cleanup works from the current repository. It skips nested
Git checkouts, linked worktrees and bare repositories. It also retains cited
logs and live process fixtures, and holds the Cargo profile lock while
removing incremental build output.

{{#include ../../docs/ARTIFACT_CLEANUP.md:3:4}}

Confirm or create the owning leaf before work starts. Put its ID in
the commit subject and land one completed leaf per
commit. The legacy `rN` slice numbering is not retired — it survives
only as the optional within-leaf cadence *inside* a tree. The full
workflow is `docs/TASK_TREE.md`; the commit mechanics are `COMMIT.md`.

## Doctrine enforcement

A doctrine that is only written down is a suggestion. ANVIL pairs each
load-bearing doctrine with a **deterministic check** and runs them all
from one registry+driver, `scripts/check_doctrines.sh`, so compliance is
re-checkable rather than a "trust me" claim. The standard is
`DOCTRINE_ENFORCEMENT.md`; it is the fourth portable architecture, beside
task-trees, the memory architecture (`MEMORY_ARCHITECTURE.md`), and the
Knowledge Map. The live registry:

- <!--enum:doctrine-ids-->**`MEMORY-ARCH`** — the durable memory-architecture invariants (the
  resume pointer's size cap and required fields, the bootstrap pointers,
  the decisions index). It also hosts two assertions about **layer B**, the
  task trees, because it already owns their structural well-formedness and a
  separate doctrine for each would be a second mechanism for one job: every
  tree's `## Current Frontier` is single-valued and agrees with its own node
  records, and a task file's `- Last updated:` field — a *date*, overwritten
  in place — **may not grow**. The date check compares the Git index
  against `HEAD`, and compares `HEAD` against `HEAD~1` after the commit
  lands.
- **`KNOWLEDGE-MAP`** — the generated question index is in sync with its
  fact cards (regenerate-and-diff). Since
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b2` that index is a *set*:
  a bounded root index in `KNOWLEDGE_MAP.md` over a trie of bounded
  shards in `KNOWLEDGE_MAP-shards/`. The check therefore compares the
  whole set **in both directions** — a shard the generator emits that
  the tree lacks, and a shard the tree carries that the generator no
  longer emits — and measures every emitted file against the per-shard
  bound. Comparing one path while the generator emits many would leave
  the rest ungated while printing the same reassuring line.
- **`TASK-TREE-OWNERSHIP`** — a code change co-stages an owning
  `docs/tasks/*.md`, mechanizing the doctrine above. **Since decision `0053`
  this is also the only live-doc evidence leg.** A sibling doctrine,
  `CODE-CHANGE-EVIDENCE`, used to assert that a code change also co-staged
  `CHANGES.md`; when that file was retired its last assertion went with it.
  The requirement did not weaken — it *collapsed onto the task leaf*, which is
  where the measured result was always supposed to live, so one mechanism now
  does the work two did.
- **`NO-BOOT-VOLUME-REFS`** — no tracked file stores on or points at the
  boot volume, and `std::env::temp_dir()` is named in exactly one file,
  the runtime path resolver (decision `0031`).
- **`EVIDENCE-CITATIONS`** — every cited bank has an authored record in
  `docs/evidence/` or a classification in its inventory (decision `0030`
  and amendments). A record keeps its revision, recipe and observed
  result. Raw reports and generated digests stay in ignored `.cache/`
  storage. An unclassified bank name fails the check.
- **`ENUMERATION-PARITY`** — every *declared* docs/script enumeration
  pair is in parity with the set it mirrors (decision `0033`) — including
  this very list, which is checked against the registry it describes.

  **One pair is the exception to that decision's own preferred repair,
  and the exception is worth knowing.** `0033` prefers deleting a
  duplicated list over gating it, because a gated copy is frozen in
  place. `docs/TASK_TREE_INDEX.md` — the complete front door of
  `docs/tasks/`, one identity row per task tree, plus every declared node
  id in a trie of bounded shards beside it — may **not** be deleted,
  because it has to *outlive* the files it mirrors: a commit subject's
  work-unit id goes on resolving in a closed tree's ids forever, so
  removing the copy would make the collection impossible to seal
  (decisions `0058`, `0059`). It is therefore generated rather than
  hand-kept, and gated rather than trusted — **being generated is not
  being fresh**, since a file nobody regenerates drifts with no compile
  error, no failing test and no runtime error, which is exactly `0033`'s
  own definition of a shadow.

  **The id domain moved out of that file, and which half moved is the
  interesting part** (decision `0080`). The front door had grown past
  what one read can hold, and it carried two sets with two different
  read paths: the identity table, which a reader wants *whole*, and the
  id domain, which a reader consults *one id at a time*. So the domain
  is what left — into a trie keyed on each id's own tokens, every
  emitted file inside the same one-call bound the Knowledge Map's shards
  take — and the table stayed. The parity pair follows it: the
  authoritative side is unchanged, and the mirrored side is now the
  **union** of every shard's declared set, held exact in both
  directions, so sharding cannot quietly turn one completeness proof
  into a per-shard claim nobody joins.
- **`README-GROWTH`** — `README.md` stays a landing page, within its
  reviewed line **and** byte caps, with the project-owned
  `README_POLICY.md` beside it (decision `0036`; owner directive
  `2026-07-30`, recorded in `README_POLICY.md`). Both caps, because prose density means a file can sit
  well under the line cap while already over the byte cap. Fails with a
  routing hint naming the canonical home per kind of overflow; raising a
  cap requires a new decision record, not an edit to the check.
- **`TABLE-RENDER-FIDELITY`** — no tracked `*.md` table row over-splits past
  its header. A GFM table row splits on every **unescaped** `|` *before*
  inline parsing — a code span gives a pipe no protection — and the spec then
  **ignores** cells beyond the header's column count, so that content sits in
  the source and never reaches a rendered page. `OVERFLOW-DESTINATION-INSTRUMENTATION.6`
  measured **36** such rows dropping **57,283** characters, including **5**
  cells that were a row's own link to its detail file. Escape-aware and
  fence-aware; deliberately silent on rows with *fewer* cells, which the spec
  pads without losing anything — this gate is about content loss, not
  tidiness. It carries a **second assertion**: a line that reads as a table row
  and is in **no table at all**. A GFM table ends at the *first line that is not
  a row*, so a blank line — or any other block — ends it, and every later
  `|`-line renders as literal pipe-text, or is pulled **into** a preceding
  blockquote by lazy continuation. `MARKDOWN-TABLE-CONTINUITY.1` measured **33**
  such rows carrying **36,458** bytes, and **five of them were this very
  registry**: ten doctrines in the source, five reaching the page. This
  doctrine's own row was one of the five that did not.
- **`BOOK-CITATIONS`** — book chapters explain findings in terms readers
  can follow. References to repository tasks and decisions belong in a
  final provenance section. A check counts these references in chapter
  prose and requires the count to fall as chapters are repaired.
- **`BOOK-LINK-TARGETS`** — every markdown link target in `book/src`
  resolves to a real file **inside** `book/src` (decision `0046`). mdBook
  rewrites every `.md` target to `.html`, so a link from a chapter out to a
  repo-root file renders as a path that does not exist: it works when the
  Markdown source is read on GitHub and is **dead in this book**, and
  `mdbook build` exits `0` on it. The fix is to **name** the file in
  backticks rather than link to it. The check is **source-level**, so it
  needs no `mdbook` — a rendered-output check would simply *skip* on a clone
  that lacks the tool, which is where a backstop is needed most. It tests
  **escape before existence**, because the obvious *"does the target
  exist?"* test passes the very defect it was written for: the repo-root
  file *does* exist. `#fragments` are deliberately out of scope — the
  anchor class was measured empty, and a home-grown slug model would cry
  wolf.
- **`ARCHIVE-RETRIEVAL`** — a document ANVIL has *retired* is still
  **retrievable** (decision `0053`). When `CHANGES.md` was retired, its
  2.6 MB of history stayed in git — but *"it's in git history"* is an
  assumption, not a contract: it is conditional on the objects being
  reachable, on the history never being rewritten, and on a clone being deep
  enough to hold them. So each departure writes a small descriptor under
  `docs/archive/` naming a retention owner, a reachability guarantee and a
  recovery procedure, and this check **re-executes the descriptor's own
  retrieval command** on every commit, comparing the result against the
  declared line count, byte count and SHA-256. The digest leg is what makes
  it an oracle rather than a presence test: a descriptor can be edited, a
  digest cannot be made to match content that is not there. **Count-floored**
  — an empty `docs/archive/` is a hard failure, because with nothing to
  assert the check would otherwise pass forever while proving
  nothing.

  **A departure is not always a whole file.** The second descriptor
  (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b`) covers the 70
  closed-tree rows that left `docs/TASK_TREE.md` — a file that is still
  live. Both descriptors declare the identity of the content **as the
  repository actually held it** at a commit, never a synthesized extract,
  because a digest over an assembled fragment would prove nothing about
  anything that ever existed. What a descriptor must *promise* varies with
  what preceded it: a seal over unique content owes an off-machine
  reachability guarantee before the bytes may leave (which is why the
  `CHANGES.md` retirement waited for a push), while a seal over content
  already **proved** duplicate owes an accurate statement of where that
  information independently lives. Neither is asserted; both are written
  from a measurement (decision `0053`).

  **What this check does not assert, stated because the gap looked
  covered.** It proves the retired bytes are *there* and are *the declared
  bytes*. It says nothing about whether a **retention contract** exists —
  who keeps the objects reachable, and what to do when retrieval fails —
  and nothing about whether the descriptor is **excluded from the
  mandatory bootstrap reads**, which is a property of a different file
  entirely. Both are required of an archive by the size-containment
  doctrine, and until
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2c` neither was checked by
  anything: a descriptor whose retention section were deleted left every
  leg of this doctrine green. They are re-derived now by
  `scripts/live_doc_inventory.py --operations`, which reads the read
  contract's own tier tables rather than a copy of them.
- **`WORKFLOW-PARSE`** — every tracked `.github/workflows/*` and
  `action.yml` **parses**, and carries at least one document whose root is
  a mapping (`CI-GATE-HEALTH.7`). A plain — unquoted — YAML scalar may not
  contain a colon followed by a space, so an ordinary one-line
  `run: echo "… skipped clean: no downstream tools"` aborts the **whole
  document**. It is idiomatic shell, correct English, and visually
  unremarkable; only a parser sees it. Such a line landed `2026-06-21` and
  the workflow had **never once parsed** when it was found seven weeks
  later — because nothing here opened `.github/workflows/` with a parser,
  and the gate that would have caught it is CI, which is the thing that
  could not start. GitHub's only tell is oblique: it lists an unreadable
  workflow under its **path** rather than its `name:` key. The mapping
  half is anti-vacuity rather than schema validation — an *empty* file
  parses perfectly into zero documents. A **missing parser is a hard
  failure, never a skip**, since a check that degrades to *"the file
  exists"* proves nothing exactly where a backstop matters
  most.
- **`LIVE-DOC-CONTAINMENT`** — the live-document size-containment control
  plane is **finite**, and every governed surface obeys it. ANVIL declares
  each long-lived document in one data registry — its lifecycle, its owner,
  its canonical source, and the operation that bounds it — and this check
  reads that registry twice over. First as a **document**: does it
  re-serialize to itself, are its identifier domains closed, does an
  undeclared record key fail closed, are both limit tiers well-formed, does
  every declared path exist? Only if all of that holds does it ask the
  **compliance** question: is each surface inside its *inclusive ceiling*, is
  every surface past a target owned by someone who can still act, and does
  every control a record names actually run? The order is the point rather
  than tidiness — asserting surfaces against a control plane nothing has
  validated reports green over records whose limits may be missing or
  meaningless, and nobody learns which.
  It reports **three** outcomes, not two: compliant, a named breach, or *no
  verdict was reached*. That third state exists because a sibling instrument
  once crashed with the same exit code a real breach uses, which made "the
  repository is non-compliant" and "the instrument fell over" indistinguishable
  to anything reading the code.
  A third leg was added later, and its subject is this chapter's own §5
  sentence about dangling promises. The check does **not** re-implement every
  rule the doctrine names; for several it says *"that one is owned over
  there"* and routes to a mode of the live-document inventory tool — which is
  right, because duplicating a predicate is the one thing this project
  forbids everywhere. What was missing is the other half. The driver runs
  registered check *scripts*, so **nothing ever ran those modes**: the
  routing was honest and the enforcement was absent. Re-running each of them
  at every one of the last forty landed commits found one of them red at
  **twelve** of them, while all twelve registered doctrines passed on every
  one. The check now **runs** the mode it names and adopts that mode's own
  verdict, so the routing table stops being a promise without changing a word
  of what it says. The general lesson generalises past this project: for
  every rule a check hands off, ask *what runs the owner?*
  Two of its properties are worth knowing because they generalize. Its
  **transition-debt** leg holds the *declared* baseline across revisions of the
  registry, never the measured size against that baseline: a debt's pin exists
  so a ceiling can ratchet **down** as a document shrinks, and what bounds the
  document itself is the ceiling, which a debt may never excuse. And it is the
  first check here **not written in shell** — which turned out to be a fact
  about the driver rather than about the check, since the driver had been
  running every check under `bash` while this standard's own contract says a
  check is *any executable, in any language*. The driver now executes them.
- **`PASS-ORDER-CLAIMS`** — a published *"runs last"* claim whose subject is read
  **structurally** names the last member of the scope its own sentence declares,
  joined against the order `src/gen/mod.rs` actually executes. It is the first
  doctrine here whose subject is a claim in **prose**, and it is registrable only
  because it is a **join** rather than a predicate over prose: the order comes
  from one file, and a sentence's subject is read off the declaration, call site
  or filename it belongs to — never off what the sentence means. A subject that
  can only be guessed from surrounding prose is **reported and not gated**, and
  the layers whose contract forbids an in-place claim repair are exempt.
- **`TREE-FORMATTED`** — the tracked Rust source is formatted under the toolchain
  `ci.yml` pins, **read** rather than remembered. It exists because
  `cargo fmt --all --check` was red at `HEAD` for **five** commits and only CI
  could see it: the hook runs the driver and nothing else, and at the owner's
  300-commit push cadence the class can stay unobserved that long. It is the one
  check here that shells to a **toolchain**, so it is **scope-aware** on the
  ownership check's own code predicate — a pure-docs commit stays exempt and needs
  no `rustup`, which is the whole reason it can be registered at all.<!--/enum:doctrine-ids-->

**How that list is checked, and what it took to make the check real**
(decision `0037`). Each site that publishes a registry marks its
enumeration with an invisible HTML-comment fence, and the check reads
only what is inside it. It used to grep the whole file — and measured
`2026-07-31`, **3 of the 10 sites passed with the enumeration deleted
outright**, because `verilator`, `yosys`, `state` and `sharing` are
ordinary words in the very chapters that list them. The rule generalises:
*a coverage check is strong in inverse proportion to how ordinary its ids
are as words in the document being checked* — and they are most ordinary
in exactly the document that documents them. This list survived only on
an accident of vocabulary, its ids being coined tokens. The fence removes
the accident, and the standing acceptance test for any check of this
shape is now: **delete the thing it guards and confirm it fails.**

The driver collects every check's result, meta-checks that each
registered check exists and is executable (so the registry can never
point at a missing script), and exits nonzero on any breach. Since
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.65` the registry's §10 table is a
front door rather than the whole record: each row carries the doctrine id, its
archetype, its check and a one-line summary, and links to that doctrine's own
record under `docs/doctrines/`, which holds what it proves in full. The portable
sections of the standard are untouched by that move and proved so byte for byte.
The two code-scoped checks are *scope-aware*: they govern only commits that
stage `src/`/`tests/`/`examples/` or a behaviour-altering manifest, and
exempt pure docs / workflow commits. Enforcement is layered exactly like
the memory architecture: discovery in every harness's bootstrap pointer
(E1), the per-doctrine checks (E2), `.githooks/pre-commit` (E3), and the
same driver in CI (E4) — which a `--no-verify` cannot reach. When a
generated artifact misbehaves, the instruments to reach for are
catalogued in `TOOLBOX.md`. Since
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b` that catalogue is a front
door rather than the whole record: each row carries the instrument, a
one-line summary and its invocation, and links to the instrument's own
record under `docs/toolbox/`, which holds what it pinpoints in full and
what it emits. `TOOLBOX.md` is a mandatory-in-full bootstrap read, and a
read contract cannot carry a member list whose growth law is one row per
instrument.

## Claim verification: what "checked" means before a number is published

Doctrine enforcement asks *"is this rule enforced?"*. A sixth portable
architecture asks the question that comes first — ***"is this number
earned?"*** — because a gate built on an unverified measurement enforces
the wrong thing precisely and forever. ANVIL adopted `CLAIM_VERIFICATION.md`
on `2026-08-15` (owner directive; decision
`docs/decisions/0071-a-provenance-tag-is-a-self-tick.md`), which makes it
ANVIL's sixth such standard alongside task-trees, the memory architecture,
the Knowledge Map, doctrine enforcement, and live-document size
containment.

Its thesis is that **checking a claim twice does not make it twice as
verified — a repeated pass repeats its own blind spot.** Verification has
to be *dimensionally different*, so a published number is earned by three
legs, in order:

1. **Re-derive** — does it reproduce, *by command*, from the source?
   Consistency across three documents is not evidence; consistency
   propagates errors faithfully.
2. **Falsify** — name the competing hypothesis and find evidence that
   separates the two. Prefer an oracle you did not build, and make the
   control go **red** on purpose: a control never observed failing is not
   known to work.
3. **Durability** — can a *reader* re-run it, and does anything fail when
   it goes stale? This is the leg that gets skipped, and it is what
   separates signoff-grade from true-today.

The publishing contract is the practical half: state the claim, then the
legs that earn it, and **when a leg is missing, name it**. *"Re-derived
and falsified; not durable — the instrument is untracked"* is a
signoff-grade sentence. A claim with a named gap is usable; a claim with a
hidden gap is the defect.

**What ANVIL added, and what it deliberately did not.** Measured over the
479 published `Verification:` records in `docs/tasks/`, legs 1 and 2 were
already house convention — but only *lexically* measurable, since a record
that names a command is indistinguishable from one that ran it. Leg 3 is
different: *"is the producer tracked?"* is a fact about the tree, so
`scripts/claim_leg_census.py` answers it with `git ls-files` and
`git log` rather than with prose, and found **267 of 479 (55.7 %)**
published claims naming no producer a reader could run. The standard's
optional inline provenance *tag* was **declined** on that measurement: it
would be a second mechanism where a convention exists, and — for the leg
that matters — an author's own assertion where an oracle is already
available. **A measurement beats a declaration.** No twelfth doctrine was
minted either: a gate on the narrow breach would catch 0.8 % of the class
while being blind to the 55.7 %, which is manufacturing confidence rather
than earning it.

The standard's adoption checklist then asks two sweeps, and both were run
from tracked instruments rather than from a transcript. Sweeping the
**ignored-file listing** for producers a published claim depends on
(`scripts/untracked_producer_census.py`) found **4** real cases sitting in
scratch directories — plus three false positives that are ANVIL's own
`repro.sh` product output, which the instrument declares as the expected
cost of matching by basename. Sweeping **published constants**
(`scripts/published_constant_census.py`) first had to rule what the
question even covers: dated historical measurements are claims about a
*past* tree, and policy caps are deliberately *not* functions of the tree —
fitting a cap to current size is exactly what ANVIL's own cap decisions
refuse. What is left is **464** declared registry constants and **6**
carried in the scripts that gate a commit.

That sweep produced the honest residue worth repeating here, because it is
the shape of gap this whole standard exists to make sayable rather than to
make disappear:

> §5B asks that such a constant be **derived or gated**. ANVIL satisfies
> *derived* — every one of the 464 is recomputed by a named tool that fails
> when it does not reproduce. It does not satisfy *gated*: **none of those
> tools runs in the commit gate**, so re-derivation happens when a person
> asks for it and at no other time.

The same leaf caught one of its own claims mid-flight — an ad-hoc walk
reported `0` of those 464 constants because it had defined its recursion
and never called it, and `0` was precisely the plausible answer. It was
caught by promoting the measurement into an instrument with a floor. That
is leg 3 paying for itself inside the leaf that adopted it, and it is the
best short argument for the standard that this repository can offer.

### The part that is adopted but *not* enforced — stated, because silence would be the defect

Everything above is measured over a **field**: the `Verification:` record of a
task-tree node. Adoption is otherwise prose, and **no gate in ANVIL reads a
claim published in a sentence.** That is not a hypothetical gap. In the very
session that adopted the standard, three of its own rules were broken — an
interval with no source anywhere in the working set, an *"all four…"*
over-claim that was false for one member, and a correction whose evidence sat
in an ignored directory — **all three in decision-record prose, and every one
caught by a human asking rather than by a mechanism.**

The narrowest of those classes was then measured and **deliberately left
ungated** (decision
`docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md`).
`scripts/prose_interval_census.py` reads every duration published in
`docs/decisions/` — **18** claims across **8 of 74** records — and scores each
by the obvious discriminator: *does the surrounding text name an endpoint a
command can resolve?* It behaves exactly as designed on the two exemplars,
staying silent on a correct seven-week claim whose start date is right beside
it and firing on the unsourced one. It was still declined, on four numbers:

- **Precision is 1 in 3.** Of three firings, one is a real defect; the other
  two are the sentence that *retracts* it.
- **The class covers 1 of the 3 violations** that opened the question, so even
  a perfect gate here is blind to two thirds of its own defect class — the
  same test that declined the twelfth doctrine, returning a worse ratio.
- **6 of 15 silences are coincidence** — an interval quieted by a token that
  is not its endpoint at all.
- **And the number that needs no judgement:** one clause is published
  *verbatim twice* in the same record, and the predicate calls one copy
  sourced and the other unsourced. Only their neighbours differ.

That last result is the general lesson, and it is cheap enough to be worth
running before trusting any text predicate: **find a claim published twice
and check both copies get the same verdict.** If they disagree, the predicate
is measuring proximity, not the claim — and no amount of vocabulary tuning
fixes it, because the property it needs is not in the text.

So the registry stays at eleven, the census ships as an instrument rather than
a gate, and the residue is written where a reader meets it — in
`CLAIM_VERIFICATION.md`'s own adoption note, in `DOCTRINE_ENFORCEMENT.md`'s
honest-limits list, and in `TOOLBOX.md`. **Read the three legs as a discipline
you owe, not as one this repository will catch you failing.**

## Testing strategy

`cargo llvm-cov --release` measures Rust source coverage. The historical
baseline and its reproducing commands are in `docs/coverage-baseline.md`.
Coverage describes the code exercised by an instrumented test run. A locked
build and the coverage recipe check compilation and execution.

Check the locked crates.io versions against a local OSV advisory snapshot.
On macOS or Linux, the refresh command uses `curl`, `shasum` and `unzip`.

<!-- book-test: skip — refresh downloads the advisory database and optional scanner -->
```bash
scripts/check_dependency_advisories.sh refresh
scripts/check_dependency_advisories.sh check
```

Refresh verifies the pinned scanner binary and saves the database by its
SHA-256 under `.cache/scratch/dependency-advisories/`. The check runs offline
and reports the scanner version and both input digests. To repeat a check
against an earlier retained snapshot, pass its printed database digest as
the second argument after `check`. Exit `0` means no advisory matched the
locked versions in that snapshot, `1` means a match, and `2` means the check
was unavailable. [OSV Scanner documentation](https://google.github.io/osv-scanner/usage/)

ANVIL's lockfile uses `anyhow` 1.0.103 and `rand` 0.8.6. A repeat check
against the same database cleared the two matches reported with the
previous patch releases. [Anyhow advisory](https://rustsec.org/advisories/RUSTSEC-2026-0190.html) · [Rand advisory](https://rustsec.org/advisories/RUSTSEC-2026-0097.html)

`scripts/pin_freshness.sh` compares the CI lint toolchain pin with the
stable release. Its temporary pin-reader diagnostics stay under the
checkout's `.cache/scratch/` and are removed after the lookup.

When a negative control targets a Rust test, use `fires-test:MODULE::TEST`
with `scripts/negative_control.sh probe`. A compilation error and a failed
test both give Cargo exit 101. The named expectation also checks the test's
failure line under ordinary Cargo output. Use `fires-compile` when the
compiler rejection itself is the intended result. For a failure expectation,
the probe verifies the baseline before editing. It restores the edited file
and prints its local transcript path.

The pass-order control checks the reported reason alongside the exit status.
A disagreement between the generator lanes and a missing definition both
return status 2. The control checks the diagnostic for each case. Its
missing-definition case renames the Rust constant and all its references so
the census reaches that check after a successful build.

For an interrupted probe, run `scripts/negative_control.sh restore FILE`
with the same checkout-relative subject name. Keep `.cache/negative-control/`
with the checkout when moving it with a pending edit. The backup stores the
relative name, original bytes and mode. For example, `a/b%z` and `a%b/z` have
separate backups. A concurrent operation reports that the cache is busy and
can be retried after the running probe exits. Older flat backups require the
earlier invocation to identify the original subject before manual recovery.

The authority, operation, partition and debt declaration controls stop if a
subject cannot be restored. The failure names the subject and the local log.
Check that log and recover the original bytes and permissions with the
shared `restore` command before rerunning the suite.

When replaying an older control, record the source revision, dependency lock
and provenance of the edit. If the original command has been lost, a
reconstruction can show that the named assertion still detects the described
change. Report missing substitutions and baseline failures separately from
cases that reached the intended assertion or compiler diagnostic.

The August width-adapter fixture shows why the failure line inside the test
matters too. Removing the shared predicate failed the named tier-2 test at
its earlier tier-1 assertion. Removing only the tier-2 filter left the test
passing because its widest source was already the valid input. The historical
replay and the fixture repair are tracked as `TRUST-HARDENING.22b` and `.72`.
The repaired test asks for a 2-bit signal with a valid 4-bit input and a stale
8-bit constant in the pool. It checks that the fallback returns a slice of the
input. Removing its source filter makes the adapter's constant guard fire.

Three layers:

**Unit tests** live inline in each source module under
`#[cfg(test)] mod tests { ... }`, so a module's tests move with it and
a reader never has to hunt a parallel test tree. To count them for any
file — or for the crate — ask the source rather than this page:

<!-- book-test: skip — these read `src/` and must run from the repository root; the example harness runs each block in a scratch working directory, so they would fail on a missing path rather than on being wrong -->
```bash
grep -c '#\[test\]' src/metrics.rs            # one file
grep -rc '#\[test\]' src/ --include='*.rs' |
  awk -F: '{s+=$2} END {print s}'             # the whole crate
cargo test --lib -- --list | tail -1          # what actually runs
```

This chapter used to print those numbers, and four of the five had
decayed — one by 72 % — because nothing forces prose to follow a new
test (`BOOK-TEST-COUNT-SHADOWS`). They are derived above instead of
copied here, which is the repair that cannot rot.

Where the mass sits, and what each cluster is *for*:

- `src/ir/types.rs` — factorization, identity-mode, rewrite-layer
  semantics, and design-aware control-port visibility.
- `src/ir/validate.rs` — valid modules, undefined drive roots,
  canonical flop/`FlopQ` backrefs, missing-D / mux-ref failures,
  representative gate-shape rejection classes, and design-level
  hierarchy acceptance/rejection.
- `src/gen/cone.rs` — picker, anti-collapse, width-adapter,
  exact-selector `CaseMux` / `CasezMux` cleanup, and motif-edge cases.
- `src/emit/sv.rs` — module header, clk/rst_n omission, `always_ff`
  shape, operator + constant rendering, Slice/Concat, Mux ternary,
  procedural structured surfaces, and hierarchy control-port
  propagation across comb-only, direct-wrapper, and grandparent-wrapper
  cases.
- `src/metrics.rs` — empty module, per-kind gate counting, per-shape
  flop counting, variable-vs-constant shift-rhs, and hierarchy design
  metrics for reuse, under-instantiation, parent-side composition,
  sibling-routed child inputs, direct sibling helper routes,
  parent-cone helper output support, budgeted parent-cone helpers,
  registered helper-sourced child-input D cones, direct registered
  sibling helper routes, stateful parent-composed helper child-input
  routes, recursive tree shape, per-depth branching profiles,
  mixed-depth recursion, and profiled on-demand interface realization.
- `src/ir/knob_id.rs` — that knob names are unique and disjoint from
  category names, which `--steer`'s key classifier depends on. The
  structural properties it used to assert are now enforced by the
  `knob_ids!` table itself.
- Other unit tests cover compaction, config validation, module
  finalisation, hierarchy validation, and CLI overrides.

The late mixed-constant check compares the output tables before and after the
real pass. It covers `And`, `Or`, `Xor`, `Add`, and `Mul` over widths one to four
with two defined inputs. For example, the four-bit `(x + 15 + 1) ^ y` retains
the value of `x ^ y` for all 256 input assignments. Each fixture exercises
both a mixed expression and a constant pair. The check also detects a folded
two changed to three, even though the altered graph still validates.

Separate comparisons run each settled pass on its own. The exact fold checks
constant selectors with two distinct data arms and a right shift whose amount
is always at least the data width. The associative pass checks all five
associative operators over widths one to three. For example, `a ^ (a ^ b)`
becomes `b`, and `a ^ b ^ (a ^ b)` becomes zero. The gate merger checks
equivalent expressions, aliases to inputs and constants, a wide case selector,
and distinct input endpoints. Redirecting two distinct outputs to the same
input is a valid graph and the comparison detects the changed result.

These are complete tables of defined input values for the fixtures. The
whole-module evaluator admits at most 12 input bits, 128 reachable nodes and
131,072 assignment-node evaluations. Stateful cones, X and Z values, and
cones outside the evaluator's bounds require separate verification. Flop
merge tests cover reset and clock-domain distinctions and state correspondence.
FSM merge tests cover duplicate tables and distinct selector proofs.
[The factorization pipeline](factorization.md) describes their proof bounds.

Construction-time tests use `Module::intern_gate` at each target rung and
the rung immediately below it. An independent input bit keeps the output
live when the tested expression folds to a literal. For example, the tests
compare a wrapping three-bit sum, a nested XOR that cancels, and `~(a < b)`
against their rewritten values for every fixture input. Each target rung
must register a rewrite for every observed expression. These tables cover
defined values at small data widths. Cones above the evaluator's bounds and
four-state values need separate downstream checks.

### Checking IR between generation passes

Test builds can validate the IR as the normal module and hierarchy builders
work. The checkpoints cover exact and associative rewrites, gate sharing,
compaction, final ports, hierarchy bindings, deduplication, and the optional
clock, port, and emission passes. State sharing redirects consumers before
compaction removes its unreachable state nodes. The complete IR check for
that group runs after compaction.

<!-- book-test: skip — this contributor command runs library tests in the repository checkout -->
```bash
cargo test --release --lib gen::invariant_tests:: -- --nocapture
```

The December 4, 2026 run made 1,123 validation calls at 40 distinct
checkpoints across 15 flat modules and 15 hierarchical designs. The sample
exercised actual gate and state sharing, compaction, clock promotion,
packed ports, width parameterization, and function marks. The tests verify
structural consistency. The output-table comparisons above check that the
rewrites preserve values.

### Integration tests

`tests/pipeline.rs` covers cross-seed
generation + validation across all strategy values,
byte-identical reproducibility, motif boundary cases, the full
live gate-category surface, the landed case/casez structured
surfaces, the landed bounded `for`-fold structured surface, the landed
selectable `Slice` / `Concat` surface, the hierarchy surface (legacy
depth-1 wrapper exact/reuse/under-instantiation plus the bounded
recursive tree planner, per-depth branching profiles, sibling-routed
child inputs, parent-composed child-input bindings, parent-cone
helper-instance child-input bindings, recursive non-top direct sibling
helper routes, parent-cone helper-instance
parent-output composition, stateful parent-output helper routing
through parent-local flops, stateful parent-composed helper child-input
routing through parent-local flops, local parent flops, registered sibling-routed
child-input bindings, registered parent-composed child-input bindings,
registered helper-sourced child-input D cones, direct sibling helper
routes, direct registered sibling helper routes,
budgeted parent-cone helper allocation, budgeted parent-output helper
composition,
mixed parent-port / child-output parent outputs, and module-name
uniqueness across batched hierarchy designs),
compaction/orphan guarantees, knob-roll telemetry, and input-surface
finalisation.

No total is printed here either, for the reason given above — and this
paragraph used to be one. It survived the repair that deleted the
per-file counts, because it was **dated**, and a dated claim reads as a
record of a past run rather than as an assertion about now. It was not:
it called itself the count at *"current HEAD"* while carrying a date
months stale, and by the time it was removed it was reporting under a
third of the real figure (`DATED-COUNT-SWEEP-EXEMPTION`).

**External smoke tests** — the matrix CLI runs Verilator and Yosys across
a curated RTL matrix and treats warnings as failures. The implementation
and its smoke tests live in `src/matrix_runner.rs`. The harness
now has an explicit Yosys mode axis too (`without-abc`, `with-abc`, or
`both`), so the stable no-ABC baseline and the explicit ABC-enabled
harness path can be tracked separately. It also has an optional
`--iverilog-compile` column that compiles each emitted artifact with
Icarus Verilog (`iverilog -g2012`) and treats warnings as failures. The
full current-code Phase 1 gate is now closed via
`anvil-tool-matrix-phase1-real-r21/tool_matrix_report.json`
(1005 modules, `coverage_gaps = []`, and 1005/0 pass-fail in
Verilator plus both repo-owned Yosys modes). The explicit
`--phase1-gate` mode turned the old roadmap arithmetic into a real
repo-owned closure command.

The dedicated Phase 2 sharing gate is now
closed too via `anvil-tool-matrix-phase2-share-r1/tool_matrix_report.json`
(216 modules, `coverage_gaps = []`, and 216/0 pass-fail in Verilator
plus both repo-owned Yosys modes), with a normalized `share_sweep`
summary proving that `shared_node_fraction` rises monotonically across
`share_prob = 0.0`, `0.3`, and `0.9`.

The dedicated Phase 3
structured-surface gate is now closed as well via
`anvil-tool-matrix-phase3-structured-r4/tool_matrix_report.json`
(210 modules, `coverage_gaps = []`, and 210/0 pass-fail in Verilator
plus both repo-owned Yosys modes).

The Phase 4 hierarchy slice now has
its latest full downstream-clean repo-owned gate via
`anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`
(840 designs, `artifact_kind = "design"`, `coverage_gaps = []`, and
840/0 pass-fail in Verilator plus both repo-owned Yosys modes).

That report banks:

- wrapper exact / reuse / under-instantiation
- the current representative recursive depth-2 profiles
- the mixed recursive depth-range profile `2:3`
- the explicit child-sourcing modes `library` and `on-demand`
- exact profiled child-interface synthesis in the on-demand lane
- the per-depth override profile `0=4:4,1=2:2`
- real sibling-routed child inputs, except a memory's write enable and addresses, which come up through the parent's ports at every level
- real parent-side composition above instance outputs
- parent-composed child input bindings through `hierarchy_child_input_cone_prob`
- local parent flops through `hierarchy_parent_flop_prob`
- parent-cone helper-instance child-input bindings through `hierarchy_parent_cone_instance_prob`
- registered sibling-routed child inputs through `hierarchy_registered_sibling_route_prob`
- direct registered sibling mixed-support bindings through `hierarchy_registered_sibling_mixed_support_prob`
- recursive non-top direct registered sibling mixed-support bindings through the same parent generation path
- registered parent-composed child-input bindings through `hierarchy_registered_child_input_cone_prob`
- registered mixed-support child-input bindings
- recursive non-top registered mixed-support child-input bindings
- multi-stage registered parent-composed child-input bindings
- recursive non-top multi-stage registered parent-composed child-input bindings without helper instances
- multi-stage registered sibling-routed child-input bindings
- recursive non-top multi-stage registered sibling-routed child-input bindings without helper instances
- recursive non-top multi-stage registered mixed-support child-input bindings without helper instances
- mixed parent-port / child-output parent outputs
- parent-output helper-instance composition
- budgeted multi-helper allocation
- stateful parent-output helper routing through parent-local flops
- stateful parent-composed helper child-input routing through parent-local flops
- recursive non-top stateful parent-composed helper child-input routing through parent-local flops
- recursive non-top direct sibling helper routing
- recursive non-top direct registered sibling helper routing
- recursive non-top multi-stage direct registered sibling helper routing
- recursive non-top registered parent-composed helper routing
- recursive non-top multi-stage registered parent-composed helper routing
- recursive non-top parent-output helper routing
- recursive non-top stateful parent-output helper routing
- recursive non-top parent-output multi-helper budget evidence
- recursive non-top child-input multi-helper budget evidence
- recursive non-top stateful multi-helper budget evidence
- registered parent-composed helper-sourced child-input D cones
- recursive non-top registered parent-composed helper D-cone routing with mixed parent-port support
- direct sibling helper routing
- direct registered sibling helper routing
- recursive non-top direct registered sibling helper routing
- multi-stage direct registered sibling helper routing
- multi-stage registered parent-composed helper routing and recursive non-top parent-output helper routing that mixes parent-port support in the same output cone
- stateful helper-backed parent outputs that mix parent-port support
- unregistered helper-backed child-input bindings that mix parent-port support
- stateful helper-through-flop child-input bindings that mix parent-port support
- direct registered sibling mixed-support routes
- recursive non-top direct registered sibling mixed-support routes
- recursive non-top unregistered parent-composed mixed-support child-input routes without helper instances
- recursive non-top parent-port-composed parent-output routes without helper instances or parent-local state
- recursive non-top stateful parent-port-composed parent-output routes without helper instances
- recursive non-top stateful unregistered parent-composed mixed-support child-input routes through parent-local Qs without helper instances at exact hierarchy depth 7 (2,2 calibrated) — closing the depth-7 sweep
- recursive non-top registered parent-composed child-input bindings that chain through at least three parent-local flop stages without helpers — opening a chain-depth axis above the closed depth-3..7 sweeps
- a recursive non-top internal parent saturating a parent-cone helper budget of 5 helpers — extending the helper-budget axis above the previous budget-3 baseline
- per-module canonical signatures as the first slice of hierarchy-aware identity instrumentation

That report's per-flag coverage roll-call is **not** reproduced here. The flag
*set* is defined in `src/matrix_runner.rs` — the authority, because the gate
computes `coverage_gaps` from it — and which flags each bank closed is
recorded in
[`ROADMAP.md`](https://github.com/rdje/anvil/blob/main/ROADMAP.md) Phase 4.
The **77** `saw_*` names this paragraph used to list are a copy of both, and
`coverage_gaps = []` already carries what the roll-call was trying to say.

It proves recursive non-top direct registered sibling mixed-support routing,
recursive non-top direct sibling helper routing, recursive
non-top direct registered sibling helper routing, recursive non-top
multi-stage direct registered sibling helper routing, recursive non-top
registered parent-composed helper routing, recursive non-top multi-stage
registered parent-composed helper routing, recursive non-top registered
parent-composed helper mixed-support routing, recursive non-top registered
mixed-support routing, and recursive non-top stateful
parent-composed helper child-input routing, plus recursive non-top
parent-output helper routing and recursive non-top stateful
parent-output helper routing, and recursive non-top parent-port-composed
parent-output routing without helpers or parent-local state, through the full
downstream tool bank.

It also proves recursive non-top parent-output multi-helper budget evidence,
recursive non-top child-input multi-helper budget evidence, and recursive
non-top stateful multi-helper budget evidence through the same full
downstream tool bank.

It also proves recursive non-top multi-stage
registered parent-composed no-helper routing and recursive non-top
multi-stage registered sibling no-helper routing through the same full
downstream tool bank.

The earlier coverage-only proofs at
`anvil-tool-matrix-phase4-recursive-direct-helper-r32/tool_matrix_report.json`
and
`anvil-tool-matrix-phase4-recursive-helper-state-r31/tool_matrix_report.json`
are now historical policy breadcrumbs.

Earlier coverage-only probes at
`anvil-tool-matrix-phase4-registered-mixed-r1/tool_matrix_report.json`,
`anvil-tool-matrix-phase4-registered-multistage-r1/tool_matrix_report.json`,
`anvil-tool-matrix-phase4-parent-port-coverage-r1/tool_matrix_report.json`,
and
`anvil-tool-matrix-phase4-parent-cone-instance-r1/tool_matrix_report.json`
and
`anvil-tool-matrix-phase4-parent-output-helper-state-r3/tool_matrix_report.json`
remain useful focused policy breadcrumbs, while the current full `r85`
bank carries those facts through Verilator and both repo-owned Yosys
modes.

The old hierarchy smoke at
`anvil-hierarchy-smoke-r1`
remains clean in Verilator, Yosys `synth -noabc`, and the repo-owned
ABC path.

The focused clean proofs at

- `anvil-hier-reuse-smoke-r1`
- `anvil-hier-under-smoke-r2`
- `anvil-hier-parent-compose-smoke-r1/manifest.json`
- `anvil-hier-range-smoke-r1/manifest.json`
- `anvil-hier-depth-profile-smoke-r1/manifest.json`
- `anvil-hier-profiled-ondemand-smoke-r1/manifest.json`
- `anvil-hier-registered-sibling-smoke-r1/manifest.json`
- `anvil-hier-registered-child-input-cone-smoke-r2/manifest.json`
- `anvil-hier-parent-output-mix-smoke-r1/manifest.json`
- `anvil-hier-registered-mixed-child-input-smoke-r1/manifest.json`
- `anvil-hier-registered-multistage-child-input-smoke-r1/manifest.json`
- `anvil-parent-cone-instance-smoke-r1/manifest.json`
- `cargo test hierarchy_sibling_routes_can_use_helper_instances`
- `cargo test recursive_hierarchy_sibling_routes_can_use_helper_instances_below_top`
- `cargo test hierarchy_registered_sibling_routes_can_use_helper_instances`
- `cargo test hierarchy_registered_sibling_routes_can_chain_helper_instances_through_parent_flops`
- `cargo test recursive_hierarchy_registered_sibling_routes_can_chain_helper_instances_below_top`
- `cargo test recursive_hierarchy_registered_sibling_routes_can_mix_parent_port_support_below_top`
- `cargo test recursive_hierarchy_registered_sibling_routes_can_chain_without_helpers_below_top`
- `cargo test recursive_hierarchy_registered_parent_composed_routes_can_chain_helper_instances_below_top`
- `cargo test recursive_hierarchy_parent_outputs_can_depend_on_helper_instances_below_top`
- `cargo test recursive_hierarchy_parent_outputs_can_spend_helper_budget_below_top`
- `cargo test recursive_hierarchy_parent_cone_helper_budget_allows_multiple_helpers_below_top`
- `cargo test recursive_hierarchy_parent_outputs_can_spend_stateful_helper_budget_below_top`
- `cargo test recursive_hierarchy_parent_outputs_can_route_helper_instances_through_parent_flops_below_top`
- `cargo test hierarchy_parent_composed_helper_routes_can_use_parent_flops`

remain useful targeted evidence.

The per-bank register — what each earlier `rN` hierarchy bank proved and why
it was superseded — is **not** repeated here. It lives in
[`ROADMAP.md`](https://github.com/rdje/anvil/blob/main/ROADMAP.md) Phase 4,
which records it in strictly fuller detail: the copy that used to occupy this
paragraph was lossy, and it had gone **stale** — still calling `r85` "the
current bank" a few lines below the sentence that names `r87`.

One entry earns its place in this chapter, because it is a lesson rather than a
breadcrumb: the aborted `r8` rerun is the evidence that the Phase 4 gate should
use a hierarchy-focused sequential leaf profile, rather than silently borrowing
the fattest Phase 1 leaf-stress shape.

## Error handling

`anvil` should not fail silently or on valid configurations. The
error taxonomy:

- `ConfigError` — invalid knobs (e.g., `min_width > max_width`,
  `min_mux_arms > max_mux_arms`, out-of-range probability). Caught
  at `Config::validate()` before any generation begins.
- `ValidateError` — IR invariant violation (undefined drive root,
  canonical flop/`FlopQ` mismatch, per-gate arity/width, missing
  flop D, empty-dep-set output, etc.). Treated as a generator bug —
  if real generator output produces this, the generator is wrong.
- `IoError` — failed to write output file. Surfaced to the user.

The generator never produces invalid IR. If it does, that's a
generator bug, not a recoverable error.

## CLI

Every motif knob has a dedicated flag across structure /
sequential / sharing / operator-arity / coefficient / shift /
comparand / blocks / construction-strategy / identity/factorization,
plus the run-control flags `--seed`, `--count`, `--out`, `--config`,
`--dump-config`, `--trace`, `--trace-file`, `--metrics`.

The full flag reference is `USER_GUIDE.md` §*Knobs* (a repo-root file),
whose table is mechanically gated against `cli_overrides` in `src/main.rs`;
[Knobs and Reproducibility — CLI coverage](knobs.md#cli-coverage) explains the
split between knob flags and mode flags, and what each knob means.

Piping stdout is valid for `count = 1` (no directory required). For
`count > 1`, `--out` is required so that per-module files and the
manifest have somewhere to go.
