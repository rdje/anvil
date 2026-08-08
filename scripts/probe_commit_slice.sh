#!/usr/bin/env bash
#
# scripts/probe_commit_slice.sh — the tracked, re-runnable control for
# scripts/commit_slice.sh (UNGATED-PRACTICE-AUDIT.4).
#
# It proves two things, and the first is the more important one:
#
#   PART 1 — THE MECHANISM. The five hand-sequenced shapes A–E, run against a
#   throwaway repo whose pre-commit hook rejects, establishing WHICH separator
#   actually destroys an unlanded commit message. This is re-run rather than
#   quoted because [[gated-workflow-shell-gotchas]] asserted the wrong one for
#   over a week: it named `&&`, which the measurement shows is the SAFE form.
#
#   PART 2 — THE TREATMENT. scripts/commit_slice.sh survives every shape, in
#   both directions: the brief is emptied on a commit that lands and is left
#   byte-intact on one that does not.
#
# Shape E is the anti-vacuity control. Without it, "the brief was preserved"
# would also be satisfied by a truncate that never runs at all, and every row
# would pass for the wrong reason.
#
# The sandbox lives under .cache/ — on the repository volume (decision 0031 /
# CLAUDE.md §13) and gitignored — and is rebuilt from scratch on every run.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}" || exit 1
SANDBOX="${ROOT}/.cache/anvil-sandbox/commit-slice-probe"
CS="${ROOT}/scripts/commit_slice.sh"
MSG='MESSAGE-STILL-UNLANDED'

pass=0; fail=0

new_sandbox() {   # $1 = hook verdict: reject | accept
  rm -rf "${SANDBOX}"; mkdir -p "${SANDBOX}/hooks"
  git -C "${SANDBOX}" init -q .
  git -C "${SANDBOX}" config user.email probe@example.invalid
  git -C "${SANDBOX}" config user.name  probe
  git -C "${SANDBOX}" config core.hooksPath hooks
  if [ "$1" = reject ]; then
    printf '#!/usr/bin/env bash\necho "hook: REJECTED" >&2\nexit 1\n' > "${SANDBOX}/hooks/pre-commit"
  else
    printf '#!/usr/bin/env bash\nexit 0\n' > "${SANDBOX}/hooks/pre-commit"
  fi
  chmod +x "${SANDBOX}/hooks/pre-commit"
  date +%s > "${SANDBOX}/payload.txt"
  printf '%s\n' "${MSG}" > "${SANDBOX}/brief.txt"
  git -C "${SANDBOX}" add payload.txt
}

# check <label> <hook> <want:intact|emptied> <command...>
check() {
  label="$1"; hook="$2"; want="$3"; shift 3
  new_sandbox "${hook}"
  ( cd "${SANDBOX}" && bash -c "$1" ) >/dev/null 2>&1
  sz="$(wc -c < "${SANDBOX}/brief.txt" | tr -d ' ')"
  got=intact; [ "${sz}" -eq 0 ] && got=emptied
  if [ "${got}" = "${want}" ]; then
    pass=$((pass+1)); printf '  ok    %-8s %s\n' "${got}" "${label}"
  else
    fail=$((fail+1)); printf '  FAIL  want=%s got=%s : %s\n' "${want}" "${got}" "${label}"
  fi
}

echo "=== PART 1 — the mechanism (hand-sequenced shapes; hook REJECTS) ==="
check 'A  commit && truncate          -> && short-circuits, SAFE' \
      reject intact  'git commit -F brief.txt && : > brief.txt'
check 'B  commit ;  truncate          -> unconditional, DESTROYS' \
      reject emptied 'git commit -F brief.txt ; : > brief.txt'
check 'C  commit | tail && truncate   -> pipe defeats &&, DESTROYS' \
      reject emptied 'git commit -F brief.txt | tail -5 && : > brief.txt'
check 'D  commit | tail, then truncate-> the shape run live, DESTROYS' \
      reject emptied 'git commit -F brief.txt | tail -5
: > brief.txt'

echo "=== PART 1 control — the same A, with the hook ACCEPTING ==="
echo "    (without this row, 'preserved' would also pass for a truncate that never runs)"
check 'E  commit && truncate, accepted -> must EMPTY' \
      accept emptied 'git commit -F brief.txt && : > brief.txt'

echo "=== PART 2 — the treatment: scripts/commit_slice.sh ==="
check 'F  commit_slice, commit REJECTED -> brief must survive' \
      reject intact  "bash '${CS}' --brief brief.txt"
check 'G  commit_slice, commit ACCEPTED -> brief must be emptied' \
      accept emptied "bash '${CS}' --brief brief.txt"
check 'H  commit_slice PIPED, REJECTED  -> brief must still survive' \
      reject intact  "bash '${CS}' --brief brief.txt | tail -3"
check 'I  commit_slice, nothing staged  -> git fails, brief must survive' \
      accept intact  "cd '${SANDBOX}' && git reset -q && bash '${CS}' --brief brief.txt"

echo "=== PART 2 — exit status and the pipe-surviving verdict line ==="
new_sandbox reject
out="$( cd "${SANDBOX}" && bash "${CS}" --brief brief.txt 2>/dev/null )"; st=$?
last="$(printf '%s\n' "${out}" | tail -1)"
if [ "${st}" -ne 0 ] && [ "${last}" = "commit_slice: EXIT ${st}" ]; then
  pass=$((pass+1)); printf '  ok    rejected commit -> status %s, last line %-24s\n' "${st}" "\"${last}\""
else
  fail=$((fail+1)); printf '  FAIL  rejected commit -> status %s, last line "%s"\n' "${st}" "${last}"
fi

# `pipefail` is OFF for this one row, deliberately: the fault being demonstrated
# is what a NORMAL interactive shell reports, and this probe sets pipefail at the
# top. With it left on, the pipeline would return 1 and the row would "pass"
# while proving the opposite of the point.
new_sandbox reject
piped="$( set +o pipefail; cd "${SANDBOX}" \
  && { bash "${CS}" --brief brief.txt 2>/dev/null | tail -1; echo "$?" > pipe_status; } )"
pst="$(cat "${SANDBOX}/pipe_status")"
if [ "${pst}" -eq 0 ] && [ "${piped}" = "commit_slice: EXIT 1" ]; then
  pass=$((pass+1)); printf '  ok    piped        -> shell reports %s (tail'"'"'s), CONTENT still says "%s"\n' "${pst}" "${piped}"
else
  fail=$((fail+1)); printf '  FAIL  piped        -> shell %s, content "%s"\n' "${pst}" "${piped}"
fi

echo "=== PART 2 — precondition refusals ==="
new_sandbox accept; : > "${SANDBOX}/brief.txt"
( cd "${SANDBOX}" && bash "${CS}" --brief brief.txt ) >/dev/null 2>&1
[ $? -eq 2 ] && { pass=$((pass+1)); echo '  ok    empty brief   -> refused (exit 2), no empty-message commit'; } \
             || { fail=$((fail+1)); echo '  FAIL  empty brief   -> not refused'; }

new_sandbox accept; rm -f "${SANDBOX}/brief.txt"
( cd "${SANDBOX}" && bash "${CS}" --brief brief.txt ) >/dev/null 2>&1
[ $? -eq 2 ] && { pass=$((pass+1)); echo '  ok    missing brief -> refused (exit 2)'; } \
             || { fail=$((fail+1)); echo '  FAIL  missing brief -> not refused'; }

rm -rf "${SANDBOX}"
echo
echo "PASS=${pass} FAIL=${fail}"
[ "${fail}" -eq 0 ]
