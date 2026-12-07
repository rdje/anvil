# User Guide

> **Reading an evidence-bank citation.** A bare `anvil-<name>` below names the
> **run** that produced a result, not a directory you can open. Banks cited
> before decision [`0030`](docs/decisions/0030-durable-closure-evidence-citations.md)
> lived under the OS temp dir and are **gone**; they are listed as historical
> breadcrumbs in [`docs/evidence/INVENTORY.md`](docs/evidence/INVENTORY.md) §1,
> and the way to re-verify one is to re-run its named gate command at the commit
> the claim was made. Banks recorded since `0030` carry a committed digest in
> [`docs/evidence/`](docs/evidence/README.md).

## Installation

```bash
git clone <repo> anvil
cd anvil
cargo build --release
```

The binary lands at `target/release/anvil`.

When running from the source tree, Cargo's default run target is
`anvil`, so `cargo run -- ...` invokes the generator. The repo-owned
matrix harness is selected explicitly with
`cargo run --bin tool_matrix -- ...`.

## Basic usage

Generate a single module to stdout:

```bash
anvil --seed 42
```

When a reader closes a pipeline before consuming all the generated
SystemVerilog or JSON, ANVIL treats the closed pipe as a normal end
of output. ANVIL reports other errors from the stdout writer.

Generate one real depth-1 hierarchical design to stdout:

```bash
anvil --seed 42 --hierarchy-depth 1 --num-leaf-modules 3
```

Generate one depth-1 hierarchical design that reuses a 2-definition
leaf library across 5 child instances:

```bash
anvil --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 5
```

Generate one bounded recursive hierarchy tree whose realized depth is
picked inside `[2:3]` and whose non-leaf modules each instantiate
between 2 and 4 children:

```bash
anvil --seed 42 --min-hierarchy-depth 2 --max-hierarchy-depth 3 --min-child-instances-per-module 2 --max-child-instances-per-module 4
```

Generate one bounded recursive hierarchy tree with a per-depth
branching profile layered on top of the fallback range:

```bash
anvil --seed 42 --min-hierarchy-depth 2 --max-hierarchy-depth 2 --min-child-instances-per-module 1 --max-child-instances-per-module 3 --child-instances-per-depth 0=4:4 --child-instances-per-depth 1=2:2
```

Generate 100 modules into a directory:

```bash
anvil --seed 42 --count 100 --out ./generated
```

Generate a source-level frontend/elaboration accept artifact with its
expected-facts manifest:

```bash
anvil --artifact frontend --seed 0 --lane-n-params 4 --lane-n-children 2 --out ./frontend-artifact
```

That writes `./frontend-artifact/acc_0.sv` and
`./frontend-artifact/acc_0.json`. The `.sv` keeps package constants,
top parameters, chained localparams, instance parameter bindings, and
the generate predicate symbolic; the `.json` records the resolved facts
that the parity gates compare against downstream tool output. Omitting
`--out` prints the `.sv` to stdout and the manifest to stderr so stdout
pipelines stay clean.

Generate an oracle-backed const-expression micro-design artifact:

```bash
anvil --artifact microdesign --seed 7 --lane-n-params 5 --out ./microdesign-artifact
```

That writes `./microdesign-artifact/mc_7.sv` and
`./microdesign-artifact/mc_7.json`. In both non-DUT lanes the `--out`
filename stem is the artifact's **top** name as the lane builder
recorded it — the same name the manifest's `top` field carries — so the
two can never disagree.

The microdesign and frontend lanes require `--count 1`, which is the default.
Run the command once per seed to generate artifacts for multiple seeds.

Each module lands in its own `.sv` file named by seed and index, e.g.
`generated/mod_42_0007.sv`. A `manifest.json` in the output directory
records the seed, knobs, and per-module summary (port counts, widths,
node count, flop count).

If emitting a module or design fails, ANVIL finishes the manifest with
the records it already completed and exits with the artifact error.
A retry with the same seed and configuration regenerates those files.

When hierarchy is enabled (`--hierarchy-depth 1`), each generated
design writes one `.sv` file per module by default, and `manifest.json`
switches to a `designs` array. Each design entry records the `top`
module name plus the module/file list for that design. With
`--group-design-modules`, all modules of each design go into
`designs/<top>.sv` under the output directory. The design entry's
`grouped_sv_path` and every module's `file` point to that file.
Grouped `tool_matrix` scenarios use the same path and hash the combined
source in their resume checkpoints.

The wrapper separates leaf-library size
(`--num-leaf-modules`) from instantiated child count
(`--num-child-instances`): `0` preserves the legacy exact-once wrapper
behavior, smaller values under-instantiate the library, and larger
values reuse child definitions.

## Tracing and debugging

When diagnosing generator behavior — why a particular motif fired,
which retries happened, which pool entry was picked — enable the
built-in trace with `--trace <level>`:

| Level    | What you see                                                             |
|----------|--------------------------------------------------------------------------|
| `none`   | Silent (default). No output. `off` accepted as alias.                    |
| `low`    | Module start/done, strategy chosen, retry / fallback warnings.           |
| `medium` | Phase transitions inside each strategy, flop drain milestones.           |
| `high`   | Per-frame / per-cone events, motif dispatch, terminal-tier picks, anti-collapse rollbacks. |
| `debug`  | Strict super-set of `high`: every `pick_gate` return, every `intern_gate` / `intern_constant` create-or-reuse, with depth + width + node id. Use when you need to answer "who created this node?" |

Every level works in any build, including `--release`, and tracing never changes the
generated design. Trace output goes to stderr (so stdout stays clean for generated SV)
or to a file with `--trace-file <path>`:

```bash
anvil --seed 42 --trace medium 2> trace.log
anvil --seed 42 --trace high --trace-file run.log
```

The trace format is deterministic: same `(seed, knobs)` produces the
same trace bytes. No timestamps, no thread IDs, no ANSI colors.
Emojis mark milestone / retry / fallback events (`🚀 start`,
`✅ done`, `🔁 retry`, `❌ exhausted`, `⚠️ fallback`, `✍️ emit`,
`🧱 block`, `🔧 operator`, `🍃 leaf`).

## Metrics

Every generated module is measurable. A post-hoc walk produces a
JSON metrics block covering size (nodes, gates, flops, constants),
per-kind gate distribution, constant width/value distribution,
mux shape (2-to-1 count, degenerate count), concat shape
(replication vs heterogeneous), sharing (num shared nodes, max
and average fanout), flop kind and mux-shape distribution,
bounded semantic gate-merge count (`semantic_gates_merged`),
endpoint-preserving flop-merge count (`flops_merged`),
deterministic FSM block merge count (`fsms_merged`),
design-level canonical and bounded-semantic module signatures
(`canonical_module_signatures`, `semantic_module_signatures`),
structural and semantic module duplicate-pair counts
(`num_structurally_duplicate_module_pairs`,
`num_semantically_duplicate_module_pairs`),
AST-instance saturation (`max_gate_ast_multiplicity`,
`max_constant_ast_multiplicity` — relative to the
`max_ast_instances` cap), and operand-arity distribution
(`gate_operand_count_histogram`, `max_gate_operand_count`,
`max_operand_count_by_kind`), and combinational-depth distribution
(`max_gate_depth`, `gate_depth_histogram`), and **per-module motif presence**
(`num_fsms`, `num_mealy_fsms`, `num_memories`,
`num_packed_aggregate_groups`, `num_array_packed_aggregate_groups` —
introspection schema `1.29`).

**Motif presence is on the per-module block, and reading `fsms_merged` for it
is a trap.** `fsms_merged` counts FSM blocks the state-sharing pass merged
*away*; it reads `0` on a module carrying a perfectly real FSM. Until schema
`1.29` the only motif counters were the *per-design* `num_fsm_modules` /
`num_memory_modules` / `num_packed_aggregate_modules` family, which count
**modules** and therefore live on `DesignMetrics` — absent from a
non-hierarchical run, which generates a `Module` and no `Design`. So a flat
`--fsm-prob 1.0` run emitted an FSM that no metric reported. The five
per-module counts close that; the aggregate pair counts projected interface
**sides** (`0`/`1`/`2`), not a presence bit.

```bash
# Dump metrics to stderr alongside the SV to stdout.
anvil --seed 42 --metrics 2> metrics.json

# Multi-module runs: metrics are always embedded in manifest.json.
anvil --seed 42 --count 100 --out ./generated
# → ./generated/manifest.json has metrics per module.

# Hierarchy mode also embeds per-design composition metrics.
anvil --seed 41 --count 1 --out ./generated-hier --hierarchy-depth 1 --num-leaf-modules 3 --num-child-instances 5
# → ./generated-hier/manifest.json has both per-module metrics and
#   per-design hierarchy metrics.
```

For a single hierarchy run to stdout with `--metrics`, stderr contains
a sequence of JSON objects. The design metrics object comes first,
followed by one object per module.

Typical use: sweep a knob over a few values, grep the metrics
block, verify the knob is producing the intended distribution
shift. Examples:

- `num_muxes_degenerate` counts final muxes whose two branches share a node
  ID. Combinational rewrites and state merges preserve distinct branches at
  `mux_arm_duplication_rate=0.0`. Final cleanup also folds branches that
  emit the same known literal at that rate.
- `num_signed_gates` counts retained signed operators. `gates_by_kind`
  shows the operation breakdown, and a design counts each emitted
  module definition once. Signed comparisons take equal-width operands
  and produce one bit.
- `num_guarded_arithmetic_gates` counts retained guarded division, remainder,
  square and cube gates. A design counts each emitted module definition once.
- `num_extended_logic_gates` counts retained logical connectives, negated
  reductions, bitwise XNOR and case comparisons. `gates_by_kind` gives the breakdown.
- `num_bit_query_gates` counts retained population-count and one-hot queries.
  `gates_by_kind` reports `countones`, `onehot`, and `onehot0`.
- At effective `operand-unique` and above, `operand_duplication_rate < 1.0`
  keeps Add and Mul operand IDs distinct during construction and settled rewrites.
- Raising `max_ast_instances` should raise `max_gate_ast_multiplicity`.
- Raising `max_gate_arity` should raise `max_operand_count_by_kind["add"]` exactly.
- Raising `max_depth` should raise `max_gate_depth` monotonically.
- Raising `priority_encoder_prob` should raise `num_priority_encoder_blocks` monotonically.
- Raising `case_mux_prob` should raise `num_case_mux_blocks` monotonically.
- Raising `casez_mux_prob` should raise `num_casez_mux_blocks` monotonically.
- Raising `for_fold_prob` should raise `num_for_fold_blocks` monotonically.
- Raising `dynamic_decision_operand_prob` should *lower*
  `num_statically_folded_case_mux_blocks` +
  `num_statically_folded_casez_mux_blocks` +
  `num_statically_folded_for_fold_blocks` (schema `1.31`) — the per-op count of
  structured gates the **emitter resolves away** into a plain `assign`. It has
  no `built` counter of its own, because it changes which operand a block is
  given rather than how many blocks are built; these three are the observable.
  Since decision `0124` the constraint is applied **twice** — at the builders and
  again after the cleanup passes that used to re-create the condition — so on the
  corpora measured it drives them to **zero**, not merely down: 1,296 of 3,720
  structured gates folded at the default, **0** of 5,129 at `1.0`, over 40
  modules one per seed. They do **not** correct the three `..._blocks` counters
  above: those count blocks built, and these count what the emitter does with
  them.
- Raising `comb_mux_encoding_prob` should shift the `num_comb_muxes_encoded / (num_comb_muxes_one_hot + num_comb_muxes_encoded)` ratio toward the knob value.
- `nested_associative_operand_count` measures how many same-op nested
  operand slots are still flattenable under the current duplicate
  policy. At the default strict `operand_duplication_rate`, it should
  be 0 once the live Associative layer has done its work.
- Raising `flop_prob` should raise `num_flops` / `num_nodes`.
- `fsm_prob=1.0` → `num_fsms > 0`; `memory_prob=1.0` → `num_memories > 0`;
  `aggregate_prob=1.0` → `num_packed_aggregate_groups > 0`. All three work on
  a **flat** `--count 1` run, which is the point of them.
- `aggregate_array_prob=1.0` can raise `num_array_packed_aggregate_groups`
  when every projected group has equal **emitted** widths within that group.
  Equal `min_width` and `max_width` start the ordinary ports at one width.
  Cleanup can narrow a port that only uses its low bits, and a mixed-width
  group selects the packed-struct projection.
- `memory_prob` rolls **before** `fsm_prob` and returns early on a hit, so
  `memory_prob=1.0` together with `fsm_prob=1.0` yields `num_fsms == 0`. Use a
  fractional `memory_prob` to observe both in one run.
- `identity_mode=relaxed` → gate count and AST multiplicity jump because
  the NodeId-identity ladder is disabled entirely.
- Under `identity_mode=node-id`, the live bounded `e-graph` fragment can
  collapse small-support combinational cones too, including gates proven
  equal to an existing endpoint or constant after helper endpoints cancel
  out. The current truth-table proof can enumerate up to 12 endpoint-
  support bits, but only while the cone also fits the node/work budget;
  larger candidates fall back to structural identity.
  `semantic_gates_merged` tells you how much post-construction semantic
  gate sharing it found.
- Under `identity_mode=node-id`, equivalent state cones can collapse too;
  `flops_merged` tells you how much sequential sharing the post-drain
  pass found.
- With `bisimulation_flop_merge=true` in a JSON config or library
  `Config` (opt-in, `default=false`), ANVIL additionally merges flops
  proven sequentially equivalent *up to a state correspondence* — for
  example two mutually-recursive registers (`D_f=Q_g`, `D_g=Q_f`, equal
  reset) — via a bounded greatest-fixpoint bisimulation, a class the
  exact flop merge provably cannot prove. Active only under
  `identity_mode=node-id` with effective `factorization_level=e-graph`;
  resetless flops are excluded (no reset base case); over-budget cones
  fall back to structural identity. `bisimulation_flops_merged` records
  the extra sharing. Enable it with the on-only `--bisimulation-flop-merge`
  CLI flag (since `KNOB-ERGONOMICS-AND-PRESETS.2b.1`), a `Config` value, or
  config file.
- Under `identity_mode=node-id`, duplicate deterministic FSM blocks can
  collapse when their selector proof, encoding, transition table, and
  Moore-output table match; `fsms_merged` records that sharing.
- With `hierarchy_semantic_module_dedup=true` in a JSON config or
  library `Config`, ANVIL can also collapse non-top pure-combinational
  modules whose bounded whole-module truth tables match. Supported
  classes are instance-free modules and pure-combinational wrappers
  with at most 8 child instances whose children are also inside the
  proof boundary. The pass is active only under `identity_mode=node-id`
  with effective `factorization_level=e-graph`; `identity_mode=relaxed`
  keeps it off. The proof is deliberately bounded: matching `(PortId,
  width)` interfaces, <= 12 emitted input-support bits, <= 128
  reachable output cone nodes, no flops, memories, FSMs, parameters, or
  aggregates, and <= 128-bit outputs. Leaf and wrapper proofs stay
  separate, and ancestor/descendant wrapper groups are skipped.
  `num_semantically_duplicate_module_pairs` tells you how many
  proof-equal module pairs remain.
- With `hierarchy_sequential_module_dedup=true` in a JSON config or
  library `Config` (opt-in, `default=false`; enable from the CLI with the
  on-only `--hierarchy-sequential-module-dedup` flag since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`, like the two dedup knobs above),
  ANVIL extends that module merge to **stateful
  flops-only leaf modules**: it proves two of them observationally
  (sequentially) equivalent by a bounded *cross-module* bisimulation
  (the flop-level greatest-fixpoint refinement lifted across both
  modules' state, primary inputs unified by `(PortId, width)`) plus
  output-cone equality under the resulting quotient — the sequential
  generalization of the combinational module dedup above. Active only
  under `identity_mode=node-id` with effective
  `factorization_level=e-graph`. First cut excludes modules with
  memories, FSMs, child instances, parameters, aggregates, multiple
  clock domains, or any resetless flop; over-budget candidates fall back
  to no-merge. `num_sequentially_duplicate_module_pairs` (and the
  per-module `sequential_module_proof_signatures`) tell you how many
  sequentially-equivalent stateful-leaf pairs remain.
- `factorization_level=none` (under `identity_mode=node-id`) → gate count
  grows; `=cse` and above shrinks it.

Live probability-roll counters are collected in
`knob_roll_attempts` / `knob_roll_fires`, so every `gen_bool`
site now has explicit attempt/fire telemetry. Anti-collapse
retries and terminal-tier picks are still primarily visible in
`--trace high`.

## Reproducibility

Use the same generator revision, seed, and effective knobs to reproduce
the SystemVerilog bytes. To reproduce a specific module, pass the exact
seed reported in `manifest.json`. [Comparing platforms](book/src/knobs.md#comparing-platforms)

## Knobs

Knobs control the shape and complexity of generated modules. Pass them
as CLI flags or via a JSON config file (`--config knobs.json`).

**What this table contains.** It is **exhaustive over the knobs**: every flag that
sets a knob has a row — directly (its value is a `Config` field, so it is equally
settable in `--config knobs.json`) or as a convenience flag that sets several at
once. Flags that select a *mode* rather than a knob *value* — run size and
destination, artifact lane, tracing, and the introspection dumps — are documented
by their own sections and are deliberately not tabled. The two sets partition
`anvil --help` with nothing left over, so a **knob** without a row here is a defect
and a **mode** flag without one is not. (`anvil hunt` is a separate command with a
separate flag namespace; its flags are tabled under
[`anvil hunt`](#anvil-hunt-turnkey-cli-bug-hunt), not here.)<!--enum:knob-flags-->

| Flag                    | Default  | Meaning                                         |
|-------------------------|----------|-------------------------------------------------|
| `--min-inputs`          | 2        | Minimum primary input count per module          |
| `--max-inputs`          | 8        | Maximum primary input count                     |
| `--min-outputs`         | 1        | Minimum primary output count                    |
| `--max-outputs`         | 4        | Maximum primary output count                    |
| `--min-width`           | 1        | Minimum port width in bits                      |
| `--max-width`           | 32       | Maximum port width                              |
| `--max-depth`           | 6        | Maximum cone recursion depth                    |
| `--flop-prob`           | 0.15     | Probability a cone node becomes a flop          |
| `--max-flops-per-module`| 32       | Hard cap on flops emitted per module            |
| `--min-mux-arms`        | 1        | Minimum M for the M-to-1 one-hot mux on flop D  |
| `--max-mux-arms`        | 4        | Maximum M for the M-to-1 one-hot mux on flop D  |
| `--flop-qfeedback-prob` | 0.5      | Probability of Q→D feedback when no select fires|
| `--flop-sync-reset-prob` | 0.0     | Probability of synchronous reset on a DUT cone flop |
| `--flop-resetless-prob`  | 0.0     | Probability that a DUT cone flop has no reset. Evaluated before synchronous reset. |
| `--flop-enable-prob`    | 0.0     | Probability that a DUT cone flop captures only when a selected data-input bit is high. |
| `--active-high-reset`   | off      | Use `rst` and `rst_b` as active-high DUT resets. Config and MCP use `active_high_reset`. |
| `--falling-edge-clock`  | off      | Use `clk_n` and `clk_n_b` as falling-edge DUT clocks. Config and MCP use `falling_edge_clock`. |
| `--flop-mux-encoding-prob` | 0.5   | Probability an encoded-select mux is used (vs one-hot)|
| `--min-gate-arity`      | 2        | Min arity N for associative operators (And/Or/Xor/Add/Mul)|
| `--max-gate-arity`      | 4        | Max arity N for associative operators                 |
| `--comb-mux-prob`       | 0.1      | Probability a non-leaf node becomes an M-to-1 comb mux|
| `--comb-mux-encoding-prob` | 0.5   | Per-mux probability of Encoded vs OneHot (comb muxes) |
| `--construction-strategy` | interleaved | Strategy: `sequential` \| `shuffled` \| `interleaved` (default) \| `graph-first` (deprecated alias) |
| `--graph-first-pool-size` | 32       | Legacy knob retained for backward-compatible configs; ignored by the current live path |
| `--coefficient-prob`    | 0.2      | Per-op probability of linear-combination compound motif (Add/Sub/Mul)|
| `--min-coefficient`     | 1        | Min coefficient (strictly positive)                   |
| `--max-coefficient`     | 15       | Max coefficient                                       |
| `--const-shift-amount-prob` | 0.8  | Per-shift probability the shift amount is a constant  |
| `--min-shift-amount`    | 0        | Min constant shift amount                             |
| `--max-shift-amount`    | 7        | Max constant shift amount (clamped to W-1)            |
| `--gate-shift-weight`   | 1        | Relative weight for the Shl/Shr bucket in pick_gate   |
| `--const-comparand-prob`| 0.3      | Per-comparison probability of a constant RHS (additive)|
| `--min-comparand`       | 0        | Min constant comparand value                          |
| `--max-comparand`       | 255      | Max constant comparand (clamped to 2^K - 1)           |
| `--priority-encoder-prob`| 0.05    | Per-emission probability of a priority-encoder block (N 1-bit reqs → log2(N)-bit index)|
| `--case-mux-prob`      | 0.05     | Per-emission probability of a combinational case block; dynamic selectors emit `always_comb case`, constant selectors lower to `assign` |
| `--enum-case-outputs` | off | Construct literal-valued case results and declare eligible results as enums |
| `--casez-mux-prob`     | 0.05     | Per-emission probability of a combinational casez block; dynamic selectors emit `always_comb casez`, constant selectors lower to `assign` |
| `--for-fold-prob`      | 0.05     | Per-emission probability of a bounded combinational fold; dynamic sources emit `always_comb for`, constant sources lower to `assign` |
| `--dynamic-decision-operand-prob` | 0.0 | Probability of replacing a constant `case`/`casez` selector or for-fold source with a signal that carries data dependencies. The late repair uses an existing safe source of the same width when available, including local signals in a parent module. |
| `--slice-read-source-prob` | 0.0 | Per-opportunity probability that a selectable `Slice` takes as its source a signal something other than a slice already reads, when one is wide enough, so its unread bits are not dead. Rolled only when such a source exists. |
| `--hierarchy-depth`    | 0        | Legacy exact hierarchy depth. `1` = depth-1 wrapper slice |
| `--num-leaf-modules`   | 0        | Number of leaf modules pre-generated for the legacy exact depth-1 wrapper slice |
| `--num-child-instances`| 0        | Child-instance count for the legacy exact depth-1 wrapper slice. `0` preserves exact-once instantiation of every generated leaf |
| `--min-hierarchy-depth` | 0       | Minimum depth for bounded recursive hierarchy mode |
| `--max-hierarchy-depth` | 0       | Maximum depth for bounded recursive hierarchy mode |
| `--min-child-instances-per-module` | 0 | Minimum child-instance count for each non-leaf module in bounded recursive hierarchy mode |
| `--max-child-instances-per-module` | 0 | Maximum child-instance count for each non-leaf module in bounded recursive hierarchy mode |
| `--child-instances-per-depth DEPTH=MIN:MAX` | none | Optional per-parent-depth child-instance override layered on top of the bounded recursive fallback range |
| `--hierarchy-child-source-mode` | library | How a parent sources child module definitions: `library` (instantiate from a pre-generated reusable pool) \| `on-demand` (synthesize a fresh definition per planned instance slot) |
| `--hierarchy-sibling-route-prob` | 0.35 | Probability a parent binds a child data input from a previously-instantiated sibling's output. Always acyclic: only earlier child outputs may feed later child inputs |
| `--hierarchy-child-input-cone-prob` | 0.35 | Probability a parent binds a child data input through a local combinational cone over already-available parent sources (parent data inputs, earlier sibling outputs, earlier parent-side route gates) |
| `--hierarchy-registered-sibling-route-prob` | 0.0 | Probability a parent binds a *later* child data input through a local parent flop whose `D` is driven by an earlier sibling output |
| `--hierarchy-registered-sibling-mixed-support-prob` | 0.0 | Probability a registered sibling route mixes parent data-port support into the flop `D` side before driving the later child input |
| `--hierarchy-registered-child-input-cone-prob` | 0.0 | Probability a parent binds a later child data input through parent-local combinational logic and then one local parent flop; the logic may mix parent data inputs with earlier sibling outputs and chain through live earlier parent flops |
| `--hierarchy-parent-flop-prob` | 0.0 | Probability parent-side hierarchy cones may emit local parent flops (parent output cones and parent-composed child-input cones) |
| `--hierarchy-parent-cone-instance-prob` | 0.0 | Probability a parent-composed child-input cone or parent-output cone instantiates an extra child module as an internal parent-cone source |
| `--max-parent-cone-instances-per-module` | 1 | Cap on parent-cone helper child instances one hierarchy parent may instantiate. `1` preserves the first helper slice; `0` disables helper insertion regardless of probability |
| `--share-prob`          | 0.3      | Per-operand probability of reusing an existing wire (DAG-cone fraction)|
| `--terminal-reuse-prob` | 0.3      | Forced-leaf probability of reusing an exact-width pool signal |
| `--constant-prob`       | 0.1      | Forced-leaf probability of emitting a constant instead of a width-adapter fallback |
| `--signed-arithmetic-prob` | 0.0   | Probability of choosing a signed operation at a scalar gate decision |
| `--guarded-arithmetic-prob` | 0.0  | Probability of choosing guarded division, remainder, square or cube at a scalar gate decision with width 2–8 |
| `--extended-logic-prob` | 0.0 | Probability of choosing logical connectives, negated reductions, bitwise XNOR or case comparisons |
| `--bit-query-prob` | 0.0 | Probability of choosing `$countones`, `$onehot` or `$onehot0` at a compatible result width |
| `--gate-bitwise-weight` | 3        | Relative weight for bitwise gate selection      |
| `--gate-arith-weight`   | 2        | Relative weight for arithmetic ops              |
| `--gate-struct-weight`  | 1        | Relative weight for structured ops (mux, selectable `Slice` / `Concat`, etc.)  |
| `--gate-compare-weight` | 1        | Relative weight for comparison ops at 1-bit targets |
| `--gate-reduce-weight`  | 1        | Relative weight for reduction ops at 1-bit targets |
| `--identity-mode`       | node-id  | Coarse NodeId semantics: `node-id` selects the full-factorization doctrine (`NodeId` = expression identity), `relaxed` intentionally disables it |
| `--factorization-level` | e-graph  | Current-build enforcement/proof ladder inside `node-id`: none → cse → operand-unique → commutative → associative → constant-fold → peephole → e-graph |
| `--full-factorization`  | off      | Convenience alias for `--identity-mode node-id --factorization-level e-graph` |
| `--no-full-factorization` | off    | Convenience alias for `--identity-mode relaxed --factorization-level none` |
| `--max-ast-instances`   | 1        | Max times one AST (gate expression / constant) may be materialised as a named node in one module. `1` = strict uniqueness (CSE); higher N permits N copies; `u32::MAX` effectively disables dedup |
| `--operand-duplication-rate` | 0.0 | At `operand-unique` and above, values below `1.0` require distinct add and multiply operands, including signed forms. Set `1.0` to allow repeats. Weaker levels can emit repeats at any rate. |
| `--mux-arm-duplication-rate` | 0.0 | Positive values allow equal branches in assembled muxes. `1.0` also allows them in generic mux gates. |
| `--sv-version`          | 2012     | Target IEEE 1800 standard (`2012` / `2017` / `2023`). All three targets emit the same SystemVerilog with default feature options. The emitter stays within the selected version. Combine `2023` with `--soft-union-slice-prob` to enable `union soft`. The resolved value appears in `--dump-config` and `--introspect`. |
| `--profile`             | none     | Apply a curated knob preset *before* explicit flags: `arithmetic-heavy` / `deep-hierarchy` / `structured-emission-max` / `sv2023-upopts`. Explicit flags override the preset. See "Presets" below |
| `--steer`               | none     | Bias construction-time coverage steering: repeatable `--steer <key>=<weight>` (knob name or category → a non-negative probability multiplier). Layers after `--profile`. See "Coverage steering" below |
| `--function-emit-prob`  | 0.0      | Per-qualifying-gate probability of the `function automatic` emit-projection |
| `--generate-loop-emit-prob` | 0.0  | Per-qualifying-replication probability of the `generate for` emit-projection |
| `--task-emit-prob`      | 0.0      | Per-qualifying-gate probability of the `task automatic` emit-projection |
| `--cone-function-emit-prob` | 0.0  | Per-qualifying-cone probability of the whole-cone `function automatic` emit-projection |
| `--multi-output-task-emit-prob` | 0.0 | Probability for each eligible ungrouped gate to lead a multi-output `task automatic` for two to eight co-supported gates |
| `--mux-if-emit-prob`    | 0.0      | Per-qualifying-mux probability of the procedural `always_comb` if/else emit-projection |
| `--case-mux-if-emit-prob` | 0.0    | Per-qualifying-`CaseMux` probability of the procedural `always_comb` if/else-if priority-chain emit-projection |
| `--casez-mux-if-emit-prob` | 0.0   | Per-qualifying-`CasezMux` probability of selecting data with an if chain after a `casez` decoder |
| `--nested-generate-loop-emit-prob` | 0.0 | Per-qualifying-replication probability of the **two-level** (nested) `generate for` emit-projection. Candidates are `--generate-loop-emit-prob`'s whose replication count factors as `A*B` with `A, B >= 2`; the two surfaces share one pool and this one runs last, so a gate the single-level projection claimed is never also nested |
| `--inline-genvar` | off | Declare each generated loop iterator in its own `for` header |
| `--bare-generate` | off | Emit selected DUT generate constructs without `generate` and `endgenerate` |
| `--soft-union-slice-prob` | 0.0    | Per-low-bits-slice probability of the IEEE 1800-2023 `union soft` up-opt (needs `--sv-version 2023`) |
| `--unique-case-prob`    | 0.0      | Prefix a direct `case` or `casez` with `unique` when its labels are provably disjoint. Multi-arm `casez` also needs a selector proven unable to produce Z |
| `--priority-case-prob`  | 0.0      | Per-qualifying-gate probability of the `priority` qualifier — asserts FULL only, first-match semantics. Rolled **after** `--unique-case-prob`, and skipped for a gate `unique` already claimed (decision `0044`) |
| `--if-chain-qualifier` | `none` | Select `none`, `unique`, `priority`, or `unique0` for eligible procedural case-mux chains |
| `--width-parameterization-prob` | 0.0 | Per-module probability of width parameterization (Phase 5) |
| `--width-parameter-type` | `int` | Select `int`, `untyped`, or signed 32-bit `logic` for generated width parameters |
| `--constant-literal-radix` | `hex` | Choose `hex` or `binary` for sized DUT integer constants. The width and value are preserved |
| `--positional-param-overrides` | off | Emit a child's width override as `#(value)` |
| `--defparam-overrides` | off | Emit a child's width override as `defparam instance.W = value;` |
| `--non-ansi-ports` | off | List port names in the module header and declare them in the body |
| `--two-state-outputs` | off | Declare ordinary DUT output ports as packed `bit`, converting X and Z to zero at each selected output |
| `--integer-output-type` | `packed` | Use `byte`, `shortint`, `int`, `longint`, or `integer` with `unsigned` on ordinary outputs of the matching fixed width |
| `--instance-connection-style` | `named` | Use `implicit` for `.port`, `wildcard` for `.*`, or `positional` for ordered child bindings |
| `--instance-arrays` | off | Group adjacent children with the same module, parameters, and wired output ports |
| `--group-design-modules` | off | Write each hierarchical DUT to one `designs/<top>.sv` file with `--out` |
| `--gate-primitives` | off | Emit eligible bitwise AND, OR, XOR and NOT operations as scalar primitives |
| `--no-port-module` | off | Add one empty, portless child to each hierarchy top |
| `--aggregate-prob`      | 0.0      | Per-module probability of packed-`struct` aggregate emission (Phase 5b) |
| `--aggregate-array-prob` | 0.0     | Given an aggregate-projected module, the probability a uniform-width group becomes a packed array. Does nothing unless `--aggregate-prob` projects the module first. |
| `--direct-packed-array-ports` | off | Place both packed ranges on eligible aggregate port declarations, using the existing array bit order |
| `--memory-prob`         | 0.0      | Per-module probability of an inferrable memory block (Phase 6) |
| `--memory-form`         | `legacy` | Choose `legacy`, `async-read`, `byte-write`, or `true-dual-port` when generating a memory |
| `--stateful-cone-prob`   | 0.0 | Probability of adding combinational logic around a selected memory or FSM |
| `--output-generate-form` | `direct` | Choose `direct`, `if`, or `case` for DUT output assignments |
| `--unbased-output-select` | `false` | Spell an output generate selector as `'0` or `'1` in its one-bit declaration |
| `--packed-union-output-drives` | off | Drive each DUT output through two equal-width views of an internal packed union |
| `--output-bits-width` | off | Derive each output forwarding declaration's width from an elaboration-time `$bits` query |
| `--package-power-widths` | `false` | Use package-qualified constants for entry counts in concrete guarded power tables |
| `--output-assignment-macros` | off | Expand the `assign` keyword of DUT output drives through local macros |
| `--output-assignment-include` | off | Bundle output assignment macro definitions in a header under `--out` |
| `--module-compilation-directives` | off | Wrap each DUT definition in compilation directives |
| `--keep-gate-signal` | off | Mark an eligible gate declaration with `(* keep *)` |
| `--fsm-prob`            | 0.0      | Probability a free-standing leaf becomes a generated-encoding FSM, including library leaves in a hierarchy |
| `--fsm-mealy-prob`      | 0.0      | Per-FSM probability the FSM output is Mealy (depends on the current input too), not Moore; only effective with `--fsm-prob > 0` (decision `0024`) |
| `--fsm-state-enum` | off | Declare the state and next-state variables of generated FSMs with a typed enum |
| `--multi-clock-prob`    | 0.0      | Per-module probability of multi-clock CDC promotion |
| `--cdc-synchronizer-stages` | 2    | Destination-domain flop count in a generated CDC synchronizer chain (≥ 2) |
| `--hierarchy-module-dedup` | off   | Merge modules with matching local structure and child bindings (on-only flag) |
| `--hierarchy-semantic-module-dedup` | off | Enable the opt-in bounded-semantic hierarchy module-dedup pass (on-only flag) |
| `--hierarchy-sequential-module-dedup` | off | Enable the opt-in bounded-sequential whole-module dedup pass (on-only flag) |
| `--bisimulation-flop-merge` | off  | Enable the opt-in bounded bisimulation flop-merge pass (on-only flag) |
| `--max-rss-mb`          | 0        | Stop a DUT `--out` run at an output checkpoint when sampled process RSS reaches this many MiB. `0` disables the check. See "Resource-safe runs" |
| `--ram-abort-pct`       | 0        | Stop a DUT `--out` run at an output checkpoint when sampled host used RAM reaches this percentage (`1..=100`). `0` disables the check. See "Resource-safe runs" |

Most direct flags have an underscore-separated JSON key. For `--max-depth 4`,
use `"max_depth": 4`. The repeatable `--steer` and `--child-instances-per-depth`
flags map to `steering` and `child_instances_per_module_by_depth` respectively.
`--profile` and the factorization aliases select effective settings. Use
`anvil --seed 42 --profile arithmetic-heavy --dump-config` to see the JSON
values for a run. The table coverage check is `ENUMERATION-PARITY` in
[`DOCTRINE_ENFORCEMENT.md`](DOCTRINE_ENFORCEMENT.md).<!--/enum:knob-flags-->

For port widths above 128 bits, constant operations can stay in the emitted
RTL when their result needs bits outside ANVIL's constant representation. See
the [factorization chapter](book/src/factorization.md)
for examples of shifts, arithmetic, masks, and concatenation.

### Presets (`--profile`)

`--profile <name>` applies a **curated bundle of knob overrides**
(`KNOB-ERGONOMICS-AND-PRESETS.2b.1`, decision `0021`) so you get a rich
shape without hand-authoring config JSON. The four curated presets:

- `arithmetic-heavy` — datapath bias: heavier `gate_arith_weight`, lighter
  `gate_bitwise_weight`, wider `max_gate_arity`, more `coefficient_prob`
  and `const_comparand_prob`.
- `deep-hierarchy` — bounded recursive hierarchy (depth 2..=3, 2..=3
  children per parent) with sibling routing, parent-composed child-input
  cones, and parent-local flops.
- `structured-emission-max` — maximum structured-surface **diversity**: all
  nine non-version-gated emit-projections (function / generate-loop / task /
  multi-output-task / cone-function / mux-if / case-mux-if / casez-mux-if /
  nested-generate-loop) at `0.25`, plus `comb_mux_prob` / `case_mux_prob` /
  `casez_mux_prob` raised to `0.35` so the three procedural surfaces have
  candidate gates, and `dynamic_decision_operand_prob` at `1.0` so those gates stay
  procedural. Measured over 20 seeds, a single module carries **all nine
  shapes at once on 20 of 20**. Re-derive the membership rather than trusting
  this list: `python3 scripts/reverify_knob_presets.py` diffs the default
  `--dump-config` against the profile's.

  It is deliberately **not** every knob at `1.0`. The projections are mutually
  exclusive per gate and run in a fixed order, so at `1.0` the first pass
  (`function_emit`) claims every gate the later passes' candidate sets overlap
  and **six of the nine** emit nothing — measured, and the pre-`0032` preset set
  four surfaces to `1.0` and emitted **one**. Under mutual exclusion, probability
  is *priority*, not intensity. `0.25` is calibrated to maximise the
  least-represented surface (decision
  [`0032`](docs/decisions/0032-emit-surface-interaction-gate.md)); it was
  **re-derived over nine surfaces at `STRUCTURED-EMISSION-EXPANSION-2.1b.4` and
  stands** — `0.30` scores higher on both criteria but is not separable from it
  (paired `t = +1.85` / `+2.07` over 20 seeds, with 4–5 seeds *worse*), and on the
  nine-surface criterion **no** grid point is separated from `0.30` (`|t| ≤ 2.63`),
  because one surface's candidate pool is **5.8×** smaller than its nearest
  neighbour's. Re-run it with
  `python3 scripts/structured_emission_max_calibration.py --paired 0.30`.

  ```bash
  # 12 modules, each carrying all nine structured surfaces
  anvil --seed 42 --count 12 --profile structured-emission-max --out ./sem
  ```
- `sv2023-upopts` — `--sv-version 2023` + the `union soft` low-bits-slice
  up-opt (Verilator `--language 1800-2023` accepts it; Yosys/Icarus no-op).

**Resolution order** (lowest → highest precedence):
`Config::default()` → `--config <json>` → `--profile <name>` → explicit
CLI flags → `--seed`. So an **explicit flag always overrides the preset**,
and a preset overrides the `--config`/default base. A given
`(seed, profile, explicit overrides)` is byte-stable; **not** passing
`--profile` (and none of the promoted flags) is byte-identical to before.
An unknown profile name errors and lists the valid names, and since
`KNOB-ERGONOMICS-AND-PRESETS.3` **an unknown KNOB key inside `--config`
errors the same way**, naming the offending key and listing every valid one.
Before that it was silently dropped, so a typo ran the *default* value and
exited `0` — an experiment could measure the default and report it as the
knob. A config that is merely *missing* keys still loads (they take their
defaults), so an older `--dump-config` kept beside a pinned release keeps
working.

### Coverage steering (`--steer`)

`--steer <key>=<weight>` (`COVERAGE-STEERED-GENERATION`, decision `0023`) biases
generation toward under-exercised constructs at **construction time** — a
probability **prior**, never a generate-then-filter. ANVIL multiplies the named
roll's probability by `weight` before its single seeded draw; with no `--steer`
(or a neutral `=1.0`) the output is byte-identical to today. `key` is either a
**knob name** (e.g. `flop_prob`, `coefficient_prob`) or one of the nine coarse
**categories** — <!--enum:steer-categories-->`state` / `selectors` / `datapath` / `terminals` / `sharing` /
`hierarchy` / `motifs` / `emission` / `qualifiers`<!--/enum:steer-categories--> — so one entry can emphasise a whole family; `weight` is a
non-negative multiplier (`>1` emphasises, `<1` de-emphasises, `0` suppresses).
The flag is repeatable and layers after `--profile` (explicit wins per key); an
unknown key errors naming the categories, and a negative/non-finite weight is
rejected. The same target is also settable in `--config` JSON under `steering`
(so it rides every MCP call too).

```bash
# Emphasize state (flops) 4x and a datapath knob 3x; halve the selector family.
anvil --seed 42 --steer state=4 --steer coefficient_prob=3 --steer selectors=0.5
```

**Which knobs a steer reaches.** Each registered `KnobId` uses the same
weighted roll and contributes its observed attempts and fires to
`introspection.coverage_readout`. Motif knobs apply to eligible modules, so
`--steer memory_prob=2.0` doubles the selection probability before clamping.
Emission knobs apply to eligible gates or cones, so one module can contribute
many attempts under a category weight such as `--steer emission=0.5`.
Parent-side cone and helper-route flop rolls share the
`hierarchy_parent_flop_prob` key and pool their counts.

Three probability-shaped knobs are deliberately **not** steerable, because they
are not rolls at all: `operand_duplication_rate` and `mux_arm_duplication_rate`
control construction checks, and `library_prob`
is a reserved knob nothing currently reads. Naming one is an error rather than a
silent no-op:

```bash
$ anvil --seed 7 --steer library_prob=2.0
Error: unknown steer key "library_prob"; expected a knob name or a category
       (datapath, emission, hierarchy, motifs, qualifiers, selectors, sharing, state, terminals)
```

> **Fixed in `.3b`, worth knowing if you used steering before `2026-07-30`.**
> Until then `--steer hierarchy=<weight>` — and five of the seven per-knob
> hierarchy steers — were accepted, validated and echoed by `--dump-config`
> while biasing **nothing**: those rolls went through a second, unsteered code
> path. If you tuned a hierarchy corpus in that window, the steering weights had
> no effect on it and the run is worth repeating.

**The measure → derive → re-steer loop.** Steering is most useful as an outer
feedback loop (the feedback lives in your orchestration; each generation pass
stays a pure, reproducible function):

1. **Measure** — read the achieved coverage of a run: `anvil --seed N
   --introspect` exposes a `coverage_readout` (per-knob and per-category fire
   rates + construct histograms), and the MCP `coverage` tool returns the same.
2. **Derive** — turn the readout into a steering target. The library helper
   `introspect::coverage::derive_steering_from_coverage(&readout, &params)` does
   it deterministically (under-hit categories → weight `> 1`); an agent can also
   eyeball the fire rates and pick weights by hand.
3. **Re-steer** — regenerate with that target (`--steer …` or the `steering`
   config block). Byte-stable per `(seed, knobs, steering-config)`, so a finding
   pins to a reproducible target. See `book/src/agent-mcp.md`
   ("Coverage-steered generation").

Every knob documented below as a "config-file" knob is now **also** a
first-class CLI flag — the kebab-case of the field name, listed in the
table above — settable directly or via a preset. Exactly three knobs stay
config-file-only (still `--config`/MCP settable): `library_prob`,
`use_async_reset`, and `max_nodes_per_module`. To confirm that list
yourself, ask `--help` rather than trusting this paragraph (run it from the
repository root — it reads `src/config.rs`):

```bash
# Every knob, minus the ones --help offers as a flag: the config-file-only set.
comm -23 \
  <(sed -n '/^pub struct Config {/,/^}/p' src/config.rs |
      sed -nE 's/^    pub ([a-z_0-9]+):.*/\1/p' | sort -u) \
  <(anvil --help | grep -oE '^ +--[a-z0-9-]+' |
      sed 's/^ *--//; s/-/_/g' | sort -u)
```

Two further fields appear in that difference without being config-file-only —
both *are* CLI-settable, just under a flag that is not the kebab-case of the
field name: `steering` is the repeatable `--steer <key>=<weight>`, and
`child_instances_per_module_by_depth` is the repeatable
`--child-instances-per-depth DEPTH=MIN:MAX`. Subtract those two and the
remainder is the config-file-only set named above.

Set `--sv-version 2023 --soft-union-slice-prob 1.0` to use the 2023
overlay on eligible low-bit slices. You can also set both fields in
a `--config` JSON file.

- `soft_union_slice_prob` (default `0.0`) — per *proper low-bits* slice
  (`a[hi:0]` over a wider source), the probability the emitter renders it
  through an internal IEEE 1800-2023 `union soft` overlay
  (`u.w = src; gate = u.n`) instead of a plain bit-select. It fires only
  when **both** `soft_union_slice_prob > 0.0` **and** `--sv-version 2023`;
  below 2023 a marked slice **down-gates** to the plain `a[hi:0]`.
  Behaviour-preserving (packed-union members are LSB-aligned) and
  genuinely 2023 (heterogeneous-width packed-union members are legal only
  as `union soft`, §7.3.1). `default = 0.0` is byte-identical. Verilator
  accepts it under `--language 1800-2023`; Yosys/Icarus reject the syntax
  and are a recorded no-op. Set it in a `--config` JSON, e.g.
  `{ "seed": 1, "soft_union_slice_prob": 1.0, "sv_version": "2023", … }`.

The richer-structured **emission** surfaces have their own knobs (each now
with a matching `--kebab-case` CLI flag since
`KNOB-ERGONOMICS-AND-PRESETS.2b.1`, or via `--config` JSON):

- `function_emit_prob` (default `0.0`) — the probability, per
  *qualifying* combinational `Gate`, that anvil re-renders it as a
  `function automatic` of its direct operands instead of an inline
  `assign` (decision `0012`, the **first** richer-structured emission
  surface). It is an **emit-time projection** of an already-valid cone —
  the call evaluates to exactly the inline expression, so it is
  behaviour-preserving and adds no new IR truth (the
  `soft_union_slice_prob` / `aggregate_prob` precedent). Selection is
  rules-first at construction time (no generate-then-filter). The first
  cut wraps a single gate over its direct operands; structured selectors
  (`case` / `casez` / `for`-fold) and `Slice` are excluded and still
  emit inline (a full-width `Slice` parameter would trip `-Wall
  UNUSEDSIGNAL`; nothing is retired). Combinational only — a flop `Q` is
  a leaf parameter, never recursed through. `default = 0.0` is
  byte-identical; the emitted-function count is surfaced as
  `num_emitted_combinational_functions` in `--introspect` (schema
  `1.8`). Set it in a `--config` JSON, e.g.
  `{ "seed": 42, "function_emit_prob": 1.0, "flop_prob": 0.0, … }`. The
  surface is proven downstream-clean by `tool_matrix --function-emit-gate`
  (see the matrix section below). Full walk-through:
  `book/src/structured-emission.md`.
- `generate_loop_emit_prob` (default `0.0`) — the probability, per
  *qualifying* `{N{x}}` replication, that anvil re-renders it as a
  single-level `generate for` loop instead of an inline `assign`
  (decision `0013`, the **second** richer-structured emission surface).
  It is an **emit-time projection** of an already-valid replication — the
  unrolled loop is exactly `{N{x}}`, so it is behaviour-preserving and
  adds no new IR truth (the `function_emit_prob` precedent). A replication
  qualifies when it is a `Concat` of `N ≥ 2` operands that are all the
  **same** signal, of any lane width `LW ≥ 1` (⇒ result width `N·LW`): a
  **1-bit lane** renders `<wire>[gi] = x`, a **wider lane** the indexed
  part-select `<wire>[gi*LW +: LW] = x` (the **fourth** surface, decision
  `0015`); both unroll byte-faithfully to `{N{x}}`, nothing retired.
  Mutually exclusive with `function_emit_prob` on a gate; the
  loop increment is the maximally-portable `gi = gi + 1`. Combinational
  only. `default = 0.0` is byte-identical; the emitted-loop count is
  surfaced as `num_emitted_generate_loops` in `--introspect` (schema
  `1.9`). Set it in a `--config` JSON, e.g.
  `{ "seed": 12, "generate_loop_emit_prob": 1.0, "flop_prob": 0.0, … }`.
  The surface is proven downstream-clean by
  `tool_matrix --generate-loop-gate` (see the matrix section below). Full
  walk-through: `book/src/structured-emission.md`.

- `task_emit_prob` (default `0.0`) — the probability, per *qualifying*
  combinational gate (the **same candidate set as `function_emit_prob`**),
  that anvil re-renders it as a combinational `task automatic` called from
  `always_comb` instead of an inline `assign` (decision `0014`, the
  **third** richer-structured emission surface). It is the
  `function_emit_prob` single-gate projection expressed as a *procedural*
  `task` (an `output` arg written from `always_comb` into a `<wire>__tv`
  var, with a passthrough `assign` driving the gate's net) rather than a
  value-returning `function` — an **emit-time projection** of an
  already-valid gate, so it is behaviour-preserving and adds no new IR
  truth. Structured selectors and `Slice` are excluded (the
  `function_emit_prob` reasons, nothing retired); the emit-projections
  are mutually exclusive on a gate (the task pass runs after `function_emit`
  and `generate_loop`; the projections added since run after it). Combinational
  only. `default = 0.0` is byte-identical; the emitted-task count is
  surfaced as `num_emitted_combinational_tasks` in `--introspect` (schema
  `1.10`). Set it in a `--config` JSON, e.g.
  `{ "seed": 1, "task_emit_prob": 1.0, "flop_prob": 0.0, … }`. The surface
  is proven downstream-clean by `tool_matrix --task-emit-gate` (see the
  matrix section below). Full walk-through:
  `book/src/structured-emission.md`.

- `cone_function_emit_prob` (the `--cone-function-emit-prob` CLI flag since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`, or `--config` JSON, like
  `function_emit_prob` / `generate_loop_emit_prob` / `task_emit_prob`;
  decision `0016`) is the **fifth richer-structured emission surface**, a
  **deepening of the single-gate `function_emit_prob` surface** from one gate
  to a whole combinational **cone**. Per qualifying cone (a root gate plus the
  interior gates feeding it, the root having `>= 1` absorbable interior), it is
  the probability the emitter re-renders the whole cone as one `function
  automatic` over the cone's boundary leaves — one function-local per absorbed
  interior gate in topological order, constants folded inline, returning the
  root — instead of the inline per-gate `assign` chain. An interior gate is
  absorbed only when it is **used exactly once** in the module (so suppressing
  its module wire + inline assign is safe); a multi-use gate stays a boundary
  parameter. It is an **emit-time projection** (behaviour-preserving, no new IR
  truth) with its **own** knob, so the shipped single-gate surface stays
  byte-identical. The emit-projections are mutually exclusive on a gate
  (the cone pass runs after all four; the projections added since run after
  it). Combinational only. `default = 0.0` is
  byte-identical; the emitted-cone-function count is surfaced as
  `num_emitted_cone_functions` in `--introspect` (schema `1.11`). Set it in a
  `--config` JSON, e.g.
  `{ "seed": 4, "cone_function_emit_prob": 1.0, "flop_prob": 0.0, … }`. The
  surface is proven downstream-clean by `tool_matrix --cone-function-gate` (see
  the matrix section below). Full walk-through:
  `book/src/structured-emission.md`.
- `multi_output_task_emit_prob` (the `--multi-output-task-emit-prob` CLI flag, or
  `--config` JSON, like `task_emit_prob` / `cone_function_emit_prob`; decision
  `0025`) is the **sixth richer-structured emission surface**, a **generalization
  of the single-gate `task_emit_prob` surface** from one `output` to several. Per
  ungrouped qualifying gate (the same candidate set as `task_emit_prob`), it is the
  probability the emitter makes it the leader of a **co-supported group** (`k >= 2`,
  up to 8 members) — greedily admitting each further qualifying gate that **shares a
  non-constant operand** with some current member and is **fan-in-independent** of
  every member — and co-emits the whole group as one multi-output `task automatic`
  with a **deduplicated** input list — a shared operand becomes one input formal
  feeding multiple outputs (the "co-supported sink") — called once from
  `always_comb` into per-member `<wire>__mtv` vars, each member's net driven by a
  passthrough `assign`. It is an **emit-time projection** (behaviour-preserving, no
  new IR truth) with its **own** knob, so the shipped single-gate surface stays
  byte-identical. The fan-in-independence rule is the soundness condition
  (co-emitting a fan-in-dependent member would close a combinational cycle through
  the shared `always_comb`; each new member is checked against every member, so the
  group is cycle-free at any size); members keep their module wires (co-equal
  roots). The group grows greedily from the leader up to the 8-member cap (the first
  cut shipped a pair; `k > 2` is now delivered). The emit-projections are
  mutually exclusive on a gate
  (this pass runs after the single-gate `task`, before the cone `function`).
  Combinational only. `default = 0.0` is byte-identical; the emitted count is
  surfaced as `num_emitted_multi_output_tasks` in `--introspect` (schema `1.14`).
  Set it in a `--config` JSON, e.g.
  `{ "seed": 3, "multi_output_task_emit_prob": 1.0, "flop_prob": 0.0, … }`. The
  surface is proven downstream-clean by `tool_matrix --multi-output-task-gate` (see
  the matrix section below). Full walk-through:
  `book/src/structured-emission.md`.

- `mux_if_emit_prob` (the `--mux-if-emit-prob` CLI flag, or `--config` JSON, like
  `task_emit_prob` / `cone_function_emit_prob`; decision `0027`) is the **seventh
  richer-structured emission surface** and the lane's **first procedural-conditional**
  shape. Per qualifying 2:1 `Mux` gate (a `GateOp::Mux` with a one-bit selector, not
  already marked by one of the six sibling projections), it is the probability the
  emitter re-expresses its continuous-assign ternary
  `assign <wire> = (sel) ? (a) : (b);` as a procedural `always_comb` `if`/`else`
  block writing a per-gate `<wire>__cv` output var
  (`always_comb begin if (sel) <wire>__cv = a; else <wire>__cv = (sel) ? (a) : (b); end`).
  The `else` branch selects `b` for `0` and preserves the ternary's bit merge for
  `X` or `Z`. A passthrough `assign` drives the mux wire from the variable.
  A mux with a literal selector and two literal arms stays a continuous assignment.
  It is the single-gate `task` surface's
  output-var + passthrough mechanism, but a bare `always_comb` `if`/`else` rather than
  a `task` call — a genuinely new procedural shape. An **emit-time projection**
  (behaviour-preserving, no new IR truth) with its **own** knob, so the shipped
  surfaces stay byte-identical. The emit-projections are mutually exclusive on a
  gate (this pass runs **after** `cone_function`, so it only excludes gates a
  projection before it marked; the three after it exclude its own).
  Combinational only; the net stays a net (only its drive changes). `default = 0.0` is
  byte-identical; the emitted count is surfaced as `num_emitted_mux_if_blocks` in
  `--introspect` (schema `1.15`). Set it via `--mux-if-emit-prob` or a `--config`
  JSON. The surface is proven downstream-clean by `tool_matrix --mux-if-gate` (see the
  matrix section below). Full walk-through: `book/src/structured-emission.md`.
- `case_mux_if_emit_prob` (the `--case-mux-if-emit-prob` CLI flag, or `--config` JSON,
  like `mux_if_emit_prob`; decision `0028`) is the **eighth richer-structured emission
  surface** and the lane's **first N-way procedural priority chain**. Per qualifying
  dynamic-selector `CaseMux` gate (a `GateOp::CaseMux` whose selector is not a constant,
  with `>= 1` arm, not already marked by one of the seven sibling projections), it is the
  probability the emitter re-expresses its parallel `always_comb case (sel) … default`
  body as an `if`/`else if` priority chain over the same operand refs
  (`if (sel == SW'd0) g = arm_0; else if (sel == SW'd1) g = arm_1; … else g = W'h0;`). It
  is the single-`Mux` `mux_if` parallel, but **simpler** — a `CaseMux` is already an
  `always_comb`-written `logic` var, so it needs **no** `<wire>__cv` output var +
  passthrough; only the block body swaps `case…endcase` → `if…else if`. An **emit-time
  projection** (behaviour-preserving by construction — distinct `case` labels ⇒ priority
  == parallel; the trailing `else` covers the `default`) with its **own** knob, so the
  shipped surfaces stay byte-identical. Constant-selector `CaseMux` (statically collapsed)
  and `CasezMux` (masked wildcards — the follow-up) are excluded. The
  emit-projections are mutually exclusive on a gate (this pass runs **after**
  `mux_if`; `casez_mux_if` and `nested_generate_loop` run after it).
  Combinational only. `default = 0.0` is byte-identical; the emitted count is surfaced as
  `num_emitted_case_mux_if_chains` in `--introspect` (schema `1.16`; exact because
  constant-selector `CaseMux` is excluded). Set it via `--case-mux-if-emit-prob` or a
  `--config` JSON. The surface is proven downstream-clean by `tool_matrix
  --case-mux-if-gate` (**metric-keyed** detection — no new identifier token; see the
  matrix section below). Full walk-through: `book/src/structured-emission.md`.
- `casez_mux_if_emit_prob` (`--casez-mux-if-emit-prob`, default `0.0`)
  projects eligible dynamic `CasezMux` gates into two procedural steps.
  A `casez` decoder finds the first matching arm, then an `if` chain
  selects its data. This preserves first-match, X and Z behavior and
  the default value. `num_emitted_casez_mux_if_chains` counts emitted
  chains. `tool_matrix --casez-mux-if-gate` checks their retention and
  tool acceptance. See `book/src/structured-emission.md` for examples.
- `nested_generate_loop_emit_prob` (default `0.0`) — the **tenth** richer-structured emission
  surface (decision `0105`): per *qualifying* `{K{x}}` replication, the probability the emitter
  re-renders it as a **two-level (nested) `generate for`** — a `for` inside a `for`, two `genvar`s,
  and the hierarchical block names `<wire>__ngen[i].<wire>__ngen_inner[j]` — instead of the inline
  `assign`. **Reach for it when you want a nested generate *region***, which is the thing that is
  new downstream: a tool that has ingested a thousand flat generate loops has not necessarily
  ingested a generate scope inside a generate scope.
  **The candidate rule factors the count rather than looking for a nested source.** A replication
  qualifies when it is `generate_loop_emit_prob`'s candidate *and* its count `K` factors as `A·B`
  with `A, B ≥ 2` (the balanced pair: `4 → 2·2`, `12 → 3·4`); a **prime** `K` has no two-level
  rendering and is not a candidate. The body takes the second surface's two forms —
  `<wire>[ngi*B + ngj]` for a 1-bit lane, `<wire>[ngi*(B·LW) + ngj*LW +: LW]` for `LW > 1` — and
  the doubly-unrolled loop tiles `[0, K·LW)` exactly once, so it is behaviour-preserving by
  construction.
  **Both loop knobs can claim a composite replication.** The single-level pass runs first.
  Earlier function and task projections can also claim replications. With default steering and
  both loop probabilities at `1.0`, the single-level pass claims the available replications
  first. **Raise the nested knob on its own** to see two-level loops. Combinational only;
  `param_env` modules are out of scope. `default = 0.0` is byte-identical; the emitted count is
  surfaced as `num_emitted_nested_generate_loops` in `--introspect`, deliberately a
  **separate** key from `num_emitted_generate_loops` because the two passes mark disjoint gates and
  one count could not say which surface fired. Set it via `--nested-generate-loop-emit-prob` or a
  `--config` JSON. Proven downstream-clean by `tool_matrix --nested-generate-loop-gate`
  (**metric-keyed** detection — a nested block contains the same `generate` keyword the
  single-level surface is detected by, so a text predicate would light each surface's fact from the
  other's output). Full walk-through: `book/src/structured-emission.md`.
- `unique_case_prob` and `priority_case_prob` (both default `0.0`) prefix
  direct `case` and `casez` statements. `unique` requires pairwise
  disjoint labels. With multiple `casez` arms, ANVIL also requires a
  selector proven unable to produce Z, since Z can match several labels.
  When a gate receives `unique`, it skips the `priority` roll.
  Inspect retained qualifiers through `num_emitted_unique_cases` and
  `num_emitted_priority_cases`. See `book/src/structured-emission.md`
  for examples and the `tool_matrix --case-qualifier-gate` replay.

The primary data-input draw happens before finalisation. Any data input
or high input bits that survive only as dead surface area are trimmed
before emission, so the emitted module interface matches the live logic
rather than the generator's provisional first draft.

Under `identity_mode=node-id` with effective factorization level
`>= cse`, finalisation also performs a conservative sequential-sharing
pass: if two flops end up with the same emitted state semantics over the
same canonical leaf endpoints, their Qs are unified before reachability
compaction. In the current generated flow this pass runs before opt-in
multi-clock promotion; synchronizer flops added by that promotion are
not re-merged by the pass. The proof key includes the flop clock-domain
tag, so cross-domain state is not unified, and broader coinductive state
equivalence is not claimed beyond exact reset-defined self-hold
(`D == own Q` on both flops with the same width/reset/domain). At
effective level `e-graph`, finalisation also runs a
bounded semantic combinational-sharing pass that can merge
different-shape small-support cones proven equivalent over the same leaf
variables. If the proof shows a helper variable does not affect the
function, that helper endpoint is minimized out; for example,
`a & (b | ~b)` rewires to `a`, while the same shape rooted on `c`
rewires to `c`. The proof is bounded, not a solver: it enumerates at
most 12 endpoint-support bits and skips candidates whose
`assignment_count * cone_node_count` exceeds the current work budget.

Multi-clock CDC has CLI flags (since `KNOB-ERGONOMICS-AND-PRESETS.2b.1`)
or `--config` JSON. Set `--multi-clock-prob > 0.0` (`multi_clock_prob`)
to promote eligible standalone and uninstantiated modules to K=2. Each
stateful child uses its parent's shared clock and binds a reset when its
interface declares one. Set `--cdc-synchronizer-stages N`
(`cdc_synchronizer_stages`) to choose the
number of destination-domain flops in the generated 1-bit synchronizer
chain. The default `N = 2`
is the original 2-flop synchronizer; `N >= 3` exercises the N-flop
primitive. Inspect `num_cdc_synchronizer_chains` and
`max_cdc_synchronizer_stages` in module metrics; the legacy
`num_cdc_2_flop_synchronizers` counts exact 2-stage chains.

Interpretation note: doctrinally, `identity_mode=node-id` means
`NodeId` is the identity of an expression, which implies full
factorization by definition. `factorization_level` is the current
build's approximation/proof-depth dial inside that doctrine, plus a
useful stress/debug axis for matrix sweeps; it does not redefine what
`node-id` means. `relaxed` is the only intentional mode where equivalent
expressions may keep different `NodeId`s.

Treat the adversarial surface as orthogonal axes, not one blended
"randomness" knob: construction strategy (`sequential`, `shuffled`,
`interleaved`, `graph-first` alias), identity mode (`node-id` vs
`relaxed`), factorization level, motif/category weights, and the
probability knobs are independent controls. Efficient downstream stress
comes from exercising that matrix without hidden implementation bias.

## Output layout

```
generated/
├── manifest.json            # seed, knobs, per-module metadata
├── mod_42_0000.sv           # generated modules
├── mod_42_0001.sv
└── ...
```

Hierarchy mode (`--hierarchy-depth 1`) keeps the same file layout but
changes the manifest shape:

```text
generated-hier/
├── manifest.json            # seed, knobs, per-design metadata
├── mod_42_0000.sv           # leaf module
├── mod_42_0001.sv           # leaf module
├── mod_42_0002.sv           # top wrapper
└── ...
```

In that mode, `manifest.json` contains `designs: [...]`, and each
design entry records:
- `index`
- `top`
- `hierarchy`
- `metrics`
- `modules: [{ file, name, metrics }, ...]`

The per-design `metrics` block is the intended trust surface for the
current hierarchy slice. It lets you judge wrapper quality without
opening the emitted `.sv`, including:

- library size vs instantiated child count
- unique-instantiated-module count and unused-library count
- reuse ratio / library-coverage ratio
- top interface shape (`top_inputs`, `top_data_inputs`,
  `top_clock_inputs`, `top_reset_inputs`, `top_outputs`)
- direct-pass-through vs parent-composed top outputs
  (`top_direct_instance_output_drives`,
  `top_parent_composed_outputs`)
- whether top outputs actually depend on child outputs
  (`top_outputs_reaching_instance_outputs`,
  `top_outputs_without_instance_outputs`,
  `top_instance_output_dependency_fraction`)
- average / maximum child-output support per top output
  (`avg_instance_output_support_per_top_output`,
  `max_instance_output_support_per_top_output`)
- parent-cone helper-instance support for parent outputs
  (`top_outputs_reaching_parent_cone_instances`,
  `hierarchy_outputs_reaching_parent_cone_instances`,
  `top_outputs_reaching_parent_cone_instances_through_parent_flops`,
  `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops`,
  `top_parent_cone_instance_output_fraction`,
  `hierarchy_parent_cone_instance_output_fraction`,
  `top_parent_cone_instance_flop_output_fraction`,
  `hierarchy_parent_cone_instance_flop_output_fraction`)
- parent-cone helper-instance counts and budget realization
  (`top_parent_cone_instances`, `hierarchy_parent_cone_instances`,
  `max_parent_cone_instances_per_internal_module`)
- child-input provenance
  (`child_input_bindings_from_parent_ports`,
  `child_input_bindings_from_instance_outputs`,
  `child_input_bindings_from_mixed_support`,
  `child_input_bindings_from_constants`,
  `child_input_bindings_from_parent_composed_logic`,
  `child_input_bindings_from_parent_flops`,
  `child_input_bindings_from_registered_instance_outputs`,
  `child_input_bindings_from_registered_parent_composed_logic`,
  `child_input_bindings_from_registered_mixed_support`,
  `child_input_bindings_from_registered_multistage_parent_composed_logic`,
  `child_input_bindings_from_registered_multistage_mixed_support`,
  `child_input_bindings_from_registered_multistage_instance_outputs`,
  `child_input_bindings_from_registered_multistage_parent_cone_instances`,
  `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`,
  `child_input_bindings_from_registered_parent_cone_instances`,
  `top_child_input_bindings_from_registered_parent_cone_instances`,
  `child_input_bindings_from_registered_parent_cone_instance_mixed_support`,
  `top_child_input_bindings_from_registered_parent_cone_instance_mixed_support`,
  `child_input_bindings_from_parent_cone_instance_mixed_support`,
  `top_child_input_bindings_from_parent_cone_instance_mixed_support`,
  `child_input_bindings_from_parent_cone_instances_through_parent_flops`,
  `child_input_bindings_from_parent_cone_instance_flop_mixed_support`,
  `top_child_input_bindings_from_parent_cone_instance_flop_mixed_support`,
  `child_input_bindings_from_parent_cone_instances`)
- hierarchy- and top-level sibling-routing fractions
  (`instance_output_child_input_binding_fraction`,
  `top_instance_output_child_input_binding_fraction`)
- hierarchy- and top-level parent-composed child-input fractions
  (`parent_composed_child_input_binding_fraction`,
  `top_parent_composed_child_input_binding_fraction`)
- hierarchy- and top-level parent-cone helper child-input fractions
  (`parent_cone_instance_child_input_binding_fraction`,
  `top_parent_cone_instance_child_input_binding_fraction`)
- hierarchy- and top-level parent-cone helper mixed-support child-input
  fractions
  (`parent_cone_instance_mixed_support_child_input_binding_fraction`,
  `top_parent_cone_instance_mixed_support_child_input_binding_fraction`)
- hierarchy- and top-level parent-composed helper-through-state
  child-input fractions
  (`parent_cone_instance_flop_child_input_binding_fraction`,
  `top_parent_cone_instance_flop_child_input_binding_fraction`)
- hierarchy- and top-level parent-composed helper-through-state
  mixed-support child-input fractions
  (`parent_cone_instance_flop_mixed_support_child_input_binding_fraction`,
  `top_parent_cone_instance_flop_mixed_support_child_input_binding_fraction`)
- hierarchy- and top-level parent-flop child-input fractions
  (`parent_flop_child_input_binding_fraction`,
  `top_parent_flop_child_input_binding_fraction`)
- hierarchy- and top-level registered sibling-route fractions
  (`registered_instance_output_child_input_binding_fraction`,
  `top_registered_instance_output_child_input_binding_fraction`)
- hierarchy- and top-level multi-stage registered sibling-route
  fractions
  (`registered_multistage_instance_output_child_input_binding_fraction`,
  `top_registered_multistage_instance_output_child_input_binding_fraction`)
- hierarchy- and top-level multi-stage registered mixed-support route
  fractions
  (`registered_multistage_mixed_support_child_input_binding_fraction`,
  `top_registered_multistage_mixed_support_child_input_binding_fraction`)
- hierarchy- and top-level multi-stage registered helper-sourced route
  fractions
  (`registered_multistage_parent_cone_instance_child_input_binding_fraction`,
  `top_registered_multistage_parent_cone_instance_child_input_binding_fraction`)
- hierarchy- and top-level multi-stage registered parent-composed
  helper-sourced route fractions
  (`registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`,
  `top_registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`)
- hierarchy- and top-level registered parent-composed route fractions
  (`registered_parent_composed_child_input_binding_fraction`,
  `top_registered_parent_composed_child_input_binding_fraction`)
- hierarchy- and top-level registered helper-sourced route fractions
  (`registered_parent_cone_instance_child_input_binding_fraction`,
  `top_registered_parent_cone_instance_child_input_binding_fraction`)
- hierarchy- and top-level registered helper mixed-support route
  fractions
  (`registered_parent_cone_instance_mixed_support_child_input_binding_fraction`,
  `top_registered_parent_cone_instance_mixed_support_child_input_binding_fraction`)
- hierarchy- and top-level parent-output helper mixed-support counts
  and fractions
  (`hierarchy_outputs_reaching_parent_cone_instance_mixed_support`,
  `top_outputs_reaching_parent_cone_instance_mixed_support`,
  `hierarchy_parent_cone_instance_mixed_support_output_fraction`,
  `top_parent_cone_instance_mixed_support_output_fraction`)
- local parent-state counts
  (`hierarchy_parent_local_flops`,
  `internal_module_occurrences_with_local_flops`,
  `top_local_flops`)
- control fanout to child instances
- weighted child interface / node / flop load
- per-definition instantiation histogram

The current Phase 4 slice now has two planning lanes:
- **legacy exact wrapper lane:** `hierarchy_depth = 1`,
  `num_leaf_modules`, `num_child_instances`
- **bounded recursive lane:** `min_hierarchy_depth..=max_hierarchy_depth`
  plus `min_child_instances_per_module..=max_child_instances_per_module`
  with optional repeated `child_instances_per_depth` overrides keyed by
  parent depth (`0` = top, `1` = its direct children, ...)
- both hierarchy lanes now also expose
  `hierarchy_child_source_mode = library | on-demand`
- `library` keeps the reusable child-definition pool live
- the current `on-demand` slice synthesizes children against
  parent-planned exact data-interface profiles, one profiled child
  definition per planned instance slot
- `hierarchy_sibling_route_prob` controls whether later child data
  inputs may bind from earlier sibling instance outputs; when
  `hierarchy_parent_cone_instance_prob` also fires, this direct
  unregistered route can allocate a helper child and bind from its
  output. The route stays combinational
- `hierarchy_registered_sibling_route_prob` controls whether later
  child data inputs bind through local parent flops; default `0.0`
  keeps this registered child-to-child axis opt-in. The first route
  uses an earlier sibling output as the D source; later routes may also
  use earlier parent-local Qs as D sources, creating multi-stage
  registered child-to-child chains without parent-composed logic. When
  `hierarchy_parent_cone_instance_prob`
  also fires, the direct registered route can use a helper instance
  output as the parent-flop D source
- `hierarchy_registered_child_input_cone_prob` controls whether later
  child data inputs bind through parent-local combinational logic over
  sibling-output-derived sources and then one local parent flop;
  when `hierarchy_parent_cone_instance_prob` also fires, the registered
  D cone can include a parent-cone helper output; default `0.0` keeps
  this registered parent-composed route opt-in
- `hierarchy_child_input_cone_prob` controls whether child data inputs
  bind through parent-local combinational cones over already-available
  parent sources: parent data inputs, earlier sibling instance outputs,
  and earlier parent-side route gates. When
  `hierarchy_parent_cone_instance_prob` and `hierarchy_parent_flop_prob`
  both fire, the helper output can first be registered into
  parent-local state and then consumed by the parent-composed
  child-input logic. When the helper-backed unregistered cone would
  otherwise lack parent-port support, the generator can add a
  parent-port companion so the same child-input binding proves helper
  and parent-port mixed support, including when the helper support is
  consumed through a parent-local helper Q
- `hierarchy_parent_cone_instance_prob` controls whether
  parent-composed child-input cones, direct sibling routes, direct
  registered sibling routes, registered child-input D cones, or
  parent-output cones may instantiate helper children as internal
  parent-cone sources. Helper outputs may feed child inputs directly,
  feed registered D cones, feed parent outputs, or feed
  parent-composed child-input logic through parent-local helper Qs;
  helper-backed parent-composed child-input bindings can also mix in
  parent-port support without becoming registered routes, including
  when the helper support came through a parent-local helper Q;
  default `0.0` keeps this
  helper-instantiation axis opt-in
- `max_parent_cone_instances_per_module` controls how many helper
  children one hierarchy parent may instantiate; default `1` preserves
  the first helper slice, `0` disables helper allocation even when the
  probability fires, and raised budgets now apply directly to
  parent-output-only helper composition too
- `hierarchy_parent_flop_prob` controls whether parent-side hierarchy
  cones may emit local parent flops; default `0.0` keeps the hierarchy
  parent layer combinational unless this state axis is explicitly
  enabled. When helper placement is active, parent-output helper
  sources may route through those parent-local flops before reaching a
  parent output, and parent-composed child-input helper sources may
  route through those parent-local flops before reaching a later child
  input
- the legacy exact wrapper knobs and bounded recursive range knobs are
  intentionally mutually exclusive planning lanes
- pure comb-only modules do **not** expose `clk` / `rst_n`
- sequential leaves do expose `clk` / `rst_n`
- hierarchy parents keep `clk` / `rst_n` visible iff they carry local
  state or sequential descendants through instantiated children
- top outputs can now be real parent-side cones over child instance
  outputs, combinational by default and optionally stateful when
  `hierarchy_parent_flop_prob` is enabled
- unused child outputs are emitted as explicit unconnected ports
  (`.port()`) rather than fake pass-through wires
- in bounded recursive mode, ANVIL now keeps every leaf depth inside
  the requested `[min:max]` interval and can mix shallow and deep
  branches inside one tree when the interval is open and the structure
  allows it
- `leaf_module_occurrences_by_depth` is now the direct trust metric for
  that mixed-depth shape
- non-leaf modules still pick one child count inside the requested
  child-instance interval, with per-parent-depth overrides taking
  priority where specified
- local parent flops in the composed parent layer are live when
  `hierarchy_parent_flop_prob` is non-zero

## Resource-safe runs on RAM-limited hosts

Large `cargo` builds/tests and `tool_matrix` sweeps can spike memory. On
a RAM-limited host, wrap any heavy job in the repo's watchdog so it is
aborted *before* the danger zone instead of risking an out-of-memory
reboot:

```bash
# Abort the wrapped command if used RAM reaches the threshold (default 88%).
scripts/ram_guard.sh -- cargo test
scripts/ram_guard.sh --threshold 85 -- cargo run --bin tool_matrix -- --out ./tool-matrix

# Long run: keep the full transcript, print a bounded summary, and never
# lose the verdict. Use a repository-relative path (.cache/ is gitignored).
scripts/ram_guard.sh --threshold 90 --log .cache/run.log --tail 40 -- cargo test
```

The guard exits `99` if it had to stop the job, otherwise it propagates
the wrapped command's own status.

**Its last line is always `ram_guard: EXIT <n>`, and that is deliberate.**
A pipeline's exit status is the *last* stage's, so `cargo test | tail -25`
reports `tail`'s status — `0`, always — and a failing run reads as a pass
while the evidence is truncated. Printing the real status as *content*
means the verdict survives the very pipe that destroys the exit code, since
`tail` keeps the end of a stream. `--log` removes the reason to pipe at all.
This repository additionally blocks the mistake outright: see
`scripts/hooks/block_status_destroying_pipe.sh`, wired as a `PreToolUse`
hook.

Complementary tactics: cap build
parallelism (`cargo test -j 2 -- --test-threads=2`), prefer focused test
targets over the whole suite, and chunk big sweeps with a smaller
`--modules-per-scenario` plus `--resume` (the matrix writes per-item
checkpoints). See `docs/decisions/0003-resource-safe-validation.md`.

### `anvil`'s own internal memory governor (opt-in)

The opt-in governor checks memory before starting each DUT module or
hierarchical DUT design in a directory-output run (`--out`), including the
first. Both thresholds default to `0`, which turns off sampling.

```bash
# Stop at a checkpoint if this process's resident set has reached 8 GiB.
anvil --seed 42 --count 100000 --out ./gen --max-rss-mb 8192

# Stop at a checkpoint if host used RAM has reached 90% (macOS memory_pressure /
# Linux /proc/meminfo, same reads as ram_guard.sh).
anvil --seed 42 --count 100000 --out ./gen --ram-abort-pct 90
```

If a sampled threshold is reached, ANVIL finishes writing `manifest.json`
with the completed units, keeps their RTL on disk, and exits **99** with the
reason, seed, and effective knobs. A stop before the first unit leaves the
`modules` or `designs` array empty. A manifest write or flush failure reports
the I/O error.

Use the config-only `max_nodes_per_module` setting to steer individual
module construction with a soft node budget. For a job that may use
substantial memory within a single module or design,
`scripts/ram_guard.sh` polls host memory while the job runs.

## Tool matrix sweeps

For a broader repo-owned downstream-validation sweep, use the dedicated
matrix harness:

```bash
cargo run --bin tool_matrix -- --out ./tool-matrix
```

To continue an interrupted sweep on the same output tree:

```bash
cargo run --bin tool_matrix -- --out ./tool-matrix --resume
```

What it does:

- builds a curated scenario matrix over construction strategy,
  identity mode, factorization level, and two stress profiles
  (share-heavy comb-only, motif-heavy sequential);
- generates a per-scenario corpus under `./tool-matrix/<scenario>/`;
- runs Verilator and Yosys as validation tools on every generated
  artifact, with an opt-in Icarus compile/elaboration column;
- writes `./tool-matrix/tool_matrix_report.json` with per-artifact tool
  results, aggregated metrics, and coverage facts; and
- exits non-zero if either validation tool fails on any generated
  artifact.

`tool_summary.acceptance` gives completed, incomplete and skipped counts
by tool and synthesis plan. [Matrix recipe](book/src/recipes.md#i-want-an-executable-verilatoryosysicarus-axis-matrix)

MCP clients can use `matrix_plan` to preview ordered scenarios, their
seeds, and the effective unit count. [API parameters and examples](book/src/api-tools.md#matrix_plan)

### Options

Each option declared by the clap `Cli` in `src/matrix_plan.rs` heads
one bullet. clap supplies its built-in options separately. The parity
check (`ENUMERATION-PARITY` pair 6) compares bullet headings against the
declared options. This catches a missing entry even when other entries
refer to the same flag. Decision `0033` keeps the registry authoritative
for the option count.

**`tool_matrix` is a separate command with a separate namespace** from `anvil`
and from `anvil hunt`, so a spelling shared across them is a *different* option.
`tool_matrix --divergence` is this harness's per-unit acceptance-divergence
column over the tools the matrix already ran; `anvil hunt --divergence` is a
hunt detection axis, documented in its own section below. `tool_matrix --out` is
a corpus directory, not `anvil --out`. Measuring one command's documentation
against another command's registry is what produced two wrong numbers in this
document's own audit history, so the boundary is stated rather than assumed.<!--enum:tool-matrix-options-->

- `--out DIR` to choose the output tree. Each scenario gets its own
  subdirectory under it and the report is written to
  `DIR/tool_matrix_report.json`. It is **required** for every run that
  generates anything — the only invocation that omits it is
  `--list-scenarios`, which prints the matrix and exits.
- `--base-seed N` (default `0`) shifts the selected scenarios by a common
  seed offset. Runs with the same base seed, binary and plan produce the same
  corpus. Seed ranges can overlap across nearby bases. The planner rejects a
  base that would put a scenario seed beyond the unsigned 64-bit range.
- `--resume` to continue an interrupted tree in place, reusing the per-module
  checkpoints already in `--out`. See the resume semantics at the end of this
  section for exactly when a saved result is reused.
- `--list-scenarios` to print the built-in matrix without running it.
- `--modules-per-scenario N` sets the requested units per scenario. The
  chosen gate can raise this count. The planner checks that the total fits
  the platform's supported count.
- `--phase1-gate` to auto-enable coverage-gap failure and raise the
  run to at least 1000 generated modules total.
- `--phase2-share-gate` to run the repo-owned representative
  `share_prob` sweep (`0.0`, `0.3`, `0.9`) and fail when the sharing
  gate's coverage or normalized share summary is incomplete.
- `--phase3-structured-gate` to run the repo-owned structured-surface
  closure matrix and fail unless the report proves the landed Phase 3
  surfaces (`case`, `casez`, `for`-fold, priority encoder, mux
  encodings, selectable `Slice` / `Concat`, variable shift).
- `--phase4-hierarchy-gate` to run the repo-owned hierarchy matrix and
  fail unless the report proves multifile hierarchy designs, correct
  top-module tool invocation, real child instances, real
  instance-output nodes, representative wrapper profiles
  (`num_leaf_modules ∈ {2, 4}`, exact / reuse / under-instantiation),
  representative recursive profiles (depth `2`, child-instance ranges
  `[2:3]` and `[1:3]`), the per-depth override profile
  `0=4:4,1=2:2`, explicit child-sourcing modes
  `library` and `on-demand`, real sibling-routed and registered
  sibling-routed child-input bindings, multi-stage registered sibling
  routing at the top parent and below it without helpers, real
  registered parent-composed child-input bindings, helper-sourced
  child-input bindings, helper-sourced parent outputs, registered
  parent-composed helper-sourced child-input D cones, direct sibling
  helper routes, direct registered sibling helper routes, budgeted
  helper allocation, stateful helper child-input mixed-support routing,
  and real parent-side
  composition above instance outputs.
- `--signoff-knob-sweep-gate` runs four scenarios per construction strategy.
  The combined report requires all three strategies and coverage of
  repeated add or multiply operands, equal mux arms, packed arrays, and
  memory and FSM modules in the same design. Inspect `scenarios[].coverage`
  for the result of each recipe. Run with Verilator and `--yosys-mode both`
  to check all three downstream verdicts. The gate accepts the ordinary
  tool-selection flags, so read `tool_summary.acceptance` for completed
  and skipped checks.
- `--flop-forms-gate` checks reset, clock edge and enable forms.
- `--signed-operators-gate` checks all signed operators per strategy.
- `--guarded-arithmetic-gate` checks all guarded forms per strategy.
- `--extended-logic-gate` checks eight forms per strategy.
- `--data-types-gate` checks declarations.
- `--system-functions-gate` checks function calls.
- `--preprocessor-gate` checks directives, includes, macros, and attributes.
- `--parameter-package-gate` checks width parameters, unbased selectors, and package constants.
- `--if-qualifiers-gate` checks qualified chains with Verilator and Yosys, and the plain control with Icarus.
- `--memory-forms-gate` checks memory forms and inferred ports per strategy.
- `--instance-arrays-gate` checks clocked, recursive and specialized arrays.
- `--gate-primitives-gate` checks scalar and vector primitives.
- `--no-port-modules-gate` checks portless children and controls.
- `--defparam-gate` checks scalar overrides and array grouping.
- `--hierarchy-syntax-gate` checks DUT syntax and grouped source files.
- `--sv-version-gate` to run the repo-owned per-version acceptance
  matrix (`SV-VERSION-TARGETING.2b.2b`) and fail unless every targeted
  IEEE 1800 standard's corpus is **accepted in the matching tool
  standard mode**. It sweeps the three targets (2012 / 2017 / 2023) over
  a focused corpus — a combinational e-graph leaf, a sequential motif
  leaf, and a recursive depth-2 hierarchy design per version — and runs
  Verilator in the matching `--language 1800-20xx` standard mode (via
  the `.2b.2a` selector) plus Yosys `-sv`. The report requires
  `saw_sv_version_2012_targeted_acceptance`,
  `saw_sv_version_2017_targeted_acceptance`,
  `saw_sv_version_2023_targeted_acceptance`, and the umbrella
  `saw_sv_version_targeted_acceptance`. Those nine common-floor scenarios
  emit byte-identical SV across the three targets, so their value is the
  per-version downstream acceptance axis, not output divergence. The gate
  also runs a tenth **up-opt scenario** (`SV-VERSION-TARGETING.3b.2b`): a
  slice-heavy 2023-targeted leaf with `soft_union_slice_prob = 1.0` that
  genuinely emits the IEEE 1800-2023 `union soft` overlay and is accepted
  by Verilator `--language 1800-2023`. Yosys/Icarus reject the `union
  soft` syntax, so that scenario runs **Verilator-only** (Yosys/Icarus
  recorded no-op) and the report requires the dedicated
  `saw_sv_version_2023_soft_union_upopt` fact. Other gates own
  construction-strategy / motif breadth, so this gate uses the
  `Interleaved` strategy only. Banked clean at
  `anvil-sv-version-gate-upopt-r1` (10 scenarios / 20 units /
  `coverage_gaps = []` / Verilator 20/0 / Yosys 18/0 both modes).
- `--function-emit-gate` to run the repo-owned combinational `function
  automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.2b.2b`) and fail
  unless the report proves the first richer-structured emission surface
  (decision `0012`) fires **by construction** and is downstream-accepted.
  It forces `function_emit_prob = 1.0` over a comb-only single-module DUT
  across all three construction strategies, so every qualifying
  combinational gate is projected to a behaviour-preserving `function
  automatic` over its direct operands, and requires the
  `saw_combinational_function_emit` fact (a genuinely-emitted function,
  detected from the emitted SV text, accepted by Verilator **and** Yosys).
  Unlike the `union soft` up-opt, a synthesizable function is accepted by
  every tool, so the gate runs the full Verilator + both Yosys modes (+
  Icarus when `--iverilog-compile` is set) plan. Banked clean at
  `anvil-function-emit-gate-r1` (3 scenarios / 12 modules / 608
  emitted functions / `coverage_gaps = []` / Verilator 12/0 / Yosys 12/0
  both modes / Icarus compile 12/0).
- `--generate-loop-gate` to run the repo-owned `generate for` loop emit
  gate (`STRUCTURED-EMISSION-EXPANSION.4b.2b`) and fail unless the report
  proves the second richer-structured emission surface (decision `0013`)
  fires **by construction** and is downstream-accepted. It forces
  `generate_loop_emit_prob = 1.0` over a comb-only single-module DUT across
  all three construction strategies, so every qualifying `{N{x}}`
  1-bit-lane replication (the common one-hot `{W{sel}}` mux-mask idiom) is
  projected to a behaviour-preserving single-level `generate for` loop, and
  requires the `saw_generate_loop_emit` fact (a genuinely-emitted loop,
  detected from the emitted SV text, accepted by Verilator **and** Yosys).
  Like a function (and unlike the `union soft` up-opt), a `generate for` is
  universally synthesizable, so the gate runs the full Verilator + both
  Yosys modes (+ Icarus when `--iverilog-compile` is set) plan. Banked clean
  at `anvil-generate-loop-gate-r1` (3 scenarios / 12 modules / 8
  emitting a loop / `coverage_gaps = []` / Verilator 12/0 / Yosys 12/0 both
  modes / Icarus compile 12/0).
- `--task-emit-gate` to run the repo-owned combinational `task automatic`
  emit gate (`STRUCTURED-EMISSION-EXPANSION.6b.2b`) and fail unless the report
  proves the third richer-structured emission surface (decision `0014`) fires
  **by construction** and is downstream-accepted. It forces
  `task_emit_prob = 1.0` over a comb-only single-module DUT across all three
  construction strategies, so every qualifying combinational gate is projected
  to a behaviour-preserving `task automatic` over its direct operands (called
  from `always_comb` into a `<wire>__tv` output var), and requires the
  `saw_combinational_task_emit` fact (a genuinely-emitted task, detected from
  the emitted SV text, accepted by Verilator **and** Yosys). Like a function
  (and unlike the `union soft` up-opt), a combinational `task` is universally
  synthesizable, so the gate runs the full Verilator + both Yosys modes (+
  Icarus when `--iverilog-compile` is set) plan. Banked clean at
  `anvil-task-emit-gate-r1` (3 scenarios / 12 modules / 12 emitting a
  task / `coverage_gaps = []` / Verilator 12/0 / Yosys 12/0 both modes /
  Icarus compile 12/0).
- `--cone-function-gate` to run the repo-owned multi-gate-cone `function
  automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.10b.2`) and fail unless
  the report proves the fifth richer-structured emission surface (decision
  `0016`) fires **by construction** and is downstream-accepted. It forces
  `cone_function_emit_prob = 1.0` over a comb-only single-module DUT across all
  three construction strategies, so every qualifying combinational cone (a root
  gate plus its single-use interior gates) is projected to one
  behaviour-preserving `function automatic` over the cone's boundary leaves,
  and requires the `saw_cone_function_emit` fact (a genuinely-emitted cone
  function, detected from the emitted SV text's `<root>__cf(` token, accepted
  by Verilator **and** Yosys). Separate from `--function-emit-gate` (the
  single-gate surface). Like a single-gate function, a cone function is
  universally synthesizable, so the gate runs the full Verilator + both Yosys
  modes (+ Icarus when `--iverilog-compile` is set) plan. Banked clean at
  `anvil-cone-function-gate-r1` (3 scenarios / 12 modules / 12 emitting a
  cone function / 148 cone functions / `coverage_gaps = []` / Verilator 12/0 /
  Yosys 12/0 both modes / Icarus compile 12/0).
- `--multi-output-task-gate` to run the repo-owned multi-output combinational
  `task automatic` emit gate (`STRUCTURED-EMISSION-EXPANSION.12b.2b`) and fail
  unless the report proves the sixth richer-structured emission surface (decision
  `0025`) fires **by construction** and is downstream-accepted. It forces
  `multi_output_task_emit_prob = 1.0` over a comb-only single-module DUT across all
  three construction strategies, so every qualifying co-supported,
  fan-in-independent gate pair is co-emitted as one multi-output `task automatic`
  with deduplicated input formals, and requires the `saw_multi_output_task_emit`
  fact (a genuinely-emitted multi-output task, detected from the emitted SV text's
  `<leader>__mt(` token, accepted by Verilator **and** Yosys). Separate from
  `--task-emit-gate` (the single-gate surface). Like a single-gate task, a
  multi-output task is universally synthesizable, so the gate runs the full
  Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is set) plan.
  Banked clean at `anvil-multi-output-task-gate-r1` (3 scenarios / 12 modules
  / 6 emitting a multi-output task / `coverage_gaps = []` / Verilator 12/0 / Yosys
  12/0 both modes / Icarus compile 12/0).
- `--mux-if-gate` to run the repo-owned procedural `always_comb` `if`/`else` emit
  gate (`STRUCTURED-EMISSION-EXPANSION.15b.2`) and fail unless the report proves the
  seventh richer-structured emission surface (the first procedural-conditional one,
  decision `0027`) fires **by construction** and is downstream-accepted. It forces
  `mux_if_emit_prob = 1.0` over a comb-only single-module DUT across all three
  construction strategies (a Mux-biased focus config — `comb_mux_prob = 0.9` +
  `comb_mux_encoding_prob = 1.0`, forcing the encoded chained-ternary path that builds
  plain `GateOp::Mux` gates), so every qualifying 2:1 `Mux` is re-expressed as a
  procedural `if`/`else` block writing a `<wire>__cv` output var, and requires the
  `saw_mux_if_emit` fact (a genuinely-emitted block, detected from the emitted SV
  text's `<wire>__cv` token, accepted by Verilator **and** Yosys). Like a single-gate
  task, a procedural `always_comb if/else` is universally synthesizable, so the gate
  runs the full Verilator + both Yosys modes (+ Icarus when `--iverilog-compile` is
  set) plan. Banked clean at `anvil-mux-if-gate-r1` (3 scenarios / 12 modules /
  12 emitting a block / 215 blocks / `coverage_gaps = []` / Verilator 12/0 / Yosys
  12/0 both modes / Icarus compile 12/0).
- `--case-mux-if-gate` to run the repo-owned procedural `always_comb` `if`/`else if`
  **priority-chain** emit gate (`STRUCTURED-EMISSION-EXPANSION.17b.2b`) and fail unless
  the report proves the eighth richer-structured emission surface (the first N-way
  procedural priority chain, decision `0028`) fires **by construction** and is
  downstream-accepted. It forces `case_mux_if_emit_prob = 1.0` over a comb-only
  single-module DUT across all three construction strategies (a `case_mux_prob`-biased
  focus config — `case_mux_prob = 0.9` with `comb_mux_prob = 0.0`; no encoding-path
  steering is needed because a `CaseMux` selector is a generated dynamic cone), so
  every qualifying dynamic-selector `CaseMux` is re-expressed as an `if`/`else if`
  priority chain over the same operand refs, and requires the `saw_case_mux_if_emit`
  fact. Detection is **metric-keyed** (`num_emitted_case_mux_if_chains > 0`) because
  this surface emits no new identifier token — a marked `CaseMux` is already an
  `always_comb`-written `logic` var, so only its body swaps `case…endcase` →
  `if…else if`. Like a single-gate task, a procedural `always_comb if/else if` chain is
  universally synthesizable, so the gate runs the full Verilator + both Yosys modes
  (+ Icarus when `--iverilog-compile` is set) plan. Banked clean at
  `anvil-case-mux-if-gate-r1` (3 scenarios / 12 modules / 12 emitting a chain / 83
  chains / `coverage_gaps = []` / Verilator 12/0 / Yosys 12/0 both modes / Icarus
  compile 12/0).
- `--casez-mux-if-gate` checks the CasezMux projection across all three
  construction strategies. It requires a retained `num_emitted_casez_mux_if_chains`
  count and runs Verilator, both Yosys plans, and Icarus when requested.
  The decoder preserves native `casez` matching before the data selection chain.
- `--case-qualifier-gate` to run the repo-owned **case-qualifier** gate
  (`CAPABILITY-BREADTH-EXPANSION.4b.2b`, decision `0044`) and fail unless the report proves
  both qualifiers fire **by construction**, are downstream-accepted, and co-occur with the
  chain surfaces they exclude. This is the first gate whose subject is an **assertion**
  rather than a rendering: `unique` / `priority` prefix the `case` / `casez` statement the
  module already emits, so the question is not *"does the tool ingest this shape?"* but
  *"does it accept the claim, and does it say anything about it?"*
  - **13 scenarios**: `{unique, priority}` × `{case_mux-biased, casez_mux-biased}` × three
    construction strategies (12), plus **one co-occurrence scenario** with
    `case_mux_if_emit_prob` / `casez_mux_if_emit_prob` also live at `0.25`. One qualifier per
    scenario, never both — the pass rolls `unique` first and *skips* the `priority` roll on a
    hit, so a both-on scenario would give `priority` a `0/0` rate and light nothing.
  - **The thirteenth scenario exercises the qualifier beside the chains.** The qualifier
    pass annotates eligible direct `case` and `casez` statements. A CasezMux projected to a
    chain uses plain `casez` to compute the ordinal that drives the data selection.
    The `0.25` settings leave eligible gates available for both forms.
  - **Per-qualifier tool plans.** `priority` and the co-occurrence run the full Verilator +
    both Yosys modes (+ Icarus when `--iverilog-compile` is set) plan. `unique` scenarios drop
    **only** the Icarus column, a recorded accepting no-op: `iverilog`/`vvp` exits `0` but
    prints `vvp.tgt sorry: Case unique/unique0 qualities are ignored.` per qualified block.
    This is deliberately *not* the `verilator_only` reduction, which would also drop both
    Yosys modes — and Yosys is this surface's strongest column, since identical synthesized
    cell counts with and without the qualifier are the synthesis-side statement that an
    assertion which holds gives the synthesizer no new freedom.
  - Detection is **metric-keyed** (`num_emitted_unique_cases > 0` /
    `num_emitted_priority_cases > 0`), and requires `saw_unique_case_qualifier`,
    `saw_priority_case_qualifier` and `saw_case_qualifier_beside_if_chain`. Banked clean at
    [`anvil-case-qualifier-gate-r1`](docs/evidence/anvil-case-qualifier-gate-r1.md)
    (13 scenarios / 52 modules / **359** qualified statements — 173 `unique`, 186 `priority` —
    `coverage_gaps = []` / Verilator 52/0 / Yosys 52/0 both modes / Icarus compile 28/0, the
    28 being exactly the non-`unique` modules).
- `--emit-surface-interaction-gate` to run the repo-owned **emit-surface interaction**
  gate (`EMIT-SURFACE-INTERACTION-GATE.3`, decision `0032`) — the only gate that runs
  the structured-emission surfaces **together**. Each gate above sets one
  `*_emit_prob` to `1.0` and leaves the rest at `0.0`, so the annotation passes'
  mutual-exclusion predicates always see an *empty* sibling set; this gate is the first
  to put a real sibling set in front of them. Five scenarios: three comb-only DUTs (one
  per construction strategy) with all **nine** non-version-gated surfaces at the shared
  intermediate probability; one **saturation** scenario at `1.0` (every later pass sees
  a *full* sibling set and must skip); and one Verilator-only IEEE 1800-2023 scenario
  adding the version-gated `soft_union`. Co-occurrence is proven **by projection** —
  a derived `distinct_emit_surfaces` count over the ten projection `emitted_*` booleans
  the report already carries, so there is no new identifier token — gating
  `saw_multi_surface_emit_interaction` (≥ 2 surfaces in one accepted module),
  `saw_all_emit_surfaces_in_one_module` (≥ 9), and
  `saw_all_emit_surfaces_with_version_gated_in_one_module` (≥ 10). Neither gated name
  carries a **count** any more: a number in an identifier goes stale on the next
  surface, and one did. Banked clean with a committed digest
  (`docs/evidence/anvil-emit-surface-interaction-r2.md`): 5 scenarios / 20 modules /
  `coverage_gaps = []` / Verilator 20/0 / Yosys 16/0 both modes / Icarus 16/0 — the
  four `union soft` modules being the recorded Yosys/Icarus no-op. Measured shape:
  **9 surfaces** reached in 2–3 of 4 modules of each universal scenario, **10** in the
  2023 scenario, **exactly 3** under saturation.
- `--slice-read-source-gate` to run the repo-owned **slice read source** gate
  (`UNUSED-BITS-OF-SIGNAL.2b`). It forces `slice_read_source_prob = 1.0` over a comb-only DUT with
  the structured gate bucket raised, across the three construction strategies: 3 scenarios, 4 modules
  each. This knob adds no emitted construct either, so `saw_slice_read_source` reads the knob's fire
  count on a downstream-accepted module. Banked (`docs/evidence/anvil-slice-read-source-gate-r1.md`):
  `coverage_gaps = []`, 12/0 on Verilator, both Yosys modes and Icarus, 35 slices taking a read source
  in 10 of 12 modules. With the knob off, the same gate fails.
- `--decision-operand-gate` to run the repo-owned **dynamic decision operand** gate
  (`UNUSED-BITS-OF-SIGNAL.4a3b2`). It forces `dynamic_decision_operand_prob = 1.0` over comb-only
  DUTs biased to one structured motif at a time (`case_mux`, `casez_mux`, `for_fold`) across the three
  construction strategies: 9 scenarios, 4 modules each. This knob adds no emitted construct, so the
  gate proves an **absence**, and the contract has two halves: a downstream-accepted module must hold a
  structured gate (`saw_structured_gate_with_no_static_fold`), and **any** statically folded gate is a
  coverage gap (`saw_static_fold`). Banked on Verilator 5.050 and Yosys 0.68
  (`docs/evidence/anvil-decision-operand-gate-r3.md`): `coverage_gaps = []`, 36/0 on Verilator, both
  Yosys modes and Icarus. The gate reads fixed seeds. A different `--seed` can in principle land on a
  selector width with no admissible source, which is a real fold and a real red: see
  `skipped_decision_operands` on the `module finalized` trace line.
- `--nested-generate-loop-gate` to run the repo-owned **two-level (nested) `generate for`**
  emit gate (`STRUCTURED-EMISSION-EXPANSION-2.1b.2`) and fail unless the report proves the
  tenth richer-structured emission surface (decision `0105`) fires **by construction** and is
  downstream-accepted. It forces `nested_generate_loop_emit_prob = 1.0` over a comb-only DUT
  across all three construction strategies — leaving `generate_loop_emit_prob` at `0.0`, since
  the two surfaces share one candidate pool and the nested pass runs last — and requires
  `saw_nested_generate_loop_emit`. Detection is **metric-keyed**
  (`num_emitted_nested_generate_loops > 0`), and here that is forced rather than preferred: a
  nested block emits the same `generate` keyword the single-level surface used to be detected
  by, so a text predicate lights each surface's fact from the other's output. Full Verilator +
  both Yosys modes (+ Icarus) plan. Banked clean with a committed digest
  (`docs/evidence/anvil-nested-generate-loop-gate-r1.md`): 3 scenarios / 12 modules / 7
  emitting / **22** nested blocks / `coverage_gaps = []` / Verilator 12/0 / Yosys 12/0 both
  modes / Icarus compile 12/0.
- `--yosys-mode <without-abc|with-abc|both>` to choose the current
  stable `synth -noabc` path, the explicit ABC-enabled
  `abc -script "+strash;dretime;map"` path, or both as separate sub-runs per generated file.
- `--iverilog-compile` to add an Icarus Verilog compile/elaboration
  column. The harness shells `iverilog -g2012` for each emitted module
  or design and records the result under `iverilog_compile` in the
  report. This is warning-clean acceptance evidence only; it does not
  run a testbench or compare traces.
- `--iverilog-bin` to override the `iverilog` executable that
  `--iverilog-compile` shells, as `--verilator-bin` / `--yosys-bin` do for the
  default-on columns.
- `--sv2v` to add an `sv2v`
  SystemVerilog→Verilog-2005 **transpile** acceptance column. A clean
  transpile accepts; a non-zero exit or a warning is a finding. Recorded
  under `sv2v` in each report and tallied as `sv2v pass/fail` in the
  summary line. Like `--iverilog-compile` it is an acceptance gate, not a
  behavioural testbench. The column is omitted when `sv2v` is missing.
  A `union soft` up-opt module skips it alongside Yosys/Icarus.
- `--sv2v-bin` to override the `sv2v` executable that `--sv2v` shells.
- `--slang` to add a `slang`
  SystemVerilog **elaboration** acceptance column. A clean elaboration
  accepts; a non-zero exit or a warning is a finding. Recorded under `slang`
  in each report and tallied as `slang pass/fail` in the summary line.
  `slang` is the first **fact-bearing** adapter — it also dumps a
  `--ast-json` view of the top's ports + child instances (the `extract_facts`
  hook), surfaced in each report under `slang_facts`. Like `--sv2v` it is an
  acceptance gate, not a behavioural
  testbench, and a **friendly no-op** when `slang` is absent (a presence
  probe ⇒ the column records nothing and never fails the run).
- `--slang-bin` to override the `slang` executable that `--slang` shells.
- `--netlist-equiv` compares RTL with its netlist under both plans. Reports
  give the bound under `netlist_equiv`. Proofs assert named resets in step one. Replay
  samples before advancing both clock polarities together. A `counterexample`
  or `error` fails the run. After a timeout, the unflattened plan can prove or
  replay by module. Remaining timeouts get 64 Icarus steps and 180 seconds per
  plan for synthesis, sampling and Verilator confirmation. `simulated_agree`
  covers sampled defined RTL bits. `replay.localization` can name a synthesis
  pass. Requires a checkout and `python3`. See
  [Does synthesis preserve behaviour?](book/src/synthesizability.md#does-synthesis-preserve-behaviour).
- `--netlist-equiv-cycles` / `--netlist-equiv-limit` to set that bound (default 4 cycles, 30 s of solver per question).
- `--netlist-equiv-script` / `--netlist-equiv-python` for another copy of the script, or another interpreter.
- `--fail-on-coverage-gap` to fail when the matrix misses one of the
  intended axes or motif/knob decision sites.
- `--skip-verilator` / `--skip-yosys` when you want to isolate one
  validation tool.
- `--verilator-bin` / `--yosys-bin` to point the two default-on columns at a
  specific executable instead of the `verilator` / `yosys` found on `PATH` —
  the way to run the same matrix against two builds of one tool. `sv2v`,
  `slang` and Icarus have the same override beside their own bullets.
- `--diff-sim` to add an opt-in **cross-simulator semantic-agreement**
  column (`DIFFERENTIAL-SIMULATION`,
  `docs/tasks/DIFFERENTIAL-SIMULATION.md`). It compares sampled behavior
  in Icarus and Verilator. Its RTL bench uses falling edges on `clk_n` and
  `clk_n_*`. It holds `rst_n` and `rst_n_*` low and other named resets high
  before warmup. A per-axis subset
  selector picks the first scenario per major axis (combinational / sequential-flop /
  hierarchy / memory / fsm), capped at K=5, deterministic; the
  chosen names land in the report under `diff_sim_subset` and are
  persisted to `<out>/.diff-sim-subset` for `--resume`. The harness
  runs `iverilog -g2012` and `vvp`, builds the Verilator binary with one
  worker, and compares normalized fixed-width hex traces by position.
  The comparison handles four-state values (`SIGNOFF-AUTOMATION-EXPANSION.3`). Icarus
  prints `x`/`z` for bits Verilator's 2-state `--binary` model cannot
  represent, so a token that is unknown on either side is **masked** rather
  than counted as a disagreement. The comparison starts memories and
  resetless flops at zero because an unknown selector can steer a `case`
  to a defined value. A nonzero masked count records remaining unknowns.
  The masking is reported, not silent: `masked_tokens` and
  `compared_tokens` accompany the verdict. A
  **length** difference remains a genuine finding — the testbench issues the
  same number of `$display` calls to both simulators. It records each
  module's outcome under `diff_sim`
  (`ran`/`success`/`n_samples`/`skip_reason`/`mismatch_excerpt` —
  the excerpt is a retained counterexample per the Phase-7
  doctrine, never a silent pass). The
  `saw_design_with_cross_simulator_agreement` coverage fact fires
  when at least one DUT in the subset achieves byte-equal post-reset
  traces. The column is a **friendly no-op when either simulator is
  absent** (`tools_present()` probe — the matrix still exits clean;
  use `--fail-on-coverage-gap` together with `--diff-sim` if you
  want the fact gated). It runs only AFTER Verilator and Yosys are
  both clean on the module — no point asking simulators to agree on
  output a parse/synth tool already rejected. Trade-off rationale:
  the diff-sim column is opt-in (not a gate-elevation flag) because
  the full matrix is computationally infeasible to gate
  mandatorily; the per-axis subset gives signoff-quality coverage
  without 2h+ CI runtime.
- `--divergence` to add the opt-in **acceptance-divergence** column
  (`ACCEPTANCE-DIVERGENCE-HUNTING.2c.2`, decision `0019`) over the same
  per-axis subset. Unlike `--diff-sim` it spawns **no** extra tool: it is a
  pure projection of the per-unit invocations the matrix already ran, mapping
  each to an accept/warn/reject verdict and classifying any disagreement
  (`accept_reject` / `accept_warn` / `warn_reject`) under `divergence` in the
  report. Because it adds no invocation it also does **not** require the tools
  to be clean first — a divergence is most interesting exactly when one tool
  rejects what another accepts. It lights the **opportunistic**
  `saw_acceptance_divergence` fact and is never a required coverage gate, since
  all-agree is the valid-by-construction steady state. Distinct from the
  identically-spelled `anvil hunt --divergence` documented below, which is a
  hunt detection axis on a different command.<!--/enum:tool-matrix-options-->

### Gate invocations

Every repo-owned gate, as a runnable command. A gate auto-enables
coverage-gap failure, so a clean exit means `coverage_gaps = []` **and**
every enabled tool column passed with no warnings. `--yosys-mode both`
is shown where the gate's banked evidence used it; the axis is
independent and can be added to any of them.

```bash
# Base sweep: all built-in scenarios, Verilator + Yosys, no gating.
cargo run --bin tool_matrix -- --out ./tool-matrix

# Phase closure gates.
cargo run --bin tool_matrix -- --out ./tm-phase1 --phase1-gate
cargo run --bin tool_matrix -- --out ./tm-phase2 --phase2-share-gate      --yosys-mode both
cargo run --bin tool_matrix -- --out ./tm-phase3 --phase3-structured-gate --yosys-mode both
cargo run --bin tool_matrix -- --out ./tm-phase4 --phase4-hierarchy-gate  --yosys-mode both

# Knob-sweep and emission-target gates.
cargo run --bin tool_matrix -- --out ./tm-knobs --signoff-knob-sweep-gate --yosys-mode both
cargo run --bin tool_matrix -- --out ./tm-svver --sv-version-gate

# Structured-emission surface gates — one surface forced to 1.0 each.
cargo run --bin tool_matrix -- --out ./tm-se1 --function-emit-gate
cargo run --bin tool_matrix -- --out ./tm-se2 --generate-loop-gate
cargo run --bin tool_matrix -- --out ./tm-se3 --task-emit-gate
cargo run --bin tool_matrix -- --out ./tm-se5 --cone-function-gate
cargo run --bin tool_matrix -- --out ./tm-se6 --multi-output-task-gate
cargo run --bin tool_matrix -- --out ./tm-se7 --mux-if-gate
cargo run --bin tool_matrix -- --out ./tm-se8 --case-mux-if-gate
cargo run --bin tool_matrix -- --out ./tm-se9 --casez-mux-if-gate
cargo run --bin tool_matrix -- --out ./tm-se10 --nested-generate-loop-gate

# The decision-operand gate — proves an absence, so a fold anywhere is a coverage gap.
cargo run --bin tool_matrix -- --out ./tm-do --decision-operand-gate

# The slice-read-source gate — reads the knob's fire count, since it adds no construct.
cargo run --bin tool_matrix -- --out ./tm-srs --slice-read-source-gate

# The case QUALIFIER gate — an assertion, not a rendering (decision 0044).
cargo run --bin tool_matrix -- --out ./tm-cq --case-qualifier-gate

# The only gate that runs the emission surfaces TOGETHER (decision 0032).
cargo run --bin tool_matrix -- --out ./tm-se-interaction --emit-surface-interaction-gate
```

Any gate can be resumed in place after an interruption, and any of them
can take the optional tool columns:

```bash
cargo run --bin tool_matrix -- --out ./tm-phase1 --phase1-gate --resume
cargo run --bin tool_matrix -- --out ./tool-matrix --yosys-mode both --iverilog-compile
cargo run --bin tool_matrix -- --out ./tool-matrix --sv2v --slang
cargo run --bin tool_matrix -- --out ./tool-matrix --diff-sim
cargo run --bin tool_matrix -- --out ./tm --mux-if-gate --netlist-equiv
```

Current focused smoke status after `SIGNOFF-SURFACE-EXPANSION.3`: the
built-in matrix is clean across Verilator, both repo-owned Yosys modes,
and the opt-in Icarus compile column:
`Verilator 17/0`, `Yosys without-abc 17/0`, `Yosys with-abc 17/0`,
`Icarus compile 17/0`. `tool_matrix` treats warnings as failures, so a
green run means "no errors, no warnings", not merely zero non-zero
exits. Focused evidence:
`anvil-signoff-surface-iverilog-r1/tool_matrix_report.json`.

The completed current-code
`--phase1-gate --yosys-mode both`
report at `anvil-tool-matrix-phase1-real-r21/tool_matrix_report.json`
records:

- `15` scenarios
- `67` modules per scenario
- `1005` total modules
- `coverage_gaps = []`
- `Verilator pass/fail = 1005/0`
- `Yosys without-abc pass/fail = 1005/0`
- `Yosys with-abc pass/fail = 1005/0`

The completed current-code Phase 2 sharing report at
`anvil-tool-matrix-phase2-share-r1/tool_matrix_report.json`
records:

- `18` scenarios
- `12` modules per scenario
- `216` total modules
- `coverage_gaps = []`
- `Verilator pass/fail = 216/0`
- `Yosys without-abc pass/fail = 216/0`
- `Yosys with-abc pass/fail = 216/0`
- normalized share sweep:
  - `share_prob = 0.0`: `shared_node_fraction = 0.4122`
  - `share_prob = 0.3`: `shared_node_fraction = 0.4232`
  - `share_prob = 0.9`: `shared_node_fraction = 0.4386`

The completed current-code Phase 3 structured-surface report at
`anvil-tool-matrix-phase3-structured-r4/tool_matrix_report.json`
records:

- `21` scenarios
- `10` modules per scenario
- `210` total modules
- `coverage_gaps = []`
- `Verilator pass/fail = 210/0`
- `Yosys without-abc pass/fail = 210/0`
- `Yosys with-abc pass/fail = 210/0`

The latest full downstream-clean Phase 4 hierarchy report at
`anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`
records:

- `210` scenarios
- `4` designs per scenario
- `840` total designs
- `artifact_kind = "design"`
- `coverage_gaps = []`
- `Verilator pass/fail = 840/0`
- `Yosys without-abc pass/fail = 840/0`
- `Yosys with-abc pass/fail = 840/0`
- `saw_recursive_multiple_parent_cone_instances_per_parent = true`
- `saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs = true`
- `saw_recursive_multiple_parent_cone_instances_per_parent_through_flops = true`
- `saw_recursive_hierarchy_parent_cone_instance_flop_outputs = true`
- `saw_recursive_hierarchy_parent_cone_instance_outputs = true`
- `saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs = true`
- `saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_multistage_routing = true`
- `saw_recursive_hierarchy_registered_multistage_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_multistage_sibling_routing = true`
- `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing = true`
- `saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs = true`
- `saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs = true`
- `saw_hierarchy_parent_cone_instance_mixed_support_routing = true`
- `saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing = true`
- `saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
- `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
- `saw_hierarchy_registered_sibling_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_sibling_mixed_support_routing = true`
- `saw_hierarchy_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_3_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_3_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_3_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_4_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_4_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_4_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_5_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_5_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_5_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_6_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_6_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_6_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_7_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_7_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_7_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_three_stage_registered_parent_composed_chain = true`
- `saw_recursive_parent_cone_helper_budget_5 = true`
- `saw_recursive_hierarchy_canonical_module_signature_diversity = true`
- `saw_design_with_structurally_duplicate_modules = true`
- `saw_recursive_hierarchy_module_dedup_active = true`

That report is the latest fully banked repo-owned Phase 4
artifact, not only the older wrapper baseline. It covers the broadened
`--num-child-instances` planner, bounded recursive depth `2`,
child-instance profiles `2`, `4`, `2:3`, and `1:3`, the mixed
recursive depth-range profile `2:3`, the per-depth override profile
`0=4:4,1=2:2`, the explicit hierarchy child-sourcing modes `library`
and `on-demand`, exact profiled child-interface synthesis in the
on-demand lane, real mixed shallow/deep leaf realization, real
parent-side composition above instance outputs, real sibling-routed
hierarchy child inputs, parent-composed child-input bindings, explicit
parent-local flop state, registered sibling-routed child-input
bindings, direct registered sibling mixed-support child-input bindings,
recursive non-top direct registered sibling mixed-support child-input
bindings, registered parent-composed child-input bindings, registered
mixed-support child-input bindings, recursive non-top registered
mixed-support child-input bindings, multi-stage registered
parent-composed child-input bindings, recursive non-top multi-stage
registered parent-composed child-input bindings without helper
instances, multi-stage registered sibling-routed child-input bindings,
recursive non-top multi-stage registered sibling-routed child-input
bindings without helper instances,
recursive non-top multi-stage registered mixed-support child-input
bindings without helper instances,
mixed parent-port / child-output
parent outputs, parent-cone helper-instance child-input bindings,
parent-output helper-instance composition, recursive non-top
parent-output helper-instance composition, recursive non-top
parent-output helper mixed-support composition, budgeted helper allocation,
recursive non-top parent-output multi-helper budget evidence,
recursive non-top child-input multi-helper budget evidence,
recursive non-top stateful multi-helper budget evidence,
stateful parent-output helper routing through parent-local flops,
recursive non-top stateful parent-output helper routing through
parent-local flops,
stateful parent-composed helper child-input routing through
parent-local flops,
stateful parent-composed helper child-input mixed-support routing
through parent-local flops,
registered parent-composed helper-sourced child-input D cones,
recursive non-top registered parent-composed helper-sourced child-input
D cones with mixed parent-port support,
multi-stage direct registered sibling helper routing, multi-stage
registered parent-composed helper routing, recursive non-top
multi-stage direct registered sibling helper routing, recursive non-top
multi-stage registered parent-composed helper routing, and
generator-global module-name allocation. It also now banks the direct
sibling helper route, direct registered sibling helper route, direct
registered sibling mixed-support route, recursive non-top direct
registered sibling mixed-support route, and the
recursive exact-depth-2 axes that prove a non-top parent can route
direct sibling child inputs from helper instance outputs and can route
direct registered sibling child-input D paths from helper instance
outputs, can route registered parent-composed child-input D paths from
helper instance outputs, can route parent-composed child inputs from
helper instance outputs through parent-local flops, can mix that
stateful unregistered helper child-input support with parent data-port
support, can source parent
outputs from helper instance outputs below the top parent, can mix those
non-top parent-output helper sources with parent data-port support, can route
parent-output helper sources through parent-local flops below the top
parent, and can chain direct
registered sibling helper routes through helper-sourced parent-local Qs
below the top parent, and can chain registered parent-composed helper
routes through helper-sourced parent-local Qs below the top parent, and
can chain registered parent-composed child-input routes through earlier
parent-local Qs below the top parent without helper instances, and
can chain direct registered sibling-routed child-input routes through
earlier parent-local Qs below the top parent without helper instances, and
can combine mixed parent-port / child-output registered D support with
earlier parent-local Q reuse below the top parent without helper
instances, and
can spend a recursive non-top child-input multi-helper budget, and can
spend a recursive non-top stateful multi-helper parent-output budget
through helper-sourced parent-local Qs. It also carries the accumulated
mixed-support facts for stateful helper-backed parent outputs,
unregistered helper child-input routing, stateful helper-through-flop
child-input routing, direct registered sibling mixed-support routing,
and recursive non-top direct registered sibling mixed-support routing, recursive non-top unregistered parent-composed mixed-support child-input routing without helper instances, recursive non-top parent outputs that mix parent data ports with child outputs without helper instances or parent-local state, and recursive non-top parent outputs that mix parent data ports, child outputs, and parent-local Qs without helper instances. The earlier
coverage-only proofs at
`anvil-tool-matrix-phase4-recursive-direct-helper-r32/tool_matrix_report.json`
and
`anvil-tool-matrix-phase4-recursive-helper-state-r31/tool_matrix_report.json`
are superseded by the full downstream-clean `r87` bank.

The older `r21` full bank remains useful historical evidence for the
pre-parent-output-helper surface. The clean pre-fix `r22` run is kept as
root-cause evidence only: a stale total-design budget produced
`42` scenarios at `3` designs/scenario (`126` total). The live Phase 4
gate now enforces a direct `4` designs/scenario floor. The focused clean
proofs at `anvil-hier-reuse-smoke-r1`,
`anvil-hier-under-smoke-r2`,
`anvil-hier-parent-compose-smoke-r1/manifest.json`,
`anvil-hier-range-smoke-r1/manifest.json`,
`anvil-hier-depth-profile-smoke-r1/manifest.json`, and
`anvil-hier-mixed-depth-smoke-r1/manifest.json` still remain
useful targeted evidence. `anvil-hier-child-input-cone-smoke-r1/manifest.json`
is the focused proof for parent-composed child-input bindings
(`child_input_bindings_from_parent_composed_logic = 13`,
`parent_composed_child_input_binding_fraction = 0.9285714285714286`).
`anvil-hier-parent-state-smoke-r1/manifest.json` is the focused
proof for local parent state
(`hierarchy_parent_local_flops = 8`, `top_local_flops = 8`,
`top_clock_inputs = 1`, `top_reset_inputs = 1`, and
`child_input_bindings_from_parent_flops = 1`).
`anvil-hier-registered-sibling-smoke-r1/manifest.json` is the
focused proof for registered sibling-routed child-input bindings
(`child_input_bindings_from_registered_instance_outputs = 4`,
`registered_instance_output_child_input_binding_fraction = 0.8`,
`hierarchy_parent_local_flops = 3`, `top_clock_inputs = 1`, and
`top_reset_inputs = 1`).
`anvil-hier-registered-child-input-cone-smoke-r2/manifest.json`
is the focused proof for registered parent-composed child-input
bindings
(`child_input_bindings_from_registered_parent_composed_logic = 3`,
`registered_parent_composed_child_input_binding_fraction = 0.75`,
`hierarchy_parent_local_flops = 3`, `top_clock_inputs = 1`, and
`top_reset_inputs = 1`).
`anvil-hier-registered-mixed-child-input-smoke-r1/manifest.json`
is the focused proof for registered mixed-support child-input bindings
(`child_input_bindings_from_registered_mixed_support = 3`,
`registered_mixed_support_child_input_binding_fraction = 0.75`).
`cargo test recursive_hierarchy_registered_mixed_support_routes_below_top`
is the focused proof for recursive non-top registered mixed-support
child-input bindings without helper instances
(`child_input_bindings_from_registered_mixed_support >
top_child_input_bindings_from_registered_mixed_support` and
`child_input_bindings_from_registered_parent_cone_instances = 0`).
`cargo test recursive_hierarchy_registered_parent_composed_routes_can_chain_without_helpers_below_top`
is the focused proof for recursive non-top multi-stage registered
parent-composed child-input bindings without helper instances
(`child_input_bindings_from_registered_multistage_parent_composed_logic >
top_child_input_bindings_from_registered_multistage_parent_composed_logic`
and all registered helper-chain counters remain zero).
`anvil-hier-registered-multistage-child-input-smoke-r1/manifest.json`
is the focused proof for multi-stage registered parent-composed
child-input bindings
(`child_input_bindings_from_registered_multistage_parent_composed_logic = 2`,
`registered_multistage_parent_composed_child_input_binding_fraction = 0.5`).
`anvil-hier-parent-output-mix-smoke-r1/manifest.json` is the
focused proof for mixed parent-port / child-output parent outputs
(`top_parent_port_composed_outputs = 8`,
`hierarchy_parent_port_composed_outputs = 8`).
`anvil-parent-cone-instance-smoke-r1/manifest.json` is the focused
proof for parent-cone helper-instance routing
(`top_parent_cone_instances = 1`,
`child_input_bindings_from_parent_cone_instances = 4`).
`cargo test hierarchy_parent_outputs_can_depend_on_helper_instance_outputs`
is the focused proof for parent-output helper-instance composition
(`top_outputs_reaching_parent_cone_instances > 0`,
`hierarchy_outputs_reaching_parent_cone_instances > 0`,
`top_parent_cone_instance_output_fraction > 0.0`).
`cargo test recursive_hierarchy_parent_outputs_can_depend_on_helper_instances_below_top`
is the focused proof for the same parent-output helper route below the
top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_outputs_reaching_parent_cone_instances >
top_outputs_reaching_parent_cone_instances`,
`child_input_bindings_from_parent_cone_instances = 0`, and
`hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops = 0`).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_parent_output_cone_instance` scenario.
`cargo test recursive_hierarchy_parent_outputs_mix_helper_instances_with_parent_ports_below_top`
is the focused proof for recursive non-top parent-output helper cones
that also mix parent data-port support
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_outputs_reaching_parent_cone_instances >
top_outputs_reaching_parent_cone_instances`,
`hierarchy_outputs_reaching_parent_cone_instance_mixed_support >
top_outputs_reaching_parent_cone_instance_mixed_support`,
`child_input_bindings_from_parent_cone_instances = 0`,
`child_input_bindings_from_registered_parent_cone_instances = 0`, and
`hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops = 0`).
This focused proof is banked in the full downstream-clean `r49` Phase 4
matrix and carried forward by the `r50` Phase 4 matrix through
`saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs = true`.
`cargo test recursive_hierarchy_parent_outputs_can_spend_helper_budget_below_top`
is the focused proof for recursive non-top parent-output helper budget
spending (`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`max_parent_cone_instances_per_internal_module = 3`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_outputs_reaching_parent_cone_instances >
top_outputs_reaching_parent_cone_instances`,
`child_input_bindings_from_parent_cone_instances = 0`, and
`child_input_bindings_from_registered_parent_cone_instances = 0`).
This focused proof is banked by the full downstream-clean `r45` Phase 4
matrix through `saw_recursive_multiple_parent_cone_instances_per_parent`.
`cargo test recursive_hierarchy_parent_cone_helper_budget_allows_multiple_helpers_below_top`
is the focused proof for recursive non-top child-input helper budget
spending (`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`max_parent_cone_instances_per_internal_module = 3`,
`top_parent_cone_instances = 3`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`child_input_bindings_from_parent_composed_logic >
top_child_input_bindings_from_parent_composed_logic`,
`child_input_bindings_from_parent_cone_instances >
top_child_input_bindings_from_parent_cone_instances`,
`child_input_bindings_from_parent_cone_instances_through_parent_flops = 0`,
and `child_input_bindings_from_registered_parent_cone_instances = 0`).
This focused proof is banked by the full downstream-clean `r45` Phase 4
matrix through
`saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs`.
`cargo test metrics::tests::design_metrics_capture_multiple_parent_cone_instance_budget`
now also proves unregistered parent-composed helper child-input mixed
support in the budgeted helper case
(`child_input_bindings_from_parent_cone_instance_mixed_support > 0`,
`top_child_input_bindings_from_parent_cone_instance_mixed_support > 0`,
`parent_cone_instance_mixed_support_child_input_binding_fraction > 0.0`,
`top_parent_cone_instance_mixed_support_child_input_binding_fraction > 0.0`,
`child_input_bindings_from_registered_parent_cone_instances = 0`, and
`child_input_bindings_from_parent_cone_instances_through_parent_flops = 0`).
The coverage-only Phase 4 matrix probe at
`anvil-tool-matrix-phase4-parent-helper-child-input-mixed-check/tool_matrix_report.json`
first records this as
`saw_hierarchy_parent_cone_instance_mixed_support_routing = true` and
`saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing = true`
with `coverage_gaps = []`; it skipped Verilator/Yosys and therefore
is superseded by the full downstream-clean `r87` bank for downstream-clean evidence.
`cargo test metrics::tests::design_metrics_capture_parent_composed_parent_cone_instance_flop_routes`
now also proves stateful parent-composed helper child-input mixed
support in the unregistered helper-through-flop route
(`child_input_bindings_from_parent_cone_instance_flop_mixed_support > 0`,
`top_child_input_bindings_from_parent_cone_instance_flop_mixed_support > 0`,
`parent_cone_instance_flop_mixed_support_child_input_binding_fraction > 0.0`,
`top_parent_cone_instance_flop_mixed_support_child_input_binding_fraction > 0.0`,
and registered helper route counters remain zero). The coverage-only
Phase 4 matrix probe at
`anvil-tool-matrix-phase4-stateful-helper-child-input-mixed-check/tool_matrix_report.json`
records this as
`saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
and
`saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
with `coverage_gaps = []`; it skipped Verilator/Yosys and therefore
is superseded by the full downstream-clean `r50` bank for downstream-clean evidence.
`cargo test recursive_hierarchy_parent_outputs_can_route_helper_instances_through_parent_flops_below_top`
is the focused proof for stateful parent-output helper routing below
the top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops >
top_outputs_reaching_parent_cone_instances_through_parent_flops`,
`child_input_bindings_from_parent_cone_instances = 0`, and
`child_input_bindings_from_registered_parent_cone_instances = 0`).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_parent_output_cone_instance_state` scenario.
`cargo test recursive_hierarchy_parent_outputs_can_spend_stateful_helper_budget_below_top`
is the focused proof for recursive non-top stateful parent-output
helper budget spending (`realized_min_leaf_depth =
realized_max_leaf_depth = 2`,
`max_parent_cone_instances_per_internal_module = 3`,
`top_parent_cone_instances = 3`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops >
top_outputs_reaching_parent_cone_instances_through_parent_flops`,
`child_input_bindings_from_parent_cone_instances = 0`,
`child_input_bindings_from_parent_cone_instances_through_parent_flops = 0`,
and `child_input_bindings_from_registered_parent_cone_instances = 0`).
This focused proof is banked by the full downstream-clean `r45` Phase 4
matrix through
`saw_recursive_multiple_parent_cone_instances_per_parent_through_flops`.
`cargo test hierarchy_parent_cone_helper_budget_allows_multiple_helpers`
is the focused proof for budgeted helper allocation through child-input
routing (`top_parent_cone_instances = 3`,
`max_parent_cone_instances_per_internal_module = 3`).
`cargo test hierarchy_parent_outputs_can_spend_helper_budget` is the
focused proof for budgeted parent-output-only helper composition
(`top_parent_cone_instances = 3`,
`max_parent_cone_instances_per_internal_module = 3`,
`child_input_bindings_from_parent_cone_instances = 0`, and parent
outputs reaching helper outputs).
`cargo test hierarchy_registered_child_input_cones_can_use_helper_instances`
is the focused proof for registered helper-sourced child-input D cones
(`child_input_bindings_from_registered_parent_cone_instances > 0`,
`registered_parent_cone_instance_child_input_binding_fraction > 0.0`).
`cargo test hierarchy_sibling_routes_can_use_helper_instances` is the
focused proof for direct sibling helper routing
(`child_input_bindings_from_registered_instance_outputs = 0`,
`child_input_bindings_from_registered_parent_cone_instances = 0`,
`child_input_bindings_from_parent_cone_instances > 0`,
`parent_cone_instance_child_input_binding_fraction > 0.0`,
`top_parent_cone_instance_child_input_binding_fraction > 0.0`, and
`num_instances > planned_child_instances`).
This focused proof is also banked in the full downstream-clean `r30`
Phase 4 matrix.
`cargo test recursive_hierarchy_sibling_routes_can_use_helper_instances_below_top`
is the focused proof for the same direct sibling helper route below the
top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`child_input_bindings_from_instance_outputs >
top_child_input_bindings_from_instance_outputs`,
`child_input_bindings_from_parent_cone_instances >
top_child_input_bindings_from_parent_cone_instances`, and both registered
helper counters stay zero).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_direct_sibling_parent_cone_instance` scenario.
`cargo test recursive_hierarchy_registered_sibling_routes_can_use_helper_instances_below_top`
is the focused proof for the same direct registered sibling helper route
below the top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`child_input_bindings_from_registered_instance_outputs >
top_child_input_bindings_from_registered_instance_outputs`,
`child_input_bindings_from_registered_parent_cone_instances >
top_child_input_bindings_from_registered_parent_cone_instances`, and
`child_input_bindings_from_registered_parent_composed_logic = 0`).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_direct_registered_sibling_parent_cone_instance_state`
scenario.
`cargo test recursive_hierarchy_registered_sibling_routes_can_chain_helper_instances_below_top`
is the focused proof for multi-stage direct registered sibling helper
routing below the top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`child_input_bindings_from_registered_multistage_instance_outputs >
top_child_input_bindings_from_registered_multistage_instance_outputs`,
`child_input_bindings_from_registered_multistage_parent_cone_instances >
top_child_input_bindings_from_registered_multistage_parent_cone_instances`,
`child_input_bindings_from_registered_parent_composed_logic = 0`, and
`child_input_bindings_from_registered_multistage_parent_composed_logic = 0`).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_registered_sibling_parent_cone_instance_multistage_state`
scenario.
`cargo test recursive_hierarchy_registered_sibling_routes_can_chain_without_helpers_below_top`
is the focused proof for multi-stage direct registered sibling routing
below the top parent without helper instances or parent-composed logic
in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_local_flops > top_local_flops`,
`child_input_bindings_from_registered_instance_outputs >
top_child_input_bindings_from_registered_instance_outputs`,
`child_input_bindings_from_registered_multistage_instance_outputs >
top_child_input_bindings_from_registered_multistage_instance_outputs`,
`registered_multistage_instance_output_child_input_binding_fraction > 0.0`,
and registered parent-composed plus registered helper-chain counters
stay zero). This focused proof is banked in the full downstream-clean
`r46` Phase 4 matrix through
`saw_recursive_hierarchy_registered_multistage_sibling_routing = true`.
`cargo test recursive_hierarchy_registered_multistage_mixed_support_routes_below_top`
is the focused proof for multi-stage registered mixed-support routing
below the top parent without helper instances
(`child_input_bindings_from_registered_multistage_mixed_support >
top_child_input_bindings_from_registered_multistage_mixed_support`,
`registered_multistage_mixed_support_child_input_binding_fraction > 0.0`,
and registered helper-chain counters remain zero). This focused proof is
banked in the full downstream-clean `r47` Phase 4 matrix through
`saw_recursive_hierarchy_registered_multistage_mixed_support_routing = true`.
`cargo test recursive_hierarchy_registered_parent_composed_routes_can_chain_helper_instances_below_top`
is the focused proof for multi-stage registered parent-composed helper
routing below the top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`child_input_bindings_from_registered_multistage_parent_composed_logic >
top_child_input_bindings_from_registered_multistage_parent_composed_logic`,
`child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances >
top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`,
and `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_registered_parent_cone_instance_multistage_state`
scenario.
`cargo test recursive_hierarchy_registered_child_input_cones_can_use_helper_instances_below_top`
is the focused proof for registered parent-composed helper D-cone
routing below the top parent in an exact-depth-2 recursive hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`child_input_bindings_from_registered_parent_composed_logic >
top_child_input_bindings_from_registered_parent_composed_logic`,
`child_input_bindings_from_registered_parent_cone_instances >
top_child_input_bindings_from_registered_parent_cone_instances`,
`registered_parent_composed_child_input_binding_fraction > 0.0`, and
`registered_parent_cone_instance_child_input_binding_fraction > 0.0`).
This focused proof is banked in the full downstream-clean `r45` Phase 4
matrix through the dedicated
`phase4_recur_d2_registered_parent_cone_instance_state` scenario.
`cargo test recursive_hierarchy_registered_helper_routes_mix_parent_ports_below_top`
is the focused proof for recursive non-top registered parent-composed
helper D-cone routing that also mixes parent data-port support in the
same helper-sourced D cone
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`,
`child_input_bindings_from_registered_parent_composed_logic >
top_child_input_bindings_from_registered_parent_composed_logic`,
`child_input_bindings_from_registered_parent_cone_instances >
top_child_input_bindings_from_registered_parent_cone_instances`,
`child_input_bindings_from_registered_parent_cone_instance_mixed_support >
top_child_input_bindings_from_registered_parent_cone_instance_mixed_support`,
and
`registered_parent_cone_instance_mixed_support_child_input_binding_fraction > 0.0`).
This focused proof is banked in the full downstream-clean `r48` Phase 4
matrix through
`saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing = true`.
`cargo test hierarchy_registered_sibling_routes_can_use_helper_instances`
is the focused proof for direct registered sibling helper routing
(`child_input_bindings_from_registered_parent_composed_logic = 0`,
`child_input_bindings_from_registered_parent_cone_instances > 0`,
`registered_parent_cone_instance_child_input_binding_fraction > 0.0`,
and `num_instances > planned_child_instances`).
This focused proof is also banked in the full downstream-clean `r30`
Phase 4 matrix.
`cargo test hierarchy_registered_sibling_routes_can_mix_parent_port_support`
is the focused proof for direct registered sibling mixed-support routing
(`child_input_bindings_from_registered_instance_outputs > 0`,
`child_input_bindings_from_registered_sibling_mixed_support > 0`,
`registered_sibling_mixed_support_child_input_binding_fraction > 0.0`,
`child_input_bindings_from_registered_parent_composed_logic = 0`, and
`child_input_bindings_from_registered_mixed_support = 0`).
This focused proof is banked in the full downstream-clean `r51` Phase 4
matrix and is carried forward by the `r87` bank through
`saw_hierarchy_registered_sibling_mixed_support_routing = true`.
`cargo test recursive_hierarchy_registered_sibling_routes_can_mix_parent_port_support_below_top`
is the focused proof for direct registered sibling mixed-support routing
below the top parent in exact-depth-2 recursive hierarchy
(`child_input_bindings_from_registered_instance_outputs > top_child_input_bindings_from_registered_instance_outputs`,
`child_input_bindings_from_registered_sibling_mixed_support > top_child_input_bindings_from_registered_sibling_mixed_support`,
`hierarchy_parent_cone_instances = 0`,
`child_input_bindings_from_registered_parent_composed_logic = 0`, and
`child_input_bindings_from_registered_mixed_support = 0`). This focused
proof is banked in the full downstream-clean `r52` Phase 4 matrix through
`saw_recursive_hierarchy_registered_sibling_mixed_support_routing = true`.
`cargo test recursive_hierarchy_parent_composed_routes_mix_parent_ports_below_top_without_helpers`
is the focused proof for recursive non-top unregistered parent-composed
mixed-support child-input routing without helper instances
(`child_input_bindings_from_parent_composed_logic > top_child_input_bindings_from_parent_composed_logic`,
`child_input_bindings_from_mixed_support > top_child_input_bindings_from_mixed_support`,
`hierarchy_parent_cone_instances = 0`,
`child_input_bindings_from_registered_instance_outputs = 0`, and
`child_input_bindings_from_registered_parent_composed_logic = 0`). This
focused proof is banked in the full downstream-clean `r53` Phase 4 matrix
through `saw_recursive_hierarchy_mixed_support_child_inputs = true`.
`cargo test hierarchy_registered_sibling_routes_can_chain_through_parent_flops`
is the focused proof for multi-stage direct registered sibling routing
without parent-composed logic
(`child_input_bindings_from_registered_instance_outputs > 0`,
`child_input_bindings_from_registered_multistage_instance_outputs > 0`,
`top_child_input_bindings_from_registered_multistage_instance_outputs > 0`,
`child_input_bindings_from_registered_parent_composed_logic = 0`, and
`registered_multistage_instance_output_child_input_binding_fraction > 0.0`).
This focused proof is banked in the full downstream-clean `r30`
Phase 4 matrix through the dedicated
`phase4_hier2_inst4_registered_sibling_multistage_state` scenario.
`cargo test hierarchy_registered_sibling_routes_can_chain_helper_instances_through_parent_flops`
is the focused proof for multi-stage direct registered sibling helper
routing without parent-composed logic
(`child_input_bindings_from_registered_multistage_parent_cone_instances > 0`,
`top_child_input_bindings_from_registered_multistage_parent_cone_instances > 0`,
`registered_multistage_parent_cone_instance_child_input_binding_fraction > 0.0`,
`child_input_bindings_from_registered_parent_composed_logic = 0`, and
`child_input_bindings_from_registered_multistage_parent_composed_logic = 0`).
This focused proof is banked in the full downstream-clean `r30`
Phase 4 matrix through the dedicated
`phase4_hier2_inst4_registered_sibling_parent_cone_instance_multistage_state`
scenario.
`cargo test hierarchy_registered_parent_composed_routes_can_chain_helper_instances_through_parent_flops`
is the focused proof for multi-stage registered parent-composed helper
routing
(`child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances > 0`,
`top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances > 0`,
`registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction > 0.0`,
`child_input_bindings_from_registered_parent_composed_logic > 0`, and
`child_input_bindings_from_registered_multistage_parent_cone_instances = 0`).
This focused proof is banked in the full downstream-clean `r30`
Phase 4 matrix through the dedicated
`phase4_hier2_inst4_registered_parent_cone_instance_multistage_state`
scenario.
`cargo test hierarchy_parent_composed_helper_routes_can_use_parent_flops`
is the focused proof for stateful parent-composed helper child-input
routing
(`child_input_bindings_from_parent_cone_instances_through_parent_flops > 0`,
`top_child_input_bindings_from_parent_cone_instances_through_parent_flops > 0`,
`parent_cone_instance_flop_child_input_binding_fraction > 0.0`,
`top_parent_cone_instance_flop_child_input_binding_fraction > 0.0`, and
`child_input_bindings_from_registered_parent_cone_instances = 0`).
This focused proof is banked in the full downstream-clean `r30`
Phase 4 matrix through the dedicated
`phase4_hier2_inst4_parent_cone_instance_state` scenario.
`cargo test recursive_hierarchy_parent_composed_helper_routes_can_use_parent_flops_below_top`
is the focused proof for the same stateful parent-composed helper
child-input route below the top parent in an exact-depth-2 recursive
hierarchy
(`realized_min_leaf_depth = realized_max_leaf_depth = 2`,
`hierarchy_parent_cone_instances > top_parent_cone_instances`,
`hierarchy_parent_local_flops > top_local_flops`, and
`child_input_bindings_from_parent_cone_instances_through_parent_flops >
top_child_input_bindings_from_parent_cone_instances_through_parent_flops`).
This focused proof is banked in the full downstream-clean `r35` Phase 4
matrix through the dedicated
`phase4_recur_d2_parent_cone_instance_state` scenario.
`cargo test hierarchy_parent_outputs_can_route_helper_instances_through_parent_flops`
is the focused proof for parent-output helper routing through
parent-local state
(`top_outputs_reaching_parent_cone_instances_through_parent_flops > 0`,
`hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops > 0`,
`top_parent_cone_instance_flop_output_fraction > 0.0`,
`hierarchy_parent_cone_instance_flop_output_fraction > 0.0`, and
`child_input_bindings_from_parent_cone_instances = 0`).
This focused proof is banked in the full downstream-clean `r30`
Phase 4 matrix through the dedicated
`phase4_hier2_inst4_parent_output_cone_instance_state` scenario.
The aborted `r8` rerun is now only
historical runtime evidence: it showed that the Phase 4 gate should use
a hierarchy-focused sequential leaf profile instead of reusing the
fattest Phase 1 motif-heavy sequential stress shape.

Current HEAD also carries five focused clean hierarchy smoke proofs —
bounded recursive range, mixed depth, per-depth branching, profiled
`on-demand` child interfaces, and combinational sibling routing — taken
from `anvil --out` manifests rather than from a matrix sweep, and each
clean in Verilator and in both repo-owned Yosys modes. They are a
numerical trust surface that needs no `.sv` inspection, and the
refreshed `r30` Phase 4 bank now covers the same axes, so none of the
five stands alone as evidence. Their bank names, their per-metric
readouts and their tool verdicts are in the book's
[hierarchy chapter](book/src/hierarchy.md), which is where this
repository routes coverage-fact tallies; this reference carries the gate
invocations, not the evidence behind them.

`tool_matrix` now writes per-module or per-design checkpoint sidecars
and supports `--resume`, so interrupted output trees can be continued in
place.

`--resume` reuses compatible tool results, checking options such as
`--skip-verilator`, `--skip-yosys`, and `--yosys-mode`. Modern checkpoints record
generator state, SV hashes, and the binary fingerprint to skip regeneration
while checking file integrity. Older checkpoints are replayed and validated.
If a requested equivalence runner becomes available, accepted units with a
skipped column run that check. Use a fresh output directory when regenerated
RTL differs.

## Downstream verification

ANVIL keeps tool output it already read if a child process holds an output
pipe open after the bounded wait. For MCP replies, start with the per-tool
[validation report](book/src/api-tools.md#validate).
On macOS, ANVIL queries a validator's descendants directly during timeout
or cancellation, including when the system process-listing service is
unavailable.

Use the [Yosys warning census](book/src/non-triviality.md#yosys-warning-census)
to verify claimed warning and completion counts against a saved report.

The activity census reports changes under a fixed simulation stimulus. It gives the
measured and skipped designs per profile and records defined read changes, steady
values and unresolved samples for memory read registers. `--json` writes the saved
summary to stdout. [Activity census guide](docs/toolbox/activity-census.md)

`anvil` does not ship an oracle or simulator. To sanity-check output:

**Verilator elaboration (leaf module):**
```bash
verilator --lint-only generated/mod_42_0000.sv
```

**Yosys synthesis (leaf module):**
```bash
yosys -p "read_verilog -sv generated/mod_42_0000.sv; synth -noabc; stat"
```

**Icarus compile/elaboration (leaf module):**
```bash
iverilog -g2012 -o generated/mod_42_0000.vvp generated/mod_42_0000.sv
```

**Hierarchy elaboration / synthesis (directory output):**
```bash
verilator --lint-only generated-hier/*.sv
yosys -p "read_verilog -sv generated-hier/*.sv; synth -top <top-module> -noabc; stat; check"
iverilog -g2012 -s <top-module> -o generated-hier/design.vvp generated-hier/*.sv
```

To probe the ABC-enabled path explicitly:

```bash
yosys -p "read_verilog -sv generated/mod_42_0000.sv; synth -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"
```

All enabled smoke tools should succeed on every generated file. If one
fails, preserve the tool version along with the seed and knobs from
`manifest.json` while reproducing the failure and identifying its cause.

Check whether the installed Verilator, Yosys and Icarus versions still
match the recorded downstream runs with
`python3 scripts/downstream_tool_drift.py`. Add `--plan case-qualifier-gate`
to check one gate. The output names the matrix plans whose versions changed
or lack provenance. [Downstream tool version drift](docs/toolbox/downstream-tool-drift.md)

MCP clients can [preview the matrix plan](book/src/api-tools.md#matrix_plan)
and [validate plans of up to 32 units](book/src/api-tools.md#matrix_run).
The MCP report is returned inline. Use the `tool_matrix` CLI to save a
corpus or resume an earlier run.

For a default-output change that folds a shift to zero, run the paired
review on the before and after flat modules from the same seed. It records
per-shift Yosys proofs, defined and unresolved output samples over 4,000
Icarus cycles by default, and a separate output inversion control.
[Default-output review](docs/toolbox/default-output-review.md)

**Frontend expected-facts parity gates (optional, require external tools):**

```bash
cargo test --test frontend_parity -- --ignored parity_against_real_yosys_hierarchy_write_json --nocapture
cargo test --test frontend_parity -- --ignored parity_against_real_verilator_json_frontend_ast --nocapture
```

The Yosys gate checks the categories Yosys exposes after
`hierarchy -top; write_json`:
Seed/Top/TopParams/Instances/GenerateBranches. Yosys folds
top-localparams and package constants away. The Verilator gate uses
`--json-only` when the local Verilator build supports it and checks the
full frontend manifest scope:
Seed/Top/PackageConstants/TopParams/TopLocalparams/Instances/
GenerateBranches. In the current local evidence, it is clean across the
5 reproducibility seeds and writes artifacts under
`target/tmp/frontend-parity-signoff-verilator-json` — Cargo's
`CARGO_TARGET_TMPDIR`, so it follows `CARGO_TARGET_DIR` if you override it.

## Agent introspection and the MCP server

ANVIL ships an opt-in, read-mostly surface so an AI agent can drive the
bug-hunting loop (generate → validate → minimize → file a reproducer). It is
**default-off**: it never changes the plain build or the `--artifact dut`
byte-identical contract. Full chapter:
`book/src/agent-mcp.md`. Wire contract:
`docs/AGENT_INTROSPECTION_SCHEMA.md`. Architecture: decision `0004`.

The MCP `generate` tool accepts `trace` with the same levels as `--trace`.
Read `trace.text` in the result and check `trace.truncated` for the
256 KiB response limit. [Generation trace examples](book/src/api-tools.md#generation-trace)

Use MCP `generate_batch` with `{"seed":42,"count":2}` for the same two
DUT positions as CLI `anvil --seed 42 --count 2 --out generated`.
Fetch their SystemVerilog and introspection from the returned URIs.
[Batch limits and resource retention](book/src/api-tools.md#generate_batch)

Use MCP `plan_target` with the same structural request as `anvil plan-target`.
Read `introspection.artifact.sv.uri` to retrieve the exact preview source.
[Structural preview request and result](book/src/api-tools.md#plan_target)

Successful MCP tools return a JSON object in `structuredContent`. Clients
that read `content[0].text` can parse the same object there. `tools/list`
supplies titles, annotations and result schemas. [MCP response examples](book/src/api-reference.md#the-error-model)

Stdio and HTTP support `2026-07-28` discovery and the legacy `2024-11-05`
initialization path. [Version and discovery examples](book/src/api-reference.md#lifecycle-methods)

Current clients receive a protocol error for an unknown tool.
`resources/templates/list` advertises artifact URI patterns. Use
`resources/list` for concrete resources currently available to read.
[Resource discovery](book/src/api-resources-prompts.md#resources)

### `anvil hunt` (turnkey CLI bug-hunt)

`anvil hunt` is ANVIL's first subcommand (`BUG-HUNT-ORCHESTRATION`): the whole
fuzz → detect → minimize loop as one command. It fuzzes a deterministic seed
sweep, runs the vetted downstream tools on each generated artifact, treats any
reject **or** warning (and, with `--diff-sim`, a cross-simulator trace mismatch)
as a finding, minimizes eligible failures, and prints a structured `HuntReport`
as JSON to stdout. It is a thin shim over the same loop the MCP `hunt` tool
drives — the CLI is never a superset of the API (decision `0017`).
Tool failures retain their `crash`, `timeout` or `interrupted` result.
With `--divergence`, a deadline stays a timeout even when another tool
accepts the artifact. In comparison mode, a timeout report keeps the original
attempt and skips minimization. A disagreement names its failing participant
in the diagnostics and replay bundle. Each tool has a 600 s deadline, which
`ANVIL_TOOL_DEADLINE_SECS` overrides.

In an ordinary `scripts/hunt_sweep.py` run, a profile with zero findings
reports how many distinct seeds completed every requested check. It
estimates the per-seed finding rate that gives a 95% chance of seeing
at least one finding under an independent, equal-rate seed model.
With zero eligible seeds the estimate is unavailable. The same fields
appear under `zero_finding_sensitivity` in JSON.

Use the campaign driver to compare each curated configuration with a
repeatable subset at the same seed. The JSON includes the omitted knobs
and each arm's effective config path, validation status and hunt result.

```bash
python3 scripts/hunt_sweep.py --swarm --profiles types-max --base-seed 5 \
  --seeds 1 --timeout 30 --json --config-dir .cache/scratch/swarm-review/config
```

Add `--derive-only` to validate and save the paired configs. In swarm mode,
the config directory and optional bundle directory live under
`.cache/scratch/`, with a separate subdirectory for each invocation.
The default deadline is 180 seconds per arm.
The comparison rates use pairs where both arms completed the requested
checks. The report retains individual findings, skipped tools and timed-out
checks. `progress.jsonl` preserves each finished arm in the run directory.
The comparison also reports zero-finding sensitivity by profile and arm
under `swarm.comparison.profiles`. Each estimate uses that profile's
complete paired seeds. With `--diff-sim`, a clean arm must compare at least
one defined value.

Use `python3 scripts/hunt_soak.py --status` to read the newest daily local
soak verdict. [Daily local soak](book/src/non-triviality.md#daily-local-soak)

```bash
# Fuzz seeds 1..3 against Verilator + Yosys; print a JSON HuntReport.
anvil hunt --seed 1 --seeds 3 --tools verilator,yosys

# Hunt a specific knob profile, dropping a reproducer bundle per finding.
anvil --seed 1 --dump-config > profile.json
anvil hunt --seeds 32 --config profile.json --tools verilator --out ./hunt-bundles

# Add the cross-simulator agreement check (iverilog vs verilator).
anvil hunt --seeds 16 --tools verilator --diff-sim

# Add cross-tool acceptance-divergence detection (verilator vs yosys).
anvil hunt --seeds 16 --tools verilator,yosys --divergence
```

**What this table is.** It is the **`anvil hunt` flag reference**, *exhaustive over
the flags `HuntCommand` declares*: every field of that struct in `src/main.rs`
**heads a row here**, and it is **mechanically gated** (`ENUMERATION-PARITY` pair 7)
against the struct, so a new hunt flag cannot ship undocumented. clap's built-in
`anvil hunt --help` sits outside the set on the same derivable rule the
`tool_matrix` list uses — a built-in is exactly an option with no struct field.
`anvil hunt` is its **own clap namespace**: `--out`, `--config`, `--diff-sim` and
`--divergence` are also spelled on other commands and mean different things there.

<!--enum:hunt-flags-->

| Flag | Default | Meaning |
| --- | --- | --- |
| `--seed N` | `0` | Base seed; the sweep fuzzes `N .. N+seeds`. |
| `--seeds K` | `16` | Number of consecutive seeds to fuzz (≥ 1). |
| `--config <path>` | defaults | A full `Config` JSON (as `--dump-config` emits) — the knob profile every seed is generated under. |
| `--profile <name>` | none | A curated knob preset, layered on `--config` as the top-level `--profile` is. |
| `--tools <list>` | `verilator,yosys` | Comma-separated vetted tools (`verilator` / `yosys` / `iverilog` / `sv2v` / `slang`). `sv2v` transpiles to Verilog-2005. `slang` elaborates SystemVerilog and supplies port and instance facts to the matrix. Missing tools are recorded as skipped. |
| `--yosys-mode <m>` | `without-abc` | Yosys mode when `yosys` runs (`without-abc` / `with-abc` / `both`). |
| `--no-minimize` | (minimize on) | Report failures as-found instead of shrinking them. |
| `--budget N` | `200` | Per-failure ceiling on minimize `validate` evaluations. |
| `--diff-sim` | off | Also assert cross-simulator trace agreement on each clean artifact. Each seed reports whether it ran and what it compared, and if it did not run on a seed the terminal says so. |
| `--divergence` | off | Compare the tools' acceptance results. A disagreement reports `detection = "acceptance_divergence"` with the individual tool verdicts. A deadline stays separate. Disagreement and timeout findings keep the original artifact. |
| `--out <dir>` | (none) | Bundle each available reproducer with the DUT, its companion files, the recorded config and the diagnostic. |

<!--/enum:hunt-flags-->

Because ANVIL output is valid by construction, a clean sweep (`n_failures = 0`)
is the **expected** result — a finding is normally a candidate **downstream-tool**
bug (file it with the seed + knobs).
**One detection is the exception, and it is an ANVIL bug by definition**:
`detection = "generator_invalid_artifact"` means the generator produced an
artifact that fails ANVIL's *own* IR validation
(`SIGNOFF-AUTOMATION-EXPANSION.4a`). Before that leaf the harness **panicked**
on such an artifact — exit `101`, which a campaign reads as a dead profile
rather than as a finding — because `generate_dut_artifact` emitted without
validating while the emitter asserted exactly that precondition. It is now
reported as a per-seed finding and **the sweep continues**, since the point of a
sweep is the other seeds. Any other error remains fatal: a full disk is not a
finding. The whole sweep is
reproducible from its arguments (seeded, no wall-clock); every tool runs through
the hardened `verilator`/`yosys`/`iverilog`/`sv2v`/`slang` allow-list in an auto-removed
sandbox. Omit `--out` and findings are reported in the JSON without on-disk
bundles. MCP serves the available reproducers as `anvil://artifact/<run_id>/…`
resources. For `generator_invalid_artifact`, both entry points report the
validation diagnostic for the seed, with no emitted RTL to serve or bundle.

Resolve a `bundle.path` inside the project relative to its root. The CLI report
and the saved verdict use project-relative paths for the original tool run.
The bundle saves `repro.sv`, `knobs.json`, `introspection.json`,
`hunt-verdict.json`, and `tool-logs/`. The usual `repro.sh` operates
from the bundle directory. With `output_assignment_include` enabled,
`regenerate.sh` rebuilds the DUT files through normal directory output.
When the DUT references `anvil_dut_assign.svh`, the header sits next to
`repro.sv` and is listed by that relative name in `introspection.json`.

**Where ANVIL writes its working data.** The default sandbox and scratch
location stays on **your project's own filesystem volume**. The location
resolves in this order:

1. `$ANVIL_SANDBOX_ROOT`, when set to a non-empty value, is used verbatim;
2. `<project root>/.cache/anvil-sandbox`, where the project root is the nearest
   ancestor of the current directory containing a `.git` or `Cargo.toml` marker;
3. `<current directory>/.cache/anvil-sandbox`, if no marker is found.

The OS temp directory is deliberately excluded: it sits on a different volume
whenever the project lives on a mounted disk, and it is purged without warning,
which silently destroys artifacts you meant to keep. Sandboxes are removed after
each run regardless; the setting controls *which volume* the work happens on.

**Two runs at once on one checkout are safe.** The per-run sandbox is named
`<prefix>-<run_id>-p<pid>`. The `run_id` is a *content address* of
`(seed, knobs)`, so two runs of the same inputs agree on it deliberately — and
would otherwise have agreed on the whole directory, which is removed on the way
out. Before `CI-GATE-HEALTH.12` that made two concurrent `anvil hunt` sweeps at
one seed abort each other. The process id separates the directory and **leaves
the address alone**: `run_id` is what you reproduce from and what
`anvil://artifact/<run_id>/…` resolves by, and it is unchanged.

### Use ANVIL in your CI (the GitHub Action)

ANVIL ships a **drop-in composite GitHub Action** (`CI-PACKAGING-DISTRIBUTION`,
decision `0022`) so a downstream-tool maintainer can continuously fuzz their
parser/elaborator/synth against valid-by-construction RTL — without building
ANVIL from source. The Action is a thin wrapper over the same `anvil hunt`
loop above (no Action-only path, decision `0017`); it downloads a prebuilt
release binary, runs the hunt against **your installed** tool(s), uploads a
reproducer bundle per finding as a CI artifact, and (by default) fails the job
on any finding.

Release downloads use a private directory under the workspace's `.cache/scratch/`.
The Action removes it on exit. The default report and bundle output is the
workspace's `anvil-hunt-bundles/` directory, which the ANVIL checkout ignores.

```yaml
# .github/workflows/fuzz-with-anvil.yml
name: Fuzz my SV tool with ANVIL
on: [push, pull_request]
jobs:
  anvil-hunt:
    runs-on: ubuntu-latest
    steps:
      - run: sudo apt-get update && sudo apt-get install -y verilator yosys
      - uses: <owner>/anvil@v0.1.0      # pins the Action AND the binary it downloads
        with:
          tools: verilator,yosys        # your installed tools (no vendoring)
          seeds: 128                     # fuzz 128 consecutive seeds
          profile: sv2023-upopts         # a curated knob preset (optional)
          # fail-on-finding: true        # default; set false to report without failing
```

The Action's inputs are the `anvil hunt` flags mapped 1:1
(`tools`/`seed`/`seeds`/`profile`/`config`/`yosys-mode`/`diff-sim`/
`divergence`/`budget`/`no-minimize`/`out`) plus four Action-level controls:

| Input | Default | Meaning |
| --- | --- | --- |
| `anvil-version` | the pinned ref | Which release tarball to download (defaults to the `@<tag>` you pinned the Action to). |
| `anvil-bin` | (none) | Path to a prebuilt `anvil` binary to use **instead** of downloading (for source builds / a self-test). |
| `artifact-name` | `anvil-hunt-bundles` | Name of the uploaded reproducer-bundle artifact (override to avoid collisions in a matrix). |
| `fail-on-finding` | `true` | Fail the job when the hunt reports ≥ 1 finding. |

It exposes `findings` (the `HuntReport.summary.n_failures` count), `report`
(the saved `HuntReport` JSON path), `bundle-dir`, and with `diff-sim: true`
`diff-sim-not-run`, as step outputs.
Because `anvil hunt` always exits 0 and prints the report, the Action decides
red/green from `findings`. With `diff-sim: true` it also fails the job if the check
ran on none of the clean seeds, whatever `fail-on-finding` says, and warns if it
missed some. It also fails the job if no seed was checked at all, which is what a
runner without the selected tools gets, and warns if some selected tool did not run. A
missing tool is not a finding, so `findings = 0` alone would not show this. A clean sweep (`findings = 0`) is the **expected**
result — a finding is a candidate downstream-tool bug, reproducible locally from
the uploaded bundle's `repro.sh`. Prebuilt binaries come from the tag-triggered
release workflow (`.github/workflows/release.yml`), including separate Intel
and Apple Silicon macOS archives. See `book/src/recipes.md`
("Continuously fuzz a downstream tool in CI") and the `ci-github-action`
Knowledge Map card.

### `anvil plan-target` (structural preview)

Run `anvil plan-target <REQUEST_JSON>` to generate one circuit from a
structural goal. Put the seed and desired shape in the JSON file. The
result contains the exact SystemVerilog, the requested and observed
properties, and the effective config for replay with `--config` and `--seed`.
A missed bound appears as `met: false` in a successful preview. See the
[request fields and replay example](book/src/api-introspection.md#structural-target-previews).

### `--introspect` (one-shot DUT CLI)

Add `--introspect` to a single-artifact DUT run (`--count 1`, omit `--out`)
to print a versioned JSON introspection document to stdout.

```bash
# Construction-truth for one (seed, knobs), as JSON.
anvil --seed 42 --introspect
```

The document is a versioned envelope (`schema_version`, `anvil_version`,
`lane`, a `request` echo with a content-addressed `run_id`, an `artifact`
descriptor, the `introspection` payload, and `warnings`). `request.knobs`
records the effective `Config`. The `module_metrics` and `design_metrics`
objects report the corresponding computed metrics. `run_id` is a hash of
`(schema_version, anvil_version, lane, seed, knobs)`, so the document is
reproducible. The `.sv` is referenced as a resource pointer, not inlined.

Schema `1.54` reports emitted output generate blocks, inline genvars and
bare generate constructs in module metrics and design totals.
Schema `1.55` adds non-ANSI port headers and named and positional
parameter override declarations.
Schema `1.56` adds implicit named, wildcard and positional port connections,
including the count of open positional slots.
Schema `1.57` adds retained extended logic gate counts.
Schema `1.58` adds FSM state enum counts and declaration provenance.
Schema `1.59` adds case result enum counts and node-level declaration provenance.
Schema `1.60` adds actual two-state output declaration counts.
Schema `1.61` adds native integer output counts by type.
Schema `1.62` adds direct multidimensional packed-array port counts.
Schema `1.63` adds counts for packed unions on DUT output drives.
Schema `1.64` adds counts for elaboration-time `$bits` and `$clog2` width queries.
Schema `1.65` adds retained combinational bit query counts.
Schema `1.66` adds output assignment macro invocation counts.
Schema `1.67` adds module compilation directive block counts.
Schema `1.68` adds synthesis keep attribute counts.
Schema `1.69` adds companion include resources and emitted assignment include counts.
Schema `1.70` adds counts for emitted width parameter declaration types.
Schema `1.71` adds unbased output generate selector literal counts.
Schema `1.72` counts emitted power-width packages and their qualified references.
Schema `1.73` counts the qualifiers on emitted procedural `if` chains.

For a microdesign or frontend introspection document, use the
[MCP `introspect` tool](book/src/api-tools.md#introspect) with the matching
`lane`. The standalone commands for those lanes emit SystemVerilog and an
expected-facts manifest.

### `anvil-mcp` (Model Context Protocol server)

`anvil-mcp` is available from the source build and is included in tagged
release packages. See [installation and validators](book/src/getting-started.md#install).

`anvil-mcp` is a separate binary speaking newline-delimited JSON-RPC 2.0 over
stdio:

```bash
cargo build --bin anvil-mcp

# Register it with an agent, e.g. Claude Code:
claude mcp add anvil -- /path/to/anvil/target/debug/anvil-mcp
```

The book lists current setup and directory requirements for the MCP hosts
in the integration plan. [MCP host requirements](book/src/agent-mcp.md#mcp-host-requirements)
Use the [private Claude Code marketplace](book/src/agent-mcp.md#install-from-a-private-claude-code-marketplace)
to bundle and register a native `anvil-mcp` build.
Use [Kimi Code registration](book/src/agent-mcp.md#set-up-kimi-code)
to add the local server from `integrations/kimi/mcp.json`.
Use the [Codex and ChatGPT Desktop setup](book/src/agent-mcp.md#set-up-codex-and-chatgpt-desktop)
to connect the same server to a local Codex host.
Use [the local connection check](book/src/agent-mcp.md#verify-a-local-connection)
to verify generation and optional validator discovery from the client.
Use [the host regression check](book/src/agent-mcp.md#repeat-the-host-checks)
after updating a local client or rebuilding ANVIL.

Launch with `--generation-preview` to offer a small fixed DUT through
`generate`, `introspect`, and `analyze`. The profile requires a seed and
keeps one cached artifact. HTTP preview listeners bind to loopback.
[Generation preview](book/src/agent-mcp.md#try-the-generation-preview-locally)

The handshake reports the Cargo package version in `serverInfo.version` and
the wire protocol in `protocolVersion`. [API versioning](book/src/api-reference.md#versioning--stability)

It exposes three MCP primitives:

- **Tools** provide generation, analysis, planning, and validation. `generate` /
  `introspect` take an optional `lane` (`dut` — the default — `microdesign`, or
  `frontend`), so the agent can drive all three artifact families; the non-DUT
  lanes take scoped knobs (`n_params`, `n_children`) and carry an expected-facts
  manifest. `analyze` answers a derived-**relation** query over the DUT
  `(seed, config)` IR by pure graph traversal — `query = output_support`
  (default) returns each target's transitive combinational fan-in **support
  cone** (the inputs, flop Qs, and child-instance outputs an output depends on,
  plus cone size/depth), with `target` an output port name or `"flop:<id>"`
  (omit for all outputs); `query = input_reach` returns the **dual fan-out** —
  which outputs and flop `D`-cones each source reaches — with `target` a source
  (an input port name, `"flop:<id>"` for a flop Q, or `"<instance>.<port>"`; omit
  for all sources); `query = flop_reset_provenance` returns **per-flop reset/data
  provenance** (reset kind/value, zero-vs-hold default, mux kind/arms, has_d),
  with `target` a `"flop:<id>"` (omit for all flops); `query =
  module_reachability` returns **which modules in a design are reachable** from
  the top via the instance graph (per-module reachable/depth/instantiates/
  instance_count), with `target` a **module name** (omit for all modules); `query =
  flop_dependencies` returns the **register-to-register dependency graph** (per flop
  its direct register predecessors/successors + a self-feedback flag), with `target`
  a `"flop:<id>"` (omit for all flops); `query = memory_provenance` returns
  **per-inferrable-memory port provenance** — each memory's shape (addr/data width,
  kind, single_port) plus the support cone of each of its four driving ports (read
  address, write address, write data, write enable) — opening the boundary the
  opaque memory-read leaf hides, with `target` a `"mem:<id>"` (omit for all
  memories); `query = fsm_provenance` returns **per-generated-encoding-FSM
  provenance** — each FSM's shape (num_states, encoding, state_width, sel_width,
  out_width, is_mealy) plus the support cone of its one generated input, the
  transition-select cone `sel` — opening the boundary the opaque FSM-output leaf
  hides, with `target` a `"fsm:<id>"` (omit for all FSMs); `query = node_drivers`
  returns **per-node immediate (1-hop) driver adjacency** — each IR node's kind,
  width, gate op (for a gate), and its direct operand drivers (each operand's id,
  kind, and resolved handle) in operand order — the atomic node-level primitive
  complementing the transitive support cone, surfacing each node's gate op, with
  `target` a `"node:<id>"` (omit for all nodes); `query = node_readers` returns the
  **exact transpose** — **per-node immediate (1-hop) reader adjacency**, each IR
  node's readers (the nodes that list it as a direct operand) in ascending node-id
  order, with the provable duality `B ∈ node_drivers(A) ⇔ A ∈ node_readers(B)` so an
  agent can walk the construction DAG in either direction one hop at a time, with
  `target` a `"node:<id>"` (omit for all nodes); `query = instance_provenance`
  (design-only) returns, for each child instance in the top, its module/role + the
  **support cone of each child output port built inside the child module's graph** —
  the third opaque-leaf boundary-opener (opening the `InstanceOutput` leaf, the sibling
  of `memory_provenance`/`fsm_provenance`) and the only query that crosses the module
  boundary, with `target` a child instance **name** (omit for all instances);
  `query = instance_input_bindings` returns the **parent-side dual** — for each child
  instance, the **parent node driving each child input port** (read from the instance's
  input bindings), so chaining it with `instance_provenance` traces a parent signal
  across the module boundary, with `target` a child instance **name** (omit for all
  instances); `query = longest_path` returns, for a target (an output port or
  `"flop:<id>"`, the `output_support` namespace), one representative **longest combinational
  fan-in path** — the ordered chain of interior gates (each with its op) realizing
  `output_support`'s scalar `cone_depth`, ending at a boundary leaf — the witness for the
  scalar `cone_depth` (structural gate-depth, not timing), with `target` an output port name
  or `"flop:<id>"` (omit for all outputs);
  `query = node_reach` returns, for a node (`"node:<id>"`), its **transitive combinational
  fan-OUT** — the boundary sinks it reaches (the output ports it drives + the flop `D` cones it
  feeds + their total) — the transitive complement to `node_readers` and the node-addressed
  generalization of `input_reach`, with `target` a `"node:<id>"` (omit for all nodes).
  `query = reach_path` returns, for a node (`"node:<id>"`), one representative **longest
  combinational fan-OUT path** — the ordered gate chain from the node to a boundary sink (an output
  port or `"flop:<id>"`, the `output_support`/`longest_path` target namespace) — the **forward
  complement to `longest_path`** and the **path-witness for `node_reach`** (`node_reach` reports
  *which* sinks, `reach_path` the longest gate-chain *to* one), provably
  `reach_path(n).sink.is_some() ⇔ node_reach(n).fanout_targets > 0`; structural gate-depth, **not**
  timing; `target` a `"node:<id>"` (omit for all nodes). An unknown query or
  target returns `-32602`. An unknown target error names the target and its
  query. These queries describe structural relationships. `coverage_gaps`
  projects the already-computed `coverage_gaps` out
  of a recorded `tool_matrix_report.json` (inline `report` or `report_path`) so
  the agent can target *unexercised* surfaces — read-only, no recompute, no
  spawn. The controlled tools run only ANVIL's vetted downstream invocations
  (`verilator` / `yosys` / `iverilog` / `sv2v` / `slang`, a fixed allow-list), in an
  auto-removed sandbox on the project's own volume, RAM-guarded, with no
  arbitrary shell and an audit log of every call.
  When a validator fails, `validate` includes the verdict's explanation
  or a bounded tool-output preview in the tool entry's `error` field.
  `minimize` shrinks the input `(seed, knobs)` (seed held fixed); it never
  mutates or repairs RTL.
- **Resources** — `anvil://catalog/knobs`, `anvil://catalog/lanes`,
  `anvil://audit/log`, and per-artifact
  `anvil://artifact/<run_id>/{sv,introspection,manifest}` (the `manifest` is
  present only for the non-DUT lanes), plus
  `anvil://artifact/<run_id>/analysis/<query>` once `analyze` has run.
- **Prompts** — five packaged workflows: `find_downstream_bug`,
  `close_coverage_gap`, `minimize_reproducer`, `triage_tool_failures`,
  `explain_artifact`. Each renders an ordered chain over the tools above. Fetch
  one with `prompts/get` (with sample arguments) and the agent executes it.

You can smoke-test it by hand by piping JSON-RPC lines in over stdio:

```bash
printf '%s\n' \
 '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
 '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}' \
 '{"jsonrpc":"2.0","id":3,"method":"prompts/list","params":{}}' \
 | ./target/debug/anvil-mcp
```

Stdio clients can opt in to progress with `params._meta.progressToken` and send
`notifications/cancelled` with the active request ID. Admitted messages run in
input order. [Stdio progress and cancellation](book/src/api-reference.md#stdio-progress-and-cancellation)

**HTTP transport (opt-in).** Besides stdio (the default), `anvil-mcp` can serve
the same protocol over a minimal hand-rolled HTTP/1.1 POST transport with
`--http <addr>` — one JSON-RPC request per `POST`, driving the exact same
dispatcher. Current clients use `/mcp` with the protocol routing headers.
[Streamable HTTP request example](book/src/api-reference.md#transports)
A current tool workload with a progress token receives a response stream.
Closing that stream cancels the request. [HTTP event streams](book/src/api-reference.md#http-event-streams)
`<addr>` is a bare port (binds loopback,
`127.0.0.1:<port>` — the safe default) or a full `IP:PORT`:

```bash
./target/debug/anvil-mcp --http 8765          # binds 127.0.0.1:8765 (loopback)
curl -s -X POST http://127.0.0.1:8765/ -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

The HTTP transport **binds loopback by default** because the controlled
`validate` / `minimize` tools run real downstream tools, and a non-loopback address
(e.g. `0.0.0.0:8765`) is refused at startup unless `ANVIL_MCP_TOKEN` is set. Loopback
is not private, since a browser can reach it, so a request also needs
`Content-Type: application/json` and is refused when its `Origin` or loopback `Host`
is not this machine. Over HTTP, `coverage_gaps` takes `report` and refuses
`report_path`. HTTP accepts up to four concurrent connections and admits one
workload at a time. Tool and prompt listings, cached resource reads and
`dump_config` can finish while that workload runs. An additional workload,
including a live adapter catalog read, returns a busy response. Both transports
give metadata 30 seconds, artifact operations 120 seconds, and downstream
workloads 600 seconds. Each downstream program uses at most the remaining
request time. MCP `hunt` accepts 1–256 seeds and defaults to 16.
[Connection limits and request deadlines](book/src/api-reference.md#application-deadlines)

The agent is an experiment driver and explainer, never a signoff oracle: a
downstream tool rejecting valid-by-construction RTL is the bug signal; ANVIL's
manifests, metrics, and the real tools' results stay the source of truth.

## Use as a library

```rust
use anvil::{Config, Generator};

let cfg = Config::default().with_seed(42);
let mut gen = Generator::new(cfg);
let module = gen.generate_module();
println!("{}", anvil::emit::to_sv(&module));
```

Use `anvil::introspect::target::preview_target` to start with a desired
structure and get the effective config, exact SystemVerilog, and measured
results for the request. See the [structural target preview reference](book/src/api-introspection.md#structural-target-previews)
and `examples/` for more library patterns.
