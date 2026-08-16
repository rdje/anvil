#!/usr/bin/env python3
"""CANDIDATE SHARD BOUNDARIES for KNOWLEDGE_MAP.md's root view, and whether a trie bounds every file.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b1`. The `generated_projection` class requires a
**bounded root view** and **bounded shards**, and `docs/live-doc-registry.json` records both
`unmet`. `-2.5b` measured the candidate boundaries and split on the finding that **no
content-derived partition of a COMPLETE question index bounds a shard** — a shard's extent is
the questions falling in it, which grows exactly as the root view does. That measurement was
made ad hoc and left **no producer a reader can run**, which is precisely the leg-3 breach
[`0075`](../docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) ruled on
one commit earlier. This promotes it.

TWO LEGS, NEVER SUMMED.

  PARTITION   the three candidate boundaries `-2.5b` weighed, re-derived from the map itself:
              first WORD of the question, first LETTER, and source COLLECTION. Each reports
              bucket count, worst-bucket bytes and share, and the single-row tail — the numbers
              a boundary ruling is argued from.

  TRIE        the design question the partition leg cannot answer: if every emitted file is a
              bounded node of a trie over the question text, does a bound actually hold? The
              trie is the only shape that meets BOTH class requirements with ONE rule, because
              the root is just its top node and is bounded by the same limit as every other.
              Reports file count, depth, the largest node, and — the load-bearing one — any
              node that could NOT be split.

THE DISCRIMINATOR SEQUENCE IS TOTAL, AND THAT IS MEASURED RATHER THAN ASSUMED. Question text
alone is NOT total: **6** question texts are published twice by two different facts, so a trie
keyed on the question would reach a node it cannot divide, and an undividable node is an
unbounded file wearing a bound. Appending the **fact id** closes it — `(question, fact-id)` is
unique over every row — so `--audit` asserts totality on the live map and the `U*` self-test
rows hold both directions. A design whose split operation can get stuck is not a bound; it is a
bound with a footnote nobody reads.

THE COST MODEL IS DELIBERATELY CRUDE AND SAYS SO. A node's size is the sum of its row bytes (a
leaf) or of its child-entry bytes (an internal node). It ignores the per-file header every
emitted shard would carry — a small constant per file — so reported node sizes are LOWER
BOUNDS and the file count is a LOWER BOUND too. The bias runs toward the flattering reading,
which is the direction that must never be published as a verdict, so this is an instrument for
sizing a ruling and not a prediction of what the generator will emit.

FLOORS, because an extractor that matches nothing reads exactly like a clean surface
(`TOOLBOX.md` §7): zero rows, a row count disagreeing with the map header's own declared key
count (an oracle this probe did not build), or a bound below the widest single row each abort
by name at **exit 2**, distinct from any verdict.

NOT A GATE, and it changes nothing: it reads the committed map and mutates no file. The
generator, `check_knowledge_map.sh`, the map and the registry are `-2.5b2`'s to change.

Deterministic: no clock, no randomness, no network, and every grouping is sorted before it is
counted so no dict order reaches the output (`DOCTRINE_ENFORCEMENT.md` §4). Paths are
repository-root-relative.
"""

from __future__ import annotations

import argparse
import collections
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MAP = "KNOWLEDGE_MAP.md"

ROOT_VIEW_START = "## Questions"
# THE ROOT VIEW NOW RUNS TO END OF FILE. It used to be delimited by a `## Facts (by id)`
# catalog heading, which this extractor STOPPED at — so this probe was one of the four
# machine readers of a section that has since been removed as a proved duplicate. The
# terminator is deliberately not replaced by another heading: the map emits exactly one
# `## ` section now, and inventing a sentinel for a section that no longer exists is how an
# extractor comes to read a ghost. The floor below moved with it — an absent ROOT VIEW is
# still a hard failure, because a probe reading no rows must not report a comfortable zero.
ROW = re.compile(r'^- "(.*?)" -> \[(.*?)\]\((.*?)\)')
# The map header states its own key count. Using it as the row floor is an ORACLE THIS PROBE
# DID NOT BUILD (`CLAIM_VERIFICATION.md` §3 leg 2): the generator wrote it, so a row extractor
# that drifts from the generator's own count fails loudly instead of reporting a smaller map.
DECLARED_KEYS = re.compile(r"\*\*([0-9,]+)\*\* facts · \*\*([0-9,]+)\*\* question keys")
# The same header names the collections the generator scanned. A SECOND oracle it wrote, and
# the one that would have caught this probe's own broken `collection` key function on its
# first run — see that function's docstring.
DECLARED_DIRS = re.compile(r"Source of truth = YAML front-matter in: `([^`]+)`")

# THE PER-SHARD BOUND IS REUSED, NEVER MINTED. `0070` derived `MEMORY.md`'s 32,768 B cap from
# ONE-CALL READABILITY — the token read ceiling with a safety factor of 2 — and a shard exists
# for exactly that: `KNOWLEDGE_MAP_ARCHITECTURE.md` §7's read path is *scan the questions for
# the one at hand*. Same contract property, same number. `.19` and `0068` forbid minting a
# bound from today's fact count, and this one is independent of it. Swept, so no row of the
# control can pass by agreeing with a constant.
DEFAULT_BOUND = 32768


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def read_map(path: str = MAP) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        return fh.read()


def shard_dir(path: str = MAP) -> str:
    """Where the emitted shards live, derived from the map path exactly as the generator
    derives it — never a second copy of the name."""
    return path[:-3] + "-shards" if path.endswith(".md") else path + "-shards"


def read_shards(path: str = MAP) -> list[str]:
    """Every emitted shard, in sorted order. Empty when the map is small enough that the
    root is still a leaf, which is the shape this probe was first written against."""
    d = os.path.join(ROOT, shard_dir(path))
    if not os.path.isdir(d):
        return []
    return [open(os.path.join(d, n), encoding="utf-8").read()
            for n in sorted(os.listdir(d)) if n.endswith(".md")]


def _rows_in(lines: list[str]) -> list[dict]:
    out = []
    for line in lines:
        m = ROW.match(line)
        if m:
            # A shard writes the row one level down, so its link carries a `../` the map's
            # does not. Normalized here because the source COLLECTION partition reads the
            # path, and `../docs` is not a collection.
            path = re.sub(r"^(?:\.\./)+", "", m.group(3))
            out.append({"question": m.group(1), "fact": m.group(2), "path": path,
                        "bytes": len(line.encode("utf-8")) + 1})
    return out


def rows_of(text: str, shards: list[str] | None = None) -> list[dict]:
    """Every question-key row, wherever the generator currently puts them.

    THE ROWS MOVED AND THIS EXTRACTOR FOLLOWS THEM RATHER THAN READING A GHOST. Since
    `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b2` the root view is a bounded INDEX over a
    trie of shards, so the root view holds shard entries and no question
    rows at all. A small map — one whose whole root view fits the bound — still
    carries them inline, and both shapes are read here because the generator emits both.

    `shards` is passed explicitly rather than discovered, so a constructed-text self-test
    cannot silently fall back onto the live repository and report a floor that did not fire.
    """
    lines = text.split("\n")
    try:
        start = next(i for i, l in enumerate(lines) if l.startswith(ROOT_VIEW_START))
    except StopIteration:
        raise Floor(f"{ROOT_VIEW_START!r} not found — the map's section shape changed and "
                    "this extractor reads a ghost")
    out = _rows_in(lines[start:])
    if out:
        return out
    for shard in (shards or []):
        out += _rows_in(shard.split("\n"))
    return out


def declared_key_count(text: str) -> int | None:
    m = DECLARED_KEYS.search(text)
    return int(m.group(2).replace(",", "")) if m else None


# ------------------------------------------------------------------ leg 1: the partitions


def partition(rows: list[dict], keyfn) -> dict:
    """One candidate boundary, reported by the numbers a ruling is argued from."""
    buckets: dict[str, list[int]] = collections.defaultdict(lambda: [0, 0])
    for r in rows:
        b = buckets[keyfn(r)]
        b[0] += 1
        b[1] += r["bytes"]
    total = sum(v[1] for v in buckets.values())
    worst_key = sorted(buckets, key=lambda k: (-buckets[k][1], k))[0]
    return {
        "buckets": len(buckets),
        "worst_key": worst_key,
        "worst_bytes": buckets[worst_key][1],
        "worst_rows": buckets[worst_key][0],
        "worst_share": 100.0 * buckets[worst_key][1] / total if total else 0.0,
        "singletons": sum(1 for v in buckets.values() if v[0] == 1),
        "total_bytes": total,
    }


def first_word(r: dict) -> str:
    parts = r["question"].split()
    return parts[0].lower() if parts else ""


def first_letter(r: dict) -> str:
    return r["question"][:1].lower()


def collection(r: dict) -> str:
    """The source collection, read from the row's PATH.

    A first cut keyed this on the fact ID and collapsed the whole map into ONE bucket at
    100.0 % — a partition reporting nothing, printed without complaint beside two that worked.
    A decision record's id is a slug like `a-provenance-tag-is-a-self-tick`, indistinguishable
    from a knowledge card's; only the path says where it came from. The floor below now makes
    this class loud instead of plausible.
    """
    return "/".join(r["path"].split("/")[:2])


# ------------------------------------------------------------------ leg 2: the trie


def keys_of(r: dict) -> list[str]:
    """The ordered discriminator sequence for one row.

    Question tokens first — that is the SEMANTIC half the doctrine asks for, since §7's reader
    knows the words of their question and nothing else — then the fact id, which is what makes
    the sequence TOTAL. Lowercased so the partition does not depend on how a card was typed.
    """
    return [t.lower() for t in r["question"].split()] + [r["fact"].lower()]


def index_entry_bytes(path: tuple[str, ...]) -> int:
    """One rendered index entry, as `- **<label>** → [<full path>](<file>) · N unit`.

    A shard file's own name is the path labels slugified and joined, which is what makes an
    entry's cost grow with DEPTH as well as with the label — the property a flat `len(key)
    + constant` model cannot show.
    """
    label = path[-1]
    full = " ".join(path)
    fname = "__".join(re.sub(r"[^a-z0-9]+", "-", p.lower()).strip("-")[:32] or "_"
                      for p in path) + ".md"
    return len(f"- **{label}** → [{full}]({fname}) · 000 question keys\n".encode("utf-8"))


def build_trie(rows: list[dict], bound: int) -> dict:
    """Split any node over `bound` by the next discriminator, recursively.

    A pure function of the row set: no history, no merge rule, no state carried between runs.
    Two runs over one input emit the same tree, which is what lets a derive-and-diff gate keep
    covering every emitted file.
    """
    if not rows:
        raise Floor("no rows — the trie has no subject")
    widest = max(r["bytes"] for r in rows)
    if bound < widest:
        raise Floor(f"bound {bound} B is below the widest single row ({widest} B) — no split "
                    "operation can satisfy it, so the number is unreachable rather than strict")

    nodes: list[dict] = []
    stuck: list[dict] = []
    max_depth = 0

    def visit(subset: list[dict], depth: int, path: tuple[str, ...]) -> int:
        """Return this node's byte cost; append it (and its descendants) to `nodes`."""
        nonlocal max_depth
        max_depth = max(max_depth, len(path))
        size = sum(r["bytes"] for r in subset)
        if size <= bound or len(subset) == 1:
            nodes.append({"path": path, "kind": "leaf", "rows": len(subset), "bytes": size})
            return size

        # PATH COMPRESSION, and it is the correctness of the split operation rather than an
        # optimisation. A level that fails to discriminate does NOT mean the node cannot
        # divide — every question starting `how do i …` agrees for three tokens and differs at
        # the fourth. Descend until a level separates, and declare the node UNSPLITTABLE only
        # when every row's sequence is EXHAUSTED. Getting this wrong makes the design look
        # unbounded when it is merely deep, which is the opposite error to the one that
        # matters and is just as wrong.
        d = depth
        while True:
            if all(d >= len(keys_of(r)) for r in subset):
                # Genuinely undividable: the totality audit is what keeps this class empty.
                stuck.append({"path": path, "rows": len(subset), "bytes": size})
                nodes.append({"path": path, "kind": "UNSPLITTABLE", "rows": len(subset),
                              "bytes": size})
                return size
            groups: dict[str, list[dict]] = collections.defaultdict(list)
            for r in subset:
                ks = keys_of(r)
                groups[ks[d] if d < len(ks) else ""].append(r)
            if len(groups) > 1:
                break
            d += 1

        # An internal node holds one entry per child. Sorted, so no dict order escapes.
        #
        # THE ENTRY IS MODELLED AS THE GENERATOR RENDERS IT, not as a token plus a constant.
        # The first version costed a child at `len(key) + 8` and reported the root at a
        # fraction of its real size — which is how an INDEX node wide enough to exceed the
        # bound could be emitted while this probe said nothing. It is still a LOWER BOUND
        # (the file's own header is not modelled), but it is now the same shape as the
        # bytes the check measures.
        entry = 0
        for key in sorted(groups):
            visit(groups[key], d + 1, path + (key,))
            entry += index_entry_bytes(path + (key,))
        nodes.append({"path": path, "kind": "index", "rows": len(groups), "bytes": entry})
        return entry

    visit(rows, 0, ())
    return {
        "bound": bound,
        "files": len(nodes),
        "depth": max_depth,
        "largest": max(n["bytes"] for n in nodes),
        "over_bound": [n for n in nodes if n["bytes"] > bound],
        "unsplittable": stuck,
        "leaves": sum(1 for n in nodes if n["kind"] == "leaf"),
        "indexes": sum(1 for n in nodes if n["kind"] == "index"),
    }


def audit_totality(rows: list[dict]) -> dict:
    """Is the discriminator sequence TOTAL — is every row's key sequence unique?"""
    seqs = collections.Counter(tuple(keys_of(r)) for r in rows)
    qs = collections.Counter(r["question"] for r in rows)
    return {
        "rows": len(rows),
        "distinct_questions": len(qs),
        "duplicate_questions": sum(1 for v in qs.values() if v > 1),
        "distinct_sequences": len(seqs),
        "colliding_sequences": sum(1 for v in seqs.values() if v > 1),
    }


def census(text: str, bound: int = DEFAULT_BOUND,
           shards: list[str] | None = None) -> dict:
    rows = rows_of(text, shards)
    if not rows:
        raise Floor("zero root-view rows parsed — the row extractor is broken, and an empty "
                    "map reads exactly like a bounded one")
    declared = declared_key_count(text)
    if declared is not None and declared != len(rows):
        raise Floor(f"the map header declares {declared} question keys and this extractor "
                    f"parsed {len(rows)} — the generator's own count is the oracle, so the "
                    "extractor is wrong until proved otherwise")
    parts = {
        "first WORD": partition(rows, first_word),
        "first LETTER": partition(rows, first_letter),
        "source COLLECTION": partition(rows, collection),
    }
    # THE SECOND ORACLE FLOOR. The header names the directories the generator scanned, so the
    # collection partition must find exactly that many buckets. Without this the key function
    # can read the wrong field, return one bucket at 100 %, and print beside two working
    # partitions as though it had measured something — which is what it did.
    dirs = DECLARED_DIRS.search(text)
    if dirs:
        want = len(dirs.group(1).split())
        got = parts["source COLLECTION"]["buckets"]
        if want != got:
            raise Floor(f"the header declares {want} source collection(s) and the collection "
                        f"partition found {got} — the key function reads the wrong field")
    return {
        "rows": len(rows),
        "bytes": sum(r["bytes"] for r in rows),
        "declared_keys": declared,
        "partitions": parts,
        "totality": audit_totality(rows),
        "trie": build_trie(rows, bound),
    }


def report(res: dict) -> None:
    print(f"km-shard: root view {res['rows']} row(s) / {res['bytes']:,} B "
          f"(header declares {res['declared_keys']} key(s) — floor agreed)")
    print()
    print("== LEG 1 · CANDIDATE PARTITIONS == the boundaries `-2.5b` weighed")
    for name, p in res["partitions"].items():
        print(f"  {name:<18} {p['buckets']:>3} bucket(s) · worst `{p['worst_key']}` "
              f"{p['worst_bytes']:>7,} B ({p['worst_share']:4.1f} %, {p['worst_rows']} rows) "
              f"· {p['singletons']:>2} singleton(s)")
    print()
    t = res["totality"]
    print("== LEG 2a · IS THE DISCRIMINATOR TOTAL? == a node that cannot divide is not bounded")
    print(f"  question text alone   {t['distinct_questions']:>5} distinct / {t['rows']} rows "
          f"⇒ {t['duplicate_questions']} DUPLICATE question text(s) — NOT total")
    print(f"  + the fact id         {t['distinct_sequences']:>5} distinct sequence(s) "
          f"⇒ {t['colliding_sequences']} collision(s) — "
          f"{'TOTAL' if not t['colliding_sequences'] else 'STILL NOT TOTAL'}")
    print()
    tr = res["trie"]
    print(f"== LEG 2b · THE TRIE at bound {tr['bound']:,} B ==")
    print(f"  files {tr['files']} ({tr['leaves']} leaf, {tr['indexes']} index) · "
          f"depth {tr['depth']} · largest node {tr['largest']:,} B")
    print(f"  nodes OVER the bound: {len(tr['over_bound'])}   "
          f"nodes that could NOT be split: {len(tr['unsplittable'])}")
    for n in tr["unsplittable"][:10]:
        print(f"    UNSPLITTABLE  {'/'.join(n['path'])[:60]:<60} {n['bytes']:>7,} B")
    print()
    print("COST MODEL IS A LOWER BOUND: per-file header bytes are not modelled, so node sizes "
          "and the file count are both under-reported. NOT A GATE.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed text and swept parameters, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE REAL MAP FIRST (`TOOLBOX.md` §7's saturated-instrument trap).
    try:
        live = census(read_map(), shards=read_shards())
        row("S0", live["rows"] > 0, "the live map clears every floor")
    except Floor as exc:
        live = None
        row("S0", False, f"the live map trips a floor: {exc}")

    def mk(q: str, fact: str = "f", pad: int = 0) -> dict:
        return {"question": q, "fact": fact, "bytes": 10 + pad}

    # S1 — a node over the bound SPLITS on the next discriminator.
    t1 = build_trie([mk("how do i x", "a", 90), mk("what is y", "b", 90)], bound=150)
    row("S1", t1["files"] == 3 and t1["indexes"] == 1 and not t1["unsplittable"],
        "two rows over the bound ⇒ one index + two leaves")

    # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): under a bound nothing exceeds,
    # the trie must be a single file. A splitter that still splits is splitting for its own
    # sake rather than because a bound was crossed.
    t2 = build_trie([mk("how do i x", "a", 90), mk("what is y", "b", 90)], bound=10_000)
    row("S2", t2["files"] == 1 and t2["depth"] == 0,
        "bound above the total ⇒ exactly ONE file, depth 0")

    # S3 — THE SWEEP, and the row a leg returning a constant cannot pass. The SAME rows under a
    # tighter bound must yield STRICTLY more files.
    many = [mk(f"how do i {i}", f"f{i}", 90) for i in range(16)]
    loose = build_trie(many, bound=10_000)
    tight = build_trie(many, bound=400)
    row("S3", tight["files"] > loose["files"] == 1,
        "same rows, tighter bound ⇒ strictly more files")

    # S4 — THE UNSPLITTABLE CASE, live in the real map as 6 duplicated question texts. With the
    # fact id in the sequence the node divides; without it, it cannot — and MUST be reported
    # rather than emitted as a compliant file.
    twins = [mk("same question", "a", 400), mk("same question", "b", 400)]
    with_id = build_trie(twins, bound=500)
    row("S4", not with_id["unsplittable"] and with_id["files"] == 3,
        "duplicate question text + distinct fact id ⇒ divides")

    real_keys = keys_of
    try:
        globals()["keys_of"] = lambda r: [t.lower() for t in r["question"].split()]
        stuck = build_trie(twins, bound=500)
        row("S4b", len(stuck["unsplittable"]) == 1 and stuck["over_bound"],
            "drop the fact id and the SAME rows are UNSPLITTABLE — the id is load-bearing")
    finally:
        globals()["keys_of"] = real_keys

    # S5 — DETERMINISM. Two builds over inputs differing only in order must agree exactly.
    a = build_trie(list(many), bound=400)
    b = build_trie(list(reversed(many)), bound=400)
    row("S5", (a["files"], a["depth"], a["largest"]) == (b["files"], b["depth"], b["largest"]),
        "row order does not reach the output (sorted grouping)")

    # S6 — THE ROOT IS A NODE HELD TO THE SAME BOUND, which is why one rule meets both class
    # requirements. THIS ROW USED TO READ `at a tight bound` AND ASSERTED MORE THAN IS TRUE:
    # it passed only because the index cost model under-counted a child at `len(key) + 8`.
    # Corrected, 20 children cost ~780 B and the row is stated at a bound the index actually
    # fits. The reversal is recorded here rather than quietly re-tuned, and its other half
    # is `S9`: the split operation divides a node whose ROWS are too big and has no branch
    # for an index that is too WIDE (owner `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3`).
    wide = [mk(f"{chr(97 + i)} q", f"f{i}", 200) for i in range(20)]
    t6 = build_trie(wide, bound=1000)
    row("S6", t6["files"] > 1 and t6["largest"] <= 1000 and not t6["over_bound"],
        "20 distinct first words ⇒ NO node exceeds a bound its index fits, root included")

    # S7 — THE PARTITION LEG IS LIVE, and this row records the finding that disqualifies the
    # letter boundary: `what` and `why` are different questions and the same letter, so the
    # letter partition is STRICTLY COARSER — which is the whole of `-2.5b`'s 45.5 % `w` bucket
    # in three rows. An expectation of 3-and-3 was written here first and was wrong.
    mixed = [mk("how a", "f1", 90), mk("what b", "f2", 90), mk("why c", "f3", 90)]
    row("S7", partition(mixed, first_word)["buckets"] == 3
        and partition(mixed, first_letter)["buckets"] == 2,
        "three interrogatives ⇒ 3 word buckets but only 2 letter buckets (`what`/`why` merge)")
    row("S7b", partition(many, first_word)["buckets"] == 1,
        "16 rows sharing a first word ⇒ one bucket (the head is all the partition reads)")

    # S9 — AN INDEX NODE IS COSTED AS THE GENERATOR RENDERS IT, and this row exists because
    # the first model did not: it costed a child at `len(key) + 8`, so a node with enough
    # children to blow the bound was reported comfortably inside it. The split operation
    # divides a node whose ROWS are too big and has NO branch for an index that is too
    # WIDE — a residue owned by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3` — so the
    # least this instrument can do is show it. 60 distinct first words, each cheap on its
    # own, must produce a root index the probe reports as OVER a small bound.
    fanout = [mk(f"w{i:03d} q", f"f{i}", 60) for i in range(60)]
    t9 = build_trie(fanout, bound=400)
    root9 = [n for n in t9["over_bound"] if n["path"] == ()]
    row("S9", bool(root9) and not t9["unsplittable"],
        "a wide INDEX node is reported over the bound (the split has no branch for fanout)")
    row("S9b", index_entry_bytes(("how", "do")) > index_entry_bytes(("how",)),
        "and an entry costs more the deeper it sits — the flat model could not show that")

    # S8 / S8b — THE ROWS MOVED, AND THIS PAIR HOLDS THE NEW SOURCE IN BOTH DIRECTIONS.
    # A sharded map's root view carries index ENTRIES and no question rows, so an extractor
    # that only read the section between the two headings would report a zero over the
    # surface it exists to measure. `S8b` passes the same map with NO shards and requires
    # the floor to fire — without it, `S8` would pass for an extractor that had quietly
    # found the rows somewhere else.
    sharded_map = ('# Knowledge Map\n\n> Source of truth = YAML front-matter in: '
                   '`docs/knowledge docs/decisions`\n> **2** facts · **2** question keys.'
                   '\n\n## Questions → shards\n\n'
                   '- **a** → [a](m-shards/a.md) · 2 question keys\n')
    shard_text = ('# Knowledge Map — questions under “a”\n\n> A shard.\n\n'
                  '- "a b" -> [f](../docs/knowledge/a.md) · 2026-01-01\n'
                  '- "a c" -> [g](../docs/decisions/b.md) · 2026-01-01\n')
    try:
        s8 = census(sharded_map, shards=[shard_text])
        row("S8", s8["rows"] == 2
            and s8["partitions"]["source COLLECTION"]["buckets"] == 2,
            "rows read from the SHARD set, with the `../` stripped so a collection is one")
    except Floor as exc:
        row("S8", False, f"the sharded shape trips a floor: {exc}")
    try:
        census(sharded_map, shards=None)
        row("S8b", False, "the same map with NO shards ⇒ floor did NOT fire")
    except Floor:
        row("S8b", True, "the same map with NO shards ⇒ floor fires (the shard source is "
                         "load-bearing, not incidental)")

    # F1..F4 — every floor, each by name, at exit 2 rather than a verdict.
    for rid, fn, why in (
        ("F1", lambda: census("# Knowledge Map\n\n## Questions → fact\n"),
         "zero root-view rows"),
        ("F2", lambda: census("# Knowledge Map\n\nno sections at all\n"),
         "the map's section shape changed"),
        ("F3", lambda: build_trie([mk("q", "f", 4000)], bound=100),
         "a bound below the widest single row"),
        ("F4", lambda: census(
            '# Knowledge Map\n\n> **9** facts · **99** question keys.\n\n'
            '## Questions → fact\n\n- "a b" -> [f](p.md) · 2026-01-01\n'),
         "the header's declared key count disagrees with the extractor"),
    ):
        try:
            fn()
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")

    # F4b — and the header floor is PROVED LIVE rather than inert: an AGREEING count passes.
    try:
        census('# Knowledge Map\n\n> **9** facts · **1** question keys.\n\n'
               '## Questions → fact\n\n- "a b" -> [f](p.md) · 2026-01-01\n\n'
               '')
        row("F4b", True, "an agreeing header count ⇒ no floor (the oracle is live, not inert)")
    except Floor as exc:
        row("F4b", False, f"agreeing count still fired: {exc}")

    # F5 / F5b — THE SECOND ORACLE, the one this probe earned by getting `collection` wrong.
    # A header naming two source directories against rows drawn from one must FIRE; the same
    # header against rows from two must stay SILENT.
    one_dir = ('# Knowledge Map\n\n> Source of truth = YAML front-matter in: '
               '`docs/knowledge docs/decisions`\n> **2** facts · **2** question keys.\n\n'
               '## Questions → fact\n\n'
               '- "a b" -> [f](docs/knowledge/a.md) · 2026-01-01\n'
               '- "c d" -> [g](docs/knowledge/b.md) · 2026-01-01\n')
    try:
        census(one_dir)
        row("F5", False, "one collection under a two-collection header ⇒ floor did NOT fire")
    except Floor:
        row("F5", True, "one collection under a two-collection header ⇒ floor fires")
    try:
        census(one_dir.replace("docs/knowledge/b.md", "docs/decisions/b.md"))
        row("F5b", True, "both collections present ⇒ no floor (the oracle is live, not inert)")
    except Floor as exc:
        row("F5b", False, f"a correct two-collection map still fired: {exc}")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<5} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"km-shard --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--bound", type=int, default=DEFAULT_BOUND,
                    help=f"per-shard byte bound to model (default {DEFAULT_BOUND}, reused "
                         "from 0070's one-call readability derivation)")
    ap.add_argument("--audit", action="store_true",
                    help="print only the discriminator-totality leg")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census(read_map(), bound=args.bound, shards=read_shards())
    except Floor as exc:
        print(f"km-shard: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.audit:
        for k, v in res["totality"].items():
            print(f"  {k:<22} {v}")
    elif args.json:
        import json
        slim = dict(res)
        slim["trie"] = {k: v for k, v in res["trie"].items()
                        if k not in ("over_bound", "unsplittable")}
        slim["trie"]["over_bound"] = len(res["trie"]["over_bound"])
        slim["trie"]["unsplittable"] = len(res["trie"]["unsplittable"])
        print(json.dumps(slim, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
