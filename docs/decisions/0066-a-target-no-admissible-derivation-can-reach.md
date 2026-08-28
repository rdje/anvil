---
id: a-target-no-admissible-derivation-can-reach
title: A per-part target whose contract-protected floor already exceeds it is UNREACHABLE, not in debt — and re-deriving the number is insufficient rather than merely unchosen, because the whole admissible derivation space is bounded below the floor
answers:
  - "why was the docs/tasks per-part target not re-derived from the evidence contract"
  - "what is the difference between an unreachable limit and a transition debt"
  - "how big can a per-part target legitimately get"
  - "why can a task file over its per-part target never come back under it"
  - "how do I declare an unreachable limit without storing the set it applies to"
  - "what did the docs/tasks per-part multiplicand re-measure change"
date: 2026-08-14
status: accepted
tags: [containment, task-tree, measurement, registry, honest-limits, doctrine-enforcement]
evidence: docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.16b3c` (the acceptance this settles, in the sealed predecessor); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.2` (the adopted leaf that executed it); docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md §(b) (the finding inherited); docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md §(a) (the only bounding operation this collection has, and its additivity); docs/decisions/0053-changes-md-retirement.md (what made the task leaf the sole live-doc evidence surface); docs/live-doc-registry.json `docs/tasks/` → `limits.per_part.unreachable_for_floored_parts` (the declaration); scripts/live_doc_inventory.py `unreachable_declaration()` (the leg that re-derives it); scripts/control_partition_declarations.sh rows V1–V7 (the control, including the §9 delete-the-subject row); scripts/task_part_pressure_probe.py (the EVIDENCE FLOOR leg the presence predicate reuses)
reverify: "python3 scripts/live_doc_inventory.py --partitions; echo partitions-exit=$?; bash scripts/control_partition_declarations.sh; echo control-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the control was unreachable until REVERIFY-EXECUTABILITY.6c3. THE STABLE CLAIM IS exit 0 and the arithmetic in this note; the TARGET FIGURE MOVES with the registry and is a DATED OBSERVATION here, never an expectation: docs/tasks/ read a 23,552 B target on 2026-08-14 when this record landed, 25,600 B on 2026-08-28. The command is the authority for today. IN LEG 2 read row V6 -- it deletes the declaration outright and MUST fire, which is what stops this record leg from passing vacuously; the row total grows as rows are added. THE LOAD-BEARING ARITHMETIC IS ONE LINE: health_target.lines times health_target.max_line_bytes is the ceiling of the whole derivation space, and this record is FALSIFIED the day a part evidence leg fits under it. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5b under 0114, which rules that an annotation pins a command SHAPE and that a measurement the repository moves is a DATED OBSERVATION and never an expect; the published figures are KEPT and re-labelled rather than deleted, because deleting them would destroy the comparison that makes the movement legible. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0066 - the per-part target `.16b3c` left open, settled

## Context

[`0061`](0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) §(b)
measured something the derivation had not anticipated: the evidence leg that
[`0053`](0053-changes-md-retirement.md) made the **sole** live-doc record of what a slice
built — a leaf's `Verification:` field plus the tree's `## Verification Log` — is large
enough that for a growing minority of `docs/tasks/` parts it **alone** exceeds the
whole-file per-part target. Those parts cannot reach the target by any operation this
repository permits, so the target is not a debt with an owner; it is a number with one.

`.16b3c` was registered to settle it and offered exactly two admissible outcomes —
**(a)** re-derive the per-member cost from the evidence contract, or **(b)** record the
target `unreachable` for the floored class with the authority, the reason and the floor
stated — and one forbidden one, **(c)** fitting the number to today's sizes. It was
adopted at `-2.1` as `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2` and carries that
tree's standing instruction to **re-confirm the premise before working the leaf**.

## Decision

### (a) The premise holds, and moved in three particulars — recorded, not absorbed

Re-measured `2026-08-14` against the post-rollover tree:

| Claim at `.16b3c` | Today | Reading |
| --- | --- | --- |
| evidence leg `1,185,432 B` | **`1,242,990 B`** (29.7 % of the aggregate) | grew with the work |
| **`14 of 89`** parts floored | **`14 of 91`** | the *count* is unchanged; the denominator moved because two rollovers added members |
| `2,936 B` per node | that is the **worst part's**; the collection's per-part **median is 748 B** | the under-cost is real but **1.15×** at the median and 4.5× only at the tail |

The third row matters: `.16b3c` diagnosed the derivation as costing a node at its record
**shape** (10 lines × 65 B/line = 650 B) where `DOCTRINE_ENFORCEMENT.md` §6 fixes its
**content**, and quoted a 4.5× under-cost. The diagnosis is right and the multiple is a
tail figure. Stating the median alongside it is what keeps the repair proportionate.

### (b) Outcome (a) is INSUFFICIENT, not merely unchosen — and the bound is one line

The whole admissible derivation space has a ceiling, and it is derivable rather than
argued. `_derive_block_target()` names exactly **two** cost models and no third: prose at
the achievable density (**65 B/line**) and a **row** at the reviewed content line
(**384 B**). The row constant is *also* this collection's `max_line_bytes` health target,
so **no contract-compliant part may carry a wider line**. Therefore the largest number any
re-derivation can mint for an N-line contract is

```
health_target.lines × health_target.max_line_bytes  =  358 × 384  =  137,472 B
```

and at that bound **one part's evidence alone is still `268,021 B` — `1.95×` it**. So no
target this method can produce is reachable by the floored class. That is the operative
finding: (a) was tested and fails, rather than being passed over for (b).

A second, independent reason it cannot be derived at all. `.4b1`'s method needs a
**reviewed survivor** for its per-element constant; `README.md` is this repository's only
one (`class_limits.partitioned_canonical.reviewed_survivor`) and it contains no evidence
record. A landing page's prose section and a §6 evidence record are not the same kind of
line. Measuring a constant from `docs/tasks/` instead is outcome **(c)**, forbidden.

And raising the target to the bound would retire **36 of 40** over-target breaches on a
number change — the shape `.17` forbids in its own words.

### (c) So the target STANDS, and the floored class is declared `unreachable`

The target is honest as a **forward** bound on a part that has not yet landed, and
unreachable for a part already floored. The doctrine's debt vocabulary does not fit,
because a baseline needs an operation that can repay it and this collection has none: its
only bounding operation is `seal_and_continue`, which [`0061`](0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md) §(a)
and [`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(a)
both establish is **additive**, and `0038`/`0031` forbid rewriting a landed record. This is
the label `TOOLBOX.md` §10 already draws for `unmet`, reached from the other direction: a
surface with no reachable limit is **not compliant, and not in debt either**.

### (d) The declaration carries the RULE; the set is derived, presence included

`limits.per_part.unreachable_for_floored_parts` states the predicate, the floor and its
authority, the re-derived bound, and the instrument that measures it. It stores **no member
list and no count** — that would be derivable, growth-coupled and silent, `0033`'s
three-part shadow test on all three counts, and `.20` already repaired exactly that shape
by deleting three stored tallies. So `members` / `count` / `parts` **fail closed** rather
than merely being absent, which is `.20`'s second lesson.

**Presence is derived too, and that is what stops the leg passing vacuously.** A leg that
only validated a block it *found* would be silent on the block's **deletion** —
`DOCTRINE_ENFORCEMENT.md` §9's acceptance test failing on the day it was written. So the
floored count is measured from the tree with `task_part_pressure_probe.dissect`, the one
extractor that already owns what the evidence leg is, and the block is **required** exactly
where that count is nonzero and **forbidden** where it is zero. Row **V6** deletes the
declaration outright and fires; it is the row to read.

### (e) One number moved, mechanically, and its side effect is disclosed rather than claimed

`--partitions` **re-measures** the multiplicand by design. `-2.1`'s rollover added a 91st
member and the p90 nodes-per-part went **14 → 15**, so the target follows: `8 × 26 + 10 ×
15 = 358` lines, `358 × 65 = 23,270` to the nearest KiB = **23,552 B**. Parts whose
evidence alone exceeds the target went **14 → 13** and parts over target stayed **40**.
**Neither is progress**, and the raise is not the settlement — the settlement is §(b)/(c),
which holds at either number.

That a **measured p90** makes this target drift *upward* as the collection grows is a
defect in the derivation and not a feature of it: it is outcome (c) arriving through a
factor instead of through the target. Bounding it needs a nodes-per-tree bound the
contract does not state (*Splitting Rules* split on reviewability, never on count), which
is an unresolved policy choice — so it is **registered as `-2.23`**, not settled here.

### (f) What the debt baseline did — nothing

**`571,398 B`, byte for byte**, and the frozen ceiling **`585,728 B`** likewise. A
re-derived target changes what the baseline is measured *against*, never the baseline.
The `remediation_owner` moved `.16b3c` → `-2.2` for a reason that generalizes past this
record: **`.16b3c`'s file is closed to writes**, and `COMMIT.md` step 2 requires a
completing leaf to write its `Verification:` into the file that owns it, so an owner in a
sealed part **cannot be completed**. That class is not confined to this record: with this
one repaired, **42** further `owner` / `remediation_owner` fields across the registry still
name one of the 20 adopted ids — measured, with the adopted set read from the successor
tree rather than typed — so it is registered as **`-2.22`** and not swept here. An
`authority` or `pinned_by_leaf` field naming a sealed-part id is **correct and must not
move**: it records who decided something, which is a historical fact ([`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md)).

## Consequences

- `docs/tasks/`'s per-part target is settled: **23,552 B**, contract-derived, with the
  floored class declared `unreachable` under a re-derived bound.
- `--partitions` gains one leg (`unreachable_declaration()`) and
  `control_partition_declarations.sh` gains **seven** rows (**30** total, V1–V7).
- Two leaves open: **`-2.22`** (registry owners naming sealed-part ids) and **`-2.23`**
  (a target whose measured factor drifts upward).
- **Honest limit, stated rather than discovered.** None of this is *gated*: no mode of
  `live_doc_inventory.py` is registered in `scripts/check_doctrines.sh` until `-2.8`. This
  slice found `--partitions` and `--authority` **red on an unmutated tree**, left that way
  by `-2.1` two commits earlier, with a Verification Log that correctly recorded all 11
  registered doctrines green. That is `TOOLBOX.md` §10's `.10d` failure recurring, and it
  will keep recurring until `-2.8` lands.

**Transferable rule: before re-deriving a limit that is being missed, compute the ceiling
of the space the derivation can reach — if the floor sits above it, the number was never
the problem, and the honest move is to say the limit is unreachable rather than to raise
it until the breach disappears.**
