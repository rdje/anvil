---
id: a-guarantee-is-a-property-of-the-node-not-of-the-index-that-answers-for-it
title: A guarantee is a property of the **node**, not of the index that answers for it — so it is repaired at the reader
answers:
  - "why does anvil's dep-bearing terminal picker read the node instead of the signal pool's DepSet"
  - "is anvil's signal pool stale during construction or only after the cleanup passes"
  - "why does anvil not update the signal pool when a cleanup pass rewrites a node in place"
  - "why does anvil not rebuild or revalidate the signal pool after finalize_generated_module"
  - "why does PoolEntry still carry a DepSet if the node already has one"
  - "how many callers does pick_terminal_dep_bearing have on the default dut artifact"
  - "can repair_constant_output_roots install a constant as an output drive root"
  - "which intern_gate short-circuit puts a Node::Constant into the signal pool with non-empty deps"
date: 2026-08-30
status: accepted
tags: [decision, generation, signal-pool, cleanup-passes, by-construction, rejected-alternatives, honest-limits, index-staleness]
evidence: src/gen/pool.rs `PoolEntry.deps` (the copy this record is about) + `SignalPool::of_width`/`iter`; src/gen/cone/terminals.rs `pick_terminal_dep_bearing` (the guarantee, both of its tiers, and the panic that assumes the index) + `pick_terminal_dep_bearing_post_construction` (the local expedient refused here as the general answer) + `node_deps` (the node-side truth) + `try_share` (a same-shaped predicate deliberately left alone); src/gen/module.rs `finalize_generated_module` (the pass order) + `repair_constant_output_roots` (the default-on caller that is the whole live exposure) + `output_root_has_empty_deps`; src/ir/compact.rs `fold_proven_gates` (the post-construction writer) + `flatten_posthoc_associative_gates` (cleared at `.1`); src/ir/intern.rs `intern_gate` (the CONSTRUCTION-time writer -- a short-circuit returns an id the caller did not create) + `fold_constants`; src/gen/cone.rs `build_graph_first` (zero callers -- the dead surface most of the guarantee's construction-time call sites live in); scripts/constant_output_root_census.py (the producer of every figure below); docs/tasks/POOL-INDEX-STALENESS.md (`.0` the registration, `.1` the class, `.2` this ruling, `.3` the implementation); docs/decisions/0124-an-operand-is-substituted-not-filtered.md (§(a), which leans on the guarantee)
reverify: "grep -qF 'm.nodes[node_id as usize] = Node::Constant { width, value };' src/ir/compact.rs && grep -qF 'let replacement = cone::pick_terminal_dep_bearing(g, m, pool, *width, None);' src/gen/module.rs && grep -qF 'pub deps: DepSet,' src/gen/pool.rs && grep -qF 'fn pick_terminal_dep_bearing_post_construction(' src/gen/cone/terminals.rs && [ $(grep -rho 'build_graph_first' --include='*.rs' src tests examples | wc -l) -eq 1 ]   # FIVE STRUCTURAL LEGS, and each one is a REFUSAL this record made rather than decoration. Leg 1 is the post-construction writer that makes the index false; it must keep rewriting in place, because option (ii) was refused and NOT because nobody got round to it. Leg 2 is the one live reader, unchanged: the ruling repairs the helper's predicate, not this call site, so a diff here means .3 deviated from what was ruled and this record must be re-read rather than trusted. Leg 3 is the duplicate still standing: PoolEntry keeps its own DepSet copy, so option (v) -- delete the duplicate -- is recorded as deferred and its absence is asserted rather than assumed. Leg 4 is the local expedient kept for its own caller and refused as the general answer. Leg 5 is the dead construction-time surface: EXACTLY ONE occurrence of build_graph_first in all Rust sources is its definition, so it still has no callers; if this ever exceeds 1 the cost argument below (the guarantee has one live reader on the default artifact) has changed and must be re-measured. NO POPULATION FIGURE IS RE-DERIVED HERE: every number below needs a release binary, two source mutations and 400 process invocations, which sits in the ineligible half 0117 measures. Their producer is in the ## Re-derivation section. DATED OBSERVATION per 0114, 2026-08-30, from scripts/constant_output_root_census.py over 200 modules one per seed at default knobs: 2 of 513 output ports driven by a literal (seeds 3, 38); pool entries naming a Node::Constant under a non-empty DepSet, 4 of 298975 as construction left it (4 of 200 modules) and 6782 of 298975 where the repair reads it (182 of 200 modules); pick_terminal_dep_bearing returned a Node::Constant on 2 of 28 calls, all 28 from the repair and 0 from construction; the construction-time writer is fold_constants at 6 of 77762 short-circuits, with apply_peephole 0 of 61956 and flatten_associative 0 of 21."
---

# 0125 — A guarantee is a property of the node, not of the index that answers for it

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `POOL-INDEX-STALENESS.2`
- Implemented by: `POOL-INDEX-STALENESS.3`

## Context

`gen::cone::pick_terminal_dep_bearing` is the picker Rule 20 names for every position
where a constant source would make the surrounding logic fold at elaboration. Its
documented guarantee is that it *"cannot return a `Constant`"*, and
[`book/src/by-construction.md`](../../book/src/by-construction.md) states the mechanism in
one sentence: *"it skips pool entries with an empty `DepSet`; a `Constant`'s `DepSet` is
empty, so it structurally cannot return one."* Three decision records lean on that
sentence ([`0122`](0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md)
§(d)/§(e), [`0124`](0124-an-operand-is-substituted-not-filtered.md) §(a)).

**The sentence is about the pool, not about the pick.** `SignalPool` stores a *copy* of
each node's `DepSet` at the moment the node is added, and `!e.deps.is_empty()` is the whole
implementation of the guarantee. Any write that changes what a node *is* without rewriting
that copy makes the record false, and the picker then returns exactly what it promises not
to.

`POOL-INDEX-STALENESS.0` found that; `.1` measured the consequence — **2 of 513** output
ports over 200 default-knob modules are driven by a literal, because the **default-on**
`repair_constant_output_roots` is handed the very thing it exists to remove — enumerated
the exposed readers, and validated a reader-side remedy at `0` **without adopting it**,
because it moves the default artifact. This record is the ruling `.1` deferred.

## The measurement `.2` added — and the fact it corrects

Producer: `scripts/constant_output_root_census.py`, 200 modules, one per seed, at default
knobs. The baseline arm reproduces `.1` exactly — **2 of 513** ports, seeds **3** and
**38**, the same two drivers — so the new arms sit on a re-derived floor rather than beside
one.

**`.1` told `.2` to measure its starting fact rather than assume it, and it was right to.**
The fact was: *"during construction no node has been rewritten in place, so a `Constant` is
already excluded by the pool's own empty-`DepSet` record."* Measured on the **index** — a
pool entry naming a `Node::Constant` while recording a non-empty `DepSet`, whoever wrote it:

| where the pool is read | contaminated entries | modules |
| --- | --- | --- |
| as **construction** left it | **4** of 298,975 | 4 of 200 |
| where the **repair** reads it | **6,782** of 298,975 | 182 of 200 |

The `4` is not zero, so the guarantee is **not** structurally true at construction either.
The writer is **not an in-place rewrite**, which is why `.0`'s and `.1`'s writer set —
derived from `compact.rs` — could not contain it: `ir::intern::Module::intern_gate` may
**return the id of a node it did not create**, through associative flattening, constant
folding or a peephole rewrite. The caller cannot tell, so it runs its
`if is_new { pool.add(id, width, deps) }` with the `DepSet` of the gate it *asked for*
while the id names a `Node::Constant`. Attributed, per short-circuit:

| `intern_gate` short-circuit | returns a `Constant` under non-empty deps, `is_new` | taken |
| --- | --- | --- |
| `fold_constants` | **6** | 77,762 |
| `apply_peephole` | 0 | 61,956 |
| `flatten_associative` | 0 | 21 |

`6` is an **upper bound** on pool contamination, not the count — not every `intern_gate`
caller adds to the pool — and it bounds the measured `4` from above, which is the only
arithmetic relation the two figures are entitled to. Found by *reading* `intern_gate` and
cleared to one writer by *measuring*, the shape `.1` used on `compact.rs`'s second in-place
rewrite.

**The reader, on the same corpus.** `pick_terminal_dep_bearing` returned a `Node::Constant`
on **2 of 28** calls; **all 28 calls came from the repair** and **0** from construction. On
the default DUT artifact the guarantee has exactly **one live reader, and it is the broken
one**: the construction-time call sites are in `gen::cone::build_graph_first`, which
`ConstructionStrategy::GraphFirst` stopped routing to and which now has **zero callers**,
or behind `dynamic_decision_operand_prob`, which defaults to `0.0`.

**The two halves point opposite ways and both are load-bearing.** The index is *broadly*
wrong — 2.3 % of entries, 91 % of modules — and the artifact is *barely* wrong — 0.39 % of
ports. Neither number is the other's evidence: what separates them is that almost nothing
reads the index. A treatment sized on the artifact figure alone would be sized on an
accident of call frequency.

## The options

`.2`'s acceptance named four and said the leaf owed the enumeration. There are seven.

- **(i) The picker's admissibility becomes a property of the node.** `!e.deps.is_empty()`
  gains `&& !matches!(m.nodes[e.node as usize], Node::Constant { .. })`. Local, total over
  every caller, and validated by `.1` at **0**.
- **(ii) Every writer updates the pool.** The pass that rewrites a node in place also
  rewrites the record.
- **(iii) The pool is revalidated or rebuilt once, after the cleanup passes.**
- **(iv) The guarantee is documented as construction-time-only and each post-construction
  caller carries its own check** — what `UNUSED-BITS-OF-SIGNAL.4a1a1` did as a local
  expedient.
- **(v) The duplicate is deleted.** `PoolEntry` stops carrying `deps`; the pool becomes a
  `(node, width)` index and every dependency question goes to `cone::node_deps`. There is
  then no copy to go stale.
- **(vi) The repair validates its own result.** `repair_constant_output_roots` asserts its
  replacement is not a `Node::Constant`. Not a treatment — a floor, composable with any of
  the above.
- **(vii) The dead enforcement surface is retired.** `build_graph_first` and its exclusive
  callees hold most of the guarantee's construction-time call sites and have no callers;
  removing them shrinks the surface the guarantee must hold over.

## The ruling

**Adopt (i), with (vi) as its floor. Refuse (ii), (iii) and (iv). Defer (v) and (vii) to
their own owners.**

**(i) is adopted because it is the only option that makes the guarantee true where the
guarantee is stated.** The promise is about a returned *node*; enforcing it on that node is
the direct implementation rather than a compensating one. It is total over callers, so it
cannot be re-opened by adding one — which is precisely how this defect arrived, since
`repair_constant_output_roots` was a caller added after the sentence was written. And its
cost on the default artifact is **measured, not argued**: one live reader, 28 calls, two of
them wrong.

Two things the implementation owes, both consequences of what was measured rather than
caution:

1. **Both tiers, and the second one is a new claim.** `.1`'s validated mutation patched
   tier 1 only. Tier 2 — the width-adapter fallback — filters the *source* entry with the
   same predicate, so it can adapt **from** a literal and mint a gate whose recorded deps
   are non-empty. Extending the fix there is right and is **not covered by `.1`'s `0`**;
   `.3` measures it rather than inheriting it.
2. **The picker's `panic!` and the eight guards must agree with it.** The panic asserts the
   pool always holds a dep-bearing entry, and `src/gen/hierarchy.rs` pre-checks the same
   predicate at eight sites before calling. If the picker narrows and a guard does not, the
   guard can pass while the picker finds nothing — turning a silent defect into an abort.
   The predicate is therefore factored into **one** named function that guard and picker
   both call. On the measured evidence no such divergence fires today, since the guards run
   during construction where contamination is 4 of 298,975; that is a reason to make it
   structural, not a reason to skip it.

**(ii) is refused on two independent grounds, and the second is fatal.** The layering: the
pool is a `gen`-layer structure and `ir::compact` is the IR layer, so this option hands the
IR passes a generator data structure to keep in sync. The arithmetic: **the writer set is
not enumerable from `compact.rs`**. `.2` measured a construction-time writer in
`ir::intern`, which is not an in-place rewrite at all and which no derivation over
`compact.rs` — including this census's own `--self-test` row `S9` — could have produced.
An option whose correctness is *"every writer remembers"* is refused the moment the writer
set turns out to be open.

**(iii) is refused because it re-creates the defect one level up.** A revalidation pass
makes the index true *at a point in the pass order*; the property being repaired is that
the index is true *whenever it is read*. The next pass inserted after the revalidate
re-opens it silently, exactly as `repair_constant_output_roots` re-opened the original
sentence. It is also the more expensive of the two: an O(pool) walk per module — 298,975
entries over this corpus — against a per-candidate variant check on 28 calls.

**(iv) is refused, as `.2`'s acceptance already required, and the measurement strengthens
the refusal.** It leaves the shipped default-on caller broken until someone edits it, which
is the state this tree exists to end. And *"construction-time-only"* is now known to be
false as well: the guarantee lapses at construction too, on 4 of 298,975 entries. A
document recording it would have recorded something untrue.

**(v) is right in principle and out of proportion here.** One fact stored twice is one fact
too many (`feedback_full_factorization`), and it is the only option that removes the
*possibility* of divergence rather than an instance. But it touches roughly fifty
`pool.add` sites and, more importantly, the **write** path: `make_width_adapter` reads the
recorded `src_deps` and propagates it into a freshly interned gate, so deleting the field
changes what gets built and not merely what gets picked. It gets its own tree.

**(vii) is a separate subject with its own risk.** It is a deletion of shipped code and it
is not what this tree measured; it also carries a live documentation defect, since Rule 20's
*"Construction-time enforcement"* section describes call sites that no strategy reaches.
Registered separately rather than folded in here.

## Consequences

- **The default artifact moves, and that is intended.** `.1` validated the reader-side
  remedy at `0` constant-driven output ports; adopting it changes at least seeds 3 and 38.
  `tests/snapshots.rs` is expected to fail, and under `COMMIT.md`'s snapshot-acceptance
  protocol that is an **intended output change**: review the `.snap` diff, accept
  deliberately, land it in the same slice as the cause. A snapshot failure here is not
  evidence against the fix and must not be treated as one without reading the diff.
- **`0122` §(d)/§(e) and `0124` §(a) become true rather than lucky.** They lean on the
  guarantee; after `.3` it holds because the picker reads the node, not because nothing has
  rewritten it yet.
- **`pick_terminal_dep_bearing_post_construction` stays.** Its *other* difference —
  admitting only leaf endpoints, so a substitution into a gate's operand list cannot close a
  combinational loop — is not addressed here and is still needed by its caller. What (i)
  removes is the need for a **second entry point to answer the dep-bearing question**; the
  acyclicity question remains its own.
- **`pick_terminal` and `try_share` are deliberately unchanged.** Both read the same
  possibly-stale field, and neither promises anything a stale record can break:
  `pick_terminal` may return a constant from tier 2 or mint one at tier 4, so a stale tier-1
  entry degrades a *preference*, not a guarantee; `try_share` runs during construction. They
  are named here so their absence from `.3` is a decision rather than an oversight.

## Honest limits

- **The corpus is one leaf module per seed at default knobs.** Hierarchical designs run the
  same `finalize_generated_module`, so the exposure is present there and is **unmeasured**;
  the hierarchy lane also has construction-time callers this corpus never exercises.
- **`0` construction-time calls is a property of the default knobs, not of the code.**
  Raising `dynamic_decision_operand_prob`, or any future strategy that routes to the
  pool-mode builders, adds readers — which is an argument *for* the total fix and against
  sizing it on today's call count.
- **The construction-time contamination is bounded, not explained.** `6` upper-bounds `4`;
  which four of the six reach a `pool.add` is not measured, and nothing here needs it to be.
- **Nothing watches this.** No gate can see a stale index: the property is a relation
  between a record and a node at a moment inside one run, and
  `DOCTRINE_ENFORCEMENT.md` §4(3)/(4) forbids a check that executes the generator. (vi)'s
  floor is the whole treatment for *"it happened again"*, and it only fires where the repair
  fires.

## Re-derivation

```bash
python3 scripts/constant_output_root_census.py --self-test          # 15 rows, no binary
cargo build --release
python3 scripts/constant_output_root_census.py --seeds 200                          # 2 of 513
python3 scripts/constant_output_root_census.py --seeds 200 --guarantee-exposure     # the index + the reader
python3 scripts/constant_output_root_census.py --seeds 200 --attribute-construction # the construction writer
python3 scripts/constant_output_root_census.py --seeds 200 --attribute              # the remedy, at 0
```

Every mutating mode is applied and reverted through `scripts/negative_control.sh`, which
refuses a substitution that matches nothing — so a number here cannot come from an
experiment that never ran. Check `git status` after any run regardless: the instrument says
so itself, and it is not a gate.
