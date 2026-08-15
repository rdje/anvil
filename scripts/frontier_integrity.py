#!/usr/bin/env python3
"""Every task tree's `## Current Frontier` is single-valued and agrees with its own nodes.

LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.26. `MEMORY_ARCHITECTURE.md` §5 makes this the
load-bearing read of the whole resume path — *"open the active task-tree unit (B) → its
frontier row IS the precise next step"* — and `docs/TASK_TREE.md`'s PNT Selection Rules
turn that into an instruction: *"pick the first eligible leaf in that file's Current
Frontier"*. A table offering TWO rows numbered `1`, or a row whose Status contradicts the
node it names, makes that instruction ambiguous, and a cold session resolving it the wrong
way re-implements work that already landed. `.12a` found three such rows; nothing checked
them.

THE FOUR ASSERTIONS ARE DELIBERATELY CONVENTION-INDEPENDENT, and that boundary was drawn
from a measurement rather than from taste. Two frontier conventions are in live use here:

    A  a closed leaf's row keeps its record and drops its order to `—`   18 trees
    B  a closed leaf's row keeps its ORDER and updates its Status         32 trees

A first cut of this check also asserted that the order column forms `1..N`. Under
convention B a gap is the ordinary residue of a split — `COVERAGE-STEERED-GENERATION` runs
`1,2,3,6,7,…` because `.4b`/`.5` were renumbered years of commits ago — so that assertion
would have "repaired" 32 trees into a convention they never adopted. It is NOT asserted.
What is asserted holds under both:

  1. `duplicate-row`      one leaf id, at most one row.
  2. `duplicate-order`    one order number, at most one row. Two rows cannot both be next.
  3. `status-drift`       the row's Status cell IS the node's `Status:` field, not a copy
                          of it that ages. Either direction is a breach; which side is
                          stale is a judgement the checker refuses to make.
  4. `container-ordered`  a container never occupies an ORDERED slot (`docs/TASK_TREE.md`
                          Current Frontier Rules). A `—` record row for a split container
                          is fine: `—` rows are the table's record half, the ordered rows
                          are its frontier — the mixed surface `0042` classified.

FLOORS, because a parser that matches nothing reads exactly like a clean repository
(`TOOLBOX.md` §7). Zero tree files, zero frontier tables, zero node records or zero rows
each abort by name with exit 2, distinct from a violation's exit 1.

Deterministic: no clock, no randomness, no network. Reads the repository and git;
mutates nothing (DOCTRINE_ENFORCEMENT.md §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NODE_ID = re.compile(r"^- ID: `([^`]+)`\s*$")
# THE STATUS TOKEN, NOT THE WHOLE FIELD, AND THE DIFFERENCE WAS A FALSE POSITIVE THIS
# CHECK REPORTED ON ITS FIRST LIVE RUN. Two `EVIDENCE-BANK-DURABILITY` nodes write
# `Status: `done` (`2026-07-30`)` — a dated decoration after the token. Reading the field
# whole made the node's status literally "done` (`2026-07-30`)" and manufactured a
# `status-drift` against a row that agreed with it. The node is not wrong; the parser was.
# Take the FIRST backticked token and let the decoration be prose — and check the token
# against the closed vocabulary instead, so tolerating a decoration never tolerates a
# status `docs/TASK_TREE.md` does not define.
NODE_STATUS = re.compile(r"^  Status:\s*`?([a-z_]+)`?")
NODE_CHILDREN = re.compile(r"^  Children:\s*(.+?)\s*$")
# docs/TASK_TREE.md "Status Vocabulary" — the closed set, plus `sealed`, added at `.16b3a`.
VOCABULARY = ("proposed", "active", "pending", "in_progress", "blocked", "done",
              "deferred", "superseded", "sealed")
FRONTIER = re.compile(r"^## Current Frontier$(.*?)^## ", re.S | re.M)
# THE FRONTIER-ROW LEAF GRAMMAR, AND IT MUST ADMIT EVERY DEPTH `docs/TASK_TREE.md` DOES.
# `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.28`: this was `[A-Z0-9-]+\.[0-9A-Za-z]+` —
# exactly ONE dot — while *ID Rules* define `<TREE>.1.1.1` to arbitrary depth and `NODE_ID`
# above reads a node id of any depth. The two sides of the comparison were therefore parsed
# at different depths, and a row the pattern rejected was not reported: it was silently
# dropped, so all four assertions below said NOTHING about it. Measured before the widening:
# **47 of 317** frontier rows (14.8 %) across 8 trees were invisible, and the check's own
# report — `270 row(s); 0 violation(s)` — printed the accepted count with no hint that a
# seventh of its subject was missing. Widening found **0** new violations, so nothing was
# being masked on the day it was fixed; what was wrong is that nothing *could* have been.
# The self-test could not have caught it by construction — its fixtures are `rows` dicts fed
# straight to `violations()`, so they bypass this extractor entirely, which is why `P1`–`P5`
# below exercise `parse_text` itself.
ROW_LEAF = re.compile(r"[A-Z0-9-]+(?:\.[0-9A-Za-z]+)+")
# A GFM row splits on every UNESCAPED pipe — a code span gives a pipe no protection, which
# is the whole subject of the TABLE-RENDER-FIDELITY doctrine. Same split that doctrine uses.
CELL_SPLIT = re.compile(r"(?<!\\)\|")
ROW_SHAPED = re.compile(r"^ {0,3}\|")
DASH = ("—", "-", "")
TEMPLATE = "docs/tasks/TEMPLATE.md"


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def tree_files() -> list[str]:
    """Derived from the tree, never a list: `git ls-files`, minus the template."""
    return sorted(p for p in sh("git", "ls-files", "docs/tasks").splitlines()
                  if p.endswith(".md") and p != TEMPLATE)


def parse(path: str) -> tuple[dict[str, dict[str, str]], list[dict]]:
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        return parse_text(fh.read())


def parse_text(text: str) -> tuple[dict[str, dict[str, str]], list[dict]]:
    """The extractor, split out from the file read so the self-test can reach it.

    `parse()` used to do both, which is exactly why the `ROW_LEAF` defect above survived
    eleven control rows: a fixture built as `rows` dicts never runs this code."""
    nodes: dict[str, dict[str, str]] = {}
    current = None
    for line in text.split("\n"):
        m = NODE_ID.match(line)
        if m:
            current = m.group(1)
            nodes.setdefault(current, {})
            continue
        if current:
            s = NODE_STATUS.match(line)
            if s:
                nodes[current].setdefault("Status", s.group(1))
            c = NODE_CHILDREN.match(line)
            if c:
                nodes[current].setdefault("Children", c.group(1))

    rows: list[dict] = []
    sec = FRONTIER.search(text)
    if sec:
        for line in sec.group(1).split("\n"):
            if not ROW_SHAPED.match(line):
                continue
            cells = [c.strip() for c in CELL_SPLIT.split(line)]
            # leading/trailing empties from the delimiting pipes
            cells = [c for c in cells[1:]] if cells and cells[0] == "" else cells
            if len(cells) < 3:
                continue
            order, leaf, status = cells[0], cells[1].strip("`"), cells[2].strip("`")
            if not ROW_LEAF.fullmatch(leaf):
                continue          # the header row, the `---` rule, and any prose line
            rows.append({"order": None if order in DASH else order,
                         "leaf": leaf, "status": status})
    return nodes, rows


def violations(path: str, nodes: dict, rows: list[dict]) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    seen: dict[str, int] = {}
    orders: dict[str, str] = {}
    for r in rows:
        seen[r["leaf"]] = seen.get(r["leaf"], 0) + 1
    for leaf, n in sorted(seen.items()):
        if n > 1:
            out.append(("duplicate-row", "%s appears in %d rows — a frontier is a set, not "
                                         "a journal" % (leaf, n)))
    for r in rows:
        if r["order"] is None:
            continue
        if r["order"] in orders:
            out.append(("duplicate-order",
                        "order %s is claimed by both %s and %s — two rows cannot both be "
                        "next" % (r["order"], orders[r["order"]], r["leaf"])))
        else:
            orders[r["order"]] = r["leaf"]
        node = nodes.get(r["leaf"])
        if node is None:
            out.append(("unknown-leaf", "%s is ordered but declares no `- ID:` node"
                        % r["leaf"]))
            continue
        if node.get("Children"):
            out.append(("container-ordered",
                        "%s is a container (Children: %s) in ordered slot %s — "
                        "`docs/TASK_TREE.md` Current Frontier Rules"
                        % (r["leaf"], node["Children"], r["order"])))
    for r in rows:
        node = nodes.get(r["leaf"])
        if node and node.get("Status") and node["Status"] not in VOCABULARY:
            out.append(("status-vocabulary",
                        "%s declares `%s`, which is not one of `docs/TASK_TREE.md`'s nine "
                        "statuses" % (r["leaf"], node["Status"])))
        if node and node.get("Status") and node["Status"] != r["status"]:
            out.append(("status-drift",
                        "%s: the row says `%s`, its node says `%s` — one of them is stale "
                        "and the reader cannot tell which"
                        % (r["leaf"], r["status"], node["Status"])))
    return out


def check(verbose: bool = True) -> int:
    files = tree_files()
    if not files:
        print("frontier-integrity: FLOOR — 0 tracked task files; the selector is broken, "
              "not the repository", file=sys.stderr)
        return 2
    tables = nodes_total = rows_total = 0
    findings: list[tuple[str, str, str]] = []
    for path in files:
        nodes, rows = parse(path)
        nodes_total += len(nodes)
        if rows:
            tables += 1
            rows_total += len(rows)
        for kind, msg in violations(path, nodes, rows):
            findings.append((path, kind, msg))
    for label, value in (("frontier tables", tables), ("node records", nodes_total),
                         ("frontier rows", rows_total)):
        if not value:
            print("frontier-integrity: FLOOR — 0 %s parsed across %d task file(s); the "
                  "extractor is broken, not the repository" % (label, len(files)),
                  file=sys.stderr)
            return 2
    if verbose:
        for path, kind, msg in findings:
            print("frontier-integrity: %s: %s: %s" % (path, kind, msg), file=sys.stderr)
        print("frontier-integrity: %s: %d tree(s), %d frontier table(s), %d row(s), "
              "%d node record(s); %d violation(s)"
              % ("FAIL" if findings else "ok", len(files), tables, rows_total,
                 nodes_total, len(findings)),
              file=sys.stderr if findings else sys.stdout)
    return 1 if findings else 0


def self_test() -> int:
    """Prove each assertion FIRES, and — the half that matters — stays SILENT on the near
    misses that separate a defect from a convention. Rung R1 (`0047`): constructed
    fixtures held in memory, no file is touched, so `exit 9` cannot occur."""
    rows_out: list[tuple[str, bool]] = []

    def case(rid: str, nodes: dict, rows: list[dict], want: set[str], desc: str) -> None:
        got = {k for k, _ in violations("<fixture>", nodes, rows)}
        ok = got == want
        rows_out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %s, observed %s" % (sorted(want), sorted(got)))

    leaf = {"Status": "pending"}
    done = {"Status": "done"}
    cont = {"Status": "active", "Children": "T.1a, T.1b"}

    def r(order, name, status):
        return {"order": order, "leaf": name, "status": status}

    case("F1", {"T.1": leaf}, [r("1", "T.1", "pending")], set(), "a clean single row")
    case("F2", {"T.1": leaf}, [r("1", "T.1", "pending"), r("2", "T.1", "pending")],
         {"duplicate-row"}, "one leaf in two rows FIRES")
    case("F3", {"T.1": leaf, "T.2": leaf},
         [r("1", "T.1", "pending"), r("1", "T.2", "pending")],
         {"duplicate-order"}, "two rows claiming order 1 FIRES")
    case("F4", {"T.1": done}, [r("1", "T.1", "pending")],
         {"status-drift"}, "a row contradicting its node FIRES")
    case("F5", {"T.1": cont}, [r("1", "T.1", "active")],
         {"container-ordered"}, "a container in an ORDERED slot FIRES")
    case("F6", {"T.1": cont}, [r(None, "T.1", "active")], set(),
         "the same container in a `—` RECORD row is SILENT — `—` rows are the record "
         "half of a mixed surface (`0042`)")
    case("F7", {"T.1": leaf, "T.2": leaf, "T.3": leaf},
         [r("1", "T.1", "pending"), r("3", "T.2", "pending"), r("7", "T.3", "pending")],
         set(), "a GAP in the order sequence is SILENT — convention B's ordinary residue "
                "across 32 trees, and the assertion this check deliberately does not make")
    case("F8", {"T.1": done, "T.2": leaf},
         [r("4", "T.1", "done"), r("5", "T.2", "pending")], set(),
         "convention B — a closed leaf KEEPING its order number — is SILENT")
    case("F9", {"T.1": done, "T.2": leaf},
         [r(None, "T.1", "done"), r("1", "T.2", "pending")], set(),
         "convention A — a closed leaf dropping to `—` — is equally SILENT")
    case("F10", {"T.1": leaf}, [r("1", "T.9", "pending")],
         {"unknown-leaf"}, "an ordered row naming a node that does not exist FIRES")
    case("F11", {"T.1": done}, [r(None, "T.1", "pending")],
         {"status-drift"}, "drift is caught in a `—` record row too, not only an ordered one")

    # --- The EXTRACTOR, not the predicate (`-2.28`) ---------------------------
    #
    # F1–F11 hand a `rows` list straight to `violations()`, so they never execute
    # `parse_text` — which is how a one-dot `ROW_LEAF` dropped 47 of 317 live rows under
    # eleven green control rows. A control that constructs its input cannot see a defect
    # in the code that would have produced it. These rows close that by parsing TEXT.

    def parsed(rid: str, body: str, want_leaves: list[str], desc: str) -> None:
        text = ("- ID: `T.1`\n  Status: `pending`\n\n"
                "## Current Frontier\n\n"
                "| Order | Leaf | Status | Why next |\n| --- | --- | --- | --- |\n"
                + body + "\n## Decisions\n")
        _, rows = parse_text(text)
        got = [row["leaf"] for row in rows]
        ok = got == want_leaves
        rows_out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %s, observed %s" % (want_leaves, got))

    parsed("P1", "| 1 | `T.1` | `pending` | one dot |\n", ["T.1"],
           "a one-dot leaf id parses — the depth that always worked")
    parsed("P2", "| 1 | `T.15b.2` | `pending` | two dots |\n", ["T.15b.2"],
           "a TWO-dot leaf id parses — FAILS against `git show HEAD~1:`, and is the "
           "live shape of 47 rows across 8 trees")
    parsed("P3", "| 1 | `T.3b.2b.2a` | `pending` | four levels |\n", ["T.3b.2b.2a"],
           "a FOUR-level leaf id parses — `IDENTITY-DEEPENING` runs this deep, and "
           "`docs/TASK_TREE.md` *ID Rules* put no bound on depth")
    parsed("P4", "| — | (none active) | — | prose, not a leaf |\n", [],
           "a prose leaf cell is still REJECTED — widening the depth must not start "
           "admitting non-ids, which is the cry-wolf half")
    parsed("P5", "| 1 | `T.1` | `pending` | a |\n| 2 | `T.2.3` | `pending` | b |\n",
           ["T.1", "T.2.3"],
           "mixed depths in ONE table both parse, in order — the live shape, since a "
           "tree splits some leaves and not others")

    failed = [rid for rid, ok in rows_out if not ok]
    print()
    print("%d row(s); %d failed%s" % (len(rows_out), len(failed),
                                      (": " + ", ".join(failed)) if failed else ""))
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--self-test", action="store_true",
                    help="negative control: prove each assertion fires and stays silent")
    args = ap.parse_args()
    if args.self_test:
        print(__doc__.split("\n")[0])
        print()
        return self_test()
    return check()


if __name__ == "__main__":
    raise SystemExit(main())
