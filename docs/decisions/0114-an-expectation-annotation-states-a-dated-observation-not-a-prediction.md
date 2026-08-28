---
id: an-expectation-annotation-states-a-dated-observation-not-a-prediction
title: A `reverify:` annotation may pin a command's SHAPE, never a measurement the repository moves — that figure is a **dated observation**, not an `# expect`, and the difference is a speech act rather than a number
answers:
  - "may a reverify annotation say expect 141.8 percent"
  - "how do i write a reverify expectation that cannot go stale"
  - "a reverify runs and exits 0 but its expected number is wrong, is that a defect"
  - "what is the difference between a dated observation and an expectation in a citation"
  - "how many reverify annotations pin a number the repository moves"
  - "why is a fixture row count not the same as a pinned measurement"
  - "may i edit a landed record's reverify annotation when its number moved"
  - "is a stale expectation the same defect as a reverify that crashes"
date: 2026-08-28
status: accepted
tags: [knowledge-map, claim-verification, retrieval, measurement, honest-limits, doctrine-enforcement, rejected-alternatives]
evidence: "docs/tasks/REVERIFY-EXECUTABILITY.md (`.2`, this ruling; `.0`, which separated this severity from `.1`'s and refused to merge them); docs/decisions/0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md (the instance — its annotation, repaired here; its prose measurement untouched); docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md (the precedent shape: three dated points, the figure declared to MOVE, the authoritative producer named); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (a pointer may be repaired in place, additively and non-silently; a claim may not); docs/decisions/0030-durable-closure-evidence-citations.md (the in-repo precedent for replacing a `reverify:` outright, `git show 45cb334`); docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md (a hand-copied live number is stale on arrival); docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md and docs/decisions/0111-a-derivation-states-the-formula-and-a-dated-instantiation.md (the two predicates over prose this repository has REFUSED to gate, and the cry-wolf measurements behind them); scripts/reverify_expectation_census.py (the population producer and its 8-row self-test)"
reverify: "python3 scripts/reverify_expectation_census.py   # the population and the verified sub-partition, emitted rather than tallied. THE FIGURES MOVE AND ARE DATED OBSERVATIONS, WITH THIS RECORD'S OWN OBSERVER EFFECT STATED IN ADVANCE rather than left to falsify it on the first re-run (0056's precedent): on 2026-08-28, THE POPULATION IS BEING REPAIRED AND THEREFORE FALLS BY DESIGN, so it is a TRAJECTORY of dated points and not a figure to pin — this record's own rule, applied to this record: 11 of 158 when it landed, 9 after REVERIFY-EXECUTABILITY.5a corrected the predicate, 2 after .5b repaired seven cards, and 0 once .5c landed — the class is EMPTY. WHAT IS STABLE is that the five buckets sum to the field count, that the VERIFIED table floors on an entry the predicate no longer flags, and that UNFLAGGED never means the command runs. The AMENDMENT section below records what each step changed. It read 12 of 157 before the repair and 11 of 157 after it: THIS RECORD IS ITSELF A FACT CARD WITH A REVERIFY, so it adds exactly 1 to the denominator and 0 to the class, which is the correct outcome and not merely a tolerated one. THE STABLE CLAIMS ARE THE ONES NAMED ABOVE, never the population; a re-run printing a larger DENOMINATOR is growth, not drift. Then: python3 scripts/reverify_expectation_census.py --self-test   # 8 rows. Read S5 and S7, not S3: S3 alone is equally satisfied by a classifier that flags every annotation with a digit in it, while S5 requires a FIXTURE ROW COUNT to stay OUT of the class — the exclusion that takes the population from 62 to 11 — and S7 requires the VERIFIED table to FLOOR when it names a card the predicate no longer flags, so the table that records other records' staleness cannot go stale itself."
---

# 0114 — `REVERIFY-EXECUTABILITY.2`: the annotation was not wrong, it was in the wrong tense

## Context

`REVERIFY-EXECUTABILITY.0` registered two severities and refused to merge them. `.1` owned the
first: a `reverify:` that **crashes** — it names a path a retirement deleted, and the reader gets
a `127` or a traceback. This record owns the second, and the difference is not one of degree.

[`0099`](0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md)'s producer **runs**. It
exits `0`. It prints the authoritative figure. Its annotation says:

> `# expect a TIER-1 READ BUDGET line reading 141.8 % (371,793 B against 262,144 B) … TOOLBOX.md
> at 83.4 % of the budget and DOCTRINE_ENFORCEMENT.md at 30.9 %, and 3 READ-PATH BREACHES`

Run it on `2026-08-28` and it reads **71.9 % (188,459 B)**, **32.6 %**, **10.7 %**, and **2**.
Five figures, all moved, and **nothing is broken**: the fall is the repair `0099` *prompted*,
landing. A reader who follows the citation is therefore handed the one thing a re-derivation
exists to prevent — **they cannot tell "the repair worked" from "something broke"**, and the
annotation actively argues for the second reading. That is worse than `.1`'s crash, which at
least is unambiguous.

## (a) The ruling: an annotation pins the SHAPE, and a measurement is a dated observation

> **A `reverify:` annotation may pin the command's *shape* and its *structural* claims — which
> lines appear, which floors fire, which members are in or out of a set, what the exit code is.
> A *measurement the repository moves* may not be written as an expectation. It is written as a
> **dated observation** naming the authoritative producer:**
>
> `# on <date> this read <figure>; the figure MOVES — run <producer> for the authoritative value`

**The defect is the speech act, not the number.** `# expect X` is a **prediction about a future
run**; `# on 2026-08-20 this read X` is a **record of a past one**. The words are nearly the
same and the failure modes are opposite: a prediction goes stale the moment the world moves,
and an observation about a named date cannot go stale at all. This is why the answer is a
**general rule and not a case-by-case edit** — the flaw is in the form, so every annotation
written in the predictive tense over a moving quantity has it, whether or not its number
happens to be right today.

`0049`'s already-repaired annotation is the shape, and it was arrived at independently before
this rule was written, which is the strongest evidence the rule is descriptive rather than
invented: it names **three** dated points, says in capitals that the figure **MOVES AND IS NOT
PINNED HERE**, and points at the producer that is authoritative *"so this command and that leg
cannot disagree."*

## (b) What may be repaired, and what may not

Under [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md) the `reverify:` field is a
**retrieval pointer**, repairable in place provided the repair is additive and non-silent; the
record's **claims** are not. So `0099`'s annotation is rewritten and **`0099`'s prose is
untouched** — its `2026-08-20` measurement of 141.8 % stays exactly as written, because it was
true on that date and a dated measurement is not made false by the world moving. The repaired
annotation *keeps* those numbers; it re-labels them as the observation they always were and
adds the second dated point beside them.

The field is replaced outright rather than appended to, on the in-repo precedent
[`0030`](0030-durable-closure-evidence-citations.md) set at `45cb334`, and it names its own
amendment inside itself — which is what discharges the non-silence.

## (c) The population, measured — because one instance is an anecdote

`scripts/reverify_expectation_census.py`. Three legs, each necessary:

1. the annotation exists (a `#` region after the command);
2. it contains a **moving literal** — a decimal percentage, a comma-grouped integer, or a byte
   figure;
3. it neither carries an **ISO date** nor **disclaims** the figure.

| Bucket | `2026-08-28`, with `0099` repaired **and this record landed** |
| --- | ---: |
| `PINNED_MOVING` | **11** |
| `DATED_OR_DISCLAIMED` | 17 |
| `NO_MOVING_LITERAL` | 62 |
| `NO_NUMBER` | 7 |
| `NO_ANNOTATION` | 61 |
| total fields carrying a `reverify:` | 158 |

**Leg 2 is what makes this usable, and it was not obvious.** Drop it — count *any* number in an
annotation — and the population is **62**, most of it `# expect 7 rows / 0 failed`: a **fixture
row count**, which moves only when somebody edits the fixture and is *correctly* not this class.
Row `S5` of the self-test pins that exclusion.

**Leg 3 was too narrow on its first draft and three compliant records paid for it.** A two-pattern
disclaimer test flagged `0070`, `0074` and `0063`, each of which already says so in its own
words — *"THE FIELD SIZES DRIFT BY CONSTRUCTION — so do not pin them"*, *"DO NOT PIN THE
DENOMINATORS"*, *"READ THE PROSE COUNT WITH ITS OBSERVER EFFECT"*. They were not defects; the
predicate could not hear them. Widening it moved all three out.

## (d) The census reports a POPULATION AT RISK, never a defect list — and that limit is load-bearing

Whether a pinned figure is **wrong today** is decided by **running that command**, which is
`REVERIFY-EXECUTABILITY.3`'s open question and is not attempted here. So the census reports the
annotations whose *shape* makes the failure possible, plus a **declared table** of the instances
a human has since verified by running that one command, each with the command that decided it:

| Verdict | Card | What decided it |
| --- | --- | --- |
| `STALE` | `0090` | pins 300 sections / `dated_heading` 279 / 1,044,254 B / 74.8 %; on `2026-08-28` `development_notes_residue_probe.py` disagreed on **all four**, and the figures it prints keep moving — run it |
| `STALE` | `0092` | pins *"static preamble is 718 B (≤ 1536 B)"*; on `2026-08-28` `check_memory_architecture.sh` reported a **different figure against a different budget** — run it |
| `STALE` | `0094` | pins 279 B and a 278 B high-water; on `2026-08-28` the same check reported a **smaller file against a larger high-water** — run it |
| `CURRENT` | `0091` | pins 10 sections / 338,211 B; on `2026-08-28` the producer still read **exactly that** — non-conforming in **shape**, wrong in **nothing** |

Seven remain unverified and **are not asserted to be defective**. `0091` is the row that matters
most: it proves the class is about form rather than falsity, and it is why the census prints
`CURRENT` beside `STALE` instead of quietly omitting it.

**The table that records other records' staleness is floored against going stale itself, and it
restates none of the producers' current numbers.** Each entry names what the *card* pins — static
text, which cannot move — the producer that decides it, and a **dated** verdict. A table that
repeated the producer's output would be this record's own defect, one level up. An entry naming a
card the predicate no longer flags is a hard failure (`S7`), so a repair that moves a card out of
the class cannot leave a verdict about it behind.

## (e) Not a gate, and that is decided rather than pending

The predicate reads **prose inside a comment**, which is exactly the surface
`DOCTRINE_ENFORCEMENT.md` §9 records as the registry's blind spot and the two places this
repository has already refused one: [`0075`](0075-a-proximity-predicate-is-not-an-endpoint-binding.md)
declined a gate at 3 fires / 1 real, and [`0111`](0111-a-derivation-states-the-formula-and-a-dated-instantiation.md)
at 6 fires / 0 real. This one measures better than both — **11 fires, 3 confirmed real and 1
confirmed false at the four checked** — and it is still refused, for a reason that is not about
the ratio: **the check cannot decide its own subject.** A pinned figure is a defect only if it
disagrees with what the command prints, and computing that means executing the corpus, which
`DOCTRINE_ENFORCEMENT.md` §4(3)/(4) forbids a check to do — several of these commands build
corpora and write files. A gate that fires on *shape* would block a record whose numbers are
right, which is `0091`.

## Amendment — `2026-08-28`, `REVERIFY-EXECUTABILITY.5a`: the population is **9**, not 11, and the leg widened a third time

**Recorded additively, not absorbed** (`REVERIFY-EXECUTABILITY`'s own acceptance criterion, and
[`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)'s dated-amendment shape). Everything
above stands as written on the day it was written; this section says what changed and why.

**What moved.** §(c)'s table says `PINNED_MOVING` **11**. It is now **9**, and
`DATED_OR_DISCLAIMED` is **19** rather than 17. Nothing in the repository was repaired to achieve
that: **the predicate was wrong about two records**, and both had said so in capitals.

| Card | What its annotation already said |
| --- | --- |
| [`0064`](0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md) | *"THE STABLE CLAIMS ARE THE RATIO AND THE ORDERING … **never the last byte of the headroom**"* |
| [`0105`](0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md) | *"THE STABLE CLAIMS ARE THE DIRECTIONS AND THE FLOORS, **never the exact counts**"* |

Both are the **conforming** form this record defines — they name what is stable and disclaim what
is not — in an idiom leg 3 had not been taught. `S9` pins the widening on a **constructed
fixture**, so a later edit to either card cannot invalidate the row.

**Why this is worth a section rather than a silent regex edit.** §(c) already recorded one such
widening, and this is the **second**: five records in total — `0063`, `0070`, `0074`, `0064`,
`0105` — have now been accused by this predicate of a defect they had explicitly avoided. The
generalisation is sharper than *"the regex was short"*:

> **A predicate over prose is calibrated by READING ITS FIRES, and any ratio computed before that
> reading is a ratio about the predicate's own vocabulary rather than about the repository.**

Which is also why the refusal in §(e) is *strengthened* rather than weakened by the improved
number: a class whose boundary has moved twice under inspection is not a class a gate should be
blocking commits on.

**What did not change.** The ruling in §(a), the repair of `0099`, the four verified verdicts in
§(d), and the exclusion argument in §(c) are untouched — the two records that left were
`UNVERIFIED`, so the verified partition is now **3 STALE / 1 CURRENT / 5 unverified**. Re-derive
all of it with the `reverify:` above.

### `2026-08-28`, `REVERIFY-EXECUTABILITY.5b` — **9 → 2**, and the floor that guards this record's own table fired

Seven cards were repaired to the form §(a) defines: `0066`, `0090`, `0091`, `0093`,
`a-clean-residual-only-covers-its-own-universe`,
`an-atomic-reduction-can-raise-the-axis-nobody-was-shrinking`, `gate-frequency-is-not-evidence`.
Only `0092` and `0094` remain, and `.5c` owns them — for a reason that is a **finding rather than
a leftover**, recorded below.

Three things are worth keeping from the repairs themselves:

- **`0091` was repaired while its numbers were still correct** — `10 / 338,211 B / 162`, identical
  to the day it landed. That is §(a) applied honestly: the class is a **form**, and a figure that
  happens to be right today is still a prediction about tomorrow.
- **`0093` had a *structural* claim falsified, not merely a figure.** It said CODEBASE_ANALYSIS.md
  was *"the **only** INVERTED row"*; there are now two, MEMORY_ARCHITECTURE.md having joined it
  marginally at a 48 B fence. The word *only* was itself a dated observation, and the repair says so
  rather than re-wording it away.
- **`gate-frequency-is-not-evidence` showed the sharpest form of the class: a *sliding window*.**
  Its command is `git log -40 -- MEMORY.md`, so its answer moves with **every commit that touches
  the file** while its text never changes. The band it describes sat *"just under the 6144 B cap"*;
  it reads **238–405 B** today, because `0051` deleted the derived fields. The command cannot
  reproduce the sentence it was written to support without a reader also reading `0051`.

**And the S7 floor fired, on this record's own instrument.** Repairing `0090` and `0091` left the
`VERIFIED` table naming two cards the predicate no longer flags, and the census refused to run
until they were removed. That is the anti-staleness leg working — the alternative is a table of
verdicts about cards that have left the class, which is this record's defect one level up.

### `2026-08-28`, `REVERIFY-EXECUTABILITY.5c` — **2 → 0**, and the corollary the ruling was missing

`0092` and `0094` were the last two, and they were split out of `.5b` because their defect is not
a stale figure. Each set an environment override to make a check **fail on purpose**, and each
override was chosen **relative to a live quantity**. Measured `2026-08-28`, before any repair:

| Leg | Annotation says | Actually |
| --- | --- | --- |
| `MEMORY_POINTER_PREAMBLE_BUDGET=512` | exit `1` | exit **`0`** — the preamble shrank past 512 |
| `MEMORY_POINTER_HIGH_WATER=278` | exit `1` | exit **`0`** — `MEMORY.md` shrank past 278 |
| `MEMORY_POINTER_FIELD_FORBIDDEN=LIVE-DOCUMENT` | exit `1`, 2 fields | exit **`0`**, **0** fields — the string left the file when `next_action` changed |
| `sed '1,2d'` over the six bootstrap pointers | *"one digest, six times"* | **two** digests — `.cursorrules` and `.windsurfrules` carry no title line, so the recipe **empties them** |

**The corollary this record was missing:**

> **A demonstration value chosen relative to a live quantity is a PIN IN DISGUISE.** `278` is not
> a constant; it is *"one byte under the file's size on the day I wrote this"*. It fails on the
> same schedule as any other pinned measurement — and it fails **worse**, because the leg stops
> firing **silently**: the command exits `0`, the annotation says `1`, and a reader who trusts the
> annotation concludes the **check** is broken while a reader who does not read exit codes believes
> a demonstration happened.
>
> **So the repair is not a fresher constant — it is to DERIVE the value at run time.** One byte
> under the *measured* size; the work-unit id *read out of* the file; the check's own
> `pointer_body` extractor instead of a hand-rolled `sed`. A fresher constant fails again on the
> same schedule; a derivation cannot.

The fourth row is worth its own sentence: `MEMORY-ARCH` **reports the six bodies byte-identical and
passes**, so the tree was right and the *recipe* was wrong. A re-derivation that disagrees with a
green gate is the one shape a reader is least likely to suspect.

**And a second class was found while repairing these, which is `. 6`'s and not this record's.**
A `reverify:` is **one line**, so a `#` runs to the end of it: every command written *after* the
first comment is **inert when the field is pasted**. Both repaired fields therefore put every leg
**before** the comment. Measured across the corpus, **53 of 158** fields carry an explicit
*"Then `<command>`"* inside their comment region. **[Corrected at `.7`: 49. See the amendment
below.]**

**Trajectory closed:** `PINNED_MOVING` **11 → 9 → 2 → 0**, and the `VERIFIED` table is empty
because every card it named has left the class.

### `2026-08-28`, `REVERIFY-EXECUTABILITY.7` — **the census's own comment rule was wrong**, and `.5c`'s `53` should read `49`

Asked on challenge whether this record's findings still stood, and two did not.

**The root cause is one bug that both censuses had separately.** Each answered *"where does this
field's trailing comment begin?"* with `split("#", 1)` — the first `#` anywhere in the line. **That
is not the shell's rule.** A `#` inside quotes, inside a `sed` script, or after a backslash is not
a comment. Measured: the naive split disagrees with `bash` on **8 of 158** fields — 4 where it
invents a comment region that does not exist, and 4 where it puts the boundary in the wrong place.

It is now owned once, by `scripts/reverify_field.py`, which all three instruments import. **Its
`--self-test` validates the model against `bash` itself**: every row appends a sentinel and requires
the model's verdict to match whether `bash` actually executed it. A comment model checked only
against the intuition that produced it is §6.1's self-tick — and two of those rows went red on the
first run, both because a **hand-counted column index** was off by one while `bash` and the model
agreed with each other.

**What moved, and what did not:**

| Claim | Published | Corrected | Why |
| --- | ---: | ---: | --- |
| §(c) `PINNED_MOVING` (this record's headline) | 0 | **0** | unaffected — all four re-classified cards move into `NO_ANNOTATION`, and none was ever flagged |
| §(c) `NO_MOVING_LITERAL` / `DATED_OR_DISCLAIMED` / `NO_ANNOTATION` | 62 / 28 / 61 | **60 / 26 / 65** | the comment-region fix |
| `.5c`'s inert-leg count, STRICT | 53 | **49** | the comment rule, **and** it was measured before `.5c`'s own two repairs landed in the same commit |
| `.5c`'s inert-leg count, LOOSE | 77 | **72** | same |
| `.1`'s paste-fidelity headline | 30 | **26** | four `WRAPPER` hits had their escape inside the trailing **comment** — prose quoting a command, which the shell never parses |

**The sub-bucket row is the one to read.** The headline was right throughout, so nothing this record
decided rested on the defect — which is exactly `REVERIFY-EXECUTABILITY.0`'s recorded shape, *a
wrong sub-tally under a right headline is invisible*, arriving for the second time in this tree.

**And the failure that produced `53` is not a measurement error but a process one:** it had **no
tracked producer**, in the tree whose own acceptance criterion forbids publishing a claim a reader
cannot re-run. The rule was not weak; it was enforced by nothing but attention, at the end of a long
batch. `scripts/reverify_inert_leg_census.py` now carries the figure, and its `S1` row proves the
mechanism with `bash` rather than asserting it.

**Nothing above this section is rewritten.** §(c)'s table and both earlier amendments stand as
written on the day they were written; this section says what a re-run reads today.

## Explicit non-licenses

1. **Not a licence to edit a record's prose.** Only the `reverify:` annotation. `0099`'s
   `2026-08-20` measurement stands verbatim (`MEMORY_ARCHITECTURE.md` §10, `0039` non-license 1).
2. **Not a licence to delete the numbers.** The repair *re-labels* them and adds a second dated
   point; a repair that dropped the old figure would destroy the very comparison that makes the
   movement legible.
3. **Not a licence to resurrect the static path predicate** refuted at `REVERIFY-EXECUTABILITY.0`.
4. **Not a claim that the 7 unverified annotations are stale.** They are unmeasured, and saying so
   is the honest report.
5. **Does not answer `.3`.** Whether anything should *watch* this class is still open, and this
   record's instrument is deliberately not a candidate: it measures shape, and the class is
   defined by disagreement.

## Consequences

- `0099`'s annotation is repaired; `REVERIFY-EXECUTABILITY.5` owns the three verified-stale and
  the seven unverified instances, with the census as its runnable worklist.
- The rule that outlives the slice: **a citation that predicts is a citation that will be wrong;
  date it and it never can be.**
