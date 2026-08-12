# MEMORY - resume pointer (layer A; lifecycle `bounded_snapshot`; overwrite-only, <= 50 lines / 6,144 B)

## How to resume
- Read `README.md`, then `MEMORY_ARCHITECTURE.md`.
- Work is task-tree tracked under `docs/tasks/`; index: `docs/TASK_TREE.md`.
- Durable cross-task facts live in `docs/decisions/`.
- Question-keyed retrieval facts are indexed in `KNOWLEDGE_MAP.md`.
- Commit completed leaves per `COMMIT.md`; include the leaf id in the subject.
- **Where you are in history is DERIVED, never written here:** `git log -1 --oneline` for HEAD, `git log --oneline` for what preceded it, `ls docs/decisions/` for the decision set. A hand-copied `latest_commit` is **stale on arrival** — it can only name the commit *before* the one that writes it ⇒ `0051`.

## Current state (OVERWRITE this block; do not append history — that is git + the task trees)
- active_work_unit: **`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`** → frontier **`.10c2`** (`.10c1` rescoped the index probe's floor to the table, `.10c1a` pinned its control's baseline, `.10d` declared the seal's descriptor; `CI-GATE-HEALTH` has **no executable leaf left**, `.6` waiting on a push the 250-cadence has not produced and none is requested ⇒ `0041` §(d)). **ONE unit, never a roster** per `MEMORY_ARCHITECTURE.md` §6; the roster of every `active` tree is [`docs/TASK_TREE.md`](docs/TASK_TREE.md)'s job ⇒ `0050`.
- next_action: **ONE action, never a queue** — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c2`: restore the row contract on the **17 live rows weighing 131,194 B** (index **152,682 B** vs a **17,280 B** target; worst line **39,591 B**, the whole max-line debt). One row, one frontier; the per-leaf journal returns to its own tree file. **The duplicate proof is already measured** — 1.9 % own-tree, 0.1 % tracked, **0 identifiers** — inheriting its upper-bound limit. Then lower the baseline and let the ceiling ratchet. Cross-tree order is `docs/TASK_TREE.md`'s first `active` row (§PNT Selection Rules) ⇒ `0051`.
- in_flight_uncommitted: none. **`.cache/local-references/` is NEVER tracked** ⇒ `0043`. **Never pipe a verification command** — a `PreToolUse` hook blocks it, `git commit`/`git push` included. **Commit with `scripts/commit_slice.sh`**, never a hand-sequenced commit-then-truncate (`UNGATED-PRACTICE-AUDIT.3`/`.4`).
- blockers: none, but **this file has <100 B under its own cap** and one ordinary update measures 1,860 B ⇒ `.13`. Gotchas are **cards, not summaries** — retrieve by *question* from `KNOWLEDGE_MAP.md`; enumerate with `grep -l 'gotcha' docs/knowledge/*.md` (a **derivation**, `0033`). **Adding here requires routing, not appending**: *move content down, do not trim prose*.

## Standing directives (owner-set; violating these is worse than not shipping)
- **They are RECORDED, not summarised here.** Read both before acting: [`docs/decisions/0041`](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) — *a defect is only handled if a task-tree owns it* · *decide, don't ask* · *`~/Documents/github` is owner-owned*; and [`docs/decisions/0031`](docs/decisions/0031-ssd-volume-exclusivity.md) — *never rewrite history* · *the SSD is the only project volume* · *shared means shared* · *harness runtime files belong to the harness*.
- **Why a pointer and not a copy:** this file is layer **A** — *overwritten* on every update with a hard cap (`MEMORY_ARCHITECTURE.md` §3/§6) — so a directive stored here is queued for deletion, which is precisely what directive one warns about. 13 citations in 9 decision records used to point here; they cite by **owner + date**, so they now resolve to `0041`/`0031` unchanged.

## Operating gotchas (earned the hard way — do not relearn)
- **They are RECORDED as Knowledge Map fact cards, not summarised here.** Retrieve by *question* from [`KNOWLEDGE_MAP.md`](KNOWLEDGE_MAP.md); enumerate with `grep -l 'gotcha' docs/knowledge/*.md` — a **derivation**, deliberately not a list, since a hand-kept list of card names is the exact shadow [`0033`](docs/decisions/0033-shadow-enumeration-classification.md) repairs by deletion.
- **Search before you act.** A card exists because someone already paid for the lesson; re-deriving it from source is the archaeology the map exists to eliminate.

## Lane invariants (all lanes)
- **Recorded in layer C and the book, not here.** Rules-first / valid-by-construction / no generate-then-filter → [`book/src/by-construction.md`](book/src/by-construction.md) + [`algorithm.md`](book/src/algorithm.md). No retirement (`feedback_never_retire_strategies`) and one mechanism never two (`feedback_full_factorization`) → decisions [`0006`](docs/decisions/0006-signoff-automation-first-increment.md)/[`0007`](docs/decisions/0007-identity-deepening-first-extension.md). Opt-in + MCP-invocable + queryable, CLI-as-shim, API for agents → [`0017`](docs/decisions/0017-api-first-everything-mcp-accessible.md). SCHEMA-DERIVED / no shadow simulator → [`0004`](docs/decisions/0004-artifact-lane-separation.md)/[`0011`](docs/decisions/0011-semantic-introspection-derived-query-surface.md). Book must not drift (`feedback_book_doctrine`) → `COMMIT.md` §9. Every doctrine mechanically gated → [`0026`](docs/decisions/0026-doctrine-enforcement-adoption.md) + [[doctrine-enforcement]].
- **Default-off + byte-identical wherever output could change; `tests/snapshots.rs` untouched by default.** Kept here: it is the precondition every code leaf is checked against before it starts.

## Validation policy
- **Recorded in decision [`0003`](docs/decisions/0003-resource-safe-validation.md)** — heavy builds run under `scripts/ram_guard.sh --threshold 90 --log .cache/run.log -- <cmd>` (note the `--`; its last line is the REAL status, and `--log` keeps the transcript), stop above 90 % RAM and record it as an *environment* stop not a product failure; workflow/memory/retrieval doc leaves may use focused functional checks, a full `cargo test` not being required for them per owner instruction.
