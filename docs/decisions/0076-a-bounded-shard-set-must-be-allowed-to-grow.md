---
id: a-bounded-shard-set-must-be-allowed-to-grow
title: A bounded shard set must be allowed to GROW — a fixed partition cannot bound a shard, a recursive one can, and the root is just its top node
answers:
  - "how should KNOWLEDGE_MAP.md be sharded"
  - "what bounds a knowledge-map shard"
  - "why can no fixed partition bound a generated index"
  - "what is the split operation when a shard outgrows its bound"
  - "how does a reader navigate a sharded knowledge map"
  - "what is scripts/km_shard_boundary_probe.py"
  - "is the knowledge map root view O(1) in the fact count"
  - "why is the fact id part of the shard key"
  - "does sharding stop a generated projection from growing"
date: 2026-08-16
status: accepted
tags: [live-document-containment, knowledge-map, generated-projection, measurement, read-path, portable-standard]
evidence: "scripts/km_shard_boundary_probe.py (the tracked producer, 17 rung-R1 --self-test rows); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md (the owning tree, leaves -2.5b and -2.5b1); docs/live-doc-registry.json (the `knowledge-map` surface — `root_view` and `shards` both `unmet`, owner `.21`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the `generated_projection` row: reproducible generation, freshness proof, bounded root view AND shards, no unique facts); knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md §5 and §7 (the two sentences this ruling makes false); docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md (the one-call-readability derivation this REUSES rather than mints); docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.19 (why a bound may not be minted from today's member count); docs/decisions/0036-readme-landing-page-restoration.md §(c) (a cap is not fitted to current size)"
reverify: "python3 scripts/km_shard_boundary_probe.py --self-test; echo selftest-exit=$?; python3 scripts/km_shard_boundary_probe.py; echo probe-exit=$?; for b in 16384 32768 65536 131072; do python3 scripts/km_shard_boundary_probe.py --bound $b --json; done; echo sweep-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. READ S0 FIRST IN LEG 1. The load-bearing pairs are S4/S4b -- the fact id makes the discriminator TOTAL, and dropping it leaves the SAME rows UNSPLITTABLE -- and F4/F4b with F5/F5b, two oracles the GENERATOR wrote, the header key count and its source-directory list, each proved live rather than inert. LEG 2 expects 0 nodes over the bound and 0 unsplittable. THE COUNTS DRIFT BY CONSTRUCTION: every fact card added moves the row count, the bucket bytes and the file count, so do NOT pin 1627, 281,689, 45 or 230 -- dated observations per 0114. READ THE STABLE CLAIMS: the letter partition worst bucket stays far above the word partition one, the discriminator is total only WITH the fact id, and over_bound and unsplittable are both 0 at every bound. LEG 3 SWEEPS THE BOUND so the design is proved live at more than one value: expect the file count to fall monotonically as the bound rises and over/stuck to stay 0 at every value. This record is FALSIFIED if any bound at or above the widest single row yields a node that cannot be split. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0076 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b1`: a bounded shard set must be allowed to grow

# Context

`docs/live-doc-registry.json` records the `knowledge-map` surface with **two of its five**
`generated_projection` requirements `unmet`: a **bounded root view** and **bounded shards**.
`-2.5b` measured the candidate boundaries and then **split rather than implement**, on a
finding it stated plainly:

> *No content-derived partition of a **complete** question index bounds a shard, because a
> shard's extent is the number of questions falling in it and that grows with the fact count
> exactly as the root view does. Sharding **relocates** the growth; it does not stop it.*

That finding is correct and this record does not weaken it. What it decides is the thing the
finding leaves open: **if no partition bounds a shard, what does?**

**The measurement is now re-runnable, which it was not.** `-2.5b`'s figures came from ad-hoc
work that left no producer — the leg-3 breach
[`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md) ruled on one commit
earlier — so they are promoted into `scripts/km_shard_boundary_probe.py` here. Re-derived
`2026-08-16` over the live map (**1,627 rows / 281,689 B**, measured at this record's own commit — see the note below; `-2.5b` saw 1,578 / 271,715):

| Candidate boundary | Buckets | Worst bucket | Singletons |
|---|---:|---|---:|
| first **WORD** of the question | 45 | `how` — 62,225 B (**22.1 %**) | 23 |
| first **LETTER** | 16 | `w` — 128,463 B (**45.6 %**) | 7 |
| source **COLLECTION** | 2 | `docs/decisions` — 143,594 B (**51.0 %**) | 0 |

**And the finding reproduces as a rate, not just as an argument.** Between `-2.5b` and this
leaf the root view grew **+3.7 %** and its worst word bucket grew **+3.2 %**. The bucket
tracks the whole, which is the claim, measured rather than reasoned.

**The measurement basis is stated, because this record is one of its own inputs.** The map is
generated from the `answers:` front matter of every record under `docs/decisions/`, and *this
record has nine keys*. So the figures above were first taken at **1,618 rows / 280,046 B**,
before this file existed, and then **re-taken after it did** — which is why they read 1,627.
Quoting the earlier pair would publish a number no reader could reproduce at any commit,
[`0051`](0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s *stale on
arrival* arriving through a generated artifact instead of a hand-copied hash. The figures here
reproduce **exactly at the commit that introduces them** and drift with every fact added after
it — which the `reverify:` field says, and which is why it names the stable claims instead.

# Decision

## (1) THE BOUNDARY — the question's first token, as the first level of a RECURSIVE trie, not as a flat partition

Two candidates are disqualified before the third is chosen, and neither on taste:

- **first LETTER is disqualified by the doctrine**, which says *"do not shard mechanically by
  arbitrary line count. Classify the information first"* and asks for semantic, navigable
  partitions. A letter is not a classification. Its **45.6 %** `w` bucket — `what`, `why`,
  `when`, `where`, `which`, `who`, `will` collapsed into one — is corroboration, not the
  reason. Held as a self-test row: three interrogatives give **3** word buckets and only
  **2** letter buckets.
- **source COLLECTION is disqualified on the READ PATH.** `KNOWLEDGE_MAP_ARCHITECTURE.md` §7
  says a reader *scans for the question at hand*; a reader with a question does **not** know
  whether a decision record or a knowledge card answers it, so this boundary asks them for the
  one thing they came to find out. Its measured near-evenness (**51.0 / 49.0**) is the second
  reason: it halves the file once and never again.

**first WORD is the reader's own first token** — semantic, and the one thing §7's reader
always knows. But as a **flat** partition it is exactly what `-2.5b` refuted. So it is adopted
as the **first level of a trie**, discriminating on successive question tokens, with
**path compression**: a level that fails to separate is skipped rather than treated as a dead
end. That distinction is not decoration — every question beginning *"how do I …"* agrees for
three tokens and differs at the fourth, and a splitter without it declares the node
unsplittable and reports the design unbounded when it is merely deep. That error was made
while writing the probe and is held by row `S3`.

## (2) THE PER-SHARD BOUND — 32,768 B, REUSED from `0070`, and the ROOT takes the same one

`.19` and [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md) forbid
minting a bound from today's member count, and [`0036`](0036-readme-landing-page-restoration.md)
§(c) forbids fitting one to current size. So the bound is **reused**, from a derivation this
repository already made for the same property:
[`0070`](0070-a-pointer-file-is-bounded-by-its-section-set.md) sized `MEMORY.md` at **32,768 B**
from **one-call readability** — the token read ceiling (≈ 60,609 B) with a safety factor of 2.

**A shard exists to be read in one call.** That is §7's read path in one sentence, so it is the
same contract property, and the number transfers with it. It is a function of a *reader*, not
of the fact count — which is precisely what `.19` requires.

**The root view is a node of the trie and is bounded by the same number.** This is what lets
**one** rule meet **two** class requirements. The registry keeps them separate because they can
be met independently — *"a sharded map can still have an unbounded root view, and a bounded
root view can be reached by dropping content"* — and that stays true; satisfying both with one
uniform rule is strictly stronger than satisfying them with two.

Measured at that bound over the live map: **230 files** (224 leaf, 6 index), **depth 4**,
largest node **29,724 B**, **0 nodes over the bound**, **0 unsplittable**. Swept, because a
design that works at exactly one value is fitted to it:

| Bound | Files | Depth | Largest node | Over bound | Unsplittable |
|---:|---:|---:|---:|---:|---:|
| 16,384 B | 457 | 4 | 15,234 B | 0 | 0 |
| **32,768 B** | **230** | **4** | **29,724 B** | **0** | **0** |
| 65,536 B | 46 | 1 | 62,225 B | 0 | 0 |
| 131,072 B | 46 | 1 | 62,225 B | 0 | 0 |

## (3) THE SPLIT OPERATION — pure recomputation over a TOTAL discriminator, with no merge rule

The tree is a **pure function of the fact set**, recomputed from scratch on every generation:
split any node whose bytes exceed the bound at the first level that discriminates. There is no
incremental split, no rotation, no state carried between runs, and therefore **no merge rule to
get wrong** — which is what keeps `KNOWLEDGE-MAP`'s derive-and-diff able to cover every emitted
file. Determinism is a self-test row: reversing the input order changes no output.

**THE DISCRIMINATOR MUST BE TOTAL, AND THE QUESTION TEXT ALONE IS NOT.** Measured: **6**
question texts are published **twice**, by two different facts — *"what is the fourth portable
architecture"* among them. A trie keyed on the question would reach a node it cannot divide,
and **an undividable node is an unbounded file wearing a bound.** Appending the **fact id**
closes it: **1,627 distinct sequences over 1,627 rows, 0 collisions.** Held in both directions
(`S4` divides, `S4b` drops the id and the same rows go `UNSPLITTABLE`), because a design whose
split operation can get stuck is not a bound — it is a bound with a footnote nobody reads.

**Honest cost, stated rather than discovered by `-2.5b2`:** shard paths are **not stable**.
Adding a fact can split a node, so a file's path changes and `git diff` shows churn. That is
acceptable only because §7's reader descends from the root and never bookmarks a shard — and it
makes `-2.5b2`'s already-required **both-directions** set comparison load-bearing rather than
cautious: a boundary change leaves stale shards behind, and a diff that only checks the files
the generator emits is silent on them.

## (4) THE READ-PATH CHANGE — two sentences in a PORTABLE standard

`knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` §5 (*"a Questions → fact lookup plus a Facts (by
id) catalog"*) and §7 (*"scan Questions → fact for the question at hand"*) both go **false** the
moment the root lists shards. They must be rewritten by `-2.5b2`, and rewritten **without ANVIL
nouns** — other repositories replay this standard, so the change is to a standard and not to
one map. §5 becomes *a bounded root index, a trie of bounded question shards, and a Facts (by
id) catalog*; §7 becomes *read the root index, follow the entry your question's first word falls
under, repeat until a leaf, then scan*.

**`SESSION_BOOTSTRAP.md` Tier 3 quotes that read path too** and moves with it.

## (5) THE HONEST FRAMING, which the acceptance forbids dodging

> **Bounded: every emitted file, the root included, by one rule.**
> **Not bounded, and not boundable: the total bytes, and the number of files.** Both grow
> linearly with the fact count, because the information grows.

`-2.5b`'s finding stands exactly as written — *sharding relocates growth* — and this ruling
adds the missing half rather than contradicting it: **a fixed shard set cannot bound a shard; a
shard set allowed to GROW can.** The requirement was never that the map stop growing. It is
that no single file grow without bound, which is what a read path can actually be held to.

**Scope, stated so it is not over-read:** this bounds the **root view**. The `Facts (by id)`
catalog is **52.6 %** of the surface and is `-2.5c`'s, untouched here. Until `-2.5c` rules,
`KNOWLEDGE_MAP.md` **as a whole** is not bounded, and this record does not claim it is.

# Consequences

- **`-2.5b2` is unblocked** and inherits four rulings plus one warning it did not have: the
  cost model behind every number above is a **lower bound** — per-file header bytes are not
  modelled — so the real file count and node sizes are larger than reported. It is an
  instrument for sizing a ruling, never a prediction of generator output.
- **`-2.4b` remains blocked until `-2.5b2` lands**, unchanged: `docs/knowledge/` cannot take
  `maintained_reference` until its declared index is actually bounded, and a ruling is not a
  bound.
- **A bound is reused when the CONTRACT PROPERTY matches, not when the subject does.**
  `MEMORY.md` and a knowledge-map shard have nothing in common as documents; they have the same
  contract — *a reader opens this and reads it in one call* — and that is what makes `0070`'s
  derivation transfer. This is the general form of `feedback_full_factorization` applied to
  numbers rather than to mechanisms, and it is the alternative to minting a constant every time
  a new surface needs one.
- **The probe caught its own broken partition, and the repair is the transferable half.** Its
  `collection` key function read the fact **id** instead of the path and reported the whole map
  as **one bucket at 100.0 %** — printed without complaint beside two partitions that worked. A
  count floor cannot see that. What sees it is an **oracle the instrument did not build**: the
  map header names the directories the generator scanned, so the bucket count must equal that
  many. Both header facts — the key count and the directory list — are now floors, each proved
  live rather than inert by a passing twin (`F4`/`F4b`, `F5`/`F5b`). **When an artifact states
  a fact about itself, that fact is a free floor, and the instrument that skips it is choosing
  to be unfalsifiable.**
