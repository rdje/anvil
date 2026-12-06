#!/usr/bin/env bash
# control_authority_declarations.sh — can `live_doc_inventory.py --authority` fire, and
# does it stay silent on the near-misses? (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2a)
#
# WHY THIS IS A TRACKED SCRIPT AND NOT A TRANSCRIPT. `.4b2a` mints the declaration shape
# for the 14 `maintained_reference` surfaces — the class the doctrine forbids a fixed
# aggregate cap on — and `.4b2b`, `.4b2c`, `.5b`, `.6b` and `.7` all build on it. A claim
# whose only leg is prose in a Verification Log is a claim nobody can re-check, which is
# why UNGATED-PRACTICE-AUDIT.2 had to promote its own census out of `.cache/scratch/` one
# commit after landing it. This one starts here.
#
# IT DISCRIMINATES THE EXIT CODE, AND THAT IS THE POINT OF WRITING IT RATHER THAN CALLING
# `negative_control.sh probe` FOURTEEN TIMES. That helper decides the verdict with
# `[ "$rc" -ne 0 ] && observed="fires"` — so a check that CRASHES (a traceback, exit 2, a
# broken expression) is indistinguishable from a check that correctly reported a breach.
# TOOLBOX.md §6 records that exact conflation costing `control_markdown_tables.sh` four
# PASSes it had not earned, and `.10d` hit it again on an unhandled traceback. So here:
#
#     exit 1  -> the check FIRED (a verdict about the repository)
#     exit 0  -> the check was SILENT
#     other   -> THE CHECK IS BROKEN — never a pass, whichever verdict was expected
#
# The mutation-landed leg (decision 0047's "the experiment never ran") is still
# `negative_control.sh`'s: every row goes through `apply`, which refuses a zero-count
# substitution before any verdict can be read.
#
# Row C2 edits the commit hook. The shared restorer verifies its original bytes
# and mode before the row can report a result.
#
# ROWS C AND C2 ARE THE PAIR `.20` LEFT BEHIND, and they answer two different questions.
# `.4b2a` stored three git-derived tallies in the registry and row C mutated one of them;
# `.20` deleted all three, because a commit tally is a property of history and the commit
# writing it is one of the commits it counts, so it is stale on arrival (`0051`). Row C
# now proves the DELETION is enforced — re-declaring a derived tally fails closed — while
# row C2 proves the GIT WALK behind the reported figures is live, by neutering the pattern
# the residue is measured with. Without C2, deleting the fields would have removed the only
# row that could observe the walk at all.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REG="docs/live-doc-registry.json"
HOOK=".githooks/commit-msg"
ANCHOR="book/src/SUMMARY.md"
CHECK=(python3 scripts/live_doc_inventory.py --authority)
# ------------------------------------------------------------------- DERIVED carrier
# ROW `E` PINNED A LITERAL OWNER ID and went stale the moment `-3.16` repointed 33
# forward-looking owner fields onto their adopted successors — reported by
# `negative_control.sh` as **exit 9, the mutation never landed**, the loud half of the
# `-2.26` class. `-3.34` derives it, on the repair `-3.2` made to
# `control_partition_declarations.sh` and `-3.34` made to the debt control: the row's
# subject is *this declaration, whatever it currently says* rather than *this id*.
reg_get() {
  python3 - "$REG" "$1" "$2" <<'GET'
import json, sys
node = json.load(open(sys.argv[1]))
node = next(r for r in node["surfaces"] if r["surface_id"] == sys.argv[2])
for key in sys.argv[3].split("."):
    node = node[key]
print(node)
GET
}
PP_OWNER="$(reg_get codebase-analysis limits.per_part.owner)"
if [ -z "${PP_OWNER}" ]; then
  echo "control_authority_declarations: BROKEN — the derived carrier came back empty" >&2
  exit 2
fi
LOG="${CONTROL_LOG:-.cache/scratch/control_authority.log}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

# `docs/decisions/` `index_entries` is DERIVED FROM THE REGISTRY, never written here — rows
# G2b/G2f below mutate it, so they need the value the file currently declares, and a literal
# is wrong for the same reason `pinned_git_tally_census.py` exists: this number moves with
# the collection (its own record says so under `observer_effect`), so a pinned copy in a
# control is stale the next time a decision record lands. It has gone stale TWICE — 68 → 70
# at `CLAIM-VERIFICATION-ADOPTION` registration, 70 → 71 when `0071` landed — and both times
# the substitution simply stopped matching, which `negative_control.sh` reports as **exit 9,
# the mutation never landed**: loud, but only to whoever runs the control, and nothing does.
DEC_ENTRIES="$(python3 - "$REG" <<'PY'
import json, sys
reg = json.load(open(sys.argv[1]))
for surface in reg["surfaces"]:
    nav = surface.get("limits", {}).get("navigation", {})
    if nav.get("index") == "docs/decisions/INDEX.md":
        print(nav["index_entries"])
        break
PY
)"
case "$DEC_ENTRIES" in
  ''|*[!0-9]*)
    echo "control_authority_declarations: BROKEN — no numeric index_entries for" \
         "docs/decisions/INDEX.md in $REG (read '$DEC_ENTRIES')" >&2
    exit 2 ;;
esac

# The same treatment for the paged record row G2g mutates, and for the same reason.
KM_DEPTH="$(python3 - "$REG" <<'KMD'
import json, sys
reg = json.load(open(sys.argv[1]))
for surface in reg["surfaces"]:
    nav = surface.get("limits", {}).get("navigation", {})
    if nav.get("index") == "KNOWLEDGE_MAP.md":
        print(nav["index_depth"])
        break
KMD
)"
case "$KM_DEPTH" in
  ''|*[!0-9]*)
    echo "control_authority_declarations: BROKEN — no numeric index_depth for" \
         "KNOWLEDGE_MAP.md in $REG (read '$KM_DEPTH')" >&2
    exit 2 ;;
esac

# ------------------------------------------------------- the PINNED SET's own carriers
# ROWS G4/G5/G6 PINNED THE RATCHET'S OWN NUMBERS, AND A ROW AGAINST A RATCHET CANNOT DO
# THAT. `authority_grandfathered` exists to SHRINK, so every literal taken out of it is
# coupled to the next repair — and `WORK-UNIT-ID-DOMAIN-GAP.1b` made that repair, `17 -> 1`,
# moving the count, the membership digest and the member hash G6 anchored on in one commit.
# All three rows then reported **exit 9, the mutation never landed**: the loud half of the
# `-2.26` class, and loud only to whoever runs the control.
#
# EVERY CARRIER BELOW IS DERIVED FROM THE BLOCK AS IT NOW STANDS, so the next re-pin moves
# the rows with it. `PLUS` is the digest of the same set with the phantom added — computed
# from `digest_input`'s own stated recipe (the 40-character hashes, sorted ascending, each
# followed by one LF) so row G6 keeps satisfying the two pin legs and only the phantom leg
# can speak. `ALT` flips the digest's leading nibble, which is what makes row G5's mutation
# incapable of being a no-op: a fixed replacement digest could in principle equal the live
# one, land zero bytes, and read as a control that correctly did not fire.
GF_PHANTOM="0000000000000000000000000000000000000000"
read -r GF_COUNT GF_DIGEST GF_DIGEST_ALT GF_DIGEST_PLUS GF_MEMBER <<<"$(
  python3 - "$REG" "$GF_PHANTOM" <<'GF'
import hashlib
import json
import sys
reg = json.load(open(sys.argv[1], encoding="utf-8"))
gf = (((reg.get("class_limits") or {}).get("maintained_reference") or {})
      .get("authority_grandfathered") or {})
commits, digest = gf.get("commits") or {}, gf.get("membership_sha256") or ""
if not commits or len(digest) != 64 or not isinstance(gf.get("count"), int):
    raise SystemExit(1)
members = sorted(set(commits) | {sys.argv[2]})
print(gf["count"], digest,
      ("1" if digest[0] == "0" else "0") + digest[1:],
      hashlib.sha256("".join(f"{h}\n" for h in members).encode()).hexdigest(),
      sorted(commits)[0])
GF
)" || true
if ! printf '%s' "${GF_COUNT}" | grep -Eq '^[0-9]+$' \
   || ! printf '%s' "${GF_DIGEST}${GF_DIGEST_ALT}${GF_DIGEST_PLUS}" | grep -Eq '^[0-9a-f]{192}$' \
   || ! printf '%s' "${GF_MEMBER}" | grep -Eq '^[0-9a-f]{40}$'; then
  echo "control_authority_declarations: BROKEN — the grandfathered carriers came back" \
       "as '${GF_COUNT}' / '${GF_DIGEST}' / '${GF_MEMBER}'; the pinned block in $REG is" \
       "not the shape --authority reads, so no row below would mean anything" >&2
  exit 2
fi

# THE ANCHOR IS ASSERTED UNIQUE, IN THE ENGINE THAT WILL APPLY IT. A re-aimed row trades a
# pinned value for a `\d+`, and the failure that trade can introduce is `0047`'s other half:
# the intended site stops matching while a LOOKALIKE absorbs the mutation, so the control
# reads a verdict about bytes it never meant to touch. `negative_control.sh` refuses ZERO
# matches; nothing refuses TWO. This does — with `perl -0777`, never a second regex dialect,
# because a translated pattern is a proxy for the pattern.
anchor_once() {                     # $1 = row id, $2 = file, $3 = the perl pattern
  local n
  n="$(NC_PAT="$3" perl -0777 -ne 'my $c = () = /$ENV{NC_PAT}/gs; print $c' "$2")" || n="?"
  [ "$n" = "1" ] && return 0
  echo "control_authority_declarations: BROKEN — row $1's anchor matches $n site(s) in" \
       "$2, not 1; a mutation that can land on a lookalike proves nothing about either" >&2
  exit 2
}
GF_COUNT_ANCHOR='"count": \d+,(\n\s*)"membership_sha256": "[0-9a-f]{64}",'
GF_DIGEST_ANCHOR='"membership_sha256": "[0-9a-f]{64}"'
anchor_once G4 "$REG" "$GF_COUNT_ANCHOR"
anchor_once G5 "$REG" "$GF_DIGEST_ANCHOR"
anchor_once G6 "$REG" "\"$GF_MEMBER\": \"[^\"]*\""

BOOK_DEPTH="$(reg_get book limits.navigation.index_depth)" || exit 2
if ! [[ "$BOOK_DEPTH" =~ ^[0-9]+$ ]]; then
  echo "control_authority_declarations: BROKEN — the book has no numeric index depth" >&2
  exit 2
fi
BOOK_DEPTH_ANCHOR='("index": "book/src/SUMMARY\.md",[[:space:]]+"index_depth": )'"${BOOK_DEPTH}"','
anchor_once B "$REG" "$BOOK_DEPTH_ANCHOR"

pass=0 fail=0

row() {
  local id="$1" file="$2" subst="$3" want="$4" note="$5" diagnostic="${6:-}"
  local output rc

  if ! bash scripts/negative_control.sh apply "$file" "$subst" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  the mutation never landed (negative_control apply) — %s\n' "$id" "$note"
    fail=$((fail + 1))
    return
  fi

  output="$("${CHECK[@]}" 2>&1)"
  rc=$?
  printf '%s\n' "$output" >>"$LOG"

  if ! bash scripts/negative_control.sh restore "$file" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  could not restore %s. See %s\n' "$id" "$file" "$LOG" >&2
    exit 1
  fi

  local observed
  case "$rc" in
    0) observed="silent" ;;
    1) observed="fires" ;;
    *) observed="BROKEN(exit $rc)" ;;
  esac

  if [ "$observed" != "$want" ]; then
    printf '  %-3s FAIL  expected %s, observed %s — %s\n' "$id" "$want" "$observed" "$note"
    fail=$((fail + 1))
  elif [ -n "$diagnostic" ] && ! grep -Fxq "$diagnostic" <<< "$output"; then
    printf '  %-3s FAIL  expected diagnostic %s. See %s\n' "$id" "$diagnostic" "$LOG"
    fail=$((fail + 1))
  else
    printf '  %-3s PASS  %-7s %s\n' "$id" "$observed" "$note"
    pass=$((pass + 1))
  fi
}

echo "control_authority_declarations: subject = live_doc_inventory.py --authority"
echo "  exit 1 = fired · exit 0 = silent · anything else = the check is broken"
echo

# --- the check reports a CLEAN tree before anything is mutated -------------------------
# The saturated-instrument trap (TOOLBOX.md §7): a control against a check that is already
# failing proves nothing, because it fires whatever you do. Assert silence FIRST.
"${CHECK[@]}" >>"$LOG" 2>&1
base=$?
if [ "$base" -ne 0 ]; then
  echo "  PRE  FAIL  the check is already nonzero (exit $base) on an unmutated tree —"
  echo "             every row below would 'fire' for a reason unrelated to its mutation"
  exit 1
fi
echo "  PRE  PASS  silent  the unmutated tree is clean, so every row below is readable"
echo

echo "declarations that must FIRE — each is a number that drifted from the tree:"
row A "$REG" 's/"entry_hops": 1,/"entry_hops": 4,/' fires \
    "a navigation hop count that no longer matches the link graph"
WRONG_BOOK_DEPTH=$((BOOK_DEPTH + 1))
row B "$REG" "s@${BOOK_DEPTH_ANCHOR}@\${1}${WRONG_BOOK_DEPTH},@" fires \
    "an index depth that no longer matches the book's front door" \
    "live-doc-authority: FAIL: book/src/ declares index_depth $WRONG_BOOK_DEPTH, the tree measures $BOOK_DEPTH"
row C "$REG" 's/"derived_not_declared": "governed_commits/"authorized_commits": 154,\n          "derived_not_declared": "governed_commits/' fires \
    "a DERIVED tally re-declared in the registry — .20 removed all three because a commit"
row C2 "$HOOK" 's/^unit_id=/unit_id_renamed=/m' fires \
    "the git walk is live: neuter the pattern the residue is measured with and 477 of 477"
row D "$REG" 's/"fixed_aggregate_target": "inapplicable",\n        "aggregate_change_authority"/"fixed_aggregate_target": 900000,\n        "aggregate_change_authority"/s' fires \
    "a fixed aggregate NUMBER on the one class the doctrine forbids one on"
row E "$REG" "s/\"owner\": \"\\Q${PP_OWNER}\\E\"/\"owner\": \"LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.999\"/" fires \
    "a pending per-part owner that resolves against no task-tree node"
row F "$REG" 's/"fixed_aggregate_reason": "The doctrine forbids[^"]*"/"fixed_aggregate_reason": ""/' fires \
    "'explicitly inapplicable' left as an omission instead of a statement"
row G "$REG" 's/"index_depth_target": 2,/"index_depth_target": 3,/' fires \
    "the declared class target forked from the script's own derivation"
row G2 "$REG" 's/"index": "docs\/TASK_TREE_INDEX\.md",\n          "index_depth": 2,/"index": "docs\/TASK_TREE.md",\n          "index_depth": 2,/s' fires \
    "the declared index names a file the depth was NOT measured from (.16b2)"

# G2b IS CARRIED BY THE RECORD `-2.4a` JUST MOVED INTO THIS CLASS, and it exists because
# the four navigation legs above had NEVER run on docs/decisions/ before that leaf — which
# is exactly the class of silent loss `0060` §(c) warns a checker-mode migration causes,
# arriving in the direction nobody checks: assertions GAINED are as unproven as assertions
# lost until something fires on them. Move the declared member count by one; the mode
# re-derives it from docs/decisions/INDEX.md on every run and must not follow a declaration.
row G2b "$REG" 's/"index": "docs\/decisions\/INDEX\.md",\n          "index_depth": 1,\n          "fixed_index_depth_target": 2,\n          "index_entries": '"$DEC_ENTRIES"',/"index": "docs\/decisions\/INDEX.md",\n          "index_depth": 1,\n          "fixed_index_depth_target": 2,\n          "index_entries": '"$((DEC_ENTRIES - 1))"',/s' fires \
    "docs/decisions/ declaring an index_entries the tree does not measure"

# G2g — THE PAGED-INDEX RECORD, and the row that proves its FOUR GAINED LEGS are live.
# `docs/knowledge/` entered this class at `-2.4b2` and had never been measured by any of
# them; an assertion GAINED is as unproven as one lost until something fires on it — the
# reasoning G2b already records for the record before it. Its `index_depth` is the field to
# move, because it is the one carrying DECLARED DEBT (3 against a class target of 2), and a
# debt nothing re-derives is a claim rather than a measurement.
#
# DERIVED, NEVER PINNED, for the reason stated above `DEC_ENTRIES`: this number moves the day
# the trie's shape changes, and a literal here goes stale as `exit 9` in a control nothing runs.
row G2g "$REG" \
    's/"index": "KNOWLEDGE_MAP\.md",\n          "index_depth": '"$KM_DEPTH"',/"index": "KNOWLEDGE_MAP.md",\n          "index_depth": '"$((KM_DEPTH - 1))"',/s' \
    fires "docs/knowledge/ declaring an index_depth the tree does not measure"

# THE THIRD FRONT-DOOR SHAPE (`-2.4c`). A `query_contract` door names no member, so this
# class asks it for a RULE instead of a count. Both directions must fire, because the
# failure that matters is a record having it BOTH ways: claiming the shape without the
# bound, or claiming a count the contract cannot produce. G2e is the silent half — the
# same block, edited length-preservingly, must move nothing.
row G2c "$REG" 's/"index_entries": "inapplicable",\n          "index_entries_replaced_by"/"index_entries": 3,\n          "index_entries_replaced_by"/s' fires \
    "a query-contract door declaring a member COUNT the contract does not produce"
row G2d "$REG" 's/"index_entries_replaced_by": "the query contract itself/"index_entries_replaced_by_gone": "the query contract itself/' fires \
    "index_entries 'inapplicable' with nothing named in its place"
row G2e "$REG" 's/"index_entries_authority": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2\.4c, 2026-08-14"/"index_entries_authority_gone": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4c, 2026-08-14"/' fires \
    "an absent bound adopted by the record itself, with no authority"
row G2f "$REG" 's/"index": "docs\/decisions\/INDEX\.md",\n          "index_depth": 1,\n          "fixed_index_depth_target": 2,\n          "index_entries": '"$DEC_ENTRIES"',/"index": "docs\/decisions\/INDEX.md",\n          "index_depth": 1,\n          "fixed_index_depth_target": 2,\n          "index_entries": "inapplicable",/s' fires \
    "an ENUMERATING door borrowing the query-contract shape — the leg must be silent on the other doors"
row G3 "$REG" 's/"status": "derived",\n          "authority": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION\.4b2b/"status": "declared",\n          "authority": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2b/s' fires \
    "'declared' per-part limits naming no reused doctrine — the numeric block is not reuse"

echo
echo "the RECURSIVE-INDEX route (-2.37 ⇒ 0079) — and the FLAT case is the half that matters:"
# THE ROUTE OUT OF THE FIXED DEPTH TARGET IS THE MOST DANGEROUS THING THIS MODE NOW HOLDS,
# because one keystroke separates it from the move `.17` forbids. Four rows hold it shut and
# TWO OF THEM ARE THE FLAT DIRECTION, which is the direction a record would take to escape:
# the eligibility is `index_shape()`'s `paged`, read from the TREE, so a record cannot claim
# the route by declaring it — H2/H3 are what prove that rather than assert it.
row H0 "$REG" 's/"index_depth": '"$KM_DEPTH"',\n          "fixed_index_depth_target": "inapplicable",/"index_depth": '"$KM_DEPTH"',\n          "fixed_index_depth_target": 2,/s' fires \
    "the PAGED record declaring the fixed target — the tree measures it inapplicable"
row H1 "$REG" 's/"index_depth_governed_by":/"index_depth_governed_by_gone":/' fires \
    "an inapplicable depth target naming nothing in its place — the class bounds NAVIGATION DEPTH"
row H1b "$REG" 's/"index_depth_authority": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2\.37/"index_depth_authority_gone": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.37/' fires \
    "an inapplicable target adopted by the record itself, with no authority"
row H2 "$REG" 's/"index": "docs\/decisions\/INDEX\.md",\n          "index_depth": 1,\n          "fixed_index_depth_target": 2,/"index": "docs\/decisions\/INDEX.md",\n          "index_depth": 1,\n          "fixed_index_depth_target": "inapplicable",/s' fires \
    "THE FLAT CASE: a non-paging door claiming the recursive route — the target still binds it"
row H3 "$REG" 's/"index": "book\/src\/SUMMARY\.md",\n          "index_depth": 2,\n          "fixed_index_depth_target": 2,/"index": "book\/src\/SUMMARY.md",\n          "index_depth": 2,\n          "fixed_index_depth_target": 2,\n          "index_depth_governed_by": "a replacement named where nothing was replaced",/s' fires \
    "THE FLAT CASE, second direction: a governing rule named while the fixed target applies"
row H4 "$REG" 's/"index_depth_target_scope": "THE TARGET BINDS[^"]*"/"index_depth_target_scope": ""/' fires \
    "the class scope left as an omission — which shapes a target binds is a statement"

echo
echo "the GRANDFATHERED historical residue — pinned, and it can only shrink (.16b2):"
row G4 "$REG" "s/${GF_COUNT_ANCHOR}/\"count\": $((GF_COUNT + 1)),\${1}\"membership_sha256\": \"$GF_DIGEST\",/s" fires \
    "the pinned entry count forked from the membership it counts"
row G5 "$REG" "s/${GF_DIGEST_ANCHOR}/\"membership_sha256\": \"$GF_DIGEST_ALT\"/" fires \
    "the membership digest edited without the set moving"
# G6 IS A SINGLE-VARIABLE ROW ON PURPOSE. Adding a member moves the count AND the digest,
# so a naive "add one and see it fire" would have fired on the two pin legs and proved
# nothing about the phantom leg — TOOLBOX.md §6's conflation, arriving through the row
# rather than through the exit code. The count and the digest are therefore moved WITH the
# member — to `count + 1` and to the digest of the current membership plus the zero hash,
# both derived above from the block's own `digest_input` recipe — so the pin legs are
# satisfied and only the phantom leg can speak.
#
# THE TWO SUBSTITUTIONS ARE CONJOINED, NOT SEQUENCED, AND THAT IS THE `.2` REPAIR MOST
# WORTH KEEPING. Joined by `;`, perl's `eval` returns only the LAST one's count, so a row
# whose first half stopped matching landed HALF a mutation and still reported success —
# the count and digest would then be stale beside a phantom, three legs would fire, and the
# row would read PASS having proved nothing about the leg it names. `$m1 && $m2` yields a
# count only when BOTH matched, so a half-landed mutation reaches `negative_control.sh` as
# **exit 9, the experiment did not run**, which is what that tool is for.
row G6 "$REG" "\$m1 = (s/${GF_COUNT_ANCHOR}/\"count\": $((GF_COUNT + 1)),\${1}\"membership_sha256\": \"$GF_DIGEST_PLUS\",/s); \$m2 = (s/\"$GF_MEMBER\": \"([^\"]*)\"/\"$GF_PHANTOM\": \"a commit that is not a residue event\",\n          \"$GF_MEMBER\": \"\$1\"/); \$m1 && \$m2" fires \
    "a PHANTOM exemption for a commit whose id resolves — the ratchet runs down only"
# THE TWO NEAR MISSES BESIDE G4/G5/G6, and the half a re-aim is most likely to lose. Both
# sit INSIDE the pinned block, both are length-preserving (TOOLBOX.md §6 — the registry is
# read by byte-sized modes, so a shorter word would let a row report a fire it had not
# earned), and each names a different thing the widened anchors must NOT have made
# load-bearing. G4b: the digest RECIPE is prose — the mode implements `digest_input`, it
# never reads it. G6b: a pinned member's ANNOTATION is outside the digest, which covers the
# 40-character hashes and nothing else, so the row keys on the derived member hash and moves
# a byte of its value.
row G4b "$REG" 's/SHA-256 of that byte string/SHA-256 of this byte string/' silent \
    "the digest recipe beside the pin is prose — the mode implements it, it does not read it"
row G6b "$REG" "s/(\"$GF_MEMBER\": \")2/\${1}3/" silent \
    "a pinned member's annotation is not in the digest — digest_input covers hashes, only hashes"
row G7 "$REG" 's/"owner": "WORK-UNIT-ID-DOMAIN-GAP\.1",/"owner": "WORK-UNIT-ID-DOMAIN-GAP.999",/' fires \
    "a standing exemption whose owner resolves against no task-tree node"
row G8 "$REG" 's/"reason": "A HISTORICAL FACT[^"]*"/"reason": ""/' fires \
    "an unexplained exemption — the escape hatch the pin exists to close"
# THE NOTE CARRIES NO TALLY, AND IT USED TO. It read "the 13 live residue events return",
# which `.1b`'s `17 -> 1` repair falsified while the row itself kept passing — a pinned
# number in a row's OUTPUT is the same staleness class as a pinned number in its mutation,
# minus the `exit 9` that makes the mutation's version loud (`pinned_git_tally_census.py`).
row G9 "$REG" 's/"authority_grandfathered": \{/"authority_grandfathered_gone": {/' fires \
    "DOCTRINE_ENFORCEMENT.md §9: delete the subject and the pinned residue returns unforgiven"

echo
echo "the ANCHOR leg — the target is re-derived, never trusted:"
row H "$ANCHOR" 's/^  - \[API Reference/- [API Reference/mg' fires \
    "the anchor index flattened: the target must FAIL, not follow it upward"

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — delete the subject and re-run:"
row J "$REG" 's/"limits":/"limits_deleted":/g' fires \
    "every limits block removed — 15 records go UNMEASURED, not compliant"
row K "$REG" 's/"class_limits":/"class_limits_deleted":/' fires \
    "the whole class policy block removed"

echo
echo "count floors — a broken extractor must fail, never pass vacuously:"
row L "$REG" 's/"maintained_reference"/"maintained_reference_gone"/g' fires \
    "0 records in the class: the registry read is broken, not the repository"
row M "$ANCHOR" 's/^# Summary/# Summary of the book/m' silent \
    "an anchor edit that changes no heading level moves no derived target"

echo
echo "the half that matters more — a near miss must stay SILENT:"
row N "$REG" 's/a limit on nothing/a bound on nothing/' silent \
    "a length-preserving prose edit moves no declared number"
row P "$REG" 's/"why_pending": "A monolith has no parts/"why_pending": "A monolith has no piece/' silent \
    "rationale prose is not a declaration"
# LENGTH-PRESERVING BY NECESSITY, not by tidiness (TOOLBOX.md §6): the registry is read by
# byte-sized modes, so a shorter word is a change any size leg can fire on and the row would
# report "the control fired" having proved only that the file got smaller.
row Q "$REG" 's/A constant says how deep the index may be/A constant says how deep the index can be/' silent \
    "the governing RULE's prose is rationale — moving a word must not move a verdict"

echo
echo "control_authority_declarations: ${pass} passed, ${fail} failed  (full log: $LOG)"
[ "$fail" -eq 0 ] || exit 1
