#!/usr/bin/env python3
"""The shared primitive the three `reverify:` instruments were each getting wrong separately.

WHY THIS FILE EXISTS. `scripts/reverify_expectation_census.py` and
`scripts/reverify_paste_fidelity_census.py` both had to answer *"where does this field's
trailing comment begin?"*, and both answered it with `split("#", 1)` — the first `#`
anywhere in the line. **That is not the shell's rule**, and the difference is not
academic: a `#` inside `sed 's/x/#/'`, inside a quoted regex, or inside a `$'...'`
literal is **not** a comment, while a `\\#` is not one either.

Measured on the live corpus at `REVERIFY-EXECUTABILITY.7`: the naive split disagrees with
the shell on **8 of 158** fields — 4 where it invents a comment region that does not
exist, and 4 where it puts the boundary in the wrong place. Both instruments published
numbers computed through it.

THE RULE, as `bash` actually applies it: `#` begins a comment only when it is **unquoted,
unescaped, and at the start of a word** — that is, at the start of the line or preceded by
whitespace or one of `; | & (`. Everything else is a literal `#`.

`--self-test` validates the model **against `bash` itself** rather than against its author:
each row is a constructed line with a sentinel appended, and the model's verdict must match
whether `bash` actually executes the sentinel. A model checked only against the intuition
that produced it is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

Exit status is INSTRUMENT health: `0` it ran, `2` a row failed.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCAN_DIRS = ["docs/knowledge", "docs/decisions"]

FRONT_MATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
WORD_START = " \t\n;|&("


def field(front_matter: str, key: str) -> str:
    m = re.search(rf"^{key}:\s*(.*?)(?=^\S|\Z)", front_matter, re.S | re.M)
    return m.group(1).strip() if m else ""


def cards() -> list[tuple[str, str]]:
    """Every fact card: a `.md` under the scan dirs with a non-empty `answers:`."""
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


def strip_outer_quotes(value: str) -> str:
    """The ONE transformation every consumer in this repository performs — no more."""
    s = value
    if s.startswith('"'):
        s = s[1:]
    if s.endswith('"'):
        s = s[:-1]
    return s


def comment_start(line: str) -> int | None:
    """Index of the `#` that begins the shell comment, or None — the shell's rule, not a
    substring search."""
    i, n = 0, len(line)
    single = double = False
    prev = ""
    while i < n:
        c = line[i]
        if c == "\\" and not single:
            i += 2
            prev = "x"
            continue
        if c == "'" and not double:
            single = not single
            i += 1
            prev = "'"
            continue
        if c == '"' and not single:
            double = not double
            i += 1
            prev = '"'
            continue
        if c == "#" and not single and not double and (prev == "" or prev in WORD_START):
            return i
        prev = c
        i += 1
    return None


def annotation(reverify: str) -> str | None:
    """The trailing comment region of a `reverify:` field, or None if it has none."""
    k = comment_start(strip_outer_quotes(reverify))
    return None if k is None else strip_outer_quotes(reverify)[k:]


def command_region(reverify: str) -> str:
    """The part the shell actually executes."""
    s = strip_outer_quotes(reverify)
    k = comment_start(s)
    return s if k is None else s[:k]


# (line-without-sentinel, expected comment index or None, what the row is for)
#
# THE DECLARED INDICES ARE NOT THE AUTHORITY AND MUST NOT BE READ AS ONE. Two of them were
# HAND-COUNTED WRONG on the first run of this file (off by one, in the column), and the rows
# went red while `bash` and the model agreed with each other — which is exactly the outcome
# that makes the bash leg load-bearing. The index is a readability aid; the sentinel is the
# experiment.
_ROWS = [
    ("echo A", None, "no hash at all"),
    ("echo A   # note", 9, "an ordinary trailing comment"),
    ("echo '#not a comment'", None, "a hash inside SINGLE quotes"),
    ('echo "#not a comment"', None, "a hash inside DOUBLE quotes"),
    ("echo \\#literal", None, "a BACKSLASH-escaped hash"),
    ("echo a#b", None, "a hash mid-word is not a comment"),
    ("sed -n 's/x/#/p' /dev/null   # real", 29, "a hash in a quoted sed script, then a real one"),
    ("echo A;# note", 7, "a hash right after a semicolon IS a word start"),
    ("echo '#' \"#\"   # real", 15, "quoted hashes first, then the real comment"),
    ("echo A | grep -c . # note", 19, "after a pipe stage"),
]


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:62s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # Every row is checked TWICE: the model's index against the declared one, and the
    # model's VERDICT against what bash actually does with a sentinel appended.
    for line, want, why in _ROWS:
        got = comment_start(line)
        probe = line + "; echo SENTINEL"
        out = subprocess.run(["bash", "-c", probe], capture_output=True, text=True)
        bash_ran_tail = "SENTINEL" in out.stdout
        model_ran_tail = got is None          # a comment would swallow the sentinel
        row(f"{why}", got == want and bash_ran_tail == model_ran_tail,
            f"model={got} declared={want} bash-ran-tail={bash_ran_tail}")

    live = cards()
    row("the live corpus parses and is not empty", len(live) >= 100, f"{len(live)} cards")

    # The disagreement this module exists for must be non-zero on the live corpus, or the
    # module is solving a problem that is not there and the claim at .7 is wrong.
    naive_ne = 0
    for _, fm in live:
        rv = field(fm, "reverify")
        if not rv:
            continue
        s = strip_outer_quotes(rv)
        if comment_start(s) != (s.find("#") if "#" in s else None):
            naive_ne += 1
    row("the naive first-# split really does disagree on the live corpus", naive_ne > 0,
        f"{naive_ne} field(s)")

    print(f"reverify_field --self-test: {passed} passed, {failed} failed")
    return 0 if failed == 0 else 2


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else
             (print(__doc__) or 0))
