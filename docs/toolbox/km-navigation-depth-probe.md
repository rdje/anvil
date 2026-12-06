# `scripts/km_navigation_depth_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what a RECURSIVE index costs a reader to descend** — measured on the **emitted** shard
set, where `km_shard_boundary_probe.py` below sizes a *design* from a declared lower-bound
cost model. The two are complementary and neither replaces the other. **FOUR LEGS, NEVER
SUMMED. DEPTH:** the per-member **minimum** route, which is what `--authority` reports,
re-derived here independently of that module. **ROUTE:** the per-member **maximum** — a
question-keyed index does not let the reader pick a route, *their question* picks it, so the
minimum is the best case and the maximum is what a reader can actually pay. Measured
`2026-08-17` at a basis of **171 facts / 1,669 question keys / 232 shards**: reported depth
**3**, worst route **5**, **68 of 93** members (73.1 %) paying more than the reported number
⇒ `-2.38`. **That share is a COUNT, not a magnitude** — the depth understatement is 3 → 5.
Reported beside it, never applied silently. **EQUIVALENCE:** whether *at the target* and
*under a bucket that did not have to split* are the same set — **91 = 91, identical** —
which is the step
[`0079`](../decisions/0079-a-fixed-depth-target-does-not-bind-a-recursive-index.md) rests
on, and it is **measured rather than assumed**: an index node carrying rows of its own
breaks it, and row `S6` does exactly that on constructed input. **FLATTEN:** the **set
cover** over each deep member's top-level ancestors — never one parent apiece, which is what
`-2.37`'s own first measurement read and what made its cost look larger than it is — with
each candidate's subtree **row content bytes** against the bound. Minimal set `what` alone
at **1.91×** ⇒ unavailable. **THE BOUND *AND THE BASIS* ARE READ FROM THE MAP'S OWN
HEADER**, an oracle the generator wrote about its own output; a header stating neither is a
**floor** rather than a default (`F3`/`F5`), proved live by `F4` against the generator's
config. **The BASIS line is printed ABOVE every figure and is the half added by `-2.40`**:
every number here is a function of the fact/key/shard counts, and a record carrying
`answers:` keys is **one of its own inputs**, so figures taken before it exists reproduce at
**no commit** — which is what `0079` published until it was corrected. The declared shard
count is also **cross-checked against the walk**, so a basis that does not describe the tree
is a floor rather than a footnote. **NOT A GATE**: a depth of 9 prints at exit 0 while a
floor exits **2**

The probe reads the materialized map and its shards on disk and takes the
fact membership from tracked files. A missing map reports the refresh
command. An unreadable page or a shard-count mismatch prevents a measurement.

## Output

the four legs, then every member past the target with its minimal parents, then the flatten
table. **14 rung-R1 `--self-test` rows** (constructed graphs and swept parameters, so `exit
9` cannot occur): `S0` clears the live floors **first** (§7's saturated-instrument trap),
`S3` holds min and max as **two** quantities, `S4`/`S5` sweep the bound and the target so a
leg returning a constant fails, `S6` is the anti-tautology row, `F1`/`F2` are *delete the
subject*, and **`F6`/`F7` are the basis pair** — `F6` fires on a fabricated shard count
**and passes on the agreeing one**, `F7` holds it against the **live** tree, without which
`F6` proves only that a fabrication fires and says nothing about the repository
