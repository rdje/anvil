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

> **[CORRECTED `2026-08-30` AT `.1`, ADDITIVELY PER [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) — decision [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md).**
> The real figures are **`477 / 385 / 404 / 404`** and **837**. Every cell above is over by
> exactly `2 × files-with-warnings`, because `grep -c UNUSEDSIGNAL` counts the two trailer
> lines verilator prints per warned file. **And the table has three independent columns:**
> `graph-first` is a deprecated alias for `interleaved` and the two corpora are
> byte-identical. Re-run with `python3 scripts/unused_bits_census.py --strategies all --count 20`.
> **The tree's premise is unaffected** — the problem is uniform and live on every strategy;
> what `.1` found is that it is mostly **not a narrowing problem**.]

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
  Children: `UNUSED-BITS-OF-SIGNAL.0`, `UNUSED-BITS-OF-SIGNAL.1`, `UNUSED-BITS-OF-SIGNAL.2`, `UNUSED-BITS-OF-SIGNAL.3`

- ID: `UNUSED-BITS-OF-SIGNAL.0`
  Status: `done`
  Goal: `Register the tree and rule on the orphaned branch that had attacked this problem, before the owner-directed deletion removes it.`
  Acceptance: `The ruling is decided on MEASUREMENT rather than on the branch's age, its own claims are re-derived rather than trusted, and everything still true in its analysis survives the deletion in a record that cites no revision -- because the revisions are about to be pruned.`
  Verification: `DONE 2026-08-30. RULED: RETIRE THE CODE, PRESERVE THE ANALYSIS, REGISTER THE PROBLEM (decision 0118). THE BRANCH'S OWN CENTRAL CLAIM WAS RE-DERIVED AND DOES NOT HOLD: it measured a strategy asymmetry over 1000 seeds -- sequential 0, shuffled 0, interleaved 14, graph-first ~8,400 -- and scoped its pass to graph-first on that basis. Measured on main today the problem is UNIFORM across all four strategies (18/20 files each; 513 / 421 / 440 / 440 warnings), and 0 against 513 is categorical rather than a sampling artifact. THAT ALSO VOIDS THE BRANCH'S OWN CHEAPEST REMEDY: its Option A was a one-line default-strategy change justified by sequential/shuffled measuring zero, and they now measure 513 and 421. TWO FURTHER GROUNDS, EACH RE-DERIVABLE: m.fanout_counts, the field its single-consumer predicate reads, DOES NOT EXIST on main (the capability does -- count_gate_fanout, node_readers -- so the predicate would be rebuilt, not ported); and narrow.rs runs as an unconditional pipeline pass, which would breach the byte-identical default that every comparable capability here honours, so even a perfect port is a NEW SURFACE rather than a merge. AGE IS EXPLICITLY NOT A GROUND and 0118 says so. WHAT SURVIVES: the four algebraic narrowing identities, the FIVE pattern categories no rewrite set can close (multi-hop cascades, Mul cross-product carry, partial-inclusion Concat slicing, variable shift amounts, mixed Slice/non-Slice consumers) and the three root-cause options -- reproduced IN FULL in 0118 rather than cited to a revision, because the revisions are being deleted and a citation that stops resolving is a retention promise this repository cannot keep. No ARCHIVE-RETRIEVAL descriptor was created, deliberately, for the same reason. THE REAL LOSS WAS NEVER THE CODE: the branch ended on "User decision still pending on A/B/C" -- a question put to an owner who was never shown it, on a branch nobody could see. [CORRECTED 2026-08-30, ADDITIVELY PER 0056, BY ATTEMPTING THE DELETION: the worktrees are NOT this repository's. git worktree remove refused both -- does not point back to .git/worktrees/ -- because they belong to a SECOND, SEPARATE CLONE of ANVIL at /Users/richarddje/Documents/github/anvil (own .git, HEAD ecda0e7 2026-07-25, 1.1 GB, clean tree, 525 commits BEHIND this main and 0 ahead), which holds both claude/* branches and the tip 2945bdb. What THIS repository had was two STALE WORKTREE ADMIN ENTRIES under its own .git/worktrees/, cross-linked to another clone's directories -- which is why git worktree list reported worktrees this repo does not own and why git worktree prune would not remove them (the directories exist). 0118's consequence sentence claimed the commits would become unreachable and be GC'd; that is FALSE and is corrected there. THE RULING IS UNTOUCHED -- grounds (a)-(d) are properties of the code and of main, not of where the objects live. EXECUTED: both branches deleted here, both stale registrations removed, residue census clean (1 worktree = the repo itself, 0 claude/* branches, no .git/worktrees, and the objects retained by the other clone). THE 1.1 GB OFF-VOLUME CLONE IS A LARGER §13 MATTER AND IS THE OWNER'S TO RULE ON -- not touched.] VERIFIED: the per-strategy table (verilator 5.046, -Wall, 20 modules x 4 strategies at seed 7) and the 40-module default run; git grep for fanout_counts on main; the merge-base and the 56/24/32 commit split; a durable-layer sweep finding no mention of narrow.rs anywhere.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.0 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.1`
  Status: `done`
  Goal: `Characterise the population before choosing a treatment: which emitted shapes carry the warnings, in what proportion, and which of 0118's five categories each falls under.`
  Acceptance: `A COUNT IS NOT A CHARACTERISATION, and .0 deliberately produced only a count. The 909 warnings over 40 default modules must be attributed: per gate op, per consumer shape (sole Slice[hi:0] -- the tractable case -- against the five categories 0118 records as unclosable by rewriting), and per construction strategy. THE PRODUCER MUST BE RE-RUNNABLE and must report its denominators, because a proportion computed over an unstated corpus is the shape this session met three times. THE FIRST QUESTION IT ANSWERS IS WHETHER THE TRACTABLE CASE IS EVEN THE MAJORITY: the retired branch's pass covered only single-consumer gates whose sole consumer is a Slice[hi:0], and if that shape is a small minority of today's population then options B and C are the only live ones and A/B/C is not a three-way choice at all. DO NOT WRITE A PASS IN THIS LEAF -- the ruling is .2's and it is not owed an implementation until the evidence says which option it should be.`
  Verification: `DONE 2026-08-30. THE ANSWER TO THIS LEAF'S OWN FIRST QUESTION IS NO, AND IT COLLAPSES THE A/B/C CHOICE HARDER THAN THE LEAF ANTICIPATED. Built scripts/unused_bits_census.py (record docs/toolbox/unused-bits-census.md, TOOLBOX.md section 12) and ruled the population in decision 0119. MEASURED 2026-08-30, verilator 5.046, seed 7, default knobs, 40 modules on the default interleaved strategy: 837 warnings over 40 files (36 warned), 39032 signals declared. THE POPULATION IS NOT A NARROWING POPULATION: 600 of 837 (71.7 %) are `Signal is not used` -- read NOWHERE -- which no width rewrite addresses in any form, against 237 (28.3 %) read only in part. Within all 837 the sole-Slice[hi:0] shape the retired branch's pass covered is 71 (8.5 %); a sole Slice[hi:lo] with lo>0 is 153 (18.3 %); several select consumers 13 (1.6 %). THE NUMBER THE RULING ACTUALLY NEEDS IS THE CROSS-TAB 0118 IMPLIES BUT NEVER TAKES -- shape AND an op its identity table covers exactly -- and it is 46 of 837, 5.5 %. So the retired pass, ported perfectly onto today's IR, would address one warning in eighteen. Per-strategy at n=20: sequential 477 (66.2 % dead, 4.6 % rewritable), shuffled 385 (66.2 %, 5.2 %), interleaved 404 (70.5 %, 5.2 %). Driver-side blockers measured at n=40: Mul cross-product carry 43, partial-inclusion Concat 20, variable shift 3; cascade opportunity 111 operands. THREE CORRECTIONS TO .0 AND 0118, ALL ADDITIVE PER 0056 AND ALL RE-DERIVED RATHER THAN ESTIMATED. (i) THE COUNTS WERE INFLATED BY A COUNTING RULE: every cell of 0118's table is over by exactly 2 x files-with-warnings, because grep -c UNUSEDSIGNAL counts verilator's two per-file trailer lines as warnings -- 513/421/440/440 are really 477/385/404/404 and 909 is really 837. Re-derived directly on the same corpus: grep -c UNUSEDSIGNAL = 909, grep -c '^%Warning-UNUSEDSIGNAL' = 837, 36 warned files, 909-837 = 72 = 2x36. (ii) THERE ARE THREE CONSTRUCTION STRATEGIES, NOT FOUR: graph-first is a DEPRECATED ALIAS for interleaved (one match arm in src/gen/module.rs), and its 20 emitted .sv files are BYTE-IDENTICAL to interleaved's -- only manifest.json differs. 0118's fourth column is its third measured twice, so the 440/440 pair that reads as corroboration is a duplicate. This SHARPENS ground (a) rather than weakening it: the branch scoped its pass to an implementation this repository RETIRED for producing 13-27 % orphan gates, not to one that drifted. (iii) 0118'S FIVE CATEGORIES ARE NOT A PARTITION of the warning population and this tree's acceptance criterion cannot be satisfied as literally worded -- cat 5 describes signals that are NEVER warned, cat 1 is a property of the fixpoint, cats 2/3/4 sit on the driver side. The census reports what it can attribute and says so in its own output rather than manufacturing five buckets. The criterion is NOT rewritten (0041 non-license 1); what was delivered in its place is recorded here and in 0119. WHAT MAKES THE NUMBERS TRUSTWORTHY IS AN ORACLE, NOT A PARSER: the census independently predicts verilator's verdict for every signal in both classes and ABORTS AT EXIT 2 on any disagreement in either direction, before a single figure is printed. THAT FLOOR FIRED ON THE FIRST REAL CORPUS AND FOUND A DEFECT IN THIS INSTRUMENT -- the first draft excluded both port directions, which is right for an output and WRONG for an input (mod_7_0003.sv, i_4); rows S14/S15 now assert both halves against verilator. Op names are DERIVED from src/emit/sv.rs's gate_kind_name arms and format! name minters on every run, never copied, and an unknown prefix is a hard failure that names the derived set. FLOORS at exit 2 on an empty corpus and on zero warned signals, because a comfortable zero is what a broken harness reports. CHECKS RUN: --self-test 23/23 rows ok; scripts/check_doctrines.sh green; cargo check --all-targets green; the census re-run at n=40 and at n=20 x 4 strategies; both decision cards' reverify: fields executed through scripts/reverify_run.py (0118 ok, 0119 ok) and 0119's falsified in both legs. NO src/ CHANGE.`
  Commit: `this UNUSED-BITS-OF-SIGNAL.1 commit`

- ID: `UNUSED-BITS-OF-SIGNAL.2`
  Status: `pending`
  Goal: `Rule the root-cause treatment for the NARROWING population, on .1's evidence rather than on 0118's framing, and record the refused options with their reasons.`
  Acceptance: `THE POPULATION THIS LEAF RULES ON IS 28.3 % OF THE WARNINGS, NOT ALL OF THEM -- .1 measured that, and a ruling written as though it closed the problem would be false on arrival. Options A/B/C come from 0118: A (change the default strategy) is already recorded void and stays refused; B (demand-aware width selection) and C (per-bit liveness) are live. The ruling must state, for whichever it picks, the SHARE OF THE 837 it reaches -- at most 237, and 46 if it is the retired branch's shape alone -- and must not quote a figure .1 did not measure. Whatever lands after this ruling is opt-in behind its own knob at default 0.0, DUT byte-identical, and carries its metric, repo-owned gate and book section to the ten-surface pattern. DO NOT WRITE THE PASS IN THIS LEAF: this leaf produces the ruling and the shape, and the implementation is its child.`
  Verification: `pending`
  Commit: `pending`

- ID: `UNUSED-BITS-OF-SIGNAL.3`
  Status: `pending`
  Goal: `Root-cause the DOMINANT class: 71.7 % of the warnings are signals the emitted text reads nowhere, while ANVIL's own Rule-18 audit reports orphans=0 for the very same module.`
  Acceptance: `TWO MEASUREMENTS OF THE SAME WORD DISAGREE AND THE GAP IS UNMEASURED. Established at .1 and re-derivable in three commands: mod_7_0000 at seed 7 is BYTE-IDENTICAL between a --count 1 run and the census corpus; that run logs orphans=0 compacted=662 nodes=1674 from count_orphan_gates after compact_node_ids; and verilator reports 27 'Signal is not used' plus 10 partial on that exact file. count_orphan_gates is an IR ONE-HOP-OPERAND predicate (src/gen/module.rs) and 'referenced in the emitted text' is a different one; nothing in the repository compares them. THE LEAF MUST FIRST DECIDE WHICH PREDICATE IS RIGHT rather than assume the IR is -- an emitted wire nothing reads is a real quality defect whatever the IR calls it. THE OBVIOUS HYPOTHESIS IS THAT SOME EMITTED FORM DROPS AN OPERAND REFERENCE (render_gate folds a Constant Slice to a literal; the always_comb case/casez emitters render value/wild operands as case LABELS), so a node can be IR-reachable and text-unreferenced at once -- BUT THAT IS A HYPOTHESIS THIS LEAF OWES A MEASUREMENT, not a finding. Do not write a fix before the count is attributed to emitted forms. Note the historical resonance without asserting it: the RETIRED graph-first strategy was deleted for producing 13-27 % orphan gates, and the dominant class today is signals nothing reads.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `UNUSED-BITS-OF-SIGNAL.3` | `pending` | **It is 71.7 % of the population and it has no option letter.** `.1` measured that most warnings are signals the emitted text reads **nowhere**, while ANVIL's own Rule-18 audit reports `orphans=0` for the very same module — two predicates for one word, and nothing compares them. Ruling on the 28.3 % before understanding the 71.7 % would rank the minority case first for no reason but that `0118` framed it. |
| 2 | `UNUSED-BITS-OF-SIGNAL.2` | `pending` | The A/B/C ruling, now with a **measured** reach: at most 237 of 837, and **46** if it is the retired branch's shape alone. Option A stays void; B and C are live, and C is the only one bounded by neither the five categories nor the 28.3 % ceiling. Second because `.3` may change what narrowing is worth. |
| — | `UNUSED-BITS-OF-SIGNAL.1` | `done` | **A count is not a characterisation, and the answer to its own first question was no.** The tractable sole-`Slice[hi:0]` case is **8.5 %** of warnings; the shape-and-identity intersection is **5.5 %**. Producer: [`scripts/unused_bits_census.py`](../toolbox/unused-bits-census.md); ruling: [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md). |
| — | `UNUSED-BITS-OF-SIGNAL.0` | `done` | **Ruled on measurement, not on age.** The retired branch's own central claim — a `graph-first`-only asymmetry — **does not reproduce**, and `.1` sharpened why: the `GraphFirst` implementation it measured was *retired*, not drifted. Its analysis survives in [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md). |

## Decisions

- `2026-08-30` (`.1`): **The population is characterised and it is not the population `0118`
  framed** — [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md).
  71.7 % of warnings are signals read nowhere; narrowing's ceiling is 28.3 % and the retired
  branch's shape is 5.5 %.
- `2026-08-30` (`.1`): **A published number gets a producer with a floor, not more care.**
  `0118`'s figures came from a shell one-liner run once, and three separate properties of
  them were wrong — the counting rule, the column independence, and the implicit claim that
  one number described one phenomenon. None was visible in the number. The census's parse
  must agree with verilator on every file before any figure prints, and it exits `2` on an
  empty or silent corpus.
- `2026-08-30` (`.1`): **The five categories are not forced into a partition.** The tree's
  acceptance criterion asks which of five each warning falls under; there is no such mapping,
  for structural reasons (`0119` §4). The criterion is left as written and what was delivered
  in its place is recorded — a criterion is the owner's text, and `0056` makes a correction
  additive.

- `2026-08-30`: The orphaned branch is retired for its **premise**, not its age —
  [`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md). Had
  its measurement still held and its predicate still compiled, porting would have been the
  right call; both failed, independently.
- `2026-08-30`: Everything still true in the branch's analysis is **reproduced in full** in
  `0118` rather than cited to a revision. A citation is only as good as the object it
  resolves to, and these objects are being pruned by owner direction — so a locator here
  would be a retention promise the repository cannot keep.

## Open Questions

- **Which predicate is right for "orphan"?** ANVIL's `count_orphan_gates` is an IR one-hop
  operand test and reports `0`; verilator reports 600 signals nothing reads over the same
  40 modules. `.3` owns deciding, not assuming.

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
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.1` | `scripts/unused_bits_census.py --self-test` (23/23); the census at `--count 40 --strategies interleaved` and at `--count 20 --strategies all`; `scripts/check_doctrines.sh`; `cargo check --all-targets`; `scripts/reverify_run.py` on both `0118` and `0119`, with `0119`'s field falsified in each leg; a direct re-derivation of the counting-rule delta (`grep -c UNUSEDSIGNAL` 909 vs `grep -c '^%Warning-UNUSEDSIGNAL'` 837 over 36 warned files); `diff -rq` on the two strategy corpora. | **The tractable case is not the majority — it is 8.5 %, and 5.5 % once the identity table is intersected with it.** 71.7 % of warnings are signals read nowhere, which narrowing does not address. The census's oracle floor fired on the first real corpus and found a defect in the census itself (input ports wrongly excluded). `0118`'s counts are over by `2 x files-with-warnings` and its fourth strategy column is its third, byte-identical. |
| `2026-08-30` | `UNUSED-BITS-OF-SIGNAL.0` | Per-strategy `verilator --lint-only -Wall` over 20 modules × 4 strategies at seed 7, plus a 40-module default run; `git grep fanout_counts` on `main`; merge-base and commit-split derivation; a durable-layer sweep for any mention of `narrow.rs`. | **The branch's premise is falsified and its remedy is void.** `seq 0 → 513`, `shuf 0 → 421`; the asymmetry it scoped its pass by is gone. `fanout_counts` does not exist on `main`. **Nothing in any durable layer named the branch** — it predates the task-tree doctrine by a month. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `UNUSED-BITS-OF-SIGNAL.1` | `UNUSED-BITS-OF-SIGNAL.1 — a count is not a characterisation, and the population is mostly dead signals` | Adds `scripts/unused_bits_census.py`, its `docs/toolbox/` record and `TOOLBOX.md` section 12; decision `0119`; additive corrections to `0118`. Registers `.2` and `.3`. **No `src/` change.** |
| `UNUSED-BITS-OF-SIGNAL.0` | `UNUSED-BITS-OF-SIGNAL.0 — a stale branch is retired for its premise, not its age` | Registers this tree and decision `0118`; precedes the owner-directed deletion of both worktrees and both branches. **No `src/` change.** |

## Changelog

- `2026-08-30` (`.1`): **Characterised, and the characterisation moved the tree's centre of
  gravity.** The dominant class is signals nothing reads — 71.7 % — which `0118`'s
  narrowing frame does not reach, so `.3` is registered ahead of the A/B/C ruling `.2`. Three
  numbers published at `.0` are corrected additively: the counts, the column count, and the
  claim that the five categories partition the population.

- `2026-08-30`: **Created, from an orphaned branch the owner asked about.** Two worktrees of
  this repository were found on the boot volume; one held **56 commits not on `main`**
  (32 substantive) implementing a 2065-line narrowing pass, recorded in **no** durable layer.
  Re-deriving its claims found its central measurement falsified and its own cheapest remedy
  void, so the code is retired and its analysis preserved
  ([`0118`](../decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md)) —
  but the **problem it attacked is live and unowned**, at 36 of 40 default modules, which is
  what this tree is for.
