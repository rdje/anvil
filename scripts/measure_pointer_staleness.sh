#!/usr/bin/env bash
#
# UNGATED-PRACTICE-AUDIT.2 — candidate 2 (obligation 9: MEMORY-ARCH is
# "gate-observed but blind" — it asserts four field NAMES exist and never that
# their content is fresh).
#
# THE QUESTION. Before deciding whether to BUILD a freshness check, measure
# whether a derivable staleness predicate would ever have fired. Over-gating is
# a defect (this tree's Non-Goals) and a gate that never fires is 0033 test (2).
#
# THIS IS THE THIRD PREDICATE. The first two are kept in the record because
# their disagreement is the finding:
#   v1  leaf id from the next_action line, status from the `- ID:` block
#         -> 0 STALE / 184 resolved.
#   v2  v1 + join a RELATIVE `.2` to the tree in active_work_unit
#         -> 3 STALE / 26 DANGLING / 210 resolved.  BOTH WRONG:
#       * the 3 STALE are PROSE MENTIONS. next_action legitimately reads
#         "pick the next tree — NEGATIVE-CONTROL-HARNESS closed at .3 ...",
#         and a first-leaf-shaped-token scan takes an id that is being
#         discussed, not named as the action.
#       * the 26 DANGLING are leaves that DO exist — as Current Frontier rows —
#         but carry no `- ID:` record block, so v2 looked in one of the two
#         places a leaf is legitimately written.
#
# v3 fixes both: the id must be the first BACKTICKED token in next_action (the
# repo's own convention for naming the action, as distinct from prose about
# other leaves), and status is resolved from the `- ID:` record OR the Current
# Frontier table.
#
# Deterministic: reads git history only, mutates nothing.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

N="${1:-250}"
stale=0; fresh=0; unresolved=0; noid=0; total=0

field() { printf '%s\n' "$1" | grep -m1 -E "^[-*[:space:]]*\`?$2\`?[[:space:]]*:"; }

while read -r sha; do
  total=$((total + 1))
  mem="$(git show "${sha}:MEMORY.md" 2>/dev/null)" || { noid=$((noid + 1)); continue; }

  na="$(field "${mem}" next_action)"
  awu="$(field "${mem}" active_work_unit)"

  # Strip the field label, then take the FIRST backticked token — the repo's
  # convention for naming the action. Prose mentions of other leaves come later
  # in the sentence and are not the subject.
  body_na="${na#*:}"
  tok="$(printf '%s' "${body_na}" | grep -oE '`[^`]+`' | head -1 | tr -d '`' \
         | grep -oE '^(\*\*)?([A-Z][A-Z0-9-]{2,})?\.?[0-9][0-9a-z.]*|^[A-Z][A-Z0-9-]{2,}\.[0-9][0-9a-z.]*' | head -1)"

  leaf=""
  if [[ "${tok}" == *.* && "${tok}" =~ ^[A-Z] ]]; then
    leaf="${tok}"
  elif [[ "${tok}" == .* ]]; then
    tree="$(printf '%s' "${awu}" | grep -oE '[A-Z][A-Z0-9-]{2,}' | head -1)"
    [[ -n "${tree}" ]] && leaf="${tree}${tok}"
  fi
  [[ -z "${leaf}" ]] && { noid=$((noid + 1)); continue; }

  tree="${leaf%%.*}"
  file="$(git show "${sha}:docs/tasks/${tree}.md" 2>/dev/null)" || { unresolved=$((unresolved + 1)); continue; }
  esc="${leaf//./\\.}"

  # (a) the leaf's own record block
  status="$(printf '%s\n' "${file}" | grep -A2 -E "^- ID: \`?${esc}\`?$" \
    | grep -m1 -E '^[[:space:]]*Status:' \
    | grep -oE '(proposed|active|pending|in_progress|blocked|done|deferred|superseded)')"

  # (b) failing that, the Current Frontier table row
  if [[ -z "${status}" ]]; then
    status="$(printf '%s\n' "${file}" | grep -m1 -E "^\|[^|]*\| *\`?${esc}\`? *\|" \
      | grep -oE '(proposed|active|pending|in_progress|blocked|done|deferred|superseded)' | head -1)"
  fi

  [[ -z "${status}" ]] && { unresolved=$((unresolved + 1)); continue; }

  if [[ "${status}" == "done" || "${status}" == "superseded" ]]; then
    stale=$((stale + 1))
    printf 'STALE  %s  next_action=%s  status=%s\n' "$(git log -1 --format=%h "${sha}")" "${leaf}" "${status}"
  else
    fresh=$((fresh + 1))
  fi
done < <(git rev-list -n "${N}" HEAD)

printf '\n--- v3 pointer-staleness census over the newest %s commits ---\n' "${total}"
printf 'resolved to a leaf status : %s\n' "$((stale + fresh))"
printf '  fresh (not done)        : %s\n' "${fresh}"
printf '  STALE (already done)    : %s\n' "${stale}"
printf 'leaf named but no status found anywhere in its tree : %s\n' "${unresolved}"
printf 'next_action names no backticked leaf id             : %s\n' "${noid}"
printf 'measure_pointer_staleness: EXIT 0\n'
