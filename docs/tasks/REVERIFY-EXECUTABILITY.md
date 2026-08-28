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
  Children: `.0` (register the tree), `.1` (repair the one confirmed dead producer), `.2` (rule the stale-expectation pattern), `.4` (repair the fields that were never pasteable, found by `.1`), `.3` (decide whether anything watches the class)

- ID: `REVERIFY-EXECUTABILITY.0`
  Status: `done`
  Goal: `Register this tree: a reverify: is asserted to be PRESENT and never to RUN, one is dead, one pins a superseded number, and the cheap detector for the class is refuted.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The class is MEASURED rather than asserted, its cheap detector is tested rather than proposed, and every figure has a producer a reader can run.`
  Verification: `MEASURED, AND THE MEASUREMENT REFUTED THE REMEDY IT WAS TAKEN TO SUPPORT. THE CLASS IS REAL: 0049's reverify sized a file list containing CHANGES.md, deleted at e0a71bd on 2026-08-08 (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b), and raised FileNotFoundError from that commit until 9c684b2 repaired it — DERIVED FROM GIT, NOT ESTIMATED: f9e1c61 (where the reverify was written) is an ancestor of e0a71bd, so it was valid when written and died at the deletion, and 269 COMMITS landed while it was dead — git rev-list --count e0a71bd..9c684b2^ — across 20 days. TWO DRAFTS OF THIS FIGURE WERE WRONG AND BOTH ARE RECORDED: the first said "three weeks", an estimate; the second said 272, which is git rev-list --count e0a71bd..HEAD measured when HEAD was 740d318, THREE COMMITS PAST THE REPAIR AND ALL THREE MINE. The endpoints are named here precisely so the figure cannot drift: an open interval ending at HEAD is not a measurement of anything, and the same command reads 274 by the time this sentence lands. NOBODY MEASURES IT, VERIFIED RATHER THAN ASSUMED: grep for reverify in scripts/claim_leg_census.py returns ZERO occurrences, and scripts/measure_km_evidence.py measures reverify COVERAGE (cards with evidence: and no reverify:) while its own header states it never checks that a cited command runs. TOOLBOX section 8 states the limit in the abstract; no number existed. THE CHEAP DETECTOR WAS BUILT AND IS REFUTED, which is why this tree does not propose it: does every repo-relative path a reverify names still exist? Over 208 facts, 157 of which carry a reverify, it fires 16 times. Hand-classifying all sixteen leaves ONE real defect — 0051, whose command executes scripts/check_diagnosis_evidence.sh, deleted at the same e0a71bd. The other fifteen are three kinds of false positive, none of them tunable, and THE PARTITION IS NOW EMITTED BY THE PROBE RATHER THAN COUNTED BY HAND: CREATED 12 (outputs the command makes on its way), DELIBERATE 2 (paths inside the reverify's own negative control, which must NOT exist), PROSE_ONLY 1 (named in the trailing commentary, not in the command), UNEXPLAINED 1 (the residual, and the only class that is a defect). THE FIRST CITATION OF THESE BUCKETS HAND-TALLIED THEM AS 10/2/2/1 AND TWO OF THE FOUR WERE WRONG — recorded rather than quietly fixed, because the headline (16 fires, 1 real) survived unchanged, which is exactly what makes a wrong sub-tally invisible. The classifier is a reading aid over an already-refuted predicate, never a gate, and its --self-test now floors the bucket sum against the fire count and requires the known dead producer to land UNEXPLAINED. AND THE FACT THAT DECIDES IT: THE PREDICATE DOES NOT CATCH 0049, the case it was built for — CHANGES.md carries no directory separator, and a path pattern that does not require one matches ordinary prose everywhere. One-for-sixteen AND blind to its motivating case is 0055 (c)'s "a predicate that passes the one case it was built for is measuring nothing" and the cry-wolf shape 0075 declines a gate on. THE REFUTATION IS RUNNABLE, NOT ASSERTED: scripts/reverify_path_residue_probe.py is promoted tracked and labelled REFUTED in its own docstring, with a --self-test whose third row requires the blindness to REPRODUCE, so a later edit that "fixes" the pattern has changed the claim rather than a bug. 3/3 PASS. A refutation nobody can re-run is the unfalsifiable claim 0073 names. OWNERSHIP SEARCHED: CLAIM-VERIFICATION-ADOPTION is done and its .1a measured a DISJOINT leg (267 of 479 claims naming no producer at all); CONTROL-SURFACE-HEALTH owns the 29 CONTROLS, not the 157 cards. So this is a first mechanism. Docs plus one instrument; no src/ ⇒ DUT byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.0 — register the reverify-execution class and its refuted detector`

- ID: `REVERIFY-EXECUTABILITY.1`
  Status: `done`
  Goal: `Repair 0051's reverify, whose command executes scripts/check_diagnosis_evidence.sh — deleted at e0a71bd.`
  Acceptance: `The one confirmed instance, and the repair is a POINTER repair under 0056: the command must run again, and the CLAIM 0051 makes — that the resume pointer is updated when resumable state changes — is not rewritten to fit whatever the repaired command prints. Note what the dead leg was asserting before deciding how to replace it: the deleted check was CODE-CHANGE-EVIDENCE, retired with CHANGES.md at 0053, and the reverify used DOCTRINE_STAGED_OVERRIDE to prove a code change no longer needs that file co-staged. That assertion may now be carried by TASK-TREE-OWNERSHIP, or may have gone with the check — LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.20's rule applies: before removing a derived declaration, ask what its comparison was catching that nothing else does. If the assertion is homeless, say so rather than quietly dropping the leg.`
  Verification: `REPAIRED, AND RE-RUN VERBATIM OUT OF THE FILE — which is the entire point of the leaf. THE NAMED DEFECT, CONFIRMED: the published field ran scripts/check_diagnosis_evidence.sh, deleted at e0a71bd with CHANGES.md (0053); measured exit 127, and the failure was QUIET rather than loud — the shape was cmd >/dev/null && echo ok, so a reader saw one ok: line where two were expected and a bash: No such file line on stderr. WAS THE ASSERTION HOMELESS? NO — ANSWERED BY MEASUREMENT, NOT ASSUMED, per the leaf's own acceptance. CODE-CHANGE-EVIDENCE is retired, so the leg's SUBJECT is gone; its PROPERTY is not. Derived by the repaired command itself (awk over the driver's DOCTRINES array, then grep for diff --cached / DOCTRINE_STAGED_OVERRIDE), never counted by hand: EXACTLY ONE registered check reads the staged set at all — scripts/check_task_tree_ownership.sh — and it names MEMORY.md ZERO times. So 0051 decision-rule 5 now holds REGISTRY-WIDE, which is STRONGER than the published leg, which tested one check. That population claim is leg 2 of the repaired field, and it is the floor that lets the single-check test in leg 3 stand for the whole registry. SECOND DEFECT, FOUND WHILE REPAIRING AND NAMED BY NO LEAF: THE FIELD WAS NEVER PASTEABLE. Its bash -c wrapper carried backslash-escaped quotes, which are only correct if something applies YAML double-quoted-scalar unescaping first. NOTHING IN THIS REPOSITORY DOES — verified rather than assumed: gen_knowledge_map.sh strip() removes one leading and one trailing quote and nothing else, check_knowledge_map.sh is awk and asserts only that the key is PRESENT, and no front-matter consumer imports a YAML parser. Executed to prove it: the published field, outer quotes stripped, raised unexpected EOF while looking for matching quote BEFORE reaching the deleted script — so even leg 1, which was alive, did not run as published. The wrapper is therefore gone: the field's text minus its outer quotes is now EXACTLY what runs, with no escape layer at all. THE CLAIM IS UNCHANGED AND WAS NOT REWRITTEN TO FIT THE COMMAND (0056): the field is replaced outright on the 0030 precedent (git show 45cb334) and names its own amendment inside itself, which is the non-silence 0056 requires. NEGATIVE-CONTROLLED, ON THE PUBLISHED TEXT RATHER THAN A DRAFT, via scripts/negative_control.sh, whose apply refuses a zero-match substitution so each verdict is a known-run experiment: A) a registry that gains a SECOND staged-set reader FIRES leg 2; B) the reader re-acquiring a MEMORY.md co-staging requirement FIRES leg 3; C) a mere prose MENTION of MEMORY.md stays SILENT — the discrimination 0051 itself demanded of check_memory_architecture.sh. Each probe restored the subject byte- and mode-identical. A fourth, lexical leg (grep -q MEMORY.md over the check) was DESIGNED AND DROPPED: it would have gone red on control C, which is the cry-wolf shape 0051 warns against in its own Why-a-gate-here section. THE CLASS BEHIND THE SECOND DEFECT IS MEASURED BY A TRACKED PRODUCER, because this tree's acceptance forbids publishing a claim a reader cannot re-run: scripts/reverify_paste_fidelity_census.py, --self-test 6/6. Of 157 fields carrying a reverify, 31 could not be pasted verbatim before this commit and 30 after it, 0051 moving WRAPPER to UNFLAGGED. AND THE PRODUCER CORRECTED ME BEFORE ANYTHING WAS PUBLISHED: a hand-run census in the same session said 21, because it used a single-line field regex where the repository's own extractor is multi-line, and applied the parse leg only to escaped fields. That is .0's hand-tally failure arriving a third time in this tree, caught this time by writing the producer first. THE HEADLINE IS PUBLISHED AS A LOWER BOUND: UNFLAGGED means neither cheap leg fired, never that the command runs, and only executing it would prove that — .3's question, untouched. AND THE REPAIR TURNED ONE OF THIS TREE'S OWN CONTROLS RED, WHICH IS RECORDED RATHER THAN QUIETLY FIXED: .0's scripts/reverify_path_residue_probe.py pinned row S5 to 0051 as the UNEXPLAINED instance, and repairing 0051 is exactly what invalidated it — the card now names the deleted script only in its amendment note, so PROSE_ONLY is the CORRECT verdict and the EXPECTATION was what went stale. That is .2's severity class landing inside .0's own control. Repaired the way .2 will have to generalize: the discrimination moved to a CONSTRUCTED fixture (0047 rung R1) that no future repair can invalidate, the live corpus is read only for the shape of the partition, and the probe is 7/7. MEASURED EFFECT OF .1 ON THAT PROBE: its UNEXPLAINED bucket, the only class that is a defect, goes 1 to 0 — the single real finding of .0's refuted predicate is now repaired. Checks: bash scripts/check_doctrines.sh 12/12 PASS; cargo check --all-targets and cargo test both exit 0 (unchanged — docs plus one instrument, no src/ so the DUT is byte-identical).`
  Commit: `REVERIFY-EXECUTABILITY.1 — the reverify was escaped for a parser this repo does not have`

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

- ID: `REVERIFY-EXECUTABILITY.4`
  Status: `pending`
  Goal: `Repair the reverify: fields that cannot be pasted verbatim — 30 measured, and that figure is a floor.`
  Acceptance: `A THIRD SEVERITY, and it is NOT .1 or .2 repeated at scale. .1's producer ran and then failed on a deleted path; .2's runs and prints a superseded expectation; THESE NEVER BECOME COMMANDS AT ALL. A field escaped for a YAML unescape that no consumer in this repository performs is broken on the day it is written, so no retirement, deletion or drift bounds it and no git interval can be quoted for it — which also means .0's "valid when written, died at X" framing does not apply and must not be borrowed. THE POPULATION IS MEASURED BY A TRACKED PRODUCER, python3 scripts/reverify_paste_fidelity_census.py: 30 of 157 not pasteable after .1, in buckets BOTH 12 / PARSE 13 / WRAPPER 5, with 22 more carrying an escaped quote that neither leg classifies. THE HEADLINE MUST STAY A LOWER BOUND: UNFLAGGED means neither cheap leg fired, never that the field runs, and the leaf may not silently promote it. THE REPAIR SHAPE IS ALREADY RULED by .1 and must be applied rather than re-litigated: drop the wrapper so the field minus its outer quotes is exactly what runs, replace outright on the 0030 precedent, and name the amendment inside the field (0056). ORDERED AFTER .2 FOR A REASON, not by seniority: 13 of the 30 carry a # expect annotation (measured, not impressionistic), and .2 decides whether those may be edited at all — repairing 30 fields before that ruling would settle .2 by accident, in bulk, in the direction that happened to be convenient. FIRST ACT IS TO PARTITION THE 30 BY WHETHER THE COMMAND BENEATH THE ESCAPING STILL RUNS: a field that is both unpasteable AND names a deleted producer is .1's defect too, and repairing only the quoting would hand a reader a command that now parses and still fails.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `REVERIFY-EXECUTABILITY.2` | `pending` | **Next.** A different and milder severity than `.1`, with one known instance and a population that has not been counted. It also now **gates `.4`**: **13 of** the 30 unpasteable fields carry a `# expect` annotation, and `.2` rules whether those may be edited. |
| 2 | `REVERIFY-EXECUTABILITY.4` | `pending` | Third severity, opened by `.1` and measured at **30 of 157** by a tracked producer. Ordered after `.2` so a bulk repair does not settle `.2`'s ruling by accident. |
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

- `2026-08-28` (`.1`): **The assertion was not homeless, and the answer came from a derivation
  rather than a reading.** `.1`'s acceptance asked whether the dead leg's claim had moved to
  `TASK-TREE-OWNERSHIP` or gone with `CODE-CHANGE-EVIDENCE`. Neither, exactly: the *subject* is
  retired, the *property* is now **registry-wide**. Of the registered checks, **exactly one reads
  the staged set at all** — `scripts/check_task_tree_ownership.sh` — and it names `MEMORY.md`
  nowhere. The repaired field derives that population itself (awk over the driver's `DOCTRINES`
  array), so the count is never written down and cannot go stale; it is `.0`'s
  *"an interval open at `HEAD` is not a measurement"* applied to a **population** instead of a
  span.
- `2026-08-28` (`.1`): **A fourth leg was designed and dropped, and the reason is the finding.**
  A lexical `grep -q MEMORY.md` over the check would have been the cheapest possible assertion —
  and control **C** shows it goes red on a *comment* that says `MEMORY.md` is deliberately not
  asserted. That is [`0051`](../decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
  own rule, from the section that justified gating this file at all: *a check that cannot
  distinguish its subject from a mention of its subject is wrong in whichever direction it errs.*
  The behavioural leg 3 already carries the claim, negative-controlled both ways.
- `2026-08-28` (`.1`, **A SECOND DEFECT, IN A CLASS NO LEAF HAD NAMED**): **the field was escaped
  for a parser this repository does not have.** `0051`'s `reverify:` wrapped its command in
  `bash -c` with backslash-escaped quotes, which are correct **only** if something applies YAML
  double-quoted-scalar unescaping before the text reaches a shell. Nothing here does — verified,
  not assumed: `gen_knowledge_map.sh`'s `strip()` removes one leading and one trailing `"` and
  nothing else, `check_knowledge_map.sh` is `awk` and asserts only that the key is *present*, and
  no front-matter consumer imports a YAML parser. So the published field could not be pasted, and
  **even the leg that was alive did not run**. The rule that outlives it: **the escaping level of a
  stored command is a property of its READER, and a field escaped one level too much is
  indistinguishable from a careful one on review.**
- `2026-08-28` (`.1`): **The census was written before the number was published, and it corrected
  the number.** A hand-run pass in the same session put the class at **21**; the tracked producer
  `scripts/reverify_paste_fidelity_census.py` says **31** before this commit and **30** after,
  because the hand pass used a single-line field regex where this repository's own extractor is
  multi-line, and applied the parse leg only to fields already carrying an escape. This is the
  third hand-tally error in this tree — after `.0`'s *272* and its *10/2/2/1* — and the **first
  caught before publication**, by the only thing that has ever caught one here: writing the
  producer first.
- `2026-08-28` (`.1`): **`PARSE` alone under-counts, and `0051` is the proof, which is why the
  census has two legs.** `0051`'s published field **parses** — the nested `bash -c` defers the
  breakage to run time — and still cannot run. A one-leg census would have reported the class at
  25 and called `0051` clean, on the day it was repaired for being broken.

- `2026-08-28` (`.1`): **A repair invalidated a control this tree had written three commits
  earlier, and the control was right.** `.0`'s residue probe pinned row `S5` to `0051` as *the*
  `UNEXPLAINED` instance. Repairing `0051` moved it to `PROSE_ONLY` — the correct verdict, since
  the card now names the deleted script only in its amendment note — so what failed was the
  **expectation**, not the classifier. That is `.2`'s severity landing inside `.0`'s own control,
  before `.2` has ruled. Treated as the ruling's first data point rather than as a nuisance: a row
  pinned to a **live defect** goes red on the day the defect is fixed, and a row that is red for
  the right reason is still a row a reader learns to ignore. The discrimination moved to a
  **constructed fixture** ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)
  rung R1), where no future repair can reach it; the live corpus is now read only for the *shape*
  of the partition. Effect: the probe's `UNEXPLAINED` bucket, its only defect class, goes **1 → 0**.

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
| `2026-08-28` | `.1` | `REPAIRED AND RE-RUN VERBATIM FROM THE FILE: the field, outer quotes stripped, now prints three ok: lines and exits 0, where the published text exited 127. TWO DEFECTS. ONE, the named one: leg 2 ran scripts/check_diagnosis_evidence.sh, deleted at e0a71bd with CHANGES.md (0053). TWO, unnamed by any leaf: the bash -c wrapper is escaped for a YAML unescape NO consumer here performs, so the field was never pasteable and even the live leg did not run. HOMELESSNESS ANSWERED BY DERIVATION: exactly one registered check reads the staged set at all, scripts/check_task_tree_ownership.sh, and it names MEMORY.md zero times, so 0051 decision-rule 5 holds registry-wide. NEGATIVE-CONTROLLED ON THE PUBLISHED TEXT via scripts/negative_control.sh: a second staged-set reader FIRES leg 2, a returning MEMORY.md requirement FIRES leg 3, a prose MENTION stays SILENT, each subject restored byte- and mode-identical. CLASS MEASURED BY A TRACKED PRODUCER: scripts/reverify_paste_fidelity_census.py, --self-test 6 of 6, 31 of 157 not pasteable before this commit and 30 after, published as a LOWER BOUND because UNFLAGGED means neither cheap leg fired and not that the command runs. A hand-run pass had said 21; the producer corrected it before publication. SIDE EFFECT OWNED, NOT LEFT: .0's residue probe pinned row S5 to 0051 as its UNEXPLAINED instance, so this repair turned it RED. The classifier is right and the expectation was stale, which is .2's class inside .0's control; S5 now asserts the discrimination on a constructed fixture and the probe is 7 of 7. Its UNEXPLAINED bucket goes 1 to 0. bash scripts/check_doctrines.sh 12 of 12 PASS; cargo check --all-targets and cargo test exit 0.` | `repaired` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `REVERIFY-EXECUTABILITY.0 — register the reverify-execution class and its refuted detector` | Docs + `scripts/reverify_path_residue_probe.py`. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)). |
| `.1` | `REVERIFY-EXECUTABILITY.1 — the reverify was escaped for a parser this repo does not have` | Repairs `0051`'s `reverify:`; adds `scripts/reverify_paste_fidelity_census.py`; opens `.4`. |

## Changelog

- `2026-08-28` (`.1`): **The leaf was opened for a dead script and closed on a second defect.**
  `0051`'s `reverify:` did run a producer `0053` had deleted — confirmed, exit `127`. But the
  field could not have been pasted **even with that script present**: its `bash -c` wrapper is
  escaped for a YAML unescape no consumer in this repository performs. The repair drops the
  wrapper, so the field minus its outer quotes is exactly what runs; the claim is untouched, and
  the amendment is named inside the field on `0030`'s precedent. The dead leg's assertion turned
  out to be **carried and widened** rather than homeless — exactly one registered check reads the
  staged set, and it names `MEMORY.md` nowhere. The second defect is a **class of 30 of 157**,
  measured by a tracked producer and registered as `.4`.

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
