# `scripts/verify_reported_claim.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a sentence an agent REPORTED that was composed at output time rather than committed.** It
does not ask whether the claim is TRUE — it asks whether it EXISTS in the tree at `HEAD`,
which is decidable and cheap: absent means no gate, control or instrument ever ran on it. It
prints its own honest limit, so `IN TREE` cannot be read as corroboration — scored against
`-3.41`'s five real defects it catches **0 of 5**, all five having been committed. Since
`-3.62` it also **names the carrying file(s)**, and its corpus is searched **per file** so a
needle can no longer be found by straddling two of them. **It had never been green:** its
three must-be-absent needles were written as literals in its own source, which is part of
the corpus it searches, so they were present by construction — assemble such a needle at run
time, never as one literal

## Output

per-claim `IN TREE` (with carriers) / `ABSENT` / `SKIP`; exit `1` if any claim is absent.
`--self-test` is 7 rows, exit-code discriminated
