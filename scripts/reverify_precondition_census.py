#!/usr/bin/env python3
"""A `reverify:` that READS a path no leg of it creates and git does not track.

`REVERIFY-EXECUTABILITY.3a` executed 94 of the 160 fields and one of them failed this way:
`verilator-declfilename-on-fixed-filename-dumps` lints `generated/mod_42_0000.sv`, which no
leg of the field produces, so a reader on a clean clone gets `%Error: cannot find file`. The
precondition is real — it is `README.md`'s quick-start corpus — but it is **unstated**, and
an unstated precondition makes a published proof unrunnable.

WHY A CHEAP PREDICATE RATHER THAN EXECUTING THE OTHER 66. `.16`'s acceptance requires the
static question be tried first: *which paths does this field read, and which does it create?*
Both are answerable from the command region, and executing 66 more fields costs `cargo` runs
`.3a` measured. **If it cries wolf the way `.0`'s path predicate did, that refutation is the
finding** and is recorded here rather than tuned away — `.0`'s probe is kept runnable and
labelled `REFUTED` for exactly that reason.

WHAT COUNTS AS CREATED, which is where a naive version would fire on everything: a redirect
`> p`, a `tee p`, a `mkdir -p d` (which creates `d` and licenses everything under it), an
`--out d`, and a `--trace-file p`. A path under any created directory is created. A **tracked**
path is not a precondition at all — it is in every clone.

FOUR OUTCOMES, NEVER TWO: `0` the census ran, `2` a floor tripped. A firing field is a
**reading**, not a nonzero exit — a census that failed whenever it found something would be
unrunnable on the day it is needed.

Usage:
    python3 scripts/reverify_precondition_census.py
    python3 scripts/reverify_precondition_census.py --json
    python3 scripts/reverify_precondition_census.py --self-test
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

# A path-shaped token: at least one `/`, no shell metacharacter, a plausible extension or a
# directory. The `/` requirement is `reverify_field.invocation_subjects()`'s and is kept for
# the same reason — a bare word is ordinary vocabulary, and a predicate without the slash
# matches prose everywhere, which is exactly how `.0`'s probe was refuted.
PATH_RE = re.compile(r"(?<![\w./-])((?:[\w.-]+/)+[\w.-]+)")

CREATES_RE = [
    re.compile(r"(?<![0-9<>])>\s*([\w./-]+)"),        # > path   and  >> path
    re.compile(r"\btee\s+(?:-a\s+)?([\w./-]+)"),
    re.compile(r"\bmkdir\s+(?:-p\s+)?([\w./-]+)"),
    re.compile(r"--out\s+([\w./-]+)"),
    re.compile(r"--trace-file\s+([\w./-]+)"),
    re.compile(r"--log\s+([\w./-]+)"),
]


def created(region: str) -> set[str]:
    """Every path the field itself makes, plus the directories that license their children."""
    out: set[str] = set()
    for pat in CREATES_RE:
        for m in pat.finditer(region):
            p = m.group(1).strip("'\"")
            out.add(p)
            out.add(os.path.dirname(p))
    out.discard("")
    return out


def under(path: str, dirs: set[str]) -> bool:
    return any(path == d or path.startswith(d.rstrip("/") + "/") for d in dirs if d)


def census() -> dict:
    tracked = rf.tracked_paths()
    rows = []
    fields = 0
    for card, fm in rf.cards():
        value = rf.field(fm, "reverify")
        if not value:
            continue
        fields += 1
        region = rf.command_region(value)
        makes = created(region)
        # A PATH INSIDE QUOTES IS AN ARGUMENT TO A TEXT TOOL, NOT A PATH THE SHELL OPENS,
        # and that is a fact about tokenization rather than a fit to this corpus. Almost
        # every false positive here is one: `sed -n 's/…\\1/p'`, `perl -pi -e 's/NOMATCH/x/g'`,
        # `grep -oE '[a-zA-Z0-9_/.-]+'`, and `echo '[x](../../USER_GUIDE.md)'` — regex
        # fragments and fixture strings that look like paths and are not. The tokenizer that
        # answers *"what quoting region is this index in?"* is `reverify_field.scan()`, the
        # same one every other consumer here reads.
        bare_idx = {i for i, _c, state, esc in rf.scan(region)
                    if state == "bare" and not esc}
        risky = []
        for m in PATH_RE.finditer(region):
            p = m.group(1)
            if not all(i in bare_idx for i in range(m.start(1), m.end(1))):
                continue
            # A GLOB IS A PATTERN, NOT A PATH. `scripts/check_*.sh` names whatever matches,
            # and the extractor sees the prefix `scripts/check_` because `*` ends the token.
            # Four of the seven surviving false positives were this one shape.
            if m.end(1) < len(region) and region[m.end(1)] in "*?":
                continue
            # A `<rev>:<path>` READS A GIT OBJECT, not the filesystem — `git show
            # 614ad7e:scripts/check_changes_entry_placement.sh` is exactly how `0056` says a
            # retired file stays reachable, so firing on it would flag the repair.
            if m.start(1) > 0 and region[m.start(1) - 1] == ":":
                continue
            if p in tracked or under(p, makes) or p in makes:
                continue
            if p.startswith("/dev/"):
                continue
            # GIT TRACKS FILES, NOT DIRECTORIES, so `docs/tasks` is absent from the tracked
            # set while being present in every clone. Asking the filesystem whether the path
            # is a directory is a FACT about the tree, not a fit to this corpus — the same
            # line `.14` drew between repairing where a token ends and deciding what it
            # means. Without it the census fires on `docs/tasks`, `book/src` and
            # `docs/decisions` and says nothing.
            if os.path.isdir(os.path.join(ROOT, p)):
                continue
            risky.append(p)
        if risky:
            rows.append({"card": card, "reads": sorted(set(risky)),
                         "creates": sorted(makes)})

    # THE FLOOR, on BOTH sides. A tracked set that came back empty would make every path
    # look risky; an extractor that matched nothing would report a comfortable zero. Neither
    # number means anything without its denominator asserted (`0055` §(c)).
    if not tracked:
        raise SystemExit("precondition: FLOOR: git tracks nothing — the tracked set is the "
                         "denominator here, and without it every path reads as a risk.")
    if not fields:
        raise SystemExit("precondition: FLOOR: no field carries a `reverify:` — the "
                         "extractor is broken.")
    return {"fields": fields, "tracked": len(tracked), "firing": len(rows), "rows": rows}


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    res = census()
    if "--json" in sys.argv:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK
    print(f"precondition: {res['fields']} field(s) carry a `reverify:`; "
          f"{res['tracked']} tracked path(s) in the denominator")
    print(f"precondition: {res['firing']} field(s) read a path that is neither TRACKED nor "
          f"CREATED by the field itself")
    for r in res["rows"]:
        print(f"  {r['card']}")
        print(f"      reads:   {r['reads']}")
        print(f"      creates: {r['creates']}")
    print("precondition: THIS IS A READING, NOT A DEFECT LIST. A field may legitimately name "
          "a path a reader is expected to have; what makes it a defect is the precondition "
          "being UNSTATED. Hand-classify every row — the cry-wolf rate is the whole question "
          "`.16` had to answer before proposing anything.")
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

    row("S1 a redirect creates its path and its directory",
        created("cmd > .cache/anvil-sandbox/c.json") ==
        {".cache/anvil-sandbox/c.json", ".cache/anvil-sandbox"})

    # S2 — THE ROW THAT STOPS THE PREDICATE CRYING WOLF ON THE COMMON IDIOM. Almost every
    # field here writes into a sandbox it makes first; if `mkdir -p d` did not license `d/x`,
    # the census would fire on most of the corpus and mean nothing.
    row("S2 `mkdir -p d` licenses every path under d",
        under(".cache/anvil-sandbox/c.json", created("mkdir -p .cache/anvil-sandbox && x")))

    # S3 — and it must still FIRE on the motivating case, or the licensing above has simply
    # turned the predicate off.
    row("S3 it fires on a path neither created nor tracked",
        "generated/mod_42_0000.sv" in
        [p for p in PATH_RE.findall("verilator --lint-only generated/mod_42_0000.sv")])

    # S4 — the slash requirement, which is `.0`'s refutation carried forward: a predicate
    # that matches a bare word matches ordinary prose everywhere.
    row("S4 a bare word is not a path", PATH_RE.findall("count the cells and stop") == [])

    res = census()
    row("S5 the live corpus and the tracked denominator are both real",
        res["fields"] > 0 and res["tracked"] > 0,
        f"{res['fields']} field(s), {res['tracked']} tracked path(s), "
        f"{res['firing']} firing")

    # S6–S8 — the three narrowings, each a FACT about how the shell or git reads a token
    # rather than a fit to this corpus. Every row holds BOTH halves: the narrowing must
    # suppress its own shape and must NOT suppress an ordinary path, or it has simply turned
    # the census off. Together they took the firing set 27 → 5 with the one real defect kept.
    def fires(region: str) -> list[str]:
        tracked = rf.tracked_paths()
        makes = created(region)
        bare_idx = {i for i, _c, st, esc in rf.scan(region) if st == "bare" and not esc}
        out = []
        for m in PATH_RE.finditer(region):
            p = m.group(1)
            if p in tracked or under(p, makes) or p in makes or p.startswith("/dev/"):
                continue
            if not all(i in bare_idx for i in range(m.start(1), m.end(1))):
                continue
            if m.end(1) < len(region) and region[m.end(1)] in "*?":
                continue
            if m.start(1) > 0 and region[m.start(1) - 1] == ":":
                continue
            if os.path.isdir(os.path.join(ROOT, p)):
                continue
            out.append(p)
        return out

    row("S6 a QUOTED path is an argument, not a path the shell opens",
        fires("sed -n 's/x/nope/dir/p' f") == []
        and fires("verilator nope/dir/mod.sv") == ["nope/dir/mod.sv"])

    row("S7 a GLOB prefix is a pattern, not a path",
        fires("grep -l x nope/dir/check_*.sh") == []
        and fires("grep -l x nope/dir/check_one.sh") == ["nope/dir/check_one.sh"])

    row("S8 a `<rev>:<path>` reads a git object, not the filesystem",
        fires("git show 614ad7e:nope/dir/gone.sh") == []
        and fires("cat nope/dir/gone.sh") == ["nope/dir/gone.sh"])

    print(f"precondition --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
