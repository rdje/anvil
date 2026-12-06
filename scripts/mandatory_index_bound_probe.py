#!/usr/bin/env python3
"""What the `maintained_reference` clause "a bounded complete mandatory index" measures.

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires of that class, verbatim:

    Auditable audience/role/rationale, stable semantic parts, BOUNDED COMPLETE MANDATORY
    INDEX and navigation depth, per-part limits, and exact fresh authority for every
    aggregate change.

Three adjectives sit on one noun and this repository mechanizes them unevenly, which is
what this probe exists to show rather than to argue:

  * COMPLETE  is asserted by `live_doc_inventory.py --partitions`' front-door clause,
    per member, floored.
  * MANDATORY is the class's `index` / `index_depth` / `index_entries` legs in
    `--authority`, which hold the declared index against the measured one.
  * BOUNDED   is asserted by NOTHING. `authority_report()` compares four navigation
    fields and not one of them is a size. Re-derive that with
    `grep -n 'index' scripts/live_doc_inventory.py` around `navigation_state()`: the
    measurement dict is `entry_hops` / `index_depth` / `index_entries` / `index`.

TWO LEGS, REPORTED SEPARATELY AND NEVER SUMMED, because they answer different questions
and a single "index health" score would let a strong one carry a weak one:

  BOUND   the declared index's own bytes against the two read ceilings `--census`
          already declares -- `ok` / `truncated` (over the ESTIMATED token ceiling) /
          `REFUSED` (over the OBSERVED byte ceiling). Both ceilings are IMPORTED from
          live_doc_inventory rather than re-typed, and both are swept parameters, so a
          leg returning a constant fails its own control.

  NAMING  how strongly the index names each member: `link` (a markdown link target in
          the index RESOLVES to the member, relative to the index's own directory),
          `name` (the path or its basename occurs as text, but no link resolves), or
          `absent`. `--partitions` accepts `name`, and that acceptance is load-bearing
          -- an index in the same directory as its members links RELATIVELY, so the
          repo-relative path never appears. It is also what lets a member the index does
          not index at all pass on an ordinary English word.

THE UNIVERSE IS DERIVED FROM THE FRONT-DOOR DECLARATION, NOT FROM THE LIFECYCLE, and that
choice is the reason the probe can see anything: a collection is a CANDIDATE for the class
before it is a member of it, so selecting on `lifecycle == maintained_reference` would be
blind to exactly the surface a reclassification leaf is deciding about. Selecting on
`limits.front_door.completeness` reaches every collection that has declared what
completeness means, in either class.

A `query_contract` door reports NAMING `inapplicable` rather than a count -- `-2.4c`'s
ruling, unchanged: that door states an expansion rule and names no member by design, so a
naming count there measures nothing. It is reported, never counted into the totals.

NOT A GATE, and that is a ruling rather than an omission. The BOUND leg's verdict moves
with an environment fact (a tool's read ceiling) and with ordinary growth, so gating it
would fire on the majority of its subject for reasons an author cannot act on in the
commit that trips it; the NAMING leg's repair changes a registered clause's predicate for
every collection at once. Both dispositions belong to
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.33`. The exit code here is INSTRUMENT health:
`0` reported, `2` a tripped floor.

Owner: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4b` (decision `0077`).
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import live_doc_inventory as L  # noqa: E402  (path set above; reused, never forked)

# A markdown link target. The text half is skipped deliberately: a link's TEXT may name
# anything, and it is the target that decides where a reader lands.
LINK_TARGET_RE = re.compile(r"\]\(([^)\s]+)")

QUERY_CONTRACT = "query_contract"


class Floor(Exception):
    """The probe lacks an input needed to measure the collection."""


def ceilings(read_limit: int, truncate_limit: int) -> tuple[int, int]:
    """The two read ceilings, floored so a moved constant fails here rather than silently.

    Imported rather than typed: `--census` owns this calibration, states its own honest
    limit (the token ceiling is extrapolated from a handful of observations, the byte one
    is exact), and a second copy here would be the `0033` shadow.
    """
    if read_limit <= 0 or truncate_limit <= 0 or truncate_limit >= read_limit:
        raise Floor(
            f"read ceilings are {truncate_limit} (soft) and "
            f"{read_limit} (hard) — the soft ceiling must be positive and BELOW the hard "
            "one, or the three verdicts collapse into two"
        )
    return read_limit, truncate_limit


def read_verdict(size: int, read_limit: int, truncate_limit: int) -> str:
    if size > read_limit:
        return "REFUSED"
    if size > truncate_limit:
        return "truncated"
    return "ok"


def naming_strength(index: str, text: str, member: str) -> str:
    """How strongly `index` names `member`: `link` > `name` > `absent`.

    `link` resolves the target the way a reader's tool does — relative to the directory
    the index itself sits in — so a target that merely SHARES a basename with the member
    does not count. That discrimination is the whole difference between the two verdicts:
    `--partitions`' `basename in text` cannot tell `docs/evidence/README.md` from
    `docs/knowledge/README.md`, and cannot tell either from the words `README.md` in a
    sentence about something else.
    """
    base = os.path.dirname(index)
    for m in LINK_TARGET_RE.finditer(text):
        target = m.group(1).split("#")[0]
        if not target or "://" in target or target.startswith("mailto:"):
            continue
        if os.path.normpath(os.path.join(base, target)) == member:
            return "link"
    if member in text or os.path.basename(member) in text:
        return "name"
    return "absent"


def _index_of(rec: dict) -> tuple[str, str]:
    """(declared complete index, completeness kind) for one front-door declaration."""
    lim = rec.get("limits") or {}
    fd = lim.get("front_door") or {}
    comp = fd.get("completeness") or {}
    return comp.get("index") or fd.get("path") or rec["path"], comp.get("kind")


def collections(reg: dict) -> list[dict]:
    """Every collection that has declared what completeness means. Derived, never listed."""
    out = []
    for rec in reg.get("surfaces", []):
        lim = rec.get("limits") or {}
        fd = lim.get("front_door") or {}
        if not isinstance(fd.get("completeness"), dict):
            continue
        if (lim.get("part_selector") or {}).get("kind") != "files":
            continue
        out.append(rec)
    return sorted(out, key=lambda r: r["path"])


def profile(reg: dict, documentation_paths: set[str],
            read_limit: int, truncate_limit: int) -> list[dict]:
    """Both legs, per selected collection. Floors on anything that would read vacuously."""
    hard, soft = ceilings(read_limit, truncate_limit)
    recs = collections(reg)
    if not recs:
        raise Floor(
            "0 collection(s) declare a front-door "
            "completeness contract — the registry read is broken, not the repository"
        )

    rows = []
    for rec in recs:
        path = rec["path"]
        index, kind = _index_of(rec)
        if index not in documentation_paths or not os.path.isfile(os.path.join(L.ROOT, index)):
            raise Floor(
                f"{path} names complete index {index!r}, "
                "which must be present in the tracked or materialized documentation"
            )
        members = L._parts(rec["limits"]["part_selector"])
        if not members:
            raise Floor(
                f"{path}'s part selector matched 0 "
                "member(s) — the selector is broken, not the collection"
            )
        size = L.measure(index)

        if kind == QUERY_CONTRACT:
            naming = {"kind": kind, "verdict": "inapplicable", "members": len(members)}
        else:
            # THE DOOR IS THE GENERATED SET, AND EACH PAGE IS SCORED FROM ITS OWN DIRECTORY.
            # `KNOWLEDGE_MAP.md` names its members in the shards it links to, so a one-file
            # read reported `0/0/94` the moment the catalog left — a broken reader, not a
            # broken front door, and the same defect `--partitions` carried. The page walk is
            # IMPORTED from `live_doc_inventory` rather than re-written here
            # (`feedback_full_factorization`), so the two cannot drift about what the door is.
            #
            # PER PAGE, NOT CONCATENATED, because `naming_strength` RESOLVES a link relative
            # to the file carrying it: a shard writes `../docs/knowledge/x.md`, which resolves
            # to nothing from the map's directory. Joining the pages would silently demote
            # every `link` to `name` — a weaker verdict reported as if it were measured.
            member_paths = {m["name"] for m in members}
            if kind == "generated_index":
                pages = L.generated_index_pages(index, member_paths)
            else:
                with open(os.path.join(L.ROOT, index), encoding="utf-8") as fh:
                    pages = [(index, fh.read())]
            by = {"link": [], "name": [], "absent": []}
            rank = {"link": 0, "name": 1, "absent": 2}
            for m in members:
                best = min((naming_strength(pg, txt, m["name"]) for pg, txt in pages),
                           key=lambda v: rank[v])
                by[best].append(m["name"])
            naming = {"kind": kind, "members": len(members), "pages": len(pages),
                      "link": by["link"], "name": by["name"], "absent": by["absent"]}

        rows.append({
            "surface": path,
            "lifecycle": rec["lifecycle"],
            "index": index,
            "index_bytes": size["bytes"],
            "index_lines": size["lines"],
            "read_verdict": read_verdict(size["bytes"], hard, soft),
            "naming": naming,
        })
    return rows


def report(rows: list[dict], hard: int, soft: int, as_json: bool) -> int:
    if as_json:
        print(json.dumps({"read_limit_bytes": hard, "truncate_limit_bytes": soft,
                          "collections": rows}, indent=2))
        return 0

    print(f"read ceilings, imported from live_doc_inventory: hard refusal > {hard:,} B "
          f"(observed, exact) | truncation > {soft:,} B (estimated)")
    print()
    print(f"{'SURFACE':<20} {'COMPLETE MANDATORY INDEX':<28} {'BYTES':>9} {'LINES':>6}  "
          f"{'BOUND':<10} {'NAMING (link/name/absent)'}")
    for r in rows:
        n = r["naming"]
        cell = ("inapplicable — query contract" if n["kind"] == QUERY_CONTRACT
                else f"{len(n['link'])}/{len(n['name'])}/{len(n['absent'])} "
                     f"of {n['members']}")
        print(f"{r['surface']:<20} {r['index']:<28} {r['index_bytes']:>9,} "
              f"{r['index_lines']:>6,}  {r['read_verdict']:<10} {cell}")

    print()
    print("LEG 1 — BOUND. Nothing in scripts/live_doc_inventory.py asserts this; the "
          "class's four\n  navigation legs are index / index_depth / index_entries / "
          "entry_hops, and none is a size.")
    for r in rows:
        if r["read_verdict"] != "ok":
            print(f"  {r['read_verdict']:<9} {r['index']} — {r['index_bytes']:,} B is the "
                  f"first document a reader of {r['surface']} must open")

    print()
    print("LEG 2 — NAMING. `--partitions` accepts `name`, and that acceptance is "
          "load-bearing:\n  an index beside its members links RELATIVELY, so the "
          "repo-relative path never appears.")
    weak = 0
    for r in rows:
        n = r["naming"]
        if n["kind"] == QUERY_CONTRACT:
            print(f"  {r['surface']:<20} inapplicable — a query contract names no member "
                  "by design (-2.4c)")
            continue
        for m in n["name"]:
            weak += 1
            print(f"  {r['surface']:<20} NAME-ONLY  {m} — no link in {r['index']} "
                  "resolves to it")
        for m in n["absent"]:
            weak += 1
            print(f"  {r['surface']:<20} ABSENT     {m}")
    if not weak:
        print("  every member of every enumerating index is reached by a RESOLVING link")

    print()
    print("Legs are reported separately and never summed. NOT A GATE: this exit code is\n"
          "instrument health (a tripped floor is 2), never the repository's compliance —\n"
          "both dispositions belong to LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.33.")
    return 0


# --------------------------------------------------------------------------------------
# Controls. Rung R1 throughout (decision 0047): every row is a constructed string or an
# in-process parameter sweep, so there is no substitution to mis-apply and
# negative_control.sh's `exit 9` -- the experiment did not run -- cannot occur here.
# --------------------------------------------------------------------------------------

def _row(name: str, ok: bool, detail: str) -> tuple[str, bool, str]:
    return (name, ok, detail)


def self_test() -> int:
    with open(os.path.join(L.ROOT, L.REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    paths = set(L.documentation_paths())
    hard, soft = L.READ_LIMIT_BYTES, L.TRUNCATE_LIMIT_BYTES
    rows: list[tuple[str, bool, str]] = []

    # S0 — THE SATURATED-INSTRUMENT TRAP FIRST (TOOLBOX.md §7). Every row below reads a
    # verdict, and a verdict from an instrument already tripped means nothing.
    try:
        live = profile(reg, paths, hard, soft)
        rows.append(_row("S0 live repository clears every floor", bool(live),
                         f"{len(live)} collection(s) profiled"))
    except (Floor, OSError, UnicodeError) as exc:
        print(f"mandatory-index-bound: S0 FAILED — {exc}", file=sys.stderr)
        return 2
    map_path = "KNOWLEDGE_MAP.md"
    knowledge = next((row["naming"] for row in live if row["index"] == map_path), {})
    expected_pages = len(L.index_files(map_path))
    rows.append(_row("S0b the generated map resolves members through shards",
                     knowledge.get("pages") == expected_pages > 1 and bool(knowledge.get("link")),
                     f"{knowledge.get('pages', 0)} pages, {len(knowledge.get('link', []))} resolving links"))

    # S1/S1b — THE BOUND LEG IS SWEPT, so a leg returning a constant passes neither half.
    biggest = max(r["index_bytes"] for r in live)
    smallest = min(r["index_bytes"] for r in live)
    wide = profile(reg, paths, biggest + 2, biggest + 1)
    rows.append(_row("S1 every index is `ok` at a ceiling above the largest",
                     all(r["read_verdict"] == "ok" for r in wide),
                     f"hard {biggest + 2:,} B"))
    tight = profile(reg, paths, max(smallest - 2, 1), max(smallest - 3, 1))
    rows.append(_row("S1b every index is `REFUSED` at a ceiling below the smallest",
                     all(r["read_verdict"] == "REFUSED" for r in tight),
                     f"hard {max(smallest - 2, 1):,} B"))

    # S2 — DOCTRINE_ENFORCEMENT.md §9's DELETE THE SUBJECT. An empty universe must be a
    # floor, never a comfortable "0 collections, 0 problems".
    try:
        profile({"surfaces": []}, paths, hard, soft)
        rows.append(_row("S2 an empty universe trips the floor", False, "it did not"))
    except Floor:
        rows.append(_row("S2 an empty universe trips the floor", True, "floored"))

    # S3/S3b — THE NAMING PREDICATE, PROVED LIVE IN BOTH DIRECTIONS ON ONE MEMBER. A row
    # that only shows the weak verdict cannot tell a working resolver from a dead one.
    prose = "See README.md for how to add one, and `git show HEAD:README.md`.\n"
    rows.append(_row("S3 a bare basename in prose is `name`, never `link`",
                     naming_strength("KNOWLEDGE_MAP.md", prose,
                                     "docs/knowledge/README.md") == "name",
                     "the live docs/knowledge/README.md shape"))
    linked = prose + "- [README](docs/knowledge/README.md)\n"
    rows.append(_row("S3b the same member with a resolving link is `link`",
                     naming_strength("KNOWLEDGE_MAP.md", linked,
                                     "docs/knowledge/README.md") == "link",
                     "same member, same index, link added"))

    # S4 — THE RELATIVE LINK IS WHY `--partitions`' FALLBACK EXISTS. An index beside its
    # members writes `[x](0033-x.md)`, so a repo-relative match would report 0 and a
    # basename match reports every member; this resolver reports the truth for both.
    rows.append(_row("S4 a sibling-relative link resolves",
                     naming_strength("docs/decisions/INDEX.md",
                                     "| [0033](0033-shadow-enumeration-classification.md) |",
                                     "docs/decisions/0033-shadow-enumeration-classification.md")
                     == "link", "docs/decisions/INDEX.md's own row shape"))
    rows.append(_row("S4b an upward-relative link resolves",
                     naming_strength("KNOWLEDGE_MAP-shards/a.md",
                                     '- "q" -> [id](../docs/knowledge/x.md)',
                                     "docs/knowledge/x.md") == "link",
                     "a shard row's own shape"))

    # S5 — THE DISCRIMINATION THE BASENAME PREDICATE LOSES, which is the finding itself:
    # two collections own a README.md, and a basename test cannot tell them apart.
    rows.append(_row("S5 a link to a DIFFERENT file with the same basename is not `link`",
                     naming_strength("KNOWLEDGE_MAP.md",
                                     "- [evidence](docs/evidence/README.md)",
                                     "docs/knowledge/README.md") == "name",
                     "docs/evidence/README.md vs docs/knowledge/README.md"))

    # S6/S7 — NEAR MISSES THAT MUST NOT COUNT AS NAVIGATION.
    rows.append(_row("S6 an in-page anchor is not a naming link",
                     naming_strength("docs/x/INDEX.md", "[jump](#section)",
                                     "docs/x/section.md") == "absent", "fragment only"))
    # S7/S7b — AN EXTERNAL LINK IS NEVER `link`, AND THE PAIR RECORDS WHY THE WEAKER
    # VERDICT IS NOT `absent` EITHER. S7b was written expecting `absent` and FAILED: a URL
    # ending in the member's basename puts that basename in the text, so the fallback
    # matches it. That is not a defect in this row, it is the finding arriving inside its
    # own control -- `basename in text` cannot tell a member from a foreign URL that ends
    # the same way. The row is kept as the true statement rather than deleted.
    rows.append(_row("S7 an external link is never `link`",
                     naming_strength("docs/x/INDEX.md",
                                     "[up](https://example.invalid/section.md)",
                                     "docs/x/a.md") == "absent", "scheme rejected"))
    rows.append(_row("S7b an external URL ENDING in the basename still reads `name`",
                     naming_strength("docs/x/INDEX.md",
                                     "[up](https://example.invalid/a.md)",
                                     "docs/x/a.md") == "name",
                     "the fallback's reach, measured rather than assumed"))

    # F1 — a selector matching nothing is a floor, not an empty collection.
    broken = {"surfaces": [{"path": "docs/nope/", "lifecycle": "partitioned_canonical",
                            "limits": {"part_selector": {"kind": "files",
                                                         "glob": "docs/nope/*.md"},
                                       "front_door": {"path": "README.md",
                                                      "completeness": {"kind": "literal_toc",
                                                                       "index": "README.md"}}}}]}
    try:
        profile(broken, paths, hard, soft)
        rows.append(_row("F1 a selector matching 0 members floors", False, "it did not"))
    except Floor as exc:
        rows.append(_row("F1 a selector matching 0 members floors",
                         "part selector matched 0" in str(exc), str(exc)))

    # F2 — an unknown declared index cannot be measured and must say so.
    ghost = json.loads(json.dumps(broken))
    ghost["surfaces"][0]["limits"]["front_door"]["completeness"]["index"] = "docs/ghost.md"
    try:
        profile(ghost, paths, hard, soft)
        rows.append(_row("F2 an unavailable declared index floors", False, "it did not"))
    except Floor as exc:
        rows.append(_row("F2 an unavailable declared index floors",
                         "'docs/ghost.md'" in str(exc), str(exc)))

    try:
        profile(reg, paths - {"KNOWLEDGE_MAP.md"}, hard, soft)
        rows.append(_row("F2b a missing generated front door floors", False, "it did not"))
    except Floor as exc:
        rows.append(_row("F2b a missing generated front door floors",
                         "'KNOWLEDGE_MAP.md'" in str(exc), str(exc)))

    # F3 — ANTI-VACUITY ON THE RESOLVER ITSELF. If the link resolver matched nothing, every
    # enumerating collection would read all-`name` and the report would look like a finding
    # about the repository instead of a defect in this file.
    resolved = sum(len(r["naming"].get("link", [])) for r in live)
    rows.append(_row("F3 the live resolver reaches at least one member", resolved > 0,
                     f"{resolved} member(s) reached by a resolving link"))

    # F4 — the ceiling floor itself: a soft ceiling at or above the hard one collapses the
    # three verdicts into two, and must be refused rather than reported.
    try:
        ceilings(100, 100)
        rows.append(_row("F4 a soft ceiling not below the hard one floors", False,
                         "it did not"))
    except Floor:
        rows.append(_row("F4 a soft ceiling not below the hard one floors", True, "floored"))

    failed = 0
    for name, ok, detail in rows:
        print(f"  {'PASS' if ok else 'FAIL'}  {name} — {detail}")
        failed += 0 if ok else 1
    print(f"\n{len(rows)} row(s); {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--read-limit", type=int, default=L.READ_LIMIT_BYTES, metavar="BYTES",
                    help=f"hard single-read refusal ceiling (default {L.READ_LIMIT_BYTES}, "
                         "imported from live_doc_inventory; a rung-R1 sweep)")
    ap.add_argument("--truncate-limit", type=int, default=L.TRUNCATE_LIMIT_BYTES,
                    metavar="BYTES",
                    help=f"single-read truncation ceiling (default "
                         f"{L.TRUNCATE_LIMIT_BYTES}, same import, same sweep)")
    args = ap.parse_args()

    try:
        if args.self_test:
            return self_test()
        with open(os.path.join(L.ROOT, L.REGISTRY), encoding="utf-8") as fh:
            reg = json.load(fh)
        hard, soft = ceilings(args.read_limit, args.truncate_limit)
        rows = profile(reg, set(L.documentation_paths()), hard, soft)
    except (Floor, OSError, UnicodeError, json.JSONDecodeError) as exc:
        print(f"mandatory-index-bound: FLOOR: {exc}", file=sys.stderr)
        return 2
    return report(rows, hard, soft, args.json)


if __name__ == "__main__":
    sys.exit(main())
