#!/usr/bin/env bash
# replay_declaration_health.sh — was a DECLARATION red at a commit, and did the gate say so?
#
# `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60` / `-3.64`. The registry's declaration
# re-derivations (`live_doc_inventory.py --authority` and friends) were, until `-3.60`, run by
# nothing: the driver invokes only the paths its `DOCTRINES` array names, and no inventory mode
# was among them. The question that then matters is HOW LONG a declaration stayed wrong while the
# gate stayed green — and that is answerable only by replaying both at every landed commit.
#
# THIS INSTRUMENT EXISTS BECAUSE ITS ANSWER WAS PUBLISHED BEFORE IT WAS RUN. `-3.52` reported the
# red run from a SAMPLE of registry-touching revisions (7) as if it were the population (12), and
# `-3.60` reported *"all twelve doctrines passed on every one"* as an INFERENCE from the pre-commit
# hook having let those commits land. `-3.64` replayed both and the figures held — but a figure
# whose producer lives in scratch cannot be re-derived by a reader, which is TOOLBOX.md §9's rule
# and `UNGATED-PRACTICE-AUDIT.2`'s precedent. So it is tracked.
#
# NOT A GATE, and it could not be one: it checks out historical revisions, so it is neither cheap
# nor a property of the working tree. `DOCTRINE_ENFORCEMENT.md` §4(3)'s determinism holds — the
# same range gives the same table — but §4(4)'s *mutates nothing* does not, since a worktree is
# created and removed per revision. Read-only with respect to tracked content, and every worktree
# is removed whether or not the replay succeeds.
#
# USAGE
#   scripts/replay_declaration_health.sh <rev-range> [mode ...]
#   scripts/replay_declaration_health.sh 5b03ad16~1..f947dda8
#   scripts/replay_declaration_health.sh HEAD~40..HEAD --partitions --operations
#
# Default modes are the six `check_live_doc_containment.py` leg `D` delegates to. The driver's own
# verdict is always taken, because the finding is the PAIR: a declaration red while the gate is
# green is the class; a declaration red while the gate is red is simply a caught breach.
#
# EXIT STATUS
#   0  the replay ran (rows may show any verdict — the table is the product, not the exit code)
#   1  usage error
#   2  a floor: the range resolved to no commits, or a worktree could not be created
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

RANGE="${1:-}"
if [ -z "${RANGE}" ]; then
  echo "usage: scripts/replay_declaration_health.sh <rev-range> [mode ...]" >&2
  exit 1
fi
shift
MODES=("$@")
[ ${#MODES[@]} -eq 0 ] && MODES=(--classify --axis-liveness --debt --authority --partitions --operations)

REVS=$(git log --format=%H "${RANGE}" 2>/dev/null | sed '1!G;h;$!d')
if [ -z "${REVS}" ]; then
  echo "replay-declaration-health: FLOOR: '${RANGE}' resolved to no commits" >&2
  exit 2
fi

WORK="${ROOT}/.cache/replay-declaration-health"
mkdir -p "${WORK}"
cleanup() { git worktree prune >/dev/null 2>&1 || true; }
trap cleanup EXIT

printf 'replay-declaration-health: %s — %s commit(s), modes: %s\n' \
  "${RANGE}" "$(printf '%s\n' "${REVS}" | wc -l | tr -d ' ')" "${MODES[*]}"
printf '%-10s %-7s' REV DRIVER
for m in "${MODES[@]}"; do printf ' %-14s' "${m#--}"; done
printf '  %s\n' SUBJECT

for rev in ${REVS}; do
  wt="${WORK}/wt-${rev}"
  if ! git worktree add -q --detach "${wt}" "${rev}" 2>/dev/null; then
    echo "replay-declaration-health: FLOOR: could not create a worktree at ${rev}" >&2
    exit 2
  fi
  ( cd "${wt}" && bash scripts/check_doctrines.sh >/dev/null 2>&1 ); driver=$?
  printf '%-10s %-7s' "${rev:0:8}" "${driver}"
  for m in "${MODES[@]}"; do
    ( cd "${wt}" && python3 scripts/live_doc_inventory.py "${m}" >/dev/null 2>&1 ); printf ' %-14s' "$?"
  done
  printf '  %s\n' "$(git log -1 --format=%s "${rev}" | cut -c1-46)"
  git worktree remove --force "${wt}" >/dev/null 2>&1
done

echo
echo "READ THE PAIR, NEVER A COLUMN. A declaration red beside a GREEN driver is the class -3.60"
echo "closed: the gate could not see it. Red beside a RED driver is a caught breach and is the"
echo "system working. A mode absent at an old revision exits nonzero for that reason and not for"
echo "a drift -- the modes were added over time, so a range predating one reads red throughout."
