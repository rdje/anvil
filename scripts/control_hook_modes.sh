#!/usr/bin/env bash
# control_hook_modes.sh — can the driver's HOOK-MODE meta-check fire, and does it stay
# silent on the real repository? (NEGATIVE-CONTROL-MODE-FIDELITY.2)
#
# WHAT THE LEG IS FOR. git **silently skips** a hook it cannot execute, so a lost mode bit
# turns the entire E3 layer off for every clone with no signal at all. That is not
# hypothetical here: the defect this tree owns took three executable bits in flight and
# LANDED THEM IN A COMMIT. `.1` repaired the instrument that destroyed them; this leg is
# the assertion that a lost one is seen.
#
# A GATE NOBODY HAS WATCHED FIRE IS A SELF-TICK (`DOCTRINE_ENFORCEMENT.md` §6.1), and this
# leg is worse-placed than most for going quietly inert: it lives inside a meta-check that
# almost never speaks, so nothing routine would ever exercise it.
#
#     exit 0  silent   exit 1  the leg fired   anything else  the driver is BROKEN
#
# RUNG R1 THROUGHOUT (`0047`): every row is a constructed `git ls-files -s` line fed
# through `DOCTRINE_HOOK_MODES`, so there is no substitution to mis-type, `exit 9` cannot
# occur, and NO FILE'S MODE IS TOUCHED — which matters more here than anywhere else in
# this repository, since mutating a mode is the very defect the tree exists to remove.
#
# THE NEEDLE IS SEARCHED IN STDERR ONLY (`0112`): the driver writes every message through
# `note()`, which is `>&2`, so a needle can only be satisfied by something the driver
# actually said, and never by a passing report.
#
# WHAT THE SEAM DOES NOT COVER, said plainly. `DOCTRINE_HOOK_MODES` replaces the
# DERIVATION, so these rows exercise the predicate and not `git ls-files -s`. Row `F0`
# closes the part that matters: it runs the real, unseamed path and requires it to find a
# non-zero number of tracked hooks, because a derivation returning nothing would pass the
# leg vacuously.
#
# Owned by NEGATIVE-CONTROL-MODE-FIDELITY.2.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

DRIVER="scripts/check_doctrines.sh"
WORK="${CONTROL_HOOK_MODES_DIR:-.cache/scratch/control-hook-modes}"
rm -rf "$WORK"; mkdir -p "$WORK"

pass=0 fail=0
ok()  { printf '  %-4s PASS  %s\n' "$1" "$2"; pass=$((pass + 1)); }
bad() { printf '  %-4s FAIL  %s\n' "$1" "$2"; fail=$((fail + 1)); }

TAB="$(printf '\t')"

# $1 id · $2 want-exit · $3 note · $4 needle ('-' for none) · stdin = the fixture lines
row() {
  local id="$1" want="$2" note="$3" needle="$4"
  local fixture; fixture="$(cat)"
  DOCTRINE_HOOK_MODES="$fixture" bash "$DRIVER" --hooks-only \
    > "$WORK/$id.out" 2> "$WORK/$id.err"
  local rc=$?
  if [ "$rc" != "$want" ]; then
    bad "$id" "expected exit $want, observed $rc — $note"
    sed 's/^/          /' "$WORK/$id.err" | head -5
    return
  fi
  if [ "$needle" != '-' ] && ! grep -qF "$needle" "$WORK/$id.err"; then
    bad "$id" "exit $rc as expected but the driver never said /$needle/ — $note"
    sed 's/^/          /' "$WORK/$id.err" | head -5
    return
  fi
  ok "$id" "exit $rc  $note"
}

echo "control_hook_modes: subject = $DRIVER --hooks-only"
echo "  exit 0 = silent · exit 1 = the leg fired · anything else = BROKEN"
echo

# ── THE FLOOR RUNS FIRST, ON THE REAL, UNSEAMED PATH ─────────────────────────
# The seam replaces the derivation, so nothing below can tell whether `git ls-files -s`
# reaches anything at all. This does, and it is the one property the fixtures cannot have.
bash "$DRIVER" --hooks-only > "$WORK/F0.out" 2> "$WORK/F0.err"; f0rc=$?
tracked="$(sed -nE 's/.*hook-modes ok: ([0-9]+) tracked hook.*/\1/p' "$WORK/F0.err" | head -1)"
if [ "$f0rc" -eq 0 ] && [ -n "$tracked" ] && [ "$tracked" -ge 1 ]; then
  ok F0 "the REAL derivation finds $tracked tracked hook(s) and the leg is silent on them"
else
  bad F0 "the real path gave exit $f0rc and reported '$tracked' tracked hook(s)"
  sed 's/^/          /' "$WORK/F0.err" | head -5
fi

# ── IT FIRES ─────────────────────────────────────────────────────────────────
row A1 1 'a hook committed 100644 FIRES' \
    'NOT committed executable' <<< "100644 aaaaaaa 0${TAB}.githooks/pre-commit"
row A2 1 'and the breach NAMES the file and its mode' \
    '.githooks/pre-commit (mode 100644)' <<< "100644 aaaaaaa 0${TAB}.githooks/pre-commit"
row A3 1 'and it prints the two-part repair, because chmod alone does not move the INDEX' \
    'git update-index --chmod=+x .githooks/pre-commit' <<< "100644 aaaaaaa 0${TAB}.githooks/pre-commit"
row A4 1 'one bad hook among good ones still fires, so a breach cannot be diluted' \
    '.githooks/commit-msg (mode 100644)' <<< "100755 aaaaaaa 0${TAB}.githooks/pre-commit
100644 bbbbbbb 0${TAB}.githooks/commit-msg"
row A5 1 'a SYMLINK mode (120000) is not executable either and is not waved through' \
    '(mode 120000)' <<< "120000 ccccccc 0${TAB}.githooks/pre-commit"

# ── IT STAYS SILENT ──────────────────────────────────────────────────────────
row B1 0 'two hooks committed 100755 are silent' '-' <<< "100755 aaaaaaa 0${TAB}.githooks/pre-commit
100755 bbbbbbb 0${TAB}.githooks/commit-msg"
row B2 0 'a hook whose NAME contains 100644 is judged on its mode, not on its path' '-' \
    <<< "100755 aaaaaaa 0${TAB}.githooks/pre-commit-100644"

# ── THE VACUOUS PATH, WHICH IS THE ONE THAT MUST NOT PASS ────────────────────
# An empty derivation is the shape this repository has met before: a comparison with no
# subject reports agreement. Under the seam it is a legitimate empty set, so the FLOOR
# above is what covers the real path — this row records that the seam's empty case is
# silent BY CONSTRUCTION and is therefore not evidence about the real one.
row C1 0 'an EMPTY swept set is silent — which is why F0, not this row, is the floor' '-' <<< ""

# ── THE DRIVER'S OWN INTERFACE ───────────────────────────────────────────────
bash "$DRIVER" --no-such-flag > "$WORK/D1.out" 2> "$WORK/D1.err"; d1rc=$?
if [ "$d1rc" -eq 2 ]; then
  ok D1 "exit 2  an unknown argument is refused rather than run as a no-arg invocation"
else
  bad D1 "an unknown argument gave exit $d1rc, not 2"
fi

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — delete the subject and re-run:"
# With the mode comparison neutered, row A1's fixture must stop firing. The copy is
# RE-ROOTED as part of being made and required to still PARSE, which is
# `CI-GATE-HEALTH.21`'s rule and `WORK-UNIT-ID-DOMAIN-GAP.4`'s, applied rather than
# re-learned: a copy three directories down resolves `.githooks` against the wrong root,
# and a mutation that lands and breaks the file is not a weakened subject.
Z="$WORK/z-driver.sh"
sed -e "s|^ROOT=.*\$|ROOT='$ROOT'|" -e 's|^  if \[\[ "${mode}" != "100755" \]\]; then$|  if false; then|' \
    "$DRIVER" > "$Z"
if ! grep -q "^ROOT='$ROOT'\$" "$Z" || ! grep -q '^  if false; then$' "$Z" || ! bash -n "$Z" 2>/dev/null; then
  bad Z1 "the subject mutation did not land, or the copy no longer parses — the row would be vacuous"
else
  DOCTRINE_HOOK_MODES="100644 aaaaaaa 0${TAB}.githooks/pre-commit" bash "$Z" --hooks-only \
    > "$WORK/Z1.out" 2> "$WORK/Z1.err"; zrc=$?
  if [ "$zrc" -eq 0 ]; then
    ok Z1 "with the mode comparison neutered the 100644 fixture goes SILENT — so the comparison is what decides"
  else
    bad Z1 "expected exit 0 from the neutered comparison, observed $zrc"
  fi
fi

echo
echo "control_hook_modes: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
[ "$fail" -eq 0 ] || exit 1
