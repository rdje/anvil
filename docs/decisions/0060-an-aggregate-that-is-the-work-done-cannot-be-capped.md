---
id: an-aggregate-that-is-the-work-done-cannot-be-capped
title: When a collection's aggregate IS the work performed, cap it and you cap the project — classify it `maintained_reference` and change only the aggregate half
answers:
  - "how do I bound a collection whose size grows with the amount of work done"
  - "when should a collection be maintained_reference instead of partitioned_canonical"
  - "why is docs/tasks/ not bounded by a file count"
  - "can I archive closed task trees to shrink docs/tasks/"
  - "what does the archive_terminal class require of its candidates"
  - "what happens to per-part limits when a surface changes lifecycle class"
  - "how do I reclassify a surface without silently deleting its checks"
  - "why did --partitions start selecting maintained_reference records"
  - "what is exact per-change authority and what makes it real"
  - "why does a commit subject like FOO.0 resolve against nothing"
  - "what is the pinned grandfathered authority residue"
  - "how do I hold a historical fact that cannot be repaired"
  - "why does .githooks/commit-msg accept an id docs/TASK_TREE.md forbids"
  - "how do I choose between an archive transition, a reclassification and an exemption"
date: 2026-08-13
status: accepted
tags: [containment, registry, doctrine-enforcement, measurement, task-tree, gate-quality, honest-limits, archive]
evidence: docs/live-doc-registry.json (the `docs/tasks/` record's `reclassification` block, and `class_limits.maintained_reference.authority_grandfathered`); scripts/live_doc_inventory.py `partitions_report()` / `authority_report()` / `debt_dimension()` / `era_unresolvable()` / `index_shape()`; scripts/task_collection_seal_probe.py --seal-set terminal (the departure cost); scripts/control_partition_declarations.sh (23 rows, K2-K5 and R the new ones); scripts/control_authority_declarations.sh (23 rows, G2-G9 the new ones); scripts/control_task_collection_seal_probe.py row L4; docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md; LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Core invariant* and *Derive pressure limits from the retained surface*; docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md; docs/decisions/0059-a-projection-that-must-outlive-its-source.md
reverify: "python3 scripts/live_doc_inventory.py --partitions && python3 scripts/live_doc_inventory.py --authority && python3 scripts/live_doc_inventory.py --debt; echo inventory-exit=$?; bash scripts/control_partition_declarations.sh; echo control-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the control was unreachable until REVERIFY-EXECUTABILITY.6c3. The three inventory modes stay chained with && because they are ONE assertion -- all three green -- while the control is a separate leg with its own status. EXPECT all three green, with docs/tasks/ reported by --authority at hops 1, depth 2, residue 0 and per-part derived, and its .5b per-part debt still measured by --debt at baseline 571398 and drift 0. THE ENTRY AND PIN COUNTS ARE DATED OBSERVATIONS per 0114: 89 entries and 13 pinned when this record landed, and the entry count grows with every tree registered. THE STABLE CLAIMS ARE residue 0, drift 0, and the frozen baseline. LEG 2 proves the reclassification did not delete a mechanism: row R starves BOTH selected classes so the count floor can still fire. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0060 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2: an aggregate that is the work done cannot be capped

- Date: 2026-08-13
- Status: accepted
- Tree: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b2`

## Context

`docs/tasks/` carried `file_count` and `aggregate` as **`unmet`** from `.4b2b` — the only
honest declaration available then, because the bounding operation named there (a
closed-tree archive transition) did not exist. [`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md)
measured that operation and surfaced a third candidate the leaf's acceptance never listed;
[`0059`](0059-a-projection-that-must-outlive-its-source.md) built the complete front door
all three candidates needed first. This record chooses between them and executes.

The doctrine offers exactly one way out of a fixed aggregate cap, and binds it to a class:

> …plus file-count and aggregate dimensions for collections **unless a product-sized
> maintained-reference contract replaces fixed aggregate caps with exact per-change
> authority.**

## Decision

### (a) The archive transition is rejected on the archive class's own precondition

`archive_terminal` is for *"exact historical evidence **not needed in ordinary reading**"*,
and storage-topology rule 4 says the same of what belongs in a query-first archive. That is
a testable claim about this collection, and it fails:

| Leg of `--seal-set terminal` (70 members, 1,820,770 B, 45.7 % of aggregate) | Cost |
| --- | --- |
| PATH — `docs/tasks/<TREE>.md` citations that go dead | **139 of 311**, in **55** tracked files |
| ID — tree-id mentions that lose their referent | **1,497 of 2,985**, in **180** tracked files |
| AUTHORITY — governed-era commit-touch events that stop resolving | **0** (repaired at `.16b1`) |
| OWNER — registry owner ids that stop resolving | **0** |

A surface cited from 180 tracked files is the opposite of rarely read: these files are what
every doctrine cell, decision record and toolbox entry resolves its rationale against. Two
further facts settle it. It **does not touch the dimension in debt** — `.16b3`'s four worst
parts are all *open* trees, so removing every terminal member leaves the per-part baseline
exactly where it is. And it would demote 80 % of `MEMORY_ARCHITECTURE.md`'s layer B from an
addressable file to a git object, against that standard's own property 2.

A standing exemption is rejected as **dominated**: it bounds nothing, where the
classification binds per-part limits, a complete mandatory index, bounded navigation depth
and exact per-change authority.

### (b) The aggregate here IS product scope, in the most literal form the doctrine admits

One file per unit of work. A fixed cap would say *this project may perform N units of work
and no more* — precisely the dishonesty the doctrine names when it calls a fixed aggregate
target on maintained product prose *"dishonest because legitimate scope changes with the
product"*.

And the replacement is not aspirational here. **The other 13 records in this class rest on
one leg; this one rests on two, and the second is a registered doctrine.** Elsewhere the
authority is a work-unit id that happens to be in the subject because `.githooks/commit-msg`
requires one. Here `TASK-TREE-OWNERSHIP` additionally gates that a code change **co-stages**
the owning `docs/tasks/*.md` — so an aggregate change to this collection is not merely
*accompanied by* an authority token, it is that token's own record being written.

### (c) The class change is the AGGREGATE HALF ONLY — and the trap is what a reclassification silently deletes

This is the transferable half. In this registry each lifecycle class binds 1:1 to a limit
kind, and each kind is read by one checker mode. Moving a record between classes therefore
moves it between modes, and **every mechanism the old mode ran on it stops running, with no
error anywhere.** Measured before the edit, the naive reclassification would have deleted
four live mechanisms from `docs/tasks/`:

1. the per-part arithmetic re-derivation (contract sections, measured multiplicand, implied
   density, frozen debt ceiling) — on the collection with **39 of 88** parts over target;
2. member accounting (*"an undeclared member is an unbounded one"*);
3. the front-door completeness clause — **landed one commit earlier** by `.16b1`;
4. the `.5b` per-part transition debt, whose dimension is derived from the limit kind and
   would have flipped to `navigation`, orphaning a baseline the doctrine forbids rewriting.

So the modes were widened by **what a record declares**, not by the label it wears:
`--partitions` now selects `partitioned_canonical` *or* `maintained_reference` **with a part
selector**; `--authority` accepts a third per-part status, `derived`, and asserts the record
is in that selection rather than trusting a name; and the debt dimension is read off the
declaration's shape, with any departure from the kind's default a **checked** event.

> **Reclassifying a surface is a checker-mode migration. Before it lands, ask which
> assertions ran on it yesterday and will not run tomorrow — nothing else will ask.**

Selecting on the *part selector alone* was tried first and was wrong: two
`operation_bounded` singletons declare one for `--debt`'s per-part dimension, and the key
pulled both into a mode that does not own their arithmetic.

### (d) The debt is not waived, in the doctrine's own words

> *"Classification alone never waives a monolith's existing debt; semantic partition and
> complete navigation land first."*

Complete navigation landed at `.16b1`. Semantic partition is `.16b3` and is **not**
discharged here: the `transition_debt` block keeps its `.5b` baseline byte for byte, on the
same per-part dimension, with `.16b3` still its remediation owner. `--debt` reports it
unchanged — baseline 571,398, drift 0.

### (e) The class's one compliance leg came back RED, and it was right

Entering the class put `docs/tasks/` under `--authority`'s single repository-compliance
assertion for the first time. It failed on **13 commits** — none caused by this leaf, all
pre-existing, all inside the class block's already-recorded *"the same predicate fails 17
times elsewhere in the governed era"* that nobody had connected to this surface.

| Class | Commits | Why the id resolves against nothing |
| --- | --- | --- |
| `<TREE>.0` registration | 14, over 7 trees | The hook requires **at least one dot-segment**; `docs/TASK_TREE.md`'s *ID Rules* admit only **positive** integers; a registration commit has **no leaf yet**. The only subject satisfying the hook is one the domain can never contain. |
| A tree declaring no nodes | 3 | `RESUME-POINTER-CONTRACT.md` carries no `- ID:` node at all — `0` nodes in the index. |
| The shape gate reads a filename | 1 | `MEMORY.md — …` parses as tree `MEMORY`, segment `.md`. |

Repairing them means rewriting history, which [`0031`](0031-ssd-volume-exclusivity.md)
forbids. So they are **pinned, not forgiven**, the way `EVIDENCE-CITATIONS` §1 holds its
grandfathered banks: exact membership, entry count **and** SHA-256, an owner that resolves,
and the declared set held **equal** to what git derives — so a new unresolvable id fails on
the commit that mints it, and a repaired one fails too, asking for a re-pin rather than
leaving a forgiveness standing for nothing. The forward repair is
[`WORK-UNIT-ID-DOMAIN-GAP`](../tasks/WORK-UNIT-ID-DOMAIN-GAP.md), registered here because
`0041` makes owning a defect the condition for having handled it.

### (f) A second-order measurement, recorded because it moved a control

`.16b1`'s index repair holds the seal's AUTHORITY cost at 0. Reclassifying this surface put
its own 481 commit-touch events inside the class, so the universe went **482 events over 14
surfaces → 950 over 15**, and the exposure that repair is holding at zero **more than
doubled**: control row `L4`, which starves the index and reads the cost back, moved
**222 → 455**. The zero did not move. A repair's value is a property of the universe it
protects, and that universe is not fixed.

## Consequences

- `file_count` and `aggregate` are **`inapplicable`**, each naming the mechanism that took
  the job (`replaced_by: aggregate_change_authority`) and the authority that decided it —
  the doctrine's *"explicitly inapplicable rather than silently unlimited"*, and never
  silence, which reads as unmeasured.
- A `partitioned` collection **may not borrow** the replacement: it is available only by
  adopting the class and its per-change authority. Control row `K4`.
- The index-entry extractor now reads **table-shaped** indexes. It had scored
  `docs/TASK_TREE_INDEX.md` at **1 entry for 88 members**, and the declaration check would
  have passed on that number, because both sides came from the same broken measurement.
- `navigation.index` is now **held against the measured index**. It was a documentation
  field no leg read, so a record could name one document and be measured against another.
- `docs/tasks/` measures **exactly** the class's `index_depth` target of 2, with no slack:
  any further indirection between the front door and a member breaches it.
- **Not widened to four collections.** `docs/decisions/`, `docs/knowledge/` and
  `docs/evidence/` face the same choice and are `.19`'s. They carry inbound pointers of the
  same shape (1,281 / 1,245 / 15) but no gate that fails closed on a departing member, so
  the qualification argued in (b) is not theirs to reuse unexamined.
- **Honest limit.** `book/src/` is a `maintained_reference` collection that declares no part
  selector, so it stays outside `--partitions` and states no front-door completeness
  contract. That gap predates this record and is not closed by it.
