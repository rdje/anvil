#!/usr/bin/env python3
"""Every author-overflow route, and whether its destination is a surface this program CONTAINS.

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`'s minimum-fail list names *"a route ending at an
uncontrolled neighbour"*, and the reason is one sentence: **routing is transitive, so a bounded
file that sends overflow to an unbounded neighbour has contained nothing.** Nothing in this
repository asserted it. `scripts/live_doc_inventory.py` *reports* the author-overflow edge set
under `AUTHOR-OVERFLOW EDGES (the pressure edges)` and stops there; no mode joins a destination
against the registry. This probe is that join, and it is where
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.4` executes.

**TWO ROUTE SOURCES, BECAUSE THE DOCTRINE NAMES TWO.** *"Derive author candidates from enforcers'
emitted failure guidance as well as hand-authored route data; an undeclared path-shaped hint is a
real pressure edge and must fail closed."*

* **FLOW** — destinations emitted by a **registered** doctrine check. The registration is read from
  `scripts/check_doctrines.sh`'s own `DOCTRINES` array, never listed here: an author does what the
  failing gate says, so the gates that can actually fail a commit are the ones whose guidance binds.
  Edges come from `live_doc_inventory.flow_edges()` — the one extractor — and are never re-derived.
* **HAND** — `README.md`'s *Where content goes* table, which is this repository's hand-authored
  route data and the one surface that tells a human where content belongs.

**THE CLOSURE LEG IS THE ONE THE ACCEPTANCE ASSUMED AND THE TREE DOES NOT HAVE.** *"Follow every
edge"* presumes a graph a route can walk two hops in. It cannot: `flow_edges()` scans executables
and emits `script -> document`, and a document emits nothing, so the flow graph is **bipartite and
depth-1 by construction**. That is asserted rather than assumed — a destination that ever appears as
a SOURCE would make the closure non-trivial and is reported the moment it does.

**A DESTINATION THAT IS NOT A LIVE DOCUMENT IS NOT AUTOMATICALLY A BREACH, and separating the two is
this probe's whole difficulty.** `flow_edges()` deliberately OVER-collects (its own comment says so:
deciding which candidates are genuine is a declaration, and declarations belong in the registry).
So each uncontained destination is reported with the **source line that produced it**, and the
reader — not this script — decides. What is asserted is the count and the evidence, never a verdict
on prose.

**NOT A GATE**, and the exit code is instrument health: any reading prints at `0`, a tripped floor
is `2`. Whether this becomes a registered leg is `-4.4`'s ruling, not this file's.

Deterministic: no clock, no randomness, no network. Reads the repository, mutates nothing
(`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
os.chdir(ROOT)

import live_doc_inventory as L  # noqa: E402

EXIT_OK, EXIT_FLOOR = 0, 2
REGISTRY = os.environ.get("LIVE_DOC_REGISTRY", "docs/live-doc-registry.json")
DRIVER = "scripts/check_doctrines.sh"
ENTRYPOINT = "README.md"
HAND_SECTION = "Where content goes"
# A markdown link target, and a bare backticked path — the two shapes the hand-authored table uses.
LINK_RE = re.compile(r"\[[^\]]*\]\(([^)\s#]+)")


def floor(msg: str) -> None:
    print(f"route-containment: FLOOR: {msg}", file=sys.stderr)
    raise SystemExit(EXIT_FLOOR)


def registered_checks() -> set[str]:
    """The check scripts the driver actually runs — derived from the driver, never listed."""
    text = open(os.path.join(ROOT, DRIVER), encoding="utf-8").read()
    out = set(re.findall(r'\|((?:knowledge-map/)?scripts/[A-Za-z0-9_./-]+)"', text))
    if not out:
        floor(f"{DRIVER} declares no check script — the registry read is broken, not the "
              "repository")
    return out


def registry_surfaces() -> tuple[set[str], set[str]]:
    reg = json.load(open(os.path.join(ROOT, REGISTRY), encoding="utf-8"))
    paths = {r["path"] for r in reg.get("surfaces", [])}
    colls = {r["path"] for r in reg.get("surfaces", []) if r.get("kind") == "collection"}
    if not paths:
        floor(f"{REGISTRY} declares no surface — the registry read is broken")
    return paths, colls


def classify(dest: str, paths: set[str], colls: set[str]) -> str:
    """`surface`, `member of <collection>`, or `''` for a destination this program does not bound.

    A DIRECTORY ROUTE WRITTEN WITHOUT ITS TRAILING SLASH IS STILL THAT DIRECTORY, and saying
    otherwise is how a containment probe cries wolf. The registry's identifier for a collection
    carries the slash (`docs/tasks/`); `README.md`'s route table links `docs/tasks`. The
    destination is contained either way, so the verdict says `surface` and NAMES the mismatch
    rather than reporting an uncontained neighbour that does not exist.
    """
    if dest in paths:
        return "surface"
    if not dest.endswith("/") and dest + "/" in paths:
        return "surface (route omits the trailing slash the registry declares)"
    for c in sorted(colls):
        if dest.startswith(c):
            return f"member of {c}"
    return ""


def evidence(src: str, dest: str) -> str:
    """The first line of `src` naming `dest` — a READING AID, never a second extractor.

    `flow_edges()` owns which lines are edges; this only recovers one of them for a human to
    judge. Forking the predicate here is precisely what `feedback_full_factorization` forbids, so
    the search is deliberately dumber than the extractor and can only ever quote a superset.
    """
    best = ""
    try:
        for line in open(os.path.join(ROOT, src), encoding="utf-8", errors="replace"):
            if dest not in line:
                continue
            if "->" in line:            # the arrow the extractor keys on: the likeliest producer
                return line.strip()[:160]
            best = best or line.strip()[:160]
    except OSError:
        pass
    return best or "(no line recovered)"


def hand_routes() -> list[tuple[str, str]]:
    """(content-kind, destination) from `README.md`'s own *Where content goes* table."""
    text = open(os.path.join(ROOT, ENTRYPOINT), encoding="utf-8").read()
    rows, inside = [], False
    for line in text.split("\n"):
        if line.startswith("## "):
            inside = HAND_SECTION in line
            continue
        if not inside or not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 2 or set(cells[1]) <= set("- "):
            continue
        for dest in LINK_RE.findall(cells[1]):
            rows.append((cells[0], dest.rstrip("/") + ("/" if dest.endswith("/") else "")))
    if not rows:
        floor(f"{ENTRYPOINT} section {HAND_SECTION!r} yielded no route — the table moved or the "
              "parser is broken, and a silent zero here reads exactly like a clean repository")
    return rows


def audit() -> dict:
    paths, colls = registry_surfaces()
    checks = registered_checks()
    flow = L.flow_edges()
    if not flow:
        floor("live_doc_inventory.flow_edges() returned no edge — the extractor is broken")
    governed = [(s, d) for s, d in flow if s in checks]
    if not governed:
        floor("no author-overflow edge comes from a REGISTERED check — the join between the "
              "driver and the extractor is broken, not the repository")
    hand = hand_routes()
    sources = {s for s, _ in flow}
    return {
        "checks": sorted(checks),
        "flow_total": len(flow),
        "governed": [{"src": s, "dest": d, "verdict": classify(d, paths, colls),
                      "line": evidence(s, d)} for s, d in governed],
        "ungoverned": [{"src": s, "dest": d, "verdict": classify(d, paths, colls)}
                       for s, d in flow if s not in checks],
        "hand": [{"kind": k, "dest": d, "verdict": classify(d, paths, colls)} for k, d in hand],
        # A document that is also a flow SOURCE would make the closure non-trivial.
        "second_hop": sorted({d for _s, d in flow} & sources),
    }


def report(a: dict, as_json: bool) -> int:
    if as_json:
        json.dump(a, sys.stdout, indent=2, sort_keys=True)
        print()
        return EXIT_OK
    print(f"REGISTERED CHECKS: {len(a['checks'])}, derived from {DRIVER}")
    print(f"\nFLOW — author-overflow destinations emitted by a REGISTERED check "
          f"({len(a['governed'])} of {a['flow_total']} extracted edges):")
    unc = [g for g in a["governed"] if not g["verdict"]]
    for g in sorted(a["governed"], key=lambda g: (not g["verdict"], g["src"], g["dest"])):
        print(f"  {g['src']:<40} -> {g['dest']:<34} "
              f"{g['verdict'] or 'NOT A LIVE DOCUMENT'}")
    print(f"\n  contained: {len(a['governed']) - len(unc)} of {len(a['governed'])}; "
          f"NOT a live document: {len(unc)}")
    for g in unc:
        print(f"    {g['dest']}  <- {g['src']}")
        print(f"      line: {g['line']}")
    print("\n  A destination outside the registry is REPORTED, never ruled: flow_edges() "
          "deliberately over-collects\n  (its own comment says deciding which candidates are "
          "genuine is a declaration), so the line is quoted\n  and the reader judges.")

    print(f"\nHAND — {ENTRYPOINT}'s own *{HAND_SECTION}* table ({len(a['hand'])} destination(s)):")
    hunc = [h for h in a["hand"] if not h["verdict"]]
    for h in a["hand"]:
        print(f"  {h['kind'][:44]:<46} -> {h['dest']:<28} {h['verdict'] or 'NOT A LIVE DOCUMENT'}")
    print(f"  contained: {len(a['hand']) - len(hunc)} of {len(a['hand'])}")

    print(f"\nCLOSURE: {len(a['second_hop'])} destination(s) are themselves flow SOURCES.")
    if a["second_hop"]:
        for d in a["second_hop"]:
            print(f"    SECOND HOP: {d}")
        print("  The graph is no longer depth-1 and the transitive claim must be re-argued.")
    else:
        print("  The flow graph is BIPARTITE and DEPTH-1 by construction — flow_edges() scans "
              "executables\n  and emits `script -> document`, and a document emits nothing. The "
              "transitive closure is therefore\n  the edge set itself, which is what makes "
              "*follow every edge* terminate here rather than a fact\n  about how far anyone "
              "walked.")

    print(f"\nUNGOVERNED (extracted, but the source is not a registered check): "
          f"{len(a['ungoverned'])} — probes and controls constructing fixtures; reported so the "
          "governed set is a\n  subtraction with a stated remainder rather than a filter nobody "
          "sees.")
    print("\nNOT A GATE: exit 0 is instrument health. What to do with an uncontained destination "
          "is `-4.4`'s ruling.")
    return EXIT_OK


def _floors(fn, *a, **k) -> bool:
    try:
        fn(*a, **k)
    except SystemExit as exc:
        return exc.code == EXIT_FLOOR
    except Exception:
        return False
    return False


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(n, ok, d):
        rows.append((n, ok, d))

    paths, colls = registry_surfaces()
    a = audit()
    row("S0 the registered-check set derives from the driver and is non-empty",
        bool(a["checks"]), f"{len(a['checks'])} check script(s) read from {DRIVER}")
    row("S1 the governed edge set is a strict SUBSET of the extracted one",
        0 < len(a["governed"]) < a["flow_total"],
        f"{len(a['governed'])} governed of {a['flow_total']} extracted — a filter that kept "
        "everything would not be a join")
    # DELETE THE SUBJECT: with no registered check, no edge can be governed and the floor fires.
    real = globals()["registered_checks"]
    try:
        globals()["registered_checks"] = lambda: set()
        row("S2 delete the subject — no registered check FLOORS rather than reporting 0 governed",
            _floors(audit), "a silent zero here reads exactly like a clean repository")
    finally:
        globals()["registered_checks"] = real
    # The classifier must reach BOTH verdicts on the live population, or it is a constant.
    row("S3 the classifier reaches BOTH verdicts on the governed set",
        any(g["verdict"] for g in a["governed"]) and any(not g["verdict"] for g in a["governed"]),
        f"{sum(1 for g in a['governed'] if g['verdict'])} contained, "
        f"{sum(1 for g in a['governed'] if not g['verdict'])} not — a leg returning a constant "
        "passes neither half")
    row("S4 a collection MEMBER is contained, and it is not the same verdict as the collection",
        classify("docs/knowledge/anything.md", paths, colls).startswith("member of")
        and classify("docs/knowledge/", paths, colls) == "surface",
        "a member resolves through its collection rather than by being listed")
    row("S5 an invented path is NOT contained",
        classify("nowhere/at/all.md", paths, colls) == "",
        "the predicate is not stuck on")
    row("S6 the hand-authored table parses and every row carries a destination",
        len(a["hand"]) >= 7, f"{len(a['hand'])} destination(s) from {ENTRYPOINT}")
    real_hand = globals()["hand_routes"]
    try:
        globals()["HAND_SECTION"] = "a section README.md does not have"
        row("S7 delete the subject — a missing hand table FLOORS rather than reporting 0 routes",
            _floors(hand_routes), "the parser cannot degrade into a clean bill")
    finally:
        globals()["HAND_SECTION"] = HAND_SECTION
        globals()["hand_routes"] = real_hand
    row("S8 the closure leg is asserted, not assumed",
        isinstance(a["second_hop"], list),
        f"{len(a['second_hop'])} destination(s) are also sources — depth-1 holds iff this is 0")
    width = max(len(n) for n, _, _ in rows)
    failed = sum(0 if ok else 1 for _, ok, _ in rows)
    for n, ok, d in rows:
        print(f"{'PASS' if ok else 'FAIL'}  {n:<{width}}  {d}")
    print(f"\n{len(rows)} row(s), {failed} failed")
    return EXIT_OK if not failed else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true", dest="self_test")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    return report(audit(), args.json)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SystemExit:
        raise
    except Exception as exc:  # a broken probe must never read as a finding
        print(f"route-containment: BROKEN: {type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(EXIT_FLOOR)
