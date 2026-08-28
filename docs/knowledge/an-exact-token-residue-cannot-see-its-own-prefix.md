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
reverify: "python3 scripts/reverify_exact_token_residue.py; echo leg-exit=$?; python3 scripts/reverify_exact_token_residue.py --self-test; echo selftest-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line -- the git grep leg was unreachable until REVERIFY-EXECUTABILITY.6c2. TWO DEFECTS, STACKED, AND THE OUTER ONE MEANT THE CLAIM HAD NEVER BEEN RE-DERIVABLE FROM THIS FIELD AT ALL: the program was held inline as python3 -c plus escaped double quotes, which are only correct if something applies YAML unescaping before the text reaches a shell, and nothing here does (.1 finding). Pasted as a reader gets it, bash reported a syntax error and exited 2. The proof is now a script on .6b rule -- a proof that does not fit legibly on a YAML line becomes scripts/reverify_<id> -- because the program needs nested quoting a one-line double-quoted scalar cannot carry. WHAT THE LEGS PRINT: leg 1 lists the tokens of CODEBASE_ANALYSIS.md containing width_param and must give exactly [width_parameterization_prob], with the bare width_parameterization NOT a token; leg 2 of the same run counts the SUBSTRING and must find it present, because leg 1 alone is equally satisfied by a corpus that never mentions the string. THE STABLE CLAIM IS THAT PAIRING, never the token total, which moves with every edit to CODEBASE_ANALYSIS.md. The --self-test pins the MECHANISM on constructed input per 0072, since the live tokens are a property of a document every commit rewrites: S2 shows a proper prefix is not a token while its substring is present, and S3 shows the prefix IS one when it stands alone, so S2 is about tokenisation rather than about vocabulary. S0 reads the live corpus first and S4 proves the floor can fire. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c2 on the 0030 precedent and non-silently per 0056: this card prose is UNTOUCHED."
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
