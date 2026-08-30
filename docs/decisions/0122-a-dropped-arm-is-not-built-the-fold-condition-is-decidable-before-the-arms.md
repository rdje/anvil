---
id: a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms
title: A dropped arm is **not built** — the fold condition is decidable one statement before the arms, so the treatment is α and not β
answers:
  - "how should anvil stop emitting statically folded case arms"
  - "is pruning a folded case arm generate-then-filter"
  - "why does anvil not just stop folding constant-selector case muxes"
  - "what breaks if render_static_structured_gate stops folding"
  - "why does the pool-only case mux never fold statically"
  - "which anvil builders can produce a constant selector"
  - "what share of unusedsignal does a construction-time selector constraint reach"
  - "what happened to the five dead flop q registers"
  - "does anvil count how many structured blocks emit no block"
date: 2026-08-30
status: accepted
tags: [decision, emission, generation, by-construction, downstream-lint, verilator, iverilog, rejected-alternatives, honest-limits]
evidence: src/gen/cone/motifs.rs `build_case_mux_recursive` / `build_casez_mux_recursive` / `build_for_fold_recursive` (the decision operand built before the arms, unconstrained) and `build_case_mux_pool_only` / `build_casez_mux_pool_only` / `build_for_fold_pool_only` (the same operand, constrained -- the sibling already doing it); src/gen/cone/terminals.rs `pick_terminal_dep_bearing` (the constraint) + `pick_terminal` (the fresh-constant fallback) + `node_deps` (the bridge); src/emit/sv.rs `render_static_structured_gate` (the fold condition this ruling mirrors); DEVELOPMENT_NOTES.md "Icarus compile axis and static structured-gate lowering" (2026-06-05, why the fold exists); docs/decisions/0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md (the attribution this rules on); book/src/by-construction.md (the option-beta rejection option (ii) collides with); docs/tasks/UNUSED-BITS-OF-SIGNAL.md (`.4` this ruling, `.4a` the implementation, `.5` the deferred flop-Q class)
reverify: "grep -A2 'let sel = build_cone(g, m, pool, worklist, sel_width, depth + 1, exclude);' src/gen/cone/motifs.rs | grep -qF 'let datas: Vec<NodeId> = (0..n_arms)' && grep -qF 'let sel = pick_terminal_dep_bearing(g, m, pool, sel_width, None);' src/gen/cone/motifs.rs && grep -qF 'Node::Constant { .. } => DepSet::new(),' src/gen/cone/terminals.rs && grep -qF 'filter(|e| !e.deps.is_empty())' src/gen/cone/terminals.rs && grep -qF 'pick_terminal: terminal_reuse_prob missed; emit fresh constant' src/gen/cone/terminals.rs && grep -qF 'let sel = constant_value(m, operands[0])?;' src/emit/sv.rs   # SIX STRUCTURAL LEGS, and together they ARE the ruling's argument rather than decoration. Leg 1 is the whole basis of the decision -- in the recursive builder the decision operand is bound BEFORE the arms vector, so the emitter's fold condition is decidable one statement before the first arm exists; if that ordering is ever inverted the treatment stops being construction-time and this record must be revisited rather than trusted. Leg 2 is the sibling that already applies the constraint, which is why the fix is PARITY and not a new discipline. Legs 3 and 4 are the bridge that makes that sibling airtight -- a Constant's DepSet is empty and the helper filters empty DepSets, so pick_terminal_dep_bearing structurally cannot return a Constant. Leg 5 is the actual producer of the defect -- the unconstrained path mints a FRESH constant when terminal_reuse_prob misses. Leg 6 is the emitter's exact condition, which the ruling adopts verbatim as the generator's predicate so the two are complementary by construction rather than approximately. NO POPULATION FIGURE IS RE-DERIVED HERE, exactly as 0118, 0119 and 0120 excluded theirs and for the same reason: those numbers need a built binary, a written corpus and a shell-out to verilator, so they sit in the ineligible half 0117 measures. Their command is in the ## Re-derivation section. DATED OBSERVATION per 0114, 2026-08-30, carried from 0120's producer and not re-measured here: 586 of 591 read-nowhere signals (99.2 %) are arms of a statically folded case_mux or casez_mux, 5 are flop Q, and 1296 of 3720 emitted structured gates are statically folded."
---

# 0122 — A dropped arm is not built

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `UNUSED-BITS-OF-SIGNAL.4`
- Rules on: [`0120`](0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md)
  §(d), which attributed the class and deliberately refused to pick a treatment

## Context

[`0120`](0120-a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text.md)
attributed **99.2 %** of ANVIL's read-nowhere `UNUSEDSIGNAL` class to a single emitted
form. `render_static_structured_gate` resolves a `CaseMux` / `CasezMux` / `ForFold` at emit
time whenever its **decision operand** — operand 0, the selector or the fold source — is a
`Node::Constant`. It prints the surviving arm or a literal and names no other operand. The
losing arms are ordinary gates: interned, validated, declared as wires, driven by their own
`assign`, read by nobody.

`0120` §(d) registered the treatment as `UNUSED-BITS-OF-SIGNAL.4` and named three options
without choosing: **(i)** stop folding, **(ii)** fold and prune the losing arms, **(iii)**
leave emission alone and make the *audit* honest. This record is that ruling.

The leaf's own framing put the weight on (ii), because (ii) looked like the only route to a
clean artifact — and (ii) collides head-on with `book/src/by-construction.md`'s rejected
**option β** (*let the generator produce orphans, compute the live set at emission time,
emit only the live set*). The leaf therefore expected its real work to be arguing past that
rejection. **That turned out to be the wrong question**, and §(c) is why.

## Decision

### (a) Option (i) — stop folding — is REFUSED, on three independent grounds

**It would re-open a defect this repository already measured and fixed.** The fold is not an
optimisation someone added for tidiness; it is the remedy recorded at
`SIGNOFF-SURFACE-EXPANSION.3` (`2026-06-05`, `DEVELOPMENT_NOTES.md` *"Icarus compile axis and
static structured-gate lowering"*). The first Icarus sweep found that **constant-controlled
structured blocks leave Icarus with an `always_comb` block that has no effective
sensitivity**, and `tool_matrix --iverilog-compile` **treats warnings as failures**. So (i)
trades a `-Wall`-only Verilator *quality* warning for an **acceptance-column** failure in a
repo-owned gate. That is the wrong direction on this tree's own priority argument: the tree
opened explicitly because this class is *a quality gap, not a rejection*, and (i) would
convert it into a rejection.

**It would silently widen three shipped, decision-backed surfaces.** The eighth surface
([`0028`](0028-structured-emission-eighth-surface-case-mux-priority-chain.md)), the ninth
([`0029`](0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md)) and the
§12.5.3 qualifier surface ([`0044`](0044-capability-breadth-unique-priority-case-qualifiers.md))
each define their candidate set as *"a gate for which `render_static_structured_gate` returns
`None`"* — the dynamic-selector precondition, written into their tests. Removing the fold
makes every constant-selector gate a candidate for all three at once. That is a change to
three capabilities, arriving as a side effect of a fix aimed at a fourth.

**And it would not close the class cleanly anyway.** It keeps the arms referenced by
re-introducing the exact construct that a strict frontend already complained about. The
warning moves; it does not go.

### (b) Option (ii) — fold and prune — is REFUSED BY the β rejection, and did not need to be argued past

Pruning the losing arms after construction *is* option β applied to a narrower population:
the generator produces nodes that cannot be used, and a later stage computes what survives.
Every property the book rejects β for is present — the undesirable thing is built, and a
liveness question decides what is emitted.

The leaf expected this to be the hard call, because it assumed (ii) was the only way to get
the arms out. **It is not**, which removes the need to weaken a load-bearing doctrine for a
5 %-of-warnings-class-sized prize. The rejection stands, unamended.

### (c) THE RULING — a fourth option: constrain the decision operand at CONSTRUCTION. Nothing that will be dropped is ever built.

**The fold condition is decidable one statement before the first arm exists.** In all six
structured builders the decision operand is bound *first* and the arms *after* it:

```rust
let sel = build_cone(g, m, pool, worklist, sel_width, depth + 1, exclude);
let datas: Vec<NodeId> = (0..n_arms)
    .map(|_| build_cone(g, m, pool, worklist, width, depth + 1, exclude))
    .collect();
```

So at the moment the arms are about to be built, `sel` already exists, and
`matches!(m.nodes[sel], Node::Constant { .. })` — which is **exactly** the emitter's fold
condition — is an O(1) test on a node that is already there. Constrain `sel` at that point
and **no arm that will be dropped is ever constructed.**

This is α, not β, and not by a hair:

- nothing undesirable is produced and later removed;
- no liveness set is computed over a finished IR;
- the test is **local** — one node, one variant check — not an analysis;
- it is the same move as the two α precedents `book/src/by-construction.md` already lists:
  *"forces the `Mux` selector to be 1-bit"* and *"picks `hi`/`lo` within `[0, K)`"* of an
  already-chosen source. Both are constraints on a later choice derived from an earlier one.
  So is this.

### (d) It is PARITY with an existing sibling, not a new discipline — and that is the sharpest fact here

The pool-only builders **already do this**, for this very operand:

| builder | decision operand built by | can it be a `Constant`? |
| --- | --- | --- |
| `build_case_mux_pool_only` / `build_casez_mux_pool_only` / `build_for_fold_pool_only` | `pick_terminal_dep_bearing` | **no** |
| `build_case_mux_recursive` / `build_casez_mux_recursive` / `build_for_fold_recursive` | `build_cone` | **yes** |

`pick_terminal_dep_bearing` filters `!e.deps.is_empty()`, and `node_deps` gives
`Node::Constant { .. } => DepSet::new()` — so it **structurally cannot** return a constant,
and the pool-only lane cannot produce a statically folded gate at all. The recursive and
frame lanes pass the unconstrained `build_cone` result, whose `pick_terminal` base case
**mints a fresh constant** whenever `terminal_reuse_prob` misses.

Two siblings disagree about one operand, and only one of them has the property. The fix is
to make them agree — which is why this is not a new invariant being imposed on the
generator, but an existing one finishing its job.

### (e) The predicate is the EMITTER's condition, not the sibling's stronger one — and the difference is load-bearing twice

`deps.is_empty()` is **strictly stronger** than *is a `Constant`*: a `Gate` all of whose
operands are constants also has an empty `DepSet`, and the emitter does **not** fold it.
Adopt the emitter's exact condition, for two reasons that are not stylistic:

1. **It closes the argument.** *The emitter folds iff operand 0 is a `Constant`; the
   generator guarantees operand 0 is never a `Constant`; therefore nothing folds.* An
   approximate predicate leaves a residue that nobody has measured and that the next reader
   has to rediscover.
2. **It keeps the swap free at the very audit this tree is about.** Declining a `Constant`
   and taking another node leaves the constant interned and unused — and a `Constant` is
   **not** a `Node::Gate` and is never declared as a wire, so it creates no orphan gate and
   emits no text. Declining a *`Gate`* would not be free: it would strand a built gate and
   trade this tree's defect for `count_orphan_gates`'. The stronger predicate would do
   exactly that.

### (f) Reach, in `.3`'s own figures, with the one derived number labelled as derived

The constraint removes the **cause** of the whole attributed class:

| | count | share |
| --- | --- | --- |
| read-nowhere signals reached (`.3`'s 586) | 586 | **99.2 %** of the read-nowhere class |
| … as a share of all `UNUSEDSIGNAL` on that corpus | 586 / 907 | **64.6 %** — *derived here*, a ratio of two of `.3`'s figures, not a new measurement |
| read-nowhere signals **not** reached | 5 | 0.8 % — the flop `Q` class, §(i) |
| `Bits of signal are not used` reached | 0 | that class is `.2`'s, and disjoint |

### (g) Option (iii) — make the audit honest — is REFUSED as an alternative and ADOPTED as a by-product

As framed it *"fixes the measurement and not the artifact"*, and this tree's objective is the
artifact, so it cannot be the treatment. Its two halves land differently:

- **Its prose half is already discharged.** `book/src/by-construction.md` now states exactly
  what `orphans=0` claims and what it does not (corrected at `.3`). Nothing is owed there.
- **Its telemetry half is real, and is NOT that a metric lies.** `num_case_mux_blocks`,
  `num_casez_mux_blocks` and `num_for_fold_blocks` are documented as blocks **built** and
  count precisely that, which is also the right quantity for the knob-firing check
  `USER_GUIDE.md` and `book/src/knobs.md` use them for. What **nothing** counts is how many
  of those constructions **emit no block at all** — `.3` measured 1,296 of 3,720 (34.8 %)
  with an external instrument, and that figure is unavailable from ANVIL's own surfaces.

That counter is exactly what the ten-surface pattern owes the new knob anyway, so (iii)'s
surviving content is delivered **through** (c)'s metric rather than beside it — one
mechanism, never two (`feedback_full_factorization`).

### (h) The shape of what lands — the child's contract, not this leaf's

`UNUSED-BITS-OF-SIGNAL.4a` owns the implementation and inherits this shape:

- a knob at default `0.0`; **DUT byte-identical at the default**, so `tests/snapshots.rs` is
  untouched by the landing commit;
- the constraint applied to the **decision operand** of `CaseMux` / `CasezMux` / `ForFold` in
  the recursive and frame builders, using the emitter's own condition per §(e);
- the static-fold counter of §(g), which is also what makes the knob observable;
- a repo-owned `tool_matrix` gate and a book section, per the ten-surface pattern;
- the closing measurement re-runs `scripts/dead_signal_attribution.py` and states what moved.

### (i) The 5 flop `Q` registers are DEFERRED — explicitly, with an owner, and for a stated reason

They are **0.8 %** of the class and their cause is **unattributed**: `0120` recorded them
because they are not gate nodes, and no existing audit sees them because
`count_orphan_gates` counts gates. Ruling on them now would repeat precisely what `.3`'s own
acceptance forbade — *"do not write a fix before the count is attributed to emitted
forms"*. They are registered as `UNUSED-BITS-OF-SIGNAL.5`, whose **first** job is
attribution and not a fix. Deferred with an owner is not deferred into silence.

## Consequences

- The dominant class has a treatment whose argument does not require weakening
  `book/src/by-construction.md`. The β rejection stands exactly as written.
- **`0120` §(d)'s three-option framing is superseded by a fourth option it did not contain.**
  This is recorded rather than quietly corrected, because the reusable part is *why* the
  option was missing: the framing was written at the **emission boundary**, where the only
  moves are *do not fold*, *fold and prune*, and *do not care* — and the move that works is
  one recursion level upstream, at the choice that makes the fold possible.
- `UNUSED-BITS-OF-SIGNAL.2` is unaffected. Its class (`Bits of signal are not used`, 316 on
  `.3`'s corpus) is disjoint from this one, and its A/B/C ruling is still owed.
- Two leaves registered: `.4a` (implementation) and `.5` (the flop `Q` class).
- **A falsifiable claim, stated so it can be checked rather than trusted:** if a statically
  folded structured gate is ever observed whose decision operand was **not** a
  `Node::Constant` at construction time, §(c)'s mechanism is wrong and this record is to be
  revisited, not patched.
- **An accepted limit.** At default `0.0` the knob changes nothing, so the 586 stay in
  default output until someone rules the default should move. That is the shape every
  comparable capability here ships in, and this record does not re-open it; it is named so
  the reach in §(f) is not read as a claim about default artifacts.

## Re-derivation

The structural legs are in the `reverify:` field above and re-run with
`python3 scripts/reverify_run.py --changed`. The population figures this record cites are
`0120`'s, and their producer is:

```bash
python3 scripts/dead_signal_attribution.py --self-test            # 21 rows, no corpus needed
python3 scripts/dead_signal_attribution.py --seed-start 1 --seeds 40
```

The two facts a reader should check by hand, because they are the ruling and not the
measurement, are the **ordering** in §(c) — the decision operand is bound before the arms —
and the **asymmetry** in §(d) — one lane constrains that operand and the other does not:

```bash
grep -n -A4 'fn build_case_mux_recursive' -A24 src/gen/cone/motifs.rs   # unconstrained sel
grep -n -A12 'fn build_case_mux_pool_only' src/gen/cone/motifs.rs       # constrained sel
grep -n -A12 'fn pick_terminal_dep_bearing' src/gen/cone/terminals.rs   # why it cannot be a Constant
```

## Corrections

**Additive per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) — no landed
sentence above is rewritten.** Both were found by *implementing* the ruling at
`UNUSED-BITS-OF-SIGNAL.4a1`, whose acceptance required the §(d) asymmetry to be **asserted in
a test rather than trusted from this record**. It earned its keep on the first run.

### (E) §(f)'s reach was an UNDER-estimate, and §(i)'s deferral now has evidence against its own premise

Measured `2026-08-30` at `UNUSED-BITS-OF-SIGNAL.4a3a` — the closing measurement — with
`scripts/dead_signal_attribution.py`, 40 modules one per seed, verilator 5.046, and the
independent `scripts/unused_bits_census.py --corpus` agreeing on the same artifacts:

| | control (knob at its `0.0` default) | treated (knob at `1.0`) |
| --- | --- | --- |
| signals declared | 39,139 | 43,436 |
| `UNUSEDSIGNAL` warnings | 907 — **2.32 %** of declared | 284 — **0.65 %** |
| `Signal is not used` (this class) | **591** | **0** |
| … of which flop `Q` | 5 | **0** |
| `Bits of signal are not used` (`.2`'s) | 316 | 284 |
| structured gates statically folded | 1,296 of 3,720 | **0 of 5,129** |

**§(f) predicted 586 of 591 and it reaches all 591.** The prediction was made on the
attribution's own split — 586 arms of folded structured gates, 5 flop `Q` — and reasoned that
the constraint cannot touch the second group. On this corpus the class is empty, flop `Q`
included.

**That is evidence against §(i)'s premise, and it is NOT proof, because the two arms are
different corpora.** Raising the knob draws from the RNG, so the treated modules are different
designs rather than the control modules with one property changed — 43,436 declared signals
against 39,139 says so. A treated corpus with no unread flop `Q` is therefore consistent with
*the flop `Q` class being a sub-case of this fold* — a flop whose `Q` was read only by an arm
the emitter dropped — and also with those five simply not recurring. `UNUSED-BITS-OF-SIGNAL.5`
still owes the attribution, and its own acceptance already named this as the one live
possibility that *"would change what `.4a` is worth"*. It now has a measurement to start from
rather than a hypothesis.

**The honest headline is the rate, not the count**, for the same reason: **2.32 % → 0.65 %** of
declared signals, a 71.8 % reduction in the warning rate, with the surviving class entirely
`.2`'s and disjoint from this one by construction.

**The accepted limit of §(h) is unchanged and applies to every figure above:** the knob ships
at `0.0`, so this is a *reachable* state and not the default artifact.

### (A) §(c) is INCOMPLETE: construction-time is necessary, not sufficient

§(c) says *"constrain `sel` at that point and no arm that will be dropped is ever built."*
That is **true of construction and false of the emitted artifact**, and the gap is a second
producer this record did not consider.

`finalize_generated_module` runs ANVIL's own downstream-clean proof passes *after* every
builder has finished — `fold_proven_gates`, `flatten_posthoc_associative_gates`,
`fold_mixed_associative_constants` and `merge_equivalent_gates`. A decision operand that is
**structurally dep-bearing but semantically constant** is canonicalized into a
`Node::Constant` there, which re-creates the emitter's fold condition. `src/gen/module.rs`
says as much in its own comment — the passes exist *"so exact constants and constant-selector
muxes do not survive purely because the proof became visible late"* — and the very lateness
that motivates them is what puts them downstream of any construction-time guard.

**Root-caused by negative control, not inferred.** Disabling all four makes the survivors
vanish; disabling any **one** of them does not, because the causes are redundant — which is
also why a one-at-a-time bisection reported "not it" four times in a row.

Measured `2026-08-30` at `.4a1`, 3 motifs × 3 strategies × 8 seeds: **258 → 5** foldable
structured gates, a 98.1 % reduction. §(f)'s reach is therefore an **upper bound on the
construction-time cause**, not a prediction for the artifact; `.4a3`'s closing measurement is
what settles the artifact figure. The residue is owned by `UNUSED-BITS-OF-SIGNAL.4a1a`.

**The general form, which is the reusable part:** a construction-time guard binds the
*constructor*, and a property of the *emitted artifact* survives only if nothing between
construction and emission can re-establish the condition. Ask what runs in between before
claiming an invariant end to end.

### (B) §(d) OVERSTATES "parity": the sibling lane is RETIRED

§(d) calls the fix *"parity with an existing sibling"*. The pool-only builders do hold the
property and do constrain exactly this operand — but they are **unreachable**:
`cone::build_graph_first`, the only path to `grow_pool_one_unit` and hence to
`build_case_mux_pool_only` / `build_casez_mux_pool_only` / `build_for_fold_pool_only`, has
**zero callers**, because `ConstructionStrategy::GraphFirst` routes to `Interleaved`
(`src/gen/module.rs`) after the original implementation was retired for producing
Rule-18-violating orphan gates. The honest word is **precedent**, not parity.

**What survives is stronger than what is withdrawn, and it is worth stating.** The
*mechanism* is live and load-bearing — `pick_terminal_dep_bearing` is called throughout
`src/gen/hierarchy.rs` and from `src/gen/module.rs`'s drive-root repair — and the bridge this
record rests on is **already asserted by a test**, `pick_terminal_dep_bearing_rejects_constants`
in `src/gen/cone.rs`, whose own comment names the class: *"Regression guard for the
`2'h2 == 2'h2` constant-select defect observed in sample output."* This repository has fixed
this exact class once before, at a different site. §(c)'s ruling is unaffected: it rests on
the **ordering** in the live recursive builders, which the `reverify:` legs pin directly.

**And the fact was already written down.** `CODEBASE_ANALYSIS.md`'s module map describes
`build_graph_first` as a *"legacy helper no longer selected by `generate_leaf_module`"* — the
map `SESSION_BOOTSTRAP.md` Tier 2 names as the thing to read *beside* the source. The claim was
formed by reading `src/` and grepping for callers, and the grep result (zero) was interpreted as
"the sibling is there" rather than "the sibling is unreachable". Reading the map would have cost
one lookup. That is the reusable half of this correction.

### (C) Leg 1's window was widened `-A1` → `-A2`, and the reverify is why anyone noticed

Leg 1 pinned the selector build and the arms vector as **adjacent** lines. `.4a1` inserts the
constraint call between them, so the leg went red on the very commit that implemented this
record — correctly, and before the change was staged. The property the leg exists to assert is
the **ordering** (`sel` bound before `datas`), not the adjacency, so the window moved by one
line and the assertion is unchanged. Recorded rather than adjusted silently: a leg that is
edited in the same breath as the code it watches is worth one sentence saying which of the two
moved.

The word *PARITY* in leg 2's own comment predates correction (B) and is left as landed
(`0056` — a claim is corrected additively, never rewritten in place); (B) above governs it.

### (D) §(A)'s pass attribution was WRONG — the causes are TWO, not four

**Additive per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md); §(A)'s sentence
stands as landed and this section governs it.** Found by the owner asking whether the findings
still hold — not by any mechanism, which is `DOCTRINE_ENFORCEMENT.md` §9's *nothing here reads a
claim published in prose* arriving on the very record that claimed to have root-caused something.

§(A) says the four passes are redundant causes. **Two of the four are not causes at all.**
Producer: [`scripts/static_fold_pass_attribution.py`](../toolbox/static-fold-pass-attribution.md),
`2026-08-30`, 3 motifs × 3 strategies × 8 seeds:

| configuration | control | treated |
| --- | --- | --- |
| baseline (all four active) | 258 | **5** |
| only `fold_proven_gates` active | 327 | **5** |
| only `merge_equivalent_gates` active | 262 | **5** |
| only `flatten_posthoc_associative_gates` active | 369 | **0** |
| only `fold_mixed_associative_constants` active | 369 | **0** |
| `{fold_proven_gates, merge_equivalent_gates}` disabled | 369 | **0** |
| all four disabled | 369 | **0** |

`fold_proven_gates` and `merge_equivalent_gates` are each **individually sufficient**; the
minimal disabling set is exactly those two, and it reaches the same `369 / 0` as disabling all
four. §(A)'s *observation* is untouched — disabling any one changes nothing, disabling all four
silences it — and every other figure in this record, including **258 → 5**, re-derives unchanged.
Only the **attribution** was wrong.

**Two different bad experiments produced two different wrong answers, and that is the reusable
part.**

1. **Inference from `disable one`.** *"No single pass is necessary, and the union is"* was read
   as *four redundant causes*. It does not follow — the identical observation holds when only
   two are causes. The discriminating experiment is not `disable one`; it is **`leave one
   active`**, and it was never run.
2. **A green test.** The leave-one-active sweep was then run against the repository's own
   pass/fail test, which asserts a **reduction** (`treated < control`). Disabling a cleanup pass
   moves **both** arms — the control ranges 258 → 369 above — so that test is green whether the
   residue is `5` or `0`, and the sweep reported *"no pass is sufficient"*: a **third** wrong
   answer, delivered by a passing test.

**The rule, which outranks the answer: a verdict cannot attribute — the count is the subject.**
A pass/fail oracle collapses the two arms it is meant to separate. Where a claim is *"X causes
Y"*, measure Y under each candidate and publish the numbers; a green test is evidence about a
threshold, never about a cause.

**And note why the control moves at all**, because it is what makes the trap convincing: these
passes both **create** members of the class (making an operand constant) and **destroy** members
(folding a foldable gate away). An experiment watching one arm mistakes the second effect for
the first.

**Consequence for `UNUSED-BITS-OF-SIGNAL.4a1a`:** its option (iii) — *have the proof passes clean
up after themselves* — now has a named, two-element subject rather than a four-element one, and
`flatten_posthoc_associative_gates` / `fold_mixed_associative_constants` are out of its scope.

**Where the class is owned.** On `2026-08-30` the owner ruled that this section's failure mode
is a **class**, not an incident, and widened
[`KNOB-ERGONOMICS-AND-PRESETS.5`](../tasks/KNOB-ERGONOMICS-AND-PRESETS.md) to cover it beside
the *claim-the-binary-falsified* class that leaf already held. Its tell — *a root-cause claim
citing only `disable-one` evidence* — is tractable for a reason worth stating here: it reads
the **producer**, not the prose. Whether a producer enumerates candidates and mutates them one
at a time only is a property of the script, and `CLAIM_VERIFICATION.md` leg 3 already requires
a published claim to have one.
