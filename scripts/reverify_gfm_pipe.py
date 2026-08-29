#!/usr/bin/env python3
"""The producer for `docs/knowledge/gfm-table-unescaped-pipe-drops-content.md`.

WHY THIS IS A FILE AND NOT A `reverify:` LINE. That card's field was **prose end to end** —
*"Put a 3-column table in a scratch mdbook … run mdbook build, and count rendered `<td>`
cells"* — an instruction, never a command. Pasted, `bash` runs `Put` and then reads `<td>`
as a **redirect from a file named `td`**, which is how `REVERIFY-EXECUTABILITY.15` found it:
`bash: line 1: td: No such file or directory`. It had been invisible until that leaf
repaired `strip_outer_quotes`, because the YAML single-quote wrapper collapsed the whole
field into one word, and one word parses.

**AND THE INSTRUCTION WOULD NOT HAVE PROVED THE CLAIM EVEN IF SOMEONE HAD FOLLOWED IT.**
Measured here: with a 3-column header, the unescaped row and the escaped row **both render
exactly 3 `<td>`**. GFM splits the row into four cells and then *ignores* the excess, so the
count is identical in both directions and only the **content** differs — the escaped row
keeps its link, the unescaped one has silently lost it. A test keyed on the `<td>` count
passes in both directions and discriminates nothing, which is the vacuity
`DOCTRINE_ENFORCEMENT.md` §9 names. This producer keys on the **dropped cell**.

  * leg 1 — an unescaped `|` inside a code span DROPS the trailing cell from the HTML.
  * leg 2 — the same row written `\\|` KEEPS it, and renders a literal pipe in the code span.

Leg 2 is not decoration: it is leg 1's control. Without it a renderer that dropped *every*
trailing cell — or one that rendered nothing at all — would satisfy leg 1 and the card would
be "confirmed" by a broken build.

FOUR OUTCOMES, NEVER TWO: `0` both legs held; `1` a leg's claim is false; `2` the instrument
could not run — no `mdbook`, or a build that produced no HTML. The fixture is constructed
from nothing (`0047` rung R1) under `.cache/scratch/` (`0031`, repo-relative, on the
repository volume) and is rebuilt on every run, so a stale artifact cannot be read as a pass.

Usage:
    python3 scripts/reverify_gfm_pipe.py
    python3 scripts/reverify_gfm_pipe.py --self-test
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SANDBOX = os.path.join(ROOT, ".cache", "scratch", "gfm-pipe-probe")

EXIT_OK, EXIT_FALSE, EXIT_CANNOT_RUN = 0, 1, 2

CHAPTER = """# C

| h1 | h2 | h3 |
| --- | --- | --- |
| b1 | see `x | y` here | [LINKB](y.md) |
| c1 | see `x \\| y` here | [LINKC](z.md) |
"""


def build() -> str:
    """Construct the fixture and render it; return the HTML. Refuses rather than guessing."""
    if shutil.which("mdbook") is None:
        raise SystemExit("gfm-pipe: CANNOT RUN: no `mdbook` on PATH — install it or run "
                         "`scripts/book_gate.sh --print-mdbook`. This is exit 2 and NOT a "
                         "failed claim.")
    shutil.rmtree(SANDBOX, ignore_errors=True)
    os.makedirs(os.path.join(SANDBOX, "src"), exist_ok=True)
    with open(os.path.join(SANDBOX, "book.toml"), "w", encoding="utf-8") as fh:
        fh.write('[book]\ntitle = "gfm-pipe-probe"\n')
    with open(os.path.join(SANDBOX, "src", "SUMMARY.md"), "w", encoding="utf-8") as fh:
        fh.write("# Summary\n\n- [C](chapter.md)\n")
    with open(os.path.join(SANDBOX, "src", "chapter.md"), "w", encoding="utf-8") as fh:
        fh.write(CHAPTER)

    r = subprocess.run(["mdbook", "build", "."], cwd=SANDBOX,
                       capture_output=True, text=True)
    out = os.path.join(SANDBOX, "book", "chapter.html")
    if r.returncode != 0 or not os.path.exists(out):
        raise SystemExit(f"gfm-pipe: CANNOT RUN: mdbook exited {r.returncode} and produced "
                         f"no chapter.html: {r.stderr.strip()[:200]}")
    with open(out, encoding="utf-8") as fh:
        html = fh.read()
    # THE FLOOR. An empty or table-less render would satisfy "LINKB is absent" for a reason
    # that has nothing to do with the claim — the `0055` §(c) shape, where a predicate that
    # matched nothing reports the comfortable answer.
    if "<td>" not in html or "h1" not in html:
        raise SystemExit("gfm-pipe: CANNOT RUN: the render contains no table — the fixture "
                         "or the renderer is broken, and an absent cell would prove nothing.")
    return html


def cells(html: str) -> list[list[str]]:
    return [re.findall(r"<td>(.*?)</td>", row, re.S)
            for row in re.findall(r"<tr>(.*?)</tr>", html, re.S)
            if "<td>" in row]


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()

    html = build()
    rows = cells(html)
    bad = 0

    dropped = "LINKB" not in html
    kept = "LINKC" in html
    print(f"leg1 {'ok' if dropped else 'BREACH'}: an unescaped `|` in a code span "
          f"{'DROPS' if dropped else 'does NOT drop'} the trailing cell "
          f"(LINKB in HTML: {'LINKB' in html})")
    if not dropped:
        bad += 1
    print(f"leg2 {'ok' if kept else 'BREACH'}: written `\\|` the row KEEPS it "
          f"(LINKC in HTML: {kept})")
    if not kept:
        bad += 1

    # THE PART THE CARD'S OWN INSTRUCTION GOT WRONG, printed rather than left implicit.
    counts = [len(r) for r in rows]
    print(f"note: both rows render {counts} `<td>` — the COUNT does not discriminate, which "
          "is why this producer keys on the dropped CELL and not on the cell count.")
    return EXIT_OK if bad == 0 else EXIT_FALSE


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:62s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    html = build()
    rows = cells(html)

    row("S1 the fixture renders a table with two data rows", len(rows) == 2,
        f"rows={len(rows)}")

    # S2 — THE ROW THAT MAKES THE CLAIM FALSIFIABLE. The two directions must DIFFER; if the
    # renderer dropped both links, leg 1 would pass while proving nothing.
    row("S2 the two directions differ (leg 2 is leg 1's control)",
        ("LINKB" in html) != ("LINKC" in html),
        f"LINKB={'LINKB' in html} LINKC={'LINKC' in html}")

    # S3 — the measured reason the card's own instruction was not a test.
    row("S3 the `<td>` COUNT is identical in both directions",
        len(rows) == 2 and rows[0] and len(rows[0]) == len(rows[1]),
        f"counts={[len(r) for r in rows]}")

    # S4 — the escaped cell really renders a literal pipe, or "kept the cell" would be true
    # for a row that lost the pipe instead of the link.
    row("S4 the escaped cell renders a LITERAL pipe inside the code span",
        any("|" in c and "<code>" in c for c in (rows[1] if len(rows) > 1 else [])),
        (rows[1][1].strip()[:48] if len(rows) > 1 and len(rows[1]) > 1 else ""))

    print(f"gfm-pipe --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_CANNOT_RUN


if __name__ == "__main__":
    sys.exit(main())
