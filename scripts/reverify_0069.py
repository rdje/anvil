#!/usr/bin/env python3
"""The `reverify:` leg of decision `0069` — a standard and a view under one cap.

WHY THIS IS A SCRIPT AND NOT A ONE-LINER IN THE FRONT MATTER — `scripts/reverify_0054.sh`'s
reason, reached by a worse road. `0069` carried this program **inline**, as
`python3 - <<'PY'` followed by thirteen literal `\\n` on one YAML line. A `reverify:` is one
line and a heredoc terminator needs a line of its own, so the heredoc **never terminated**:
`bash` reported a syntax error and exited `2`. Registered as `WHOLE_COMMAND_INERT` at
`REVERIFY-EXECUTABILITY.6a`; repaired here at `.6b`.

**AND THE RECORD'S OWN RULING HAD BROKEN ITS OWN PRODUCER, which is the part worth keeping.**
The inline program zipped five column names — `tree`, `status`, `lane`, `frontier`, `file` —
against each row's cells. `0069` is the record that **cut that row from five cells to two**,
holding `Status` / `Roadmap lane` / `File` at parity in the generated
`docs/TASK_TREE_INDEX.md` instead. So `zip` stopped after two, `per` never gained a
`frontier` key, and the final line raised `KeyError: 'frontier'` — measured, exit `1`, on the
reconstructed program. Two independent defects, stacked, **each hiding the other**: the
heredoc meant nobody could reach the `KeyError`, and the `KeyError` meant fixing the heredoc
alone would not have produced a number.

THE COLUMN NAMES ARE NOW DERIVED FROM THE TABLE'S OWN HEADER, never pinned. A hand-written
column list is exactly the *pin in disguise* [`0114`](../docs/decisions/0114-an-expectation-annotation-states-a-dated-observation-not-a-prediction.md)'s
`.5c` amendment names and [`0115`](../docs/decisions/0115-a-predicate-keys-on-a-referent-the-tree-resolves-not-on-a-vocabulary.md)
generalizes: it was chosen against the table of its day, the table moved, and it failed
**loudly here only by luck** — a two-name list would have failed *silently*, reporting a
smaller duplicated-cell total and flattering the very conclusion the record draws.

THE CLAIM IS UNTOUCHED (`0056`). What this prints is the record's **stable** claim, in its own
words: *the standard is the MAJORITY of the file and is invariant of how many trees are open,
while the section that grows with the open-tree count is the minority — so the cap binds the
wrong quantity.* The **figures move by construction** and are dated observations, never
expectations.

Exit status is INSTRUMENT health: `0` it ran, `2` a floor tripped. Not a gate.

Usage:
    python3 scripts/reverify_0069.py
    python3 scripts/reverify_0069.py --self-test
"""

from __future__ import annotations

import os
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SUBJECT = "docs/TASK_TREE.md"
SECTION = "## Active Task Trees"

EXIT_OK = 0
EXIT_FLOOR = 2


def cells(line: str) -> list[str]:
    return [c.strip() for c in line.strip().strip("|").split("|")]


def measure(text: str) -> dict:
    lines = text.splitlines(keepends=True)
    heads = [i for i, l in enumerate(lines) if l.startswith("## ")]
    start = next((i for i in heads if lines[i].startswith(SECTION)), None)
    if start is None:
        raise SystemExit(f"reverify-0069: FLOOR: no '{SECTION}' section in the subject — the "
                         "section was renamed or the wrong file was read")
    end = next((i for i in heads if i > start), len(lines))
    section = "".join(lines[start:end])
    rows = [l for l in lines[start:end] if l.startswith("| `")]

    # THE COLUMN NAMES COME FROM THE TABLE, NOT FROM THIS FILE. The header is the last `|`
    # line before the `| --- |` separator.
    header = None
    for i in range(start, end):
        if set(lines[i].replace("|", "").strip()) <= set("- :") and lines[i].lstrip().startswith("|"):
            header = cells(lines[i - 1])
            break
    if not header:
        raise SystemExit("reverify-0069: FLOOR: the Active Task Trees table has no header/"
                         "separator pair — the column names cannot be derived, and pinning "
                         "them is the defect this leg was repaired for")
    if not rows:
        raise SystemExit("reverify-0069: FLOOR: 0 data rows — every per-column byte total "
                         "would be 0 and the run would read as a clean, tiny table")

    per = {name: 0 for name in header}
    for line in rows:
        for name, cell in zip(header, cells(line)):
            per[name] += len(cell.encode())
    total, sec_bytes = len(text.encode()), len(section.encode())
    return {"total": total, "section": sec_bytes, "standard": total - sec_bytes,
            "rows": len(rows), "columns": header, "per_column": per}


def main() -> int:
    with open(os.path.join(ROOT, SUBJECT), encoding="utf-8") as fh:
        res = measure(fh.read())
    pct = 100.0 * res["section"] / res["total"]
    print(f"reverify-0069: {SUBJECT} total {res['total']:,} B; the '{SECTION[3:]}' section "
          f"{res['section']:,} B ({pct:.1f} %) over {res['rows']} row(s); the WORKFLOW "
          f"STANDARD {res['standard']:,} B ({100 - pct:.1f} %)")
    print(f"reverify-0069: columns DERIVED from the table's own header: {res['columns']}")
    for name, size in res["per_column"].items():
        print(f"    {name:24s} {size:6,} B of row bytes")
    verdict = "HOLDS" if res["standard"] > res["section"] else "FALSIFIED"
    print(f"reverify-0069: THE STABLE CLAIM — the standard is the MAJORITY, the open-tree-count"
          f" section the minority: {verdict}")
    print("reverify-0069: the FIGURES drift by construction — every landed leaf rewrites a "
          "frontier cell and every opened or closed tree moves a row. DATED OBSERVATIONS, "
          "never expectations (0114); read the verdict, not the bytes.")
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

    with open(os.path.join(ROOT, SUBJECT), encoding="utf-8") as fh:
        live = measure(fh.read())

    row("S1 the live subject parses and has rows",
        live["rows"] > 0 and live["total"] > 1000,
        f"{live['rows']} row(s), {live['total']:,} B")

    # S2 — THE PARTITION SUMS. standard + section == total, asserted rather than observed.
    row("S2 standard + section == total (the denominator is asserted)",
        live["standard"] + live["section"] == live["total"],
        f"{live['standard']:,} + {live['section']:,} == {live['total']:,}")

    # S3 — THE DEFECT THIS LEG WAS REPAIRED FOR, on a constructed fixture: a table whose
    # header gains a column must be measured with THAT header, not with a pinned list.
    three = ("## Active Task Trees\n\n| Tree | Extra | Current frontier |\n"
             "| --- | --- | --- |\n| `A` | xx | yy |\n\n## Next\n")
    got = measure(three)
    row("S3 the column names are DERIVED — a third column is measured, not dropped",
        got["columns"] == ["Tree", "Extra", "Current frontier"]
        and got["per_column"]["Extra"] == 2,
        f"columns={got['columns']}")

    # S4 — and the two-column live table is measured as two, which is the exact shape the
    # pinned five-name list got wrong: it zipped past `frontier` and raised KeyError.
    row("S4 the LIVE two-column table yields a frontier total (the .6b KeyError)",
        len(live["columns"]) == 2 and max(live["per_column"].values()) > 0,
        f"columns={live['columns']}")

    # S5 — the floors fire rather than returning a tidy zero. Three ways to have no subject.
    fired = 0
    for bad in ["## Other\n\ntext\n",
                "## Active Task Trees\n\nno table here\n\n## Next\n",
                "## Active Task Trees\n\n| Tree | Frontier |\n| --- | --- |\n\n## Next\n"]:
        try:
            measure(bad)
        except SystemExit:
            fired += 1
    row("S5 all three floors fire (no section, no header, no rows)", fired == 3, f"{fired} of 3")

    # S6 — THE STABLE CLAIM IS DIRECTIONAL AND MUST BE FALSIFIABLE, or printing it is theatre.
    huge = ("## Active Task Trees\n\n| Tree | Current frontier |\n| --- | --- |\n"
            + "| `A` | " + "x" * 4000 + " |\n\n## Next\n")
    got2 = measure(huge)
    row("S6 the stable claim can be FALSIFIED by a section that outgrows the standard",
        got2["section"] > got2["standard"],
        "so 'HOLDS' on the live tree is a measurement, not a constant")

    print(f"reverify-0069 --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main())
