---
id: a-fires-rows-needle-must-not-appear-in-the-compliant-baseline
title: A control row's sweep values are DERIVED from the subject, and a `fires` row's needle may not appear in the compliant baseline — the second is the worse defect, because a row stale that way keeps PASSING
answers:
  - "how do i stop a negative control row going stale when the file it measures changes"
  - "why did control_memory_sections.sh go red without anything breaking"
  - "has MEMORY-ARCH stopped asserting one of its rules"
  - "why is a stable control failure count not a verdict"
  - "what should a control row grep for to prove a check fired"
  - "can a control row pass while asserting nothing"
  - "should a control pin a number measured from the file it tests"
  - "how do i prove a repaired control row will not go stale again"
date: 2026-08-28
status: accepted
tags: [testing, control, gate-quality, doctrine-enforcement, honest-limits, measurement]
evidence: "docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md `.4` (this ruling) and `.2` (the same coupling in two other controls); scripts/control_memory_sections.sh; scripts/check_memory_architecture.sh (the subject, unchanged); docs/decisions/0047 (the carrier is the mutation); docs/decisions/0094 (the swept predicate, and sweep in both directions); DOCTRINE_ENFORCEMENT.md §6.1 (a box is EARNED, not ticked) and §9 (delete the subject and re-run); git commit b1a90e5 (the commit at which the token `LIVE-DOCUMENT` left MEMORY.md)"
reverify: "bash scripts/control_memory_sections.sh; echo control-exit=$?; MEMORY_POINTER_FIELD_FORBIDDEN=$(sed -nE 's/^- active_work_unit: .([A-Za-z0-9-]*)..*/\1/p' MEMORY.md) bash scripts/check_memory_architecture.sh; echo forbidden-leg-exit=$?; ! grep -c 'LIVE-DOCUMENT' MEMORY.md; echo absent-exit=$?   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the last two legs were unreachable until REVERIFY-EXECUTABILITY.6c5, and both needed rewriting rather than moving. THE sed CARRIED A DOUBLED BACKSLASH before its backreference -- inert inside a comment, a broken script the instant it enters the command region (REVERIFY-EXECUTABILITY.9's class) -- and its backticks would have been command substitution had they ever reached the shell outside single quotes; single backslash now, and the backticks are dots. THE grep IS AN ABSENCE ASSERTION and a grep that matches nothing exits 1, so it would have reported failure on the outcome it asserts; the leading bang inverts it (0057's shape, .6c3's repair). THE NEEDLE IS DERIVED, NOT PINNED, per 0114 amendment .5c: the forbidden token is read out of MEMORY.md's own active_work_unit at run time, so it cannot stop firing the day that field changes -- which is precisely how the pre-.5c form went silent. THE CONTROL COUNT WAS STALE at 20/20 and reads 25/25 on 2026-08-28. Expect 25/25 PASS with a trailing count of fires-row needles held against the compliant baseline; then forbidden-leg-exit=1, assertion 9 firing on a token that IS present -- the doctrine is not blind; then a printed 0, the token the old row swept to being simply gone. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0110 — `WORK-UNIT-ID-DOMAIN-GAP.4`: the doctrine was not blind, and the row that was passing was worse than the ones that were failing

- Date: 2026-08-28
- Status: accepted
- Tree: `WORK-UNIT-ID-DOMAIN-GAP.4`

## Context

`scripts/control_memory_sections.sh` — the negative control for every `MEMORY-ARCH`
assertion about `MEMORY.md`'s shape — reported **20 rows / 3 failed** both before and after a
session's live-doc edits. The count was stable and **the set was not**: `F1,F2,H2` had become
`F1,F2,H3`. Two of the failures said *expected fires, observed **silent***, which is the shape
of a registered doctrine that has stopped asserting one of its rules while reporting `PASS` —
`DOCTRINE_ENFORCEMENT.md` §6.1's self-ticked box arriving **inside** the gate. `.4` was
registered to answer that first, because a blind check outranks a stale row.

## Decision

### (a) `MEMORY-ARCH` is NOT blind — measured, not inferred

Assertion 9 (*a resume field is a pointer, not an explanation*) fires exactly as specified.
Swept to a token that is **present in a field today**, the check exits `1` and names both
offending fields. The rows were stale: they swept to the literal `LIVE-DOCUMENT`, which was in
`MEMORY.md`'s `active_work_unit` when they were written and **left the file at `b1a90e5`**,
when the active work unit moved to another tree. The comfortable answer — *the rule moved to
another leg* — was not taken; the rule was executed and watched.

### (b) It is a THIRD instance of the value-coupling class, and the class is not confined to numbers

`WORK-UNIT-ID-DOMAIN-GAP.2` closed this in two other controls: **a row keyed to a live value
rather than to a field**. Here it arrives in a third, and in two guises — a *number* (`H2`/`H3`
sweep a high-water pinned to what the file measured that day, so they swap which one is red as
the file drifts across it) and a *token* (`F1`/`F2` sweep a string that had to be present in
the file). Every numeric sweep in the file carried the same coupling, whether or not it had
failed yet.

**The repair is to derive, and to derive from the subject.** Every sweep value now comes from
the check's **own compliant output** — the file's byte size, the preamble's size, which field
is largest and how large, and a token taken from a live field. Re-measuring here would be a
second mechanism that can disagree with the one the check actually uses. Every derivation is
floored at `exit 2`, because a sweep computed from an empty read produces rows that pass or
fail for reasons unrelated to their subject.

### (c) The row that kept PASSING is the worse defect, and it is a NEW sub-class

`S7` asserts *"the breach names the offending field"* and grepped for `blockers is`. Once
`next_action` overtook `blockers` as the largest field, that string matched an **OK line for a
compliant field** — so the row's message leg proved nothing while its verdict leg carried it,
and it **passed**. `S10` had the same shape against its own OK line. **A stale row that fails is
visible; a stale row that passes is not**, which is the same reason a stable failure count is
not a verdict.

**The rule, and it is general:** a `fires` row's needle must **not** appear in the subject's
compliant baseline. It is enforced as a **per-row floor** inside the `run` helper rather than as
a one-off repair to two rows, so a needle added tomorrow cannot reintroduce the class, and the
summary line reports how many needles were held.

### (d) The repair is proved against a MOVED file, not against today's

Closing on *20/20* would be the same mistake the registration warned about. In a git worktree
carrying a **different, compliant** `MEMORY.md` — different size, different active work unit,
and `blockers` restored as the largest field — the **old** control reports `17/20` failing
`F1,F2,`**`H2`** (the same count as on the live tree, a *different* set, on demand), while the
**repaired** control reports `20/20` and derives the moved values. The new floor was then shown
to fire by putting the old needle back into a copy that still parses.

## Consequences

- Registered `WORK-UNIT-ID-DOMAIN-GAP.5`: the needle sub-class is **new**, so which other
  controls assert a message and whether their needle can distinguish is an open census. It is
  not the value-coupling census, which stays with the adopted
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.26` under
  [`0104`](0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)'s cap.
- **This does not reopen the containment adoption.** `0104` §(c) requires a **registered check**
  to go RED, and this was a control, not a doctrine check.
- The honest limit: the floor compares against **one** baseline — the check run with default
  parameters. A needle unique to the compliant output of some *other* parameterisation would
  still slip through, and no cheap check distinguishes that. What is closed is the case that
  actually occurred, twice.
