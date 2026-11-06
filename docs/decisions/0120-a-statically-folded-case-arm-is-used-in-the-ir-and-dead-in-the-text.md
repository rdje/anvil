---
id: a-statically-folded-case-arm-is-used-in-the-ir-and-dead-in-the-text
title: A statically folded `case` arm is **used** in the IR and **dead** in the text — **99.2 %** of the read-nowhere class is one emitted form
answers:
  - "why does anvil emit wires nothing reads"
  - "what produces verilator's Signal is not used on anvil output"
  - "why does count_orphan_gates report zero when verilator finds dead signals"
  - "which predicate is right for orphan in anvil"
  - "does rule 18 mean every emitted wire is referenced"
  - "what does render_static_structured_gate drop"
  - "is the dead-signal class a narrowing problem"
  - "how do i attribute a dead emitted signal to its emitted form"
  - "can analyze reach a module other than index 0"
date: 2026-08-30
status: accepted
tags: [decision, emission, downstream-lint, verilator, measurement, ir, introspection]
evidence: scripts/dead_signal_attribution.py (the producer, 21 self-test rows and a verified node-to-name join); docs/toolbox/dead-signal-attribution.md (its record); src/emit/sv.rs `render_static_structured_gate` (the producing form); src/gen/module.rs `count_orphan_gates` (the IR predicate); docs/tasks/UNUSED-BITS-OF-SIGNAL.md (`.3` this measurement, `.4` the treatment it opens); docs/decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md (the record that opened this class)
reverify: "grep -qF 'fn render_static_structured_gate' src/emit/sv.rs && grep -qF 'let sel = constant_value(m, operands[0])?;' src/emit/sv.rs && grep -qE 'GateOp::ForFold [{] [.][.] [}] => .for_fold.,' src/introspect/analyze.rs && test -x scripts/dead_signal_attribution.py   # THE THREE STRUCTURAL LEGS AND THE PRODUCER, and nothing else. Leg 1 is the producing form this record names; leg 2 is its actual condition -- the CaseMux/CasezMux selector being a Constant is what makes the emitter resolve the arm and stop naming the others, and it is the whole mechanism. Leg 3 is the surface asymmetry that forbids replaying an emitted name from the analysis op: `analyze` collapses ForFold's sub-kind while the emitter mints it, which is why the instrument's join is positional-and-verified rather than a replay -- if that arm ever carries the sub-kind, the join may be simplified and this record revisited. Leg 4 asserts the producer is present and executable, because every population figure below is its output. THE POPULATION FIGURES ARE DELIBERATELY NOT HERE, exactly as 0118 and 0119 excluded theirs and for the same reason: re-deriving them BUILDS A BINARY, WRITES A CORPUS and SHELLS OUT TO VERILATOR, so they are `writes` plus an unvendored tool dependency and sit in the ineligible half 0117 measures. Their command is one line and it is in the ## Re-derivation section. DATED OBSERVATION per 0114, 2026-08-30, verilator 5.046, 40 modules one per seed at seeds 1-40, default knobs: 907 UNUSEDSIGNAL warnings over 39139 declared signals -- 591 read NOWHERE (65.2 %) and 316 read only in part (34.8 %). Of the 591, 586 (99.2 %) are gate nodes EVERY ONE of whose IR readers is a statically folded case_mux or casez_mux; 0 have a live reader; 5 are flop Q registers, which are not gate nodes and are outside count_orphan_gates' population by construction. THE STABLE CLAIM IS THE ATTRIBUTION, NOT THE COUNT: if a read-nowhere gate signal is ever found with a LIVE reader, this record is to be revisited rather than trusted."
---

# 0120 — A statically folded `case` arm is used in the IR and dead in the text

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `UNUSED-BITS-OF-SIGNAL.3`
- Extends: [`0119`](0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md)
  (which measured this class) and [`0118`](0118-a-stale-branch-is-retired-for-its-premise-not-its-age.md)
  (whose narrowing frame does not reach it)

## Context

[`0119`](0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md)
measured that the **dominant** class of ANVIL's `UNUSEDSIGNAL` warnings is not a narrowing
population at all: **71.7 %** of them are signals the emitted text reads **nowhere**, which
no width rewrite addresses in any form. It left that class named, sized and **unexplained** —
and beside an apparent contradiction, because ANVIL's own Rule-18 audit logs `orphans=0` for
the very same module `verilator --lint-only -Wall` reports 27 dead signals in.

`UNUSED-BITS-OF-SIGNAL.3` owns that gap. Its acceptance was explicit that the leaf must
**decide which predicate is right rather than assume the IR is**, and that the count must be
**attributed to emitted forms** before any fix is written. This record is that ruling.

## The measurement

[`scripts/dead_signal_attribution.py`](../toolbox/dead-signal-attribution.md), `2026-08-30`,
verilator 5.046, **40 modules — one per seed, seeds 1–40** — at default knobs:

| | count | share of the class |
| --- | --- | --- |
| `UNUSEDSIGNAL` warnings | 907 | |
| … `Signal is not used` (**this class**) | 591 | 65.2 % of warnings |
| … `Bits of signal are not used` (`.2`'s class) | 316 | 34.8 % of warnings |
| read-nowhere gate signals whose IR readers are **all** statically folded `case`/`casez` muxes | **586** | **99.2 %** |
| read-nowhere gate signals with **at least one live reader** | **0** | 0.0 % |
| read-nowhere signals that are **not gate nodes** (flop `Q`) | 5 | 0.8 % |

Split by the folding form: `case_mux` 310, `casez_mux` 284.

## The mechanism, stated exactly

`render_static_structured_gate` (`src/emit/sv.rs`) resolves a `CaseMux` / `CasezMux` /
`ForFold` **at emit time whenever its decision operand — operand 0, the selector or the fold
source — is a `Constant`**. It then emits the surviving arm's reference, or a literal, and
**names no other operand**. Those other arms are ordinary gates: interned, validated,
declared as wires and driven by their own `assign`. Nothing reads them.

They are nonetheless *used* in the IR, because the `CaseMux` node still lists them in its
operand vector. `count_orphan_gates` (`src/gen/module.rs`) asks exactly *"does any node list
this one as an operand?"*, so it sees a consumer and reports `0`.

Measured on the same corpus: **1,296 of 3,720** emitted structured gates are statically
folded (`case_mux` 679/1472, `casez_mux` 600/1382, `for_fold` 17/866) — 34.8 % of them.

## Decision

**(a) Neither predicate is wrong, and the repository was reading one of them as if it
answered the other's question.** `count_orphan_gates` is a correct audit of the
**construction claimed-set** over the **IR operand graph** — the thing Rule 18 has always
meant, and the thing α-style construction-time discipline is supposed to guarantee.
Verilator audits the **emitted text**. They are two graphs, and an emitter that resolves a
gate at emit time removes an edge from the second while leaving it in the first.

**(b) For this tree's objective the TEXT predicate is the right one, and nothing in the
repository measured it.** `README.md`'s goal is RTL that is *boringly clean for mainstream
downstream HDL consumers*; a consumer reads the text. A wire that is declared, driven and
read by nobody is a real quality defect whatever the IR calls it. `orphans=0` is true and is
**not** evidence of clean emission — a distinction the book already flagged and this record
now measures.

**(c) The hypothesis `.3` was registered with is REFUTED, and the refutation is cheap and
structural.** `.3` and `book/src/by-construction.md` both proposed that the gap came from
`render_gate` folding a `Slice` of a `Constant` to a literal and from `CaseMux`/`CasezMux`
rendering operands as case **labels**. Both of those forms consume **`Constant` nodes** —
`render_casez_pattern` asserts it outright — and a constant is never declared as a wire, so
neither can produce a warned signal. The real form is a *third* one neither named: static
arm selection, which drops **gate** operands. Recorded rather than quietly corrected,
because the plausible-and-wrong hypothesis is the reusable part.

**(d) The remedy is NOT narrowing and NOT a new pass over the IR — it is the emitter
declaring what it emits.** A dropped arm is dead the moment the emitter decides not to name
it, which is *after* every construction-time discipline has run. So the treatment belongs at
the emission boundary, and it is registered as `UNUSED-BITS-OF-SIGNAL.4` rather than settled
here: this leaf's contract was to attribute, and `.4` owes the ruling between (i) not folding
statically-resolvable structured gates at all, (ii) folding them and pruning the arms that
lost, and (iii) leaving the emission alone and making the *audit* honest. Each has a cost
this leaf did not measure, and (i) and (ii) both change emitted bytes, which every
comparable capability here ships opt-in behind its own knob at default `0.0`.

**(e) `count_orphan_gates` is CORROBORATED, over the emitted graph, rather than echoed.**
Of 37,797 gate nodes, **793** have no node-to-node IR reader — an upper bound on the orphan
count, because `node_drivers` carries node-to-node operand edges only while
`count_orphan_gates` also credits a flop `D`, an output drive root and a child-instance input
binding. **Zero** of those 793 are text-dead, so every one is read in the emitted text, hence
held by one of those three non-node consumers, hence `used`. The generator's own log line is
not the evidence here; this derivation is.

## Consequences

- The dominant class has a named, single cause and an owner. `0119` left 71.7 % of the
  warnings unattributed; **99.2 %** of them are now one emitted form.
- **`0118`'s A/B/C is bounded harder than `0119` already said.** Its three options are all
  narrowing options, and narrowing's ceiling was already measured at 28.3 %. The remaining
  ~65 % is not in the treatment space `0118` framed at all — it is an emitter decision.
- A second, smaller form is registered and not attributed: **5** flop `Q` registers nothing
  reads. They are outside `count_orphan_gates`' population by construction (it counts gates),
  so no existing audit sees them either. Too small to rule on here; named so it is not lost.
- **A limit that is a finding about a shipped surface, not about this instrument.** MCP
  `analyze` regenerates from `(seed, knobs)` with a fresh `Generator`, so it can only ever
  reach **module index 0** of a run. The attribution is therefore one module per seed, and it
  cannot be taken over the multi-module corpus `0119` published from. The cross-check that
  makes this acceptable is in the next section.

## Re-derivation

```bash
python3 scripts/dead_signal_attribution.py --self-test            # 21 rows, no corpus needed
python3 scripts/dead_signal_attribution.py --seed-start 1 --seeds 40
# then, on the corpus the line above kept — the SAME artifacts, the other instrument:
python3 scripts/unused_bits_census.py --corpus .cache/scratch/dead_signal_attribution/corpus_s1_n40
```

**The cross-check is the point of keeping the corpus.** `unused_bits_census.py` is the
instrument `0119`'s figures come from, and on this corpus it reports **907** warnings,
**591** `Signal is not used`, **316** `Bits of signal are not used` — the attribution's own
denominators, to the unit. Two instruments agree on the population before one of them
attributes it. Its shape ordering also holds here (`dead` 591 > `sole_slice_offset` 224 >
`sole_slice_lsb` 78), which is the stability claim `0119` stakes itself on, now corroborated
on a **structurally different** corpus — 40 seeds × 1 module rather than 1 seed × 40 modules.
The dead share reads **65.2 %** here against the **66.6–71.7 %** band `0119`/`.1a` measured
on the other construction; the ordering is what transfers, and the exact share is a property
of the corpus, as both records say.

## Amendment `2026-11-06`, additive, at `UNUSED-BITS-OF-SIGNAL.5`

The 5 flop `Q` registers this record set aside as a smaller second form are not a second form.
`scripts/dead_signal_attribution.py` now joins each unread flop to its IR readers, and over seeds `1..40`,
`41..80`, `201..240` and `301..340` all **16 of 16** are read only by statically folded structured gates, out of
4,357 flops. So a dropped arm was their only reader. The fold this record names is the whole class.

