#!/usr/bin/env python3
"""Can the DEBT-DIMENSION departure guard still fire after it was widened — and does the
ordering half it gained have a subject?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b2`, decision
[`0095`](../docs/decisions/0095-a-second-debt-dimension-is-not-declarable-so-navigation-lands-first.md).
`live_doc_inventory.debt_dimension` returns `per_part` the moment a record carries a numeric
`per_part.health_target.bytes`, and `--debt` treats a departure from `DEBT_DIMENSION[kind]` as a
checked event. `.16b2` allowed exactly one shape to depart — a `maintained_reference`
**collection** — because the class's singletons had no parts. Decision `0093` ended that, so
`-4.3b2` widened the eligibility to the CLASS and replaced the kind test with an ORDERING one: a
record may not mint a per-part target while its navigation dimension is still past a target,
because a record holds ONE `transition_debt` with ONE dimension's key set and declaring the
second would retire the first.

A widening is where a check quietly becomes decorative, so the rows are built around that:

* `A1`–`A6` — the predicate's six reachable verdicts, one row each. `A3` is the WIDENING
  (a singleton with a per-part target and healthy navigation is now SILENT) and `A4`/`A5` are
  the ordering half firing on the two navigation labels that exist. `A6` is the scope row: a
  record with a navigation breach and NO per-part target stays silent, because the assertion is
  about a DEPARTURE, not about navigation health.
* `M1`/`M2` — the ANTI-VACUITY PAIR, and the rows to read. `M1` replays the PRE-widening kind
  test against `A3`'s record and requires the verdict to FLIP; every other row passes for a
  predicate narrowed to a constant `None`. `M2` requires `A2`'s landed collection shape to be
  UNCHANGED by that rebind, so the widening is shown to have moved exactly one verdict.
* `L1`–`L4` — the LIVE registry. `L1` is silent-today, `L2` runs the real `navigation_state`
  producer rather than a constructed verdict (`-2.28`'s lesson: a control that builds its own
  input is blind to a defect in the code that would have produced it), `L3` proves the ordering
  half HAS a subject on this tree, and `L4` measures the pairing the class half actually binds.

WRITING IT CORRECTED THE LEAF'S OWN CLAIM. `A1` first constructed a `fixed_aggregate` record and
failed, because `_per_part_block` reads `per_part` for `partitioned` and `authority_governed`
only and `partitioned` already defaults to `per_part` — so **`authority_governed` is the only
kind that can depart at all**, and *"the widened class test still binds 23 of 42 records"* was
false. What it binds is one shape, a FOREIGN lifecycle wearing `authority_governed`, which
`--classify`, `--authority`, `--partitions` and `--operations` were all measured silent on.

RUNG R1 THROUGHOUT (`0047`): the navigation verdict is a PARAMETER of `departure_breach`, and
every record is a constructed dict. No file is edited, so `exit 9` cannot occur; no live number
is pinned as a literal, so `-4.45`'s complaint does not apply either — `L3` and `L4` PRINT what
they measure and assert only that it is non-empty.

Exit codes are discriminated as `TOOLBOX.md` §6 requires: `0` every row passed, `1` a row failed,
`2` the control itself is broken or a floor tripped.

Deterministic: no clock, no randomness, no network. Paths are repository-root-relative.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import live_doc_inventory as L  # noqa: E402  (path set above; reused, never forked)

PER_PART = {"status": "derived", "health_target": {"lines": 26, "bytes": 2048,
                                                   "max_line_bytes": 384}}


def record(lifecycle: str, kind: str, limits_kind: str, per_part: bool) -> dict:
    lim: dict = {"kind": limits_kind}
    if per_part:
        lim["per_part"] = dict(PER_PART)
        lim["part_selector"] = {"kind": "sections", "file": "README.md", "heading_level": 2}
    return {"path": f"<{lifecycle}/{kind}/{limits_kind}/{'pp' if per_part else 'no-pp'}>",
            "lifecycle": lifecycle, "kind": kind, "limits": lim,
            "transition_debt": {"remediation_owner": "SOME-TREE.1"}}


def pre_widening(path: str, rec: dict, nav_label: str, nav_past: dict) -> str | None:
    """`.16b2`'s predicate, replayed verbatim: eligibility keyed on the KIND."""
    lim = rec["limits"]
    if L.debt_dimension(lim) == L.DEBT_DIMENSION[lim["kind"]]:
        return None
    if not (rec.get("lifecycle") == L.MAINTAINED_REFERENCE and rec.get("kind") == "collection"):
        return "pre-widening: only a maintained_reference COLLECTION may depart"
    return None


def live_hops() -> tuple[dict, dict]:
    all_tracked = L.tracked()
    trackedset = set(all_tracked)
    docs = [p for p in all_tracked if p.endswith(".md")]
    docs = sorted(docs + sorted(p for p in L.bootstrap_docs()
                                if not p.endswith(".md") and p in trackedset))
    surfaces: dict[str, dict] = {}
    coll: dict[str, list[str]] = defaultdict(list)
    for p in docs:
        owner = next((c for c in L.COLLECTIONS if p.startswith(c)), None)
        if owner:
            coll[owner].append(p)
        else:
            surfaces[p] = {"kind": "singleton", **L.measure(p)}
    for c, members in coll.items():
        per = [L.measure(m) for m in members]
        surfaces[c] = {"kind": "collection", "files": len(members),
                       "lines": sum(x["lines"] for x in per),
                       "bytes": sum(x["bytes"] for x in per),
                       "max_line_bytes": max(x["max_line_bytes"] for x in per),
                       "largest_member": max(members, key=lambda m: L.measure(m)["bytes"])}
    return surfaces, L.reach_hops(surfaces, L.nav_edges(docs))


def main() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    before = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                            capture_output=True, text=True, check=True).stdout

    MR, PAST = L.MAINTAINED_REFERENCE, {"index_depth": "over-target"}
    # THE ONLY KIND THAT CAN DEPART IS `authority_governed`, and the first draft of this row
    # got that wrong and said so by failing: `_per_part_block` reads `per_part` for
    # `partitioned` and `authority_governed` only, and `partitioned`'s default IS `per_part`.
    # So a `fixed_aggregate` record cannot depart at all and the class test is unreachable
    # through it. The reachable shape is a FOREIGN lifecycle wearing this class's limit kind.
    foreign = record("bounded_snapshot", "singleton", "authority_governed", per_part=True)
    collection = record(MR, "collection", "authority_governed", per_part=True)
    singleton = record(MR, "singleton", "authority_governed", per_part=True)
    no_departure = record(MR, "singleton", "authority_governed", per_part=False)

    b = L.departure_breach
    row("A1", "only a maintained_reference record" in (b(foreign["path"], foreign, "ok", {}) or ""),
        "a record of ANOTHER lifecycle declaring a per-part target still BREACHES on the class "
        "test — the widening did not delete the check")
    row("A2", b(collection["path"], collection, "ok", {}) is None,
        "the landed shape — a maintained_reference COLLECTION with healthy navigation — stays "
        "SILENT, byte for byte the verdict `.16b2` gave it")
    row("A3", b(singleton["path"], singleton, "ok", {}) is None,
        "THE WIDENING: a maintained_reference SINGLETON with healthy navigation is now silent, "
        "which is what `0093` licenses and what `.16b2` refused")
    row("A4", "NAVIGATION dimension" in (b(singleton["path"], singleton, "debt", PAST) or ""),
        "…and FIRES the ordering half when that singleton's navigation reads `debt`")
    row("A5", "NAVIGATION dimension" in (
        b(singleton["path"], singleton, "UNREACHED", {"entry_hops": "unreachable"}) or ""),
        "…and on `UNREACHED` too — both navigation labels a record can carry, not just the one "
        "that prompted the rule")
    row("A6", b(no_departure["path"], no_departure, "UNREACHED",
                {"entry_hops": "unreachable"}) is None,
        "a record with a navigation breach and NO per-part target stays SILENT — the assertion "
        "is about a DEPARTURE, never about navigation health on its own")

    row("M1", pre_widening(singleton["path"], singleton, "ok", {}) is not None,
        "rebound to `.16b2`'s KIND test, `A3`'s record BREACHES — the widening is load-bearing, "
        "not inert")
    row("M2", pre_widening(collection["path"], collection, "ok", {})
        == b(collection["path"], collection, "ok", {}),
        "…and `A2`'s collection is unchanged by that rebind, so the widening moved exactly one "
        "verdict")

    try:
        surfaces, hops = live_hops()
        with open(os.path.join(ROOT, L.REGISTRY), encoding="utf-8") as fh:
            reg = json.load(fh)
    except (OSError, SystemExit, json.JSONDecodeError) as exc:
        print(f"control_debt_dimension_departure: BROKEN: the live registry or navigation graph "
              f"did not resolve ({exc})", file=sys.stderr)
        return 2
    limited = [r for r in reg.get("surfaces", []) if (r.get("limits") or {}).get("kind")]
    if not limited:
        print("control_debt_dimension_departure: FLOOR: 0 limited records — the registry read is "
              "broken, not the repository", file=sys.stderr)
        return 2
    mr = [r for r in limited if r.get("lifecycle") == MR]
    if not mr:
        print("control_debt_dimension_departure: FLOOR: 0 maintained_reference records — the "
              "live legs have no subject", file=sys.stderr)
        return 2

    live_breaches = []
    nav_labels: dict[str, str] = {}
    for r in limited:
        lim = r["limits"]
        if r.get("lifecycle") == MR:
            nav_labels[r["path"]], _m, past = L.navigation_state(r["path"], r, hops)
        else:
            past = {}
        msg = L.departure_breach(r["path"], r, nav_labels.get(r["path"], "ok"), past)
        if msg:
            live_breaches.append(r["path"])
    row("L1", not live_breaches,
        f"the LIVE registry carries 0 departure breaches over {len(limited)} limited record(s) — "
        "silent today, which is the state the widening had to preserve")
    row("L2", len(nav_labels) == len(mr) and all(v in ("ok", "debt", "UNREACHED")
                                                 for v in nav_labels.values()),
        f"`navigation_state` — the PRODUCER the rows above pass as a parameter — reaches a real "
        f"verdict for all {len(mr)} maintained_reference record(s), so the pair is not testing "
        "only itself")

    subject = []
    for r in mr:
        if r.get("kind") != "singleton" or nav_labels.get(r["path"]) == "ok":
            continue
        try:
            if L._parts({"kind": "sections", "file": r["path"], "heading_level": 2}):
                subject.append(r["path"])
        except OSError:
            continue
    row("L3", bool(subject),
        f"the ordering half HAS a subject on this tree: {len(subject)} singleton(s) whose "
        f"navigation is not `ok` and whose level-2 partition is non-empty — {', '.join(subject)}")
    # L4 — WHAT THE CLASS TEST ACTUALLY BINDS, corrected after `A1` failed. It is NOT "every
    # record of another lifecycle": those carry kinds that cannot depart at all. It binds one
    # shape — a foreign lifecycle wearing `authority_governed` — and measured at `-4.3b2` by
    # constructing exactly that in a worktree, `--classify`, `--authority`, `--partitions` and
    # `--operations` ALL exit 0 on it. This guard is its only observer, which is `-4.51`'s
    # subject: an incidental observer is not an owner.
    ag = [r["path"] for r in limited if r["limits"].get("kind") == "authority_governed"]
    mispaired = [r["path"] for r in limited
                 if r["limits"].get("kind") == "authority_governed"
                 and r.get("lifecycle") != MR]
    row("L4", bool(ag) and not mispaired,
        f"the class test is silent for the RIGHT reason: all {len(ag)} live `authority_governed` "
        f"record(s) — the only kind that can depart — are maintained_reference, so the pairing "
        "holds today and nothing else asserts it (`-4.51`)")

    after = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                           capture_output=True, text=True, check=True).stdout
    row("T1", before == after,
        "the working tree is byte-identical either side of this control (every case is a "
        "constructed dict and a swept parameter — rung R1)")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"control_debt_dimension_departure: {len(rows) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
