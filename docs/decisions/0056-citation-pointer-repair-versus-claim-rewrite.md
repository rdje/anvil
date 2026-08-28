---
id: citation-pointer-repair-versus-claim-rewrite
title: A landed record's retrieval POINTER may be repaired in place; its CLAIM may not — and the repaired pointer is earned by a locator that RESOLVES, never by the word "retired"
answers:
  - "may I edit a landed decision record's evidence field"
  - "can I fix a citation that points at a file that was deleted"
  - "does supersede-never-rewrite forbid repairing a broken pointer"
  - "a card cites a file that no longer exists, what do I do"
  - "should I write an archive descriptor for a retired script"
  - "how do I make a citation self-describing"
  - "what is the RETIRED class in measure_km_evidence.py"
  - "why does my citation still land in UNEXPLAINED"
  - "can I say retired in an evidence field and have a check believe me"
  - "a retirement broke citations in other files, who repairs them"
  - "is editing front matter the same as rewriting history"
date: 2026-08-08
status: accepted
tags: [knowledge-map, memory-architecture, retrieval, doctrine-enforcement, archive, measurement, honest-limits, process]
evidence: docs/tasks/UNGATED-PRACTICE-AUDIT.md (`.8`, the leaf that ruled and executed; `.5`'s census that found the class); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(b) (the twelve instances, and the resolution gate it declined); MEMORY_ARCHITECTURE.md §3 + §10 (*append once, dedupe, supersede — never silently rewrite*); docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md (non-license 1 — *landed decision records stay raw*); docs/decisions/0030-durable-closure-evidence-citations.md (the in-repo PRECEDENT: this record's own `evidence:` and `reverify:` were amended in place at its `2026-07-30` amendment, and the field says so — `git show 45cb334 -- docs/decisions/0030-durable-closure-evidence-citations.md`); docs/archive/changes-md.md (the retention contract the seven `CHANGES.md` citations now point at); docs/decisions/0053-changes-md-retirement.md (the retirement that broke them); scripts/measure_km_evidence.py (the census, and the `RETIRED` class this record defines); scripts/control_km_evidence.sh (rows F/G/H/I, which prove the class is earned rather than asserted); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (rung R1 — the constructed fixture, and *remove the need before watching harder*)
reverify: "python3 scripts/measure_km_evidence.py; echo census-exit=$?; bash scripts/control_km_evidence.sh; echo control-exit=$?; git --no-pager show 45cb334 -- docs/decisions/0030-durable-closure-evidence-citations.md; echo precedent-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c3. THE OBSERVER EFFECT IS STATED IN ADVANCE per 0055 own precedent: the repaired tree measured 743 paths, 23 unresolved, 7 ARCHIVED and 7 of 7 BEFORE this record existed, and this record is itself a fact card whose evidence: cites CHANGES.md while describing the repair -- so it adds 1 card, its own citations, and ONE MORE ARCHIVED instance, self-describing because the same field names docs/archive/changes-md.md. That is section (d) finding landing on section (d) own record, and the classification is CORRECT rather than merely tolerated. THE STABLE CLAIMS ARE RETIRED non-zero, UNEXPLAINED 0, and ARCHIVED self-describing N of N; a re-run printing a larger DENOMINATOR is growth, not drift. DATED READING per 0114, with this record landed: fact set 135, 754 literal paths, 24 unresolved. IN LEG 2 read rows G and H, not F: F alone is also satisfied by a classifier that returns RETIRED for every unresolved path, while G, a real-shaped locator that does not resolve, and H, the bare word with no locator, are what prove the class cannot be self-authorized. LEG 3 IS THE PRECEDENT THIS RECORD RESTS ON, re-derived rather than believed: a landed ADR evidence: gained two paths and its reverify: was REPLACED, with the replacement naming its own amendment inside the field. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0056 - UNGATED-PRACTICE-AUDIT.8: repairing a citation whose target was retired underneath it

## Context

[`0055`](0055-km-evidence-citations-measured-and-the-blind-universe.md) §(b) measured 23
unresolved `evidence:` citations across the Knowledge Map's fact set and found 18 of them
correct by design. Of the 5 that were not, plus the 7 the census classified `ARCHIVED`,
**twelve are one class**: a citation that was **correct when it was written** and whose
target was **retired underneath it** — 7 naming `CHANGES.md` and 5 naming a check that
[`0053`](0053-changes-md-retirement.md) deleted along with it. None was ever wrong. A
reader following any of them today reaches nothing **and is told nothing**, which is `.5`'s
founding failure mode exactly: *an index that points somewhere real and wrong is worse than
one that points nowhere.*

Repairing them means editing landed records — and **7 of the 10 affected cards are decision
records**, i.e. layer C. Two rules appear to forbid that outright, and both had to be
answered before a single character was edited:

- `MEMORY_ARCHITECTURE.md` §3/§10 — layer C is *"append once, dedupe, supersede (**never
  silently rewrite**)"*.
- [`0039`](0039-sweep-exemption-past-vs-present-and-recorded-recall.md) non-license 1 —
  *"It does not license editing any record that speaks about the past. `CHANGES.md`,
  `DEVELOPMENT_NOTES.md`, task-tree logs and **landed decision records stay raw**."*

## (a) The ruling: a pointer is not a claim

> **A landed record's *retrieval pointer* — the `evidence:` / `reverify:` front matter the
> Knowledge Map folds into it — may be repaired in place, provided the repair is
> ADDITIVE and NON-SILENT. Its *claims* — the Context/Decision/Consequences prose, its
> numbers, its dated measurements — may not; those follow `MEMORY_ARCHITECTURE.md` §10's
> supersede rule and the dated-amendment shape `UNGATED-PRACTICE-AUDIT.7` used on
> [`0054`](0054-ungated-practice-treatments-and-the-prose-gate-limit.md) §(d).**

Four grounds, in order of strength:

1. **The prohibited operation is not the one performed.** §10's subject is a *fact that
   changed*: *"when a fact changes, add a new record."* **No fact here changed.** What
   changed is the world underneath a pointer — the file the evidence lived in was retired.
   `0039`'s non-license governs what a record **says about the past**; appending *"retired
   at `0053`; retrievable via `docs/archive/changes-md.md`"* alters nothing a record says.
   `0038`'s citation is the sharpest test of that boundary and it survives it: it reads
   *"`CHANGES.md` (44,083 lines / 646 entry headings, measured at `c758c6c`)"* — a dated
   measurement about the past — and the repair leaves every one of those numbers intact.

2. **Leaving it broken is itself a rewrite, by omission.** The record continues to assert
   evidence a reader cannot reach and is not warned about. *Silence* is what §10 forbids;
   an un-repaired dangling pointer is the silent form of the very corruption the rule
   exists to prevent.

3. **The field is Knowledge-Map machinery, not the record's argument.**
   `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` §4 describes folding a decision record
   into the map by *"adding `answers:` front-matter **in place**"* — the retrieval layer is
   explicitly additive to a record that already existed, and §3 property 6 says a card is a
   **pointer, not a copy**. Repairing a pointer is maintenance of the index; it is not an
   edit to the indexed thing.

4. **The precedent exists in this repository and was re-derived rather than remembered.**
   At `45cb334` (`EVIDENCE-BANK-DURABILITY.3`, the `2026-07-30` amendment),
   [`0030`](0030-durable-closure-evidence-citations.md) — **landed, `status: current`** —
   gained two paths in its `evidence:` and had its `reverify:` **replaced outright**. The
   replacement names its own amendment *inside the field* (*"the 2026-07-30 amendment
   replaced this ADR's original /tmp-path grep"*). That is precisely the non-silence
   property, already practised, already reviewed, already landed.

**The non-silence is discharged mechanically, not by good intentions.** Every repair here
is an *append* inside the citation naming (i) the retirement's decision number and (ii)
the route to the content; nothing was deleted, reworded or renumbered. `git log -p` shows
each edit as pure addition.

## (b) Two shapes, because the two halves have different retention stories

| Class | Instances | Repair | Why this and not the other |
| --- | --- | --- | --- |
| `CHANGES.md` | 7 | *"retired at `0053`; retrievable via `docs/archive/changes-md.md`"* | A retention **contract** already exists, with an owner, a digest and `ARCHIVE-RETRIEVAL` re-proving it every commit. The citation points at the contract and **does not copy its 40-character locator** — a number beside the thing that owns it is one more copy of it ([`0033`](0033-shadow-enumeration-classification.md)) |
| a retired check | 5 | *"retired at `0053` with the live-doc it asserted; read it at `git show 614ad7e:<path>`"* | There is **no descriptor, and none was manufactured**. A descriptor is a retention contract for a surface somebody promised to keep; writing two for a pair of 60-line checks would be **inventing an archive to satisfy a footnote**, and each one would create a permanent `ARCHIVE-RETRIEVAL` obligation. What the reader needs is a **route**, not a contract, and the route already exists in git |

The five are **all one retirement** — `check_diagnosis_evidence.sh` ×4 and
`check_changes_entry_placement.sh` ×1, both deleted by `0053` — so this is one class with
one answer, not five judgement calls.

## (c) The repaired citation is EARNED by an oracle, not by the word "retired"

The census gained a fourth class, `RETIRED`, carved out of `UNEXPLAINED` only. It is
granted **only** when the `evidence:` field pairs that exact path with a git locator and
**`git cat-file -e <ref>:<path>` succeeds**. A citation that merely *asserts* its target
was retired stays `UNEXPLAINED`; a mistyped or copied-from-the-wrong-record locator stays
`UNEXPLAINED`.

Without that, the class would be **self-authorizing** — an author writing their own
exemption into the field under audit, which is the [`0047`](0047-negative-control-carrier-is-the-mutation.md)
candidate-C shape this repository refuses everywhere else, and the
`DOCTRINE_ENFORCEMENT.md` §9 vacuity failure in its purest form.

`scripts/control_km_evidence.sh` proves it with a **constructed fixture** (`0047` rung R1 —
built from nothing, so no `match` step can silently no-op), and **the load-bearing rows are
G and H, not F**: F alone is equally satisfied by a classifier that returns `RETIRED` for
every unresolved path.

| Row | Fixture | Verdict |
| --- | --- | --- |
| F | unresolved path + a locator that **resolves** | `RETIRED` |
| G | unresolved path + a real-shaped locator that **does not resolve** | stays `UNEXPLAINED` |
| H | unresolved path + the **word** *"retired"*, no locator | stays `UNEXPLAINED` |
| I | an archived `former_path` whose citation **names its descriptor** | `ARCHIVED`, and the self-describing sub-count moves `0 of 1` → `1 of 1` |

`ARCHIVED` gains a **reported sub-count**, not a second class: *how many of those citations
name the descriptor that retains them*. The class is correct by design either way — the
**reader** is what was failing — so the shortfall is reported rather than reclassified, and
`BANK`/`ARCHIVED`/`UNEXPLAINED` keep exactly the meanings `0055` published so that record's
numbers still reproduce.

**The before/after, both measured on the same instrument:**

| | paths cited | BANK | ARCHIVED | RETIRED | UNEXPLAINED | ARCHIVED self-describing |
| --- | --- | --- | --- | --- | --- | --- |
| before `.8` | 736 | 11 | 7 | 0 | **5** | **0 of 7** |
| after the twelve repairs | 743 | 11 | 7 | **5** | **0** | **7 of 7** |
| with this record landed | 754 | 11 | 8 | **5** | **0** | **8 of 8** |

The third row is **this record counting itself**, and it is printed rather than elided:
this file is a fact card, its `evidence:` cites `CHANGES.md` while describing the repair,
and it names `docs/archive/changes-md.md` in the same field — so it lands `ARCHIVED` and
**self-describing**, which is §(d) below arriving on §(d)'s own record with the mechanism
working. `0055` stated its own observer effect in advance for the same reason.

## (d) The repair inflated its own measurement first, and the new class is what caught it

The first cut annotated the five retired-check citations with *"retired **with
`CHANGES.md`** at `0053`"* — and `ARCHIVED` went **7 → 10**. Naming a retired file inside a
**citation list** creates a citation: the path extractor cannot tell a citation from a
mention, which is `0054` §(c)'s recorded limit arriving inside the instrument built to
measure this very class.

The fix was to **remove the cause, not the number**: the annotation now names the
*decision* (`0053`) rather than the *file*, which is at least as informative and adds no
token. Recorded because the tempting alternative — leaving three citations non-self-
describing and explaining the shortfall in prose — would have been optimising the
explanation instead of the artifact, and because the only reason it was noticed at all is
that the new class **prints its rows** rather than a bare count.

## Honest limits

- **`RETIRED` proves retrievability *from this clone*, exactly like `ARCHIVE-RETRIEVAL`
  (`0053`).** `git cat-file -e` reads the local object database. It cannot prove the remote
  still holds the object, and it cannot prevent a history rewrite — it can only fail loudly
  after one. `0031`'s *never rewrite history* is what makes the locators stable; the oracle
  is the detector, not the guarantee.
- **The census is still an instrument, not a doctrine, and this record does not change
  that.** `0055` §(b) declined a resolution gate on a measured **95 %** cry-wolf rate, and
  a `RETIRED`-aware gate would not lower it: the 11 `BANK` and 7 `ARCHIVED` citations are
  still unresolved by design.
- **`UNEXPLAINED = 0` is a fact about today, not an invariant.** The next retirement will
  break citations underneath it exactly as `0053` did, and **nothing observes that** —
  which is this tree's own subject. The instrument makes the class *findable in one
  command*; it does not prevent it.
- **A resolving locator does not prove the cited file supports the claim.** That predicate
  was built and refuted by its own control at `0055` §(c) and is not resurrected here.
  `RETIRED` answers *"can the reader get to it?"* and nothing more.
- **The sub-count matches a literal descriptor path.** A citation that describes its
  retention in words without naming the descriptor file scores as not-self-describing. The
  count is a **report**, so a false negative costs a reader nothing; it is stated so the
  number is not read as stronger than it is.

## What this decision does NOT license

1. **It does not license editing a landed record's claims, numbers, or dated
   measurements.** The permission is confined to the retrieval pointer. A claim that has
   gone wrong is superseded (`MEMORY_ARCHITECTURE.md` §10) or carries a dated amendment
   (`0054` §(d), amended at `.7`) — never quietly corrected.
2. **It does not license a DELETION inside a pointer.** Every repair is an append. Removing
   a citation because its target is gone destroys the record of what the evidence *was*,
   which is the failure [`0038`](0038-changes-md-position-repair-by-pointer.md) established
   for entry position: the artifact is itself a record.
3. **It does not license manufacturing an archive descriptor to give a citation a target.**
   §(b). A descriptor is a retention contract with a doctrine attached, not a footnote's
   convenience.
4. **It does not license a resolution gate.** `0055` §(b) declined one on measured
   evidence and `.8` did not reopen it. The census remains a `TOOLBOX.md` Part 1
   instrument.
5. **It does not license retro-editing `DEVELOPMENT_NOTES.md`, task-tree logs, or any
   append-only history.** `0031` and `0039` non-license 1 are untouched for everything
   except the front-matter pointer, which is the one surface neither of them is about.

## Consequences

- Twelve citations across ten cards are self-describing; `UNEXPLAINED` is **0** and the
  ARCHIVED self-description sub-count is **7 of 7**.
- `scripts/measure_km_evidence.py` gains the `RETIRED` class and the sub-count;
  `scripts/control_km_evidence.sh` grows from 5 rows to **9**.
- [`0055`](0055-km-evidence-citations-measured-and-the-blind-universe.md) carries a **dated
  amendment** rather than a rewrite: its `5 UNEXPLAINED` is now `5 RETIRED`, same
  instances, same count, different class — and a reader re-running its `reverify:` is told
  so at the point of collision instead of concluding the census broke.
- The next retirement has a **stated procedure**: repair the pointers it breaks, in the
  same slice, additively — and the one command that lists them is
  `python3 scripts/measure_km_evidence.py`.
