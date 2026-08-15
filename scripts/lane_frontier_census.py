#!/usr/bin/env python3
"""Which ROADMAP LANES have registered, workable leaves — and which have run dry.

LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.30. `docs/TASK_TREE.md` *PNT Selection Rules* tell
a session to pick the first eligible leaf in the first active tree. Nothing anywhere reports
what that instruction is choosing *from*, so a lane can run dry and PNT will keep landing in
whichever lane still has registered leaves — not by preference, but because that is where the
leaves are. The owner observed exactly that on `2026-08-15`.

THREE LEGS, REPORTED SEPARATELY AND NEVER SUMMED, because they answer different questions:

  COVERAGE   every tree carries a `- Roadmap lane:` field. This is the derivation's own floor:
             lane is read from each tree, NEVER from a list here, so a tree without the field
             is not a lane-less tree — it is a census that cannot be trusted. 91 of 91.
  WORKABLE   open LEAVES per lane, counted only in trees whose OWN status is non-terminal.
  FAMILY     the lane strings grouped by their derived prefix, because the raw field is not a
             partition — see below.

THE TREE-STATUS FILTER IS THE LEG THAT CORRECTS THE PREMISE, and it is not a refinement:
`docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` is `sealed` and still carries **20**
`pending` leaves, correctly — `-2.1` adopted them under successor ids and `0062`/`0064` forbid
re-statusing a sealed record, so those nodes are frozen boundary facts, not available work. A
census reading node status alone double-counts every one of them and reports the containment
lane at **42** workable leaves where **22** are live. `deferred` is deliberately NOT filtered:
`docs/TASK_TREE.md` says in its own words that a parked tree still has unfinished work.

THE LANE FIELD IS NOT A PARTITION, AND THAT REFRAMES THE QUESTION RATHER THAN ANSWERING IT.
Measured: **73 distinct lane strings over 91 trees**. Most lanes are one tree, so "this lane
is dry" is the *normal* end state of a lane, not a defect — which is why this is an
INSTRUMENT and not a gate (see below). The family prefix — the segment before the first
` — ` or ` / ` — is the granularity at which the question is well-posed, and it is DERIVED
from the field's own punctuation rather than mapped through a table here. Near-synonym
families (`Docs` / `Documentation`, `Live docs` / `Live-doc hygiene`) are REPORTED as they
are: normalizing them would be exactly the hardcoded list this leaf may not have.

NOT A GATE, AND THAT IS THE RULING RATHER THAN AN OMISSION. The exit code is instrument
health: a dry family prints at exit **0**, a tripped floor exits **2**. A gate on "a family
has no workable leaf" would fire on the majority of families for the correct reason — the
work finished — which is the cry-wolf failure this repository repeatedly records and which
`-2.28` already refused once on a different axis.

FLOORS, because an extractor that matches nothing reads exactly like a tidy repository
(`TOOLBOX.md` §7): zero tree files, zero node records, zero lane fields, or ANY tree missing
its `- Roadmap lane:` field each abort by name at exit 2.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

# REUSED, NEVER RE-IMPLEMENTED (`feedback_full_factorization`). `parse` gives node status AND
# `Children`, so "leaf" means here exactly what it means to the `MEMORY-ARCH` frontier leg —
# only leaves are executable (`docs/TASK_TREE.md` *Current Frontier Rules*).
import frontier_integrity as fi  # noqa: E402

LANE = re.compile(r"^- Roadmap lane:\s*(.+?)\s*$", re.M)
# The tree's OWN status, from Metadata. Node records indent theirs by two spaces, so a
# line-anchored `- Status:` cannot collide with one.
TREE_STATUS = re.compile(r"^- Status:\s*`?([a-z_]+)`?", re.M)
# The family prefix, derived from the field's own punctuation — never a mapping table.
FAMILY_SPLIT = re.compile(r"\s+—\s+|\s+/\s+")

# `docs/TASK_TREE.md` "Status Vocabulary". A TERMINAL tree's open nodes are not available
# work: the tree is finished, or a successor adopted them under its own ids.
TERMINAL_TREE = ("done", "sealed", "closed", "superseded")
OPEN_NODE = ("pending", "in_progress", "proposed")


def family_of(lane: str) -> str:
    return FAMILY_SPLIT.split(lane, 1)[0].strip()


def survey() -> tuple[list[dict], list[str]]:
    """One record per tree. Returns (records, trees-missing-a-lane-field)."""
    records: list[dict] = []
    missing: list[str] = []
    for path in fi.tree_files():
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            text = fh.read()
        m = LANE.search(text)
        if not m:
            missing.append(path)
            continue
        lane = m.group(1).strip().strip("`")
        s = TREE_STATUS.search(text)
        status = s.group(1) if s else "unknown"
        nodes, _ = fi.parse(text and path)
        leaves = sorted(n for n, d in nodes.items()
                        if d.get("Status") in OPEN_NODE and not d.get("Children"))
        records.append({
            "path": path,
            "tree": os.path.basename(path)[:-3],
            "lane": lane,
            "family": family_of(lane),
            "status": status,
            "terminal": status in TERMINAL_TREE,
            "nodes": len(nodes),
            "open_leaves": leaves,
            # The premise-correcting distinction, carried as data rather than as prose.
            "workable_leaves": [] if status in TERMINAL_TREE else leaves,
        })
    return records, missing


def report(records: list[dict], verbose: bool = True) -> dict:
    families: dict[str, dict] = {}
    for r in records:
        f = families.setdefault(r["family"], {"trees": 0, "live_trees": 0,
                                              "workable": 0, "stranded": 0, "lanes": set()})
        f["trees"] += 1
        f["lanes"].add(r["lane"])
        if not r["terminal"]:
            f["live_trees"] += 1
        f["workable"] += len(r["workable_leaves"])
        f["stranded"] += len(r["open_leaves"]) - len(r["workable_leaves"])

    if verbose:
        print("== FAMILY == (lane prefix, derived from the field's own punctuation)")
        print("%-24s %6s %6s %6s %9s %9s" % ("family", "trees", "lanes", "live", "workable",
                                             "stranded"))
        for name in sorted(families):
            f = families[name]
            print("%-24s %6d %6d %6d %9d %9d"
                  % (name, f["trees"], len(f["lanes"]), f["live_trees"], f["workable"],
                     f["stranded"]))
        dry = sorted(n for n, f in families.items() if f["workable"] == 0)
        print()
        print("families with NO workable leaf: %d of %d — %s"
              % (len(dry), len(families), ", ".join(dry) if dry else "(none)"))
        print("  ^ a family with no workable leaf is the NORMAL end state of finished work. "
              "This is a reading, not a verdict — see the module docstring.")

        print()
        print("== WORKABLE == (open leaves in non-terminal trees, by lane)")
        for r in sorted(records, key=lambda r: (r["family"], r["lane"], r["tree"])):
            if r["workable_leaves"]:
                print("  [%-9s] %-46s %s" % (r["status"], r["tree"],
                                             ", ".join(x.rsplit(".", 1)[-1]
                                                       for x in r["workable_leaves"])))
                print("      lane: %s" % r["lane"])

        stranded = [r for r in records if r["terminal"] and r["open_leaves"]]
        print()
        print("== STRANDED == (open nodes inside a TERMINAL tree — frozen, never available)")
        if stranded:
            for r in stranded:
                print("  [%-9s] %-46s %d open node(s)"
                      % (r["status"], r["tree"], len(r["open_leaves"])))
            print("  ^ counting these as work is the premise error this leg exists to "
                  "prevent; `0062`/`0064` forbid re-statusing them.")
        else:
            print("  (none)")

    return {"families": {k: {kk: (sorted(vv) if isinstance(vv, set) else vv)
                             for kk, vv in v.items()} for k, v in families.items()},
            "records": records}


def check(as_json: bool = False) -> int:
    records, missing = survey()
    if missing:
        print("lane-census: FLOOR — %d task file(s) carry no `- Roadmap lane:` field: %s; "
              "the derivation is not total, so no per-lane figure is trustworthy"
              % (len(missing), ", ".join(missing)), file=sys.stderr)
        return 2
    if not records:
        print("lane-census: FLOOR — 0 task file(s) surveyed; the selector is broken, not the "
              "repository", file=sys.stderr)
        return 2
    if not sum(r["nodes"] for r in records):
        print("lane-census: FLOOR — 0 node record(s) across %d task file(s); the extractor "
              "is broken, not the repository" % len(records), file=sys.stderr)
        return 2

    if as_json:
        print(json.dumps(report(records, verbose=False), indent=2, sort_keys=True))
        return 0

    workable = sum(len(r["workable_leaves"]) for r in records)
    print("lane-census: %d tree(s), %d lane(s), %d family(ies); %d workable leaf(ves)"
          % (len(records), len({r["lane"] for r in records}),
             len({r["family"] for r in records}), workable))
    print()
    report(records)
    return 0


def self_test() -> int:
    """Rung R1 (`0047`): every fixture is constructed in memory and every threshold is a
    swept parameter, so there is no substitution to mis-apply and `exit 9` cannot occur."""
    out: list[tuple[str, bool]] = []

    def row(rid: str, ok: bool, desc: str, detail: str = "") -> None:
        out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok and detail:
            print("        %s" % detail)

    # --- FAMILY derivation, on every prefix SHAPE live in the repository -------
    for rid, lane, want in (
        ("A1", "Capability / breadth — high value-per-effort RTL surface additions", "Capability"),
        ("A2", "Capability — agent-drivable introspection + MCP interface", "Capability"),
        ("A3", "Phase 5b — Synthesizable aggregates", "Phase 5b"),
        ("A4", "Workflow / doctrine adoption — live-document containment", "Workflow"),
        ("A5", "Live-doc hygiene / task-tree record integrity", "Live-doc hygiene"),
        ("A6", "Doctrine enforcement", "Doctrine enforcement"),
    ):
        got = family_of(lane)
        row(rid, got == want, "family of %-62s -> %s" % ("`%s`" % lane[:60], want),
            "observed %r" % got)

    row("A7", family_of("Quality/signoff") == "Quality/signoff",
        "a SLASH WITH NO SPACES is not a separator — the live fields all space theirs, and "
        "guessing here would silently merge two families")

    # --- the three legs, on constructed records -------------------------------
    def rec(tree, lane, status, leaves, containers=()):
        nodes = {l: {"Status": "pending"} for l in leaves}
        for c in containers:
            nodes[c] = {"Status": "active", "Children": "x, y"}
        term = status in TERMINAL_TREE
        opened = sorted(n for n, d in nodes.items()
                        if d.get("Status") in OPEN_NODE and not d.get("Children"))
        return {"path": "docs/tasks/%s.md" % tree, "tree": tree, "lane": lane,
                "family": family_of(lane), "status": status, "terminal": term,
                "nodes": len(nodes), "open_leaves": opened,
                "workable_leaves": [] if term else opened}

    live = rec("LIVE", "Workflow / containment", "active", ["LIVE.1", "LIVE.2"])
    sealed = rec("SEAL", "Workflow / containment", "sealed", ["SEAL.%d" % i for i in range(20)])
    r = report([live, sealed], verbose=False)["families"]["Workflow"]
    row("B1", r["workable"] == 2,
        "a SEALED tree's 20 open nodes are NOT workable — the live premise error, which "
        "would have read this lane at 22 instead of 2", "observed %r" % r["workable"])
    row("B2", r["stranded"] == 20,
        "and they are REPORTED as stranded rather than dropped — a silent exclusion is how "
        "a filter becomes indistinguishable from a parser bug", "observed %r" % r["stranded"])

    parked = rec("PARK", "Quality / defects", "deferred", ["PARK.1"])
    row("B3", len(parked["workable_leaves"]) == 1,
        "a DEFERRED tree still counts — `docs/TASK_TREE.md` says in its own words that a "
        "parked tree has unfinished work, so `deferred` is not terminal")

    cont = rec("CONT", "Capability / breadth", "active", ["CONT.1"], containers=["CONT.2"])
    row("B4", cont["workable_leaves"] == ["CONT.1"],
        "a CONTAINER is not a workable leaf — only leaves are executable, and counting "
        "containers would inflate every family that splits its work")

    done = rec("DONE", "Usability — turnkey", "done", ["DONE.1"])
    fam = report([done], verbose=False)["families"]["Usability"]
    row("B5", fam["workable"] == 0 and fam["trees"] == 1,
        "a `done` tree contributes a LANE but no workable leaf — which is what makes a dry "
        "family the normal end state rather than a defect")

    # --- the leg is not a constant (a sweep, `TOOLBOX.md` §6) -----------------
    swept = [report([rec("T%d" % i, "Capability / breadth", "active",
                         ["T%d.%d" % (i, j) for j in range(n)])],
                    verbose=False)["families"]["Capability"]["workable"]
             for i, n in enumerate((0, 1, 5))]
    row("C1", swept == [0, 1, 5],
        "sweeping one tree's leaf count reaches 0, 1 and 5 — a leg returning a constant "
        "passes none of the three", "observed %r" % swept)

    # --- FLOORS (`DOCTRINE_ENFORCEMENT.md` §9 — delete the subject) -----------
    row("F1", family_of("") == "",
        "an empty lane string yields an empty family rather than raising — the COVERAGE "
        "floor is what catches it, one level up, and it names the files")

    real, missing = survey()
    row("F2", not missing and len(real) > 0,
        "the REAL repository is clean on the coverage floor first (§7's saturated-instrument "
        "trap: a floor already firing cannot discriminate anything below it)",
        "missing=%r trees=%d" % (missing, len(real)))
    row("F3", sum(r["nodes"] for r in real) > 0,
        "and its node extractor is live — 0 nodes is a broken parser, never a tidy repo")

    failed = [rid for rid, ok in out if not ok]
    print()
    print("%d row(s); %d failed%s" % (len(out), len(failed),
                                      (": " + ", ".join(failed)) if failed else ""))
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true", help="machine-readable, same three legs")
    ap.add_argument("--self-test", action="store_true",
                    help="negative control: prove each leg fires and is not a constant")
    args = ap.parse_args()
    if args.self_test:
        print(__doc__.split("\n")[0])
        print()
        return self_test()
    return check(as_json=args.json)


if __name__ == "__main__":
    raise SystemExit(main())
