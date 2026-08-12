---
id: an-anti-vacuity-floor-must-be-scoped-to-its-construct
title: An anti-vacuity floor scoped to the **section** rather than to the **construct** starts crying wolf the moment the protocol writes required prose into that section — and the obvious repair trades the cry-wolf for a **miss**
answers:
  - "my probe suddenly exits 1 on correct input"
  - "why does my table parser report prose as unparsed rows"
  - "how do I scope an anti-vacuity floor"
  - "my extractor treats a whole markdown section as one table"
  - "how do I narrow a floor without losing its coverage"
  - "a gate started failing after I added an explanatory note"
  - "why did adding a note under a heading break the parser"
  - "should I edit the document to satisfy the checker"
  - "where does a markdown table actually end for an extractor"
  - "how do I prove a parser repair changed no measurement"
date: 2026-08-12
status: current
tags: [gate-quality, vacuity, extractor, markdown, negative-control, gotcha, honest-limits]
evidence: docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10b` (the commit that wrote the note — a required step-5 product of the doctrine's atomic-partition protocol) and `.10c1` (the repair); scripts/task_tree_index_recoverability_probe.py `parse_rows` (the three regions — before / inside / after); scripts/control_task_tree_index_probe.py (14 constructed-fixture rows, each declaring the repaired AND the pinned-baseline behaviour; the pin is `.10c1a`'s repair — see the card body); LIVE_DOCUMENT_SIZE_CONTAINMENT.md "Atomic partition, rollover, and archive protocol" step 5 (*update the bounded current view*), which is what made the collision inevitable rather than unlucky
reverify: "python3 scripts/control_task_tree_index_probe.py   # 14 rows, 0 failed. Row B is the cry-wolf (baseline FIRES on prose above the table, repaired silent); row E is the miss the cheap repair would have left (baseline SILENTLY absorbs an orphan row as a real data row); rows M and N are the invariance legs — parse_rows' full per-row product is byte-identical across the repair at two revisions, so the floor moved and no measured figure did."
---

`scripts/task_tree_index_recoverability_probe.py` scored the `docs/TASK_TREE.md` index
table, and its floor said: *every line between the heading and the end of the section is
either a row or a reported defect.* That held for as long as the section held nothing but
the table.

Then `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` sealed 70 rows out of the index, and
**step 5 of the doctrine's own atomic-partition protocol requires updating the bounded
current view** — so the commit wrote an explanatory note and a ```` ```bash ```` derivation
fence into that section, immediately above the table. Correct prose, mandated by the
protocol. The probe's next run reported **15 lines that "did not parse as a row" and
exited 1**.

**The collision was structural, not unlucky.** A floor scoped to a *container* (a section,
a file, a directory) inherits every future addition to that container. The protocol that
governs the document and the parser that reads it disagreed about what the section was
*for*, and the parser had the narrower and unstated model.

**Why this is worse than an ordinary false positive.** A floor exists so a vacuous pass is
impossible. Once it fires on correct input, its output carries no information: *"the floor
fired"* no longer distinguishes a real malformed row from the note somebody legitimately
added last week. `TOOLBOX.md` §6 records what happens next — **a gate that cries wolf gets
argued with instead of obeyed** — and the cheapest way to stop the noise is to stop reading
the instrument.

**The obvious repair is the trap.** *"Skip any line that is not a row"* silences the
cry-wolf and, in the same stroke, silences the malformed row the floor was written for.
Measured here against the pre-repair parser on constructed fixtures: it also **silently
absorbed an orphan row after the table as a real data row**, and **dropped a legally
indented row** while flagging it. Trading a false positive for a false negative reads as
progress because the instrument goes quiet.

**The repair is to scope the floor to the CONSTRUCT and let the construct's own definition
draw the boundary** — which usually already exists in a spec, and here did:
[[gfm-table-ends-at-the-first-non-row-line]]. That yields three regions and three
different answers, not one relaxed rule:

| Region | A line that is not a row | A line that is row-shaped |
| --- | --- | --- |
| **before** the table | silent — prose, blanks and fences are not table content | starts the table |
| **inside** the table | ends the table | a row, or a reported defect (**unchanged**) |
| **after** the table ended | silent | **a new floor** — it reaches no rendered page |

So the scope narrows in one place and a floor is **added** in another. If a rescoping only
ever subtracts, it is probably the cheap repair wearing the right words.

**Prove the repair moved the floor and not a figure.** Run both parsers — the repaired one
and the pre-repair one — over the same real input and compare their *full per-row product*
by digest, not their printed summary. **Pin that baseline to a fixed revision, never
`HEAD`.** This control resolved it as `git show HEAD:` and was correct for exactly as long
as the repair sat unstaged: once it committed, `HEAD` *was* the repaired parser, every
*"baseline fires"* row observed silent, and the control reported **7 of 14 failures that
were all its own** — while the repaired column stayed right in all 14. A red control invites
re-litigating a sound repair, so this is the more dangerous direction to fail in, and it is
visible only if somebody re-runs the control one commit after landing it. Compare at a revision where both
are green **and** at the revision where only one is, so the pair separates "the numbers are
stable" from "the floor changed". Both legs are rows M and N of the control.

**And do not edit the document to satisfy the parser.** The note was a required product of
the protocol; the parser's model of the section was the thing that was wrong. Reshaping a
correct artifact so a tool stops complaining hides the defect in the tool and leaves the
next author to rediscover it.

Related: [[gfm-table-ends-at-the-first-non-row-line]] supplies the boundary this repair
uses. [[coverage-check-vacuity]] is the mirror failure — a predicate that passes with its
subject deleted — and this card is the other end of the same axis: a predicate that fails
with its subject intact. [[negative-control-carrier-is-the-mutation]] is why the control
here is a constructed fixture: there is no substitution to mis-apply, so
[[matched-mutation-is-not-the-intended-mutation]] cannot occur.
