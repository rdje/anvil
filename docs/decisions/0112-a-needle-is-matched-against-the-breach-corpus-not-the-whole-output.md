---
id: a-needle-is-matched-against-the-breach-corpus-not-the-whole-output
title: A control row's expected-message needle is matched against the BREACH corpus — stderr, or the breach list — never against the whole output; the census of `2026-08-28` found 7 of 9 controls already immune for exactly that reason, so the fix is the corpus and not a floor
answers:
  - "where should a control row look for the message it expects"
  - "why did a control row pass while asserting nothing"
  - "should every control get a needle floor"
  - "which controls can have a vacuous message assertion"
  - "how do i write a control row whose message leg cannot go vacuous"
  - "why is matching a needle against stdout and stderr together dangerous"
  - "what makes a control structurally immune to a vacuous needle"
date: 2026-08-28
status: accepted
tags: [testing, control, gate-quality, doctrine-enforcement, measurement, honest-limits]
evidence: "docs/tasks/WORK-UNIT-ID-DOMAIN-GAP.md `.5` (this ruling) and `.4` (the instance that produced it); scripts/control_memory_sections.sh and scripts/control_pin_freshness.sh (the two repaired); scripts/check_memory_architecture.sh `note()` writing to stderr; docs/decisions/0110 (the floor `.4` added); docs/decisions/0047 (rung R1); DOCTRINE_ENFORCEMENT.md §6.1"
reverify: "bash scripts/control_memory_sections.sh; echo memory-sections-exit=$?; bash scripts/control_pin_freshness.sh; echo pin-freshness-exit=$?; mkdir -p .cache/scratch; git show fe5af71^:scripts/control_memory_sections.sh > .cache/scratch/0112-pre.sh; perl -pi -e 's{^ROOT=.*}{ROOT=\x27$ENV{PWD}\x27}' .cache/scratch/0112-pre.sh; bash .cache/scratch/0112-pre.sh; echo pre-repair-exit=$?; rm -f .cache/scratch/0112-pre.sh; bash scripts/check_memory_architecture.sh > /dev/null 2> .cache/scratch/0112-err; wc -c < .cache/scratch/0112-err; echo stderr-bytes-exit=$?; rm -f .cache/scratch/0112-err   # EVERY LEG IS BEFORE THIS COMMENT: a reverify: is ONE LINE and a shell comment runs to end of line, so the reproduction and the precondition legs were unreachable until REVERIFY-EXECUTABILITY.6c5 -- and the reproduction was ALSO POINTING AT THE WRONG COMMIT. It said git show HEAD~3, a SLIDING WINDOW: it named the pre-repair file on the day this record landed and names a commit three PAST the repair today, so it re-ran the REPAIRED control and reproduced nothing. That is .5b's gate-frequency class -- a command whose answer moves while its text never changes. Resolved to fe5af71^, the parent of the repair, which is a fixed locator. THE INVARIANT IS THAT S7 PASSES in the pre-repair control on a needle matching a COMPLIANT line, and it still does. THE RED SET BESIDE IT IS A DATED OBSERVATION AND HAS MOVED: this field said F1/F2 always plus H2 or H3, and section (c) recorded 17/20; on 2026-08-28 the pre-repair control reads 20/20 with NOTHING red, because those rows are swept against MEMORY.md's current size and the file has changed -- which is the very coupling .4 repaired, arriving in the annotation that describes it. DO NOT READ THE COUNT AS THE RESULT. The live controls read 25/25 and 20/0, the first stale at 20/20. Scratch is repo-relative under .cache/scratch per 0031 and removed on its own statement. AMENDED 2026-08-28 by REVERIFY-EXECUTABILITY.6c5 per 0056; this record prose is UNTOUCHED."
---

# 0112 — `WORK-UNIT-ID-DOMAIN-GAP.5`: the corpus is the fix, not the floor

- Date: 2026-08-28
- Status: accepted
- Tree: `WORK-UNIT-ID-DOMAIN-GAP.5`

## Context

[`0110`](0110-a-fires-rows-needle-must-not-appear-in-the-compliant-baseline.md) found a control
row that **passed while asserting nothing**: `S7` claimed *"the breach names the offending
field"* and grepped for `blockers is`, which — once another field overtook `blockers` as the
largest — matched an **OK line for a compliant field**. It added a per-row floor and registered
`.5` to ask how far the class reaches.

## Decision

### (a) The census, `2026-08-28`: 9 controls carried a needle, and 7 were already immune

The population is derived — every tracked control, probe, `reverify_*` and `--self-test`
declarer, of which **9** asserted an expected **message** *when this was measured*. Classifying
each by *what corpus the needle is searched in* separates them completely:

| Corpus the needle is matched against | Controls | Can the class occur? |
| --- | --- | --- |
| a **breach list** built from a constructed input | `control_per_part_inapplicable.py`, `check_live_doc_containment.py --self-test` | **no** — the corpus contains breaches and nothing else |
| the subject's **stderr** on a failing run | `control_dev_notes_index.py`, `control_task_index.py`, `control_task_collection_seal_probe.py`, `control_task_part_pressure_probe.py` | **no** — measured: all four subjects write **0 bytes** to stderr when compliant |
| the **whole output**, OK lines included | `control_memory_sections.sh`, `control_pin_freshness.sh` | **yes** — and the first of the two carried the defect |
| not a row harness at all | `verify_reported_claim.py` — an owner-side quotation checker | **not applicable** |

**THE COUNT IS A DATED MEASUREMENT AND NOT A STANDING CLAIM, corrected in place the first time
it moved** — which was one commit later, and by this record's own author. `NEGATIVE-CONTROL-MODE-FIDELITY.2`
added `scripts/control_hook_modes.sh`, so the derivation now returns **10**, and a present-tense
*"9 controls carry a needle"* would have been false from that commit onward with nothing able to
see it. That is exactly the class
[`0111`](0111-a-derivation-states-the-formula-and-a-dated-instantiation.md) ruled on, arriving in
the decision record written the day before it — which is the most useful evidence available that
the class is not confined to the registry. The **tenth member is in the immune class by
construction**: it matches its needle against stderr alone, citing this record. The number moves;
**the classification is what this record asserts**, and it is re-derivable rather than remembered.

**The class is created by the corpus choice, not by the needle.** That is the whole finding, and
it is why the answer is not *"add the floor everywhere"*.

### (b) So the rule is the corpus, and the floor is demoted to guarding its precondition

**A `fires` row's needle is matched against the breach corpus — stderr, or the breach list —
never against the whole output.** `check_memory_architecture.sh` prints every OK line to stdout
and every breach to stderr (`note()` is `>&2`), so narrowing the corpus makes the needle
satisfiable *only* by a breach. Both whole-output controls now do this.

Narrowing is **strictly stronger than the floor**, and the difference is not theoretical: with
the corpus narrowed, restoring the old `blockers is` needle makes `S7` **fail** — where `0110`'s
floor could only detect it by comparison against one baseline, and could miss a needle unique to
some *other* parameterisation's compliant output, which `0110` had to state as an honest limit.
That limit is now closed.

The floor is **kept, and re-purposed**: with the corpus narrowed it can only fire if the subject
starts writing compliant output to stderr — the moment the narrowing silently stops protecting
anything. A visible `P0` row asserts that precondition directly on every run.

### (c) Measured before and after, on one file

Re-rooted and run today, the pre-repair control reports **17/20** — `F1`, `F2`, `H3` red from
stale sweeps, and **`S7` PASSING** on a needle that matches a compliant line. The repaired
control reports **20/20**, and the same old needle now **fails**.

## Consequences

- No doctrine is minted: a control's health is not a tree invariant
  ([`0108`](0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md) §(c)),
  and `sweep_controls.py` is where it already lives.
- **The honest limit:** the population rule is *"a control with a named expected-message
  parameter"*, which is lexical. A control that inlines a `grep -q "literal"` with no such
  parameter is outside the census, and there is no cheap way to enumerate that shape — the same
  wall `0033` §(c) describes. What is closed is every control that has the parameter.
- No needle was weakened to make a row pass; both repaired controls tightened.
