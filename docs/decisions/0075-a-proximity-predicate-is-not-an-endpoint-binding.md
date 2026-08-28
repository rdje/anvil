---
id: a-proximity-predicate-is-not-an-endpoint-binding
title: A proximity predicate is not an endpoint binding — one sentence, published twice, gets two opposite verdicts; the interval class is DECLINED on its own population's number, and the residue is published where a reader meets it
answers:
  - "is there a gate on claims published in decision-record prose"
  - "why is there still no twelfth doctrine after the claim-verification adoption"
  - "how many interval claims are published in ANVIL's decision records"
  - "what is scripts/prose_interval_census.py"
  - "can a lexical predicate tell whether a duration names its endpoints"
  - "what fraction of the claim-verification violations does an interval gate catch"
  - "should claim_leg_census.py be widened to docs/decisions"
  - "what is unenforced about CLAIM_VERIFICATION.md in this repository"
  - "why did the first population count of prose intervals have three defects"
date: 2026-08-16
status: accepted
tags: [claim-verification, measurement, doctrine-policy, honest-limits, gate-quality, extractor-defects]
evidence: "scripts/prose_interval_census.py (the tracked floored producer, 24 rung-R1 --self-test rows); docs/tasks/CLAIM-PROSE-UNMEASURED.md (the owning tree, leaves .0 and .1); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md §(c) (the blindness-ratio test this record applies to a second population, and §(d)'s a-number-from-another-surface); docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md (the seeded defect, its additive correction, and the sentence that named this population unmeasured); docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md (the correct interval the discriminator must stay silent on); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(c) (what a prose predicate is worth here); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (rung R1); DOCTRINE_ENFORCEMENT.md §9 (a gate that cries wolf gets deleted, and the vacuity acceptance test); CLAIM_VERIFICATION.md §3-§4"
reverify: "python3 scripts/prose_interval_census.py --self-test; echo selftest-exit=$?; python3 scripts/prose_interval_census.py; echo census-exit=$?; python3 scripts/prose_interval_census.py --scope sentence; echo sentence-scope-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. READ S0 FIRST IN LEG 1 (TOOLBOX.md section 7). The load-bearing rows are S1/S1b/S1c -- .0 own pattern rebound in-process, proving BOTH halves of the extractor correction live -- S9, where the paragraph scope is silent while the sentence scope FIRES on the same correct claim, and S10/S10b, where list items must not merge. THE POPULATION DRIFTS BY CONSTRUCTION: every new decision record may add intervals, so do NOT pin the claim total; 18 claims across 8 records at 15 sourced and 3 unsourced is a DATED OBSERVATION per 0114. READ THE STABLE CLAIM instead: the SAME SENTENCE at 0073:137 and 0073:183 must still receive OPPOSITE verdicts -- that is the whole argument and it needs no hand-classification. LEG 3 cross-checks the scope ruling and must show a cry-wolf firing on a correct claim, which is why the sentence scope was refused. This record is FALSIFIED the day a predicate silences 0073:183 and fires on 0073:101 while binding an endpoint to its interval rather than to its paragraph. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0075 - `CLAIM-PROSE-UNMEASURED.1`: a proximity predicate is not an endpoint binding

# Context

[`0071`](0071-a-provenance-tag-is-a-self-tick.md) §(c) declined a twelfth doctrine on a
measurement: a narrow gate fires on **4 of 479 (0.8 %)** published claims and is blind to
the **267 (55.7 %)** naming no producer, while a wide one cries wolf on those same 267.
That reasoning is sound **for the population it measured** — the `Verification:` field of
every node in `docs/tasks/`, which `scripts/claim_leg_census.py` reads.

Every violation the adoption then committed landed somewhere else. `CLAIM-PROSE-UNMEASURED.0`
registered three, all inside one session, all in **layer-C prose**, and **none caught by a
mechanism** — each caught by the owner asking whether the claim was stood behind, which is
the *"trust me"* compliance `DOCTRINE_ENFORCEMENT.md` §1 exists to abolish.
[`0073`](0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md)'s own
additive correction names the gap in one sentence: *"This number was prose that looked like
a measurement — a duration, in a narrative clause, of exactly the kind no census sweeps.
That population is unmeasured here."*

`.1` owes a ruling on that population, and owes it **on that population's number**.

# The scope ruling — first, because *"a number in prose"* is unbounded

**In scope:** a DURATION — `<quantity> <time-unit>` — in the tracked body prose of
`docs/decisions/*.md`. Excluded, each for a stated reason: every other number in prose
(counts, percentages, byte sizes — unbounded, and with no discriminator); `docs/tasks/`
(layer B, already owned); fenced code (an example is not a claim); the indefinite-article
form *"a day later"* (idiom far more often than measurement); and ISO dates, which are read
only on the **other** side of the predicate, as endpoints.

**The open question `.0` left is answered here: two instruments, not one widened one.** A
`Verification:` field is *expected* to name a producer, so one that does not is a finding;
decision prose is argument, where most sentences carry no number at all, so the same
predicate over it would measure a different thing under one name.
`feedback_full_factorization` forbids two mechanisms for **one** job, not one mechanism per
job.

# The population — and `.0`'s own figure had THREE independent defects

`.0` published **17 occurrences across 9 of 74** records. Re-derived with a tracked, floored
producer over 5,332 prose blocks: **18 across 8 of 74**. `.0`'s figure reproduces exactly
under `.0`'s own pattern, so the disagreement is the pattern, not the tree — the auditor's
asymmetry (`CLAIM_VERIFICATION.md` §4) discharged by accounting rather than by confidence.

| # | Defect in `.0`'s pattern | Instance | Direction |
|---|---|---|---|
| 1 | no word boundary | `writ`**`ten days`** in `0072:195` — not an interval at all | false **positive** |
| 2 | case-sensitive | sentence-initial `Seven weeks` in `0057:38` | false **negative** |
| 3 | line-wise extraction | `eight`⏎`days` wrapped across `0073:142–143` | false **negative** |

**The three nearly cancel, which is why nothing looked wrong**: one over-count against two
under-counts, published as 17 where the truth is 18. Defect 2 is the sharpest — the missed
member is **the very record `.0`'s own argument rests on** (*"`0057`'s seven weeks is
re-derivable, so a blanket gate cries wolf"*), so the reasoning was right about a member the
instrument could not see. Defect 3 is `BOOK-LINK-TARGETS`' whole-file lesson arriving in a
third extractor: a markdown link's text may wrap, and so may a duration.

**`.0`'s floor could not have caught any of them.** It asserted the known member had hits
before counting, which catches a **dead** extractor — its first run reported `0`, because
`git grep -E` is POSIX ERE where `\b` is not a word boundary — and is silent on a
**miscalibrated** one whose count is right and whose membership is wrong. The producer
minted here therefore carries a **membership floor**: each declared exemplar must contribute
a hit, and the exemplars are swept parameters so the floor is proved live rather than inert
(`--self-test` rows `F4`/`F4b`).

# The discriminator, tested in both directions

*Does the text around an interval name an endpoint a command can resolve* — a commit hash,
an ISO date, a work-unit id, a decision-record reference, or a `git` invocation? One
suffices: a layer-C record carries its own `date:`, so one named endpoint plus the record's
date is two. A **producer path is deliberately not an endpoint**: `scripts/foo.py` earns
leg 1 (*can it be re-derived?*) and says nothing about *when*, and admitting it would score
this population on the neighbouring question — `0071` §(d)'s *a number taken from a surface
other than the one being reported*, avoided in advance.

**Scope is a measurement, not a preference, and the leaf's proposed phrasing loses.** The
acceptance named the predicate over *the sentence*. Under sentence scope the census reports
**13 of 18 unsourced**, and `0057`'s correct *"Seven weeks"* is among them — its endpoint
(`2026-06-24`) sits one sentence back, inside the same paragraph. **A sentence-scoped gate
cries wolf on a correct claim on the day it lands.** Paragraph scope keeps it silent, and the
opposite bound is equally live: `0073`'s Consequences bullets carry no blank line between
them, so a blank-line-only splitter merges four bullets, inherits `UNGATED-PRACTICE-AUDIT.11`
from a **neighbouring** bullet, and reports the seeded defect as `sourced`. Both bounds are
`--self-test` rows (`S9`, `S10`/`S10b`).

At paragraph scope, on 18 claims: **15 sourced · 3 unsourced.** All three firings are in
`0073`.

# Decision

## (a) DECLINED — and this time on THIS population's number

Stated in `CLAIM_VERIFICATION.md` §4's own format:

> **The interval class in layer-C prose is measured at 18 claims across 8 of 74 records, and
> is left UNGATED.** *Re-derived* — `python3 scripts/prose_interval_census.py`, tracked and
> floored on five conditions. *Falsified* — the discriminator is shown silent on a correct
> interval and firing on an unsourced one, and shown to give **one sentence two verdicts**.
> *Durable* — the producer is tracked and carries 24 rung-R1 `--self-test` rows; **nothing
> re-runs it**, which is the same disclosed gap `claim_leg_census.py` carries and is stated
> rather than hidden.

Four numbers decide it, and none of them is the `Verification`-field figure `.1a` used:

1. **Precision at mint is 1 in 3.** Of the three firings, exactly **one** is a real defect —
   `0073:101`, the seeded *"wrong for the eight days nobody could check it."* The other
   **two** are one sentence in `0073:183` — *"one hour of an unfalsifiable claim in a
   decision record is the same defect as eight days of it"* — which asserts **no interval at
   all**; it is a rhetorical comparison, and it is the sentence that **retracts** the defect.
   A gate whose first act is to fire twice on the correction and once on the thing corrected
   is `DOCTRINE_ENFORCEMENT.md` §9's *a gate that cries wolf gets deleted, taking its real
   coverage with it.*

2. **THE MEASUREMENT THAT NEEDS NO JUDGEMENT: one sentence, two verdicts.** That clause is
   published **twice** in `0073` — at line 137 and at line 183 — and the two copies are
   **verbatim**, word for word, once emphasis and line wrapping are normalized (re-derive by
   counting the clause over the whitespace-collapsed file: **2**). The predicate calls
   **137 `sourced`** and **183 `unsourced`**. Nothing
   about the claim differs; what differs is that 137's paragraph happens to mention
   `` `-2.31` `` in an unrelated clause. **A predicate that assigns opposite verdicts to two
   copies of one sentence is not reading a property of the claim — it is reading its
   neighbours.** Every other figure in this record involves classifying prose by hand; this
   one does not, and it is on its own sufficient.

3. **The silences are proximity, not binding — 6 of 15.** Hand-classified, and labelled as
   judgement rather than measurement: `0039:58`, `0047:38`, `0071:167`, `0073:137` (×2) and
   `0074:98` are silenced by a token that is **not that interval's endpoint** — the tree that
   was repaired, the leaf where an event happened, a cross-reference. **40 %** of the silence
   is coincidence. `0055` §(c) already measured what a prose predicate is worth here; this is
   that finding on a second surface.

4. **The class covers 1 of the 3 violations that opened the tree — blind to 66.7 %.** The
   registered violations are an unsourced **interval**, an *"all four … none for the reason
   it was written to fail"* **quantifier over-claim**, and a correction whose evidence sat in
   `.cache/`. Only the first is a duration. This is `0071` §(c)'s decisive test — *compute
   what fraction of its own defect class a gate cannot see* — applied to this population
   instead of borrowed from the other one, and it returns a **worse** ratio than the one that
   declined the twelfth doctrine.

And the disqualifier `0071` §(c) already names, live again: the single true positive is a
**landed layer-C record** that [`0038`](0038-changes-md-position-repair-by-pointer.md) and
[`0031`](0031-ssd-volume-exclusivity.md) forbid rewriting, and which `0073` has already
corrected **additively**. A gate would need a count + SHA-256 pin on the day it landed and
would thereafter only ever watch the future.

**The registry stays at 11.**

## (b) What is minted instead: an instrument, and the class is now VISIBLE rather than gated

`scripts/prose_interval_census.py` is tracked, floored, controlled, and **not** in
`scripts/check_doctrines.sh`. That is the same disposition `claim_leg_census.py`,
`published_constant_census.py` and `measure_km_evidence.py` carry, for the same measured
reason. It converts *"nobody has ever looked at this surface"* into *"this surface reports
18 claims and 3 of them fire, here they are"* — which is strictly less than enforcement and
strictly more than the silence `.0` found.

## (c) The residue is published where a reader MEETS it, not only here

The honest form of *"this rule is not enforced"* is a written, owned statement on the
surface a reader arrives at. Three, each chosen for the question that brings a reader there:

| Surface | The question that brings a reader | What it now says |
|---|---|---|
| `CLAIM_VERIFICATION.md`, inside the local-adoption fence | *"is this standard in force here?"* | the interval class is measured and ungated, with this record's number |
| `DOCTRINE_ENFORCEMENT.md` §9 | *"what does the enforcement NOT cover?"* | a named honest limit beside the others |
| `TOOLBOX.md` §11 | *"what instrument answers this?"* | the producer, its floors and its two live bounds |

Only the fenced local-adoption block of `CLAIM_VERIFICATION.md` is edited; its neutral body
stays byte-identical to the owner-named source, which `.1e` proved with `shasum -a 256`.

# Consequences

- **`0071` §(c)'s test now has two instances and generalizes.** *Before minting a gate,
  compute what fraction of its own defect class it cannot see* held at 55.7 % blindness on
  the `Verification:` population; it holds at 66.7 % here. Two populations, one conclusion,
  and the second was reached by measuring rather than by citing the first — which is the
  whole content of `.1`'s acceptance.
- **The rule that outlives this record: a lexical predicate over prose measures PROXIMITY,
  and proximity is not binding.** The test for any such predicate is cheap and should be run
  first: **find one claim published twice and check that both copies get the same verdict.**
  If they do not, the predicate is reading the neighbourhood, and no amount of vocabulary
  tuning fixes that — the property it needs is not in the text.
- **A count floor cannot catch a miscalibrated extractor.** `.0`'s floor was live, correct
  and green, and it passed a pattern with three defects because it only ever asked *"is the
  result non-zero?"* A **membership** floor — *does each declared exemplar contribute a hit?*
  — catches it, costs one line, and is the fourth zero-from-a-broken-extractor lesson this
  repository has paid for (`.1b`'s `0 of 464`, `.1f`'s greedy capture, `.0`'s POSIX `\b`,
  and now `.0`'s cancelling pair).
- **Honest limit, stated rather than discovered later.** This census sees `<quantity>
  <time-unit>` in tracked `docs/decisions/*.md`. A duration written *"between April and
  June"*, *"since the spring"*, or as a bare *"a while"* is invisible to it, and so is every
  non-duration number in prose — which is the class the two remaining registered violations
  belong to and which stays unmeasured. Nothing re-runs the census.
- **`CLAIM-PROSE-UNMEASURED` closes with its goal met in the negative branch it named**: the
  gap between the standard being adopted and being applied is not closed by a gate, and that
  is now a written, owned, numbered statement instead of silence.
