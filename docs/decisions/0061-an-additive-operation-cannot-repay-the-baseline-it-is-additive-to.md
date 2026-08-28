---
id: an-additive-operation-cannot-repay-the-baseline-it-is-additive-to
title: A remediation that may not delete cannot repay a size baseline — it can only freeze it; measure the evidence FLOOR and the headroom in TRANSACTIONS before naming an owner
answers:
  - "will splitting a task tree in two make the file smaller"
  - "why does an additive split leave the per-part debt baseline unchanged"
  - "how do I bound a part I am not allowed to delete anything from"
  - "what is the floor under a per-part size target"
  - "can a per-part target be unreachable by construction"
  - "how do I order size remediation work across many parts"
  - "which part of a collection will breach its ceiling first"
  - "why is the biggest file not the most urgent one"
  - "what does headroom measured in transactions mean"
  - "a debt record names a remediation owner but no operation can repay it, now what"
  - "how much of docs/tasks/ is protected evidence"
  - "why is the widest line in docs/tasks/ not an Acceptance line"
  - "how do I amend a claim in the live-doc registry"
date: 2026-08-13
status: accepted
tags: [containment, registry, measurement, task-tree, honest-limits, doctrine-enforcement, gate-quality]
evidence: scripts/task_part_pressure_probe.py (the three legs — anatomy, evidence floor, headroom); scripts/control_task_part_pressure_probe.py (20 rows, 0 failed; the identity and sweep rows are the load-bearing ones); docs/live-doc-registry.json (`docs/tasks/` → `limits.per_part`, its frozen `ceiling_basis`, and the `2026-08-13` amendment to `multiplicand_derivation`); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md (`.16b3`'s Split field and Verification Log entry); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (rule 5 — prove the duplicate before a byte moves; the ratchet runs down only); COMMIT.md step 2 + DOCTRINE_ENFORCEMENT.md §6 (the evidence leg that may not be trimmed); docs/decisions/0053-changes-md-retirement.md (which made the task leaf the sole live-doc evidence surface); docs/decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md (why the member cannot depart); docs/decisions/0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md (the aggregate half, settled one leaf earlier); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (the dated-amendment shape used on the registry claim); docs/decisions/0038-changes-md-position-repair-by-pointer.md and docs/decisions/0031-ssd-volume-exclusivity.md (landed layer-B records are not retro-edited)
reverify: "python3 scripts/task_part_pressure_probe.py; echo probe-exit=$?; python3 scripts/control_task_part_pressure_probe.py; echo control-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the control was unreachable until REVERIFY-EXECUTABILITY.6c3. THE OBSERVER EFFECT IS STATED IN ADVANCE per 0055/0056 and TOOLBOX.md section 10 fixpoint note: this record own leaf extends docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md, one of the parts being measured, so the AGGREGATE and that part BYTES grow with every later commit and a re-run printing larger figures is growth, not drift. THE STABLE CLAIMS ARE THE ORDERING -- headroom ranks the active tree above three larger ones -- the fact that 14 parts are floored above target, and that the widest content line is a METADATA field and not an Acceptance one. DATED OBSERVATIONS per 0114, read when this record landed: 89 parts, 4,006,393 B, evidence floor 1,185,432 B at 29.6 percent, widest line 33,890 B at SEMANTIC-INTROSPECTION-EXPANSION:9. IN LEG 2 read rows M-T, not B-H: the floors only prove the probe CAN fail, while M-Q are partition identities three independent products must satisfy and R-T are parameter sweeps a leg returning a constant cannot pass. Its row total grows as rows are added. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c3 per 0056; this record prose is UNTOUCHED."
---

# 0061 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3: the operation named to repay this debt cannot repay it, measured

## Context

[`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md) settled the
**aggregate** half of `docs/tasks/`: the collection is `maintained_reference`, its file
count and aggregate are `inapplicable`, and the class's own containment — exact per-change
authority — took the job. It settled that half deliberately and said so: *"nothing about
this record's per-part pressure improved by reclassifying it, and nothing here claims it
did."*

The **per-part** half is `.16b3`, and both the registry's `transition_debt` block and
`.5b`'s pin name it as `remediation_owner` for a baseline of **571,398 B** on
`docs/tasks/STRUCTURED-EMISSION-EXPANSION.md`, 39 of 88 parts over a 22,528 B target. The
operation was named in advance, twice, and it is the owner's own suggestion of `2026-08-12`:
**split an oversized live tree into two trees**, additively — a new tree id takes the open
work forward while the existing file keeps every published id, because
`docs/TASK_TREE.md`'s *ID Rules* make ids permanent and forbid renumbering closed nodes.

Rule 5 of the containment doctrine puts the proof first: *measure before a byte moves, and
report an anatomy rather than a percentage.* The measurement was run. It does not support
the operation it was supposed to choose a boundary for.

## (a) The ruling: an additive operation is arithmetically incapable of repaying a size baseline

> **Where a collection's parts are append-only records, an operation constrained to be
> ADDITIVE cannot reduce any per-part size figure. It can only FREEZE one. A debt record
> that names such an operation as its remediation is naming a mechanism that bounds future
> growth, not one that repays the pinned baseline — and saying so is the honest reading,
> not a failure to execute.**

The arithmetic is one line and it is why this is a ruling rather than a report. The pinned
dimension is **worst-part bytes**. An additive split leaves the sealed file byte-identical —
that is what "keeps every published id" means — and adds a new member that starts below the
target. So after the operation:

| Figure | Before | After an additive split |
| --- | ---: | ---: |
| worst part, bytes | 571,398 | **571,398** |
| parts over target | 39 | **39** |
| parts | 89 | 90 |

Nothing the baseline measures moves. The three escapes were each checked and each is closed
by a rule this repository already holds:

1. **Shrink the file.** Forbidden. `docs/TASK_TREE.md` records task files as layer-B
   history that is *"not retro-edited"*; `MEMORY_ARCHITECTURE.md` §3 makes layer B
   *append within a unit*; [`0038`](0038-changes-md-position-repair-by-pointer.md) and
   [`0031`](0031-ssd-volume-exclusivity.md) forbid rewriting landed records. `.16`, `.16b`
   and `.16b3` each forbid it again in their own acceptance wording.
2. **Let the member depart.** Rejected at `.16b2` on the archive class's own precondition,
   measured rather than argued ([`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md),
   [`0060`](0060-an-aggregate-that-is-the-work-done-cannot-be-capped.md)).
3. **Raise the target.** The move `.17`'s acceptance forbids in its own words, that
   [`0036`](0036-readme-landing-page-restoration.md) §(c) and
   [`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c) both
   refused, and that `--debt` now holds against the previous registry revision.

## (b) The floor: for 14 of 89 parts the target is unreachable, and the reason is a contract this repository chose

Decision [`0053`](0053-changes-md-retirement.md) retired `CHANGES.md` and moved what it held
onto the owning task leaf. `COMMIT.md` step 2 and `DOCTRINE_ENFORCEMENT.md` §6 therefore
make **one** live-doc evidence surface: a leaf's own `Verification:` field and the tree's
`## Verification Log`, *"written in full rather than summarized"*. `COMMIT.md` says why in
the same breath — *a checks-passed with no named check is the self-tick §6.1 disqualifies.*

That is a floor under every per-part target, and it had never been measured. It is now:

| | bytes | share |
| --- | ---: | ---: |
| collection aggregate | 4,006,393 | 100 % |
| **protected evidence** (`Verification:` + `## Verification Log`) | **1,185,432** | **29.6 %** |
| parts whose evidence ALONE exceeds the 22,528 B whole-file target | **14 of 89** | — |

For those 14 parts every byte of slack is already spent before the file's first other
section. The worst part's evidence is **4.7×** the whole-file target; this adoption tree's
own is **9.6×**. **A target below a part's evidence floor is not debt — it is unreachable
by construction**, and the distinction is the one `TOOLBOX.md` §10 already draws for
`unmet`: *a surface with no reachable limit is unmeasured, never compliant, and never in
debt.* `.16b3`'s acceptance anticipated exactly this and said what to do — *"if the honest
answer is that a per-file limit cannot be met without weakening the evidence contract, say
so and route it, rather than quietly lowering what a leaf records."* This record is that
routing.

**The derivation is where the mismatch entered, and it is repairable.** `.4b2b` costed a
node at **10 lines / 650 B** from the *Node Rules'* record **shape** — six fields and a
separator — while `DOCTRINE_ENFORCEMENT.md` §6 requires that record's `Verification:` field
to carry named oracles and measured results. The measured cost on the worst part is
**2,936 B per node, 4.5×** the budget. The target was derived from the contract's *shape*
and not from the contract's *content*, which is a defect in the derivation rather than in
the parts. Repairing it is `.16b3c` and it is explicitly **not** a licence to fit the number
to today's sizes.

## (c) Headroom is measured in TRANSACTIONS, and it nominates a different part than size does

A frozen ceiling that may never be raised turns *"how big is this part"* into *"how many
more commits does it have"*. Dividing each part's headroom by **its own** measured p90
growth reorders the collection:

| Part | bytes | rank by size | quantum | headroom | **transactions** |
| --- | ---: | ---: | ---: | ---: | ---: |
| `STRUCTURED-EMISSION-EXPANSION` | 571,398 | 1 | 15,615 | 14,330 | **0.9** |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` | 472,603 | 2 | 23,136 | 113,125 | **4.9** |
| `SEMANTIC-INTROSPECTION-EXPANSION` | 414,325 | 3 | 17,061 | 171,403 | **10.0** |
| `UNGATED-PRACTICE-AUDIT` | 136,677 | 4 | 19,302 | 449,051 | **23.3** |

Two things follow that a size ranking cannot say.

**The largest part cannot absorb even one ordinary update below its ceiling** — 0.9
transactions — and it reached that state without anyone noticing, because no instrument
asked. Its frontier is *"None active"*, so it is not growing today; the figure is a
statement about the next slice that touches it, not about this week.

**The part that actually spends its headroom is the second one, and it is this adoption
tree itself.** It grew **272,260 → 472,603 B in 12 commits** (mean +16,695 B) and carries
**25 open nodes**. At its own measured rate it breaches a ceiling that may never be raised
in roughly **five to seven** more slices, while its remaining registered work is several
times that. **The tree that owns the containment doctrine is the part that breaches first,
and it does so while executing the leaf meant to contain the collection.** That is the
observer effect `0055`, `0056` and `TOOLBOX.md` §10 each record in another instrument,
arriving here as a scheduling fact rather than a measurement artefact.

## (d) The widest line in the collection is not where the record said it was

`--partitions` reports a maximum-content-line figure and the registry explains it: *"that is
why a 33,890-byte `Acceptance:` line is debt rather than an input."* Measured, the 33,890 B
line is `docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md:9` — a `- Last updated:` field in
`## Metadata`. **The largest `Acceptance:` line in the entire collection is 5,702 B, 5.9×
smaller.**

The claim was right and only its attribution was wrong, which is precisely why it matters:
the sentence places the collection's widest line in the **per-node** term that paragraph
derives, where it argues that node cost is what is under-budgeted. It belongs to the
**other** term — Metadata is one of the eight `contract_sections` budgeted at 26 lines — so
no multiplicand can absorb it, and the widest line in `docs/tasks/` is not a node cost at
all. **A max-line figure carried without its section cannot say which half of its own
formula it belongs to.** The probe now attributes every widest line to its section for that
reason, and the registry carries a **dated, additive amendment** rather than a quiet
correction, per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)'s ruling that
a landed claim is amended and never rewritten.

The same measurement names what that field is: an append-only *"Previously … Previously …"*
chain inside a metadata field whose contract asks for a **date**. With `## Changelog` it is
**16.3 %** of the aggregate, and it is `MEMORY_ARCHITECTURE.md` §12's *"re-narrating git
history into prose docs"* one layer below where `0042` and `.10c2` already found and
repaired it. Bounding it costs no evidence byte and is `.16b3b`.

## Honest limits

- **This record repays nothing.** It establishes that the named operation cannot, measures
  the floor beneath the target, and orders the remaining work. The baseline stands at
  571,398 B, unchanged and — per (a) — permanently.
- **"Unreachable" is a claim about the current target and the current evidence contract**,
  not a law. `.16b3c` may re-derive the target from the contract's content; that would move
  the 14, and it must be argued in its own record rather than fitted to what is measured.
- **The transaction figures are projections from p90 history**, not schedules. A part's
  quantum is its own past; a leaf that lands a migration spends more. p90 is used for the
  reason `live_doc_inventory.update_profile` gives — `max` is a migration tail — and the
  ordering, not the arithmetic, is the durable claim.
- **The probe is an instrument, not a doctrine**, and deliberately absent from
  `scripts/check_doctrines.sh`. Its exit code is instrument health: a part at 0.9
  transactions prints at exit 0. Whether anything should *watch* per-part headroom is
  `.6b`/`.7`'s question, and the doctrine's minimum fail list already names actual usage
  above an inclusive ceiling.
- **The evidence floor is measured on two named surfaces**, so a leaf that records its
  evidence somewhere else is undercounted. That is a report, not a gate, and the floor names
  both surfaces rather than summing them silently.

## Consequences

- `.16b3` **splits** into `.16b3a` (the rollover rule and its first execution),
  `.16b3b` (bound the growth no contract asks for) and `.16b3c` (re-derive the per-part
  target from the evidence contract, or record it unreachable with a named authority).
- `scripts/task_part_pressure_probe.py` and `scripts/control_task_part_pressure_probe.py`
  (20 rows) join `TOOLBOX.md` §10; the probe is the sibling of
  `task_collection_seal_probe.py` — that one costs a member *leaving*, this one costs a
  member *growing*.
- `docs/live-doc-registry.json` carries a dated amendment on `per_part.multiplicand_derivation`.
- The `transition_debt` record keeps its baseline and its remediation owner, and the owner
  now points at a leaf that can state what it will and will not repay.
