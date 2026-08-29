# `scripts/pass_order_census.py --counts`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this mode's one-line summary and its invocation. The default mode — the same
instrument's **ordering** join — is [`pass-order-census.md`](pass-order-census.md).

## What it pinpoints

**a published COUNT of ANVIL's emit-surface set that the set has outgrown.** The append
that falsifies a positional claim falsifies a cardinal one in the same commit: *"the four
emit-projections are mutually exclusive on a gate"* was true at four surfaces and there are
now **ten**. `STRUCTURED-EMISSION-EXPANSION-2.3` closed this class for sentences carrying
the phrase `non-version-gated`; this mode asks the same question of the phrasings that key
could not reach, and is why `-2.4b` exists as a separate leaf rather than a bullet.

**TWO DENOMINATORS, BOTH DERIVED, AND THEY ARE NOT THE SAME SET even though they are
currently the same NUMBER** — which is exactly why they are computed rather than assumed.
`emit-projections` / `emit-surfaces` means the whole `structured_emission` group (**10**);
`per-gate projections` excludes the per-*slice* one, `soft_union` (**9**); and *"the N
**other** per-gate projections"* subtracts the sentence's own subject (**8**). A mode that
carried one number would have called two of the three shapes wrong.

## Output

The two derived denominators, the claim count by layer, then every stale claim with what it
says, what the tree derives, and **how many surface names the same sentence lists**.

**`-2.3`'s DISCRIMINATOR IS MECHANICAL HERE, and building it is most of the work.** That
ruling — *a site is repaired when its number is false under every reading, and left when it
is true under the reading its own sentence names* — is what separates a worklist from a
sweep, and three shapes in this corpus are **true under their own reading**:

| Shape | Example | Why it is not a count of the set |
| --- | --- | --- |
| a **quantifier** | *"a gate is projected by at most **one** emit-surface"* | it bounds how many claim a gate, not how many exist |
| a **pairwise** statement | *"the **two** emit-projections are mutually exclusive on a gate"* | it names the pair it is about; true forever |
| a **correct** count | *"the **ten** emit-projections…"* | nothing to repair |

All three were reported as defects by the first draft, and cutting them took the population
from **87** claims to **77** and the repairable worklist from 25 to **14**. `S20`, `S21`
and `S23` hold them.

**`STALE-AND-ENUMERATES` is a different repair, not a louder one.** A sentence that *lists*
the surfaces it counts — `book/src/knobs.md` carried five such entries, one per knob, the
longest naming ten — has a stale **list** as well as a stale number, so correcting the
numeral alone leaves it wrong. Those five were five hand-written copies of one set with
nothing holding them at parity, which is
[`0033`](../decisions/0033-shadow-enumeration-classification.md)'s subject, so `-2.4b`
**removed** them rather than updating them: one canonical statement of the set survives, in
the entry that documents the tenth surface. `S25` holds the distinction.

**It shares the flattener deliberately**, and that is measured rather than tidy:
`src/config.rs`'s *"the five / **other per-gate projections**"* is split across a line break
and is **invisible to `git grep`** — `-2.4b`'s own handover figure was produced line-keyed
and under-counted itself, which is `-2.3a`'s lesson arriving for the third time in this
lane.

**Not gated, and that is a ruling rather than an omission.** The ordering sibling is a
doctrine because its subject is a **position** joined against a derived order. A count claim
is joined against a derived cardinality, but *which* denominator a sentence means is a
reading, and the three exempt shapes above are decided by patterns over English rather than
by structure. `-2.4b` re-ran it to `0` in the repairable layers and left it an instrument;
promoting it needs a negative control that can separate the exempt shapes from a real
defect on a **near miss**, which is a later leaf's question.

## Layers

Same contract as the default mode: `src/`, `book/src/` and the live root documents are
repairable; `docs/tasks/`, `DEVELOPMENT_NOTES.md` and the record layers take their own
operations ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)),
and a **generated** projection (`KNOWLEDGE_MAP-shards/`, `DEVELOPMENT_NOTES_INDEX*`,
`docs/TASK_TREE_INDEX*`) is repaired at its **source** and regenerated — never in place,
where the next `gen_*` run would overwrite it and the parity gate would fail meanwhile.
`S26` holds that classification.
