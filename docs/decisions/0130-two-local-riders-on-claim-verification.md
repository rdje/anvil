---
id: two-local-riders-on-claim-verification
title: Two local riders on the claim-verification standard — name your basis, and a gate over prose stays refused
answers:
  - "what does command at basis mean for a published claim"
  - "does a claim have to name the basis it was executed at"
  - "may i propose a gate that reads claims in prose"
  - "why is there no gate over published prose"
  - "where did the local bullets in claim_verification.md go"
date: 2026-11-06
status: accepted
tags: [decision, claim-verification, prose-gate, basis, relocation, honest-limits]
evidence: git show 71ed34d7:CLAIM_VERIFICATION.md (the bullets as they stood in the body before this relocation, section 4); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md; docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md; docs/tasks/POLICY-SOURCE-SYNC.md (.1, the merge that moved them)
reverify: "git show 71ed34d7:CLAIM_VERIFICATION.md > .cache/scratch/0130-old.md; echo in-old=$(grep -cF 'Gating the prose itself is REFUSED' .cache/scratch/0130-old.md); echo in-record=$(grep -cF 'Gating the prose itself is REFUSED' docs/decisions/0130-two-local-riders-on-claim-verification.md); echo in-standard=$(grep -cF 'Gating the prose itself is REFUSED' CLAIM_VERIFICATION.md); rm -f .cache/scratch/0130-old.md   # EVERY LEG IS BEFORE THIS COMMENT. Expect 1, 1 and 0: the bullet was in the body, is here now, and has left the standard."
---

# 0130 — Two local riders on the claim-verification standard

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `POLICY-SOURCE-SYNC.1`
- Moved, not new: the rulings below date from `2026-08-18` and `2026-08-19`

## Context

`CLAIM_VERIFICATION.md` is a neutral standard whose adoption note says its body is byte-identical to its
source. Two ANVIL-specific bullets were written into that body's section 4, which made the claim false,
and they were the only reason it was false. A local ruling belongs in layer C, so they move here and
the body goes back to matching its source by hash.

## Decision

The bullets are reproduced verbatim. Their own identifiers (`-3.35`, `-3.37`, `-3.41`, `-3.42`, `-3.43`,
`-3.62`) are leaves of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3`. The first and the second both remain
in force.

- **Every claim carries `command @ basis`, or says it is an inference — measured across three
  audits, not proposed.** Over `-3.35` (16 figures), `-3.37` (5 mechanism claims) and `-3.41`
  (18 claims), **no defect occurred in a claim that had been executed at the basis the claim is
  about.** All three failure modes stop one step short of that: **never executed** (`-3.35`'s
  *"666 lines later"*, which passed through no tool and measured **1,389**), **read instead of
  run** (`-3.37`'s five, every one a claim about *which caller runs a file* or *what a predicate
  would do*), and **executed at a stale basis** (`-3.35`'s *"49 commits"*, taken before the commit
  that registered the leaf counting it — **50**). This is
  [`0067`](docs/decisions/0067-a-change-scoped-gate-must-name-its-comparison-basis.md)'s ruling —
  *a change-scoped gate must name its comparison basis* — lifted from a **gate** to a **sentence**,
  and it is the same rule because it fails the same way. **Honest limit:** it is E1 discovery, and
  [`0047`](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) holds — a helper cannot
  compel its own use — so it changes what a correct claim *looks like*, never whether a wrong one is
  made. **Reversal trigger, named rather than left to judgement:** a fourth audit finding a defect
  in a claim that carried a command **and** a basis falsifies this and it is withdrawn, not tightened.
  **NARROWED AND DISCLOSED AT `-3.43`, on this repository's own record rather than on review:**
  [`0071`](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) §(b) DECLINED an inline claim
  tag on three measured grounds, and two of them reach this rider. **(1) The `command` half is a
  duplicate.** The `CHECKS: <named commands>` convention already carries one — measured over this
  tree's live records at **14 of 14** — so requiring a command is *"a second mechanism for a job
  that has one"*. **The operative half is the BASIS, which only 1 of those 14 carries**, and a
  stale basis is exactly `-3.35`'s measured defect (*"49 commits"*, which is **50**). Read the rider
  as *name your basis*; the command was already convention. **(2) It is a SELF-TICK and that is
  admitted, not glossed** — `DOCTRINE_ENFORCEMENT.md` §6.1: *a checklist `[x]` an author writes is a
  claim, not proof.* Nothing verifies I ran anything at the basis I name. It is admissible **only**
  because `-3.42` measured that no oracle exists for this subject (three refusals), so unlike
  `0071`'s case — where `git ls-files` could simply be asked — it **displaces no measurement**. That
  is the whole of the difference, and it is narrow. **(3) `0071`'s third ground bites too:** *"or
  says it is an inference"* is satisfiable by labelling everything an inference, which is *"a tag
  that documents the absence"* changing nothing. What it buys is reader calibration, not proof.
- **Gating the prose itself is REFUSED, and the refusal is now three independent measurements.**
  [`0075`](docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md): a proximity
  predicate over 18 interval claims fires **3** times — 1 real, 2 cries — and gives **opposite
  verdicts to two verbatim copies of one sentence**.
  [`0071`](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md) §(c): the narrow producer
  predicate fires on **0.8 %**, the wide one cries wolf on **55.7 %**. `-3.42`: a
  citation-must-quote-its-record predicate over the live tree leaves **79.6 %** unresolved
  (43 of 54 at a 160-char attribution window), and hand-classifying the sample finds them dominated
  by **scare-quotes and self-quotes** — correct prose. Three subjects, three shapes, one failure:
  a predicate over prose reads the claim's **neighbours**, never the claim. **Do not propose a
  fourth without new evidence.** `scripts/verify_reported_claim.py` is what survives, and it is
  deliberately **not** a gate: it decides whether a reported sentence was *committed* or *composed
  at output time*, which is a fact about **process**. Scored against `-3.41`'s five real defects it
  catches **0 of 5** — all five were written to a leaf, passed twelve doctrines and committed — and
  it prints that limit itself so `IN TREE` can never be read as corroboration. **It had never actually run green, and that is recorded here because this document is what offers it to a reader** (`-3.62`, `2026-08-19`): its three *must-be-absent* needles were written as literals in its own source, and its corpus is **every tracked file** — so each one was present *because the assertion that it was absent was written down*. Three of six rows had failed at the only revision the file had ever had. The needles are now assembled at run time, the corpus is searched **per file** (so a needle cannot be found straddling two), and a hit **names the carrying file** — which is what an owner checking a claim actually wants.

## Consequences

- The standard's body can be compared to its source by hash again.
- A reader of `CLAIM_VERIFICATION.md` reaches these through the fence's pointer.

## Honest limits

- Moving the text changes where it is found and nothing it claims. It was last checked at the leaves it
  cites, and this record does not re-derive their figures.
