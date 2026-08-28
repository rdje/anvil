# CONTROL-SURFACE-HEALTH: four controls are RED on the unmutated tree, and every candidate owner is terminal

## Metadata

- Tree ID: `CONTROL-SURFACE-HEALTH`
- Status: `active`
- Roadmap lane: Workflow / gate quality — the control surface
- Created: `2026-08-28`
- Last updated: `2026-08-28`
- Owner: repo-local workflow

## Goal

`python3 scripts/sweep_controls.py` reports **zero RED** on an unmutated tree, so that every
negative control in this repository is able to discriminate the thing it was written for.

## Non-Goals

- **Not a proposal to delete a failing control to reach zero.** `CLAIM_VERIFICATION.md` §7
  item 4 admits *fix or delete*, but a deletion is a ruling with its own argument — a control
  removed because it is inconvenient is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1
  disqualifies, arriving through the back door.
- **Not a reopening of the containment adoption.** Two of the four subjects are containment
  instruments, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5` is capped by
  [`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)
  §(c), which reopens it only when a **registered** check goes RED. A control is not a
  registered check, so that cap is untouched and this tree is the owner instead.
- **Not a proposal to register `sweep_controls.py` as a doctrine.** Its own docstring declines
  that on measurement — the timing column is nondeterministic and several members cost 30–80 s
  — and `DOCTRINE_ENFORCEMENT.md` §4(3) forbids a nondeterministic gate. Whether anything
  *else* should re-run it is `.5`'s question, asked after the four are green.
- **No `src/` change.** Workflow/instrument only ⇒ DUT byte-identical.

## Acceptance Criteria

- Each of the four REDs below is either **repaired** (the control fires on its subject and
  stays silent on the unmutated tree) or **deleted with a recorded argument** naming what
  coverage went with it.
- Every repair is proved by the control itself going green *and* by the row still firing on
  its mutation — a row that passes because it stopped asserting anything is the vacuity
  `DOCTRINE_ENFORCEMENT.md` §9 measures.
- `scripts/sweep_controls.py` reports `RED (0)` on a quiescent tree, and the run that says so
  is recorded with its wall-clock and its member count.
- `.5` states whether anything re-runs the sweep, with the by-product route considered first.

## Task Tree

- ID: `CONTROL-SURFACE-HEALTH`
  Status: `active`
  Goal: `Every negative control in the repository can discriminate its subject on an unmutated tree.`
  Children: `.0` (register the tree), `.1`–`.4` (one per standing RED), `.5` (decide whether anything re-runs the sweep)

- ID: `CONTROL-SURFACE-HEALTH.0`
  Status: `done`
  Goal: `Register this tree: four controls are RED on the unmutated tree, nothing re-runs the sweep that finds them, and every tree that might have owned them is terminal.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The four REDs are named with their exact failure text, and their causation is proved rather than assumed.`
  Verification: `FOUND BY RUNNING THE INSTRUMENT THAT EXISTS FOR EXACTLY THIS, on a quiescent tree, as TOOLBOX.md requires: python3 scripts/sweep_controls.py, 70 executables (control 29, probe 5, selftest 36), 577.3 s. Verdict RED 4, BROKEN 0, NO-RUN 0, DISAGREEING 0, LEFT-THE-TREE-DIRTY 0. CAUSATION PROVED, NOT ASSUMED, because the sweep ran while an uncommitted slice was in the tree and TOOLBOX.md records that a contaminated sweep reports named failures that look exactly like findings: all four were re-run inside a clean git worktree detached at HEAD (9c684b2) and ALL FOUR REPRODUCED with identical counts — 18 passed / 2 failed, 26 rows / 1 failed M1, the same USER_GUIDE.md floor, the same IndexError. So none is caused by the slice in flight, and all four predate it. OWNERSHIP SEARCH RUN RATHER THAN ASSUMED: the five trees naming these scripts are CLAIM-VERIFICATION-ADOPTION (done), NEGATIVE-CONTROL-MODE-FIDELITY (done), WORK-UNIT-ID-DOMAIN-GAP (done), LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4 (sealed) and -5 (deferred but capped by 0104 (c), which reopens only on a REGISTERED check going red — a control is not one). Every candidate owner is therefore unavailable, which is why this is a first mechanism and not a second.`
  Commit: `CONTROL-SURFACE-HEALTH.0 — register four controls RED on the unmutated tree`

- ID: `CONTROL-SURFACE-HEALTH.1`
  Status: `pending`
  Goal: `Repair or retire control_debt_declarations.sh rows G and M, which fail for two DIFFERENT reasons.`
  Acceptance: `Row G reports "the mutation never landed (negative_control apply)" — negative_control.sh exit 9, the experiment did not run, which per 0047 is a fact about the CARRIER and not about the check. Its stated subject is "a navigation verdict naming an axis the pinned baseline does not breach", so the likely cause is that the pinned baseline moved and the row's premise went with it — 0072's finding that rung R1 protects a fixture's INPUT and never its PREMISE, which is the exact class CLAIM-VERIFICATION-ADOPTION.1c repaired in four other controls. Row M expects fires and observes silent on "an EMPTY debt on a surface inside every target: the phantom AND the falsy-{} leg", which is a different failure: the check is silent where the row says it should speak. Each must be diagnosed separately and neither may be repaired by weakening its assertion; a row that passes because it stopped asserting anything is DOCTRINE_ENFORCEMENT.md §9's vacuity. State for each whether the CHECK regressed or the ROW's premise expired.`
  Verification: `pending`
  Commit: `pending`

- ID: `CONTROL-SURFACE-HEALTH.2`
  Status: `pending`
  Goal: `Repair control_task_index.py row M1 — a rollover link that resolves in one direction and not the other.`
  Acceptance: `M1 expects (True, True, 90) and observes (False, True, 90): "every rollover link resolves in BOTH directions (5 chain links, 6 members in a chain), and every other member reports none". The FORWARD direction fails while the reverse holds, and the member count is unchanged, so this is a broken link and not a miscount. docs/tasks/TEMPLATE.md fixes the contract — a sealed tree carries Sealed: and Successor:, the successor carries Continues:, and ENUMERATION-PARITY holds both against docs/TASK_TREE_INDEX.md's Continuation column — so the repair must say WHICH link is one-directional and whether the defect is in the tree files or in the row's expectation. Note the ordering hazard: ENUMERATION-PARITY is green today, so whatever M1 sees is something the parity pair does NOT assert, and finding that gap is the leaf's real output.`
  Verification: `pending`
  Commit: `pending`

- ID: `CONTROL-SURFACE-HEALTH.3`
  Status: `pending`
  Goal: `Discharge collection_bound_operation_probe.py's floor: USER_GUIDE.md is selected by the registry as a collection but carries no RETIREMENT entry.`
  Acceptance: `The floor's own words are "a collection whose retirement state nobody has described cannot be measured, and skipping it would report a smaller class than exists" — so it is a FLOOR firing correctly on a missing declaration, not a broken control, and the repair is in docs/live-doc-registry.json rather than in the probe. Must decide what USER_GUIDE.md's member-bound operation actually IS before writing one: it is a maintained_reference whose length tracks the product surface (0040 class B2), so the answer may be that it has no retirement and that this must be DECLARED rather than left absent. A record with no limit is unmeasured, never compliant — the registry's own header — and the same rule applies to an absent retirement.`
  Verification: `pending`
  Commit: `pending`

- ID: `CONTROL-SURFACE-HEALTH.4`
  Status: `pending`
  Goal: `Fix the sweep's classification of reverify_0105_leg1.py, which crashes on argv[1] and is reported as RED rather than BROKEN.`
  Acceptance: `Two defects, and the second is the one that generalizes. (a) sweep_controls.py invokes the script with NO arguments and it raises IndexError on sys.argv[1]; either it takes a default or the sweep must pass what it needs. (b) THE CLASSIFIER: an uncaught Python exception exits 1, and 1 is the sweep's code for "the control ran and something failed" — so a crash is indistinguishable from a verdict, and this run reported BROKEN/UNKNOWN as 0 while holding a traceback. That is exactly the conflation TOOLBOX.md §6 records costing control_markdown_tables.sh four unearned PASSes, arriving in the sweep's own reader. A traceback on stderr is a cheap discriminator and there may be better; whatever is chosen must be controlled, because a classifier nobody has watched misfire is a self-tick.`
  Verification: `pending`
  Commit: `pending`

- ID: `CONTROL-SURFACE-HEALTH.5`
  Status: `pending`
  Goal: `Decide whether anything re-runs the control sweep, with the by-product route considered before any mechanism.`
  Acceptance: `Deliberately LAST: deciding what re-runs a sweep while four of its members are RED would pin a schedule to a broken baseline. The sweep's own docstring already declines doctrine registration on measurement (nondeterministic timing, 30-80 s members, DOCTRINE_ENFORCEMENT.md §4(3)), so a mechanism here must be something other than a registered check — a COMMIT.md step like ci_verdict.sh and pin_freshness.sh, a periodic obligation, or recorded acceptance. Recorded acceptance is a legitimate outcome. Must state the measured cost of the class it would prevent: how long these four had been RED, which is derivable from git and is not asserted here.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CONTROL-SURFACE-HEALTH.3` | `pending` | **First, because it is the only one whose diagnosis is already complete.** The floor names its own subject and its own repair surface — a missing declaration in the registry, not a defect in the probe — so it needs a ruling on what `USER_GUIDE.md`'s retirement *is*, and no archaeology first. |
| 2 | `CONTROL-SURFACE-HEALTH.4` | `pending` | Next, because half of it is a defect in the **reader** every other leaf's verdict passes through: while a crash reads as RED, the sweep cannot be trusted to tell a broken control from a firing one, and `.1`/`.2` are read through it. |
| 3 | `CONTROL-SURFACE-HEALTH.2` | `pending` | A single, well-localized row with a one-directional link and an unchanged member count. Ordered before `.1` because it is one row with one expected value, where `.1` is two rows failing for two different reasons. |
| 4 | `CONTROL-SURFACE-HEALTH.1` | `pending` | Last of the four repairs: row G's carrier returned `exit 9`, so the *experiment did not run* and the diagnosis has to start by re-establishing a premise that has moved. |
| 5 | `CONTROL-SURFACE-HEALTH.5` | `pending` | Deliberately last — see its Acceptance. A schedule pinned to a red baseline is worse than none. |

## Decisions

- `2026-08-28` (registration): **Registered rather than reported.** The standing directive is
  that a defect is handled only when a tree owns it
  ([`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(a)/§(f)), and
  the owner's own policy is that logging is the first step and fixing is the end goal. Four
  REDs named in a session summary and left there is the disposal §(f) forbids.
- `2026-08-28` (registration): **Causation proved before registering.** `TOOLBOX.md` §6 records
  a sweep launched against a tree still being edited reporting **2 RED** and **4 dirty** that
  all passed on a quiescent re-run — *"it looks exactly like a finding, and chasing it costs
  more than the sweep saved."* So every RED was re-run in a **clean worktree detached at
  `HEAD`**, and all four reproduced with identical counts. Registering four contaminated
  verdicts would have been worse than not sweeping.
- `2026-08-28` (registration): **A first mechanism, not a second.** Ownership was searched, not
  assumed: all five trees naming these scripts are terminal, and the one that is merely
  `deferred` is capped by `0104` §(c) on a condition a control cannot satisfy. Had any been
  open, this work would have gone there.
- `2026-08-28` (registration): **The four are not one act.** They fail for four different
  reasons — an expired premise, a silent check, a correctly-firing floor over a missing
  declaration, and a crash misread as a verdict — so they are four leaves, ordered by whether
  their diagnosis is already in hand rather than by size.

## Open Questions

- **How long has each been RED, and did any land red?** Derivable from git by replaying each
  control at the commits that touched its subject, the way `.3`'s parity replay was done in
  `BOOTSTRAP-READ-CONTRACT`. Not asserted here, because an unmeasured duration in a
  registration is the stale-on-arrival number `0051` rules against. It is `.5`'s input.
- **Does a RED control disable its own evidence for the leaves that cite it?** `TOOLBOX.md` §10
  records exactly that happening — while `--authority` was red, `control_authority_declarations.sh`
  refused to run at all and none of its rows could discriminate anything for four commits. Whether
  any *landed* verification in this repository rests on a control that was red at the time is a
  real question and is deliberately not opened here.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-28` | `.0` | `python3 scripts/sweep_controls.py on a quiescent tree: 70 executable(s) — control 29, probe 5, selftest 36 — 577.3 s. RED 4; BROKEN/UNKNOWN 0; NO-RUN 0; DISAGREEING 0; LEFT THE TREE DIRTY 0. All four re-run in a clean git worktree detached at HEAD (9c684b2) and all four REPRODUCED with identical counts, so causation is proved rather than assumed and none belongs to the slice that was in flight. Ownership searched across the five trees naming these scripts: all terminal, and the deferred one is capped on a condition a control cannot meet. Registration is docs-only.` | `registered` (docs-only; DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` (registration) | `CONTROL-SURFACE-HEALTH.0 — register four controls RED on the unmutated tree` | Docs-only; no work leaf executed yet. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)), required because `.githooks/commit-msg` rejects a subject naming no leaf and `--authority` fails a subject whose id resolves against nothing. |

## Changelog

- `2026-08-28`: **Created, from a sweep run as the closing check of an unrelated leaf.**
  `scripts/sweep_controls.py` exists to find *"a control that is RED on the unmutated tree and
  that nothing re-runs"*, and it found **four** — `control_debt_declarations.sh` (rows G and M,
  failing for two different reasons), `control_task_index.py` (row M1, a rollover link
  resolving in one direction only), `collection_bound_operation_probe.py` (a floor firing
  correctly on a `USER_GUIDE.md` retirement declaration that does not exist), and
  `reverify_0105_leg1.py` (a crash on `argv[1]` that the sweep classifies as RED rather than
  BROKEN). **Causation was proved in a clean worktree at `HEAD` before anything was written
  down**, because `TOOLBOX.md` §6 records a contaminated sweep producing named failures
  indistinguishable from findings. **Every candidate owner is terminal**, which is what makes
  this a tree rather than a leaf on an existing one.
