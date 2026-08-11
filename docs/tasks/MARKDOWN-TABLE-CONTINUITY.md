# MARKDOWN-TABLE-CONTINUITY: 33 rows that look like a table in the source reach no table on the page — five of them are `DOCTRINE_ENFORCEMENT.md` §10's own live registry

## Metadata

- Tree ID: `MARKDOWN-TABLE-CONTINUITY`
- Status: `done`
- Roadmap lane: `Workflow / live-doc rendering fidelity`
- Created: `2026-08-12`
- Last updated: `2026-08-12`
- Owner: repo-local workflow

## Goal

Every line that reads as a table row in a tracked `*.md` source is a table row on the
rendered page — or is deliberately not one and does not look like one.

## Non-Goals

- **Not** a rewrite of any table's content. The repair is structural: a row that has
  escaped its table is put back into it, and no cell text changes.
- **Not** a widening of `TABLE-RENDER-FIDELITY` by assumption. That doctrine owns a
  *different* question (see the Decisions below), and whether this class earns a
  mechanism at all is `.4`'s question, decided by the `feedback_full_factorization`
  test rather than by reflex.
- **Not** a general markdown linter. The subject is one measured, negative-controlled
  failure shape with a rendered-output oracle behind it.

## Acceptance Criteria

- The class is **measured** by a tracked, re-runnable instrument, not estimated.
- The instrument is negative-controlled: it fires on each orphan shape and stays
  silent on the near-misses that would make it cry wolf.
- Every repair is proved by re-running that instrument *and* by the rendered-output
  oracle, never by reading the source.
- Whether the class is gated is decided explicitly and recorded, either way.

## Task Tree

- ID: `MARKDOWN-TABLE-CONTINUITY`
  Status: `done`
  Goal: `A row that reads as a table row in the source is a table row on the page.`
  Children: `.1` (audit + instrument), `.2` (repair the doctrine registry), `.3` (repair the three task files), `.4` (decide whether the class earns a gate)

- ID: `MARKDOWN-TABLE-CONTINUITY.1`
  Status: `done`
  Goal: `Measure the class from a rendered-output oracle and leave behind a tracked instrument the repairs can be proved against.`
  Acceptance: `The finding must be REPRODUCED before it is described — the repository has a standing rule that a recorded inference is worse than no record. A rendered oracle decides it, never a reading of the source, because the whole defect is that the source reads correctly. The census must be negative-controlled on a constructed fixture (decision 0047 rung R1 — a fixture has no substitution to mis-apply), firing on every orphan shape and silent on the fenced and indented near-misses. Registered as a tree before any repair, per 0041: a defect is only handled if a task-tree owns it.`
  Verification: `DONE — 33 ORPHANED ROWS IN 4 FILES, CARRYING 36,458 BYTES THAT REACH NO TABLE, and the five that matter most are DOCTRINE_ENFORCEMENT.md §10's own live-registry table. WHAT THE DEFECT IS. A GFM table is a header row, a delimiter row, then rows, and it ENDS at the first line that is not a row. A blank line ends it; so does any other block. A subsequent bar-delimited line is then not a row at all: it renders as a literal paragraph with the bars visible. Worse, when the block it follows is a blockquote PARAGRAPH, GFM lazy continuation absorbs it INTO the quote, so the text lands inside a quotation it was never part of. mdbook build and GitHub both exit clean on either. FOUND WHILE EDITING §10 FOR CI-GATE-HEALTH.7, which must add a row to that very table. MEASURED BY A RENDERED ORACLE, not by reading the spec at the source: lines 299-315 of DOCTRINE_ENFORCEMENT.md were rendered through mdbook and classified from the HTML. Ten registry rows go in; FIVE come out as table rows (MEMORY-ARCH, KNOWLEDGE-MAP, TASK-TREE-OWNERSHIP, EVIDENCE-CITATIONS, ENUMERATION-PARITY) and five come out as literal bar-text — THREE of them (README-GROWTH, NO-BOOT-VOLUME-REFS, TABLE-RENDER-FIDELITY) swallowed into the preceding blockquote by lazy continuation, and two (BOOK-LINK-TARGETS, ARCHIVE-RETRIEVAL) as standalone paragraphs after their own blank lines. The instrument for that oracle is a two-file mdbook under .cache/scratch/ and the classification is a count of tr and td elements, so it is re-runnable and needs no judgement. THE IRONY IS LOAD-BEARING, NOT DECORATION: TABLE-RENDER-FIDELITY — the doctrine whose whole subject is table rows that do not reach a rendered page — is itself one of the five rows that do not reach a rendered page, and its own check reports the file clean. THE CLASS IS CENSUSED REPO-WIDE by scripts/markdown_table_continuity_census.py, tracked rather than left in scratch because .2 and .3 must prove their repairs against it: 292 tracked *.md, 496 tables, 3,811 rows genuinely inside one, and 33 rows outside one — DOCTRINE_ENFORCEMENT.md 5, docs/tasks/COVERAGE-STEERED-GENERATION.md 15, docs/tasks/PHASE-9-MULTI-ARTIFACT-UMBRELLA.md 8, docs/tasks/USER-GUIDE-CLI-TABLE-SHADOW.md 5. NEGATIVE-CONTROLLED ON A CONSTRUCTED FIXTURE (decision 0047 rung R1 — no substitution to mis-apply, so the .7 trap of a control that never ran cannot occur): a five-file throwaway git repo under .cache/scratch/ in which a clean table reports 0, a blank-line orphan reports 1, a post-blockquote orphan reports 1, a FENCED pseudo-table reports 0, and an INDENTED-code pseudo-table reports 0. Both fire, both near-misses stay silent — the cry-wolf half is what makes the count trustworthy, since a gate that cries wolf gets deleted and takes its real coverage with it. WHY A GREP COULD NOT HAVE FOUND THIS AND A HUMAN DID NOT: the source of §10 still contains ten well-formed bar-delimited lines, so ENUMERATION-PARITY's pair-1 extractor — which reads exactly that shape — sees all ten and is CORRECT to. Nothing in the repository compares source shape against rendered shape, which is the same structural blind spot CI-GATE-HEALTH.1 recorded for CI itself. HONEST LIMIT, stated rather than discovered later: the oracle is pulldown-cmark via mdbook, while DOCTRINE_ENFORCEMENT.md renders on GitHub under cmark-gfm. The behaviour relied on is the GFM spec clause that a table ends at the first non-row line, which both implement; this is strong evidence for GitHub's renderer and proof only for mdbook's. The census also declares two scope limits at its own head: a table row inside a blockquote is out of scope (measured zero in the tree today), and an indented-code pseudo-table is deliberately not a row. bash scripts/check_doctrines.sh green on all 10.`
  Commit: `63260b0`

- ID: `MARKDOWN-TABLE-CONTINUITY.2`
  Status: `done`
  Goal: `Put DOCTRINE_ENFORCEMENT.md §10's five escaped rows back into the table they belong to.`
  Acceptance: `THE HIGHEST-STAKES SITE GOES FIRST and the reason is not size: §10 IS the published registry of what this repository enforces, and half of it currently renders as literal bar-text — three rows of it inside a quotation about negative controls, which is actively misleading rather than merely ugly. THE REPAIR IS STRUCTURAL AND THE CELL TEXT IS PROVED UNCHANGED: the blockquote at line 307 moves out of the table region and the two orphaning blank lines go, so the ten rows become contiguous. Nothing inside a cell may change, and that is proved rather than asserted — scripts/prove_words_unchanged.py against HEAD, which permits only whitespace. NOTE the blockquote is NOT deleted: it carries the sabotage-landed rule that decision 0047 rests on, and it is re-placed, not dropped. THE ORACLE IS THE RENDER, NOT THE SOURCE: re-render lines 299 onward through mdbook and require 10 table rows and 0 literal bar-paragraphs, having measured 5 and 5 beforehand — the reproduction IS the control, so no mutation is needed. Re-run the census and require DOCTRINE_ENFORCEMENT.md to fall out of it entirely. RE-RUN ENUMERATION-PARITY afterwards: pair 1 extracts the registry ids from this table by line shape, so a reflow that changed a row's leading text would break the gate, and passing it is part of the proof.`
  Verification: `DONE — 5 rendered rows -> 10, and the whole diff is ONE deleted character plus three deleted blank lines. THE ACCEPTANCE PRESCRIBED THE WRONG REPAIR AND THE FILE ITSELF SAID SO, which is why this leaf reads the source before moving anything. .1 called line 307 a blockquote that had interrupted the table, and the obvious fix was to relocate it below. IT IS NOT A BLOCKQUOTE AT ALL: it is the SECOND HALF OF THE ENUMERATION-PARITY ROW. Line 305 carries four cells and NO closing bar; line 307 ENDS in one. Someone split that row's fourth cell across a blank line and prefixed the remainder with a quote marker to make the callout read as a callout — and GFM has no such construct, so the blank line ended the table, the marker made the remainder a quotation, and lazy continuation then pulled the next three rows INTO it. Relocating it would have preserved the rendering bug in a new place and orphaned a stray closing bar in the prose. THE REPAIR IS THEREFORE A REJOIN, not a move: lines 305 and 307 become one physical line, the quote marker goes, and the two later orphaning blank lines go with it. Ten contiguous rows, every one carrying exactly 5 unescaped bars against a 4-column header. THE CELL TEXT IS PROVED UNCHANGED AT WORD LEVEL, not asserted: normalizing both sides to a word sequence gives 6,207 -> 6,206 tokens with a SINGLE difference — the deleted quote marker — and after collapsing whitespace the two files are byte-identical once that one character is dropped. scripts/prove_words_unchanged.py FIRES, correctly and by design: it permits only whitespace and a quote marker is not whitespace, so it is reported here as a fired-and-explained proof rather than quietly not run. Its own message names the exact divergence. THE ORACLE IS THE RENDER: lines 299-310 through mdbook give 10 tr/td table rows, 0 literal bar-paragraphs, and NO blockquote element, against 5 / 5 / present measured on the same region beforehand. The reproduction IS the control, so no mutation is claimed. The one surviving bar character in the rendered HTML was chased rather than waved off: it is TABLE-RENDER-FIDELITY's own escaped bar inside a code span, which is correct and is the thing that doctrine exists to talk about. CENSUS 33 -> 28 orphaned rows, 36,458 -> 25,163 bytes, and DOCTRINE_ENFORCEMENT.md drops out of the report entirely; rows genuinely inside a table rise by exactly 5. bash scripts/check_doctrines.sh green on all 10 — ENUMERATION-PARITY pair 1 still reads 10 entries at exact parity, which matters because it extracts those ids by LINE SHAPE and a careless rejoin would have broken it.`
  Commit: `77cac50`

- ID: `MARKDOWN-TABLE-CONTINUITY.3`
  Status: `done`
  Goal: `Put the remaining 28 escaped rows back — 15 in COVERAGE-STEERED-GENERATION, 8 in PHASE-9-MULTI-ARTIFACT-UMBRELLA, 5 in USER-GUIDE-CLI-TABLE-SHADOW.`
  Acceptance: `SAME REPAIR, LOWER STAKES, AND THAT ORDERING IS DELIBERATE — these are task files, layer B, read by an agent resuming a unit of work rather than published as a standard. EXPECT A SECOND SHAPE HERE AND CLASSIFY IT BEFORE REPAIRING: several of these runs have no header row at all above them, so the row was never in a table rather than having left one, and a repair that adds a header invents a claim about what the columns mean. Where the header is recoverable from the neighbouring table, reunite; where it is not, the honest repair may be to leave the run as prose and stop it looking like a table. Decide per run and record which was which. THE PROOF IS THE CENSUS GOING TO ZERO plus prove_words_unchanged.py for every file where the repair is claimed to be whitespace-only, and an explicit word-level accounting for any file where it is not.`
  Verification: `DONE — CENSUS 28 -> 0, AND THE ACCEPTANCE'S PREDICTION WAS WRONG IN THE SAME DIRECTION .1's WAS. It expected runs with no header, needing a judgement call about whether to invent one. NONE OF THE 28 IS THAT. Every one is .2's shape again — a row split, or a table interrupted, by a block pasted into the middle of it — so all 28 reunite with a header that was already there and nothing had to be invented. THREE CASES, CLASSIFIED FROM THE PIPE ARITHMETIC BEFORE ANYTHING WAS TOUCHED. (1) USER-GUIDE-CLI-TABLE-SHADOW.md, 5 rows: four blank lines sitting between complete 4-cell rows of one Verification Log. Pure whitespace; the repair is deleting them. (2) PHASE-9-MULTI-ARTIFACT-UMBRELLA.md, 8 rows: two blank lines PLUS a block of three 3-cell rows stranded inside the 4-cell Verification Log. The cell count identifies them — 3 cells is the Commit Log shape — and the destination confirms it, because that file's Commit Log was missing exactly .2a, .2b and .2c and nothing else. They are MOVED there, not deleted. (3) COVERAGE-STEERED-GENERATION.md, 15 rows, and this one is .2's defect exactly: a six-row Commit Log block had been pasted INTO THE MIDDLE OF A FRONTIER ROW. The evidence is arithmetic, not taste — the frontier orders present were 1-6 and 8-14 with SEVEN missing, the block's first line carried a stray leading order cell 7 while the rest of it is 3-cell commit rows, and the line after the block is a 3-cell frontier row missing its order. Order 6 is .3a and order 8 is .3c, so order 7 is .3b, which is exactly the row left without one. Reuniting the order cell with its own row and moving the six commit rows to the Commit Log restores both tables; that file's Commit Log was likewise missing precisely .4c, .4b.2, .4b.1, .5, .4a and .3c. THE MOVED ROWS ARE APPENDED to their destination table rather than interleaved by date, because their internal order is already the one the neighbouring Verification Log uses and any resort would be a claim this leaf has no basis for. PROVED ON BOTH SURFACES, per file. Text: the word MULTISET is identical in all three (13,514 / 5,516 / 14,216 tokens in and out), so nothing was added or lost. For the whitespace-only file the word SEQUENCE is identical too and scripts/prove_words_unchanged.py returns OK at 87,057 -> 87,057 normalized chars. For the two moves the sequence necessarily differs, so the stronger claim is made at LINE granularity: the non-blank line multiset is identical for PHASE-9, and for COVERAGE it differs by exactly one line pair — the order cell 7 migrating from the commit row to the frontier row, printed in full in the log rather than summarized. Render: each file rendered through mdbook before and after, counting tr/td rows and literal bar-paragraphs — 26/4 -> 31/0, 3/2 -> 11/0, 29/1 -> 44/0. The row gains are +5, +8 and +15, which reproduce the census's per-file counts exactly; that agreement between two independent instruments is the real check, and it was not arranged. bash scripts/check_doctrines.sh green on all 10, TABLE-RENDER-FIDELITY now reporting 2,862 data rows where it reported 2,827 before this tree started.`
  Commit: `0842586`

- ID: `MARKDOWN-TABLE-CONTINUITY.4`
  Status: `done`
  Goal: `Decide, explicitly and either way, whether this class earns a mechanism — and if so, whether it is a widening of TABLE-RENDER-FIDELITY or a new doctrine.`
  Acceptance: `THE feedback_full_factorization TEST IS APPLIED, NOT WAVED THROUGH, exactly as TABLE-RENDER-FIDELITY applied it and registered separately while pair 5 of ENUMERATION-PARITY applied it and did not. THE ARGUMENT FOR WIDENING IS STRONG AND MUST BE MET HEAD ON: check_markdown_tables.sh already parses every tracked table in the tree, already knows where each one starts and ends, and already exists to stop table content from failing to reach a rendered page — which is this defect's exact description. A row outside a table is then one more finding from a parser that is already walking the file, and a second script would be a second mechanism for one job. THE ARGUMENT AGAINST IS THAT THE TWO PREDICATES ARE NOT THE SAME QUESTION: over-splitting is a property of a row INSIDE a table, and orphaning is a property of a row that is not in one, so a single check would carry two floors and two failure messages. WHICHEVER WAY IT GOES, THE §9 ACCEPTANCE TEST IS MANDATORY: delete the subject and re-run — a check that still passes with the thing it checks removed is checking nothing. The fixture from .1 is already the carrier for that. AND STATE THE LIMIT EITHER WAY: a source-level check models the GFM spec, it does not run the renderer, so it is only ever as right as its model of where a table ends.`
  Verification: `DONE — GATED, AS A SECOND ASSERTION INSIDE TABLE-RENDER-FIDELITY RATHER THAN AN ELEVENTH DOCTRINE, and the same test that put this doctrine on the registry is what keeps this off it. When check_markdown_tables.sh was written, §10's own note recorded that no registered doctrine owned markdown WELL-FORMEDNESS, so the subject was unowned and it registered alone. It owns that subject now. A row outside a table is a well-formedness defect found by a parser ALREADY walking every table in the tree to compute each header width — the marking array that answers "is this line in a table" is filled by that same walk, so the two assertions cannot disagree about where a table starts and stops, which a second script could not have guaranteed. That is ENUMERATION-PARITY pair 5's call (subject already owned, extend) rather than TABLE-RENDER-FIDELITY's own (subject unowned, register). THE CONSEQUENCE WAS PAID RATHER THAN NOTED: scripts/markdown_table_continuity_census.py — .1's locator, tracked three commits ago and catalogued in TOOLBOX one commit ago — IS DELETED HERE. It implemented the same predicate with its own table model, and decision 0033's preferred rung is to remove a copy (R1), not to keep two in sync forever. Nothing is lost: the check's failure output prints the same file, line and byte figures. Its citations are repaired per 0056 — pointer, additively, never the claim — and the KM card names a locator that RESOLVES (git show 0842586:scripts/markdown_table_continuity_census.py); .1's own Verification is left exactly as written, because it is a record of what was run at the time and 0031 forbids rewriting history. NEGATIVE-CONTROLLED BY A CONSTRUCTED FIXTURE, scripts/control_markdown_tables.sh, tracked because it is what a future author re-runs: 12 rows, all PASS. Four assert firing — an over-split row, an orphan after a blank line, an orphan after a blockquote (lazy continuation), an orphan in a file with no table at all. Seven assert SILENCE on the near-misses that would get the gate deleted: a clean table, an escaped pipe, a SHORT row, a fenced pseudo-table, an indented-code pseudo-table, a blockquoted row, and prose that merely mentions a pipe. The twelfth is the anti-vacuity control — an EMPTY tree must FAIL rather than read as clean. THE CONTROL CAUGHT A BROKEN GATE BEFORE IT SHIPPED, AND THEN CAUGHT ITSELF. Its first run reported 4 PASS / 7 FAIL, and the four PASSes were false: an unescaped backtick inside the check own failure message made bash exit 2 — a SYNTAX ERROR, not a verdict — on every case, and a bare "nonzero means it fired" test read a gate that had never run as a gate firing on all four defects. That is decision 0047's the-experiment-never-ran arriving through the VERDICT instead of through the mutation, which no mutation-hygiene tool can see. The control now discriminates: 1 is a breach, 0 is silent, anything else is THE CHECK IS BROKEN and prints the interpreter's own message. THAT DISCRIMINATION IS ITSELF CONTROLLED — re-breaking the check reproduces 1 PASS / 11 FAIL with "the CHECK IS BROKEN — exit 2, not a verdict" on every case, and the restore is verified byte-identical with cmp. THE HONEST LIMIT, as the acceptance required: this is a SOURCE-LEVEL model of the GFM spec, not a renderer. It is right about where a table ends only insofar as its model is, and it does not run mdbook or cmark-gfm; the rendered oracle stays the deciding instrument for any individual verdict, which is why .2 and .3 both used it. A row inside a blockquote stays out of scope and measured empty. bash scripts/check_doctrines.sh green on all 10, TABLE-RENDER-FIDELITY now reporting 2,864 data rows across 499 tables with the new clause "and no line outside a table reads as a row".`
  Commit: `this commit`

## Current Frontier

**Tree status: `done` (`2026-08-12`) — every leaf closed.** The class was measured (`.1`),
repaired at both the published registry (`.2`) and the three task files (`.3`), and gated
inside the doctrine that already owns the subject (`.4`). `check_markdown_tables.sh` reports
**0** lines outside a table that read as a row, and a constructed-fixture control proves it
can say otherwise. **No frontier.**

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `MARKDOWN-TABLE-CONTINUITY.4` | `done` | **Gated inside `TABLE-RENDER-FIDELITY`, not as an eleventh doctrine** — the subject is already owned and the parser already walks every table. `.1`'s census is **deleted** (`0033` R1), its citations repointed to a resolving locator. 12-row constructed-fixture control, which **caught a broken gate and then caught itself**: 4 false PASSes came from reading exit 2 (a syntax error) as "fired". |
| — | `MARKDOWN-TABLE-CONTINUITY.3` | `done` | **28 → 0, and the acceptance's prediction was wrong the same way `.1`'s was.** It expected header-less runs needing a judgement call; **none of the 28 is that**. All are `.2`'s shape — a row or a table split by a block pasted into the middle — so every one reunites with a header already present and nothing was invented. Rendered rows +5 / +8 / +15, reproducing the census per file. |
| — | `MARKDOWN-TABLE-CONTINUITY.2` | `done` | **5 rendered rows → 10, for one deleted character and three deleted blank lines.** The "blockquote" was never one: it is the second half of the `ENUMERATION-PARITY` row, split across a blank line and given a quote marker — line 305 has no closing bar and line 307 ends in one. So the repair is a **rejoin**, not the relocation `.1` prescribed. Word sequence 6,207 → 6,206, the single token being the marker. |
| — | `MARKDOWN-TABLE-CONTINUITY.1` | `done` | **33 rows, 36,458 bytes, measured from the rendered HTML rather than the source.** Five of them are `DOCTRINE_ENFORCEMENT.md` §10's registry — including `TABLE-RENDER-FIDELITY`'s own row. Instrument tracked and negative-controlled on a constructed fixture. |

## Decisions

- **`2026-08-12` — this is a different question from `TABLE-RENDER-FIDELITY`, and saying so
  is what keeps `.4` honest.** That doctrine asks whether a row **over-splits past its
  header**: a row that *is* in a table, carrying cells the renderer then drops. This tree
  asks the prior question — **is the row in a table at all?** The two share a consequence
  (content that never reaches a rendered page) and share nothing else, which is precisely
  why `.4` has to run the factorization test rather than assume either answer.

- **`2026-08-12` — the finding was reproduced through a renderer before it was written
  down.** The defect's whole nature is that the *source* reads correctly, so a source-level
  argument for it would be the same class of claim that `CI-GATE-HEALTH.1` had to withdraw
  on re-audit. The count of five is read off HTML element counts, not off the spec.

- **`2026-08-12` — registered as its own tree rather than as a leaf of `CI-GATE-HEALTH`,
  even though that is where it was found.** A CI tree's subject is the E4 backstop; a
  rendering defect in a live document is not that, and hanging it there would make the
  finding unfindable by anyone looking for it later. `0041` §(f) requires ownership, not
  proximity.

## Open Questions

- **Do the 28 rows in the three task files have recoverable headers?** Owned by `.3`, which
  must classify each run before repairing it. It does not block `.2`.
- **Is there a third shape — a table row that renders but in the wrong table?** Not
  measured. The census answers *"in a table or not"*, and a row that migrated into an
  adjacent table would report as clean. Recorded as an unmeasured boundary rather than
  claimed absent.

## Blockers

- None. `.2` and `.3` touch only tracked `*.md`; nothing here is code under the
  `docs/TASK_TREE.md` boundary.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-12` | `.4` | `bash scripts/control_markdown_tables.sh: 12 rows, 12 PASS, exit 0 — 4 firing (over-split row; orphan after a blank line; orphan after a blockquote via lazy continuation; orphan in a file with no table at all), 7 silent on the near-misses that would get a gate deleted (clean table, escaped pipe, SHORT row, fenced pseudo-table, indented-code pseudo-table, blockquoted row, prose mentioning a pipe), and 1 anti-vacuity control proving an EMPTY tree FAILS rather than reading as clean. CONTROL-OF-THE-CONTROL: re-breaking the check reproduces 1 PASS / 11 FAIL with "the CHECK IS BROKEN - exit 2, not a verdict" and the interpreter's own message; restore verified byte-identical with cmp. That row exists because the control's FIRST run reported 4 PASSes it had not earned — an unescaped backtick in the check's failure message made bash exit 2 on every case and a bare nonzero test read a gate that never ran as a gate firing on all four defects. bash scripts/check_markdown_tables.sh green, now reporting 2,864 data rows across 499 tables in 294 tracked *.md with the added clause "and no line outside a table reads as a row"; bash -n syntax-clean. bash scripts/check_doctrines.sh green on all 10; the KNOWLEDGE-MAP regen is in sync after the card's evidence/reverify were repointed off the deleted census.` | `.4 done — the class is gated where its subject already lives, and the copy is gone` (gate + docs; no `src/` ⇒ DUT byte-identical) |
| `2026-08-12` | `.3` | `Census 28 -> 0 orphaned rows, 25,163 -> 0 bytes; rows genuinely inside a table +30 across the tree. Per-file render oracle through mdbook, before and after, counting tr/td rows and literal bar-paragraphs: USER-GUIDE-CLI-TABLE-SHADOW 26/4 -> 31/0, PHASE-9-MULTI-ARTIFACT-UMBRELLA 3/2 -> 11/0, COVERAGE-STEERED-GENERATION 29/1 -> 44/0. The row gains +5, +8 and +15 reproduce the census per-file counts exactly — two independent instruments agreeing, which was not arranged. Text proofs per file: word MULTISET identical in all three (13,514 / 5,516 / 14,216 tokens), so nothing added or lost; word SEQUENCE identical for the whitespace-only file with scripts/prove_words_unchanged.py OK at 87,057 -> 87,057 normalized chars; non-blank LINE multiset identical for PHASE-9, and for COVERAGE differing by exactly one line pair — the order cell 7 moving from the commit row it had been pasted into to the frontier row it belongs to, printed in full. bash scripts/check_doctrines.sh green on all 10; TABLE-RENDER-FIDELITY reads 2,862 data rows against 2,827 before this tree started.` | `.3 done — the class is empty; 28 rows rejoined tables that were already there` (live-docs; no `src/` ⇒ DUT byte-identical) |
| `2026-08-12` | `.2` | `Rendered oracle over the repaired region through mdbook: 10 tr/td table rows, 0 literal bar-paragraphs, 0 blockquote elements — against 5 / 5 / present on the same region beforehand, so the reproduction is the control and no mutation is claimed. The single surviving bar character in the HTML was chased and is TABLE-RENDER-FIDELITY's own escaped bar inside a code span, which is correct. Word-level accounting against HEAD: 6,207 -> 6,206 tokens, difference exactly one deleted quote marker; whitespace-collapsed the two files are byte-identical once that character is dropped. scripts/prove_words_unchanged.py FIRES and is reported as fired-and-explained rather than not run, because a quote marker is not whitespace and that proof permits only whitespace. Census 33 -> 28 orphaned rows and 36,458 -> 25,163 bytes, DOCTRINE_ENFORCEMENT.md gone from the report, rows genuinely inside a table +5. bash scripts/check_doctrines.sh green on all 10, ENUMERATION-PARITY pair 1 still reading 10 entries at exact parity from line shape.` | `.2 done — the published registry renders as the table it has always been in the source` (live-doc; no `src/` ⇒ DUT byte-identical) |
| `2026-08-12` | `.1` | `Rendered oracle over DOCTRINE_ENFORCEMENT.md lines 299-315 through mdbook: 10 registry rows in the source, 5 tr/td table rows out, 5 literal bar-paragraphs — 3 of those absorbed into the preceding blockquote by GFM lazy continuation. Repo-wide census via the new tracked scripts/markdown_table_continuity_census.py: 292 tracked *.md, 496 tables, 3,811 rows inside one, 33 outside one across 4 files, carrying 36,458 bytes. NEGATIVE-CONTROLLED on a constructed 5-file fixture (0047 rung R1): blank-line orphan fires, post-blockquote orphan fires, clean table silent, fenced pseudo-table silent, indented-code pseudo-table silent. Honest limit recorded: the oracle is pulldown-cmark and the file renders under cmark-gfm, so the spec clause both implement is what carries the claim to GitHub. bash scripts/check_doctrines.sh green on all 10.` | `.1 done — the class is measured, not estimated; the instrument outlives the leaf` (docs + instrument; no `src/` ⇒ DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.4` | `this commit` — `MARKDOWN-TABLE-CONTINUITY.4 — gate the class where its subject already lives` | Widens `scripts/check_markdown_tables.sh` with a second assertion, adds `scripts/control_markdown_tables.sh`, deletes `scripts/markdown_table_continuity_census.py`. `scripts/` is not code under the `docs/TASK_TREE.md` boundary. No `src/` ⇒ DUT byte-identical. |
| `.3` | `0842586` — `MARKDOWN-TABLE-CONTINUITY.3 — 28 rows rejoin tables that were already there` | Live-docs only. Seven blank lines deleted, nine rows moved to the Commit Log tables that were missing exactly them, one order cell reunited with its row. No `src/` ⇒ DUT byte-identical. |
| `.2` | `77cac50` — `MARKDOWN-TABLE-CONTINUITY.2 — the blockquote was the other half of the row` | Live-doc only. One deleted character and three deleted blank lines. No `src/` ⇒ DUT byte-identical. |
| `.1` | `63260b0` — `MARKDOWN-TABLE-CONTINUITY.1 — half the registry is not a table` | Registers the tree and its instrument. Docs plus a `scripts/` census, neither of which is code under the `docs/TASK_TREE.md` boundary, so `TASK-TREE-OWNERSHIP` exempts it. No `src/` ⇒ DUT byte-identical. |

## Changelog

- `2026-08-12` (`.4`): the class is gated and **the tree closes**. Two things happened that are
  worth more than the gate.
  **First, the factorization test was run twice on the same doctrine and gave opposite answers, ten
  months apart, and both were right.** `TABLE-RENDER-FIDELITY` registered as its own doctrine
  because nothing owned markdown well-formedness. It owns that subject *now*, so the second
  assertion goes **inside** it. The lesson is that `feedback_full_factorization` is a question about
  the *current* registry, not a property of a subject — an answer recorded once goes stale the
  moment something else lands, exactly as `USER-GUIDE-CLI-TABLE-SHADOW.7` found for a *"we can't
  because X"* whose X had been removed one commit earlier.
  **Second, the control caught a broken gate, and then caught itself.** Its first run reported
  4 PASS / 7 FAIL — and the four PASSes were false. An unescaped backtick inside the check's own
  failure message made bash exit **2**, a syntax error rather than a verdict, on every case; a bare
  *"nonzero means it fired"* test read a gate that had never executed as a gate firing on all four
  defects. **Decision `0047` guards the mutation half of a control; this failure arrived through the
  verdict half**, where no mutation-hygiene tool can see it, and it is *more* likely in a
  constructed-fixture control precisely because a fixture has no mutation to go wrong. The rule
  that generalises: **a control must discriminate the exit code, not its sign** — `1` is a breach,
  `0` is silent, anything else is *the instrument is broken*. And the discrimination is itself
  controlled here, by re-breaking the check and confirming the report changes.
  **The copy was deleted rather than kept.** `.1`'s census implemented the same predicate with its
  own table model; two models drift, and `0033`'s preferred rung is removal. It was tracked three
  commits ago and catalogued one commit ago, and deleting it that fast looks like thrash only if the
  reason is left out: `.1` needed a locator because there was no gate, and `.4` built the gate that
  subsumes it.

- `2026-08-12` (`.3`): the class is empty, and the finding is that **it was one defect all along**.
  `.1` expected a second shape here — runs with no header, where reuniting would mean *inventing* a
  claim about what the columns mean — and explicitly left room to decline the repair. There was no
  second shape. All 28 are `.2`'s: **a block pasted into the middle of a row or a table**, in three
  variants of increasing damage — four blank lines between complete rows; three commit rows stranded
  inside a Verification Log; and, in `COVERAGE-STEERED-GENERATION.md`, a six-row commit block pasted
  **between a frontier row's order cell and the rest of that row**.
  **The evidence for the last one is arithmetic and it is worth keeping**, because it is what turned
  a judgement call into a derivation: the frontier orders present were 1-6 and 8-14, the block's
  first line carried a stray leading `7`, and the line just past the block was a frontier row with
  no order at all. Order 6 is `.3a` and order 8 is `.3c`, so order 7 is `.3b` — which is exactly the
  row missing one. Each destination confirmed itself the same way: both Commit Logs were missing
  **precisely** the leaves in the stranded block and no others.
  **The transferable rule: when a repair looks like it needs judgement, look for the arithmetic
  first.** Cell counts, order sequences and set differences turned every one of these from "what did
  the author mean?" into "there is exactly one arrangement in which both tables are complete."

- `2026-08-12` (`.2`): the repair, and the lesson is that **`.1`'s own description of the defect
  was wrong in a way only re-reading the source could catch**. `.1` called line 307 a blockquote
  that had interrupted the table and prescribed relocating it. It is not a blockquote: it is the
  **second half of the `ENUMERATION-PARITY` row**, and the file says so in two places — line 305
  carries four cells and **no** closing bar, and line 307 **ends** in one. An author had split one
  cell across a blank line and prefixed the remainder with `> ` so the callout would read as a
  callout. GFM has no such construct, so the blank line ended the table, the marker turned the
  remainder into a quotation, and lazy continuation pulled the next three rows inside it. Following
  `.1`'s prescription would have moved the bug rather than fixed it, and left a stray closing bar
  in relocated prose. **The transferable rule: a leaf's acceptance is a hypothesis written before
  the work, and re-deriving it from the source is part of the work, not a detour.** The two
  disagreed here, and the source won.

- `2026-08-12` (`.1`): tree registered from a defect found in the way defects here usually
  are — while doing something else. `CI-GATE-HEALTH.7` has to add a row to
  `DOCTRINE_ENFORCEMENT.md` §10, which raised the question of *where* in that table a new
  row goes, which is how anyone came to render it. **The transferable rule is about which
  surface a claim is read from.** Every instrument in this repository that touches these
  files reads the **source**: `ENUMERATION-PARITY` extracts registry ids by line shape and
  is satisfied by all ten, `TABLE-RENDER-FIDELITY` counts cells per row and reports the
  file clean, and a human reading the diff sees a well-formed table because in the source
  it *is* one. The rendered page is a **different artefact**, and the only thing in the
  project that reads it is the owner. That asymmetry is the same one `CI-GATE-HEALTH`
  recorded for CI — a verdict nothing in the repository consumes — and it produced the same
  outcome: a defect that survives every green gate because no gate is looking at the surface
  it damages.

  **Registering this row costs a surface that is already over its ceiling, and that is recorded
  rather than glossed** — the same collision `CI-GATE-HEALTH.1` named one tree earlier.
  `docs/TASK_TREE.md` measures `OVER-CEILING` with **headroom −5,444 B** under a transition-debt
  record whose terms admit *"only records required to complete the containment transition"*, and a
  rendering tree is not that transition. The alternative was to leave a defect unowned, which
  `0041` §(f) forbids outright, so the row is written **as short as a row can be**, the conflict is
  named here, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10b` — still the next leaf on that
  frontier — removes 192,917 B from the surface, after which this row costs nothing it did not
  already owe.
