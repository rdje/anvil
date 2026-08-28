---
id: two-ceilings-bind-one-part-and-the-read-path-one-fires-first
title: Two ceilings bind one task-tree part, and the READ-PATH one fires first — the containment ceiling stays where it is, a second trigger reads the observed single-read refusal, and both name the same operation
answers:
  - "which ceiling should the task-tree rollover trigger read"
  - "why does the rollover trigger not fire when the active task tree is unreadable"
  - "is the per-part containment ceiling the same thing as the single-read refusal"
  - "when is a task tree too big for a session to open in full"
  - "which task trees must a session be able to open in one read"
  - "why is a sealed task tree allowed to be over the read refusal"
  - "what is the subject of the read-path rollover trigger"
  - "may the rollover trigger be re-keyed to the read ceiling"
  - "which of the two per-part triggers fires first and why"
  - "what would each per-part trigger have fired on historically"
date: 2026-08-26
status: accepted
tags: [live-document-containment, task-tree, read-path, registry, measurement, honest-limits, doctrine-enforcement]
evidence: "scripts/task_part_pressure_probe.py — the new READ PATH leg (present verdict, subject, ordering) and `--history` (what each trigger would have fired on across all 737 commits touching docs/tasks/); scripts/control_task_part_pressure_probe.py rows V1-V10, including the INVERTED floor V6 and the near-miss pair V10; docs/live-doc-registry.json (`docs/tasks/` → `limits.per_part.read_path`, declared beside the untouched `rollover`); scripts/live_doc_inventory.py --census (the READ-PATH BREACHES leg that reported the class) and its READ_LIMIT_BYTES, the observed refusal this trigger imports; SESSION_BOOTSTRAP.md Tier 2 item 1 (the read the bound is about); docs/TASK_TREE.md `## Active Task Trees` + `## PNT Selection Rules` (the subject's two artefacts); decisions 0062 §(a) (the containment trigger, and why a threshold may not disqualify its own remedy), 0064 §(b) (a rollover adopts open work), 0061 §(a) (the operation is additive), 0099 §(c) (this integer already named two quantities), 0083/0084 (a frozen ceiling ratchets down only, by a reviewed record), 0068 (an operation with no subject is not a bound), 0033 (the shadow test that keeps the number out of the registry); TOOLBOX.md §10 (`too big for one read` is not `unreadable`, and what treating it as such already cost)."
reverify: "python3 scripts/task_part_pressure_probe.py; echo pressure-exit=$?; python3 scripts/task_part_pressure_probe.py --history; echo history-exit=$?; python3 scripts/control_task_part_pressure_probe.py; echo control-exit=$?; bash scripts/check_doctrines.sh; echo doctrines-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --history, control and driver legs were unreachable until REVERIFY-EXECUTABILITY.6c5, and the control row count was stale at 39 where the harness has 42. THE OBSERVER EFFECT WAS STATED IN ADVANCE per 0055/0056 and TOOLBOX.md section 10, and it happened: this record's own leaf writes into the part the trigger fires on. THE STABLE CLAIMS ARE THE RATIO AND THE SPLIT -- the containment ceiling at 2.234x the reference -- never the last byte of 448,185. LEG 1 IS A DATED OBSERVATION: it read subject 20 of 95 parts, read-path rollover-required 1 (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4) and warning 1 when this record landed; on 2026-08-28 it reads 20 of 99, required 0 and the same warning 1 (SEMANTIC-INTROSPECTION-EXPANSION, no eligible leaf), with 5 sealed parts rather than 4 -- which is EXACTLY the transition this field predicted in its own words, -4.76 landing the fifth rollover, so it is the prediction coming true and not drift. LEG 2 DOES NOT MOVE with this tree's commits and still reads what it did: 6 parts crossed the read bound, CONTAINMENT SAID ok at 6 of 6, between 10.6 and 23.6 transactions free. Expect 42 rows / 0 failed, and read V6, V8, V9 and V10 rather than V1-V3; then all 12 doctrines PASS. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0102 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.64: which ceiling the rollover trigger reads

## Context

`scripts/live_doc_inventory.py --census` reports `docs/tasks/` as a **read-path breach**: a
surface the read contract requires **in full** that cannot be taken in one read.
[`SESSION_BOOTSTRAP.md`](../../SESSION_BOOTSTRAP.md) Tier 2 item 1 names one read
unconditionally — *"open its owning `docs/tasks/<TREE>.md` in full"* — and on `2026-08-26` the
member that contract names measures **448,185 B**, **1.71×** the **262,144 B** observed
single-read hard refusal.

**Every byte figure for that member in this record is pinned at one basis and it is named
here rather than beside each one** ([`0067`](0067-a-change-scoped-gate-must-name-its-comparison-basis.md)):
`ff35f2c`, the tip when `-4.64` began. The breaching part is the tree a session **records its
own work in**, so it grows by the act of recording — this record's own leaf took it past
**459,696 B** and it was still climbing as the record was written, `1.75×` throughout, and the
next slice will move it again. The
**ratio** and the **verdict split** are the stable claims; the last byte never was.

Meanwhile the collection's own containment regime reports **no pressure at all**:
`rollover-required 0, warning 0`. It is not broken. It is keyed to a different number —
[`0062`](0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md) §(a) measures
headroom below the **frozen per-part ceiling of 585,728 B**, which is **2.234×** the refusal,
and at 448,185 B the part still has **7.0** ordinary updates of room.

So the two bounds disagree about the same file, and the question `-4.62` registered is which
one the trigger should read. It is a real fork rather than a wording choice: the per-part
ceiling is a **containment** bound and the refusal is a **read-path** one, they answer to
different things, and [`0099`](0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md)
§(c) records this repository already having let two quantities wear one number — that same
`262144`, as both a per-**file** refusal and `0049`'s budget for a **set of seven**.

## Decision

### (a) Both bind. Neither is re-keyed, and the READ-PATH one fires first

> **The containment trigger keeps reading `ceiling.bytes`. A second trigger, declared under
> its own key, reads the OBSERVED single-read refusal over a NARROWER subject, and it fires
> first — by arithmetic before it is a preference. Both name the same operation.**

`docs/live-doc-registry.json`'s `docs/tasks/` record gains `limits.per_part.read_path`, a
sibling of `rollover` and not a replacement for it. What differs between the two triggers is
the **reference point**, the **subject**, and what a breach **costs** — not the remedy, which
is `seal_and_continue` in both cases and is asserted to be, mechanically, by a floor that
fails the probe if the two blocks ever name different operations.

### (b) The subject is narrower than the collection, and that is what makes them two triggers rather than one number

The containment trigger governs **every** part, because every part's bytes are in the
collection's. The read-path trigger governs only the parts a session can be **sent to open in
full**, and that set is the contract's own rather than a size filter invented here:
`docs/TASK_TREE.md`'s *PNT Selection Rules* step 2 reads *"the active task file named in the
`Active Task Trees` table"* and step 3 picks *"the first eligible leaf in that file's `Current
Frontier`"*. So:

| Verdict | Predicate | Measured `2026-08-26` |
| --- | --- | --- |
| `ROLLOVER` | in the live window · over the reference · **carries an eligible leaf** | **1** — `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4`, 448,185 B, next `-4.64` |
| `warning` | in the live window · over the reference · **no eligible leaf** | **1** — `SEMANTIC-INTROSPECTION-EXPANSION`, 431,714 B, *"None active"* |
| `—` | outside the live window | **75**, including all **4** sealed parts, every one of them over the reference |

The warning tier is the doctrine's own clause — *"enough capacity for the largest normal update
plus the rollover transaction"* — on a bound whose crossing event is **not an append**: such a
part becomes rollover-required with **zero bytes** of growth, the moment one leaf opens. That
is `0062` §(a)'s *"a boundary makes a rollover possible, headroom makes it required"* arriving
on the other axis.

**The four sealed parts fall out of the subject by the table's own contract, not by an
exemption anyone wrote.** A row leaves the live window at a terminal status, and a sealed part
is read **by lookup**, for one of its ids — `-4`'s own Metadata says so of `-3` in those words.
Nothing must open one in full, so nothing about them is a read-path breach.

### (c) The ordering is arithmetic, and the record is a SEPARATE claim that agrees with it

`ceiling.bytes` is `2.234×` the reference and a part reaches a ceiling **from below**, so any
part whose transaction quantum is under the **323,584 B** difference crosses the read bound
strictly first. The largest measured quantum in this collection is **23,327 B** — **13.9×**
under that — so the ordering is a property of the two numbers rather than of any part's
behaviour.

An ordering argued from arithmetic and an ordering that held are two different claims, so
`--history` measures the second across all **737** commits that have ever touched
`docs/tasks/`:

| Part | crossed the read bound | bytes there | containment said | commits late | bytes added while over |
| --- | ---: | ---: | :--- | ---: | ---: |
| `STRUCTURED-EMISSION-EXPANSION` | 2026-06-17 | 263,342 | **ok**, 23.6 txn free | 30 | 309,791 |
| `SEMANTIC-INTROSPECTION-EXPANSION` | 2026-06-24 | 273,288 | **ok**, 19.4 txn free | 18 | 158,426 |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` | 2026-08-12 | 272,260 | **ok**, 14.3 txn free | 21 | 313,245 |
| `…-ADOPTION-2` | 2026-08-16 | 278,827 | **ok**, 16.8 txn free | 21 | 290,226 |
| `…-ADOPTION-3` | 2026-08-18 | 264,979 | **ok**, 10.6 txn free | 23 | 311,771 |
| `…-ADOPTION-4` | 2026-08-19 | 272,550 | **ok**, 11.7 txn free | 16 | 175,635 |

**6 of 6.** Not one crossing found the containment trigger even at `warning`; the closest was
**10.6** transactions of headroom free against a threshold of **1**. The four that were
eventually sealed then absorbed **21 to 30** further commits and **290,226 to 313,245 B**
apiece into a member that could already not be opened in one call. The transactions column is a
**projection** and is labelled as one — `update_profile`'s own p90 estimator, **imported** and
not re-implemented, applied to that part's history up to that commit; the bytes and the headroom
beside it are exact.

### (d) Why that order is the RIGHT one, and not merely the earlier one

Firing earlier is not by itself a reason to rank a bound first. These two rank because their
breaches cost different things:

- A **containment** breach says a collection's size regime is drifting. It is a health finding,
  it is remediable later, and its ceiling is one nobody may raise anyway.
- A **read-path** breach makes a **mandatory** contract step un-performable *in the form it is
  written*. `SESSION_BOOTSTRAP.md` Tier 2 item 1 is unconditional, it is paid once per leaf, and
  [`0049`](0049-the-bootstrap-read-is-scoped-to-the-work.md) §(a)'s compaction multiplier
  applies to it too. The cost recurs; the containment one accumulates.

### (e) Re-keying the ONE trigger was the alternative, and it is refused on three independent grounds

1. **It lowers a frozen ceiling by side effect.** The trigger's reference point *is*
   `ceiling.bytes`; pointing it at `262,144` makes the effective bound **2.234× tighter** with
   no reviewed record — the ratchet [`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md)
   and [`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
   reserve for one, and the move `-4.64`'s own acceptance forbids in its own words.
2. **It mis-addresses the subject.** Six parts are over the reference and exactly **one** is in
   the read-path subject. A swapped trigger would report four **sealed** parts rollover-required
   *forever*, with no admissible remedy — a part cannot be sealed twice. That is precisely the
   self-disqualifying remedy `0062` §(a) refused when it declined to put the threshold at zero,
   and [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)'s shape.
3. **It is `0099` §(c) again**, one number doing two jobs, inside the collection whose record
   wrote that finding down.

### (f) The reference point is IMPORTED, and a number in the declaration is a hard failure

The registry declares the **source** — `scripts/live_doc_inventory.py READ_LIMIT_BYTES` — and
never the value, and `read_path_policy` **rejects any numeric value under that key**. This is
the inverted floor `unreachable_for_floored_parts` already uses for a stored member set, applied
to an environment fact: a copy here would be derivable, growth-coupled and silent
([`0033`](0033-shadow-enumeration-classification.md)'s three-part test on all three counts), and
`0099` §(c) is the measured case of exactly this integer drifting apart from itself.

## Honest limits

- **"Too big for one read" is not "unreadable", and this bound measures a COST rather than a
  blocker.** `TOOLBOX.md` §10 records what treating a size as a blocker already cost here:
  `.16` reported two trees as impossible to open and `.16a` corrected it — both stream end to
  end. `task_tree_digest.py`, `offset`/`limit` and `grep -n '^## '` all still reach every byte.
  What the breach costs is **calls**, on the one read the contract makes mandatory, every
  session.
- **The ordering is a property of two numbers, not a theorem.** A part whose quantum exceeded
  323,584 B would reach containment first. None exists, at a measured maximum of 23,327 B, and
  none is plausible — but the claim is *these numbers*, not *any numbers*.
- **Nothing gates this, exactly as nothing gates the containment trigger.** `0062`'s
  `not_gated` note is restated rather than widened: the probe is an instrument, and a part past
  either trigger prints at **exit 0**. `-4.66` owns the sequencing question a gate would open,
  and it already knows a gate registered today lands **RED**.
- **This record leaves the repository in a declared rollover-required state, on purpose and for
  exactly one leaf.** `-4.76` is registered as the remediation owner and takes the frontier's
  first order. Bundling the fifth rollover into this commit would have put two task-tree leaves
  in one commit, which `COMMIT.md`'s task-tree rule 3 forbids; leaving the state undeclared
  would have been the silence this leaf exists to end.
- **THE ORDERING HAS A PRICE AND THIS RECORD DID NOT STATE IT — ADDED `2026-08-26`, ADDITIVELY
  PER [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md), IN THE SESSION THAT
  LANDED IT AND BEFORE THE REMEDY RAN.** Nothing above is wrong; a consequence was missing, and
  it is the main one. A trigger that fires earlier mints parts more often. Measured on the same
  walk, over the four parts that have reached the containment ceiling: **median 24** commits to
  the read bound against **median 46** to the ceiling — so this ruling mints a part **1.86×**
  more often (range 18–29 against 40–53). It is a **rate, not a violation**: this collection has
  no member cap to breach — `file_count` is `inapplicable`, replaced by
  `aggregate_change_authority` ([`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md))
  — and every member still arrives under a resolvable work-unit id. Whether the *rate* is itself
  a problem is `-4.24`'s question, and this measurement is its denominator. It is now a leg of
  `--history` rather than a sentence, so a later reader re-derives it instead of trusting it.
- **The `--history` walk is over `docs/tasks/` alone.** It says nothing about whether other
  surfaces' bounds order the same way; `-4.61` and `-4.4` own the class-wide route census.

## Consequences

- `docs/live-doc-registry.json`'s `docs/tasks/` record gains `limits.per_part.read_path`, with
  the reference source, the subject, both verdict predicates, the ordering, the refused swap,
  the non-licenses and the honest limits. `limits.per_part.rollover` is **unchanged**, and so is
  `ceiling.bytes`.
- `scripts/task_part_pressure_probe.py` gains a fifth leg (READ PATH) and a `--history` mode,
  plus a `--read-limit` rung-R1 sweep; `scripts/control_task_part_pressure_probe.py` grows to
  **39** rows with `V1`-`V10`.
- `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.76` is registered as the read-path rollover's
  remediation owner: perform the fifth `seal_and_continue`, and rule on
  `SEMANTIC-INTROSPECTION-EXPANSION`'s warning.
- `TOOLBOX.md` §10's row for the probe, and `docs/toolbox/task-part-pressure-probe.md`, record
  the fifth leg and the new mode.
