#!/usr/bin/env bash
#
# Recheck the shell sequencing and commit wrapper from UNGATED-PRACTICE-AUDIT.4.
# The fixture implements the Git commands the wrapper needs, with configurable
# commit outcomes. The shell and commit wrapper run as shipped.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 2
CS="${ROOT}/scripts/commit_slice.sh"
MSG='MESSAGE-STILL-UNLANDED'

scratch="${ROOT}/.cache/scratch"
mkdir -p "${scratch}" || exit 2
fixture="$(mktemp -d "${scratch}/commit-slice-control.XXXXXXXX")" || exit 2
trap 'rm -rf "${fixture}"' EXIT
trap 'exit 2' HUP INT TERM
mkdir "${fixture}/bin" || exit 2

cat > "${fixture}/bin/git" <<'GIT' || exit 2
#!/usr/bin/env bash
set -eu
[ -f .fixture-staged ] && [ -f .fixture-commit ] || exit 2
if [ "${1:-}" = --no-pager ]; then
  shift
fi
case "$*" in
  'rev-parse --show-toplevel') pwd ;;
  'diff --cached --name-only') cat .fixture-staged ;;
  'log -1 --oneline')
    [ -f accepted-message ] || exit 2
    printf '%s\n' 'fixture Accepted message'
    ;;
  *)
    if [ "$#" -eq 3 ] && [ "$1" = commit ] && [ "$2" = -F ]; then
      : > commit-called
      [ -s "$3" ] || exit 2
      if [ "$(cat .fixture-commit)" = reject ] || [ ! -s .fixture-staged ]; then
        exit 1
      fi
      cp "$3" accepted-message
    else
      printf 'fixture git: unexpected command: %s\n' "$*" >&2
      exit 2
    fi
    ;;
esac
GIT

cat > "${fixture}/bin/cargo" <<'CARGO' || exit 2
#!/usr/bin/env bash
set -eu
[ -f .fixture-cargo ] || exit 2
printf '%s\n' "$*" >> cargo.calls
status="$(cat .fixture-cargo)"
if [ "${status}" -ne 0 ]; then
  printf '%s\n' 'test x ... FAILED'
fi
exit "${status}"
CARGO
chmod +x "${fixture}/bin/git" "${fixture}/bin/cargo" || exit 2

pass=0
fail=0

new_fixture() {
  sandbox="$(mktemp -d "${fixture}/case.XXXXXXXX")" || exit 2
  printf '%s\n' "$1" > "${sandbox}/.fixture-commit" || exit 2
  : > "${sandbox}/.fixture-staged" || exit 2
  if [ -n "$2" ]; then
    printf '%s\n' "$2" > "${sandbox}/.fixture-staged" || exit 2
  fi
  printf '%s\n' "${MSG}" > "${sandbox}/brief.txt" || exit 2
}

run_fixture() (
  cd "${sandbox}" || exit 2
  LC_ALL=C PATH="${fixture}/bin:${PATH}" "$@"
)

brief_state() {
  if cmp -s "${sandbox}/brief.txt" <(printf '%s\n' "${MSG}"); then
    printf 'intact'
  elif [ -f "${sandbox}/brief.txt" ] && [ ! -s "${sandbox}/brief.txt" ]; then
    printf 'emptied'
  else
    printf 'changed'
  fi
}

commit_state() {
  if cmp -s "${sandbox}/accepted-message" <(printf '%s\n' "${MSG}"); then
    printf 'accepted'
  elif [ -f "${sandbox}/accepted-message" ]; then
    printf 'wrong message'
  elif [ -f "${sandbox}/commit-called" ]; then
    printf 'rejected'
  else
    printf 'not called'
  fi
}

ok() {
  pass=$((pass + 1))
  printf '  ok    %s\n' "$1"
}

bad() {
  fail=$((fail + 1))
  printf '  FAIL  %s\n' "$1"
}

check() {
  local label="$1" verdict="$2" staged="$3" want_brief="$4" want_commit="$5" want_status="$6"
  local status brief commit
  shift 6
  new_fixture "${verdict}" "${staged}"
  run_fixture "$@" >/dev/null 2>&1
  status=$?
  brief="$(brief_state)"
  commit="$(commit_state)"
  if [ "${brief}" = "${want_brief}" ] && [ "${commit}" = "${want_commit}" ] && [ "${status}" = "${want_status}" ]; then
    ok "${label}"
  else
    bad "${label}: expected ${want_brief}, ${want_commit}, exit ${want_status}; got ${brief}, ${commit}, exit ${status}"
  fi
}

echo '=== PART 1 — shell sequencing ==='
check 'A  rejected commit short-circuits &&' reject payload.txt intact rejected 1 \
  bash -c 'git commit -F brief.txt && : > brief.txt'
check 'B  semicolon clears the rejected message' reject payload.txt emptied rejected 0 \
  bash -c 'git commit -F brief.txt ; : > brief.txt'
check 'C  tail masks the Git status before &&' reject payload.txt emptied rejected 0 \
  bash +o pipefail -c 'git commit -F brief.txt | tail -5 && : > brief.txt'
check 'D  an unconditional next command clears the rejected message' reject payload.txt emptied rejected 0 \
  bash +o pipefail -c 'git commit -F brief.txt | tail -5
: > brief.txt'
check 'E  accepted commit reaches the && cleanup' accept payload.txt emptied accepted 0 \
  bash -c 'git commit -F brief.txt && : > brief.txt'

echo '=== PART 2 — wrapper outcome, verdict and message lifetime ==='
check 'F  rejection preserves the brief' reject payload.txt intact rejected 1 \
  bash "${CS}" --brief brief.txt
check 'G  acceptance clears the brief after committing the original message' accept payload.txt emptied accepted 0 \
  bash "${CS}" --brief brief.txt
check 'H  rejection preserves the brief when the wrapper is piped' reject payload.txt intact rejected 0 \
  bash +o pipefail -c 'bash "$1" --brief brief.txt | tail -3' probe "${CS}"
check 'I  empty staged inventory preserves the brief' accept '' intact rejected 1 \
  bash "${CS}" --brief brief.txt

new_fixture reject payload.txt
out="$(run_fixture bash "${CS}" --brief brief.txt 2>/dev/null)"
status=$?
last="$(printf '%s\n' "${out}" | tail -1)"
if [ "${status}" -eq 1 ] && [ "${last}" = 'commit_slice: EXIT 1' ]; then
  ok 'rejection exits 1 and prints the matching verdict last'
else
  bad "rejection exited ${status} with final line ${last}"
fi

new_fixture reject payload.txt
piped="$(run_fixture bash +o pipefail -c 'bash "$1" --brief brief.txt | tail -1' probe "${CS}" 2>/dev/null)"
status=$?
if [ "${status}" -eq 0 ] && [ "${piped}" = 'commit_slice: EXIT 1' ]; then
  ok 'tail reports success and preserves the rejected verdict line'
else
  bad "pipeline exited ${status} with final line ${piped}"
fi

for precondition in empty missing; do
  new_fixture accept payload.txt
  case "${precondition}" in
    empty) : > "${sandbox}/brief.txt" ;;
    missing) rm "${sandbox}/brief.txt" ;;
  esac
  run_fixture bash "${CS}" --brief brief.txt >/dev/null 2>&1
  status=$?
  if [ "${status}" -eq 2 ] && [ "$(commit_state)" = 'not called' ]; then
    ok "${precondition} brief is refused before Git commit"
  else
    bad "${precondition} brief: exit ${status}, Git commit $(commit_state)"
  fi
done

echo '=== PART 3 — source-test dispatch ==='
check_tests() {
  local label="$1" path="$2" cargo_status="$3" want_calls="$4"
  local want_brief=emptied want_commit=accepted want_status=0 status calls=0
  if [ "${want_calls}" -ne 0 ] && [ "${cargo_status}" -ne 0 ]; then
    want_brief=intact
    want_commit='not called'
    want_status=2
  fi
  new_fixture accept "${path}"
  printf '%s\n' "${cargo_status}" > "${sandbox}/.fixture-cargo" || exit 2
  run_fixture bash "${CS}" --brief brief.txt >/dev/null 2>&1
  status=$?
  if [ -f "${sandbox}/cargo.calls" ]; then
    calls="$(wc -l < "${sandbox}/cargo.calls" | tr -d ' ')"
  fi
  if [ "$(brief_state)" = "${want_brief}" ] && [ "$(commit_state)" = "${want_commit}" ] \
    && [ "${status}" = "${want_status}" ] && [ "${calls}" = "${want_calls}" ]; then
    ok "${label}"
  else
    bad "${label}: brief $(brief_state), commit $(commit_state), exit ${status}, cargo calls ${calls}"
  fi
}

check_tests 'J  generator change is refused when tests fail' src/gen/x.rs 101 1
check_tests 'K  generator change is accepted when tests pass' src/gen/x.rs 0 1
check_tests 'L  configuration source triggers tests' src/config.rs 101 1
check_tests 'M  binary source triggers tests' src/bin/tool_matrix.rs 101 1
check_tests 'N  Cargo.lock triggers tests' Cargo.lock 101 1
check_tests 'O  documentation change skips cargo' docs/note.md 101 0
check_tests 'P  docs/src path skips cargo' docs/src/note.md 101 0

new_fixture accept src/lib.rs
printf '0\n' > "${sandbox}/.fixture-cargo" || exit 2
mkdir "${sandbox}/tests" || exit 2
touch "${sandbox}/tests/"{pipeline,book_examples,snapshots,a_new_one}.rs || exit 2
run_fixture bash "${CS}" --brief brief.txt >/dev/null 2>&1
status=$?
argv="$(cat "${sandbox}/cargo.calls" 2>/dev/null)"
if [ "${status}" -eq 0 ] && [ "${argv}" = 'test --release --no-fail-fast --lib --bins --test a_new_one --test snapshots' ]; then
  ok 'Q  cargo receives the exact flags and fast test targets'
else
  bad "Q  cargo exit ${status}, arguments: ${argv}"
fi

new_fixture accept src/lib.rs
printf '101\n' > "${sandbox}/.fixture-cargo" || exit 2
said="$(run_fixture bash "${CS}" --brief brief.txt 2>&1)"
status=$?
if [ "${status}" -eq 2 ] && grep -Fxq 'test x ... FAILED' <<< "${said}" \
  && [ "$(tail -1 <<< "${said}")" = 'commit_slice: EXIT 2' ]; then
  ok 'R  the refusal names the failing test and ends on the verdict line'
else
  bad "R  tests refusal exited ${status}: ${said}"
fi

printf 'PASS=%s FAIL=%s\n' "${pass}" "${fail}"
[ "${fail}" -eq 0 ]
