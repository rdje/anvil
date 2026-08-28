#!/usr/bin/env python3
"""Which `docs/live-doc-registry.json` derivation SENTENCES disagree with the DECLARATION beside them?

`WORK-UNIT-ID-DOMAIN-GAP.3`. `DOCTRINE_ENFORCEMENT.md` §9's named blind spot, arriving inside
the registry: `live_doc_inventory.py`'s modes **re-derive** each declared number and never read
the prose that derives it, so a re-measurement moves the declaration and leaves the sentence
beside it stating the old arithmetic — indefinitely, silently, under a fully green driver. That
happened at `.1a`, which took `KNOWLEDGE_MAP.md`'s answer-key p90 from 14 to 13.

THIS IS NOT A GATE, AND THAT REFUSAL IS THE LEAF'S SECOND PRODUCT rather than an omission.
Four predicates were tried, each sharper than the last, and their precision against the four
hand-verified instances was **6.5 % → 11 % → 27 % → 50 %**. The decisive measurement is the one
taken AFTER the repair: on a registry whose four disagreements are fixed, the best predicate
still fires **6** times and **0** of the 6 is real. A check that fires six times on a correct
tree is one that gets deleted, taking its coverage with it — `0075` refused a proximity
predicate on a weaker version of exactly this measurement, and `0033` (c) records why a
syntactic detector for a semantic relation has only two failure modes. Decision `0111`.

SO THE EXIT CODE IS INSTRUMENT HEALTH, NEVER A VERDICT:

    0  the census ran; the CANDIDATE LIST is the output, and every row needs reading
    2  BROKEN — a floor tripped, so the numbers mean nothing

WHY THE FIRES ARE NOT DEFECTS, which is what a reader has to know to use this at all. Every
known false fire is a sentence-structure artifact and each is worth recognising by shape:

  * an INTERMEDIATE PRODUCT — `bytes = 26 x 65 = 1,690 to the nearest KiB = 2,048`, where the
    declaration is the rounded 2,048 and the extractor can reach the raw 1,690;
  * an ADDITIVE JOURNAL — `docs/tasks/`'s per-part derivation records four dated
    re-measurements, so its FIRST arithmetic is superseded and its LAST is live (`0056`);
  * a HISTORICAL MENTION — a repaired field that says what it *used to* claim;
  * a MIXED SENTENCE — `Target = 300 + 13 + 2 = 315 lines / 12,288 + 4,992 = 17,280 B`, one
    sentence carrying two dimensions.

THE POPULATION IS DERIVED, never listed: every key ending `derivation` that sits in an object
also declaring a `health_target` / `target` / `ceiling` / `multiplicand`. A `ceiling_derivation`
is compared against the `ceiling` and a plain `derivation` against the target — getting that
wrong was itself one of the four predicate versions, and it accounted for 9 of 15 fires.

FLOORED at exit 2 on an empty population: a census that examines nothing prints the same
comfortable silence as a census that found nothing, which is the failure this repository has
met before ("an empty comparison reports identical").

Owned by WORK-UNIT-ID-DOMAIN-GAP.3.
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REGISTRY = ROOT / "docs" / "live-doc-registry.json"

DIMS = {"lines": r"\blines\b", "bytes": r"\bbytes\b", "max_line_bytes": r"max content line"}
POPULATION_FLOOR = 20


def _num(tok: str) -> int:
    return int(tok.replace(",", ""))


def census(registry: dict) -> tuple[int, list[tuple[str, str, int, int]]]:
    """Return (population, candidates). A candidate is (path, dimension, stated, declared)."""
    population = 0
    out: list[tuple[str, str, int, int]] = []

    def check(obj: dict, path: list[str]) -> None:
        nonlocal population
        for key, value in obj.items():
            if not (isinstance(value, str) and key.endswith("derivation")):
                continue
            target = obj.get("ceiling") if key.startswith("ceiling") else (
                obj.get("health_target") or obj.get("target"))
            multiplicand = obj.get("multiplicand")
            if not isinstance(target, dict):
                target = {}
            if not target and multiplicand is None:
                continue
            population += 1
            for dim, dim_re in DIMS.items():
                if dim not in target:
                    continue
                # The LAST arithmetic result in the last clause naming the dimension: an
                # earlier one is an intermediate product, and an earlier CLAUSE is a
                # superseded entry in an additive journal.
                last = None
                for clause in re.split(r"(?<=[.;])\s+", value):
                    if re.search(dim_re, clause):
                        vals = re.findall(r"=\s*([\d,]*\d)", clause)
                        if vals:
                            last = _num(vals[-1])
                if last is not None and last != target[dim]:
                    out.append((".".join(path + [key]), dim, last, target[dim]))
            if multiplicand is not None and "p90" in value:
                vals = re.findall(r"p90[^.;]{0,60}?([\d,]*\d)", value)
                if vals and _num(vals[-1]) != multiplicand:
                    out.append((".".join(path + [key]), "p90 -> multiplicand",
                                _num(vals[-1]), multiplicand))

    def walk(node, path: list[str]) -> None:
        if isinstance(node, dict):
            check(node, path)
            for key, value in node.items():
                walk(value, path + [key])
        elif isinstance(node, list):
            for i, value in enumerate(node):
                walk(value, path + [f"[{i}]"])

    walk(registry, [])
    return population, out


def self_test() -> int:
    """Constructed fixtures — rung R1 (`0047`): nothing is mutated and no match can be missed."""
    rows = 0
    bad = 0

    def row(label: str, ok: bool) -> None:
        nonlocal rows, bad
        rows += 1
        print(f"  {'PASS' if ok else 'FAIL'}  {label}")
        if not ok:
            bad += 1

    planted = {"surfaces": [{"limits": {"per_part": {
        "health_target": {"lines": 13, "bytes": 4992},
        "derivation": "Target lines = 1 x 14 = 14; bytes = 14 x 384 = 5,376."}}}]}
    pop, found = census(planted)
    row("a planted disagreement is FOUND, on both dimensions",
        pop == 1 and len(found) == 2 and {f[1] for f in found} == {"lines", "bytes"})

    agreeing = {"surfaces": [{"limits": {"per_part": {
        "health_target": {"lines": 13, "bytes": 4992},
        "derivation": "Target lines = 1 x 13 = 13; bytes = 13 x 384 = 4,992."}}}]}
    pop, found = census(agreeing)
    row("an agreeing derivation is SILENT", pop == 1 and found == [])

    rounded = {"surfaces": [{"limits": {"per_part": {
        "health_target": {"bytes": 2048},
        "derivation": "bytes = 26 x 65 = 1690 to the nearest KiB = 2048."}}}]}
    pop, found = census(rounded)
    row("an INTERMEDIATE product before rounding does not fire", pop == 1 and found == [])

    journal = {"surfaces": [{"limits": {"per_part": {
        "health_target": {"lines": 388},
        "derivation": ("Target lines = 8 x 26 + 10 x 14 = 348. "
                       "RE-MEASURED: the same arithmetic reads 8 x 26 + 10 x 18 = 388 lines.")}}}]}
    pop, found = census(journal)
    row("an ADDITIVE JOURNAL is judged on its LAST entry", pop == 1 and found == [])

    ceiling = {"surfaces": [{"limits": {"per_part": {
        "health_target": {"lines": 26}, "ceiling": {"lines": 64},
        "ceiling_derivation": "lines = roundup(26 + 26, 16) = 64."}}}]}
    pop, found = census(ceiling)
    row("a ceiling_derivation is compared against the CEILING, not the target",
        pop == 1 and found == [])

    mult = {"surfaces": [{"limits": {"per_part": {
        "multiplicand": 18,
        "multiplicand_derivation": "p90 nodes per part, 14, over the 88 parts."}}}]}
    pop, found = census(mult)
    row("a stale multiplicand distribution FIRES",
        pop == 1 and len(found) == 1 and found[0][2] == 14 and found[0][3] == 18)

    pop, _ = census({"surfaces": [{"limits": {"per_part": {"derivation": "no numbers here"}}}]})
    row("a derivation with no declared sibling is NOT in the population", pop == 0)

    print(f"\nregistry_derivation_census --self-test: {rows - bad}/{rows} PASS")
    return 0 if bad == 0 else 2


def main(argv: list[str]) -> int:
    if argv[1:] == ["--self-test"]:
        return self_test()
    if argv[1:]:
        print(f"registry_derivation_census: unknown argument: {argv[1]}", file=sys.stderr)
        return 2
    registry = json.loads(REGISTRY.read_text())
    population, found = census(registry)
    if population < POPULATION_FLOOR:
        print(f"registry_derivation_census: BROKEN — population {population} is below the floor "
              f"{POPULATION_FLOOR}; the extractor is reaching nothing and an empty candidate "
              f"list would mean nothing", file=sys.stderr)
        return 2
    print(f"registry_derivation_census: {population} derivation field(s) sit beside a declared "
          f"target, ceiling or multiplicand")
    print(f"registry_derivation_census: {len(found)} CANDIDATE(S) — read each one; this is not a "
          f"verdict (decision 0111)")
    for path, dim, stated, declared in found:
        print(f"  {path}\n      prose's last stated {dim} = {stated}; declared beside it = {declared}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
