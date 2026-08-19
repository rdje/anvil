#!/usr/bin/env python3
"""The PER-PART transaction quantum of every `maintained_reference` singleton, beside the FILE figure.

[`0085`](docs/decisions/0085-an-allowance-is-measured-on-the-dimension-its-ceiling-bounds.md) §(a)
made one rule binding: **an allowance is measured on the dimension its ceiling bounds.** A per-part
ceiling bounds ONE `##` SECTION, while `scripts/live_doc_inventory.py --update-profile` walks
`git log --raw` and therefore sizes a **FILE**. For a *collection* those are obviously different
subjects — `docs/evidence/` declared a collection figure against a one-digest ceiling and read
`OVER` at an actual of zero. For a *singleton* the difference is quieter, and this probe is what
makes it visible before a ceiling is frozen from the wrong one.

**FOUR LEGS, NEVER SUMMED.** The fourth arrived at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c1`, and it is the one the other three
rest on: a p90 is an allowance only for the ceiling that bounds *the unit it was measured
at*.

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
* **UNIT** — which partition each surface was read at, and whether that came from its own declared
  selector or from the ruling. Reported per surface rather than stated once, because it is not the
  same unit everywhere and a reader cannot tell from the number.

**THE UNIT IS RESOLVED PER SURFACE, NEVER ASSUMED** (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c1`).
`0085` §(a) says the allowance is measured on the dimension *its own ceiling* bounds, and this probe
originally partitioned **every** surface at a hardcoded flat level 2. That measures *a* per-part
dimension, not *this surface's*: twelve of the fourteen singletons are ruled `level_2` so the
hardcode is invisible on them, and `TOOLBOX.md` is ruled `re_depth` by
[`0093`](docs/decisions/0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md) §(d)
— its ceiling will bound a **nested level-3** part. Two sources, in this order:

* **`declared`** — the surface's own `limits.part_selector` in the registry, because that is
  literally the unit the ceiling bounds once a record exists;
* **`ruled`** — otherwise the verdict `part_depth_probe.rule()` derives from the tree, which is
  `0093`'s own producer rather than a second copy of its ruling.

A surface ruled `inapplicable` declares no `##` at all and is **excluded** rather than silently read
at level 2. Where both sources exist and DISAGREE the declared one is used and the divergence is
reported — a record whose selector has drifted from the ruling is a finding, not a broken probe.

**Every derivation is reused, never forked** (`feedback_full_factorization`): the partition is
`live_doc_inventory._flat_sections` / `nested_sections` + `_section_part` — the same set `_parts`
dispatches through — the mask is `strip_fences`, the file figure is `update_profile`, the estimator
is `_percentile`, and the ruling is `part_depth_probe.rule`. A second implementation of any of them
would be free to disagree with the registry about what a part is.

**NOT A GATE**, and the exit code is instrument health: any reading prints at `0`, a tripped floor
is `2`. What to do with the numbers is `-4.3b3c2`'s.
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
import part_depth_probe as D  # noqa: E402  (0093's own producer — the ruling is derived, not copied)

EXIT_OK, EXIT_FLOOR = 0, 2
REGISTRY = os.environ.get("LIVE_DOC_REGISTRY", "docs/live-doc-registry.json")

# 0093's three verdicts, mapped to the selector `live_doc_inventory._parts` dispatches on.
# `inapplicable` maps to NOTHING on purpose: a surface with no `##` has no part, and reading it
# at level 2 anyway would report a real 0 for a subject that does not exist.
RULED_SELECTOR = {
    "level_2": {"heading_level": 2},
    "re_depth": {"heading_level": 3, "nested": True},
    "inapplicable": None,
}
# The unit a surface is read at when nothing rules or declares one. Named rather than inlined
# because the swept `--self-test` row below needs exactly this to sweep BACK to.
DEFAULT_SELECTOR = {"heading_level": 2}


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


def declared_selector(path: str) -> dict | None:
    """The surface's own registry `part_selector`, or None — read, never guessed."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg.get("surfaces", []):
        if rec.get("path") != path:
            continue
        sel = (rec.get("limits") or {}).get("part_selector")
        if isinstance(sel, dict) and sel.get("kind") == "sections":
            return sel
    return None


def ruled_verdicts(paths: list[str]) -> dict[str, str]:
    """`0093`'s verdict per surface, re-derived by the probe that ruled it.

    Called ONCE for the whole population because `part_depth_probe.addressing` needs the tracked
    markdown corpus, which is the expensive half.
    """
    texts = D.corpus()
    return {p: D.rule(D.anatomy(p), D.addressing(p, texts), D.mass_under_h3(p))[0] for p in paths}


def unit_label(sel: dict | None) -> str:
    """`L2` / `L3n` / `—` — the compact name of one unit, used by every caller."""
    if not sel:
        return "—"
    return f"L{sel['heading_level']}" + ("n" if sel.get("nested") else "")


def _normalise(sel: dict | None) -> dict | None:
    """The two keys that decide a partition, and nothing else a record may carry."""
    if not sel:
        return None
    out = {"heading_level": sel["heading_level"]}
    if sel.get("nested"):
        out["nested"] = True
    return out


def unit(path: str, verdict: str, ruled_map: dict | None = None) -> tuple[dict | None, str, str | None]:
    """(selector, source, divergence) for one surface — the whole resolution, in one place.

    `ruled_map` is a swept PARAMETER rather than a constant, so `--self-test` can prove the ruling
    load-bearing at rung R1 (`0047`) with no file edited and no substitution to mis-apply.

    `divergence` is non-None only when a DECLARED selector and the RULED verdict disagree. The
    declared one WINS, because it is the unit the ceiling actually bounds; the disagreement is
    surfaced rather than swallowed, since a drifted record is a finding about the repository and
    not a fault in this instrument.
    """
    table = RULED_SELECTOR if ruled_map is None else ruled_map
    if verdict not in table:
        raise SystemExit(f"singleton-part-quantum: FLOOR: {path} is ruled {verdict!r}, which this "
                         "probe maps to no unit — part_depth_probe.rule() gained a verdict and "
                         "the mapping was not extended, so every reading below would be a guess")
    ruled = _normalise(table[verdict])
    dec = _normalise(declared_selector(path))
    if dec is None:
        return ruled, "ruled", None
    if dec != ruled:
        return dec, "declared", (f"declares {unit_label(dec)} while the ruling says "
                                 f"{unit_label(ruled)} ({verdict})")
    return dec, "declared", None


def part_sizes(text: str, sel: dict | None) -> dict[str, int]:
    """One revision's parts, at the unit this surface is measured at.

    Dispatches exactly as `live_doc_inventory._parts` does — flat scan, or `nested_sections` when
    the selector declares `nested` — so a historical revision is partitioned by the same code the
    registry reads today, and a `None` selector (no part to bound) yields nothing.
    """
    if not sel:
        return {}
    masked = L.strip_fences(text)
    if sel.get("nested"):
        return {n: L._section_part(n, b, lvl)["bytes"]
                for n, b, lvl in L.nested_sections(masked, sel["heading_level"])}
    lvl = sel["heading_level"]
    return {n: L._section_part(n, b, lvl)["bytes"] for n, b in L._flat_sections(masked, lvl)}


def profile(path: str, sel: dict | None = DEFAULT_SELECTOR) -> dict:
    blobs = _blobs(path)
    deltas: list[int] = []
    exceed = 0
    prev: dict[str, int] | None = None
    for text in blobs:
        cur = part_sizes(text, sel)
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
            "unit": unit_label(sel),
            "part_p90": L._percentile(deltas, 0.9) if deltas else 0,
            "part_max": deltas[-1] if deltas else 0,
            "degenerate": 0 < len(deltas) < floor, "floor": floor,
            "file_p90": file_p90, "exceeding_own_commit": exceed,
            "ratio": (L._percentile(deltas, 0.9) / file_p90) if (deltas and file_p90) else None}


def walk(paths: list[str], ruled_map: dict | None = None) -> list[dict]:
    """Every surface profiled AT ITS OWN UNIT — one corpus read, one resolution, one walk."""
    verdicts = ruled_verdicts(paths)
    out = []
    for p in paths:
        sel, source, divergence = unit(p, verdicts[p], ruled_map)
        row = profile(p, sel)
        row.update(verdict=verdicts[p], source=source, divergence=divergence)
        out.append(row)
    return out


def report(rows: list[dict], as_json: bool) -> int:
    if as_json:
        json.dump({"surfaces": rows}, sys.stdout, indent=2, sort_keys=True)
        print()
        return EXIT_OK
    print(f"{'SURFACE':45s}{'unit':>5}{'src':>10}{'revs':>6}{'obs':>6}{'part p90':>10}"
          f"{'part max':>10}{'file p90':>10}{'ratio':>8}  note")
    for r in rows:
        note = []
        if r["divergence"]:
            note.append(f"DECLARED/RULED DIVERGENCE — {r['divergence']}")
        if r["verdict"] == "inapplicable":
            note.append("ruled `inapplicable` — no `##` section, so no part to measure")
        if r["degenerate"]:
            note.append(f"p90=MAX by construction (n<{r['floor']})")
        if r["observations"] == 0 and r["verdict"] != "inapplicable":
            note.append("no per-part sample at all")
        ratio = f"{r['ratio']:.2f}x" if r["ratio"] else "—"
        print(f"{r['path']:45s}{r['unit']:>5}{r['source']:>10}{r['revisions']:6d}"
              f"{r['observations']:6d}{r['part_p90']:10d}{r['part_max']:10d}"
              f"{r['file_p90']:10d}{ratio:>8}  {'; '.join(note)}")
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
    # THE FOURTH LEG, AND IT IS THE ONE THIS PROBE WAS REPAIRED FOR. A figure is only an
    # allowance for the ceiling that bounds the unit it was measured at (`0085` §(a)), so the
    # unit is reported per surface rather than assumed to be the same one everywhere.
    nondefault = [r for r in rows
                  if r["unit"] not in (unit_label(DEFAULT_SELECTOR), unit_label(None))]
    nopart = [r for r in rows if r["unit"] == unit_label(None)]
    declared = sum(1 for r in rows if r["source"] == "declared")
    diverged = [r for r in rows if r["divergence"]]
    print(f"UNIT: {declared} of {len(rows)} surface(s) read at a DECLARED selector, "
          f"{len(rows) - declared} at the verdict part_depth_probe.rule() derives; "
          f"{len(nondefault)} sit at a unit other than the flat "
          f"{unit_label(DEFAULT_SELECTOR)} this probe used to hardcode"
          + (" — " + ", ".join(f"{r['path']} at {r['unit']}" for r in nondefault)
             if nondefault else "")
          + (f"; {len(nopart)} have NO unit at all ("
             + ", ".join(r["path"] for r in nopart) + ")" if nopart else ""))
    if diverged:
        for r in diverged:
            print(f"    DIVERGENCE: {r['path']} {r['divergence']} — the DECLARED unit is used, "
                  "because it is the one its ceiling bounds; the drift is a finding about the "
                  "record, not about this probe")
    else:
        print("    no surface's declared selector diverges from its ruling — the class is EMPTY "
              "today and the leg is proved at rung R1 by --self-test rather than by this run")
    return EXIT_OK


def _floors(fn, *a, **k) -> bool:
    """True when `fn` aborts by name rather than returning a reading — the floor's own test."""
    try:
        fn(*a, **k)
    except SystemExit:
        return True
    except Exception:
        return False
    return False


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
    probes = walk(live)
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
        globals()["part_sizes"] = lambda text, sel: {}
        blind = profile(live[0])
        row("S4 delete the subject — a blind partitioner reports NO observations",
            blind["observations"] == 0,
            "the partition is load-bearing, not incidental")
    finally:
        globals()["part_sizes"] = real
    row("S5 the estimator floor is IMPORTED, not typed",
        probes[0]["floor"] == L._percentile_floor(0.9),
        f"floor {probes[0]['floor']} re-derived by search in live_doc_inventory")

    # ---- THE UNIT. Four rows, because a resolution nobody can falsify is a hardcode with
    # extra steps. S6 asserts the class this repair exists for is NON-EMPTY (`0068`: an
    # operation with no subject is not a bound); S7 sweeps the ruling BACK to the flat default
    # at rung R1 and requires the number to MOVE; S8 constructs the declared/ruled divergence
    # the live population does not have; S9 holds `inapplicable` out of the measurement.
    nondefault = [r for r in probes
                  if r["unit"] not in (unit_label(DEFAULT_SELECTOR), unit_label(None))]
    row("S6 the non-default-unit class is NON-empty — the repair has a live subject",
        bool(nondefault),
        ", ".join(f"{r['path']} at {r['unit']}" for r in nondefault) or
        "EMPTY — every surface reads at the flat default, so nothing here is falsifiable")
    # S7 READS THE EFFECTIVE UNIT DIRECTLY RATHER THAN SWEEPING `unit()`'s RULING TABLE, and the
    # reason is a defect this row caught on itself at `-4.3b3c2`: the moment TOOLBOX.md's selector
    # was DECLARED in the registry, `unit()`'s precedence made the ruling irrelevant for that
    # surface, so sweeping the ruling stopped changing anything and the row read `3376 vs 3376`.
    # A proxy for the property is not the property. What must be load-bearing is the UNIT, so the
    # comparison is between the surface's own unit and the flat default this probe used to hardcode.
    # S7b keeps the ruling itself falsifiable, on a surface where the ruling is what decides.
    moved = []
    for r in nondefault:
        swept = profile(r["path"], DEFAULT_SELECTOR)
        moved.append((r["path"], r["part_p90"], r["observations"],
                      swept["part_p90"], swept["observations"]))
    row("S7 read a non-default unit at the flat default instead — the number MOVES",
        bool(moved) and all(a != c or b != d for _p, a, b, c, d in moved),
        "; ".join(f"{p}: {a} B over {b} obs at its own unit vs {c} B over {d} obs at "
                  f"{unit_label(DEFAULT_SELECTOR)}" for p, a, b, c, d in moved)
        or "no subject to sweep")
    # The RULING is what decides the unit wherever no selector is declared, so sweep it THERE.
    undeclared = [r for r in probes if r["source"] == "ruled" and r["verdict"] != "inapplicable"]
    down = {v: ({"heading_level": 3, "nested": True} if v != "inapplicable" else None)
            for v in RULED_SELECTOR}
    swept_units = [(r["path"], r["unit"], unit_label(unit(r["path"], r["verdict"], down)[0]))
                   for r in undeclared]
    row("S7b sweep the RULING where nothing is declared — the unit follows it",
        bool(swept_units) and any(a != b for _p, a, b in swept_units),
        "; ".join(f"{p}: {a}→{b}" for p, a, b in swept_units[:3])
        + (f" (+{len(swept_units) - 3} more)" if len(swept_units) > 3 else "")
        or "no undeclared surface to sweep")
    dec = [p for p in live if declared_selector(p)]
    contra = {v: ({"heading_level": 3, "nested": True} if v == "level_2"
                  else {"heading_level": 2}) for v in RULED_SELECTOR if v != "inapplicable"}
    contra["inapplicable"] = None
    if dec:
        sel, source, divergence = unit(dec[0], "level_2", contra)
        row("S8 a DECLARED selector contradicting the ruling is used AND reported",
            source == "declared" and bool(divergence)
            and sel == _normalise(declared_selector(dec[0])),
            f"constructed at rung R1 by sweeping the ruling table, no file edited — "
            f"{dec[0]} {divergence}")
    else:
        row("S8 a DECLARED selector contradicting the ruling is used AND reported", False,
            "no surface declares a part_selector — the row cannot run")
    inapp = [r for r in probes if r["verdict"] == "inapplicable"]
    row("S9 an `inapplicable` verdict measures NOTHING rather than 0 at level 2",
        bool(inapp) and all(r["unit"] == "—" and r["observations"] == 0 for r in inapp),
        ", ".join(r["path"] for r in inapp) or "no `inapplicable` surface in the population")
    row("S10 an unmapped verdict FLOORS rather than falling back to a default",
        _floors(unit, live[0], "a-verdict-part-depth-probe-does-not-emit"),
        "a widened ruling cannot silently reach this probe as the flat default")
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
    rows = walk(paths)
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
