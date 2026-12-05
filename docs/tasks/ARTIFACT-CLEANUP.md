# ARTIFACT-CLEANUP: generated artifacts are cleaned about daily, and each deletion is proved safe

## Metadata

- Tree ID: `ARTIFACT-CLEANUP`
- Status: `active`
- Roadmap lane: `Workflow / artifact hygiene`
- Created: `2026-11-06`
- Last updated: `2026-12-05`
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
  Children: `ARTIFACT-CLEANUP.0`, `ARTIFACT-CLEANUP.1`, `ARTIFACT-CLEANUP.2`, `ARTIFACT-CLEANUP.3`, `ARTIFACT-CLEANUP.4`, `ARTIFACT-CLEANUP.5`

- ID: `ARTIFACT-CLEANUP.0`
  Status: `done`
  Goal: `Register this tree on the owner's directive.`
  Acceptance: `The tree file and its docs/TASK_TREE.md row exist.`
  Verification: `DONE 2026-11-06. Registration only. docs/ARTIFACT_CLEANUP.md did not exist, which the directive treats as a cleanup being due. git log --all -i --grep over cleanup and artifact clean finds no earlier run of this kind.`
  Commit: `this ARTIFACT-CLEANUP.0 commit`

- ID: `ARTIFACT-CLEANUP.1`
  Status: `done`
  Goal: `Ship the instrument that decides what is safe, run it, and record the run.`
  Acceptance: `scripts/artifact_cleanup.py dry-runs by default and has a self-test; it refuses tracked paths, symlinks and the three non-scratch stores; docs/ARTIFACT_CLEANUP.md is written from what the run computed; the file has a live-doc registry record. LATER RUNS REUSE THIS ID AND ADD NO NODE: a run is python3 scripts/artifact_cleanup.py --apply --record plus a commit of the record, so the tree does not grow per run and git log --grep ARTIFACT-CLEANUP holds every run.`
  Verification: `DONE 2026-11-06. FIRST RUN, from the instrument's own output: 3,773 logs found across 1,205 tracked files searched, 17 distinct basenames cited. Removed 3,695 uncited logs (61.8 MiB), 2 incremental trees (15,555 files, 6,191.0 MiB) and 749 dead-process directories (7 files, 0.0 MiB), 6,252.8 MiB in all; kept 78 cited logs and 1 directory whose pid is alive. Afterward target/debug is 16G, .cache is 331M, 78 logs remain, and git status shows only this slice's files. THE FIRST DRAFT'S BUSY CHECK WAS WRONG: pgrep -x cargo saw a cargo test in another repository on this host and skipped the incremental class, so the check now asks for target/<profile>/.cargo-lock instead. The run's 2 trees are target/debug and target/release, because the lock was free on both. A RECYCLED PID KEEPS A DEAD DIRECTORY, seen live: a bisimulation dump directory was kept because its pid, 40703, belonged to an unrelated process, and the count of such directories moved from 1 to 15 and back to 1 across three dry runs while another project's tests ran. That errs toward keeping. NOT ESTABLISHED: this removed nothing but logs from .cache/scratch, whose 331M total stays; and it does not bound target/debug/deps, which a Non-Goal leaves out of scope. Checks: --self-test 17 of 17, live_doc_inventory.py --classify and --axis-liveness, check_live_doc_containment.py, check_doctrines.sh via the hook. CONTAINMENT CAUGHT MY FIRST RECORD: a 4-line target put 4 actual lines past the warning milestone, which is an unowned breach, so the target is 8 lines. No src/ change.`
  Commit: `ARTIFACT-CLEANUP.1 — the first run, and each deletion is proved safe`

- ID: `ARTIFACT-CLEANUP.2`
  Status: `done`
  Goal: `Keep regenerated indexes out of the Git index so ordinary slices can land.`
  Acceptance: `The Knowledge Map, task-tree index and development-notes index and their shards regenerate into ignored paths. The hook and CI validate the regenerated views and reject indexed ignored paths even after git add -f. Check generation from a checkout with no output present. Return to TRUST-HARDENING.8d2 when this commit blocker is resolved.`
  Verification: `Removed 437 index and shard paths from Git tracking. scripts/refresh_indexes.sh recreated all six ignored destinations from the repository sources after the local copies were moved aside. The Knowledge Map checker and both Python generators' --check passed. A force-added report in an isolated index failed scripts/check_artifact_index.sh. The pinned mdBook build and tests passed. The task-tree and history rows below own the remaining migrations.`
  Commit: `ARTIFACT-CLEANUP.2 — regenerate indexes outside Git`

- ID: `ARTIFACT-CLEANUP.3`
  Status: `done`
  Goal: `Remove remaining generated files from version control and preserve the source contracts.`
  Acceptance: `Audit the tracked tree beyond the three index families. Migrate the generated construct inventory and closure digests with their producer and consumer workflows. TRUST-HARDENING.56 owns the six Insta snapshots. Preserve the seven active citations with authored records, verify regeneration from the saved reports and enforce the generated-file boundary in the staged index before replay.`
  Verification: `2026-12-05. The seven saved reports match their recorded SHA-256 values and reproduce the four tool columns and commands. The generated summaries now live in ignored .cache/anvil-sandbox/evidence-digests/, and the authored records keep the citations. The old command reconstruction omitted --iverilog-compile even on all seven enabled reports. It now reproduces the flag and leaves it out for the disabled control. The output guard rejects a tracked destination. An alternate index proves rejection of forced ignored, renamed current and renamed historical digests. Removing a record from the alternate index also rejects its citation even when the file still exists. Containment confirms that the widest of the seven authored records is 183 bytes against the existing 384-byte target. The evidence debt exception is closed. Shell syntax, the digest self-test and pinned mdBook pass. CAPABILITY-BREADTH-EXPANSION.7b.5.3 earlier migrated the construct report and verified its historical byte replay. The outgoing publication audit continues in .4b2.`
  Commit: `ARTIFACT-CLEANUP.3 — retain authored closure evidence`

- ID: `ARTIFACT-CLEANUP.4`
  Status: `done`
  Goal: `Check outgoing Git history for generated blobs before publication.`
  Acceptance: `Inspect origin/main and each outgoing commit for generated paths or payloads. Repair unpublished history without dropping authored changes and verify the resulting range. Report any published blobs and coordinate any published history rewrite with the owner before doing it. Complete before any push.`
  Children: `ARTIFACT-CLEANUP.4a`, `ARTIFACT-CLEANUP.4b`
  Verification: `2026-12-05. The outgoing audit is complete at the 300-commit checkpoint. Decision 0137 records the approval. The clean candidate fast-forwarded main from cb147a83 to 00e2549e after the full local gate. The original history remains available locally and the three hosted workflows passed.`
  Commit: `ARTIFACT-CLEANUP.4b3 — record verified clean publication`

- ID: `ARTIFACT-CLEANUP.4a`
  Status: `done`
  Goal: `Identify the generated blobs that a push would introduce.`
  Acceptance: `Check the remote boundary, inspect each outgoing tree and distinguish generated versions from authored files at reused paths. Record known active and historical outputs and the publishing blocker.`
  Verification: `2026-12-05. git ls-remote origin refs/heads/main matches origin/main at cb147a83. git rev-list and git ls-tree cover 300 consecutive commits through 28894b6f and 839 changed paths. Intersection with the outgoing objects identifies 613 generated blobs of 3078 outgoing blobs: 601 from the three index families, seven snapshot blobs, three generated construct report blobs and two closure digest blobs. The construct report path also has three authored versions, independently identified by inspecting headers and changes. The published tip already has 390 generated index paths, six snapshots and five closure digests. The checkpoint tree still has seven generated closure digests. The nine missing Codex trailers in TRUST-HARDENING.63 are reconfirmed with Git's trailer parser. The existing publication history and refs were left intact.`
  Commit: `ARTIFACT-CLEANUP.4a — audit the publication checkpoint`

- ID: `ARTIFACT-CLEANUP.4b`
  Status: `done`
  Goal: `Prepare an artifact-free publication range with full provenance.`
  Acceptance: `Obtain the owner's ruling on the conflict between decision 0031's append-only history rule and the generated-artifact directive. Migrate live closure digests under .3. Apply the ruling to the outgoing range and restore the pending co-author attribution in coordination with TRUST-HARDENING.63. Verify authorship, authored content, resolvable canonical references, artifact absence and the unchanged published boundary. Run the full pre-push gate and monitor hosted CI if publication is authorized.`
  Children: `ARTIFACT-CLEANUP.4b1`, `ARTIFACT-CLEANUP.4b2`, `ARTIFACT-CLEANUP.4b3`
  Verification: `2026-12-05. The owner selected Approve clean replay (Recommended). Decision 0137 records the approval, and ls-remote still names cb147a83. .3 migrated the remaining generated evidence. .4b2 audited the copied range and .4b3 verified publication and all hosted outcomes.`
  Commit: `ARTIFACT-CLEANUP.4b3 — record verified clean publication`

- ID: `ARTIFACT-CLEANUP.4b1`
  Status: `done`
  Goal: `Record the owner's one-time publication approval and the verified boundary.`
  Acceptance: `Record the approval in decision 0137. Preserve its scope, the published base and the local originals. Set the order for the source migration, clean replay and verified publication.`
  Verification: `2026-12-05. The owner selected the clean replay option. Fresh ls-remote identifies cb147a83, matching local origin/main. The 318 outgoing original commits reach 72c68d27, where the inline genvar commit completed with a clean index and empty brief. Decision 0137 records the permitted replay, local preservation and ordinary fast-forward. Product work resumes at CAPABILITY-BREADTH-EXPANSION.7e.3.`
  Commit: `ARTIFACT-CLEANUP.4b1 — record approval for a clean replay`

- ID: `ARTIFACT-CLEANUP.4b2`
  Status: `done`
  Goal: `Build and audit the clean local publication candidate.`
  Acceptance: `After .3, preserve original commits under a local ref. Produce a separate linear replay above the verified remote base. Check every tree and new blob, preserve authored content, change live executable Git references where necessary, restore nine Codex trailers and verify metadata. Record any historical checks that require omitted data.`
  Verification: `2026-12-05. Preserved the original 320 local commits at anvil-originals/pre-clean-replay-20261205 and replayed all 320 above cb147a83. For each commit, compared ls-tree entries including modes and blob IDs for every authored path, parent order and raw author and committer fields. Preserved 311 messages byte for byte and verified nine additive Codex trailers with Git trailer parsing. The replay tip had the original tip tree before reference migration. Of 1,014 classified generated blob versions including inherited ones, 613 would have been new to origin. None are reachable through the candidate range. Generated report versions at two reused paths were omitted by provenance, keeping the authored replacements. Remapped 277 live references across 28 files and checked candidate ancestry for each destination. The historical notes and original-audit checkpoints retain their original identifiers. Archived generated outputs are available from the preserved originals locally and cannot be retrieved from replay commits. From the candidate checkout, regenerated all three indexes from source. Pinned mdBook, evidence and artifact gates, containment, 26 claim-shape controls and 13 claim-assertion controls passed. The first real linked-worktree hook reproduced a root error: with inherited GIT_DIR, git -C knowledge-map/scripts treated the script directory as the checkout and generated an empty map. The hook now exports its derived GIT_WORK_TREE to child tools. Removed the one verified untracked empty map. Full pre-push checks and hosted CI belong to .4b3.`
  Commit: `ARTIFACT-CLEANUP.4b2 — verify the clean publication replay`

- ID: `ARTIFACT-CLEANUP.4b3`
  Status: `done`
  Goal: `Verify, publish and monitor the audited candidate.`
  Acceptance: `Run required pre-push checks on the final candidate, recheck remote main and push only by ordinary fast-forward. Read hosted CI through completion. Keep the original local ref and resume the bare generate slice from the published line.`
  Verification: `2026-12-05. The exact candidate 00e2549e passed all 14 doctrines, pinned Rust 1.98.0 format and lint, 1,377 tests across 25 targets with 32 ignored, and mdBook 0.4.40 build and tests. The first sandboxed attempt reported four loopback permission errors and two process-timeout assertions. The same candidate passed all six and the full suite with local loopback and subprocess permissions. The outgoing audit covers 321 trees and excludes all 613 new generated blobs from the original range. Re-read remote main at cb147a83, fast-forwarded it to 00e2549e and re-read that exact SHA. Hosted CI run 47531412529, Action self-test 47531412491 and Pages 47531412492 all passed. Local main now tracks the published line. The original branch and reflog remain under anvil-originals/. The freshness check schedules Rust 1.100.1 under CI-GATE-HEALTH.27.`
  Commit: `ARTIFACT-CLEANUP.4b3 — record verified clean publication`

- ID: `ARTIFACT-CLEANUP.5`
  Status: `done`
  Goal: `Keep cleanup inside its owned scratch paths and protect retained files.`
  Acceptance: `The preflight finds twelve planned log removals within the linked publication worktree because the log walk ignores Git boundaries. Synthetic partition inputs also show a cited log lost with its parent, an uncited log selected under a live process, and a log counted both directly and under a removed tree. Exclude nested checkouts and bare repos from both direct and recursive removal, keep cited and active contents, count each deletion once, and hold the Cargo profile lock while removing its incremental tree. Verify the controls and show a corrected dry run before the recurring cleanup.`
  Verification: `2026-12-05. The corrected live scan selects zero of the twelve logs the original plan included from the linked publication worktree. All twelve SHA-256 values match. The 24 self-test rows cover cited children, live and protected directories, exact counting, checkout markers, symlink ancestors, recursive boundaries and holding the Cargo lock. The corrected dry run finds two local incremental trees, 2,567 uncited logs and 1,301 eligible retired directories. Both scratch roots have the repository device ID. mdBook reads the latest cleanup record from its canonical file. The actual run remains owned by the recurring .1 workflow.`
  Commit: `ARTIFACT-CLEANUP.5 — preserve scratch ownership boundaries`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 0 | `ARTIFACT-CLEANUP.4b1` | `done` | The owner's approval and remote boundary are recorded. |
| 1 | `ARTIFACT-CLEANUP.3` | `done` | Seven authored records preserve the citations and all generated summaries stay local. |
| 2 | `ARTIFACT-CLEANUP.4b2` | `done` | All original authored trees and attribution are preserved in the audited candidate. |
| 3 | `ARTIFACT-CLEANUP.4b3` | `done` | Published the verified candidate and read all three hosted successes. |
| 4 | `ARTIFACT-CLEANUP.5` | `done` | Restore the repository and retention boundaries before the daily cleanup. |

The tree stays open because the work recurs. A run is due when
the date in `docs/ARTIFACT_CLEANUP.md` is more than 24 hours old: run
`python3 scripts/artifact_cleanup.py --apply --record` and commit the record under `ARTIFACT-CLEANUP.1`.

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
| `2026-12-05` | `ARTIFACT-CLEANUP.5` | Original and corrected live plans, preserved file hashes, 24 controls, device identity, containment and book rendering. | Twelve linked-worktree logs move from the removal plan to protected scope and keep their hashes. The partition keeps cited and active contents. The held lock spans deletion. |
| `2026-11-06` | `ARTIFACT-CLEANUP.0` | `scripts/check_doctrines.sh`, run by the pre-commit hook. | Registration only; no `src/` change. |
| `2026-11-06` | `ARTIFACT-CLEANUP.1` | `scripts/artifact_cleanup.py --self-test`, a dry run, then `--apply --record`; `live_doc_inventory.py --classify` and `--axis-liveness`; `check_live_doc_containment.py`; `check_doctrines.sh` via the hook. | 17 of 17 rows. Removed 3,695 logs, 2 incremental trees and 749 dead-process directories, 6,252.8 MiB; kept 78 cited logs and 1 live-pid directory. |
| `2026-12-02` | `ARTIFACT-CLEANUP.2` | Regenerate all six destinations, verify the three index sets, force-add a control using an alternate Git index, and run `scripts/book_gate.sh`. | All six destinations recreated and ignored. The three index checks passed. The staged artifact was rejected, and the pinned book build and tests passed. |
| `2026-12-05` | `ARTIFACT-CLEANUP.4a` | Remote ref read, all 300 outgoing trees, outgoing blob intersection, current tracked outputs, authored chapter classification and Git trailer parsing. | 613 generated blobs would be published. Seven generated digests remain tracked. The history repair awaits the owner's ruling. |
| `2026-12-05` | `ARTIFACT-CLEANUP.4b1` | Recorded the owner's reply, re-read the remote ref and verified the clean local product checkpoint. | Remote main still points to the audited base. Replaying a separate verified copy is authorized. |
| `2026-12-05` | `ARTIFACT-CLEANUP.3` | Seven saved SHA-256 values, four tool columns, summary generation, Icarus flag control, alternate index controls, containment and pinned mdBook. | The seven reports regenerate locally. Generated copies and untracked evidence citations fail the staged controls. All authored records fit the existing size limits. |
| `2026-12-05` | `ARTIFACT-CLEANUP.4b2` | Compare 320 original and replayed trees and metadata, parse trailers, intersect outgoing objects with the generated inventory, resolve migrated references and run local controls. | 613 new generated blobs omitted, nine trailers restored, 277 references migrated. The original branch and published base are preserved. |
| `2026-12-05` | `ARTIFACT-CLEANUP.4b3` | Full pinned local suite, final outgoing-object audit, verified fast-forward and hosted workflow monitor. | All local checks and all three workflows passed. Original commits are preserved and local main tracks the published history. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `ARTIFACT-CLEANUP.5` | `ARTIFACT-CLEANUP.5 — preserve scratch ownership boundaries` | Makes the daily cleanup safe to run in a workspace containing separate checkouts. |
| `ARTIFACT-CLEANUP.0` | `ARTIFACT-CLEANUP.0 — register the daily cleanup the record says is due` | Registration only. |
| `ARTIFACT-CLEANUP.1` | `ARTIFACT-CLEANUP.1 — the first run, and each deletion is proved safe` | The instrument, its catalogue row, the record and its registry entry. |
| `ARTIFACT-CLEANUP.2` | `ARTIFACT-CLEANUP.2 — regenerate indexes outside Git` | Removes 437 generated paths from the index. The hook and CI prepare their local replacements. |
| `ARTIFACT-CLEANUP.4a` | `ARTIFACT-CLEANUP.4a — audit the publication checkpoint` | Records the outgoing audit and the specific publication decision. |
| `ARTIFACT-CLEANUP.4b1` | `ARTIFACT-CLEANUP.4b1 — record approval for a clean replay` | Records decision 0137 and the order of the remaining publication steps. |
| `ARTIFACT-CLEANUP.3` | `ARTIFACT-CLEANUP.3 — retain authored closure evidence` | Replaces seven generated digests with authored outcomes and keeps regenerated output local. |
| `ARTIFACT-CLEANUP.4b2` | `ARTIFACT-CLEANUP.4b2 — verify the clean publication replay` | Records the replay audit and keeps live references resolvable on the candidate. |
| `ARTIFACT-CLEANUP.4b3` | `ARTIFACT-CLEANUP.4b3 — record verified clean publication` | Records the local and hosted verdicts for the published clean replay. |

## Changelog

- `2026-11-06`: Created on the owner's session-start directive.
- `2026-12-02`: Migrate the three generated indexes. Schedule remaining tracked outputs and outgoing history repair.
