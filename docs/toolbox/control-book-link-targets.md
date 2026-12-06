# `scripts/control_book_link_targets.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether **`BOOK-LINK-TARGETS` can fire**, and whether it stays silent on every near-miss. 10
rows: a link escaping to a repo-root file and one whose **text wraps across a newline** must
FIRE; a fenced dead link, a valid in-book link, an external `http` link, an in-page anchor
and an image must stay SILENT. A **count-floor** row proves a neutered extractor fails
on the floor. The control confirms each test link reached the copied chapter and checks
that the corresponding diagnostic names that link. **PROMOTED OUT OF `.cache/`
AT `CLAIM-VERIFICATION-ADOPTION.1f`, and the gap it closes is the finding**:
`BOOK-LINK-TARGETS` is a **registered** doctrine that had **no tracked control**, so `.1c`'s
sweep of *"every control this repository tracks"* enumerated 13 and could not see the 14th.
A tracked-universe derivation is blind to an untracked member **by construction**, which is
`0057`'s shape a third time

## Output

The check runs against copies of the tracked book files in a unique directory
under `.cache/scratch/`. It reads the live Git index for the chapter list and
removes the fixture on exit. The control reports ten rows and checks the clean
copy before and after the cases. A failure to run the check returns exit `2`.
