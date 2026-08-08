---
id: a-capacity-ceiling-is-rarely-one-number
title: A capacity limit is rarely one number, and the ceiling that **announces itself** is rarely the one that **binds** — modelling only the loud one under-reported unreadable task trees by 8x
answers:
  - "what is the file size limit for reading a document"
  - "why was my file truncated when it is under the size limit"
  - "how big can a document be before a tool refuses to open it"
  - "my file is under 256KB but I still could not read it in one call"
  - "what does a partial view mean when reading a file"
  - "how do I measure whether a document can actually be read"
  - "why did the census say the file was fine when I had to page through it"
  - "is a byte limit enough to model a read path"
  - "how do I set a size target for a document a session must read in full"
  - "token cap versus byte cap when reading files"
date: 2026-08-08
status: current
tags: [measurement, read-path, live-document-containment, census, gotcha, honest-limits, doctrine-enforcement]
evidence: "docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.3` (both ceilings observed while executing the leaf that measures them); scripts/live_doc_inventory.py (the `--census` mode, its two declared ceilings and the one-sample calibration stated in the source); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the doctrine's checklist step 4 — measure *read path*, not only size); SESSION_BOOTSTRAP.md (the tier contract that makes a read mandatory, and so decides which ceiling breach is a failure)"
reverify: "python3 scripts/live_doc_inventory.py --census --truncate-limit 262144 | grep -A3 'READ-PATH BREACHES'; python3 scripts/live_doc_inventory.py --census | grep -A3 'READ-PATH BREACHES'   # the SAME tree measured against the loud ceiling alone, then against both: docs/tasks/ goes from 2 members unreadable to 16"
---

Two independent ceilings govern whether a document can be read in one call, and **only one
of them announces itself**:

| Ceiling | How it presents | Value observed |
| --- | --- | --- |
| **Bytes** | a hard refusal, naming its own limit — *"exceeds maximum allowed size (256KB)"* | 262,144 B |
| **Tokens** | a **partial view**, quietly paginated — the read *succeeds* | 25,000 tokens ≈ 60,609 B at this repository's prose density |

The byte ceiling is the discoverable one: it fails loudly and tells you the number. The
token ceiling is ~4.3x tighter here and reports success, so an author only notices it by
counting the lines they were handed against the lines the file has.

**The cost of modelling only the loud one, measured.** `docs/tasks/` holds 86 task trees,
and `SESSION_BOOTSTRAP.md` Tier 2 requires the active tree's file to be read **in full**.
Against the byte ceiling, **2** of 86 are unreadable. Against the ceiling that actually
binds, **16** are — and one of the 14 the byte figure missed was
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` itself, at 74,746 B: **3.5x under** the byte
ceiling, and it had to be paged through by the very session writing this card.

**Why the loud number is the one that gets modelled.** It arrives with a message, a
constant, and an obvious predicate. The quiet ceiling has to be *derived from a discrepancy
you were not looking for* — `showing lines 1-320 of 465` is easy to read as ordinary
output. A limit that reports success is not measured until someone subtracts.

**What to do.** Before writing `size > LIMIT` anywhere, ask *how many ways can this fail?*
and check whether the mode you can see is the mode that binds. Then declare each ceiling
separately and never add a **measured** one to an **estimated** one: the byte ceiling here
is exact, the token ceiling is extrapolated from a **single** observed truncation, and
collapsing them into one number would launder that difference away. `--read-limit` and
`--truncate-limit` are parameters for the same reason — a ceiling you can move is a
ceiling you can calibrate, and sweeping it is a negative control with no mutation step to
fail (`0047` rung R1).

**The read path is a join, not a size.** 833 KB reached by grep is a non-event; 75 KB a
session must read in full is a failure. So the breach predicate pairs the ceiling with the
*obligation* — `mandatory-in-full AND not readable in one read` — and the obligation is
derived from `SESSION_BOOTSTRAP.md`'s own tiers rather than assumed from size.

Related: [[a-clean-residual-only-covers-its-own-universe]] is the same family one step
earlier — there the *set of subjects* was narrower than the rule required; here the *set of
failure modes* was. Neither a count floor nor a residual detects either, because both are
fixed before the mechanism that would catch them runs.
