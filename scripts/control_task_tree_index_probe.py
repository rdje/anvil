#!/usr/bin/env python3
"""Negative control for `task_tree_index_recoverability_probe.py`'s table-scope floor.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c1`. The floor under control answers *"is this
line inside the index table a row, or a defect?"*, and `.10c1` rescoped it from the
SECTION to the TABLE after it reported 15 lines of correct prose as unparsed rows.

A rescoping is exactly the change that is easy to over-apply: the cheap version -- skip
anything that is not a row -- silences the cry-wolf AND the malformed row the floor exists
to catch, and both outcomes look like "the probe is green now". So this control asserts
the two halves separately and refuses to let one stand in for the other:

  * every DEFECT still fires -- a malformed row, an orphan row, a missing heading, an
    emptied table;
  * every NEAR-MISS stays silent -- prose before the table, a fenced pseudo-table, an
    escaped pipe, an indented code block, a legally indented row.

CARRIER: constructed fixtures (decision 0047 rung R1). There is no `perl -pi -e` to
mis-type, so `negative_control.sh`'s `exit 9` -- *the experiment did not run* -- cannot
occur here; the fixture either is what this file says it is or the diff shows it.

THE LOAD-BEARING HALF IS THE BASELINE COMPARISON, not the fixture table. A control that
only exercises the repaired parser proves the parser self-consistent, never that the
repair mattered. So every fixture is ALSO run against the probe as it stood at the PINNED
`BASELINE_REV` -- not at `HEAD`, which becomes the repaired parser the moment the repair
commits and turns this whole leg into the parser agreeing with itself (`.10c1a`; it did,
and reported 7 failures that were all its own). The baseline's behaviour is declared per
row, and the declarations carry the real content:
the baseline must CRY WOLF where the repair is silent (rows B, C, the live subject), must
still fire where coverage had to be preserved (rows D, H), and is measured SILENTLY WRONG
on row E, where it absorbs an orphan row as a real data row. That last one is not a
cry-wolf being fixed; it is a miss being closed, and it is the reason the rescoping adds a
floor rather than only narrowing one.

Row M is the anti-vacuity leg for the whole exercise: the repair must change the FLOOR and
no measured figure. It re-runs both parsers over the same real revision and requires the
full `--json` products to be byte-identical.

Deterministic; reads the repository and git; mutates nothing outside `.cache/scratch/`.
"""

from __future__ import annotations

import hashlib
import importlib.util
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCRIPTS = os.path.join(ROOT, "scripts")
SANDBOX = os.path.join(ROOT, ".cache", "scratch", "control_task_tree_index_probe")
PROBE = "scripts/task_tree_index_recoverability_probe.py"
# THE BASELINE IS A PINNED REVISION, NOT `HEAD`, AND THAT IS THE WHOLE OF `.10c1a`.
# The first form resolved it as `git show HEAD:`, which was correct for exactly as long as
# the repair sat unstaged and self-referential from the instant it committed: `HEAD` then
# carries the REPAIRED parser, every "baseline FIRES" row observes silent, and the control
# reports 7 of 14 failures that are all its own. The repaired column stayed correct in all
# 14 rows, so the instrument under test was fine and the control had inverted -- which is
# the more dangerous shape, because a red control invites re-litigating a sound repair.
#
# A pin is this repository's settled answer for a measurement that must outlive its
# subject: `.10a` pins `--subject-rev cb39d71`, `.10b` pins `8928e05`. It is deliberately a
# CONSTANT rather than a cleverer derivation -- "the commit before this leaf", computed at
# runtime, is the same moving target one indirection further away.
BASELINE_REV = "70c75b0"  # the last commit carrying the UNREPAIRED parser (before .10c1)
# The revision the probe was last green on under the OLD parser, and the one .10b pinned
# its post-seal retrieval leg to. Row M needs a revision BOTH parsers read identically.
INVARIANCE_REV = "8928e05"

HEADING = "## Active Task Trees"
HEADER = "| Tree | Status | Roadmap lane | Current frontier | File |"
SEP = "| --- | --- | --- | --- | --- |"


def row(tree: str, frontier: str = "next leaf") -> str:
    return "| `%s` | `active` | lane | %s | [x](tasks/%s.md) |" % (tree, frontier, tree)


TWO_ROWS = [HEADER, SEP, row("ALPHA"), row("BETA")]


def fixture(*blocks: object) -> str:
    out: list[str] = []
    for b in blocks:
        out.extend(b if isinstance(b, list) else [b])
    return "\n".join([HEADING, ""] + out + ["", "## Next Section", ""])


PROSE = [
    "**This table holds OPEN trees only** — one row per tree, one frontier. A row leaves",
    "when its tree reaches a terminal status (`done` / `closed`).",
]
FENCED = ["```bash", "for f in docs/tasks/*.md; do", "| not a row, it is inside a fence |", "done", "```"]

# name, fixture text, expected rows under the REPAIRED parser, expected floor under the
# REPAIRED parser, expected floor under the HEAD BASELINE, what the row proves.
CASES: list[tuple[str, str, int, bool, bool, str]] = [
    ("A plain table",
     fixture(TWO_ROWS), 2, False, False,
     "the ordinary case parses under both parsers — the control is not stuck on"),
    ("B prose above the table",
     fixture(PROSE, "", TWO_ROWS), 2, False, True,
     "THE MEASURED DEFECT: .10b's step-5 note. Repaired silent, baseline cries wolf"),
    ("C fenced pseudo-table above the table",
     fixture(FENCED, "", TWO_ROWS), 2, False, True,
     "a pipe inside a fence is an example; the fence mask is load-bearing, not habit"),
    ("D malformed row INSIDE the table",
     fixture([HEADER, SEP, row("ALPHA"), "| `BETA` | `active` | lane | short |"]), 1, True, True,
     "COVERAGE NOT TRADED AWAY: the row the floor exists for still fires"),
    ("E orphan row AFTER the table ended",
     fixture(TWO_ROWS, "", row("GAMMA")), 2, True, False,
     "A MISS CLOSED, not a cry-wolf fixed: the baseline absorbs it as a real data row"),
    ("F escaped pipe inside a cell",
     fixture([HEADER, SEP, row("ALPHA", r"a \| b")]), 1, False, False,
     "an escaped pipe does not split a cell — TABLE-RENDER-FIDELITY's own rule"),
    ("G table with no data rows",
     fixture([HEADER, SEP]), 0, False, False,
     "silent here BY DESIGN: emptiness is the caller's row floor, not a parse defect"),
    ("H no heading at all",
     "# Some other document\n\nnothing here\n", 0, True, True,
     "the heading floor is untouched by the rescoping"),
    ("I 4-space-indented pipe line after the table",
     fixture(TWO_ROWS, "", "    | indented four spaces = code block |"), 2, False, True,
     "4+ spaces is an indented code block, so it is not an orphan row"),
    ("J row indented by two spaces inside the table",
     fixture([HEADER, SEP, row("ALPHA"), "  " + row("BETA")]), 2, False, True,
     "<=3 spaces is still a row; the indent rule must not drop legal content"),
    ("K §9 delete-the-subject: table removed, prose kept",
     fixture(PROSE), 0, False, True,
     "DELETE THE SUBJECT AND RE-RUN: reports 0 rows for the caller's floor, not a quiet pass"),
]


def load(name: str, path: str):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:  # pragma: no cover - defensive
        die("cannot load %s from %s" % (name, path))
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


def die(msg: str) -> None:
    print("control: FATAL %s" % msg, file=sys.stderr)
    raise SystemExit(2)


def git(*args: str) -> str:
    r = subprocess.run(("git",) + args, cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        die("git %s failed: %s" % (" ".join(args), r.stderr.strip()))
    return r.stdout


def main() -> int:
    os.makedirs(SANDBOX, exist_ok=True)
    sys.path.insert(0, SCRIPTS)

    # A MISSING OR UNRESOLVABLE BASELINE IS A HARD FAILURE, NEVER A SKIP — the same choice
    # verify_changes_archive.sh makes when no digest tool is present, and check_workflow_
    # parse.sh when no YAML parser is. A control that degrades to "the repaired parser
    # agrees with itself" proves the weaker half only, and a PIN can rot in a way a `HEAD`
    # reference cannot: rebase it away, or shallow-clone past it, and the locator stops
    # resolving. `git()` dies by name on a nonzero exit, so that path is loud rather than
    # silent — but say so here, because the failure arrives long after this line is written.
    baseline_path = os.path.join(SANDBOX, "baseline_probe.py")
    with open(baseline_path, "w", encoding="utf-8") as fh:
        fh.write(git("show", "%s:%s" % (BASELINE_REV, PROBE)))

    new = load("probe_repaired", os.path.join(ROOT, PROBE))
    old = load("probe_baseline", baseline_path)

    results: list[tuple[bool, str]] = []

    def check(name: str, ok: bool, detail: str) -> None:
        results.append((ok, "%-46s %s" % (name, detail)))

    for name, text, want_rows, want_fires, want_base_fires, proves in CASES:
        rows, unparsed = new.parse_rows(text)
        _, base_unparsed = old.parse_rows(text)
        got_fires, got_base = bool(unparsed), bool(base_unparsed)
        ok = len(rows) == want_rows and got_fires == want_fires and got_base == want_base_fires
        check(
            name,
            ok,
            "rows %d (want %d) · repaired %s (want %s) · baseline %s (want %s) — %s"
            % (
                len(rows), want_rows,
                "FIRES" if got_fires else "silent", "FIRES" if want_fires else "silent",
                "FIRES" if got_base else "silent", "FIRES" if want_base_fires else "silent",
                proves,
            ),
        )

    # L — the real subject, which is what the repair was written for. Replays the measured
    # defect the way control_workflow_parse.sh replays its real 2026-06-21 line: if this
    # row stops discriminating, the gate has stopped protecting what it was written for.
    with open(os.path.join(ROOT, "docs", "TASK_TREE.md"), encoding="utf-8") as fh:
        subject = fh.read()
    live_rows, live_unparsed = new.parse_rows(subject)
    _, live_base = old.parse_rows(subject)
    check(
        "L live docs/TASK_TREE.md",
        bool(live_rows) and not live_unparsed and bool(live_base),
        "rows %d · repaired %s · baseline FIRES on %d line(s) — the measured defect, replayed"
        % (len(live_rows), "silent" if not live_unparsed else "FIRES", len(live_base)),
    )

    # M, N — ANTI-VACUITY FOR THE WHOLE EXERCISE: the repair must move the FLOOR and no
    # measured figure. Compared at the level of parse_rows' full product rather than through
    # the CLI, deliberately and for two reasons. It is STRONGER -- every per-row field is in
    # the digest, where the printed report aggregates them -- and it is HONEST, because the
    # baseline module's own ROOT is derived from `__file__`, which this control chose when it
    # wrote the file into a sandbox. Running it as a subprocess would measure that choice.
    # Everything downstream of parse_rows (the three corpora, the subtraction, the anatomy)
    # is untouched by the repair, so the parser's output IS the surface of the claim.
    def product(rows: list[dict]) -> str:
        return hashlib.sha256(
            "\n".join(
                "\t".join((
                    r["tree"], r["status"], str(r["closed"]), str(r["bytes"]),
                    str(r["frontier_bytes"]), str(r["file_target"]),
                    ",".join(sorted(r["words"])), r["row_text"],
                ))
                for r in sorted(rows, key=lambda x: x["tree"])
            ).encode()
        ).hexdigest()

    # ROW M — measurement invariance, on a corpus BOTH parsers understand.
    # A five-cell revision replayed through `git show`: the repaired parser must
    # reproduce the baseline's per-row product exactly, so the parser repair is proved
    # to have moved the FLOOR and no figure.
    text = git("show", "%s:docs/TASK_TREE.md" % INVARIANCE_REV)
    new_rows, new_floor = new.parse_rows(text)
    old_rows, old_floor = old.parse_rows(text)
    a, b = product(new_rows), product(old_rows)
    check(
        "M measurement invariance — pre-seal %s (both parsers green)" % INVARIANCE_REV,
        a == b and bool(new_rows),
        "%d rows, product %s == %s · floors %d→%d — the repair moved the floor, not a figure"
        % (len(new_rows), a[:16], b[:16], len(old_floor), len(new_floor)),
    )

    # ROW N — REWRITTEN AT `-2.27`, AND THE REWRITE IS THE POINT.
    #
    # N used to assert the SAME invariance on the live worktree. That premise died when
    # `-2.27` (decision 0069) removed three cells from the table: the subject changed
    # shape, so the baseline parser reaches ZERO rows there and the two products cannot
    # agree. The row was FAILING for a correct reason — which is `-2.26`'s lesson exactly:
    # a row written against a defect expires with the defect, and a row written against a
    # SHAPE expires when the shape moves. Left alone it would have been "fixed" by
    # deleting it, taking real coverage with it.
    #
    # What survives the shape change is the claim worth asserting: the repaired parser
    # reaches EVERY row the live table declares, while the baseline parser reaches none —
    # a discontinuity that is expected, stated, and would otherwise look like silent data
    # loss. Both halves are floored, and the expected count is DERIVED from the file
    # rather than pinned, so a table that gains or loses trees cannot make this stale.
    # SCOPED TO THE SECTION, not the file: docs/TASK_TREE.md carries other tables whose
    # rows also open with "| `" (the Status Vocabulary table is one), and counting those
    # made this row read 29 declared against 20 reached on its first run — a floor firing
    # on correct input, which carries no information (the .10c1 lesson, one table over).
    lines_ = subject.splitlines()
    lo = next(i for i, l in enumerate(lines_) if l.startswith("## Active Task Trees"))
    hi = next(i for i in range(lo + 1, len(lines_)) if lines_[i].startswith("## "))
    declared = sum(
        1 for line in lines_[lo:hi]
        if line.startswith("| `") and not set(line.split("|")[1].strip()) <= set("- :")
    )
    new_rows, _ = new.parse_rows(subject)
    old_rows, _ = old.parse_rows(subject)
    check(
        "N shape change — repaired reaches every row, baseline reaches none",
        len(new_rows) == declared and declared > 0 and not old_rows,
        "%d of %d declared rows reached by the repaired parser, %d by the baseline — "
        "the -2.27 two-cell shape is out of the baseline's reach BY CONSTRUCTION, not by loss"
        % (len(new_rows), declared, len(old_rows)),
    )

    failed = 0
    for ok, line in results:
        print("%s  %s" % ("PASS" if ok else "FAIL", line))
        failed += 0 if ok else 1
    print("\n%d rows, %d failed" % (len(results), failed))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
