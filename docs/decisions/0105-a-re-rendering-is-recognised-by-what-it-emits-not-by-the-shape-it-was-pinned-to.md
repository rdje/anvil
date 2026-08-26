---
id: a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to
title: A re-rendering is recognised by what it EMITS, not by the IR shape a design pinned — the tenth surface factors a replication count instead of reading a replication of a replication, because the pinned shape was 2 in 3,789 and its rendering was a lint rejection
answers:
  - "why does the nested generate surface factor the replication count"
  - "why was the .1a nested-generate design superseded"
  - "what is nested_generate_loop_emit_prob"
  - "which replications qualify for the two-level generate projection"
  - "why is a prime replication count not a nested generate candidate"
  - "may a .1b implementation change what its .1a design pinned"
  - "how rare is a replication of a replication in ANVIL output"
  - "why did emitting the innermost lane cause an UNUSEDSIGNAL warning"
  - "how is the tenth emission surface excluded against the ninth"
  - "what makes a structured-emission surface reachable enough to gate"
date: 2026-08-26
status: accepted
tags: [structured-emission, emit-projection, generate-loop, measurement, design-supersession, honest-limits, downstream-acceptance]
evidence: "scripts/reverify_0105.sh — five count-floored legs over a 12-seed flat corpus plus a 12-seed hierarchical corpus, re-derived from the EMITTED RTL rather than from a private probe: (1) the .1a candidate is 2 of 3,789 inline replications, 0 of 595 in the flat lane; (2) 264 of 595 flat-lane replications (44 %) carry a composite count and 10 of 12 forced seeds emit a nested block; (3) verilator -Wall ON-vs-OFF delta 0 across 36 legs and 36 plain --lint-only runs accept; (4) yosys synthesized cell counts identical ON and OFF for 12 of 12 modules; (5) icarus ON-vs-OFF equivalence on 12 of 12 modules at 20,000 vectors each, WITH a negative control that corrupts one inner loop bound and must fail. The UNUSEDSIGNAL rejection is `verilator --lint-only -Wall` on the .1a rendering, reproduced in the module docs of src/ir/nested_generate_loop.rs. Two vacuous passes were caught by this script's own floors while it was being written and are recorded in it: `yosys -q` suppresses the stat report, so an earlier hand-run compared two EMPTY cell reports and reported `identical 12/12`; and the hierarchical corpus contributed 0 replications until its child-instance range was set, which would have made half of leg 1 a comfortable zero."
reverify: "bash scripts/reverify_0105.sh   # expect all five legs ok and `every leg reproduced`. THE STABLE CLAIMS ARE THE DIRECTIONS AND THE FLOORS, never the exact counts: leg 1 asserts <= 1 % (measured 0.053 %), leg 2 asserts >= 20 % (measured 44 %) and >= two thirds of seeds (measured 10 of 12), legs 3-5 assert EXACT zeros — a delta, a moved cell count and a mismatch are each a defect, not drift. Legs 3-5 SKIP loudly when their tool is absent; a skip is not a pass. Then the surface itself: cargo test --lib nested_generate_loop   # 13 proofs, including the tiling proof that the loop covers every bit of [0, K*LW) exactly once, and the exclusion proof against all nine siblings. Then: cargo test --test snapshots   # 6/6 byte-identical, the default path unmoved. Then: bash scripts/check_doctrines.sh   # all 12 PASS."
---

# 0105 - STRUCTURED-EMISSION-EXPANSION-2.1b.1: the tenth surface is recognised by its rendering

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
