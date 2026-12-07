#!/usr/bin/env bash
#
# scripts/control_markdown_tables.sh — the negative control for TABLE-RENDER-FIDELITY.
#
# WHY A CONSTRUCTED FIXTURE AND NOT A MUTATION (decision 0047, rung R1). A control
# has three legs: the check CAN fire, it fires on the RIGHT input, and THE
# EXPERIMENT RAN AT ALL — and only the third fails silently, in the one primitive
# a mutation needs (`sed -i` / `perl -pi` exit 0 whether or not they matched, so a
# mistyped substitution reads exactly like a check that correctly did not fire).
# A fixture has no match step, so that failure mode cannot occur here.
#
# The check reports three kinds of table damage:
#   A. OVER-SPLIT — a row inside a table with more cells than its header, whose
#      excess the GFM spec discards (OVERFLOW-DESTINATION-INSTRUMENTATION.7);
#   B. ORPHAN     — a line that reads as a table row and is in no table at all,
#      which renders as literal pipe-text or is absorbed into a preceding
#      blockquote by lazy continuation (MARKDOWN-TABLE-CONTINUITY.4).
#   C. SHORT      — a row with too few cells, leaving a column blank or shifting
#      content under a different heading.
#
# THE SILENT ROWS ARE THE HALF THAT MATTERS. A gate that cries wolf gets deleted
# and takes its real coverage with it, so every near-miss is asserted silent:
# a fenced pseudo-table, an indented-code pseudo-table, an escaped pipe, a row
# without a trailing pipe, and a blockquoted row outside the scan's scope.
#
# It copies the real check into a private directory under `.cache/scratch/`.
# A local Git stand-in supplies the fixture's tracked-file inventory.
#
# EXIT 0 iff every row's observed verdict matched its declared expectation.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CHECK="${ROOT}/scripts/check_markdown_tables.sh"

pass=0; fail=0
say() { printf 'control-md-tables: %s\n' "$1"; }

[ -x "${CHECK}" ] || { say "FAIL: ${CHECK} is missing or not executable"; exit 1; }

mkdir -p "${ROOT}/.cache/scratch" || exit 2
SANDBOX=$(mktemp -d "${ROOT}/.cache/scratch/control-markdown-tables.XXXXXXXX") || exit 2
trap 'rm -rf -- "$SANDBOX"' EXIT
mkdir -p "${SANDBOX}/scripts" "${SANDBOX}/bin" || exit 2
cp "${CHECK}" "${SANDBOX}/scripts/check_markdown_tables.sh" || exit 2
cp "${ROOT}/scripts/fixture_git_inventory.sh" "${SANDBOX}/bin/git" || exit 2
chmod +x "${SANDBOX}/bin/git" || exit 2

run_check() (
  cd "${SANDBOX}" || exit 2
  PATH="${SANDBOX}/bin:${PATH}" bash scripts/check_markdown_tables.sh
)

# case <name> <fires|silent> <file-body>
case_run() {
  local name="$1" expect="$2" body="$3" status
  printf '%s' "${body}" > "${SANDBOX}/case.md"
  printf 'case.md\n' > "${SANDBOX}/.fixture-tracked"
  # THE PIN IS NEUTRALISED FOR THE FIXTURE, NOT DISABLED. The live check pins the 4
  # short rows that cannot be repaired (two in a `sealed` task file, two in a `done`
  # one); this sandbox has neither, so the fixture's pin is the EMPTY set — 0 rows and
  # the digest of the empty listing. Row `M` below sweeps it back to prove the pin
  # itself can fire.
  MD_TABLES_SHORT_COUNT=0 \
      MD_TABLES_SHORT_SHA256=01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b \
      run_check >/dev/null 2>&1
  status=$?
  # A NONZERO EXIT IS NOT AUTOMATICALLY "THE CHECK FIRED", and conflating the two
  # is how this control first reported 4 PASSes it had not earned. The check exits
  # 1 on a breach; bash exits 2 on a SYNTAX ERROR, 126/127 on an unrunnable file.
  # An unescaped backtick inside a double-quoted message made every case exit 2,
  # and a bare `!= 0` test read that as the gate firing on all four defects while
  # the gate had not run at all — decision 0047's "the experiment never ran",
  # arriving through the verdict rather than through the mutation.
  local observed="silent"
  if [ "${status}" -eq 1 ]; then
    observed="fires"
  elif [ "${status}" -ne 0 ]; then
    say "FAIL  ${name}  (the CHECK IS BROKEN — exit ${status}, not a verdict)"
    run_check 2>&1 >/dev/null | head -3 | sed 's/^/control-md-tables:        /'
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

HDR='| A | B |
| --- | --- |
| one | clean |
'

# --- the assertions must FIRE on their own defect --------------------------
case_run 'A over-split row (a bare pipe in a cell)' fires \
"${HDR}| two | a | b |
"
case_run 'A content after the last column would be dropped' fires \
"${HDR}| two | a |## Changelog
"
case_run 'B orphan after a blank line' fires \
"${HDR}
| two | orphaned by a blank line |
"
case_run 'B orphan after a blockquote (lazy continuation)' fires \
"${HDR}
> a note in the middle of the table
| two | orphaned into the quote |
"
case_run 'B orphan with no table anywhere in the file' fires \
'# heading

| stray | row |
'

# --- and must stay SILENT on every plausible near-miss ---------------------
case_run 'clean table' silent "${HDR}"
case_run 'valid row without a trailing pipe' silent \
"${HDR}| two | no trailing pipe
"
case_run 'valid header without a trailing pipe' silent \
'| A | B
| --- | ---
| two | header has no trailing pipe |
'
case_run 'escaped pipe in a cell' silent \
"${HDR}| two | a \\| b |
"
case_run 'escaped pipe at the end of the last cell' silent \
"${HDR}"'| two | ends in \|
'
case_run 'repeated backslashes before an escaped pipe' silent \
"${HDR}"'| two | a \\| b |
'
# ROW REVERSED AT `-2.25`, AND THAT IS RECORDED RATHER THAN QUIETLY FLIPPED. This row
# asserted a short row SILENT, on the check's own reasoning that the spec pads it so
# nothing leaves the source. True of the renderer, false of the reader: a trailing loss
# blanks a column, a LEADING loss shifts every later cell under the wrong heading. The
# cry-wolf worry that justified the silence was measured and is absent — 11 short rows
# in 3,707. The near-miss rows below (fence, indented code, escaped pipe, blockquote)
# are untouched and still assert silence; only this one changed.
case_run 'short row: a TRAILING cell missing blanks a column the reader needs' fires \
"${HDR}| two |
"
# THE LEADING CASE IS THE ONE THAT MATTERS MORE, and it has its own row because the
# two failure modes are not the same defect. A three-column header with a row whose
# FIRST cell is gone renders `b` under `A` and `c` under `B` -- every value under the
# wrong heading, and nothing in the page says so. That is the shape that hit this
# repository four times in one session, twice inside the slice that registered it.
case_run 'short row: a LEADING cell missing shifts every value under the WRONG heading' fires \
'| A | B | C |
| --- | --- | --- |
| b | c |
'
case_run 'fenced pseudo-table' silent \
'# heading

```
| A | B |
| --- | --- |
| one | fenced example |
```
'
case_run 'indented-code pseudo-table' silent \
'# heading

    | A | B |
    | --- | --- |
    | one | indented example |
'
case_run 'blockquoted row (out of scope, stated at the check head)' silent \
'# heading

> | A | B |
> | --- | --- |
> | one | quoted |
'
case_run 'a paragraph that merely mentions a pipe' silent \
'# heading

Use `a | b` in a shell, not in a cell.
'

# A malformed file on disk stays outside the tracked inventory.
printf '%s\n' '| orphan | untracked |' > "${SANDBOX}/untracked.md"
case_run 'an untracked malformed table is ignored' silent "${HDR}"

# An empty inventory must hit the floor even while the files exist on disk.
: > "${SANDBOX}/.fixture-tracked"
empty_out=$(run_check 2>&1)
empty_status=$?
if [ "${empty_status}" -eq 1 ] && grep -qF 'no tracked *.md found' <<< "${empty_out}"; then
  say "PASS  empty tree fails rather than passing vacuously"
  pass=$((pass + 1))
elif [ "${empty_status}" -eq 0 ]; then
  say "FAIL  empty tree PASSED — the gate would be silent on a broken file list"
  fail=$((fail + 1))
else
  say "FAIL  empty tree: the CHECK IS BROKEN (exit ${empty_status}, not a verdict)"
  fail=$((fail + 1))
fi

# --- M: the PIN's own anti-vacuity rows ---------------------------------------
# Every row above runs with the pin neutralised to the empty set, so none of them can
# tell whether the pin is LIVE or INERT. These two put a short row in the fixture: M1
# pins it and asserts SILENCE (the grandfathering path working), M2 leaves the pin at
# the empty set on the SAME tree and asserts it FIRES. A pin that forgave everything
# would pass M1 and fail M2; a pin that forgave nothing would fail M1.
pin_row() {
  local name="$1" expect="$2" count="$3" digest="$4" status observed="silent"
  printf '%s' '| A | B |
| --- | --- |
| two |
' > "${SANDBOX}/case.md"
  printf 'case.md\n' > "${SANDBOX}/.fixture-tracked"
  MD_TABLES_SHORT_COUNT="${count}" MD_TABLES_SHORT_SHA256="${digest}" \
      run_check >/dev/null 2>&1
  status=$?
  if [ "${status}" -eq 1 ]; then observed="fires"
  elif [ "${status}" -ne 0 ]; then
    say "FAIL  ${name}  (the CHECK IS BROKEN - exit ${status}, not a verdict)"; fail=$((fail + 1)); return
  fi
  if [ "${observed}" = "${expect}" ]; then
    say "PASS  ${name}  (expected ${expect}, exit ${status})"; pass=$((pass + 1))
  else
    say "FAIL  ${name}  (expected ${expect}, observed ${observed}, exit ${status})"; fail=$((fail + 1))
  fi
}
# The membership digest the check would compute for that one short row.
M_ROWSHA="$(printf 'case.md\t| two |' | shasum -a 256 | awk '{print $1}')"
M_DIGEST="$(printf '%s\n' "${M_ROWSHA}" | shasum -a 256 | awk '{print $1}')"
pin_row 'M1 a PINNED short row is forgiven' silent 1 "${M_DIGEST}"
pin_row 'M2 the SAME row unpinned FIRES - the pin is live, not inert' fires 0 \
  01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b

say "-----"
say "${pass} passed, ${fail} failed"
[ "${fail}" -eq 0 ] || exit 1
exit 0
