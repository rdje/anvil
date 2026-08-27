# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5: the containment adoption, continued past a fourth part — and this time the trigger that fired was the READ PATH, on the rule the predecessor's own last leaf wrote

## Metadata

- Tree ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5`
- Status: `active`
- Roadmap lane: Workflow / doctrine adoption — live-document containment
- Created: `2026-08-26`
- Last updated: `2026-08-27`
- Owner: repo-local workflow — opened under
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) and
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md), which settle the
  trigger and what a rollover does with open work, and executed against the SECOND trigger those
  records do not carry —
  [`0102`](../decisions/0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md).
  **This is the fifth execution of a settled operation, so it mints no rule and opens no decision
  record.**
- Continues: [`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`](LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md) — sealed `2026-08-26` by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`. That file stays a **live**
  member of `docs/tasks/` and the authority for everything it records: its node records, its
  Verification and Commit logs, and the frozen `## Current Frontier` its **62** open leaves were
  adopted from. Read it for any `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.*` id — this tree continues the work, it does not restate
  or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

**THE FIRST ROLLOVER IN THIS CHAIN THAT THE CONTAINMENT CEILING DID NOT ASK FOR.** The four before
it fired at 97–100 % of the frozen 585,728 B per-part ceiling. This one fires at **79 %** of it,
with **6.3** ordinary updates of containment headroom still free, because `-4.64` ruled that a
second bound binds the same part: the observed **262,144 B** single-read refusal, over the members
`SESSION_BOOTSTRAP.md` Tier 2 sends a session to open **in full**. `-4`'s own `--history` leg
measured that the containment trigger read `ok` at **6 of 6** historical crossings of that bound,
and that the four parts sealed under it had each absorbed 21–30 further commits and ~300 KB while
already unopenable in one call. The price is stated in the same breath and is `0102`'s own honest
limit: this trigger mints a part **1.86×** more often.

## Goal

Continue the live-document size-containment adoption in a part a session can still open in one
read, and carry the adoption's unfinished mandate — the per-part debts, the unrouted surfaces, the
controls that have never been proved to fire, and the two collections `-4` created — to completion
under ids this tree can write against.

## Non-Goals

- Restating, summarizing or re-deriving anything the predecessor recorded. Its node records, its
  Verification Log and its Commit Log stay authoritative and stay resolvable, there and in
  [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be the shadow
  [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by deletion
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md),
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(b)).
- Re-deciding the rollover rule, or the read-path trigger `-4.64` added to it. `0062` set the
  containment trigger, `0064` settled adoption, `0102` settled the second trigger and its ordering;
  this tree executes them.
- Repairing anything inside the sealed predecessor. It is immutable — `docs/TASK_TREE.md`'s
  *Status Vocabulary* defines `sealed` as closed to new writes, and
  `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` puts *a mutable sealed/frozen unit* on its own minimum fail
  list.
- Changing any node status in the predecessor. `0062` §(c): a rollover touches **no** node status,
  so every adopted leaf still reads `pending` there as a frozen boundary fact (`0064` §(d)).

## Acceptance Criteria

- The predecessor is `sealed`, links to this tree in both directions, and its resulting size is at
  or below the frozen 585,728 B ceiling — no breach, declared or otherwise.
- Every one of the predecessor's **62** open leaves is adopted under an id of this tree; the
  mapping is complete and 1:1 in the direction it claims, and the predecessor's own frontier ORDER
  survives the move rather than being re-chosen.
- `python3 scripts/task_part_pressure_probe.py` reports **0** parts read-path rollover-required.
- `scripts/check_doctrines.sh` passes on all 12 registered doctrines, and `ENUMERATION-PARITY`
  holds all three index pairs exact in both directions — including pair 8's `Continuation` cell,
  which fails a link written in only one direction.
- The adoption's own remaining mandate is carried to completion under this tree's ids, to the
  standard the four predecessors set: measurement before rule, control before claim, honest limit
  stated rather than discovered.

## Task Tree

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`
  Status: `done`
  Goal: `Perform the fifth seal_and_continue: seal LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4 at the read-path trigger `-4.64` declared, and adopt its 62 open leaves under this tree's ids.`
  Acceptance: `NATIVE TO THIS TREE, AND IT CONTINUES LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.76 -- the leaf the predecessor registered as the remediation owner of the state -4.64 declared. THE SEALING LEAF LIVES IN THE SUCCESSOR, which is 0064 (c)'s asymmetry and the two landed precedents: -2.1 sealed the first part and -4.1 sealed the third, each a node of the file that continues rather than of the file that closes. The cost is O(1) in the sealed part -- rollover_minimal_cost_probe.py costed the mandatory write at 59 B against 124,624 B of headroom, FITS -- and O(n) here. IT MAY NOT: change a node status in the predecessor (0062 (c)); copy a predecessor node record's Goal or Acceptance (0064 (b), 0033); or re-choose the frontier order, which is carried across rather than re-derived. VERIFY AT THE RESULT: 62 adopted leaves, 1:1; both link directions in Metadata and in the index Continuation cell; task_part_pressure_probe.py reporting 0 read-path rollover-required; frontier_integrity.py and index_frontier_agreement.py 0 findings; check_enumeration_parity.sh exact on every pair; check_doctrines.sh all 12 PASS.`
  Verification: `DONE 2026-08-26 — THE FIFTH seal_and_continue, AND THE FIRST IN THIS CHAIN THE CONTAINMENT CEILING DID NOT ASK FOR. THE PREMISE WAS COSTED BEFORE A BYTE MOVED: python3 scripts/rollover_minimal_cost_probe.py --part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4 read the mandatory write at 59 B (status `active`->`sealed` is +0 B, both six characters; `- Successor:` is +59 B) against 124,624 B of headroom -- FITS, and 29.4x under the one landed precedent's 1,735 B, which 0064 (a) established was narrative rather than a floor. THE SEAL FIRED ON THE READ PATH, NOT THE CEILING: -4 sealed at 463,151 B = 79.1 percent of the frozen 585,728 B ceiling with 6.3 ordinary updates still free, where the four before it fired at 97-100 percent. That is 0102's trigger doing exactly what it was ruled to do. THE ADOPTION WAS DERIVED, NOT RETYPED, which is the half most able to go wrong at 62 records: the mapping was generated from -4's OWN frontier table and node map through frontier_integrity.parse_text and index_frontier_agreement.order_key -- the modules that own those extractors -- so the order is the predecessor's carried across 1:1 rather than a fresh judgement, and no Goal or Acceptance was copied (0064 (b), 0033): each adopted node POINTS at its predecessor id. MEASURED 62 open leaves, 62 adopted, 0 left in the predecessor's frontier unaccounted for and 0 open leaves outside it. NO NODE STATUS CHANGED in the predecessor (0062 (c)); every adopted leaf still reads its own status there as a frozen boundary fact (0064 (d)). THE EFFECT, RE-DERIVED AT THE RESULTING TREE: read-path rollover-required 1 -> 0, which is the state -4.64 declared being discharged; warning stays 1 (SEMANTIC-INTROSPECTION-EXPANSION, 431,714 B, no eligible leaf), owned by -5.2; members 95 -> 96; live window 20; parts over the reference but outside the subject 4 -> 5, as -4 joins them. THE GATE WENT RED ON THE ACT AND THAT IS -4.41's CLASS ARRIVING ON SCHEDULE: check_live_doc_containment.py FAILED the commit with `remediation owner ... lives in the sealed tree ... a leaf cannot be completed without writing its Verification into the file that owns it`. Sealing makes owned work unownable WITHOUT CHANGING A SINGLE STATUS, which is exactly what -4.41 registered and what this leg was built to catch. 55 registry fields carry an open -4.* id; they split cleanly by SHAPE, and only one half is an ownership claim: 32 are WHOLE-VALUE bare ids under `remediation_owner` / `owner` and were repointed through the adoption map (a locator repair, 0056 (a)), and the rest are PROSE that records where a leaf was registered -- narrative whose ids stay resolvable in the sealed file (0058) and which a blind rewrite would turn into a claim change. The gate defined the required set: it went green on the 32 and asks for nothing further. The count lands one under -4.41's own 33, on the same class. TWO INSTRUMENT REPAIRS THE ACT ITSELF EXPOSED, both hardcodes this commit's own effect falsified: the READ PATH leg printed `The four sealed parts`, a literal that went wrong the moment a fifth was sealed -- now derived and printing 5; and the registry's subject_source carried a sentence of reasoning that the probe quotes verbatim, so the report said it twice -- the field now carries the SOURCE alone and the reasoning moved to subject_source_note. CHECKS, ALL GREEN ON THE RESULTING TREE: python3 scripts/task_part_pressure_probe.py exit 0; --history exit 0 with the crossing row for -4 unchanged; python3 scripts/rollover_minimal_cost_probe.py --self-test; python3 scripts/frontier_integrity.py 0 violations over 96 trees; python3 scripts/index_frontier_agreement.py 0 drifts; bash scripts/check_enumeration_parity.sh exact on every pair including pair 8's Continuation cell, which fails a link written in only one direction; python3 scripts/live_doc_inventory.py --census exit 0; python3 scripts/check_live_doc_containment.py exit 0; bash scripts/check_doctrines.sh all 12 PASS.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1 — the fifth seal, and the first the ceiling did not ask for`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2`
  Status: `done`
  Goal: `Discharge the read-path rollover 0102 declared: perform the fifth seal_and_continue on this tree, and rule on the ONE warning beside it -- SEMANTIC-INTROSPECTION-EXPANSION, over the refusal with no eligible leaf.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.76 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `DONE 2026-08-26 -- THE RULING, AND IT IS THE ONE THAT LEAVES THE PART ALONE. BASIS ab992dc, named per CLAIM_VERIFICATION.md section 4, and UNLIKE 0102's THIS LEAF'S SUBJECT IS A PART IT DOES NOT TOUCH -- SEMANTIC-INTROSPECTION-EXPANSION has taken 0 commits since 5dfb344, so 431,714 B is stable rather than observer-coupled. THE PREMISE WAS RE-CONFIRMED FIRST, and one half of it was FALSIFIED, which is why the argument changed shape: python3 scripts/task_part_pressure_probe.py still reads read-path rollover-required 0 / warning 1, SEMANTIC-INTROSPECTION-EXPANSION at 1.65x the imported 262,144 B reference with no eligible leaf -- but -4.76's premise sentence `its frontier text already names its own candidates` does NOT survive contact with -2.32, whose acceptance places that tree OUT of the capability-lane registration scope by name and with a reason (`open-ended breadth`, names no candidate, the Splitting Rules forbid a vague node). So no scheduled act will open its frontier, and the urgency argument that reading invited is not available. THE RULING IS ARGUED FROM THE REPOSITORY'S OWN FIRST EXECUTION RATHER THAN FROM ANALOGY: at b15d24253^ the tree the FIRST seal closed measured 571,398 B = 2.18x the same reference with index_frontier_agreement.next_open returning None -- it was in THIS EXACT TIER when it was sealed -- and what authorized that seal was the CONTAINMENT trigger at 0.9 transactions (0062 (f)). Run the same pair on today's subject and the second number inverts: containment reads ok, 9.0 transactions free. Neither trigger says required, and 0062 (a) is the rule for precisely that state -- measured there at 1 of 9 boundaries, and live here at 8 of 20 live-window parts with no eligible leaf of which exactly 1 is over the reference, the next largest being DOWNSTREAM-ADAPTER-EXPANSION at 64,714 B = 0.25x, a 6.7x gap. NON-LICENSE (1) IS NOT WHAT FORBIDS IT AND THE RECORD SAYS SO PRECISELY: that clause is about relieving ANOTHER surface, and this trigger reads on this part under this collection's own block. What forbids the seal is the sentence the non-license was derived FROM. THE TIER'S STATE MACHINE IS THE DURABLE PART: one inbound edge (a frontier-emptying commit on a part already over the reference -- SEMANTIC-INTROSPECTION-EXPANSION at 5dfb344, 431,714 B, the commit that closed .16) and two outbound (a leaf registration -> ROLLOVER, a seal -> outside the subject). There is no grow-into-breach edge, so a warning part is DORMANT BY CONSTRUCTION -- 0 commits, 0 bytes in eleven days -- and a countdown has nothing to count. Hence a PRECONDITION on the guarded edge, and its violation is ALREADY the rollover_required verdict, so this leaf names an existing leg rather than claiming a new one. DEBT IS REFUSED AS VOCABULARY, not left unused: no baseline can be pinned against an imported environment fact 0102 (f) makes a hard failure to write a number for, and seal_and_continue discharges this bound by SUBJECT EXIT rather than by bytes. OUTSIDE-THE-SUBJECT IS REFUSED because it empties the only tier a part can occupy without the mandatory read being un-performable already. MECHANIZED RATHER THAN LEFT AS PROSE: docs/live-doc-registry.json gains read_path.warning_precondition, task_part_pressure_probe.py gains a FIFTH FLOOR refusing to report the tier without it, and the block prints only when the tier has a member -- a declaration printed unconditionally is a banner. CHECKS: python3 scripts/control_task_part_pressure_probe.py 42 rows 0 failed, V12 (whitespace value -> floor FIRES; a key present and empty is the near miss for a floor that tested presence alone) and V13 (the SILENT half -- absent at --read-limit 999999999 with warning 0, present at --read-limit 1 with warning 8); python3 scripts/rollover_minimal_cost_probe.py --part SEMANTIC-INTROSPECTION-EXPANSION (50 B against 154,014 B, FITS, 3 of 73 nodes open -- 0 leaves, 3 containers, so the deferral's price is one future adoption and it is stated rather than waved past); python3 scripts/task_part_pressure_probe.py at exit 0 with the PRECONDITION block rendered beneath the tier; python3 scripts/frontier_integrity.py; python3 scripts/index_frontier_agreement.py; python3 scripts/live_doc_inventory.py --census; python3 scripts/check_live_doc_containment.py; bash scripts/check_doctrines.sh all 12 PASS. THE EFFECT IS DELIBERATELY NIL ON THE MEASUREMENT: warning stays 1, the part stays active in the live window at 1.65x, and no byte of it moved. That is the ruling's content, not its shortfall.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2 — a warning is the possible side, so it names the act it constrains`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.3`
  Status: `deferred`
  Goal: `The Tier-1 read budget is reported by `--census` and gated by nothing -- decide whether a bound measured at 143.6 percent of itself should fail a commit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.66 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.4`
  Status: `deferred`
  Goal: `docs/coverage-baseline.md — past rollover on LINES, the cause being chronology inside a bounded_snapshot.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.5 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.5`
  Status: `deferred`
  Goal: `Three maintained_reference surfaces have no route from README.md at all — the class's bounded-navigation clause failing.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.6 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.6`
  Status: `deferred`
  Goal: `The work-unit-id gate this class's authority rests on admits an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.7 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.7`
  Status: `deferred`
  Goal: `docs/decisions/ — 54 of 57 records over the contract-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.8 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.8`
  Status: `deferred`
  Goal: `docs/knowledge/ — 62 of 91 fact cards over the template-derived per-part target.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.9 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.9`
  Status: `deferred`
  Goal: `docs/evidence/ — past its per-part target on the maximum-content-line axis.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.10 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.10`
  Status: `deferred`
  Goal: `A fact card's reverify: leg asserts a quantity the instrument is designed to let move, so it goes false on the next ordinary commit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.11 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.11`
  Status: `deferred`
  Goal: `The per-part target has one measured factor, and it drifts the target UPWARD as the collection grows — outcome (c) arriving through a factor.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.12 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.12`
  Status: `deferred`
  Goal: `A control row that asserts a DEFECT expires when the defect is repaired — census the suite for rows that cannot survive their own leaf succeeding.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.13 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.13`
  Status: `deferred`
  Goal: `Census docs/tasks/ for a task file carrying a DUPLICATE required-section heading, and decide whether anything watches it — the half of -2.31 that survives the seal.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.14 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.14`
  Status: `deferred`
  Goal: `Register the genuinely-next leaf in the capability lanes whose own no-frontier text already NAMES its candidates — deliverable (3) of -2.30, one probe-and-pick PER LANE and not one act.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.15 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.15`
  Status: `deferred`
  Goal: `The Knowledge Map trie splits a node whose ROWS exceed the bound and has no branch for an INDEX node that is too WIDE — decide whether to paginate one, and on what.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.16 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.16`
  Status: `deferred`
  Goal: `Mechanize the two adjectives of maintained_reference's "bounded complete mandatory index" that nothing asserts — the index's own SIZE, and a naming predicate that passes on an ordinary filename.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.17 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.17`
  Status: `deferred`
  Goal: `A quantity whose referent is a RESOLVABLE repository object — a commit distance, a leaf id, a file — is checkable where a duration is not; classify that class and decide whether it gates.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.18 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.18`
  Status: `deferred`
  Goal: `TOOLBOX section 6 makes exit 1 a BREACH and anything else THE CHECK IS BROKEN, but the floor-exit-code convention is not uniform across the instrument set — so a tripped floor can be indistinguishable from a finding, and sweep_controls.py reads it as one.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.19 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.19`
  Status: `deferred`
  Goal: `The [[id]] cross-link population: repair the one truncated target, rule what a CROSS-DOMAIN [[TREE-ID]] reference is, and decide whether id resolution is gated at all.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.20 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.20`
  Status: `deferred`
  Goal: `index_depth is a MINIMUM over routes, and a question-keyed index does not let the reader pick a route — rule what the class should measure, and repair it or state why not.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.21 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.21`
  Status: `deferred`
  Goal: `DOCTRINE_ENFORCEMENT.md section 10 quotes a token read ceiling that was refined two months ago in the two documents that own it — census the class of superseded-measurement quotes and decide what, if anything, holds it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.22 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.22`
  Status: `deferred`
  Goal: `Bring the one registry record over the derived per-record limit inside it — docs/live-doc-registry.json's task-trees record, 35,349 B against 32,768 B — without moving the limit.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.23 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.23`
  Status: `deferred`
  Goal: `This adoption has now consumed two full 585,728 B parts in nine days; measure whether that is the collection's normal cost or this lane's, and decide whether anything should be done about it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.24 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.24`
  Status: `deferred`
  Goal: `ROADMAP.md's seven non-phase sections are 67,878 B, two owner-directed lane registers alone 52,689 B — and after -3.11b they are the MAJORITY of the file. Classify them and rule what bounds them.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.25 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.25`
  Status: `deferred`
  Goal: `After 0082's shed, EIGHT of ROADMAP.md's eleven closed phases hold nothing but the KEPT class and still exceed the 2,048 B per-part target — decide whether that target is reachable for a compliant closed phase, or is 0066's class on this surface.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.26 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.26`
  Status: `deferred`
  Goal: `scripts/check_doctrines.sh proves a registered check EXISTS, is EXECUTABLE and carries a SHEBANG, and nothing anywhere proves it is the check its id names — decide whether that binding is mechanizable, and if it is not, say so with the measurement.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.27 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.27`
  Status: `deferred`
  Goal: `KNOWLEDGE_MAP.md's per-fact debt survives on LINES alone, against a target that is the p90 of the population it governs — and its ceiling is derived from a frozen basis 5.3x the live worst fact. Rule what that axis should be, and lower the ceiling if the ruling permits.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.28 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.28`
  Status: `deferred`
  Goal: `The content-kind → canonical-home mapping exists in two hand-maintained places — README.md's `Where content goes` table and the routing hint scripts/check_readme_growth.sh emits on failure — and nothing checks them against each other. Rule which is authoritative and what happens to the other.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.29 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.29`
  Status: `deferred`
  Goal: `docs/knowledge/ and ROADMAP.md each declare an allowance that EQUALS their surface's live collection p90 — the dimensional error 0085 ruled, hidden behind the by-constr tautology guard. Repair both, audit the two that match neither, and register the structural check once nothing fails it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.30 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.30`
  Status: `deferred`
  Goal: `Owns the readme transition-debt record after -3.44 closed. 0084 fixed what discharges it — compliance_state() reading `ok` — so this leaf either takes README.md below its warning milestone or declares that milestone unreachable for a compliant landing page.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.31 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.31`
  Status: `deferred`
  Goal: `0086 (b) derived docs/TASK_TREE.md's structural term BLIND — 7 mandated lines against a declared 2 — and 0086 (c) ruled that applying it is a reviewed act rather than the discovering leaf's. This is that act: declare fixed_lines on every record whose derivation hides a structural term in prose, and report whatever state results.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.32 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.32`
  Status: `deferred`
  Goal: `Honouring the per-shard bound split one node into 64 children averaging ~350 B and took the shard set 234 -> 301 at a median of 441 B. Decide whether a one-shot split into every distinct next token is the right shape for a reader, or whether the trie needs a grouping rule.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.33 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.33`
  Status: `deferred`
  Goal: `0088 rules that a transaction quantum frozen from a below-floor sample is re-derived once the sample crosses the estimator's floor, and names sample_growth_commits as the field the trigger reads. Backfill that field onto the nine measured records that lack it and land the assertion -- after deciding whether it and -3.60 are one leg or two.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.34 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.34`
  Status: `deferred`
  Goal: `An invisible Unicode character can enter a tracked file — including a Tier-1 mandatory read — through an ordinary bulk prose edit, and not one of the twelve registered doctrines reads for one. Census the class, then rule gate, instrument, or declined.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.35 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.35`
  Status: `deferred`
  Goal: `0084 (a) states a two-commit re-pin shape as a RULE; landed practice has now diverged from it twice, at -3.8b and at -3.55, on two different grounds and with no record narrowing it. Rule which shape binds, and where the answer is written.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.36 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.36`
  Status: `deferred`
  Goal: `Leg D executes the modes check_live_doc_containment.py's class-subtraction table routes to, and NOTHING asserts that its DELEGATED_MODES tuple matches that table. A row could be added to the prose and never reach the leg, which is the same shape -3.60 just closed one level up.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.37 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.37`
  Status: `deferred`
  Goal: `0089 installs the test `for every rule a check routes away, ask WHAT RUNS THE OWNER`. Applied to scripts/sweep_controls.py -- the only thing that observes a control landing RED -- the answer is nothing. Decide whether a deterministic subset can be gated, or record the refusal with its measurement.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.38 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.38`
  Status: `deferred`
  Goal: `scripts/gen_task_index.py writes every index entry with the shard directory prefixed, which is correct only from the ROOT. The moment its node-id trie nests, an intermediate shard's child links will point at a directory below itself and resolve nowhere. Fix it, and decide whether anything watches emitted links at all.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.39 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.39`
  Status: `deferred`
  Goal: `Execute -3.4a's ruling on DEVELOPMENT_NOTES.md and either discharge the five unmet containment requirements the registry declares -- current_window, seal_boundary, immutable_segments, index, archive_transition -- or re-own each one that survives, with a reason.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.40 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.40`
  Status: `deferred`
  Goal: ``--partitions` SHAPE-CHECKS a debt-sized per-part ceiling where `--operations` RE-DERIVES one from the same frozen basis; re-derived, 3 of the 4 `--partitions` records differ on the LINES axis and one of the three is LOOSER than its own rule allows.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.58 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.41`
  Status: `deferred`
  Goal: `docs/TASK_TREE.md is at rollover on both its line and byte axes and its remediation was owned by a container that can never act. Own the next reduction, proved as a duplicate before a byte moves.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.42 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.42`
  Status: `deferred`
  Goal: `A per-part measure that masks fences is not a bound on a surface that is mostly inside one -- and _parts measures a COLLECTION's part raw while measuring a SINGLETON's masked. One function, two units, declared nowhere.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.44 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.43`
  Status: `deferred`
  Goal: `A floor whose subject is a HARDCODED LITERAL cannot be reached at rung R1, so DOCTRINE_ENFORCEMENT.md section 9's delete-the-subject test is unrunnable against it without editing a tracked file. Measure the population across the check-script set before proposing anything.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.45 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.44`
  Status: `deferred`
  Goal: `part_depth_probe.py's FENCE line names the RAW-worst section and then prints the MASKED-worst section's bytes beside it, so it attributes one part's measured size to another -- 2 of the 2 rows that print the clause, and one of them is quoted into 0093's reverify field where it contradicts that record's own body.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.48 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.45`
  Status: `deferred`
  Goal: `0093 (d) explains the nested selector's coverage rise as k heading lines instead of one. That half is exactly neutral by the code's own arithmetic -- the rise is the parent name repeated into every child part's name, derived and exact on 119 of 119 sections. Correct every landed site additively.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.49 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.46`
  Status: `deferred`
  Goal: `TOOLBOX.md's instrument catalogue is a hand-kept mirror of a derivable set: 2 of 19 tracked scripts/control_* files have no row, no doctrine owns the pair, and 0033's three-part shadow test passes on all three counts. Census the class, then rule.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.50 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.47`
  Status: `deferred`
  Goal: `The lifecycle-to-limits.kind pairing is 1:1 across all 42 records and is asserted nowhere: a bounded_snapshot record wearing authority_governed passes four declaration modes and is caught only, and incidentally, by the departure guard -4.3b2 widened. Own it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.51 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.48`
  Status: `deferred`
  Goal: `Repair row G of scripts/control_debt_declarations.sh, whose carrier -4.3c deleted, and decide whether a control nobody re-runs can be left to go stale a fourth time.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.54 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.49`
  Status: `deferred`
  Goal: `The Status Vocabulary says `Use only these statuses` and 10 node records repo-wide carry three values it does not define -- `closed` (7, every one a tree root, and named terminal two sections earlier), `split` (2) and `withdrawn` (1). Nothing gates the vocabulary.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.53 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.50`
  Status: `deferred`
  Goal: `Thirteen node field values across eleven task files open a code span and never close it, so a rendered task file shows the rest of the field as code. Measure the class properly, then rule what may be done about records that are immutable.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.55 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.51`
  Status: `deferred`
  Goal: `The per-part LINE debt the two zero-sample records pin: 5 of 11 sections of LIVE_DOCUMENT_SIZE_CONTAINMENT.md and 5 of 12 of docs/TASK_TREE_README.md exceed the 26-line class target, and one of the two has an unusual repair space.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.56 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.52`
  Status: `deferred`
  Goal: `A delegated mode that FALLS OVER is reported by the gate as a repository breach: live_doc_inventory.py's six modes exit 1 on an unhandled exception, and leg D of LIVE-DOC-CONTAINMENT adopts a mode's exit code verbatim while reserving 2 for a fault.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.57 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.53`
  Status: `deferred`
  Goal: `The seven singletons minted at `-4.3b3c2` carry a per-part debt against a 2,048 B target that no admissible derivation may reach for an authored singleton -- 32 of 79 parts over on bytes, 34 on lines, worst parts 5,911 to 134,279 B. Rule the TARGET, which is `0066`'s shape at class scale.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.59 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.54`
  Status: `deferred`
  Goal: `A correction that landed in two carriers and not in the third: `-4.3b3b`'s owner re-run repaired its `smallest ordinary quantum` claim in the registry and the task file, and left it standing in `live_doc_inventory.py`'s own comment for the clause the claim was about.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.60 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.55`
  Status: `deferred`
  Goal: `The author-overflow extractor's three parse-level false-positive shapes: 5 of the 6 uncontained destinations it emits from registered checks are not routes at all.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.61 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.56`
  Status: `deferred`
  Goal: `Discharge or re-target `docs/toolbox/`'s own per-part debt: 7 of 82 member records are over the 4,096 B contract-derived target and 4 over 58 lines, worst 12,295 B / 147 lines.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.67 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.57`
  Status: `deferred`
  Goal: `A markdown link whose target resolves OUTSIDE the repository is caught by nothing outside `book/src`. Measure the class, then decide whether it takes a gate or a ruling.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.68 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.58`
  Status: `deferred`
  Goal: `Close or re-own the surviving PER-FILE half of `-4.62`'s read-path finding: `TOOLBOX.md` is 78,225 B against an estimated 60,609 B truncation ceiling, so a mandatory-in-full read still cannot be taken in one call.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.69 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.59`
  Status: `deferred`
  Goal: ``DOCTRINE_ENFORCEMENT.md` section 10's ENUMERATION-PARITY cell enumerates 9 of the 11 declared pairs: the `DEVELOPMENT_NOTES_INDEX.md` pair has never appeared there. Decide whether the cell enumerates or points.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.70 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.60`
  Status: `deferred`
  Goal: `Discharge or re-target `docs/doctrines/`'s own per-part debt: 8 of 12 doctrine records are over the 2,048 B contract-derived target and 7 over 32 lines, worst 22,446 B / 258 lines.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.72 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.61`
  Status: `deferred`
  Goal: ``part_depth_probe.ROW_MEMBER_RE` reads a member path only from a row's FIRST cell, so `DOCTRINE_ENFORCEMENT.md` section 10 -- the highest-share collection part in the class at 98.4 percent -- reports as prose. Re-measure the class with the path read wherever the row puts it.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.73 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.62`
  Status: `deferred`
  Goal: `The portable body of `DOCTRINE_ENFORCEMENT.md` now describes a `docs/doctrines/` directory an adopting project will not have. Decide what an adopter strips, and where that instruction lives.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.74 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.63`
  Status: `deferred`
  Goal: ``scripts/collection_bound_operation_probe.py` FLOORS on `USER_GUIDE.md`: its selector takes every record whose `file_count.status` is `unmet` OR `inapplicable`, which is now **16** records where its hand-kept `RETIREMENT` table describes **4**. Re-derive the selector or the table.`
  Acceptance: `ADOPTED FROM LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.75 AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1`, which is a transfer of OWNERSHIP and not a re-validation. Its acceptance -- the traps, the forbidden repairs and the named verification -- is that node's, in the sealed predecessor, and is POINTED AT rather than copied (0033, 0064 (b)); the one-line goal above is a compression for reading a frontier, never the authority. WHOEVER PICKS THIS RE-CONFIRMS THE PREMISE FIRST: every predecessor leaf that ran its own acceptance's first measurement step falsified something.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.64`
  Status: `deferred`
  Goal: `Every debt block declares an ordered_frontier_position and NOT ONE of the 24 agrees with the live frontier -- a stored derivable that four seals have carried and nothing compares.`
  Acceptance: `NATIVE TO THIS TREE, REGISTERED AT `-5.2` FROM ITS OWN SIDE EFFECT, and it appends at order `62` rather than taking a vacant slot: nothing downstream is wrong, because nothing READS the field. MEASURED 2026-08-26 at basis ab992dc, re-runnable by walking docs/live-doc-registry.json for `ordered_frontier_position` and joining each block's `remediation_owner` against this file's `## Current Frontier` order column: 24 declarations, 14 distinct (owner, position) pairs, 0 AGREE, and the deltas run -11 to +37 -- so this is not an off-by-one from `-5.2`'s closure renumber, which moved every order by exactly one. THE CAUSE IS THE ROLLOVER, AND IT IS THE HALF `-5.1` DID NOT CARRY: that leaf repointed 32 whole-value `remediation_owner` / `owner` ids through the adoption map and left the POSITION beside each one pointing at a predecessor's ordering; the same omission is visible across earlier seals, since several declared values match no order this tree or `-4` ever had. 0033's THREE-PART SHADOW TEST PASSES ON ALL THREE COUNTS -- derivable (the order is in the owning tree's own frontier table), growth-coupled (it moves on every closure and every re-order) and silent (live_doc_inventory.DEBT_REQUIRED_COMMON asserts PRESENCE only, and control_debt_declarations.sh row J uses the field as a text anchor, never as a subject). SO THE CANDIDATE REPAIR IS `.20`'s AND IT MUST BEAT ITS OWN PRECEDENT: delete the field from all 24 blocks and let the mode read the frontier -- but `.20` also established that a stored number can be GATING SOMETHING BY ACCIDENT, so ask first what the presence assertion catches that a derivation would not, and say so before removing it. IT MAY NOT: re-pin the 24 numbers to today's orders, which buys a different coincidence and is the repair `.20` refused by name; widen `DEBT_REQUIRED_COMMON` into a value check without deciding the delete question first, since a checked copy is still a copy; or edit a landed Verification anywhere. [CORRECTED 2026-08-26 AT `-5.64`, ADDITIVELY AND WITH NO LANDED BYTE REWRITTEN (0056), ON AN OWNER CHALLENGE AND BEFORE ANY REPAIR RAN. TWO CLAIMS ABOVE ARE WRONG AND THE FINDING SURVIVES BOTH, LARGER. (1) `Every debt block` IS 24 OF 25: the block that declares NO `ordered_frontier_position` is `control_plane.tighter_limit.record_bytes.transition_debt` -- which is, and this is worth noticing, the very record whose debt `-5.2` disclosed itself against. (2) `THE CAUSE IS THE ROLLOVER` IS FALSIFIED BY THE LONGITUDINAL RUN THE ORIGINAL NEVER MADE. Censused at `8b83543`, the commit immediately BEFORE the fifth seal: 24 declarations, all 24 resolvable in `-4`'s own frontier, **11 AGREE and 13 DISAGREE**. So the seal moved agreement 11 -> 0; it did not originate the drift, and 13 were already wrong from ORDINARY FRONTIER MOVEMENT INSIDE ONE TREE -- a leaf closing and renumbering the rows below it, which every slice does. The clause `several declared values match no order this tree or -4 ever had` is likewise false: every one resolved to a real `-4` row. THE CORRECTED CAUSE IS GENERAL AND IS THE REASON THIS LEAF IS WORTH MORE THAN IT LOOKED: the field goes stale on ANY frontier movement -- closure, re-order, rollover alike -- and nothing re-derives it; a rollover is merely the largest single displacement. WHAT SURVIVES UNCHANGED, RE-DERIVED AT BOTH REVISIONS: 0 of 24 agree at `eea5316` AND at `ab992dc`, deltas -10..38 before this tree's renumber and -11..37 after, so the mismatch is not an off-by-one from a closure. AND THE SILENT LEG IS NOW WHOLE-TREE RATHER THAN scripts/-ONLY: `git grep` over every tracked file returns exactly two mechanical readers -- the presence list and the row-J text anchor -- the rest being prose. THE PRODUCER IS NOW TRACKED, which is the half `-5.2` left in scratch: `python3 scripts/ordered_frontier_position_census.py HEAD:LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5 8b83543:LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4` reproduces both rows and FLOORS on an empty walk, so the correction above is a command rather than a sentence. CONSEQUENCE FOR THE REPAIR: a fix that only re-derives at rollover time would have discharged 11 of 24 and left 13, so the assertion has to be continuous.] VERIFY AT THE RESULT: the census re-run reporting 0 declarations that can go stale (however achieved), a negative control proving the new assertion FIRES on a fabricated mismatch and stays SILENT on the real tree, python3 scripts/live_doc_inventory.py --debt and python3 scripts/check_live_doc_containment.py both still 0, and bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `pending`
  Commit: `pending`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65`
  Status: `done`
  Goal: `Execute the owner's cap directive: close this tree's frontier, defer every open leaf with one stated consequence, and give "strictly needed" a mechanical reopening condition.`
  Acceptance: `OWNER DIRECTIVE, 2026-08-26, VERBATIM: "Capt it. reopen it unless strictly needed." Recorded in layer C at 0104 per 0041, quoted rather than reworded (0041 non-license 1). THE DIRECTIVE ANSWERS A MEASUREMENT, NOT A MOOD: python3 scripts/lane_frontier_census.py read 79 workable leaves across 96 trees, of which the Workflow family held 71 (89.9 percent) and THIS TREE ALONE held 62 -- 78 percent of every available piece of work in the repository -- against Capability 2, Quality 1 and Usability 0. IT MAY NOT: retire a strategy (feedback_never_retire_strategies) -- `deferred` is explicitly non-terminal and every id stays resolvable (0058); delete or reword a node record (0033, 0038, 0064 (b)); or change a `done` node, which is proved rather than asserted -- the status pass is scoped and the diff must contain NOTHING but Status lines of open nodes. VERIFY AT THE RESULT: 62 nodes deferred with 0 non-Status lines touched; the lane census re-run showing this tree contributing 0 workable leaves; frontier_integrity.py and index_frontier_agreement.py 0 findings; check_live_doc_containment.py still 0 with every remediation owner still resolving; bash scripts/check_doctrines.sh all 12 PASS.`
  Verification: `DONE 2026-08-26 -- THE CAP, EXECUTED AGAINST A MEASUREMENT AND NOT A JUDGEMENT CALL. THE TRIAGE WAS RUN FIRST AND ITS ANSWER IS WHY THE CAP IS TOTAL RATHER THAN PARTIAL. The owner's own criterion was `keep only the leaves that guard something a gate actually runs`, so each open leaf's subject was resolved through its ADOPTED FROM chain (up to 5 hops, across all five parts of the chain) and matched against the 13 check paths and 12 ids READ FROM scripts/check_doctrines.sh rather than typed. Naive predicate: 44 of 64. THAT NUMBER IS WRONG AND THE REPAIR IS TOOLBOX section 11's: nearly every Acceptance ends `VERIFY ... check_doctrines.sh all 12 PASS`, which is the step EVERY slice runs, so the match was reading workflow boilerplate rather than the leaf. Cutting the verification tail gives 25 of 64 -- a 1.8x over-count, the same mention-is-not-an-invocation shape section 11 measured at 3.7x. KEEPING THOSE 25 WOULD NOT HAVE BEEN A CAP: 25 of a post-cap 40 workable leaves is 62 percent, still the largest tree in the repository by 8x, so the partial reading fails the directive on its own arithmetic. Hence all 62. THREE FLOORS WERE NEEDED TO GET A NUMBER AT ALL, and the first two runs were VACUOUS: frontier_integrity.parse_text carries Status and Children ONLY, so matching against its Goal/Acceptance returned a comfortable `0 of 62` twice -- TOOLBOX section 8's `a census reporting a comfortable zero because its extractor matched nothing`, hit twice in one sitting. The producer now floors on (1) fewer than 90 percent of nodes carrying prose, (2) a driver registry that does not yield 12 ids, and (3) no leaf resolving past hop 1. NO NODE RECORD WAS DELETED OR REWORDED AND NO `done` NODE WAS TOUCHED -- proved, not claimed: the status pass diff is 124 lines, 62 removals and 62 additions, and 0 of them are anything but a Status line of an open node. THE REOPENING CONDITION IS MECHANICAL RATHER THAN A JUDGEMENT: `strictly needed` = a REGISTERED doctrine check goes RED for a reason a deferred leaf owns. That is the gate deciding, not a census -- which is the whole finding this tree spent 62 leaves circling: 0 of 27 control modes execute at E3 or E4, so a census can always find more work and never has to justify it. CHECKS: python3 scripts/lane_frontier_census.py showing this tree at 0 workable; python3 scripts/frontier_integrity.py 0 violations; python3 scripts/index_frontier_agreement.py 0 drifts; python3 scripts/live_doc_inventory.py --debt and --authority 0; python3 scripts/check_live_doc_containment.py 0 with every remediation owner still resolving to a deferred-but-present leaf; bash scripts/check_doctrines.sh all 12 PASS.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65 — the cap, and a reopening condition a gate decides`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66`
  Status: `active`
  Goal: `THE FIRST LEAF REGISTERED UNDER THE CAP, AND THE REOPENING CONDITION IS THE REASON IT EXISTS. LIVE-DOC-CONTAINMENT went RED at E3 on 2026-08-27 and blocked a commit: USER_GUIDE.md's part Tool matrix sweeps hit 73,884 B against its 73,728 B INCLUSIVE per-part ceiling. Own the reduction of that part, because the next tool_matrix flag cannot be documented without breaching and documenting it is MANDATORY.`
  Acceptance: `REGISTERED UNDER 0104 SECTION (c), WHOSE TEST IS MECHANICAL AND WAS MET RATHER THAN ARGUED: a registered check that scripts/check_doctrines.sh runs at E3/E4 went RED, not a census finding. The block was cleared inside STRUCTURED-EMISSION-EXPANSION-2.1b.2 by rewriting that slice's own 1,900 B USER_GUIDE bullet to 1,190 B -- sibling-sized, which is the right length on its merits and NOT a fit to the cap, the evidence it dropped living in that leaf and in DEVELOPMENT_NOTES where a user reference should not carry it. SO THE RED IS DISCHARGED AND THE CAUSE IS NOT. MEASURED ON THE RESULTING TREE: the part is 73,174 B with 554 B of headroom against a MEASURED 1,292 B per-part transaction quantum -- 0.43 transactions, where 0062's rollover trigger is one. WHAT MAKES THIS A HARD BLOCK RATHER THAN A DEBT LINE: ENUMERATION-PARITY pair 6 holds USER_GUIDE.md's fenced tool-matrix-options list at EXACT parity with the Cli struct in src/bin/tool_matrix.rs, so a new gate flag REQUIRES a new bullet in exactly this part -- and the ten structured-emission surfaces each added one. The eleventh tool_matrix flag therefore cannot land: pair 6 fails without the bullet and LIVE-DOC-CONTAINMENT fails with it. That is a governance surface blocking CAPABILITY work, which is the opposite of what the cap was for. IT MAY NOT: raise the ceiling, which the doctrine's ratchet forbids and which is the self-authorizing move it exists to prevent; re-pin the debt baseline, forbidden while the ceiling is unchanged; or delete a landed byte of that section's prose (0033, 0038, 0056). CANDIDATE OPERATIONS, none pre-chosen and each to be measured before it is picked: split Tool matrix sweeps into more than one top-level section, which changes navigation.index_entries and must be re-declared; move the per-gate DESCRIPTIONS to a canonical home that already exists (the book, or docs/) and leave the fenced bullet list -- the part pair 6 actually requires -- behind; or route them the way 0100 routed the TOOLBOX catalogue, one bounded index row per gate with the account in a per-member record. THE FIRST QUESTION IS WHICH FIGURE THE OPERATION MOVES: 0061 records an additive split leaving the sealed file byte-identical, so write down that the pinned dimension is WORST-PART BYTES and check the candidate against it before naming an owner. VERIFY AT THE RESULT: the part back under its ceiling with at least one full 1,292 B transaction of headroom; python3 scripts/live_doc_inventory.py --debt and python3 scripts/check_live_doc_containment.py both 0; the fenced list still at exact parity (pair 6 green); and bash scripts/check_doctrines.sh all 12 PASS. [CORRECTED 2026-08-27 AT .1b.6, ADDITIVELY AND WITH NO LANDED BYTE REWRITTEN (0056), ON AN OWNER CHALLENGE AND BEFORE ANY REPAIR RAN. TWO FIGURES ABOVE ARE WRONG AND THE FINDING SURVIVES BOTH, ONE SMALLER AND ONE LARGER. (1) 554 B / 0.43 TRANSACTIONS IS NOW 513 B / 0.40. The reading was taken mid-session and the SAME SESSION then spent 41 B of it: .1b.3 and .1b.5 both edited this part, taking it 73,174 -> 73,215 B. That is exactly the fixpoint TOOLBOX.md section 10 states IN ADVANCE -- a size pin must be taken on the RESULTING tree, because the commits that write it are among the commits that change it -- and it was walked into anyway. The corrected figure is WORSE than the published one. (2) THE ELEVENTH tool_matrix FLAG CANNOT LAND IS TOO STRONG. Measured over the fenced list: 34 option bullets, of which 16 would fit in 513 B, so a short bullet lands comfortably. Restricted to the population an eleventh GATE actually joins: 17 gate bullets, 3 of which fit -- and those three are the terse pre-0030 phase gates at 115 / 190 / 263 B that carry no banked-evidence sentence. The 14 sweep and surface gates run 732 to 2,833 B, median 1,189, and EVERY emit-surface gate since the first is at least 1,084 B. So the honest claim is not that the flag cannot land: it is that the eleventh emit-surface gate cannot be documented to the standard its ten siblings set without breaching, overrunning the remaining headroom by roughly 2 to 3x, and that the part is already below 0062's one-transaction trigger. THE OPERATION THIS LEAF OWNS IS UNCHANGED and its urgency is unchanged; only the sentence describing the block was one notch stronger than the evidence -- the same shape .1b.1a recorded. RE-DERIVE THE BULLET BUDGET: extract the region between the enum:tool-matrix-options fence markers in USER_GUIDE.md, split it on lines matching a leading dash-space-backtick-double-dash, take the byte length of each, and keep those whose flag name ends in -gate; compare against the headroom python3 scripts/live_doc_inventory.py --state user-guide reports for the worst part. THIS DERIVATION HAS NO TRACKED PRODUCER, which is stated rather than left to be discovered: making it one is owed to whoever executes this leaf, since its own VERIFY step needs the same measurement.]`
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66b`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a`
  Status: `done`
  Goal: `Build the tracked producer the parent leaf says is OWED, and measure two things nothing in the repository reports: what the governed part is MADE OF, and how large a reduction of it is actually LANDABLE in one commit. The parent named three candidate operations and pre-chose none; this leaf measures the constraint that decides between them, so .66b picks from a reading rather than from a preference.`
  Acceptance: `THE PRODUCER IS scripts/tool_matrix_part_budget.py AND IT REUSES RATHER THAN RE-DERIVES. The part, its ceiling, its baseline and its allowance are read through live_doc_inventory per_part_state and the registry record; the landable window is probed by CALLING live_doc_inventory _debt_row at candidate cuts, never by re-implementing its inequality -- a second copy of the gate arithmetic is free to disagree with the gate, which is the whole failure feedback_full_factorization names. FOUR THINGS REPORTED: (1) SUBJECT -- the part measured, its inclusive ceiling, headroom in bytes and in transaction quanta; (2) WINDOW -- the minimum reduction that restores one full transaction of headroom and the maximum reduction landable before the stale-headroom leg fires, with the leg observed to FIRE one byte past the maximum so an unbounded window cannot be reported as a number; (3) BULLET BUDGET -- the fenced tool-matrix-options region split into option bullets, the -gate subset, and how many of each fit in the current and maximum headroom, which is the derivation the parent recorded as having no producer; (4) ANATOMY -- the part partitioned into preamble, option prose, option bullets, gate prose and gate readouts, with an EXACT-PARTITION floor requiring the classes to sum to the measured part bytes, so a class whose extractor matched nothing cannot report a comfortable zero. FLOORS AND A SELF-TEST: rung-R1 constructed fixtures per 0047, each row proving an assertion FIRES and -- the half that matters -- stays SILENT on the near miss beside it, including delete-the-subject rows for the window probe and the partition. NOT A GATE: exit 0 is any reading, exit 2 is a tripped floor. IT MAY NOT move a byte of the governed part; that is .66b, and this leaf must leave the measurement it publishes reproducible against the tree it publishes it from.`
  Verification: `DONE 2026-08-27 -- THE PRODUCER LANDED AND IT FOUND AN UPPER BOUND NOBODY HAD ASKED FOR. scripts/tool_matrix_part_budget.py --self-test: 21 rows, 0 failed, rung R1 throughout. The live reading REPRODUCES every figure the parent published, independently: 73,215 B against a 73,728 B inclusive ceiling, 513 B of headroom = 0.40 of a measured 1,292 B quantum; 34 fenced members of which 17 end in -gate; 3 of 17 fit today; gate bullets 115 to 2,833 B, median 1,189. THE NEW READING IS THE WINDOW: a reduction of at least 779 B restores one full transaction, and a reduction of MORE than 2,524 B is UNLANDABLE -- live_doc_inventory _debt_row fails at 2,525 B on stale headroom while 0084 (a) puts the answering re-pin in a LATER commit. Probed by CALLING _debt_row at candidate cuts, bisected, and negative-controlled in line: the leg is observed to fire one byte past the reported maximum or the run floors. At the maximum the part would carry 3,037 B = 2.35 transactions and ALL 17 gate bullets would fit, so the window is sufficient for the eleventh emit-surface gate and for one after it. ANATOMY, exact partition asserted rather than assumed: prose 38,628 + members 27,131 + readouts 7,434 + heading 22 = 73,215 B, equal to the gate's own measurement; Gate invocations is 43,408 B of which 36,552 B is prose, and its largest single paragraph -- one banked Phase-4 bank the text itself calls older historical evidence -- is 27,123 B, 10.7x the whole window on its own. ONE FIGURE WAS CORRECTED BEFORE IT LANDED: a first draft of the knowledge card and the notes entry said 32,576 B / 12.9x, composed by adding two paragraphs in the head rather than by re-running the producer; re-derived at the moment of writing to 27,123 B / 10.7x, which is one exact paragraph rather than a grouping. Other checks: frontier_integrity.py 0 violations (it CAUGHT the split mid-way, container-ordered plus status-drift, both repaired); index_frontier_agreement.py 0 drifts; the driver went RED once on this leaf's own by-products -- docs/knowledge/ and docs/toolbox/ declared index_entries 94 and 86 against a tree measuring 95 and 87, because the fact card and the toolbox record each add a collection member -- both declarations repaired; check_enumeration_parity.sh exact on every pair after gen_task_index.py and the TOOLBOX row + docs/toolbox record were added together; check_knowledge_map.sh OK at 199 facts; live_doc_inventory.py --debt and check_live_doc_containment.py both 0; bash scripts/check_doctrines.sh all 12 PASS. NO BYTE OF THE GOVERNED PART MOVED -- that is .66b.`
  Commit: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a — the reduction has an upper bound, and the gate is what knows it`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66b`
  Status: `pending`
  Goal: `Execute the reduction the parent owns, inside the window .66a measures, so the governed part carries at least one full transaction of headroom and the eleventh emit-surface gate bullet can be documented to its siblings standard.`
  Acceptance: `PICK THE OPERATION FROM .66a's ANATOMY, NOT FROM THE THREE CANDIDATES' ORDER IN THE PARENT. VERIFY AT THE RESULT, unchanged from the parent: the part under its inclusive ceiling with at least one full 1,292 B transaction of headroom; python3 scripts/live_doc_inventory.py --debt and python3 scripts/check_live_doc_containment.py both 0; the fenced list still at exact parity, ENUMERATION-PARITY pair 6 green; bash scripts/check_doctrines.sh all 12 PASS. IT MAY NOT raise the ceiling, re-pin the debt baseline, or delete a landed byte of that section's prose -- a route to a canonical home is a MOVE and is available; a deletion is not. AND IT MAY NOT EXCEED THE WINDOW: 0084 (a) rules that a landed reduction moves the pin in a LATER commit, while live_doc_inventory _debt_row fails any reduction leaving more than one allowance of stale headroom, so a larger repair is unlandable in the two-commit shape and belongs to -5.35, which owns that contradiction and stays deferred under the cap.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

**The order is the predecessor's own, carried across the seal rather than re-chosen.** Each row
below was an ordered row of
[`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`](LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md)'s frontier at the moment of the seal, in that order, so the priority it
recorded survives the move and is re-derivable from the sealed file rather than being a fresh
judgement made here. The mapping was **derived** from that file's own frontier table and node map,
not retyped.

**REOPENED FOR EXACTLY ONE LEAF ON `2026-08-27`, BY THE MECHANICAL TEST AND NOT BY A JUDGEMENT.**
`LIVE-DOC-CONTAINMENT` — a **registered** check, run by the driver at E3 — went **RED** and blocked
a commit, which is the condition [`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)
§(c) states verbatim. `-5.66` is that leaf and it is the **only** eligible row below; the other 62
stay `deferred` and no other row is reopened by this. The RED itself is discharged; the cause is
not, and `-5.66` carries the measurement.

**THE SPLIT TAKES THE VACANT SUB-SLOTS OF ORDER `0`, NOT A RENUMBER.** `.66` held order `0` for the reason its own row states — rows `1`–`62` are the predecessor's order carried across the seal verbatim — so its children take `0a` and `0b` and the frozen block is not touched. `index_frontier_agreement.order_key` sorts a leading-digit cell numerically, so `0a` and `0b` still precede `1`.

**CAPPED `2026-08-26` BY OWNER DIRECTIVE — EVERY OTHER ROW BELOW IS CLOSED AND NOT ELIGIBLE.**
Owner, verbatim: *"Capt it. reopen it unless strictly needed."* Recorded at
[`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md); executed at `-5.65`. Every leaf below is `deferred` — **not** retired,
**not** deleted, every id still resolvable ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)) — and the table is kept
verbatim so a reopening starts from the record rather than from a reconstruction.

**REOPENING IS MECHANICAL, WHICH IS WHAT MAKES *"strictly needed"* DECIDABLE.** A leaf here
returns to `pending` only when a **registered doctrine check** — one of the twelve
`scripts/check_doctrines.sh` runs at E3/E4 — goes **RED** for a reason that leaf owns. A census,
a probe or an instrument finding is **not** sufficient: `0 of 27` control modes execute at E3 or
E4, so an instrument can always find more work and never has to justify it. That asymmetry is
what let this tree reach **78 %** of every workable leaf in the repository.

**ORDERS ARE RE-DERIVED WHEN A LEAF'S OWN MEASUREMENT CHANGES THE PRIORITY, and every such change
is recorded in the Changelog below rather than left to be inferred.** The order column is
`docs/TASK_TREE.md`'s *PNT Selection Rules* input and the one thing a recoverability probe cannot
see in a table's words, so it moves on a measurement and never on taste.

| Order | Leaf | Status | Why it is next / what it holds |
| --- | --- | --- | --- |
| 0a | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a` | `done` | **Done `2026-08-27`. The window is 779–2,524 B, and the upper bound was not expected.** `scripts/tool_matrix_part_budget.py` re-derives every figure the parent published and adds the one that decides the operation: a reduction over **2,524 B** is unlandable, because `_debt_row` fails on stale headroom while [`0084`](../decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md) §(a) puts the re-pin in a later commit. At the maximum all **17 of 17** gate bullets fit. No byte of the part moved. |
| 0b | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66b` | `pending` | **Next — the reduction itself, inside `.66a`'s measured `779`–`2,524 B` window.** Restores at least one full **1,292 B** transaction of headroom so the eleventh emit-surface gate bullet can be documented. Operation picked from the anatomy, not pre-chosen. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66` | `active` | **The only eligible row, and the cap's own reopening test is why it is here.** *(Figures corrected at `.1b.6`: headroom is **513 B / 0.40** transactions, not 554 / 0.43 — the same session spent 41 B of it — and the block is that the eleventh **emit-surface** gate cannot be documented to its siblings' standard, **3 of 17** gate bullets being short enough to fit, not that the flag cannot land.)* *(Order `0`, ahead of the frozen block, because rows `1`–`62` are the predecessor's own order carried across the seal **verbatim** — renumbering 62 deferred rows to make room is the bulk retro-edit `TOOLBOX.md` §10 records going silently wrong, and it would destroy the property the cap kept the table for.)* `LIVE-DOC-CONTAINMENT` went RED at E3 and blocked a commit — `USER_GUIDE.md`'s `Tool matrix sweeps` at **73,884 B** against a **73,728 B** inclusive ceiling. Cleared by shortening that slice's own bullet; the part now has **554 B** of headroom against a **1,292 B** quantum — **0.43** transactions, where `0062`'s trigger is one. `ENUMERATION-PARITY` pair 6 makes the **eleventh** `tool_matrix` flag's bullet mandatory *in this part*, so it cannot land. **SPLIT `2026-08-27` into `.66a` (measure) and `.66b` (act)**, on `docs/TASK_TREE.md`'s *Splitting Rules* — the leaf carries a measurement it owes a producer for and a content act that must be chosen from it, which are reviewable independently. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1` | `done` | **The fifth `seal_and_continue`, and the first the containment ceiling did not ask for.** 62 leaves adopted 1:1; the predecessor sealed at **79 %** of the frozen ceiling on `-4.64`'s read-path trigger. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65` | `done` | **The cap.** 62 leaves deferred on one stated consequence, 0 node records reworded, 0 `done` nodes touched. The triage that justified making it total: **25 of 64** on subject text against **44** naive — keeping 25 would still have been 62 % of the frontier. |
| — | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2` | `done` | **The ruling, and it leaves the part alone.** A read-path `warning` is `0062` §(a)'s *possible*, so it authorizes no seal ([`0103`](../decisions/0103-a-read-path-warning-authorizes-no-seal-and-names-the-act-it-constrains.md)); the tier's remedy is a **precondition** on the leaf registration that would breach it, declared in the registry and floored on. `SEMANTIC-INTROSPECTION-EXPANSION` stays `active`, untouched, at **1.65×**. |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.3` | `deferred` | **Native, registered at `-4.62`.** The budget is reported and gated by nothing — and a gate registered today lands **RED**, so it is a sequencing question as much as a design one. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.66`)* |
| 2 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.4` | `deferred` | `docs/coverage-baseline.md` — chronology inside a `bounded_snapshot`. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.5`)* |
| 3 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.5` | `deferred` | Three `maintained_reference` surfaces reachable from `README.md` by no route at all. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.6`)* |
| 4 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.6` | `deferred` | The work-unit-id gate this class's authority rests on admits an ordinary filename. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.7`)* |
| 5 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.7` | `deferred` | `docs/decisions/` — per-part debt. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.8`)* |
| 6 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.8` | `deferred` | `docs/knowledge/` — per-part debt. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.9`)* |
| 7 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.9` | `deferred` | `docs/evidence/` — the maximum-content-line axis. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.10`)* |
| 8 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.10` | `deferred` | A `reverify:` leg that goes false on the next ordinary commit. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.11`)* |
| 9 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.11` | `deferred` | A measured factor that drifts the per-part target upward as the collection grows. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.12`)* |
| 10 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.12` | `deferred` | Control rows that expire when their own leaf succeeds. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.13`)* |
| 11 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.13` | `deferred` | **Narrowed by the seal**: the byte-repair question is answered (forbidden); the class census survives. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.14`)* |
| 12 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.14` | `deferred` | The capability lanes whose no-frontier text already names its candidates. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.15`)* |
| 13 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.15` | `deferred` | The trie has no branch for an index node that is too **wide**. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.16`)* |
| 14 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.16` | `deferred` | The two unasserted adjectives of *"bounded complete mandatory index"*. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.17`)* |
| 15 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.17` | `deferred` | The claim class whose referent is a resolvable repository object. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.18`)* |
| 16 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.18` | `deferred` | The floor-exit-code convention that is not uniform across the instrument set. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.19`)* |
| 17 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.19` | `deferred` | The `[[id]]` cross-link population. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.20`)* |
| 18 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.20` | `deferred` | `index_depth` is a minimum over routes the reader does not choose. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.21`)* |
| 19 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.21` | `deferred` | A superseded measurement, **whose locator moved with the bytes at `-4.63b`/`-4.65` — a pointer repair, not a claim change ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) §(a))**. It is now `docs/doctrines/memory-arch.md`; the second instance, `part_depth_probe.py`'s **955,492 B** against a re-derived **963,891 B**, is now `docs/toolbox/part-depth-probe.md`. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.22`)* |
| 20 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.22` | `deferred` | The one registry record over the per-record limit `-2.7a` derived. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.23`)* |
| 21 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.23` | `deferred` | **Native to this tree.** Two parts in nine days — measure the denominator before concluding anything. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.24`)* |
| 22 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.24` | `deferred` | **Native to this tree, registered at `-3.11a`.** `ROADMAP.md`'s seven non-phase sections are **67,878 B** and become the MAJORITY of the file once `-3.11b` lands. Not phases; `0082` deliberately does not reach them. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.25`)* |
| 23 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.25` | `deferred` | **Native, registered at `-3.11b`.** After the shed, **8 of 11** closed phases hold only the KEPT class and still exceed the **2,048 B** per-part target. A target question, not a shed question — `0066`'s shape on a new surface. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.26`)* |
| 24 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.26` | `deferred` | **Native, registered at `-3.3` from that leaf's own near-miss.** The driver proves a registered check exists, is executable and has a shebang — **never that it is the check its id names**. Two swapped paths leave all three meta-checks green and two doctrines unenforced. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.27`)* |
| 25 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.27` | `deferred` | **Native, registered at `-3.32`.** `KNOWLEDGE_MAP.md`'s debt survives on **LINES alone** (24 of 14; bytes and width discharged), against a target that is the **p90 of its own population**. Ordered after `-3.17`, whose class-wide ruling it applies. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.28`)* |
| 26 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.28` | `deferred` | **Native, registered at `-3.38`.** One content-kind → home mapping, written twice: **5 of 6** hint rows share an exact normalized destination with a README row, and nothing compares them. Last, because it is a ruling with no gate near firing. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.29`)* |
| 27 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.29` | `deferred` | **Native, registered at `-3.46a`.** Two more allowances **equal their collection p90**, hidden by `by-constr`. Repairs them, then registers the structural check `0085` declined to land on a failing set. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.30`)* |
| 28 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.30` | `deferred` | **Native, registered at `-3.44`, and the `readme` record's owner.** Discharge needs `compliance_state()` at `ok` — **128 lines / 8,430 B**, i.e. **1,788 B** further — and the `inventory` class is now **empty**, so what is left is prose the policy keeps. Sequenced after `-3.46`. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.31`)* |
| 29 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.31` | `deferred` | **Native, registered at `-3.46b`.** The reviewed act that applies the blind-derived term. Inherits the derivation; must argue the **byte** axis, where it would clear a live `rollover`. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.32`)* |
| 30 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.32` | `deferred` | **Native, registered at `-3.46b`.** Honouring the shard bound split one node into **64** children averaging ~350 B; the set went **234 → 301** at a median of **441 B**. A shape question, not a defect. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.33`)* |
| 31 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.33` | `deferred` | **Native, registered at `-3.52`.** `0088`'s trigger reads `sample_growth_commits`, which **1 of 10** measured records carries. A nine-record backfill at each record's own pinning commit, behind the factoring question `-3.60` settles. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.34`)* |
| 32 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.34` | `deferred` | **Native, registered at `-3.8b`**, which introduced the defect it is about. A **U+200B** entered a Tier-1 read through a bulk edit; **0 of 12** doctrines read for one, and both live tracked sites are legal — so a naive gate is **100 %** cry-wolf. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.35`)* |
| 33 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.35` | `deferred` | **Native, registered at `-3.55`, and now with a THIRD divergence on a new ground (`-4.63b`, `0100` §(f)).** `0084` §(a) states a two-commit re-pin shape as a rule; the first two divergences were authors' choices, the third is a **gate refusing the shape** — `--debt`'s stale-headroom leg makes the two-commit form unlandable for a reduction larger than one quantum. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.36`)* |
| 34 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.36` | `deferred` | **Native, registered at `-3.60`.** Leg `D` runs the modes the subtraction table names and **nothing holds the two lists together** — the same shape `-3.60` closed one level up. The sets are **6 and 4** and deliberately unequal, so equality is the wrong assertion before it is written. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.37`)* |
| 35 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.37` | `deferred` | **Native, registered at `-3.59`.** [`0089`](../decisions/0089-a-class-subtraction-must-run-the-owner-it-names.md)'s test applied to `sweep_controls.py`: **nothing runs it**, and that is how a control stayed RED from the commit that landed it. Its own non-registration is reasoned, so this must beat an argument. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.38`)* |
| 36 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.38` | `deferred` | **Native, registered at `-3.4c2` from its live twin.** `gen_task_index.py` prefixes the shard directory on every entry, which is correct only from the root; nothing resolves a link in a generated index. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.39`)* |
| 37 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.39` | `deferred` | Executes `-3.4a`'s ruling and discharges or re-owns the **five** unmet containment requirements. **Unblocked `2026-08-19` at `-4.52`:** its condition — that a ruling exists — was met when `0090` and `0091` landed, and nothing said so for days. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.40`)* |
| 38 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.40` | `deferred` | **Native, registered at `-4.3b3c`, and it takes the vacant order `41` rather than appending.** `--partitions` shape-checks a debt-sized ceiling where `--operations` re-derives it: **3 of 4** differ on lines, one of them **looser** by 16. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.58`)* |
| 39 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.41` | `deferred` | **Native, registered at `-4.41`.** `docs/TASK_TREE.md` is at `rollover` on lines *and* bytes and its remediation was owned by a closed container — the field had nowhere to point. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.42`)* |
| 40 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.42` | `deferred` | **Native, registered at `-4.3a`.** A per-part measure that masks fences is not a bound on a surface mostly inside one: one **ordering inversion**, `Module map` at 160,820 B measuring 2,162. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.44`)* |
| 41 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.43` | `deferred` | **Native, registered at `-4.43`.** A floor whose subject is a hardcoded literal is unreachable at rung R1 — §9's delete-the-subject cannot run against it. Measure the literal census first. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.45`)* |
| 42 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.44` | `deferred` | **Native, registered at `-4.3b`.** The FENCE line names the **raw**-worst part and prints the **masked**-worst one's bytes beside it — 2 of 2 rows, and `0093`'s `reverify` quotes it against its own body. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.48`)* |
| 43 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.45` | `deferred` | **Native, registered at `-4.3b1`.** Heading accounting is **exactly neutral**; the rise is the parent name repeated into every child. **119 of 119** sections, 0 mismatches. The property is unchanged — only the mechanism. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.49`)* |
| 44 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.46` | `deferred` | **Native, registered at `-4.3b1`.** `TOOLBOX.md`'s instrument catalogue is a hand-kept mirror: **2 of 19** tracked controls have no row, and `0033`'s three-part test passes on all three counts. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.50`)* |
| 45 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.47` | `deferred` | **Native, registered at `-4.3b2`.** The `lifecycle` ↔ `limits.kind` pairing is **1:1 over 42 records and asserted nowhere** — a mis-paired record passes four declaration modes and is caught only incidentally. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.51`)* |
| 46 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.48` | `deferred` | **Native, registered at `-4.3b3a`, and it takes the vacant order 49 rather than appending.** Row `G` of `control_debt_declarations.sh` has been RED for **three landed commits** — `-4.3c` deleted its carrier — and nothing re-runs it. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.54`)* |
| 47 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.49` | `deferred` | **Premise corrected at `-4.52`:** the vocabulary **is** gated — the assertion reaches **0 of the 10** because all ten are roots or containers in no row. Now unblocked by the node-driven walk, and larger for it. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.53`)* |
| 48 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.50` | `deferred` | **Native, registered at `-4.3b3a`.** **13 of 4,455** node field values open a code span and never close it; the loose reading is 136 and is mostly correct, so the ruling is about the repair path on immutable records. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.55`)* |
| 49 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.51` | `deferred` | **Native, registered at `-4.3b3b`, which pinned both baselines.** The per-part **line** debt of the two zero-sample records — and the worst part of one is the only section its adopting project may re-word. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.56`)* |
| 50 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.52` | `deferred` | **Native, registered at `-4.3b3b` from a reproduction.** A delegated mode that falls over exits `1`, and leg `D` reads `1` as a named breach — `0081` §(f)'s conflation surviving in the six modes its own host repaired. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.57`)* |
| 51 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.53` | `deferred` | **Native, registered at `-4.3b3c2` as the remediation owner of its seven debt records.** One leaf, not seven: the seven derive the SAME 2,048 B target from the same class constant, so it is one target question — `0066`'s shape at class scale, over a 2.9×–65.6× spread. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.59`)* |
| 52 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.54` | `deferred` | **Native, registered at `-4.3b3c2`.** A correction landed in two carriers and not the third: `--debt`'s own comment still calls **2,825 B** *the class's smallest ordinary quantum* — it is the **fourth largest**; the clause's conclusion survives. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.60`)* |
| 53 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.55` | `deferred` | **Native, registered at `-4.4`.** The overflow extractor's three parse-level false-positive shapes: a `->` in a comment, a language's return arrow, and the LEFT side of a hint arrow. **5 of 6** uncontained destinations. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.61`)* |
| 54 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.56` | `deferred` | **Native, registered at `-4.63b` as the named remediation owner of the collection it created.** **7 of 82** member records over a **4,096 B** contract-derived target, worst **12,295 B**; **0 of 82** over the content-line target `0098` §(c) calls the real per-member bound. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.67`)* |
| 55 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.57` | `deferred` | **Native, registered at `-4.63b` from one live instance.** A link resolving **outside the repository** is caught by nothing outside `book/src`. The census is already a by-product of `nav_edges` and has never been printed. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.68`)* |
| 56 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.58` | `deferred` | **Native, registered at `-4.63b`, which narrowed this **2.8×** and did not close it.** The SET breach is discharged; `TOOLBOX.md` is still **78,225 B** against a **~60,609 B** estimate, and the remaining mass is prose, not members. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.69`)* |
| 57 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.59` | `deferred` | **Native, registered at `-4.63b`.** §10's parity cell names **9 of 11** declared pairs and carries no count by design, so the gap is silent by construction — rule (a) test (3) on the doctrine's own documentation. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.70`)* |
| 58 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.60` | `deferred` | **Native, registered at `-4.65` as the named remediation owner of the collection it created, and the SIBLING of `-4.67`.** **8 of 12** doctrine records over a **2,048 B** one-section target, worst **22,446 B**; **0 of 12** over the content-line target. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.72`)* |
| 59 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.61` | `deferred` | **Native, registered at `-4.65` from a blind spot it met and refused to patch.** `ROW_MEMBER_RE` reads the member path from the row's **first** cell, so the class's **highest-share** collection part (98.4 %) reports as prose. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.73`)* |
| 60 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.62` | `deferred` | **Native, registered at `-4.65` as its own honest limit.** The portable body now names a **directory** an adopting project will not have — a larger thing to strip than a table. §8's replay manifest may already classify it. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.74`)* |
| 61 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.63` | `deferred` | **Native, registered at `-4.65` from a `sweep_controls.py` run, and PRE-EXISTING — measured RED at `b83156c`.** The probe's selector takes **16** records where its `RETIREMENT` table describes **4**; the two catalogue moves widened the gap by two and this leaf owns it. *(adopted from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.75`)* |
| 62 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.64` | `deferred` | **Native, registered at `-5.2` from its own side effect, and APPENDED because nothing downstream is wrong — nothing reads the field.** **24 of 25** debt blocks declare an `ordered_frontier_position` and **0 of 24** agree. **Cause corrected on challenge:** at `8b83543` it was **11 agree / 13 disagree**, so the seal moved it 11 → 0 and ordinary frontier movement had already broken 13 — the field goes stale on *any* movement. |

## Decisions

- **The rollover is executed, not decided.**
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) sets the
  containment trigger, [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)
  settles what it does with open work, and
  [`0102`](../decisions/0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md) settles
  the second trigger this execution fired on. This is the fifth execution and it mints no record.
- **The sealing leaf lives in the successor.** `0064` §(c)'s asymmetry — O(1) in the part being
  sealed, O(n) here — and the shape both landed precedents used (`-2.1`, `-4.1`).

## Open Questions

- None native to this tree yet. Every open question the adoption still carries lives in an adopted
  leaf's own acceptance, in the sealed predecessor.

## Blockers

- None. `-4`'s two blocker paragraphs were discharged before the seal and stay recorded there.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-27` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a` | **Build the producer the parent recorded as owed, then ask the gate — not the arithmetic — how much it will accept.** `python3 scripts/tool_matrix_part_budget.py --self-test`; `python3 scripts/tool_matrix_part_budget.py` (and `--json`); `python3 scripts/frontier_integrity.py`; `python3 scripts/index_frontier_agreement.py`; `python3 scripts/gen_task_index.py`; `bash scripts/check_enumeration_parity.sh`; `bash knowledge-map/scripts/check_knowledge_map.sh`; `python3 scripts/live_doc_inventory.py --debt`; `python3 scripts/check_live_doc_containment.py`; `bash scripts/check_doctrines.sh`. | **Every published figure reproduced independently, and the reduction turns out to have an UPPER bound.** 21 self-test rows, 0 failed. Live: **73,215 B** against a **73,728 B** ceiling, **513 B** = **0.40** transactions; **34** fenced members, **17** ending `-gate`, **3 of 17** fitting today, median **1,189 B** — the parent's `.1b.6` corrections all re-derive. **The new reading: the landable window is `779`–`2,524 B`.** Below 779 the ceiling still bites; above 2,524 `_debt_row` fails on stale headroom, which [`0084`](../decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md) §(a) says may only be answered by a re-pin in a **later** commit — so the operation that would cure the part is unlandable and belongs to `-5.35`, deferred. At the maximum the part carries **3,037 B = 2.35** transactions and **17 of 17** gate bullets fit, so the window is enough for the eleventh emit-surface gate and one after it. Anatomy, exact partition **asserted**: prose **38,628** + members **27,131** + readouts **7,434** + heading **22** = **73,215**; the largest single paragraph is **27,123 B** of banked Phase-4 evidence, **10.7×** the whole window. **One figure was corrected before it landed** — a draft said 32,576 B / 12.9×, composed by adding two paragraphs in the head; re-derived at the moment of writing. `frontier_integrity.py` **caught the split mid-way** (container-ordered + status-drift) and is 0 after repair, and `LIVE-DOC-CONTAINMENT` went **RED on this leaf's own by-products** — the new fact card and the new toolbox record each add a collection member, so `docs/knowledge/` and `docs/toolbox/` declared `index_entries` **94 / 86** against a tree measuring **95 / 87**; both declarations repaired, and that is the gate doing exactly what `.20` rebuilt it to do. All 12 doctrines PASS. **No byte of the governed part moved.** |
| `2026-08-26` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65` | **Triage the 62 against the owner's own criterion before capping, then prove the pass is scoped.** Subject text resolved through each leaf's `ADOPTED FROM` chain and matched against the 13 check paths + 12 ids **read from** `scripts/check_doctrines.sh`; `lane_frontier_census.py`; `frontier_integrity.py`; `index_frontier_agreement.py`; `live_doc_inventory.py --debt`/`--authority`; `check_live_doc_containment.py`; `bash scripts/check_doctrines.sh`. | **25 of 64 on subject text, against 44 naive — and keeping the 25 would still have been 62 % of the frontier, so the cap is total.** The 1.8× gap is TOOLBOX §11's *a mention is not an invocation*: nearly every Acceptance ends `VERIFY … check_doctrines.sh all 12 PASS`, the step every slice runs, so the naive predicate was reading workflow boilerplate. **Two earlier runs were vacuous and are recorded rather than discarded** — `frontier_integrity.parse_text` carries `Status`/`Children` only, so matching its `Goal`/`Acceptance` returned a comfortable `0 of 62` twice; the producer now floors on prose coverage, registry size and chain depth. **62 nodes deferred, 124 changed lines, 0 non-`Status` lines, 0 `done` nodes touched** — proved by diff, not asserted. |
| `2026-08-26` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2` | **Re-confirm the premise, then argue the ruling from the repository's own first execution.** `python3 scripts/task_part_pressure_probe.py` (both triggers on the subject); `git cat-file -s` + `index_frontier_agreement.next_open` at `b15d24253^` (the precedent); `python3 scripts/rollover_minimal_cost_probe.py --part SEMANTIC-INTROSPECTION-EXPANSION` (the deferral's price); `python3 scripts/control_task_part_pressure_probe.py`; `frontier_integrity.py`; `index_frontier_agreement.py`; `live_doc_inventory.py --census`; `check_live_doc_containment.py`; `bash scripts/check_doctrines.sh`. | **The warning is correct, un-actioned, and now names the act it constrains — and half the premise was falsified first.** `-4.76` said the tree *"already names its own candidates"*; `-2.32` places it **out of scope** for the capability-lane registration leaf by name, so no scheduled act opens its frontier and the urgency reading is unavailable. The ruling rests on the precedent instead: at `b15d24253^` the FIRST sealed part was **571,398 B = 2.18×** the reference with `next_leaf` **`None`** — this exact tier — and the **containment** trigger at **0.9** txn is what authorized it. Today that number inverts to **`ok`, 9.0 txn free**, so neither trigger says *required*. Live shape: **8 of 20** live-window parts carry no eligible leaf, **1** is over the reference, next largest **0.25×**. Mechanized: `warning_precondition` + a fifth floor; controls **40 → 42** rows, `V12` (whitespace ⇒ floor fires) and `V13` (the silent half, absent at an empty tier). Effect on the measurement is **nil by design** — `warning` stays **1**, and no byte of the part moved. |
| `2026-08-26` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1` | **The confirmatory control, consumed — and it failed.** `python3 scripts/control_task_part_pressure_probe.py` re-run against the post-rollover tree; the two failing rows re-designed and re-run; `bash scripts/check_doctrines.sh`. | **2 of 39 rows RED, both mine, and neither a defect in the probe.** `V9` asserted *some part is currently rollover-required* and `V10` asserted *the largest live-window part fires as `ROLLOVER`* — facts about the collection wearing the shape of properties of the leg, **falsified by this leaf's own success**: the rollover discharged the only required part, and the largest live-window part is now one with no eligible leaf, which correctly reports `warning`. This is row `U8`'s comment repeated **three rows below `U8`**. Repaired as a rule rather than a re-pin: `V9` builds its subject by **sweep** (`--read-limit 1`, where every live-window part is over the reference by construction, non-emptiness already proved by `V1`), and the near miss **splits by tier** into `V10` (a carrier *with* an eligible leaf → `ROLLOVER`) and `V11` (*without* → `warning`), each naming its own carrier and **flooring** when the tree has none, so a tier that becomes untestable says so instead of passing. |
| `2026-08-26` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1` | **Cost the seal before moving a byte, then DERIVE the adoption rather than retype it.** `python3 scripts/rollover_minimal_cost_probe.py --part …-4` (59 B against 124,624 B, FITS); a generated mapping through `frontier_integrity.parse_text` + `index_frontier_agreement.order_key`; `python3 scripts/task_part_pressure_probe.py` and `--history`; `frontier_integrity.py`; `index_frontier_agreement.py`; `check_enumeration_parity.sh`; `--census`; `check_live_doc_containment.py`; `bash scripts/check_doctrines.sh`. | **62 leaves adopted 1:1, order carried across, and read-path rollover-required `1 → 0`.** The predecessor sealed at **463,151 B = 79.1 %** of the frozen ceiling with **6.3** updates free — the first seal in this chain fired by the read-path trigger rather than the containment one. No node status changed in the predecessor; no `Goal` or `Acceptance` was copied. The act falsified **two** of the probe's own hardcodes in the same commit — a literal `four sealed parts`, and a `subject_source` the report printed twice — both repaired and both now derived. The gate also went **red first**: 32 registry owner fields pointed into the newly sealed tree — `-4.41`'s *a seal makes work unownable without changing a single status* — repointed through the adoption map, prose citations deliberately left standing. |

## Commit Log

| Leaf | Commit subject |
| --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a — the reduction has an upper bound, and the gate is what knows it` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65 — the cap, and a reopening condition a gate decides` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2 — a warning is the possible side, so it names the act it constrains` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1 — two control rows described the tree, not the leg` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.1 — the fifth seal, and the first the ceiling did not ask for` |

## Changelog

| Date | Change |
| --- | --- |
| `2026-08-27` | **`-5.66` SPLIT into `.66a` (measure) and `.66b` (act), and `.66a` landed the producer plus a constraint the parent did not know about.** The split follows `docs/TASK_TREE.md`'s *Splitting Rules*: the leaf mixed a measurement it owed a tracked producer for with a content act that has to be chosen from it. The children take the vacant sub-slots `0a` / `0b` rather than renumbering the 62 frozen rows. **What `.66a` found:** the reduction has an **upper** bound of **2,524 B** as well as the ceiling's lower bound of **779 B**, because `live_doc_inventory._debt_row` fails a measurement more than one owned allowance below its pin while [`0084`](../decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md) §(a) keeps the re-pin in a later commit. **The cure exceeds the window by 10.7×** — one 27,123 B paragraph of banked Phase-4 evidence whose canonical home is `docs/evidence/` — so the large repair belongs to `-5.35`, which owns that contradiction and **stays `deferred`**: no registered check has gone RED for it, which is `0104` §(c)'s test and the only thing that reopens a capped leaf. `.66b` plans inside the window instead. |
| `2026-08-27` | **`-5.66`'s two published figures corrected on an owner challenge (`.1b.6`), additively.** Headroom is **513 B / 0.40** transactions, not `554 / 0.43` — the reading was mid-session and `.1b.3`/`.1b.5` then spent 41 B of it, which is `TOOLBOX.md` §10's fixpoint walked into rather than avoided. And *"the eleventh flag cannot land"* was one notch stronger than the evidence: **16 of 34** fenced bullets would fit in 513 B, so the honest block is that the eleventh **emit-surface gate** cannot be documented to its siblings' standard — **3 of 17** gate bullets fit, and those three are the terse pre-`0030` phase gates; the 14 sweep gates run 732–2,833 B, median **1,189**. **The leaf, its operation and its urgency are unchanged.** |
| `2026-08-27` | **The cap's reopening test fired for the first time, and exactly one leaf returns.** `LIVE-DOC-CONTAINMENT` — registered, run by the driver at E3 — went **RED** during `STRUCTURED-EMISSION-EXPANSION-2.1b.2` and **blocked the commit**: `USER_GUIDE.md`'s `Tool matrix sweeps` part reached **73,884 B** against its **73,728 B** inclusive per-part ceiling. That is [`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md) §(c) exactly — a gate, not a census — so the reopening is mechanical. `-5.66` registered `pending`; tree `deferred` → `active`; **the other 62 leaves stay `deferred`** and `-5.53`, the surface's declared `remediation_owner`, is deliberately **not** promoted: its subject is the 2,048 B *target* across seven singletons, and this RED was against the *ceiling* on one part, which ruling the target would not clear. **The RED is discharged and the cause is not:** the block was cleared by rewriting that slice's own USER_GUIDE bullet 1,900 → 1,190 B, leaving the part at **73,174 B** — **554 B**, **0.43** transactions of a **measured 1,292 B** quantum. **What makes it a hard block rather than a debt line:** `ENUMERATION-PARITY` pair 6 holds the fenced `tool-matrix-options` list at exact parity with the `Cli` struct, so the **eleventh** `tool_matrix` flag *requires* a bullet in this exact part — pair 6 fails without it, `LIVE-DOC-CONTAINMENT` fails with it. A governance surface blocking capability work is the inverse of what the cap was for. |
| `2026-08-26` | **Tree CAPPED by owner directive** ([`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md), executed at `-5.65`). Status `active` → `deferred`; all **62** open leaves `deferred` with one stated consequence; the frontier table kept verbatim so every id stays resolvable. Reopening is now mechanical: a **registered** doctrine check going RED, never a census finding. |
| `2026-08-26` | **`-5.64`'s registration corrected on an owner challenge, additively ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)).** *Every debt block* is **24 of 25**, and *the cause is the rollover* is falsified: at `8b83543`, immediately before the fifth seal, **11 of 24 agreed**. The seal moved agreement **11 → 0**; ordinary frontier movement had already broken 13. The finding survives larger — the field goes stale on **any** frontier movement, so the repair must assert continuously rather than at rollover time. |
| `2026-08-26` | `-5.2` registered **`-5.64`** from its own side effect: every debt block in `docs/live-doc-registry.json` declares an `ordered_frontier_position`, and **0 of 24** agree with this tree's frontier — deltas **−11 to +37**, so the cause is the rollover's unrepointed half and not the closure renumber. `0033`'s shadow test passes on all three counts. |
| `2026-08-26` | `-5.2` ruled on the one read-path **warning**: it is `0062` §(a)'s *possible*, it authorizes no seal ([`0103`](../decisions/0103-a-read-path-warning-authorizes-no-seal-and-names-the-act-it-constrains.md)), and the tier's remedy is a **precondition** on the leaf registration that would breach it — declared as `read_path.warning_precondition` and floored on by the probe. **Debt** and **outside-the-subject** were both refused with reasons. `-4.76`'s discharge is now complete; the frontier orders below shift **by one**, which is a closure and not a re-priority. Controls **40 → 42**. |
| `2026-08-26` | `-5.1`'s confirmatory control came back **2 of 39 red**, both rows added at `-4.64` and both falsified by `-5.1`'s own success. Re-designed so the subject is built by sweep and each near-miss tier names its own carrier and floors when it has none. The control is now **40 rows**. |
| `2026-08-26` | Tree opened by the fifth `seal_and_continue`. [`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`](LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md) sealed at **463,151 B**, **62** open leaves adopted 1:1 with their orders carried across, and the read-path rollover-required count **1 → 0**. `-5.2` continues `-4.76`'s second half — the ruling on the one remaining warning. |
