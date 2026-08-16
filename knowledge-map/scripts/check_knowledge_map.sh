#!/usr/bin/env bash
# check_knowledge_map.sh — validate Knowledge Map fact files and assert the map is in sync.
#
# Part of the Knowledge Map (KM) bundle. See ../KNOWLEDGE_MAP_ARCHITECTURE.md.
# Exits NONZERO on any violation (wire it into pre-commit + CI). Checks:
#   1. every KM fact (front-matter has `answers:`) carries the required fields
#      (id, title, date, and at least one of evidence/reverify);
#   2. fact ids are unique;
#   3. the committed map AND ITS WHOLE SHARD SET equal a fresh regeneration
#      (derive-and-diff over a SET — no drift possible);
#   4. every emitted file is within the per-shard bound, the root index included;
#   5. the id -> path RESOLUTION RULE is total and injective (§5.2).
# Portable: POSIX shell + awk (BSD or GNU).
#
# CHECK 3 COMPARES THE SET IN **BOTH DIRECTIONS**, and that is the load-bearing half. The
# generator emits N files, so a check that compares one leaves N-1 ungated — the vacuous
# pass `DOCTRINE_ENFORCEMENT.md` §9 measures, in the check that three separate containment
# requirements all REUSE. And comparing only the files the generator emits is silent on a
# STALE shard: the split is a pure recomputation, so a boundary change moves files, and the
# leftover is exactly the artifact nobody would look for.
#
# CHECK 4 IS THE ONE THE DOCTRINE ASKS FOR, and it is asserted over ACTUAL BYTES rather
# than over the generator's own model: the bound is what the class requires of every
# emitted file, so it is measured, never assumed from the fact that a splitter ran.
# IT NOW BOUNDS THE MAP FILE ITSELF, not a section of it. Until the `Facts (by id)` catalog
# was removed, this comment carried an honest limit — "the map file as a whole is NOT
# bounded here" — because the file held an unbounded region beside the bounded root index.
# That is the shape a decision record ruled is not a bound at all: the clause binds the
# ARTIFACT A READER OPENS. With the catalog gone the root index runs to end of file, so
# bounding the file and bounding the root index are the same assertion, and the weaker one
# is not kept beside it.
#
# CHECK 5 IS THE PRICE OF REMOVING THE CATALOG, and it is not optional. A stored id -> path
# table gives UNIQUENESS FOR FREE — one row, one path — so nothing ever had to assert it.
# The rule that replaces it does not: measured on the tree that adopted it, the same rule
# WITHOUT exact-match precedence resolved one live id to THREE files, while the metric in
# use ("every id matches some filename") read a clean total. TOTALITY IS NOT SUFFICIENCY.
# So the rule is asserted here, every run, in the only form that cannot be satisfied by
# resolving to the wrong file: exactly one candidate, AND it is the fact's own file.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(git -C "$SCRIPT_DIR" rev-parse --show-toplevel 2>/dev/null || pwd)"

[ -f "$ROOT/.knowledge_map.conf" ] && . "$ROOT/.knowledge_map.conf"
[ -f "$SCRIPT_DIR/knowledge_map.conf" ] && . "$SCRIPT_DIR/knowledge_map.conf"
: "${KM_SCAN_DIRS:=docs/knowledge docs/decisions}"
: "${KM_OUTPUT:=KNOWLEDGE_MAP.md}"
: "${KM_SHARD_BOUND:=32768}"
: "${KM_SHARD_DIR:=${KM_OUTPUT%.md}-shards}"

cd "$ROOT"
export LC_ALL=C
fail=0
note() { printf 'knowledge-map: %s\n' "$1" >&2; fail=1; }

# SCRATCH IS REPO-DERIVED AND ON THE REPOSITORY VOLUME, never a bare `mktemp`: the OS
# per-user temp directory is on another volume, which this project forbids for project
# data. `.cache/` is gitignored, so nothing here can reach a commit.
WORK="$ROOT/.cache/km-verify"
cleanup() { rm -rf "$WORK"; }
trap cleanup EXIT
rm -rf "$WORK"
mkdir -p "$WORK"
ids_file="$WORK/ids"
: > "$ids_file"

# --- 1 + 2: per-file required-field validation; collect ids ---
for d in $KM_SCAN_DIRS; do
  [ -d "$d" ] || continue
  while IFS= read -r f; do
    res="$(awk '
      BEGIN { infm=0; started=0; hasans=0; curkey="" }
      NR==1 { if ($0 ~ /^---[ \t]*$/) { infm=1; started=1; next } }
      infm==1 && $0 ~ /^---[ \t]*$/ { infm=0; next }
      infm==1 {
        if ($0 ~ /^[ \t]+-[ \t]+/) { if (curkey=="answers") hasans=1; next }
        if (match($0, /^[A-Za-z_][A-Za-z0-9_]*:/)) {
          key=substr($0,1,RLENGTH-1); rest=substr($0,RLENGTH+1)
          gsub(/^[ \t]+/,"",rest); gsub(/[ \t]+$/,"",rest); curkey=key
          if (key=="answers" && rest ~ /\[.*[A-Za-z0-9].*\]/) hasans=1
          if (key=="id")       { gsub(/^"|"$/,"",rest); vid=rest }
          if (key=="title")    okt=1
          if (key=="date")     okd=1
          if (key=="evidence") oke=1
          if (key=="reverify") okr=1
        }
        next
      }
      END {
        if (!started || !hasans) { print "NOTFACT"; exit }
        miss=""
        if (vid=="") miss=miss " id"
        if (!okt)    miss=miss " title"
        if (!okd)    miss=miss " date"
        if (!oke && !okr) miss=miss " evidence-or-reverify"
        print "FACT\t" vid "\t" miss
      }
    ' "$f")"
    case "$res" in
      FACT*)
        vid="$(printf '%s' "$res" | cut -f2)"
        miss="$(printf '%s' "$res" | cut -f3)"
        [ -n "$vid" ] && printf '%s\t%s\n' "$vid" "$f" >> "$ids_file"
        [ -n "$(printf '%s' "$miss" | tr -d ' ')" ] && note "$f: KM fact missing required front-matter:$miss"
        ;;
      *) : ;;  # NOTFACT or empty — ignore non-fact markdown
    esac
  done < <(find "$d" -type f -name '*.md' 2>/dev/null | LC_ALL=C sort)
done

if [ -s "$ids_file" ]; then
  dups="$(cut -f1 "$ids_file" | LC_ALL=C sort | uniq -d || true)"
  [ -n "$dups" ] && printf '%s\n' "$dups" | while IFS= read -r dd; do
    [ -n "$dd" ] && note "duplicate fact id: '$dd' (ids must be unique across all scanned dirs)"
  done
  # surviving fail-state from the subshell above is lost; re-detect:
  [ -n "$dups" ] && fail=1
fi

# --- 3: map + shard SET in sync (derive-and-diff, both directions) ---
# The scratch map keeps the SAME BASENAME as the committed one: the shard directory and the
# links into it are derived from that name, so a differently-named scratch copy would
# report drift that is an artifact of the comparison rather than of the tree.
FRESH_MAP="$WORK/${KM_OUTPUT##*/}"
FRESH_SHARDS="${FRESH_MAP%.md}-shards"

list_shards() {  # basenames of the generated shard files in one directory, sorted
  [ -d "$1" ] || return 0
  find "$1" -maxdepth 1 -type f -name '*.md' 2>/dev/null \
    | sed 's|.*/||' | LC_ALL=C sort
}

if KM_OUTPUT="$FRESH_MAP" KM_SHARD_DIR="" bash "$SCRIPT_DIR/gen_knowledge_map.sh" \
     >/dev/null 2>&1; then
  if [ ! -f "$KM_OUTPUT" ]; then
    note "$KM_OUTPUT does not exist — run knowledge-map/scripts/gen_knowledge_map.sh and commit it"
  elif ! diff -q "$KM_OUTPUT" "$FRESH_MAP" >/dev/null 2>&1; then
    note "$KM_OUTPUT is OUT OF SYNC with the fact files — run knowledge-map/scripts/gen_knowledge_map.sh and commit the result"
  fi

  list_shards "$KM_SHARD_DIR" > "$WORK/have"
  list_shards "$FRESH_SHARDS" > "$WORK/want"

  # DIRECTION 1 — a shard the generator emits that the tree does not carry.
  while IFS= read -r m; do
    [ -n "$m" ] && note "missing shard $KM_SHARD_DIR/$m — regenerate and commit the whole set"
  done < <(LC_ALL=C comm -13 "$WORK/have" "$WORK/want")

  # DIRECTION 2 — a shard the tree carries that the generator no longer emits. A boundary
  # change MOVES files, so this is the direction a one-sided comparison is blind to.
  while IFS= read -r s; do
    [ -n "$s" ] && note "stale shard $KM_SHARD_DIR/$s — the generator no longer emits it; regenerate and commit the whole set"
  done < <(LC_ALL=C comm -23 "$WORK/have" "$WORK/want")

  # DIRECTION 3 — a shard present in both whose bytes differ.
  while IFS= read -r c; do
    [ -n "$c" ] || continue
    diff -q "$KM_SHARD_DIR/$c" "$FRESH_SHARDS/$c" >/dev/null 2>&1 \
      || note "shard $KM_SHARD_DIR/$c is OUT OF SYNC with the fact files"
  done < <(LC_ALL=C comm -12 "$WORK/have" "$WORK/want")

  # --- 4: every emitted file within the per-shard bound, the root index included ---
  nshards=0
  while IFS= read -r w; do
    [ -n "$w" ] || continue
    nshards=$((nshards + 1))
    sz="$(wc -c < "$FRESH_SHARDS/$w" | tr -d ' ')"
    [ "$sz" -le "$KM_SHARD_BOUND" ] \
      || note "shard $w is $sz B, over the $KM_SHARD_BOUND B per-shard bound — the split operation did not divide it"
  done < "$WORK/want"

  # THE WHOLE FILE, not a section of it. The root index runs to end of file, so the file IS
  # the root node plus its generated header — and the clause binds the artifact a reader
  # opens. Measuring the section instead would re-admit exactly the shape that was removed:
  # a bounded region reported green inside a file nothing bounds.
  root_bytes="$(wc -c < "$FRESH_MAP" | tr -d ' ')"
  [ "$root_bytes" -le "$KM_SHARD_BOUND" ] \
    || note "$KM_OUTPUT is $root_bytes B, over the $KM_SHARD_BOUND B bound — the root is a node of the same trie and takes the same bound, and the bound is on the FILE a reader opens"

  # FLOOR: a generation that produced no question rows anywhere means the extractor broke,
  # and an empty comparison passes every assertion above vacuously.
  keys="$(awk '/^> \*\*[0-9]+\*\* facts/ { gsub(/[^0-9 ]/, " "); print $2; exit }' "$FRESH_MAP")"
  if [ -z "${keys:-}" ] || [ "$keys" -eq 0 ]; then
    note "the fresh generation declares no question keys — the fact extractor is broken, and an empty map passes every sync assertion vacuously"
  fi
else
  note "gen_knowledge_map.sh failed to run"
fi

# --- 5: the id -> path RESOLUTION RULE is total and injective ---
# The rule (§5.2): a fact's file is the `.md` under KM_SCAN_DIRS whose basename is
# `<id>.md`; failing that, the one whose basename ends `-<id>.md`. EXACT MATCH FIRST.
#
# Three properties are asserted, and the third is the one a weaker check would omit:
#   (i)  every id resolves to at least one candidate  — TOTAL;
#   (ii) to at most one                               — INJECTIVE;
#   (iii) and that one is the FACT'S OWN FILE.
# (iii) is not implied by (i)+(ii): the scan dirs also hold `.md` that are NOT facts (an
# index, a README, a record with no `answers:`), so a rule can land on a non-fact where a
# stored table could not. Written this way the assertion cannot be satisfied by resolving
# correctly-but-elsewhere.
#
# PRECEDENCE IS PART OF THE RULE. Where one id is a hyphen-suffix of another — permitted,
# and live on the tree that adopted this — the suffix branch alone matches several files
# and only the exact branch separates them. A check that consulted both branches at once
# would fire on a compliant repository; one that consulted only the suffix branch would
# miss the case entirely.
nres=0
while IFS="$(printf '\t')" read -r vid vpath; do
  [ -n "$vid" ] || continue
  nres=$((nres + 1))
  hits=""
  for d in $KM_SCAN_DIRS; do
    [ -d "$d" ] || continue
    [ -f "$d/$vid.md" ] && hits="$hits$d/$vid.md
"
  done
  if [ -z "$hits" ]; then
    for d in $KM_SCAN_DIRS; do
      [ -d "$d" ] || continue
      while IFS= read -r cand; do
        [ -n "$cand" ] && hits="$hits$cand
"
      done < <(find "$d" -maxdepth 1 -type f -name "*-$vid.md" 2>/dev/null | LC_ALL=C sort)
    done
  fi
  nhits="$(printf '%s' "$hits" | grep -c . || true)"
  if [ "$nhits" -eq 0 ]; then
    note "fact id '$vid' ($vpath) resolves to NO file under '$KM_SCAN_DIRS' — the id -> path rule is not total, so the map's removed id catalog has no replacement for it"
  elif [ "$nhits" -gt 1 ]; then
    note "fact id '$vid' resolves to $nhits files ($(printf '%s' "$hits" | tr '\n' ' ')) — the id -> path rule is not injective; rename so the id matches exactly one basename"
  elif [ "$(printf '%s' "$hits" | head -1)" != "$vpath" ]; then
    note "fact id '$vid' resolves to $(printf '%s' "$hits" | head -1) but its own file is $vpath — the rule lands on the wrong file"
  fi
done < "$ids_file"

# FLOOR: no ids means the collector above matched nothing, and every assertion in check 5
# passed over an empty set. That is the vacuous pass this bundle refuses everywhere else.
if [ "$nres" -eq 0 ]; then
  note "check 5 examined 0 fact ids — the id collector is broken, and an empty set satisfies the resolution rule vacuously"
fi

[ "$fail" -eq 0 ] && printf 'knowledge-map: OK (facts valid, ids unique, map + %s shard(s) in sync and within %s B, %s id(s) resolve uniquely)\n' "${nshards:-0}" "$KM_SHARD_BOUND" "$nres" >&2
exit "$fail"
