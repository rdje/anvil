# `scripts/prove_words_unchanged.py`

Catalogued under **7. Book readability** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

that an edit was **whitespace-only** — collapses all whitespace and requires byte-identity
against a git ref. Strictly stronger than `git diff --ignore-blank-lines`, which cannot
permit a break at a sentence that begins mid-line

## Output

per-file `OK`/`DIFF` + the located divergence
