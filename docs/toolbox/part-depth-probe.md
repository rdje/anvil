# `scripts/part_depth_probe.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**what a PART is for each `maintained_reference` singleton — and whether that depth is the
surface's own or the one that produces a better number.**
[`0091`](../decisions/0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md)
fixed the method and ended with an honest limit — *a live population of one … a reason not
to apply it to a third surface without measuring that surface first*; this is that
measurement, over **14** surfaces / **955,492 B**, with the population **derived** from
`docs/live-doc-registry.json` (`maintained_reference` ∧ `singleton`) and a **floor at exit
2** if that selector matches nothing. **Five legs, never summed. ANATOMY** compares three
candidate selectors — `_parts` at level 2, at level 3, and NESTED level-3 —
**partition-floored** at level 2 so a dropped section cannot hide in a percentage.
**ADDRESSING** is the leg that supplies the missing referent: these singletons have **no
contract document** (each authored its own section set), so the probe resolves every `§N` /
`section N` / `step N` / `part N` and every `path#fragment` across the tracked corpus
against the surface's own headings and reports the **level** they land on — and it
**abstains below five**, because a 3-versus-2 sample is not evidence about a contract.
**MASS** is the share of level-2 content already inside a `###`, at a **strict majority** (a
definition, not a threshold), and **neither leg descends alone**. **FLAT-SCAN** measures
what `heading_level: 3` costs: bytes dropped before the first `###` and parts spanning a
`##`, non-zero on **8 of 8** surfaces that have one. **FENCE** reports masked bytes **and an
ORDERING INVERSION test**, which is the leg that earns its place — a percentage called
`CODEBASE_ANALYSIS.md` tolerable while its `Module map` is **160,820 B raw** and measures
**2,162 B**, the **second** *smallest* (**corrected `2026-08-19` at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.46`**, which read *third* here). **NOT A GATE**:
a surface with no admissible depth prints at 0, a tripped floor at **2** **A FIFTH LEG SINCE
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63a` — COLLECTION:** which parts are a
*collection wearing a section*, by the same two-legged method one level down
([`0098`](../decisions/0098-a-part-whose-contract-is-one-row-per-member-is-bounded-at-the-member.md))
— a strict majority of the part's bytes are member rows **and** every path a row names
resolves, so the member set is DERIVABLE rather than hand-kept; plus how the repository
actually cites it, by member or by section. **7 of the class's parts qualify** (6 here, 1 in
`DOCTRINE_ENFORCEMENT.md`), and `TOOLBOX.md` is cited **25×** more often by member than by
section with **72 of 72** members cited.

## Output

the anatomy table, a verdict **per surface with its reason**, then the flat-scan and fence
legs. **26 rung-R1 `--self-test` rows**: `S0` clears the live subject's floors **first**
(§7's saturated-instrument trap), `P1`/`P2` and `F1`/`F2` are the two floors in both
directions, `A1`–`A3b` prove the addressing leg reaches **both** verdicts and abstains at
its exact boundary, `R1`–`R5` walk the rule through every branch it has, `N1a`/`N1b`/`N2`
assert the nested selector's three properties **on the live population**, `D1` proves the
flat-scan conclusion non-vacuous, `I1`/`I2` fire and stay silent, and `T1` compares `git
status --porcelain` either side. **Writing it corrected a claim the ruling was about to
publish:** nested coverage does not *equal* the level-2 partition's, it **rises** up to 4.53
pp on heading accounting, so the asserted property is one-sided
