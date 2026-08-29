---
id: a-read-path-warning-authorizes-no-seal-and-names-the-act-it-constrains
title: A read-path `warning` authorizes no seal — it is `0062`'s *possible*, its remedy has no present subject, so the declaration names the future act it constrains and the tier is not a debt
answers:
  - "does a read-path warning require a task tree to be sealed"
  - "may I seal a task tree because it is too big to read in one call"
  - "what discharges a read-path warning on a task tree"
  - "why is SEMANTIC-INTROSPECTION-EXPANSION not sealed"
  - "how does a task tree enter and leave the read-path warning tier"
  - "is a task tree over the single-read refusal in debt"
  - "what must happen before a leaf is registered in an oversized dormant task tree"
  - "why is a warning tier a precondition rather than a countdown"
  - "which trigger authorized the first seal_and_continue"
  - "can a read-path warning part grow into rollover-required"
date: 2026-08-26
status: accepted
tags: [live-document-containment, task-tree, read-path, registry, measurement, honest-limits, vocabulary]
evidence: "scripts/task_part_pressure_probe.py — the READ PATH leg (the verdict, the per-part table behind it, and the fifth floor + PRECONDITION block this record adds) and scripts/rollover_minimal_cost_probe.py --part SEMANTIC-INTROSPECTION-EXPANSION (the seal cost and the open-work census); scripts/control_task_part_pressure_probe.py rows V12 (the floor fires when the precondition is deleted) and V13 (it is printed only when the tier has a member) beside the standing V1-V11; docs/live-doc-registry.json (`docs/tasks/` → `limits.per_part.read_path.warning_precondition`, and the additive amendment to `warning`); docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md `## Current Frontier` (the no-frontier boundary) and docs/tasks/STRUCTURED-EMISSION-EXPANSION.md at b15d24253^ (the first seal's own read-path state); decisions 0062 §(a) and its non-licenses (a boundary makes a rollover possible, headroom makes it required; sealing for byte relief is not authorized), 0102 §(b) (the warning tier read onto that sentence), 0064 §(a)/§(c) (the mandatory seal write, and the O(1)/O(n) asymmetry), 0061 §(a) and 0083 (an additive operation cannot repay a baseline; a baseline ratchets the declaration), 0068 (an operation with no subject is not a bound); TOOLBOX.md §10 (`unmet` is not debt, and a surface with no reachable limit is unreachable or unmeasured); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.32` (SEMANTIC-INTROSPECTION-EXPANSION placed OUT of the capability-lane registration scope, which is why no scheduled act opens its frontier)."
reverify: "python3 scripts/task_part_pressure_probe.py; echo part-pressure-exit=$?; git cat-file -s $(git rev-parse b15d24253^:docs/tasks/STRUCTURED-EMISSION-EXPANSION.md); echo precedent-bytes-exit=$?; python3 scripts/rollover_minimal_cost_probe.py --part SEMANTIC-INTROSPECTION-EXPANSION; echo seal-cost-exit=$?; python3 scripts/control_task_part_pressure_probe.py; echo pressure-control-exit=$?; bash scripts/check_doctrines.sh; echo doctrines-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4c1, replaced outright on the 0030 precedent, non-silently per 0056. WHAT WAS BROKEN: this field OPENED with prose and spread its five commands through it and through interleaved comments, so pasting it was a bash syntax error and NONE of the five ran — a reverify: is ONE LINE, and everything after the single trailing hash is INERT. All five are now legs, unchanged, each echoing its own exit status. None writes: check_doctrines.sh was grepped for git add first and has none, the staging living in the hook. Leg 5 is the whole registry, so this takes minutes. THE BASIS is ab992dc, the tip when -5.2 began, and UNLIKE 0102 this record's subject is untouched by that leaf — SEMANTIC-INTROSPECTION-EXPANSION has taken 0 commits since 5dfb344, so a different byte figure is a change in that tree rather than growth under the measurement. THE STABLE CLAIMS ARE THE PAIR AND THE SPLIT, never the last byte: one tier member, containment ok beside read-path warning. Read leg 1's READ PATH and HEADROOM legs together, with the PRECONDITION block beneath the tier, read from the registry rather than composed. Leg 2 is pinned at a historical revision and does not move; over that blob frontier_integrity.parse_text and index_frontier_agreement.next_open return None. In leg 4 read V12 and V13, not V1 to V3: V12 whitespaces warning_precondition and the probe must FLOOR — present-and-empty is the near miss for a floor testing presence alone; V13 is the SILENT half, sweeping read-limit so the block is ABSENT on an empty tier and present otherwise, since a declaration printed unconditionally is a banner. DATED OBSERVATIONS, never expectations: on 2026-08-29 leg 1 reads read-path rollover-required 0, warning 1, that part at 431,714 B = 1.65x the 262,144 B reference with no eligible leaf, and ok on containment with 9.0 transactions free; over the same JSON 8 of 20 live-window parts carry no eligible leaf and exactly 1 is over the reference, the next largest being DOWNSTREAM-ADAPTER-EXPANSION at 0.25x; leg 2 reads 571398 = 2.18x, and 0062 section (f) records the containment trigger at 0.9 transactions as what authorized that seal; leg 3 reads 50 B against 154,014 B, FITS, 3 of 73 nodes open with 0 leaves; leg 4 reads 42 rows 0 failed; leg 5 reads all 12 PASS."
---

# 0103 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2: what a read-path `warning` is owed

## Context

[`0102`](0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md) left the
repository with two read-path findings and named `-4.76` the remediation owner of both. The
first — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4` at `rollover-required` — was discharged
at `-5.1` by the fifth `seal_and_continue`. This record settles the second, which that leaf's
acceptance deliberately did **not** bundle: **`SEMANTIC-INTROSPECTION-EXPANSION` sits at
read-path `warning`** — `431,714 B`, `1.65×` the imported `262,144 B` single-read refusal, in
`docs/TASK_TREE.md`'s live window, reading *"None active"*.

`-4.76` named three admissible dispositions and forbade the fourth in advance: seal it at its
empty frontier, rule it outside the subject, or own it as a debt — *"argue it; do not seal it
for byte relief, which is `0062`'s non-license (1) verbatim."*

The question is real rather than cosmetic because this tier has a property the containment
trigger's warning does not: **its crossing event is not an append.** A part here needs zero
bytes of growth to become required — only one leaf opening. So *"watch it"*, the whole content
of a byte warning, is not available, and something has to say what the tier is actually owed.

## Decision

### (a) The warning authorizes NO seal, and a precedent proves it rather than the prose

> **A read-path `warning` is [`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)
> §(a)'s *"a boundary makes a rollover POSSIBLE"*, never its *"headroom makes it REQUIRED"*.
> It is not a defect, it is not discharged by any act today, and it does not license
> `seal_and_continue`.**

[`0102`](0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md) §(b) already
mapped this tier onto that sentence in those words. What was missing is that the mapping has a
**consequence**, and the consequence is the one an author reaching for a cheap seal needs.

The argument is not analogy. It is this repository's **own first execution**, replayed:

| At `b15d24253^` — the tree the FIRST seal closed | Reading |
| --- | --- |
| `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md` | **571,398 B** = **2.18×** the read reference |
| `index_frontier_agreement.next_open` over that blob | **`None`** |
| its read-path state, therefore | **exactly this tier** |
| what actually authorized the seal ([`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(f)) | the **containment** trigger, at **0.9** transactions |

The first sealed part was in the `warning` state when it was sealed, and the read-path state
is not what authorized it — the containment trigger reading `required` was. Run the same pair
against today's subject and the second number inverts:

| Part | read-path | containment |
| --- | --- | --- |
| `STRUCTURED-EMISSION-EXPANSION` @ `b15d24253^` | `warning` | **`ROLLOVER`** — 0.9 txn |
| `SEMANTIC-INTROSPECTION-EXPANSION` @ `ab992dc` | `warning` | **`ok`** — 9.0 txn free |

Neither trigger says *required* on this part. `0062` §(a) is the rule for exactly that state,
and it was written against a measured 1-of-9: nine members sat at an empty-frontier boundary
and **eight were left alone**. The same shape is live today — **8 of 20** live-window parts
carry no eligible leaf, and **exactly 1 of those 8** is over the read reference, the next
largest being `DOWNSTREAM-ADAPTER-EXPANSION` at `64,714 B` = `0.25×`, a **6.7×** gap. The
boundary is shared by eight; the trigger nominates one; and it nominates it only at `warning`.

**Non-license (1) is not what forbids this, and saying so precisely matters.** That clause
forbids sealing a `docs/tasks/` part to relieve `docs/TASK_TREE.md` — *"a different limit on a
different surface"*. Here the trigger reading is on this part, on this surface, under this
collection's own per-part block, so the clause is not engaged. What forbids the seal is the
sentence non-license (1) was derived **from**: the trigger says `warning`, and a warning has
never authorized the operation.

### (b) The tier has ONE inbound and TWO outbound edges, which is why it takes a precondition and not a countdown

A byte warning is a countdown because growth is the only edge. This tier's edges are different,
and enumerating them is what shows a countdown has nothing to count:

| Edge | Event | Verdict after |
| --- | --- | --- |
| **in** | a **frontier-emptying** commit on a part already over the reference | `warning` |
| **out** | a leaf is registered | `ROLLOVER` |
| **out** | `seal_and_continue` | `—` (outside the subject) |

There is no *grow-into-breach* edge at all, and the measured consequence is that **a warning
part is dormant by construction**: it has no eligible leaf, so no slice writes to it.
`SEMANTIC-INTROSPECTION-EXPANSION` entered at `5dfb344` (`2026-08-15`, the commit that closed
`.16`) already at `431,714 B`, and has taken **0 commits and 0 bytes** in the eleven days
since — the same figure, still.

So the honest expression of *"enough capacity for one update plus the rollover"* on this axis
is not a number. It is a **precondition on the one outbound edge that leads to breach**:

> **A part at `warning` may not be given an eligible leaf. The act that would register one
> performs `seal_and_continue` on that part first, in its own commit
> ([`COMMIT.md`](../../COMMIT.md) task-tree rule 3 forbids two leaves in one), and registers
> the leaf in the successor.**

**Its violation is already reported, and no new machinery claims otherwise.** A part that
carries an eligible leaf while over the reference *is* the `rollover_required` verdict
`0102` §(b) defines. The enforcement leg existed before this record; what this record adds is
its **name**, so the required tier reads as a breached precondition rather than as a state
that merely arrived.

### (c) The declaration carries it, and the probe refuses to report the tier without it

A rule that lives only in a decision record is the prose `DOCTRINE_ENFORCEMENT.md` §1 calls a
suggestion. So `docs/live-doc-registry.json`'s `read_path` block gains
**`warning_precondition`**, and `scripts/task_part_pressure_probe.py` gains a **fifth floor**:
the block must declare it, non-empty, or the leg does not run at all. This is the same
treatment the block's other four keys already get — *"the declaration has a real reader rather
than being documentation no leg reads"* — applied to the one tier whose remedy has no present
subject.

The report prints it **only when the tier has a member**, because a declaration printed
unconditionally is a banner and a reader learns nothing from a banner. Both halves are
controlled: **V12** sets the key to whitespace and requires the floor to fire — a key present
and empty is the near miss for a floor that tested presence alone — and **V13** sweeps
`--read-limit` to both endpoints and requires the block **absent** with an empty tier and
**present** with a full one.

### (d) It is NOT a debt, and the vocabulary is refused rather than merely unused

`-4.76` offered *"own it as a debt with a named trigger"*. The trigger is taken; the **debt**
is refused, on the doctrine's own terms:

- A debt entry needs a **baseline** and an operation that repays it **on the dimension it is
  pinned on** ([`0061`](0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md)
  §(a), [`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md)). This
  axis has neither. Its reference is an **imported environment fact** that
  [`0102`](0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md) §(f) makes a
  hard failure to write a number for, so there is nothing to pin a baseline **against**; and
  `seal_and_continue` is additive, discharging this bound by **subject exit** rather than by
  bytes.
- `TOOLBOX.md` §10 already draws the line from the other direction: *"a surface with no limit
  is unmeasured, never compliant — and never in debt"*, and `unmet` is a **missing mechanism**
  with an owner. Here the mechanism exists, the remedy exists, and **nothing is missing**.
  Recording an owed act as a number instead of naming the act is the disposal
  [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(f) forbids.

### (e) Ruling it OUTSIDE the subject is refused, because it deletes the only non-breaching tier

The third disposition — a no-frontier tree is outside the read-path subject after all — has a
real argument behind it: `docs/TASK_TREE.md`'s *PNT Selection Rules* step 1 reads the index
first, and that table's row contract makes the *Current frontier* cell answer step 3's question
(*"None active"*) before step 2 opens anything. So today nothing is actually obliged to open
`SEMANTIC-INTROSPECTION-EXPANSION` in full — which is precisely why the probe reads `warning`
and not `ROLLOVER`.

It is refused because of what it would cost. `warning` is the **only** state on this axis a
part can occupy without the mandatory read already being un-performable. Emptying it by
definition leaves a bound that first speaks at breach — and
[`0102`](0102-two-ceilings-bind-one-part-and-the-read-path-one-fires-first.md) §(d) ranks this
bound first *because* its breach makes a mandatory step un-performable rather than merely
untidy. Deleting a tier the doctrine's own sentence mints, so that a reading goes away, is the
raise-the-target-until-the-breach-disappears move `0083`/`0084` and `-5.41`'s acceptance forbid
on the other axis, arriving as a subject narrowing instead of as a number.

## Honest limits

- **The deferral is not free, and its price is measured rather than waved past.** Sealing is
  cheapest **now**: `rollover_minimal_cost_probe.py --part SEMANTIC-INTROSPECTION-EXPANSION`
  costs the mandatory write at **50 B** against **154,014 B** of headroom, and the part has
  **3 of 73 nodes open — 0 leaves, 3 containers**, so a successor would adopt **nothing**.
  Whenever the lane does resume, the seal costs the same 50 B **plus** the adoption of whatever
  that act would have registered. Deferring buys not minting a part on a reading, and pays for
  it in one future adoption. That is `0064` §(c)'s O(1)/O(n) asymmetry read forward, and it is
  the strongest argument on the other side.
- **No scheduled act will open this tree's frontier, so the warning may sit indefinitely.**
  `-2.32`'s acceptance puts `SEMANTIC-INTROSPECTION-EXPANSION` **out of scope** for the
  capability-lane registration leaf (`-5.14`) by name and with a reason — its own text says
  *"open-ended breadth"* and names no candidate, and the *Splitting Rules* forbid inventing a
  vague node there. A tier that can be occupied forever is a report of a **latent** cost, not
  an imminent one, and this record does not dress it as urgency it does not have.
- **The state machine in §(b) follows from the two verdict predicates; its two instances are
  confirmations, not a survey.** The edges are arithmetic — the predicates admit no other
  transition — but no walk of the tier's *membership* over history was run. `--history`
  measures bytes at each crossing, never verdicts, so *"has any part ever entered this tier
  another way"* stays unmeasured and is stated as unmeasured.
- **The floor asserts the declaration exists, never that an author obeyed it.** Nothing gates
  the precondition, exactly as `0062`'s `not_gated` note says of the trigger itself; `-5.3`
  owns the gate question and already knows a gate registered today lands RED. And
  `warning_precondition` is **prose in a JSON field** — `DOCTRINE_ENFORCEMENT.md` §9's last
  bullet holds here in full: nothing in the registry reads a claim published in a sentence.
- **`SEMANTIC-INTROSPECTION-EXPANSION` stays `active` and stays in the live window**, at
  `1.65×` the reference. This record does not make that part smaller, readable in one call, or
  compliant. It rules that the state is correctly reported and correctly un-actioned, and it
  names what will be owed and when.

## Consequences

- `docs/live-doc-registry.json`'s `docs/tasks/` → `limits.per_part.read_path` gains
  `warning_precondition`; its `warning` field is amended **additively** per
  [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) — the measurement is
  untouched and only the consequence was added.
- `scripts/task_part_pressure_probe.py` gains the fifth read-path floor and a `PRECONDITION`
  block printed only when the tier is non-empty;
  `scripts/control_task_part_pressure_probe.py` grows **40 → 42** rows (`V12`, `V13`).
- `docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md` is **not** sealed and no byte of it is
  touched. The read-path leg keeps reporting `warning 1`, and that is the intended steady
  state rather than an outstanding item.
- `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.2` closes, which discharges the second half of
  `-4.76` and, with `-5.1`, all of `0102`'s registered remediation.
