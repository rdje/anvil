# `scripts/ram_guard.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

runaway memory in an *external* job (a heavy `cargo test` / matrix sweep) — kill it before
the host thrashes. **Also the safe way to read a long run's verdict:** its final line is
always `ram_guard: EXIT <n>`, and `--log FILE` keeps the full transcript while printing a
bounded summary

## Output

guarded run + bounded tail + the real status as the last line
