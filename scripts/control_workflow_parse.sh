#!/usr/bin/env bash
#
# scripts/control_workflow_parse.sh — the negative control for WORKFLOW-PARSE.
#
# WHY A CONSTRUCTED FIXTURE (decision 0047 rung R1). A control has three legs: the
# check CAN fire, it fires on the RIGHT input, and THE EXPERIMENT RAN AT ALL. Only
# the third fails silently, and only in a mutation (`sed -i` / `perl -pi` exit 0
# whether or not they matched). A fixture has no match step, so that cannot happen
# here. It is also why the real repository is never touched by this control.
#
# THE HEADLINE ROW IS THE REAL DEFECT, NOT A SYNTHETIC ONE. Row 1 replays the
# exact line that landed on 2026-06-21 and kept CI's self-test workflow from ever
# being scheduled — an ordinary one-line shell step whose message contains a
# colon and a space. If this control ever stops firing on that line, the gate has
# stopped protecting the thing it was written for.
#
# THE SILENT ROWS ARE THE HALF THAT KEEPS A GATE ALIVE. A check that cries wolf
# gets argued with, then disabled, then deleted, taking its real coverage with
# it. So every plausible false positive is asserted silent: the same message as a
# BLOCK scalar (the actual repair), the same message QUOTED, a colon with no
# following space (legal in a plain scalar), a `on:` key that YAML 1.1 reads as
# the boolean true, and a multi-document file.
#
# READ THE EXIT CODE, NOT ITS SIGN. `1` is a breach, `0` is silent, anything else
# means the CHECK IS BROKEN — bash uses 2 for a syntax error and 126/127 for an
# unrunnable file, and none of those is a verdict. That distinction is not
# theoretical: scripts/control_markdown_tables.sh reported four PASSes it had not
# earned before it was added there (MARKDOWN-TABLE-CONTINUITY.4).
#
# EXIT 0 iff every row's observed verdict matched its declared expectation.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CHECK="${ROOT}/scripts/check_workflow_parse.sh"
SANDBOX="${ROOT}/.cache/control-workflow-parse"

pass=0; fail=0
say() { printf 'control-workflow-parse: %s\n' "$1"; }

[ -x "${CHECK}" ] || { say "FAIL: ${CHECK} is missing or not executable"; exit 1; }

rm -rf "${SANDBOX}"
mkdir -p "${SANDBOX}/scripts" "${SANDBOX}/.github/workflows"
cp "${CHECK}" "${SANDBOX}/scripts/check_workflow_parse.sh"
( cd "${SANDBOX}" && git init -q . && git config user.email c@example.invalid && git config user.name control )

# case <name> <fires|silent> <workflow body>
case_run() {
  local name="$1" expect="$2" body="$3" status observed
  printf '%s' "${body}" > "${SANDBOX}/.github/workflows/case.yml"
  ( cd "${SANDBOX}" && git add -A >/dev/null 2>&1 )
  ( cd "${SANDBOX}" && bash scripts/check_workflow_parse.sh >/dev/null 2>&1 )
  status=$?
  observed="silent"
  if [ "${status}" -eq 1 ]; then
    observed="fires"
  elif [ "${status}" -ne 0 ]; then
    say "FAIL  ${name}  (the CHECK IS BROKEN — exit ${status}, not a verdict)"
    ( cd "${SANDBOX}" && bash scripts/check_workflow_parse.sh 2>&1 >/dev/null | head -3 | sed 's/^/control-workflow-parse:        /' )
    fail=$((fail + 1))
    return
  fi
  if [ "${observed}" = "${expect}" ]; then
    say "PASS  ${name}  (expected ${expect}, exit ${status})"
    pass=$((pass + 1))
  else
    say "FAIL  ${name}  (expected ${expect}, observed ${observed}, exit ${status})"
    fail=$((fail + 1))
  fi
}

# --- must FIRE ---------------------------------------------------------------

# The real 2026-06-21 defect, verbatim in shape: a plain scalar containing ": ".
case_run 'THE REAL DEFECT: plain scalar containing a colon-space' fires \
'name: Case
on: push
jobs:
  a:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Self-test skipped clean: no downstream tools on the runner."
'
case_run 'a tab used for indentation (YAML forbids tabs)' fires \
'name: Case
on: push
jobs:
	a:
	  runs-on: ubuntu-latest
'
case_run 'an unclosed quote' fires \
'name: Case
on: push
jobs:
  a:
    runs-on: "ubuntu-latest
'
case_run 'a duplicated indentation error' fires \
'name: Case
on: push
jobs:
  a:
   runs-on: ubuntu-latest
     steps: []
'
# Anti-vacuity: a file that PARSES but carries no document must not read as clean.
case_run 'an empty file parses to zero documents' fires ''
case_run 'a document whose root is not a mapping' fires \
'- just
- a
- sequence
'

# --- must stay SILENT --------------------------------------------------------

# The actual repair .2 applied: the same message as a block scalar.
case_run 'THE REPAIR: the same message as a block scalar' silent \
'name: Case
on: push
jobs:
  a:
    runs-on: ubuntu-latest
    steps:
      - run: |
          echo "Self-test skipped clean: no downstream tools on the runner."
'
case_run 'the same message, quoted' silent \
'name: Case
on: push
jobs:
  a:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Self-test skipped clean - no downstream tools"
'
case_run 'a colon with NO following space is legal in a plain scalar' silent \
'name: Case
on: push
jobs:
  a:
    runs-on: ubuntu-latest
    steps:
      - run: echo http://example.invalid/x
'
case_run 'the on: key that YAML 1.1 reads as the boolean true' silent \
'name: Case
on:
  push:
    branches: [main]
jobs:
  a:
    runs-on: ubuntu-latest
'
case_run 'a multi-document file (parse_stream reads them all)' silent \
'---
name: One
on: push
jobs: {}
---
name: Two
on: push
jobs: {}
'

# --- THE ABSENCE OF A PARSER MUST BE A LOUD FAILURE, NEVER A SKIP ------------
#
# CI-GATE-HEALTH.7 settled this in advance rather than discovering it: a check
# that degrades to "the file exists" when no parser is installed is the §9
# vacuity failure, and it would degrade exactly on a fresh clone or a bare
# runner — where a backstop matters most. So it is asserted, not assumed.
#
# The probe builds a PATH containing every tool the check needs EXCEPT ruby.
# Trimming PATH is not enough on macOS, where ruby lives in /usr/bin beside git.
printf 'name: C\non: push\njobs: {}\n' > "${SANDBOX}/.github/workflows/case.yml"
( cd "${SANDBOX}" && git add -A >/dev/null 2>&1 )
rm -rf "${SANDBOX}/nobin"; mkdir -p "${SANDBOX}/nobin"
for t in git grep awk sed cat head tr dirname basename env; do
  p="$(command -v "${t}" 2>/dev/null)" || continue
  [ -n "${p}" ] && ln -sf "${p}" "${SANDBOX}/nobin/${t}"
done
if [ -e "${SANDBOX}/nobin/ruby" ]; then
  say "FAIL  no-parser probe: the shim PATH still contains ruby — the probe is broken"
  fail=$((fail + 1))
else
  noparser_out="$( cd "${SANDBOX}" && env -i PATH="${SANDBOX}/nobin" HOME="${SANDBOX}" \
    /bin/bash scripts/check_workflow_parse.sh 2>&1 )"
  noparser_status=$?
  if [ "${noparser_status}" -eq 1 ] && printf '%s' "${noparser_out}" | grep -q 'no YAML parser available'; then
    say "PASS  a missing parser FAILS LOUDLY and names itself (never a silent skip)"
    pass=$((pass + 1))
  else
    say "FAIL  no-parser probe: exit ${noparser_status}, and the message did not name the missing parser"
    printf '%s\n' "${noparser_out}" | head -3 | sed 's/^/control-workflow-parse:        /'
    fail=$((fail + 1))
  fi
fi

# --- anti-vacuity: an empty file LIST must fail, not read as clean -----------
rm -f "${SANDBOX}/.github/workflows/case.yml"
( cd "${SANDBOX}" && git rm -q --cached .github/workflows/case.yml >/dev/null 2>&1 )
( cd "${SANDBOX}" && bash scripts/check_workflow_parse.sh >/dev/null 2>&1 )
empty_status=$?
if [ "${empty_status}" -eq 1 ]; then
  say "PASS  no tracked workflow at all fails rather than passing vacuously"
  pass=$((pass + 1))
elif [ "${empty_status}" -eq 0 ]; then
  say "FAIL  an empty file list PASSED — the gate would be silent on a broken scan"
  fail=$((fail + 1))
else
  say "FAIL  empty file list: the CHECK IS BROKEN (exit ${empty_status}, not a verdict)"
  fail=$((fail + 1))
fi

say "-----"
say "${pass} passed, ${fail} failed"
[ "${fail}" -eq 0 ] || exit 1
exit 0
