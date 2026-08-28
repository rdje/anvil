#!/usr/bin/env bash
#
# scripts/hygiene.sh — run the LOCAL hygiene gate (E3) on the toolchain CI (E4)
# runs, by READING CI's own pin instead of asking anyone to remember it.
#
# ── THE DIVERGENCE THIS CLOSES ────────────────────────────────────────────────
#
# `CI-GATE-HEALTH.19` pinned `.github/workflows/ci.yml`'s `CI_RUST_TOOLCHAIN`
# after the first CI run ever to reach the clippy step went red on 9 instances of
# a lint (`clippy::chunks_exact_to_as_chunks`) that this workstation's toolchain
# does not have — a red nobody caused, on a tree that had not moved. The pin makes
# CI's verdict reproducible and gives a session a number to install; it does NOT
# make anyone use it. `cargo clippy` on a developer's default toolchain is a
# different lint set from `cargo clippy` on CI's, and a number an author must
# REMEMBER to pass is discipline, not a mechanism — `DOCTRINE_ENFORCEMENT.md` §1
# is explicit that an unchecked rule is a suggestion.
#
# So this script IS the local hygiene command `COMMIT.md` step 1 names, and it
# selects its toolchain by reading `ci.yml`. E3 and E4 run the same clippy with
# the same lints, and `CI-GATE-HEALTH.21`'s bump reaches both with one edit.
#
# ── WHY NOT A REPO-ROOT `rust-toolchain.toml` ─────────────────────────────────
#
# That is the other form of this binding and it is REFUSED TWICE, on two different
# measured grounds. `CI-GATE-HEALTH.19`: `dtolnay/rust-toolchain` installs with
# `rustup default`, rustup's LOWEST-precedence selector, and a repo-root toolchain
# file beats it — so the file would silently supersede `release.yml`'s deliberate
# MSRV pin. `CI-GATE-HEALTH.22`: rustup resolves a repo-root toolchain file for
# EVERY cargo invocation under the root, so it re-aims all THREE workflows, two of
# which have no oracle a clone can read (decision 0057). Reading the pin here is
# strictly narrower and strictly stronger: it binds the GATE rather than the
# shell — a toml pins which rustc a command uses and never that the command is
# run — and its blast radius on `release.yml` and `action-selftest.yml` is ZERO.
#
# ── ONE AUTHORITY FOR THE NUMBER ──────────────────────────────────────────────
#
# `ci.yml` is the only place the toolchain is written. This script READS it and
# never copies it (`feedback_full_factorization` — one mechanism, never two), so
# the two cannot drift. A copy here would be decision 0033's shadow: derivable,
# growth-coupled, and silent when it fell behind.
#
# ── THREE OUTCOMES, NEVER TWO ─────────────────────────────────────────────────
#
#   exit 0  every selected step RAN and PASSED
#   exit 1  a step RAN and FAILED — a real hygiene defect in the tree
#   exit 2  the gate COULD NOT RUN — no pin, an unreadable pin, no rustup, the
#           pinned toolchain or a component not installed, no `cargo`
#
# The third is the one that must exist, and it is the acceptance this leaf was
# registered with: a SILENT FALLBACK to the default toolchain would reinstate the
# exact divergence the script removes, and would do it while printing a green.
# `TOOLBOX.md` §6 records what exit-code conflation costs here. So a gate that
# cannot run says so and refuses; it never guesses a toolchain.
#
# ── USAGE ─────────────────────────────────────────────────────────────────────
#   scripts/hygiene.sh                     fmt + clippy, on ci.yml's toolchain
#   scripts/hygiene.sh --with-tests        …and `cargo test` on it too
#   scripts/hygiene.sh --print-toolchain   resolve the pin, print it, run nothing
#   scripts/hygiene.sh --help
#
# `--print-toolchain` prints the BARE toolchain name and nothing else, so a caller
# can capture it; every other mode ends with the `hygiene: EXIT <n>` verdict line.
#
# WHAT IT COVERS AND WHAT IT DOES NOT, stated rather than left to be discovered.
# CI's toolchain-sensitive steps are fmt, clippy and `cargo test`. The first two
# are the default here because their verdict is a pure function of the toolchain's
# lint and style set — that is the class that actually diverged. `cargo test` is
# behind `--with-tests` because it is the expensive one and its divergence class
# is a compile break rather than a lint set; run it before a push (`COMMIT.md`
# step 11). The mdBook steps are NOT covered at all: they need `mdbook` on PATH,
# which this gate does not require.
#
# `ANVIL_HYGIENE_CI_YML=<file>` reads the pin from another workflow file. It is
# the seam `scripts/control_hygiene.sh` drives with constructed fixtures, and it
# is honest about what it does not cover: the fixtures exercise the RESOLUTION,
# not the cargo invocations, which the control reaches separately.
#
# Owned by CI-GATE-HEALTH.22; its workflow-env read was extracted to
# scripts/workflow_env.sh at CI-GATE-HEALTH.23, which needed the same read for
# `CI_MDBOOK_VERSION`. Behaviour unchanged — proved by control_hygiene.sh's 27
# rows passing across the extraction.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || { echo "hygiene: cannot enter repo root $ROOT" >&2; exit 2; }

# The workflow-env reader is SHARED with scripts/book_gate.sh (CI-GATE-HEALTH.23).
# Two callers, one job: a second copy of the YAML-AST walk would be the shadow
# `0033` classifies. The DIAGNOSIS below stays here, because "that key IS the
# local gate's toolchain" is this caller's sentence and not a generic one.
# shellcheck source=scripts/workflow_env.sh
. "$ROOT/scripts/workflow_env.sh"

PIN_KEY='CI_RUST_TOOLCHAIN'
PIN_FILE="${ANVIL_HYGIENE_CI_YML:-.github/workflows/ci.yml}"

mode='run'
with_tests=0

while [ $# -gt 0 ]; do
  case "$1" in
    --with-tests)      with_tests=1; shift ;;
    --print-toolchain) mode='print'; shift ;;
    -h|--help)         sed -n '/^# ── USAGE/,/^#$/p' "$0" | sed 's/^#\{1\} \{0,1\}//' >&2; exit 2 ;;
    *)                 echo "hygiene: unknown argument: $1" >&2; exit 2 ;;
  esac
done

note() { printf 'hygiene: %s\n' "$1"; }
warn() { printf 'hygiene: %s\n' "$1" >&2; }
# The verdict line is ALWAYS the last thing written, on stdout, as CONTENT — same
# reason scripts/ci_verdict.sh and scripts/ram_guard.sh do it: a pipeline reports
# its last stage's status, so the verdict has to survive being piped.
report_and_exit() { printf 'hygiene: EXIT %s\n' "$1"; exit "$1"; }

# ── resolve the pin ───────────────────────────────────────────────────────────
#
# The READ is scripts/workflow_env.sh's — a YAML-AST walk over the first
# document's top-level `env:` mapping, so a pin moved into a job or a matrix is a
# MISSING pin here, loudly, rather than a silently different one. That file
# carries why the AST is walked rather than the document loaded.
#
# The DIAGNOSIS is this script's, one message per `ERR` the reader can return,
# because what a missing `CI_RUST_TOOLCHAIN` MEANS and how it is repaired is a
# fact about the local lint gate and not about YAML.
resolve_pin() {
  local out
  out="$(workflow_env_read "$PIN_FILE" "$PIN_KEY")"

  case "$out" in
    "OK "*)
      PIN="${out#OK }"
      return 0 ;;
    "ERR no-file")
      warn "no workflow file at $PIN_FILE"
      warn "  The local gate takes its toolchain from CI's own pin, so with that file"
      warn "  absent there is no toolchain to run on. Restore it, or point the reader"
      warn "  at the workflow that carries $PIN_KEY with ANVIL_HYGIENE_CI_YML=<file>."
      return 2 ;;
    "ERR no-parser")
      warn "no YAML parser: ruby with psych is not usable on this PATH."
      warn "  ruby ships psych in its standard library on macOS and on ubuntu-latest;"
      warn "  python3 in this repository has no pyyaml, which is why ruby is the parser"
      warn "  here and in scripts/check_workflow_parse.sh."
      return 2 ;;
    "ERR no-key"*)
      warn "$PIN_FILE declares no top-level env key '$PIN_KEY'."
      warn "  Keys it does declare: ${out#ERR no-key }"
      warn "  That key IS the local gate's toolchain (CI-GATE-HEALTH.19/.22). If it was"
      warn "  renamed or moved into a job, this reader must move with it — the number has"
      warn "  exactly one authority and is never copied into this script."
      return 2 ;;
    "ERR no-env"|"ERR env-not-a-mapping")
      warn "$PIN_FILE has no top-level 'env:' mapping to read '$PIN_KEY' from."
      warn "  Only the first document's top-level env: is read, deliberately: a pin moved"
      warn "  into a job or a matrix is a MISSING pin here, loudly, rather than a silently"
      warn "  different one."
      return 2 ;;
    "ERR empty-value")
      warn "$PIN_FILE declares '$PIN_KEY' with an empty value."
      warn "  An empty pin is not a toolchain. CI would install nothing usable from it"
      warn "  either — repair the workflow rather than this script."
      return 2 ;;
    "ERR bad-shape "*)
      warn "$PIN_FILE's '$PIN_KEY' is not a toolchain name: ${out#ERR bad-shape }"
      warn "  'cargo +<name>' takes a name such as 1.90.0, stable, or nightly-2026-01-01."
      warn "  A \${{ … }} expression or an embedded space cannot be resolved outside a runner."
      return 2 ;;
    "ERR unparseable"*)
      warn "$PIN_FILE does not parse as YAML: ${out#ERR unparseable }"
      warn "  Run scripts/check_workflow_parse.sh — a workflow that does not parse cannot"
      warn "  be scheduled by GitHub at all (CI-GATE-HEALTH.2)."
      return 2 ;;
    *)
      warn "could not read '$PIN_KEY' from $PIN_FILE: ${out:-<no output>}"
      return 2 ;;
  esac
}

PIN=''
resolve_pin || report_and_exit 2

if [ "$mode" = 'print' ]; then
  printf '%s\n' "$PIN"
  exit 0
fi

# ── the toolchain must be present, and saying so must be ACTIONABLE ───────────
if ! command -v cargo >/dev/null 2>&1; then
  warn "no 'cargo' on PATH — a Rust toolchain is the only build dependency (README.md)."
  report_and_exit 2
fi
if ! command -v rustup >/dev/null 2>&1; then
  warn "no 'rustup' on PATH, so a toolchain cannot be selected BY NAME."
  warn "  CI runs this gate on '$PIN' ($PIN_FILE: $PIN_KEY). Running it on whatever"
  warn "  rustc happens to be installed would be a different lint set reported as the"
  warn "  same verdict, which is the divergence this script exists to remove."
  warn "  Install rustup: https://rustup.rs"
  report_and_exit 2
fi
if ! rustup toolchain list 2>/dev/null | awk '{print $1}' | grep -qE "^${PIN}($|-)"; then
  warn "toolchain '$PIN' is not installed."
  warn "  It is the toolchain CI runs this gate on ($PIN_FILE: $PIN_KEY), so a run on"
  warn "  any other one is not the gate CI runs. Install it, then re-run:"
  warn "      rustup toolchain install $PIN"
  warn "      rustup component add clippy rustfmt --toolchain $PIN"
  report_and_exit 2
fi
missing=''
installed="$(rustup component list --toolchain "$PIN" --installed 2>/dev/null)"
for comp in clippy rustfmt; do
  printf '%s\n' "$installed" | grep -qE "^${comp}($|-)" || missing="${missing} ${comp}"
done
if [ -n "$missing" ]; then
  warn "toolchain '$PIN' is installed but is missing:${missing}"
  warn "  Add them, then re-run:"
  warn "      rustup component add${missing} --toolchain $PIN"
  report_and_exit 2
fi

# ── run ───────────────────────────────────────────────────────────────────────
note "toolchain $PIN  (read from $PIN_FILE: $PIN_KEY — CI runs the same one)"
note "$(rustc "+$PIN" --version 2>&1)"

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

step "cargo +$PIN fmt --all --check" \
     cargo "+$PIN" fmt --all --check
step "cargo +$PIN clippy --all-targets -- -D warnings" \
     cargo "+$PIN" clippy --all-targets -- -D warnings
if [ "$with_tests" -eq 1 ]; then
  step "cargo +$PIN test" \
       cargo "+$PIN" test
fi

if [ "$failed" -eq 0 ]; then
  note "every selected step ran on $PIN and passed"
  report_and_exit 0
fi
warn "$failed step(s) failed on the toolchain CI runs — this is a defect in the tree,"
warn "not in the gate. COMMIT.md step 1 does not proceed until they are green."
report_and_exit 1
