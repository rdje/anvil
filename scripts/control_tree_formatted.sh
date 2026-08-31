#!/usr/bin/env bash
#
# scripts/control_tree_formatted.sh — can `TREE-FORMATTED` fire, and does it stay
# silent where it must? `CI-GATE-HEALTH.26`.
#
# THE SILENT HALF IS THE ONE THAT MATTERS HERE, and it is not the usual reason.
# This is the only registered check that shells to a toolchain, and the ONLY thing
# that makes that acceptable is scope-awareness: a pure-docs commit must not need
# `rustup`. A check that fires correctly on an unformatted tree and ALSO fires on a
# docs-only commit would have bought the class at the cost of every docs commit in
# every clone — so rows `S1`–`S3` are worth more than row `F1`.
#
# EVERY ROW DISCRIMINATES THE EXIT CODE, never merely "nonzero" — decision `0047`
# and `control_markdown_tables.sh`'s own defect, where an unescaped backtick made
# bash exit 2 on every case and a bare nonzero test read a check that never ran as
# a check firing on all four defects. Here `0` is silent, `1` is a breach, and `2`
# is *the gate could not run* — a distinction this check exists to keep, so a
# control that collapsed it would erase the design.
#
# THE CARRIER IS A REAL FILE, MUTATED THROUGH `negative_control.sh`. `0047` prefers
# a mutation that cannot no-op, and this subject genuinely IS file text: rustfmt
# reads the working tree. The instrument owns the backup, the no-op refusal, the
# mode fidelity and the verified restore (`NEGATIVE-CONTROL-MODE-FIDELITY.1`), so
# nothing here hand-rolls one — the class
# `scripts/hand_rolled_restore_census.py` measures.
#
# Deterministic. Leaves the tree byte-identical; asserted at the end rather than
# assumed.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}" || exit 2

CHECK="${TREE_FORMATTED_CHECK:-scripts/check_tree_formatted.sh}"
CARRIER='src/lib.rs'
pass=0
fail=0

row() {
  local want="$1" got="$2" desc="$3"
  if [ "${want}" = "${got}" ]; then
    pass=$((pass + 1)); printf '  ok    exit=%s  %s\n' "${got}" "${desc}"
  else
    fail=$((fail + 1)); printf '  FAIL  want=%s got=%s  %s\n' "${want}" "${got}" "${desc}"
  fi
}

run() {  # run() <staged-set> -> echoes the exit code
  DOCTRINE_STAGED_OVERRIDE="$1" "./${CHECK}" >/dev/null 2>&1
  echo $?
}

CODE_SET=$'src/lib.rs'
DOCS_SET=$'README.md\ndocs/tasks/CI-GATE-HEALTH.md'

echo "=== THE UNMUTATED TREE FIRST (TOOLBOX.md §7's saturated-instrument trap) ==="
echo "    if the live tree already fires, no row below discriminates anything"
row 0 "$(run "${CODE_SET}")"  "a code commit on the real tree — the check is SILENT"
row 0 "$(run "${DOCS_SET}")"  "a docs-only commit on the real tree — SILENT"

echo
echo "=== MUST STAY SILENT — the scope leg, which is why the toolchain is affordable ==="
# `/m` IS LOAD-BEARING, not decoration: `apply` slurps the file with `perl -0777`,
# so `^`/`$` anchor to the FILE without it and this substitution matches nothing —
# `negative_control.sh` returns exit 9, *the experiment did not run*, which is
# exactly the class it exists to catch and which it caught while this row was
# being written (TOOLBOX.md §6).
if bash scripts/negative_control.sh apply "${CARRIER}" \
     's/^pub mod config;$/pub   mod   config;/m' >/dev/null 2>&1; then
  row 0 "$(run "${DOCS_SET}")" \
      "UNFORMATTED tree + a DOCS-ONLY staged set ⇒ still silent (scope-aware)"
  row 0 "$(run '')" \
      "UNFORMATTED tree + an EMPTY staged set ⇒ still silent"

  echo
  echo "=== MUST FIRE — the same tree, one staged code file ==="
  row 1 "$(run "${CODE_SET}")" \
      "UNFORMATTED tree + a staged src/ file ⇒ FIRES at exit 1, not 2"
  row 1 "$(run $'tests/pipeline.rs')" \
      "…and on tests/ too, since code_re is READ from the ownership check"

  bash scripts/negative_control.sh restore "${CARRIER}" >/dev/null 2>&1 \
    || { echo "  FAIL  restore of ${CARRIER} did not verify"; fail=$((fail + 1)); }
else
  echo "  FAIL  the mutation never landed (negative_control apply) — exit 9's class;"
  echo "        every row in this section would have been vacuous"
  fail=$((fail + 4))
fi

echo
echo "=== MUST REPORT 'COULD NOT RUN' AS 2, NEVER AS A FORMATTING VERDICT ==="
echo "    a gate that cannot run must not read as a breach OR as a pass"
out="$(ANVIL_HYGIENE_CI_YML='.github/workflows/no-such-file.yml' \
       DOCTRINE_STAGED_OVERRIDE="${CODE_SET}" "./${CHECK}" 2>&1)"; rc=$?
row 2 "${rc}" "no workflow file to read the pin from ⇒ 2 (the gate could not run)"
case "${out}" in
  *"never on whatever is default here"*)
    pass=$((pass + 1)); printf '  ok    %s\n' \
      "…and it says so: the message refuses a default-toolchain fallback by name" ;;
  *) fail=$((fail + 1)); printf '  FAIL  %s\n' \
      "the exit-2 message does not name the default-toolchain refusal" ;;
esac

# The scope predicate is READ, so a reader that cannot find it must refuse rather
# than silently widen to "everything is code" or narrow to "nothing is".
tmp="$(mktemp -d "${ROOT}/.cache/scratch/ctf.XXXXXX")"
sed 's/^code_re=/code_RENAMED=/' scripts/check_task_tree_ownership.sh > "${tmp}/o.sh"
out="$(sed "s#^OWNERSHIP='.*'#OWNERSHIP='${tmp#"${ROOT}/"}/o.sh'#" "${CHECK}" \
        > "${tmp}/c.sh" && chmod +x "${tmp}/c.sh" \
        && DOCTRINE_STAGED_OVERRIDE="${CODE_SET}" bash "${tmp}/c.sh" 2>&1)"; rc=$?
row 2 "${rc}" "the scope predicate cannot be READ ⇒ 2, never a widened or empty scope"
rm -rf "${tmp}"

echo
echo "=== THE TREE IS UNCHANGED ==="
dirty="$(git status --porcelain -- "${CARRIER}" | wc -l | tr -d ' ')"
row 0 "${dirty}" "${CARRIER} is byte-identical after every mutation"
leftover="$(find .cache/negative-control -type f 2>/dev/null | wc -l | tr -d ' ')"
row 0 "${leftover}" "no leftover negative-control backup"

echo
echo "control_tree_formatted: ${pass} passed, ${fail} failed"
[ "${fail}" -eq 0 ]
