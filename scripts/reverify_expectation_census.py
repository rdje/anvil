#!/usr/bin/env python3
"""**A `reverify:` that RUNS and pins a number the repository has since moved past.**

THE SEVERITY, AND WHY IT IS NOT `REVERIFY-EXECUTABILITY.1`'s. `.1`'s producers **crash** —
they name a path that was deleted, and a reader gets a stack trace or a `127`. These ones
**exit 0**. They run, they print the authoritative figure, and their trailing `# expect …`
annotation names a *different* one. The reader is left unable to tell **"the repair worked"**
from **"something broke"**, which is strictly worse than a crash: a crash is unambiguous.

`0099` is the instance the class was found through. Its annotation says *"expect a TIER-1 READ
BUDGET line reading 141.8 % (371,793 B against 262,144 B) … TOOLBOX.md at 83.4 % … and 3
READ-PATH BREACHES"*. The command prints **71.9 % (188,459 B)**, **32.6 %**, and **2**. Nothing
is broken — the repair `0099` *prompted* is what moved the number.

THE RULE THIS MEASURES AGAINST (`REVERIFY-EXECUTABILITY.2`). An annotation may pin the
command's **shape** and its **structural** claims — which lines appear, which floors fire,
which members are in the set, what the exit code is. A **measurement the repository moves** is
a *dated observation*, never an *expectation*: `# on 2026-08-20 this read X; the figure MOVES —
run <producer> for the authoritative value`. Same words, different **speech act**. An
observation about the past cannot go stale; a prediction about a future run can, and does.

THE PREDICATE, AND WHAT IT DELIBERATELY IS NOT. Three legs, each cheap and each necessary:

  1. the annotation exists at all (a `#` region after the command);
  2. it contains a **moving literal** — a decimal percentage, a comma-grouped integer, or a
     byte figure. `# expect 7 rows / 0 failed` is a **fixture row count**, which moves only
     when someone edits the fixture, and it is *correctly* not the class. That exclusion is
     the cry-wolf guard, and dropping it takes the population from 12 to 62;
  3. it neither carries an **ISO date** nor **disclaims** the figure (*MOVES*, *do not pin*,
     *lower bound*, *drift by construction*, *observer effect*, …). Widening this leg from a
     first draft's two patterns to the current set moved three cards out of the class that
     were already compliant — `0070`, `0074` and `0063` say *"do not pin"* and *"the field
     sizes drift by construction"* in their own words.

**IT DOES NOT DECIDE STALENESS, and must never be read as if it did.** Whether a pinned figure
is *wrong today* is decided by running the command, which is `REVERIFY-EXECUTABILITY.3`'s open
question and is not attempted here. What this reports is the **population at risk** — the
annotations whose shape makes the failure possible — plus a declared table of the instances a
human has since verified **by running that one command**, with the command recorded so the
verdict is re-derivable rather than asserted. The table is floored against the predicate, so a
card that leaves the class cannot leave a stale verdict behind it.

Exit status is INSTRUMENT health, never the repository's: `0` it ran, `2` a floor tripped. The
population is printed, not returned.

Usage:
    python3 scripts/reverify_expectation_census.py [--json]
    python3 scripts/reverify_expectation_census.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCAN_DIRS = ["docs/knowledge", "docs/decisions"]

EXIT_OK = 0
EXIT_FLOOR = 2

FRONT_MATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
DATE_RE = re.compile(r"\b20\d\d-\d\d-\d\d\b")
# WIDENED TWICE, BOTH TIMES BY READING THE FIRES RATHER THAN BY TUNING A RATIO. Each widening
# moved records OUT of the class that had already disclaimed, in their own words, in capitals:
#   * first pass  — `0070` ("THE FIELD SIZES DRIFT BY CONSTRUCTION — so do not pin them"),
#                   `0074` ("DO NOT PIN THE DENOMINATORS"),
#                   `0063` ("READ THE PROSE COUNT WITH ITS OBSERVER EFFECT");
#   * second pass — `0064` ("THE STABLE CLAIMS ARE THE RATIO AND THE ORDERING … never the last
#                   byte of the headroom") and `0105` ("THE STABLE CLAIMS ARE THE DIRECTIONS AND
#                   THE FLOORS, never the exact counts"), which took the population 11 -> 9 and
#                   is recorded as an additive amendment on `0114` rather than absorbed.
# The pattern to notice is not "the regex was short". It is that a ratio computed BEFORE reading
# the fires is a ratio about this file's vocabulary, and the repository kept saying the right
# thing in words the predicate had not been taught.
DISCLAIM_RE = re.compile(
    r"\bMOVES?\b|not pinned|do not pin|don't pin|drift(s)? by construction|observer effect"
    r"|lower bound|upper bound|growth,? not drift|expected to (move|grow)|will grow"
    r"|larger \w+|re-run printing a larger|denominator"
    r"|stable claims? (is|are)|never the exact|never the last|rather than the exact",
    re.I,
)
# A decimal percentage, a comma-grouped integer, or a byte figure. NOT a bare small integer:
# `7 rows / 0 failed` is a fixture count and is correctly outside the class.
MOVING_LITERAL_RE = re.compile(r"\d+\.\d+\s*%|\b\d{1,3}(?:,\d{3})+\b|\b\d+\s*B\b|\b\d+\s*byte")
DIGIT_RE = re.compile(r"\d")

VERDICTS = ["PINNED_MOVING", "DATED_OR_DISCLAIMED", "NO_MOVING_LITERAL", "NO_NUMBER",
            "NO_ANNOTATION"]

# Instances a human has VERIFIED by running that card's own command, with the command that
# decided it. Floored below against the predicate: an entry for a card the predicate no longer
# flags is a stale verdict and fails, so this table cannot outlive its subject.
# Instances a human has VERIFIED by running that card's own command. Each entry names what the
# CARD pins (static text, which cannot move) and the producer that decides it — and states the
# VERDICT as a DATED observation. IT RESTATES NONE OF THE PRODUCER'S CURRENT NUMBERS, on this
# record's own rule: a table that pinned them would be the very defect it catalogues, one level
# up. Floored below against the predicate: an entry for a card the predicate no longer flags is
# a stale verdict and fails, so this table cannot outlive its subject.
VERIFIED = {
    "docs/decisions/0090-rule-5s-three-choices-are-applied-per-class-not-per-file.md": (
        "STALE", "python3 scripts/development_notes_residue_probe.py",
        "pins 300 sections and dated_heading 279 / 1,044,254 B / 74.8 %; verified 2026-08-28, "
        "the producer disagrees on every one of the four"),
    "docs/decisions/0092-a-closed-section-set-bounds-the-count-of-parts-never-the-size-of-one.md": (
        "STALE", "bash scripts/check_memory_architecture.sh",
        "pins `static preamble is 718 B (<= 1536 B)`; verified 2026-08-28, the check reports a "
        "different figure against a different budget"),
    "docs/decisions/0094-a-resume-pointer-holds-the-pointer-and-a-ratchet-is-what-makes-that-mechanical.md": (
        "STALE", "bash scripts/check_memory_architecture.sh",
        "pins 279 B and a 278 B high-water; verified 2026-08-28, the check reports a smaller file "
        "against a larger high-water"),
    "docs/decisions/0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md": (
        "CURRENT", "python3 scripts/development_notes_residue_probe.py",
        "pins 10 sections / 338,211 B for topical_accumulator; verified 2026-08-28, the producer "
        "still reads exactly that — non-conforming in SHAPE, wrong in NOTHING"),
}

def field(front_matter: str, key: str) -> str:
    m = re.search(rf"^{key}:\s*(.*?)(?=^\S|\Z)", front_matter, re.S | re.M)
    return m.group(1).strip() if m else ""


def cards() -> list[tuple[str, str]]:
    out = []
    for d in SCAN_DIRS:
        full = os.path.join(ROOT, d)
        if not os.path.isdir(full):
            continue
        for name in sorted(os.listdir(full)):
            if not name.endswith(".md"):
                continue
            rel = f"{d}/{name}"
            with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
                m = FRONT_MATTER_RE.match(fh.read())
            if m and field(m.group(1), "answers"):
                out.append((rel, m.group(1)))
    return out


def annotation(reverify: str) -> str | None:
    """The trailing comment region — everything after the first `#`, or None."""
    parts = reverify.split("#", 1)
    return parts[1] if len(parts) == 2 else None


def classify(reverify: str) -> str:
    ann = annotation(reverify)
    if ann is None:
        return "NO_ANNOTATION"
    if not DIGIT_RE.search(ann):
        return "NO_NUMBER"
    if not MOVING_LITERAL_RE.search(ann):
        return "NO_MOVING_LITERAL"
    if DATE_RE.search(ann) or DISCLAIM_RE.search(ann):
        return "DATED_OR_DISCLAIMED"
    return "PINNED_MOVING"


def collect(corpus: list[tuple[str, str]], floors: bool = True) -> dict:
    if floors and len(corpus) < 100:
        raise SystemExit(f"expectation-census: FLOOR: only {len(corpus)} fact card(s) parsed — "
                         "the front-matter extractor is broken, not the corpus")
    rows = []
    for path, fm in corpus:
        rv = field(fm, "reverify")
        if rv:
            rows.append({"card": path, "verdict": classify(rv)})
    if floors and not rows:
        raise SystemExit("expectation-census: FLOOR: 0 reverify: field parsed across "
                         f"{len(corpus)} cards — the field extractor is broken")
    buckets = {v: 0 for v in VERDICTS}
    for r in rows:
        buckets[r["verdict"]] += 1
    if sum(buckets.values()) != len(rows):
        raise SystemExit(f"expectation-census: FLOOR: buckets sum to {sum(buckets.values())} "
                         f"against {len(rows)} fields — a row was lost")
    flagged = {r["card"] for r in rows if r["verdict"] == "PINNED_MOVING"}
    orphans = sorted(set(VERIFIED) - flagged)
    if floors and orphans:
        raise SystemExit(
            "expectation-census: FLOOR: the VERIFIED table names card(s) the predicate no "
            "longer flags, so it is carrying a verdict about a card that has left the class "
            "— remove them or re-verify: " + ", ".join(orphans))
    verified = {k: v for k, v in VERIFIED.items() if k in flagged}
    return {
        "facts": len(corpus),
        "carrying_reverify": len(rows),
        "buckets": buckets,
        "flagged": sorted(flagged),
        "verified_stale": sorted(k for k, v in verified.items() if v[0] == "STALE"),
        "verified_current": sorted(k for k, v in verified.items() if v[0] == "CURRENT"),
        "unverified": sorted(flagged - set(verified)),
        "rows": rows,
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="census of reverify: expectation annotations that "
                                             "pin a number the repository moves")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()

    res = collect(cards())
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK

    b = res["buckets"]
    print(f"expectation-census: {res['facts']} fact card(s); {res['carrying_reverify']} carry a "
          f"reverify:; {b['PINNED_MOVING']} pin a MOVING figure with neither a date nor a "
          "disclaimer")
    print("expectation-census: THIS IS A POPULATION AT RISK, NOT A DEFECT LIST. Whether a "
          "pinned figure is wrong TODAY is decided by running that command — "
          "REVERIFY-EXECUTABILITY.3's open question, not attempted here.")
    print("expectation-census: buckets — " + "  ".join(f"{v} {b[v]}" for v in VERDICTS))
    print(f"expectation-census: verified by running the card's own command — "
          f"{len(res['verified_stale'])} STALE, {len(res['verified_current'])} CURRENT, "
          f"{len(res['unverified'])} unverified")
    for c in res["verified_stale"]:
        print(f"  [STALE     ] {c}\n      {VERIFIED[c][2]}\n      re-derive: {VERIFIED[c][1]}")
    for c in res["verified_current"]:
        print(f"  [CURRENT   ] {c}\n      {VERIFIED[c][2]}\n      re-derive: {VERIFIED[c][1]}")
    for c in res["unverified"]:
        print(f"  [UNVERIFIED] {c}")
    return EXIT_OK


def self_test() -> int:
    """Nine rows. S5 and S9 are the cry-wolf guards, and S7 is the anti-staleness floor on the
    table that records other records' staleness."""
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:72s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    live = collect(cards())
    row("S1 the live corpus parses and the extractor is not empty",
        live["facts"] >= 100 and live["carrying_reverify"] > 0,
        f"{live['facts']} cards, {live['carrying_reverify']} with a reverify")

    try:
        collect([("docs/decisions/fake.md", "answers:\n  - q\nreverify: \"true\"\n")])
        floored = False
    except SystemExit:
        floored = True
    row("S2 a corpus too small to be real is a FLOOR, not a clean census", floored)

    pinned = 'cmd   # expect a line reading 141.8 % (371,793 B against 262,144 B)'
    row("S3 an undated moving figure is PINNED_MOVING", classify(pinned) == "PINNED_MOVING",
        classify(pinned))

    dated = ('cmd   # on 2026-08-20 this read 141.8 % (371,793 B); the figure MOVES — '
             'run scripts/live_doc_inventory.py --census for the authoritative value')
    row("S4 the same figure written as a dated observation is not the class",
        classify(dated) == "DATED_OR_DISCLAIMED", classify(dated))

    # S5 — THE CRY-WOLF GUARD. A fixture row count is a number, and it is NOT this class.
    fixture = "bash scripts/control_x.sh   # expect 7 rows / 0 failed, and read row R4"
    row("S5 a fixture row count is NOT the class (the exclusion that keeps this usable)",
        classify(fixture) == "NO_MOVING_LITERAL", classify(fixture))

    floor_only = "cmd   # expect the FLOOR to fire, naming the pointer contract"
    row("S6 an annotation with no number at all is NO_NUMBER",
        classify(floor_only) == "NO_NUMBER", classify(floor_only))

    # S7 — the table that records staleness must not itself go stale. `collect()` floors on an
    # orphan; this row proves that floor can fire rather than trusting that it would.
    try:
        saved = dict(VERIFIED)
        VERIFIED["docs/decisions/0001-task-tree-and-commit-doctrine.md"] = ("STALE", "x", "y")
        collect(cards())
        fired = False
    except SystemExit:
        fired = True
    finally:
        VERIFIED.clear()
        VERIFIED.update(saved)
    row("S7 a VERIFIED entry for a card the predicate no longer flags is a FLOOR", fired)

    # S8 — the leaf's own repair, asserted by the producer rather than by a sentence about it.
    target = "docs/decisions/0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md"
    hit = [fm for p, fm in cards() if p == target]
    verdict = classify(field(hit[0], "reverify")) if hit else "MISSING"
    row("S8 0099's repaired annotation has left the class (REVERIFY-EXECUTABILITY.2)",
        verdict == "DATED_OR_DISCLAIMED", f"verdict={verdict}")


    # S9 — THE SECOND WIDENING, pinned on a CONSTRUCTED fixture rather than on the live cards it
    # exonerated, so a later repair to `0064` or `0105` cannot invalidate the row (the failure
    # mode `REVERIFY-EXECUTABILITY.1` hit in the sibling probe and repaired the same way).
    stable = ("cmd   # expect 44 % and 1,735 B. THE STABLE CLAIMS ARE THE RATIO AND THE "
              "ORDERING, never the exact counts.")
    row("S9 an annotation naming its STABLE CLAIMS is not the class (the 2nd widening)",
        classify(stable) == "DATED_OR_DISCLAIMED", classify(stable))

    print(f"expectation-census --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
