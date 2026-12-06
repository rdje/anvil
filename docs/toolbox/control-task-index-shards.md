# `scripts/control_task_index_shards.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether the task-index shard set's **two** gates can fire, and — the half that matters more
— whether they stay silent on the near miss that separates them. Decision
[`0080`](../decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md) made
`docs/TASK_TREE_INDEX.md` a root plus a trie of bounded shards, so the subject of
`ENUMERATION-PARITY` pair 9 and of `gen_task_index.py --check` went from ONE file to a SET.
**THREE DIRECTIONS, AND THE THIRD NEEDS THE REVERSE COMPARISON**: `DIFFERS` (row `A`) and
`MISSING` (row `B`) are the two anyone would write; **`STALE`** (row `C`) — the tree
carrying a shard the generator no longer emits — is the one a one-sided diff cannot see, and
it is not hypothetical, because registering one node id can divide a node and MOVE a file.
**ROW `D` IS WHERE `0059`'s HONEST LIMIT BECOMES EXECUTABLE**: a prose-only shard edit
leaves every id in place, so `--check` fires on the bytes and parity stays **SILENT** —
which is why `0080` §(e) leaves the unconditional byte assertion with the containment
checker `-2.7`/`-2.8` owe instead of claiming parity covers it. Rows `E`–`G` are rung
**R1**: `E` sweeps `SHARD_BOUND` in process and requires the generator to **FLOOR** at a
bound nothing can satisfy **and** emit cleanly at the real one, `F` proves the
filename-collision floor's case REACHABLE (two long keys truncate to one name) and its near
miss silent, and `G` holds the rollover collision — `<TREE>-2` and `<TREE>.2` share every
key but the last. Rows `A`–`D` edit, delete and add files in a private
copy under `.cache/scratch/`. The parity checker reads the generated shards
directly from that directory. The control stages no generated files.
`T1` checks that the fixture reproduces again after the edits. `T2`
compares the live worktree status before and after the control.

## Output

19 rows PASS/FAIL, exit-code discriminated (`0` all passed · `1` a row failed · `2` the
control itself is broken)
