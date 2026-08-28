---
id: a-second-debt-dimension-is-not-declarable-so-navigation-lands-first
title: A record holds ONE transition_debt with ONE dimension's key set — so a per-part target may not be minted while navigation is still past a target, and the eligibility to depart is the CLASS rather than the kind
answers:
  - "may a maintained_reference singleton carry an arithmetic per-part limit"
  - "why can a record not declare two transition_debt dimensions"
  - "what happens when a surface is past its navigation target and its per-part target"
  - "when may a record leave its limit kind's default debt dimension"
  - "why is a per-part target deferred rather than refused on three surfaces"
  - "what does the departure guard still catch after it was widened"
  - "which limit kinds can depart from their default debt dimension"
  - "is the lifecycle to limits.kind pairing asserted anywhere"
date: 2026-08-19
status: accepted
tags: [live-document-containment, maintained-reference, transition-debt, debt-dimension, honest-limits, sequencing]
evidence: "scripts/live_doc_inventory.py `departure_breach`, `debt_dimension`, `DEBT_REQUIRED_BY_DIMENSION`, `DEBT_BASELINE_KEYS`, `navigation_state`, `part_state`; scripts/control_debt_dimension_departure.py (13 rows, rung R1); two `git worktree` mint probes at HEAD recorded in docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md at `-4.3b` and `-4.3b2`; docs/live-doc-registry.json; LIVE_DOCUMENT_SIZE_CONTAINMENT.md `Derive pressure limits from the retained surface`; decisions 0067, 0068, 0083, 0084, 0093. Measured 2026-08-19."
reverify: "python3 scripts/control_debt_dimension_departure.py; echo control-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --debt leg was unreachable until REVERIFY-EXECUTABILITY.6c5. Expect 13 rows, 0 failed, then --debt exit 0. THE STABLE CLAIMS ARE THE THREE DIRECTIONS: L1 reports ZERO departure breaches over the live limited records, L3 reports that the ordering half HAS a subject, and L4 reports that EVERY live authority_governed record is maintained_reference, which is what makes the pairing hold and what nothing else asserts. THE POPULATIONS BESIDE THEM MOVE AND ARE DATED OBSERVATIONS, not expectations (0114): this field pinned 42 limited records, 3 singletons and 19 authority_governed when it landed; on 2026-08-28 the same rows read 44, 2 and 21. A re-run printing different populations under the same three directions is the registry growing, not the claim drifting. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0095 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b2`: two dimensions, one record

## Context

[`0093`](0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md) ruled what a
part is for each of the fourteen `maintained_reference` singletons and left `-4.3b` to mint the
limits it licenses. Running that mint against the live checkers — rather than reading them —
returned two refusals, and neither was about a number.

**The first is a landed guard.** `debt_dimension()` returns `per_part` the moment a record
carries a numeric `per_part.health_target.bytes`, and `--debt` treats a departure from
`DEBT_DIMENSION[kind]` as a checked event. `.16b2` admitted exactly one departing shape — *"only
a maintained_reference **COLLECTION** may carry an arithmetic per-part block beside its class
navigation targets"* — because when it was written the class's singletons had no parts to bound.

**The second has no owner at all.** A record holds **one** `transition_debt`, and
`DEBT_REQUIRED_BY_DIMENSION` gives each dimension a *different* required key set. Probed on
`knowledge-map/FAQ.md` in a worktree at `HEAD`, minting a per-part block made its landed record
invalid in **both** directions at once: *omits `allowance_bytes`, `allowance_source`,
`ceiling_unchanged_since`, `parts_past_target`* **and** *declares `target_unchanged_since`,
`targets_past`, which this dimension does not define.*

## Decision

### (a) The eligibility to depart is the CLASS, not the kind

The guard's own stated reason — the doctrine requires this class to bound each part while
replacing the fixed aggregate cap with exact per-change authority — is a fact about the
**class**. It says nothing about singleton versus collection, and it was narrowed to `collection`
only because `0093`'s question had no answer yet. The test becomes
`lifecycle == maintained_reference`.

**What that still catches, measured rather than asserted — and the first statement of it was
wrong.** The draft claimed the class test *"still binds 23 of 42 limited records, every one of
another lifecycle"*. `scripts/control_debt_dimension_departure.py`'s row `A1` failed on it:
`_per_part_block` reads `per_part` for `partitioned` and `authority_governed` **only**, and
`partitioned` already *defaults* to `per_part` — so **`authority_governed` is the one kind that
can depart at all**, and the other 23 records cannot reach the branch. What the class test binds
is one shape: a **foreign lifecycle wearing `authority_governed`**. Constructed in a worktree,
that record passes `--classify`, `--authority`, `--partitions` and `--operations`; this guard is
its only observer. The `lifecycle` ↔ `limits.kind` pairing is 1:1 across all 42 records and is
**asserted nowhere** — `--partitions`' 1:1 clause selects on lifecycle, so a mis-paired record is
invisible to it. An incidental observer is not an owner, and that gap is registered as `-4.51`.

### (b) A second dimension is not declarable, so the per-part target waits for navigation

A record that departs onto `per_part` while its **navigation** dimension is still past a target
has two breaches and one place to declare them. Declaring the per-part one does not *forget* the
navigation baseline — it **retires** it, which is the rewrite
[`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md) and
[`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md) forbid,
arriving through a shape change instead of through an edit.

So `--debt` fails a departure whose record's navigation state is not `ok`, with a hint naming
that record's own navigation owner. **The honest state for such a surface is the one the class
already has:** `per_part.status: pending` naming the leaf that discharges the navigation debt —
a deferral with an owner and an unblock condition, never a permanent exemption.

The doctrine's own sentence points the same way without being stretched into a proof:
*"Classification alone never waives a monolith's existing debt; semantic partition and complete
navigation land first."* Navigation is named as landing first. The **mechanical** argument above
is what makes it a check.

### (c) The two rejected outcomes, each on a measurement

- **A record may carry more than one debt dimension.** Rejected on its cost against its subject.
  It is a shape change to `transition_debt` reaching `DEBT_REQUIRED_BY_DIMENSION`,
  `DEBT_BASELINE_KEYS`, `DEBT_MONOTONIC_KEYS`, `_pinned_baseline`, `debt_report`,
  `compliance_state`, `--state` and all 14 landed records — to represent a state with **zero**
  subjects, because every one of the three affected surfaces has a live owner for its navigation
  debt. [`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md): an operation
  that has never had a subject is not a bound. If a surface ever owes both with no discharge
  path, that record is the repair and this one names the trigger.
- **Refuse the per-part mint on those three permanently.** Rejected because it is a *deferral*
  dressed as a verdict: `pending` with a resolving owner is already what the class declares for
  an unminted limit, and `--authority` already gates it. Nothing is left silently unlimited.

## Consequences

- **`-4.3b3` mints ELEVEN and defers three.** The three are `USER_GUIDE.md` (navigation `debt`,
  owner `-4.3c` at frontier order 3), `docs/AGENT_INTROSPECTION_SCHEMA.md` and
  `knowledge-map/FAQ.md` (navigation `UNREACHED`, owner `-4.6` at order 6). Both owners already
  sit ahead of where the mint would, so **no row is re-ordered by this ruling**.
  `knowledge-map/templates/FACT_TEMPLATE.md` is `UNREACHED` too and is **not** one of them: its
  verdict is `inapplicable`, so it mints no target and stays on `navigation`.
- **The guard is silent today and has a subject.** 0 departure breaches over 42 limited records —
  the four collections that already depart all read `ok` on navigation, so the collision has never
  been live — and exactly 3 singletons would breach it. A guard placed ahead of a mint is supposed
  to look like that.
- **Honest limit.** This binds a record that DEPARTS. A record whose navigation is past a target
  and that mints no per-part block is untouched, correctly — its navigation debt is declarable and
  declared. Nothing here observes a surface that owes both and declares neither, because the
  coverage leg `(a)` in `debt_report` already fails that on the dimension it is measured against,
  and only on that one.
