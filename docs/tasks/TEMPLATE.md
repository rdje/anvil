# <TREE-ID>: <Task Title>

## Metadata

- Tree ID: `<TREE-ID>`
- Status: `proposed`
- Roadmap lane: `<Rj or local lane>`
- Created: `YYYY-MM-DD`
- Last updated: `YYYY-MM-DD`
- Owner: repo-local workflow

**After a rollover only** — the `sealed` status of `docs/TASK_TREE.md`'s *Status Vocabulary*,
ruled at [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md).
A sealed tree's Metadata also carries a `- Sealed:` field (the date and the boundary) and a
`- Successor:` field (the successor's tree id, the predecessor's id with an incremented `-N`
suffix); the successor's Metadata carries `- Continues:` naming the predecessor. Both
directions are held against `docs/TASK_TREE_INDEX.md`'s `Continuation` column at exact parity
by `ENUMERATION-PARITY`, so a link written in only one direction fails the commit. A rollover
changes **no node status**: node records are landed layer-B history.

## Goal

State the exact outcome this top-level task must deliver.

## Non-Goals

- State what this task deliberately does not solve.

## Acceptance Criteria

- The behavior, documentation, or infrastructure outcome is implemented.
- Focused validation passes.
- Broader validation runs when the blast radius warrants it.
- Live docs and roadmap status are updated where project state changed.
- Each completed leaf is committed through `COMMIT.md`.

## Task Tree

- ID: `<TREE-ID>`
  Status: `active`
  Goal: `<top-level goal>`
  Children: `<TREE-ID>.1`

- ID: `<TREE-ID>.1`
  Status: `pending`
  Goal: `<first executable leaf>`
  Acceptance: `<what proves this leaf is done>`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `<TREE-ID>.1` | `pending` | `<reason>` |

## Decisions

- `YYYY-MM-DD`: `<decision and rationale>`

## Open Questions

- `<question, owner, and why it does or does not block the frontier>`

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `YYYY-MM-DD` | `<TREE-ID>.1` | `pending` | `pending` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `<TREE-ID>.1` | `pending` | `pending` |

## Changelog

- `YYYY-MM-DD`: Created task tree.
