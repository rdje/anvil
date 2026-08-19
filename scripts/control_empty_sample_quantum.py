#!/usr/bin/env python3
"""Can `--debt`'s empty-sample allowance leg FIRE — and does it stay SILENT on the near miss?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3b` (decision `0097`) added one leg to
`scripts/live_doc_inventory.py --debt`: a `transition_debt` declaring a POSITIVE
`allowance_bytes` on a surface with ZERO growth commits is a breach, because an allowance
measured over an empty sample is not a measurement and a borrowed one manufactures a breach
no growth justifies.

A leg that has only ever been silent is indistinguishable from no leg, so the rows below
are stated as PAIRS. `M1`/`M2` are the ones to read: the SAME constructed record fires at
the class's smallest ordinary quantum and is silent at the landed `0`, which a predicate
narrowed to a constant passes neither half of. `M3` is the near miss that matters — a
positive allowance beside a REAL sample must stay silent, or the leg is keying on the
allowance's size rather than on its denominator. `F1`/`F2` are `DOCTRINE_ENFORCEMENT.md`
§9's *delete the subject* applied to the SAMPLE LOOKUP in both directions: rebound to
always-non-empty the firing row goes quiet, and rebound to always-empty a record with a
real sample fires — so the leg is proved to read `update_profile` rather than a constant.

RUNG R1 THROUGHOUT (`0047`): every carrier is a constructed registry written under
`.cache/scratch/` plus an in-process rebinding, so there is no substitution to mis-apply,
`negative_control.sh`'s `exit 9` cannot occur, and no tracked file is edited — `T1` proves
that with `git status --porcelain` either side.

NOT A GATE. The verdict is the exit code: `0` every row passed · `1` a row failed · `2` the
control itself is broken or a population floor tripped.
"""
from __future__ import annotations

import contextlib
import io
import json
import os
import subprocess
import sys
from collections import defaultdict

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
os.chdir(ROOT)

import live_doc_inventory as L  # noqa: E402

SCRATCH = os.path.join(ROOT, ".cache", "scratch", "control_empty_sample_quantum")
EXIT_OK, EXIT_ROW, EXIT_BROKEN = 0, 1, 2

# The class's smallest ordinary transaction quantum, used as the BORROWED figure `0097`
# refuses. Read from the registry's own siblings rather than typed, so the row cannot pin a
# number history moves — and floored, so a derivation that matches nothing is exit 2.
BORROWED_FROM = "USER_GUIDE.md"


def porcelain() -> str:
    return subprocess.run(["git", "status", "--porcelain"], cwd=ROOT,
                          capture_output=True, text=True).stdout


def load() -> dict:
    with open(os.path.join(ROOT, "docs/live-doc-registry.json"), encoding="utf-8") as fh:
        return json.load(fh)


def write_fixture(doc: dict, name: str) -> str:
    os.makedirs(SCRATCH, exist_ok=True)
    path = os.path.join(SCRATCH, name)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(json.dumps(doc, indent=2, ensure_ascii=False) + "\n")
    return path


def run_debt(registry: str) -> tuple[int, str]:
    """The real mode at its real CALL SITE — which no direct call can exercise."""
    proc = subprocess.run([sys.executable, "scripts/live_doc_inventory.py", "--debt"],
                          cwd=ROOT, capture_output=True, text=True,
                          env=dict(os.environ, LIVE_DOC_REGISTRY=registry))
    return proc.returncode, proc.stdout + proc.stderr


def debt_in_process() -> tuple[int, str]:
    """`debt_report` called directly, so `update_profile` can be rebound around it."""
    all_tracked = L.tracked()
    trackedset = set(all_tracked)
    docs = sorted([p for p in all_tracked if p.endswith(".md")]
                  + sorted(p for p in L.bootstrap_docs()
                           if not p.endswith(".md") and p in trackedset))
    surfaces: dict[str, dict] = {}
    members: dict[str, list[str]] = defaultdict(list)
    for p in docs:
        owner = next((c for c in L.COLLECTIONS if p.startswith(c)), None)
        (members[owner].append(p) if owner
         else surfaces.__setitem__(p, {"kind": "singleton", **L.measure(p)}))
    for c, mem in members.items():
        per = [L.measure(m) for m in mem]
        surfaces[c] = {"kind": "collection", "files": len(mem),
                       "lines": sum(x["lines"] for x in per),
                       "bytes": sum(x["bytes"] for x in per),
                       "max_line_bytes": max(x["max_line_bytes"] for x in per),
                       "largest_member": max(mem, key=lambda m: L.measure(m)["bytes"])}
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        rc = L.debt_report(surfaces, L.nav_edges(docs), None, False)
    return rc, out.getvalue() + err.getvalue()


def per_part_debts(doc: dict) -> list[dict]:
    return [r for r in doc["surfaces"]
            if "transition_debt" in r
            and L.debt_dimension(r["limits"]) == "per_part"
            and "allowance_bytes" in r["transition_debt"]]


def main() -> int:
    before = porcelain()
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, detail: str) -> None:
        rows.append((name, ok, detail))

    live = load()

    # ---- floors. A tripped floor means the numbers below mean nothing.
    debts = per_part_debts(live)
    if not debts:
        print("control-empty-sample: FLOOR: 0 per-part transition_debt records declare "
              "allowance_bytes — the leg under test has no subject and every row below "
              "would pass vacuously", file=sys.stderr)
        return EXIT_BROKEN
    profiles = {r["path"]: L.update_profile(r["path"])["growth_commits"] for r in debts}
    empty = sorted(p for p, n in profiles.items() if n == 0)
    sampled = sorted(p for p, n in profiles.items() if n > 0)
    borrowed = L.update_profile(BORROWED_FROM)["p90"]
    if not borrowed:
        print(f"control-empty-sample: FLOOR: {BORROWED_FROM} derives no p90 to borrow — "
              "the carrier is derived from the tree and the derivation matched nothing",
              file=sys.stderr)
        return EXIT_BROKEN
    row("F3 the leg has a live subject at all",
        bool(debts), f"{len(debts)} per-part debt record(s) declare allowance_bytes")
    if not empty or not sampled:
        print(f"control-empty-sample: FLOOR: the population is one-sided "
              f"(empty={len(empty)}, sampled={len(sampled)}) — a sweep needs both halves",
              file=sys.stderr)
        return EXIT_BROKEN

    # ---- S0/L rows: read the LIVE verdict FIRST (TOOLBOX.md §7's saturated-instrument
    #      trap), and PRINT the population rather than pinning a literal history moves.
    rc, _ = run_debt("docs/live-doc-registry.json")
    if rc != 0:
        print(f"control-empty-sample: FLOOR: --debt is already {rc} on the unmutated tree; "
              "no row below could distinguish its own carrier from that", file=sys.stderr)
        return EXIT_BROKEN
    row("S0 the unmutated tree is silent", True, "--debt exits 0")
    row("L1 zero-sample records exist and declare allowance 0", True,
        f"{len(empty)}: " + ", ".join(f"{p} (allowance "
                                      f"{next(r for r in debts if r['path'] == p)['transition_debt']['allowance_bytes']})"
                                      for p in empty))
    row("L2 sampled records exist and carry a positive allowance", True,
        f"{len(sampled)}: " + ", ".join(f"{p} ({profiles[p]} growth commits)"
                                        for p in sampled))

    carrier = empty[0]
    other = sampled[0]

    def with_allowance(path: str, value: int) -> dict:
        doc = load()
        next(r for r in doc["surfaces"] if r["path"] == path)["transition_debt"][
            "allowance_bytes"] = value
        return doc

    if not all(r["transition_debt"]["allowance_bytes"] == 0
               for r in debts if r["path"] in empty):
        print("control-empty-sample: FLOOR: a zero-sample record already declares a "
              "positive allowance — the tree is in the state this leg forbids",
              file=sys.stderr)
        return EXIT_BROKEN
    row("F4 every zero-sample record declares allowance 0", True,
        "the state `0097` rules, read from the live registry")

    # ---- M rows: the real mode at its real call site, on constructed registries.
    rc, out = run_debt(write_fixture(with_allowance(carrier, borrowed), "m1.json"))
    row("M1 a BORROWED class figure on a zero-sample surface FIRES",
        rc == 1 and carrier in out and "ZERO growth commits" in out,
        f"exit {rc}; allowance {borrowed} borrowed from {BORROWED_FROM} onto {carrier}")

    rc, out = run_debt(write_fixture(with_allowance(carrier, 0), "m2.json"))
    row("M2 the landed 0 on the SAME record is silent", rc == 0, f"exit {rc}")

    rc, out = run_debt(write_fixture(with_allowance(other, borrowed), "m3.json"))
    row("M3 a positive allowance beside a REAL sample stays silent",
        rc == 0, f"exit {rc}; {other} has {profiles[other]} growth commits")

    rc, out = run_debt(write_fixture(with_allowance(carrier, 1), "m4.json"))
    row("M4 an allowance of 1 on a zero-sample surface FIRES",
        rc == 1 and carrier in out,
        f"exit {rc} — the predicate is `> 0`, not a threshold nobody reviewed")

    # ---- F rows: DELETE THE SUBJECT in both directions, in process.
    real_profile = L.update_profile
    fixture = write_fixture(with_allowance(carrier, borrowed), "f1.json")
    real_registry = L.REGISTRY
    try:
        L.REGISTRY = os.path.relpath(fixture, ROOT)
        L.update_profile = lambda path: {**real_profile(path), "growth_commits": 99}
        rc, out = debt_in_process()
        row("F1 sample lookup rebound to ALWAYS non-empty silences M1's carrier",
            rc == 0, f"exit {rc} — the lookup is load-bearing, not incidental")

        L.REGISTRY = os.path.relpath(write_fixture(load(), "f2.json"), ROOT)
        L.update_profile = lambda path: {**real_profile(path), "growth_commits": 0}
        rc, out = debt_in_process()
        row("F2 sample lookup rebound to ALWAYS empty fires on a sampled record",
            rc == 1 and other in out, f"exit {rc}; {other} carries a real sample")
    finally:
        L.update_profile = real_profile
        L.REGISTRY = real_registry

    row("T1 the tracked tree is byte-identical either side",
        porcelain() == before, "git status --porcelain unchanged")

    width = max(len(n) for n, _, _ in rows)
    failed = 0
    for name, ok, detail in rows:
        failed += 0 if ok else 1
        print(f"{'PASS' if ok else 'FAIL'}  {name:<{width}}  {detail}")
    print(f"\n{len(rows)} row(s), {failed} failed")
    return EXIT_OK if not failed else EXIT_ROW


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:  # a broken control must never look like a verdict
        print(f"control-empty-sample: BROKEN: {type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(EXIT_BROKEN)
