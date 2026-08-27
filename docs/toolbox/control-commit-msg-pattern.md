# `scripts/control_commit_msg_pattern.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries
this instrument's one-line summary and its invocation.

## What it pinpoints

**whether the commit-subject shape gate can FIRE on a filename — and, the half that matters more,
whether it stays SILENT on every id this repository actually mints.** `.githooks/commit-msg`
accepted `[0-9A-Za-z]+` as a segment until decision
[`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md),
which reads `MEMORY.md` as tree `MEMORY`, segment `md`: a **filename** passed the shape gate and
then resolved against nothing. The grammar is now *a segment starts with a digit*, and this is
what makes that claim re-runnable.

**Two carriers, and the second is the oracle.** Every row runs against the pattern
`live_doc_inventory._hook_subject_pattern()` extracts — the same string the **resolution** leg
reads, so the two cannot disagree — *and* by **executing the hook** on a real message file,
because the extracted regex is a Python translation of a bash `[[ =~ ]]` with a POSIX class and a
translation is a proxy. Both verdicts print per row, so a proxy/oracle disagreement is visible
rather than averaged away.

**The live corpus is the floor, before any fixture.** The pattern is swept over every
governed-era commit subject and must reject **only** the pinned member of
`class_limits.maintained_reference.authority_grandfathered`. A tightening that quietly rejected
real history trips the floor rather than reading as a clean run.

## Output

14 rows PASS/FAIL plus the corpus line, and an exit code that separates the three verdicts: `0`
every row holds, `1` a row failed, `2` a floor tripped (the hook not executable, the segment class
not the one being asserted, zero subjects accepted, or a stray rejection in real history).

**Two rows exist to keep the leaf honest about what it did NOT change.** `C9b` (an unspaced
colon) and `C10b` (a one-letter tree) are **pre-existing** rejections the leading-digit grammar
neither introduced nor removed; both were discovered by fixtures that failed on the first run and
are kept as rows rather than deleted, because a control that does not separate what a change
gained from what it inherited will credit the change with the wrong property. `C12` is the
delete-the-subject row ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)
rung R1): relaxing the digit back out of the extracted pattern must make the filename subject
accepted again, or the digit is not what is doing the work. No file is mutated at any point, so
*the mutation did not land* cannot occur here.
