# `scripts/control_book_link_targets.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether **`BOOK-LINK-TARGETS` can fire**, and whether it stays silent on every near-miss. 10
rows: a link escaping to a repo-root file and one whose **text wraps across a newline** must
FIRE; a fenced dead link, a valid in-book link, an external `http` link, an in-page anchor
and an image must stay SILENT; and a **count-floor** row proves a neutered extractor fails
on the floor rather than passing vacuously. Every mutation's substitution count is asserted
to have LANDED before any verdict is read — the `.7` discipline. **PROMOTED OUT OF `.cache/`
AT `CLAIM-VERIFICATION-ADOPTION.1f`, and the gap it closes is the finding**:
`BOOK-LINK-TARGETS` is a **registered** doctrine that had **no tracked control**, so `.1c`'s
sweep of *"every control this repository tracks"* enumerated 13 and could not see the 14th.
A tracked-universe derivation is blind to an untracked member **by construction**, which is
`0057`'s shape a third time

## Output

10 rows PASS/FAIL + exit status; the victim chapter is restored from a `.cache/` backup
under a shell `trap`, and the sweep's own before/after `git status` proves it
