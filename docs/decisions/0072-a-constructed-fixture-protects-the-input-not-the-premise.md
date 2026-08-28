---
id: a-constructed-fixture-protects-the-input-not-the-premise
title: A constructed fixture protects the INPUT, not the PREMISE — every control that went RED was pinned to a live fact about the repository, and a control is the one artifact here with no watcher
answers:
  - "why did four negative controls go red at once"
  - "what does rung R1 actually protect a control from"
  - "how do I write a control row that will not go stale"
  - "what is scripts/sweep_controls.py"
  - "how do I fire every control in this repository"
  - "should a control assert a measured value or an invariant"
  - "what watches the negative controls"
  - "why is a control allowed to be red for weeks without anyone noticing"
date: 2026-08-15
status: accepted
tags: [claim-verification, gate-quality, negative-control, measurement, honest-limits, task-tree]
evidence: "scripts/sweep_controls.py (the instrument, 19 rung-R1 --self-test rows); docs/tasks/CLAIM-VERIFICATION-ADOPTION.md (the owning tree, leaf .1c); docs/decisions/0047-negative-control-carrier-is-the-mutation.md (the rung table this record refines); docs/decisions/0071-a-provenance-tag-is-a-self-tick.md (the 0-of-27 reach measurement this record explains the cost of); docs/decisions/0033-shadow-enumeration-classification.md (a pinned literal that mirrors a derivable set); docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md (the unobserved-layer shape, one level down); docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md (the seal that moved two of the four premises); TOOLBOX.md §6"
reverify: "python3 scripts/sweep_controls.py --self-test; echo selftest-exit=$?; python3 scripts/sweep_controls.py; echo sweep-exit=$?; echo searched-surfaces=$(git ls-files scripts/check_doctrines.sh .githooks .github/workflows | grep -c .); echo control-modes-invoked-at-e3-e4=$(grep -rl -- '--self-test' scripts/check_doctrines.sh .githooks .github/workflows 2>/dev/null | grep -c .)   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so legs 2 and 3 were unreachable until REVERIFY-EXECUTABILITY.6c4. LEG 3 CARRIED THREE DEFECTS, AND THE THIRD WAS ONLY VISIBLE ONCE THE FIRST TWO WERE FIXED. ONE: its inner grep pattern held a DOUBLED backslash, correct only under a YAML unescape nothing here performs, so it matched 0 paths where the single backslash matches 11 -- the outer search silently narrowed to check_doctrines.sh ALONE, and a clean reading over a universe of one looks exactly like a clean reading over the real one. TWO: the claim is an ABSENCE, and a grep that matches nothing exits 1, so the leg reported FAILURE on the outcome it asserts -- 0057 shape, found again. THREE, AND IT IS 0115 CLASS: the predicate had the WRONG SUBJECT. Corrected, it searched the registered checks OWN SOURCE and fired, because check_live_doc_containment.py DECLARES a --self-test flag -- which is normal and expected. A check DECLARING a control mode is not E3 running one. The leg now searches the surfaces that ARE E3 and E4 -- the driver, .githooks and .github/workflows -- and reports TWO COUNTS rather than an exit code, so a vacuous search cannot read as a clean one and no outcome is conflated: searched-surfaces is the anti-vacuity floor and must be non-zero, and control-modes-invoked-at-e3-e4 is the claim and must be 0. READ S0 FIRST IN LEG 1. Rows S2 (delete the subject), S3 (class precedence, so the three counts still sum) and F6 (the recursion guard) are the load-bearing ones. LEG 2 expects every executable GREEN and all five finding classes empty. DO NOT PIN THE EXECUTABLE COUNT: the universe is derived from git ls-files and grows with every control added -- 27 when this leaf was picked, 31 when it ran, a dated observation per 0114. What this record claims is not a number but a SHAPE, falsified the day a control goes RED for a defect in its subject rather than a moved premise. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c4 per 0056; this record prose is UNTOUCHED."
---

# 0072 - `CLAIM-VERIFICATION-ADOPTION.1c`: a constructed fixture protects the input, not the premise

# Context

`CLAIM_VERIFICATION.md` §7 item 4 is one instruction: *"fire every control: run each
against a known-bad input and confirm it goes RED. Delete or fix any that cannot."*
[`0071`](0071-a-provenance-tag-is-a-self-tick.md) had already measured why that step is
worth running here rather than assumed: **0 of 27** control modes execute at E3 or E4, so
a control's own health is observed only when a human runs it.

The owning leaf predicted a weak result — *"every control here is written to discriminate an
exit code and most assert the unmutated tree silent first, so the expected result is
mostly-green"* — and named the one class worth the sweep: a control **RED on the unmutated
tree that nothing re-runs.** This repository had met that class three times.

The universe is **derived from `git ls-files`**, never typed: `control_*.{sh,py}` (13),
`probe_*`/`reverify_*` (3), and any tracked `*.py`/`*.sh` whose text declares `--self-test`
(15) — **31 executables**, disjoint and precedence-ordered, against **27** when the leaf was
picked (`.1a` and `.1b` added three; this leaf's own instrument is the fourth).

**4 went RED.** No executable was BROKEN, none returned `negative_control.sh`'s *exit 9*, and
none left the tree dirty. **All four failed for the same reason, and it is not the reason any
of them was written to fail.**

# Decision

**(a) The finding: rung R1 protects a control's INPUT from silently not landing. It does
nothing for its PREMISE.** [`0047`](0047-negative-control-carrier-is-the-mutation.md) ranks a
constructed fixture, an in-process rebinding or a `git show HEAD:` baseline above a file
mutation because those have no *match* step, so *the experiment did not run* cannot occur.
That is true and it is narrower than it reads. A control also carries **premises** — facts
about the repository its rows assert against — and those go stale in place, silently, with the
fixture still perfectly constructed. Every one of the four:

| Control | The pinned premise | What moved it |
|---|---|---|
| `control_authority_declarations.sh` | rows `G2b`/`G2f` mutate a registry literal `"index_entries": 70` | `0071` landed ⇒ the collection measures **71**, so the substitution stopped matching (**exit 9**) — *and* the registry's own declaration was stale, so the subject was RED before any row ran |
| `control_pointer_staleness.sh` | row `B` names `UNGATED-PRACTICE-AUDIT.5` as *"a leaf this repository records as `pending`"* | that leaf closed ⇒ the row asserting *a fresh pointer stays silent* was pointed at a `done` leaf |
| `control_task_collection_seal_probe.py` | row `M` asserts the OWNER departure cost is **0** for the terminal set | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` was **sealed** with 17 registry owners naming its leaves ⇒ **17** |
| `control_task_part_pressure_probe.py` | row `U8` asserts a `+1 / −1` delta, i.e. *exactly one part is sealed* | a second tree was sealed ⇒ the real move is 2 → 0 sealed, 0 → 2 triggered |

The third row is the sharpest, because the repair was already half-applied: `.16b1`
de-pinned the *open*-set figure with an explicit note that a hardcoded count *"is a shadow of
the registry's owner set on all three of decision `0033`'s tests"* — and left the **terminal**
zero pinned beside it. It survived only while every registry owner happened to live in an open
tree. **A premise is hardest to see when it currently reads `0`.**

**(b) The repair is always the same: assert the invariant, never the value.** Not one of the
four was repaired by weakening what went red — the leaf forbids that — and none by re-pinning
to today's number:

- **derive the literal** — `control_authority_declarations.sh` now reads `index_entries` out of
  the registry it mutates, so the row moves with the collection;
- **derive the subject** — `control_pointer_staleness.sh` now picks the first `done` and first
  `pending` leaf from the trees on every run, floored at **exit 2** if either is missing;
- **assert a partition** — row `M` now requires `terminal + open == universe` over one shared
  universe, which is *strictly stronger* than the old `0 / nonzero` pair as an anti-dead-leg
  test (a leg constant at `0` fails it, and so does one constant at the universe) and cannot
  go stale, because every term moves together. Measured 17 + 5 = 22;
- **assert direction plus landing** — row `U8` now requires that the neutering removed every
  seal, that strictly more parts trigger without it, and that something was sealed at all.

**The exact identity was available twice and refused both times.** *"Terminal rises by exactly
the sealed count"* holds today only because both sealed parts happen to exceed the trigger;
adopting it would swap one coincidence for another. **A relation that is true by construction
outranks one that is true by arithmetic on today's tree.**

**(c) Why nothing caught any of this, and why that generalizes.** A control is the one artifact
in this repository with **no watcher**. Every other class has one: doctrines run at E3/E4,
snapshots at `cargo test`, derived artifacts are regenerated by the pre-commit hook. Controls
are deliberately outside the driver — `0071` measured **0 of 27** modes reaching it, and this
sweep re-derives **0 of 31** — so a control's staleness is unobservable by construction. That
is [`0057`](0057-the-un-bypassable-layer-is-unobserved-by-construction.md)'s shape one level
down: the thing that certifies everything else is the thing nothing certifies.

**(d) Registered as an instrument, NOT as a twelfth doctrine, and the reasons are structural
rather than a preference.** `scripts/sweep_controls.py` reports a **wall-clock** column, which
`DOCTRINE_ENFORCEMENT.md` §4(3) forbids in a registered check; and one member alone costs
**162 s**, which §4(7) defers out of pre-commit. Its exit code is nonetheless a *verdict about
the control surface* (`1` = at least one control needs fixing or deleting) rather than
instrument health, so it is wirable later without redesign. Whether anything **should** watch
this class stays the owning tree's registered Open Question, and
[`0047`](0047-negative-control-carrier-is-the-mutation.md)'s preference for removing the need
over watching harder is exactly what (b) does.

**(e) The instrument's own defect, caught by its own derivation before it ran once.** The first
draft was named `control_sweep.py`, which put it in the `control` class of the universe it
derives — invoked with no mode flag, i.e. in its **live** mode, sweeping itself forever. The
`--list` output showed it. The repair is the name, backed by a `CONTROL_SWEEP_ACTIVE` guard so
a later rename fails loudly at exit 2 instead of hanging. **An instrument that enumerates a
class it belongs to must say which member it is.**

**(f) A second self-correction, in the direction that flattered nothing.** The sweep's first
cut read two green probes as **DISAGREEING** — exit `0` while the report shows a failure —
because it had no `PASS=n FAIL=m` summary shape, so the parse failed, the `fail_lines` fallback
ran, and `PASS=34 FAIL=0` contains the token `FAIL`. A fallback firing because the authority
was never consulted is the vacuity trap one level up. The summary now decides wherever one
exists; the fallback is reached only in its absence, and both live counter-examples are
`--self-test` rows.

**(g) A finding that looked new was already owned, and checking cost one grep.** The seal-probe
row exposed **17 registry owner ids resolving into a sealed tree, 13 of them `pending`** — a
remediation owner that cannot act. That is real, and it is
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.22`'s subject already, registered at `-2.2` from a
wider census (**42** owner/`remediation_owner` fields). Registering a second leaf would have
been the duplicate `feedback_full_factorization` forbids, published under the flattering
label *new finding*. `CLAIM_VERIFICATION.md` §4's auditor's asymmetry says a re-derivation that
appears to contradict the record carries the heavier burden — here it did not contradict it at
all; it re-found it.

# Consequences

- **Writing a control:** state its premises and ask of each *"is this a fact about the
  predicate, or a fact about today's tree?"* Derive the second kind. A pinned value is
  admissible only where it is pinned **by contract** — a grandfathered set, a frozen baseline,
  a digest — and then it must be pinned by digest so it can only shrink.
- **`scripts/sweep_controls.py` is the re-runnable form of §7 item 4** and is catalogued in
  `TOOLBOX.md` §6. Run it after any change that seals a tree, lands a decision record, or moves
  a declared registry number — the three events that moved these four premises.
- **The honest limit, stated rather than discovered:** the sweep proves each control **runs and
  reports**. It does not prove the rows still exercise their subject; that is
  `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject and re-run it*, which is per-control work
  and not a sweep. A control whose fixture has drifted away from what it models passes here
  exactly as it did before.
- **Nothing re-runs this sweep either.** It is the class it exists to find, one level up, and
  saying so is the point rather than an apology.

---

# CORRECTION, ADDITIVE — `2026-08-16`: it is THREE of four, not four of four

**The claim.** This record's §(a) presents four RED controls as one class, and the finding was
reported to the owner as *"all four failed for one reason — and none of them for the reason it
was written to fail."* **That is false for `control_authority_declarations.sh`, and the
correction is a distinction rather than a hedge.**

**What that control actually reported**, re-read from the run rather than from memory:

```
PRE  FAIL  the check is already nonzero (exit 1) on an unmutated tree —
           every row below would 'fire' for a reason unrelated to its mutation
```

It exited at its **PRE row — the saturated-instrument guard — which is exactly what that row
is written to do** when its subject is already red. So it failed *precisely* for the reason it
was written to fail. Its subject was red because `docs/live-doc-registry.json` declared
`index_entries: 70` while the collection measured **71**, `0071` having landed without
refreshing it: **a stale declaration, caught by the mode that owns it.** That is a gate
working, not a blind spot — the opposite of the class the other three belong to.

**The pinned literal in that control was real but LATENT.** Rows `G2b`/`G2f` did carry
`"index_entries": 70`, and it would have returned `negative_control.sh`'s **exit 9**. The sweep
never reached those rows, because PRE aborted first. That leg was demonstrated **afterwards,
by a hand-run probe**, and §(a)'s table leads with it — presenting a leg that did not fire as
though it were the observed failure.

**So the accurate scoreboard is: 3 of 4 pinned premises, 1 stale declaration its own gate
caught.** Everything downstream is unaffected: all four repairs are correct, all four are
negative-controlled, and the transferable rule — **assert the invariant, never the value** —
governs the stale declaration exactly as it governs the three premises.

**Why the error is worth recording rather than quietly narrowing.** *Four of four* is a
rounder number than *three of four*, and the fourth case was folded in by describing it with
the leg that matched the pattern instead of the leg that fired. **A sweep's headline must be
derived from what each member REPORTED, not from what its subject turned out to share** —
which is `0071` §(d)'s *number from a different surface*, arriving as a **cause** rather than
as a count.

**Landed bytes are not rewritten** (`0038`, `0031`, the `0056` treatment); §(a) and its table
stay as written, and this section is the correction.

## The correction's OWN legs — named `2026-08-16`, and leg 3 had to be repaired

The correction above quoted the sweep's transcript as its evidence. **That transcript lives in
`.cache/sweep-controls/`, an ignored directory** — which is `CLAIM_VERIFICATION.md` §7 item 3's
breach class verbatim, in a correction written days after `CLAIM-VERIFICATION-ADOPTION.1f`
disposed of four instances of it. Re-grounded on **tracked** sources only:

- **Leg 1 — RE-DERIVE, from the tree rather than from a log.** *(a)* The PRE guard aborts
  before any row can run: `scripts/control_authority_declarations.sh:124-126` prints
  `PRE FAIL … already nonzero` and then `exit 1`. *(b)* Its subject was genuinely nonzero at
  that commit, and both sides are recoverable:
  `git show b84554d^:docs/live-doc-registry.json` declares `"index_entries": 70` while
  `git show b84554d^:docs/decisions/INDEX.md | grep -c '^| \[00'` returns **71**. A declared
  70 against a measured 71 is exactly what `--authority` fails on. **Together (a) and (b)
  establish the PRE abort without reading any untracked file.**
- **Leg 2 — FALSIFY.** The competing reading is that the control failed on its *pinned literal*
  after all — that `G2b`/`G2f` exit-9'd and PRE was incidental. It is refuted by (a): PRE
  `exit 1`s **before** the first `row` call, so no row could have run. The pinned literal was
  therefore latent, not fired, which is precisely the distinction the correction turns on.
- **Leg 3 — DURABILITY.** Every command above reads tracked blobs through `git show`. The
  original transcript remains in `.cache/` and is now **evidence of nothing**, correctly.

**What this does NOT claim.** It does not claim the other three diagnoses moved — they were
each negative-controlled in-slice at `.1c` and are untouched. And it does not claim the
scoreboard *3 of 4* is itself gated: no instrument here counts failure causes, so that figure
is prose, and prose is the population both of this record's corrections landed in.
