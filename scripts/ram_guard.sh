#!/usr/bin/env bash
# scripts/ram_guard.sh — run a command under a RAM watchdog.
#
# Aborts the wrapped command (and its process group) BEFORE the host
# enters the danger zone, so heavy cargo builds/tests/tool_matrix sweeps
# cannot drive this RAM-limited host toward the ~95%-used level that
# triggers a reboot. The default threshold (88%) sits below the 90%
# danger line recorded in the project's resource policy
# (docs/decisions/0003-resource-safe-validation.md).
#
# Usage:
#   scripts/ram_guard.sh [--threshold PCT] [--interval SEC] [--log FILE [--tail N]] -- CMD [ARGS...]
#
# Options:
#   --threshold PCT   abort when used RAM% >= PCT   (default 88)
#   --interval SEC    poll period in seconds        (default 3)
#   --log FILE        capture the command's combined output to FILE instead of
#                     streaming it, then print the last --tail lines. Give a
#                     REPOSITORY-RELATIVE path (project policy: project data
#                     lives on the repository volume; .cache/ is gitignored).
#   --tail N          lines of FILE to echo when --log is used  (default 25)
#
# Exit status:
#   the wrapped command's own status if it finishes on its own;
#   99 if the guard aborted it for crossing the RAM threshold;
#   2  on usage error.
#
# ── THE LAST LINE IS ALWAYS `ram_guard: EXIT <n>`, AND THAT IS THE POINT ──────
#
# `cmd | tail -N` reports TAIL's exit status, not cmd's — so a wrapper that
# preserves the wrapped status perfectly (as the `wait`/`exit $?` below does)
# still hands the caller a lie the moment they pipe it. That is not
# hypothetical: [[gated-workflow-shell-gotchas]] records it biting twice in one
# day on `cargo test 2>&1 | tail -30`, and it bit a THIRD time at
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b on the same shape, months after the
# card documenting it was written and minutes after it was read.
#
# A card is E1 discovery: it can only be obeyed, never enforced, so it fails
# exactly when the author is busy — which is when heavy runs happen. Decision
# 0047's R1 applies: prefer a form where the failure CANNOT occur over a rule
# that must be remembered. So this script emits the real status as CONTENT on
# its final line. `tail` keeps the END of a stream, so the verdict survives the
# very pipe that destroys the exit code, and `--log` removes the reason to pipe
# at all. Owned by UNGATED-PRACTICE-AUDIT.3.
#
# RAM reading: macOS uses `memory_pressure` ("free percentage", so
# used = 100 - free); Linux uses /proc/meminfo MemAvailable. An
# unreadable sample is treated as "no abort" so a probe hiccup never
# kills a healthy job.
set -uo pipefail

threshold=88
interval=3
log=""
tail_lines=25

usage() { sed -n '2,32p' "$0" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case "$1" in
    --threshold) threshold="${2:?--threshold needs a value}"; shift 2;;
    --interval)  interval="${2:?--interval needs a value}";  shift 2;;
    --log)       log="${2:?--log needs a FILE}";             shift 2;;
    --tail)      tail_lines="${2:?--tail needs a value}";    shift 2;;
    --) shift; break;;
    -h|--help) usage;;
    *) echo "ram_guard: unknown arg: $1" >&2; usage;;
  esac
done
[ $# -ge 1 ] || { echo "ram_guard: no command given (use: ... -- CMD)" >&2; usage; }

used_pct() {
  case "$(uname -s)" in
    Darwin)
      local free
      free="$(memory_pressure 2>/dev/null \
        | awk -F': ' '/free percentage/{gsub(/[ %]/,"",$2); print $2; exit}')"
      [ -n "$free" ] && awk -v f="$free" 'BEGIN{printf "%d", 100 - f}'
      ;;
    Linux)
      awk '/^MemTotal:/{t=$2} /^MemAvailable:/{a=$2}
           END{ if (t > 0) printf "%d", (t - a) * 100 / t }' /proc/meminfo
      ;;
  esac
}

# The exit report. ALWAYS the last thing written, so it survives `| tail`.
# Printed to stdout, not stderr: a caller who redirects only stdout must still
# see the verdict, and a caller who merges the two gets it last either way.
report_and_exit() {
  status="$1"
  if [ -n "${log}" ]; then
    printf 'ram_guard: last %s line(s) of %s ——\n' "${tail_lines}" "${log}"
    tail -n "${tail_lines}" "${log}" 2>/dev/null || true
    printf 'ram_guard: full log: %s\n' "${log}"
  fi
  printf 'ram_guard: EXIT %s\n' "${status}"
  exit "${status}"
}

if [ -n "${log}" ]; then
  log_dir="$(dirname "${log}")"
  [ -d "${log_dir}" ] || mkdir -p "${log_dir}" || { echo "ram_guard: cannot create ${log_dir}" >&2; exit 2; }
  : > "${log}" || { echo "ram_guard: cannot write ${log}" >&2; exit 2; }
fi

# Run the command in its own process group so the whole tree can be signalled.
set -m
if [ -n "${log}" ]; then
  "$@" > "${log}" 2>&1 &
else
  "$@" &
fi
cmd_pid=$!
# The workload keeps its group. Polling commands can stay with the supervisor.
set +m

aborted=0
while kill -0 "$cmd_pid" 2>/dev/null; do
  u="$(used_pct)"
  if [ -n "${u:-}" ] && [ "$u" -ge "$threshold" ]; then
    echo "ram_guard: ABORT — used RAM ${u}% >= threshold ${threshold}%; stopping PID ${cmd_pid}" >&2
    kill -TERM "-${cmd_pid}" 2>/dev/null || kill -TERM "$cmd_pid" 2>/dev/null
    sleep 2
    kill -KILL "-${cmd_pid}" 2>/dev/null || kill -KILL "$cmd_pid" 2>/dev/null
    aborted=1
    break
  fi
  sleep "$interval"
done

if [ "$aborted" -eq 1 ]; then
  wait "$cmd_pid" 2>/dev/null
  report_and_exit 99
fi
wait "$cmd_pid"
report_and_exit $?
