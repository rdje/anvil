# REVERIFY-EXECUTABILITY: `KNOWLEDGE-MAP` asserts a `reverify:` is PRESENT, never that it RUNS — and one was dead across 269 commits

## Metadata

- Tree ID: `REVERIFY-EXECUTABILITY`
- Status: `active`
- Roadmap lane: Workflow / claim verification — the re-derivation leg
- Created: `2026-08-28`
- Last updated: `2026-08-28`
- Owner: repo-local workflow

## Goal

A fact card's `reverify:` is the command a reader runs **instead of** re-deriving the fact
(`knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` §3). Every one in this repository either runs,
or is known not to and is owned.

## Non-Goals

- **Not a proposal to execute 157 arbitrary commands in a gate.** Several build corpora, one
  writes a file into `scripts/`, and `DOCTRINE_ENFORCEMENT.md` §4(3)/(4) requires a check to be
  deterministic and to mutate nothing. Whether execution can be measured *at all*, and at what
  cost, is `.3`'s question — asked after the known instances are repaired, not before.
- **Not a re-opening of `CLAIM-VERIFICATION-ADOPTION`.** That tree is `done` and its `.1a`
  measured the *producer-naming* leg — **267 of 479 (55.7 %)** published claims name no producer
  at all. This tree's subject is narrower and disjoint: of the claims that **do** name one, does
  the producer still run?
- **Not a static path census.** That was tried and refuted before this tree was registered; see
  `.0`. `scripts/reverify_path_residue_probe.py` is kept **runnable and labelled refuted**, never
  as a gate candidate.
- **No `src/` change.** Docs and instruments only ⇒ DUT byte-identical.

## Acceptance Criteria

- Every `reverify:` known to be dead is repaired as a **pointer** ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)) —
  the command is made to run again; the **claim** it re-derives is never rewritten to match
  whatever the repaired command now prints.
- A repair that changes the number a producer prints is recorded as a **correction**, additively
  and non-silently, not absorbed.
- `.3` states whether anything watches this class, with the by-product route considered **first**
  and recorded acceptance admitted as a legitimate outcome.
- No claim in this tree is published without its producer being runnable by a reader — the leg
  this tree exists to defend, applied to itself.

## Task Tree

- ID: `REVERIFY-EXECUTABILITY`
  Status: `active`
  Goal: `Every reverify: in the repository runs, or is known not to and is owned.`
  Children: `.0` (register the tree), `.1` (repair the one confirmed dead producer), `.2` (rule the stale-expectation pattern), `.3` (decide whether anything watches the class)

- ID: `REVERIFY-EXECUTABILITY.0`
  Status: `done`
  Goal: `Register this tree: a reverify: is asserted to be PRESENT and never to RUN, one is dead, one pins a superseded number, and the cheap detector for the class is refuted.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The class is MEASURED rather than asserted, its cheap detector is tested rather than proposed, and every figure has a producer a reader can run.`
  Verification: `MEASURED, AND THE MEASUREMENT REFUTED THE REMEDY IT WAS TAKEN TO SUPPORT. THE CLASS IS REAL: 0049's reverify sized a file list containing CHANGES.md, deleted at e0a71bd on 2026-08-08 (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b), and raised FileNotFoundError from that commit until 9c684b2 repaired it — DERIVED FROM GIT, NOT ESTIMATED: f9e1c61 (where the reverify was written) is an ancestor of e0a71bd, so it was valid when written and died at the deletion, and 269 COMMITS landed while it was dead — git rev-list --count e0a71bd..9c684b2^ — across 20 days. TWO DRAFTS OF THIS FIGURE WERE WRONG AND BOTH ARE RECORDED: the first said "three weeks", an estimate; the second said 272, which is git rev-list --count e0a71bd..HEAD measured when HEAD was 740d318, THREE COMMITS PAST THE REPAIR AND ALL THREE MINE. The endpoints are named here precisely so the figure cannot drift: an open interval ending at HEAD is not a measurement of anything, and the same command reads 274 by the time this sentence lands. NOBODY MEASURES IT, VERIFIED RATHER THAN ASSUMED: grep for reverify in scripts/claim_leg_census.py returns ZERO occurrences, and scripts/measure_km_evidence.py measures reverify COVERAGE (cards with evidence: and no reverify:) while its own header states it never checks that a cited command runs. TOOLBOX section 8 states the limit in the abstract; no number existed. THE CHEAP DETECTOR WAS BUILT AND IS REFUTED, which is why this tree does not propose it: does every repo-relative path a reverify names still exist? Over 208 facts, 157 of which carry a reverify, it fires 16 times. Hand-classifying all sixteen leaves ONE real defect — 0051, whose command executes scripts/check_diagnosis_evidence.sh, deleted at the same e0a71bd. The other fifteen are three kinds of false positive, none of them tunable, and THE PARTITION IS NOW EMITTED BY THE PROBE RATHER THAN COUNTED BY HAND: CREATED 12 (outputs the command makes on its way), DELIBERATE 2 (paths inside the reverify's own negative control, which must NOT exist), PROSE_ONLY 1 (named in the trailing commentary, not in the command), UNEXPLAINED 1 (the residual, and the only class that is a defect). THE FIRST CITATION OF THESE BUCKETS HAND-TALLIED THEM AS 10/2/2/1 AND TWO OF THE FOUR WERE WRONG — recorded rather than quietly fixed, because the headline (16 fires, 1 real) survived unchanged, which is exactly what makes a wrong sub-tally invisible. The classifier is a reading aid over an already-refuted predicate, never a gate, and its --self-test now floors the bucket sum against the fire count and requires the known dead producer to land UNEXPLAINED. AND THE FACT THAT DECIDES IT: THE PREDICATE DOES NOT CATCH 0049, the case it was built for — CHANGES.md carries no directory separator, and a path pattern that does not require one matches ordinary prose everywhere. One-for-sixteen AND blind to its motivating case is 0055 (c)'s "a predicate that passes the one case it was built for is measuring nothing" and the cry-wolf shape 0075 declines a gate on. THE REFUTATION IS RUNNABLE, NOT ASSERTED: scripts/reverify_path_residue_probe.py is promoted tracked and labelled REFUTED in its own docstring, with a --self-test whose third row requires the blindness to REPRODUCE, so a later edit that "fixes" the pattern has changed the claim rather than a bug. 3/3 PASS. A refutation nobody can re-run is the unfalsifiable claim 0073 names. OWNERSHIP SEARCHED: CLAIM-VERIFICATION-ADOPTION is done and its .1a measured a DISJOINT leg (267 of 479 claims naming no producer at all); CONTROL-SURFACE-HEALTH owns the 29 CONTROLS, not the 157 cards. So this is a first mechanism. Docs plus one instrument; no src/ ⇒ DUT byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.0 — register the reverify-execution class and its refuted detector`

- ID: `REVERIFY-EXECUTABILITY.1`
  Status: `pending`
  Goal: `Repair 0051's reverify, whose command executes scripts/check_diagnosis_evidence.sh — deleted at e0a71bd.`
  Acceptance: `The one confirmed instance, and the repair is a POINTER repair under 0056: the command must run again, and the CLAIM 0051 makes — that the resume pointer is updated when resumable state changes — is not rewritten to fit whatever the repaired command prints. Note what the dead leg was asserting before deciding how to replace it: the deleted check was CODE-CHANGE-EVIDENCE, retired with CHANGES.md at 0053, and the reverify used DOCTRINE_STAGED_OVERRIDE to prove a code change no longer needs that file co-staged. That assertion may now be carried by TASK-TREE-OWNERSHIP, or may have gone with the check — LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.20's rule applies: before removing a derived declaration, ask what its comparison was catching that nothing else does. If the assertion is homeless, say so rather than quietly dropping the leg.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.2`
  Status: `pending`
  Goal: `Rule the stale-EXPECTATION pattern: a reverify that RUNS but pins a number the repository has since moved past.`
  Acceptance: `A DIFFERENT severity from .1 and must not be merged with it — that conflation is the error this tree's own registration corrected in itself. 0099's reverify runs, exits 0, and prints the authoritative figure; what is stale is its "# expect ... 141.8 % (371,793 B against 262,144 B)" annotation, against 71.9 % today. The number moved because the repair 0099 PROMPTED landed, so the annotation is not wrong about the past and is misleading about the present: a reader running it cannot tell "the repair worked" from "something broke". 0049's repaired reverify already demonstrates the treatment — name the dated points, say the figure MOVES, and point at the authoritative producer — so the leaf must decide whether that is a general rule for expectation annotations or a case-by-case edit, and must respect that 0099 is a DATED record whose measurement is not to be rewritten (MEMORY_ARCHITECTURE.md section 10, 0056). Must also measure how many other reverify annotations pin a moving number, since one instance is an anecdote.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.3`
  Status: `pending`
  Goal: `Decide whether anything watches this class, with the by-product route considered before any mechanism.`
  Acceptance: `Deliberately LAST: a detector designed while known instances are unrepaired is fitted to a broken baseline. The static path predicate is already REFUTED at .0 and may not be resurrected without new evidence. The only sound detector EXECUTES the command, which sweep_controls.py already does for the 29 controls and nothing does for the 157 cards — so the honest options are a sweep-like INSTRUMENT (not a gate: nondeterministic cost, and several reverifies write files, which DOCTRINE_ENFORCEMENT.md section 4(3)/(4) forbids in a check), a COMMIT.md step in the manner of ci_verdict.sh and pin_freshness.sh, or RECORDED ACCEPTANCE. The by-product route must be stated first: a reverify is run when someone doubts a fact, so the question is whether that happens often enough to be the mechanism — and .0's 272-commit gap is the measured answer that it does not. Must state the cost of executing the corpus before proposing to.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `REVERIFY-EXECUTABILITY.1` | `pending` | **First, because it is the one confirmed defect and its diagnosis is already complete.** A dead producer is repaired before the class around it is theorized about. |
| 2 | `REVERIFY-EXECUTABILITY.2` | `pending` | Second: a different and milder severity, with one known instance and a population that has not been counted. Ordered after `.1` so the two are never merged — conflating them is the error `.0` corrected in its own first draft. |
| 3 | `REVERIFY-EXECUTABILITY.3` | `pending` | Deliberately last — see its Acceptance. A detector fitted while known instances are unrepaired is fitted to a broken baseline, and the cheap candidate is already refuted. |

## Decisions

- `2026-08-28` (registration): **The remedy was built before it was proposed, and it failed.**
  The obvious move — a static census of paths a `reverify:` names — was written, run over the
  live corpus, and hand-classified: **16 fires, 1 real**, and **blind to `0049`**, the case that
  motivated it. Registering a tree whose first leaf was *"build the census"* would have shipped a
  detector that cries wolf fifteen times out of sixteen. `0066` §(a)'s rule generalizes: **test
  the named candidate before choosing between the alternatives.**
- `2026-08-28` (registration): **The refuted probe is TRACKED, not deleted.** A refutation nobody
  can re-run is exactly the unfalsifiable claim [`0073`](../decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md)
  names, and this tree's whole subject is producers a reader cannot run. Its `--self-test` row
  `S3` requires the **blindness to reproduce**, so a well-meaning later edit that "fixes" the path
  pattern is changing the claim rather than a bug — and a row goes red to say so.
- `2026-08-28` (registration): **Two severities, kept apart.** A producer that **crashes**
  (`0049`, `0051`) and one that **runs while its expectation annotation is superseded** (`0099`)
  are not the same defect and do not take the same repair. The registration's own first draft
  called them *"two dead-or-stale producers"* under one label; separating them is `.1` and `.2`.
- `2026-08-28` (registration): **The duration is measured, not estimated.** A draft said *"three
  weeks"*. `git` says **269 commits across 20 days** — `e0a71bd..9c684b2^`, both endpoints named — and the
  ancestry check says the producer was valid when written and died at the `CHANGES.md` deletion
  rather than being born dead. A tree about producers that no longer reproduce may not itself
  publish an estimate. **It then published a wrong tally instead; see the correction below.**

- `2026-08-28` (`.0`, **CORRECTION — the registration published a wrong tally in the very leaf
  about producers that no longer reproduce**): `.0` landed saying the dead interval was **272
  commits**. It is **269**. The published figure was `git rev-list --count e0a71bd..HEAD` taken
  when `HEAD` was `740d318` — **three commits past the repair, and all three were mine**, so the
  tally counted the session that was writing it. The same command reads **274** now, which is the
  whole defect: an interval left open at `HEAD` is not a measurement. The corrected form names
  **both endpoints** — `e0a71bd..9c684b2^` — so it is a derivation rather than a stored number.
  **This is `0051`'s stale-on-arrival ruling and `TOOLBOX.md` §10's *a fixpoint converges for a
  SIZE and not for a COUNT OF COMMITS*, walked into by a session that had read both the same
  day.** Corrected in place, with what was published disclosed beside it, on
  [`0099`](../decisions/0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md)'s precedent:
  a figure that was never right at any moment is repaired, not merely superseded, and the first
  version is recorded so the repair is not silent.
- `2026-08-28` (`.0`): **The instrument for this class exists and structurally cannot see where
  the number was written.** `scripts/pinned_git_tally_census.py` owns exactly *"an assertion
  PINNED to a number git history moves"*, and its universe is **tracked executable-shaped files**
  — 118 of them, 0 under `docs/`. So a tally pinned in a `scripts/*.sh` is measured and the same
  tally in layer-B prose is invisible. That is not a defect in the census, whose scope is
  declared; it is an unowned gap, and it is recorded rather than repaired here because widening
  a census to prose is the class `DOCTRINE_ENFORCEMENT.md` §9 measures as the registry's blind
  spot. See the Open Question below.

- `2026-08-28` (`.0`, **SECOND CORRECTION — the same registration also hand-tallied its
  buckets, and two of four were wrong**): published `10/2/2/1`; measured **`CREATED 12 /
  DELIBERATE 2 / PROSE_ONLY 1 / UNEXPLAINED 1`**. The headline it sits under — *16 fires, 1
  real* — was and is correct, **which is precisely why this went unnoticed**: a wrong
  sub-tally beneath a right total looks like arithmetic nobody needs to check. Both errors in
  this registration have one cause — **a number a human counted off a listing** — so the
  repair is not a better count but a **producer**: `classify()` now emits the partition,
  `--self-test` floors the bucket sum against the fire count, and `S5` requires the known dead
  producer to land `UNEXPLAINED` and the partition to be non-constant. **Neither correction was
  found by any mechanism; both were found by being asked a second time whether the finding
  stood.** That is `DOCTRINE_ENFORCEMENT.md` §9's *"nothing here reads a claim published in
  prose"*, arriving twice in one leaf.

## Open Questions

- **How many of the 157 actually run?** Unknown, and deliberately so until `.3` rules on whether
  executing them is safe and affordable. `.0`'s refuted probe gives a **lower bound of 1** and no
  upper bound at all, and saying so is more useful than a number nobody can stand behind.
- **Who watches a commit tally written into prose?** `scripts/pinned_git_tally_census.py`
  measures the class over **executables only** (118 tracked, none under `docs/`), so `.0`'s own
  272 was outside every instrument the repository has. Widening it to prose runs straight into
  §9's *"nothing here reads a claim published in prose"*, so this is a real gap with an expensive
  repair and no owner. Not opened here; recorded so the next session does not rediscover it.
- **Does any *landed* verification rest on a `reverify:` that was dead at the time it was cited?**
  A real question, adjacent to `CONTROL-SURFACE-HEALTH`'s own open question about red controls,
  and not opened here.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-28` | `.0` | `CLASS MEASURED: 0049's reverify dead from e0a71bd (2026-08-08) to 9c684b2 — 269 commits landed while it was dead (e0a71bd..9c684b2^), 20 days, ancestry-checked so "valid when written, died at the deletion" is derived rather than assumed. NOBODY MEASURES IT, VERIFIED: zero occurrences of "reverify" in scripts/claim_leg_census.py; scripts/measure_km_evidence.py measures COVERAGE and says so in its own header. CHEAP DETECTOR BUILT AND REFUTED: 208 facts, 157 with a reverify, 16 fires, 1 real (0051, executing the deleted scripts/check_diagnosis_evidence.sh); the other 15 are outputs the command creates (10), deliberately-absent paths inside the reverify's own negative control (2), and paths in prose commentary rather than in the command (2). AND IT MISSES 0049 — a bare CHANGES.md has no directory separator. REFUTATION PROMOTED RUNNABLE: scripts/reverify_path_residue_probe.py, --self-test 3/3, whose S3 row requires the blindness to reproduce. OWNERSHIP SEARCHED: CLAIM-VERIFICATION-ADOPTION done and measuring a disjoint leg; CONTROL-SURFACE-HEALTH owns controls, not cards. bash scripts/check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean.` | `registered` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `REVERIFY-EXECUTABILITY.0 — register the reverify-execution class and its refuted detector` | Docs + `scripts/reverify_path_residue_probe.py`. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)). |

## Changelog

- `2026-08-28` (`.0`, correction): **The registration's own commit tally was wrong — 272 should
  read 269** (`e0a71bd..9c684b2^`). It was measured as an interval open at `HEAD`, three commits
  after the repair, so it counted the session writing it and moves every time anything lands.
  Corrected in place with the published figure disclosed, and restated as a **named interval**
  rather than a stored number. Found by re-checking on challenge rather than by any mechanism:
  the instrument that owns this class, `pinned_git_tally_census.py`, scans executables and has
  **0** members under `docs/`.

- `2026-08-28`: **Created from a defect found by accident, in the only two records a session
  happened to open.** `KNOWLEDGE-MAP` asserts a `reverify:` is **present**; nothing asserts it
  **runs**. `0049`'s had raised `FileNotFoundError` across **269 commits** (`e0a71bd..9c684b2^`) under a green doctrine,
  and `0099`'s pins a figure the repository has since moved past. **The obvious remedy was built
  before it was proposed and it failed** — a static path census fires **16** times with **1**
  real, and is **blind to `0049`**, the case it was built for — so the tree is registered around
  the *class*, with the refuted detector kept tracked and labelled so the refutation is
  re-runnable rather than asserted. Two severities are kept apart (`.1` crashes, `.2` stale
  expectations), and the detector question is deliberately last.
