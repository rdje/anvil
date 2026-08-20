# `scripts/lane_frontier_census.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**which roadmap LANES still have registered, workable leaves — and which have run dry.**
`docs/TASK_TREE.md` *PNT Selection Rules* tell a session to pick the first eligible leaf in
the first active tree, and nothing reported what that instruction was choosing **from**, so
PNT keeps landing wherever the leaves are. Measured `2026-08-15`: **91 trees, 73 lanes, 20
families, 38 workable leaves** — `Workflow` **30 (78.9 %)**, with `Live-doc hygiene` **92.1
% governance**; `Capability` **2** (one deferred on external tooling) and **`Usability`
ZERO** across 6 lanes with 3 live trees. **Three legs, never summed:** COVERAGE (every tree
carries `- Roadmap lane:` — the derivation's own floor, since lane is read per tree and
**never** from a list here), WORKABLE, FAMILY. **THE TREE-STATUS FILTER IS THE LEG TO
UNDERSTAND**: the `sealed` predecessor carries **20** `pending` leaves *correctly* — `-2.1`
adopted them under successor ids and `0062`/`0064` forbid re-statusing a sealed record — so
a census reading NODE status alone reports that lane at **42** instead of 22 and the
repository at **58** instead of 38. `deferred` is deliberately **not** filtered: a parked
tree still has unfinished work. **The lane field is not a partition** (73 strings / 91
trees), so *"this lane is dry"* is the **normal** end state; the **family** prefix is where
the question is well-posed, and it is derived from the field's own punctuation —
near-synonyms (`Docs`/`Documentation`) are **reported as they are**, because normalizing
them would be the hardcoded list this instrument may not have. **NOT a gate, and that is the
ruling rather than an omission**: 16 of 20 families are dry and nearly all *should* be, so a
dryness gate fires on the majority of its subject for the correct reason

## Output

the three legs, then every workable leaf by lane and every stranded one. **16 rung-R1
`--self-test` rows**: `A1`–`A7` cover every live prefix shape including a no-space slash
that must **not** split; **`B1`/`B2` hold the sealed trap in both directions** — 2 workable
**and** 20 reported *stranded*, because a silent exclusion is indistinguishable from a
parser bug; `C1` sweeps one tree to **0/1/5** so a leg returning a constant passes none of
the three; `F2` asserts the real repository clean on the coverage floor **first** (§7's
saturated-instrument trap)
