---
id: a-part-is-rolled-over-when-it-cannot-absorb-one-more-update
title: A part rolls over when fewer than one ordinary update fits below its frozen ceiling — the trigger is TRANSACTIONS, the operation is seal-and-continue, and the tree status is `sealed`
answers:
  - "when should a task tree be split into two trees"
  - "what triggers a rollover on a per-part size limit"
  - "why is the rollover trigger measured in transactions rather than bytes"
  - "what status does a task tree take when it is closed to new writes"
  - "how do I close a file to writes without retiring the strategy in it"
  - "how does a sealed task tree keep its work-unit ids resolvable"
  - "where does the predecessor/successor link between two task trees live"
  - "how do I name the successor of a sealed task tree"
  - "can a rollover move open work out of a sealed file"
  - "how is a sealed file proved immutable"
  - "why does a sealed part report a quantum of zero"
  - "is a per-part rollover trigger the same thing as a milestone"
date: 2026-08-13
status: accepted
tags: [containment, registry, task-tree, measurement, doctrine-enforcement, gate-quality, honest-limits]
evidence: scripts/task_part_pressure_probe.py (the ROLLOVER leg — trigger verdict per part, seal state, post-seal touch count); scripts/control_task_part_pressure_probe.py (rows U1-U9: the trigger swept to both endpoints, the declaration's four floors, the seal declaration deleted outright, and a fabricated post-seal write); docs/live-doc-registry.json (`docs/tasks/` → `limits.per_part.rollover`, and `navigation.index_entries` 89 → 90); docs/TASK_TREE.md (`Status Vocabulary`'s ninth term and the live window's terminal set); docs/tasks/TEMPLATE.md (the two Metadata fields a rollover writes); scripts/gen_task_index.py + scripts/check_enumeration_parity.sh (the continuation column, in the identity tuple both pairs hold at exact parity); docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (sealed) and docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md (its successor); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md (this operation FREEZES and never repays); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (why the sealed file stays a live member); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (landed layer-B records are not retro-edited); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the rollover milestone's own words, and the atomic transition protocol's step 5)
reverify: "python3 scripts/task_part_pressure_probe.py; echo probe-exit=$?; python3 scripts/control_task_part_pressure_probe.py; echo pressure-control-exit=$?; bash scripts/check_enumeration_parity.sh; echo parity-exit=$?; python3 scripts/control_task_index.py; echo index-control-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2, 3 and 4 were unreachable until REVERIFY-EXECUTABILITY.6c3. LEG 1 expects the ROLLOVER leg at 0 parts past the trigger, with the sealed part reporting quantum 0 and post-seal touches 0; before this record it read 1 part at 0.9 transactions. THE BASELINE MUST BE UNCHANGED and that is the point rather than a caveat, because 0061 (a) established that an additive operation can only FREEZE. THE OBSERVER EFFECT IS STATED IN ADVANCE per 0055/0056 and TOOLBOX.md section 10: this record own leaf extends docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md, one of the parts measured, so the aggregate and that part bytes grow with every later commit -- larger figures there are growth, not drift. THE STABLE CLAIMS ARE 0 parts past the trigger, the sealed part quantum 0, and the worst-part baseline unchanged; the member count and the worst-part bytes are dated observations per 0114, read at 90 members and 571,398 B when this record landed. IN LEG 2 read rows U1-U9, not B-H: the floors only prove the probe CAN fail, while U1/U2 sweep the trigger to both endpoints, U8 DELETES THE SUBJECT -- neuter the seal declaration and the frozen part is rollover-required again, so the reported zero is known to track the artefact -- and U9 fabricates the post-seal write the leg reports 0 of. LEGS 3 AND 4 ARE THE CONTINUATION LINK, AND THIS NOTE DESCRIBED THEM WRONGLY UNTIL REVERIFY-EXECUTABILITY.6c3, which is recorded rather than quietly fixed. It said the identity tuple makes a seal that writes the link in ONE DIRECTION ONLY FAIL the pair. IT DOES NOT. Both sides of that pair are read by two INDEPENDENT implementations that carried the SAME pattern, so a member neither can read is absent from both sides and they AGREE -- which is exactly how LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5 markdown-link back-pointer passed unseen from 421d101 until .6c2 widened both readers. L6 does not test that case either: it mutates the GENERATED INDEX, stripping a continuation cell the tree still yields, so it proves the pair catches a CORRUPTED INDEX. What catches an unreadable SOURCE field is M1, which requires the two directions to name EACH OTHER, and M1 is not a registered doctrine. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0062 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a: the rollover rule, and its first execution

## Context

[`0061`](0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md)
established what the operation named against `docs/tasks/`'s per-part debt **cannot** do:
an additive split leaves the sealed file byte-identical, so it can **freeze** a size
baseline and never repay one. It also ranked the collection by **headroom in transactions**
rather than by size, and that ranking nominated a different part than size does:
`docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`, the largest member, with **0.9** ordinary
updates left below a ceiling the ratchet forbids raising — a state it had reached with no
instrument asking.

`.16b3`'s acceptance had hidden a policy choice behind the phrase *"split an oversized live
tree into two trees"*: **when**, into **what status**, and linked **how**. This record
settles those three and executes the operation once. It repays nothing, by construction, and
says so in the same breath as the measurement.

## (a) The trigger: fewer than one ordinary update of headroom, measured in TRANSACTIONS

> **A part is rollover-required when its own measured transaction quantum no longer fits in
> the headroom below its frozen per-part ceiling — `headroom / quantum < 1`. It is at warning
> when fewer than two fit. Both numbers come from the doctrine's own sentences, and the
> denominator is the PART's growth, never the collection's.**

The two thresholds are **derived, not chosen**:

| Milestone | Doctrine's words | In transactions |
| --- | --- | ---: |
| rollover required | *"ordinary appends stop unless the same change performs the declared rollover"* | **1** |
| warning | *"must leave enough capacity for the largest normal update plus the rollover transaction"* | **2** |

The rollover threshold is the doctrine's clause restated in the unit that makes it decidable:
if fewer than one ordinary append fits, the next append *is* the transaction that must
perform the rollover. The warning is that same clause read literally — one ordinary update
**plus** one rollover transaction — which is `0040` §(k)'s symmetric placement
(`warning = target − T`, `ceiling = target + T`) arriving in the transaction unit rather than
the byte unit.

**Why the trigger cannot sit at zero, which is the half that is easy to get wrong.** The
rollover is *itself* a write to the part being sealed: the boundary declaration — the `- Sealed:`
and `- Successor:` Metadata fields plus the one note above the retained frontier that stops it
reading as live — measured **1,735 B** on the first execution. So a part with no
headroom left cannot be sealed either — the operation that ends its growth needs room to land.
A trigger at **1** guarantees the rollover transaction still fits; a trigger at 0 would be a
rule that disqualifies its own remedy. This also refines
[`0061`](0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) §(a)
without contradicting it: an additive rollover **cannot reduce** a part, and it does not leave
it byte-identical either — it grows it by exactly the declaration and then holds it there.

**Why not bytes.** A byte trigger nominates the biggest part. `0061` (c) measured the two
rankings disagreeing on this very collection: the size ranking's top part grows at zero (its
frontier is empty), while the part actually spending headroom sits second. A trigger that
fires on size would have sent the work to a file that is not moving and left the one that is.
*How many ordinary updates does it have left* is the question a never-raisable ceiling asks.

## (b) This is not the per-part milestone `--partitions` forbids, and the difference is the denominator

`scripts/live_doc_inventory.py --partitions` **fails** a record that declares
`per_part.milestones`, and that assertion stands untouched. `.4b2b` disqualified per-part
milestones because a collection's ordinary update may **add a part** rather than **grow
one** — so a milestone measured in the *collection's* transaction quantum is a unit mismatch,
which is why `docs/evidence/` still reads `OVER` on the clause that survived.

This trigger is a different object on three axes, and it is declared under
`per_part.rollover` rather than under `milestones` for exactly that reason:

- its **denominator** is the part's own measured p90 growth, and an update to a *part* always
  grows that part — the mismatch cannot arise;
- its **reference point** is the frozen **ceiling**, not the health target, so it says when
  writes must stop rather than when investigation begins; and
- its **unit** is transactions, so it is not comparable to a byte position at all.

Stated here rather than left to be discovered, because the next author to read
`milestones: "inapplicable"` beside a live rollover trigger will otherwise read a
contradiction.

## (c) The status: `sealed`, a ninth term, tree-level only

`docs/TASK_TREE.md`'s *Status Vocabulary* had no term for a file closed to new writes whose
strategy continues elsewhere, and each of the three candidates is wrong in a way that matters:

- **`done`** is false twice over — the strategy is not finished, and
  `feedback_never_retire_strategies` forbids retiring one.
- **`superseded`** means *replaced by another node, with the replacement ID named*, and
  "replaced" is the wrong relation. The sealed file is still the **resolution table** for its
  own 76 published node ids — [`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md)'s
  whole finding — so calling its content superseded misrepresents the one property that
  forbids it from departing.
- **`active`** leaves the front-door row saying a tree is open when nothing may be written to
  it, which is the ambiguity the rollover exists to remove.

So `sealed` is added, and its scope is deliberately narrow: **it is a property of the tree,
never of a node.** A rollover touches **no** node status. Node records are landed layer-B
history that [`0038`](0038-changes-md-position-repair-by-pointer.md) and
[`0031`](0031-ssd-volume-exclusivity.md) forbid retro-editing, and `TOOLBOX.md` §10 records a
bulk normalization over a task file matching 22 landed records by accident. An `active`
container inside a `sealed` tree is therefore a **boundary fact** and not a frontier — which
is sound because the boundary precondition is an empty frontier, so a sealed tree contributes
no executable leaf by construction.

**What a foreign project inherits.** `docs/TASK_TREE.md` is a portable workflow document, so
the term is stated with its own precondition: a project that declares no per-part size bound
never reaches the trigger and never mints `sealed`; the other eight statuses are unchanged in
meaning and in use. The two Metadata fields a rollover writes live in
[`docs/tasks/TEMPLATE.md`](../tasks/TEMPLATE.md) — the per-part contract in executable form —
rather than in the workflow prose, because that file is the one an adopting project copies and
the one this collection's own budget excludes.

## (d) The link is bidirectional, and it is inside the parity tuple rather than beside it

The doctrine's atomic protocol step 5 requires the transition to update *"predecessor/
successor links"*. Three artefacts carry them, and the third is what makes them mechanical:

1. the **sealed** file's Metadata gains `- Sealed:` and `- Successor:`;
2. the **successor**'s Metadata carries `- Continues:`; and
3. `docs/TASK_TREE_INDEX.md` carries **both**, in a new `Continuation` column.

The third is not decoration. `ENUMERATION-PARITY` pair 8 holds that index's **identity tuple**
against `docs/tasks/` at exact parity in both directions, on every commit and in CI; the tuple
is now `tree | status | lane | nodes | state | continuation`, with the continuation derived on
the authoritative side from the tree files' own Metadata fields. **A seal that writes the link
in only one direction fails the gate**, and a link written nowhere but prose is the
self-declared completeness `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

The successor id is **mechanical**: the predecessor's id with an incremented `-N` rollover
suffix (`STRUCTURED-EMISSION-EXPANSION` → `STRUCTURED-EMISSION-EXPANSION-2`). A derivable name
means a reader who holds only a work-unit id can find the chain, and it keeps the two id
domains disjoint, so the *ID Rules'* permanence clause is satisfied without renumbering
anything.

**`state` stays `live`, and that is a separate axis from `status`.** The index's `state` cell
answers *are this member's bytes still in the collection* — it moves on an **archive**
transition. A sealed member is still a file, still a part, still counted, and still governed
by the per-part limit. Conflating the two would have made the seal look like the departure
`0058` and `0060` rejected.

## (e) A sealed part's forward quantum is ZERO, and the zero is earned rather than declared

The measurable effect of the rollover is that the trigger clears: the part's forward growth
is zero, so its headroom in transactions is unbounded and it can no longer breach. Left there,
that would be a claim under the author's own hand — the self-authorizing check this repository
refuses everywhere else.

It is not, because the probe **re-derives it from git**: it locates the commit that introduced
the tree's `sealed` status declaration (`git log -S`) and counts the commits touching the part
**after** it. Zero is the assertion; any post-seal write is reported, by name and by commit.
Meanwhile the doctrine's own
fail list already contains *"a mutable sealed/frozen unit"*, and this is the measurement that
item needs.

**Honest limit, stated rather than found later.** In the commit that performs the seal the
count is 0 **by construction** — no commit has touched the file since a seal that is not yet
committed. So this leg is uninformative in exactly the commit that lands it, which is
`.16b1`'s *"reads 0 today, and that is the whole point tomorrow"* arriving in a second
instrument. Rows **U8** and **U9** of the control exist because of it, both rung R1 with no
substitution to mis-apply: **U8 deletes the subject** — make the seal declaration invisible and
the frozen part comes straight back as rollover-required, so the reported zero is known to
track the artefact rather than to have gone dead — and **U9** fabricates a post-seal touch and
proves the breach is reported while the real tree stays silent.

## (f) First execution: `STRUCTURED-EMISSION-EXPANSION`, and what it did and did not move

| Figure | Before | After |
| --- | ---: | ---: |
| parts past the rollover trigger | **1** | **0** |
| the part's headroom, in transactions | 0.9 | **sealed** (quantum 0) |
| worst part, bytes | 571,398 | **573,133** (the 1,735 B boundary declaration; nothing removed) |
| `.5b`'s pinned debt baseline | 571,398 | **571,398**, untouched — the drift is reported |
| parts over the 22,528 B target | 39 | **39** |
| members | 89 | **90** |

The worst-part row is the honest one and it is the row to read: the part got **bigger**, by
exactly the declaration that ends its growth. That is §(a)'s refinement made concrete, and it
is why the pinned baseline is left alone rather than "corrected" — the doctrine forbids raising
a baseline, `--debt` reports the drift, and a rollover was never a repayment.

The boundary was **declared before it was needed**, not migrated: the tree's frontier read
*"No current frontier"*, and its 6 open nodes are all containers whose every descendant leaf
is `done` — a cascade nobody closed. **Zero executable work moved**, no byte left the sealed
file, and no node status changed. `- Last updated:` was deliberately **not** extended: it is
the append chain holding the collection's widest content line (33,890 B on another member,
`0061` §(d)) and `.16b3b` exists to stop it, so writing one more link into the file being
frozen would have been the debt this leaf is meant to bound.

## Honest limits

- **The baseline is unchanged and permanently so** — `0061` (a). This record clears a
  *trigger*; it does not repay a *baseline*. The `transition_debt` block keeps `.16b3c` as its
  remediation owner, because only a target change can resolve that record.
- **The trigger is measured, not gated.** `task_part_pressure_probe.py` is an instrument whose
  exit code reports instrument health, the line `TOOLBOX.md` §10 draws for `--census`,
  `--debt` and the seal probe. A part past the trigger prints at exit 0. The unconditional
  checker that fails on it — and on a mutated sealed unit — is `.6b`/`.7`'s, and the doctrine's
  minimum fail list already names both.
- **The quantum is a p90 projection from a part's own history**, so the trigger is a statement
  about the next slice rather than a schedule. `max` is disqualified for the reason
  `update_profile` gives: a migration tail is not an ordinary update.
- **Eight other trees sit at the same empty-frontier boundary and were left alone.** That is
  the trigger working as designed: a boundary makes a rollover *possible*, headroom makes it
  *required*. Sealing on the boundary alone would have been a bulk edit dressed as a rule.
- **`docs/TASK_TREE.md` had 44 bytes of headroom below its own inclusive ceiling when this
  leaf began**, so the workflow prose here is dense because the surface could not afford
  more. That is `.12`'s debt, which already owns it in its own words; it is recorded here
  because it constrained a sibling leaf's design rather than merely sitting in a report.

## Consequences

- `docs/TASK_TREE.md` gains the `sealed` status and names it terminal for the live window;
  `docs/tasks/TEMPLATE.md` gains the two rollover Metadata fields.
- `docs/live-doc-registry.json`'s `docs/tasks/` record gains `limits.per_part.rollover` — the
  axis, both thresholds, the derivation, the operation contract and the first execution — and
  its `navigation.index_entries` moves 89 → 90.
- `scripts/task_part_pressure_probe.py` gains the ROLLOVER leg (trigger verdict, seal state,
  post-seal touches), floored on the registry declaration; its control grows to 29 rows (U1-U9).
- `scripts/gen_task_index.py` emits the `Continuation` column and
  `scripts/check_enumeration_parity.sh` reads it on both sides of pair 8;
  `scripts/control_task_index.py` grows to 26 rows.
- `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md` is `sealed`;
  `docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md` continues it.
