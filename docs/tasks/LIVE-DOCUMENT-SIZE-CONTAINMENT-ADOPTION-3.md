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
  Status: `pending`
  Goal: `Extend scripts/check_live_doc_containment.py with the COMPLIANCE legs over the surface set -- the doctrine's remaining minimum-list classes -- computed from the control plane -2.7a validated.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7b AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). ---- FOUR PREMISE FACTS WERE RE-MEASURED AT 3591653 WHILE PICKING THIS LEAF, AND THREE OF THEM MOVE THE ADOPTED ACCEPTANCE. They are recorded here because a premise correction found before the work is worth more than one found after it, and because the adopted text is now frozen and cannot carry them. (1) THERE ARE TWO LIVE OVER-CEILING BREACHES, NOT ONE. The adopted acceptance says EXACTLY ONE and names session-bootstrap (limits.ceiling.max_line_bytes 1,039 B vs 768, 135.3 percent, owner -3.8). The second is ROADMAP.md: limits.aggregate.ceiling.bytes 188,054 B against 187,392, 100.4 percent, 662 B over. It landed at 5dfb344 (SEMANTIC-INTROSPECTION-EXPANSION.16) and NOTHING OBSERVED IT, for a reason that generalizes: --debt derives its dimension from limits.kind and maps partitioned -> per_part, so a partitioned surface's AGGREGATE ceiling has no dimension at all, while --partitions prints the aggregate figure (188,054) beside a `derived` verdict about the TARGET and never compares it to the ceiling. A number printed next to a green word is not a checked number. Owner is -3.11 by amendment, not a new leaf. (2) THE bounding_operation PREMISE IS HALF FALSIFIED AND THE SHARP HALF IS DIFFERENT FROM THE ONE ADOPTED. The adopted text says the field exists in 6 places and every one holds prose, and asks for a resolvable companion. Five of the six ALREADY HAVE ONE -- development-notes's five unmet containment requirements each carry an `owner`, and --operations already REQUIRES it to resolve against docs/tasks/ -- and the sixth (roadmap limits.file_count) is `derived` with operation_exists true, so it needs no owner. What nothing asserts is the acceptance's own COMPUTED clause: an owner's STATUS is never read. Measured over all 15 transition_debt records, 2 name a TERMINAL owner while the surface is still in the state the debt was pinned for -- task-trees -> -2.2 (done) still over-target, and task-tree-index -> .12a (done) still past rollover. A 2-of-15 rate is a finding, not cry-wolf. (3) A WHOLE REGISTRY KEY IS READ BY NOTHING. generation_or_retrieval_checks names a doctrine id in 22 of 40 records, and grep for registered_doctrines() finds exactly two callers -- the front-door generated_index leg in --partitions and the `reused` verdict leg in --operations -- neither of which touches it. That is DOCTRINE_ENFORCEMENT.md section 11's dangling promise over the exact key the class subtraction is supposed to be computed from, so the subtraction is not a reading exercise: it is a leg. (4) WHAT RE-CONFIRMED UNCHANGED: 0 per-part breaches over 4 collections and 270 parts once part_selector.exclude is honoured; ceiling semantics ARE per limits.kind, with all four values live (authority_governed 19, fixed_aggregate 13, operation_bounded 7, partitioned 1). ---- THE VERDICT THIS LEAF LANDS IS EXPECTED TO BE RED AND THAT IS NOT A DEFECT: repairing a breach inside the leaf that first mechanized its detection erases the evidence in the same commit and leaves no later run able to reproduce the finding, which is the self-authorizing shape this repository refuses everywhere else. The checker is registered NOWHERE until -3.3, so a red verdict blocks no commit today; -3.3 sequences behind -3.8 and -3.11. Whichever way the next session decides, the adopted acceptance requires the choice to be ARGUED and recorded.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`
  Status: `pending`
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
  Status: `pending`
  Goal: `SESSION_BOOTSTRAP.md — at warning on all three axes, and OVER ITS INCLUSIVE CEILING on maximum content-line bytes.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.14 AT -3.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)). ONE FIGURE IS SHARPENED HERE BECAUSE IT MOVED AND BECAUSE ANOTHER LEAF NOW WAITS ON IT: the max-line axis is 1,039 B against a 768 B inclusive ceiling -- 135.3 percent, one table row -- where -2.4b recorded 787 B on the same axis, so this surface crossed its ceiling and kept going. BOTH ESCAPES ARE CLOSED IN ADVANCE: the doctrine says the debt exception "can never excuse ceiling overflow", and .17 forbids raising the ceiling to make a breach disappear. -3.3 CANNOT REGISTER THE CONTAINMENT CHECK UNTIL THIS IS REPAIRED, which is the ratchet working rather than a new constraint.`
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

**Orders are the predecessor's own, compacted.** `-3.2` … `-3.28` carry the 27 adopted leaves in the
order the sealed tree's frontier recorded, so the priority survives the move and is re-derivable
rather than re-chosen. `-3.29` is native to this tree and is **appended, never inserted**.

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1` | `done` | **The rollover landed.** Predecessor `sealed` at **569,053 B of 585,728 B** (+151 B, no breach); 27 leaves adopted, 0 closed, 1 narrowed in writing; both index rows swapped; all 11 doctrines PASS. |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2` | `pending` | The compliance legs. Premise re-measured at `-3.1`: **two** live over-ceiling breaches (not one), `generation_or_retrieval_checks` read by **nothing** in 22 records, and an owner's **status** asserted nowhere. |
| 2 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3` | `pending` | Registration — the layer that turns the checker into a gate. Sequenced behind `-3.8` and `-3.11`: a check that lands RED cannot be registered. |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4` | `pending` | `DEVELOPMENT_NOTES.md` — the last unclassified `rolling_ledger` requirement set. |
| 4 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.5` | `pending` | The mdBook and `USER_GUIDE.md` — classify, most likely `maintained_reference`. |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.6` | `pending` | The routing re-audit — the doctrine's *"a route ending at an uncontrolled neighbour"* fail item. |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.7` | `pending` | `docs/coverage-baseline.md` — chronology inside a `bounded_snapshot`. |
| 7 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8` | `pending` | **A live ceiling breach**, and one of the two that block `-3.3`: max-line **1,039 B vs 768**, up from 787 B at `-2.4b`. |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.9` | `pending` | Three `maintained_reference` surfaces reachable from `README.md` by no route at all. |
| 9 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.10` | `pending` | The work-unit-id gate this class's authority rests on admits an ordinary filename. |
| 10 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.11` | `pending` | **The second live ceiling breach**, found at `-3.1` and unobserved since `5dfb344`: `ROADMAP.md` **188,054 B vs 187,392**. Blocks `-3.3`. |
| 11 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.12` | `pending` | `docs/decisions/` — per-part debt. |
| 12 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.13` | `pending` | `docs/knowledge/` — per-part debt. |
| 13 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.14` | `pending` | `docs/evidence/` — the maximum-content-line axis. |
| 14 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.15` | `pending` | A `reverify:` leg that goes false on the next ordinary commit. |
| 15 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.16` | `pending` | Owner fields that cannot be completed — **widened at `-3.1`**: 2 of 15 debt owners have already **finished**. |
| 16 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.17` | `pending` | A measured factor that drifts the per-part target upward as the collection grows. |
| 17 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.18` | `pending` | Control rows that expire when their own leaf succeeds. |
| 18 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.19` | `pending` | **Narrowed by the seal**: the byte-repair question is answered (forbidden); the class census survives. |
| 19 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.20` | `pending` | The capability lanes whose no-frontier text already names its candidates. |
| 20 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.21` | `pending` | The trie has no branch for an index node that is too **wide**. |
| 21 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.22` | `pending` | The two unasserted adjectives of *"bounded complete mandatory index"*. |
| 22 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.23` | `pending` | The claim class whose referent is a resolvable repository object. |
| 23 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.24` | `pending` | The floor-exit-code convention that is not uniform across the instrument set. |
| 24 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.25` | `pending` | The `[[id]]` cross-link population. |
| 25 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.26` | `pending` | `index_depth` is a minimum over routes the reader does not choose. |
| 26 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.27` | `pending` | A superseded measurement quoted in `DOCTRINE_ENFORCEMENT.md` §10. |
| 27 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.28` | `pending` | The one registry record over the per-record limit `-2.7a` derived. |
| 28 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.29` | `pending` | **Native to this tree.** Two parts in nine days — measure the denominator before concluding anything. |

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

- `-3.3` is blocked on `-3.8` **and** `-3.11`: a check that reports a live breach cannot be
  registered in a gate that blocks commits. Unblock condition: both surfaces at or below their
  inclusive ceilings, verified by running `scripts/check_live_doc_containment.py` rather than by
  reading a commit log.
- `TASK-LEAF-COMMIT-SHADOW.2` remains stated where it is owned
  ([`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(d)).

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-17` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1` | **Measure the trigger, price the seal, then execute — and re-measure at the result rather than at the intent.** `python3 scripts/task_part_pressure_probe.py` before and after; `python3 scripts/rollover_minimal_cost_probe.py --part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2` and `--self-test`; `git cat-file -s` over the part's last ten revisions for the headroom history; `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py` then `--check`; `bash scripts/check_doctrines.sh`; `bash scripts/check_markdown_tables.sh`; all eight `python3 scripts/live_doc_inventory.py` modes; `python3 scripts/check_live_doc_containment.py` and `--self-test`; `python3 scripts/lane_frontier_census.py`; `cargo check --all-targets`, `cargo test`, `cargo fmt --all --check`. | **The second rollover, and the trigger fired one commit after it was crossed.** `-2.7a` took the part **545,132 → 568,902 B**, headroom **40,596 → 16,826 B**, **1.74 → 0.72** transactions against a rollover-required threshold of **1** — under a fully green driver, because `limits.per_part.rollover` is an **instrument and not a gate** and says so in its own words. Sealed at **569,053 B of 585,728 B**, **+151 B**, mandatory write **59 B** of a **16,826 B** budget. **27 leaves adopted, 0 closed, 1 narrowed in writing** — `-3.19`, whose first question (*is a byte repair inside that file permitted at all?*) the seal **answers**, leaving the class census. **Three premise findings measured while picking the frontier leaf and registered against the surfaces that own them**, never as new leaves: a **second** live over-ceiling breach (`ROADMAP.md` **188,054 vs 187,392**, live since `5dfb344`, invisible because `--debt` gives a `partitioned` surface no aggregate dimension and `--partitions` prints the figure beside a verdict about the *target*) → `-3.11`; **2 of 15** transition-debt records naming an owner that has already **finished** → `-3.16`; and `generation_or_retrieval_checks`, a doctrine id in **22 of 40** records, **read by nothing** → `-3.2`. **TWO REGISTRY DECLARATIONS DRIFTED BECAUSE THIS COMMIT ADDS A MEMBER, AND THE SIDE EFFECT IS DISCLOSED RATHER THAN CLAIMED** — the same pair `-2.1` moved and for the same reason. `--partitions` and `--authority` went RED on the unmutated tree: `docs/tasks/` declared `multiplicand` **14** where the tree now measures **15** (the p90 nodes-per-part, re-measured by design), and `index_entries` **93** against a measured **94**. Refreshed to the measurement, which mechanically carries the derived per-part **health target** 348 → 358 lines / **22,528 → 23,552 B** and the unreachability bound 133,632 → **137,472 B**. **It is not progress and the number says so: parts over target is 46 of 94 at BOTH values.** That a measured factor drifts a target upward is `-3.17`'s registered subject, not something settled here. **What it does not claim:** the seal repays nothing — it freezes 569,053 B, `0061` §(a) unchanged; **no ceiling, milestone or debt baseline moved** and none was re-derived; no node status changed in the predecessor; and no surface's compliance with its declared limits is asserted anywhere. |

## Commit Log

| Leaf | Commit subject |
| --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.1 — the trigger fired a commit too late` |

## Changelog

| Date | Change |
| --- | --- |
| `2026-08-17` | Tree opened by `-3.1` as the successor of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`, which reached **0.7 ordinary updates of headroom**. 27 leaves adopted in the predecessor's frontier order; `-3.29` registered native. `-3.11`, `-3.16`, `-3.19` and `-3.2` carry dated amendments recording what `-3.1` measured or decided. |
