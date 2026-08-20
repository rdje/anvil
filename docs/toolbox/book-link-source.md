# `scripts/book_link_source.py`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**the same question asked of the AUTHORED side** — a second, independent derivation over
`book/src/*.md`, modelling mdBook's `.md` → `.html` rewrite so the two can be reconciled. It
measures what a human actually typed, which is the population that can rot; the rendered
scan is dominated by generated chrome. It is the one that sees the **escape** class — an
authored `[…](../../USER_GUIDE.md)` renders to a target outside the build dir, alive on
GitHub and dead in the book. Promoted with `book_link_scan.py` and on the same terms.
Re-derived `2026-08-15`: **0 escaping + 0 dead-file + 0 dead-anchor** over **187** authored
file references and an authored anchor-class denominator of **72** (published **71**)

## Output

the authored population by class, then every escaping, dead-file and dead-anchor link
