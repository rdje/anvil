# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2: the containment adoption, continued past the part that ran out of room to record it

## Metadata

- Tree ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`
- Status: `active`
- Roadmap lane: Workflow / doctrine adoption — live-document containment
- Created: `2026-08-13`
- Last updated: `2026-08-14`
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
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 … -2.23`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1`
  Status: `done`
  Goal: `Perform the atomic rollover the predecessor cannot afford to record: seal it inside 374 B, link both directions, and adopt its 20 open leaves under this tree's ids.`
  Acceptance: `THE COST IS MEASURED AND THE RULE IS SETTLED BEFORE THIS LEAF RUNS -- that is why it is registered in a commit that writes ZERO bytes into the part (0064 (e)). scripts/rollover_minimal_cost_probe.py reads the mandatory in-part write at 57 B against 374 B of headroom: the status token is FREE because `active` and `sealed` are both six characters, and the only other write anything reads is the `- Successor:` line gen_task_index holds in the ENUMERATION-PARITY identity tuple. 1,735 B was .16b3a's narrative, not a floor. WHAT THIS LEAF WRITES INTO THE SEALED PART, AND NOTHING ELSE: the status value, the successor field, and -- only if it still fits with room to spare -- a reader-safety clause on that same line, because the retained `## Current Frontier` keeps ordered `pending` rows that frontier_integrity.py is silent on by design (it asserts single-valuedness and node agreement, never liveness). Every byte beyond those is prose that belongs HERE, where there is room: the asymmetry IS the rule (0064 (c)). VERIFY THE RESULT AGAINST THE CEILING, not against the intent -- re-run the probe and task_part_pressure_probe.py and show the part at or below 585,728 B with the rollover leg reading `sealed` rather than `ROLLOVER`. THE ADOPTION IS THE OTHER HALF AND IT IS 20 ROWS, NOT 28: the part has 67 nodes, 28 open, of which 8 are CONTAINERS that need no successor id -- the count in the DEVELOPMENT_NOTES entry that opened this ("29 open nodes, 28 of them leaves") is wrong in both terms and is corrected additively at 0064 (f), never rewritten. Each adopted leaf gets a NEW id here naming the predecessor id it continues; the predecessor's Goal and Acceptance stay where they are and are POINTED AT, never copied (0033, 0058). A leaf whose reason to exist died with the predecessor is closed with that reason instead of adopted -- an honest zero is a result, and adopting all 20 without asking is the bulk normalization TOOLBOX.md section 10 records matching 22 landed records by accident. THE INDEX ROWS MOVE IN THE SAME COMMIT: the predecessor's 235 B row DEPARTS docs/TASK_TREE.md on reaching a terminal status (the table holds OPEN trees only) and this tree's row lands, which is what pays for it -- 384 B of headroom is why the row was deferred out of the registration commit at all. Regenerate docs/TASK_TREE_INDEX.md with scripts/gen_task_index.py; do not hand-edit it. WHAT IT MAY NOT DO: it may not raise or re-derive a ceiling (.17), may not delete or rewrite a landed byte of the predecessor (0038, 0031), may not change a node status there (0062 (c)), and may not claim the seal repays anything -- it FREEZES 585,354 B and 0061 (a) applies unchanged. ATOMIC: one commit, or a durable state exposes half a move.`
  Verification: `DONE 2026-08-13 ⇒ the atomic rollover, executed inside the bound its predecessor had left. WHAT WAS WRITTEN INTO THE SEALED PART, AND NOTHING ELSE: the status value (active -> sealed, +0 B, both words six characters) and one - Successor: line carrying a reader-safety clause, because the retained ## Current Frontier keeps 20 ordered pending rows that frontier_integrity.py is silent on BY DESIGN (it asserts single-valuedness and node agreement, never liveness). MEASURED AT THE RESULT, not at the intent: the part goes 585,354 -> 585,505 B against the frozen 585,728 B ceiling, +151 B, headroom 374 -> 223 B. NO BREACH, and no ceiling was raised, re-derived or approached from above -- the disposal .17 forbids was never reached. The pressure probe's ROLLOVER leg reads the part `sealed` rather than ROLLOVER, and rollover-required goes 1 -> 0 of 91 parts. THE ADOPTION IS 20 ROWS AND ZERO CLOSURES, and the zero is a measured result rather than a skipped question: a leaf qualifies for closure only if its reason to exist died with the predecessor, and all 20 are about OTHER surfaces (MEMORY.md, ROADMAP.md, docs/decisions/, the registry, the two gates) -- none about the sealed file. Ids were assigned in the PREDECESSOR'S OWN FRONTIER ORDER, 1..21 compacted to -2.2..-2.21, so the priority the predecessor recorded survives the move and is re-derivable rather than re-chosen. Each names the id it continues; no Goal or Acceptance was copied (0033, 0064 (b)) and no predecessor byte was deleted, rewritten or re-statused (0038, 0031, 0062 (c)). THE INDEX ROWS SWAPPED IN THIS COMMIT: the predecessor's 234 B row departed docs/TASK_TREE.md on reaching a terminal status and this tree's 301 B row landed, both inside the 384 B row budget -- the window goes 20,169 -> 20,236 B against a 20,480 B ceiling, headroom 311 -> 244 B, so the registration path .12a cleared stays open. CHECKS: bash scripts/check_doctrines.sh all 11 PASS; both ENUMERATION-PARITY pairs exact in both directions at 91 members; python3 scripts/frontier_integrity.py 91 trees / 0 violations, which is the leg that would have caught a row/node status disagreement across the 20 adopted pairs; python3 scripts/rollover_minimal_cost_probe.py --self-test 7 rows / 0 failed; docs/TASK_TREE_INDEX.md REGENERATED by scripts/gen_task_index.py, never hand-edited, and it carries the continuation in both directions; cargo check --all-targets and cargo fmt --all --check exit 0. WHAT IT DOES NOT CLAIM: the seal repays nothing -- it FREEZES 585,505 B and 0061 (a) applies unchanged; and the trigger that let a part reach 0.0 transactions is still ungated, which is UNGATED-PRACTICE-AUDIT.10's subject and -2.3's sibling.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — the rollover its predecessor could not afford to record`

### Adopted from the sealed predecessor at `-2.1`

Twenty leaves, ids assigned in the predecessor's own frontier order. Each names the id it continues; none copies it.

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2`
  Status: `done`
  Goal: `Settle the per-part target: re-derive it from the evidence contract, or record it unreachable for the floored parts with a named authority.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3c AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `DONE 2026-08-14 ⇒ 0066. THE PREMISE WAS RE-CONFIRMED FIRST, as the adopted acceptance requires, and it HOLDS while moving in three particulars, all recorded rather than absorbed: the evidence leg is 1,242,990 B (was 1,185,432), the floored class is 14 of 91 (was 14 of 89 — the COUNT is unchanged, the denominator moved because two rollovers added members), and the quoted 2,936 B/node is the WORST PART'S where the collection's per-part median is 748 B, so the under-cost is 1.15x at the median and 4.5x only at the tail. THE OUTCOME IS (b), AND (a) IS INSUFFICIENT RATHER THAN MERELY UNCHOSEN -- which is the operative finding and is derived, not argued: _derive_block_target names exactly two cost models, prose at 65 B/line and a ROW at 384 B, and 384 is ALSO the per-part max_line_bytes target, so no contract-compliant part may carry a wider line. The ceiling of the entire admissible derivation space is therefore lines x max_line_bytes = 358 x 384 = 137,472 B, and ONE part's evidence alone is 268,021 B = 1.95x it. A second independent bar: .4b1's method needs a REVIEWED SURVIVOR for its per-element constant, README.md is this repository's only one, and it holds no evidence record; measuring one from docs/tasks/ is the forbidden outcome (c). And raising the target to that bound would retire 36 of 40 over-target breaches on a number change, the shape .17 forbids in its own words. WHAT LANDED: limits.per_part.unreachable_for_floored_parts declares the PREDICATE, the floor and its authority (COMMIT.md step 2 + DOCTRINE_ENFORCEMENT.md section 6, per 0053), the re-derived bound and the instrument -- and stores NO member list and NO count, which fail closed on the .20 precedent. PRESENCE IS DERIVED TOO, and that is the half that keeps the leg from passing vacuously: the floored count is measured with task_part_pressure_probe.dissect (reused, never re-implemented -- feedback_full_factorization), so the block is REQUIRED where that count is nonzero and FORBIDDEN where it is zero, and control row V6 DELETES THE DECLARATION and fires. ONE NUMBER MOVED MECHANICALLY AND ITS SIDE EFFECT IS DISCLOSED RATHER THAN CLAIMED: --partitions re-measures the multiplicand by design and -2.1's rollover took the p90 14 -> 15, so the target follows 22,528 -> 23,552 B; floored 14 -> 13, parts over target 40 -> 40, and NEITHER IS PROGRESS. That a measured factor drifts the target upward is outcome (c) arriving through a factor and is registered as -2.23, not settled here. THE BASELINE DID NOTHING: 571,398 B byte for byte, frozen ceiling 585,728 B likewise, --debt green. CHECKS: python3 scripts/live_doc_inventory.py --partitions / --authority / --debt / --operations / --classify / --axis-liveness all EXIT 0 (--partitions and --authority were RED on the unmutated tree when this leaf started, left by -2.1); bash scripts/control_partition_declarations.sh 30 rows / 0 failed, up from 23, with V1-V6 firing and V7 silent; python3 scripts/task_part_pressure_probe.py re-run for the evidence figures; bash scripts/check_doctrines.sh all 11 PASS; python3 scripts/frontier_integrity.py 0 violations; cargo check --all-targets and cargo fmt --all --check exit 0 (no Rust touched). TWO RESIDUES REGISTERED RATHER THAN SWEPT: -2.22 (42 registry owner fields still naming ids in a file closed to writes, measured with the adopted set read from this tree rather than typed) and -2.23 (the drifting measured factor). HONEST LIMIT: none of this is gated until -2.8, which is exactly why -2.1 could land with two modes red and a correct all-11-green record.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2 — a target no admissible derivation can reach`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3`
  Status: `done`
  Goal: `Gate the rule .16b3b could only write as prose — a task file's Last-updated field may not grow. It also builds the HOST the sibling gate reuses (0065).`
  Acceptance: `BOUND BY 0065 BEFORE IT IS PICKED, and the binding is not optional: this leg goes INSIDE MEMORY-ARCH on the .26 precedent and MAY NOT MINT A TWELFTH DOCTRINE — a twelfth carrying this subject falsifies 0065 rather than implementing it. It runs BEFORE UNGATED-PRACTICE-AUDIT.10 and its by-product is that leaf's harness: the git show HEAD: per-part comparison, the new-file case, and the stated choice of worktree / index / --cached. Build it as a reusable predicate over one part, not as a one-off over one field. ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3d AT -2.1, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance — the traps, the forbidden repairs and the named verification — is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something (.16a, .16b3, .16b3b), and these premises are one to five days older than the registry state they were measured against.`
  Verification: `DONE 2026-08-14 ⇒ 0067. THE PREMISE WAS RE-CONFIRMED FIRST and was CORRECTED IN THREE PARTICULARS, the fourth adopted leaf in a row to correct its own. (1) A THIRD SYNTAX EXISTS AND IT DEFEATS THE PREDICATE AS SPECIFIED: this acceptance says to compare "the byte length of its - Last updated: line", and docs/tasks/DIFFERENTIAL-SIMULATION.md carries TWO such lines -- so the singular is undefined there and, worse, a per-line predicate is escapable by appending a NEW line instead of growing an existing one. 0063 knew two syntaxes (the +/; accretion holding the widest field at 33,890 B with no Previously in it, and the Previously chain at 2 of 92 fields); this is a third, and the repair is 0063 (a)'s OWN rule arriving one turn later -- write against the CONTRACT, never the syntax -- so the subject is the field REGION, the sum over every such line. (2) THE ASSERTION IS ONE-SIDED, MEASURED RATHER THAN ASSUMED: history holds 66 shrink events over 27 parts, -4,511 B, and reading them shows they are the contract's own OVERWRITE IN PLACE producing a shorter value (0882141: 135 B -> 127 B). A two-sided predicate would fire on COMPLIANCE. 0063 (d)'s "a shrinking number is a failure" is a claim about the AGGREGATE ## metadata figure, not one part's field. (3) The census is 92 field lines over 91 parts / 72,716 B, not the 90 quoted -- off by two when written, and moved by two rollovers since. THE BASIS IS THE RULING AND IT IS THE HALF NOTHING WOULD HAVE CAUGHT: this is the registry's first assertion about a CHANGE rather than about the tree, and a change-scoped check has THREE candidate bases -- worktree, index, HEAD -- which COINCIDE THE MOMENT THE COMMIT LANDS. So the obvious "worktree vs HEAD" is identically empty for every part at every CI checkout and would read green forever at the one layer that cannot be bypassed, with 0057 guaranteeing nobody finds out. Ruled: the INDEX against HEAD when something is staged (the index is what lands), falling back to HEAD against HEAD~1 on a clean tree. PROVED LIVE IN BOTH DIRECTIONS on docs/tasks/BOOK-PARAGRAPH-BLOBS.md: a STAGED field growth 128 -> 200 B fails the host at exit 1; the SAME growth left UNSTAGED is silent at exit 0, with the basis falling back to tip. GRANDFATHERED BY CONSTRUCTION, so no pinned set is needed unlike EVIDENCE-CITATIONS section 1: the baseline is read from git per part, so the two frozen chains can never be a breach and nothing is stored that could drift. NEW PART EXEMPT (trap 2 -- registering a tree may not fail the gate that registers it); a part carrying NO field deliberately NOT exempt, that class being measured empty at 91 of 91 and reachable only through the retro-edit 0038/0031 forbid, so exempting it would open a delete-then-regrow laundering path. HOSTED, NOT REGISTERED: a FOURTH assertion inside MEMORY-ARCH on the .26 precedent, per 0065 (b). The driver still reports 11 doctrines and a twelfth carrying this subject would FALSIFY 0065. THE HARNESS IS SPLIT FROM THE ASSERTION per 0065 (c) -- resolve_basis / pairs_between / part_pairs answer "what did this change do to this part?" for any predicate, and UNGATED-PRACTICE-AUDIT.10 attaches its leg rather than rebuilding it. CHECKS: python3 scripts/part_change_gate.py --self-test 18 rows / 0 failed, rung R1 throughout (constructed pairs + injected parameters, so negative_control.sh's exit 9 cannot occur), exit-code discriminated 1 fired / 0 silent / 2 instrument, with S0 asserting the REAL repository silent BEFORE any row runs against the saturated-instrument trap -- S4 fires on accretion containing no Previously at all, S5 on a second field line where a per-line predicate is silent, S6 and S8 stay silent on a shrink and on 4 KB of growth elsewhere in the same part, and F2/F3 are DOCTRINE_ENFORCEMENT.md section 9's delete-the-subject at exit 2, F3 refusing by name the vacuity path a worktree comparison would take; --replay re-derives the class from all 591 commits at 248 growth events over 44 parts, +72,360 B; --census re-derives the premise; bash scripts/check_doctrines.sh all 11 PASS; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/live_doc_inventory.py --partitions / --authority / --debt / --operations / --classify / --axis-liveness all exit 0; bash scripts/check_markdown_tables.sh clean -- it FIRED on this slice's own docs/decisions/INDEX.md row, which landed one blank line below the table and rendered as an orphan, and the row was re-seated; python3 scripts/pinned_git_tally_census.py reports no candidate in the new script; python3 scripts/gen_task_index.py regenerated; cargo check --all-targets and cargo fmt --all --check exit 0 (no Rust touched). WHAT IT DOES NOT CLAIM: the two long chains are FROZEN, not repaired -- 0063 (d) accepted that wart and repairing it would be the retro-edit 0038/0031 forbid; the tip basis reads the TIP COMMIT ONLY, so a growth in an earlier commit of a bypassed multi-commit push is not re-examined (a range needs a remote ref section 4(3) forbids); and the host WIRING has no permanent control -- the 18 rows exercise check(), while "check_memory_architecture.sh branches on its exit code" was proved live once in both directions, exactly as the .26 leg beside it is controlled. THE RULE HAD IN FACT BEEN OBSERVED ON DISCOVERY ALONE, which is recorded rather than used as an excuse: --replay puts the LAST growth event at 90def07, the commit IMMEDIATELY BEFORE 16b3ab5 which landed the prose rule, and the 5 commits touching docs/tasks/ since are clean. That is E1 working, with E1's measured ceiling (0047: a helper cannot compel its own use), so observance is not evidence and the leg exists anyway.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3 — a change-scoped gate must name its basis`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4`
  Status: `active`
  Goal: `Three canonical collections have no member-removing operation, so their file-count and aggregate limits cannot be derived at all — docs/decisions/, docs/knowledge/, docs/evidence/.`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a, LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b, LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4c`
  Verification: `SPLIT 2026-08-14 ⇒ 0068, and the split is the MEASUREMENT'S outcome rather than a size judgement -- the adopted acceptance says in its own words that "the three are not one question wearing one id, split it if they diverge", so the divergence had to be measured before the id could be. THE PREMISE WAS RE-CONFIRMED FIRST, the fifth adopted leaf in a row to correct its own, and it moved in every figure it quoted: docs/decisions/ is 67 records / 1,170,974 B (the acceptance says 58 files / 906 KB -- +15.5 percent members and +29 percent bytes in two days), docs/knowledge/ 92 / 426,389 B (was 90 / 409 KB), docs/evidence/ 3 digests / 22,126 B including its two non-digest members (was "3 files and 7 KB"). THE COMMON HALF IS DECIDED HERE AND IT IS OUTCOME (a) REJECTED FOR ALL THREE, tested rather than argued, which is 0066 (a)'s cheap step applied to a candidate instead of to a target. scripts/collection_bound_operation_probe.py selects the three FROM THE REGISTRY (file_count.status == unmet) and reports three legs, never summed. SUBJECT: 0 of 67 decision records and 0 of 92 cards are in the retirement state their own operation names -- and docs/evidence/ is worse than empty, it is UNREPRESENTABLE, because the 8 fields EVIDENCE-CITATIONS leg 2 enforces carry no status, supersedes or retired field at all, so "a digest whose claim has been superseded" cannot be written down. REMOVAL: 0 members have EVER been deleted or renamed out of ANY of the three, over all history -- the monotonicity claim measured rather than asserted, and the leg that needs no per-collection vocabulary. PRECONDITION: archive_terminal is for "exact historical evidence NOT NEEDED IN ORDINARY READING", and that fails 414 references from 135 files (6 Tier-1 mandatory reads, 5 registered checks) for docs/decisions/ and 493 from 181 (7 and 8) for docs/knowledge/ -- 0060 (a)'s ground, reproduced on two more collections. A SECOND, INDEPENDENT BLOCKER FOR docs/evidence/ ALONE: EVIDENCE-CITATIONS fails closed on an unclassified bank token and its only absorbing bucket is INVENTORY.md section 1, PINNED in the check script by GRANDFATHERED_COUNT=72 plus SHA-256 and therefore unable to grow -- so archiving a digest is not un-built work, it is blocked by a registered doctrine. (c) IS DOMINATED WHEREVER (b) APPLIES, on 0060's own precedent. WHAT DIVERGES IS WHAT IT TAKES TO LAND (b), AND IT DIVERGES THREE WAYS, measured with the checker's own navigation_state(): docs/decisions/ is CLEAN TODAY at 1 hop / index_depth 1 / 67 entries from docs/decisions/INDEX.md, both class targets met with slack; docs/knowledge/ CANNOT take the class yet because its declared index is KNOWLEDGE_MAP.md at 1,065,652 B and 2,914 lines with root_view and shards both UNMET and owned by -2.5, and the class requires a BOUNDED complete mandatory index -- a real dependency, not a preference; docs/evidence/ has a query_contract front door that names NO member by design (.16b1, on a measurement), so the class's navigation leg has no enumeration to count and index_shape() FLOORS on it. Three landing conditions, three leaves. WHAT THIS SPLIT DOES NOT DO: it does not pick (b) for -2.4b or -2.4c -- only (a)'s rejection is settled here, because that half is common and measured; and it moves no ceiling, no baseline and no registry number.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4 — an operation that has never had a subject is not a bound`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a`
  Status: `done`
  Goal: `docs/decisions/ — land the replacement for the two limits (a) cannot supply: reclassify to maintained_reference / authority_governed, per 0068.`
  Acceptance: `THE COMMON HALF IS ALREADY SETTLED AT -2.4 ⇒ 0068 and is POINTED AT, never re-argued: the archive transition has no subject, has never removed a member, and fails the archive class's own precondition at 414 references from 135 files including 6 Tier-1 mandatory reads and 5 registered checks. WHAT THIS LEAF DECIDES IS THE REPLACEMENT, and (b) is the candidate because layer C's aggregate IS product scope in a form 0060 (b) did not have available: MEMORY_ARCHITECTURE.md section 3 defines this layer as APPEND ONCE, dedupe, supersede-never-rewrite, so the monotonicity is MANDATED BY THE STANDARD THE COLLECTION IMPLEMENTS rather than merely unbuilt -- a removal operation would contradict layer C's contract, which is a stronger ground than docs/tasks/ had. ONE FILE PER DURABLE DECISION, so a fixed cap says this project may make N decisions and no more. NAVIGATION IS ALREADY CLEAN AND WAS MEASURED BEFORE THE LEAF WAS WRITTEN: navigation_state() reads 1 hop from README.md, index_depth 1, index_entries 67 against class targets of 1 and 2 -- so unlike docs/tasks/ at .16b2 this record needs no new machinery and no widened extractor. 0060 (c) IS THE BINDING TRAP AND MUST BE PAID BEFORE THE EDIT, in its own words: "reclassifying a surface is a checker-mode migration -- ask which assertions ran on it yesterday and will not run tomorrow, nothing else will ask". Enumerate them explicitly: --partitions selects on the PART SELECTOR and not on the class since .16b2, so the per-part arithmetic, member accounting and the literal_toc front-door completeness clause all survive IF the selector stays; the .5b transition_debt is pinned on per_part and debt_dimension() reads the BLOCK rather than the kind, so it must still resolve to per_part after the move; and --authority gains four navigation legs that did not run on this record before. Prove each one by running the mode, never by reading the code. WHAT IT MAY NOT DO: it may not waive the .5b debt (the doctrine: "classification alone never waives a monolith's existing debt"; baseline 57 parts / 54 over target / worst 37,427 B stays byte for byte, remediation owner -2.18 unchanged), may not raise or re-derive any ceiling (.17), may not delete or rewrite a landed record (0038, 0031), and may not let file_count/aggregate become silence -- the doctrine requires "explicitly inapplicable rather than silently unlimited", naming aggregate_change_authority as the replacement and an authority that decided it. VERIFY WITH: --partitions, --authority, --debt, --operations, --classify, --axis-liveness all exit 0 with the debt baseline unchanged and drift 0; control_partition_declarations.sh and control_authority_declarations.sh both 0 failed, EXTENDED with a row that fires on this record specifically; check_doctrines.sh all 11 PASS; and the probe re-run to show the three legs unchanged, because this leaf changes the DISPOSAL and must change no measurement.`
  Verification: `DONE 2026-08-14. THE MIGRATION LANDED AND THE 0060 (c) TRAP WAS PAID BEFORE THE EDIT, each of its four legs enumerated in advance and then PROVED BY RUNNING THE MODE rather than by reading the code -- the whole point of that clause being that nothing else will ask. (1) --partitions selects on the PART SELECTOR rather than on the class since .16b2, and the selector was not touched: docs/decisions/ is still measured at 68 parts / 5,120 B target / 65 over, with member accounting and the literal_toc front-door clause both still running. (2) debt_dimension() reads the BLOCK rather than the kind, so the .5b debt stayed on per_part: baseline 37,427 B, actual 37,427 B, DRIFT 0, ceiling 63,488 B unchanged, remediation owner untouched -- the doctrine's "classification alone never waives a monolith's existing debt" honoured in the dimension it is pinned on. (3) --authority gained FOUR navigation legs that had never run on this record, and they were MEASURED FIRST and then declared, which is the only order that can discover a class the surface does not fit: 1 hop / index_depth 1 / index_entries 68 / index docs/decisions/INDEX.md, against class targets of 1 and 2 -- the SHALLOWEST instance in the class, with a full step of slack. (4) era_unresolvable() is ERA-wide rather than per-surface, VERIFIED rather than assumed, so the pinned 17-commit historical residue did not move: governed-era events went 996 -> 1,092 as the new surface entered the universe and the residue stayed 0. --classify moved maintained_reference 15 -> 16 and partitioned_canonical 4 -> 3, which is the whole visible effect. TWO CONTROLS WERE EXTENDED AND THREE ROWS CAUGHT THEIR OWN STALENESS FIRST: control_partition_declarations.sh went 30 -> 31 rows, 0 failed, with rows K, K4 and U reporting negative_control.sh EXIT 9 -- THE MUTATION NEVER LANDED -- rather than a false verdict, because their carriers were text this leaf replaced; repointed to docs/evidence/ and docs/knowledge/, and NEW row K6 fires on docs/decisions/ wearing partitioned_canonical while its limits stay authority_governed. control_authority_declarations.sh went 23 -> 24 with NEW row G2b, which moves the declared index_entries by one and must fire -- the row that proves the four GAINED legs are live, since an assertion gained is as unproven as one lost until something fires on it. A DEFECT IN THIS SESSION'S OWN PRIOR COMMIT WAS FOUND AND REPAIRED ADDITIVELY: the probe selected on file_count.status == unmet, so executing this ruling would have dropped docs/decisions/ out of its universe IN THE COMMIT THAT ACTED ON THE MEASUREMENT, leaving 0068's own named falsifier ("falsified the day any REMOVAL leg reads nonzero") unwatched for the collection the record was most about -- 0051's stale-on-arrival failure reached through a SELECTOR instead of a field. Repaired in the INSTRUMENT: UNBOUNDED_MEMBER_COUNT is now (unmet, inapplicable). 0068 gains an AMENDMENT section; not one landed byte was rewritten (0038, 0031, the 0064 (f) treatment), and its reverify and evidence pointers route through it. THE WIDENING PULLED IN docs/tasks/ AND THAT IS THE STRONGEST RESULT HERE: subject 72 retired of 91 -- a genuinely NON-EMPTY retirement class -- with removal still 0 and 1,078 references from 304 files, so 0060 (a)'s hand-made ruling is now mechanically re-derivable AND the SUBJECT leg is proved not to be a constant. Control row S7 holds that as two opposite verdicts in one run. TWO REPORT DEFECTS FIXED IN --partitions, both cosmetic and both changing no verdict: the COUNT/AGG columns ran together at width 9 because `inapplicable` is 13 characters (`externalinapplicableinapplicable`, first instance created by .16b2, second by this leaf, so it degrades once per reclassification); and the summary line described its own scope as "N partitioned_canonical surface(s)" when 2 of the 5 rows were maintained_reference -- a report drifting from what it declares, inside the mode whose subject is exactly that. CHECKS: bash scripts/check_doctrines.sh all 11 PASS (KNOWLEDGE-MAP FIRED first on the amended reverify until the map was regenerated -- the gate working); python3 scripts/live_doc_inventory.py --partitions / --authority / --debt / --operations / --classify / --axis-liveness all exit 0; bash scripts/control_partition_declarations.sh 31 rows / 0 failed; bash scripts/control_authority_declarations.sh 24 rows / 0 failed; python3 scripts/collection_bound_operation_probe.py --self-test 15 rows / 0 failed, with F1 having FAILED rather than passed when the selector widened; python3 scripts/frontier_integrity.py 0 violations; bash scripts/check_markdown_tables.sh clean; python3 scripts/gen_task_index.py and gen_knowledge_map.sh regenerated; cargo check --all-targets and cargo fmt --all --check exit 0 (no Rust touched). WHAT IT DOES NOT CLAIM: the per-part debt is NOT repaid and nothing here says it is -- 65 of 68 records are still over the 5,120 B target with -2.18 still owning it; and this record rests on ONE authority leg, not docs/tasks/'s two, which is stated in the registry rather than left to be inferred from silence.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a — the aggregate that is the decisions made`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b`
  Status: `blocked`
  Goal: `docs/knowledge/ — the same replacement, once its front door is a bounded index the class can measure.`
  Acceptance: `BLOCKED ON -2.5, AND THE BLOCKER IS MEASURED RATHER THAN ANTICIPATED -- see this tree's Blockers section for the unblock condition. The common half is settled at -2.4 ⇒ 0068 (subject 0 of 92, removals 0 over all history, 493 references from 181 files including 7 Tier-1 mandatory reads and 8 registered checks). WHAT STOPS (b) LANDING TODAY: the maintained_reference class requires "a bounded complete mandatory index", this collection's declared index is KNOWLEDGE_MAP.md, and that file is 1,065,652 B over 2,914 lines with root_view and shards BOTH recorded unmet by --operations and owned by -2.5. A class whose containment clause names a bound the surface does not have would be a classification asserted ahead of its measurement -- the self-tick DOCTRINE_ENFORCEMENT.md 6.1 disqualifies. A SECOND, SMALLER OBSTACLE THAT IS THIS LEAF'S AND NOT -2.5's: index_shape() FLOORS at 0 entries on that file, because a map entry is question-keyed (`- "question" -> [fact](path)`) and INDEX_ENTRY_RE matches `- [text](` only. Whether the extractor learns that shape or the sharded root view -2.5 mints is what gets measured is a real choice and belongs here, not to -2.5. NOTE THE UNIT TRAP BEFORE ASSUMING THE EXTRACTOR IS ENOUGH: the map is keyed by QUESTION, 1,542 keys over 157 facts, so an entry count there is not a member count and index_entries would measure a different set from the one the class bounds. VERIFY WITH: the same mode-migration enumeration 0060 (c) requires of -2.4a, plus --authority's four navigation legs reading a number that is a MEMBER count.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4c`
  Status: `pending`
  Goal: `docs/evidence/ — the class's navigation leg asks for an enumeration a query_contract front door deliberately does not produce.`
  Acceptance: `The common half is settled at -2.4 ⇒ 0068, and this collection carries the STRONGEST form of it: the retirement state is UNREPRESENTABLE in the digest schema, and removal is additionally blocked by a registered doctrine whose only absorbing bucket is pinned by count and SHA-256 (EVIDENCE-CITATIONS, GRANDFATHERED_COUNT=72). So (a) is not work-not-yet-done here, it is forbidden by a live gate. THE OPEN QUESTION IS THE REPLACEMENT'S SHAPE, and it is a real one rather than a formality: --authority holds four navigation legs (entry_hops, index, index_depth, index_entries) and this front door's completeness contract is a QUERY CONTRACT -- the doctrine's own third proof, adopted at .16b1 BECAUSE a row-per-bank index would be a second copy of a set the filesystem enumerates, and it names no member by design. index_shape() therefore FLOORS on docs/evidence/README.md, correctly: the extractor is not broken, the document has no enumeration. DECIDE, DO NOT PATCH AROUND IT: either the class learns a third front-door shape whose "complete mandatory index" bound is the RULE plus the door's own header/row limits (the record already declares header_lines 26 / header_bytes 1690 / row_bytes 384), or this collection takes a different disposal and says why. A FOURTH OPTION MUST BE TESTED AND REJECTED IN WRITING RATHER THAN IGNORED: archive_terminal for the collection ITSELF is superficially attractive because that class takes identity bounds and no growth bound -- and it is wrong, because the digests are a LIVE surface EVIDENCE-CITATIONS reads on every commit, so classifying them as a terminal to escape a limit is exactly the doctrine's "renaming an append-only blob is not a new lifecycle". WHAT IT MAY NOT DO: it may not raise or re-derive the per-part ceiling (this is the ONE surface of the five whose ceiling is not debt-sized, which is what makes the method's failures elsewhere findings), may not touch the .5b baseline (3 parts, worst 2,960 B, max-line 517 B, remediation owner -2.20), and may not weaken the frozen INVENTORY section 1 pin. VERIFY WITH: whichever mode owns the outcome exiting 0 with a control row that FIRES on the new leg and stays silent on the other two collections, plus check_doctrines.sh all 11 PASS.`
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

### Registered at `-2.2` — residues it measured and declined to sweep

Two defects `-2.2` found while settling the target. Neither is the target, both are real, and
[`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md)'s *a defect is
only handled if a task-tree owns it* makes registration the disposal.

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.22`
  Status: `pending`
  Goal: `42 registry owner fields still name an id in a file closed to writes — an owner that cannot be completed is not an owner.`
  Acceptance: `THE SUBJECT IS MEASURED, NOT SUSPECTED (0066 (f)): with the docs/tasks/ record repaired at -2.2, 42 owner / remediation_owner fields across docs/live-doc-registry.json still name one of the 20 predecessor ids adopted at -2.1 -- counted with the adopted set READ FROM THIS TREE rather than typed. COMMIT.md step 2 requires a completing leaf to write its Verification into the file that owns it, and the predecessor is sealed, so every one of those remediations is UNEXECUTABLE while --debt reports them green: it resolves an owner id against docs/tasks/, and a sealed member is still a member, so a sealed-part id resolves forever. THE DISCRIMINATION IS THE WHOLE LEAF AND MUST NOT BE SKIPPED: an authority or pinned_by_leaf field naming a sealed-part id is CORRECT and may not move -- it records WHO DECIDED something, a historical fact 0058 makes permanent -- while an owner / remediation_owner field names someone who must still ACT. A pass that rewrote both classes would destroy the provenance half, and the mapping is 1:1 and mechanical, which is exactly the shape TOOLBOX.md section 10 records matching 22 landed records by accident. SCOPE THE PASS TO THE FIELDS THE SLICE AUTHORS AND PROVE IT: the diff must touch no authority field, no pinned_by_leaf field and no prose. WHAT IT SHOULD ALSO DECIDE, because the class recurs on every rollover: whether --debt should FAIL on an owner whose declaring tree is sealed rather than merely resolving it -- the property is derivable (the tree's own Status field, which frontier_integrity.py already parses) and asserting it directly is the .20 treatment. VERIFY WITH: --debt and --partitions green, a re-run of the 42-field census reading 0, and a control row proving a sealed-part owner FIRES while a live-tree owner stays silent.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.23`
  Status: `pending`
  Goal: `The per-part target has one measured factor, and it drifts the target UPWARD as the collection grows — outcome (c) arriving through a factor.`
  Acceptance: `REGISTERED BY -2.2 RATHER THAN SETTLED INSIDE IT (0066 (e)), because bounding it needs a policy choice the contract does not make. THE MEASUREMENT: per_part.multiplicand is p90 task-tree nodes per part, its source is measured, and --partitions RE-MEASURES it every run and fails on drift. That is right against a stale declaration and wrong against a growing one: -2.1 added a 91st member and the p90 went 14 -> 15, taking the target 22,528 -> 23,552 B and the floored count 14 -> 13 with nothing about any part changing. A target that relaxes itself as its collection grows is the self-authorizing move the doctrine forbids, reached through a FACTOR instead of through the target -- .16b3c's forbidden outcome (c) in a place its own wording does not reach. THE TENSION IS REAL AND MUST BE ARGUED, NOT ASSUMED AWAY: .4b2b made this factor measured for a stated reason -- docs/TASK_TREE.md Splitting Rules split on reviewability, never on count, so the contract states no node bound -- and .4b1's provisional_input failure was a number that looked derived and was today's count, which is why re-measuring exists at all. So the repair is NOT simply to freeze 15. THREE CANDIDATES, none pre-selected: (1) freeze the factor at its .4b2b basis with a frozen_at date, the treatment the debt CEILING already gets for exactly this reason, accepting that a frozen p90 ages; (2) derive a node bound from the contract by finding what actually bounds a tree's node count, and record unmet with the missing operation named if nothing does -- the .4b2b file_count treatment; (3) keep it measured and make the target MONOTONE NON-INCREASING, so a re-measure may only lower it, which is the doctrine's own ratchet (Lowering is free) applied one level down. WHAT IT MAY NOT DO: it may not pick whichever candidate makes the current breach count smallest, and it may not widen the pinned baseline (571,398 B). VERIFY WITH: --partitions re-deriving whatever is chosen, --debt green with the baseline byte-for-byte unchanged, and a control row that sweeps the factor and proves the target cannot move in the forbidden direction.`
  Verification: `pending`
  Commit: `pending`

### Registered and executed after `-2.3` — a numerator its own instrument could not divide

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24`
  Status: `done`
  Goal: `--replay reports growth events with no denominator, which is what let -2.3 publish a vacuous observance claim in the record that warns against vacuous passes.`
  Acceptance: `THE DEFECT IS IN THIS SESSION'S OWN WORK AND IS MEASURED, NOT SUSPECTED. -2.3's 0067 states "the rule had in fact been observed on discovery alone -- every commit since is clean. That is E1 working." Re-measured with the harness -2.3 itself shipped: of the commits touching docs/tasks/ since 16b3ab5, exactly TWO edited a Last-updated field at all, and BOTH were bare YYYY-MM-DD token swaps -- byte-neutral BY CONSTRUCTION, because a date is fixed width, so neither could have violated a growth predicate no matter who wrote it. EXPOSURE SINCE THE RULE LANDED IS ZERO. The window was not clean; it was EMPTY, and a clean-looking empty window is DOCTRINE_ENFORCEMENT.md section 9's vacuous pass -- committed inside the record that names it. THE ROOT CAUSE IS THE INSTRUMENT, NOT THE PROSE, WHICH IS WHY THIS IS A LEAF AND NOT AN ERRATUM: --replay printed 248 growth events and no denominator, so "clean since X" was unfalsifiable by construction and the author had nothing to divide by. FIX: the same history walk already visits every part-touch, so report EXPOSURE -- touches whose field text changed at all -- and split it into byte-neutral date overwrites (the one edit the contract permits) versus real narrative rewrites, which are the only touches a growth predicate can ever fire on. Reuse the walk, never fork it (feedback_full_factorization). Add --since so a window is DERIVED rather than hand-counted: -2.3 published "the five commits since" and the number was SEVEN by the time the slice ended, because writing it added two -- 0051's stale-on-arrival failure in a sentence rather than in a field. WHAT IT MAY NOT DO: it may not rewrite 0067's landed claim (0038, 0031) -- the correction is ADDITIVE, an amendment section naming the corrected strength, which is the treatment 0064 (f) used for exactly this. VERIFY WITH: --replay reporting the denominator, --since 16b3ab5 reporting exposure 2 with 0 narrative rewrites, and the 18-row control still 0 failed.`
  Verification: `DONE 2026-08-14. THE CLAIM WAS RE-MEASURED AND IS CORRECTED ADDITIVELY, NOT REWRITTEN. --replay now reports the denominator it always walked past: over all history, 587 part-touches, 332 field edits, of which 13 date-only and 5 equal-length rewrites are byte-neutral BY CONSTRUCTION and cannot fire the predicate however they are written, leaving 314 AT-RISK rewrites. So the class is 248 of 314 at-risk rewrites -- 79.0 percent -- and that RATE is a far stronger justification for the gate than the bare count was: four times in five, an author who rewrote that field's narrative grew it. THE BUCKETS DISCRIMINATE DATE-ONLY FROM MERELY BYTE-NEUTRAL, which a first cut did not: normalizing the ISO date token separates the edit the contract PRESCRIBES from an edit that happened to preserve its length, and calling all 18 date-only would have shipped a second imprecise label inside the leaf repairing an imprecise label. THE POST-RULE WINDOW, now DERIVED with --since 16b3ab5 rather than hand-counted: 7 commits, 9 touches, 2 field edits, BOTH date-only, 0 at-risk. EXPOSURE ZERO, and the instrument now REFUSES the reading rather than printing a clean bill -- it emits EXPOSURE TO THE PREDICATE IS ZERO ... a clean result here is VACUOUS. That is the correction: 0067's "every commit since is clean, that is E1 working" asserted a pass over an empty sample, which is DOCTRINE_ENFORCEMENT.md section 9's vacuous pass committed inside the record that cites section 9. 0067 gains an AMENDMENT section; not one landed byte of it was rewritten (0038, 0031, the 0064 (f) treatment). The script's own docstring IS corrected in place rather than amended, because source is maintained documentation and not a layer-B record. SECOND CORRECTION IN THE SAME CLASS: -2.3 published "the five commits since", which was SEVEN by the time the slice ended because writing the sentence added two -- 0051's stale-on-arrival failure arriving in prose rather than in a field, and the reason --since exists rather than a number in a sentence. CHECKS: python3 scripts/part_change_gate.py --replay and --replay --since 16b3ab5 (both figures above, derived); --self-test 18 rows / 0 failed, UNCHANGED -- the predicate did not move and must not have; --census unchanged at 91 parts / 92 lines / 72,716 B; the live gate ok on the tip basis; bash scripts/check_doctrines.sh all 11 PASS, still no twelfth; python3 scripts/frontier_integrity.py 0 violations; bash scripts/check_markdown_tables.sh clean; cargo check --all-targets and cargo fmt --all --check exit 0. HONEST LIMIT: exposure counts a field EDIT, never an author's INTENT -- someone who considered appending and did not is invisible, and no instrument can see that. What it fixes is narrower and real: a rate can no longer be published without the population it is a rate over.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24 — a rate published without its population`

### Registered at `-2.4` — a residue it measured and declined to sweep

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.25`
  Status: `pending`
  Goal: `7 of 67 rows in docs/decisions/INDEX.md carry no Date, Status or Tags cell at all — the literal-TOC front door proves membership and silently loses three columns.`
  Acceptance: `THE SUBJECT IS MEASURED, NOT SUSPECTED (0066 (f)): records 0042 through 0048 -- seven consecutive rows -- end after the Title cell, so a reader asking whether a record is still accepted finds nothing there. Found by -2.4's SUBJECT leg, which reports them `no state recorded` rather than padding them to the live value; padding is what would have hidden it, and control row S4 is the row that holds that open. WHY NO GATE SEES IT: TABLE-RENDER-FIDELITY is DELIBERATELY silent on rows with FEWER cells than the header -- GFM pads them and nothing is dropped from the source -- so this is the exact complement of the class that doctrine owns, and it is correctly outside it. MEMORY-ARCH asserts every record file is INDEXED, never that its row is complete; --partitions asserts a literal_toc NAMES every member, and naming is satisfied by the link alone. So three mechanisms pass over the same seven rows. WHAT IT MUST DECIDE, and the cheap repair is not automatically the right one: whether the fix is (1) fill the 21 missing cells from each record's own dated header, (2) assert row COMPLETENESS in the literal_toc clause so the class cannot recur, or (3) both -- with (2) the only one that survives the next author. IT MAY NOT infer a Status it cannot read: every one of the seven must be filled from the RECORD, never defaulted to `accepted`, which is the invention this leaf exists to prevent. NOTE THE ORDERING CONSTRAINT: -2.4a moves this collection into a class whose navigation legs read the same front door, so run this AFTER -2.4a or prove the two do not interact. VERIFY WITH: the probe reporting 0 `no state recorded` for docs/decisions/, a control row that FIRES on a stripped row and stays SILENT on a complete one, and check_doctrines.sh all 11 PASS.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `done` | **The rollover landed.** Predecessor `sealed` at **585,505 B of 585,728 B** (+151 B, no breach); 20 leaves adopted, 0 closed; both index rows swapped; all 11 doctrines PASS. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2` | `done` | **The target is settled ⇒ [`0066`](../decisions/0066-a-target-no-admissible-derivation-can-reach.md).** Outcome (b): (a) was TESTED and cannot reach the floored class at **any** value — the derivation space tops out at `358 × 384 = 137,472 B` and one part's evidence alone is **268,021 B**. Two residues registered as `-2.22` / `-2.23`. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3` | `done` | **The rule is gated ⇒ [`0067`](../decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md).** A **fourth** assertion inside `MEMORY-ARCH`, not a twelfth doctrine (`0065` §(b)). The basis was the ruling: *worktree vs `HEAD`* is **identically empty at every CI checkout**. Class closed: **248** growth events, **+72,360 B**. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24` | `done` | **Registered and executed after `-2.3`, on a defect in `-2.3`'s own work.** `--replay` printed a numerator with no population, which let `0067` read an **empty** window as a clean one. The class is **248 of 314 at-risk rewrites (79.0 %)**; post-rule exposure is **zero**. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4` | `active` | **Split into `-2.4a` / `-2.4b` / `-2.4c` ⇒ [`0068`](../decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md).** Outcome **(a) rejected for all three**, measured: subject **0 / 0 / unrepresentable**, removals **0 ever**, and the archive precondition fails at **414** and **493** inbound references. What diverges is what it takes to land the replacement. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b` | `blocked` | Out of the ordered frontier per *Blocker Rules*: the class needs a **bounded** complete mandatory index and `KNOWLEDGE_MAP.md` is **1,065,652 B** with `root_view`/`shards` unmet, owned by `-2.5`. Unblocks when `-2.5` lands. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a` | `done` | **`docs/decisions/` is `maintained_reference` / `authority_governed`.** `0060` §(c)'s checker-mode migration paid on all four legs, debt **drift 0**, navigation **1 / 1 / 68**. Controls **31** and **24** rows, 0 failed. `0068` amended: the probe's universe now covers ruled-on collections, so executing a ruling cannot shrink its own falsifier. |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4c` | `pending` | Inherits `-2.4`'s slot: `docs/evidence/` is independent of `-2.5`, but its `query_contract` front door names **no member by design**, so the class's navigation leg has no enumeration to count. |
| 2 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5` | `pending` | Adopted from `.21`, the predecessor's frontier order preserved. KNOWLEDGE_MAP.md has no shards and therefore no bounded root view — the generated_projection class's only two size requirements. |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6` | `pending` | Adopted from `.24`, the predecessor's frontier order preserved. docs/TASK_TREE_INDEX.md — the front door .16b1 minted is itself a monotone projection with zero shards. |
| 4 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7` | `pending` | Adopted from `.6b`, the predecessor's frontier order preserved. Build the ANVIL-local data registry and its single deterministic checker. |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.8` | `pending` | Adopted from `.7`, the predecessor's frontier order preserved. Register the check in every enforcement layer, and prove it can fire. |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.9` | `pending` | Adopted from `.9`, the predecessor's frontier order preserved. DEVELOPMENT_NOTES.md — audit for partitioning, decision-record routing, or frozen_legacy. |
| 7 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.10` | `pending` | Adopted from `.11`, the predecessor's frontier order preserved. The mdBook and USER_GUIDE.md — classify, most likely maintained_reference. |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.11` | `pending` | Adopted from `.12b`, the predecessor's frontier order preserved. The routing re-audit: prove no bounded surface routes overflow into an uncontained neighbour, and diff the census against .3's baseline. |
| 9 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12` | `pending` | Adopted from `.13`, the predecessor's frontier order preserved. MEMORY.md — its line cap is vestigial and its byte headroom is thinning. |
| 10 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.13` | `pending` | Adopted from `.14`, the predecessor's frontier order preserved. docs/coverage-baseline.md — past rollover on LINES, the cause being chronology inside a bounded_snapshot. |
| 11 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.14` | `pending` | Adopted from `.15`, the predecessor's frontier order preserved. SESSION_BOOTSTRAP.md — at warning on all three axes, with less than one ordinary update of room. |
| 12 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.15` | `pending` | Adopted from `.17`, the predecessor's frontier order preserved. Three maintained_reference surfaces have no route from README.md at all — the class's bounded-navigation clause failing. |
| 13 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.16` | `pending` | Adopted from `.18`, the predecessor's frontier order preserved. The work-unit-id gate this class's authority rests on admits an ordinary filename. |
| 14 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.17` | `pending` | Adopted from `.22a`, the predecessor's frontier order preserved. ROADMAP.md — 13 of 18 phase sections over target, the worst a closed phase carrying its history inside a current-state read path. |
| 15 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.18` | `pending` | Adopted from `.22b`, the predecessor's frontier order preserved. docs/decisions/ — 54 of 57 records over the contract-derived per-part target. |
| 16 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.19` | `pending` | Adopted from `.22c`, the predecessor's frontier order preserved. docs/knowledge/ — 62 of 91 fact cards over the template-derived per-part target. |
| 17 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.20` | `pending` | Adopted from `.22d`, the predecessor's frontier order preserved. docs/evidence/ — past its per-part target on the maximum-content-line axis. |
| 18 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.21` | `pending` | Adopted from `.23`, the predecessor's frontier order preserved. A fact card's reverify: leg asserts a quantity the instrument is designed to let move, so it goes false on the next ordinary commit. |
| 19 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.22` | `pending` | Registered at `-2.2`, appended rather than inserted: the rows above carry the **predecessor's** recorded priority and re-ordering them would replace a derivable fact with a judgement. 42 registry owner fields still name an id in a file closed to writes. |
| 20 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.23` | `pending` | Registered at `-2.2`, same reason. The per-part target has one **measured** factor that drifts it upward as the collection grows — outcome (c) reached through a factor. |
| 21 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.25` | `pending` | Registered at `-2.4`, same reason. **7 of 67** rows in `docs/decisions/INDEX.md` carry no Date, Status or Tags cell — three mechanisms pass over them, and each is correct to. |

**Orders `2`–`18` are the predecessor's frontier, re-homed with its relative priority intact** (it arrived as `1..20` at `-2.1`; `-2.2` and `-2.3` have since closed and dropped to `—` on this tree's convention, the survivors compacting behind them). They are *eligible*, not *validated*: each adopted acceptance still lives in the sealed file, and every predecessor leaf that ran its own first measurement step falsified something it had assumed ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)) — `-2.4` makes that five for five. Re-confirm the premise before working one.

**Order `1` is `-2.4`'s surviving child occupying `-2.4`'s own slot, and that is not a re-ordering.** A split places its children where the split leaf stood (`docs/TASK_TREE.md` *Current Frontier Rules*), so every inherited row moves down by exactly the same amount and the **relative** priority the predecessor recorded is untouched — which is the property `-2.1` bought and this table protects. `-2.4b` is `blocked` and therefore carries **no order at all**, per *Blocker Rules*; it is listed as a `—` record row so a reader sees it rather than having to notice its absence.

**Orders `19`–`21` are native to this tree** and are **appended, never inserted.** Ranking a leaf `-2.2` discovered above the ones the predecessor ranked would replace a derivable fact with a fresh judgement, and the whole point of `-2.1`'s ordering was that the priority is re-derivable rather than re-chosen. If either turns out to be urgent, that is a re-ordering to argue for explicitly, in its own slice.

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

- `2026-08-14`: **A limit is settled by bounding the derivation space, not by picking a
  number in it** ⇒ [`0066`](../decisions/0066-a-target-no-admissible-derivation-can-reach.md).
  `.16b3c` offered re-derivation or `unreachable` as alternatives; `-2.2` computed the
  **ceiling** of everything re-derivation can produce — `health_target.lines ×
  max_line_bytes`, the only two cost models `_derive_block_target` admits — and found the
  floor **1.95×** above it. That turns a choice between two options into a **result**, and
  it is the cheap step: one product of two declared numbers, computable before any
  re-derivation is attempted.
- `2026-08-14`: **A declaration's PRESENCE must be derived, or the leg that validates it is
  silent on its deletion.** The first cut of `unreachable_declaration()` validated the block
  where it found one — and would have passed `DOCTRINE_ENFORCEMENT.md` §9's *delete the
  subject* test on the day it was written. Presence is now measured from the tree with
  `task_part_pressure_probe.dissect` (reused, not re-implemented), so the block is
  **required** where the floored count is nonzero and **forbidden** where it is zero.
  Control row **V6** is the one that proves it.
- `2026-08-14`: **Two residues were registered rather than swept**, `-2.22` and `-2.23`,
  and both were **measured first**: 42 registry owner fields naming ids in a file closed to
  writes, and a target whose measured factor drifts it upward. Sweeping either inside this
  leaf would have been the bulk normalization `TOOLBOX.md` §10 records matching 22 landed
  records by accident — and `-2.22`'s repair specifically must **discriminate** `owner` from
  `authority`, which a mechanical pass would not.
- `2026-08-14`: **The new rows are appended to the frontier, not inserted.** `-2.1` chose
  the adopted order so the predecessor's priority would be **re-derivable rather than
  re-chosen**; ranking two freshly-discovered leaves above nineteen inherited ones would
  spend that property on a judgement made in the same slice that found them.

- `2026-08-14`: **A gate over a CHANGE must name its comparison basis, and the obvious basis
  is the vacuous one** ⇒ [`0067`](../decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md).
  Every doctrine registered here asserts a property of the *tree*, which has one possible
  basis and cannot get it wrong. A change has **three** — worktree, index, `HEAD` — and they
  **coincide the moment the commit lands**, so *worktree vs `HEAD`* is identically empty at
  every CI checkout. That failure is silent, and `0057` says the layer it happens at is the
  one nothing in the repository can observe. Ruled: the **index** against `HEAD` when
  something is staged, falling back to `HEAD` against `HEAD~1` on a clean tree.
- `2026-08-14`: **The predicate is the field REGION, not the field line — found by
  re-confirming the premise, not by design.** `.16b3d` specified *"its `- Last updated:`
  line"*; one part carries **two**, so the singular is undefined there and a per-line
  predicate is escapable by appending a new line. This is a **third syntax** after `0063`'s
  two, and the repair is that record's own §(a) rule — *write against the contract, never
  against the syntax the worst instance happens to use* — applied one level down, to a line
  rather than to a word.
- `2026-08-14`: **The assertion is one-sided because a shrink is COMPLIANCE, measured.** 66
  shrink events exist over 27 parts, and they are the contract's own *overwrite in place*
  producing a shorter value. `0063` §(d)'s *"a shrinking number is a failure"* holds for the
  **aggregate** `## metadata` figure and does not transfer to one part's field. A gate that
  fired on the operation the contract prescribes is a gate that gets argued with.

- `2026-08-14`: **A count is not a rate, and an instrument that prints one without its
  population invites a false claim from its own author.** `-2.3` shipped `--replay` reporting
  248 growth events and no denominator, then used a clean post-rule window as evidence that
  E1 had been working. Re-measured: that window contained **zero** at-risk edits, so it was
  **empty**, not clean — `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass, committed inside the
  record that cites §9. The repair is in the **instrument**, not the prose: the walk already
  visited every touch, so it now reports exposure and **refuses** to present an all-neutral
  window as a pass. `-2.24`.
- `2026-08-14`: **A selector that narrows as its ruling is executed makes the ruling
  unfalsifiable.** `0068` names its own falsifier — *any REMOVAL leg reading nonzero* — and its
  probe selected on `file_count.status == "unmet"`, the state a collection is in *before* anyone
  rules on it. `-2.4a` flips that field to `inapplicable`, so the collection would have left the
  universe **in the commit that acted on the measurement**. That is
  [`0051`](../decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
  stale-on-arrival failure reached through a **selector** rather than a field, and the repair is in
  the instrument: both statuses mean *no operation bounds this member count*.
- `2026-08-14`: **The widening is the finding, not the fix.** It pulled `docs/tasks/` into the
  probe, where its retirement class measures **72 of 91** — **non-empty**, still rejected, on the
  precondition leg alone. So `0060` §(a)'s hand-made ruling is now mechanically re-derivable, and
  control row `S7` holds two collections with **opposite** subject verdicts in one run — which a
  leg returning a constant passes neither half of. A probe whose headline is a string of zeros
  invites exactly that doubt; this is the answer to it.
- `2026-08-14`: **An operation named as a bound must be TESTED before the alternatives are
  weighed** ⇒ [`0068`](../decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md).
  `.19` offered three dispositions and forbade defaulting to the weakest. `-2.4` measured
  the *named* one instead of choosing among them: its subject class is **0 of 67** and
  **0 of 92**, is **unrepresentable** in the third collection's schema, and **0** members
  have ever left any of the three in the whole history of the repository. That is
  `0066` §(a)'s cheap step — bound the candidate before ranking the alternatives — applied
  to an operation rather than to a target.
- `2026-08-14`: **The split is the measurement's outcome, not a size judgement.** `.19`
  said in its own words *"the three are not one question wearing one id — split it if they
  diverge"*, which makes the divergence something to **measure**, not to assert. They
  converge on the common half and diverge on the replacement's landing condition:
  `docs/decisions/` measures clean on every navigation leg today, `docs/knowledge/` needs a
  bounded front door that is `-2.5`'s work, and `docs/evidence/`'s front door is a
  **query contract** that names no member by design. One leaf could not have landed all
  three, and the reason is a dependency rather than effort.
- `2026-08-14`: **`unrepresentable` is kept distinct from a measured zero**, in the probe
  and in the record. `docs/evidence/`'s digest schema has no status field at all, so its
  retirement class is not *empty* — it cannot be written down. Collapsing the two would be
  `-2.24`'s defect committed one leaf later: that leaf existed because a byte-neutral edit
  and a contract-prescribed edit had been given one label.
- `2026-08-14`: **A window written into prose is stale on arrival, exactly like a hash.**
  `-2.3` published *"the five commits since"*; writing the sentence added two, and the true
  number was seven before the slice ended. That is [`0051`](../decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
  failure mode arriving in a sentence rather than in a field, and it is why `--since` derives
  the window instead.
- `2026-08-14`: **`-2.12` is NOT promoted, on a measurement that contradicted the argument
  for promoting it.** See the answered Open Question below: 148 enforced-era revisions,
  slope `−0.75 B`, deltas 71 positive / 70 negative, and the largest compressions occurring
  at *comfortable* headroom — so the series is content-driven, not censored by the cap.

## Open Questions

- ~~Which of the 20 adopted leaves are still worth doing?~~ **Answered at `.1` for the
  *closure* question and deliberately left open for the *premise* question.** None qualified for
  closure (Decisions, above). Whether each leaf's stated premise still holds against today's
  registry is a different question, it is not answerable in a boundary move, and it is pushed
  into every adopted node's own acceptance as a re-confirmation step — which is where the
  predecessor's own leaves kept finding their premises false.
- ~~Should `-2.12` be promoted above its inherited frontier order?~~ **ANSWERED `2026-08-14`:
  NO — and the argument that opened this question was itself a small-window artifact.** It was
  registered on *"six consecutive commits inside the last 2 % of the cap,"* which is a 6-point
  reading of a **148-revision** series. Measured over the whole enforced era (from `e801617`,
  where the byte cap entered the checker):
  **slope `−0.75 B` per revision** — the file trends *down*; **minimum headroom ever reached:
  1 B**, so the boundary has already been touched and the commit landed; **70 of 148**
  revisions above 6,000 B, i.e. living at the cap is this file's sustained normal, not a new
  condition. **The censoring objection was tested rather than waved off**, because a series
  held flat *by* a fail-closed gate looks identical to one that simply is not growing: the
  deltas are **71 positive / 70 negative, means `+67 B` / `−66 B`, net drift `+137 B` over 147
  deltas**, and the largest compressions do **not** cluster at low headroom (−325 B at 247 B
  free, −258 B at 595 B, −211 B at 365 B). They are content-routing decisions — the biggest,
  `596e624`, is titled *"the growth was one shadow"* — not squeeze-to-fit. So this is
  `MEMORY_ARCHITECTURE.md` §10's compaction discipline working at roughly every other commit,
  which is what a bounded overwrite-only file is supposed to look like. `-2.12` stays at order
  **9**; promoting it would have spent the tree's re-derivable ordering on a judgement the
  measurement does not support. Re-derive with the delta series over `MEMORY.md` from
  `e801617`.
- ~~Does the adopted `-2.3` merge with `UNGATED-PRACTICE-AUDIT.10`?~~ **Answered: explicitly
  NOT one leaf, but one HOST** ⇒ [`0065`](../decisions/0065-a-shared-host-is-not-a-shared-leaf.md).
  `-2.3` is fully specified and deadlock-free; `.10` still owns an open design question, so
  merging would put a ready implementation behind an unready one. Both legs land **inside
  `MEMORY-ARCH`** on the `.26` precedent, **neither may mint a twelfth doctrine**, and `-2.3`
  runs first because the per-part change harness is its by-product.

## Blockers

- **`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b` is blocked by `-2.5`.** *The blocker:*
  the `maintained_reference` class requires *"a bounded complete mandatory index"*, and
  `docs/knowledge/`'s declared index is `KNOWLEDGE_MAP.md` — **1,065,652 B over 2,914
  lines**, with `root_view` and `shards` both recorded `unmet` by
  `live_doc_inventory.py --operations`. *Why it blocks:* classifying the collection into
  a class whose containment clause names a bound its index does not have would assert the
  classification ahead of its measurement — the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1
  disqualifies, and the move `0060` §(d) already refuses under *"classification alone never
  waives existing debt"*. *Unblock condition:* `-2.5` lands a bounded root view for
  `KNOWLEDGE_MAP.md`. *What runs instead:* `-2.4a` (order 1) and `-2.4c` (order 2), both
  independent of it.
- Otherwise none. The predecessor's headroom was the blocker,
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(a) measured
  it away, and `.1` discharged it: the part is `sealed` at **585,505 B of 585,728 B** and the
  collection reports **rollover-required 1 → 0 of 91 parts**. No ceiling was breached, raised or
  re-derived.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-14` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a` | **Pay the migration trap, then move the record.** `python3 scripts/live_doc_inventory.py` `--partitions` / `--authority` / `--debt` / `--operations` / `--classify` / `--axis-liveness`; `bash scripts/control_partition_declarations.sh`; `bash scripts/control_authority_declarations.sh`; `python3 scripts/collection_bound_operation_probe.py` and `--self-test`; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `bash scripts/check_markdown_tables.sh`; `bash knowledge-map/scripts/gen_knowledge_map.sh`; `python3 scripts/gen_task_index.py`; `cargo check --all-targets`; `cargo fmt --all --check`. | **`docs/decisions/` is `maintained_reference` / `authority_governed`, and every leg `0060` §(c) warns about was proved by RUNNING the mode.** (1) `--partitions` still measures it — **68 parts / 5,120 B / 65 over** — because that mode selects on the part selector, untouched. (2) `--debt` still reads **per_part**: baseline **37,427**, actual **37,427**, **drift 0**, ceiling **63,488** unchanged — the debt is *not* waived. (3) `--authority` gained four navigation legs, **measured before they were declared**: **1 hop / depth 1 / 68 entries**, the shallowest instance in the class. (4) `era_unresolvable()` is **era-wide**, verified rather than assumed, so the pinned **17**-commit residue did not move while governed events went **996 → 1,092** and the residue stayed **0**. `--classify` **15 → 16** and **4 → 3**. **Three control rows caught their own staleness first** — `K`, `K4`, `U` returned `negative_control.sh` **exit 9**, *the mutation never landed*, rather than a false verdict, their carriers being text this leaf replaced; repointed, and **`K6`** (31 rows) and **`G2b`** (24 rows) added to fire on this record specifically. **A defect in this session's own prior commit was found and repaired additively:** the probe selected on `unmet` alone, so executing the ruling would have dropped this collection out of `0068`'s universe **in the commit that acted on the measurement** — `0051`'s stale-on-arrival failure through a *selector*. `UNBOUNDED_MEMBER_COUNT` now covers `inapplicable`; `0068` **amended additively**, no landed byte rewritten. **The widening pulled in `docs/tasks/` and that is the strongest result**: subject **72 of 91**, removals **0**, **1,078** references from **304** files — `0060` §(a) re-derived mechanically, and proof the SUBJECT leg is no constant (row `S7`). Probe **15 rows / 0 failed**, `F1` having **failed rather than passed** when the selector widened. All **11** doctrines PASS (`KNOWLEDGE-MAP` fired first on the amended `reverify:` — the gate working); frontier **0 violations**; `cargo` legs exit 0. |
| `2026-08-14` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4` | **Test the named operation, then split on what the test found.** `python3 scripts/collection_bound_operation_probe.py` and `--self-test` (new tracked instrument); `python3 scripts/live_doc_inventory.py` `--partitions` / `--authority` / `--debt` / `--operations` / `--classify` / `--axis-liveness`; `navigation_state()` read directly for the three collections; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `bash scripts/check_markdown_tables.sh`; `python3 scripts/gen_task_index.py`; `cargo check --all-targets`; `cargo fmt --all --check`. | **The premise moved in every figure it quoted, and outcome (a) is rejected on measurement rather than on preference.** Re-confirmed first: `docs/decisions/` **67 records / 1,170,974 B** (acceptance said 58 / 906 KB), `docs/knowledge/` **92 / 426,389 B** (said 90 / 409 KB), `docs/evidence/` **3 digests** (said 3 / 7 KB; the collection is 22,126 B with its two non-digest members). **SUBJECT: 0 of 67 · 0 of 92 · UNREPRESENTABLE** — the digest schema's 8 `EVIDENCE-CITATIONS`-enforced fields carry no status at all, so that class cannot be written down, let alone counted. **REMOVAL: 0 members have ever left any of the three, over all history** — monotonicity measured, not asserted, and the leg that needs no per-collection vocabulary. **PRECONDITION: 414 references / 135 files (6 Tier-1 mandatory reads, 5 registered checks)** for `docs/decisions/` and **493 / 181 (7 and 8)** for `docs/knowledge/` — `0060` §(a)'s ground reproduced on two further collections, with the citation leg an **under-count** that argues against its own conclusion. **A second independent blocker for `docs/evidence/` alone:** `EVIDENCE-CITATIONS` fails closed on an unclassified bank and its only absorbing bucket is **pinned at `GRANDFATHERED_COUNT=72` + SHA-256**, so archiving a digest is forbidden by a live gate rather than merely unbuilt. **The divergence is in the replacement's landing condition and it is three-way**, measured with the checker's own `navigation_state()`: decisions **1 hop / depth 1 / 67 entries**, both targets met with slack; knowledge's index is **1,065,652 B** with `root_view`/`shards` unmet (⇒ `-2.4b` **blocked** on `-2.5`); evidence's `query_contract` front door names **no member by design**, so `index_shape()` floors on it **correctly**. Probe **13 rows / 0 failed**, rung R1 throughout, with **S0 asserting the real repository clean before any row runs**; `S1`/`S2` are the two halves of one leg (sweep the live value ⇒ **91 retired + 1 stateless = 92**; leave it ⇒ **0**), `S3` holds `unrepresentable` distinct from zero, `S4` proves a Status-less row reads **unknown** rather than `accepted`, and `F1`–`F6` are six floors including §9's *delete the subject*. **A defect was found and registered rather than swept:** **7 of 67** rows in `docs/decisions/INDEX.md` carry **no Date, Status or Tags cell at all** ⇒ `-2.25`. All **11** doctrines PASS; frontier integrity **0 violations**; `cargo` legs exit 0 (no Rust touched). |
| `2026-08-14` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24` | **Re-measurement of `-2.3`'s own claim.** `python3 scripts/part_change_gate.py --replay` and `--replay --since 16b3ab5`; `--self-test`; `--census`; the live gate; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `bash scripts/check_markdown_tables.sh`; `cargo check --all-targets`; `cargo fmt --all --check`. | **The claim does not hold, and the instrument is why.** `--replay` reported **248 growth events** with no denominator, so *"every commit since is clean"* was unfalsifiable. With the population: **587 touches, 332 field edits — 13 date-only + 5 equal-length rewrites byte-neutral BY CONSTRUCTION, 314 at-risk** ⇒ the class is **248 of 314 (79.0 %)**, a rate that justifies the gate far better than the count did. Post-rule window, now **derived** by `--since`: **7 commits, 9 touches, 2 field edits, both date-only, 0 at-risk** ⇒ **exposure zero**, so `0067`'s *"that is E1 working"* asserted a pass over an empty sample — §9's vacuous pass, inside the record citing §9. The instrument now **refuses** that reading by name. Buckets discriminate **date-only** from merely byte-neutral by normalising the ISO token, rather than shipping a second imprecise label inside the leaf repairing one. `0067` **amended additively**; the docstring **corrected in place** (source is maintained, not a layer-B record). `--self-test` **18 rows / 0 failed, unchanged** — the predicate did not move. All **11** doctrines PASS; frontier **0 violations**; `cargo` legs exit 0. |
| `2026-08-14` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3` | **Premise, then the gate, then the host.** `python3 scripts/part_change_gate.py` `--census` / `--replay` / `--self-test` / `--basis`; a **live host-integration proof** in both directions on `docs/tasks/BOOK-PARAGRAPH-BLOBS.md` (stage a field growth, then leave the same growth unstaged); `bash scripts/check_memory_architecture.sh`; `bash scripts/check_doctrines.sh`; `bash scripts/check_markdown_tables.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/live_doc_inventory.py` `--partitions` / `--authority` / `--debt` / `--operations` / `--classify` / `--axis-liveness`; `python3 scripts/pinned_git_tally_census.py`; `bash knowledge-map/scripts/gen_knowledge_map.sh`; `python3 scripts/gen_task_index.py`; `cargo check --all-targets`; `cargo fmt --all --check`. | **The premise held in outline and was corrected in three particulars — the fourth adopted leaf running to correct its own.** One part carries **two** `- Last updated:` lines, so the specified per-line predicate is undefined there and escapable by appending a **new** line: a **third syntax**, repaired by making the subject the field **region** — `0063` §(a)'s own *write against the contract* arriving one turn later. The assertion is **one-sided** because history's **66** shrink events over 27 parts are the contract's own overwrite-in-place (`0882141`: 135 → 127 B), so a two-sided predicate would fire on **compliance**. Census **92 field lines over 91 parts / 72,716 B**, not the 90 quoted. **The basis was the ruling** ⇒ `0067`: three candidate bases **coincide the moment the commit lands**, so *worktree vs `HEAD`* is identically empty at every CI checkout — green forever at the layer `0057` says nothing in the repo can read. Ruled **index vs `HEAD`**, falling back to **`HEAD` vs `HEAD~1`**, and **proved live both ways**: staged growth **128 → 200 B** fails the host at **exit 1**; the same growth **unstaged** is silent at **exit 0**. `--self-test` **18 rows / 0 failed**, rung R1 throughout, exit-code discriminated, `S0` asserting the real tree silent **first**; `S4` fires on accretion with no `Previously` in it, `S5` on a second field line, `S6`/`S8` stay silent on a shrink and on 4 KB elsewhere, `F2`/`F3` floor at **exit 2** (§9 *delete the subject*). `--replay` re-derives the class over all **591** commits: **248** growth events, 44 parts, **+72,360 B** — last event **`90def07`, the commit immediately before the prose rule landed**, so E1 had held and is still not evidence (`0047`). **All 11 doctrines PASS and there is no twelfth** (`0065` §(b)). `TABLE-RENDER-FIDELITY` **fired on this slice's own `docs/decisions/INDEX.md` row**, which landed a blank line below the table and rendered as an orphan; re-seated, then clean at **3,166 rows / 535 tables**. Frontier integrity **0 violations**; the pinned-literal census reports **no candidate** in the new script; `cargo` legs exit 0 (no Rust touched). |
| `2026-08-14` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2` | **Premise, then settlement.** `python3 scripts/task_part_pressure_probe.py` (the EVIDENCE FLOOR leg, re-run against the post-rollover tree); `python3 scripts/live_doc_inventory.py` `--partitions` / `--authority` / `--debt` / `--operations` / `--classify` / `--axis-liveness`; `bash scripts/control_partition_declarations.sh`; `bash scripts/check_doctrines.sh`; `python3 scripts/frontier_integrity.py`; `python3 scripts/gen_task_index.py`; `cargo check --all-targets`; `cargo fmt --all --check`. | **The premise holds and (a) is insufficient — measured, not argued.** Evidence leg **1,185,432 → 1,242,990 B**; floored class **14 of 89 → 14 of 91** (count unchanged, denominator moved with two rollovers); the quoted **2,936 B/node** is the *worst part's* against a per-part **median of 748 B**. The admissible derivation space tops out at `358 × 384 =` **137,472 B** and one part's evidence alone is **268,021 B = 1.95×** it, so no re-derivation reaches the class ⇒ outcome **(b)**. Target **22,528 → 23,552 B** from the *mandatory* multiplicand re-measure **14 → 15** alone; floored **14 → 13**, over-target **40 → 40** — **disclosed, not claimed as progress**. Debt baseline **571,398 B unchanged byte for byte**, frozen ceiling **585,728 B** unchanged. **`--partitions` and `--authority` were RED on the unmutated tree at leaf start** — `multiplicand 14 vs 15`, `index_entries 90 vs 91` — left by `-2.1` two commits earlier under a correct all-11-green record, because no mode is in the driver until `-2.8`; both repaired here. Control **30 rows / 0 failed** (was 23): `V1`–`V6` fire, `V7` silent, and **row B caught its own staleness first** (`exit 9`, *the mutation never landed*) because the density constant it mutates had moved. All **11** doctrines PASS; frontier integrity **0 violations**; `docs/TASK_TREE_INDEX.md` regenerated, never hand-edited; `cargo` legs exit 0 (no Rust touched). |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | **Execution.** `python3 scripts/rollover_minimal_cost_probe.py --self-test`; `python3 scripts/task_part_pressure_probe.py` (the ROLLOVER leg, read at the *result*); `python3 scripts/frontier_integrity.py`; `python3 scripts/gen_task_index.py` (regenerated, never hand-edited); `bash scripts/check_doctrines.sh`; `cargo check --all-targets`; `cargo fmt --all --check`. | **The seal landed inside the bound.** Part **585,354 → 585,505 B** against the frozen **585,728 B** ceiling — **+151 B**, headroom **374 → 223 B**, no breach and no ceiling touched. Collection **rollover-required 1 → 0** of 91 parts; `sealed` **1 → 2**. **20 leaves adopted, 0 closed**, ids assigned in the predecessor's frontier order. Index rows swapped: **234 B out, 301 B in**, window **20,169 → 20,236 B**, headroom **311 → 244 B**. `frontier-integrity` **91 trees / 252 rows / 759 nodes / 0 violations** — the leg that would have caught any of the 20 new row/node status pairs disagreeing. `docs/TASK_TREE_INDEX.md` carries the continuation **in both directions** (`continues` on this tree, `successor` on the predecessor), so the parity tuple is whole. Probe **7 rows / 0 failed**. All **11** doctrines PASS. `cargo` legs exit 0 (no Rust touched). |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | Registration only. `python3 scripts/rollover_minimal_cost_probe.py --self-test` (the new tracked instrument's rung-R1 control) and `--part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` (the live reading this leaf is scoped against); `bash scripts/check_doctrines.sh`. | **7 rows / 0 failed**; minimal seal **57 B against 374 B — FITS, 317 B remaining**; open work **28 of 67 nodes — 20 leaves, 8 containers**. All **11** doctrines PASS. The predecessor is untouched by this commit — **0 bytes** — which is what makes it the preparatory commit `0064` §(e) requires. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a — the aggregate that is the decisions made` | Executes `0068` for the first of the three. Amends `0068` additively after finding that executing a ruling shrank the instrument that justified it. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4 — an operation that has never had a subject is not a bound` | The split, earned by the measurement rather than asserted. Settles the common half — **(a) rejected for all three** ⇒ `0068` — and registers `-2.25` from measured residue. Fifth leaf running, fifth premise corrected. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.24 — a rate published without its population` | Repairs a defect in `-2.3`'s own instrument and the claim it enabled. Also answers and closes the `-2.12` promotion question: **no**. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3 — a change-scoped gate must name its basis` | Closes `0063` §(f)'s named gap and builds the harness `UNGATED-PRACTICE-AUDIT.10` attaches to. Fourth leaf running, fourth premise corrected. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2 — a target no admissible derivation can reach` | The first adopted leaf worked, and the third in a row whose own first measurement step corrected its premise. Registers `-2.22` and `-2.23`. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — the rollover its predecessor could not afford to record` | Execution: the atomic transition. Two commits for one leaf, deliberately — `0064` §(e) requires the open-node rule settled *before* the seal, and the doctrine requires the seal itself atomic. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — a rollover adopts the open work it cannot rewrite` | Registration. The subject names **this** leaf, and it resolves: the node record above lands in the same commit, so the id is in the domain `docs/TASK_TREE_INDEX.md` publishes at that tree state — unlike the 13 registration commits `WORK-UNIT-ID-DOMAIN-GAP` pins, which name a `.N` their tree never declared. |

## Changelog

- `2026-08-14`: `-2.4a` moved `docs/decisions/` to `maintained_reference` / `authority_governed`,
  paying `0060` §(c)'s checker-mode migration on all four legs with the `.5b` debt **drift 0**.
  Controls extended to **31** and **24** rows. `0068` **amended additively**: its probe selected
  on `unmet` alone, so executing the ruling would have dropped the collection out of the record's
  own falsifier — the universe now covers ruled-on collections, which pulled in `docs/tasks/` at a
  **non-empty** subject of 72 of 91 and proved the SUBJECT leg is no constant. Frontier moves to `-2.4c`.
- `2026-08-14`: `-2.4` tested the operation `.19` named as three collections' member bound
  and found it has **no subject, has never removed a member, and fails the archive class's
  own precondition** ⇒ `0068`. Outcome **(a) rejected for all three**; the replacement's
  landing condition **diverges three ways**, so the leaf split into `-2.4a` (decisions,
  clean today), `-2.4b` (knowledge, **blocked** on `-2.5`) and `-2.4c` (evidence, a
  query-contract front door). `-2.25` registered from measured residue. Frontier moves to
  `-2.4a`.
- `2026-08-14`: `-2.24` repaired `-2.3`'s own instrument — `--replay` now reports the
  population a rate is over, and refuses to read a zero-exposure window as a clean one. The
  class is **248 of 314 at-risk rewrites (79.0 %)**. `0067` amended additively. The `-2.12`
  promotion question is **answered: no**, on a 148-revision measurement. Frontier stays `-2.4`.
- `2026-08-14`: Open question added — whether `-2.12` should be promoted, on a measurement
  taken after `-2.3`: `MEMORY.md` has spent six consecutive commits inside the last 2 % of
  its byte cap, now at **63 B**. Registered as an argument to be had, not acted on.
- `2026-08-14`: `-2.3` gated the `- Last updated:` growth rule ⇒ `0067` — a **fourth**
  assertion inside `MEMORY-ARCH`, no twelfth doctrine, and the per-part change harness
  `UNGATED-PRACTICE-AUDIT.10` attaches to. Premise corrected in three particulars; the
  comparison basis turned out to be the ruling. Frontier moves to `-2.4`.
- `2026-08-14`: `-2.2` settled the per-part target ⇒ `0066` — outcome (b), with (a) tested
  and found unable to reach the floored class at any value the method can mint. Target
  `22,528 → 23,552 B` on the mandatory multiplicand re-measure; baseline unchanged. `-2.22`
  and `-2.23` registered from measured residue. Frontier moves to `-2.3`.
- `2026-08-13`: `-2.3`'s scope bound by `0065` — one host with `UNGATED-PRACTICE-AUDIT.10`, separate leaves, `-2.3` first. Open question closed.
- `2026-08-13`: `.1` executed the atomic rollover — predecessor `sealed` at 585,505 B of
  585,728 B, both continuation links written, 20 leaves adopted, index rows swapped,
  `docs/TASK_TREE_INDEX.md` regenerated. Frontier moves to `-2.2`.
- `2026-08-13`: Created as the successor of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`, ahead of
  the rollover that seals it, under
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md). No byte of
  the predecessor was written.
