#!/usr/bin/env bash
# control_operation_declarations.sh — can `live_doc_inventory.py --operations` fire, and
# does it stay silent on the near-misses? (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2c)
#
# WHY THIS IS A TRACKED SCRIPT AND NOT A TRANSCRIPT. `.4b2c` mints the last four limits
# blocks in the registry and records seven requirements UNMET with named owners, which
# `.5b`, `.6b`, `.7`, `.9`, `.19` and `.21` all build on. A claim whose only leg is prose
# in a Verification Log is a claim nobody can re-check — TOOLBOX.md §9's rule, and the one
# `UNGATED-PRACTICE-AUDIT.2` learned by promoting its own census out of `.cache/scratch/`
# one commit after landing it. Third sibling of
# `scripts/control_authority_declarations.sh` and `scripts/control_partition_declarations.sh`,
# deliberately built to the same shape rather than to a new one.
#
# IT DISCRIMINATES THE EXIT CODE, for the reason those controls record:
# `negative_control.sh probe` decides with `[ "$rc" -ne 0 ] && observed="fires"`, so a
# CRASH reads as a verdict. TOOLBOX.md §6 measures that conflation costing
# `control_markdown_tables.sh` four PASSes it had not earned, and `.10d` hit it again on an
# unhandled traceback. So here:
#
#     exit 1  -> the check FIRED (a verdict about the declarations)
#     exit 0  -> the check was SILENT
#     other   -> THE CHECK IS BROKEN — never a pass, whichever verdict was expected
#
# The mutation-landed leg (decision 0047's "the experiment never ran") stays
# `negative_control.sh`'s: every row goes through `apply`, which refuses a zero-count
# substitution before any verdict can be read.
#
# ROWS M AND V MUTATE AN EXECUTABLE AND REPAIR ITS MODE BY HAND. `scripts/check_doctrines.sh`
# is the driver every gate runs, and `negative_control.sh restore` reports "verified
# byte-identical to the backup" while silently dropping the executable bit — `.4a` measured
# it, `NEGATIVE-CONTROL-MODE-FIDELITY.1` owns it, and `.4b2a` hit it live on
# `.githooks/commit-msg`. Leaving it here would disarm the doctrine driver itself. Until
# that tree lands, a control that mutates an executable repairs the mode and says so.
#
# THREE ROWS MUTATE A FILE THAT IS NOT THE REGISTRY, AND THAT IS THE POINT OF THEM. The
# doctrine body (N, U), the driver (M, V) and the read contract (P) are the three
# authorities this mode reads rather than copies; a row against each is what proves the
# reading is real. A control that only ever edits the registry proves the registry is
# parsed and nothing more.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REG="docs/live-doc-registry.json"
DOCTRINE="LIVE_DOCUMENT_SIZE_CONTAINMENT.md"
DRIVER="scripts/check_doctrines.sh"
CONTRACT="SESSION_BOOTSTRAP.md"
CHECK=(python3 scripts/live_doc_inventory.py --operations)
LOG="${CONTROL_LOG:-.cache/scratch/control_operations.log}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

# ------------------------------------------------------------------- DERIVED carriers
# ROWS A AND E PINNED TWO LITERALS OUT OF ONE DECLARATION AND BOTH WENT STALE IN THE SAME
# COMMIT. `WORK-UNIT-ID-DOMAIN-GAP.1a` re-measured `KNOWLEDGE_MAP.md`'s answer-key p90
# from 14 to 13, which moved `multiplicand` AND its dependent `health_target.bytes`
# (`1 x 13 x 384 = 4,992`), so `"multiplicand": 14,` and `"bytes": 5376` matched nothing.
# `negative_control.sh` reported both as **exit 9, the mutation never landed** — the loud
# half of the `-2.26` class, and loud only to whoever runs the control.
#
# THE REPAIR IS ROW J'S, APPLIED TO A VALUE INSTEAD OF AN OWNER: the row's subject is
# *this declaration, whatever it currently says* rather than *this number*. Both rows now
# MATCH on the FIELD — `\d+` for every value, field names for every anchor, and no prose —
# so no future re-measurement can unmatch them; and both take their REPLACEMENT from what
# the registry currently declares, so the mutation can never silently become a no-op
# either. That second half matters as much as the first: a row whose replacement equals
# the live value lands zero bytes and reads as a control that did not fire.
#
# THE DERIVATION IS FLOORED (`0047`, and TOOLBOX.md §6's exit-code discrimination): an
# empty or non-numeric read is reported as a BROKEN derivation and never as a silent pass.
km_per_fact() {                     # $1 = registry path, $2 = key under root_view.per_fact
  python3 - "$1" "$2" <<'PY'
import json
import sys
reg = json.load(open(sys.argv[1], encoding="utf-8"))
rec = next((r for r in reg.get("surfaces", []) if r.get("surface_id") == "knowledge-map"),
           None)
blk = (((rec or {}).get("limits") or {}).get("containment") or {}).get("root_view") or {}
node = blk.get("per_fact") or {}
for key in sys.argv[2].split("."):
    if not isinstance(node, dict) or key not in node:
        raise SystemExit(1)
    node = node[key]
print(node)
PY
}
KM_MULTIPLICAND="$(km_per_fact "$REG" multiplicand)" || KM_MULTIPLICAND=""
KM_TARGET_BYTES="$(km_per_fact "$REG" health_target.bytes)" || KM_TARGET_BYTES=""
for pair in "multiplicand:$KM_MULTIPLICAND" "health_target.bytes:$KM_TARGET_BYTES"; do
  case "${pair#*:}" in
    ''|*[!0-9]*)
      echo "control_operation_declarations: BROKEN — no numeric ${pair%%:*} under the" \
           "knowledge-map surface's root_view.per_fact in $REG (read '${pair#*:}')" >&2
      exit 2 ;;
  esac
done

# THE ANCHOR IS ASSERTED UNIQUE, IN THE ENGINE THAT WILL APPLY IT. A re-aimed row trades a
# pinned value for a `\d+`, and the failure that trade can introduce is `0047`'s other half:
# the intended site stops matching while a LOOKALIKE absorbs the mutation, so the control
# reads a verdict about bytes it never meant to touch. `negative_control.sh` refuses ZERO
# matches; nothing refuses TWO. This does — with `perl -0777`, never a second regex dialect,
# because a translated pattern is a proxy for the pattern (`control_commit_msg_pattern.py`'s
# reason for carrying two carriers per row). A `health_target` block alone would fail it:
# 32 records carry one.
anchor_once() {                     # $1 = row id, $2 = file, $3 = the perl pattern
  local n
  n="$(NC_PAT="$3" perl -0777 -ne 'my $c = () = /$ENV{NC_PAT}/gs; print $c' "$2")" || n="?"
  [ "$n" = "1" ] && return 0
  echo "control_operation_declarations: BROKEN — row $1's anchor matches $n site(s) in" \
       "$2, not 1; a mutation that can land on a lookalike proves nothing about either" >&2
  exit 2
}
A_ANCHOR='("multiplicand_source": "measured",\n\s*"multiplicand_derivation": "[^"]*",\n\s*"health_target": \{\n\s*"lines": \d+,\n\s*"bytes": )\d+'
E_ANCHOR='"multiplicand": \d+,(\n\s*"multiplicand_source": "measured",)'
anchor_once A "$REG" "$A_ANCHOR"
anchor_once E "$REG" "$E_ANCHOR"

pass=0 fail=0

row() {
  local id="$1" file="$2" subst="$3" want="$4" note="$5"

  if ! bash scripts/negative_control.sh apply "$file" "$subst" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  the mutation never landed (negative_control apply) — %s\n' "$id" "$note"
    fail=$((fail + 1))
    return
  fi

  "${CHECK[@]}" >>"$LOG" 2>&1
  local rc=$?

  bash scripts/negative_control.sh restore "$file" >>"$LOG" 2>&1 || true
  # See the header: restore is byte-faithful and mode-blind.
  [ "$file" = "$DRIVER" ] && chmod 755 "$DRIVER"

  local observed
  case "$rc" in
    0) observed="silent" ;;
    1) observed="fires" ;;
    *) observed="BROKEN(exit $rc)" ;;
  esac

  if [ "$observed" = "$want" ]; then
    printf '  %-3s PASS  %-7s %s\n' "$id" "$observed" "$note"
    pass=$((pass + 1))
  else
    printf '  %-3s FAIL  expected %s, observed %s — %s\n' "$id" "$want" "$observed" "$note"
    fail=$((fail + 1))
  fi
}

echo "control_operation_declarations: subject = live_doc_inventory.py --operations"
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

echo "the DERIVED arithmetic — an extent may be unmet while its UNIT is fully derived:"
# THE ANCHOR SPANS `multiplicand_source` -> `health_target.bytes` BECAUSE A `health_target`
# BLOCK ALONE IS NOT UNIQUE — 32 records carry one, and a row that mutated the wrong one
# would land on bytes it says nothing about, which `0047` calls worse than not landing at
# all. The perturbation is `+2 x 384`, the reviewed content line this target is built from,
# so the mutated number is the same SHAPE as the real one and only the arithmetic can speak.
row A "$REG" "s/${A_ANCHOR}/\${1}$((KM_TARGET_BYTES + 768))/s" fires \
    "a per-fact root-view target that no longer follows from 1 line x the measured p90 x 384 B"
row B "$REG" 's/"implied_density_bytes_per_line": 384\.0/"implied_density_bytes_per_line": 300.0/' fires \
    "an implied density that no longer divides out of the declared pair"

echo
echo "the FROZEN debt ceiling — RE-DERIVED from its basis here, not merely shape-checked:"
row C "$REG" 's/"bytes": 159744/"bytes": 160768/' fires \
    "a debt ceiling edited away from what its own frozen basis re-derives"
row D "$REG" 's/"quantum_bytes": 6489/"quantum_bytes": 7489/' fires \
    "the frozen basis moved and the ceiling did not follow — the leg a shape check misses"

echo
echo "the MEASURED multiplicand — re-measured, never trusted:"
# `/g` IS GONE WITH THE LITERAL. It was there because `"multiplicand": 14,` was a bare
# value that could in principle repeat; the anchor below is the FIELD PAIR, which occurs
# once — 19 records declare a `multiplicand`, exactly one declares it `measured` — so a
# global flag would only widen the blast radius without widening the assertion.
row E "$REG" "s/${E_ANCHOR}/\"multiplicand\": $((KM_MULTIPLICAND + 8)),\${1}/s" fires \
    "a p90 keys-per-fact declaration drifted from the fact set (.4b1's provisional_input)"
row F "$REG" 's/"multiplicand_measure": "answer_keys_p90"/"multiplicand_measure": "answer_keys_p95"/' fires \
    "a measured multiplicand naming a measurement this mode cannot re-run"
# THE NEAR MISS BESIDE A AND E, and the half a re-aim is most likely to lose. Both anchors
# now SPAN `multiplicand_derivation` — A crosses it with `[^"]*`, E sits one field from it —
# so this row proves the widening made that prose ADDRESSABLE and not LOAD-BEARING: a word
# swap inside the very field must move no verdict. LENGTH-PRESERVING BY NECESSITY
# (TOOLBOX.md §6): the registry is read by byte-sized modes, so a shorter word would let the
# row report a fire it had not earned.
row E2 "$REG" 's/keys per fact over the fact set/keys per fact atop the fact set/' silent \
    "the prose the re-aimed anchors span is rationale — moving a word must not move a verdict"

echo
echo "the CONSTANTS are READ from README.md's landed .4b1 record, shared with --partitions:"
row G "$REG" 's/"reviewed_row_bytes": 384,/"reviewed_row_bytes": 512,/' fires \
    "the reviewed content line forked from README.md's landed max-line target"
row H "$REG" 's/"milestones": "inapplicable"/"milestones": {"warning": 1}/g' fires \
    "milestones minted on classes relieved by an OPERATION, never by stopping an append"

echo
echo "an UNMET requirement is a finding only when it names an operation and an owner:"
# J/K WENT STALE AT `-2.4b` AND AGAIN AT `-2.6a` — THREE TIMES ON ONE CAUSE, so row J's
# carrier is now DERIVED rather than named, which is the durable repair the previous note only
# pointed at. History: the carriers were `KNOWLEDGE_MAP.md`'s `unmet` root_view/shards
# requirements; `-2.5b2` met both, so the owner id `.21` left the registry and
# `negative_control.sh` reported `exit 9`, THE MUTATION NEVER LANDED, rather than a false verdict
# — the LOUD half of `-2.26`'s class, and the only reason it was noticed. They were repointed at
# `docs/TASK_TREE_INDEX.md`'s `.24`, and `-2.6a` then repointed that owner to `-2.6b` while
# ruling the sharding (decision `0080`), breaking row J a third time in the same way.
#
# THE CARRIER IS NOW READ FROM THE REGISTRY: whichever requirement is currently `unmet` supplies
# it, so a leaf that meets one, repoints one or mints one cannot make this row unrunnable. The
# derivation is FLOORED — an empty result is reported as a broken derivation and never as a
# silent pass — because a carrier that resolves to nothing would make the substitution match
# everything or nothing, and both read as a verdict (`0047`, and TOOLBOX.md §6's exit-code
# discrimination). `-2.26` still owns the SWEEP for this class across the whole suite; this is
# one row's repair, in the commit that broke it, on `-2.37`'s precedent.
unmet_operation_prefix() {          # $1 = registry path; an escaped, quote-free prefix
  python3 - "$1" <<'PY'
import json
import re
import sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
for rec in d.get("surfaces", []):
    for blk in (((rec.get("limits") or {}).get("containment")) or {}).values():
        if (isinstance(blk, dict) and blk.get("status") == "unmet"
                and blk.get("bounding_operation")):
            head = blk["bounding_operation"][:40]
            if '"' in head or "\\" in head:
                continue
            print(re.escape(head))
            raise SystemExit(0)
raise SystemExit(1)
PY
}

unmet_owner() {                     # $1 = registry path, so the floor is provable on a copy
  python3 - "$1" <<'PY'
import json
import sys
d = json.load(open(sys.argv[1], encoding="utf-8"))
for rec in d.get("surfaces", []):
    for blk in (((rec.get("limits") or {}).get("containment")) or {}).values():
        if isinstance(blk, dict) and blk.get("status") == "unmet" and blk.get("owner"):
            print(blk["owner"])
            raise SystemExit(0)
raise SystemExit(1)
PY
}
J_OWNER="$(unmet_owner "$REG")" || J_OWNER=""
if [ -z "$J_OWNER" ]; then
  printf '  %-3s FAIL  the carrier derivation found no `unmet` owner in %s — the DERIVATION is broken, not the registry\n' \
    J "$REG"
  fail=$((fail + 1))
else
  row J "$REG" "s/${J_OWNER}/${J_OWNER}-nonesuch/g" fires \
      "unmet deferred to an owner that resolves against no task-tree node"
fi
# ROW K'S CARRIER IS DERIVED TOO, AND IT WENT STALE IN THE COMMIT THAT MET ITS SUBJECT.
# It named the literal `SHARD THE GENERATED INDEX`, which was `docs/TASK_TREE_INDEX.md`'s
# `unmet` bounding_operation -- and `-2.6b2` emitted the shards, so that requirement became
# `derived` and the string left the registry. `negative_control.sh` reported it the loud way
# (exit 9, THE MUTATION NEVER LANDED), which is `-2.26`'s class working; the durable repair is
# row J's, one commit earlier: read the carrier from whichever requirement is CURRENTLY unmet.
#
# `-2.6b2`'s acceptance asked for a CONSTRUCTED fixture instead. A derived carrier is taken
# here as strictly stronger, and the deviation is RECORDED rather than quiet: a fixture would
# need `--operations` to accept a non-canonical registry path, which is a knob that lets a
# checker read something other than the authority, and the derivation removes the staleness
# class outright -- which is what the fixture was asked for.
#
# THE PREFIX IS ESCAPED AND LENGTH-BOUNDED, and the derivation REFUSES a text carrying a quote
# or a backslash: the substitution's `[^"]*` tail would stop early on one, and a mutation that
# lands on the wrong bytes is worse than one that does not land at all (`0047`).
K_PREFIX="$(unmet_operation_prefix "$REG")" || K_PREFIX=""
if [ -z "$K_PREFIX" ]; then
  printf '  %-3s FAIL  no usable `unmet` bounding_operation to carry row K — the DERIVATION is broken, not the registry\n' K
  fail=$((fail + 1))
else
  row K "$REG" "s/\"bounding_operation\": \"${K_PREFIX}[^\"]*\"/\"bounding_operation\": \"\"/" fires \
      "'unmet' left as an omission instead of a named missing operation"
fi

echo
echo "REUSE-BY-NAME must resolve, and the driver is READ rather than hardcoded:"
row L "$REG" 's/"check": "KNOWLEDGE-MAP"/"check": "KNOWLEDGE-MAPS"/g' fires \
    "a reused check that is registered in no driver entry — a dangling promise"
row M "$DRIVER" 's/\n  "ARCHIVE-RETRIEVAL\|/\n  "ARCHIVE-RETRIEVED|/' fires \
    "the driver stopped registering a check the registry reuses by name"

echo
echo "the ANCHOR is re-read from the doctrine, and a moved sentence FAILS rather than following:"
row N "$DOCTRINE" 's/bounded index, and an archive transition/bounded index, plus an archive transition/' fires \
    "the doctrine's own containment cell moved; the requirement list must be re-derived"

echo
echo "a SEALED record may carry identity bounds and never a growth budget:"
row P "$REG" 's/"growth_limits": "inapplicable",/"growth_limits": "inapplicable", "health_target": {"lines": 1},/g' fires \
    "a health target on an archive_terminal — a unit that could grow would not be sealed"
row Q "$CONTRACT" 's/\| `COMMIT\.md` \| every commit executes it \|/| `docs\/archive\/changes-md.md` | every commit executes it |/' fires \
    "an archive_terminal promoted into a MANDATORY read tier by the read contract"

echo
echo "SILENCE is the breach this shape exists to catch:"
row R "$REG" 's/"immutable_segments": \{/"immutable_segments_removed": {/' fires \
    "a class requirement left unanswered — and an unlisted one invented in its place"

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — delete the subject and re-run:"
row S "$REG" 's/"kind": "operation_bounded"/"kind": "operation_bounded_deleted"/g' fires \
    "every operation_bounded limits block disowned — 4 records go UNMEASURED, not compliant"
row T "$REG" 's/"rolling_ledger": \{\n      "authority"/"rolling_ledger_gone": {\n      "authority"/' fires \
    "one class policy block removed, taking its requirement list with it"

echo
echo "count floors — a broken extractor must fail, never pass vacuously:"
row U "$DOCTRINE" 's/^\| `rolling_ledger`/| rolling_ledger/m' fires \
    "the anchor extractor finds no row for a class in use: broken parser, not a drift"
row V "$DRIVER" 's/\n  "([A-Z])/\n  #"$1/g' fires \
    "0 doctrine ids parsed from the driver: the registry extractor is broken"
# W REPOINTED AT `-2.4b`, AND ITS FIRST REPOINT WAS STILL WRONG -- BOTH HALVES OF `-2.26`'s
# CLASS IN ONE ROW. `-2.5b2` gave this selector TWO carriers (`file`+`section` for a small map
# that keeps its rows inline, `dir` for the shard set). Breaking the section string first
# reported `exit 9` (the LOUD half: the old `Questions → fact` text was gone); repointing it to
# the new section name then applied cleanly and the mode stayed SILENT (the QUIET half: that
# carrier now yields ZERO rows, because the row predicate is the generator's grammar
# `- "question" -> …` and a trie index entry is not one). The carrier that actually produces
# every row today is `dir`, so that is what a "selector matches nothing" row must break.
row W "$REG" 's/"dir": "KNOWLEDGE_MAP-shards"/"dir": "KNOWLEDGE_MAP-nothing"/' fires \
    "a part selector that matches nothing: the selector is broken, not the repository"

echo
echo "the half that matters more — a near miss must stay SILENT:"
row X "$REG" 's/MEASURED, not suspected/OBSERVED, not suspected/' silent \
    "a length-preserving prose edit moves no declared number"
row Y "$DOCTRINE" 's/Overwrite semantics, no embedded chronology/Overwrite semantics, no embedded chronicles/' silent \
    "a containment cell for a class this mode does NOT govern is not its anchor"
row Z "$REG" 's/"reviewed_survivor": "README\.md"/"reviewed_survivor": "README.md "/' fires \
    "the shared constants block forked — --operations reads it too, so it fails here as well"

echo
echo "control_operation_declarations: ${pass} passed, ${fail} failed  (full log: $LOG)"
[ "$fail" -eq 0 ] || exit 1
