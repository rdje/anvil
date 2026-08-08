---
id: gated-workflow-shell-gotchas
title: `cmd | tail` **destroys** `cmd`'s exit status, and `scripts/check_doctrines.sh` must run **after** `git add` — two shell facts that have each produced a green result proving nothing
answers:
  - "why did cargo test appear to pass when it failed"
  - "does piping to tail hide a command's exit status"
  - "why was my commit message file emptied after a rejected commit"
  - "why does a doctrine check not see my new file"
  - "when should I run check_doctrines.sh relative to git add"
  - "how do I capture a command's exit status safely in bash"
date: 2026-07-30
status: current
tags: [shell, workflow, gate-quality, git, commit, gotcha]
reverify: "bash scripts/ram_guard.sh --threshold 99 -- bash -c 'exit 7' 2>&1 | tail -1   # prints `ram_guard: EXIT 7` while the shell reports tail's 0 — the verdict survives as CONTENT. Then: printf 'cargo test | tail -5' | jq -Rs '{tool_input:{command:.}}' | bash scripts/hooks/block_status_destroying_pipe.sh; echo $?   # 2 = blocked"
evidence: docs/tasks/COVERAGE-STEERED-GENERATION.md (both incidents on 2026-07-30); docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.3` — the third occurrence and the fix); scripts/ram_guard.sh; scripts/hooks/block_status_destroying_pipe.sh; .claude/settings.json; scripts/check_doctrines.sh; .githooks/pre-commit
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
> **Read the rule below as rationale, not as the mechanism.** The mechanism is the tooling.

**`cmd | tail` destroys `cmd`'s exit status.** Bash reports the *last* stage's status. This bit
twice in one day:

- `cargo test 2>&1 | tail -30` reported success while proving nothing;
- `git commit -F brief && truncate -s 0 brief` ran the `truncate` **after the hook rejected the
  commit**, emptying the message file that still contained the unlanded message.

**Redirect to a log and echo `$?` on its own line. Never chain `&&` cleanup off a piped command.**
For heavy runs, reach for `scripts/ram_guard.sh --log .cache/run.log -- <cmd>`, which does both
for you and whose final line is the real status. The `&&`-cleanup half of this card is **still
discipline only** — no tool guards it, and `git commit -F brief && truncate -s 0 brief` remains a
live way to destroy an unlanded commit message.

**Run `scripts/check_doctrines.sh` AFTER `git add`.** `git grep` and `git ls-files` see **tracked**
content only, so a new file's contents are invisible to every structural check until it is staged.
Three self-catches in two days were all this one blind spot — and the failure mode is a **green
run that examined nothing**, which is the worst available direction.

See also [[negative-control-must-be-able-to-fail]] — both of these produce a pass that proves
nothing, which is the same class of defect as a control too weak to fail.
