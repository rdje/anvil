#!/usr/bin/env bash
#
# UNGATED-PRACTICE-AUDIT.2 — the control on the census above.
#
# A census that reports 0 is indistinguishable from a predicate that cannot
# fire (DOCTRINE_ENFORCEMENT.md §9; NEGATIVE-CONTROL-HARNESS.1). This proves it
# fires, and it does so with a CONSTRUCTED FIXTURE — decision 0047 rung R1:
# the input is built from nothing, so there is no `match` step that can silently
# no-op the way a sed/perl mutation can.
#
# Three cases, two of which must disagree or the predicate is inert:
#   A  next_action names a leaf whose tree record says `done`      -> STALE
#   B  next_action names a leaf whose tree record says `pending`   -> fresh
#   C  next_action names a leaf that does not exist                -> unresolved
# C is the anti-vacuity leg: without it, "resolved and fresh" would also be
# satisfied by a predicate that silently fails to look the leaf up at all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

classify() {                       # classify <memory-text>
  local mem="$1" leaf tree file status
  leaf="$(printf '%s\n' "${mem}" \
    | grep -m1 -E '^[-*[:space:]]*`?next_action`?[[:space:]]*:' \
    | grep -oE '[A-Z][A-Z0-9-]+\.[0-9][0-9a-z.]*' | head -1)"
  [[ -z "${leaf}" ]] && { echo "unresolved:no-leaf-id"; return; }
  tree="${leaf%%.*}"; file="docs/tasks/${tree}.md"
  [[ -f "${file}" ]] || { echo "unresolved:no-tree-file"; return; }
  status="$(grep -A2 -E "^- ID: \`?${leaf//./\\.}\`?$" "${file}" \
    | grep -m1 -E '^[[:space:]]*Status:' \
    | grep -oE '(proposed|active|pending|in_progress|blocked|done|deferred|superseded)')"
  [[ -z "${status}" ]] && { echo "unresolved:no-leaf-record"; return; }
  case "${status}" in
    done|superseded) echo "STALE:${leaf}:${status}" ;;
    *)               echo "fresh:${leaf}:${status}" ;;
  esac
}

pass=0; fail=0
check() {                          # check <label> <want-prefix> <got>
  if [[ "$3" == "$2"* ]]; then printf 'PASS  %-46s %s\n' "$1" "$3"; pass=$((pass+1))
  else printf 'FAIL  %-46s want=%s* got=%s\n' "$1" "$2" "$3"; fail=$((fail+1)); fi
}

# A — a leaf this repository records as `done` (UNGATED-PRACTICE-AUDIT.4).
check "A names a done leaf => must fire" "STALE" \
  "$(classify '- next_action: **ONE action** — `UNGATED-PRACTICE-AUDIT.4`: treat the cleanup half.')"

# B — a leaf this repository records as `pending` (UNGATED-PRACTICE-AUDIT.5).
check "B names a pending leaf => must stay silent" "fresh" \
  "$(classify '- next_action: **ONE action** — `UNGATED-PRACTICE-AUDIT.5`: measure the class.')"

# C — anti-vacuity: a leaf id that does not exist must NOT read as fresh.
check "C names a nonexistent leaf => unresolved" "unresolved" \
  "$(classify '- next_action: `UNGATED-PRACTICE-AUDIT.99`: a leaf that was never written.')"

printf '\n%s passed, %s failed\n' "${pass}" "${fail}"
printf 'control_pointer_staleness: EXIT %s\n' "$(( fail > 0 ? 1 : 0 ))"
exit $(( fail > 0 ? 1 : 0 ))
