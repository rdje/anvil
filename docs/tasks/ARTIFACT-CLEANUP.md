# ARTIFACT-CLEANUP: generated artifacts are cleaned about daily, and each deletion is proved safe

## Metadata

- Tree ID: `ARTIFACT-CLEANUP`
- Status: `active`
- Roadmap lane: `Workflow / artifact hygiene`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (opened on the owner's session-start directive)

## Goal

Generated artifacts do not pile up without bound. Sessions have no sense of elapsed time, so the
last cleanup's date lives in `docs/ARTIFACT_CLEANUP.md`: a session reads it at start-up and runs a
cleanup when that date is more than 24 hours old or the file is missing. Only deletions that are
100 % safe happen.

The file was missing when this tree opened, so no cleanup had ever been recorded.

## Non-Goals

- **Not disk-pressure relief.** The volume had 2.4 TB free when this opened. The aim is a bounded
  scratch surface, so `target/debug/deps`, the bulk of `target/`, stays out of scope.
- **Not a verdict on `.cache/scratch/`.** `scripts/untracked_producer_census.py` finds published
  claims citing scripts in there and says plainly that it is no cleanup instruction. Only logs leave
  that directory; deciding what else is safe to delete would need a measurement of its own.
- **Not the owner's checkouts.** Decision `0041` §(c) excludes `~/Documents/github` from every sweep.

## Acceptance Criteria

- `docs/ARTIFACT_CLEANUP.md` exists, holds only the latest run's date and one-line summary, and is
  overwritten by each run.
- Every deleted path belongs to a class with a stated reason its deletion cannot lose anything.
- Nothing git tracks, nothing a tracked file cites, and no store that is not scratch is deleted.

## Task Tree

- ID: `ARTIFACT-CLEANUP`
  Status: `active`
  Goal: `Generated artifacts are cleaned about daily, and every deletion is proved safe.`
  Children: `ARTIFACT-CLEANUP.0`, `ARTIFACT-CLEANUP.1`

- ID: `ARTIFACT-CLEANUP.0`
  Status: `done`
  Goal: `Register this tree on the owner's directive.`
  Acceptance: `The tree file and its docs/TASK_TREE.md row exist.`
  Verification: `DONE 2026-11-06. Registration only. docs/ARTIFACT_CLEANUP.md did not exist, which the directive treats as a cleanup being due. git log --all -i --grep over cleanup and artifact clean finds no earlier run of this kind.`
  Commit: `this ARTIFACT-CLEANUP.0 commit`

- ID: `ARTIFACT-CLEANUP.1`
  Status: `pending`
  Goal: `Ship the instrument that decides what is safe, run it, and record the run.`
  Acceptance: `scripts/artifact_cleanup.py dry-runs by default and has a self-test; it refuses tracked paths, symlinks and the three non-scratch stores; docs/ARTIFACT_CLEANUP.md is written from what the run computed; the file has a live-doc registry record. LATER RUNS REUSE THIS ID AND ADD NO NODE: a run is python3 scripts/artifact_cleanup.py --apply --record plus a commit of the record, so the tree does not grow per run and git log --grep ARTIFACT-CLEANUP holds every run.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `ARTIFACT-CLEANUP.1` | `pending` | The directive makes a cleanup due this session. |

## Decisions

- `2026-11-06` (`.0`): **A run adds no node.** The record is overwrite-only by directive, and a node
  per run would rebuild in the tree the growth that overwrite exists to prevent.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-06` | `ARTIFACT-CLEANUP.0` | `scripts/check_doctrines.sh`, run by the pre-commit hook. | Registration only; no `src/` change. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `ARTIFACT-CLEANUP.0` | `ARTIFACT-CLEANUP.0 — register the daily cleanup the record says is due` | Registration only. |

## Changelog

- `2026-11-06`: Created on the owner's session-start directive.
