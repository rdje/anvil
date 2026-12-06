# `BOOK-CITATIONS`

Citation limit: `103`

Book chapters carry their explanation in the chapter itself. Repository task
and decision references can sit under a final provenance heading, inside
`<!--provenance-->` and `<!--/provenance-->` markers on their own lines.

The check counts occurrences in tracked chapters. It resolves task and leaf
identifiers against the task index and four-digit decision references against
the tracked decisions. Decision references can appear as an inline code
number, after `decision` or `decisions`, or in a `docs/decisions/` file path.
It skips fenced code examples and the final marked region. Move references to
provenance after putting the relevant explanation in the chapter. Lower the
limit in the same commit when the count falls.

The check reads staged chapter and limit contents before a commit, and the
committed tip in CI. It compares the new limit with the previous Git revision
using the same comparison basis as other change checks. The lexical count
cannot assess whether the chapter's explanation is clear.

Run `scripts/check_book_citations.py --report` for file totals and locations,
and `scripts/check_book_citations.py --self-test` for the focused controls.
