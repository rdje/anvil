# `scripts/negative_control.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

a negative control whose **mutation never landed** — `sed -i` / `perl -pi -e` exit `0`
whether or not the pattern matched, so a mistyped substitution leaves the tree unchanged,
the check passes, and that reads exactly like a control that correctly did not fire. `apply`
refuses a zero-count substitution *before* any verdict can be read; `restore` is verified
with `cmp`; `probe` runs the whole cycle against a **declared** expectation

## Output

per-probe PASS/FAIL; exit `9` means *the experiment did not run* (distinct from `2`, a
broken expression)
