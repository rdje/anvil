---
id: a-closed-phase-keeps-its-verdict-and-sheds-its-evidence
title: A closed phase keeps its VERDICT and sheds its EVIDENCE — what a `(done)` section of the canonical phase-status document may hold, proved duplicate before anything is removed
answers:
  - "what may a closed phase section of ROADMAP.md contain"
  - "how much of ROADMAP.md is duplicated elsewhere in the tree"
  - "why is ROADMAP.md over its inclusive aggregate ceiling"
  - "may a closed roadmap phase be archived or sharded"
  - "what is scripts/roadmap_section_residue_probe.py"
  - "why does a low word residue not license removing a document section"
  - "where does per-slice gate evidence belong if not in the roadmap"
  - "what does a section's own link tell you about where its content lives"
  - "how was ROADMAP.md found contradicting itself about Phase 4"
date: 2026-08-17
status: accepted
tags: [live-document-containment, roadmap, duplicate-proof, measurement, honest-limits, phase-status]
evidence: "scripts/roadmap_section_residue_probe.py (the tracked probe this ruling rests on: composition, residue over five widening corpora with an anatomy, and the stale-claim candidate leg; 8 rung-R1 --self-test rows); ROADMAP.md (the subject); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (*Choose the storage topology from the information role* rules 4 and 5, the `partitioned_canonical` and `archive_terminal` class rows, and the inclusive-ceiling clause); COMMIT.md step 6 and *Commit quality rules* (this file is the canonical phase status and a phase may not be promoted from narrative alone); docs/live-doc-registry.json (the `roadmap` record: aggregate ceiling 187,392 B, per-part target 2,048 B, both frozen); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md leaves -3.11 (the split), -3.11a (this ruling) and -3.11b (the execution); docs/decisions/0069-a-standard-and-a-view-under-one-cap.md and its amendment (a 0.0 % word residue over a table that still held its ORDER); docs/decisions/0076-a-bounded-shard-set-must-be-allowed-to-grow.md (sharding relocates growth, it does not stop it); docs/decisions/0053-changes-md-retirement.md (the owning task leaf is the only live-doc evidence surface)"
reverify: "python3 scripts/roadmap_section_residue_probe.py --self-test   # expect 8/8. The load-bearing rows: S0 (the LIVE subject clears every floor BEFORE any constructed row is read — TOOLBOX.md §7's saturated-instrument trap), S1 (the split is a PARTITION: sections + preamble reproduce the file byte for byte, so a dropped section cannot hide inside a percentage), S3 (a lossy split FLOORS rather than shrinking a denominator silently — proved by rebinding the splitter in process), E1 (putting the SUBJECT back into the widest corpus collapses every residue to zero, which is what proves the exclusion is live rather than assumed) and E2 (the `none` endpoint covers nothing). Then python3 scripts/roadmap_section_residue_probe.py and READ THE RESIDUE ROW RATHER THAN THE TOTAL: the claim is the SHAPE of the descent — near-total residue against the sections' own linked trees, an order-of-magnitude fall once EVERY task file is admitted, and a second fall once the BOOK is — because that shape is what makes the link target per-section rather than blanket. THE ABSOLUTE FIGURES DRIFT AND ARE NOT PINNED HERE: every commit that touches a task file or a book chapter moves the corpora, so re-derive rather than trusting 2,820 / 74.4 / 11.4 / 1.7 / 0.0. THE STALE-CLAIM LEG IS A CANDIDATE COUNT, NEVER A DEFECT COUNT, and it is expected to read ZERO once -3.11b lands — a zero there is a reading about that day and not a property of the file. This record is FALSIFIED the day a closed phase section is found to carry a fact no other tracked file holds, or the day the four KEPT items below are shown to be recoverable from somewhere else."
---

# 0082 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.11a`: what a closed phase section keeps

## Context

`ROADMAP.md` is **188,054 B against a frozen 187,392 B inclusive aggregate ceiling** — 662 B
over, live since `5dfb344` and observed by nothing until
[`-3.2`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md)'s compliance legs named it.
The doctrine's minimum-fail list names *actual usage above an inclusive ceiling* outright, the
debt exception *"can never excuse ceiling overflow"*, and `.17` forbids raising the ceiling. So
something must leave the file.

**What leaves is not obvious, and the file's own composition is why.** The overrun is not
spread across 18 sections: `Phase 4 — Hierarchy (done)` alone is **88,823 B — 47.2 %** of the
file and 1,413 lines, while eleven closed phases together are 118,421 B and the other seven
sections 67,878 B. A ruling that treats all eighteen alike answers a question the file does not
pose.

**And this document is not free to lose content.** `COMMIT.md` step 6 makes it the canonical
phase status, its *Commit quality rules* restrict the labels to four values, and they forbid
promoting a phase to `done` *"from narrative progress alone"* — the exit criteria must be
satisfied **and visible in repo-owned artifacts**. A size repair that removed the wrong prose
would break the one document that settles whether a phase is finished.

Rule 5 therefore governs, in its own order: content already present in a richer canonical
source is **proved duplicate, then removed with a link**. Two acts, and this repository has run
them as two leaves twice before (`-2.5c1`/`-2.5c2`, `-2.6a`/`-2.6b`). This record is the first.

## Decision

### (a) The measurement, and the shape of the descent is the finding rather than the total

`scripts/roadmap_section_residue_probe.py` is tracked, floored and re-runnable, so the claim
below is not prose. Over the **eleven** `closed_phase` sections, **2,820** distinct words survive
each widening corpus as follows (`2026-08-17`):

| Corpus | Surviving | Share |
| --- | ---: | ---: |
| nothing — the floored endpoint | 2,820 | 100.0 % |
| the task files those sections THEMSELVES LINK TO | 2,098 | 74.4 % |
| every file under `docs/tasks/` | 322 | 11.4 % |
| … plus `docs/decisions/` | 314 | 11.1 % |
| … plus `book/src/` | 48 | 1.7 % |
| every tracked file but `ROADMAP.md` | **0** | **0.0 %** |

**The second row is the one that changes the ruling.** A section's own pointer carries barely a
quarter of its words: the content is *not* where the section says it is. The decisive corpus is
the **book** (11.1 % → 1.7 %), which is where the algorithm, IR and motif prose actually lives.
So a blanket *"see the task tree"* pointer is falsified by measurement, and §(c) below follows.

The **anatomy** of what survives every corpus is empty, because the residue is. That is stated
as what it is — a lower bound on loss, not a licence — and §(d) is why.

### (b) A closed phase section KEEPS four things and sheds the rest

**Keeps — and each is authored state that no other file is the authority for:**

1. the **status label and its date**, because `COMMIT.md` step 6 makes this file their home;
2. a short **capability statement** in the present tense — what the phase delivered;
3. the **exit criteria and the closure verdict against them**, because promoting a phase from
   narrative alone is forbidden, so the criteria must be visible *here*;
4. the **links**: the phase's task trees, and the evidence bank or decision records its closure
   rests on.

**Sheds — rule 4's class, *exact chronology or evidence that is rarely read*:** per-slice
landed-work enumerations, and per-run gate-evidence blocks (`Phase 4` carries roughly forty
*"Focused … proof (new targeted evidence)"* blocks). Their canonical homes already exist and are
already gated: the owning task leaf's Verification Log, which
[`0053`](0053-changes-md-retirement.md) made the **only** live-doc evidence surface, and
`docs/evidence/`, whose citations `EVIDENCE-CITATIONS` holds.

**The test is a question, not a length:** *is this the phase's verdict, or the working that
produced it?* The verdict stays; the working is filed where working is filed.

### (c) The link is per-section and naming it is part of the removal

Rule 5 says *removed **with a link***, and §(a) measured that the right link differs per
section. `-3.11b` must therefore name, per section, where the shed content actually lives — the
book chapter, the task tree, the evidence bank — and may **not** emit one blanket pointer that
the residue table falsifies. A pointer that is wrong for most of its subject is worse than the
prose it replaced, because it reads as a proof of retrievability and is not one.

### (d) What the residue CANNOT see, named rather than left to be rediscovered

`-2.27` read **0.0 % residue** over `docs/TASK_TREE.md`'s index rows and the table still held
unique content — the **ORDER**, a property of the sequence and of no word
([`0069`](0069-a-standard-and-a-view-under-one-cap.md)'s amendment). The same trap applies here,
and the four KEPT items of §(b) are exactly its instances:

- a **status label** is a *claim*, not a vocabulary — every word of `done as of 2026-05-16`
  appears elsewhere, and the assertion does not;
- an **exit criterion**'s force is that it is stated *in the document that settles the phase*;
- a **closure argument** is a relation between statements, which no word-set can hold.

**So the 0.0 % licenses the removal of §(b)'s shed class and nothing else.** It is a lower bound
on what would be lost, and the ruling is what decides what may go.

### (e) The probe found the file contradicting itself, and that is a defect rather than a size problem

`ROADMAP.md` says `## Phase 4 — Hierarchy (done)` and `**Status:** done as of 2026-05-16`, and
then **666 lines later** says `**Phase 4 still remains in progress** because the phase is
broader than the current landed slice`. Both are in the document `COMMIT.md` makes the canonical
phase status, and both cannot be true. The tree agrees the phase is closed — `PHASE-4-HIERARCHY`
is at *None active* with `.4` closed `2026-08-15` — so the in-progress paragraph is prose the
closure superseded and nothing removed.

**It is one candidate over 1,967 scanned lines**, reported by a deliberately narrow lexical
predicate as a **candidate and never a defect count** ([`0054`](0054-ungated-practice-treatments-and-the-prose-gate-limit.md),
[`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md) measured what a lexical
predicate over prose is worth), and it is classified here rather than by the instrument.
`-3.11b` removes it as part of the shed, and **the removal would be required if the file were
1 KB**: it is the correction of a false claim, not a size saving.

**And it is the class a residue percentage is structurally blind to** — the contradiction is a
property of two statements' relation — which is §(d) arriving as an instance rather than as a
worry.

> **AMENDMENT, `2026-08-17`, additive — the distance above is wrong and the correction is
> measured** ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)'s form; the landed
> sentence is left standing and the new figure is written beside it with its derivation).
> **The two claims are 1,389 lines apart, not 666.** Re-derive with
> `git show 8f4a1b3~1:ROADMAP.md`: `## Phase 4 — Hierarchy (done)` is line **724**,
> `**Status:** \`done\` as of \`2026-05-16\`` is line **726**, and
> `**Phase 4 still remains in progress**` is line **2115** — a distance of **1,389** from the
> Status line and **1,391** from the heading. **666 passed through no tool.** It is the failure
> `CLAIM_VERIFICATION.md` §3 leg 1 names in its own words — *not "do I remember measuring
> this"* — and it presented itself as ordinary vocabulary rather than as a measurement, which
> is exactly why it was walked past. **Nothing else in §(e) moves:** the two statements existed,
> both were in this file, the tree agreed the phase was closed, and `-3.11b` removed the stale
> one. The correction makes the distance **larger**, so it does not soften the finding — and
> that it does not is not a reason the error was harmless. Audited and corrected at
> `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.35`.

### (f) Three alternatives, each tested and each rejected on a stated ground

| Alternative | Rejected because |
| --- | --- |
| **Archive the closed phases to `docs/archive/`** | `archive_terminal` is *"exact historical evidence **not needed in ordinary reading**"*, and a phase status is required reading — `COMMIT.md` step 6 makes it a pre-commit check. The doctrine also forbids an archive descriptor as an overflow destination for live content: it is *"a controlled terminal, not permission to route new live content into an opaque dump"*. |
| **Partition into `docs/roadmap/<phase>.md`** | The doctrine's own *"do not shard mechanically by arbitrary line count — classify the information first"*. The file's problem is not eighteen sections; it is that ONE section carries 47.2 % because it holds evidence. [`0076`](0076-a-bounded-shard-set-must-be-allowed-to-grow.md) measured that sharding **relocates** growth rather than stopping it, and this route would additionally mint a collection, a front door, a completeness contract and a registry record for content that fits in one file once §(b) is applied. |
| **Shave 662 B** | `.17`'s make-the-breach-disappear move, refused in `-3.11`'s own adopted acceptance: 662 B is the repair's **floor**, never its target, and a shave leaves thirteen sections over the per-part target. |

Raising the ceiling is not in the table because it is not an alternative: `.17` forbids it and
the doctrine's debt exception cannot reach it.

## Consequences

- `scripts/roadmap_section_residue_probe.py` is tracked, so the measurement that licenses
  `-3.11b` is re-runnable rather than a recollection — `UNGATED-PRACTICE-AUDIT.2` had to promote
  its own census one commit after landing it, and [`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md)
  ruled an ad-hoc measurement a leg-3 breach.
- `-3.11b` executes §(b) and §(c), removes the §(e) contradiction, and re-pins the debt baseline
  **downward** — the doctrine's ratchet: *"an atomic content reduction may lower it so the
  ceiling can ratchet down"*, and leaving it standing preserves headroom the migration paid for.
- **A prediction is recorded so it can be falsified, not so it can be quoted.** Applying §(b)
  should take the closed phases to roughly the shape the small ones already have (`Phase 0` at
  472 B, `Phase 1` at 1,825 B, `Phase 3` at 1,882 B), i.e. `ROADMAP.md` to the order of 100 KB.
  **If the measured result differs, the number is the truth and this prediction is the error** —
  the rule [`0080`](0080-a-monotone-front-door-sheds-its-lookup-set-first.md) states and `-2.6b2`
  honoured.
- **The `other` class is deliberately out of scope and does not become invisible.** Seven
  sections carry 67,878 B, of which two owner-directed lane registers are 52,689 B. They are not
  phases, `-3.11a`'s acceptance forbids ruling them as if they were, and after `-3.11b` they
  become the majority of the file. Registered as `-3.30` rather than left as a footnote.
- **No ceiling, target, milestone or baseline moves in this record**, and no byte of
  `ROADMAP.md` moves with it. A ruling that executed itself would leave nothing for a reader to
  check.

**Transferable rule: a closed record keeps the verdict and sheds the working — and a word
residue can tell you the working is duplicated, never that the verdict is.**
