---
id: a-health-target-is-the-rollover-trigger-and-a-derivation-that-omits-a-mandated-component-is-incomplete
title: A health target IS the rollover trigger — and a derivation that omits a mandated component is INCOMPLETE, correctable only with the actual as no input
answers:
  - "is a health target a size a live document may rest at"
  - "why does a surface sitting exactly at its health target score rollover"
  - "why is the warning milestone one transaction quantum below the health target"
  - "may a health target be corrected when its derivation omitted a component"
  - "what separates a derivation repair from the forbidden raising of a target"
  - "who may apply a correction that moves a milestone set"
  - "what is fixed_lines in the live-doc registry for"
  - "why is docs/TASK_TREE.md permanently over its line target"
date: 2026-08-18
status: accepted
tags: [live-document-containment, health-target, milestones, derivation, doctrine-reading, honest-limits]
evidence: "LIVE_DOCUMENT_SIZE_CONTAINMENT.md lines 196-213 (the health-target and milestone definitions, and the warning-capacity sentence) and its minimum fail list (`warning without an owned remediation`); docs/live-doc-registry.json (13 aggregate records' health_target / milestones / transaction_quantum; docs/evidence/'s `fixed_lines: 12`; docs/TASK_TREE.md's `+ 2` written into prose and declaring no such field); scripts/check_live_doc_containment.py leg C2 and compliance_state(); scripts/live_doc_inventory.py milestone_state()."
reverify: "python3 -c 'import json; r=json.load(open("docs/live-doc-registry.json")); rows=[(x["path"], x["limits"]["health_target"]["bytes"], x["limits"]["milestones"]["rollover_required"]["bytes"], x["limits"]["milestones"]["warning"]["bytes"], x["limits"]["transaction_quantum"]["bytes"]) for x in r["surfaces"] if isinstance(x.get("limits",{}).get("milestones"),dict)]; print("records", len(rows)); print("rollover-is-target", all(t==ro for _,t,ro,_,_ in rows)); print("target-minus-warning-is-quantum", all(t-w==q for _,t,_,w,q in rows))'; echo registry-exit=$?   # AMENDED 2026-08-29 by REVERIFY-EXECUTABILITY.4b, replacing this field outright on the 0030 precedent and non-silently per 0056. WHAT WAS BROKEN: the published text opened the program with a BACKSLASH-ESCAPED QUOTE after -c, which is only a delimiter if something applies YAML double-quoted-scalar unescaping first — and NOTHING in this repository does, so a reader pasting it got a bash syntax error at the first parenthesis and the command never ran. The program is unchanged; only its quoting is, single quotes outside and double quotes inside, plus a label on each printed line so a reader can tell the two booleans apart. THE CLAIM IS UNCHANGED AND WAS NOT REWRITTEN TO FIT THE COMMAND: the repaired text prints exactly what the published annotation predicted. EVERY LEG IS BEFORE THIS COMMENT, because a reverify: is ONE LINE and a shell comment runs to end of line. THE STABLE CLAIMS, which are what an annotation is for (0114), are the two BOOLEANS and never the record count: rollover_required IS the health target on every aggregate record, and target minus warning IS that surface's own quantum on every one. The count moves whenever a record gains or loses milestones, so do NOT pin it. DATED OBSERVATION, never an expectation: on 2026-08-29 this reads records 13, True, True, the same 13 the record published. Then read LIVE_DOCUMENT_SIZE_CONTAINMENT.md lines 204-213, which is a reader instruction and deliberately stays in this comment: the spacing is the capacity sentence satisfied exactly, not an accident."
---

# 0086 - `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.46b`: what a health target is, and when a target may be corrected

## Context

Owner-delegated on `2026-08-18` — *"this is low level arbitrage, it is on you, but keep it sota
and signoff"* — which is [`0041`](0041-owner-standing-directives-recorded-in-layer-c.md) §(b)
applied, not a new directive.

Two observations were surfaced at `-3.44` and `-3.48` and deliberately not ruled there:

1. **`rollover_required` equals `health_target`** on bytes for **13 of 13** aggregate records, and
   `health_target − warning` equals that surface's own transaction quantum on all 13. So
   `compliance_state()` scores `ok` only *below* `target − quantum`, and a surface parked at its
   declared target scores `rollover`. I framed this as *"a health target is not a healthy resting
   place"*.
2. **`docs/TASK_TREE.md` budgets `everything else` at 2 lines and 0 bytes** while that component
   measures 27 lines / 2,199 B, which makes its line target unreachable at the derivation's own
   multiplicand. `README.md`'s 341 B preamble budgeted at zero is a second instance.

## Decision

### (a) The spacing is INTENDED, and the doctrine says so in its own words. No repair.

Read verbatim rather than remembered
([`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../../LIVE_DOCUMENT_SIZE_CONTAINMENT.md) lines 196–213):

> the **health target** describes the reviewed steady-state working set and is **the denominator
> for warning and rollover pressure** […] Each local registry selects two ordered milestones
> **against the health target**: **warning**: investigation and an owned remediation become
> mandatory; **rollover required**: ordinary appends stop unless the same change performs the
> declared rollover. **The warning must leave enough capacity for the largest normal update plus
> the rollover transaction.**

The registry sets `warning = T − q` and `rollover_required = T`, where `q` is that surface's
transaction quantum — its p90 update **plus** the rollover allowance. So the capacity from
`warning` to `rollover_required` is exactly `q` = *the largest normal update plus the rollover
transaction*. **The sentence is satisfied exactly, on all 13.** The spacing is not an artefact;
it is the doctrine implemented.

It follows that `rollover_required == health_target` is the **correct** reading: the health
target is the point at which *ordinary appends stop*. And leg `C2` forcing an owned remediation
at `warning` is likewise the doctrine, whose minimum fail list names *"warning without an owned
remediation"* in those words.

**So my `-3.44` framing was true and is not a defect.** What misleads is the noun: *target*
invites *"a size you may rest at"*, while the doctrine defines it as *the reviewed steady-state
working set* and *the denominator for pressure*. The honest restatement, recorded here so a
fourth session does not re-raise it: **a health target is the rollover trigger. The band a
surface may rest in is below `warning`, which is one ordinary update lower — by design, so that
the warning fires exactly one update before the rollover becomes mandatory.**

### (b) A derivation that omits a mandated component is INCOMPLETE — and the test is that the actual is no input

A target must cost **every component its contract mandates**. `docs/TASK_TREE.md`'s does not: its
structural component — the file title, the index section's heading, its membership rule, its row
contract, its completeness pointer, and the table's header and separator — is budgeted at `+ 2`
lines and `+ 0` bytes.

That is not the same fault as a target being *too small*, and the difference is what licenses
acting on it. **The separating test:**

> A target term may be corrected only if it is derived from the **contract**, with the **actual as
> no input**. If the actual appears anywhere in the derivation, it is a fit, and
> [`0036`](0036-readme-landing-page-restoration.md) §(c),
> [`0040`](0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c) and `.17`
> forbid it.

**The registry already contains the method, and the record that needs it does not use it.**
`docs/evidence/` declares `fixed_lines: 12`, derived by counting mandated elements at one line
each — *"a 4-line provenance preamble, the 8 fields `EVIDENCE-CITATIONS` leg 2 enforces"*.
`docs/TASK_TREE.md` declares **no `fixed_lines` field at all**; its structural term is a `+ 2`
inside a prose derivation string. The field exists and is unused exactly where it is needed.

**Derived blind by that same method** — counting mandated elements, never lines used:

| mandated element | authority | lines |
| --- | --- | --- |
| the file title | every markdown document has one | 1 |
| the `## Active Task Trees` heading | not inside the measured rule-section budget | 1 |
| the membership rule (open trees only; `deferred` is not terminal) | [`0069`](0069-a-standard-and-a-view-under-one-cap.md), `.10b`'s seal | 1 |
| the row contract (two cells, one frontier, 384 B) | [`0042`](0042-task-tree-index-is-a-mixed-surface.md), `.10c2` | 1 |
| the completeness pointer to the generated index | `.16b1`, [`0058`](0058-a-resolution-table-cannot-be-archived-by-removal.md) | 1 |
| the table header and separator | GFM | 2 |
| **total** | | **7** |

So the declared term should be **7**, not 2 — and the surface is **still over** at 300 + 13 + 7 =
320 against a measured 331. **That the corrected derivation does not clear the breach is the
evidence that it was not fitted.**

**Not counted, and the negative is reported as readily as the positive:** the preamble's pointer
to `docs/TASK_TREE_README.md` appears again in *Copying This Workflow To Another Project*, and the
FSMGen provenance sentence appears nowhere else. Measured, the two pointers share **3 of 8** words
and are differently framed — *"portable, project-agnostic setup guide"* versus *"detailed
project-adoption checklist"* — so by `0069`'s own test (a cell held at exact parity is a `0033`
shadow; authored prose is not) **this is not a shadow**, and no mandated line is claimed for it.

### (c) Applying such a correction is a REVIEWED act, not the discovering leaf's

The correction is **derived here and deliberately not applied.** A milestone set is not a private
number: moving `health_target` moves `warning` and `rollover_required` with it, and therefore
moves `compliance_state()`, leg `C2`'s owned-remediation requirement, and the transition-debt
record. On the byte axis a corrected term of 7 lines at this surface's density would put the
measured 17,402 B **under** target and clear a live `rollover` state.

`0036` §(c) and `README_POLICY.md` already reserve that reach — *"a cap increase requires an
explicit reviewed decision"* — and a derivation correction with the same reach earns the same
treatment. **A leaf that discovers a term may derive it; a reviewed act applies it.** Registered
as `-3.50`, with the derivation above already done and already blind, so the reviewing leaf
inherits evidence rather than a starting point.

## Consequences

- **`docs/TASK_TREE.md`'s line target stays 315 and the surface stays over it**, so
  [`0066`](0066-a-target-no-admissible-derivation-can-reach.md)'s class holds on that axis — but
  the cause is now named exactly: not *"unreachable"*, but *a structural term declared at 2 where
  its contract mandates 7, and an authorial expansion of 7 mandated statements into 27 lines that
  is a content question and not a target question.*
- **Nothing in this record changes a number.** No target, milestone, ceiling or baseline moves.
  That is the point of (c).
- **The `fixed_lines` field is the repair's shape**, not a new mechanism: `docs/evidence/` shows
  what a declared structural term looks like, and `-3.50` gives one to the records that lack it.
- **`-3.44`'s framing is corrected, not withdrawn.** *"A health target is not a healthy resting
  place"* is true; calling it a finding was the error, because the doctrine says so itself one
  paragraph above the sentence that derives the spacing.
- **The honest limit:** (b)'s test protects against fitting a number to today's size, and it
  cannot protect against a *contract* being written to justify a size. Nothing here reads a
  contract's motives — `DOCTRINE_ENFORCEMENT.md` §9's last honest limit, on a sixth surface.
