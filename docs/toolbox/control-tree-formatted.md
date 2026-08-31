# `scripts/control_tree_formatted.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this control's one-line summary and its invocation.

## What it pinpoints

whether `TREE-FORMATTED` can fire — and, **the half that matters more, whether it stays
SILENT on a docs-only commit.** That is not the usual reason for caring about the silent
half. `scripts/check_tree_formatted.sh` is the **only** registered check that shells to a
toolchain; the other thirteen are bash or python over files. Scope-awareness is the entire
reason that is affordable, so a check that fired correctly on an unformatted tree **and** on
a pure-docs commit would have bought the class at the cost of making every docs commit in
every clone require `rustup`. Rows 3 and 4 are therefore worth more than row 5.

**EVERY ROW DISCRIMINATES THE EXIT CODE, never merely "nonzero."** `0` is silent, `1` is a
breach, `2` is *the gate could not run*. That three-way split is the design
`CI-GATE-HEALTH.25` accepted as registration's one real cost — the driver sees only two — so
a control that collapsed `1` and `2` would erase the thing being controlled. It is also
[`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)'s standing rule and
`control_markdown_tables.sh`'s own defect, where an unescaped backtick made bash exit `2` on
every case and a bare nonzero test read a check that never ran as a check firing on all four
defects.

**THE CARRIER IS A REAL FILE, MUTATED THROUGH `negative_control.sh`.** `0047` prefers a
mutation that cannot no-op, and this subject genuinely *is* file text — rustfmt reads the
working tree. The instrument owns the backup, the no-op refusal, the mode fidelity and the
verified restore, so nothing here hand-rolls one; that is the class
`scripts/hand_rolled_restore_census.py` measures.

**IT HIT THE EXIT-9 CLASS ON THE FIRST TRY, AND THAT IS WORTH KNOWING BEFORE YOU WRITE THE
NEXT ONE.** `apply` slurps the whole file with `perl -0777`, so `^` and `$` anchor to the
**file** and `s/^pub mod config;$/…/` matched nothing. `negative_control.sh` returned exit
**9** — *the experiment did not run* — instead of letting four rows report a comfortable
silence. The fix is `/m`, and the trap is already written down in `TOOLBOX.md` §6.

**TWO REFUSAL ROWS, BOTH REACHED THROUGH THE REAL CODE PATH** rather than a stub: an absent
workflow file (no pin to read) and a scope predicate whose assignment cannot be found in
`check_task_tree_ownership.sh`. Both must be `2`, never a widened scope, an empty scope, or a
formatting verdict. One of them also asserts the **message**, because the exit code alone
cannot say that a default-toolchain fallback was refused by name.

## Output

11 rows, each with the exit code it observed, in five blocks: the unmutated tree first
(`TOOLBOX.md` §7's saturated-instrument trap — if the live tree already fires, nothing below
discriminates); the silent scope leg under a **mutated** tree; the firing rows on `src/` and
`tests/`, proving `code_re` is read rather than guessed; the two could-not-run refusals; and
a closing assertion that the carrier is byte-identical and no negative-control backup was
left behind. Exit `0` iff every row passed.
