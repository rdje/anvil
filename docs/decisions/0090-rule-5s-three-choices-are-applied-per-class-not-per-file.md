---
id: rule-5s-three-choices-are-applied-per-class-not-per-file
title: A ledger whose sections do not share a boundary KIND is not one ledger — rule 5's three choices are applied per class, and a routing is refuted by a residue against the corpus it would route to
answers:
  - "how is DEVELOPMENT_NOTES.md bounded"
  - "should development notes be routed into decision records"
  - "may a live document be frozen while a workflow step mandates appending to it"
  - "what refutes routing content to another surface"
  - "why do DEVELOPMENT_NOTES.md's current_window and seal_boundary have no answer"
  - "what is a topical accumulator in the development-notes ledger"
  - "does docs/decisions/ already hold the development notes"
  - "which of partition, route or freeze applies to a rolling ledger"
date: 2026-08-19
status: accepted
tags: [live-document-containment, rolling-ledger, development-notes, residue, routing, seal-boundary, honest-limits]
evidence: "scripts/development_notes_residue_probe.py — its COMPOSITION, RESIDUE and CITATION legs over all 300 sections of DEVELOPMENT_NOTES.md, partition-floored against an independent heading count; docs/live-doc-registry.json (the development-notes record's five unmet containment requirements and its frozen ceiling basis); LIVE_DOCUMENT_SIZE_CONTAINMENT.md rule 5 and the rolling_ledger row of its lifecycle table; LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.9's acceptance in the first sealed part; COMMIT.md step 4."
reverify: "python3 scripts/development_notes_residue_probe.py; echo probe-exit=$?; python3 scripts/development_notes_residue_probe.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --self-test leg was unreachable until REVERIFY-EXECUTABILITY.6c4. THE STABLE CLAIM IS THE THREE-CLASS PARTITION AND ITS ORDERING -- dated_heading dominant, dated_in_title marginal, topical_accumulator the closed residue -- never the counts, which grow with every COMMIT.md step-4 entry. DATED OBSERVATIONS, not expectations: on 2026-08-19 when this record landed this read 300 sections in three classes, dated_heading 279 at 1,044,254 B and 74.8 percent, dated_in_title 11 at 13,941 B and 1.0 percent, topical_accumulator 10 at 338,211 B and 24.2 percent, with the residue against docs/decisions/ alone at 30.3, 14.8 and 31.4 percent and the citation leg at 200, 0 and 0. Re-run on 2026-08-28: every dated_heading figure had GROWN and every topical_accumulator figure was UNCHANGED, which is the partition own point rather than a coincidence. Run the producer for today values. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5b under 0114 and again by .6c4 per 0056; the record own prose is UNTOUCHED and the published figures are KEPT and re-labelled rather than deleted, because deleting them would destroy the comparison that makes the movement legible."
---

# 0090 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4a`: which of rule 5's choices, and for which part of the file

## Context

[`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.9`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md)
asks one question in a stated order: *"Measure the overlap with `docs/decisions/` first … Then
choose partitioning, routing new rationale to layer C, or freezing the existing record with a
write prohibition."* `DEVELOPMENT_NOTES.md` carries **five** unmet containment requirements —
`current_window`, `seal_boundary`, `immutable_segments`, `index`, `archive_transition` — and the
registry's own note says why the first two have no answer: *"a window's extent is a function of
the operation that empties it, and that operation does not exist."*

Measured first, as the acceptance requires. The subject is **1,396,818 B** over **459** commits
with **exactly one shrink in its entire history**.

## Decision

### (a) The three choices are applied per CLASS, not per file

The file's 300 sections fall into three classes derived from their own headings, and the split is
partition-floored — preamble plus the classes reproduce the file byte for byte, against a heading
count taken by a **second, independent** pattern:

| class | n | bytes | share | cites a record | cites a leaf | neither |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `dated_heading` | 279 | 1,044,254 | 74.8 % | **200** | 78 | 1 |
| `dated_in_title` | 11 | 13,941 | 1.0 % | 0 | 0 | 11 |
| `topical_accumulator` | 10 | 338,211 | **24.2 %** | **0** | 3 | 7 |

**A quarter of this ledger is not a ledger.** Ten sections grow *in place* rather than being
appended as entries, three of them — `Calibration notes` (152,788 B), `Design notes` (130,031 B),
`Testing strategy notes` (28,168 B) — carrying 88 % of that class. **An entry has a deterministic
boundary, its own date; an accumulator has none.** That is the whole reason `current_window` and
`seal_boundary` have no answer, and it is why a single ruling for "the file" would be answering a
question the file does not pose.

The citation leg is the half a residue is structurally blind to, and it separates the classes
again: **200 of 279** entries (71.7 %) name a decision record, while **0 of 10** accumulators do.
The class holding a quarter of the bytes is the one joined to nothing.

### (b) FREEZING is refused, and not for the first time

`COMMIT.md` step 4 **mandates** appending on five named triggers, and the file was appended to four
times in the session that measured it. The registry already records `frozen_legacy` as *"rejected
as FALSE TODAY"*. A write prohibition here is not a containment decision at all — it is a change to
`COMMIT.md`, which is a different question with a different owner.

### (c) ROUTING-AS-REMOVAL is refuted by measurement, and the method is the general part

Rule 5 permits removal only of content *proved duplicate* in a richer canonical source. Residue of
each class's distinct words against `docs/decisions/` **alone**:

| class | distinct words | residue vs `docs/decisions/` | vs every tracked file |
| --- | ---: | ---: | ---: |
| `dated_heading` | 7,713 | **30.3 %** (1,487 of it prose) | 4.7 % |
| `dated_in_title` | 708 | 14.8 % | 1.6 % |
| `topical_accumulator` | 4,166 | **31.4 %** | 5.2 % |

**Layer C does not already hold this content**, so the precondition fails and nothing may be
removed on that ground. Stated generally, because the shape recurs:

> **A proposed routing is refuted by a residue against the corpus it would route *to*.** Measure the
> destination before proposing it; a routing justified by *kind* ("these are both rationale") is an
> assumption, and rule 5 requires a proof.

*Routing **future** rationale is a different proposition* — it is about flow, not about the existing
1.4 MB — and it is **not** settled here.

### (d) PARTITIONING is what survives, and the boundary is already written

279 of 300 sections carry an ISO date in their heading, spanning `2026-06-14`…`2026-08-19`. A date
is deterministic, free, and already present: the seal boundary the registry recorded as
non-existent exists for the entry class and had simply never been read off the file. `-3.4b`
executes it.

### (e) The accumulator class is NOT ruled here, and saying so is the point

24.2 % of the file, bounded by nothing and joined to nothing, poses a different question — *is
`Calibration notes` one section or a hundred?* — whose answer is a content judgement this record has
no measurement for. Ruling it here on the momentum of (d) would be exactly the per-file reasoning
(a) refuses. Registered as `-3.4d`.

## Consequences

- **`-3.4b` executes (d) for the entry class only**, and its five requirements are discharged or
  re-owned per class rather than per file.
- **`-3.4c` is unaffected**: the `index` requirement is owed under every outcome, which the registry
  argued before this ruling existed.
- **The instrument is tracked**, not scratch: `scripts/development_notes_residue_probe.py`, the
  **third** consumer of the residue engine `changes_recoverability_probe.words` and
  `last_updated_field_recoverability_probe.anatomy` already provide — not a third copy of it.
- **Two honest limits, both stated rather than discovered.** A residue is blind to **order**, and
  `-2.27` measured 0.0 % over a table that still held unique content in its sequence; an ordered
  ledger's chronology is in no word. And it is blind to the **rejected alternative**, whose value is
  precisely that it was *not* taken and which therefore has no successor record to be recovered
  from — `Rejected alternatives` is 8,310 B of this file, in the class joined to nothing.
