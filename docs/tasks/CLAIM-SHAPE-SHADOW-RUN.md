# CLAIM-SHAPE-SHADOW-RUN: calibrate the claim→assertion detector against an independent adjudicator before deploying it

## Metadata

- Tree ID: `CLAIM-SHAPE-SHADOW-RUN`
- Status: `active`
- Roadmap lane: `Workflow / doctrine adoption — claim verification`
- Created: `2026-08-31`
- Last updated: `2026-08-31`
- Owner: repo-local workflow (owner-directed protocol, `2026-08-31`)

## Goal

A detector for **claims that should have been assertions** exists only as a predicate with
an unmeasured accuracy. This tree runs it in **shadow** — firing but never gating — beside
an adjudicator that does not share its priors, records both verdicts per claim, and decides
from the resulting confusion matrix whether it may be deployed.

## The owner directive this executes

**Owner-set, `2026-08-31`, in substance:** *continue publishing findings as now; the owner
triggers the re-audit; for each finding, display the tool's decision and outcome; rate the
tool's behaviour post-audit; continue until there is confidence the tool is sound, then
deploy.*

**This is a stronger method than the one this repository already used on the neighbouring
class.** [`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)
refused to gate a prose predicate on a **one-shot static** measurement — 18 existing
interval claims, 3 fires, 1 real, 2 cries. That measures a detector against a corpus it was
designed on. This measures it **prospectively**, on claims not yet written, adjudicated by
a party that did not write them.

## The finding that opened it

`POOL-INDEX-STALENESS.3` published, in a `src/` doc comment, *"what tier 2 mints can never
itself be a `Node::Constant`"*, argued from three of `intern_gate`'s four foreign-id return
paths. Every registered doctrine was green; none reads a claim in prose
(`DOCTRINE_ENFORCEMENT.md` §9). It was caught by the owner asking whether the findings held
— the **fourth** recorded instance of that pattern, and the first on a source doc comment
rather than layer-C prose. `.4` repaired it by making the program assert it.

The generalisation under test: **a claim that can be an assertion should never be a
sentence.** The detector's job is only to find the convertible ones.

## Non-Goals

- **Not automating the conversion.** Placing an assertion needs three decisions — where the
  property is decidable, what happens on violation, whether it survives `--release`. That is
  design. This repository's habit is to report a **population** and let a leaf **rule by
  reading** (`INSTRUMENT-CATALOGUE-MEMBERSHIP.1` over 15 orphans); this tree keeps it.
- **Not a doctrine, yet.** Registering a detector whose miss rate is unknown is the false
  assurance §9 warns about. Deployment is `.4`'s decision on `.3`'s matrix.
- **Not claims about measurements or history.** *"2 of 513"*, *"26 → 38"* are facts about a
  run, not properties of the program, and no assertion can hold them. They are out of scope
  and are probably the larger class — stated here so the scope is a decision, not an
  oversight.

## Acceptance Criteria

- The predicate is a **tracked, re-runnable script**, not a verdict the agent reports. A
  self-reported detector verdict is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1
  disqualifies, arriving inside the experiment built to eliminate it.
  **Corrected `2026-08-31`, owner directive, before `.1` ran:** this said *"a tracked
  script the owner can run"*. The owner does not need to run it, and requiring that
  overstated the property doing the work — **§6.1's oracle is earned by being
  re-executable, not by who executes it**, and `CLAIM_VERIFICATION.md` leg 3 asks for a
  producer anyone can run, not for a particular runner. Tracked and re-runnable is the
  requirement; who invokes it is free.
- Every round records **four** numbers, not a score: true positives, cry-wolf, **misses**,
  true negatives — plus the **denominator**, how many universal-shaped claims the round
  published at all.
- **A round with a zero denominator is recorded as `no denominator`, never as agreement.**
  The agent now carries the shape rule in memory, so its own error rate falls and an empty
  comparison would report perfect agreement — the failure already recorded as *an empty
  comparison reports identical*.
- The deployment criterion is **written before round 1** and not revised to fit the data
  (`0036` §(c), `0040` §(c)).
- The ruling states what happens to the **misses**: a detector with cry-wolf is a nuisance,
  one with misses is a false assurance, and only the second disqualifies deployment.

## Task Tree

- ID: `CLAIM-SHAPE-SHADOW-RUN`
  Status: `active`
  Goal: `The claim-shape detector is deployed, or refused, on a measured confusion matrix from live rounds rather than on a static corpus.`
  Children: `CLAIM-SHAPE-SHADOW-RUN.0`, `CLAIM-SHAPE-SHADOW-RUN.0a`, `CLAIM-SHAPE-SHADOW-RUN.1`, `CLAIM-SHAPE-SHADOW-RUN.1a`, `CLAIM-SHAPE-SHADOW-RUN.1b`, `CLAIM-SHAPE-SHADOW-RUN.2`, `CLAIM-SHAPE-SHADOW-RUN.2a`, `CLAIM-SHAPE-SHADOW-RUN.2b`, `CLAIM-SHAPE-SHADOW-RUN.2b1`, `CLAIM-SHAPE-SHADOW-RUN.2b1a`, `CLAIM-SHAPE-SHADOW-RUN.2b2`, `CLAIM-SHAPE-SHADOW-RUN.3`, `CLAIM-SHAPE-SHADOW-RUN.4`

- ID: `CLAIM-SHAPE-SHADOW-RUN.0`
  Status: `done`
  Goal: `Register the protocol so it survives a session reset, with the three floors that separate a real number from a comfortable one.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the owner directive is recorded with what the method improves on.`
  Verification: `DONE 2026-08-31. Registered on an owner directive of 2026-08-31 that arrived after the owner's challenge found a defect no registered doctrine could see -- the fourth such instance, and the first on a src/ doc comment rather than layer-C prose. THE METHOD IMPROVES ON 0075's: that record refused a prose predicate on a ONE-SHOT STATIC measurement over a corpus the predicate was designed against; this is prospective, on claims not yet written, adjudicated by a party that did not write them. THREE FLOORS ARE PART OF THE REGISTRATION RATHER THAN OF .3, because each one is a way the experiment reports success without having run: (i) the DENOMINATOR -- the agent now carries the shape rule in memory, so its own error rate falls, and a round with no universal-shaped claims would report perfect agreement over an empty comparison; (ii) the MISS CELL -- a rating collapses four outcomes into one number, and cry-wolf and misses have opposite consequences, a nuisance against a false assurance; (iii) the STOPPING RULE, written before round 1, or the deployment threshold gets fitted to whatever the data turns out to be, which is what 0036 (c) and 0040 (c) refuse. AND ONE CORRECTION TO THE DIRECTIVE AS STATED: the agent reporting what the tool would have said is a self-tick (DOCTRINE_ENFORCEMENT.md section 6.1) arriving inside the experiment built to eliminate one -- so the predicate is a TRACKED SCRIPT the owner can run, from round 1, which .1 delivers. WHAT IS NOT ESTABLISHED: the predicate's population figures so far are 73 of 12,510 src/ doc-comment lines (0.58 %) and 1 real of 7 fires over one commit's added prose lines; neither is an accuracy, both are populations, and .1 owes the producer. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.0 commit`


- ID: `CLAIM-SHAPE-SHADOW-RUN.0a`
  Status: `done`
  Goal: `Correct an acceptance criterion that demanded a RUNNER where the requirement is RE-RUNNABILITY, before .1 built to it.`
  Acceptance: `The corrected criterion says tracked and re-runnable, the reason is recorded rather than the wording quietly swapped, and no landed Verification is rewritten (0056).`
  Verification: `DONE 2026-08-31, on an owner directive during the same session. .0 wrote that the predicate must be "a tracked script the owner can run". The owner ruled they do not need to run it and can adjudicate live in-session instead, and they are right: DOCTRINE_ENFORCEMENT.md section 6.1's oracle is earned by being RE-EXECUTABLE, not by who executes it, and CLAIM_VERIFICATION.md leg 3 asks for a producer anyone can run rather than for a particular runner. WHAT SURVIVES: the self-tick argument is unchanged -- an agent reporting its own tool's verdict is still leg 1 without leg 3, and the script is still required. WHAT WAS WRONG: the strength. The criterion asked for owner labour the property does not need, and it did so inside the tree registered to catch requirements stated stronger than what is established -- which is why this is a node rather than a silent edit. Corrected additively in the acceptance, .1's acceptance and the frontier row. CHECKS RUN: scripts/frontier_integrity.py; scripts/check_doctrines.sh 13/13. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.0a commit`
- ID: `CLAIM-SHAPE-SHADOW-RUN.1`
  Status: `done`
  Goal: `Build the predicate as a tracked, re-runnable script, and write the deployment criterion before any round is scored.`
  Acceptance: `THE PREDICATE IS A SCRIPT, NOT A REPORTED VERDICT -- scripts/claim_shape_census.py, TRACKED AND RE-RUNNABLE over a commit range or the working tree, so the tool's decision is re-derivable rather than asserted. Re-runnable by ANYONE is the property, not run by the owner: section 6.1's oracle is earned by being re-executable, and an acceptance demanding a particular runner asks for work the requirement does not need. IT REPORTS TWO POPULATIONS SEPARATELY because they have different treatments: CARDINALITY over a derivable set (the only X in Y, spelled in exactly one place) is a JOIN and is gate-able -- PASS-ORDER-CLAIMS is already exactly that shape and is the only registered doctrine whose subject is a claim in prose; BEHAVIOURAL universals (never returns X, always emits exactly one Y) are not derivable from source text and are ASSERTABLE instead. A fire that is neither is a third bucket and is REPORTED, never forced into one of the two -- 0118's refusal to force a warning into five categories is the precedent. FLOORS: state the denominator (doc-comment lines scanned, prose lines scanned) beside every count, because a comfortable zero is what a mis-scoped extractor reports; and a scan finding no doc comments at all is exit 2, not a clean bill. THE DEPLOYMENT CRITERION IS WRITTEN IN THIS LEAF and names rounds, minimum claims per round, and the miss tolerance -- before any round is scored, so it cannot be fitted. DO NOT SCORE A ROUND IN THIS LEAF.`
  Verification: `DONE 2026-08-31. THE PREDICATE IS A TRACKED SCRIPT: scripts/claim_shape_census.py, re-runnable over the working tree or a commit range, deterministic, network-free, mutating nothing -- verified by running it twice and comparing the JSON byte for byte, and by git status being clean of everything but the new file. THE SCOPE RULING IS THE FIRST DELIVERABLE: a sentence carrying a declared universal marker AND a code referent, over two corpora with two denominators. FOUR EXCLUSIONS, EACH MEASURED OR REASONED rather than left to taste -- bare every and only (488 and 459 of 12,510 doc-comment lines, this register's two commonest universals, which would put cry-wolf below the instrument's resolution), ordering claims (PASS-ORDER-CLAIMS already joins them, and a second mechanism for one job is what feedback_full_factorization forbids), claims about runs or history (the tree's own Non-Goal; no assertion can hold one), and fenced code. THE TWO POPULATIONS ARE REPORTED SEPARATELY and the third bucket is reported rather than forced, with its reason named. MEASURED AT HEAD 2026-08-31: 6,014 fires from 9,165 marker-carrying sentences of 141,422, 3,151 naming no referent -- src/ 559 (163 cardinality, 310 behavioural, 86 unclassified) and *.md 5,455 (1,264, 3,683, 508). THE DOC-COMMENT DENOMINATOR REPRODUCES .0 EXACTLY at 12,510; THE NUMERATOR DOES NOT, and that is stated rather than fitted -- .0 published 73 from an ad-hoc predicate with no producer, which is precisely why it wrote that .1 owes one, and tuning this predicate until it returned 73 is the fit 0036 (c) and 0040 (c) refuse. The producer's figure supersedes it. BOTH SWEPT DEFAULTS FAVOUR THE MISS because this experiment's only disqualifier is the miss: --referent-scope defaults to block (6,014 fires against sentence-scope 1,715), and the referent shape admits single-word type names at +81 fires (+1.4 %), closing a class in which Config, Slice, Concat and Node -- four identifiers the exemplar's own sentence names -- were invisible. THE EXEMPLAR FIRES: --range cafc711 reports 29 fires over that commit's added lines and the defect POOL-INDEX-STALENESS.3 published is among them, classified behavioural, at terminals.rs line 252. THAT IS A FLOOR AND A DEMONSTRATION, NOT A ROUND -- it is retrospective, on the corpus the predicate was designed against, which is exactly the measurement 0075 refused to gate on; .2 runs the prospective rounds. FLOORS: the doc-comment floor the acceptance names (a scan finding none is exit 2, proved through the real code path at F1b, not through the test seam), the prose floor (F4), the marker floor, and a MEMBERSHIP floor pinning two exemplars at the landed revision cafc711, one per population, each required to contribute a hit OF ITS OWN CLASS -- prose_interval_census.py shipped after a count floor stayed green over three defects that nearly cancelled. THE DEPLOYMENT CRITERION IS WRITTEN IN THE DECISIONS SECTION BELOW, before any round is scored. CHECKS RUN: python3 scripts/claim_shape_census.py --self-test, 24 rows, 0 failed; the live census and the range census, both exit 0; two identical --json runs; cargo check --all-targets and cargo test green at this HEAD (808 lib + 132 + 139 + the snapshot guard, 0 failed); scripts/frontier_integrity.py; scripts/live_doc_inventory.py --authority; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.1 commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.1a`
  Status: `done`
  Goal: `Repair a floor that refused the census's own first real use, and keep the two scan modes' floors apart.`
  Acceptance: `A --range run over a commit that touches no src/ file reports a zero doc corpus with its denominator stated, rather than exiting 2; the whole-tree floors are unchanged; the range gains its own floor, which is the CONJUNCTION; and both directions are self-test rows against the real commit that produced the defect.`
  Verification: `DONE 2026-08-31, found by USING the instrument rather than by reading it. The first real invocation -- claim_shape_census.py --range 2b14f74, the .1 commit itself -- exited 2 with ZERO src/ doc-comment lines scanned, the doc-comment extractor is broken. The extractor was fine. THE FLOOR WAS CALIBRATED FOR THE WRONG SCAN: over the working tree an empty corpus can only be a broken extractor, which is what the acceptance names; over a RANGE the same zero is a fact about the commit, and in this repository a docs-only commit is the ORDINARY shape rather than a corner, because TASK-TREE-OWNERSHIP exempts pure-docs work from co-staging code. .1 shipped the prose floor guarded by rev_range is None and the doc floor not, so the asymmetry was already visible in the source and no reading caught it. THE REPAIR IS NOT JUST A GUARD: a range with no floor at all would report a comfortable zero for a wrong revision, so the range gets the floor that IS impossible for it -- both corpora empty, meaning the diff selector matched nothing -- while either corpus alone may legitimately be zero. TWO ROWS, BOTH AGAINST THE REAL COMMIT: F5 replays 2b14f74 and requires the zero doc corpus beside a populated prose corpus, and F5b neuters the diff selector and requires the conjunction floor to fire BY NAME. Self-test 24 rows -> 26, 0 failed. THE LESSON IS THE NODE: a floor is a claim about which zeros are impossible, and that set is a property of the SCAN, not of the instrument -- an instrument with two scan modes needs its floors partitioned before either mode is used, and using it is what found this one. CHECKS RUN: python3 scripts/claim_shape_census.py --self-test (26 rows, 0 failed); --range 2b14f74 now exit 0 with 7 fires; the live working-tree census unchanged at 6,014; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.1a commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.1b`
  Status: `done`
  Goal: `Correct every markdown-derived figure .1 published, and name an immutable basis instead of "at HEAD", after an owner challenge found the first number wrong at its own commit.`
  Acceptance: `The live surfaces carry the corrected figures AND a revision rather than a date; the landed Verification fields are NOT rewritten (0056); and the cause is recorded, because the fixpoint rule that catches it was quoted by this same session in another leaf on the same day.`
  Verification: `DONE 2026-08-31 ON AN OWNER CHALLENGE -- do you stand by your findings. RE-DERIVED RATHER THAN RE-ASSERTED, IN A WORKTREE AT THE PUBLISHING COMMIT. .1 published 6,014 fires. The tree at 2b14f74 -- the commit that published it -- measures 6,021. THE NUMBER WAS WRONG AT ITS OWN BASIS, not merely stale, and every markdown-derived figure moved with it: markers 9,165 -> 9,176, sentences 141,422 -> 141,566, no-referent 3,151 -> 3,155, *.md fires 5,455 -> 5,462, sentence-scope 1,715 -> 1,792 (the worst, off by 77), widening +81 -> +82. THE ONE FIGURE THAT HELD IS src/ 559 AND ITS 163/310/86 SPLIT, AND THAT IS THE PROOF OF THE MECHANISM RATHER THAN A CONSOLATION: no src/ file changed in that commit, so the doc-comment corpus could not move, while the markdown corpus grew by exactly the prose the commit was adding -- the toolbox record and the task file that carry the number. THE CAUSE IS THE FIXPOINT TOOLBOX.md SECTION 10 STATES IN ADVANCE: a measurement of a surface that the commit publishing it also changes must be taken on the RESULTING tree, edit-remeasure-rewrite until drift is 0. This session QUOTED that rule while closing LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.69 on the same day and re-took that leaf's reading after staging -- and did not do it here. Reading a rule and applying it in one leaf does not carry it to the next. A SECOND DEFECT OF THE SAME CLASS, corrected in the same pass: the record said Measured 2026-08-31 at HEAD. HEAD has moved seven commits and the live figure is now 6,073, so the sentence became false without anyone editing it. A DATE IS NOT A BASIS -- CLAIM_VERIFICATION.md section 4's command @ basis rider, and 0067 lifted from a gate to a sentence. Every corrected figure now names 2b14f74, which is immutable, so the claim cannot go stale again. WHAT IS REPAIRED AND WHAT IS NOT: the LIVE surfaces -- docs/toolbox/claim-shape-census.md and the TOOLBOX.md catalogue row -- carry the corrected basis-named figures, because a catalogue is about the present (0039 (a)). The LANDED Verification fields of .1 and .1a, their Verification Log rows and the Shadow-Run Ledger are NOT rewritten (0056): the ledger in particular QUOTES the published sentence as it stood, which is the point of a ledger, and row R1.6 therefore still shows 6,014 as the artifact then read. DEVELOPMENT_NOTES.md is append-only and takes a dated correction rather than an edit. CHECKS RUN: a git worktree at 2b14f74 with the census re-run at both referent scopes and the strict-referent variant rebound in-process for the widening delta; the live census at HEAD for the staleness figure; scripts/check_doctrines.sh 14/14; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.1b commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.2`
  Status: `in_progress`
  Goal: `Run the shadow rounds: publish as normal, record the predicate's verdict per claim, record the owner's adjudication, and keep the ledger.`
  Acceptance: `ONE ROW PER CLAIM, NOT PER ROUND: the claim, where it was published, the predicate's verdict, the adjudication, and the resulting cell. THE DENOMINATOR IS A ROW TOO -- a round publishing no universal-shaped claim is recorded as no denominator and scores nothing, which is the difference between this ledger and one that converges on a comfortable number. THE PREDICATE RUNS BEFORE THE ADJUDICATION and its output is captured verbatim, because a verdict recorded after knowing the answer is not a verdict. The ledger lives in this tree's Verification Log, one round per row, and the per-claim rows accumulate under a section this leaf declares -- it is layer-B history and is not retro-edited, so a corrected adjudication is appended per 0056 rather than rewritten. Runs until .1's criterion is met or refuted.`
  Verification: `IN PROGRESS 2026-08-31 -- the ledger is declared and rounds 1-3 are CAPTURED AND UNSCORED. This leaf spans rounds by construction and does not close in one slice. WHAT LANDED: the Shadow-Run Ledger section, 20 rows over three commits, one row per CLAIM. R1 (2b14f74, .1) 7 fires; R2 (736bc04, .1a) 4; R3 (64ec2c9, UNGATED-PRACTICE-AUDIT.13) 9. Every round clears .1's 3-fire minimum and the three together reach its 20 cumulative -- WHICH SCORES NOTHING, because .1 defines a round as one OWNER-TRIGGERED re-audit and no adjudication has happened. Adjudication and Cell are pending on every row, and this is stated so a later reader cannot mistake a met denominator for a met criterion. WHY CAPTURE BEFORE THE TRIGGER: .2's own acceptance requires the predicate to run BEFORE the adjudication, so the rows must be frozen while the answer is unknown; doing it afterwards would produce a verdict recorded with knowledge of the answer, which is not a verdict. THE PRODUCER IS NAMED WITH ITS BASIS rather than pasted: claim_shape_census.py --range <sha> at census revision 64ec2c9, both operands immutable, so every row re-derives -- a paste would be a copy of what a command still produces. TWO LIMITS DERIVED AND STATED IN ADVANCE rather than left for .3: 0 of 20 fires are in src/ (all three rounds are docs-only, so the doc-comment corpus contributed 0 lines and the half of the detector that reads source doc comments -- the surface the exemplar defect lived on -- is untested by these rounds); and 0 of 20 are unclassified, so the third bucket has no population and its emptiness is neither validation nor refutation. I DID NOT ADJUDICATE ANY ROW, and that is the design rather than an omission: the adjudicator must not share the detector's priors, and an agent scoring its own tool is the self-tick this tree exists to eliminate. CHECKS RUN: python3 scripts/claim_shape_census.py --range for each of the three commits, all exit 0; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.2 capture commit (leaf stays open across rounds)`

- ID: `CLAIM-SHAPE-SHADOW-RUN.2a`
  Status: `done`
  Goal: `Make the adjudicator a PROCESS instead of a person: convert each captured claim into an executable assertion, run them in a separate process in seeded-random order, and let the exit codes score the tool.`
  Acceptance: `OWNER DIRECTIVE, 2026-08-31, IN SUBSTANCE: each claim was made independently with no internal trigger; the assertion derived from it runs long after; the execution order can be randomized between authoring and running; use a different process. THE POINT IS THAT INDEPENDENCE IS ENGINEERED, NOT SOCIAL -- and it dissolves the caveat .2's re-audit was recorded under. DOCTRINE_ENFORCEMENT.md section 6.1 already says it: a box is EARNED by the oracle re-run, never by the tick; section 3's oracle archetype calls a re-execution the strongest proof because a fabricated claim does not reproduce. This leaf applies the tree's own thesis to the tree. WHAT IT MUST DELIVER. (1) scripts/claim_assertions.py: one executable assertion per CONVERTIBLE captured claim, each carrying the claim text as published, its site, and a body that RE-DERIVES from the repository rather than recalling a value. (2) SEEDED, NOT WALL-CLOCK order. README principle 3 requires byte-identical output for the same seed, so a wall-clock shuffle would make the run unreproducible; the seed is a flag and is recorded with the result. (3) THE ORDER-INDEPENDENCE FLOOR, which the seeding buys for free: run under two seeds and require IDENTICAL verdicts. A difference is hidden coupling between assertions and is a fault in the harness, not a finding about a claim. (4) THREE OUTCOMES per assertion -- HOLDS, FAILS, and NO-RUN -- because an assertion that could not execute must never read as either verdict, which is 0047 exit 9 in a third instrument. (5) A NON-CONVERTIBLE bucket, reported and never forced: .2 measured 2 of 19 claims not truth-apt (a design premise and a normative thesis), and forcing an assertion onto them would manufacture a verdict. IT MAY NOT: assert a remembered number -- every body re-derives, and an assertion whose expected value was typed from the claim rather than measured independently is the self-tick this tree exists to eliminate; or silently skip an assertion it cannot run. VERIFY AT THE RESULT: the harness re-run under two seeds with identical verdicts; the count of convertible against non-convertible stated; and the four claims .2 found FALSE reproduced as FAILS by the process rather than by the author.`
  Verification: `DONE 2026-08-31 ON AN OWNER DIRECTIVE, AND IT DISSOLVES .2's CAVEAT RATHER THAN WORKING AROUND IT. scripts/claim_assertions.py: 10 convertible claims as executable assertions, each in ITS OWN CHILD PROCESS, launch order seeded, verdict as the child's exit code. RESULT: 6 HOLDS, 3 FAILS, 1 WITHDRAWN, 0 NO-RUN -- and the three FAILS are the ones .2 found by hand, now reproduced BY EXECUTION rather than by the author. THE WITHDRAWN IS THE OUTCOME THE DESIGN EARNED AND I DID NOT ANTICIPATE: C06's sentence was corrected out of the live record by .1b, so the challenger reports it is no longer a standing claim rather than scoring it either way. Do your claims still hold has THREE answers, not two. FOUR PROPERTIES: bodies RE-DERIVE (expected computed, the claim's literal under test); one process per assertion with the DISTINCT-PID COUNT AS A FLOOR, so an in-process regression cannot print the same verdicts; SEEDED order, since a wall-clock shuffle would break README principle 3 while a seeded one is both reproducible and decoupled from authoring; and --order-independence re-runs under a second seed and REFUSES on disagreement, which is harness coupling and never a finding. THE NEEDLE BINDING CLOSES THE LAST COPY: each child confirms a verbatim substring of the published sentence is still at its site before evaluating, because an assertion carrying an unverified copy of its own claim can be reworded into something easier to satisfy -- 0033's shadow inside the instrument built to stop self-ticking. AND EVERY ASSERTION DECLARES ITS BASIS, because runs later is only safe if later cannot move the answer: a pinned revision cannot, HEAD is admissible only for an ONGOING property and the reason is printed. THREE DEFECTS THIS LEAF FOUND IN ITSELF, ALL BY RUNNING IT. (1) The first version ran all ten bodies IN ONE PROCESS -- the owner refused it, and a shared interpreter shares globals, cwd and every earlier side effect, so --order-independence could only catch coupling that happened to be observable where a fresh process makes it unrepresentable. (2) The child first reported id|verdict|measured|pid, and C14's measured text is a backtick-quoted false | tail -1, which CONTAINS THE DELIMITER -- the parent's field-count check turned a HOLDS into a NO-RUN. A separator that can appear in its own payload is not a separator; the child now emits JSON. (3) A needle-insertion pass put the needle before the body in each tuple while the reader still indexed the body at 4, so EVERY child died -- caught only by the no-pid floor, which without it would have printed a clean sweep. THE FLAW THAT REMAINS AND IS NOT FIXED BY ANY OF THIS, stated rather than left: process separation removes STATE coupling, not AUTHORSHIP coupling. The assertion body is still written by the agent that wrote the claim, so a misunderstood claim yields an assertion encoding the misunderstanding and passing. The choice of WHICH test decides a sentence is where the skew moves, and the mechanical output makes that residue HARDER to see. The reductions are to author the assertion AT CLAIM TIME under uncertainty, and to have a DIFFERENT author write it from the sentence alone. CHECKS RUN: python3 scripts/claim_assertions.py --order-independence exit 0, identical verdicts under two seeds, 10 distinct pids over 10 assertions; scripts/check_doctrines.sh 14/14; scripts/frontier_integrity.py. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.2a commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.2b`
  Status: `active`
  Goal: `Close the gap between what the challenger covers and what the owner's challenge actually does -- the stated goal being to REMOVE THE DIRECTOR FROM THE LOOP AND STILL GET THE SAME OUTCOME.`
  Children: `CLAIM-SHAPE-SHADOW-RUN.2b1`, `CLAIM-SHAPE-SHADOW-RUN.2b2`
  Acceptance: `OWNER DIRECTIVE, 2026-08-31, VERBATIM: "The goal is to remove me, the director, from the loop and still get the same outcome as were still in the loop." .2a built a process-separated challenger and it covers the NARROWEST of the owner's functions. CLASSIFIED FROM THIS SESSION'S OWN TRANSCRIPT, five interventions: (1) "do you stand by your findings" -- CONTENT-FREE, forcing a full re-derivation, and the only one an assertion can hold; (2) "any absolute path shall be under the repository volume" -- refuted an EXPLANATION, not a number; (3) "are you stuck?" -- caught a BEHAVIOUR, self-blocking, not a claim; (4) "I do not understand the format" -- caught a COMMUNICATION failure; (5) "you said each claim is made independently" -- caught an error in DESIGN REASONING. Four of five have no truth value any assertion can decide. THREE GAPS, IN INCREASING ORDER OF WEIGHT. (a) SELECTION: the author chose which 10 of 19 fired claims to convert and wrote each test; the owner chose nothing and asked about everything at once. A challenger examining only what its author nominated cannot catch what the author did not nominate. Remedy: every fired claim gets an assertion OR an explicit recorded refusal with its reason -- 9 of 19 currently get prose. (b) AUTHORSHIP: process separation removes STATE coupling, not AUTHORSHIP coupling. C18 is the live case -- the author chose "is a carrier outside both families a head" (FAILS) and could as honestly have chosen "does the family cover every carrier in the tree" (HOLDS): same sentence, two tests, opposite verdicts, one author. [CORRECTED AT .2b1a, 2026-08-31, ON AN OWNER CHALLENGE -- EXECUTED, AND IT IS A TRIPLE RATHER THAN A PAIR. The author test reproduces FAILS. The alternative AS LITERALLY PHRASED also FAILS: 8 heads of 9 carriers, the one non-head being scripts/commit_slice.sh, a NAMED EXEMPTION ruled at UNGATED-PRACTICE-AUDIT.4 and not reversed at .13. It HOLDS only under a THIRD phrasing that excludes named exemptions, at 8 of 8 -- and that phrasing was never stated. So the discriminator is the EXEMPTION HANDLING, not the two sentences. THE ILLUSTRATION SURVIVES AND IS STRONGER, which is the point rather than a consolation: an unstated construction choice IS the authorship coupling .2b2 exists to measure, so an example of that coupling which itself concealed one is the class demonstrating itself.] Remedy that IS available here: hand the published sentence ALONE to a fresh context with no memory of why it was written, and have that write the check. (c) THE CLASS WITH NO TRUTH VALUE: an explanation, a causal story, a design argument, a behavioural lapse. Not decidable by re-derivation, and the leaf must SAY SO rather than build something that appears to cover it. [CORRECTED 2026-08-31 BEFORE THIS NODE LANDED, on a further owner clarification, and the correction WEAKENS this leaf's own framing. OWNER, VERBATIM: "I am an independent process that has no idea of your internals and what you are doing. I'm there just to ask you questions, like 'are you sure your findings still hold?', 'do you stand by your findings?', ..., once your claims or findings have been made." THE CLASSIFICATION ABOVE OVER-WEIGHTED THE QUESTIONER. All five interventions came from a party with NO model of the agent's internals, INCLUDING the four called not-decidable: "are you stuck?" required no knowledge that the agent was stuck, and "do you stand by your findings" named nothing. What made them work is not insight, it is that a CONTENT-FREE TRIGGER, arriving AFTER the claim, forces the claiming party to actually look -- and every re-derivation this session was the agent's, not the owner's. SO THE REPLICATION TARGET IS THE TRIGGER AND THE OBLIGATION, NOT THE JUDGEMENT, and it is simpler than (a)-(c) suggested. The challenger needs three properties and no intelligence: it arrives after the fact, so nothing can be anticipated; it is content-free, so it cannot be satisfied by addressing what it points at; and it ENUMERATES THE POPULATION ITSELF rather than accepting the author's selection -- which is what claim_shape_census.py --range already does, and which closes gap (a) without the challenger knowing anything. Gap (b) narrows correspondingly: the challenger need not author the tests, only REFUSE AN UNANSWERED CLAIM, so silence stops being an option. Gap (c) stands as stated but changes role -- the challenger asks anyway and the answer is prose in the record, exactly as it was this session; it was never the owner adjudicating it.] IT MAY NOT claim coverage of (c) by any assertion mechanism. VERIFY AT THE RESULT: the fired-claim set and the converted set held at exact parity with every refusal carrying a reason; at least one assertion authored by a context given only the sentence, with its verdict compared against the author-written one; and the residue in (c) stated with its size. [SPLIT 2026-08-31, BEFORE IMPLEMENTATION, and the split is this node's honest outcome rather than a deferral (docs/TASK_TREE.md Splitting Rules). TWO REASONS, and the second is the one that decides it. (i) SIZE: closing parity means enumerating the population from the census, joining it to the answer set, and writing an answer for every fire that has none -- 7 of the 20 captured (round, claim) pairs have neither an assertion nor a recorded refusal -- which is not one signoff-quality slice beside a second, unrelated mechanism. (ii) THE AUTHORSHIP HALF NEEDS AN AUTHOR THIS NODE'S EXECUTOR CANNOT BE. Verify-at-the-result asks for an assertion authored by a context given ONLY the sentence; a session that has read the author-written body is not that context, and reading this tree to execute the leaf is what disqualifies it. That is a property of WHO RUNS IT, not of how much work is left, so it is a separate node with the requirement written into its acceptance rather than a paragraph inside this one. .2b1 takes gaps (a) and (c) and the corrected framing's three properties; .2b2 takes gap (b).]`
  Verification: `SPLIT 2026-08-31 rather than implemented, and the split is the recorded outcome. The population was re-derived first, at the moment of writing, so the split is sized on a number rather than on an impression: python3 scripts/claim_shape_census.py --range 2b14f74 | 736bc04 | 64ec2c9 reproduces 7 + 4 + 9 = 20 fires, and python3 scripts/claim_assertions.py reproduces 6 HOLDS / 3 FAILS / 1 WITHDRAWN / 0 NO-RUN over 10 convertible claims with 2 recorded non-convertible -- so 13 of the 20 captured pairs carry an answer and 7 carry none. THE WITHDRAWN IS NEW SINCE .2a AND IS NOT A REGRESSION: C06's sentence was corrected out of docs/toolbox/claim-shape-census.md by .1b, which is the fourth outcome that leaf designed for, reproduced by a later run rather than by its author. CHECKS RUN: the two producers above; cargo check --all-targets; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py; scripts/check_doctrines.sh. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.2b split commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.2b1`
  Status: `done`
  Goal: `The challenger ENUMERATES THE FIRED POPULATION ITSELF and refuses an unanswered claim, so silence stops being an option.`
  Acceptance: `THE THREE PROPERTIES .2b's correction named, and no intelligence beyond them: it arrives AFTER THE FACT (it runs over landed, immutable revisions, so nothing can be anticipated); it is CONTENT-FREE (it asks only whether a fire is answered, never what the claim says); and it ENUMERATES THE POPULATION ITSELF rather than accepting the author's selection. THE POPULATION COMES FROM THE PRODUCER, NEVER FROM A LIST: claim_shape_census.py --range <round> is re-run per declared round and its fires are taken as they come. A hand-written claim list inside the challenger would re-import the selection gap it exists to close -- a challenger examining only what its author nominated cannot catch what the author did not nominate. PARITY IS ASSERTED IN BOTH DIRECTIONS, which is the shape ENUMERATION-PARITY already holds for declared enumerations: an enumerated fire with no answer REFUSES, and an answer naming an identity the population does not contain REFUSES too, because a registry that has drifted off the population is not parity either. EVERY ANSWER IS AN ASSERTION OR A REFUSAL CARRYING ITS REASON -- the non-convertible bucket is an answer; an empty cell is not. THE IDENTITY ARITHMETIC MUST FALL OUT OF THE JOIN, not be typed: .1b2 found the 20 (round, claim) pairs and 19 distinct sentences BY HAND while re-formatting the ledger, and a number found by hand once is a number nothing re-derives. FLOORS, because a challenger that enumerated nothing reads exactly like a repository with no unanswered claims: an empty population, a population whose per-round fire counts collapse, or a duplicate identity key each abort BY NAME at exit 2, distinct from a refusal's exit 1. IT MAY NOT claim coverage of gap (c) by any assertion mechanism -- the class with no truth value is reported with its SIZE against the enumerated denominator and left as prose, which is what .2b's correction says the owner was doing all along. GAP (b) IS NOT THIS LEAF'S: it is .2b2's, and this leaf may not narrow it by asserting that a process-separated challenger covers it.`
  Verification: `DONE 2026-08-31. THE CHALLENGER NOW ENUMERATES THE POPULATION AND REFUSES SILENCE. scripts/claim_assertions.py --challenge re-runs claim_shape_census.py --range per declared round and takes the fires as they come; the answer registry is joined to it by identity key and nothing else. PARITY CLOSED IN BOTH DIRECTIONS: 20 (round, claim) pairs over 19 distinct identities, 19 answered -- 16 assertions and 3 recorded refusals -- 0 unanswered, 0 orphaned. It was 13 of 20 when the leaf opened. THE 20/19 ARITHMETIC IS NOW DERIVED, WHICH IS THE POINT AND NOT A DETAIL: .1b2 found it BY HAND while re-formatting the ledger, and it mattered because it meant .1's cumulative minimum of 20 was short by one. The single republished identity -- docs/toolbox/claim-shape-census.md:13#0 in R1 and R2 -- falls out of the join, and an identity carrying two DIFFERENT sentences across rounds is a floor, so the key cannot silently stop being one. THE KEY IS path:line#ordinal BECAUSE NOTHING WEAKER WORKS: docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:113 carries TWO fires, both marked impossible, so neither path+line nor the marker separates them. It is stored ONCE (0033) and parsed. SEVEN NEW ANSWERS: six assertions (C04 C10 C15 C17 C19 C20) and one refusal (C09). THE EXECUTED RUN AGREES WITH .2's BY-HAND RE-AUDIT ON ALL SIX -- 11 HOLDS / 4 FAILS / 1 WITHDRAWN / 0 NO-RUN over 16, and the four FAILS are C03, C16, C18, C19. AND IT DISAGREES ON THE SEVENTH, WHICH IS A FINDING ABOUT THE BY-HAND METHOD: .2 ruled claim 09 HOLDS, and it is a definition plus a normative consequence -- an assertion mechanism refuses to score it at all. A by-hand re-audit will adjudicate a sentence that has no truth value; that is the failure mode the non-convertible bucket exists for, observed. TWO DUPLICATE-VERDICT INSTANCES, EXECUTED RATHER THAN READ: DOCTRINE_ENFORCEMENT.md section 9's cheap test for any predicate over prose is find a claim published twice and check both copies get the same verdict -- the test 0075 failed. C16/C19 both FAILS and C13/C17/C20 all HOLDS, each in its own process, each re-deriving independently. NAMED FIELDS REPLACED POSITIONAL TUPLES, and that is a repair rather than a style change: .2a records a pass that inserted the needle ahead of the body while the reader still indexed the body at 4, so EVERY child died, caught only by the no-pid floor. This leaf added a sixth field -- the same pass again -- so the class is now unrepresentable. THE NEGATIVE CONTROL IS 13 ROWS AND THE HALF THAT MATTERS IS THE SILENCE: S0 establishes the unmutated tree is fully answered BEFORE any row mutates anything and refuses to report the rest if it is not. Firing rows remove an answer and require it to be NAMED, add one outside the population, and empty the answer set (a refusal on all 19, NOT a floor); S5-S8 are the floors, each discriminating exit 2 from exit 1. GAP (c) IS REPORTED WITH ITS SIZE AND COVERED BY NOTHING, as the acceptance requires: 3 of 19 enumerated claims are answered by a refusal, and the wider class -- four of the five owner interventions .2b classified -- is not measured here and is prose in the record. GAP (b) IS UNTOUCHED and is .2b2's. CHECKS RUN: --challenge exit 0; --self-test 13/13; --order-independence exit 0 with identical verdicts under two seeds and 16 distinct pids over 16 assertions; claim_shape_census.py --range for each round; cargo check --all-targets; cargo test (808 lib + 132 + 16, snapshots green) [CORRECTED AT .2b1a, 2026-08-31, ON AN OWNER CHALLENGE, AND NOT REWRITTEN (0056): this breakdown was read from a log STILL BEING WRITTEN -- a grep taken mid-run returned FOUR result lines. The completed run has SEVENTEEN over SIXTEEN targets, 1,142 passed, 0 failed: src/lib.rs 808, tests/pipeline.rs 139, tests/snapshots.rs 6. The verdict green holds and the numbers understated by 186 tests; 16 was a small target mistaken for the pipeline one]; scripts/check_doctrines.sh 14/14; scripts/live_doc_inventory.py --classify; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.2b1 commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.2b1a`
  Status: `done`
  Goal: `Correct every claim this session published that did not survive the owner's re-audit, at the sites that carry it.`
  Acceptance: `SAME SHAPE AS .1b, WHICH THIS TREE ALREADY RAN ONCE: an owner challenge -- do your findings hold -- sends the session back to the PRODUCER rather than to the argument, and every figure is re-derived at the basis the claim is about rather than at HEAD. Live surfaces carry the corrected values; LANDED Verification fields are NOT rewritten (0056) but take an appended correction; DEVELOPMENT_NOTES.md is append-only and takes a dated entry rather than an edit. EVERY CORRECTION NAMES WHAT IT WAS DERIVED FROM, because a correction with no producer is the defect again one level down.`
  Verification: `DONE 2026-08-31 ON AN OWNER CHALLENGE -- do your findings hold. TWENTY-ONE PUBLISHED CLAIMS RE-DERIVED; EIGHTEEN HELD, THREE DID NOT, AND ALL THREE ARE MEASUREMENT-DISCIPLINE DEFECTS RATHER THAN DEFECTS IN THE WORK THEY DESCRIBE. (1) THE TEST BREAKDOWN WAS READ FROM A LOG STILL BEING WRITTEN. Published: cargo test 0 (808 lib + 132 + 16, snapshots green), from a grep taken WHILE THE RUN WAS IN FLIGHT, which returned FOUR result lines. The completed run has SEVENTEEN result lines over SIXTEEN targets, 1,142 passed, 0 failed -- src/lib.rs 808, tests/pipeline.rs 139, tests/snapshots.rs 6. THE VERDICT HELD AND THE NUMBERS DID NOT: the suite really was green and the snapshot guard really is in it. What was wrong is structural -- a partial log and a finished one are the same characters until the last line lands, and nothing in the output says which one you are holding. The general repair is to read a run only after its exit code exists, which is what the ram_guard EXIT convention already exists to make unmissable. (2) TWO DENOMINATORS IN ONE ARROW. Published: parity went 13 of 20 answered -> 19 of 19. Those are different units -- 13 of 20 counts (round, claim) PAIRS, 19 of 19 counts DISTINCT identities. Correct in one unit each: 13 of 20 -> 20 of 20 pairs, or 12 of 19 -> 19 of 19 distinct. The leaf Verification named its unit every time it used a number; the SUMMARY compressed two of them into one sentence and dropped it, which is where this class lives. (3) THE C18 ILLUSTRATION IS NOT ESTABLISHED AS WRITTEN, and it is inherited from .2b and repeated by me rather than invented here. Claim: same sentence, two honest tests, opposite verdicts. EXECUTED: the author test reproduces FAILS; the alternative AS LITERALLY PHRASED also FAILS, at 8 heads of 9 carriers, the one non-head being scripts/commit_slice.sh -- a NAMED EXEMPTION. It HOLDS only under a THIRD phrasing that excludes named exemptions, at 8 of 8, and that phrasing was never stated. The pair is a TRIPLE and the discriminator is the exemption handling. THE ILLUSTRATION SURVIVES AND IS STRONGER: an unstated construction choice IS the authorship coupling .2b2 exists to measure, so an example of that coupling which itself concealed one is the class demonstrating itself. ONE MORE, REPORTED AS UNDER-SPECIFIED RATHER THAN FALSE: five sites of the false ledger-index sentence counts EDITABLE sites and is six COPIES if the generated index is counted -- the same missing-unit defect as (2), milder. AND THE THING WORTH MORE THAN A FOURTH DEFECT: MY OWN VERIFICATION PREDICATE FIRED WRONG WHILE VERIFYING. Checking that COMMIT.md step 4 mandates no date, a case-insensitive search for date returned True by matching UPDATED inside has not been updated. The claim HOLDS -- no YYYY-MM-DD pattern, no bare date token -- and the PREDICATE was wrong for a reason unrelated to it, in the act of re-derivation. That is TOOLBOX.md section 6s a nonzero exit is not the check firing, arriving one level up inside the audit itself. WHAT HELD, each re-derived at the basis it is about rather than at HEAD: the tree clean and the brief empty; the six commit subjects; 89 / 78 / 68 undated members at acceb8c and 10 / 0 at HEAD with SEAM_DATED present; two named windows; 56 sweeps over 4 files; 23 existence windows; COMMIT.md step 4 mandating no date in any position; and the pre-commit hook really invoking the driver, so 14/14 on every commit is structural rather than remembered. CHECKS RUN: cargo test re-run to COMPLETION, exit 0; python3 scripts/claim_assertions.py --challenge exit 0; --run-one C18; git worktrees at acceb8c and 40cd6d6 for the two pre-fix figures; python3 scripts/seed_window_partition.py; the alternative-C18 derivation run standalone; scripts/check_doctrines.sh; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py. NO src/ CHANGE.`
  Commit: `this CLAIM-SHAPE-SHADOW-RUN.2b1a commit`

- ID: `CLAIM-SHAPE-SHADOW-RUN.2b2`
  Status: `pending`
  Goal: `Close the AUTHORSHIP gap: author at least one assertion from the published sentence ALONE, in a context that has not read the author-written one, and compare the two verdicts.`
  Acceptance: `THE REQUIREMENT IS ABOUT WHO EXECUTES THIS LEAF, and it is stated here because nothing else can hold it. .2a's own verification records the residue: process separation removes STATE coupling, not AUTHORSHIP coupling -- the body is still written by the party that wrote the claim, so a misunderstood claim yields an assertion encoding the misunderstanding and passing, and the mechanical output makes that residue HARDER to see. C18 is the live case and it is already measured: the author chose "is a carrier outside both families a head" (FAILS) and could as honestly have chosen "does the family cover every carrier in the tree" (HOLDS) -- same sentence, two tests, opposite verdicts, one author. [CORRECTED AT .2b1a, 2026-08-31, ON AN OWNER CHALLENGE -- EXECUTED, AND IT IS A TRIPLE RATHER THAN A PAIR. The author test reproduces FAILS. The alternative AS LITERALLY PHRASED also FAILS: 8 heads of 9 carriers, the one non-head being scripts/commit_slice.sh, a NAMED EXEMPTION ruled at UNGATED-PRACTICE-AUDIT.4 and not reversed at .13. It HOLDS only under a THIRD phrasing that excludes named exemptions, at 8 of 8 -- and that phrasing was never stated. So the discriminator is the EXEMPTION HANDLING, not the two sentences. THE ILLUSTRATION SURVIVES AND IS STRONGER, which is the point rather than a consolation: an unstated construction choice IS the authorship coupling .2b2 exists to measure, so an example of that coupling which itself concealed one is the class demonstrating itself.] THE EXECUTING CONTEXT MUST NOT HAVE READ THE BODY IT IS COMPARED AGAINST. A session that has read scripts/claim_assertions.py is disqualified for every claim in it, and reading that file to execute this leaf is what disqualifies it -- so the leaf is executed by a context handed the PUBLISHED SENTENCE AND ITS SITE and nothing else: not the tree, not the registry, not the re-audit table. This is a stronger independence than a process boundary and a stronger one than a fork of the authoring context, because both of those inherit the reasoning that chose the test. VERIFY AT THE RESULT: the sentence handed over, verbatim, recorded with what was withheld; the independently authored body; both verdicts; and -- whichever way they fall -- what the DISAGREEMENT or the AGREEMENT establishes, since agreement on one claim is one observation and not a rate. IT MAY NOT be discharged by the same context writing a second body it can see the first of; that measures the author's imagination, not the coupling. [ADDED 2026-08-31 at .2b1, additively, because that leaf made the leaf below executable and left one thing unsaid: THE ORDER IS THE MECHANISM. A fresh session is a qualified authoring context only until it opens the registry, so it writes the body FIRST -- from the sentence and its site, handed to it -- and reads scripts/claim_assertions.py only afterwards, to compare. Reading the tree is not disqualifying; the tree holds no assertion body. WHICH CLAIM TO HAND OVER IS NOT FREE EITHER: C18 is the named case because its two honest tests are already recorded, so a fresh body landing on either is informative; picking a claim whose test is obvious measures nothing.]`
  Verification: `pending`
  Commit: `pending`

- ID: `CLAIM-SHAPE-SHADOW-RUN.3`
  Status: `pending`
  Goal: `Score the matrix and rule on deployment against .1's pre-written criterion.`
  Acceptance: `THE FOUR CELLS, WITH THEIR DENOMINATOR, AND THE MISS COLUMN READ FIRST. A cry-wolf rate disqualifies nothing on its own -- 0075 refused a gate at 1 real of 3 and kept the instrument, which is a live option here and must be named among the refusals. A MISS DOES DISQUALIFY, because a gate that stays silent on a real defect converts an absent check into a false assurance, and section 9 already records what that costs. The ruling states which of the two populations .1 separated may deploy INDEPENDENTLY: the join half may be gate-able while the behavioural half is not, and collapsing them would refuse a sound gate on the other half's evidence. IF THE CRITERION IS NOT MET, SAY SO AND KEEP THE INSTRUMENT rather than widening the criterion.`
  Verification: `pending`
  Commit: `pending`

- ID: `CLAIM-SHAPE-SHADOW-RUN.4`
  Status: `pending`
  Goal: `Deploy whatever .3 admits, with its negative control, or record the refusal.`
  Acceptance: `A DEPLOYED CHECK NEEDS ITS CONTROL BEFORE IT NEEDS ITS ROW: DOCTRINE_ENFORCEMENT.md section 9's acceptance test for any coverage-shaped check is delete the subject and re-run it, and section 4's contract requires determinism, network-freedom and scope-awareness. A control must prove the check FIRES on a planted unearned universal and stays SILENT on the repository's own correct ones -- the second half is the one that matters, and it is measured against the 73-line population .0 sized. If .3 refuses deployment, this leaf records the refusal and the instrument's home instead, and closes.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CLAIM-SHAPE-SHADOW-RUN.2` | `in_progress` | **Ledger declared; rounds 1–3 captured and UNSCORED.** 20 rows, adjudication *pending* on every one — `.1` defines a round as an **owner-triggered** re-audit, so a met denominator is not a met criterion. Next: the owner's trigger, then score. |
| — | `CLAIM-SHAPE-SHADOW-RUN.2a` | `done` | **The adjudicator becomes a process.** Owner directive `2026-08-31`: convert each captured claim into an executable assertion, run it later, in another process, in **seeded**-random order. Independence is engineered, not social — and it dissolves the caveat `.2`'s re-audit was recorded under. |
| — | `CLAIM-SHAPE-SHADOW-RUN.2b` | `active` | **SPLIT `2026-08-31`, before implementation.** The stated goal, recorded: remove the director from the loop and still get the same outcome.** **Corrected before landing:** the questioner has **no model of the agent's internals** — so the target is the **trigger and the obligation**, not the judgement. Three properties, no intelligence: after the fact · content-free · **enumerates the population itself**, which closes the selection gap. |
| — | `CLAIM-SHAPE-SHADOW-RUN.2b1a` | `done` | **Corrected `2026-08-31` on an owner challenge.** Of **21** published claims, **18 held and 3 did not**: a test breakdown read from a log **still being written** (1,142 passed over 16 targets, not 956), a parity arrow pairing **two denominators**, and the `C18` illustration, which is a **triple** — the alternative *as phrased* also FAILS, and the discriminator is a **named exemption**. |
| — | `CLAIM-SHAPE-SHADOW-RUN.2b1` | `done` | **Landed `2026-08-31`.** The population is **enumerated**, not accepted: **20** `(round, claim)` pairs over **19** distinct identities, **19 answered** (16 assertions · 3 recorded refusals), **0 unanswered · 0 orphaned** — from **12 of 19** (`.2b1a`: the baseline was published in *pairs* beside a total in *distinct*). The `20`/`19` arithmetic `.1b2` found by hand now falls out of the join. |
| 2 | `CLAIM-SHAPE-SHADOW-RUN.2b2` | `pending` | **The authorship gap, and it turns on WHO RUNS IT.** An assertion authored from the published sentence **alone**, by a context that has not read the author-written body — so reading `scripts/claim_assertions.py` disqualifies the reader. `C18` is the measured live case: same sentence, two honest tests, opposite verdicts, one author. |
| 3 | `CLAIM-SHAPE-SHADOW-RUN.3` | `pending` | Score and rule. Reads the **miss** column first. |
| 4 | `CLAIM-SHAPE-SHADOW-RUN.4` | `pending` | Deploy with a control, or record the refusal. |
| — | `CLAIM-SHAPE-SHADOW-RUN.1b` | `done` | **Corrected `2026-08-31` on an owner challenge.** `.1`'s **6,014** was wrong **at its own commit** — `2b14f74` measures **6,021** — and every markdown-derived figure with it. `src/` **559** held, because no `src/` file changed: the fixpoint, proved by the one corpus it cannot touch. Live surfaces now name an **immutable basis**, not *"at HEAD"*. |
| — | `CLAIM-SHAPE-SHADOW-RUN.1a` | `done` | **Repaired `2026-08-31`, by USING the instrument.** The first real `--range` run exited 2 on a docs-only commit: a floor calibrated for the whole-tree scan, where an empty corpus can only be a broken extractor. The range's own floor is the **conjunction**. |
| — | `CLAIM-SHAPE-SHADOW-RUN.1` | `done` | **Landed `2026-08-31`.** `scripts/claim_shape_census.py` — 6,014 fires at HEAD over a stated ladder, two populations separated, both swept defaults favouring the miss, and the deployment criterion fixed before any data. |
| — | `CLAIM-SHAPE-SHADOW-RUN.0a` | `done` | **Corrected `2026-08-31`.** The acceptance asked for a *runner* where the requirement is *re-runnability* — owner labour the property does not need, specified inside the tree registered to catch exactly that overstatement. |
| — | `CLAIM-SHAPE-SHADOW-RUN.0` | `done` | **Registered `2026-08-31`** on an owner directive, with the three floors that separate a measured matrix from a comfortable one. |

## Shadow-Run Ledger

**Declared by `.2`.** One row per **claim**, never per round — a round-level score collapses
the four cells `.0` floored. **The predicate ran BEFORE any adjudication and its rows are
frozen here**, because a verdict recorded after knowing the answer is not a verdict.
`Adjudication` and `Cell` stay *pending* until the owner triggers a re-audit; **capturing is
not scoring**, and no round below counts toward `.1`'s five until it is adjudicated.

**PRODUCER, WITH ITS BASIS** (`CLAIM_VERIFICATION.md` §4): `python3
scripts/claim_shape_census.py --range <sha>`, run at census revision `64ec2c9`. Both operands
are immutable, so every row re-derives — a paste would be a copy of what a command still
produces (`0033`).

**A CORRECTED ADJUDICATION IS APPENDED, NEVER REWRITTEN.** This is layer-B history; `0056`
governs it — the pointer may be repaired, the landed verdict may not.

**TWO LIMITS ON WHAT THESE ROUNDS CAN CONCLUDE, DERIVED AND STATED IN ADVANCE** rather than
discovered at `.3`:

- **`0 of 20` fires are in `src/`.** All three rounds are docs-only, so the doc-comment corpus
  contributed **0 lines** and the behavioural population is being sampled entirely from prose.
  The half of the detector that reads source doc comments — the surface the exemplar defect
  lived on — is **untested by these rounds**.
- **`0 of 20` fires are `unclassified`.** The third bucket has no population yet, so nothing
  here says whether it discriminates. A bucket that never fires is neither validated nor
  refuted, and `.3` must not read its emptiness as agreement.

- **THE 20 ARE 20 `(round, claim)` PAIRS AND ONLY 19 DISTINCT SENTENCES** (`.1b2`, found
  while re-formatting the ledger for the owner). *"a claim which can be an assertion should
  never be a sentence"* at `docs/toolbox/claim-shape-census.md:13` is counted in **both** R1
  and R2, because R2's commit re-touched that line. **So `.1`'s cumulative minimum of 20 is
  NOT met on distinct claims — it is short by one**, and a reader who took the round totals
  at face value would have scored a criterion that had not been reached. Which denominator
  `.3` uses is its ruling; the arithmetic is recorded here so it cannot be assumed. **[`2026-08-31`, `.2b1`: it no longer has to be. `claim_assertions.py --challenge` derives both numbers from the identity join on every run — `20` pairs, `19` distinct, the one republished identity named — and floors if a key ever carries two different sentences. The hand count was right; what it lacked was a producer.]**
- **The duplicate is also the one piece of evidence FOR the predicate that the rounds
  produced by accident.** `DOCTRINE_ENFORCEMENT.md` §9's cheap test for any predicate over
  prose is *find a claim published twice and check both copies get the same verdict* — the
  test `0075` failed. Both copies here read `behavioural`. Claims 12 and 15 are a second,
  independent instance: near-identical sentences in **two different files**, both
  `cardinality`. Two instances is not a rate, and neither was constructed as a test.

| Round | # | Published at | Predicate verdict | Marker | The claim (excerpt) | Adjudication | Cell |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `R1` | 1 | `TOOLBOX.md:649` | `behavioural` | `can never` | [`scripts/claim_shape_census.py`](docs/toolbox/claim-shape-census.md) \| **a published universal  | *pending* | *pending* |
| `R1` | 2 | `TOOLBOX.md:649` | `behavioural` | `never` | `cardinality` is a JOIN over a derivable set and is gate-able; `behavioural` is not derivable fr | *pending* | *pending* |
| `R1` | 3 | `CLAIM-SHAPE-SHADOW-RUN.md:206` | `cardinality` | `the single` | `--referent-scope sentence` gives **1,715**, and the single-word-type-name widening costs **+81  | *pending* | *pending* |
| `R1` | 4 | `claim-shape-census.md:8` | `behavioural` | `can never` | `POOL-INDEX-STALENESS.3` wrote, in a `src/` doc comment, *"what tier 2 mints can never itself be | *pending* | *pending* |
| `R1` | 5 | `claim-shape-census.md:13` | `behavioural` | `never` | **a claim which can be an assertion should never be a sentence**. | *pending* | *pending* |
| `R1` | 6 | `claim-shape-census.md:37` | `behavioural` | `cannot` | `--referent-scope` defaults to the **wider** `block` window (6,014 fires against `sentence`'s 1, | *pending* | *pending* |
| `R1` | 7 | `claim-shape-census.md:43` | `behavioural` | `cannot` | Two exemplars are pinned at the landed revision `cafc711`, one per population, each required to  | *pending* | *pending* |
| `R2` | 1 | `CLAIM-SHAPE-SHADOW-RUN.md:113` | `behavioural` | `impossible` | a range with no floor at all would report a comfortable zero for a wrong revision, so the range  | *pending* | *pending* |
| `R2` | 2 | `CLAIM-SHAPE-SHADOW-RUN.md:113` | `behavioural` | `impossible` | a floor is a claim about which zeros are impossible, and that set is a property of the SCAN, not | *pending* | *pending* |
| `R2` | 3 | `CLAIM-SHAPE-SHADOW-RUN.md:214` | `behavioural` | `impossible` | The range now carries the floor that **is** impossible for it — **both** corpora empty. | *pending* | *pending* |
| `R2` | 4 | `claim-shape-census.md:13` | `behavioural` | `never` | **a claim which can be an assertion should never be a sentence**. | *pending* | *pending* |
| `R3` | 1 | `DEVELOPMENT_NOTES.md:27008` | `cardinality` | `exactly one` | EXIT` verdict line; exactly one was a head. | *pending* | *pending* |
| `R3` | 2 | `DEVELOPMENT_NOTES.md:27028` | `behavioural` | `impossible` | the message-destruction fault is structurally impossible through that script, and its transcript | *pending* | *pending* |
| `R3` | 3 | `TOOLBOX.md:79` | `behavioural` | `always` | [`scripts/hooks/block_status_destroying_pipe.sh`](docs/toolbox/hooks-block-status-destroying-pip | *pending* | *pending* |
| `R3` | 4 | `UNGATED-PRACTICE-AUDIT.md:459` | `cardinality` | `exactly one` | EXIT verdict line, exactly ONE (ram_guard.sh) was a head. | *pending* | *pending* |
| `R3` | 5 | `UNGATED-PRACTICE-AUDIT.md:459` | `behavioural` | `cannot` | Fix the head set, keep the two exemptions NAMED rather than implied, and add the join that had n | *pending* | *pending* |
| `R3` | 6 | `UNGATED-PRACTICE-AUDIT.md:460` | `behavioural` | `impossible` | The first framing was that commit_slice.sh should be a head; the probe already asserts it as a M | *pending* | *pending* |
| `R3` | 7 | `UNGATED-PRACTICE-AUDIT.md:460` | `behavioural` | `cannot` | control_* and measure_* are added as prefixes rather than members, because in this repository th | *pending* | *pending* |
| `R3` | 8 | `UNGATED-PRACTICE-AUDIT.md:470` | `behavioural` | `cannot` | every carrier must be a head or a named exemption, floored, so the next one cannot land unguarde | *pending* | *pending* |
| `R3` | 9 | `hooks-block-status-destroying-pipe.md:24` | `behavioural` | `impossible` | `commit_slice.sh` is exempt outright — ruled at `.4`, **not reversed** at `.13` — because the me | *pending* | *pending* |

## Re-Audit of Rounds 1–3 (owner-directed, `2026-08-31`)

**THE OWNER SET THIS METHOD AND IT IS NOT THE ONE THE TREE WAS DESIGNED AROUND.** `.0`
scoped the adjudication to *should this have been an assertion* — a judgement. The owner
directed instead: *re-audit, re-verify each of them, make sure they still hold, then compare
the outcome with the prediction of the claims' assertion.* That is **does the claim hold**, a
**re-derivation**, and it is the better axis: objective, re-runnable, and it is what the
founding defect actually was. Recorded as **re-derived by the author at the owner's
direction** — not as an independent audit, since the author wrote the claims and the detector.

**RESULT OVER THE 19 DISTINCT CLAIMS: 12 HOLD · 4 FALSE · 1 OVERCLAIMED · 2 NOT TRUTH-APT.**

| # | The claim, in short | Tool said | Re-audit |
| --- | --- | --- | --- |
| 01 | 13 green doctrines, none reading a claim in prose | `behavioural` | **HOLDS** — 13 registered at `cafc711`; the second half restates §9's own standing sentence, which the file still carries at L323 beside §10's opposite phrasing at L363. The tension is the repository's. |
| 02 | `behavioural` is not derivable from source text **at all** | `behavioural` | **NOT TRUTH-APT** — a design premise. *"at all"* is stronger than anything measured. |
| 03 | sentence-scope 1,715; widening +81 (+1.4 %) | `cardinality` | **FALSE** — at `2b14f74`: **1,792** and **+82**. |
| 04 | three of `intern_gate`'s **four** foreign-id paths | `behavioural` | **HOLDS** — `POOL-INDEX-STALENESS.4` established four. |
| 05 | a claim which can be an assertion should never be a sentence | `behavioural` | **NOT TRUTH-APT** — normative; the tree's thesis, not a claim about the program. |
| 06 | 6,014 fires against sentence's 1,715; +81, +1.4 % | `behavioural` | **FALSE** — **6,021 / 1,792 / +82**. |
| 07 | a historical blob cannot move | `behavioural` | **HOLDS** — content-addressed; two reads byte-identical. |
| 08 | the range's floor is *both corpora empty* | `behavioural` | **HOLDS** — verified both directions. |
| 09 | a floor is a claim about which zeros are impossible, a property of the SCAN | `behavioural` | **HOLDS** — demonstrated by `.1a`'s own defect. |
| 10 | the floor that is impossible for it — both corpora empty | `behavioural` | **HOLDS** — fires by name. |
| 11 | *(duplicate of 05)* | `behavioural` | **NOT TRUTH-APT** |
| 12 | exactly one was a head | `cardinality` | **HOLDS** — 9 carriers, 1 head. |
| 13 | message-destruction structurally impossible through `commit_slice.sh` | `behavioural` | **HOLDS** — the brief is cleared only after a status-0 commit. |
| 14 | `cargo test \| tail` reports tail's status, always `0` | `behavioural` | **HOLDS** for the pipe; `tail` returns 1 on its own errors, never from the left side. |
| 15 | *(near-duplicate of 12, different file)* | `cardinality` | **HOLDS** |
| 16 | so the next carrier **cannot** land unguarded | `behavioural` | **FALSE** — nothing re-runs the probe: **0** references in the driver, the hook, `ci.yml`, or any registered check. |
| 17 | *(duplicate of 13)* | `behavioural` | **HOLDS** |
| 18 | a **family** cannot fall out of date the way `.4`'s member list did | `behavioural` | **OVERCLAIMED** — a carrier named neither `control_*` nor `measure_*` nor in the list is still not a head. |
| 19 | *(duplicate of 16)* | `behavioural` | **FALSE** |
| 20 | *(duplicate of 13)* | `behavioural` | **HOLDS** |

**THE COMPARISON THE OWNER ASKED FOR, AND IT IS A NEGATIVE RESULT.** The tool's verdict is a
**kind** label, and it does **not** separate true from false. `cardinality`: 1 false of 3.
`behavioural`: 3 false + 1 overclaimed of 16. **No predictive relationship**, which is the
honest reading of the numbers rather than a defence of the tool: it was never built to
predict truth, and now that is measured instead of assumed.

**THE SHARPEST FINDING IS THAT ONE HIT WAS LUCK, AND IT MUST NOT BE COUNTED AS SIGNAL.**
Claim 03 fired `cardinality` on *"the single"* inside **`the single-word-type-name`** — a
hyphenated adjective, not a cardinality claim at all. The **kind** verdict is wrong. The
sentence is false anyway, for an unrelated reason: its numbers. Claim 06 is the same shape —
the `cannot` clause it fired on is true; the **numbers** beside it are what failed. So on 2
of the 4 false claims the tool pointed at a sentence that was wrong **for a reason it cannot
see**, and `.3` must not read those as detections.

**AND THE MISS CELL IS STILL EMPTY, WHICH IS THE LIMIT ON EVERYTHING ABOVE.** All four false
claims were inside the flagged set — but only the flagged set was re-verified, so that is
circular. Whether the **unflagged** prose of those three commits carries false claims is
unmeasured, and it is the cell `.0` said must be read first. `.3` cannot rule without it.

## Decisions

- `2026-08-31` (`.1`): **THE DEPLOYMENT CRITERION, WRITTEN BEFORE ROUND 1 AND NOT REVISABLE
  TO FIT THE DATA** (`0036` §(c), `0040` §(c)). It names the three quantities `.1`'s
  acceptance requires, and `.3` rules against exactly this text.
  - **Rounds: at least 5 scored.** A round is one owner-triggered re-audit of the findings
    a session published.
  - **Minimum per round: 3 fires.** A round in which `claim_shape_census.py --range` reports
    fewer than 3 is recorded `no denominator` and does **not** count toward the 5. This is
    `.0`'s first floor made numeric: an empty or near-empty comparison reports agreement.
  - **Cumulative minimum: 20 adjudicated fires** across the scored rounds. Five rounds of
    three is fifteen, and a matrix over fifteen cannot separate a 5 % miss rate from a 0 %
    one — so the round count alone is not the bar.
  - **Miss tolerance: ZERO, per population, across the whole run.** One miss — a claim the
    adjudicator rules should have been an assertion and the predicate did not fire on —
    refuses deployment **of the population it occurred in**, and the tree keeps the
    instrument. That outcome is `0075`'s and it is named here in advance as a live result,
    not as a failure.
  - **Cry-wolf tolerance: none set, deliberately.** A nuisance rate is a cost, not a
    disqualifier; `.3` reports it and rules on it. Setting a threshold on the one number
    with no consequence is where fitting would enter.
  - **The two populations are scored independently and may deploy independently.**
    Collapsing them would refuse a sound gate on the other half's evidence.
  - **If the criterion is not met, `.3` says so and keeps the instrument** rather than
    widening the criterion. In particular: 5 clean rounds with a cumulative denominator
    under 20 is **not met**.


- `2026-08-31` (`.0`): **The adjudicator must not share the detector's priors, and that is
  the whole reason this design beats a static sweep.** The agent evaluates its own output
  with the reasoning that produced it; the reconciliation that caught a wrong `tier 1 = 0`
  during `POOL-INDEX-STALENESS.4` worked only because it compared against a number from a
  **different instrument**. An owner challenge has the same property, and it has one the
  agent cannot supply: it is **content-free**, so it cannot be satisfied by addressing what
  it points at.
- `2026-08-31` (`.0`): **The two claim populations are separated from the start, because
  they have different ceilings.** A cardinality over a derivable set is a **join** and is
  gate-able — `PASS-ORDER-CLAIMS` is the standing proof. A behavioural universal is not
  derivable from source text at all; its treatment is an assertion in the program, and its
  detector can only ever nominate. Scoring them together would refuse a sound gate on the
  other half's evidence.
- `2026-08-31` (`.0`): **Cry-wolf and misses are not two points on one scale.** `0075`
  refused a gate at 1 real of 3 and kept the instrument — a nuisance rate is a *cost*. A
  miss is a *false assurance*, and `DOCTRINE_ENFORCEMENT.md` §9 already records that a check
  passing with its subject removed is checking nothing. The matrix is read miss-column
  first.

## Open Questions

- ~~**What is the deployment criterion?**~~ **RESOLVED `2026-08-31` at `.1`**, before any
  round was scored: 5 rounds, 3 fires minimum per round, 20 cumulative, zero miss tolerance
  per population, no cry-wolf threshold. Written in full in the Decisions section above and
  not restated here — one mechanism, never two.
- **Where does the per-claim ledger live once it outgrows a Verification Log?**
  `docs/evidence/` is the closure-evidence surface and `LIVE-DOC-CONTAINMENT` governs its
  growth. Not urgent at one round; decided before the ledger's part reaches its ceiling.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.2b1a` | **Re-derive every published claim at the basis it is about, not at HEAD.** `cargo test` re-run **to completion** (exit `0`); `claim_assertions.py --challenge` and `--run-one C18`; git worktrees at `acceb8c` and `40cd6d6`; `seed_window_partition.py`; the alternative-`C18` derivation run standalone; `scripts/check_doctrines.sh`; `frontier_integrity.py`; `index_frontier_agreement.py`. No `src/` change. | **21 claims re-derived — 18 held, 3 did not, and none of the three is a defect in the work they describe.** **(1)** The test breakdown was grepped from a log **still being written**: four result lines at the time, **seventeen** over **sixteen** targets when it finished — **1,142 passed, 0 failed**, understated by 186. The verdict *green* held; a partial log and a finished one are the same characters until the last line lands. **(2)** *13 of 20 → 19 of 19* pairs a **pairs** baseline with a **distinct-identity** total; each leaf field had named its unit and the summary dropped it. **(3)** `C18` is a **triple, not a pair**: the alternative *as literally phrased* also FAILS (8 heads of 9), and it HOLDS only under a third phrasing excluding the **named exemption** `commit_slice.sh` — never stated. **And a verification predicate fired wrong mid-verification**: a case-insensitive search for *date* in `COMMIT.md` step 4 returned True by matching **updated**. The claim held; the predicate did not. |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.2b1` | **Enumerate, join, refuse — then try to break the refusal.** `python3 scripts/claim_assertions.py --challenge` (exit `0`); `--self-test` (13 rows); `--order-independence` (exit `0`, identical verdicts under two seeds, **16 distinct pids over 16 assertions**); `claim_shape_census.py --range` per round; `cargo check --all-targets`; `cargo test`; `scripts/check_doctrines.sh`; `scripts/live_doc_inventory.py --classify`; `scripts/frontier_integrity.py`; `scripts/index_frontier_agreement.py`. No `src/` change. | **Parity closed in both directions: 20 pairs · 19 distinct · 19 answered (16 assertions, 3 refusals) · 0 unanswered · 0 orphaned**, from **13 of 20** when the leaf opened. **The executed run agrees with `.2`'s by-hand re-audit on all six newly converted claims** — `11 HOLDS · 4 FAILS · 1 WITHDRAWN · 0 NO-RUN` over 16 — **and disagrees on the seventh in the direction that is a finding about the method**: `.2` ruled claim 09 *HOLDS*, and it is a definition plus a normative consequence, which an assertion mechanism refuses to score at all. A by-hand re-audit will adjudicate a sentence with no truth value. **Two duplicate-verdict instances are now executed rather than read** — `C16`/`C19` both FAILS, `C13`/`C17`/`C20` all HOLDS, each in its own process — which is `DOCTRINE_ENFORCEMENT.md` §9's cheap test for a predicate over prose, the one `0075` failed. **The control's load-bearing row is the silence**: `S0` proves the unmutated tree is fully answered before any row mutates anything, and the mode refuses to report the other twelve if it is not. |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.2b` | **Size the leaf against the population before splitting it.** `python3 scripts/claim_shape_census.py --range 2b14f74`, `… 736bc04`, `… 64ec2c9` (three runs, each exit `0`); `python3 scripts/claim_assertions.py`; `cargo check --all-targets`; `scripts/frontier_integrity.py`; `scripts/index_frontier_agreement.py`; `scripts/check_doctrines.sh`. No `src/` change. | **Split into `.2b1` and `.2b2`, and the number is what decided the first half.** The three rounds reproduce **7 + 4 + 9 = 20** fires; the registry answers **10** by assertion and **2** by recorded refusal, and `C05` is answered in both `R1` and `R2` — so **13 of 20** captured pairs carry an answer and **7 carry none**. **The harness reproduces `.2a`'s verdicts with one change that is a result rather than a regression**: **6 HOLDS · 3 FAILS · 1 WITHDRAWN · 0 NO-RUN**, the `WITHDRAWN` being `C06`, whose sentence `.1b` corrected out of `docs/toolbox/claim-shape-census.md` — the fourth outcome `.2a` designed for, reported by a later run instead of by its author. **The second half of the split is not about size**: verify-at-the-result asks for an assertion authored by a context given only the sentence, and a session that has read the author-written body is not that context — reading this tree to execute the leaf is what disqualifies it. That is a property of the executor, so it takes its own node. |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.1b` | **Re-derive `.1`'s figures in a worktree at the commit that published them.** `git worktree add … 2b14f74` + `claim_shape_census.py` at both referent scopes and with the strict referent rebound in-process; the live census at HEAD; `check_doctrines.sh`; `frontier_integrity.py`; `index_frontier_agreement.py`. No `src/` change. | **`6,014` was wrong at its own basis: `2b14f74` measures `6,021`.** Every markdown-derived figure moved — markers **9,165 → 9,176**, sentences **141,422 → 141,566**, no-referent **3,151 → 3,155**, `*.md` **5,455 → 5,462**, sentence-scope **1,715 → 1,792** (off by 77), widening **+81 → +82**. **`src/` 559 and its 163 · 310 · 86 split held**, and that is the mechanism's own proof: no `src/` file changed, so only the corpus the commit was *writing* could move. The cause is the `TOOLBOX.md` §10 fixpoint — **quoted by this same session at `-5.69` on the same day, and re-taken there after staging, but not here**. Second defect of the class corrected with it: *"at HEAD"* is a date, not a basis, and HEAD has since moved seven commits to **6,073**. Live surfaces now name `2b14f74`; landed fields and the ledger are **not** rewritten (`0056`). |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.2` | **Declare the ledger; capture rounds 1–3 without scoring them.** `python3 scripts/claim_shape_census.py --range 2b14f74 \| 736bc04 \| 64ec2c9` (three runs, each exit 0), at census revision `64ec2c9`; `scripts/frontier_integrity.py`; `scripts/index_frontier_agreement.py`; `scripts/check_doctrines.sh`. No `src/` change. | **20 rows captured, 0 adjudicated, and the second number is the one that matters.** R1 **7** fires (1 cardinality · 6 behavioural), R2 **4** (0 · 4), R3 **9** (2 · 7). Each round clears `.1`'s 3-fire minimum and the three reach its 20 cumulative — **which scores nothing**: `.1` defines a round as an **owner-triggered** re-audit, and none has occurred. **Two limits derived in advance**: **0 of 20** fires are in `src/` (every round was docs-only, so the doc-comment corpus contributed **0 lines** and the half of the detector that reads source doc comments — the exemplar defect's own surface — is untested here), and **0 of 20** are `unclassified`, so the third bucket has no population and `.3` must not read its emptiness as agreement. The producer is named **with its basis** rather than pasted; both operands are immutable, so every row re-derives. |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.1a` | **Repair the mis-scoped floor.** `python3 scripts/claim_shape_census.py --self-test` (26 rows); `--range 2b14f74`; the live census re-run unchanged; `scripts/check_doctrines.sh`. No `src/` change. | **The census refused its own first real use, and the extractor was fine.** `--range 2b14f74` — the `.1` commit, which is docs-only — exited **2** on *"ZERO `src/` doc-comment lines scanned"*. The floor was the whole-tree one: over the working tree an empty corpus can only be a broken extractor, over a range it is a fact about the commit, and `TASK-TREE-OWNERSHIP` makes docs-only the **ordinary** shape here. `.1` had already guarded the *prose* floor with `rev_range is None` and not the doc floor, so the asymmetry was in the source and reading did not catch it. The range now carries the floor that **is** impossible for it — **both** corpora empty. `--self-test` **24 → 26 rows, 0 failed**; `--range 2b14f74` now exit 0 with **7 fires**; the working-tree census is unchanged at **6,014**. |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.1` | **Build the producer and fix the criterion.** `python3 scripts/claim_shape_census.py --self-test` (24 rows); the live census and `--range cafc711`; two `--json` runs compared byte for byte; `cargo check --all-targets`; `cargo test`; `scripts/frontier_integrity.py`; `scripts/live_doc_inventory.py --authority`; `scripts/check_doctrines.sh`. No `src/` change. | **The predicate is a script, and the number it reports is not `.0`'s.** `--self-test` **24 rows, 0 failed**; the two `--json` runs are byte-identical and `git status` shows no mutation. At HEAD: **6,014 fires** from **9,165** marker-carrying sentences of **141,422**, 3,151 naming no code referent — `src/` **559** (163 · 310 · 86), `*.md` **5,455** (1,264 · 3,683 · 508). **The doc-comment denominator reproduces `.0`'s 12,510 exactly; its numerator 73 does not reproduce and is superseded** — it came from an ad-hoc predicate with no producer, which is why `.0` wrote that `.1` owes one, and tuning until 73 returned is the fit `0036` §(c) refuses. `--range cafc711` reports **29 fires** and `POOL-INDEX-STALENESS.3`'s real defect is among them, classified `behavioural` at `terminals.rs:252` — **a floor and a demonstration, not a round**, since it is retrospective on the corpus the predicate was designed against, which is `0075`'s refused measurement. Swept: `--referent-scope sentence` gives **1,715**, and the single-word-type-name widening costs **+81 (+1.4 %)**. `cargo check` 0; `cargo test` 0 (808 lib, 132, 139, snapshots 6/6). |
| `2026-08-31` | `CLAIM-SHAPE-SHADOW-RUN.0` | **Register the protocol with its floors.** Populations re-derived at the moment of writing: universal-shaped lines in `src/` doc comments, and fires over one commit's added prose lines. `scripts/frontier_integrity.py`; `scripts/check_doctrines.sh`. No `src/` change. | **Registered, and the two numbers in hand are populations rather than accuracies.** **73 of 12,510** `src/` doc-comment lines carry a universal (**0.58 %**) — small enough for a leaf to read every one; and over the commit that landed the defect, the narrow predicate fired **7** times for **1** real. Neither is a hit rate, and `.1` owes the producer. The design's three failure modes are floored in the acceptance rather than left to `.3`: an empty denominator reporting perfect agreement, a rating collapsing a nuisance and a false assurance into one number, and a criterion fitted after the data. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CLAIM-SHAPE-SHADOW-RUN.2b1a` | `CLAIM-SHAPE-SHADOW-RUN.2b1a — three published claims did not survive being asked about` | Corrections at their sites; landed fields appended, never rewritten. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.2b1` | `CLAIM-SHAPE-SHADOW-RUN.2b1 — the challenger enumerates the population, and silence stops being an answer` | `--challenge` + its 13-row control; seven new answers; the registry moves off positional tuples. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.2b` | `CLAIM-SHAPE-SHADOW-RUN.2b — the leaf is split, and one half needs an author its own executor cannot be` | Splits into `.2b1` (enumerate + refuse silence) and `.2b2` (authorship). **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.2a` | `CLAIM-SHAPE-SHADOW-RUN.2a — the adjudicator is a process, and one claim is no longer being made` | 10 assertions, one child process each. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.1b` | `CLAIM-SHAPE-SHADOW-RUN.1b — the number was wrong at its own basis` | Corrects `.1`'s published figures; landed fields untouched. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.2` | `CLAIM-SHAPE-SHADOW-RUN.2 — the ledger is declared and the rounds are captured, which is not the same as scored` | Leaf stays **open**: it spans rounds by construction. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.1a` | `CLAIM-SHAPE-SHADOW-RUN.1a — a floor is a claim about which zeros are impossible, and that is a property of the scan` | Repairs `.1`'s range mode. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.1` | `CLAIM-SHAPE-SHADOW-RUN.1 — the predicate is a script, and the criterion is fixed before the data` | Adds `scripts/claim_shape_census.py` + its `docs/toolbox/` record and catalogue row. **No `src/` change.** |
| `CLAIM-SHAPE-SHADOW-RUN.0` | `CLAIM-SHAPE-SHADOW-RUN.0 — shadow-run the claim detector against an adjudicator that does not share its priors` | Registers the owner-directed protocol. **No `src/` change.** |

## Changelog

- `2026-08-31` (`.2b1a`, **three published claims did not survive being asked about**): the owner asked *do your findings hold*, which is this tree's own trigger arriving on this tree's own session. **18 of 21 held**; the three that did not are a test breakdown **read from a log still being written** (1,142 passed over 16 targets, not the 956 published), a parity arrow **pairing two denominators**, and the `C18` illustration, which is a **triple** whose discriminator is a **named exemption** nobody stated. **None of the three is a defect in the work** — the suite really was green, the parity really is closed, the coupling `C18` illustrates is real and the correction makes it sharper. They are defects in how a result was *read* and *reported*, which is the class this tree exists for, landing on the tree itself. **A verification predicate also fired wrong while verifying** — searching for *date* matched *updated* — so `TOOLBOX.md` §6's *a nonzero exit is not the check firing* now has an instance one level up, inside an audit.

- `2026-08-31` (`.2b1`, **the challenger enumerates the population, and silence stops being an answer**): `--challenge` re-runs the census per declared round and joins the fires it gets to the answer registry by identity key alone — **content-free**, **after the fact**, and enumerating the population **itself**, which is the whole of what `.2b`'s correction asked for. Parity is asserted in **both** directions: **20** pairs, **19** distinct, **19 answered**, **0 unanswered · 0 orphaned**, from **13 of 20**. Seven answers were added — six assertions and one refusal — and the executed run **agrees with `.2`'s by-hand re-audit on all six**. **The one disagreement is the interesting number**: `.2` ruled a definition-plus-normative-consequence *HOLDS*, which no assertion can score, so a by-hand re-audit adjudicating a truth-value-free sentence is now an observed failure mode rather than a worry. The `20`/`19` arithmetic `.1b2` found **by hand** is derived on every run, and a key carrying two different sentences is a floor. **Gap (c) is printed with its size and covered by nothing** — 3 of 19, plus a wider unmeasured class — as the acceptance requires; **gap (b) is untouched** and is `.2b2`'s.

- `2026-08-31` (`.2b`, **the leaf is split, and one half needs an author its own executor cannot be**): sized against the population first — the three rounds reproduce **20** fires and the registry answers **13** of them, so **7 captured pairs carry no answer at all** and the parity `.2b` asks for is real work rather than bookkeeping. That is `.2b1`. The other half is not a size question: verify-at-the-result wants an assertion **authored from the published sentence alone**, and the disqualifying act is *reading the author-written body* — which is exactly what executing this leaf requires. A fork of the authoring context inherits the reasoning that chose the test, so it is no more independent than the author; what the property needs is a context handed the sentence and nothing else. That is `.2b2`, and the requirement is written into its acceptance where it binds the executor. **Recorded as the leaf's honest outcome**, per `docs/TASK_TREE.md`'s Splitting Rules, rather than as a deferral.

- `2026-08-31` (`.1b`, **the number was wrong at its own basis**): an owner challenge — *do
  you stand by your findings* — sent this back to the producer instead of to the argument,
  and `.1`'s **6,014** does not reproduce at `2b14f74`, the commit that published it. That
  tree measures **6,021**, and every markdown-derived figure moved with it, the sentence-scope
  sweep worst at **1,715 → 1,792**. **`src/` 559 held**, which is the mechanism proving
  itself: no `src/` file changed, so the only corpus that could move is the one the commit was
  writing — its own toolbox record and task file. The cause is the `TOOLBOX.md` §10 fixpoint,
  **quoted by this session at `-5.69` the same day and honoured there**; reading a rule and
  applying it in one leaf does not carry it to the next. Corrected with a second defect of the
  same family: *"at HEAD"* is a **date, not a basis**, and HEAD has since moved to **6,073**.
  Live surfaces now name an immutable revision; landed fields and the ledger stay as written
  (`0056`).

- `2026-08-31` (`.2`, **capturing is not scoring**): the Shadow-Run Ledger is declared and
  rounds 1–3 are frozen into it — **20 rows, one per claim, 0 adjudicated**. The denominator
  `.1` set is already reached (3 rounds ≥ 3 fires each, 20 cumulative) and **that scores
  nothing**, because `.1` defines a round as an *owner-triggered* re-audit. Recording the met
  denominator beside the unmet criterion is deliberate: it is exactly the place a later reader
  would otherwise mistake one for the other. Two limits are derived **in advance** rather than
  found at `.3`: **0 of 20** fires are in `src/`, so the half of the detector that reads source
  doc comments is untested by these rounds; and **0 of 20** are `unclassified`, so the third
  bucket's emptiness is neither validation nor refutation. **No row was adjudicated by the
  agent that wrote the claims**, which is the design and not an omission.

- `2026-08-31` (`.1a`): **the census refused its own first real use, and the extractor was
  fine.** `--range` over the `.1` commit — docs-only, like most commits in a repository whose
  ownership doctrine exempts pure-docs work — exited `2` on *"ZERO `src/` doc-comment lines"*.
  A floor is a claim about which zeros are **impossible**, and that set is a property of the
  **scan** rather than of the instrument: over the working tree an empty corpus can only be a
  broken extractor; over a range it is a fact about the commit. `.1` had already guarded the
  prose floor and not the doc one, so the asymmetry sat in the source and no reading of it
  caught the defect — **using** the tool did. The range now carries the floor that is
  genuinely impossible for it: **both** corpora empty.

- `2026-08-31` (`.1`): **the producer landed, and it does not reproduce `.0`'s numerator.**
  `scripts/claim_shape_census.py` reports **6,014** fires at HEAD against `.0`'s **73**, on
  the same **12,510**-line denominator, which the producer reproduces exactly. The gap is
  the point rather than an embarrassment: `.0`'s figure came from an ad-hoc predicate no
  reader could run, `.0` itself wrote that `.1` owes the producer, and fitting this
  predicate until it returned 73 is what `0036` §(c) and `0040` §(c) refuse. **The
  deployment criterion is fixed in the Decisions section before any round is scored** — 5
  rounds, 3 fires minimum, 20 cumulative, **zero** miss tolerance per population, no
  cry-wolf threshold. **Both swept defaults deliberately favour the miss**, because a
  nuisance is a cost and a miss is a false assurance, and `.3` reads that column first.

- `2026-08-31` (`.0a`): **the acceptance asked for a runner where the requirement is
  re-runnability.** `.0` specified *"a tracked script the owner can run"*; the owner
  ruled they do not need to run it, and they are right — `DOCTRINE_ENFORCEMENT.md` §6.1's
  oracle is earned by being **re-executable**, not by who executes it, and
  `CLAIM_VERIFICATION.md` leg 3 asks for a producer *anyone* can run. Corrected before
  `.1` built to it. Worth recording rather than quietly fixing: it is a requirement
  stated stronger than the one established, inside the tree registered to catch exactly
  that.

- `2026-08-31` (`.0`): **registered.** The owner's challenge found a defect in a `src/` doc
  comment that every registered doctrine was structurally unable to see — the fourth
  recorded instance of that pattern. The generalisation under test is that **a claim which
  can be an assertion should never be a sentence**, and the open part is detecting the
  convertible ones. The detector runs in **shadow** against the owner's adjudication until a
  pre-written criterion is met, with three floors: a stated denominator, a four-cell matrix
  read miss-first, and a criterion fixed before the data. The predicate is a tracked script
  the owner runs, because an agent reporting its own tool's verdict is the self-tick the
  experiment exists to eliminate.
