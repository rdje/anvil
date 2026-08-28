#!/usr/bin/env bash
# control_hygiene.sh — does `scripts/hygiene.sh` resolve CI's pin, REFUSE every way
# of not having one, and stay silent on the real file? (CI-GATE-HEALTH.22)
#
# THE ONE FAILURE MODE THE OWNING LEAF NAMED IN ADVANCE is a SILENT FALLBACK: a
# reader that cannot find `CI_RUST_TOOLCHAIN` and quietly runs on the developer's
# default toolchain would reinstate the exact E3/E4 divergence the subject exists
# to remove, and would do it while printing a green. So most rows below are about
# the REFUSAL rather than about the happy path, and row `Z1` installs that fallback
# into a copy of the subject to prove the refusal is what decides.
#
#     exit 0  the pin resolved / every selected step passed
#     exit 1  a step RAN and FAILED — a defect in the tree
#     exit 2  the gate COULD NOT RUN — and never either of the other two
#
# RUNG R1 FOR EVERY RESOLUTION ROW (decision 0047): each is a CONSTRUCTED workflow
# fixture fed through `ANVIL_HYGIENE_CI_YML`, so there is no substitution to
# mis-type and `exit 9` cannot occur. No tracked file is mutated; the two §9 rows
# mutate a COPY of the subject and assert the mutation landed before believing it.
#
# WHAT THE SEAM DOES NOT COVER, said plainly. `ANVIL_HYGIENE_CI_YML` replaces the
# FILE, not the cargo invocations, so the fixture rows exercise the resolution and
# the exit-code discrimination and not the gate itself. Three rows close part of
# that: `A1` runs the real, unseamed path; `A2` proves a byte-copy of the real file
# resolves identically, so the seam is faithful; and `G3` runs the live gate end to
# end on the real pin.
#
# Owned by CI-GATE-HEALTH.22.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

SUBJECT="scripts/hygiene.sh"
REAL_CI=".github/workflows/ci.yml"
WORK="${CONTROL_HYGIENE_DIR:-.cache/scratch/control-hygiene}"
rm -rf "$WORK"; mkdir -p "$WORK"

pass=0 fail=0

ok()   { printf '  %-4s PASS  %s\n' "$1" "$2"; pass=$((pass + 1)); }
bad()  { printf '  %-4s FAIL  %s\n' "$1" "$2"; fail=$((fail + 1)); }

# $1 id · $2 want-exit · $3 want-stdout ('' = do not check) · $4 note · stdin = fixture
row() {
  local id="$1" want="$2" wantout="$3" note="$4" f="$WORK/$1.yml"
  cat > "$f"
  local out
  out="$(ANVIL_HYGIENE_CI_YML="$f" bash "$SUBJECT" --print-toolchain 2>"$WORK/$id.err")"
  local rc=$?
  printf '%s\n' "$out" > "$WORK/$id.out"
  if [ "$rc" != "$want" ]; then
    bad "$id" "expected exit $want, observed $rc — $note"
    sed 's/^/          /' "$WORK/$id.err" | head -6
    return
  fi
  if [ -n "$wantout" ] && [ "$out" != "$wantout" ]; then
    bad "$id" "exit $rc as expected but printed '$out', wanted '$wantout' — $note"
    return
  fi
  ok "$id" "exit $rc  $note"
}

# $1 id · $2 want-exit · $3 note · $4… command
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

# A workflow fixture that differs from the real one ONLY where the row is about.
fixture() {
  cat <<YAML
name: CI
on:
  push:
    branches: [main]
env:
  CARGO_TERM_COLOR: always
$1
jobs:
  hygiene:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo test
YAML
}

echo "control_hygiene: subject = $SUBJECT"
echo "  exit 0 = resolved / green · exit 1 = a step failed · exit 2 = could not run"
echo

# ── THE FLOOR RUNS FIRST ──────────────────────────────────────────────────────
# Every row below compares against a value extracted from the real workflow. If
# that extraction returns nothing, the comparisons are vacuous and say nothing —
# the exact failure `sweep_controls.py` exists to catch, so it is checked before
# anything runs rather than assumed.
EXPECTED_PIN="$(sed -nE "s/^[[:space:]]+CI_RUST_TOOLCHAIN:[[:space:]]*'?([A-Za-z0-9][A-Za-z0-9._+-]*)'?.*$/\1/p" "$REAL_CI" | head -1)"
if [ -z "$EXPECTED_PIN" ]; then
  bad F0 "no CI_RUST_TOOLCHAIN could be extracted from $REAL_CI by an independent reader — every row below would be vacuous"
  echo
  echo "control_hygiene: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
  exit 1
fi
ok F0 "an independent sed reader finds CI_RUST_TOOLCHAIN = $EXPECTED_PIN in $REAL_CI"

# ── THE REAL FILE: the subject must stay SILENT on it ─────────────────────────
out="$(bash "$SUBJECT" --print-toolchain 2>"$WORK/A1.err")"; rc=$?
if [ "$rc" -eq 0 ] && [ "$out" = "$EXPECTED_PIN" ] && [ ! -s "$WORK/A1.err" ]; then
  ok A1 "exit 0  the real $REAL_CI resolves to $out, with nothing on stderr"
else
  bad A1 "the real file gave exit $rc, stdout '$out' (wanted '$EXPECTED_PIN'), stderr $(wc -c <"$WORK/A1.err") bytes"
  sed 's/^/          /' "$WORK/A1.err" | head -6
fi

cp "$REAL_CI" "$WORK/A2.yml"
out="$(ANVIL_HYGIENE_CI_YML="$WORK/A2.yml" bash "$SUBJECT" --print-toolchain 2>/dev/null)"; rc=$?
if [ "$rc" -eq 0 ] && [ "$out" = "$EXPECTED_PIN" ]; then
  ok A2 "exit 0  a byte-copy of the real file through the seam resolves identically — the seam is faithful"
else
  bad A2 "the seam disagrees with the real path: exit $rc, '$out' vs '$EXPECTED_PIN'"
fi

# ── THE KEY IS ABSENT, IN EVERY WAY IT CAN BE ────────────────────────────────
row B1 2 '' 'no CI_RUST_TOOLCHAIN key at all' <<< "$(fixture '  RUSTFLAGS: -D warnings')"
row B2 2 '' 'a RENAMED key is not fuzzy-matched' <<< "$(fixture "  CI_RUST_TOOLCHAIN_X: '1.98.0'")"
row B3 2 '' 'a COMMENTED-OUT pin is not a declaration' <<< "$(fixture "  # CI_RUST_TOOLCHAIN: '1.98.0'
  RUSTFLAGS: -D warnings")"
row B4 2 '' "release.yml's RUST_TOOLCHAIN is NOT fallen back to — that would silently run the local gate at the MSRV" <<< "$(fixture "  RUST_TOOLCHAIN: '1.95'")"

# ── THE KEY IS THERE AND THE VALUE IS NOT A TOOLCHAIN ────────────────────────
row C1 2 '' 'an empty value is not a toolchain' <<< "$(fixture '  CI_RUST_TOOLCHAIN:')"
row C2 2 '' "an explicitly empty '' is not a toolchain" <<< "$(fixture "  CI_RUST_TOOLCHAIN: ''")"
row C3 2 '' 'a ${{ }} expression cannot be resolved outside a runner' <<< "$(fixture "  CI_RUST_TOOLCHAIN: \${{ matrix.toolchain }}")"
row C4 2 '' 'an embedded space is refused rather than handed to cargo' <<< "$(fixture "  CI_RUST_TOOLCHAIN: '1.98.0 --offline'")"

# ── THE ENV BLOCK ITSELF ─────────────────────────────────────────────────────
row D1 2 '' 'no top-level env: mapping at all' <<< "name: CI
on:
  push:
    branches: [main]
jobs:
  hygiene:
    runs-on: ubuntu-latest
    steps:
      - run: cargo test"
row D2 2 '' 'env: present but a scalar, not a mapping' <<< "name: CI
env: nothing-here
jobs:
  hygiene:
    steps:
      - run: cargo test"
row D3 2 '' 'a pin that lives only in a JOB env is a MISSING pin here, loudly — never a silently different one' <<< "name: CI
jobs:
  hygiene:
    runs-on: ubuntu-latest
    env:
      CI_RUST_TOOLCHAIN: '1.98.0'
    steps:
      - run: cargo test"

# ── THE FILE ITSELF ──────────────────────────────────────────────────────────
# E1 replays the REAL 2026-06-21 defect that kept this workflow from being
# scheduled at all for nine weeks (CI-GATE-HEALTH.2): a plain YAML scalar may not
# contain ": ", so one ordinary `run:` line aborts the whole document.
row E1 2 '' 'the real 2026-06-21 unparseable-workflow line is reported as unparseable, not as a missing key' <<< "name: CI
env:
  CI_RUST_TOOLCHAIN: '1.98.0'
jobs:
  hygiene:
    steps:
      - run: echo \"tree clean: no — investigate\""
rowcmd E2 2 'a workflow file that does not exist' \
    env ANVIL_HYGIENE_CI_YML="$WORK/does-not-exist.yml" bash "$SUBJECT" --print-toolchain
: > "$WORK/E3.yml"
rowcmd E3 2 'an EMPTY workflow file parses into zero documents and must not read as a pin' \
    env ANVIL_HYGIENE_CI_YML="$WORK/E3.yml" bash "$SUBJECT" --print-toolchain

# ── LEGITIMATE FORMS MUST NOT BE REFUSED (the cry-wolf half) ─────────────────
row F1 0 '1.98.0'            'an UNQUOTED version resolves' <<< "$(fixture '  CI_RUST_TOOLCHAIN: 1.98.0')"
row F2 0 '1.98.0'            'a DOUBLE-quoted version resolves' <<< "$(fixture '  CI_RUST_TOOLCHAIN: "1.98.0"')"
row F3 0 'stable'            'a channel name is a legal toolchain name' <<< "$(fixture "  CI_RUST_TOOLCHAIN: 'stable'")"
row F4 0 'nightly-2026-01-01' 'a dated nightly is a legal toolchain name' <<< "$(fixture "  CI_RUST_TOOLCHAIN: 'nightly-2026-01-01'")"
row F5 0 '1.98.0'            'a trailing YAML comment does not become part of the value' <<< "$(fixture "  CI_RUST_TOOLCHAIN: '1.98.0'  # bumped by CI-GATE-HEALTH.21")"

# ── THE RUN PATH: a missing toolchain must be NAMED and ACTIONABLE ───────────
fixture "  CI_RUST_TOOLCHAIN: '99.99.99'" > "$WORK/G1.yml"
ANVIL_HYGIENE_CI_YML="$WORK/G1.yml" bash "$SUBJECT" > "$WORK/G1.out" 2>&1; rc=$?
if [ "$rc" -eq 2 ] && grep -q 'rustup toolchain install 99\.99\.99' "$WORK/G1.out"; then
  ok G1 "exit 2  an uninstalled toolchain prints the install command by name, and does not run cargo"
else
  bad G1 "expected exit 2 and a named 'rustup toolchain install 99.99.99', observed exit $rc"
  sed 's/^/          /' "$WORK/G1.out" | head -8
fi
rowcmd G2 2 'a nonsense argument is refused rather than guessed at' \
    bash "$SUBJECT" --no-such-flag
rowcmd G3 0 'the LIVE gate on the real pin: fmt + clippy green on the toolchain CI runs' \
    bash "$SUBJECT"

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — install the failure the acceptance forbids, and re-run:"

# Both §9 rows run a MUTATED COPY of the subject, and the copy is RE-ROOTED as part
# of being made. That second edit is not cosmetic and is stated rather than hidden:
# the subject derives its repo root from its own location, so a copy sitting three
# directories down resolves every repo-relative path — the fixture it is handed, and
# `Cargo.toml` itself — against the wrong root, and comes back `exit 2` for a reason
# that has nothing to do with the mutation. It did exactly that on the first run of
# this control. Pinning ROOT makes the mutation the copy's ONLY behavioural
# difference from the subject; every edit is asserted to have landed before the row
# is believed (decision 0047, leg 3).
mutate_copy() {   # $1 out-path · $2… sed expressions
  local out="$1"; shift
  local args=() e
  for e in "$@"; do args=("${args[@]}" -e "$e"); done
  sed -e "s|^ROOT=.*\$|ROOT='$ROOT'|" "${args[@]}" "$SUBJECT" > "$out"
  grep -q "^ROOT='$ROOT'\$" "$out"
}

# Z1 — the SILENT FALLBACK, which is the one failure mode the owning leaf named in
# advance. With the refusal replaced by a default, the absent-key fixture must stop
# refusing and start reporting a toolchain. If it still refuses, the refusal is not
# what decides and rows B/C/D/E prove nothing.
Z1S="$WORK/z1-subject.sh"
if ! mutate_copy "$Z1S" 's@^resolve_pin || report_and_exit 2$@resolve_pin || PIN=stable@' \
   || ! grep -q '^resolve_pin || PIN=stable$' "$Z1S"; then
  bad Z1 "the subject mutation did not land — the row would be vacuous"
else
  out="$(ANVIL_HYGIENE_CI_YML="$WORK/B1.yml" bash "$Z1S" --print-toolchain 2>/dev/null)"; rc=$?
  if [ "$rc" -eq 0 ] && [ "$out" = "stable" ]; then
    ok Z1 "with a silent fallback installed, the absent-key fixture reports 'stable' instead of refusing — the refusal is what decides"
  else
    bad Z1 "the fallback did not change the verdict (exit $rc, '$out') — something other than the refusal is deciding"
  fi
fi

# Z2 — the NAMED MESSAGE. With the toolchain guards removed, the same uninstalled
# pin reaches cargo, and rustup's own error arrives as exit 1 — a hygiene DEFECT —
# rather than as exit 2. That is the three-outcome design doing work, and it proves
# the actionable message is the subject's own and not rustup's.
#
# BOTH guards are removed, because the refusal turned out to be LAYERED: deleting
# only the "is the toolchain installed" test left the "are clippy and rustfmt
# installed" test to refuse the same fixture, for a different and equally correct
# reason. A one-guard mutation would have reported exit 2 and looked like a failed
# probe. Two mutations, and the count is asserted.
Z2S="$WORK/z2-subject.sh"
if ! mutate_copy "$Z2S" 's@^if ! rustup toolchain list .*$@if false; then@' \
                        's@^if \[ -n "\$missing" \]; then$@if false; then@' \
   || [ "$(grep -c '^if false; then$' "$Z2S")" -ne 2 ]; then
  bad Z2 "the subject mutations did not both land — the row would be vacuous"
else
  ANVIL_HYGIENE_CI_YML="$WORK/G1.yml" bash "$Z2S" > "$WORK/Z2.out" 2>&1; rc=$?
  if [ "$rc" -eq 1 ] && ! grep -q 'rustup toolchain install 99\.99\.99' "$WORK/Z2.out"; then
    ok Z2 "without the guards the same pin reaches cargo and reads as exit 1, a DEFECT — so the named exit-2 message is the subject's own"
  else
    bad Z2 "expected exit 1 and no named install line, observed exit $rc"
    sed 's/^/          /' "$WORK/Z2.out" | head -8
  fi
fi

echo
echo "control_hygiene: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
[ "$fail" -eq 0 ] || exit 1
