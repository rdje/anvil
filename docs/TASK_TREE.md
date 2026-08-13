# Repo-Local Task Tree Workflow

This document defines the repo-local task-tree workflow used by ANVIL. It is
intentionally portable: the workflow was lifted from FSMGen's
`docs/TASK_TREE.md` and adapted to ANVIL's existing live-doc set.

For the portable, project-agnostic setup guide, read
[docs/TASK_TREE_README.md](TASK_TREE_README.md).

## Purpose

Use a task tree when a top-level task is too broad to finish safely as one
signoff-level slice, or when a task is expected to discover subtasks and
sub-subtasks over time.

The goal is not to create a second roadmap. `ROADMAP.md` states the high-level
phase direction. A task tree owns the recursive breakdown, current frontier,
acceptance criteria, blockers, decisions, validation, and completion evidence
for one top-level task.

## ANVIL Adoption Scope

**Doctrine (2026-05-17, non-negotiable, owner directive):** it is
**strictly forbidden to make any code change without it being
task-tree tracked or task-tree owned first.** Task-tree ownership
demonstrably improved code review and code quality over the earlier
ad-hoc/linear cadence, so it is now the mandatory mode of work for all
code — no compromise, no exceptions.

- **Code change ⇒ a task-tree leaf must own it, *before* the edit.**
  "Code" means anything that changes program/generator behaviour or
  generated RTL: `src/`, `tests/`, `examples/`, build/codegen logic,
  `Cargo` manifests that alter behaviour. If no tree/leaf covers the
  change, create or extend one (`docs/tasks/<TREE>.md` + a
  `docs/TASK_TREE.md` row) and name the owning leaf first. The leaf ID
  goes in the commit subject / first body line (`COMMIT.md` task-tree
  rules).
- **Exempt (no tree required):** pure-docs / live-doc / mdBook edits,
  workflow-config tweaks, and recording doctrine itself. These are not
  code changes. They still follow the standard `COMMIT.md` checklist.
- **`rN` is *not* retired** — it survives only as the optional
  within-leaf slice cadence *inside* a task tree (as the closed
  `HIERARCHY-AWARE-IDENTITY` leaves landed as r85/r86/r87). A bare
  `rN` slice that no task-tree leaf owns is no longer a legal way to
  land a code change.
- **Do not migrate finished work** retroactively. Closed `rN` slices
  stay where they are; the mandate is forward-going.

**Project-wide tracking directive (2026-05-16):** by explicit owner
directive, *every remaining roadmap phase* now has a registered
top-level task tree (`PHASE-4-HIERARCHY`, `PHASE-5-PARAMETERIZATION`,
`PHASE-5B-AGGREGATES`, `PHASE-6-ADVANCED-MOTIFS`,
`PHASE-7-ORACLE-MICRODESIGN`, `PHASE-8-FRONTEND-ACCEPT`,
`PHASE-9-MULTI-ARTIFACT-UMBRELLA`) so the whole roadmap is trackable
through task trees. This **does not retire `rN`**: `rN` remains the
within-leaf slice cadence. Each phase tree owns the sub-objective
decomposition, frontier, blockers, and completion evidence; individual
linear coverage slices inside a leaf still land under the `rN` naming, with
their record in the tree file and the commit message, exactly as the closed
`HIERARCHY-AWARE-IDENTITY` tree's leaves landed as r85/r86/r87. (`CHANGES.md`
was the second half of that pair until decision
[`0053`](decisions/0053-changes-md-retirement.md) retired it.) Closed
`rN` slices are still not migrated retroactively.

> **Evidence-bank citations in `docs/tasks/*.md`.** The verification logs below and in every
> tree file cite banks by a bare `anvil-<name>`. Those name the **run**, not a directory you
> can open: banks predating decision [`0030`](decisions/0030-durable-closure-evidence-citations.md)
> lived under the OS temp dir and are gone, and are listed as historical breadcrumbs in
> [`docs/evidence/INVENTORY.md`](evidence/INVENTORY.md) §1. Task files are **layer-B history**
> (`MEMORY_ARCHITECTURE.md` §3) and are not retro-edited, so this one note covers all of them;
> re-verify a claim by re-running its named gate command at the commit it was made.
> Banks recorded since `0030` carry a committed digest in [`docs/evidence/`](evidence/README.md).

## Active Task Trees

**This table holds OPEN trees only** — one row per tree, one frontier. A row leaves when its tree reaches a terminal status (`done` / `closed`); the 70 rows that had accumulated here were
sealed at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` under [docs/archive/task-tree-index-closed-rows.md](archive/task-tree-index-closed-rows.md), which
retains the pre-seal index exactly. `deferred` is **not** terminal: a parked tree still has unfinished work, so its row stays.<br><br>
**THE ROW CONTRACT — five cells, each holding ONE value.** *Tree* is the tree id; *Status* and *Roadmap lane* are the owning file's own `- Status:` / `- Roadmap lane:` fields; *File* is the link to it;
and **Current frontier is the leaf that is NEXT**, plus at most one clause saying why. A completion log, a verification digest or a per-leaf journal belongs to that file's `## Current Frontier`, `## Verification Log` and `## Decisions` sections — and to `git log` — never to a cell here.
Budget **384 B per row** ([`0042`](decisions/0042-task-tree-index-is-a-mixed-surface.md) classified the mixture, `.4b1` derived the number, `.10c2` restored the contract).

**Completeness contract.** This table is the live window; the complete member list is
[`TASK_TREE_INDEX.md`](TASK_TREE_INDEX.md) — every tree's status, lane, node count and locator,
plus the node-id domain commit subjects resolve in. **Generated** by `scripts/gen_task_index.py`,
held at exact parity with `docs/tasks/` by `ENUMERATION-PARITY`, so it cannot fall behind. Why a
generated copy rather than [`0033`](decisions/0033-shadow-enumeration-classification.md)'s
repair-by-deletion: that domain must **outlive** a sealed member (`.16b1`, [`0058`](decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

| Tree | Status | Roadmap lane | Current frontier | File |
| --- | --- | --- | --- | --- |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` | `active` | Workflow / doctrine adoption — live-document containment | **`.16b3` next** — the per-part debt `.16b2` left ⇒ [`0060`](decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md). | [tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md](tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md) |
| `WORK-UNIT-ID-DOMAIN-GAP` | `proposed` | Workflow / gate quality — the work-unit id join key | **`.1` next** — a registration commit can only mint an unresolvable id. | [tasks/WORK-UNIT-ID-DOMAIN-GAP.md](tasks/WORK-UNIT-ID-DOMAIN-GAP.md) |
| `CI-GATE-HEALTH` | `active` | Workflow / gate quality — the E4 backstop | **`.6` only, and it cannot be executed** — it waits for the cadence's next push (`0041` §(d)); none is requested, and `0057` records this leaf as the E4 limit in miniature. | [docs/tasks/CI-GATE-HEALTH.md](tasks/CI-GATE-HEALTH.md) |
| `NEGATIVE-CONTROL-MODE-FIDELITY` | `active` | Workflow / gate quality | **`.1` next** — fix `negative_control.sh` at *apply* as well as *restore*, proved on an executable carrier; `.2` then decides the hook question. | [docs/tasks/NEGATIVE-CONTROL-MODE-FIDELITY.md](tasks/NEGATIVE-CONTROL-MODE-FIDELITY.md) |
| `BOOTSTRAP-READ-CONTRACT` | `active` | Workflow / gate quality — session recovery | **`.3` next** — reconcile the second read contract: the six harness pointers mandate a different 7-item list. `.2` (what watches it) stays last. | [docs/tasks/BOOTSTRAP-READ-CONTRACT.md](tasks/BOOTSTRAP-READ-CONTRACT.md) |
| `TASK-LEAF-COMMIT-SHADOW` | `active` | Live-doc hygiene / task-tree record integrity | **`.1` next** — prove the `git log --grep` derivation is total and state its residue, before `.2` edits 82 files. | [docs/tasks/TASK-LEAF-COMMIT-SHADOW.md](tasks/TASK-LEAF-COMMIT-SHADOW.md) |
| `BOOK-PARAGRAPH-BLOBS` | `active` | Live-doc hygiene / book fidelity | **`.2` next** — decide what, if anything, watches paragraph size, against `.3c`'s fully repaired baseline. | [docs/tasks/BOOK-PARAGRAPH-BLOBS.md](tasks/BOOK-PARAGRAPH-BLOBS.md) |
| `OVERFLOW-DESTINATION-INSTRUMENTATION` | `deferred` | Live-doc hygiene / doctrine-policy completeness | **`.4` next** — carry the corrected rule into the portable policy. `.9` **superseded** by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c2`, which executed it. | [docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md](tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md) |
| `UNGATED-PRACTICE-AUDIT` | `active` | Workflow / gate quality | **`.9` next** — a `PreToolUse` hook plus a tracked case-table control for off-volume scratch; its design question is where agent-chosen scratch ends and the harness's own runtime files begin. | [docs/tasks/UNGATED-PRACTICE-AUDIT.md](tasks/UNGATED-PRACTICE-AUDIT.md) |
| `SIGNOFF-AUTOMATION-EXPANSION` | `active` | Quality — downstream signoff automation breadth | **None active** — the first increment is delivered; decision `0006` preserves higher-ceiling future leaves, each scoped as its own design+impl pair when the lane is picked. | [docs/tasks/SIGNOFF-AUTOMATION-EXPANSION.md](tasks/SIGNOFF-AUTOMATION-EXPANSION.md) |
| `IDENTITY-DEEPENING` | `active` | NodeId as identity / full-factorization deepening | **None active** — the cross-module sequential-equivalence sub-tree is closed; the deeper module-equivalence boundaries (memory / FSM / wrapper / retimed-state) are named, not-started leaves. | [docs/tasks/IDENTITY-DEEPENING.md](tasks/IDENTITY-DEEPENING.md) |
| `STRUCTURED-EMISSION-EXPANSION` | `active` | Capability / breadth — richer structured emission | **None active** — the ninth structured surface is delivered end-to-end; `.20+` (nested `generate`, `interface`/`modport`) are candidates, each picked on its own merits. | [docs/tasks/STRUCTURED-EMISSION-EXPANSION.md](tasks/STRUCTURED-EMISSION-EXPANSION.md) |
| `SEMANTIC-INTROSPECTION-EXPANSION` | `active` | Capability — deeper introspection surface | **None active** — fourteen derived queries delivered at introspection schema `1.27`; further kinds remain open-ended breadth, none retired. | [docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md](tasks/SEMANTIC-INTROSPECTION-EXPANSION.md) |
| `LOCAL-REFERENCE-CACHE` | `active` | Workflow / tooling — local LRM grounding | **None active** — `.1` landed the SV LRM cache; further reference caches would open as new `.N` leaves, and none is queued. | [docs/tasks/LOCAL-REFERENCE-CACHE.md](tasks/LOCAL-REFERENCE-CACHE.md) |
| `USABILITY-LANE-OWNERSHIP` | `active` | Workflow — task-tree ownership of the owner-directed usability/capability lanes | **None active** — `.1` registered the seven owner-directed lanes; those lanes are themselves the live frontiers, picked per PNT. | [docs/tasks/USABILITY-LANE-OWNERSHIP.md](tasks/USABILITY-LANE-OWNERSHIP.md) |
| `DOWNSTREAM-ADAPTER-EXPANSION` | `active` | Usability / breadth — more downstream tool reach (north star, idea 3) | **None active** — `.2` is complete (registry + catalog, `sv2v`, `slang`); `surelog`/UHDM and a generic commercial wrapper are open-ended `.2d+` picks. | [docs/tasks/DOWNSTREAM-ADAPTER-EXPANSION.md](tasks/DOWNSTREAM-ADAPTER-EXPANSION.md) |
| `KNOB-ERGONOMICS-AND-PRESETS` | `active` | Usability — knob ergonomics + presets + full API steerability (north star, idea 4) | **None active** — the lane API is complete (CLI promotion, `--profile` presets, shared resolver, MCP preset + knob-catalog surfaces); further picks are optional. | [docs/tasks/KNOB-ERGONOMICS-AND-PRESETS.md](tasks/KNOB-ERGONOMICS-AND-PRESETS.md) |
| `CI-PACKAGING-DISTRIBUTION` | `active` | Usability — drop-in CI packaging (north star, idea 5) | **None active** — `.2` is complete (release workflow + composite Action + docs); more targets, a Marketplace listing and an MCP-driven variant are optional `.N` picks. | [docs/tasks/CI-PACKAGING-DISTRIBUTION.md](tasks/CI-PACKAGING-DISTRIBUTION.md) |
| `CAPABILITY-BREADTH-EXPANSION` | `active` | Capability / breadth — high value-per-effort RTL surface additions (north star) | **None executable** — `.1` (SV up-opt breadth) is the last child, **deferred on evidence twice**: its candidates pass at every tool mode, with no down-gating teeth. | [docs/tasks/CAPABILITY-BREADTH-EXPANSION.md](tasks/CAPABILITY-BREADTH-EXPANSION.md) |

## Directory Layout

```text
docs/TASK_TREE.md
docs/TASK_TREE_README.md
docs/tasks/
  TEMPLATE.md
  <TREE>.md
```

`docs/TASK_TREE.md` is the workflow and active-tree index.
Each top-level task owns one file in `docs/tasks/`.
`docs/tasks/TEMPLATE.md` is copied when creating a new top-level tree.

## Definitions

- Task tree: the recursive decomposition of one top-level task.
- Node: one item in that tree.
- Container node: a node with children. It is not directly executable.
- Leaf node: a node with no children. It is the only unit PNT may implement.
- Current frontier: the ordered set of leaf nodes that are eligible to be
  picked next.
- Slice: one completed leaf task plus its tests, docs, live-doc updates, and
  commit workflow.
- Evidence: the validation output, changed-doc summary, and git commit subject
  that prove a leaf was completed.

## ID Rules

Each task tree has a stable top-level ID.

```text
<TREE>
<TREE>.1
<TREE>.1.1
<TREE>.1.1.1
```

Rules:

- `<TREE>` uses uppercase letters, digits, and hyphens.
- Child IDs append dot-separated positive integers.
- IDs are permanent once published.
- Never renumber closed nodes.
- If a new ordering is needed, add new IDs and mark old nodes `superseded` or
  `deferred` with a reason.
- A commit that completes a task-tree leaf must identify the leaf ID in the
  commit subject or in the first body line.

## Status Vocabulary

Use only these statuses.

| Status | Meaning |
| --- | --- |
| `proposed` | Captured but not yet accepted into the active tree. |
| `active` | The top-level tree is open, or a container has unfinished children. |
| `pending` | Ready to be selected once it reaches the current frontier. |
| `in_progress` | Currently being implemented in the worktree. |
| `blocked` | Cannot proceed without a named blocker and unblock condition. |
| `done` | Completed, validated, documented, and committed. |
| `deferred` | Deliberately postponed with an explicit consequence. |
| `superseded` | Replaced by another node, with the replacement ID named. |

## Required Task File Sections

Every top-level task file must contain:

- Metadata: tree ID, status, roadmap lane, created date, last updated date.
- Goal: the user-visible or project-visible outcome.
- Non-goals: what this tree deliberately does not try to solve.
- Acceptance criteria: concrete conditions that close the top-level task.
- Task tree: all known nodes, with status and short result intent.
- Current frontier: ordered leaf nodes that PNT may select next.
- Decisions: accepted technical decisions and their rationale.
- Open questions: unresolved questions that do not block the whole tree yet.
- Blockers: blockers with unblock conditions.
- Verification log: checks run for completed leaves.
- Commit log: leaf IDs mapped to completion commit subjects.
- Changelog: dated edits to the tree itself.

## Node Rules

Every node must be one of these two shapes.

Container node:

```text
- ID: <TREE>.<n>
  Status: active
  Goal: ...
  Children: <TREE>.<n>.1, <TREE>.<n>.2
```

Leaf node:

```text
- ID: <TREE>.<n>
  Status: pending
  Goal: ...
  Acceptance: ...
  Verification: pending
  Commit: pending
```

A node with children must not be marked `done` until every child is `done`,
`deferred`, or `superseded`, and every non-`done` child has a recorded reason.

## Current Frontier Rules

The current frontier is the only list PNT uses when selecting work from a task
tree.

Rules:

- The frontier contains only leaf nodes.
- The frontier is ordered by intended priority.
- A container never appears in the frontier.
- A blocked node stays out of the frontier until unblocked.
- When a leaf is split, remove that leaf from the frontier, mark it `active`,
  add children, and place the first executable child or children in the
  frontier.
- When a leaf completes, remove it from the frontier and add the next eligible
  leaf or leaves.

## PNT Selection Rules

When PNT is asked to continue and at least one active task tree exists:

1. Read `docs/TASK_TREE.md`.
2. Read the active task file named in the `Active Task Trees` table.
3. Pick the first eligible leaf in that file's `Current Frontier`.
4. Implement only that leaf.
5. If the leaf is too broad, split it before implementation and commit the
   tree update as the leaf's honest outcome.
6. Run the required validation for the leaf.
7. Update the task file, live docs, and roadmap if status changed.
8. Run the full commit workflow before selecting another leaf.

If several active trees exist, choose the first active tree in the table unless
the user names another tree or the roadmap status names a different immediate
lane.

When the user asks for PNT and **no** active task tree is appropriate (the
work is a linear `rN` coverage extension), continue on the `rN` convention —
do not invent a task tree just to satisfy this section.

## Splitting Rules

Split a node when any of these are true:

- It cannot be completed to signoff quality in one slice.
- It mixes design, implementation, diagnostics, tests, and docs in ways that
  can be reviewed independently.
- It hides an unresolved policy choice behind implementation wording.
- It would require touching unrelated ownership areas in one commit.
- It discovers a lower-level dependency that should be solved first.

Do not split merely to create vague placeholders. Every child must have a
clear goal and a way to verify completion.

## Completion Rules

A leaf is complete only when all of the following are true:

- Implementation or documentation work for that leaf is finished.
- Focused checks passed, and broader checks ran when warranted (see
  `COMMIT.md` for the full pre-commit checklist).
- The owning task file records the result, validation, and commit subject.
- `MEMORY.md` and the other live docs listed in `COMMIT.md` are updated when
  the leaf changes project state.
- The commit workflow in `COMMIT.md` has completed.
- `git_message_brief.txt` has been cleared after commit.

Commit hashes are intentionally not required inside the same task-file update:
the final hash cannot be known until after the commit exists. The stable
join key is the leaf ID in the commit subject or first body line. Later status
refreshes may backfill hashes if useful.

## Blocker Rules

A blocked node must record:

- the exact blocker,
- why it blocks the node,
- the unblock condition,
- and the next task that should run instead, if any.

Do not leave a node as `blocked` only because it is large or unclear. Large or
unclear work should be split until a real blocker is visible.

## Relationship To Live Docs

The task tree is the detailed execution ledger.

- `ROADMAP.md` remains the canonical high-level phase status.
- `MEMORY.md` remains the recovery/handoff continuity log.
- `git log` is the chronological technical history. `CHANGES.md` was retired at
  decision [`0053`](decisions/0053-changes-md-retirement.md), which makes the
  tree file below the **only** live-doc record of what a slice built and
  verified — write the Verification Log accordingly.
- `DEVELOPMENT_NOTES.md` remains design rationale.
- `CODEBASE_ANALYSIS.md` remains the live workspace analysis.
- `USER_GUIDE.md` remains user-facing CLI/workflow reference.
- The mdBook (`book/src/*.md`) remains user-facing product/algorithm
  documentation.

Do not duplicate the whole task tree into those files. Link to the task tree
and summarize only the part that changes live project state. ANVIL's
`rN`-named slices stay recorded in the tree file and `MEMORY.md` as before —
task-tree adoption does not change how `rN` slices land.

## Commit Workflow Tie-In

When a commit completes a task-tree leaf, `COMMIT.md`'s checklist still
applies in full. The only additional rule is:

- The commit subject or first body line must include the leaf ID
  (e.g., `HIERARCHY-AWARE-IDENTITY.1`).
- The owning `docs/tasks/<TREE>.md` file must be updated in the same commit
  with the leaf's new status, verification log entry, and commit-log entry.

For commits that are **not** task-tree-managed (linear `rN` slices, isolated
doc edits, workflow tweaks), no leaf ID is required.

## Copying This Workflow To Another Project

The detailed project-adoption checklist lives in
[docs/TASK_TREE_README.md](TASK_TREE_README.md).
