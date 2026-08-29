---
id: a-published-command-is-re-run-when-its-card-is-staged
title: A `reverify:` is watched by a **change-scoped `COMMIT.md` step**, never by a doctrine — a gate is *structurally* impossible, and the card nobody edits is a **recorded acceptance**
answers:
  - "does anything check that a reverify: still runs"
  - "why is there no doctrine for reverify execution"
  - "how much does it cost to execute the reverify corpus"
  - "why can a check not run a reverify"
  - "what watches a fact card's command"
  - "when do I run the full reverify sweep"
  - "is a reverify run often enough by people doubting the fact"
date: 2026-08-29
status: accepted
tags: [knowledge-map, doctrine-enforcement, claim-verification, process, honest-limits, measurement]
evidence: docs/tasks/REVERIFY-EXECUTABILITY.md (`.3a` the measurement, `.3b` this ruling, `.15`/`.16` the classes execution found); scripts/reverify_corpus_cost.py (the cost and eligibility split); scripts/reverify_run.py (`--changed`, the step this record rules); docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md §(b) (the 95 % cry-wolf a gate was declined on); docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md (the shape of a stated, unwatched limit)
reverify: "python3 scripts/reverify_corpus_cost.py; echo cost-exit=$?; python3 scripts/reverify_run.py --self-test; echo step-selftest-exit=$?; git rev-list --count e0a71bd..9c684b2^   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line. LEG 1 prints the two halves this record rests on and they are read SEPARATELY -- eligibility is a fact about DOCTRINE_ENFORCEMENT.md 4(3)/(4) and does not improve with hardware, cost is a fact about the machine and does. LEG 2 IS THE STEP'S SELECTOR, NOT THE STEP -- and that is a repair, not a preference. The first draft ran --changed here, so COMMIT.md step 2a ran this card, whose field ran --changed, which ran this card: the commit HUNG, found by running the step on the commit that introduced it. --self-test proves the same two claims without recursing: S8 that the selector admits fact cards and nothing else, S9 that a commit staging no card is EXIT_OK with a sentence rather than the NO-RUN refusal. The runner now also REFUSES a nested --changed by name (exit 2), so a future field that tries this fails visibly instead of hanging. LEG 3 is the by-product measurement: the interval a dead reverify survived, with BOTH endpoints named so it cannot drift -- an interval open at HEAD is not a measurement of anything, which is the defect .0 recorded against its own first draft. THE STABLE CLAIMS are that the ineligible count is NON-ZERO and dominated by writes, that the step is a no-op on a card-less commit, and that the by-product gap is large. DATED OBSERVATIONS, never expectations, per 0114, AND WRITTEN AGAINST THE RESULTING TREE because this record is itself a fact card with a reverify: and therefore counts itself -- .3a measured 160 fields and 94 runnable BEFORE it landed, and with it landed leg 1 reads 161 and 95. The observer effect is stated in advance rather than left to falsify the figure on its first re-run, which is 0055 and 0056's precedent. On 2026-08-29, with this record landed: 161 fields, 43 ineligible (3 network, 36 writes, 8 mutates) leaving 118 eligible, 42 expensive, 95 runnable by a check; leg 3 reads 269. THE INELIGIBLE COUNT DID NOT MOVE, which is the point -- this record's own field is deterministic, network-free and writes nothing, so it lands in the eligible half it argues about."
---

# 0117 - REVERIFY-EXECUTABILITY.3b: what watches a published command

## Context

A `reverify:` is the command a reader runs **instead of** re-deriving a fact
(`knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` §3). `KNOWLEDGE-MAP` asserts the field is
**present**; nothing has ever asserted that it **runs**. `REVERIFY-EXECUTABILITY` opened on
one that had been dead for **269 commits**, and `.3` was reserved — deliberately last — for
the question of whether anything should watch the class.

`.3` was split because its own acceptance forbids proposing a mechanism before the cost is
stated. `.3a` measured; this record rules.

## (a) The by-product route first, because it is the cheapest and it is measured

A `reverify:` is run when someone **doubts** the fact. If that happened often enough, the
class would need no mechanism at all.

It does not. `0049`'s field raised `FileNotFoundError` from the commit that deleted its
subject until the commit that repaired it — **269 commits**, across 20 days
(`git rev-list --count e0a71bd..9c684b2^`, both endpoints named so the figure cannot drift).
It was found by a leaf built to look, not by anyone doubting the fact. **The by-product route
is refuted, and it is refuted with a number rather than with a worry.**

## (b) A gate is STRUCTURALLY impossible, not merely expensive

This is the half that decides the ruling, and it is worth separating from cost because the
two have different lifetimes.

`DOCTRINE_ENFORCEMENT.md` §4(3) requires a check to be deterministic and network-free and
§4(4) requires it to mutate nothing. Measured over the corpus by
[`scripts/reverify_corpus_cost.py`](../../scripts/reverify_corpus_cost.py):

| class | fields | why a check may not run it |
| --- | --- | --- |
| reaches the network | 3 | §4(3) |
| writes into the tree | 36 | §4(4) |
| **edits a tracked file** and restores it | **8** | §4(4) at its sharpest — an interrupted run leaves the working tree modified |
| **any of them** | **43 of 160** | — |

(`.3a`'s reading, on the corpus **before** this record. With it landed the denominator is **161** and the numerator is unchanged at **43** — this record's own field is eligible, which is the half it argues can be run.)

**No amount of faster hardware makes a mutating field gate-able.** Cost merely confirms it:
**42** fields invoke a toolchain (36 `cargo`, 5 `mdbook`, 3 `tool_matrix`), and the **94**
that are cheap *and* eligible still took **977.6 s** — with **49 %** of that in **four**
fields, against a median of `0.811 s`.

**The static path predicate stays refuted**, and a second one now joins it: `.16` built the
*"reads a path no leg creates"* predicate, narrowed it `27 → 5` on four facts, and found
**1 real**. Its last discriminator is whether the annotation **states** the precondition —
prose, which is §9's named blind spot. Two independent predicates over this class have now
been built and both refused a gate on measured evidence.

## (c) The ruling: a change-scoped `COMMIT.md` step

> **Every fact card a commit STAGES has its `reverify:` re-run**, via
> `python3 scripts/reverify_run.py --changed` (`COMMIT.md` step 2a). It is a named step in
> the manner of [`ci_verdict.sh`](../toolbox/ci-verdict.md) and
> [`pin_freshness.sh`](../toolbox/pin-freshness.md), and for the same structural reason each
> of those is one rather than a doctrine.

**It is cheap because it is change-scoped**, measured over 40 commits: a **median of 1** card
staged, and **16 of 40** commits stage none, so the step is a no-op on 40 % of commits and
costs about a second on the median of the rest.

**It is not a new practice.** Every repair leaf in this tree already re-ran the fields it
touched by hand — that discipline is what found the `gh` leg that had never run, the arrow
that wrote two files, and the twenty fields that collapsed to one word. The step **names an
existing practice** so it survives the session that invented it.

**The instrument selects nothing of its own.** `--changed` reads the index; a bare invocation
still refuses (`EXIT_NO_RUN`), because choosing a corpus was `.3`'s question and is now
answered rather than delegated to a flag.

## (d) The accepted limit: a card nobody edits is watched by nothing

Stated here rather than left to be discovered, in the manner of
[`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md).

A change-scoped step observes a card **when someone edits it**. `.15`'s twenty broken fields
were not broken by an edit to any card — they were broken by a change to the **shared
reader**, `strip_outer_quotes`, which every census also reads. **No change-scoped step
observes that class at the moment it breaks.**

Two consequences, both deliberate:

1. **The standing corollary.** When a change touches a shared reader, or a census every field
   passes through, **the sweep is owed** — `scripts/reverify_run.py --cards-from FILE`, and
   the before/after across every consumer that `.15` performed. This is the trigger that
   would have caught the class on the day it was created.
2. **Nothing schedules the full sweep**, and no gate can. That is the residual risk, accepted
   with its size known: 16.3 min for the eligible 59 %, and 43 fields that no automated
   runner may execute at all.

## Honest limits

- **The step catches a regression, not a latency.** A field broken before this record and
  never edited again is reached by nothing until someone touches its card or runs the sweep.
- **`--changed` reads the INDEX, so `--no-verify` and an unstaged edit both evade it.** It is
  a step, not a hook; `DOCTRINE_ENFORCEMENT.md` §7's honest limit on E3 applies unchanged.
- **The 94-field figure is this machine's.** `.3a` measured it once, on a warm build cache;
  a cold `cargo` would move it and the *ratio* between the classes is the durable part.
- **`26` fields could not run when the corpus was first executed** — 20 quoting, 3 unmasked
  prose, 2 found by running, 1 precondition. All are repaired, and that number is a
  **dated observation** about the state `.3a` found, never a rate.
