# `scripts/book_list_signature.py`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

a book edit that silently **changed list structure** — dropping a list item's continuation
indent promotes the continuation out of its `<li>` and ends the list, with `mdbook build`
exiting `0`

## Output

per-chapter `<li>` count + content SHA; exit `1` on any change
