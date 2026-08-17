# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3: the containment adoption, continued past a second part that ran out of room — and this time the trigger was crossed one commit before anyone looked

## Metadata

- Tree ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3`
- Status: `active`
- Roadmap lane: Workflow / doctrine adoption — live-document containment
- Created: `2026-08-17`
- Last updated: `2026-08-17`
- Owner: repo-local workflow — opened under
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) and
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md), which settle
  the trigger and what a rollover does with open work. **This is the third execution of a settled
  operation, so it mints no rule and opens no decision record.**
- Continues: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2` — sealed `2026-08-17` at **0.7 ordinary
  updates of headroom** (16,826 B under the frozen 585,728 B per-part ceiling, against that part's
  own 23,327 B measured quantum) by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1`. That file stays
  a **live** member of `docs/tasks/` and the authority for everything it records: 61 node records,
  its Verification and Commit logs, and the frozen `## Current Frontier` its 27 open leaves were
  adopted from. Read it for any `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.*` id — this tree
  continues the work, it does not restate or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

**THE TRIGGER WAS CROSSED BY THE COMMIT BEFORE THIS ONE, AND NOTHING SAID SO.** `-2.7a` took the
part 545,132 → 568,902 B; headroom went **40,596 → 16,826 B**, i.e. **1.74 → 0.72** transactions at
today's quantum, and the rollover-required threshold is **1**. Every one of the eleven registered
doctrines passed on that commit, because the rollover trigger is an **instrument** and not a gate —
the registry says so in its own words (`limits.per_part.rollover.not_gated`: *"The unconditional
checker that FAILS on them is `.6b`/`.7`'s"*). That checker is this tree's `-3.2`/`-3.3`, so the
class this rollover is an instance of is the class the next two leaves close.

## Goal

Continue the live-document size-containment adoption in a part that has room to record it, and
perform the boundary move that gets it there: seal
[`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`](LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md) inside
its remaining 16,826 B, adopt its **27 open leaves**, and carry the adoption's unfinished mandate —
the compliance half of the checker, its registration in every enforcement layer, the per-part debts,
the unrouted `maintained_reference` surfaces — to completion under ids this tree can write against.

## Non-Goals

- Restating, summarizing or re-deriving anything the predecessor recorded. Its 61 node records, its
  Verification Log and its Commit Log stay authoritative and stay resolvable, there and in
  [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be the shadow
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by deletion
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md),
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)).
- Re-deciding the rollover rule. `0062` set the trigger and `0064` settled adoption; this tree
  executes them. A third execution that mints a fourth record would be the second mechanism
  `feedback_full_factorization` forbids.
- Repairing anything inside the sealed predecessor. It is immutable
  ([`0038`](../decisions/0038-changes-md-position-repair-by-pointer.md),
  [`0031`](../decisions/0031-ssd-volume-exclusivity.md), and the doctrine's own *"a mutable
  sealed/frozen unit"* fail item). One adopted leaf loses half its subject to that fact and says so
  — see `-3.19`.
- Changing any node status in the predecessor, including the six containers left `active` with every
  descendant closed ([`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(c)).

## Acceptance Criteria

- The predecessor is `sealed`, links to this tree in both directions, and its resulting size is at
  or below the frozen 585,728 B ceiling — no breach, declared or otherwise.
- Every one of the predecessor's 27 open leaves is either adopted under an id of this tree or
  explicitly closed with a reason; the mapping is complete and 1:1 in the direction it claims.
- `scripts/check_doctrines.sh` passes on all 11 registered doctrines, and `ENUMERATION-PARITY` holds
  both index pairs exact in both directions.
- The adoption's own remaining mandate is carried to completion under this tree's ids, to the
  standard the two predecessors set: measurement before rule, control before claim, honest limit
  stated rather than discovered.

## Task Tree

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3`
  Status: `active`
  Goal: `Continue the live-document containment adoption past a second part that is out of headroom, starting with the rollover that moves the boundary.`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1 … -3.29`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1`
  Status: `done`
  Goal: `Perform the atomic rollover the predecessor can no longer afford: seal LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2 inside its 16,826 B of headroom, link both directions, and adopt its 27 open leaves under this tree's ids.`
  Acceptance: `THE TRIGGER IS MEASURED AND THE RULE IS ALREADY SETTLED, so this leaf executes rather than decides. scripts/task_part_pressure_probe.py reads the part at 568,902 B / 16,826 B headroom / 23,327 B own quantum = 0.7 transactions against a rollover-required threshold of 1 and a warning threshold of 2, both READ from docs/live-doc-registry.json and never typed; scripts/rollover_minimal_cost_probe.py reads the mandatory in-part write at 59 B and returns FITS with 16,767 B remaining. 0062 set the trigger, 0064 settled adoption, and a third execution mints no fourth record. WHAT THIS LEAF WRITES INTO THE SEALED PART, AND NOTHING ELSE: the status value, the successor field, and -- only because it still fits with room to spare -- a reader-safety clause on that same line, because the retained ## Current Frontier keeps 27 ordered pending rows that frontier_integrity.py is silent on by design (it asserts single-valuedness and node agreement, never liveness). Every byte beyond those is prose that belongs HERE, where there is room: the asymmetry IS the rule (0064 (c)). THE ADOPTION IS 27 ROWS, NOT 34: the part has 61 nodes, 34 open, of which 7 are CONTAINERS that need no successor id at all. Ids are assigned in the PREDECESSOR'S OWN FRONTIER ORDER so the priority it recorded survives the move and is re-derivable rather than re-chosen; each names the id it continues; no Goal or Acceptance is copied (0033, 0064 (b)). A LEAF WHOSE REASON TO EXIST DIED WITH THE PREDECESSOR IS CLOSED WITH THAT REASON INSTEAD OF ADOPTED, and this rollover has one PARTIAL case that must be recorded rather than absorbed: -2.31's first question is whether a byte repair inside that file is permitted at all, and the seal ANSWERS it -- a sealed unit is immutable, so the repair is decided rather than pending, and only the class census survives. THE INDEX ROWS MOVE IN THE SAME COMMIT: the predecessor's row DEPARTS docs/TASK_TREE.md on reaching a terminal status (the table holds OPEN trees only) and this tree's row lands. Regenerate docs/TASK_TREE_INDEX.md and its shards with scripts/gen_task_index.py; do not hand-edit them. WHAT IT MAY NOT DO: it may not raise or re-derive a ceiling (.17), may not delete or rewrite a landed byte of the predecessor (0038, 0031), may not change a node status there (0062 (c)), and may not claim the seal repays anything -- it FREEZES 569,053 B and 0061 (a) applies unchanged. ATOMIC: one commit, or a durable state exposes half a move.`
  Verification: `DONE 2026-08-17 -- the third execution of a settled operation, inside the bound its predecessor had left. WHAT WAS WRITTEN INTO THE SEALED PART, AND NOTHING ELSE: the status value (active -> sealed, +0 B, both words six characters) and one - Successor: line carrying a reader-safety clause. MEASURED AT THE RESULT, not at the intent: the part goes 568,902 -> 569,053 B against the frozen 585,728 B ceiling, +151 B, headroom 16,826 -> 16,675 B. NO BREACH, and no ceiling was raised, re-derived or approached from above. The pressure probe's ROLLOVER leg reads the part sealed rather than ROLLOVER, and rollover-required goes 1 -> 0 of 94 parts. THE ADOPTION IS 27 ROWS AND ZERO CLOSURES, and the zero is a measured result rather than a skipped question: a leaf qualifies for closure only if its reason to exist died with the predecessor, and every one of the 27 is about ANOTHER surface -- the checker, the registry, ROADMAP.md, docs/decisions/, docs/knowledge/, the two gates. ONE IS A PARTIAL CASE AND IS ADOPTED WITH ITS SUBJECT NARROWED IN WRITING RATHER THAN SILENTLY: -3.19 (ex -2.31) asked FIRST whether a byte repair inside the predecessor is permitted at all, weighing 0038/0031 against the argument that the damaged bytes are prose the insertion itself broke. The seal ANSWERS that question by construction -- a sealed unit is immutable and the doctrine's minimum fail list names a mutable sealed unit outright -- so the byte-repair half is DECIDED (forbidden, and the two damaged sites become frozen boundary facts, 0064 (d)) while the class census and the nothing-reads-frontier-narrative finding survive intact. That is a cost of this rollover, not a tidy-up, and it is stated here so the adopted leaf is not read as unchanged. THE PREMISE THAT OPENED THIS LEAF IS ITSELF A FINDING AND IS RE-DERIVABLE: the trigger was crossed by -2.7a, the commit immediately before, with all eleven doctrines green -- headroom 40,596 -> 16,826 B, 1.74 -> 0.72 transactions -- because the trigger is an instrument and not a gate, exactly as limits.per_part.rollover.not_gated states in advance. Re-derive with git cat-file -s on the two revisions of the part and task_part_pressure_probe.py at HEAD. THE COLLECTION'S SECOND-LARGEST CONSUMER IS ITS OWN EVIDENCE, MEASURED RATHER THAN ASSERTED: the predecessor tree ran 44 commits over 5 days to 585,505 B and this one 49 commits over 4 days to 568,902 B, so this lane consumes one 585,728 B part roughly every 45 commits. Registered as -3.29 rather than absorbed here. TWO REGISTRY DECLARATIONS DRIFTED BECAUSE THIS COMMIT ADDS A MEMBER, AND THE SIDE EFFECT IS DISCLOSED RATHER THAN CLAIMED -- the same pair -2.1 moved, for the same reason, which is why it is expected rather than surprising. --partitions and --authority went RED on the unmutated tree after the new part landed: docs/tasks/ declared multiplicand 14 where the tree now measures 15 (the p90 nodes-per-part, re-measured by design and never trusted from the declaration), and navigation.index_entries 93 against a measured 94. Both were refreshed to the measurement, which mechanically carries the DERIVED per-part health target 348 -> 358 lines and 22,528 -> 23,552 B, and the unreachability bound 133,632 -> 137,472 B (health_target.lines x max_line_bytes). NEITHER IS PROGRESS AND THE NUMBER SAYS SO: parts over target is 46 of 94 at BOTH the old and the new target, so nothing was retired by the move. No ceiling, milestone or debt baseline was touched, and none was re-derived. That a measured factor drifts a target upward is outcome (c) arriving through a factor and is -3.17's registered subject, not something settled here. AND THE CHECKER -2.7a LANDED FIRED ON THAT REFRESH, WHICH IS THE SECOND LEAF IN A ROW IT HAS CAUGHT AND IS WORTH MORE THAN THE BYTE IT CAUGHT: writing implied_density_bytes_per_line as 65.79 took the task-trees record 35,349 -> 35,350 B, one byte over the transition_debt baseline that -2.7a pinned and that a debt baseline may never rise above. Exit 1, one named breach, no traceback. THE RESOLUTION IS NOT A RAISED BASELINE AND NOT A LOOSENED CHECK: the record's own prior precision was one decimal (64.7 against an exact 64.7356), --partitions accepts any declaration within 0.05 of the arithmetic, and 65.8 against an exact 65.7877 is both inside that tolerance and the same four characters -- so the record returns to 35,349 B exactly and every leg is green. A gate that fires on a one-byte accretion in a 300 KB file is the ratchet doing precisely what it was built for. CHECKS: bash scripts/check_doctrines.sh all 11 PASS; python3 scripts/frontier_integrity.py 0 violations across 94 trees, which is the leg that would have caught a row/node status disagreement across the 27 adopted pairs; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/rollover_minimal_cost_probe.py --self-test 7 rows / 0 failed, and the live --part reading re-taken after the seal; python3 scripts/task_part_pressure_probe.py re-run at the result; docs/TASK_TREE_INDEX.md and its 55 shards REGENERATED by scripts/gen_task_index.py, never hand-edited, carrying the continuation in both directions; python3 scripts/gen_task_index.py --check no drift; all eight python3 scripts/live_doc_inventory.py modes exit 0; python3 scripts/check_live_doc_containment.py exit 0; bash scripts/check_markdown_tables.sh clean; cargo check --all-targets, cargo test and cargo fmt --all --check exit 0 (no Rust touched). WHAT IT DOES NOT CLAIM: the seal repays nothing -- it FREEZES 569,053 B and 0061 (a) applies unchanged; no surface's compliance with its declared limits is asserted anywhere, which is still -3.2's; and the trigger that let a part cross unobserved is still ungated, which is -3.3's registration and UNGATED-PRACTICE-AUDIT.10's standing subject.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1 — the trigger fired a commit too late`

### Adopted from the sealed predecessor at `-3.1`

Twenty-seven leaves, ids assigned in the predecessor's own frontier order. Each names the id it
continues; none copies it. The seven open containers are structural facts of the sealed file and
take no successor id ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)).

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2`
  Status: `done`
  Goal: `Extend scripts/check_live_doc_containment.py with the COMPLIANCE legs over the surface set -- the doctrine's remaining minimum-list classes -- computed from the control plane -2.7a validated.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7b AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). ---- FOUR PREMISE FACTS WERE RE-MEASURED AT 3591653 WHILE PICKING THIS LEAF, AND THREE OF THEM MOVE THE ADOPTED ACCEPTANCE. They are recorded here because a premise correction found before the work is worth more than one found after it, and because the adopted text is now frozen and cannot carry them. (1) THERE ARE TWO LIVE OVER-CEILING BREACHES, NOT ONE. The adopted acceptance says EXACTLY ONE and names session-bootstrap (limits.ceiling.max_line_bytes 1,039 B vs 768, 135.3 percent, owner -3.8). The second is ROADMAP.md: limits.aggregate.ceiling.bytes 188,054 B against 187,392, 100.4 percent, 662 B over. It landed at 5dfb344 (SEMANTIC-INTROSPECTION-EXPANSION.16) and NOTHING OBSERVED IT, for a reason that generalizes: --debt derives its dimension from limits.kind and maps partitioned -> per_part, so a partitioned surface's AGGREGATE ceiling has no dimension at all, while --partitions prints the aggregate figure (188,054) beside a `derived` verdict about the TARGET and never compares it to the ceiling. A number printed next to a green word is not a checked number. Owner is -3.11 by amendment, not a new leaf. (2) THE bounding_operation PREMISE IS HALF FALSIFIED AND THE SHARP HALF IS DIFFERENT FROM THE ONE ADOPTED. The adopted text says the field exists in 6 places and every one holds prose, and asks for a resolvable companion. Five of the six ALREADY HAVE ONE -- development-notes's five unmet containment requirements each carry an `owner`, and --operations already REQUIRES it to resolve against docs/tasks/ -- and the sixth (roadmap limits.file_count) is `derived` with operation_exists true, so it needs no owner. What nothing asserts is the acceptance's own COMPUTED clause: an owner's STATUS is never read. Measured over all 15 transition_debt records, 2 name a TERMINAL owner while the surface is still in the state the debt was pinned for -- task-trees -> -2.2 (done) still over-target, and task-tree-index -> .12a (done) still past rollover. A 2-of-15 rate is a finding, not cry-wolf. (3) A WHOLE REGISTRY KEY IS READ BY NOTHING. generation_or_retrieval_checks names a doctrine id in 22 of 40 records, and grep for registered_doctrines() finds exactly two callers -- the front-door generated_index leg in --partitions and the `reused` verdict leg in --operations -- neither of which touches it. That is DOCTRINE_ENFORCEMENT.md section 11's dangling promise over the exact key the class subtraction is supposed to be computed from, so the subtraction is not a reading exercise: it is a leg. (4) WHAT RE-CONFIRMED UNCHANGED: 0 per-part breaches over 4 collections and 270 parts once part_selector.exclude is honoured; ceiling semantics ARE per limits.kind, with all four values live (authority_governed 19, fixed_aggregate 13, operation_bounded 7, partitioned 1). ---- THE VERDICT THIS LEAF LANDS IS EXPECTED TO BE RED AND THAT IS NOT A DEFECT: repairing a breach inside the leaf that first mechanized its detection erases the evidence in the same commit and leaves no later run able to reproduce the finding, which is the self-authorizing shape this repository refuses everywhere else. The checker is registered NOWHERE until -3.3, so a red verdict blocks no commit today; -3.3 sequences behind -3.8 and -3.11. Whichever way the next session decides, the adopted acceptance requires the choice to be ARGUED and recorded.`
  Verification: `DONE 2026-08-17. THE CHECKER NOW HOLDS BOTH HALVES AND ITS VERDICT ON THE TREE IT LANDS IN IS RED, WITH FOUR NAMED BREACHES AND NOT ONE OF THEM REPAIRED HERE. That is the argued outcome the adopted acceptance demanded, and the argument is: repairing a breach inside the leaf that first mechanized its detection erases the evidence in the same commit and leaves no later run able to reproduce the finding -- the self-authorizing shape this repository refuses everywhere else. Every breach is another leaf's declared subject, and the check is registered NOWHERE (that is -3.3's), so a red verdict blocks no commit today. THE FOUR: (1) roadmap ROADMAP.md bytes 188,054 vs an inclusive 187,392 (100.4 percent) -> -3.11; (2) session-bootstrap SESSION_BOOTSTRAP.md max_line_bytes 1,039 vs 768 (135.3 percent) -> -3.8; (3) task-trees's transition_debt names remediation owner -2.2, which is `done` -> -3.16; (4) task-tree-index's names .12a, also `done` -> -3.16. THREE LEGS, AND THE CLASS SUBTRACTION IS PUBLISHED IN THE SCRIPT ITSELF rather than in prose here, so it is read by whoever next opens the file: eleven doctrine minimum-fail bullets, eight already owned by a named mechanism, three landing here. C1 ACTUAL USAGE ABOVE AN INCLUSIVE CEILING, dispatched on limits.kind through a declared table -- fixed_aggregate reads limits.ceiling, partitioned reads limits.aggregate.ceiling, authority_governed and operation_bounded declare NONE by class and bound each part instead -- with per-part ceilings compared for every kind that declares one. A limits.kind absent from that table is an INSTRUMENT FAULT (exit 2), never a silent skip, so a fifth kind stops the check rather than shrinking its subject. C2 A SURFACE PAST A DECLARED TARGET NEEDS AN OWNED REMEDIATION, and an owner that has reached a terminal status is not an owner -- which is the acceptance's own COMPUTED clause, and it fires at the exact moment the old prose went silent. C3 EVERY NAMED generation_or_retrieval_checks DOCTRINE MUST BE REGISTERED IN THE DRIVER: 24 names across 22 records, and before this leaf NOTHING read that key -- registered_doctrines() had exactly two callers, neither of them this one. THE SET IT READ IS PRINTED BESIDE THE VERDICT, because a leg that examined nothing and a leg that found nothing print the same word: 40 limited records (authority_governed 19, fixed_aggregate 13, operation_bounded 7, partitioned 1), 14 aggregate ceilings and 7 per-part ceilings compared over 753 parts, 11 surfaces past a declared target, 24 named checks resolved. TWO HONEST LIMITS, STATED RATHER THAN DISCOVERED LATER. (a) The navigation dimension's STATE is not computed here -- it is a property of the reader-navigation graph over every tracked document, which --authority owns -- so the 11 above is 15 minus the 4 navigation-dimension records, and the difference is arithmetic rather than a gap: no navigation record mints a ceiling at all, and the owner clause binds them without a measurement because a declared debt is itself the claim that a gap remains. (b) An owner living in a SEALED tree resolves and is non-terminal yet cannot be completed either; that class is -3.16's and covers 42+ fields, so asserting it here would fire on a majority of the registry's owner fields for a reason this leaf did not measure -- the cry-wolf rate that got frontier_integrity.py's fifth assertion dropped at -2.28. 44 SELF-TEST ROWS, 0 FAILED, exit-code discriminated, on the constructed registry -2.7a built and this leaf widened to carry one record of EVERY limits.kind the domain admits. C5 and C5b are the inclusive-boundary pair -- actual EXACTLY at the ceiling is silent, one byte more fires -- a rung-R1 sweep of the constant with no substitution to mis-apply. C10/C11/C12 are opposite verdicts on the same code path from three owner statuses in one run (pending silent, done fires, deferred silent), which a predicate returning a constant passes none of. L1 AND L2 ARE THE ROWS THAT PROVE THE ROWS: emptying TERMINAL_STATUSES in process silences C11 and C13 and restoring it fires them again, and blanking AGGREGATE_CEILING[partitioned] silences C2 while C1 keeps firing -- so the entry that catches the defect this leaf FOUND is proved load-bearing rather than incidental. C16 is called DIRECTLY because its floor is unreachable through the normal path (an empty limits block is L9's breach, so the registry legs stop the run first), and a floor no row can reach is a floor nobody has tested. S2 asserts the LIVE tree clears every compliance floor with each counter non-zero, and deliberately does NOT assert today's breach set -- a row written against a defect expires when the defect is repaired, which is -3.18's subject and this tree's fifth instance. ONE DEFECT IN THIS LEAF'S OWN CODE WAS FOUND BY THE LIVENESS PROBE AND NOT BY REVIEW: the breach message computed a percentage against the ceiling, so a declared ceiling of 0 raised ZeroDivisionError, which main() would then report as exit 2 -- a real breach dressed as a broken instrument, the .10d conflation arriving from the other side. Guarded. NOTHING ELSE MOVED: no ceiling, target, milestone or debt baseline was touched, no registry byte changed, no check was registered anywhere, and no Rust, generator or emitted byte was involved. TWO CONTROLS WERE RED WHEN THE SWEEP RAN AND BOTH WERE -3.1's DAMAGE, NOT THIS LEAF'S -- recorded rather than quietly repaired, because the process miss is the finding: -3.1 ran the driver, every inventory mode and every doctrine, but did NOT run scripts/sweep_controls.py, and the control surface is the only thing that observes this class. (1) control_partition_declarations.sh rows A/B/E/V1 reported negative_control.sh's exit 9 -- THE MUTATION NEVER LANDED -- because -3.1's registry refresh moved the four literals they pinned. That control's own note above row A had already diagnosed this twice and prescribed the durable repair; -3.2 performs it, deriving each carrier from the registry and mutating by a delta, so the fourth move cannot take them. 28/4 -> 32/0. (2) control_task_index.py row M1 FAILED with (True, True, 88) against (False, False, 89), and THAT ONE IS A REAL LATENT DEFECT RATHER THAN A STALE PIN: it read both rollover directions with a single split("`")[1], which returns the FIRST backticked token. Correct while every chain had exactly two members; wrong the moment a member is both a head and a tail, which -3.1 created -- so it read LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2's PREDECESSOR as its successor. The artifact was right and the control was wrong. Repaired to parse each direction from its own labelled part and to count linked members as a SET union rather than a sum, which is the identity that generalizes; 26 rows / 0 failed. That is -2.28's defect -- one extractor reading its two sides at different depths -- arriving inside a control. CHECKS: python3 scripts/check_live_doc_containment.py --self-test 44 rows / 0 failed, and the live run exit 1 with the four breaches above; bash scripts/check_doctrines.sh all 11 PASS; all eight python3 scripts/live_doc_inventory.py modes exit 0; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/gen_task_index.py --check no drift; bash scripts/check_markdown_tables.sh clean; cargo check --all-targets and cargo fmt --all --check exit 0; python3 scripts/sweep_controls.py LAST on a quiescent, staged tree -- 45 executables (17 control, 3 probe, 25 self-test), 365.4 s, 0 RED / 0 BROKEN / 0 NO-RUN / 0 DISAGREEING / 0 LEFT THE TREE DIRTY.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2 — the compliance legs, and the verdict they land`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`
  Status: `blocked`
  Goal: `Register the containment check in every enforcement layer, and prove it can fire.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.8 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). TWO NAMED INPUTS ARE HANDED FORWARD RATHER THAN LEFT TO BE DISCOVERED. (1) scripts/check_doctrines.sh invokes every registered check as bash "${script}", so a .py cannot be registered directly -- this leaf supplies a shim or teaches the driver to dispatch on extension (-2.7a's finding). (2) A CHECK THAT LANDS RED CANNOT BE REGISTERED, so this leaf sequences behind whatever -3.2 leaves breached; at registration time that is -3.8 (session-bootstrap max-line) and -3.11 (ROADMAP.md aggregate ceiling). Registering it is also what closes the class THIS TREE'S OWN ROLLOVER is an instance of: the per-part rollover trigger fired one commit after it was crossed, with all eleven doctrines green, because limits.per_part.rollover is an instrument and not a gate.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4`
  Status: `pending`
  Goal: `DEVELOPMENT_NOTES.md — audit for partitioning, decision-record routing, or frozen_legacy.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.9 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.5`
  Status: `pending`
  Goal: `The mdBook and USER_GUIDE.md — classify, most likely maintained_reference.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.10 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.6`
  Status: `pending`
  Goal: `The routing re-audit: prove no bounded surface routes overflow into an uncontained neighbour, and diff the census against .3's baseline.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.11 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.7`
  Status: `pending`
  Goal: `docs/coverage-baseline.md — past rollover on LINES, the cause being chronology inside a bounded_snapshot.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.13 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8`
  Status: `active`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8a, LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8b`
  Goal: `SESSION_BOOTSTRAP.md — at warning on all three axes, and OVER ITS INCLUSIVE CEILING on maximum content-line bytes.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.14 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). ONE FIGURE IS SHARPENED HERE BECAUSE IT MOVED AND BECAUSE ANOTHER LEAF NOW WAITS ON IT: the max-line axis is 1,039 B against a 768 B inclusive ceiling -- 135.3 percent, one table row -- where -2.4b recorded 787 B on the same axis, so this surface crossed its ceiling and kept going. BOTH ESCAPES ARE CLOSED IN ADVANCE: the doctrine says the debt exception "can never excuse ceiling overflow", and .17 forbids raising the ceiling to make a breach disappear. -3.3 CANNOT REGISTER THE CONTAINMENT CHECK UNTIL THIS IS REPAIRED, which is the ratchet working rather than a new constraint.`
  Verification: `SPLIT 2026-08-17 ON A DOCTRINAL DIFFERENCE, NOT A SIZE JUDGEMENT, and the seam is the doctrine's own two sentences rather than this session's. THE MEASURED SHAPE AT 97bb470: 196 lines / 14,833 B / 1,039 B worst line, against a 260 / 17,408 / 384 health target, a 172 / 11,528 warning milestone and a 352 / 23,552 / 768 inclusive ceiling. That reads OVER-CEILING on max_line_bytes and warning on lines and bytes -- AND THOSE TWO STATES ARE NOT THE SAME KIND OF THING. Actual usage above an inclusive ceiling is on the doctrine minimum-fail list with NO escape: "the debt exception ... can never excuse ceiling overflow", and .17 forbids raising the ceiling. A surface at WARNING is compliant so long as its remediation is owned -- the fail item is "warning without an owned remediation" -- and it IS owned, which is why the checker landed at -3.2 names the width axis and says nothing about the other two. One half is a breach that must clear before -3.3 can register anything; the other is a debt that is behaving exactly as the doctrine designed. EXACTLY ONE LINE IS OVER THE CEILING and the census is re-runnable: of 196 lines, 1 exceeds 768 B (line 113, the Tier-3 table row for the Knowledge Map at 1,039 B) and 2 exceed the 384 B target (the second is line 114 at 489 B, which is also the debt baseline's pinned max_line_bytes -- so clearing the breach returns this axis to its pinned baseline exactly, and no baseline moves). THE WIDTH BREACH IS A LIFT, NOT A REWRITE: a GFM row is one line whatever it holds, so a multi-step PROCEDURE written into a cell is a width breach by construction, and the repair moves the run out of the container it does not fit while preserving every word -- TOOLBOX.md section 7's own operation, proved with prove_clauses_unchanged.py --allow-move plus an explicit comparison of the moved run. THE OTHER HALF IS DELIBERATELY NOT ATTEMPTED HERE, and the reason is that it is a real editorial decision rather than a mechanical one: leaving warning needs -3,305 B and -24 lines out of a TIER-1 MANDATORY READ whose every section was placed deliberately -- the settled-adjudication section says in its own words why it is in this surface and not in a decision record. Choosing what leaves is an argument that deserves its own slice, and making it silently inside a width repair is the bulk normalization TOOLBOX.md section 10 measured at 22 landed records. THE SPLIT ALSO FIXES AN OWNERSHIP DEFECT THIS LEAF WOULD OTHERWISE CREATE: docs/live-doc-registry.json names this surface's remediation_owner as LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.15, an id in a file closed to writes, and closing -3.8 whole on a width repair would leave a live warning debt owned by a node that can never act -- which is precisely the class -3.2's C2 leg now gates and -3.16 owns. -3.8b takes that pointer. NO BYTE OF SESSION_BOOTSTRAP.md, THE REGISTRY OR ANY CHECK MOVED IN THIS COMMIT: it registers two children and nothing else.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8a`
  Status: `pending`
  Goal: `Clear the one line of SESSION_BOOTSTRAP.md that exceeds its 768 B inclusive ceiling on maximum content-line bytes, by LIFTING the procedure out of the table cell that cannot hold it.`
  Acceptance: `THE SUBJECT IS MEASURED AND SINGULAR: line 113, the Tier-3 table's Knowledge Map row, 1,039 B against a 768 B inclusive ceiling (135.3 percent). No other line in the file exceeds it. THE OPERATION IS A LIFT AND THE WORD PROOF IS PART OF THE DELIVERABLE, never an afterthought: every word of the lifted run must survive, proved with python3 scripts/prove_clauses_unchanged.py --allow-move --ref HEAD SESSION_BOOTSTRAP.md, whose REMOVED list must be empty and whose ADDED list must be exactly the new connecting sentence. That mode is blind to REORDERING by construction (TOOLBOX.md section 7 says so in its own words), so it may not be the only proof: pair it with a direct comparison of the moved run's own word sequence either side. IT MAY NOT: raise or re-derive the ceiling, the health target or any milestone (.17); rewrite, compress or summarize the lifted prose -- a lift moves words, and shortening them is a different operation with a different acceptance; touch the transition_debt baseline, whose max_line_bytes is pinned at 489 and which the repair returns this axis to EXACTLY rather than below; or take on the lines/bytes warning, which is -3.8b's. VERIFY AT THE RESULT, NOT THE INTENT (0062): re-measure the file on all three axes and show max_line_bytes at or below 768 with the widest line named; python3 scripts/check_live_doc_containment.py no longer naming session-bootstrap, with the remaining breach set printed so the reduction is visible rather than asserted; all eight live_doc_inventory.py modes exit 0 including --debt with no baseline moved; bash scripts/check_doctrines.sh all 11 PASS, TABLE-RENDER-FIDELITY included, since the repair edits a table.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8b`
  Status: `pending`
  Goal: `SESSION_BOOTSTRAP.md is past its warning milestone on lines and bytes with less than one ordinary update of room before rollover — decide what leaves this Tier-1 read contract, and argue it.`
  Acceptance: `THIS IS AN EDITORIAL DECISION ABOUT A TIER-1 MANDATORY READ AND MUST BE ARGUED, NOT MEASURED INTO. RE-CONFIRM THE PREMISE FIRST: at 97bb470 the surface is 196 lines / 14,833 B against a 172 / 11,528 warning milestone and a 260 / 17,408 rollover-required milestone, so leaving warning costs -24 lines and -3,305 B, and rollover sits 2,575 B away against a measured transaction quantum of 5,880 B -- ONE ordinary update crosses it. THE QUANTUM CARRIES AN HONEST LIMIT INHERITED FROM .4b1 AND NOT TO BE RE-DERIVED CASUALLY: it rests on 8 growth commits, the widest headroom in its class on the thinnest evidence, so re-measure with --update-profile before treating 5,880 as settled. WHAT MAKES THIS HARD IS WHAT THE FILE IS: every section was placed deliberately and two of them say in their own words WHY they are in this surface rather than in a decision record -- the settled-adjudication section (BOOTSTRAP-READ-CONTRACT.4, which exists because a session read the owner quote, hit a contradicting instruction and raised it anyway) and the scratch-path section (whose own paragraph records that 0031 was violated twenty minutes after being read, and that no gate can close the class). Routing either to a pointer is exactly the move each argues against, so a leaf that does it must answer that argument rather than not notice it. IT MAY NOT: raise the health target or any milestone (.17, and .15's own words -- .4b1 derived the target from the file's contract, 10 sections x 26 lines, and lowering is free while raising needs a new reviewed authority record); widen the ceiling; or rewrite a landed decision record to absorb what it removes (0038, 0031). IT ALSO HOLDS THE POINTER: docs/live-doc-registry.json's session-bootstrap transition_debt names this leaf as remediation_owner from -3.8a onward, so closing this leaf without either clearing the debt or repointing it is the very defect -3.2's C2 leg gates. VERIFY AT THE RESULT: the surface's three axes re-measured, the debt either retired or re-pinned DOWNWARD with --debt green, and check_doctrines all 11 PASS.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.9`
  Status: `pending`
  Goal: `Three maintained_reference surfaces have no route from README.md at all — the class's bounded-navigation clause failing.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.15 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.10`
  Status: `pending`
  Goal: `The work-unit-id gate this class's authority rests on admits an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.16 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.11`
  Status: `pending`
  Goal: `ROADMAP.md — 13 of 18 phase sections over the per-part target, AND the whole surface 662 B past its inclusive aggregate ceiling; the worst part is a closed phase carrying its history inside a current-state read path.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.17 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). ---- AMENDED AT -3.1 ON A MEASUREMENT TAKEN AT 3591653, AND THE AMENDMENT IS WHY THIS LEAF IS NO LONGER ONLY A DEBT: ROADMAP.md is 188,054 B against limits.aggregate.ceiling.bytes 187,392 -- 100.4 percent, 662 B OVER AN INCLUSIVE ENFORCEMENT CEILING, which the doctrine's minimum fail list names outright and which the debt exception "can never excuse". It landed at 5dfb344 (SEMANTIC-INTROSPECTION-EXPANSION.16, 186,601 -> 188,054 B) and nothing observed it, because --debt maps limits.kind partitioned to the per_part dimension and therefore has NO dimension for a partitioned surface's aggregate, while --partitions prints 188,054 beside a `derived` verdict about the TARGET and never compares it to the ceiling. THE CEILING IS FROZEN AND DEBT-SIZED at roundup(baseline 185,517 + quantum 1,667), so the surface has consumed its whole owned allowance and gone past it. .17 forbids raising it and this leaf may not: the repair is the partition this leaf already owned -- move the closed phases' history out of a current-state read path -- and 662 B is the floor of that repair, never its target. A 662 B shave that clears the number and leaves 13 sections over target would be the make-the-breach-disappear move .17 names. THE OWNER FIELD IS ALSO STALE AND IS -3.16's: the registry still names LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.22a, an id in a file closed to writes. -3.3 CANNOT REGISTER THE CONTAINMENT CHECK UNTIL THIS IS REPAIRED.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.12`
  Status: `pending`
  Goal: `docs/decisions/ — 54 of 57 records over the contract-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.18 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something, and this leaf's own denominator has moved since it was written.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.13`
  Status: `pending`
  Goal: `docs/knowledge/ — 62 of 91 fact cards over the template-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.19 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something, and this leaf's own denominator has moved since it was written.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.14`
  Status: `pending`
  Goal: `docs/evidence/ — past its per-part target on the maximum-content-line axis.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.20 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.15`
  Status: `pending`
  Goal: `A fact card's reverify: leg asserts a quantity the instrument is designed to let move, so it goes false on the next ordinary commit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.21 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.16`
  Status: `pending`
  Goal: `Registry owner fields that cannot be completed: 42 name an id in a file closed to writes, and 2 of 15 transition-debt records name an owner that has REACHED A TERMINAL STATUS while the surface is still in the state the debt was pinned for.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.22 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). ---- WIDENED AT -3.1 ON A MEASUREMENT, AND THE WIDENING IS THE SAME PRINCIPLE ON A SECOND AXIS: the adopted subject is an owner that CANNOT be completed (its file is closed to writes); the measured addition is an owner that HAS ALREADY FINISHED. Over all 15 transition_debt records, resolving remediation_owner against the node-id domain and reading its STATUS, 2 name a `done` node while the surface is still in the pinned state -- task-trees -> LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2, which closed by ruling the target unreachable (0066) and left the debt with no live owner, and task-tree-index -> LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.12a, whose live successor work is the -2.6 chain. A 2-of-15 rate is a finding rather than cry-wolf, and both are real. THE COUNTS WILL HAVE MOVED: this rollover renumbers 27 leaves, so the 42 figure is a lower bound by the time this leaf runs and must be RE-DERIVED with the adopted set read from the trees rather than typed. THE MECHANICAL HALF BELONGS TO -3.2, NOT HERE: an owner's status is read by nothing today, and the leg that reads it is a compliance leg. This leaf repairs the declarations; that one asserts the property.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.17`
  Status: `pending`
  Goal: `The per-part target has one measured factor, and it drifts the target UPWARD as the collection grows — outcome (c) arriving through a factor.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.23 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. NOTE FOR WHOEVER PICKS IT: this rollover moves the collection's member count and therefore the measured multiplicand, which is an instance of the very drift this leaf is about.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.18`
  Status: `pending`
  Goal: `A control row that asserts a DEFECT expires when the defect is repaired — census the suite for rows that cannot survive their own leaf succeeding.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.26 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.19`
  Status: `pending`
  Goal: `Census docs/tasks/ for a task file carrying a DUPLICATE required-section heading, and decide whether anything watches it — the half of -2.31 that survives the seal.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.31 AT -3.1, AND IT IS THE ONE ADOPTION WHOSE SUBJECT THE ROLLOVER ITSELF NARROWED. Read that node in full: it is the authority and is POINTED AT rather than copied (0033, 0064 (b)). WHAT DIED WITH THE SEAL, STATED RATHER THAN LEFT TO BE DISCOVERED: that leaf's FIRST question was whether a byte repair inside docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md is PERMITTED AT ALL -- it weighed 0038/0031 against the argument that the damaged bytes are prose the insertion itself broke. -3.1 answered it by construction: that file is now `sealed`, a sealed unit is immutable, and the doctrine's minimum fail list names a mutable sealed unit outright. So the byte-repair half is DECIDED (forbidden) and the two damaged sites -- the split ## Metadata sentence and the run-on frontier narrative -- are frozen boundary facts (0064 (d)), exactly as the predecessor's six never-closed containers are. THIS IS A COST OF THE ROLLOVER AND IS RECORDED AS ONE. WHAT SURVIVES INTACT, and it is the transferable half that leaf already identified: (1) census docs/tasks/ for the class -- a task file carrying a duplicate required-section heading, or a required heading that is not the file's only one -- floored and re-runnable, with task_part_pressure_probe.py's ANATOMY leg as the existing reader; (2) decide whether an assertion belongs on it or whether 0047's prefer-removing-the-need applies; (3) the finding that NOTHING READS FRONTIER NARRATIVE PROSE -- frontier_integrity.py parses rows and index_frontier_agreement.py reads the index cell's head, so the paragraph telling a reader how to interpret the order column can contradict the table it explains with both legs green. IT MAY NOT write a byte into the sealed predecessor under any outcome.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.20`
  Status: `pending`
  Goal: `Register the genuinely-next leaf in the capability lanes whose own no-frontier text already NAMES its candidates — deliverable (3) of -2.30, one probe-and-pick PER LANE and not one act.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.32 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST with scripts/lane_frontier_census.py: this rollover changes the workable-leaf count and the governance share it reports.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.21`
  Status: `pending`
  Goal: `The Knowledge Map trie splits a node whose ROWS exceed the bound and has no branch for an INDEX node that is too WIDE — decide whether to paginate one, and on what.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.22`
  Status: `pending`
  Goal: `Mechanize the two adjectives of maintained_reference's "bounded complete mandatory index" that nothing asserts — the index's own SIZE, and a naming predicate that passes on an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.33 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST with scripts/mandatory_index_bound_probe.py, whose BOUND verdict moves with ordinary growth.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.23`
  Status: `pending`
  Goal: `A quantity whose referent is a RESOLVABLE repository object — a commit distance, a leaf id, a file — is checkable where a duration is not; classify that class and decide whether it gates.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.34 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.24`
  Status: `pending`
  Goal: `TOOLBOX section 6 makes exit 1 a BREACH and anything else THE CHECK IS BROKEN, but the floor-exit-code convention is not uniform across the instrument set — so a tripped floor can be indistinguishable from a finding, and sweep_controls.py reads it as one.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.35 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: scripts/check_live_doc_containment.py landed at -2.7a with the three-code convention already, so the population this leaf censuses has moved.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.25`
  Status: `pending`
  Goal: `The [[id]] cross-link population: repair the one truncated target, rule what a CROSS-DOMAIN [[TREE-ID]] reference is, and decide whether id resolution is gated at all.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.36 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.26`
  Status: `pending`
  Goal: `index_depth is a MINIMUM over routes, and a question-keyed index does not let the reader pick a route — rule what the class should measure, and repair it or state why not.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.38 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST with scripts/km_navigation_depth_probe.py, and reads its BASIS line before quoting any figure.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.27`
  Status: `pending`
  Goal: `DOCTRINE_ENFORCEMENT.md section 10 quotes a token read ceiling that was refined two months ago in the two documents that own it — census the class of superseded-measurement quotes and decide what, if anything, holds it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.39 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.28`
  Status: `pending`
  Goal: `Bring the one registry record over the derived per-record limit inside it — docs/live-doc-registry.json's task-trees record, 35,349 B against 32,768 B — without moving the limit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.41 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). NOTE FOR WHOEVER PICKS IT: the entered transition_debt in control_plane.tighter_limit.record_bytes names the PREDECESSOR id as its remediation_owner, so repointing it at this leaf's id is part of the repair rather than a separate chore -- and until then it is a third instance of -3.16's subject, inside the control plane itself.`
  Verification: `pending`
  Commit: `pending`

### Registered at `-3.1` — a lane whose own evidence consumes one part every ~45 commits

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.29`
  Status: `pending`
  Goal: `This adoption has now consumed two full 585,728 B parts in nine days; measure whether that is the collection's normal cost or this lane's, and decide whether anything should be done about it.`
  Acceptance: `THE SUBJECT IS MEASURED, NOT SUSPECTED (0066 (f)), AND IT IS THIS TREE'S OWN. LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION ran 44 commits over 5 days (2026-08-08 to 2026-08-13) and was sealed at 585,505 B; LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2 ran 49 commits over 4 days (2026-08-13 to 2026-08-17) from 12,105 B and was sealed at 569,131 B. So the lane consumes one part roughly every 45 commits, and this tree is the third in the chain. FIRST DELIVERABLE IS THE DENOMINATOR, because without it the number says nothing: task_part_pressure_probe.py reads this part's own p90 at 23,327 B against SEMANTIC-INTROSPECTION-EXPANSION's 17,061 and CLAIM-VERIFICATION-ADOPTION's 21,411, so the containment lane is NOT an outlier among active trees and the honest question is about the collection's per-commit evidence cost, not about this lane's discipline. SECOND, THE ANATOMY: 0061 measured evidence at 29.6 percent of docs/tasks/ and 0066 re-measured this part's evidence leg at 1,242,990 B collection-wide; re-derive both with the ANATOMY and EVIDENCE FLOOR legs and separate what COMMIT.md step 2 and DOCTRINE_ENFORCEMENT.md section 6 PROTECT from what is accretion. THREE OUTCOMES ARE ADMISSIBLE AND ONE IS NOT: (a) this is the contract's own cost and the rollover cadence is the containment operating correctly -- an honest zero and a real result; (b) a specific accretion class is identified and removed with a rule; (c) the per-part ceiling or the trigger is wrong and a NEW authority record says so. WHAT IS FORBIDDEN is raising the ceiling or the trigger to lengthen the cadence (.17), and equally forbidden is trimming a leaf's Verification Log to buy bytes -- .16/.16b/.16b3 each refused exactly that, and 0061 (b) is why. IT MAY NOT re-derive or move any bound; if the answer is (c) it registers the authority record and stops.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

**Orders were the predecessor's own, compacted, until `-3.2` ran.** `-3.1` carried the 27 adopted
leaves in the order the sealed tree's frontier recorded, so the priority survived the move and was
re-derivable rather than re-chosen; `-3.29` was native and appended.

**ORDERS ARE RE-DERIVED WHEN A LEAF'S OWN MEASUREMENT CHANGES THE PRIORITY, and every such
change is recorded in the Changelog below rather than left to be inferred.** That is a narrower
licence than it sounds: the order column is `docs/TASK_TREE.md`'s *PNT Selection Rules* input and
the one thing a recoverability probe cannot see in a table's words, so it moves on a measurement
and never on taste.

**`-3.2` was the first such move.** That leaf landed the compliance legs and the
checker's verdict on this tree is RED with four named breaches. Three leaves own them — `-3.8`,
`-3.11` and `-3.16` — and until all three land, `-3.3` cannot register the check in any gate,
because a check that reports a live breach cannot be wired into one. So those three take orders
`1`–`3`, `-3.3` leaves the ordered frontier as `blocked` (`docs/TASK_TREE.md` *Current Frontier
Rules*: a blocked node stays out until unblocked), and every other leaf keeps its relative order.
Nothing was reprioritized on taste: a live over-ceiling breach is the doctrine's one class with
**no** escape — the debt exception *"can never excuse ceiling overflow"* — so it outranks an audit.

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1` | `done` | **The rollover landed.** Predecessor `sealed` at **569,053 B of 585,728 B** (+151 B, no breach); 27 leaves adopted, 0 closed, 1 narrowed in writing; both index rows swapped; all 11 doctrines PASS. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2` | `done` | **The compliance legs landed and the verdict is RED — argued, not incidental.** 4 named breaches over 40 limited records: 2 ceilings (`-3.8`, `-3.11`) and 2 debt owners that have already finished (`-3.16`). 44 self-test rows; `L1`/`L2` prove the two constants load-bearing by rebinding them. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3` | `blocked` | Registration — the layer that turns the checker into a gate. **Out of the ordered frontier until `-3.8`, `-3.11` and `-3.16` land**: a check reporting a live breach cannot be wired into one. Unblock by RUNNING it, never by reading a commit log. |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4` | `pending` | `DEVELOPMENT_NOTES.md` — the last unclassified `rolling_ledger` requirement set. |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.5` | `pending` | The mdBook and `USER_GUIDE.md` — classify, most likely `maintained_reference`. |
| 7 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.6` | `pending` | The routing re-audit — the doctrine's *"a route ending at an uncontrolled neighbour"* fail item. |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.7` | `pending` | `docs/coverage-baseline.md` — chronology inside a `bounded_snapshot`. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8` | `active` | **Split into `-3.8a` / `-3.8b`** — a breach with **no** escape and a warning that is **compliant while owned** are not the same kind of thing, and the doctrine says so in its own words. |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8a` | `pending` | **The one line over the ceiling**: line 113, **1,039 B vs 768** (135.3 %), 1 of 196. A **lift**, not a rewrite — a GFM row is one line whatever it holds. Blocks `-3.3`. |
| 4 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8b` | `pending` | Past **warning** on lines and bytes with **2,575 B** to rollover against a **5,880 B** quantum — one ordinary update. An editorial call on a Tier-1 read contract, argued rather than measured into. |
| 9 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.9` | `pending` | Three `maintained_reference` surfaces reachable from `README.md` by no route at all. |
| 10 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.10` | `pending` | The work-unit-id gate this class's authority rests on admits an ordinary filename. |
| 2 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.11` | `pending` | **The second live ceiling breach**, found at `-3.1`, unobserved since `5dfb344` and now named on every run: `ROADMAP.md` **188,054 B vs 187,392** (100.4 %). 662 B is the repair's FLOOR, never its target. Blocks `-3.3`. |
| 11 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.12` | `pending` | `docs/decisions/` — per-part debt. |
| 12 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.13` | `pending` | `docs/knowledge/` — per-part debt. |
| 13 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.14` | `pending` | `docs/evidence/` — the maximum-content-line axis. |
| 14 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.15` | `pending` | A `reverify:` leg that goes false on the next ordinary commit. |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.16` | `pending` | Owner fields that cannot be completed — **widened at `-3.1` and now GATED by `-3.2`**: 2 of 15 debt owners have already **finished** (`task-trees` → `-2.2`, `task-tree-index` → `.12a`). Blocks `-3.3`. |
| 15 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.17` | `pending` | A measured factor that drifts the per-part target upward as the collection grows. |
| 16 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.18` | `pending` | Control rows that expire when their own leaf succeeds. |
| 17 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.19` | `pending` | **Narrowed by the seal**: the byte-repair question is answered (forbidden); the class census survives. |
| 18 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.20` | `pending` | The capability lanes whose no-frontier text already names its candidates. |
| 19 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.21` | `pending` | The trie has no branch for an index node that is too **wide**. |
| 20 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.22` | `pending` | The two unasserted adjectives of *"bounded complete mandatory index"*. |
| 21 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.23` | `pending` | The claim class whose referent is a resolvable repository object. |
| 22 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.24` | `pending` | The floor-exit-code convention that is not uniform across the instrument set. |
| 23 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.25` | `pending` | The `[[id]]` cross-link population. |
| 24 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.26` | `pending` | `index_depth` is a minimum over routes the reader does not choose. |
| 25 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.27` | `pending` | A superseded measurement quoted in `DOCTRINE_ENFORCEMENT.md` §10. |
| 26 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.28` | `pending` | The one registry record over the per-record limit `-2.7a` derived. |
| 27 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.29` | `pending` | **Native to this tree.** Two parts in nine days — measure the denominator before concluding anything. |

## Decisions

- **The rollover is executed, not re-decided.** `0062` set the trigger (*a part is rolled over when
  it cannot absorb one more update*), `0064` settled what happens to open work (*the successor
  adopts; the sealed part records only the `- Successor:` field*). This tree is the **third**
  execution of that pair and mints no fourth record — a rule re-argued at every execution is not a
  rule.
- **Ids follow the predecessor's frontier order, compacted.** The order column is
  `docs/TASK_TREE.md`'s *PNT Selection Rules* input and is the one thing a recoverability probe
  cannot see in a table's words ([`0069`](../decisions/0069-a-standard-and-a-view-under-one-cap.md)'s
  amendment), so it is carried rather than re-chosen.
- **A partial death is written down, not absorbed.** `-3.19` inherits a leaf whose first question
  the seal answers. `0064` says a leaf whose reason to exist died with the predecessor is closed
  with that reason; a leaf that loses *half* its reason is adopted with the loss stated. Silently
  adopting the whole thing would leave a session re-opening a question this commit closed.
- **Findings measured while picking a leaf are registered against the leaf that owns the surface,
  never as a new leaf beside it.** The `ROADMAP.md` aggregate breach goes to `-3.11` and the
  terminal-owner class to `-3.16`, because both surfaces already have an owner and a second owner
  for one subject is what [`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(b)
  refuses. Only `-3.29`, whose subject is the *collection*, is new.

## Open Questions

- Whether the containment lane's own evidence cost is the contract's or the lane's — `-3.29`, with
  the denominator required before any conclusion.
- Whether `-3.2`'s compliance verdict should land RED or be sequenced behind the two repairs. The
  adopted acceptance requires the choice to be argued; `-3.2` records the argument either way.

## Blockers

- `-3.3` is blocked on `-3.8`, `-3.11` **and** `-3.16`: a check that reports a live breach cannot
  be registered in a gate that blocks commits. **The blocker list grew from two to three when
  `-3.2` ran** — the terminal-owner leg fired on two records nobody had counted as a registration
  blocker, which is the leg working rather than a scope change. **Unblock condition:**
  `python3 scripts/check_live_doc_containment.py` exits **0**, tested by running it and never by
  reading a commit log (`-2.4b`'s lesson, `-2.7b`'s shape).
- `TASK-LEAF-COMMIT-SHADOW.2` remains stated where it is owned
  ([`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(d)).

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-17` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8` | **Re-confirm the adopted premise, then split on what the measurement shows.** `python3 scripts/live_doc_inventory.py --debt` for the pinned baseline and the live state; a per-line byte census of `SESSION_BOOTSTRAP.md` locating every line over the ceiling **and** over the target; `python3 -c` through `live_doc_inventory.milestone_state` for the three-axis verdict; `git show` of the sealed predecessor's `.15` node for the acceptance this leaf inherits; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`; `bash scripts/check_doctrines.sh`. | **SPLIT on a doctrinal difference rather than a size judgement.** The surface reads **196 / 14,833 / 1,039** against a **260 / 17,408 / 384** target and a **352 / 23,552 / 768** ceiling — `OVER-CEILING` on width, `warning` on lines and bytes — **and those are not the same kind of state**. Above an inclusive ceiling there is **no** escape (*"the debt exception … can never excuse ceiling overflow"*, and `.17` forbids raising it); at warning a surface is **compliant while its remediation is owned**, which is why `-3.2`'s checker names the width axis and is silent on the other two. **Exactly one line is over**: line 113, the Tier-3 Knowledge Map row, **1 of 196**, with the second-widest at **489 B** — which is also the debt's pinned `max_line_bytes`, so clearing the breach returns that axis to its baseline **exactly** and no baseline moves. **The split also removes an ownership defect this leaf would otherwise create:** the registry names `.15` — an id in a file closed to writes — as this surface's `remediation_owner`, so closing `-3.8` whole on a width repair would leave a live warning debt owned by a node that can never act, the exact class `-3.2`'s `C2` leg now gates. `-3.8b` takes the pointer. **Nothing moved:** no byte of `SESSION_BOOTSTRAP.md`, the registry or any check. |
| `2026-08-17` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2` | **Write the leg, then prove the leg — and prove the proof.** `python3 scripts/check_live_doc_containment.py --self-test` (23 → **44** rows) and the live run; an in-process liveness probe rebinding `TERMINAL_STATUSES` and `AGGREGATE_CEILING["partitioned"]` and requiring the affected rows to FLIP, later promoted into the self-test as rows `L1`/`L2`; `git grep` for every caller of `registered_doctrines()`; a direct call of `check_compliance` for the floor the registry legs make unreachable; `bash scripts/check_doctrines.sh`; all eight `python3 scripts/live_doc_inventory.py` modes; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py --check`; `bash scripts/check_markdown_tables.sh`; `cargo check --all-targets`, `cargo fmt --all --check`; `python3 scripts/sweep_controls.py` **last, on a quiescent, staged tree**. | **THE CHECKER IS COMPLETE AND ITS VERDICT ON THIS TREE IS RED — four named breaches, none repaired here, and that is the argued outcome rather than an unfinished one.** Repairing a breach inside the leaf that first mechanized its detection erases the evidence in the same commit; every breach is another leaf's declared subject; and the check is registered nowhere until `-3.3`, so a red verdict blocks no commit today. **Three legs.** `C1` compares actual against the **inclusive ceiling**, dispatched on `limits.kind` through a declared table — and a kind absent from that table is an **instrument fault**, never a silent skip. `C2` requires a surface past a declared target to carry a `transition_debt` whose owner has **not already finished**, which is the adopted acceptance's own computed clause and fires at the moment the old prose went silent. `C3` holds `generation_or_retrieval_checks` against the driver — **24 names across 22 records that nothing had ever read**. **The measured set is printed beside the verdict**: 40 limited records across all four kinds, 14 aggregate and 7 per-part ceilings over **753 parts**, 11 surfaces past a target, 24 named checks resolved. **`C5`/`C5b` pin the inclusive boundary from both sides**; `C10`/`C11`/`C12` give **three owner statuses opposite verdicts on one code path**; **`L1`/`L2` rebind the two constants in process and require the rows to flip**, so the table entry that catches this leaf's own finding is proved load-bearing. **A defect in this leaf's code was found by the probe and not by review**: the breach message divided by the ceiling, so a declared `0` turned a real breach into `ZeroDivisionError` and thence into exit 2 — a breach dressed as a broken instrument. Guarded. **Two honest limits stated rather than discovered**: the `navigation` dimension's state is `--authority`'s and is not recomputed here (which is exactly the 15 − 4 = 11 above), and an owner living in a **sealed** tree is deliberately not asserted — that class is `-3.16`'s and covers 42+ fields, the cry-wolf rate `-2.28` dropped an assertion over. **TWO CONTROLS WERE RED AND BOTH WERE `-3.1`'s DAMAGE**, recorded rather than quietly repaired because the process miss is the finding: `-3.1` ran the driver, every mode and every doctrine but **not** `sweep_controls.py`, which is the only thing that observes the control surface. `control_partition_declarations.sh` rows `A`/`B`/`E`/`V1` reported **exit 9 — the mutation never landed** against literals the registry refresh moved; the durable repair its own note had prescribed twice is now performed (carriers **derived**), **28/4 → 32/0**. `control_task_index.py` row `M1` was a **real latent defect**: one `split("`")[1]` read both rollover directions, correct while every chain had two members and wrong on the first three-member chain — the artifact was right and the control was wrong. **26/0**. **Nothing else moved:** no ceiling, target, milestone or baseline; no registry byte; no registration anywhere. |
| `2026-08-17` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1` | **Measure the trigger, price the seal, then execute — and re-measure at the result rather than at the intent.** `python3 scripts/task_part_pressure_probe.py` before and after; `python3 scripts/rollover_minimal_cost_probe.py --part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2` and `--self-test`; `git cat-file -s` over the part's last ten revisions for the headroom history; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py` then `--check`; `bash scripts/check_doctrines.sh`; `bash scripts/check_markdown_tables.sh`; all eight `python3 scripts/live_doc_inventory.py` modes; `python3 scripts/check_live_doc_containment.py` and `--self-test`; `python3 scripts/lane_frontier_census.py`; `cargo check --all-targets`, `cargo test`, `cargo fmt --all --check`. | **The second rollover, and the trigger fired one commit after it was crossed.** `-2.7a` took the part **545,132 → 568,902 B**, headroom **40,596 → 16,826 B**, **1.74 → 0.72** transactions against a rollover-required threshold of **1** — under a fully green driver, because `limits.per_part.rollover` is an **instrument and not a gate** and says so in its own words. Sealed at **569,053 B of 585,728 B**, **+151 B**, mandatory write **59 B** of a **16,826 B** budget. **27 leaves adopted, 0 closed, 1 narrowed in writing** — `-3.19`, whose first question (*is a byte repair inside that file permitted at all?*) the seal **answers**, leaving the class census. **Three premise findings measured while picking the frontier leaf and registered against the surfaces that own them**, never as new leaves: a **second** live over-ceiling breach (`ROADMAP.md` **188,054 vs 187,392**, live since `5dfb344`, invisible because `--debt` gives a `partitioned` surface no aggregate dimension and `--partitions` prints the figure beside a verdict about the *target*) → `-3.11`; **2 of 15** transition-debt records naming an owner that has already **finished** → `-3.16`; and `generation_or_retrieval_checks`, a doctrine id in **22 of 40** records, **read by nothing** → `-3.2`. **TWO REGISTRY DECLARATIONS DRIFTED BECAUSE THIS COMMIT ADDS A MEMBER, AND THE SIDE EFFECT IS DISCLOSED RATHER THAN CLAIMED** — the same pair `-2.1` moved and for the same reason. `--partitions` and `--authority` went RED on the unmutated tree: `docs/tasks/` declared `multiplicand` **14** where the tree now measures **15** (the p90 nodes-per-part, re-measured by design), and `index_entries` **93** against a measured **94**. Refreshed to the measurement, which mechanically carries the derived per-part **health target** 348 → 358 lines / **22,528 → 23,552 B** and the unreachability bound 133,632 → **137,472 B**. **It is not progress and the number says so: parts over target is 46 of 94 at BOTH values.** That a measured factor drifts a target upward is `-3.17`'s registered subject, not something settled here. **What it does not claim:** the seal repays nothing — it freezes 569,053 B, `0061` §(a) unchanged; **no ceiling, milestone or debt baseline moved** and none was re-derived; no node status changed in the predecessor; and no surface's compliance with its declared limits is asserted anywhere. |

## Commit Log

| Leaf | Commit subject |
| --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1 — the trigger fired a commit too late` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2 — the compliance legs, and the verdict they land` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8 — a ceiling breach and an owned warning are not one leaf` |

## Changelog

| Date | Change |
| --- | --- |
| `2026-08-17` | Tree opened by `-3.1` as the successor of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`, which reached **0.7 ordinary updates of headroom**. 27 leaves adopted in the predecessor's frontier order; `-3.29` registered native. `-3.11`, `-3.16`, `-3.19` and `-3.2` carry dated amendments recording what `-3.1` measured or decided. |
| `2026-08-17` | `-3.2` done. The frontier was **reordered**, on the checker's own verdict: `-3.8` / `-3.11` / `-3.16` take orders `1`–`3` because each owns a breach that blocks registration, `-3.3` becomes `blocked` and leaves the ordered frontier, and every other leaf keeps its relative order. The reorder and its reason are recorded in the frontier narrative above. |
| `2026-08-17` | `-3.8` split into `-3.8a` (the width breach, order `1`) and `-3.8b` (the lines/bytes warning debt, order `4`). Orders re-derived: `-3.8b` is inserted at `4` because a Tier-1 mandatory read sitting **one ordinary update** from rollover-required outranks a classification audit, and every leaf below it shifts by one. |
