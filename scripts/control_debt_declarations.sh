#!/usr/bin/env bash
# control_debt_declarations.sh — can `live_doc_inventory.py --debt` fire, and does it stay
# silent on the near-misses? (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.5b)
#
# WHY THIS IS A TRACKED SCRIPT AND NOT A TRANSCRIPT. `.5b` extends this mode from ONE limit
# kind to four, so 16 transition-debt records across three dimensions now rest on it, and
# `.6b`/`.7` will build the unconditional checker beside it. A claim whose only leg is prose
# in a Verification Log is a claim nobody can re-check — the lesson UNGATED-PRACTICE-AUDIT.2
# paid for by promoting its own census out of `.cache/scratch/` one commit after landing it.
#
# IT DISCRIMINATES THE EXIT CODE, for the reason TOOLBOX.md §6 records: `negative_control.sh
# probe` decides with `[ "$rc" -ne 0 ] && observed="fires"`, so a CRASH reads as a verdict.
# That conflation cost `control_markdown_tables.sh` four unearned PASSes and `.10d` hit it
# again on an unhandled traceback. Here:
#
#     exit 1  -> the check FIRED (a verdict about the repository)
#     exit 0  -> the check was SILENT
#     other   -> THE CHECK IS BROKEN — never a pass, whichever verdict was expected
#
# THE ACROSS-TIME ROWS ARE RUNG R1 (decision 0047) AND MUTATE NOTHING. Two of this mode's
# clauses — a baseline that may not widen, a bound that may not be raised — only exist
# BETWEEN revisions, and at the pinning commit `HEAD` carries no debt record on 11 of the 16
# surfaces, so a mutation-carried control could not reach them at all. `--prev-registry`
# points the comparison at a CONSTRUCTED prior instead: there is no substitution to
# mis-type and no `exit 9` to hit. Row T is the anti-vacuity partner without which "fires"
# also passes for a comparator that fires on everything.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REG="docs/live-doc-registry.json"
CHECK=(python3 scripts/live_doc_inventory.py --debt)
# ------------------------------------------------------------------- DERIVED carriers
# FOUR ROWS BELOW USED TO PIN LITERALS OUT OF THE REGISTRY, and every one of them went
# stale the moment a leaf did the work the row exists to protect: `-3.11b` re-pinned the
# `roadmap` baseline downward (worst part 88,824 -> 32,562 B, widest line 3,653 -> 102 B)
# and rewrote its note, and `-3.16` repointed 33 owner fields onto their adopted
# successors. `negative_control.sh` reported all four as **exit 9, the mutation never
# landed**, which is the loud half of the `-2.26` class rather than a false verdict.
#
# `-3.34` applies the repair `-3.2` already made to `control_partition_declarations.sh`:
# DERIVE the carrier, so a row's subject is *this declaration, whatever it currently says*
# rather than *this number*. The mutated value is a delta from the derived one, so the two
# cannot collide.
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
DR_OWNER="$(reg_get decision-records transition_debt.remediation_owner)"
RM_WORST_PART="$(reg_get roadmap transition_debt.baseline.worst_part)"
RM_WORST_BYTES="$(reg_get roadmap transition_debt.baseline.worst_bytes)"
# Row U needs a LENGTH-PRESERVING edit inside a debt note. The word is derived and required
# to be unique in the whole file, so the swap cannot touch a declaration by accident; the
# replacement is that word reversed, which is the same length by construction.
U_PAIR="$(python3 - "$REG" <<'UPAIR'
import collections, json, re, sys
raw = open(sys.argv[1], encoding="utf-8").read()
note = next(r for r in json.loads(raw)["surfaces"]
            if r["surface_id"] == "roadmap")["transition_debt"]["note"]
counts = collections.Counter(re.findall(r"[A-Za-z]{6,}", raw))
for w in re.findall(r"[A-Za-z]{6,}", note):
    if counts[w] == 1 and w != w[::-1]:
        print(w, w[::-1])
        break
UPAIR
)"
if [ -z "${DR_OWNER}" ] || [ -z "${RM_WORST_PART}" ] || [ -z "${RM_WORST_BYTES}" ] || [ -z "${U_PAIR}" ]; then
  echo "control_debt_declarations: BROKEN — a derived carrier came back empty" >&2
  exit 2
fi
U_OLD="${U_PAIR%% *}"; U_NEW="${U_PAIR##* }"
LOG="${CONTROL_LOG:-.cache/scratch/control_debt.log}"
PRIORS="${CONTROL_PRIORS:-.cache/scratch/control_debt_priors}"
mkdir -p "$(dirname "$LOG")" "$PRIORS"
: > "$LOG"

pass=0 fail=0

verdict() {  # $1 = rc  -> the discriminated observation
  case "$1" in
    0) echo "silent" ;;
    1) echo "fires" ;;
    *) echo "BROKEN(exit $1)" ;;
  esac
}

score() {  # $1 = id  $2 = observed  $3 = want  $4 = note
  if [ "$2" = "$3" ]; then
    printf '  %-3s PASS  %-7s %s\n' "$1" "$2" "$4"
    pass=$((pass + 1))
  else
    printf '  %-3s FAIL  expected %s, observed %s — %s\n' "$1" "$3" "$2" "$4"
    fail=$((fail + 1))
  fi
}

row() {  # a mutation-carried row: apply, read the verdict, restore
  local id="$1" file="$2" subst="$3" want="$4" note="$5"

  if ! bash scripts/negative_control.sh apply "$file" "$subst" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  the mutation never landed (negative_control apply) — %s\n' "$id" "$note"
    fail=$((fail + 1))
    return
  fi

  "${CHECK[@]}" >>"$LOG" 2>&1
  local rc=$?
  if ! bash scripts/negative_control.sh restore "$file" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  could not restore %s. See %s\n' "$id" "$file" "$LOG" >&2
    exit 1
  fi
  score "$id" "$(verdict "$rc")" "$want" "$note"
}

prior_row() {  # a rung-R1 row: no mutation, only a constructed prior registry
  local id="$1" prior="$2" want="$3" note="$4"
  python3 scripts/live_doc_inventory.py --debt --prev-registry "$prior" >>"$LOG" 2>&1
  score "$id" "$(verdict "$?")" "$want" "$note"
}

registry_row() {  # construct a current registry and compare it with the original
  local id="$1" note="$2" out rc got needle
  out=$(LIVE_DOC_REGISTRY="$PRIORS/$id.json" "${CHECK[@]}" \
        --prev-registry "$PRIORS/identical.json" 2>&1)
  rc=$?
  printf '%s\n' "$out" >> "$LOG"
  got=$(verdict "$rc")
  if [ "$rc" -eq 1 ]; then
    while IFS= read -r needle; do
      if ! grep -qF -- "$needle" <<< "$out"; then
        got="BROKEN (diagnostic absent)"
        printf 'Expected diagnostic: %s\n' "$needle" >> "$LOG"
      fi
    done < "$PRIORS/$id.expected"
  fi
  score "$id" "$got" fires "$note"
}

row_isolated() {  # a mutation read against a prior EQUAL to the mutated tree
  # ISOLATION, and it became necessary the moment .5b's records landed. The across-time
  # clauses compare against `git show HEAD:`, so once HEAD carries a transition_debt any
  # mutation of a baseline fires the MONOTONIC leg as well as whatever it was aimed at —
  # and a row that fires for two reasons measures neither. Snapshotting the mutated
  # registry as the prior makes those two clauses compare equal and fall silent, leaving
  # only the record-internal legs to speak. It is .5a's own discipline (carry the mutation
  # where the other legs stay quiet) reached by parameter instead of by lucky choice of
  # surface, which is decision 0047's rung R1 applied to the comparator rather than the file.
  local id="$1" file="$2" subst="$3" want="$4" note="$5"

  if ! bash scripts/negative_control.sh apply "$file" "$subst" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  the mutation never landed (negative_control apply) — %s\n' "$id" "$note"
    fail=$((fail + 1))
    return
  fi
  cp "$REG" "$PRIORS/self.json"
  python3 scripts/live_doc_inventory.py --debt --prev-registry "$PRIORS/self.json" >>"$LOG" 2>&1
  local rc=$?
  if ! bash scripts/negative_control.sh restore "$file" >>"$LOG" 2>&1; then
    printf '  %-3s FAIL  could not restore %s. See %s\n' "$id" "$file" "$LOG" >&2
    exit 1
  fi
  score "$id" "$(verdict "$rc")" "$want" "$note"
}

echo "control_debt_declarations: subject = live_doc_inventory.py --debt"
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

# --- the constructed registries and priors -------------------------------------------
python3 - "$PRIORS" <<'PY' >>"$LOG" 2>&1 || { echo "  PRE  FAIL  could not build the registry fixtures"; exit 2; }
import copy
import json, sys, os
sys.path.insert(0, "scripts")
import live_doc_inventory as inv

out = sys.argv[1]
reg = json.load(open("docs/live-doc-registry.json", encoding="utf-8"))


def write(name, doc):
    with open(os.path.join(out, name), "w", encoding="utf-8") as fh:
        json.dump(doc, fh, indent=2, ensure_ascii=False)


def find(doc, path):
    return next(r for r in doc["surfaces"] if r["path"] == path)


def write_case(case, doc, *diagnostics):
    write(f"{case}.json", doc)
    with open(os.path.join(out, f"{case}.expected"), "w", encoding="utf-8") as fh:
        for diagnostic in diagnostics:
            print(diagnostic, file=fh)


write("identical.json", reg)

low = json.loads(json.dumps(reg))
find(low, "docs/knowledge/")["transition_debt"]["baseline"]["worst_bytes"] = 9000
write("lower_baseline.json", low)

ceil_ = json.loads(json.dumps(reg))
find(ceil_, "docs/knowledge/")["limits"]["per_part"]["ceiling"]["bytes"] = 12288
write("lower_ceiling.json", ceil_)

nav = json.loads(json.dumps(reg))
nav["class_limits"]["maintained_reference"]["index_depth_target"] = 1
write("lower_nav_target.json", nav)

# G needs a valid navigation record with an axis its pinned baseline does not breach.
for rec in reg["surfaces"]:
    debt = rec.get("transition_debt") or {}
    if "targets_past" not in debt:
        continue
    baseline = debt["baseline"]
    _, past = inv.nav_state(baseline)
    axis = next((name for name in inv.DEBT_BASELINE_KEYS["navigation"]
                 if name not in past and baseline[name] is not None), None)
    if axis is not None and past == debt["targets_past"]:
        modified = copy.deepcopy(reg)
        path = rec["path"]
        declared = find(modified, path)["transition_debt"]["targets_past"]
        declared[axis] = "over-target"
        write_case("G", modified, f"{path} declares targets_past {declared}, "
                   f"but its own pinned baseline gives {past}")
        break
else:
    raise SystemExit("G requires a navigation debt with a non-breached axis")

# M needs a healthy sized surface with no debt key before the edit.
for rec in reg["surfaces"]:
    limits = rec.get("limits") or {}
    if not limits.get("kind") or "transition_debt" in rec:
        continue
    dim = inv.debt_dimension(limits)
    path = rec["path"]
    if dim == "per_part":
        surfaces = {}
    elif dim == "aggregate_axes" and rec["kind"] == "singleton":
        surfaces = {path: inv.measure(path)}
    else:
        continue
    _, state, _ = inv._debt_measure(path, rec, surfaces, {})
    if state == "ok":
        modified = copy.deepcopy(reg)
        find(modified, path)["transition_debt"] = {}
        write_case("M", modified,
                   f"{path} carries a transition_debt but now sits inside every declared target",
                   f"{path} transition_debt ({dim}) omits")
        break
else:
    raise SystemExit("M requires a healthy sized surface with no existing debt")
PY

echo "the across-time clauses — rung R1, a constructed prior, no substitution to mis-apply:"
prior_row A "$PRIORS/lower_baseline.json" fires \
    "a debt baseline WIDENED against the prior revision — monotonic non-increasing"
prior_row B "$PRIORS/lower_ceiling.json" fires \
    "a per-part ceiling RAISED under a live debt entry — the self-authorizing move"
prior_row C "$PRIORS/lower_nav_target.json" fires \
    "a CLASS TARGET raised on the dimension that mints no ceiling (.17's forbidden repair)"

echo
echo "declarations that must FIRE — the record contradicts the tree or itself:"
row D "$REG" "s/\"remediation_owner\": \"\\Q${DR_OWNER}\\E\"/\"remediation_owner\": \"LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.999\"/" fires \
    "a remediation owner that resolves against no task-tree node"
row F "$REG" "s/(\"worst_part\": \"\\Q${RM_WORST_PART}\\E\".*?\"state_at_pin\": \")over-target/\${1}ok/s" fires \
    "a hand-typed state label contradicting its own pinned baseline"
registry_row G \
    "a navigation verdict naming an axis the pinned baseline does not breach"

echo
echo "the ANSWERED SET MUST EQUAL THE REQUIRED SET — silence and invention both breach:"
row H "$REG" 's/"allowance_source": "the frozen ceiling basis/"allowance_note": "the frozen ceiling basis/' fires \
    "a required clause omitted — a dimension with four clauses has four silent exits"
row J "$REG" 's/"ordered_frontier_position": 15,/"ordered_frontier_position": 15,\n        "invented_ceiling_waiver": true,/' fires \
    "an invented clause nobody reviewed, inside the record the ratchet protects"
row K "$REG" "s/(\"worst_part\": \"\\Q${RM_WORST_PART}\\E\".*?)\"worst_max_line_bytes\":/\${1}\"worst_max_line\":/s" fires \
    "a baseline that omits one of its dimension's axes — not an EXACT measured baseline"

echo
echo 'the trap this leaf was written around — an unmet limit is not debt, and ok is not debt:'
row L "$REG" 's/"surface_id": "archive-changes-md",/"surface_id": "archive-changes-md",\n      "transition_debt": {},/' fires \
    "debt pinned on a record that derives NO target — a declaration with no denominator"
registry_row M \
    "an EMPTY debt on a surface inside every target: the phantom AND the falsy-{} leg"
row_isolated N "$REG" 's/"worst_bytes": 11778,/"worst_bytes": 19300,/' fires \
    "a baseline left standing after the surface shrank — the ratchet running backwards, read against a self-prior so the monotonic leg stays quiet and THIS leg is read alone"

echo
echo "DOCTRINE_ENFORCEMENT.md §9 — delete the subject and re-run:"
row P "$REG" 's/"transition_debt":/"transition_debt_deleted":/g' fires \
    "every debt record removed — 16 surfaces past a target and none owned"
row Q "$REG" 's/"kind": "partitioned",/"kind": "partitioned_renamed",/g' fires \
    "a limit kind mapping to no debt dimension — unmeasured, never compliant"

echo
echo "count floors — a broken read must fail, never pass vacuously:"
row R "$REG" 's/"limits":/"limits_deleted":/g' fires \
    "0 records carry a limits block: the registry read is broken, not the repository"
row S "$REG" 's/"health_target": \{\n            "lines": 26,\n            "bytes": 2048,\n            "max_line_bytes": 384\n          \},\n          "implied_density_bytes_per_line": 78.8/"health_target": {\n            "lines": 26,\n            "bytes": 2048,\n            "max_line_bytes": 384\n          },\n          "implied_density_bytes_per_line": 78.9/s' silent \
    "a per-part input this mode does not read is --operations' to hold, not this one's"

echo
echo "the half that matters more — a near miss must stay SILENT:"
prior_row T "$PRIORS/identical.json" silent \
    "a prior IDENTICAL to the working tree — without this row, 'fires' also passes for a comparator that fires on everything"
row U "$REG" "s/\\Q${U_OLD}\\E/${U_NEW}/" silent \
    "a length-preserving prose edit inside a debt note moves no declared number"
row_isolated E "$REG" "s/\"worst_bytes\": ${RM_WORST_BYTES},/\"worst_bytes\": $((RM_WORST_BYTES + 1000)),/" silent \
    "a baseline inflated by LESS than one owned allowance (88,824 -> 90,000, allowance 1,667) — the tolerance .5a designed, because a surface legitimately moves between commits; row N is the same edit past that width and it FIRES"
row V "$REG" 's/"pinned_date": "2026-08-13",/"pinned_date": "2026-08-14",/' silent \
    "the pin DATE is a record, not a derivation — this mode must not invent a schedule"

echo
echo "control_debt_declarations: ${pass} passed, ${fail} failed  (full log: $LOG)"
[ "$fail" -eq 0 ] || exit 1
