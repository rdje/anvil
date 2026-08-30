#!/usr/bin/env python3
"""The `reverify:` leg of decision `0123` — a cap over two growth laws, retired by declaring
the partition.

WHY THIS IS A SCRIPT AND NOT A ONE-LINER, and it is `scripts/reverify_0069.py`'s reason
rather than a new one: this record's decisive claim is an **arithmetic comparison between
two derivations**, and a `reverify:` is ONE line into which no quoted Python fits without
the escaping hazards `REVERIFY-EXECUTABILITY.1` measured (`\\"` reaches `bash` as a literal
backslash-quote) and `.6a` reproduced (an unterminated heredoc, exit 2, whole command inert).

THE ONE CLAIM THIS LEG EXISTS FOR, because it is the claim that made `unmet` the only
admissible declaration:

    the SMALLEST honest fixed aggregate `partitioned_canonical` can mint for
    `docs/TASK_TREE.md` — its contract's kept-section count times the class's per-part byte
    target — is ALREADY ABOVE the whole-file ceiling `0123` retires.

If that is false the record is wrong, and the repair is a derived aggregate rather than an
`unmet` one. It is printed as a directional VERDICT, and `--self-test` row `S5` falsifies it
on a constructed contract so `HOLDS` is a measurement and not a constant.

NOTHING HERE IS PINNED THAT THE TREE CAN ANSWER. The kept-section count is parsed out of
`docs/TASK_TREE_README.md`'s own *Adapting* clause; the per-part target, the ceiling and the
retired numbers are read from the registry record itself; the parts are measured by
`live_doc_inventory._parts` **on the record's own declared `part_selector`**, which is the
same extractor `--partitions`, `--debt` and the containment checker all use. A second
extractor here would be a second derivation wearing one method.

THE FIGURES ARE DATED OBSERVATIONS, NEVER EXPECTATIONS (`0114`). Every landed leaf rewrites a
frontier cell and every opened or closed tree moves a row, so the byte counts drift by
construction. Read the verdicts.

Exit status is INSTRUMENT health: `0` it ran, `2` a floor tripped. Not a gate.

Usage:
    python3 scripts/reverify_0123.py
    python3 scripts/reverify_0123.py --self-test
"""

from __future__ import annotations

import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

import live_doc_inventory as inv  # noqa: E402  (path set above, deliberately)

SUBJECT = "docs/TASK_TREE.md"
REGISTRY = "docs/live-doc-registry.json"
CONTRACT = "docs/TASK_TREE_README.md"
CONTRACT_CLAUSE = "Keep these sections:"
GROWING_PART = "Active Task Trees"

EXIT_OK = 0
EXIT_FLOOR = 2


def kept_sections(text: str) -> list[str]:
    """The sections the PORTABLE contract says to keep — parsed, never counted from memory.

    The clause is a bullet list under one heading in `docs/TASK_TREE_README.md`. Floored on
    a non-empty result: a neutered parser would otherwise hand the caller a `0`, and `0`
    times any per-part target is below every ceiling, which would flip this record's central
    verdict to a comfortable FALSIFIED — `TOOLBOX.md` §8's *a census reporting a comfortable
    zero because its extractor matched nothing*, arriving on the number the ruling rests on.
    """
    if CONTRACT_CLAUSE not in text:
        raise SystemExit(f"reverify-0123: FLOOR: {CONTRACT} has no {CONTRACT_CLAUSE!r} "
                         "clause — the contract extractor is broken, not the repository")
    tail = text.split(CONTRACT_CLAUSE, 1)[1]
    out: list[str] = []
    for line in tail.split("\n"):
        if line.startswith("- "):
            out.append(line[2:].strip())
        elif out and line.strip() and not line.startswith("- "):
            break
    if not out:
        raise SystemExit(f"reverify-0123: FLOOR: parsed 0 kept sections from {CONTRACT} — "
                         "the contract extractor is broken, not the repository")
    return out


def record(reg: dict) -> dict:
    for r in reg.get("surfaces", []):
        if r.get("path") == SUBJECT:
            return r
    raise SystemExit(f"reverify-0123: FLOOR: {REGISTRY} carries no record for {SUBJECT}")


def measure(reg: dict, contract_text: str) -> dict:
    rec = record(reg)
    lim = rec.get("limits") or {}
    if lim.get("kind") != "partitioned":
        raise SystemExit(
            f"reverify-0123: FLOOR: {SUBJECT} declares limits.kind {lim.get('kind')!r}; this "
            "record is about the `partitioned` declaration and has no subject otherwise")
    pp = lim.get("per_part") or {}
    target = (pp.get("health_target") or {}).get("bytes") or 0
    ceiling = (pp.get("ceiling") or {}).get("bytes") or 0
    retired = (((rec.get("reclassification") or {}).get("retired_whole_file_numbers") or {})
               .get("ceiling") or {}).get("bytes") or 0
    parts = inv._parts(lim["part_selector"])
    if len(parts) < 2:
        raise SystemExit(f"reverify-0123: FLOOR: the declared part selector matched "
                         f"{len(parts)} part(s) — the selector is broken, not the repository")
    kept = kept_sections(contract_text)
    worst = max(parts, key=lambda m: m["bytes"])
    row_budget = (pp.get("health_target") or {}).get("max_line_bytes") or 0
    return {
        "parts": len(parts),
        "over_target": sum(1 for m in parts if m["bytes"] > target),
        "target": target,
        "ceiling": ceiling,
        "retired_ceiling": retired,
        "kept": len(kept),
        "smallest_aggregate": len(kept) * target,
        "worst_name": worst["name"],
        "worst_bytes": worst["bytes"],
        "row_budget": row_budget,
        "healthy_ceiling": inv._roundup(target + 26 * 65, inv.ROUND_BYTES),
        "headroom_rows": max(0, (ceiling - worst["bytes"])) // row_budget if row_budget else 0,
    }


def main() -> int:
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    with open(os.path.join(ROOT, CONTRACT), encoding="utf-8") as fh:
        res = measure(reg, fh.read())

    print(f"reverify-0123: {SUBJECT} is `partitioned` over {res['parts']} declared part(s); "
          f"{res['over_target']} over the {res['target']:,} B per-part target")
    print(f"reverify-0123: worst part {res['worst_name']!r} at {res['worst_bytes']:,} B "
          f"against a {res['ceiling']:,} B frozen ceiling")
    print(f"reverify-0123: {CONTRACT}'s `{CONTRACT_CLAUSE}` clause names {res['kept']} "
          f"section(s); {res['kept']} x {res['target']:,} = {res['smallest_aggregate']:,} B "
          f"is the SMALLEST honest fixed aggregate this class can mint")
    verdict = ("HOLDS" if res["smallest_aggregate"] > res["retired_ceiling"] else "FALSIFIED")
    print(f"reverify-0123: THE RULING'S LOAD-BEARING CLAIM — every derived aggregate this "
          f"class can mint is ABOVE the retired {res['retired_ceiling']:,} B ceiling, so "
          f"`GONE rather than raised` is satisfiable only by `unmet`: {verdict}")
    flag = "EARNED" if res["worst_bytes"] > res["healthy_ceiling"] else "NOT EARNED"
    print(f"reverify-0123: the debt flag on the per-part ceiling is {flag} — a healthy "
          f"ceiling here is {res['healthy_ceiling']:,} B and the worst part is "
          f"{res['worst_bytes']:,} B ({res['worst_bytes'] / res['healthy_ceiling']:.2f}x)")
    print(f"reverify-0123: 0060's floor, in rows — {res['ceiling'] - res['worst_bytes']:,} B "
          f"of headroom on the growing part = {res['headroom_rows']} further row(s) at the "
          f"{res['row_budget']} B budget")
    print("reverify-0123: the FIGURES drift by construction — every opened or closed tree "
          "moves a row and every landed leaf rewrites a frontier cell. DATED OBSERVATIONS, "
          "never expectations (0114); read the verdicts, not the bytes.")
    return EXIT_OK


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:66s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    with open(os.path.join(ROOT, CONTRACT), encoding="utf-8") as fh:
        contract_text = fh.read()
    live = measure(reg, contract_text)

    row("S1 the live subject parses as a partitioned surface with parts",
        live["parts"] > 1 and live["target"] > 0,
        f"{live['parts']} part(s), target {live['target']:,} B")

    # S2 — THE GROWING PART IS THE WORST ONE. If it stops being, this record's whole
    #      growth-law paragraph is about a part that no longer binds the ceiling.
    row("S2 the part with a growth law is the one the ceiling is frozen on",
        live["worst_name"] == GROWING_PART, f"worst is {live['worst_name']!r}")

    # S3 — THE CONTRACT CLAUSE IS PARSED, not remembered: a clause that gains a section
    #      must move the smallest-aggregate figure rather than be dropped.
    grown = contract_text.replace(CONTRACT_CLAUSE, CONTRACT_CLAUSE + "\n\n- Invented Section")
    got = measure(reg, grown)
    row("S3 the kept-section count is DERIVED — an added bullet is counted",
        got["kept"] == live["kept"] + 1,
        f"{live['kept']} -> {got['kept']}")

    # S4 — THE FLOORS FIRE rather than returning a comfortable zero. A `0` kept-section
    #      count would flip the central verdict to FALSIFIED while measuring nothing.
    fired = 0
    for bad in ["no clause here at all\n", CONTRACT_CLAUSE + "\n\nprose, no bullets\n"]:
        try:
            measure(reg, bad)
        except SystemExit:
            fired += 1
    row("S4 both contract floors fire (no clause, no bullets)", fired == 2, f"{fired} of 2")

    # S5 — THE CENTRAL VERDICT IS FALSIFIABLE, or printing it is theatre. One kept section
    #      makes the smallest honest aggregate 2,048 B, far below any retired ceiling.
    one = CONTRACT_CLAUSE + "\n\n- Purpose\n\nsomething else\n"
    got2 = measure(reg, one)
    row("S5 the ruling's claim can be FALSIFIED by a smaller contract",
        got2["smallest_aggregate"] <= got2["retired_ceiling"],
        f"1 x {got2['target']:,} = {got2['smallest_aggregate']:,} B <= "
        f"{got2['retired_ceiling']:,} B, so HOLDS on the live tree is a measurement")

    # S6 — THE RETIRED NUMBERS ARE STILL READABLE. The comparison has no left-hand side if
    #      the reclassification block ever stops carrying them, and a missing figure would
    #      read as 0 and make the verdict pass vacuously.
    row("S6 the retired whole-file ceiling is still recorded and non-zero",
        live["retired_ceiling"] > 0, f"{live['retired_ceiling']:,} B")

    print(f"reverify-0123 --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main())
