---
id: an-operand-is-substituted-not-filtered
title: An operand is **substituted, not filtered** — the construction constraint is re-applied where a later pass can undo it
answers:
  - "how does anvil stop the cleanup passes re-creating a statically folded case mux"
  - "what share of structured gates are still statically folded when dynamic_decision_operand_prob is raised"
  - "is repairing a decision operand after the proof passes generate-then-filter"
  - "why does anvil not resolve a constant-selector case mux in the ir the way fold_proven_gates resolves a mux"
  - "why do fold_proven_gates and merge_equivalent_gates not decline to constant-fold a decision operand"
  - "what is the denominator of anvil's static fold counters"
  - "is the static fold residue caused by a builder anvil forgot to constrain"
date: 2026-08-30
status: accepted
tags: [decision, generation, emission, by-construction, cleanup-passes, downstream-lint, verilator, rejected-alternatives, honest-limits]
evidence: src/gen/module.rs `finalize_generated_module` (the pass order, and the slot this ruling reuses) + `repair_constant_output_roots` (the shipped precedent -- a construction-time property re-established after the same passes, with the same helper) + `output_root_has_empty_deps`; src/gen/cone/motifs.rs `dynamic_decision_operand` (the act this ruling re-applies); src/gen/cone/terminals.rs `pick_terminal_dep_bearing` (the replacement); src/ir/compact.rs `fold_proven_gates` (the in-place constant-ization, and its `GateOp::Mux` constant-selector branch -- the asymmetry option (iii) would extend) + `merge_equivalent_gates` (the remap onto an existing `Node::Constant`); src/emit/sv.rs `resolve_static_structured_gate` (the single fold condition); src/metrics.rs `static_structured_folds` + `gates_by_kind` (numerator and denominator, one walk each over the same finished IR); scripts/static_fold_residue_census.py (the producer of every figure below); docs/decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md (the ruling this completes, and its §(A) correction); book/src/by-construction.md (the option-beta rejection); docs/tasks/UNUSED-BITS-OF-SIGNAL.md (`.4a1a` this ruling, `.4a1a1` the implementation)
reverify: "grep -qF 'let replacement = cone::pick_terminal_dep_bearing(g, m, pool, *width, None);' src/gen/module.rs && grep -qF 'fn repair_constant_output_roots(g: &mut Generator, m: &mut Module, pool: &mut SignalPool) -> u32 {' src/gen/module.rs && grep -qF 'if op == GateOp::Mux && operands.len() == 3 {' src/ir/compact.rs && grep -qF 'm.nodes[node_id as usize] = Node::Constant { width, value };' src/ir/compact.rs && grep -qF 'if !matches!(m.nodes[operand as usize], Node::Constant { .. }) {' src/gen/cone/motifs.rs && grep -qF 'pick_terminal_dep_bearing(g, m, pool, width, exclude)' src/gen/cone/motifs.rs && grep -qF 'if crate::emit::sv::resolve_static_structured_gate(*op, operands, *width, m).is_none() {' src/metrics.rs   # SEVEN STRUCTURAL LEGS, and together they ARE the argument rather than decoration. Legs 1-2 are the PRECEDENT the ruling rests on: a shipped, default-on repair that re-establishes a construction-time property AFTER the same cleanup passes destroy it, using the same replacement helper -- so (i) is parity, not a novel post-hoc rewrite. Leg 3 is the ASYMMETRY inside fold_proven_gates: the two-arm sibling gets its constant-selector resolution in the IR and the n-arm siblings do not, which is what makes option (iii) available at all and what §(e) refuses. Leg 4 is the in-place constant-ization that is one of the two measured causes. Legs 5-6 are the ACT being re-applied -- the emitter's own predicate and the replacement -- so the repair is one mechanism at two call sites rather than a second mechanism. Leg 7 is the counter reading the emitter's condition, which is what makes the numerator trustworthy. IF LEG 3 EVER MATCHES A CaseMux/CasezMux/ForFold ARM TOO, option (iii) has been adopted somewhere and this record must be revisited rather than trusted. NO POPULATION FIGURE IS RE-DERIVED HERE, exactly as 0118/0119/0120/0122 excluded theirs and for the same reason: those numbers need a release binary and 120 process invocations, so they sit in the ineligible half 0117 measures. Their producer is in the ## Re-derivation section. DATED OBSERVATION per 0114, 2026-08-30, from scripts/static_fold_residue_census.py: control 1296 of 3720 structured gates folded (34.8 %, 37 of 40 modules); treated 80 of 5129 (1.6 %, 28 of 40); treated with fold_proven_gates and merge_equivalent_gates disabled, 0 of 5358 (0 of 40 modules)."
---

# 0124 — An operand is substituted, not filtered

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `UNUSED-BITS-OF-SIGNAL.4a1a`
- Completes: [`0122`](0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md)
  §(A), which recorded the residue as a correction and left its treatment unruled

## Context

[`0122`](0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md)
ruled that a structured gate's **decision operand** — operand 0, the `case`/`casez`
selector or the fold source — is constrained at **construction**, so no arm the emitter
will drop is ever built. `UNUSED-BITS-OF-SIGNAL.4a1` landed that as
`dynamic_decision_operand_prob`, and its own acceptance then falsified half of the ruling
it was implementing: the constraint is **necessary and not sufficient**. After every
builder has finished, `finalize_generated_module` runs ANVIL's downstream-clean cleanup
passes, and a decision operand that is structurally dep-bearing but **semantically**
constant is canonicalized back into a `Node::Constant` there — re-creating the emitter's
fold condition after construction is over (`0122` §(A)).

`.4a1b` then attributed that residue to **two** passes, each individually sufficient
(`0122` §(D)): `fold_proven_gates`, which rewrites a provably-exact gate into a
`Node::Constant` **in place**, and `merge_equivalent_gates`, which **remaps** a gate onto
an existing `Node::Constant` carrying the same proof. Two different routes to one outcome.

Both of those measurements were taken on the
`dynamic_decision_operand_reduces_static_folds_end_to_end` **fixture**, which forces one
block motif at a time at probability `1.0`, with `max_depth = 3`, no flops and no
combinational muxes. That is not the population ANVIL emits at default knobs, and
`.4a1a`'s acceptance said so in terms: *state the share on the real corpus rather than
reusing the fixture number.* This record is that measurement and the ruling it supports.

## The measurement

`2026-08-30`, `scripts/static_fold_residue_census.py`, 40 modules — one per seed, seeds
1–40 — at **default knobs**. Numerator and denominator come from **one** `anvil
--introspect` invocation per module: `num_statically_folded_{case_mux,casez_mux,for_fold}_blocks`
(derived through `emit::sv::resolve_static_structured_gate`, the function the emitter
renders from) against `gate_kind_histogram` (`Metrics::gates_by_kind`, the `Node::Gate`
population of the **finished** IR). Two walks over the same `Module` in the same run, so
there is no *"did the two runs agree?"* assumption to be wrong about.

| arm | structured gates present | statically folded | share | modules carrying a fold |
| --- | --- | --- | --- | --- |
| control — knob at its `0.0` default | 3,720 | 1,296 | **34.8 %** | 37 / 40 |
| treated — knob at `1.0` | 5,129 | **80** | **1.6 %** | **28 / 40** |
| treated, `fold_proven_gates` + `merge_equivalent_gates` disabled | 5,358 | **0** | 0.0 % | **0 / 40** |

Three things follow, and each is load-bearing for the ruling.

**(1) The control reproduces `0120`'s figures cell for cell, from a different surface.**
`0120` published *1,296 of 3,720* — `case_mux 679/1472`, `casez_mux 600/1382`,
`for_fold 17/866` — measured by `scripts/dead_signal_attribution.py` out of an `anvil-mcp`
session. This census re-derives all six numbers from ANVIL's **own published metrics**,
and every one matches to the unit. Two instruments sharing no code agreeing exactly is the
strongest corroboration this tree has produced.

**(2) The residue is entirely post-construction, and that is now measured rather than
argued.** `0122`'s *Consequences* stated a falsifiable claim — *if a statically folded
structured gate is ever observed whose decision operand was not a `Node::Constant` at
construction time, §(c)'s mechanism is wrong.* Disabling exactly the two attributed passes
on this corpus, at the same knob value, takes the residue to **0 in every one of the 40
modules**. There is no third producer, and no builder ANVIL forgot to constrain — which is
corroborated structurally too: the only six sites that construct these gates are the three
recursive builders `.4a1` constrained and the three pool-only builders on the retired
`build_graph_first` lane.

**(3) The fixture understated the residue's PREVALENCE, which is the part that changes the
stakes.** The two numbers are not comparable in magnitude — the fixture is a deliberately
narrowed population — so this record does not publish a ratio between them. What *is*
comparable is character: `5` reads as a rare tail, and on the population ANVIL actually
emits the residue is in **28 of 40 modules**. A treatment could have been declined as
immaterial on the fixture's number. It cannot be on this one.

### A denominator finding, recorded because it was nearly published wrong

`num_case_mux_blocks` / `num_casez_mux_blocks` / `num_for_fold_blocks` count blocks
**BUILT** — one increment per builder call, including calls whose interned node was a
duplicate and calls whose node was later merged or compacted away. The fold counters'
population is the gates **PRESENT** in the finished IR. On this corpus those are **6,971**
and **3,720**: dividing one by the other gives `18.6 %`, a ratio of two different sets and
[`0071`](0071-a-provenance-tag-is-a-self-tick.md) §(d)'s *"a number taken from a surface
other than the one being reported"*. The first draft of this measurement did exactly that.

So `.4a2` landed a numerator whose denominator ANVIL publishes only in
`gate_kind_histogram`, and nothing said which set to divide by. The census now prints
**built, present and folded** side by side, divides only by `present`, and **floors** at
`folded > present` for any op in any module — the check that would have caught the wrong
denominator had it been wrong in the other direction.

## Decision

### (a) THE RULING — re-apply the construction constraint after the passes that undo it. One mechanism, two call sites.

`dynamic_decision_operand` (`src/gen/cone/motifs.rs`) is already exactly the right act: it
tests the **emitter's own** condition (*is operand 0 a `Node::Constant`?*) and, if so,
substitutes `pick_terminal_dep_bearing`, which structurally cannot return a `Constant`.
`.4a1` placed it at the one point where the condition could arise **then**. The cleanup
passes create the condition a second time, at a point construction cannot see.

The treatment is to run **the same predicate and the same replacement** once more, after
the last pass that can create the condition and before compaction — the slot
`repair_constant_output_roots` already occupies.

That makes this **one mechanism with two call sites**, not a second mechanism
(`feedback_full_factorization`). It is the same shape `.4a2` established for the fold
condition itself — *one condition, two readers* — applied to the constraint that mirrors it.

### (b) It is PARITY with a shipped, default-on repair, and that is the sharpest fact here

`finalize_generated_module` already contains this exact move, for a sibling property:

```rust
// Output roots must remain functions of primary inputs and/or leaf
// endpoints rather than collapsing to trivial constants after the
// late proof-cleanup passes.
let repaired_constant_drives = repair_constant_output_roots(g, m, pool);
```

| | `repair_constant_output_roots` (shipped) | the decision-operand repair (this ruling) |
| --- | --- | --- |
| property broken by | the late proof-cleanup passes | the late proof-cleanup passes |
| detected with | `output_root_has_empty_deps` | *is operand 0 a `Node::Constant`?* |
| repaired with | `pick_terminal_dep_bearing` | `pick_terminal_dep_bearing` |
| runs | after the last `fold_proven_gates` round, before compaction | the same slot |
| default | **on** | behind `dynamic_decision_operand_prob`, default `0.0` |

The pattern is not new, the placement is not new, and the helper is not new. `0122` §(d)
found the same kind of parity one level upstream — two builder lanes disagreeing about one
operand. This is that argument arriving one stage later, in the pass pipeline.

### (c) It is NOT option β, and the distinction is sharper than the one option (ii) failed

`book/src/by-construction.md` rejects **β** — *let the generator produce orphans, compute
the live set at emission time, emit only the live set* — and `0122` §(b) refused
fold-and-prune **by** that rejection.

A repair is the opposite operation, not a milder version of it:

- **Nothing is discarded.** β removes what was built. This *rescues* it: the arms were
  dead in the emitted text, and after the substitution every one of them is referenced by
  a real `case` / `casez` / `for` block. The population of emitted logic goes **up**.
- **No liveness set is computed.** The test is one node and one variant check, exactly as
  it is at the builders. There is no analysis over a finished IR.
- **It is the same act the doctrine already sanctioned** at construction. If substituting
  this operand is α at the builders, it does not become β because a pass put the constant
  back.

The leaf's own framing anticipated this — *it substitutes an operand rather than
discarding a computed live set, which may or may not survive that test.* It survives it,
and it survives on a stronger ground than the leaf offered: the repository already ships
the identical move for a sibling property, default-on, and has since long before this tree
opened.

### (d) Option (ii) — a *semantic* constraint at construction — is REFUSED, and now measured

`0122` §(A) already recorded it as structurally incomplete: the proof *becomes visible
late* — `src/gen/module.rs` says so in its own comment — so no construction-time semantic
check can be total. The measurement puts a size on that: **28 of 40 modules** carry a
residue that a construction-time check, of any strength, cannot see, because the condition
does not exist yet when the builder runs.

### (e) Option (iii) — resolve the structured gate in the IR — is REFUSED, and it is the option with the best precedent

This is the one that deserved real argument, because the asymmetry that makes it available
sits **inside one of the two causal passes**. `fold_proven_gates` handles a constant
selector for the two-arm sibling and for nobody else:

```rust
if op == GateOp::Mux && operands.len() == 3 {
    // … if the selector is provably constant, remap this node to the chosen arm
```

For `CaseMux` / `CasezMux` / `ForFold` there is no such branch; the emitter compensates at
emit time, which is precisely how the arms end up dead in the text (`0120`). Extending
that branch to the n-arm siblings would be parity with the pass's own behaviour — a
genuinely strong precedent, and a *narrower* β argument than option (ii)'s, because the
orphaning would be a consequence of an algebraic rewrite rather than of a liveness scan,
and `compact_node_ids` already exists to clean up after exactly that class of rewrite.

It is refused on three grounds, none of them the β doctrine:

1. **It deletes the constructions this generator exists to produce.** ANVIL's product goal
   is *legal, reproducible, unusual RTL* with tool-ingestible complexity, and the whole
   structured-emission lane exists to emit `case` / `casez` / `for` blocks. On the residue,
   option (a) converts 80 degenerate constructions into 80 **real emitted blocks**; option
   (iii) removes them. Both close the dead-signal class; only one of them is the direction
   this project is going.
2. **It would split one property across two opposite mechanisms.** The same knob would
   *substitute the operand* when the constant appeared at construction and *delete the
   gate* when it appeared afterwards — the same defect treated two ways depending on when
   it arose. §(a) is one act at two sites; this is two acts for one property.
3. **It moves the denominator, so the counter `.4a2` landed stops discriminating.** Under
   §(a) the structured-gate population is preserved and the folded count falls to zero —
   *no longer foldable*. Under (iii) both fall, and the metric cannot tell *no longer
   foldable* from *no longer there*. The measurement above depends on that denominator
   holding still.

**Recorded rather than dismissed**, because ground 1 is a product judgement and not a
proof: if ANVIL's objective ever weights node economy above structured-construct yield,
(iii) is the better answer and this section is where to start.

### (f) Option (iii-b) — have the passes DECLINE the canonicalization — is REFUSED

Making `fold_proven_gates` and `merge_equivalent_gates` skip a node that is some structured
gate's decision operand would keep the property an **invariant** rather than a repair,
which is genuinely attractive. It is refused on two grounds:

- **Its totality is bounded by a measurement, not by an argument.** It is total over
  exactly the passes measured to be causes today. Any future pass that constant-izes a node
  re-opens the class silently, in a repository whose own history has this class re-appearing
  at each new stage. A repair placed **after** every pass is total with respect to whatever
  runs upstream of it, measured or not.
- **It couples two general-purpose IR cleanup passes to an emission concern**, and requires
  each to carry a reverse index from node to structured-gate consumers — where the repair
  needs no index at all. It would also, deliberately, leave in the module a gate the pass
  had just **proved** constant, which is the exact node class those passes were added to
  remove; the downstream cost of that is unmeasured, and this ruling declines to incur an
  unmeasured cost to avoid a measured one.

### (g) Reach, and the accepted limit stated rather than implied

The repair reaches the **80** structured gates (1.6 % of 5,129) that survive at
`dynamic_decision_operand_prob = 1.0` on the default population, in 28 of 40 modules. It
reaches **none** of the `Bits of signal are not used` class — that is
`UNUSED-BITS-OF-SIGNAL.2`'s and disjoint — and none of the 5 flop `Q` registers, which are
`.5`'s.

**No dead-signal figure is claimed here.** Each residual folded gate strands its losing
arms, but *how many `UNUSEDSIGNAL` warnings the repair removes* is a measurement over
emitted artifacts that this record does not take. `UNUSED-BITS-OF-SIGNAL.4a3` owns the
closing measurement and must produce it rather than derive it from these counts.

**The accepted limit is unchanged from `0122` §(h) and is repeated because the reach above
invites the wrong reading:** the knob ships at `0.0`, so this repair changes nothing in
default output. Every figure in this record's treated arm describes a *reachable* state,
not a default artifact.

## Consequences

- `UNUSED-BITS-OF-SIGNAL.4a1a1` is registered for the implementation and inherits this
  shape: `dynamic_decision_operand`'s predicate and replacement hoisted into a repair
  callable from `finalize_generated_module`, gated on the same knob, placed after the last
  `fold_proven_gates` round and before `compact_node_ids`; DUT byte-identical at the
  default, so `tests/snapshots.rs` is untouched by the landing commit.
- **Two implementation facts the child must handle rather than discover.** A structured
  gate's `deps` field is supplied at `intern_gate` time and goes **stale** when an operand
  is swapped afterwards, so the repair recomputes it from the new operand set — the
  existing `repair_constant_output_roots` never hits this because it rewrites `m.drives`
  and not a gate's operands. And the displaced `Node::Constant` is not a `Node::Gate`, so
  it can never become an orphan gate; if it becomes unreachable, `compact_node_ids` removes
  it in the same pipeline.
- **A falsifiable claim, stated so it can be checked rather than trusted:** after the
  repair, `num_statically_folded_*_blocks` summed over this corpus at `1.0` must be **0**.
  If it is not, some pass downstream of the repair's slot also creates the condition, and
  the slot is wrong — revisit this record rather than move the call and re-measure until
  it passes.
- `0122` §(A)'s residue stops being an open correction and becomes an owned treatment.
  §(c) of that record remains true of construction and false of the artifact, exactly as
  its own correction says; this record is the other half.
- The census is a new instrument, not a gate: it shells out to a built binary, and its exit
  code is instrument health.

## Re-derivation

The structural legs are in the `reverify:` field and re-run with
`python3 scripts/reverify_run.py --changed`. Every population figure above comes from:

```bash
python3 scripts/static_fold_residue_census.py --self-test    # 9 rows, no binary needed
cargo build --release
python3 scripts/static_fold_residue_census.py                # the first two rows
python3 scripts/static_fold_residue_census.py --attribute    # adds the third row
```

`--attribute` mutates `src/ir/compact.rs` through `scripts/negative_control.sh`, restores
it, and rebuilds; check `git status` is clean afterwards and that a plain re-run reproduces
the control row.

The two facts a reader should check by hand, because they are the ruling and not the
measurement, are the **precedent** in §(b) and the **asymmetry** in §(e):

```bash
grep -n -B4 -A12 'fn repair_constant_output_roots' src/gen/module.rs   # the shipped repair
grep -n -A22 'fn dynamic_decision_operand' src/gen/cone/motifs.rs      # the act it re-applies
grep -n -A20 'if op == GateOp::Mux && operands.len() == 3' src/ir/compact.rs  # Mux only
```

## Amendment `2026-11-06`, additive, at `UNUSED-BITS-OF-SIGNAL.4a3b1`

The falsifiable claim above stays true of the corpus it names: **0 of 5,129** on 40 default-knob
modules, re-measured. A comb-only corpus found a residue this record did not anticipate, and its
cause is a third one: not a downstream pass and not the slot, but a selector width no leaf has. A
comb-only module's only leaves are its inputs. The repair now falls back to an existing lower-id gate
whose fan-in has been walked. Over 360 comb-only modules, skips go **13 → 2 of 35**, and default-knob
repairs stay **0 of 99** skipped. The remaining 2 have no admissible source of that width at all, so
those two gates stay folded and the count stays reported.

