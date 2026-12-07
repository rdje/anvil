# Architecture of the Rust Implementation

> A name such as `anvil-<name>` identifies a recorded run. Use the command
> beside the result to repeat the run. The records under `docs/evidence/`
> and the evidence inventory describe the available results and older runs.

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

`src/gen/hierarchy.rs` implements two ways to build a hierarchy. The
exact depth-one wrapper instantiates children from a fixed library. The
bounded recursive planner can choose mixed leaf depths within an interval
and apply branching limits for each depth. Internal modules can contain
flops and logic that drives child inputs or parent outputs. Child inputs
can also receive data directly from a sibling, through a flop, or through
a helper instance. [Hierarchy](hierarchy.md)

The Phase 4 closing run on May 16, 2026 covered 840 designs across 210
scenarios. Verilator and each of the two Yosys synthesis plans accepted
all 840 designs, and the matrix reported no coverage gaps.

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
   `--ram-abort-pct`). Before starting each DUT module or hierarchical DUT
   design in the `--out` loop, it samples the process RSS and/or the host's
   used RAM. At a threshold, ANVIL keeps completed RTL on disk and closes
   `manifest.json` with the completed records. It then exits `99` and
   reports the reason, seed, and effective knobs. A stop before the first
   artifact leaves an empty array. A manifest write or flush failure
   reports the I/O error. The OS reads are best-effort (Linux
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
signed operators keep the graph's fixed-width bit vectors and give their
operands explicit signed interpretation. A signed operation reads the sign bit at the operand's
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

Run `python3 -B scripts/hanging_item_census.py --revision HEAD` to find prose,
open questions and decision limits that may describe unfinished work. The
report lists records with the most candidates first. Use `--json` for the
source lines and recognized leaf references. A terminal reference or an absent
reference still needs review in context before marking an item resolved or
giving it an owner.
For a sealed record, the review cites the original revision, file and line in
the owning review task. A historical follow-up can then point to the commit
that resolved it or to the task that owns any remaining work.
Run the census with `--review-file` and the same baseline revision to count
recorded dispositions and find where to resume. The report verifies that each
review cites a distinct candidate in that revision. If the review spans
multiple task files, repeat `--review-file` for each one that contains review
tables. The report counts the sealed and active parts together.
For a group with one verified disposition, a line range accounts for the
candidates between its endpoints and preserves gaps in the source.

Before publishing, ANVIL checks outgoing commits for generated artifacts and
verifies attribution. When a pending commit needs repair, the audit also
checks references to the affected revisions in the book and task records.
In December 2026 the owner approved a one-time clean copy of the
unpublished range to exclude generated outputs. The original commits
remain local. The audit compared all 320 authored trees against their originals,
checked attribution and verified that the outgoing range adds no generated
blobs. Active book and tooling references use the corresponding revisions
in the clean history. The candidate was published by fast-forward
from the audited base. The pinned local suite and hosted CI, Action
self-test and mdBook deployment all passed for the published commit.

Measurements over tracked files also depend on the files included in a
revision. The claim-shape census found 6,021 hits in the preserved local
revision `2b14f74` and 6,018 in the published replay `6e87bd8`. The replay
removed 408 generated Markdown files from the census, accounting for three
hits. The toolbox records both bases so readers can reproduce the published
count and trace the original observation.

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
When investigating older work, follow the task record's commit reference
and check the diff. A commit can complete multiple leaves while naming
one of them in its subject. Compare the node's status in that commit and
its parent to confirm when it closed.
A container closes when its own goal is verified and its children's states
permit closure. An open-ended tree can stay active after its current batch
of leaves is complete.
When a task document is approaching its capacity, use
`python3 scripts/task_part_pressure_probe.py` to see its remaining ordinary
updates. A rollover closes the predecessor and names its successor in the
same change.
The commit check requires ordinary growth to leave the declared rollover
reserve. It measures the part's ordinary updates at the revision before the
change. A proposed seal with a reciprocal successor in the same commit can
use the reserve and still goes through the document containment checks.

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
  the decisions index). It also checks the task trees. A tree's
  `## Current Frontier` agrees with its own node records, and the task index
  checks the tree's status before advertising a next leaf. An owner-paused
  tree can retain pending leaves while its index row reports no active work.
  The task file's `- Last updated:` field is one date overwritten in place.
  The date check compares the Git index
  against `HEAD`, and compares `HEAD` against `HEAD~1` after the commit
  lands.
- **`KNOWLEDGE-MAP`** — rebuilds the question index from its fact cards.
  The index has a root in `KNOWLEDGE_MAP.md` and bounded shards in
  `KNOWLEDGE_MAP-shards/`. The check compares the entire generated set
  with the current set, reporting missing, extra or changed files. It
  also checks the size of each shard. Each invocation compares files in
  its own checkout-local scratch directory and removes it on exit.
- **`TASK-TREE-OWNERSHIP`** — a code change co-stages its owning task file
  under `docs/tasks/`. The task leaf records the change, how it was
  verified and the measured result.
- **`NO-BOOT-VOLUME-REFS`** — checks tracked files for absolute paths to
  the operating system's scratch directories. The runtime path resolver
  is the only code allowed to call `std::env::temp_dir()`.
  Indexed shell scripts must give single-line `$(mktemp)` and
  `$(mktemp -d)` calls an explicit template. For example, create
  `.cache/scratch/` in the checkout and use
  `mktemp -d .cache/scratch/check.XXXXXXXX` from its root.
  Keep agent-created scratch under `.cache/scratch/`. The project's Claude Code
  hook checks `Write` and `Edit` destinations and absolute literal output paths
  in a single Bash command line. It declines a destination on another filesystem
  device and names the project scratch directory. The shell check examines
  command text and leaves computed paths to the calling tool. Claude Code
  manages its own session files separately.
  Run `python3 -B scripts/hooks/probe_tool_write_volume.py --live` to verify
  the installed Claude Code routes with a loopback fixture. The fixture's files
  and trace stay under `.cache/scratch/agent-scratch-volume/`.
- **`EVIDENCE-CITATIONS`** — every cited run has an authored record in
  `docs/evidence/` or a classification in its inventory. A record keeps
  the revision, command and observed result. Generated output stays in
  ignored `.cache/` storage. The check hashes the frozen inventory entries
  directly from their text. An unclassified run name fails the check.
- **`ENUMERATION-PARITY`** — each declared documentation list matches
  the set it describes. This list, for example, must contain exactly the
  checks registered in the driver.

  The generated `docs/TASK_TREE_INDEX.md` lists one row per task tree.
  To look up a work-unit identifier from a commit, follow its tokens
  through the bounded shards next to that index. The lookup includes
  identifiers from closed trees so their commits remain traceable.
  The check compares the full set of identifiers across the shards
  with the tracked definitions, catching both omissions and extras.

  The archive catalogue links each tracked descriptor exactly once. If
  the `task-tree-index-closed-rows.md` row is removed, this check reports
  the missing filename.
- **`README-GROWTH`** — checks that `README.md` stays within its line and
  byte limits and that the project-owned `README_POLICY.md` is present.
  A short line count can still exceed the byte limit. The check names
  the appropriate home for details that outgrow the landing page.
- **`TABLE-RENDER-FIDELITY`** — checks that Markdown data rows have the
  header's column count and sit inside a table. Inside a row, an unescaped
  `|` splits a cell even inside a code span. The trailing pipe is optional.
  Text after the last pipe becomes a cell, so a heading appended to the
  row can disappear when the renderer drops the extra cell. Give the heading
  its own line outside the table. A missing cell can move later content under
  the wrong column. A blank line ends a table, so a later row of pipes can appear
  as literal text. Fenced examples are skipped. Four known short rows
  in historical task files are tracked as fixed exceptions.

  The original separator scan found 36 rows losing 57,283 characters,
  including five detail links. The later continuity scan found 33 rows
  outside a table carrying 36,458 bytes. Five of those belonged to this
  very registry.
- **`BOOK-CITATIONS`** — book chapters explain findings in terms readers
  can follow. References to repository tasks and decisions belong in a
  final provenance section. A check counts these references in chapter
  prose and requires the count to fall as chapters are repaired.
- **`BOOK-LINK-TARGETS`** — checks that local chapter links resolve within
  `book/src`. mdBook rewrites `.md` targets to `.html`. A link to a Markdown
  file outside the book can work in the repository and fail in the rendered
  book because that target never gets built. Name such files in backticks.
  The check reads Markdown source and checks the file target. Rendered
  heading anchors can be checked in the built book.
- **`ARCHIVE-RETRIEVAL`** — runs the retrieval commands from
  `docs/archive/` and verifies the recovered text by line count, byte count
  and SHA-256. Each recovery points to content that existed at a Git
  revision. The check requires at least one descriptor.

  The archived material includes the 2.6 MB `CHANGES.md` and the historical
  task index containing 70 closed-tree rows. The live task index is still
  maintained. Before retiring unique material, the descriptor needs a
  guarantee that the objects remain reachable off-machine. For duplicated
  material, it identifies the independent copy. That is why retiring
  `CHANGES.md` waited for publication of the history holding it.

  The size-containment check separately verifies whether the descriptor
  has a retention owner and a recovery procedure, and whether it is
  excluded from mandatory startup reading. It uses
  `scripts/live_doc_inventory.py --operations` for those checks.
- **`WORKFLOW-PARSE`** — every tracked `.github/workflows/*` and
  `action.yml` **parses**, and carries at least one document whose root is
  a mapping. A plain — unquoted — YAML scalar may not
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

**How the registry list is checked.** HTML comments mark its start and
end, and the check reads only the marked list. On July 31, 2026, deleting
each list in turn still left three of ten checks green when they searched
the entire file. Ordinary words such as `state` also appeared in the
surrounding prose. A deletion control now checks that a missing list
triggers a failure.

The driver checks that each registered script exists and is executable,
collects the results and exits nonzero on any breach. The registry table
gives each check's name, type, command and purpose. Its linked record
under `docs/doctrines/` explains what the check covers and how to verify it.
The two code-scoped checks are *scope-aware*: they govern only commits that
stage `src/`/`tests/`/`examples/` or a behaviour-altering manifest, and
exempt pure docs / workflow commits. Enforcement is layered exactly like
the memory architecture: discovery in every harness's bootstrap pointer
(E1), the per-doctrine checks (E2), `.githooks/pre-commit` (E3), and the
same driver in CI (E4) — which a `--no-verify` cannot reach. When a
generated artifact misbehaves, look up the relevant instrument in
`TOOLBOX.md`. Each entry gives its command and purpose. The instrument's
record in `docs/toolbox/` explains how it works and what output to expect.
The Claim and work-record checks entry gives commands for replaying a claim,
reviewing published recipes, summarizing a tool matrix report, and checking
resume pointers against Git history.
Workflow commands live with the steps that call them. A claim's dedicated
reproduction command lives with that claim. Run
`python3 scripts/instrument_catalogue_census.py` to list script paths absent
from the catalogue text. The census exits `0` after a successful scan and `2`
when it cannot load its inputs.

## Claim verification: what "checked" means before a number is published

Doctrine enforcement asks *"is this rule enforced?"*. A sixth portable
architecture asks the question that comes first — ***"is this number
earned?"*** — because a gate built on an unverified measurement enforces
the wrong thing precisely and forever. ANVIL adopted `CLAIM_VERIFICATION.md`
on August 15, 2026. Its central requirement is to make a claim traceable
to the command, source or observation that establishes it.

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

The August 2026 adoption audit measured 479 published `Verification:`
records in `docs/tasks/`. In that sample, legs 1 and 2 were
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
refuse. That sweep measured **464** declared registry constants and **6**
carried in the scripts that gated a commit at adoption. A named tool
recomputed each registry constant. Running those tools was manual at the
time of the sweep.

The same leaf caught one of its own claims mid-flight — an ad-hoc walk
reported `0` of those 464 constants because it had defined its recursion
and never called it, and `0` was precisely the plausible answer. It was
caught by promoting the measurement into an instrument with a floor. That
is leg 3 paying for itself inside the leaf that adopted it, and it is the
best short argument for the standard that this repository can offer.

### Current commit and CI checks

The commit hook and CI both run `LIVE-DOC-CONTAINMENT`. Once the registry
and document limit checks pass, it runs six declaration checks from
`scripts/live_doc_inventory.py`. These cover surface classification
(`--classify`), aggregate declarations (`--axis-liveness`), debt (`--debt`),
maintained references (`--authority`), partitions (`--partitions`), and
retention operations (`--operations`). Run the same containment check
locally with `python3 scripts/check_live_doc_containment.py`. Its
`delegated` output line reports the result of each mode.

The commit workflow runs `python3 scripts/reverify_run.py --changed` to
execute eligible `reverify:` commands in staged knowledge and decision
cards. It reports when the staged set contains no cards. When a shared
producer changes, check the unchanged cards that depend on it as part of
that change.

A plain command such as `printf "%s\n" "$value"` reaches Bash with its
argument quotes intact. A field enclosed in matching outer quotes loses
that wrapper. In a single-quoted wrapper, write a literal single quote
as `''`.

### Claims in prose

Certain structured claims in live prose have dedicated checks.
`PASS-ORDER-CLAIMS` checks “runs last” statements when it can identify the
pass from the statement or its code context. It derives the order from
the generator. `python3 scripts/pass_order_census.py --census` reports
statements with ambiguous subjects for review.

For general prose, publish the command and the revision or input it ran
against. State any inference or missing verification explicitly. During
the August 2026 adoption, a human review found three errors in decision
prose, including an interval with no source, a claim about all four members
that failed for one member, and a correction backed by an ignored file.

On August 16, 2026, `scripts/prose_interval_census.py` examined 18 duration
claims across 8 of 74 decision records. It looked for nearby text naming
an endpoint that a command could resolve. In the two motivating examples
it accepted the sourced seven-week claim and flagged the unsourced claim.
The following results explain why duration claims still need review.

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

`scripts/prose_interval_census.py` remains a diagnostic. Use its results
to locate claims for review and verify each measurement at its stated basis.

Run `python3 scripts/reverify_paragraph_split.py` to find possible sentence
splits before publishing book edits. It counts paragraph boundaries outside
code fences and recognizes a standalone annotation immediately before a
fence as the start of an example. Check flagged passages in the rendered
chapter to confirm whether the surrounding sentence was split.

## Testing strategy

`cargo llvm-cov --release` measures Rust source coverage. The historical
baseline and its reproducing commands are in `docs/coverage-baseline.md`.
Coverage describes the code exercised by an instrumented test run. A locked
build and the coverage recipe check compilation and execution.

Run `python3 scripts/reverify_downstream_dump.py --hook bisim` to check the
flop merge fixture, or use `--hook seq` for the sequential module fixture.
Each test writes its opt-in SystemVerilog dump to a process-specific directory
under `.cache/anvil-sandbox/` by default. The helper uses the path printed by
the test and runs Verilator, Yosys with and without ABC, and Icarus on that file.
You can set `ANVIL_SANDBOX_ROOT='.cache/scratch/fixture dumps'` to keep these
files in a separate checkout-local directory. The helper returns `0` when
every tool accepts the file, `1` for a rejection, `2` when a prerequisite
prevents the check, and `9` when invoked without a hook or `--self-test`.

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

`scripts/hygiene.sh --print-toolchain` reports the numbered Rust compiler
selected by CI. Before publishing, `scripts/hygiene.sh --with-tests` runs
formatting, Clippy, and the test suite on that compiler.
`scripts/pin_freshness.sh` compares it with the current stable release. Its
temporary pin-reader diagnostics stay under `.cache/scratch/` and are
removed after the lookup.

When a negative control targets a Rust test, use `fires-test:MODULE::TEST`
with `scripts/negative_control.sh probe`. A compilation error and a failed
test both give Cargo exit 101. The named expectation also checks the test's
failure line under ordinary Cargo output. Use `fires-compile` when the
compiler rejection itself is the intended result. For a failure expectation,
the probe verifies the baseline before editing. It restores the edited file
and prints its local transcript path.

Run `python3 scripts/sweep_controls.py --only reverify_0105_leg1.py` to see
the replication check run over a nested assignment and a cross-module
near miss. The runner reports a test's explicit exit `1` as `RED`. A Python
traceback on stderr with the same exit code is `BROKEN`. A timed-out process
is `UNKNOWN` with exit `124`, and its transcript keeps output produced before
the deadline.

Use `python3 scripts/sweep_controls.py --list` to see which commands a full
sweep will run. Run a full sweep with the checkout idle. This makes its
before-and-after worktree checks interpretable. A probe that needs an
explicit subject can return `NO-RUN` when the sweep invokes it without
arguments. That verdict records a skipped experiment. The named probe's
help lists the inputs needed to run it.

Run `bash scripts/control_book_link_targets.sh` to check the book's link rules.
It copies the tracked chapters into a temporary directory under `.cache/scratch/`,
applies the test links to the copy and checks the clean copy before and after
the cases. The control creates the scratch directory when needed.

Run `python3 scripts/control_dev_notes_index.py` after refreshing the local
indexes to check the development-notes index. The added-row, missing-row and
stale-shard cases use privately generated index files under `.cache/scratch/`.
The stale-shard check reads the fixture from disk and requires no Git staging.
The task-index control also uses an isolated fixture for member and rollover
edits. Its front-door checks read the same generated index inventory as the
live documentation check.
It also verifies that each rollover's successor names its predecessor.
That check catches a missed link even if two independent index extractors
both skip the same field.

Run `python3 scripts/part_change_gate.py --self-test` to exercise the rollover
capacity check. The staged and clean-tip controls both reject growth that
would use the reserve and allow a seal with its reciprocal successor in the
same change. Both routes use the registry and update history from the
revision before the change.

Run `python3 scripts/control_task_index_shards.py` to check the generated
shards. An extra shard exists only in the private fixture. The generator
reports it as stale, and the parity check independently reports its foreign
ID. Editing prose outside the ID list changes the byte check while the
set comparison still passes.

The debt declaration control derives its test cases from the current
registry. One fixture claims a navigation breach absent from its pinned
baseline. Another adds an empty debt declaration to a surface whose
measured size is within its targets. Each case checks the reported reason.
The authority declaration control changes the book's declared index depth
and verifies that the check names both the changed number and the measured depth.

The Knowledge Map shard control generates a small map from fixture facts
and checks edited, missing and stale shards. Its filesystem scan stays inside
the fixture, including when invoked from an environment with Git variables set.
The navigation probe walks the generated map and counts its reachable shards
against the map's own declaration. Run `scripts/refresh_indexes.sh` after
checkout to materialize the local indexes.
Run `python3 scripts/mandatory_index_bound_probe.py` to see which collection
members have a resolving link, a name in the index, or neither. The probe
follows generated pages belonging to each index and stops at links to other
documents. An unavailable index names the missing input and exits with code 2.

The exact-token residue check illustrates how whole identifiers affect an
inventory. It finds `width_parameterization_prob`, counts the substring
`width_parameterization`, and checks that the shorter spelling never occurs as
a whole token. It lists related identifiers so readers can see when the corpus
has grown.

Run `python3 scripts/task_part_pressure_probe.py --json` to inspect writes made
after a task tree was sealed. The report includes the seal and later commit IDs.
Its control exercises a clean sealed history and a history with later writes.

Run `python3 scripts/sweep_controls.py --only control_pass_order_claims.sh`
to check the pass-order control and reconcile its summary with its exit code.
A successful run with `10 row(s) PASS, 0 FAIL` reports ten passing rows.
Use the full sweep on a clean checkout when closing a control-surface milestone.
During implementation, select the controls that exercise the current change.

The Markdown table and workflow controls provide file inventories to copies
of the live checkers. Each requires an error for an empty inventory and
verifies that malformed files outside that inventory are ignored. The
workflow control also checks that a missing YAML parser is reported.

Claude Code checks for pipelines that can hide a verification command's exit
status. A quoted argument such as `'left|right'` is accepted. A shell pipeline
such as `cargo test | tail -25` is declined. Send the command output to a
local log when you need to inspect it separately. The hook checks each command
segment, including segments after a logged `ram_guard.sh` run.
For a logged run, use `--log .cache/scratch/check.log` before the wrapper's
`-- COMMAND` delimiter.
It also skips data in a complete here-document such as `<<'EOF'`. The opener
and commands after the closing delimiter are still checked. Unquoted bodies
with shell expansions and ambiguous syntax receive line-based checks.

Run `bash scripts/probe_commit_slice.sh` to check the commit wrapper's
message handling. It runs the shell commands with private Git and Cargo
stand-ins. A rejected commit preserves the exact message bytes. An accepted
commit receives the original message before the wrapper clears the file.
The probe also checks that source changes dispatch the fast tests and that
the final verdict remains visible through `tail`. Its fixtures stay under
`.cache/scratch/` and create no Git commits.

The formatting control runs the pinned rustfmt against private source
files and reads a supplied staged-path list through the checker's ordinary
Git command. It checks empty and documentation-only lists, named refusal
diagnostics and the removal of its own backup files.

Run `python3 scripts/ir_node_order_attribution.py --self-test` to check the
inventory of finalization passes that can change the node graph. Each pass
named in an experiment must match exactly one definition. A test that
exits with a failure produces an unmeasurable result even when it prints
census counts before the failure.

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
matters too. Removing the shared predicate failed an earlier assertion
about direct selection. Removing only the fallback filter left the test
passing because the fixture's widest source was already the valid input.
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

Use the commands above to measure your checkout. In an earlier audit,
four of five printed counts had drifted, one by 72%.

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

To count the integration tests, run `cargo test --release --test pipeline -- --list`
in the checkout you want to measure. A dated result describes the revision
that was tested. The older count in this chapter called itself current
months later and had fallen below one third of the actual total.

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

## Provenance

<!--provenance-->
- Run records and older evidence: decision `0030`.
- Phase 4 hierarchy closure and the 840-design matrix: `PHASE-4-HIERARCHY.3`.
- The signed scalar design: `CAPABILITY-BREADTH-EXPANSION.7b`.
- The December 2026 clean publication: decision `0137`.
- Question index shards: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b2`.
- Task ownership, local paths and run records: decisions `0053`, `0031` and `0030`.
- Checked lists, task lookup and README limits: decisions `0033`, `0058`, `0059`, `0080` and `0036`.
- Markdown table measurements and exceptions: `OVERFLOW-DESTINATION-INSTRUMENTATION.6`, `MARKDOWN-TABLE-CONTINUITY.1` and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.25`.
- Book links, archive retrieval, and the archived task index: decisions `0046` and `0053`, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b`.
- Archive retention and startup reading: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2c`.
- Workflow parsing and list deletion controls: `CI-GATE-HEALTH.7` and decision `0037`.
- Doctrine and instrument records: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.65` and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b`.
- Claim evidence and the duration census: decisions `0071` and `0075`.
- The pool-source fixture and review: `TRUST-HARDENING.22b` and `TRUST-HARDENING.72`.
- Historical test count audits: `BOOK-TEST-COUNT-SHADOWS` and `DATED-COUNT-SWEEP-EXEMPTION`.
<!--/provenance-->
