#!/usr/bin/env bash
#
# scripts/control_memory_sections.sh — the negative control for every `MEMORY-ARCH`
# assertion about `MEMORY.md`'s own SHAPE. It began as the control for the FIFTH —
# the section set is CLOSED (decision `0070`, leaf
# `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12`) — and grew with the assertions that
# followed, which is why the name says `sections` and the rows say more:
#
#   S0–S5   assertion 5, the closed section set                        (`0070`)
#   S6–S8   assertion 6, the 384 B per-field budget                    (`0070`)
#   S9      the file byte cap, still able to fire after 6,144 → 32,768 (`0070`)
#   S10–S13 assertion 8, the static-preamble budget                    (`0092`,
#           leaf `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43`; the budget
#           re-derived 1,536 → 384 B at `0094` when the preamble's three
#           routing bullets were deleted as a seventh copy)
#   F1–F3   assertion 9, a resume field is a pointer not an explanation (`0094`,
#   H1–H3   assertion 10, an overwrite-only file may not GROW            leaf
#           `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.47`)
#
# One control per HOST rather than per assertion, deliberately: every row here sweeps a
# parameter of the same script, so a second file would fork the `run` helper and the
# exit-code discrimination below — the duplication `feedback_full_factorization` forbids.
#
# A gate nobody has watched fire is a self-tick (`DOCTRINE_ENFORCEMENT.md` §6.1). This
# proves the assertion CAN fire, and — the half that matters more — that it stays SILENT
# on the real repository and on the near misses.
#
# RUNG R1 THROUGHOUT (`0047`). The permitted-section list is a SWEPT PARAMETER
# (`MEMORY_POINTER_SECTIONS`), so every row is an in-process rebinding: there is no
# `perl -i` substitution that can silently fail to match, so `negative_control.sh`'s
# `exit 9` — *the experiment did not run* — cannot occur here, and no executable's mode
# bit is touched (`NEGATIVE-CONTROL-MODE-FIDELITY.1`).
#
# EXIT CODES ARE DISCRIMINATED, not merely "nonzero means it fired" — that conflation
# cost `control_markdown_tables.sh` four unearned PASSes (`TOOLBOX.md` §6):
#   1 = the driver reported a breach   0 = silent   anything else = the check is BROKEN.
# The check under test exits 1 on any breach, so a row asserts the VERDICT, and every row
# additionally greps for its own expected message so a breach reported for an unrelated
# reason cannot be read as this assertion firing.
#
# TWO PROPERTIES ADDED AT `WORK-UNIT-ID-DOMAIN-GAP.4`, both because rows here had come
# apart in ways the summary line could not show:
#
#   (1) EVERY SWEEP VALUE IS DERIVED FROM THE LIVE FILE, never pinned. `MEMORY.md` is
#       rewritten by every commit that changes resumable state, so a row carrying a
#       literal measured on the day it was written is coupled to a value that moves
#       constantly. Three rows had already come apart: `F1`/`F2` swept to the token
#       `LIVE-DOCUMENT`, which left the file at `b1a90e5`, and `H2`/`H3` swap which one is
#       red depending on which side of a pinned `279` the file has drifted to. The numbers
#       are READ OUT OF THE CHECK'S OWN COMPLIANT OUTPUT rather than re-measured here — a
#       second measurement is a second mechanism and can disagree with the one the check
#       uses.
#
#   (2) A `fires` ROW'S NEEDLE MAY NOT APPEAR IN THE COMPLIANT BASELINE. This is the worse
#       half of the same story: `S7` asserted "the breach names the offending field" with
#       the needle `blockers is`, and once `next_action` overtook `blockers` as the largest
#       field that string matched an OK line for a COMPLIANT field. The row kept PASSING
#       while its message leg proved nothing — invisible, where the other three were at
#       least RED. `S10` had the same shape. The floor is per-row rather than a one-off
#       repair so a needle added tomorrow cannot reintroduce the class, and the summary
#       line reports how many needles it held.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

CHECK="scripts/check_memory_architecture.sh"
mkdir -p "${ROOT}/.cache/scratch" || exit 2
scratch="$(mktemp -d "${ROOT}/.cache/scratch/memory-sections.XXXXXXXX")" || exit 2
trap 'rm -rf -- "${scratch}"' EXIT
LOG="${scratch}/stdout"
ERRLOG="${scratch}/stderr"
BASELINE="${scratch}/baseline-stdout"
BASE_ERR="${scratch}/baseline-stderr"

pass=0; fail=0; floored=0

# run <label> <expected-verdict: fires|silent> <expected-substring|-> [ENV=VAL ...]
run() {
  local label="$1" expect="$2" needle="$3"; shift 3
  local rc observed
  # THE TWO STREAMS ARE KEPT APART, and that is the structural half of the repair
  # `WORK-UNIT-ID-DOMAIN-GAP.5` derived from its census: the subject prints every OK
  # line to STDOUT and every breach to STDERR (`note()` is `>&2`), so matching a
  # `fires` row's needle against stderr alone means it can only ever be satisfied by a
  # BREACH. Merging them — which this helper used to do — is what let `S7` match an OK
  # line for a compliant field and pass while asserting nothing.
  env "$@" bash "${CHECK}" > "${LOG}" 2> "${ERRLOG}"
  rc=$?
  case "${rc}" in
    0) observed="silent" ;;
    1) observed="fires" ;;
    *) printf 'FAIL  %-52s the check is BROKEN (exit %s)\n' "${label}" "${rc}"; fail=$((fail+1)); return ;;
  esac
  if [[ "${observed}" != "${expect}" ]]; then
    printf 'FAIL  %-52s expected %s, observed %s\n' "${label}" "${expect}" "${observed}"
    fail=$((fail+1)); return
  fi
  local corpus="${LOG}"
  [[ "${expect}" == "fires" ]] && corpus="${ERRLOG}"
  if [[ "${needle}" != "-" ]] && ! grep -qF "${needle}" "${corpus}"; then
    printf 'FAIL  %-52s verdict %s but message missing: %s\n' "${label}" "${observed}" "${needle}"
    fail=$((fail+1)); return
  fi
  # THE NEEDLE MUST DISTINGUISH A BREACH FROM COMPLIANCE, and until
  # `WORK-UNIT-ID-DOMAIN-GAP.4` two of them did not. A needle that also appears in the
  # COMPLIANT baseline is satisfied by output that has nothing to do with the assertion,
  # so the row's message leg proves nothing while its verdict leg carries it — and the row
  # goes on PASSING, invisibly, which is strictly worse than the three that went RED.
  # Measured at that leaf: `S7`'s "blockers is" matched an OK line for a *compliant* field
  # after `next_action` overtook `blockers` as the largest, and `S10`'s "static preamble is"
  # matched its own OK line. This is a per-row floor rather than a one-off repair precisely
  # so a needle added tomorrow cannot reintroduce the class.
  if [[ "${expect}" == "fires" && "${needle}" != "-" ]]; then
    # KEPT, AND NOW GUARDING THE CORPUS RULE'S PRECONDITION RATHER THAN DUPLICATING IT.
    # With the corpus narrowed to stderr this can only fire if the SUBJECT starts
    # writing compliant output to stderr — at which point the narrowing silently stops
    # protecting anything, and this is what says so. `P0` asserts the precondition
    # directly; this is the per-row backstop.
    if grep -qF "${needle}" "${BASELINE}"; then
      printf 'FAIL  %-52s needle also appears in the COMPLIANT baseline: %s\n' "${label}" "${needle}"
      fail=$((fail+1)); return
    fi
    floored=$((floored+1))
  fi
  printf 'PASS  %-52s %s\n' "${label}" "${observed}"
  pass=$((pass+1))
}

# ---- DERIVED FROM THE LIVE FILE, NEVER PINNED ---------------------------------------
#
# `WORK-UNIT-ID-DOMAIN-GAP.4`. Every numeric sweep below used to carry a LITERAL measured
# from `MEMORY.md` on the day the row was written — a per-field budget of 64 because some
# field was then larger than that, a high-water of 279 because the file was then 279 B, a
# forbidden token of `LIVE-DOCUMENT` because the active work unit was then that tree. But
# `MEMORY.md` is rewritten by every commit that changes resumable state, so each of those
# rows was coupled to a value that moves constantly, and they came apart the moment it did:
# `LIVE-DOCUMENT` left the file at `b1a90e5` and `F1`/`F2` have been RED ever since, while
# `H2`/`H3` swap which one is red depending on which side of `279` the file has drifted to.
# That is the class `WORK-UNIT-ID-DOMAIN-GAP.2` closed in two other controls, arriving here.
#
# THE NUMBERS ARE READ OUT OF THE SUBJECT'S OWN COMPLIANT OUTPUT rather than re-measured
# here, which is the same rule for the same reason: a second measurement is a second
# mechanism, and it can disagree with the one the check actually uses.
#
# EVERY DERIVATION IS FLOORED at exit 2. A sweep computed from an empty read would produce
# rows that pass or fail for reasons unrelated to their subject, which is the failure mode
# this whole block exists to remove.
bash "${CHECK}" > "${BASELINE}" 2> "${BASE_ERR}" || {
  echo "control_memory_sections: BROKEN — the check is not silent on the real repository," >&2
  echo "  so every derivation below reads a breach report rather than a compliant one." >&2
  exit 2
}

die() { echo "control_memory_sections: BROKEN — ${1}" >&2; exit 2; }

# P0 — THE PRECONDITION THE CORPUS RULE RESTS ON, asserted rather than assumed. Every
# `fires` row below searches stderr alone, which is only stronger than searching the
# whole output while the subject keeps its OK lines OUT of stderr. Measured here on
# every run, so the day that stops being true this says so instead of quietly
# reverting to the weaker assertion.
if [[ -s "${BASE_ERR}" ]]; then
  die "the check wrote $(wc -c < "${BASE_ERR}" | tr -d " ") byte(s) to STDERR on a COMPLIANT run;
  every fires-row below searches stderr on the premise that it carries breaches only"
fi

MEM_BYTES="$(sed -nE 's/.*MEMORY\.md is ([0-9]+) bytes \(<=.*/\1/p' "${BASELINE}" | head -1)"
[[ "${MEM_BYTES}" =~ ^[0-9]+$ ]] && [[ "${MEM_BYTES}" -ge 4 ]] \
  || die "could not read MEMORY.md's byte size from the check's own output"

PREAMBLE_B="$(sed -nE 's/.*static preamble is ([0-9]+) B .*/\1/p' "${BASELINE}" | head -1)"
[[ "${PREAMBLE_B}" =~ ^[0-9]+$ ]] && [[ "${PREAMBLE_B}" -ge 2 ]] \
  || die "could not read the static preamble's size from the check's own output"

# The LARGEST field and its size — whichever field that is today. `S6`/`S7`/`S8` are about
# the per-field budget, not about `blockers`, and naming a field was what went stale.
BIG_LINE="$(sed -nE 's/.*MEMORY\.md ([a-z_]+) is ([0-9]+) B \(<=.*/\2 \1/p' "${BASELINE}" \
  | sort -rn | head -1)"
BIG_BYTES="${BIG_LINE%% *}"
BIG_FIELD="${BIG_LINE##* }"
[[ "${BIG_BYTES}" =~ ^[0-9]+$ ]] && [[ "${BIG_BYTES}" -ge 2 ]] && [[ -n "${BIG_FIELD}" ]] \
  || die "could not read the largest resume field from the check's own output"

# A token that IS PRESENT in a field right now. `F1`'s whole property is that the sweep
# reaches something real — a control that only ever sweeps to an ABSENT token cannot tell a
# working predicate from an inert one — so the token is taken from the field rather than
# remembered from the day the row was written.
LIVE_TOKEN="$(sed -nE 's/^- active_work_unit: `([A-Za-z0-9][A-Za-z0-9-]*)`.*/\1/p' MEMORY.md | head -1)"
[[ -n "${LIVE_TOKEN}" ]] && [[ "${#LIVE_TOKEN}" -ge 3 ]] \
  || die "could not derive a present token from MEMORY.md's active_work_unit"

printf 'derived from the live file: %s B · preamble %s B · largest field %s at %s B · present token %s\n\n' \
  "${MEM_BYTES}" "${PREAMBLE_B}" "${BIG_FIELD}" "${BIG_BYTES}" "${LIVE_TOKEN}"

# S0 — THE REAL REPOSITORY IS SILENT FIRST. §7's saturated-instrument trap: a check that
# already fires proves nothing about any mutation below.
run "S0 real repository, real section list" silent "-"

# S1 — the growth path. Narrow the permitted list so a section that IS present becomes
# undeclared: this is what a fifth section (a new "Standing directives", an "Operating
# gotchas") looks like to the check.
run "S1 an undeclared section FIRES" fires \
  "UNDECLARED section" MEMORY_POINTER_SECTIONS="How to resume"

# S2 — and it names the ROUTE, not a size. The whole point of a section whitelist over a
# smaller cap is that it can only be satisfied by moving content to the layer that owns it.
run "S2 the breach names the routing repair" fires \
  "docs/knowledge/ fact card" MEMORY_POINTER_SECTIONS="How to resume"

# S3 — §9's DELETE THE SUBJECT, from the other side: require a section that is not there.
# A whitelist that only forbids would pass a file with no sections at all.
run "S3 a missing required section FIRES" fires \
  "is missing its required" MEMORY_POINTER_SECTIONS="How to resume|Current state|Validation policy"

# S4 — the near miss that must stay SILENT: prefix matching is load-bearing, because the
# real heading carries its own instruction (`## Current state (OVERWRITE this block …)`).
# A check demanding an exact heading would fire on compliance.
# REPAIRED AT 0094, which closed the section set to ONE: this row swept the two-section list
# and would now fire on the require leg for an absent `How to resume`. The row's SUBJECT is
# prefix matching, not the cardinality, so the sweep moves and the assertion does not.
run "S4 prefix match on a decorated heading is silent" silent \
  "-" MEMORY_POINTER_SECTIONS="Current state"

# S5 — the other near miss: a permitted list WIDER than the file must stay silent on the
# forbid leg. Only the require leg (S3) may speak, and only for the absent member.
# REPAIRED AT 0094 for the same reason as S4. Widened with a member the file does not have
# would trip the REQUIRE leg, so the widening is a prefix of one it does.
run "S5 widening beyond the file is silent on forbid" silent \
  "-" MEMORY_POINTER_SECTIONS="Current state|Current"

# S6 — the PER-FIELD budget fires. Sweep it below the largest real field: this is what a
# `next_action` carrying a queue, or a `blockers` explaining instead of pointing, looks
# like. It is the assertion that BINDS after 0070 — the file cap is the backstop.
run "S6 an over-budget field FIRES" fires \
  "carrying more than one value" MEMORY_POINTER_FIELD_BUDGET=$((BIG_BYTES - 1))

# S7 — and it names the field, not just the file. The whole reason a per-field budget
# beats a smaller cap is that the repair is local and addressed.
# The needle names the field AND the comparison, so it can only be satisfied by the FAIL
# line. It used to be the bare string "blockers is", which after `next_action` overtook
# `blockers` as the largest field matched an OK line for a COMPLIANT field — the row went on
# passing while asserting nothing (`WORK-UNIT-ID-DOMAIN-GAP.4`).
run "S7 the breach names the offending field" fires \
  "${BIG_FIELD} is ${BIG_BYTES} B (> $((BIG_BYTES - 1)) B)" MEMORY_POINTER_FIELD_BUDGET=$((BIG_BYTES - 1))

# S8 — the near miss: a budget just above the largest real field must stay silent, so S6
# is not passing for some unrelated reason.
# Swept to EXACTLY the largest field rather than to a comfortable 384: with S6 one byte
# below it, the pair now brackets the inclusive boundary, which is the only sweep that shows
# the comparison is `<=`.
run "S8 a budget at exactly the largest field is silent (inclusive)" silent \
  "-" MEMORY_POINTER_FIELD_BUDGET=${BIG_BYTES}

# S9 — the file cap still exists as a backstop and can still fire. Swept, so no file is
# touched; proves raising it to 32,768 did not neuter it.
# The needle must be UNIQUE to the cap path: "carrying more than one value" also appears
# in the per-field message, so using it here would let S9 pass on S6's assertion firing —
# a row that reports the wrong mechanism is worse than a row that fails.
# RE-SIZED AT 0094: the file went 1,863 -> 279 B, so a 1,000 B sweep no longer reaches it.
# A control row is sized against the SUBJECT, and the subject moved.
run "S9 the file byte cap still FIRES when swept" fires \
  "bytes (> cap $((MEM_BYTES - 1)))" MEMORY_POINTER_BYTE_CAP=$((MEM_BYTES - 1))

# ---- assertion 8: the STATIC PREAMBLE is budgeted (decision 0092, -4.43) -------------
#
# The half `0070` could not close. A closed section set stops a FIFTH section and says
# nothing about the size of the two it permits — measured 2026-08-19, 64.8 % of layer A's
# file was not layer A, and the registry's own health-target derivation named the preamble
# as an INPUT that no check held. These four rows are the pair-per-floor discipline `-4.2`
# established: every one is a FIRES paired with the near miss that must stay SILENT.

# S10 — it fires. Swept below the real preamble: this is what an enumeration, a routing
# table, or a paragraph explaining the file to itself looks like to the check.
# RE-SIZED AT 0094 and TIGHTENED to the inclusive boundary, which S12 is now the other half
# of: the preamble is 39 B, so 38 must fire and 39 must not. A pair at the boundary beats a
# pair at a comfortable distance, because only the boundary tells you the comparison is `<=`.
# The needle carries the comparison, for the same reason S7's now does: the bare string
# "static preamble is" also appears in this check's own OK line, so the message leg proved
# nothing while the verdict leg carried the row (`WORK-UNIT-ID-DOMAIN-GAP.4`).
run "S10 one byte over the preamble budget FIRES" fires \
  "static preamble is ${PREAMBLE_B} B (> $((PREAMBLE_B - 1)) B)" MEMORY_POINTER_PREAMBLE_BUDGET=$((PREAMBLE_B - 1))

# S11 — and it names the ROUTING repair, not a size. Same reason S2 exists: a budget that
# only said "too big" would pressure an author into deleting a pointer, which is the
# deletion 0040 §(c) and 0042 both refuse.
run "S11 the breach names the pointer contract" fires \
  "An ENUMERATION of destinations is not a pointer" MEMORY_POINTER_PREAMBLE_BUDGET=$((PREAMBLE_B - 1))

# S12 — the near miss that must stay SILENT, so S10 is not passing for an unrelated reason.
# Swept to one byte above the real preamble rather than to the live budget: a row that
# passes because the default is generous proves nothing about the predicate.
run "S12 exactly at the preamble is silent (inclusive)" silent \
  "-" MEMORY_POINTER_PREAMBLE_BUDGET=${PREAMBLE_B}

# S13 — §9's DELETE THE SUBJECT, aimed at the EXTRACTOR rather than the predicate. The
# measure is a SUBTRACTION, so a missing layer-A section would silently make the whole file
# read as preamble — failing for the wrong reason, in a message that looks like S10. It
# refuses by name instead.
run "S13 a missing layer-A section floors the extractor" fires \
  "the preamble extractor has no subject" MEMORY_POINTER_STATE_SECTION="Nope"

# ---- assertion 9: a resume field is a POINTER, not an explanation (0094) -------------
#
# The assertion the owner's directive is literally about. Its predicate is a SWEPT
# parameter, which is `-4.45`'s rule applied at the moment the check was written rather
# than when its control failed — and doing so immediately repaid itself: the first
# assignment used `${VAR:-<regex with {3}>}`, whose default TERMINATES AT THE FIRST `}`,
# so the pattern silently truncated and matched nothing. F1 is what found it.

# F1 — it FIRES, and the sweep is to a token that IS PRESENT. A control that only ever
# sweeps to something absent cannot tell a working predicate from an inert one, which is
# exactly the failure above.
run "F1 a field carrying a forbidden token FIRES" fires \
  "a pointer, not an explanation" MEMORY_POINTER_FIELD_FORBIDDEN="${LIVE_TOKEN}"

# F2 — and it names the ROUTE for the rule, not a size. Same reason S2 and S11 exist.
run "F2 the breach names where the rule is owned" fires \
  "The RULE about a field is not the field" MEMORY_POINTER_FIELD_FORBIDDEN="${LIVE_TOKEN}"

# F3 — the near miss, and it doubles as §9's DELETE THE SUBJECT run backwards: these three
# record ids were in the four fields at HEAD~1 and are gone. Silent today; it fires again
# the moment anyone re-adds one.
run "F3 the pre-0094 record ids are gone (silent)" silent \
  "-" MEMORY_POINTER_FIELD_FORBIDDEN="0050|0041|0065"

# ---- assertion 10: an overwrite-only file may not GROW (0094) ------------------------
#
# The owner's second sentence made mechanical. The pin is INCLUSIVE, so H2/H3 sweep the
# exact boundary rather than a comfortable distance from it.

# H1 — it fires.
run "H1 growth past the high-water FIRES" fires \
  "an overwrite-only file GREW" MEMORY_POINTER_HIGH_WATER=$((MEM_BYTES / 2))

# H2 — the inclusive boundary: exactly at the pin is COMPLIANT.
run "H2 exactly at the pin is silent (inclusive)" silent \
  "-" MEMORY_POINTER_HIGH_WATER=${MEM_BYTES}

# H3 — one byte below it is not. H2 and H3 together are what make the boundary real
# rather than approximately observed.
run "H3 one byte below the pin FIRES" fires \
  "an overwrite-only file GREW" MEMORY_POINTER_HIGH_WATER=$((MEM_BYTES - 1))

# ---- assertions 11 and 12: the SIX BOOTSTRAP POINTERS (BOOTSTRAP-READ-CONTRACT.2) ----
#
# The other rows here sweep parameters of `MEMORY.md`; these sweep parameters of the six
# harness pointers, in the same host because the host is the SCRIPT, not the subject
# (feedback_full_factorization — a second file would fork `run` and its exit discrimination).
#
# B1/B2 are the pair that proves assertion 11 READS its parameter rather than matching a
# constant: a token no pointer carries must fire, and a token every pointer carries must not.

# B1 — assertion 11 fires when the read contract is not routed to.
run "B1 an unrouted read contract FIRES" fires \
  "must route to NO_SUCH_CONTRACT.md" BOOTSTRAP_READ_CONTRACT=NO_SUCH_CONTRACT.md

# B2 — and stays silent on a token the pointers really do carry. Without B2, B1 is also
# satisfied by a leg that fires on every value it is given.
run "B2 a routed contract is silent" silent \
  "-" BOOTSTRAP_READ_CONTRACT=README.md

# B3 — assertion 12 fires on a set whose bodies genuinely differ. The carrier is the file
# SET, not a mutation: two tracked files that are not pointers have two different bodies,
# so the parity leg has something real to disagree about.
run "B3 two distinct bodies FIRE parity" fires \
  "distinct texts" MEMORY_BOOTSTRAP_FILES="README.md MEMORY_ARCHITECTURE.md"

# B4 — THE NEAR MISS, and the half that matters more: two pointers whose bodies are
# identical but whose TITLE LINES differ must stay silent. An extractor that failed to
# strip the title would report these two as distinct, so this row is what proves the
# title exemption Group C grants ("each may carry its own title line") is really applied.
run "B4 identical bodies under different titles are silent" silent \
  "-" MEMORY_BOOTSTRAP_FILES="AGENTS.md CLAUDE.md"

# B5 — THE FLOOR. An empty extraction compares equal to another empty extraction and
# reports "identical", so the floor must be reachable: raise it above every real body and
# the leg must say the EXTRACTOR is broken rather than report parity.
run "B5 an unreachable body floor reports EXTRACTOR failure" fires \
  "the extractor is broken" BOOTSTRAP_BODY_MIN_BYTES=100000

printf '\ncontrol_memory_sections: %d/%d PASS  (%d fires-row needle(s) held against the compliant baseline)\n' \
  "${pass}" "$((pass + fail))" "${floored}"
[[ "${fail}" -eq 0 ]] || exit 1
