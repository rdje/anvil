# `scripts/instrument_catalogue_census.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a tracked instrument that no catalogue names**, so the front door a session is told to
read cannot route to it. `SESSION_BOOTSTRAP.md` puts [`TOOLBOX.md`](../../TOOLBOX.md) in
**Tier 1** — read every session, on the ground that it holds *"the instruments to reach for
**before** reading `src/`"* — and a session following that instruction can only reach an
instrument the catalogue **names**.

**What already holds is not this, and the difference is the whole reason the class had no
owner.** `ENUMERATION-PARITY` pair 11 holds `TOOLBOX.md`'s member rows against
[`docs/toolbox/`](.) at **exact parity in both directions**: a row without a record fails,
and a record without a row fails. Both of those sets **are the catalogue**. Nothing compares
the catalogue against the *population of instruments that exist*, so an instrument can be
written, tracked, cited by a task leaf and never enter the front door, with every gate green.

**It reports a population and classifies nothing, deliberately.** The orphan set is
**heterogeneous by construction**, and a naive *"every script needs a row"* reading would cry
wolf: a per-record `reverify_<id>.sh` is one decision record's own producer rather than a
general instrument. Which orphans *should* carry a row is
`INSTRUMENT-CATALOGUE-MEMBERSHIP.1`'s to decide **by reading them** — the discipline
`REVERIFY-EXECUTABILITY.5a` recorded after a predicate accused two already-compliant records,
and `.0` of that tree after a cheap detector fired **16** times with **1** real.

**The predicate is the crudest one that cannot be wrong in the direction that matters:** a
**verbatim path occurrence** in `TOOLBOX.md`, in any `docs/toolbox/` record, or in
`DOCTRINE_ENFORCEMENT.md` §10's registry — the last because a registered doctrine check is
catalogued *there* by design and `TOOLBOX.md` deliberately does not duplicate it. It
**over-counts `named`** (a path mentioned in passing already counts), so the orphan figure is
a **lower bound**, which is the honest direction for a population nobody has classified.

**NOT a gate.** Nothing here decides whether an orphan is a defect, and until `.1` rules a
gate would block commits on a question with no answer.

## Output

the tracked universe, the named/orphan split, and every orphan path. **7 rung-R1
`--self-test` rows.** `S5` is the one to read: it **starves the catalogue corpus** and
requires a known-catalogued instrument to become an orphan, which is what makes *"it reads
the catalogue"* an experiment rather than a description; `S4` requires a fabricated path to
read as an orphan, so the bucket cannot be a constant; `S2` and `S3` pin the two ways an
instrument is legitimately catalogued — a `TOOLBOX.md` row and `DOCTRINE_ENFORCEMENT.md` §10
— so an inverted matcher fails rather than reporting a tidy zero. `S7` asserts the
**denominator**: `named + orphan == the universe`, because a partition that does not sum is
the sub-tally-under-a-right-headline defect this repository has hit twice. Three floors at
**exit 2**, including a catalogue corpus that did not load — under which every script would
read as an orphan and the run would look like a catastrophic finding rather than a broken
instrument.
