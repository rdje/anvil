# UNUSED-BITS-OF-SIGNAL: emitted gates compute bits nobody reads

## Metadata

- Tree ID: `UNUSED-BITS-OF-SIGNAL`
- Status: `active`
- Roadmap lane: `Quality / signoff-grade emission — downstream lint cleanliness`
- Created: `2026-08-30`
- Last updated: `2026-08-30`
- Owner: repo-local workflow (opened on an owner directive to rule on an orphaned branch)

## Goal

ANVIL's emitted RTL should be **boringly clean for mainstream downstream HDL consumers**
(`README.md`). Today a large majority of emitted modules contain gates whose upper output
bits are computed and never read, which Verilator reports as `UNUSEDSIGNAL` — *"Bits of
signal are not used"*. This tree owns that gap: measure it, decide the root-cause treatment,
and close it to whatever level is ruled correct.

## The measurement that opened this tree

`2026-08-30`, `verilator --lint-only -Wall` (Verilator 5.046), 20 modules per strategy at
seed 7, default knobs:

| strategy | files with `UNUSEDSIGNAL` | warnings |
| --- | --- | --- |
| `sequential` | 18 / 20 | 513 |
| `shuffled` | 18 / 20 | 421 |
| `interleaved` (default) | 18 / 20 | 440 |
| `graph-first` | 18 / 20 | 440 |

At 40 modules on the default strategy: **36 of 40 files, 909 warnings.**

**THIS IS A QUALITY GAP, NOT A REJECTION, AND THE DISTINCTION DECIDES THE PRIORITY.** The
shipped adapter is `verilator --lint-only` **without** `-Wall` and it accepts every one of
these files, so `README.md`'s *"a downstream tool rejecting a generated file is a generator
bug"* does not fire. `STRUCTURED-EMISSION-EXPANSION-2.1b.1a` established the lane's real
criterion — a nonzero `-Wall` **ON-vs-OFF delta** for a new surface, never absolute `-Wall`
cleanliness — and every emit surface has been held to that. So this tree is about the
**objective**, not about a broken gate.

## Non-Goals

- **Not a resurrection of `claude/silly-tu-db6046`.** Decision
  [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md) rules
  that branch retired on four grounds and carries forward everything of its analysis that is
  still true. Its `src/ir/narrow.rs` is not in the repository and is not coming back as
  source; what it knew is in `0118`.
- **Not a default-on change.** Every comparable capability here ships opt-in behind its own
  knob at default `0.0`, DUT byte-identical. Whatever lands does the same, or it is not this
  project's shape.
- **Not a promise that zero is the target.** Decision `0118` records five pattern categories
  that no finite set of rewrites can close. What *is* achievable is `.1`'s question.

## Acceptance Criteria

- The population is characterised, not just counted: which emitted shapes produce the
  warnings, in what proportion, and which of `0118`'s five categories each falls under.
- A root-cause treatment is **ruled** from `0118`'s three options (A change the default,
  B demand-aware width selection, C per-bit liveness) on fresh evidence, with the refused
  options recorded and their reasons.
- Whatever lands is opt-in, byte-identical by default, and carries its knob, metric,
  repo-owned gate and book section to the ten-surface pattern.
- The closing measurement re-runs the table above and states what moved.

## Task Tree

- ID: `UNUSED-BITS-OF-SIGNAL`
  Status: `active`
  Goal: `Emitted RTL stops computing bits nobody reads, to whatever level is ruled achievable.`
  Children: `UNUSED-BITS-OF-SIGNAL.0`, `UNUSED-BITS-OF-SIGNAL.1`

- ID: `UNUSED-BITS-OF-SIGNAL.0`
  Status: `done`
  Goal: `Register the tree and rule on the orphaned branch that had attacked this problem, before the owner-directed deletion removes it.`
  Acceptance: `The ruling is decided on MEASUREMENT rather than on the branch's age, its own claims are re-derived rather than trusted, and everything still true in its analysis survives the deletion in a record that cites no revision -- because the revisions are about to be pruned.`
  Verification: `DONE 2026-08-30. RULED: RETIRE THE CODE, PRESERVE THE ANALYSIS, REGISTER THE PROBLEM (decision 0118). THE BRANCH'S OWN CENTRAL CLAIM WAS RE-DERIVED AND DOES NOT HOLD: it measured a strategy asymmetry over 1000 seeds -- sequential 0, shuffled 0, interleaved 14, graph-first ~8,400 -- and scoped its pass to graph-first on that basis. Measured on main today the problem is UNIFORM across all four strategies (18/20 files each; 513 / 421 / 440 / 440 warnings), and 0 against 513 is categorical rather than a sampling artifact. THAT ALSO VOIDS THE BRANCH'S OWN CHEAPEST REMEDY: its Option A was a one-line default-strategy change justified by sequential/shuffled measuring zero, and they now measure 513 and 421. TWO FURTHER GROUNDS, EACH RE-DERIVABLE: m.fanout_counts, the field its single-consumer predicate reads, DOES NOT EXIST on main (the capability does -- count_gate_fanout, node_readers -- so the predicate would be rebuilt, not ported); and narrow.rs runs as an unconditional pipeline pass, which would breach the byte-identical default that every comparable capability here honours, so even a perfect port is a NEW SURFACE rather than a merge. AGE IS EXPLICITLY NOT A GROUND and 0118 says so. WHAT SURVIVES: the four algebraic narrowing identities, the FIVE pattern categories no rewrite set can close (multi-hop cascades, Mul cross-product carry, partial-inclusion Concat slicing, variable shift amounts, mixed Slice/non-Slice consumers) and the three root-cause options -- reproduced IN FULL in 0118 rather than cited to a revision, because the revisions are being deleted and a citation that stops resolving is a retention promise this repository cannot keep. No ARCHIVE-RETRIEVAL descriptor was created, deliberately, for the same reason. THE REAL LOSS WAS NEVER THE CODE: the branch ended on "User decision still pending on A/B/C" -- a question put to an owner who was never shown it, on a branch nobody could see. [CORRECTED 2026-08-30, ADDITIVELY PER 0056, BY ATTEMPTING THE DELETION: the worktrees are NOT this repository's. git worktree remove refused both -- does not point back to .git/worktrees/ -- because they belong to a SECOND, SEPARATE CLONE of ANVIL at /Users/richarddje/Documents/github/anvil (own .git, HEAD ecda0e7 2026-07-25, 1.1 GB, clean tree, 525 commits BEHIND this main and 0 ahead), which holds both claude/* branches and the tip 2945bdb. What THIS repository had was two STALE WORKTREE ADMIN ENTRIES under its own .git/worktrees/, cross-linked to another clone's directories -- which is why git worktree list reported worktrees this repo does not own and why git worktree prune would not remove them (the directories exist). 0118's consequence sentence claimed the commits would become unreachable and be GC'd; that is FALSE and is corrected there. THE RULING IS UNTOUCHED -- grounds (a)-(d) are properties of the code and of main, not of where the objects live. EXECUTED: both branches deleted here, both stale registrations removed, residue census clean (1 worktree = the repo itself, 0 claude/* branches, no .git/worktrees, and the objects retained by the other clone). THE 1.1 GB OFF-VOLUME CLONE IS A LARGER §13 MATTER AND IS THE OWNER'S TO RULE ON -- not touched.] VERIFIED: the per-strategy table (verilator 5.046, -Wall, 20 modules x 4 strategies at seed 7) and the 40-module default run; git grep for fanout_counts on main; the merge-base and the 56/24/32 commit split; a durable-layer sweep finding no mention of narrow.rs anywhere.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.0 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.1`
  Status: `pending`
  Goal: `Characterise the population before choosing a treatment: which emitted shapes carry the warnings, in what proportion, and which of 0118's five categories each falls under.`
  Acceptance: `A COUNT IS NOT A CHARACTERISATION, and .0 deliberately produced only a count. The 909 warnings over 40 default modules must be attributed: per gate op, per consumer shape (sole Slice[hi:0] -- the tractable case -- against the five categories 0118 records as unclosable by rewriting), and per construction strategy. THE PRODUCER MUST BE RE-RUNNABLE and must report its denominators, because a proportion computed over an unstated corpus is the shape this session met three times. THE FIRST QUESTION IT ANSWERS IS WHETHER THE TRACTABLE CASE IS EVEN THE MAJORITY: the retired branch's pass covered only single-consumer gates whose sole consumer is a Slice[hi:0], and if that shape is a small minority of today's population then options B and C are the only live ones and A/B/C is not a three-way choice at all. DO NOT WRITE A PASS IN THIS LEAF -- the ruling is .2's and it is not owed an implementation until the evidence says which option it should be.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `UNUSED-BITS-OF-SIGNAL.1` | `pending` | **A count is not a characterisation, and `.0` deliberately produced only a count.** Until the 909 warnings are attributed per op, per consumer shape and per category, the A/B/C choice has no evidence — and the first thing it may show is that the tractable single-`Slice` case is a **minority**, which would collapse the three-way choice to two. |
| — | `UNUSED-BITS-OF-SIGNAL.0` | `done` | **Ruled on measurement, not on age.** The retired branch's own central claim — a `graph-first`-only asymmetry — **does not reproduce**: the problem is uniform across all four strategies (18/20 files each). That voids its own cheapest remedy too. Its analysis survives in [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md), reproduced rather than cited, because the revisions are being deleted. |

## Decisions

- `2026-08-30`: The orphaned branch is retired for its **premise**, not its age —
  [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md). Had
  its measurement still held and its predicate still compiled, porting would have been the
  right call; both failed, independently.
- `2026-08-30`: Everything still true in the branch's analysis is **reproduced in full** in
  `0118` rather than cited to a revision. A citation is only as good as the object it
  resolves to, and these objects are being pruned by owner direction — so a locator here
  would be a retention promise the repository cannot keep.

## Open Questions

- Whether zero `UNUSEDSIGNAL` is achievable at all. `0118` records five pattern categories
  that no finite set of rewrites closes, and multi-hop cascades in particular are
  open-ended. Only option C (per-bit liveness) is not bounded by them, and its cost is
  unmeasured.
- Whether this should be measured under `-Wall` at all, given the shipped adapter does not
  pass it. The counter-argument is `README.md`'s own objective; the tree is opened on that
  and not on a failing gate.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.0` | Per-strategy `verilator --lint-only -Wall` over 20 modules × 4 strategies at seed 7, plus a 40-module default run; `git grep fanout_counts` on `main`; merge-base and commit-split derivation; a durable-layer sweep for any mention of `narrow.rs`. | **The branch's premise is falsified and its remedy is void.** `seq 0 → 513`, `shuf 0 → 421`; the asymmetry it scoped its pass by is gone. `fanout_counts` does not exist on `main`. **Nothing in any durable layer named the branch** — it predates the task-tree doctrine by a month. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `UNUSED-BITS-OF-SIGNAL.0` | `UNUSED-BITS-OF-SIGNAL.0 — a stale branch is retired for its premise, not its age` | Registers this tree and decision `0118`; precedes the owner-directed deletion of both worktrees and both branches. **No `src/` change.** |

## Changelog

- `2026-08-30`: **Created, from an orphaned branch the owner asked about.** Two worktrees of
  this repository were found on the boot volume; one held **56 commits not on `main`**
  (32 substantive) implementing a 2065-line narrowing pass, recorded in **no** durable layer.
  Re-deriving its claims found its central measurement falsified and its own cheapest remedy
  void, so the code is retired and its analysis preserved
  ([`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md)) —
  but the **problem it attacked is live and unowned**, at 36 of 40 default modules, which is
  what this tree is for.
