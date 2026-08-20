# `scripts/km_catalog_duplication_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what an id-keyed lookup costs now that the only id-keyed surface is gone.** It was written
to answer a different question — *is `KNOWLEDGE_MAP.md`'s `Facts (by id)` catalog a
**proved** duplicate of the cards?* — and it answered it: **REPRODUCTION** (structural, an
**independent second parse**, deliberately not an import of `gen_knowledge_map.sh`, because
a projection compared against the code that produced it establishes only that the code is
deterministic) read **169 of 169** entries byte-identical, **0** differing, **0** orphans;
**RESIDUE** (lexical, an upper bound, read as an **anatomy** rather than a percentage —
`.8a` concluded *seal* from a percentage and `.8a2` reversed it from the buckets) read **0
of 4,184** catalog words surviving against the cards, the **7** against a card's own file
being `source`, the path components and three record numbers — **the pointer, and nothing
else**. **BOTH LEGS RETIRED WITH THE SECTION THEY LICENSED THE REMOVAL OF** (`-2.5c1` ruled
⇒
[`0078`](../decisions/0078-a-proved-duplicate-is-removed-with-a-rule-not-a-smaller-table.md),
`-2.5c2` executed): their last readings are the two clauses above, the code is in git
history, and **keeping them as a `0` was the worse option** — an extractor with nothing to
extract reports exactly what a clean surface reports. **ROUTE SURVIVES**, so every citation
into this instrument still runs. It measures whether the filename convention is total,
whether the replacement RULE is **injective**, and how many `[[id]]` cross-links depend on
it — **93** ids equal their filename, **77** are a hyphen-separated **suffix** of it, **0**
match nothing. **THAT TRIO MEASURES EXISTENCE AND IS SILENT ABOUT UNIQUENESS, which is the
property a rule actually turns on**: *"every id matches some filename"* reads **170 of 170**
while a lookup returns **three** files, because `mux-if-emit` is a hyphen-suffix of
`case-mux-if-emit` and of `casez-mux-if-emit`, all three live cards. **Totality is not
sufficiency.** So the leg evaluates the adopted rule — **exact basename `<id>.md`, ELSE
hyphen-suffix `*-<id>.md`** — over every `.md` the generator scans rather than over the fact
set, since **3** of those carry no `answers:` and a rule can land on one where a table could
not: **170 of 170 resolve to exactly one file and it is the fact's own**, against **1**
ambiguity for the same rule without precedence. The suffix branch is **not a prefix strip**
and the difference is live: `bootstrap-read-is-scoped-to-the-work` sits behind `0049-the-`,
not `NNNN-`. The cross-link count is a **declared over-count** whose bias argues *against*
the easy conclusion — a lexical scan cannot tell a link from prose about the link *syntax*,
so the template's placeholders and this leg's own write-up land in its dangling class,
reported **by name as candidates**, never as a defect count (`-2.36` classifies them). **The
rule is also GATED and this probe is not that gate**: `check_knowledge_map.sh` check 5
asserts total + injective + own-file every commit and in CI. What lives here is the part a
pass/fail cannot carry. **Floored on two oracles the GENERATOR wrote** into the map header —
its declared fact count and its declared scan directories — so a probe reading a different
set aborts instead of agreeing with itself. **NOT A GATE**: the exit code is instrument
health, a floor is **2**

## Output

the file size and fact count, then the ROUTE leg: the two filename conventions, the rule's
four verdicts, the precedence-free contrast, the structural cause, and the cross-link
population. **16 rung-R1 `--self-test` rows** — **25** before the two legs retired, and the
rows that went are exactly the ones whose subject went. `S0` clears the live floors first;
**`S3` is *delete the subject* RETARGETED** onto the surviving structural reader (the
header's own scan-directory declaration) rather than deleted with the section it used to
remove; `S5` sweeps the header count away from the truth so that oracle is proved live
rather than inert; **`S9`/`S9b` are the resolution rule's pair and the split between them is
deliberate** — `S9` asserts the **live** rule total and injective, while the precedence-free
contrast is pinned on **constructed** input, because the live ambiguity is a statement about
a *defect* and a row asserting a defect expires the day it is repaired (the `-2.26` class,
five times in this tree). `S9` is proved live rather than inert by rebinding `resolve` to
the precedence-free form in-process: **PASS → FAIL** on the real tree
