#!/usr/bin/env python3
"""Can the PAGED-index verdict tell a lookup page from a distributed member — and does the
narrowing matter?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b1`. `live_doc_inventory._paged_index_shape` reports
whether a collection's complete index PAGES, and decision
[`0079`](../docs/decisions/0079-a-fixed-depth-target-does-not-bind-a-recursive-index.md) keys the
whole `fixed_index_depth_target` eligibility on that verdict: a paged record must declare the
target `inapplicable`, a flat one may not carry the two governance fields, and `--authority`
drift-checks the bit in **both** directions.

`-2.6b` measured that the flag could not tell two shapes apart — an index that names every member
in its ROOT and pages only a LOOKUP set, and one whose pages carry the MEMBERS — because both
have pages. `0079`'s argument is about the second: the per-file bound and a fixed depth target
cannot both hold *when bounding the shards moves a member*. Reading `paged` there would let a
surface of the first shape declare a target it plainly reaches `inapplicable`, which is `0079`'s
own forbidden move. `-2.6b1` narrowed the eligibility to `distributes_members`.

THIS CONTROL IS RUNG R1 THROUGHOUT (`0047`): every case is a CONSTRUCTED fixture under
`.cache/scratch/`, and the one mutation is an IN-PROCESS rebind of the eligibility expression.
There is no substitution to mis-apply, so `negative_control.sh`'s *the mutation never landed*
(exit 9) cannot occur.

ROWS `M1`/`M2` ARE THE ONES TO READ. Every other row would pass for a predicate that had been
narrowed to a constant `False`; `M1` rebinds the eligibility to the OLD expression and requires
case A's verdict to FLIP. A repair nobody can flip is a repair nobody can trust.

Exit codes are discriminated the way `TOOLBOX.md` §6 requires: `0` every row passed, `1` a row
failed, `2` the control itself is broken.

Deterministic: no clock, no randomness, no network. Paths are repository-root-relative.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import live_doc_inventory as L  # noqa: E402  (path set above; reused, never forked)

FIXTURE = ".cache/scratch/control_paged_index_shape"
GENERATOR = "scripts/gen_task_index.py"
BANNER = ("<!-- GENERATED FILE — DO NOT EDIT.\n"
          f"     Regenerate: {GENERATOR} -->")


def build() -> dict:
    """Three constructed indexes over one member set, in the generator's own render shapes."""
    base = os.path.join(ROOT, FIXTURE)
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(os.path.join(base, "members"))
    os.makedirs(os.path.join(base, "pages"))

    def w(rel: str, text: str) -> str:
        p = os.path.join(base, rel)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(text)
        return os.path.relpath(p, ROOT)

    members = [w("members/M1.md", "# M1\n"), w("members/M2.md", "# M2\n")]
    # CASE A — every member named in the ROOT, plus a generated page carrying only a lookup set.
    # This is the shape `0080` rules `docs/TASK_TREE_INDEX.md` into.
    a = w("A.md",
          f"# A\n\n{BANNER}\n\n| M | L |\n| --- | --- |\n"
          "| `M1` | [live](members/M1.md) |\n| `M2` | [live](members/M2.md) |\n\n"
          "- **k** → [k](pages/k.md) · 2 node ids\n")
    w("pages/k.md", f"# k\n\n{BANNER}\n\n- ID: `M1`\n- ID: `M2`\n")
    # CASE B — the members themselves live on the pages. This is `docs/knowledge/`'s shape.
    b = w("B.md", f"# B\n\n{BANNER}\n\n- **k** → [k](pages/b.md) · 2 members\n")
    w("pages/b.md", f"# b\n\n{BANNER}\n\n- [M1](../members/M1.md)\n- [M2](../members/M2.md)\n")
    # CASE C — a FLAT index: every member named, no page at all.
    c = w("C.md",
          f"# C\n\n{BANNER}\n\n- [M1](members/M1.md)\n- [M2](members/M2.md)\n")
    paths = members + [a, b, c,
                       os.path.relpath(os.path.join(base, "pages/k.md"), ROOT),
                       os.path.relpath(os.path.join(base, "pages/b.md"), ROOT)]
    return {"path": os.path.relpath(os.path.join(base, "members"), ROOT) + "/",
            "A": a, "B": b, "C": c, "tracked": sorted(paths)}


def shape_of(fx: dict, door: str):
    return L.index_shape(fx["path"], door, door, "generated_index", GENERATOR)


def eligibility(shape: dict, bit: str = "distributes_members"):
    """`fixed_index_depth_target` as `navigation_state()` computes it, with the deciding bit
    passed in — which is what lets `M1` replay the pre-repair expression without a file edit."""
    return "inapplicable" if shape[bit] else L.INDEX_DEPTH_TARGET


def main() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    before = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                            capture_output=True, text=True, check=True).stdout

    real_tracked = L.tracked
    try:
        fx = build()
        L.tracked = lambda: fx["tracked"]

        sa = shape_of(fx, fx["A"])
        sb = shape_of(fx, fx["B"])
        sc = shape_of(fx, fx["C"])

        row("A1", sa["paged"] and not sa["distributes_members"]
            and eligibility(sa) == L.INDEX_DEPTH_TARGET,
            "case A (members in the ROOT + a lookup page): paged, NOT distributing ⇒ the fixed "
            "target APPLIES")
        row("A2", sb["paged"] and sb["distributes_members"]
            and eligibility(sb) == "inapplicable",
            "case B (members ON the pages): paged AND distributing ⇒ the fixed target is "
            "inapplicable")
        row("A3", not sc["paged"] and not sc["distributes_members"]
            and eligibility(sc) == L.INDEX_DEPTH_TARGET,
            "case C (a FLAT index): neither bit set ⇒ the flat model is untouched")
        row("A4", eligibility(sa) != eligibility(sb),
            "A and B get OPPOSITE verdicts in ONE run — a leg returning a constant passes "
            "neither half")
        row("A5", sa["entries"] == sb["entries"] == 2,
            "both paged cases count MEMBERS, not pages or lines (the render-independent unit)")

        # M1 / M2 — THE ANTI-VACUITY PAIR. Replay the PRE-REPAIR expression, which read `paged`,
        # and require case A's verdict to flip. Every row above passes for a predicate narrowed
        # to a constant `False`; only this one does not.
        row("M1", eligibility(sa, "paged") == "inapplicable",
            "rebound to the OLD bit, case A reads `inapplicable` — the narrowing is "
            "LOAD-BEARING, not inert")
        row("M2", eligibility(sb, "paged") == eligibility(sb),
            "and case B is unchanged by the rebind — the repair moved exactly one verdict")

        L.tracked = real_tracked

        # L1 / L2 — THE LIVE TREE, structurally rather than by count. `A*` prove the fixture
        # discriminates; without these they say nothing about this repository.
        import json
        with open(os.path.join(ROOT, L.REGISTRY), encoding="utf-8") as fh:
            reg = json.load(fh)
        live: dict[str, dict] = {}
        for rec in reg.get("surfaces", []):
            if rec["lifecycle"] != L.MAINTAINED_REFERENCE:
                continue
            lim = rec.get("limits") or {}
            comp = ((lim.get("front_door") or {}).get("completeness")) or {}
            if not comp:
                continue
            try:
                live[rec["path"]] = L.index_shape(
                    rec["path"], (lim.get("front_door") or {}).get("path"),
                    comp.get("index"), comp.get("kind"), comp.get("generator"))
            except SystemExit:
                continue
        if not live:
            print("control_paged_index_shape: BROKEN: no maintained_reference collection with a "
                  "front-door completeness block resolved — the live leg has no subject",
                  file=sys.stderr)
            return 2
        distributing = sorted(p for p, s in live.items() if s["distributes_members"])
        row("L1", all(live[p]["paged"] for p in distributing),
            f"every live collection that DISTRIBUTES also pages ({', '.join(distributing) or 'none'})"
            " — the narrower bit implies the wider one")
        row("L2", any(not s["distributes_members"] for s in live.values()),
            f"and at least one live collection does NOT distribute, so the two bits are not the "
            f"same set on this tree ({len(live)} collection(s) measured)")

        auth = subprocess.run([sys.executable, "scripts/live_doc_inventory.py", "--authority"],
                              cwd=ROOT, capture_output=True, text=True)
        row("L3", auth.returncode == 0,
            "`--authority` exits 0 on the live tree after the narrowing (the repair is inert "
            "where it must be)")
    finally:
        L.tracked = real_tracked
        shutil.rmtree(os.path.join(ROOT, FIXTURE), ignore_errors=True)

    after = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                           capture_output=True, text=True, check=True).stdout
    row("T1", before == after,
        "the working tree is byte-identical either side of this control (the fixture is "
        "gitignored scratch and is removed)")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"control_paged_index_shape: {len(rows) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
