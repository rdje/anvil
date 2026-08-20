# `scripts/prove_clauses_unchanged.py --allow-move`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

that a **lift** — moving a run out of a container it does not fit, e.g. a GFM cell that
cannot hold a block-level list — dropped or invented no **word**. A lift is a reordering of
the file by construction, so the default mode fires on it and reports nothing useful. The
unit is the **word, not the clause**, and that is measured rather than stylistic: a list
conversion deletes the separators that *define* a clause boundary, so a clause multiset
reports a spurious *N removed / 1 added* on a correct edit

## Output

per-file `OK`/`WORDS DIFFER` + every word added and removed
