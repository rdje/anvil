#!/usr/bin/env python3
"""**Re-derive `0106`'s id-segment narrowing over the governed commit era.**

WHY THIS IS A SCRIPT AND NOT A `reverify:` LINE. `0106`'s producer was held inline as
`python3 -c` wrapped in **escaped double quotes** — `REVERIFY-EXECUTABILITY.1`'s defect,
which no consumer in this repository unescapes, so the field died at `bash` parse with
`exit 2` and the record had never been re-derivable from its own card. The program needs
two raw regexes, an em-dash character class and nested single quotes, none of which fit
legibly inside a one-line double-quoted YAML scalar — so `REVERIFY-EXECUTABILITY.6b`'s
rule applies: *a proof that does not fit legibly on a YAML line becomes
`scripts/reverify_<id>`*, the convention `scripts/reverify_0054.sh` already states.

WHAT IT ASSERTS. `.githooks/commit-msg` requires an identifier-shaped work-unit id in the
subject. `0106` narrowed the accepted **segment** grammar from *"a digit or letter"* to
*"a digit followed by zero or more alphanumerics"*, so a segment may no longer start with
a letter. The claim is that the narrowing is **surgical**: over every commit the hook has
governed, it rejects **exactly one** subject that the old grammar accepted, and that
subject is the filename `MEMORY.md — …` — the one instance the old grammar could not tell
from an id.

THE COUNTS MOVE, THE DELTA DOES NOT. `accepted old` and `new` are tallies over
`<era>..HEAD`, so they grow with every commit and **cannot be pinned** — the field
published `691 / 690` and reads `742 / 741` on `2026-08-28`. That is
`REVERIFY-EXECUTABILITY.0`'s own defect (*an interval open at `HEAD` is not a
measurement*) and `0114`'s rule (*a measurement the repository moves is a dated
observation*). The **stable** claims are that the difference is exactly `1` and that the
newly-rejected subject is the `MEMORY.md` one; both are printed as their own lines.

FLOORS, because a program nobody has ever executed has never had its denominator asserted
(`REVERIFY-EXECUTABILITY.6b`). Exit `2` if the governed era is empty, if the old grammar
accepts nothing at all (the corpus was not read, and a clean reading over an empty corpus
is indistinguishable from a clean reading over the real one — `0072`'s finding), or if
the two regexes are not actually different predicates.

Exit status is INSTRUMENT health: `0` it ran, `2` a floor tripped. The *claim* is the
`delta` and `newly-rejected` lines, not the exit code.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
US = chr(31)

# The two grammars. OLD: a segment is any alphanumeric run. NEW (0106): a segment must
# START with a digit. Written here rather than imported because they are the SUBJECT.
OLD = re.compile(r"^[A-Z][A-Z0-9-]+([.][0-9A-Za-z]+)+\s+[—:-]")
NEW = re.compile(r"^[A-Z][A-Z0-9-]+([.][0-9][0-9A-Za-z]*)+\s+[—:-]")


def sh(*args: str) -> str:
    return subprocess.run(
        args, cwd=ROOT, capture_output=True, text=True, check=False
    ).stdout


def _hook_era() -> str:
    """The commit that installed the subject gate — imported, never re-implemented."""
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "live_doc_inventory", ROOT / "scripts" / "live_doc_inventory.py"
    )
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod._hook_era()


def subjects() -> list[tuple[str, str]]:
    """(sha, subject) for every commit the commit-msg hook has governed."""
    era = _hook_era()
    governed = set(sh("git", "rev-list", f"{era}..HEAD").split()) | {era}
    rows = [
        line.split(US, 1)
        for line in sh("git", "log", f"--format=%H{US}%s", "HEAD").splitlines()
        if US in line
    ]
    return [(h, s) for h, s in rows if h in governed]


def measure() -> dict:
    rows = subjects()
    old = [s for _, s in rows if OLD.match(s)]
    new = [s for _, s in rows if NEW.match(s)]
    rejected = [s for _, s in rows if OLD.match(s) and not NEW.match(s)]
    return {
        "governed": len(rows),
        "accepted_old": len(old),
        "accepted_new": len(new),
        "newly_rejected": rejected,
    }


def report() -> int:
    m = measure()
    if m["governed"] == 0:
        print(
            "reverify-0106: FLOOR: the governed commit era is EMPTY — the era derivation "
            "is broken, not the repository",
            file=sys.stderr,
        )
        return 2
    if m["accepted_old"] == 0:
        print(
            "reverify-0106: FLOOR: the OLD grammar accepts 0 of "
            f"{m['governed']} governed subject(s) — a clean reading over an empty match "
            "set is indistinguishable from a clean reading over the real one",
            file=sys.stderr,
        )
        return 2
    if OLD.pattern == NEW.pattern:
        print(
            "reverify-0106: FLOOR: the two grammars are the same pattern, so the delta "
            "below is 0 by construction and asserts nothing",
            file=sys.stderr,
        )
        return 2

    print(f"reverify-0106: governed subjects {m['governed']}")
    print(
        f"reverify-0106: accepted old {m['accepted_old']} new {m['accepted_new']}"
        "   # DATED OBSERVATION — both tallies grow with history and are not pinnable"
    )
    print(
        f"reverify-0106: delta {m['accepted_old'] - m['accepted_new']}"
        "   # STABLE CLAIM: the narrowing rejects exactly one subject"
    )
    for s in m["newly_rejected"]:
        print(f"reverify-0106: newly-rejected {s[:60]}")
    if not m["newly_rejected"]:
        print(
            "reverify-0106: newly-rejected (none) — 0106's motivating subject is not in "
            "the governed range"
        )
    return 0


def self_test() -> int:
    """The MECHANISM on constructed subjects (`0047` rung R1, `0072`) — the live tallies
    move with history, so pinning them here would go stale in place."""
    cases = [
        ("HIERARCHY-AWARE-IDENTITY.1 — a summary", True, True, "an ordinary leaf id"),
        ("REVERIFY-EXECUTABILITY.6c5 — a summary", True, True, "an alphanumeric segment"),
        ("LIVE-DOC.1b.6 — a summary", True, True, "a multi-segment id"),
        ("TREE.0 — a summary", True, True, "0106's own registration segment"),
        ("MEMORY.md — a summary", True, False, "THE MOTIVATING CASE: a FILENAME"),
        ("TREE.a1 — a summary", True, False, "a segment starting with a letter"),
        ("lowercase.1 — a summary", False, False, "not identifier-shaped at all"),
        ("NOSEGMENT — a summary", False, False, "no dot segment"),
        ("TREE.1 : a summary", True, True, "a colon separator, space before it"),
        ("TREE.1: a summary", False, False, "NO space before the colon — both grammars "
         "require \\s+ ahead of the separator, so this is not an id either read"),
    ]
    failed = 0
    for subject, want_old, want_new, why in cases:
        got_old, got_new = bool(OLD.match(subject)), bool(NEW.match(subject))
        ok = got_old == want_old and got_new == want_new
        failed += not ok
        print(
            f"  {'PASS' if ok else 'FAIL'}  old={got_old!s:5} new={got_new!s:5}  "
            f"{subject[:34]:36} {why}"
        )

    # The floor that stops this file reporting a comfortable result over nothing.
    live = measure()
    ok = live["governed"] > 0 and live["accepted_old"] > 0
    failed += not ok
    print(
        f"  {'PASS' if ok else 'FAIL'}  FLOOR  the live corpus is non-empty: "
        f"{live['governed']} governed, {live['accepted_old']} accepted by the old grammar"
    )

    # A leg that would pass on two identical grammars proves nothing about a NARROWING.
    ok = any(OLD.match(s) and not NEW.match(s) for s, _, _, _ in
             [(c[0], 0, 0, 0) for c in cases])
    failed += not ok
    print(
        f"  {'PASS' if ok else 'FAIL'}  FLOOR  the two grammars DISAGREE on at least one "
        "constructed subject, so the delta is a measurement and not 0 by construction"
    )

    print(f"reverify-0106 --self-test: {len(cases) + 2 - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        raise SystemExit(self_test())
    raise SystemExit(report())
