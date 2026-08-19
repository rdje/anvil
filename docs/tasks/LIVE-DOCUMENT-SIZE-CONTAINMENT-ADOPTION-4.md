# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4: the containment adoption, continued past a third part that ran out of room — and this time the trigger was read in the commit that crossed it

## Metadata

- Tree ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`
- Status: `active`
- Roadmap lane: Workflow / doctrine adoption — live-document containment
- Created: `2026-08-19`
- Last updated: `2026-08-19`
- Owner: repo-local workflow — opened under
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) and
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md), which settle
  the trigger and what a rollover does with open work. **This is the fourth execution of a settled
  operation, so it mints no rule and opens no decision record.**
- Continues: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3` — sealed `2026-08-19` at **0.5 ordinary
  updates of headroom** (9,965 B under the frozen 585,728 B per-part ceiling, against that part's
  own 20,224 B measured quantum) by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1`. That file stays a **live**
  member of `docs/tasks/` and the authority for everything it records: 84 node records, its
  Verification and Commit logs, and the frozen `## Current Frontier` its 39 open leaves were adopted
  from. Read it for any `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.*` id — this tree continues the work, it
  does not restate or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

**THE TRIGGER WAS READ IN THE COMMIT THAT CROSSED IT, WHICH IS THE ONE THING THE PREDECESSOR'S OWN
ROLLOVER COULD NOT SAY.** `-3.1` opened by recording that its trigger had fired *one commit after*
it was crossed, with every doctrine green, because the rollover trigger is an **instrument and not a
gate** (`limits.per_part.rollover.not_gated`). This time `-3.4c2` ran
`scripts/task_part_pressure_probe.py` on its own resulting tree and reported **1.2 → 0.5
transactions** inside the commit that spent them. Nothing new enforces that; a practice held once is
not a mechanism, and the gap `-3.36` owns is unchanged. It is recorded because the difference is
observable and the class is not closed.

## Goal

Continue the live-document size-containment adoption in a part that has room to record it, and
perform the boundary move that gets it there: seal
[`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3`](LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md) inside
its remaining 9,965 B, adopt its **39 open leaves**, and carry the adoption's unfinished mandate —
the four containment requirements `DEVELOPMENT_NOTES.md` still owes, the per-part debts, the
unrouted surfaces, the controls that have never been proved to fire — to completion under ids this
tree can write against.

## Non-Goals

- Restating, summarizing or re-deriving anything the predecessor recorded. Its 84 node records, its
  Verification Log and its Commit Log stay authoritative and stay resolvable, there and in
  [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be the shadow
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by deletion
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md),
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)).
- Re-deciding the rollover rule. `0062` set the trigger and `0064` settled adoption; this tree
  executes them. A fourth execution that mints a fifth record would be the second mechanism
  `feedback_full_factorization` forbids.
- Repairing anything inside the sealed predecessor. It is immutable
  ([`0038`](../decisions/0038-changes-md-position-repair-by-pointer.md),
  [`0031`](../decisions/0031-ssd-volume-exclusivity.md), and the doctrine's own *"a mutable
  sealed/frozen unit"* fail item).
- Changing any node status in the predecessor, including the two containers left `active` with every
  descendant closed — `-3.11` and `-3.46`
  ([`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(c)).

## Acceptance Criteria

- The predecessor is `sealed`, links to this tree in both directions, and its resulting size is at
  or below the frozen 585,728 B ceiling — no breach, declared or otherwise.
- Every one of the predecessor's 39 open leaves is either adopted under an id of this tree or
  explicitly closed with a reason; the mapping is complete and 1:1 in the direction it claims.
- `scripts/check_doctrines.sh` passes on all 12 registered doctrines, and `ENUMERATION-PARITY` holds
  all three index pairs exact in both directions.
- The adoption's own remaining mandate is carried to completion under this tree's ids, to the
  standard the three predecessors set: measurement before rule, control before claim, honest limit
  stated rather than discovered.

## Task Tree

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`
  Status: `active`
  Goal: `Complete the live-document size-containment adoption from a part with room to record it.`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1`, and the 39 leaves adopted from the sealed predecessor.

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1`
  Status: `done`
  Goal: `Perform the atomic rollover the predecessor can no longer afford: seal LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3 inside its 9,965 B of headroom, link both directions, and adopt its 39 open leaves under this tree's ids.`
  Acceptance: `THE TRIGGER IS MEASURED AND THE RULE IS ALREADY SETTLED, so this leaf executes rather than decides -- the FOURTH execution of one operation, which mints no fifth record. scripts/task_part_pressure_probe.py read the predecessor at 575,763 B / 9,965 B headroom / 20,224 B own quantum = 0.5 transactions against a rollover-required threshold of 1 and a warning threshold of 2, both READ from docs/live-doc-registry.json and never typed; scripts/rollover_minimal_cost_probe.py read the mandatory in-part write at 59 B and returned FITS. 0062 set the trigger, 0064 settled adoption. WHAT THIS LEAF WRITES INTO THE SEALED PART, AND NOTHING ELSE: the status value, the successor field, and a reader-safety clause on that same line, because the retained ## Current Frontier keeps 38 ordered pending rows that frontier_integrity.py is silent on by design (it asserts single-valuedness and node agreement, never liveness). Every byte beyond those is prose that belongs HERE, where there is room: the asymmetry IS the rule (0064 (c)). ONE REPAIR PRECEDES THE SEAL AND IT IS THE LAST MOMENT IT IS LEGAL: -3.4c was split into three children at -3.4c and never given the `Children:` field docs/TASK_TREE.md's Node Rules require of a container -- a gap nothing gates (frontier_integrity.py asserts orders and node agreement, not container shape). After the seal the part is immutable and the defect would be frozen into it, so it is repaired in the same commit, BEFORE the status changes, and the fact that no check found it is recorded rather than left implicit. THE ADOPTION IS 39 ROWS, NOT 44: the part has 84 nodes, 44 open, of which 5 are CONTAINERS that need no successor id at all -- the tree root, -3.4, -3.4c, -3.11 and -3.46. Ids are assigned in the PREDECESSOR'S OWN FRONTIER ORDER so the priority it recorded survives the move and is re-derivable rather than re-chosen; each names the id it continues; no Goal is re-authored and no Acceptance is copied (0033, 0064 (b)). NO LEAF QUALIFIES FOR CLOSURE-INSTEAD-OF-ADOPTION AND THAT IS A MEASURED RESULT RATHER THAN A SKIPPED QUESTION: a leaf is closed with its reason only if that reason DIED with the predecessor, and every one of the 39 is about another surface -- the registry, the ledger, ROADMAP.md, docs/decisions/, docs/knowledge/, the book, the generators, the controls. -4.2 (ex -3.4c3) is the sharpest test of that rule and passes it: its subject is a negative control over an artifact that now exists in the tree, not over anything the seal freezes. TWO CONTAINERS ARE LEFT `active` WITH EVERY DESCENDANT CLOSED -- -3.11 and -3.46 -- and that is 0062 (c) held to rather than an oversight: changing a node status in the part being sealed is forbidden, and the alternative (closing them first) would spend the part's last transaction on bookkeeping. They are named here so a reader does not read them as open work this tree dropped. THE INDEX ROWS MOVE IN THE SAME COMMIT: the predecessor's row DEPARTS docs/TASK_TREE.md on reaching a terminal status (the table holds OPEN trees only) and this tree's row lands. Regenerate docs/TASK_TREE_INDEX.md and its shards with scripts/gen_task_index.py; do not hand-edit them. WHAT IT MAY NOT DO: it may not raise or re-derive a ceiling (-3.17's subject); may not delete or rewrite a landed byte of the predecessor (0038, 0031) -- the `Children:` repair above ADDS a missing required field and rewrites nothing; may not change a node status there beyond the tree's own seal (0062 (c)); and may not claim the seal repays anything, since it FREEZES the bytes rather than removing them (0061 (a)). ATOMIC: one commit, or a durable state exposes half a move.`
  Verification: `DONE 2026-08-19 -- the FOURTH execution of a settled operation, inside the bound its predecessor had left. WHAT WAS WRITTEN INTO THE SEALED PART, AND NOTHING ELSE: the status value (active -> sealed, +0 B, both words six characters), one `- Successor:` line carrying a reader-safety clause, and the `Children:` repair below. MEASURED AT THE RESULT, not at the intent: the part goes 576,397 -> 576,750 B against the frozen 585,728 B ceiling, +353 B, headroom 9,331 -> 8,978 B. NO BREACH, and no ceiling was raised, re-derived or approached from above. The pressure probe now reads the part `sealed` rather than ROLLOVER, and rollover-required goes 1 -> 0 of 95 parts. THE REPAIR THAT HAD TO PRECEDE THE SEAL, AND THE GAP IT EXPOSES: -3.4c was split into three children and never given the `Children:` field docs/TASK_TREE.md's Node Rules require of a container. NOTHING GATES THAT -- frontier_integrity.py asserts order single-valuedness and node agreement, and its 0-violation run three commits in a row was silent on a container that names no children. It was found by DERIVING the adoption set (open nodes minus containers) and getting 40 leaves where the frontier table accounts for 39; the discrepancy was the missing field, not a missing row. Repaired in this commit, BEFORE the status changed, because after the seal the part is immutable and the defect would have been frozen into it. The gap itself is real and stays open: no check reads container shape. THE ADOPTION IS 39 ROWS AND ZERO CLOSURES, and the zero is a measured result rather than a skipped question. The part holds 84 node records, 44 open, of which 5 are containers needing no successor id (the tree root, -3.4, -3.4c, -3.11, -3.46). A leaf qualifies for closure-instead-of-adoption only if its reason to exist DIED with the predecessor; every one of the 39 is about another surface, and the sharpest test -- -4.2, ex -3.4c3, a negative control over the ledger index -- passes it, because its subject is an artifact that now exists in the tree rather than anything the seal freezes. Ids are assigned in the PREDECESSOR'S OWN FRONTIER ORDER, so the priority it recorded survives the move and is re-derivable from the sealed file rather than re-chosen here: order 5 became order 1, and the single `blocked` leaf (-3.4b -> -4.40) stays out of the ordered frontier as docs/TASK_TREE.md's Current Frontier Rules require. No Goal was re-authored and no Acceptance was copied (0033, 0064 (b)) -- each adopted node points at the id it continues. TWO CONTAINERS ARE LEFT `active` WITH EVERY DESCENDANT CLOSED -- -3.11 and -3.46 -- which is 0062 (c) held to rather than an oversight: a status change inside the part being sealed is forbidden, and closing them first would have spent the part's last transaction on bookkeeping. Named in this tree's Non-Goals so a reader does not read them as open work that was dropped. THE COLLECTION'S OWN DECLARATIONS DRIFTED BECAUSE OF THIS COMMIT AND WERE CAUGHT BY THE GATE THIS COMMIT CREATED THE DRIFT FOR -- the third consecutive commit in which -3.60's leg D fires on its own change. A 95th member moved three derived numbers in the docs/tasks/ record: navigation.index_entries 94 -> 95, per_part.multiplicand 15 -> 16, and -- because the multiplicand is a factor of the derived per-part target -- health_target.lines 358 -> 368 with implied_density_bytes_per_line 65.8 -> 64.0 and unreachable_for_floored_parts.derivation_upper_bound_bytes 137,472 -> 141,312. Every one is RE-DERIVED arithmetic rather than a raised limit: health_target.bytes is unchanged at 23,552 (both 358x65 and 368x65 round to 23 KiB), no ceiling moved, and --debt exits 0 with no baseline raised. The record's own byte count is UNCHANGED at 35,351, so its pinned record_bytes debt is untouched. WHAT IT DID NOT DO: it did not raise or re-derive a ceiling; it deleted or rewrote no landed byte of the predecessor (the `Children:` repair ADDS a required field and rewrites nothing); it changed no node status there beyond the tree's own seal; and it claims no repayment -- the seal FREEZES 576,750 B rather than removing them, and 0061 (a) applies unchanged. CHECKS: python3 scripts/task_part_pressure_probe.py before (0.5 txns, rollover-required 1 of 94) and after (sealed, rollover-required 0 of 95); python3 scripts/rollover_minimal_cost_probe.py --part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3 for the mandatory-write cost and the stranded-work list; git show HEAD:<part> | wc -c against the worktree for the exact +353 B; a derivation of the adoption set from the node records and a cross-check against the frontier table, which is what found the missing `Children:` field; python3 scripts/frontier_integrity.py 0 violations over 95 trees / 476 rows / 948 node records; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/gen_task_index.py regenerating 95 members and 948 node ids; python3 scripts/gen_dev_notes_index.py --check no drift; all six python3 scripts/live_doc_inventory.py declaration modes exit 0, each re-run after every registry edit; python3 scripts/check_live_doc_containment.py exit 0 and --self-test 54 rows / 0 failed; bash scripts/check_doctrines.sh all 12 PASS; python3 scripts/part_change_gate.py exit 0; bash scripts/check_markdown_tables.sh clean; cargo check --all-targets and cargo fmt --all --check exit 0 (no Rust touched).`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1 — the fourth seal, and a container that named no children`

### Adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3` at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2`
  Status: `done`
  Goal: `NARROWED AT -3.4c2 TO THE NEGATIVE CONTROL: the registry records and the `index` discharge landed there because two gates force them to be atomic with the artifact. What survives is the half that was always the larger one -- prove the ledger index's floors FIRE and, the half that matters more, that they stay SILENT on a near miss.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c3 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `DONE 2026-08-19. 22 ROWS, 0 FAILED, AND EVERY FLOOR SHOWN BOTH FIRING AND SILENT ON THE NEAR MISS BESIDE IT -- which is the half a control exists for, because a floor that only ever passes is indistinguishable from no floor. scripts/control_dev_notes_index.py, rung R1 wherever the carrier allows it (in-process rebinding, fabricated member sets, a fixture file), rung R2 and SAYING SO for the three rows that must edit a tracked file because the gate is a shell script reading fixed paths. The saturated-instrument guard runs FIRST and ABORTS at exit 2 if the tree is already red, so no row below can `fire` for a reason unrelated to its carrier (TOOLBOX.md section 7). THE PAIRS THAT MATTER, EACH STATED AS A PAIR RATHER THAN AS A PASS. MEMBER FLOOR: 5 members floors, 6 -- the measured minimum over all 460 revisions -- renders. DUPLICATE FLOOR: two identical headings floor, two differing by ONE CHARACTER render; the floor exists because both sides of the parity pair compare SETS, so a duplicate would collapse into one row and the gate would go silent about a member it can no longer name. PER-FILE BOUND: at 512 B the generator REFUSES rather than emitting over it, at the real bound it emits cleanly. TRIE KEY: `Design notes` and `Design Notes` share every key but the last and are separated only by the exact terminal key. FENCE MASK: a `##` inside a code fence yields exactly the two real members of a constructed fixture. PAIR 10: a fabricated row fires, a deleted row fires in the REVERSE direction, a tracked stale shard fires through --check, the file is restored byte-for-byte (SHA-256 asserted) and the restored tree passes both the gate and --check. ONE DEFECT WAS FOUND BY WRITING THE CONTROL, WHICH IS WHAT WRITING ONE IS FOR. keys_of folded every key to lower case INCLUDING the terminal one, so two headings differing only in case shared the entire sequence and would have reached the undividable floor with a message asserting they are EQUAL -- a false statement in the one place a reader would trust it. Repaired by appending the EXACT name as a second terminal key, reached only after the folded one, so grouping is unchanged wherever names already differ. Proved by python3 scripts/gen_dev_notes_index.py --check with 0 drift: the emitted set is byte-identical, which is what makes this a correctness repair to an unreachable path rather than a change of output. Rows G1/G2 are the standing proof. THE LINK ROWS CARRY THEIR OWN NEGATIVE CASE, and that is deliberate: I1 asserts the live trie ACTUALLY HAS an intermediate node (1 of 5), so I2 is reachable rather than vacuous; I2 resolves every emitted link from the file that carries it; and I3 re-renders with -3.4c2's PRE-REPAIR spelling and asserts a link that resolves nowhere. An assertion that cannot fail is not an assertion, and DOCTRINE_ENFORCEMENT.md section 9's acceptance test for any coverage-shaped check is exactly this -- delete the subject and re-run it. WHAT IT DID NOT DO: it did not leave a byte changed -- T1 compares git status --porcelain either side and every R2 carrier restores in a `finally`; it did not assert a row from prose, since every verdict is an exit code or a value comparison (TOOLBOX.md section 6's measured lesson, where four unearned PASSes came from reading rows instead of exit codes); and it minted no bound, changed no declaration and raised no baseline. CHECKS: python3 scripts/control_dev_notes_index.py 22 rows / 0 failed; python3 scripts/gen_dev_notes_index.py --check 0 drift after the keys_of repair; bash scripts/check_enumeration_parity.sh green before and after the control; bash scripts/check_doctrines.sh all 12 PASS; python3 scripts/check_live_doc_containment.py exit 0 and --self-test 54 rows / 0 failed; all six python3 scripts/live_doc_inventory.py declaration modes exit 0; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/gen_task_index.py --check no drift; python3 scripts/part_change_gate.py exit 0; bash scripts/check_markdown_tables.sh clean; cargo check --all-targets and cargo fmt --all --check exit 0 (no Rust touched).`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2 — a floor that only ever passes is indistinguishable from no floor`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3`
  Status: `active`
  Goal: `The mdBook and USER_GUIDE.md — classify, most likely maintained_reference.`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3a`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3c`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.5 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `SPLIT 2026-08-19, AND THE PREMISE WAS FALSIFIED BEFORE THE FIRST CHILD WAS WRITTEN -- twice. THE GOAL LINE THIS LEAF INHERITED IS STALE AND THE STALENESS IS THE FIRST FINDING. `The mdBook and USER_GUIDE.md -- classify, most likely maintained_reference` was written when neither was classified. Both were classified at .4b2a on 2026-08-12: book/src/ carries per_part status `declared` reusing ENUMERATION-PARITY and BOOK-LINK-TARGETS, and --authority reads it `ok` at depth 2 over 29 entries -- the mdBook half is fully discharged and nothing here touches it. What survived the compression is not what the line says. THE POPULATION IS FOURTEEN SURFACES, NOT TWO, AND IT IS DERIVED RATHER THAN GUESSED: every record whose per_part.owner resolves to this leaf. 950,387 B in total; USER_GUIDE.md is one of them and is the ONLY surface in the whole registry reading `debt`. The other thirteen were never in the goal line at all -- CODEBASE_ANALYSIS.md 296,766 B, TOOLBOX.md 197,148, docs/AGENT_INTROSPECTION_SCHEMA.md 87,553, DOCTRINE_ENFORCEMENT.md 73,039, MEMORY_ARCHITECTURE.md 23,199, COMMIT.md 22,264, CLAIM_VERIFICATION.md 20,731, LIVE_DOCUMENT_SIZE_CONTAINMENT.md 20,326, knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md 18,346, docs/TASK_TREE_README.md 9,648, knowledge-map/FAQ.md 6,054, README_POLICY.md 5,507 and knowledge-map/templates/FACT_TEMPLATE.md 1,775. THREE MEASUREMENTS DECIDE THE SPLIT AND EACH ONE REFUTES A DIFFERENT EASY ANSWER. (1) ONE NUMBER CANNOT SERVE FOURTEEN SURFACES, because their part anatomies do not resemble each other: section counts run 0 to 15 and worst-part bytes run 0 to 192,598. FACT_TEMPLATE.md declares NO `##` section at all, so a per-part limit there has no subject and `inapplicable` with a reason is the only honest verdict. TOOLBOX.md is the opposite degenerate case -- TWO sections, the worst carrying 192,598 B or 97.7 percent of the file -- which is 0091's pattern exactly: its real parts are the 11 `###` sections its own author already wrote. (2) `RE-DEPTH TO LEVEL 3` IS NOT A ONE-LINE SELECTOR CHANGE, AND THE NUMBER CAN MOVE THE WRONG WAY. live_doc_inventory._parts at heading_level N is a FLAT SCAN of `###` lines, not a nesting: a `##` line is not a boundary, so a level-3 part runs across `##` boundaries and everything before the first `###` is dropped. Measured: DOCTRINE_ENFORCEMENT.md's worst part goes 51,466 -> 58,248 B when the selector is re-depthed -- BIGGER -- while coverage falls from 96.9 to 86.6 percent of the file. USER_GUIDE.md 94.7 -> 78.7, MEMORY_ARCHITECTURE.md 83.6 -> 25.4. 0091 ruled a level-3 re-depth `inside the accumulator sections only`, which is a MIXED selector this function does not implement; that is -4.40's cost and it is stated here because this leaf measured it. (3) A PER-PART LIMIT ON CODEBASE_ANALYSIS.md WOULD GOVERN 46.2 PERCENT OF ITS BYTES, and the cause is measured rather than inferred: strip_fences blanks 158,796 B of fenced content (53.5 percent of the file), so the level-2 parts sum to 137,223 of 137,970 masked bytes -- the 747 B difference being the preamble before the first heading. The masking is correct and deliberate (a `##` inside a fence is an example, not a partition), but it means a per-part bound is not a bound on THE SURFACE wherever the surface is mostly fenced. A ruling that mints numbers without confronting that is bounding less than it claims. THREE CHILDREN, SEPARATED BY WHAT DECIDES EACH. -4.3a RULES what a part IS for this class, per surface and from each surface's own contract -- 0091's own rule, that the depth is derived from the contract and never from the number it produces, applied to a population of fourteen rather than to one file. -4.3b EXECUTES the ruling and mints only the limits it licenses. -4.3c owns USER_GUIDE.md's NAVIGATION debt -- index_depth 3 against a class target of 2, the only surface in the registry reading `debt` -- which is a different question from what a part is, informed by the ruling and not decided by it. That is docs/TASK_TREE.md's Splitting Rules bullet about a node that hides an unresolved policy choice behind implementation wording. NOTHING WAS DECIDED HERE: no registry byte moved, no limit was minted, no status changed, no ceiling, target, milestone or debt baseline was touched, and all fourteen per_part blocks stay `pending` with their owner repointed from this container to the child that can act. CHECKS: python3 scripts/live_doc_inventory.py --authority for the per-surface state, depth and per-part column; a derived enumeration of every record whose per_part.owner resolves to this leaf; live_doc_inventory.measure and ._parts at heading_level 2 and 3 over all fourteen for the anatomy and the coverage percentages; strip_fences over CODEBASE_ANALYSIS.md for the 158,796 B masked and the 747 B preamble; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/check_live_doc_containment.py exit 0 and --self-test 58 rows / 0 failed; bash scripts/check_doctrines.sh all 12 PASS.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3 — fourteen surfaces, no two alike, and half of one is inside a fence`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.4`
  Status: `pending`
  Goal: `The routing re-audit: prove no bounded surface routes overflow into an uncontained neighbour, and diff the census against .3's baseline.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.6 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.5`
  Status: `pending`
  Goal: `docs/coverage-baseline.md — past rollover on LINES, the cause being chronology inside a bounded_snapshot.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.7 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.6`
  Status: `pending`
  Goal: `Three maintained_reference surfaces have no route from README.md at all — the class's bounded-navigation clause failing.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.9 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.7`
  Status: `pending`
  Goal: `The work-unit-id gate this class's authority rests on admits an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.10 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.8`
  Status: `pending`
  Goal: `docs/decisions/ — 54 of 57 records over the contract-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.12 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.9`
  Status: `pending`
  Goal: `docs/knowledge/ — 62 of 91 fact cards over the template-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.13 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.10`
  Status: `pending`
  Goal: `docs/evidence/ — past its per-part target on the maximum-content-line axis.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.14 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.11`
  Status: `pending`
  Goal: `A fact card's reverify: leg asserts a quantity the instrument is designed to let move, so it goes false on the next ordinary commit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.15 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.12`
  Status: `pending`
  Goal: `The per-part target has one measured factor, and it drifts the target UPWARD as the collection grows — outcome (c) arriving through a factor.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.17 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.13`
  Status: `pending`
  Goal: `A control row that asserts a DEFECT expires when the defect is repaired — census the suite for rows that cannot survive their own leaf succeeding.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.18 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.14`
  Status: `pending`
  Goal: `Census docs/tasks/ for a task file carrying a DUPLICATE required-section heading, and decide whether anything watches it — the half of -2.31 that survives the seal.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.19 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.15`
  Status: `pending`
  Goal: `Register the genuinely-next leaf in the capability lanes whose own no-frontier text already NAMES its candidates — deliverable (3) of -2.30, one probe-and-pick PER LANE and not one act.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.20 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.16`
  Status: `pending`
  Goal: `The Knowledge Map trie splits a node whose ROWS exceed the bound and has no branch for an INDEX node that is too WIDE — decide whether to paginate one, and on what.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.21 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.17`
  Status: `pending`
  Goal: `Mechanize the two adjectives of maintained_reference's "bounded complete mandatory index" that nothing asserts — the index's own SIZE, and a naming predicate that passes on an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.22 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.18`
  Status: `pending`
  Goal: `A quantity whose referent is a RESOLVABLE repository object — a commit distance, a leaf id, a file — is checkable where a duration is not; classify that class and decide whether it gates.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.23 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.19`
  Status: `pending`
  Goal: `TOOLBOX section 6 makes exit 1 a BREACH and anything else THE CHECK IS BROKEN, but the floor-exit-code convention is not uniform across the instrument set — so a tripped floor can be indistinguishable from a finding, and sweep_controls.py reads it as one.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.24 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.20`
  Status: `pending`
  Goal: `The [[id]] cross-link population: repair the one truncated target, rule what a CROSS-DOMAIN [[TREE-ID]] reference is, and decide whether id resolution is gated at all.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.25 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.21`
  Status: `pending`
  Goal: `index_depth is a MINIMUM over routes, and a question-keyed index does not let the reader pick a route — rule what the class should measure, and repair it or state why not.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.26 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.22`
  Status: `pending`
  Goal: `DOCTRINE_ENFORCEMENT.md section 10 quotes a token read ceiling that was refined two months ago in the two documents that own it — census the class of superseded-measurement quotes and decide what, if anything, holds it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.27 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.23`
  Status: `pending`
  Goal: `Bring the one registry record over the derived per-record limit inside it — docs/live-doc-registry.json's task-trees record, 35,349 B against 32,768 B — without moving the limit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.28 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.24`
  Status: `pending`
  Goal: `This adoption has now consumed two full 585,728 B parts in nine days; measure whether that is the collection's normal cost or this lane's, and decide whether anything should be done about it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.29 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.25`
  Status: `pending`
  Goal: `ROADMAP.md's seven non-phase sections are 67,878 B, two owner-directed lane registers alone 52,689 B — and after -3.11b they are the MAJORITY of the file. Classify them and rule what bounds them.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.30 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.26`
  Status: `pending`
  Goal: `After 0082's shed, EIGHT of ROADMAP.md's eleven closed phases hold nothing but the KEPT class and still exceed the 2,048 B per-part target — decide whether that target is reachable for a compliant closed phase, or is 0066's class on this surface.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.31 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.27`
  Status: `pending`
  Goal: `scripts/check_doctrines.sh proves a registered check EXISTS, is EXECUTABLE and carries a SHEBANG, and nothing anywhere proves it is the check its id names — decide whether that binding is mechanizable, and if it is not, say so with the measurement.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.36 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.28`
  Status: `pending`
  Goal: `KNOWLEDGE_MAP.md's per-fact debt survives on LINES alone, against a target that is the p90 of the population it governs — and its ceiling is derived from a frozen basis 5.3x the live worst fact. Rule what that axis should be, and lower the ceiling if the ruling permits.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.40 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.29`
  Status: `pending`
  Goal: `The content-kind → canonical-home mapping exists in two hand-maintained places — README.md's `Where content goes` table and the routing hint scripts/check_readme_growth.sh emits on failure — and nothing checks them against each other. Rule which is authoritative and what happens to the other.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.45 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.30`
  Status: `pending`
  Goal: `docs/knowledge/ and ROADMAP.md each declare an allowance that EQUALS their surface's live collection p90 — the dimensional error 0085 ruled, hidden behind the by-constr tautology guard. Repair both, audit the two that match neither, and register the structural check once nothing fails it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.49 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.31`
  Status: `pending`
  Goal: `Owns the readme transition-debt record after -3.44 closed. 0084 fixed what discharges it — compliance_state() reading `ok` — so this leaf either takes README.md below its warning milestone or declares that milestone unreachable for a compliant landing page.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.47 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.32`
  Status: `pending`
  Goal: `0086 (b) derived docs/TASK_TREE.md's structural term BLIND — 7 mandated lines against a declared 2 — and 0086 (c) ruled that applying it is a reviewed act rather than the discovering leaf's. This is that act: declare fixed_lines on every record whose derivation hides a structural term in prose, and report whatever state results.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.50 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.33`
  Status: `pending`
  Goal: `Honouring the per-shard bound split one node into 64 children averaging ~350 B and took the shard set 234 -> 301 at a median of 441 B. Decide whether a one-shot split into every distinct next token is the right shape for a reader, or whether the trie needs a grouping rule.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.51 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.34`
  Status: `pending`
  Goal: `0088 rules that a transaction quantum frozen from a below-floor sample is re-derived once the sample crosses the estimator's floor, and names sample_growth_commits as the field the trigger reads. Backfill that field onto the nine measured records that lack it and land the assertion -- after deciding whether it and -3.60 are one leg or two.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.58 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.35`
  Status: `pending`
  Goal: `An invisible Unicode character can enter a tracked file — including a Tier-1 mandatory read — through an ordinary bulk prose edit, and not one of the twelve registered doctrines reads for one. Census the class, then rule gate, instrument, or declined.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.53 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.36`
  Status: `pending`
  Goal: `0084 (a) states a two-commit re-pin shape as a RULE; landed practice has now diverged from it twice, at -3.8b and at -3.55, on two different grounds and with no record narrowing it. Rule which shape binds, and where the answer is written.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.57 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.37`
  Status: `pending`
  Goal: `Leg D executes the modes check_live_doc_containment.py's class-subtraction table routes to, and NOTHING asserts that its DELEGATED_MODES tuple matches that table. A row could be added to the prose and never reach the leg, which is the same shape -3.60 just closed one level up.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.61 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.38`
  Status: `pending`
  Goal: `0089 installs the test `for every rule a check routes away, ask WHAT RUNS THE OWNER`. Applied to scripts/sweep_controls.py -- the only thing that observes a control landing RED -- the answer is nothing. Decide whether a deterministic subset can be gated, or record the refusal with its measurement.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.63 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.39`
  Status: `pending`
  Goal: `scripts/gen_task_index.py writes every index entry with the shard directory prefixed, which is correct only from the ROOT. The moment its node-id trie nests, an intermediate shard's child links will point at a directory below itself and resolve nowhere. Fix it, and decide whether anything watches emitted links at all.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.65 AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.40`
  Status: `blocked`
  Goal: `Execute -3.4a's ruling on DEVELOPMENT_NOTES.md and either discharge the five unmet containment requirements the registry declares -- current_window, seal_boundary, immutable_segments, index, archive_transition -- or re-own each one that survives, with a reason.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4b AT -4.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

### Registered at `-4.41` — the rollover's own consequence, and the field it left with nowhere to point

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.41`
  Status: `done`
  Goal: `Repoint every forward-looking owner field that names a node in the tree -4.1 just sealed, derived from the adoption pointers rather than typed, and only then register the check leg that has been a deliberate non-assertion since -3.2.`
  Acceptance: `THE SUBJECT IS MEASURED, IT IS THIS TREE'S OWN CONSEQUENCE, AND THE MEASUREMENT IS THE WHOLE REGISTRY RATHER THAN THE FIELD THAT PROMPTED IT. -4.1 sealed the predecessor; every node inside it keeps whatever status it had, because 0062 (c) forbids changing one -- so 34 forward-looking owner fields still RESOLVE and none of them can act, since a leaf cannot be completed without writing its `Verification:` into the file that owns it (COMMIT.md step 2) and that file is closed to writes. Derived, not eyeballed: a walk of the registry classifying every id-valued field, 50 in all, 35 forward-looking (`owner`, `remediation_owner`) and 15 historical (`pinned_by_leaf`, which records a PAST act and correctly points into a sealed tree forever). THE MAPPING IS DERIVED FROM THE TREE, NEVER FROM A LIST TYPED HERE: each adopted node's Acceptance carries `ADOPTED FROM <predecessor id> AT -4.1`, so the repointing is re-runnable and checkable against the file rather than against a session's scratch. A -3 id with NO adopted successor is a FINDING and not a lookup miss -- it means a container, or a leaf nobody carried -- and it is ruled in writing rather than papered over. ONE FIELD MUST NOT MOVE AND THE CHECK MUST NOT MOVE IT: DEVELOPMENT_NOTES.md's containment.index.previously.owner records who owned the requirement WHILE IT WAS UNMET (-3.4c2, 0056's shape). It is history, its target is a container with no successor, and repointing it would falsify the record it preserves. THE GATE LANDS ONLY AFTER THE POPULATION IS ZERO, AND THAT ORDER IS THE ARGUMENT. check_live_doc_containment.owner_verdict's docstring has recorded this class as a DELIBERATE non-assertion since -3.2, on a real ground: at 42+ live fields it would have fired on a majority of the registry and been deleted as cry-wolf, which is what happened to frontier_integrity.py's fifth assertion at -2.28. Repoint first, measure the live population at zero, then register -- a check that lands red cannot be registered (-3.4's own rule). IT MAY NOT: change a `pinned_by_leaf` or any other historical field; invent an owner for a field whose target has no successor (register a leaf instead, which is a decision and not a lookup); widen the predicate to node statuses, which owner_verdict already covers and which would be the second mechanism feedback_full_factorization forbids; or raise any ceiling, target, milestone or debt baseline -- an owner field is not a limit. VERIFY AT THE RESULT: the leg shown FIRING on the live tree BEFORE the repoint and SILENT after; the population re-derived at 0 by the same walk that measured 34; new --self-test rows proving the leg fires on a constructed sealed-tree owner and stays silent on an open one; python3 scripts/check_live_doc_containment.py exit 0 and --self-test 0 failed; all six python3 scripts/live_doc_inventory.py declaration modes exit 0; bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `DONE 2026-08-19. 33 FIELDS REPOINTED, 1 DELIBERATELY LEFT, 1 WITH NOWHERE TO POINT AND THEREFORE A NEW LEAF, AND THE LIVE POPULATION RE-DERIVED AT ZERO. The registry walk classifies 50 id-valued fields: 35 forward-looking (`owner`, `remediation_owner`) and 15 historical (`pinned_by_leaf`, which records a PAST act and correctly points into a sealed tree forever). 34 of the 35 named a node in the tree -4.1 sealed one commit earlier. Every one still RESOLVED and every one was non-terminal, which is exactly why no gate saw them: 0062 (c) forbids changing a node status inside the part being sealed, so a rollover makes work unownable WITHOUT CHANGING A SINGLE STATUS. THE MAPPING IS DERIVED FROM THE TREE AND NOT FROM SESSION SCRATCH: each adopted node's Acceptance carries `ADOPTED FROM <predecessor id> AT -4.1`, so the 39 pairs are re-derivable by anyone at any later revision. 15 of the 33 were `-3.5` (the mdBook/USER_GUIDE classify leaf, named as the `per_part` owner of every monolith awaiting a partition) and 5 were `-3.4b`. THE ONE FIELD THAT MUST NOT MOVE DID NOT: DEVELOPMENT_NOTES.md's containment.index.previously.owner records who owned that requirement WHILE IT WAS UNMET (-3.4c2, 0056's shape). Its target is a CONTAINER with no successor, so a blind repoint would have failed loudly rather than silently -- but the reason it is excluded is that it is history, not that the lookup misses. THE ONE FIELD WITH NOWHERE TO POINT IS A FINDING AND TOOK A LEAF: docs/TASK_TREE.md's transition_debt named -3.46, a container whose two children both closed (0085, 0086), so it was never adopted. Worse, the pointing was already wrong before the seal -- -3.46's subject was what a health target MEANS, not this surface's SIZE, so it named the leaf that RULED rather than one that could REDUCE. That surface reads 331 lines / 17,416 B against a 315 / 17,280 rollover_required milestone: `rollover` on both axes, inside its 368 / 20,480 ceiling. Registered as -4.42 with the duplicate-proof-before-removal shape rule 5 requires, and the field points there. THE GATE LANDED ONLY AFTER THE POPULATION WAS ZERO, AND THE ORDER IS THE ARGUMENT RATHER THAN A SEQUENCE. owner_verdict's docstring has recorded this class as a DELIBERATE non-assertion since -3.2 on a real ground -- at 42+ live fields it would have fired on a majority of the registry and been deleted as cry-wolf, which is what happened to frontier_integrity.py's fifth assertion at -2.28. The leg was shown FIRING on the live tree before the repoint (12 named UNOWNED breaches) and SILENT after, with the population re-derived at 0 by the same walk that measured 34. A check that lands red cannot be registered; one registered on an empty population cannot cry wolf. A NODE STATUS CANNOT SEE THIS, SO THE READER IS A SECOND ONE AND SAYS WHY: sealed_trees() reads each task file's METADATA `- Status:`, because a rollover writes `sealed` there and may touch no node inside. Measured: both -ADOPTION-2 and -ADOPTION-3 declare `sealed` in Metadata while their root node records still read `active`. Four trees are sealed today. THE LEG COVERS TWO FIELDS NOTHING HAD EVER READ, and both are stated rather than left to be discovered. A `pending` per_part limit names the leaf that will mint it and neither existing owner_verdict call site reached it -- one covers a transition_debt, the other an `unmet` containment requirement, and a per-part limit is neither. And the CONTROL PLANE's own debt owner was asked only `does the id exist`, never `can it act`, an asymmetry rather than a design: check_registry now calls the same helper, so the two halves cannot come to disagree about what an unownable owner is. Both readers are read ONCE in run() and passed to both halves for the same reason. FOUR SELF-TEST ROWS, EACH A PAIR OR IT PROVES NOTHING: C13a a surface debt owner in a constructed SEALED tree fires; C13b the SAME shape in an OPEN tree is silent, which is what makes the verdict the tree rather than the field; C13c the per_part owner nothing read before; C13d the control plane's own. The fixture node is `pending` on purpose -- the whole point is an owner that looks OPEN and cannot act, so a row over a `done` one would be testing TERMINAL_STATUSES instead. Suite 54 -> 58 rows, 0 failed. TWO PUBLISHED CLAIMS IN TOOLBOX.md SECTION 10 WENT FALSE AND ARE CORRECTED WHERE THEY LANDED. Its honest-limits sentence said an owner in a sealed tree is deliberately unasserted -- true until this leaf, and now replaced by the limit that was CLOSED plus the order that allowed it. And its `49 rung-R1 --self-test rows` was ALREADY STALE before this leaf touched anything: the suite ran 54. The corrected sentence publishes only what was measured -- 58 now, 54 before, and the 49 named as stale -- rather than attributing the other five to leaves this run did not verify. WHAT IT DID NOT DO: it changed no `pinned_by_leaf` or other historical field; invented no owner for the orphan (a leaf is a decision, a lookup is not); widened no predicate to node statuses, which owner_verdict already covered; and raised no ceiling, target, milestone or debt baseline -- an owner field is not a limit, and --debt exits 0 with none moved. CHECKS: the classification walk over the registry (50 id fields, 35 forward, 15 historical, 34 in a sealed tree) run before and after, the second reading 0; python3 scripts/check_live_doc_containment.py exit 1 with 12 named UNOWNED breaches BEFORE the repoint and exit 0 after -- both directions recorded; --self-test 58 rows / 0 failed; all six python3 scripts/live_doc_inventory.py declaration modes exit 0; bash scripts/check_doctrines.sh all 12 PASS; python3 scripts/frontier_integrity.py 0 violations over 95 trees; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/gen_task_index.py regenerating 95 members / 950 node ids; python3 scripts/gen_dev_notes_index.py --check no drift; python3 scripts/part_change_gate.py exit 0; bash scripts/check_markdown_tables.sh clean; cargo check --all-targets and cargo fmt --all --check exit 0 (no Rust touched).`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.41 — a seal makes work unownable without changing a single status`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.42`
  Status: `pending`
  Goal: `docs/TASK_TREE.md is at rollover on both its line and byte axes and its remediation was owned by a container that can never act. Own the next reduction, proved as a duplicate before a byte moves.`
  Acceptance: `REGISTERED AT -4.41 BECAUSE ITS REPOINTING FOUND A FIELD WITH NOWHERE TO POINT, which is a finding rather than a lookup miss. docs/TASK_TREE.md's transition_debt named -3.46 as its remediation_owner; -3.46 is a CONTAINER whose two children both closed (0085, 0086), so it was never adopted and there is no successor id to repoint to. Worse, the pointing was wrong before the seal: -3.46's subject was what a health target MEANS and how an allowance is measured, not this surface's SIZE, so it named the leaf that RULED rather than a leaf that could REDUCE. THE DEBT IS LIVE AND MEASURED: docs/TASK_TREE.md reads 331 lines / 17,416 B / 338 B widest against a 315 / 17,280 / 384 health target, a 273 / 15,007 warning milestone and a 315 / 17,280 rollover_required milestone -- `rollover` on BOTH the line and the byte axis, inside a 368 / 20,480 / 768 ceiling. It is not a ceiling breach and must not be reported as one: a surface past a milestone is compliant while its remediation is OWNED, which is exactly what this leaf supplies. RE-CONFIRM BEFORE ACTING: these figures move with every tree opened, closed or re-worded, and every predecessor leaf that re-ran its own first measurement falsified something. WHAT IT OWES: the NEXT reduction operation, chosen on a measurement rather than on taste. -3.39's shape is the worked precedent -- prove a duplicate, then remove it with a link -- and rule 5 forbids removing anything not PROVED duplicate in a richer canonical source. scripts/task_tree_index_recoverability_probe.py exists for exactly this proof and measured 0.0 percent residue over 20 rows before -2.27's removal, so a third consumer of it is the established act. THE ROW CONTRACT IS THE CONSTRAINT AND 0042/0069 SET IT: two cells, one frontier, at most one clause saying why, 384 B per row -- the ORDER is this table's only unique content, so a reduction may not delete the thing the table is for. IT MAY NOT: raise the target, the ceiling or the pinned baseline (a baseline ratchets DOWN only); remove a row for an OPEN tree, since the table's contract is the live window; or re-pin the baseline without measuring on the RESULTING tree of the commit that re-pins, which is the fixpoint rule -3.48 and .5b both had to hold to. VERIFY AT THE RESULT: the duplicate proved by a re-runnable probe before a byte moves; the surface re-measured on the resulting tree; python3 scripts/live_doc_inventory.py --debt exit 0 with no baseline raised; python3 scripts/check_live_doc_containment.py exit 0; bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `pending`
  Commit: `pending`

### Split from `-4.3` at `-4.3` — what a part is, minting it, and the one surface in `debt`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3a`
  Status: `pending`
  Goal: `RULE what a part is for a maintained_reference singleton, per surface and from each surface's own contract, over the fourteen this leaf owns -- and answer the two measured obstacles: a level-3 selector that is a flat scan, and a level-2 partition that covers 46.2 percent of one surface's bytes.`
  Acceptance: `THE SUBJECT IS FOURTEEN SURFACES AND THE ANATOMY IS ALREADY MEASURED -- this leaf INHERITS EVIDENCE from -4.3's split Verification rather than a starting point, and RE-CONFIRMS IT AT THE COMMIT THAT RULES, because it is days old by then and every predecessor leaf that re-ran its own first measurement falsified something. THE QUESTION IS WHAT A PART IS FOR A `maintained_reference` SINGLETON, and the doctrine gives the shape rather than the number: `Require fixed per-part limits, a complete mandatory index with its own line/byte bounds, bounded direct navigation`. 0091 gives the method and it is the one that must be applied: the depth is derived from each class's CONTRACT, never from the number it produces, and before minting an operation to bound a part one measures whether the part is already partitioned below the depth the selector reads. THREE OUTCOMES ARE ADMISSIBLE PER SURFACE and the ruling must say which and why for every one: (a) a level-2 contract, where the `##` sections ARE the semantic parts; (b) a re-depth, where the author already wrote the parts one level down -- TOOLBOX.md's 11 `###` instrument sections against its 2 `##` halves is the clearest case; or (c) `inapplicable` with a reason, which FACT_TEMPLATE.md forces by declaring no section at all. A FOURTH IS NOT ADMISSIBLE: a number chosen because it makes the surfaces pass, which is the fit 0036 (c) and 0040 (c) forbid and which 0091 (e) separates by asking whether the result still leaves parts over target. TWO MEASURED OBSTACLES MUST BE ANSWERED IN THE RULING RATHER THAN LEFT FOR THE EXECUTOR. FIRST, _parts at heading_level 3 is a FLAT SCAN and not a nesting -- a `##` is not a boundary, the pre-first-`###` content is dropped, and DOCTRINE_ENFORCEMENT.md's worst part gets BIGGER (51,466 -> 58,248 B) under a re-depth while coverage falls to 86.6 percent. So outcome (b) needs a selector that does not exist yet, and the ruling must either specify it or refuse (b). SECOND, fence masking: CODEBASE_ANALYSIS.md's level-2 partition covers 46.2 percent of its bytes because strip_fences blanks 158,796 B. A per-part bound there is a bound on less than half the surface, and the ruling must say whether that is acceptable, whether the masked mass needs its own treatment, or whether the surface is mis-classified. IT MAY NOT: mint a limit -- that is -4.3b's, and proving a rule and executing it are two acts (0090's own two-act shape); rule by size, since TOOLBOX.md's 197,148 B says nothing about whether its two sections are its parts; assume the fourteen take one answer, which is 0090 (a)'s per-class rule arriving one level down and must be argued rather than inherited; change any status, ceiling, target, milestone or debt baseline; or decide USER_GUIDE.md's navigation depth, which is -4.3c's. VERIFY AT THE RESULT: the anatomy re-derived by execution over all fourteen, with the coverage percentage reported per surface and not only in aggregate; a verdict for EVERY surface with its reason, and no surface left unruled; the ruling recorded as a decision record if it mints a rule and NOT if it merely executes 0052/0091; python3 scripts/live_doc_inventory.py --authority and --partitions exit 0; python3 scripts/check_live_doc_containment.py exit 0; bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b`
  Status: `pending`
  Goal: `Execute -4.3a's ruling: mint the per-part limits it licenses, each re-derivable by the mode that owns it, and record the inapplicable verdicts in the registry rather than only in a task file.`
  Acceptance: `SEQUENCED AFTER -4.3a AND THE REASON IS NOT DEFERENCE: a per-part number minted before the rule exists is the self-authorizing move this doctrine refuses everywhere else, and the registry's own why_pending already says it -- `a per-part number minted before the partition exists would be a limit on nothing`. WHAT IT OWES: for EACH of the fourteen, either a limits.per_part block whose health_target RE-DERIVES from declared contract inputs through _derive_part_target -- so --partitions or --authority recomputes it rather than reading it -- or the `inapplicable` verdict -4.3a ruled, carrying its reason in the record and not only in a task file. A block that states a number no mode re-derives is a declaration nobody checks. IT MAY NOT: raise, re-derive or unfreeze any ceiling, target, milestone or debt baseline; enter a new transition_debt to make a minted number fit, which is the inversion .4b constraint (1) forbids -- a target is fitted to the reviewed steady state and the gap is debt, never the other way round; leave a surface with neither a limit nor a named `inapplicable`; or silently change which mode owns a re-derivation. VERIFY AT THE RESULT: every minted number re-derived by the mode that owns it, with the arithmetic quoted; the count of parts over target reported per surface as 0091 (e)'s separating test (a decomposition does not have to clear the target, and if it does, ask whether it was fitted); python3 scripts/live_doc_inventory.py --classify, --authority, --partitions, --debt and --operations exit 0; python3 scripts/check_live_doc_containment.py exit 0 and --self-test 0 failed; bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3c`
  Status: `pending`
  Goal: `USER_GUIDE.md is the only surface in the registry reading debt: index_depth 3 against a class target of 2. Decide it on a measurement -- partition, a bounded complete index, or a recorded finding that the target does not bind this shape.`
  Acceptance: `THE ONLY SURFACE IN THE REGISTRY READING `debt`, AND THE AXIS IS NAVIGATION RATHER THAN SIZE: USER_GUIDE.md measures index_depth 3 against this class's target of 2, over 12 index entries, at entry_hops 1. THE TARGET IS NOT MOVEABLE AND .4b2a ALREADY REFUSED TO MOVE IT: it is RE-DERIVED every run from book/src/SUMMARY.md, the one complete mandatory index two doctrines hold on every commit, which carries 29 entries nesting to 2 -- and fitting the target to the worst surface would have given exactly this surface's 3, which is the inversion .4b constraint (1) forbids. 0079 IS THE FIRST THING TO CHECK AND IT MAY OR MAY NOT REACH THIS SURFACE: that record narrowed the fixed depth target so it does not bind a RECURSIVE index, on the eligibility `distributes_members`. USER_GUIDE.md is a single flat file whose index is its own headings, so the narrowing probably does not apply -- but `probably` is not a measurement, and live_doc_inventory.index_shape must be RUN on it before either conclusion is written down. WHAT THE DOCTRINE ASKS FOR IS NAMED AND IS NOT A NUMBER: `classification alone never waives a monolith's existing debt; semantic partition and complete navigation land first`. So the admissible outcomes are a partition that lowers the depth, a complete mandatory index with its own bounds that makes the depth measurable at 2, or a recorded finding that the target does not bind this shape -- each argued on a measurement. IT MAY NOT: raise or re-derive the class depth target (.17, 0036 (c)); raise the pinned baseline, which ratchets DOWN only; delete user-facing reference content to buy depth, since USER_GUIDE.md is the live CLI reference and 0061 (b) forbids trimming to buy bytes; or claim the debt is discharged while --debt still reports the surface past the target. VERIFY AT THE RESULT: index_shape run on the surface with its verdict quoted, including whether 0079's narrowing applies; the depth re-measured on the RESULTING tree; python3 scripts/live_doc_inventory.py --authority and --debt exit 0 with no baseline or target raised; python3 scripts/check_live_doc_containment.py exit 0; bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

**The order is the predecessor's own, carried across the seal rather than re-chosen.** Each row
below was an ordered row of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3`'s frontier at the moment of the seal, in
that order, so the priority it recorded survives the move and is re-derivable from the sealed file
rather than being a fresh judgement made here. `-4.40` is out of the ordered frontier because it is
`blocked`, which is `docs/TASK_TREE.md`'s *Current Frontier Rules* rather than a demotion.

**ORDERS ARE RE-DERIVED WHEN A LEAF'S OWN MEASUREMENT CHANGES THE PRIORITY, and every such change is
recorded in the Changelog below rather than left to be inferred.** The order column is
`docs/TASK_TREE.md`'s *PNT Selection Rules* input and the one thing a recoverability probe cannot
see in a table's words, so it moves on a measurement and never on taste.

| Order | Leaf | Status | Why it is next / what it holds |
| --- | --- | --- | --- |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2` | `done` | **22 rows, 0 failed, every floor shown firing AND silent on the near miss.** The control found a real defect: the trie key folded case in its terminal position, so two case-variant headings would have hit an undividable floor claiming they are equal. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3` | `active` | **Split into `-4.3a` / `-4.3b` / `-4.3c`.** The goal line was stale — both surfaces were classified at `.4b2a` — and the real population is **fourteen** surfaces, 950,387 B, no two anatomies alike. |
| 2 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3a` | `pending` | Rule what a **part** is for this class, per surface. Two measured obstacles to answer: a level-3 selector that scans **flat**, and a partition that covers **46.2 %** of one surface. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b` | `pending` | Mint what the ruling licenses. **Sequenced behind `-4.3a`** — a number minted before the rule is the self-authorizing move the doctrine refuses. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3c` | `pending` | `USER_GUIDE.md`'s **navigation** debt — the only surface in the registry reading `debt`. Sequenced behind `-4.3a`, which informs it without deciding it. |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.4` | `pending` | The routing re-audit — the doctrine's *"a route ending at an uncontrolled neighbour"* fail item. |
| 4 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.5` | `pending` | `docs/coverage-baseline.md` — chronology inside a `bounded_snapshot`. |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.6` | `pending` | Three `maintained_reference` surfaces reachable from `README.md` by no route at all. |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.7` | `pending` | The work-unit-id gate this class's authority rests on admits an ordinary filename. |
| 7 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.8` | `pending` | `docs/decisions/` — per-part debt. |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.9` | `pending` | `docs/knowledge/` — per-part debt. |
| 9 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.10` | `pending` | `docs/evidence/` — the maximum-content-line axis. |
| 10 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.11` | `pending` | A `reverify:` leg that goes false on the next ordinary commit. |
| 11 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.12` | `pending` | A measured factor that drifts the per-part target upward as the collection grows. |
| 12 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.13` | `pending` | Control rows that expire when their own leaf succeeds. |
| 13 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.14` | `pending` | **Narrowed by the seal**: the byte-repair question is answered (forbidden); the class census survives. |
| 14 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.15` | `pending` | The capability lanes whose no-frontier text already names its candidates. |
| 15 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.16` | `pending` | The trie has no branch for an index node that is too **wide**. |
| 16 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.17` | `pending` | The two unasserted adjectives of *"bounded complete mandatory index"*. |
| 17 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.18` | `pending` | The claim class whose referent is a resolvable repository object. |
| 18 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.19` | `pending` | The floor-exit-code convention that is not uniform across the instrument set. |
| 19 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.20` | `pending` | The `[[id]]` cross-link population. |
| 20 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.21` | `pending` | `index_depth` is a minimum over routes the reader does not choose. |
| 21 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.22` | `pending` | A superseded measurement quoted in `DOCTRINE_ENFORCEMENT.md` §10. |
| 22 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.23` | `pending` | The one registry record over the per-record limit `-2.7a` derived. |
| 23 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.24` | `pending` | **Native to this tree.** Two parts in nine days — measure the denominator before concluding anything. |
| 24 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.25` | `pending` | **Native to this tree, registered at `-3.11a`.** `ROADMAP.md`'s seven non-phase sections are **67,878 B** and become the MAJORITY of the file once `-3.11b` lands. Not phases; `0082` deliberately does not reach them. |
| 25 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.26` | `pending` | **Native, registered at `-3.11b`.** After the shed, **8 of 11** closed phases hold only the KEPT class and still exceed the **2,048 B** per-part target. A target question, not a shed question — `0066`'s shape on a new surface. |
| 26 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.27` | `pending` | **Native, registered at `-3.3` from that leaf's own near-miss.** The driver proves a registered check exists, is executable and has a shebang — **never that it is the check its id names**. Two swapped paths leave all three meta-checks green and two doctrines unenforced. |
| 27 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.28` | `pending` | **Native, registered at `-3.32`.** `KNOWLEDGE_MAP.md`'s debt survives on **LINES alone** (24 of 14; bytes and width discharged), against a target that is the **p90 of its own population**. Ordered after `-3.17`, whose class-wide ruling it applies. |
| 28 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.29` | `pending` | **Native, registered at `-3.38`.** One content-kind → home mapping, written twice: **5 of 6** hint rows share an exact normalized destination with a README row, and nothing compares them. Last, because it is a ruling with no gate near firing. |
| 29 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.30` | `pending` | **Native, registered at `-3.46a`.** Two more allowances **equal their collection p90**, hidden by `by-constr`. Repairs them, then registers the structural check `0085` declined to land on a failing set. |
| 30 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.31` | `pending` | **Native, registered at `-3.44`, and the `readme` record's owner.** Discharge needs `compliance_state()` at `ok` — **128 lines / 8,430 B**, i.e. **1,788 B** further — and the `inventory` class is now **empty**, so what is left is prose the policy keeps. Sequenced after `-3.46`. |
| 31 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.32` | `pending` | **Native, registered at `-3.46b`.** The reviewed act that applies the blind-derived term. Inherits the derivation; must argue the **byte** axis, where it would clear a live `rollover`. |
| 32 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.33` | `pending` | **Native, registered at `-3.46b`.** Honouring the shard bound split one node into **64** children averaging ~350 B; the set went **234 → 301** at a median of **441 B**. A shape question, not a defect. |
| 33 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.34` | `pending` | **Native, registered at `-3.52`.** `0088`'s trigger reads `sample_growth_commits`, which **1 of 10** measured records carries. A nine-record backfill at each record's own pinning commit, behind the factoring question `-3.60` settles. |
| 34 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.35` | `pending` | **Native, registered at `-3.8b`**, which introduced the defect it is about. A **U+200B** entered a Tier-1 read through a bulk edit; **0 of 12** doctrines read for one, and both live tracked sites are legal — so a naive gate is **100 %** cry-wolf. |
| 35 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.36` | `pending` | **Native, registered at `-3.55`.** `0084` §(a) states a two-commit re-pin shape as a rule; landed practice has diverged **twice**, on two grounds, with no record narrowing it. A ruling with no gate near firing, so it appends. |
| 36 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.37` | `pending` | **Native, registered at `-3.60`.** Leg `D` runs the modes the subtraction table names and **nothing holds the two lists together** — the same shape `-3.60` closed one level up. The sets are **6 and 4** and deliberately unequal, so equality is the wrong assertion before it is written. |
| 37 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.38` | `pending` | **Native, registered at `-3.59`.** [`0089`](../decisions/0089-a-class-subtraction-must-run-the-owner-it-names.md)'s test applied to `sweep_controls.py`: **nothing runs it**, and that is how a control stayed RED from the commit that landed it. Its own non-registration is reasoned, so this must beat an argument. |
| 38 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.39` | `pending` | **Native, registered at `-3.4c2` from its live twin.** `gen_task_index.py` prefixes the shard directory on every entry, which is correct only from the root; nothing resolves a link in a generated index. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.40` | `blocked` | Executes `-3.4a`'s ruling and discharges or re-owns the **five** unmet containment requirements. Out of the ordered frontier until a ruling exists — tested by **reading** it, never inferred from a commit log. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.41` | `done` | **33 fields repointed, population re-derived at 0, and the leg that had been a deliberate non-assertion since `-3.2` is registered.** A seal makes work unownable **without changing a single status**. |
| 41 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.42` | `pending` | **Native, registered at `-4.41`.** `docs/TASK_TREE.md` is at `rollover` on lines *and* bytes and its remediation was owned by a closed container — the field had nowhere to point. |

## Decisions

- **The rollover is executed, not decided.**
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) sets
  the trigger and
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) settles what it
  does with open work. This is the fourth execution and it mints no record.
- **A container is not adopted.** Five of the predecessor's 44 open nodes are containers; a
  container has no work of its own, so its open leaf children are adopted directly and it is left
  where it stands.

## Open Questions

- None native to this tree yet. Every open question the adoption still carries lives in an adopted
  leaf's own acceptance, in the sealed predecessor.

## Blockers

- `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.40` (ex `-3.4b`) is `blocked` in the predecessor's own words: it executes
  `-3.4a`'s ruling and the unblock condition is that a ruling exists, *tested by READING the ruling,
  never by inferring it from a commit log*. Both rulings now exist
  ([`0090`](../decisions/0090-rule-5s-three-choices-are-applied-per-class-not-per-file.md),
  [`0091`](../decisions/0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md)), so
  whoever picks it discharges the block by reading them and says so in its Verification. It is
  carried as `blocked` rather than silently promoted, because the discharge is an act and not a
  bookkeeping change.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-19` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3` | **Re-confirm the goal line before inheriting it, then measure the population it actually owns.** `python3 scripts/live_doc_inventory.py --authority`; a derived enumeration of every record whose `per_part.owner` resolves to this leaf; `measure` and `_parts` at heading level 2 **and** 3 over all fourteen; `strip_fences` over `CODEBASE_ANALYSIS.md`; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/check_live_doc_containment.py` and `--self-test`; `bash scripts/check_doctrines.sh`. | **SPLIT — and the goal line was falsified before the first child was written.** *Classify* was done at `.4b2a`: `book/src/` reads `declared` and `ok` at depth 2, so the mdBook half is discharged and untouched. The real population is **fourteen** surfaces, **950,387 B**, derived rather than guessed — thirteen of them never named in the goal line. **Three measurements, each refuting a different easy answer:** one number cannot serve fourteen anatomies (sections 0–15, worst part 0–192,598 B; `FACT_TEMPLATE.md` declares **no** section, `TOOLBOX.md`'s worst is **97.7 %** of its file); *re-depth to level 3* is **not** a one-line change, because `_parts` scans **flat** — `DOCTRINE_ENFORCEMENT.md`'s worst part grows **51,466 → 58,248 B** and coverage falls to 86.6 % — which is also a stated cost for `-4.40`; and a per-part limit on `CODEBASE_ANALYSIS.md` would govern **46.2 %** of its bytes, because `strip_fences` blanks **158,796 B** (measured, not inferred: parts sum to 137,223 of 137,970 masked bytes, the 747 B difference being the preamble). **Nothing was decided:** no limit minted, no status, ceiling, target, milestone or baseline moved. |
| `2026-08-19` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.41` | **Classify every id field, repoint from a mapping the tree itself carries, then show the leg red before and green after.** A registry walk classifying all 50 id-valued fields, run before and after; `python3 scripts/check_live_doc_containment.py` either side of the repoint; `--self-test`; all six `python3 scripts/live_doc_inventory.py` declaration modes; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`; `python3 scripts/gen_dev_notes_index.py --check`; `python3 scripts/part_change_gate.py`; `bash scripts/check_markdown_tables.sh`; `cargo check --all-targets`; `cargo fmt --all --check`. | **33 REPOINTED, 1 HISTORICAL LEFT, 1 ORPHAN GIVEN A LEAF, POPULATION 34 → 0.** A rollover makes work unownable **without changing a single status** — `0062` §(c) forbids touching one — so every field still resolved and no gate saw it. The mapping is derived from each adopted node's own `ADOPTED FROM … AT -4.1`, not from scratch. `docs/TASK_TREE.md`'s debt named a **closed container**, and its pointing was wrong before the seal — that surface is at `rollover` on lines *and* bytes, so it takes `-4.42`. **The gate landed only after the population was zero, and the order is the argument:** the leg was shown firing on the live tree (12 named breaches) and silent after, which is why a deferral honest at 42+ fields could be closed at 0. It also covers two fields nothing had ever read — a `pending` `per_part` owner, and the control plane's own debt owner, which was asked only *does the id exist*. Four self-test rows, each a **pair**; suite 54 → 58, 0 failed. **Two `TOOLBOX.md` claims went false and are corrected where they landed**, one of them (`49` rows) already stale before this leaf. |
| `2026-08-19` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2` | **Show every floor firing AND silent on the near miss beside it, and give the link assertion a case it can fail.** `python3 scripts/control_dev_notes_index.py`; `python3 scripts/gen_dev_notes_index.py --check` after the `keys_of` repair; `bash scripts/check_enumeration_parity.sh` either side of the control; `bash scripts/check_doctrines.sh`; `python3 scripts/check_live_doc_containment.py` and `--self-test`; all six `python3 scripts/live_doc_inventory.py` declaration modes; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py --check`; `python3 scripts/part_change_gate.py`; `bash scripts/check_markdown_tables.sh`; `cargo check --all-targets`; `cargo fmt --all --check`. | **22 ROWS, 0 FAILED, AND EVERY FLOOR IS A PAIR.** 5 members floor / 6 render; two identical headings floor / two differing by one character render; 512 B refuses / the real bound emits; a fenced `##` is not a member; pair 10 fires on a fabricated row, on a deleted row (the reverse direction) and on a tracked STALE shard, restores byte-for-byte by SHA-256, and passes again. **Writing it found a real defect:** `keys_of` folded case in its *terminal* position, so two headings differing only in case shared the whole sequence and would have reached the undividable floor with a message asserting they are **equal** — false, in the one place a reader would trust it. Repaired with an exact-name terminal key and proved byte-identical by `--check`. **The link rows carry their own negative case:** `I1` asserts the live trie really has an intermediate node, and `I3` re-renders with the pre-repair spelling to show a link that resolves nowhere — an assertion that cannot fail is not an assertion. **Nothing moved:** `T1` compares `git status --porcelain` either side, and no bound, declaration or baseline changed. |
| `2026-08-19` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1` | **Measure the trigger, cost the seal, derive the adoption set — and cross-check the derivation against the table.** `python3 scripts/task_part_pressure_probe.py` before and after; `python3 scripts/rollover_minimal_cost_probe.py --part …-3`; `git show HEAD:<part> \| wc -c` against the worktree; a node-record derivation of the open set cross-checked against the frontier table; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`; `python3 scripts/gen_dev_notes_index.py --check`; all six `python3 scripts/live_doc_inventory.py` declaration modes after every registry edit; `python3 scripts/check_live_doc_containment.py` and `--self-test`; `bash scripts/check_doctrines.sh`; `python3 scripts/part_change_gate.py`; `bash scripts/check_markdown_tables.sh`; `cargo check --all-targets`; `cargo fmt --all --check`. | **SEALED AND CONTINUED — the fourth execution, inside the bound.** The part goes **576,397 → 576,750 B** (+353) against the frozen **585,728 B** ceiling; headroom **9,331 → 8,978 B**; rollover-required **1 → 0** of 95 parts. **39** open leaves adopted in the predecessor's own frontier order, **0** closures — measured, not skipped — and **5** containers left where they stand. **The derivation found a defect the gates do not look for:** `-3.4c` was split three ways and never given the `Children:` field the Node Rules require, and `frontier_integrity.py` was silent on it across three green runs because it asserts orders and node agreement, never container shape. Repaired **before** the status changed — after the seal it would have been frozen in. **This commit's own drift was caught by the gate it created it for:** a 95th member moved `index_entries` 94→95, `multiplicand` 15→16 and, through the derivation, `health_target.lines` 358→368 with the upper bound 137,472→141,312. All re-derived arithmetic — `health_target.bytes` unchanged at 23,552, no ceiling moved, `--debt` clean, and the record's own 35,351 B is untouched so its pinned debt is unaffected. |

## Commit Log

| Leaf | Commit subject |
| --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3 — fourteen surfaces, no two alike, and half of one is inside a fence` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.41` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.41 — a seal makes work unownable without changing a single status` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2 — a floor that only ever passes is indistinguishable from no floor` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1 — the fourth seal, and a container that named no children` |

## Changelog

| Date | Change |
| --- | --- |
| `2026-08-19` | `-4.3` **split into `-4.3a` / `-4.3b` / `-4.3c`** on three measurements. Its inherited goal line was **stale** (both surfaces classified at `.4b2a`) and its real population is **fourteen** surfaces at 950,387 B. Order `2` passes to `-4.3a`; the other two stay out of the ordered frontier until it lands. |
| `2026-08-19` | `-4.41` **registered and done the same day**, on `-4.1`'s own consequence: 33 forward-looking owner fields repointed, population **34 → 0**, and the sealed-tree leg registered *after* the repair rather than before it. `-4.42` **registered** at order `41` for `docs/TASK_TREE.md`'s unowned rollover debt. Order `2` stays with `-4.3`. |
| `2026-08-19` | `-4.2` done: `scripts/control_dev_notes_index.py`, **22 rows / 0 failed**, every floor shown firing *and* silent. It found a real defect in `keys_of` — a case-folded terminal key — repaired byte-identically. Order `1` passes to `-4.3`. |
| `2026-08-19` | Tree opened by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.1`, the fourth `seal_and_continue`. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3` sealed at **0.5** transactions of headroom; **39** open leaves adopted in the predecessor's own frontier order; **5** containers left where they stand. |
