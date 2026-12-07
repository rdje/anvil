#!/usr/bin/env python3
"""**A tracked instrument that no catalogue names — so the front door cannot route to it.**

`SESSION_BOOTSTRAP.md` puts [`TOOLBOX.md`](../TOOLBOX.md) in Tier 1, read *every* session, on
the ground that it is *"the instruments to reach for **before** reading `src/`"*. A session
that follows that instruction can only reach an instrument the catalogue **names**.

WHAT ALREADY HOLDS, AND WHAT DOES NOT. `ENUMERATION-PARITY` pair 11 holds `TOOLBOX.md`'s
member rows against `docs/toolbox/`'s records **at exact parity in both directions**, so a row
without a record fails and a record without a row fails. Neither direction is the one that
matters here: **both sets are the catalogue**. Nothing compares the catalogue against the
*population of instruments that exist*, so an instrument can be written, tracked, cited by a
task leaf, and never enter the front door — and no gate says a word.

THIS FILE REPORTS A POPULATION AND CLASSIFIES NOTHING. That distinction is the whole design.
The orphan list is **heterogeneous by construction** and a naive *"every script needs a row"*
reading would cry wolf: a per-record `reverify_<id>.sh` is one decision record's own producer
rather than a general instrument, and `workflow_env.sh` is plumbing a workflow sources. Which
orphans *should* have a row is `INSTRUMENT-CATALOGUE-MEMBERSHIP.1`'s to decide, by reading
them — the discipline `REVERIFY-EXECUTABILITY.5a` recorded after a predicate accused two
already-compliant records, and `.0` of that same tree after a cheap detector fired 16 times
with 1 real.

THE PREDICATE IS DELIBERATELY THE CRUDEST ONE THAT CANNOT BE WRONG IN THE DIRECTION THAT
MATTERS: a **verbatim path occurrence** anywhere in `TOOLBOX.md`, in any `docs/toolbox/`
record, or in `DOCTRINE_ENFORCEMENT.md` §10's registry. It over-counts *named* — a path
mentioned in passing counts as named — so the orphan set it reports is a **lower bound** on
the class, and a lower bound is the honest direction for a population nobody has classified.

**NOT A GATE.** Nothing here decides whether an orphan is a defect, and until `.1` rules, a
gate would block commits on a question with no answer. Exit status is INSTRUMENT health:
`0` it ran, `2` a floor tripped.

Usage:
    python3 scripts/instrument_catalogue_census.py [--json] [--list]
    python3 scripts/instrument_catalogue_census.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

EXIT_OK = 0
EXIT_FLOOR = 2


class CensusUnavailable(RuntimeError):
    """The census could not load or validate its inputs."""

# Where a catalogue may name an instrument. DOCTRINE_ENFORCEMENT.md is included because a
# registered doctrine check is catalogued THERE by design — §10's registry is its front door,
# and TOOLBOX.md deliberately does not duplicate it.
CATALOGUE_FILES = ["TOOLBOX.md", "DOCTRINE_ENFORCEMENT.md"]
CATALOGUE_DIRS = ["docs/toolbox"]


def tracked_scripts() -> list[str]:
    """Every tracked executable-shaped file under `scripts/`."""
    out = subprocess.run(["git", "-C", ROOT, "ls-files", "scripts/"],
                         capture_output=True, text=True, check=True)
    return sorted(p for p in out.stdout.split() if p.endswith((".py", ".sh")))


def catalogue_text() -> str:
    """Every byte a catalogue could name an instrument in, concatenated."""
    parts = []
    for rel in CATALOGUE_FILES:
        path = os.path.join(ROOT, rel)
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as fh:
                parts.append(fh.read())
    for rel in CATALOGUE_DIRS:
        full = os.path.join(ROOT, rel)
        if not os.path.isdir(full):
            continue
        for name in sorted(os.listdir(full)):
            if name.endswith(".md"):
                with open(os.path.join(full, name), encoding="utf-8") as fh:
                    parts.append(fh.read())
    return "\n".join(parts)


def collect(scripts: list[str] | None = None, text: str | None = None,
            floors: bool = True) -> dict:
    scripts = tracked_scripts() if scripts is None else scripts
    text = catalogue_text() if text is None else text
    if floors and len(scripts) < 50:
        raise CensusUnavailable(f"only {len(scripts)} tracked script(s) found in the Git inventory")
    if floors and len(text) < 10_000:
        raise CensusUnavailable(f"the catalogue corpus did not load ({len(text)} characters)")
    named = [p for p in scripts if p in text]
    orphan = [p for p in scripts if p not in text]
    # THE DENOMINATOR IS ASSERTED, NEVER INFERRED. An empty comparison reports agreement, and
    # a partition that does not sum is the sub-tally defect this repository has hit twice.
    if floors and len(named) + len(orphan) != len(scripts):
        raise CensusUnavailable(f"{len(named)} + {len(orphan)} != {len(scripts)}; "
                                "a script fell out of the partition")
    if floors and not named:
        raise CensusUnavailable("0 scripts are named by any catalogue")
    return {"tracked_scripts": len(scripts), "named": len(named), "orphan": len(orphan),
            "orphan_paths": orphan}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="tracked instruments no catalogue names")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    try:
        if args.self_test:
            return self_test()
        res = collect()
    except (CensusUnavailable, OSError, subprocess.CalledProcessError) as exc:
        print(f"instrument-catalogue: FLOOR: {exc}", file=sys.stderr)
        return EXIT_FLOOR

    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK
    print(f"instrument-catalogue: {res['tracked_scripts']} tracked script(s) under scripts/; "
          f"{res['named']} named by a catalogue, {res['orphan']} named by NONE")
    print("instrument-catalogue: THE ORPHAN SET IS A POPULATION, NOT A DEFECT LIST. It is "
          "heterogeneous by construction — a per-record reverify_<id>.sh is one record's own "
          "producer, not a general instrument — and which orphans should carry a row is "
          "INSTRUMENT-CATALOGUE-MEMBERSHIP.1's to decide by reading them.")
    print("instrument-catalogue: the figure is a LOWER BOUND: the predicate is a verbatim path "
          "occurrence, so a path mentioned only in passing already counts as NAMED.")
    if args.list or not args.json:
        for p in res["orphan_paths"]:
            print(f"    {p}")
    return EXIT_OK


def self_test() -> int:
    from contextlib import redirect_stderr
    from io import StringIO
    from unittest.mock import patch

    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:64s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    live = collect()

    # S1 — the live corpus loads and both sides are non-empty. A run where either side is
    # empty reports a clean or a catastrophic result and both are artefacts.
    row("S1 the live corpus loads and both sides are non-empty",
        live["tracked_scripts"] >= 50 and live["named"] > 0,
        f"{live['tracked_scripts']} scripts, {live['named']} named")

    # S2 — a KNOWN-catalogued instrument must not read as an orphan, or the matcher is
    # inverted and every number is backwards.
    row("S2 a known-catalogued instrument is not an orphan",
        "scripts/hygiene.sh" not in live["orphan_paths"],
        "scripts/hygiene.sh has a TOOLBOX row and a docs/toolbox record")

    # S3 — a registered DOCTRINE check is catalogued in DOCTRINE_ENFORCEMENT.md §10, not in
    # TOOLBOX.md, and must not read as an orphan for that reason.
    row("S3 a registered doctrine check is catalogued by §10, not TOOLBOX",
        "scripts/check_doctrines.sh" not in live["orphan_paths"])

    # S4 — a fabricated path IS an orphan. Without this the orphan bucket could be a constant.
    fake = "scripts/no_such_instrument_exists_here.py"
    probe = collect(scripts=live["orphan_paths"][:1] + [fake], text=catalogue_text(),
                    floors=False)
    row("S4 a fabricated path reads as an orphan", fake in probe["orphan_paths"],
        f"orphans={probe['orphan']}")

    # S5 — THE NEGATIVE CONTROL ON THE MECHANISM. Starve the catalogue corpus and everything
    # must become an orphan; a `named` count that survives means the predicate is reading
    # something other than the catalogue.
    starved = collect(scripts=["scripts/hygiene.sh"], text="", floors=False)
    row("S5 with the catalogue starved, a catalogued instrument becomes an orphan",
        starved["named"] == 0 and starved["orphan"] == 1,
        "the predicate is reading the catalogue files, not a hard-coded set")

    # S6 — check the status at the command boundary for both missing inputs.
    floor_cases = [
        ("tracked_scripts", [], "Git inventory"),
        ("catalogue_text", "", "catalogue corpus"),
    ]
    statuses = []
    for source, value, diagnostic in floor_cases:
        stderr = StringIO()
        with patch.object(sys.modules[__name__], source, return_value=value), redirect_stderr(stderr):
            code = main([])
        statuses.append(code == EXIT_FLOOR and diagnostic in stderr.getvalue())
    row("S6 both missing inputs yield exit 2 with a diagnostic", all(statuses))

    # S7 — the partition sums. This is the assertion, not an observation about today's run.
    row("S7 named + orphan == the tracked universe",
        live["named"] + live["orphan"] == live["tracked_scripts"],
        f"{live['named']} + {live['orphan']} == {live['tracked_scripts']}")

    print(f"instrument-catalogue --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
