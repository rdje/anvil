# `scripts/ram_guard.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

runaway memory in an *external* job (a heavy `cargo test` / matrix sweep) — kill it before
the host thrashes. **Also the safe way to read a long run's verdict:** its final line is
always `ram_guard: EXIT <n>`, and `--log FILE` keeps the full transcript while printing a
bounded summary

The guard gives the workload its own process group at launch and checks memory
from the supervisor's group. If a reading reaches the threshold, the guard
signals the workload group and reports exit `99`. For example, use
`scripts/ram_guard.sh --threshold 85 --log .cache/scratch/check.log -- cargo check`
for a bounded log of a guarded check. [Bash job control](https://www.gnu.org/software/bash/manual/html_node/The-Set-Builtin.html)

## Output

guarded run + bounded tail + the real status as the last line
