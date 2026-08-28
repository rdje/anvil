---
id: a-pointer-file-is-bounded-by-its-section-set
title: An overwrite-only file has no growth law — so a recurring "size problem" in one is proof that most of it is not overwrite-only; bound it by a CLOSED SECTION SET and a PER-FIELD budget, and size the file cap for one-call readability rather than economy
answers:
  - "why does MEMORY.md keep running out of headroom if it is overwrite-only"
  - "how do I stop a resume pointer from needing to be trimmed every session"
  - "what should a layer-A size cap actually be derived from"
  - "why is a section whitelist better than a smaller byte cap"
  - "how big may MEMORY.md be"
  - "what do I do when MEMORY.md exceeds its cap"
  - "where do standing directives, gotchas and lane invariants belong"
  - "why is raising a live-document cap legitimate here but not at 0036"
date: 2026-08-14
status: accepted
tags: [live-docs, memory-architecture, containment, shadow, honest-limits, doctrine-policy]
supersedes: "0040 §(c), in its DERIVATION of the MEMORY.md byte cap only — the two-axis reasoning and the density measurement stand; see §(c)"
evidence: "MEMORY.md (the restructured pointer); scripts/check_memory_architecture.sh (assertions 5 and 6 plus the re-derived caps, with the superseded rationale kept in place rather than rewritten); scripts/control_memory_sections.sh (10 rung-R1 rows); docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md §(c) and §(i) (the derivation this supersedes and the vestigial-axis position it keeps); docs/decisions/0042-task-tree-index-is-a-mixed-surface.md (separation, never a cap — the same repair one file over); docs/decisions/0033-shadow-enumeration-classification.md (repair by deletion, applied to four self-declared pointer sections); docs/decisions/0065-a-shared-host-is-not-a-shared-leaf.md §(b) (why this is a fifth assertion inside MEMORY-ARCH and not a twelfth doctrine); TOOLBOX.md §10 (the two read ceilings, and that the token one binds)"
reverify: "bash scripts/control_memory_sections.sh; echo control-exit=$?; bash scripts/check_memory_architecture.sh; echo memory-arch-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so leg 2 was unreachable until REVERIFY-EXECUTABILITY.6c4. READ S0 FIRST IN LEG 1 -- it asserts the real repository silent before any row runs, which is TOOLBOX.md section 7 saturated-instrument trap. LEG 2 expects exit 0 with a per-field line for each of the four fields. THE FIELD SIZES DRIFT BY CONSTRUCTION, every leaf that lands rewriting active_work_unit and next_action, so DO NOT PIN THEM; the row total likewise grows as rows are added, a dated observation per 0114. READ THE STABLE CLAIMS: the file declares exactly TWO sections, every field is at or below 384 B, and the file is far below its cap. This record is FALSIFIED the day a fifth section is needed that cannot be routed to layer B or C -- that would mean layer A contract really did expand, which is the only thing that licenses changing these numbers. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0070 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12`: a pointer file is bounded by its section set

# Context

`MEMORY.md` kept running out of headroom. It reached **9 bytes** of free space under its
6,144 B cap, having been trimmed repeatedly to fit — and the standing explanation was that
its *"byte headroom is thinning"*, i.e. that it was growing and the cap was tight.

**The owner rejected that framing, and was right to:** the file is **overwrite-only**. An
overwrite-only file has **no growth law**. If one is repeatedly hitting a cap, the premise
is wrong somewhere — and looking for *"what is growing"* is already the wrong question.

# The measurement

Composition of `MEMORY.md` at 6,135 B, immediately before this record:

| section | bytes | share | is it layer A? |
| --- | ---: | ---: | --- |
| `## Current state` — the four overwrite-only fields | **2,056** | **33.5 %** | **yes** |
| `## Standing directives` | 968 | 15.8 % | no — opens *"They are RECORDED, not summarised here"* |
| `## Operating gotchas` | 614 | 10.0 % | no — opens *"They are RECORDED as Knowledge Map fact cards, not summarised here"* |
| `## Lane invariants` | 1,222 | 19.9 % | no — opens *"Recorded in layer C and the book, not here"* |
| `## Validation policy` | 511 | 8.3 % | no — opens *"Recorded in decision `0003`"* |
| title + `## How to resume` | 764 | 12.4 % | preamble |

**Two thirds of a hard-capped, overwrite-only file was not overwrite-only.** Four sections,
each of which *announced in its own first sentence that it was not the record*, held
**54 %** of it. Nothing overwrote them and nothing bounded them; each session that learned
something durable added one more citation.

`--update-profile` shows the cost: of **896** commits touching this file, **609 grew it**,
median **+362 B**, and its **largest single update, 6,770 B, exceeds the entire cap** — the
instrument's own output already said *"it is not an ordinary update."*

# Decision

**(a) The section set is CLOSED, and that — not the cap — is what bounds layer A.**
`MEMORY.md` may contain exactly `## How to resume` and `## Current state`. A fifth section
is a **hard failure** naming the layer that owns the content. This is a fifth assertion
inside `MEMORY-ARCH` (`0065` §(b): the doctrine already owns this file's size and shape;
a twelfth doctrine carrying this subject would falsify `0065` rather than implement it).

The four departing sections were **deleted, not moved** — `0033` rung R1 — because their
content is already in `0041`/`0031`, the Knowledge Map, `book/src/`, `0003`, `0006`,
`0017`, `0026` and `COMMIT.md`. One routing line in the preamble replaces all four. **A
pointer list is still a list**, and four sections of pointers-to-pointers were a shadow of
`docs/decisions/INDEX.md`.

**Why a whitelist and not a smaller cap.** A cap can only say *"too big, trim something"*,
which pressures an author into deleting recorded facts — the move `0040` §(c) and `0042`
both refuse. A closed section set says *"that content does not live here"*, which can
**only** be satisfied by routing it to the layer that owns it. The routing hint becomes the
mechanism instead of advice.

**(b) Each FIELD is budgeted at 384 B — one value plus at most one clause — and this is what
binds now.** The number is **reused, not minted**: `docs/TASK_TREE.md`'s row contract
already budgets exactly this shape at 384 B (derived at `.4b1`, restored at `.10c2`), and a
resume field is the same shape. Once the section set is closed, an over-cap file has
**exactly one possible cause** — a field carrying more than one value — so the diagnosis
should name *which*, and its repair is local: shorten the sentence, the detail is already
in layer B or C.

**It found something the day it landed.** The author's own `blockers` field measured
**630 B**, because it *explained* four blockers instead of naming them and pointing at the
trees that own them — which `0065` §(d) already required. Repaired to 366 B.

**(c) The file cap is raised 6,144 → 32,768 B, derived from ONE-CALL READABILITY.**
`0040` §(c) derived the old number from the contract's *"roughly one screen"* — ~120 B/line
× 50 lines. **A screen is a human metaphor.** The only property layer A's size must
guarantee is that a cold session can read it **in full, in one call**; that is precisely
the fifth census axis (`TOOLBOX.md` §10). The binding read ceiling is the **token** one:
the tool caps a call at **25,000 tokens**, which at this repository's measured density of
**2.85 B/token** is ≈ **71,227 B**. That density is measured over **two** observed
truncations (2.73 and 2.96), refining `TOOLBOX.md` §10's figure — which states that it was
extrapolated from **one** — and the refinement moves the ceiling *up*, so the bound below
is more conservative than first written, not less. A tool's ceiling remains an environment
fact that moves, so it takes a **safety factor of ~2**: **32,768 B, 46 % of the measured
ceiling.**

**This is not the forbidden move, and the distinction is exact.** `0036`/`0040` forbid
**fitting a cap to current size**. This is ~**10×** current size and derived from a
different property entirely. And it is only safe **because of (a)**: 32 KiB on the
*pre-`0070`* file would have let those four sections grow for years. **Raise a cap only
after removing what could grow into it.**

The **line axis is raised 50 → 256** for consistency, not generosity: at 32,768 B a 50-line
cap would bind at ~12 KB and become the tight limit *by accident*, reintroducing what this
record removes. A read tool truncates on bytes and tokens, never on lines, so the line axis
cannot be derived from the same property; it is set so the **byte axis binds**, and it is
**expected to read vestigial** — `0040` §(i)'s standing position, stated in advance.

**(d) `0040` §(c) is superseded in its DERIVATION only.** Its two-axis argument, its
density measurement, and its *"raising a cap requires a decision record, not an edit to the
line"* rule all stand — this record **is** that decision record. The superseded rationale is
kept verbatim in the check above the new one (`0033`, `0038`: supersede, never silently
rewrite).

# Consequences

- `MEMORY.md`: **6,135 → 2,906 B**, headroom **9 B → 29,862 B**. It now absorbs ~82 median
  updates where it absorbed **zero**.
- **10 rung-R1 control rows** (`scripts/control_memory_sections.sh`), every carrier a swept
  parameter, so `negative_control.sh`'s `exit 9` and `NEGATIVE-CONTROL-MODE-FIDELITY.1`'s
  mode-only diff cannot occur. `S0` asserts the real repository silent first; `S3` is §9's
  *delete the subject*; `S9`'s needle is unique to the cap path, because the obvious one
  also appears in the field message and would have let the row pass on the wrong mechanism.
- `MEMORY_ARCHITECTURE.md` §6 is amended, because the lesson is **portable**: the standard
  now derives the cap from one-call readability, prescribes a closed section set as the real
  bound, and asks for a per-field budget. Any project replaying the kit gets the fix.
- **Honest limit.** The whitelist cannot stop a *verbose field*; the per-field budget
  catches that, and the cap catches a pathological file. Each mechanism covers the others'
  blind spot, and none of them can be satisfied by deleting a recorded fact.
- **Transferable rule: a recurring size problem in an OVERWRITE-ONLY file is never a size
  problem. Measure what fraction of it is actually overwritten — the rest is an
  unacknowledged append-only region wearing the wrong lifecycle, and no cap will ever
  contain it.**
