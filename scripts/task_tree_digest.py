#!/usr/bin/env python3
"""Extract the WORKING SET from any task file, at any size.

WHY THIS EXISTS, and it is a correction rather than a convenience. A session
reported that two capability trees "cannot be opened at all" because their files
exceed a 262,144 B whole-file read ceiling, and drew a conclusion from it: that
their next leaf could not be CHOSEN. That was false. A ceiling on ONE read is
not a ceiling on reading -- the same session had already read a 272 KB file by
slicing it minutes earlier -- and the four trees it declared unreachable gave up
their status, lane, frontier and pending leaves in about two minutes.

The durable repair is not "remember to slice". It is to make the working set a
DERIVATION, so the question "what is the next leaf here?" costs the same on a
9 KB tree and a 571 KB one:

  * a task file is a LEDGER (layer B, never retro-edited) whose Verification
    Logs legitimately dominate its bytes -- decision 0053 made that field the
    only live-doc evidence leg, which is exactly why these files are large;
  * the WORKING SET is small and structurally located: Status, Roadmap lane,
    `## Current Frontier`, and the nodes that are not yet closed.

So this reads line-by-line (never the whole file into a single view), emits a
bounded digest, and is the thing PNT should call when selecting across trees.

WHAT IT IS NOT. Not a gate, and deliberately absent from
scripts/check_doctrines.sh: its exit code reports INSTRUMENT health (a floor
tripped, a file that parses to nothing), never the repository's compliance --
the same line --census draws, and for the same reason. Not a substitute for
LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b either: reading a large file
cheaply and BOUNDING it are different products, and shipping the reader does not
discharge the bound.

Deterministic: sorted input, no clock, no randomness, repo-relative paths only.
Reads the repository and mutates nothing (DOCTRINE_ENFORCEMENT.md §4).
"""

from __future__ import annotations

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TASKS = "docs/tasks"

# A node's status values that mean "there is still work here". `active` is a
# container with unfinished children; the rest are leaves PNT may reach.
OPEN_STATUSES = {"pending", "in_progress", "blocked", "active", "proposed"}
# `sealed` joined this set at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` (`0062`): a
# sealed TREE is closed to new writes at an empty-frontier boundary, so it contributes no
# selectable node. Adding a status term means teaching every reader of statuses, or the term
# silently means "unknown" — and here "unknown" would have listed a frozen tree's un-closed
# containers as open work. It is tree-level only, so the two node-status readers
# (`measure_pointer_staleness.sh`, `control_pointer_staleness.sh`) are correct unchanged.
CLOSED_STATUSES = {"done", "closed", "deferred", "superseded", "sealed"}

ID_RE = re.compile(r"^- ID: `([^`]+)`\s*$")
FIELD_RE = re.compile(r"^  (Status|Goal|Acceptance|Children|Verification|Commit|Closure): (.*)$")
META_STATUS_RE = re.compile(r"^- Status: `([a-z_]+)`")
META_LANE_RE = re.compile(r"^- Roadmap lane: (.*)$")
HEADING_RE = re.compile(r"^## (.+?)\s*$")


def _unwrap(value: str) -> str:
    """A field value is usually a single backtick-quoted run; keep it raw otherwise."""
    v = value.strip()
    if v.startswith("`") and v.endswith("`") and len(v) > 1:
        return v[1:-1]
    return v


def parse_tree(path: str) -> dict:
    """Stream one task file into its working set. Never materializes the whole file."""
    tree = {
        "path": path,
        "tree_id": None,
        "status": None,
        "lane": None,
        "frontier": [],
        "nodes": [],
        "lines": 0,
        "bytes": os.path.getsize(os.path.join(ROOT, path)),
        "headings": [],
    }
    section = None
    node: dict | None = None
    pending_field: str | None = None

    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        for raw in fh:
            tree["lines"] += 1
            line = raw.rstrip("\n")

            h = HEADING_RE.match(line)
            if h:
                section = h.group(1)
                tree["headings"].append((tree["lines"], section))
                # A heading closes any node still being accumulated.
                if node:
                    tree["nodes"].append(node)
                    node = None
                pending_field = None
                continue

            # --- metadata (first occurrence wins; later ones are node fields) ---
            if tree["status"] is None:
                m = META_STATUS_RE.match(line)
                if m:
                    tree["status"] = m.group(1)
                    continue
            if tree["lane"] is None:
                m = META_LANE_RE.match(line)
                if m:
                    tree["lane"] = _unwrap(m.group(1))
                    continue
            if tree["tree_id"] is None and line.startswith("- Tree ID: `"):
                tree["tree_id"] = line.split("`")[1]
                continue

            # --- the frontier table, kept verbatim and bounded by the caller ---
            if section == "Current Frontier":
                if line.startswith("|") or line.strip():
                    tree["frontier"].append((tree["lines"], line))
                continue

            # --- task-tree nodes ---
            m = ID_RE.match(line)
            if m:
                if node:
                    tree["nodes"].append(node)
                node = {"id": m.group(1), "line": tree["lines"]}
                pending_field = None
                continue

            if node is not None:
                f = FIELD_RE.match(line)
                if f:
                    key, val = f.group(1), f.group(2)
                    node[key.lower()] = _unwrap(val) if key != "Status" else _unwrap(val)
                    # A value whose backtick run has not closed continues below.
                    pending_field = key.lower() if (val.count("`") % 2) else None
                    continue
                if pending_field:
                    node[pending_field] = node.get(pending_field, "") + " " + line.strip()
                    if line.count("`") % 2:
                        pending_field = None
                    continue
                if not line.strip():
                    tree["nodes"].append(node)
                    node = None

    if node:
        tree["nodes"].append(node)
    return tree


def open_nodes(tree: dict) -> list[dict]:
    return [n for n in tree["nodes"] if n.get("status") in OPEN_STATUSES]


def _clip(text: str, width: int) -> str:
    text = " ".join(text.split())
    return text if len(text) <= width else text[: width - 1] + "…"


def digest(tree: dict, detail: bool, width: int) -> list[str]:
    out = [
        f"=== {tree['tree_id'] or os.path.basename(tree['path'])} "
        f"[{tree['status']}]  {tree['bytes']:,} B / {tree['lines']:,} lines ===",
        f"    lane: {_clip(tree['lane'] or '(none)', width)}",
    ]
    front = [t for _, t in tree["frontier"] if t.strip()]
    if front:
        out.append("    frontier:")
        for t in front[: 40 if detail else 8]:
            out.append("      " + _clip(t, width))
        if len(front) > (40 if detail else 8):
            out.append(f"      … {len(front) - (40 if detail else 8)} more frontier line(s)")
    else:
        out.append("    frontier: (none recorded)")

    opens = open_nodes(tree)
    out.append(f"    open nodes: {len(opens)} of {len(tree['nodes'])}")
    for n in opens:
        kind = "container" if n.get("children") else "LEAF"
        out.append(f"      {n['id']}  [{n.get('status')}] {kind}  (line {n['line']})")
        if detail and n.get("goal"):
            out.append("          goal: " + _clip(n["goal"], width))
        if detail and n.get("acceptance"):
            out.append("          acc:  " + _clip(n["acceptance"], width))
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("tree", nargs="*", help="tree id or path; default: every tree")
    ap.add_argument("--detail", action="store_true", help="include goal/acceptance per open node")
    ap.add_argument("--width", type=int, default=150, metavar="N", help="clip width (default 150)")
    ap.add_argument("--open-only", action="store_true",
                    help="print only trees that have at least one open node")
    args = ap.parse_args()

    tdir = os.path.join(ROOT, TASKS)
    every = sorted(f for f in os.listdir(tdir) if f.endswith(".md") and f != "TEMPLATE.md")
    if args.tree:
        wanted = []
        for t in args.tree:
            base = os.path.basename(t)
            base = base if base.endswith(".md") else base + ".md"
            if base not in every:
                print(f"task-tree-digest: no such tree: {t}", file=sys.stderr)
                return 2
            wanted.append(base)
    else:
        wanted = every

    trees = [parse_tree(os.path.join(TASKS, f)) for f in wanted]

    # FLOORS vs REPORTS, and the line between them is INSTRUMENT health vs a fact
    # about the repository -- the discrimination TOOLBOX.md §10 draws for --census
    # and --classify. Getting it wrong is not hypothetical: the first draft floored
    # per-file on "zero nodes", and docs/tasks/RESUME-POINTER-CONTRACT.md is a
    # closed investigation record that legitimately has no `## Task Tree` section
    # at all, so the whole digest exited 1 on correct input. That is verbatim
    # [[an-anti-vacuity-floor-must-be-scoped-to-its-construct]], which this
    # repository had already paid for at .10c1 -- a floor scoped to the FILE where
    # the instrument-health question is scoped to the COLLECTION.
    #
    # So: the extractor is broken only if it found nothing ANYWHERE. One file with
    # no nodes is reported by name, and stays a finding rather than a verdict.
    if not trees:
        print("task-tree-digest: FLOOR: 0 task files parsed", file=sys.stderr)
        return 1
    if not any(t["nodes"] for t in trees):
        print(f"task-tree-digest: FLOOR: all {len(trees)} file(s) parsed to ZERO nodes — "
              "the extractor is broken, not the repository", file=sys.stderr)
        return 1
    if not any(t["status"] for t in trees):
        print(f"task-tree-digest: FLOOR: no file of {len(trees)} declares `- Status:` — "
              "the metadata extractor is broken", file=sys.stderr)
        return 1

    shown = 0
    for t in sorted(trees, key=lambda x: (x["status"] != "active", x["path"])):
        if args.open_only and not open_nodes(t):
            continue
        shown += 1
        for line in digest(t, args.detail, args.width):
            print(line)
        print()

    biggest = max(trees, key=lambda x: x["bytes"])
    print(f"{shown} tree(s) shown of {len(trees)} parsed; "
          f"{sum(len(open_nodes(t)) for t in trees)} open node(s) total.")
    print(f"largest file read: {biggest['bytes']:,} B ({os.path.basename(biggest['path'])}) — "
          f"read line-by-line, so no whole-file ceiling applies.")

    # REPORTED, never swallowed: a task file the workflow's own "Required Task File
    # Sections" says must carry a task tree, and which parses to none. It is a fact
    # about the repository, so it is printed and the exit code stays 0.
    empties = [t["path"] for t in trees if not t["nodes"]]
    if empties:
        print(f"\nNOTE: {len(empties)} task file(s) carry NO task-tree node — "
              "docs/TASK_TREE.md 'Required Task File Sections' mandates a Task tree:")
        for p in empties:
            print(f"  {p}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
