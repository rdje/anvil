---
id: an-empty-sample-reaches-the-allowance-not-the-ceiling
title: A transaction quantum measured over an EMPTY sample never reaches the ceiling it was feared for — it reaches the ALLOWANCE, where the honest value is zero declared as an empty sample rather than a figure borrowed from a sibling
answers:
  - "what quantum does a surface that has never grown declare"
  - "may a transition debt borrow another surface's transaction quantum"
  - "when does a maintained_reference singleton take a debt-sized ceiling"
  - "why is docs/TASK_TREE_README.md refused a debt-sized ceiling"
  - "what does allowance_bytes 0 mean in the live-doc registry"
  - "what fires when a positive allowance is declared over an empty sample"
  - "is a p90 of 0 in --update-profile a measurement"
  - "what re-derives an allowance once a zero sample becomes non-empty"
date: 2026-08-19
status: accepted
tags: [live-document-containment, transaction-quantum, transition-debt, estimator, measurement, honest-limits, sequencing]
evidence: "scripts/live_doc_inventory.py --update-profile (LIVE_DOCUMENT_SIZE_CONTAINMENT.md, docs/TASK_TREE_README.md and knowledge-map/FAQ.md at 0 commits / 0 growth commits, listed under `never updated since creation (declared unmeasured, never given a number)`); a rung-R1 mint probe running the real `--partitions`, `--debt` and scripts/check_live_doc_containment.py over constructed registries through LIVE_DOC_REGISTRY; the `debt_sized_ceiling` branch of `--partitions` (`frozen basis … is not above the health target — then it is not debt`); live_doc_inventory._parts / part_pressure / part_state at heading_level 2 over the three surfaces; strip_fences plus a raw-versus-masked part comparison on docs/TASK_TREE_README.md; scripts/control_empty_sample_quantum.py (12 rows); decisions 0068, 0083, 0085, 0086, 0088, 0093, 0095. Measured 2026-08-19."
reverify: "mkdir -p .cache/scratch; python3 scripts/live_doc_inventory.py --update-profile > .cache/scratch/0097-profile.txt; echo profile-exit=$?; grep -E 'LIVE_DOCUMENT_SIZE_CONTAINMENT|TASK_TREE_README' .cache/scratch/0097-profile.txt; echo rows-exit=$?; rm -f .cache/scratch/0097-profile.txt; python3 scripts/control_empty_sample_quantum.py; echo control-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the control and --debt legs were unreachable until REVERIFY-EXECUTABILITY.6c5. LEG 1 ALSO STOPPED PIPING ITS PRODUCER INTO grep: a pipeline reports the LAST stage's status, which is the shape scripts/hooks/block_status_destroying_pipe.sh exists to refuse, so the producer is redirected and its exit read on its own line -- the repository's own rule applied inside a reverify. The scratch file is repo-relative under .cache/scratch per 0031 and is removed on its own statement, so an interrupted run leaves nothing (0047's shape). Expect both rows at 0 commits and 0 growth; then 12 rows, 0 failed, with M1 firing on a borrowed figure, M2 silent at the landed 0, M3 silent on a sampled record and F1/F2 rebinding the sample lookup in both directions; then --debt exit 0 with both records reading fits at allowance 0. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0097 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3b`: what a surface that has never grown declares

## Context

`-4.3b3` split on a fourth obstacle its own acceptance had not named: three of the twelve
`maintained_reference` singletons it was about to mint per-part limits for report a
transaction quantum of **0 over a population of 0 growth commits**.
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`, `docs/TASK_TREE_README.md` and `knowledge-map/FAQ.md`
have never been edited since the commit that created them.

The fear it registered was arithmetic: a **debt-sized** ceiling is
`roundup(worst part + quantum)`, so a zero quantum gives a ceiling pinned at today's worst
part with no headroom, and an `allowance_bytes` of `0` — the empty-denominator failure this
repository has now measured three times.

**Running the mint against the live checkers, rather than reading them, falsified that
premise before a byte was minted** — `-4.3b`'s discipline, and the fourth leaf of this
sub-tree in a row whose first measurement step changed its own question.

## Decision

### (a) The empty sample never reaches a ceiling, because neither surface needs a debt-sized one

Two independent measurements, either of which is sufficient:

- **All three clear the class's DERIVED ceiling on all three axes.** `--partitions`
  re-derives a healthy per-part ceiling as *target + one contract section* = **64 lines /
  4,096 B / 768 B**. Measured at level 2: `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` 59 / 4,050 /
  308, `docs/TASK_TREE_README.md` 42 / 1,988 / 116, `knowledge-map/FAQ.md` 59 / 3,374 / 164.
  A debt-sized ceiling would be a quarantine boundary each surface is already inside.
- **`docs/TASK_TREE_README.md` is refused one outright.** `--partitions` fails a debt-sized
  ceiling *"whose frozen basis 1988 is not above the health target — then it is not debt"*.
  That guard is keyed on **bytes**, and this surface is over target only on **lines**. So
  the zero quantum could not have reached a ceiling here even if one had been wanted.

The ceiling is therefore **derived, not debt-sized** — outcome (b) of the four the leaf
admitted, **on a ground the option did not offer**. Its stated ground was *"a surface which
has never grown needs no quarantine above its target"*, and that is **false**: all three are
over the 26-line target (59 / 42 / 59). What they do not need is a *debt-sized* one.

### (b) What the empty sample does reach is the ALLOWANCE, and there the honest value is zero declared as such

Because all three are over target, `--debt` requires a `transition_debt`, and a `per_part`
debt's required key set includes `allowance_bytes` with its source. That is the only place
the missing quantum lands.

**`--update-profile` does not report a p90 of 0 for these surfaces; it reports them as
unmeasured.** Its footer keeps the two states apart in its own words — *"an unmeasured
surface is declared unmeasured, while a marked one HAS a number that a record may freeze"* —
and lists all three under *never updated since creation (declared unmeasured, never given a
number)*. The `0` in the p90 column is the **absence** of a measurement, not a measurement
of zero.

So the record declares `allowance_bytes: 0` and says in `allowance_source` that the sample
is empty. It is never called `measured`, which is what the leaf's own acceptance forbade.

### (c) A borrowed class figure is refused ON A NUMBER, and the first statement of that number was wrong

Option (a) — a class quantum derived from the surfaces that do have a sample — was refused
by execution, not by argument. Each of the eight ordinary quanta this class can offer
(**1,656–4,415 B**, the `--update-profile` p90s of the eight surfaces `-4.3b3c` mints) was
borrowed onto both records in turn and `--debt` re-run:

| borrowed onto | `+ALLOW OVER` |
| --- | --- |
| `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` | **8 of 8** |
| `docs/TASK_TREE_README.md` | **4 of 8** |

**12 of the 16 pairings** report a breach that no growth justifies — the denominator
manufacturing it. That is [`0088`](0088-a-frozen-quantum-is-re-derived-on-a-sample-size-trigger.md)
§(a)'s *an inflated quantum manufactures the debt*, arriving on the allowance clause instead
of on the warning milestone, and it would regress
[`0085`](0085-an-allowance-is-measured-on-the-dimension-its-ceiling-bounds.md)'s landed
*"ZERO records reading `+ALLOW OVER`"*.

**The four silent pairings are reported as readily as the twelve, and they sharpen the
argument.** `docs/TASK_TREE_README.md` has 2,108 B of true headroom, so the four smallest
borrowed figures fit — which means the verdict depends on **which sibling the figure came
from** and on nothing about this surface at all.

**The first draft of this paragraph was wrong and is recorded rather than silently
corrected**, because it is the failure this tree keeps finding in itself: it read *"the
class's smallest ordinary quantum (2,825 B) makes both read `+ALLOW OVER`"*. **2,825 is
`CLAIM_VERIFICATION.md`'s**, the smallest is `USER_GUIDE.md`'s **1,656**, and the verdict is
not *both*. It was stated from recollection instead of derived — the one move this
repository refuses everywhere else — and the control that fires on a borrowed figure is what
put the real number in front of it.

**It does not fail [`0086`](0086-a-health-target-is-the-rollover-trigger-and-a-derivation-that-omits-a-mandated-component-is-incomplete.md)
§(b)'s separating test, and that is stated rather than implied:** a class p90 over *other*
surfaces reads this surface's actual nowhere. The refusal rests on the measurement above and
on the doctrine's own *"only transaction-sized headroom"* — **this** surface's transaction —
not on the fit test.

### (d) The trigger: `0088`'s sample-size rule extended to the empty case

`0088` re-derives a quantum whose pin-time sample was **below** the estimator's floor once
the live sample reaches it. An empty pin-time sample is below any floor, so the same
assertion covers these records; what is new is only that neither carries a
`transaction_quantum` block at all — their class mints no aggregate milestone — so the
declared sample lives in the debt record's own `allowance_source`, which is where
`docs/evidence/` put its equivalent at `-3.46a`. Owned by `-4.34`, amended there.

### (e) One leg lands now, and it is the direction that cannot cry wolf

`--debt` fails a **positive** `allowance_bytes` on a surface with **zero** growth commits.
Such a figure cannot have been measured on that surface, so the only ways to obtain one are
to borrow or to invent — both refused above.

It is **one-sided by construction**: an allowance of `0` beside a large sample is
conservative rather than wrong, so only the direction that cannot be right is asserted — the
same choice `part_change_gate.py` makes about a field that may shrink. It reads
`update_profile` **only when the allowance is positive**, so a compliant record costs
nothing; measured, the mode goes **0.35 s → 1.17 s** and the driver ~28 s → ~29 s. It lands
with **two live subjects**, which is
[`0068`](0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)'s requirement
rather than a coincidence.

## Consequences

- **Two records minted, one deferred.** `knowledge-map/FAQ.md` is deferred by
  [`0095`](0095-a-second-debt-dimension-is-not-declarable-so-navigation-lands-first.md) until
  `-4.6` discharges its `UNREACHED` navigation; the ruling is recorded against it and no
  number is minted. Its `per_part` block stays `pending`.
- **`0085`'s dimension rule reaches `-4.3b3c` and it is amended there, additively.** Its
  eight named quanta are the `--update-profile` p90 column verbatim — a **file** figure
  against a ceiling that bounds one **section**. For the three surfaces here the two
  coincide at zero, so nothing is owed; for the eight they do not, and a whole-file delta is
  an upper bound on any one section's, which is the same direction `0085` measured at 18.6×.
- **The masks are declared, and one is outside the class band.**
  `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` masks **0 B of 20,326 (0.00 %)**;
  `docs/TASK_TREE_README.md` masks **2,019 of 9,648 (20.93 %)**, outside
  [`0093`](0093-a-part-is-the-unit-the-surfaces-own-readers-already-cite-it-by.md) §(e)'s
  measured 0–5.0 % band. **It does not invert the ordering** — measured, not assumed: the
  worst part is `Recommended Full Setup` on both readings at 1,988 B and carries no fenced
  byte. The general question is `-4.44`'s.
- **The owner leg fired on its own author**, exactly as at `-2.41`: the first live run exited
  1 on a `remediation_owner` that did not exist yet, and `-4.56` was registered before the
  record was accepted.
- **`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`'s repair space is unusual and is `-4.56`'s to rule.**
  Its record's own `role` states that the ten neutral-body sections are proved byte-identical
  to the template they were adopted from, and the doctrine's *Authority and adoption* clause
  makes that body ANVIL's to re-adopt but not to re-word — so the only section carrying a
  local change authority is the worst one.
- **Honest limit, stated rather than discovered:** at an allowance of `0` the doctrine's
  *"current baseline plus owned allowance must fit below the ceiling"* clause coincides with
  the ceiling comparison `C1` already makes, so it is live but carries **no independent
  information** until a sample exists. That is precisely what (d)'s trigger is for, and it is
  why the leg in (e) is a guard against a wrong number rather than a bound on a right one.

## Amendment — `2026-08-19`, additive, on an owner re-run of this record's findings

Nothing above is rewritten ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)).
**The ruling in §(a)–(e) stands unchanged and is unaffected.** What did not survive re-derivation
are three claims in the *Consequences*, and the producer that settles them is now tracked:
`scripts/singleton_part_quantum_probe.py` (6 `--self-test` rows).

**1. *"A whole-file delta is an upper bound on any one section's delta"* is FALSE.** A file delta
is the **sum** of that commit's part deltas, so one part growing while another shrinks makes the
file figure smaller than a part it contains. Measured: **14 of 1,082** per-part growth
observations (**1.3 %**) exceed their own commit's net file delta.

**2. *"the same direction `0085` measured at 18.6×"* is FALSE as a general direction.** Over the
nine `maintained_reference` singletons that have a per-part sample, the file figure **over-states
on 6** (ratios 0.35× – 0.95×), sits at 1.00× on 2, and **UNDER-states on 1** —
`MEMORY_ARCHITECTURE.md`, part p90 **2,152** against a file p90 of **1,813**, **1.19×**.

**The under-stating case is the one that matters most, and it is the opposite failure mode to
`0085`'s.** A ceiling frozen from a file figure *smaller* than the surface's own per-part update
is **tighter** than an ordinary edit — and a ceiling may not be raised without a reviewed
authority record. `0085`'s instance permitted too much; this one would **block legitimate work**.
Three of the nine per-part samples are also below the estimator floor of 10 (n = 4, 5, 6), so
`0085` §(b) applies to the replacement figure as much as to the one it replaces.

The **18.6×** quoted for `docs/evidence/` is arithmetic over `0085`'s own two numbers (11,861 and
637), not a phrase that record uses.

**3. The `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` bullet misreads the clause it cites.** *Authority and
adoption* says **`After adoption, the adopting project owns its copy`**; its later-changes sentence
governs what ANVIL adopts *from* elsewhere. **Nothing in the doctrine forbids re-wording the
body.** The only constraint is the registry `role` field's byte-identity claim, which nothing
re-derives — so `-4.56`'s choice is to keep that claim and partition elsewhere, or to partition
the body and **withdraw the claim as a reviewed act**. The scope was also understated: **6 of 11**
sections are over target and **5 of those 6 are in the neutral body**, so the adoption note is the
worst part and not the whole subject.

**Why this is recorded rather than quietly repaired.** All three were reasoned from code and from
recollection instead of executed — the same failure §(c) already records about the 2,825 B figure,
arriving twice more in the same record. The conclusion each supported is unchanged; only the
asserted direction, the asserted bound, and the asserted authority were wrong, and each is now a
number a reader can re-run.
