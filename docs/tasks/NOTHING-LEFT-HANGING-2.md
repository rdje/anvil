# NOTHING-LEFT-HANGING-2 — continue the unfinished-record review

## Metadata

- Tree ID: `NOTHING-LEFT-HANGING-2`
- Status: `active`
- Continues: `NOTHING-LEFT-HANGING`
- Roadmap lane: Quality / record integrity
- Created: `2026-12-07`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Continue the review of baseline `57360955` until each remaining candidate has
a resolution, an owner, or a recorded reason. Keep the 968 dispositions and
the work-unit IDs in [the predecessor](NOTHING-LEFT-HANGING.md) available by
lookup. Its frontier records the state at the seal.

## Non-Goals

- Renumbering prior task IDs or rewriting their dispositions.
- Expanding deferred governance work ahead of the census and product fixes.

## Acceptance Criteria

- Reconcile against the fixed baseline using every part that contains review
  tables. Preserve previously reviewed locators and their evidence.
- Track reproduced defects in their owning task and verify corrections.
- Keep the book, task index, and resume pointer aligned with the live frontier.

## Task Tree

- ID: `NOTHING-LEFT-HANGING-2`
  Status: `active`
  Goal: `Continue the unfinished-record strategy.`
  Children: `.0`, `.1`, `.3`, `.4`, `.5`

- ID: `NOTHING-LEFT-HANGING-2.0`
  Status: `done`
  Goal: `Register the continuation and carry the live frontier across.`
  Acceptance: `Continue NOTHING-LEFT-HANGING.2bk. Prove the next review cannot fit, preserve the predecessor records, and retain every live or deferred obligation.`
  Verification: `The predecessor has 237 bytes available under the 262,144-byte read reference. Decision 0044 has fourteen outstanding rows. Its source marker and minimum valid table alone need 375 bytes. The two parts carry reciprocal metadata and the live task index points here. The census over the predecessor retains 968 reviewed and 929 remaining at baseline 57360955, with decision 0044 line 54 next.`
  Commit: `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part`

- ID: `NOTHING-LEFT-HANGING-2.1`
  Status: `active`
  Goal: `Continue the dispositions under NOTHING-LEFT-HANGING.2.`
  Children: `.1a`, `.1b`, `.1c`, `.1d`, `.1e`, `.1f`, `.1g`, `.1h`, `.1i`, `.1j`, `.1k`, `.1l`, `.1m`, `.1n`, `.1o`, `.1p`, `.1q`, `.1r`, `.1s`, `.1t`, `.1u`, `.1v`, `.1w`, `.1x`, `.1y`, `.1z`, `.1aa`, `.1ab`, `.1ac`

- ID: `NOTHING-LEFT-HANGING-2.1a`
  Status: `done`
  Goal: `Review the recorded direct case-qualifier decisions.`
  Acceptance: `Review the fourteen remaining candidates in decision 0044 at baseline 57360955, starting at line 54. Trace the delivered behavior and subsequent rulings, verify the live entry point with focused checks, and reconcile dispositions across both parts.`
  Verification: `The baseline decision blob matches. All 16 qualifier tests pass. With both knobs forced on, the book's seed-7 single run emits four unique and three priority statements, matching the corresponding attempt and fire counts. The eight-design corpus emits 88 unique and 47 priority statements. Across the unique-only, priority-only and both-enabled runs, the 24 RTL files match the disabled baselines after prefix removal. The first both-enabled artifact passes Verilator. The book and fact card wrongly claim zero priority attempts. The original decision's command exits zero while its first fixed source span prints unrelated emitter code. .1b owns the corrections. Both review files reconcile to 982 reviewed and 915 remaining. Decision 0015 baseline line 26 is next after .1b.`
  Commit: `NOTHING-LEFT-HANGING-2.1a — review direct case qualifiers`

- ID: `NOTHING-LEFT-HANGING-2.1b`
  Status: `done`
  Goal: `Describe direct case-qualifier eligibility and precedence accurately.`
  Acceptance: `Correct the book and case-qualifier fact card using the live seed-7 example. Explain why priority remains eligible after an ineligible or unsuccessful unique attempt. Preserve the historical observations in decision 0044, link the four-state refinement, and replace the stale evidence command with focused current tests. Verify the changed cards and pinned book.`
  Verification: `Both card commands pass. The decision runs 16 qualifier tests. The fact card asserts that counts, attempts and fires are (4,4,4) and (3,3,3). The book command returns 4 and 3, and a priority-off control returns 4 and 0. Pinned mdBook, the rendered example, 407 links and the citation check pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1b — explain direct qualifier precedence`

- ID: `NOTHING-LEFT-HANGING-2.1d`
  Status: `done`
  Goal: `Review the fourth structured-emission surface decision.`
  Acceptance: `Review the thirteen outstanding candidates in decision 0015 at baseline 57360955, starting at line 26. Trace the wide-lane render rules and gate evidence, verify the live settings and book example, and reconcile both review parts.`
  Verification: `The baseline blob matches. All twelve generate-loop tests pass. Seed 74 matches both book excerpts and reports zero loops with the knob off and one with it on. Explicit zero and default agree. Both variants pass Verilator and the current Yosys modes. Icarus matches both renderings with the expected replication for all sixteen four-state values of the two-bit input. The original matrix and downstream sweep are recorded in .8b, with the original reports classified as unavailable. Both review files reconcile to 995 reviewed and 902 remaining, with SV-VERSION-TARGETING.md baseline line 32 next.`
  Commit: `NOTHING-LEFT-HANGING-2.1d — review wider generate loops`

- ID: `NOTHING-LEFT-HANGING-2.1e`
  Status: `done`
  Goal: `Review the SystemVerilog version-targeting closure records.`
  Acceptance: `Review the thirteen outstanding candidates in SV-VERSION-TARGETING.md at baseline 57360955, starting at line 32. Trace the initial feature gates and later version-specific surface owners. Verify the current CLI and book contract with focused checks and reconcile both review parts.`
  Verification: `The baseline blob matches. Seventeen version, soft-union and matrix tests pass. The book's seed-1 profile emits eleven overlays at 2023 and none at 2012 or 2017. Configuration export and introspection report the effective year. All three profiles pass Verilator in their matching language mode, and both older targets produce identical output. With up-opts off, all targets match the default. The installed Yosys and Icarus reject the overlay declaration as documented. The historical matrix reports are unavailable. Census: 1,008 reviewed and 889 remaining, decision 0025 baseline line 27 next.`
  Commit: `NOTHING-LEFT-HANGING-2.1e — review SV version targeting`

- ID: `NOTHING-LEFT-HANGING-2.1f`
  Status: `done`
  Goal: `Review the sixth structured-emission surface decision.`
  Acceptance: `Review the twelve outstanding candidates in decision 0025 at baseline 57360955, starting at line 27. Trace the multi-output task implementation and gate evidence. Verify current behavior through the normal entry point and reconcile both review parts.`
  Verification: `The baseline blob matches. All fifteen task-group tests pass, including the triple and the cap of eight. Seed 3 matches both book excerpts and reports one group enabled and zero disabled. Explicit zero and default agree. Both renderings pass Verilator and the current Yosys modes. Icarus checks both outputs against XOR and inversion over all 256 binary input combinations. The original matrix report is classified as unavailable. Census: 1,020 reviewed and 877 remaining, PHASE-7-ORACLE-MICRODESIGN.md baseline line 78 next.`
  Commit: `NOTHING-LEFT-HANGING-2.1f — review multi-output task delivery`

- ID: `NOTHING-LEFT-HANGING-2.1g`
  Status: `done`
  Goal: `Review the Phase 7 microdesign delivery records.`
  Acceptance: `Review the twelve outstanding candidates in PHASE-7-ORACLE-MICRODESIGN.md at baseline 57360955, starting at line 78. Trace the delivered generator, oracle manifest and parity path. Check a current lane example and reconcile the review across both parts.`
  Verification: `The baseline blob matches. All sixteen parity tests pass with current Yosys, and the invoked real-tool test agrees on all five seeds across its supported fact categories. Seed 7 emits the exact book RTL and agrees with the abbreviated manifest. In particular P4 is -1 and sig is eight bits. The original parity report is unavailable. The microdesign and frontend harness commands both fail on an input path containing a space and succeed with proper filename handling. .1h owns both repairs, and .1i retains broader fact coverage behind the product lanes. Census: 1,032 reviewed and 865 remaining, USER-GUIDE-CLI-TABLE-SHADOW.md baseline line 159 next after .1h.`
  Commit: `NOTHING-LEFT-HANGING-2.1g — review microdesign parity delivery`

- ID: `NOTHING-LEFT-HANGING-2.1h`
  Status: `done`
  Goal: `Run both Yosys parity harnesses from their fixture directories.`
  Acceptance: `The existing commands interpolate filenames into Yosys scripts and fail when their parent directory contains a space. Reproduce the failure in each lane. Invoke Yosys with fixture-relative filenames and check both real parity gates from directories with spaces. Update both book chapters to explain the parity workflow.`
  Verification: `Both original seed-7 commands fail when the fixture parent contains a space. Both repaired commands run from the fixture directory and pass for all five reference seeds in each lane. The two targets also pass all 30 ordinary tests. Pinned format, Clippy, all-target type checks, mdBook build and doctests, 407 book links, and book citations pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1h — repair parity fixture paths`

- ID: `NOTHING-LEFT-HANGING-2.1i`
  Status: `deferred`
  Goal: `Retain Phase 7's proposal for additional tool-reported facts.`
  Acceptance: `After the agreed product lanes, evaluate whether a supported exporter can compare localparams or package constants directly. Start with one reproducible fact category and extend the comparator scope only when the tool reports the requisite facts.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1j`
  Status: `done`
  Goal: `Review the CLI table shadow closure records.`
  Acceptance: `Review the twelve outstanding candidates in USER-GUIDE-CLI-TABLE-SHADOW.md at baseline 57360955, starting at line 159. Trace the table ownership and delivered checks, verify the live guide and book contract with focused checks, and reconcile both review parts.`
  Verification: `The baseline blob matches. Historical source and book reconstruct 93 of 107 root option names and 21 of 37 matrix option names in the fence, with the 22nd matrix name in surrounding prose. Current command help, canonical guide heads and source checks agree across 134 root knob entries, 58 matrix entries and 11 hunt entries. The current book's field-only definition excludes preset selectors and convenience entries that the guide includes. The corresponding fact card cites the former matrix registry location and presents the original hunt count without a date. .1k owns those documentation corrections. Census: 1,044 reviewed and 853 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1j — review CLI reference closure`

- ID: `NOTHING-LEFT-HANGING-2.1k`
  Status: `done`
  Goal: `Correct the book's CLI flag table description and the related fact card.`
  Acceptance: `Describe direct knob options and convenience options using current examples. State exactly what the parity gate derives, repair the moved registry locator, and keep historical option counts dated. Check the book against the live guide, command help and configuration resolution.`
  Verification: `Anvil's dumped config confirms that arithmetic-heavy changes five fields, --max-depth 4 changes only the depth after the preset, and --full-factorization selects node-id plus e-graph. The fact card checks the actual CLI help sections, passes reverify_run.py and distinguishes five positive and negative input controls. Pinned mdBook build and doctests, the rendered chapter, 407 book links, and book citations pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1k — explain CLI convenience flags`

- ID: `NOTHING-LEFT-HANGING-2.1l`
  Status: `done`
  Goal: `Review the bounded workload closeout records.`
  Acceptance: `Review the twelve outstanding candidates in WORKLOAD-MEMORY-SAFETY.md at baseline 57360955, starting at line 35. Trace current generation limits and record ownership of any remaining proposals. Verify the current CLI and book limits with bounded examples and reconcile both review parts.`
  Verification: `The baseline blob matches. Flat and hierarchical two-unit control runs return identical RTL with the optional RSS limit under budget. Controlled pressure readings of 10% and 97% against a 95% limit stop both at the second-unit checkpoint with exit 99. Each keeps a valid manifest with one completed record and matching RTL files, one flat and four hierarchical. Seed 123 produces 1,417, 33 and 5 final nodes at budgets 0, 48 and 1, demonstrating the soft bound. The DUT stdout path is unsampled and validation rejects 101%. The guide still describes an unterminated manifest after a controlled stop. .1m owns that correction, and .1n retains the original optional extensions. Census: 1,056 reviewed and 841 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1l — review bounded workload behavior`

- ID: `NOTHING-LEFT-HANGING-2.1m`
  Status: `done`
  Goal: `Document the completed manifest after a governor checkpoint stop.`
  Acceptance: `Replace the obsolete unterminated-manifest guidance with the current completed-prefix behavior. Explain the DUT directory-output boundary and distinguish a successful manifest close from a failure while writing the manifest. Verify the guide and book against both current DUT directory paths.`
  Verification: `Both a flat DUT batch and a hierarchical DUT batch stop with exit 99 and valid JSON when the first or second checkpoint crosses the configured threshold. Their arrays contain zero or one record respectively. An output directory at the manifest filename reports an I/O error and exits 1 in both modes. The guide and two book sections state the directory-output scope, preserved records and error boundaries. Pinned mdBook build and doctests, 408 book links, citations and rendered text pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1m — document checkpoint manifests`

- ID: `NOTHING-LEFT-HANGING-2.1o`
  Status: `done`
  Goal: `Correct the CLI flag to JSON key guidance.`
  Acceptance: `The paragraph below the guide table claims every flag mechanically becomes a JSON key. The live config dump has no profile, full_factorization or child_instances_per_depth field, and the guide itself later identifies steering and per-depth spelling exceptions. Explain the ordinary mapping and these exceptions, keep the book aligned, and verify equivalent effective configurations through both input routes.`
  Verification: `Compared all 134 guide flags with declared Config fields. The five spelling or convenience exceptions are the per-depth override, steering, the preset selector and the two factorization aliases. Seed 42 produces identical effective JSON and RTL with explicit flags and the equivalent JSON fields. A misspelled top-level key fails by name. A misspelled nested steering key silently returns 0 and omits the steering block, so .1p owns that defect separately. The book command and chapter render pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1o — explain JSON knob keys`

- ID: `NOTHING-LEFT-HANGING-2.1p`
  Status: `deferred`
  Goal: `Reject misspelled fields inside steering JSON.`
  Acceptance: `A Config containing steering.per_categroy with datapath weight 2 currently exits 0 and drops the requested steering. Fix the nested field validation when the Rust build window is available. Preserve valid per_knob and per_category configs, prove the rejection on the CLI and the shared Config API, and sync the book.`
  Verification: `Reproduced 2026-12-07 using --config and --dump-config. The valid per_category fixture reports the requested datapath weight. The typo fixture reports no steering and produces no diagnostic.`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1q`
  Status: `done`
  Goal: `Review the downstream acceptance comparison records.`
  Acceptance: `Review the eleven outstanding candidates in ACCEPTANCE-DIVERGENCE-HUNTING.md at baseline 57360955, starting at line 60. Trace the delivered comparison and diagnostics using the normal test entry points and supported RTL examples, and reconcile both review parts.`
  Verification: `The baseline blob matches. Twenty focused library, matrix and MCP tests, the portable integration test and both real-tool tests pass. Across three seeds, Verilator 5.054 and both Yosys 0.68+post plans record clean acceptance. The ordinary MCP tool call returns all three verdicts and no disagreement. The current book API and fact card claim every disagreement is a tool defect and retain an incomplete description of verdicts. The main book chapter already calls out language-mode and supported-subset differences. .1r owns this wording and evidence correction. The optional version-selection registry stays deferred under .1s. Census: 1,067 reviewed and 830 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1q — review tool acceptance comparison`

- ID: `NOTHING-LEFT-HANGING-2.1r`
  Status: `done`
  Goal: `Explain what a tool-acceptance disagreement establishes.`
  Acceptance: `Correct the book API, acceptance narrative and fact card so a report describes differing tool results and the reader checks the configured language mode and supported subset before assigning a cause. Replace the contradictory blanket attribution in the README first-run guidance with the facts needed for a report. Describe the three disagreement classes and incomplete operations. Reverify against current classified fixtures and ordinary completed tool runs.`
  Verification: `The current classifier fixtures cover all three disagreement classes, separately recorded crashes, timeouts and interruptions, and the absence of a disagreement when a compared run did not start. The fact card checks a completed three-seed CLI run with Verilator and both Yosys synthesis plans and exits nonzero on missing tools. The README growth check, pinned mdBook build and doctests, 408 book links, citations and rendered text pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1r — explain tool disagreement reports`

- ID: `NOTHING-LEFT-HANGING-2.1t`
  Status: `done`
  Goal: `Review the first agent introspection and MCP closure records.`
  Acceptance: `Review the eleven outstanding candidates in AGENT-INTROSPECTION-MCP.md at baseline 57360955, starting at line 89. Trace the delivered introspection entry points, schema and resource boundaries. Compare current help and read-only outputs with the book and reconcile both review parts.`
  Verification: `The baseline blob matches. Legacy stdio discovery reports 14 tools, five prompts and five artifact templates. Seed 42 CLI and MCP introspection match exactly at schema 1.75, and all 72,103 cached RTL bytes match CLI output. The current coverage projection and empty-tool validation and minimization agree with the historical closure. Five prompt tests pass. The live explain_artifact prompt points at a nonexistent top-level config field, assigned to .1u. CLI --introspect on frontend leaves its RTL and manifest unchanged; .1v owns the book's overbroad CLI description. Census: 1,078 reviewed and 819 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1t — review MCP introspection closure`

- ID: `NOTHING-LEFT-HANGING-2.1u`
  Status: `deferred`
  Goal: `Point the explain_artifact prompt at the real configuration field.`
  Acceptance: `The live MCP prompts/get explain_artifact result asks the caller to read a top-level config key. The introspect result places effective settings inside request.knobs. Correct the shared prompt and its two book examples when Rust build capacity is available. Verify the prompt and the resulting field through ordinary MCP requests.`
  Verification: `Reproduced 2026-12-07 using legacy stdio prompts/get and introspect on seed 42. The prompt mentions config and the returned envelope has request.knobs.`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1v`
  Status: `done`
  Goal: `Document the DUT scope of one-shot CLI introspection.`
  Acceptance: `State how to request the DUT introspection envelope on the CLI and how to get the corresponding non-DUT envelope via MCP. Correct the one-shot headings and examples in the book and guide. Check the current CLI output and the MCP projection in all three lanes.`
  Verification: `Seed 42's DUT envelope matches the MCP result. DUT --out and --count 2 combinations fail before generation. For both microdesign and frontend, the ordinary and --introspect CLI runs produce the same RTL and manifest. Each non-DUT MCP request returns the corresponding typed manifest and identical RTL from its resource. Pinned mdBook build and doctests, the rendered heading and link, 409 local book links, and citations pass.`
  Commit: `NOTHING-LEFT-HANGING-2.1v — clarify one-shot introspection scope`

- ID: `NOTHING-LEFT-HANGING-2.1w`
  Status: `done`
  Goal: `Review the recorded claim-shape shadow-run dispositions.`
  Acceptance: `Review the eleven outstanding candidates in CLAIM-SHAPE-SHADOW-RUN.md at baseline 57360955, starting at line 105. Trace recorded controls, rulings and ownership. Preserve the fresh-executor boundary on .2b2 and reconcile both review parts.`
  Verification: `The baseline blob matches. All 26 census controls pass. The current challenge derives 7, 4 and 9 pairs, with 19 distinct identities, 16 assertions, three refusals, zero unanswered and zero orphaned. Reviewed the recorded dispute and correction without conducting the independent .2b2 exercise, scoring a new round or changing any ruling. The live .1 frontier row repeats the old 6,014 result as a current-tip count even though .1b corrected it to 6,021 at 6e87bd8. .1x owns the frontier correction. Census: 1,089 reviewed and 808 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1w — review claim measurement records`

- ID: `NOTHING-LEFT-HANGING-2.1x`
  Status: `done`
  Goal: `Correct the live claim-census frontier summary.`
  Acceptance: `Reconcile the .1 frontier row with the .1b correction. Reproduce the different original and replay numbers, account for the difference and publish separate immutable bases in the live handbook, toolbox and task frontier. Correct the neighboring shorthand about the regex result. Preserve the historical verification and ledger entries and the independent review gates. Assign the remaining reference migration review separately.`
  Verification: `Historical file snapshots with isolated Git indexes independently reproduce 6,021 hits at original 2b14f74 and 6,018 at published 6e87bd8. The only Markdown differences are 408 removed generated paths. Comparing complete hit records identifies precisely three removals, from the knowledge index, the task index and a generated evidence digest. The source corpus remains 559. Both sentence scopes and both strict referent controls reproduce the documented totals. The original ledger and verification prose are byte-identical. Pinned mdBook, the rendered chapter and 409 links pass. .1z retains a follow-up for similarly scoped remapped claims.`
  Commit: `NOTHING-LEFT-HANGING-2.1x — fix historical census bases`

- ID: `NOTHING-LEFT-HANGING-2.1y`
  Status: `done`
  Goal: `Review the signoff automation closure records.`
  Acceptance: `Review the eleven outstanding candidates in SIGNOFF-AUTOMATION-EXPANSION.md at baseline 57360955, starting at line 81. Trace the delivered signoff commands and bounded evidence, verify normal entry points with focused checks, and reconcile both review parts.`
  Verification: `Before this review the signoff tree differed from the baseline only by the additive .4l record and its indexes. The CLI lists twelve scenarios. Five gate tests, twelve shift and cleanup tests, two clock promotion tests, all sixteen warning census controls and the live Yosys hint check pass. A default seed-zero run with downstream checks skipped generates 48 units and passes coverage while its interleaved aggregate scenario emits four packed structs and zero packed arrays. Cleanup shrinks scalar-only child inputs before the wrapper binds their real widths; a mixed-width wrapper input group then selects the struct projection. The global Boolean check merges the sequential and shuffled array results into one true fact. SIGNOFF-AUTOMATION-EXPANSION.5 owns the misleading guide and fact references. SIGNOFF-AUTOMATION-EXPANSION.6 owns restoring and checking the missing scenario fact. Census: 1,100 reviewed and 797 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1y — review signoff automation records`

- ID: `NOTHING-LEFT-HANGING-2.1z`
  Status: `deferred`
  Goal: `Review remapped measurement references for changed input populations.`
  Acceptance: `After the active delivery lanes, find migrated revision references used for measurements over tracked paths or Git history. Re-derive each material count against its actual original and replay inputs. Correct confirmed mismatches in live records, cite both bases where needed, and preserve the original evidence and published history.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1aa`
  Status: `done`
  Goal: `Review the single-output task decision and refresh its current usage guidance.`
  Acceptance: `Resolve the ten remaining decision 0014 locators at baseline 57360955. Check the normal CLI, examples, introspection and coverage gate. Exercise the inline and task forms on the full input domain of the book example, correct stale flag and tool-selection guidance, and assign any reproduced report defect. Reconcile both review parts.`
  Verification: `The decision blob matches the fixed baseline. The CLI produces the book's seed-1 shift in inline and task forms, with task metrics zero and one. Paired Icarus confirms all sixteen possible inputs against the explicit shift. Thirty-two focused Rust checks pass. The current gate produces twelve task modules in three scenarios, with twelve clean results in each of four downstream columns. The book, guide and fact card now describe CLI flag availability and optional tool selection. The multi-output-only and cone-only sweeps prove a false single-gate report flag in four and twelve modules respectively; STRUCTURED-EMISSION-EXPANSION-2.6 owns the fix. Census: 1,110 reviewed and 787 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1aa — review single-output task delivery`

- ID: `NOTHING-LEFT-HANGING-2.1ab`
  Status: `done`
  Goal: `Review the CaseMux priority-chain decision and verify its current tool guidance.`
  Acceptance: `Resolve the ten remaining decision 0028 locators at baseline 57360955. Check the CLI and paired example including X and Z selectors, the live metric and downstream results. Reconcile any tool-selection and historical figure wording with the book and fact card. Verify both review parts.`
  Verification: `The decision blob matches baseline 57360955. Fifteen focused tests pass. The guide's seed-one example emits the shown case and chain, with introspection counts zero and one. Paired Icarus agrees on 0, 1, X and Z, including zero on the two default outcomes. At base seed zero the current gate emits 66 chains across twelve modules, with every module contributing at least one chain and every one of the 48 completed downstream checks passing. The original 83 count is historical. The guide and fact card now state the selected tool columns and use the working current command. Census: 1,120 reviewed and 777 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1ab — review CaseMux priority chains`

- ID: `NOTHING-LEFT-HANGING-2.1ac`
  Status: `done`
  Goal: `Review the wildcard priority-chain decision and restore the current fact card.`
  Acceptance: `Resolve the ten remaining decision 0029 locators at baseline 57360955. Check the original masked projection and the superseding decoder against the observable CLI and the four-state regression. Repair the active evidence card and clarify the gate's tool selection. Link the original decision to its later supersession without changing the historical prose. Reconcile both review parts.`
  Verification: `The decision matched baseline 57360955 before the additive 0140 reference. Sixteen focused tests pass. The current CLI book example marks zero chains when disabled and four when enabled. The ordinary Icarus regression passes all 65,536 four-state vectors. The old fact example's masked-pattern check fails on the current decoder; the corrected card recognizes the decoder and ordinal chain and passes Icarus. The current matrix emits 73 chains among twelve modules and completes 48 clean downstream checks. Pinned mdBook, the rendered chapter and 409 links pass. Census: 1,130 reviewed and 767 remaining.`
  Commit: `NOTHING-LEFT-HANGING-2.1ac — review wildcard priority chains`

- ID: `NOTHING-LEFT-HANGING-2.1s`
  Status: `deferred`
  Goal: `Retain the optional tool-version selection proposal.`
  Acceptance: `Decision 0019 keeps version comparison as a library feature. Revisit an operator-managed tool-version registry for the CLI or MCP only when the agreed product work needs it. Keep the existing fixed tool choices as delivered.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1n`
  Status: `deferred`
  Goal: `Retain the original optional workload-control extensions.`
  Acceptance: `Keep intra-cone memory sampling, stdout and non-DUT sampling, an opt-in JSONL sidecar, and probabilistic adaptation near the node budget deferred. A concrete workload need or owner reprioritization can activate a separate focused leaf for the needed behavior. Preserve the existing checkpoint and manifest contracts.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.1c`
  Status: `deferred`
  Goal: `Preserve the historical direct qualifier proposals for unique0 and FSM decodes.`
  Acceptance: `Decision 0044 records no current value for unique0 on statements that already have a default arm. Revisit only when scoped work adds a distinct product use. Before extending the FSM emitter, recheck its state and input decode contracts under the current four-state rules and record the value of the proposed surface. Leave both behind the agreed product lanes.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.3`
  Status: `pending`
  Goal: `Continue NOTHING-LEFT-HANGING.3 after the product queue.`
  Acceptance: `Carry the original scope and controls cited in the predecessor.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.4`
  Status: `pending`
  Goal: `Continue the status agreement review in NOTHING-LEFT-HANGING.4.`
  Acceptance: `Carry the original status checks and recorded instances cited in the predecessor.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING-2.5`
  Status: `deferred`
  Goal: `Continue the Rustdoc correction in NOTHING-LEFT-HANGING.2bl.`
  Acceptance: `Carry the correction at the next IR source slice or after publication.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 3 | `NOTHING-LEFT-HANGING-2.3` | `pending` | Carry the preventive check after the current product queue. |
| 4 | `NOTHING-LEFT-HANGING-2.4` | `pending` | Reconcile recorded leaf statuses and actual completion. |
| — | `NOTHING-LEFT-HANGING-2.5` | `deferred` | Update the stale Rustdoc at the next IR source slice or after publication. |
| — | `NOTHING-LEFT-HANGING-2.1c` | `deferred` | Preserve the remaining direct qualifier proposals behind the product lanes. |
| — | `NOTHING-LEFT-HANGING-2.1i` | `deferred` | Consider a new tool-reported fact category after the product lanes. |
| — | `NOTHING-LEFT-HANGING-2.1n` | `deferred` | Retain optional workload control proposals until a workload needs them. |
| — | `NOTHING-LEFT-HANGING-2.1p` | `deferred` | Reject the reproduced steering typo when the shared Rust build window is available. |
| — | `NOTHING-LEFT-HANGING-2.1s` | `deferred` | Retain the optional tool-version registry proposal. |
| — | `NOTHING-LEFT-HANGING-2.1u` | `deferred` | Correct the live prompt and book examples when the Rust build window is available. |
| — | `NOTHING-LEFT-HANGING-2.1z` | `deferred` | Review other migrated measurement bases after the product lanes. |

## Decisions

- `2026-12-07`: Apply the read-path limit in decision `0102` to the projected
  next review. Preserve the predecessor's recorded frontier and adopt by ID
  under decision `0064`.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.0` | Measure the next table, compare the predecessor, and reconcile the census and frontier. | The recorded locators and dispositions are intact. The successor owns the next review. |
| `2026-12-07` | `.1a` | Trace the historical decisions, run sixteen qualifier tests, verify normal CLI counts and corpus equivalence, and replay the old decision command. | Both probabilities at 1 emit both qualifiers. The book and fact-card claims and the stale source command have a repair owner. |
| `2026-12-07` | `.1b` | Execute both card commands, replay the book example and priority-off control, and run the pinned book checks. | Both cards pass. The book renders the verified counts and precedence. |
| `2026-12-07` | `.1d` | Trace the historical signoff, replay seed 74 and the focused loop tests, and compare both outputs in downstream tools. | Both renderings pass. Icarus reports the expected value for all sixteen inputs. |
| `2026-12-07` | `.1e` | Review the target decision and gate history, run seventeen focused tests, and replay the seed-1 profile for all three years. | The overlay and the documented tool boundaries agree with the live CLI and the book. |
| `2026-12-07` | `.1f` | Trace the historical task design, run fifteen grouping tests, and compare the two seed-3 renderings. | Both match the book and pass the scoped downstream checks, including all 256 input combinations. |
| `2026-12-07` | `.1g` | Run the sixteen parity tests, compare the book's seed-7 output and manifest, and try the harness commands with spaces in the fixture path. | The original scoped behavior passes. Reproduction in both lanes assigns the path defect to `.1h`. |
| `2026-12-07` | `.1h` | Compare the old and new Yosys invocations and run both parity targets, pinned Rust hygiene and the book checks. | Both real-tool gates match every supported fact across five seeds each from fixture directories containing spaces. Thirty ordinary tests pass. |
| `2026-12-07` | `.1j` | Re-derive both historical book counts, compare live command help with canonical guide heads, and run enumeration parity. | The three current option sets agree. The reproduced documentation drift is assigned to `.1k`. |
| `2026-12-07` | `.1k` | Dump config with a preset, an explicit override and the factorization alias. Run the card and five help-section controls. Build and test the book. | All displayed config values and help scopes agree with the live CLI, and the chapter renders the corrected explanation. |
| `2026-12-07` | `.1l` | Trace workload history and exercise both DUT output branches with a bounded batch, a forced checkpoint stop and explicit node budgets. | Both manifests close with the records for completed RTL. `.1m` owns the stale guide claim and `.1n` retains the optional extensions. |
| `2026-12-07` | `.1m` | Exercise both manifest shapes at the first and second checkpoints. Try an unavailable manifest destination and build the book. | All four sampled stops return valid manifests and exit 99. Manifest creation failures report the I/O error. Both chapters render the verified behavior. |
| `2026-12-07` | `.1o` | Compare guide heads and Config fields, then generate seed 42 through CLI overrides and equivalent JSON. | Both settings and RTL match. A top-level misspelling is rejected. The reproduced nested steering omission moves to `.1p`. |
| `2026-12-07` | `.1q` | Trace the historical closure and run focused classifier, matrix, MCP and end-to-end checks on the cached build. | The ordinary tool calls and fixture classifications agree with current code. `.1r` owns corrections to how the documentation describes the result. |
| `2026-12-07` | `.1r` | Check classifier fixtures and a completed three-seed reference run, run the updated fact card, and verify the README and book. | Current report fields, comparison classes and first-run guidance agree with the intended interpretation. |
| `2026-12-07` | `.1t` | Compare the book and original records with CLI, MCP stdio, cached artifacts, prompts and controlled tool outputs. | Schema and byte equality hold. The reproduced prompt-field and CLI-scope documentation issues have separate owners. |
| `2026-12-07` | `.1v` | Check DUT CLI and MCP equality, reject the two unsupported DUT output combinations, and compare the non-DUT manifests and RTL across the two entry points. | All three lanes agree with the documented entry-point scope. The pinned book checks and rendered guidance pass. |
| `2026-12-07` | `.1w` | Trace the historical corrections, run the census controls and check the recorded-round registry join. | All 19 identities carry recorded answers. The independent authorship and scoring gates stay in place. `.1x` owns the stale summary. |
| `2026-12-07` | `.1x` | Re-derive counts on both revisions, compare the complete hit records, and verify the frontier and book. | Restored the original and replay bases. Exactly three hits differ, all from omitted generated Markdown. |
| `2026-12-07` | `.1y` | Compare the additive task changes, review the historical closure and run the focused signoff, cleanup, clock and real-tool checks. | The matrix can pass with zero array projections in one scenario. The signoff tree owns the guidance and gate repair. Registering them there keeps the measured partition factor at 32; the first staged draft in this census part raised it to 34 and was rejected. |
| `2026-12-07` | `.1aa` | Replay the single-task example and gate, check mismatched multi-output and cone report flags, and re-derive the partition input. | All sixteen input samples agree. The twelve-module gate passes all four enabled downstream checks. The new review node moves the measured factor to 33 and keeps the frozen ceiling. |
| `2026-12-07` | `.1ab` | Compare the four-state example, run the focused gate, replay the fact and book checks, and measure the guide's already committed reduction. | Both forms agree on four selector values and all 48 tool checks pass. The partition factor is 34. The guide's byte pin moves from 71,983 to the already landed 71,591; the current measurement is 70,567. The ceilings still hold. |
| `2026-12-07` | `.1ac` | Reproduce the stale fact check, verify the current decoder and four-state regression, and run the complete focused gate. | The current decoder is equivalent across 65,536 paired vectors. The 73-chain gate passes all four enabled tool columns. The fact card and linked decision describe the current behavior. |

### Direct case-qualifier decision review

Source `docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 54 | The original breadth strand was additive. | `832a482f` records the scope. `CAPABILITY-BREADTH-EXPANSION.6d` later resolves the separate version-specific proposal. |
| 89 | The two proposal histories retain their own decisions. | `0044` and `.6d` record the distinct direct-qualifier and version-targeting outcomes. |
| 269 | Projected forms use a separate qualifier path. | The current chain exclusion test passes. `0140` and `533acfbc` describe the plain selection decoder and the independently qualified data chain. |
| 285 | The default-off and separate knob contracts are delivered. | `18e75ad9` adds the two controls. The current zero-probability test passes and the disabled eight-design corpus emits neither prefix. |
| 293 | The qualifier annotates emitted statements. | `18e75ad9` uses a per-gate map. The current identity test and prefix-removal comparisons confirm this scope. |
| 312 | The historical evidence and later limit have named records. | The original gate is summarized in `docs/evidence/anvil-case-qualifier-gate-r1.md`. `0141` narrows the uniqueness proof for four-state selectors. `.1c` retains the separate distinct-use question for `unique0`. |
| 322 | The original scope choice was settled. | `0044` records the owner's August 1 confirmation of the additive strand. |
| 369 | Each successor branch has a disposition. | `.6d` supersedes the version-specific leaf, `.7k` delivers procedural if qualifiers, and `.1c` owns the remaining direct proposals. |
| 375 | The carrier question is resolved. | `c38024b1` and `18e75ad9` select `Module.case_qualifiers` and its enum. |
| 377 | The two classification interfaces are distinguishable. | The `qualifiers` steering category lives in `src/ir/knob_id.rs`; the `case_qualifier` catalogue group lives in `src/config.rs`. |
| 381 | Counts were implemented and still agree with emitted statements. | `c1cc6a1f` adds both fields. The current normal CLI reports four unique and three priority statements for the checked seed. |
| 383 | Precedence is implemented and the old unconditional wording needs repair. | `b88911a3` checks the uniqueness proof before the roll. Seed 7 produces three priority attempts even when both base probabilities are 1. `.1b` owns the book, fact card, and replay correction. |
| 386 | The co-occurrence proof has its own gate. | `955e387f` adds the dedicated 13-scenario gate with an explicit co-occurrence case. |
| 393 | The planned design, implementation and trajectory are traceable. | `.6d` supersedes `.1`, `18e75ad9` through `f0eb8fbb` deliver the direct qualifiers, and `.7k` delivers procedural if qualifiers. |

### Wider generate-loop decision review

Source `docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 26 | The fourth-surface choice reached delivery. | `ab730832` records the design details and `afb57186` delivers the part-select emitter. |
| 47 | The one-bit baseline and wider-lane extension are both covered. | The current focused tests verify the one-bit index body and the wider indexed part-select body. |
| 106 | The downstream claim is verified on the documented example. | Both seed-74 renderings pass Verilator and both Yosys modes. Icarus compares all sixteen four-state input values. |
| 123 | The original inline replication has a live path and a shipped alternative. | Both book excerpts match the current normal CLI. One has the inline replication and one has the wider `generate for` body. |
| 136 | The knob still defaults off. | The current CLI's explicit zero and default outputs match. The enabled run records one generated loop. |
| 178 | The separate interface proposal has a deferred owner. | `STRUCTURED-EMISSION-EXPANSION-2.2` records the tool boundary and the condition for reconsidering ports. |
| 183 | Nested generate has a separate shipped path. | `9bc3ed15` implements the nested surface and `f9e9b59b` adds its gate. |
| 188 | The original fourth-surface choice remains historical. | The frontend lane exercises structural generate forms. `CAPABILITY-BREADTH-EXPANSION.7e.1` separately delivers generate conditionals around DUT output assignments. |
| 212 | The original follow-up was closed. | The shipped part-select drive and the preserved one-bit drive have passing focused tests. |
| 222 | The return-shape choice is settled. | `render_generate_loop_block` reads the width from the returned lane. The helper still returns its lane and repetition count. |
| 225 | The renderer preserves the original one-bit spelling. | `marked_one_bit_lane_keeps_index_body_byte_identical` passes alongside the wider-lane proof. |
| 229 | The shipped gate retained its shared coverage metric. | `.8b` records the focused sweep and the original gate result. The inventory marks their reports unavailable. The current CLI still exposes the gate. |
| 260 | Follow-on rendering surfaces have their own records. | The nested loop is `STRUCTURED-EMISSION-EXPANSION-2.1b`, and the rejected interface proposal retains its `.2` owner. |

### SystemVerilog version-targeting review

Source `docs/tasks/SV-VERSION-TARGETING.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 32 | The default target and unmarked cross-version output agree. | Both focused leaf and design tests pass. The current seed-1 default also matches all three explicitly selected targets with the up-opt disabled. |
| 66 | The design contract and scope are recorded. | `eab3f4f0` opens the lane with decision `0009`; `c9895ad8` delivers the selector and emitter gate. |
| 80 | The implementation choices were settled. | `a18d51de` records the enum order, CLI values, downstream invocation, and task split. |
| 94 | The knob, exports and compatibility proof landed. | `c9895ad8` adds the original schema field. The current ASCII year strings agree in config and introspection at all three targets. |
| 144 | The internal overlay model has an implementation. | `eca5d8b7` selects the low-bits slice and `59e09c4a` implements the marker and versioned render. |
| 158 | The original up-opt's acceptance is retained. | `59e09c4a` records the focused proof and `b873b403` adds the matrix case. The live overlay and down-gate test passes. |
| 234 | Emission still checks the 2023 target. | The book profile yields eleven declarations at 2023 and none at either lower target. Lower-target output is byte-identical across those two versions. |
| 272 | The floor and serialization stay defined. | The two focused config tests pass and the ordinary CLI reproduces the selected bare-year value. |
| 299 | The matching Verilator invocation has a live path. | `e3c2f4be` records the tool check. Current Verilator accepts each generated sample in its requested `1800-20xx` mode. |
| 304 | The recorded tool boundary is reproducible. | Verilator accepts seed 1 in 2023 mode. The installed Yosys and Icarus reject the declaration at the first overlay. |
| 308 | The implementation and follow-on gate answer the original open question. | `59e09c4a` adds the internal overlay and `b873b403` adds the tool plan and coverage gate. |
| 323 | The recorded closure and current focused results remain distinct. | The historical verification is in `.3b.2a`. Both original matrix reports are classified as unavailable. |
| 375 | The design split and delivery are both traceable. | `eca5d8b7` grounds the internal overlay design and `59e09c4a` delivers it. The current marked-slice tests pass. |

### Multi-output task decision review

Source `docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 27 | The sixth-surface decision reached delivery. | `c31fbb01` records the choice, `cae38ceb` lands the emitter, and `ca2ffb79` records the user path. |
| 48 | The single-output predecessor and later generalization both ship. | Decision `0014` records the single-output task. `0025` and the implementation add an independent knob. |
| 92 | Shared input formals are deduplicated. | Both seed-3 examples match the CLI. The task uses one input formal for the operand shared by XOR and inversion. |
| 144 | The default-off and normal flag contract still holds. | Explicit zero and default produce the same 336-byte result. The enabled run produces one task group. |
| 162 | Grouping leaves IR identity and structure intact. | The current identity and node-count tests pass alongside the exact rendered-pair proof. |
| 170 | The downstream claim is verified on the documented example. | Both variants pass Verilator and both Yosys modes. Icarus agrees with the expected two outputs on all 256 inputs. |
| 187 | The runner-up became the shipped surface. | `46669ec3` resolves the implementation questions and `cae38ceb` supplies the grouped task. |
| 230 | Wider groups were delivered and bounded. | `68aeea24` extends grouping and `f6c9c1a0` records the user contract. Current tests verify a triple and the maximum of eight. |
| 259 | The independence check is implemented. | `in_fanin` examines transitive operands. The current pair and wider-group controls exclude a dependent candidate. |
| 263 | The chosen carrier remains in place. | `Module.multi_output_task_groups` maps each leader to its other members. The current grouping and emitter tests exercise it. |
| 267 | The call is emitted in a combinational block for the group. | The current seed-3 example shows a task call driving its two output variables through one `always_comb`. |
| 269 | The exposed knob, metric and dedicated gate landed. | `21bc84c5` adds the metric and `92ed8d81` adds the gate. The live CLI exposes the knob and the tool runner exposes the gate. |

### Phase 7 microdesign parity review

Source `docs/tasks/PHASE-7-ORACLE-MICRODESIGN.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 78 | The comparator and tool-gated harness landed. | `c91d35e7` adds the comparator proofs. The current suite passes. |
| 90 | The scoped Yosys path is executable. | `900061cc` delivers the scoped comparator and extractor. The installed Yosys agrees on all five seeds. |
| 96 | The original real-tool closure reached its acceptance. | `20a7b4ac` records the successful run. The report resides in the grandfathered unavailable set. |
| 108 | The signed-modulo correction resolves the earlier mismatch. | `590be2dd` aligns the width expression. The current CLI and book agree on seed 7 with `P4 = -1` and an eight-bit signal. |
| 110 | The scoped result still has a live check. | The current ignored test runs against Yosys and compares five seeds. Spaces in the fixture directory expose a separate invocation issue owned by `.1h`. |
| 117 | The phase closure is durable. | `20a7b4ac` closes the phase. The book explains the scope of the real-tool comparison. |
| 208 | Broader tool reporting has an explicit limit and owner. | The current Yosys scope omits localparams and package constants. `.1i` retains the additional-tool proposal as deferred work. |
| 224 | The typed JSON sidecar is delivered. | The current CLI sends the complete manifest to stderr and the RTL to stdout. The seed-7 excerpt matches both. |
| 229 | The parity harness remains separate from acceptance. | The real-tool tests compare the manifest's expected facts with the facts extracted from Yosys. |
| 252 | Historical and contemporary parity results are distinguishable. | `20a7b4ac` records the original run on Yosys 0.64. The current release harness passes against the installed Yosys. |
| 429 | The extractor and scope split was completed. | `900061cc` lands the extractor. The suite checks the exact scope and absent categories. |
| 615 | Both correction and closure commits are identifiable. | `590be2dd` corrects the width semantics and `20a7b4ac` records the closing verification. |

### CLI reference closure review

Source `docs/tasks/USER-GUIDE-CLI-TABLE-SHADOW.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 159 | The root flag copy was removed. | `ccfbc230` replaced it with a pointer to the guide. The prior chapter's root fences name 93 of the 107 options. The live book's field-only definition is too narrow and `.1k` owns its correction. |
| 166 | The matrix option copy was replaced by the reference. | `9b73e808` moved the missing entries to the guide before deleting the book snapshot. Pair 6 now matches all 58 declared options. |
| 203 | The original deferral ended. | `cd7f24bd` recorded the derived knob contract and reconciled the table. The current 134 root heads equal the projection plus `--profile`. |
| 215 | The partition retained its intended scope. | The 93 and 14 historical counts belong to the initial correction. Current root help has 134 documented knob flags and 14 mode options. |
| 387 | The table's inclusion rule was decided. | The guide includes direct knob options and convenience options. The field-only explanation in the book is assigned to `.1k`. |
| 389 | Both flags remain scoped to the hunt command in this reference. | The `hunt` option headings still contain `--divergence` and `--no-minimize`; the root option headings omit both. The matrix has its own `--divergence` option. |
| 392 | The two historical counts used different scopes. | The `f2d282e` and `5ce2dd3` chapter blobs match. The root option fences in `5ce2dd3` leave 14 of 107 options outside the snapshot. |
| 397 | The matrix copy was removed and the remaining list acquired a check. | `9b73e808` removed the book snapshot. `6e954941` added exact heading parity on the guide, now driven by `src/matrix_plan.rs`. |
| 403 | Both matrix numerators are reproducible. | The `ccfbc230` book fence names 21 options, and surrounding text adds the `--diff-sim` cross-reference. The historical matrix registry declares 35, with two built-ins. |
| 409 | The hunt table has a matching exact check. | `4f36cde9` reused the clap reader. The current guide heads and the eleven declared options agree. |
| 443 | The original re-measurement describes the historical revision. | `cd7f24bd` documents the revised counts. The current root help still mentions `--diff-sim` under Commands without declaring it as a root option. `.1k` updates the fact card's present references. |
| 464 | The original classification led to verified repairs. | `cd7f24bd`, `9a7772bd`, `ccfbc230`, `9b73e808`, `6e954941` and `4f36cde9` establish the canonical homes and three checks. |

### Bounded workload closeout review

Source `docs/tasks/WORKLOAD-MEMORY-SAFETY.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 35 | The construction boundary still applies. | Both cone paths steer to terminals after reaching the configured budget. At budget 1 the final arena contains 5 nodes, consistent with closing cones and handling terminals. The governor checks before starting the next output unit. |
| 101-103 | The closeout shipped. | `9e906f76` connected streamed output, budget and governor behavior in the book. Later manifest-close behavior is implemented by `7c374fdd`; `.1m` updates the stale guide paragraph. |
| 108 | The original five leaves reached completion. | `8f7fb345`, `1c5ac85f`, `08c6bc9e`, `b825022e` and `9e906f76` carry the original work. Current samples agree on exit 99 and the completed RTL prefix. |
| 121 | The finer-grained sampling proposal stays deferred. | `MemGuard::check` runs in the DUT output loops. `.1n` retains the deferred sampling scopes and other optional workload extensions. |
| 181 | The chosen budget policy shipped. | `08c6bc9e` steers to terminals when the node arena reaches the threshold. Additional terminal and adapter nodes make the count a soft limit. Probability feedback is retained in `.1n`. |
| 185 | Both configured threshold types and their precedence shipped. | `src/mem_guard.rs` checks process RSS before host used RAM, and each threshold defaults to `0`. The CLI rejects 101% and returns 99 in both directory modes when the host sample reaches 97% against a 95% limit. |
| 190 | The streamed array choice shipped. | The flat and hierarchy outputs retain `modules` and `designs` arrays respectively. `.1n` retains the optional sidecar proposal without changing that contract. |
| 206 | The historical documentation closeout is traceable. | `9e906f76` contains the book section. The current book still describes the soft budget and checkpoint limits, and `.1m` owns later manifest guidance. |
| 216 | The previously pending commit locator is recoverable. | `9e906f76` is the closeout commit; `00e13178` updates its resume pointer. |
| 224 | The original tree closed with explicit boundaries. | Closure is `9e906f76`. The original boundaries are retained in `.1n`, and the reproduced documentation defect has a focused repair in `.1m`. |

### Downstream acceptance comparison review

Source `docs/tasks/ACCEPTANCE-DIVERGENCE-HUNTING.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 60 | The design record and roadmap entry shipped. | `e7a3de82` records decision 0019. Roadmap lane 2 is done. |
| 104 | The shared comparison path shipped and still has focused checks. | `7142fd7f` integrates the comparison. The portable classification and ordinary clean CLI tests pass. |
| 110-112 | The matrix comparison is a projection of existing results. | `2fa2cc3f` delivered it. `src/matrix_runner.rs` now owns `unit_divergence`; the existing test verifies the off state and the enabled comparison from two recorded verdicts. |
| 126 | The version comparison shipped in the library. | `0836655f` added labelled version comparisons. The focused tests cover agreement, differing verdicts, a missing tool and observed versions. |
| 134 | The original comparison gate and user surfaces are traceable. | `5d3c4303` closes the tree. The three end-to-end tests pass, and the current MCP run reports the same three clean verdicts. `.1r` owns terminology corrections. |
| 172 | The original question has a delivered answer. | `0836655f` supplies the library version axis and decision 0019 keeps it there. The optional registry remains owned by `.1s`. |
| 195 | The comparison shipped on all three original surfaces. | `7142fd7f`, `2fa2cc3f` and `4d17fc23` connect the shared classification to the CLI, matrix and MCP surfaces. |
| 215 | The matrix coverage behavior is still explicit. | `unit_divergence` uses completed invocations and `saw_acceptance_divergence` remains an observational coverage fact. |
| 227 | The pending status was historical. | `59f248c9` registered the tree and `e7a3de82` completed the design leaf. |
| 325 | The historical pointer was superseded by completed integration. | `2fa2cc3f` lands the matrix column and `5d3c4303` closes the tree. |

### Agent introspection and MCP closure review

Source `docs/tasks/AGENT-INTROSPECTION-MCP.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 89 | The first server shipped and coverage projection arrived later. | `5db5ebc9` delivered the separate stdio binary. `edd716d5` added `coverage_gaps`; the live inline report projects a stored list without running a tool. |
| 169 | The first book closeout shipped. | `ac4cebf4` documents the entry points. The current seed-42 book envelope matches the CLI address and RTL byte count. |
| 185 | All five workflow prompts remain reachable. | `b6f02ea2` delivers the prompt registry. Live list and input validation agree with the five prompt tests. The wrong configuration field in `explain_artifact` is owned by `.1u`. |
| 212 | The original minimization leaf shipped. | `381ec01d` closes the third controlled-tool child. Current seed 42 and an empty tool set return `reproduced_initial=false`. |
| 240 | Controlled validation shipped and the sandbox location later moved. | `65db6c38` adds validation. The current tool call shares the CLI's artifact address and reports a path under the repository sandbox. |
| 257 | The shared invocation layer was delivered. | `64f0bbee` extracts the shared downstream layer. The current MCP and CLI entry points use the same configured validation surface. |
| 292 | The typed CLI envelope was delivered. | `aec51e2e` adds `--introspect`. Current seed 42 matches the MCP introspection and cached bytes. `.1v` documents which lanes use the one-shot option. |
| 329 | Both transport stages were decided and delivered. | `5db5ebc9` delivers stdio. `ce395de8` later adds HTTP. The current stdio handshake and read-only calls pass. |
| 330 | The separate binary is the maintained entry point. | Cargo declares `anvil-mcp`; the ordinary CLI and MCP binary both run through their published commands. |
| 332 | Validation followed the original read-only cut. | `5db5ebc9` delivers the initial slice, and `65db6c38` introduces `validate`. Both the original and expanded tools appear in current discovery. |
| 335 | Schema versioning was specified. | `defc196e` establishes the wire record. Current `SCHEMA_VERSION`, the book and both entry points report `1.75`. |

### Claim measurement record review

Source `docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 105 | The tracked producer and predeclared criterion shipped. | `6e87bd8c` introduces the census. Its current 26 control rows pass. `.1x` owns the correction to the original row's mutable-basis wording. |
| 134 | The process-separated assertion runner shipped. | `34b1fd69` introduces seeded execution. The later challenge confirms that the current registry accounts for each historical identity. |
| 141 | The obligation and independent judgment have separate owners. | `30edba02` splits the two work items. `.2b1` landed, and `.2b2` retains the fresh-author requirement. |
| 149 | The answer parity result still reproduces. | `ee914e59` introduces the check. Current output shows 20 pairs, 19 distinct identities and 19 recorded answers. |
| 163 | The original characterization was withdrawn. | `633564d9` records that the predicate found its requested substring and the label overstated the test. `.1x` owns the remaining shorthand in the frontier. |
| 169 | The independent demonstration is still pending. | `.2b2` requires a fresh context. This review traces its recorded ownership and leaves the exercise for that executor. |
| 373 | The deployment criterion was resolved before data collection. | `6e87bd8c` records the rules. Checking registry coverage does not score a round. |
| 377 | The ledger has an assigned location and ample room. | The Shadow-Run Ledger is a separate section in the owning 103,007-byte task record. Its relocation remains a capacity decision for that tree. |
| 389 | The label correction is traceable. | `633564d9` preserves the regex result and corrects the interpretation. |
| 408 | The original published count was corrected. | `899a99d5` gives 6,021 on the immutable `6e87bd8` basis. The historical 6,014 remains an original observation. |
| 420 | The current enumeration and answer split reproduce. | The live challenge re-derives R1 7, R2 4 and R3 9, with 16 assertions and three refusals across distinct identities. |

### Signoff automation closure review

Source `docs/tasks/SIGNOFF-AUTOMATION-EXPANSION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 81 | The design shipped as a separate gate. | `92a04c82` records the design and `5de8e917` implements it. The CLI lists twelve scenarios, with two flat and two hierarchy recipes per strategy. |
| 126 | The cleanup proof is live and the original warning count was corrected. | Both OR proof controls pass. `.4e` corrects the missed case and `.4j` records the full-plan rerun. |
| 133 | The zero-term case is covered and the corpus count has a stated scope. | The directed cleanup test passes. The later `.4j` note distinguishes the 402 complete runs from the 38 parse failures. |
| 138 | The deferred XOR decision was implemented. | `23533058` adds the tighter bound to cleanup. The focused case covers the residual XOR constant. |
| 139 | The directed low and high XOR cases retain their intended results. | The current test exercises both. The `.4f` verification retains the separate 200-default and 220-profile comparison bases. |
| 208 | The earlier hierarchy fault has its original owner. | `a99aab88` owns the fault and `45512fee` fixes promotion after binding. Both current promotion regressions pass. |
| 214 | The widened search was superseded by the existing repair. | `a060be49` records that `.4c1` no longer owns an open root-cause task. |
| 215 | The probability threshold was a historical sizing rule. | The `.4c` correction records corroboration over 440 seeds and points to the original `.4` fix. No new sweep was needed for this review. |
| 279 | Decision `0006` selected the first focused increment. | The CLI and current scenario registry implement that increment. The later acceptance surfaces have separate owners. |
| 282 | The four declared facts are checked for the combined report. | All four aggregate facts pass at the default base seed. The interleaved array case misses its fact, assigned to `SIGNOFF-AUTOMATION-EXPANSION.6`. |
| 285 | The memory and mux calibrations still produce their facts. | All three memory-and-FSM and all three mux scenarios realize their target in the four-unit window. The dated `.2b` record retains the downstream evidence. |

### Single-output task decision review

Source `docs/decisions/0014-structured-emission-third-surface-combinational-task.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 43 | The scoped single-gate task shipped. | `55761f9a` implements the operand task. The current book example agrees on all sixteen four-bit inputs. |
| 87 | The recorded acceptance holds for the focused corpus. | All twelve emitted task modules pass Verilator, both Yosys plans and Icarus. The current check has that stated scope. |
| 110 | The default-off knob shipped with CLI and JSON entry points. | `--task-emit-prob` is present. The same seed gives a metric of zero off and one on in the current example. |
| 154 | The interface proposal has an explicit deferred owner. | `STRUCTURED-EMISSION-EXPANSION-2.2` records the required downstream acceptance before picking it. |
| 158 | The nested generate form shipped as a separate projection. | The successor's `.1b` owns the nested generate surface, with a separate knob, metrics and gate. |
| 163 | Multi-output tasks shipped as a separate opt-in form. | Decision `0025` and the `.12b` descendants own that form. The resulting shared declaration false positive is assigned to `STRUCTURED-EMISSION-EXPANSION-2.6`. |
| 191 | The output-var and passthrough integration won. | `7b6a5007` pins the design. The current book example preserves `shr_0` as the original continuous-assignment wire. |
| 196 | Each task gets its own procedural call. | The marked-gate emission check and current seed-1 example contain the `always_comb` call and local output variable. |
| 198 | Selection annotates the constructed IR. | `annotate_task_emit_gates` marks eligible gates with the seeded knob roll. The focused tests preserve identity and leave excluded gates inline. |
| 201 | The knob, matrix gate and coverage fact shipped. | `1ea5a822` implements `--task-emit-gate`; all three current scenarios light their coverage fact. The guide shows the flags to run both Yosys plans and Icarus. |

### CaseMux priority-chain decision review

Source `docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 27 | The recorded follow-up was picked and delivered. | `c6a90377` records the design, `45645334` implements the surface and `ee34e4c6` adds the original example. |
| 118 | The in-place branch retains the same selector, arms and default. | The paired generated example agrees on 0, 1, X and Z in Icarus. The current CLI diff changes only the block body. |
| 138 | The wildcard path shipped separately. | `61b8c8e2` adds the first wildcard chain. `1908a0d8` replaces its masked comparisons with a native `casez` decoder to preserve four-state matching. |
| 164 | The flag and zero default shipped. | The seed-one metrics are zero at 0.0 and one at 1.0; the disabled example retains the parallel case. |
| 182 | The IR contract is unchanged by the projection. | The marked and unmarked library test preserves identity and node count. The current example preserves its interface and downstream operands. |
| 257 | The first cut was plain equality. | The deferred wildcard surface ships under decision `0029`. Its current decoder preserves native `casez` matching. |
| 291 | The annotation carrier shipped as proposed. | `Module.case_mux_if_gates` holds the marked node identities and `num_emitted_case_mux_if_chains` counts the marked chains. |
| 294 | The in-place emitter branch shipped. | `45645334` implements the branch. The current example retains the existing logic variable and its output drive. |
| 299 | The candidate rule shipped with the constant-selector exclusion. | The current tests distinguish dynamic, constant, wildcard and sibling-marked gates. |
| 302 | The knob, metric and focused gate shipped. | `58ffa1e4` adds the metric and `348b6e2c` ships the gate. The current 66-chain corpus passes all four requested tool columns. |

### Wildcard priority-chain decision review

Source `docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 28 | The wildcard follow-up shipped separately. | `f266d54f` pins the design details and `61b8c8e2` adds the original projection. |
| 121 | The historical selection shipped and was superseded. | `1908a0d8` implements decision `0140`, which preserves native matching of selector `Z` before the chain. |
| 191 | The flag and zero default shipped. | The current seed-zero example reports zero projections with the knob off and four with it on. |
| 210 | The annotation retains the original gate's identity. | The focused module test preserves canonical identity and node count. The emitted decoder chooses data through the same gate variable. |
| 327 | The marker set shipped as proposed. | `Module.casez_mux_if_gates` carries the marks that the live metric counts. |
| 330 | The emitter still branches inside the same procedural block. | The native `casez` decoder and subsequent ordinal `if` chain assign the existing variable. |
| 336 | The dynamic-selector rule shipped. | The focused tests exclude constants, plain `CaseMux`, parameterized modules and already marked gates. |
| 339 | The original mask spelling was used and is now historical. | The old fact example looks for masked comparisons. The live example emits a decoder and compares its ordinal. |
| 343 | The metric and tool gate shipped. | `3d944fd3` adds the metric and `925c1035` ships the gate. Every module contributes a chain in the current 73-chain replay. |
| 386 | The record retains its original decision and identifies the newer rule. | The existing order amendment remains. The new additive amendment points to `0140` for the maintained four-state contract. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.0` | `NOTHING-LEFT-HANGING-2.0 — continue the review in a new part` | Register the successor and carry open and deferred work across. |
| `.1a` | `NOTHING-LEFT-HANGING-2.1a — review direct case qualifiers` | Account for the fourteen decisions and assign the reproduced guidance and evidence corrections. |
| `.1b` | `NOTHING-LEFT-HANGING-2.1b — explain direct qualifier precedence` | Document the fallback and use maintained checks for current evidence. |
| `.1d` | `NOTHING-LEFT-HANGING-2.1d — review wider generate loops` | Account for the original design and verify both renderings in the current book. |
| `.1e` | `NOTHING-LEFT-HANGING-2.1e — review SV version targeting` | Account for the target selection and verify the current version-specific overlay. |
| `.1f` | `NOTHING-LEFT-HANGING-2.1f — review multi-output task delivery` | Trace the decision and verify the current shared-input task example. |
| `.1g` | `NOTHING-LEFT-HANGING-2.1g — review microdesign parity delivery` | Review the historical closure and assign the reproduced fixture path issue. |
| `.1h` | `NOTHING-LEFT-HANGING-2.1h — repair parity fixture paths` | Keep both real-tool checks working when their fixture path contains a space. |
| `.1j` | `NOTHING-LEFT-HANGING-2.1j — review CLI reference closure` | Account for the historical choices and assign two current documentation corrections. |
| `.1k` | `NOTHING-LEFT-HANGING-2.1k — explain CLI convenience flags` | Explain preset and alias coverage and keep the evidence tied to current CLI sections. |
| `.1l` | `NOTHING-LEFT-HANGING-2.1l — review bounded workload behavior` | Account for the original closeout and assign the manifest explanation repair. |
| `.1m` | `NOTHING-LEFT-HANGING-2.1m — document checkpoint manifests` | Document valid JSON for completed DUT records when a memory checkpoint stops a run. |
| `.1o` | `NOTHING-LEFT-HANGING-2.1o — explain JSON knob keys` | Teach verified flag mappings and assign the nested steering validation defect. |
| `.1q` | `NOTHING-LEFT-HANGING-2.1q — review tool acceptance comparison` | Trace the three delivered surfaces, check current reports, and assign documentation corrections. |
| `.1r` | `NOTHING-LEFT-HANGING-2.1r — explain tool disagreement reports` | Bring the first-run guidance, API description and fact evidence into agreement with tool results. |
| `.1t` | `NOTHING-LEFT-HANGING-2.1t — review MCP introspection closure` | Review the original API stages and assign the prompt and CLI scope repairs. |
| `.1v` | `NOTHING-LEFT-HANGING-2.1v — clarify one-shot introspection scope` | Explain where each artifact lane exposes its introspection document. |
| `.1w` | `NOTHING-LEFT-HANGING-2.1w — review claim measurement records` | Confirm the recorded registry join, preserve independent authorship and assign the summary corrections. |
| `.1x` | `NOTHING-LEFT-HANGING-2.1x — fix historical census bases` | Publish verified original and replay counts side by side and assign the broader migration review. |
| `.1y` | `NOTHING-LEFT-HANGING-2.1y — review signoff automation records` | Verify focused current behavior, preserve historical corrections and assign the reproduced coverage miss. |
| `.1aa` | `NOTHING-LEFT-HANGING-2.1aa — review single-output task delivery` | Account for the original decision, refresh the CLI guidance and assign the report classification defect. |
| `.1ab` | `NOTHING-LEFT-HANGING-2.1ab — review CaseMux priority chains` | Verify four-state behavior and current tool coverage, and explain the selected tool plans. |
| `.1ac` | `NOTHING-LEFT-HANGING-2.1ac — review wildcard priority chains` | Repair the current fact and preserve both the original selection and the later four-state decision. |

## Changelog

- `2026-12-07`: Created the successor and adopted the predecessor's live work.
