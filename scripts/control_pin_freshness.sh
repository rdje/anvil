#!/usr/bin/env bash
# control_pin_freshness.sh — can `scripts/pin_freshness.sh` tell a STALE pin from a
# fresh one, and does it keep "could not determine" out of both? (CI-GATE-HEALTH.21)
#
# THE INSTRUMENT EXISTS BECAUSE A DOCTRINE CANNOT: answering "is this pin the current
# stable?" needs the network, which DOCTRINE_ENFORCEMENT.md section 4(3) forbids a
# registered check. So nothing re-runs it on a schedule, and the only thing standing
# between it and quiet wrongness is this control.
#
#     exit 0  the pin IS the current stable, or is ahead of it
#     exit 1  a newer stable exists — a finding with a named act
#     exit 2  COULD NOT DETERMINE — and never either of the other two
#
# TWO ROWS CARRY MOST OF THE VALUE. `B10` compares `1.98.0` against `1.100.0`, which a
# STRING comparison calls fresh and a NUMERIC one calls stale — the classic sort bug,
# and it becomes reachable the moment Rust ships a three-digit minor. `B4` is the
# absent-`stable`-line case: `rustup check` reports a channel only when that channel
# is INSTALLED, so a machine without one learns nothing, and learning nothing must not
# read as a clean bill of health.
#
# RUNG R1 (decision 0047) for every parse row: each is a CONSTRUCTED `rustup check`
# reply fed through `ANVIL_PIN_FRESHNESS_FIXTURE`, so there is no substitution to
# mis-type and `exit 9` cannot occur. The pin side is driven the same way through
# `ANVIL_HYGIENE_CI_YML`. No tracked file is mutated. Of the three section-9 rows, two
# SWEEP a declared predicate parameter and one mutates a COPY — which is re-rooted as
# part of being made, asserted to have landed, and required to still PARSE.
#
# WHAT THE SEAM DOES NOT COVER: the fixture replaces the `rustup check` CALL, so the
# parse rows exercise the extraction and the comparison and not the invocation. Row
# `A1` runs the live, unseamed path and holds its report against an independent read.
#
# Owned by CI-GATE-HEALTH.21.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

SUBJECT="scripts/pin_freshness.sh"
WORK="${CONTROL_PIN_FRESHNESS_DIR:-.cache/scratch/control-pin-freshness}"
rm -rf "$WORK"; mkdir -p "$WORK"

pass=0 fail=0
ok()  { printf '  %-4s PASS  %s\n' "$1" "$2"; pass=$((pass + 1)); }
bad() { printf '  %-4s FAIL  %s\n' "$1" "$2"; fail=$((fail + 1)); }

# $1 id · $2 want-exit · $3 note · $4 optional grep the OUTPUT must contain · stdin = reply
row() {
  local id="$1" want="$2" note="$3" want_text="${4:-}" f="$WORK/$1.txt"
  cat > "$f"
  # THE TWO STREAMS ARE KEPT APART (WORK-UNIT-ID-DOMAIN-GAP.5). The subject prints its
  # report to STDOUT and every refusal to STDERR, so a row expecting a NON-ZERO exit
  # searches stderr alone and its needle can then only be satisfied by a refusal. Merging
  # them is what let a sibling control's needle match a COMPLIANT line and pass while
  # asserting nothing; the census that found it is `.5`'s, and 7 of the 9 controls it
  # examined were already immune for exactly this reason.
  ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$f" bash "$SUBJECT" > "$WORK/$id.out" 2> "$WORK/$id.err"
  local rc=$?
  if [ "$rc" != "$want" ]; then
    bad "$id" "expected exit $want, observed $rc — $note"
    cat "$WORK/$id.out" "$WORK/$id.err" | sed 's/^/          /' | head -6
    return
  fi
  local corpus="$WORK/$id.out"
  [ "$want" != 0 ] && corpus="$WORK/$id.err"
  if [ -n "$want_text" ] && ! grep -qE "$want_text" "$corpus"; then
    bad "$id" "exit $rc as expected but the $( [ "$want" != 0 ] && echo 'REFUSAL' || echo 'report' ) never says /$want_text/ — $note"
    cat "$WORK/$id.out" "$WORK/$id.err" | sed 's/^/          /' | head -6
    return
  fi
  ok "$id" "exit $rc  $note"
}

# $1 id · $2 want-exit · $3 note · $4… command (env prefixes allowed)
rowcmd() {
  local id="$1" want="$2" note="$3"; shift 3
  "$@" > "$WORK/$id.out" 2>&1
  local rc=$?
  if [ "$rc" = "$want" ]; then
    ok "$id" "exit $rc  $note"
  else
    bad "$id" "expected exit $want, observed $rc — $note"
    sed 's/^/          /' "$WORK/$id.out" | head -8
  fi
}

# A `rustup check` reply that differs from a real one only where the row is about.
reply() { printf '%s\nrustup - up to date : 1.29.0\n' "$1"; }

echo "control_pin_freshness: subject = $SUBJECT"
echo "  exit 0 = fresh or ahead · exit 1 = a newer stable exists · exit 2 = could not determine"
echo

# ── THE FLOOR RUNS FIRST ──────────────────────────────────────────────────────
# Every fixture row below is compared against the REAL pin, so if the pin does not
# resolve the rows are measuring nothing.
PIN="$(bash "$ROOT/scripts/hygiene.sh" --print-toolchain 2>/dev/null)"
if [ -z "$PIN" ]; then
  bad F0 "scripts/hygiene.sh --print-toolchain resolved nothing — every row below would be vacuous"
  echo; echo "control_pin_freshness: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
  exit 1
fi
ok F0 "the pin resolves to $PIN, so the comparisons below have a left-hand side"

# ── THE LIVE PATH ─────────────────────────────────────────────────────────────
bash "$SUBJECT" > "$WORK/A1.out" 2>&1; a1rc=$?
a1last="$(tail -1 "$WORK/A1.out")"
if [ "$a1rc" != 0 ] && [ "$a1rc" != 1 ] && [ "$a1rc" != 2 ]; then
  bad A1 "the live path returned exit $a1rc, which is outside the declared set {0,1,2}"
elif [ "$a1last" != "pin_freshness: EXIT $a1rc" ]; then
  bad A1 "the last line is '$a1last', which does not carry exit $a1rc — a piped caller would lose the verdict"
elif command -v rustup >/dev/null 2>&1; then
  indep="$(rustup check 2>&1 | grep -E '^stable([-[:space:]]|$)' | head -1 | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | tail -1)"
  said="$(grep -oE 'current stable [0-9]+\.[0-9]+\.[0-9]+' "$WORK/A1.out" | head -1 | awk '{print $3}')"
  if [ "$a1rc" = 2 ]; then
    ok A1 "exit 2 on the live path — could not determine, and it says so rather than guessing"
  elif [ -n "$indep" ] && [ "$said" = "$indep" ]; then
    ok A1 "exit $a1rc  the live path reports current stable $said, which an independent read of rustup check agrees with"
  else
    bad A1 "the live path reported current stable '$said' while an independent read says '$indep'"
  fi
else
  [ "$a1rc" = 2 ] && ok A1 "exit 2 with no rustup on PATH — not a statement about the pin" \
                  || bad A1 "no rustup on PATH, yet the live path returned exit $a1rc rather than 2"
fi

# ── THE PARSE AND THE COMPARISON ──────────────────────────────────────────────
row B1 0 'an up-to-date stable equal to the pin is FRESH' \
    'the pin IS the current stable' <<< "$(reply "stable-aarch64-apple-darwin - Up to date : ${PIN} (88d9e12ae 2026-08-18)")"
row B2 1 'a newer stable is a FINDING, and the act is named with the exact edit' \
    'CI_RUST_TOOLCHAIN.*1\.99\.0' <<< "$(reply "stable-aarch64-apple-darwin - update available: ${PIN} (aaa 2026-08-18) -> 1.99.0 (bbb 2026-10-06)")"
row B3 0 'a released stable OLDER than the pin is ahead-ness, not staleness' \
    'AHEAD' <<< "$(reply 'stable-aarch64-apple-darwin - Up to date : 1.97.0 (ccc 2026-07-07)')"
row B4 2 'NO stable line — rustup reports a channel only when it is installed, so this machine learns nothing' \
    'not that the pin is' <<< "rustup - up to date : 1.29.0"
row B5 2 'an empty reply is undetermined, never fresh' <<< ""
row B6 2 'a stable line carrying no numbered release' \
    '' <<< "$(reply 'stable-aarch64-apple-darwin - Up to date : unknown')"
row B7 2 'a line that merely CONTAINS the word stable does not count as the stable line' \
    '' <<< "$(reply 'beta-aarch64-apple-darwin - update available: 1.98.0 (ddd 2026-08-18) -> 1.99.0-beta.1 (eee 2026-09-01) via stable')"
row B9 1 'a PATCH-level move is staleness too' \
    '1\.98\.1' <<< "$(reply "stable-aarch64-apple-darwin - update available: ${PIN} (aaa 2026-08-18) -> 1.98.1 (fff 2026-09-02)")"
row B10 1 'THE SORT BUG: 1.100.0 is NEWER than 1.98.0, which a string comparison gets backwards' \
    '1\.100\.0' <<< "$(reply 'stable-aarch64-apple-darwin - Up to date : 1.100.0 (ggg 2027-01-01)')"
rowcmd B8 2 'a fixture path pointing at no file' \
    env ANVIL_PIN_FRESHNESS_FIXTURE="$WORK/does-not-exist.txt" bash "$SUBJECT"

# ── THE PIN SIDE, THROUGH THE READER THAT OWNS IT ─────────────────────────────
workflow() {   # $1 = the CI_RUST_TOOLCHAIN value line, verbatim
cat <<YAML
name: CI
on:
  push:
    branches: [main]
env:
$1
jobs:
  hygiene:
    runs-on: ubuntu-latest
    steps:
      - run: cargo test
YAML
}
workflow "  CI_RUST_TOOLCHAIN: 'nightly-2026-01-01'" > "$WORK/C1.yml"
workflow "  CI_RUST_TOOLCHAIN: 'stable'"             > "$WORK/C2.yml"
workflow "  RUSTFLAGS: -D warnings"                  > "$WORK/C3.yml"
FRESH_FIX="$WORK/fresh.txt"; reply "stable-aarch64-apple-darwin - Up to date : ${PIN} (hhh 2026-08-18)" > "$FRESH_FIX"

rowcmd C1 2 'a DATED NIGHTLY pin has no staleness defined against a numbered stable' \
    env ANVIL_HYGIENE_CI_YML="$PWD/$WORK/C1.yml" ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$FRESH_FIX" bash "$SUBJECT"
rowcmd C2 2 'a CHANNEL pin is the floating stable .19 pinned to get away from, not a fresh pin' \
    env ANVIL_HYGIENE_CI_YML="$PWD/$WORK/C2.yml" ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$FRESH_FIX" bash "$SUBJECT"
rowcmd C3 2 'an UNRESOLVABLE pin is not a freshness question yet' \
    env ANVIL_HYGIENE_CI_YML="$PWD/$WORK/C3.yml" ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$FRESH_FIX" bash "$SUBJECT"
if grep -q 'declares no top-level env key' "$WORK/C3.out"; then
  ok C4 "exit 2  and C3 carries the PIN READER's own named diagnosis rather than a generic failure"
else
  bad C4 "C3 exited 2 but never surfaced scripts/hygiene.sh's named diagnosis — the reason is lost"
fi
rowcmd G1 2 'a nonsense argument is refused rather than guessed at' \
    bash "$SUBJECT" --no-such-flag

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — delete the subject and re-run:"

# The copies are RE-ROOTED as part of being made: the subject resolves its repo root
# from its own location and then calls scripts/hygiene.sh through it, so a copy three
# directories down would fail to find the pin reader at all and return exit 2 for a
# reason unrelated to the mutation. That trap cost a wrong-reason PASS at .22.
mutate_copy() {   # $1 out-path · $2… sed expressions
  local out="$1"; shift
  local args=() e
  for e in "$@"; do args=("${args[@]}" -e "$e"); done
  sed -e "s|^ROOT=.*\$|ROOT='$ROOT'|" "${args[@]}" "$SUBJECT" > "$out"
  grep -q "^ROOT='$ROOT'\$" "$out" || return 1
  # A MUTATED COPY THAT NO LONGER PARSES IS NOT A WEAKENED SUBJECT, it is a broken
  # one — and its exit code then means nothing. This guard exists because the first
  # draft of `Z2` sed-ed the middle of a multi-line pipeline, produced a copy bash
  # could not run, and the row PASSED on a loose `exit != 2`. `bash -n` is the floor
  # every file mutation here now has to clear.
  bash -n "$out" 2>/dev/null
}

# Z1 — the COMPARISON. With cmp_ver forced to "equal", the newer-stable fixture must
# stop reporting a finding. If it still reports one, the comparison is not what decides.
Z1S="$WORK/z1-subject.sh"
if ! mutate_copy "$Z1S" 's@^  local a="\$1" b="\$2" i$@  return 0  # mutated@' \
   || ! grep -q '^  return 0  # mutated$' "$Z1S"; then
  bad Z1 "the subject mutation did not land — the row would be vacuous"
else
  ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$WORK/B2.txt" bash "$Z1S" > "$WORK/Z1.out" 2>&1; zrc=$?
  if [ "$zrc" -eq 0 ]; then
    ok Z1 "with cmp_ver forced to 'equal', the newer-stable fixture reports FRESH — so the comparison is what decides"
  else
    bad Z1 "expected exit 0 from the neutered comparison, observed $zrc — something else is deciding"
  fi
fi

# Z2 / Z3 — the ANCHOR, swept rather than sed-ed. `^stable` is what keeps a beta or
# nightly line from supplying "the stable release", and the predicate is a parameter
# precisely so this can be shown without rewriting the subject (decision 0094).
#
# BOTH DIRECTIONS ARE SWEPT, which is 0094's other rule: a sweep only to something
# that must NOT fire agrees with a predicate that has been silently disabled. `Z2`
# widens the anchor and requires the beta line's `1.99.0` to be read as the stable
# release — `1` where the anchored subject says `2`. `Z3` sweeps to a pattern nothing
# can match and requires `2`, which proves the parameter is consulted at all.
rowcmd Z2 1 'widening the anchor makes a BETA line supply the stable release — so the anchor is what keeps it out' \
    env ANVIL_PIN_STABLE_LINE_RE='stable' ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$WORK/B7.txt" bash "$SUBJECT"
rowcmd Z3 2 'sweeping the anchor to a pattern nothing matches yields could-not-determine — the parameter is really consulted' \
    env ANVIL_PIN_STABLE_LINE_RE='^this-matches-nothing$' ANVIL_PIN_FRESHNESS_FIXTURE="$PWD/$WORK/B1.txt" bash "$SUBJECT"

echo
echo "control_pin_freshness: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
[ "$fail" -eq 0 ] || exit 1
