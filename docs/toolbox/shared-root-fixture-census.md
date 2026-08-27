# `scripts/shared_root_fixture_census.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**every path derived from the shared scratch root, classified by whether two concurrent
processes would share it.** `CI-GATE-HEALTH.10` closed the live instance; this answers the
question that leaf could not — **what stops the next fixture re-opening the class**, and
specifically whether a static predicate over the source could be a gate leg without crying
wolf. **IT MEASURES AND DOES NOT DECIDE:** the ruling is `.11`'s, and what this contributes is
the population and the **cry-wolf denominator**, because a predicate proposed as a gate is
judged on what it says about the sites that are *correctly* not per-process.

**FOUR CLASSES, and the third is the whole argument.** `PER_PROCESS` (through
`paths::process_scratch`, or naming `process::id()` by hand — an empty class is a **floor**,
since the repair pattern must stay visible). `ROOT_ONLY` (the bare root: the product default,
which **must** stay shared). `NOT_CREATED` (a fixed name joined onto the root to build a
**string** that never reaches the disk — this repository has exactly one, a hunt test needing
a plausible already-deleted path to prove `repro.sh` substitutes it away). `FIXED` — the
breach class. Separating the third from the fourth is a **dataflow** question no regex
answers, so it is answered by a **declared, cited allowance**, and that allowance is reported
**as cry-wolf** rather than subtracted quietly: a predicate that exempts its own false
positives measures nothing (`DOCTRINE_ENFORCEMENT.md` §9).

**`0047`'s R1 IS UNAVAILABLE AND THE INSTRUMENT SAYS WHY**, rather than leaving a reader to
re-derive it: making `sandbox_root()` itself per-process would break the content addressing
product code depends on, and keying off *"am I a test"* fails on exactly half the population,
because an integration test links the library compiled **without** `cfg(test)`.

**TEST SCOPE IS APPROXIMATED AND THE BIAS IS THE SAFE ONE** — at or after a file's *first*
`#[cfg(test)]`, so a helper gated early pulls ordinary code into test scope and the predicate
fires **more**, never less. The premise is asserted rather than trusted: a `#[cfg(test)]` file
whose last non-blank line is not a closing brace trips a floor.

**NOT A GATE.** A repository with ten `FIXED` sites still exits `0`; the disposition is a
leaf's, not a commit's.

## Output

the four class counts with the resolver leg reported separately from a hand-rolled PID, then
**three candidate predicates** — each rate printed beside the classes it sums over, because a
rate quoted under a description of a *different* predicate is [`0071`](../decisions/0071-a-provenance-tag-is-a-self-tick.md)'s
*number taken from another surface*, which this instrument's own first cut did — then every
firing site with its scope. **10 rung-R1 `--self-test` rows.** `S1`–`S4` pin the classifier
and the scope split; `S5` is the wrapped-chain row, the shape the live tree has and the one a
single-line regex silently misreads as a bare root; `S6` proves the declared allowance is
**counted** as cry-wolf and not subtracted from the denominator. `F1`–`F4` are the floors:
no tracked `*.rs`, no call site anywhere, an empty `PER_PROCESS` class, and a file whose
test-module convention does not hold. Floors exit `2`; a failed row exits `1`.
