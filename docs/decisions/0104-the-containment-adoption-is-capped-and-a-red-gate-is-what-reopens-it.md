---
id: the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it
title: The live-document containment adoption is capped by owner directive — every leaf is deferred, no id is retired, and reopening requires a REGISTERED doctrine check to go RED rather than a census finding
answers:
  - "why is the live-document containment adoption capped"
  - "may I pick a leaf from LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5"
  - "what reopens a capped task tree"
  - "what does strictly needed mean for reopening containment work"
  - "how much of ANVIL's frontier was governance work"
  - "is a census finding enough to open a task-tree leaf"
  - "was the containment strategy retired when the tree was capped"
  - "why did a doctrine-adoption tree keep generating leaves"
  - "how do I cap a task tree without deleting its ids"
  - "which lanes have workable leaves after the cap"
date: 2026-08-26
status: accepted
tags: [owner-directive, task-tree, live-document-containment, scope, measurement, doctrine-enforcement, honest-limits]
evidence: "scripts/lane_frontier_census.py (the measurement that produced the directive — 79 workable leaves over 96 trees, Workflow 71 of 79, this tree alone 62, against Capability 2 / Quality 1 / Usability 0); the triage run recorded in LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65's Verification (each open leaf's subject resolved through its ADOPTED FROM chain and matched against the 13 check paths and 12 ids READ FROM scripts/check_doctrines.sh: 44 naive, 25 on subject text, a 1.8x over-count); TOOLBOX.md section 11 (a mention is not an invocation, measured at 3.7x on a different subject, and `0 of 27 control modes execute at E3 or E4`); TOOLBOX.md section 8 (a census reporting a comfortable zero because its extractor matched nothing — hit twice while producing this triage); docs/TASK_TREE.md Status Vocabulary (`deferred` = deliberately postponed with an explicit consequence, and it is NOT terminal); decisions 0058 (a resolution table cannot be archived by removal), 0062 section (c) and 0064 section (d) (a boundary operation changes no node record), 0041 (owner standing directives are recorded in layer C, quoted and never reworded), 0033/0038 (a landed record is not reworded), 0102 (the read-path trigger, whose own honest limit measured this tree minting parts 1.86x more often)."
reverify: "python3 scripts/lane_frontier_census.py; echo lanes-exit=$?; python3 scripts/frontier_integrity.py; echo frontier-exit=$?; python3 scripts/index_frontier_agreement.py; echo index-exit=$?; grep -c '^- ID: .LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5\.' docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md; echo ids-exit=$?; python3 scripts/live_doc_inventory.py --debt; echo debt-exit=$?; python3 scripts/live_doc_inventory.py --authority; echo authority-exit=$?; python3 scripts/check_live_doc_containment.py; echo containment-exit=$?; bash scripts/check_doctrines.sh; echo doctrines-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so every leg after the first was unreachable until REVERIFY-EXECUTABILITY.6c5, and the id grep needed rewriting rather than moving: it carried a DOUBLED backslash before the segment dot -- harmless while inert in a comment, a pattern that matches nothing the instant it enters the command region (REVERIFY-EXECUTABILITY.9's class, .6c3's finding on 0063) -- and a literal backtick, which the shell would have run as command substitution. Single backslash, and the backtick is now a dot. Expect LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5 to contribute 0 workable leaves and to appear under no WORKABLE lane; THE STABLE CLAIMS ARE THE SHARES AND THE DIRECTION, never a repository total that moves with every registered leaf. Then 0 violations, 0 drifts, and the ids still RESOLVABLE, which is what separates a cap from a retirement -- the count is a DATED OBSERVATION (0114) and it grows: this field pinned 64 and reads 68 on 2026-08-28, because .66a and .66b registered nodes after the cap. The direction is what this record asserts: no id ever LEAVES. Then --debt, --authority and the containment checker all 0, every remediation_owner pointing at a deferred-but-present leaf; then all 12 doctrines PASS. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0104 - LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.65: the cap

## Context

**Owner directive, `2026-08-26`, verbatim: *"Capt it. reopen it unless strictly needed."*** Quoted
rather than reworded ([`0041`](0041-owner-standing-directives-recorded-in-layer-c.md)
non-license 1). It answers the owner's own prior question — *"I understood ANVIL was feature
complete, so what are you doing?"* — and the reading executed here is **cap the containment
adoption; do not reopen it unless strictly needed.**

The question was fair and the measurement is why. `scripts/lane_frontier_census.py`:

| Family | Workable leaves | Share |
| --- | ---: | ---: |
| **Workflow** (doctrine / gate / containment) | **71** | 89.9 % |
| Live-doc hygiene | 5 | 6.3 % |
| **Capability** | **2** | 2.5 % |
| **Quality** | **1** | 1.3 % |
| Usability | 0 | 0 % |

**79 workable leaves across 96 trees, and 62 of them — 78 % of every available piece of work in
the repository — sat in this one tree.** All eleven roadmap phases read `done`; 16 of 20 lane
families have no workable leaf, which is the normal end state of finished work. The product was
complete and the frontier was 96 % governance.

## Decision

### (a) The cap is total, and the triage is why rather than the appetite

The owner's criterion — from the option they accepted — was *keep only the leaves that guard
something a gate actually runs*. That was run before the cap, not asserted after it: each open
leaf's subject was resolved through its `ADOPTED FROM` chain (up to **5** hops, across all five
parts of the chain) and matched against the **13** check paths and **12** ids **read from**
`scripts/check_doctrines.sh`.

| Predicate | Keep |
| --- | ---: |
| mentions a registered check **anywhere** | **44** of 64 |
| mentions one in the **subject**, verification tail cut | **25** of 64 |

The 1.8× gap is `TOOLBOX.md` §11's *a mention is not an invocation* arriving on a third subject:
nearly every `Acceptance` ends *"VERIFY … `check_doctrines.sh` all 12 PASS"*, which is the step
**every** slice runs, so the naive predicate was measuring the workflow rather than the leaf.

**And then the partial reading fails on its own arithmetic.** Keeping 25 leaves would leave this
tree holding 25 of ~40 remaining workable leaves — **62 %**, still the largest tree in the
repository by more than 8×. A cap that leaves the capped thing dominant is not a cap. Hence all
62.

### (b) `deferred`, not deleted — a cap is not a retirement

Every open leaf takes `deferred`, the *Status Vocabulary*'s *"deliberately postponed with an
explicit consequence"*. Nothing is retired (`feedback_never_retire_strategies`), no node record
is reworded or removed ([`0033`](0033-shadow-enumeration-classification.md),
[`0038`](0038-changes-md-position-repair-by-pointer.md)), and every published id stays resolvable
in its own file ([`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md)). The
`## Current Frontier` table is kept **verbatim** so a reopening starts from the record rather
than from a reconstruction.

**The pass is proved rather than claimed**, because a bulk edit over a task file is exactly what
`TOOLBOX.md` §10 records going silently wrong: the diff is **124 lines — 62 removals, 62
additions — and 0 of them are anything but a `Status:` line of an open node.** No `done` node was
touched.

### (c) *"Strictly needed"* is made mechanical: a RED **registered** gate, never a census finding

> **A deferred leaf returns to `pending` only when one of the twelve checks
> `scripts/check_doctrines.sh` runs at E3/E4 goes RED for a reason that leaf owns.**

An instrument finding is **not** sufficient, and the reason is measured rather than stylistic:
`TOOLBOX.md` §11 records that **0 of 27** control modes execute at E3 or E4, and the driver runs
every check with no arguments. So a census can always find more work and never has to justify it,
while a gate has to actually fail. **That asymmetry is the mechanism by which this tree reached
78 % of the frontier** — not any one decision, and no author doing anything wrong at any step.

This gives the owner's phrase a decidable test instead of a judgement call, which is the whole
value of writing it down.

## Honest limits

- **The 62 findings are real and the cap does not say otherwise.** They were measured, most carry
  a reproduction, and several name genuine shadows. What the cap rules is that *finding* them no
  longer entitles them to the frontier. A deferral is a priority statement, not a verdict on the
  work.
- **The triage's own producer needed three floors, and two earlier runs of it were vacuous.**
  `frontier_integrity.parse_text` carries `Status` and `Children` only, so matching against its
  `Goal`/`Acceptance` returned a comfortable **`0 of 62`** — twice — which is `TOOLBOX.md` §8's
  *a census reporting a comfortable zero because its extractor matched nothing*, hit twice in one
  sitting on the measurement that was about to justify an irreversible act. The floors are now on
  prose coverage, registry size and chain depth.
- **Nothing gates the cap.** A future session can set a node back to `pending` without any check
  objecting; §(c) is a rule in a record and in the tree's own frontier preamble, which is E1
  discovery. That is the same honest limit `0062`'s `not_gated` note carries, and it is not
  repaired here.
- **This does not reduce a single byte.** `docs/tasks/` is unchanged in size, the per-part debts
  stand, and `docs/TASK_TREE.md` is still at `rollover` on two axes. The cap changes what is
  *worked on*, never what is *measured* — and a later reader should not mistake a quiet report
  for a discharged one.
- **The read-path `warning` on `SEMANTIC-INTROSPECTION-EXPANSION` ([`0103`](0103-a-read-path-warning-authorizes-no-seal-and-names-the-act-it-constrains.md))
  is unaffected and still correct.** Its precondition binds whoever next registers a leaf there,
  capped tree or not.

## Consequences

- `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md`: tree `active` → `deferred`; 62 leaves
  `deferred`; the frontier table kept and re-labelled with the cap and the reopening condition;
  `-5.65` registered and closed as the capping leaf.
- `docs/TASK_TREE.md`'s row for the tree states the cap and the reopening condition; the row stays
  in the live window because `deferred` is **not** terminal and the owner may reopen.
- The repository's workable frontier falls from **79** to roughly **17**, and the Capability +
  Quality share rises from **3.8 %** to about **18 %** — the same three leaves, against a much
  smaller denominator. **The cap creates no product work; it stops governance work from hiding
  it.**
