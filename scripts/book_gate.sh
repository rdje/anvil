#!/usr/bin/env bash
#
# scripts/book_gate.sh — run CI's TWO mdBook steps locally, on the mdBook CI runs.
#
# ── THE DIVERGENCE THIS CLOSES ────────────────────────────────────────────────
#
# `CI-GATE-HEALTH.22` bound the local LINT gate to CI's Rust toolchain, and
# recorded what it did not cover: *"The mdBook steps are NOT covered at all: they
# need `mdbook` on PATH, which this gate does not require."* That left steps 10
# and 11 of `ci.yml` as the only CI steps with NO local mirror — and they are the
# two that were DARK for nine weeks, whose repair (`.3`) went unconfirmed FOUR
# times before `.20` finally read a run that reached them.
#
# `ci.yml` installs a PINNED mdBook; this workstation had v0.5.2. `.20` measured
# the divergence HARMLESS TODAY — both versions build and test this book — so this
# is a CLASS, not a fire, and saying so is part of the instrument. What it removes
# is the state where nobody could tell.
#
# ── ONE AUTHORITY FOR THE VERSION ─────────────────────────────────────────────
#
# `ci.yml`'s `CI_MDBOOK_VERSION` is the only place the version is written, and
# `.23` made it a KEY rather than two literals buried in a download URL. This
# script READS it through `scripts/workflow_env.sh` — the same reader
# `scripts/hygiene.sh` uses for `CI_RUST_TOOLCHAIN` — and holds no copy of it
# (`feedback_full_factorization` — one mechanism, never two). A copy here would be
# decision `0033`'s shadow: derivable, growth-coupled, silent when it fell behind.
#
# ── WHY A SIBLING AND NOT `--with-book` ON `hygiene.sh` ───────────────────────
#
# The two gates cover two different TOOL DEPENDENCIES, and one exit code cannot
# report on both. Folded into `hygiene.sh`, a missing `mdbook` would make the whole
# gate exit `2` — could-not-run — and SUPPRESS a `fmt`/`clippy` verdict that was
# perfectly obtainable. That is the exit-code conflation `TOOLBOX.md` §6 records
# the cost of and `0108` §(b) refuses, arriving through composition instead of
# through a fallback. Two dependencies, two verdicts, two scripts.
#
# ── THREE OUTCOMES, NEVER TWO ─────────────────────────────────────────────────
#
#   exit 0  both mdBook steps RAN and PASSED, on CI's mdBook
#   exit 1  a step RAN and FAILED — a real defect in the book
#   exit 2  the gate COULD NOT RUN — no version key, an unreadable one, no mdBook
#           at that exact version, no rustup, or CI's Rust toolchain not installed
#
# AN ABSENT `mdbook` IS `exit 2` AND NOT A SKIP, and that was the open question
# this script was registered with. A skip prints a GREEN for two steps that never
# ran, which is `0108` §(b)'s silent fallback wearing different clothes — and it
# would re-create, locally and on purpose, exactly the darkness over steps 10 and
# 11 that this whole tree exists to remove. The cost of refusing is bounded and
# was weighed: this gate is opt-in at `COMMIT.md` step 11, so a refusal reaches an
# author only at the moment they were about to hand those two steps to CI, which
# is precisely the moment the answer matters. `exit 2` does not say *do not push*;
# it says *this gate did not run*, which is true and is actionable.
#
# A WRONG-VERSION `mdbook` IS ALSO `exit 2`, never silently used. The version
# divergence IS the subject here, so *"found an mdbook and ran it"* must not be
# reportable as *"ran the gate CI runs"*.
#
# ── USAGE ─────────────────────────────────────────────────────────────────────
#   scripts/book_gate.sh                  mdbook build + mdbook test, on CI's mdBook
#   scripts/book_gate.sh --print-version  resolve CI_MDBOOK_VERSION, print it, run nothing
#   scripts/book_gate.sh --print-mdbook   print the resolved mdBook binary, run nothing
#   scripts/book_gate.sh --help
#
# The two `--print-*` modes print a BARE value and nothing else, so a caller can
# capture it; every other mode ends with the `book_gate: EXIT <n>` verdict line,
# on stdout, as CONTENT — a pipeline reports its last stage's status, so the
# verdict has to survive being piped.
#
# ── WHERE THE PINNED mdBook IS LOOKED FOR, AND WHY THE REPAIR LINE IS `cargo` ─
#
#   1. $ANVIL_BOOK_GATE_MDBOOK          the control's seam — version-checked like
#                                       any other candidate, never trusted
#   2. .cache/mdbook/<version>/bin/mdbook   the canonical on-volume cache, which is
#                                       exactly where the printed repair line puts it
#   3. `mdbook` on PATH                 used ONLY if it already reports <version>
#
# NO LINE OF THIS FILE MAY BE READABLE AS THE PINNED VERSION, which is why the
# illustrative versions above and below are deliberately not it: a copy here would
# be stranded by the next bump, in the one file whose whole point is not to hold
# one. `control_book_gate.sh` counts them, and must find zero.
#
# `.cache/` is gitignored and on the repository volume, so nothing is vendored and
# no binary is tracked — both forbidden by this leaf's own acceptance.
#
# THE REPAIR LINE IS `cargo install`, NOT A RELEASE TARBALL, AND THAT IS MEASURED
# RATHER THAN PREFERRED. A per-platform tarball table would print a DEAD URL on
# this very workstation: at the pinned release upstream publishes an x86_64 Darwin
# asset and NO aarch64 Darwin one, and this host is Darwin/arm64 — the two HTTP
# codes are in `docs/toolbox/book-gate.md`, which is where a dated measurement
# belongs and where it does not sit inside the file forbidden to name a version.
# A table that goes stale per host AND per release is a worse answer than one
# command that is version-exact and correct everywhere. The tarball stays named as
# the faster path for whoever has a triple upstream publishes.
#
# ── WHY `mdbook test` RUNS UNDER CI's RUST TOOLCHAIN ──────────────────────────
#
# `mdbook test` hands every untagged and `rust`-tagged fence to `rustdoc`, so its
# verdict is a function of the RUSTDOC on PATH as well as of the mdBook — which is
# the second half of the same divergence. `.20` ran it under `rustup run` at CI's
# own pin for exactly this reason. The toolchain is not re-read here: it comes from
# `scripts/hygiene.sh --print-toolchain`, so `ci.yml` keeps a single authority for
# that number too, and `.21`'s bump reaches this gate with no second edit.
#
# Owned by CI-GATE-HEALTH.23.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || { echo "book_gate: cannot enter repo root $ROOT" >&2; exit 2; }

# shellcheck source=scripts/workflow_env.sh
. "$ROOT/scripts/workflow_env.sh"

VER_KEY='CI_MDBOOK_VERSION'
VER_FILE="${ANVIL_HYGIENE_CI_YML:-.github/workflows/ci.yml}"
BOOK_DIR='book'

mode='run'

while [ $# -gt 0 ]; do
  case "$1" in
    --print-version) mode='print-version'; shift ;;
    --print-mdbook)  mode='print-mdbook'; shift ;;
    -h|--help)       sed -n '/^# ── USAGE/,/^#$/p' "$0" | sed 's/^#\{1\} \{0,1\}//' >&2; exit 2 ;;
    *)               echo "book_gate: unknown argument: $1" >&2; exit 2 ;;
  esac
done

note() { printf 'book_gate: %s\n' "$1"; }
warn() { printf 'book_gate: %s\n' "$1" >&2; }
report_and_exit() { printf 'book_gate: EXIT %s\n' "$1"; exit "$1"; }

install_hint() {
  warn "  Install the pinned one on-volume, then re-run:"
  warn "      cargo install mdbook --version $VER --root .cache/mdbook/$VER"
  warn "  (that path is where this gate looks second, and .cache/ is gitignored, so"
  warn "   nothing is vendored and no binary is tracked). A release tarball from"
  warn "   https://github.com/rust-lang/mdBook/releases/tag/v$VER is faster where"
  warn "   upstream publishes one for your platform — it does not publish one for"
  warn "   every platform, which is why the line above is the one printed."
}

# ── resolve the version ───────────────────────────────────────────────────────
#
# The READ is scripts/workflow_env.sh's. The DIAGNOSIS is this script's, because
# what a missing CI_MDBOOK_VERSION means and how it is repaired is a fact about
# the book gate and not about YAML.
resolve_version() {
  local out
  out="$(workflow_env_read "$VER_FILE" "$VER_KEY")"

  case "$out" in
    "OK "*)
      VER="${out#OK }"
      return 0 ;;
    "ERR no-file")
      warn "no workflow file at $VER_FILE"
      warn "  This gate takes its mdBook version from CI's own declaration, so with that"
      warn "  file absent there is no version to run. Restore it, or point the reader at"
      warn "  the workflow that carries $VER_KEY with ANVIL_HYGIENE_CI_YML=<file>."
      return 2 ;;
    "ERR no-parser")
      warn "no YAML parser: ruby with psych is not usable on this PATH."
      warn "  ruby ships psych in its standard library on macOS and on ubuntu-latest;"
      warn "  python3 in this repository has no pyyaml, which is why ruby is the parser"
      warn "  here, in scripts/hygiene.sh and in scripts/check_workflow_parse.sh."
      return 2 ;;
    "ERR no-key"*)
      warn "$VER_FILE declares no top-level env key '$VER_KEY'."
      warn "  Keys it does declare: ${out#ERR no-key }"
      warn "  That key IS the mdBook this gate runs (CI-GATE-HEALTH.23). Before it existed"
      warn "  the version lived twice inside the install step's download URL; if it has"
      warn "  gone back there, this reader must move with it — the number has exactly one"
      warn "  authority and is never copied into this script."
      return 2 ;;
    "ERR no-env"|"ERR env-not-a-mapping")
      warn "$VER_FILE has no top-level 'env:' mapping to read '$VER_KEY' from."
      warn "  Only the first document's top-level env: is read, deliberately: a version"
      warn "  moved into a job or a matrix is a MISSING version here, loudly, rather than"
      warn "  a silently different one."
      return 2 ;;
    "ERR empty-value")
      warn "$VER_FILE declares '$VER_KEY' with an empty value."
      warn "  An empty version is not a release. CI's own download URL would be built from"
      warn "  it and 404 — repair the workflow rather than this script."
      return 2 ;;
    "ERR bad-shape "*)
      warn "$VER_FILE's '$VER_KEY' is not a release version: ${out#ERR bad-shape }"
      warn "  It is interpolated into a download URL and into 'cargo install --version',"
      warn "  so it must be a bare token such as 0.4.37. A \${{ … }} expression or an"
      warn "  embedded space cannot be resolved outside a runner."
      return 2 ;;
    "ERR unparseable"*)
      warn "$VER_FILE does not parse as YAML: ${out#ERR unparseable }"
      warn "  Run scripts/check_workflow_parse.sh — a workflow that does not parse cannot"
      warn "  be scheduled by GitHub at all (CI-GATE-HEALTH.2)."
      return 2 ;;
    *)
      warn "could not read '$VER_KEY' from $VER_FILE: ${out:-<no output>}"
      return 2 ;;
  esac
}

VER=''
resolve_version || report_and_exit 2

if [ "$mode" = 'print-version' ]; then
  printf '%s\n' "$VER"
  exit 0
fi

# ── resolve an mdBook AT THAT VERSION ─────────────────────────────────────────
#
# The version is EXTRACTED from `--version` output rather than string-compared
# against a whole line: `mdbook v0.4.37` is the shape today, and a candidate whose
# output yields no version token at all is `exit 2` — "could not determine" — and
# never "assume it matches".
mdbook_version_of() {
  local bin="$1" out
  out="$("$bin" --version 2>/dev/null)" || return 1
  printf '%s' "$out" | sed -nE 's/.*[[:space:]]v?([0-9][0-9A-Za-z.+-]*).*/\1/p' | head -1
}

MDBOOK=''
MDBOOK_SOURCE=''
declare -a REJECTED=()

consider() {   # $1 path · $2 human source
  local bin="$1" src="$2" got
  [ -n "$bin" ] || return 1
  [ -x "$bin" ] || { command -v "$bin" >/dev/null 2>&1 || return 1; }
  got="$(mdbook_version_of "$bin")"
  if [ -z "$got" ]; then
    REJECTED+=("$src ($bin): --version yielded no version token")
    return 1
  fi
  if [ "$got" != "$VER" ]; then
    REJECTED+=("$src ($bin): reports $got, CI runs $VER")
    return 1
  fi
  MDBOOK="$bin"; MDBOOK_SOURCE="$src"
  return 0
}

SEAM="${ANVIL_BOOK_GATE_MDBOOK:-}"
if [ -n "$SEAM" ]; then
  if [ ! -x "$SEAM" ]; then
    warn "ANVIL_BOOK_GATE_MDBOOK points at no executable: $SEAM"
    report_and_exit 2
  fi
  # The seam is version-checked like every other candidate. A seam that skipped
  # the check would be an escape hatch for running the wrong mdBook under this
  # gate's name, which is the one thing it exists to prevent.
  consider "$SEAM" 'ANVIL_BOOK_GATE_MDBOOK' || true
else
  consider ".cache/mdbook/$VER/bin/mdbook" 'the on-volume cache' || \
  consider "$(command -v mdbook 2>/dev/null || true)" 'PATH' || true
fi

if [ -z "$MDBOOK" ]; then
  warn "no mdBook at CI's pinned version $VER ($VER_FILE: $VER_KEY)."
  if [ "${#REJECTED[@]}" -gt 0 ]; then
    for r in "${REJECTED[@]}"; do warn "  rejected: $r"; done
    warn "  A different mdBook is NOT run under this gate's name: the version divergence"
    warn "  is the subject here, so 'found an mdbook and ran it' must not be reportable"
    warn "  as 'ran the gate CI runs'."
  else
    warn "  Nothing was found at .cache/mdbook/$VER/bin/mdbook or on PATH."
  fi
  install_hint
  report_and_exit 2
fi

if [ "$mode" = 'print-mdbook' ]; then
  printf '%s\n' "$MDBOOK"
  exit 0
fi

# ── `mdbook test` needs CI's RUSTDOC too, and that number has its own owner ───
TOOLCHAIN_ERR="$ROOT/.cache/scratch/book_gate_toolchain.err"
mkdir -p "$(dirname "$TOOLCHAIN_ERR")" 2>/dev/null || true
TOOLCHAIN="$(bash "$ROOT/scripts/hygiene.sh" --print-toolchain 2>"$TOOLCHAIN_ERR")"; tc_rc=$?
if [ "$tc_rc" -ne 0 ]; then
  warn "CI's Rust toolchain could not be resolved, and 'mdbook test' needs its rustdoc:"
  [ -s "$TOOLCHAIN_ERR" ] && sed 's/^/  /' "$TOOLCHAIN_ERR" >&2
  report_and_exit 2
fi
if ! command -v rustup >/dev/null 2>&1; then
  warn "no 'rustup' on PATH, so CI's rustdoc cannot be selected BY NAME."
  warn "  'mdbook test' compiles every untagged and rust-tagged fence with the rustdoc"
  warn "  it finds, so its verdict depends on the toolchain as well as on the mdBook."
  warn "  Install rustup: https://rustup.rs"
  report_and_exit 2
fi
if ! rustup toolchain list 2>/dev/null | awk '{print $1}' | grep -qE "^${TOOLCHAIN}($|-)"; then
  warn "toolchain '$TOOLCHAIN' is not installed, and 'mdbook test' needs its rustdoc."
  warn "  It is the toolchain CI runs ($VER_FILE: CI_RUST_TOOLCHAIN). Install it:"
  warn "      rustup toolchain install $TOOLCHAIN"
  report_and_exit 2
fi

# ── run ───────────────────────────────────────────────────────────────────────
note "mdBook   $VER  ($MDBOOK, via $MDBOOK_SOURCE — read from $VER_FILE: $VER_KEY)"
note "rustdoc  $TOOLCHAIN  (scripts/hygiene.sh --print-toolchain — CI runs the same one)"

failed=0
step() {
  local label="$1"; shift
  note "── $label"
  if "$@"; then
    note "   PASS  $label"
  else
    warn "   FAIL  $label"
    failed=$((failed + 1))
  fi
}

# ci.yml step 10.
step "mdbook build $BOOK_DIR" \
     "$MDBOOK" build "$BOOK_DIR"
# ci.yml step 11 — under CI's rustdoc, which is the half a bare `mdbook test`
# silently gets from the developer's default toolchain.
step "rustup run $TOOLCHAIN $(basename "$MDBOOK") test $BOOK_DIR" \
     rustup run "$TOOLCHAIN" "$MDBOOK" test "$BOOK_DIR"

if [ "$failed" -eq 0 ]; then
  note "both mdBook steps ran on $VER under rustdoc $TOOLCHAIN and passed"
  report_and_exit 0
fi
warn "$failed mdBook step(s) failed on the versions CI runs — this is a defect in the"
warn "book, not in the gate. COMMIT.md step 11 does not push until they are green."
report_and_exit 1
