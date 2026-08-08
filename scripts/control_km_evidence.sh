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
# WHAT IT PROVES — the fourth and the seventh are the ones usually skipped:
#   A  a cited path that does not exist          -> UNEXPLAINED (the check CAN fire)
#   B  a cited path that is an archive former_path -> ARCHIVED, NOT UNEXPLAINED
#   C  a cited path under an anvil-<name>/ bank  -> BANK, NOT UNEXPLAINED
#   D  an EMPTY fact set                          -> the floor FAILS (exit 1)
#   F  an unresolved path + a RESOLVING git locator -> RETIRED
#   G  an unresolved path + a real-shaped locator that does NOT resolve -> UNEXPLAINED
#   H  an unresolved path + the WORD "retired" and no locator -> UNEXPLAINED
#   I  an ARCHIVED citation that names its descriptor -> self-describing count moves
# Without D, every "0 UNEXPLAINED" reading is also satisfied by an extractor that
# matched nothing at all — the DOCTRINE_ENFORCEMENT.md §9 vacuity trap.
#
# B and C are the load-bearing pair for the classifier: they are what stops the
# census reporting "22 broken cards" when 21 of them are compliant by design.
# G and H are the load-bearing pair for RETIRED, added at UNGATED-PRACTICE-AUDIT.8:
# without them the class is granted to whatever an author asserts about their own
# citation, which is the self-authorizing check (0047 candidate C) this repository
# refuses everywhere else. F alone would pass for a classifier that returns RETIRED
# for every unresolved path.
#
# F/G/H/I run in a SECOND fixture directory rather than the first, so rows A-E keep
# the exact expectations decision 0055 published and a reader can still see that
# record's control reproduce.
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

# ---------------------------------------------------------------- the RETIRED class
# A second fixture dir so rows A-E keep 0055's published expectations untouched.
#
# The locator below is a REAL ref:path pair from this repository's history — the
# check script decision 0053 retired. Using history rather than a synthetic object
# is deliberate: the oracle under test is `git cat-file -e`, and a fixture that
# stubbed it would bypass the extraction under test
# ([[test-seam-bypassing-the-extraction-under-test]] — the seam is admissible where
# the bypassed thing is INPUT, refused where it is the SUBJECT, and here it is the
# subject).
LIVE_REF="614ad7e"
LIVE_PATH="scripts/check_diagnosis_evidence.sh"
DEAD_PATH="scripts/check_this_never_existed.sh"

mkdir -p "${SANDBOX}/retired"
rcard() { # rcard <file> <id> <evidence>
  {
    printf -- '---\n'
    printf 'id: %s\n' "$2"
    printf 'title: constructed control fixture\n'
    printf 'answers:\n  - "control fixture question %s"\n' "$2"
    printf 'date: 2026-08-08\n'
    printf 'evidence: %s\n' "$3"
    printf -- '---\n\nConstructed by control_km_evidence.sh. Not a real fact.\n'
  } > "${SANDBOX}/retired/$1"
}

# F: the locator resolves -> RETIRED.
rcard f-locator.md control-retired \
  "${LIVE_PATH} (retired at 0053; read it at git show ${LIVE_REF}:${LIVE_PATH})"
# G: a locator of the right SHAPE naming a path that was never in that tree. This is
#    the mistyped / copied-from-the-wrong-record case, and it must NOT be excused.
rcard g-bad-locator.md control-bad-locator \
  "${DEAD_PATH} (retired; read it at git show ${LIVE_REF}:${DEAD_PATH})"
# H: the assertion with no locator at all — the pure self-authorization case.
rcard h-word-only.md control-word-only \
  "${DEAD_PATH} (retired at decision 0053, retrievable from git history)"
# I: an ARCHIVED citation that NAMES its descriptor, so the self-describing sub-count
#    is proved to move rather than being a constant printed beside a class.
rcard i-self-desc.md control-self-describing \
  'CHANGES.md (retired at 0053; retrievable via docs/archive/changes-md.md)'

out="$(run_census "${SANDBOX}/retired")"
selfdesc_of() { printf '%s\n' "${out}" | sed -n 's/^km-evidence:   ARCHIVED self-describing[^:]*: \([0-9]*\) of \([0-9]*\).*/\1 of \2/p'; }

# Four cards cite four unresolved paths, so asserting all three class counts
# accounts for every one of them: no card can be silently unclassified.
row "F resolving locator lands in RETIRED" 1 "$(count_of RETIRED)"
row "G+H bad locator and bare word stay UNEXPLAINED" 2 "$(count_of UNEXPLAINED)"
row "I archive former_path still lands in ARCHIVED" 1 "$(count_of ARCHIVED)"
row "I the named descriptor moves the sub-count" "1 of 1" "$(selfdesc_of)"

printf 'control-km: %s passed, %s failed\n' "${pass}" "${fail}"
if [[ "${fail}" -ne 0 ]]; then
  printf 'control_km_evidence: EXIT 1\n'
  exit 1
fi
printf 'control_km_evidence: EXIT 0\n'
