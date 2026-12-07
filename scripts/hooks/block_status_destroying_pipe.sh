#!/usr/bin/env bash
#
# scripts/hooks/block_status_destroying_pipe.sh — PreToolUse(Bash) intercept.
#
# BLOCKS a VERIFICATION command piped into anything, because a pipeline's exit
# status is the LAST stage's. `cargo test | tail -25` reports tail's status —
# always 0 — so a failing suite reads as a pass and the evidence is truncated
# on top.
#
# ── WHY A HARNESS HOOK, WHICH THIS PROJECT NORMALLY TREATS AS A MERE NUDGE ────
# DOCTRINE_ENFORCEMENT.md §8 Group D is right that harness hooks only nudge and
# the git-level gate is what enforces. This defect is the case that argument
# does not reach: the mistake happens in a shell invocation that leaves NO trace
# in the repository, so there is nothing for a pre-commit or CI check to read.
# A doctrine check is structurally disqualified here for exactly the reason
# decision 0047 disqualified one for "prove the sabotage landed" — the evidence
# is gone before any gate can look. So this layer is not a weaker substitute for
# a gate; it is the ONLY layer that can observe the event at all.
#
# ── WHY IT EXISTS AT ALL: THE CARD DID NOT WORK ───────────────────────────────
# [[gated-workflow-shell-gotchas]] has documented this since 2026-07-30, where
# it records the fault biting TWICE IN ONE DAY. It bit a THIRD time at
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b — same command shape
# (`cargo test 2>&1 | tail -N`), minutes after that very card was read. Three
# occurrences of one fault against a correct, discoverable, well-written card is
# the measurement that settles it: E1 discovery does not prevent this, because
# it fails precisely when the author is busy, which is when heavy runs happen.
# Decision 0047's R1 — prefer a form where the failure cannot occur — is served
# first by ram_guard.sh's `EXIT <n>` last line and `--log`; this hook closes the
# residue where ram_guard is not in play.
#
# ── NARROW BY CONSTRUCTION, BECAUSE A GATE THAT CRIES WOLF GETS DELETED ───────
# Fires ONLY when the pipeline HEAD is one of this project's verification
# commands (the ones whose "did it pass?" is the entire point). `git log | tail`,
# `ls | head`, `grep x f | wc -l` are untouched and must stay that way.
# `ram_guard.sh` is EXEMPT as a head: it prints the real status as its final
# line, so its verdict already survives a pipe.
#
# ── FAIL-OPEN ─────────────────────────────────────────────────────────────────
# Any parse problem, missing jq, or unexpected input ALLOWS the command. A hook
# that breaks the session is worse than the bug it prevents; this one may only
# ever stop a specific, recognised mistake.
#
# Contract: PreToolUse reads the tool call on stdin as JSON. Exit 0 = allow;
# exit 2 = block, with stderr shown to the agent.
set -uo pipefail

input="$(cat 2>/dev/null || true)"
[ -n "${input}" ] || exit 0

command -v jq >/dev/null 2>&1 || exit 0            # fail-open: no jq, no opinion
cmd="$(printf '%s' "${input}" | jq -r '.tool_input.command // empty' 2>/dev/null || true)"
[ -n "${cmd}" ] || exit 0

# Analyze each pipeline separately so a pipe elsewhere in the tool input
# cannot attach to a verification command. The lexer respects ordinary
# shell quoting and comments within each line and skips supported complete
# here-document bodies.
# The verification heads. Deliberately a short, explicit allowlist.
#
# `git commit` / `git push` were added at UNGATED-PRACTICE-AUDIT.4, and they are
# the heads whose piped status matters MOST — not least. Losing a test verdict
# costs a re-run; losing a commit message costs the message, because
# git_message_brief.txt is gitignored and no past state of it survives anywhere.
# The measured chain (scripts/probe_commit_slice.sh, shapes C and D):
# `git commit -F brief | tail` reports tail's 0, so a rejected commit reads as
# landed, so the `&& truncate` that WOULD have short-circuited runs — and the
# unlanded message is gone. The pipe is what converts the safe form into the
# unsafe one, which is why this belongs in THIS hook rather than a second one.
# `git log`, `git diff`, `git grep`, `git status` are NOT heads and must stay
# out: `git log | tail` is a legitimate, extremely common read.
#
# THE SCRIPT HALF WAS FIXED AT `.4` AND THE REPOSITORY KEPT MINTING VERDICT
# CARRIERS (`UNGATED-PRACTICE-AUDIT.13`). Measured `2026-08-31`: of the nine
# tracked `scripts/*.sh` that print the `<name>: EXIT` verdict line, exactly ONE
# was a head. The consequence is not theoretical — `scripts/hygiene.sh
# --with-tests` runs `cargo +<pin> test`, so `cargo test | tail` was BLOCKED
# while the wrapper around it was ALLOWED, and the guard was bypassable by
# wrapping. `book_gate.sh` wraps `mdbook build` the same way.
#
# `control_*` and `measure_*` are added as FAMILIES rather than as members,
# because in this repository those two prefixes name negative controls and
# measurement instruments, whose entire output IS the evidence — a control that
# prints `4 RED` and loses which four has told you nothing. A family cannot fall
# out of date the way `.4`'s member list did.
#
# TWO EXEMPTIONS, each with a reason rather than by omission:
#   · `ram_guard.sh --log` — the clause below; the log keeps the transcript.
#   · `commit_slice.sh` — ruled ALLOWED at `.4` and NOT reversed here. The
#     message-destruction fault is structurally impossible through it (it clears
#     the brief itself, only on a landed commit), its `EXIT <n>` line carries the
#     status, and its transcript is the doctrine driver's — cheap, idempotent and
#     re-runnable. That is a different cost from a lost `cargo test` transcript.
#     The probe asserts this exemption as a MUST-ALLOW row so reversing it is a
#     visible act.
VERIFY_HEAD='^[[:space:]]*(cargo[[:space:]]+(test|check|clippy|build|fmt|insta|run)|mdbook[[:space:]]+build|git[[:space:]]+(--no-pager[[:space:]]+)?(commit|push)([[:space:]]|$)|(bash[[:space:]]+|sh[[:space:]]+|\./)?scripts/(check_[a-z_]+|control_[a-z_]+|measure_[a-z_]+|verify_[a-z_]+|negative_control|ram_guard|book_gate|ci_verdict|hygiene|pin_freshness)\.sh|(bash[[:space:]]+|sh[[:space:]]+|\./)?knowledge-map/scripts/check_[a-z_]+\.sh)'

# The segment finder returns only segments containing a shell pipe.
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || exit 0
segments="$(printf '%s' "${cmd}" | python3 -B "${script_dir}/pipeline_segments.py" 2>/dev/null)" || exit 0

found=0
while IFS= read -r seg; do
  [[ "${seg}" =~ ${VERIFY_HEAD} ]] || continue
  # With --log, ram_guard keeps the full transcript and prints its own
  # verdict. Keep checking later commands after a logged pipeline.
  if [[ "${seg}" =~ ^[[:space:]]*(bash[[:space:]]+|sh[[:space:]]+|\./)?scripts/ram_guard\.sh ]] &&
     [[ "${seg}" =~ (^|[[:space:]])--log([[:space:]]|=) ]]; then
    continue
  fi
  found=1
  break
done <<< "${segments}"

[ "${found}" -eq 1 ] || exit 0

cat >&2 <<'MSG'
BLOCKED: piping this command destroys its exit status.

A pipeline's status is the LAST stage's, so `cargo test | tail -25` reports
tail's status — 0, always — and a failing run reads as a pass. This has now
happened three times in this repository (see the KM card
docs/knowledge/gated-workflow-shell-gotchas.md, and
LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b, where the truncation also hid 14 of
17 `test result:` lines including the byte-identical snapshot guard).

Use one of these instead:

  # 1. preferred for heavy runs — full log kept, bounded summary printed,
  #    and the LAST line is `ram_guard: EXIT <n>`, which survives any pipe:
  scripts/ram_guard.sh --threshold 90 --log .cache/run.log -- cargo test

  # 2. any command: redirect, then read the status on its own line
  cargo test > .cache/run.log 2>&1; echo "EXIT=$?"; tail -25 .cache/run.log

  # 3. committing: never pipe it, and never sequence the cleanup by hand —
  #    this runs COMMIT.md steps 7-9 and clears the brief ONLY on success:
  scripts/commit_slice.sh

For `git commit` the stake is higher than a verdict. A piped commit reports 0
even when the hook rejected it, so a following `&& truncate -s 0 brief` — the
form that is SAFE unpiped, because `&&` short-circuits — runs anyway and
destroys a message that never landed. The brief is gitignored, so no past state
of it exists anywhere (measured: scripts/probe_commit_slice.sh, shapes C and D).

Filtering afterwards is fine — it is filtering *the command itself* that loses
the verdict. If this fired on something it should not, the head allowlist is in
scripts/hooks/block_status_destroying_pipe.sh (UNGATED-PRACTICE-AUDIT.3 wrote it;
.4 added the git commit / git push heads).
MSG
exit 2
