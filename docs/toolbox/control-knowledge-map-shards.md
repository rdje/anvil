# `scripts/control_knowledge_map_shards.sh`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether `KNOWLEDGE-MAP`'s **set-wide** derive-and-diff can fire, and — the half that matters
more — whether it stays silent on every near miss. When the map became a bounded root index
over a trie of shards, the gate's subject went from ONE file to a SET, and a check still
comparing one file would leave every shard ungated **while printing the same reassuring
line**. **10 rows on a CONSTRUCTED git fixture**
([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md) rung R1 — its own
throwaway repository, its own fact cards, its own bundle copy, so there is no substitution
to mis-apply and `exit 9` cannot occur), exit-code discriminated (`1` fired · `0` silent ·
anything else **the check is broken**), with the unmutated fixture asserted silent **first**
against §7's saturated-instrument trap. **Rows `C` and `D` are the pair to read**: `MISSING`
is the direction anyone would write, `STALE` is the one a one-sided diff cannot see — and it
is not hypothetical, because a pure-recomputation split MOVES files whenever the fact set
changes shape. **Row `G` is the portability row**: a fact set small enough to need no shards
must stay silent AND keep the original `## Questions → fact` heading, so a fresh adopter of
the portable bundle is unaffected. **Row `J` pins a RESIDUE executably rather than
describing it**: the split divides a node whose ROWS exceed the bound and has **no branch
for an index node that is too WIDE**, so the same 12 facts that are silent at 1,500 B fire
at 700 B — on the ROOT INDEX and on no shard, which `J2`/`J3` assert separately. Owner
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3`; live headroom **3,281 B of 32,768** over 45
entries

## Output

10 rows PASS/FAIL + exit status; sandbox under `.cache/scratch/`, rebuilt per run
