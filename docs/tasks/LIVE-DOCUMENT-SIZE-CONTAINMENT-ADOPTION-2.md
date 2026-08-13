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

**This tree is registered BEFORE the rollover it performs, and that ordering is the point.**
The predecessor has **374 B** of headroom under a frozen ceiling — it cannot afford to register
the leaf that would seal it, and a leaf cannot be completed without writing its `Verification:`
into the file that owns it (`COMMIT.md` step 2). So the owner of the rollover is the tree that
receives the work, not the tree that hands it over. The `- Continues:` field is deliberately
**absent until the seal**, because `0062` §(d) holds the predecessor/successor link inside the
`ENUMERATION-PARITY` identity tuple in **both** directions: writing one side early would leave
the pair unequal for a commit.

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
  §(a)); the seal **freezes** 585,354 B and claims nothing more.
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
  Children: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1`

- ID: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1`
  Status: `pending`
  Goal: `Perform the atomic rollover the predecessor cannot afford to record: seal it inside 374 B, link both directions, and adopt its 20 open leaves under this tree's ids.`
  Acceptance: `THE COST IS MEASURED AND THE RULE IS SETTLED BEFORE THIS LEAF RUNS -- that is why it is registered in a commit that writes ZERO bytes into the part (0064 (e)). scripts/rollover_minimal_cost_probe.py reads the mandatory in-part write at 57 B against 374 B of headroom: the status token is FREE because `active` and `sealed` are both six characters, and the only other write anything reads is the `- Successor:` line gen_task_index holds in the ENUMERATION-PARITY identity tuple. 1,735 B was .16b3a's narrative, not a floor. WHAT THIS LEAF WRITES INTO THE SEALED PART, AND NOTHING ELSE: the status value, the successor field, and -- only if it still fits with room to spare -- a reader-safety clause on that same line, because the retained `## Current Frontier` keeps ordered `pending` rows that frontier_integrity.py is silent on by design (it asserts single-valuedness and node agreement, never liveness). Every byte beyond those is prose that belongs HERE, where there is room: the asymmetry IS the rule (0064 (c)). VERIFY THE RESULT AGAINST THE CEILING, not against the intent -- re-run the probe and task_part_pressure_probe.py and show the part at or below 585,728 B with the rollover leg reading `sealed` rather than `ROLLOVER`. THE ADOPTION IS THE OTHER HALF AND IT IS 20 ROWS, NOT 28: the part has 67 nodes, 28 open, of which 8 are CONTAINERS that need no successor id -- the count in the DEVELOPMENT_NOTES entry that opened this ("29 open nodes, 28 of them leaves") is wrong in both terms and is corrected additively at 0064 (f), never rewritten. Each adopted leaf gets a NEW id here naming the predecessor id it continues; the predecessor's Goal and Acceptance stay where they are and are POINTED AT, never copied (0033, 0058). A leaf whose reason to exist died with the predecessor is closed with that reason instead of adopted -- an honest zero is a result, and adopting all 20 without asking is the bulk normalization TOOLBOX.md section 10 records matching 22 landed records by accident. THE INDEX ROWS MOVE IN THE SAME COMMIT: the predecessor's 235 B row DEPARTS docs/TASK_TREE.md on reaching a terminal status (the table holds OPEN trees only) and this tree's row lands, which is what pays for it -- 384 B of headroom is why the row was deferred out of the registration commit at all. Regenerate docs/TASK_TREE_INDEX.md with scripts/gen_task_index.py; do not hand-edit it. WHAT IT MAY NOT DO: it may not raise or re-derive a ceiling (.17), may not delete or rewrite a landed byte of the predecessor (0038, 0031), may not change a node status there (0062 (c)), and may not claim the seal repays anything -- it FREEZES 585,354 B and 0061 (a) applies unchanged. ATOMIC: one commit, or a durable state exposes half a move.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `pending` | **The only executable node, and everything else waits behind it.** The predecessor's 20 open leaves cannot be worked where they live — that file has 374 B and a leaf costs its `Verification:` — so the rollover is the precondition for the whole adopted queue, not one item in it. Its cost and its rule are both settled ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)); what remains is execution. |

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
  predecessor's 235 B row departs and pays for it. Registering it here would leave that window
  at ~130 B — re-creating the blocker `.12a` spent a leaf clearing, for one commit's benefit
  ([`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(e)).
  Completeness is unaffected: [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md) is the
  complete member list and `ENUMERATION-PARITY` holds it exact.

## Open Questions

- Which of the 20 adopted leaves are still worth doing? `.1` must decide per leaf rather than
  adopt the queue wholesale; several were registered against a registry state that later leaves
  changed. Not blocking — it is `.1`'s own acceptance step, and an honest closure with a reason
  is a legitimate outcome for any of them.
- Does the adopted `.16b3d` (gate the `- Last updated:` field) merge with
  `UNGATED-PRACTICE-AUDIT.10` (gate the rollover trigger)? Both are *a threshold that only a
  human re-reading a report can enforce*, and `.10`'s own acceptance says the two *"should be
  settled together or explicitly not"*. Left open here because the decision is `.10`'s to make.

## Blockers

- None. The predecessor's headroom was the blocker and
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) §(a) measured
  it away: the mandatory seal is **57 B of 374 B**, so no ceiling is breached, raised or
  re-derived and the disposal needs no owner decision beyond this record.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | Registration only. `python3 scripts/rollover_minimal_cost_probe.py --self-test` (the new tracked instrument's rung-R1 control) and `--part LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` (the live reading this leaf is scoped against); `bash scripts/check_doctrines.sh`. | **7 rows / 0 failed**; minimal seal **57 B against 374 B — FITS, 317 B remaining**; open work **28 of 67 nodes — 20 leaves, 8 containers**. All **11** doctrines PASS. The predecessor is untouched by this commit — **0 bytes** — which is what makes it the preparatory commit `0064` §(e) requires. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1 — a rollover adopts the open work it cannot rewrite` | Registration. The subject names **this** leaf, and it resolves: the node record above lands in the same commit, so the id is in the domain `docs/TASK_TREE_INDEX.md` publishes at that tree state — unlike the 13 registration commits `WORK-UNIT-ID-DOMAIN-GAP` pins, which name a `.N` their tree never declared. |

## Changelog

- `2026-08-13`: Created as the successor of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`, ahead of
  the rollover that seals it, under
  [`0064`](../decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md). No byte of
  the predecessor was written.
