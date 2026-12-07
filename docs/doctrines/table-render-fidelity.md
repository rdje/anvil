# `TABLE-RENDER-FIDELITY`

Registered in **§10, The live ANVIL instance** of
[`DOCTRINE_ENFORCEMENT.md`](../../DOCTRINE_ENFORCEMENT.md), which carries this doctrine's
archetype, its check and a one-line summary. The check is
`scripts/check_markdown_tables.sh`.

## What it proves

No checked `*.md` table row over-splits past its header. A GFM row splits on every
**unescaped** `|` *before* inline parsing — a code span gives a pipe no protection — and the
spec then **ignores** cells beyond the header's column count, so that content sits in the
source and reaches **no rendered page**. In the leading-pipe tables the check reads,
it compares cells after applying the optional trailing pipe. Text after the last
separator is a cell, so a heading accidentally appended there can disappear even
when the row and header contain the same number of pipes. Give such a heading its
own line outside the table. An immediately escaped pipe remains inside its cell
before inline parsing. [GFM tables](https://github.github.com/gfm/#tables-extension-)

Measured at
`OVERFLOW-DESTINATION-INSTRUMENTATION.6` over 243 tracked `*.md` (394 tables, 2,310 data
rows): **36** malformed rows dropping **57,283** characters, including **5** cells that were
a row's own link to its detail file — and the 24,990-byte line three leaves had cited as a
*size* exhibit was dropping **97.0 %** of itself. **A ninth doctrine rather than an
assertion inside an existing one**, and the `feedback_full_factorization` test was applied
rather than waved through: that rule forbids a *second* mechanism for a job that already has
one — which is exactly why `.3` put `MEMORY.md`'s byte cap *inside* `MEMORY-ARCH` — but no
registered doctrine owns markdown **well-formedness**, so the subject is unowned and
registers on its own. **Escape-aware** (a naive pipe count yields 3 false positives out of 8
on one file) and **fence-aware** (proven load-bearing: a fenced pseudo-table passes, and the
same tree fails once the fence handling is neutered). **A THIRD ASSERTION was added at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.25`, and it REVERSES a sentence this cell used to
carry**: *"deliberately silent on rows with fewer cells — the spec pads those and nothing is
lost."* True of the **renderer** and false of the **reader**. GFM pads a short row, so
nothing leaves the source — but a **trailing** loss blanks a column silently, and a
**leading** loss shifts every later cell one column left so it renders under the **wrong
heading**, which no rendered page shows as an error. The cry-wolf worry that justified the
silence was **measured and is absent**: **11** short rows over **3,707** data rows in 540
tables, **0.3 %**, and all 11 are real. Seven were repaired in `docs/decisions/INDEX.md` by
**deriving** Date/Status/Tags from each record's own front matter — a derivation, never an
invention. The other **4 cannot be repaired at all**: two sit in a `sealed` task file and
two in a `done` one, both landed layer-B history that
[`0038`](../decisions/0038-changes-md-position-repair-by-pointer.md) and
[`0031`](../decisions/0031-ssd-volume-exclusivity.md) forbid retro-editing. So the set is
**pinned by count AND membership SHA-256**, exactly as `EVIDENCE-CITATIONS` §1 pins its
grandfathered banks and for the reason that record states: it is a historical fact, so it
cannot grow, and unpinned it would be the escape hatch that makes the assertion decorative.
The digest is over `path⇥row-text`, so a line **moving** does not break the pin while its
**content** changing does; repairing a pinned row fails **loudly** asking for a re-pin, and
the ratchet runs **down only**. **Both pin values are swept parameters** — which is not a
convenience: the control runs this check inside a fixture with no `docs/tasks/` at all, so a
hardcoded pin would fail every row of its own control, and rows **`M1`/`M2`** put the same
short row in the fixture pinned and unpinned to prove the pin is **live rather than inert**.
**A SECOND ASSERTION was added at `MARKDOWN-TABLE-CONTINUITY.4`: a line that reads as a
table row and is in NO table.** A GFM table ends at the **first line that is not a row**, so
a blank line or any other block ends it and every later `|`-line renders as literal
pipe-text — or, when it follows a blockquote paragraph, is absorbed **into the quote** by
lazy continuation. Measured at `.1`: **33** such rows across 4 tracked `*.md` carrying
**36,458** bytes, of which **five were this table** — ten doctrines in the source, five out
as table rows, three of them inside the negative-control note above. **This doctrine's own
row was one of the five that never reached a page, and this check reported the file clean.**
The `feedback_full_factorization` test decided placement and decided it the **opposite** way
to the paragraph above, which is the point: when this doctrine was written no registered
doctrine owned markdown well-formedness; it owns that subject now, and a row outside a table
is found by the parser **already** walking every table to compute each header's width.
`.1`'s separate census was therefore **retired into this check** (decision `0033`'s R1 —
remove the copy, do not keep two implementations of one predicate in sync), retrievable at
`git show 0842586:scripts/markdown_table_continuity_census.py`. The orphan scan is
`^\s{0,3}` where the table scan is `^\s*`, because 4+ leading spaces is an indented code
block; a row inside a blockquote is **out of scope**, stated rather than discovered later,
and measured empty. `scripts/control_markdown_tables.sh` exercises all three assertions
on constructed fixtures, including an appended heading, optional trailing pipes,
escaped pipes and the fixed set of historical short rows.
