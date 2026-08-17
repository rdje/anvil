#!/usr/bin/env python3
"""What a RECURSIVE index costs a reader to descend — measured on the EMITTED set.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.37` had to rule on a navigation-depth target a
trie cannot meet, and its figures came from ad-hoc work that left no producer — the leg-3
breach `docs/decisions/0075` ruled on and `0076` repaired for the shard-boundary
measurement. This is that repair for the navigation measurement, so decision `0079`'s
numbers reproduce by command instead of by memory.

FOUR LEGS, NEVER SUMMED — they answer four different questions and only one of them is what
`live_doc_inventory.py --authority` reports:

  DEPTH        per-member MINIMUM route below the front door. This is the reported
               `index_depth`, reproduced here from the emitted files rather than from that
               module, so the two derivations are independent.
  ROUTE        per-member MAXIMUM route. A question-keyed index does not let the reader pick
               a route — their question picks it — so the minimum is the best case and the
               maximum is what a reader can actually pay. Reported separately because the
               gap is a finding (`-2.38`), never a correction applied silently here.
  EQUIVALENCE  whether "member at the depth target" and "member reachable from a bucket that
               did NOT have to split" are the same set. That identity is what makes
               `depth <= 2` and `a flat partition` the same requirement, which is decision
               `0079`'s load-bearing step. IT IS MEASURED, NOT ASSUMED: an index node that
               carried rows of its own would break it, and the probe would say so.
  FLATTEN      what it would cost to bring every member to the target: the MINIMAL set of
               depth-1 nodes that must collapse into leaves, and each one's subtree row
               bytes against the bound. The minimal set is the depth-1 ANCESTORS of the deep
               members, never one parent apiece — a deep member has several equally-minimal
               parents, and reading one of them over-states the repair.

THE SOURCE IS THE EMITTED SHARD SET, not a cost model. `km_shard_boundary_probe.py` sizes a
DESIGN before the generator runs and declares its own numbers a lower bound; this reads what
the generator actually wrote, so the two are complementary and neither replaces the other.

THE BOUND IS READ FROM THE MAP'S OWN HEADER, which is an oracle the generator wrote about
its own output (`0076`'s consequence: "when an artifact states a fact about itself, that fact
is a free floor, and the instrument that skips it is choosing to be unfalsifiable"). A header
that no longer states one is a floor failure, never a default.

NOT A GATE. The exit code is instrument health: a depth of 9 prints at exit 0, while a
tripped floor exits 2. What gates the declaration is `MEMORY-ARCH`'s `--authority` leg.
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FRONT_DOOR = "KNOWLEDGE_MAP.md"
SHARD_DIR = "KNOWLEDGE_MAP-shards"
MEMBER_DIR = "docs/knowledge/"
LINK_RE = re.compile(r"\]\(([^)#]+)")
# The generator writes `… (bound 32768 B).` into the map it emits. Read, never typed.
BOUND_RE = re.compile(r"\(bound\s+(\d+)\s*B\)")
# And it writes the basis every figure here is a function of, in the same header line.
BASIS_RE = re.compile(r"\*\*(\d+)\*\* facts · \*\*(\d+)\*\* question keys · \*\*(\d+)\*\* shards")
# A row is what a leaf shard would have to carry if its parent absorbed it.
ROW_PREFIXES = ("- ", "| ")


class Floor(Exception):
    """A measurement that cannot be taken. Exit 2, never a verdict."""


def _sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, capture_output=True, text=True,
                          check=True).stdout


def tracked_files() -> set[str]:
    return set(_sh("git", "ls-files").split())


def read_links(path: str) -> list[str]:
    """Every markdown link target in `path`, normalised against its own directory."""
    try:
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            body = fh.read()
    except OSError:
        return []
    return [os.path.normpath(os.path.join(os.path.dirname(path), m.group(1)))
            for m in LINK_RE.finditer(body)]


def declared_bound(front_door: str, reader) -> int:
    """The per-file bound, from the generated artifact's own header."""
    text = reader(front_door)
    m = BOUND_RE.search(text)
    if not m:
        raise Floor(f"{front_door} states no `(bound N B)` in its header — the generator's "
                    "own oracle is gone, so the flatten leg has nothing to compare against")
    return int(m.group(1))


def declared_basis(front_door: str, reader) -> dict:
    """The fact/key/shard counts the generator wrote into its own output.

    EVERY FIGURE THIS PROBE PRINTS IS A FUNCTION OF THAT BASIS, and a quoted figure without
    it is unreproducible — `0051`'s *stale on arrival* arriving through a generated artifact.
    It is not hypothetical: `-2.37` measured at **170 facts / 1,656 keys** and published into
    a commit that had already regenerated the map to **171 / 1,666**, because the decision
    record it was writing carries `answers:` keys of its own and is therefore one of its own
    inputs. `0076` §Context had already hit exactly this and repaired it by re-taking the
    figures after the record existed; the repair `-2.40` adds is to make the basis
    **unmissable in the output** rather than a discipline each author has to remember.
    """
    m = BASIS_RE.search(reader(front_door))
    if not m:
        raise Floor(f"{front_door} states no `N facts · N question keys · N shards` header — "
                    "so no figure below can name the basis it was taken at")
    return {"facts": int(m.group(1)), "question_keys": int(m.group(2)),
            "shards": int(m.group(3))}


def walk(front_door: str, links, is_page, is_member) -> dict:
    """The page tree and, per member, its minimal and maximal route below the front door.

    A trie gives each page exactly one parent, so a page's depth is unambiguous and the
    LIFO frontier below cannot mis-date one. A MEMBER is a different matter: it is linked
    from every shard whose question keys point at it, so it has many routes — which is the
    whole reason DEPTH and ROUTE are two legs.
    """
    page_depth = {front_door: 0}
    kids: dict[str, list[str]] = collections.defaultdict(list)
    frontier = [front_door]
    while frontier:
        cur = frontier.pop()
        for tgt in links(cur):
            if is_page(tgt) and tgt not in page_depth:
                page_depth[tgt] = page_depth[cur] + 1
                kids[cur].append(tgt)
                frontier.append(tgt)

    lo: dict[str, int] = {}
    hi: dict[str, int] = {}
    parents: dict[str, list[str]] = collections.defaultdict(list)
    for page, d in page_depth.items():
        for tgt in links(page):
            if not is_member(tgt):
                continue
            step = d + 1
            # DEDUPED: one shard may link a member from several of its question rows, and
            # a repeated page is not a second route. Counting it as one would over-state
            # how many ways a reader can reach the member at that depth.
            if tgt not in lo or step < lo[tgt]:
                lo[tgt], parents[tgt] = step, [page]
            elif step == lo[tgt] and page not in parents[tgt]:
                parents[tgt].append(page)
            hi[tgt] = max(hi.get(tgt, 0), step)
    return {"page_depth": page_depth, "kids": kids, "lo": lo, "hi": hi,
            "parents": parents}


def _subtree_rows(node: str, kids, reader) -> int:
    """Row bytes a node would carry if its whole subtree collapsed into it."""
    if not kids[node]:
        return sum(len(ln.encode()) for ln in reader(node).split("\n")
                   if ln.lstrip().startswith(ROW_PREFIXES))
    return sum(_subtree_rows(k, kids, reader) for k in kids[node])


def measure(front_door: str, links, is_page, is_member, reader,
            bound: int, target: int, basis: dict | None = None) -> dict:
    """The four legs. Floors before verdicts, so a broken read never reads as a clean tree."""
    w = walk(front_door, links, is_page, is_member)
    pages = len(w["page_depth"]) - 1
    # THE BASIS IS CROSS-CHECKED AGAINST THE WALK, not merely reprinted: the generator says
    # how many shards it emitted, and this probe counts how many the root actually reaches.
    # A disagreement means one of them is wrong, and either way no figure below is safe.
    # An oracle the instrument did not build (`0076`'s consequence) costs one comparison.
    if basis and basis["shards"] != pages:
        raise Floor(f"{front_door} declares {basis['shards']} shards, the walk reaches "
                    f"{pages} — the basis and the traversal disagree, so no figure below "
                    "names a state that exists")
    if not pages:
        raise Floor(f"{front_door} reaches 0 pages — this index does not page at all, so "
                    "there is no recursive descent to measure")
    if not w["lo"]:
        raise Floor(f"{front_door} reaches 0 members — the member predicate is broken, "
                    "not the repository")
    top = w["kids"][front_door]
    if not top:
        raise Floor(f"{front_door} has 0 top-level nodes — the link extractor is broken")

    split = [n for n in top if w["kids"][n]]
    unsplit = [n for n in top if not w["kids"][n]]

    # EQUIVALENCE: reachable from an unsplit top-level node vs. measured at the target.
    via_unsplit = {m for m in w["lo"] if any(p in unsplit for p in w["parents"][m])}
    at_target = {m for m, d in w["lo"].items() if d <= target}

    # FLATTEN: a deep member is lifted by collapsing ANY of its top-level ancestors, so the
    # repair is a SET COVER over those ancestor sets — not one parent apiece, which is what
    # `-2.37`'s own first measurement read and what made its cost look larger than it is.
    # A member with a single ancestor forces that one; the rest are covered greedily, and
    # the greedy pass is exact here because every remaining set is disjoint from the forced
    # ones by construction (it is checked, not assumed: `flatten_covers_every_deep_member`).
    parent_of = {k: n for n in w["page_depth"] for k in w["kids"][n]}

    def top_ancestor(page: str) -> str:
        while w["page_depth"][page] > 1:
            page = parent_of[page]
        return page

    deep = sorted(m for m, d in w["lo"].items() if d > target)
    ancestors = {m: {top_ancestor(p) for p in w["parents"][m]} for m in deep}
    minimal = {next(iter(a)) for a in ancestors.values() if len(a) == 1}
    for m in deep:
        if not (ancestors[m] & minimal):
            minimal.add(sorted(ancestors[m])[0])

    costs = {n: _subtree_rows(n, w["kids"], reader) for n in split}
    return {
        "pages": pages, "bound": bound, "target": target, "basis": basis,
        "members": len(w["lo"]),
        "depth_hist": dict(sorted(collections.Counter(w["lo"].values()).items())),
        "depth": max(w["lo"].values()),
        "route_hist": dict(sorted(collections.Counter(w["hi"].values()).items())),
        "worst_route": max(w["hi"].values()),
        "members_paying_more_than_reported": sum(
            1 for m in w["lo"] if w["hi"][m] > max(w["lo"].values())),
        "top_level": len(top), "split": sorted(split), "unsplit": len(unsplit),
        "via_unsplit": len(via_unsplit), "at_target": len(at_target),
        "equivalence_holds": via_unsplit == at_target,
        "deep_members": {m: sorted(w["parents"][m]) for m in deep},
        "flatten_minimal": sorted(minimal),
        "flatten_cost": {n: costs[n] for n in sorted(costs)},
        "flatten_minimal_cost": sum(costs[n] for n in minimal),
        "flatten_available": all(costs[n] <= bound for n in minimal) if minimal else True,
        # Asserted rather than argued: the greedy cover must actually cover, or the
        # "minimal" set is a smaller number wearing the name of a repair.
        "flatten_covers_every_deep_member": all(ancestors[m] & minimal for m in deep),
    }


def live(target: int, bound: int | None = None) -> dict:
    tracked = tracked_files()

    def reader(p: str) -> str:
        with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
            return fh.read()

    return measure(
        FRONT_DOOR, read_links,
        lambda p: p.startswith(SHARD_DIR + "/") and p in tracked,
        lambda p: p.startswith(MEMBER_DIR) and p in tracked,
        reader,
        bound if bound is not None else declared_bound(FRONT_DOOR, reader),
        target,
        declared_basis(FRONT_DOOR, reader),
    )


def report(r: dict, as_json: bool) -> int:
    if as_json:
        json.dump(r, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0
    print(f"front door {FRONT_DOOR} · {r['pages']} page(s) · {r['members']} member(s) · "
          f"bound {r['bound']} B (read from the map's own header) · target {r['target']}")
    if r.get("basis"):
        b = r["basis"]
        print(f"BASIS — every figure below is a function of it, so QUOTE IT WITH THEM: "
              f"{b['facts']} facts · {b['question_keys']} question keys · {b['shards']} "
              f"shards.\n  A record carrying `answers:` keys is ONE OF ITS OWN INPUTS: "
              f"writing it moves this basis, so figures\n  taken before it exists reproduce "
              f"at NO commit. Re-run AFTER the record lands (`0076` §Context, `-2.40`).")

    print(f"\nDEPTH — the MINIMUM route, which is what --authority reports")
    for d, n in r["depth_hist"].items():
        print(f"  members at depth {d}: {n}")
    print(f"  reported index_depth = {r['depth']}")

    print(f"\nROUTE — the MAXIMUM route, which is what a reader can actually pay")
    for d, n in r["route_hist"].items():
        print(f"  members whose worst route is {d}: {n}")
    print(f"  worst actual route = {r['worst_route']}; "
          f"{r['members_paying_more_than_reported']} of {r['members']} members pay more "
          f"than the reported depth")

    print(f"\nEQUIVALENCE — is 'at the target' the same set as 'under a bucket that did "
          f"NOT split'?")
    print(f"  top-level nodes {r['top_level']} · split {len(r['split'])} · "
          f"unsplit {r['unsplit']}")
    print(f"  reachable from an unsplit node {r['via_unsplit']} · "
          f"measured at or under the target {r['at_target']}")
    print(f"  IDENTICAL: {r['equivalence_holds']}   "
          f"(false would mean a split node carries rows of its own, and the equivalence "
          f"decision 0079 rests on would need re-deriving)")

    print(f"\nFLATTEN — what reaching the target would cost")
    for m, ps in r["deep_members"].items():
        print(f"  past the target: {m}")
        print(f"    minimal parents ({len(ps)}): "
              + ", ".join(os.path.basename(p) for p in ps))
    if not r["deep_members"]:
        print("  every member is at or under the target; nothing to flatten")
    print(f"  {'node':<28}{'subtree row B':>15}{'x bound':>10}")
    for n, b in r["flatten_cost"].items():
        print(f"  {os.path.basename(n):<28}{b:>15}{b / r['bound']:>10.2f}")
    print(f"  MINIMAL flatten set: "
          + (", ".join(os.path.basename(n) for n in r["flatten_minimal"]) or "none")
          + f"  ⇒ {r['flatten_minimal_cost']} B")
    print(f"  flattening is AVAILABLE within the bound: {r['flatten_available']}")
    return 0


# ---------------------------------------------------------------------------------
# --self-test — rung R1 throughout (constructed graphs and swept parameters, so there
# is no substitution to mis-apply and negative_control.sh's `exit 9` cannot occur).
# ---------------------------------------------------------------------------------
def _fixture(graph: dict[str, list[str]], rows: dict[str, int] | None = None):
    """A constructed index: `graph` maps a page to its link targets."""
    rows = rows or {}

    def links(p):
        return graph.get(p, [])

    def reader(p):
        return "\n".join(["- x" * 1] * 0
                         + [f"- {'y' * 8}"] * (rows.get(p, 0)))

    return links, (lambda p: p.startswith("S/")), (lambda p: p.startswith("M/")), reader


def self_test() -> int:
    rows, failed = [], 0

    def check(rid: str, ok: bool, note: str) -> None:
        nonlocal failed
        rows.append((rid, ok, note))
        if not ok:
            failed += 1

    # S0 — the LIVE tree clears every floor FIRST (TOOLBOX.md §7's saturated-instrument
    # trap): a probe already floored reports nothing about the rows below it.
    try:
        r = live(target=2)
        check("S0", r["members"] > 0 and r["pages"] > 0,
              "the live map clears every floor before any constructed row is read")
    except Floor as exc:
        check("S0", False, f"the live map trips a floor: {exc}")
        r = None

    # S1 — a FLAT index: every member one step under a top-level leaf. Depth 2, nothing
    # split, nothing to flatten.
    links, isp, ism, rd = _fixture({"F": ["S/a", "S/b"],
                                    "S/a": ["M/1"], "S/b": ["M/2"]}, {"S/a": 3, "S/b": 3})
    f1 = measure("F", links, isp, ism, rd, bound=1000, target=2)
    check("S1", f1["depth"] == 2 and not f1["split"] and not f1["flatten_minimal"],
          "a flat index measures depth 2, 0 split nodes and an empty flatten set")

    # S2 — one member reachable ONLY under a split node: depth 3, and the flatten set is
    # that node and nothing else.
    g2 = {"F": ["S/a", "S/w"], "S/a": ["M/1"], "S/w": ["S/w__x"], "S/w__x": ["M/2"]}
    links, isp, ism, rd = _fixture(g2, {"S/a": 3, "S/w__x": 40})
    f2 = measure("F", links, isp, ism, rd, bound=1000, target=2)
    check("S2", f2["depth"] == 3 and f2["flatten_minimal"] == ["S/w"],
          "a member only under a split node measures depth 3 and names that node alone")

    # S3 — MIN AND MAX ARE DIFFERENT QUANTITIES, which is the whole reason ROUTE is a leg.
    # One member indexed under both a shallow leaf and a deep node.
    g3 = {"F": ["S/a", "S/w"], "S/a": ["M/1"], "S/w": ["S/w__x"], "S/w__x": ["M/1"]}
    links, isp, ism, rd = _fixture(g3, {"S/a": 3, "S/w__x": 3})
    f3 = measure("F", links, isp, ism, rd, bound=1000, target=2)
    check("S3", f3["depth"] == 2 and f3["worst_route"] == 3
          and f3["members_paying_more_than_reported"] == 1,
          "a member on two routes reports min 2 AND max 3 — a leg returning one number "
          "cannot pass both halves")

    # S4 — THE BOUND IS A SWEPT PARAMETER, so a flatten verdict returning a constant fails.
    links, isp, ism, rd = _fixture(g2, {"S/a": 3, "S/w__x": 40})
    lo = measure("F", links, isp, ism, rd, bound=100, target=2)
    hi = measure("F", links, isp, ism, rd, bound=100000, target=2)
    check("S4", lo["flatten_available"] is False and hi["flatten_available"] is True,
          "sweeping the bound flips flatten availability in both directions")

    # S5 — THE TARGET IS SWEPT TOO: at target 3 the same tree has nothing past it.
    at3 = measure("F", links, isp, ism, rd, bound=100, target=3)
    check("S5", not at3["deep_members"] and not at3["flatten_minimal"],
          "sweeping the target to 3 empties the deep set — the leg reads the target, "
          "not a constant")

    # S6 — EQUIVALENCE IS NOT A TAUTOLOGY. Give a split node rows of its own (a member
    # linked directly from it) and the two sets must come apart.
    g6 = {"F": ["S/a", "S/w"], "S/a": ["M/1"], "S/w": ["S/w__x", "M/3"], "S/w__x": ["M/2"]}
    links, isp, ism, rd = _fixture(g6, {"S/a": 3, "S/w__x": 40})
    f6 = measure("F", links, isp, ism, rd, bound=1000, target=2)
    check("S6", f6["equivalence_holds"] is False and f1["equivalence_holds"] is True,
          "a split node carrying a member of its own BREAKS the equivalence, and a clean "
          "trie holds it — the leg measures rather than restates its own definition")

    # F1 — DOCTRINE_ENFORCEMENT.md §9, delete the subject: no pages at all is a FLOOR,
    # never 'depth 1, all good'.
    links, isp, ism, rd = _fixture({"F": ["M/1"]}, {})
    try:
        measure("F", links, isp, ism, rd, bound=1000, target=2)
        check("F1", False, "an index that does not page returned a verdict")
    except Floor:
        check("F1", True, "an index that does not page trips a floor, never a verdict")

    # F2 — 0 members is a floor: a broken member predicate must not read as an empty
    # collection.
    links, isp, ism, rd = _fixture({"F": ["S/a"], "S/a": ["S/a__x"]}, {})
    try:
        measure("F", links, isp, ism, rd, bound=1000, target=2)
        check("F2", False, "a page tree reaching 0 members returned a verdict")
    except Floor:
        check("F2", True, "0 members trips a floor — the predicate is broken, not the tree")

    # F3 — THE BOUND ORACLE. A header that states no bound is a floor, not a default: a
    # default would let the flatten leg compare against a number the generator never wrote.
    try:
        declared_bound("F", lambda _p: "> **170** facts · **1656** question keys\n")
        check("F3", False, "a header with no declared bound returned a number")
    except Floor:
        check("F3", True, "a header stating no bound trips a floor rather than defaulting")

    # F4 — and the oracle is LIVE rather than inert: the real header states one, and it is
    # the number the conf declares.
    try:
        with open(os.path.join(ROOT, FRONT_DOOR), encoding="utf-8") as fh:
            head = fh.read(4096)
        conf = ""
        with open(os.path.join(ROOT, "knowledge-map/scripts/knowledge_map.conf"),
                  encoding="utf-8") as fh:
            conf = fh.read()
        m = re.search(r"KM_SHARD_BOUND:=(\d+)", conf)
        check("F4", m is not None
              and declared_bound(FRONT_DOOR, lambda _p: head) == int(m.group(1)),
              "the map's declared bound equals the one its own generator config sets")
    except (OSError, Floor) as exc:
        check("F4", False, f"the live bound oracle could not be read: {exc}")

    # F5 — THE BASIS LEG (`-2.40`). A header stating no basis is a floor, not a shrug: every
    # figure this probe prints is a function of it, so a run that cannot name it produces
    # numbers no reader can reproduce.
    try:
        declared_basis("F", lambda _p: "> some prose with no counts in it\n")
        check("F5", False, "a header stating no basis returned one")
    except Floor:
        check("F5", True, "a header stating no basis trips a floor — a figure with no basis "
                          "is unreproducible, which is what this leg exists to prevent")

    # F6 — and the basis is CROSS-CHECKED against the walk rather than reprinted. This is the
    # oracle the instrument did not build: the generator declares a shard count, the walk
    # counts what the root reaches, and a disagreement invalidates every figure below.
    links, isp, ism, rd = _fixture({"F": ["S/a", "S/b"],
                                    "S/a": ["M/1"], "S/b": ["M/2"]}, {"S/a": 3, "S/b": 3})
    ok_basis = measure("F", links, isp, ism, rd, bound=1000, target=2,
                       basis={"facts": 2, "question_keys": 6, "shards": 2})
    try:
        measure("F", links, isp, ism, rd, bound=1000, target=2,
                basis={"facts": 2, "question_keys": 6, "shards": 99})
        check("F6", False, "a declared shard count the walk contradicts returned a verdict")
    except Floor:
        check("F6", ok_basis["basis"]["shards"] == 2,
              "a declared shard count the walk contradicts trips a floor, and the agreeing "
              "one passes — proved in both directions, so the leg is live rather than inert")

    # F7 — the LIVE basis agrees with the live walk. Without this, F6 proves only that a
    # fabricated mismatch fires; it says nothing about the repository the probe reports on.
    try:
        lr = live(target=2)
        check("F7", lr["basis"]["shards"] == lr["pages"],
              f"the live map's declared shard count ({lr['basis']['shards']}) equals what "
              f"the root actually reaches ({lr['pages']})")
    except Floor as exc:
        check("F7", False, f"the live basis cross-check tripped: {exc}")

    print("km_navigation_depth_probe --self-test  (rung R1: constructed graphs and swept "
          "parameters)")
    for rid, ok, note in rows:
        print(f"  {rid:<4}{'PASS' if ok else 'FAIL'}  {note}")
    print(f"\n{len(rows) - failed} passed, {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--target", type=int, default=2,
                    help="navigation-depth target to measure against (swept in --self-test)")
    ap.add_argument("--bound", type=int, default=None,
                    help="override the per-file bound; default is the map's own header")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    try:
        return report(live(args.target, args.bound), args.json)
    except Floor as exc:
        print(f"km-navigation-depth: FLOOR: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
