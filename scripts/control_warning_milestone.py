#!/usr/bin/env python3
"""Do all three consumers of the `warning` milestone compute the SAME number — and does the
repair that made them matter?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.59`. `live_doc_inventory.py` derived the warning
milestone in **three** places: `declared_limits_report` (the assertion `--axis-liveness` runs),
the aggregate leg of `--partitions`, and `state_report`'s `--assume-quantum` hypothetical. Two
took `ceil(quantum / the ARITHMETIC density)`; the third took `round(quantum / the DECLARED
density)`, which `--partitions` deliberately accepts within `0.05` of the arithmetic. They
disagreed on **3 of 13** aggregate records, and the number the hypothetical prints is the one an
author DECLARES — so a divergence there does not mislead a reader, it lands a registry that fails
`--axis-liveness` by name. It landed one: `-3.52`'s acceptance published **223** where the
assertion says **222**.

`-3.59` factored all three onto `live_doc_inventory.warning_milestone`. This control asks whether
that factoring is real.

RUNG R1 THROUGHOUT (`0047`): every case reads the LIVE registry and the one mutation is an
IN-PROCESS rebind of the function under test. No file is written, so `negative_control.sh`'s
*the mutation never landed* (exit 9) cannot occur here at all.

`M1` IS THE ROW TO READ. Every other row would pass for a codebase where all three sites had been
narrowed to one constant; `M1` rebinds `warning_milestone` to the PRE-REPAIR expression and
requires the agreement to FLIP on exactly the records that disagreed. A repair nobody can flip is
a repair nobody can trust. Its measured set is HISTORICAL and its membership is joined against the
live class, because a record can LEAVE `fixed_aggregate` — `task-tree-index` did, at `-5.67`
(decision `0123`), and a hardcoded count would have gone RED for a correct reason while a re-typed
one would have shrunk this row's subject in silence.

Exit codes are discriminated the way `TOOLBOX.md` §6 requires: `0` every row passed, `1` a row
failed, `2` the control itself is broken.

Deterministic: no clock, no randomness, no network. Paths are repository-root-relative.
"""

from __future__ import annotations

import json
import math
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import live_doc_inventory as inv  # noqa: E402  (path set above, deliberately)

ROOT = inv.ROOT
REGISTRY = os.path.join(ROOT, "docs", "live-doc-registry.json")
INVENTORY = os.path.join(ROOT, "scripts", "live_doc_inventory.py")

OK, FAILED, BROKEN = 0, 1, 2
# The quantum sweep. Chosen to straddle every rounding boundary a real quantum can sit on
# rather than to match any live value: 1..4096 covers the whole declared range (246 B for a
# harness pointer to 4,002 B for the coverage baseline) with room either side.
SWEEP = range(1, 4097)


def aggregate_targets() -> list[tuple[str, dict, int]]:
    """`(surface_id, health_target, quantum)` for every record that mints a warning milestone."""
    reg = json.load(open(REGISTRY, encoding="utf-8"))
    out = []
    for rec in reg.get("surfaces", []):
        lim = rec.get("limits") or {}
        if lim.get("kind") != "fixed_aggregate":
            continue
        tgt = lim.get("health_target") or {}
        q = (lim.get("transaction_quantum") or {}).get("bytes")
        if isinstance(q, int) and tgt.get("lines") and tgt.get("bytes"):
            out.append((rec["surface_id"], tgt, q))
    return out


# The three records `-3.59` MEASURED the pre-repair expression disagreeing on. A dated
# observation about a population, never a prediction about it (0114): membership is joined
# against the live class in `M1` rather than assumed, because a record may LEAVE
# `fixed_aggregate` -- `task-tree-index` did, at `-5.67`.
MEASURED_AT_3_59 = frozenset({"task-tree-index", "session-bootstrap", "archive-front-door"})


def pre_repair(target: dict, quantum: int, declared_density: float) -> dict:
    """The expression `--assume-quantum` used before `-3.59`, reproduced exactly."""
    return {"lines": target["lines"] - round(quantum / declared_density),
            "bytes": target["bytes"] - quantum}


def main() -> int:
    rows: list[tuple[str, bool, str]] = []

    recs = aggregate_targets()
    if len(recs) < 2:
        print(f"control-warning-milestone: BROKEN: read {len(recs)} aggregate record(s) from "
              "docs/live-doc-registry.json — the subject was never loaded, so nothing below "
              "would have been tested", file=sys.stderr)
        return BROKEN

    # ---- I1 THE DERIVATION, EXECUTED. `ceil` is not a preference: it IS the last line whose
    #      implied size still fits under the byte warning, and that is an identity rather than
    #      a measurement. Swept over every live target and 4,096 quanta.
    bad = []
    for sid, tgt, _ in recs:
        d = tgt["bytes"] / tgt["lines"]
        for q in SWEEP:
            ceil_form = tgt["lines"] - math.ceil(q / d)
            floor_form = math.floor((tgt["bytes"] - q) / d)
            if ceil_form != floor_form:
                bad.append((sid, q, ceil_form, floor_form))
                break
    rows.append(("I1  target.lines - ceil(q/d) IS floor((target.bytes - q)/d)",
                 not bad,
                 f"{len(recs)} target(s) x {len(SWEEP)} quanta"
                 + ("" if not bad else f"; first miss {bad[0]}")))

    # ---- A1 THE FUNCTION AGREES WITH EVERY LANDED DECLARATION.
    reg = json.load(open(REGISTRY, encoding="utf-8"))
    drift = []
    for rec in reg.get("surfaces", []):
        lim = rec.get("limits") or {}
        if lim.get("kind") != "fixed_aggregate":
            continue
        tgt, q = lim["health_target"], lim["transaction_quantum"]["bytes"]
        want = inv.warning_milestone(tgt, q)
        got = lim["milestones"]["warning"]
        if {k: got.get(k) for k in ("lines", "bytes")} != want:
            drift.append((rec["surface_id"], got, want))
    rows.append(("A1  every declared warning == warning_milestone()", not drift,
                 f"{len(recs)} record(s)" + ("" if not drift else f"; {drift[:2]}")))

    # ---- A2 THE HYPOTHETICAL AGREES WITH THE FUNCTION, read out of the real subprocess so
    #      the wired path is exercised rather than the import.
    mismatch = []
    for sid, tgt, q in recs:
        proc = subprocess.run([sys.executable, INVENTORY, "--state", sid,
                               "--assume-quantum", str(q), "--json"],
                              cwd=ROOT, capture_output=True, text=True)
        if proc.returncode != 0:
            mismatch.append((sid, f"exit {proc.returncode}"))
            continue
        hyp = (json.loads(proc.stdout).get("hypothetical") or {}).get("warning")
        want = inv.warning_milestone(tgt, q)
        if hyp != want:
            mismatch.append((sid, hyp, want))
    rows.append(("A2  --assume-quantum prints warning_milestone()", not mismatch,
                 f"{len(recs)} record(s)" + ("" if not mismatch else f"; {mismatch[:2]}")))

    # ---- M1 THE ROW THAT MATTERS. Rebind to the PRE-REPAIR expression and require the
    #      agreement to FLIP on exactly the records that used to disagree.
    #
    #      THE MEASURED SET IS HISTORICAL; ITS MEMBERSHIP IS DERIVED (`-5.67`). A control row
    #      written against a SHAPE expires when the shape moves -- 0069's amendment, arriving
    #      here on its own subject. `-5.67` reclassified `task-tree-index` out of
    #      `fixed_aggregate` (decision 0123), so the loop below can no longer reach it: a bare
    #      `len(flipped) == 3` then goes RED for a correct reason, and re-typing it as `== 2`
    #      shrinks this row's subject in SILENCE, which is the failure the row exists to
    #      prevent. What is asserted instead is the invariant that survives a departure --
    #      `-3.59`'s three-record set partitions EXACTLY into (a) members still in the class,
    #      every one of which must still disagree, and (b) members that left the class, whose
    #      absence is read from the registry rather than from this file. A member that stays in
    #      the class and stops disagreeing still fails, which is the regression M1 is for.
    reg2 = json.load(open(REGISTRY, encoding="utf-8"))
    in_class = {rec["surface_id"] for rec in reg2.get("surfaces", [])
                if (rec.get("limits") or {}).get("kind") == "fixed_aggregate"}
    flipped = []
    for rec in reg2.get("surfaces", []):
        lim = rec.get("limits") or {}
        if lim.get("kind") != "fixed_aggregate":
            continue
        tgt, q = lim["health_target"], lim["transaction_quantum"]["bytes"]
        dens = lim.get("implied_density_bytes_per_line")
        if not dens:
            continue
        if pre_repair(tgt, q, dens) != inv.warning_milestone(tgt, q):
            flipped.append(rec["surface_id"])
    still_in = MEASURED_AT_3_59 & in_class
    departed = MEASURED_AT_3_59 - in_class
    m1_ok = set(flipped) == still_in and len(still_in) + len(departed) == len(MEASURED_AT_3_59)
    rows.append(("M1  the PRE-REPAIR expression still disagrees on 3", m1_ok,
                 f"{len(flipped)} of {len(still_in)} still in class"
                 + (f"; {len(departed)} departed: {', '.join(sorted(departed))}"
                    if departed else "")
                 + f"; disagreeing: {', '.join(sorted(flipped)) or 'none'}"))

    # ---- M2 A PREDICATE NARROWED TO A CONSTANT MUST NOT PASS `A1`.
    keep = inv.warning_milestone
    try:
        inv.warning_milestone = lambda target, quantum: {"lines": 0, "bytes": 0}
        constant_drift = []
        for rec in reg.get("surfaces", []):
            lim = rec.get("limits") or {}
            if lim.get("kind") != "fixed_aggregate":
                continue
            tgt, q = lim["health_target"], lim["transaction_quantum"]["bytes"]
            got = lim["milestones"]["warning"]
            if {k: got.get(k) for k in ("lines", "bytes")} != inv.warning_milestone(tgt, q):
                constant_drift.append(rec["surface_id"])
    finally:
        inv.warning_milestone = keep
    rows.append(("M2  a constant predicate FAILS A1 on every record",
                 len(constant_drift) == len(recs),
                 f"{len(constant_drift)} of {len(recs)} record(s) disagree"))

    print("control-warning-milestone: rung R1, live registry, in-process rebind")
    failed = 0
    for name, ok, why in rows:
        if not ok:
            failed += 1
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<52} {why}")
    print(f"control-warning-milestone: {len(rows)} row(s), {failed} failed")
    return OK if not failed else FAILED


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:  # noqa: BLE001 — a crash is BROKEN, never a finding
        print(f"control-warning-milestone: BROKEN: {type(exc).__name__}: {exc}",
              file=sys.stderr)
        sys.exit(BROKEN)
