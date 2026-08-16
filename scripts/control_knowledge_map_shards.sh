#!/usr/bin/env bash
# control_knowledge_map_shards.sh — can KNOWLEDGE-MAP's set-wide derive-and-diff FIRE, and
# does it stay SILENT on every near miss?
#
# `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b2`. When the Knowledge Map became a bounded
# root index over a trie of shards, the gate's subject went from ONE file to a SET — and a
# check that still compared one file would leave every shard ungated while reporting the
# same reassuring line. This control is what makes that claim re-checkable.
#
# THE TWO DIRECTIONS ARE THE POINT. `MISSING` (the generator emits a shard the tree lacks)
# is the direction anyone would write. `STALE` (the tree carries a shard the generator no
# longer emits) is the one a one-sided diff cannot see — and it is not hypothetical: the
# split is a pure recomputation, so adding a fact can split a node, MOVE a file, and leave
# the old path behind. Rows C and D hold both.
#
# CONSTRUCTED FIXTURE, RUNG R1 ([`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md)):
# a throwaway git repository under `.cache/` with its own fact cards and its own bundle
# copy, so there is no substitution to mis-apply and `negative_control.sh`'s *the mutation
# never landed* (exit 9) cannot occur. The real repository is never touched.
#
# THE EXIT CODE IS DISCRIMINATED, never merely tested for nonzero: `1` is a breach, `0` is
# silent, anything else is THE CHECK IS BROKEN. `TOOLBOX.md` §6 records what conflating
# those two cost another control — four PASSes it had not earned, on a bash syntax error.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$ROOT/.cache/scratch/km-shard-control"
pass=0; fail=0

row() {  # row <id> <expected: fires|silent|broken> <observed-rc> <description>
  local id="$1" want="$2" rc="$3" desc="$4" got
  case "$rc" in
    0) got=silent ;;
    1) got=fires ;;
    *) got=broken ;;
  esac
  if [ "$got" = "$want" ]; then
    printf '  %-4s PASS  %-8s %s\n' "$id" "$got" "$desc"; pass=$((pass + 1))
  else
    printf '  %-4s FAIL  want %-6s got %-6s (rc %s)  %s\n' "$id" "$want" "$got" "$rc" "$desc"
    fail=$((fail + 1))
  fi
}

# ---------------------------------------------------------------- the fixture
# `bound` is a swept parameter rather than a constant: a fixture at the production 32,768 B
# would need hundreds of cards to shard at all, and a control whose subject never appears
# proves nothing. The DESIGN is what is under test, not the number.
build_fixture() {  # build_fixture <bound> <n-facts> <answers-per-fact> [question-padding]
  local bound="$1" n="$2" k="$3" pad="${4:-}"
  rm -rf "$SANDBOX"
  mkdir -p "$SANDBOX/facts" "$SANDBOX/knowledge-map/scripts"
  cp "$ROOT/knowledge-map/scripts/gen_knowledge_map.sh" \
     "$ROOT/knowledge-map/scripts/check_knowledge_map.sh" \
     "$ROOT/knowledge-map/scripts/knowledge_map.conf" "$SANDBOX/knowledge-map/scripts/"
  chmod +x "$SANDBOX/knowledge-map/scripts/"*.sh
  {
    printf ': "${KM_SCAN_DIRS:=facts}"\n'
    printf ': "${KM_SHARD_BOUND:=%s}"\n' "$bound"
  } > "$SANDBOX/.knowledge_map.conf"
  local i j
  for i in $(seq 1 "$n"); do
    {
      printf -- '---\n'
      printf 'id: fact-%s\n' "$i"
      printf 'title: Fact %s\n' "$i"
      printf 'date: 2026-01-01\n'
      printf 'evidence: "constructed"\n'
      printf 'answers:\n'
      for j in $(seq 1 "$k"); do
        printf '  - "how do i reach topic %s in case %s%s"\n' "$i" "$j" "$pad"
      done
      printf -- '---\n\nBody.\n'
    } > "$SANDBOX/facts/f$i.md"
  done
  ( cd "$SANDBOX" && git init -q . && git add -A && \
    git -c user.email=c@x -c user.name=c commit -qm "fixture" ) >/dev/null 2>&1
  ( cd "$SANDBOX" && bash knowledge-map/scripts/gen_knowledge_map.sh ) >/dev/null 2>&1
}

check() { ( cd "$SANDBOX" && bash knowledge-map/scripts/check_knowledge_map.sh ) \
            >"$SANDBOX/.out" 2>&1; echo $?; }

SHARDS="$SANDBOX/KNOWLEDGE_MAP-shards"

# ---------------------------------------------------------------- the rows
printf 'control_knowledge_map_shards: constructed fixture under .cache/scratch/\n\n'

# A — THE UNMUTATED FIXTURE MUST BE SILENT FIRST. `TOOLBOX.md` §7's saturated-instrument
# trap: a check already firing would make every row below meaningless.
build_fixture 1500 12 4
nsh=$(find "$SHARDS" -name '*.md' 2>/dev/null | wc -l | tr -d ' ')
row A silent "$(check)" "the freshly generated fixture is in sync ($nsh shard(s))"
if [ "${nsh:-0}" -lt 2 ]; then
  printf '  --   FAIL  the fixture emitted %s shard(s); a set control needs a SET\n' "$nsh"
  fail=$((fail + 1))
fi

# B — A HAND-EDITED SHARD. The commonest way a derived artifact goes wrong is somebody
# editing it, and before this leaf the shards did not exist for anyone to edit.
victim="$(find "$SHARDS" -name '*.md' | LC_ALL=C sort | head -1)"
printf '\n- "hand written row" -> [x](../facts/f1.md)\n' >> "$victim"
row B fires "$(check)" "a hand-edited shard is OUT OF SYNC"
grep -q 'OUT OF SYNC' "$SANDBOX/.out" || { printf '  B2   FAIL  fired without naming the shard\n'; fail=$((fail+1)); }

# C — A DELETED SHARD (direction 1: the generator emits it, the tree lacks it).
build_fixture 1500 12 4
rm -f "$(find "$SHARDS" -name '*.md' | LC_ALL=C sort | head -1)"
row C fires "$(check)" "a DELETED shard is missing from the tree"
grep -q 'missing shard' "$SANDBOX/.out" || { printf '  C2   FAIL  fired without naming it missing\n'; fail=$((fail+1)); }

# D — A STALE SHARD (direction 2: the tree carries it, the generator does not emit it).
# THE ROW A ONE-SIDED COMPARISON PASSES. Without it the whole both-directions claim is
# untested, and a boundary change would silently leave its predecessors behind.
build_fixture 1500 12 4
cp "$(find "$SHARDS" -name '*.md' | LC_ALL=C sort | head -1)" "$SHARDS/left-behind.md"
row D fires "$(check)" "a STALE shard the generator no longer emits"
grep -q 'stale shard' "$SANDBOX/.out" || { printf '  D2   FAIL  fired without naming it stale\n'; fail=$((fail+1)); }

# E — the map itself, which is the assertion that existed before this leaf and must survive.
build_fixture 1500 12 4
printf '\n- "hand written" -> [x](facts/f1.md)\n' >> "$SANDBOX/KNOWLEDGE_MAP.md"
row E fires "$(check)" "a hand-edited ROOT MAP is still caught"

# F — THE BOUND, over ACTUAL BYTES. One row wider than the bound is a leaf that cannot be
# split, so the generator emits a file over the limit and check 4 must say so. This is the
# only row that tests the bound rather than the diff.
build_fixture 200 3 1 "$(printf 'x%.0s' $(seq 1 400))"
row F fires "$(check)" "an emitted shard wider than the bound is reported"
grep -q 'over the .* per-shard bound' "$SANDBOX/.out" || { printf '  F2   FAIL  fired for another reason\n'; fail=$((fail+1)); }

# G — THE NEAR MISS THAT MUST STAY SILENT. A small fact set keeps the whole question index
# inside one bounded root view, so NO shard directory is emitted at all — the shape the
# bundle had before this leaf, and the one a fresh adopter still gets. A check that
# demanded a shard set would break every small repository replaying this standard.
build_fixture 32768 2 2
row G silent "$(check)" "a map small enough to need no shards is in sync, with none"
[ -d "$SHARDS" ] && { printf '  G2   FAIL  an unsharded map still emitted a shard directory\n'; fail=$((fail+1)); }
grep -q '## Questions → fact' "$SANDBOX/KNOWLEDGE_MAP.md" \
  || { printf '  G3   FAIL  the unsharded root view lost its original heading\n'; fail=$((fail+1)); }

# H — and the SECOND near miss: an untracked, unrelated file in the shard directory's
# parent must not read as a stale shard. The comparison is scoped to the emitted set.
build_fixture 1500 12 4
printf 'notes\n' > "$SANDBOX/scratch-note.md"
row H silent "$(check)" "an unrelated file beside the map is not a stale shard"

# I — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): with no facts at all the sync
# assertions are vacuously satisfiable, so the floor must fire instead of reporting OK.
build_fixture 1500 12 4
rm -f "$SANDBOX"/facts/*.md
row I fires "$(check)" "no facts at all ⇒ the vacuity floor fires, not a clean report"
grep -q 'no question keys' "$SANDBOX/.out" || { printf '  I2   FAIL  fired without naming the floor\n'; fail=$((fail+1)); }

# J — THE RESIDUE, PINNED EXECUTABLY RATHER THAN DESCRIBED. The split operation divides a
# node whose ROWS exceed the bound; an INDEX node's size is a function of how many children
# it has, and the generator does not paginate one. So a fanout wide enough for the rendered
# index to exceed the bound produces an over-bound file — and the check must SAY SO rather
# than let it through. This row is why that limit is a stated fact with an owner
# (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3`) instead of a claim nobody tested: the
# same 12 facts that are silent at 1,500 B fire at 700 B, on the ROOT INDEX and not on any
# shard. Live headroom when this was written: 3,281 B of 32,768 across 45 entries.
build_fixture 700 12 4
row J fires "$(check)" "an index node too wide for the bound is REPORTED, not emitted quietly"
grep -q 'root index is .* over the' "$SANDBOX/.out" \
  || { printf '  J2   FAIL  fired for some other reason than the root index\n'; fail=$((fail+1)); }
grep -q 'per-shard bound' "$SANDBOX/.out" \
  && { printf '  J3   FAIL  a shard was over the bound too; the row does not isolate the index\n'; fail=$((fail+1)); }

rm -rf "$SANDBOX"
printf '\ncontrol_knowledge_map_shards: %s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ] || exit 1
