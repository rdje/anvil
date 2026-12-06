#!/usr/bin/env bash
#
# Recheck the formatting gate's working-tree, staged-scope and refusal paths.
# Use the shipped checker and pinned rustfmt on a private copy of the inputs.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 2
cd "${ROOT}" || exit 2
CHECK="${TREE_FORMATTED_CHECK:-scripts/check_tree_formatted.sh}"
CARRIER='src/lib.rs'
OWNERSHIP='scripts/check_task_tree_ownership.sh'

scratch="${ROOT}/.cache/scratch"
mkdir -p "${scratch}" || exit 2
fixture="$(mktemp -d "${scratch}/tree-format-control.XXXXXXXX")" || exit 2
trap 'rm -rf "${fixture}"' EXIT
trap 'exit 2' HUP INT TERM
mkdir -p "${fixture}/bin" "${fixture}/.cache/scratch/tmp" || exit 2

git ls-files -z -- Cargo.toml Cargo.lock src tests examples build.rs rustfmt.toml .rustfmt.toml \
    .github/workflows/ci.yml scripts/workflow_env.sh scripts/negative_control.sh "${OWNERSHIP}" \
    > "${fixture}/paths" || exit 2
while IFS= read -r -d '' path; do
  mkdir -p "${fixture}/$(dirname "$path")" || exit 2
  cp -p "$path" "${fixture}/$path" || exit 2
done < "${fixture}/paths"
mkdir -p "${fixture}/$(dirname "${CHECK}")" || exit 2
cp -p "${CHECK}" "${fixture}/${CHECK}" || exit 2
cp -p "${fixture}/${CARRIER}" "${fixture}/original.rs" || exit 2

cat > "${fixture}/bin/git" <<'GIT' || exit 2
#!/bin/sh
if [ "$#" -eq 3 ] && [ "$1" = diff ] && [ "$2" = --cached ] && [ "$3" = --name-only ]; then
  exec cat .fixture-staged
fi
printf 'format fixture git: unexpected command: %s\n' "$*" >&2
exit 2
GIT
chmod +x "${fixture}/bin/git" || exit 2

cd "${fixture}" || exit 2
unset DOCTRINE_STAGED_OVERRIDE GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE
export PATH="${fixture}/bin:${PATH}"
export TMPDIR="${fixture}/.cache/scratch/tmp"
export CARGO_HOME="${fixture}/.cache/scratch/cargo-home"
export NEGATIVE_CONTROL_BACKUP_DIR="${fixture}/.cache/scratch/backups"

pass=0
fail=0

row() {
  local want="$1" got="$2" desc="$3"
  if [ "${want}" = "${got}" ]; then
    pass=$((pass + 1)); printf '  ok    %s\n' "${desc}"
  else
    fail=$((fail + 1)); printf '  FAIL  want=%s got=%s  %s\n' "${want}" "${got}" "${desc}"
  fi
}

staged() {
  printf '%s' "$1" > .fixture-staged || exit 2
}

run() {
  staged "$1"
  "./${CHECK}" >/dev/null 2>&1
  printf '%s' "$?"
}

backup_count() {
  find "${NEGATIVE_CONTROL_BACKUP_DIR}" -type f ! -path "${NEGATIVE_CONTROL_BACKUP_DIR}/.lock" -print \
    | wc -l | tr -d ' '
}

CODE_SET=$'src/lib.rs\n'
DOCS_SET=$'README.md\ndocs/tasks/CI-GATE-HEALTH.md\n'

echo '=== Unmodified source ==='
row 0 "$(run "${CODE_SET}")" 'the formatted source passes the pinned check'
row 0 "$(run "${DOCS_SET}")" 'a docs-only staged set passes'

echo '=== Formatting and scope ==='
if ! bash scripts/negative_control.sh apply "${CARRIER}" \
    's/^pub mod config;$/pub   mod   config;/m' >/dev/null 2>&1; then
  echo 'format control: the fixture mutation did not land' >&2
  exit 2
fi
row 0 "$(run "${DOCS_SET}")" 'docs-only staged paths skip the formatting difference'
row 0 "$(run '')" 'an empty staged inventory skips the formatting difference'
row 1 "$(run "${CODE_SET}")" 'a staged src/ file reports the formatting difference'
row 1 "$(run $'tests/pipeline.rs\n')" 'a staged tests/ file also reports the difference'

if ! bash scripts/negative_control.sh restore "${CARRIER}" >/dev/null 2>&1; then
  echo 'format control: the source fixture did not restore' >&2
  exit 2
fi

echo '=== Could not run ==='
staged "${CODE_SET}"
out="$(ANVIL_HYGIENE_CI_YML='.github/workflows/no-such-file.yml' "./${CHECK}" 2>&1)"
rc=$?
row 2 "${rc}" 'a missing CI workflow exits 2'
if grep -Fq 'never on whatever is default here' <<< "${out}"; then
  row found found 'the pin refusal rules out a default-toolchain fallback'
else
  row found missing 'the pin refusal rules out a default-toolchain fallback'
fi

sed 's/^code_re=/code_RENAMED=/' "${OWNERSHIP}" > missing-predicate.sh || exit 2
mv missing-predicate.sh "${OWNERSHIP}" || exit 2
out="$("./${CHECK}" 2>&1)"
rc=$?
row 2 "${rc}" 'a missing scope predicate exits 2'
if grep -Fxq "tree-formatted: could not read code_re out of ${OWNERSHIP}." <<< "${out}"; then
  row found found 'the scope refusal names the missing predicate'
else
  row found missing 'the scope refusal names the missing predicate'
fi

echo '=== Source and backup cleanup ==='
cmp -s original.rs "${CARRIER}"
row 0 "$?" 'the private source was restored byte-for-byte'
leftover="$(backup_count)" || leftover=unreadable
if [ ! -f "${NEGATIVE_CONTROL_BACKUP_DIR}/.lock" ]; then
  leftover=missing-lock
fi
row 0 "${leftover}" 'the coordination lock does not count as a backup'
mkdir "${NEGATIVE_CONTROL_BACKUP_DIR}/retained" || exit 2
: > "${NEGATIVE_CONTROL_BACKUP_DIR}/retained/original" || exit 2
leftover="$(backup_count)" || leftover=unreadable
row 1 "${leftover}" 'a retained backup is visible'

printf '\ncontrol_tree_formatted: %s passed, %s failed\n' "${pass}" "${fail}"
[ "${fail}" -eq 0 ]
