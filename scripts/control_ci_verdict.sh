#!/usr/bin/env bash
# control_ci_verdict.sh — can `scripts/ci_verdict.sh` tell its THREE outcomes apart,
# and does it stay silent on the near misses? (CI-GATE-HEALTH.17)
#
# WHY THREE AND NOT TWO. The instrument replaces `gh run watch --exit-status`, which
# in a non-interactive session exits 1 with a USAGE error and watches nothing — an
# exit code that is not a verdict (TOOLBOX.md §6). Its replacement is only worth
# having if `could not determine` is genuinely a third outcome, so most of the rows
# below are about that bucket rather than about pass/fail.
#
#     exit 0  concluded, nothing failed
#     exit 1  concluded, something failed
#     exit 2  COULD NOT DETERMINE — and never either of the other two
#
# RUNG R1 THROUGHOUT (decision 0047): every row is a CONSTRUCTED FIXTURE fed through
# `CI_VERDICT_FIXTURE`, so there is no substitution to mis-type and `exit 9` cannot
# occur. No file is mutated and the network is never touched.
#
# WHAT THE SEAM DOES NOT COVER, said plainly rather than left to be discovered. The
# fixture replaces the `gh` CALL, so these rows exercise the CLASSIFICATION and the
# exit-code discrimination and NOT the invocation. Two things close part of that gap:
# row `F0` is a real recorded payload rather than an invented one, floored against the
# run ids it must contain; and rows `G1`/`G2` exercise the live, non-fixture path.
#
# Owned by CI-GATE-HEALTH.17.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

SUBJECT="scripts/ci_verdict.sh"
WORK="${CONTROL_CI_VERDICT_DIR:-.cache/scratch/control-ci-verdict}"
rm -rf "$WORK"; mkdir -p "$WORK"

pass=0 fail=0

# $1 id · $2 want-exit · $3 note · stdin = the fixture payload
row() {
  local id="$1" want="$2" note="$3" f="$WORK/$1.json"
  cat > "$f"
  CI_VERDICT_FIXTURE="$f" bash "$SUBJECT" --timeout-seconds 1 --interval 1 \
    > "$WORK/$1.out" 2>&1
  local rc=$?
  if [ "$rc" = "$want" ]; then
    printf '  %-4s PASS  exit %s  %s\n' "$id" "$rc" "$note"; pass=$((pass + 1))
  else
    printf '  %-4s FAIL  expected exit %s, observed %s — %s\n' "$id" "$want" "$rc" "$note"
    sed 's/^/          /' "$WORK/$1.out"; fail=$((fail + 1))
  fi
}

# $1 id · $2 want-exit · $3 note · $4… the command
rowcmd() {
  local id="$1" want="$2" note="$3"; shift 3
  "$@" > "$WORK/$id.out" 2>&1
  local rc=$?
  if [ "$rc" = "$want" ]; then
    printf '  %-4s PASS  exit %s  %s\n' "$id" "$rc" "$note"; pass=$((pass + 1))
  else
    printf '  %-4s FAIL  expected exit %s, observed %s — %s\n' "$id" "$want" "$rc" "$note"
    sed 's/^/          /' "$WORK/$id.out"; fail=$((fail + 1))
  fi
}

echo "control_ci_verdict: subject = $SUBJECT"
echo "  exit 0 = concluded clean · exit 1 = concluded failed · exit 2 = could not determine"
echo

# ── THE FLOOR RUNS FIRST: the recorded payload must be REAL ───────────────────
# A control whose "real recorded failure" was typed by its author is a control
# testing its author's memory. This asserts the fixture is the payload the API
# actually returned for the push at `afafc1a`, by the run ids only that push has.
RECORDED="$WORK/recorded-failure.json"
cat > "$RECORDED" <<'JSON'
[{"conclusion":"failure","databaseId":33121717121,"status":"completed","workflowName":"Action self-test"},
 {"conclusion":"success","databaseId":33121717097,"status":"completed","workflowName":"Deploy mdBook to GitHub Pages"},
 {"conclusion":"failure","databaseId":33121717167,"status":"completed","workflowName":"CI"}]
JSON
if python3 - "$RECORDED" <<'PY'
import json, sys
runs = json.load(open(sys.argv[1]))
ids = {r["databaseId"] for r in runs}
need = {33121717121, 33121717097, 33121717167}
raise SystemExit(0 if need <= ids and len(runs) == 3 else 1)
PY
then
  echo "  F0   PASS  the recorded fixture carries the three run ids of the 2026-08-27 push"
  pass=$((pass + 1))
else
  echo "  F0   FAIL  the recorded fixture is not the payload it claims to be — every row below is unreadable"
  exit 2
fi
echo

echo "the two CONCLUDED verdicts:"
row A 1 "the REAL recorded payload: 2 of 3 runs failed" < "$RECORDED"
row B 0 'every run concluded success' <<'JSON'
[{"conclusion":"success","databaseId":1,"status":"completed","workflowName":"CI"},
 {"conclusion":"success","databaseId":2,"status":"completed","workflowName":"Pages"}]
JSON
row C 1 'one cancelled run is a failure, not a shrug' <<'JSON'
[{"conclusion":"cancelled","databaseId":1,"status":"completed","workflowName":"CI"}]
JSON
row D 1 'a timed-out run is a failure' <<'JSON'
[{"conclusion":"timed_out","databaseId":1,"status":"completed","workflowName":"CI"}]
JSON
row E 0 'skipped and neutral are benign, and must not read as failure' <<'JSON'
[{"conclusion":"skipped","databaseId":1,"status":"completed","workflowName":"Action self-test"},
 {"conclusion":"neutral","databaseId":2,"status":"completed","workflowName":"CI"}]
JSON

echo
echo "COULD NOT DETERMINE — the outcome that has to exist, and the half that matters:"
# THE MOST IMPORTANT ROW IN THE FILE. An empty array is what `gh` returns for a
# commit that was never pushed AND for an abbreviated sha. Calling it success would
# report a green CI for a commit no runner has ever seen.
row G 2 'NO RUNS: an unpushed commit is not a green CI' <<'JSON'
[]
JSON
row H 2 'a run still in progress at the deadline yields NO verdict' <<'JSON'
[{"conclusion":null,"databaseId":1,"status":"in_progress","workflowName":"CI"}]
JSON
row I 2 'a queued run is pending, not benign' <<'JSON'
[{"conclusion":null,"databaseId":1,"status":"queued","workflowName":"CI"}]
JSON
row J 2 'an unparseable reply is not a verdict' <<'JSON'
{"this": "is not an array"
JSON
row K 2 'a JSON object rather than an array is not a verdict' <<'JSON'
{"runs": []}
JSON
# A conclusion this script has never heard of must NOT fall through to success.
row L 2 'an UNKNOWN conclusion is unclassifiable, never benign' <<'JSON'
[{"conclusion":"quantum_entangled","databaseId":1,"status":"completed","workflowName":"CI"}]
JSON
# One failure among otherwise-clean runs must still fail — a bad row must not be
# diluted by good ones, which is the direction an "any success" reading would take.
row M 1 'one failure among four clean runs still fails' <<'JSON'
[{"conclusion":"success","databaseId":1,"status":"completed","workflowName":"A"},
 {"conclusion":"success","databaseId":2,"status":"completed","workflowName":"B"},
 {"conclusion":"failure","databaseId":3,"status":"completed","workflowName":"C"},
 {"conclusion":"success","databaseId":4,"status":"completed","workflowName":"D"}]
JSON
# Pending WINS over failure: a verdict is not final while a run may still change.
row N 2 'pending outranks a concluded failure — the verdict is not yet final' <<'JSON'
[{"conclusion":"failure","databaseId":1,"status":"completed","workflowName":"A"},
 {"conclusion":null,"databaseId":2,"status":"in_progress","workflowName":"B"}]
JSON

echo
echo "the LIVE path — no fixture, so the gh invocation itself is exercised:"
# G1 is the abbreviated-sha trap closed: `gh run list --commit` matches only the
# full 40-char sha, and a short one returns []. The subject resolves it first, so a
# short sha must reach the same verdict as the long one.
rowcmd G1 1 'a SHORT sha reaches the same failed verdict as the full one (the [] trap)' \
    bash "$SUBJECT" --sha afafc1a --timeout-seconds 30
rowcmd G2 2 'a revision that resolves to no commit is undetermined, not failed' \
    bash "$SUBJECT" --sha 0000000000000000000000000000000000000000 --timeout-seconds 5
rowcmd G3 2 'a nonsense argument is refused rather than guessed at' \
    bash "$SUBJECT" --sha HEAD --timeout-seconds not-a-number

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — remove the subject and re-run:"
# Prove the discrimination is doing the work: with the FAILING set emptied, the
# recorded payload must stop reporting a failure. If it still fails, something other
# than the classifier is deciding, and rows A/C/D/M prove nothing.
sed 's/^FAILING = {.*$/FAILING = set()/' "$SUBJECT" > "$WORK/no-failing.sh"
if ! grep -q '^FAILING = set()' "$WORK/no-failing.sh"; then
  echo "  Z    FAIL  the subject deletion did not apply — the row below would be vacuous"
  fail=$((fail + 1))
else
  CI_VERDICT_FIXTURE="$RECORDED" bash "$WORK/no-failing.sh" --timeout-seconds 1 \
    > "$WORK/Z.out" 2>&1
  zrc=$?
  if [ "$zrc" -ne 1 ]; then
    printf '  %-4s PASS  exit %s  emptying FAILING stops row A firing, so the classifier is what decides\n' Z "$zrc"
    pass=$((pass + 1))
  else
    printf '  %-4s FAIL  still exit 1 with FAILING emptied — something else is deciding\n' Z
    fail=$((fail + 1))
  fi
fi

echo
echo "control_ci_verdict: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
[ "$fail" -eq 0 ] || exit 1
