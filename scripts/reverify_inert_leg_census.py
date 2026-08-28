#!/usr/bin/env python3
"""**A `reverify:` leg written after the field's comment, which the shell never runs.**

THE MECHANISM, DEMONSTRATED BEFORE IT WAS COUNTED. A `reverify:` is **one line**, and a
shell comment runs to the end of a line. So in

    cmd1   # a note. Then: cmd2   # another note.

`cmd2` **never runs**. `--self-test` proves that with `bash` rather than asserting it.

WHY IT MATTERS MORE THAN A STALE FIGURE. Nothing fails. The reader pastes the field, sees
`cmd1`'s output, sees no error, and has every reason to believe the chain ran. `.1`'s
producers crashed; `.2`'s printed a number that disagreed with its annotation; this one
**succeeds at doing less than it claims**.

TWO PREDICATES, AND THE GAP BETWEEN THEM IS THE POINT, NOT AN ERROR BAR:

  * `STRICT`  — an explicit continuation (*Then*, *Next*, *Finally*) immediately followed
    by a command token. This is a leg the author meant to be **run**.
  * `LOOSE`   — any command token at all inside the comment region. This also catches a
    command **named in prose** (*"the check that cannot see this is `scripts/foo.sh`"*),
    which is not a defect.

Report both. `REVERIFY-EXECUTABILITY.6` classifies the difference; this file refuses to
collapse it into one number, because that number would be either an over-count or an
under-count depending on which reading a reader assumed.

**NOT A GATE.** The comment region is prose, which is `DOCTRINE_ENFORCEMENT.md` §9's named
blind spot, and `LOOSE` has a known false-positive class by construction. Exit status is
INSTRUMENT health: `0` it ran, `2` a floor tripped.

Usage:
    python3 scripts/reverify_inert_leg_census.py [--json] [--list]
    python3 scripts/reverify_inert_leg_census.py --self-test
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys

from reverify_field import annotation, cards, command_region, field

import re

EXIT_OK = 0
EXIT_FLOOR = 2

CMD = r"(?:bash|python3|git|cargo|mdbook|for|env|\./scripts/|[A-Z_]{4,}=)"
STRICT_RE = re.compile(r"\b(?:then|next|and then|finally|afterwards)\b[:,]?\s+"
                       r"(?:the\s+\w+\s+itself:\s*)?(" + CMD + r"\S*)", re.I)
LOOSE_RE = re.compile(r"(?:^|[\s;(])(" + CMD + r"\S*)")


def collect(corpus: list[tuple[str, str]], floors: bool = True) -> dict:
    if floors and len(corpus) < 100:
        raise SystemExit(f"inert-legs: FLOOR: only {len(corpus)} fact card(s) parsed — the "
                         "front-matter extractor is broken, not the corpus")
    rows, carrying, with_comment = [], 0, 0
    for path, fm in corpus:
        rv = field(fm, "reverify")
        if not rv:
            continue
        carrying += 1
        ann = annotation(rv)
        if ann is None:
            continue
        with_comment += 1
        s = STRICT_RE.search(ann)
        l = LOOSE_RE.search(ann)
        if s or l:
            rows.append({"card": path, "strict": bool(s), "loose": bool(l),
                         "first_inert": (s or l).group(1)[:48]})
    if floors and not carrying:
        raise SystemExit("inert-legs: FLOOR: 0 reverify: field parsed — the extractor is broken")
    strict = sum(1 for r in rows if r["strict"])
    # STRICT MUST BE A SUBSET OF LOOSE, or the two patterns have drifted apart and the gap
    # stops meaning what this file says it means.
    if floors and any(r["strict"] and not r["loose"] for r in rows):
        raise SystemExit("inert-legs: FLOOR: a STRICT hit is not a LOOSE hit — the predicates "
                         "have drifted and their difference no longer bounds anything")
    return {"facts": len(corpus), "carrying_reverify": carrying,
            "with_comment_region": with_comment, "strict": strict, "loose": len(rows),
            "rows": rows}


def main() -> int:
    ap = argparse.ArgumentParser(description="census of reverify: legs written after the comment")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()

    res = collect(cards())
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK
    print(f"inert-legs: {res['facts']} fact card(s); {res['carrying_reverify']} carry a "
          f"reverify:; {res['with_comment_region']} have a comment region")
    print(f"inert-legs: STRICT {res['strict']} — an explicit 'Then <command>' the author meant "
          f"to be RUN, and which the shell never reaches")
    print(f"inert-legs: LOOSE  {res['loose']} — any command token in the comment, which also "
          f"catches a command merely NAMED in prose")
    print("inert-legs: REPORT BOTH. The gap is REVERIFY-EXECUTABILITY.6's to classify; collapsing "
          "it into one number makes it an over- or under-count depending on the reader.")
    if args.list:
        for r in sorted(res["rows"], key=lambda x: (not x["strict"], x["card"])):
            print(f"  [{'STRICT' if r['strict'] else 'loose ':6s}] {r['card']}\n"
                  f"      first inert token: {r['first_inert']}")
    return EXIT_OK


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:64s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # S1 — THE MECHANISM, PROVED BY BASH RATHER THAN ASSERTED. This is the row the whole file
    # rests on: if a post-comment command DID run, there would be no class here at all.
    out = subprocess.run(["bash", "-c", "echo FIRST   # note. Then: echo SECOND"],
                         capture_output=True, text=True)
    row("S1 a command after the comment does NOT run (bash, not assertion)",
        "FIRST" in out.stdout and "SECOND" not in out.stdout,
        f"stdout={out.stdout.strip()!r}")

    live = collect(cards())
    row("S2 the live corpus parses and is not empty",
        live["facts"] >= 100 and live["carrying_reverify"] > 0,
        f"{live['facts']} cards, {live['carrying_reverify']} with a reverify")

    try:
        collect([("docs/decisions/fake.md", "answers:\n  - q\nreverify: \"true\"\n")])
        floored = False
    except SystemExit:
        floored = True
    row("S3 a corpus too small to be real is a FLOOR", floored)

    # S4 — the two predicates are not the same predicate, or reporting both is theatre.
    row("S4 STRICT is strictly smaller than LOOSE (the gap is real)",
        0 < live["strict"] < live["loose"], f"strict={live['strict']} loose={live['loose']}")

    # S5 — a command in the COMMAND region must not be counted; only the comment region is inert.
    ok_field = '"bash scripts/a.sh; bash scripts/b.sh   # both of these actually run"'
    row("S5 a second leg BEFORE the comment is not counted",
        not STRICT_RE.search(annotation(ok_field) or "")
        and not LOOSE_RE.search(annotation(ok_field) or ""),
        f"command_region={command_region(ok_field)[:40]!r}")

    # S6 — a `#` that is NOT a comment must not open a phantom region (the .7 defect).
    quoted = "\"sed -n 's/x/#/p' f; bash scripts/b.sh\""
    row("S6 a hash inside quotes opens no comment region (the .7 defect)",
        annotation(quoted) is None, f"annotation={annotation(quoted)!r}")

    print(f"inert-legs --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
