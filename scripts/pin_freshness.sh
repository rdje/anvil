#!/usr/bin/env bash
#
# scripts/pin_freshness.sh — has `ci.yml`'s pinned lint toolchain gone STALE?
#
# ── WHY THIS IS AN INSTRUMENT AND NOT A DOCTRINE ──────────────────────────────
#
# `CI-GATE-HEALTH.19` pinned `CI_RUST_TOOLCHAIN` and took an explicit trade: a
# pin buys a verdict that is a function of the REPOSITORY rather than of the
# calendar, and it costs a lint set that nobody refreshes. `.21` owns that cost,
# and its own registration says the refusal must be argued rather than defaulted.
#
# It is argued here. Answering *"is this pin the current stable?"* requires
# knowing what the current stable IS, which requires the NETWORK, and
# `DOCTRINE_ENFORCEMENT.md` §4(3) requires every registered check to be
# deterministic and network-free. So a doctrine is REFUSED — structurally, not on
# cost — and this is decision
# `0057`'s limit arriving in a THIRD place: E4's verdict, the CI run's outcome,
# and now the toolchain's own currency are all facts that live outside the clone.
#
# The precedent is exact and deliberate. `scripts/ci_verdict.sh` exists because
# `COMMIT.md` step 11's obligation cannot be a gate either; it is discharged by
# someone running something. This is that same shape, for the same reason, at the
# same moment in the workflow — step 11, where the author already reaches the
# network.
#
# ── ONE AUTHORITY FOR THE PIN, REUSED RATHER THAN RE-READ ─────────────────────
#
# The pin is obtained by calling `scripts/hygiene.sh --print-toolchain`, which is
# what that mode exists for. Re-implementing the YAML read here would be a second
# mechanism for one job and a `0033` shadow of `ci.yml`; and `hygiene.sh` stays
# entirely network-free, which is a property worth keeping, so the network lives
# here and only here.
#
# ── THREE OUTCOMES, NEVER TWO ─────────────────────────────────────────────────
#
#   exit 0  the pin IS the current stable (or is AHEAD of it) — nothing to do
#   exit 1  a NEWER stable exists — a finding, and the act is named: raise
#           CI_RUST_TOOLCHAIN, run the local gate on it FIRST, and treat a red as
#           a finding rather than a regression (that is what the pin bought)
#   exit 2  COULD NOT DETERMINE — no `rustup`, no network, an unreadable reply,
#           no `stable` line, or a pin that is not a numbered release
#
# `rustup check`'s OWN EXIT CODE IS NOT A VERDICT AND IS NOT USED AS ONE.
# Measured `2026-08-28`: it exits **100** while cheerfully reporting an available
# update. A caller folding that into failure would report *"could not determine"*
# for the one answer it actually has. Only the OUTPUT decides here.
#
# THE `stable` LINE ONLY APPEARS FOR AN INSTALLED CHANNEL, which is why its
# absence is `exit 2` and never `exit 0`: a machine with no `stable` toolchain
# installed learns nothing from `rustup check`, and *learning nothing* is not
# *the pin is fresh*.
#
# ── USAGE ─────────────────────────────────────────────────────────────────────
#   scripts/pin_freshness.sh
#   scripts/pin_freshness.sh --help
#
# `ANVIL_PIN_STABLE_LINE_RE=<regex>` overrides the `stable`-line anchor. It exists so
# the control can prove the anchor is load-bearing WITHOUT rewriting this file —
# decision 0094's swept-predicate rule.
#
# `ANVIL_PIN_FRESHNESS_FIXTURE=<file>` replaces the `rustup check` call with that
# file's contents. It is the seam `scripts/control_pin_freshness.sh` drives, and
# it is honest about what it does not cover: the fixtures exercise the PARSE and
# the comparison, not the invocation. `ANVIL_HYGIENE_CI_YML` is honoured too,
# because it is inherited straight through to the pin reader.
#
# Owned by CI-GATE-HEALTH.21.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || { echo "pin_freshness: cannot enter repo root $ROOT" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case "$1" in
    -h|--help) sed -n '/^# ── USAGE/,/^#$/p' "$0" | sed 's/^#\{1\} \{0,1\}//' >&2; exit 2 ;;
    *)         echo "pin_freshness: unknown argument: $1" >&2; exit 2 ;;
  esac
done

note() { printf 'pin_freshness: %s\n' "$1"; }
warn() { printf 'pin_freshness: %s\n' "$1" >&2; }
report_and_exit() { printf 'pin_freshness: EXIT %s\n' "$1"; exit "$1"; }

# ── the pin, through the reader that owns it ──────────────────────────────────
PIN_SCRATCH="$ROOT/.cache/scratch"
PIN_ERR="$(mkdir -p "$PIN_SCRATCH" && mktemp "$PIN_SCRATCH/pinfresh.XXXXXX")" 2>/dev/null || PIN_ERR=""
if [ -n "$PIN_ERR" ]; then
  PIN="$(bash "$ROOT/scripts/hygiene.sh" --print-toolchain 2>"$PIN_ERR")"; pin_rc=$?
else
  PIN="$(bash "$ROOT/scripts/hygiene.sh" --print-toolchain 2>/dev/null)"; pin_rc=$?
fi
if [ "$pin_rc" -ne 0 ]; then
  warn "the pin could not be resolved, so its freshness is not a question that has an answer yet:"
  [ -n "$PIN_ERR" ] && sed 's/^/  /' "$PIN_ERR" >&2
  [ -n "$PIN_ERR" ] && rm -f "$PIN_ERR"
  report_and_exit 2
fi
[ -n "$PIN_ERR" ] && rm -f "$PIN_ERR"

case "$PIN" in
  [0-9]*.[0-9]*.[0-9]*) ;;
  *)
    warn "the pin is '$PIN', which is a CHANNEL or a dated toolchain rather than a numbered release."
    warn "  Staleness is only defined against a numbered stable, so this instrument has no"
    warn "  answer here — which is exit 2 and not a clean bill of health. A channel pin has a"
    warn "  different problem anyway: it is the floating 'stable' that CI-GATE-HEALTH.19 pinned"
    warn "  precisely to get away from."
    report_and_exit 2 ;;
esac

# ── what stable is now ────────────────────────────────────────────────────────
FIXTURE="${ANVIL_PIN_FRESHNESS_FIXTURE:-}"
if [ -n "$FIXTURE" ]; then
  if [ ! -f "$FIXTURE" ]; then
    warn "ANVIL_PIN_FRESHNESS_FIXTURE points at no file: $FIXTURE"
    report_and_exit 2
  fi
  reply="$(cat "$FIXTURE")"
  note "fixture mode: $FIXTURE (no rustup call, no network)"
else
  if ! command -v rustup >/dev/null 2>&1; then
    warn "no 'rustup' on PATH, so what stable IS cannot be asked here."
    warn "  This is NOT a statement about the pin. Install rustup (https://rustup.rs), or read"
    warn "  the current release at https://forge.rust-lang.org/ and compare by hand."
    report_and_exit 2
  fi
  # The exit code is deliberately discarded: measured 100 WITH an update available.
  reply="$(rustup check 2>&1)"
fi

# The `stable` line, and the LAST numbered release on it — which is the AVAILABLE
# one in `update available: X -> Y` and the only one in `Up to date : X`.
#
# THE ANCHOR IS A SWEPT PARAMETER, not a literal, and that is decision 0094's rule
# rather than a convenience: a predicate a control can only reach by rewriting the
# file is a predicate whose control breaks the file. `^` is the whole load-bearing
# part — `rustup check` prints beta and nightly lines too, and a bare `stable` match
# reads a beta line's version as the stable release. The two-step single-quoted
# assignment is 0094's too: a `${VAR:-<regex>}` default TERMINATES at the first
# unescaped `}`, which silently truncated a pattern once already in this repository.
STABLE_LINE_RE='^stable([-[:space:]]|$)'
[ -n "${ANVIL_PIN_STABLE_LINE_RE:-}" ] && STABLE_LINE_RE="$ANVIL_PIN_STABLE_LINE_RE"

CURRENT="$(printf '%s\n' "$reply" \
  | grep -E "$STABLE_LINE_RE" \
  | head -1 \
  | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' \
  | tail -1)"

if [ -z "$CURRENT" ]; then
  warn "no numbered 'stable' release could be read from the reply:"
  printf '%s\n' "$reply" | sed 's/^/  /' >&2
  warn "  'rustup check' reports a channel ONLY when that channel is installed, so an absent"
  warn "  'stable' line means this machine cannot answer the question — not that the pin is"
  warn "  fresh. Install the channel (rustup toolchain install stable) or check by hand."
  report_and_exit 2
fi

# ── compare ───────────────────────────────────────────────────────────────────
cmp_ver() {   # 0 = equal, 1 = $1 newer, 2 = $2 newer
  local a="$1" b="$2" i
  local -a A B
  IFS=. read -r -a A <<< "$a"
  IFS=. read -r -a B <<< "$b"
  for i in 0 1 2; do
    local x="${A[$i]:-0}" y="${B[$i]:-0}"
    [ "$x" -gt "$y" ] && return 1
    [ "$x" -lt "$y" ] && return 2
  done
  return 0
}

note "pin $PIN  (.github/workflows/ci.yml: CI_RUST_TOOLCHAIN, via scripts/hygiene.sh)"
note "current stable $CURRENT"

cmp_ver "$PIN" "$CURRENT"
case $? in
  0) note "the pin IS the current stable — nothing to bump"
     report_and_exit 0 ;;
  1) note "the pin is AHEAD of the released stable, which is not staleness"
     report_and_exit 0 ;;
  2) warn "STALE: stable has moved $PIN -> $CURRENT."
     warn "  The act, and it needs no authority — raising this number is expected:"
     warn "      1. rustup toolchain install $CURRENT"
     warn "      2. edit .github/workflows/ci.yml: CI_RUST_TOOLCHAIN: '$CURRENT'"
     warn "      3. scripts/hygiene.sh          # the local gate now runs on $CURRENT"
     warn "  Run step 3 BEFORE pushing: that is the whole point of the pin, and a bump that"
     warn "  goes red is a FINDING rather than a regression. It takes a task-tree leaf."
     report_and_exit 1 ;;
esac
warn "the version comparison returned something unexpected"
report_and_exit 2
