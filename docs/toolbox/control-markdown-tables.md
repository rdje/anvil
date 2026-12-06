# `scripts/control_markdown_tables.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether `TABLE-RENDER-FIDELITY`'s **three** assertions can fire — an over-split row, and a
row in no table at all — and, the half that matters more, whether they stay **silent** on
every plausible near-miss: a fenced pseudo-table, an indented-code one, an escaped pipe, a
short row, a blockquoted row. A **constructed fixture** (`0047` rung R1), so there is no
substitution to mis-apply. **Since `-2.25` a third assertion and 3 more rows**: a
**trailing** short row (a blanked column) and a **leading** one (every later value under the
wrong heading) both FIRE, where this control previously asserted a short row **silent** — a
reversal recorded in the row itself rather than quietly flipped. **`M1`/`M2` are the pin's
own anti-vacuity pair**: the same short row, pinned and unpinned, must be forgiven and then
fire — a pin that forgave everything passes `M1` and fails `M2`. The pin is a **swept
parameter** out of necessity, the fixture having no `docs/tasks/` to hold the 4 unrepairable
rows

## Output

The copied checker gets its tracked-file list from a fixture Git command.
It ignores an invalid document omitted from that list and reports a floor
error when the list is empty. The private `.cache/scratch/` directory is
removed on exit. The control reports 16 rows and an exit status.
