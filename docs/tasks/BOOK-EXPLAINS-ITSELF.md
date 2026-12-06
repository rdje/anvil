# BOOK-EXPLAINS-ITSELF: the owner's only window explains itself in identifiers only the repository can resolve

## Metadata

- Tree ID: `BOOK-EXPLAINS-ITSELF`
- Status: `done`
- Roadmap lane: `Quality / documentation and continuity`
- Created: `2026-09-01`
- Last updated: `2026-12-06`
- Owner: repo-local workflow (opened on an owner report: *"I do not understand your findings"*)

## Goal

The owner reviews the **book**, not the code. A finding published in the book must be
understandable by someone who has read **none** of the task trees and **none** of the decision
records — because that is the reader the book actually has.

Today it is not. Measured `2026-09-01` over the 30 tracked chapters of `book/src`:

| what | count |
| --- | ---: |
| chapters citing an identifier a book reader cannot resolve | **16 of 30** |
| task-tree leaf-id citations (`SOME-TREE.4a1b`) | **57** |
| decision-record number citations (`0127`) | **83** |
| **total unresolvable citations** | **140** |

`knobs.md` alone carries **40**. This is a **house style**, not one bad edit: the chapter this
tree was opened over (`by-construction.md`, 5 + 5) is mid-pack, and its offending sentences were
written by the same session that then failed to explain itself.

## The argument, which is decision `0046`'s one level further

[`0046`](../decisions/0046-book-never-links-outside-book-src.md) already ruled that the book
**names** repo-root files rather than linking to them, because an `.md` link outside `book/src`
renders dead — *"which is the surface the owner reviews"*. A **leaf id** or a **record number** is
the same defect with the link removed: it is a citation to a surface the rendered book has no path
to, and because it is not markdown, `BOOK-LINK-TARGETS` cannot see it.

`0046` fixed the **form** of an outward reference. It did not ask whether the reference **explains
anything to a book reader**. A filename at least names a real file; `IR-NODE-ORDER-CLAIM.2b` is an
index into a tracking system the book reader has no map for.

## Non-Goals

- **Not a ban on provenance.** Where a claim came from is worth keeping. The rule is about where it
  may sit, not whether it may exist.
- **Not a prose-quality gate.** `DOCTRINE_ENFORCEMENT.md` §9 measures three separate refusals of
  predicates over prose. Nothing here reads a sentence for clarity, and this tree must not pretend
  otherwise: removing the crutch is not the same as writing well.
- **Not a book rewrite.** The backlog drains under a ratchet; no slice rewrites chapters wholesale.
- **Not the short-form live docs.** `TOOLBOX.md`, the task files and the decision records are read
  *inside* the repository, where these identifiers resolve. The book is the surface with an outside
  reader, and it is the only subject here.

## Acceptance Criteria

- The rule is stated in a decision record, with the measured class and its honest limits.
- Explanatory prose in `book/src` stands without repo-internal identifiers; provenance is allowed
  in a marked region.
- A registered doctrine check pins the current count and lets it move **down only**, so the class
  cannot grow while the backlog drains.
- The chapter that produced the owner's report reads correctly to someone who has read nothing else.

## Task Tree

- ID: `BOOK-EXPLAINS-ITSELF`
  Status: `done`
  Goal: `A finding published in the book is understandable by a reader who has read none of the trees and none of the decision records.`
  Children: `BOOK-EXPLAINS-ITSELF.0`, `BOOK-EXPLAINS-ITSELF.1`, `BOOK-EXPLAINS-ITSELF.2`, `BOOK-EXPLAINS-ITSELF.3`

- ID: `BOOK-EXPLAINS-ITSELF.0`
  Status: `done`
  Goal: `Register this tree on an owner report, with the class measured rather than described.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria; docs/TASK_TREE.md carries its row; and the class is stated as a COUNT over a named universe, not as an impression. State plainly what the measurement does NOT establish.`
  Verification: `DONE 2026-09-01. OPENED ON AN OWNER REPORT -- "I do not understand your findings" -- which is not a failing gate, and could not be: nothing in this repository reads a book sentence. MEASURED over the 30 tracked chapters of book/src: 16 of 30 cite an identifier a book reader cannot resolve; 57 task-tree leaf ids and 83 decision-record numbers, 140 total. knobs.md carries 40, architecture.md 25, structured-emission.md 21. THE FINDING THAT MATTERS IS THAT IT IS SYSTEMIC: by-construction.md, the chapter whose new section produced the report, carries 5 and 5 and sits MID-PACK -- so the session that failed to explain itself was following the house style, not departing from it. WHAT THIS DOES NOT ESTABLISH, stated rather than left implied: a chapter with zero such citations is not thereby clear, and a chapter with many is not thereby unclear. The count measures a CRUTCH -- prose that leans on a reference the reader cannot follow -- and nothing here reads a sentence. That limit is DOCTRINE_ENFORCEMENT.md section 9's, measured there three times over three different prose predicates, and this tree inherits it rather than hoping to be the exception. NOT RULED HERE: the rule, the repair and the ratchet are .1, .2 and .3.`
  Commit: `this BOOK-EXPLAINS-ITSELF.0 commit`

- ID: `BOOK-EXPLAINS-ITSELF.1`
  Status: `done`
  Goal: `Rule: explanatory prose stands without repo-internal identifiers, provenance moves to a marked region — and repair the chapter that produced the report, as the worked example.`
  Acceptance: `THE RULING IS A DECISION RECORD, and it extends 0046 rather than restating it: 0046 fixed the FORM of an outward reference and this fixes whether the reference carries the explanation. THE REPAIR IS THE PROOF: rewrite by-construction.md's node-order section so a reader who has read no tree and no record understands what was found, what it means and what was decided -- conclusion first, in the book's own vocabulary, with provenance in a marked region at the end. DO NOT SUMMARIZE THE TREE; state the finding. A reader must not need to know what a leaf id is. STATE THE HONEST LIMIT IN THE RECORD: this removes a crutch and cannot make prose clear, and a sentence that is unreadable WITHOUT citing anything is invisible to every mechanism this tree installs.`
  Verification: `DONE 2026-11-06. THE RULING IS 0128, extending 0046. Explanatory prose stands alone, ids go to a fenced provenance region at the chapter's end, absolute host links leave altogether, source and script names stay. A CENSUS AT THIS TREE reads 139 citations (58 leaf ids, 81 record numbers) where .0 read 140 (57, 83); .0's ad hoc pattern was never recorded, so .2 must define the count and pin that. THE REPAIR: by-construction.md's findings run is rewritten conclusion-first under four headings, and its 10 citations and 2 GitHub links outside the region go to 0, measured by 0128's reverify. EVERY NUMBER KEPT WAS RE-DERIVED AT THIS TREE BEFORE IT WAS RESTATED, by running the producer rather than copying the sentence: dead_signal_attribution.py at both knob settings, static_fold_residue_census.py, ir_node_order_attribution.py at --quick over windows starting 0, 40 and 200 plus --only fold_mixed and --only compact_node_ids and --attribute-intern, constant_output_root_census.py at baseline and --guarantee-exposure and --attribute, verilator -Wall on mod_7_0000. ALL REPRODUCED EXCEPT ONE: signals declared at the raised knob is now 43,437 where the chapter said 43,436, and the chapter now says 43,437. The earlier reading predates POOL-INDEX-STALENESS.3, the likely reason, not attributed. NOT RE-RUN: the 80 of 5,129 figure and the two-pass attribution predate the second step, so they are dated in the prose; the 83 % and 3 of 6 refusal figures rest on 0127. THE ORACLE WAS A READER, because nothing mechanical can be. Two agents with no context, each limited to this one file, answered what was found, what it means and what was decided. Both got all four sections right. THEY ALSO FOUND DEFECTS THE GATES COULD NOT: the emitter-and-metrics contradiction, which came from 0127's own wording; denominators explained fifteen lines after they appear; a heading claiming closure while the default still emits the signals; default-output changes not separated from the knob; a true-versus-only-tested inconsistency; and two logical holes, leaf-only substitution and whether orphans=0 is option beta in disguise. All were repaired in the text. THE LAST ONE IS A FINDING AND NOT A WORDING FIX: orphans=0 is read after compact_node_ids, a reachability sweep, and seed 7's own log reads compacted=662. The chapter now says so using only that shipped log line. A throwaway probe sized it and is deliberately NOT published here because it has no tracked producer; a new tree owns that next. ALSO FOUND AND NOT FIXED HERE: src/ir/compact.rs's module docs still state the topological-order invariant 0127 ruled false, a defect for IR-NODE-ORDER-CLAIM to own. WHAT THIS DOES NOT ESTABLISH: that the chapter is now clear in any general sense. Two readers is two readers, and the second round still found real problems after the first round's repairs, so a third would likely find more. Checks: mdbook build, book_link_scan.py with 0 dead, scripts/reverify_run.py on 0128, check_doctrines.sh via the hook. No src/ change.`
  Commit: `BOOK-EXPLAINS-ITSELF.1 — the chapter stands alone, and two readers found what no gate could`

- ID: `BOOK-EXPLAINS-ITSELF.2`
  Status: `done`
  Goal: `Install the ratchet: a registered doctrine that pins the current count and lets it move down only.`
  Acceptance: `THE CHECK IS LEXICAL, NOT SEMANTIC, and that is what makes it registrable where three prose predicates were refused: it asks whether a SYMBOL APPEARS outside a marked region, exactly as BOOK-LINK-TARGETS asks whether a link resolves. A DEBT RATCHET, not a wall: 140 sites cannot be repaired in one slice, so pin the measured count, fail on any INCREASE, and let the pin move DOWN only -- the pattern README-GROWTH and LIVE-DOC-CONTAINMENT already use, for the same reason. WRITE THE CONTROL: the check must be made to go RED on purpose, on a chapter that adds one citation and on a pin that is raised, and it must stay SILENT on a chapter that only removes them. Register it in the driver, the section 10 table and docs/doctrines/, or ENUMERATION-PARITY fails the commit.`
  Verification: `2026-12-06. scripts/check_book_citations.py --report measured 158 occurrences across 15 of 30 chapters, including 70 whole task or leaf IDs and 88 decision references. The earlier rough count used a different, unrecorded expression. The new scan joins against the existing task ID domain and tracked decisions. It recognizes inline decision numbers, explicit decision labels and decision file paths. It skips fenced code and a final marked provenance region. The three highest counts are knobs 37, architecture 32 and structured emission 29. The check compares the actual staged text or committed tip to the authored exact limit and refuses an increase over the prior revision. Ten self-test controls passed, including an increase in book references, an increase in the limit, an agreed reduction, zero and broken provenance boundaries. Pinned mdBook build and test passed.`
  Commit: `BOOK-EXPLAINS-ITSELF.2 — pin the book citation count`

- ID: `BOOK-EXPLAINS-ITSELF.3`
  Status: `done`
  Goal: `Drain the backlog, worst chapter first, ratcheting the pin down as it goes.`
  Acceptance: `Work in measured order. Explain the behavior in the chapter before moving each repository reference to a final provenance block. Verify affected behavior from the current source, help or focused check. Rebuild and test the book and lower the citation limit in the same commit. The count reaches zero after all children finish.`
  Children: `BOOK-EXPLAINS-ITSELF.3a`, `BOOK-EXPLAINS-ITSELF.3b`, `BOOK-EXPLAINS-ITSELF.3c`, `BOOK-EXPLAINS-ITSELF.3d`, `BOOK-EXPLAINS-ITSELF.3e`, `BOOK-EXPLAINS-ITSELF.3f`, `BOOK-EXPLAINS-ITSELF.3g`, `BOOK-EXPLAINS-ITSELF.3h`, `BOOK-EXPLAINS-ITSELF.3i`, `BOOK-EXPLAINS-ITSELF.3j`, `BOOK-EXPLAINS-ITSELF.3k`, `BOOK-EXPLAINS-ITSELF.3l`, `BOOK-EXPLAINS-ITSELF.3m`, `BOOK-EXPLAINS-ITSELF.3n`, `BOOK-EXPLAINS-ITSELF.3o`, `BOOK-EXPLAINS-ITSELF.3p`, `BOOK-EXPLAINS-ITSELF.3q`

- ID: `BOOK-EXPLAINS-ITSELF.3a`
  Status: `done`
  Goal: `Explain the knobs overview, structural controls, dynamic selectors and SystemVerilog version target. Move the eight references before Structured emission to provenance.`
  Acceptance: `Correct the stale CLI help discovered during this review. Running anvil --help still says that newer constructs will land in a future slice while --soft-union-slice-prob already selects an available SystemVerilog 2023 construct. Name the live option and default in the help, and check the rendered text against the existing version-target behavior. Correct the matching book wording about language modes.`
  Verification: `2026-12-06. The opening knobs sections explain their behavior and give a runnable SystemVerilog 2023 example. Eight citations moved out of prose. The guide and anvil --help link the 2023 target to the existing probability option. The emitted seed-1 preset example contains eleven union soft declarations. Overriding it to 2017 yields zero. Two version byte-comparison checks and three live Verilator/Icarus tests passed. The pinned mdBook build and tests passed. The obsolete schema version labels are removed from the touched sections. The current CLI reports introspection schema 1.74 and the resolved version setting.`
  Commit: `BOOK-EXPLAINS-ITSELF.3a — explain the version controls`

- ID: `BOOK-EXPLAINS-ITSELF.3b`
  Status: `done`
  Goal: `Explain the opt-in structured emission and case qualifier knobs. Move the fourteen references before Hierarchy knobs to provenance.`
  Acceptance: `Explain the effect and eligible population for the touched controls. Keep the emitted-code examples and qualification checks. Confirm the direct-versus-if-chain distinction and measure the intended citation reduction.`
  Verification: `2026-12-06. The structured emission and qualifier sections give each probability's action and eligible gates, preserve the SystemVerilog examples and explain the separate direct and procedural qualifiers. Confirmed eleven probability flags in anvil --help and all eleven default values of 0.0 in --dump-config. All sixteen direct-qualifier unit tests passed, including the if-chain exclusion and four-state label checks. Pinned mdBook build and tests passed. Fourteen citations moved to provenance, taking the whole-book count from 150 to 136.`
  Commit: `BOOK-EXPLAINS-ITSELF.3b — explain the emission controls`

- ID: `BOOK-EXPLAINS-ITSELF.3c`
  Status: `done`
  Goal: `Explain hierarchy controls, profiles, CLI coverage, serialization and effects. Remove the remaining fifteen references from knobs prose.`
  Acceptance: `Give the reader paths to the current option spellings, config errors and observable effects. Preserve working examples and keep historical measurements bounded to their samples.`
  Verification: `2026-12-06. The remaining knobs sections explain enablement, preset precedence, configuration errors and the metrics or output to inspect. Moved all fifteen remaining references to provenance. The hierarchy, preset and serialization examples are preserved. Eight focused CLI and preset tests passed. Direct CLI controls rejected fsm_probb and an unknown steering key by name. The deep-hierarchy preset resolved max depth 3 and an explicit flag changed it to 2. Pinned mdBook build and tests passed and the two new cross-chapter targets exist in the rendered book. Knobs has zero remaining citations outside provenance and the whole-book count is 121.`
  Commit: `BOOK-EXPLAINS-ITSELF.3c — finish the knobs chapter`

- ID: `BOOK-EXPLAINS-ITSELF.3d`
  Status: `done`
  Goal: `Explain the architecture chapter's 32 cited subjects in the chapter and move their references to provenance.`
  Acceptance: `Preserve architectural and workflow contracts. Verify each claim against its current public interface, check or canonical record, and build the book after every group.`
  Children: `BOOK-EXPLAINS-ITSELF.3d.1`, `BOOK-EXPLAINS-ITSELF.3d.2`, `BOOK-EXPLAINS-ITSELF.3d.3`, `BOOK-EXPLAINS-ITSELF.3d.4`

- ID: `BOOK-EXPLAINS-ITSELF.3d.1`
  Status: `done`
  Goal: `Explain the architecture overview, hierarchy, signed values and contribution workflow. Move the first five references before Doctrine enforcement.`
  Acceptance: `Explain the hierarchy and signed-operator contracts in the text. Keep the publication exception tied to the verified December 2026 run and keep repository references in provenance.`
  Verification: `2026-12-06. Explained the two hierarchy construction paths, documented signed values in terms of operand width and sign extension, and identified the clean publication as an approved one-time December 2026 event. Rechecked the historical matrix totals against the Phase 4 task and the 320-tree comparison against the publication record. Ten signed-related unit tests and the pinned mdBook build and tests passed. Five citations moved to provenance. The whole-book count fell from 121 to 116.`
  Commit: `BOOK-EXPLAINS-ITSELF.3d.1 — explain the architecture opening`

- ID: `BOOK-EXPLAINS-ITSELF.3d.2`
  Status: `done`
  Goal: `Explain the repository checks from the first doctrine through table rendering. Move thirteen references before the book citation and link checks.`
  Acceptance: `Correct the book's stale statement that the table check is silent on short rows. The current gate rejects them outside a fixed historical exception set. Verify via the focused Markdown table controls and preserve the historical measurements as provenance.`
  Verification: `2026-12-06. Rewrote the first group of repository checks to describe their current scope. The previous table summary said short rows were silently padded. The actual gate rejects any short row outside its fixed historical set because a missing cell can move later content under the wrong heading. An alternate index over this repository passed with a complete row and failed with one additional short row. The pinned mdBook build and tests passed. Thirteen references moved to provenance, reducing the book total from 116 to 103.`
  Commit: `BOOK-EXPLAINS-ITSELF.3d.2 — explain the repository checks`

- ID: `BOOK-EXPLAINS-ITSELF.3d.3`
  Status: `done`
  Goal: `Explain the remaining doctrine checks and document limits. Move nine references before Claim verification.`
  Acceptance: `Explain the differences among link, archive retention, workflow syntax and list checks through their current contracts. Verify the archive and workflow checks and retain the historical evidence pointers.`
  Verification: `2026-12-06. The book explains the checks for local links, recovered archives, workflow syntax and marked lists. The two archive descriptors passed verified retrieval, five workflow files parsed as mappings, and the archive operations declaration check passed. The pinned mdBook build and tests passed. Nine citations moved to provenance, taking the whole-book count from 103 to 94.`
  Commit: `BOOK-EXPLAINS-ITSELF.3d.3 — explain archive and workflow checks`

- ID: `BOOK-EXPLAINS-ITSELF.3d.4`
  Status: `done`
  Goal: `Explain claim evidence and testing contracts. Move the remaining five references and verify the architecture chapter reaches zero.`
  Acceptance: `Explain how to verify measured claims and locate current tests. Keep dated evidence tied to the measured revision, and confirm the fallback fixture through its focused test.`
  Verification: `2026-12-06. The final sections distinguish dated results from counts for the current checkout and explain the evidence needed to support duration claims. The existing filtered source fixture passed. The interval probe passed all 24 of its self-test controls. The documented release command listed 144 pipeline tests, with no pipeline tests executed. Pinned mdBook build and tests passed. The architecture chapter has zero repository citations outside provenance and the whole-book count fell from 94 to 89.`
  Commit: `BOOK-EXPLAINS-ITSELF.3d.4 — finish the architecture chapter`

- ID: `BOOK-EXPLAINS-ITSELF.3e`
  Status: `done`
  Goal: `Explain structured emission's 29 cited subjects at the point where readers use them.`
  Acceptance: `Explain candidate rules, preserved values and measurable tool behavior. Preserve runnable examples and verify the corresponding public behavior for each group.`
  Children: `BOOK-EXPLAINS-ITSELF.3e.1`, `BOOK-EXPLAINS-ITSELF.3e.2`, `BOOK-EXPLAINS-ITSELF.3e.3`

- ID: `BOOK-EXPLAINS-ITSELF.3e.1`
  Status: `done`
  Goal: `Explain the single-gate functions, replication loops, single-gate tasks, wide-lane loops and cone functions. Move fifteen references before the sixth surface.`
  Acceptance: `Make the five existing recipes runnable as CLI commands with the same settings. Verify each command emits its intended construct and run the pinned book checks.`
  Verification: `2026-12-06. Replaced five manual config-edit recipes with commands using the same seeds and knob values. Executing the commands extracted from the book yielded 6 single-gate functions, 1 generate loop, 1 task, 1 wide-lane indexed assignment and 1 cone function respectively. Icarus -g2012 accepted all five outputs. Setting the corresponding probability to zero removed the named construct in every control. Pinned mdBook build and tests passed. Fifteen citations moved to provenance, reducing the whole-book count from 89 to 74.`
  Commit: `BOOK-EXPLAINS-ITSELF.3e.1 — make five emission recipes runnable`

- ID: `BOOK-EXPLAINS-ITSELF.3e.2`
  Status: `done`
  Goal: `Explain multi-output tasks, the if-chain forms and nested loops. Move seven references before Combining the surfaces.`
  Acceptance: `Make the remaining manual-config examples runnable and confirm four added recipes and the existing CasezMux recipe emit their named forms. Explain nested-loop eligibility and preserve the original measurement's scope.`
  Verification: `2026-12-06. Replaced four manual config-edit recipes with commands. Running those plus the existing CasezMux recipe emitted 1 multi-output task, 2 procedural muxes, 1 CaseMux chain, 4 CasezMux decoders and 1 nested loop respectively. Icarus -g2012 accepted all five results, and probability-zero controls emitted none of the named forms. Preserved the scope and counts of the August replication census. Pinned mdBook build and tests passed. Seven citations moved to provenance, reducing the whole-book count from 74 to 67.`
  Commit: `BOOK-EXPLAINS-ITSELF.3e.2 — make the later recipes runnable`

- ID: `BOOK-EXPLAINS-ITSELF.3e.3`
  Status: `done`
  Goal: `Explain combined emission, qualification and measured fire rates. Move seven references and confirm the chapter has no citations outside provenance.`
  Acceptance: `Correct the displayed pass order, which omits nested generate loops. Rerun the seed-seven fire-rate recipe and preserve the historical scope of the combined-versus-saturated measurements. Verify the current CLI readout and runnable book examples.`
  Verification: `2026-12-06. Verified the ten emission passes and qualifier order in both the module and design generators. Corrected the displayed sequence. The seed-7 preset emitted all nine non-version forms. Setting the nine probabilities to 1.0 retained only function, CaseMux chain and CasezMux chain forms. The preset's latest readout gives 3,371 fires in 13,510 emission attempts, including 3 nested-loop fires in 23 attempts. Multi-output task had 523 successful leader rolls and emitted 163 groups because the pass rolls before finding compatible partners. The pinned mdBook build and tests and all five book example harness tests passed. Structured emission has zero repository citations outside provenance and the whole-book count fell from 67 to 60.`
  Commit: `BOOK-EXPLAINS-ITSELF.3e.3 — finish the emission chapter`

- ID: `BOOK-EXPLAINS-ITSELF.3f`
  Status: `done`
  Goal: `Explain the supported subset and evidence behind the 11 cited synthesizability claims.`
  Acceptance: `Explain the supported modes and preserve historical results without implying current retests. Correct the statement that a tool disagreement alone proves a tool defect. Verify the documented adapter options and contrast the verdict columns through the current contracts.`
  Verification: `2026-12-06. Verified eight documented options against the current tool_matrix help and read the shared acceptance and equivalence contracts. Rephrased the recorded timing as a bounded observation and kept the newer-Yosys validation pending. Clarified that language support and configuration can explain verdict disagreement, and equivalence answers a different question from synthesis acceptance. No historical tool run was repeated for this prose-only slice. Pinned mdBook build and tests passed. The synthesizability chapter has zero repository citations outside provenance and the whole-book count fell from 60 to 49.`
  Commit: `BOOK-EXPLAINS-ITSELF.3f — explain tool acceptance evidence`

- ID: `BOOK-EXPLAINS-ITSELF.3g`
  Status: `done`
  Goal: `Explain the eight cited circuit IR claims and move their repository references to provenance.`
  Acceptance: `Explain aggregate and lane ownership using the shipped names. Correct the stale statement that multi-clock support is future work and check the current promotion and output naming behavior.`
  Verification: `2026-12-06. Explained packed arrays, lane ownership and artifact naming from their public behavior. Replaced the stale future-only CDC claim with the opt-in promotion and its one-bit synchronization scope. Twenty multi-clock unit tests passed. Frontend seed 321 wrote acc_321.sv and acc_321.json and the manifest top field is acc_321 even though child_321 is emitted first. The pinned mdBook build and tests and the CDC link target passed. Eight citations moved to provenance, reducing the whole-book count from 49 to 41.`
  Commit: `BOOK-EXPLAINS-ITSELF.3g — explain the circuit IR paths`

- ID: `BOOK-EXPLAINS-ITSELF.3h`
  Status: `done`
  Goal: `Explain hierarchy behavior and retain provenance for its seven repository references.`
  Acceptance: `Explain structural, combinational and sequential deduplication through their shipped knobs and boundaries. Preserve the matrix comparison and run the focused deduplication tests.`
  Verification: `2026-12-06. Explained the structural, combinational and sequential deduplication controls and preserved proof boundaries and recorded matrix comparisons. Verified the three CLI flags, their pass order in the design builder and 19 focused deduplication tests. Pinned mdBook build and tests passed. Seven hierarchy references moved to provenance, reducing the whole-book count from 41 to 34.`
  Commit: `BOOK-EXPLAINS-ITSELF.3h — explain hierarchy equivalence`

- ID: `BOOK-EXPLAINS-ITSELF.3i`
  Status: `done`
  Goal: `Explain sequential behavior and retain provenance for its seven repository references.`
  Acceptance: `Explain the default clock domain, what the opt-in adds and the supported synchronization scope. Preserve the Mealy metrics and verify the currently exposed options and targeted tests.`
  Verification: `2026-12-06. Explained the implicit single-domain default, the opt-in second domain and the one-bit synchronization scope. Verified the three CLI flags and resolved a probability of 1 with a three-stage chain. Thirteen clock-promotion tests and four Mealy tests passed. Checked the rendered knob link and pinned mdBook build and tests. Seven references moved to provenance, reducing the whole-book count from 34 to 27.`
  Commit: `BOOK-EXPLAINS-ITSELF.3i — explain sequential controls`

- ID: `BOOK-EXPLAINS-ITSELF.3j`
  Status: `done`
  Goal: `Explain the six cited agent and MCP behaviors through the current public surfaces.`
  Acceptance: `Use the book's API references for public contracts and verify the live stdio server's tool and adapter catalog through read-only requests.`
  Verification: `2026-12-06. Replaced internal references with the published MCP and introspection contracts. The live anvil-mcp stdio server negotiated 2024-11-05, returned the tool list and read the adapter catalog. All five tool schemas with an adapter enum matched the five catalog entries. Pinned mdBook build and tests passed. Six citations moved to provenance, reducing the whole-book count from 27 to 21.`
  Commit: `BOOK-EXPLAINS-ITSELF.3j — explain the agent interface`

- ID: `BOOK-EXPLAINS-ITSELF.3k`
  Status: `done`
  Goal: `Explain the four cited introspection and analysis contracts with their public names.`
  Acceptance: `Explain coverage payloads and the schema history in the chapter. Check the current version, coverage parity and analysis query inventory through the CLI and the local MCP server.`
  Verification: `2026-12-06. Explained the coverage payload and historical query and counter additions. Live seed-7 CLI and MCP both reported schema 1.74 and exactly equal coverage objects. The live analyze schema listed fourteen distinct query names. Pinned mdBook build and tests passed. Four citations moved to provenance, reducing the whole-book count from 21 to 17.`
  Commit: `BOOK-EXPLAINS-ITSELF.3k — explain introspection schemas`

- ID: `BOOK-EXPLAINS-ITSELF.3l`
  Status: `done`
  Goal: `Explain the four cited factorization claims and retain their provenance.`
  Acceptance: `Explain the two opt-in sequential proof boundaries using their shipped flags. Confirm the bounded equivalence tests without expanding into a general verification campaign.`
  Verification: `2026-12-06. Named the opt-in flop and whole-leaf proof controls, explaining what each compares. Verified both flags and ran six focused tests covering retained distinct flop branches, equivalent and non-equivalent delay lines, clock/reset semantics, resetless state and interface mismatch. Pinned mdBook build and tests passed. Four citations moved to provenance, reducing the whole-book count from 17 to 13.`
  Commit: `BOOK-EXPLAINS-ITSELF.3l — explain sequential proof controls`

- ID: `BOOK-EXPLAINS-ITSELF.3m`
  Status: `done`
  Goal: `Make the four cited recipes usable from the chapter and retain their provenance.`
  Acceptance: `Explain packaging using the existing Action inputs and correct the completed output-repair finding. Rerun the normal mux recipes and the existing forced-seed regression.`
  Verification: `2026-12-06. Explained the existing CI packaging inputs from action.yml and corrected the recipe that still called output repair pending. Seed 42 yielded 0 of 142, 7 of 200 and 1 of 159 degenerate muxes at 0.0, 0.5 and 1.0 respectively. The forced case retained 1,165 muxes with zero degenerates. The focused repair regression passed, including the later transition of o_3. Pinned mdBook build and tests passed. Four citations moved into provenance, lowering the whole-book count from 13 to 9.`
  Commit: `BOOK-EXPLAINS-ITSELF.3m — refresh the mux recipes`

- ID: `BOOK-EXPLAINS-ITSELF.3n`
  Status: `done`
  Goal: `Explain the structural rules that carry three unresolved citations and keep their provenance.`
  Acceptance: `Explain the recorded stale-pool defect and how the picker checks current nodes. Describe the bounded activity check now used for output repair and run its focused source-selection tests.`
  Verification: `2026-12-06. Explained the stale dependency record and the current node check with the historical sample counts. Documented bounded activity sampling and the direct-input fallback, with a rendered link to the current mux recipe. Three focused pool picker tests passed, including stale constants in both direct and width-adapter paths. Pinned mdBook build and tests passed. Three references moved to provenance, reducing the whole-book count from 9 to 6.`
  Commit: `BOOK-EXPLAINS-ITSELF.3n — explain output-root repair`

- ID: `BOOK-EXPLAINS-ITSELF.3o`
  Status: `done`
  Goal: `Explain the two cited API protocol claims in the protocol overview.`
  Acceptance: `Explain the source of introspection facts, correct the stale tool count and verify normal discovery and a standard JSON-RPC method failure through local stdio.`
  Verification: `2026-12-06. Explained what the introspection and analysis layers derive and directed readers to tools/list for the server in use. Direct stdio discovery reported 13 default tools and 3 preview tools. An unknown method returned -32601 on both. Pinned mdBook build and tests passed. Two references moved to provenance, reducing the whole-book count from 6 to 4.`
  Commit: `BOOK-EXPLAINS-ITSELF.3o — explain protocol discovery`

- ID: `BOOK-EXPLAINS-ITSELF.3p`
  Status: `done`
  Goal: `Explain the two cited resource and prompt claims through the public MCP contract.`
  Acceptance: `Explain how to discover presets and knob metadata. Confirm current defaults, entry sets and prompt and template discovery through local stdio.`
  Verification: `2026-12-06. Explained the preset override fields and the per-knob metadata alongside the default configuration resource. Read the resources from the live stdio server. All 120 knob defaults matched the 120 configuration fields by name and value. The server listed four presets, five artifact templates and five prompts. Pinned mdBook build and tests passed. Two references moved to provenance, reducing the whole-book count from 4 to 2.`
  Commit: `BOOK-EXPLAINS-ITSELF.3p — explain preset and knob catalogs`

- ID: `BOOK-EXPLAINS-ITSELF.3q`
  Status: `done`
  Goal: `Explain the two cited tool claims in the API reference and confirm the remaining count is zero.`
  Acceptance: `Verify preset precedence and a single accepted DUT through the local stdio server. Document how ANVIL handles its own validation errors before invoking downstream tools. Move the final two references to provenance, pin zero, and run the pinned book gate, rendered link scan and runnable examples.`
  Verification: `2026-12-06. Stdio dump_config applied deep-hierarchy over a complete base whose hierarchy and child bounds were 1..=1. Maximum depth changed from 1 to 3, explicit seed from 12 to 7, and an unknown preset returned a tool error. Stdio validate returned Icarus success for mod_7_0000. The typed validation-error unit test passed. Pinned mdBook built and tested, the rendered scan found no dead destinations among 3,222 local links, and all five runnable-book tests passed. The citation count is zero across 30 tracked chapters. MCP cache handling for invalid designs is recorded below for the next product repair.`
  Commit: `BOOK-EXPLAINS-ITSELF.3q — finish the standalone API reference`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `BOOK-EXPLAINS-ITSELF.3q` | `done` | API tool explanations, zero remaining citations, and complete book verification. |
| — | `BOOK-EXPLAINS-ITSELF.3p` | `done` | The resource chapter explains how to discover presets and knob metadata. |
| — | `BOOK-EXPLAINS-ITSELF.3o` | `done` | The protocol overview explains live discovery and the source of its reported facts. |
| — | `BOOK-EXPLAINS-ITSELF.3n` | `done` | The structural rules chapter explains the picker and bounded output activity check. |
| — | `BOOK-EXPLAINS-ITSELF.3m` | `done` | The recipe matches current mux output and the repaired output behavior. |
| — | `BOOK-EXPLAINS-ITSELF.3l` | `done` | The factorization chapter explains the optional sequential proofs directly. |
| — | `BOOK-EXPLAINS-ITSELF.3k` | `done` | The schemas and the coverage field explain their content directly. |
| — | `BOOK-EXPLAINS-ITSELF.3j` | `done` | The agent chapter explains the public interfaces and routes to their book references. |
| — | `BOOK-EXPLAINS-ITSELF.3i` | `done` | The chapter explains the clock controls and Mealy metrics directly. |
| — | `BOOK-EXPLAINS-ITSELF.3h` | `done` | The hierarchy chapter explains all three deduplication controls without external task references. |
| — | `BOOK-EXPLAINS-ITSELF.3g` | `done` | Circuit IR documents the shipped paths and keeps their references in provenance. |
| — | `BOOK-EXPLAINS-ITSELF.3f` | `done` | The chapter distinguishes acceptance from equivalence and keeps historical evidence in provenance. |
| — | `BOOK-EXPLAINS-ITSELF.3e.3` | `done` | The chapter explains combined emission and readouts with zero repository citations outside provenance. |
| — | `BOOK-EXPLAINS-ITSELF.3e.2` | `done` | The later recipes are directly runnable and verified. |
| — | `BOOK-EXPLAINS-ITSELF.3e.1` | `done` | The first five emission recipes are directly runnable and verified. |
| — | `BOOK-EXPLAINS-ITSELF.3d.4` | `done` | The architecture chapter now has zero repository citations outside provenance. |
| — | `BOOK-EXPLAINS-ITSELF.3d.3` | `done` | The remaining repository checks explain their own scope. |
| — | `BOOK-EXPLAINS-ITSELF.3d.2` | `done` | The table summary matches the short-row rule and the opening checks explain their own scope. |
| — | `BOOK-EXPLAINS-ITSELF.3d.1` | `done` | The hierarchy, signed values and contribution history explain their own terms. |
| — | `BOOK-EXPLAINS-ITSELF.3c` | `done` | The knobs chapter now has zero repository citations outside provenance. |
| — | `BOOK-EXPLAINS-ITSELF.3b` | `done` | The emission and direct qualifier controls explain their scope and effect. |
| — | `BOOK-EXPLAINS-ITSELF.3a` | `done` | The opening knobs sections and CLI help explain the 2023 option and show its effect. |
| — | `BOOK-EXPLAINS-ITSELF.2` | `done` | The fixed scan counts 158 citations and requires each decrease to lower the limit. |
| — | `BOOK-EXPLAINS-ITSELF.1` | `done` | **`0128` ruled and `by-construction.md` repaired**, 10 citations to 0 outside the region. Two context-free readers found a contradiction and two logical holes the gates could not see. |
| — | `BOOK-EXPLAINS-ITSELF.0` | `done` | **Registered `2026-09-01`.** **16 of 30** chapters, **140** unresolvable citations. Systemic, not one bad edit. |

## Decisions

- `2026-09-01` (`.0`): **The report is the oracle, because no mechanism can be.** Nothing in this
  repository reads a book sentence, and `DOCTRINE_ENFORCEMENT.md` §9 records three separate
  refusals of predicates over prose. So this class had no way to surface except an owner saying so
  — which is exactly what happened, and is the same blind spot that let three wrong claims land
  earlier the same day.
- `2026-09-01` (`.0`): **Measure before repairing, because the instinct was to apologise for one
  edit.** The chapter that produced the report is mid-pack. Had the tree opened on that chapter it
  would have fixed a symptom and left 135 sites.

- `2026-11-06` (`.1`): **The acceptance test for clarity is a reader, and two were used.** The leaf
  asks whether the chapter reads correctly to someone who has read nothing else, and only a reader
  can answer that. Each was an agent limited to this one file, and neither saw the conclusions.

## Open Questions

- **MCP can discard a generator validation finding.** On the error branch in
  `src/hunt/mod.rs`, the sweep records `generator_invalid_artifact` and proceeds.
  Before returning the report, MCP's `cache_hunt_failures` regenerates every
  finding, and `design_document` emits SystemVerilog to compute its size. That
  reaches the emitter precondition the original validation prevented. Even if
  introspection completes, the cache's builder can reject the design again and
  return its error in place of the report. Schedule `MCP-COMPLETENESS.10` after this
  book slice. Exercise the cache step with a constructed report that includes
  an ANVIL validation failure and an ordinary finding. The expected result is
  both findings in the report, with resources available for the ordinary one.
- **Is a bare identifier worse than no provenance at all?** The rule assumes a reader is better
  served by a self-contained sentence plus an unobtrusive citation than by a sentence that leans on
  the citation. That is a judgement, not a measurement, and it is stated here so it can be argued
  with.
- **Does the rule reach `USER_GUIDE.md`?** It is user-facing and read outside the repository too,
  but it is not the surface the owner reports on, and widening the universe before the first
  chapter is repaired would be scope invented rather than found.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3q` | Live local preset and validation calls, typed-error test, pinned mdBook, rendered links, runnable examples and citation check. | Depth 1 to 3, seed 12 to 7, unknown preset rejected, Icarus exit 0. No dead local links. Five book tests passed. Zero citations across 30 chapters. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3p` | Live read-only stdio resource and prompt discovery, pinned mdBook and citation scan. | 120 matching defaults, 4 presets, 5 templates and 5 prompts. Whole-book count 2. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3o` | Read-only stdio protocol controls, pinned mdBook and citation scan. | 13 default tools, 3 preview tools, correct method error on both. Whole-book count 4. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3n` | Current repair source, three pool picker tests, pinned mdBook, rendered recipe anchor and citation scan. | 3 focused tests passed. Whole-book count 6. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3m` | Action inputs, four live mux configurations, focused repair regression, pinned mdBook and citation scan. | Forced mux result 0 of 1,165 and repair passed. Whole-book count 9. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3l` | CLI help, focused flop and whole-module sequential tests, pinned mdBook and citation scan. | 6 focused tests passed. Whole-book count 13. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3k` | Live CLI introspection, MCP coverage and analyze inventory, pinned mdBook and citation scan. | 1.74 and coverage match, 14 distinct queries, whole-book count 17. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3j` | Live read-only stdio handshake, tools/list and adapter resource, pinned mdBook and citation scan. | 5 adapter enums match the 5 catalog entries. Whole-book count 21. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3i` | Clock and Mealy tests, CLI help and effective config, pinned mdBook and citation scan. | 17 tests passed, explicit stage count resolved and the whole-book count fell to 27. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3h` | CLI help, design builder pass order, `cargo test --release --lib ir::dedup`, pinned mdBook and citation scan. | 19 tests passed and the whole-book count fell to 34. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3g` | Multi-clock unit tests, frontend seed-321 output naming check, pinned mdBook and citation scan. | 20 tests passed, filenames agree with the manifest top, and the citation count fell to 41. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3f` | Current matrix help, acceptance and equivalence contracts, pinned mdBook and citation scan. | Eight documented options verified and all eleven references moved to provenance. Whole-book count 49. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3e.3` | Current seed-7 introspection and saturated control, source pass order, pinned mdBook, `cargo test --release --test book_examples` and citation scan. | 9 preset forms and 3 saturated forms. 523 multi-task leader rolls yielded 163 groups. All five example-harness tests passed. Whole-book count 60. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3e.2` | Extracted book commands, probability-zero controls, Icarus -g2012, pinned mdBook and citation scan. | All five names appeared, all five disabled controls omitted them, and Icarus accepted the examples. Whole-book count 67. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3e.1` | Extracted book commands, probability-zero controls, Icarus -g2012, pinned mdBook and citation scan. | All five commands emitted the named constructs, all five controls omitted them, and Icarus accepted the examples. Whole-book count 74. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3e` | `scripts/check_book_citations.py --report`, grouped at section boundaries. | The structured emission chapter has 15, 7 and 7 references in the three groups. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3d.4` | Focused source-selection test, interval census self-test, pipeline test listing, pinned mdBook and citation scan. | 1 unit test and 24 interval controls passed. The listing found 144 tests. Architecture prose has zero citations and whole-book count is 89. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3d.3` | Archive retrieval, workflow parsing, archive operations declaration, pinned mdBook and citation scan. | Two descriptor retrievals and five workflow files passed. The citation count fell to 94. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3d.2` | Repository Markdown check with complete and short rows selected through an isolated index, pinned mdBook and citation scan. | The complete row passed and the added short row failed. Citation count fell to 103. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3d.1` | Read the hierarchy and publication records, `cargo test --release --lib signed`, pinned mdBook, citation check. | Ten unit tests passed and the whole-book citation count fell to 116. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3d` | `scripts/check_book_citations.py --report`, grouped at section boundaries. | The architecture chapter has 5, 13, 9 and 5 sites in four independently checkable sections. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3c` | Focused CLI and preset tests, live config and steering typo controls, live precedence check, pinned mdBook and anchor checks. | Knobs prose has zero of its original 37 citations. The whole-book count is 121. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3b` | CLI help and default config, `cargo test --release --lib ir::case_qualifier`, pinned mdBook, citation check. | Eleven flags and defaults confirmed, 16 unit tests passed, and the citation count fell to 136. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3a` | Live CLI output and help, version repeatability and downstream tests, book build and test, `cargo test --release --test book_examples`, citation scan. | 11 overlay declarations at 2023 and 0 at 2017. Five focused version tests and five book example tests passed. Eight sites moved to provenance. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.3` | Replayed the citation report on 20722967 and the raised-limit control in an isolated index. | The enumerated slices cover all 158 occurrences. Raising the count and limit together fails against the committed baseline. |
| `2026-12-06` | `BOOK-EXPLAINS-ITSELF.2` | `scripts/check_book_citations.py --report` and `--self-test`, an isolated Git index, pinned mdBook build and test. | 158 occurrences across 15 chapters. Ten controls passed. The staged-only addition failed and a matching reduction in text and limit passed. |
| `2026-09-01` | `BOOK-EXPLAINS-ITSELF.0` | A census over `git ls-files book/src` — leaf-id and decision-number token counts per chapter; `scripts/check_doctrines.sh`. | **16 of 30** chapters carry an identifier a book reader cannot resolve: **57** leaf ids + **83** decision numbers = **140**. Worst: `knobs.md` 40, `architecture.md` 25, `structured-emission.md` 21. `by-construction.md` — the chapter that produced the owner's report — carries 10 and is **mid-pack**, which is what makes the class systemic rather than a single bad edit. Explicitly **not** established: that citation count measures clarity in either direction. |
| `2026-11-06` | `BOOK-EXPLAINS-ITSELF.1` | `mdbook build book`; `scripts/book_link_scan.py`; `scripts/reverify_run.py` on `0128`; the chapter's numbers re-derived with four instruments and `verilator`; two context-free readers; `scripts/check_doctrines.sh` via the hook. | 10 citations and 2 host links outside the region → **0**. Link scan 0 dead. Every re-run number reproduced except signals declared at the raised knob, **43,436 → 43,437**. Both readers got all four sections right and found the defects listed in the leaf. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `BOOK-EXPLAINS-ITSELF.3q` | `BOOK-EXPLAINS-ITSELF.3q — finish the standalone API reference` | Clarifies preset layers and validation outcomes. All references now live in provenance. |
| `BOOK-EXPLAINS-ITSELF.3p` | `BOOK-EXPLAINS-ITSELF.3p — explain preset and knob catalogs` | Uses public resource fields and retains the original decisions in provenance. |
| `BOOK-EXPLAINS-ITSELF.3o` | `BOOK-EXPLAINS-ITSELF.3o — explain protocol discovery` | Replaces a stale fixed tool count with live discovery. |
| `BOOK-EXPLAINS-ITSELF.3n` | `BOOK-EXPLAINS-ITSELF.3n — explain output-root repair` | Describes current structural and sampled checks and retains the stale-pool evidence. |
| `BOOK-EXPLAINS-ITSELF.3m` | `BOOK-EXPLAINS-ITSELF.3m — refresh the mux recipes` | Keeps current measured counts and the behavior of the repaired output visible. |
| `BOOK-EXPLAINS-ITSELF.3l` | `BOOK-EXPLAINS-ITSELF.3l — explain sequential proof controls` | Names the shipped controls and keeps the original decisions available in provenance. |
| `BOOK-EXPLAINS-ITSELF.3k` | `BOOK-EXPLAINS-ITSELF.3k — explain introspection schemas` | Uses current public fields and moves the history references to provenance. |
| `BOOK-EXPLAINS-ITSELF.3j` | `BOOK-EXPLAINS-ITSELF.3j — explain the agent interface` | Uses public schemas and keeps the background records in provenance. |
| `BOOK-EXPLAINS-ITSELF.3i` | `BOOK-EXPLAINS-ITSELF.3i — explain sequential controls` | Explains the domain default, supported synchronization and configuration flags. |
| `BOOK-EXPLAINS-ITSELF.3h` | `BOOK-EXPLAINS-ITSELF.3h — explain hierarchy equivalence` | Keeps deduplication boundaries, flags and measured examples together. |
| `BOOK-EXPLAINS-ITSELF.3g` | `BOOK-EXPLAINS-ITSELF.3g — explain the circuit IR paths` | Describes multi-clock promotion and artifact lane naming as shipped. |
| `BOOK-EXPLAINS-ITSELF.3f` | `BOOK-EXPLAINS-ITSELF.3f — explain tool acceptance evidence` | Explains tool modes, the meaning of disagreement and the scope of reported equivalence. |
| `BOOK-EXPLAINS-ITSELF.3e.3` | `BOOK-EXPLAINS-ITSELF.3e.3 — finish the emission chapter` | Separates selected candidates from emitted groups and records the current readout. |
| `BOOK-EXPLAINS-ITSELF.3e.2` | `BOOK-EXPLAINS-ITSELF.3e.2 — make the later recipes runnable` | Explains procedural forms and nested-loop eligibility and gives direct generation commands. |
| `BOOK-EXPLAINS-ITSELF.3e.1` | `BOOK-EXPLAINS-ITSELF.3e.1 — make five emission recipes runnable` | Explains procedural forms and gives commands that emit each one. |
| `BOOK-EXPLAINS-ITSELF.3e` | `BOOK-EXPLAINS-ITSELF.3e — scope structured emission prose` | Assigns all structured emission references before editing the chapter. |
| `BOOK-EXPLAINS-ITSELF.3d.4` | `BOOK-EXPLAINS-ITSELF.3d.4 — finish the architecture chapter` | Explains claim evidence and derives current test counts from executable commands. |
| `BOOK-EXPLAINS-ITSELF.3d.3` | `BOOK-EXPLAINS-ITSELF.3d.3 — explain archive and workflow checks` | Describes repository checks in the chapter and retains historical references in provenance. |
| `BOOK-EXPLAINS-ITSELF.3d.2` | `BOOK-EXPLAINS-ITSELF.3d.2 — explain the repository checks` | Corrects the stale short-row documentation and explains the first group of checks. |
| `BOOK-EXPLAINS-ITSELF.3d.1` | `BOOK-EXPLAINS-ITSELF.3d.1 — explain the architecture opening` | Moves architectural and contribution history outside the reader's explanation. |
| `BOOK-EXPLAINS-ITSELF.3d` | `BOOK-EXPLAINS-ITSELF.3d — scope the architecture checks` | Splits architecture edits by the chapter's subjects. |
| `BOOK-EXPLAINS-ITSELF.3c` | `BOOK-EXPLAINS-ITSELF.3c — finish the knobs chapter` | Explains hierarchy, presets, option spelling, errors and observed effects in the chapter. |
| `BOOK-EXPLAINS-ITSELF.3b` | `BOOK-EXPLAINS-ITSELF.3b — explain the emission controls` | The emission and qualifier documentation stands without reading the task records. |
| `BOOK-EXPLAINS-ITSELF.3a` | `BOOK-EXPLAINS-ITSELF.3a — explain the version controls` | Aligns the help, guide and book with the available options and moves the opening references to provenance. |
| `BOOK-EXPLAINS-ITSELF.3` | `BOOK-EXPLAINS-ITSELF.3 — scope repairs by chapter` | Assigns all affected book sections before editing them. |
| `BOOK-EXPLAINS-ITSELF.2` | `BOOK-EXPLAINS-ITSELF.2 — pin the book citation count` | Prevents the count from growing and locates the remaining citations. |
| `BOOK-EXPLAINS-ITSELF.0` | `BOOK-EXPLAINS-ITSELF.0 — the book explains itself in ids only the repo can resolve` | Registers the tree from an owner report. **No `src/` change.** |
| `BOOK-EXPLAINS-ITSELF.1` | `BOOK-EXPLAINS-ITSELF.1 — the chapter stands alone, and two readers found what no gate could` | Decision `0128`, the worked example. **No `src/` change.** |

## Changelog

- `2026-11-06`: `.1` landed; `.2` is next, and its acceptance now has to define the count `.0` did not record.
- `2026-09-01`: **Created, on an owner report rather than a gate.** *"I do not understand your
  findings."* The book is the owner's only window, and 16 of its 30 chapters explain themselves
  with identifiers that resolve only inside the repository.
