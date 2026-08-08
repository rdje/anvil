#!/usr/bin/env bash
#
# control_km_evidence.sh — the negative control for scripts/measure_km_evidence.py.
#
# WHY A CONSTRUCTED FIXTURE (decision 0047 rung R1): the census classifies cited
# paths into BANK / ARCHIVED / UNEXPLAINED, and a control built by MUTATING a real
# card would carry a `match` step that exits 0 whether or not it matched — the
# silent-no-op failure `scripts/negative_control.sh` exists to catch. A fixture
# written from nothing has no match step, so the experiment cannot fail to run.
#
# WHAT IT PROVES — four legs, and the fourth is the one usually skipped:
#   A  a cited path that does not exist          -> UNEXPLAINED (the check CAN fire)
#   B  a cited path that is an archive former_path -> ARCHIVED, NOT UNEXPLAINED
#   C  a cited path under an anvil-<name>/ bank  -> BANK, NOT UNEXPLAINED
#   D  an EMPTY fact set                          -> the floor FAILS (exit 1)
# Without D, every "0 UNEXPLAINED" reading is also satisfied by an extractor that
# matched nothing at all — the DOCTRINE_ENFORCEMENT.md §9 vacuity trap.
#
# B and C are the load-bearing pair: they are what stops the census reporting
# "22 broken cards" when 21 of them are compliant by design.
#
# Sandbox lives under .cache/scratch/ — on-volume, gitignored (decision 0031),
# and rebuilt from scratch on every run.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

SANDBOX=".cache/scratch/km-evidence-control"
CENSUS="scripts/measure_km_evidence.py"
pass=0
fail=0

row() { # row <name> <want> <got>
  if [[ "$2" == "$3" ]]; then
    printf 'control-km: PASS  %-46s want=%s got=%s\n' "$1" "$2" "$3"
    pass=$((pass + 1))
  else
    printf 'control-km: FAIL  %-46s want=%s got=%s\n' "$1" "$2" "$3" >&2
    fail=$((fail + 1))
  fi
}

rm -rf "${SANDBOX}"
mkdir -p "${SANDBOX}/facts"

card() { # card <file> <id> <evidence>
  {
    printf -- '---\n'
    printf 'id: %s\n' "$2"
    printf 'title: constructed control fixture\n'
    printf 'answers:\n  - "control fixture question %s"\n' "$2"
    printf 'date: 2026-08-08\n'
    printf 'evidence: %s\n' "$3"
    printf -- '---\n\nConstructed by control_km_evidence.sh. Not a real fact.\n'
  } > "${SANDBOX}/facts/$1"
}

# A: a path that simply is not there.
card a-missing.md control-missing 'docs/decisions/9999-this-record-does-not-exist.md'
# B: the declared former_path of the CHANGES.md archive descriptor.
card b-archived.md control-archived 'CHANGES.md (retired, retrievable via the descriptor)'
# C: an evidence-bank corpus path, bulk and untracked by design.
card c-bank.md control-bank 'anvil-control-gate-r1/tool_matrix_report.json'
# E: one card citing a path that RESOLVES, so leg 3 has something to score. Without
# it leg 3 scores 0 and trips its own floor — which the first run of this control
# did, correctly. The fixture was wrong, not the floor.
card e-resolves.md control-readme 'README.md (a real file, so leg 3 scores this card)'

run_census() { # run_census <scan-dirs>
  KM_SCAN_DIRS="$1" KM_FLOOR_CARDS=1 KM_FLOOR_PATHS=1 KM_VACUITY=0 \
    python3 "${CENSUS}" 2>&1
}

out="$(run_census "${SANDBOX}/facts")"
rc=$?

# Anchored to a NUMERIC third field on purpose: the census also prints prose lines
# beginning "BANK and ARCHIVED are…" and "UNEXPLAINED is the only defect class:",
# and an unanchored match returned "and"/"is" as the count on this control's first
# run. A control that misreads its subject reports a failure that is not there.
count_of() { printf '%s\n' "${out}" | awk -v k="$1" '$0 ~ "^km-evidence:   "k" +[0-9]+$" {print $3}'; }
got_unexplained="$(count_of UNEXPLAINED)"
got_archived="$(count_of ARCHIVED)"
got_bank="$(count_of BANK)"

row "A missing path lands in UNEXPLAINED" 1 "${got_unexplained:-none}"
row "B archived former_path lands in ARCHIVED" 1 "${got_archived:-none}"
row "C bank corpus lands in BANK" 1 "${got_bank:-none}"
row "fixture run exits 0" 0 "${rc}"

# D: the anti-vacuity leg — an empty fact set must FAIL the floor, not read as clean.
mkdir -p "${SANDBOX}/empty"
KM_SCAN_DIRS="${SANDBOX}/empty" KM_VACUITY=0 python3 "${CENSUS}" > /dev/null 2>&1
row "D empty fact set trips the floor" 1 "$?"

printf 'control-km: %s passed, %s failed\n' "${pass}" "${fail}"
if [[ "${fail}" -ne 0 ]]; then
  printf 'control_km_evidence: EXIT 1\n'
  exit 1
fi
printf 'control_km_evidence: EXIT 0\n'
