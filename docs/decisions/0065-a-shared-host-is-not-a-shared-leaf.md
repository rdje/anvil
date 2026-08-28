---
id: a-shared-host-is-not-a-shared-leaf
title: Two ungated thresholds settle in the same HOST but not the same LEAF — a shared mechanism is what `feedback_full_factorization` asks for, and merging the leaves would stall a specified implementation behind an unsettled design question
answers:
  - "should the Last-updated growth gate and the rollover-trigger gate be built together"
  - "when do two defects of the same shape belong in one leaf"
  - "how do I satisfy full-factorization without merging work items"
  - "where does a task-collection change predicate belong"
  - "why does a sealed member constrain other trees' mechanical sweeps"
date: 2026-08-13
status: accepted
tags: [doctrine-enforcement, task-tree, containment, gate-quality, honest-limits]
evidence: docs/tasks/UNGATED-PRACTICE-AUDIT.md `.10` (the gate question, and its own "settled together or explicitly not"); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.3` (the specified implementation adopted from `.16b3d`); docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md §(f) (the gap `-2.3` was registered for); docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md (the seal this ruling follows); scripts/frontier_integrity.py and scripts/check_memory_architecture.sh (the `.26` precedent — a task-tree structural assertion hosted inside MEMORY-ARCH rather than minting a twelfth doctrine); LIVE_DOCUMENT_SIZE_CONTAINMENT.md ("ordinary appends stop unless the same change performs the declared rollover" — the exemption both legs need)
reverify: "grep -n 'settled together or explicitly not' docs/tasks/UNGATED-PRACTICE-AUDIT.md; echo question-exit=$?; bash scripts/check_doctrines.sh; echo registry-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the registry leg was unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1 is the question this record answers, in the leaf that asked it. LEG 2 RUNS THE REGISTRY AND PRINTS EVERY DOCTRINE ID; READ THE IDS, NOT THE COUNT. THE STABLE CLAIM IS THAT NO REGISTERED ID CARRIES EITHER LEG SUBJECT -- frontier integrity and part rollover both live as assertions INSIDE MEMORY-ARCH on the .26 precedent -- and a twelfth id carrying either subject would FALSIFY this record rather than implement it. THE COUNT IS A DATED OBSERVATION AND NOT AN EXPECTATION (0114), AND IT HAS ALREADY MOVED: 11 when this record landed, 12 on 2026-08-28 because CI-GATE-HEALTH.7 registered WORKFLOW-PARSE -- whose subject is whether a tracked workflow file PARSES, which is neither of this record two legs. The record therefore stands, and reading the count alone would have said otherwise. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0065 - the gate question `UNGATED-PRACTICE-AUDIT.10` left open, ruled

## Context

Two defects in this repository have the same diagnosis — *a threshold that only a human
re-reading a report can enforce*:

- **`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3`** (adopted from `.16b3d`): a task file's
  `- Last updated:` field may not grow. [`0063`](0063-a-one-value-field-is-not-a-completion-journal.md)
  §(f) could only write that rule as prose.
- **`UNGATED-PRACTICE-AUDIT.10`**: crossing a declared rollover trigger does not fail a commit,
  so a part can pass the point where its remedy is affordable with every check green.

`.10`'s own acceptance says the two *"should be settled together or explicitly not"* and then
leaves it open. After the rollover ([`0064`](0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md))
they live in different trees, so nothing forces the choice and the default outcome is that it is
never made.

## Decision

### (a) Explicitly NOT one leaf — and the reason is maturity, not subject

They are at different stages, and merging them inverts the cost:

| | `-2.3` — field growth | `.10` — rollover trigger |
| --- | --- | --- |
| What is unsettled | **nothing**; `0063` §(f) states the predicate, and `-2.3`'s acceptance says *"the shape is already known, so this leaf's work is the control and the placement"* | **the design**: whether crossing should fail at all, and how to avoid the deadlock |
| Deadlock | none — **grandfathered by construction**, landed bytes are the baseline | **central** — a naive *fail when a part is past its trigger* blocks the very commit that repairs it |
| Subject | a per-file field length vs `git show HEAD:` | a part's headroom vs a declared threshold |

Merging them puts a fully specified implementation behind an open design question. That is the
inversion `docs/TASK_TREE.md`'s *Splitting Rules* name in their third trigger — *"it hides an
unresolved policy choice behind implementation wording"* — arrived at from the other direction.

### (b) One HOST, and that is what full-factorization actually asked for

`feedback_full_factorization` says one mechanism, never two. It does **not** say one work item.
So the ruling binds the mechanism and frees the schedule:

> Both legs are assertions **inside `MEMORY-ARCH`**, on the `.26` precedent that put frontier
> integrity there rather than minting a twelfth doctrine. **Neither leaf may mint a doctrine.**
> `-2.3` runs first and builds the per-part change harness — the `git show HEAD:` comparison,
> the new-file case, and the decision about which of worktree / index / `--cached` it reads.
> `.10` then adds its leg to that harness and owns only what is genuinely its own: whether the
> threshold should fail, and the exemption that lets the repairing commit through.

The exemption is not a new invention either — the doctrine already writes it: *"ordinary appends
stop **unless the same change performs the declared rollover**."* `.10`'s deadlock is that
sentence's second clause, unimplemented.

### (c) The ordering is load-bearing and is stated so it survives

`-2.3` before `.10`, because the harness is `-2.3`'s by-product and `.10` is the leg that needs
it. Reversing them makes `.10` build a harness for a predicate it has not yet decided to enforce.
This is the whole content of *"explicitly not"*: the answer is not *"they are unrelated"* — they
share a host — it is *"they are one mechanism reached in two steps."*

### (d) A constraint the seal created that nothing had recorded, found while auditing (a)

`0064` claimed the seal cost nothing beyond 151 B. **In the sealed part, that is true. Across
the collection it is not.** `TASK-LEAF-COMMIT-SHADOW.2` is a registered leaf whose goal is to
*"execute `.1`'s decision across all 82 trees"* — a mechanical deletion of the per-leaf
`Commit:` field — and the now-sealed `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` carries **56** of
them. A sealed file may not be written, so that sweep must now either **exclude** the member
(leaving the collection inconsistent on the very field it is normalizing) or **breach** the seal.

**Transferable, and the half worth keeping: sealing a member of a collection is not a local
act — it removes that member from the domain of every future mechanical sweep over the
collection, including sweeps already registered against it.** A rollover protocol that costs
only the sealed file's own bytes has not costed the sweeps. Routed to `TASK-LEAF-COMMIT-SHADOW`
as a blocker with the unblock condition named, per [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md)'s
*a defect is only handled if a task-tree owns it*; it is **not** repaired here, because deciding
between exclude-and-declare and do-not-sweep is that tree's `.1`, not this record's.

## Consequences

- `.10`'s open question is closed: **not merged, shared host, `-2.3` first.** The
  `-2.3` acceptance and `.10`'s frontier note both carry the binding, so neither can be picked
  without meeting it.
- **No twelfth doctrine.** The registry stays at 11; a twelfth carrying either subject falsifies
  this record.
- `TASK-LEAF-COMMIT-SHADOW` gains its first blocker: its `.2` sweep can no longer assume every
  member of `docs/tasks/` is writable.
- `0064`'s cost claim is **scoped, not withdrawn**: 151 B is the cost *in the part*, and §(d)
  above is the cost *to the collection*.

**Transferable rule: when two defects share a diagnosis, factor the mechanism and schedule the
work separately — merging leaves is how a ready implementation inherits an unready design's
latency.**
