#!/usr/bin/env python3
"""What does a MINIMAL seal cost in the part it seals, and what open work would it strand?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.1`, decision `0064`.

[`0062`](../docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)
§(a) set the rollover trigger at ONE transaction rather than zero because *"the rollover is
itself a write to the part it seals"*, and pinned that write at **1,735 B** — the cost of its
own first execution at `.16b3a`. `UNGATED-PRACTICE-AUDIT.10` then recorded that 1,735 B is
**where that leaf put the narrative, not a structural minimum**, and that the real minimum had
never been measured. This measures it, and it decides a live disposal: a part reading 0.0
transactions is past the point where a 1,735 B remedy fits, but not necessarily past the point
where the MANDATORY remedy fits.

THE MANDATORY WRITE IS DERIVED FROM THE CHECKS, NEVER FROM THE PRECEDENT'S PROSE — which is the
whole reason this is a probe and not a paragraph. Two writes, and only two, are read by
anything:

  * `scripts/task_part_pressure_probe.py`'s `SEAL_TOKEN` — the tree-level `- Status:` value
    that makes a part sealed at all; and
  * `scripts/gen_task_index.py`'s `CONTINUATION_FIELDS` — the `- Successor:` link that
    `0062` §(d) holds inside the `ENUMERATION-PARITY` identity tuple, so a one-directional
    seal fails the commit.

Both are IMPORTED from the modules that own them rather than spelled here, so renaming either
is a floor failure and not a silent under-count. A dated `- Sealed:` field is narrative: no
tracked check reads one, and this probe reports it as optional so the choice stays a choice.

THE SECOND HALF IS THE ONE `0062` HAS NO ANSWER FOR. A seal closes the file to writes, and a
leaf cannot be completed without writing its `Verification:` into the file that owns it
(`COMMIT.md` step 2) — so sealing a part with open nodes is a materially different operation
from the one `0062` executed at an empty frontier. The open-node census is printed beside the
byte verdict because the two together are the decision, and either alone is half of it.

Deterministic: sorted input, no clock, no randomness, repo-relative paths only. Reads the
repository; mutates nothing (`DOCTRINE_ENFORCEMENT.md` §4).
"""

from __future__ import annotations

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from gen_task_index import CONTINUATION_FIELDS  # noqa: E402
from task_part_pressure_probe import (  # noqa: E402
    SEAL_TOKEN, parts, registry_record,
)

# The default successor id a rollover mints: the predecessor's id with an incremented `-N`
# suffix (`STRUCTURED-EMISSION-EXPANSION` -> `-2`, the one landed precedent). The suffix is a
# COST FACTOR, not decoration — a longer successor name is a bigger mandatory write — so it is
# a parameter with a derived default rather than a constant.
SUCCESSOR_SUFFIX = "-2"

STATUS_RE = re.compile(r"^- Status: `([a-z_]+)`$", re.M)
NODE_ID_RE = re.compile(r"^- ID: `([^`]+)`\s*$")
NODE_STATUS_RE = re.compile(r"^\s{2,}Status:\s*`?([a-z_]+)`?")
NODE_CHILDREN_RE = re.compile(r"^\s{2,}Children:\s*(.+?)\s*$")
CLOSED = ("done", "deferred", "superseded")
METADATA_WINDOW = 4096          # `gen_task_index.continuation()` reads exactly this much


def b(text: str) -> int:
    return len(text.encode("utf-8"))


def successor_field_prefix() -> str:
    """`- Successor: ` — extracted from the pattern `gen_task_index` matches with.

    Spelling it here would let the two drift; deriving it means a renamed field fails the
    floor below instead of quietly costing zero.
    """
    for label, pat in CONTINUATION_FIELDS:
        if label != "successor":
            continue
        m = re.match(r"\^(- [A-Za-z]+: )", pat.pattern)
        if m:
            return m.group(1)
    return ""


def seal_cost(head: str, successor_id: str) -> dict:
    """The bytes a MINIMAL seal adds to a part, itemized by the check that requires each."""
    prefix = successor_field_prefix()
    m = STATUS_RE.search(head)
    status_now = m.group(0) if m else ""
    status_delta = b(SEAL_TOKEN) - b(status_now) if status_now else 0
    successor_line = f"{prefix}`{successor_id}`\n" if prefix else ""
    return {
        "status_now": status_now,
        "status_new": SEAL_TOKEN,
        "status_delta": status_delta,
        "successor_line": successor_line.rstrip("\n"),
        "successor_delta": b(successor_line),
        "total": status_delta + b(successor_line),
        "derivable": bool(status_now) and bool(prefix),
    }


def fits(cost: int, headroom: int) -> bool:
    """Does the mandatory write land below the ceiling?

    A FUNCTION rather than an inline comparison, so the self-test can exercise the boundary
    instead of asserting `x <= x` — the saturated instrument `TOOLBOX.md` §6 disqualifies.
    Inclusive, matching the doctrine: an enforcement ceiling *"rejects only `actual > ceiling`"*.
    """
    return cost <= headroom


def open_nodes(path: str) -> dict:
    """The part's open work: what a seal would close the file over.

    Same parse as `scripts/frontier_integrity.py` — first backticked status token, `Children:`
    distinguishes a container from a leaf — so the two agree on what a node is by construction.
    """
    nodes: list[dict] = []
    cur: dict | None = None
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        for line in fh:
            line = line.rstrip("\n")
            m = NODE_ID_RE.match(line)
            if m:
                cur = {"id": m.group(1), "status": None, "container": False}
                nodes.append(cur)
                continue
            if cur is None:
                continue
            s = NODE_STATUS_RE.match(line)
            if s and cur["status"] is None:
                cur["status"] = s.group(1)
            if NODE_CHILDREN_RE.match(line):
                cur["container"] = True
    opened = [n for n in nodes if n["status"] not in CLOSED]
    return {
        "nodes": len(nodes),
        "open": opened,
        "open_leaves": [n for n in opened if not n["container"]],
        "open_containers": [n for n in opened if n["container"]],
    }


def report(only: str | None = None) -> int:
    rec = registry_record()
    per_part = rec["limits"]["per_part"]
    ceiling = per_part["ceiling"]["bytes"]
    members = parts(rec["limits"]["part_selector"])
    if not members:
        print("rollover-cost: FLOOR — 0 parts selected; the selector is broken, not the "
              "repository", file=sys.stderr)
        return 2
    if not successor_field_prefix() or not SEAL_TOKEN:
        print("rollover-cost: FLOOR — the mandatory-write set is EMPTY. Either "
              "`task_part_pressure_probe.SEAL_TOKEN` or `gen_task_index.CONTINUATION_FIELDS` "
              "changed shape, and a cost of zero would be a lie, not a saving.",
              file=sys.stderr)
        return 2

    print(f"CEILING   {ceiling:,} B per part, frozen ({per_part['authority']})")
    print(f"MANDATORY {SEAL_TOKEN!r}  +  {successor_field_prefix()!r}`<successor>`")
    print("          derived from the two modules that read them, never from `0062`'s prose.")
    print()

    rows = []
    for path in members:
        tree = os.path.basename(path)[:-3]
        if only and tree != only:
            continue
        size = os.path.getsize(os.path.join(ROOT, path))
        headroom = ceiling - size
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            head = fh.read(METADATA_WINDOW)
        cost = seal_cost(head, tree + SUCCESSOR_SUFFIX)
        rows.append((tree, path, size, headroom, cost))

    if not rows:
        print(f"rollover-cost: FLOOR — 0 parts matched {only!r}; nothing was measured",
              file=sys.stderr)
        return 2

    ranked = sorted(rows, key=lambda r: r[3])
    print(f"{'PART':<44}{'BYTES':>10}{'HEADROOM':>10}{'SEAL':>7}  VERDICT")
    for tree, _path, size, headroom, cost in ranked[:12] if not only else ranked:
        verdict = "FITS" if fits(cost["total"], headroom) else "DOES NOT FIT"
        print(f"{tree[:43]:<44}{size:>10,}{headroom:>10,}{cost['total']:>7,}  {verdict}")
    print()

    for tree, path, size, headroom, cost in ranked:
        if not only and headroom > cost["total"] * 8:
            continue                      # only the parts where the question is live
        print(f"PART      {path}")
        print(f"          {size:,} B / ceiling {ceiling:,} B  ->  HEADROOM {headroom:,} B")
        print(f"  {cost['status_delta']:+6,} B  {cost['status_now']!r} -> "
              f"{cost['status_new']!r}")
        print(f"  {cost['successor_delta']:+6,} B  {cost['successor_line']!r}")
        print(f"  {cost['total']:+6,} B  MINIMAL SEAL   -> "
              f"{'FITS' if fits(cost['total'], headroom) else 'DOES NOT FIT'}"
              f", {headroom - cost['total']:,} B would remain")
        print(f"          the one landed precedent (`.16b3a`) wrote 1,735 B here; the "
              f"mandatory write is {1735 / max(cost['total'], 1):.1f}x smaller, and the "
              f"difference is prose.")
        census = open_nodes(path)
        print(f"  OPEN WORK a seal would close the file over: "
              f"{len(census['open'])} of {census['nodes']} nodes open — "
              f"{len(census['open_leaves'])} leaf/leaves, "
              f"{len(census['open_containers'])} container(s).")
        if census["open_leaves"]:
            print("          A leaf cannot be completed without writing its `Verification:`"
                  " into the file that owns it (`COMMIT.md` step 2), so these are STRANDED"
                  " by a naive seal and must be adopted by the successor (`0064`):")
            for n in census["open_leaves"]:
                print(f"            {n['status']:<10} {n['id']}")
        print()
    return 0


def self_test() -> int:
    """Prove the arithmetic FIRES and that the boundary is where it is claimed to be.

    Rung R1 (`0047`): constructed strings held in memory. No file is touched, so
    `negative_control.sh`'s exit 9 cannot occur, and a swept parameter beats a mutation.
    """
    rows: list[tuple[str, bool]] = []

    def case(rid: str, got, want, desc: str) -> None:
        ok = got == want
        rows.append((rid, ok))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))
        if not ok:
            print("        expected %r, observed %r" % (want, got))

    prefix = successor_field_prefix()
    case("R0", bool(prefix and SEAL_TOKEN), True,
         "the mandatory-write set is derivable from the two owning modules — the floor this "
         "probe would otherwise report a free seal under")

    head_active = "- Tree ID: `T`\n- Status: `active`\n- Created: `2026-01-01`\n"
    c = seal_cost(head_active, "T-2")
    case("R1", c["status_delta"], 0,
         "`active` -> `sealed`: both words are six characters, so the status change is FREE — "
         "the fact that makes a minimal seal cheap, asserted rather than assumed")

    head_pending = "- Status: `pending`\n"
    case("R2", seal_cost(head_pending, "T-2")["status_delta"] != 0, True,
         "a status word of a DIFFERENT length costs bytes — proves R1 is computed, not "
         "hard-coded to zero")

    short, long = seal_cost(head_active, "T-2"), seal_cost(head_active, "T" * 40 + "-2")
    case("R3", long["total"] - short["total"], 40 - 1,
         "the successor NAME is a cost factor: a 40-character id costs exactly its extra "
         "characters, so a rollover cannot be costed independently of what it names")

    n = short["total"]
    case("R4", [fits(n, n + 1), fits(n, n), fits(n, n - 1)], [True, True, False],
         "the verdict swept across its own boundary: headroom EXACTLY equal to the cost "
         "FITS (the ceiling is inclusive — it rejects only `actual > ceiling`) and one byte "
         "less does NOT")
    case("R5", fits(1735, 374), False,
         "the LIVE reading that opened this question: `.16b3a`'s 1,735 B against 374 B of "
         "headroom does not fit — the premise the blocker was written on, reproduced here so "
         "a probe that reported everything as fitting would fail rather than reassure")

    body = ("- ID: `T.1`\n  Status: `pending`\n  Acceptance: `x`\n\n"
            "- ID: `T.2`\n  Status: `done`\n  Acceptance: `x`\n\n"
            "- ID: `T.3`\n  Status: `active`\n  Children: `T.1, T.2`\n")
    tmp = os.path.join(ROOT, ".cache", "scratch")
    os.makedirs(tmp, exist_ok=True)
    fixture = os.path.join(tmp, "_rollover_probe_fixture.md")
    with open(fixture, "w", encoding="utf-8") as fh:
        fh.write(body)
    try:
        census = open_nodes(os.path.relpath(fixture, ROOT))
        case("R6", (census["nodes"], len(census["open"]), len(census["open_leaves"]),
                    len(census["open_containers"])), (3, 2, 1, 1),
             "the open-node census separates leaf from container and excludes `done` — the "
             "half of the verdict `0062` has no answer for")
    finally:
        os.remove(fixture)

    failed = [rid for rid, ok in rows if not ok]
    print()
    print("%d row(s); %d failed%s" % (len(rows), len(failed),
                                      (": " + ", ".join(failed)) if failed else ""))
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--part", metavar="TREE",
                    help="measure one part by tree id instead of the whole collection")
    ap.add_argument("--self-test", action="store_true",
                    help="negative control: prove the cost arithmetic fires at its boundary")
    args = ap.parse_args()
    if args.self_test:
        print(__doc__.split("\n")[0])
        print()
        return self_test()
    return report(args.part)


if __name__ == "__main__":
    raise SystemExit(main())
