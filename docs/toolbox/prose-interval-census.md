# `scripts/prose_interval_census.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a claim asserted mid-sentence in layer-C prose, which the census above structurally cannot
see** — `claim_leg_census.py` scores whether a task-leaf `Verification:` **field** names a
producer, and
[`0073`](../decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md)'s
own correction named the residue: *"this number was prose that looked like a measurement — a
duration, in a narrative clause, of exactly the kind no census sweeps."* **THE SCOPE RULING
IS THE FIRST DELIVERABLE**, since *"a number in prose"* is unbounded: the subject is a
DURATION (`<quantity> <time-unit>`) in tracked `docs/decisions/*.md` body prose, excluding
fenced examples, the indefinite-article form (idiom far more often than measurement), ISO
dates (read only as ENDPOINTS), `docs/tasks/` (owned), and every non-duration number
(unbounded, and with no discriminator). Measured `2026-08-16`: **18** claims across **8 of
74** records over 5,332 blocks — **15 sourced · 3 unsourced**. **THE PREDICATE'S SCOPE IS A
MEASUREMENT AND THE OBVIOUS PHRASING LOSES:** *"does the SENTENCE carrying the interval name
an endpoint?"* reports **13 of 18** unsourced and puts `0057`'s correct *"Seven weeks"*
among them — its endpoint sits one sentence back — so a sentence-scoped gate cries wolf on
day one; `--scope` keeps both as a swept parameter. The opposite bound is equally live:
`0073`'s Consequences bullets carry **no blank line between them**, so a blank-line-only
splitter merges four bullets and the seeded defect inherits a work-unit id from a
**neighbour**. **ITS OWN VERDICT IS A DECLINE, and the number that decided it needs no
hand-classification**
([`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)): one
clause is published **verbatim twice** in `0073`, at lines 137 and 183, and the predicate
calls the first `sourced` and the second `unsourced` — **a predicate that gives two copies
of one sentence opposite verdicts is reading its neighbours, not the claim.** **THE
MEMBERSHIP FLOOR IS THE PART TO STEAL:** `.0`'s count floor was green while its pattern
carried **three** defects that nearly cancelled — `writ`**`ten days`** matched for want of
`\b`, sentence-initial `Seven weeks` missed for want of `(?i)`, and `eight`⏎`days` missed
because `git grep` is line-wise — publishing **17 across 9** where the truth is **18 across
8**. A floor asking *"is the result non-zero?"* cannot see that; one asking *"does each
declared exemplar contribute a hit?"* can, and its members are swept so the floor is proved
live rather than inert. **NOT A GATE**

## Output

the population, the two buckets, then every claim with its verdict and the endpoint kinds
that resolved it. **24 rung-R1 `--self-test` rows**: `S0` asserts the live repository clears
every floor first; **`S1`/`S1b`/`S1c` rebind the pattern to `.0`'s own value in-process** so
both halves of the correction are proved live rather than asserted; `S9` holds
paragraph-silent against sentence-FIRES on the same correct claim; `S10`/`S10b` neuter list
splitting and watch the same text flip to `sourced`; `S12`/`S12b` run the two exemplars
against the **real** files; and `F4`/`F4b` put the membership floor in both directions
