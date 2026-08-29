---
id: gfm-table-unescaped-pipe-drops-content
title: An unescaped `|` in a Markdown table cell — **including inside backticks** — splits the row, and every cell past the header's column count is **silently dropped from the rendered document**
answers:
  - "why did the end of my table row disappear when rendered"
  - "why is the link in my table's last column missing from the book"
  - "do backticks protect a pipe character inside a markdown table"
  - "how do I put a pipe character in a markdown table cell"
  - "what happens when a table row has more cells than the header"
  - "how do I find markdown table rows that silently lose content"
  - "why does a long table row render only partway"
date: 2026-07-31
status: current
tags: [markdown, mdbook, gfm, live-docs, rendering, gotcha]
evidence: 'docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md leaf .6 — tree-wide sweep over 243 tracked *.md, 394 tables, 2,310 data rows: 36 malformed rows, 57,283 chars dropped, 5 link cells lost'
reverify: "python3 scripts/reverify_gfm_pipe.py; echo gfm-pipe-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.15 per 0056; this card's prose is UNTOUCHED. THE FIELD WAS PROSE END TO END and had never been a command: pasted, bash ran the word Put and then read <td> as a REDIRECT FROM A FILE NAMED td, which is the error that found it. It was invisible until this leaf repaired strip_outer_quotes, because the YAML single-quote wrapper collapsed the whole field into one word and one word parses. AND THE INSTRUCTION WOULD NOT HAVE PROVED THE CLAIM EVEN IF FOLLOWED: measured here, the unescaped row and the escaped row BOTH render exactly 3 <td>, because GFM splits into four cells and then IGNORES the excess -- so a test keyed on the cell COUNT passes in both directions and discriminates nothing. The producer keys on the DROPPED CELL instead: leg 1 requires LINKB to be absent from the rendered HTML, leg 2 requires LINKC to be present and the code span to carry a literal pipe. LEG 2 IS LEG 1'S CONTROL -- without it a renderer that dropped every trailing cell would satisfy leg 1. Four outcomes, never two: 2 means no mdbook, not a failed claim. --self-test 4/4, with S3 asserting the identical counts so the vacuity stays visible. THE STABLE CLAIM is the asymmetry, never the cell count."
---

In GFM tables the row is split on `|` **before** inline parsing, so a code span does **not**
protect a pipe: `` | see `x | y` here | [L](y.md) | `` becomes four cells, not two. The spec
then says the excess is *ignored* — so with a 3-column header, `[L](y.md)` **never renders**.
The source still contains it; every reader of the rendered page loses it.

**Verified empirically, not assumed** (`OVERFLOW-DESTINATION-INSTRUMENTATION.6`, `2026-07-31`),
with the project's own renderer — `mdbook` / `pulldown-cmark`, against a 3-column header:

```markdown
| b1 | see `x | y` here | [LINKB](y.md) |     <- 4 cells; renders b1 / "see `x" / "y` here"
                                                 [LINKB](y.md) IS DROPPED
| c1 | see `x \| y` here | [LINKC](z.md) |    <- 3 cells; renders c1 / "see x | y here" / LINKC
```

**The fix is one backslash**: write `\|` inside the cell. The escape is consumed by the
table splitter, so the code span still renders a literal pipe and the row keeps its columns.

**Why it hides.** The failure is invisible from the source — the text is right there — and
invisible from the render — nothing marks the gap. It only appears when you compare the two, or
count separators against the header. A tree-wide sweep over 243 tracked `*.md` (394 tables,
2,310 data rows) found **36 malformed rows dropping 57,283 characters**, including **5 cells that
were the row's link to its own detail file**. The worst single case dropped **24,229 of 24,990
bytes — 97.0 % of the line**.

**Detect it by counting escape-aware separators per row against the header**, never with a naive
`gsub(/\|/)`: this project's first pass at that flagged 8 rows of which 3 were false positives
using the *correct* `\|` idiom — the standing lesson that an extractor which cannot tell the
escaped form from the bare one reports something plausible instead of dying. See
[[sweep-must-not-rewrite-its-own-subject]] and [[never-parse-a-formatter-for-a-semantic-set]].

**Corollary for long lines.** A table row **cannot be reflowed** — a newline terminates the row —
so "wrap the long line" is unavailable as a repair for any table row, however long it gets.
