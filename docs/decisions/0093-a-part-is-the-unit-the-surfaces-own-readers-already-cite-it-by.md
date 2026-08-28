---
id: a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by
title: A part is the unit the surface's own readers already cite it BY — two legs that must agree, a re-depth accepted where it does not help and refused where it would, and a flat scan that is not a nesting
answers:
  - "what is a part for a maintained_reference singleton"
  - "how do I choose a part_selector heading level"
  - "why is TOOLBOX.md bounded at level 3 and USER_GUIDE.md at level 2"
  - "may a per-part selector be re-depthed to lower a worst part"
  - "what does a nested part selector do that a flat one cannot"
  - "why does _parts at heading_level 3 make some worst parts bigger"
  - "how do you tell a surface's contract from its structure"
  - "does a per-part limit bound a section that is mostly a code fence"
  - "which surfaces have no part unit at all"
  - "how many parts does the maintained_reference singleton class have"
date: 2026-08-19
status: accepted
tags: [live-document-containment, part-selector, maintained-reference, decomposition, honest-limits, fence-masking]
evidence: "scripts/part_depth_probe.py — its ANATOMY, ADDRESSING, MASS, FLAT-SCAN and FENCE legs over all 14 maintained_reference singletons (955,492 B), population derived from docs/live-doc-registry.json rather than listed; scripts/live_doc_inventory.py `_parts`, `strip_fences` and `measure`; decisions 0090 §(a), 0091 §(b)/(c)/(e), 0036 §(c), 0040 §(c), 0086 §(b); LIVE_DOCUMENT_SIZE_CONTAINMENT.md `Derive pressure limits from the retained surface` (the maintained-reference paragraph). Measured 2026-08-19 at HEAD c07edf2 + this commit."
reverify: "python3 scripts/part_depth_probe.py; echo table-exit=$?; python3 scripts/part_depth_probe.py --self-test; echo self-test-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the --self-test leg was unreachable until REVERIFY-EXECUTABILITY.6c5. IT ALSO PINNED 21 ROWS AND THE HARNESS HAS 26 -- corrected to what it reads, because a FIXTURE row count is deliberately NOT 0114's moving class (.2 excluded it: it moves only when someone edits the fixture) and a wrong one is simply wrong. Expect 26 rows, 0 failed. THE STABLE CLAIMS ARE THE VERDICT VOCABULARY AND THE INVERSION PHENOMENON -- that a fence-masking measurement can rank a file's largest section as one of its smallest -- never the counts. DATED OBSERVATIONS, not expectations: on 2026-08-19, when this record landed, leg 1 read 14 surfaces, VERDICTS inapplicable=1 level_2=12 re_depth=1, TOOLBOX.md the only re_depth at 86 of 86 resolved citations on level 3 and 98.1 % of level-2 mass already inside a ###, and CODEBASE_ANALYSIS.md the ONLY INVERTED row (raw worst Module map 160,820 B, measured 43,288 B). ONE OF THOSE WAS A STRUCTURAL CLAIM AND IT HAS BEEN FALSIFIED, recorded rather than quietly re-worded: on 2026-08-28 there are TWO inverted rows -- MEMORY_ARCHITECTURE.md joined it, marginally, at a 48 B fence -- so the word ONLY was itself a dated observation. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.5b under 0114 and again by .6c5 per 0056; this record prose is UNTOUCHED."
---

# 0093 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3a`: what a part is, for fourteen surfaces no two of which are alike

## Context

The `maintained_reference` class owes *"fixed per-part limits"*, and **fourteen** of its
members — every singleton — declare `per_part.status: pending` with the same sentence: *"a
per-part number minted before the partition exists would be a limit on nothing."*
[`0091`](0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md) fixed the
method — **the depth is derived from each class's contract, never from the number it
produces** — and ended with an honest limit: it was *"a live population of one … a reason not
to apply it to a third surface without measuring that surface first."*

This is that measurement, and the population is **14 surfaces, 955,492 B**, with anatomies
that share nothing: `##` counts run **0 to 15**, worst parts **0 to 193,377 B**.
[`0090`](0090-rule-5s-three-choices-are-applied-per-class-not-per-file.md) §(a)'s per-class
rule therefore arrives one level down again, and had to be argued rather than inherited.

## Decision

### (a) The part unit is the one the surface's own readers already ADDRESS it by

For a template-governed collection the contract is a document — `docs/TASK_TREE.md`'s
*Required Task File Sections*, `MEMORY_ARCHITECTURE.md` §14's *Context → Decision →
Consequences*. **These fourteen have no such document.** Each is a singleton whose section
set it authored itself, so asking *"what does its contract say a part is?"* has no answer of
that kind.

It has another one, and it is measurable. A surface that other files cite **by section** has
already published its addressable unit, in the only way a reader can observe: the citations
resolve to a heading, and that heading has a level. `scripts/part_depth_probe.py` resolves
every `§N` / `section N` / `step N` / `rule N` / `part N` and every `path#fragment` anchor
across the tracked corpus against the surface's own headings:

| surface | resolved → L2 | resolved → L3 |
| --- | ---: | ---: |
| `DOCTRINE_ENFORCEMENT.md` | **130** | 20 |
| `TOOLBOX.md` | 0 | **86** |
| `MEMORY_ARCHITECTURE.md` | **41** | 0 |
| `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` | **15** | 1 |
| `CLAIM_VERIFICATION.md` | **9** | 0 |
| `USER_GUIDE.md` | **6** | 0 |
| `docs/AGENT_INTROSPECTION_SCHEMA.md` | 3 | 2 |
| the other seven | 0 | 0 |

**The leg abstains below five citations**, because a 3-versus-2 sample is not evidence about
a contract and letting it decide would be exactly the rule-by-the-number-you-happen-to-get
`0091` §(c) forbids.

### (b) Neither leg descends alone — and the second one is MASS, not size

An addressing majority says a deeper unit is *named*. It does not say that unit **partitions
the file**: a surface can be cited at level 3 while `###` refines two of its twelve sections.
So the second leg measures the share of a surface's level-2 content that already lies inside
a `###`, and the line is a **strict majority** — a partition of a thing covers more of it
than it leaves out. That is a definition, not a tuned threshold, and the measured population
is bimodal well away from it: **98.1 %** and 72.8 %, then 45.1 % and below.

**Both legs must point down.** The result is a population of one:

| verdict | n | surfaces |
| --- | ---: | --- |
| `level_2` — the `##` sections are the parts | **12** | six because no `###` exists at all; six because a leg refused |
| `re_depth` — the parts are the `###` the author already wrote | **1** | `TOOLBOX.md` — 86 of 86 resolved citations at level 3, 98.1 % of mass already inside a `###` |
| `inapplicable` | **1** | `knowledge-map/templates/FACT_TEMPLATE.md` — declares no `##` at all, so a per-part limit has no subject |

`TOOLBOX.md` is `0091` §(b)'s pattern reached from the other side: its two `##` sections are
`Part 1` and `Part 2`, a binder, and its **eleven** numbered instrument sections are what
every citation in this repository actually names. The parts exist; the selector does not look
at them.

### (c) The separating test, passed in BOTH directions — which is what makes this a ruling rather than a fit

`0091` §(e) and [`0086`](0086-a-health-target-is-the-rollover-trigger-and-a-derivation-that-omits-a-mandated-component-is-incomplete.md)
§(b) ask whether the decomposition was chosen for the number it produces. Here the answer is
available twice, in opposite directions:

- **`USER_GUIDE.md` — the better number is available and REFUSED.** A re-depth takes its
  worst part **71,983 → 43,428 B, 39.7 % better**. Its mass leg passes at 72.8 %. Its
  addressing leg says level 2, six citations to zero. It stays at level 2.
- **`TOOLBOX.md` — the accepted re-depth does NOT fix anything.** Worst part **193,377 →
  122,073 B** *(measured at the parent commit; the commit publishing this record added its own
  `TOOLBOX.md` row, so the pair reads **196,322 → 125,018 B** on the resulting tree — `-4.1`'s
  drifted-by-its-own-commit shape, recorded beside the original rather than overwriting it)*, still the largest part in the class — **by 1.70×, corrected `2026-08-19` at
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.46`, where this record said 2.2×**: that multiplier compared
  against `DOCTRINE_ENFORCEMENT.md`'s 54,700 B and skipped `USER_GUIDE.md`'s 71,983 B, which is second.
  A skipped row is worse than an off-by-one, because the number still *looks* derived. The claim it
  supports is unchanged — `TOOLBOX.md` is the largest ruled part either way — and it clears no target
  because no target for this class exists yet. It is accepted anyway, because both legs point down.

A rule that only ever picks the smaller number is a fit wearing a derivation.

### (d) The flat scan is not a nesting, so outcome (b) needs a selector that does not exist

`live_doc_inventory._parts` at `heading_level: 3` is a **flat scan** for `^### `: a `##` line
is not a boundary. Two consequences, both measured on every surface that has a `###`:

- content before the **first** `###` in the file is dropped — 1,118 B on `TOOLBOX.md`,
  27,535 B on `USER_GUIDE.md`, 15,388 B on `MEMORY_ARCHITECTURE.md`;
- a level-3 part runs **across** a `##` boundary — 1 to 4 parts per surface, **8 of 8**
  affected.

It is therefore not merely lossy, it can move the number the wrong way:
`DOCTRINE_ENFORCEMENT.md`'s worst part goes **51,466 → 58,248 B** under a re-depth while
coverage falls to 86.6 %.

**So this ruling specifies the selector rather than refusing (b).** A `nested: true` selector
at level 3: partition at `##`; within each `##` section, emit its pre-`###` preamble (when
non-empty) plus one part per `###` if it has any, otherwise the whole section. Three
properties, all asserted on the live population by `--self-test`:

1. **no byte is dropped** — coverage never falls below the level-2 partition's (it *rises* by
   up to 4.53 pp, which is heading accounting, not content: a section split into `k` parts is
   costed for `k` heading lines instead of one);
2. **no part spans a `##` boundary**;
3. **it degenerates to level 2** wherever no `###` exists — 6 of 14 surfaces — so **one**
   selector serves both admissible depths and no record needs a second vocabulary.

**Honest limit:** this is not the selector `0091` needs. That one is *class-conditional* —
level 3 inside `DEVELOPMENT_NOTES.md`'s accumulator sections **only**, because §(c) forbids
descending into a dated entry. Unconditional nesting would descend into both. The two share a
shape and not an implementation, and supplying the predicate is `-4.40`'s, not this record's.

### (e) A per-part bound is not a bound on a surface that is mostly inside a fence — and the population is one

`_parts` fence-masks; `measure()` does not. The doctrine's own reasoning for the mask is about
**routes** — a link inside a fence is an example, not a route — and it does not transfer to
**size**, because a fenced byte costs a reader every one of its bytes.

Reported as a percentage this looks tolerable, and it is, for thirteen of fourteen: masked
mass runs 0 – 5.0 % everywhere except one surface. The exception is not a percentage problem:

> `CODEBASE_ANALYSIS.md`'s `## Module map` is **160,820 B raw** — the largest section in the
> file by **3.7×** — and measures **2,162 B**, the **second** *smallest* — **corrected `2026-08-19` at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.46`**, where this record first said *third*; ascending, the nine measured parts start 180 / 2,162 / 2,978 B. A per-part limit under
> the current measure would rank the file's largest part as one of its smallest. Its level-2
> partition accounts for **46.2 %** of the file because `strip_fences` blanks 158,796 B in
> **two** fences, one of them 2,145 lines long.

So the verdict is the middle one of the three the leaf's acceptance admitted: **the masked
mass needs its own treatment, and the treatment is to the MEASURE, not to the surface.** The
surface is correctly classified and its part **unit** is level 2 (forced — it has no `###`).
What is wrong is the **metric**, and repairing it is a different act with a blast radius the
two live `sections` selectors share: `ROADMAP.md` **0.0 %**, `DEVELOPMENT_NOTES.md` **1.3 %**
across 98 sections. Registered as `-4.44`.

**A related asymmetry, found by the same leg and stated rather than left to be discovered:**
`_parts` measures a **collection's** part with `measure()` — raw — and a **singleton's** with
the mask. So `docs/tasks/*.md` parts already count their fenced bytes and `ROADMAP.md`'s
sections do not. One function, two units, no declaration anywhere saying so.

## Consequences

- **The class has 130 parts under this ruling** — 12 surfaces at level 2, `TOOLBOX.md` at 13
  nested parts, one with none. `-4.3b` mints the limits this licenses and records the
  `inapplicable` verdict in the registry; **nothing was minted here**, and no status, ceiling,
  target, milestone or debt baseline moved.
- **`-4.40` inherits a specification, not a refusal.** The nested selector is specified above
  with its three properties and its one honest gap (the class predicate `0091` §(c) needs).
- **`-4.44` is opened** for the fence measure and the collection/singleton asymmetry.
- **This ruling does not clear a target and does not claim to.** `TOOLBOX.md`'s ruled worst
  part is 122,073 B and `DOCTRINE_ENFORCEMENT.md`'s is 54,700 B. Whether any admissible
  derivation reaches those is `-4.3b`'s measurement, and
  [`0066`](0066-a-target-no-admissible-derivation-can-reach.md) is the shape it may find.
- **Honest limit on the addressing leg itself.** It is silent on six surfaces and abstains on
  a seventh, so on half the population the ruling rests on the *forced* branches — no `###`
  to descend into, or no `##` at all. Where both legs are silent and a `###` exists
  (`knowledge-map/FAQ.md`, 27.5 % mass) the verdict is level 2 by the mass leg alone, which
  is the weakest evidence any surface here has. It is named rather than averaged away.
- **Writing the control corrected a claim this record was about to make.** The first draft
  asserted the nested selector's coverage *equals* the level-2 partition's. It **rises**, by
  up to 4.53 pp, and the row that would have published the wrong invariant failed instead —
  the property is one-sided (*never falls*) and is paired with *a split never makes the worst
  part bigger*, which is the one a re-depth is actually for.
