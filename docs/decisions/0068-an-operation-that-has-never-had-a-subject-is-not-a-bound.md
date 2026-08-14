---
id: an-operation-that-has-never-had-a-subject-is-not-a-bound
title: An operation named as a collection's member bound is a bound only if it has a subject that can move — so test the named candidate before ranking the alternatives, and split on the divergence the test finds rather than on the size of the leaf
answers:
  - "why can docs/decisions, docs/knowledge and docs/evidence not have a file-count limit"
  - "how do I tell whether an archive transition would actually bound a collection"
  - "when is an unmet limit's named operation not worth building"
  - "what is the difference between an empty retirement class and an unrepresentable one"
  - "how do I decide whether to split a task leaf into per-subject children"
  - "why does archiving a superseded decision record not reduce anything"
  - "what blocks archiving an evidence digest"
date: 2026-08-14
status: accepted
tags: [containment, registry, measurement, archive, lifecycle, task-tree, honest-limits]
evidence: docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.19` (the acceptance this settles, in the sealed predecessor); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md `-2.4` (the adopted leaf that executed it) and `-2.4a`/`-2.4b`/`-2.4c` (the split); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md §(a) and §(c) (the precondition test and the checker-mode-migration trap); docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md §(a) (bound the candidate before ranking the alternatives); scripts/collection_bound_operation_probe.py (the three legs and its control — 13 rows as written, 15 since the 2026-08-14 amendment); scripts/check_evidence_citations.sh `GRANDFATHERED_COUNT` (the pinned bucket that blocks the third collection's removal); docs/live-doc-registry.json → the `limits.file_count.status` records the probe selects on (three `unmet` as written; four `unmet`-or-`inapplicable` since the amendment)
reverify: "python3 scripts/collection_bound_operation_probe.py   # READ THE 2026-08-14 AMENDMENT BELOW FIRST: `-2.4a` widened the universe from 3 to 4, so expect FOUR collections selected FROM THE REGISTRY — docs/tasks/ joins on the same predicate once its ruling is represented as `inapplicable`. Expect SUBJECT 72 of 91 / 0 of 68 / 0 of 92 / UNREPRESENTABLE, REMOVAL 0 for ALL FOUR over all history, PRECONDITION ~1078 refs from ~304 files, ~418 from ~135, ~495 from ~183 and 15 from 11. THE CITATION COUNTS DRIFT UPWARD BY CONSTRUCTION AND THE APPROXIMATION IS DELIBERATE (the observer effect 0055/0056 and TOOLBOX.md section 10 require stating in advance): every commit that discusses a member cites it, and this record's own amendment moved two of them by one the day it landed. READ THE STABLE CLAIMS, which are the ones this record rests on and which no ordinary commit can move: REMOVAL is 0 everywhere, docs/tasks/'s subject is NON-empty while docs/decisions/'s is 0, docs/evidence/'s is UNREPRESENTABLE, and every collection is cited from Tier-1 mandatory reads and registered doctrine checks. The reading this record was written from was 3 collections, SUBJECT 0 of 67 / 0 of 92 / UNREPRESENTABLE, PRECONDITION 414 from 135 and 493 from 181; those figures are HISTORY. This record is FALSIFIED the day any REMOVAL leg reads nonzero — that is the event that would make the named operation real. Then: python3 scripts/collection_bound_operation_probe.py --self-test   # expect 15/15 since the amendment (13/13 as first written), and read S7 FIRST: it holds two collections with OPPOSITE subject verdicts in one run — docs/tasks/ 72 retired, docs/decisions/ 0 — which a leg returning a constant passes neither half of, and which the synthetic S1/S2 sweep can only approximate. Then S1 and S2 together rather than either alone: S1 sweeps the live value and every card carrying a state must flip, S2 leaves it and none may. S8 holds the widened universe open, so executing a ruling can never again shrink this record's own falsifier."
---

# 0068 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4`: an operation that has never had a subject is not a bound

## Context

`docs/live-doc-registry.json` records `file_count` and `aggregate` **`unmet`** for three
`partitioned_canonical` collections — `docs/decisions/`, `docs/knowledge/` and
`docs/evidence/` — each naming *"an archive transition for retired members"* as the
operation that would bound it, each with `operation_exists: false`, and all three owned by
one leaf. `.4b2b` wrote them that way deliberately: a member budget is a function of the
operation that **removes** members, and minting a number against a mechanism nobody built
is the promise `.4b2`'s split had already found `docs/tasks/` carrying.

`.19` was registered to settle them, and it offered three dispositions — **(a)** build the
archive transition, **(b)** reclassify to `maintained_reference`, whose containment is
exact per-change authority instead of a fixed aggregate, or **(c)** a declared standing
exemption — while forbidding a default to (c) *"because (a) is work"*.

It also said something the executing leaf took literally: *"the three are not one question
wearing one id — split it if they diverge."* That makes the divergence a thing to
**measure**, not a thing to assert, and it is why this record settles one half for all
three and hands the other half to three children.

## Decision

### (a) The named operation is rejected for all three, and the test is cheaper than the choice

[`0066`](0066-a-target-no-admissible-derivation-can-reach.md) §(a) established the move in
a neighbouring shape: rather than choose between two offered outcomes, compute the
**bound** of what the first one can produce, and the choice collapses into a result. The
same step applies to an *operation* — ask what its subject class is before asking whether
to build it. `scripts/collection_bound_operation_probe.py` selects the collections **from
the registry** (`file_count.status == "unmet"`) and reports three legs, never summed:

| Leg | `docs/decisions/` | `docs/knowledge/` | `docs/evidence/` |
| --- | --- | --- | --- |
| **SUBJECT** — members in the retirement state the named operation acts on | **0** of 67 | **0** of 92 | **UNREPRESENTABLE** |
| **REMOVAL** — members ever deleted or renamed out, over **all** history | **0** | **0** | **0** |
| **PRECONDITION** — inbound references from tracked files outside the collection | **414**, in 135 files | **493**, in 181 files | 15, in 11 files |
| — of those, **Tier-1 mandatory reads** / **registered doctrine checks** | 6 / 5 | 7 / 8 | 0 / 0 |

Three independent readings, and each alone is close to sufficient.

The **SUBJECT** leg says the operation has nothing to act on. `docs/knowledge/` is the
sharpest case: `knowledge-map/templates/FACT_TEMPLATE.md` has offered
`status: current | superseded | deprecated` since the map was adopted, and `git log --all -S`
finds that field has **never once** carried anything but `current` in the entire history of
the repository. The mechanism is not merely unbuilt; the state it would consume has never
been entered.

The **REMOVAL** leg is the same claim without any per-collection vocabulary, which is what
makes it the one that generalises: it measures the operation's *effect* rather than its
marker. Nothing has ever left any of the three. The monotonicity `.4b2b` argued from the
standards' text is therefore **measured**, not inferred.

The **PRECONDITION** leg is [`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md)
§(a)'s ground reproduced on two more collections. `archive_terminal` is for *"exact
historical evidence **not needed in ordinary reading**"*; a collection cited from 135 and
181 tracked files — including `README.md`, `COMMIT.md`, `DOCTRINE_ENFORCEMENT.md`,
`TOOLBOX.md`, `MEMORY_ARCHITECTURE.md`, `MEMORY.md` and `docs/TASK_TREE.md`, and read on
every commit by five and eight **registered doctrine checks** — is the opposite of rarely
read.

The **one instance the repository actually has** settles it beyond the aggregate. `0046` was
narrowly superseded by [`0048`](0048-book-links-to-the-file-it-stopped-duplicating.md), and
the superseded record is cited from ten tracked files, among them
`DOCTRINE_ENFORCEMENT.md`'s `BOOK-LINK-TARGETS` row and
`scripts/check_book_link_targets.sh` itself. **Supersession here makes a record more
load-bearing, not less** — it becomes the reason the successor is narrow.

**The citation leg is an under-count, stated so it cannot be mistaken for rhetoric.** A
member is located by its filename stem, which catches every link and path mention but
misses a bare backticked `` `0046` `` with no link beside it. The bias runs *against* the
conclusion it supports, so it cannot have manufactured it.

### (b) `unrepresentable` is not a measured zero, and `docs/evidence/` is blocked by a live gate

A digest carries the eight fields `EVIDENCE-CITATIONS` leg 2 enforces — `bank`, `claim`,
`owning_leaf`, `commit`, `date`, `command`, `report_sha256`, `coverage_gaps` — and **none of
them is a status**. So *"a digest whose claim has been superseded by a later banked run"*
cannot be written down at all. That is a different verdict from `0`, and the probe reports
it as one: [`0067`](0067-a-change-scoped-gate-must-name-its-comparison-basis.md)'s successor
leaf existed precisely because a byte-neutral edit and a contract-prescribed edit had been
given one label, and collapsing these two would repeat that one leaf later.

There is also a **second, independent** blocker here that the other two do not have.
`EVIDENCE-CITATIONS` fails **closed** on an unclassified `anvil-<name>` token, and its three
buckets are digest-backed, `INVENTORY.md` §1 (grandfathered) and §2 (not evidence).
Archiving a digest moves its bank out of bucket 1 and into nothing: §2 is for material that
is *not* evidence, and §1 is **pinned in the check script itself** by
`GRANDFATHERED_COUNT=72` plus a membership SHA-256 and therefore cannot grow. So the
archive transition for this collection is not work-not-yet-done — **it is forbidden by a
registered doctrine**, and building it would mean widening a frozen historical set.

### (c) A standing exemption stays dominated, on `0060`'s precedent

`.19` forbade defaulting to (c) *because (a) is work*. The measurement removes that framing
entirely — (a) is not work, it is a candidate that fails — so the prohibition has to be
re-earned on its own terms, and it is: an exemption bounds nothing, where the
`maintained_reference` contract binds per-part limits, a complete mandatory index, bounded
navigation depth and exact per-change authority. Choosing the weaker instrument where the
stronger one applies is what `0060` §(a) already refused, and nothing here weakens it.

**This record does not conclude (b) for any of the three.** It concludes that **(a) is
unavailable** and that **(c) is dominated wherever (b) fits** — and whether (b) fits is
exactly what diverges.

### (d) The divergence is in the replacement's landing condition, and it is three-way

Measured with the checker's own `navigation_state()`, against the class targets of ≤ 1 hop
from `README.md` and ≤ 2 steps below the front door:

- **`docs/decisions/` measures clean today** — 1 hop, `index_depth` 1, `index_entries` 67
  from `docs/decisions/INDEX.md`, both targets met with slack. It needs no new machinery,
  and it carries a ground `0060` did not have available: `MEMORY_ARCHITECTURE.md` §3 defines
  layer C as **append once, supersede-never-rewrite**, so a removal operation would
  contradict the standard the collection implements. ⇒ `-2.4a`.
- **`docs/knowledge/` cannot take the class yet.** Its declared index is `KNOWLEDGE_MAP.md`
  — **1,065,652 B over 2,914 lines**, with `root_view` and `shards` both recorded `unmet`
  and owned by a different frontier leaf. The class requires a **bounded** complete
  mandatory index; asserting the classification first would be the self-tick
  `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies. ⇒ `-2.4b`, **blocked**, not merely later.
- **`docs/evidence/` has no enumeration to bound.** Its front door's completeness contract
  is a **query contract** — the doctrine's own third proof, adopted at `.16b1` *on a
  measurement*, because a row-per-bank index would be a second copy of a set the filesystem
  enumerates. So `index_shape()` floors on it **correctly**: the extractor is not broken,
  the document has no list. The class's navigation leg asks for a number this front-door
  kind deliberately does not produce. ⇒ `-2.4c`.

> **A split is earned by a measured divergence, not by the size of the leaf.** `.19` made
> the divergence the split condition; the honest order is therefore to measure first and
> let the id follow, rather than to divide the work and discover afterwards that two
> children were the same question.

### (e) The trap the children inherit, restated because it is the one nothing else will ask

[`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) §(c) applies unchanged
to all three: *"reclassifying a surface is a checker-mode migration — ask which assertions
ran on it yesterday and will not run tomorrow, nothing else will ask."* For these
collections the enumeration is known in advance and is written into each child's
acceptance: `--partitions` selects on the **part selector** rather than on the class since
`.16b2`, so the per-part arithmetic, member accounting and front-door completeness survive
**if the selector stays**; `debt_dimension()` reads the **block** rather than the kind, so
the `.5b` per-part baselines must still resolve to `per_part` after any move; and
`--authority` adds four navigation legs that have never run on these records. Each is proved
by running the mode, never by reading the code.

## Consequences

- The three `file_count` / `aggregate` records keep their `unmet` status **for now**, but
  the named `bounding_operation` is no longer a promise anyone should wait on. Each child
  leaf replaces it or says why it cannot.
- `scripts/collection_bound_operation_probe.py` joins the toolbox as the re-runnable form of
  this record's central claim. Its `RETIREMENT` table is **authoritative, not a shadow**
  (`0033` test 1): nothing else in the repository enumerates how a member of collection X is
  marked retired, and it cannot silently miss a collection because the **selection** comes
  from the registry — a selected collection with no entry is a hard floor.
- **This record is falsified the day any REMOVAL leg reads nonzero.** That is stated as the
  falsifier rather than left implicit: it is exactly the event that would make the named
  operation real, and the `reverify:` line above is what re-runs it.
- A residue was **registered rather than swept**: **7 of 67** rows in
  `docs/decisions/INDEX.md` carry no Date, Status or Tags cell at all, found by the SUBJECT
  leg reporting them `no state recorded` instead of padding them to the live value. Three
  mechanisms pass over those rows and each is correct to — `TABLE-RENDER-FIDELITY` is
  deliberately silent on **short** rows, `MEMORY-ARCH` asserts the record is *indexed*, and
  `--partitions` asserts the front door *names* every member. ⇒ `-2.25`.
- **Honest limit.** The SUBJECT leg reads a state's declared carrier, so it can only report
  what a collection has agreed to record. A record retired in an author's head, or in prose
  inside the record, is invisible to it — which is not a gap this probe can close, and is
  part of why the REMOVAL leg exists beside it.

---

## Amendment, `2026-08-14` (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.4a`)

**Additive. Not one byte above is rewritten** (`0038`, `0031`; the `0064` §(f) treatment
`-2.24` used on `0067`). What changed is the instrument's **universe**, and the reason is a
defect in this record's own falsifier that executing it exposed.

### The falsifier would have stopped watching the collection it was most about

§Consequences says *"this record is falsified the day any REMOVAL leg reads nonzero."* The
probe selected on `file_count.status == "unmet"` — the state a collection is in **before**
anyone rules on it. `-2.4a` executed the ruling for `docs/decisions/`, which flips that
field to `inapplicable`, and the collection would have **dropped out of the universe in the
very commit that acted on the measurement**. The reverify would then report a smaller set
than this record published, and the named falsifier would go unwatched for the collection
the record was mostly about.

That is [`0051`](0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
stale-on-arrival failure reached through a **selector** rather than through a field, and it
is the same family as `-2.24`'s: a number that cannot be wrong because nothing is left to
measure it against.

**Repaired in the instrument, not in the prose.** `UNBOUNDED_MEMBER_COUNT` is now
`("unmet", "inapplicable")` — both mean *no operation bounds this member count*, one before
the ruling and one after. `derived` stays excluded: a member count with a real number behind
it was never this probe's subject.

### The widening pulled in `docs/tasks/`, and that is the strongest thing here

`docs/tasks/` has carried `file_count: inapplicable` since `.16b2`, so the widened selector
reaches it — and its `RETIREMENT` carrier is its members' own `- Status:` field, with
`TERMINAL_STATUSES` imported from `task_collection_seal_probe` rather than re-typed. It
measures:

| Leg | `docs/tasks/` |
| --- | --- |
| **SUBJECT** | **72 retired of 91** — a genuinely **non-empty** retirement class |
| **REMOVAL** | **0**, over all history |
| **PRECONDITION** | **1,078** references from **304** tracked files (5 Tier-1 reads, 9 registered checks) |

Two things follow, and the second is why the row was added rather than merely allowed.

1. [`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) §(a)'s ruling —
   made by hand, from a different instrument — is now **mechanically re-derivable**, and it
   reproduces: a non-empty subject, still rejected, on the PRECONDITION leg alone.
2. **The SUBJECT leg is proved not to be a constant.** A probe whose headline is a string of
   zeros invites exactly the doubt `DOCTRINE_ENFORCEMENT.md` §9 formalizes — is it measuring,
   or is it inert? Control row **S7** now holds two collections with **opposite** verdicts in
   one run, which a leg returning a constant passes neither half of. The sweep in `S1`/`S2`
   was the synthetic version of that question; this is the live one.

### Consequence for the three children

None of `-2.4a`/`-2.4b`/`-2.4c` changes. `docs/decisions/` stays measured after its
disposal, which is the point; `-2.4b` and `-2.4c` are untouched, and their legs read
identically to the figures above — this leaf changed a **disposal**, and it was required to
change no **measurement**.
