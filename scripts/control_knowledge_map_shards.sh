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
# a private directory under `.cache/scratch/` with its own fact cards and bundle copy.
# The bundle's filesystem scan reads this fixture without Git repository discovery.
#
# THE EXIT CODE IS DISCRIMINATED, never merely tested for nonzero: `1` is a breach, `0` is
# silent, anything else is THE CHECK IS BROKEN. `TOOLBOX.md` §6 records what conflating
# those two cost another control — four PASSes it had not earned, on a bash syntax error.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$ROOT/.cache/scratch" || exit 2
FIXTURE_ROOT=$(mktemp -d "$ROOT/.cache/scratch/km-shard-control.XXXXXXXX") || exit 2
trap 'rm -rf -- "$FIXTURE_ROOT"' EXIT
SANDBOX="$FIXTURE_ROOT/fixture"
pass=0; fail=0

run_bundle() (
  cd "$SANDBOX" || exit 2
  unset GIT_DIR GIT_WORK_TREE GIT_COMMON_DIR GIT_INDEX_FILE
  unset KM_OUTPUT KM_SHARD_DIR KM_SCAN_DIRS KM_SHARD_BOUND KM_TITLE
  export GIT_CEILING_DIRECTORIES="$FIXTURE_ROOT"
  if git -C knowledge-map/scripts rev-parse --show-toplevel >/dev/null 2>&1; then
    printf 'BROKEN knowledge-map fixture still resolves a Git root\n' >&2
    exit 2
  fi
  bash "knowledge-map/scripts/$1"
)

regen() {
  local out
  if ! out=$(run_bundle gen_knowledge_map.sh 2>&1); then
    printf '%s\n' "$out" >&2
    exit 2
  fi
}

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
#
# THE SILENT ROWS MOVED 1,500 -> 2,500 WHEN THE BOUND'S SUBJECT WIDENED, and that is recorded
# rather than quietly re-tuned. Check 4 used to measure the root SECTION and now measures the
# root FILE, which is ~450 B larger because the generated header counts — so the same fixture
# that passed at 1,500 legitimately failed. Raising it restores the headroom the rows were
# written with; it does not weaken anything, and row J still fires at 700 on the same file.
# The distinction worth keeping: a control's parameter may follow its subject, never its
# verdict.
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
    } > "$SANDBOX/facts/fact-$i.md"
  done
  regen
}

check() { run_bundle check_knowledge_map.sh >"$SANDBOX/.out" 2>&1; echo $?; }

SHARDS="$SANDBOX/KNOWLEDGE_MAP-shards"

# ---------------------------------------------------------------- the rows
printf 'control_knowledge_map_shards: constructed fixture under .cache/scratch/\n\n'

# A — THE UNMUTATED FIXTURE MUST BE SILENT FIRST. `TOOLBOX.md` §7's saturated-instrument
# trap: a check already firing would make every row below meaningless.
build_fixture 2500 12 4
nsh=$(find "$SHARDS" -name '*.md' 2>/dev/null | wc -l | tr -d ' ')
row A silent "$(check)" "the freshly generated fixture is in sync ($nsh shard(s))"
if [ "${nsh:-0}" -lt 2 ]; then
  printf '  --   FAIL  the fixture emitted %s shard(s); a set control needs a SET\n' "$nsh"
  fail=$((fail + 1))
fi

# B — A HAND-EDITED SHARD. The commonest way a derived artifact goes wrong is somebody
# editing it, and before this leaf the shards did not exist for anyone to edit.
victim="$(find "$SHARDS" -name '*.md' | LC_ALL=C sort | head -1)"
printf '\n- "hand written row" -> [x](../facts/fact-1.md)\n' >> "$victim"
row B fires "$(check)" "a hand-edited shard is OUT OF SYNC"
grep -q 'OUT OF SYNC' "$SANDBOX/.out" || { printf '  B2   FAIL  fired without naming the shard\n'; fail=$((fail+1)); }

# C — A DELETED SHARD (direction 1: the generator emits it, the tree lacks it).
build_fixture 2500 12 4
rm -f "$(find "$SHARDS" -name '*.md' | LC_ALL=C sort | head -1)"
row C fires "$(check)" "a DELETED shard is missing from the tree"
grep -q 'missing shard' "$SANDBOX/.out" || { printf '  C2   FAIL  fired without naming it missing\n'; fail=$((fail+1)); }

# D — A STALE SHARD (direction 2: the tree carries it, the generator does not emit it).
# THE ROW A ONE-SIDED COMPARISON PASSES. Without it the whole both-directions claim is
# untested, and a boundary change would silently leave its predecessors behind.
build_fixture 2500 12 4
cp "$(find "$SHARDS" -name '*.md' | LC_ALL=C sort | head -1)" "$SHARDS/left-behind.md"
row D fires "$(check)" "a STALE shard the generator no longer emits"
grep -q 'stale shard' "$SANDBOX/.out" || { printf '  D2   FAIL  fired without naming it stale\n'; fail=$((fail+1)); }

# E — the map itself, which is the assertion that existed before this leaf and must survive.
build_fixture 2500 12 4
printf '\n- "hand written" -> [x](facts/fact-1.md)\n' >> "$SANDBOX/KNOWLEDGE_MAP.md"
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
build_fixture 2500 12 4
printf 'notes\n' > "$SANDBOX/scratch-note.md"
row H silent "$(check)" "an unrelated file beside the map is not a stale shard"

# I — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): with no facts at all the sync
# assertions are vacuously satisfiable, so the floor must fire instead of reporting OK.
build_fixture 2500 12 4
rm -f "$SANDBOX"/facts/*.md
row I fires "$(check)" "no facts at all ⇒ the vacuity floor fires, not a clean report"
grep -q 'no question keys' "$SANDBOX/.out" || { printf '  I2   FAIL  fired without naming the floor\n'; fail=$((fail+1)); }
# I3 — CHECK 5's OWN FLOOR IS REACHABLE, and it is only reachable jointly. A fact missing an
# `id` already fails check 1, so there is no tree with facts and no ids; the one input that
# empties check 5's subject is the one that empties check 3's, and this row proves BOTH
# floors speak rather than assuming the second from the first.
grep -q 'examined 0 fact ids' "$SANDBOX/.out" \
  || { printf '  I3   FAIL  the resolution-rule vacuity floor stayed silent on an empty set\n'; fail=$((fail+1)); }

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
grep -q 'KNOWLEDGE_MAP.md is .* over the' "$SANDBOX/.out" \
  || { printf '  J2   FAIL  fired for some other reason than the root map file\n'; fail=$((fail+1)); }
grep -q 'per-shard bound' "$SANDBOX/.out" \
  && { printf '  J3   FAIL  a shard was over the bound too; the row does not isolate the index\n'; fail=$((fail+1)); }

# --------------------------------------------------- check 5: the id -> path RESOLUTION RULE
# These rows exist because removing the `Facts (by id)` catalog removed a STORED table, and
# a table gives uniqueness for FREE while a rule does not. Every one of them was silent
# before check 5 landed, which is what makes them a control and not a restatement.
#
# A NOTE ON THE FIXTURE ITSELF, recorded because it was found rather than designed: it wrote
# `facts/f$i.md` carrying `id: fact-$i`, so its own cards violated the convention the whole
# bundle rests on, and check 5 fired on the UNMUTATED fixture the moment it was written.
# The fixture was wrong and the check was right. A fixture that cannot satisfy the standard
# it replays is not a neutral background.
add_card() {  # add_card <basename-without-.md> <id> [extra-answer-suffix]
  { printf -- '---\nid: %s\ntitle: T\ndate: 2026-01-01\nevidence: "constructed"\n' "$2"
    printf 'answers:\n  - "how do i reach %s%s"\n---\n\nBody.\n' "$2" "${3:-}"
  } > "$SANDBOX/facts/$1.md"
}

# REGENERATE AFTER ADDING CARDS, OR EVERY ROW BELOW FIRES ON STALENESS INSTEAD. Found by
# row M, the one row here expected to be SILENT: adding a card leaves the committed map out
# of sync, so check 3 fires and check 5 is never reached. The three FIRING rows passed
# anyway — which is the point worth keeping. **A row that expects a failure cannot tell you
# it fired for the wrong reason; only its silent sibling can.** That is why M exists, and it
# earned its place before this control ever ran green.
# K — TOTAL. An id that matches no basename at all: the rule has no answer for it, and
# before the catalog was removed the catalog WAS the answer.
build_fixture 2500 12 4
add_card "unrelated-name" "an-id-matching-nothing"
regen
row K fires "$(check)" "an id matching NO filename ⇒ the rule is not total"
grep -q 'resolves to NO file' "$SANDBOX/.out" \
  || { printf '  K2   FAIL  fired without naming the totality failure\n'; fail=$((fail+1)); }

# L — INJECTIVE. Two files end `-shared-tail.md` and neither is `shared-tail.md`, so the
# suffix branch matches both and nothing separates them. This is the defect a stored table
# structurally could not have.
build_fixture 2500 12 4
add_card "alpha-shared-tail" "shared-tail"
add_card "beta-shared-tail" "beta-shared-tail" " beta"
regen
row L fires "$(check)" "an id matching TWO filenames ⇒ the rule is not injective"
grep -q 'is not injective' "$SANDBOX/.out" \
  || { printf '  L2   FAIL  fired without naming the injectivity failure\n'; fail=$((fail+1)); }

# M — PRECEDENCE, AND THIS IS THE LOAD-BEARING NEAR MISS. Same nesting as row L, except the
# short id now HAS its own exact file. The real repository is in exactly this state
# (`mux-if-emit` beside `case-mux-if-emit` and `casez-mux-if-emit`), so a check that
# consulted both branches at once would fire on a compliant tree — the cry-wolf failure that
# gets a gate deleted. L and M differ by one file and must give opposite verdicts.
build_fixture 2500 12 4
add_card "shared-tail" "shared-tail"
add_card "alpha-shared-tail" "alpha-shared-tail" " alpha"
add_card "beta-shared-tail" "beta-shared-tail" " beta"
regen
row M silent "$(check)" "an id that is a hyphen-suffix of others but HAS its own file is fine"

# N — THE THIRD CLAUSE, which (i)+(ii) do not imply. The scan dir holds a NON-FACT `.md`
# whose basename ends in a fact's id, so the rule resolves uniquely — to the wrong file. A
# stored table could not land here; only a rule can.
build_fixture 2500 12 4
add_card "real" "lands-elsewhere"
printf 'not a fact, no front matter at all\n' > "$SANDBOX/facts/decoy-lands-elsewhere.md"
regen
row N fires "$(check)" "a rule resolving uniquely to a NON-FACT file is caught"
grep -q 'but its own file is' "$SANDBOX/.out" \
  || { printf '  N2   FAIL  fired without naming the wrong-file failure\n'; fail=$((fail+1)); }

# O — AND THE WHOLE OF CHECK 5 MUST BE SILENT ON A COMPLIANT TREE, stated as its own row
# rather than inferred from row A, so that "these five rows can fire" is not mistaken for
# "this check fires". The fixture is regenerated clean and the OK line must name the count.
build_fixture 2500 12 4
row O silent "$(check)" "a compliant fixture passes check 5 and the OK line reports the count"
grep -q 'id(s) resolve uniquely' "$SANDBOX/.out" \
  || { printf '  O2   FAIL  the OK line does not report how many ids were examined\n'; fail=$((fail+1)); }

# P — Complete a second comparison while the first is paused at regeneration.
# This interleaving is deterministic and uses the same workspace and fact set.
bundle="$SANDBOX/knowledge-map/scripts"
mv "$bundle/gen_knowledge_map.sh" "$bundle/gen-original.sh" || exit 2
cat > "$bundle/gen_knowledge_map.sh" <<'SH'
#!/usr/bin/env bash
if [[ ${KM_OVERLAP_FIRST:-} == yes ]]; then
  (
    unset KM_OVERLAP_FIRST KM_OUTPUT KM_SHARD_DIR
    bash "${BASH_SOURCE[0]%/*}/check_knowledge_map.sh"
  ) || exit 2
fi
exec bash "${BASH_SOURCE[0]%/*}/gen-original.sh"
SH
row P silent "$(KM_OVERLAP_FIRST=yes check)" "overlapping comparisons finish independently"
scratch="$SANDBOX/.cache/scratch"
if [[ ! -d "$scratch" || -n $(find "$scratch" -mindepth 1 -print) ]]; then
  printf '  P2   FAIL  expected an empty scratch parent after both comparisons\n'
  fail=$((fail+1))
fi

printf '\ncontrol_knowledge_map_shards: %s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ] || exit 1
