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

**Project-wide tracking directive (2026-05-16):** by explicit owner directive,
*every remaining roadmap phase* has a registered top-level task tree, so the
whole roadmap is trackable through task trees. Each phase tree owns the
sub-objective decomposition, frontier, blockers and completion evidence. The
tree set is not listed here — it is [`TASK_TREE_INDEX.md`](TASK_TREE_INDEX.md),
generated and held at exact parity with `docs/tasks/` by `ENUMERATION-PARITY`;
the `rN` clauses are the two bullets above.

> **A bare `anvil-<name>` in a tree file names a RUN, not a directory you can open.** Task
> files are layer-B history and are not retro-edited, so the citations stay as written;
> [`docs/evidence/INVENTORY.md`](evidence/INVENTORY.md) §1 classifies every one and states
> how to re-verify a claim backed by it.

## Active Task Trees

**This table holds OPEN trees only** — one row per tree, one frontier. A row leaves when its tree reaches a terminal status (`done`/`closed`/`sealed`); the 70 rows that had accumulated here were
sealed at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` under [docs/archive/task-tree-index-closed-rows.md](archive/task-tree-index-closed-rows.md), which
retains the pre-seal index exactly. `deferred` is **not** terminal: a parked tree still has unfinished work, so its row stays.<br><br>
**THE ROW CONTRACT — TWO cells, each holding ONE value.** *Tree* is the tree id, and **Current frontier is the leaf that is NEXT**, plus at most one clause saying why.
**It was five until `-2.27`** ⇒ [`0069`](decisions/0069-a-standard-and-a-view-under-one-cap.md): *Status* / *Roadmap lane* / *File* are held at exact parity in the generated [`TASK_TREE_INDEX.md`](TASK_TREE_INDEX.md), so they were a `0033` shadow. The **ORDER** is this table's only unique content — `## PNT Selection Rules` reads it.
Budget **384 B per row** ([`0042`](decisions/0042-task-tree-index-is-a-mixed-surface.md) classified the mixture, `.4b1` derived the number, `.10c2` restored the contract).

**Completeness contract.** This table is the live window; the complete member list is [`TASK_TREE_INDEX.md`](TASK_TREE_INDEX.md) — every tree's status, lane, node count and locator,
plus the node-id domain commit subjects resolve in. **Generated** by `scripts/gen_task_index.py`,
held at exact parity with `docs/tasks/` by `ENUMERATION-PARITY`, so it cannot fall behind. Why a
generated copy rather than [`0033`](decisions/0033-shadow-enumeration-classification.md)'s
repair-by-deletion: that domain must **outlive** a sealed member (`.16b1`, [`0058`](decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

| Tree | Current frontier |
| --- | --- |
| `BOOK-EXPLAINS-ITSELF` | **`.2` next** — the ratchet, defining the count before pinning it. `.1` landed `2026-11-06`: decision `0128` and one repaired chapter, 10 citations to 0, and two context-free readers found defects no gate could see. |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5` | **None active** — `.69` closed `2026-08-31`: **13 of 20** partitioned collections bind on an axis `--debt` does not report; report-only adopted, a per-part warning milestone **refused**, no ceiling raised. The cap holds — reopening needs a **registered** check to go RED. |
| `CI-GATE-HEALTH` | **None active** — `.26` landed `2026-08-31`: `TREE-FORMATTED` is the **14th** doctrine, scope-aware, control **11/11**. `.25`'s predicted **1.8 %** driver cost proved **not observable** (14 doctrines median 21.51 s against 13 at 22.26 s). |
| `MCP-ARTIFACT-URI-RESOLUTION` | **None active** — `.1` closed: five mint sites became one the resolver's constants come from, `schema_version` unmoved ([`0121`](decisions/0121-a-published-pointer-is-proved-by-following-it.md)), and a test now **follows** a published URI. |
| `CLAIM-SHAPE-SHADOW-RUN` | **`.2` in progress** — rounds 1–3 captured, **0 adjudicated**, and the owner's trigger **arrived `2026-08-31`**, so they are now scoreable. `.2b1a` corrected 3 of 21 published claims on that same challenge; `.2b2` still needs a fresh executor. |
| `COVERAGE-WINDOW-MARGIN` | **`.1b` next** — measure the worst first-hit seed of the **23** existence windows, and only those. `.1a` landed `2026-08-31`: **56** sweeps over 4 files, ruled **23 with a margin · 28 without · 5 statistical**, criterion written first. |
| `VALIDATE-RULE-NEGATIVE-CONTROLS` | **`.1` next** — measure the class before sizing a remedy. Registered `2026-08-30` on a measured negative control: `src/ir/validate.rs`'s `casez` constant-pattern rule survives its own deletion with **805 lib tests green**. |
| `CONTROL-SURFACE-HEALTH` | **`.4` next** — the sweep classifies a crashed control as RED, so every other verdict is read through a reader that cannot tell BROKEN from FIRED. `.6` registered `2026-08-30`: three controls hand-roll a restore, one of them a fifth RED the sweep cannot see. |
| `DUMP-HOOK-SANDBOX-PARITY` | **`.2` next** — `.1` moved `src/ir/dedup.rs`'s dump into a process-scoped sandbox and made it **print the path**, copied from its already-correct sibling; population **1 of 54 → 0**. `.2` decides whether anything watches the class, with recorded acceptance admitted. |
| `REVERIFY-EXECUTABILITY` | **None active** — `.3b` ruled a gate *structurally* impossible and answered with a change-scoped `COMMIT.md` step ([`0117`](decisions/0117-a-published-command-is-re-run-when-its-card-is-staged.md)). **Not sealed:** its accepted limit is a live risk. |
| `INSTRUMENT-CATALOGUE-MEMBERSHIP` | **`.1` next** — classify the 15 orphans by reading them, before any remedy is sized. `ENUMERATION-PARITY` pair 11 holds the catalogue against **itself** in both directions, so nothing compares it to the instruments that exist. |
| `TASK-LEAF-COMMIT-SHADOW` | **`.1` next** — prove the `git log --grep` derivation is total and state its residue, before `.2` edits 82 files. |
| `OVERFLOW-DESTINATION-INSTRUMENTATION` | **`.4` next** — carry the corrected rule into the portable policy. `.9` **superseded** by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c2`, which executed it. |
| `UNGATED-PRACTICE-AUDIT` | **`.9` next** — a `PreToolUse` hook plus a tracked case-table control for off-volume scratch; its design question is where agent-chosen scratch ends and the harness's own runtime files begin. |
| `MCP-COMPLETENESS` | **`.2` next** — a census of the surface and a check that keeps `0017` true. `.1` closed `2026-11-06`: hostile requests now get `403`, `report_path` no longer opens any file, and 10 controls fire. A running tool still has no time limit. |
| `AGENT-APP-INTEGRATION` | **`.0` next** — a dated requirement matrix per host from primary sources. Local before remote, and no listing without the owner's say. |
| `TRUST-HARDENING` | **`.10b` next** — check generated IR between passes. `.10a` covers configs. `.9` ran slang and sv2v. `.68` separates tool deadlines from disagreements. `.7` measured 33 matched knob pairs. `.5` reports tool version drift. `.6` reserves downstream sweeps for final verification. `.4` pairs default RTL SAT and simulation. `.65` aligned caller validation, `.3` checked rewrite semantics, and `.64` fixed strict arithmetic aliases. `.46` repaired parent selectors, `.47` checked memory writes, and `.19` fixed flop controls. `.52` covers packed controls, `.51` localizes replays, and `.58` refreshes skipped equivalence on resume. `.55`–`.57` fixed wide operations. `.8d3` awaits operator review and `.50` awaits a host Yosys upgrade. |
| `NOTHING-LEFT-HANGING` | **`.1` next** — a census with definitions, to turn about 1,700 loose hits into a real number. |
| `CAPABILITY-PROPOSALS` | **`.1` next** — thirty-one proposals, none accepted yet, ordered by evidence, each with the experiment that decides it. Six need an owner ruling on a non-goal. |
| `SIGNOFF-AUTOMATION-EXPANSION` | **`.4f` next** — Xor's bound, left in a sentence with no owner. `.4j` closed `2026-11-06`: the warning census now runs its whole plan, and 402 of 440 runs finish with 0 warnings; the other 38 are `union soft`, which Yosys cannot parse. |
| `IDENTITY-DEEPENING` | **None active** — the cross-module sequential-equivalence sub-tree is closed; the deeper module-equivalence boundaries (memory / FSM / wrapper / retimed-state) are named, not-started leaves. |
| `STRUCTURED-EMISSION-EXPANSION-2` | **`.4f` next** — a pre-commit doctrine costed on its cheap cases only; `.4d` observed a **97.56 s** rebuild against a **21.48 s** driver. `.4e1a` closed: on an owner challenge, two `.4e` findings hold and the third's **reason** was false — the sweep is blind by its own **ordering**, not structurally, which makes it fixable. |
| `SEMANTIC-INTROSPECTION-EXPANSION` | **`.17` next** — all 14 query kinds are structural. What can an agent still not learn, and where does the ceiling sit? The owner rules on the ceiling. |
| `LOCAL-REFERENCE-CACHE` | **None active** — `.1` landed the SV LRM cache; further reference caches would open as new `.N` leaves, and none is queued. |
| `USABILITY-LANE-OWNERSHIP` | **None active** — `.1` registered the seven owner-directed lanes; those lanes are themselves the live frontiers, picked per PNT. |
| `DOWNSTREAM-ADAPTER-EXPANSION` | **None active** — `.2` is complete (registry + catalog, `sv2v`, `slang`); `surelog`/UHDM and a generic commercial wrapper are open-ended `.2d+` picks. |
| `KNOB-ERGONOMICS-AND-PRESETS` | **`.5` next** — can anything watch a published claim nothing re-reads? **Two** classes since the owner's `2026-08-30` ruling: one the binary falsified (`.4`), and a **causal** claim whose experiment does not discriminate (`0122` §(D)) — whose tell reads the **producer**, not the prose. |
| `CI-PACKAGING-DISTRIBUTION` | **None active** — `.2` is complete (release workflow + composite Action + docs); more targets, a Marketplace listing and an MCP-driven variant are optional `.N` picks. |
| `PHASE-4-HIERARCHY` | **None active** — `.4` closed `2026-08-15`: multi-clock promotion appended ports to children the planner had already bound. **1 of 96 → 0 of 96**. |
| `CAPABILITY-BREADTH-EXPANSION` | **`.7a` next** — flop forms, first among the constructs. `.6d` closed `2026-11-06`: every construct is ruled, 12 groups accepted in order under `.7`, and `.6e` keeps the inventory true. `.1` is superseded. |
| `YOSYS-ABC-COMPAT` | **`.4` deferred** — whether to report the ABC stall upstream is the owner's call. `.3` closed `2026-11-06`: temporary files stay with the run, and a killed Yosys takes `yosys-abc` with it. |
| `POLICY-SOURCE-SYNC` | **None active** — both bodies hash equal to their sources as of `2026-11-06`. `.3`, `.4` and `.5` own what the containment update newly obliges, deferred behind the product-first order. |
| `ARTIFACT-CLEANUP` | **`.3` pending** — migrate inherited outputs after product work. `.4` owns the pre-push history audit and repair. The daily cleanup is tracked in `docs/ARTIFACT_CLEANUP.md`. |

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
- Child IDs append dot-separated segments. A **segment is a digit followed by zero or
  more alphanumerics** — `.1`, `.66a`, `.3b3c2`, `.1b.6` are all ids this repository
  mints. A segment may **not** start with a letter, which is what stopped a filename
  (`MEMORY.md`) passing the commit-msg hook as a work-unit id
  ([`0106`](decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(b)).
- **Segment `0` is reserved for the event that REGISTERS the tree.** A registration
  commit's subject is `<TREE>.0 — …` and it declares that node in the same commit, so the
  id it names resolves. Before `0106` the hook required a dot-segment while the grammar
  admitted only positive integers and a registration had no leaf yet — the one subject
  that satisfied the hook was one the id domain could not contain.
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
| `sealed` | A tree, never a node: closed to new writes; its ids stay resolvable and a named successor continues it, **adopting** any node still open ([`0064`](decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)). |

## Required Task File Sections

Every top-level task file must contain:

- Metadata: tree ID, status, roadmap lane, created date, last updated date — that last
  field is a **date, overwritten in place and never grown** into a journal; landed ones
  stay ([`0063`](decisions/0063-a-one-value-field-is-not-a-completion-journal.md)).
- Goal: the user-visible or project-visible outcome.
- Non-goals: what this tree deliberately does not try to solve.
- Acceptance criteria: concrete conditions that close the top-level task.
- Task tree: all known nodes, with status and short result intent. **At least one**
  `- ID:` node — a file declaring none has no id its own commits can resolve
  against ([`0106`](decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(c)).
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
- the unblock condition, and on the node an `Unblocked-by:` field naming the record
  or leaf ids that discharge it,
- and the next task that should run instead, if any.

**Unblocking is an act** ([`0096`](decisions/0096-until-unblocked-names-an-actor.md)): the
change satisfying a blocker promotes the nodes it unblocks, in the same commit.
`scripts/frontier_integrity.py` fails a blocked node declaring no ids, or whose ids are all
satisfied.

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
