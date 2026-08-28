---
id: a-part-is-bounded-at-the-depth-its-own-structure-already-has
title: A part is bounded at the depth its own structure already has — an "unpartitioned" accumulator may simply be partitioned below the level its selector reads
answers:
  - "is Calibration notes one part or many"
  - "how should the topical accumulators in DEVELOPMENT_NOTES.md be bounded"
  - "what does a part_selector's heading_level decide"
  - "may a part selector be re-depthed to lower a worst part"
  - "how do you tell a decomposition from a fit"
  - "why is the roadmap selector not re-depthed too"
  - "what separates a structured accumulator from a flat one"
date: 2026-08-19
status: accepted
tags: [live-document-containment, part-selector, rolling-ledger, development-notes, decomposition, honest-limits]
evidence: "scripts/development_notes_residue_probe.py (the three-class anatomy, partition-floored); a level-3 census of the ten topical_accumulator sections and of both `sections` part_selectors in docs/live-doc-registry.json; docs/live-doc-registry.json's development-notes record (part_selector heading_level 2, per_entry health_target 2,048 B, the frozen ceiling basis at 152,788 B); COMMIT.md step 4; decision 0090 §(a) and §(e)."
reverify: "python3 -c \"import re; t=open('DEVELOPMENT_NOTES.md').read(); s=[m.start() for m in re.finditer(r'^## ',t,re.M)]; b=s+[len(t)]; acc=[t[x:b[i+1]] for i,x in enumerate(s) if not re.match(r'^## \\\\d{4}-\\\\d{2}-\\\\d{2}',t[x:b[i+1]].split(chr(10))[0]) and '(20' not in t[x:b[i+1]].split(chr(10))[0]]; print(len(acc), sum(len(a.encode()) for a in acc), sum(len(re.findall(r'^### ',a,re.M)) for a in acc))\"   # THE STABLE CLAIM IS THAT THE ACCUMULATOR CLASS IS CLOSED — no new section joins it, so its figures move only when one is retired, and Calibration notes alone carries 96 of the subsections. DATED OBSERVATION, not an expectation: 10 sections, 338,211 B, 162 subsections on 2026-08-19 when this record landed, and IDENTICAL on 2026-08-28. THIS ANNOTATION WAS REPAIRED WHILE ITS NUMBERS WERE STILL CORRECT — 0114's class is a FORM, not a falsehood, and a figure that happens to be right today is still a prediction about tomorrow. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5b under 0114, which rules that an annotation pins a command's SHAPE and that a measurement the repository moves is a DATED OBSERVATION and never an expect. Replaced outright on the 0030 precedent and non-silently per 0056: the record's own prose is UNTOUCHED, and the published figures are KEPT and re-labelled rather than deleted, because deleting them would destroy the comparison that makes the movement legible."
---

# 0091 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4d`: is `Calibration notes` one part or a hundred

## Context

[`0090`](0090-rule-5s-three-choices-are-applied-per-class-not-per-file.md) §(e) left one class
of `DEVELOPMENT_NOTES.md` deliberately unruled: **10 `topical_accumulator` sections, 338,211 B,
24.2 % of the file**, bounded by nothing and — unlike the 279 dated entries, of which 200 cite a
decision record — joined to nothing. The question it posed was a content judgement no residue can
make: *is `Calibration notes` (152,788 B) one section or a hundred?*

It is **ninety-six**.

## Decision

### (a) The class is TWO sub-classes, and the seam is substructure — not size

`0090` §(a)'s per-class rule, applied one level down as that record's own reasoning requires:

| sub-class | n | bytes | share of class | `###` subsections |
| --- | ---: | ---: | ---: | ---: |
| **structured** | 6 | 327,680 | **96.9 %** | **162** |
| **flat** | 4 | 10,531 | 3.1 % | 0 |

**The split is not by size, and that matters because size was the obvious guess.**
`Implementation gotchas` is **1,435 B and structured** (4 subsections); `Core design decisions
(recap)` is **6,387 B and flat**. A ruling that had separated "the three big ones" from "the seven
small ones" — which is what the leaf's own acceptance warned against inheriting — would have put
both of those on the wrong side.

### (b) The structured accumulators are ALREADY decomposed, one heading level below the selector

`part_selector` declares `heading_level: 2`. `Calibration notes` carries **96** `###` subsections,
`Design notes` 32, `Testing strategy notes` 16, `Rejected alternatives` 10, `Workflow notes` 4,
`Implementation gotchas` 4. The parts exist; the selector does not look at them.

So `0090`'s outcome (a) — *decompose* — is reached **without decomposing anything**: the repair is
to the **selector**, and **not one byte of prose changes**. That is the honest form of the
acceptance's *"may not delete or summarize prose to buy bytes"*: nothing is written, nothing is
moved, and the structure that bounds the parts is the structure their author already gave them.

Measured at the result, reading level 3 **inside the accumulator sections only**: parts go
**300 → 462**, and the worst part falls **152,788 → 20,154 B** — a **7.6×** reduction after which
the worst part is a *dated entry*, not an accumulator at all.

### (c) The entry class is NOT re-depthed, and refusing that is what keeps (b) from being a fit

169 further `###` headings live **inside dated entries**. Descending into those too would take the
worst part to **10,985 B** — a better number, and forbidden. `COMMIT.md` step 4 and the registry's
own derivation fix the entry part unit as **one ledger entry**: *"an entry records ONE of them"*.
Re-depthing there would break a contract-derived unit to buy a figure, which is the fit
[`0036`](0036-readme-landing-page-restoration.md) §(c) and
[`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c) forbid. **The
depth is derived from each class's contract, never from the number it produces.**

### (d) The flat four need no operation, and saying so is the answer rather than the absence of one

6,387 / 2,851 / 920 / 373 B. Three of the four sit at or near the **2,048 B** per-entry health
target and none is within two orders of magnitude of the **159,744 B** ceiling. Inventing an
operation for 3.1 % of a class because the other 96.9 % needed one would be the per-file reasoning
`0090` §(a) refuses, arriving one level further down.

### (e) The test that this is a decomposition and not a fit: it does NOT clear the target

After the re-depth, **283 of 462 parts — 61.3 %** remain over the 2,048 B health target, and the
`archive_transition` requirement is untouched: the aggregate is still monotone, still 1,396,818 B,
still one shrink in 459 revisions. **The change makes the file honestly measurable; it does not
make it pass.** That is [`0086`](0086-a-health-target-is-the-rollover-trigger-and-a-derivation-that-omits-a-mandated-component-is-incomplete.md)
§(b)'s separating test on a new subject.

## Consequences

- **`-3.4b` executes (b)**: a selector that descends to level 3 within non-dated sections only.
  Which of the five requirements that discharges — and which survive — is its measurement, not a
  prediction here.
- **The frozen ceiling basis is untouched by this record.** Its worst part *ceases to be the worst
  part*, which licenses the ratchet to run **down** at `-3.4b`; it does not license re-deriving or
  unfreezing it, and this leaf did neither.
- **The general rule:** *before minting an operation to bound a part, measure whether the part is
  already partitioned below the depth the selector reads.* A collection can look unpartitioned and
  be nothing of the kind.
- **Honest limit, and it is a live population of one.** Of the two `sections` selectors in the
  registry, only `development-notes` has anything at level 3; `ROADMAP.md` has **0** subheadings
  under its 18 phases, so the predicate **does not fire** there. The rule discriminates rather than
  generalising — which is evidence for it, and a reason not to apply it to a third surface without
  measuring that surface first.
