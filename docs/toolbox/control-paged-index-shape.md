# `scripts/control_paged_index_shape.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether the **paged-index verdict** can tell a lookup page from a distributed member — the
negative control for the eligibility narrowing
[`0079`](../decisions/0079-a-fixed-depth-target-does-not-bind-a-recursive-index.md)'s
`2026-08-17` amendment makes. That record keyed `fixed_index_depth_target` on
`_paged_index_shape`'s `paged` bit, which answers *"is a generated page reachable?"* — sound
while one paged surface existed, and unable to separate two shapes once a second arrived.
Three constructed indexes over one member set: **A** names every member in its ROOT and
pages only a lookup set (`0080`'s shape) ⇒ paged, **not** distributing, target **applies**;
**B** puts the members ON the pages (`docs/knowledge/`'s shape) ⇒ both bits, target
**inapplicable**; **C** is flat ⇒ neither. **`M1`/`M2` ARE THE PAIR TO READ**: every other
row passes for a predicate narrowed to a constant `False`, so `M1` rebinds the eligibility
to the **old** bit **in process** and requires case A's verdict to FLIP while `M2` requires
case B's to stay — a repair nobody can flip is a repair nobody can trust. `L1`–`L3` then
hold the LIVE tree: distributing implies paged, at least one collection does **not**
distribute so the two bits are not the same set, and `--authority` still exits 0. **Rung R1
throughout** (`0047`) — constructed fixtures under `.cache/scratch/` and an in-process
rebind, so *the mutation never landed* cannot occur — and row `T1` proves the tree
byte-identical either side

## Output

11 rows PASS/FAIL, exit-code discriminated (`0` all passed · `1` a row failed · `2` the
control itself is broken)
