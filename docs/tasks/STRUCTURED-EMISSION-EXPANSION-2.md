# STRUCTURED-EMISSION-EXPANSION-2: richer structured SystemVerilog surfaces, continued

## Metadata

- Tree ID: `STRUCTURED-EMISSION-EXPANSION-2`
- Status: `active`
- Roadmap lane: `Capability / breadth — richer structured emission (ROADMAP steering gap 1)`
- Created: `2026-08-13`
- Last updated: `2026-08-13`
- Owner: repo-local workflow
- Continues: `STRUCTURED-EMISSION-EXPANSION` — sealed `2026-08-13` at its no-frontier boundary
  by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` under the rollover rule of
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md).
  That file remains a **live** member of `docs/tasks/` and the authority for everything it
  records: nine delivered structured surfaces, 76 published node ids, its own Verification and
  Commit logs. Read it for any `STRUCTURED-EMISSION-EXPANSION.*` id — this tree continues the
  strategy, it does not restate or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

## Goal

Continue the structured-emission breadth lane: further synthesizable SystemVerilog structural
surfaces, valid by construction, each opt-in behind its own knob, byte-identical by default.

The predecessor delivered **nine** surfaces end-to-end (`function automatic` single-gate and
multi-gate cones, `generate` loops, `task automatic` single- and multi-output, `case`/`casez`
mux projections, the `case`-`if` chain, the masked `casez`-`if` chain), each with its knob, its
metric, its introspection-schema bump, its repo-owned `tool_matrix` gate and its book section.
That pattern is the contract this tree inherits, not a fresh design question.

## Non-Goals

- Restating, summarizing or re-deriving anything the sealed predecessor recorded. Its ids
  resolve there and in [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be
  the shadow [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by
  deletion.
- Re-opening the predecessor's six un-closed containers (`.6b.2`, `.10`, `.10b`, `.12`, `.12b`,
  `.12b.2`). Every descendant leaf of each is `done`; they are a boundary fact in a sealed
  record, and a rollover changes no node status (`0062` §(c)).
- Picking a next surface as part of the rollover. The rollover declared a boundary; choosing
  work is a separate slice, per `feedback_pick_and_roll_at_no_frontier`.

## Acceptance Criteria

- Each new surface lands as its own design+implementation pair under this tree's own ids, to
  the nine-surface pattern above: knob, metric, schema bump, repo-owned gate, book section.
- Default output stays byte-identical (`tests/snapshots.rs` untouched by default) and each
  surface is opt-in.
- Live docs and the mdBook are updated in the same slice, per `COMMIT.md`.

## Task Tree

- ID: `STRUCTURED-EMISSION-EXPANSION-2`
  Status: `active`
  Goal: `Continue the structured-emission breadth lane past the sealed predecessor's nine delivered surfaces. Recorded candidates, each to be picked on its own merits with its own decision: nested / multi-level generate, and interface / modport. No child is registered yet — a candidate becomes a node when it is picked, which is what feedback_pick_and_roll_at_no_frontier means, and registering placeholders is what docs/TASK_TREE.md Splitting Rules forbid.`
  Children: `none yet`

## Current Frontier

**No current frontier.** This tree was opened by a **rollover**, not by a work decision: the
predecessor was sealed because it had 0.9 ordinary updates of headroom left below a per-part
ceiling the ratchet forbids raising, and it was already at a no-frontier boundary, so **no
executable work moved** (`0062` §(f)). The recorded `.20+` candidates — nested/multi-level
`generate`, `interface`/`modport` — are picked on their own merits when this lane resumes.

## Decisions

- `2026-08-13`: The successor id is the predecessor's with an incremented `-N` rollover suffix,
  so a reader holding only a work-unit id can walk the chain, and the two id domains stay
  disjoint without renumbering anything (`docs/TASK_TREE.md` *ID Rules*; `0062` §(d)).
- `2026-08-13`: No child node is registered at creation. The tree has no frontier by
  construction — a rollover moves a boundary, not a work queue — and a placeholder child would
  be the vague node the *Splitting Rules* forbid.

## Open Questions

- Which candidate surface is picked first, and on what evidence? Not blocking: the lane is at a
  legitimate no-frontier boundary, and `CAPABILITY-BREADTH-EXPANSION.1` records that a
  capability candidate needs down-gating teeth before it earns a slice.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` | Registration only — this tree was created BY that leaf's rollover, so its evidence lives in that leaf's own Verification Log and in `0062`. No node of this tree has been executed. | `registered` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `STRUCTURED-EMISSION-EXPANSION-2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a — one more update does not fit` | Created by the rollover that sealed the predecessor. The subject carries the OWNING leaf's id, not this tree's: a registration commit naming its own new tree would mint an id the domain cannot contain yet — the defect `WORK-UNIT-ID-DOMAIN-GAP` owns and `0060` §(e) measured at 14 commits. |

## Changelog

- `2026-08-13`: Created by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` as the successor of
  the sealed `STRUCTURED-EMISSION-EXPANSION`. Rule: `0062`.
