#!/usr/bin/env python3
"""Can the NESTED part selector's three specified properties actually fire — and does the
specified selector get a different verdict from the flat one it replaced?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b1`. Decision
[`0093`](../docs/decisions/0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md)
§(d) specifies a `nested: true` selector — level 3 *within* level 2 — and states three
properties for it. `-4.3b1` moved that selector out of `scripts/part_depth_probe.py` and into
`live_doc_inventory.nested_sections`, which is where `--partitions`, `--debt`, `per_part_state`
and `check_live_doc_containment.measure_parts` all reach a part. Three properties asserted and
nothing that can make them fail is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass.

WHAT EACH CLASS OF ROW IS FOR, because a control that only shows green proves nothing:

* `S0`/`P1`/`P2` — the LIVE subject clears the properties FIRST, and its two halves are both
  non-empty. `TOOLBOX.md` §7's saturated-instrument trap: a proof already failing before the
  mutation reports whatever you do to it.
* `D1`/`D2` — the SEPARATING rows, and the ones to read. They run the same predicates against
  the FLAT level-3 partition — the selector `0093` §(d) refused — and require the OPPOSITE
  verdict, with **no mutation at all**. A predicate returning a constant passes neither.
* `F1`–`F3` — the predicates are re-run with `nested_sections` REBOUND IN PROCESS, so each
  property is shown firing on a selector that breaks exactly it. `F3` is the isolation row: the
  mutation changes only the LEVEL a childless section is costed at, so property 3 fires while
  1 and 2 stay silent.
* `C1`/`C2`/`E1` — the one-sided coverage property with its own non-vacuity leg, and the two
  landed `sections` records proved untouched by the dispatch.

RUNG R1 THROUGHOUT (`0047`): every mutation is an in-process rebind or a constructed string.
No tracked file is edited, so `negative_control.sh`'s *the mutation never landed* (exit 9)
cannot occur, and `-4.45`'s complaint — a floor whose subject is a hardcoded literal — does not
apply either, because the subject is a function this file rebinds by name.

Exit codes are discriminated as `TOOLBOX.md` §6 requires: `0` every row passed, `1` a row
failed, `2` the control itself is broken or a floor tripped.

Deterministic: no clock, no randomness, no network. Paths are repository-root-relative.
"""

from __future__ import annotations

import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import live_doc_inventory as L  # noqa: E402  (path set above; reused, never forked)
import part_depth_probe as P  # noqa: E402  (its population() derives the class from the registry)

CHILD_LEVEL = 3


def masked(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        return L.strip_fences(fh.read())


def flat_parts(path: str, level: int) -> list[dict]:
    return L._parts({"kind": "sections", "file": path, "heading_level": level})


def nested_parts(path: str) -> list[dict]:
    return L._parts({"kind": "sections", "file": path, "heading_level": CHILD_LEVEL,
                     "nested": True})


# --------------------------------------------------------------------------------------
# THE THREE PROPERTIES, one predicate each, written against the SELECTOR'S OWN OUTPUT.
# They take the section list rather than a path so `D1`/`D2` can hand them the refused flat
# partition without a mutation, and so `F1`-`F3` can hand them a rebound one.
#
# A CHILD HEADING LINE IS NOT DROPPED, IT IS CONVERTED INTO A NAME, and the first draft of
# this file got that wrong and said so by failing: `nested_sections` emits `body[i+1:end]`,
# so the `### ` line leaves the body and reappears as the part's name, which `_section_part`
# charges at `len(name) + level + 2` -- exactly the heading line's own bytes plus its newline.
# So "no byte is dropped" is a RECONSTRUCTION claim, not a concatenation one, and the walk
# below rebuilds each parent's body from its parts by re-inserting that heading.
# --------------------------------------------------------------------------------------
def walk(text: str, sections: list[tuple[str, list[str], int]]) -> tuple[bool, bool]:
    """One walk, TWO independent verdicts: `(closes_exactly, content_matches)`.

    `closes_exactly` is property 2 -- consuming the emitted parts in order closes each parent
    section exactly, never overshooting into the next one and never running out. It is what a
    FLAT scan at the child level cannot promise, because there a parent heading is not a
    boundary at all.

    `content_matches` is property 1 -- the rebuilt lines are the parent's body, byte for byte.
    """
    hashes = "#" * CHILD_LEVEL
    it = iter(sections)
    closes = content = True
    for _name, body in L._flat_sections(text, CHILD_LEVEL - 1):
        rebuilt: list[str] = []
        first = True
        while first or len(rebuilt) < len(body):
            first = False
            nxt = next(it, None)
            if nxt is None:
                return False, False
            nm, part_body, lvl = nxt
            if lvl == CHILD_LEVEL:
                rebuilt.append(f"{hashes} {nm.split(' / ', 1)[-1]}")
            rebuilt.extend(part_body)
        if len(rebuilt) > len(body):
            closes = False
        if rebuilt[:len(body)] != body:
            content = False
    if next(it, None) is not None:
        closes = False
    return closes, content


def bodies_preserved(text: str, sections: list[tuple[str, list[str], int]]) -> bool:
    """(1) NO BYTE IS DROPPED."""
    return walk(text, sections)[1]


def no_part_spans_parent(text: str, sections: list[tuple[str, list[str], int]]) -> bool:
    """(2) NO PART SPANS A PARENT BOUNDARY."""
    return walk(text, sections)[0]


def degenerates(path: str) -> bool:
    """(3) IT DEGENERATES TO THE PARENT PARTITION where there is nothing to descend into --
    byte for byte, on all three axes and on the name, not merely in count."""
    return nested_parts(path) == flat_parts(path, CHILD_LEVEL - 1)


def has_child(path: str) -> bool:
    return any(L.HEADING_LEVEL_RE[CHILD_LEVEL].match(ln) for ln in masked(path).split("\n"))


def coverage(path: str, parts: list[dict]) -> float:
    total = L.measure(path)["bytes"]
    return 100.0 * sum(p["bytes"] for p in parts) / total if total else 0.0


# --------------------------------------------------------------------------------------
# THE MUTATIONS — in-process rebinds of the one function under test.
# --------------------------------------------------------------------------------------
def flat_as_sections(text: str, level: int) -> list[tuple[str, list[str], int]]:
    """The selector `0093` §(d) REFUSED: a flat scan for `###`, in the nested return shape."""
    return [(name, body, level) for name, body in L._flat_sections(text, level)]


def renamed_parents(text: str, level: int) -> list[tuple[str, list[str], int]]:
    """The real selector with ONE difference: every part emitted AT THE PARENT LEVEL carries a
    suffix on its name. Bodies and levels are untouched, and `walk` reads only those, so this
    mutation can fire property 3 and NOTHING else -- which is what makes `F3` an isolation row
    rather than a fourth copy of `F1`."""
    return [(n + " (mutated)" if lv == level - 1 else n, b, lv)
            for n, b, lv in REAL_NESTED(text, level)]


REAL_NESTED = L.nested_sections


def main() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    before = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                            capture_output=True, text=True, check=True).stdout

    try:
        population = [p for _sid, p in P.population()]
    except SystemExit:
        print("control_nested_parts: BROKEN: the registry-derived population raised — the "
              "selector is broken, not the repository", file=sys.stderr)
        return 2
    subjects = [p for p in population if L._flat_sections(masked(p), CHILD_LEVEL - 1)]
    with_child = [p for p in subjects if has_child(p)]
    without_child = [p for p in subjects if not has_child(p)]
    if not subjects or not with_child or not without_child:
        print(f"control_nested_parts: FLOOR: the live population splits "
              f"{len(with_child)} with a `###` / {len(without_child)} without over "
              f"{len(subjects)} subject(s) — every separating row needs both halves non-empty, "
              "so this is a broken derivation rather than a repository state", file=sys.stderr)
        return 2

    try:
        # ---- S0/P1/P2 — the LIVE subject clears everything FIRST.
        row("S0", all(bodies_preserved(masked(p), L.nested_sections(masked(p), CHILD_LEVEL))
                      and no_part_spans_parent(masked(p),
                                               L.nested_sections(masked(p), CHILD_LEVEL))
                      for p in subjects),
            f"the LIVE population satisfies properties 1 and 2 on all {len(subjects)} subject(s) "
            "BEFORE any mutation (the saturated-instrument trap)")
        row("P1", all(degenerates(p) for p in without_child),
            f"property 3 holds byte for byte on the {len(without_child)} surface(s) with no "
            "`###` — one selector serves both admissible depths")
        row("P2", all(len(nested_parts(p)) > len(flat_parts(p, CHILD_LEVEL - 1))
                      for p in with_child),
            f"and it really DESCENDS on the other {len(with_child)}: strictly more parts than "
            "the parent partition, so P1 is not passing because nothing ever nests")

        # ---- D1/D2 — THE SEPARATING ROWS. No mutation: the refused selector, same predicates.
        refused_fails_1 = [p for p in with_child
                           if not bodies_preserved(masked(p),
                                                   flat_as_sections(masked(p), CHILD_LEVEL))]
        refused_fails_2 = [p for p in with_child
                           if not no_part_spans_parent(masked(p),
                                                       flat_as_sections(masked(p), CHILD_LEVEL))]
        row("D1", len(refused_fails_1) == len(with_child),
            f"property 1 FAILS on the flat level-3 partition for all {len(with_child)} surface(s) "
            "that have a `###` — it drops everything before the first one")
        row("D2", len(refused_fails_2) == len(with_child),
            f"property 2 FAILS there too, on all {len(with_child)} — a flat part runs ACROSS a "
            "`##` boundary, which is the whole reason a re-depth needed a new selector")

        # ---- F1/F2/F3 — the predicates read the FUNCTION, not a constant.
        L.nested_sections = flat_as_sections
        fired_1 = any(not bodies_preserved(masked(p), L.nested_sections(masked(p), CHILD_LEVEL))
                      for p in with_child)
        fired_2 = any(not no_part_spans_parent(masked(p),
                                               L.nested_sections(masked(p), CHILD_LEVEL))
                      for p in with_child)
        fired_3 = any(not degenerates(p) for p in without_child)
        L.nested_sections = REAL_NESTED
        row("F1", fired_1,
            "rebinding `nested_sections` to the flat scan makes property 1 FIRE — the predicate "
            "reads the function under test")
        row("F2", fired_2, "…and property 2 FIRE, for the same reason")
        row("F3a", fired_3,
            "…and property 3 FIRE through `_parts`' own dispatch, which is the path the registry "
            "takes rather than the one this file calls directly")

        L.nested_sections = renamed_parents
        iso_3 = any(not degenerates(p) for p in without_child)
        iso_1 = all(bodies_preserved(masked(p), L.nested_sections(masked(p), CHILD_LEVEL))
                    for p in subjects)
        iso_2 = all(no_part_spans_parent(masked(p), L.nested_sections(masked(p), CHILD_LEVEL))
                    for p in subjects)
        L.nested_sections = REAL_NESTED
        row("F3", iso_3 and iso_1 and iso_2,
            "the ISOLATION row: renaming every parent-level part fires property 3 while 1 and 2 "
            "stay SILENT — the three predicates are not one predicate wearing three names")

        # ---- C1/C2/E1 — the one-sided coverage property, and the flat path untouched.
        fell = [p for p in subjects
                if coverage(p, nested_parts(p)) < coverage(p, flat_parts(p, CHILD_LEVEL - 1))]
        rose = [p for p in subjects
                if coverage(p, nested_parts(p)) > coverage(p, flat_parts(p, CHILD_LEVEL - 1))]
        row("C1", not fell and rose,
            f"costed coverage never FALLS below the parent partition's (0 of {len(subjects)}) and "
            f"RISES on {len(rose)} — the property is one-sided, and the non-vacuity leg is that "
            "it is not merely equal everywhere")
        landed = [("ROADMAP.md", 2), ("DEVELOPMENT_NOTES.md", 2)]
        row("C2", all(L._parts({"kind": "sections", "file": f, "heading_level": lv})
                      == [L._section_part(n, b, lv)
                          for n, b in L._flat_sections(masked(f), lv)]
                      for f, lv in landed),
            "the two LANDED `sections` records — `ROADMAP.md`, `DEVELOPMENT_NOTES.md` — declare no "
            "`nested` key and take the flat path, byte for byte")
        probe = with_child[0]
        row("E1", (nested_parts(probe) != flat_parts(probe, CHILD_LEVEL)
                   and L._parts({"kind": "sections", "file": probe, "heading_level": CHILD_LEVEL,
                                 "nested": False}) == flat_parts(probe, CHILD_LEVEL)),
            f"`_parts` dispatches on the key rather than on the level: `nested: false` on "
            f"{probe} is the flat scan, `nested: true` is not")
    finally:
        L.nested_sections = REAL_NESTED

    after = subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                           capture_output=True, text=True, check=True).stdout
    row("T1", before == after,
        "the working tree is byte-identical either side of this control (every mutation is an "
        "in-process rebind — rung R1)")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"control_nested_parts: {len(rows) - failed} passed, {failed} failed "
          f"({len(with_child)} surface(s) with a `###`, {len(without_child)} without)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
