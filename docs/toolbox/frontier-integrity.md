# `scripts/frontier_integrity.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

a task tree's `## Current Frontier` that a session cannot act on unambiguously — **two rows
numbered `1`**, one leaf in two rows, a row whose `Status` contradicts the node it names, or
a **container in an ordered slot** (`docs/TASK_TREE.md` Current Frontier Rules).
`MEMORY_ARCHITECTURE.md` §5 makes that row *the* resume step, so this is a resumability
defect, not tidiness — found at `.12a`, **17 violations over 6 trees**, two of them leaves
complete and committed while their node still read `pending`. **Convention-independent:** 18
trees drop a closed leaf's order to `—`, 32 keep it, so order-sequence contiguity is
deliberately **not** asserted. Floors on zero files / tables / rows / nodes at **exit 2**,
distinct from a violation's `1`. **A LIVE GATE CAN PARSE ITS TWO SIDES AT DIFFERENT DEPTHS,
AND ITS OWN REPORT IS WHAT HIDES THAT** (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.28`):
the frontier-row filter was `[A-Z0-9-]+\.[0-9A-Za-z]+` — **one dot** — while `NODE_ID` reads
any depth and `docs/TASK_TREE.md` *ID Rules* define `<TREE>.1.1.1` unbounded, so a deeper
row was dropped by a bare `continue` and all four assertions passed over it in silence. **47
of 317 rows (14.8 %) across 8 trees**, deepest `IDENTITY-DEEPENING.3b.2b.2a` — and `270
row(s); 0 violation(s)` printed the **accepted** count, so a missing seventh of the subject
read exactly like a clean repository. Widening found **0** new violations, so nothing was
masked; what was wrong is that nothing *could* have been. **Why eleven green control rows
never saw it — the transferable half:** `F1`–`F11` build `rows` dicts and hand them straight
to `violations()`, so they **bypass the extractor entirely**, and a control that constructs
its own input cannot see a defect in the code that would have produced it. `parse()` is now
`parse_text()` + a file wrapper and rows **`P1`–`P5` parse TEXT**, proved load-bearing by
rebinding `ROW_LEAF` to the pre-fix pattern in-process (rung R1 — no file touched, so `exit
9` cannot occur). ****A FIFTH ASSERTION LANDED AT
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.52`
([`0096`](../decisions/0096-until-unblocked-names-an-actor.md)), and it is the FIRST that is
NODE-DRIVEN.** `docs/TASK_TREE.md` keeps a `blocked` node out of the ordered frontier *until
unblocked* and PNT picks from that frontier, so a blocked leaf is unpickable — and **nothing
promoted one when its blocker went**. `-4.40`'s two rulings had existed for days and it was
still `blocked` at order `—`. A blocked node now declares `Unblocked-by:` naming record or
leaf ids; the check fails one that declares **none**, and one whose ids are **all**
satisfied — a blocker is discharged only when *every* id is, which is the direction that
cannot cry wolf. An id resolving to neither is **`blocker-unevaluable` at exit 2**, never a
pass. A **sealed** tree is exempt by contract (`0062` §(c) forbids promoting its nodes), not
by silence. **THE FINDING UNDER THE FINDING:** assertions 1–4 walk `rows` and reach a node
only through the row naming it, and **472 of 970 node records (48.7 %) are named by no row**
— so this check's own `status-vocabulary` assertion reaches **0 of the 10** live nodes that
breach it, which is `-4.53`'s subject. **Shown red on the live tree before green:** `-4.40`
was promoted in the same commit, because a check that has only ever fired on a fixture is
not known to fire. A fifth assertion was designed, measured and DROPPED rather than
shipped:** *every backticked leaf cell must match the id grammar* would convert silent drops
into loud reports, but flags **56 of 373** live cells — frontier table **shape** is
heterogeneous (one tree's frontier is prose; two use suffix-only `.1` references) — and a
gate that cries wolf gets deleted, taking its real coverage with it

## Output

per-violation lines + a totals line; **29 rung-R1 `--self-test` rows**; run as one leg of
`MEMORY-ARCH` on every commit and in CI
