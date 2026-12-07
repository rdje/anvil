# NOTHING-LEFT-HANGING: every unfinished thing the records name has an owner, or a reason it needs none

## Metadata

- Tree ID: `NOTHING-LEFT-HANGING`
- Status: `active`
- Roadmap lane: `Quality / record integrity`
- Created: `2026-11-06`
- Last updated: `2026-12-07`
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
  Status: `done`
  Goal: `A census with definitions, denominators and a classification.`
  Acceptance: `scripts/hanging_item_census.py over docs/tasks and docs/decisions. Define each class and test the patterns against constructed cases first. Separate an item naming a leaf from one that does not, and read a sample by hand to state the precision. Report per tree, heaviest first. Include Open Questions sections and the Honest limits sections of 25 decisions, which the first count left out.`
  Verification: `python3 -B scripts/hanging_item_census.py --self-test passed 13/13. The baseline at 57360955 read 118 task records, 145 numbered decisions and 1,423 declared leaves. It found 1,897 candidate blocks: 1,455 prose, 322 from Open Questions and 120 from Honest limits in 29 decisions. The scan found 137 blocks with nonterminal leaf references, 683 with terminal references, 46 with unresolved references and 1,031 with no explicit leaf reference. These are counts of blocks, so a leaf can appear more than once. Manual sample at the eight midpoint positions in each source group after sorting by path and line: 2/8 prose, 4/8 Open Questions and 2/8 Honest limits named a concrete action or unanswered question on their own terms. That is 8/24 in this sample, without checking whether later work resolved the historical items. The remainder includes unchanged-output notes, measurements, answered questions and scope limits. Use this census for triage and verify each claimed disposition against current evidence.`
  Commit: `NOTHING-LEFT-HANGING.1 — measure unfinished-record candidates`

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
| `2026-12-07` | `.1` | `python3 -B scripts/hanging_item_census.py --self-test` and `--revision 57360955 --json`. | 13 controls passed. 1,897 candidates in 263 records. Eight of 24 sampled blocks identify a concrete action or question. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `NOTHING-LEFT-HANGING.1 — measure unfinished-record candidates` | Add a repeatable census and bounded manual measurement as the input to triage. |

## Changelog

- `2026-11-06`: Created from the owner's directive.
