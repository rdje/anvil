---
id: an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking
title: A **per-axis** monotonic-baseline clause fires on a genuine improvement, because a reduction that collapses a surface's **density** shrinks bytes and *grows* lines — and the right response is to move the document, never the clause
answers:
  - "why did --debt fail after I made the file smaller"
  - "my atomic content reduction raised the line count"
  - "can a debt baseline increase on one axis and fall on another"
  - "what does a per-axis monotonicity check miss"
  - "should I reflow a document to satisfy a size clause"
  - "why does splitting one huge line make a surface look worse"
  - "how do I land a size repair without raising a pinned baseline"
  - "is a line count a safe axis to pin a baseline on"
date: 2026-08-12
status: current
tags: [live-docs, size-containment, gate-quality, gotcha, honest-limits, density]
evidence: docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10c2` (the measured instance — 152,682 → 20,059 B while lines went 343 → 352) and `.10b` (the pin the clause compares against); scripts/live_doc_inventory.py `--debt` (the clause, applied per axis over `baseline`); LIVE_DOCUMENT_SIZE_CONTAINMENT.md "Derive pressure limits from the retained surface" (*"Its baseline cannot increase across revisions, but an atomic content reduction may lower it"* — written of the baseline as a whole, implemented per axis); docs/live-doc-registry.json `task-tree-index` `transaction_quantum.derivation`, which already declared this surface's line axis meaningless before the clause fired on it
reverify: "python3 scripts/live_doc_inventory.py --debt   # exit 0, docs/TASK_TREE.md drift 0. Then re-read the registry's transition_debt.baseline. THE STABLE CLAIM IS THE ASYMMETRY — the byte axis fell while the line axis was held at its old value by construction — never the pins themselves, which a later landed reduction moves again (0084). DATED OBSERVATION, not an expectation: 343 lines / 20,059 bytes on 2026-08-12, when this card landed, and 331 / 17,402 on 2026-08-28. The pre-repair pin was 343 / 152,682 — the byte axis fell 86.9 % while the line axis had to be held at its old value by construction, which is the whole content of this card. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5b under 0114, which rules that an annotation pins a command's SHAPE and that a measurement the repository moves is a DATED OBSERVATION and never an expect. Replaced outright on the 0030 precedent and non-silently per 0056: the record's own prose is UNTOUCHED, and the published figures are KEPT and re-labelled rather than deleted, because deleting them would destroy the comparison that makes the movement legible."
---

A debt baseline may never be raised — *"an atomic content reduction may lower it so the
ceiling can ratchet down"*, and nothing else may move it. The checker implements that per
axis, over `lines`, `bytes` and `max_line_bytes` independently, which is the conservative
reading and the right default.

Then `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c2` removed **132,623 bytes — 86.9 %** of a
surface, took its worst content line from **39,591 B to 384 B**, and `--debt` **failed**:

> `baseline.lines moved 343 → 352 … a debt baseline is monotonic NON-INCREASING`

Both facts are true at once, and the second is a *consequence* of the first. The file's
density collapsed from **445 B/line to 57**. One 39,591-byte table cell is one line; the
same information as ordinary prose is a hundred. **Deleting the pathology is what added the
lines.**

**The general shape.** Any axis pair related by a ratio has this property: a repair that
improves the ratio can move the numerator down and the denominator up. Pin both, check
each independently, and a real improvement reads as a regression on the axis the repair was
never about. It is not the reduction that is suspect — it is the assumption that every
declared axis moves the same direction under one operation.

**The response that is wrong, and it is the tempting one.** Reflow the document — widen the
lines, merge the paragraphs — until the count fits. That is fitting content to a number,
which is the move this doctrine refuses in the other direction (*"do not treat a current
legacy size as healthy merely because it was measured"*), and it makes the artifact worse
to read in exchange for a green instrument. Weakening the clause is worse still: a
monotonicity clause exists precisely to stop a baseline being nudged upward one
justification at a time, and *"my case is special"* is what every such nudge says.

**What was actually done.** The new content — a row-contract statement the repair genuinely
owed the reader — was folded into a note the document already carried, instead of standing
as its own 9-line block. The file landed at **343 lines exactly**: the pinned value,
unchanged. The clause was obeyed; the document absorbed the cost; nothing was reworded away.

**The durable rule.** *When a size clause fires on work that made a surface smaller, look
first for a place the new content can live inside structure that already exists.* Only if
none does is there a question worth escalating — and then it is a question about the
clause, raised as its own owned task, never a flag flipped in the commit that is
inconvenienced by it.

**A second-order note worth keeping:** this surface's registry record *already said* the
line axis was meaningless here — *"the row contract makes one whole task tree one line, so
this surface's line-delta distribution reports a median update of 1 line where the real
update is ~578 B"* — and its cap pair had been classified **`VESTIGIAL`** on that axis for
the same reason. A declaration that an axis is uninformative does not stop a check reading
it. If an axis is declared dead, either the declaration should reach the checker or the
axis should stop being pinned; carrying both is how a known-meaningless number ends up
blocking a correct change.

Related: [[a-capacity-ceiling-is-rarely-one-number]] is the same lesson about *reading* a
limit rather than writing one — two ceilings where the loud one is not the binding one.
[[an-anti-vacuity-floor-must-be-scoped-to-its-construct]] is the neighbouring failure and
carries the same closing rule: **do not edit the document to satisfy the tool** — which is
the exact opposite prescription, and the difference is the whole point. There the tool's
model was wrong; here the clause is right and the document had somewhere honest to go.
