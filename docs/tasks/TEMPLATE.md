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

**The commit that registers this tree carries the subject `<TREE-ID>.0 — …` and declares the
`.0` node below in the same commit** — segment `0` is reserved for the registration event
([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md)
§(a)). Skipping the node does not merely leave a gap: `scripts/live_doc_inventory.py
--authority` is a gate leg, so a subject naming an id that resolves against nothing **fails the
commit that mints it**.

- ID: `<TREE-ID>`
  Status: `active`
  Goal: `<top-level goal>`
  Children: `<TREE-ID>.0`, `<TREE-ID>.1`

- ID: `<TREE-ID>.0`
  Status: `done`
  Goal: `Register this tree: <what the finding is, and why it needs its own tree>.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row.`
  Verification: `<registered, and where the finding it comes from is recorded>`
  Commit: `<TREE-ID>.0 — <subject>`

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
