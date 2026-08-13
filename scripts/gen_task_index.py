#!/usr/bin/env python3
"""Generate `docs/TASK_TREE_INDEX.md` — the COMPLETE front door of `docs/tasks/`.

WHY THIS EXISTS, and it is a doctrine clause failing rather than a tidiness point.
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires that

    "A collection front door must state what completeness means. A literal table of
     contents proves every member, a generated index names its reproducible source, or
     an explicit query contract defines the complete target expansion. Presence of an
     index file alone proves none of these."

`docs/tasks/` has had no such artefact since `.10b` sealed `docs/TASK_TREE.md` to one row
per OPEN tree: that surface names 18 of 88 members and states no contract for the other
70. This file is the missing artefact, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1`
owns it.

WHY IT IS THE FIRST THING `.16b` NEEDS, measured rather than asserted. All three candidate
operations on this collection's aggregate depend on it:

  * a SEAL, because a departing member takes the work-unit-id resolution with it --
    222 of 479 governed-era commit-touch events, measured by
    `scripts/task_collection_seal_probe.py --seal-set terminal`;
  * a RECLASSIFICATION to `maintained_reference`, whose containment is a "bounded
    COMPLETE MANDATORY INDEX and navigation depth" and whose minimum fail list names
    "incomplete direct navigation" outright;
  * a STANDING EXEMPTION, because a reviewed authority record cannot exempt a surface
    whose membership nobody can enumerate.

THE FOUR CONSTRAINTS, from that leaf's acceptance, and each one is a property of the
emitted file rather than an intention:

  (1) COMPLETE over the whole collection, terminal members included. The member set is
      the registry's OWN part selector re-run against `git ls-files` -- never a list
      typed here -- and the run FLOORS if it produces nothing.
  (2) BOUNDED. One identity row per member (tree, status, lane, node count, live-or-
      sealed locator) and nothing else. NEVER a frontier restatement: `0042` measured
      416 of 508 leaves re-stated into `docs/TASK_TREE.md`, and 88 rows of that prose is
      how that surface reached 337,138 B.
  (3) DERIVED. A hand-kept list mirroring an authoritative set is decision `0033`'s
      shadow on all three tests, so this generator and its output move in ONE commit --
      the discipline `KNOWLEDGE-MAP` already imposes on its own map.
  (4) IT CARRIES THE ID DOMAIN. The resolution four registry checks perform is over
      DECLARED NODE IDS (`live_doc_inventory.LEAF_ID_RE`), not over file names, so an
      index of files alone would leave those 222 events unresolvable the moment a member
      departs. The `## Node id domain` section is that domain, emitted in the declaring
      files' own `- ID: ` syntax so ONE regex reads both (`feedback_full_factorization`).

HOW COMPLETENESS IS PROVED, mechanically and on every commit. Two `ENUMERATION-PARITY`
pairs hold this file against the collection: the identity tuples (tree, status, lane,
node count, state) and the node-id domain, both at EXACT parity in both directions, both
count-floored. `--check` below is the same predicate at whole-file strength for an author
running it by hand or from a hook. A declaration of completeness that nothing re-derives
is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

Deterministic: sorted input, no clock, no randomness, repo-relative paths only. In its
default and `--stdout` modes it reads the repository and writes exactly one tracked file;
`--check` and `--json` mutate nothing.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# IMPORTED from the modules that own them. `LEAF_ID_RE` is the id domain every owner
# check resolves against; `parse_tree` is `.16a`'s streaming reader, which is why this
# generator costs the same on a 9 KB tree and a 571 KB one. A forked status parser or a
# forked id pattern would have to be re-taught every lesson its original already carries.
from live_doc_inventory import LEAF_ID_RE, REGISTRY, sh  # noqa: E402
from task_tree_digest import parse_tree  # noqa: E402

INDEX = "docs/TASK_TREE_INDEX.md"
SURFACE = "docs/tasks/"
FRONT_DOOR = "docs/TASK_TREE.md"

# The fenced set ids the two ENUMERATION-PARITY pairs read. Named here and in
# `scripts/check_enumeration_parity.sh`; the fence is what stops that check degrading
# back to whole-file matching, which decision `0037` measured as vacuous.
IDENTITY_SET = "task-tree-identity"
ID_DOMAIN_SET = "task-node-ids"

# Floors. Both are DERIVED rather than fitted, and both are scoped to the INSTRUMENT
# rather than to any one file -- the lesson `.10c1` paid for and `.16a` re-paid
# ([[an-anti-vacuity-floor-must-be-scoped-to-its-construct]]). A single tree that
# declares no node is a fact about the repository (`docs/tasks/RESUME-POINTER-CONTRACT.md`
# is one); a run that finds no member, or no id ANYWHERE, is a broken extractor.
MEMBER_FLOOR = 2       # the collection had 2 members on 2026-05-14 and never fewer
ID_FLOOR = 1


def part_selector() -> dict:
    """The collection's part selector, read from the registry that declares it.

    Never a glob typed here: the registry is the local authority for what a member IS,
    and it already states the one exclusion and the reason for it (`TEMPLATE.md` is the
    per-part contract in executable form, so holding it to the per-part budget would be
    circular). Re-typing the glob would fork that decision into two places.
    """
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg["surfaces"]:
        if rec.get("path") == SURFACE:
            return rec["limits"]["part_selector"]
    raise SystemExit(
        f"task-index: FLOOR: {REGISTRY} declares no record for {SURFACE} — the registry "
        "reader is broken, not the repository"
    )


def members() -> list[str]:
    """Every member path, from the declared selector re-run against `git ls-files`."""
    sel = part_selector()
    glob = re.fullmatch(r"(.*)/\*\.md", sel["glob"])
    if not glob:
        raise SystemExit(
            f"task-index: FLOOR: {SURFACE} declares part_selector.glob {sel['glob']!r}, "
            "which this generator cannot re-run — teach it the shape; do not hand-list "
            "the members"
        )
    exclude = set(sel.get("exclude", []))
    return sorted(p for p in sh("git", "ls-files", glob.group(1)).splitlines()
                  if p.endswith(".md") and p not in exclude)


# The two Metadata fields a ROLLOVER writes, in the two directions it writes them
# (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a`, decision `0062`). Anchored, and only the
# FIRST backticked token is taken: both fields carry prose after the id, and a rollover that
# named its counterpart only in prose would be a link nothing re-derives.
CONTINUATION_FIELDS = (
    ("continues", re.compile(r"^- Continues: `([A-Z][A-Z0-9-]*)`", re.M)),
    ("successor", re.compile(r"^- Successor: `([A-Z][A-Z0-9-]*)`", re.M)),
)
NO_CONTINUATION = "—"


def continuation(path: str) -> str:
    """One member's rollover link(s), in the order a chain is read: back, then forward.

    A sealed member names its successor and a continued member names its predecessor, so this
    ONE column carries both directions of every rollover — which is what makes the link part of
    the `ENUMERATION-PARITY` identity tuple rather than prose beside it. A seal that writes the
    link in one direction only leaves the two sides of that pair unequal and FAILS the commit.
    """
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        head = fh.read(4096)          # Metadata is the first section of every member
    parts = [f"{label} `{m.group(1)}`"
             for label, pat in CONTINUATION_FIELDS for m in [pat.search(head)] if m]
    return "; ".join(parts) if parts else NO_CONTINUATION


def node_ids(path: str) -> list[str]:
    """The node ids one member DECLARES, read line-by-line at any file size.

    `LEAF_ID_RE` is `^`-anchored under `re.M`, so matching it per line is exactly the
    whole-file `findall` `live_doc_inventory.task_leaf_ids()` performs -- the same
    domain, without ever materialising a 571 KB file into one view (`.16a`).
    """
    out = []
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        for line in fh:
            m = LEAF_ID_RE.match(line)
            if m:
                out.append(m.group(1))
    return out


def collect() -> list[dict]:
    """One identity record per member. The whole data model of this index."""
    rows = []
    for path in members():
        tree = os.path.basename(path)[:-3]
        parsed = parse_tree(path)
        ids = sorted(set(node_ids(path)))
        rows.append({
            "tree": tree,
            "status": parsed["status"] or "?",
            "lane": parsed["lane"] or "?",
            "nodes": len(ids),
            # `live` while the member is a file in the collection. The word is part of
            # the parity tuple rather than decoration: an archive transition must move
            # it, and a seal that forgot to would fail the pair instead of passing.
            "state": "live",
            "locator": os.path.relpath(path, os.path.dirname(INDEX)),
            # A rollover's predecessor/successor link, BOTH directions, in the parity tuple.
            # Distinct from `state` on purpose: `state` answers "are this member's bytes still
            # in the collection", which an ARCHIVE transition moves; a SEALED member is still a
            # live file, still a part, still under the per-part limit (`0062` §(d)).
            "continuation": continuation(path),
            "ids": ids,
        })
    return rows


# Prose is hard-wrapped so the widest content line in this file stays a TABLE ROW.
# Maximum content-line bytes is an independent pressure axis the doctrine names in its
# own words, and `0040` called it "the axis nobody measures"; a generator that emitted
# one 700-byte paragraph line would put this surface past that axis on the day it landed.
WRAP = 92


def _wrap(text: str) -> list[str]:
    """Greedy hard-wrap at `WRAP` columns, never splitting a word."""
    out, line = [], ""
    for word in text.split(" "):
        if line and len(line) + 1 + len(word) > WRAP:
            out.append(line)
            line = word
        else:
            line = f"{line} {word}" if line else word
    if line:
        out.append(line)
    return out


def render(rows: list[dict]) -> str:
    """The emitted document. Identity only — no frontier, no prose per member."""
    ids = sorted({i for r in rows for i in r["ids"]})
    out = [
        "# Task-tree collection index",
        "",
        "<!-- GENERATED FILE — DO NOT EDIT.",
        f"     Source:     {SURFACE} (`git ls-files`, via the part selector",
        f"                 `{REGISTRY}` declares)",
        "     Regenerate: python3 scripts/gen_task_index.py",
        "     Verify:     python3 scripts/gen_task_index.py --check",
        "     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->",
        "",
    ]
    out += _wrap(
        f"**What completeness means here.** This file is the *complete* front door of "
        f"`{SURFACE}` — a **generated index naming its reproducible source**, the second "
        "of the three proofs "
        "[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../LIVE_DOCUMENT_SIZE_CONTAINMENT.md) "
        "accepts. Every member is here, terminal ones included. The member set is the "
        "registry's own part selector re-run against `git ls-files`, so this file cannot "
        f"fall behind the collection without failing a gate. [`{FRONT_DOOR}`](TASK_TREE.md) "
        "remains the *workflow* document and the live window over OPEN trees; it names "
        "this file as its completeness contract."
    )
    out.append("")
    out += _wrap(
        "**What it is not.** Not a second copy of any tree's frontier "
        "([`0042`](decisions/0042-task-tree-index-is-a-mixed-surface.md)): one identity "
        "row per member, and nothing a tree file already says. Open a member for its "
        "frontier, or run `python3 scripts/task_tree_digest.py` for the working set of "
        "every tree at any file size."
    )
    out.append("")
    out += _wrap(
        "**Why the `Continuation` column is here.** A tree that reaches its per-part rollover "
        "trigger is `sealed` and continued by a successor "
        "([`0062`](decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)). "
        "Both directions of that link are cells of the identity tuple below, so a rollover that "
        "names its counterpart in only one file fails `ENUMERATION-PARITY` rather than passing "
        "quietly. A `sealed` member's locator still reads `live`: it is closed to writes, not "
        "archived."
    )
    out.append("")
    out += _wrap(
        "**Why the node ids are here.** They are the domain in which every commit "
        "subject's work-unit id resolves (`MEMORY_ARCHITECTURE.md` §8), and in which four "
        "registry checks resolve their owner ids. A member that ever leaves this "
        "collection must not take that domain with it, so the domain is held here and not "
        "only in the files."
    )
    out += [
        "",
        f"## Members ({len(rows)})",
        "",
        f"<!--enum:{IDENTITY_SET}-->",
        "| Tree | Status | Roadmap lane | Nodes | Locator | Continuation |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for r in rows:
        out.append(f"| `{r['tree']}` | `{r['status']}` | {r['lane']} | {r['nodes']} | "
                   f"[{r['state']}]({r['locator']}) | {r['continuation']} |")
    out += [
        f"<!--/enum:{IDENTITY_SET}-->",
        "",
        f"## Node id domain ({len(ids)})",
        "",
    ]
    out += _wrap(
        "Emitted in the declaring files' own `- ID: ` syntax, so the single pattern "
        "`live_doc_inventory.LEAF_ID_RE` reads this projection and its sources alike."
    )
    out += ["", f"<!--enum:{ID_DOMAIN_SET}-->"]
    out += [f"- ID: `{i}`" for i in ids]
    out += [f"<!--/enum:{ID_DOMAIN_SET}-->", ""]
    return "\n".join(out)


def build() -> tuple[str, list[dict]]:
    """Render, with both floors asserted before a byte is written or compared."""
    rows = collect()
    if len(rows) < MEMBER_FLOOR:
        raise SystemExit(
            f"task-index: FLOOR: the declared part selector produced {len(rows)} "
            f"member(s) over {SURFACE} (floor {MEMBER_FLOOR}) — the selector is broken, "
            "not the repository"
        )
    ids = {i for r in rows for i in r["ids"]}
    if len(ids) < ID_FLOOR:
        raise SystemExit(
            f"task-index: FLOOR: 0 node ids parsed from {len(rows)} member(s) — the id "
            "extractor is broken, not the repository"
        )
    return render(rows), rows


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true",
                    help="regenerate in memory and compare with the committed file; "
                         "exit 1 on any drift, mutating nothing")
    ap.add_argument("--stdout", action="store_true", help="write to stdout, not the file")
    ap.add_argument("--json", action="store_true", help="emit the identity data as JSON")
    args = ap.parse_args()

    text, rows = build()

    if args.json:
        json.dump({"index": INDEX, "surface": SURFACE, "members": rows},
                  sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    if args.stdout:
        sys.stdout.write(text)
        return 0

    path = os.path.join(ROOT, INDEX)
    if args.check:
        if not os.path.exists(path):
            print(f"task-index: FAIL: {INDEX} does not exist — the collection has no "
                  "complete front door. Run `python3 scripts/gen_task_index.py`.",
                  file=sys.stderr)
            return 1
        with open(path, encoding="utf-8") as fh:
            have = fh.read()
        if have == text:
            print(f"task-index: ok: {INDEX} reproduces from {len(rows)} member(s) and "
                  f"{sum(len(r['ids']) for r in rows)} declared node id(s)")
            return 0
        want_lines, have_lines = text.split("\n"), have.split("\n")
        print(f"task-index: FAIL: {INDEX} is STALE — it does not reproduce from "
              f"{SURFACE}. Run `python3 scripts/gen_task_index.py` and commit the "
              "result in the same change.", file=sys.stderr)
        shown = 0
        for n, (w, h) in enumerate(zip(want_lines, have_lines), 1):
            if w != h and shown < 5:
                print(f"task-index:   line {n}: committed {h[:110]!r}", file=sys.stderr)
                print(f"task-index:   line {n}: derived   {w[:110]!r}", file=sys.stderr)
                shown += 1
        if len(want_lines) != len(have_lines):
            print(f"task-index:   line count: committed {len(have_lines)}, derived "
                  f"{len(want_lines)}", file=sys.stderr)
        return 1

    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    print(f"task-index: wrote {INDEX}: {len(rows)} member(s), "
          f"{len({i for r in rows for i in r['ids']})} node id(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
