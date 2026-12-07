#!/usr/bin/env python3
"""`docs/TASK_TREE.md`'s index row agrees with the tree's status and frontier.

LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.29. `frontier_integrity.py` holds each tree
against ITS OWN nodes and never against the index row that advertises it — correct scoping
for that check, and exactly why this class had no owner. Measured at `-2.28` and re-measured
here: **3 of 20** rows disagreed with the tree they index, in BOTH directions.

  advertises CLOSED work   `PHASE-4-HIERARCHY` said "`.4` next — reopened" after `.4` landed
  hides OPEN work          `SIGNOFF-AUTOMATION-EXPANSION` said "None active" over an
                           ordered, `pending` `.4b`

The second direction is the worse one and is why this is a resumability defect rather than
tidiness: `docs/TASK_TREE.md` *PNT Selection Rules* send a session to the index first, so a
row reading "None active" makes the session skip the tree entirely and that leaf is never
picked. `MEMORY_ARCHITECTURE.md` §5 makes the frontier THE resume read.

WHY A CHECK AND NOT A GENERATOR — outcome (c), and (b) was rejected on a measurement rather
than on taste. [`0069`](../docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) kept
this table hand-maintained because the ROW ORDER is its only unique content, and `-2.27`
then measured the cells at **0.0 % residue** — every word recoverable from `docs/tasks/`.
But the row contract is *"the leaf that is NEXT, plus at most one clause saying why"*, and
that clause is authored prose no generator can derive: `CI-GATE-HEALTH`'s *"and it cannot be
executed"* is a fact about a push cadence, not about a node. Generating the cell would
delete it. So the CLAIM is gated and the CLAUSE is left alone — assert the property, never
copy the data (`0033`).

ONLY THE HEAD IS READ, AND THAT IS THE WHOLE CRY-WOLF DEFENCE. A row legitimately names
closed leaves in its clause — `-2.27`'s own row names `.25`/`.27`/`.28` as *closed* — so
*"every leaf named in the cell must be open"* would fire on 6 of 20 live rows for being
correct. The head is the claim; everything after it is prose.

THE ASSERTIONS, and each is silent under every frontier SHAPE in live use, because
shape is heterogeneous and `-2.28` already dropped a fifth assertion for that reason
(**56 of 373** leaf cells fail a uniform grammar; one tree's frontier is prose):

  1. `claims-closed`    the head names a leaf whose node is terminal. Shape-independent: a
                        `done` leaf is never next, whatever the table looks like.
  2. `hides-open-work`  the head claims NONE while the tree has an open ORDERED leaf.
  3. `next-disagrees`   both name a leaf, the tree has an open ordered one, and they differ.
  4. `unknown-tree` /   the row names a tree with no file, or a leaf with no `- ID:` node.
     `unknown-leaf`
  5. `claims-deferred-tree`   the row advertises an open leaf in a deferred tree.

2 and 3 require an open ORDERED leaf, so a tree whose frontier is prose is silent by
construction rather than by exemption. 1 needs no ordering at all, which is what catches
`PHASE-4-HIERARCHY`, whose stale row survived precisely because its frontier is all `—`.

FLOORS, because an extractor that matches nothing reads exactly like a clean repository
(`TOOLBOX.md` §7): zero index rows, zero parsed claims, or zero resolved trees each abort
by name at exit 2, distinct from a violation's exit 1.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

# REUSED, NEVER RE-IMPLEMENTED (`feedback_full_factorization`). The tree side of every
# comparison below is the SAME extractor the `MEMORY-ARCH` frontier leg runs, so the two
# checks cannot drift into parsing one document two ways — which is the defect `-2.28`
# found INSIDE that module, where the row filter and `NODE_ID` read different depths.
import frontier_integrity as fi  # noqa: E402

INDEX = "docs/TASK_TREE.md"
TABLE = re.compile(r"^## Active Task Trees$(.*?)^## ", re.S | re.M)
TREE_ID = re.compile(r"[A-Z][A-Z0-9-]*")
# The bolded lead of a frontier cell — the row contract's *"the leaf that is NEXT"* half.
HEAD_BOLD = re.compile(r"^\s*\*\*(.+?)\*\*", re.S)
# A leaf named in SUFFIX form (`.5b`), which is how every live row writes it, or in full.
# The leading dot is load-bearing: without it a decision number (`0041`) and a schema
# version (`1.29`) both read as leaf ids, and both appear in live cells.
SUFFIX_LEAF = re.compile(r"\.[0-9][0-9A-Za-z]*(?:\.[0-9A-Za-z]+)*")
NONE_CLAIM = re.compile(r"\bnone\b|\bno active\b", re.I)

# `docs/TASK_TREE.md` "Status Vocabulary", partitioned by what it means for PICKING.
OPEN = ("pending", "in_progress", "active", "proposed")
TERMINAL = ("done", "superseded", "sealed")
# `blocked` and `deferred` are neither: they are real, unfinished, and not pickable. A row
# may honestly name one, and the tree may honestly leave it unordered (*Blocker Rules*).


def order_key(order: str) -> tuple[int, str]:
    """Sort an order cell numerically where it starts with digits, lexically after."""
    m = re.match(r"(\d+)", order)
    return (int(m.group(1)), order) if m else (10**6, order)


def parse_index_text(text: str) -> list[tuple[str, str]]:
    """The index-side extractor, split from the file read so the self-test can reach it.

    `-2.28`'s transferable lesson: a control that builds its own `rows` never executes the
    extractor, so eleven green rows were blind to a defect in the code that produced them.
    """
    out: list[tuple[str, str]] = []
    sec = TABLE.search(text)
    if not sec:
        return out
    for line in sec.group(1).split("\n"):
        if not fi.ROW_SHAPED.match(line):
            continue
        cells = [c.strip() for c in fi.CELL_SPLIT.split(line)]
        if cells and cells[0] == "":
            cells = cells[1:]
        if len(cells) < 2:
            continue
        tree = cells[0].strip("`").strip()
        if not TREE_ID.fullmatch(tree):
            continue          # the header row, and the `---` rule (all dashes, no letter)
        out.append((tree, cells[1].strip()))
    return out


def claim_of(cell: str) -> tuple[str, str | None]:
    """What the row CLAIMS is next, read from the head alone.

    Returns `("leaf", <suffix-or-full>)`, `("none", None)`, or `("unreadable", None)`.
    """
    m = HEAD_BOLD.match(cell)
    head = m.group(1) if m else cell.split(" — ")[0]
    for token in re.findall(r"`([^`]+)`", head):
        token = token.strip()
        if SUFFIX_LEAF.fullmatch(token) or fi.ROW_LEAF.fullmatch(token):
            return ("leaf", token)
    if NONE_CLAIM.search(head):
        return ("none", None)
    return ("unreadable", None)


def resolve(tree: str, token: str) -> str:
    """A suffix claim (`.5b`) is a leaf OF the tree its row names."""
    return tree + token if token.startswith(".") else token


def next_open(nodes: dict, rows: list[dict]) -> str | None:
    """The tree's own answer to *"what is next?"* — the first ORDERED leaf still open.

    Not `order-1`, and the difference is measured rather than stylistic: 32 trees keep a
    closed leaf's order number (`frontier_integrity.py`'s convention B). The
    caller checks whether the tree is eligible before using this answer.
    """
    ordered = sorted((r for r in rows if r["order"] is not None),
                     key=lambda r: order_key(r["order"]))
    for r in ordered:
        if nodes.get(r["leaf"], {}).get("Status") in OPEN:
            return r["leaf"]
    return None


def violations(tree: str, cell: str, nodes: dict, rows: list[dict],
               tree_status: str | None) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    kind, token = claim_of(cell)
    deferred = tree_status == "deferred"
    actual = None if deferred else next_open(nodes, rows)

    if kind == "unreadable":
        out.append(("unreadable-head",
                    "%s: the cell states no leaf and no `None` — the row contract is *the "
                    "leaf that is NEXT, plus at most one clause*" % tree))
        return out

    if kind == "none":
        if actual is not None:
            out.append(("hides-open-work",
                        "%s: the row says no leaf is active, but `%s` is ordered and open — "
                        "PNT reads the index first, so this leaf is never picked"
                        % (tree, actual)))
        return out

    leaf = resolve(tree, token)
    node = nodes.get(leaf)
    if node is None:
        out.append(("unknown-leaf",
                    "%s: the row names `%s` as next; that tree declares no such `- ID:` node"
                    % (tree, leaf)))
        return out
    status = node.get("Status")
    if status in TERMINAL:
        out.append(("claims-closed",
                    "%s: the row advertises `%s` as next; its node is `%s`"
                    % (tree, leaf, status)))
        return out
    if deferred and status in OPEN:
        out.append(("claims-deferred-tree",
                    "%s: the row advertises `%s` as next; the tree is deferred"
                    % (tree, leaf)))
        return out
    if actual is not None and actual != leaf:
        out.append(("next-disagrees",
                    "%s: the row says `%s`, the tree's first open ordered leaf is `%s` — "
                    "one of them is stale and the reader cannot tell which"
                    % (tree, leaf, actual)))
    return out


def check(verbose: bool = True) -> int:
    with open(os.path.join(ROOT, INDEX), encoding="utf-8") as fh:
        index_rows = parse_index_text(fh.read())
    if not index_rows:
        print("index-frontier: FLOOR — 0 rows parsed from %s `## Active Task Trees`; the "
              "extractor is broken, not the repository" % INDEX, file=sys.stderr)
        return 2

    claims = resolved = 0
    findings: list[tuple[str, str]] = []
    for tree, cell in index_rows:
        if claim_of(cell)[0] != "unreadable":
            claims += 1
        path = "docs/tasks/%s.md" % tree
        if not os.path.exists(os.path.join(ROOT, path)):
            findings.append(("unknown-tree",
                             "%s: the index row names a tree with no %s" % (tree, path)))
            continue
        resolved += 1
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            tree_text = fh.read()
        nodes, rows = fi.parse_text(tree_text)
        findings.extend(violations(tree, cell, nodes, rows, fi.tree_status_text(tree_text)))

    for label, value in (("parsed claims", claims), ("resolved tree files", resolved)):
        if not value:
            print("index-frontier: FLOOR — 0 %s across %d index row(s); the extractor is "
                  "broken, not the repository" % (label, len(index_rows)), file=sys.stderr)
            return 2

    if verbose:
        for kind, msg in findings:
            print("index-frontier: %s: %s" % (kind, msg), file=sys.stderr)
        print("index-frontier: %s: %d index row(s), %d claim(s), %d tree(s); %d drift(s)"
              % ("FAIL" if findings else "ok", len(index_rows), claims, resolved,
                 len(findings)),
              file=sys.stderr if findings else sys.stdout)
    return 1 if findings else 0


def self_test() -> int:
    """Prove each assertion FIRES, and — the half that matters more — stays SILENT on every
    frontier shape live in this repository. Rung R1 (`0047`): constructed fixtures held in
    memory, no file is touched, so `negative_control.sh`'s `exit 9` cannot occur."""
    out: list[tuple[str, bool]] = []

    def case(rid: str, cell: str, nodes: dict, rows: list[dict], want: set[str],
             desc: str, tree_status: str | None = "active") -> None:
        got = {k for k, _ in violations("T", cell, nodes, rows, tree_status)}
        ok = got == want
        out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %s, observed %s" % (sorted(want), sorted(got)))

    def r(order, name, status):
        return {"order": order, "leaf": name, "status": status}

    pend, done = {"Status": "pending"}, {"Status": "done"}

    # --- the assertions FIRE -------------------------------------------------
    case("F1", "**`.1` next** — why", {"T.1": pend}, [r("1", "T.1", "pending")], set(),
         "a row agreeing with its tree is SILENT")
    case("F2", "**`.4` next** — reopened", {"T.4": done}, [r(None, "T.4", "done")],
         {"claims-closed"},
         "a row advertising a `done` leaf FIRES — the live `PHASE-4-HIERARCHY` shape, "
         "whose frontier is ALL `—` rows, so no ordering assertion could have caught it")
    case("F3", "**None active** — first increment delivered", {"T.4b": pend},
         [r("1", "T.4b", "pending")], {"hides-open-work"},
         "a row hiding an ordered open leaf FIRES — the live "
         "`SIGNOFF-AUTOMATION-EXPANSION` shape, and the direction that costs a leaf its pick")
    case("F4", "**`.7` next** — why", {"T.7": pend, "T.2": pend},
         [r("1", "T.2", "pending"), r("2", "T.7", "pending")], {"next-disagrees"},
         "a row naming an open leaf that is not the tree's first open ordered one FIRES")
    case("F5", "**`.9` next** — why", {"T.1": pend}, [r("1", "T.1", "pending")],
         {"unknown-leaf"}, "a row naming a leaf the tree does not declare FIRES")
    case("F6", "see the tree file", {"T.1": pend}, [r("1", "T.1", "pending")],
         {"unreadable-head"},
         "a cell stating neither a leaf nor `None` FIRES — the extractor may not silently "
         "read a row it cannot parse as agreement, which is how a floor becomes a pass")

    # --- and stay SILENT on every live SHAPE ---------------------------------
    case("S1", "**`.4` next** — why",
         {"T.1": done, "T.2": done, "T.4": pend},
         [r("1", "T.1", "done"), r("2", "T.2", "done"), r("9", "T.4", "pending")], set(),
         "an active tree may keep closed leaves at earlier orders")
    case("S2", "**None active** — the lane is complete", {"T.1": done},
         [r(None, "T.1", "done")], set(),
         "a tree whose frontier holds only `—` record rows, claiming none, is SILENT")
    case("S3", "**`.3` next** — why", {"T.3": pend}, [], set(),
         "A TREE WHOSE FRONTIER IS PROSE is SILENT — no ordered row exists to disagree "
         "with, which is `-2.28`'s dropped fifth assertion honoured rather than re-opened")
    case("S4", "**None active** — further work is open-ended breadth", {}, [], set(),
         "a prose frontier claiming none is SILENT — the live "
         "`SEMANTIC-INTROSPECTION-EXPANSION` shape")
    case("S5", "**`.1` next** — why", {"T.1": pend, "T.2": {"Status": "blocked"}},
         [r("1", "T.1", "pending"), r(None, "T.2", "blocked")], set(),
         "a `blocked` leaf carrying no order does not become the tree's answer — "
         "*Blocker Rules* keep it out of the frontier, so it may not manufacture drift")
    case("S6", "**`.5` deferred** — why", {"T.5": {"Status": "deferred"}},
         [r("1", "T.5", "deferred")], set(),
         "a row may name an explicitly deferred leaf", tree_status="deferred")

    paused = fi.tree_status_text("## Metadata\n\n- Status: `deferred`\n")
    case("F7", "**`.4` next** — why", {"T.4": pend}, [r("9", "T.4", "pending")],
         {"claims-deferred-tree"}, "a deferred tree cannot advertise a pending leaf as next",
         tree_status=paused)
    case("S7", "**None active** — paused by the owner", {"T.4": pend},
         [r("9", "T.4", "pending")], set(), "a pause leaves the pending order intact",
         tree_status=paused)

    # --- the EXTRACTOR, not the predicate (`-2.28`) --------------------------
    #
    # F1-S7 hand `violations()` a cell string and a rows list. None of them executes
    # `parse_index_text`, and only `claim_of` sees the head/clause boundary that the whole
    # cry-wolf defence rests on. These rows read TEXT.

    def parsed(rid: str, text: str, want: list[tuple[str, str]], desc: str) -> None:
        got = parse_index_text(text)
        ok = got == want
        out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %s, observed %s" % (want, got))

    def claimed(rid: str, cell: str, want: tuple[str, str | None], desc: str) -> None:
        got = claim_of(cell)
        ok = got == want
        out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %s, observed %s" % (want, got))

    table = ("## Active Task Trees\n\nprose\n\n"
             "| Tree | Current frontier |\n| --- | --- |\n"
             "| `ALPHA-TREE` | **`.1` next** — why |\n"
             "| `BETA` | **None active** — done |\n\n## Directory Layout\n")
    parsed("P1", table, [("ALPHA-TREE", "**`.1` next** — why"), ("BETA", "**None active** — done")],
           "two rows parse; the header row and the `---` rule are rejected")
    parsed("P2", table.replace("## Active Task Trees", "## Something Else"), [],
           "the section anchor is required — a renamed heading yields 0 rows and trips the "
           "FLOOR rather than reporting a clean repository")

    claimed("P3", "**`.5b` next** — unblocks `-2.4b`. (`.25`/`.27`/`.28` closed.)",
            ("leaf", ".5b"),
            "ONLY THE HEAD IS READ: four further leaf ids in the clause, three of them "
            "CLOSED, do not move the claim — the live `-2` row, and the reason "
            "*every named leaf must be open* was rejected")
    claimed("P4", "**None active** — `.1` landed the SV LRM cache", ("none", None),
            "a `None` head whose clause names a leaf still claims NONE — the live "
            "`LOCAL-REFERENCE-CACHE` row, which the opposite reading would call drift")
    claimed("P5", "**`.6` only, and it cannot be executed** — it waits for the cadence "
                  "(`0041` §(d)); `0057` records this leaf", ("leaf", ".6"),
            "a decision number in the same head is not a leaf id — the leading dot is what "
            "separates them, and `CI-GATE-HEALTH` writes both")
    claimed("P6", "**None active** — `.16` closed the hole at schema `1.29`", ("none", None),
            "a schema VERSION is not a leaf id either — `1.29` has no leading dot, and "
            "`SEMANTIC-INTROSPECTION-EXPANSION` carries it")

    failed = [rid for rid, ok in out if not ok]
    print()
    print("%d row(s); %d failed%s" % (len(out), len(failed),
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
