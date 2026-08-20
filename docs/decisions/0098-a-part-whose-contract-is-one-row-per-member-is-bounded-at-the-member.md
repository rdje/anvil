---
id: a-part-whose-contract-is-one-row-per-member-is-bounded-at-the-member
title: A part whose contract is one row per MEMBER is bounded at the member — so a per-part byte ceiling on a catalogue is the fixed aggregate cap its own class calls dishonest, arriving one level down under a different key
answers:
  - "why does TOOLBOX.md's instrument catalogue keep running out of ceiling headroom"
  - "when is a section a collection rather than prose"
  - "how do I tell whether a part is edited or appended to"
  - "why is a debt-sized ceiling the wrong instrument for an append-only part"
  - "what bounds a catalogue whose growth law is one row per instrument"
  - "may a per-part limit descend below the heading level a surface is ruled at"
  - "how is a collection part declared in the live-doc registry"
date: 2026-08-20
status: accepted
tags: [live-document-containment, part-selector, maintained-reference, decomposition, honest-limits, collections]
evidence: "scripts/part_depth_probe.py — its COLLECTION leg (`collection_parts`, `member_addressing`) over all 14 maintained_reference singletons, plus `--self-test` rows C1–C5; a 109-revision replay of TOOLBOX.md at its ruled nested unit; docs/live-doc-registry.json's TOOLBOX.md record as minted at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c2; decisions 0066 §(a), 0068, 0077, 0091 §(c)/§(e), 0093 §(b)/§(c)/§(d)."
reverify: "python3 scripts/part_depth_probe.py   # expect 7 COLLECTION parts across the class (6 in TOOLBOX.md, 1 in DOCTRINE_ENFORCEMENT.md), TOOLBOX.md cited BY MEMBER 25x more often than by section with 72 of 72 members cited, and DOCTRINE_ENFORCEMENT.md 11x with 4 of 4. Then: python3 scripts/part_depth_probe.py --self-test   # expect 26 rows, 0 failed, including C2/C3 refusing on the share and resolution legs and C5 deleting the subject. AMENDED 2026-08-20, ADDITIVELY PER 0056 (a), WHICH ADMITS A POINTER REPAIR AND NOT A CLAIM REWRITE: the two figures above are the PRE-ACT reading and no longer reproduce, because the act this record authorized moved its own subject. -4.63b moved TOOLBOX.md's 82 members into docs/toolbox/, so its six parts stopped being collection parts by this record's own predicate -- their rows now OPEN with a link rather than a bare path -- and the probe reads 1 collection part (DOCTRINE_ENFORCEMENT.md `A -- CORE`), not 7. THE RULING IS UNAFFECTED AND THAT IS THE POINT: a part stops being a collection part exactly when its members leave, which is the ruling being applied rather than falsified. RUN IT AS: python3 scripts/part_depth_probe.py # expect 1 COLLECTION part, and read the 7 above as the reading at this record's own commit (1df3b5c), re-derivable with git stash / git show. The --self-test leg is unmoved at 26 rows, 0 failed."
---

# 0098 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63a`: a catalogue is a collection wearing a section

## Context

`-4.3b3c2` froze `TOOLBOX.md`'s per-part ceiling at 138,240 B as
`roundup(worst 134,698 + quantum 3,376)` — the class convention, and therefore **exactly one
ordinary transaction of quarantine margin, by construction**. The very next commit did the
ordinary thing, catalogued the instrument it had just promoted, and spent **half** of it: headroom
**3,542 → 1,771 B**.

`-4.63` registered that as a deadline and offered two outcomes — partition the section, or raise
the ceiling under a reviewed record. [`0066`](0066-a-target-no-admissible-derivation-can-reach.md)
§(a)'s move is to compute the **bound of what each outcome can produce** before choosing between
them, and doing that collapsed both.

## Decision

### (a) The part unit descends to the member, and the method is `0091` §(c)'s

The worst part is **136,347 B of a 217,883 B file — 62.6 %** — and **84.2 %** of it is table rows:
**48** rows, median **1,924 B**, max **12,238 B**, over a history running **2,445 → 136,469 B**
across 91 revisions. The growth law is *one row per instrument*, not prose accretion. So
partitioning buys headroom **once** and leaves the law untouched, and raising the ceiling moves the
wall for the same reason. Neither is a bound; both are the fit
[`0036`](0036-readme-landing-page-restoration.md) §(c) and
[`0086`](0086-a-health-target-is-the-rollover-trigger-and-a-derivation-that-omits-a-mandated-component-is-incomplete.md)
§(b) forbid.

[`0091`](0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md) §(c) fixes the
method — **the depth is derived from the contract, never from the number it produces** — and
[`0093`](0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md) applied it once to
get from `##` to `###`. This applies the same method one level further, on the same two-legged
evidence `0093` §(b) requires, because neither leg may descend alone:

| Leg | What it measures | `TOOLBOX.md` | `DOCTRINE_ENFORCEMENT.md` |
| --- | --- | ---: | ---: |
| **SHARE** | the part's bytes that are member rows — a strict majority, which is a definition and not a threshold | 72.8 – 90.2 % | 63.7 % |
| **ADDRESSING** | how the repository cites it: by member, or by section | **2,364 : 96 = 25×** | **1,639 : 155 = 11×** |
| — | members cited at least once | **72 of 72** | **4 of 4** |

### (b) The separating test, passed in both directions

Descending obviously produces a better number — a 1,924 B row against a 136,347 B part — so it must
be justified by something that is not the number. It is: **the addressing leg is a fact about how
*other files* cite this one**, and both figures are far more lopsided than anything `0093` ruled on.
And the descent is **refused** where the legs do not hold: **7 of 13** `TOOLBOX.md` parts do not
qualify, including `8. Retrieval-layer quality` at 33.7 % and `2. Structural / semantic
introspection` at 16.0 %. A rule that only ever descends is a fit wearing a derivation.

### (c) A per-part byte ceiling on a collection part is the aggregate cap its own class refuses

`maintained_reference` is the one class the doctrine forbids a fixed aggregate cap on — *"a fixed
aggregate target there is dishonest because legitimate scope changes with the product"* — and
`TOOLBOX.md`'s record says so in its own fields: `fixed_aggregate_target: inapplicable`,
`aggregate.status: inapplicable`, both `replaced_by: aggregate_change_authority`.

A per-part **byte** ceiling on a part whose members are one-per-instrument is that same refused cap
arriving under a different key, one level down: it caps how many instruments the project may
catalogue, which caps how many it may build. That is
[`0077`](0077-a-bounded-index-inside-an-unbounded-file-is-not-bounded.md) reached from the other
side.

**What binds instead is what already binds every collection here, and it already exists.** A GFM
table row is one content line, so `per_part.health_target.max_line_bytes` — **384 B**, ceiling
12,800 — *is* the per-member bound, and it is already in debt (median row 1,924 B) with that debt
already recorded in the record's `parts_past_target`. Paired with the exact per-change authority the
class already carries, a collection part is bounded **per member plus per change**, never by a
frozen total.

### (d) The trade is stated, because this tightens as well as removes

**Removed:** a frozen aggregate on the part. **Added:** the member set must be **derivable** — that
is the resolution leg above, and it is what makes completeness *checkable*. Today it is not:
`-4.50` measures **2 of 23** tracked controls carrying no catalogue row. So the ruling converts that
prose gap into a check rather than deferring it, and a record claiming a collection part must earn
it.

### (e) Which kind of part a record holds is DERIVED, never declared

Same discipline as `live_doc_inventory.debt_dimension()`: a declared flag beside a derivable fact is
[`0033`](0033-shadow-enumeration-classification.md)'s shadow — derivable, growth-coupled and silent.
The predicate is the two legs of §(a), implemented at `part_depth_probe.collection_parts()`, and the
live population is bimodal well away from its line: **72.8 – 90.2 %** on the seven collection parts
against **33.7 %** and **16.0 %** on the nearest prose ones.

## Consequences

- **Seven parts across the class are collections wearing a section** — six in `TOOLBOX.md`, one in
  `DOCTRINE_ENFORCEMENT.md` (`A — CORE, copy VERBATIM`). The ruling is class-wide by measurement,
  which is why it is not `TOOLBOX.md`'s alone.
- **`-4.63b` applies it and may not relieve the ceiling by moving it.** Whether 384 B is the right
  budget for a four-column catalogue row is that leaf's to derive; this record does not assume it.
- **Nothing is relieved here.** `TOOLBOX.md` still has 1,771 B of headroom and the gate still binds;
  a ruling is not an act.
- **Honest limit — the resolution leg has ZERO real subjects today.** Both unresolved member rows
  are legitimate non-tracked members: `manifest.json`, a generated runtime artifact, and
  `ROADMAP_STATUS.md`, a member of the *portable* setup guide that an adopting project would create.
  So *unresolved* means **this predicate cannot prove the set derivable**, never *the row is stale* —
  and the leg is a vacuous pass in `DOCTRINE_ENFORCEMENT.md` §9's sense, named here rather than
  banked. Its refusals are proved at rung R1 instead (`--self-test` C3).
- **Honest limit — `0068`'s removal test does NOT refuse a member-count bound here, and the bound is
  refused anyway.** Unlike `docs/decisions/` (0 of 67) and `docs/knowledge/` (0 of 92), this
  collection's removal operation *has* had a subject: **1** catalogue row removed over 109
  revisions, **3** instruments deleted from `scripts/` over all history. The bound is refused on the
  different ground §(c) gives — it would cap what the project may build — and saying which ground
  matters, because the two are not interchangeable.
- **The containment regime chose where this code went.** A new probe costs a new catalogue row
  (~1,800 B) against 1,771 B of headroom, so promoting this leg into a *new* instrument was
  literally unaffordable and it was extended into `0093`'s own producer instead. That is the finding
  acting on its own author, and it is the clearest evidence that the growth law and the ceiling are
  the same problem.
