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

In CI (`cargo test`), every integration test runs the validator
after generation and fails the build if it rejects anything. This
converts invariant violations from silent bugs into loud test
failures.

### Exemplar: Rule 18 (no orphan gates)

The cleanest illustration of the doctrine in action is Rule 18 ("no
orphan gates in the emitted module"). Two enforcement paths were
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
strategies × 6 seeds at default knobs.

See `DEVELOPMENT_NOTES.md` "Rule 18 α construction-time" for the
decision record.

**What "zero orphans" is a claim about, precisely.** The check is
`count_orphan_gates` in `src/gen/module.rs`: a gate is an orphan when
**no node in the IR lists it as an operand**, and no flop field, output
drive or child-instance input holds it. That is a one-hop predicate over
the IR, and it is what Rule 18 has always meant here.

It is **not** the same question as *"does the emitted SystemVerilog
reference every wire it declares?"*, and the two give different answers
today. Measured `2026-08-30` on `mod_7_0000` at seed 7 — the same file
under both readings — ANVIL logs `orphans=0` after compaction while
`verilator --lint-only -Wall` reports 27 signals it finds no reader for.
Both are right about what they ask. They separate wherever a rendering
does not turn an IR operand into a textual reference.

**The gap is now attributed, and it is one form.** `UNUSED-BITS-OF-SIGNAL.3`
measured it with
`scripts/dead_signal_attribution.py`,
which reads the IR graph and the artifact it describes out of one
`anvil-mcp` session so the two cannot be different runs. Over 40 modules
(one per seed, default knobs): of **591** signals read nowhere, **586 —
99.2 %** — are gates every one of whose IR readers is a **statically
folded** `CaseMux` or `CasezMux`; **none** has a live reader; the
remaining **5** are flop `Q` registers, which are not gate nodes at all.

The mechanism is `render_static_structured_gate`. When a `CaseMux` /
`CasezMux` / `ForFold` has a **constant** decision operand — the
selector, or the fold source — the emitter resolves the result at emit
time and prints only the surviving arm, or a literal. Every other arm is
an ordinary gate: interned, validated, declared as a wire, driven by its
own `assign`, and read by nobody. It is still *used* in the IR, because
the `CaseMux` node still lists it as an operand, so `count_orphan_gates`
sees a consumer. On the same corpus **1,296 of 3,720** emitted
structured gates are statically folded.

**Two earlier guesses in this paragraph were wrong, and the reason is
worth keeping.** It used to name `render_gate` folding a `Slice` of a
`Constant` to a literal, and `CaseMux` / `CasezMux` rendering operands
as `case` **labels**. Both of those forms consume `Constant` nodes — and
a constant is never declared as a wire, so neither can produce a warned
signal at all. The plausible hypothesis and the measured one were
different forms in the same function's neighbourhood. The ruling is
decision `0120`.

**And the treatment is α, so β above stands unamended.** The obvious
fix — let the emitter fold, then prune the arms that lost — is option β
applied to a narrower population, and decision `0122` refuses it on
exactly the grounds this section already gives. It does not have to be
argued past, because a better option sits one recursion level upstream.
In every structured builder the **decision operand is chosen before the
arms**:

```rust,ignore
let sel = build_cone(g, m, pool, worklist, sel_width, depth + 1, exclude);
let datas: Vec<NodeId> = (0..n_arms)
    .map(|_| build_cone(g, m, pool, worklist, width, depth + 1, exclude))
    .collect();
```

So *"will the emitter fold this gate?"* — which is just *"is `sel` a
`Constant`?"* — is answerable one statement before the first arm exists.
Constrain `sel` there and no arm that will be dropped is ever built.
Nothing is produced and then filtered, and no live set is computed: it is
the same move as forcing a `Mux` selector to 1 bit, or picking `hi`/`lo`
inside an already-chosen source's width. Both are listed above as α.

**This is not a new discipline — the codebase already had it.** The
mechanism is `pick_terminal_dep_bearing`, which skips pool entries with
an empty `DepSet`. It is used throughout the hierarchy builder, and a
regression test already guards the bridge — one whose own comment names
this very class, *"the `2'h2 == 2'h2` constant-select defect observed in
sample output"*. The retired pool-only builders applied it to this exact
operand; the live recursive and frame lanes passed an unconstrained
`build_cone`, whose terminal fallback mints a fresh constant. So the fix
is an existing discipline reaching one more site.

> **Correction — that filter is over an INDEX, and this sentence used to
> claim it was structural.** It read *"a `Constant`'s `DepSet` is empty,
> so it structurally cannot return one."* `SignalPool` stores a **copy**
> of each node's `DepSet` taken when the node was added, so the sentence
> is a claim about the pool rather than about the pick, and any write
> that changes what a node *is* without rewriting that copy falsifies it.
> Measured `2026-08-30` over 200 modules, one per seed, at default knobs
> ([`0125`](https://github.com/rdje/anvil/blob/main/docs/decisions/0125-a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it.md)):
> pool entries naming a `Node::Constant` while recording a non-empty
> `DepSet` number **4 of 298,975** as construction leaves the pool, and
> **6,782 of 298,975** — in **182 of 200** modules — where
> `finalize_generated_module`'s repairs read it. The **construction-time**
> writer is not a cleanup pass at all: `intern_gate` can return the id of
> a node it did not create, so the caller records the *asked-for* gate's
> `DepSet` against a `Node::Constant`. **Repaired at the reader at
> `POOL-INDEX-STALENESS.3`:** admissibility is now a property of the
> node, decided by one predicate that both picker tiers and all eleven
> `hierarchy.rs` pre-check guards call, with the default-on repair
> asserting its own result as a floor. Constant-driven output ports go
> **2 → 0 of 513** and the picker returns a `Node::Constant` on **0 of
> 28** calls. The index itself is untouched and still carries its stale
> records — deleting `PoolEntry`'s duplicate `DepSet` is option (v),
> deferred with its own owner — because what was wrong was never the
> index, it was reading a guarantee off one.

The constraint ships behind `dynamic_decision_operand_prob`, default
`0.0` (`UNUSED-BITS-OF-SIGNAL.4a1`), like every comparable capability
here, so default output is byte-identical until someone rules otherwise.

**It reduces the class rather than eliminating it, and the remainder is a
second, later producer rather than this constraint failing.** After every
builder has finished, `finalize_generated_module` runs ANVIL's own
downstream-clean cleanup passes, whose stated job is that *"exact
constants and constant-selector muxes do not survive purely because the
proof became visible late"*. A decision operand that is structurally
dep-bearing but **semantically** constant is canonicalized into a
constant there — re-creating the emitter's fold condition after
construction is over. Measured over 3 motifs × 3 strategies × 8 seeds:
**258 → 5** foldable structured gates with the knob raised.

Two passes do it, and each is **individually** sufficient:
`fold_proven_gates` and `merge_equivalent_gates`. (`0122` §(D) — the
first attribution named four, inferring redundancy from *"disabling any
one changes nothing"*, which cannot separate two causes from four.)

**On the population ANVIL actually emits, that residue is larger and far
more widespread than the fixture showed.** The `258 → 5` above comes from
a fixture that forces one block motif at a time at probability `1.0`,
with `max_depth = 3`, no flops and no combinational muxes — the right
shape for attributing a cause, the wrong one for a share. Measured over
40 modules, one per seed, at **default** knobs: **1,296 of 3,720**
structured gates are statically folded with the knob at its `0.0`
default (34.8 %, in 37 of 40 modules), and **80 of 5,129** survive with
the knob at `1.0` — 1.6 %, but present in **28 of 40 modules**. The two
magnitudes are not comparable and no ratio between them is published;
what changed is the *character*, from a rare tail to most modules.

And the residue is **entirely** post-construction, measured rather than
argued: disabling exactly those two passes takes it to **zero in every
one of the 40 modules**. There is no third producer, and no builder ANVIL
forgot to constrain.

The treatment, ruled at
[`0124`](https://github.com/rdje/anvil/blob/main/docs/decisions/0124-an-operand-is-substituted-not-filtered.md)
and landed at `UNUSED-BITS-OF-SIGNAL.4a1a1`, is the **same act at a
second call site**: the emitter's own predicate and a dep-bearing
terminal again, run once more after the last pass that can re-create the
condition. **That is still α.** Substituting an operand is not
filtering — nothing built is discarded, and the arms that were dead in
the text become *referenced* by a real `case` / `casez` / `for` block, so
the emitted logic goes **up**. It is also parity with a repair this
pipeline already ships default-on: `repair_constant_output_roots`
re-establishes a construction-time property broken by the *same* passes,
in the *same* slot.

**Measured after it landed**, 40 modules one per seed at default knobs:
the structured gates the emitter resolves away go from **1,296 of 3,720
(34.8 %)** at the default to **0 of 5,129** with the knob raised — in
**0 of 40** modules rather than 28. The class is closed on that corpus,
and the knob's own test asserts elimination rather than a reduction,
because a reduction assertion stays green whether the residue is five or
zero.

**And measured in the artifact, which is what the objective is about.**
Re-running the dead-signal attribution over the same 40 seeds, with
`verilator --lint-only -Wall` as the oracle and an independent census
agreeing on the identical files:

| | default knobs | `dynamic_decision_operand_prob = 1.0` |
| --- | --- | --- |
| signals declared | 39,139 | 43,436 |
| `UNUSEDSIGNAL` warnings | 907 — **2.32 %** of declared | 284 — **0.65 %** |
| `Signal is not used` (read **nowhere**) | **591** | **0** |
| … of which flop `Q` | 5 | 0 |
| `Bits of signal are not used` | 316 | 284 |

The dominant class — 65 % of ANVIL's `UNUSEDSIGNAL` warnings, and the one
this whole line of work opened on — is **gone** on that corpus, and the
warning *rate* falls by 71.8 %. The rate is the honest headline rather
than the raw counts, because raising the knob draws from the RNG: the two
arms are different designs, not the same modules with one property
changed.

Everything that survives is the *other* class, `Bits of signal are not
used` — signals read only in part, which no construction-time choice about
a decision operand addresses and which is tracked separately.

**Two limits, stated where the number is.** The knob ships at `0.0`, so
this is a *reachable* state and not what ANVIL emits by default; whether
the default should move is a separate question nobody has ruled. And the
five flop `Q` registers reaching zero is **evidence, not proof**, that
they were a sub-case of the same fold rather than a second form — the
corpora differ, so their absence is consistent with both.

**Two things the landing found, which are worth more than the fix.**
Selecting a replacement *after* construction is not the same act as
selecting one *during* it, and both differences were measured rather
than anticipated. The signal pool is a **stale index** by then —
`fold_proven_gates` rewrites a gate into a constant in place and the
pool entry keeps its old dependency record, so the helper that
"structurally cannot return a constant" returned four of them in ten
repairs — since fixed for both entry points at
`POOL-INDEX-STALENESS.3`, by asking the node instead. And
`operand_id < gate_id`, which the compaction pass calls an
IR invariant and which is the natural guard against substituting a node
that reads the gate, is **false** on the default artifact. The repair
therefore takes only a **leaf endpoint** — a node with no operands at
all, whose fan-in is empty — so no reachability question arises. Both
findings have their own trees: `POOL-INDEX-STALENESS` and
`IR-NODE-ORDER-CLAIM`.

**How false.** Measured `2026-09-01` at default knobs over three
windows of 40 seeds: **0.41 %–0.52 % of gates**, in **32–36 of 40
modules**, read an operand whose `NodeId` is at or above their own.
The rate is given as an interval because it is one — a single window
reads as more precise than it is. What does *not* vary is the kind:
**540 of 540** of those operands, across all three windows, are
constants.

**And why.** One post-construction pass accounts for the whole class:
disable `fold_mixed_associative_constants` and the count is `0`, with
the gate denominator unmoved. It aggregates a gate's constant operands
into a single value and interns it — and the interning is where the
ordering is lost, in a way worth stating precisely, because the
obvious guess is wrong. The obvious guess is that a new constant is
appended at the end of the arena; that happens, but it is only **35 of
279** cases. In **244 of 279**, the value already exists and the
dedup table simply **hands it back** — returning the **highest-id**
duplicate of that `(width, value)`, measured in **244 of 244** reuse
cases. A table keyed by *value* has no notion of *position*, so it can
give a gate a node that did not exist when the gate was built.

The compaction pass whose comment states the invariant is the one pass
measured *not* to break it: it is a **net** remover of 53 of these
gates and produces none on its own. So the arena is a valid DAG that is
simply not stored in topological order — the ordering is an artefact of
construction that a later pass is free to disturb, and nothing today
re-establishes it.

**The ruling, and why it is not "fix the ordering".** Every consumer of
node order was enumerated and only one assumes it: `metrics`' depth
pass, which walks the arena ascending. It is sound *because* the
outranking operands are all constants — a constant is emitted as an
inline literal, so it needs no statement, no wire and no depth entry,
and the procedural projections derive their own topological order
rather than assuming one. Nothing depends on the invariant, so
renumbering the arena to restore it would change every emitted artifact
for no beneficiary, and is refused. A one-word alternative — have the
constant dedup table hand back the *oldest* duplicate instead of the
newest — was **measured rather than argued**: it removes 83 % of the
class, reaches no threshold worth gating, and moves the emitted text by
reordering commutative operands. Refused with the number.

What replaces the false claim is the weaker one that is **true**, and
it is now gated: **a gate's operands precede it, unless the operand is
a constant.** That is the property the emitter and the metrics actually
rely on. The day a non-constant outranks its gate, a test fails instead
of a depth being silently under-reported.

The general lesson outlives this knob: **a construction-time guarantee
binds the constructor.** A property of the *emitted artifact* holds end
to end only if nothing between construction and emission can
re-establish the condition — so ask what runs in between before claiming
one.

This is stated here rather than left implied, because *"zero orphan
gates"* is the kind of sentence a reader carries into the emitted RTL,
where it does not hold in the form they expect.

A second caution on the same sentence: *"4 strategies"* counts
`graph-first`, which is a deprecated alias for `interleaved` and
produces byte-identical output, so it is **3** independent strategies.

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
