---
id: a-monotone-front-door-sheds-its-lookup-set-first
title: A monotone front door sheds its LOOKUP set first — the shard boundary is the node id's own token sequence, the bound is reused, and the ORDER in which two sets leave the root is the classification the doctrine asks for
answers:
  - "how should docs/TASK_TREE_INDEX.md be sharded"
  - "what bounds a task-tree index shard"
  - "why is the locator state not a shard boundary for the task index"
  - "may the node id domain be deleted and replaced with a resolution rule"
  - "which of two sets leaves a front door first when it must shard"
  - "what is scripts/task_index_shard_boundary_probe.py"
  - "why does a successor tree id collide with a node id"
  - "where is the byte bound on docs/TASK_TREE_INDEX.md asserted"
  - "is the task-tree index identity table bounded"
  - "does sharding the task index break the front-door completeness clause"
  - "how do I tell whether a record is one of its own inputs"
date: 2026-08-17
status: accepted
tags: [live-document-containment, task-tree, generated-projection, measurement, read-path, honest-limits]
evidence: "scripts/task_index_shard_boundary_probe.py (the tracked producer, 33 rung-R1 --self-test rows); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md leaves -2.6 (the premise re-confirmation that split it), -2.6a (this ruling) and -2.6b (the execution); docs/live-doc-registry.json (the `task-tree-collection-index` record — `root_view` and `shards` both `unmet`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the `generated_projection` row, and *Choose the storage topology from the information role*); docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md (the trie shape and the reused bound); docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md (the one-call-readability derivation); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md and docs/decisions/0059-a-projection-that-must-outlive-its-source.md §(b) (why the removal route is closed here); docs/decisions/0078-a-proved-duplicate-is-removed-with-a-rule-not-a-smaller-table.md (the route-as-a-rule precedent, and the route this record may NOT take); docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md (the test applied to the second, unfired operation); knowledge-map/scripts/check_knowledge_map.sh (the axis the reused bound is enforced on: `wc -c`)"
reverify: "python3 scripts/task_index_shard_boundary_probe.py --self-test   # expect 33/33 with S0 first (the live artifact clears every floor before any constructed row is read). The load-bearing rows are S4/S4b/S4c (the FULL id is what makes the key total — drop it and two ids of one member are UNSPLITTABLE, and S4c pins the rollover collision on constructed input so no row is pinned to today's count), S7/S7b (the registry's named boundary measured EMPTY and the leg proved live in both directions), S3b (the one modelled term, swept, so it is not decoration) and L1/L2 (the live tree's basis and totality — F3/F4 prove a fabrication fires and say nothing about the repository). Then python3 scripts/task_index_shard_boundary_probe.py and QUOTE THE BASIS LINE it prints. Sweep, because a design that works at one value is fitted to it: for b in 16384 32768 65536 131072; do python3 scripts/task_index_shard_boundary_probe.py --bound $b --json; done   # expect the file count to fall monotonically and over/stuck to stay 0 at every value. THE COUNTS DRIFT: every registered node id moves the id-domain bytes, the bucket sizes and the file count, so do NOT pin 822, 32,409, 54 or 18,927. READ THE STABLE CLAIMS: the locator partition has one side; the STATUS partition is fixed at two; the tree id alone is not total and the full id is; the trie leaves 0 nodes over the bound and 0 unsplittable at every swept bound; and the projected root is a fraction of the bound where the id domain alone is nearly all of it. This record is FALSIFIED the day the trie reports a node it cannot split, or the day the locator partition reports more than one side without an archive transition having landed."
---

# 0080 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6a`: a monotone front door sheds its lookup set first

## Context

`docs/live-doc-registry.json` records the `task-tree-collection-index` surface —
`docs/TASK_TREE_INDEX.md`, minted at `.16b1` under
[`0059`](0059-a-projection-that-must-outlive-its-source.md) — with **two of its five**
`generated_projection` requirements `unmet`: a **bounded root view** and **bounded shards**.
Zero shards exist. The requirement has been owned since registration, first by
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.24` and, since the rollover, by `-2.6`.

`-2.6` re-confirmed the adopted premise before ruling, as its acceptance required, and **both
of the measured claims it inherited were false** — one of them a defect in the adopted record
itself. Those two findings are that leaf's, recorded there, and they are *pointed at* here
rather than re-argued ([`0033`](0033-shadow-enumeration-classification.md)); what matters for
this ruling is that they removed two candidate answers before it began. `-2.6` then split
rather than shard, on `-2.5b`/`-2.5c`'s precedent: one child rules, the other executes.

**The measurement is re-runnable, which `.24`'s was not.**
`scripts/task_index_shard_boundary_probe.py` is the tracked producer — five legs, 33 rung-R1
`--self-test` rows — and every figure below comes from it.

> **BASIS: 93 members · 822 node ids · `6d2a8dd`.** The probe prints this line above every
> figure, because this surface is generated from `docs/tasks/` and the commit that registers a
> node id moves everything below it. **This record is NOT one of its own inputs, and that is
> checkable rather than lucky:** the index is a function of the member set, each member's
> `- Status:` / `- Roadmap lane:` / continuation fields and its declared `- ID:` lines. This
> record registers no node id and changes no field the index reads, so its figures reproduce at
> `6d2a8dd` **and** at its own commit — verified by `gen_task_index.py --check` reporting no
> drift. [`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md) and
> [`0079`](0079-a-fixed-depth-target-does-not-bind-a-recursive-index.md) both *were* their own
> inputs, and `0079` published four figures that reproduced at no commit until `-2.40` corrected
> them. The difference is not care; it is which artifact the record's own bytes feed.

## Decision

### (a) THE BOUNDARY — the node id's own token sequence, terminating in the FULL id

Four candidates are disqualified before the fifth is chosen, and none on taste.

| Candidate | Buckets | Worst bucket | Verdict |
|---|---:|---|---|
| **locator STATE** (the registry's own suggestion) | **1** | `live` — 100 % of 93 members | **empty**, and by construction |
| **tree STATUS** (the second reading of it) | **2** | 73 terminal / 20 non-terminal | non-empty but **fixed** |
| **first LETTER** of the tree id | 19 | `s` — 8,357 B (25.8 %) | a letter is not a classification |
| **MEMBER** (the whole tree id) | 92 | 3,465 B (10.7 %) | its index is a second identity table |
| **first TOKEN of the tree id**, as the first level of a trie | 54 | `live` — 7,331 B (22.6 %) | **adopted** |

- **The locator STATE is empty, and empty *by construction* rather than today.**
  `scripts/gen_task_index.py:188` assigns `"state": "live"` as a **literal**; the word can only
  become non-uniform under an archive transition, and `.16b2` chose reclassification to
  `maintained_reference` over exactly that. A partition with one side is not a partition, and
  the registry's own `shards.why_unmet` says as much (*"the split buys nothing"*) — what is new
  is that the emptiness is a property of the generator.
- **The tree STATUS is the other reading of the same suggestion, and it fails differently.** It
  is genuinely non-empty, so it must be refused on its own terms:
  [`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md) §(1) already ruled that a
  **fixed** partition cannot bound a shard, and this one halves a monotone set once and never
  again — the same disqualification that record gave *source COLLECTION*.
- **The first LETTER is disqualified by the doctrine, and here the measurement does NOT carry
  the disqualification.** That difference from `0076` is stated rather than smoothed: there the
  letter boundary's worst bucket was **45.6 %** against the word boundary's 22.1 %, and the
  numbers did most of the work. Here it is **25.8 %** against **22.6 %** — barely coarser, and
  it yields *fewer* files. So the ground is the doctrine's own clause, unaided: *"do not shard
  mechanically by arbitrary line count. Classify the information first."* A letter is a byte; a
  tree id's first hyphen token (`LIVE`, `PHASE`, `SEMANTIC`, `STRUCTURED`) is a topic word the
  reader holding the id already knows. Held by self-test row `S8`, where `LIVE` and `LOCAL` give
  two token buckets and one letter bucket.
- **The MEMBER partition is the finest and is refused on what its INDEX would be.** 92 buckets
  means one index entry per member, which is a second copy of the identity table — a
  [`0033`](0033-shadow-enumeration-classification.md) shadow, and the one thing a projection may
  not add.

**The adopted key is the id's own token sequence** — the tree id's hyphen tokens, then the id's
dot components, then the **full id** — descended as a trie with **path compression**, exactly
`0076` §(1)'s shape. Path compression is correctness rather than optimisation here in a sharper
form than there: **every id of one member shares its whole tree-id prefix**, so a splitter that
treats a non-discriminating level as a dead end declares the largest bucket undividable.

**THE FULL ID IS WHAT MAKES THE KEY TOTAL, AND THE COLLISION IS LIVE.** Measured in three steps:
the tree id alone gives **92 distinct sequences over 822 rows** (730 collisions — of course);
adding the id's dot components gives **820**, still **2** collisions; adding the full id gives
**822**, **0**. The two collisions are **this repository's own rollover convention**:

```
LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2   ┐ tokenized on hyphens and dots,
LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.2   ┘ these are the SAME sequence
STRUCTURED-EMISSION-EXPANSION-2             ┐
STRUCTURED-EMISSION-EXPANSION.2             ┘
```

A successor tree is named `<TREE>-2` ([`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md))
while its predecessor already declares a node `<TREE>.2`. So the collision is not an accident of
today's ids — **every future rollover produces another one**, which is why the terminal key is
part of the ruling and not a defensive flourish. `0076` §(3) found the same class from duplicate
question texts; here the cause is structural. Held in both directions (`S4` divides, `S4b` drops
the suffix and the same rows go `UNSPLITTABLE`) and pinned on **constructed** input by `S4c`, so
no row expires when the collision count moves — the `-2.26` class, applied rather than repeated.

### (b) THE BOUND — 32,768 B, REUSED from `0070` via `0076`, and the AXIS is `wc -c`

`.19`, [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) and
[`0036`](0036-readme-landing-page-restoration.md) §(c) forbid minting a bound from today's
member count or fitting one to current size. So the number is **reused**, on the contract
property rather than on the subject, which is `0076`'s own consequence in its own words: *a bound
is reused when the CONTRACT PROPERTY matches, not when the subject does.*
[`0070`](0070-a-pointer-file-is-bounded-by-its-section-set.md) sized `MEMORY.md` at **32,768 B**
from **one-call readability**, and a node-id shard exists for exactly that — a reader holding one
id opens one file.

**THE AXIS IS RAW FILE BYTES, INCLUDING THE LF, AND THAT IS MEASURED RATHER THAN CASUAL.**
`knowledge-map/scripts/check_knowledge_map.sh` enforces the same number with `wc -c`, saying so
in its own failure message — *"the bound is on the FILE a reader opens"*. The doctrine's
*"excluding LF and an optional preceding CR"* clause governs **per-part health targets**, which
is the axis `-2.37` was corrected on. They are different axes and mixing them is not academic:
the id domain reads **96.55 %** of the bound on the content axis and **99.07 %** on the enforced
one. The probe prints both so neither can be quoted as the other.

### (c) THE OPERATION, AND ITS ORDER — which is the actual ruling

> **Every emitted file is ≤ the bound. The root carries the preamble, the identity table, and
> the id-domain index. If the root exceeds the bound, the ID DOMAIN leaves first, into a trie of
> bounded shards. Only if the root still exceeds the bound does the IDENTITY TABLE follow.**

The uniform half is `0076`'s: one rule, every emitted file, the root just its top node. **The
ordered half is this record's, and the order is derived from the READ PATHS rather than from the
sizes** — which is the doctrine's *"choose the storage topology from the information role"*
applied to a surface with two roles in one file:

- the **id domain** answers *"does this work-unit id resolve, and to which member?"* — a
  **lookup**. A reader holds one id and needs one file. Sharding costs them nothing.
- the **identity table** answers *"what are this collection's members?"* — the **completeness
  front door** ([`0059`](0059-a-projection-that-must-outlive-its-source.md) §(d)). A reader, and
  two machine readers, want the whole. Sharding costs them a walk.

Measured at the basis above, at the reused bound, with a **384 B** modelled per-file header:

| | |
|---|---|
| committed file | **49,043 B** raw = remainder 2,341 + identity 14,240 + id domain **32,462** |
| id domain alone, in the root | **99.07 %** of the bound |
| id-domain trie | **55 files** (54 leaf, 1 index), depth **1**, largest **7,715 B**, **0** over bound, **0** unsplittable |
| projected root | **18,927 B** = remainder + identity + 2,346 B of index ⇒ **57.8 %** of the bound |
| root headroom | **13,841 B** ⇒ a **capacity** of ~**90** more members at 153 B each |

**`0068`'s test is applied to the second operation rather than assumed past.** That record
refuses an operation whose subject *cannot* be entered — a `status: superseded` never once
written, a removal that never happened over all history. The identity-table split is the
opposite case, and the discriminator is the same one: the collection is **monotone** (nothing has
ever left, measured over all history), so 153 B per member against 13,841 B of headroom makes the
subject **arrive by ordinary growth**. The probe reports it as a **CAPACITY** and says in its own
output that a capacity is not a bound.

### (d) THE THRESHOLD SITS AT THE MODEL'S OWN EDGE, AND IT IS REPORTED RATHER THAN SMOOTHED

The id-domain rows are **32,409 B**. The bound is 32,768. So a single shard's whole header budget
is **359 B**, and the declared model is **384 B** — which puts the domain **25 B** over. Swept:

| modelled header | files | largest node |
|---:|---:|---:|
| ≤ 359 B | **1** | 32,768 B |
| ≥ 360 B | **55** | 7,691 – 8,355 B |

**So whether the first emission is one file or fifty-five is inside the model's own uncertainty,
and this record does not claim to settle it.** What is *not* inside the uncertainty is the
direction: each node id costs **39.4 B** and the set is monotone, so the split is unconditional
within one ordinary commit. The generator settles it by measuring real bytes; the model's job was
to decide whether the operation is needed, and at every value it is. Stating this is the
difference between a ruling and a prediction — and `0076`'s warning that its cost model omitted
per-file headers is exactly why that term is declared and swept here rather than left out: on
this surface the omission would have changed the **answer**, not shaded it.

### (e) WHERE THE BYTE ASSERTION LIVES — and the twelfth doctrine is refused

No registered doctrine's subject is this artifact's **size**. `ENUMERATION-PARITY` owns its two
declared **sets**, and `0059`'s own honest limit says so: *"the pairs decide the two sets; they
do not decide the file's layout."* Three answers were weighed.

- **A twelfth doctrine over this artifact** — the `KNOWLEDGE-MAP` shape, which regenerates,
  diffs the set in three directions and measures every file. **Rejected on
  `feedback_full_factorization`**, and the test was applied rather than waved through: a set-diff
  there would be a *second* mechanism over the predicate pairs 8 and 9 already decide, while a
  doctrine that avoided the sets would be a doctrine asserting one file's bytes.
- **A byte leg inside `ENUMERATION-PARITY`** — **rejected on subject.** That doctrine's subject
  is *a docs list mirroring an already-authoritative set*; a file size is not a parity, and the
  registry's `PAIRS` table has no place to put one.
- **Adopted, in four parts, none of them new machinery:**
  1. the **generator carries a hard floor** — an emission over the bound aborts, so an
     over-bound file cannot be produced at all;
  2. the **pre-commit hook derive-and-STAGES the whole emitted set with `-A`**, exactly as it
     already does the Knowledge Map's, so a stale or hand-edited set cannot reach the driver at
     E3. That hook's existing comment already states why `-A` and not `git add <dir>`: the split
     is a pure recomputation, so a boundary change **deletes** files as well as adding them;
  3. `ENUMERATION-PARITY` keeps deciding the two **sets**, at E3 and E4, **independently of the
     generator**;
  4. the **unconditional over-bound assertion at E4 is `-2.7`/`-2.8`'s** — the containment
     doctrine's own local adoption note already promises *one* check in the driver, unconditional
     over the resulting tree, and `--debt` already prints `OVER-CEILING is REPORTED here, never
     failed … the unconditional checker that fails on it is .6b/.7's`. This surface joins that
     queue rather than being given a bespoke mechanism the next leaf would have to unwind.

**Pairs 8 and 9 are NOT retired as subsumed, and the reason is independence.** A byte-exact
derive-and-diff strictly implies set parity, so retiring them would look like `0033`'s
repair-by-deletion. It is not: their extractors re-derive both sets **from the tree files**,
where `gen_task_index.py --check` compares the committed file against **the generator itself** and
would therefore agree with a wrong generator. That is `-2.5c1`'s ruling on its own leg 1 — *an
INDEPENDENT second parse, deliberately not an import of the generator* — and it applies unchanged.

**Honest limit, stated rather than discovered later:** between `-2.6b` landing and `-2.8`
landing, a hand edit that preserves both **sets** while changing a file's **bytes** is caught at
E3 (the hook regenerates over it) and **not** at E4. That is `0059`'s honest limit carried
forward with a named owner, not a new one.

### (f) THE ROUTE FROM A MEMBER TO ITS IDS IS A RULE, SO THE IDENTITY TUPLE DOES NOT CHANGE

[`0078`](0078-a-proved-duplicate-is-removed-with-a-rule-not-a-smaller-table.md) §(b) settled the
general form on the sibling surface: *apply the rule, do not open the map.* Here the rule is
**descend the root's id-domain index by the id's own tokens** — no link from an identity row to a
shard is stored, and no seventh column is added.

That is not tidiness; it is the whole blast radius. The identity tuple keeps its six cells, so
**`ENUMERATION-PARITY` pair 8 needs no edit at all**, and only **pair 9** is widened to read the
union across the emitted set — in **both** shapes, root-inline for a repository whose domain
still fits and the shard set otherwise, which is `km_shard_boundary_probe.rows_of`'s shape reused
rather than forked.

**And the `0078` route itself — delete the domain, discharge it with a resolution rule — is
FORBIDDEN here.** It reads as a clean 32 KB saving and it is the answer most likely to occur to
whoever picks the execution. [`0059`](0059-a-projection-that-must-outlive-its-source.md) §(b)
already ruled it out on the **OUTLIVE** test: `0033`'s repair-by-deletion has exactly one
exception, and this copy *is* that exception, because a commit subject's work-unit id must go on
resolving after its member departs — measured at `0058` as **222 of 478** governed-era events, and
made fail-closed by `.20`. `.24`'s acceptance forbids it in its own words. The distinction from
`0078` is one sentence: a fact card is the canonical source, so the rule reaches it; a departed
tree file is **gone**, so a rule reaches nothing.

### (g) THE FRONT-DOOR COMPLETENESS CLAUSE SURVIVES, AND THAT IS MEASURED RATHER THAN ASSUMED

`live_doc_inventory.front_door_completeness()`'s `generated_index` branch already walks
`generated_index_pages()` **transitively**, and `mandatory_index_bound_probe.py` imports the same
helper rather than forking it — both added at `-2.5c2`, when `docs/knowledge/`'s front door became
a **set** and its completeness reader had not followed. So the machinery this ruling needs exists
and is proved on another surface. Today the root still names **93 of 93** members by **link**, so
nothing moves; when operation (2) of §(c) fires, that walk is what keeps the clause true.

**A reader of this artifact is invisible to a path-keyed census, and that is `-2.5c2`'s finding
arriving on a third surface.** `mandatory_index_bound_probe.py` never names
`docs/TASK_TREE_INDEX.md`: it reads the path out of `limits.front_door.completeness` in the
registry. So the census `-2.6b` owes must be keyed on **both** the literal path and the registry
field, or it will miss the same class for the same reason. The known members, named so the census
is measured against a floor rather than started from nothing: `check_enumeration_parity.sh`
(pairs 8/9), `gen_task_index.py`, `live_doc_inventory.py` (`TASK_INDEX`, the `task_leaf_ids()`
union, and the naming reader), `task_collection_seal_probe.py` (the union and its explicit
exclusion), `task_tree_index_recoverability_probe.py`, `mandatory_index_bound_probe.py` (via the
registry), and three controls — `control_authority_declarations.sh` row `G2`,
`control_operation_declarations.sh`, `control_task_collection_seal_probe.py`.

### (h) WHAT `-2.6b` OWES IN WORDING, DECIDED HERE RATHER THAN DISCOVERED THERE

- **`docs/TASK_TREE_INDEX.md`'s own preamble.** *"Why the node ids are here"* becomes *why they
  are here and how to reach one* — the shard set plus the descent rule. Generated, so the edit is
  to `gen_task_index.py`.
- **`book/src/architecture.md`** describes the artifact as *"one identity row per task tree plus
  every declared node id"*. That sentence goes false the moment the domain moves; it gains the
  trie. The book is a live doc of equal standing (`COMMIT.md` §9).
- **`docs/live-doc-registry.json`** — a second surface record for the emitted set if it is a
  directory, on `KNOWLEDGE_MAP-shards/`'s precedent, because a tracked `*.md` outside a declared
  collection derives as its own singleton surface and the registry would otherwise owe one record
  per shard.
- **`docs/TASK_TREE.md`**'s completeness-contract sentence and `SESSION_BOOTSTRAP.md`'s Tier-2
  mention were both checked and **stay true**: they name the index as the completeness contract
  and as where status/lane/locator live, neither of which the ruling moves. Recorded so `-2.6b`
  does not edit them for symmetry.

## Consequences

- **`-2.6b` is unblocked** — its condition was *a landed decision record naming the shard
  boundary, the bound and where the byte assertion lives*, stated as a property rather than a
  leaf id, and §§(a), (b) and (e) name all three. It inherits the ordered operation, the
  forbidden deletion route, the reader census with its floor, and the four wording items.
- **The registry's two `unmet` requirements keep their status and lose a refuted operation.**
  `root_view.bounding_operation` named the locator boundary; it now names the ruled one, and the
  `owner` fields move from `.24` — an id in a file closed to writes — to `-2.6b`. The `status`
  stays `unmet`, because a ruling is not a bound: `0076`'s consequence, in its own words.
- **`scripts/task_index_shard_boundary_probe.py` joins the toolbox** as the re-runnable form of
  every figure here. It is **not a gate** and changes nothing.
- **A record that is one of its own inputs is now a question with a cheap answer**, and this
  record answers it in the affirmative direction for the first time: *which artifact do this
  record's own bytes feed?* `0076` and `0079` fed the artifact they measured; this one does not,
  and the check is `gen_task_index.py --check`. The general form is `-2.34`'s, which gained the
  sub-shape at `-2.6`.
- **Honest limit.** Everything above sizes a *design*. The emitted file count, the largest node
  and the root's projected bytes are model outputs, and the only term that is not a direct
  measurement — the per-file header — is the one that decides today's split. `-2.6b` re-measures
  at the resulting tree; nothing here may be inherited as a result.

## What this decision does NOT license

1. **It does not license deleting the node id domain**, in whole or in part, or replacing it with
   a resolution rule. `0059` §(b) and `0058` closed that route; §(f) says why `0078` does not
   reopen it.
2. **It does not license minting a bound.** 32,768 B is reused on the contract property. A
   different number requires a derivation from a **reader** property, never from the member count
   — `.19`, `0068`, `0036` §(c).
3. **It does not license raising or re-deriving any ceiling** to make a breach disappear (`.17`).
   Nothing here moves a ceiling or a debt baseline.
4. **It does not license claiming either requirement met.** Both stay `unmet` until `-2.6b`
   emits the set and re-measures it. A ruling is not a bound.
5. **It does not license treating *"the file is under the estimated truncation ceiling"* as an
   answer.** That ceiling is an environment fact `TOOLBOX.md` §10 records as moving; the class
   clause asks for an **operation**, and a monotone projection satisfies it by having one rather
   than by being small today.
6. **It does not license editing `.24`, or any node of the sealed predecessor.** `-2.6`'s
   correction to its figures is additive and lives in the successor tree (`0038`, `0031`,
   `0062` §(c)).
