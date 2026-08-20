# `scripts/collection_bound_operation_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**whether the operation a registry record names as a collection's MEMBER BOUND has a subject
at all** — the sibling of the two probes above, which cost a member *leaving* and a member
*growing*, where this one asks whether a member can leave. Selects the collections **from
the registry** (`limits.file_count.status == "unmet"`), never from a list, so a fourth
cannot slip past. Selects on `unmet` **or** `inapplicable` — both mean *no operation bounds
this member count*, one before the ruling and one after — because selecting `unmet` alone
would have dropped a collection out of the universe **in the commit that acted on the
measurement**, leaving `0068`'s own falsifier unwatched for the collection it was most about
(`-2.4a`'s amendment). **Three legs, never summed**
([`0068`](../decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)):
**SUBJECT** — members in the retirement state the named operation acts on, read from that
state's own declared carrier, with `unrepresentable` a **distinct verdict** from `0` because
`docs/evidence/`'s 8 enforced digest fields carry no status at all; **REMOVAL** — members
ever deleted or renamed out over **all** history, the operation's *effect* rather than its
marker, so it needs no per-collection vocabulary and is the leg that generalises;
**PRECONDITION** — `archive_terminal`'s own *"not needed in ordinary reading"* made
measurable as inbound references from outside, split by whether the citing file is a
**Tier-1 mandatory read** or a **registered doctrine check**, both derived (from
`SESSION_BOOTSTRAP.md` and the driver's `DOCTRINES` array) rather than listed. Measured
`2026-08-14` over four collections: subject **72 of 91** (`docs/tasks/`) · **0 of 68** · **0
of 92** · **unrepresentable**, **0** removals ever anywhere, **1,078** / **418** / **495** /
**15** references. **The `docs/tasks/` row is the one to read**: a genuinely NON-empty
retirement class, still rejected on the precondition leg alone — `0060` §(a)'s hand-made
ruling re-derived mechanically, and the proof that the SUBJECT leg is not a constant.
Members come from `live_doc_inventory._parts` **reused** — a forked selector read
`docs/decisions/` at 68 where the registry's own reader says 67, having dropped the
`exclude`. **The citation leg is a deliberate UNDER-count**: a stem match catches every link
and path mention but misses a bare backticked `` `0046` ``, and the bias argues *against*
the conclusion the probe is cited for. **NOT a gate** — the exit code is instrument health,
so an unbounded collection prints at exit `0` while a floor trips at `2`

## Output

the three legs per collection; **15 rung-R1 control rows**. **`S7` is the one to read, not
`S1`/`S2`**: it holds two collections with **opposite** subject verdicts in one run, which a
leg returning a constant passes neither half of, where the synthetic sweep can only
approximate it. `S0` asserts the real repository silent **first** (§7's saturated-instrument
trap); `S1`/`S2` are the two halves of one leg (sweep the live value ⇒ every member carrying
a state flips; leave it ⇒ none does); `S4` proves a Status-less index row reads **unknown**
rather than `accepted`; `S8` holds the widened universe open so executing a ruling can never
again shrink the record's own falsifier; and `F1`–`F6` are six floors including §9's *delete
the subject* — `F1` **failed rather than passing** when the selector widened, the row
catching its own staleness
