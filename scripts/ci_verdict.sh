#!/usr/bin/env bash
#
# scripts/ci_verdict.sh — read CI's verdict for a commit, and DISCRIMINATE.
#
# COMMIT.md step 11 carries the owner directive of 2026-08-17 (decision 0041 §(g)):
# "whenever you push you should always monitor that the ensuing CI passes, if fails
# you should investigate and fix any issue." It binds every push. Decision 0057
# records that no gate can carry it — DOCTRINE_ENFORCEMENT.md §4(3) requires every
# check to be deterministic and network-free, while CI's verdict lives behind an API
# and does not exist for an unpushed commit — so the obligation is discharged by a
# human or an agent running something. This is that something.
#
# ── THE FAULT THIS REMOVES ────────────────────────────────────────────────────
#
# Step 11 prescribed `gh run watch --exit-status`. In a NON-INTERACTIVE session —
# which is every agent session and every script — that command needs a run id it
# has no way to guess, so it exits 1 printing:
#
#   run ID required when not running interactively
#
# and watches nothing. Its exit code is then not a verdict: a caller treating
# nonzero as "CI FAILED" reports a red run that never ran, and a caller treating it
# as best-effort reports nothing at all. That is TOOLBOX.md §6's exit-code
# conflation arriving in the workflow instead of in a control, and it is why
# CI-GATE-HEALTH.6 was the first leaf ever to read a CI verdict here.
#
# ── THREE OUTCOMES, NEVER TWO ─────────────────────────────────────────────────
#
#   exit 0  every run for the commit CONCLUDED and none failed
#   exit 1  at least one run CONCLUDED in a failing state — a defect, and 0041 §(a)
#           says it takes a task-tree leaf
#   exit 2  COULD NOT DETERMINE — no `gh`, not authenticated, no run exists for this
#           commit, a run still in progress at the deadline, or an unreadable reply
#
# The third is the one that must exist. Collapsing "could not determine" into
# either of the others is how a directive becomes decorative: folded into failure
# it cries wolf on every network hiccup and is ignored within a week; folded into
# success it reports a green CI for a commit that was never pushed.
#
# ── THE ABBREVIATED-SHA TRAP, WHICH IS WHY THE SHA IS RESOLVED HERE ───────────
#
# `gh run list --commit` matches on the FULL 40-character sha and returns an empty
# array for an abbreviated one — measured: `--commit afafc1a` gives `[]` while
# `--commit afafc1a7207a8d0da613502673e9e4794fc09c88` gives three runs. An empty
# array is indistinguishable from "this commit was never pushed", so a caller
# passing a short sha would silently get the no-runs path. Every revision is
# therefore resolved through `git rev-parse` before it reaches `gh`.
#
# ── USAGE ─────────────────────────────────────────────────────────────────────
#   scripts/ci_verdict.sh [--sha <rev>] [--timeout-seconds N] [--interval N]
#
#   --sha              any revision git understands (default: HEAD)
#   --timeout-seconds  give up waiting and report exit 2 (default: 900)
#   --interval         seconds between polls (default: 15)
#
# The LAST line is always `ci_verdict: EXIT <n>`, as CONTENT — same reason
# scripts/ram_guard.sh and scripts/commit_slice.sh do it: a pipeline reports its
# last stage's status, so the verdict has to survive being piped.
#
# CI_VERDICT_FIXTURE=<file> replaces the `gh` call with the contents of that file
# (one JSON array per poll, or a single array reused). It is the seam the control
# uses, and it is honest about what it does NOT cover: the classification is
# exercised on real recorded payloads, the `gh` invocation itself is not.
#
# Owned by CI-GATE-HEALTH.17.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || { echo "ci_verdict: cannot enter repo root $ROOT" >&2; exit 2; }

rev="HEAD"
timeout_seconds=900
interval=15

while [ $# -gt 0 ]; do
  case "$1" in
    --sha)             rev="${2:?--sha needs a revision}"; shift 2 ;;
    --timeout-seconds) timeout_seconds="${2:?--timeout-seconds needs a number}"; shift 2 ;;
    --interval)        interval="${2:?--interval needs a number}"; shift 2 ;;
    -h|--help)         sed -n '48,62p' "$0" >&2; exit 2 ;;
    *)                 echo "ci_verdict: unknown argument: $1" >&2; exit 2 ;;
  esac
done

# The verdict line is ALWAYS the last thing written, on stdout.
report_and_exit() { printf 'ci_verdict: EXIT %s\n' "$1"; exit "$1"; }

note() { printf 'ci_verdict: %s\n' "$1"; }
warn() { printf 'ci_verdict: %s\n' "$1" >&2; }

case "$timeout_seconds$interval" in
  *[!0-9]*) warn "--timeout-seconds and --interval take integers"; report_and_exit 2 ;;
esac
[ "$interval" -gt 0 ] || { warn "--interval must be positive"; report_and_exit 2; }

FIXTURE="${CI_VERDICT_FIXTURE:-}"

# ---------------------------------------------------------------- the commit
if [ -n "$FIXTURE" ]; then
  sha="0000000000000000000000000000000000000000"
else
  sha="$(git rev-parse --verify "${rev}^{commit}" 2>/dev/null)" || {
    warn "'$rev' does not resolve to a commit in this repository"
    report_and_exit 2
  }
  case "$sha" in
    [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f]*) ;;
    *) warn "git rev-parse returned something that is not a sha: '$sha'"; report_and_exit 2 ;;
  esac
  [ "${#sha}" -eq 40 ] || {
    warn "resolved sha is ${#sha} characters, not 40 — gh matches only the full sha"
    report_and_exit 2
  }
fi

# ---------------------------------------------------------------- the source
if [ -z "$FIXTURE" ] && ! command -v gh >/dev/null 2>&1; then
  warn "the GitHub CLI (gh) is not installed, so CI's verdict cannot be read here."
  warn "This is NOT a statement about CI. Install gh, or read the run at"
  warn "  https://github.com/rdje/anvil/actions"
  report_and_exit 2
fi
if [ -n "$FIXTURE" ] && [ ! -f "$FIXTURE" ]; then
  warn "CI_VERDICT_FIXTURE points at no file: $FIXTURE"
  report_and_exit 2
fi

fetch_runs() {
  if [ -n "$FIXTURE" ]; then
    cat "$FIXTURE"
  else
    gh run list --commit "$sha" \
       --json databaseId,workflowName,status,conclusion 2>/dev/null
  fi
}

# Classify one payload. Prints a human report; echoes one verdict token on the
# last line: done-ok | done-failed | pending | unreadable | none.
classify() {
  python3 - "$1" <<'PY'
import json
import sys

# GitHub's conclusion vocabulary, split THREE ways rather than two. An unknown
# token is deliberately NOT benign: a conclusion this script has never heard of
# is a thing it cannot classify, and silently calling it success is how a reader
# gets a green verdict for something nobody looked at. It lands in the same
# could-not-determine bucket as a missing `gh`.
FAILING = {"failure", "cancelled", "timed_out", "startup_failure", "action_required"}
BENIGN = {"success", "skipped", "neutral", "stale"}
try:
    runs = json.loads(sys.argv[1] or "")
except Exception:
    print("the reply could not be parsed as JSON")
    print("unreadable")
    raise SystemExit(0)
if not isinstance(runs, list):
    print("the reply was not a JSON array")
    print("unreadable")
    raise SystemExit(0)
if not runs:
    # NOT a pass. An unpushed commit and a pushed one whose runs are invisible
    # look identical from here, and neither is "CI is green".
    print("no workflow run exists for this commit")
    print("none")
    raise SystemExit(0)

pending, failed, unknown = [], [], []
for r in runs:
    name = r.get("workflowName") or r.get("name") or "?"
    status, concl = r.get("status"), r.get("conclusion")
    if status != "completed" or not concl:
        pending.append(name)
        print(f"  {name}: {status}")
        continue
    print(f"  {name}: {concl}")
    if concl in FAILING:
        failed.append((name, concl, r.get("databaseId")))
    elif concl not in BENIGN:
        unknown.append((name, concl))

if unknown:
    for name, concl in unknown:
        print(f"UNCLASSIFIABLE: {name} concluded {concl!r}, which this script does not know")
    print("unreadable")
elif pending:
    print("pending")
elif failed:
    for name, concl, rid in failed:
        print(f"FAILED: {name} concluded {concl}"
              + (f" — gh run view {rid} --log-failed" if rid else ""))
    print("done-failed")
else:
    print("done-ok")
PY
}

# ---------------------------------------------------------------- the wait
note "commit $sha"
[ -n "$FIXTURE" ] && note "fixture mode: $FIXTURE (no gh call)"

deadline=$(( SECONDS + timeout_seconds ))
last_verdict="unreadable"
while :; do
  payload="$(fetch_runs)"
  report="$(classify "$payload")"
  last_verdict="$(printf '%s\n' "$report" | tail -1)"
  body="$(printf '%s\n' "$report" | sed '$d')"
  [ -n "$body" ] && printf '%s\n' "$body"

  case "$last_verdict" in
    done-ok)
      note "every run for this commit concluded, none failed"
      report_and_exit 0 ;;
    done-failed)
      warn "CI FAILED for $sha — a red run is a defect and takes a task-tree leaf (0041 §(a))"
      report_and_exit 1 ;;
    none)
      warn "no run exists for $sha. Has it been pushed? This is NOT a green verdict."
      report_and_exit 2 ;;
    unreadable)
      warn "could not read a verdict from the GitHub API (auth? network?)."
      warn "This is NOT a statement about CI."
      report_and_exit 2 ;;
    pending)
      if [ "$SECONDS" -ge "$deadline" ]; then
        warn "still in progress after ${timeout_seconds}s — giving up WITHOUT a verdict."
        warn "This is NOT a statement about CI. Re-run, or raise --timeout-seconds."
        report_and_exit 2
      fi
      [ -n "$FIXTURE" ] && { warn "fixture is pending and cannot change; not polling"; report_and_exit 2; }
      sleep "$interval" ;;
    *)
      warn "the classifier returned an unrecognised token: '$last_verdict'"
      report_and_exit 2 ;;
  esac
done
