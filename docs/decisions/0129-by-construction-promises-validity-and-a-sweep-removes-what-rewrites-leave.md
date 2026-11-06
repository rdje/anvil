---
id: by-construction-promises-validity-and-a-sweep-removes-what-rewrites-leave
title: By construction is a promise about validity — the rewrite layers leave dead gates on purpose, and a sweep removes them
answers:
  - "does anvil generate orphan gates during construction"
  - "is compact_node_ids generate-then-filter"
  - "is the compaction sweep needed for valid output"
  - "what does rule 18 actually guarantee"
  - "why does anvil keep compaction instead of building no dead gates"
  - "what share of gates does compaction remove"
  - "what is the difference between compaction and option beta"
  - "why not check mux arms before building the selector comparison"
  - "what does no post-hoc repair mean in anvil"
date: 2026-11-06
status: accepted
tags: [decision, by-construction, rule-18, compaction, factorization, rejected-alternatives, honest-limits, owner-report]
evidence: scripts/orphan_sweep_census.py (the census, --attribute and --without-sweep); docs/tasks/RULE-18-COMPACTION.md (.1 and .2's measurements); src/ir/validate.rs (holds no orphan rule); src/gen/module.rs finalize_generated_module (the stage counts and the sweep's position); book/src/factorization.md "Orphan safety" (the design this ruling states at its measured size); docs/decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md (where option beta stays refused)
reverify: "python3 scripts/orphan_sweep_census.py --self-test > .cache/scratch/0129-self.txt; echo self-test-exit=$?; tail -1 .cache/scratch/0129-self.txt; grep -c orphan src/ir/validate.rs; grep -cF 'do not decide validity' README.md; grep -cF 'a promise about validity' book/src/by-construction.md; rm -f .cache/scratch/0129-self.txt   # EVERY LEG IS BEFORE THIS COMMENT. Expect self-test-exit=0 at 17 of 17 rows, 0 orphan hits in the validator, and 1 and 1 for the two narrowed statements. The measured shares need a build and a corpus, so run the census for those: python3 scripts/orphan_sweep_census.py --attribute and --without-sweep."
---

# 0129 — By construction is a promise about validity

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `RULE-18-COMPACTION.3`
- Narrows: `README.md` principle 2, `book/src/core-idea.md`, `book/src/structural-rules.md` Rule 18

## Context

A reader limited to one book chapter asked whether `orphans=0` is option β in disguise. Option β,
*compute the live set and keep only that*, is the shape the book refuses as generate-then-filter,
and `compact_node_ids` does exactly that late in finalization, before `orphans=0` is read.
`README.md`'s second principle said *"No generate-then-filter. No post-hoc repair."*

Nobody had sized this. Over seeds `1..40`, `41..80` and `201..240` at default knobs:

| measure | result |
| --- | ---: |
| one-hop orphans when construction hands over | 7.5 % to 7.7 % of gates |
| gates the sweep removes | 15.1 % to 18.7 % of gates |
| flops the sweep removes | 2.6 % to 6.2 % |
| orphans after the sweep | 0 of 120 modules |
| orphans from the rewrite layers | 91.4 % to 91.9 % |
| orphans from a builder that discards a cone it built | 8.1 % to 8.6 % |
| orphans from the anti-collapse fallback | 0 % to 0.1 % |
| unexplained | 0 |

## Decision

### (a) By construction is a promise about validity, and the sweep is not part of keeping it

**With the sweep turned off, all 80 modules in two windows still generate, and Verilator and Yosys
reject none, with 3,992 to 4,855 orphans left in.** `src/ir/validate.rs` has no orphan rule at all.
So the sweep repairs nothing invalid, and removing it would make the output messier and no less
valid. Validity stays what the doctrine says it is: structural, with nothing rejected for being
invalid.

**A narrower statement of what that promise does not cover.** Construction does not hand over a
module free of dead gates. Rule 18 is a property of the *finished* module, and the sweep is what
establishes most of it.

### (b) The sweep is dead-code elimination, and the book says so rather than relabelling it

It is the same shape as option β, and pretending otherwise was the defect. It differs from the
option β this project refuses in one way that matters. **The sweep follows the IR's own truth**: it
removes what no holder reaches, so afterward the IR and the text agree. Pruning the dead arms of a
statically folded `case` would have the emitter drop gates the IR still lists as operands, so the
text would disagree with the IR. `0122` keeps that refused, and this ruling does not reopen it.

### (c) Rule 18's rejection clause is narrowed to the path it can bind

*"Gates that would be orphaned by a rejection path must never make it into `m.nodes`"* holds for
`build_cone`'s anti-collapse rollback, and the frame machine's fallback is within 0.1 % of holding.
It cannot bind a rewrite or a proof, which by definition runs on an operand already built.

### (d) What is refused

- **Suppressing the rewrites so construction leaves fewer dead gates.** At
  `--factorization-level none` the entry rate falls to 0.8 %, and the gate count entering finalization
  rises from 49,466 to 87,823, because nothing is shared or simplified. That is 77.5 % more gates to
  remove 3,135 orphans, so it is the wrong trade. `book/src/factorization.md` already calls the
  alternative *orphan-suppressed*.
- **Checking a mux's arms before building its selector comparison.** This looks cheap, and `Eq` is 126
  to 148 of the 144 to 182 `equal-mux-arms` orphans per window, so it was measured over seeds `1..40`
  with all three comparator sites changed: entry orphans **3,800 of 49,466 → 3,710 of 51,331** (7.7 % →
  7.2 %), the sweep's removal **8,694 → 8,729**, and **4 of 6** snapshots move. It reaches no threshold,
  makes nothing assertable, and spends byte-identical output on no beneficiary, which is `0127`'s
  arithmetic again.
- **Treating `proved-comparison` as a leak to fix.** The proof needs the operand's value set, and
  that does not exist until the operand is built. The order cannot be swapped.
- **Promoting the post-sweep audit to an assertion.** It reads zero by construction of the sweep, so it
  would assert the sweep works and say nothing about the generator.

### (e) The surfaces that said more than this

| surface | was | now |
| --- | --- | --- |
| `README.md` principle 2 | *"No generate-then-filter. No post-hoc repair."* | nothing is filtered for validity and invalid output is never repaired; later passes simplify and do not decide validity |
| `book/src/core-idea.md` | *"No post-hoc filtering."* | the same narrowing, with a pointer |
| `book/src/structural-rules.md` Rule 18 | audit *"consistently zero"*; rejection clause unconditional | audit read after the sweep, with the measured size; clause scoped |
| `book/src/by-construction.md` | option α as how zero orphans is achieved | states this ruling |
| `src/gen/module.rs` audit comment | *"construction should leave zero orphan gates"* | what is measured |
| `src/ir/compact.rs` module docs | *"a defensive reachability pass"* | what it removes, at its size |
| frame fallback comment in `src/gen/cone.rs` | *"tracked in the Rule-18 audit"* | the audit cannot see it; the census can |

`book/src/core-idea.md`'s *"No generate-then-filter. Validity is structural, not checked."* is about
validity and stays as written, as do the many *"rules-first, never generate-then-filter"* notes on
emit surfaces, which are about those surfaces.

## Consequences

- Default output does not change. This ruling moves claims and comments, and `scripts/orphan_sweep_census.py`
  now holds the numbers so they can be re-run.
- The next reader of the book gets the measured account rather than the doctrine's preferred one.

## Honest limits

- **Two windows of 40 seeds is what `--without-sweep` measured**, at default knobs in the flat DUT lane.
  Hierarchy, curated profiles and the other two lanes are unmeasured, and this ruling does not claim
  them. Validity there rests on what it rested on before.
- **Acceptance by two tools is evidence about validity and not a proof of it.**
- **The label partition is first-cause.** A gate declined at one site and read elsewhere until later
  still carries that site.
- **Why the sweep removes about twice the one-hop count is stated, not measured**: transitive closure
  plus dead flops, and the census does not separate them. Nothing here depends on the split.
