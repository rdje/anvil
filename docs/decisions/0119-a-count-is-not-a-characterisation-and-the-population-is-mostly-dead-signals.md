---
id: a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals
title: A count is not a characterisation — **71.7 %** of ANVIL's `UNUSEDSIGNAL` warnings are signals nothing reads, and narrowing addresses **5.5 %**
answers:
  - "what are anvil's UNUSEDSIGNAL warnings actually made of"
  - "is the sole-Slice narrowing case the majority"
  - "how much would the retired narrowing pass have fixed"
  - "why was the 909 warning count wrong"
  - "how many construction strategies does anvil have"
  - "is graph-first a real construction strategy"
  - "do 0118's five categories partition the warning population"
  - "what should the unused-bits ruling choose between"
  - "does rule 18 mean every emitted wire is referenced"
date: 2026-08-30
status: accepted
tags: [decision, emission, downstream-lint, verilator, measurement, claim-verification, ir]
evidence: scripts/unused_bits_census.py (the producer, with 23 self-test rows and an oracle floor); docs/toolbox/unused-bits-census.md (its record); docs/tasks/UNUSED-BITS-OF-SIGNAL.md (`.1` this measurement, `.2` the ruling it feeds, `.3` the class it opened); docs/decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md (the record this one corrects additively, per 0056)
reverify: "grep -qF 'ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst =>' src/gen/module.rs && test -x scripts/unused_bits_census.py && grep -qF 'Deprecated alias for `Interleaved`' src/config.rs   # THE TWO STRUCTURAL LEGS OF THIS RECORD, and nothing else -- both assert, neither prints, and the line exits 1 if either moves. Leg 1 is the correction that matters most: `graph-first` and `interleaved` are ONE match arm, so a four-column strategy table has THREE independent columns. Leg 3 is its declaration. Leg 2 asserts the producer is present and executable, because every OTHER number in this record is that producer's output and a record whose producer is gone is a claim nobody can re-run. THE POPULATION FIGURES ARE DELIBERATELY NOT HERE, exactly as 0118 excluded its strategy table and for the same reason: re-deriving them GENERATES A CORPUS and SHELLS OUT TO VERILATOR, so they are `writes` plus an unvendored tool dependency and sit in the ineligible half 0117 measures. Their command is one line and it is in the ## Re-derivation section. DATED OBSERVATION per 0114, 2026-08-30, verilator 5.046, seed 7: at count 40 on the default interleaved strategy, 837 warnings over 40 files (36 warned), 39032 signals declared -- 600 read NOWHERE (71.7 %) and 237 read only in part (28.3 %); of all 837, the sole-Slice[hi:0] shape is 71 (8.5 %) and the shape-AND-identity intersection is 46 (5.5 %). THE STABLE CLAIM IS THE ORDERING, NOT THE COUNTS: dead > sole_slice_offset > sole_slice_lsb, on every strategy measured. If that ordering ever inverts, this record is to be revisited rather than trusted. [CORROBORATED 2026-08-30 at .1a: the ordering holds at seeds 1, 42 and 999 as well as 7, with the rewritable fraction in a 4.9-5.5 % band, and at the arithmetic-heavy preset (74.5 % read nowhere). The instrument FLOORS at three of the four curated presets, so KNOBS are the binding limit rather than seeds. Every disagreement measured is missed-only, which makes every figure here a LOWER BOUND.]"
---

# 0119 — A count is not a characterisation, and the population is mostly dead signals

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `UNUSED-BITS-OF-SIGNAL.1`
- Corrects, additively and non-silently per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md):
  [`0118`](0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md)

## Context

[`0118`](0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md) retired an orphaned
branch's narrowing pass and registered the live problem it had attacked. It measured a
**count** — 909 `UNUSEDSIGNAL` warnings over 40 default modules — and then reasoned about the
treatment space from it: four algebraic identities, five categories a rewrite cannot close,
three root-cause options A/B/C. Every one of those is a statement about **narrowing**.

`UNUSED-BITS-OF-SIGNAL.1` exists because a count cannot tell you whether narrowing is the
treatment. It is answered here by [`scripts/unused_bits_census.py`](../toolbox/unused-bits-census.md),
whose parse is checked against verilator itself on every file before a number is published.

## The measurement

`2026-08-30`, verilator 5.046, seed 7, default knobs, `--strategies all --count 20` and
`--count 40 --strategies interleaved`.

| corpus | warnings | read **nowhere** | read in **part** | sole `Slice[hi:0]` | rewritable **today** |
| --- | --- | --- | --- | --- | --- |
| `interleaved`, n=40 | 837 | 600 (71.7 %) | 237 (28.3 %) | 71 (8.5 %) | **46 (5.5 %)** |
| `sequential`, n=20 | 477 | 316 (66.2 %) | 161 (33.8 %) | 42 (8.8 %) | 22 (4.6 %) |
| `shuffled`, n=20 | 385 | 255 (66.2 %) | 130 (33.8 %) | 26 (6.8 %) | 20 (5.2 %) |
| `interleaved`, n=20 | 404 | 285 (70.5 %) | 119 (29.5 %) | 38 (9.4 %) | 21 (5.2 %) |

*"Rewritable today"* is the intersection `0118`'s own text implies but never takes: a sole
`Slice[hi:0]` consumer **and** an op its identity table covers exactly. Identity availability
is keyed by op alone and consumer shape by the readers alone; neither is sufficient, and the
census reports the cross-tab because that is the number a ruling needs.

The rest of the narrowing population, at n=40: **153 (18.3 %)** have a sole consumer
`Slice[hi:lo]` with `lo > 0` — so bits *below* `lo` are dead too and a `[hi:0]` rewrite does
not reach them — and **13 (1.6 %)** have several select consumers.

> **[CORROBORATED `2026-08-30` AT `.1a`, ADDITIVELY PER `0056` — the table above was one
> seed, and a seed sweep never leaves the knob corner.**
> **Seed axis, `--count 40` on the default strategy:** seed 1 → 856 warnings, 570 (66.6 %)
> read nowhere, 47 (5.5 %) rewritable; seed 42 → 1015, 685 (67.5 %), 50 (4.9 %); seed 999 →
> 776, 524 (67.5 %), 39 (5.0 %). **The ordering this record stakes its stability on —
> `dead > sole_slice_offset > sole_slice_lsb` — holds on all four**, and the rewritable
> fraction sits in a **4.9–5.5 %** band. Nothing here moves a conclusion; it removes the
> objection that they rest on one corpus.
> **Knob axis, the four curated presets at `--count 20`:** `arithmetic-heavy` runs and
> *strengthens* the finding (**74.5 %** read nowhere, **5.3 %** rewritable);
> `structured-emission-max`, `deep-hierarchy` and `sv2023-upopts` each trip the oracle floor
> at exit `2` and publish nothing. **Three of four refusing is the instrument working** — a
> census without the oracle would have printed a number for each — and it makes **knobs**
> the binding limit rather than seeds, which the toolbox record now says and previously did
> not.
> **Every disagreement measured, here and at `.1`, is `missed`-only:** the parse credits a
> read verilator finds none for, so where it is wrong the census **under-counts** and cannot
> invent a warning. Every figure in this record is therefore a **lower bound**. The floor now
> names the direction it saw, and `--self-test` constructs one of each so the claim is not
> an assumption.]

## Decision

**Three findings, in descending order of what they change.**

### (1) The population is dominated by a class narrowing does not touch — 71.7 %

Verilator emits **two** `UNUSEDSIGNAL` messages: `Signal is not used: 'x'` for a signal read
**nowhere**, and `Bits of signal are not used: 'x'[…]` for one read only in part. `0118`
adds them together. Narrowing — its four identities, its five categories, its options B and
C — is the treatment for the **second** only. A signal with no reader at all does not want a
smaller width; it wants not to be emitted.

So the honest reading of the ruling `.2` owes is not *"which of A/B/C"*. It is: **the
best-case narrowing outcome addresses 28.3 % of the population, and the pass the retired
branch actually wrote addresses 5.5 %.** The dominant class has no owner and no option
letter, which is why it gets its own leaf (`UNUSED-BITS-OF-SIGNAL.3`) rather than a sentence
here.

### (2) `0118`'s counts are inflated by a counting rule, and every cell moves by the same amount

`0118`'s table reads `513 / 421 / 440 / 440` and its headline reads `909`. The measured
figures are `477 / 385 / 404 / 404` and `837`. **Each cell is over by exactly `2 ×
files-with-warnings`** — `2 × 18 = 36` per strategy at n=20, `2 × 36 = 72` at n=40 — because
`grep -c UNUSEDSIGNAL` counts the two trailer lines verilator prints per warned file
(`… For warning description see …UNUSEDSIGNAL?v=5.046` and `… Use "/* verilator lint_off
UNUSEDSIGNAL */" …`) as warnings. Re-derived directly: over the n=40 corpus,
`grep -c UNUSEDSIGNAL` returns **909** and `grep -c '^%Warning-UNUSEDSIGNAL'` returns
**837**, with **36** warned files.

**The ruling `0118` made is untouched by this** — an 8.6 % over-count does not move `0`
against `477` — and that is the point of stating it rather than quietly re-measuring: the
*grounds* are categorical and the *counts* were not load-bearing. What it costs is the
counts' usability as a baseline, which is exactly what `.1` needed them for. The census now
states its counting rule in the report and refuses any `UNUSEDSIGNAL` line it cannot parse.

### (3) There are **three** construction strategies, not four, and `0118`'s ground (a) is sharper than it says

`graph-first` is a **deprecated alias for `interleaved`**: one match arm in
`src/gen/module.rs`, declared in `src/config.rs`, documented in
`book/src/construction-strategies.md`. Its 20 emitted `.sv` files at seed 7 are
**byte-identical** to `interleaved`'s — only `manifest.json` differs, because it records the
strategy name. So `0118`'s four-column table has **three independent columns**, and the
identical `440 / 440` pair that reads as corroboration is one corpus measured twice.

This **strengthens** ground (a) while correcting its wording. `0118` says the branch's
`graph-first`-only asymmetry *"does not reproduce"*, which invites the reading that the
generator drifted. What actually happened is sharper: the `GraphFirst` implementation the
branch measured — a speculative pool grown before drive-roots were picked — was **retired
for producing 13–27 % orphan gates per module**, a Rule 18 violation. The branch scoped its
entire pass to a strategy this repository deleted. A premise cannot be re-measured against
an implementation that no longer exists, and that is a stronger ground than a failed
reproduction.

**It also explains the shape of finding (1).** The retired `graph-first` produced *orphans*;
today's dominant warning class is *signals nothing reads*. Whether those are the same
phenomenon surviving the retirement, or a different one, is `.3`'s question — this record
does not assert it.

### (4) The five categories are not a partition, and the census refuses to pretend otherwise

`UNUSED-BITS-OF-SIGNAL`'s acceptance criterion asks *"which of `0118`'s five categories each
[warning] falls under"*, which presumes a partition. There is none, and the reason is
structural rather than a gap in the measurement:

- **cat 5 (mixed Slice / non-Slice consumers)** describes signals that are **never warned** —
  one full-width reader marks every bit used. It cannot appear in a census of warnings.
- **cat 1 (multi-hop cascades)** is a property of the **fixpoint**, not of any warning.
  Reported instead as an opportunity count: **111** operands at n=40 whose only reader is a
  warned signal.
- **cats 2 / 3 / 4** sit on the **driver** side. They do not stop the warned signal being
  narrowed; they stop the narrowing propagating into its operands. Measured at n=40:
  `Mul` cross-product carry **43**, partial-inclusion `Concat` **20**, variable shift
  amount **3**.

The criterion is **not** rewritten — `0041` non-license 1 leaves an owner-facing acceptance
where it is, and `0056` makes a correction additive. What is recorded is that the criterion
is unsatisfiable as literally worded, and what was delivered in its place.

## Consequences

- `UNUSED-BITS-OF-SIGNAL.2` (the A/B/C ruling) inherits a **different population** than
  `0118` framed. Option C (per-bit liveness) was already the only one the five categories do
  not bound; it is now also the only one whose reach is not capped at 28.3 %.
- `UNUSED-BITS-OF-SIGNAL.3` is opened for the dead-signal class, which no option letter
  covers.
- **A caution that outlives this tree, and the reason the census exists in the shape it
  does:** `0118`'s numbers were produced by a shell one-liner run once, and three separate
  properties of them were wrong — the counting rule, the column independence, and the
  implicit claim that one number described one phenomenon. None was visible in the number.
  The repair is not care; it is a **producer with a floor** — here, a parse that must agree
  with verilator on every file before any figure is printed, and an empty or silent corpus
  that exits `2` rather than reporting a clean bill of health.

## Re-derivation

```bash
python3 scripts/unused_bits_census.py --seed 7 --count 40 --strategies interleaved
python3 scripts/unused_bits_census.py --seed 7 --count 20 --strategies all
python3 scripts/unused_bits_census.py --self-test            # 23 rows

# finding (2), directly, over the corpus the census leaves under .cache/scratch/
cd .cache/scratch/unused_bits_census/interleaved_s7_n40
for f in *.sv; do verilator --lint-only -Wall -Wno-fatal "$f"; done 2>&1 \
  | grep -c UNUSEDSIGNAL              # 909 — 0118's rule
# ...and the same output through: grep -c '^%Warning-UNUSEDSIGNAL'   # 837

# finding (3)
diff -rq .cache/scratch/unused_bits_census/interleaved_s7_n20 \
         .cache/scratch/unused_bits_census/graph-first_s7_n20   # manifest.json only
```
