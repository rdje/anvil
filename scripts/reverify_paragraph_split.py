#!/usr/bin/env python3
"""The `reverify:` leg of the fact card `paragraph-split-can-cut-a-sentence-in-half`.

WHY THIS IS A SCRIPT AND NOT A ONE-LINER IN THE FRONT MATTER — the same reason
`scripts/reverify_0054.sh` gives, arriving through a different door. The card carried this
program **inline**, as `python3 - <<'PY'` followed by eleven literal `\\n` sequences on one
YAML line. A `reverify:` is one line, and a heredoc terminator has to sit on a line of its
own, so the heredoc **never terminated**: pasted verbatim the field consumed the rest of
stdin, printed **nothing**, and exited **0** — where the card says it prints
`breaks inside a sentence: N`. Measured and demonstrated with `bash` at
`REVERIFY-EXECUTABILITY.6a`, which registered the class as `WHOLE_COMMAND_INERT`; repaired
here at `.6b`.

**It could not have run even with a terminator.** The inline text was escaped for a YAML
unescape no consumer in this repository performs (`REVERIFY-EXECUTABILITY.1`'s finding), so
its character class read `[\\\\\\"'`)\\\\]]*$` rather than the intended one. Both defects are
in the *carrier*, not in the claim, and the repair is therefore a **pointer repair**
([`0056`](../docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)): the
predicate below is the one the card's own prose specifies, in its own words —

  > *at every blank line, the text before must end a sentence (sentence-final punctuation, a
  > table row, a heading, a fence, a list marker) or the text after must begin one (capital,
  > digit, code span, markdown marker).*

WHAT CHANGED BESIDES THE ESCAPING, DISCLOSED RATHER THAN ABSORBED: the inline version printed
the hit count and **nothing else**. The card's claim is a **ratio** — *4 of 2,181 breaks* —
and a bare `0` with an unstated denominator is indistinguishable from a walk that found no
files at all, which is the empty-comparison defect this repository has measured more than
once. This version prints the denominator beside the count and **floors** on a denominator of
zero.

Exit status is INSTRUMENT health: `0` it ran, `2` a floor tripped. It is **not** a gate — a
break inside a sentence is a finding for `BOOK-PARAGRAPH-BLOBS`, not a commit blocker.

Usage:
    python3 scripts/reverify_paragraph_split.py
    python3 scripts/reverify_paragraph_split.py --self-test
"""

from __future__ import annotations

import os
import re
import sys
from tempfile import TemporaryDirectory

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

EXIT_OK = 0
EXIT_FLOOR = 2

# The text BEFORE a blank line ends a block: sentence-final punctuation followed by any run of
# closing quotes / brackets / backticks, OR the line is itself a markdown block — a heading, a
# table row, a fence, a quote, a list marker, a rule.
#
# THE SECOND HALF IS NOT AN ADDITION; IT IS THE CARD'S OWN SENTENCE, WHICH THE INLINE FORM
# DROPPED. The card specifies *"the text before must end a sentence (sentence-final
# punctuation, a table row, a heading, a fence, a list marker)"* — five alternatives — and the
# inline regex tested only the first, while giving the AFTER side the full marker set. So it
# accused every `### Reproducing it` that precedes a blank line. Restoring the parenthesis is
# a pointer repair (`0056`): the claim is the card's prose, and the carrier was narrower.
ENDS_SENTENCE = re.compile(r"""[.!?:;]["'`)\]]*$""")
IS_BLOCK_LINE = re.compile(r"""^\s*(#{1,6}\s|\||```|~~~|>|[-*+]\s|\d+\.\s|-{3,}$|<!--)""")

# The text AFTER a blank line begins one: a capital, a digit, a code span, or a markdown
# marker (emphasis, link, list, table row, heading, quote, rule) — or the line is empty.
BEGINS_SENTENCE = re.compile(r"""^\s*([A-Z0-9`*_\[(|#>-]|$)""")

FENCE = re.compile(r"^\s*(```|~~~)")


def _ends_block(line: str) -> bool:
    return bool(ENDS_SENTENCE.search(line)) or bool(IS_BLOCK_LINE.match(line))


def scan(root: str = ROOT) -> dict:
    """Every blank line in `book/src` OUTSIDE a code fence, classified.

    THE FENCE EXCLUSION IS CORRECTNESS, NOT TIDYING. A blank line inside a ``` block is not a
    paragraph break at all — mdBook renders it as part of the code — so `}` followed by
    `pub struct Module {` is a defect only to a scanner that cannot see the fence it is
    standing in. The inline form had no fence rule and would have accused 50-odd lines of
    Rust and SystemVerilog. `check_markdown_tables.sh` already applies exactly this rule for
    exactly this reason: *a row inside a fence is an example and is silent*.

    Returns the RATIO, never just the numerator.
    """
    breaks, hits = 0, []
    src = os.path.join(root, "book", "src")
    paths = []
    for dirpath, _dirnames, filenames in os.walk(src):
        for name in sorted(filenames):
            if name.endswith(".md"):
                paths.append(os.path.join(dirpath, name))
    for path in sorted(paths):
        with open(path, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
        fenced = False
        for i, line in enumerate(lines):
            if FENCE.match(line):
                fenced = not fenced
                continue
            if fenced or line.strip() or i == 0 or i + 1 >= len(lines):
                continue
            before, after = lines[i - 1].rstrip(), lines[i + 1]
            if not before or not after:
                continue
            breaks += 1
            if _ends_block(before) or BEGINS_SENTENCE.match(after):
                continue
            if i + 2 < len(lines) and FENCE.match(lines[i + 2]):
                # A standalone annotation directly before a fence starts a code example.
                comment, end, trailing = after.lstrip().partition("-->")
                if comment.startswith("<!--") and end and not trailing.strip():
                    continue
            hits.append((os.path.relpath(path, root), i + 1, before[-48:], after[:48]))
    return {"files": len(paths), "breaks": breaks, "hits": hits}


def main() -> int:
    res = scan()
    # THE DENOMINATOR IS ASSERTED, NOT REPORTED. The card's claim is a ratio, and a bare `0`
    # over an unstated denominator is exactly what a walk that found no files prints.
    if res["breaks"] == 0:
        print("reverify-paragraph-split: FLOOR: 0 paragraph breaks scanned — the walk found "
              f"nothing ({res['files']} file(s)); a clean verdict here would be vacuous",
              file=sys.stderr)
        return EXIT_FLOOR
    for path, line, before, after in res["hits"]:
        print(f"  {path}:{line}\n      before: …{before}\n      after : {after}…")
    print(f"reverify-paragraph-split: breaks inside a sentence: {len(res['hits'])} "
          f"of {res['breaks']} paragraph break(s) across {res['files']} chapter(s)")
    print("reverify-paragraph-split: 0 = clean. THE DENOMINATOR MOVES with the book and is a "
          "DATED OBSERVATION, never an expectation (0114) — the card's own 4 of 2,181 was "
          "measured at BOOK-PARAGRAPH-BLOBS.3b and its four hits are repaired.")
    return EXIT_OK


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:62s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # S1 — THE DEFECT THE CARD IS ABOUT, on a constructed fixture: a break placed BEFORE the
    # sentence-final token must fire. Without this the predicate could be a constant `0`.
    bad_before, bad_after = "840/0 pass-fail in Verilator plus both repo-owned Yosys", "modes). That report banks"
    row("S1 a break before the sentence-final token FIRES",
        not ENDS_SENTENCE.search(bad_before) and not BEGINS_SENTENCE.match(bad_after),
        "the exact pair BOOK-PARAGRAPH-BLOBS.1 shipped at df7bc6e")

    # S2 — and the repaired form of that same pair must be SILENT, or the predicate condemns
    # the fix as well as the defect.
    row("S2 the repaired break is SILENT",
        bool(ENDS_SENTENCE.search("…downstream tool bank.")),
        "moving the break to the true sentence boundary clears it")

    # S3 — either leg alone clears a break; the card's rule is a disjunction, not a conjunction.
    row("S3 an after-line beginning a sentence clears a before-line that does not",
        bool(BEGINS_SENTENCE.match("That report banks wrapper exact")),
        "capital start, though the line before ends mid-clause")

    # S4 — the markdown markers the card names are all accepted starts, checked as a SET so a
    # dropped character in the class is caught rather than assumed.
    markers = ["| a | b |", "# Heading", "> quote", "- item", "`code`", "*emph*", "[link]",
               "(paren)", "_under", "9 digits", "- - -"]
    missed = [m for m in markers if not BEGINS_SENTENCE.match(m)]
    row("S4 every markdown marker the card names begins a sentence", not missed,
        f"missed={missed}")

    # S5 — the live walk finds a real corpus. A zero denominator is the vacuous pass.
    live = scan()
    row("S5 the live book walk finds a real corpus", live["files"] >= 20 and live["breaks"] > 100,
        f"{live['files']} chapter(s), {live['breaks']} break(s)")

    # S7 — THE FENCE EXCLUSION IS LOAD-BEARING AND IS PROVED, not asserted. Without it the
    # walk accuses the Rust and SystemVerilog listings the book is largely made of.
    fenced_pair = ("}", "pub struct Module {")
    row("S7 a `}` / `pub struct` pair would FIRE if the fence rule were not applied",
        not _ends_block(fenced_pair[0]) and not BEGINS_SENTENCE.match(fenced_pair[1]),
        "so its absence from the live hits is the fence rule working, not luck")

    # S8 — the half of the card's sentence the inline form dropped. A heading before a blank
    # line ENDS a block; the inline regex tested only punctuation and accused every one.
    row("S8 a heading before a blank line ends a block (the dropped parenthesis)",
        _ends_block("### Reproducing it") and not ENDS_SENTENCE.search("### Reproducing it"),
        "silent under the card's prose, accused under the inline regex")

    # S9 — and the marker set is checked as a SET, so a dropped alternative is caught.
    blocks = ["# H", "## H", "| a | b |", "```rust", "> quote", "- item", "1. item", "---",
              "<!-- note -->"]
    missed = [b for b in blocks if not IS_BLOCK_LINE.match(b)]
    row("S9 every block shape the card names ends a block", not missed, f"missed={missed}")

    # S6 — the FLOOR fires rather than printing a tidy zero, on a tree with no book.
    empty = scan(root=os.path.join(ROOT, ".git"))
    row("S6 a corpus with no chapters yields a zero denominator, which main() floors",
        empty["files"] == 0 and empty["breaks"] == 0,
        "main() returns EXIT_FLOOR on breaks == 0")

    scratch = os.path.join(ROOT, ".cache", "scratch")
    os.makedirs(scratch, exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="paragraph-split-selftest.") as root:
        src = os.path.join(root, "book", "src")
        os.makedirs(src)
        with open(os.path.join(src, "example.md"), "w", encoding="utf-8") as fh:
            fh.write(
                "See [the reference](reference.md)\n\n"
                "<!-- book-test: skip -->\n"
                "```text\nexample\n```\n\n"
                "this continues a sentence\n\n"
                "<!-- editorial note -->\n"
                "with more prose\n"
            )
        example = scan(root)
    hit_lines = [hit[1] for hit in example["hits"]]
    row("S10 an annotated code example clears a paragraph boundary",
        example["breaks"] == 3 and 2 not in hit_lines,
        f"breaks={example['breaks']}, hit lines={hit_lines}")
    row("S11 a comment before prose leaves the boundary flagged",
        9 in hit_lines, f"hit lines={hit_lines}")

    print(f"reverify-paragraph-split --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main())
