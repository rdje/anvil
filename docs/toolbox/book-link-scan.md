# `scripts/book_link_scan.py`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a dead link in the RENDERED book** — the surface the owner reads, where
`BOOK-LINK-TARGETS`' source-level check cannot see an anchor. Two classes over
`book/book-out/**/*.html`: a **dead FILE target** and a **dead ANCHOR** (target exists,
`#fragment` does not). The denominator is every `href="…"` **tagged with its element**, so
mdBook's generated `<base>`/`<link>` chrome is separated from authored `<a>` rather than
counted as links — a tag-agnostic regex reports `404.html`'s `<base href="/">` as a dead
link. **Promoted out of `.cache/` at `CLAIM-VERIFICATION-ADOPTION.1f`** with the measurement
code untouched and the output proved byte-identical; `BOOK-LINK-INTEGRITY.1` had kept it
untracked *because `.3` had not yet ruled*, and that reason expired when `.3` landed the
doctrine and the tree closed. **This is the instrument `DOCTRINE_ENFORCEMENT.md` §10 rests
the anchors-out-of-scope ruling on**, so until now that ruling cited a measurement nobody
could re-run. Re-derived `2026-08-15`: **0 dead-file + 0 dead-anchor** over an anchor-class
denominator of **1,146** (published **1,136** at `.1` — the same quantity, a larger book).
**Its anti-vacuity guard is the denominator it prints beside the zero**; it carries no
`--self-test`, which is stated rather than implied

## Output

per-element denominator, the `<a>` population split four ways, then every dead href with the
file it appears in
