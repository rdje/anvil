#!/usr/bin/env bash
#
# STRUCTURED-EMISSION-EXPANSION-2.4a — negative + positive controls for
# scripts/check_pass_order_claims.sh (the PASS-ORDER-CLAIMS doctrine).
#
# Discipline enforced here (USER-GUIDE-CLI-TABLE-SHADOW.7, decision 0047):
#   1. a control proves the check CAN fire,
#   2. the vacuity probe proves it fires on the RIGHT input — and, the half that
#      matters more here, that it stays SILENT on every near miss,
#   3. asserting the mutation LANDED proves the experiment ran at all, which is
#      the only one of the three that fails silently.
#
# AND ONE MORE, WHICH THIS DOCTRINE NEEDS MORE THAN MOST: a nonzero exit is not
# automatically "the check fired". `control_markdown_tables.sh` reported four
# PASSes it had not earned because a syntax error made bash exit 2 on every case.
# This check has three outcomes: 0 is clean, 1 is a breach, and 2 means the
# derivation could not be made. The failure rows also require the diagnostic
# that identifies their reason, since several failures share each status.
#
# THE CARRIER IS THE ORDER, NOT THE PROSE, wherever a row can be written that
# way. The defect this doctrine exists to catch arrives by REORDERING A PASS in a
# commit that edits no document, so the strongest rows mutate `src/gen/mod.rs`'s
# call sequence and read the verdict off sentences nobody touched. A control that
# only ever edits the sentence would prove the check is a grep.
#
# Run from the repository root:  bash scripts/control_pass_order_claims.sh
#
set -uo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

CHECK="scripts/check_pass_order_claims.sh"
NC="scripts/negative_control.sh"
GEN="src/gen/mod.rs"
DOC="src/ir/mux_if_emit.rs"
BOOK="book/src/knobs.md"
CFG="src/config.rs"
pass=0; fail=0

# MUTATION AND RESTORE GO THROUGH `negative_control.sh`, WHICH ALREADY OWNS THIS JOB
# (`STRUCTURED-EMISSION-EXPANSION-2.4e2`, decision 0047's "prefer not to need it"
# applied one level up: prefer not to REIMPLEMENT the tool). What this harness used
# to hand-roll — a backup directory, a `cp` in and a `cp` out — is the exact half of
# a negative control that fails silently, and it failed here: the first draft
# mutated `src/config.rs` in row D1 while backing up only three files, the `cp`
# failed, the row still printed `ok`, and the mutation was left in the working tree.
# The instrument brings four things a `cp` pair does not: a backup that is made
# before any write, a count assertion that REFUSES a no-op (exit 9) and reports it
# separately from a broken expression (exit 2), mode fidelity across the write
# (`NEGATIVE-CONTROL-MODE-FIDELITY.1`), and a restore VERIFIED against the backup in
# bytes AND in mode.
#
# The mutation marker, cleanup assertion, and pass-order diagnostics belong
# to this wrapper. The shared tool owns applying and restoring each mutation.
#
# The array still exists, and for the reason it always did: a row may only mutate a
# file the EXIT trap below knows about, so a mutation cannot escape the restore.
SUBJECTS=("$GEN" "$DOC" "$BOOK" "$CFG")

# THE TREE-RESTORED ASSERTION LIVES IN THE EXIT TRAP, NOT ON THE SUCCESS PATH.
# It used to sit after the last row, reached only when nothing had failed — which is
# precisely why it stayed silent on the run that left `src/config.rs` mutated: that
# run had already exited 1 on three failing rows, so the assertion never ran. An
# assertion that only runs when nothing went wrong is not an assertion.
#
# IT COMPARES AGAINST THE BASELINE, NOT AGAINST A PRISTINE TREE. "Restored" means
# *as I found it*, so a subject the author had legitimately modified before running
# this control does not read as debris. And it asserts `git status` DIRECTLY rather
# than re-running the check: a mutation the check happens to be silent about would
# survive a check-silence test, which is the weaker proof this replaces.
BASELINE_STATUS="$(git status --porcelain -- "${SUBJECTS[@]}")"
cleanup() {
  local rc=$? f now
  for f in "${SUBJECTS[@]}"; do
    # A subject with no recorded backup was never applied to — `restore` says so and
    # exits nonzero, which is not a finding here.
    bash "$NC" restore "$f" >/dev/null 2>&1 || true
  done
  now="$(git status --porcelain -- "${SUBJECTS[@]}")"
  if [ "$now" != "$BASELINE_STATUS" ]; then
    printf 'FAIL: the tree was NOT restored — a subject is still modified:\n' >&2
    printf '%s\n' "$now" >&2
    printf '  (baseline was:)\n%s\n' "$BASELINE_STATUS" >&2
    rc=1
  fi
  exit "$rc"
}
trap cleanup EXIT

# THE SATURATED-INSTRUMENT TRAP, PAID BEFORE ANY ROW RUNS (TOOLBOX.md §7):
# a control on a tree the check is ALREADY firing on proves nothing, because it
# fires whatever you do. Establish silence first or refuse to report at all.
baseline_out="$(bash "$CHECK" 2>&1)"; baseline_rc=$?
if [ "$baseline_rc" -ne 0 ]; then
  printf 'REFUSING TO RUN: the unmutated tree is not silent (exit %d).\n' "$baseline_rc" >&2
  printf 'Every row below would be uninterpretable. Repair the tree first:\n\n' >&2
  printf '%s\n' "$baseline_out" | sed 's/^/    /' >&2
  exit 2
fi
printf 'baseline: unmutated tree is SILENT (exit 0) — rows are interpretable\n\n'

# probe <name> <expect-exit> <file> <perl-substitution> <marker> [diagnostic]
probe() {
  local name="$1" want="$2" file="$3" expr="$4" marker="$5"
  local diagnostic="${6:-}"
  if [ "$want" -eq 1 ]; then
    diagnostic='that is not last in the order src/gen/mod.rs runs:'
  fi
  local f in_subjects=0
  for f in "${SUBJECTS[@]}"; do [ "$f" = "$file" ] && in_subjects=1; done
  if [ "$in_subjects" -eq 0 ]; then
    printf 'BROKEN  %-46s %s is not in SUBJECTS — the EXIT trap could not restore it\n' \
      "$name" "$file"
    fail=$((fail+1)); return
  fi

  # (3) THE EXPERIMENT MUST HAVE RUN, and the instrument reports the two ways it can
  # fail to, SEPARATELY — which a `perl -pi -e` cannot: it exits 0 whether or not the
  # pattern matched. 9 = the substitution matched nothing; 2 = the expression does not
  # compile. Conflating them sends you looking for the wrong bug.
  local apply_out apply_rc
  apply_out="$(bash "$NC" apply "$file" "$expr" 2>&1)"; apply_rc=$?
  if [ "$apply_rc" -ne 0 ]; then
    case "$apply_rc" in
      9) printf 'BROKEN  %-46s mutation matched NOTHING — experiment never ran\n' "$name" ;;
      2) printf 'BROKEN  %-46s the perl substitution does not compile\n' "$name" ;;
      *) printf 'BROKEN  %-46s negative_control apply failed (exit %d)\n' "$name" "$apply_rc" ;;
    esac
    printf '%s\n' "$apply_out" | sed 's/^/          /'
    fail=$((fail+1)); return
  fi

  # THE MARKER SURVIVES THE REWIRE, AND IT IS NOT REDUNDANT WITH THE COUNT ASSERTION.
  # `apply` proves SOMETHING matched; the marker proves the substitution produced the
  # text this row is about. The distinction is load-bearing here because several
  # expressions below are multi-statement, and `negative_control.sh` evaluates the
  # expression as one string — so its count is the LAST statement's. A chain whose
  # earlier link silently stopped matching would pass the count and fail this.
  if ! grep -qF "$marker" "$file"; then
    printf 'BROKEN  %-46s mutation landed but produced no marker — experiment is not the one declared\n' "$name"
    fail=$((fail+1)); bash "$NC" restore "$file" >/dev/null; return
  fi

  local out rc
  out="$(bash "$CHECK" 2>&1)"; rc=$?

  # Restore through the instrument: VERIFIED against the backup in bytes and in mode,
  # and loud if it did not reproduce it. A failed restore used to be silent.
  local restore_out restore_rc
  restore_out="$(bash "$NC" restore "$file" 2>&1)"; restore_rc=$?
  if [ "$restore_rc" -ne 0 ]; then
    printf 'BROKEN  %-46s RESTORE FAILED — the tree is not as it was found\n' "$name"
    printf '%s\n' "$restore_out" | sed 's/^/          /'
    fail=$((fail+1)); return
  fi

  # CONTROL_PASS_ORDER_UNRESTORED_SEAM is used ONLY to prove the EXIT trap's
  # tree-restored assertion can FIRE. Naming a subject here appends a byte to it AFTER
  # its verified restore — i.e. a mutation with no recorded backup, which is exactly
  # the historical defect (a file mutated that the harness never saved) and the one
  # state the trap's restore loop cannot repair. Without a seam, moving the assertion
  # into the trap would be a change nobody has watched fail, which is the self-tick
  # `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies. Re-run it against a throwaway
  # worktree, never the live tree:
  #   CONTROL_PASS_ORDER_UNRESTORED_SEAM=src/config.rs bash scripts/control_pass_order_claims.sh
  if [ "${CONTROL_PASS_ORDER_UNRESTORED_SEAM:-}" = "$file" ]; then
    printf '\n// seam: an unbacked-up mutation\n' >> "$file"
  fi

  if [ "$rc" -ne "$want" ]; then
    printf 'FAIL    %-46s expected exit %d, got %d\n' "$name" "$want" "$rc"
    printf '%s\n' "$out" | sed 's/^/          /'
    fail=$((fail+1))
  elif [ -n "$diagnostic" ] && ! grep -Fq -- "$diagnostic" <<<"$out"; then
    printf 'FAIL    %-46s exit %d without the expected diagnostic: %s\n' \
      "$name" "$rc" "$diagnostic"
    printf '%s\n' "$out" | sed 's/^/          /'
    fail=$((fail+1))
  else
    printf 'ok      %-46s exit %d\n' "$name" "$rc"
    pass=$((pass+1))
  fi
}

echo "=== A. THE ORDER IS THE CARRIER — no document is edited in these rows ==="

# Swap the last two projections. Every sentence in the tree is untouched; the
# ones about nested_generate_loop stop being true because casez now runs after it.
probe "A1 last two projections swapped" 1 "$GEN" \
  's/nested_generate_loop::annotate_nested_generate_loop_gates/__SWAP__/g;
   s/casez_mux_if_emit::annotate_casez_mux_if_gates/nested_generate_loop::annotate_nested_generate_loop_gates/g;
   s/__SWAP__/casez_mux_if_emit::annotate_casez_mux_if_gates/g' \
  'if self.cfg.casez_mux_if_emit_prob > 0.0 {'

# Move the qualifier pass BEFORE the projections in one lane only. The lanes then
# disagree on a pass they both run, so "the order" does not exist and the check
# must REFUSE (2) rather than pick one.
probe "A2 lanes disagree on a shared pass => exit 2" 2 "$GEN" \
  's/(\n\s+crate::ir::case_qualifier::annotate_case_qualifiers\()/\n        \/\/ moved\1/;
   s/(fn generate_design\(&mut self\)[^\n]*\n)/$1        crate::ir::case_qualifier::annotate_case_qualifiers(m);\n/' \
  'crate::ir::case_qualifier::annotate_case_qualifiers(m);' \
  'pass_order_census: the generator lanes do not run their shared annotate passes in the same order'

echo
echo "=== B. THE SENTENCE IS THE CARRIER — the order is untouched ==="

probe "B1 a non-last pass re-claims bare last-ness" 1 "$DOC" \
  's/This pass runs \*\*after\*\* `cone_function`/This pass runs **last**/' \
  'This pass runs **last**'

probe "B2 ... and in a doc comment on a fn, not a module" 1 "$DOC" \
  's/Must run \*\*after\*\* `cone_function` and every projection\n\/\/\/ before it/Must run **last** — after every sibling projection pass/' \
  'Must run **last**'

probe "B3 a claim SPLIT ACROSS a //! line break still fires" 1 "$DOC" \
  's/This pass runs \*\*after\*\* `cone_function` and\n\/\/! excludes/This pass runs\n\/\/! **last** and excludes/' \
  '//! **last** and excludes'

echo
echo "=== C. NEAR MISSES THAT MUST STAY SILENT (the check does not cry wolf) ==="

# The word appears, about the pass that really is last overall.
probe "C1 case_qualifier may say 'runs last'" 0 "$DOC" \
  's/(\/\/! \*\*Mutually exclusive with the sibling projections\.\*\*)/$1 The case_qualifier pass runs last./' \
  'The case_qualifier pass runs last.'

# The word appears, about the last PROJECTION, under an explicit scope.
probe "C2 'last of the ten projections' about nested" 0 "$DOC" \
  's/(\/\/! \*\*Mutually exclusive with the sibling projections\.\*\*)/$1 The nested_generate_loop pass runs last of the ten projections./' \
  'runs last of the ten projections'

# An unrelated wording change in a repaired sentence must move nothing.
probe "C3 unrelated rewording of a repaired sentence" 0 "$DOC" \
  's/marks are visible/marks are readable/' \
  'marks are readable'

# A BOOK sentence whose subject can only be guessed from prose is REPORT-ONLY.
# This is the scoping the doctrine's `proves:` line declares, asserted rather
# than trusted: if it ever starts firing, the doctrine is over-claiming.
probe "C4 a prose-only subject is report-only, not gated" 0 "$BOOK" \
  's/(\n## )/\n\nA sibling claimed it first, so this pass runs last.\n$1/' \
  'so this pass runs last.'

echo
echo "=== D. THE CHECK ITSELF MUST BE ABLE TO BREAK LOUDLY ==="

# Rename the definition and its Rust references together. The crate still
# builds, so the census reaches its own missing-definition check.
probe "D1 VERSION_GATED_EMIT_SURFACE gone => exit 2" 2 "$CFG" \
  's/\bVERSION_GATED_EMIT_SURFACE\b/RENAMED_AWAY_BY_CONTROL/g' \
  'pub const RENAMED_AWAY_BY_CONTROL' \
  'pass_order_census: VERSION_GATED_EMIT_SURFACE is not defined in src/config.rs'

echo
printf '%d row(s) PASS, %d FAIL\n' "$pass" "$fail"

# NO EXPLICIT `cleanup` CALL AND NO SUCCESS-PATH ASSERTION. Both moved into the EXIT
# trap at the top of this file, which is the whole point of `.4e2`: the restore and
# the proof that it worked now run on EVERY exit path — a failing row, the baseline
# refusal, a `set -u` abort, an interrupt — and not only when the run went well.
# Calling `cleanup` by hand here would also be wrong twice over: the trap fires
# anyway, and the function ends in `exit`, so a hand call would terminate the script
# from the middle of its own reporting.
if [ "$fail" -ne 0 ]; then exit 1; fi
exit 0
