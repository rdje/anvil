---
id: the-invariant-is-false-nothing-depends-on-it-and-the-weaker-true-one-is-gated
title: The invariant is **false** and nothing depends on it — so it is narrowed, and the weaker one that IS true gets the gate
answers:
  - "why does anvil not topologically renumber its ir node arena"
  - "is operand_id < gate_id an invariant of anvil's ir"
  - "what does compact_node_ids actually guarantee about node order"
  - "why is it safe that anvil gate operands can have higher node ids"
  - "which anvil pass depends on ir node order"
  - "why does anvil's metrics depth pass not under-report max_gate_depth"
  - "would returning the first duplicate instead of the last fix anvil's node order"
  - "does changing which duplicate constant intern_constant returns change emitted rtl"
date: 2026-09-01
status: accepted
tags: [decision, ir, cleanup-passes, emission, metrics, rejected-alternatives, honest-limits, by-construction]
evidence: src/ir/compact.rs `compact_node_ids` step 3 (the narrowed comment this record rules on) + `fold_mixed_associative_constants` (the producer) + `rebuild_instance_tables` (why the dedup table holds more than the cap allows); src/ir/intern.rs `intern_constant` (the two branches, and `max_ast_instances` defaulting to 1 in src/config.rs); src/emit/sv.rs `node_ref` (the fact the whole ruling rests on -- a Constant renders as an inline literal); src/ir/cone_function_emit.rs (the post-order fan-in walk that derives topological order rather than assuming it); src/metrics.rs combinational-depth pass (the one order-dependent consumer); tests/pipeline.rs `ir_node_order_outranking_operands_are_constants` (the gate this record installs) + `ir_node_order_metrics_depth_is_order_independent` + `ir_node_order_violation_census`; scripts/ir_node_order_attribution.py (the producer of every attribution figure); docs/tasks/IR-NODE-ORDER-CLAIM.md (`.0` registration, `.1` population, `.1a` correction, `.2a` enumeration, `.2b` this ruling); docs/decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md (§(D), the discriminating-experiment rule this tree broke and then applied)
reverify: "grep -qF 'PRESERVES whatever' src/ir/compact.rs && grep -qF 'THAT PREMISE IS FALSE' src/ir/compact.rs && grep -qF 'fn ir_node_order_outranking_operands_are_constants' tests/pipeline.rs && grep -qF 'Node::Constant { width, value } => const_literal(*width, *value),' src/emit/sv.rs && grep -qF 'order (children before parents) for the function body' src/ir/cone_function_emit.rs && grep -qF 'depth[*o as usize]' src/metrics.rs   # SIX STRUCTURAL LEGS, and together they ARE the ruling rather than decoration. Legs 1-2 are the narrowed comment and its explicit statement that the old premise was false -- if the old sentence comes back, this record is describing a tree that no longer exists. Leg 3 is the gate on the weaker invariant, which is the only thing standing between a future non-constant operand and a silent under-report. Legs 4-6 are the three facts the ruling REASONS FROM and that a reader must be able to re-check without running anything: a Constant renders as an inline literal (so it needs no statement, wire or depth entry), the procedural projections derive their own topological order (so they cannot be broken by an unsorted arena), and metrics.rs's depth pass reads an operand-indexed accumulator in an ascending walk (so it is the one consumer that CAN be). NO POPULATION FIGURE IS RE-DERIVED HERE: those need a built binary and a seed sweep, which is the ineligible half 0117 measures. Their commands are in the ## Re-derivation section. DATED OBSERVATION per 0114, 2026-09-01: the class is 0.41-0.52 % of gates over three 40-seed windows, 540 of 540 outranking operands are Constant, the vec.first() treatment reaches 197 -> 34, and metrics depth agreement is 40/40."
---

# 0127 — The invariant is false, nothing depends on it, and the weaker true one is gated

- Date: `2026-09-01`
- Status: accepted
- Owning tree: `IR-NODE-ORDER-CLAIM.2b`

## Context

`ir::compact::compact_node_ids` justified its remap with a parenthesised *"(IR invariant)"* —
that a `Gate`'s operands always carry a smaller `NodeId` than the gate. `.0` falsified it at two
seeds; `.1` measured the population and attributed the producer; `.1a` corrected `.1`'s mechanism
on an owner challenge; `.2a` enumerated every consumer of node order. This record rules.

**What is true, measured.** The class is **0.41–0.52 % of gates** in **32–36 of 40** default-knob
modules over three seed windows. **540 of 540** outranking operands are `Node::Constant`. The sole
necessary producer is `fold_mixed_associative_constants`, and the mechanism is a **value-keyed
dedup table handing back the newest duplicate**: `intern_constant`'s reuse branch returns
`vec.last()`, and `rebuild_instance_tables` repopulates `const_instances` from the arena in
ascending id order **without applying `max_ast_instances`**, so `last` is the highest id
(**244 of 244** reuse cases).

## Decision

### (a) Option (i) — restore the invariant by topologically renumbering — is REFUSED

It changes **every emitted artifact** to establish a property `.2a` measured that **nothing
depends on**. `README.md`'s third principle makes byte-identical output a guarantee, not a
preference; spending it needs a beneficiary, and the enumeration found none.

### (b) Option (iv) — `intern_constant` returning `vec.first()` — is REFUSED, WITH THE NUMBER

`.1a` raised this and declined to estimate it. Declining to measure what is measurable is not
humility, so it was measured — substituted through `negative_control.sh`, tree restored:

| | violating gates | modules | gate denominator |
| --- | --- | --- | --- |
| shipped (`vec.last()`) | **197** | 35 / 40 | 37,809 |
| treated (`vec.first()`) | **34** | 21 / 40 | 37,812 |

It recovers **83 %** and **does not reach `0`** — so it does not make the strong invariant true
and buys no gate. Its cost is real and was read off the **byte-identity oracle** rather than
argued: `tests/snapshots.rs` moves **3 of 6** snapshots. Every change is **commutative-operand
reordering** (`mux_20 ^ and_75 ^ 3'h4` → `3'h4 ^ mux_20 ^ and_75`), because `dynamic.sort_unstable()`
orders operands by id and a lower-id constant sorts to the front. Semantically neutral, textually
real. **Paying an intended-output change for 83 % of a property nothing consumes is the wrong
trade**, and it is refused on that arithmetic rather than on taste.

### (c) THE RULING — narrow the claim to what the pass guarantees, and gate the invariant that is true

`compact_node_ids`' mapping is **monotone**: survivors are visited in ascending old index and take
the next available new index, so `old_i < old_j` ⟹ `new_i < new_j`. **That is the whole guarantee,
and it is enough** — the pass preserves whatever order it is given and never needs to know what
that order is. It maps a violation forward unchanged exactly as it maps a well-ordered pair
forward unchanged. The comment now says this, and says explicitly that the old premise was false.

**And the weaker invariant that IS load-bearing is now gated:**

> a gate's operands precede it, **unless the operand is a `Node::Constant`**.

This is `.2`'s option (iii) — *assert it so it cannot rot* — becoming honest by a route `.2` did
not anticipate. `.2` said (iii) was *"only honest if (i) makes it true first"*, which is correct
**of the strong invariant**. The weak one is true today without (i), and it is precisely what the
consumers rely on:

- `emit/sv.rs`'s `node_ref` renders a `Node::Constant` as `const_literal(width, value)` — an
  **inline literal**, needing no statement, no wire and no name. A constant operand is invisible
  to statement ordering.
- `metrics.rs`'s combinational-depth pass never assigns a `depth[]` entry to a non-gate, so a
  constant reads `0` whether visited or not.

`ir_node_order_outranking_operands_are_constants` is the tripwire. Both of its floors were made
to go **RED on purpose** (`negative_control.sh probe`, exit 101, tree restored byte-identical):
widening the predicate so non-constants qualify fires the offender assertion, and making the class
unreachable fires the vacuity floor — so a window that stopped sampling the class cannot pass
silently.

### (d) Why this is not "a comment fix"

The premise was the natural guard for *"can this node transitively read that one?"*, and
`UNUSED-BITS-OF-SIGNAL.4a1a1` reached for it, found it false, and paid for a stronger design. What
lands here is not the removal of a wrong sentence but the **replacement of a false invariant with
a true one that has a gate**, plus the measured reason the false one was harmless.

## Consequences

- The arena is a valid DAG that is **not stored in topological order**, and that is now documented
  as the state of affairs rather than contradicted by a comment.
- `metrics.rs` keeps its ascending depth pass. It is sound **because of what the class is made
  of**, not because of its own design — a dependency it does not know it has, now watched by
  `ir_node_order_metrics_depth_is_order_independent` (**40/40**, deepest 94).
- A future non-constant outranking operand is a **hard test failure**, not a silent
  under-report. That is the whole value of this ruling.

## Honest limits

- **The population is the flat DUT lane at default knobs.** `hierarchy_depth > 0`, the curated
  knob profiles and the microdesign / frontend lanes are **unmeasured**, and this ruling does not
  claim them.
- **`540 of 540` is an observation over three 40-seed windows, not a proof.** Nothing in the IR
  *forces* an outranking operand to be a constant; the gate exists precisely because the property
  is empirical.
- **The `first()` measurement is one run of one treatment.** It says what that substitution does
  to this population; it does not enumerate the treatment space.

## Re-derivation

```bash
cargo test --test pipeline ir_node_order -- --nocapture      # the three gates + the census
python3 scripts/ir_node_order_attribution.py --self-test     # 8 rows
python3 scripts/ir_node_order_attribution.py --attribute-intern
IR_NODE_ORDER_SEED_START=40 cargo test --test pipeline ir_node_order_violation_census -- --nocapture
```
