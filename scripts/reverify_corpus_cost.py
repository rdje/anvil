#!/usr/bin/env python3
"""What executing the `reverify:` corpus would COST, and what could not run in a check at all.

`REVERIFY-EXECUTABILITY.3` has to rule on whether anything **watches** the class — a
sweep-like instrument, a `COMMIT.md` step, or recorded acceptance — and its acceptance
forbids proposing any of them before the cost is stated. This is that measurement, and it
answers two questions the ruling needs kept apart:

  * **COST** — how long executing the corpus takes, split into a subset that can actually be
    run here and named classes that dominate it. A single total would hide that `cargo`
    fields are ~two orders of magnitude dearer than the rest.
  * **ELIGIBILITY** — how many fields a *check* is structurally forbidden to run, whatever
    the cost. `DOCTRINE_ENFORCEMENT.md` §4(3) requires a check to be deterministic and
    network-free and §4(4) requires it to mutate nothing, so a field that reaches the
    network, writes into the tree, or edits a tracked file is disqualified by contract
    rather than by budget. **That half does not become false if the machine gets faster**,
    which is why it is reported separately and first.

THE CLASSIFIER READS THE COMMAND REGION, NEVER THE WHOLE FIELD — an amendment comment that
*mentions* `cargo` is prose, and counting it would inflate the expensive class with fields
that cost nothing. `scripts/reverify_field.py` owns that boundary for every consumer here.

**NOT A GATE, and not a runner.** It executes nothing; `scripts/reverify_run.py` is what
executes a named field, and it refuses a bare invocation for the reason this file exists to
settle. Exit status is instrument health: `0` it ran, `2` a floor tripped.

Usage:
    python3 scripts/reverify_corpus_cost.py
    python3 scripts/reverify_corpus_cost.py --json
    python3 scripts/reverify_corpus_cost.py --list <class>
    python3 scripts/reverify_corpus_cost.py --self-test
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

_spec = importlib.util.spec_from_file_location(
    "reverify_field", os.path.join(ROOT, "scripts", "reverify_field.py"))
rf = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(rf)

EXIT_OK, EXIT_FLOOR = 0, 2

# What makes a field EXPENSIVE. Each is a real toolchain invocation, not a repo script.
COST = {
    "cargo": r"\bcargo\b",
    "mdbook": r"\bmdbook\b",
    "tool_matrix": r"tool_matrix",
}

# What makes a field INELIGIBLE for a check, by contract rather than by budget.
#   network  — §4(3): a check is deterministic and network-free.
#   writes   — §4(4): a check mutates nothing. A redirect, a `mkdir`, a `--out`.
#   mutates  — §4(4) at its sharpest: the field EDITS A TRACKED FILE and restores it, so an
#              interrupted run leaves the working tree modified. This class is why the
#              corpus cannot simply be run blind, and it is the one a cost figure hides.
INELIGIBLE = {
    "network": r"(?<![\w-])(?:gh|curl|wget|rustup)(?![\w-])",
    "writes": r"(?<![0-9<>])>\s*[^\s&|;]|\bmkdir\b|\btee\b|--out\b|--trace-file\b|--log\b",
    "mutates": r"negative_control|sweep_controls|perl\s+-pi|sed\s+-i|\bchmod\b|git\s+(?:add|checkout|stash)",
}


def classify() -> list[dict]:
    out = []
    for path, fm in rf.cards():
        value = rf.field(fm, "reverify")
        if not value:
            continue
        region = rf.command_region(value)
        out.append({
            "card": path,
            "cost": sorted(k for k, pat in COST.items() if re.search(pat, region)),
            "ineligible": sorted(k for k, pat in INELIGIBLE.items()
                                 if re.search(pat, region)),
        })
    return out


def report() -> dict:
    rows = classify()
    # THE FLOOR. A classifier that matched nothing would print a comfortable "everything is
    # cheap and eligible", which is the shape `0055` §(c) names: a clean answer from a
    # predicate that never fired. Both denominators are asserted.
    if not rows:
        raise SystemExit("corpus-cost: FLOOR: no field carries a `reverify:` — the extractor "
                         "is broken, and every number below would be a zero over zero.")
    expensive = [r for r in rows if r["cost"]]
    ineligible = [r for r in rows if r["ineligible"]]
    if not expensive or not ineligible:
        raise SystemExit("corpus-cost: FLOOR: one of the two classifiers matched NOTHING "
                         f"(expensive {len(expensive)}, ineligible {len(ineligible)}) — a "
                         "corpus this size has both, so a zero here is the predicate, not "
                         "the repository.")
    return {
        "fields": len(rows),
        "expensive": len(expensive),
        "cheap": len(rows) - len(expensive),
        "ineligible": len(ineligible),
        "eligible": len(rows) - len(ineligible),
        "by_cost": {k: sum(1 for r in rows if k in r["cost"]) for k in COST},
        "by_ineligible": {k: sum(1 for r in rows if k in r["ineligible"])
                          for k in INELIGIBLE},
        # The subset that could actually be executed by a check: cheap AND eligible. It is
        # the only population a gate proposal may quote, and it is far smaller than either
        # figure alone suggests.
        "runnable_by_a_check": sum(1 for r in rows if not r["cost"] and not r["ineligible"]),
        "rows": rows,
    }


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    res = report()
    if "--json" in sys.argv:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK
    if "--list" in sys.argv:
        i = sys.argv.index("--list")
        want = sys.argv[i + 1] if i + 1 < len(sys.argv) else ""
        for r in res["rows"]:
            if want in r["cost"] or want in r["ineligible"]:
                print(f"  {r['card']}   cost={r['cost']} ineligible={r['ineligible']}")
        return EXIT_OK

    print(f"corpus-cost: {res['fields']} field(s) carry a `reverify:`")
    print(f"corpus-cost: ELIGIBILITY — what a CHECK may not run, whatever the cost "
          f"(DOCTRINE_ENFORCEMENT.md §4(3)/(4)):")
    for k in INELIGIBLE:
        print(f"    {k:9s} {res['by_ineligible'][k]:3d}")
    print(f"    any of them: {res['ineligible']} of {res['fields']} "
          f"— {res['eligible']} field(s) remain eligible")
    print(f"corpus-cost: COST — what dominates the wall clock:")
    for k in COST:
        print(f"    {k:11s} {res['by_cost'][k]:3d}")
    print(f"    any of them: {res['expensive']} of {res['fields']}; "
          f"{res['cheap']} carry no toolchain invocation")
    print(f"corpus-cost: RUNNABLE BY A CHECK — cheap AND eligible: "
          f"{res['runnable_by_a_check']} of {res['fields']}")
    print("corpus-cost: the two halves are reported apart on purpose. Cost is a fact about "
          "this machine and falls as hardware improves; eligibility is a fact about the "
          "doctrine and does not.")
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

    def cost_of(region: str) -> list[str]:
        return sorted(k for k, pat in COST.items() if re.search(pat, region))

    def inel_of(region: str) -> list[str]:
        return sorted(k for k, pat in INELIGIBLE.items() if re.search(pat, region))

    row("S1 a cargo invocation is expensive", cost_of("cargo test --release") == ["cargo"])

    # S2 — THE ROW THAT KEEPS THE COST FIGURE HONEST. The classifier reads the COMMAND
    # region; a comment that merely mentions a tool is prose. Counting it would inflate the
    # expensive class with fields that cost nothing to run.
    mention = "python3 scripts/x.py   # then cargo test proves it, and mdbook build too"
    row("S2 a tool MENTIONED in the comment is not an invocation",
        cost_of(rf.command_region(mention)) == [],
        f"command_region={rf.command_region(mention)!r}")

    # S3 — the three ineligibility legs each fire on their own shape and stay apart, or the
    # partition the ruling rests on is one bucket wearing three labels.
    row("S3 network / writes / mutates each fire, and separately",
        inel_of("gh repo view x") == ["network"]
        and inel_of("cmd > .cache/scratch/f") == ["writes"]
        and inel_of("bash scripts/negative_control.sh probe f s fires cmd") == ["mutates"])

    # S4 — and a plain, deterministic read must be neither. Without this row every field
    # would classify ineligible and the "eligible" figure would be manufactured.
    row("S4 a plain deterministic read is neither expensive nor ineligible",
        cost_of("python3 scripts/live_doc_inventory.py --classify") == []
        and inel_of("python3 scripts/live_doc_inventory.py --classify") == [])

    # S5 — `2>&1` is not a write, and `>&2` is not either. A redirect predicate that counts
    # them reports most of the corpus as mutating and the eligibility figure collapses.
    row("S5 a stream redirect is not a write into the tree",
        inel_of("cmd 2>&1") == [] and inel_of("echo x >&2") == [])

    # S6 — the live corpus reaches both classifiers. A floor in report() enforces this; the
    # row is here so a sweep sees the numbers rather than only an exit code.
    res = report()
    row("S6 the live corpus reaches both classifiers",
        res["expensive"] > 0 and res["ineligible"] > 0,
        f"{res['expensive']} expensive, {res['ineligible']} ineligible, "
        f"{res['runnable_by_a_check']} runnable by a check")

    print(f"corpus-cost --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
