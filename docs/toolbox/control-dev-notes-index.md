# `scripts/control_dev_notes_index.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether the ledger index's floors can **fire**, and — the half that matters more — whether
they stay **silent** on a near miss. **30 rows**, rung R1 wherever the carrier allows it —
the last eight added at `DEV-NOTES-INDEX-DATE-SEAM.2` for the either-edge date key and its
seam floor. **What those eight assert is the key's EQUIVALENCE, never a shard filename**:
the planner is path-compressed, so a month holding one member is emitted as `05.md`, and
pinning `2026__05.md` would have asserted the planner's arithmetic instead of the key's.
The first draft did exactly that and failed for a reason unrelated to its claim:
the member floor at `n-1` **and** at `n`; the duplicate floor against two headings differing
by **one character**; the per-file bound rebound in process so the split is forced; the trie
key held **total under case**, which is the one hazard the folded keys create; a `##` inside
a code fence proved **not** a member; every emitted link resolved **from its own carrier**,
with the pre-repair spelling shown to leave a link that resolves nowhere — an assertion that
cannot fail is not an assertion. The control checks extra and missing rows with
the shipped parity gate and a stale shard with the generator's `--check` mode.
Those cases use a private copy under `.cache/scratch/` with their own generated
views. The Git index supplies the tracked input list without being written.

## Output

One row per predicate with its expected verdict, the failed IDs and a
comparison of tracked worktree status before and after the control.
