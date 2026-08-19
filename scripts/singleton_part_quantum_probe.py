#!/usr/bin/env python3
"""The PER-PART transaction quantum of every `maintained_reference` singleton, beside the FILE figure.

[`0085`](docs/decisions/0085-an-allowance-is-measured-on-the-dimension-its-ceiling-bounds.md) §(a)
made one rule binding: **an allowance is measured on the dimension its ceiling bounds.** A per-part
ceiling bounds ONE `##` SECTION, while `scripts/live_doc_inventory.py --update-profile` walks
`git log --raw` and therefore sizes a **FILE**. For a *collection* those are obviously different
subjects — `docs/evidence/` declared a collection figure against a one-digest ceiling and read
`OVER` at an actual of zero. For a *singleton* the difference is quieter, and this probe is what
makes it visible before a ceiling is frozen from the wrong one.

**THREE LEGS, NEVER SUMMED.**

* **SAMPLE** — how many per-part growth observations exist at all, and whether that count clears
  the estimator's own floor. Below it a p90 **is** a maximum for any data (`0085` §(b)), so the
  figure is marked rather than quietly used. The floor is `live_doc_inventory._percentile_floor`,
  imported and never re-typed.
* **COMPARISON** — the per-part p90 against the file p90, as a RATIO with its direction. This is
  the leg that refutes the comfortable reading: the file figure does **not** uniformly over-state.
* **BOUND** — how many part observations exceed **their own commit's net file delta**. A file
  delta is the SUM of that commit's part deltas, so one part growing while another shrinks makes
  the file figure smaller than the part it contains. Any nonzero count here falsifies
  *"a whole-file delta is an upper bound on any one section's delta"* outright.

**Every derivation is reused, never forked** (`feedback_full_factorization`): the partition is
`live_doc_inventory._flat_sections` + `_section_part` — the same pair `_parts` calls — the mask is
`strip_fences`, the file figure is `update_profile`, and the estimator is `_percentile`. A second
implementation would be free to disagree with the registry about what a part is.

**NOT A GATE**, and the exit code is instrument health: any reading prints at `0`, a tripped floor
is `2`. What to do with the numbers is `-4.3b3c`'s.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
os.chdir(ROOT)

import live_doc_inventory as L  # noqa: E402

EXIT_OK, EXIT_FLOOR = 0, 2
REGISTRY = os.environ.get("LIVE_DOC_REGISTRY", "docs/live-doc-registry.json")


def universe() -> list[str]:
    """Derived from the registry, never listed — a fifteenth singleton is in scope on arrival."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    return sorted(r["path"] for r in reg.get("surfaces", [])
                  if r.get("lifecycle") == "maintained_reference"
                  and r.get("kind") == "singleton")


def _blobs(path: str) -> list[str]:
    """Every revision of one path, oldest first, through ONE `cat-file --batch` stream."""
    revs = subprocess.run(["git", "log", "--format=%H", "--reverse", "--", path],
                          capture_output=True, text=True, cwd=ROOT).stdout.split()
    if not revs:
        return []
    req = "".join(f"{r}:{path}\n" for r in revs)
    proc = subprocess.run(["git", "cat-file", "--batch"], input=req.encode(),
                          capture_output=True, cwd=ROOT)
    out, blobs, i = proc.stdout, [], 0
    while i < len(out):
        nl = out.index(b"\n", i)
        header = out[i:nl].decode()
        if header.endswith("missing"):
            i = nl + 1
            continue
        size = int(header.rsplit(" ", 1)[1])
        blobs.append(out[nl + 1:nl + 1 + size].decode("utf-8", "replace"))
        i = nl + 1 + size + 1
    return blobs


def part_sizes(text: str) -> dict[str, int]:
    masked = L.strip_fences(text)
    return {n: L._section_part(n, b, 2)["bytes"]
            for n, b in L._flat_sections(masked, 2)}


def profile(path: str) -> dict:
    blobs = _blobs(path)
    deltas: list[int] = []
    exceed = 0
    prev: dict[str, int] | None = None
    for text in blobs:
        cur = part_sizes(text)
        if prev is not None:
            file_delta = sum(cur.values()) - sum(prev.values())
            for name, size in cur.items():
                d = size - prev.get(name, 0)
                if d > 0:
                    deltas.append(d)
                    if file_delta > 0 and d > file_delta:
                        exceed += 1
        prev = cur
    deltas.sort()
    floor = L._percentile_floor(0.9)
    file_p90 = L.update_profile(path)["p90"]
    return {"path": path, "revisions": len(blobs), "observations": len(deltas),
            "part_p90": L._percentile(deltas, 0.9) if deltas else 0,
            "part_max": deltas[-1] if deltas else 0,
            "degenerate": 0 < len(deltas) < floor, "floor": floor,
            "file_p90": file_p90, "exceeding_own_commit": exceed,
            "ratio": (L._percentile(deltas, 0.9) / file_p90) if (deltas and file_p90) else None}


def report(rows: list[dict], as_json: bool) -> int:
    if as_json:
        json.dump({"surfaces": rows}, sys.stdout, indent=2, sort_keys=True)
        print()
        return EXIT_OK
    print(f"{'SURFACE':45s}{'revs':>6}{'obs':>6}{'part p90':>10}{'part max':>10}"
          f"{'file p90':>10}{'ratio':>8}  note")
    for r in rows:
        note = []
        if r["degenerate"]:
            note.append(f"p90=MAX by construction (n<{r['floor']})")
        if r["observations"] == 0:
            note.append("no per-part sample at all")
        ratio = f"{r['ratio']:.2f}x" if r["ratio"] else "—"
        print(f"{r['path']:45s}{r['revisions']:6d}{r['observations']:6d}{r['part_p90']:10d}"
              f"{r['part_max']:10d}{r['file_p90']:10d}{ratio:>8}  {'; '.join(note)}")
    obs = sum(r["observations"] for r in rows)
    exceed = sum(r["exceeding_own_commit"] for r in rows)
    sized = [r for r in rows if r["ratio"]]
    under = [r for r in sized if r["ratio"] > 1.0]
    over = [r for r in sized if r["ratio"] < 1.0]
    print(f"\nSAMPLE: {len(rows)} singleton(s), {obs} per-part growth observation(s); "
          f"{sum(1 for r in rows if r['degenerate'])} below the estimator floor of "
          f"{L._percentile_floor(0.9)}, {sum(1 for r in rows if not r['observations'])} with none")
    print(f"COMPARISON: the file figure OVER-states on {len(over)} of {len(sized)} and "
          f"UNDER-states on {len(under)} — so its direction is NOT a property of the class, "
          "and a per-part ceiling frozen from it is wrong in both directions")
    for r in under:
        print(f"    UNDER-states: {r['path']} part p90 {r['part_p90']} vs file p90 "
              f"{r['file_p90']} ({r['ratio']:.2f}x) — a ceiling frozen from the file figure "
              "would be TIGHTER than this surface's own ordinary update")
    print(f"BOUND: {exceed} of {obs} observation(s) exceed their OWN COMMIT's net file delta "
          f"({exceed / obs * 100:.1f} %) — a whole-file delta is therefore NOT an upper bound "
          "on any one section's delta")
    return EXIT_OK


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(n, ok, d):
        rows.append((n, ok, d))

    live = universe()
    row("S0 the universe derives from the registry and is non-empty",
        bool(live), f"{len(live)} maintained_reference singleton(s)")
    if not live:
        print("singleton-part-quantum: FLOOR: the selector matched no surface", file=sys.stderr)
        return EXIT_FLOOR
    probes = [profile(p) for p in live]
    sized = [r for r in probes if r["ratio"]]
    row("S1 at least one surface has a per-part sample",
        bool(sized), f"{len(sized)} of {len(probes)} sized")
    row("S2 the direction leg reaches BOTH verdicts on the live population",
        any(r["ratio"] > 1.0 for r in sized) and any(r["ratio"] < 1.0 for r in sized),
        f"{sum(1 for r in sized if r['ratio'] < 1)} over-stating, "
        f"{sum(1 for r in sized if r['ratio'] > 1)} under-stating — a leg returning a "
        "constant passes neither half")
    row("S3 the BOUND counterexample class is NON-empty",
        sum(r["exceeding_own_commit"] for r in probes) > 0,
        f"{sum(r['exceeding_own_commit'] for r in probes)} observation(s) exceed their own "
        "commit's file delta")
    # DELETE THE SUBJECT: a partitioner that returns nothing must collapse every sample.
    real = globals()["part_sizes"]
    try:
        globals()["part_sizes"] = lambda text: {}
        blind = profile(live[0])
        row("S4 delete the subject — a blind partitioner reports NO observations",
            blind["observations"] == 0,
            "the partition is load-bearing, not incidental")
    finally:
        globals()["part_sizes"] = real
    row("S5 the estimator floor is IMPORTED, not typed",
        probes[0]["floor"] == L._percentile_floor(0.9),
        f"floor {probes[0]['floor']} re-derived by search in live_doc_inventory")
    width = max(len(n) for n, _, _ in rows)
    failed = sum(0 if ok else 1 for _, ok, _ in rows)
    for n, ok, d in rows:
        print(f"{'PASS' if ok else 'FAIL'}  {n:<{width}}  {d}")
    print(f"\n{len(rows)} row(s), {failed} failed")
    return EXIT_OK if not failed else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true", dest="self_test")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    paths = universe()
    if not paths:
        print("singleton-part-quantum: FLOOR: the registry selector "
              "(maintained_reference AND singleton) matched no surface — the derivation is "
              "broken, not the repository", file=sys.stderr)
        return EXIT_FLOOR
    rows = [profile(p) for p in paths]
    if not any(r["observations"] for r in rows):
        print("singleton-part-quantum: FLOOR: not one surface yielded a per-part observation "
              "— the partitioner or the revision walk is broken", file=sys.stderr)
        return EXIT_FLOOR
    return report(rows, args.json)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:  # a broken probe must never read as a finding
        print(f"singleton-part-quantum: BROKEN: {type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(EXIT_FLOOR)
