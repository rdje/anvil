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

# ── SEGMENT FIRST, THEN MATCH — and this is a REPAIR, not a refinement ────────
# The first draft asked two independent questions of the whole command string:
# "is there a pipe anywhere?" and "is there a verification head anywhere?" That
# fires when the two are unrelated, and it did so within minutes of going live:
# a `python3 - <<'PY' … PY` heredoc whose body was a MARKDOWN TABLE ROW supplied
# the pipes, while a correctly-redirected `check_markdown_tables.sh > log 2>&1`
# elsewhere in the same command supplied the head. Nothing was wrong with that
# command. A gate that cries wolf gets argued with and then deleted, taking its
# real coverage with it (DOCTRINE_ENFORCEMENT.md §9), so the predicate must
# require the head and the pipe to be in the SAME pipeline.
#
# Two steps: drop heredoc bodies (they are data, not commands), then split into
# segments on `;`, `&&`, `||` and newlines. A segment is a pipeline; the head
# must START one and the pipe must be IN that same one.

# Heredoc bodies are NOT stripped, deliberately. A stripper needs a tag-matching
# state machine, which is more fragile than the thing it protects — and this hook
# must never be the reason a session breaks. Segmentation already handles the
# observed case: the head must START a segment, and a heredoc line carrying table
# pipes starts with `|`, not with `cargo`. Residual limit, stated rather than
# hidden: a heredoc body line that both begins with a verification head and
# contains a pipe would be a false positive. Nothing in this repository does that,
# and the remedy if it ever happens is to redirect rather than pipe anyway.
#
# The verification heads. Deliberately a short, explicit allowlist.
VERIFY_HEAD='^[[:space:]]*(cargo[[:space:]]+(test|check|clippy|build|fmt|insta|run)|mdbook[[:space:]]+build|(bash[[:space:]]+|sh[[:space:]]+|\./)?scripts/(check_[a-z_]+|negative_control|verify_[a-z_]+|ram_guard)\.sh|(bash[[:space:]]+|sh[[:space:]]+|\./)?knowledge-map/scripts/check_[a-z_]+\.sh)'

# Split into pipeline segments on ; && || and newlines, then test each one.
offender=""
while IFS= read -r seg; do
  [ -n "${seg}" ] || continue
  # A pipe into a further stage within THIS segment. `|&` is not one for us.
  printf '%s' "${seg}" | grep -Eq '\|[^|&]' || continue
  # Strip a leading `cd …` that the split left attached to nothing.
  seg="$(printf '%s' "${seg}" | sed -E 's/^[[:space:]]*cd[[:space:]]+[^|]+$//')"
  printf '%s' "${seg}" | grep -Eq "${VERIFY_HEAD}" || continue
  offender="${seg}"
  break
done <<EOF
$(printf '%s\n' "${cmd}" | awk '{ gsub(/&&|\|\||;/, "\n"); print }')
EOF

[ -n "${offender}" ] || exit 0
head_cmd="${offender}"

# ram_guard is exempt ONLY WITH --log, and the narrowness is measured rather
# than cautious. Its `EXIT <n>` last line means the STATUS survives a pipe — but
# the fault has two halves, and that fixes one. At
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b the same `| tail -25` also
# truncated 90,956 B of log to 1,216 B, keeping 3 of 17 `test result:` lines and
# dropping the byte-identical snapshot guard among the 14 it lost. A correct
# verdict with no transcript is still not evidence. `--log` keeps the full
# output on disk and prints a deliberate bounded summary, so it answers both
# halves; bare ram_guard answers only the first and is therefore still blocked.
if printf '%s' "${head_cmd}" | grep -Eq '^[[:space:]]*(bash[[:space:]]+|sh[[:space:]]+|\./)?scripts/ram_guard\.sh'; then
  printf '%s' "${head_cmd}" | grep -Eq '(^|[[:space:]])--log([[:space:]]|=)' && exit 0
fi

cat >&2 <<'MSG'
BLOCKED: piping a verification command destroys its exit status.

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

Filtering afterwards is fine — it is filtering *the command itself* that loses
the verdict. If this fired on something it should not, the head allowlist is in
scripts/hooks/block_status_destroying_pipe.sh (owned by UNGATED-PRACTICE-AUDIT.3).
MSG
exit 2
