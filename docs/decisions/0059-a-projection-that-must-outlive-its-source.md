---
id: a-projection-that-must-outlive-its-source
title: A duplicate list that must **outlive** the set it mirrors is the one shadow you may not repair by deletion — generate it, gate it, and let the gate be the doctrine that already owns the subject
answers:
  - "when may I keep a list that duplicates an authoritative set"
  - "decision 0033 says delete the copy, when does that not apply"
  - "how do I make a generated index trustworthy"
  - "does generated mean fresh"
  - "should a new gate be a new doctrine or a pair in an existing one"
  - "how do I give a collection a complete front door"
  - "what proves that a front door is complete"
  - "why does docs/TASK_TREE_INDEX.md exist"
  - "how do I check the front-door completeness clause mechanically"
  - "what are the three proofs of collection completeness"
  - "why is the node id domain duplicated outside docs/tasks"
  - "how did the seal's authority cost go from 222 to 0"
  - "what is a resolution domain and where should it live"
  - "how do I prove a zero in a measurement is real"
date: 2026-08-13
status: accepted
tags: [containment, doctrine-enforcement, shadow-enumeration, measurement, gate-quality, registry, task-tree, honest-limits]
evidence: scripts/gen_task_index.py (the generator and its `--check`); docs/TASK_TREE_INDEX.md (the artefact); scripts/check_enumeration_parity.sh pairs 8 and 9 (the gate); scripts/live_doc_inventory.py `front_door_completeness()` and `task_leaf_ids()`; scripts/control_task_index.py (24 rows) and scripts/control_task_collection_seal_probe.py (19 rows, L4 the discriminating one); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.16b1`; LIVE_DOCUMENT_SIZE_CONTAINMENT.md *Core invariant* (the front-door completeness clause); docs/decisions/0033-shadow-enumeration-classification.md (rule (a) and rung R1); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md
reverify: "python3 scripts/task_collection_seal_probe.py --seal-set terminal; echo probe-exit=$?; python3 scripts/control_task_collection_seal_probe.py; echo seal-control-exit=$?; python3 scripts/control_task_index.py; echo index-control-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1 AUTHORITY reads 0 where 0058 measured 222. LEG 2 proves that zero is caused by the ARTEFACT and not by a dead leg: row L4 starves the index of the terminal trees ids and the 222 comes straight back. LEG 3 is the index control: the floors, the clause eight failure modes, and rows L1-L5 mutating the real tracked index and restoring it under a SHA-256 proof. ITS ROW TOTAL IS A DATED OBSERVATION per 0114 -- 24 when this record landed, 26 on 2026-08-28 -- and it grows as rows are added; the stable claim is 0 failed. NOTE that leg 3 was RED and unobserved until REVERIFY-EXECUTABILITY.6c2 repaired the rollover-link readers; see that leaf. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0059 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1: a projection that must outlive its source

- Date: 2026-08-13
- Status: accepted
- Tree: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1`

## Context

[`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md) measured what a
closed-tree seal would cost `docs/tasks/` and found the obstacle was not size but
*resolution*: **222 of 478** governed-era commit-touch events resolve their commit subject's
work-unit id only inside a terminal tree's file, and `.20` had made that residue fail closed.
It also found that all three candidate operations on the collection's aggregate need the same
missing artefact first — a **complete** front door, `.10b` having left `docs/TASK_TREE.md`
naming **18 of 88** members.

The doctrine's clause is explicit about what "complete" has to mean:

> A collection front door must state what completeness means. A literal table of contents
> proves every member, a generated index names its reproducible source, or an explicit query
> contract defines the complete target expansion. **Presence of an index file alone proves
> none of these.**

## Decision

### (a) The artefact is a generated index, and it carries the ID DOMAIN, not the file names

`docs/TASK_TREE_INDEX.md` holds one identity row per member — tree, status, roadmap lane,
node count, live-or-sealed locator — and the **721 declared node ids**, emitted in the
declaring files' own `- ID: ` syntax so one pattern reads both sides. The ids are the point.
Resolution is over declared node ids, never over file names, so an index of files alone would
have left all 222 events unresolvable the moment a member departed.

`live_doc_inventory.task_leaf_ids()` now resolves in the **union** of the collection's files
and this index. Today that union adds nothing — the two sets are held equal — and tomorrow it
is the whole point.

| | AUTHORITY leg, `--seal-set terminal` |
| --- | --- |
| at `0058` | **222 of 478** events stop resolving |
| after this record | **0 of 479** |
| with the index starved of the terminal trees' ids (control row **L4**) | **222** again |

The third row is the load-bearing one. A leg that reads zero because it went dead is
indistinguishable from a leg that reads zero because the defect is fixed, so the control
reproduces the old number on demand.

### (b) `0033`'s repair-by-deletion has an exception, and this is its shape

Decision [`0033`](0033-shadow-enumeration-classification.md) classifies a hand-kept list that
mirrors an authoritative set as a **shadow** — derivable ∧ growth-coupled ∧ silent — and
prefers rung **R1**: delete the copy rather than gate it forever, because gating a copy
freezes it in place.

This copy fails R1 for a reason that is not a preference: **it must outlive the set it
mirrors.** Delete it and the collection can never seal a member; keep it ungated and it is a
completeness claim nothing re-derives, which is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1
disqualifies. So the rule generalises:

> **Repair a shadow by deletion unless the copy has to survive its source. Then generate it,
> and gate the generation.**

**Being generated is not being fresh.** A generated file nobody regenerates drifts with no
compile error, no failing test and no runtime error — `0033` rule (a) test (3) verbatim. The
generator makes the repair one command; it does not make the drift visible.

### (c) The gate is a PAIR, not a twelfth doctrine

`feedback_full_factorization` — one mechanism, never two — and the test was applied rather
than waved through, the way `TABLE-RENDER-FIDELITY` applied it and reached the opposite
answer. `ENUMERATION-PARITY` already owns *a docs list mirroring an already-authoritative
set*, and its pairs 5, 6 and 7 are this same shape over three other registries. So two pairs
were added, both at **exact parity in both directions**, both count-floored:

| Pair | Shadow | Authoritative | Entries |
| --- | --- | --- | --- |
| 8 | the index's fenced identity table | `git ls-files docs/tasks` + each tree's own `- Status:` / `- Roadmap lane:` / `- ID:` lines | **88** |
| 9 | the index's fenced id section | the same files' declared node ids | **721** |

Exact parity rather than coverage, because the reverse direction is the one that matters
here: an index naming a member the collection no longer holds *is* the stale front door the
artefact exists to prevent.

### (d) The clause itself is now mechanical, and it found a second breach

`live_doc_inventory.py --partitions` gained `front_door_completeness()`, carrying the
doctrine's own three proofs and asserting the strongest thing available to each: a
`literal_toc` and a `generated_index` must **name every member**; a `generated_index` must
also name a tracked generator and a check **registered in the driver**, and its front door
must name it; a `query_contract` must state its expansion rule **verbatim in the document**
and that rule must equal the registry's part selector.

On its first run it fired on **all four** collections — nothing had ever asked what a declared
front door proves, which is the doctrine's *"presence of an index file alone"* exactly.
`docs/decisions/` was already a complete literal table of contents (58/58) and
`docs/knowledge/` a complete generated index (91/91), so those two declarations record a fact.
**`docs/evidence/` named 1 of 3 banks** and now states the query contract its third proof
requires.

## Consequences

- The seal `.16b2` weighs is no longer blocked by the authority leg; the PATH (**139 of
  309**) and ID (**1,497 of 2,977**) legs are untouched and remain that leaf's to answer.
- The new index is itself a `generated_projection` whose root view is **monotone by
  construction** — no operation removes a row, because the row must outlive its member — with
  **zero shards**. Both requirements are recorded `unmet` with sharding named and `.24`
  registered to own them, ordered *after* `.16b2` because whether a live/sealed boundary
  exists at all is that leaf's choice. A number minted now would be a bound asserted against
  a mechanism nobody has built.
- The probe's citation legs exclude the generated index, named rather than pattern-matched:
  its pointers are re-derived by the very operation being costed, so counting them would
  measure the generator. Control row **P** proves the exclusion is exactly one file.
- **Honest limit.** The pairs decide the two *sets*; they do not decide the file's layout.
  `python3 scripts/gen_task_index.py --check` is the whole-file predicate, and it is an
  author's tool, not a gate.

**Transferable rule: before deleting a duplicate, ask whether anything will still need it
after the original is gone. If so, the copy is not a shadow to remove but a projection to
generate — and the gate belongs to whichever doctrine already owns the subject.**
