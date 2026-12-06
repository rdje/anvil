# Knobs and Reproducibility

> **Reading an evidence-bank citation.** A bare `anvil-<name>` below names the
> **run** that produced a result, not a directory you can open. Banks cited
> before decision `0030` lived under the OS temp dir and are **gone**; they are
> listed as historical breadcrumbs in `docs/evidence/INVENTORY.md` §1, and the
> way to re-verify one is to re-run its named gate command. Banks recorded since
> `0030` carry a committed digest in `docs/evidence/`.

This chapter is the full catalog. You don't need to read it
top-to-bottom — it's organised as a reference. **Most users only
touch 2–4 knobs for their scenario.** The [Recipes](recipes.md)
chapter has ready-made combinations for common tasks; start
there if you just want a working command.

## Quick reference

The full catalog is below. This table is a scannable summary of
the knobs you're most likely to touch day-to-day:

| Knob                          | Default  | What it controls                                      |
|-------------------------------|----------|-------------------------------------------------------|
| `--seed`                      | 0        | RNG seed. Same seed + same knobs = identical output.  |
| `--count`                     | 1        | How many modules to generate in one run.              |
| `--min-inputs` / `--max-inputs` | 2 / 8  | Primary input port count range.                       |
| `--min-outputs` / `--max-outputs` | 1 / 4 | Primary output port count range.                     |
| `--min-width` / `--max-width` | 1 / 32   | Port and internal-wire width range.                   |
| `--max-depth`                 | 6        | Maximum cone recursion depth.                         |
| `--flop-prob`                 | 0.15     | Probability that a recursion point becomes a flop.    |
| `--flop-enable-prob`          | 0.0      | Probability of a data-input enable on an ordinary flop. |
| `--share-prob`                | 0.3      | Probability of sharing an existing signal vs recursing. |
| `--construction-strategy`     | interleaved | How module logic is constructed (see below).     |
| `--factorization-level`       | e-graph  | Dial along the sharing chain: none / cse / operand-unique / commutative / associative / constant-fold / peephole / e-graph. |
| `--sv-version`                | 2012     | Target IEEE 1800 standard: 2012 / 2017 / 2023 (down-gating capability gate; default reproduces today's output). |
| `--max-ast-instances`         | 1        | How many times one AST may be named (1 = strict CSE). |
| `--mux-arm-duplication-rate`  | 0.0      | Positive values allow equal branches in assembled muxes. `1.0` also allows them in generic mux gates. |
| `--operand-duplication-rate`  | 0.0      | Probability `Add`/`Mul` operand lists may repeat (0.0 = strict). |
| `--trace <level>`             | none     | Generation trace: none / low / medium / high / debug. |
| `--metrics`                   | off      | Print per-module metrics JSON to stderr.              |

Everything else is available for fine control — see the categories
below. All knobs can also be set via a JSON file with `--config`,
and the effective merge of defaults + CLI overrides is printed by
`--dump-config`.

## Measurement doctrine

**No knob is privileged.** Every knob introduced in `anvil` is
subject to the same rule: its effect on generated output must be
empirically measurable, via the post-hoc metrics walker
(`src/metrics.rs`) and/or the live trace output (`--trace`). A
knob that exists but whose effect we cannot quantify is a knob
we cannot tell is working, redundant, or mis-specified.

Concretely, whenever a new knob lands:

1. A field in `Metrics` (or an existing metric) must capture the
   knob's intended effect.
2. The knob's section in this chapter must name the metric that
   measures it — see "Knob effectiveness map" at the bottom of
   the page.
3. A CLI spot-check (at default and at the boundary values 0.0 /
   1.0 / min / max) should show the metric shifting in the
   expected direction.

If none of the existing metrics captures the knob's effect, add
a metric. Landing a knob without its metric is a workflow
violation.

## Reproducibility

Reproduce a result using the same generator revision, seed, and effective
knobs. The generator is designed to emit the same SystemVerilog bytes when
those inputs are held fixed across platforms.

Mechanism:

- One `ChaCha8Rng` instance, seeded once from the user-provided seed.
- All randomness flows from this RNG. No `thread_rng`. No system time.
  No floating-point ops that vary across platforms.
- Iteration order over hash maps is avoided in any path that affects
  output (use `BTreeMap` or sorted-`Vec` where iteration matters).
- The RNG is *not* sub-seeded per module — instead it is consumed
  serially. This means generating module N requires generating modules
  `0..N` first if you want exact reproduction. To reproduce a single
  module standalone, the manifest records its individual seed (derived
  from the master seed by a deterministic stream-position scheme).

### Reproducibility checks

`cargo test --test snapshots` generates each of six authored seed and
configuration cases twice and compares the bytes. The cases cover a leaf,
two recursive hierarchy modes, sibling and parent-composed routes, and
module deduplication.

To compare revisions, run the export test in the baseline checkout and
save its six files. Run it again in the candidate checkout with the same
Rust toolchain. Compare the sets with `diff -ru` and review each changed
case before committing a generator change.

<!-- book-test: skip — this contributor command runs an integration test in the repository checkout -->
```bash
cargo test --test snapshots export_reproducibility_samples -- --ignored
```

The export writes SystemVerilog under `.cache/scratch/reproducibility/`.
Keep both sets in ignored storage. The automatic test checks repeatability
within a revision. The explicit comparison checks drift between revisions.

### Comparing platforms

On December 5, 2026, nine CLI cases produced 20 `.sv` files totaling
1,047,237 bytes. All file names and bytes matched on macOS 27.2.1 on
Apple Silicon, the Intel macOS build under Rosetta, and a Linux 6.12.115
x86-64 guest with one and four virtual CPUs. The builds used Rust 1.95.0
and the same source and lockfile. The six repeatability tests also passed
with one and four Rust test threads on macOS.

To reproduce the RTL sample, build `anvil` with `--release --locked` in
each environment and run the same commands from the repository root.
Compare the relative `.sv` paths and file bytes across the output sets.

<!-- book-test: skip — compares separate release builds and their output sets -->
```bash
anvil=target/release/anvil
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/platform-repro-XXXXXX)
for seed in 1 42 95; do
  "$anvil" --seed "$seed" --out "$out/default-$seed"
done
for strategy in shuffled interleaved; do
  "$anvil" --seed 42 --count 2 --construction-strategy "$strategy" --out "$out/$strategy-42"
done
for source in library on-demand; do
  "$anvil" --seed 11 --min-hierarchy-depth 2 --max-hierarchy-depth 2 \
    --min-child-instances-per-module 2 --max-child-instances-per-module 2 \
    --hierarchy-child-source-mode "$source" --out "$out/hierarchy-$source-11"
done
"$anvil" --artifact microdesign --seed 13 --out "$out/microdesign-13"
"$anvil" --artifact frontend --seed 13 --out "$out/frontend-13"
```

### Generated configuration checks

`cargo test --release --test config_properties` exercises bounded configs that
vary port counts, widths, construction strategy, hierarchy, and probabilities.
It checks exact JSON round trips and generates a validated DUT from each valid
config. The same test target checks incorrect JSON field types and rejected
configuration bounds. Failures name the field or the numbered case and seed.

The CLI checks config bounds when it resolves the config. The Rust
`downstream::generate_dut_artifact` helper also validates a `Config` supplied
directly. A width range such as `min_width = 9` and `max_width = 1` returns
`ConfigError::WidthRange` before generation begins.

## Knob taxonomy

Knobs fall into four categories:

### Structural knobs (shape)

Control the size and topology of generated modules.

- `min_inputs / max_inputs` — primary input port count range.
- `min_outputs / max_outputs` — primary output port count range.
- `min_width / max_width` — port and internal-wire width range. An output always
  falls inside it. An input is then trimmed to the bits its logic reads, so it can come
  out narrower: 6 of 40 inputs at `150..300`, 4 of 53 at `40..60` and 5 of 160 at `8..8`,
  over 40 seeds, and never wider.
- `max_depth` — maximum cone recursion depth.
- `max_nodes_per_module` — per-module construction-time node budget.
  Sentinel `0` = unlimited (the default; byte-identical to the historical
  unbounded behaviour). When non-zero, cone construction stops opening new
  sub-cones once the module's node count reaches the budget — it steers to
  existing terminals (rules-first; it never truncates a finished cone), so
  a pathological seed/knob mix cannot grow one module without bound. A
  *soft* ceiling: a bounded number of terminal/adapter nodes may still
  close already-open cones past the budget. Its effect shows up in the
  `num_nodes` metric.
- `hierarchy_depth`, `num_leaf_modules`, `num_child_instances` —
  legacy exact depth-1 wrapper hierarchy controls (Phase 4).
- `min_hierarchy_depth`, `max_hierarchy_depth`,
  `min_child_instances_per_module`,
  `max_child_instances_per_module`, `child_instances_per_depth` —
  bounded recursive hierarchy controls (Phase 4).
- `max_parent_cone_instances_per_module` — per-parent helper-instance
  budget for hierarchy parent-cone sources (Phase 4).
- `hierarchy_module_dedup` — opt-in post-finalisation pass that collapses
  structurally-identical `Module` definitions in a `Design` to one
  survivor and, after a real merge, prunes module definitions no longer
  reachable from the top (Phase 4, hierarchy-aware identity). On-only
  `--hierarchy-module-dedup` CLI flag (since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`), `Config`, or config file.

### Process-safety governor (runtime, not generation)

These knobs let a bulk `--out` run stop before starting its next module
or design, including the first. Completed RTL remains on disk.

- `max_rss_mb` sets the sampled process resident set (RSS) threshold
  in MiB. The default `0` disables the RSS check.
- `ram_abort_pct` sets the sampled host used-RAM threshold (`1..=100`).
  The default `0` disables the host check. The readings match
  `scripts/ram_guard.sh` (macOS `memory_pressure` "free percentage" and
  Linux `/proc/meminfo` `MemAvailable`).

A sample at or above either enabled threshold stops the batch with
exit code `99` and reports the reason, seed, and effective knobs to
stderr. If both thresholds are reached, the diagnostic reports RSS
first. Each OS read is best-effort. Use `scripts/ram_guard.sh` to poll
host memory during the construction of a single artifact.

> **Measurement-doctrine note.** The doctrine above ("every knob must
> have a metric that captures its effect on *generated output*") does
> not apply here: a process-safety governor has *no* output effect to
> measure — when it does nothing, output is byte-identical, and when it
> fires, there is no output at all past the abort. Its behaviour is
> proven instead by the pure decision-logic unit tests in
> `src/mem_guard.rs` (`evaluate`) plus the clean exit-`99` abort path.
> Both default to the off sentinel, so the default path is
> byte-identical and consumes RNG identically (the guard is never even
> sampled).

### Sequential knobs (flops and mux motifs)

Control flop emission and D-input mux shape.

- `flop_prob` — per-non-leaf-node probability that a cone node becomes
  a flop. Default `0.15`.
- `max_flops_per_module` — hard cap on flops per module. Default `32`.
  Once hit, `build_cone` no longer considers the Flop branch.
- `min_mux_arms / max_mux_arms` — range for M, the number of mux arms
  on a flop's D input. Effective minimum is 2 (M=1 is excluded by
  design). Defaults `1, 4`.
- `flop_qfeedback_prob` — per-flop probability of the `QFeedback`
  kind (D = Q when no select fires) vs `ZeroDefault` (D = 0 when no
  select fires). Default `0.5`.
- `flop_mux_encoding_prob` — per-flop probability of the Encoded mux
  style (chained ternary over `Eq(sel, k)`) vs the OneHot style
  (OR-of-masked arms). Default `0.5`.
- `flop_resetless_prob` — per-flop probability of omitting reset in an
  ordinary DUT cone. Default `0.0` preserves the old selection and RNG
  sequence. Use `--flop-resetless-prob` or set the field in the full CLI
  or MCP config. The generator makes this decision before selecting reset
  timing. `num_resetless_flops` counts the retained flops without reset.
- `flop_sync_reset_prob` — per-flop probability of synchronous
  reset for DUT cone flops selected to have a reset. Default `0.0`.
  `num_sync_reset_flops` counts the synchronous-reset flops present after
  generation and cleanup.
- `flop_enable_prob` — per-flop probability of a capture enable for an
  ordinary DUT cone flop with a data input available. The enable uses
  bit 0 of a selected data input, leaving the module interface free of
  dedicated enable ports. Use `--flop-enable-prob` or supply the field in
  the full CLI or MCP JSON config. Default `0.0` keeps unconditional
  capture and consumes no enable-selection draws. `num_enabled_flops`
  counts the retained registers that have an explicit enable.
- `active_high_reset` — use active-high reset ports for the entire DUT.
  Default `false` preserves active-low `rst_n` and `rst_n_b`. Set
  `--active-high-reset` or set `active_high_reset: true` in the CLI or MCP
  configuration. This option sets assertion polarity for both reset kinds.
- `falling_edge_clock` — use falling-edge clock inputs for the entire DUT.
  Default `false` keeps rising-edge `clk` and `clk_b`. Set
  `--falling-edge-clock` or set `falling_edge_clock: true` in the CLI or MCP
  configuration to use `clk_n` and `clk_n_b`. `num_falling_edge_flops`
  counts the retained flops using those edges.
- `use_async_reset` — reserved field accepted in JSON and MCP configurations
  for compatibility. Use `flop_sync_reset_prob` to select reset timing.

### Sharing knobs (tree vs DAG)

Control how often cone recursion terminates at an existing signal
instead of creating fresh logic.

- `share_prob` — per-operand probability of DAG-sharing (reuse an
  existing matching-width pool entry) at non-leaf decision points.
  Default `0.3`. See `sharing.md` for the tree-vs-DAG-per-recursion
  semantics.
- `terminal_reuse_prob` — probability of reusing a pool signal at
  forced-leaf decision points when a matching-width signal exists.
  `1.0` = always reuse that signal; `0.0` = never reuse it and emit a
  fresh constant instead. This is the leaf-level sharing knob; it is
  orthogonal to `share_prob`, which only applies at non-leaf
  recursion points.

### Construction strategy

- `construction_strategy` — which strategy the generator uses to
  construct a module's internal logic. Values:
  - `sequential`: per-output cone recursion in declaration order.
  - `shuffled`: per-output cone recursion in a random permutation.
  - `interleaved` (**default**): output cones interleaved via a global
    frame queue.
  - `graph-first`: deprecated alias for `interleaved`, retained for
    backward-compatible CLI/config parsing. The original speculative
    graph-first builder is retired.

  See `book/src/construction-strategies.md` for the full four-way
  comparison and rationale.
- `graph_first_pool_size` — legacy knob from the retired speculative
  graph-first builder. Retained for backward-compatible configs, but
  ignored by the current live interleaved/default path.

### Priority-encoder block

- `priority_encoder_prob` — per-emission probability of a priority-
  encoder block at a compatible target width. Default `0.05`. Skip
  the block (and fall through to the usual gate path) when no N in
  `[min_mux_arms, max_mux_arms]` yields `ceil_log2(N) == target_width`.
- N range reuses the block-level `min_mux_arms` / `max_mux_arms`.

### Case-mux block

- `case_mux_prob` — per-emission probability of a combinational
  `always_comb case (sel)` block. Default `0.05`. The block uses one
  encoded select bus, M data arms, and an explicit default-to-zero
  assignment.
- If the select expression is already constant by emission time, the
  emitter lowers the case mux to a continuous `assign` of the selected
  arm or default zero. Dynamic selectors still emit the procedural
  `always_comb case` surface.
- M (arm count) range reuses the block-level `min_mux_arms` /
  `max_mux_arms` knobs; select width is `ceil(log2(M))`.

### Casez-mux block

- `casez_mux_prob` — per-emission probability of a combinational
  `always_comb casez (sel)` block. Default `0.05`. The block uses one
  encoded select bus, M data arms, wildcard patterns, and an explicit
  default-to-zero assignment.
- Generation keeps the wildcard patterns non-overlapping by
  construction, so the surface stays a wildcarded mux motif rather than
  becoming an accidental priority chain.
- If the select expression is already constant by emission time, the
  emitter lowers the casez mux to a continuous `assign` of the first
  matching arm or default zero. Dynamic selectors still emit the
  procedural `always_comb casez` surface.

### Dynamic decision operands

- `dynamic_decision_operand_prob` — per-opportunity probability that a
  structured gate's **decision operand** (the `case` / `casez` selector,
  or the for-fold source) is swapped for a dep-bearing terminal when
  construction would otherwise have handed it a constant. Default `0.0`.
- Why it exists: the emitter resolves a constant-decision-operand block
  at emit time and prints only the surviving arm, which leaves every
  other arm declared, driven and read by nobody. That single emitted
  form accounts for **99.2 %** of the signals Verilator reports as read
  nowhere (decision `0120`). The knob refuses that operand *at
  construction*, one statement before the arms are built, so no arm that
  will be dropped is ever created — see
  [Generation by Construction](by-construction.md).
- It is rolled **only when the operand really is a constant**, so its
  attempt count in the coverage readout is its opportunity count rather
  than a count of every structured gate.
- **The constraint alone reduced the class rather than eliminating it,
  and the remainder was never this knob failing.** After construction,
  ANVIL's own downstream-clean proof passes canonicalize a selector that
  is structurally dep-bearing but *semantically* constant back into a
  constant, which re-creates the emitter's fold condition. Measured over
  3 motifs x 3 strategies x 8 seeds: **258 -> 5** foldable structured
  gates; and on the population ANVIL actually emits, **80** survivors
  across **28 of 40** default-knob modules.
- **The flat sample reached zero when the constraint ran twice.**
  The test runs again after the last pass that can re-create the condition
  (decision `0124`). The late repair chooses an existing source of the
  same width. Re-measured over 40
  modules, one per seed, at default knobs: **34.8 % -> 0.0 %** of the
  structured gates present, **0** folds in **0 of 40** modules. That is
  elimination on that corpus and not a reduction, and the test asserts
  it as such.
- **It is still α.** Substituting an operand discards nothing: the arms
  that were dead in the emitted *text* become referenced by a real
  `case` / `casez` / `for` block, so the emitted logic goes **up**. See
  [Generation by Construction](by-construction.md).
- **It decides how much of a design moves.** A net reading a folded block
  cannot move, and neither can a net reading that one. Over 4 seeds and 256
  vectors, moving nets went from 16,103 to 58,714 in `all-live` and from 7,934
  to 16,327 in `qualifiers-max`, while `default` went from 3,054 to 3,003. So it
  is on in the `structured-emission-max` preset and in three sweep profiles, and
  off by default. See [What held `all-live`
  still](non-triviality.md#what-held-all-live-still).
- **How to watch it, from ANVIL's own surfaces.** `--introspect` publishes
  `num_statically_folded_case_mux_blocks`,
  `num_statically_folded_casez_mux_blocks` and
  `num_statically_folded_for_fold_blocks` (schema `1.31`): the per-op
  count of structured gates the emitter resolves away. Raising this knob
  drives all three toward zero — that is the `258 -> 5` above, read back
  through the published metrics. They are **not** a correction of
  `num_case_mux_blocks` and its siblings, which count blocks *built* and
  stay the right number for the `case_mux_prob` monotonicity check; these
  count what the emitter then does with them. Both are derived from the
  same condition the emitter renders from, so the number and the emitted
  text cannot disagree.
- **Proven downstream by a repo-owned gate.** `tool_matrix
  --decision-operand-gate` forces the knob to `1.0` over comb-only DUTs
  biased to each structured block in turn, across the three construction
  strategies. This knob adds no construct to look for, so the gate proves
  an absence: a downstream-accepted module must hold a structured gate,
  and any statically folded gate fails the run. Measured on 36 modules
  holding 454 structured gates: 0 folded, and Verilator, both Yosys modes
  and Icarus accept all 36. With the knob at `0.0` in the same scenarios,
  the same gate fails.
- **A repair that cannot find an admissible source is reported as a skip.**
  Parent repair looks first among child-dependent signals, then among earlier
  signals in the full parent pool. The source must have the same width and
  its combinational fan-in must exclude the gate under repair. Use
  `--trace low` to read `skipped_decision_operands` in the module finalization event.
  See [Generation by Construction](by-construction.md) for the measured sample.
- Default `0.0` leaves the roll site unvisited, so the RNG stream and
  every emitted byte are unchanged.

### Slice source

- `slice_read_source_prob` — per-opportunity probability that a selectable
  `Slice` takes as its source a signal something other than a slice already
  reads, when one is wide enough. Default `0.0`.
- Why it exists: a selectable `Slice` always reads part of its source, because
  a full-width slice would be an identity. When the source is a fresh cone built
  for that slice, nothing reads its other bits, and Verilator reports them with
  `Bits of signal are not used`. A signal with a full-width reader is never
  warned, so reading one leaves nothing to report. The choice is made before the
  operand is built, so nothing is built and thrown away.
- Measured over three windows of 40 modules at default knobs, with
  `verilator --lint-only -Wall` and `scripts/dead_signal_attribution.py`:
  partial-read warnings fall from 277 to 316 down to 42 to 65. Together with
  `dynamic_decision_operand_prob = 1.0`, every `UNUSEDSIGNAL` warning falls from
  2.3 % of declared signals to 0.08 % to 0.10 %.
- **What remains.** About 95 % of slices then have a source something else
  reads. Of the rest, some sources qualified when chosen and later lost that
  reader to the cleanup passes, and a few had no qualifying source when built.
- It is rolled only when a qualifying source exists, so
  `knob_roll_attempts["slice_read_source_prob"]` counts opportunities and
  `knob_roll_fires` counts the slices that took one.
- **Proven downstream by a repo-owned gate.** `tool_matrix
  --slice-read-source-gate` forces the knob to `1.0` across the three
  construction strategies and requires an accepted module where a slice really
  took such a source. Measured on 12 modules: 35 slices took one, in 10 of the
  modules, and Verilator, both Yosys modes and Icarus accept all 12. With the
  knob off, the same gate fails.
- **Declared signals move too.** With this knob alone the generator declared
  0.2 % to 11.4 % fewer signals over those windows. Those are different designs,
  so this is not a saving and may not be a loss. Whether it costs anything the
  generator is for has not been measured, and it is one reason the knob stays
  off by default.
- Default `0.0` returns before any scan or roll, so the RNG stream and every
  emitted byte are unchanged.

### Bounded for-fold block

- `for_fold_prob` — per-emission probability of a combinational
  statically bounded `always_comb` `for`-fold block. Default `0.05`.
  The block takes one packed source bus, initializes an accumulator,
  and folds fixed-width chunks with a static trip count.
- The fold kind today is one of `xor`, `or`, `and`, or `add`.
- The trip-count range reuses `min_gate_arity` / `max_gate_arity`; the
  generated packed source width is `trip_count * chunk_width`.
- If the packed source is already a constant by emission time, the
  emitter lowers the fold to a continuous `assign` of the folded
  literal. Dynamic sources still emit the procedural bounded-loop
  surface.

### Combinational mux block

- `comb_mux_prob` — probability that a non-leaf recursion point
  becomes an M-to-1 combinational mux block (instead of an operator
  gate). Default `0.1`. Ordering: flop takes priority if it also
  rolls; comb mux takes priority over operator.
- `comb_mux_encoding_prob` — per-mux probability of the Encoded
  style (chained ternary over `Eq(sel, k)`, `ceil(log2(M))`-bit
  select bus) vs the OneHot style (M 1-bit select signals, OR of
  masked arms). Default `0.5`.
- M (arm count) range reuses the block-level `min_mux_arms` /
  `max_mux_arms` knobs (shared with flop D-muxes).
- No Q-feedback knob for comb muxes — they have no state.

### Signed scalar operations

`signed_arithmetic_prob` controls the chance of selecting a signed
operator at an ordinary scalar gate decision. The default `0.0` skips
the roll. A selected structured motif still uses its own constructor.
One-bit scalar targets choose signed less-than. Wider targets can choose
sign extension, either arithmetic shift, addition, subtraction,
multiplication or negation.

Sign extension uses a value one bit narrower than its result. Both
shifts keep the left operand width and read an unsigned amount. Signed
results remain fixed-width bit vectors for subsequent gates. A partial
rate such as `0.65` lets both signed and ordinary operations occur in
one cone. The rule applies in sequential, shuffled and interleaved
construction. [Signed operations in the IR](ir.md#authored-signed-operations)

`num_signed_gates` counts retained signed gates. `gates_by_kind` shows
the operation breakdown as `signed_resize`, `signed_lt`, `ashl`, `ashr`,
`signed_add`, `signed_sub`, `signed_mul` and `signed_neg`. Arithmetic
shifts also contribute to the constant and variable shift counts. A
design counts each emitted module definition once. For example, a top
with 14 signed gates and four instances of a four-gate child definition
has `num_signed_gates = 18`.

The [signed scalar tool gate](synthesizability.md#signed-scalar-acceptance)
checks that all eight operations survive per construction strategy.

### Guarded arithmetic operations

`guarded_arithmetic_prob` opts into guarded unsigned division,
remainder, square and cube. The scalar picker considers these operations
at result widths from two through eight bits in all three construction
strategies. It skips the roll at the default `0.0`. At eligible gate
decisions, the guarded roll runs before the signed roll. A guarded
choice selects one of its four forms uniformly.

The divisor guard changes zero to one and preserves every other defined
divisor. Squares and cubes use elaborated tables and keep the result's
low bits. `num_guarded_arithmetic_gates` sums the settled `gates_by_kind`
counts for `guarded_div`, `guarded_rem`, `square` and `cube`. Design totals
count each emitted module definition once. Knob attempts and fires count
construction choices before cleanup.

At seed 42, this four-bit run reports `num_guarded_arithmetic_gates = 6`
from three division gates and three square gates. Cleanup and the seed
determine which of the four forms remain in a single module.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-width 4 --max-width 4 \
  --guarded-arithmetic-prob 1 --metrics > .cache/scratch/guarded-arithmetic.sv
```

[Guarded unsigned arithmetic contract](ir.md#guarded-unsigned-arithmetic-contract)

The [guarded arithmetic tool gate](synthesizability.md#guarded-arithmetic-acceptance)
checks that all four operations survive in each construction strategy.

### Extended logic operators

`extended_logic_prob` selects logical connectives, negated reductions,
bitwise XNOR and case comparisons in the ordinary DUT lane. The default
`0.0` skips the selection roll. A selected one-bit gate is drawn uniformly
from the eight forms. A wider result selects bitwise XNOR. The roll
follows guarded and signed arithmetic selection and uses the `datapath`
steering category.

`num_extended_logic_gates` counts settled gates. The individual forms
appear in `gates_by_kind`. The design total counts each module definition
once, including a definition instantiated multiple times.

The following seed retains all eight forms and reports 167 gates in the
extended logic count.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-width 1 --max-width 8 --max-depth 4 \
  --extended-logic-prob 0.65 --metrics > .cache/scratch/extended-logic.sv
```

[Extended logic contracts](ir.md#extended-logic-contracts)

The [extended logic tool gate](synthesizability.md#extended-logic-acceptance)
checks that all eight kinds survive in each construction strategy.

### Enum case results

`enum_case_outputs` defaults to `false`. With it enabled, each `CaseMux`
choice builds literal result arms and a dynamic selector. The existing
`case_mux_prob` controls how often a cone selects that shape. Each retained,
concrete-width result declares an enum member for every distinct value.
Repeated arm values share one member. The zero member covers out-of-range
selectors and selectors containing X or Z in four-state simulation.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-width 4 --max-width 4 --max-depth 3 \
  --min-outputs 3 --max-outputs 3 --flop-prob 0 --comb-mux-prob 0 \
  --case-mux-prob 1 --enum-case-outputs --metrics > .cache/scratch/enum-case.sv
```

The example emits four enum results. `num_emitted_case_result_enums`
counts declarations after cleanup, and a design sums them across emitted
module definitions. `node_drivers` returns `result_declared_as_enum: true`
for the selected results.

The focused checks covered a parallel case, the matching priority chain,
one-bit results with repeated values, and a grouped design. All four passed
Verilator, both Yosys synthesis paths and Icarus. The paired simulations
matched the equivalent packed-logic declarations for all 52 four-state
input combinations across the four DUTs.

### Two-state outputs

`two_state_outputs` defaults to `false`. Set it to declare each
ordinary DUT output as `bit`, preserving its declared width. Each X or Z
bit becomes zero when assigned to that output. A parent using a child's
selected output sees the converted value. Inputs and internal
expressions keep their existing declarations, and packed aggregate
ports keep their typedefs and field types.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-inputs 2 --max-inputs 2 \
  --min-width 2 --max-width 2 --min-outputs 2 --max-outputs 2 \
  --max-depth 2 --flop-prob 0 --two-state-outputs --metrics \
  > .cache/scratch/two-state.sv
```

The example emits two declarations such as `output bit [1:0] o_0`.
`num_emitted_two_state_output_ports` counts actual declarations in both
header styles. A design counts each emitted module definition once.

[Simulation scope](synthesizability.md#differential-simulation)

### Native integer outputs

`integer_output_type` defaults to `packed`. Select one native type
to apply it to every visible ordinary output with the matching fixed
width. The emitted ports explicitly declare `unsigned`. The option
preserves the output width and existing arithmetic inside the module.

| Selection | Width | Value domain at output |
| --- | ---: | --- |
| `byte` | 8 | Two-state |
| `shortint` | 16 | Two-state |
| `int` | 32 | Two-state |
| `longint` | 64 | Two-state |
| `integer` | 32 | Four-state |

Two-state outputs convert X and Z bits to zero. A four-state
`integer` output can carry X and Z through. Widths controlled by
parameters and aggregate types retain their existing declarations.
With both options enabled, the chosen native type applies at its
eligible width and `two_state_outputs` applies to other ordinary ports.
Both ANSI and non-ANSI declarations are supported.
[IEEE 1800-2023 §§6.11.2–3](https://standards.ieee.org/ieee/1800/7743/)

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 0 --min-inputs 2 --max-inputs 2 --min-width 32 --max-width 32 --min-outputs 2 --max-outputs 2 --max-depth 1 --flop-prob 0 --integer-output-type integer --metrics > .cache/scratch/native-integer.sv
```

The example emits two declarations such as `output integer unsigned o_0`.
The metric `native_integer_output_ports_by_type` reports `{"integer": 2}`.
For a design it sums the declarations across definitions. Change the
selection to `int` to generate the same output ports with two-state
conversion.

### Direct packed-array ports

`direct_packed_array_ports` defaults to `false`. A group first needs
to be selected by `aggregate_prob` and `aggregate_array_prob`. For
packed arrays of elements wider than one bit, the option puts both
ranges directly on the port. The dimensions remain `[N-1:0][W-1:0]`,
where `N` is the group size and `W` is the common element width.
Group member 0 occupies the low `W` bits of the flattened vector.
Single-bit packed array groups keep their one-dimensional typedef.
Packed structs retain field declarations, and instantiated children
use their planned flat ports.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 7 --min-inputs 2 --max-inputs 2 --min-width 2 --max-width 2 --min-outputs 2 --max-outputs 2 --max-depth 1 --flop-prob 0 --aggregate-prob 1 --aggregate-array-prob 1 --direct-packed-array-ports --metrics > .cache/scratch/direct-array.sv
```

The example emits `input logic [1:0][1:0] mod_7_0000_in` and
`output logic [1:0][1:0] mod_7_0000_out`. The metric
`num_emitted_direct_packed_array_ports` reports two. Omit
`--direct-packed-array-ports` to emit the same array widths and
member bindings through packed typedefs. Add `--non-ansi-ports` to
place the declarations in the module body.

### Packed output unions

`packed_union_output_drives` defaults to `false`. Enable it to route
each original output assignment through a `union packed`. For a
two-bit drive, the union has these two members.

```systemverilog
union packed { logic [1:0] bits; logic signed [1:0] view; } drive_union;
assign drive_union.bits = source;
assign output_port = drive_union.view;
```

The only writer drives `bits`. The same-width assignment from `view`
preserves the bit pattern, including X and Z in a four-state output.
When the port width is parameterized, both members use that width
expression. With generate-if or generate-case output assignments,
the declaration appears in the original drive's selected branch.
[IEEE 1800-2023 §7.3.1](https://standards.ieee.org/ieee/1800/7743/)

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 7 --min-inputs 2 --max-inputs 2 --min-width 2 --max-width 2 --min-outputs 2 --max-outputs 2 --max-depth 1 --flop-prob 0 --packed-union-output-drives --metrics > .cache/scratch/output-unions.sv
```

This example emits two declarations. `num_emitted_packed_output_unions`
counts them and sums the counts across module definitions for a design.

### Elaboration-time output widths

`output_bits_width` defaults to `false`. Enable it to size each output
forwarder from a localparam whose value is `$bits(output_port)`.
The query uses the output's elaborated type, including its parameter
specialization. With `packed_union_output_drives`, the localparam
sizes both union members. The original expression still drives the
port at the same width.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 7 --min-inputs 2 --max-inputs 2 --min-width 2 --max-width 2 --min-outputs 2 --max-outputs 2 --max-depth 1 --flop-prob 0 --output-bits-width --metrics > .cache/scratch/output-widths.sv
```

The example emits two declarations using `$bits` on the two outputs.
`num_emitted_bits_width_queries` counts them. The separate
`num_emitted_clog2_width_queries` counts index widths for retained
[guarded power tables](construct-inventory.md#guarded-arithmetic-forms).
Design totals sum each query across emitted definitions.

### Package-qualified power widths

`--package-power-widths` or `"package_power_widths": true` defines the
word widths of retained guarded power tables in a package before their
module. Each concrete module with a power table emits one package.
Each distinct table width gets one `localparam int` and one qualified
reference that sets the table's entry count. Parameterized modules use
their existing width expression, and modules without power tables emit
no package.

<!-- book-test: skip — runs the local HDL generator -->
```bash
target/release/anvil --seed 0 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --max-depth 4 --flop-prob 0 --guarded-arithmetic-prob 1 --package-power-widths
```

The example defines `WIDTH_2` and `WIDTH_3` in
`mod_0_0000__anvil_power_widths`. The module uses both constants in its
table entry counts. Split and grouped output keep each package in the
same file as its module. When compilation directives are enabled, the
package shares the module's time scale and precedes its cell boundary.
[Package metrics](api-introspection.md#guarded-power-width-packages-schema-172)

### Combinational bit queries

`bit_query_prob` defaults to zero. A compatible gate choice can select
`$onehot` or `$onehot0` for a one-bit result, or `$countones` for a
two- to four-bit result. The picker chooses a count operand whose
maximum population fits the result. For example, an eight-bit
operand has a four-bit result. The other scalar feature selections
run earlier in the picker.

All three functions count known ones. X and Z contribute zero to
that count. `$onehot` is true for exactly one known one, and
`$onehot0` is true for at most one.
[IEEE 1800-2023 §20.9](https://standards.ieee.org/ieee/1800/7743/)

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-inputs 4 --max-inputs 4 --min-width 1 --max-width 4 --min-outputs 8 --max-outputs 8 --max-depth 4 --bit-query-prob 0.75 --metrics > .cache/scratch/bit-queries.sv
```

`num_bit_query_gates` counts retained queries. `gates_by_kind`
breaks the count down by name. Use `node_drivers` to see the operand
reference and result width of a particular query.

### Output assignment macros

Enable `--output-assignment-macros` or set `"output_assignment_macros": true`
to spell each generated output assignment keyword as `` `ANVIL_DUT_ASSIGN ``.
Conditional directives choose a direct expansion, a one-step alias or a
two-step alias according to the number of driven outputs modulo three.
Each expansion produces the original `assign` keyword with the same
operands. The setting consumes no random choices.

Each driven module defines its macros before the header and undefines
them after `endmodule`. Reserve the `ANVIL_DUT_ASSIGN` macro prefix for
generated HDL when supplying additional compiler definitions.
`num_emitted_output_assignment_macros` counts each written output
assignment, including both arms of an output generate construct.

<!-- book-test: skip — runs the local CLI and Icarus preprocessor -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --max-depth 2 --flop-prob 0 --output-assignment-macros \
  > .cache/scratch/output-macros.sv
iverilog -g2012 -E -o .cache/scratch/output-macros-expanded.sv \
  .cache/scratch/output-macros.sv
```

### Output assignment includes

Set `--output-assignment-include` or `"output_assignment_include": true`
to enable assignment macros and bundle their definitions in
`anvil_dut_assign.svh`. Each driven definition includes that relative
filename once. The existing conditional macro expansion and cleanup
apply to each definition.

Use `--out DIR` for file output. The CLI writes the companion header
once beside the HDL, at `DIR/anvil_dut_assign.svh` for split output or
`DIR/designs/anvil_dut_assign.svh` for grouped designs. The relative
path appears in `manifest.json` under `include_files`. Pass the header's
directory as the include search directory for Verilator and Icarus.
Yosys finds the header beside the source. MCP publishes the same relative
path under `resources.include_files` and its `validate` tool supplies the
header in its workspace.

<!-- book-test: skip — runs the local CLI and Icarus -->
```bash
bundle=.cache/scratch/dut-include
target/release/anvil --seed 42 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --max-depth 2 --flop-prob 0 --output-assignment-include --out "$bundle"
iverilog -g2012 -I "$bundle" -s mod_42_0000 -o "$bundle/check.vvp" \
  "$bundle/mod_42_0000.sv"
```

`num_emitted_output_assignment_includes` counts the emitted directives.
`num_emitted_output_assignment_macros` still counts keyword invocations.

### Module compilation directives

Set `--module-compilation-directives` or
`"module_compilation_directives": true` to wrap every generated DUT
definition. The wrapper begins with `` `resetall ``, disables implicit
nets with `` `default_nettype none ``, sets a `1ns/1ps` time scale, and
marks the definition with `` `celldefine ``. The `` `line `` directive
gives diagnostics a repository-relative logical `<module>.sv` name.

After the module, `` `endcelldefine `` closes the cell region and
`` `resetall `` restores compiler defaults. `` `default_nettype wire ``
explicitly restores the default net type. When sharing a compilation
unit, place any custom directives for following RTL after the generated
definitions. Split and grouped DUTs use the same per-definition wrapper.
`num_emitted_module_directive_blocks` counts the wrapped definitions.

<!-- book-test: skip — runs the local CLI and Icarus -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --max-depth 2 --flop-prob 0 --module-compilation-directives \
  > .cache/scratch/module-directives.sv
iverilog -g2012 -s mod_42_0000 -o .cache/scratch/module-directives.vvp \
  .cache/scratch/module-directives.sv
```

### Width parameter types

`--width-parameter-type` or `"width_parameter_type"` selects the
declaration of an existing generated width parameter. `int` is the
default. `untyped` infers the type from the decimal value. `logic`
declares a signed 32-bit packed vector. The chosen default width,
per-instance overrides and symbolic port ranges are preserved.

Enable width parameterization to generate a suitable DUT. This example
requests the `logic` declaration.

<!-- book-test: skip — runs the local CLI -->
```bash
target/release/anvil --seed 42 --min-width 2 --max-width 8 \
  --width-parameterization-prob 1 --width-parameter-type logic
```

The example declares `parameter logic signed [31:0] W = 3`.
`width_parameter_declarations_by_type` counts each emitted declaration.
The differential simulator reads the default width from each supported
declaration, including with non-ANSI ports.

### Unbased output selectors

`--unbased-output-select` or `"unbased_output_select": true` renders the
one-bit `ANVIL_OUTPUT_SELECT` as `'0` or `'1`. Use it with
`--output-generate-form if` or `case`. One driven output selects the false
arm with `'0`. Two driven outputs select the true arm with `'1`.

<!-- book-test: skip — runs the local HDL generator -->
```bash
cargo run --release -- --seed 42 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --max-depth 2 --flop-prob 0 --output-generate-form if --unbased-output-select
```

The example emits `localparam logic ANVIL_OUTPUT_SELECT = '1;`.
Direct output assignments and portless modules have no selector.
[Selector metrics](api-introspection.md#unbased-output-selectors-schema-171)

### Synthesis keep attributes

Set `--keep-gate-signal` or `"keep_gate_signal": true` to emit
`(* keep *)` on the first eligible gate declaration in each module.
Eligible declarations are module-scope wires and procedural `logic`
signals. For a cone emitted as a function, its root signal stays
eligible and the interior lives in the function scope.

The attribute asks synthesis to retain the selected signal. The
generator preserves its driver, width and use sites. The count
`num_emitted_keep_attributes` is one when a declaration receives
the attribute and zero when a definition has no eligible declaration.

<!-- book-test: skip — runs the local CLI and Yosys -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 42 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --max-depth 2 --flop-prob 0 --keep-gate-signal > .cache/scratch/keep-gate.sv
yosys -p 'read_verilog -sv .cache/scratch/keep-gate.sv; proc; select -list a:keep'
```

Yosys lists `mod_42_0000/or_0` for this example.

### Coefficient motif (linear combinations)

- `coefficient_prob` — per-op probability (when `build_cone` picks
  `Add`, `Sub`, or `Mul`) of emitting the linear-combination
  compound form instead of a standard operator. Default `0.2`.
  Shapes: Add `y = Σ sᵢ·cᵢ`, Sub `y = s1·c1 − s2·c2 − … − sn·cn`,
  Mul `y = c · s1 · s2 · … · sn`. See
  `book/src/structural-rules.md` "Roles of constants in RTL".
- `min_coefficient / max_coefficient` — strictly-positive integer
  range for the drawn coefficients. Defaults `1, 15`.

### Shift-amount motif

- `const_shift_amount_prob` — per-shift probability that `Shl`/`Shr`
  emits `value << const` / `value >> const` (constant amount) instead
  of `value << signal` (barrel shifter). Default `0.8` — real designs
  overwhelmingly use constant amounts.
- `min_shift_amount / max_shift_amount` — range for the drawn
  constant shift amount, clamped to `[0, W-1]` for a W-bit value.
  Defaults `0, 7`.
- `gate_shift_weight` — relative weight for the shifts bucket (Shl,
  Shr) in `pick_gate`. Default `1`. Shifts are disabled at width 1.

### Comparand motif

- `const_comparand_prob` — per-comparison probability the RHS is a
  constant literal instead of a recursive signal cone. Additive to
  signal-vs-signal comparisons (the default remains signal-vs-signal
  when the coin doesn't fire). Default `0.3`. LHS is always a signal.
- `min_comparand / max_comparand` — range for the constant RHS,
  clamped to `[0, 2^K - 1]` for the chosen internal operand width K.
  Defaults `0, 255`.

### Operator N-arity

- `min_gate_arity / max_gate_arity` — range for N, the arity of
  associative operators (`And`, `Or`, `Xor`, `Add`, `Mul`) when they
  are picked by `build_cone`. Each operator emission draws
  `N = rand(min_gate_arity..=max_gate_arity)` independently.
  Defaults `2, 4`. `Sub` is strictly 2-arity (not associative) and
  is not affected by this range. See Rule 14 in
  `book/src/structural-rules.md`.

### Motif mix and termination

- `constant_prob` — probability of emitting a constant terminal when
  no matching-width signal exists but a dep-bearing width-adapter
  source does. Default `0.1`. When this misses, `pick_terminal`
  adapts an existing source instead of minting a constant.
- `gate_*_weight` — relative weights for gate categories when picking
  a gate at a non-leaf recursion point. Defaults bitwise `3`, arith
  `2`, struct `1`, compare `1`, reduce `1`.
- Termination: there is no explicit `leaf_prob_growth` knob —
  `build_cone` uses a linear `depth / max_depth` ramp, forcing a leaf
  at `max_depth`.

### AST uniqueness / duplication

- `identity_mode` — coarse NodeId semantics switch:
  - `node-id` (default): NodeId means expression identity, which
    implies full factorization by definition. The factorization ladder
    is the current build's enforcement/proof-depth dial inside that
    doctrine, including the bounded semantic gate merge at `e-graph`
    and the post-drain endpoint-aware flop merge.
  - `relaxed`: disable the ladder entirely; every
    `intern_gate` / `intern_constant` call allocates a fresh
    `NodeId` even if `factorization_level` requests more.
  This is orthogonal to construction strategy. See Rule 21c.

- `factorization_level` — current-build dial along the sharing chain:
  `none → cse → operand-unique → commutative → associative →
  constant-fold → peephole → e-graph`. Default `e-graph`
  (theoretical ceiling; activates every layer implemented today)
  when `identity_mode = node-id`. Each step implies all lower
  ones. Lower rungs are weaker enforcement of the same doctrine, not a
  different definition of `node-id`. Implemented layers land
  progressively without requiring a config change. Today the `e-graph`
  rung includes a bounded semantic gate proof, not an unbounded solver:
  up to 12 endpoint-support bits and only while the candidate cone fits
  its node/work budget. See Rule 21c.

- `max_ast_instances` — maximum number of times a given AST
  (`(op, operands, width)` for gates, `(width, value)` for
  constants) may be materialised as a named node in one module.
  Default `1` = strict uniqueness (construction-time CSE). See
  Rule 21 in `book/src/structural-rules.md`. Values:
  - `1` (default): one AST = one node. No `eq_0` / `eq_9` computing
    the same thing.
  - `K > 1`: up to K copies of the same AST before callers are
    routed to the last-created instance.
  - `u32::MAX`: effectively disables dedup.

- `mux_arm_duplication_rate` — equal-branch mux policy, range
  `[0.0, 1.0]`. During mux assembly, `0.0` (default) simplifies
  `s ? x : x` to `x`. Positive values, including `0.5`, keep the
  ternary at that step. `1.0` also permits equal branches in generic
  mux construction. See [Structural Rules](structural-rules.md) Rule 22.

- `operand_duplication_rate` (`--operand-duplication-rate`) — repeated
  `Add`/`Mul` operand policy, with range `[0.0, 1.0]` and default `0.0`.
  At effective factorization level `operand-unique` and above, values below
  `1.0` require distinct operands. For example, `0.5` keeps the same check as
  `0.0`. Set `1.0` to allow shapes like `x + x` and `x * x`.
  At weaker levels, direct gates can repeat operands at any setting. See
  [Structural Rules](structural-rules.md) Rules 8 and 21c.

### SystemVerilog version target

- `sv_version` (`--sv-version <2012|2017|2023>`) — the IEEE 1800
  standard the emitter targets, a **valid-by-construction capability
  gate**. It is orthogonal to `identity_mode` / `factorization_level`
  (which decide *what logic* is built and shared); `sv_version` decides
  *which standard's syntax* the emitter is allowed to use.

  Two construction-time effects, both rules-first (no
  generate-then-filter):

  - **Down-gating (a guarantee).** Targeting a lower standard, the
    emitter never emits a construct introduced by a newer one, so output
    is valid for a tool or flow pinned to that standard.
  - **Up-opting (the stress value).** Targeting a higher standard, the
    generator *may* deliberately emit that standard's distinctive
    synthesizable constructs — each gated at construction time on
    `target >= that_standard`, default-off, and proven downstream-clean in
    the matching tool standard mode before it is enabled. **The first
    up-opt now ships:** see `soft_union_slice_prob` below (a heterogeneous-
    width IEEE 1800-2023 `union soft` overlay).

- `soft_union_slice_prob` — the **first version-distinctive up-opt**
  (decision `0010`). Probability, per *proper low-bits* slice
  (`a[hi:0]` over a wider source), that ANVIL renders it through an
  internal IEEE 1800-2023 `union soft` overlay

  ```systemverilog
  wire [3:0] slc;
  union soft { logic [7:0] w; logic [3:0] n; } slc__u;
  assign slc__u.w = a;     // write the wide member
  assign slc = slc__u.n;   // read the narrow member == a[3:0]
  ```

  instead of the plain `assign slc = a[3:0];`. It is genuinely 2023
  (heterogeneous-width packed-union members are legal *only* as
  `union soft`, IEEE 1800-2023 §7.3.1 — a plain packed union requires
  equal-width members) and **behaviour-preserving** (packed-union members
  are LSB-aligned, so `slc__u.n == a[3:0]`). It fires only when **both**
  `soft_union_slice_prob > 0.0` **and** the target permits 2023; below
  2023 a marked slice **down-gates** to the plain `a[3:0]`. `default =
  0.0` ⇒ byte-identical. Verilator accepts it under `--language
  1800-2023`; Yosys/Icarus have no 1800 selector and reject the syntax, so
  they are a recorded no-op for this construct.

  **Default `2012` is the honest floor.** ANVIL's entire *default* emitted
  subset (`logic` / `always_ff` / `always_comb` / `case` / `casez` /
  `for` / packed `struct` / packed arrays / `typedef` / `localparam`) is
  valid in IEEE 1800-2012, so the default reproduces today's output
  byte-for-byte. With every up-opt knob off (the default), **all three
  targets emit byte-identical SystemVerilog** (down-gating removes
  nothing). Output diverges across targets *only* once an up-opt knob
  (today: `soft_union_slice_prob`) fires **and** the target is high enough
  — and then only for that higher target. The `sv_version` knob is
  surfaced in `--dump-config` and the `--introspect` document
  (introspection schema `1.2`).

  **Per-version downstream acceptance is proven, not assumed.** The
  repo-owned `tool_matrix --sv-version-gate` sweeps all three targets
  over a focused corpus (a combinational e-graph leaf, a sequential
  motif leaf, and a recursive depth-2 hierarchy design per version) and
  runs **Verilator in the matching `--language 1800-20xx` standard
  mode** plus Yosys `-sv`, failing on any coverage gap unless every
  target's corpus is accepted in its matching mode
  (`saw_sv_version_<year>_targeted_acceptance`). The same gate also
  carries the **up-opt scenario** (`SV-VERSION-TARGETING.3b.2b`): a
  slice-heavy 2023-targeted leaf with `soft_union_slice_prob = 1.0` that
  genuinely emits the IEEE 1800-2023 `union soft` overlay. Because
  Yosys/Icarus reject the `union soft` syntax, that scenario runs
  **Verilator-only** (Yosys/Icarus are a recorded no-op, decision
  `0010`) and lights the dedicated `saw_sv_version_2023_soft_union_upopt`
  fact, which requires only matching-mode Verilator acceptance of a
  *genuinely emitted* overlay. Banked clean at
  `anvil-sv-version-gate-upopt-r1` (10 scenarios / 20 units /
  `coverage_gaps = []` / Verilator 20/0 / Yosys 18/0 both modes — the
  up-opt scenario's two modules are the Yosys no-op).

### Structured emission

- `function_emit_prob` (the `--function-emit-prob` CLI flag since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`, or `--config` JSON; default `0.0` ⇒
  byte-identical; validated `0.0..=1.0`) — the **first richer-structured
  emission surface** (decision `0012`). Probability, per *qualifying*
  combinational `Gate`, that anvil re-renders it as a
  `function automatic` of its direct operands instead of an inline
  `assign`:

  ```systemverilog
  function automatic logic [3:0] add_0__f(input logic [3:0] a0, input logic [3:0] a1);
      add_0__f = a0 + a1;
  endfunction
  ...
  assign add_0 = add_0__f(i_1, casez_mux_0);   // was: assign add_0 = i_1 + casez_mux_0;
  ```

  It is an **emit-time projection** of an already-valid cone — the call
  evaluates to exactly the inline expression, so it is
  **behaviour-preserving** and adds no new IR truth (the
  `soft_union_slice_prob` / `aggregate_prob` precedent). Selection is
  rules-first at construction time (no generate-then-filter). The first
  cut wraps a **single gate over its direct operands** (zero
  sharing/scoping hazard); structured selectors (`case` / `casez` /
  `for`-fold) and `Slice` are **excluded** and still emit inline (a
  full-width `Slice` param trips `-Wall UNUSEDSIGNAL`; nothing is
  retired). Combinational only — a flop `Q` is a leaf parameter, never
  recursed through. `default = 0.0` ⇒ byte-identical. Surfaced via the
  `num_emitted_combinational_functions` metric in `--introspect` (schema
  `1.8`). Proven downstream-clean by the repo-owned
  `tool_matrix --function-emit-gate` (Verilator + both Yosys modes +
  Icarus; `saw_combinational_function_emit`). See
  [Structured Emission Surfaces](structured-emission.md) for the full
  walk-through.
- `generate_loop_emit_prob` (the `--generate-loop-emit-prob` CLI flag since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`, or `--config` JSON; default `0.0` ⇒
  byte-identical; validated `0.0..=1.0`) — the **second richer-structured
  emission surface**
  (decision `0013`). Probability, per *qualifying* `{N{x}}` replication,
  that anvil re-renders it as a single-level `generate for` loop instead
  of an inline `assign`:

  ```systemverilog
  genvar concat_0__gi;
  generate
      for (concat_0__gi = 0; concat_0__gi < 5; concat_0__gi = concat_0__gi + 1) begin : concat_0__gen
          assign concat_0[concat_0__gi] = slice_0;   // was: assign concat_0 = {5{slice_0}};
      end
  endgenerate
  ```

  It is an **emit-time projection** of an already-valid replication — the
  unrolled loop is exactly `{N{x}}`, so it is **behaviour-preserving** and
  adds no new IR truth (the `function_emit_prob` precedent). Selection is
  rules-first at construction time. A replication qualifies when it is a
  `Concat` of `N ≥ 2` operands that are all the **same** signal, of any
  lane width `LW ≥ 1` (⇒ result width `N·LW`). A **1-bit lane** renders
  `<wire>[gi] = x`; a **wider lane** renders the indexed part-select
  `<wire>[gi*LW +: LW] = x` (the **fourth** surface, decision `0015`) —
  both unroll byte-faithfully to `{N{x}}`; nothing retired. Mutually
  exclusive with `function_emit_prob` on a gate.
  Combinational only. `default = 0.0` ⇒ byte-identical. Surfaced via the
  `num_emitted_generate_loops` metric in `--introspect` (schema `1.9`).
  Proven downstream-clean by the repo-owned
  `tool_matrix --generate-loop-gate` (Verilator + both Yosys modes +
  Icarus; `saw_generate_loop_emit`). See
  [Structured Emission Surfaces](structured-emission.md) for the full
  walk-through.

- `inline_genvar` (`--inline-genvar`, default `false`) places the iterator
  declaration in each selected single-level or nested generate loop header.
  The loop probabilities still select which replications use a loop. See
  [Inline genvar declarations](structured-emission.md#inline-genvar-declarations).
- `bare_generate` (`--bare-generate`, default `false`) omits the region
  delimiters around selected DUT replication loops and output generate
  forms. See [Optional region delimiters](structured-emission.md#optional-region-delimiters).

- `task_emit_prob` (the `--task-emit-prob` CLI flag since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`, or `--config` JSON; default `0.0` ⇒
  byte-identical; validated `0.0..=1.0`) — the **third richer-structured
  emission surface** (decision `0014`). Probability, per *qualifying*
  combinational gate (the **same candidate set as `function_emit_prob`**),
  that anvil re-renders it as a combinational `task automatic` called from
  `always_comb` instead of an inline `assign`:

  ```systemverilog
  task automatic shr_0__t(output logic [3:0] o, input logic [3:0] a0, input logic [1:0] a1);
      o = a0 >> a1;
  endtask
  logic [3:0] shr_0__tv;
  always_comb shr_0__t(shr_0__tv, i_2, 2'h3);
  assign shr_0 = shr_0__tv;   // was: assign shr_0 = i_2 >> 2'h3;
  ```

  It is the `function_emit_prob` single-gate projection expressed as a
  *procedural* `task` (an `output` arg written from `always_comb`) rather
  than a value-returning `function` — an **emit-time projection** of an
  already-valid gate, so it is **behaviour-preserving** and adds no new IR
  truth. The task writes a local `<wire>__tv` var and a passthrough
  `assign` drives the gate's net (the output-var form — only the gate's own
  drive changes). Selection is rules-first at construction time; structured
  selectors and `Slice` are excluded (the `function_emit_prob` reasons),
  nothing retired. The emit-projections are mutually exclusive on a
  gate — the task pass runs after `function_emit` and `generate_loop` and
  skips already-marked gates, and the projections after it skip its own.
  Combinational only. `default = 0.0` ⇒ byte-identical. Surfaced via the
  `num_emitted_combinational_tasks` metric in `--introspect` (schema
  `1.10`). Proven downstream-clean by the repo-owned
  `tool_matrix --task-emit-gate` (Verilator + both Yosys modes + Icarus;
  `saw_combinational_task_emit`). See
  [Structured Emission Surfaces](structured-emission.md) for the full
  walk-through.

- `cone_function_emit_prob` (the `--cone-function-emit-prob` CLI flag since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`, or `--config` JSON, like
  `function_emit_prob` / `generate_loop_emit_prob` / `task_emit_prob`; default
  `0.0` ⇒ byte-identical; validated `0.0..=1.0`) — the **fifth richer-structured
  emission surface** (decision `0016`). Probability, per *qualifying*
  combinational **cone** (a root gate plus the chain of interior gates feeding
  it), that anvil re-renders the whole cone as one multi-statement `function
  automatic` over the cone's boundary leaves instead of an inline per-gate
  `assign` chain:

  ```systemverilog
  function automatic logic [3:0] sub_0__cf(input logic [3:0] a0, input logic [3:0] a1, input logic [3:0] a2);
      logic [3:0] xor_0;        // one local per absorbed interior gate
      xor_0 = a0 ^ a2;
      sub_0__cf = a1 - xor_0;   // return the root
  endfunction
  assign sub_0 = sub_0__cf(i_1, i_2, i_3);   // was: xor_0 = i_1 ^ i_3; sub_0 = i_2 - xor_0;
  ```

  It **deepens** the single-gate `function_emit_prob` projection from one gate
  to a whole cone, so it has its **own** knob — the shipped single-gate surface
  stays byte-identical (reusing `function_emit_prob` was rejected). The body is
  a topologically-ordered sequence of function-locals (one per interior gate,
  constants folded inline) returning the root, so it is **behaviour-preserving**
  and adds no new IR truth. An interior gate is absorbed only when it is
  **used exactly once** in the module (so suppressing its module wire + inline
  assign is safe); a multi-use gate stays a boundary parameter. Selection is
  rules-first at construction time; `Slice` / structured selectors are excluded.
  The emit-projections are mutually exclusive on a gate — the cone
  pass runs after all four and never roots or absorbs an already-marked gate,
  and the projections after it skip its own marks.
  Combinational only. `default = 0.0` ⇒ byte-identical. Surfaced via the
  `num_emitted_cone_functions` metric in `--introspect` (schema `1.11`). Proven
  downstream-clean by the repo-owned `tool_matrix --cone-function-gate`
  (Verilator + both Yosys modes + Icarus; `saw_cone_function_emit`). See
  [Structured Emission Surfaces](structured-emission.md) for the full
  walk-through.

- `multi_output_task_emit_prob` (the `--multi-output-task-emit-prob` CLI flag, or
  `--config` JSON, like `task_emit_prob` / `cone_function_emit_prob`; default
  `0.0` ⇒ byte-identical; validated `0.0..=1.0`) — the **sixth richer-structured
  emission surface** (decision `0025`). Probability, per ungrouped *qualifying*
  combinational gate (the same candidate set as `task_emit_prob`), that anvil makes
  it the leader of a **co-supported group** (`k >= 2`, up to 8 members) — greedily
  admitting each further qualifying gate that **shares a non-constant operand** with
  some current member and is **fan-in-independent** of every member — and co-emits
  the whole group as **one** multi-output `task automatic` with a **deduplicated**
  input list instead of the inline `assign`s:

  ```systemverilog
  task automatic xor_0__mt(output logic [3:0] o0, output logic [3:0] o1, input logic [3:0] a0, input logic [3:0] a1);
      o0 = a0 ^ a1;   // xor_0 = i_1 ^ i_2
      o1 = ~a1;        // not_0 = ~i_2  (the shared operand i_2 is the single formal a1)
  endtask
  logic [3:0] xor_0__mtv;
  logic [3:0] not_0__mtv;
  always_comb xor_0__mt(xor_0__mtv, not_0__mtv, i_1, i_2);
  assign xor_0 = xor_0__mtv;   // was: assign xor_0 = i_1 ^ i_2;
  assign not_0 = not_0__mtv;   // was: assign not_0 = ~i_2;
  ```

  It **generalizes** the single-gate `task_emit_prob` projection from one `output`
  to several, so it has its **own** knob — the shipped single-gate surface stays
  byte-identical (reusing `task_emit_prob` was rejected). A shared non-constant
  operand becomes one input formal feeding multiple outputs (the "co-supported
  sink"); a shared *constant* folds inline (never a formal).

  The
  **fan-in-independence** rule is the soundness condition — co-emitting a member
  that lies in another's fan-in would close a combinational cycle through the
  shared `always_comb` call; each new member is checked against **every** member, so
  the group is cycle-free at any size. Members keep their module wires (co-equal
  roots, not absorbed).

  Selection is rules-first at construction time; the group
  grows greedily from the leader up to the 8-member cap (the first cut shipped a
  pair; `k > 2` is now delivered). The emit-projections
  are mutually exclusive on a gate — this pass runs
  after the single-gate `task` and before the cone `function`. Combinational only.
  `default = 0.0` ⇒ byte-identical.

  Surfaced via the
  `num_emitted_multi_output_tasks` metric in `--introspect` (schema `1.14`). Proven
  downstream-clean by the repo-owned `tool_matrix --multi-output-task-gate`
  (Verilator + both Yosys modes + Icarus; `saw_multi_output_task_emit`). See
  [Structured Emission Surfaces](structured-emission.md) for the full
  walk-through.

- `mux_if_emit_prob` (the `--mux-if-emit-prob` CLI flag, or `--config` JSON, like
  `task_emit_prob` / `cone_function_emit_prob`; default `0.0` ⇒ byte-identical;
  validated `0.0..=1.0`) — the **seventh richer-structured emission surface**
  (decision `0027`), and the lane's **first procedural-conditional** shape.
  Probability, per qualifying 2:1 `Mux` gate (a `GateOp::Mux` with a one-bit
  selector, not already marked by one of the six sibling projections), that anvil
  re-expresses its continuous-assign ternary `assign <wire> = (sel) ? (a) : (b);` as a
  procedural `always_comb` `if`/`else` block writing a `<wire>__cv` output var, the
  net driven from it by a passthrough `assign`:

  ```systemverilog
  logic [3:0] mux_0__cv;
  always_comb begin
      if (slice_0) mux_0__cv = 4'hf;   // sel == 1 ⇒ a
      else mux_0__cv = 4'h0;            // sel == 0 ⇒ b
  end
  assign mux_0 = mux_0__cv;            // was: assign mux_0 = (slice_0) ? (4'hf) : (4'h0);
  ```

  It is the third surface's output-var + passthrough mechanism, but a bare
  `always_comb` `if`/`else` rather than a `task` call — a genuinely new procedural
  shape (no surface emits one; the `Mux` is a continuous-assign ternary,
  `CaseMux`/`CasezMux` are `case`/`casez`). It has its **own** knob so the shipped
  surfaces stay byte-identical (reusing `task_emit_prob`/`function_emit_prob` was
  rejected). The `if`/`else` writes the gate's exact value, so the projection is
  behaviour-preserving; the net stays a net (only its drive changes — minimal blast
  radius). The emit-projections are
  mutually exclusive on a gate — this pass runs **after** `cone_function`, so
  it only excludes gates a projection before it marked; the three projections
  after it exclude its own. No new IR node / no new computed truth. Combinational only.
  `default = 0.0` ⇒ byte-identical. Surfaced via the `num_emitted_mux_if_blocks`
  metric in `--introspect` (schema `1.15`). Proven downstream-clean by the repo-owned
  `tool_matrix --mux-if-gate` (Verilator + both Yosys modes + Icarus;
  `saw_mux_if_emit`). See
  [Structured Emission Surfaces](structured-emission.md) for the full walk-through.
- `case_mux_if_emit_prob` (the `--case-mux-if-emit-prob` CLI flag, or `--config` JSON,
  like `mux_if_emit_prob`; default `0.0` ⇒ byte-identical; validated `0.0..=1.0`) — the
  **eighth richer-structured emission surface** (decision `0028`), and the lane's
  **first N-way procedural priority chain**. Probability, per qualifying
  dynamic-selector `CaseMux` gate (a `GateOp::CaseMux` whose selector operand is *not* a
  constant, with at least one arm, not already marked by one of the seven sibling
  projections), that anvil re-expresses its parallel `always_comb case` body as an
  `if`/`else if` priority chain over the same operand refs:

  ```systemverilog
  always_comb begin
      if (slice_0 == 1'd0) case_mux_0 = 4'h5;       // was: case (slice_0)
      else if (slice_0 == 1'd1) case_mux_0 = 4'ha;  //          1'd0: …; 1'd1: …;
      else case_mux_0 = 4'h0;                        //          default: …
  end                                                //      endcase
  ```

  It is **simpler than the seventh surface**: a `CaseMux` is *already* an
  `always_comb`-written `logic` var, so it needs **no** `<wire>__cv` output var +
  passthrough — only the block *body* swaps `case … endcase` → `if … else if`. Because
  the `case` labels are distinct constants by construction (arm `i` ⇒ label `SW'd{i}`),
  at most one equality is true, so the priority chain selects the same arm as the
  parallel `case` and the trailing `else` covers exactly the `default` —
  behaviour-preserving by construction.

  A **constant-selector** `CaseMux` (statically
  collapsed to a continuous `assign`) and a `CasezMux` (masked `casez` wildcards — the
  recorded follow-up) are **not** candidates. It has its **own** knob so the shipped
  surfaces stay byte-identical (reusing `mux_if_emit_prob` was rejected). The
  emit-projections are mutually exclusive on
  a gate — this pass runs **after** `mux_if`, and `casez_mux_if` and
  `nested_generate_loop` run after it. No new IR node / no new computed truth.

  Combinational
  only. `default = 0.0` ⇒ byte-identical. Surfaced via the
  `num_emitted_case_mux_if_chains` metric in `--introspect` (schema `1.16`; exact because
  constant-selector `CaseMux` is excluded). Proven downstream-clean by the repo-owned
  `tool_matrix --case-mux-if-gate` (Verilator + both Yosys modes + Icarus, **metric-keyed**
  `saw_case_mux_if_emit` — this surface emits no new identifier token). See
  [Structured Emission Surfaces](structured-emission.md) for the full walk-through.
- `casez_mux_if_emit_prob` (the `--casez-mux-if-emit-prob` CLI flag, or `--config` JSON,
  like `case_mux_if_emit_prob`; default `0.0` ⇒ byte-identical; validated `0.0..=1.0`) — the
  **ninth richer-structured emission surface** (decision `0029`), and the lane's **first
  masked priority chain**. It **generalizes the eighth surface** from the bare-equality
  `CaseMux` to the wildcard `CasezMux`. Probability, per qualifying dynamic-selector
  `CasezMux` gate (a `GateOp::CasezMux` whose selector operand is *not* a constant, with at
  least one arm, not already marked by one of the eight sibling projections), that anvil
  re-expresses its parallel `always_comb casez` body as a **masked** `if`/`else if` priority
  chain over the same operand refs:

  ```systemverilog
  always_comb begin
      if ((slice_0 & 2'h2) == 2'h0) casez_mux_0 = 4'hd;       // was: casez (slice_0)
      else if ((slice_0 & 2'h2) == 2'h2) casez_mux_0 = 4'h9;  //          2'b0?: …; 2'b1?: …;
      else casez_mux_0 = 4'h0;                                 //          default: …
  end                                                          //      endcase
  ```

  The wildcard forces the mask: each arm compares only its **care** bits
  (`care_mask = ~wildcard_mask`, `value_masked = pattern & care_mask`), since a `casez` arm
  `2'b0?` ignores the `?` bit. Because anvil builds `casez` patterns with one wildcard bit per
  arm and non-overlapping care patterns, at most one masked equality is true, so the chain
  selects the same arm as the parallel `casez` and the trailing `else` covers exactly the
  `default` — behaviour-preserving by construction.

  Like the eighth surface it is **simpler
  than the seventh**: a `CasezMux` is *already* an `always_comb`-written `logic` var, so it
  needs **no** `<wire>__cv` output var + passthrough — only the block *body* swaps `casez …
  endcase` → masked `if … else if`. A **constant-selector** `CasezMux` (statically collapsed
  to a continuous `assign`) and the bare-equality `CaseMux` (owned by the eighth surface) are
  **not** candidates.

  It has its **own** knob so the shipped surfaces stay byte-identical
  (reusing `case_mux_if_emit_prob` was rejected). The ten emit-projections (`function_emit` /
  `generate_loop` / `task_emit` / `multi_output_task` / `cone_function` / `soft_union` /
  `mux_if` / `case_mux_if` / `casez_mux_if` / `nested_generate_loop`) are mutually exclusive on a
  gate — this pass runs after the eight before it, and `nested_generate_loop` runs last of all.
  No new IR node / no new computed truth.

  Combinational only. `default = 0.0` ⇒
  byte-identical. Surfaced via the `num_emitted_casez_mux_if_chains` metric in `--introspect`
  (schema `1.17`; exact because constant-selector `CasezMux` is excluded). Proven
  downstream-clean by the repo-owned `tool_matrix --casez-mux-if-gate` (Verilator + both Yosys
  modes + Icarus, **metric-keyed** `saw_casez_mux_if_emit` — this surface emits no new
  identifier token). See
  [Structured Emission Surfaces](structured-emission.md) for the full walk-through.

- `nested_generate_loop_emit_prob` (the `--nested-generate-loop-emit-prob` CLI flag, or
  `--config` JSON; default `0.0` ⇒ byte-identical; validated `0.0..=1.0`) — the **tenth
  richer-structured emission surface** (decision `0105`). Probability, per *qualifying* `{K{x}}`
  replication, that anvil re-renders it as a **two-level (nested) `generate for`** — a `for`
  inside a `for`, with two `genvar`s and hierarchical block names — instead of an inline
  `assign`:

  ```systemverilog
  genvar concat_0__ngi;
  genvar concat_0__ngj;
  generate
      for (concat_0__ngi = 0; concat_0__ngi < 2; concat_0__ngi = concat_0__ngi + 1) begin : concat_0__ngen
          for (concat_0__ngj = 0; concat_0__ngj < 2; concat_0__ngj = concat_0__ngj + 1) begin : concat_0__ngen_inner
              assign concat_0[concat_0__ngi*2 + concat_0__ngj] = eq_0;   // was: assign concat_0 = {4{eq_0}};
          end
      end
  endgenerate
  ```

  **The candidate rule factors the count, it does not look for a nested source.** A replication
  qualifies when it is `generate_loop_emit_prob`'s candidate *and* its count `K` factors as `A·B`
  with `A, B ≥ 2`; the factor pair is the **balanced** one (`4 → 2·2`, `12 → 3·4`). A **prime**
  `K` has no two-level rendering and is not a candidate. Looking for a replication *of* a
  replication was the original design and was superseded on measurement — that shape is **0 of
  3,789** emitted replications, where a composite count covers **264 of 595** in the flat lane,
  and the emitted text is the same construct either way. The body has the second surface's two
  forms: `<wire>[ngi*B + ngj]` for a 1-bit lane, `<wire>[ngi*(B·LW) + ngj*LW +: LW]` for `LW > 1`.

  **This knob and `generate_loop_emit_prob` share one candidate pool**, which is the only
  load-bearing sibling exclusion in the lane: this pass runs **last** of the ten, so a replication
  the single-level pass already claimed is not also nested. With both at `1.0` the single-level
  pass, rolling first, takes most of the pool — raise this one alone to see the nested form.

  Combinational only; Phase-5 `param_env` modules are out of scope. `default = 0.0` ⇒
  byte-identical. Surfaced via the `num_emitted_nested_generate_loops` metric in `--introspect`
  (schema `1.30`), deliberately a **separate** key from `num_emitted_generate_loops` — the two
  passes mark disjoint gates and one count could not say which surface fired. Proven
  downstream-clean by the repo-owned `tool_matrix --nested-generate-loop-gate` (Verilator + both
  Yosys modes + Icarus, **metric-keyed** `saw_nested_generate_loop_emit` — a nested block contains
  the same `generate` keyword the single-level surface is detected by, so a text predicate would
  light each surface's fact from the other's output). See
  [Structured Emission Surfaces](structured-emission.md) for the full walk-through.

### Case-qualifier knobs

Use `--if-chain-qualifier` or `"if_chain_qualifier"` to qualify eligible
procedural case-mux chains. Its default is `none`, and selection uses
the retained conditions without consuming an RNG draw.
[Qualifiers on procedural if chains](structured-emission.md#qualifiers-on-procedural-if-chains)

Not emit-projections. These two **decorate** a rendering instead of replacing one: they
prefix an IEEE 1800-2017 §12.5.3 keyword onto the `case` / `casez` statement a
dynamic-selector `CaseMux` / `CasezMux` already emits, leaving every other byte unchanged
(decision `0044`). They live in their own `qualifiers`
[steering category](#from-measuring-rolls-to-steering-them) rather than `emission`, because a qualifier
claims only the gates the ten projections *declined* — the two families are
anti-correlated, so pooling them would make one `--steer` key average a self-cancelling
mixture.

- `unique_case_prob` — prefix `unique`, which asserts **FULL and PARALLEL** (some
  `case_item` matches, and no two match).
- `priority_case_prob` — prefix `priority`, which asserts **FULL** only, with first-match
  semantics.

Both default `0.0` ⇒ byte-identical, and both are rolled **once per candidate gate** by one
pass that runs **last**, after every emit-projection. Shared properties worth knowing:

- **A qualifier is an assertion, so it is only emittable because both properties are free
  from the generator**: the emitter writes a `default:` arm for every `CaseMux`/`CasezMux`
  that renders as a statement (⇒ FULL), and arm labels are distinct by construction — the
  sequential integers `0..N-1` for `case`, and `casez` patterns built with one don't-care
  bit and distinct care-values (⇒ PARALLEL). Both are asserted over real generated output by
  a property test with firing negative controls.
- **Candidates exclude two classes**, which is what keeps the metrics exact: a
  **constant-selector** gate (statically collapsed to a continuous `assign`, so there is no
  `case` statement to qualify) and a gate already claimed by `case_mux_if` / `casez_mux_if`
  (it renders as an `if`/`else if` chain, which has **no `case` keyword to prefix**). That
  second one is the only **non-vacuous** sibling exclusion in the whole lane.
- **`unique` is rolled first, and a gate it claims is not rolled for `priority`.** So each
  knob's recorded fires equal its metric exactly, and the two metrics sum to the number of
  qualified statements. With both at `1.0`, `priority` reports *no attempts* rather than a
  `0/0` rate — which is why the gate runs one scenario per qualifier.
- Surfaced via the `num_emitted_unique_cases` / `num_emitted_priority_cases` metrics in
  `--introspect` (schema `1.28`). Proven downstream-clean by the repo-owned `tool_matrix
  --case-qualifier-gate`, whose tool plan is **per qualifier**: `priority` runs Verilator +
  both Yosys modes + Icarus; `unique` runs Verilator + both Yosys, with Icarus a recorded
  accepting no-op (it exits `0` but prints `vvp.tgt sorry: Case unique/unique0 qualities are
  ignored.` per block). Yosys reports **identical cell counts** either way — the
  synthesis-side statement that an assertion which holds gives the synthesizer no new
  freedom.

See [Structured Emission Surfaces](structured-emission.md#a-different-kind-of-thing-case-qualifiers)
for the full walk-through, including the strip-the-token-and-`diff` proof.

### Hierarchy knobs (Phase 4+)

- `hierarchy_depth` — legacy exact hierarchy-depth knob. Today `0`
  keeps the leaf-only lane and `1` selects the legacy exact wrapper
  lane.
- `num_leaf_modules` — size of the pre-generated child library for the
  legacy exact depth-1 wrapper lane.
- `num_child_instances` — instantiated child count for the legacy exact
  depth-1 wrapper lane. Default `0` preserves the legacy exact-once
  behavior ("instantiate every generated leaf definition once"). Values
  below `num_leaf_modules` under-instantiate the library; larger values
  reuse child definitions.
- `min_hierarchy_depth`, `max_hierarchy_depth` — bounded recursive
  hierarchy depth range. In the current slice, ANVIL keeps every leaf
  depth inside `[min:max]` and can now mix shallow and deep branches in
  one tree when the interval is open and the structure allows it.
- `min_child_instances_per_module`,
  `max_child_instances_per_module` — bounded recursive child-instance
  range for each non-leaf module.
- `child_instances_per_depth` — optional repeated override keyed by
  parent depth (`DEPTH=MIN:MAX`). This layers on top of the bounded
  recursive fallback range, so depth `0` can be forced to one
  branching profile while depth `1` uses another.
- `hierarchy_child_source_mode` — explicit child-sourcing mode for both
  hierarchy lanes. `library` keeps a reusable child-definition pool.
  The current `on-demand` slice synthesizes one profiled child
  definition per planned instance slot against a parent-planned exact
  data-interface profile. Control ports stay structural and are not
  part of that profile.
- `hierarchy_sibling_route_prob` — probability that later child data
  inputs bind from earlier sibling instance outputs instead of always
  binding from parent-boundary inputs. When
  `hierarchy_parent_cone_instance_prob` also fires, the direct
  unregistered route can allocate a helper child and bind from its
  output instead. Range `[0.0, 1.0]`. Default `0.35`. Direct sibling
  routing is combinational.
- `hierarchy_registered_sibling_route_prob` — probability that later
  child data inputs bind through a local parent flop. The default D
  source is an earlier sibling instance output. Once earlier parent
  flops exist from prior registered sibling routes, later routes can
  also use an earlier parent-local Q as the D source, creating a
  multi-stage registered sibling chain. When
  `hierarchy_parent_cone_instance_prob` also fires, the D source can be
  a helper instance output instead. Range `[0.0, 1.0]`. Default `0.0`,
  so the registered child-to-child axis is opt-in and remains distinct
  from the direct combinational sibling route.
- `hierarchy_registered_child_input_cone_prob` — probability that
  later child data inputs bind through parent-local combinational logic
  over already-available parent sources and then one local parent flop.
  Those sources can include parent data inputs, earlier sibling
  outputs, and earlier parent-side route gates. When parent data inputs
  and sibling outputs are both live, this route can mix both supports
  in the flop D cone. When earlier parent flops are live, later routes
  can also chain through those Qs before allocating the next parent
  flop. When `hierarchy_parent_cone_instance_prob` also fires, the D
  cone can include a parent-cone helper output. Range `[0.0, 1.0]`.
  Default `0.0`, so the registered parent-composed route is opt-in and
  remains distinct from direct registered sibling routing.
- `hierarchy_child_input_cone_prob` — probability that a child data
  input binds through a parent-local combinational cone instead of a
  direct parent-port or sibling-output route. The cone may use
  already-available parent sources: parent data inputs, earlier sibling
  instance outputs, and earlier parent-side route gates. When
  `hierarchy_parent_cone_instance_prob` and `hierarchy_parent_flop_prob`
  both fire, a required helper source can be registered into
  parent-local state first and then consumed by the parent-composed
  child-input logic. Range `[0.0, 1.0]`. Default `0.35`.
- `hierarchy_parent_cone_instance_prob` — probability that a
  parent-composed child-input cone, direct sibling route, direct
  registered sibling route, registered child-input D cone, or
  parent-output cone instantiates one helper child as an internal
  parent-cone source. The helper is separate
  from planned child slots, and its outputs can feed later child inputs
  or parent outputs through parent logic or one parent-local flop.
  Parent-output cones can consume helper sources directly or, when
  `hierarchy_parent_flop_prob` is enabled, through parent-local state.
  Parent-composed child-input cones can also consume a helper source
  through parent-local state while keeping the final child binding
  unregistered parent logic.
  Range `[0.0, 1.0]`. Default `0.0`, so helper instantiation is opt-in.
- `max_parent_cone_instances_per_module` — maximum number of helper
  child instances one hierarchy parent may instantiate as parent-cone
  sources. Default `1` preserves the first helper slice; `0` disables
  helper insertion even when `hierarchy_parent_cone_instance_prob`
  fires. In recursive designs this is a per-parent budget, so the
  hierarchy-wide helper count can exceed this value across multiple
  internal modules.
- `hierarchy_parent_flop_prob` — probability that parent-side hierarchy
  cones may emit local parent flops. This applies to parent output
  cones, parent-output helper routes, and parent-composed child-input
  cones. Range `[0.0, 1.0]`.
  Default `0.0`, so hierarchy remains combinational unless state is
  explicitly requested.
- `hierarchy_module_dedup` — opt-in `bool`, default `false`. When
  `true`, the generator runs the post-finalisation module-dedup pass
  (`src/ir/dedup.rs`) after `generate_design` has assembled and
  finalised every `Module`. The pass groups `Design::modules` by their
  canonical local signatures, resolved child definitions and instance
  parameter bindings. It keeps one survivor per
  group (the lexicographically-smallest module name; the top module is
  never merged away), rewrites every `Instance.module` reference in the
  surviving modules to point at the survivor, and drops the merged-away
  definitions. If at least one merge occurred, it then prunes module
  definitions that were reachable before dedup but are no longer
  reachable from the design top after the instance rewrites. A no-merge
  run preserves existing under-instantiated library definitions, and
  pre-existing unreferenced modules are not pruned merely because a
  separate merge happened. This extends the doctrine *"NodeId = identity of an
  expression"* up one level to *"ModuleId = identity of a hierarchical
  module template"*: structurally-identical `Module`s collapse the same
  way structurally-identical expressions already share a `NodeId`. It
  is purely structural — two modules that compute the same function via
  different gate sequences stay distinct. Default `false` preserves
  today's behaviour exactly; this knob never retires an existing mode.

  Enable it with the on-only `--hierarchy-module-dedup` CLI flag (since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`), a `Config` value (library use), or a
  config file, and confirm it with `anvil --dump-config`. Worked before/after,
  using the tight leaf constraints that make every library leaf
  structurally identical:

  ```rust,ignore
  use anvil::{Config, Generator, metrics};

  // Four library leaves, all collapsed to one canonical shape by the
  // 1-in / 1-out / width-1 / max_depth-1 constraints.
  let base = Config {
      seed: 42,
      hierarchy_depth: 1,
      num_leaf_modules: 4,
      num_child_instances: 4,
      min_inputs: 1, max_inputs: 1,
      min_outputs: 1, max_outputs: 1,
      min_width: 1, max_width: 1,
      max_depth: 1,
      terminal_reuse_prob: 1.0,
      constant_prob: 0.0,
      ..Config::default()
  };

  // Dedup OFF (default): the planner emits structural duplicates.
  let off = metrics::compute_design(&Generator::new(base.clone()).generate_design());
  assert!(off.num_structurally_duplicate_module_pairs > 0);

  // Dedup ON: duplicates collapse to a single survivor + top.
  let mut on_cfg = base;
  on_cfg.hierarchy_module_dedup = true;
  let on = metrics::compute_design(&Generator::new(on_cfg).generate_design());
  assert_eq!(on.num_structurally_duplicate_module_pairs, 0);
  assert!(on.num_modules < off.num_modules);          // fewer modules
  assert_eq!(on.num_distinct_module_signatures, on.num_modules); // all unique
  ```

  The emitted `Design` stays valid by construction: instance references
  are rewritten before the merged definitions are dropped, so
  `ir::validate::validate_design` still passes. Repo-owned proof:
  `module_dedup_pass_collapses_structurally_duplicate_modules` in
  `tests/pipeline.rs` plus the `phase4_hier1_module_dedup_active`
  matrix scenario (the `phase4_hier1_structurally_duplicate_modules`
  baseline stays in the bank with dedup off so the before/after
  comparison is visible directly in the gate output).
- `hierarchy_semantic_module_dedup` — opt-in `bool`, default `false`.
  This is a second pass, separate from `hierarchy_module_dedup`. It
  groups supported non-top pure-combinational modules by a bounded
  whole-module truth-table proof instead of by structural signature.
  The pass is active only when `identity_mode = node-id` and the
  effective `factorization_level` is `e-graph`; `identity_mode =
  relaxed` keeps it inert even if the knob is true. The current proof
  boundary is intentionally narrow:

  - no flops, memories, or FSMs locally or through descendants;
  - no parameterized or aggregate-projected module templates;
  - identical emitted data input and output interfaces by `(PortId,
    width)`;
  - total emitted input support <= 12 bits;
  - reachable output cone <= 128 nodes and inside the work budget; and
  - output widths <= 128 bits.

  The supported classes are instance-free pure-combinational modules
  and pure-combinational hierarchy wrappers with at most 8 child
  instances, where every child is also inside the proof boundary and
  every instance has concrete, non-parameterized bindings. Leaf modules
  and wrappers stay in separate proof classes, and a merge group is
  skipped if any member is an ancestor or descendant of another member.
  Those two rules prevent semantic dedup from flattening hierarchy or
  creating a hierarchy cycle through an instance rewrite.

  Within that boundary, semantically equal but structurally different
  modules can merge, such as a direct pass-through output and the same
  output computed through two `Not` gates, or two pure-combinational
  wrappers whose children compute the same bounded behavior. Outside
  that boundary, the pass skips the module; it does not degrade into a
  guess.

  Enable it with the on-only `--hierarchy-semantic-module-dedup` CLI flag
  (since `KNOB-ERGONOMICS-AND-PRESETS.2b.1`), a `Config` value, or a config
  file:

  ```rust,ignore
  use anvil::{Config, Generator, metrics};
  use anvil::config::{FactorizationLevel, IdentityMode};

  let mut cfg = Config {
      seed: 42,
      hierarchy_depth: 1,
      num_leaf_modules: 4,
      num_child_instances: 4,
      min_inputs: 1, max_inputs: 1,
      min_outputs: 1, max_outputs: 1,
      min_width: 1, max_width: 1,
      max_depth: 1,
      terminal_reuse_prob: 1.0,
      constant_prob: 0.0,
      identity_mode: IdentityMode::NodeId,
      factorization_level: FactorizationLevel::EGraph,
      ..Config::default()
  };

  let off = metrics::compute_design(&Generator::new(cfg.clone()).generate_design());
  assert!(off.num_semantically_duplicate_module_pairs > 0);

  cfg.hierarchy_semantic_module_dedup = true;
  let on = metrics::compute_design(&Generator::new(cfg).generate_design());
  assert_eq!(on.num_semantically_duplicate_module_pairs, 0);
  assert!(on.num_modules < off.num_modules);
  ```

  The related design metrics are
  `DesignMetrics.semantic_module_signatures` (one compact proof hash per
  module, `null` for unsupported modules) and
  `num_semantically_duplicate_module_pairs` (proof-equal pairs still
  present after any enabled dedup pass).
- `bisimulation_flop_merge` — opt-in `bool`, default `false`
  (`IDENTITY-DEEPENING`). When `true`, finalization runs a bounded
  **bisimulation** flop merge after the exact `merge_equivalent_flops`
  pass. It merges flops proven sequentially equivalent *up to a state
  correspondence* — for example two **mutually-recursive registers**
  (`D_f = Q_g`, `D_g = Q_f`, equal reset), a class the exact
  reset-defined self-hold rule provably cannot prove because each D-cone
  keys a different concrete `FlopQ` endpoint. The pass is a
  greatest-fixpoint partition refinement: bucket flops by `(width,
  reset_kind, reset_val, clock_domain)`, then keep two flops in one class
  iff their D-cones — with every `FlopQ` rewritten to its current class
  representative — are proven equal by the same bounded
  12-bit / 128-node / 131072-work proof used elsewhere, until the
  partition is stable. At the fixpoint the partition is a bisimulation,
  sound by reset-base-case coinduction.

  It is active only when `identity_mode = node-id` and the effective
  `factorization_level` is `e-graph`; `identity_mode = relaxed` keeps it
  inert even if the knob is true. **Resetless flops are excluded** (no
  reset means no provable equal initial state, so the base case fails) —
  this preserves the documented resetless-self-hold boundary. Over-budget
  D-cones take the structural fallback; nothing is guessed, and the exact
  self-hold / same-endpoint / FSM classes are **generalized, not
  retired**. `default = false` keeps every existing output
  byte-identical.

  Enable it with the on-only `--bisimulation-flop-merge` CLI flag (since
  `KNOB-ERGONOMICS-AND-PRESETS.2b.1`; it mirrors `--hierarchy-module-dedup`
  / `--hierarchy-semantic-module-dedup`), a `Config` value, or a config
  file:

  ```rust,ignore
  use anvil::Config;
  use anvil::config::{FactorizationLevel, IdentityMode};

  let cfg = Config {
      seed: 42,
      identity_mode: IdentityMode::NodeId,
      factorization_level: FactorizationLevel::EGraph,
      bisimulation_flop_merge: true,
      ..Config::default()
  };
  ```

  The merge count is surfaced as `Metrics::bisimulation_flops_merged`.
- The legacy exact wrapper knobs and the bounded recursive range knobs
  are intentionally **mutually exclusive**. They are two different
  planning lanes, not shorthand for the same behavior.
- `library_prob` — internal future probabilistic dial for a later
  mixed-sourcing planner. It is not the current user-facing control
  surface; current HEAD uses the explicit
  `hierarchy_child_source_mode` axis instead.

## Knob presets (`--profile`) and CLI-flag promotion

`KNOB-ERGONOMICS-AND-PRESETS.2b.1` (decision `0021`) made the large knob
space easier to drive in two ways.

**16 previously-config-file-only knobs are now first-class CLI flags**, each
the kebab-case of the field name: `--function-emit-prob`,
`--generate-loop-emit-prob`, `--task-emit-prob`, `--cone-function-emit-prob`,
`--soft-union-slice-prob`, `--width-parameterization-prob`,
`--aggregate-prob`, `--aggregate-array-prob`, `--memory-prob`, `--fsm-prob`,
`--multi-clock-prob`, `--cdc-synchronizer-stages`, and the four on-only
`SetTrue` toggles `--hierarchy-module-dedup`,
`--hierarchy-semantic-module-dedup`, `--hierarchy-sequential-module-dedup`,
and `--bisimulation-flop-merge`. Three knobs stay config-file-only (still
`--config`/MCP settable): `library_prob`, `use_async_reset`, and
`max_nodes_per_module`.

**`--profile <name>` applies a curated bundle of knob overrides** so you get
a rich shape in one word:

- `arithmetic-heavy` — datapath bias (heavier arithmetic gate selection,
  wider operators, more coefficients and constant comparands).
- `deep-hierarchy` — bounded recursive hierarchy (depth 2..=3, 2..=3
  children/parent) with sibling routing, parent-composed child-input cones,
  and parent-local flops.
- `structured-emission-max` — maximum structured-surface **diversity**: all
  nine non-version-gated emit-projections at `0.25`, plus `comb_mux_prob` /
  `case_mux_prob` / `casez_mux_prob` raised to `0.35` so the three procedural
  surfaces have candidate gates, and `dynamic_decision_operand_prob` at `1.0` so
  those gates stay procedural. One module carries all nine shapes at once on
  **20 of 20** seeds. Deliberately **not** every knob at `1.0` — see
  ["Combining the surfaces"](structured-emission.md#combining-the-surfaces)
  for why that emits *fewer* shapes, not more.
- `sv2023-upopts` — `--sv-version 2023` + the `union soft` low-bits-slice
  up-opt. Only Verilator can read the overlay, so `anvil hunt` runs it alone on
  those seeds, in `--language 1800-2023`, and reports Yosys and Icarus as not run.

**Resolution order** (lowest → highest precedence): `Config::default()` →
`--config <json>` → `--profile <name>` → explicit CLI flags → `--seed`. An
**explicit flag always overrides the preset**, and a preset overrides the
`--config`/default base. A given `(seed, profile, explicit overrides)` is
byte-stable, and **not** passing `--profile` (with none of the promoted
flags) is byte-identical to before — so the default DUT output is unchanged.
An unknown profile name errors and lists the valid names.

## Knob defaults

The canonical source of truth is `Config::default()` in
`src/config.rs`. Run `anvil --dump-config` to see the effective
knob set for your build.

```rust,ignore
Config {
    seed: 0,
    // Structure
    min_inputs: 2,  max_inputs: 8,
    min_outputs: 1, max_outputs: 4,
    min_width: 1,   max_width: 32,
    max_depth: 6,
    max_nodes_per_module: 0,   // 0 = unlimited (opt-in node budget)
    // Process-safety governor (runtime, not generation)
    max_rss_mb: 0,             // 0 = off (opt-in process-RSS abort, MiB)
    ram_abort_pct: 0,          // 0 = off (opt-in host used-RAM% abort)
    // Sequential
    flop_prob: 0.15,
    max_flops_per_module: 32,
    min_mux_arms: 1, max_mux_arms: 4,
    flop_qfeedback_prob: 0.5,
    flop_sync_reset_prob: 0.0,
    flop_resetless_prob: 0.0,
    flop_enable_prob: 0.0,
    active_high_reset: false,
    falling_edge_clock: false,
    flop_mux_encoding_prob: 0.5,
    use_async_reset: true,
    // Sharing
    share_prob: 0.3,
    terminal_reuse_prob: 0.3,
    // Operator arity
    min_gate_arity: 2, max_gate_arity: 4,
    // Mix
    constant_prob: 0.1,
    signed_arithmetic_prob: 0.0,
    guarded_arithmetic_prob: 0.0,
    extended_logic_prob: 0.0,
    gate_bitwise_weight: 3,
    gate_arith_weight:   2,
    gate_struct_weight:  1,
    gate_compare_weight: 1,
    gate_reduce_weight:  1,
    // Coefficient motif (linear combinations)
    coefficient_prob: 0.2,
    min_coefficient: 1, max_coefficient: 15,
    // Shift motif
    const_shift_amount_prob: 0.8,
    min_shift_amount: 0, max_shift_amount: 7,
    gate_shift_weight: 1,
    // Comparand motif
    const_comparand_prob: 0.3,
    min_comparand: 0, max_comparand: 255,
    // Blocks
    priority_encoder_prob: 0.05,
    comb_mux_prob: 0.1,
    comb_mux_encoding_prob: 0.5,
    // Construction strategy
    construction_strategy: ConstructionStrategy::Interleaved,
    identity_mode: IdentityMode::NodeId,
    graph_first_pool_size: 32,  // legacy; GraphFirst aliased to Interleaved
    // Factorization ladder (default request: e-graph, whose
    // bounded semantic fragment is now live)
    factorization_level: FactorizationLevel::EGraph,
    max_ast_instances: 1,
    mux_arm_duplication_rate: 0.0,
    operand_duplication_rate: 0.0,
    // Hierarchy (Phase 4+)
    hierarchy_depth: 0,
    num_leaf_modules: 0,
    num_child_instances: 0,
    hierarchy_child_source_mode: HierarchyChildSourceMode::Library,
    hierarchy_sibling_route_prob: 0.35,
    hierarchy_registered_sibling_route_prob: 0.0,
    hierarchy_registered_child_input_cone_prob: 0.0,
    hierarchy_child_input_cone_prob: 0.35,
    hierarchy_parent_cone_instance_prob: 0.0,
    max_parent_cone_instances_per_module: 1,
    hierarchy_parent_flop_prob: 0.0,
    hierarchy_module_dedup: false,
    hierarchy_semantic_module_dedup: false,
    bisimulation_flop_merge: false,
    multi_clock_prob: 0.0,
    cdc_synchronizer_stages: 2,
    min_hierarchy_depth: 0,
    max_hierarchy_depth: 0,
    min_child_instances_per_module: 0,
    max_child_instances_per_module: 0,
    child_instances_per_module_by_depth: {},
    library_prob: 0.5,
}
```

## CLI coverage

Every motif knob that affects the generator output has a dedicated
CLI flag, so all combinations are reachable without writing a config file.

**The flag reference is `USER_GUIDE.md` §*Knobs*, not this chapter.** (A
repo-root file: read it beside this book, not through it — mdBook rewrites
`.md` links to `.html`, so a link from here would render dead.) Its table is
*exhaustive over the knobs* by a recorded contract — a
flag belongs iff its value is a `Config` field, equivalently iff it is settable
in `--config knobs.json` — and that completeness is **mechanically gated**
(`ENUMERATION-PARITY` pair 5) against the `cli_overrides` projection in
`src/main.rs`. A knob added without a row fails a check rather than going
quietly undocumented. Flags that select a *mode* rather than a knob *value* —
run size and destination, artifact lane, tracing, the introspection dumps —
have their own sections in the same document.

This chapter carried a **second, hand-maintained copy** of that list until
`2026-08-01`, under a sentence promising it was "accurate as of this commit".
Nothing kept the promise: on the day it was removed it named 93 of the 107
top-level flags, and its companion *"not yet exposed via CLI"* list was wrong
about 9 of the 12 knobs it named. It was deleted rather than refreshed — a
refreshed copy drifts again, and *gating* a copy would freeze it in place
(decision `0033`, rung R1: derive, or delete and point at the reference). What
each knob **means** is what this chapter is for, and that is the taxonomy
above; how each knob is **spelled** belongs to one document, and that document
is now checked.

### `tool_matrix` auxiliary binary

`tool_matrix` is not the generator itself; it is the repo-owned corpus and
downstream-tool harness. Its options select scenarios, control
resume/checkpoint behaviour, and choose which external tools are invoked.
**None of them sets a knob** — which is the deeper reason they do not belong in
this chapter, and the reason the taxonomy above has nothing to say about them.

**The option reference is `USER_GUIDE.md` §*Tool matrix sweeps* → *Options*.**
(A repo-root file: read it beside this book, not through it — mdBook rewrites
`.md` links to `.html`, so a link from here would render dead.) That list
carries a recorded contract — *exhaustive over the options `tool_matrix`
declares*, meaning every field of the clap `Cli` in `src/bin/tool_matrix.rs`,
with clap's two built-ins outside the set because the framework supplies them
rather than the binary declaring them. The same section documents each
repo-owned gate in depth and gives every one as a runnable command.

This chapter carried a **hand-maintained snapshot** of those options until
`2026-08-01`, deleted the same day as the `anvil` snapshot above it and for the
same reason (decision `0033` rung R1: a refreshed copy drifts again, and a
*gated* copy freezes in place). The snapshot named 21 of the 37 options
`tool_matrix --help` prints — 19 of the 35 it declares, plus both built-ins.
Deletion was made lossless first, not asserted afterwards: seven
options gained an entry in the reference before the cut, and four of them —
`--base-seed`, `--verilator-bin`, `--yosys-bin`, `--iverilog-bin` — had no
documented home anywhere in the live docs outside this snapshot.

### Opt-in capability knobs (default-off; CLI **and** `--config` settable)

Every knob below is off — or neutral — by default, so leaving it alone keeps
output byte-identical, and every one is settable **both** ways: as a CLI flag
(the kebab-case of the field name) and as a `--config knobs.json` key.

They were listed here as *"not yet exposed via CLI"* until `2026-08-01`. That
was false for nine of them, and the same section had listed eight of those nine
as CLI flags a few paragraphs earlier. The three knobs that genuinely have no
CLI flag are named once, in *"Knob presets (`--profile`) and CLI-flag
promotion"* above, and are deliberately not repeated here — a second copy of
that set is exactly the drift this section just paid for.

- `width_parameterization_prob` (Phase 5, default `0.0`) — per-module
  probability that a finalized width-homogeneous leaf is emitted with
  a width `parameter` and instantiated with per-instance `#(.W(v))`
  overrides. See [Width parameter types](#width-parameter-types).
- `positional_param_overrides` (`--positional-param-overrides`, default
  `false`) places each existing child width override in its declared
  positional slot. See [Positional width overrides](hierarchy.md#positional-width-overrides).
- `defparam_overrides` (`--defparam-overrides`, default `false`) places
  validated width bindings in `defparam` statements after scalar
  instances. See [Defparam width overrides](hierarchy.md#defparam-width-overrides).
- `non_ansi_ports` (`--non-ansi-ports`, default `false`) lists DUT port
  names in the header and puts their declarations in the module body.
  See [Non-ANSI module ports](hierarchy.md#non-ansi-module-ports).
- `instance_connection_style` (`--instance-connection-style`, default
  `named`) selects how child port associations are written. `implicit`
  spells a matching `.port(port)` as `.port`. `wildcard` uses one `.*`
  for all such matches in an instance. `positional` emits actuals in
  child port order and preserves empty slots for open outputs. See
  [Instance connections](hierarchy.md#instance-connections).
- `instance_arrays` (`--instance-arrays`, default `false`) groups
  adjacent compatible child instances into descending arrays. See
  [Instance arrays](hierarchy.md#instance-arrays) and the
  [focused gate](hierarchy.md#focused-array-acceptance-and-state-replay).
- `group_design_modules` (`--group-design-modules`, default `false`)
  writes each directory-output hierarchy to one SystemVerilog file. See
  [Grouped design files](hierarchy.md#grouped-design-files).
- `gate_primitives` (`--gate-primitives`, default `false`) uses
  primitive declarations for eligible AND, OR, XOR and NOT gates. See
  [Bitwise gate primitives](synthesizability.md#bitwise-gate-primitives) and
  [the reference replay](synthesizability.md#generated-primitive-acceptance-and-truth-tables).
- `no_port_module` (`--no-port-module`, default `false`) adds one
  empty, portless child to each hierarchy top. See
  [Portless children](hierarchy.md#portless-children).
- `aggregate_prob` (Phase 5b, default `0.0`) — per-module probability
  that a finalized **non-instantiated** module's contiguous
  same-direction data ports are folded into one packed-`struct`
  emitter projection (`typedef struct packed` + one aggregate port +
  boundary alias wires/assigns). A purely emitter-surface regrouping:
  the flat IR body, validators, CSE and the dedup signature are
  untouched (a module and its projected twin dedup-collapse).
  Default-off is byte-identical for fixed seeds. Selects `struct packed`
  by default; see `aggregate_array_prob` for the uniform-width
  packed-array variant. Skips Phase 5 parameterized modules. **It fires in the single-module lane too** — that is what this entry always
  described (*a finalized **non-instantiated** module*), but until
  `PHASE-5B-AGGREGATES.3` the roll existed only on the hierarchical path, so
  `--aggregate-prob 1.0` on a plain `--seed N --count 1` run emitted nothing
  and recorded no attempt. Measured before: **0 of 12** seeds; after: **9 of
  12** emit and **12 of 12** roll. Hierarchy *children* are still left flat —
  a projected child would change its port surface while the parent-side
  connection still uses the flat names. See
  `book/src/ir.md` "Synthesizable aggregates".
- `aggregate_array_prob` (default `0.0`) — conditional on a module
  being aggregate-projected (the `aggregate_prob` roll fired), the
  probability that a **uniform-width** projected group is rendered as a
  packed *array* (`typedef logic [N-1:0][W-1:0] <name>;` with
  positional `<port>[i]` boundary aliases) instead of a packed
  `struct`. It only takes effect when **every** projected group is
  internally same-width; a mixed-width group falls the whole layout
  back to `struct packed`. A packed array is LRM-bit-equivalent to the
  field concatenation, so this is the same kind of faithful,
  semantically-empty regrouping as the struct projection — the flat IR
  body, validators, CSE and the dedup signature are untouched.
  `default = 0.0` keeps every output byte-identical (always
  `struct packed`). Delivered and proven downstream-clean: generated
  packed-array designs pass Verilator `--lint-only` and Yosys
  `synth -noabc; check`. See `book/src/ir.md` "Synthesizable
  aggregates".
- `soft_union_slice_prob` (default `0.0`) — the first version-distinctive
  *up-opt* (decision `0010`). Per-*proper-low-bits-slice* probability that
  the emitter renders `a[hi:0]` through an internal IEEE 1800-2023
  `union soft` overlay (`u.w = src; gate = u.n`) instead of a plain
  bit-select — **iff** `sv_version` is also `2023`. Below 2023 a marked
  slice down-gates to the plain slice. Behaviour-preserving (packed-union
  members are LSB-aligned, so `u.n == a[hi:0]`) and genuinely 2023
  (heterogeneous-width packed-union members are legal only as
  `union soft`). `default = 0.0` keeps every output byte-identical.
  Delivered and proven downstream-clean: generator-produced overlays pass
  Verilator `--language 1800-2023` (`tests/sv_version_downstream.rs`);
  Yosys/Icarus reject the syntax (no 1800 selector) and are a recorded
  no-op. See the "SystemVerilog version target" knob above.
- `memory_prob` (default `0.0`) selects a memory leaf. The memory roll
  runs after width parameterization and before the FSM roll. It applies
  to free-standing leaves, including a hierarchy's library leaves.
- `memory_form` (`--memory-form`, default `legacy`) chooses the template
  for selected leaves. `legacy` draws the existing single-port and
  simple-dual-port forms. `async-read` continuously reads the selected
  address. `byte-write` uses one mask bit per byte. `true-dual-port` has
  two read/write ports on the same clock, with B winning simultaneous
  writes to one address. See [the memory IR](ir.md#synthesizable-aggregates)
  for timing and interface details. For a three-byte word, use
  `--memory-prob 1 --memory-form byte-write --min-width 24 --max-width 24`.
  An enabled `byte-write` configuration needs a multiple of eight at or
  above 16 bits inside its configured width range. In hierarchy, the
  addresses, write enables and byte masks are exposed through parents.
  [Per-form metrics](api-introspection.md#retained-memory-forms-schema-140)
  report the retained blocks.
- `output_generate_form` (`--output-generate-form`, default `direct`) renders
  the DUT output assignments at module scope or selects them in a
  `generate if` or `generate case` region. The selector comes from the
  number of driven outputs. See [the emitter contract](ir.md#elaboration-of-output-assignments).
- `unbased_output_select` (`--unbased-output-select`, default `false`) changes
  the one-bit selector's literal spelling. See [Unbased output selectors](#unbased-output-selectors).
- `fsm_prob` (Phase 6, default `0.0`) — per-module probability that
  the single-module lane builds a rules-first **generated-encoding
  Moore FSM** block (encoding-derived `localparam` state constants
  + an async-reset state register + `always_comb` next-state /
  Moore-output `case`s) whose output is the opaque `Node::FsmOut`
  leaf. Encoding (binary / one-hot / gray) is rolled per module;
  mutually exclusive with the param/memory lanes; default-off is
  byte-identical. **Delivered (Phase 6, 2026-05-20)**, proven
  downstream-clean against the banked `Phase4Hierarchy` gate
  (closing artifact `anvil-tool-matrix-phase6-fsm-p1`: 222
  scenarios / 888 designs, `coverage_gaps = []`, 888/0 Verilator +
  both Yosys, `saw_fsm_design = true`). **This closes Phase 6
  (advanced motifs).** The FSM output is **Moore** by default (it
  depends only on the current state); the **Mealy** extension ships
  separately behind `fsm_mealy_prob` (next).
- `fsm_mealy_prob` (default `0.0`) — per-FSM probability that the FSM's
  output is **Mealy** instead of Moore: it depends on the current input
  as well as the current state. It only has an effect when an FSM block
  is built (so pair it with `fsm_prob > 0`). When it fires, the emitter
  adds a second nested decode — `case (state)` → `case (sel)` — driving
  the opaque `Node::FsmOut` leaf, so the output is a per-`(state, sel)`
  constant table mirroring the transition table. The state register
  stays Moore-clocked (async reset to state 0); only the *output* reads
  the input-dependent `sel` cone. It is a behaviour-preserving extension
  of the existing `Fsm` block — no new IR node, rules-first /
  valid-by-construction, and Mealy FSMs are conservatively excluded from
  FSM dedup (nothing retired). Default-off ⇒ the Moore path is
  byte-identical. CLI flag `--fsm-mealy-prob`; also `--config` /
  MCP-settable. **Delivered (`CAPABILITY-BREADTH-EXPANSION.2b`, decision
  `0024`)**, proven downstream-clean (Verilator + both Yosys + Icarus)
  via the repo-owned `phase6_mealy_fsm` `tool_matrix` gate
  (`saw_mealy_fsm_design`). See `book/src/sequential.md` "FSM outputs:
  Moore vs Mealy".
- `fsm_state_enum` (default `false`) declares each generated FSM's state
  and next-state variables with one enum type. [Enum state declarations](sequential.md#enum-state-declarations)
- `multi_clock_prob` (default `0.0`) — per-module probability that a
  finalized module is promoted to K=2 with a by-construction CDC
  synchronizer on one 1-bit flop-driven output. Use `--multi-clock-prob`
  or set `multi_clock_prob` in a config. Eligible standalone and
  uninstantiated modules may be promoted. In a hierarchy, children use the
  shared clock and reset assigned by the planner. The extra domain ports
  are controls and leave the module's planned data widths intact.
- `cdc_synchronizer_stages` (default `2`) — number of destination-domain
  flops in that generated CDC synchronizer chain. `2` is the original
  2-flop primitive; values `>= 3` opt into the N-flop synchronizer
  primitive. It is meaningful only when `multi_clock_prob` fires and the
  module has an eligible 1-bit flop-driven output.

## Knob serialization

Knobs are a `serde`-derived struct. Dump the effective config, then
load it back (self-contained — paste and run as one block):

```bash
cargo run --release -- --dump-config > knobs.json
cargo run --release -- --config knobs.json --seed 42
```

**An unknown key is a named error, not a silent default**
(`KNOB-ERGONOMICS-AND-PRESETS.3`). `Config` carries
`#[serde(deny_unknown_fields)]`, so a typo'd knob name fails the run and the
message names the offending key and lists every valid one. Before that, a
config whose `fsm_prob` was typed `fsm_probb` and set to `1.0` produced output
**byte-identical to the default** and exited `0` — so any experiment driven by
a hand-written config was one typo away from measuring the default and
believing it had measured the knob. `--steer` already errored by name on the
same class of mistake; this makes the two surfaces agree.

A config that is *missing* a key still loads — those fields take their
defaults — so an older `--dump-config` kept beside a pinned release goes on
working. The direction that now fails is an *older* binary reading a *newer*
dump, which is the correct failure: such a file asks for knobs the binary does
not have.

Writing the effective knobs back out (the merge of defaults and CLI
overrides) lets users save and replay configurations:

```bash
cargo run --release -- --seed 42 --max-depth 8 --dump-config > my-knobs.json
cargo run --release -- --config my-knobs.json --seed 42  # byte-identical to previous
```

The manifest file in the output directory records the effective knobs
used for that generation run. Reproducing any output requires only
the manifest entry, not the original CLI invocation.

## Knob effectiveness map

Per the measurement doctrine above, every knob has at least one
metric that captures its effect. The table below is the contract:
grep the metric, vary the knob across its range, confirm the
metric moves in the expected direction. If it doesn't, the knob
is either broken, masked by another knob, or redundant — all of
which are bugs worth investigating.

| Knob                          | Metric(s) that measure effectiveness                       |
|-------------------------------|------------------------------------------------------------|
| `min_inputs` / `max_inputs`   | `num_inputs`                                               |
| `min_outputs` / `max_outputs` | `num_outputs`                                              |
| `min_width` / `max_width`     | port widths (in `manifest.json`), `constants_by_width`     |
| `max_depth`                   | `max_gate_depth`, `gate_depth_histogram` — monotone in the knob (typically 10–100× because block-assembly helpers expand each recursion level into multiple gate layers). |
| `max_nodes_per_module`        | `num_nodes` — a non-zero budget caps it (soft ceiling); `0` (default) = unlimited |
| `flop_prob`                   | `num_flops` / `num_gates`                                  |
| `max_flops_per_module`        | `num_flops` saturation near the cap                        |
| `min_mux_arms` / `max_mux_arms` | one-hot `MuxArm` list lengths (via flop-shape metric)    |
| `flop_qfeedback_prob`         | `flops_qfeedback` / `flops_zero_default`                   |
| `flop_mux_encoding_prob`      | `flops_mux_encoded` / `flops_mux_one_hot`                  |
| `share_prob`                  | `num_shared_nodes`, `max_fanout`, `avg_fanout`             |
| `construction_strategy`       | all structural metrics shift — compare runs at same seed   |
| `graph_first_pool_size`       | legacy knob; no effect on the current live path            |
| `priority_encoder_prob`       | `num_priority_encoder_blocks` — live counter, monotone in the knob |
| `case_mux_prob`               | `num_case_mux_blocks` — live counter, monotone in the knob |
| `casez_mux_prob`              | `num_casez_mux_blocks` — live counter, monotone in the knob |
| `for_fold_prob`               | `num_for_fold_blocks` — live counter, monotone in the knob |
| `dynamic_decision_operand_prob` | `num_statically_folded_case_mux_blocks` + `num_statically_folded_casez_mux_blocks` + `num_statically_folded_for_fold_blocks` — **anti**-monotone: raising the knob drives the emitter's static folds down, and since `0124` **to zero** on the corpora measured (40 default-knob modules: 1,296 of 3,720 → 0 of 5,129) |
| `comb_mux_prob`               | `num_muxes_2to1`, `num_comb_muxes_one_hot` + `num_comb_muxes_encoded` (sum) |
| `comb_mux_encoding_prob`      | `num_comb_muxes_encoded / (num_comb_muxes_one_hot + num_comb_muxes_encoded)` ratio — converges to the knob over large sweeps |
| `coefficient_prob`            | `gates_by_kind["mul"]` uptick (each coefficient → `Mul`)   |
| `min_coefficient` / `max_coefficient` | `constants_by_width` distribution                  |
| `const_shift_amount_prob`     | `gates_by_kind["shl"]` / `gates_by_kind["shr"]` constants  |
| `signed_arithmetic_prob`      | `num_signed_gates` and the signed entries in `gates_by_kind` |
| `guarded_arithmetic_prob`     | `num_guarded_arithmetic_gates` and the four guarded entries in `gates_by_kind` |
| `extended_logic_prob`         | `num_extended_logic_gates` and the eight extended logic entries in `gates_by_kind` |
| `gate_shift_weight`           | `gates_by_kind["shl"]` + `gates_by_kind["shr"]`            |
| `const_comparand_prob`        | `gates_by_kind["eq"]` with width-1 constants               |
| `min_comparand` / `max_comparand` | `constants_by_width` at the comparison operand width   |
| `min_gate_arity` / `max_gate_arity` | `max_operand_count_by_kind["add"]` / `["mul"]` / `["and"]` / `["or"]` / `["xor"]`; full histogram in `gate_operand_count_histogram` |
| `terminal_reuse_prob`         | `knob_roll_attempts["terminal_reuse_prob"]`, `knob_roll_fires["terminal_reuse_prob"]`; higher values raise exact-width leaf reuse |
| `constant_prob`               | `num_constants` / `num_gates`                              |
| `gate_*_weight`               | `gates_by_kind` bucket shares                              |
| `max_ast_instances`           | `max_gate_ast_multiplicity`, `max_constant_ast_multiplicity` |
| `mux_arm_duplication_rate`    | `num_muxes_degenerate`; matrix `saw_mux_arm_duplication` (`--signoff-knob-sweep-gate`) |
| `operand_duplication_rate`    | `num_operator_gates_with_duplicate_operands` counts signed and unsigned adds and multiplies with a repeated operand slot. Matrix `saw_operand_duplication` (`--signoff-knob-sweep-gate`) checks the same property. |
| `identity_mode`               | `max_gate_ast_multiplicity`, `max_constant_ast_multiplicity`, `num_gates`, `semantic_gates_merged`, and `flops_merged`: `relaxed` disables the ladder entirely, so multiplicities rise, raw gate count rises, and both post-construction semantic merges drop to 0 |
| `factorization_level`         | `num_gates` (typically shrinks as the ladder rises toward `e-graph`); `nested_associative_operand_count` — residual flattening opportunity at / above `associative`, decreasing once that layer lands; `flops_merged` becomes eligible at `cse` and above; `semantic_gates_merged` becomes eligible at `e-graph` |
| `hierarchy_sibling_route_prob` | `child_input_bindings_from_instance_outputs`, `child_input_bindings_from_mixed_support`, `instance_output_child_input_binding_fraction`, `top_instance_output_child_input_binding_fraction` |
| `hierarchy_registered_sibling_route_prob` | `child_input_bindings_from_registered_instance_outputs`, `top_child_input_bindings_from_registered_instance_outputs`, `registered_instance_output_child_input_binding_fraction`, `top_registered_instance_output_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_instance_outputs`, `top_child_input_bindings_from_registered_multistage_instance_outputs`, `registered_multistage_instance_output_child_input_binding_fraction`, `top_registered_multistage_instance_output_child_input_binding_fraction`, `child_input_bindings_from_registered_parent_cone_instances`, `top_child_input_bindings_from_registered_parent_cone_instances`, `registered_parent_cone_instance_child_input_binding_fraction`, `top_registered_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_parent_cone_instances`, `top_child_input_bindings_from_registered_multistage_parent_cone_instances`, `registered_multistage_parent_cone_instance_child_input_binding_fraction`, `top_registered_multistage_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_parent_flops`, `hierarchy_parent_local_flops` |
| `hierarchy_registered_child_input_cone_prob` | `child_input_bindings_from_registered_parent_composed_logic`, `top_child_input_bindings_from_registered_parent_composed_logic`, `registered_parent_composed_child_input_binding_fraction`, `top_registered_parent_composed_child_input_binding_fraction`, `child_input_bindings_from_registered_mixed_support`, `top_child_input_bindings_from_registered_mixed_support`, `registered_mixed_support_child_input_binding_fraction`, `top_registered_mixed_support_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_parent_composed_logic`, `top_child_input_bindings_from_registered_multistage_parent_composed_logic`, `registered_multistage_parent_composed_child_input_binding_fraction`, `top_registered_multistage_parent_composed_child_input_binding_fraction`, `child_input_bindings_from_registered_parent_cone_instances`, `top_child_input_bindings_from_registered_parent_cone_instances`, `registered_parent_cone_instance_child_input_binding_fraction`, `top_registered_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`, `top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`, `registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`, `top_registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_parent_flops`, `hierarchy_parent_local_flops` |
| `hierarchy_child_input_cone_prob` | `child_input_bindings_from_parent_composed_logic`, `parent_composed_child_input_binding_fraction`, `top_parent_composed_child_input_binding_fraction`, `child_input_bindings_from_parent_cone_instances_through_parent_flops`, `top_child_input_bindings_from_parent_cone_instances_through_parent_flops`, `parent_cone_instance_flop_child_input_binding_fraction`, `top_parent_cone_instance_flop_child_input_binding_fraction` |
| `hierarchy_parent_cone_instance_prob` | `top_parent_cone_instances`, `hierarchy_parent_cone_instances`, `max_parent_cone_instances_per_internal_module`, `child_input_bindings_from_parent_cone_instances`, `top_child_input_bindings_from_parent_cone_instances`, `parent_cone_instance_child_input_binding_fraction`, `top_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_parent_cone_instances_through_parent_flops`, `top_child_input_bindings_from_parent_cone_instances_through_parent_flops`, `parent_cone_instance_flop_child_input_binding_fraction`, `top_parent_cone_instance_flop_child_input_binding_fraction`, `child_input_bindings_from_registered_parent_cone_instances`, `top_child_input_bindings_from_registered_parent_cone_instances`, `registered_parent_cone_instance_child_input_binding_fraction`, `top_registered_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_parent_cone_instances`, `top_child_input_bindings_from_registered_multistage_parent_cone_instances`, `registered_multistage_parent_cone_instance_child_input_binding_fraction`, `top_registered_multistage_parent_cone_instance_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`, `top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`, `registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`, `top_registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`, `top_outputs_reaching_parent_cone_instances`, `hierarchy_outputs_reaching_parent_cone_instances`, `top_parent_cone_instance_output_fraction`, `hierarchy_parent_cone_instance_output_fraction`, `top_outputs_reaching_parent_cone_instances_through_parent_flops`, `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops`, `top_parent_cone_instance_flop_output_fraction`, `hierarchy_parent_cone_instance_flop_output_fraction` |
| `max_parent_cone_instances_per_module` | `max_parent_cone_instances_per_internal_module`, `top_parent_cone_instances`, `hierarchy_parent_cone_instances` |
| `hierarchy_parent_flop_prob` | `hierarchy_parent_local_flops`, `internal_module_occurrences_with_local_flops`, `top_local_flops`, `child_input_bindings_from_parent_flops`, `parent_flop_child_input_binding_fraction`, `top_parent_flop_child_input_binding_fraction`, `child_input_bindings_from_parent_cone_instances_through_parent_flops`, `top_child_input_bindings_from_parent_cone_instances_through_parent_flops`, `parent_cone_instance_flop_child_input_binding_fraction`, `top_parent_cone_instance_flop_child_input_binding_fraction`, `top_outputs_reaching_parent_cone_instances_through_parent_flops`, `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops`, `top_parent_cone_instance_flop_output_fraction`, `hierarchy_parent_cone_instance_flop_output_fraction` |
| `width_parameterization_prob` | `num_width_parameterized_modules`, `num_param_override_instances` (per-design metrics); matrix `saw_width_parameterized_design` |
| `aggregate_prob`              | `num_packed_aggregate_groups` (per-**module** metric — the number of projected interface sides, `0`/`1`/`2`; introspection schema `1.29`) and `num_packed_aggregate_modules` (per-design metric); matrix `saw_packed_aggregate_design` |
| `aggregate_array_prob`        | `num_array_packed_aggregate_groups` (per-**module** metric; introspection schema `1.29`) and `num_array_packed_aggregate_modules` (per-design metric; subset of `num_packed_aggregate_modules`); matrix `saw_array_packed_aggregate_design` (`--signoff-knob-sweep-gate`). Needs **uniform widths** to fire — set `min_width == max_width`, or the array projection has no same-width group to pack |
| `soft_union_slice_prob`       | the emitted `union soft` overlay text (only with `sv_version = 2023`); proven by `tests/sv_version_downstream.rs` (Verilator `--language 1800-2023`); matrix `saw_sv_version_2023_soft_union_upopt` (`--sv-version-gate`, `SV-VERSION-TARGETING.3b.2b`) |
| `memory_prob`                 | `num_memories` (per-**module** metric; introspection schema `1.29`) and `num_memory_modules` (per-design metric); matrix `saw_inferrable_memory_design`; with `fsm_prob`, the combined `saw_memory_fsm_interplay_design` (`--signoff-knob-sweep-gate`) |
| `fsm_prob`                    | `num_fsms` (per-**module** metric; introspection schema `1.29`) and `num_fsm_modules` (per-design metric); matrix `saw_fsm_design`; with `memory_prob`, the combined `saw_memory_fsm_interplay_design` (`--signoff-knob-sweep-gate`). Note the roll order: the generator rolls `memory_prob` **before** `fsm_prob` and returns early on a hit, so `memory_prob = 1.0` suppresses the FSM entirely — use a fractional `memory_prob` to see both |
| `fsm_mealy_prob`              | `num_mealy_fsms` (per-**module** metric, `<= num_fsms`; introspection schema `1.29`) and `num_mealy_fsm_modules` (per-design metric, `<= num_fsm_modules`; introspection schema `1.13`); matrix `saw_mealy_fsm_design` (the `phase6_mealy_fsm` scenario under `--phase4-hierarchy-gate`) |

All knobs now have a concrete metric (or metric ratio) that
measures their effect. No *pending* entries remain. Future
additions will extend this table, not shrink its
pending-coverage.

### Per-module and per-design motif metrics are different questions

The five motif rows above name **two** metrics each, and the pairing is
deliberate rather than redundant:

- a **per-module** count (`num_fsms`, `num_mealy_fsms`, `num_memories`,
  `num_packed_aggregate_groups`, `num_array_packed_aggregate_groups`) answers
  *how many does this module carry*, and lives on `Metrics`;
- a **per-design** count (`num_fsm_modules`, … , `num_array_packed_aggregate_modules`)
  answers *how many modules carry at least one*, and lives on `DesignMetrics`.

Before introspection schema `1.29` only the per-design half existed, and that
left a real hole in the **default** lane. A non-hierarchical run — the plain
`--seed N` path — produces a `Module`, not a `Design`, so its introspection
document carries **no `design_metrics` section at all**. A flat run with
`--fsm-prob 1.0` therefore emitted a genuine FSM and reported no metric for
it, and the one `fsm`-shaped field on `Metrics` was a trap: `fsms_merged`
counts duplicate FSM blocks the state-sharing pass merged **away**, so it
reads `0` on a module carrying a perfectly real FSM. It looks like an answer
and is not one.

Since `1.29` the flat lane reports what it built:

```bash
# A real FSM in the RTL, and now a metric that says so.
cargo run --release -- --seed 3 --count 1 --fsm-prob 1.0 --introspect
#   "num_fsms": 1, "num_mealy_fsms": 0, "num_memories": 0, ...
cargo run --release -- --seed 3 --count 1 --memory-prob 1.0 --introspect
#   "num_memories": 1
cargo run --release -- --seed 3 --count 1 --aggregate-prob 1.0 --introspect
#   "num_packed_aggregate_groups": 2      <- both interface sides projected
```

The aggregate count is a **side** count (`0`, `1` or `2`), not a presence bit:
a module carries at most one packed-aggregate layout, whose input and output
groups are independently optional, so the number says *which half* of the
interface was projected — strictly more than the per-design field can.

Both halves are recomputed from the IR on every run through one shared
predicate, so they cannot disagree: an in-crate proof asserts each
`num_*_modules` equals the number of modules whose per-module count is
non-zero.

### Per-knob roll-rate validation

For every probability-roll knob the metrics also expose
`knob_roll_attempts["<knob>_prob"]` and
`knob_roll_fires["<knob>_prob"]` — the raw attempt and fire
counts taken during construction. The empirical fire-rate
`fires / attempts` is a direct check on the knob:

- Default knobs at seed 42 produce ratios like
  `share_prob: 607/1999 ≈ 0.30` (default `0.3`),
  `coefficient_prob: 51/256 ≈ 0.20` (default `0.2`),
  `comb_mux_encoding_prob: 49/94 ≈ 0.52` (default `0.5`).
- A knob that consistently misses its configured rate
  indicates either a gating condition upstream (e.g.
  `flop_prob` rolls are gated on `flop_allowed`, so hitting
  `max_flops_per_module` cuts attempts) or a bug.
- The counters cover every instrumented `gen_bool(cfg.<prob>)` site in
  the generator — and *every* site of each listed knob, not merely
  most of them: the counters and the steering multiplier are written
  by the same primitive, and the method that writes them is private to
  it, so an uninstrumented roll of a listed knob does not compile. The
  full list is the `knob_ids!` table in `src/ir/knob_id.rs` — one row per
  knob, giving its wire name and its steering category. Read it there;
  it is also what `--introspect`'s `coverage_readout` enumerates for a
  run, so `anvil --seed 42 --introspect` shows you the same set without
  opening the source.

This is the measurability doctrine in its most direct form:
every probability dial's effect is a simple division away.

### From measuring rolls to steering them

These same attempt/fire counters are the foundation of **coverage steering**:
the achieved fire-rate `fires / attempts` *is* the achieved coverage, and the
introspection `coverage_readout` (schema `1.12`) and the MCP `coverage` tool
surface it per-knob and per-category. Steering bends those rates toward the
under-exercised constructs by multiplying a knob's probability *before* its
single roll — a construction-time prior, never a generate-then-filter, and
byte-identical when unset. Set a target with `--steer <key>=<weight>` (a knob
name or a category — <!--enum:steer-categories-->`state` / `selectors` / `datapath` / `terminals` / `motifs` / `emission` /
`qualifiers` / `sharing` / `hierarchy`<!--/enum:steer-categories-->) or the `steering` config block. See
[The Fanin Cone Algorithm](algorithm.md#construction-time-coverage-steering) for
the mechanism and
[Driving anvil from an AI Agent](agent-mcp.md#coverage-steered-generation) for
the measure → derive → re-steer loop.

**Measured, so it is a check you can repeat.** A hierarchy design with both
routing knobs at `0.3`, steered `9×`, drives the achieved rate to its ceiling —
`clamp01(0.3 × 9) = 1.0`:

```bash
# unsteered:  hierarchy_child_input_cone_prob fires 0 of 5 attempts
cargo run --release -- --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 \
  --num-child-instances 6 --flop-prob 0.0 \
  --hierarchy-sibling-route-prob 0.3 --hierarchy-child-input-cone-prob 0.3 \
  --introspect

# steered:    the same knob fires 5 of 5
cargo run --release -- --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 \
  --num-child-instances 6 --flop-prob 0.0 \
  --hierarchy-sibling-route-prob 0.3 --hierarchy-child-input-cone-prob 0.3 \
  --steer hierarchy=9.0 --introspect
```

Read `introspection.coverage_readout.knob_fire_rates` from each. If a steer ever
leaves a rate *identical* rather than merely close, that is the signature of a
roll site that has escaped the primitive — the failure mode described under
[why the guard is a compile error](algorithm.md#why-the-guard-is-a-compile-error).
The regression test for it (`steering_shifts_hierarchy_category_construct_distribution`)
is deliberately **per-knob and two-sided**: it asserts an up-weight raises *and* a
down-weight lowers each probed knob, because a one-sided proof is satisfied by a
mechanism that only ever raises a probability, and a whole-category average is
satisfied by any one member moving.
