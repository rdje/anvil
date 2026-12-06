---
id: an-exact-token-residue-cannot-see-its-own-prefix
title: A word-residue probe matches **whole tokens**, so a name that is a **prefix** of a longer name in the corpus reports as existing nowhere — every residue figure is an **upper bound**, and the survivors must be hand-checked before one is called unique
answers:
  - "my residue probe says this identifier exists nowhere else, is that true"
  - "why does a live knob name show up as unique content"
  - "is a low residue percentage safe to delete on"
  - "how do I check a word-residue measurement before acting on it"
  - "why is 0.1 % residue still an over-count"
  - "what does an exact-token word set miss"
  - "how should I read the anatomy of a duplicate proof"
date: 2026-08-11
status: current
tags: [measurement, gate-quality, vacuity, gotcha, live-docs, doctrine-enforcement, honest-limits]
evidence: scripts/task_tree_index_recoverability_probe.py (the probe, and its `anatomy()` bucketing); scripts/changes_recoverability_probe.py (the sibling that shares the `words()` normalizer, so the property is shared too); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md `.10a` (the instance — `width_parameterization` reported as present nowhere while `width_parameterization_prob` sits in six live documents); LIVE_DOCUMENT_SIZE_CONTAINMENT.md ("choose the storage topology from the information role", rule 5 — the clause whose operation depends on this measurement)
reverify: "python3 scripts/reverify_exact_token_residue.py && python3 scripts/reverify_exact_token_residue.py --self-test   # AMENDED 2026-12-06 by CONTROL-SURFACE-HEALTH.5j. The live command requires the whole token width_parameterization_prob, the absence of the whole token width_parameterization, and at least one substring occurrence. The related-token list is informational. See the dated note for the original reading. Both commands must pass."
---

Both of this repository's duplicate-proof instruments reduce prose to a **set of whole
tokens** (`[a-z0-9_]+` over lowercased text) and subtract the corpus's set from the
subject's. That is the right primitive — a source and its copy legitimately rephrase, so a
line diff would report a total loss on well-covered records — but it has one blind spot
that looks exactly like a finding:

> **A token in the subject that appears in the corpus only as part of a LONGER token is
> reported as existing nowhere.**

## The instance

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10a` measured `docs/TASK_TREE.md`'s 70 closed
index rows against every tracked file. Twelve distinct words survived (measured with
`--subject-rev cb39d71`; naming three of them in the record that follows gave those three a
durable home, so a re-run today reports nine — the leaf states that separately). Nine were
ordinary English and two were bare numbers — but one was `width_parameterization`, which
reads as a live generator knob and, if genuinely homeless, would have blocked the removal
under the doctrine's *"unique content may not be deleted"* clause.

It was never homeless. The corpus holds **`width_parameterization_prob`** — the knob's
actual name — in `CODEBASE_ANALYSIS.md`, `ROADMAP.md`, `book/src/knobs.md` and more. The
index row happened to write the bare stem, and `width_parameterization` is not a member of
a token set that contains `width_parameterization_prob`.

## What follows, in order of how much it costs to forget

1. **A residue figure is an UPPER BOUND on what would be lost, never an anatomy of real
   facts.** For a *deletion* decision that is the safe direction, so the bias does not have
   to be corrected — but it does have to be stated, or the next reader treats the survivor
   list as a list of orphans.
2. **Hand-check every non-prose survivor, and check it as a SUBSTRING.** `git grep` finds
   what the token set cannot. This is `.8b`'s salvage step (all 15 of its identifiers had
   live homes) and it is the step that catches this.
3. **The anatomy is the verdict; the percentage is not.** `.8a` reported 37.1 % unique and
   concluded *seal, do not delete*; `.8a2` bucketed the same residue into ordinary English,
   numbers and a handful of identifiers, and **reversed** the conclusion. A number answers
   *how much*; only the buckets answer *what would be lost*, and only the second licenses an
   operation.

## What this is NOT

It is **not** an argument for substring matching. Substring subtraction would let any long
identifier in the corpus silently cover an unrelated short word inside it, converting a
stated over-count into an unstated **under**-count — and an under-count is the direction
that loses information, because it makes unique content look covered. The bias is kept, and
declared, deliberately.

It is also not the same defect as
[[a-clean-residual-only-covers-its-own-universe]], though they are siblings and both were
found in this tree. There, the set of **subjects** was too narrow. Here the subjects and
the corpus are both complete and the **matching relation** is narrower than the question
being asked. Neither a count floor nor a residual sees either one.

## 2026-12-06 verification amendment

The original card at `3191ca76` and the executable repair at `3b43dcf8`
each found only `width_parameterization_prob` among tokens containing
`width_param`. The latter also made the command copyable from this field.
Commit `c12bc27a` added `width_parameter_type` to the live corpus. The shorter
spelling `width_parameterization` still occurs inside the original long name,
with no standalone token. The live proof checks those three facts and reports
other related tokens as observations. Its constructed controls still exercise
the prefix, standalone-token, and empty-corpus cases.
