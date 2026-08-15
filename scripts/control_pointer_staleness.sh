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
#
# THE "CONSTRUCTED FIXTURE" CLAIM ABOVE WAS ONLY HALF TRUE, and the half that was
# not is what made this control go RED (`CLAIM-VERIFICATION-ADOPTION.1c`). The
# `next_action` TEXT is constructed from nothing, so rung R1 holds for it — but the
# leaf STATUS each row asserts against is read from the live task trees, and rows A
# and B named two specific leaves. `UNGATED-PRACTICE-AUDIT.5` was `pending` when this
# was written and is `done` now, so row B — *a pending leaf must stay silent* — was
# asserting against a leaf that had closed, and failed for a reason that has nothing
# to do with the predicate. A fixture whose PREMISE is a moving fact about the tree is
# pinned, however constructed its input is.
#
# The repair is to DERIVE both subjects from the trees on every run: the first `done`
# leaf and the first `pending` leaf in sorted order. Neither can go stale, and the
# derivation is floored — a corpus with no leaf of either status exits 2 (BROKEN)
# rather than quietly reporting a pass.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

# The extractor is REUSED, never forked (`feedback_full_factorization`):
# `frontier_integrity.parse` is the repository's one reader of a node record.
read -r DONE_LEAF PENDING_LEAF GHOST_LEAF <<<"$(python3 - <<'PY'
import os, sys
sys.path.insert(0, "scripts")
import frontier_integrity as fi

nodes = {}
for path in fi.tree_files():
    for nid, rec in fi.parse(path)[0].items():
        nodes.setdefault(nid, rec.get("Status", ""))


def first(status):
    """Deterministic: sorted order, and only ids `classify()` can also resolve —
    it derives the tree file from the id up to the FIRST dot."""
    for nid in sorted(nodes):
        if nodes[nid] != status or "." not in nid:
            continue
        if not os.path.isfile(os.path.join("docs/tasks", nid.split(".")[0] + ".md")):
            continue
        return nid
    return ""


done, pending = first("done"), first("pending")
ghost = ""
if pending:
    cand = pending.split(".")[0] + ".99999"
    ghost = cand if cand not in nodes else ""
# A MISSING SUBJECT IS PRINTED AS `-`, NEVER AS AN EMPTY FIELD: `read` splits on
# whitespace, so an empty first value would silently SHIFT the other two into the
# wrong variables and the guard below would fire for the wrong reason — which is
# exactly what the control on this repair observed before this line existed.
print(done or "-", pending or "-", ghost or "-")
PY
)"
if [[ "${DONE_LEAF}" == "-" || "${PENDING_LEAF}" == "-" || "${GHOST_LEAF}" == "-" ]]; then
  printf 'control_pointer_staleness: BROKEN — could not derive a subject (done=%s pending=%s ghost=%s);\n' \
    "${DONE_LEAF:-none}" "${PENDING_LEAF:-none}" "${GHOST_LEAF:-none}" >&2
  printf '  a corpus with no leaf of some status makes every row below vacuous.\n' >&2
  exit 2
fi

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

printf 'subjects derived from the live trees: done=%s pending=%s ghost=%s\n\n' \
  "${DONE_LEAF}" "${PENDING_LEAF}" "${GHOST_LEAF}"

# A — whichever leaf this repository currently records as `done`.
check "A names a done leaf => must fire" "STALE" \
  "$(classify "- next_action: **ONE action** — \`${DONE_LEAF}\`: treat the cleanup half.")"

# B — whichever leaf this repository currently records as `pending`.
check "B names a pending leaf => must stay silent" "fresh" \
  "$(classify "- next_action: **ONE action** — \`${PENDING_LEAF}\`: measure the class.")"

# C — anti-vacuity: a leaf id that does not exist must NOT read as fresh.
check "C names a nonexistent leaf => unresolved" "unresolved" \
  "$(classify "- next_action: \`${GHOST_LEAF}\`: a leaf that was never written.")"

printf '\n%s passed, %s failed\n' "${pass}" "${fail}"
printf 'control_pointer_staleness: EXIT %s\n' "$(( fail > 0 ? 1 : 0 ))"
exit $(( fail > 0 ? 1 : 0 ))
