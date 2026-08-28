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
  Children: `.0` (register the tree), `.1` (repair the one confirmed dead producer), `.2` (rule the stale-expectation pattern), `.5` (repair the instances that ruling names; `.5a`/`.5b`/`.5c`), `.6` (the inert legs after the first comment, found at `.5c`; `.6a`/`.6b`/`.6c`), `.7` (the re-derivation on challenge, which corrected `.5c` and `.1`), `.8` (the second re-derivation on challenge, which corrected `.6a`), `.4` (repair the fields that were never pasteable, found by `.1`), `.3` (decide whether anything watches the class)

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
  Status: `done`
  Goal: `Rule the stale-EXPECTATION pattern: a reverify that RUNS but pins a number the repository has since moved past.`
  Acceptance: `A DIFFERENT severity from .1 and must not be merged with it — that conflation is the error this tree's own registration corrected in itself. 0099's reverify runs, exits 0, and prints the authoritative figure; what is stale is its "# expect ... 141.8 % (371,793 B against 262,144 B)" annotation, against 71.9 % today. The number moved because the repair 0099 PROMPTED landed, so the annotation is not wrong about the past and is misleading about the present: a reader running it cannot tell "the repair worked" from "something broke". 0049's repaired reverify already demonstrates the treatment — name the dated points, say the figure MOVES, and point at the authoritative producer — so the leaf must decide whether that is a general rule for expectation annotations or a case-by-case edit, and must respect that 0099 is a DATED record whose measurement is not to be rewritten (MEMORY_ARCHITECTURE.md section 10, 0056). Must also measure how many other reverify annotations pin a moving number, since one instance is an anecdote.`
  Verification: `RULED, MEASURED AND REPAIRED, and the ruling is GENERAL rather than case-by-case because the defect is a SPEECH ACT and not a number. THE INSTANCE, RE-DERIVED AT THE MOMENT OF WRITING: 0099's producer runs and exits 0 — it is not .1's severity — and its annotation pins FIVE figures, where the leaf's own acceptance had named one. It says expect 141.8 percent (371,793 B against 262,144 B), TOOLBOX.md at 83.4 percent, DOCTRINE_ENFORCEMENT.md at 30.9 percent and 3 READ-PATH BREACHES; python3 scripts/live_doc_inventory.py --census reads 71.9 percent (188,459 B), 32.6, 10.7 and 2. Nothing is broken: the fall IS the repair 0099 prompted, landing — which is exactly why a reader cannot tell that from a regression. THE RULE, recorded at 0114: an annotation may pin the command's SHAPE and its STRUCTURAL claims — which lines appear, which floors fire, which members are in the set, the exit code — and a measurement the repository MOVES is written as a DATED OBSERVATION naming the authoritative producer, never as an expect. Expect X is a prediction about a future run and goes stale; on DATE this read X is a record of a past one and cannot. GENERAL, because the flaw is in the form: every annotation in the predictive tense over a moving quantity has it whether or not its number is right today, which 0091 demonstrates below. 0049's already-repaired annotation is the shape, and it was arrived at INDEPENDENTLY before this rule existed — three dated points, the figure declared to MOVE, the producer named — which is the evidence that the rule is descriptive rather than invented. REPAIRED AS A POINTER, NOT A CLAIM (0056): 0099's reverify is replaced outright on the 0030 precedent and names its own amendment inside itself; 0099's PROSE measurement of 141.8 percent at 2026-08-20 is UNTOUCHED, because a dated measurement is not made false by the world moving. The repair KEEPS the old numbers and re-labels them, adding the second dated point beside them — deleting them would destroy the comparison that makes the movement legible. Verified pasteable under .1's rule and re-run verbatim: exits 0 and prints the 71.9 percent line. POPULATION MEASURED BY A TRACKED PRODUCER, because one instance is an anecdote and this tree's acceptance forbids a claim a reader cannot re-run: scripts/reverify_expectation_census.py, --self-test 8/8. Of 158 fields carrying a reverify, 11 pin a moving figure with neither a date nor a disclaimer. THE DENOMINATOR MOVED WHILE THIS LEAF WAS WRITING IT AND THAT IS DISCLOSED RATHER THAN QUIETLY CORRECTED: it was 12 of 157 before the repair, 11 of 157 after it, and 11 of 158 once 0114 landed — 0114 is itself a fact card with a reverify, so it adds exactly 1 to the denominator and 0 to the class. The STABLE claims are the 11 and the 3/1/7 partition. TWO PREDICATE LEGS EARNED THEIR PLACE BY MEASUREMENT. Leg 2, the moving-literal requirement, is what makes it usable: drop it and the population is 62, almost all of it expect 7 rows / 0 failed, a FIXTURE ROW COUNT that moves only when someone edits the fixture and is correctly NOT this class — row S5 pins that exclusion. Leg 3 was TOO NARROW on its first draft and three COMPLIANT records paid for it: 0070, 0074 and 0063 each disclaim in their own words (the field sizes drift by construction, DO NOT PIN THE DENOMINATORS, read the prose count with its observer effect) and a two-pattern test could not hear them. Widening moved all three out. THE CENSUS REPORTS A POPULATION AT RISK AND NEVER A DEFECT LIST, and that limit is load-bearing rather than modest: staleness is decided by RUNNING the command, which is .3's question. Four of the eleven were verified by running that one command each, and the partition is EMITTED from a declared table rather than tallied: 0090 STALE (pins 300 sections and 279 / 1,044,254 B / 74.8 percent; development_notes_residue_probe.py disagreed on all four on 2026-08-28), 0092 STALE (pins static preamble 718 B against a 1536 B budget; check_memory_architecture.sh reported a different figure against a different budget), 0094 STALE (pins 279 B and a 278 B high-water; the same check reported a smaller file against a larger high-water), and 0091 CURRENT — it pins 10 sections / 338,211 B and the producer still read exactly that. THE VERIFICATION TABLE RESTATES NONE OF THE PRODUCERS' CURRENT NUMBERS, on this leaf's own rule: it names what each CARD pins, which is static text, plus the producer and a DATED verdict. A first draft of that table pinned the producer output and was stale within the same commit, because appending this leaf's own DEVELOPMENT_NOTES entry moved two of the four figures — the defect being catalogued, arriving one level up, inside the instrument built to catalogue it. 0091 IS THE ROW THAT MATTERS: it proves the class is about FORM and not FALSITY, and it is why CURRENT is printed beside STALE instead of being quietly omitted. Seven remain unverified and are NOT asserted defective. THE TABLE THAT RECORDS OTHER RECORDS' STALENESS IS FLOORED AGAINST GOING STALE ITSELF: row S7 requires an entry naming a card the predicate no longer flags to be a hard failure, so a repair that moves a card out of the class cannot leave a verdict behind it. NOT A GATE, DECIDED RATHER THAN PENDING, and refused on a reason that is NOT the ratio — it measures better than the two prose predicates this repository has already declined (0075 at 3 fires / 1 real, 0111 at 6 / 0). The check cannot decide its own subject: a pinned figure is a defect only if it disagrees with what the command prints, computing that means executing the corpus, and DOCTRINE_ENFORCEMENT.md section 4(3)/(4) forbids a check to do that. A shape-only gate would block 0091, whose numbers are right. Checks: bash scripts/check_doctrines.sh 12/12 PASS after refreshing the registry's declared docs/decisions/ index_entries 113 to 114, which leg D of check_live_doc_containment.py caught before the commit could be written; check_markdown_tables.sh clean; frontier_integrity.py and index_frontier_agreement.py clean; both sibling censuses still green (paste-fidelity 6/6, residue probe 7/7). Docs plus one instrument; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.2 — the annotation was not wrong, it was in the wrong tense`

- ID: `REVERIFY-EXECUTABILITY.3`
  Status: `pending`
  Goal: `Decide whether anything watches this class, with the by-product route considered before any mechanism.`
  Acceptance: `Deliberately LAST: a detector designed while known instances are unrepaired is fitted to a broken baseline. The static path predicate is already REFUTED at .0 and may not be resurrected without new evidence. The only sound detector EXECUTES the command, which sweep_controls.py already does for the 29 controls and nothing does for the 157 cards — so the honest options are a sweep-like INSTRUMENT (not a gate: nondeterministic cost, and several reverifies write files, which DOCTRINE_ENFORCEMENT.md section 4(3)/(4) forbids in a check), a COMMIT.md step in the manner of ci_verdict.sh and pin_freshness.sh, or RECORDED ACCEPTANCE. The by-product route must be stated first: a reverify is run when someone doubts a fact, so the question is whether that happens often enough to be the mechanism — and .0's 272-commit gap is the measured answer that it does not. Must state the cost of executing the corpus before proposing to.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.4`
  Status: `pending`
  Goal: `Repair the reverify: fields that cannot be pasted verbatim — 30 measured, and that figure is a floor.`
  Acceptance: `A THIRD SEVERITY, and it is NOT .1 or .2 repeated at scale. .1's producer ran and then failed on a deleted path; .2's runs and prints a superseded expectation; THESE NEVER BECOME COMMANDS AT ALL. A field escaped for a YAML unescape that no consumer in this repository performs is broken on the day it is written, so no retirement, deletion or drift bounds it and no git interval can be quoted for it — which also means .0's "valid when written, died at X" framing does not apply and must not be borrowed. THE POPULATION IS MEASURED BY A TRACKED PRODUCER, python3 scripts/reverify_paste_fidelity_census.py: 26 of 158 not pasteable, in buckets BOTH 12 / PARSE 13 / WRAPPER 1. CORRECTED AT .7 — .1 published 30 with WRAPPER 5, because the leg searched the WHOLE field and counted four escapes that sit inside the trailing COMMENT, which the shell never parses. The four are a-delegated-bound-expires, 0063, 0088 and 0113, and they are NOT this leaf's work. THE HEADLINE MUST STAY A LOWER BOUND: UNFLAGGED means neither cheap leg fired, never that the field runs, and the leaf may not silently promote it. THE REPAIR SHAPE IS ALREADY RULED by .1 and must be applied rather than re-litigated: drop the wrapper so the field minus its outer quotes is exactly what runs, replace outright on the 0030 precedent, and name the amendment inside the field (0056). ORDERED AFTER .2 FOR A REASON, not by seniority: 13 of the 30 carry a # expect annotation (measured, not impressionistic), and .2 decides whether those may be edited at all — repairing 30 fields before that ruling would settle .2 by accident, in bulk, in the direction that happened to be convenient. FIRST ACT IS TO PARTITION THE 30 BY WHETHER THE COMMAND BENEATH THE ESCAPING STILL RUNS: a field that is both unpasteable AND names a deleted producer is .1's defect too, and repairing only the quoting would hand a reader a command that now parses and still fails.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.5`
  Status: `done`
  Goal: `Repair the annotations 0114's census names.`
  Children: `.5a` (correct the predicate before repairing anything against it), `.5b` (repair the stale-figure cards), `.5c` (the demonstration values that no longer demonstrate)

- ID: `REVERIFY-EXECUTABILITY.5a`
  Status: `done`
  Goal: `Read the fires before repairing against them — the predicate accused two records that already disclaimed, and the published population is corrected additively.`
  Acceptance: `Split out of .5 the moment reading the eleven flagged annotations in full showed 0064 and 0105 already carrying the conforming form. Repairing a compliant record would have been the busywork .2's own ruling argues against, and leaving the predicate wrong would have made .5b's worklist wrong. The correction must be ADDITIVE on 0114 (this tree's acceptance criterion; 0056's dated-amendment shape), never absorbed, and the widening must be pinned on a CONSTRUCTED fixture rather than on the live cards it exonerates — the failure .1 repaired in the sibling probe.`
  Verification: `READ THE FIRES, AND THE PREDICATE WAS WRONG ABOUT TWO OF THEM. Dumping all eleven flagged annotations in full — which .2 had not done for the seven it left UNVERIFIED — showed 0064 saying THE STABLE CLAIMS ARE THE RATIO AND THE ORDERING, never the last byte of the headroom, and 0105 saying THE STABLE CLAIMS ARE THE DIRECTIONS AND THE FLOORS, never the exact counts. Both are the CONFORMING form 0114 defines, in an idiom leg 3 had not been taught. THIS IS THE SECOND WIDENING AND THE FIFTH RECORD SO ACCUSED: 0063, 0070 and 0074 in .2, plus these two. The generalization recorded at 0114's amendment is sharper than the regex was short — a predicate over prose is calibrated by READING ITS FIRES, and a ratio computed before that reading is a ratio about the predicate's vocabulary rather than about the repository. MEASURED, BEFORE AND AFTER, BY THE TRACKED PRODUCER: PINNED_MOVING 11 to 9 and DATED_OR_DISCLAIMED 17 to 19 over the same 158 fields; the verified partition goes 3/1/7 to 3/1/5 because both records that left were UNVERIFIED, so no verdict was disturbed. RECORDED ADDITIVELY AND NOT ABSORBED, per this tree's own acceptance criterion: 0114 gains a dated Amendment section naming the published figure, the two records, what each already said, and what did NOT change. Its reverify's stable-claim line is updated to 9 and 3/1/5 and says IT READ 11 WHEN THIS RECORD FIRST LANDED. Section (c)'s table is left as written — it was true on the day it was written. THE WIDENING IS PINNED ON A CONSTRUCTED FIXTURE, row S9, NOT on 0064 or 0105 — the exact failure .1 had to repair in the sibling probe, where a row pinned to a live defect went red the day the defect was fixed. --self-test 9/9. AND IT STRENGTHENS THE REFUSAL RATHER THAN WEAKENING IT: a class whose boundary has moved twice under inspection is not one a gate should block commits on, which is now argued at 0114 (e) from the improved number rather than despite it. Checks: check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; the two sibling instruments still green. Docs plus one instrument; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.5a — read the fires before repairing against them`

- ID: `REVERIFY-EXECUTABILITY.5b`
  Status: `done`
  Goal: `Repair the 9 annotations that survive .5a's correction — 3 verified stale, 1 verified current-but-non-conforming, 5 unverified.`
  Acceptance: `THE RULING ALREADY EXISTS (0114) and is applied rather than re-litigated: the repair converts an expect into a DATED OBSERVATION naming the authoritative producer, keeps the old figure rather than deleting it, adds the second dated point beside it, replaces the field outright on the 0030 precedent, and names its own amendment inside the field (0056). THE RECORD PROSE IS NEVER TOUCHED. THE WORKLIST IS RUNNABLE, NOT COPIED: python3 scripts/reverify_expectation_census.py emits the population and the verified partition, and its S7 row FLOORS on an entry naming a card the predicate no longer flags, so the leaf cannot leave a stale verdict behind a repair. START WITH THE THREE VERIFIED STALE — 0090, 0092, 0094 — each of which has a named re-derivation command in the census table. 0091 IS THE INTERESTING ONE AND MUST NOT BE TREATED AS A DEFECT: its figures are CURRENT, so the repair is preventive and the leaf must say so in the amendment rather than implying it was wrong. THE FIVE UNVERIFIED ARE NOT ASSERTED DEFECTIVE, and the leaf must decide, explicitly, whether it verifies them by running their commands — which is .3's boundary and may not be crossed silently — or repairs the TENSE without re-measuring, which is defensible because the record's own date supplies the when, but must be argued rather than assumed. RE-RUN THE CENSUS AFTER THE EDITS and record before/after, since the number 0114 publishes is the one a reader will re-run.`
  Verification: `SEVEN REPAIRED, POPULATION 9 TO 2, AND THE REMAINING TWO ARE A FINDING RATHER THAN A LEFTOVER. REPAIRED to 0114's form — 0066, 0090, 0091, 0093, a-clean-residual, an-atomic-reduction, gate-frequency — each replaced outright on the 0030 precedent, naming its own amendment, with the record prose untouched and the published figures KEPT and re-labelled rather than deleted. THE FIVE UNVERIFIED WERE VERIFIED, and the decision to do so is stated rather than slid past: each command was READ FIRST and only side-effect-free legs were run — live_doc_inventory.py --partitions / --debt / bare, part_depth_probe.py, and a git log walk. a-clean-residual's SECOND leg, which writes scripts/.baseline.py, was DELIBERATELY NOT RUN and that is said here rather than left to be inferred. This is not .3's boundary: .3 asks whether a MECHANISM should execute the corpus; a human running five inspected read-only commands is what .1 and .2 already did. ALL FIVE CAME BACK STALE. THREE FINDINGS WORTH MORE THAN THE REPAIRS. ONE, 0091 was repaired WHILE ITS NUMBERS WERE STILL CORRECT — 10 / 338,211 B / 162, identical to the day it landed — because 0114's class is a FORM and a figure that is right today is still a prediction about tomorrow. TWO, 0093 had a STRUCTURAL claim falsified and not merely a figure: it said CODEBASE_ANALYSIS.md was THE ONLY INVERTED ROW, and MEMORY_ARCHITECTURE.md has since joined it at a 48 B fence, so the word ONLY was itself a dated observation. THREE, gate-frequency-is-not-evidence is the sharpest form of the class — a SLIDING WINDOW. Its command is git log -40 -- MEMORY.md, so its answer moves with every commit touching the file while its text never changes; the band it calls just under the 6144 B cap reads 238-405 B today, the fall being 0051 deleting the derived fields. THE S7 FLOOR FIRED ON THIS TREE'S OWN INSTRUMENT: repairing 0090 and 0091 left the VERIFIED table naming two cards the predicate no longer flags, and the census REFUSED TO RUN until they were removed — the anti-staleness leg working, not a nuisance. 0091's field still PARSE-FAILs when pasted, and that is PRE-EXISTING and .4's, verified against git show HEAD rather than assumed. Checks: check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; expectation census --self-test 9/9 and PINNED_MOVING 9 to 2; paste-fidelity 30 unchanged, so no field was made worse. Docs plus one instrument; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.5b — seven annotations re-dated, and the floor fired on our own table`

- ID: `REVERIFY-EXECUTABILITY.5c`
  Status: `done`
  Goal: `Repair 0092 and 0094 — whose defect is not a stale figure but a DEMONSTRATION VALUE that no longer demonstrates.`
  Acceptance: `A FOURTH SEVERITY, and .5b split it out rather than bundling it because the repair is different in kind. These two annotations pin an env override chosen RELATIVE TO A LIVE QUANTITY, and the quantity has moved past it, so the leg silently stops firing. MEASURED, not suspected: MEMORY_POINTER_PREAMBLE_BUDGET=512 bash scripts/check_memory_architecture.sh exits 0 where 0092 says 1 (the preamble is far under 512 now); MEMORY_POINTER_HIGH_WATER=278 exits 0 where 0094 says 1 (the file is under 278); MEMORY_POINTER_FIELD_FORBIDDEN=LIVE-DOCUMENT exits 0 and names 0 fields where 0094 says 1 and 2 (the string left MEMORY.md when next_action changed); and 0094's six-digest recipe, sed 1,2d over the bootstrap pointers, yields TWO digests, because .cursorrules and .windsurfrules carry no title line and the recipe empties them — while MEMORY-ARCH itself reports all six bodies byte-identical, so the TREE is fine and the RECIPE is not. THE COROLLARY 0114 NEEDS, and the leaf must record it there additively: a demonstration value chosen relative to a live quantity IS A PIN IN DISGUISE, so the repair is to DERIVE it at run time rather than to write a fresher constant — a fresher constant fails again on the same schedule. THE FOUR LEGS ARE ALSO THE ANSWER TO WHY THIS IS WORSE THAN A STALE FIGURE: the command exits 0 while the annotation says 1, so a reader who trusts the annotation concludes the CHECK is broken, and a reader who does not read exit codes believes a demonstration happened.`
  Verification: `TWO REPAIRED, THE CLASS IS EMPTY, AND A SECOND CLASS WAS FOUND WHILE REPAIRING THEM. ALL FOUR LEGS WERE MEASURED BROKEN BEFORE ANY EDIT, not suspected: MEMORY_POINTER_PREAMBLE_BUDGET=512 exits 0 where 0092 says 1; MEMORY_POINTER_HIGH_WATER=278 exits 0 where 0094 says 1; MEMORY_POINTER_FIELD_FORBIDDEN=LIVE-DOCUMENT exits 0 naming 0 fields where 0094 says 1 and 2; and 0094's sed 1,2d six-digest recipe returns TWO digests because .cursorrules and .windsurfrules carry no title line and it EMPTIES them. THE FOURTH IS THE ONE TO NOTICE: MEMORY-ARCH itself reports all six bodies byte-identical and PASSES, so the tree was right and the RECIPE was wrong — a re-derivation that disagrees with a green gate is the shape a reader is least likely to suspect. THE COROLLARY, recorded additively at 0114: a demonstration value chosen relative to a live quantity is A PIN IN DISGUISE. 278 is not a constant, it is one byte under the file size on the day it was written, and it fails WORSE than an ordinary pin because the leg stops firing SILENTLY. So the repair is NOT a fresher constant, which would fail on the same schedule: all four values are now DERIVED at run time — one byte under the measured size, the preamble read out of the check's own line, the work-unit id read out of MEMORY.md, and the check's own pointer_body extractor instead of a hand-rolled sed. RE-RUN VERBATIM FROM THE FILE: both fields exit 0 and print highwater-leg-exit=1, forbidden-leg-exit=1, budget-leg-exit=1, and a final 1 for one distinct bootstrap body. AND THE SECOND CLASS, found because writing the derived legs required deciding where to put them: a reverify is ONE LINE, so a # runs to end of line and EVERY COMMAND AFTER THE FIRST COMMENT IS INERT WHEN THE FIELD IS PASTED. Demonstrated on a constructed line, then measured over the corpus: 53 of 158 fields carry an explicit Then <command> inside their comment region. Both repaired fields put every leg BEFORE the comment. Registered as .6, not repaired here. THE CLASS 0114 OPENED IS NOW EMPTY: PINNED_MOVING 11 to 9 to 2 to 0, and the census VERIFIED table is empty because every card it named has left the class. Checks: check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; expectation census --self-test 9/9; paste-fidelity and residue probe green. Docs only; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.5c — a demonstration value pinned to something alive`

- ID: `REVERIFY-EXECUTABILITY.6`
  Status: `active`
  Goal: `A reverify: is ONE LINE, so every command after its first # is inert when the field is pasted — STRICT 65 of 159, LOOSE 77 (corrected at .6a; .7 published 49/72 and .5c 53/77).`
  Children: `.6a` (classify the STRICT/LOOSE difference, and repair the predicates that turned out to be reading a word list), `.6b` (empty WHOLE_COMMAND_INERT — a different repair in kind), `.6c` (repair the STRICT worklist; SPLIT at `.6c1` into `.6c1`/`.6c2`/`.6c3`/`.6c4`/`.6c5` — 67 fields, each needing a reading, a rewrite and a re-run, is not one slice)

- ID: `REVERIFY-EXECUTABILITY.6a`
  Status: `done`
  Goal: `Classify the STRICT/LOOSE difference before repairing anything against it — and both predicates turned out to be reading a word list.`
  Acceptance: `.6's first job, and it split on it for the reason .5 split on .5a: reading the fires falsified the premise the worklist would have been built from. The leaf must READ every fire rather than repair from a list; state the overlap with .4 and answer the instrument question BEFORE any repair; correct whatever moves ADDITIVELY (0056) rather than absorbing it; and pin every widening on a CONSTRUCTED fixture, never on the live cards it exonerates — the failure .1 had to repair in the sibling probe and .5a in this one.`
  Verification: `BOTH PUBLISHED PREDICATES WERE WRONG, IN BOTH DIRECTIONS, AND THE HEADER'S ACCOUNT OF THEIR GAP WAS THE THING BEING FALSIFIED. The census said STRICT is a leg meant to RUN and the LOOSE surplus is a command NAMED IN PROSE. Dumping all 72 fires with their command AND comment regions — not repairing from the list — showed neither holds. ONE: STRICT requires the command to sit IMMEDIATELY after the continuation word, and this corpus does not write that way; it writes Then prove it is the REAL gate and not a re-implementation of it: python3 scripts/control_task_collection_seal_probe.py. 20 fields, every one an unambiguous leg, dropped by the adjacency requirement alone. TWO, AND THIS IS THE FINDING THAT MATTERS: the CMD alternation has no grep, no perl, no sed, no rustup, no bare scripts/ and no ./target/, so FOUR fields carrying an explicit then: <command> were reached by NEITHER predicate — 0047, 0109, knob-name-suffix-enrolls-a-preset, cli-flag-audit-must-be-command-scoped — which means the published LOOSE 72 was NOT AN UPPER BOUND, and a number published as any command token at all was silently conditioned on someone having remembered the command name. THREE: it fires on ENGLISH, because for and git are in the alternation — written unconditionally FOR every non-projected CaseMux, read from GIT (retired at 0053). THE RULE, RECORDED AT 0115: a predicate over prose keys on a REFERENT THE TREE RESOLVES, never on a vocabulary. reverify_field.invocation_subjects() replaces is this word a command with does this token name something git ls-files returns, admitting a slash-bearing tracked path (including the <rev>:<path> half of a git show) or a ./ invocation. THIS IS 0114 AMENDMENT .5c ONE LEVEL UP — a pinned SET rather than a pinned value, failing the same way and just as silently, and a longer alternation is the fresher constant that fails again on the same schedule. THREE ALTERNATIVES MEASURED AND REJECTED RATHER THAN ARGUED: deriving the vocabulary from the corpus own command regions is WORSE than the pin (174 first-words including the, for, check, active, logic, assign, because the regions embed Python and SystemVerilog); dropping the slash requirement admits every root-level tracked filename and re-imports the vocabulary problem, measured on Then read LIVE_DOCUMENT_SIZE_CONTAINMENT.md lines 204-213, an instruction to READ a file; and adding and to the markers admits exactly the four fields whose comment names a command only as a STATEMENT or cites one as provenance. THE POPULATION, BY THE REPAIRED TRACKED PRODUCER: STRICT 49 to 65, LOOSE 72 to 77 of 159 fields with 94 comment regions, 73 reachable by the alternation and 4 only by the referent leg. THE FLOOR IS WHAT MAKES THIS A MECHANISM AND NOT ADVICE: collect() EXITS 2 if the referent leg ever recovers zero fields the alternation missed, so a repair that goes inert fails loudly instead of reverting to a word list; row S10 STARVES the tracked set and requires the leg to go SILENT, then fire again once restored, which is what makes it reads the tree an experiment; row S7 carries the motivating defect on a constructed line. A THIRD BUCKET FOUND WHILE BUILDING THE SECOND, and it is the maximal case of the same defect: WHOLE_COMMAND_INERT, a field whose command region opens a heredoc a ONE-LINE field can never terminate. TWO exist, and the pair is the sharper half — 0069 at least errors (exit 2, syntax error), while paragraph-split-can-cut-a-sentence-in-half EXITS 0 AND PRINTS NOTHING where it claims to print breaks inside a sentence: N (508 chars, 11 literal backslash-n, not one a newline). Demonstrated with bash before being counted, and floored at row S11. THE GAP .6 EXISTS TO CLASSIFY IS 11 AND IS NOW READ: six pure prose or provenance citations (0049, 0051, 0092, 0094, 0099, gate-frequency), two naming a control as a STATEMENT, and — the honest limit, stated not repaired — TWO REAL LEGS THE REFERENT LEG STRUCTURALLY CANNOT SEE, because git show 614ad7e:CHANGES.md and git show 614ad7e:scripts/check_changes_entry_placement.sh name paths 0053 DELETED, so a predicate resolving against the CURRENT tree is blind to a citation into history. THE INSTRUMENT QUESTION IS ANSWERED AND WAS ALREADY HALF-ANSWERED BY .7: a third scanner exists, and it is not the 0033 shadow .6 feared, because the shared parse lives once in reverify_field.py and all three censuses import it — one mechanism, never two. THE OVERLAP WITH .4 IS DERIVED, NOT ASSERTED, by a new --overlap mode whose floor REFUSES an empty join because an empty join reports perfect disjointness and reads like a clean result: BOTH 5 — one repair, not two — 60 inert-only, 21 unpasteable-only, union 86. And .4's parse leg sees ONE of the two whole-command-inert fields; the one it misses is the one that fails silently. 0115's OWN FIELD WAS RUN VERBATIM FROM THE FILE, exit 0, every leg reaching, and its annotation is written against the RESULTING tree with its observer effect stated in advance: it adds 1 to the denominator, 0 to STRICT, and 1 to LOOSE on the English word for in what an annotation is for — the false-positive class this record documents, arriving on the record that documents it. Checks: reverify_field --self-test 19/19 (7 new referent rows), inert-leg 13/13 (7 new), paste-fidelity 6/6, expectation 9/9 with its headline PINNED_MOVING 0 and every bucket unmoved, residue probe 7/7; check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; cargo check --all-targets exit 0. Docs plus two instruments; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.6a — the census was reading a word list, not the repository`

- ID: `REVERIFY-EXECUTABILITY.6b`
  Status: `done`
  Goal: `Empty WHOLE_COMMAND_INERT — the two fields whose ENTIRE program is unreachable, which is a different repair in kind from moving a leg.`
  Acceptance: `SPLIT OUT OF THE 65-FIELD WORKLIST ON .6b'S OWN INSTRUCTION — its acceptance already said START WITH WHOLE_COMMAND_INERT, both of them, because a heredoc flattened into a one-line YAML scalar CANNOT be repaired by moving a leg before the comment: there is no leg to move, and the field needs a different shape entirely. Carving it out rather than bundling it is .5b's precedent, where a repair different in kind became its own leaf. The remaining 65 go to .6c. Each repaired field must be RE-RUN VERBATIM FROM THE FILE, the claim must be untouched (0056), and the promoted producer must be floored — a program nobody has ever executed has never had its denominator asserted.`
  Verification: `THE CLASS IS EMPTY, 2 to 0, AND EACH FIELD CARRIED A SECOND DEFECT THE FIRST ONE WAS HIDING. THE SHAPE OF THE REPAIR IS DERIVED FROM THE TREE, NOT INVENTED: this repository already has the convention — scripts/reverify_0054.sh states it outright, a proof that does not fit legibly on a YAML line becomes a script — and zero of 159 fields are multi-line, so making one multi-line would have been a novel shape with blast radius across the KM generator and every YAML consumer. Both programs are promoted to tracked producers, scripts/reverify_paragraph_split.py and scripts/reverify_0069.py, and both fields now invoke them with EVERY LEG BEFORE THE COMMENT. PARAGRAPH-SPLIT, THE WORST INSTANCE IN THE CORPUS: 508 chars, 11 literal backslash-n, an unterminated heredoc that EXITS 0 AND PRINTS NOTHING where the card says it prints breaks inside a sentence: N. AND THE PROMOTED PRODUCER CHANGED THE ANSWER, WHICH IS THE FINDING: run as written it reports 56 hits, because the inline regex tested only sentence-final PUNCTUATION on the before-line where the card's own prose names FIVE alternatives — punctuation, table row, heading, fence, list marker — and it had no fence rule at all, so it accused Rust and SystemVerilog inside code blocks plus every ### Reproducing it heading. Implementing the card's actual sentence gives 0 of 2,255 breaks across 30 chapters, and the DENOMINATOR LANDS BESIDE THE CARD'S OWN 4 of 2,181, which the 56-hit version never would have — that agreement is what says the restored predicate is the one that produced the card's number. 0069, AND THE SECOND DEFECT IS THIS RECORD'S OWN RULING BREAKING ITS OWN PRODUCER: the program zipped FIVE column names against each row's cells, and 0069 IS THE RECORD THAT CUT THAT ROW FROM FIVE CELLS TO TWO. Reproduced: exit 1, KeyError: frontier. TWO INDEPENDENT DEFECTS, EACH HIDING THE OTHER — the heredoc meant nobody could reach the KeyError, and the KeyError meant fixing the heredoc alone would not have produced a number. THE COLUMN NAMES ARE NOW DERIVED FROM THE TABLE'S OWN HEADER, which is 0115 applied the same day it was recorded: a two-name list would have failed SILENTLY, reporting a smaller duplicated-cell total and flattering this record's own conclusion. Its stable claim HOLDS — standard 13,172 B (67.8 pct) against section 6,252 B (32.2 pct) — where the record published 62.3/37.7 at landing, and the section SHRANK because 0069's own repair removed three cells per row. BOTH FIELDS RE-RUN VERBATIM FROM THE FILE, exit 0, every leg reaching. MEASURED BY THE TRACKED PRODUCERS BEFORE AND AFTER: WHOLE_COMMAND_INERT 2 to 0; paste-fidelity 26 to 25, since 0069 leaves the PARSE bucket; comment regions 94 to 95 and LOOSE 77 to 78, because 0069 previously had NO comment region at all — its # sat after a literal backslash-n, which is not a word start — and STRICT is UNCHANGED at 65, because neither new annotation carries an inert leg. BOTH NEW ANNOTATIONS DO FIRE LOOSE, on the token python3 inside prose describing the old inline form, and that is the documented false-positive class arriving on the repair itself rather than a regression. THE CONTAINMENT CEILING FIRED ON OUR OWN ANNOTATION and was obeyed rather than raised: the paragraph-split field measured 2,057 B against knowledge-cards' 2,048 B per-part max_line_bytes, and was trimmed to 1,998 B with the fields re-run afterwards. FLOORS ON BOTH PROMOTED PRODUCERS, because a program nobody has executed has never had its denominator asserted: paragraph-split FLOORS on zero breaks scanned and its S7 proves the fence rule is load-bearing by requiring a fenced pair to fire without it; 0069 floors three ways and its S6 FALSIFIES the stable claim on a constructed oversized section, so HOLDS is a measurement rather than a constant. Self-tests 9/9 and 6/6. SIDE EFFECT OWNED: both producers are per-record and therefore new orphans in INSTRUMENT-CATALOGUE-MEMBERSHIP's census, 15 to 17 — the class .1 of that tree will classify, disclosed rather than left to be rediscovered. Checks: check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; frontier_integrity.py and index_frontier_agreement.py clean; all five reverify instruments green. Docs plus two producers; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.6b — a program nobody could reach was wrong as well`

- ID: `REVERIFY-EXECUTABILITY.6c`
  Status: `active`
  Goal: `Repair the STRICT worklist — every leg moved BEFORE the single trailing comment, and every repaired field re-run.`
  Children: `.6c1` (read every fire, rule it, and make the re-run mechanical), `.6c2` (the 13 docs/knowledge fields), `.6c3` (decisions 0035-0068), `.6c4` (decisions 0070-0090), `.6c5` (decisions 0093-0114)

- ID: `REVERIFY-EXECUTABILITY.6c1`
  Status: `done`
  Goal: `Read all 67 fires before repairing against them, and make the re-run .6c's acceptance demands MECHANICAL rather than a 67-fold hand-paste.`
  Acceptance: `THE READ-FIRST SPLIT IS THIS TREE'S OWN PRECEDENT, TWICE OVER: .5a and .6a each carved a leaf out of its parent because DUMPING THE FIRES falsified the premise the worklist would have been built from — .5a found two of eleven flagged records already conforming, .6a found both predicates wrong in both directions. A third worklist built from a list rather than from a reading would be the same mistake a third time. THE INSTRUMENT LEG IS NOT OPTIONAL AND NOT A CONVENIENCE: .4's finding is that these fields are not reliably pasteable, so a hand transcription cannot distinguish THE FIELD IS BROKEN from I COPIED IT WRONG, and this tree has already recorded four hand-counted numbers wrong (.7's two column indices, .6a's marker set, .5c's pre-repair figure). It must import scripts/reverify_field.py rather than re-implement it (one mechanism, never two); reproduce the READER's transformation — strip_outer_quotes and nothing else — so .1's escaped-wrapper defect still breaks under it; PROVE IT SEES WHAT THE SHELL SEES, which is the row that stops it reporting the class already repaired; separate a hang from a pass; and REFUSE A BARE INVOCATION, because with no card named there is exactly one thing a corpus-wide run could mean and that is .3's reserved question. THE BASELINE IS TAKEN BEFORE ANY FIELD IS EDITED: .6b's finding is that a second defect hides under the first, and an unmeasured before-state cannot attribute one.`
  Verification: `THE RE-RUN LEG IS MECHANICAL NOW, AND EXECUTING THE WORKLIST FOUND SEVEN FIELDS THAT NEVER RUN AT ALL. scripts/reverify_run.py extracts a card's reverify: through strip_outer_quotes -- the ONE transformation this repository's consumers perform, IMPORTED from reverify_field.py rather than re-implemented -- and runs it under bash. --self-test 12/12. THE LOAD-BEARING ROW IS S3: a leg written after the comment cannot RESCUE a failing field and cannot BREAK a passing one, so the instrument sees exactly what the shell sees. An instrument that helpfully split the field at the hash and ran both halves would have reported this entire class ALREADY REPAIRED, which is the one way this leaf could have been silently useless. S4b reproduces .1's escaped wrapper at the shape that actually breaks -- a SPACE inside the wrapped command -- and asserts in the same row that the space-free case still SUCCEEDS, because a probe tested only on the latter reports the class repaired too. S5 separates a hang from a pass. S6 REFUSES a bare invocation: with no card named there is exactly one thing a corpus-wide execution could mean, and that is .3's reserved question, which reverify_paste_fidelity_census.py's own header says must not become a gate before .3 rules. THE BASELINE, ONE RUN OVER ONE TREE AT THE MOMENT OF WRITING: 67 fields, 60 exit 0, 7 DO NOT. ATTRIBUTED BEFORE IT WAS PUBLISHED, AND THAT MATTERED: the first sweep read THIRTEEN failures, and SIX of them were this slice's own half-edited tree rather than any field -- 0100 and 0101 run check_enumeration_parity.sh against a TASK_TREE_INDEX.md not yet regenerated for the five new nodes, 0070/0110/0112 run control_memory_sections.sh against a docs/TASK_TREE.md row still naming the old frontier, and 0096 runs frontier_integrity.py --self-test whose S0 asserts the LIVE repository clean before any fixture is read. All six are green in a detached-HEAD worktree and green again once the index and the row were fixed. THAT IS THIS TREE'S OWN CLASS FOR THE FIFTH TIME -- .0 measured an interval open at HEAD, .5c published before its own repairs landed, .7 published from a heredoc with no producer, .8 took a number from a different run -- and it is the first time the fix was not GIVE IT A PRODUCER but RUN THE PRODUCER SOMEWHERE THE SLICE IS NOT. THE STATIC OVERLAP PREDICTED THE DYNAMIC DEATHS EXACTLY, ASSERTED AS A SET IDENTITY RATHER THAN EYEBALLED: the five cards that die at bash parse with exit 2 -- 0084, 0085, 0106, 0111 and an-exact-token-residue -- are SET-EQUAL to --overlap's BOTH 5. So .4's escaped-wrapper class and .6's inert-leg class meet in exactly the fields where the reader never reaches a leg because there is no command. AND TWO FIELDS FAIL THAT .4 CLASSIFIES UNFLAGGED, WHICH IS THE MEASURED PROOF OF ITS OWN STATED LOWER BOUND -- that file's header says UNFLAGGED does not mean runs, it means neither cheap leg fired, and here is what execution finds that neither leg can. ONE IS A REAL DEFECT AND IS NEW: negative-control-must-be-able-to-fail is WRAPPED IN BACKTICKS AT BOTH ENDS, so a reader's shell performs command substitution -- it runs the census, captures its output, and then tries to EXECUTE that output as a command. Exit 127, Census: command not found. Neither cheap leg can see it because the text PARSES and holds no escaped -c wrapper. Censused rather than assumed: THREE fields carry a stray backtick in their pasted text and EXACTLY ONE is wrapped at both ends; the other two, 0035 and 0046, carry theirs inside the comment region, which the shell never parses. THE OTHER IS NOT A DEFECT AT ALL AND IS RECORDED SO THE NEXT BATCH DOES NOT REPAIR IT AS ONE: 0057's field is a grep that is SUPPOSED to match nothing -- its annotation says expect NO OUTPUT -- and grep's no-match exit is 1. The claim holds; it is the SHAPE that cannot be read, and the repair belongs in the field, which .6c3 owns, never in the instrument. THE SPLIT THE MEASUREMENT FORCED, DISCLOSED NOT CLAIMED AS PROGRESS: declaring .6c1 through .6c5 moved docs/tasks/ p90 nodes-per-part 18 -> 19, so the registry's measured multiplicand and its health target were RE-DERIVED (8 x 26 + 10 x 19 = 398 lines; 398 x 65 = 25870 to the nearest KiB = 25600, so the BYTE target did not move) and both derivations gained a dated amendment per 0056 rather than being overwritten. That is the fifth consecutive instance of the upward drift -2.23 owns and the fourth caused by REGISTERING WORK, and here the registering act was a SPLIT -- the act the Splitting Rules exist to encourage. AND THE ORPHAN THIS LEAF MINTS IS DISCLOSED RATHER THAN DIVERTED, per .6c's own instruction: scripts/reverify_run.py is a new INSTRUMENT-CATALOGUE-MEMBERSHIP orphan, 17 -> 18, and that tree's .1 owns the class. Checks: reverify_run --self-test 12/12; reverify_field 19/19; inert-leg census 13/13; paste-fidelity 6/6; expectation census 9/9; frontier_integrity 0 violations over 99 trees; check_memory_architecture 0; check_doctrines.sh 12/12 PASS; check_markdown_tables clean; cargo check --all-targets clean. Docs plus one instrument; no src/ change, so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.6c1 — split the repair; seven fields never run`

- ID: `REVERIFY-EXECUTABILITY.6c2`
  Status: `done`
  Goal: `Repair the 13 docs/knowledge fields — the 11 STRICT plus the two LOOSE exceptions .6c named so they could not be lost.`
  Acceptance: `THE BATCH RULE IN THIS TREE'S DECISIONS GOVERNS, and is named rather than copied. THIS BATCH ADDS THE TWO EXCEPTIONS: practice-survives-as-a-by-product-not-by-a-gate and test-seam-bypassing-the-extraction-under-test are LOOSE-not-STRICT, carry real legs whose subjects 0053 DELETED FROM THE TREE, and are therefore reachable by no tree-resolving predicate — only this list reaches them, which is why .6c wrote their names down.`
  Verification: `ALL 13 REPAIRED AND RE-RUN VERBATIM FROM THE FILE, IN ONE RUN OVER ONE TREE AT THE MOMENT OF WRITING: scripts/reverify_run.py reads all 13 fields out of their cards and reports 13 of 13 exit 0, every leg carrying its own echo <name>-exit=$? so a reader sees per-leg status that a semicolon would otherwise swallow. FIVE OF THE THIRTEEN CARRIED A SECOND DEFECT THE UNREACHABILITY WAS HIDING, which is .6b's class at batch scale, and TWO OF THE FIVE WERE SILENT SUCCESSES rather than failures. ONE, negative-control-must-be-able-to-fail: the field was WRAPPED IN BACKTICKS at both ends, so a reader's shell performed command substitution -- it ran the census, captured the output and tried to EXECUTE it. Exit 127, Census: command not found. The only such field in 159, and invisible to both of .4's cheap legs because the text PARSES and holds no escaped -c wrapper. TWO, AND IT IS THE ONE WORTH READING: RUNNING THAT FIELD'S LEG 2 FOR THE FIRST TIME FOUND A RED CONTROL. scripts/control_task_index.py row M1 requires every rollover link to resolve in BOTH directions, and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5 has written its - Continues: field as a MARKDOWN LINK since 421d101, which neither scripts/gen_task_index.py nor scripts/check_enumeration_parity.sh could read. WHY NO GATE SAW IT IS THE FINDING: ENUMERATION-PARITY reads its two sides with TWO INDEPENDENT IMPLEMENTATIONS -- that regex and that sed -- so it is a real cross-check and not a self-comparison; both carried the SAME NARROW PATTERN, so the member neither can read is absent from both sides and they AGREE. Two independent readers of one wrong predicate agree exactly as loudly as two correct ones. Both widened, 0033 deciding the direction because the tree file is authoritative and the index is the derived shadow; control_task_index 26 rows 0 failed, parity green. AND A FALSE CLAIM IN BOTH FILES' OWN COMMENTS WAS CORRECTED: each said a one-directional link FAILS the commit, and it does not. THREE, practice-survives-as-a-by-product-not-by-a-gate: leg 1's awk regex carried DOUBLED backslashes -- correct only under a YAML unescape nothing here performs -- so awk matched nothing and the leg EXITED 0 PRINTING NOTHING where the card says it prints the 12 checklist items the denominator derives from. It prints 12 now. FOUR, a-clean-residual-only-covers-its-own-universe: leg 1 selected with tail -3, which was right when written and is not now -- the producer grew a trailing block, so it read PAST the summary and exited 0 showing something else entirely -- and its leg 2 held a PLACEHOLDER, the commit before this card, so it was never a leg at all. Resolved to f91fcf9^; the two extractors now print side by side, 881 = 879 + 2 residual 0 against the pre-repair 879 *.md residual 0, which is the card's whole point: a clean zero over a universe that cannot contain the two extension-less bootstrap pointers. FIVE, an-exact-token-residue-cannot-see-its-own-prefix: .1's escaped python3 -c wrapper, exit 2, so the claim had never been re-derivable from the field. PROMOTED to scripts/reverify_exact_token_residue.py on .6b's rule, because the program needs nested quoting a one-line double-quoted scalar cannot carry; --self-test 5/5 pins the MECHANISM on constructed input (0072), since the live tokens move with every edit to CODEBASE_ANALYSIS.md. AND A SENTENCE THIS LEAF WROTE WAS WRONG, AND RE-RUNNING THE FIELD IS WHAT CAUGHT IT -- which is the entire reason .6c requires the run rather than the reasoning. a-delegated-bound's new annotation first said the --with-tree count cannot grow while the plain one can. MEASURED on scripts/, which has a real deletion where docs/tasks/ has none: --with-tree RE-ADDS paths removed since T, so both counts move together and only a DIFFERENCE between them is a finding. Corrected before the commit. POPULATION, RE-DERIVED AT THE MOMENT OF WRITING: STRICT 65 to 59, LOOSE 78 to 74, and --overlap BOTH 5 to 4 -- an-exact-token-residue leaves BOTH sets in one repair, which is exactly what the leaf ordering exists to say once. THE RESIDUE IS ACCOUNTED FOR RATHER THAN LEFT AS A NUMBER: 8 of 13 clear and 5 STILL FIRE, and READING EVERY ONE shows all five are PROSE and not a leg -- it now passes, edit and then run, an unconditional next command, the quote is now matched, and then tried to EXECUTE. The referent leg pairs a continuation marker with the FIRST TRACKED PATH ANYWHERE AFTER IT, with no distance bound, which is the residue of .6a's trade of a pinned vocabulary for a tree-resolved referent (0115). ONE of the five is DELIBERATE: extractor-charset's reproduction MUTATES TRACKED SOURCE, which no reverify: may do, so it stays a labelled READER PROCEDURE and is not hoisted -- the batch rule's own named case -- and it gained a real second leg that runs the guard live instead. THE OBSERVER EFFECT IS SHARP HERE AND IS STATED RATHER THAN DISCOVERED LATER: the annotation explaining that a leg was MOVED names that leg's script after the word then, so documenting the repair RE-CREATES the fire. Recorded for .3 rather than fixed by rewording, which would be fitting the text to the predicate (0033: fix the shadow, never the set). THE GATE CAUGHT THIS LEAF'S OWN OVER-WRITING, which is worth recording because it is the first time containment has bound a reverify: field: three annotations crossed the knowledge-cards per-part max_line_bytes ceiling of 2048 at 2214, 2130 and 2117; trimmed to 2037, 1937 and 2030 and re-run. AND THE ORPHAN IS DISCLOSED RATHER THAN DIVERTED per .6c's instruction: scripts/reverify_exact_token_residue.py takes INSTRUMENT-CATALOGUE-MEMBERSHIP's population 18 to 19, and that tree's .1 owns the class. Checks: reverify_run --self-test 12/12; reverify_exact_token_residue --self-test 5/5; control_task_index 26/0; check_enumeration_parity clean; inert-leg census 13/13; check_doctrines.sh 12/12 PASS. Docs plus two instrument repairs and one new instrument; no src/ change, so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.6c2 — five of thirteen were wrong underneath`

- ID: `REVERIFY-EXECUTABILITY.6c3`
  Status: `pending`
  Goal: `Repair the 18 STRICT fields in docs/decisions/0035 through 0068.`
  Acceptance: `THE BATCH RULE IN THIS TREE'S DECISIONS GOVERNS. THE CUT IS DERIVED, NOT CHOSEN: the batches are the census --list order sliced at 18, and the boundary is stated as a RANGE so a record landing inside it joins its batch instead of falling between two.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.6c4`
  Status: `pending`
  Goal: `Repair the 18 STRICT fields in docs/decisions/0070 through 0090.`
  Acceptance: `THE BATCH RULE IN THIS TREE'S DECISIONS GOVERNS; the cut is .6c3's, continued.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.6c5`
  Status: `pending`
  Goal: `Repair the 18 STRICT fields in docs/decisions/0093 through 0114, and re-run the census so the population's fall is measured rather than asserted.`
  Acceptance: `THE BATCH RULE IN THIS TREE'S DECISIONS GOVERNS. THIS BATCH ADDS THE CLOSING MEASUREMENT: the census is re-run at the end and STRICT is read against the 65 this leaf inherited, with 0115's annotation already saying in advance that the population FALLS as .6c lands — so a smaller number is the repair working and not a regression. Whatever does not fall is named, with the reason, rather than left in a residue nobody owns.`
  Verification: `pending`
  Commit: `pending`

- ID: `REVERIFY-EXECUTABILITY.7`
  Status: `done`
  Goal: `Re-derive the five findings this tree published, on challenge — and correct the two that were wrong.`
  Acceptance: `The owner asked whether the five findings still stood. RE-DERIVING THEM RATHER THAN DEFENDING THEM IS THE WHOLE LEAF, and the acceptance is that every one is re-run at the moment of writing, that whatever moves is corrected ADDITIVELY, and that the root cause is fixed in the instrument rather than in the sentence.`
  Verification: `THREE OF FIVE STOOD, TWO DID NOT, AND ONE SHIPPED INSTRUMENT WAS DEFECTIVE. THE ROOT CAUSE, WHICH IS ONE BUG IN TWO PLACES: both censuses answered where does the comment begin with split on the first hash anywhere in the line. THAT IS NOT THE SHELLS RULE — a hash inside quotes, inside a sed script, or after a backslash is not a comment — and it DISAGREES WITH BASH ON 8 OF 158 FIELDS, 4 where it invents a comment region that does not exist and 4 where it puts the boundary in the wrong place. Fixed once, in a new shared primitive scripts/reverify_field.py, which all three instruments now import: one mechanism, never two. ITS --self-test VALIDATES THE MODEL AGAINST BASH ITSELF, 12/12 — each row appends a sentinel and requires the models verdict to match whether bash actually executed it, because a comment model checked only against the intuition that produced it is the self-tick 6.1 disqualifies. TWO OF THOSE ROWS WENT RED ON FIRST RUN AND BOTH WERE MY HAND-COUNTED COLUMN INDEX, off by one, while bash and the model agreed with each other — a FOURTH hand-counted number wrong in this tree today, and the reason the sentinel leg is load-bearing rather than decorative. FINDING 1 WAS WRONG TWICE OVER. Published 53 of 158 STRICT and 77 LOOSE. It came from a heredoc with NO TRACKED PRODUCER, which violates this trees own acceptance criterion outright. Re-running that same naive predicate now reads 51, because .5c repaired 0092 and 0094 in the very commit that published 53 — .0s open-interval-at-HEAD defect, repeated. Under the shells actual rule the figures are STRICT 49 and LOOSE 72, and they now come from scripts/reverify_inert_leg_census.py, --self-test 6/6, whose S1 row proves the MECHANISM with bash and whose S6 row requires a quoted hash to open NO region. The mechanism claim itself was never in doubt and is unchanged. FINDING 2 WAS AN OVER-COUNT: 30 should read 26. The WRAPPER leg searched the whole field, so four escapes sitting inside the trailing COMMENT — prose quoting a command, which the shell never parses — counted as broken wrappers: a-delegated-bound-expires, 0063, 0088, 0113. WRAPPER 5 becomes 1; BOTH 12 and PARSE 13 are unchanged, so the PARSE leg was never affected. FINDING 5s FACT WAS RIGHT AND ITS ATTRIBUTION WAS WRONG. It said the 21-versus-31 gap came from a single-line field regex AND from scoping the parse leg to escaped fields. Measured by toggling one factor at a time: the extractor contributes EXACTLY ZERO — single-line and multi-line give identical numbers on both settings — and the entire gap is the scope restriction. FINDINGS 3 AND 4 STAND, RE-DERIVED NOT RECALLED: all three env legs re-run at 512, 278 and LIVE-DOCUMENT exit 0 where the annotations say 1, with LIVE-DOCUMENT appearing 0 times in MEMORY.md, which is the stated cause; and the registry field still reads CURRENT VALUE ... 91 with index_entries 114 beside it, with no later sentence superseding it. THE EXPECTATION CENSUSS HEADLINE SURVIVED ITS OWN BUG: PINNED_MOVING is 0 before and after the fix, and the four cards whose verdict changes all move into NO_ANNOTATION, none of them ever flagged — so no repair decision rested on the defect. Its sub-buckets DID move, 62/28/61 to 60/26/65, which is the wrong-sub-tally-under-a-right-headline shape .0 recorded and this tree has now hit twice. HISTORY IS LEFT RAW per 0039 non-license 1: the landed .1, .5b and .5c records keep what they published, and the correction lives here, in 0114s third amendment, and in the ledger. What was rewritten is only what is FORWARD-LOOKING — .6s Goal and Acceptance, .4s Acceptance, and the two frontier rows — because a worklist that is wrong misdirects the next leaf. Checks: reverify_field --self-test 12/12; inert-leg 6/6; expectation 9/9; paste-fidelity 6/6; residue probe 7/7; check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean. Docs plus instruments; no src/ so the DUT is byte-identical.`
  Commit: `REVERIFY-EXECUTABILITY.7 — re-derived on challenge; two of five findings were wrong`

- ID: `REVERIFY-EXECUTABILITY.8`
  Status: `done`
  Goal: `Re-derive the eight figures this tree published on 2026-08-28, on the owner's second challenge — and correct the one that was wrong.`
  Acceptance: `The owner asked whether the findings still stood. RE-DERIVING RATHER THAN DEFENDING IS THE WHOLE LEAF, as at .7: every figure re-run at the moment of writing, whatever moves corrected ADDITIVELY (0056), the cause attributed by toggling ONE FACTOR AT A TIME rather than guessed, and the forward-looking surfaces repaired while the landed ones stay raw (0039 non-license 1).`
  Verification: `SEVEN OF EIGHT STOOD, RE-RUN NOT RECALLED. STANDS: STRICT 65; the 4 fields NEITHER published predicate reached; WHOLE_COMMAND_INERT 2 to 0; --overlap BOTH 5; 0 TOOLBOX rows naming a reverify instrument; 20 unpushed against the cadence of 300; and both HISTORICAL claims re-derived from the pre-repair blobs at 11b9c89^ rather than from memory — 0069's program de-heredoc'd still exits 1 with KeyError: frontier, and paragraph-split's predicate AS WRITTEN still reports 56 hits of 2,394 breaks. THE ONE THAT DID NOT: .6a published 20 fields dropped by the adjacency requirement alone. THAT IS NOT THE SHIPPED PREDICATE'S NUMBER — it was measured with and in the continuation marker set, which is the set 0115 REJECTS four bullets later for admitting exactly the four prose-statement fields. ATTRIBUTED BY TOGGLING ONE FACTOR, not guessed: the live corpus reads 21 with and, 16 without, and 16 is what shipped; the 21-against-20 is .6b's own two repairs landing in between, the measured-before-the-repair shape .7 corrected in .0 and .5c. THE CLASS IS THIS TREE'S OWN, FOR THE FOURTH TIME AND AT ITS SHARPEST: .0 measured an interval open at HEAD, .5c published before its own repairs landed, .7 published from a heredoc with no producer — and each time the fix was GIVE IT A PRODUCER. Here the producer was CORRECT and the number beside it came from a DIFFERENT RUN of it, which is 0071's a number taken from a surface other than the one being reported, on a fifth axis. NOTHING RESTED ON IT: --json never carried the wrong figure, recovered_by_referent being the referent-vs-LOOSE count which is the 4, so no repair decision and no worklist used the 20 and .6c's 65 is unaffected. CORRECTED ADDITIVELY: 0115 gains a dated Amendment naming the published figure, the cause, both re-derivations and what did NOT move; the census docstring now reads 16 and names the cause, because a wrong number in an instrument header misdirects the next reader. .6a's Verification field, its Verification Log row and its commit message are LEFT RAW. AND A SECOND DEFECT WAS FOUND WHILE FIXING THE FIRST, in this leaf's own subject file: .6b's edit glued the ## Changelog heading onto the END of a Commit Log table row, so it rendered as trailing cell text and not as a heading — and check_markdown_tables.sh PASSED, because the line still reads as a valid row. TABLE-RENDER-FIDELITY catches a row OUTSIDE a table and a row that OVER-SPLITS; it does not catch a HEADING ABSORBED INTO one. Repaired here; the gate blind spot is recorded as an Open Question rather than silently fixed. Checks: census --self-test 13/13; check_markdown_tables.sh clean; check_doctrines.sh 12/12 PASS.`
  Commit: `REVERIFY-EXECUTABILITY.8 — the adjacency figure came from the marker set the leaf rejected`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `REVERIFY-EXECUTABILITY.6c3` | `pending` | **Next — decisions `0035`–`0068` (18).** The cut is the census `--list` order sliced at 18, stated as a range so a record landing inside it joins its batch. `.6c2` closed: **5 of 13 carried a second defect**, two of them silent successes. |
| 2 | `REVERIFY-EXECUTABILITY.6c4` | `pending` | Decisions `0070`–`0090` (18). |
| 3 | `REVERIFY-EXECUTABILITY.6c5` | `pending` | Decisions `0093`–`0114` (18), plus the closing census re-run — the population's fall measured, and whatever does not fall named. |
| 4 | `REVERIFY-EXECUTABILITY.4` | `pending` | The pasteability class, **24 of 159** (`.6b` took `0069` out of `PARSE`; `.6c2` took `an-exact-token-residue` out by repairing it in the other set) (`.7` corrected `.1`'s 30 — four `WRAPPER` hits had their escape in a *comment*). Ordered after `.6` because their overlap is **derived**, not stated: `--overlap` now reads `BOTH 4` for a union of `79` — those four are one repair, not two. |
| 5 | `REVERIFY-EXECUTABILITY.3` | `pending` | Deliberately last — see its Acceptance. A detector fitted while known instances are unrepaired is fitted to a broken baseline, and the cheap candidate is already refuted. |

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

- `2026-08-28` (`.2`, the ruling — recorded in full at [`0114`](../decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md)):
  **General, not case-by-case, because the defect is a speech act.** `# expect X` predicts a
  future run; `# on <date> this read X` records a past one. An annotation may pin the command's
  **shape** and its **structural** claims; a measurement the repository moves is a **dated
  observation** naming the authoritative producer. `0091` is the proof that the rule is about
  form: its pinned figures are **still correct**, and it is still non-conforming.
- `2026-08-28` (`.2`): **The predicate's exclusion is worth more than its inclusion.** Requiring a
  *moving* literal — a decimal percentage, a comma-grouped integer, a byte figure — takes the
  population from **62 to 11**. The 51 it drops are `# expect 7 rows / 0 failed`: fixture row
  counts, which move only when someone edits the fixture. A census that flagged those would have
  been the cry-wolf shape [`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)
  and [`0111`](../decisions/0111-a-derivation-states-the-formula-and-a-dated-instantiation.md)
  refuse a gate on, arriving as an instrument instead.
- `2026-08-28` (`.2`): **The first draft of the disclaimer leg accused three compliant records,
  and they had said so in their own words.** `0070` (*"THE FIELD SIZES DRIFT BY CONSTRUCTION — so
  do not pin them"*), `0074` (*"DO NOT PIN THE DENOMINATORS"*) and `0063` (*"READ THE PROSE COUNT
  WITH ITS OBSERVER EFFECT"*) were flagged by a two-pattern test that could not hear them. The
  lesson is not "widen the regex": it is that a predicate over prose is tested by **reading the
  fires**, and a ratio computed before that reading is a ratio about the predicate's vocabulary.
- `2026-08-28` (`.2`): **The gate is refused for a reason that is not the ratio.** This predicate
  measures better than either prose predicate this repository has already declined. It is still
  refused because **it cannot decide its own subject**: a pinned figure is a defect only if it
  disagrees with what the command prints, and computing that means executing the corpus, which
  `DOCTRINE_ENFORCEMENT.md` §4(3)/(4) forbids. A shape-only gate would block `0091`, which is right.

- `2026-08-28` (`.5a`): **The predicate was corrected before anything was repaired against it, and
  the split is the finding.** `.5` was registered to repair eleven annotations. Dumping all eleven
  **in full** — which `.2` had not done for the seven it left `UNVERIFIED` — showed two of them
  already carrying the conforming form, in capitals. Repairing a compliant record is the busywork
  `0114` §(a) argues against; leaving the predicate wrong would have made `.5b`'s worklist wrong.
  So the correction became its own leaf, ahead of the repairs.
- `2026-08-28` (`.5a`): **Five records have now been accused by this predicate of a defect they had
  explicitly avoided** — `0063`, `0070`, `0074` (`.2`) and `0064`, `0105` (`.5a`). The rule that
  outlives it: **a ratio computed before reading the fires is a ratio about the predicate's
  vocabulary.** And the corollary that matters more: the improved number **strengthens** `0114`
  §(e)'s refusal to gate rather than weakening it — a class whose boundary has moved twice under
  inspection is not one to block commits on.

- `2026-08-28` (`.5b`): **A repair must take its verdict with it, and the floor that enforces that
  fired on this tree's own instrument.** Repairing `0090` and `0091` left the census's `VERIFIED`
  table naming two cards the predicate no longer flags, and `S7` **refused to run the census** until
  they were removed. Written into `.5a` as a hypothetical; discharged for real one commit later.
- `2026-08-28` (`.5b`): **The five unverified were verified, and the decision to run them is stated
  rather than slid past.** Each command was read first; only side-effect-free legs were run;
  `a-clean-residual`'s second leg, which writes `scripts/.baseline.py`, was **deliberately not
  run**. This is not `.3`'s boundary — `.3` asks whether a *mechanism* should execute the corpus,
  and a human running five inspected read-only commands is what `.1` and `.2` already did.
- `2026-08-28` (`.5b`): **A demonstration value is a pin in disguise, and it fails differently.**
  `0092` and `0094` were split into `.5c` on measurement rather than on volume: their env overrides
  (`MEMORY_POINTER_PREAMBLE_BUDGET=512`, `MEMORY_POINTER_HIGH_WATER=278`,
  `MEMORY_POINTER_FIELD_FORBIDDEN=LIVE-DOCUMENT`) were chosen **relative to a live quantity**, the
  quantity has moved past them, and all three legs now exit `0` where the annotation says `1`. That
  is worse than a stale figure: a reader who trusts the annotation concludes the **check** is
  broken. The repair is to **derive** the value at run time — a fresher constant fails again on the
  same schedule.
- `2026-08-28` (`.5b`): **`0093` had a STRUCTURAL claim falsified, which the census cannot see.**
  Its *"the **only** INVERTED row"* is now two rows. The predicate flags moving *literals*; a word
  like *only* is a claim about a set, and nothing measures it. Recorded because it bounds what the
  instrument can be trusted for, not because it is repairable here.

- `2026-08-28` (`.5c`): **A demonstration value chosen relative to a live quantity is a pin in
  disguise, and it fails worse than an ordinary pin.** `MEMORY_POINTER_HIGH_WATER=278` is not a
  constant; it is *"one byte under the file's size on the day I wrote this"*. All four such legs in
  `0092`/`0094` had stopped firing — the command exits `0` while the annotation says `1`, so a
  reader who trusts the annotation concludes the **check** is broken. The repair is therefore
  **derivation, not a fresher constant**; a fresher constant fails on the same schedule. Recorded
  additively at [`0114`](../decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md).
- `2026-08-28` (`.5c`): **A re-derivation that disagrees with a green gate is usually read as the
  gate being wrong, and here it was the recipe.** `0094`'s `sed '1,2d'` returned two digests where
  it claimed one, while `MEMORY-ARCH`'s own assertion reported all six bootstrap bodies
  byte-identical and passed. The tree was right. The repair reuses the check's own `pointer_body`
  extractor rather than a second hand-rolled one — one mechanism, never two.
- `2026-08-28` (`.5c`, **A FIFTH SEVERITY, FOUND WHILE DECIDING WHERE TO PUT A DERIVED LEG**): **a
  `reverify:` is one line, so every command after its first `#` is inert when the field is pasted.**
  Demonstrated before it was counted — `echo FIRST   # note. Then: echo SECOND` prints only
  `FIRST` — then measured: **53 of 158** fields carry an explicit *"Then `<command>`"* inside their
  comment region, against **77** under a looser command-token search. The gap between those two
  numbers is `.6`'s first job, because a command **named in prose** is not the same defect as a leg
  **intended to run**. Both fields repaired here put every leg **before** the comment.

- `2026-08-28` (`.7`, **ON CHALLENGE — three of five findings stood, two did not**): the owner asked
  whether the five published findings held. Re-deriving beat defending: **Finding 1** (`53`/`77`)
  was wrong twice — measured before this session's own repairs landed in the same commit (`.0`'s
  open-interval defect, repeated) **and** computed with a comment rule that is not the shell's. It
  is `STRICT 49` / `LOOSE 72`. **Finding 2** (`30`) over-counted by 4 and reads **26**. **Finding
  5**'s fact was right and its *attribution* was wrong: the extractor contributed **zero**, and the
  whole gap was the scope restriction. **Findings 3 and 4 stand**, re-derived rather than recalled.
- `2026-08-28` (`.7`): **One bug, in two instruments, because both had solved the same problem
  separately.** `split("#", 1)` is not the shell's comment rule, and it disagrees with `bash` on
  **8 of 158** fields. Fixed once in `scripts/reverify_field.py` and imported by all three
  instruments (`feedback_full_factorization`). **Its self-test validates the model against `bash`
  itself** — each row appends a sentinel and requires the model's verdict to match what `bash`
  actually executed — because a comment model checked only against the intuition that wrote it is
  `DOCTRINE_ENFORCEMENT.md` §6.1's self-tick.
- `2026-08-28` (`.7`): **Two of that self-test's rows went red on first run, and both were a
  hand-counted column index.** `bash` and the model agreed with each other; only my declared index
  was wrong. That is the **fourth** hand-counted number wrong in this tree in one day, and it is
  the reason the sentinel leg is the authority and the declared index is only a reading aid.
- `2026-08-28` (`.7`): **The headline survived its own bug, and the sub-buckets did not** —
  `PINNED_MOVING` is `0` before and after, and the four cards whose verdict moves were never
  flagged, so no repair rested on the defect; but `NO_MOVING_LITERAL`/`DATED_OR_DISCLAIMED`/
  `NO_ANNOTATION` went `62/28/61` → `60/26/65`. `.0` recorded that exact shape — *a wrong
  sub-tally under a right headline is invisible* — and this tree has now hit it twice.
- `2026-08-28` (`.7`): **A number without a tracked producer got published anyway, in the tree whose
  acceptance forbids it.** `53`/`77` came from a session heredoc. The rule this tree already had was
  not weak, it was **unenforced by anything but attention** — and attention is what fails at the end
  of a long batch. `scripts/reverify_inert_leg_census.py` now carries the figure.
- `2026-08-28` (`.6a`): **A tracked producer is necessary and is not sufficient — `.7` gave the
  figure a producer and the producer was wrong.** `49`/`72` came from a self-tested script with
  six green rows, which is exactly the shape `.7` built to stop `53`/`77` recurring. It recurred
  anyway, one level in: the *predicate* was pinned. The generalization is `0115`'s and it is the
  reason this leaf exists rather than the repair it was opened for — **a self-test proves the
  code does what its author meant; only reading the fires proves the author meant the right
  thing.** `.5a` recorded that for the expectation census; this is its second instance, and the
  producer that carried the wrong number was written *by the leaf that recorded the first*.
- `2026-08-28` (`.6a`): **The gap was not an error bar, and the honest answer to `.6`'s
  classification question is that two of the eleven are unreachable by construction.**
  `practice-survives-as-a-by-product-not-by-a-gate` and
  `test-seam-bypassing-the-extraction-under-test` carry real legs whose subjects
  [`0053`](../decisions/0053-changes-md-retirement.md) **deleted**, so a predicate resolving
  against the current tree cannot see them and no widening will fix that. They are named in
  `.6b`'s acceptance because a worklist is the only thing that can carry them.
- `2026-08-28` (`.6a`): **The instrument question `.6` asked was already half-answered, and the
  answer is not "a third scanner is a shadow".** `0033` classifies a *duplicated enumeration*,
  not a second consumer of one parser. `.7` put the shared parse in `reverify_field.py` and all
  three censuses import it, so the third scanner adds a **predicate**, not a copy — one
  mechanism, never two. This leaf extended that primitive rather than forking it, and the
  `--overlap` join lives in the census that needs it rather than in a fourth file.

- `2026-08-28` (`.6c1`): **THE `.6c` BATCH RULE — stated once, named by every batch, never
  copied into one.** `.6c` split into four repair batches plus this leaf, and its acceptance
  held rules that govern all four. A rule restated per batch is the shadow
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) classifies, so it lives
  here and each `.6cN` Acceptance points at it:
  - **No bulk rewrite.** The fix changes what a reader *executes*, so each repaired field is
    re-run **verbatim from the file** afterwards — now by `scripts/reverify_run.py`, which
    reads the field out of the card rather than out of a paste buffer.
  - **The worklist is the 65 STRICT, not the 78 LOOSE.** `.6a` read the gap and classified it;
    most of it is prose, including `.6b`'s own two repaired annotations, which fire on the word
    `python3` inside a sentence *about* the old inline form.
  - **The repair SHAPE is `.6b`'s, already landed twice:** every leg before the single trailing
    comment, joined with `;`, each followed by `echo <name>-exit=$?` so a reader sees per-leg
    status that `;` would otherwise swallow — and one comment carrying all the prose.
  - **A leg that is a READER INSTRUCTION is not moved.** Some fires are prose telling a reader
    to edit a file and then run something; hoisting those into the command region would
    manufacture a command that cannot run. Each such field is named with its reason, and the
    census keeps counting it — an over-count that is *recorded* beats a rewrite that is wrong.
  - **A proof that does not fit legibly on a YAML line becomes `scripts/reverify_<id>`**
    (`.6b`'s rule, itself derived from `scripts/reverify_0054.sh`). Each one minted is a new
    `INSTRUMENT-CATALOGUE-MEMBERSHIP` orphan; **that tree's `.1` owns the class, so disclose
    rather than divert.**
  - **The overlap with `.4` is DERIVED, never recalled:**
    `python3 scripts/reverify_inert_leg_census.py --overlap`. A field in both sets is **one**
    repair, and the leaf ordering exists to say so once.
  - **The population FALLS as these batches land**, and `0115`'s annotation says so in advance,
    so a smaller number on re-run is the repair working and not a regression.

## Open Questions

- **What watches a heading ABSORBED INTO a table row?** Nothing does. `.8` glued `## Changelog`
  onto the end of a `Commit Log` row while editing this very file, and
  `scripts/check_markdown_tables.sh` **passed** — `TABLE-RENDER-FIDELITY` asserts that no line
  *outside* a table reads as a row, and that no row *over-splits*, but a heading appended to a
  row leaves a perfectly valid row and silently deletes a section heading from the rendered
  page. It is the mirror image of the class
  [`gfm-table-ends-at-the-first-non-row-line`](../knowledge/gfm-table-ends-at-the-first-non-row-line.md)
  records. **CONTROLLED on a constructed fixture, not merely observed** (`2026-08-28`, on the
  owner's third challenge): a `## Heading` glued to the end of a final row makes the checker
  exit **0**, while the *same* file with an over-split row makes it exit **1** — so the gate is
  demonstrably live and demonstrably blind to this shape, rather than simply inert. That pair is
  what a leaf here must start from. `MARKDOWN-TABLE-CONTINUITY` is the natural owner and is
  closed; opening a leaf there is a pivot this tree may not make while it has a live frontier,
  so this is recorded rather than owned, and it is the next thing to register once `.6c` lands.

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

- **A live number restated in prose beside the declaration that holds it — a NEW instance of
  [`0111`](../decisions/0111-a-derivation-states-the-formula-and-a-dated-instantiation.md)'s class,
  found while `.2` was refreshing that very declaration.** `docs/live-doc-registry.json`'s
  `surfaces[docs/decisions].navigation.observer_effect` says, verbatim, *"CURRENT VALUE, OVERWRITTEN
  IN PLACE … : 91 since -3.4d"*, while the `index_entries` field two lines above it now reads
  **114**. `scripts/registry_derivation_census.py` cannot see it, and that is **structural rather
  than a miss**: its universe is *"every key ending `derivation` that sits in an object also
  declaring a `health_target` / `target` / `ceiling` / `multiplicand`"*, and this is
  `navigation.observer_effect` in an object declaring `index_entries`. Not repaired here — the class
  is `WORK-UNIT-ID-DOMAIN-GAP`'s (`0111`), the pivot rule forbids switching trees on a dirty tree,
  and `0111` explicitly refused a gate over this surface. Recorded so it is not rediscovered.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-28` | `.0` | `CLASS MEASURED: 0049's reverify dead from e0a71bd (2026-08-08) to 9c684b2 — 269 commits landed while it was dead (e0a71bd..9c684b2^), 20 days, ancestry-checked so "valid when written, died at the deletion" is derived rather than assumed. NOBODY MEASURES IT, VERIFIED: zero occurrences of "reverify" in scripts/claim_leg_census.py; scripts/measure_km_evidence.py measures COVERAGE and says so in its own header. CHEAP DETECTOR BUILT AND REFUTED: 208 facts, 157 with a reverify, 16 fires, 1 real (0051, executing the deleted scripts/check_diagnosis_evidence.sh); the other 15 are outputs the command creates (10), deliberately-absent paths inside the reverify's own negative control (2), and paths in prose commentary rather than in the command (2). AND IT MISSES 0049 — a bare CHANGES.md has no directory separator. REFUTATION PROMOTED RUNNABLE: scripts/reverify_path_residue_probe.py, --self-test 3/3, whose S3 row requires the blindness to reproduce. OWNERSHIP SEARCHED: CLAIM-VERIFICATION-ADOPTION done and measuring a disjoint leg; CONTROL-SURFACE-HEALTH owns controls, not cards. bash scripts/check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean.` | `registered` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.1` | `REPAIRED AND RE-RUN VERBATIM FROM THE FILE: the field, outer quotes stripped, now prints three ok: lines and exits 0, where the published text exited 127. TWO DEFECTS. ONE, the named one: leg 2 ran scripts/check_diagnosis_evidence.sh, deleted at e0a71bd with CHANGES.md (0053). TWO, unnamed by any leaf: the bash -c wrapper is escaped for a YAML unescape NO consumer here performs, so the field was never pasteable and even the live leg did not run. HOMELESSNESS ANSWERED BY DERIVATION: exactly one registered check reads the staged set at all, scripts/check_task_tree_ownership.sh, and it names MEMORY.md zero times, so 0051 decision-rule 5 holds registry-wide. NEGATIVE-CONTROLLED ON THE PUBLISHED TEXT via scripts/negative_control.sh: a second staged-set reader FIRES leg 2, a returning MEMORY.md requirement FIRES leg 3, a prose MENTION stays SILENT, each subject restored byte- and mode-identical. CLASS MEASURED BY A TRACKED PRODUCER: scripts/reverify_paste_fidelity_census.py, --self-test 6 of 6, 31 of 157 not pasteable before this commit and 30 after, published as a LOWER BOUND because UNFLAGGED means neither cheap leg fired and not that the command runs. A hand-run pass had said 21; the producer corrected it before publication. SIDE EFFECT OWNED, NOT LEFT: .0's residue probe pinned row S5 to 0051 as its UNEXPLAINED instance, so this repair turned it RED. The classifier is right and the expectation was stale, which is .2's class inside .0's control; S5 now asserts the discrimination on a constructed fixture and the probe is 7 of 7. Its UNEXPLAINED bucket goes 1 to 0. bash scripts/check_doctrines.sh 12 of 12 PASS; cargo check --all-targets and cargo test exit 0.` | `repaired` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.2` | `RULED AT 0114, MEASURED, AND 0099 REPAIRED. THE INSTANCE, RE-DERIVED WHILE WRITING: 0099's producer exits 0 and pins FIVE stale figures, not the one the leaf named — 141.8 pct / 371,793 B / TOOLBOX 83.4 pct / DOCTRINE_ENFORCEMENT 30.9 pct / 3 breaches, against 71.9 pct / 188,459 B / 32.6 / 10.7 / 2 from python3 scripts/live_doc_inventory.py --census. THE RULE IS GENERAL because the defect is a SPEECH ACT: an annotation pins SHAPE and STRUCTURE, and a moving measurement is a DATED OBSERVATION naming its producer. POINTER REPAIR ONLY (0056, 0030 precedent): 0099's prose measurement is untouched and the old figures are KEPT and re-labelled, with the second dated point beside them. The repaired field is pasteable under .1's rule and was re-run verbatim, exit 0. POPULATION FROM A TRACKED PRODUCER: scripts/reverify_expectation_census.py, --self-test 8 of 8, 11 of 158 flagged (12 of 157 before the repair, 11 of 157 after it, 11 of 158 once 0114 itself landed as a fact card carrying a reverify — disclosed rather than corrected away). THE EXCLUSION IS WHAT MAKES IT USABLE: requiring a MOVING literal takes the population from 62 to 11, dropping fixture row counts, and row S5 pins that. THE DISCLAIMER LEG WAS TOO NARROW AT FIRST AND ACCUSED THREE COMPLIANT RECORDS — 0070, 0074, 0063 — each of which disclaims in its own words; widening moved all three out, and the lesson recorded is that a ratio computed before reading the fires is a ratio about the predicate's vocabulary. FOUR VERIFIED BY RUNNING THE CARD'S OWN COMMAND, partition EMITTED from a declared table rather than tallied: 0090, 0092, 0094 STALE and 0091 CURRENT — the row that proves the class is about FORM and not FALSITY. The table names what each CARD pins and a DATED verdict, restating none of the producers' moving output, after a first draft of it went stale inside this very commit. Seven unverified and NOT asserted defective. THE VERIFIED TABLE IS FLOORED AGAINST ITS OWN STALENESS by row S7. GATE REFUSED, and not on the ratio: it measures better than 0075 and 0111, and is still refused because deciding staleness means executing the corpus, which section 4(3)/(4) forbids, and a shape-only gate would block 0091. Checks: check_doctrines.sh 12 of 12 PASS after leg D caught the registry's docs/decisions index_entries at 113 against a measured 114; check_markdown_tables.sh clean; frontier_integrity.py and index_frontier_agreement.py clean; paste-fidelity 6 of 6 and residue probe 7 of 7 still green.` | `ruled + repaired` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.5a` | `READ THE FIRES BEFORE REPAIRING AGAINST THEM. Dumping all eleven flagged annotations in full showed 0064 and 0105 already saying THE STABLE CLAIMS ARE THE RATIO AND THE ORDERING, never the last byte and THE STABLE CLAIMS ARE THE DIRECTIONS AND THE FLOORS, never the exact counts — the conforming form 0114 defines, in an idiom leg 3 had not been taught. SECOND WIDENING, FIFTH RECORD SO ACCUSED after 0063, 0070 and 0074. MEASURED BY THE TRACKED PRODUCER BEFORE AND AFTER: PINNED_MOVING 11 to 9, DATED_OR_DISCLAIMED 17 to 19 over the same 158 fields, verified partition 3/1/7 to 3/1/5 since both departures were UNVERIFIED. RECORDED ADDITIVELY, NOT ABSORBED: 0114 gains a dated Amendment naming the published figure and what did NOT change, and section (c)'s table is left as written. THE WIDENING IS PINNED ON A CONSTRUCTED FIXTURE, row S9, not on the two cards it exonerates — the failure .1 had to repair in the sibling probe. --self-test 9 of 9. Checks: check_doctrines.sh 12 of 12 PASS; check_markdown_tables.sh clean.` | `predicate corrected` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.5b` | `SEVEN REPAIRED TO 0114'S FORM — 0066, 0090, 0091, 0093, a-clean-residual, an-atomic-reduction, gate-frequency — replaced outright on the 0030 precedent, record prose untouched, published figures kept and re-labelled. THE FIVE UNVERIFIED WERE VERIFIED by running only side-effect-free legs, each read first, with a-clean-residual's scripts/.baseline.py leg deliberately NOT run and said so. All five came back STALE. POPULATION 9 to 2 by the tracked producer, --self-test 9 of 9; paste-fidelity unchanged at 30, so no field was made worse, and 0091's parse failure is PRE-EXISTING, verified against git show HEAD. THREE FINDINGS: 0091 repaired while its numbers were still CORRECT; 0093's STRUCTURAL claim the only INVERTED row falsified by a second, marginal row; and gate-frequency as the sharpest form of the class, a SLIDING WINDOW whose answer moves with every commit while its text never changes. THE S7 FLOOR FIRED ON OUR OWN TABLE and blocked the census until the two repaired cards were removed from it. Checks: check_doctrines.sh 12 of 12 PASS; check_markdown_tables.sh clean; frontier_integrity.py and index_frontier_agreement.py clean.` | `7 repaired, 2 split out` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.5c` | `FOUR LEGS MEASURED BROKEN BEFORE ANY EDIT: PREAMBLE_BUDGET=512, HIGH_WATER=278 and FIELD_FORBIDDEN=LIVE-DOCUMENT each exit 0 where the annotation says 1, and the sed 1,2d six-digest recipe returns TWO digests because it EMPTIES the two title-less pointers — while MEMORY-ARCH reports the six bodies byte-identical and PASSES, so the tree was right and the recipe was not. ALL FOUR VALUES ARE NOW DERIVED at run time rather than re-pinned: one byte under the measured size, the preamble read from the check's own line, the work-unit id read out of MEMORY.md, and the check's own pointer_body extractor. RE-RUN VERBATIM FROM THE FILE: both fields exit 0 and print budget-leg-exit=1, highwater-leg-exit=1, forbidden-leg-exit=1 and a final 1 for one distinct body. A FIFTH SEVERITY FOUND WHILE DOING IT and demonstrated before being counted: a reverify is one line, so every command after the first # is INERT when pasted — 53 of 158 fields carry one, against 77 under a looser search, and the gap is .6's to classify. THE CLASS 0114 OPENED IS EMPTY: PINNED_MOVING 11 to 9 to 2 to 0, VERIFIED table empty. Checks: check_doctrines.sh 12 of 12 PASS; check_markdown_tables.sh clean; census --self-test 9 of 9.` | `class emptied; .6 opened` (docs only; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.7` | `RE-DERIVED ON CHALLENGE. Finding 1 WRONG TWICE: 53/77 had no tracked producer, was measured before .5c's own repairs landed in the same commit (51 on the same naive predicate), and used a comment rule that is not the shell's — it is STRICT 49 / LOOSE 72 from scripts/reverify_inert_leg_census.py, --self-test 6/6. Finding 2 OVER-COUNTED: 30 should read 26; four WRAPPER hits had their escape inside the trailing COMMENT, so WRAPPER 5 becomes 1 while BOTH 12 and PARSE 13 are untouched. Finding 5 ATTRIBUTION WRONG: toggling one factor at a time, the extractor contributes ZERO and the whole 21-versus-31 gap is the scope restriction. Findings 3 and 4 STAND, re-run rather than recalled: the three env legs still exit 0 against annotations saying 1, LIVE-DOCUMENT appears 0 times in MEMORY.md, and the registry still reads CURRENT VALUE 91 beside index_entries 114. ROOT CAUSE FIXED ONCE: scripts/reverify_field.py owns the shell comment rule for all three instruments, --self-test 12/12 VALIDATED AGAINST BASH via a sentinel; two of its rows went red on first run and both were my hand-counted column index. Expectation-census headline unchanged at PINNED_MOVING 0; its sub-buckets move 62/28/61 to 60/26/65. History left raw (0039); only forward-looking worklists rewritten. Checks: 12/12 doctrines PASS, markdown tables clean, all five instruments green.` | `2 findings corrected, 1 root cause fixed` (docs + instruments; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.6a` | `BOTH PREDICATES WRONG IN BOTH DIRECTIONS, MEASURED BY READING ALL 72 FIRES. STRICT's adjacency requirement drops 20 continuations with prose between the marker and the command (Then prove it is the REAL gate ...: python3 scripts/control_...py). The CMD alternation has no grep/perl/sed/rustup/bare scripts//./target/, so 4 explicit then: <command> fields were reached by NEITHER predicate — 0047, 0109, knob-name-suffix, cli-flag-audit — which makes the published LOOSE 72 NOT an upper bound. And it fires on the ENGLISH words for and git. RULED AT 0115: a predicate over prose keys on a REFERENT THE TREE RESOLVES (git ls-files), never a vocabulary — 0114 amendment .5c one level up, at the SET. THREE ALTERNATIVES MEASURED AND REJECTED: a corpus-derived vocabulary is WORSE than the pin (174 first-words including the/for/check/logic/assign); dropping the slash admits root-level filenames and re-imports the problem; adding `and` as a marker admits exactly the four prose-statement fields. POPULATION BY THE REPAIRED PRODUCER: STRICT 49 to 65, LOOSE 72 to 77 of 159, 94 comment regions, 73 by alternation and 4 only by referent. FLOORED, NOT ADVISED: collect() exits 2 if the referent leg recovers 0, row S10 starves the tracked set and requires SILENCE then firing again, row S7 uses a constructed line. THIRD BUCKET FOUND WHILE BUILDING THE SECOND: WHOLE_COMMAND_INERT 2 — a heredoc in a one-line field; 0069 errors, paragraph-split EXITS 0 AND PRINTS NOTHING (508 chars, 11 literal backslash-n). Demonstrated with bash, floored at S11. THE GAP IS 11 AND IS READ: 6 prose/provenance, 2 statements, 2 REAL legs no tree-resolving predicate can see because 0053 deleted their subjects — stated as an honest limit. OVERLAP WITH .4 DERIVED by a new --overlap whose floor refuses an empty join: BOTH 5, union 86; .4's parse leg sees 1 of the 2 inert commands and misses the silent one. 0115's own field re-run VERBATIM, exit 0, every leg reaching, annotation written against the RESULTING tree with its observer effect stated. Checks: reverify_field 19/19, inert-leg 13/13, paste-fidelity 6/6, expectation 9/9 headline and buckets unmoved, residue probe 7/7; check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; cargo check --all-targets exit 0.` | `predicates repaired; .6 split, .6b owns the worklist` (docs + two instruments; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.6b` | `THE CLASS IS EMPTY, 2 to 0, AND BOTH FIELDS CARRIED A SECOND DEFECT THE FIRST WAS HIDING. REPAIR SHAPE DERIVED FROM THE TREE: scripts/reverify_0054.sh already states the convention — a proof that does not fit legibly on a YAML line becomes a script — and 0 of 159 fields are multi-line, so a multi-line field would have been a novel shape with blast radius. Both programs promoted to scripts/reverify_paragraph_split.py and scripts/reverify_0069.py, both fields now invoking them with every leg BEFORE the comment. PARAGRAPH-SPLIT: 508 chars, 11 literal backslash-n, an unterminated heredoc that EXITS 0 AND PRINTS NOTHING. Run as written it reports 56 hits — the inline regex tested only sentence-final PUNCTUATION where the card names FIVE alternatives, and had no fence rule, so it accused Rust and SystemVerilog inside code blocks and every ### Reproducing it heading. The card own predicate gives 0 of 2,255 across 30 chapters, and that denominator lands beside the card own 4 of 2,181, which the 56-hit version never would have. 0069: the program zipped FIVE column names and 0069 IS THE RECORD THAT CUT THE ROW TO TWO — reproduced, exit 1, KeyError frontier. Columns now DERIVED from the table own header (0115, applied the day it was recorded); a two-name list would have failed SILENTLY and flattered this record own conclusion. Its stable claim HOLDS at 67.8 pct standard against 32.2 pct section, where it published 62.3/37.7 — the section SHRANK because 0069 own repair removed three cells per row. BOTH FIELDS RE-RUN VERBATIM, exit 0. MEASURED: WHOLE_COMMAND_INERT 2 to 0; paste-fidelity 26 to 25; comment regions 94 to 95 and LOOSE 77 to 78 because 0069 previously had NO comment region (its hash sat after a literal backslash-n, not a word start); STRICT UNCHANGED at 65. Both new annotations fire LOOSE on the token python3 in prose — the documented false-positive class landing on the repair itself. THE CONTAINMENT CEILING FIRED ON OUR OWN ANNOTATION and was obeyed, not raised: 2,057 B against knowledge-cards 2,048 B per-part max_line_bytes, trimmed to 1,998 B and the fields re-run after. Self-tests 9/9 and 6/6, each floored on its denominator. SIDE EFFECT OWNED: both producers are new INSTRUMENT-CATALOGUE-MEMBERSHIP orphans, 15 to 17, disclosed rather than diverted. Checks: check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean; frontier_integrity.py and index_frontier_agreement.py clean; all five reverify instruments green.` | `class emptied; .6c owns the 65` (docs + two producers; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.8` | `SEVEN OF EIGHT STOOD, RE-RUN AT THE MOMENT OF WRITING. Stands: STRICT 65; the 4 neither predicate reached; WHOLE_COMMAND_INERT 2 to 0; --overlap BOTH 5; 0 TOOLBOX rows naming a reverify instrument; 20 unpushed against 300; and both historical claims re-derived from the pre-repair blobs at 11b9c89^ — 0069 exits 1 with KeyError: frontier, paragraph-split as written reports 56 of 2,394. THE ONE THAT DID NOT: .6a's 20 adjacency misses was measured with and in the marker set, the set 0115 REJECTS. Toggling one factor: 21 with, 16 without, and 16 shipped. Fourth instance of this tree's own class and the sharpest — the producer was correct and the number came from a different run of it (0071, fifth axis). NOTHING RESTED ON IT: --json's recovered_by_referent is the 4, not the 20. Corrected additively at 0115 and in the census docstring; .6a's landed record left raw (0039). SECOND DEFECT FOUND WHILE FIXING THE FIRST: .6b glued ## Changelog onto the end of a Commit Log row and check_markdown_tables.sh PASSED, because the line still reads as a valid row — TABLE-RENDER-FIDELITY does not catch a heading ABSORBED INTO a row. Repaired; blind spot recorded as an Open Question. Checks: census --self-test 13/13; check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean.` | `1 of 8 corrected; 1 gate blind spot found` (docs + one instrument header; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.6c1` | `SPLIT, INSTRUMENTED, AND MEASURED. .6c split into .6c1-.6c5: 67 fields, each needing a reading, a rewrite and a re-run, is not one slice, and the batch rule that governs all four repair leaves is recorded ONCE in Decisions rather than restated per batch (0033). scripts/reverify_run.py runs a NAMED card's field verbatim under bash through strip_outer_quotes, importing reverify_field.py rather than re-implementing it; --self-test 12/12, with S3 proving it sees what the SHELL sees (a leg after the comment neither rescues nor breaks) and S6 refusing a bare invocation so corpus-wide execution stays .3's question. BASELINE, ONE RUN OVER ONE TREE: 67 fields, 60 exit 0, 7 do not. THE FIRST SWEEP READ 13 AND SIX WERE THIS SLICE'S OWN HALF-EDITED TREE -- an un-regenerated TASK_TREE_INDEX.md and a stale docs/TASK_TREE.md row -- all six green in a detached-HEAD worktree and green again once fixed; attribution before publication, the tree's own class for the fifth time. The 5 exit-2 deaths are SET-EQUAL to --overlap BOTH 5, asserted not eyeballed. TWO failures are UNFLAGGED by .4's cheap legs: negative-control-must-be-able-to-fail is wrapped in BACKTICKS at both ends so a reader's shell executes the census's OUTPUT (exit 127, 3 backtick fields corpus-wide, exactly 1 wrapped), and 0057 is a grep whose success IS exit 1 and is NOT a defect. Registering five nodes moved docs/tasks/ p90 18 -> 19, so the measured multiplicand and health target were re-derived with dated amendments per 0056. Checks: reverify_run 12/12; reverify_field 19/19; inert-leg 13/13; paste-fidelity 6/6; expectation 9/9; frontier_integrity 0 violations; check_memory_architecture 0; check_doctrines.sh 12/12 PASS; check_markdown_tables clean; cargo check --all-targets clean.` | `60 of 67 run; 7 do not, 6 of those newly named` (docs + one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.6c2` | `ALL 13 REPAIRED AND RE-RUN IN ONE RUN: 13 of 13 exit 0, each leg echoing its own status. FIVE CARRIED A SECOND DEFECT AND TWO OF THOSE WERE SILENT SUCCESSES. negative-control was backtick-WRAPPED so a reader shell executed the census OUTPUT (127); running its leg 2 then found scripts/control_task_index.py RED on M1, because LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5 writes - Continues: as a MARKDOWN LINK and BOTH of ENUMERATION-PARITY two INDEPENDENT readers carried the same narrow pattern -- so the member neither can read is absent from both sides and they AGREE. Both widened (0033: the tree file is authoritative, the index is the shadow); 26/0 and parity green; a false claim in both files own comments corrected. practice-survives leg 1 had DOUBLED backslashes so awk matched nothing and exited 0 printing NOTHING where the card claims 12 items -- 12 now. a-clean-residual leg 1 read PAST the summary because tail -3 drifted, and its leg 2 held a PLACEHOLDER so it was never a leg; resolved to f91fcf9^. an-exact-token-residue PROMOTED to scripts/reverify_exact_token_residue.py on .6b rule, --self-test 5/5 on constructed input (0072). AND THIS LEAF OWN NEW SENTENCE WAS WRONG: the --with-tree count DOES grow, measured on scripts/ where a deletion exists, and the re-run is what caught it. STRICT 65 to 59, LOOSE 78 to 74, --overlap BOTH 5 to 4. RESIDUE ACCOUNTED FOR: 8 clear, 5 still fire and ALL FIVE ARE PROSE, read one by one -- an English now/then/next plus a tracked path later in the sentence, the referent leg having no distance bound. One is a DELIBERATE reader procedure that mutates tracked source. Containment caught this leaf own over-writing: 3 annotations crossed the 2048 B per-part ceiling and were trimmed. Checks: reverify_run 12/12; exact-token-residue 5/5; control_task_index 26/0; enumeration parity clean; inert-leg census 13/13; check_doctrines.sh 12/12 PASS.` | `13 of 13 run; 5 second defects repaired; 1 red control no gate could see` (docs + two instrument repairs + one new instrument; no `src/` ⇒ DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `REVERIFY-EXECUTABILITY.0 — register the reverify-execution class and its refuted detector` | Docs + `scripts/reverify_path_residue_probe.py`. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)). |
| `.1` | `REVERIFY-EXECUTABILITY.1 — the reverify was escaped for a parser this repo does not have` | Repairs `0051`'s `reverify:`; adds `scripts/reverify_paste_fidelity_census.py`; opens `.4`. |
| `.2` | `REVERIFY-EXECUTABILITY.2 — the annotation was not wrong, it was in the wrong tense` | Records [`0114`](../decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md); repairs `0099`'s annotation; adds `scripts/reverify_expectation_census.py`; opens `.5`. |
| `.5a` | `REVERIFY-EXECUTABILITY.5a — read the fires before repairing against them` | Widens `0114`'s leg 3, amends `0114` additively, splits `.5` into `.5a`/`.5b`. |
| `.5b` | `REVERIFY-EXECUTABILITY.5b — seven annotations re-dated, and the floor fired on our own table` | Repairs 7 cards; amends `0114` additively; opens `.5c`. |
| `.5c` | `REVERIFY-EXECUTABILITY.5c — a demonstration value pinned to something alive` | Repairs `0092`/`0094` by derivation; amends `0114` with the corollary; opens `.6`. |
| `.7` | `REVERIFY-EXECUTABILITY.7 — re-derived on challenge; two of five findings were wrong` | Adds `scripts/reverify_field.py` + `scripts/reverify_inert_leg_census.py`; rewires both censuses; corrects `.1`'s 30 and `.5c`'s 53/77. |
| `.6a` | `REVERIFY-EXECUTABILITY.6a — the census was reading a word list, not the repository` | Records [`0115`](../decisions/0115-a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary.md); adds the tree-resolved referent leg to `reverify_field.py` and the `WHOLE_COMMAND_INERT` bucket + `--overlap` to the inert-leg census; corrects `.7`'s 49/72; splits `.6` and opens `.6b`. |
| `.6b` | `REVERIFY-EXECUTABILITY.6b — a program nobody could reach was wrong as well` | Promotes both inert heredocs to `scripts/reverify_paragraph_split.py` and `scripts/reverify_0069.py`; empties `WHOLE_COMMAND_INERT`; opens `.6c`. |
| `.8` | `REVERIFY-EXECUTABILITY.8 — the adjacency figure came from the marker set the leaf rejected` | Amends [`0115`](../decisions/0115-a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary.md) additively; corrects the census docstring `20 → 16`; repairs the glued `## Changelog` heading `.6b` introduced. |
| `.6c1` | `REVERIFY-EXECUTABILITY.6c1 — split the repair; seven fields never run` | Splits `.6c` into `.6c1`-`.6c5`; adds `scripts/reverify_run.py`; re-derives the `docs/tasks/` multiplicand `18 → 19`; opens `.6c2`. |
| `.6c2` | `REVERIFY-EXECUTABILITY.6c2 — five of thirteen were wrong underneath` | Repairs the 13 `docs/knowledge/` fields; adds `scripts/reverify_exact_token_residue.py`; widens the rollover-link readers in `gen_task_index.py` and `check_enumeration_parity.sh`; opens `.6c3`. |

## Changelog

- `2026-08-28` (`.6c2`): **Thirteen fields repaired and re-run; five were wrong underneath as
  well, and two of those were exiting `0` while doing nothing.** `negative-control-must-be-able-to-fail`
  was **wrapped in backticks at both ends**, so a reader's shell ran the census and then executed
  its *output* — exit `127`, and invisible to both of `.4`'s cheap legs because the text parses.
  **Running its second leg for the first time found a red control**, and why nothing had seen it
  is the finding: `ENUMERATION-PARITY` reads its two sides with **two independent
  implementations**, and *both carried the same narrow pattern*, so the member neither can read
  is absent from both sides and they **agree**. Independence of implementation buys nothing
  against a shared premise. Both widened —
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) settling the direction, since
  the tree file is authoritative and the index is the derived shadow — and a **false sentence in
  both files' own comments** (*a one-directional link fails the commit*) corrected.
  `practice-survives-…` carried **doubled backslashes**, so `awk` matched nothing and printed
  **nothing** where the card claims 12 items. `a-clean-residual-…` read **past** its summary
  because `tail -3` had drifted, and its second leg held a **placeholder** — never a leg at all.
  `an-exact-token-residue-…` was `.1`'s escaped wrapper and is now a promoted producer.
  **And this leaf's own new sentence was wrong**: the `--with-tree` count *does* grow, measured
  on `scripts/` where a deletion exists — the **re-run** caught it, which is the whole argument
  for requiring the run rather than the reasoning. `STRICT 65 → 59`, `LOOSE 78 → 74`,
  `--overlap BOTH 5 → 4`. **The residue is read, not left as a number:** 8 clear, 5 still fire and
  all five are **prose** — an ordinary *now*/*then*/*next* plus a tracked path later in the
  sentence — with one a deliberate reader procedure that mutates tracked source. Documenting a
  moved leg **re-creates the fire**, which is recorded for `.3` rather than fixed by rewording.

- `2026-08-28` (`.6c1`): **67 fields is not one slice, and running them found seven that never
  become a command.** `.6c` is now a container over four repair batches plus this leaf, with the
  rule that governs all four written **once** in Decisions — a rule restated per batch is
  [`0033`](../decisions/0033-shadow-enumeration-classification.md)'s shadow.
  `scripts/reverify_run.py` executes a **named** card's field verbatim, through the one
  transformation this repository's consumers perform; `--self-test` **12/12**, and the row that
  earns it is `S3` — a leg after the comment neither rescues a failing field nor breaks a passing
  one, so an instrument that split on the hash would have reported the whole class already
  repaired. **Baseline: 67 fields, 60 exit 0, 7 do not.**
  **The first sweep read 13, and six of them were this slice's own half-edited tree** — an
  un-regenerated `TASK_TREE_INDEX.md` and a `docs/TASK_TREE.md` row still naming the old frontier —
  green in a detached-`HEAD` worktree and green again once fixed. That is this tree's own class for
  the **fifth** time, and the first where the fix was not *give it a producer* but **run the
  producer somewhere the slice is not**.
  **The static overlap predicted the dynamic deaths exactly:** the five fields that die at bash
  parse are **set-equal** to `--overlap`'s `BOTH 5`, asserted as an identity rather than eyeballed.
  **Two failures are `UNFLAGGED` by `.4`'s cheap legs, which is the measured proof of its own
  stated lower bound.** `negative-control-must-be-able-to-fail` is **wrapped in backticks at both
  ends**, so a reader's shell runs the census and then tries to execute its *output* — exit `127`.
  It parses and holds no escaped wrapper, so neither cheap leg can reach it; **3** fields carry a
  stray backtick corpus-wide and **exactly 1** is wrapped. `0057` is the opposite: a `grep` whose
  success *is* exit `1`, correct as a claim and unreadable as a shape — a repair for `.6c3`, never
  a special case in the instrument.
  Declaring five nodes moved `docs/tasks/` p90 **18 → 19**, so the measured multiplicand and its
  health target were re-derived, additively per `0056`. **The fifth consecutive upward drift `-2.23`
  owns, and the first caused by a SPLIT** — the act the Splitting Rules exist to encourage.

- `2026-08-28` (`.8`): **Asked a second time whether the findings stood; seven of eight did.**
  `.6a`'s *"**20** fields dropped by the adjacency requirement alone"* was measured with `and`
  in the continuation marker set — **the set `0115` rejects four bullets later**. Toggling one
  factor at a time: **21** with `and`, **16** without, and 16 is what shipped. This is the tree's
  own class for the fourth time and at its sharpest: `.0` measured an interval open at `HEAD`,
  `.5c` published before its own repairs landed, `.7` published from a heredoc with no producer
  — and each fix was *give it a producer*. **Here the producer was correct and the number came
  from a different run of it.** Nothing rested on it — `--json` never carried the figure — so
  `.6c`'s worklist of 65 is unaffected. Both historical claims were re-derived from the
  pre-repair blobs rather than recalled, and both reproduced exactly. **And a gate blind spot
  was found while repairing it:** `.6b` had glued `## Changelog` onto the end of a table row and
  `TABLE-RENDER-FIDELITY` **passed**, because the line still reads as a valid row.

- `2026-08-28` (`.6b`): **Both programs nobody could reach were also wrong.** The two
  `WHOLE_COMMAND_INERT` fields were promoted to tracked producers — the convention
  `scripts/reverify_0054.sh` already states, and the only one available, since **0 of 159**
  fields are multi-line. Neither was merely inert. `paragraph-split`'s regex implemented **one**
  of the five alternatives its own card specifies and had no fence rule, so de-inerted as
  written it accuses **56** code listings and headings; the card's actual sentence gives **0 of
  2,255**, a denominator that lands beside the card's own **2,181**. And `0069`'s program zipped
  **five** column names against a row `0069` itself had **cut to two** — `KeyError: frontier`,
  reproduced. Two independent defects per field, each hiding the other. The columns are now
  derived from the table's own header, which is [`0115`](../decisions/0115-a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary.md)
  applied the day it was recorded. `WHOLE_COMMAND_INERT` `2 → 0`; the 65 go to `.6c`.

- `2026-08-28` (`.6a`): **The census was reading a word list while claiming to read the
  repository, and `.6` split on finding it out.** Both published predicates were wrong in both
  directions. `STRICT` demanded the command sit *immediately* after the continuation word, and
  this corpus does not write that way — **20** legs dropped on adjacency alone. `LOOSE`'s
  alternation has no `grep`, no `perl`, no `rustup` and no bare `scripts/…`, so **4** explicit
  `then: <command>` fields were reached by **neither** predicate: a figure published as *"any
  command token at all"* was **not an upper bound**. And it fires on the English words `for`
  and `git`. [`0115`](../decisions/0115-a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary.md)
  records the rule — **a predicate over prose keys on a referent the tree resolves, never on a
  vocabulary** — which is `0114`'s `.5c` amendment one level up, at the **set**: an alternation
  is a pin, a longer alternation is the fresher constant, and `git ls-files` is the derivation.
  The population is **`STRICT 49 → 65`**, `LOOSE 72 → 77`. A **third bucket** surfaced while
  building the second: `WHOLE_COMMAND_INERT`, a heredoc opened in a one-line field — **2** of
  them, and `paragraph-split-can-cut-a-sentence-in-half` **exits `0` and prints nothing** where
  it claims to print a count. The `.4` overlap is now **derived**: `BOTH 5`, union `86`.

- `2026-08-28` (`.7`): **Asked whether the five findings still stood, and two did not.** Finding 1's
  `53`/`77` had no tracked producer, was measured before this session's own repairs landed in the
  same commit, and used a comment rule that is not the shell's — it is **`STRICT 49` / `LOOSE 72`**.
  Finding 2's `30` over-counted by four escapes sitting in a *comment* — it is **26**. Finding 5's
  attribution was wrong: the extractor contributed **zero**. Findings 3 and 4 stand. The root cause
  was one bug in two instruments and is now one shared primitive, whose self-test is validated
  **against `bash`** rather than against its author.

- `2026-08-28` (`.5c`): **The expectation class is empty — `11 → 9 → 2 → 0`.** The last two were a
  severity of their own: four demonstration legs whose env overrides had been chosen *relative to a
  live quantity*, all four exiting `0` while the annotation said `1`. Repaired by **derivation**
  rather than by a fresher constant. And a **fifth severity** surfaced while placing those derived
  legs: a `reverify:` is one line, so every command after its first `#` is **inert when pasted** —
  **53 of 158** fields carry one. Registered as `.6`.

- `2026-08-28` (`.5b`): **Seven annotations re-dated; the population falls 9 → 2.** The five that
  `.2` left `UNVERIFIED` were verified by running only their side-effect-free legs, and all five
  were stale. `0091` was repaired *while its numbers were still correct*; `0093` turned out to have
  a **structural** claim falsified, not merely a figure; `gate-frequency-is-not-evidence` is the
  class at its sharpest — a **sliding window**, whose answer moves with every commit while its text
  never changes. The remaining two are a **fourth severity** and go to `.5c`: their env overrides
  were chosen relative to a live quantity, so four legs now exit `0` where the annotation says `1`.

- `2026-08-28` (`.5a`): **`.5` split on its first act.** Reading the eleven flagged annotations in
  full — rather than repairing from the list — found two already conforming, in their own capitals.
  The predicate is widened, the population corrected **11 → 9** by the tracked producer, and the
  change recorded as a dated **amendment** on `0114` rather than absorbed into it. Five records
  have now been accused by this predicate of a defect they had explicitly avoided.

- `2026-08-28` (`.2`): **The second severity is ruled, and the ruling is general because the
  defect is a tense.** `0099`'s producer runs, exits `0`, and pins **five** figures the repository
  has moved past — not the one the leaf's acceptance named. Nothing is broken; the fall is the
  repair `0099` prompted, landing, which is precisely why a reader cannot tell it from a
  regression. [`0114`](../decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md)
  records the rule: an annotation pins **shape**, and a moving measurement is a **dated
  observation** naming its producer. `0099`'s annotation is repaired as a pointer, its prose
  untouched. The population is **11 of 157** by a tracked producer — **62** without the
  moving-literal exclusion — with **3 verified stale, 1 verified current** and 7 unverified. `.5`
  owns the repairs.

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
