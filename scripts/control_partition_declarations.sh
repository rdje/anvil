#!/usr/bin/env bash
# control_partition_declarations.sh — can `live_doc_inventory.py --partitions` fire, and
# does it stay silent on the near-misses? (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2b)
#
# WHY THIS IS A TRACKED SCRIPT AND NOT A TRANSCRIPT. `.4b2b` mints the per-part,
# file-count and aggregate declarations for the 5 `partitioned_canonical` surfaces, and
# `.5b`, `.6b`, `.7`, `.16b` and `.19` all build on them. A claim whose only leg is prose
# in a Verification Log is a claim nobody can re-check — the rule TOOLBOX.md §9 states and
# that `UNGATED-PRACTICE-AUDIT.2` had to learn by promoting its own census out of
# `.cache/scratch/` one commit after landing it. Sibling of
# `scripts/control_authority_declarations.sh`, deliberately built to the same shape rather
# than to a new one.
#
# IT DISCRIMINATES THE EXIT CODE, for the reason that control records: `negative_control.sh
# probe` decides with `[ "$rc" -ne 0 ] && observed="fires"`, so a CRASH reads as a verdict.
# TOOLBOX.md §6 measures that conflation costing `control_markdown_tables.sh` four PASSes
# it had not earned, and `.10d` hit it again on an unhandled traceback. So here:
#
#     exit 1  -> the check FIRED (a verdict about the repository)
#     exit 0  -> the check was SILENT
#     other   -> THE CHECK IS BROKEN — never a pass, whichever verdict was expected
#
# The mutation-landed leg (decision 0047's "the experiment never ran") stays
# `negative_control.sh`'s: every row goes through `apply`, which refuses a zero-count
# substitution before any verdict can be read.
#
# NO ROW HERE MUTATES AN EXECUTABLE, so the mode-fidelity repair
# `control_authority_declarations.sh` carries (`NEGATIVE-CONTROL-MODE-FIDELITY.1`) has
# nothing to bite on — stated rather than left for a reader to notice its absence.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REG="docs/live-doc-registry.json"
CHECK=(python3 scripts/live_doc_inventory.py --partitions)

# ------------------------------------------------------------------- DERIVED carriers
# ROWS A, B, E AND V1 USED TO PIN LITERALS, and the note above row A already recorded what
# that cost: the per-part multiplicand is a p90 over the TREE COUNT, so registering or
# rolling over a task tree re-prices it, and the target, the implied density and the
# unreachability bound all follow. It moved at `-2.1`, again when `CLAIM-VERIFICATION-ADOPTION`
# was registered, and a third time at `-3.1` — each time taking all four rows with it and
# each time reported as `negative_control.sh`'s **exit 9, the mutation never landed**.
#
# That note prescribed the durable repair and `-3.2` performs it: DERIVE the carrier, so a
# row's subject is *this declaration, whatever it currently says* rather than *this number*.
# The mutated value is then a delta from the derived one, which cannot collide with it.
reg_get() {
  python3 - "$REG" "$1" <<'GET'
import json, sys
node = json.load(open(sys.argv[1]))
node = next(r for r in node["surfaces"] if r["surface_id"] == "task-trees")
for key in sys.argv[2].split("."):
    node = node[key]
print(node)
GET
}
PP_LINES="$(reg_get limits.per_part.health_target.lines)"
PP_BYTES="$(reg_get limits.per_part.health_target.bytes)"
PP_DENSITY="$(reg_get limits.per_part.implied_density_bytes_per_line)"
PP_MULT="$(reg_get limits.per_part.multiplicand)"
PP_BOUND="$(reg_get limits.per_part.unreachable_for_floored_parts.derivation_upper_bound_bytes)"
PP_DENSITY_RE="${PP_DENSITY/./\\.}"
LOG="${CONTROL_LOG:-.cache/scratch/control_partitions.log}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

# ---------------------------------------------------------------- constructed carrier
# ROWS J, K AND K4 HOLD A PREDICATE ABOUT AN `unmet` COLLECTION LIMIT, and as of `-2.4b2`
# the repository has none: `docs/knowledge/` was the last one, and its migration to
# `maintained_reference` took those rows' carriers with it — reported by
# `negative_control.sh` as **exit 9, the mutation never landed**, which is the loud half of
# the `-2.26` class rather than a false verdict.
#
# THE NOTE ABOVE ROW K PREDICTED THIS AND PRESCRIBED THE REPAIR: move to a CONSTRUCTED
# carrier (`0047` rung R1), never delete — "the predicate they hold does not stop mattering
# just because nothing currently violates it." So the fixture below re-creates the
# pre-migration shape of that one record and the three rows mutate THAT, through the
# `LIVE_DOC_REGISTRY` seam. They are now independent of whether the live tree still happens
# to contain a violation, which is what makes them a control rather than a coincidence.
FIXTURE=".cache/scratch/partition-carrier-registry.json"
mkdir -p "$(dirname "$FIXTURE")"
python3 - "$REG" "$FIXTURE" <<'FIX'
import json, sys
reg = json.load(open(sys.argv[1]))
for s in reg["surfaces"]:
    if s["path"] != "docs/knowledge/":
        continue
    lim = s["limits"]
    s["lifecycle"] = "partitioned_canonical"
    lim["kind"] = "partitioned"
    for k in ("fixed_aggregate_target", "aggregate_change_authority", "navigation"):
        lim.pop(k, None)
    lim["per_part"].pop("status", None)
    lim["file_count"] = {
        "unit": "files", "status": "unmet",
        "bounding_operation": "an archive transition for `status: superseded` / `status: deprecated` cards",
        "operation_exists": False,
        "owner": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.19",
        "derivation": "CONSTRUCTED CARRIER for control rows J/K/K4 — the pre-migration shape, so the predicate survives its own leaf succeeding. It cannot supply a budget.",
    }
    lim["aggregate"] = {
        "status": "unmet",
        "derivation": "file_count x per_part.bytes; underivable while file_count is unmet.",
        "bounding_operation": "the same superseded-card archive transition",
        "owner": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.19",
    }
json.dump(reg, open(sys.argv[2], "w"), indent=2, ensure_ascii=False)
FIX
if [ ! -s "$FIXTURE" ]; then
  echo "control_partition_declarations: BROKEN — the constructed carrier was not built" >&2
  exit 2
fi
CHECK_FIXTURE=(env "LIVE_DOC_REGISTRY=$FIXTURE" python3 scripts/live_doc_inventory.py --partitions)

pass=0 fail=0

# `frow` is `row` with the check pointed at the constructed carrier — same discrimination,
# same mutation-landed leg, different subject file.
frow() { CARRIER_CHECK=1 row "$@"; }

row() {
  local id="$1" file="$2" subst="$3" want="$4" note="$5"

  if ! bash scripts/negative_control.sh apply "$file" "$subst" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  the mutation never landed (negative_control apply) — %s\n' "$id" "$note"
    fail=$((fail + 1))
    return
  fi

  if [ "${CARRIER_CHECK:-0}" = 1 ]; then
    "${CHECK_FIXTURE[@]}" >>"$LOG" 2>&1
  else
    "${CHECK[@]}" >>"$LOG" 2>&1
  fi
  local rc=$?

  bash scripts/negative_control.sh restore "$file" >>"$LOG" 2>&1 || true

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

echo "control_partition_declarations: subject = live_doc_inventory.py --partitions"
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

echo "the PER-PART arithmetic — a declared number that stops reproducing:"
# ANCHORED ON THE LINE AXIS, not on the byte value alone: the target is a FUNCTION of the
# measured multiplicand, and byte values of that magnitude ALSO appear as SESSION_BOOTSTRAP.md's
# ceiling. A substitution that matches two records mutates a surface the row does not name.
#
# THIS ROW'S CARRIER MOVED THREE TIMES BEFORE IT WAS DERIVED, and the reason is structural
# rather than careless: the multiplicand is a p90 over the tree count, so REGISTERING A TASK
# TREE re-prices it. It went 14 -> 15 at `-2.1`'s rollover (`-2.2` repointed rows A/B), 15 -> 14
# when `CLAIM-VERIFICATION-ADOPTION` was registered, and 14 -> 15 again at `-3.1` — each time
# taking rows A/B/E/V1 with it, and each time reported by `negative_control.sh` as `exit 9`,
# THE MUTATION NEVER LANDED, rather than as a false verdict. That is `-2.26`'s subject: a row
# pinned to a number the repository moves is stale-by-construction.
#
# `-3.2` PERFORMED THE DURABLE REPAIR THIS NOTE HAD ALREADY PRESCRIBED — the carriers are
# derived above and the mutated value is a delta from the derived one — so the fourth move
# will not take these rows with it.
row A "$REG" "s/\"lines\": ${PP_LINES},\n            \"bytes\": ${PP_BYTES},/\"lines\": ${PP_LINES},\n            \"bytes\": $((PP_BYTES + 1024)),/s" fires \
    "a per-part byte target that no longer follows from its own contract inputs"
row B "$REG" "s/\"implied_density_bytes_per_line\": ${PP_DENSITY_RE}/\"implied_density_bytes_per_line\": $(python3 -c "print(round(float('$PP_DENSITY') - 5, 2))")/" fires \
    "an implied density that no longer divides out of the declared pair"
row C "$REG" 's/"contract_sections": 8,/"contract_sections": 9,/' fires \
    "the contract section count moved without the target following it"
row D "$REG" 's/"milestones": "inapplicable"/"milestones": {"warning": 1}/g' fires \
    "per-part milestones minted on a class bounded by PARTITION, not by an append"

echo
echo "the MEASURED multiplicand — re-measured, never trusted:"
row E "$REG" "s/\"multiplicand\": ${PP_MULT},/\"multiplicand\": $((PP_MULT + 15)),/" fires \
    "a p90 nodes-per-tree declaration drifted from the tree (.4b1's provisional_input)"

echo
echo "the CONSTANTS are READ from README.md's landed .4b1 record, never hardcoded here:"
row F "$REG" 's/"reviewed_section_lines": 26,/"reviewed_section_lines": 27,/' fires \
    "the class block forked from the record it derives from (27 x 6 != 156)"
row G "$REG" 's/"reviewed_row_bytes": 384,/"reviewed_row_bytes": 512,/' fires \
    "the reviewed content line forked from README.md's landed max-line target"

echo
echo "FILE COUNT and AGGREGATE — the traps this leaf exists to hold:"
row H "$REG" 's/"target": 13,/"target": 17,/' fires \
    "the one derived file count moved without its aggregate following it"
frow J "$FIXTURE" 's/"owner": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION\.19"/"owner": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.999"/g' fires \
    "an unmet limit deferred to an owner that resolves against no task-tree node"
# THE CARRIER FOR ROWS K AND K4 MOVES EVERY TIME A RULING IS EXECUTED, and both rows have
# now caught their own staleness TWICE — at `-2.4a` (docs/decisions/ migrated) and at
# `-2.4c` (docs/evidence/ migrated), each time as negative_control.sh `exit 9`, THE
# MUTATION NEVER LANDED, rather than as a false verdict. `docs/knowledge/` is the LAST
# live `unmet` collection: when `-2.4b` lands, these two rows have no live carrier left
# and must move to a CONSTRUCTED one (`0047` rung R1) rather than be deleted — the
# predicate they hold does not stop mattering just because nothing currently violates it.
frow K "$FIXTURE" 's/"bounding_operation": "an archive transition for [^"]*cards"/"bounding_operation": ""/' fires \
    "'unmet' left as an omission instead of a named missing operation"

# THE MAINTAINED-REFERENCE REPLACEMENT (.16b2). The doctrine lets this ONE contract retire
# the fixed aggregate caps, so every way of claiming it without carrying it must fire —
# and the partitioned class must not be able to borrow it.
row K2 "$REG" 's/"replaced_by": "aggregate_change_authority",\n          "authority": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION\.16b2, 2026-08-13",\n          "derivation": "NOT A NUMBER/"authority": "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2, 2026-08-13",\n          "derivation": "NOT A NUMBER/s' fires \
    "an 'inapplicable' limit that names no mechanism replacing it"
row K3 "$REG" 's/"aggregate_change_authority": \{\n          "mechanism": "derived_from_git",\n          "authority_token": "the commit.s own work-unit id: shape-gated by \.githooks\/commit-msg and RESOLVED against a node declared in docs\/tasks\/",\n          "signed_delta": "net byte delta for this surface in that same commit — git log --raw \+ git cat-file --batch-check, the walk scripts\/live_doc_inventory\.py --update-profile already performs",\n          "revision_aware": "BY CONSTRUCTION, not by a rule anyone has to follow: a subject is part of the commit object it names, so the authority is bound to exactly one revision and one delta and cannot be detached from either\. That is what makes stale, inexact, reused and banked authority unrepresentable here rather than merely forbidden\.",\n          "why_this_surface_qualifies_most"/"aggregate_change_authority_gone": {\n          "mechanism": "derived_from_git",\n          "why_this_surface_qualifies_most"/s' fires \
    "the replacement points at an aggregate_change_authority the record does not declare"
frow K4 "$FIXTURE" 's/"status": "unmet",\n(          "bounding_operation": "an archive transition for [^"]*cards")/"status": "inapplicable",\n$1/s' fires \
    "a PARTITIONED collection borrowing the maintained-reference replacement"
row K5 "$REG" 's/"file_count": \{\n          "unit": "files",\n          "status": "inapplicable",/"file_count": {\n          "unit": "files",\n          "status": "unmet",/s' fires \
    "a maintained_reference collection declaring anything but 'inapplicable'"

# THE CLASS<->KIND BINDING, ON THE RECORD `-2.4a` JUST MOVED. K5 above is carried by
# docs/tasks/, the class's first collection; this row is carried by docs/decisions/, its
# second — because a binding proved on one record is proved on the record, not on the rule.
# Flip the lifecycle back and leave the limit kind where it is: the two must not be able to
# disagree, or a record could wear one class's label while borrowing the other's contract.
row K6 "$REG" 's/"surface_id": "decision-records",\n      "path": "docs\/decisions\/",\n      "kind": "collection",\n      "lifecycle": "maintained_reference"/"surface_id": "decision-records",\n      "path": "docs\/decisions\/",\n      "kind": "collection",\n      "lifecycle": "partitioned_canonical"/s' fires \
    "docs/decisions/ wearing partitioned_canonical while its limits stay authority_governed"

# K7 — THE SECOND COLLECTION TO MAKE THE SAME MIGRATION, held the same way. `-2.4b2` moved
# `docs/knowledge/` to `maintained_reference` / `authority_governed`, and `--partitions`
# selects on the PART SELECTOR rather than on the class precisely so that move changes no
# arithmetic — proved by its row being byte-identical across the migration except the two
# status columns the migration is about. This row is the other direction: the label and the
# limits must not be allowed to disagree.
row K7 "$REG" 's/"surface_id": "knowledge-cards",\n      "path": "docs\/knowledge\/",\n      "kind": "collection",\n      "lifecycle": "maintained_reference"/"surface_id": "knowledge-cards",\n      "path": "docs\/knowledge\/",\n      "kind": "collection",\n      "lifecycle": "partitioned_canonical"/s' fires \
    "docs/knowledge/ wearing partitioned_canonical while its limits stay authority_governed"

echo
# A TARGET NO ADMISSIBLE DERIVATION CAN REACH (-2.2, decision 0066). The block declares a
# RULE and a bound; the floored set itself is derived on every run. So every way of
# claiming unreachability without carrying it must fire — including deleting the block,
# which is the §9 test this leg would have failed had presence stayed conditional.
echo "the UNREACHABLE declaration — a rule, a re-derived bound, and no stored set:"
row V1 "$REG" "s/\"derivation_upper_bound_bytes\": ${PP_BOUND},/\"derivation_upper_bound_bytes\": $((PP_BOUND + 3840)),/" fires \
    "the bound forked from lines x max_line_bytes, the two factors it is the product of"
row V2 "$REG" 's/"membership": "derived",/"members": ["docs\/tasks\/SOME-TREE.md"],\n            "membership": "derived",/' fires \
    "the floored set STORED — the shadow .20 already deleted once, re-added"
row V3 "$REG" 's/"floor_authority": "COMMIT\.md step 2/"floor_authority_gone": "COMMIT.md step 2/' fires \
    "the floor named with no authority behind it — an excuse, not a declaration"
row V4 "$REG" 's/"status": "unreachable",/"status": "in_debt",/' fires \
    "unreachability relabelled as debt, which implies an operation that can repay it"
row V5 "$REG" 's/"measured_by": "scripts\/task_part_pressure_probe\.py -- the EVIDENCE FLOOR/"measured_by": "scripts\/no_such_probe.py -- the EVIDENCE FLOOR/' fires \
    "a derived set whose named deriver is not in the tree"
row V6 "$REG" 's/"unreachable_for_floored_parts": \{/"unreachable_for_floored_parts_deleted": {/' fires \
    "DELETE THE SUBJECT (§9): 14 floored parts and no declaration — presence is DERIVED"

echo
echo "MEMBER accounting — an undeclared member is an unbounded one:"
row L "$REG" 's/"other_members": \{\n          "docs\/evidence/"other_members_dropped": {\n          "docs\/evidence/s' fires \
    "a member that is neither part, front door nor declared other_member"
row M "$REG" 's/\n            "docs\/decisions\/INDEX\.md"\n          \]/\n          ]/s' fires \
    "a front door declared a MEMBER while the part selector still matches it"

echo
echo "the FROZEN debt ceiling — it may never ratchet upward:"
row N "$REG" 's/"frozen_at": "2026-08-12",/"frozen_at_removed": "2026-08-12",/g' fires \
    "a debt-sized ceiling with no frozen date"

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — delete the subject and re-run:"
row P "$REG" 's/"kind": "partitioned",/"kind": "partitioned_deleted",/g' fires \
    "every partitioned limits block disowned — 4 records go UNMEASURED, not compliant"
row Q "$REG" 's/"partitioned_canonical": \{\n      "authority"/"partitioned_canonical_deleted": {\n      "authority"/s' fires \
    "the whole class policy block removed"

echo
echo "count floors — a broken extractor must fail, never pass vacuously:"
row R "$REG" 's/"lifecycle": "partitioned_canonical"/"lifecycle": "partitioned_canonical_gone"/g; s/"part_selector": \{/"part_selector_gone": {/g' fires \
    "0 records declare parts: the registry read is broken, not the repository"
# BOTH SELECTED CLASSES ARE DISOWNED IN ONE ROW, and the reason is a defect this leaf
# caught in its own control: since .16b2 the selection is (partitioned_canonical) OR
# (maintained_reference AND a part selector), so renaming the lifecycle alone left
# docs/tasks/ selected and the floor could not fire. A count floor that another class
# quietly satisfies is a floor that has stopped being one.
row S "$REG" 's/"glob": "docs\/knowledge\/\*\.md"/"glob": "docs\/knowledge-none\/*.md"/' fires \
    "a part selector that matches nothing: the selector is broken, not the repository"

echo
echo "the half that matters more — a near miss must stay SILENT:"
row T "$REG" 's/a number that looked derived/a figure that looked derived/' silent \
    "a length-preserving prose edit moves no declared number"
# THE CARRIER MOVED AT `-2.4b2`, which rewrote the derivation this row used to edit. Its
# replacement is LENGTH-PRESERVING (`card` -> `page`, four characters each), which
# `TOOLBOX.md` §6 requires of a silent row against a measuring instrument: a byte change
# could move a measured number for a reason that has nothing to do with the claim.
row U "$REG" 's/one question, one card/one question, one page/' silent \
    "rationale prose is not a declaration"
row V7 "$REG" 's/a stored member set would be derivable/a listed member set would be derivable/' silent \
    "a length-preserving edit inside the unreachable block moves no declared number"

echo
echo "control_partition_declarations: ${pass} passed, ${fail} failed  (full log: $LOG)"
[ "$fail" -eq 0 ] || exit 1
