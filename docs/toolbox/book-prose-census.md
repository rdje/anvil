# `scripts/book_prose_census.py`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

wall-of-text blocks: every rendered prose block over a threshold, with its source anchor and
**what could actually repair it** (`SPLITTABLE` / `RUN-ON` / `LIST-ITEM` / `TABLE-CELL`).
Code (`<pre>`) is excluded and `<li>`/`<td>`/`<blockquote>` are counted, because a
`<p>`-only regex census was blind to 5 of 11 oversized blocks

## Output

per-block table + denominator, over-threshold count, worst block, oversized mass
