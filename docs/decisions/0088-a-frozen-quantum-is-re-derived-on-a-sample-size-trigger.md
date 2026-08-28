---
id: a-frozen-quantum-is-re-derived-on-a-sample-size-trigger
title: A frozen transaction quantum is re-derived on a SAMPLE-SIZE trigger — never on a schedule, and never is falsified at 2.6x — and the trigger needs the sample DECLARED
answers:
  - "when must a declared transaction quantum be re-derived"
  - "should a transaction quantum be re-measured on a schedule"
  - "what re-examines a quantum already frozen from a below-floor sample"
  - "why is SESSION_BOOTSTRAP.md's transaction quantum 2496 bytes"
  - "what does sample_growth_commits declare in the live-doc registry"
  - "is a declared p90 that equals the live max a defect"
  - "what discharged the session-bootstrap transition debt"
  - "may a milestone move when a derivation term is corrected"
date: 2026-08-18
status: accepted
tags: [live-document-containment, transaction-quantum, estimator, transition-debt, discharge, measurement, honest-limits]
evidence: "scripts/live_doc_inventory.py --update-profile (SESSION_BOOTSTRAP.md: 15 commits / 14 growth / median 331 / p90 2,112 / max 5,496 / MAX/p90 2.6, unmarked) and its _percentile_floor(0.9), which derives the floor of 10 by search over its own estimator; the same profile re-derived by hand from `git cat-file -s` over the file's 16 revisions; scripts/check_live_doc_containment.py compliance_state() called directly, and leg C2's requirement that a record past a milestone carry an owned remediation; docs/live-doc-registry.json (the 10 records declaring transaction_quantum.source `measured`); commit f9e1c61b (BOOTSTRAP-READ-CONTRACT.1, the +5,496 B restructure decision 0049 records)."
reverify: "python3 scripts/live_doc_inventory.py --update-profile | grep SESSION_BOOTSTRAP; echo profile-grep-exit=$?; python3 -c 'import sys,json;sys.path.insert(0,sys.argv[1]);import check_live_doc_containment as C;reg=json.load(open(sys.argv[2]));rec=[x for x in reg[sys.argv[3]] if x[sys.argv[4]]==sys.argv[5]][0];print(C.compliance_state(rec, rec[sys.argv[6]], sys.argv[7]))' scripts docs/live-doc-registry.json surfaces path SESSION_BOOTSTRAP.md limits session-bootstrap; echo state-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so leg 2 was unreachable until REVERIFY-EXECUTABILITY.6c4, and it also had to be REWRITTEN rather than moved: it was held as python3 -c plus escaped double quotes, .1 defect the moment it enters the command region, so every string now arrives through argv. Its transition_debt half is dropped from the command and stated here instead, because the record being GONE is the claim: the state is what discharges it. LEG 1 expects the SESSION_BOOTSTRAP row with NO p90=MAX by construction mark; its six figures are DATED OBSERVATIONS per 0114 and move with the file. LEG 2 expects the aggregate_axes ok state, which is what discharges the record. THE CENSUS BEHIND SECTION (c) IS A READER STEP and not a hoisted leg: compare every surfaces limits.transaction_quantum whose source is measured against the live p90 and live max that leg 1 prints. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0088 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.52`: when a declared quantum is re-derived, and what the trigger needs

## Context

[`0085`](0085-an-allowance-is-measured-on-the-dimension-its-ceiling-bounds.md) derived the
**degenerate zone** of the nearest-rank estimator: below a sample of 10, the p90 index
`ceil(0.9n)-1` **is** the last index for any data, so a p90 measured there is a maximum wearing a
percentile's name. `-3.46a` then made `--update-profile` **mark** a below-floor row at the moment
of measurement.

That closes the forward direction and leaves the backward one open: **nothing re-examines a
quantum already frozen from a below-floor sample.** The registry says so in its own words at the
`session-bootstrap` pin (`.4b1`, `2026-08-11`) — *"8 observations … the widest transaction headroom
in the class on the thinnest evidence. Re-measure with `--update-profile` as history accumulates;
the milestone is a declaration and does not move on its own."*

Seven days later the sample has crossed the floor and the frozen number is measurably wrong. This
record answers the general question `-3.52`'s acceptance posed — *schedule, sample-size trigger, or
never, and does it belong in a check* — and its instance is the correction `0086` §(c) reserved for
a reviewed act.

## Decision

### (a) A sample-size trigger. Not a schedule, and not never — both refused on grounds, not on taste

**A schedule cannot be a check.** `DOCTRINE_ENFORCEMENT.md` §4(3) requires every check to be
deterministic and clock-free; *"re-measure every N weeks"* reads a clock and gives two verdicts on
one tree. A schedule that survives only as prose is the ungated instruction this very registry has
now watched fail twice on a neighbouring field, so it is not a fallback either.

**"Never" is falsified by the instance, with a number, and the DIRECTION is the interesting half.**
`SESSION_BOOTSTRAP.md`'s declared `update_p90_bytes` was **5,496**; the live p90 is **2,112** — the
declaration is **2.6x** the honest one. Because `warning = health_target - quantum`, an inflated
quantum pushes the `ok → warning` boundary **down**: this surface scored `warning` a full **3,384 B**
earlier than its own history warrants, on a Tier-1 read re-injected verbatim after every compaction.
The frozen number was not buying slack — it was **manufacturing the debt** that leg `C2` then
required an owner for. Re-derived by hand as well as by
instrument: the 14 growth deltas sorted are `[32, 197, 205, 241, 258, 277, 331, 339, 423, 423, 812,
1753, 2112, 5496]`, nearest rank picks index `ceil(0.9*14)-1 = 12` → **2,112**, and the **5,496** is
`f9e1c61b` — `BOOTSTRAP-READ-CONTRACT.1`, the restructure [`0049`](0049-the-bootstrap-read-is-scoped-to-the-work.md)
records. That is the **migration tail** `--update-profile` names in its own footer, not an ordinary
update.

**So the trigger is:** a quantum whose pin-time sample was **below** the estimator's floor and whose
live sample is now **at or above** it must be re-derived. Both terms are deterministic and come from
`git log`; neither reads a clock, and neither reads the surface's current size.

### (b) The trigger needs one declared field, and the field is the repair's shape

`transaction_quantum` declares its **output** (`update_p90_bytes`) and not its **input**. Without the
input, the pin-time sample is recoverable only by archaeology — a `git worktree` at the pinning
commit, which is what [`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
§(b) had to do for `docs/evidence/` — and a check may not run archaeology per record per invocation.

So a measured quantum declares **`sample_growth_commits`** beside `update_p90_bytes`. This is not a
new mechanism: it is `docs/evidence/`'s `fixed_lines` on a second subject, the field
[`0086`](0086-a-health-target-is-the-rollover-trigger-and-a-derivation-that-omits-a-mandated-component-is-incomplete.md)
§(b) singled out for declaring what a derivation **costed** rather than only what it concluded.

### (c) Two field-free proxies were derived, measured against all 10 records, and REJECTED

Reported as readily as the positive, because a rejected candidate that is not written down gets
re-derived by the next session.

1. **`declared == live max AND declared != live p90`.** Fires **1 of 10** today — exactly
   `session-bootstrap` — and **0 of 10** after this commit's repair; it is silent on the **7** records
   still below the floor (where declared, live p90 and live max legitimately coincide) and on
   `readme` (declared **1,426** = live p90, live max 4,931). Zero false positives on today's
   population. **Rejected on a hole rather than on its rate:** it goes silent the moment a *larger*
   update lands, because the frozen value is then neither the max nor the p90 — so it can see the
   defect only while the defect is also freshest, which is the opposite of what a ratchet is for.
2. **`declared > live p90`, restricted to above-floor samples.** Fires **2 of 10**: `session-bootstrap`
   at **2.6x**, and `task-tree-index` at **1,889 vs 1,772** — **6.6 %** over **457** observations,
   which is ordinary percentile drift on a large sample and not this class. Separating them needs a
   tolerance, and a tolerance picked by eye is the fit [`0036`](0036-readme-landing-page-restoration.md)
   §(c) and [`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c) forbid.

### (d) It belongs in a check, and the check does not land in this commit

The assertion is structural and cheap: for every record whose `transaction_quantum.source` is
`measured`, if the declared `sample_growth_commits` is below `_percentile_floor(0.9)` **and** the live
growth-commit count is at or above it, the quantum is stale and must be re-derived.

It cannot land yet, because **1 of 10** records carries the field after this commit. Registering a
check on a set it would fail is what `0085` declined to do for exactly this reason, and `-3.49`
already holds that precedent. The backfill plus the assertion is registered as `-3.58`.

### (e) What this record does NOT license

- **No target, ceiling or `rollover_required` moves.** `warning` moves because it is *derived* —
  `warning = health_target - quantum` on **13 of 13** aggregate records (`0086` §(a)) — and the
  quantum is the only term that changed: **11,528 → 14,912 B**, **172 → 222** lines, against an
  unchanged target of **17,408 B / 260** lines and an unchanged ceiling of **23,552 B / 352** lines.
- **No re-derivation from the surface's current size.** `0086` §(b)'s separating test holds: the
  actual (**13,141 B / 196** lines) is **no input** to 2,112, which comes from `git log` through
  `--update-profile`. A term corrected from the actual is a fit; this one cannot be.
- **No licence to lower a quantum because lowering it helps.** The correction moves the
  `ok → warning` boundary **up** by 3,384 B and that is exactly what discharges this record, so the
  act looks self-serving and must therefore rest on a ground that does not mention the outcome: the
  pin was taken inside a zone where the estimator provably could not distinguish a percentile from a
  maximum, and the sample has since left that zone. A quantum measured above the floor may **not** be
  re-derived because its milestone is inconvenient.

## Consequences

- **`session-bootstrap`'s transition debt is DISCHARGED, and the mechanism said so rather than the
  author.** `compliance_state()` called directly returns `('aggregate_axes', 'ok')` under the
  corrected quantum, which is [`0084`](0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
  §(c)'s exit condition; leg `C2` then requires no `transition_debt`, and would have **breached** on
  one left standing, since its `remediation_owner` becomes a `done` node in this same commit. The
  record is removed. `--debt` falls **15 → 14** records.
- **The two blockers were jointly sufficient and individually not.** `-3.55` cleared
  `max_line_bytes` (**479 → 337** against a 384 target) and left `lines`/`bytes` at `warning`; this
  commit clears those two and leaves nothing. Neither leaf could have discharged the record alone,
  and the second one performs the discharge — which is what both acceptances said in advance.
- **`sample_growth_commits: 14` is declared on the record this commit rewrites**, so the trigger has
  one member to read on the day it is written.
- **The honest limit, stated rather than left to be discovered:** this record governs a quantum
  frozen **too early**. It says nothing about one that should drift **upward** as a surface's
  contract legitimately grows — `task-tree-index`'s 6.6 % is that class, it is measured here, and it
  is deliberately left unruled. Nothing in the registry re-derives a quantum in that direction
  either, and no candidate for it was found that does not need a tolerance.
