#!/usr/bin/env bash
#
# scripts/commit_slice.sh — run COMMIT.md steps 7–9 as ONE unit, so the commit
# message file is emptied if and ONLY IF the commit actually landed.
#
# A staged change under src/, or to Cargo.toml or Cargo.lock, first has to pass every test
# target but tests/pipeline.rs and tests/book_examples.rs, or the commit is refused.
#
# Usage:
#   scripts/commit_slice.sh [--brief FILE] [-- <extra git commit args>]
#
#   --brief FILE   the message file (default: git_message_brief.txt at the repo
#                  root). Repository-relative, resolved from this script's own
#                  location, so the checkout can be moved or renamed.
#
# Exit status: git commit's own status, or 2 on a usage / precondition refusal.
#
# ── THE FAULT THIS REMOVES, AND THE MEASUREMENT THAT PINNED IT ────────────────
#
# COMMIT.md prescribes two separate hand-run steps — step 7 `git commit -F
# git_message_brief.txt`, step 8 `truncate -s 0 git_message_brief.txt`. Getting
# them in the wrong relationship destroys a message that never landed, and the
# damage is total: the brief is gitignored, so no past state of it survives
# anywhere in the repository.
#
# [[gated-workflow-shell-gotchas]] recorded the hazard as
# `git commit -F brief && truncate -s 0 brief`. UNGATED-PRACTICE-AUDIT.4 tested
# that claim in a sandbox repo with a rejecting pre-commit hook instead of
# trusting it, and the card was WRONG about the mechanism:
#
#   A  git commit -F b && truncate -s 0 b     rejected → status 1, brief INTACT
#   B  git commit -F b ;  truncate -s 0 b     rejected → status 0, brief EMPTIED
#   C  git commit -F b | tail -5 && truncate  rejected → status 0, brief EMPTIED
#   D  git commit -F b | tail -5 ⏎ truncate   rejected → status 0, brief EMPTIED
#   E  (control, hook accepts) A              accepted → status 0, brief emptied
#
# `&&` is the SAFE form: a rejected commit short-circuits and the truncate never
# runs. What is unsafe is `;`, an unconditional next command, or a PIPED commit —
# and C is the one that matters, because the pipe silently converts the safe form
# into an unsafe one. The two halves of that card were never independent: the
# piped-exit-status fault CREATES the cleanup fault. Shape D is the one that ran
# live in this repository at e0a71bd and 75eb48d.
#
# Decision 0047's R1 — prefer a form where the failure CANNOT occur over a rule
# that must be remembered — is why this is a script and not a fourth restatement
# of the rule. Here the ordering is not the author's to get right: the truncate
# is guarded by the commit's own status, in one process, every time.
#
# ── WHY THE LAST LINE IS `commit_slice: EXIT <n>` ─────────────────────────────
# Same reason as scripts/ram_guard.sh: a pipeline reports its LAST stage's
# status, so `commit_slice.sh | tail` would otherwise hand the caller a 0. The
# verdict is therefore also written as CONTENT on the final line, where `tail`
# keeps it. That is what makes this script safe to leave OUT of the
# scripts/hooks/block_status_destroying_pipe.sh head allowlist.
#
# ── WHAT THIS DELIBERATELY DOES NOT CHECK ─────────────────────────────────────
# It does not assert the brief is untracked. `.gitignore` already owns that and
# has held it for the whole of history (measured at UNGATED-PRACTICE-AUDIT.1:
# 0 of 811 commits ever tracked the file). A second mechanism for a job with a
# perfect record is the over-gating this tree's Non-Goals call a defect
# (feedback_full_factorization), so the omission is deliberate, not an oversight.
#
# Owned by UNGATED-PRACTICE-AUDIT.4.
set -uo pipefail

# Anchor to the git repository the CALLER is in, not to this script's own
# checkout. Both satisfy CLAUDE.md §12 (repository-root-relative, so the
# checkout can be moved); this one is additionally correct when the script is
# copied into another project, and it is the only form the control can exercise
# — scripts/probe_commit_slice.sh caught the `dirname $0/..` version passing
# FOUR sandbox rows VACUOUSLY, by jumping back to ANVIL's own root and refusing
# on a brief that was never the one under test.
ROOT="$(git rev-parse --show-toplevel 2>/dev/null)"
[ -n "${ROOT}" ] || { echo "commit_slice: not inside a git repository" >&2; exit 2; }
cd "${ROOT}" || { echo "commit_slice: cannot enter repo root ${ROOT}" >&2; exit 2; }

brief="git_message_brief.txt"
while [ $# -gt 0 ]; do
  case "$1" in
    --brief) brief="${2:?--brief needs a FILE}"; shift 2;;
    --) shift; break;;
    -h|--help) sed -n '3,12p' "$0" >&2; exit 2;;
    *) break;;
  esac
done

# The verdict line is ALWAYS the last thing written, on stdout.
report_and_exit() { printf 'commit_slice: EXIT %s\n' "$1"; exit "$1"; }

[ -f "${brief}" ] || {
  echo "commit_slice: no message file at ${brief} — write it first (COMMIT.md step 5)" >&2
  report_and_exit 2
}

# An empty brief is refused rather than committed. It is the DOWNSTREAM DAMAGE of
# the very fault this script exists to remove: once a message has been destroyed,
# the next thing that happens is a commit with no message.
if [ -z "$(tr -d '[:space:]' < "${brief}")" ]; then
  echo "commit_slice: ${brief} is empty — nothing to commit with." >&2
  echo "commit_slice: write the message (COMMIT.md step 5) before committing." >&2
  report_and_exit 2
fi

# A change to the source has to pass the tests that read what it builds before it lands.
# TRUST-HARDENING.37 broke a test in the tool_matrix binary, and 6 commits carried it
# because the checks chosen for each slice never ran that target. So this runs every
# target but the two slow ones, read from tests/ so that a new target joins by existing.
# Measured then: about 36 s once built, against about 4 minutes for those two, and
# COMMIT.md says when to run them by hand. No pipe into `grep -q`: under pipefail, an
# early exit can read as no match, and that is a check silently skipped.
source_tests=(cargo test --release --no-fail-fast --lib --bins)
for target in tests/*.rs; do
  [ -e "${target}" ] || continue
  name="$(basename "${target}" .rs)"
  case "${name}" in
    pipeline|book_examples) ;;
    *) source_tests+=(--test "${name}") ;;
  esac
done
if grep -qE '^(src/|Cargo\.(toml|lock)$)' <<< "$(git --no-pager diff --cached --name-only)"; then
  tests_log=".cache/scratch/commit-slice/tests.log"
  mkdir -p "$(dirname "${tests_log}")"
  echo "commit_slice: source changed, running: ${source_tests[*]}"
  if ! "${source_tests[@]}" > "${tests_log}" 2>&1; then
    echo "commit_slice: TESTS FAILED, nothing was committed and ${brief} is left INTACT." >&2
    grep -E '^test .* FAILED$|^error(\[|:)' "${tests_log}" >&2
    echo "commit_slice: full log: ${tests_log}" >&2
    report_and_exit 2
  fi
fi

git --no-pager commit -F "${brief}" "$@"
status=$?

if [ "${status}" -ne 0 ]; then
  echo "commit_slice: COMMIT FAILED (status ${status}) — ${brief} left INTACT." >&2
  echo "commit_slice: your message is still there; fix the cause and re-run." >&2
  report_and_exit "${status}"
fi

# Portable truncate: `truncate(1)` is GNU coreutils and is NOT in a stock macOS
# base system (on this host it resolves only through a Homebrew gnubin path).
# `: >` is the POSIX shell equivalent and needs no external binary.
: > "${brief}" || { echo "commit_slice: commit landed but could not clear ${brief}" >&2; report_and_exit 1; }

git --no-pager log -1 --oneline
report_and_exit 0
