# `scripts/index_frontier_agreement.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a `docs/TASK_TREE.md` index row that contradicts the tree it advertises** — the sibling of
the leg above, and the gap between them is why this class had no owner:
`frontier_integrity.py` holds a tree against **its own** nodes and never against the row
advertising it. Measured at `-2.28` at **3 of 20 rows**, and **2** by the time `-2.29` ran —
that leaf had repaired this tree's own row in the commit that registered it. Two advertised
**closed** leaves; one read *"None active"* over an ordered `pending` one, **and that is the
direction that costs work**: *PNT Selection Rules* send a session to the index **first**, so
the row makes it skip the tree and that leaf is never picked. **ONLY THE HEAD OF THE CELL IS
READ, and that is the whole cry-wolf defence** — the row contract is *"the leaf that is
NEXT, plus at most one clause saying why"*, and **6 of 20** live rows name closed leaves in
that clause, so *every leaf named must be open* would fire on 6 correct rows. **Generating
the cell was rejected on the contract rather than on taste:** `-2.27` measured the cells at
**0.0 % residue**, which reads as a licence to derive them until you notice the clause is
prose no generator can produce (`CI-GATE-HEALTH`'s is a fact about a push cadence). **The
tree-side answer is the first open ORDERED leaf, never order-1** — 32 trees keep a closed
leaf's order, so `OVERFLOW-DESTINATION-INSTRUMENTATION` correctly advertises `.4` at **order
9**. The tree side is `frontier_integrity.parse` **reused, never forked**, so the two legs
cannot parse one document two ways. Floors at **exit 2** on zero rows, zero claims or zero
resolved trees, distinct from a drift's `1`

## Output

per-drift lines + a totals line; **18 rung-R1 `--self-test` rows**, `P1`–`P6` parsing TEXT
so the extractor is exercised rather than bypassed, `S1` holding convention B silent and
`S3`/`S4` a **prose** frontier silent by construction; run as one leg of `MEMORY-ARCH` on
every commit and in CI
