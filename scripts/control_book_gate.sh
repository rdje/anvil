#!/usr/bin/env bash
# control_book_gate.sh — does `scripts/book_gate.sh` resolve CI's mdBook version,
# REFUSE every mdBook that is not it, and stay silent on the real file?
# (CI-GATE-HEALTH.23)
#
# THE ONE FAILURE MODE THE OWNING LEAF RULED ON IN ADVANCE is a SKIP: a gate that
# cannot find CI's mdBook and quietly reports success would print a GREEN for the
# two CI steps that were DARK for nine weeks — `0108` §(b)'s silent fallback in
# different clothes, re-creating locally the exact blindness this tree exists to
# remove. So most rows below are about the REFUSAL, and row `Z1` installs the skip
# into a copy of the subject to prove the refusal is what decides.
#
#     exit 0  the version/binary resolved / both steps passed
#     exit 1  a step RAN and FAILED — a defect in the book
#     exit 2  the gate COULD NOT RUN — and never either of the other two
#
# RUNG R1 THROUGHOUT (decision `0047`): every resolution row is a CONSTRUCTED
# workflow fixture fed through `ANVIL_HYGIENE_CI_YML`, and every binary row is a
# CONSTRUCTED fake `mdbook` fed through `ANVIL_BOOK_GATE_MDBOOK` or through a
# prepended `PATH`. There is no substitution to mis-type and `exit 9` cannot
# occur. No tracked file is mutated; the two §9 rows mutate a COPY of the subject,
# assert every edit landed, and require the copy to still parse under `bash -n`
# before its verdict is believed (`.21`'s `Z2` lesson).
#
# EVERY NEEDLE IS MATCHED AGAINST STDERR, NEVER AGAINST THE WHOLE OUTPUT —
# decision [`0112`](../docs/decisions/0112-a-needle-is-matched-against-the-breach-corpus-not-the-whole-output.md).
# The subject writes progress with `note()` to stdout and every refusal with
# `warn()` to stderr, so a needle matched against stderr is satisfiable ONLY by a
# breach. Row `P0` asserts that precondition directly on a compliant run, because
# the narrowing silently stops protecting anything the moment the subject starts
# writing compliant output to stderr.
#
# WHAT THE SEAMS DO NOT COVER, said plainly. `ANVIL_HYGIENE_CI_YML` replaces the
# FILE and `ANVIL_BOOK_GATE_MDBOOK` replaces the BINARY, so the fixture rows
# exercise resolution and exit-code discrimination and not the book steps
# themselves. Three rows close part of that: `A1` runs the real, unseamed path;
# `A2` proves a byte-copy of the real file resolves identically, so the seam is
# faithful; and `J4` runs the live gate end to end on the real pin.
#
# Owned by CI-GATE-HEALTH.23.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

SUBJECT="scripts/book_gate.sh"
REAL_CI=".github/workflows/ci.yml"
WORK="${CONTROL_BOOK_GATE_DIR:-.cache/scratch/control-book-gate}"
rm -rf "$WORK"; mkdir -p "$WORK"

pass=0 fail=0

ok()  { printf '  %-4s PASS  %s\n' "$1" "$2"; pass=$((pass + 1)); }
bad() { printf '  %-4s FAIL  %s\n' "$1" "$2"; fail=$((fail + 1)); }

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

# A fake mdBook whose only job is to report a version. $1 path · $2 --version line.
fake_mdbook() {
  local path="$1" line="$2"
  mkdir -p "$(dirname "$path")"
  {
    printf '#!/usr/bin/env bash\n'
    printf 'case "${1:-}" in --version) printf %%s\\\\n %s ;; *) exit 0 ;; esac\n' "'$line'"
  } > "$path"
  chmod +x "$path"
}

# $1 id · $2 want-exit · $3 want-stdout ('' = do not check) · $4 note · stdin = fixture
row() {
  local id="$1" want="$2" wantout="$3" note="$4" f="$WORK/$1.yml"
  cat > "$f"
  local out
  out="$(ANVIL_HYGIENE_CI_YML="$f" bash "$SUBJECT" --print-version 2>"$WORK/$id.err")"
  local rc=$?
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

# $1 id · $2 want-exit · $3 needle-in-STDERR ('' = none) · $4 note · $5… command
rowcmd() {
  local id="$1" want="$2" needle="$3" note="$4"; shift 4
  "$@" > "$WORK/$id.out" 2>"$WORK/$id.err"
  local rc=$?
  if [ "$rc" != "$want" ]; then
    bad "$id" "expected exit $want, observed $rc — $note"
    sed 's/^/          /' "$WORK/$id.err" | head -8
    return
  fi
  if [ -n "$needle" ] && ! grep -qF -- "$needle" "$WORK/$id.err"; then
    bad "$id" "exit $rc as expected, but stderr does not carry '$needle' — $note"
    sed 's/^/          /' "$WORK/$id.err" | head -8
    return
  fi
  ok "$id" "exit $rc  $note"
}

echo "control_book_gate: subject = $SUBJECT"
echo "  exit 0 = resolved / both steps green · exit 1 = a step failed · exit 2 = could not run"
echo

# ── THE FLOORS RUN FIRST ──────────────────────────────────────────────────────
# Every row below compares against a value extracted from the real workflow. If
# that extraction returns nothing, the comparisons are vacuous and say nothing —
# the exact failure `sweep_controls.py` exists to catch.
EXPECTED_VER="$(sed -nE "s/^[[:space:]]+CI_MDBOOK_VERSION:[[:space:]]*'?([A-Za-z0-9][A-Za-z0-9._+-]*)'?.*$/\1/p" "$REAL_CI" | head -1)"
if [ -z "$EXPECTED_VER" ]; then
  bad F0 "no CI_MDBOOK_VERSION could be extracted from $REAL_CI by an independent reader — every row below would be vacuous"
  echo
  echo "control_book_gate: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
  exit 1
fi
ok F0 "an independent sed reader finds CI_MDBOOK_VERSION = $EXPECTED_VER in $REAL_CI"

# ONE AUTHORITY, ASSERTED RATHER THAN CLAIMED. Before `.23` this version was
# written TWICE as a literal inside the install step's download URL — the release
# tag and the asset name — with nothing reconciling them, so a half-edited URL
# would fetch a different mdBook than the tag named.
n="$(grep -c -- "$EXPECTED_VER" "$REAL_CI")"
if [ "$n" -eq 1 ]; then
  ok F1 "the version literal appears EXACTLY ONCE in $REAL_CI — the declaration, and nothing else"
else
  bad F1 "the version literal appears $n times in $REAL_CI; it must appear once. A second copy (a hardcoded download URL, a comment quoting the number) is a shadow nothing reconciles"
  grep -n -- "$EXPECTED_VER" "$REAL_CI" | sed 's/^/          /'
fi

n="$(grep -c -- "$EXPECTED_VER" "$SUBJECT")"
if [ "$n" -eq 0 ]; then
  ok F2 "the subject holds NO copy of the mdBook version — it reads one ($n occurrence(s))"
else
  bad F2 "the subject holds $n copy(ies) of the mdBook version; a bump would strand them"
  grep -n -- "$EXPECTED_VER" "$SUBJECT" | sed 's/^/          /'
fi

# The subject reads TWO numbers out of ci.yml and must hold neither. F2 caught
# three copies of the first on this control's very first run — two illustrative
# examples and one dated measurement — which is why the second is asserted too
# rather than assumed. The Rust pin's authority is CI-GATE-HEALTH.21's to bump.
EXPECTED_PIN="$(sed -nE "s/^[[:space:]]+CI_RUST_TOOLCHAIN:[[:space:]]*'?([A-Za-z0-9][A-Za-z0-9._+-]*)'?.*$/\1/p" "$REAL_CI" | head -1)"
if [ -z "$EXPECTED_PIN" ]; then
  bad F3 "no CI_RUST_TOOLCHAIN could be extracted from $REAL_CI — the row would be vacuous"
else
  n="$(grep -c -- "$EXPECTED_PIN" "$SUBJECT")"
  if [ "$n" -eq 0 ]; then
    ok F3 "the subject holds NO copy of the Rust pin $EXPECTED_PIN either — it asks scripts/hygiene.sh"
  else
    bad F3 "the subject holds $n copy(ies) of the Rust pin $EXPECTED_PIN; .21's bump would strand them"
    grep -n -- "$EXPECTED_PIN" "$SUBJECT" | sed 's/^/          /'
  fi
fi

# ── P0: the precondition that makes every needle below load-bearing (0112) ────
bash "$SUBJECT" --print-mdbook > "$WORK/P0.out" 2>"$WORK/P0.err"; rc=$?
if [ "$rc" -eq 0 ] && [ ! -s "$WORK/P0.err" ]; then
  ok P0 "a COMPLIANT run writes 0 bytes to stderr, so every needle below is satisfiable only by a breach"
else
  bad P0 "a compliant run exited $rc and wrote $(wc -c <"$WORK/P0.err") bytes to stderr — narrowing the needle corpus to stderr protects nothing while that is true"
  sed 's/^/          /' "$WORK/P0.err" | head -6
fi

# ── THE REAL FILE: the subject must stay SILENT on it ─────────────────────────
out="$(bash "$SUBJECT" --print-version 2>"$WORK/A1.err")"; rc=$?
if [ "$rc" -eq 0 ] && [ "$out" = "$EXPECTED_VER" ] && [ ! -s "$WORK/A1.err" ]; then
  ok A1 "exit 0  the real $REAL_CI resolves to $out, with nothing on stderr"
else
  bad A1 "the real file gave exit $rc, stdout '$out' (wanted '$EXPECTED_VER'), stderr $(wc -c <"$WORK/A1.err") bytes"
  sed 's/^/          /' "$WORK/A1.err" | head -6
fi

cp "$REAL_CI" "$WORK/A2.yml"
out="$(ANVIL_HYGIENE_CI_YML="$WORK/A2.yml" bash "$SUBJECT" --print-version 2>/dev/null)"; rc=$?
if [ "$rc" -eq 0 ] && [ "$out" = "$EXPECTED_VER" ]; then
  ok A2 "exit 0  a byte-copy of the real file through the seam resolves identically — the seam is faithful"
else
  bad A2 "the seam disagrees with the real path: exit $rc, '$out' vs '$EXPECTED_VER'"
fi

# ── THE KEY IS ABSENT, IN EVERY WAY IT CAN BE ────────────────────────────────
row B1 2 '' 'no CI_MDBOOK_VERSION key at all' <<< "$(fixture '  RUSTFLAGS: -D warnings')"
row B2 2 '' 'a RENAMED key is not fuzzy-matched' <<< "$(fixture "  CI_MDBOOK_VERSION_X: '0.4.40'")"
row B3 2 '' 'a COMMENTED-OUT version is not a declaration' <<< "$(fixture "  # CI_MDBOOK_VERSION: '0.4.40'
  RUSTFLAGS: -D warnings")"
row B4 2 '' "CI_RUST_TOOLCHAIN is NOT fallen back to — that would run mdBook at a Rust version number" <<< "$(fixture "  CI_RUST_TOOLCHAIN: '1.98.0'")"

# ── THE KEY IS THERE AND THE VALUE IS NOT A VERSION ──────────────────────────
row C1 2 '' 'an empty value is not a release version' <<< "$(fixture '  CI_MDBOOK_VERSION:')"
row C2 2 '' 'a ${{ }} expression cannot be resolved outside a runner' <<< "$(fixture "  CI_MDBOOK_VERSION: \${{ matrix.mdbook }}")"
row C3 2 '' 'an embedded space is refused rather than interpolated into a URL' <<< "$(fixture "  CI_MDBOOK_VERSION: '0.4.40 --offline'")"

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
row D2 2 '' 'a version that lives only in a JOB env is a MISSING version here, loudly' <<< "name: CI
jobs:
  hygiene:
    runs-on: ubuntu-latest
    env:
      CI_MDBOOK_VERSION: '0.4.40'
    steps:
      - run: cargo test"

# ── THE FILE ITSELF ──────────────────────────────────────────────────────────
# E1 replays the REAL 2026-06-21 defect that kept a workflow from being scheduled
# at all for nine weeks (CI-GATE-HEALTH.2).
row E1 2 '' 'the real 2026-06-21 unparseable-workflow line is reported as unparseable, not as a missing key' <<< "name: CI
env:
  CI_MDBOOK_VERSION: '0.4.40'
jobs:
  hygiene:
    steps:
      - run: echo \"tree clean: no — investigate\""
rowcmd E2 2 '' 'a workflow file that does not exist' \
    env ANVIL_HYGIENE_CI_YML="$WORK/does-not-exist.yml" bash "$SUBJECT" --print-version
: > "$WORK/E3.yml"
rowcmd E3 2 '' 'an EMPTY workflow file parses into zero documents and must not read as a version' \
    env ANVIL_HYGIENE_CI_YML="$WORK/E3.yml" bash "$SUBJECT" --print-version

# ── LEGITIMATE FORMS MUST NOT BE REFUSED (the cry-wolf half) ─────────────────
row G1 0 '0.4.40' 'an UNQUOTED version resolves' <<< "$(fixture '  CI_MDBOOK_VERSION: 0.4.40')"
row G2 0 '0.4.40' 'a DOUBLE-quoted version resolves' <<< "$(fixture '  CI_MDBOOK_VERSION: "0.4.40"')"
row G3 0 '0.4.40' 'a trailing YAML comment does not become part of the value' <<< "$(fixture "  CI_MDBOOK_VERSION: '0.4.40'  # pinned by CI-GATE-HEALTH.23")"

# ── THE BINARY: a version that is not CI's is never run under this gate's name ─
fake_mdbook "$WORK/bin-match/mdbook"    "mdbook v$EXPECTED_VER"
fake_mdbook "$WORK/bin-mismatch/mdbook" "mdbook v0.0.1"
fake_mdbook "$WORK/bin-silent/mdbook"   "some tool with no version at all"
fake_mdbook "$WORK/bin-777/mdbook"      "mdbook v7.7.7"
fake_mdbook "$WORK/bin-888/mdbook"      "mdbook v8.8.8"
: > "$WORK/not-executable"

rowcmd H1 0 '' 'a seam binary AT the pinned version is accepted' \
    env ANVIL_BOOK_GATE_MDBOOK="$WORK/bin-match/mdbook" bash "$SUBJECT" --print-mdbook
rowcmd H2 2 "reports 0.0.1, CI runs $EXPECTED_VER" 'a seam binary at a DIFFERENT version is refused, and the message names BOTH versions' \
    env ANVIL_BOOK_GATE_MDBOOK="$WORK/bin-mismatch/mdbook" bash "$SUBJECT" --print-mdbook
rowcmd H3 2 'no version token' 'a binary whose --version yields no version token is exit 2, never "assume it matches"' \
    env ANVIL_BOOK_GATE_MDBOOK="$WORK/bin-silent/mdbook" bash "$SUBJECT" --print-mdbook
rowcmd H4 2 'points at no executable' 'a seam pointing at a non-executable file' \
    env ANVIL_BOOK_GATE_MDBOOK="$WORK/not-executable" bash "$SUBJECT" --print-mdbook
rowcmd H5 2 'points at no executable' 'a seam pointing at a path that does not exist' \
    env ANVIL_BOOK_GATE_MDBOOK="$WORK/nope/mdbook" bash "$SUBJECT" --print-mdbook

# H6 — THE RULED QUESTION. No mdBook anywhere: no cache for this version, and a
# PATH with none on it. It must be `exit 2` with the repair line, NEVER a skip and
# NEVER a green. The scrubbed PATH is checked for a usable ruby first, because a
# row that refuses for a missing PARSER would look identical and prove nothing.
SCRUBBED='/usr/bin:/bin:/usr/sbin:/sbin'
fixture "  CI_MDBOOK_VERSION: '7.7.7'" > "$WORK/H6.yml"
if ! PATH="$SCRUBBED" command -v ruby >/dev/null 2>&1; then
  bad H6 "no ruby under the scrubbed PATH '$SCRUBBED' — the row would refuse for a missing parser and prove nothing"
elif PATH="$SCRUBBED" command -v mdbook >/dev/null 2>&1; then
  bad H6 "an mdbook is reachable under the scrubbed PATH '$SCRUBBED' — the row cannot construct 'nothing found'"
else
  rowcmd H6 2 'cargo install mdbook --version 7.7.7' \
      'NOTHING found: an absent mdBook is exit 2 with the repair line — NOT a skip, NOT a green' \
      env PATH="$SCRUBBED" ANVIL_HYGIENE_CI_YML="$WORK/H6.yml" bash "$SUBJECT" --print-mdbook
fi

# H7 — a MATCHING mdBook on PATH is used when the cache has nothing.
rowcmd H7 0 '' 'a matching mdBook on PATH is used when the on-volume cache has nothing for that version' \
    env PATH="$WORK/bin-777:$PATH" ANVIL_HYGIENE_CI_YML="$WORK/H6.yml" bash "$SUBJECT" --print-mdbook
if grep -qx "$WORK/bin-777/mdbook" "$WORK/H7.out" 2>/dev/null; then
  ok H7b "…and it is the PATH binary that was chosen, named in full"
else
  bad H7b "H7 exited 0 but printed '$(cat "$WORK/H7.out" 2>/dev/null)' rather than the PATH binary"
fi

# H8 — a MISMATCHED mdBook on PATH is refused, not silently run.
fixture "  CI_MDBOOK_VERSION: '8.8.8'" > "$WORK/H8.yml"
rowcmd H8 2 'reports 7.7.7, CI runs 8.8.8' 'a MISMATCHED mdBook on PATH is refused, naming both versions' \
    env PATH="$WORK/bin-777:$PATH" ANVIL_HYGIENE_CI_YML="$WORK/H8.yml" bash "$SUBJECT" --print-mdbook

# H9 — the on-volume cache is preferred over PATH, so a stale PATH install cannot
# shadow the version an author deliberately placed for this gate.
CACHE9=".cache/mdbook/8.8.8/bin/mdbook"
fake_mdbook "$CACHE9" "mdbook v8.8.8"
rowcmd H9 0 '' 'the on-volume cache is searched BEFORE PATH' \
    env PATH="$WORK/bin-777:$PATH" ANVIL_HYGIENE_CI_YML="$WORK/H8.yml" bash "$SUBJECT" --print-mdbook
if grep -qx "$CACHE9" "$WORK/H9.out" 2>/dev/null; then
  ok H9b "…and the cache binary is the one chosen, over a mismatched PATH install"
else
  bad H9b "H9 exited 0 but printed '$(cat "$WORK/H9.out" 2>/dev/null)' rather than $CACHE9"
fi
rm -rf ".cache/mdbook/8.8.8"

# ── THE RUN PATH ─────────────────────────────────────────────────────────────
rowcmd J1 2 'unknown argument' 'a nonsense argument is refused rather than guessed at' \
    bash "$SUBJECT" --no-such-flag

# J2/J3 — `mdbook test` needs CI's RUSTDOC, so the Rust pin is a prerequisite of
# this gate too. Both fixtures resolve the mdBook fine and fail on the toolchain,
# which is what makes them about the second dependency and not the first.
fixture "  CI_MDBOOK_VERSION: '$EXPECTED_VER'
  CI_RUST_TOOLCHAIN: '99.99.99'" > "$WORK/J2.yml"
rowcmd J2 2 'rustup toolchain install 99.99.99' \
    'an uninstalled Rust toolchain refuses BY NAME — mdbook test would otherwise use the default rustdoc' \
    env ANVIL_HYGIENE_CI_YML="$WORK/J2.yml" bash "$SUBJECT"

fixture "  CI_MDBOOK_VERSION: '$EXPECTED_VER'" > "$WORK/J3.yml"
rowcmd J3 2 "declares no top-level env key 'CI_RUST_TOOLCHAIN'" \
    "an unresolvable Rust pin surfaces the PIN READER'S OWN diagnosis — a reason swallowed one layer down is a reason nobody acts on" \
    env ANVIL_HYGIENE_CI_YML="$WORK/J3.yml" bash "$SUBJECT"

rowcmd J4 0 '' 'the LIVE gate on the real pin: mdbook build + mdbook test green on the versions CI runs' \
    bash "$SUBJECT"

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — install the failure the acceptance forbids, and re-run:"

# Both §9 rows run a MUTATED COPY of the subject, RE-ROOTED as part of being made
# (`.22`'s lesson: the subject derives its repo root from its own location, so a
# copy elsewhere resolves every repo-relative path against the wrong root and
# fails for a reason unrelated to the mutation). Every copy must still PARSE under
# `bash -n` before its verdict is believed (`.21`'s lesson: a substitution can
# LAND and still produce a file bash cannot run, whose exit code means nothing).
mutate_copy() {   # $1 out-path · $2… sed expressions
  local out="$1"; shift
  local args=() e
  for e in "$@"; do args=("${args[@]}" -e "$e"); done
  sed -e "s|^ROOT=.*\$|ROOT='$ROOT'|" "${args[@]}" "$SUBJECT" > "$out"
  grep -q "^ROOT='$ROOT'\$" "$out" && bash -n "$out" 2>/dev/null
}

# Z1 — THE SKIP, which is the outcome this leaf was registered to rule on. With
# the refusal replaced by a success, the "nothing found" fixture must stop
# refusing and start reporting a green. If it still refuses, the refusal is not
# what decides and rows H2/H3/H6/H8 prove nothing.
Z1S="$WORK/z1-subject.sh"
if ! mutate_copy "$Z1S" 's@^  install_hint$@  install_hint; report_and_exit 0@' \
   || ! grep -q '^  install_hint; report_and_exit 0$' "$Z1S"; then
  bad Z1 "the subject mutation did not land, or the copy does not parse — the row would be vacuous"
else
  PATH="$SCRUBBED" ANVIL_HYGIENE_CI_YML="$WORK/H6.yml" bash "$Z1S" --print-mdbook > "$WORK/Z1.out" 2>&1; rc=$?
  if [ "$rc" -eq 0 ]; then
    ok Z1 "with a SKIP installed, the nothing-found fixture reports success instead of refusing — the refusal is what decides"
  else
    bad Z1 "the skip did not change the verdict (exit $rc) — something other than the refusal is deciding"
    sed 's/^/          /' "$WORK/Z1.out" | head -8
  fi
fi

# Z2 — THE VERSION COMPARISON. With it removed, the mismatched seam must be
# ACCEPTED, which proves H2/H8 turn on the comparison and not merely on the binary
# existing. This is the divergence class itself: a gate that ran whatever mdBook it
# found would report "ran the gate CI runs" while running something else.
Z2S="$WORK/z2-subject.sh"
if ! mutate_copy "$Z2S" 's@^  if \[ "\$got" != "\$VER" \]; then$@  if false; then@' \
   || ! grep -q '^  if false; then$' "$Z2S"; then
  bad Z2 "the subject mutation did not land, or the copy does not parse — the row would be vacuous"
else
  out="$(ANVIL_BOOK_GATE_MDBOOK="$WORK/bin-mismatch/mdbook" bash "$Z2S" --print-mdbook 2>/dev/null)"; rc=$?
  if [ "$rc" -eq 0 ] && [ "$out" = "$WORK/bin-mismatch/mdbook" ]; then
    ok Z2 "without the version comparison a 0.0.1 mdBook is accepted as CI's — so the comparison is what H2/H8 turn on"
  else
    bad Z2 "removing the comparison did not accept the mismatched binary (exit $rc, '$out')"
  fi
fi

echo
echo "control_book_gate: ${pass} passed, ${fail} failed  (artifacts: $WORK)"
[ "$fail" -eq 0 ] || exit 1
