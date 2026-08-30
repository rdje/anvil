# POOL-INDEX-STALENESS: the signal pool is a stale index after the cleanup passes

## Metadata

- Tree ID: `POOL-INDEX-STALENESS`
- Status: `active`
- Roadmap lane: `Quality / signoff-grade emission — generator correctness`
- Created: `2026-08-30`
- Last updated: `2026-08-30`
- Owner: repo-local workflow (opened on a measured defect found while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`)

## Goal

`gen::cone::pick_terminal_dep_bearing` is documented as *"guaranteed to return a
dep-bearing node"* and is relied on, in three decision records, as **structurally unable to
return a `Node::Constant`**. That guarantee holds during construction and **lapses after
`finalize_generated_module`'s cleanup passes have run.** This tree owns the gap: bound it,
rule the treatment, and close it.

## The measurement that opened this tree

`ir::compact::fold_proven_gates` rewrites a provably-exact gate into a `Node::Constant`
**in place** — the `NodeId` does not change — and `SignalPool`'s entry for that id keeps
the `DepSet` recorded when the node was added. So the pool's `!e.deps.is_empty()` filter,
which is the *whole* mechanism behind the guarantee, is reading a record of what the node
**used to be**.

Two callers sit downstream of those passes, and both are affected:

| caller | default | consequence |
| --- | --- | --- |
| `gen::module::repair_constant_output_roots` | **on** | installs a `Node::Constant` as a drive root — precisely the defect it exists to repair |
| `gen::module::repair_static_fold_decision_operands` (`.4a1a1`) | off (`dynamic_decision_operand_prob`) | leaves the structured gate statically folded — the defect it exists to repair |

**Measured `2026-08-30`, and the default-on one is measured on the default artifact.** Over
200 default-knob seeds, `repair_constant_output_roots` was handed a node that had become a
`Node::Constant` on **2** seeds (3 and 38) — so on those the "repair" replaced a constant
output root with a constant. On seed 5 the opt-in sibling was handed one for **4 of 10**
repairs.

**The 4-of-10 figure is not the same rate as the 2-of-200 figure and must not be read as
one.** They count different things (repairs versus seeds) on different call frequencies;
`.1` owes both denominators properly.

## Non-Goals

- **Not a change to the cleanup passes.** Rewriting a gate into a constant in place is
  correct and is the whole point of `fold_proven_gates`; what is stale is the *index*, not
  the graph.
- **Not a redesign of `SignalPool`.** A pool that revalidates on every read, or one that is
  rebuilt after every pass, is one possible treatment among several and this tree rules
  rather than assumes.
- **Not the `UNUSED-BITS-OF-SIGNAL` objective.** That tree is about emitted RTL computing
  bits nobody reads. This one is about a helper's guarantee lapsing, which that tree
  happened to trip over.

## Acceptance Criteria

- The population is measured, not just the two instances: how often each caller receives a
  stale entry, with denominators stated, over a seed sweep at default knobs.
- Every *other* reader of a pool `DepSet` downstream of the cleanup passes is enumerated,
  so the fix is scoped to a known set rather than to the two callers that happened to be
  noticed.
- The treatment is ruled with the refused options recorded, and the ruling states whether
  the default artifact changes — it almost certainly does, since the candidate set on a
  default-on path moves, so a snapshot change here is an *intended output change* and must
  be accepted deliberately per `COMMIT.md`'s snapshot-acceptance protocol.
- `pick_terminal_dep_bearing`'s doc comment stops asserting a guarantee it does not have
  after construction.

## Task Tree

- ID: `POOL-INDEX-STALENESS`
  Status: `active`
  Goal: `The dep-bearing terminal helper's guarantee is either true wherever it is called, or is documented and enforced as construction-time-only.`
  Children: `POOL-INDEX-STALENESS.0`, `POOL-INDEX-STALENESS.1`, `POOL-INDEX-STALENESS.2`

- ID: `POOL-INDEX-STALENESS.0`
  Status: `done`
  Goal: `Register this tree: a documented structural guarantee lapses after the cleanup passes, and a shipped default-on repair silently fails because of it.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement that opened it is recorded with what it does and does not establish.`
  Verification: `DONE 2026-08-30. Registered from a defect measured while implementing UNUSED-BITS-OF-SIGNAL.4a1a1, which needed the same helper one pass later and found it returning Node::Constant. THE MECHANISM IS THE POOL, NOT THE PICK: fold_proven_gates rewrites a Gate into a Node::Constant IN PLACE, so the NodeId is unchanged and SignalPool's entry keeps the DepSet from when the node was added; the !deps.is_empty() filter that implements the guarantee is therefore reading what the node used to be. MEASURED: repair_constant_output_roots -- DEFAULT-ON -- was handed a node that had become a Node::Constant on 2 of 200 default-knob seeds (3 and 38), so on those seeds the repair replaced a constant output root with a constant; the opt-in sibling was handed one for 4 of 10 repairs on seed 5. The two figures count different things and .1 owes both denominators. NOT FIXED HERE and deliberately so: the fix moves the candidate set on a default path and therefore the emitted artifact, which is an intended output change needing its own ruling and a deliberate snapshot acceptance -- landing it inside an opt-in leaf that owes byte-identity would have been the wrong shape twice over.`
  Commit: `this POOL-INDEX-STALENESS.0 commit`

- ID: `POOL-INDEX-STALENESS.1`
  Status: `pending`
  Goal: `Measure the class before sizing a remedy: how often each downstream caller receives a stale pool entry, and which other readers of a pool DepSet sit after the cleanup passes.`
  Acceptance: `TWO DENOMINATORS, NOT ONE, AND THE LEAF MUST NOT REUSE .0's TWO INSTANCES AS A RATE. .0 measured 2 of 200 SEEDS for the default-on caller and 4 of 10 REPAIRS for the opt-in one; those are different units on different call frequencies and neither is the population. State, per caller: how many calls it makes, how many receive a stale entry, and on how many seeds that changes the artifact. THEN ENUMERATE THE READERS: every site that reads a PoolEntry DepSet, classified by whether it can run after finalize_generated_module's cleanup passes -- the fix must be scoped to a known set rather than to the two callers that happened to be noticed, and pick_terminal (the non-strict sibling) is the first one to check. A PRODUCER WITH A FLOOR, per this repository's habit: a comfortable zero here is exactly what a mis-scoped extractor reports, so the census must state its call count beside its hit count. DO NOT WRITE A FIX IN THIS LEAF -- .2 rules it.`
  Verification: `pending`
  Commit: `pending`

- ID: `POOL-INDEX-STALENESS.2`
  Status: `pending`
  Goal: `Rule the treatment on .1's evidence, and record the refused options.`
  Acceptance: `THE OPTIONS ARE NOT OBVIOUSLY THREE AND THE LEAF OWES THE ENUMERATION, but at least these: (i) the helper reads the NODE rather than the pool record, which is local and total and changes the default artifact; (ii) the passes that rewrite a node in place UPDATE the pool entry, which keeps the index true and is the fix closest to the cause; (iii) the pool is rebuilt or revalidated once after the cleanup passes, which is the coarsest and may be the cheapest to reason about; (iv) the guarantee is documented as construction-time-only and every post-construction caller carries its own check -- which is what .4a1a1 did as a local expedient and is NOT acceptable as the general answer, because it leaves the shipped default-on caller broken. WHICHEVER IS PICKED, THE DEFAULT ARTIFACT ALMOST CERTAINLY MOVES: the candidate set on a default-on path changes, so tests/snapshots.rs will fail. That is an INTENDED output change under COMMIT.md's snapshot-acceptance protocol -- review the .snap diff, accept deliberately, and land it in the same slice as the cause. Do not treat a snapshot failure here as a bug in the fix without reading the diff.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `POOL-INDEX-STALENESS.1` | `pending` | Measure the class before sizing a remedy. `.0` has two instances and no denominator; a treatment ruled on two instances would be ruled on noise. |
| 2 | `POOL-INDEX-STALENESS.2` | `pending` | The ruling. Behind `.1` because the option that is right depends on how wide the reader set turns out to be. |
| — | `POOL-INDEX-STALENESS.0` | `done` | **Registered `2026-08-30`.** A documented structural guarantee lapses after the cleanup passes, and a **default-on** repair silently fails because of it — measured on 2 of 200 default-knob seeds. |

## Decisions

- `2026-08-30` (`.0`): **A guarantee implemented by an index is only as true as the index.**
  `pick_terminal_dep_bearing` cannot return a `Constant` *because the pool never records one
  as dep-bearing* — which is a statement about the pool, not about the pick. Any pass that
  rewrites a node **in place** breaks it silently, and three decision records
  ([`0122`](../decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md) §(d)/§(e),
  [`0124`](../decisions/0124-an-operand-is-substituted-not-filtered.md) §(a)) lean on the
  guarantee without stating that it is scoped to construction.
- `2026-08-30` (`.0`): **The defect was found by a second caller needing the same property
  one pass later.** Nothing observed the first one: `repair_constant_output_roots` has
  shipped default-on and its failure is invisible — a constant output root replaced by a
  constant looks exactly like a repair that had nothing to do.

## Open Questions

- **Does `pick_terminal` (the non-strict sibling) have the same exposure?** It does not
  promise dep-bearing, so a stale entry is not a broken promise there — but it may still
  return a node it believes is a gate. `.1` owes the answer.
- **Is `2 of 200 seeds` material?** A constant output root is a real quality defect (a
  module output tied to a literal), and `repair_constant_output_roots` exists precisely
  because it was judged material. Whether the rate changes that judgement is `.2`'s.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-30` | `POOL-INDEX-STALENESS.0` | A temporary probe in `repair_constant_output_roots` reporting when its replacement is a `Node::Constant`, run over 200 default-knob seeds; the same probe in the `.4a1a1` repair at seed 5; the probes reverted and the tree verified clean afterwards. | **A documented structural guarantee lapses after the cleanup passes, and a default-on repair silently fails because of it.** `repair_constant_output_roots` received a `Node::Constant` on **2 of 200** default-knob seeds; `repair_static_fold_decision_operands` on **4 of 10** repairs at seed 5. Mechanism: `fold_proven_gates` rewrites a gate into a constant **in place**, and the pool entry for that `NodeId` keeps its old `DepSet`. Recorded with both denominators and with an explicit note that they are **not** the same rate. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `POOL-INDEX-STALENESS.0` | `POOL-INDEX-STALENESS.0 — a guarantee implemented by an index is only as true as the index` | Registers this tree from a defect measured while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`. **No `src/` change.** |

## Changelog

- `2026-08-30`: **Created, from a defect the next leaf tripped over.**
  `pick_terminal_dep_bearing`'s *"structurally cannot return a `Constant`"* is a property of
  the **pool**, and `fold_proven_gates` rewrites nodes in place without updating it. The
  opt-in caller that found this could work around it locally; the **default-on** caller
  cannot, and has been silently failing at the one thing it exists to do.
