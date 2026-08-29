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
# This check has THREE outcomes by design — 1 is a breach, 2 is "the derivation
# could not be made" — so every row discriminates the CODE, never merely nonzero.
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
GEN="src/gen/mod.rs"
DOC="src/ir/mux_if_emit.rs"
BOOK="book/src/knobs.md"
CFG="src/config.rs"
WORK=".cache/scratch/control-pass-order"
pass=0; fail=0

# EVERY FILE A ROW MAY TOUCH IS BACKED UP BEFORE ANY ROW RUNS, and the list is
# derived from one array so a row cannot mutate a file the harness never saved.
# THAT IS NOT A PRECAUTION, IT IS A REPAIR: the first draft of this control
# mutated `src/config.rs` in row D1 while backing up only three files, so `cp`
# failed, the row still reported `ok`, and the mutation was left in the working
# tree. It is decision 0047's "the experiment never ran" arriving through the
# RESTORE leg instead of the match leg — a class `negative_control.sh` covers and
# a hand-rolled harness does not get for free.
SUBJECTS=("$GEN" "$DOC" "$BOOK" "$CFG")

mkdir -p "$WORK"
saved() { printf '%s/%s.orig' "$WORK" "$(basename "$1")"; }
cleanup() {
  local f
  for f in "${SUBJECTS[@]}"; do
    [ -f "$(saved "$f")" ] && cp "$(saved "$f")" "$f"
  done
}
trap cleanup EXIT
for f in "${SUBJECTS[@]}"; do cp "$f" "$(saved "$f")"; done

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

# probe <name> <expect-exit> <file> <perl-substitution> <marker-that-must-appear>
probe() {
  local name="$1" want="$2" file="$3" expr="$4" marker="$5"
  if [ ! -f "$(saved "$file")" ]; then
    printf 'BROKEN  %-46s %s is not in SUBJECTS — refusing to mutate an unsaved file\n' \
      "$name" "$file"
    fail=$((fail+1)); return
  fi
  cp "$(saved "$file")" "$file"
  perl -0777 -pi -e "$expr" "$file"

  # (3) prove the sabotage landed BEFORE reading any verdict.
  if ! grep -qF "$marker" "$file"; then
    printf 'BROKEN  %-46s mutation did NOT land — experiment never ran\n' "$name"
    fail=$((fail+1)); cp "$(saved "$file")" "$file"; return
  fi

  local out rc
  out="$(bash "$CHECK" 2>&1)"; rc=$?
  cp "$(saved "$file")" "$file"

  if [ "$rc" -eq "$want" ]; then
    printf 'ok      %-46s exit %d\n' "$name" "$rc"
    pass=$((pass+1))
  else
    printf 'FAIL    %-46s expected exit %d, got %d\n' "$name" "$want" "$rc"
    printf '%s\n' "$out" | sed 's/^/          /'
    fail=$((fail+1))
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
  'crate::ir::case_qualifier::annotate_case_qualifiers(m);'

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

# Remove the one definition the census reads instead of re-typing. This is the
# vacuity probe: the derivation becomes impossible, and the check must say so
# (2) rather than report a clean tree (0).
probe "D1 VERSION_GATED_EMIT_SURFACE gone => exit 2" 2 "$CFG" \
  's/pub const VERSION_GATED_EMIT_SURFACE/pub const RENAMED_AWAY_BY_CONTROL/' \
  'pub const RENAMED_AWAY_BY_CONTROL'

cleanup
echo
printf '%d row(s) PASS, %d FAIL\n' "$pass" "$fail"
if [ "$fail" -ne 0 ]; then exit 1; fi

# Leaving the tree as we found it is part of the control, not housekeeping.
final_rc=0; bash "$CHECK" >/dev/null 2>&1 || final_rc=$?
if [ "$final_rc" -ne 0 ]; then
  printf 'FAIL: the tree was not restored — check exits %d after the run\n' "$final_rc" >&2
  exit 1
fi
printf 'tree restored: check is silent again (exit 0)\n'
