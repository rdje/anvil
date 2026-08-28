#!/usr/bin/env python3
"""Does the operation a registry record names as a collection's MEMBER BOUND have a
subject — and could a member in that subject actually leave?

`docs/live-doc-registry.json` records a `file_count` that **no operation bounds** for four
collections, each naming (or having named) *"an archive transition for retired members"* as
the operation that would bound it. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4` has to
decide what replaces those limits, and the cheap step is the one `0066` §(a) generalizes:
**test the named candidate before choosing between the alternatives.** An operation is a
bound only if it has a subject and that subject can move.

THREE LEGS, REPORTED SEPARATELY AND NEVER SUMMED (the doctrine's step 4 forbids forcing
disjoint arithmetic onto overlapping products):

  * **SUBJECT** — members in the retirement state the named operation acts on, *today*,
    read from the state's own declared carrier. A collection whose schema has **no such
    state at all** reports `unrepresentable`, which is a different verdict from `0` and is
    kept different on purpose: `-2.24` had to repair a leaf that let a byte-neutral edit
    and a prescribed edit share one label.
  * **REMOVAL** — members ever deleted or renamed out of the collection, over **all**
    history. This is the operation's *effect* rather than its marker, so it needs no
    per-collection vocabulary and cannot go stale against one: a member budget is a
    function of the operation that REMOVES members, so an empty removal history is the
    monotonicity claim measured rather than asserted.
  * **PRECONDITION** — `archive_terminal` is for *"exact historical evidence **not needed
    in ordinary reading**"*. That is a testable claim about a collection, and it is the
    ground `0060` §(a) rejected the same candidate on for `docs/tasks/`. Counts inbound
    references from tracked files **outside** the collection, and how many of those files
    are a **Tier-1 mandatory read** or a **registered doctrine check** — both derived, from
    `SESSION_BOOTSTRAP.md` and from the driver's own `DOCTRINES` array.

**NOT A GATE**, like `task_collection_seal_probe.py`: the exit code is *instrument* health.
A collection with no bound prints at exit `0`; a floor trips at exit `2`. Classification
belongs to the owning leaf, never to this file.

**THE CITATION LEG IS AN UNDER-COUNT, AND THE DIRECTION IS DELIBERATE.** A member is found
by its filename stem, which catches every link (`[`0066`](…/0066-a-target-….md)`) and every
path mention, but misses a bare backticked `` `0046` `` with no link beside it. An
under-count argues *against* the conclusion this probe is usually cited for — that these
members are too heavily read to archive — so the bias cannot manufacture that finding.
`TOOLBOX.md`'s residue rule is the same choice made in the other direction.

**THE `RETIREMENT` TABLE IS AUTHORITATIVE, NOT A SHADOW** (`0033` test 1): no set in this
repository enumerates *"how a member of collection X is marked retired"*. It cannot silently
miss a collection, because the **selection** comes from the registry — a selected collection
with no entry here is a hard failure, never a skip.

Usage:
    python3 scripts/collection_bound_operation_probe.py [--json]
    python3 scripts/collection_bound_operation_probe.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from live_doc_inventory import _parts  # noqa: E402 — the registry's own part selector
from task_collection_seal_probe import (  # noqa: E402 — one meaning of "terminal", not two
    TERMINAL_STATUSES,
    members as seal_members,
)

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
REGISTRY = "docs/live-doc-registry.json"
BOOTSTRAP_CONTRACT = "SESSION_BOOTSTRAP.md"
DOCTRINE_DRIVER = "scripts/check_doctrines.sh"

EXIT_OK = 0
EXIT_FLOOR = 2

# How a member of each collection records that it has been retired -- the state the
# registry's own `bounding_operation` acts on. Authoritative (see the module docstring),
# floored against the registry's selection so a fourth collection cannot slip past.
#
# `kind` is the carrier, never a synonym for the collection:
#   front_matter_field  a `key: value` line in the member's own YAML front matter
#   front_door_column   a column of the collection's literal table-of-contents front door
#   unrepresentable     the member schema has NO field able to carry the state
RETIREMENT: dict[str, dict] = {
    "docs/decisions/": {
        "kind": "front_door_column",
        "carrier": "docs/decisions/INDEX.md",
        "column": "Status",
        "live_value": "accepted",
        "schema": "docs/decisions/INDEX.md's own Status column, held in sync with the "
                  "record files by MEMORY-ARCH",
    },
    "docs/knowledge/": {
        "kind": "front_matter_field",
        "field": "status",
        "live_value": "current",
        "schema": "knowledge-map/templates/FACT_TEMPLATE.md — `status: current | "
                  "superseded | deprecated`",
    },
    "docs/tasks/": {
        "kind": "tree_status_terminal",
        "carrier": "each member's own `- Status:` metadata field",
        "schema": "docs/TASK_TREE.md *Status Vocabulary* — a row leaves the live index at a "
                  "terminal status, and TERMINAL_STATUSES is imported from "
                  "task_collection_seal_probe rather than re-typed",
    },
    # THE TWO COLLECTIONS THAT ENTERED AFTER THIS TABLE WAS WRITTEN, added at
    # `CONTROL-SURFACE-HEALTH.3`. Both are `unrepresentable` for the SAME reason and it is a
    # stronger one than `docs/evidence/`'s: their membership is held at **exact parity, in both
    # directions**, against a catalogue row set by `ENUMERATION-PARITY` — pair 12 for the
    # doctrines, pair 11 for the toolbox. A record exists **iff** its row exists, so *"a member
    # that is retired but still present"* is not merely unwritten, it is a state the gate
    # forbids. Neither record carries front matter, a `status:` or a `supersedes:` of any kind,
    # which was checked rather than assumed.
    "docs/doctrines/": {
        "kind": "unrepresentable",
        "schema": "docs/doctrines/<id>.md — a prose record with no front matter and no status "
                  "field; membership is DOCTRINE_ENFORCEMENT.md §10's row set, held at exact "
                  "parity by ENUMERATION-PARITY pair 12",
        "reason": "A doctrine record is retired by leaving the driver's DOCTRINES array, which "
                  "removes its §10 row, which the parity pair then requires to remove the "
                  "record in the same commit. There is no interval in which a retired member "
                  "is still a member, so the class cannot be marked, let alone counted.",
    },
    "docs/toolbox/": {
        "kind": "unrepresentable",
        "schema": "docs/toolbox/<instrument>.md — a prose record with no front matter and no "
                  "status field; membership is TOOLBOX.md's catalogue row set, held at exact "
                  "parity by ENUMERATION-PARITY pair 11",
        "reason": "Identical to docs/doctrines/: an instrument is retired by losing its "
                  "catalogue row, and the parity pair requires the record to go with it in the "
                  "same commit. The retirement class is unrepresentable rather than empty.",
    },
    "docs/evidence/": {
        "kind": "unrepresentable",
        "schema": "docs/evidence/README.md + scripts/evidence_digest.sh — the 8 fields "
                  "EVIDENCE-CITATIONS leg 2 enforces (bank, claim, owning_leaf, commit, "
                  "date, command, report_sha256, coverage_gaps)",
        "reason": "A digest carries no status, supersedes or retired field of any kind, "
                  "so `a digest whose claim has been superseded by a later banked run` "
                  "cannot be written down, let alone counted. The class is not empty; it "
                  "is unrepresentable.",
    },
}

FRONT_MATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
TABLE_ROW_RE = re.compile(r"^\s*\|")
TIER1_HEADING_RE = re.compile(r"^##\s+Tier 1\b")
HEADING_RE = re.compile(r"^##\s")
BACKTICKED_PATH_RE = re.compile(r"`([A-Za-z0-9_./-]+\.(?:md|sh|py|rs|json|toml))`")
DOCTRINE_ROW_RE = re.compile(r'^\s*"[^"|]+\|[^|]*\|([^"]+)"\s*$')


# ── derivations ───────────────────────────────────────────────────────────────────────

def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True,
                          text=True, check=False).stdout


def tracked() -> list[str]:
    return sorted(p for p in git("ls-files").split("\n") if p)


UNBOUNDED_MEMBER_COUNT = ("unmet", "inapplicable")


def unmet_collections(reg: dict) -> list[dict]:
    """Every registry record whose member count no OPERATION bounds.

    Selected on what the record DECLARES, so the set widens with the registry and this
    probe never has to be told about a fourth collection.

    **BOTH STATUSES, AND THE SECOND ONE IS WHY THIS PROBE STAYS HONEST.** A first cut
    selected `unmet` alone — the state a collection is in *before* anyone rules on it. But
    `0068`'s falsifier is *"this record is falsified the day any REMOVAL leg reads
    nonzero"*, and executing the ruling flips the record to `inapplicable`, which would
    have dropped the collection out of the universe **in the very commit that acted on the
    measurement**: the reverify would report a smaller set than the record published, and
    the falsifier would stop being watched for the collection it was most about. That is
    `0051`'s stale-on-arrival failure reached through a selector instead of through a
    field. `inapplicable` here means *the member count has no bounding operation and we
    have ruled on that* — the same fact, dispositioned — so both belong in one universe.

    `derived` is correctly excluded: a member count with a real number behind it is not
    this probe's subject.
    """
    out = []
    for rec in reg.get("surfaces", []):
        lim = rec.get("limits") or {}
        fc = lim.get("file_count") or {}
        if fc.get("status") not in UNBOUNDED_MEMBER_COUNT:
            continue
        # AND IT MUST BE A COLLECTION, which the first cut did not ask (`CONTROL-SURFACE-HEALTH.3`).
        # Selecting on `file_count.status` alone reads `kind: singleton` records whose `unit` is
        # "top-level sections" — a file's own `##` headings — and this probe's three legs are all
        # about a MEMBER LEAVING: a retirement state it can be marked with, a removal history, and
        # `archive_terminal`'s "not needed in ordinary reading". A section is none of those; it is a
        # PART, bounded by `--partitions`, and "an archive transition for retired members" was never
        # its candidate bound. Measured when the floor finally tripped: 16 records selected, of which
        # 10 were singletons, so the probe was asking a collection's question of ten files.
        #
        # THE FLOOR IS WHAT FOUND IT, AND IT FOUND IT LATE: the trip is on the FIRST unlisted path,
        # so a singleton entering the registry looked identical to a collection nobody had described.
        # `USER_GUIDE.md` was the first singleton to be declared `inapplicable`
        # (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c2`, `2026-08-19`), and it stood red from
        # that day — a control offline for nine days while every gate was green.
        if rec.get("kind") != "collection":
            continue
        out.append({
            "path": rec["path"],
            "lifecycle": rec["lifecycle"],
            "selector": lim.get("part_selector"),
            "file_count_status": fc.get("status"),
            "bounding_operation": fc.get("bounding_operation")
            or fc.get("replaced_by") and f"RULED ON — replaced by {fc['replaced_by']}",
            "operation_exists": fc.get("operation_exists"),
            "owner": fc.get("owner") or fc.get("authority"),
            "aggregate_status": (lim.get("aggregate") or {}).get("status"),
        })
    return out


def members(selector: dict) -> list[str]:
    """The collection's members — `live_doc_inventory._parts` REUSED, never re-implemented.

    `--partitions` already owns what a part is (the glob's `*` matches within one path
    segment, and the record's `exclude` list is honoured), and a second implementation of
    that selection here is the shape `feedback_full_factorization` forbids. The first cut
    of this function did fork it, and reported `docs/decisions/` at **68** members where
    the registry's own reader says **67** — it had dropped the `exclude` that keeps the
    front door out of its own per-part budget.
    """
    return [p["name"] for p in _parts(selector)]


def tier1_reads() -> set[str]:
    """The reads SESSION_BOOTSTRAP.md's Tier 1 table calls invariant of the work.

    DERIVED from the contract, never listed here -- the same choice
    live_doc_inventory.read_tiers() makes, and for the same reason (`0033`).
    """
    text = open(os.path.join(ROOT, BOOTSTRAP_CONTRACT), encoding="utf-8").read()
    out: set[str] = set()
    inside = False
    for ln in text.split("\n"):
        if TIER1_HEADING_RE.match(ln):
            inside = True
            continue
        if inside and HEADING_RE.match(ln):
            break
        if inside and TABLE_ROW_RE.match(ln):
            out.update(BACKTICKED_PATH_RE.findall(ln))
    return out


def doctrine_checks() -> set[str]:
    """The check scripts the driver actually registers -- read from its DOCTRINES array."""
    text = open(os.path.join(ROOT, DOCTRINE_DRIVER), encoding="utf-8").read()
    out: set[str] = set()
    inside = False
    for ln in text.split("\n"):
        if ln.startswith("DOCTRINES=("):
            inside = True
            continue
        if inside and ln.startswith(")"):
            break
        m = DOCTRINE_ROW_RE.match(ln)
        if inside and m:
            out.add(m.group(1).strip())
    return out


# ── leg 1: the subject class ──────────────────────────────────────────────────────────

def subject_leg(path: str, mem: list[str]) -> dict:
    """Members in the retirement state the named operation acts on, today."""
    spec = RETIREMENT[path]
    kind = spec["kind"]
    if kind == "unrepresentable":
        return {"verdict": "unrepresentable", "retired": [], "unknown": [],
                "examined": len(mem), "schema": spec["schema"], "reason": spec["reason"]}

    retired: list[dict] = []
    unknown: list[str] = []

    if kind == "front_matter_field":
        field, live = spec["field"], spec["live_value"]
        for p in mem:
            m = FRONT_MATTER_RE.match(open(os.path.join(ROOT, p), encoding="utf-8").read())
            if not m:
                unknown.append(p)
                continue
            got = next((ln.split(":", 1)[1].strip()
                        for ln in m.group(1).split("\n")
                        if ln.startswith(f"{field}:")), None)
            if got is None:
                unknown.append(p)
            elif got != live:
                retired.append({"member": p, "value": got})
    elif kind == "tree_status_terminal":
        # REUSED, NEVER RE-IMPLEMENTED (`feedback_full_factorization`): the member list,
        # the `- Status:` parse and the terminal set are all task_collection_seal_probe's,
        # so "terminal" cannot come to mean two different things in two instruments.
        for r in seal_members():
            if r["path"] not in mem:
                continue
            if r["status"] == "?":
                unknown.append(r["path"])
            elif r["status"] in TERMINAL_STATUSES:
                retired.append({"member": r["path"], "value": r["status"]})
    elif kind == "front_door_column":
        rows = index_rows(spec["carrier"])
        col, live = spec["column"], spec["live_value"]
        stems = {os.path.basename(p) for p in mem}
        for target, cells in rows:
            if target not in stems:
                continue
            got = cells.get(col)
            if got is None:
                unknown.append(target)
            elif got != live:
                retired.append({"member": target, "value": got})
    else:  # pragma: no cover - guarded by the floor below
        raise SystemExit(f"collection-bound: FLOOR: unknown retirement kind {kind!r}")

    return {"verdict": "measured", "retired": retired, "unknown": sorted(unknown),
            "examined": len(mem), "schema": spec["schema"]}


def index_rows(carrier: str) -> list[tuple[str, dict]]:
    """(link target, {header: cell}) for every data row of a literal-TOC front door.

    Escape-aware, because a GFM row splits on every UNESCAPED pipe -- the predicate
    TABLE-RENDER-FIDELITY is built on. A row carrying FEWER cells than the header is
    reported with the missing columns ABSENT rather than padded: the spec pads them for
    rendering, but a reader looking for a Status finds nothing there, and calling that
    `accepted` would invent the very fact this leg exists to measure.
    """
    lines = open(os.path.join(ROOT, carrier), encoding="utf-8").read().split("\n")
    header: list[str] | None = None
    out: list[tuple[str, dict]] = []
    for ln in lines:
        if not TABLE_ROW_RE.match(ln):
            header = None
            continue
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", ln.strip())[1:-1]]
        if header is None:
            header = cells
            continue
        if all(set(c) <= {"-", ":"} and c for c in cells):
            continue
        link = re.match(r"\[[^\]]*\]\(([^)#]+)", cells[0]) if cells else None
        if not link:
            continue
        out.append((os.path.basename(link.group(1)),
                    {h: c for h, c in zip(header, cells)}))
    return out


# ── leg 2: the removal history ────────────────────────────────────────────────────────

def removal_leg(path: str) -> dict:
    """Members ever deleted from, or renamed out of, the collection — over ALL history.

    The operation's EFFECT, so it needs no per-collection vocabulary. `--diff-filter=DR`
    over the whole reflog-reachable graph: a rename whose destination stays inside the
    collection is a move, not a departure, and is excluded by name.
    """
    out = git("log", "--all", "--diff-filter=DR", "--name-status", "--format=%H",
              "--", path)
    removed: list[dict] = []
    commit = ""
    for ln in out.split("\n"):
        if not ln.strip():
            continue
        if not ln[0].isupper() or "\t" not in ln:
            commit = ln.strip()
            continue
        parts = ln.split("\t")
        status, src = parts[0], parts[1]
        dest = parts[2] if len(parts) > 2 else None
        if status.startswith("R") and dest and dest.startswith(path):
            continue
        removed.append({"commit": commit[:12], "status": status,
                        "member": src, "dest": dest})
    return {"removed": removed, "count": len(removed)}


# ── leg 3: the archive precondition ───────────────────────────────────────────────────

def precondition_leg(path: str, mem: list[str], all_tracked: list[str],
                     tier1: set[str], checks: set[str]) -> dict:
    """Inbound references from OUTSIDE the collection, and how many are mandatory reads.

    A member is located by its filename stem, an under-count in the direction stated in
    the module docstring. Files inside the collection are excluded: a record citing its
    own neighbour is not evidence that the collection is read from elsewhere.
    """
    stems = {p: os.path.splitext(os.path.basename(p))[0] for p in mem}
    outside = [p for p in all_tracked if not p.startswith(path)]
    per_member = {p: set() for p in mem}
    citing: set[str] = set()
    for f in outside:
        try:
            text = open(os.path.join(ROOT, f), encoding="utf-8", errors="ignore").read()
        except (IsADirectoryError, FileNotFoundError, PermissionError):
            continue
        for p, stem in stems.items():
            if stem and stem in text:
                per_member[p].add(f)
                citing.add(f)
    return {
        "citations": sum(len(v) for v in per_member.values()),
        "citing_files": len(citing),
        "mandatory_reads": sorted(citing & tier1),
        "doctrine_checks": sorted(citing & checks),
        "uncited_members": sorted(p for p, v in per_member.items() if not v),
        "most_cited": sorted(((len(v), p) for p, v in per_member.items()),
                             reverse=True)[:5],
    }


# ── report ────────────────────────────────────────────────────────────────────────────

def collect(reg: dict, all_tracked: list[str], floors: bool = True) -> dict:
    selected = unmet_collections(reg)
    if floors and not selected:
        raise SystemExit("collection-bound: FLOOR: 0 registry record declares "
                         "file_count.status 'unmet' — the selector is broken, or this "
                         "probe's subject no longer exists")
    tier1, checks = tier1_reads(), doctrine_checks()
    if floors and not tier1:
        raise SystemExit("collection-bound: FLOOR: 0 Tier-1 read extracted from "
                         f"{BOOTSTRAP_CONTRACT} — the extractor is broken, not the contract")
    if floors and not checks:
        raise SystemExit("collection-bound: FLOOR: 0 registered check extracted from "
                         f"{DOCTRINE_DRIVER} — the extractor is broken, not the driver")

    rows = []
    total_citations = 0
    for coll in selected:
        path = coll["path"]
        if path not in RETIREMENT:
            raise SystemExit(
                f"collection-bound: FLOOR: {path} is selected by the registry but carries "
                "no RETIREMENT entry — a collection whose retirement state nobody has "
                "described cannot be measured, and skipping it would report a smaller "
                "class than exists")
        mem = members(coll["selector"]) if coll["selector"] else []
        if floors and not mem:
            raise SystemExit(f"collection-bound: FLOOR: 0 member selected for {path} by "
                             f"selector {coll['selector']!r} — the selector is broken")
        pre = precondition_leg(path, mem, all_tracked, tier1, checks)
        total_citations += pre["citations"]
        rows.append({**{k: v for k, v in coll.items() if k != "selector"},
                     "members": len(mem),
                     "subject": subject_leg(path, mem),
                     "removal": removal_leg(path),
                     "precondition": pre})
    if floors and total_citations == 0:
        raise SystemExit("collection-bound: FLOOR: 0 inbound citation found for any "
                         "member of any collection — the citation scan is broken")
    return {"tier1_reads": len(tier1), "doctrine_checks": len(checks),
            "collections": rows}


def report(data: dict) -> int:
    print(f"Tier-1 mandatory reads derived from {BOOTSTRAP_CONTRACT}: "
          f"{data['tier1_reads']}   |   registered checks derived from "
          f"{DOCTRINE_DRIVER}: {data['doctrine_checks']}\n")
    for c in data["collections"]:
        s, r, p = c["subject"], c["removal"], c["precondition"]
        print(f"=== {c['path']}  ({c['lifecycle']}, {c['members']} member(s))")
        print(f"    named bound : {c['bounding_operation']}")
        print(f"    owner       : {c['owner']}   operation_exists: {c['operation_exists']}"
              f"   aggregate: {c['aggregate_status']}")
        if s["verdict"] == "unrepresentable":
            print(f"    SUBJECT     : UNREPRESENTABLE — {s['reason']}")
        else:
            print(f"    SUBJECT     : {len(s['retired'])} retired of {s['examined']} "
                  f"examined"
                  + (f", {len(s['unknown'])} with NO state recorded" if s["unknown"] else ""))
            for x in s["retired"][:5]:
                print(f"                  retired: {x['member']} = {x['value']!r}")
            for u in s["unknown"][:8]:
                print(f"                  no state recorded: {u}")
        print(f"      carrier   : {s['schema']}")
        print(f"    REMOVAL     : {r['count']} member(s) ever deleted or renamed out, "
              "over all history")
        for x in r["removed"][:5]:
            print(f"                  {x['commit']} {x['status']} {x['member']}")
        print(f"    PRECONDITION: {p['citations']} inbound reference(s) from "
              f"{p['citing_files']} tracked file(s) outside the collection")
        print(f"                  of those, {len(p['mandatory_reads'])} are Tier-1 "
              f"mandatory reads and {len(p['doctrine_checks'])} are registered checks")
        for f in p["mandatory_reads"]:
            print(f"                  mandatory read: {f}")
        for f in p["doctrine_checks"]:
            print(f"                  registered check: {f}")
        if p["uncited_members"]:
            print(f"                  {len(p['uncited_members'])} member(s) cited from "
                  "nowhere outside")
        print("                  most cited: " + ", ".join(
            f"{os.path.basename(m)} ({n})" for n, m in p["most_cited"]))
        print()
    print("Legs are reported separately and never summed. NOT A GATE: this exit code is\n"
          "instrument health (a tripped floor is 2), never the repository's compliance —\n"
          "classification belongs to the owning leaf. The citation leg is an UNDER-count;\n"
          "the direction is stated in the docstring and argues against its own conclusion.")
    return EXIT_OK


# ── control (rung R1 throughout: constructed inputs and in-process rebinding) ──────────

def self_test() -> int:
    """Prove each floor can fire, each leg can fire, and no leg fires on a near miss.

    Rung R1 by construction (`0047`): every carrier is a fabricated argument or an
    in-process rebinding, so `negative_control.sh`'s `exit 9` -- *the mutation never
    ran* -- cannot occur, and there is no file mode for
    `NEGATIVE-CONTROL-MODE-FIDELITY.1` to drop.
    """
    rows: list[tuple[str, str, bool]] = []

    def row(name: str, ok: bool, note: str = "") -> None:
        rows.append((name, note, ok))

    all_tracked = tracked()
    reg = json.load(open(os.path.join(ROOT, REGISTRY), encoding="utf-8"))

    # S0 -- THE UNMUTATED TREE FIRST, against TOOLBOX.md §7's saturated-instrument trap.
    # Every row below is worthless if the probe is already failing on the real repository.
    try:
        live = collect(reg, all_tracked)
        row("S0 real repository runs clean", True,
            f"{len(live['collections'])} collection(s) selected")
    except SystemExit as e:
        row("S0 real repository runs clean", False, str(e))
        live = None

    # F1 -- delete the subject (DOCTRINE_ENFORCEMENT.md §9). No unbounded record ⇒ floor.
    # It filtered `unmet` alone until the selector widened, and then FAILED rather than
    # passing on a universe that was no longer empty — the row catching its own staleness,
    # which is the half of a control that has to keep working when the subject moves.
    empty = {"surfaces": [r for r in reg["surfaces"]
                          if ((r.get("limits") or {}).get("file_count") or {})
                          .get("status") not in UNBOUNDED_MEMBER_COUNT]}
    row("F1 no unbounded collection ⇒ floor", floors(lambda: collect(empty, all_tracked)))

    # F2 -- a selected collection with no RETIREMENT entry ⇒ floor, never a silent skip.
    saved = RETIREMENT.pop("docs/knowledge/")
    try:
        row("F2 selected collection absent from RETIREMENT ⇒ floor",
            floors(lambda: collect(reg, all_tracked)))
    finally:
        RETIREMENT["docs/knowledge/"] = saved

    # F3 -- a selector matching nothing ⇒ floor rather than a comfortable zero.
    starved = json.loads(json.dumps(reg))
    for r in starved["surfaces"]:
        sel = (r.get("limits") or {}).get("part_selector")
        if sel and r["path"] in RETIREMENT:
            sel["glob"] = "docs/no-such-directory/*.md"
    row("F3 selector matching no member ⇒ floor",
        floors(lambda: collect(starved, all_tracked)))

    # F4/F5 -- the two DERIVED sets. Either extractor going quiet would make the
    # precondition leg's classification silently empty, which reads exactly like a
    # collection nothing mandatory cites.
    row("F4 no Tier-1 read extracted ⇒ floor",
        floors(lambda: collect(reg, all_tracked), patch=("tier1_reads", set())))
    row("F5 no registered check extracted ⇒ floor",
        floors(lambda: collect(reg, all_tracked), patch=("doctrine_checks", set())))

    # F6 -- the citation scan matching nothing anywhere.
    row("F6 no inbound citation anywhere ⇒ floor",
        floors(lambda: collect(reg, []), ))

    # S1 -- the SUBJECT leg can fire on a front-matter carrier. A constructed member set
    # is not available here (members are real files), so the carrier is the predicate's
    # own live_value, swept: with the live value declared as something no card carries,
    # every card must read as retired. A leg returning a constant cannot pass this.
    saved_live = RETIREMENT["docs/knowledge/"]["live_value"]
    RETIREMENT["docs/knowledge/"]["live_value"] = "no-card-carries-this"
    try:
        swept = collect(reg, all_tracked)
        k = next(c for c in swept["collections"] if c["path"] == "docs/knowledge/")
        s = k["subject"]
        # EVERY member CARRYING a state must flip; the ones carrying none must stay
        # `unknown`. A first cut asserted `retired == examined` and FAILED at 91 of 92 --
        # correctly, because docs/knowledge/README.md has no front matter at all. The row
        # was over-specified, not the leg broken, and the repair is to name the partition
        # rather than to relax the count.
        row("S1 front-matter SUBJECT leg fires when the live value moves",
            len(s["retired"]) > 0
            and len(s["retired"]) + len(s["unknown"]) == s["examined"],
            f"{len(s['retired'])} retired + {len(s['unknown'])} stateless "
            f"= {s['examined']} examined")
    finally:
        RETIREMENT["docs/knowledge/"]["live_value"] = saved_live

    # S2 -- and stays SILENT on the real value. The other half, and the one that matters:
    # a leg that fired on everything would also have passed S1.
    if live:
        k = next(c for c in live["collections"] if c["path"] == "docs/knowledge/")
        row("S2 front-matter SUBJECT leg silent on the live value",
            not k["subject"]["retired"], f"{len(k['subject']['retired'])} retired")

    # S3 -- `unrepresentable` is a DISTINCT verdict, not a dressed-up zero. `-2.24` had to
    # repair a leaf that let two different edits share one label; this is that lesson
    # applied before the fact.
    if live:
        e = next(c for c in live["collections"] if c["path"] == "docs/evidence/")
        row("S3 unrepresentable is not reported as a measured zero",
            e["subject"]["verdict"] == "unrepresentable"
            and "reason" in e["subject"], e["subject"]["verdict"])

    # S4 -- the front-door column leg reports a row with NO Status cell as unknown rather
    # than padding it to the live value. A padded row would invent the fact being measured.
    fabricated = [
        ("| [0001](0001-a.md) | title | 2026-01-01 | accepted | tags |", "accepted"),
        ("| [0002](0002-b.md) | title |", None),
        ("| [0003](0003-c.md) | title | 2026-01-01 | superseded | tags |", "superseded"),
    ]
    header = "| # | Title | Date | Status | Tags |\n| --- | --- | --- | --- | --- |"
    got = parse_rows_from_text(header + "\n" + "\n".join(r for r, _ in fabricated))
    row("S4 a row with no Status cell reads unknown, never 'accepted'",
        got == {"0001-a.md": "accepted", "0002-b.md": None, "0003-c.md": "superseded"},
        str(got))

    # S5 -- the citation leg excludes the collection's own members. A record citing its
    # neighbour is not evidence that anything outside reads the collection.
    if live:
        d = next(c for c in live["collections"] if c["path"] == "docs/decisions/")
        inside = [f for f in d["precondition"]["mandatory_reads"]
                  + d["precondition"]["doctrine_checks"] if f.startswith("docs/decisions/")]
        row("S5 citation leg counts nothing inside the collection", not inside, str(inside))

    # S6 -- the two derived classifications are non-empty on the real tree, so a zero in
    # the report is a fact about the collection rather than a broken extractor.
    if live:
        row("S6 both derived sets non-empty on the real tree",
            live["tier1_reads"] > 0 and live["doctrine_checks"] > 0,
            f"{live['tier1_reads']} tier-1, {live['doctrine_checks']} checks")

    # S7 -- THE ROW TO READ. Two collections, one run, opposite SUBJECT verdicts: docs/tasks/
    # has a genuinely non-empty retirement class (its terminal trees) while docs/decisions/
    # has none. A leg that returned a constant -- the failure mode a probe whose headline is
    # a string of zeros invites -- passes neither half of this. It is also `0060` §(a)'s
    # hand-made ruling re-derived mechanically: a NON-empty subject, still rejected, on the
    # PRECONDITION leg alone.
    if live:
        by = {c["path"]: c for c in live["collections"]}
        t = by.get("docs/tasks/", {}).get("subject", {})
        d = by.get("docs/decisions/", {}).get("subject", {})
        row("S7 SUBJECT discriminates between two collections in one run",
            len(t.get("retired", [])) > 0 and len(d.get("retired", [])) == 0,
            f"docs/tasks/ {len(t.get('retired', []))} retired, "
            f"docs/decisions/ {len(d.get('retired', []))}")

    # S8 -- the universe covers a collection that has already been RULED ON. Without this
    # the probe would shrink as `0068` was executed, and its own falsifier would stop being
    # watched for the collection the record was most about (see unmet_collections).
    #
    # REWRITTEN AT `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b2` AGAINST THE SURVIVING
    # INVARIANT, AND THE REVERSAL IS RECORDED RATHER THAN QUIETLY RE-TUNED. It asserted
    # `seen == {"unmet", "inapplicable"}` over the LIVE population — that some collection is
    # still un-ruled and some is ruled. Executing all three of `0068`'s children made the
    # first half false: every selected collection now reads `inapplicable`, so the row went
    # RED and stayed RED, unobserved, because these controls run in no gate. Found by
    # `scripts/sweep_controls.py` and PROVED PRE-EXISTING by running this file in a `git
    # worktree` at the previous commit, where it fails identically.
    #
    # That is exactly `-2.26`'s class — *a row asserting a DEFECT expires when the defect is
    # repaired* — and `0068`'s own amendment created it while preventing a neighbouring one:
    # the un-ruled state IS the defect, so a row that requires the population to still
    # exhibit it cannot survive the rulings landing. The predicate did not stop mattering, so
    # it is asserted where it cannot expire: over the SELECTOR, on constructed input, which
    # is `-2.26`'s own prescription (assert a GRAMMAR or an IDENTITY, never a proportion).
    #
    # THE FOURTH RECORD IS `CONTROL-SURFACE-HEALTH.3`'s, and it is the half that would have
    # caught the defect at the time: a SINGLETON carrying an unbounded `file_count` must be
    # excluded, because its `unit` is its own `##` sections and a section cannot leave. Without
    # it, `kind` could be dropped from the selector again and every row here would still pass.
    fabricated_reg = {"surfaces": [
        {"path": "x/", "kind": "collection", "lifecycle": "partitioned_canonical",
         "limits": {"file_count": {"status": "unmet"}}},
        {"path": "y/", "kind": "collection", "lifecycle": "maintained_reference",
         "limits": {"file_count": {"status": "inapplicable"}}},
        {"path": "z/", "kind": "collection", "lifecycle": "partitioned_canonical",
         "limits": {"file_count": {"status": "derived", "target": 9}}},
        {"path": "S.md", "kind": "singleton", "lifecycle": "maintained_reference",
         "limits": {"file_count": {"status": "inapplicable", "unit": "top-level sections"}}},
    ]}
    picked = {c["path"]: c["file_count_status"] for c in unmet_collections(fabricated_reg)}
    row("S8 the SELECTOR admits both un-ruled and ruled-on, and excludes a derived count",
        picked == {"x/": "unmet", "y/": "inapplicable"},
        f"selector picked {sorted(picked)} of {len(fabricated_reg['surfaces'])} "
        "constructed records (the singleton and the derived count must both be out)")
    if live:
        # And the live population is REPORTED, never pinned: which statuses it exhibits is a
        # property of how far the rulings have got, and a row that pinned it would go red on
        # the next one either way.
        seen = sorted({c["file_count_status"] for c in live["collections"]})
        row("S8b the live universe is non-empty and its statuses are reported, not pinned",
            bool(live["collections"]) and set(seen) <= set(UNBOUNDED_MEMBER_COUNT),
            f"{len(live['collections'])} collection(s), statuses {seen}")

    width = max(len(n) for n, _, _ in rows)
    failed = 0
    for name, note, ok in rows:
        failed += 0 if ok else 1
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<{width}}  {note}")
    print(f"\n{len(rows)} row(s), {failed} failed")
    return EXIT_OK if failed == 0 else 1


def parse_rows_from_text(text: str) -> dict:
    """index_rows()'s parser over constructed text — the seam S4 exercises."""
    import tempfile
    with tempfile.NamedTemporaryFile("w", suffix=".md", dir=os.path.join(ROOT, ".cache"),
                                     delete=False, encoding="utf-8") as fh:
        fh.write(text)
        tmp = fh.name
    try:
        rel = os.path.relpath(tmp, ROOT)
        return {t: c.get("Status") for t, c in index_rows(rel)}
    finally:
        os.unlink(tmp)


def floors(fn, patch: tuple[str, object] | None = None) -> bool:
    """True iff the call trips a floor (SystemExit), with an optional in-process rebind."""
    saved = None
    if patch:
        name, value = patch
        saved = globals()[name]
        globals()[name] = lambda *a, **k: value
    try:
        fn()
        return False
    except SystemExit:
        return True
    finally:
        if patch:
            globals()[patch[0]] = saved


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true", help="machine-readable output")
    ap.add_argument("--self-test", action="store_true",
                    help="rung-R1 control: every floor and both halves of each leg")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    reg = json.load(open(os.path.join(ROOT, REGISTRY), encoding="utf-8"))
    data = collect(reg, tracked())
    if args.json:
        json.dump(data, sys.stdout, indent=2, sort_keys=True)
        print()
        return EXIT_OK
    return report(data)


if __name__ == "__main__":
    sys.exit(main())
