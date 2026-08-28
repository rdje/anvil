---
id: gated-workflow-shell-gotchas
title: `cmd | tail` **destroys** `cmd`'s exit status, and `scripts/check_doctrines.sh` must run **after** `git add` — two shell facts that have each produced a green result proving nothing
answers:
  - "why did cargo test appear to pass when it failed"
  - "does piping to tail hide a command's exit status"
  - "why was my commit message file emptied after a rejected commit"
  - "is git commit -F brief && truncate safe"
  - "which separator destroys an unlanded commit message"
  - "does && protect a cleanup command from a failed commit"
  - "how do I commit and clear the message file safely"
  - "why does a doctrine check not see my new file"
  - "when should I run check_doctrines.sh relative to git add"
  - "how do I capture a command's exit status safely in bash"
date: 2026-07-30
status: current
tags: [shell, workflow, gate-quality, git, commit, gotcha]
reverify: "bash scripts/probe_commit_slice.sh; echo probe-exit=$?; bash scripts/hooks/probe_block_status_destroying_pipe.sh; echo hook-probe-exit=$?; bash scripts/ram_guard.sh --threshold 99 -- bash -c 'exit 7' 2>&1 | tail -1; echo shell-saw=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c2 -- on the card whose own subject is a shell fact that produced three green results proving nothing. LEG 1 re-establishes WHICH separator destroys an unlanded commit message: && is SAFE, while a bare semicolon, a piped commit and an unconditional next command are not; its part 2 proves scripts/commit_slice.sh clears the brief only on a commit that LANDED. LEG 2 is the PreToolUse hook probe, including the git commit and git push heads. LEG 3 IS THE CARD DEMONSTRATED RATHER THAN DESCRIBED, and it is why the trailing echo is part of the leg: tail prints ram_guard: EXIT 7 as CONTENT while shell-saw reports tail own 0, so the verdict survives the pipe and the exit status does not. A shell-saw of 0 beside an EXIT 7 line is the whole point, not a failure. THE ROW TOTALS ARE DATED OBSERVATIONS AND NOT EXPECTATIONS (0114): 13/13 and 34/34 when this card landed; both grow as probe rows are added. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 per 0056; this card prose is UNTOUCHED."
evidence: docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.3` — the third occurrence and the pipe fix; `.4` — the sandbox measurement that CORRECTED this card's `&&` claim, and scripts/commit_slice.sh); scripts/commit_slice.sh; scripts/probe_commit_slice.sh; scripts/ram_guard.sh; scripts/hooks/block_status_destroying_pipe.sh; .claude/settings.json; scripts/check_doctrines.sh; .githooks/pre-commit
---

> **THIS CARD DID NOT PREVENT ITS OWN FAULT, AND THAT IS NOW FIXED IN TOOLING.**
> The `cmd | tail` half bit a **third** time at
> `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b` — same shape, `cargo test 2>&1 | tail -25`,
> *minutes after this card was read*. Three occurrences against a correct, discoverable card
> is the measurement that settles the design question: **E1 discovery does not prevent this**,
> because it fails exactly when the author is busy, which is when heavy runs happen.
> `UNGATED-PRACTICE-AUDIT.3` applied decision `0047`'s **R1 — remove the need**:
> - `scripts/ram_guard.sh` now ends **every** run with `ram_guard: EXIT <n>`. `tail` keeps the
>   *end* of a stream, so the verdict survives the very pipe that destroys the exit code.
> - `scripts/ram_guard.sh --log FILE` keeps the full transcript and prints a bounded summary,
>   so there is no reason to pipe at all.
> - A `PreToolUse` hook (`scripts/hooks/block_status_destroying_pipe.sh`) **blocks** a
>   verification command piped anywhere. Narrow by construction — `git log | tail` and
>   `ls | head` are untouched — because a gate that cries wolf gets deleted.
>
> `UNGATED-PRACTICE-AUDIT.4` then closed the commit half the same way:
> - `scripts/commit_slice.sh` runs `COMMIT.md` steps 7–9 in one process, clearing the
>   message file **only** on a commit that landed — so the ordering is not the author's
>   to get right at all.
> - `git commit` / `git push` joined the hook's head allowlist, since a piped commit
>   reports `0` even when rejected and that is what makes the cleanup destructive.
>
> **Read the rule below as rationale, not as the mechanism.** The mechanism is the tooling.

> **CORRECTION, `2026-08-08` (`UNGATED-PRACTICE-AUDIT.4`): this card named the wrong
> separator, and did so for over a week.** It said the cleanup hazard was
> `git commit -F brief && truncate -s 0 brief`. `.4` ran it in a sandbox repo with a
> rejecting `pre-commit` hook instead of trusting the wording, and **`&&` is the SAFE
> form** — a rejected commit short-circuits, so the `truncate` never runs. What the
> measurement actually found (`scripts/probe_commit_slice.sh` Part 1, re-runnable):
>
> | shape | shell status | the unlanded message |
> | --- | --- | --- |
> | `commit && truncate` | `1` | **intact** — `&&` short-circuits |
> | `commit ; truncate` | `0` | **destroyed** |
> | `commit \| tail && truncate` | `0` | **destroyed** — the pipe defeats the `&&` |
> | `commit \| tail` ⏎ `truncate` | `0` | **destroyed** — the shape run live at `e0a71bd` / `75eb48d` |
> | *(control)* `commit && truncate`, accepted | `0` | emptied, as it must be |
>
> **So there was never a second, independent half of this card.** The piped-exit-status
> fault *creates* the cleanup fault: the pipe reports `tail`'s `0`, the rejected commit
> reads as landed, and the guard that would have saved the message runs anyway. Recorded
> rather than quietly edited, because a card asserting a false mechanism is worse than no
> card — it teaches the reader to avoid the one form that is safe.

**`cmd | tail` destroys `cmd`'s exit status.** Bash reports the *last* stage's status. This bit
twice in one day:

- `cargo test 2>&1 | tail -30` reported success while proving nothing;
- a `git commit -F brief` whose status was lost let the following `truncate -s 0 brief` run
  **after the hook rejected the commit**, emptying the message file that still contained the
  unlanded message. The brief is gitignored, so no past state of it survives anywhere.

**Redirect to a log and echo `$?` on its own line. Never pipe a command whose verdict you need.**
For heavy runs, reach for `scripts/ram_guard.sh --log .cache/run.log -- <cmd>`, which does both
for you and whose final line is the real status. **For committing, do not sequence it by hand at
all** — `scripts/commit_slice.sh` runs `COMMIT.md` steps 7–9 in one process and clears the brief
if and only if the commit landed, so the ordering is not the author's to get right (decision
`0047` R1). The `git commit` / `git push` heads are also in the `PreToolUse` hook's allowlist as
of `.4`, because a lost commit message costs more than a lost test verdict.

**Run `scripts/check_doctrines.sh` AFTER `git add`.** `git grep` and `git ls-files` see **tracked**
content only, so a new file's contents are invisible to every structural check until it is staged.
Three self-catches in two days were all this one blind spot — and the failure mode is a **green
run that examined nothing**, which is the worst available direction.

See also [[negative-control-must-be-able-to-fail]] — both of these produce a pass that proves
nothing, which is the same class of defect as a control too weak to fail.
