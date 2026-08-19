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
#   S10–S13 assertion 8, the 1,536 B static-preamble budget            (`0092`,
#           leaf `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43`)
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
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

CHECK="scripts/check_memory_architecture.sh"
LOG="$(mktemp)"
trap 'rm -f "${LOG}"' EXIT

pass=0; fail=0

# run <label> <expected-verdict: fires|silent> <expected-substring|-> [ENV=VAL ...]
run() {
  local label="$1" expect="$2" needle="$3"; shift 3
  local rc observed
  env "$@" bash "${CHECK}" > "${LOG}" 2>&1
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
  if [[ "${needle}" != "-" ]] && ! grep -qF "${needle}" "${LOG}"; then
    printf 'FAIL  %-52s verdict %s but message missing: %s\n' "${label}" "${observed}" "${needle}"
    fail=$((fail+1)); return
  fi
  printf 'PASS  %-52s %s\n' "${label}" "${observed}"
  pass=$((pass+1))
}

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
run "S4 prefix match on a decorated heading is silent" silent \
  "-" MEMORY_POINTER_SECTIONS="How to resume|Current state"

# S5 — the other near miss: a permitted list WIDER than the file must stay silent on the
# forbid leg. Only the require leg (S3) may speak, and only for the absent member.
run "S5 widening beyond the file is silent on forbid" silent \
  "-" MEMORY_POINTER_SECTIONS="How to resume|Current state|How to"

# S6 — the PER-FIELD budget fires. Sweep it below the largest real field: this is what a
# `next_action` carrying a queue, or a `blockers` explaining instead of pointing, looks
# like. It is the assertion that BINDS after 0070 — the file cap is the backstop.
run "S6 an over-budget field FIRES" fires \
  "carrying more than one value" MEMORY_POINTER_FIELD_BUDGET=64

# S7 — and it names the field, not just the file. The whole reason a per-field budget
# beats a smaller cap is that the repair is local and addressed.
run "S7 the breach names the offending field" fires \
  "blockers is" MEMORY_POINTER_FIELD_BUDGET=64

# S8 — the near miss: a budget just above the largest real field must stay silent, so S6
# is not passing for some unrelated reason.
run "S8 a budget above the largest field is silent" silent \
  "-" MEMORY_POINTER_FIELD_BUDGET=384

# S9 — the file cap still exists as a backstop and can still fire. Swept, so no file is
# touched; proves raising it to 32,768 did not neuter it.
# The needle must be UNIQUE to the cap path: "carrying more than one value" also appears
# in the per-field message, so using it here would let S9 pass on S6's assertion firing —
# a row that reports the wrong mechanism is worse than a row that fails.
run "S9 the file byte cap still FIRES when swept" fires \
  "bytes (> cap 1000)" MEMORY_POINTER_BYTE_CAP=1000

# ---- assertion 8: the STATIC PREAMBLE is budgeted (decision 0092, -4.43) -------------
#
# The half `0070` could not close. A closed section set stops a FIFTH section and says
# nothing about the size of the two it permits — measured 2026-08-19, 64.8 % of layer A's
# file was not layer A, and the registry's own health-target derivation named the preamble
# as an INPUT that no check held. These four rows are the pair-per-floor discipline `-4.2`
# established: every one is a FIRES paired with the near miss that must stay SILENT.

# S10 — it fires. Swept below the real preamble: this is what an enumeration, a routing
# table, or a paragraph explaining the file to itself looks like to the check.
run "S10 an over-budget preamble FIRES" fires \
  "static preamble is" MEMORY_POINTER_PREAMBLE_BUDGET=512

# S11 — and it names the ROUTING repair, not a size. Same reason S2 exists: a budget that
# only said "too big" would pressure an author into deleting a pointer, which is the
# deletion 0040 §(c) and 0042 both refuse.
run "S11 the breach names the pointer contract" fires \
  "An ENUMERATION of destinations is not a pointer" MEMORY_POINTER_PREAMBLE_BUDGET=512

# S12 — the near miss that must stay SILENT, so S10 is not passing for an unrelated reason.
# Swept to one byte above the real preamble rather than to the live budget: a row that
# passes because the default is generous proves nothing about the predicate.
run "S12 a budget one byte above the preamble is silent" silent \
  "-" MEMORY_POINTER_PREAMBLE_BUDGET=719

# S13 — §9's DELETE THE SUBJECT, aimed at the EXTRACTOR rather than the predicate. The
# measure is a SUBTRACTION, so a missing layer-A section would silently make the whole file
# read as preamble — failing for the wrong reason, in a message that looks like S10. It
# refuses by name instead.
run "S13 a missing layer-A section floors the extractor" fires \
  "the preamble extractor has no subject" MEMORY_POINTER_STATE_SECTION="Nope"

printf '\ncontrol_memory_sections: %d/%d PASS\n' "${pass}" "$((pass + fail))"
[[ "${fail}" -eq 0 ]] || exit 1
