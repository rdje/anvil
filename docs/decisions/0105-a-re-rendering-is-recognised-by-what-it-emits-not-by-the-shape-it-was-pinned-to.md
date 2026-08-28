---
id: a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to
title: A re-rendering is recognised by what it EMITS, not by the IR shape a design pinned — the tenth surface factors a replication count instead of reading a replication of a replication, because the pinned shape was 0 in 3,789 and its rendering added a -Wall warning the default emission does not have
answers:
  - "why does the nested generate surface factor the replication count"
  - "why was the .1a nested-generate design superseded"
  - "what is nested_generate_loop_emit_prob"
  - "which replications qualify for the two-level generate projection"
  - "why is a prime replication count not a nested generate candidate"
  - "may a .1b implementation change what its .1a design pinned"
  - "how rare is a replication of a replication in ANVIL output"
  - "why did emitting the innermost lane cause an UNUSEDSIGNAL warning"
  - "is a verilator -Wall warning a downstream rejection in ANVIL"
  - "what did the 0105 correction change"
  - "how is the tenth emission surface excluded against the ninth"
  - "what makes a structured-emission surface reachable enough to gate"
date: 2026-08-26
status: accepted
tags: [structured-emission, emit-projection, generate-loop, measurement, design-supersession, honest-limits, downstream-acceptance]
evidence: "scripts/reverify_0105.sh — SIX count-floored legs over a 12-seed flat corpus plus a 12-seed hierarchical corpus, re-derived from the EMITTED RTL rather than from a private probe. FIGURES AS CORRECTED BY .1b.1a; the body below the Decision section is what was first published and the Correction section states what did not hold. (1) the .1a candidate is 0 of 3,789 inline replications, module-scoped, 0 of 595 in the flat lane, with a POSITIVE CONTROL proving the predicate fires when the shape is present — it read 2 before the repair, both cross-module false positives from a per-FILE grep; (2) 264 of 595 flat-lane replications (44 %) carry a composite count and 10 of 12 forced seeds emit a nested block; (3) verilator -Wall ON-vs-OFF delta 0 across 36 legs and 36 plain --lint-only runs accept; (4) yosys synthesized cell counts identical ON and OFF for 12 of 12 modules; (5) icarus ON-vs-OFF equivalence on 12 of 12 modules at 20,000 vectors each, WITH a negative control that corrupts one inner loop bound and must fail; (6) the repo SHIPPED adapter `verilator --lint-only` (no -Wall) ACCEPTS the stranded-wire carrier on 3/3 language modes while -Wall flags UNUSEDSIGNAL on 3/3, which is why the defect is a DELTA and not a rejection. That carrier is HAND-WRITTEN and the hazard was never observed in ANVIL output. Two vacuous passes were caught by this script's own floors while it was being written and are recorded in it: `yosys -q` suppresses the stat report, so an earlier hand-run compared two EMPTY cell reports and reported `identical 12/12`; and the hierarchical corpus contributed 0 replications until its child-instance range was set, which would have made half of leg 1 a comfortable zero."
reverify: "bash scripts/reverify_0105.sh; echo legs-exit=$?; cargo test --lib nested_generate_loop; echo lib-exit=$?; cargo test --test snapshots; echo snapshots-exit=$?; bash scripts/check_doctrines.sh; echo doctrines-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the two cargo legs and the driver were unreachable until REVERIFY-EXECUTABILITY.6c5, and the proof count was stale at 13 where the target has 14. Expect all SIX legs ok (five until the .1b.1a correction added leg 6) and every leg reproduced. THE STABLE CLAIMS ARE THE DIRECTIONS AND THE FLOORS, never the exact counts: leg 1 asserts <= 1 % (measured 0 of 3,789 once module-scoped; it reported 2 before the .1b.1a repair, both cross-module false positives) and carries a POSITIVE CONTROL, without which a zero proves nothing; leg 2 asserts >= 20 % (measured 44 %) and >= two thirds of seeds (measured 10 of 12); legs 3-5 assert EXACT zeros, since a delta, a moved cell count and a mismatch are each a defect rather than drift. Legs 3-5 SKIP loudly when their tool is absent, and a skip is not a pass. Then 14 proofs, including the tiling proof that the loop covers every bit of [0, K*LW) exactly once and the exclusion proof against all nine siblings; then 6/6 byte-identical, the default path unmoved; then all 12 doctrines PASS. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0105 - STRUCTURED-EMISSION-EXPANSION-2.1b.1: the tenth surface is recognised by its rendering

> **Read the [Correction](#correction--structured-emission-expansion-21b1a-2026-08-27) before acting on the two findings below.** Four of their claims did not hold as written — the population figure, the word *rejection*, the word *measured*, and *character-for-character*. The decision **stands** and finding (a) is stronger; the body is left exactly as published ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)) and the Correction says what moved.

## Context

`STRUCTURED-EMISSION-EXPANSION-2.1a` picked the tenth structured-emission surface **on a
probe rather than on preference** — nested / multi-level `generate for`, over
`interface`/`modport`, which Icarus rejects outright. That pick stands and this record does
not touch it.

What `.1a` also did, in the same act, was pin the **candidate**: a *replication of a
replication*, `{N{{M{x}}}}` — an outer `Concat` whose replicated lane is itself a
replication `Concat` — rendered as a two-level loop whose body reads the **innermost** lane:

```systemverilog
assign <gate>[ngi*(M*LW) + ngj*LW +: LW] = <x>;
```

That shape was measured clean on all six installed tool legs and exhaustively sim-equivalent
to the construct it re-expresses, both true and both still true. Neither measurement asked
the two questions that decide whether a surface can ship.

## The two findings

### (a) The pinned candidate is unreachable, and `.1b.2` cannot gate it

| Corpus | Inline replications | Of them, `{N{{M{x}}}}` |
| --- | ---: | ---: |
| flat lane, 12 seeds | 595 | **0** |
| hierarchical lane, 12 seeds | 3,194 | **2** |
| **both** | **3,789** | **2** (0.053 %) |

A throwaway Rust-side census over a wider sweep — 3 construction strategies x 4
configurations x 40 seeds, 480 module builds — put it the same way and in the same place:
**6 occurrences, all 6 in the hierarchy lane, 0 in 360 flat-lane builds.** That census is
not re-runnable from the tree, so the table above is the claim; the sweep is recorded as
what pointed at it.

**And the repository had already written this down, in June.** `ROADMAP.md`'s eighth-surface
paragraph records why nested `generate` lost *that* pick, in these words: *"no
by-construction source — operand-uniqueness CSE shares the inner `{N{x}}` so the existing
single-level loop already fires on the outer `{M{y}}`."* That is finding (a), two months
early and reached from the construction side rather than from a corpus. `.1a` picked the
surface on a downstream-acceptance probe — which was the right question for *which surface*
— and did not reconcile its candidate pin against a recorded reason that spoke to exactly
that pin. **The generalisable failure is not the pin; it is that a recorded "we can't
because X" was neither re-tested nor cited when X's subject came back.** `0035`'s pair-7
note makes the symmetric point about a stale *reason* going unre-examined once something
removes it. Both directions need the same habit: when a pick revisits a subject some record
declined, open that record.

`.1b.2` owes this surface a repo-owned `tool_matrix` gate whose
`saw_nested_generate_loop_emit` coverage fact must light **robustly**, in the flat lane the
other nine gates run in. A candidate that appears twice in 3,789 cannot carry one. The
surface would have shipped, passed its own unit tests, and been unreachable in practice —
the failure mode `CAPABILITY-BREADTH-EXPANSION.5a` measured on `aggregate_prob`, where a
knob was inert in a whole lane with exit 0 and no diagnostic.

### (b) The pinned rendering is a generator bug

Reading the **innermost** lane means the outer gate stops referencing the inner `{M{x}}`
wire entirely — all `N` of its operand references disappear with the assign they lived in.
If the outer was that wire's only consumer, the emitted module carries a wire that is driven
and never read:

```
%Warning-UNUSEDSIGNAL: Signal is not used: 'concat_inner'
%Error: Exiting due to 1 warning(s)
```

`README.md`'s rule is that a downstream tool rejecting a generated file is a **generator
bug**. So the pinned rendering was not merely narrow — it needed a use census it did not
have, guarding a candidate set that was already almost empty.

## Decision

**The candidate is a `{K{x}}` replication whose count `K` factors as `A*B` with `A, B >= 2`,
and the two-level loop runs over that factorisation.** The lane `x` is read exactly as the
single-level surface reads it.

The general form, which is the part worth keeping: **a re-rendering surface is defined by
the construct it EMITS, not by the IR shape it was recognised from.** Group `ngi*B + ngj`
enumerates `[0, K)` exactly once, so the emitted text is character-for-character the shape
`.1a` proved — two genvars, a generate scope inside a generate scope, hierarchical block
names — reached from a candidate pool that actually exists. `.1a`'s pin confused the two,
and confusing them cost reachability for nothing in return.

Three consequences follow, none of them a compromise:

- **Reach.** 264 of 595 flat-lane replications (**44 %**) carry a composite count, and
  **10 of 12** forced seeds emit a nested block in the default lane. `.1b.2` has a gate.
- **The hazard stops existing rather than being guarded.** The body reads `x`, which the
  loop still references, so no wire loses its last consumer. No census, no `UNUSEDSIGNAL`
  class, no exception to explain.
- **A prime `K` is simply not a candidate**, which is the honest boundary: it has no
  two-level rendering, so there is nothing to decline.

`{N{{M{x}}}}` is still covered whenever `N` factors — by the same rule as every other
replication, with no special case.

### The factorisation is balanced, and fixed

`A` is the largest divisor of `K` with `A*A <= K`; `B = K/A`. So `4 -> 2*2`, `6 -> 2*3`,
`8 -> 2*4`, `12 -> 3*4`, `16 -> 4*4`. The choice is arbitrary in correctness terms — any
pair tiles — and it is **fixed here** precisely because it is arbitrary: a given
`(seed, knobs)` must render one canonical text
([`README.md`](../../README.md) principle 3, byte-identical reproducibility).

### The exclusion against the ninth surface is load-bearing, not conventional

Every sibling pass carries a sibling-mark exclusion, and for the eighth and ninth surfaces
most arms are vacuous by target type. Here they are not, and one is structural: **this
surface's candidate set is exactly `generate_loop`'s intersected with "composite `K`"**. The
two compete for one pool, and only the ordering — this pass runs **last** of the ten — keeps
a gate from being claimed twice. `every_sibling_mark_excludes_the_gate` proves all nine.

## Consequences

- One new opt-in knob, `nested_generate_loop_emit_prob`, default `0.0`, `KnobId`
  `NestedGenerateLoopEmitProb`, steering category `emission` — which becomes **ten**
  surfaces, not nine.
- It joins `structured-emission-max` at `STRUCTURED_EMISSION_MAX_PROB`, never at `1.0`, as
  [`0032`](0032-emit-surface-interaction-gate.md) requires and as that constant's own
  doc-comment instructed a tenth surface to do. **The max-min recalibration `0032` also
  asks for is a different experiment over nine surfaces and is NOT done here** — it is owned
  by `STRUCTURED-EMISSION-EXPANSION-2.1b.4`, and until it runs the preset's description no
  longer claims a per-module surface count, because that number was measured over eight.
- The default path is untouched: `tests/snapshots.rs` 6/6 byte-identical, no RNG draw at
  `prob = 0.0`.
- `.1a` is **not retro-edited**: a task file is layer-B history
  (`MEMORY_ARCHITECTURE.md` §3), and `0031`'s owner directive — *keep it raw, keep it
  honest* — is why. It records what was decided and measured on `2026-08-15`, which is
  true. This record supersedes its candidate rule and says why, which is the only shape a
  landed record is corrected in.

## Correction — `STRUCTURED-EMISSION-EXPANSION-2.1b.1a`, `2026-08-27`

Added rather than rewritten ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)): the
text above is what was published, and this is what did not hold. **The decision stands, and
finding (a) is stronger on the corrected number.** The owner asked whether the findings were
stood behind — the one surface no registered check can read
(`DOCTRINE_ENFORCEMENT.md` §9) — and four claims did not survive the re-derivation.

**1. The headline number was wrong: `2 of 3,789` is `0 of 3,789`.**
`reverify_0105.sh` leg 1 grepped each **file** whole. A hierarchical emission holds many modules
that re-use the same generated wire names, so `assign concat_14 = {2{concat_13}};` in one module
matched `assign concat_13 = {16{xor_8}};` in **another** — the co-located `concat_13` is
`{slice_4, i_6}`, not a replication at all. Both hits were cross-module false positives. **The
`.1a` predicate is a property of one module and the extractor was not.** The count floor could
not catch this: a floor guards the *denominator*, not the *predicate*. Repaired at
[`scripts/reverify_0105_leg1.py`](../../scripts/reverify_0105_leg1.py) — module-scoped, sharing
one walk with leg 2 so the two cannot disagree, and carrying a **positive control**: a synthetic
module that does hold the shape must be found, or a zero over the corpus means nothing. The
error *overstated* the shape's frequency, so §(a)'s conclusion holds a fortiori — but a published
number was wrong, and it was wrong in a check written specifically to be trustworthy.

**2. §(b)'s reason was overstated: it is a `-Wall` DELTA, not a rejection.**
Published: *"a generator bug"*, because *"`verilator` rejects it"* under `README.md`'s rule. The
repository's **shipped** acceptance adapter is `verilator --lint-only` with **no** `-Wall`
([`src/downstream/mod.rs`](../../src/downstream/mod.rs)`::run_verilator`), and it **accepts** the
stranded-wire carrier — exit 0, zero warnings, at all three language modes. Only `-Wall` flags
it, and `-Wall` is not this project's bar: it reports 10–37 warnings on ANVIL's **default**
emission in this same corpus. What the pinned rendering would actually have produced is a
**nonzero `-Wall` ON-vs-OFF delta** — a new `UNUSEDSIGNAL` the default emission does not have.
That is a real defect *by this lane's own criterion*: the ninth surface banked `Δ = 0` and said
so explicitly (*"residual `-Wall` UNUSEDSIGNAL is pre-existing, identical ON and OFF"*). Real,
and weaker than published. Now **leg 6**, so the correction is re-runnable rather than prose.

**3. That carrier was hand-written, and §(b) did not say so.**
The `UNUSEDSIGNAL` was demonstrated on a module written for the purpose, **never observed in
ANVIL output** — and it cannot be in this corpus, since the shape is 0 of 3,789. What the
fixture proves is the *tool's* behaviour on a stranded wire; that ANVIL would strand one is a
structural argument (removing the outer assign removes all `N` references), and whether a given
inner wire kept another consumer is **module-dependent and unmeasured**. Exactly
[`0072`](0072-a-constructed-fixture-protects-the-input-not-the-premise.md)'s class, arriving in
a record that cites `0072`'s sibling discipline elsewhere.

**4. "Character-for-character" is false.**
Diffed directly: the two renderings are identical only **up to the genvar and block-label
identifiers** — `.1a` wrote `__gi`/`__gj`/`__gen`, the emitter writes `__ngi`/`__ngj`/`__ngen` —
and the surrounding module differs, since the `.1a` shape also declares and drives the inner
wire and the shipped one has none. The **construct** is the same; the text is not.

**Also corrected:** *"480 module builds"* is 480 generator **runs** (360 flat single-module runs
+ 120 hierarchical designs); *"~90,000 replication gates"* is **86,987** measured. That census
stays labelled not-re-runnable.

**What is untouched, which is the whole positive case:** 44 % flat-lane reach, 10 of 12 forced
seeds emitting, `-Wall` Δ = 0 across 36 legs, Yosys cell counts identical 12/12, Icarus
ON-vs-OFF 12/12 at 20,000 vectors with a negative control that fails as it must.

**The lesson this record now carries about itself.** Three of the four errors are the same
error: a claim stated one notch stronger than its evidence — *rejection* for *delta*, *measured*
for *constructed*, *identical text* for *identical construct*. A count floor cannot see any of
them, because none is a number. What caught them was being asked.

## Related

- [`0013`](0013-structured-emission-second-surface-generate-loop.md) (the single-level surface this deepens),
  [`0015`](0015-structured-emission-fourth-surface-wide-lane-generate-loop.md) (the `LW > 1` part-select body
  convention followed here rather than re-invented),
  [`0032`](0032-emit-surface-interaction-gate.md) (surfaces interact; probability is
  priority; the tenth surface joins at the shared value).
- Evidence discipline: `DOCTRINE_ENFORCEMENT.md` §6.1 (a box is earned, not ticked) and §9
  (delete the subject and re-run) — applied to this record's own reverify, whose negative
  control corrupts a loop bound and must fail, and whose count floors caught **two** vacuous
  passes while it was being written.
- `CLAIM_VERIFICATION.md` — every number above is re-derived by `scripts/reverify_0105.sh`;
  the one measurement that is not (the 480-build census) is labelled as such rather than
  quoted as if it were.
