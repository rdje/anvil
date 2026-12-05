#!/usr/bin/env bash
#
# scripts/check_tree_formatted.sh — the TREE-FORMATTED doctrine (scope-aware).
#
# DOCTRINE_ENFORCEMENT.md §3 (structural) / §4 (contract). Registered at
# `CI-GATE-HEALTH.26`, on `.25`'s ruling.
#
# WHAT IT CATCHES, AND WHY IT IS A DOCTRINE RATHER THAN A CHECKLIST LINE.
# `cargo fmt --all --check` was red at `HEAD` for FIVE commits on one hunk
# introduced at `86163eb`, and surfaced only because a later slice ran
# `scripts/hygiene.sh` for a change that staged no `src/` at all. `E3` could not
# see it: `.githooks/pre-commit` runs `scripts/check_doctrines.sh` and nothing
# else, and formatting was not among its thirteen doctrines. `E4` could — and at
# the owner's 300-commit push cadence (`0041` §(d.5)) the class can stay
# unobserved for up to 300 commits. That is `0057` with the roles reversed: not a
# red CI nobody read, but a defect only CI can read, below the cadence that shows it.
#
# WHY `0108` DOES NOT GOVERN, which `.25` had to show was a distinction and not a
# loophole. `0108` refused a doctrine over an ACT no clone can observe — whether an
# author RAN the gate at CI's toolchain. This subject is a STATE: *is the tracked
# source formatted*. That is a property of the files, deterministic, network-free
# and mutating nothing, which is §3's structural archetype exactly. `0108`'s second
# ground does not transfer either: an unformatted tree produces no refusal at the
# point of use at all — it produces a green local commit and a red CI later.
#
# WHY IT IS SCOPE-AWARE, AND WHY THAT IS THE WHOLE REASON IT CAN BE REGISTERED.
# Every other registered check is bash or python over files. This one shells to a
# toolchain, so without a scope it would make a PURE-DOCS commit require `rustup`,
# which today it does not. §4(5) licenses exactly this, and the predicate is not
# invented here: it is READ out of `scripts/check_task_tree_ownership.sh`, so the
# two checks cannot fork on what "code" means. The instance confirms the scope
# rather than merely permitting it — `86163eb` was a code commit.
#
# THREE OUTCOMES, AND THE DRIVER SEES TWO. `0` holds, `1` the tree is NOT
# formatted, `2` the check COULD NOT RUN. `scripts/check_doctrines.sh` maps any
# nonzero to FAIL, so `1` and `2` are one verdict there; §4(2)'s message is what
# separates them at the point of use, and the control discriminates on the code.
# That conflation is the one thing registration costs over a hook-only gate, and
# `.25` recorded it rather than glossing it. `PASS-ORDER-CLAIMS` is already in the
# same position — it reaches `cargo` one hop down and dies at `2`.
#
# IT NEVER FALLS BACK TO THE DEFAULT TOOLCHAIN. A silent fallback would print a
# green for a lint set CI does not run, which `scripts/hygiene.sh` refuses by name.
# Measured at `.25`: `stable`, `1.95.0` and the `1.98.0` pin all agree on this tree
# TODAY — an observation about three builds on one machine, never a property, and
# not a reason to stop pinning.
#
# HONEST LIMIT, STATED HERE BECAUSE NOTHING ELSE CAN SAY IT. `cargo fmt --check`
# reads the WORKING TREE, not the index. A partial commit (`git add -p`) can
# therefore land unformatted content that this check passed, or be blocked by an
# unformatted change it is not committing. Reading the index would need a checkout
# to a scratch tree — cost and mutation this check deliberately does not take.
# `scripts/hygiene.sh` has the same property and CI checks the pushed tree, so the
# residue is one commit wide.
#
# Deterministic, network-free, reads the repository and git, mutates nothing.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}" || { echo "tree-formatted: cannot enter repo root ${ROOT}" >&2; exit 2; }

# shellcheck source=scripts/workflow_env.sh
. "${ROOT}/scripts/workflow_env.sh"

PIN_KEY='CI_RUST_TOOLCHAIN'
PIN_FILE="${ANVIL_HYGIENE_CI_YML:-.github/workflows/ci.yml}"
OWNERSHIP='scripts/check_task_tree_ownership.sh'

note() { printf 'tree-formatted: %s\n' "$1"; }
warn() { printf 'tree-formatted: %s\n' "$1" >&2; }

# ── the staged set ────────────────────────────────────────────────────────────
# DOCTRINE_STAGED_OVERRIDE is the seam `check_task_tree_ownership.sh` already
# declares, used ONLY by the control; default reads the git index.
if [ -n "${DOCTRINE_STAGED_OVERRIDE:-}" ]; then
  staged="${DOCTRINE_STAGED_OVERRIDE}"
else
  staged="$(git diff --cached --name-only 2>/dev/null || true)"
fi

# ── the scope predicate, READ rather than copied ──────────────────────────────
# One authority for "what counts as a code change". A second copy here would be
# derivable from the first, growth-coupled to it, and silent when they drifted —
# `0033`'s three-part shadow test, passed on all three counts.
code_re="$(sed -nE "s/^code_re='(.*)'\$/\1/p" "${OWNERSHIP}" | head -1)"
if [ -z "${code_re}" ]; then
  warn "could not read code_re out of ${OWNERSHIP}."
  warn "  The scope predicate has exactly one authority and is never typed here. If"
  warn "  that assignment was reshaped, this reader must move with it."
  exit 2
fi

if ! printf '%s\n' "${staged}" | grep -Eq "${code_re}"; then
  note "ok: no code staged — exempt (docs/workflow commit), so no toolchain is needed."
  exit 0
fi

# ── the pin, READ out of ci.yml ───────────────────────────────────────────────
out="$(workflow_env_read "${PIN_FILE}" "${PIN_KEY}")"
case "${out}" in
  "OK "*) PIN="${out#OK }" ;;
  *)
    warn "could not resolve ${PIN_KEY} from ${PIN_FILE}: ${out:-<no output>}"
    warn "  fmt's verdict is a function of the rustfmt build, so this gate runs on the"
    warn "  toolchain CI pins and never on whatever is default here. The pin has exactly"
    warn "  one authority and is never copied into this script."
    warn "  scripts/hygiene.sh carries a per-cause diagnosis for the same read; run it."
    exit 2 ;;
esac

# ── can the gate run at all? ──────────────────────────────────────────────────
# Probed BEFORE the verdict, because a missing toolchain and an unformatted tree
# are the same nonzero from `cargo fmt` and opposite facts about the repository.
if ! command -v cargo >/dev/null 2>&1; then
  warn "no cargo on PATH — the gate cannot run, and this is NOT a formatting verdict."
  warn "  Install a Rust toolchain, then: rustup toolchain install ${PIN}"
  exit 2
fi
if ! cargo "+${PIN}" fmt --version >/dev/null 2>&1; then
  warn "toolchain '${PIN}' is not installed, or ships no rustfmt — the gate cannot run,"
  warn "  and this is NOT a formatting verdict."
  warn "  Fix it with:  rustup toolchain install ${PIN}"
  warn "  It is required only for commits that stage code; a docs-only commit is exempt."
  exit 2
fi

# ── the verdict ───────────────────────────────────────────────────────────────
if cargo "+${PIN}" fmt --all --check >/dev/null 2>&1; then
  note "ok: the tracked source is formatted under ${PIN} (cargo fmt --all --check)."
  exit 0
fi

warn "the tracked source is NOT formatted under ${PIN}."
warn "  Fix it with:  cargo +${PIN} fmt --all"
warn "  Then review the diff — this is the same check ci.yml runs, so an unformatted"
warn "  tree that lands here is a red CI later (CI-GATE-HEALTH.25)."
warn "  The offending hunks:"
cargo "+${PIN}" fmt --all --check 2>&1 | sed 's/^/    /' >&2
exit 1
