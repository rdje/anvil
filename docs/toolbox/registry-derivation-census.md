# `scripts/registry_derivation_census.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**A registry sentence that derives a number the declaration beside it no longer holds.**
`live_doc_inventory.py`'s modes re-derive every declared number and **never read the prose that
derives it**, so a re-measurement moves the declaration and leaves the derivation stating the
old arithmetic — indefinitely, silently, under a fully green driver. That is
`DOCTRINE_ENFORCEMENT.md` §9's named blind spot arriving *inside* the registry, and it happened
at `WORK-UNIT-ID-DOMAIN-GAP.1a`, which took `KNOWLEDGE_MAP.md`'s answer-key p90 from 14 to 13.

**It is NOT a gate, and the refusal is a measurement rather than an omission**
([`0111`](../decisions/0111-a-derivation-states-the-formula-and-a-dated-instantiation.md)). Four
predicates were tried, each sharper than the last; their precision against the four hand-verified
instances ran **6.5 % → 11 % → 27 % → 50 %**. The decisive number is the one taken *after* the
repair: on a registry whose four disagreements are fixed, the best predicate still fires **6**
times and **0 of the 6 is real**. A check that fires six times on a correct tree gets deleted,
taking its coverage with it — [`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)
refused a proximity predicate on a weaker version of the same measurement. So the exit code is
**instrument health**: `0` it ran, `2` a floor tripped. The candidate list is the output, and
every row needs reading.

**The four false-fire shapes, which are what a reader needs to use it at all:** an
**intermediate product** before rounding (`bytes = 26 x 65 = 1,690 to the nearest KiB = 2,048`);
an **additive journal** whose first arithmetic is superseded and whose last is live
([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)); a **historical
mention** in a field that says what it used to claim; and a **mixed sentence** carrying two
dimensions at once.

**The population is derived, never listed:** every key ending `derivation` sitting in an object
that also declares a `health_target` / `target` / `ceiling` / `multiplicand` — **47** today. A
`ceiling_derivation` is compared against the **ceiling** and a plain `derivation` against the
**target**; getting that wrong was one of the four predicate versions and accounted for **9 of
15** fires on its own.

**Floored at `exit 2` on a population below 20**, because a census that examines nothing prints
the same comfortable silence as one that found nothing.

## Output

The population, the candidate count with an explicit *this is not a verdict*, then one block per
candidate naming the field, the number the prose last states, and the number declared beside it.
`--self-test` runs **7** rung-R1 constructed fixtures: a planted disagreement is found on both
dimensions, an agreeing derivation is silent, and each of the four false-fire shapes is proved
*not* to fire — which is the half that keeps the candidate list small enough to read.
