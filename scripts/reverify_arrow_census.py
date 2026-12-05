#!/usr/bin/env python3
"""Every `reverify:` whose command region carries a PROSE ARROW the shell reads as a REDIRECT.

`REVERIFY-EXECUTABILITY.9` found this by running a field, not by reading one: `0046`'s
published command left an empty file named `expect` in the repository root. `bash` tokenizes
`->` as the word `-` followed by the redirection operator `>`, so a field written to *show* a
reader what to expect instead **writes a file into their working directory** — and then exits
on the status of whatever ran last, which is routinely `0`. **The failure mode looks exactly
like success.**

WHY THIS IS A CENSUS AND NOT A GATE. Nothing can watch this class: the file a published field
creates is untracked, made and deleted between two commits, so no pre-commit check ever sees a
tree containing it — [`0054`](../docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md)
§(d)'s structural ground, and `TOOLBOX.md` §9's *nothing will catch this for you*. What an
instrument CAN do is make the population re-derivable instead of recalled, which is what
`.11`'s acceptance asks for: a reading and a repair, never a detector.

THE PREDICATE IS THE SHELL'S, NOT A REGEX OVER THE LINE. A `->` inside quotes is a literal, a
`\\>` is escaped, and a `->` after the field's trailing `#` is **correct prose in a comment** and
must not be counted. All three questions are *"what quoting region is this index in?"*, which
`scripts/reverify_field.py` already answers for every consumer in this repository — so this
census reads that primitive rather than minting a second tokenizer (`0033`).

  * default — the live corpus.
  * `--rev REV` — the same corpus at a git revision, so a historical population is
    RE-DERIVED rather than carried in prose. `.11` was registered against a figure measured
    at `107bf58`; this is how that figure is checked instead of believed.
  * `--self-test` — the floors.

FOUR OUTCOMES, NEVER TWO: `0` the census ran, `2` the instrument could not look (no corpus, no
such revision). A field carrying an arrow is a **finding to read**, never a nonzero exit — a
census that failed whenever it found something would be unrunnable on the day it is needed.

Usage:
    python3 scripts/reverify_arrow_census.py
    python3 scripts/reverify_arrow_census.py --rev 107bf58
    python3 scripts/reverify_arrow_census.py --self-test
"""

from __future__ import annotations

import importlib.util
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

_spec = importlib.util.spec_from_file_location(
    "reverify_field", os.path.join(ROOT, "scripts", "reverify_field.py"))
rf = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(rf)

EXIT_OK, EXIT_CANNOT_RUN = 0, 2


def arrow_indices(region: str) -> list[int]:
    """Index of every bare `->` — the `-` position, so the caller can quote around it.

    A `>` counts only when it and the `-` before it are both **unquoted and unescaped**,
    which is exactly when `bash` will treat the `>` as a redirection operator.
    """
    chars = list(rf.scan(region))
    bare = {i for i, _c, state, esc in chars if state == "bare" and not esc}
    return [i - 1 for i, c, _s, _e in chars
            if c == ">" and i in bare and i - 1 in bare and region[i - 1] == "-"]


def parses(region: str) -> bool:
    """Whether `bash` gets far enough to ACT on the arrow.

    A field that fails to parse earlier is shielded: its arrow is latent, and repairing the
    parse error UNMASKS it. Reporting the two together is what let `.4b` say which repair
    would create a live redirect and which would not.
    """
    return subprocess.run(["bash", "-n", "-c", region],
                          capture_output=True, text=True).returncode == 0


def corpus_at(rev: str | None) -> list[tuple[str, str]]:
    """`(path, reverify-value)` for every fact card, live or at a revision."""
    if rev is None:
        return [(p, rf.field(fm, "reverify")) for p, fm in rf.cards()]

    listing = subprocess.run(["git", "-C", ROOT, "ls-tree", "-r", "--name-only", rev],
                             capture_output=True, text=True)
    if listing.returncode != 0:
        raise SystemExit(f"arrow-census: CANNOT RUN: no such revision {rev!r} — "
                         f"{listing.stderr.strip()[:160]}")
    out = []
    for path in listing.stdout.splitlines():
        if not path.endswith(".md") or not any(
                path.startswith(d + "/") for d in rf.SCAN_DIRS):
            continue
        blob = subprocess.run(["git", "-C", ROOT, "show", f"{rev}:{path}"],
                              capture_output=True, text=True)
        if blob.returncode != 0:
            continue
        m = rf.FRONT_MATTER_RE.match(blob.stdout)
        if not m or not rf.field(m.group(1), "answers"):
            continue
        out.append((path, rf.field(m.group(1), "reverify")))
    return out


def census(rev: str | None) -> int:
    corpus = corpus_at(rev)
    fields = [(p, v) for p, v in corpus if v]

    # THE FLOOR. An empty corpus reports a comfortable `0 arrows` from a denominator of
    # nothing, which is the failure `0055` §(c) names. The denominator is asserted.
    if not fields:
        raise SystemExit("arrow-census: CANNOT RUN: no card carries a `reverify:` — the "
                         "extractor matched nothing, which is an instrument fault and not "
                         "a clean corpus.")

    where = rev or "the working tree"
    hits = []
    for path, value in fields:
        region = rf.command_region(value)
        marks = arrow_indices(region)
        if marks:
            hits.append((path, region, marks, parses(region)))

    firing = [h for h in hits if h[3]]
    print(f"arrow-census: {where}: {len(corpus)} card(s), {len(fields)} with a `reverify:`")
    print(f"arrow-census: {len(hits)} field(s) carry a bare '->' in the COMMAND REGION; "
          f"{len(firing)} of them parse, so {len(firing)} fire today")
    for path, region, marks, ok in hits:
        print(f"  {'FIRES ' if ok else 'masked'}  {path}  {len(marks)} arrow(s)")
        for m in marks:
            print(f"            ...{region[max(0, m - 50):m + 30]}")
    if not hits:
        print("  (none)")
    # A masked field is not a repaired one — its arrow becomes live the moment the parse
    # error in front of it is fixed, which is why `.4b` had to report the two separately.
    print("arrow-census: 'masked' means a parse error SHIELDS the arrow, never that it is "
          "gone — repairing that error makes it fire.")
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

    row("S1 a bare arrow is found", arrow_indices("echo a  ->  b") != [])

    # S2 — THE ROW THAT KEEPS THE CENSUS FROM CRYING WOLF. A quoted or escaped arrow is a
    # literal the shell never acts on, and counting one would put a correct field on the
    # worklist. Both quoting forms and the backslash are checked, because they are three
    # different branches of the tokenizer.
    row("S2 a quoted or escaped arrow is NOT counted",
        arrow_indices("echo 'a -> b'") == []
        and arrow_indices('echo "a -> b"') == []
        and arrow_indices("echo a -\\> b") == [])

    # S3 — a REAL redirect is not this class. `> f` writes deliberately; `-> f` does it by
    # accident. Conflating them would flag every field that legitimately captures output.
    row("S3 an ordinary redirect is not an arrow",
        arrow_indices("cmd > .cache/scratch/out.txt") == []
        and arrow_indices("cmd 2>&1") == [])

    # S4 — the region matters more than the line. An arrow behind the trailing `#` is prose
    # in a comment and is CORRECT; if the census read whole fields it would report every
    # repaired field as still broken, which is the opposite of its purpose.
    row("S4 an arrow in the trailing COMMENT is not in the command region",
        arrow_indices(rf.command_region("cmd; echo x   # a -> b")) == []
        and arrow_indices(rf.command_region("cmd -> b   # note")) != [])

    # S5 — the parse leg must discriminate, or 'masked' is a constant.
    row("S5 the parse leg tells a parsable region from a broken one",
        parses("echo ok") and not parses("echo 'unterminated"))

    # S6 — the live corpus is reachable and non-empty: the denominator this census divides
    # by has to be real before any count it prints means anything.
    live = [v for _p, v in corpus_at(None) if v]
    row("S6 the live corpus is reachable and non-empty", len(live) > 0,
        f"{len(live)} field(s) with a reverify:")

    print(f"arrow-census --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_CANNOT_RUN


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    rev = None
    if "--rev" in sys.argv:
        i = sys.argv.index("--rev")
        if i + 1 >= len(sys.argv):
            raise SystemExit("arrow-census: CANNOT RUN: --rev needs a revision")
        rev = sys.argv[i + 1]
    return census(rev)


if __name__ == "__main__":
    sys.exit(main())
