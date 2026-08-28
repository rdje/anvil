---
id: an-allowance-is-measured-on-the-dimension-its-ceiling-bounds
title: An allowance is measured on the DIMENSION ITS CEILING BOUNDS, and a percentile below its estimator's sample floor is a MAXIMUM — two ways a faithfully-quoted number stops measuring the thing it is compared against
answers:
  - "what dimension must a transition debt's owned allowance be measured on"
  - "why did docs/evidence/ report +ALLOW OVER with a drift of zero"
  - "how few samples make a p90 meaningless in this repository"
  - "what is the p90 sample floor and where does it come from"
  - "why is a p90 over a young surface not the largest normal update"
  - "may a per-part ceiling be compared against a collection-level quantum"
  - "what does `p90=MAX by construction` mean in --update-profile"
  - "how do you tell a repair that changes a verdict from fitting a number to a verdict"
date: 2026-08-18
status: accepted
tags: [live-document-containment, transition-debt, measurement, estimator, honest-limits, instrument-repair]
evidence: "scripts/live_doc_inventory.py — _percentile (the nearest-rank estimator), the new _percentile_floor beside it, update_profile's p90_sample_floor / p90_degenerate fields, and _debt_row's +ALLOW verdict; docs/live-doc-registry.json (the docs/evidence/ transition-debt record, repaired here); a git worktree at 5d92644 (the pinning commit) re-running --update-profile; the per-revision blob sizes of the three banked digests under docs/evidence/."
reverify: "python3 -c 'import sys;sys.path.insert(0,sys.argv[1]);import live_doc_inventory as L;print(L._percentile_floor(0.9));print([(n, L._percentile(list(range(1,n+1)),0.9)==n) for n in range(1,13)])' scripts; echo floor-exit=$?; python3 scripts/live_doc_inventory.py --update-profile; echo profile-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. LEG 1 ALSO HAD TO BE REWRITTEN rather than moved: it was held as python3 -c plus escaped double quotes, .1 defect, which made this field exit 2 at bash parse -- one of the five .6c1 measured as never becoming a command, and one of the .4 overlap this repair discharges in both sets at once. Strings now arrive through argv. LEG 1 expects 10, then True for every n below 10 and False from n=10 -- the floor is a property of THIS estimator, re-derived by search rather than quoted. LEG 2 expects the legend naming the surfaces BELOW THE p90 SAMPLE FLOOR, split into MARKED and those with no measurement at all; those counts are DATED OBSERVATIONS per 0114 and move with the registry. LEG 3 expects exit 0 and ZERO records reading allowance OVER. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0085 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.46a`: two ways a correctly-quoted number stops measuring anything

## Context

[`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md) noted in passing
that the `per_part` dimension *"has no per-part quantum to read: `--update-profile` walks
`git log --raw`, which sizes a FILE"*. [`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
then found the consequence while ruling something else: `docs/evidence/` reported the doctrine's
*"current baseline plus owned allowance must fit below the ceiling"* clause as **`OVER`** with a
**drift of zero** — nothing had grown, and there was nothing to ratchet.

The number was not mis-transcribed. It was quoted faithfully from the instrument and had stopped
measuring the thing it was being compared against, in **two independent ways**.

## Decision

### (a) An allowance is measured on the dimension its ceiling bounds

`docs/evidence/` declared `allowance_bytes: 11861` — the **collection's** p90 net byte delta —
against a per-part ceiling of **8,192 B** that bounds **one banked digest**. `2,960 + 11,861 =
14,821` reads `OVER`, and **would read `OVER` at an actual of zero**. That is the proof, and it
is the general test: *an allowance clause that fails at an actual of zero is not measuring
compliance.*

**Every one of the five `per_part` records compares a per-part measurement against a
collection-level allowance, and four hide it.** Their ceilings are debt-sized, so `_debt_row`
prints `by-constr` — the tautology guard `0083` installed — and the number is never compared.
`docs/evidence/` is the only record whose ceiling is not debt-sized, so it is the only place the
invalid comparison ever produced a verdict.

Measured against the live collection profiles, **3 of the 5 allowances are demonstrably a
collection-level figure**: `docs/knowledge/` (7,437) and `ROADMAP.md` (1,667) each **equal**
their surface's live collection p90, and `docs/evidence/` equalled its collection max. The other
two (`docs/tasks/` 14,312, `docs/decisions/` 25,613) match neither and come from the `.4b2b`
ceiling derivation; they are **not** cleared by this record, only excluded from this claim.

**Repaired here: `docs/evidence/` only** — the one record with a live verdict. Its allowance is
re-derived on the **per-part** dimension from the per-revision blob sizes of its three digests:
two growth observations, **453 B** and **637 B**, so **637**.

**Why changing a verdict from `OVER` to `fits` is a repair and not a fit.** `-3.44` refused
exactly that move on this record, and the distinction is not a matter of degree: the old figure
measured **the wrong quantity**, which is a category error independent of which verdict it
produced — demonstrated by the fact that it failed at an actual of zero. The new figure is
derived by the same method at the correct dimension and is published **with its sample size**.
The ceiling is unchanged at 8,192 and the baseline is unchanged at 2,960.

### (b) A percentile below its estimator's sample floor is a maximum

`_percentile` is nearest-rank: `idx = ceil(q*n) - 1`. For `q = 0.9` that index **is the last
index** for every `n < 10`, so **`p90 == max` by construction, for any data**. The floor is a
property of the estimator, not of the sample, and it is now **derived by search** next to the
estimator (`_percentile_floor`) rather than written down — so it cannot drift from an
implementation change.

Measured against the live tree: **19 of 40** surfaces sit below the floor — **13** carrying a
degenerate number and **6** with no measurement at all, which is a different and already-handled
state. **Zero** of the 21 surfaces at or above the floor have `p90 == max`, so the degeneracy is
explained **entirely** by sample size and never by a tie in the data.

`docs/evidence/` was pinned at `n = 8`. Re-derived by execution in a `git worktree` at the
pinning commit `5d92644`: **8 growth commits, p90 = MAX = 11,861, MAX/p90 = 1.0**. Two growth
commits later the live p90 is **2,332**. The record quoted its instrument correctly; the
instrument was reporting a maximum under a percentile's name.

**This bites specifically because the registry FREEZES the number.** A transition debt's
allowance is pinned and its baseline may never rise, so a figure taken from a young surface pins
an **outlier** as *"the largest normal update"* and can never be corrected upward.

**The instrument now says so.** `--update-profile` carries `p90_sample_floor` and
`p90_degenerate` in its record and marks the row `p90=MAX by construction`, with a legend
reconciling the 19 against the 13 + 6 so the two counts cannot be confused. The caveat travels
with the number to every consumer that reads it.

**The new figure is itself below the floor and is named accordingly.** Two per-part observations
is inside the same degenerate zone, so **637 is declared a MAXIMUM over 2 observations and never
a p90**. Replacing one small-sample p90 with another and calling it repaired would have
reproduced the defect at a smaller scale.

## Consequences

- **`python3 scripts/live_doc_inventory.py --debt` reports ZERO records reading `+ALLOW OVER`**,
  down from two at the start of the session: `README.md`'s cleared by `0084`'s downward re-pin,
  `docs/evidence/`'s by this dimensional repair.
- **The four `by-constr` records are left alone, with the reason stated rather than assumed.**
  Nothing reads their number, so rewriting them would be churn; but `docs/knowledge/` and
  `ROADMAP.md` are measurably carrying a collection figure and are owned by `-3.49`.
- **A structural check is available and is deliberately NOT registered yet.** The predicate — a
  `per_part` record's `allowance_bytes` must not equal its surface's collection p90 or max — is
  numeric rather than lexical, so it escapes the prose-predicate limit `0054`/`0075` measured.
  It would fail on **3 records today**, and a check that fails on landing is a blocker rather
  than a gate. `-3.49` repairs the records and registers it once they are clean.
- **The general test is portable and is the part worth carrying:** *evaluate an allowance clause
  at an actual of zero.* If it still fails, the allowance is not commensurable with the ceiling
  and no amount of shrinking the surface will ever satisfy it.
- **`0083`'s observation is now a rule.** That record noted the missing per-part quantum as an
  aside while ruling the ratchet; this one makes it binding and repairs the instance it produced.
