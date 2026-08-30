---
id: a-stale-branch-is-retired-for-its-premise-not-its-age
title: An orphaned branch is ruled on its **premise and its predicate**, not its age — and when its revisions are being deleted, its analysis is **reproduced**, never cited
answers:
  - "what happened to the claude/silly-tu-db6046 branch"
  - "why was src/ir/narrow.rs not merged"
  - "is the unused-bits-of-signal problem still live"
  - "why does anvil emit UNUSEDSIGNAL warnings"
  - "what closes the unused bits of signal problem"
  - "why is a retired branch not given an archive descriptor"
  - "how should a stale branch be ruled on"
  - "what are the five pattern categories narrowing cannot close"
  - "which construction strategy causes unused bits"
date: 2026-08-30
status: accepted
tags: [decision, ir, emission, downstream-lint, verilator, retention, claim-verification, measurement]
evidence: docs/tasks/UNUSED-BITS-OF-SIGNAL.md (`.0` this ruling, `.1` the characterisation it defers); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (why a landed claim is amended, not rewritten); docs/decisions/0053-changes-md-retirement.md and docs/archive/README.md (the retention contract this record deliberately does NOT use, because its locator would be pruned); docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md (`.1b.1a`, which established that the lane's criterion is a `-Wall` ON-vs-OFF delta and not absolute `-Wall` cleanliness)
reverify: "n=$(git grep -l fanout_counts -- src/ | wc -l | tr -d ' '); m=$(git ls-tree HEAD --name-only src/ir/ | grep -c narrow); echo fanout_counts_files=$n narrow_rs_files=$m; test $n -eq 0 && test $m -eq 0   # EVERY LEG IS BEFORE THIS COMMENT -- a reverify: is ONE LINE and a shell comment runs to end of line. IT ASSERTS RATHER THAN PRINTS, and that is a repair: the first draft was `cmd; echo x=$?; cmd; echo y=$?`, which is the shape 0117's own field uses, and its exit status is the last echo's -- so it reported ok whatever the legs found. Printing a value a reader must interpret is not a check (DOCTRINE_ENFORCEMENT.md 6.1), so both counts are captured and TESTED, and the line exits 1 if either moves. Verified in both directions before landing. THE TWO LEGS ARE THE DETERMINISTIC HALF of this ruling and are exactly the two grounds that need no tool: n must be 0 because m.fanout_counts -- the field the retired pass's single-consumer predicate read -- does not exist on main (ground (c)); m must be 0 because src/ir/narrow.rs is not in the repository (the ruling itself). THE STRATEGY TABLE IS DELIBERATELY NOT HERE, and that is a classification rather than an omission: re-deriving it GENERATES A CORPUS and SHELLS OUT TO VERILATOR, so it is `writes` plus a tool dependency and belongs in the ineligible half 0117 measures, not in a field a check might run. Its command is in this record's `## Re-derivation` section in full. DATED OBSERVATION per 0114, 2026-08-30, verilator 5.046, 20 modules per strategy at seed 7: sequential 18/20 files and 513 warnings, shuffled 18/20 and 421, interleaved 18/20 and 440, graph-first 18/20 and 440; at 40 modules on the default strategy, 36/40 files and 909 warnings. THE STABLE CLAIM IS THE UNIFORMITY, NOT THE COUNTS -- the branch measured sequential 0 and shuffled 0 over 1000 seeds and scoped its entire pass to graph-first on that asymmetry, and 0 against 513 is categorical rather than sampling. The counts will drift as the generator grows; if the UNIFORMITY ever breaks, ground (a) is back in question and this record is to be revisited rather than trusted. [CORRECTED 2026-08-30 at UNUSED-BITS-OF-SIGNAL.1, additively per 0056, see 0119: every count in this observation is over by 2 x files-with-warnings -- the real figures are 477 / 385 / 404 / 404 and 837 -- because grep -c UNUSEDSIGNAL counts verilator's two per-file trailer lines as warnings; and graph-first is a DEPRECATED ALIAS for interleaved, so the fourth column is the third measured twice, byte-identical. The uniformity claim survives both corrections and so does the ruling.]"
---

# 0118 — A stale branch is retired for its premise, not its age

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `UNUSED-BITS-OF-SIGNAL.0`
- Owner directive: *"Whether you merge the work done there or not is yours to make and it
  got to be sota and signoff. In fine, delete both worktrees and delete the branches."*

## Context

Two git worktrees of this repository were found registered on the **boot volume**
(`/Users/…/.claude/worktrees/`), in breach of §13. They were noticed only because the owner
asked an unrelated question and `git worktree list` was run while answering — nothing in
`SESSION_BOOTSTRAP.md`'s sanity checks, in `scripts/check_doctrines.sh`, or in any
instrument reads the worktree registry. That blindness is
[`UNUSED-BITS-OF-SIGNAL`](../tasks/UNUSED-BITS-OF-SIGNAL.md)'s sibling concern and is owned
separately.

One was empty of unique work. The other, `claude/silly-tu-db6046`, held **56 commits not on
`main`** — **32 substantive**, the other 24 being `Record … in MEMORY.md` bookkeeping in the
pre-layer-A style. It forked at `30753c8` (`2026-04-17 19:18`) and ran two days. `main` has
added **1101** commits since.

Its centrepiece is `src/ir/narrow.rs`, **2065 lines**, plus ~3,800 insertions across
`src/gen/cone.rs`, `src/ir/types.rs`, `src/ir/compact.rs`, `src/emit/sv.rs` and others. The
pass is *post-construction single-consumer gate narrowing*: a Gate `G` of width `W` whose
sole consumer is a `Slice{hi, lo: 0}` with `hi + 1 < W` computes bits nobody reads, which
Verilator reports as `UNUSEDSIGNAL`.

**Nothing in any durable layer records it.** No task tree, no decision, no `ROADMAP.md`
entry, no `DEVELOPMENT_NOTES.md` section, no `MEMORY.md` line names `narrow.rs` or the
branch. Both reflogs are empty (expired past 90 days). **This predates the task-tree doctrine
(`2026-05-17`) and the memory architecture by a month**, so its absence from the layers is
what those systems were built to prevent, not a violation of a rule that existed.

## The problem is real and live on `main`

Measured `2026-08-30`, `verilator --lint-only -Wall`, 20 modules per strategy at seed 7,
default knobs:

| strategy | files with `UNUSEDSIGNAL` | warnings |
| --- | --- | --- |
| `sequential` | 18 / 20 | 513 |
| `shuffled` | 18 / 20 | 421 |
| `interleaved` (default) | 18 / 20 | 440 |
| `graph-first` | 18 / 20 | 440 |

At 40 modules on the default strategy: **36 of 40 files, 909 warnings.**

> **[CORRECTED `2026-08-30`, ADDITIVELY AND NON-SILENTLY PER [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md), AT `UNUSED-BITS-OF-SIGNAL.1` — see [`0119`](0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md).**
> **Every number above is over by exactly `2 × files-with-warnings`.** The real figures are
> `477 / 385 / 404 / 404` and **837**, measured by
> [`scripts/unused_bits_census.py`](../toolbox/unused-bits-census.md), whose parse is checked
> against verilator on every file before a figure is printed. The cause is the counting rule:
> `grep -c UNUSEDSIGNAL` counts the **two trailer lines** verilator prints per warned file as
> warnings (`2 × 18 = 36` per strategy at n=20; `2 × 36 = 72` at n=40). Re-derive it in one
> command — over the n=40 corpus `grep -c UNUSEDSIGNAL` returns 909 and
> `grep -c '^%Warning-UNUSEDSIGNAL'` returns 837.
> **AND THE TABLE HAS THREE INDEPENDENT COLUMNS, NOT FOUR.** `graph-first` is a deprecated
> alias for `interleaved` — one match arm in `src/gen/module.rs` — and the two corpora are
> **byte-identical** at seed 7, n=20, every `.sv` file. The `440 / 440` pair that reads as
> corroboration is one corpus measured twice.
> **THE RULING IS UNTOUCHED.** An 8.6 % over-count does not move `0` against `477`, and
> grounds (a)–(d) are categorical. What the correction costs is the counts' usability as a
> baseline, which is what `.1` needed them for — so `.1` re-measured with a producer rather
> than a one-liner.] This is not a
rejection — the shipped adapter is `verilator --lint-only` **without** `-Wall`, and it
accepts (`STRUCTURED-EMISSION-EXPANSION-2.1b.1a` established that the lane's criterion is a
nonzero `-Wall` **ON-vs-OFF delta**, not absolute `-Wall` cleanliness). It is a **quality
gap** against `README.md`'s objective of output that is *"boringly clean for mainstream
downstream HDL consumers."*

## Decision

**Retire the branch's code. Preserve its analysis. Register the live problem.** The code is
not merged, not ported, and not archived as source. Four grounds, in order of weight:

**(a) Its central empirical premise is falsified on `main`.** The branch measured a strategy
asymmetry over 1000 seeds — `sequential = 0`, `shuffled = 0`, `interleaved = 14`,
`graph-first ≈ 8,400` — and concluded the defect was *graph-first only*, caused by Phase 1
picking widths blind to output demand. The table above shows the problem is now **uniform
across all four strategies**. `0` against `513` is categorical, not a sampling artifact. A
pass scoped by a premise that no longer holds would be re-scoped before it was re-used.

**[SHARPENED `2026-08-30` AT `UNUSED-BITS-OF-SIGNAL.1`, ADDITIVELY PER `0056` — the ground is
stronger than this paragraph states.** *"Does not reproduce"* invites the reading that the
generator drifted. What actually happened is categorical: the `GraphFirst` implementation the
branch measured — a speculative pool grown before drive-roots were picked — **was retired**,
for producing 13–27 % orphan gates per module (a Rule 18 violation;
`book/src/construction-strategies.md`, *"Retired: `graph-first`"*). The CLI value survives as
a silent alias for `interleaved`. So the branch scoped its entire pass to a strategy this
repository **deleted**, and a premise cannot be re-measured against an implementation that no
longer exists. That is a stronger ground than a failed reproduction, and it is why the fourth
column of the table above is not a fourth measurement.]

**(b) Its own cheapest remedy is void.** The branch's Option A was a one-line config change:
switch the default away from `graph-first` because `sequential`/`shuffled` measured zero.
They now measure 513 and 421. **That fix no longer exists**, and this is the clearest single
reason the branch cannot simply be resumed.

**(c) It does not compile against today's IR, and the gap is in its core predicate.**
`m.fanout_counts` — the field its single-consumer test reads — **does not exist on `main`**.
The capability does (`count_gate_fanout` in `src/gen/cone.rs`, `node_readers` in
`src/introspect/analyze.rs`), but the predicate would be rebuilt, not ported.

**(d) A merge would breach the byte-identical contract, so it could never be a merge.**
`narrow.rs` runs as an unconditional pipeline pass. Every comparable capability in this
project ships **opt-in behind its own knob at default `0.0`, DUT byte-identical** — the
ten structured-emission surfaces are the pattern. Any narrowing that lands here is therefore
a **new surface built to today's conventions**, with a knob, a metric, a repo-owned gate and
a book section. Resurrecting a branch is not that.

**What is explicitly NOT a ground: age.** A four-month-old branch whose premise still held
and whose predicate still compiled would be worth porting. This one is retired for (a)–(d),
each re-derivable from the commands in this record.

## What survives, because it is the part that is still true

The branch's *analysis* outlived its code, and is carried here rather than deleted with it.

**The algebraic identities** (from `narrow.rs`'s module doc) — exact for pointwise,
arithmetic and mux ops, relying on Verilog's unsigned mod-2^W wrap:

| op | identity |
| --- | --- |
| `And`/`Or`/`Xor` | `(a op b)[hi:0] == a[hi:0] op b[hi:0]` |
| `Not` | `(~a)[hi:0] == ~(a[hi:0])` |
| `Add`/`Sub`/`Mul` | `(a op b)[hi:0] == (a[hi:0] op b[hi:0])[hi:0]` |
| `Mux` | `mux(s, a, b)[hi:0] == mux(s, a[hi:0], b[hi:0])` |

`Shl`/`Shr` need shift-amount-aware rewrites; `Concat` is a structural rewrite whose
contributing prefix depends on operand widths. Both were deliberately out of scope.

**The five pattern categories a pattern-matching cleanup cannot close** — the most valuable
finding, because it bounds what any rewrite-based approach can achieve:

1. **Multi-hop cascades through non-Slice consumers.** `G` feeding a gate `H` has its full
   width load-bearing for `H`; narrowing `G` breaks `H`. Closing it needs `H` narrowed
   first, recursively. *Open-ended — no finite rewrite set catches them all.*
2. **`Mul` cross-product carry.** Bit `i` of `a * b` depends on bits `0..=i` of **both**
   operands, so even a single consumed bit marks all operand bits live.
3. **Partial-inclusion `Concat` slicing.** A `Slice[hi:0]` straddling an operand boundary
   needs a fresh node, violating the operand-id < parent-id invariant without a full arena
   rebuild.
4. **Variable shift amounts.** Unknown at compile time, so all source bits are conservatively
   live.
5. **Mixed Slice / non-Slice consumers.** One full-width reader pins the width regardless of
   the other consumers.

**The three root-cause options**, which remain the design space:

- **A — change the default strategy.** *Void as stated* (see (b)); retained because the
  *shape* of the option (make the cheap configuration choice first) is still the right
  first question.
- **B — make `graph-first` demand-aware.** Redesign width selection to consult downstream
  demand rather than picking blind.
- **C — per-bit liveness narrowing.** A post-construction pass computing a `live_bits` mask
  per `NodeId` by reverse-topological backward propagation. **This is the only option the
  five categories above do not bound**, because it is not pattern-matching.

**The branch ended on `User decision still pending on A/B/C`** — a question put to an owner
who was never shown it, on a branch nobody could see. That, rather than the code, is what
went missing.

## Consequences

- `src/ir/narrow.rs` is **not** in the repository and will not be. Re-deriving it is
  `UNUSED-BITS-OF-SIGNAL`'s work, on today's IR, to today's conventions.
- The measurement above is this record's, re-runnable, and is the tree's opening baseline.
- **Both branches are deleted from this repository** at the owner's explicit direction,
  after this record was written. **This record is deliberately written to be sufficient
  without them**, which is why the identities, the five categories and the three options are
  reproduced here in full rather than cited to a revision that will stop resolving. That is
  the opposite of the `docs/archive/` contract — there, a `git show` locator must keep
  resolving; here there will be nothing in *this* repository to resolve, so nothing is cited
  to one.

  **[CORRECTED `2026-08-30`, ADDITIVELY AND NON-SILENTLY PER
  [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md), BEFORE THE DELETION RAN.**
  The sentence above originally read *"the commits become unreachable and will be GC'd"*.
  **That is false, and it was found by attempting the deletion rather than by re-reading.**
  `git worktree remove` refused both — *"does not point back to `.git/worktrees/…`"* —
  because the two worktrees are **not this repository's**. They belong to a **second,
  separate clone** of ANVIL at `/Users/richarddje/Documents/github/anvil` (its own `.git`,
  HEAD `ecda0e7`, `2026-07-25`, 1.1 GB, clean tree, **525 commits behind** this `main` and
  **0 commits ahead**), and that clone holds **both `claude/*` branches and the tip
  `2945bdb`**. So deleting them here removes them from *this* repository only; the objects
  survive there.
  **What this repository actually had** was two **stale worktree administrative entries**
  under its own `.git/worktrees/`, cross-linked to directories another clone owns — which is
  why `git worktree list` reported worktrees this repository does not have, and why
  `git worktree prune` would not remove them (the directories exist).
  **The ruling is untouched by this** — grounds (a) through (d) are properties of the code
  and of `main`, not of where the objects live — and so is the decision to reproduce rather
  than cite, which is now *more* clearly right: a locator pointing into another clone on a
  different volume is exactly the retention promise this repository cannot keep.
  **The lesson is the one this session met repeatedly:** `git worktree list` names entries in
  the local registry, not worktrees the repository owns, and I read the first as the second.
  The refusal that corrected it came from attempting the act, which is the only reason this
  record is not carrying a false sentence about GC.
  **AND THE CORRECTION IS ITSELF TIME-BOUNDED, which is why it is worth stating rather than
  leaving as a reassurance.** The owner stated on `2026-08-30` that
  `/Users/richarddje/Documents/github` will be deleted. When it is, the other clone goes with
  it, this repository's copy of `2945bdb` is already unreachable, and the original sentence —
  *"the commits become unreachable and will be GC'd"* — becomes true after all. **So the
  window in which anything could be recovered from a revision is closing by owner intent, and
  the decision to reproduce this branch's analysis in full rather than cite a locator is not
  merely defensible but the only option that survives.** A record whose evidence depends on
  an object store somebody is about to delete is a record with a countdown on it.]
- No `ARCHIVE-RETRIEVAL` descriptor is created, and that is deliberate: a descriptor whose
  locator is about to be pruned would be a retention promise this repository cannot keep.

## Re-derivation

```bash
# the strategy table (verilator required)
for s in sequential shuffled interleaved graph-first; do
  cargo run --quiet -- --seed 7 --count 20 --construction-strategy "$s" --out .cache/scratch/us_$s
  # count UNUSEDSIGNAL across .cache/scratch/us_$s/*.sv under: verilator --lint-only -Wall
done
# the missing predicate
git grep -l fanout_counts -- src/     # empty on main
```
