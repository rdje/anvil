#!/usr/bin/env python3
"""**A `reverify:` PATTERN escaped one level too far — it pastes, it runs, and it matches
the wrong thing** — measured rather than recalled.

WHY THIS FILE EXISTS. `REVERIFY-EXECUTABILITY.6c4` published *"`0072` is the THIRD instance
of the doubled-backslash class"*, counting the repairs it happened to remember. The class
had never been measured. `.9` was registered to measure it, and a class that is counted by
hand twice in one tree is a class that needs a producer — this tree's own rule, arrived at
four times (`.0`'s `272`, `.0`'s `10/2/2/1`, `.7`'s heredoc, `.8`'s `20`).

WHAT A DOUBLED BACKSLASH ACTUALLY DOES, WHICH IS THE WHOLE DISCRIMINATION. A `reverify:` is
read by exactly one consumer — a reader's shell, after `strip_outer_quotes` and nothing else
(`.1`; nothing in this repository performs YAML unescaping). So what `\\\\` means depends on
the **shell quoting region it sits in**, and the two cases are opposite:

  * **single-quoted** — the shell performs *no* escape processing inside `'...'`, so both
    backslashes reach the consumer. In a regex that is *"match a literal backslash"*. A
    markdown link, a date, a version string and a path contain no backslashes, so the
    pattern matches **nothing** — and a clean reading over an empty match set is
    indistinguishable from a clean reading over the real one (`.6c4`, on `0072`).
  * **bare or double-quoted** — the shell collapses `\\\\` to one backslash, and the consumer
    receives exactly what the author meant. This is **correct**, and it is why the class is a
    POPULATION and not a defect list: `.9`'s acceptance requires each occurrence to be read
    and classified before anything is repaired.

So the census reports a population partitioned by quoting region, and only `LITERAL`
— the single-quoted case, where the backslash survives to the consumer — is a defect
CANDIDATE. Candidate, not verdict: a consumer that genuinely wants to match a backslash is
correct with `\\\\` there, and no predicate can read intent. The leaf reads them.

THE REGION SPLIT IS THE SECOND AXIS, and it is the one `.9` was scoped on. A `\\\\` after the
single trailing `#` is never executed; it is prose describing a command. It still misleads a
reader who pastes it, so it is counted and reported — separately, never summed into the
executed figure.

ONE MECHANISM, NEVER TWO. Both axes come from `scripts/reverify_field.py`'s `scan()`, the
same tokenizer `comment_start()` reads, whose boundary is validated against `bash` itself by
that module's `--self-test`. This file adds a predicate, not a copy (`0033`).

Exit status is INSTRUMENT health, never the repository's compliance — the local idiom of
`live_doc_inventory.py --census`: `0` it ran, `2` a floor tripped or a `--self-test` row
failed. A census that failed whenever it found something would be unrunnable on the day it
is most needed.

Usage:
    python3 scripts/reverify_doubled_backslash_census.py
    python3 scripts/reverify_doubled_backslash_census.py --json
    python3 scripts/reverify_doubled_backslash_census.py --worklist   # executed defects only
    python3 scripts/reverify_doubled_backslash_census.py --self-test
"""

from __future__ import annotations

import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import reverify_field as rf  # noqa: E402  (the shared primitive, imported not re-implemented)

# The quoting regions in which a `\\` SURVIVES to the consumer as two characters. Inside
# `'...'` the shell does no escape processing at all; everywhere else it collapses the pair.
LITERAL_REGIONS = {"single"}


def occurrences(reverify: str) -> list[dict]:
    """Every `\\\\` in one field, with the region and the quoting context that decide it.

    Scanned pairwise over `scan()` so a run of four backslashes reports two occurrences
    rather than three overlapping ones — the reader's unit is the pair the shell acts on.
    """
    text = rf.strip_outer_quotes(reverify)
    cut = rf.comment_start(text)
    toks = [(i, c, state, esc) for i, c, state, esc in rf.scan(text)]
    out: list[dict] = []
    k = 0
    while k < len(toks) - 1:
        i, c, state, _ = toks[k]
        j, c2, _, _ = toks[k + 1]
        if c == "\\" and c2 == "\\" and j == i + 1:
            out.append({
                "index": i,
                "region": "comment" if cut is not None and i >= cut else "command",
                # `scan()` reports a backslash pair inside `'...'` as two `single`
                # characters, and anywhere else as an escape pair carrying the outer state.
                "context": state,
                "reaches_consumer_as": "\\\\" if state in LITERAL_REGIONS else "\\",
            })
            k += 2
            continue
        k += 1
    return out


def census() -> dict:
    cards = rf.cards()
    fields = 0
    rows: list[dict] = []
    for rel, fm in cards:
        v = rf.field(fm, "reverify")
        if not v:
            continue
        fields += 1
        occ = occurrences(v)
        if occ:
            rows.append({"card": rel, "occurrences": occ})
    return {"cards": len(cards), "fields": fields, "rows": rows}


def _tally(data: dict) -> dict:
    t = {
        "fields_carrying": len(data["rows"]),
        "occurrences": 0,
        "command_literal": 0, "command_collapses": 0,
        "comment_literal": 0, "comment_collapses": 0,
        "fields_with_executed_defect_candidate": 0,
    }
    for row in data["rows"]:
        hit = False
        for o in row["occurrences"]:
            t["occurrences"] += 1
            lit = o["context"] in LITERAL_REGIONS
            t[f"{o['region']}_{'literal' if lit else 'collapses'}"] += 1
            if o["region"] == "command" and lit:
                hit = True
        if hit:
            t["fields_with_executed_defect_candidate"] += 1
    return t


def report(data: dict) -> int:
    t = _tally(data)
    rc = 0
    print(f"doubled-backslash: {data['cards']} fact card(s); {data['fields']} carry a "
          f"reverify:; {t['fields_carrying']} carry a doubled backslash")
    print(f"doubled-backslash: {t['occurrences']} occurrence(s) — "
          f"command LITERAL {t['command_literal']}, command collapses "
          f"{t['command_collapses']}; comment LITERAL {t['comment_literal']}, comment "
          f"collapses {t['comment_collapses']}")
    print(f"doubled-backslash: {t['fields_with_executed_defect_candidate']} field(s) carry "
          f"an EXECUTED defect CANDIDATE — a `\\\\` the shell hands to the consumer inside "
          f"'...', where it means `match a literal backslash`")
    print("doubled-backslash: CANDIDATE is not a verdict — a consumer that really does want "
          "a literal backslash is CORRECT with `\\\\` there. Read each one.")

    # FLOORS. A census whose extractor matched nothing reports a comfortable zero, which is
    # the failure `scripts/measure_km_evidence.py` §8 prints its own denominator to avoid.
    if data["fields"] < 100:
        print(f"doubled-backslash: FLOOR TRIPPED — only {data['fields']} reverify: field(s) "
              "found; the extractor is not reading the corpus", file=sys.stderr)
        rc = 2
    if t["occurrences"] and not (t["command_literal"] or t["command_collapses"]
                                 or t["comment_literal"] or t["comment_collapses"]):
        print("doubled-backslash: FLOOR TRIPPED — occurrences counted but none classified",
              file=sys.stderr)
        rc = 2

    for row in data["rows"]:
        for o in row["occurrences"]:
            lit = o["context"] in LITERAL_REGIONS
            print(f"  [{o['region']:7s} {'LITERAL  ' if lit else 'collapses'}] "
                  f"{row['card']}  @{o['index']}")
    return rc


def worklist(data: dict) -> int:
    """The executed defect candidates, one card per line — `reverify_run.py --cards-from`."""
    for row in data["rows"]:
        if any(o["region"] == "command" and o["context"] in LITERAL_REGIONS
               for o in row["occurrences"]):
            print(row["card"])
    return 0


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:66s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # S1-S4 pin the MECHANISM on constructed input (`0047` rung R1): the live corpus moves
    # with every repair, so a row pinned to it would go red on the day the class is fixed —
    # which is `.1`'s own control invalidating itself, recorded in this tree's Decisions.
    s1 = occurrences(r"""grep -E '\\]' book/src/*.md""")
    row("S1 a `\\\\` inside '...' is LITERAL — it reaches the consumer as two characters",
        len(s1) == 1 and s1[0]["context"] == "single" and s1[0]["region"] == "command",
        f"{s1}")

    s2 = occurrences(r'''sed -E "s/x/\\1/"''')
    row("S2 a `\\\\` inside \"...\" COLLAPSES — the consumer receives one backslash",
        len(s2) == 1 and s2[0]["context"] == "double", f"{s2}")

    s3 = occurrences(r"""echo hi   # prose about '\\d' in a comment""")
    row("S3 a `\\\\` after the trailing `#` is in the COMMENT region, never executed",
        len(s3) == 1 and s3[0]["region"] == "comment", f"{s3}")

    s4 = occurrences(r"""grep -E '\]' f   # and '\\]' here""")
    row("S4 the two regions are told apart in ONE field",
        len(s4) == 1 and s4[0]["region"] == "comment", f"{s4}")

    # S5 is the anti-vacuity row: a single backslash must NOT be counted, or every escaped
    # quote in the corpus would inflate the population and the number would mean nothing.
    row("S5 a SINGLE backslash is not an occurrence",
        occurrences(r"""grep -E '\]' book/src/*.md""") == [], "the `.4` class is not this one")

    # S6 pins the pairing rule: four backslashes are TWO occurrences, not three.
    s6 = occurrences(r"""python3 -c 'import re; re.match(r"^\\\\d", s)'""")
    row("S6 a run of four backslashes is TWO occurrences, not three overlapping ones",
        len(s6) == 2, f"{len(s6)}")

    # S7 is the floor's own control: the floor must FIRE on an empty corpus, or a broken
    # extractor reports a comfortable zero (`scripts/measure_km_evidence.py`'s leg 3).
    empty = {"cards": 0, "fields": 0, "rows": []}
    quiet = open(os.devnull, "w")
    out, err, sys.stdout, sys.stderr = sys.stdout, sys.stderr, quiet, quiet
    try:
        rc_empty = report(empty)
    finally:
        sys.stdout, sys.stderr = out, err
        quiet.close()
    row("S7 the floor FIRES on an empty corpus", rc_empty == 2, f"exit {rc_empty}")

    # S8 asserts the live corpus is reachable at all — the denominator, never a value.
    live = census()
    row("S8 the live corpus is read and is not empty", live["fields"] >= 100,
        f"{live['fields']} field(s)")

    print(f"doubled-backslash --self-test: {passed} passed, {failed} failed")
    return 0 if failed == 0 else 2


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    data = census()
    if "--json" in sys.argv:
        print(json.dumps({"tally": _tally(data), **data}, indent=2))
        return 0
    if "--worklist" in sys.argv:
        return worklist(data)
    return report(data)


if __name__ == "__main__":
    sys.exit(main())
