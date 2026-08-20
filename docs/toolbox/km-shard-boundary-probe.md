# `scripts/km_shard_boundary_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**whether a shard boundary actually BOUNDS a shard** — the design question the profile above
cannot answer, and the producer `-2.5b`'s candidate-boundary measurement never had (it was
ad hoc, which is the leg-3 breach
[`0075`](../decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md) ruled on one
commit earlier; this promotes it). **TWO LEGS, NEVER SUMMED.** PARTITION re-derives the
three candidates: first WORD **45** buckets / worst **22.1 %**, first LETTER **16** / **45.5
%**, source COLLECTION **2** / **50.7 %**. TRIE answers what a partition cannot — if every
emitted file is a bounded node of a trie over the question text, does a bound hold? **229
files, depth 4, largest 29,351 B, 0 over bound, 0 unsplittable**, swept at 16,384 / 32,768 /
65,536 / 131,072 so no result depends on one number. **THE TOTALITY LEG IS THE ONE TO
READ:** question text alone is **not** a total discriminator — **6** question texts are
published twice by two different facts — so a question-keyed trie reaches a node it cannot
divide, and **an undividable node is an unbounded file wearing a bound**; appending the fact
id gives **1,618 distinct sequences over 1,618 rows**. **PATH COMPRESSION IS CORRECTNESS,
NOT OPTIMIZATION**: every question beginning *how do I* agrees for three tokens, and a
splitter that treats one non-discriminating level as a dead end reports the design unbounded
when it is merely deep — the error this probe made on its first run. **IT ALSO CAUGHT ITS
OWN BROKEN PARTITION**, and that repair is the part to steal: `collection` read the fact
**id** instead of the path and reported the whole map as **one bucket at 100.0 %**, printed
without complaint beside two that worked. A count floor cannot see it; an **oracle the
instrument did not build** can — the map header names both its key count *and* the
directories the generator scanned, so both are now floors, each proved live by a passing
twin (`F4`/`F4b`, `F5`/`F5b`). **The cost model is a declared LOWER BOUND** (per-file
headers unmodelled), so it sizes a ruling and never predicts generator output. **NOT A
GATE**, and it changes no generator, check, map or registry byte. **SINCE `-2.5b2` IT READS
THE SHARD SET, and its INDEX COST MODEL WAS CORRECTED IN THE DIRECTION THAT MATTERS:** the
rows moved out of the root view into the emitted shards, so an extractor still reading only
the section between the two headings would report a zero over the surface it exists to
measure (`S8`/`S8b` hold the new source in both directions, the second by passing the same
map with no shards and requiring the floor to fire). And the entry model costed a child at
`len(key) + 8`, which under-reported an INDEX node badly enough that a node wide enough to
blow the bound printed comfortably inside it — it now models the entry as the generator
renders it, and the row that asserted *no node exceeds the bound* at a bound the index does
not fit **FAILED on the corrected model and was rewritten against the surviving invariant**
rather than the model being re-loosened. **The residue the correction exposes is
`-2.5b3`'s**: the split has no branch for fanout

## Output

the two partitions legs, the totality verdict, then the trie's file count, depth, largest
node and every node that could not be split. **21 rung-R1 `--self-test` rows**: `S0` clears
the live map's floors first, `S2` is §9's *delete the subject* (a bound above the total ⇒
exactly ONE file), `S3` sweeps the bound so a leg returning a constant fails, `S4`/`S4b`
hold the fact id load-bearing in both directions, `S5` proves row order never reaches the
output, and `S9`/`S9b` hold the corrected index cost — a wide index is reported over the
bound, and an entry costs more the deeper it sits
