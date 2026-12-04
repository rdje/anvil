# Generation by Construction

The phrase means: the generator never produces something invalid and
then checks it — instead, every step of the generation process only
makes choices that are *guaranteed* to be valid by the rules built
into the generator itself.

Contrast two approaches:

**Generate-then-filter (naïve):** produce random SystemVerilog text
from a grammar, then try to parse/typecheck it, throw away the 99%
that's broken, keep the 1% that happens to be valid. Hopeless for RTL
because semantic constraints are tight enough that random text almost
never satisfies them.

**By construction (what `anvil` does):** at every decision point, the
generator only offers itself choices that maintain the invariants.
Concretely:

- When generating an `Add` node, the generator first decides the target
  width W, then generates both operands at width W. There is no moment
  when the widths could mismatch — the width is an *input* to the
  operand generator, not something checked afterward.
- When referencing a signal, the generator picks from the `SignalPool`
  of signals that actually exist with the required width. There is no
  moment when it could reference an undeclared name.
- When generating a `Slice`, the generator first picks a source node
  (with known width K), then picks `hi` and `lo` within `[0, K)`.
  There is no moment when the slice could be out of bounds.
- When generating a `Mux`, the generator forces the selector to be
  1-bit and both arms to match the target width.

The validity proof is **structural**. Reading the cone builder, you
can see that every code path preserves the invariants by definition.

## The validator is a safety net, not a gate

`anvil` ships an IR validator (`src/ir/validate.rs`) with an inline
test suite covering a broad rejection surface (undefined drive
roots, canonical flop/`FlopQ` backreferences, per-gate arity,
operand widths, output drive count, flop D filled, output-cone
dep-set non-empty, …). Its purpose is not to reject generator
output — it is to catch generator bugs during development. If the
validator ever fails on real generator output, that is a bug filed
against the generator, not expected behavior.

The public DUT helper checks the configuration before construction and checks
the resulting module or design before emission. Generation regressions in
`cargo test` exercise these checks. The generated config test reports the case,
seed, and sampled knob when a design fails validation.

The [pass-boundary tests](architecture.md#checking-ir-between-generation-passes)
also check the IR during generation, while the failing pass is still known.

### Exemplar: Rule 18 (no orphan gates)

The cleanest illustration of the doctrine in action is Rule 18 of the
[structural rules](structural-rules.md) ("no orphan gates in the emitted
module"). Two enforcement paths were
considered:

- **(α) Construction-time:** only create a gate when a specific
  consumer is already waiting for it. When a proposed gate fails
  anti-collapse, the operand sub-trees that were speculatively
  built for it are rolled back from `m.nodes` so they can't leak
  as orphans.
- **(β) Emission-time tree-shake:** let the generator produce
  orphans, compute the live set at emission time, emit only the
  live set.

β was rejected — it's a generate-then-filter step, violating the
contract. α was adopted: `build_cone` snapshots
`m.nodes` / `m.flops` / pool / worklist / `gate_instances` /
`const_instances` before operand construction and restores on
anti-collapse rejection; `process_signal_frame` (the interleaved
frame machine) uses one of the existing operand NodeIds as the
fallback instead of creating a new node. Zero orphans across 4
strategies × 6 seeds at default knobs. That *4* counts `graph-first`, a
deprecated alias for `interleaved` that produces byte-identical output,
so it is **3** independent strategies.

See `DEVELOPMENT_NOTES.md` "Rule 18 α construction-time" for the
decision record.

### What "zero orphans" is a claim about

Rule 18 is a promise about the IR: every gate has a reader in the IR. It
is **not** a promise that every wire in the emitted SystemVerilog has a
reader, and the two can disagree. At seed 7, `mod_7_0000` logs
`orphans=0`, while `verilator --lint-only -Wall` reports 27 signals that
nothing reads. Both are right about what they ask.

The check is `count_orphan_gates` in `src/gen/module.rs`. A gate is an
orphan when no node lists it as an operand and no flop field, output
drive or child-instance input holds it. It looks one step through the
IR, and it never looks at the text.

**That count is taken after a sweep, so it does not say what construction
produced.** Late in finalization, `compact_node_ids` walks from the module's
roots and drops every node it cannot reach, and
`orphans=0` is read after that. For seed 7 the same log line reads
`orphans=0 compacted=662`: 662 nodes were removed first. The sweep exists
so that rewrites such as `Not(Not(x)) → x` can leave an inner gate unread
and have it cleaned up, as the
[factorization chapter](factorization.md) describes.

**The sweep does a lot of the work.** Over three windows of 40 seeds at
default knobs, `scripts/orphan_sweep_census.py` reads these stage counts
from the same log line:

| at this point | measured |
| --- | --- |
| orphan gates when construction hands over | 7.5 % to 7.7 % of gates, in 32 to 39 of 40 modules |
| gates the sweep removes | 15.1 % to 18.7 % of gates |
| flops the sweep removes | 2.6 % to 6.2 % of flops |
| orphan gates after the sweep | 0 |

The first two rows measure different things. An orphan is a gate nothing
holds. The sweep also removes what only an orphan held, and everything behind
a flop whose output is never read, so it removes more. Cleanup passes run in
between and raised the orphan count in all three windows, by 763 to 1,054
gates, and that rise is not attributed pass by pass.

**Why they are dead.** Every orphan present when construction hands over
traces to a site that was given a gate already built and then did not use it.
This is the first site to decline each one, over the same three windows:

| what declined the gate | share of orphans |
| --- | --- |
| associative flattening, which splices a same-op gate into its parent | 42.0 % to 43.9 % |
| constant folding | 27.6 % to 29.9 % |
| peephole rewrites | 19.7 % to 21.0 % |
| a mux whose two arms turned out equal, which drops its selector | 4.5 % to 4.8 % |
| a comparison proved constant, which drops what it compared | 3.3 % to 4.1 % |
| the frame machine's anti-collapse fallback | 0 % to 0.1 % |
| no recorded site | 0 |

More than 91 % comes from the rewrite layers, the design the factorization
chapter describes. With those layers off (`--factorization-level none`) the
orphan rate falls from 7.7 % to 0.8 %, on different designs because the level
changes what gets built. The rest comes from a builder that builds a cone and
only then learns it is not needed. Anti-collapse, the case option α was
written for, is almost absent.

**By construction is a promise about validity, and the sweep is not part of
keeping it.** With the sweep turned off, all 80 modules across two windows still
generate, and Verilator and Yosys reject none, even with thousands of orphans
left in. The validator has no general orphan-gate rule. State sharing redirects
live consumers before compaction discards the retired state nodes, so the
complete IR check examines the settled arena. The sweep gives the finished
module zero orphan gates. Option α handles the sub-trees that anti-collapse
rejects, and other construction rewrites can still leave dead gates.

The sweep has the same shape as option β, computing what is live and keeping
only that, and the difference that matters is what it follows. The sweep removes
what nothing in the IR reaches, so afterward the IR and the emitted text agree.
Pruning the dead arms of a folded `case`, which stays refused below, would have
the emitter drop gates the IR still lists as operands, so the text would disagree
with the IR.

ANVIL keeps the design. Turning the rewrites off lowers the orphan rate to 0.8 %
but raises the gates entering finalization by 77.5 %. Checking a mux's arms before
building its selector comparison, measured on one window, moves the orphan rate
from 7.7 % to 7.2 %, leaves the sweep's work about the same, and changes four of
the six modules the test suite pins byte for byte. Neither buys anything a reader
of the output could see.

**Where the two separate.** `CaseMux`, `CasezMux` and `ForFold` are the
*structured gates*, the ones that emit as a `case`, `casez` or `for`
block. Each has a *decision operand*: the selector, or the source a fold
walks over. When that operand is a constant,
`render_static_structured_gate` resolves the result at emit time and
prints only the surviving arm, or a literal. The other arms are still
ordinary gates. Each is validated, declared as a wire and driven by its
own `assign`, and nothing in the text reads it. It still counts as used
in the IR, because the structured gate still lists it as an operand, so
`count_orphan_gates` sees a consumer. (`ForFold` has no arms. It folds to
a literal, and it adds none of the signals counted below.)

**This one form accounts for almost all of it.** Over 40 modules, one per
seed at default knobs, `scripts/dead_signal_attribution.py` finds 591
signals that the text reads nowhere:

| what the signal is | signals |
| --- | ---: |
| a gate whose IR readers are all statically folded `CaseMux` or `CasezMux` blocks | **586** |
| a gate with any reader that is not folded | 0 |
| a flop `Q` register, which is not a gate at all | 5 |

On the same modules, **1,296 of 3,720** emitted structured gates fold
this way. The tool reads the IR and the emitted text from the same run,
so the two cannot describe different designs.

The warned gates are the dropped arms, never the constant selector
itself. A constant is printed inline as a literal and is never declared
as a wire, so it has nothing to warn about.

### How the gap can be closed

ANVIL can close this gap behind a knob. At the default knobs, those 591
signals are still there.

The obvious fix is to let the emitter fold and then prune the arms that
lost. That is option β above applied to a smaller population, and it is
refused for the same reason. The builders offer something better: **they
choose the decision operand before the arms.**

```rust,ignore
let sel = build_cone(g, m, pool, worklist, sel_width, depth + 1, exclude);
let datas: Vec<NodeId> = (0..n_arms)
    .map(|_| build_cone(g, m, pool, worklist, width, depth + 1, exclude))
    .collect();
```

So *"will the emitter fold this gate?"*, which only asks *"is `sel` a
constant?"*, can be answered one statement before the first arm exists.
Require a `sel` that depends on an input, and no arm is built for a
selector already known to be constant. Nothing is produced and then
filtered. It is the
same move as forcing a `Mux` selector to 1 bit, or picking `hi` and `lo`
inside a source whose width is already known, and both of those are
listed above as by-construction choices.

The code already had the mechanism. `pick_terminal_dep_bearing` picks a
terminal that depends on an input, and the hierarchy builder uses it
throughout. A regression test there names this very class in its own
comment: *"the `2'h2 == 2'h2` constant-select defect observed in sample
output"*. The recursive and frame builders that generate today's output
were passing an unconstrained `build_cone` instead, which can end its
recursion by minting a fresh constant.

The constraint ships behind `dynamic_decision_operand_prob`, default
`0.0`, so it changes no default output unless someone sets it.

**A second step is needed, because cleanup can bring the condition back.**
After every builder has finished, `finalize_generated_module` runs
ANVIL's cleanup passes, which simplify anything that only became provably
constant late in construction. A selector that depends on an input in
structure but is constant in value gets rewritten to a constant there,
which is exactly what the emitter folds on. `fold_proven_gates` and
`merge_equivalent_gates` do this, and either one alone is enough. Measured
on 2026-08-30, before the second step existed, this left 80 of 5,129
structured gates folded: only 1.6 %, but in 28 of 40 modules. Disabling
those two passes took it to zero in all 40, so on those modules no third
cause and no missed builder showed up.

So the knob applies its test and its replacement once more, in
`repair_static_fold_decision_operands`, after the last pass that can
recreate the condition. **This step is a repair that runs after
construction, not a choice made during it**, so it is a narrow exception
to the opening of this chapter rather than an instance of it. What sets it
apart from pruning is the direction. Pruning would delete the dead arms so
that the text no longer shows them. This step keeps them all and makes them
live, referenced by a real `case`, `casez` or `for` block, so the emitted
logic goes **up**. `repair_constant_output_roots` already does the same job
in the same place for output ports, and it is on by default.

**The result.** The folded structured gates go from **1,296 of 3,720
(34.8 %)** at the default to **0 of 5,129** with the knob raised, in 0 of
40 modules. The denominators differ because raising the knob draws from
the random stream, so the two columns below are different designs, not the
same modules with one property changed. That makes the rate the honest
headline rather than the counts. A test on this knob asserts elimination
rather than a reduction, because a reduction assertion stays green whether
five remain or none. Measured in the emitted text, with
`verilator --lint-only -Wall` as the oracle and over the same 40 seeds:

| | default knobs | `dynamic_decision_operand_prob = 1.0` |
| --- | --- | --- |
| signals declared | 39,139 | 43,437 |
| `UNUSEDSIGNAL` warnings | 907, **2.32 %** of declared | 284, **0.65 %** |
| `Signal is not used` (read **nowhere**) | **591** | **0** |
| … of which flop `Q` | 5 | 0 |
| `Bits of signal are not used` | 316 | 284 |

On this corpus the signals read nowhere are gone, and they were 65 % of
the warnings. What survives is the other class, signals read only in part.
No choice about a decision operand addresses those, so they are a separate
problem. The move from 316 to 284 is between different designs, so it says
nothing about this.

A repo-owned gate, `tool_matrix --decision-operand-gate`, holds this in the
downstream tools. It is described in the [knobs chapter](knobs.md).

The December 3 `all-live` sample at `79fff20a` retained 345 folds among 37,751
structured gates across seeds 1–5. All of them were in seven parent modules. Their
selector widths are one bit (73 gates), two bits (194), or three bits (78).
The parent finalizer shared the child-dependent output-repair pool with the
selector repair. Every retained fold in that sample had an earlier local
signal of the required width in the finished IR. A five-seed flat control
with memory and FSM templates disabled had zero folds among 9,188 retained
structured gates.

After trying the preferred pool, the selector repair now checks earlier
signals in the full parent pool. It reuses a signal of the same width and
leaves the child-dependent output-root policy in place. The repair follows
child input bindings when checking for feedback. For example, a two-bit child
output cannot select a parent `case` whose result drives that child's input.
An earlier two-bit parent input can supply the selector.

After this repair, `all-live` seeds 1–5 retained 32,008 structured gates and
the emitter folded none of them. The generator made 572 substitutions and
reported zero skips. The replacement spends a seeded random choice, so the
retained gate total can change as well as the fold count. The six standard
reproducibility samples were byte-identical. The hunt self-test requires zero
folds in its four dynamic-selector profiles and keeps a fold at `default`.

**The five flop `Q` registers are this same fold, not a second form.** Over
four windows, 160 modules holding 4,357 flops, all 16 unread flops are read in
the IR only by statically folded structured gates. So a dropped arm was their
only reader, and with the fold gone they have one in the text.

**One limit.** The knob ships at `0.0`, so this is a state ANVIL can reach and
not what it emits by default. Whether the default should move is an open
question.

### Signals read only in part

What survives the fix above is Verilator's other `UNUSEDSIGNAL` message, for a
signal read only in part. **Nearly all of it comes from one operator, and a
second knob closes most of it the same way: by choosing before anything is
built.**

A selectable `Slice` always reads part of its source, because a full-width
slice would be an identity. When the source is a fresh cone built for that
slice, nothing reads its other bits. But a signal with one full-width reader
has no unread bits at all. So with `slice_read_source_prob` raised, a slice
takes as its source a signal that something other than a slice already reads,
when one is wide enough, and otherwise builds a source as before.

With both knobs raised, over three windows of 40 modules, `UNUSEDSIGNAL` falls
from about 2.3 % of declared signals to about 0.1 %: 907, 952 and 835 warnings
down to 33, 35 and 35. Both knobs ship at `0.0`, so this too is a state ANVIL
can reach and not what it emits by default, and the [knobs chapter](knobs.md)
has what is left and what is not yet known.

Narrowing was the alternative: a pass after construction that computes which
bits of each gate are live and shrinks the widths. It would reach less for far
more machinery, so it is refused on cost and reach. Asking for a source only as
wide as the slice needs would make the full-width identity the operator exists
to avoid.

**The general lesson outlives this knob: a construction-time guarantee
binds the constructor.** A property of the emitted artifact holds end to
end only if nothing between construction and emission can bring the
condition back, so ask what runs in between before claiming one.

### Two assumptions the second step could not use

Choosing a replacement *after* construction turned out to differ from
choosing one *during* it, in two ways that were measured rather than
foreseen.

**The signal pool is out of date by then.** `pick_terminal_dep_bearing`
filters on the dependency record each pool entry stores, and that record
is a copy taken when the node was added. A later pass can rewrite the
node into a constant in place, and the copy keeps saying it depends on an
input. So the filter was reporting on the pool, not on the node. Over 200
modules at default knobs, entries naming a constant while recording a
non-empty dependency set number 4 of 298,975 when construction ends, and
6,782 of 298,975, in 182 of 200 modules, by the time the repairs read
them. The output-port repair called the helper 28 times on those modules,
and on 2 calls the helper that could supposedly never return a constant
returned one. So 2 of the 513 output ports ended up driven by a constant.

The repair changed the reader, not the pool: whether a node may be used as
a replacement is now decided by asking the node, through one predicate
every caller shares. Constant-driven output ports go from **2 to 0 of 513**
and the helper returns a constant on **0 of 28** calls. These figures are
at default knobs, because this repair is not behind the knob: it did change
default output, and the test suite's pinned modules were updated with it.
The stale records are still in the pool, because what was wrong was reading
a guarantee off them.

**Node order is not a topological order.** That is the next section. It
matters here because a replacement that reads the gate it replaces would
close a combinational loop, and ruling that out would be easy if every
operand had a smaller id than its gate. They do not. So the second step
prefers a **leaf**, a node with no operands at all, which needs no
assumption about order.

**When no leaf has the selector's width, it takes an existing gate instead**,
which happens in a comb-only module whose only leaves are its inputs. The
gate must have a lower id, and the step walks its fan-in to confirm it does
not read the gate being repaired. The weaker property in the next section
would make that walk redundant, but that property is observed and tested
over sampled seeds rather than proved, so the repair does not rest on it.
The step never creates a node, because a new one would outrank its reader.

If neither exists the step reports a skip and that gate stays folded. On 40
default-knob modules that is 0 of 99 repairs. On 360 comb-only modules biased
to one structured motif it is 2 of 35, down from 13 of 35 when only a leaf
could be used.

### Why a gate can read a node with a higher id

The node arena is the array holding a module's IR nodes, indexed by
`NodeId`. **A gate's operands come before it in the arena, unless the
operand is a constant.** That holds on every module measured, ANVIL's one
order-dependent consumer relies on it, and a test now watches it over
sampled seeds. The stronger claim, that every operand comes before its
gate, is false, and ANVIL has decided not to make it true.

**What was found.** The compaction pass's comment used to call
`operand_id < gate_id` an IR invariant. At default knobs, over three
windows of 40 seeds, **0.41 % to 0.52 % of gates**, in **32 to 36 of 40
modules**, read an operand with a higher id than their own. Every one of
those operands is a constant: **540 of 540** across the three windows.

**Why it does no harm.** A constant is printed inline as a literal. It
needs no statement, no wire and no depth entry, so its position in the
arena changes nothing about what is emitted. Only one consumer of node
order assumes the order at all: the metrics depth pass, which walks the
arena in ascending order. That pass gives the right answer because the
outranking operands are all constants, whose depth it reads as zero
whenever it visits them. Nothing forces them to stay constants, which is
why a test watches for it. Everywhere else the order is free: continuous
assignments do not depend on statement order, and the code that emits
procedural bodies works out its own order by walking fan-in.

**What causes it.** One pass accounts for the whole class:
`fold_mixed_associative_constants`. Disable it and the count is zero, with
the gate count essentially unmoved. It combines a gate's constant operands
into one value, then interns that value: it asks a table of existing nodes
for one and creates a node only if the table has none. Interning is where
the order is lost, and not in the way one would guess. Over the 505 times
the pass installs such a value, 279 of the installed ids outrank their gate.
The pass runs three times per module and later passes remove some of these,
so that is a different population from the gates counted in finished modules
above. A new constant appended at the end of the arena explains only 35 of
the 279. In the other
244 the value already exists and the table hands it back. ANVIL allows
several nodes with the same value, up to a configured cap, so the table
holds a list per value and returns the last entry. That entry was the
**highest**-id duplicate in all 244 cases. The choice takes no account of
which gate is asking, so it can give a gate a node that did not exist when
the gate was built.

The compaction pass whose comment made the claim is not the cause. Run
alone it produces none of these gates, and overall it removes 53 of them.

**What was decided.**

- **Do not renumber the arena to restore the order.** Renumbering would
  change every emitted artifact, and nothing depends on the stronger
  property. ANVIL promises byte-identical output for a given seed and
  knobs, and breaking that needs a beneficiary.
- **Do not make the constant table return the oldest duplicate.** This was
  measured: it removes 83 % of the class, never reaches zero, and moves
  the emitted text by reordering commutative operands. The test suite pins
  six generated modules byte for byte, and this changes three of them. That
  buys no property worth enforcing.
- **Enforce the weaker property.** If a non-constant ever outranks its gate
  on a sampled seed, a test fails, instead of a depth being under-reported
  in silence.

The arena is therefore a valid DAG that is simply not stored in
topological order. The order comes from construction, and later passes
disturb it, so far only for constants.

### Grandfather clause: bounded retry

Exactly one construction-time retry exists in the generator:
`build_cone_with_retry` rejects empty-dep-set cone roots and
retries up to 4× before accepting the last attempt. The retry is
bounded and restores a full snapshot on each attempt — it is not
"generate-then-filter" but "generate, fail-fast, retry with fresh
randomness." Any other retry-and-filter pattern in the generator
would be a design regression.

## Why not just validate after generation?

You could. But then:

- You'd need a retry loop on invalid output.
- You'd have no bound on how long generation takes (some seeds might
  produce mostly-invalid output that gets filtered to nothing).
- The generator's author would be tempted to rely on the validator
  rather than maintaining invariants, leading to silent correctness
  drift.
- Complex invariants (like dep-set non-emptiness) become much more
  expensive to check post-hoc than to maintain incrementally.

By construction is simpler, faster, and more honest about what the
generator guarantees.

## Provenance

<!--provenance-->
For maintainers. Nothing above depends on these references. They name
where the measurements and rulings are recorded in the repository, under
`docs/tasks/` and `docs/decisions/`.

- The dead-signal attribution and the fold form: `UNUSED-BITS-OF-SIGNAL.3`,
  decision `0120`.
- Choosing the decision operand before the arms, and the attribution to two
  cleanup passes: `UNUSED-BITS-OF-SIGNAL.4a1`, `UNUSED-BITS-OF-SIGNAL.4a1b`,
  decision `0122`.
- The second step: `UNUSED-BITS-OF-SIGNAL.4a1a1`, decision `0124`.
- The closing measurement in the emitted text: `UNUSED-BITS-OF-SIGNAL.4a3a`.
- The gate, and the selector widths no leaf has: `UNUSED-BITS-OF-SIGNAL.4a3b1`,
  `UNUSED-BITS-OF-SIGNAL.4a3b2`.
- The unread flop registers: `UNUSED-BITS-OF-SIGNAL.5`.
- Signals read only in part: `UNUSED-BITS-OF-SIGNAL.2`, `UNUSED-BITS-OF-SIGNAL.2a`,
  `UNUSED-BITS-OF-SIGNAL.2b`, decision `0131`.
- The stale signal pool: `POOL-INDEX-STALENESS.3`, decision `0125`.
- Node order: `IR-NODE-ORDER-CLAIM`, decision `0127`.
- The sweep's size, its causes and the ruling on them: `RULE-18-COMPACTION.1`,
  `RULE-18-COMPACTION.2`, `RULE-18-COMPACTION.3`, decision `0129`.
- Why these references sit here and not in the prose: decision `0128`.
<!--/provenance-->
