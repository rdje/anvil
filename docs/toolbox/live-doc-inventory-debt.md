# `scripts/live_doc_inventory.py --debt`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

a surface past a declared target with **no owned remediation**, a debt baseline that was
quietly **raised**, a bound raised under a debt entry, an **empty** debt declaration, debt
pinned against a limit that does not exist, or a shrunk surface whose baseline was left
standing — the ratchet running backwards. Owner ids are **resolved** against `docs/tasks/`,
never trusted; each record's state is recomputed from its **own pinned baseline**, so a
pinned historical fact cannot go stale into a live claim. **Since `.5b` it covers all four
limit kinds, on a dimension DERIVED from the kind** — `fixed_aggregate` → `aggregate_axes`,
`partitioned`/`operation_bounded` → `per_part`, `authority_governed` → `navigation` —
because *"past a milestone"* does not generalize to three classes that mint no milestone,
while the doctrine's actual requirement (an **exact measured baseline** against a limit)
does. `--prev-registry` points the across-time clauses at a constructed prior instead of
`git show HEAD:` — a rung-R1 control with no substitution to mis-apply, and the only way to
reach them in the commit that pins a record **SINCE `-4.3b3b` IT ALSO HOLDS THE ALLOWANCE'S
DENOMINATOR**
([`0097`](../decisions/0097-an-empty-sample-reaches-the-allowance-not-the-ceiling.md)): a
**positive** `allowance_bytes` on a surface with **zero** growth commits is a breach,
because such a figure cannot have been measured on that surface and the only ways to get one
are to borrow or to invent. `0085` made the allowance's **dimension** binding; this is the
other half. **Measured rather than argued** — each of the eight ordinary quanta this class
can offer (1,656–4,415 B) borrowed onto the two zero-sample records in turn reads `+ALLOW
OVER` on **12 of the 16** pairings, so the verdict depends on *which sibling the figure came
from*. **One-sided by construction**, which is the whole cry-wolf defence: an allowance of
`0` beside a large sample is conservative rather than wrong, so only the direction that
cannot be right is asserted — `part_change_gate.py`'s choice about a field that may shrink.
The profile is read **only when the allowance is positive**, so a compliant record costs
nothing; the mode goes **0.35 s → 1.17 s**

## Output

per-surface dimension, pin state, live state, baseline, actual, drift, ceiling, owner; plus
the records where **baseline + one owned allowance does not fit below the ceiling**
