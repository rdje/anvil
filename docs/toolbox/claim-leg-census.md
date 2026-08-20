# `scripts/claim_leg_census.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a published claim whose producer no reader can run** — measured over this repository's
dominant publishing surface, the `Verification:` field of every node in `docs/tasks/` (**479
published of 546**, `2026-08-15`). **The three legs are measured at DIFFERENT STRENGTHS and
the report says so rather than averaging them.** Legs 1 and 2 are **lexical and therefore
UPPER BOUNDS** — *"names a runnable producer or a canonical toolchain command"* (**≤ 78.3
%**) and *"names a control"* (**≤ 10.9 %**) — because a field that MENTIONS `scripts/foo.py`
matches identically to one that ran it, and the bias runs **toward** the flattering reading,
which is the direction that must never be published as a count. **Leg 3 is STRUCTURAL, and
that is the whole design.** Its own first question is *"is the producer tracked?"*, which is
a fact about the tree, so every producer-shaped token is resolved against `git ls-files`
**and** against `git log --diff-filter=A` — four buckets: `tracked` **203** · `retired`
**5** (absent at `HEAD`, recoverable with `git show`, and NOT a breach —
[`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) already rules
them legitimate) · `untracked` **4**, the breach proper · `none` **267 — 55.7 %**, naming no
producer at all. **THE `retired` BUCKET IS A CORRECTION THIS CENSUS SHIPPED WITH, and it is
the transferable half:** a three-bucket first cut reported **9** breaches, five of them
citing checks this repository *deliberately* retired (`check_diagnosis_evidence.sh` with
`CODE-CHANGE-EVIDENCE`, `markdown_table_continuity_census.py` into
`check_markdown_tables.sh`), so publishing 9 would have cried wolf on compliance — caught
because the number was hand-checked against the repository's own vocabulary before it was
written down. **The lexical form of leg 3 was designed and REFUSED**, in advance rather than
after: *"does the field say whether the claim is watched?"* is prose over prose, and
[`0055`](../decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) §(c)
already measured what that is worth here — a predicate that passes the one case it was built
for is measuring nothing. The leg-2 vocabulary's `control_*` half is **derived from `git
ls-files`**, so a control added tomorrow enters it without an edit. **NOT a gate**, and that
is a ruling with a number behind it (`0071` §(c)): the narrow predicate fires on **0.8 %**
and is blind to the **267** where both motivating breaches live, while the wide one cries
wolf on 55.7 % of fields correct by the convention in force when they were written

## Output

the three legs with their strengths, then every never-existing citation by node, every
retired one, and the longest `none`-bucket claims. **18 rung-R1 `--self-test` rows**
(constructed text + in-process rebinding, so `negative_control.sh`'s `exit 9` cannot occur).
**`S3`/`S3b`/`S3c` are the trio to read, not `S1`**: never-existing ⇒ breach,
retired-but-recoverable ⇒ **not** a breach, and the **same field** flipping between them
when only the *history* is swept — a leg returning a constant passes none of the three. `S0`
asserts the real repository clears every floor **first** (§7's saturated-instrument trap);
`S2` is §9's *delete the subject*; `S10` holds worst-case-wins on a field citing one live
and one ghost producer; and `F1`–`F5` are five floors at **exit 2**, of which `F4` refuses
an all-`pending` population as **vacuous** rather than reporting a clean `0/0`
