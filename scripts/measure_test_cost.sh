#!/usr/bin/env bash
#
# scripts/measure_test_cost.sh — per-test wall-clock cost for one cargo test target.
#
# WHY IT EXISTS. `CI-GATE-HEALTH.1` attributed 2,193 s — 89.0 % of the whole
# `cargo test` step — to a single binary, `tests/pipeline.rs`. That attribution
# rests on the interval between two consecutive "Running <binary>" lines, which
# is all a CI log can support: cargo's output is BLOCK-BUFFERED through a pipe,
# so a log gives reliable ORDER and unreliable TIME, and `.1` had to withdraw a
# per-binary claim that rested on the latter. Anything finer has to be measured
# locally and unbuffered. This is that measurement.
#
# WHY PER-TEST AND NOT PER-BINARY. The repair differs by shape: a suite dominated
# by ONE test is fixed where that test is, while a suite of many uniformly slow
# tests is fixed by partitioning or by a shared fixture. A single binary total
# cannot tell those apart, and guessing which one it is has a 50 % failure rate.
#
# WHY EACH TEST IS RUN ALONE. `--report-time` is nightly-only, so the honest
# stable measurement is one process per test. Running each alone also removes the
# confound a parallel suite has by construction: under `--test-threads=N` a slow
# test's wall time includes whatever it waited for.
#
# THE PARALLELISM ARGUMENT IS ABOUT WALL CLOCK, NOT ABOUT THE MEASUREMENT — and
# it costs accuracy, which is stated rather than hidden. With `-P k > 1` the k
# concurrent processes contend for CPU and memory, so every reported time is
# INFLATED, and unequally. The RANKING survives (that is what the repair needs);
# the absolute figures do not. Pass `-P 1` for figures you intend to quote.
#
# DETERMINISM, honestly: wall-clock measurement is not deterministic and this is
# NOT a doctrine check — it is an instrument (TOOLBOX.md Part 1), and its exit
# code reports whether the measurement RAN, never whether the suite is fast
# enough. A threshold here would be a limit nobody derived.
#
# USAGE
#   scripts/measure_test_cost.sh <target> [parallelism] [outfile]
#   scripts/measure_test_cost.sh pipeline 6
#
# Writes a TSV of `seconds<TAB>test` and prints the distribution that decides the
# repair: total, count, the top 15, and what share the top 1 / 5 / 15 carry.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

TARGET="${1:-pipeline}"
PAR="${2:-1}"
OUT="${3:-.cache/scratch/test-cost-${TARGET}.tsv}"

mkdir -p "$(dirname "${OUT}")"

say() { printf 'measure-test-cost: %s\n' "$1" >&2; }

say "building ${TARGET} …"
if ! cargo build --tests >/dev/null 2>&1; then
  say "FAIL: cargo build --tests failed — measurement did not run."
  exit 1
fi

# TEST_NAMES_FILE restricts the run to a named subset, one test per line. It
# exists for the SECOND pass: a `-P k>1` sweep ranks the suite cheaply, and the
# handful of tests that ranking promotes are then re-measured at `-P 1` to get
# figures worth quoting. Restricting keeps that second pass affordable.
if [ -n "${TEST_NAMES_FILE:-}" ]; then
  [ -r "${TEST_NAMES_FILE}" ] || { say "FAIL: cannot read TEST_NAMES_FILE=${TEST_NAMES_FILE}"; exit 1; }
  names="$(grep . "${TEST_NAMES_FILE}")"
  say "restricted to $(printf '%s\n' "${names}" | grep -c .) named test(s) from ${TEST_NAMES_FILE}"
else
  names="$(cargo test --test "${TARGET}" -- --list 2>/dev/null | sed -n 's/: test$//p')"
fi
n="$(printf '%s\n' "${names}" | grep -c . || true)"
if [ "${n}" -eq 0 ]; then
  say "FAIL: listed 0 tests in target '${TARGET}' — treat as a broken measurement,"
  say "      not an empty suite. Check the target name."
  exit 1
fi
say "${n} test(s); running each alone, ${PAR} at a time"

: > "${OUT}"
export TARGET OUT
# `xargs -n 1` + `$0`, NOT `-I{}`. `-I` substitutes into every argument and BSD
# xargs then refuses the assembled line — "command line cannot be assembled, too
# long" — because this script body is long. It failed that way on the first run,
# and the floor below is what reported it rather than a plausible partial result.
printf '%s\n' "${names}" | xargs -P "${PAR}" -n 1 bash -c '
  s=$(date +%s.%N)
  cargo test --test "${TARGET}" -- --exact "$0" >/dev/null 2>&1
  e=$(date +%s.%N)
  printf "%.2f\t%s\n" "$(echo "${e} - ${s}" | bc)" "$0" >> "${OUT}"
'

measured="$(grep -c . "${OUT}" || true)"
if [ "${measured}" -ne "${n}" ]; then
  say "FAIL: listed ${n} test(s) but recorded ${measured} — a missing row is an"
  say "      invisible skip, so this fails rather than reporting over a subset."
  exit 1
fi

sort -rn -o "${OUT}" "${OUT}"

awk -F'\t' -v n="${n}" -v par="${PAR}" -v out="${OUT}" '
  { t[NR] = $1; name[NR] = $2; total += $1 }
  END {
    printf "\n  target total (serial-equivalent): %.1f s over %d tests\n", total, n
    printf "  mean %.2f s   median %.2f s\n\n", total / n, t[int((n + 1) / 2)]
    printf "  %-8s  %-6s  %s\n", "SECONDS", "SHARE", "TEST"
    lim = (n < 15 ? n : 15)
    for (i = 1; i <= lim; i++) printf "  %8.2f  %5.1f%%  %s\n", t[i], 100 * t[i] / total, name[i]
    c1 = t[1]
    for (i = 1; i <= 5 && i <= n; i++) c5 += t[i]
    for (i = 1; i <= 15 && i <= n; i++) c15 += t[i]
    printf "\n  top 1  = %5.1f%% of the suite\n", 100 * c1 / total
    printf "  top 5  = %5.1f%%\n", 100 * c5 / total
    printf "  top 15 = %5.1f%%\n", 100 * c15 / total
    printf "\n  full TSV: %s\n", out
    if (par > 1)
      printf "  NOTE: measured with -P %d, so every figure is INFLATED by CPU contention.\n         The RANKING is what this run supports; re-run with -P 1 to quote a number.\n", par
  }' "${OUT}" >&2

exit 0
