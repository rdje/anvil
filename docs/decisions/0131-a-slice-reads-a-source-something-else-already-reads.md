---
id: a-slice-reads-a-source-something-else-already-reads
title: A slice reads a source something else already reads — the partial-read warnings have a construction-time answer, and it reaches 83 % where narrowing reached 5.5 %
answers:
  - "why does verilator report bits of signal are not used on anvil rtl"
  - "where do partially read signals come from in anvil"
  - "should anvil add a per-bit liveness narrowing pass"
  - "what treatment did anvil choose for unused bits of signal"
  - "why is the slice operator's source wider than the slice"
  - "does a slice need a fresh source cone"
date: 2026-11-06
status: accepted
tags: [decision, unused-bits, emission, slice, rejected-alternatives, by-construction, honest-limits]
evidence: src/gen/cone/terminals.rs pick_slice_gate and input_widths_for (the operator's offset and source width); src/gen/cone.rs build_cone and process_signal_frame (where a slice's source is chosen); docs/decisions/0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md (options A, B, C); docs/decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md (the population); docs/tasks/UNUSED-BITS-OF-SIGNAL.md (.2's measurement)
reverify: "grep -cF 'hi.saturating_add(2)' src/gen/cone/terminals.rs; grep -cF 'gen_range(0..=3)' src/gen/cone/terminals.rs   # EVERY LEG IS BEFORE THIS COMMENT. Expect 1 and 1: the source is two wider than hi, and the offset is drawn from 0..=3, which is what makes every selectable slice a partial read of its source. The measured shares came from a throwaway build of the first version of this treatment; the leaf that lands the knob owns re-measuring them with a tracked producer."
---

# 0131 — A slice reads a source something else already reads

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `UNUSED-BITS-OF-SIGNAL.2`

## Context

Verilator's `Bits of signal are not used` is the class that survives once
`dynamic_decision_operand_prob` removes the signals read nowhere. `0118` left three options on the
table: A, change the default strategy, already void; B, make width selection demand-aware; and C, a
per-bit liveness narrowing pass. `0119` measured what they could reach: at most 28.3 % of warnings, and
5.5 % for the shape the retired branch's 2,065-line pass actually handled.

Nobody had asked where a partial read comes from.

**Almost all of it comes from one operator, by construction.** `pick_slice_gate` draws `lo` from `0..=3`
and sets `hi = lo + width - 1`, and `input_widths_for` asks for a source of width `hi + 2`. So every
selectable `Slice` reads a strict subset of its source, and the rule that it not be a full-width identity
is what forces that. When the source is a fresh cone built for this slice, the slice is its only reader,
and the unread bits are dead the moment they exist. The census's `sole_slice_lsb` and `sole_slice_offset`
are 224 of the 237 partial reads at seed 7.

**A signal with any full-width reader is never warned**, since every bit counts as read. `0119` recorded
that as *cat 5*, a bound on the opportunity. It is the opportunity.

## Decision

**A `Slice` takes as its source a dep-bearing signal that something other than a slice already reads, when
one of sufficient width exists, and falls back to today's behaviour when none does.** It ships behind a knob
at default `0.0`, carrying a metric, a repo-owned gate and a book section, like every comparable capability.

This is option B's question answered at a different site. It chooses before the operand is built, so
nothing is produced and then discarded, and it adds no post-construction pass.

**Measured on a throwaway build**, 40 modules one per seed at default knobs, `verilator --lint-only -Wall`:

| arm | seeds | partial reads | read nowhere | all warnings |
| --- | --- | ---: | ---: | ---: |
| baseline | `1..40` | 316 | 591 | 947 |
| source rule | `1..40` | 53 | 571 | 664 |
| decision-operand knob | `1..40` | 284 | 0 | 324 |
| both | `1..40` | 30 | 0 | 70 |
| baseline | `41..80` | 315 | 637 | 992 |
| source rule | `41..80` | 59 | 577 | 676 |
| decision-operand knob | `41..80` | 300 | 0 | 340 |
| both | `41..80` | 35 | 0 | 75 |

Partial reads fall **81 % to 83 %** alone and **88 % to 89 %** on top of the decision-operand knob. The two
knobs do not interfere, and together they take all `-Wall` warnings down **78 % to 79 %** from that knob alone.
The arms are different designs, because the rule changes what gets built, so these are rates over similar
populations and not a before and after on one module.

## Rejected

- **C, per-bit liveness narrowing.** It reaches less than this for far more machinery. The identities of `0118`
  apply to the warned gate and its cascade, `Mul` carry, partial `Concat` and variable shifts all bound it, and
  it rewrites widths after construction. `0129` makes dead-code elimination legitimate in principle, so this is
  refused on cost and reach, not doctrine.
- **B as written, demand-aware width selection.** Asking for a source exactly as wide as the demand makes a full-width
  `Slice`, which is the identity the operator exists to avoid. The demand is real. The width is the wrong knob.
- **A full-width source with `lo = 0` only.** It shrinks the unread bits and never reaches zero, and it removes the
  offset slices that make this operator worth having.
- **Lint-suppression comments in the emitted text.** It hides the condition from the tool that reported it.

## Consequences

- `UNUSED-BITS-OF-SIGNAL.2a` implements the knob, and `.2b` carries its gate and book section.
- Whether the default should move is a separate ruling, as it is for `dynamic_decision_operand_prob`.

## Honest limits

- **The residue is unattributed.** 30 to 59 partial reads remain. The width adapter's own `Slice`, which picks
  the widest source, is the obvious suspect, and it has not been measured.
- **A chosen source's reader can die later.** The reader that qualified it may be swept, which leaves the slice as
  sole reader after all. This is one candidate for the residue.
- **The rule narrows what the operator can reach.** A slice no longer builds a fresh cone when a source exists,
  so a share of logic moves. The knob stays default-off until that is measured against what the generator is for.
- **Flat lane, default knobs, two windows.** Nothing here covers hierarchy or the curated profiles.
