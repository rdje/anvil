---
id: gfm-table-ends-at-the-first-non-row-line
title: A GFM table ends at the **first line that is not a row** — a blank line, a blockquote, anything — so every `|`-line after it renders as literal pipe-text, or is swallowed **into** the preceding blockquote by lazy continuation
answers:
  - "why does my markdown table row render with visible pipes"
  - "why did only some rows of my table render as a table"
  - "can I put a blank line between markdown table rows"
  - "can I put a note or blockquote in the middle of a markdown table"
  - "why is half of the doctrine registry table not a table"
  - "does mdbook build fail on a broken markdown table"
  - "does a table row after a blockquote still render"
  - "what is GFM lazy continuation and how does it eat a table row"
  - "how do I find markdown table rows that are not in a table"
  - "how is this different from TABLE-RENDER-FIDELITY"
  - "why did every gate stay green while half a table was invisible"
date: 2026-08-12
status: current
tags: [markdown, gfm, docs, rendering, live-docs, gotcha, measurement, gate-quality]
evidence: docs/tasks/MARKDOWN-TABLE-CONTINUITY.md (`.1`'s rendered-HTML oracle over `DOCTRINE_ENFORCEMENT.md` §10 — 10 rows in the source, 5 out as table rows — plus the repo-wide census and its constructed-fixture negative control); scripts/markdown_table_continuity_census.py
reverify: "python3 scripts/markdown_table_continuity_census.py   # every tracked *.md line that reads as a table row but is in no table, with the bytes it carries"
---

**A GFM table is a header row, a delimiter row, then rows — and it stops at the first line that
is not a row.** A blank line stops it. So does any other block. The `|`-delimited lines that
follow are not rows at all, and there are two ways that goes wrong, both silent:

- **Standalone.** The line renders as an ordinary paragraph with the pipes **visible**:
  `| ARCHIVE-RETRIEVAL | structural | ... |`, printed as text.
- **Absorbed.** If the block it follows is a **blockquote paragraph**, GFM *lazy continuation*
  pulls the line **into the quote** — so the content lands inside a quotation it was never part
  of, attributed to whatever that quote was saying.

`mdbook build` exits `0` on both. GitHub renders both without complaint.

**Measured, not hypothesised** (`MARKDOWN-TABLE-CONTINUITY.1`, `2026-08-12`): across 292 tracked
`*.md`, **33** lines read as table rows while sitting in no table, carrying **36,458 bytes** that
reach no rendered table. Five of them were `DOCTRINE_ENFORCEMENT.md` §10 — **the published
registry of every doctrine this repository enforces**. Ten rows in the source; **five** rendered
as table rows; three of the remaining five absorbed into a blockquote about negative controls.
The row for `TABLE-RENDER-FIDELITY` — the doctrine whose entire subject is table content that
never reaches a rendered page — was one of the five that did not reach the page.

**Why every gate stayed green, and this is the part worth carrying elsewhere.** Every instrument
that touches these files reads the **source**: `ENUMERATION-PARITY` extracts the registry ids by
line shape and finds all ten (correctly — they *are* all there in the source);
`TABLE-RENDER-FIDELITY` counts cells per row and reports the file clean; a human reading the diff
sees a well-formed table, because in the source it is one. **The rendered page is a different
artefact, and nothing in the repository reads it.** A check and a reader can agree completely and
both be looking at the wrong surface.

**This is NOT the same question as [[gfm-table-unescaped-pipe-drops-content]].** That one is a row
that **is** in a table and carries cells past the header's column count, which the spec then
discards. This one is a row that is **not in a table at all**. Same consequence — content that
never reaches a page — and no overlap in predicate, which is why the census is a separate
instrument and why whether it earns a gate is decided rather than assumed
(`MARKDOWN-TABLE-CONTINUITY.4`).

**Read the source before assuming which repair applies — the two candidates look identical and
are not.** In §10 the interrupting "blockquote" turned out to be **the second half of a row**: the
line above it carried four cells and **no closing pipe**, the quoted line **ended** in one, and an
author had split one cell across a blank line and prefixed the remainder with `> ` so a callout
would read as a callout. GFM has no such construct. The tell is the pipe arithmetic, and it takes
ten seconds: *a row that does not close and a "quote" that does are one row.* The repair there is a
**rejoin** (delete the blank line and the marker); the repair for a genuinely separate block is to
**move it out of the table region**. Getting this backwards relocates the bug and strands a closing
pipe in prose.

**Prove it on both surfaces, because each proof is blind where the other fires.** Prove the text
unchanged at word level against `HEAD` — the §10 repair measured **6,207 → 6,206** tokens, the one
difference being the deleted `>`. Note that `scripts/prove_words_unchanged.py` **will fire** on that
character, correctly, since it permits only whitespace: report it as fired-and-explained rather than
skipping it. Then prove the *render* changed, by counting `<tr>` / `<td>` before and after — 5 rows
in, 10 rows out. Reading the source is exactly the check that missed the defect in the first place.

**A near-miss to keep quiet about, or the instrument gets deleted.** A `|`-line inside a ``` fence
is an example, and one indented four spaces is an indented code block. The census masks both, and
that is negative-controlled on a constructed fixture rather than asserted — a gate that cries wolf
gets deleted and takes its real coverage with it. See [[coverage-check-vacuity]].
