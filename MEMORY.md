# MEMORY — resume pointer (layer A; `bounded_snapshot`; overwrite-only; two sections, four fields ≤ 384 B, preamble ≤ 1,536 B ⇒ `0070`, `0092`)

## How to resume
- Read `README.md`, then `MEMORY_ARCHITECTURE.md`, then `SESSION_BOOTSTRAP.md` for the tiered read.
- Work is task-tree tracked under `docs/tasks/`; index `docs/TASK_TREE.md`. Commit per `COMMIT.md` with the leaf id in the subject.
- **Everything else belongs in another layer, and `scripts/check_memory_architecture.sh` names which one at the moment you try** ⇒ [`0070`](docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md), [`0092`](docs/decisions/0092-a-closed-section-set-bounds-the-count-of-parts-never-the-size-of-one.md).

## Current state (OVERWRITE this block; do not append history — that is git + the task trees)
- active_work_unit: **`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`** → frontier **`.3a`** at order `2` (`.43` done: layer A's preamble is asserted). **ONE unit, never a roster** ⇒ [`0050`](docs/decisions/0050-resume-pointer-holds-one-work-unit-not-a-roster.md).
- next_action: **ONE action, never a queue** — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3a`: RULE what a **part** is for a `maintained_reference` singleton, across the **fourteen** surfaces that leaf owns, per surface and from each surface's own contract.
- in_flight_uncommitted: none. The owner's `2026-08-17` push-monitoring directive is routed ⇒ [`0041`](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(g) and executed at **`COMMIT.md` step 11**; it binds the next push, and none is due.
- blockers: none of this tree's own. `TASK-LEAF-COMMIT-SHADOW.2` stays stated where owned ⇒ [`0065`](docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md) §(d).
