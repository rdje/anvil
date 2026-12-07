# anvil Commit Workflow (AI Handoff Reference)
This file defines the exact commit workflow that must be followed after completing a task/activity.

## Purpose
- Provide a deterministic, repeatable commit process for any new AI or contributor.
- Preserve technical continuity across sessions.
- Keep git history clean, auditable, and aligned with project documentation policy.

## When to run this workflow
- Run after each completed task/activity (typically once per accepted implementation batch).
- Do not delay documentation sync until much later; update docs as part of the same workflow.
- If multiple tiny edits are part of one logical task, commit them together as one coherent change.
- During step 1, use the [coverage-window probe](docs/toolbox/category-coverage-margin.md)
  to diagnose a missing construct before changing a seed test's window.

## Mandatory pre-commit doc updates

**The commit message is the change record.** `CHANGES.md` was retired at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b` (`2026-08-08`, owner directive; decision
[`0053`](docs/decisions/0053-changes-md-retirement.md)) and this file no longer mandates it. What
that entry used to hold now lives where it cannot go stale or be misfiled:

| What the entry held | Where it goes now |
| --- | --- |
| what changed, and why | the **commit message body** — written anyway, and joined to the diff by construction |
| the validation that was run, and its measured result | the owning task leaf's **Verification Log** (`docs/tasks/<TREE>.md`), which `TASK-TREE-OWNERSHIP` gates as co-staged |
| the rationale worth keeping beyond the slice | `DEVELOPMENT_NOTES.md`, or a record in `docs/decisions/` |

Retrieval of the retired file is a contract, not an assumption:
[`docs/archive/changes-md.md`](docs/archive/changes-md.md), re-proved on every commit by the
`ARCHIVE-RETRIEVAL` doctrine.

**`MEMORY.md` MUST be amended whenever the commit changes resumable state** — and only then. Layer A
answers *"where am I and what is the single next thing?"*, so it is amended when a commit changes any
of its four fields: `active_work_unit`, `next_action`, `in_flight_uncommitted`, `blockers`. In
practice every leaf-completing commit does change them, because it moves a frontier.

It is **not** amended by a commit that changes no resumable state — a hash backfill, a typo fix, a
mid-leaf slice that leaves the next action exactly where it was. Editing it anyway writes a no-op
diff into an overwrite-only file that is **hard-capped**, which is how the cap came to sit fail-closed
on a path 97.6 % of commits were required to take (decision
[`0051`](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)).

Never record `latest_commit` (or any other hand-copied hash) in `MEMORY.md`. HEAD is
`git log -1 --oneline`; a written copy can only name the commit *before* the one that writes it, so it
is stale on arrival — `0051`.

A commit that changes resumable state without amending `MEMORY.md` is a workflow violation. Stop
and amend before proceeding.

## Non-negotiable pre-commit checklist

Before running `git commit`, walk through **every item** below explicitly. Do not paraphrase. Do not skip. State the answer out loud (in the response to the user) for each item that is load-bearing for the slice.

1. **Code hygiene** — all three green?
   - [ ] `cargo check --all-targets`
   - [ ] `cargo test` (includes the repeat-generation checks in
     `tests/snapshots.rs`)
   - [ ] `scripts/hygiene.sh` — **the lint pair, on the toolchain CI runs.** It is
     `cargo +<pin> fmt --all --check` and `cargo +<pin> clippy --all-targets -- -D warnings`,
     where `<pin>` is **read** out of `.github/workflows/ci.yml`'s own `CI_RUST_TOOLCHAIN`
     rather than remembered (`CI-GATE-HEALTH.22`). **Running the two commands bare is not
     equivalent**, and this is measured rather than cautionary: a developer's default
     toolchain is a *different lint set*, which is exactly how the first CI run ever to reach
     the clippy step went red on **9** lints that could not be seen on this workstation at all
     (`CI-GATE-HEALTH.19`,
     [`0107`](docs/decisions/0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md)).
     Three outcomes, never two — `0` green, `1` a real defect in the tree, `2` **the gate could
     not run** (no pin, an unreadable pin, or the pinned toolchain not installed, each named
     with the `rustup` line that fixes it). It **never** falls back to the default toolchain:
     a silent fallback would print a green for a lint set CI does not run. Add `--with-tests`
     before a push to put `cargo test` on the pinned toolchain too (step 11).
   - **Review output changes.** For a generator change that can alter the
     canonical RTL, export the six cases from the comparison revision and
     then from the candidate. Keep the two sets in ignored storage, compare
     their bytes, and investigate each difference. Record the comparison
     revision and reason for intended changes in the owning leaf. The export
     recipe is in [the mdBook](book/src/knobs.md#reproducibility-checks).
     For a changed flat default artifact affected by an always-zero shift
     fold, run the [default-output review](docs/toolbox/default-output-review.md)
     on its paired sources and record the per-shift verdicts, paired samples
     and inverted-output control.
2. **The owning task leaf** (`docs/tasks/<TREE>.md`) — the slice's evidence is written into the fields the leaf actually has. `docs/TASK_TREE.md`'s *Node Rules* and `docs/tasks/TEMPLATE.md` define a leaf record as `Goal` / `Acceptance` / `Verification` / `Commit`, so: the leaf's **`Verification:`** field and the tree's **Verification Log** row state *what changed, why, the validation actually run, and its measured effect*; the **Commit Log** row carries the commit subject. Since `CHANGES.md` was retired (`0053`) this is the **only** live-doc evidence leg, so it is written in full rather than summarized: a checks-passed with no named check is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies. **No section labels are prescribed, and dropping them is a repair rather than a relaxation.** `0053` re-hosted this requirement here from `CHANGES.md` still carrying that file's four headings — `What.` / `Why.` / `Validation.` / `Impact.` — which appear in **0 / 0 / 1 / 0** of 86 task files and which neither the *Node Rules* nor `TEMPLATE.md` defines; a specification naming sections its host does not have is unfollowable on day one, so it measured ~0 % where the old one measured 32 % ([`0054`](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(b); re-derive with `scripts/reverify_0054.sh`). **What is required did not change — only where it is written.** It stays ungated by design: the content is prose, and item 2's oracle is the cited commands re-running (`DOCTRINE_ENFORCEMENT.md` §6), never a lexical check over a sentence.
2a. **Every fact card this commit stages is RE-RUN** — `python3 scripts/reverify_run.py --changed`.
   A no-op when the commit stages no `docs/knowledge/` or `docs/decisions/` card (**16 of 40**
   commits), and a **median of 1** card when it does. It is a named step rather than a doctrine
   because a gate here is *structurally* impossible, not merely expensive: **43 of 160** fields
   a check may not execute at all under `DOCTRINE_ENFORCEMENT.md` §4(3)/(4). The measurement,
   the ruling and its accepted limit — a card nobody edits is watched by nothing — are
   [`0117`](docs/decisions/0117-a-published-command-is-re-run-when-its-card-is-staged.md).

3. **`MEMORY.md`** — *only if this commit changes resumable state.* Then: `active_work_unit` and `next_action` refreshed to exactly **one** each, `in_flight_uncommitted` and `blockers` refreshed. No commit hashes, no roster of trees, no priority queue — all four are derivable, and a derived fact copied here goes stale in place (`0050`, `0051`). If the commit changes no resumable state, leave the file alone; that is compliance, not an omission.
4. **`DEVELOPMENT_NOTES.md`** — Did the slice introduce any of: new design decision, rejected alternative, non-obvious gotcha, new invariant, or a new calibration knob? If yes, append an entry. **If the last commit touched `src/` and `DEVELOPMENT_NOTES.md` has not been updated in that same commit or since, you are likely skipping this step — audit.**
5. **`CODEBASE_ANALYSIS.md`** — Did the slice change module boundaries, add/remove helpers, change enforced invariants, add/remove knobs, change the phase coverage map, or change the testing surface? If yes, amend.
6. **`ROADMAP.md`** — Did a phase label change (`done`/`mostly done`/`in progress`/`not started`)? Did an exit criterion change? Did phases get renumbered? If yes, amend.
7. **`USER_GUIDE.md`** — Did any CLI flag, knob default, or user-visible behavior change? If yes, amend.
8. **`README.md`** — Did the project objective, ramp-up flow, key paths, or CLI surface change materially? If yes, amend.
9. **`book/src/*.md`** — The mdBook is a live doc of equal standing, carrying load-bearing design context. Did the slice change a documented concept (algorithm, IR, knobs, synthesizability, non-triviality, sequential motifs, hierarchy, core idea, non-goals)? If yes, amend the relevant chapter(s). **If the slice added a new design decision or rejected alternative that deserves permanence beyond the commit message, add it to the book — short-form docs and commit messages are not adequate substitutes for a session that recovers cold.**
10. **`git status`** — Only the files intended for this slice are staged. No accidental swaps of `Cargo.lock`, no accidental `target/` inclusions, no staged `git_message_brief.txt`.
11. **Commit message** — `git_message_brief.txt` is written, concise, has the co-author trailer, and is untracked.
12. **Post-commit** — the brief is empty again so the next slice starts with a clean scratchpad. Use `scripts/commit_slice.sh` (workflow steps 7–9) and this is automatic **and conditional on the commit landing**; clearing it by hand as a separate command is the shape that destroys unlanded messages (`UNGATED-PRACTICE-AUDIT.4`).

If any item cannot be affirmatively answered, the commit does not proceed. No exceptions. No "I'll catch it in the next commit." No partial workflow runs.

## Files involved and exact role
- `git_message_brief.txt`
  - **Git-untracked.** Listed in `.gitignore`.
  - Temporary commit-message input file for `git commit -F`.
  - Must contain concise title + short bullet summary.
  - Cleared **by `scripts/commit_slice.sh`, only on a commit that landed**, and stays empty
    between commits. Never cleared as a hand-sequenced second command: the brief is
    gitignored, so a message emptied after a *rejected* commit is unrecoverable from
    anywhere (`UNGATED-PRACTICE-AUDIT.4`; `scripts/probe_commit_slice.sh` measures which
    shapes do this).
- `docs/tasks/<TREE>.md` (the owning task tree)
  - Fully detailed record of the slice: what changed, why (root cause or motivation), the
    validation actually run, and impact — in the leaf's `Verification` field, the Verification
    Log and the Commit Log.
  - **Replaced `CHANGES.md` as the mandatory live-doc evidence** at `0053`. Gated as co-staged
    by `TASK-TREE-OWNERSHIP` for every code change.
- `docs/archive/`
  - Retention contracts for retired live documents — see [`docs/archive/README.md`](docs/archive/README.md).
  - Not an overflow destination: a descriptor is a controlled terminal, never a place to route
    new prose. Re-proved every commit by `ARCHIVE-RETRIEVAL`.
- `DEVELOPMENT_NOTES.md`
  - Engineering rationale behind decisions.
  - Record architectural insights, rejected alternatives, and known constraints/gaps.
- `MEMORY.md`
  - Compact, operational continuity/handoff snapshot — layer A, lifecycle `bounded_snapshot`:
    overwrite-only, hard-capped at 50 lines / 6,144 bytes, and holding **only** what is not
    derivable from somewhere else in the repository.
  - Updated when a commit changes resumable state; left untouched when it does not.
  - Carries **no** commit hashes. HEAD comes from `git log -1 --oneline` (`0051`).
- `CODEBASE_ANALYSIS.md`
  - Live Rust-workspace analysis. Typically refreshed at session bootstrap from a deep-dive into the code (see `SESSION_BOOTSTRAP.md`), and amended at any point during the session — including immediately before a commit — when the slice about to be committed materially changes workspace reality (crate layout, module ownership, IR shape, generator flow, phase-gating, currently-enforced invariants, known weaknesses).
  - The goal is resilience to session loss or crash: at any commit point, this file must reflect the code as it now is, not as it was at session start. Do not rewrite cosmetically.
- `ROADMAP.md`
  - Live phase plan. Update when phase status, scope, or exit criteria change.
  - During commit workflow, state explicitly which phase/items changed, or that no phase labels changed.
- `USER_GUIDE.md`
  - User-facing CLI and workflow reference.
  - Update when user-visible behavior, flags, or expected flow changes.
- `README.md`
  - Project entry point. Update when objective, ramp-up flow, key paths, or CLI surface change materially.
- `book/` (mdBook)
  - **A live doc of equal standing to the short-form files above.** The mdBook carries the deepest design context in the project: the core idea, the algorithm, the IR, the motifs, the rejected alternatives, the non-goals. For session recovery, the mdBook is load-bearing — a new AI or contributor that skims short-form docs and skips the book will make decisions that are locally coherent but globally wrong.
  - The content evolves with the project. Update the relevant chapter whenever a code change affects a concept the book describes (algorithm, IR, knobs, synthesizability, non-triviality, sequential motifs, hierarchy, etc.).
  - Do **not** modify `book/src/core-idea.md`, `book/src/non-goals.md`, or `book/src/why-not-grammar.md` casually — those capture load-bearing design decisions; changes need explicit justification in `DEVELOPMENT_NOTES.md`.
- `COMMIT.md` (this file)
  - Canonical commit workflow reference. Updated only when the workflow itself changes.

## Exact workflow steps
1. **Confirm task is complete and validated.**
   - Run at minimum:
     - `cargo check --all-targets`
     - `cargo test`
     - `scripts/hygiene.sh` — `fmt` + `clippy -D warnings` on the toolchain `ci.yml`
       pins, read rather than remembered (checklist item 1 above; `CI-GATE-HEALTH.22`)
   - If the change touches generator output, spot-check one seed with `verilator --lint-only` and/or `yosys -p "read_verilog -sv ...; synth"` when those tools are available locally. Record the result in the owning task leaf's Verification Log.

2. **Sync live docs with factual changes.**
   - **MANDATORY for every code change:** the owning `docs/tasks/<TREE>.md` — leaf status, Verification Log, Commit Log.
   - **MANDATORY when resumable state changes:** `MEMORY.md` (the four layer-A fields refreshed).
   - `DEVELOPMENT_NOTES.md` when rationale applies (new decision, rejected alternative, new gotcha).
   - `ROADMAP.md` if the phase status changed.
   - `USER_GUIDE.md` if any user-visible behavior changed.
   - `README.md` if the entry-point surface changed.
   - `CODEBASE_ANALYSIS.md` whenever the slice changes workspace reality beyond what the file currently captures (new module, renamed section, new IR node kind, new generator stage, new enforced invariant, new known weakness). Amending this file before commit is encouraged whenever warranted; the bootstrap pass is not the only legitimate edit window. Do not edit cosmetically.
   - The relevant `book/src/*.md` chapter(s) if the slice changed a documented concept. The mdBook is a live doc.

3. **Display the current roadmap phase state.**
   - Show the current phase block from `ROADMAP.md` to the user.
   - Explicitly state: which phase items changed because of this slice, or state that no phase labels changed.

4. **Review pending changes.**
   - `git --no-pager status --short`
   - `git --no-pager diff --stat`

5. **Write `git_message_brief.txt`.**
   - Concise subject line (imperative, ≤70 chars).
   - Short bullet summary (what + why, not how).
   - Include the required co-author trailer.

6. **Stage intended files only.**
   - `git --no-pager add <files...>`
   - Never `git add -A` / `git add .` unless you have verified the full set matches the slice.

7–9. **Commit, clear the brief, and read back the result — as ONE command.**
   - `scripts/commit_slice.sh`
   - A staged change under `src/`, or to `Cargo.toml` or `Cargo.lock`, must [pass every fast test
     target](docs/toolbox/commit-slice.md) or the commit is refused. A change reaching generation
     (`src/gen`, `src/ir`, `src/emit`, `src/config.rs`) also runs all of `cargo test --release` first.
   - It runs `git --no-pager commit -F git_message_brief.txt`, clears the brief **only if
     the commit landed**, prints `git log -1 --oneline`, and ends with
     `commit_slice: EXIT <n>` so the verdict survives even if the call is piped.
   - **Do not hand-sequence these.** Steps 7 and 8 were separate here until
     `2026-08-08`, and the separation is what destroys commit messages: measured at
     `UNGATED-PRACTICE-AUDIT.4` (`scripts/probe_commit_slice.sh`, re-runnable), a
     rejected commit leaves the brief intact under `&&` but **empties it** under `;`,
     under an unconditional next command, and under a **piped** commit — because the
     pipe reports `tail`'s `0`, so the rejected commit reads as landed. The brief is
     gitignored, so a destroyed message is gone from everywhere. That shape ran live in
     this repository at `e0a71bd` and `75eb48d`.
   - Expected after it returns `0`: `git --no-pager status --short` clean (or showing only
     an empty `git_message_brief.txt`).
   - **Do not copy that hash anywhere.** The join key between a commit and its task tree is the leaf ID in the subject, which is already there; the hash is `git log`'s to hold. Backfilling one into `MEMORY.md` is the practice `0051` removed — it cost a follow-up commit per slice and was stale the moment it landed.

10. **Push on cadence — do not push per commit.**
    - The cadence is an **owner preference recorded in layer C**, not a number kept here:
      see [`docs/decisions/0041`](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md)
      §(d). Read it rather than guessing, and check the count with
      `git rev-list --count origin/main..HEAD`.
    - A pointer, not a copy: the cadence may be revised by the owner, and a second copy here
      would drift from the record (`feedback_full_factorization` — one mechanism, never two).
    - Below the threshold, **do not push and do not re-raise it** — `0041` §(d) records that a
      specific below-threshold count was explicitly judged acceptable.
    - Nothing gates this. `MEMORY_ARCHITECTURE.md` §8 is still true — an unpushed commit does not
      survive a machine loss — so the cadence is a deliberate, owner-set risk appetite, not an
      oversight.

11. **A push is not finished until its CI result has been read.**
    - **Owner directive, `2026-08-17`**, recorded at
      [`docs/decisions/0041`](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(g):
      *"whenever you push you should always monitor that the ensuing CI passes, if fails you
      should investigate and fix any issue."* It binds **every** push, and only a push — it
      asks for no scheduled run and no retrospective archaeology.
    - Follow the run to a **conclusion**, then act on it:
      ```bash
      scripts/hygiene.sh --with-tests                       # the cargo half of CI, on CI's toolchain
      scripts/book_gate.sh                                  # …and the mdBook half, on CI's mdBook
      git --no-pager push origin main                       # step 10 decided whether to
      scripts/ci_verdict.sh                                 # blocks until every run concludes
      scripts/pin_freshness.sh                              # has CI's toolchain pin gone stale?
      ```
      `--with-tests` is the pre-push form — it puts `cargo test` on CI's toolchain too, which
      step 1 leaves off as the expensive one ([`hygiene.sh`](docs/toolbox/hygiene.md)).
      It reports **three** outcomes and never two — `0` concluded clean, `1` concluded failed
      (it names each failing workflow and the `gh run view … --log-failed` that reads it), and
      `2` **could not determine**: no `gh`, not authenticated, no run for this commit, or still
      running at the deadline. Its last line is `ci_verdict: EXIT <n>` as *content*, so the
      verdict survives a pipe. Without `gh`, read the run at
      `https://github.com/rdje/anvil/actions` — the obligation is to read it, not to read it a
      particular way.
    - **Do not go back to `gh run watch --exit-status`: it cannot run here at all**
      (`CI-GATE-HEALTH.17`; the measured account is in [`ci-verdict.md`](docs/toolbox/ci-verdict.md)).
    - **`scripts/pin_freshness.sh` is here for the same structural reason `ci_verdict.sh` is**:
      the answer lives on the network, so §4(3) forbids a doctrine and the obligation needs a
      named step ([`0109`](docs/decisions/0109-a-network-dependent-obligation-is-carried-by-an-instrument-at-a-named-step.md)).
      `1` means a newer stable exists; it prints the act. **Raising the pin needs no authority**,
      and a bump that goes red is a **finding**, not a regression — run `scripts/hygiene.sh` on
      the new toolchain before pushing.
    - **A red run is a defect and takes a task-tree leaf**, like any other
      ([`0041`](docs/decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(a)):
      diagnose it, own it, fix it. Reporting it and moving on is the disposal §(f) forbids.
    - **This is the one obligation in this file that nothing in the repository can check, and
      that is structural rather than an oversight** —
      [`0057`](docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md):
      `DOCTRINE_ENFORCEMENT.md` §4(3) requires every check to be deterministic and
      network-free, while CI's verdict is a property of a *run*, lives behind an API, and does
      not exist for an unpushed commit. `WORKFLOW-PARSE` narrowed the *"CI cannot start"* class
      to empty; this step is the whole treatment for *"CI runs and its verdict is never read"*,
      which is the class that had gone **seven weeks** unobserved. Owned by `CI-GATE-HEALTH.9`.

## Task-tree-managed commits

When a commit completes a leaf of an active task tree
(see [docs/TASK_TREE.md](docs/TASK_TREE.md)), the standard checklist above
still applies in full. Three additional rules:

1. The commit subject or the first body line must contain the leaf ID
   (e.g., `HIERARCHY-AWARE-IDENTITY.1`). The leaf ID is the durable
   join key between commits and the task tree — hashes can be backfilled
   into the tree later, but the leaf ID cannot.
2. The owning `docs/tasks/<TREE>.md` file must be updated in the same
   commit with the leaf's new status, verification-log entry, and
   commit-log entry. The corresponding row in `docs/TASK_TREE.md`'s
   `Active Task Trees` table must be updated when the current frontier
   changes.
3. Commit one completed leaf at a time. Do not bundle two task-tree
   leaves into one commit even when they touch the same files; the
   commit log entry in the tree expects a 1:1 mapping.

**Doctrine (2026-05-17, non-negotiable, owner directive): no code
change may be committed unless a task-tree leaf owns it.** "Code" =
anything that changes program/generator behaviour or generated RTL
(`src/`, `tests/`, `examples/`, build/codegen logic, behaviour-altering
`Cargo` manifests). The owning leaf must exist *before* the edit; its
ID goes in the commit subject / first body line. A bare `rN` slice
that no task-tree leaf owns is no longer a legal way to land a code
change — `rN` survives only as the optional within-leaf slice cadence
*inside* a tree.

Commits that are **not** task-tree-managed are limited to changes that
are **not code**: pure-docs / live-doc / mdBook edits, workflow tweaks
(including this file), and recording doctrine. Those follow the
standard checklist without the additional task-tree rules above. See
[docs/TASK_TREE.md](docs/TASK_TREE.md) "ANVIL Adoption Scope" for the
full doctrine and the code/not-code boundary.

## Commit quality rules
- Keep each commit scoped to one coherent task.
- Do not include unrelated files in the same commit.
- Ensure documentation statements match actual code/test state. No aspirational claims.
- Ensure `CODEBASE_ANALYSIS.md` reflects the current Rust workspace. Do not let it drift.
- Ensure `ROADMAP.md` phase labels match actual completion state before commit. Use only `done`, `mostly done`, `in progress`, `not started`.
- Do not promote a phase to `done` from narrative progress alone; the phase's exit criteria must be satisfied and visible in repo-owned artifacts (tests passing, example output, smoke-check evidence).
- Do not run the workflow silently; always state which live docs changed and which roadmap items moved.
- Prefer explicit, factual commit summaries over vague wording.
- `git_message_brief.txt` stays untracked and empty between commits. Never commit its contents as a tracked file.

**Generated-artifact policy**

Version authored sources, generators, build and test recipes, dependency
declarations, hand-authored inputs and canonical documentation. Keep generated
artifacts out of Git, including compressed, encoded, renamed or previously tracked
outputs. Declare their locations in `.gitignore` and regenerate them locally on
the repository volume. This applies to build products, caches, generated code,
test and benchmark outputs, logs, traces, reports, diagnostic captures,
snapshots, proof archives, recovery payloads, Git packs and derived indexes.

Before each commit, review the staged diff. Both pre-commit and CI run
`scripts/check_artifact_index.sh` against Git's index to catch forced additions
to declared output paths. If an artifact is tracked, register and schedule its
removal, fix the producer and verify regeneration while preserving unique source
data. Before pushing, inspect unpublished history for artifact blobs. Coordinate
any rewrite of published history with the owner. Record concise measured outcomes
and regeneration recipes, and disclose when a historical run cannot be replayed.
