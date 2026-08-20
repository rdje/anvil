# `scripts/gen_task_index.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**the collection front door that has to be COMPLETE.** `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`
requires a front door to state what completeness means, and `.10b` left `docs/TASK_TREE.md`
naming 18 of 88 members. This generates `docs/TASK_TREE_INDEX.md`: one identity row per
member — tree, status, lane, node count, live-or-sealed locator, and since `.16b3a` the
**rollover `Continuation` link in both directions**
([`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md))
— plus the **node-id domain** every commit subject resolves in, emitted in the declaring
files' own `- ID: ` syntax so one pattern reads both sides. Identity only: **never** a
frontier restatement (`0042`). The member set is the registry's own part selector re-run
against `git ls-files`, and it streams per line, so it costs the same on a 9 KB tree and a
571 KB one. `--check` is the whole-file freshness predicate for an author; the gate is two
`ENUMERATION-PARITY` pairs

## Output

the written path with its member and id counts, or a named drift with the first differing
lines
