# WORK-UNIT-ID-DOMAIN-GAP: the commit gate and the ID Rules disagree, so a registration commit mints an id nothing can resolve

## Metadata

- Tree ID: `WORK-UNIT-ID-DOMAIN-GAP`
- Status: `active`
- Roadmap lane: `Workflow / gate quality — the work-unit id join key`
- Created: `2026-08-13`
- Last updated: `2026-08-28`
- Owner: repo-local workflow

## Goal

Close the class of commit subjects that pass `.githooks/commit-msg` and then resolve
against no declared task-tree node — so that
`scripts/live_doc_inventory.py --authority`'s pinned historical set
(`class_limits.maintained_reference.authority_grandfathered`, 17 commits, digest-held)
can only ever **shrink**, and the next tree registration does not add an eighteenth.

## The finding (`2026-08-13`, at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2`)

**Nothing had measured this.** `MEMORY_ARCHITECTURE.md` §8 makes the work-unit id the
join key that reconstructs any unit's history (`git log --grep`), and
`.githooks/commit-msg` gates its **shape**. That it **resolves** is asserted by
`--authority` and by nothing else — and until `.16b2` reclassified `docs/tasks/` into
`maintained_reference`, that mode looked at 14 surfaces none of which the offending
commits had touched, so the leg reported a clean `residue 0` while 17 commits in the
governed era named an id that resolves against nothing.

Three root causes, each measured, and **every named tree exists** — the ids do not:

| # | Class | Commits | Why it cannot resolve |
| --- | --- | --- | --- |
| 1 | `<TREE>.0` registration/backfill | 14, over 7 trees | The hook requires **at least one dot-segment**; `docs/TASK_TREE.md`'s *ID Rules* admit only **positive** integers as child segments; a tree-registration commit has **no leaf yet**. The only subject that satisfies the hook is one the id domain can never contain. |
| 2 | A tree that declares no nodes | 3 (`RESUME-POINTER-CONTRACT.0` / `.1`) | That tree is a finding-and-closure document with no `- ID:` node at all. `docs/TASK_TREE_INDEX.md` reports it at **0 nodes**, which is where it is visible today. |
| 3 | The shape gate accepts a filename | 1 (`MEMORY.md — …`) | The pattern reads `MEMORY` as the tree and `.md` as the segment, so any `NAME.ext — …` subject passes. A shape gate cannot see this; only resolution can. |

Class 1 is the live one: the convention was last used `2026-08-08`, five days before this
tree was registered, so it will re-fire on the **next** tree registration unless repaired.

**[CORRECTED AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60`, `2026-08-19`, ADDITIVELY
([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)) — THE PREDICTION
ABOVE IS FALSIFIED BY EXECUTION, AND THE ORIGINAL TEXT STANDS.]** It did **not** re-fire. The
convention was used again at `ec946e3` (`2026-08-16`, `CLAIM-PROSE-UNMEASURED.0`) — three days
*after* this tree was registered — and `--authority` stayed green, because
`docs/tasks/CLAIM-PROSE-UNMEASURED.md` **declares a `CLAIM-PROSE-UNMEASURED.0` node**, so the id
resolves against a real record. Re-derived rather than read: `git log` over the whole governed era
returns **19** `<TREE>.0` subjects, `ec946e3` is the most recent, and the pinned set is still
**17** with its digest unchanged.

**Two consequences, and neither retires this tree.** (1) The *practice* has repaired itself —
declaring the `.0` node — while the *contract* has not: `docs/TASK_TREE.md`'s *ID Rules* still
admit only **positive** integers as child segments, so every such node is outside the declared
grammar and resolves only because `--authority` reads declared `- ID:` lines rather than the
grammar. That gap is this tree's `.1`, unchanged. (2) `--authority` is now a **gate leg**
(`-3.60`, [`0089`](../decisions/0089-a-class-subtraction-must-run-the-owner-it-names.md)), which
delivers this tree's own Goal — *"the pinned set can only ever shrink, and the next tree
registration does not add an eighteenth"* — mechanically rather than by discipline. The residual
is stated rather than hidden: a registration commit that omits the `.0` node now **fails the
gate**, and the repair is to declare it.

## Non-Goals

- **Rewriting history.** Decision [`0031`](../decisions/0031-ssd-volume-exclusivity.md)
  forbids it outright, which is exactly why the 17 are pinned rather than fixed.
- Widening the resolution predicate to accept a prefix (`FOO.99` would resolve too). The
  predicate is not what is broken.
- Re-deciding the id scheme itself. `docs/TASK_TREE.md`'s *ID Rules* — permanent ids, no
  renumbering of closed nodes — are load-bearing and stay.

## Acceptance Criteria

- A registration commit has **one** subject shape that both the hook accepts and the id
  domain contains, and it is documented where an author will meet it.
- The pinned set's `count` and `membership_sha256` are unchanged or **lower**; a repair
  that makes a member resolve must re-pin, which `--authority` already forces.
- Whatever lands is negative-controlled: the gate must fire on a subject of each of the
  three classes, and stay silent on an ordinary leaf subject.
- Live docs updated; committed through `COMMIT.md`.

## Task Tree

- ID: `WORK-UNIT-ID-DOMAIN-GAP`
  Status: `active`
  Goal: `Every commit subject that passes the shape gate resolves against a declared node.`
  Children: `WORK-UNIT-ID-DOMAIN-GAP.1`, `WORK-UNIT-ID-DOMAIN-GAP.2`, `WORK-UNIT-ID-DOMAIN-GAP.3`, `WORK-UNIT-ID-DOMAIN-GAP.4`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.1`
  Status: `done`
  Goal: `Decide and land the registration-commit id shape — the live class, 14 of the 17 pinned commits.`
  Acceptance: `THREE DIRECTIONS, NONE CHOSEN, and the choice is this leaf's product. (a) ADMIT A REGISTRATION NODE: docs/TASK_TREE.md's ID Rules gain a reserved child segment for the registration event and TEMPLATE.md declares it, so <TREE>.0 becomes a real node and 14 commits resolve retroactively — cheapest, but it edits the ID Rules to fit a practice rather than the reverse, and the rules say positive integers for a reason worth re-reading before it is changed. (b) RELAX THE HOOK to accept a BARE <TREE> subject, which already resolves as the tree's own container id; the registration commit then names the tree and nothing else. Costs a hook pattern change and a control row, and must not widen the shape gate to anything else. (c) REQUIRE THE FIRST LEAF IN THE REGISTRATION COMMIT — a tree is registered with .1 already declared, so the subject names .1. No mechanism changes at all; it is a workflow rule, and workflow rules are what DOCTRINE_ENFORCEMENT.md §1 calls suggestions unless something checks them. WHICHEVER WINS MUST ALSO SAY WHAT HAPPENS TO CLASSES 2 AND 3, rather than leaving them as a smaller version of the same silence: class 2 is a tree with no declared node (is a nodeless task file legal at all?), class 3 is the shape gate reading a filename as an id. RE-PIN IF ANY MEMBER BECOMES RESOLVABLE: --authority holds the declared set EQUAL to what git derives and fails when a residue is repaired without a re-pin, so the ratchet is already mechanical — do not hand-edit the digest to make a run go green.`
  Children: `WORK-UNIT-ID-DOMAIN-GAP.1a`, `WORK-UNIT-ID-DOMAIN-GAP.1b`, `WORK-UNIT-ID-DOMAIN-GAP.1c`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.1a`
  Status: `done`
  Goal: `THE RULING. Choose among the parent's three directions on measurement rather than on preference, rule on classes 2 and 3 in the same breath, and put the answer where an author meets it.`
  Acceptance: `MEASURE BEFORE CHOOSING, AND THE MEASUREMENT IS ALREADY AVAILABLE: 19 <TREE>.0 subjects exist in the governed era and 5 of them RESOLVE, because 4 trees declare a .0 node -- so direction (a) is not a hypothetical, it is what the practice converged on unaided while the contract stayed silent. Direction (b), relaxing the hook to a bare <TREE>, widens the shape gate to any capitalized word and makes class 3 worse rather than better; that must be argued from the widening and not asserted. Direction (c) is already enforced by --authority for whichever shape is used, since -3.60 made it a gate leg, so the open question is not WHAT FIRES but WHAT AN AUTHOR SHOULD WRITE. THE RULING MUST NAME A SEGMENT GRAMMAR, because class 3 is a grammar hole and not a policy one: the hook accepts any dot-segment of [0-9A-Za-z]+, which reads a filename extension as an id. A segment that must START WITH A DIGIT rejects .md and admits .0 -- swept over the whole governed era it rejects EXACTLY ONE subject of 691, and that one is the class-3 defect itself, so the discriminator is 1 of 1 true positive against 0 of 690 cry-wolf. THE RULING MUST ALSO SAY WHETHER A NODELESS TASK FILE IS LEGAL: docs/TASK_TREE.md's Required Task File Sections already demands a Task tree of all known nodes, so the honest answer is that the one live instance is non-compliant with a rule that predates this tree, and the repair is forward -- declare the nodes -- not a forgiveness. LANDS: docs/TASK_TREE.md's ID Rules (the registration segment and the segment grammar), docs/tasks/TEMPLATE.md so an author meets it at the moment of copying, and a decision record carrying the argument and the two honest limits: that 2 landed ids sit outside the grammar and may not be renumbered, and that admitting .0 edits the rules to match a practice, which is only legitimate because the practice is the one the id domain can actually contain. IT MAY NOT change the pinned set, tighten the hook, or add a check -- those are .1b and .1c.`
  Verification: `DONE 2026-08-27 -- CHOSEN ON THE MEASUREMENT, AND THE MEASUREMENT SAYS THE PRACTICE ALREADY CHOSE. Re-derived through live_doc_inventory era_unresolvable and task_leaf_ids rather than read from the tree's own prose: 19 <TREE>.0 subjects in the governed era, 5 RESOLVING, 4 trees declaring a .0 node, and the pinned set exactly equal to the 17 the mode derives. Direction (a) admitted; (b) REFUSED on the widening it causes -- dropping the dot requirement makes any capitalized first word a passing subject, so it makes class 3 worse; (c) refused as a shape preference the gate cannot distinguish, since -3.60 made --authority fire on any unresolvable id whatever the shape. THE SEGMENT GRAMMAR IS THE CLASS-3 REPAIR AND IT WAS SWEPT BEFORE IT WAS WRITTEN DOWN: requiring a segment to start with a DIGIT accepts 690 governed-era subjects where the live pattern accepts 691, and the one it rejects is MEMORY.md -- the defect itself. 1 of 1 true positive, 0 of 690 cry-wolf. CLASS 2 RULED: a nodeless task file was already non-compliant with Required Task File Sections, so the repair is forward and additive rather than a new prohibition. LANDED: decision 0106; docs/TASK_TREE.md ID Rules (the reserved segment and the grammar) and Required Task File Sections; docs/tasks/TEMPLATE.md, where an author meets it at the moment of copying. HONEST LIMITS RECORDED IN 0106 RATHER THAN DISCOVERED LATER: admitting .0 edits a rule to match a practice, which is only legitimate because the rule described a domain the registration event could not enter; and 2 of 1,077 declared ids sit outside the grammar and may not be renumbered, which is why .1c gates the SUBJECT and not the node id. CHECKS: frontier_integrity.py and index_frontier_agreement.py 0; check_knowledge_map.sh OK at 200 facts; bash scripts/check_doctrines.sh all 12 PASS -- red first on three derived declarations this slice moved (docs/decisions/ index_entries 105 to 106, and KNOWLEDGE_MAP.md's re-measured answer-key p90 14 to 13 with its dependent target), each repaired by re-derivation and not by hand. NO PIN MOVED and NO CHECK CHANGED; those are .1b and .1c.`
  Commit: `WORK-UNIT-ID-DOMAIN-GAP.1a — a registration is a node, and a segment starts with a digit`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.1b`
  Status: `done`
  Goal: `THE FORWARD REPAIR. Declare the registration node in every tree that used the convention and the missing nodes in the one nodeless tree, then re-pin the grandfathered set downward in the same commit.`
  Acceptance: `EXECUTES .1a's RULING AND NOTHING ELSE. Every tree whose commits used <TREE>.0 gains that node, declared honestly as the registration event it names, with the landed commit subject in its Commit field; docs/tasks/RESUME-POINTER-CONTRACT.md gains the root and the two event nodes its own commits named. NONE OF THE SEVEN IS sealed -- checked before this leaf was written -- so no file closed to writes is touched, and no node STATUS anywhere is changed. THE RE-PIN IS FORCED, NOT CHOSEN: --authority holds the declared set EQUAL to what git derives and fails when a residue is repaired without a re-pin, so count and membership_sha256 move DOWN in the same commit and the digest is re-derived by the mode rather than hand-edited. THE ARGUMENT THIS LEAF MUST BEAT, stated so it is not skipped: the pin's own reason field says repairing these would mean rewriting history. That is falsified by the forward path -- a node declared today makes an id resolve without touching a landed commit -- and the registry already anticipates it in the same field, asking for a re-pin rather than a standing forgiveness. What may NOT happen is a node declared for an event that did not occur. VERIFY: --authority 0, the pinned count strictly lower and re-derived, check_doctrines.sh all 12 PASS.`
  Verification: `DONE 2026-08-27 -- THE PINNED RESIDUE IS 17 -> 1, FORWARD, WITH NOT ONE BYTE OF HISTORY TOUCHED. Declared the .0 registration node in the six trees whose commits had named one without it (BOOK-PARAGRAPH-BLOBS, BOOTSTRAP-READ-CONTRACT, EMIT-SURFACE-INTERACTION-GATE, NEGATIVE-CONTROL-HARNESS, RESUME-POINTER-COMMIT-PATH-COUPLING, UNGATED-PRACTICE-AUDIT), each node carrying the landed subject it names and each root's Children field corrected to list it; and gave docs/tasks/RESUME-POINTER-CONTRACT.md the Task Tree section Required Task File Sections had always demanded, with its root and the two nodes its own four commits named. STATUS DISCIPLINE: none of the seven is sealed -- checked before the leaf was written -- and NO existing node status was changed anywhere; every added node records an act that already happened, dated and attributed to this leaf inside its own Acceptance so a reader is never left guessing when it appeared. THE ONE THAT REMAINS CANNOT BE REPAIRED and that is stated rather than worked around: MEMORY.md names no tree, so no node can ever make it resolve; .1c closes that class forward by rejecting the subject SHAPE. THE RE-PIN WAS FORCED, NOT CHOSEN: --authority holds the declared set EQUAL to what git derives and fails on a phantom exemption, so count 17 -> 1, membership_sha256 re-derived from the digest_input the record itself specifies, and the commits map reduced to the surviving member. The pin's own reason field says repairing these would mean rewriting history; that clause is FALSE and is corrected in 0106 (d) and in a new additive `repaired` field rather than by editing the landed sentence (0056). CHECKS: era_unresolvable 17 -> 1 measured through the mode rather than asserted; --authority 0; frontier_integrity.py 0 over 1,089 node records (up from 1,080); gen_task_index.py regenerated and check_enumeration_parity.sh exact on every pair; the registry re-serialized to its declared canonical form after the hand edit, which the containment checker caught; bash scripts/check_doctrines.sh all 12 PASS.`
  Commit: `WORK-UNIT-ID-DOMAIN-GAP.1b — seventeen to one, forward, with no history rewritten`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.1c`
  Status: `done`
  Goal: `THE MECHANISM. Close class 3 in the shape gate and class 2 in the node reader, each negative-controlled, so the ruling is a check rather than a suggestion.`
  Acceptance: `TWO CHANGES, EACH WITH ITS OWN CONTROL. (1) .githooks/commit-msg's segment pattern requires a leading DIGIT, which is the grammar .1a rules; the control must show it REJECTS a NAME.ext subject and stays SILENT on an ordinary leaf subject, on a .0 registration subject, and on the letter-suffixed forms this repository actually uses (.1b.6, .3b3c2, .66a). (2) a task file declaring zero - ID: nodes is a frontier_integrity.py violation; the control must show it FIRES on a constructed nodeless fixture and stays silent on a fixture with one node. THE FLOOR THAT MATTERS: frontier_integrity.py already floors when the whole corpus yields 0 nodes, which is a different assertion -- a per-file zero is invisible to it today, and the control must separate the two or it is testing the floor it already had. RUNG R1 THROUGHOUT (0047): constructed fixtures in memory for the node leg, and for the hook leg a table of subjects fed to the pattern, so no file is mutated and exit 9 cannot occur. VERIFY: the hook control green, frontier_integrity.py --self-test green with the new rows, bash scripts/check_doctrines.sh all 12 PASS, and a sweep of the tightened pattern over the whole governed era rejecting exactly the one class-3 subject.`
  Verification: `DONE 2026-08-27 -- BOTH CLASSES GATED, AND THE CONTROL CAUGHT MY OWN FIXTURES BEFORE IT CAUGHT ANYTHING ELSE. (1) .githooks/commit-msg's segment class is now a DIGIT followed by zero or more alphanumerics, so MEMORY.md no longer parses as tree MEMORY, segment md. live_doc_inventory _hook_subject_pattern READS the pattern out of the hook rather than holding a copy, so the shape gate and the resolution leg moved together by construction. (2) A task file declaring zero - ID: nodes is now a frontier_integrity.py violation, kind no-nodes -- distinct from the corpus-wide floor already there, which fires only when EVERY file yields nothing and was therefore blind to a per-file zero. THE CONTROL IS scripts/control_commit_msg_pattern.py, 14 rows, two carriers per row: the extracted pattern AND the hook actually executing on a message file, because the regex is a Python translation of a bash test and a translation is a proxy. Rows FIRE on the filename, on a bare tree-shaped word (direction (b)'s shape) and on a subject with no id; rows stay SILENT on .1, on the reserved .0, and on .1b.6 / .3b3c2 / .66a. THE LIVE CORPUS IS THE FLOOR AND RUNS FIRST: 692 governed-era subjects accepted, 1 rejected, 0 of them outside the pinned set -- a tightening that rejected real history would trip the floor rather than read as a clean run. C12 deletes the subject: relaxing the digit back out makes the filename accepted again, so the digit is what is doing the work. TWO ROWS EXIST BECAUSE MY FIRST FIXTURES WERE WRONG, and they are kept rather than deleted: an unspaced colon and a one-letter tree were ALREADY rejected before this leaf, so C9b and C10b record what was INHERITED rather than gained -- a control that does not separate the two credits the change with the wrong property. frontier_integrity.py --self-test is 32 rows, 0 failed, including F14's silent half (one node, no frontier table, which 62 live trees have). CHECKS: control_commit_msg_pattern.py 0; frontier_integrity.py 0 and --self-test 0; --authority 0 with the residue still 1 under the tightened pattern; check_enumeration_parity.sh exact after the TOOLBOX row and the docs/toolbox record landed together; bash scripts/check_doctrines.sh all 12 PASS, red once on docs/toolbox/ index_entries 87 -> 88 which the new record moved.`
  Commit: `WORK-UNIT-ID-DOMAIN-GAP.1c — a segment starts with a digit, and a task file declares a node`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.2`
  Status: `done`
  Goal: `Re-arm the two controls .1a and .1b stranded. Both went from GREEN at 763f77f to RED, and every failing row reports the same thing -- the mutation never landed -- because their substitutions target literals this tree moved.`
  Acceptance: `FOUND BY THE SWEEP AND ATTRIBUTED BY EXPERIMENT, NOT BY INSPECTION: a worktree at the session-start commit 763f77f has 5 of the sweep's 7 RED controls already RED there, and these 2 GREEN; a second worktree at HEAD -- the same commits with the OLD negative_control.sh -- reproduces both, so the cause is this tree's declaration changes and not the mode-fidelity repair that ran beside them. THE TWO SUBJECTS: control_authority_declarations.sh rows G4/G5/G6 mutate the authority_grandfathered block that .1b re-pinned 17 commits to 1 -- the pinned entry count, the membership digest and a phantom exemption -- and control_operation_declarations.sh rows A/E mutate the KNOWLEDGE_MAP.md root_view per_fact target that .1a moved when the answer-key p90 was re-measured 14 to 13. THE REPAIR IS THE ROWS, NOT THE SUBJECT: a control whose mutation no longer matches is repaired by re-aiming the mutation, never by editing the tree back to suit it -- that is 0033's direction, and CI-GATE-HEALTH.11 refused a gate leg for exactly the mirror reason. PREFER A MUTATION THAT CANNOT GO STALE: a row that substitutes a LITERAL from a declaration is coupled to every future re-pin, which is what happened here, so where the row can key on the FIELD rather than on its value it should -- and where it genuinely cannot, say so in the row. VERIFY AT THE RESULT: both controls exit 0; each repaired row is shown to FIRE on the mutation and stay SILENT on the near miss beside it, which is the half a re-aim is most likely to lose; python3 scripts/sweep_controls.py reports 5 RED, all five the pre-existing ones, and 0 caused by this tree; bash scripts/check_doctrines.sh all 12 PASS. IT MAY NOT re-pin authority_grandfathered or move the multiplicand back -- both are correct declarations and the controls are what is stale.`
  Verification: `DONE 2026-08-28 -- BOTH CONTROLS GREEN, AND THE RE-AIM IS PROVED AGAINST THE NEXT RE-PIN RATHER THAN AGAINST THIS ONE. REPRODUCED FIRST, never assumed from the sweep: control_authority_declarations.sh 33 passed / 3 failed and control_operation_declarations.sh 22 passed / 2 failed, every failing row reporting THE MUTATION NEVER LANDED -- G4/G5/G6 against a count, a membership digest and a member hash that .1b's 17 -> 1 repair took away, A/E against the 5,376 B per-fact target and the multiplicand 14 that .1a re-measured to 4,992 and 13. THE FIVE ROWS NOW MATCH ON THE FIELD AND NOT ON THE VALUE: a bare digit class for every number, a 64-hex class for the digest, field-name anchors throughout, and no prose literal anywhere -- with every REPLACEMENT derived from what the registry currently declares, which is the second half of the same defect and the half a re-aim usually forgets: a replacement that happens to equal the live value lands zero bytes and reads as a control that correctly did not fire. G6 keeps its single-variable property by computing the phantom-augmented digest from the block own digest_input recipe rather than pasting one, so both pin legs stay satisfied and only the phantom leg can speak. MEASURED, NOT ASSERTED: all four re-aimed anchors match EXACTLY 1 site on the live tree AND 1 after a simulated future re-pin (count -> 42, digest -> 64 f characters, multiplicand -> 99, target -> 38,016), while all four old pinned literals match 0 in BOTH -- the staleness this leaf exists to remove, shown as an experiment instead of claimed. TWO FLOORS ADDED AND BOTH SHOWN TO FIRE IN BOTH DIRECTIONS: anchor_once refuses any anchor matching other than exactly 1 site, in perl -0777 rather than a second regex dialect because a translated pattern is a proxy for the pattern -- a health_target block alone matches 32 and is REFUSED, a nonexistent field matches 0 and is REFUSED; and the carrier derivations report an empty or misshapen read as exit 2, never as a silent pass. G6 TWO SUBSTITUTIONS ARE NOW CONJOINED, WHICH IS THE FINDING WORTH KEEPING: joined by a semicolon, perl eval returns only the LAST substitution count, so a row whose first half stopped matching landed HALF a mutation and still reported success -- the count and digest would be stale beside a phantom, three legs would fire, and the row would read PASS having proved nothing about the leg it names. Conjoining them yields a count only when BOTH matched, so a half-landed mutation reaches negative_control.sh as exit 9, the experiment did not run. THREE NEAR-MISS ROWS ADDED, because what a re-aim most easily loses is SILENCE: E2 (the prose both operations anchors now span is rationale, not a declaration), G4b (the digest RECIPE beside the pin is prose the mode implements and never reads), G6b (a pinned member ANNOTATION is outside a digest that covers the 40-character hashes and nothing else). All three are length-preserving, because the registry is read by byte-sized modes and a shorter word would let a row report a fire it had not earned. G9 NOTE LOST ITS STALE TALLY: it read that 13 live residue events return while the pin was 1 -- the same staleness class in a row OUTPUT rather than in its mutation, minus the exit 9 that makes the mutation version loud. CHECKS: bash scripts/control_authority_declarations.sh 38 rows, 0 failed; bash scripts/control_operation_declarations.sh 25 rows, 0 failed; python3 scripts/sweep_controls.py over 64 executables in 777.8 s reports 5 RED with BOTH of these GREEN and 0 left the tree dirty, 0 broken, 0 no-run, 0 disagreeing -- the five are collection_bound_operation_probe.py, control_debt_declarations.sh, control_memory_sections.sh, control_task_index.py and reverify_0105_leg1.py, which is the pre-existing five and none of this tree causing; bash scripts/check_doctrines.sh all 12 PASS. NO DECLARATION MOVED: authority_grandfathered is not re-pinned and the multiplicand is not moved back, which the acceptance forbids and which the sweep would have surfaced as a second RED.`
  Commit: `WORK-UNIT-ID-DOMAIN-GAP.2 — a row against a ratchet may not pin the ratchet's value`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.4`
  Status: `pending`
  Goal: `Rule on control_memory_sections.sh's three RED rows -- and FIRST on whether two of them mean MEMORY-ARCH has gone blind, which is a far worse finding than the coupling this tree has been repairing.`
  Acceptance: `REGISTERED 2026-08-28 ON RE-VERIFICATION, when the owner asked whether the findings were stood behind and re-running the producers found something the sweep's SUMMARY had hidden. THE SWEEP REPORTED 20 rows / 3 failed BEFORE this session's live-doc edits and 20 rows / 3 failed AFTER them, so the count is stable and the SET IS NOT: at sweep time the failing rows were F1, F2 and H2; they are now F1, F2 and H3. A stable failure count concealing a moved failure set is the reason a count is not a verdict, and it is why this was found by re-running rather than by re-reading. TWO DISTINCT DEFECTS, AND THEY ARE NOT THE SAME SEVERITY. (1) F1 and F2 are PRE-EXISTING -- they failed before this session touched anything -- and they say expected fires, observed SILENT: the control mutates MEMORY.md to carry a forbidden token in a field and check_memory_architecture.sh does NOT fire. If that is what it looks like, a registered doctrine has stopped asserting one of its rules while reporting PASS, which is DOCTRINE_ENFORCEMENT.md section 6.1's self-ticked box arriving inside the gate itself. THIS LEAF STARTS HERE AND NOWHERE ELSE, because a blind check outranks a stale row: determine whether the rule is unasserted, whether the row's mutation stopped matching (0047's exit 9, in which case the control is stale and the doctrine is fine), or whether the rule moved to another leg. DO NOT assume the third, which is the comfortable answer. (2) H2 and H3 FLIPPED THIS SESSION and the cause is ordinary compliance: both rows are stated relative to MEMORY.md's high-water PIN, and every commit that changes resumable state rewrites MEMORY.md, so the file's size against its pin moves constantly. That is the SAME coupling .2 repaired in two other controls -- a row keyed to a live value rather than to a field -- arriving in a third, and it means the class .2 closed was never limited to the two controls that tree stranded. THE REPAIR DIRECTION IS ALREADY DECIDED BY .2 and is not to be re-litigated: re-aim the row at the FIELD, derive the pin rather than pinning the size, and never edit MEMORY.md to suit a control. LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.26 owns the suite-wide census of this class; this leaf owns these rows and the blindness question, and must say explicitly whether it found a third instance of -2.26's class or a doctrine defect, because those go to different places. IT MAY NOT weaken any assertion to make a row pass, and it MAY NOT close on the count returning to 20/20 -- the sweep's own stable-count-moved-set is the reason.`
  Verification: `pending`
  Commit: `pending`

- ID: `WORK-UNIT-ID-DOMAIN-GAP.3`
  Status: `pending`
  Goal: `Repair the registry PROSE .1a's re-measurement left behind -- present-tense derivations that state the old numbers two fields above the declarations that now state the new ones, which no mode reads and no gate can see.`
  Acceptance: `THE SUBJECT IS MEASURED BEFORE IT IS REPAIRED, because two fields are what a reader happened to SEE and the CLASS is what matters (0066 (f)). .1a re-measured KNOWLEDGE_MAP.md's answer-key p90 from 14 to 13, which correctly moved multiplicand and health_target and did NOT move the two fields that derive them: root_view.per_fact.derivation still ends -- Target lines = 1 x 14 = 14; bytes = 14 x 384 = 5,376 -- against the declared lines 13 and bytes 4,992 two fields below it, and multiplicand_derivation still reads -- 146 facts: min 4, median 10, mean 9.8, p90 14, max 21 -- against a re-measurement through the mode's own answer_keys_p90 of 200 facts, min 4, median 10, mean 9.6, p90 13, max 26. THIS IS DOCTRINE_ENFORCEMENT.md section 9's NAMED BLIND SPOT arriving in the registry rather than in layer-C prose: --operations re-derives the number and never reads the sentence, so the declaration is right and the sentence beside it is wrong, indefinitely and silently, under a fully green driver. FIRST THE CENSUS, THEN THE REPAIR: enumerate every registry field whose text RESTATES a number some mode re-derives and report which ones currently DISAGREE -- the list is the product, never a percentage. THE REPAIR IS PER FIELD AND THE TWO SHAPES ARE NOT THE SAME: a PRESENT-TENSE derivation of a live number is corrected in place, because it is the derivation OF the declaration beside it; a DATED account of a past measurement is corrected ADDITIVELY or not at all (0056), and transition_debt.note -- After -2.5a, 0 of 158 facts exceed the 5,376 B per-fact budget -- is the second kind and MUST NOT be rewritten. IT MAY NOT move a declared number, re-pin anything, or mint a gate: the honest claim is that prose is ungated here BY CONSTRUCTION (0054 (d), 0075), and a predicate over a sentence is exactly what 0075 refused on measurement -- 3 fires over 18 claims, 1 real, and opposite verdicts on two verbatim copies of one sentence. WHETHER AN INSTRUMENT IS WARRANTED IS THIS LEAF'S SECOND PRODUCT, decided from the census's own cry-wolf count and never in advance.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `WORK-UNIT-ID-DOMAIN-GAP.1a` | `done` | **Done `2026-08-27` — [`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md).** 19 `<TREE>.0` subjects exist and **5 resolve**, so direction (a) is what the practice converged on. Names the segment grammar that closes class 3 — a leading digit rejects **1 of 691** governed-era subjects and it is the defect itself — and rules on the nodeless tree. |
| 2 | `WORK-UNIT-ID-DOMAIN-GAP.1b` | `done` | **Done `2026-08-27` — the pinned residue is `17` → `1`.** Declare the registration nodes, then re-pin `authority_grandfathered` **downward** in the same commit, which `--authority` forces rather than permits. |
| 3 | `WORK-UNIT-ID-DOMAIN-GAP.1c` | `done` | **Done `2026-08-27` — the mechanism.** The tightened hook pattern and a per-file zero-node assertion, each negative-controlled, so `.1a`'s ruling is a check and not a suggestion. |
| 4 | `WORK-UNIT-ID-DOMAIN-GAP.2` | `done` | **Done `2026-08-28` — five rows re-aimed off the values they pinned.** Both controls GREEN (38/0 and 25/0) and `sweep_controls.py` back to **5 RED, none of them this tree's**. Every anchor now matches the **field**; proved by experiment to match once on the live tree *and* once after a simulated future re-pin, where all four old literals match zero. |
| 5 | `WORK-UNIT-ID-DOMAIN-GAP.3` | `pending` | **Next — the same re-measurement's other residue, and nothing can see this one.** `.1a` moved `multiplicand` and `health_target` and left the two fields that *derive* them stating `p90 14` / `5,376` / `146 facts`. `--operations` re-derives the number and never reads the sentence, so this is `DOCTRINE_ENFORCEMENT.md` §9's named blind spot inside the registry. Census the class before repairing the two instances. |
| 6 | `WORK-UNIT-ID-DOMAIN-GAP.4` | `pending` | **Found by re-running the producers, not by re-reading them.** `control_memory_sections.sh` reported **20 rows / 3 failed** both before and after this session's edits — a stable count over a **moved set** (`F1,F2,H2` → `F1,F2,H3`). `F1`/`F2` are pre-existing and say *expected fires, observed silent*, which may mean `MEMORY-ARCH` has stopped asserting a rule; `H2`/`H3` flipped because an ordinary `MEMORY.md` update moved the file against its pin — `.2`'s coupling, in a third control. |
| — | `WORK-UNIT-ID-DOMAIN-GAP.1` | `done` | **Split `2026-08-27`, all three children done.** Ruling, repair and mechanism are reviewable independently, and the repair cannot land before the rule that authorizes it. |

## Decisions

- `2026-08-13`: Registered from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2` rather than
  fixed inside it. That leaf's product is a **classification**; this is a defect in the
  **id scheme** it happened to expose, and `0041`'s *a defect is only handled if a
  task-tree owns it* makes registering it the required move, not an optional one.
- `2026-08-13`: The 17 are **pinned, not forgiven**. The alternative — softening the
  resolution leg — would have made this repository's one measured statement about
  per-change authority decorative on the day it first found something.

## Open Questions

- Is a task file with **zero** declared `- ID:` nodes legal? `RESUME-POINTER-CONTRACT.md`
  is one, `docs/TASK_TREE_INDEX.md` reports it as `0` nodes, and its own commit subjects
  therefore resolve against nothing. Owner: this tree's `.1`. It does not block the
  frontier — class 1 is the live one.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-28` | `WORK-UNIT-ID-DOMAIN-GAP.2` | **Reproduce, re-aim, then prove the re-aim against the NEXT re-pin rather than this one.** Both controls run before the edit and after it; an in-memory rewrite of the registry simulating a future re-pin, with every anchor re-counted on both texts; the two new floors called directly on live, lookalike-prone, absent and misshapen inputs; `python3 scripts/sweep_controls.py`; `bash scripts/check_doctrines.sh`. | **Both GREEN, and the staleness is gone as a property rather than as a fix.** Before: `33/3` and `22/2`, every failing row *the mutation never landed*. After: **38 rows 0 failed** and **25 rows 0 failed**. All four re-aimed anchors match **1** site on the live tree **and 1** after a simulated re-pin; all four old literals match **0** on both. The floors refuse a 32-site anchor and a 0-site one, and refuse an empty, commit-less or non-integer pin read. **`G6`'s halves are now conjoined** — under a semicolon perl's `eval` returns only the last count, so a half-landed mutation read as a PASS; it now reaches `negative_control.sh` as `exit 9`. Three near-miss rows added (`E2`, `G4b`, `G6b`), all length-preserving. `sweep_controls.py`: 64 executables, **5 RED**, both of these **GREEN**, `0` left the tree dirty / broken / no-run / disagreeing. All 12 doctrines PASS. **No declaration moved** — the pin and the multiplicand are correct and were not touched. |
| `2026-08-27` | `WORK-UNIT-ID-DOMAIN-GAP.1c` | **Gate both classes, then control the gate against the live corpus before any fixture.** `python3 scripts/control_commit_msg_pattern.py` (14 rows, two carriers each); `python3 scripts/frontier_integrity.py --self-test` and its live run; `python3 scripts/live_doc_inventory.py --authority`; `bash scripts/check_enumeration_parity.sh`; `bash scripts/check_doctrines.sh`. | **Both closed, and the control's first run failed on my fixtures rather than on the gate.** The segment class is now a leading **digit**, read out of the hook by `_hook_subject_pattern` so the shape gate and the resolution leg cannot fork; a zero-node task file is a `no-nodes` violation, which the corpus-wide floor structurally could not see. Corpus floor: **692** governed-era subjects accepted, **1** rejected, **0** outside the pinned set. `C12` relaxes the digit back out and the filename is accepted again, so the digit is load-bearing. **`C9b` and `C10b` are kept as rows because they were my errors**: an unspaced colon and a one-letter tree were rejected *before* this leaf, and a control that does not separate inherited from gained credits the change with the wrong property. `frontier_integrity.py --self-test` **32 rows, 0 failed**. All 12 doctrines PASS — red once on `docs/toolbox/` `index_entries` 87 → 88, which this leaf's own record moved. |
| `2026-08-27` | `WORK-UNIT-ID-DOMAIN-GAP.1b` | **Declare the nodes the landed subjects already named, then let the gate force the re-pin.** `live_doc_inventory.era_unresolvable` before and after; `python3 scripts/live_doc_inventory.py --authority`; `scripts/frontier_integrity.py`; `scripts/gen_task_index.py`; `bash scripts/check_enumeration_parity.sh`; `bash scripts/check_doctrines.sh`. | **`17 → 1`, and the one that stays is the one no node can reach.** Six trees gained their `.0` registration node and `RESUME-POINTER-CONTRACT.md` gained the `## Task Tree` section it never had — **1,080 → 1,089** node records, **0** existing statuses changed, **0** sealed files touched. The pin was re-derived from its own declared `digest_input`, not hand-edited, and the `reason` field's *"repairing them would mean rewriting history"* is corrected in [`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(d) plus a new additive `repaired` field rather than by rewriting the landed sentence ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)). **The containment checker caught the hand edit**: the registry left its declared canonical form and was re-serialized. All 12 doctrines PASS. |
| `2026-08-27` | `WORK-UNIT-ID-DOMAIN-GAP.1a` | **Re-derive the three classes, then sweep the candidate grammar over the whole governed era before writing it down.** `live_doc_inventory.era_unresolvable` / `task_leaf_ids` / `_hook_era`; a `git log` sweep of the live and the tightened commit-subject patterns over every governed-era subject; `frontier_integrity.py`; `index_frontier_agreement.py`; `knowledge-map/scripts/check_knowledge_map.sh`; `bash scripts/check_doctrines.sh`. | **The practice had already chosen, and the grammar is exact.** 19 `<TREE>.0` subjects, **5 resolving** across **4** trees that declare the node; the pinned set is exactly the **17** the mode derives, so nothing drifted. The tightened pattern — a segment must start with a **digit** — accepts **690** of the era's subjects against the live pattern's **691**, and the one it rejects is `MEMORY.md — …`, the class-3 defect itself: **1 of 1** true positive, **0 of 690** cry-wolf. **1,075 of 1,077** declared ids match the grammar; the two that do not are historical and may not be renumbered, which is why `.1c` gates the subject rather than the node id. All 12 doctrines PASS — **red first** on three derived declarations this slice moved (`docs/decisions/` `index_entries` 105 → 106, and `KNOWLEDGE_MAP.md`'s re-measured answer-key p90 **14 → 13** with its dependent target), each repaired by re-derivation. No pin moved; no check changed. |
| `2026-08-13` | `WORK-UNIT-ID-DOMAIN-GAP` | Registered only; the finding itself is measured and recorded in `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2`'s Verification Log and pinned in `docs/live-doc-registry.json`. | `registered` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `WORK-UNIT-ID-DOMAIN-GAP.2` | `WORK-UNIT-ID-DOMAIN-GAP.2 — a row against a ratchet may not pin the ratchet's value` | The controls only. No declaration moved; `.3` owns the prose the same re-measurement stranded. |
| `WORK-UNIT-ID-DOMAIN-GAP.1c` | `WORK-UNIT-ID-DOMAIN-GAP.1c — a segment starts with a digit, and a task file declares a node` | Closes `.1` and the tree. |
| `WORK-UNIT-ID-DOMAIN-GAP.1b` | `WORK-UNIT-ID-DOMAIN-GAP.1b — seventeen to one, forward, with no history rewritten` | The repair only; the shape gate is `.1c`. |
| `WORK-UNIT-ID-DOMAIN-GAP.1a` | `WORK-UNIT-ID-DOMAIN-GAP.1a — a registration is a node, and a segment starts with a digit` | The ruling only; the repair and the gate are `.1b` / `.1c`. |
| `WORK-UNIT-ID-DOMAIN-GAP` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2 — …` | Registered inside the leaf that found it, so this tree costs no new work-unit id — which is the very defect it owns. |

## Changelog

- `2026-08-28`: **`.4` registered on re-verification, and it corrects the emphasis of `.2`'s own report.**
  Asked whether the findings were stood behind, I re-ran the producers instead of re-reading them, and
  `control_memory_sections.sh` — one of the sweep's five pre-existing REDs — had the **same failure count over a
  different failure set**. Two of its rows say *expected fires, observed silent*, which is the possibility that a
  registered doctrine has gone quiet while reporting PASS, and `.4` must settle that before anything else. The
  other two flipped because `MEMORY.md` is rewritten by every compliant commit — `.2`'s coupling, in a third
  control, which means that class was never limited to the two controls this tree stranded.
- `2026-08-28`: `.2` re-aimed the five stranded rows and the tree gained `.3`. **The rule
  the leaf leaves behind is one sentence: a row against a ratchet may not pin the ratchet's
  value.** `authority_grandfathered` exists to shrink and the answer-key p90 is re-measured
  every run, so every literal a control took out of either was coupled to the next repair —
  which is why one commit stranded five rows across two files. They now match on the
  **field** and derive every replacement, proved against a *simulated future re-pin* rather
  than against the one that just happened. **`.3` is registered rather than noted** (`0041`):
  the same re-measurement left `root_view.per_fact.derivation` and `multiplicand_derivation`
  stating `p90 14` / `5,376` / `146 facts` beside declarations that now read `13` / `4,992`,
  and no mode reads a sentence — `DOCTRINE_ENFORCEMENT.md` §9's named blind spot, in the
  registry.
- `2026-08-27`: **REOPENED — `done` → `active`.** A `sweep_controls.py` run after the
  tree closed found `control_authority_declarations.sh` and `control_operation_declarations.sh`
  RED, both **green at `763f77f`** and both stranded by *this tree's own* declaration changes:
  their rows substitute literals that `.1b`'s re-pin and `.1a`'s multiplicand move took away.
  Registered as `.2` rather than noted, per `0041` — a defect is only handled once a leaf owns
  it. The declarations are correct; the controls are stale.
- `2026-08-27`: `.1c` gated both classes and the tree is **`done`**. The shape gate
  rejects a segment starting with a letter, a nodeless task file is a `frontier_integrity.py`
  violation, and `scripts/control_commit_msg_pattern.py` proves both directions against the
  hook itself as well as against the extracted pattern. The one surviving pinned commit is
  unrepairable by construction and its class can no longer recur.
- `2026-08-27`: `.1b` repaired the residue **forward**: `17 → 1`. Segment `0` is now a
  legal node, so six trees declare the registration node their commits already named, and the
  one nodeless task file declares the section the contract always required. The survivor,
  `MEMORY.md`, names no tree and is unrepairable by construction — `.1c` rejects the shape.
- `2026-08-27`: `.1` **split** into `.1a` (rule) / `.1b` (repair) / `.1c` (gate);
  tree `proposed` → `active`. `.1a` landed
  [`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md):
  `<TREE>.0` is the reserved registration segment, an id segment must start with a digit,
  and a nodeless task file was already non-compliant. The **Open Question** above is
  answered — a task file must declare at least one node — and `.1b` repairs the one
  live instance forward.
- `2026-08-13`: Created task tree from the `.16b2` finding.
