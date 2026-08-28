---
id: a-provenance-tag-is-a-self-tick
title: A provenance TAG is a self-tick — where a leg has a structural oracle, MEASURE it instead; and a gate that catches the rare form of a defect while staying blind to the common one is not worth minting
answers:
  - "did ANVIL adopt the claim-verification standard"
  - "what does checked mean in this repository"
  - "should I write a claim tag next to a published number"
  - "which of the three claim-verification legs does ANVIL already own"
  - "how many published claims in docs/tasks name a producer a reader can re-run"
  - "why is there no twelfth doctrine for claim verification"
  - "what is scripts/claim_leg_census.py"
  - "which portable architecture number is claim verification in ANVIL"
  - "is the claim-verification standard itself in this repository"
date: 2026-08-15
status: accepted
tags: [claim-verification, measurement, doctrine-policy, honest-limits, gate-quality, task-tree]
evidence: "scripts/claim_leg_census.py (the instrument, 18 rung-R1 --self-test rows); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (the owning tree, leaf .1a); docs/decisions/0052-live-document-size-containment-adoption.md (the FIFTH portable architecture — the ordinal this record corrects); docs/decisions/0033-shadow-enumeration-classification.md (the shadow test, and why an external standard is not one); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (the RETIRED class, which the census's first cut got wrong); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(c) (a prose predicate that passes the case it was built for measures nothing — why leg 3 is structural here); DOCTRINE_ENFORCEMENT.md §6.1 (a box is EARNED, not ticked) and §9 (the vacuity acceptance test); TOOLBOX.md §11"
reverify: "python3 scripts/claim_leg_census.py --self-test; echo selftest-exit=$?; python3 scripts/claim_leg_census.py; echo census-exit=$?; grep -rn 'portable architecture' docs/decisions/0052*.md DOCTRINE_ENFORCEMENT.md; echo ordinal-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. READ S0 FIRST IN LEG 1 -- the real repository clears every floor before any row runs (TOOLBOX.md section 7). Rows S3/S3b/S3c are the load-bearing trio: never-existing means breach, retired-but-recoverable does NOT, and the SAME field flips between them when only the history is swept -- a leg returning a constant passes none of the three. THE PERCENTAGES DRIFT BY CONSTRUCTION, every leaf that lands writing another Verification field, so do not pin them; the row total is a dated observation per 0114. READ THE STABLE CLAIMS: legs 1 and 2 are UPPER BOUNDS and say so in their own output, leg 3 is structural, and the none bucket is far larger than the untracked one, which is the whole basis for declining the twelfth doctrine. This record is FALSIFIED the day the none bucket falls below the untracked one -- a narrow gate would then catch the common form rather than the rare one, and the decline would have to be re-argued. LEG 3 cross-checks the ordinal. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0071 - `CLAIM-VERIFICATION-ADOPTION.1a`: a provenance tag is a self-tick

# Context

Owner directive `§17` (`2026-08-15`) asked this repository to adopt `CLAIM_VERIFICATION.md`
— a portable standard defining what *"checked"* means before a number is published. Its
three legs are **RE-DERIVE** (does it reproduce, by command, from the source?), **FALSIFY**
(what would make this false, and is there an oracle you did not build?) and **DURABILITY**
(can the reader re-run it, and does anything fail when it goes stale?).

The directive was **missed at ramp-up** and registered the same day. `CLAIM-VERIFICATION-ADOPTION.1`
then seeded the tree with this session's own three published findings scored against the
three legs, and found **two of them failing leg 3**: their producers were ad-hoc shell, so
they exist only in a transcript.

`.1a`'s question is the one that has to come first: **how much of this standard does ANVIL
already own?** The tree's own Non-Goals forbid minting a doctrine reflexively — several
legs are plausibly already here in another vocabulary — and forbid deciding that by
inspection. So the overlap is measured.

# The measurement

`scripts/claim_leg_census.py` reads this repository's **dominant publishing surface**: the
`Verification:` field of every node in `docs/tasks/`. **92 trees, 546 fields, 479
published** (67 still `pending`).

| leg | predicate | result | strength |
| --- | --- | ---: | --- |
| 1 RE-DERIVE | names a runnable producer or a canonical toolchain command | **375 / 479 — 78.3 %** | **lexical, UPPER BOUND** |
| 2 FALSIFY | names a control (`--self-test`, `negative_control.sh`, any tracked `control_*`) | **52 / 479 — 10.9 %** | **lexical, UPPER BOUND** |
| 3 DURABILITY | every producer-shaped path it names, resolved against `git ls-files` and against git history | four buckets below | **structural** |

Leg 3, the only one with an oracle this census did not build:

| bucket | count | share | meaning |
| --- | ---: | ---: | --- |
| `tracked` | 203 | 42.4 % | every producer it names resolves at `HEAD` |
| `retired` | 5 | 1.0 % | one was tracked once — `git show` recovers it ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)) |
| `untracked` | **4** | **0.8 %** | one has **never existed anywhere in history** — the breach proper |
| `none` | **267** | **55.7 %** | names **no producer at all** — no reader can re-run it |

The four never-existing citations, named rather than counted: `census2.py`
(`BOOK-PARAGRAPH-BLOBS.4`), `repro.sh` (`CI-PACKAGING-DISTRIBUTION.1`),
`book_link_controls.sh` (`NEGATIVE-CONTROL-HARNESS.2`) — which is sitting in the ignored
`.cache/` directory right now, §7 item 3's breach class reached from the other direction —
and `0031-vs-check_no_boot_volume_refs.sh` (`UNGATED-PRACTICE-AUDIT.2`).

# Decision

## (a) §7 item 1 — ADOPTED. §3 is this repository's definition of *"checked"*; §4 is its reporting format.

Written down **here**, in layer C, which satisfies all four durability properties
`MEMORY_ARCHITECTURE.md` §2 requires. In practice §4 is already the house style — every
`Verification:` field that ends *"WHAT IT DOES NOT CLAIM: …"* is §4's named gap under a
different heading — so this ratifies a practice rather than importing one.

## (b) §7 item 5 — the claim tag (§5A) is DECLINED, and the measurement is the reason.

The tag proposes an inline `[rederive: … | falsify: … | durable: …]` beside every published
number. Against the census it fails on all three legs at once:

- **Legs 1 and 2 already have a convention** — `CHECKS: <named commands>` at ≤ 78.3 %, a
  named control at ≤ 10.9 % — so a tag is a *second mechanism for a job that has one*,
  which is what `feedback_full_factorization` forbids.
- **Leg 3 has a structural oracle**, and a tag would replace it with a **self-declared
  field**. `DOCTRINE_ENFORCEMENT.md` §6.1 is exactly on point: *a checklist `[x]` an author
  writes is a claim, not proof.* An author who writes `durable: YES` asserts what
  `git ls-files` can simply be asked. **A measurement beats a declaration.**
- **And the tag does not reach the actual gap.** The gap is the **267 fields (55.7 %)**
  that name no producer. A tag lets those write `durable: NO` and change nothing — the
  standard's own §3 says *"replacing a wrong unwatched number with a right unwatched number
  is not a fix"*, and a tag that documents the absence is the same move one level up.

## (c) NO twelfth doctrine, and the reason is a blindness ratio rather than a preference.

The subject *"a producer cited by a task-leaf `Verification:` field resolves"* **is
genuinely unowned** — `EVIDENCE-CITATIONS` holds evidence *banks*, `ARCHIVE-RETRIEVAL`
holds `docs/archive/` descriptors, and `measure_km_evidence.py` holds knowledge-map cards
and is itself deliberately **not** a doctrine. So the first test passes. The second does not:

- A gate on the **narrow** predicate (*never cite a path that never existed*) fires on
  **4 of 479 — 0.8 %**, and is **blind to 267**. Both breaches the parent leaf seeded live
  in the `none` bucket, so the gate would not have caught the two defects that motivated
  the adoption. **A gate blind to the majority of its own defect class is manufacturing
  confidence, not earning it** (§9).
- A gate on the **wide** predicate (*every published claim must name a producer*) fires on
  **55.7 %** of fields that are correct by the convention in force when they were written —
  the cry-wolf failure this repository has now refused four times, most recently
  `-2.28`'s dropped fifth assertion and `-2.29`'s clause-versus-head boundary.
- And all four narrow members are **landed layer-B records** that
  [`0038`](0038-changes-md-position-repair-by-pointer.md) and
  [`0031`](0031-ssd-volume-exclusivity.md) forbid rewriting, so the gate would need a
  count + SHA-256 pin **on the day it landed** and would then only ever watch the future.

`claim_leg_census.py` is therefore an **instrument, not a gate** — the same disposition,
for the same measured reason, that `measure_km_evidence.py` carries. **The registry stays
at 11.**

## (d) The ordinal is CORRECTED, additively: claim verification is ANVIL's SIXTH portable architecture, not its fifth.

The standard's own §0 table calls itself *"the 5th portable architecture"* — counting from
**four**, which is `pgen`'s roster. ANVIL has **five**:
[`0052`](0052-live-document-size-containment-adoption.md) (`2026-08-08`) already declares
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` *"ANVIL's fifth portable architecture"*, in three
places. So the tree's title, its first Decision, and the commit subject at `e3fb5aa` all
carry an ordinal **taken from a different repository's surface** — which is
[`0033`](0033-shadow-enumeration-classification.md)'s shadow, and the *identical* defect
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.30` recorded **the same day**, when a `Phase`
family count was read off `ROADMAP.md` instead of the census being reported.

Those bytes are **not rewritten** (`0038`, `0031`; the [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)
treatment): the correction lives here and in the tree's Decisions, additively.

## (e) The adoption's own leg 3 is NAMED, not hidden — and `.1e` owns it.

`CLAIM_VERIFICATION.md` is **not a tracked file in this repository**. It lives in the
sibling `pgen` checkout at `docs/CLAIM_VERIFICATION.md`, which the owner's directive names
by absolute path. Every one of ANVIL's other five portable architectures is a tracked file
in this tree — `MEMORY_ARCHITECTURE.md`, `DOCTRINE_ENFORCEMENT.md`,
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`, `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md`,
`docs/TASK_TREE.md` — and `0052` established the pattern explicitly: *"owner-authored copy,
cited by owner + date."*

**The tree's Non-Goal *"point at it, never mirror it"* misapplied `0033`.** That test asks
whether a list is *derivable from an authoritative set in this repository*; an external
standard is derivable from nothing here, is not growth-coupled to any local set, and cannot
fall silently out of date against one. A copy of it is not a shadow — it is what the other
five already are.

So: **the standard should be vendored**, and until it is, this adoption rests on a document
a clone of ANVIL cannot read. That is a real leg-3 gap in the adoption itself, stated in
§4's own format rather than discovered by the next reader:

> *Adopted, re-derived and falsified; **not durable** — the standard's text is not in this
> repository. Owner: `CLAIM-VERIFICATION-ADOPTION.1e`.*

# Consequences

- `scripts/claim_leg_census.py` is tracked, floored on four conditions, and carries **18
  rung-R1 `--self-test` rows**. It is **not** in `scripts/check_doctrines.sh` and nothing
  re-runs it — stated here because that is precisely the leg-3 disclosure this record is
  about, and `TOOLBOX.md` §10 already records what happens to an unwatched mode.
- **Legs 1 and 2 are published as ceilings, permanently.** No lexical predicate separates
  *"named the command"* from *"ran the command"*, and the bias runs **toward** the
  flattering reading — so the numbers are ceilings in the instrument's own output, not
  only in this record.
- **A correction this leaf made to its own work, recorded because the order was wrong
  twice in one repository in one day.** The first cut of the leg-3 predicate had three
  buckets and reported **9 breaches**. Five of those are citations of checks this
  repository *deliberately retired* — `check_diagnosis_evidence.sh` with
  `CODE-CHANGE-EVIDENCE` at [`0053`](0053-changes-md-retirement.md),
  `markdown_table_continuity_census.py` into `check_markdown_tables.sh` — which `0056`
  already rules legitimate and which `git show` still recovers. Publishing 9 would have
  cried wolf on compliance. The `retired` bucket was added **before** the number was
  published, and rows `S3b`/`S3c` hold it in both directions.
- **A second correction, in the same slice, on the same failure mode.** The claim *"how
  much of the control surface does the driver reach?"* was first derived by **substring
  mention** and read **11 of 27**. A control's *name* appearing in a check it was written
  for is not the check *running* it. Re-derived with an invocation predicate: **3 of 27**,
  and all three run in their *check* mode — `grep -- '--self-test'` over the driver and all
  11 registered checks returns **nothing**, so **0 of 27 control modes execute at E3 or
  E4**. Both errors are the same shape as the ordinal in §(d): *a number taken from a
  surface other than the one being reported.*
- The rule that outlives this record: **before adding a field that asks an author to
  declare a property, ask whether the property has an oracle — a tag that could be
  measured instead is a self-tick with extra syntax; and before minting a gate, compute
  what fraction of its own defect class it cannot see.**
