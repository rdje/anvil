---
id: a-resolution-table-cannot-be-archived-by-removal
title: A collection whose members are permanently **resolved against** by a live gate cannot be bounded by removing them — and that same coupling is exactly what qualifies it for `maintained_reference`, the class that needs no fixed aggregate
answers:
  - "can I archive closed task trees out of docs/tasks/"
  - "what breaks if a task file leaves the repository"
  - "why did sealing the closed trees turn --authority red"
  - "how do I decide between sealing a collection and splitting its parts"
  - "is an archive transition safe for docs/decisions or docs/knowledge"
  - "what should I measure before proposing an archive transition"
  - "why is docs/tasks/ not rarely-read evidence"
  - "when does a collection belong in maintained_reference instead of partitioned_canonical"
  - "does docs/TASK_TREE.md index every task tree"
  - "the difference between a reader of a collection and a resolver against it"
  - "why did removing a file turn a green check red"
  - "can I count links to decide whether an archive is safe"
  - "why is an inventory of inbound links not enough before a seal"
  - "which collections in this repo are resolution tables"
date: 2026-08-13
status: accepted
tags: [containment, archive, doctrine-enforcement, measurement, gate-quality, honest-limits, registry, task-tree, north-star]
evidence: scripts/task_collection_seal_probe.py (the four departure-cost legs and their floors) and scripts/control_task_collection_seal_probe.py (15 rows, rung R1); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.16b`'s Split field and Verification Log entry (the figures); scripts/live_doc_inventory.py `task_leaf_ids()` and `authority_residue()` (the resolution the seal would break) with `DERIVED_AUTHORITY_FIELDS`' fail-closed residue leg from `.20`; LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Core invariant* (the front-door completeness clause), *Lifecycle classes* (`maintained_reference`) and *Registry and mechanical enforcement* (the minimum fail list); MEMORY_ARCHITECTURE.md §8 (the work-unit id as the join key); docs/knowledge/a-delegated-bound-expires-when-its-owner-closes.md
reverify: "python3 scripts/task_collection_seal_probe.py --seal-set terminal; echo probe-exit=$?; python3 scripts/control_task_collection_seal_probe.py; echo control-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the control was unreachable until REVERIFY-EXECUTABILITY.6c3 -- on a record whose own point is that a leg must be proved live rather than trusted. LEG 1: the AUTHORITY figure is the load-bearing one -- governed-era commit-touch events that stop resolving once the terminal trees leave. LEG 2 proves leg 1 is the REAL gate and not a re-implementation of it: rows H-M sweep the selection and hold terminal + open == all on every leg, so no leg can be reporting a constant. THE COUNTS ARE DATED OBSERVATIONS AND NOT EXPECTATIONS (0114): they move with every tree registered and every tree sealed. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0058 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b: a resolution table cannot be archived by removal

- Date: 2026-08-13
- Status: accepted
- Tree: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b` (the split; `.16b1`/`.16b2`/`.16b3` inherit it)

## Context

`docs/tasks/` is the one collection this repository promised to bound and never did: 88
members, 3,946,313 B, monotone since `2026-05-14`, **zero files ever deleted**. `.16b` owned
that bound and carried two candidate operations with an instruction to let a measurement
choose between them —

- **(a)** seal the closed trees: a tree's file leaves the live collection at terminal status
  under an `ARCHIVE-RETRIEVAL` descriptor, which is what `.10b` did to the *index* rows;
- **(b)** split an oversized file into two trees, additively.

The measurement was run before any byte moved, which is the doctrine's own ordering: step 2
classifies retained information *before* step 3 writes anything, and rule 5 requires a
duplicate **proved** rather than argued.

## Decision

### (a) The two candidates are orthogonal dimensions, not alternatives

The four largest parts are **571,398 / 419,936 / 414,325 / 136,677 B** and **all four are
open trees**. A closed-tree seal removes 70 members and 1,820,770 B — 79.5 % of the members
and 46.1 % of the aggregate — and touches **none** of them. In the other direction, an
additive split *adds* a member, so it can never bound `file_count` or `aggregate`.

One leaf was holding two dimensions and one operation slot. That is the whole reason `.16b`
splits rather than executes.

### (b) `docs/tasks/` is not rarely-read evidence — it is a live resolution table

The doctrine routes "exact chronology or evidence that is rarely read" to a query-first
archive, and a closed task tree looks exactly like that. It is not.

A closed tree's file is where the **work-unit id in every commit subject resolves**. That id
is the join key `MEMORY_ARCHITECTURE.md` §8 mandates so history stays greppable by unit; the
`commit-msg` hook requires its *shape*; and `.4b2a` designated the resolved token as the
**only** bound on all 14 `maintained_reference` surfaces, since that class takes no fixed
aggregate cap. Git history goes on citing a closed tree's ids forever, so removing the file
removes the referent from commits that were fully compliant on the day they landed.

Measured at rung R1 — rebind `live_doc_inventory.task_leaf_ids()` to the trees that would
stay, run the real `--authority` mode unchanged, and assert the baseline green first:

| | verdict |
| --- | --- |
| baseline | `--authority` **exit 0** |
| terminal trees sealed | `--authority` **exit 1, 222 FAIL lines** |
| restored | `--authority` **exit 0** |

**222 of 478** resolving governed-era commit-touch events stop resolving, and `.20` made
that residue **fail closed** — so the seal turns a green control red *in the commit that
performs it*. Three further legs, reported separately and never summed (the doctrine's step 4
forbids forcing disjoint arithmetic onto overlapping products):

| Leg | Cost of sealing the 70 terminal trees |
| --- | --- |
| **AUTHORITY** | **222 of 478** governed-era commit-touch events stop resolving — a gate that fails closed |
| **PATH** | **138 of 307** `docs/tasks/<TREE>.md` citations, in **54** tracked files, go dead |
| **ID** | **1,493 of 2,957** tree-id mentions, in **177** tracked files (**44** under `src/`), lose their referent |
| **OWNER** | **0** — and the control proves this is a real zero, not a dead leg, by moving it to **18** on the complementary selection |

### (c) The coupling that blocks the seal is what qualifies the surface for `maintained_reference`

This is the part worth carrying past this leaf. The obstacle and the qualification are the
same fact.

`maintained_reference` exists for "unique maintained product/specification prose whose
aggregate follows legitimate product scope", and its containment replaces a fixed aggregate
cap with **exact fresh authority for every aggregate change** — the doctrine calling a fixed
target there *dishonest*. `docs/tasks/` satisfies that description precisely *because* every
member arrives in a commit carrying an exact work-unit id that `TASK-TREE-OWNERSHIP` already
gates and that resolves — **472 of 472** when `.4b2a` measured it, **478 of 478** today. The
permanent referencing that makes removal expensive **is** the exact per-change authority the
class requires.

So the measurement did not merely eliminate a candidate; it surfaced a third one the leaf's
acceptance never listed, and `.19` already names the same option for the sibling collections.
The doctrine's own limit on it is quoted rather than paraphrased, because it is the sentence
that stops this becoming a way out of work: *"classification alone never waives a monolith's
existing debt; semantic partition and complete navigation land first."*

### (d) All three candidates need one artefact first — a complete front door

Whichever operation wins, the same thing is missing. The doctrine requires a collection front
door to state what completeness means: *"a literal table of contents proves every member, a
generated index names its reproducible source, or an explicit query contract defines the
complete target expansion. Presence of an index file alone proves none of these."*

Since `.10b` sealed the index to terminal-status rows, `docs/TASK_TREE.md` names **18 of 88**
members and states no completeness contract for the other 70. A seal needs that index to keep
222 events resolvable; a reclassification needs it because *"incomplete direct navigation"* is
on the minimum fail list verbatim; an exemption needs it to enumerate what it exempts. That is
the lower-level dependency, and it is `.16b1`.

## Consequences

- **The transferable rule, and it is the reason this is a record rather than a tree note:**
  before proposing an archive transition, ask what **resolves against** the collection, not
  only what **reads** it. An inventory that counts inbound links will report the transition
  cheap and be wrong, because the two kinds of dependant are invisible to each other in it:

  | Kind of dependant | What a departure does | How you find out |
  | --- | --- | --- |
  | a **reader** — prose citing a member by path or name | the pointer goes dead | a broken link, repairable later under [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) |
  | a **resolver** — a gate that looks a token up *in* the collection | the gate **fails closed**, in the commit performing the transition | it goes red, on input that was compliant when it landed |

  Here the three reader legs cost 138 dead paths and 1,493 orphaned mentions, and **none of
  them is the one that breaks the build**.
- **This record is the Knowledge Map card for the finding — there is no second one.**
  `KM_SCAN_DIRS` is *`docs/knowledge docs/decisions`*, so a record carrying `answers:` **is** a
  fact card ([`0055`](0055-km-evidence-citations-measured-and-the-blind-universe.md) §(a)). A
  companion card was written and then deleted: the generator rejected the duplicate id, which
  is `feedback_full_factorization` enforced mechanically rather than remembered. Its questions
  were folded into the `answers:` list above instead.
- **This binds `.19` and it is stated here rather than left to be rediscovered.** That leaf
  contemplates an archive transition for `docs/decisions/`, `docs/knowledge/` and
  `docs/evidence/`. Measured inbound pointers from outside each collection: **1,281 / 1,245 /
  15** citations across **123 / 56 / 10** tracked files. So the *pointer* half of the finding
  generalizes; the *fail-closed* half is measured only for `docs/tasks/` and is not claimed
  for the others. `.19` must run the same question, not inherit the same answer.
- **The registry's owner ids were repointed to nodes that execute:** `file_count.owner` and
  `aggregate.owner` `.16` → `.16b2`, `transition_debt.remediation_owner` `.16b` → `.16b3`.
  A container still *resolves*, so no check would have failed — which is precisely why it is
  worth doing: the checks resolve a string, and an owner that resolves while naming a node
  that cannot execute passes on a technicality, which is the self-tick
  `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.
- **No baseline was re-pinned.** `.20` recorded that re-running `.5b`'s pin helper in a later
  commit raises a baseline, and a debt baseline is monotonic non-increasing. Every
  `transition_debt` block is carried through byte-identically.
- **Honest limit.** This record proves what a *removal* costs. It does not prove that no seal
  is possible: a seal whose descriptor also retains a resolvable id domain is exactly what
  `.16b1` builds toward, and `.16b2` decides on. What is settled is the ordering — the proof
  precedes the transition — and that a departure cost is measured on **four** legs, because
  the three cheap ones were not the one that fails closed.
- **No doctrine registers from this record.** The measurement is an instrument, not a gate:
  its exit code reports instrument health, never the repository's compliance — the line
  `TOOLBOX.md` §10 draws for `--census` and `task_tree_digest.py`. What *will* be gated is
  whatever `.16b2` declares, through `.6b`/`.7`'s checker.
