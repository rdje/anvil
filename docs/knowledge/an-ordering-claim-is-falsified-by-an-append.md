---
id: an-ordering-claim-is-falsified-by-an-append
title: '"this pass runs last" is a POSITIONAL claim, so every append falsifies one more copy of it — write the relation ("runs after X"), and let only the actual last member say "last"'
answers:
  - "why did adding a tenth emit surface make old doc comments wrong"
  - "is it safe to write that a pass runs last"
  - "how do I document a pass ordering so it does not go stale"
  - "which anvil passes may say they run last"
  - "how do I find every runs-last claim the pass order contradicts"
  - "what does scripts/pass_order_census.py check"
  - "why does the pass order census ignore prose-attributed sites"
  - "how do I attribute a doc sentence to the pass it is about"
  - "why is a line-keyed grep the wrong tool for a claim in doc comments"
  - "what is the difference between the last projection and the last pass in anvil"
date: 2026-08-29
status: current
tags: [structured-emission, pass-order, documentation, staleness, claim-verification, census, negative-control, attribution, doctrine-enforcement]
evidence: scripts/pass_order_census.py (the derivation, the partition and its 23 --self-test rows); docs/toolbox/pass-order-census.md (what it pinpoints, and the three negative controls run at STRUCTURED-EMISSION-EXPANSION-2.4); src/gen/mod.rs (the two lanes whose shared annotate order IS the fact); src/config.rs (VERSION_GATED_EMIT_SURFACE + non_version_gated_emit_surfaces, the derivation the census reads rather than re-typing); docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md (`.4`, the leaf that measured and repaired the class; `.3a`, the line-keyed-census correction it inherits); docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md (why the record layer takes a dated amendment rather than an in-place correction)
reverify: "python3 scripts/pass_order_census.py --self-test; echo selftest-exit=$?; python3 scripts/pass_order_census.py --check; echo check-exit=$?   # LEG 1 is the mechanism on a constructed fixture (0072): S3 holds last-projection and last-pass-overall apart, S7 fires on a wrong projection count even with the right subject, S8 proves a claim split across three comment lines is still ONE site, and S12/S14 assert each lane mutation actually LANDED so a no-op cannot read as a passing floor. LEG 2 is the live tree and must print OK. THE STABLE CLAIM IS THE PAIR, never a site total, which moves with every doc edit. The number to distrust here is a comfortable zero from leg 2 alone: it is equally produced by a census whose extractor matched nothing, which is why leg 1 runs first and why the report prints its denominator. Read the FULL census (no --check) for the report-only rows: --check judges only STRUCTURALLY-attributed sites and is silent on prose-attributed ones BY DESIGN."
---

# An ordering claim is falsified by an append

ANVIL's emit projections are mutually exclusive because **a later pass excludes the marks
of every earlier one**. That rule is stable. The sentence authors reach for to explain it —
*"this pass runs **last**, so it excludes every sibling mark"* — is **not**: it names a
**position**, and appending an eleventh surface makes the tenth's copy of it false exactly
the way appending the tenth made the ninth's false.

Measured at `STRUCTURED-EMISSION-EXPANSION-2.4` and **re-derived from a producer at
`-2.4d`**: the idiom stood at **144 sites across 30 files**, of which **48** in the
repairable layers were non-`OK`; **42 were repaired, across 12 files** — not the 10 that leaf
published — and **6** were correct as written. Every repaired one had been true when it was
written. The repair commit also **added one** site (a catalogue row quoting the idiom), so
the repairable layers ended at **7** non-`OK`, not 6.

- **Only two passes may say it, and they mean different things.**
  `nested_generate_loop` is the last **projection** — its sentences say *"last of the
  ten"*, and the count is checkable. `case_qualifier` is the last pass in the **chain**,
  and is deliberately *not* a projection (*"a qualifier decorates the statement the emitter
  writes anyway"*), so its bare *"runs last"* is true. Everything else must state the
  **relation**: *"runs after `cone_function`"*, *"excludes the marks of the passes that run
  before it"*. Those survive any number of appends.
- **A parenthetical reason does not narrow the claim.** *"Runs LAST (after
  cone_function)"* still asserts last-ness; the parenthetical says **why** the pass sits
  where it does, not **what set** it ends. Reading it as a scope is what makes a sweep
  conclude *"most of these are relative and fine"* and leave the defect in place.
- **The repair direction matters as much as the repair.** Rewriting the sites *up* to the
  absolute reading — making them all say *"last of the ten"* — would falsify the ones that
  are genuinely about a relation. The corpus already contained the right form before the
  census did: `book/src/structured-emission.md` says *"the pass runs after `case_mux_if`
  and the seven earlier projections"*, and that sentence has never needed touching.

**The class is a JOIN, which is why it is watchable where a prose claim is not.** The
executed order is derived from one file, and the subject of a sentence is read off the
declaration, call site or filename it belongs to. `scripts/pass_order_census.py --check`
runs in **1.31 s** warm (median of 4) against `scripts/check_doctrines.sh`'s own **21.48 s**
uncontended — both re-measured at `STRUCTURED-EMISSION-EXPANSION-2.4d`, which found the
published 1.44 s and 31.02 s were single samples and neither reproduced. A **rebuild after a
real source edit was observed at 97.56 s**. `STRUCTURED-EMISSION-EXPANSION-2.4a` registered
it as `PASS-ORDER-CLAIMS`.

**Two traps this class taught, both worth carrying past it.**

1. **A line-keyed census cannot see this class.** `STRUCTURED-EMISSION-EXPANSION-2.3a`
   measured four sibling defects hiding behind a single `///` line break, and the same
   thing happened again here — `src/config.rs`'s *"the five / other per-gate
   projections"* is invisible to a line-keyed `git grep` and was found only by a census
   that flattens the file first. Flatten before you match.
2. **The name beside the idiom is usually the SIBLING, not the subject.** *"this pass runs
   last, so a replication `generate_loop_emit_prob` already claimed is not also nested"* —
   nearest-name attribution reads that as `generate_loop` and reports the tenth surface's
   own correct sentence as a defect. Two rules cut it: a **declaration outranks** a name
   mentioned in its own doc comment, and *"this pass"* / *"that one"* is **anaphoric**, so
   attribution is **refused** there rather than guessed. What remains prose-attributed is
   reported and read by a person; only structural attribution is gated. The neighbouring
   failure — publishing a hand-triaged subset as if it were the producer's output — is
   `STRUCTURED-EMISSION-EXPANSION-2.3a` finding (1) in
   [`docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md`](../tasks/STRUCTURED-EMISSION-EXPANSION-2.md),
   where a post-triage **3** was published where the producer says **6**.
