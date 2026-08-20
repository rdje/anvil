# `scripts/prove_clauses_unchanged.py`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

that a **run-on → markdown-list** conversion dropped, invented, reworded or **reordered** no
clause. That edit is not whitespace-only — it removes the separating commas and the
`and`/`plus` connectives — so the word proof necessarily fires and proves nothing; this one
removes exactly what a list conversion may change and requires the remaining word *sequence*
to be identical

## Output

per-file `OK`/`CLAUSES DIFFER` + the located divergence
