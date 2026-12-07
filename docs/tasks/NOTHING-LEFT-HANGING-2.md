# NOTHING-LEFT-HANGING-2 — continue the unfinished-record review

## Metadata

- Tree ID: `NOTHING-LEFT-HANGING-2`
- Status: `active`
- Continues: `NOTHING-LEFT-HANGING`
- Roadmap lane: Quality / record integrity
- Created: `2026-12-07`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Continue the review of baseline `57360955` until each remaining candidate has
a resolution, an owner, or a recorded reason. Keep the 968 dispositions and
the work-unit IDs in [the predecessor](NOTHING-LEFT-HANGING.md) available by
lookup. Its frontier records the state at the seal.

## Non-Goals

- Renumbering prior task IDs or rewriting their dispositions.
- Expanding deferred governance work ahead of the census and product fixes.

## Acceptance Criteria

- Reconcile against the fixed baseline using every part that contains review
  tables. Preserve previously reviewed locators and their evidence.
- Track reproduced defects in their owning task and verify corrections.
- Keep the book, task index, and resume pointer aligned with the live frontier.

## Task Tree

- ID: `NOTHING-LEFT-HANGING-2`
  Status: `active`
  Goal: `Continue the unfinished-record strategy.`
  Children: `.0`, `.1`, `.3`, `.4`, `.5`

- ID: `NOTHING-LEFT-HANGING-2.0`
  Status: `done`
  Goal: `Register the continuation and carry the live frontier across.`
  Acceptance: `Continue NOTHING-LEFT-HANGING.2bk. Prove the next review cannot fit, preserve the predecessor records, and retain every live or deferred obligation.`
  Verification: `The predecessor has 237 bytes available under the 262,144-byte read reference. Decision 0044 has fourteen outstanding rows. Its source marker and minimum valid table alone need 375 bytes. The two parts carry reciprocal metadata and the live task index points here. The census over the predecessor retains 968 reviewed and 929 remaining at baseline 57360955, with decision 0044 line 54 next.`
  Commit: `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part`

- ID: `NOTHING-LEFT-HANGING-2.1`
  Status: `active`
  Goal: `Continue the dispositions under NOTHING-LEFT-HANGING.2.`
  Children: `.1a`

- ID: `NOTHING-LEFT-HANGING-2.1a`
  Status: `pending`
  Goal: `Review the recorded direct case-qualifier decisions.`
  Acceptance: `Review the fourteen remaining candidates in decision 0044 at baseline 57360955, starting at line 54. Trace the delivered behavior and subsequent rulings, verify the live entry point with focused checks, and reconcile dispositions across both parts.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.3`
  Status: `pending`
  Goal: `Continue NOTHING-LEFT-HANGING.3 after the product queue.`
  Acceptance: `Carry the original scope and controls cited in the predecessor.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.4`
  Status: `pending`
  Goal: `Continue the status agreement review in NOTHING-LEFT-HANGING.4.`
  Acceptance: `Carry the original status checks and recorded instances cited in the predecessor.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.5`
  Status: `deferred`
  Goal: `Continue the Rustdoc correction in NOTHING-LEFT-HANGING.2bl.`
  Acceptance: `Carry the correction at the next IR source slice or after publication.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `NOTHING-LEFT-HANGING-2.1a` | `pending` | Review decision 0044 at baseline line 54. |
| 3 | `NOTHING-LEFT-HANGING-2.3` | `pending` | Carry the preventive check after the current product queue. |
| 4 | `NOTHING-LEFT-HANGING-2.4` | `pending` | Reconcile recorded leaf statuses and actual completion. |
| — | `NOTHING-LEFT-HANGING-2.5` | `deferred` | Update the stale Rustdoc at the next IR source slice or after publication. |

## Decisions

- `2026-12-07`: Apply the read-path limit in decision `0102` to the projected
  next review. Preserve the predecessor's recorded frontier and adopt by ID
  under decision `0064`.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.0` | Measure the next table, compare the predecessor, and reconcile the census and frontier. | The recorded locators and dispositions are intact. The successor owns the next review. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` | `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part` | Register the successor and carry open and deferred work across. |

## Changelog

- `2026-12-07`: Created the successor and adopted the predecessor's live work.
