#!/usr/bin/env python3
"""markdown_table_continuity_census.py — find table rows that are NOT in a table.

WHAT IT MEASURES, and why it is not `check_markdown_tables.sh`'s question.
`TABLE-RENDER-FIDELITY` asks whether a row **over-splits past its header** — a
row that IS in a table, carrying cells the renderer then drops. This census asks
the prior question: **is the row in a table at all?**

A GFM table is a header row, a delimiter row, then rows — and it ENDS at the
first line that is not a row. A blank line ends it; so does any other block. A
`| … |` line after that end is not a row at all: it renders as a literal
paragraph with the pipes visible, or — if the block it follows is a blockquote
paragraph — it is absorbed into the blockquote as a LAZY CONTINUATION line, so
the text lands inside a quote it was never meant to be in. `mdbook build` and
GitHub both exit clean on either.

Both shapes are silent in exactly the way this repository keeps re-learning: the
SOURCE still looks like a table, so every reader who greps the file (and every
check that greps the file — `ENUMERATION-PARITY` reads `^| \\`ID\\` |` and is
satisfied) sees ten rows, while the rendered page the owner reviews shows five.

OUTPUT is a per-file list of orphaned rows with the byte count each one is
carrying, plus totals. Exit status is INSTRUMENT health, never repository
compliance (`TOOLBOX.md` §10's rule): 0 when the scan ran, 1 when it could not.

DELIBERATE LIMITS, stated rather than discovered later:
  * fenced code blocks are masked — a `| a | b |` inside ``` is an example;
  * a line indented 4+ spaces is an indented code block, not a row;
  * a row inside a blockquote (`> | a | b |`) is OUT of scope. Supporting it
    means re-implementing lazy-continuation stripping, and this census exists to
    find rows that ESCAPED their table, not to model quoted ones. Measured at
    registration: zero `>`-prefixed table rows exist in the tree, so the limit
    costs nothing today and is recorded so it is not mistaken for coverage.
"""

from __future__ import annotations

import re
import subprocess
import sys

DELIM = re.compile(r"^\|[\s:|-]+\|$")


def tracked_markdown() -> list[str]:
    out = subprocess.run(
        ["git", "ls-files", "*.md"], capture_output=True, text=True, check=True
    ).stdout
    return [p for p in out.split("\n") if p]


def fence_mask(lines: list[str]) -> list[bool]:
    """True where the line lies inside a fenced code block (the fence rows too)."""
    mask = [False] * len(lines)
    inside = False
    for i, raw in enumerate(lines):
        if re.match(r"^\s{0,3}(```|~~~)", raw):
            mask[i] = True
            inside = not inside
            continue
        mask[i] = inside
    return mask


def is_row(raw: str, fenced: bool) -> bool:
    if fenced:
        return False
    if raw[:4] == "    ":  # an indented code block is not a table
        return False
    return raw.strip().startswith("|")


def scan(path: str) -> tuple[list[tuple[int, int, str]], int, int]:
    """Return (orphans, n_tables, n_rows_in_tables) for one file."""
    try:
        lines = open(path, encoding="utf-8").read().split("\n")
    except (OSError, UnicodeDecodeError):
        return ([], 0, 0)

    mask = fence_mask(lines)
    in_table = [False] * len(lines)
    n_tables = 0

    i = 0
    while i < len(lines) - 1:
        if is_row(lines[i], mask[i]) and DELIM.match(lines[i + 1].strip()):
            n_tables += 1
            j = i
            while j < len(lines) and is_row(lines[j], mask[j]):
                in_table[j] = True
                j += 1
            i = j
            continue
        i += 1

    orphans = [
        (k + 1, len(lines[k]), lines[k].strip()[:72])
        for k in range(len(lines))
        if is_row(lines[k], mask[k]) and not in_table[k]
    ]
    return (orphans, n_tables, sum(in_table))


def main() -> int:
    files = tracked_markdown()
    if not files:
        print("census: no tracked *.md found — treat as a broken scan, not a clean tree.",
              file=sys.stderr)
        return 1

    total_orphans = 0
    total_bytes = 0
    total_tables = 0
    total_rows = 0
    per_file: list[tuple[str, list[tuple[int, int, str]]]] = []

    for f in files:
        orphans, n_tables, n_rows = scan(f)
        total_tables += n_tables
        total_rows += n_rows
        if orphans:
            per_file.append((f, orphans))
            total_orphans += len(orphans)
            total_bytes += sum(o[1] for o in orphans)

    for f, orphans in sorted(per_file, key=lambda p: -len(p[1])):
        print(f"{f}  ({len(orphans)} orphaned row(s))")
        for line_no, nbytes, text in orphans:
            print(f"    {f}:{line_no}  {nbytes:>6} B  {text}")

    print()
    print(f"scanned      : {len(files)} tracked *.md")
    print(f"tables       : {total_tables} ({total_rows} rows genuinely inside one)")
    print(f"ORPHANED ROWS: {total_orphans} in {len(per_file)} file(s), "
          f"carrying {total_bytes} bytes that reach no table")
    return 0


if __name__ == "__main__":
    sys.exit(main())
