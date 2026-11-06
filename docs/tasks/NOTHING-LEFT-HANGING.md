# NOTHING-LEFT-HANGING: every unfinished thing the records name has an owner, or a reason it needs none

## Metadata

- Tree ID: `NOTHING-LEFT-HANGING`
- Status: `active`
- Roadmap lane: `Quality / record integrity`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (owner directive 2026-11-06, decision 0132)

## Goal

The owner: *"Every cases need to be handled properly and not left hanging."* And: *"do not lose anything, any idea, issues, task-tree own them to keep alive until you address them."*

Records are full of sentences that name something unfinished: `.4d`'s *"NOT DONE: Xor has the same looseness"*, a decision's *"Honest limits"*, an *"Open Questions"* entry. Each is a true statement that nothing will act on. **A crude count on `2026-11-06`, over 114 trees and 132 decisions, finds about 1,700 such sentences**, and 71 of 103 `Open Questions` sections are non-empty. Only a small share of those sentences name a leaf id.

**That count sizes the job and is not a count of defects.** The patterns are loose, and *residue* in particular has an unrelated governance meaning. Finding out how many are real is `.1`.

## Non-Goals

- **Not rewriting history.** Corrections stay additive (`0056`).
- **Not creating a leaf per sentence.** Many will resolve as already done or as not needing work, with the reason written down.

## Acceptance Criteria

- Every hit is classified: owned, resolved, not a real item, or owned by a new leaf.
- A new unowned item fails a check, with a control proving it can.

## Task Tree

- ID: `NOTHING-LEFT-HANGING`
  Status: `active`
  Goal: `every unfinished thing the records name has an owner, or a reason it needs none`
  Children: `NOTHING-LEFT-HANGING.1`, `NOTHING-LEFT-HANGING.2`, `NOTHING-LEFT-HANGING.3`, `NOTHING-LEFT-HANGING.4`

- ID: `NOTHING-LEFT-HANGING.1`
  Status: `pending`
  Goal: `A census with definitions, denominators and a classification.`
  Acceptance: `scripts/hanging_item_census.py over docs/tasks and docs/decisions. Define each class and test the patterns against constructed cases first. Separate an item naming a leaf from one that does not, and read a sample by hand to state the precision. Report per tree, heaviest first. Include Open Questions sections and the Honest limits sections of 25 decisions, which the first count left out.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.2`
  Status: `pending`
  Goal: `Triage: every real item gets an owner, a resolution, or a reason.`
  Acceptance: `Work through the census heaviest first. An item whose work already landed gets its pointer. An item needing work gets a leaf in the tree whose lane owns it. An item deliberately declined gets the reason. Corrections are additive. Report the count at each slice, and do not close until the census reads zero unclassified.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.3`
  Status: `pending`
  Goal: `A check so no new item hangs.`
  Acceptance: `A record sentence announcing unfinished work must name a leaf or give a reason. Decide the shape from the census precision, since a noisy gate gets ignored. Prove it with a negative control. Sequenced as governance work under 0041, after the product queue, unless the owner says otherwise.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.4`
  Status: `pending`
  Goal: `Find the leaves whose status disagrees with their own record.`
  Acceptance: `A scan reports KNOB-ERGONOMICS-AND-PRESETS.2, SEMANTIC-INTROSPECTION-EXPANSION.12b and .13b, and STRUCTURED-EMISSION-EXPANSION.10 as marked pending while a Result field says they are done, and the four presets KNOB-ERGONOMICS-AND-PRESETS.2 describes do ship. The opposite direction matters more: done with nothing behind it. Measure both over every tree, correct additively, and tell frontier_integrity.py about it if the shape is mechanical. A status that lies makes every count of open work wrong.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `NOTHING-LEFT-HANGING.1` | `pending` | It turns about 1,700 loose hits into a real number. |
| 2 | `NOTHING-LEFT-HANGING.2` | `pending` | The actual work of the directive. |
| 3 | `NOTHING-LEFT-HANGING.3` | `pending` | Without this, the count grows back. |
| 4 | `NOTHING-LEFT-HANGING.4` | `pending` | A status that lies makes every count of open work wrong. |

## Decisions

- `2026-11-06`: **Census before triage.** Reading 1,700 hits by hand with loose patterns would waste the effort.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |

## Changelog

- `2026-11-06`: Created from the owner's directive.
