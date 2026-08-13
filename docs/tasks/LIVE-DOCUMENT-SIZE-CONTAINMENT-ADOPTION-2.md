# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2: the containment adoption, continued past the part that ran out of room to record it

## Metadata

- Tree ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`
- Status: `active`
- Roadmap lane: Workflow / doctrine adoption — live-document containment
- Created: `2026-08-13`
- Last updated: `2026-08-13`
- Owner: repo-local workflow — opened under decision
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md), which
  settles what a rollover does with open work before any seal is performed.
- Continues: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` — sealed `2026-08-13` at **0.0 ordinary
  updates of headroom** (374 B under a frozen 585,728 B per-part ceiling) by
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1`, under
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md). That file
  stays a **live** member of `docs/tasks/` and the authority for everything it records: 67 node
  records, its Verification and Commit logs, and the frozen `## Current Frontier` its 20 open
  leaves were adopted from. Read it for any `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.*` id —
  this tree continues the work, it does not restate or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

**This tree was registered BEFORE the rollover it performs, and that ordering is the point.**
The predecessor had **374 B** of headroom under a frozen ceiling — it could not afford to
register the leaf that would seal it, and a leaf cannot be completed without writing its
`Verification:` into the file that owns it (`COMMIT.md` step 2). So the owner of the rollover is
the tree that receives the work, not the tree that hands it over.

## Goal

Continue the live-document size-containment adoption in a part that has room to record it, and
perform the boundary move that gets it there: seal
[`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`](LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md) inside
its remaining 374 B, adopt its **20 open leaves**, and carry the adoption's unfinished
mandate — per-part targets, the ungated rollover trigger, the unrouted `maintained_reference`
surfaces — to completion under ids this tree can actually write against.

## Non-Goals

- Restating, summarizing or re-deriving anything the predecessor recorded. Its 67 node records,
  its Verification Log and its Commit Log stay authoritative and stay resolvable, there and in
  [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be the shadow
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by deletion
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md),
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)).
- Changing any node status in the predecessor. A rollover changes none (`0062` §(c),
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(d)); its
  8 open containers and 20 `pending` leaves are boundary facts in a frozen record.
- Repaying the predecessor's size baseline. An additive operation cannot
  ([`0061`](../decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md)
  §(a)); the seal **freezes** 585,505 B and claims nothing more.
- Raising, re-deriving or otherwise moving any ceiling to make the breach disappear — `.17`
  forbids it in its own words, and [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)
  §(a) removes the only reason anyone would want to.
- Gating the rollover trigger. That is `UNGATED-PRACTICE-AUDIT.10`'s subject, and the adopted
  `.16b3d` is its sibling one level down; neither is pre-empted here.

## Acceptance Criteria

- The predecessor is `sealed`, links to this tree in both directions, and its resulting size is
  at or below the frozen 585,728 B ceiling — no breach, declared or otherwise.
- Every one of the predecessor's 20 open leaves is either adopted under an id of this tree or
  explicitly closed with a reason; the mapping is complete and 1:1 in the direction it claims.
- `scripts/check_doctrines.sh` passes on all 11 registered doctrines, and
  `ENUMERATION-PARITY` holds both index pairs exact in both directions.
- The adoption's own remaining mandate is carried to completion under this tree's ids, to the
  standard the predecessor set: measurement before rule, control before claim, honest limit
  stated rather than discovered.

## Task Tree

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`
  Status: `active`
  Goal: `Continue the live-document containment adoption past a part that is out of headroom, starting with the rollover that moves the boundary.`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 … -2.21`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1`
  Status: `done`
  Goal: `Perform the atomic rollover the predecessor cannot afford to record: seal it inside 374 B, link both directions, and adopt its 20 open leaves under this tree's ids.`
  Acceptance: `THE COST IS MEASURED AND THE RULE IS SETTLED BEFORE THIS LEAF RUNS -- that is why it is registered in a commit that writes ZERO bytes into the part (0064 (e)). scripts/rollover_minimal_cost_probe.py reads the mandatory in-part write at 57 B against 374 B of headroom: the status token is FREE because `active` and `sealed` are both six characters, and the only other write anything reads is the `- Successor:` line gen_task_index holds in the ENUMERATION-PARITY identity tuple. 1,735 B was .16b3a's narrative, not a floor. WHAT THIS LEAF WRITES INTO THE SEALED PART, AND NOTHING ELSE: the status value, the successor field, and -- only if it still fits with room to spare -- a reader-safety clause on that same line, because the retained `## Current Frontier` keeps ordered `pending` rows that frontier_integrity.py is silent on by design (it asserts single-valuedness and node agreement, never liveness). Every byte beyond those is prose that belongs HERE, where there is room: the asymmetry IS the rule (0064 (c)). VERIFY THE RESULT AGAINST THE CEILING, not against the intent -- re-run the probe and task_part_pressure_probe.py and show the part at or below 585,728 B with the rollover leg reading `sealed` rather than `ROLLOVER`. THE ADOPTION IS THE OTHER HALF AND IT IS 20 ROWS, NOT 28: the part has 67 nodes, 28 open, of which 8 are CONTAINERS that need no successor id -- the count in the DEVELOPMENT_NOTES entry that opened this ("29 open nodes, 28 of them leaves") is wrong in both terms and is corrected additively at 0064 (f), never rewritten. Each adopted leaf gets a NEW id here naming the predecessor id it continues; the predecessor's Goal and Acceptance stay where they are and are POINTED AT, never copied (0033, 0058). A leaf whose reason to exist died with the predecessor is closed with that reason instead of adopted -- an honest zero is a result, and adopting all 20 without asking is the bulk normalization TOOLBOX.md section 10 records matching 22 landed records by accident. THE INDEX ROWS MOVE IN THE SAME COMMIT: the predecessor's 235 B row DEPARTS docs/TASK_TREE.md on reaching a terminal status (the table holds OPEN trees only) and this tree's row lands, which is what pays for it -- 384 B of headroom is why the row was deferred out of the registration commit at all. Regenerate docs/TASK_TREE_INDEX.md with scripts/gen_task_index.py; do not hand-edit it. WHAT IT MAY NOT DO: it may not raise or re-derive a ceiling (.17), may not delete or rewrite a landed byte of the predecessor (0038, 0031), may not change a node status there (0062 (c)), and may not claim the seal repays anything -- it FREEZES 585,354 B and 0061 (a) applies unchanged. ATOMIC: one commit, or a durable state exposes half a move.`
  Verification: `DONE 2026-08-13 ⇒ the atomic rollover, executed inside the bound its predecessor had left. WHAT WAS WRITTEN INTO THE SEALED PART, AND NOTHING ELSE: the status value (active -> sealed, +0 B, both words six characters) and one - Successor: line carrying a reader-safety clause, because the retained ## Current Frontier keeps 20 ordered pending rows that frontier_integrity.py is silent on BY DESIGN (it asserts single-valuedness and node agreement, never liveness). MEASURED AT THE RESULT, not at the intent: the part goes 585,354 -> 585,505 B against the frozen 585,728 B ceiling, +151 B, headroom 374 -> 223 B. NO BREACH, and no ceiling was raised, re-derived or approached from above -- the disposal .17 forbids was never reached. The pressure probe's ROLLOVER leg reads the part `sealed` rather than ROLLOVER, and rollover-required goes 1 -> 0 of 91 parts. THE ADOPTION IS 20 ROWS AND ZERO CLOSURES, and the zero is a measured result rather than a skipped question: a leaf qualifies for closure only if its reason to exist died with the predecessor, and all 20 are about OTHER surfaces (MEMORY.md, ROADMAP.md, docs/decisions/, the registry, the two gates) -- none about the sealed file. Ids were assigned in the PREDECESSOR'S OWN FRONTIER ORDER, 1..21 compacted to -2.2..-2.21, so the priority the predecessor recorded survives the move and is re-derivable rather than re-chosen. Each names the id it continues; no Goal or Acceptance was copied (0033, 0064 (b)) and no predecessor byte was deleted, rewritten or re-statused (0038, 0031, 0062 (c)). THE INDEX ROWS SWAPPED IN THIS COMMIT: the predecessor's 234 B row departed docs/TASK_TREE.md on reaching a terminal status and this tree's 301 B row landed, both inside the 384 B row budget -- the window goes 20,169 -> 20,236 B against a 20,480 B ceiling, headroom 311 -> 244 B, so the registration path .12a cleared stays open. CHECKS: bash scripts/check_doctrines.sh all 11 PASS; both ENUMERATION-PARITY pairs exact in both directions at 91 members; python3 scripts/frontier_integrity.py 91 trees / 0 violations, which is the leg that would have caught a row/node status disagreement across the 20 adopted pairs; python3 scripts/rollover_minimal_cost_probe.py --self-test 7 rows / 0 failed; docs/TASK_TREE_INDEX.md REGENERATED by scripts/gen_task_index.py, never hand-edited, and it carries the continuation in both directions; cargo check --all-targets and cargo fmt --all --check exit 0. WHAT IT DOES NOT CLAIM: the seal repays nothing -- it FREEZES 585,505 B and 0061 (a) applies unchanged; and the trigger that let a part reach 0.0 transactions is still ungated, which is UNGATED-PRACTICE-AUDIT.10's subject and -2.3's sibling.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — the rollover its predecessor could not afford to record`

### Adopted from the sealed predecessor at `-2.1`

Twenty leaves, ids assigned in the predecessor's own frontier order. Each names the id it continues; none copies it.

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2`
  Status: `pending`
  Goal: `Settle the per-part target: re-derive it from the evidence contract, or record it unreachable for the floored parts with a named authority.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3c AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3`
  Status: `pending`
  Goal: `Gate the rule .16b3b could only write as prose — a task file's Last-updated field may not grow. It also builds the HOST the sibling gate reuses (0065).`
  Acceptance: `BOUND BY 0065 BEFORE IT IS PICKED, and the binding is not optional: this leg goes INSIDE MEMORY-ARCH on the .26 precedent and MAY NOT MINT A TWELFTH DOCTRINE — a twelfth carrying this subject falsifies 0065 rather than implementing it. It runs BEFORE UNGATED-PRACTICE-AUDIT.10 and its by-product is that leaf's harness: the git show HEAD: per-part comparison, the new-file case, and the stated choice of worktree / index / --cached. Build it as a reusable predicate over one part, not as a one-off over one field. ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3d AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4`
  Status: `pending`
  Goal: `Three canonical collections have no member-removing operation, so their file-count and aggregate limits cannot be derived at all — docs/decisions/, docs/knowledge/, docs/evidence/.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.19 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5`
  Status: `pending`
  Goal: `KNOWLEDGE_MAP.md has no shards and therefore no bounded root view — the generated_projection class's only two size requirements.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.21 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6`
  Status: `pending`
  Goal: `docs/TASK_TREE_INDEX.md — the front door .16b1 minted is itself a monotone projection with zero shards.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.24 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7`
  Status: `pending`
  Goal: `Build the ANVIL-local data registry and its single deterministic checker.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6b AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.8`
  Status: `pending`
  Goal: `Register the check in every enforcement layer, and prove it can fire.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.7 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.9`
  Status: `pending`
  Goal: `DEVELOPMENT_NOTES.md — audit for partitioning, decision-record routing, or frozen_legacy.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.9 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.10`
  Status: `pending`
  Goal: `The mdBook and USER_GUIDE.md — classify, most likely maintained_reference.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.11 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.11`
  Status: `pending`
  Goal: `The routing re-audit: prove no bounded surface routes overflow into an uncontained neighbour, and diff the census against .3's baseline.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.12b AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12`
  Status: `pending`
  Goal: `MEMORY.md — its line cap is vestigial and its byte headroom is thinning.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.13 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.13`
  Status: `pending`
  Goal: `docs/coverage-baseline.md — past rollover on LINES, the cause being chronology inside a bounded_snapshot.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.14 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.14`
  Status: `pending`
  Goal: `SESSION_BOOTSTRAP.md — at warning on all three axes, with less than one ordinary update of room.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.15 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.15`
  Status: `pending`
  Goal: `Three maintained_reference surfaces have no route from README.md at all — the class's bounded-navigation clause failing.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.17 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.16`
  Status: `pending`
  Goal: `The work-unit-id gate this class's authority rests on admits an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.18 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.17`
  Status: `pending`
  Goal: `ROADMAP.md — 13 of 18 phase sections over target, the worst a closed phase carrying its history inside a current-state read path.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.22a AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.18`
  Status: `pending`
  Goal: `docs/decisions/ — 54 of 57 records over the contract-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.22b AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.19`
  Status: `pending`
  Goal: `docs/knowledge/ — 62 of 91 fact cards over the template-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.22c AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.20`
  Status: `pending`
  Goal: `docs/evidence/ — past its per-part target on the maximum-content-line axis.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.22d AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.21`
  Status: `pending`
  Goal: `A fact card's reverify: leg asserts a quantity the instrument is designed to let move, so it goes false on the next ordinary commit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.23 AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `done` | **The rollover landed.** Predecessor `sealed` at **585,505 B of 585,728 B** (+151 B, no breach); 20 leaves adopted, 0 closed; both index rows swapped; all 11 doctrines PASS. |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2` | `pending` | Adopted from `.16b3c`, the predecessor's frontier order preserved. Settle the per-part target: re-derive it from the evidence contract, or record it unreachable for the floored parts with a named authority. |
| 2 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3` | `pending` | Adopted from `.16b3d`, the predecessor's frontier order preserved. Gate the rule .16b3b could only write as prose — a task file's Last-updated field may not grow. |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4` | `pending` | Adopted from `.19`, the predecessor's frontier order preserved. Three canonical collections have no member-removing operation, so their file-count and aggregate limits cannot be derived at all — docs/decisions/, docs/knowledge/, docs/evidence/. |
| 4 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5` | `pending` | Adopted from `.21`, the predecessor's frontier order preserved. KNOWLEDGE_MAP.md has no shards and therefore no bounded root view — the generated_projection class's only two size requirements. |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6` | `pending` | Adopted from `.24`, the predecessor's frontier order preserved. docs/TASK_TREE_INDEX.md — the front door .16b1 minted is itself a monotone projection with zero shards. |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7` | `pending` | Adopted from `.6b`, the predecessor's frontier order preserved. Build the ANVIL-local data registry and its single deterministic checker. |
| 7 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.8` | `pending` | Adopted from `.7`, the predecessor's frontier order preserved. Register the check in every enforcement layer, and prove it can fire. |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.9` | `pending` | Adopted from `.9`, the predecessor's frontier order preserved. DEVELOPMENT_NOTES.md — audit for partitioning, decision-record routing, or frozen_legacy. |
| 9 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.10` | `pending` | Adopted from `.11`, the predecessor's frontier order preserved. The mdBook and USER_GUIDE.md — classify, most likely maintained_reference. |
| 10 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.11` | `pending` | Adopted from `.12b`, the predecessor's frontier order preserved. The routing re-audit: prove no bounded surface routes overflow into an uncontained neighbour, and diff the census against .3's baseline. |
| 11 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12` | `pending` | Adopted from `.13`, the predecessor's frontier order preserved. MEMORY.md — its line cap is vestigial and its byte headroom is thinning. |
| 12 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.13` | `pending` | Adopted from `.14`, the predecessor's frontier order preserved. docs/coverage-baseline.md — past rollover on LINES, the cause being chronology inside a bounded_snapshot. |
| 13 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.14` | `pending` | Adopted from `.15`, the predecessor's frontier order preserved. SESSION_BOOTSTRAP.md — at warning on all three axes, with less than one ordinary update of room. |
| 14 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.15` | `pending` | Adopted from `.17`, the predecessor's frontier order preserved. Three maintained_reference surfaces have no route from README.md at all — the class's bounded-navigation clause failing. |
| 15 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.16` | `pending` | Adopted from `.18`, the predecessor's frontier order preserved. The work-unit-id gate this class's authority rests on admits an ordinary filename. |
| 16 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.17` | `pending` | Adopted from `.22a`, the predecessor's frontier order preserved. ROADMAP.md — 13 of 18 phase sections over target, the worst a closed phase carrying its history inside a current-state read path. |
| 17 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.18` | `pending` | Adopted from `.22b`, the predecessor's frontier order preserved. docs/decisions/ — 54 of 57 records over the contract-derived per-part target. |
| 18 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.19` | `pending` | Adopted from `.22c`, the predecessor's frontier order preserved. docs/knowledge/ — 62 of 91 fact cards over the template-derived per-part target. |
| 19 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.20` | `pending` | Adopted from `.22d`, the predecessor's frontier order preserved. docs/evidence/ — past its per-part target on the maximum-content-line axis. |
| 20 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.21` | `pending` | Adopted from `.23`, the predecessor's frontier order preserved. A fact card's reverify: leg asserts a quantity the instrument is designed to let move, so it goes false on the next ordinary commit. |

**The 20 rows above are the predecessor's frontier, re-homed and re-ordered 1..20 with its relative priority intact.** They are *eligible*, not *validated*: each adopted acceptance still lives in the sealed file, and every predecessor leaf that ran its own first measurement step falsified something it had assumed ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)). Re-confirm the premise before working one.

## Decisions

- `2026-08-13`: **The successor owns the rollover, not the predecessor.** A seal is a write to
  the part being sealed, and the part being sealed is by definition the one with no room — so
  the leaf that performs it must be able to write its own `Verification:` somewhere else. This
  inverts the precedent at `.16b3a`, where a third tree sealed a part it did not continue; that
  worked because the sealing tree had headroom, and it is unavailable when a tree seals itself.
- `2026-08-13`: **The successor id is the predecessor's with an incremented `-N` suffix**, so a
  reader holding only a work-unit id can walk the chain and the two id domains stay disjoint
  without renumbering anything (`docs/TASK_TREE.md` *ID Rules*, `0062` §(d)) — the same form
  `STRUCTURED-EMISSION-EXPANSION-2` took.
- `2026-08-13`: **`- Continues:` is withheld until the seal.** The link is in the parity tuple
  in both directions; landing this side first would leave the pair one-directional for a
  commit, which is the state `0062` §(d) makes fail the commit.
- `2026-08-13`: **The `docs/TASK_TREE.md` row is deferred to the rollover commit**, where the
  predecessor's 234 B row departs and pays for it. Registering it here would leave that window
  at ~130 B — re-creating the blocker `.12a` spent a leaf clearing, for one commit's benefit
  ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(e)).
  Completeness is unaffected: [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md) is the
  complete member list and `ENUMERATION-PARITY` holds it exact. **Executed at `.1`:** 234 B out,
  301 B in, window headroom **311 → 244 B**, both rows inside the 384 B budget.
- `2026-08-13`: **`-2.3` and `UNGATED-PRACTICE-AUDIT.10` are settled EXPLICITLY NOT
  together** ⇒ [`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md). One host
  (`MEMORY-ARCH`), two leaves, `-2.3` first. `feedback_full_factorization` binds the
  *mechanism*, never the *work item* — merging them would have made a specified implementation
  wait on an open design question.
- `2026-08-13`: **Adopted ids follow the predecessor's own frontier ORDER, not its file order.**
  Orders `1,2,4,…,21` compact to `1..20` and become `-2.2 … -2.21`, so the priority the
  predecessor recorded is re-derivable rather than re-chosen — and a reader comparing the two
  files can check the mapping instead of trusting it. File order was the alternative and is
  meaningless as priority.
- `2026-08-13`: **Zero of the 20 were closed, and the zero is a result rather than a skipped
  question.** A leaf qualifies for closure only if its reason to exist died with the
  predecessor; all 20 are about *other* surfaces — `MEMORY.md`, `ROADMAP.md`,
  `docs/decisions/`, `docs/knowledge/`, the registry, the two ungated rules — and none about
  the sealed file. Adopting them **without asking** would have been the bulk normalization
  `TOOLBOX.md` §10 records matching 22 landed records by accident; adopting them **after
  asking** is a different act with the same output.

## Open Questions

- ~~Which of the 20 adopted leaves are still worth doing?~~ **Answered at `.1` for the
  *closure* question and deliberately left open for the *premise* question.** None qualified for
  closure (Decisions, above). Whether each leaf's stated premise still holds against today's
  registry is a different question, it is not answerable in a boundary move, and it is pushed
  into every adopted node's own acceptance as a re-confirmation step — which is where the
  predecessor's own leaves kept finding their premises false.
- ~~Does the adopted `-2.3` merge with `UNGATED-PRACTICE-AUDIT.10`?~~ **Answered: explicitly
  NOT one leaf, but one HOST** ⇒ [`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md).
  `-2.3` is fully specified and deadlock-free; `.10` still owns an open design question, so
  merging would put a ready implementation behind an unready one. Both legs land **inside
  `MEMORY-ARCH`** on the `.26` precedent, **neither may mint a twelfth doctrine**, and `-2.3`
  runs first because the per-part change harness is its by-product.

## Blockers

- None. The predecessor's headroom was the blocker,
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(a) measured
  it away, and `.1` discharged it: the part is `sealed` at **585,505 B of 585,728 B** and the
  collection reports **rollover-required 1 → 0 of 91 parts**. No ceiling was breached, raised or
  re-derived.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | **Execution.** `python3 scripts/rollover_minimal_cost_probe.py --self-test`; `python3 scripts/task_part_pressure_probe.py` (the ROLLOVER leg, read at the *result*); `python3 scripts/frontier_integrity.py`; `python3 scripts/gen_task_index.py` (regenerated, never hand-edited); `bash scripts/check_doctrines.sh`; `cargo check --all-targets`; `cargo fmt --all --check`. | **The seal landed inside the bound.** Part **585,354 → 585,505 B** against the frozen **585,728 B** ceiling — **+151 B**, headroom **374 → 223 B**, no breach and no ceiling touched. Collection **rollover-required 1 → 0** of 91 parts; `sealed` **1 → 2**. **20 leaves adopted, 0 closed**, ids assigned in the predecessor's frontier order. Index rows swapped: **234 B out, 301 B in**, window **20,169 → 20,236 B**, headroom **311 → 244 B**. `frontier-integrity` **91 trees / 252 rows / 759 nodes / 0 violations** — the leg that would have caught any of the 20 new row/node status pairs disagreeing. `docs/TASK_TREE_INDEX.md` carries the continuation **in both directions** (`continues` on this tree, `successor` on the predecessor), so the parity tuple is whole. Probe **7 rows / 0 failed**. All **11** doctrines PASS. `cargo` legs exit 0 (no Rust touched). |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | Registration only. `python3 scripts/rollover_minimal_cost_probe.py --self-test` (the new tracked instrument's rung-R1 control) and `--part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` (the live reading this leaf is scoped against); `bash scripts/check_doctrines.sh`. | **7 rows / 0 failed**; minimal seal **57 B against 374 B — FITS, 317 B remaining**; open work **28 of 67 nodes — 20 leaves, 8 containers**. All **11** doctrines PASS. The predecessor is untouched by this commit — **0 bytes** — which is what makes it the preparatory commit `0064` §(e) requires. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — the rollover its predecessor could not afford to record` | Execution: the atomic transition. Two commits for one leaf, deliberately — `0064` §(e) requires the open-node rule settled *before* the seal, and the doctrine requires the seal itself atomic. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — a rollover adopts the open work it cannot rewrite` | Registration. The subject names **this** leaf, and it resolves: the node record above lands in the same commit, so the id is in the domain `docs/TASK_TREE_INDEX.md` publishes at that tree state — unlike the 13 registration commits `WORK-UNIT-ID-DOMAIN-GAP` pins, which name a `.N` their tree never declared. |

## Changelog

- `2026-08-13`: `-2.3`'s scope bound by `0065` — one host with `UNGATED-PRACTICE-AUDIT.10`, separate leaves, `-2.3` first. Open question closed.
- `2026-08-13`: `.1` executed the atomic rollover — predecessor `sealed` at 585,505 B of
  585,728 B, both continuation links written, 20 leaves adopted, index rows swapped,
  `docs/TASK_TREE_INDEX.md` regenerated. Frontier moves to `-2.2`.
- `2026-08-13`: Created as the successor of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`, ahead of
  the rollover that seals it, under
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md). No byte of
  the predecessor was written.
