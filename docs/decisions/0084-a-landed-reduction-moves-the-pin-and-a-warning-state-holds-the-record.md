---
id: a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record
title: A landed reduction MOVES the pin, and a `warning` state HOLDS the record — when a transition-debt baseline ratchets down, and what actually discharges a debt, both answered by running the checker rather than by reading the doctrine
answers:
  - "when should a transition debt's baseline be re-pinned downward"
  - "may a debt baseline be lowered in the same commit as the reduction that licenses it"
  - "what discharges a transition-debt record"
  - "does reaching a surface's health target discharge its transition debt"
  - "why does --debt still report OVER after a repair that makes the surface fit"
  - "why is docs/evidence/ +ALLOW OVER when its drift is zero"
  - "is a health target a healthy resting place for a live document"
  - "what is wrong with a transaction quantum measured over a young surface"
  - "must a surface past its target carry a transition debt"
date: 2026-08-18
status: accepted
tags: [live-document-containment, transition-debt, ratchet, discharge, measurement, honest-limits, feedback-full-factorization]
evidence: "scripts/live_doc_inventory.py --debt (_debt_row's +ALLOW verdict and its stale-headroom clause) and --update-profile; scripts/check_live_doc_containment.py leg C2 and compliance_state() (the mechanism that actually decides whether a record may be discharged, called directly rather than read); docs/live-doc-registry.json (the readme and docs/evidence/ transition-debt records); LIVE_DOCUMENT_SIZE_CONTAINMENT.md (the transition-debt paragraph and the warning-capacity sentence); commit 962ca61 (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.38, the atomic content reduction this ruling acts on); a git worktree at 5d92644 re-running --update-profile at the docs/evidence/ pinning commit."
reverify: "python3 -c 'import sys,json;sys.path.insert(0,sys.argv[1]);import check_live_doc_containment as C;reg=json.load(open(sys.argv[2]));rec=[x for x in reg[sys.argv[3]] if x[sys.argv[4]]==sys.argv[5]][0];print(C.compliance_state(rec, rec[sys.argv[6]], sys.argv[7]))' scripts docs/live-doc-registry.json surfaces path README.md limits readme; echo state-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?; python3 -c 'import json,sys;r=json.load(open(sys.argv[1]))[sys.argv[2]];print(sum(1 for x in r if ((x.get(sys.argv[3]) or {}).get(sys.argv[4]) or {}).get(sys.argv[5]) is not None and (((x.get(sys.argv[3]) or {}).get(sys.argv[6]) or {}).get(sys.argv[7]) or {}).get(sys.argv[5]) is not None))' docs/live-doc-registry.json surfaces limits health_target bytes milestones rollover_required; echo structural-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. LEG 1 ALSO HAD TO BE REWRITTEN rather than moved: it was held as python3 -c plus escaped double quotes, which is .1 defect and made this field exit 2 at bash parse -- one of the five .6c1 measured as never becoming a command at all, and one of the .4 overlap that this repair discharges in BOTH sets at once. Every string now arrives through argv. LEG 1 expects the aggregate_axes warning state and NOT ok, which is why leg C2 forbids discharging this record today. LEG 2 expects exit 0 with README.md reading baseline and actual equal at drift 0 and its allowance fitting, and exactly ONE record still OVER. LEG 3 IS THE STRUCTURAL CLAIM MADE EXECUTABLE: it counts the records carrying BOTH a health_target byte ceiling and a rollover_required one, which is the 13-of-13 comparison this note used to describe rather than run. THE BASELINE AND THE COUNT ARE DATED OBSERVATIONS per 0114. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0084 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.44`: the pin moves on a landed reduction, the record stays while the state is not `ok`

## Context

[`0083`](0083-a-debt-baseline-ratchets-the-declaration-not-the-measurement.md) ruled **which
quantity** a transition debt's baseline governs: the declaration, not the measurement. It left
two questions its own instance did not pose, and
[`-3.38`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md) (`962ca61`) posed both by
landing the first atomic content reduction since that ruling.

`-3.38` routed `README.md`'s two file-inventory blocks to `CODEBASE_ANALYSIS.md`, taking the
surface **163 → 148 lines / 10,973 → 10,218 B** — inside its declared **156-line / 10,240 B**
health target on every axis. Two things then did *not* happen that a reader would expect:

1. **`--debt` still reported the surface's owned allowance as `OVER`.** The doctrine's
   *"current baseline plus owned allowance must fit below the ceiling"* clause reads the
   **pin**: `10,973 + 1,810 = 12,783` against a `12,288` ceiling. On the **measurement** the
   same arithmetic fits: `10,218 + 1,810 = 12,028`. So a repair that made the surface fit left
   the verdict that says it does not fit exactly where it was.
2. **The debt did not discharge, and the checker — not the author — said so.** Closing `-3.38`
   made the record's `remediation_owner` a `done` node, and
   `check_live_doc_containment.py` leg `C2` blocked the commit by name:
   `UNOWNED: readme's transition_debt remediation owner … is 'done'`.

`-3.38` repointed the owner to this leaf and recorded a ground for keeping the record: that
the doctrine admits a debt for a surface *"already beyond warning or rollover"*, and
beyond-warning still held. **That ground was a reading where a run was available** — the same
failure class [`-3.41`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md) measured three
times in one session. The conclusion survives; the reason is replaced below.

## Decision

### (a) A landed atomic content reduction MOVES the pin — in a later commit, never its own

`README.md`'s baseline is re-pinned **163 → 148 lines / 10,973 → 10,218 B**, `max_line_bytes`
unchanged at **378**, `state_at_pin` `rollover → warning`. Four grounds:

1. **The doctrine's purpose clause names this act.** *"Its baseline cannot increase across
   revisions, but an atomic content reduction may lower it so the ceiling can ratchet down."*
   `-3.38` is one commit performing one routing act; the clause's stated purpose is exactly the
   headroom this reduction paid for.
2. **It is the only act that clears the verdict.** The `+ALLOW` clause reads the pin. No amount
   of further shrinking clears `OVER` while the pin stands at a size the surface no longer has.
3. **It cannot be undone.** `_debt_row` asserts the baseline monotonic **non-increasing**
   against the prior registry revision, so lowering is permanent and safe.
4. **Nothing is lost by doing it now.** `-3.38`'s acceptance verified that its **drift fell**
   against an *unchanged* baseline — re-pinning inside that slice would have made the drift
   trivially `0` and destroyed its own evidence. That evidence is landed and immutable at
   `962ca61` and in the leaf's Verification Log.

**So the rule is a two-commit shape, and the second commit is not an oversight being
corrected:** the reduction lands and is measured against the standing pin; the pin moves
afterwards. A ratchet that fires in the same commit as the thing it measures cannot show that
anything moved.

**The ceiling does NOT ratchet down with it.** `12,288` is `README-GROWTH`'s, derived at
[`0036`](0036-readme-landing-page-restoration.md) §(c) as health target `10,240` + one quantum
`1,810` → next KiB, i.e. **exactly one ordinary update above the target**. The doctrine's
*"reject a ceiling that remains materially above both actual use and the health target"* does
not bite on a ceiling that IS the target plus one update — and this record does not own that
number in any case (`README_POLICY.md` requires a new decision record for a cap change).

### (b) The class has one member, and the other `OVER` is a different defect

`-3.44` was asked to rule the class rather than the instance. **Measured: it is not one class.**
Of 15 transition-debt records, exactly **1** has an actual below its pin (`README.md`), and of
the **2** reading `+ALLOW OVER` the second is not a stale-pin instance at all:

`docs/evidence/` has **drift 0** — nothing to ratchet — and its `OVER` comes from comparing
**incommensurable quantities**: `allowance_bytes` is **11,861**, the *collection's* p90 net
byte delta, while the ceiling it is measured against is **8,192**, a *per-part* ceiling on one
banked digest. Even at an actual of zero the allowance alone overruns that ceiling by 3,669 B.
`0083` already noted that the per-part dimension has no per-part quantum to read; **6 of 7**
per-part records hide the consequence because their ceilings are debt-sized and the verdict
prints `by-constr`, and `docs/evidence/` is the only one whose ceiling is not — so it is the
only place the mismatch produces a verdict at all.

**Its allowance is also a p90 frozen where the p90 IS the max.** Re-derived by execution in a
`git worktree` at the pinning commit `5d92644`: `--update-profile` there read **8 growth
commits, p90 = MAX = 11,861** (`MAX/p90 = 1.0`). The record quoted its own instrument
faithfully. Two growth commits later the live p90 is **2,332**, and `2,960 + 2,332 = 5,292`
would read `fits`.

**Therefore the class rule is narrow and stated as such: a re-pin repairs a stale pin, and
nothing else.** Re-pinning `docs/evidence/` would be fitting a number to a verdict. Its record
stays for [`-3.14`](../tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md), which owns its
max-line axis, and the allowance/ceiling mismatch is registered as `-3.46`.

### (c) What discharges a record — answered by the mechanism, not by the doctrine's entry clause

The entry clause (*"a surface already beyond warning or rollover"*) and the exit clause
(*"the debt exception ends when the migration lands"*) are different sentences, and reading the
exit as the negation of the entry is what `-3.38` did. **The mechanism answers it directly**, so
this is settled by calling it:

- `check_live_doc_containment.py` leg `C2` requires a `transition_debt` for any record whose
  `compliance_state()` is **not** `ok`.
- Called on `README.md` today, `compliance_state()` returns `('aggregate_axes', 'warning')`.

**So discharge is not permitted today; it becomes permitted — and NOT required — when the
surface reads `ok`.** Not required is a measurement too: **4** records (`USER_GUIDE.md`,
`docs/AGENT_INTROSPECTION_SCHEMA.md`, `knowledge-map/FAQ.md`,
`knowledge-map/templates/FACT_TEMPLATE.md`) carry a debt while scoring `ok`/`None`, because
their debts are on the `navigation` dimension that `compliance_state` does not score.

For `README.md`, `ok` means **below the warning milestone on every axis — 128 lines / 8,430 B /
384 B** — which is **20 lines and 1,788 B** below where `-3.38` left it.

### (d) The honest consequence, and it is structural rather than local

**A health target is not a healthy resting place.** Measured across the registry:
`rollover_required` **equals** `health_target` on bytes for **13 of 13** aggregate records, and
`health_target − warning` **equals** the surface's own transaction quantum in all 13. So the
states are: `ok` below `target − quantum`, `warning` in the top quantum below the target, and
`rollover` at or above it. **A surface parked at its declared health target scores `rollover`,
and only a surface a full ordinary update *below* its target scores `ok`.**

That is coherent with the doctrine's own warning-capacity sentence — *"the warning must leave
enough capacity for the largest normal update plus the rollover transaction"* — and it is
stated here rather than discovered later, because it means **the effective compliance target is
`target − quantum`, not `target`**, and a debt entered against a surface designed to sit at its
target can only be discharged by taking it a full quantum below its own design. Whether that is
the intended reading of a *target* is a live question and is **not settled here**; it is
registered as `-3.46` with these measurements attached.

## Consequences

- **`docs/live-doc-registry.json`'s `readme` record is re-pinned** and `--debt` exits `0` with
  `README.md` reading `baseline 10218 / actual 10218 / drift 0 / +ALLOW fits`. `+ALLOW OVER`
  falls **2 → 1** record, and the remaining one is `docs/evidence/`, whose cause is (b).
- **`-3.38`'s registry note is corrected additively** ([`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md)):
  its conclusion (the record stays) holds, and its ground moves from the doctrine's entry clause
  to `C2` + `compliance_state()`. No landed byte is rewritten.
- **A ratchet is now a two-commit shape by rule**, and a session that finds a stale pin after a
  landed reduction should move it rather than treat the standing pin as evidence.
- **Nothing gates the re-pin.** `_debt_row`'s stale-headroom clause only *demands* one when
  `actual + quantum < baseline` — for `README.md` that threshold was **9,163 B** against an
  actual of **10,218**, so a session running only the checker would never have seen this. The
  gap is real and is left stated rather than closed: a predicate that demanded a re-pin on
  *any* drop would fire on ordinary noise, and `0083` already declined a
  `baseline + allowance` bound on a measurement rather than on a preference.
- **The `docs/evidence/` allowance/ceiling mismatch and the `target − quantum` question are
  owned, not reported** — `-3.46`, per the project's *"logging is the first step, fixing is the
  end goal"* directive.
