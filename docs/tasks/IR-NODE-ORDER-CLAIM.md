# IR-NODE-ORDER-CLAIM: a compaction pass documents an IR invariant the tree does not satisfy

## Metadata

- Tree ID: `IR-NODE-ORDER-CLAIM`
- Status: `active`
- Roadmap lane: `Quality / signoff-grade emission — generator correctness`
- Created: `2026-08-30`
- Last updated: `2026-08-30`
- Owner: repo-local workflow (opened on a measured falsification found while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`)

## Goal

`ir::compact::compact_node_ids` states, in a comment that explains *why* its remapping is
correct:

> Order-preserving so topological order is preserved. Operands of any Gate keep
> `new_id < parent_new_id` because they had `old_id < parent_old_id` (**IR invariant**).

**The parenthesised invariant does not hold.** This tree owns the gap: establish what
actually depends on node order, then either restore the invariant, weaken the claim to what
is true, or record that nothing depends on it.

## The measurement that opened this tree

`2026-08-30`, default knobs, `dynamic_decision_operand_prob` **off** — so this is the
default artifact and not a knob-reachable state:

- seed 1: gate **665** (`And`) reads operand **823**;
- seed 1, with the knob at `1.0`: gate **74** (`Or`) reads operand **828**.

Both are ordinary combinational gates, not the structured gates the knob touches, so the
violation is **pre-existing** and not produced by `UNUSED-BITS-OF-SIGNAL.4a1a1`'s repair.

**What this does and does not establish.** It establishes that the stated invariant is
false. It does **not** establish that anything is broken: `compact_node_ids` performs a
consistent renumbering either way, and a module whose operands are not id-ordered still
emits legal SystemVerilog, because continuous assignments are order-independent. What is
wrong today is the **claim** — and a false claim in a comment that exists to justify a
correctness argument is worth exactly as much as the argument it justifies.

**Why it matters beyond tidiness.** `operand_id < gate_id` is the cheap, obvious guard for
*"can this node transitively read that node?"*, and it is unsound here.
`UNUSED-BITS-OF-SIGNAL.4a1a1` reached for it, measured it false, and had to take a strictly
stronger route — substituting only a **leaf endpoint**, whose fan-in is empty. The next
author to reach for the id comparison will find the same comment asserting it is safe.

## Non-Goals

- **Not a renumbering pass.** Restoring the invariant by topologically sorting the IR is one
  possible treatment among several, and it changes every emitted artifact.
- **Not a claim that a defect exists.** No incorrect output has been attributed to this. The
  tree may legitimately conclude that nothing depends on node order and that the fix is to
  the comment.
- **Not the acyclicity question.** Whether the combinational graph has a cycle is a
  different property, asserted directly by
  `dynamic_decision_operand_repair_introduces_no_combinational_cycle`; a module can be
  acyclic and not id-ordered, which is exactly the state measured here.

## Acceptance Criteria

- The population is measured: how many gates violate the ordering, in how many modules, at
  default knobs — with denominators.
- The **producer** is attributed: which pass or construction step creates a
  higher-id operand, established by measurement rather than by reading.
- Everything that depends on node order is enumerated — emission order, the projection
  surfaces (`function` / `task` / `generate` / `always_comb`), `compact_node_ids`' own
  argument — with the answer for each.
- The claim in `compact_node_ids` is made true, or narrowed to what is true, with the
  reason recorded.

## Task Tree

- ID: `IR-NODE-ORDER-CLAIM`
  Status: `active`
  Goal: `The comment justifying compact_node_ids' order-preservation says something true, and anything that relies on node order is known.`
  Children: `IR-NODE-ORDER-CLAIM.0`, `IR-NODE-ORDER-CLAIM.1`, `IR-NODE-ORDER-CLAIM.2`

- ID: `IR-NODE-ORDER-CLAIM.0`
  Status: `done`
  Goal: `Register this tree: a load-bearing comment states an IR invariant that two measurements falsify, and the next author to trust it will build an unsound guard on it.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement is recorded with an explicit statement of what it does NOT establish.`
  Verification: `DONE 2026-08-30. Registered from a falsification measured while implementing UNUSED-BITS-OF-SIGNAL.4a1a1, which needed to know whether a node with a smaller NodeId could transitively read a given gate. MEASURED at default knobs with the knob OFF -- the default artifact: seed 1, gate 665 (And) reads operand 823; and with the knob at 1.0, gate 74 (Or) reads operand 828. Both are ordinary combinational gates rather than the structured gates the knob touches, so the violation is PRE-EXISTING. WHAT IT DOES NOT ESTABLISH, stated rather than left implied: nothing is known to be broken. compact_node_ids renumbers consistently whether or not the input is ordered, and a non-ordered module still emits legal SystemVerilog because continuous assignments are order-independent. What is wrong is the CLAIM. THE COST IS ALREADY PAID ONCE: .4a1a1 reached for operand_id < gate_id as its acyclicity guard, found it false, and had to take the strictly stronger leaf-endpoint route instead -- and the comment that misled it is still there for the next author. NOT FIXED HERE: attributing the producer and enumerating what depends on node order is .1's, and any repair that renumbers changes every emitted artifact.`
  Commit: `this IR-NODE-ORDER-CLAIM.0 commit`

- ID: `IR-NODE-ORDER-CLAIM.1`
  Status: `pending`
  Goal: `Measure the population and attribute the producer: how many gates violate the ordering, in how many modules, and which pass or construction step creates a higher-id operand.`
  Acceptance: `TWO INSTANCES ARE NOT A POPULATION and this leaf must not rule on .0's pair. State, at default knobs over a seed sweep: how many gates read an operand at or above their own id, out of how many gates, in how many of how many modules. THEN ATTRIBUTE, BY MEASUREMENT AND NOT BY READING: the candidates are the operand rewrites in ir::compact (fold_proven_gates' remap, merge_equivalent_gates' remap, the associative flatteners) and any construction-time in-place rewrite. The discriminating experiment is leave-one-active, not disable-one -- 0122 (D) records why that distinction cost this repository three wrong answers, and the cost of relearning it is the same here. THE COUNT IS THE SUBJECT: report the violating-gate count under each configuration, never a pass/fail. A PRODUCER WITH A FLOOR: assert the gate denominator beside the hit count, because a scan that matched nothing reports the same comfortable zero as a clean tree. DO NOT WRITE A FIX -- .2 rules it.`
  Verification: `pending`
  Commit: `pending`

- ID: `IR-NODE-ORDER-CLAIM.2`
  Status: `pending`
  Goal: `Enumerate what depends on node order, then rule: restore the invariant, narrow the claim, or record that nothing depends on it.`
  Acceptance: `THE ENUMERATION COMES FIRST AND IT IS THE LEAF'S REAL WORK. At least: emit/sv.rs's statement order; the projection surfaces that lower a cone into PROCEDURAL code, where order is NOT free (function / task / cone-function / multi-output-task / always_comb); compact_node_ids' own correctness argument; and any consumer that walks m.nodes assuming operands precede their gate. For each, state whether it is affected and how it was checked. THEN RULE. (i) Restore the invariant by topologically renumbering -- total, and it changes EVERY emitted artifact, so it is an intended output change under COMMIT.md's snapshot-acceptance protocol and needs its own justification beyond tidiness. (ii) Narrow the comment to what is true and state what compact_node_ids actually guarantees (a consistent renumbering), which costs nothing and fixes the thing that is actually wrong. (iii) Assert the invariant somewhere so it cannot silently rot -- only honest if (i) makes it true first. IF THE ANSWER IS THAT NOTHING DEPENDS ON IT, SAY SO PLAINLY AND CLOSE THE TREE: a false comment removed is a real repair, and inventing work to justify the tree would be worse than closing it.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `IR-NODE-ORDER-CLAIM.1` | `pending` | Measure and attribute before ruling. `.0` has two instances and no denominator, and no producer. |
| 2 | `IR-NODE-ORDER-CLAIM.2` | `pending` | The ruling, which depends on what turns out to consume node order — and the honest outcome may be to narrow a comment and close. |
| — | `IR-NODE-ORDER-CLAIM.0` | `done` | **Registered `2026-08-30`.** `compact_node_ids` calls `operand_id < gate_id` an IR invariant; measured false on the **default** artifact at seed 1 (gate 665 reads operand 823). |

## Decisions

- `2026-08-30` (`.0`): **A comment that justifies a correctness argument is worth what the
  argument is worth.** `compact_node_ids`' remap is fine either way, so nothing visibly
  broke — which is exactly why the claim survived. The cost lands on the *next* reader:
  `UNUSED-BITS-OF-SIGNAL.4a1a1` needed precisely this property, took the comment at its word,
  and only found out because it wrote a test for it.
- `2026-08-30` (`.0`): **The finding is a falsification, not a defect, and the record says so
  in both directions.** Publishing this as *"the IR is broken"* would be an over-claim; filing
  it as *"a comment is stale"* would be an under-claim, because the invariant is the natural
  guard for a reachability question and its absence is what forced a stronger design one
  leaf earlier.

## Open Questions

- **Does any procedural projection depend on it?** Continuous assignments are
  order-independent, but `function` / `task` / `cone-function` / `always_comb` lowering emits
  statements whose order can matter. `.2` owes the answer per surface.
- **Is the violation reachable at construction, or only through the cleanup passes?** `.1`'s
  attribution decides whether *"operands precede their gate"* was ever true of a finished
  module, or only of one mid-construction.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-30` | `IR-NODE-ORDER-CLAIM.0` | An assertion over every gate's operands in `tests/pipeline.rs`, run against the knob-off control and the knob-on arm at default knobs, seeds 1–8; the temporary control-arm probe reverted afterwards and the tree verified clean. | **The stated IR invariant is false on the default artifact.** Seed 1, knob **off**: gate 665 (`And`) reads operand 823. Knob on: gate 74 (`Or`) reads operand 828. Both ordinary combinational gates, so the violation is pre-existing rather than knob-induced. Recorded with an explicit statement that **no defect is attributed** — `compact_node_ids` renumbers consistently either way and the emitted SV stays legal; what is wrong is the claim. `UNUSED-BITS-OF-SIGNAL.4a1a1` consequently took the strictly stronger leaf-endpoint guard rather than the id comparison. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `IR-NODE-ORDER-CLAIM.0` | `IR-NODE-ORDER-CLAIM.0 — a comment states an IR invariant the tree does not satisfy` | Registers this tree from a falsification measured while implementing `UNUSED-BITS-OF-SIGNAL.4a1a1`. **No `src/` change.** |

## Changelog

- `2026-08-30`: **Created, from a guard that turned out to be unsound.**
  `UNUSED-BITS-OF-SIGNAL.4a1a1` needed to know whether a lower-id node could transitively read
  a given gate. `ir::compact::compact_node_ids` says it cannot, in a comment calling
  `operand_id < gate_id` an *IR invariant*. Measured false on the default artifact at seed 1.
  The repair took a stronger route; the comment is still there.
