#!/usr/bin/env bash
# gen_knowledge_map.sh — derive a question-keyed Knowledge Map from fact-file front-matter.
#
# Part of the Knowledge Map (KM) bundle. See ../KNOWLEDGE_MAP_ARCHITECTURE.md.
#
# The OUTPUT is a DERIVED ARTIFACT — never hand-edit it. Edit the fact files, then re-run
# this script. Output is DETERMINISTIC (sorted, no timestamps) so "regenerate-and-diff" is a
# valid sync check (see check_knowledge_map.sh). Portable: POSIX shell + awk (BSD or GNU).
#
# Usage:
#   gen_knowledge_map.sh                  # write the map + its shards to the configured paths
#   gen_knowledge_map.sh --print-map-path # print the resolved output path, then exit
#   gen_knowledge_map.sh --print-shard-dir # print the resolved shard directory, then exit
#   KM_OUTPUT=.cache/anvil-sandbox/x gen_knowledge_map.sh # override the output path (env wins)
#
# WHAT IT EMITS, and why it is a TREE rather than one file. A question index owes one row
# per question key, so its extent is the fact count and NO fixed partition of it bounds a
# shard — a bucket grows exactly as the whole does. What bounds every emitted file is a
# RECURSIVE partition whose shard set is allowed to grow: the question's tokens as the
# levels of a path-compressed trie, split whenever a node exceeds KM_SHARD_BOUND, with the
# ROOT as just its top node under the same bound. One rule, every file bounded. The total
# bytes and the file count are NOT bounded and are not claimed to be — they are linear in
# the fact count because the information is.
#
# THE DISCRIMINATOR IS THE QUESTION TOKENS **THEN THE FACT ID**, and the id is not
# decoration: two different facts may publish the same question text, and a trie keyed on
# the question alone reaches a node it cannot divide — an unbounded file wearing a bound.
#
# THE SPLIT IS PURE RECOMPUTATION. No incremental split, no rotation, no state carried
# between runs, and therefore no merge rule to get wrong — which is what keeps a
# derive-and-diff gate able to cover every emitted file. Shard paths are consequently NOT
# stable: adding a fact can split a node and move a file, which is why the check compares
# the emitted SET in both directions rather than one path.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(git -C "$SCRIPT_DIR" rev-parse --show-toplevel 2>/dev/null || pwd)"

# --- configuration: precedence is  env  >  per-repo override  >  bundle default ---
# (the .conf files assign with ":=" so they never clobber an already-set value)
[ -f "$ROOT/.knowledge_map.conf" ] && . "$ROOT/.knowledge_map.conf"
[ -f "$SCRIPT_DIR/knowledge_map.conf" ] && . "$SCRIPT_DIR/knowledge_map.conf"
: "${KM_SCAN_DIRS:=docs/knowledge docs/decisions}"
: "${KM_OUTPUT:=KNOWLEDGE_MAP.md}"
: "${KM_TITLE:=Knowledge Map}"
: "${KM_SHARD_BOUND:=32768}"
# THE SHARD DIRECTORY IS DERIVED FROM KM_OUTPUT AND THAT IS A SAFETY PROPERTY, not a
# convenience: this script DELETES the shard directory's generated files before rewriting
# them, so a directory that did not follow KM_OUTPUT would let a regeneration into a
# scratch path erase the committed shards. Deriving it means one knob moves both.
: "${KM_SHARD_DIR:=${KM_OUTPUT%.md}-shards}"

case "${1:-}" in
  --print-map-path)  printf '%s\n' "$KM_OUTPUT";    exit 0 ;;
  --print-shard-dir) printf '%s\n' "$KM_SHARD_DIR"; exit 0 ;;
esac

cd "$ROOT"
export LC_ALL=C          # byte-order sorting and byte-counting `length()`, everywhere
TAB="$(printf '\t')"

case "$KM_SHARD_DIR" in
  ""|"."|"/"|"./"|*..*) printf 'knowledge-map: refusing shard dir %s\n' "$KM_SHARD_DIR" >&2
                        exit 1 ;;
esac

# A shard sits exactly ONE level below the directory holding the map, so a row inside a
# shard is the row as the map would write it with one `../` in front. Constant on purpose:
# a prefix computed from the output directory would make the emitted bytes depend on WHERE
# they were generated, and a derive-and-diff gate regenerating to a scratch path would then
# report drift on every run. The emitted set is location-independent by construction.
UP="../"

# --- one awk pass per fact file: parse the YAML front-matter subset, emit TSV rows ---
# A file participates ONLY if its front-matter has a non-empty `answers:` list.
# Emits:  Q<TAB>question<TAB>id<TAB>relpath<TAB>date   (one per answer)
#         F<TAB>id<TAB>title<TAB>answers-joined<TAB>date<TAB>status<TAB>evidence<TAB>reverify<TAB>relpath
#
# THE Q RECORD CARRIES NO `reverify` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5a`). It is a
# per-FACT field and Q is emitted once per ANSWER, so a fact with 21 answer keys wrote its
# command 21 times: measured at 481,936 B of repeats -- 44.4 % of the whole map -- against
# 80,162 B of question text, the content a question index exists to hold. The F record below
# keeps one copy per fact, the card keeps the canonical one, and §7's read path already puts
# the reverify at step 3 (after following the pointer) rather than at step 2 (the scan).
#
# `date` STAYS, and that was decided rather than swept along with it: it is a fixed-width
# 10-character token costing ~13 B per row (19,474 B of repeats, 1.8 %), and *"is this fact
# recent?"* is asked WHILE scanning -- before the pointer is followed -- where *"how do I
# re-check it?"* is asked after. Same rule-5 argument, opposite answer, because the reader
# needs one of them at scan time.
extract_one() {
  awk -v rel="$1" '
    BEGIN { infm=0; started=0; nans=0; curkey="" }
    NR==1 { if ($0 ~ /^---[ \t]*$/) { infm=1; started=1; next } }
    infm==1 && $0 ~ /^---[ \t]*$/ { infm=0; next }
    infm==1 {
      # block-list item (belongs to the most recent key with an empty inline value)
      if ($0 ~ /^[ \t]+-[ \t]+/) {
        v=$0; sub(/^[ \t]+-[ \t]+/,"",v); v=strip(v)
        if (curkey=="answers" && v!="") ans[++nans]=v
        next
      }
      # key: value
      if (match($0, /^[A-Za-z_][A-Za-z0-9_]*:/)) {
        key=substr($0,1,RLENGTH-1); rest=strip(substr($0,RLENGTH+1)); curkey=key
        if (rest ~ /^\[.*\]$/) {                              # inline list
          inner=substr(rest,2,length(rest)-2); n=split(inner,a,",")
          for (i=1;i<=n;i++){ vv=strip(a[i]); if (vv!="" && key=="answers") ans[++nans]=vv }
          curkey=""
        } else if (rest!="") { vals[key]=rest; curkey="" }   # scalar
        next                                                  # empty value -> expect block list
      }
    }
    END {
      if (!started || nans==0) exit 0                         # not a KM fact
      id=vals["id"]; if (id=="") id=rel
      joined=""; for (i=1;i<=nans;i++) joined=joined (i>1?" | ":"") ans[i]
      for (i=1;i<=nans;i++) printf "Q\t%s\t%s\t%s\t%s\n", ans[i], id, rel, vals["date"]
      printf "F\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n", \
        id, vals["title"], joined, vals["date"], vals["status"], vals["evidence"], vals["reverify"], rel
    }
    function strip(s) { gsub(/^[ \t]+/,"",s); gsub(/[ \t]+$/,"",s); gsub(/^"/,"",s); gsub(/"$/,"",s); return s }
  ' "$2"
}

rows="$(
  for d in $KM_SCAN_DIRS; do
    [ -d "$d" ] || continue
    find "$d" -type f -name '*.md' 2>/dev/null | LC_ALL=C sort | while IFS= read -r f; do
      extract_one "$f" "$f"
    done
  done
)"

nfacts="$(printf '%s\n' "$rows" | grep -c "^F$TAB" || true)"; nfacts="${nfacts:-0}"
nq="$(printf '%s\n' "$rows" | grep -c "^Q$TAB" || true)"; nq="${nq:-0}"

# One record per question key, rendered once and deduplicated exactly as the single-file
# map always was, then sorted so no later grouping can make the output depend on file order.
#   1 = the rendered row as it appears in the MAP (no `../` prefix)
#   2 = question   3 = fact id   4 = source path   5 = date
qrows="$(printf '%s\n' "$rows" | awk -F'\t' '$1=="Q"{
  line="- \"" $2 "\" -> [" $3 "](" $4 ")"
  if ($5!="") line=line " · " $5
  printf "%s\t%s\t%s\t%s\t%s\n", line, $2, $3, $4, $5
}' | LC_ALL=C sort -u)"

# --- the trie: assign every row to a bounded node, then write every node but the root ---
# Emits the ROOT node's body on stdout (rows if the root is a leaf, index entries if it is
# not) and writes every other node as a file under $KM_SHARD_DIR. Prints one `SHARDS <n>`
# line last so the caller knows which shape the root took.
build_shards() {
  awk -F'\t' \
      -v shard_dir="$KM_SHARD_DIR" -v shard_rel="${KM_SHARD_DIR##*/}" \
      -v bound="$KM_SHARD_BOUND" -v up="$UP" \
      -v title="$KM_TITLE" -v map_out="${KM_OUTPUT##*/}" '
  function slug(s,   t) {
    t = tolower(s)
    gsub(/[^a-z0-9]+/, "-", t)
    sub(/^-+/, "", t); sub(/-+$/, "", t)
    if (t == "") t = "_"
    if (length(t) > 32) t = substr(t, 1, 32)
    return t
  }
  # Insertion sort over a 1..n string array. awk gives no ordered iteration, and an
  # unordered one would put dict order into a derived artifact (`DOCTRINE_ENFORCEMENT.md`
  # §4(3)) — which is exactly what a derive-and-diff gate cannot tolerate.
  function ssort(arr, n,   i, j, v) {
    for (i = 2; i <= n; i++) {
      v = arr[i]; j = i - 1
      while (j >= 1 && arr[j] > v) { arr[j+1] = arr[j]; j-- }
      arr[j+1] = v
    }
  }
  function header(f, what, count, unit) {
    printf("# %s — %s\n\n", title, what)                                   > f
    printf("> **AUTO-GENERATED — DO NOT EDIT.** Regenerate with `knowledge-map/scripts/gen_knowledge_map.sh`.\n") > f
    # The map is the PARENT of the shard directory, so this link is one level up whatever
    # `up` is: `up` counts the hops to the repository root, which is what a ROW link needs.
    printf("> A shard of [%s](../%s) · **%d** %s.\n\n", title, map_out, count, unit) > f
  }
  # THE SAME BYTES `header()` WRITES, COUNTED RATHER THAN EMITTED, so the split test budgets
  # the file the check will `stat` and not just its rows.
  #
  # WHY THIS EXISTS: the split test compared ROW cost against the bound while
  # `check_knowledge_map.sh` leg 4 compares the emitted FILE size, and the two models differed
  # by exactly this header. Measured when the defect fired: `what__is.md` held 32,702 B of rows
  # (66 B UNDER the 32,768 bound, so the generator split correctly by its own model) and emitted
  # a 32,930 B file (162 B OVER, so the check failed). The cost comment two functions below
  # claimed the bound "is never under-stated for the files it actually governs" — it was, by the
  # header, for every node. Latent until rows landed within the width of the header of the bound.
  #
  # DELIBERATELY OVER-STATED FOR AN INTERIOR NODE, which is the safe direction: header() writes
  # nkids/`entries` there while this counts cnt/`question keys`, a longer unit, so an interior
  # node splits a few bytes earlier than strictly required and never later.
  # Counted for the NODE rather than assumed constant: `what` carries the label path of the node itself
  # and `count`/`unit` the tallies of that node, so a deeper node has a longer header and a fixed
  # allowance would be wrong in one direction or the other. `length()` is bytes here because
  # the file is written with LC_ALL=C (see the invocation), which is also why the em dash and
  # the curly quotes are counted at their UTF-8 width rather than as one character each.
  function header_cost(what, count, unit,   c) {
    c  = length("# ") + length(title) + length(" — ") + length(what) + 2
    c += length("> **AUTO-GENERATED — DO NOT EDIT.** Regenerate with `knowledge-map/scripts/gen_knowledge_map.sh`.") + 1
    c += length("> A shard of [") + length(title) + length("](../") + length(map_out) \
         + length(") · **") + length(count "") + length("** ") + length(unit) + length(".") + 2
    return c
  }
  BEGIN { SEP = sprintf("%c", 1); n = 0 }
  {
    n++
    line[n] = $1; qtext[n] = $2; fid[n] = $3
    # Cost is measured as the row would render INSIDE A SHARD — the `../` prefix included —
    # so the bound is never under-stated for the files it actually governs. For the root
    # leaf this over-states by length(up) per row, which is the safe direction.
    # THE ROWS ARE NOT THE FILE: `header_cost()` above is added to this total in the split
    # test, because the check measures what is written and not what is modelled.
    cost[n] = length($1) + length(up) + 1
    m = split(tolower($2), tok, /[ \t]+/)
    k = 0
    for (i = 1; i <= m; i++) if (tok[i] != "") K[n, k++] = tok[i]
    K[n, k++] = tolower($3)
    nk[n] = k
    node[n] = ""
  }
  END {
    if (n == 0) { print "SHARDS 0"; exit 0 }
    ndepth[""] = 0
    changed = 1
    while (changed) {
      changed = 0
      split("", tot); split("", cnt); split("", seen); nn = 0
      for (i = 1; i <= n; i++) {
        tot[node[i]] += cost[i]; cnt[node[i]]++
        if (!(node[i] in seen)) { seen[node[i]] = 1; order[++nn] = node[i] }
      }
      ssort(order, nn)
      for (o = 1; o <= nn; o++) {
        nd = order[o]
        # THE FILE, NOT THE ROWS. header_cost() is the same bytes header() will write for
        # THIS node, so the test budgets what check_knowledge_map.sh leg 4 will stat.
        hc = header_cost("questions under \342\200\234" label_path(nd, SEP, label) "\342\200\235",
                         cnt[nd], plural(cnt[nd], "question key", "question keys"))
        if (tot[nd] + hc <= bound || cnt[nd] <= 1 || (nd in stuck)) continue
        d = ndepth[nd]
        while (1) {
          allex = 1
          for (i = 1; i <= n; i++) if (node[i] == nd && d < nk[i]) { allex = 0; break }
          if (allex) { stuck[nd] = 1; break }
          split("", grp); ng = 0
          for (i = 1; i <= n; i++) if (node[i] == nd) {
            kk = (d < nk[i]) ? K[i, d] : ""
            if (!(kk in grp)) { grp[kk] = 1; ng++ }
          }
          if (ng > 1) break
          d++
        }
        if (nd in stuck) continue
        for (i = 1; i <= n; i++) if (node[i] == nd) {
          kk = (d < nk[i]) ? K[i, d] : ""
          ch = nd SEP kk
          if (!(ch in ndepth)) {
            ndepth[ch] = d + 1
            parent[ch] = nd
            # The reader is shown every token the descent consumed, not only the one that
            # discriminated: path compression skips levels that do not separate, and a
            # label of `build` under `how` would hide the `do i` the questions all share.
            disp = ""
            for (t = ndepth[nd]; t <= d; t++) disp = disp ((t > ndepth[nd]) ? " " : "") ((t < nk[i]) ? K[i, t] : "…")
            label[ch] = disp
          }
          node[i] = ch
        }
        changed = 1
      }
    }

    # Every node: the leaves rows landed in, plus all their ancestors.
    split("", isnode); nall = 0
    for (i = 1; i <= n; i++) {
      leaf[node[i]] = 1
      p = node[i]
      while (1) {
        if (!(p in isnode)) { isnode[p] = 1; all[++nall] = p }
        if (p == "") break
        p = parent[p]
      }
    }
    ssort(all, nall)

    # File names, assigned in sorted node order so a slug collision resolves identically
    # on every run.
    for (a = 1; a <= nall; a++) {
      nd = all[a]
      if (nd == "") { fname[nd] = ""; continue }
      cnt2 = split(nd, labs, SEP)
      s = ""
      for (i = 2; i <= cnt2; i++) s = s ((i > 2) ? "__" : "") slug(labs[i])
      base = s; sfx = 1
      while (base in taken) { sfx++; base = s "-" sfx }
      taken[base] = 1
      fname[nd] = shard_dir "/" base ".md"
    }

    # Row counts per node, so an index entry can say how much sits behind it.
    for (i = 1; i <= n; i++) {
      p = node[i]
      while (1) { rowsin[p]++; if (p == "") break; p = parent[p] }
    }

    # Children, in sorted order. Held as an INDEXED array rather than a joined string:
    # a node path already contains SEP, so concatenating children into one field and
    # splitting it back shreds every path into its own labels.
    for (a = 1; a <= nall; a++) {
      nd = all[a]
      if (nd == "") continue
      pc = parent[nd]
      kid[pc, ++nkids[pc]] = nd
    }

    shards = 0
    for (a = 1; a <= nall; a++) {
      nd = all[a]
      isleaf = (nd in leaf)
      f = fname[nd]
      if (nd != "") {
        shards++
        if (isleaf)
          header(f, "questions under “" label_path(nd, SEP, label) "”", rowsin[nd],
                 plural(rowsin[nd], "question key", "question keys"))
        else
          header(f, "questions under “" label_path(nd, SEP, label) "”", nkids[nd],
                 plural(nkids[nd], "entry", "entries"))
      }
      if (isleaf) {
        for (i = 1; i <= n; i++) if (node[i] == nd) {
          if (nd == "") print line[i]
          else { sub(/\]\(/, "](" up, line[i]); print line[i] > f }
        }
      } else {
        for (c = 1; c <= nkids[nd]; c++) {
          ch = kid[nd, c]
          target = (nd == "") ? shard_rel "/" basename(fname[ch]) : basename(fname[ch])
          num  = (ch in leaf) ? rowsin[ch] : nkids[ch]
          unit = (ch in leaf) ? plural(num, "question key", "question keys") \
                              : plural(num, "entry", "entries")
          entry = sprintf("- **%s** → [%s](%s) · %d %s", \
                          label[ch], label_path(ch, SEP, label), target, num, unit)
          if (nd == "") print entry
          else print entry > f
        }
      }
      if (nd != "") close(f)
    }
    print "SHARDS " shards
    for (a = 1; a <= nall; a++) if (all[a] != "") print "FILE " fname[all[a]]
  }
  function basename(p,   c, parts) { c = split(p, parts, "/"); return parts[c] }
  function plural(n, one, many) { return (n == 1) ? one : many }
  # The full token path of a node, for the heading a reader lands on.
  function label_path(nd, sep, lab,   c, parts, i, s) {
    c = split(nd, parts, sep)
    s = ""
    for (i = 2; i <= c; i++) s = s ((i > 2) ? " " : "") lab[join_prefix(nd, sep, i)]
    return s
  }
  function join_prefix(nd, sep, upto,   c, parts, i, s) {
    c = split(nd, parts, sep)
    s = ""
    for (i = 2; i <= upto; i++) s = s sep parts[i]
    return s
  }
  '
}

# Wipe the previously generated shard set before rewriting it: the split is a pure
# recomputation, so a file the new tree does not contain is stale by construction. Only
# `*.md` directly under the derived directory is removed — nothing else is ever touched.
rm -f "$KM_SHARD_DIR"/*.md 2>/dev/null || true
mkdir -p "$KM_SHARD_DIR"

if [ "$nq" -gt 0 ]; then
  shard_out="$(printf '%s\n' "$qrows" | build_shards)"
else
  shard_out="SHARDS 0"
fi
root_body="$(printf '%s\n' "$shard_out" | grep -vE '^(SHARDS|FILE) ' || true)"
nshards="$(printf '%s\n' "$shard_out" | awk '/^SHARDS /{print $2}')"
nshards="${nshards:-0}"

if [ "$nshards" -eq 0 ]; then
  rmdir "$KM_SHARD_DIR" 2>/dev/null || true
  root_heading='## Questions → fact'
  root_lead=''
else
  root_heading='## Questions → shards'
  root_lead="Follow the entry your question's first words fall under, repeat until a leaf, then scan."
fi

mkdir -p "$(dirname "$KM_OUTPUT")" 2>/dev/null || true
{
  printf '# %s\n\n' "$KM_TITLE"
  printf '> **AUTO-GENERATED — DO NOT EDIT.** Regenerate with `knowledge-map/scripts/gen_knowledge_map.sh`.\n'
  printf '> Source of truth = YAML front-matter in: `%s`. Edit the fact files, never this map.\n' "$KM_SCAN_DIRS"
  printf '> A fact is any `.md` whose front-matter has a non-empty `answers:` list.\n'
  printf '> **%s** facts · **%s** question keys · **%s** shards under `%s/` (bound %s B).\n\n' \
    "$nfacts" "$nq" "$nshards" "${KM_SHARD_DIR##*/}" "$KM_SHARD_BOUND"
  printf '%s\n\n' "$root_heading"
  if [ "$nq" -gt 0 ]; then
    if [ -n "$root_lead" ]; then printf '%s\n\n' "$root_lead"; fi
    printf '%s\n' "$root_body"
  else
    printf '_(no facts yet — add front-mattered fact files under `%s`)_\n' "$KM_SCAN_DIRS"
  fi
  # NO id-KEYED CATALOG IS EMITTED, and its absence is a ruling rather than an omission.
  # A `Facts (by id)` section — one entry per fact, mirroring its front matter and carrying
  # a `source:` link — was emitted here until it was proved a byte-for-byte duplicate of the
  # cards and removed. It grew one section per fact with no bound, INSIDE the file the read
  # path enters, which is the one thing the class may not do. The `- **source:**` link it
  # held is what a removal must preserve, and a RULE preserves it without storing it: see
  # `KNOWLEDGE_MAP_ARCHITECTURE.md` §5.2. `check_knowledge_map.sh` asserts that rule TOTAL
  # and INJECTIVE on every run, because a table gives uniqueness for free and a rule does
  # not.
} > "$KM_OUTPUT"

printf 'knowledge-map: wrote %s (%s facts, %s question keys, %s shards)\n' \
  "$KM_OUTPUT" "$nfacts" "$nq" "$nshards" >&2
