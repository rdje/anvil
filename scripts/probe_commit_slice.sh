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
echo "=== PART 3 — a source change runs the tests that read what it builds ==="
# check_tests <label> <staged path> <cargo status> <want brief> <want calls>
# A stand-in for cargo records its argv and exits as told, so no row builds anything.
check_tests() {
  label="$1"; path="$2"; cargo_status="$3"; want="$4"; want_calls="$5"
  new_sandbox accept
  mkdir -p "${SANDBOX}/fake" "${SANDBOX}/$(dirname "${path}")"
  printf '#!/usr/bin/env bash\necho "$*" >> "%s/cargo.calls"\nexit %s\n' "${SANDBOX}" "${cargo_status}" > "${SANDBOX}/fake/cargo"
  chmod +x "${SANDBOX}/fake/cargo"
  date +%s > "${SANDBOX}/${path}"
  git -C "${SANDBOX}" add "${path}"
  ( cd "${SANDBOX}" && PATH="${SANDBOX}/fake:${PATH}" bash "${CS}" --brief brief.txt ) >/dev/null 2>&1
  st=$?
  sz="$(wc -c < "${SANDBOX}/brief.txt" | tr -d ' ')"
  got=intact; [ "${sz}" -eq 0 ] && got=emptied
  calls=0; [ -f "${SANDBOX}/cargo.calls" ] && calls="$(wc -l < "${SANDBOX}/cargo.calls" | tr -d ' ')"
  landed=no; git -C "${SANDBOX}" rev-parse -q --verify HEAD >/dev/null 2>&1 && landed=yes
  want_landed=yes; [ "${want}" = intact ] && want_landed=no
  want_st=0; [ "${want}" = intact ] && want_st=2
  if [ "${got}" = "${want}" ] && [ "${calls}" = "${want_calls}" ] && [ "${landed}" = "${want_landed}" ] && [ "${st}" = "${want_st}" ]; then
    pass=$((pass+1)); printf '  ok    %-8s %s\n' "${got}" "${label}"
  else
    fail=$((fail+1)); printf '  FAIL  want=%s,%s,%s,%s got=%s,%s,%s,%s : %s\n' "${want}" "${want_calls}" "${want_landed}" "${want_st}" "${got}" "${calls}" "${landed}" "${st}" "${label}"
  fi
}
check_tests 'J  src/gen change, tests FAIL    -> refused, brief survives' src/gen/x.rs 101 intact 1
check_tests 'K  src/gen change, tests pass    -> lands, brief emptied' src/gen/x.rs 0 emptied 1
check_tests 'L  src/config.rs, tests FAIL     -> refused' src/config.rs 101 intact 1
check_tests 'M  src/bin change, tests FAIL    -> refused' src/bin/tool_matrix.rs 101 intact 1
check_tests 'N  Cargo.lock, tests FAIL        -> refused' Cargo.lock 101 intact 1
check_tests 'O  a doc change                  -> cargo never runs, lands' docs/note.md 101 emptied 0
check_tests 'P  a path merely naming src      -> cargo never runs, lands' docs/src/note.md 101 emptied 0
# The argv is the point: a run that stopped at its first failing target, or left out the
# binaries, is the blind spot this exists to close. It is read from what cargo was handed.
new_sandbox accept
mkdir -p "${SANDBOX}/fake" "${SANDBOX}/src" "${SANDBOX}/tests"
printf '#!/usr/bin/env bash\necho "$*" >> "%s/cargo.calls"\nexit 0\n' "${SANDBOX}" > "${SANDBOX}/fake/cargo"; chmod +x "${SANDBOX}/fake/cargo"
touch "${SANDBOX}/tests/pipeline.rs" "${SANDBOX}/tests/book_examples.rs" "${SANDBOX}/tests/snapshots.rs" "${SANDBOX}/tests/a_new_one.rs"
date +%s > "${SANDBOX}/src/lib.rs"; git -C "${SANDBOX}" add src/lib.rs
( cd "${SANDBOX}" && PATH="${SANDBOX}/fake:${PATH}" bash "${CS}" --brief brief.txt ) >/dev/null 2>&1
argv="$(cat "${SANDBOX}/cargo.calls" 2>/dev/null)"
case " ${argv} " in
  *" --no-fail-fast --lib --bins "*"--test a_new_one "*"--test snapshots "*)
    case " ${argv} " in
      *"--test pipeline"*|*"--test book_examples"*) fail=$((fail+1)); echo "  FAIL  Q  a slow target was run: ${argv}" ;;
      *) pass=$((pass+1)); echo '  ok    argv     Q  --no-fail-fast, the binaries, each target in tests/ but the two slow ones' ;;
    esac ;;
  *) fail=$((fail+1)); echo "  FAIL  Q  the run lost a target or a flag: ${argv}" ;;
esac
new_sandbox accept
mkdir -p "${SANDBOX}/fake" "${SANDBOX}/src"
printf '#!/usr/bin/env bash\necho "test x ... FAILED" \nexit 101\n' > "${SANDBOX}/fake/cargo"; chmod +x "${SANDBOX}/fake/cargo"
date +%s > "${SANDBOX}/src/lib.rs"; git -C "${SANDBOX}" add src/lib.rs
said="$(cd "${SANDBOX}" && PATH="${SANDBOX}/fake:${PATH}" bash "${CS}" --brief brief.txt 2>&1)"
if grep -q 'test x ... FAILED' <<< "${said}" && [ "$(tail -1 <<< "${said}")" = "commit_slice: EXIT 2" ]; then
  pass=$((pass+1)); echo '  ok    named    R  a refusal names the failing test and ends on the verdict line'
else
  fail=$((fail+1)); echo "  FAIL  R  a refusal did not name the failing test: ${said}"
fi

echo "PASS=${pass} FAIL=${fail}"
[ "${fail}" -eq 0 ]
