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
  5. `blocker-*`          a `blocked` node declares a machine-readable unblock condition,
                          and at least one id it names is still unsatisfied (`-4.52`,
                          decision `0096`). THE FIRST NODE-DRIVEN ASSERTION: 1–4 reach a
                          node only through the row that names it, and **472 of 970 node
                          records (48.7 %) are named by no row**, so `status-vocabulary`
                          reaches **0 of the 10** live nodes that breach it. A sealed tree
                          is exempt — its nodes cannot be promoted at all.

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
# THE MACHINE-READABLE HALF OF A BLOCKER (`-4.52`, decision `0096`). `docs/TASK_TREE.md`'s
# *Blocker Rules* already require a blocked node to record its unblock CONDITION -- in prose,
# which no gate can read, so `A blocked node stays out of the frontier until unblocked` named
# an event with no actor and nothing observed a blocker that had already gone. This field is
# the condition's SUBJECT, not a copy of the prose: the ids whose existence or closure
# discharges the block, backticked, comma-separated.
NODE_UNBLOCKED_BY = re.compile(r"^  Unblocked-by:\s*(.+?)\s*$")
ID_TOKEN = re.compile(r"`([^`]+)`")
# A four-digit token is a docs/decisions/ record; anything else must resolve as a node id.
DECISION_ID = re.compile(r"^[0-9]{4}$")
DECISIONS_DIR = "docs/decisions"
# A blocker naming one of these is SATISFIED. `closed` is here and is NOT in VOCABULARY --
# 7 tree roots carry it and `docs/TASK_TREE.md` names it terminal in its *Active Task Trees*
# note while omitting it from the *Status Vocabulary* table. That gap is `-4.53`'s subject;
# treating it as anything but terminal here would make this check wrong for the wrong reason.
TERMINAL_NODE_STATUSES = ("done", "closed", "superseded", "sealed")
# A tree whose METADATA declares one of these is closed to writes, so a blocked node inside it
# cannot be promoted (`0062` §(c), `0038`, `0031`) and is exempt by contract, never by silence.
SEALED_TREE_STATUSES = ("sealed",)
TREE_STATUS = re.compile(r"^- Status: `([a-z_]+)`", re.M)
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
            u = NODE_UNBLOCKED_BY.match(line)
            if u:
                nodes[current].setdefault("Unblocked-by", u.group(1))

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


def tree_status_text(text: str) -> str | None:
    """A tree's own `- Status:` from its Metadata block, or `None`.

    A NODE STATUS CANNOT SEE THIS, and the difference is why the reader is separate rather
    than a filter over the node map: a rollover writes `sealed` into the tree's Metadata and
    `0062` §(c) forbids it touching any node status inside the file, so every node of a sealed
    tree still reads `pending`, `blocked` or `active` exactly as it did before the seal.

    ONE READER, TWO CALLERS. `check_live_doc_containment.sealed_trees()` measured the same
    field with its own regex until `-4.52`; two readers of one field is what
    `feedback_full_factorization` forbids, and this is the lower module, so the extractor
    lives here and that check calls it.
    """
    m = TREE_STATUS.search(text)
    return m.group(1) if m else None


def tree_status(path: str) -> str | None:
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        return tree_status_text(fh.read(4096))   # Metadata is every tree file's first section


def decision_ids() -> set[str]:
    """Every `docs/decisions/` record number, derived from the tree rather than listed."""
    out = set()
    for line in sh("git", "ls-files", DECISIONS_DIR).splitlines():
        base = os.path.basename(line)
        if len(base) > 4 and base[:4].isdigit():
            out.add(base[:4])
    return out


def blocker_violations(path: str, nodes: dict, sealed: bool,
                       node_status: dict[str, str],
                       decisions: set[str]) -> list[tuple[str, str]]:
    """A blocked node whose blocker is UNDECLARED, or already GONE.

    THE FIFTH ASSERTION, AND THE FIRST THAT IS NODE-DRIVEN RATHER THAN ROW-DRIVEN. The four
    above walk `rows` and reach a node only through the row that names it -- measured at
    `-4.52`: **472 of 970 node records (48.7 %) are named by no frontier row at all**, so all
    four are structurally blind to half the collection, and the `status-vocabulary` assertion
    reaches **0 of the 10** live nodes that breach it. A blocked node's problem is a property
    of the NODE, so this one iterates nodes.

    WHAT IT CATCHES, and why it is a resumability defect rather than tidiness:
    `docs/TASK_TREE.md`'s *Current Frontier Rules* keep a blocked node out of the ordered
    frontier `until unblocked`, and its *PNT Selection Rules* pick `the first eligible leaf in
    that file's Current Frontier`. Together those make a blocked leaf unpickable, and nothing
    promoted one when its blocker went -- so `until unblocked` named an event with no actor.
    Measured live: `-4.40`'s two rulings had existed since `-3.4a` and it was still `blocked`
    at order `—`, unreachable by every PNT pass in between.

    A SEALED TREE IS EXEMPT BY CONTRACT, NOT BY SILENCE: its nodes cannot be promoted at all
    (`0062` §(c)), so firing there would demand an edit the doctrine forbids.

    AN UNEVALUABLE CONDITION IS A FAULT, NEVER A PASS. If a named id is neither a decision
    record nor a node this collection declares, the check cannot say whether the block still
    stands -- and defaulting to `still blocked` is exactly the comfortable reading that let
    the class survive. It is reported as `blocker-unevaluable`, which `check()` maps to exit 2.
    """
    out: list[tuple[str, str]] = []
    if sealed:
        return out
    for nid in sorted(nodes):
        rec = nodes[nid]
        if rec.get("Status") != "blocked":
            continue
        declared = ID_TOKEN.findall(rec.get("Unblocked-by") or "")
        if not declared:
            out.append(("blocker-undeclared",
                        "%s is `blocked` and declares no `Unblocked-by:` — a blocker with no "
                        "machine-readable condition can only be discharged by someone who "
                        "reads it, and nothing sends a reader to a node that is out of the "
                        "ordered frontier" % nid))
            continue
        standing = []
        for token in declared:
            if DECISION_ID.match(token):
                if token not in decisions:
                    standing.append(token)
            elif token in node_status:
                if node_status[token] not in TERMINAL_NODE_STATUSES:
                    standing.append(token)
            else:
                out.append(("blocker-unevaluable",
                            "%s declares `Unblocked-by: %s`, and %r resolves to neither a "
                            "docs/decisions/ record nor a declared node — the condition cannot "
                            "be evaluated, and an unevaluable blocker must not read as a "
                            "standing one" % (nid, rec.get("Unblocked-by"), token)))
                standing.append(token)      # do not also report it discharged
        if not standing:
            out.append(("blocker-discharged",
                        "%s is still `blocked`, but every id its `Unblocked-by:` names is "
                        "satisfied (%s) — promote it to `pending` and give it a frontier "
                        "order, or the work is unreachable by PNT (`0096`)"
                        % (nid, ", ".join("`%s`" % d for d in declared))))
    return out


def violations(path: str, nodes: dict, rows: list[dict]) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    # A TASK FILE MUST DECLARE AT LEAST ONE NODE, and this is an existing requirement finally
    # read rather than a new one. `docs/TASK_TREE.md`'s *Required Task File Sections* has
    # always demanded "Task tree: all known nodes"; a file with no `- ID:` line does not have
    # that section, and its own commit subjects then resolve against nothing -- which is how
    # three of the seventeen pinned authority residues arose (decision `0106` §(c),
    # `WORK-UNIT-ID-DOMAIN-GAP`). The corpus-wide floor in `check()` is a DIFFERENT assertion:
    # it fires only when EVERY file yields nothing, i.e. when the extractor is broken. A
    # per-file zero was invisible to it.
    if not nodes:
        out.append(("no-nodes", "declares no `- ID:` node — `docs/TASK_TREE.md` Required "
                                "Task File Sections requires a Task tree of all known "
                                "nodes, and a file with none has no id its own commit "
                                "subjects can resolve against (`0106` §(c))"))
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
    parsed_trees: list[tuple[str, dict]] = []
    node_status: dict[str, str] = {}
    for path in files:
        nodes, rows = parse(path)
        nodes_total += len(nodes)
        if rows:
            tables += 1
            rows_total += len(rows)
        parsed_trees.append((path, nodes))
        for nid, rec in nodes.items():
            if rec.get("Status"):
                node_status.setdefault(nid, rec["Status"])
        for kind, msg in violations(path, nodes, rows):
            findings.append((path, kind, msg))
    # THE NODE-DRIVEN PASS IS SECOND BECAUSE IT IS CROSS-FILE: a blocker may name a leaf in
    # ANOTHER tree, so every status has to be collected before any condition is evaluated.
    decisions = decision_ids()
    if not decisions:
        print("frontier-integrity: FLOOR — 0 decision records found under %s; the blocker "
              "resolver is broken, not the repository" % DECISIONS_DIR, file=sys.stderr)
        return 2
    for path, nodes in parsed_trees:
        sealed = tree_status(path) in SEALED_TREE_STATUSES
        for kind, msg in blocker_violations(path, nodes, sealed, node_status, decisions):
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
    # An unevaluable blocker is the instrument failing to reach a verdict, not the repository
    # being non-compliant — the `.10d` conflation, kept separate here by exit code.
    if any(kind == "blocker-unevaluable" for _p, kind, _m in findings):
        return 2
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
    # --- The PER-FILE zero, which the corpus-wide floor cannot see (`0106` §(c)) ---
    case("F12", {}, [], {"no-nodes"},
         "a task file declaring NO node FIRES — the class that put three commits in the "
         "pinned authority residue")
    case("F13", {}, [r("1", "T.1", "pending")], {"no-nodes", "unknown-leaf"},
         "a nodeless file with a frontier ROW still FIRES on the missing nodes, and the "
         "row is separately unknown — the two findings do not mask each other")
    case("F14", {"T": {"Status": "closed"}}, [], set(),
         "the SILENT half — ONE node, no frontier table at all, is a legal shape and 62 "
         "live trees have it")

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

    # --- THE NODE-DRIVEN ASSERTION (`-4.52`, decision `0096`) ------------------
    #
    # Every row above is ROW-driven, which is exactly the blindness this assertion exists
    # past: 472 of 970 live node records are named by no frontier row. `B*` therefore hands
    # `blocker_violations` a node map directly, and `B11` parses TEXT so the new field's
    # extractor is exercised rather than bypassed — `-2.28`'s lesson, applied as it is written.

    def bcase(rid: str, nodes: dict, want: set[str], desc: str, sealed: bool = False,
              status: dict | None = None, decisions: set | None = None) -> None:
        got = {k for k, _ in blocker_violations(
            "<fixture>", nodes, sealed,
            status if status is not None else {},
            decisions if decisions is not None else {"0090", "0091"})}
        ok = got == want
        rows_out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %s, observed %s" % (sorted(want), sorted(got)))

    def blk(cond=None):
        n = {"Status": "blocked"}
        if cond is not None:
            n["Unblocked-by"] = cond
        return n

    bcase("B1", {"T.1": blk()}, {"blocker-undeclared"},
          "a `blocked` node with no `Unblocked-by:` FIRES — a condition only a human can read "
          "is one no PNT pass will ever reach")
    bcase("B2", {"T.1": blk("`0099`")}, set(),
          "a blocker naming a decision record that does NOT exist is SILENT — the block stands")
    bcase("B3", {"T.1": blk("`0091`")}, {"blocker-discharged"},
          "…and FIRES the moment that record exists, which is the live `-4.40` case")
    bcase("B4", {"T.1": blk("`T.9`")}, set(), "a blocker naming an OPEN leaf is SILENT",
          status={"T.9": "pending"})
    bcase("B5", {"T.1": blk("`T.9`")}, {"blocker-discharged"},
          "…and FIRES once that leaf is `done` — a leaf id and a record id are both conditions",
          status={"T.9": "done"})
    bcase("B6", {"T.1": blk("`0091`, `T.9`")}, set(),
          "TWO ids, one satisfied and one not, stays SILENT — a blocker is discharged only "
          "when EVERY id it names is, which is the direction that cannot cry wolf",
          status={"T.9": "pending"})
    bcase("B7", {"T.1": blk("`not-an-id`")}, {"blocker-unevaluable"},
          "an id resolving to neither a record nor a node is a FAULT, never a pass — an "
          "unevaluable blocker must not read as a standing one")
    bcase("B8", {"T.1": blk()}, set(),
          "a `blocked` node in a SEALED tree is SILENT — `0062` §(c) forbids promoting it, so "
          "firing would demand an edit the doctrine refuses", sealed=True)
    bcase("B9", {"T.1": {"Status": "pending", "Unblocked-by": "`0091`"}}, set(),
          "a node that is NOT blocked is SILENT whatever it declares — the assertion is scoped "
          "to the status, not to the field")
    bcase("B10", {"T.1": blk("`0091`"), "T.2": blk()},
          {"blocker-discharged", "blocker-undeclared"},
          "two blocked nodes in one tree reach BOTH branches in one run — a leg returning a "
          "single verdict passes neither half")

    def parsed_field(rid: str, body: str, want: str | None, desc: str) -> None:
        nodes, _rows = parse_text(body)
        got = (nodes.get("T.1") or {}).get("Unblocked-by")
        ok = got == want
        rows_out.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %r, observed %r" % (want, got))

    parsed_field("B11", "- ID: `T.1`\n  Status: `blocked`\n  Unblocked-by: `0090`, `0091`\n",
                 "`0090`, `0091`",
                 "the field's EXTRACTOR is exercised on TEXT, not bypassed by a constructed "
                 "node map — the defect class `-2.28` measured at 47 of 317 rows")
    parsed_field("B12", "- ID: `T.1`\n  Status: `blocked`\n", None,
                 "…and its absence is absent, so `B1` fires on a real parse rather than on a "
                 "key someone forgot to set")

    # S0 — THE LIVE SUBJECT CLEARS EVERY FLOOR FIRST (`TOOLBOX.md` §7's saturated instrument).
    live_ok = check(verbose=False) == 0
    rows_out.append(("S0", live_ok))
    print("  [%s] %-4s %s" % ("PASS" if live_ok else "FAIL", "S0",
                              "the LIVE repository passes all five assertions BEFORE any "
                              "fixture is read — a proof already failing reports whatever you "
                              "do to it"))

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
