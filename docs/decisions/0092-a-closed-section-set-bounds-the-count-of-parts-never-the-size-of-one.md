---
id: a-closed-section-set-bounds-the-count-of-parts-never-the-size-of-one
title: A closed section set bounds the COUNT of parts, never the size of one — `MEMORY.md`'s surviving section was 64.8 % of layer A, and the derivation that budgets it named the preamble as an input no assertion ever held
answers:
  - "why is MEMORY.md still mostly not layer A after 0070"
  - "what may MEMORY.md's How to resume section contain"
  - "is a closed section set enough to bound a bounded_snapshot"
  - "how big may the resume pointer's static preamble be"
  - "how do you bound a document's preamble without a new constant"
  - "may I list the decision records a session might need in MEMORY.md"
  - "what is the difference between a pointer and an enumeration of destinations"
  - "is a declared derivation input a bound"
  - "how do I prove a routing table is a duplicate before removing it"
  - "why did MEMORY.md's preamble grow in the commit that closed its section set"
date: 2026-08-19
status: accepted
tags: [live-document-containment, bounded-snapshot, memory-architecture, layer-a, owner-directive, shadow-enumeration, honest-limits]
evidence: "Owner directive 2026-08-19, recorded at docs/decisions/0041 §(h). A partition-floored composition of MEMORY.md before and after (161 + 1,773 + 1,050 = 2,984 B; 153 + 565 + 1,053 = 1,771 B). `git rev-list` over the file's last 400 revisions for the preamble's 764 → 1,934 B step at 921dc99 and its byte-constancy across all 82 post-0070 revisions. docs/live-doc-registry.json surface `resume-pointer` (health_target derivation naming `static preamble (2,030 B measured)`). scripts/check_memory_architecture.sh assertion 8 and scripts/control_memory_sections.sh rows S10–S13. MEMORY_ARCHITECTURE.md §6's resume-pointer template. Decisions 0033, 0070, 0087."
reverify: "bash scripts/check_memory_architecture.sh; b=$(bash scripts/check_memory_architecture.sh 2>/dev/null | sed -n 's/.*static preamble is \([0-9]*\) B.*/\1/p'); echo derived-preamble-bytes=$b; MEMORY_POINTER_PREAMBLE_BUDGET=$((b-1)) bash scripts/check_memory_architecture.sh >/dev/null 2>&1; echo budget-leg-exit=$?; bash scripts/control_memory_sections.sh >/dev/null 2>&1; echo control-memory-sections-exit=$?; python3 scripts/live_doc_inventory.py --state MEMORY.md   # READ assertion 8 in the first run, then the three verdicts printed after it (budget-leg-exit must be 1). THE BUDGET LEG IS DERIVED, NOT PINNED, AND THAT IS THE REPAIR: MEMORY_POINTER_PREAMBLE_BUDGET=512 stood here until 2026-08-28 and HAD STOPPED FIRING — it was chosen just under the preamble of its day, the preamble shrank past it, and the leg exited 0 while this annotation said 1. A demonstration value chosen relative to a live quantity is a PIN IN DISGUISE (0114, amendment .5c); one byte under the MEASURED value is a derivation and cannot go stale. EVERY LEG IS NOW BEFORE THE COMMENT, because this field is ONE LINE and a shell comment runs to end of line: the previous form interleaved Then: with further commands, so only the FIRST ever ran when the field was pasted. DATED OBSERVATIONS, never expectations (0114): the preamble read 718 B against a 1536 B budget on 2026-08-19 when this record landed, and both axes are smaller since the budget was re-derived; control_memory_sections read 14 rows then and grows as rows are added, so the stable claim is 0 failed; --state read every axis ok at 12 / 1,771 / 314 against 24 / 3,072 / 768 then, and those axes DRIFT BY CONSTRUCTION because every landing leaf rewrites two of the four fields — read the VERDICT, not the values. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5c, replaced outright on the 0030 precedent and non-silently per 0056; this record's prose is UNTOUCHED."
---

# 0092 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43`: the section set was closed and the surviving section was not bounded

## Context

**Owner directive, `2026-08-19`, verbatim:** *"Also make sure `MEMORY.md` only contain the
pointer to the next frontier and nothing else. Meaning it should not grow and explode its
size limit, it shouldn't by design. `MEMORY.md` is overwrite and not append."* Recorded as a
standing directive at [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(h);
this record is its treatment.

**The premise was measured before it was acted on, and it is half true.** `MEMORY.md` does
not grow: 2,984 B against a 4,096 B health target and a 32,768 B ceiling, **0 of 82**
post-`0070` revisions over target, section set closed, four fields each inside their 384 B
budget. [`0070`](0070-a-pointer-file-is-bounded-by-its-section-set.md) worked.

What is true is the half the directive is actually about. Partition-floored:

| region | bytes | share |
| --- | ---: | ---: |
| title | 161 | 5.4 % |
| `## How to resume` | 1,773 | 59.4 % |
| `## Current state` — **the four fields that ARE layer A** | 1,050 | **35.2 %** |

161 + 1,773 + 1,050 = 2,984 exactly. **64.8 % of layer A's file was not layer A.**

## Decision

### (a) A closed set bounds the COUNT of parts. It says nothing about the size of one

`0070` measured **66.5 %** of the pre-repair file as not-layer-A and closed the section set so
a fifth section became a hard failure. Five days and 82 revisions later the ratio was
**64.8 %**. The *absolute* size fell — 6,135 → 2,984 B — and the *proportion* did not move,
because the content never left the file: it moved into a section the new rule permits.

Measured at the commit that did it. The static preamble went **764 → 1,934 B, ×2.53, in
`921dc99`** — the very commit that closed the set — when the four deleted pointer sections'
routing content was folded into the surviving one rather than routed out.

**Stated generally, because this is the reusable part:**

> A closed set is a bound on cardinality. Enforcing it does not bound any member, and a
> container whose membership is fixed can still hold everything its members could have held
> separately. Ask what bounds each permitted part *before* claiming the set closed the growth
> path.

### (b) A declared derivation input that no assertion holds is not a bound

`docs/live-doc-registry.json` derives this surface's health target as **`static preamble
(2,030 B measured) + 4 × 384`**. The preamble is therefore load-bearing arithmetic — and
nothing anywhere asserted it. `MEMORY-ARCH` held the section set, the four field budgets, the
file caps and the forbidden `latest_commit` field; the fifth input to its own target was
governed by nobody.

It had stayed byte-constant at 1,934 B across all 82 post-`0070` revisions. **That is
discipline, not a mechanism** — the distinction the owner's *"it shouldn't by design"* names,
and the one `DOCTRINE_ENFORCEMENT.md` §6.1 draws between a box earned and a box ticked.

### (c) The budget is REUSED, not minted, and it fired on the tree that introduced it

`MEMORY_ARCHITECTURE.md` §6's resume-pointer template declares `## How to resume` as exactly
**three** pointer bullets. A pointer line is the same shape as a resume field — *one
destination plus at most one clause saying why* — so it takes the same **384 B**, derived at
`.4b1` from `docs/TASK_TREE.md`'s row contract and already reused once by `0070`:

```
(1 title + 3 contract-declared bullets) × 384 B  =  1,536 B
```

Minting a second constant for one job is what `feedback_full_factorization` forbids.

**Not fitted** — the separating test `0086` §(b) and `0091` §(e) both apply: a budget chosen
to make the surface pass would have landed green. This one measured **1,934 B = 1.26×** and
**fired on the tree that introduced it**, so the reduction and the assertion land in the same
commit and the registered check is one that has been seen to fire on a real breach rather
than only on a fixture. A check that lands red cannot be registered (`-3.4`); a check that
could never have landed red was never a check.

**The subject is a subtraction, not a prefix.** Preamble = the file's bytes **minus the
`## Current state` section's** — *everything in layer A's file that is not layer A* —
so the measure survives the two permitted sections being reordered.

### (d) A pointer is one destination. An enumeration of them is a shadow

What was removed is **1,521 B of 1,934**: a 1,172 B routing table naming nine decision
records, and a 349 B restatement of what the gate prints on a `latest_commit:` field. Rule 5
permits removal only of content **proved duplicate**, so it was proved before a byte moved.

The routing table fails [`0033`](0033-shadow-enumeration-classification.md)'s three-part test
on all three counts:

| test | measurement |
| --- | ---: |
| **derivable** | all **9** ids resolve under `docs/decisions/`, which the surviving text already routes to |
| **growth-coupled** | the corpus went **70 → 91** records since `921dc99`; the hand-written list stayed at **9** |
| **silent** | **0** scripts or hooks read that id set |

And both bullets were second copies of guidance `scripts/check_memory_architecture.sh`
**emits at the moment of breach** — it names `docs/decisions/`, `docs/knowledge/`, `book/src/`,
`docs/tasks/`, `docs/TASK_TREE.md`, the owning tree's frontier and `git log -1 --oneline`,
each beside the breach that needs it. A reader who complies never needed the prose; a reader
who breaches is told, with the repair named.

[`0087`](0087-a-bounded-snapshot-carries-the-instruction-and-not-the-measurement-that-produced-it.md)'s
positive rule selects what survives — *"what stays is the **instruction**, the **pointer**,
and any **ruling** that binds a future author"* — and an enumeration of nine destinations is
none of the three. This record extends that selector on a second axis: `0087` removes
**chronology** from a `bounded_snapshot`; this removes **enumeration**.

## Consequences

- **Measured at the result.** File **2,984 → 1,771 B**; preamble **1,934 → 718 B**; widest
  content line **1,172 → 314 B**; and layer A's share of layer A's own file **35.2 → 59.5 %**
  — the majority for the first time since the file was demoted to a pointer.
- **Three declarations ratchet DOWN and none moves up.** health target 4,096 → **3,072 B**
  (1,536 + 4 × 384, exactly 3 KiB) with lines 32 → 24; milestones 3,328/4,096 → **2,304/3,072**;
  and the `max_line_bytes` target 1,280 → **768** with its ceiling 2,560 → **1,536**, by the
  same method that set them (measured baseline + one line's 256 B allowance, rounded up to
  the next 256). The `max_line_bytes` debt axis is **discharged** and its list emptied rather
  than deleted, so a reader can still tell discharge from an axis never entered. The 32,768 B
  file ceiling is untouched: it is derived from one-call readability, a different property.
- **`MEMORY-ARCH` gains an eighth assertion**, inside the doctrine that already owns this
  file's size rather than as a thirteenth doctrine ([`0065`](0065-a-shared-host-is-not-a-shared-leaf.md) §(b)).
  Negative-controlled by `scripts/control_memory_sections.sh` rows **S10–S13**, rung R1, every
  floor a pair: it fires, it names the routing repair, it is silent one byte above the real
  preamble, and a missing layer-A section **floors the extractor by name** rather than
  reporting the whole file as preamble.
- **Honest limit, and it is the same one `0070` has.** This bounds the preamble's *size*, not
  its *content*: 1,536 B of the wrong thing passes. What makes the content rule enforceable is
  the failure message, which names the pointer contract and the layer that owns each
  alternative — prose, in a path only a breach reaches. The class of *"a permitted region
  holding the wrong kind of content while inside its budget"* is not closed by this record,
  and no gate here closes it.
