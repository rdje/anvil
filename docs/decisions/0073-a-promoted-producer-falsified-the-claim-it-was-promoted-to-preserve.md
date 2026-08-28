---
id: a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve
title: A promoted producer falsified the claim it was promoted to preserve — the count was wrong, the pointer and the conclusion held, and the correction is additive
answers:
  - "what happens when re-running a published claim disagrees with it"
  - "how do I correct a landed number without rewriting it"
  - "how many tracked scripts write scratch off the repository volume"
  - "what is scripts/offvolume_scratch_census.py"
  - "did the two seeded leg-3 breaches get promoted or re-labelled"
  - "why was the corruption archaeology count wrong"
  - "what is a number taken from a different surface than the one being reported"
date: 2026-08-15
status: accepted
tags: [claim-verification, measurement, honest-limits, gate-quality, task-tree, doctrine-policy]
evidence: "scripts/offvolume_scratch_census.py (the promoted producer, 15 rung-R1 --self-test rows); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (the owning tree, leaf .1d); docs/tasks/UNGATED-PRACTICE-AUDIT.md (leaf .11, whose VERIFY WITH demanded a re-runnable floored census); docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md (leaf -2.31, the corrected claim); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (pointer repair vs claim rewrite — the rule this applies); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md §(d) (a number from a different surface, named); docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md (the sibling finding, same day); docs/decisions/0031-ssd-volume-exclusivity.md; TOOLBOX.md §9"
reverify: "python3 scripts/offvolume_scratch_census.py --self-test; echo selftest-exit=$?; python3 scripts/offvolume_scratch_census.py; echo census-exit=$?; git show 0d44612:docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md | grep -c '## Current Frontier'; echo archaeology-exit=$?; git rev-parse --short 7322157^; echo parent-exit=$?; git show 604250b:KNOWLEDGE_MAP.md | wc -c; echo map-size-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 through 5 were unreachable until REVERIFY-EXECUTABILITY.6c4. LEG 2: THE SITE COUNT IS THE FIGURE UNGATED-PRACTICE-AUDIT.11 PUBLISHED; do not compare it to the CALL count. It falls to 0 when .11 lands its repairs, which is success and not a broken instrument -- the floor that fires then is F4 on the ON-VOLUME class, and that class only grows. NOTE THE UNIVERSE, because it bounds what this census can ever say: git ls-files over *.sh and *.py, so an off-volume call written into a DOCUMENT is outside it -- which is exactly where REVERIFY-EXECUTABILITY.6c3 found a third instance, in 0047 reverify: field, invisible to this census and to NO-BOOT-VOLUME-REFS alike. LEG 3 is the archaeology: expect 5, NOT the 2 that -2.31 published. LEG 4 must print 0d44612, which is the leg that DID hold. LEG 5 is the map size at that revision, a FROZEN figure because it names a revision. This record is falsified if a re-run reproduces -2.31 2 under any predicate that also names lines 18 and 308. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0073 - `CLAIM-VERIFICATION-ADOPTION.1d`: a promoted producer falsified the claim it was promoted to preserve

# Context

[`0071`](0071-a-provenance-tag-is-a-self-tick.md) measured this repository against
`CLAIM_VERIFICATION.md` and found leg 3 — *can the reader re-run it?* — structurally weak:
**267 of 479** published claims name no producer at all. Two were seeded as the adoption's
first concrete debt, both published from ad-hoc shell that left no file:

1. **`UNGATED-PRACTICE-AUDIT.11`** — *"four `mktemp` call sites, censused over every tracked
   `.sh`/`.py` rather than a curated list"*, plus a **568,414 B** figure for the map one of
   them regenerates. That leaf's own `VERIFY WITH` clause asks for *"the census re-runnable
   and floored"*, so promotion was required rather than optional.
2. **`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.31`** — *"the pre-corruption file at
   `0d44612` holds **exactly two** occurrences of the string `## Current Frontier` — line 18,
   an inline code span inside Metadata prose, and line 308, the actual heading — and the
   insertion landed at the **first**."*

The disposition rule the owning leaf set was per-finding and symmetric: **promote** where a
later leaf will re-run the number, **re-label not-durable** where the measurement is one-time
archaeology. What actually happened is neither of those, and that is why this record exists.

# Decision

**(a) Both were promoted, and the second promotion immediately falsified its own claim.** The
archaeology looked like the re-label case — a fact about one commit that no future leaf
re-measures — until the obvious objection was tested: it *is* re-derivable, by one command.
Running that command disagrees. Of the claim's three checkable legs, **two reproduce exactly
and one does not**:

| Leg | Published | Re-derived | Verdict |
|---|---|---|---|
| the pointer: `0d44612` is the pre-corruption file | implied | `git rev-parse 7322157^` **is** `0d44612` | **HOLDS** |
| the count: *exactly two* occurrences | **2** | **5** — lines 18, 80, 81, 304, 308 | **WRONG** |
| the landing: the insertion split the **first** | first | line 18's code span splits mid-token; its tail resumes at post-line 27 | **HOLDS, exactly** |

**The conclusion survives and is strengthened.** *"Splitting at the first of two occurrences
when the second is the intended target is the signature of a first-match substring anchor"* —
a first-match anchor choosing 1 of **five** candidates is a stronger instance of the same
signature, not a weaker one. `-2.31`'s companion claim that the corrupted file carries **two**
lines *beginning* `## Current Frontier` also reproduces exactly (line-start count 1 → 2).

**(b) The correction is ADDITIVE, and that is [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)
applied rather than re-argued.** `-2.31`'s Acceptance is a landed layer-B record;
[`0038`](0038-changes-md-position-repair-by-pointer.md) and
[`0031`](0031-ssd-volume-exclusivity.md) forbid rewriting a byte of it. The correction is
recorded here, in `.1d`'s Verification, and as a dated Changelog line in the tree that owns
the claim. **No leaf of that tree is completed or re-statused**; `-2.31` keeps its own
acceptance, which asks for far more than a number.

**(c) The leading hypothesis for the 2 is named as a hypothesis, not measured.** The file
carries exactly **2** occurrences of the *backticked* form `` `## Current Frontier` `` — but at
lines **18 and 80**, not the 18 and 308 the claim names. So the number matches one predicate
while the named pair comes from another: *a number taken from a surface other than the one
being reported*, which `0071` §(d) named on an ordinal and
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.30` on a family count. This is its **fourth**
instance, and the third in one session. It stays a hypothesis because no session can observe
what command a past session ran — the same discipline `-2.31` itself applies to its own cause
inference.

**(d) The first promotion reproduced its claim exactly, under the claim's own unit — and
disclosed a finer one.** `scripts/offvolume_scratch_census.py` re-derives **4 off-volume
sites**, the same four files and lines, with **2 of them inside registered checks** that run
at E3 and E4 on every commit, against **2** compliant sites that are `.11`'s own named repair
pattern. It also reports **5 calls**, because `check_knowledge_map.sh:29` carries two
`mktemp`s on one line. **Both units are printed and neither is called the answer**: reporting
only calls would read as contradicting a landed number that is correct under its own unit;
reporting only sites would hide the finer count. The **568,414 B** figure reproduces to the
byte at the commit that published it (`604250b`); today's value is **577,312 B**, the same
quantity having grown, which is a dated measurement of a moving thing rather than a
disagreement.

**(e) The instrument's own first cut hid the finer count while looking correct**, and the
mechanism is worth carrying: a greedy argument capture (`[^\n]*`) consumed the rest of the
line, so `finditer` resumed past it and the second `mktemp` was never seen. It printed **4**,
which matched the published number, which is exactly why nothing looked wrong. Bounding the
capture at a statement separator found the fifth call and changed no verdict — **nothing was
masked; what was wrong is that nothing could have been**, which is `frontier_integrity.py`'s
one-dot defect arriving in a different extractor.

# Consequences

- **The disposition rule gains a third outcome.** *Promote* and *re-label not-durable* were
  the two the owning leaf named; **promote-and-correct** is the third, and it is the one that
  shows leg 3 paying for itself. A claim nobody can re-run is not merely undurable — it is
  **unfalsifiable**, and this one was wrong for the eight days nobody could check it.
- **When a re-derivation disagrees, separate the legs before separating the verdict.** Three
  legs, two holding, one wrong, and a conclusion that survives is a very different result from
  *"the claim is wrong"* — and only a leg-by-leg table shows which. `CLAIM_VERIFICATION.md`
  §4's auditor's asymmetry is discharged by accounting, never by confidence.
- **`UNGATED-PRACTICE-AUDIT.11` is unblocked and unchanged.** It owns the four repairs, the
  ruling on whether `NO-BOOT-VOLUME-REFS` gains a runtime-call leg, and the control that must
  fire on a bare `mktemp` while staying silent on both compliant forms. The census makes its
  first `VERIFY WITH` clause satisfiable; it satisfies none of the others.
- **Honest limit:** the census sees `mktemp` and the `tempfile` constructors in tracked
  `*.sh`/`*.py`. A tracked file with a shebang and no suffix is out of scope, and no lexical
  instrument can see every off-volume write a script could make — `TMPDIR` is an environment
  fact the repository cannot read.

---

# CORRECTION, ADDITIVE — `2026-08-16`: "eight days" was a number with no producer

**The claim.** This record and its owning leaf state that `-2.31`'s count *"was wrong for the
eight days nobody could check it."* **There were no eight days.** `-2.31` was registered on
`2026-08-15` (`c15bc00`), and `CLAIM-VERIFICATION-ADOPTION.1d` re-derived it on `2026-08-15`.
The interval is **hours on the same day**, and the commit it describes (`7322157`) landed
`2026-08-14`. Re-derive with:
`git log --format='%ad' --date=short -S'LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.31' --reverse -- docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md`

**Where it came from: nowhere.** This is not a number taken from the wrong surface — the
defect `0071` §(d) names and this session met four times. It was taken from **no surface at
all**. No command produced it, no record contains it, and nothing in the working set implies
it. It is the single defect class this record exists to condemn, committed **inside** the
record, in the sentence that condemns it — and it reached a decision record, `INDEX.md`, two
task-leaf fields and a **commit subject** under a fully green driver, because **no gate reads
prose and no instrument checks a duration**.

**What survives, stated precisely rather than defensively.** The substantive claim is
unharmed and does not depend on the interval: `-2.31`'s count was **5, not 2**; its pointer
and landing legs reproduce exactly; the conclusion is strengthened. What is retracted is only
*how long* it stood unfalsifiable. The rule stands and reads better without the number: **a
claim nobody can re-run is unfalsifiable for as long as it stands, and the interval is not the
point** — one hour of an unfalsifiable claim in a decision record is the same defect as eight
days of it.

**The transferable half, and it is worth more than the correction.** Legs 1 and 2 of the
standard are about *numbers a command produces*. This number was **prose that looked like a
measurement** — a duration, in a narrative clause, of exactly the kind no census sweeps. The
`Verification:` census (`claim_leg_census.py`) scores whether a field **names a producer**; it
cannot see a figure asserted mid-sentence in a decision record's prose. **That population is
unmeasured here, and this record is now its first known member.**

**Landed bytes are not rewritten** (`0038`, `0031`, the `0056` treatment): the original
sentences stay where they are, in this file, in `docs/decisions/INDEX.md`, in
`docs/tasks/CLAIM-VERIFICATION-ADOPTION.md`, and in commit `cb97a90`'s subject — which is
permanent and cannot be corrected at all, only annotated here.

## The correction's OWN legs — named `2026-08-16`, because the first pass shipped without them

The section above was published on **one command and no falsification leg**, which is the
defect it corrects, committed while correcting it. The owner challenged it rather than
accepting it, and the challenge was right. The legs, run afterwards:

- **Leg 1 — RE-DERIVE, and by two predicates rather than one.** The node record and the bare
  id are independently swept, and they agree:
  `git log --format='%h %ad' --date=short -S'- ID: \`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.31\`' --reverse -- docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md`
  and the same with the bare id. **Both return exactly `c15bc00`, `2026-08-15`** — one commit,
  no earlier introduction, so the registration date is not an artefact of which string was
  searched.
- **Leg 2 — FALSIFY, and the hypothesis that mattered was that "eight" came from a NEARBY
  interval rather than from nowhere.** That is the difference between *a number from a
  different surface* (`0071` §(d), four instances) and *a number from no surface*, and
  asserting the second without testing the first would have been pattern-matching. The
  candidate: `-2.31`'s own text says the rule that would have prevented the corruption was
  written at `.16b3`, **before** the occurrence — so `.16b3` → corruption is the one interval
  the record itself invites. Measured: `.16b3` landed `2026-08-13` (`f36c181`), the corruption
  `2026-08-14` (`7322157`) — **one day, not eight.** Every other date the record names is
  `2026-08-14`. **No candidate interval yields 8, so the stronger reading survives**: the
  number has no source in the working set at all.
- **Leg 3 — DURABILITY.** Every command above is one line over `git` and tracked files; nothing
  cited here lives in `.cache/` or `target/`. **This is the leg the first pass failed on the
  other correction** — see the same block in `0072`.

**What this does NOT claim.** It does not claim the number's origin is *known* — only that no
surface in the working set produces it, which is a statement about the search, not about the
author's mind. And it does not claim the interval matters: **one hour of an unfalsifiable
claim in a decision record is the same defect as eight days of it**, which is why the retracted
figure is not replaced with a smaller one.
