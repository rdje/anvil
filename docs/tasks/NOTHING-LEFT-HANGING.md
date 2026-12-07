# NOTHING-LEFT-HANGING: every unfinished thing the records name has an owner, or a reason it needs none

## Metadata

- Tree ID: `NOTHING-LEFT-HANGING`
- Status: `sealed`
- Sealed: `2026-12-07`
- Successor: `NOTHING-LEFT-HANGING-2`
- Roadmap lane: `Quality / record integrity`
- Created: `2026-11-06`
- Last updated: `2026-12-07`
- Owner: repo-local workflow (owner directive 2026-11-06, decision 0132)

## Goal

The owner: *"Every cases need to be handled properly and not left hanging."* And: *"do not lose anything, any idea, issues, task-tree own them to keep alive until you address them."*

Records are full of sentences that name something unfinished: `.4d`'s *"NOT DONE: Xor has the same looseness"*, a decision's *"Honest limits"*, an *"Open Questions"* entry. Each is a true statement that nothing will act on. **A crude count on `2026-11-06`, over 114 trees and 132 decisions, finds about 1,700 such sentences**, and 71 of 103 `Open Questions` sections are non-empty. Only a small share of those sentences name a leaf id.

**That count sizes the job and is not a count of defects.** The patterns are loose, and *residue* in particular has an unrelated governance meaning. Finding out how many are real is `.1`.

## Non-Goals

- **Not rewriting history.** Corrections stay additive (`0056`).
- **Not creating a leaf per sentence.** Many will resolve as already done or as not needing work, with the reason written down.

## Acceptance Criteria

- Every hit is classified: owned, resolved, not a real item, or owned by a new leaf.
- A new unowned item fails a check, with a control proving it can.

## Task Tree

- ID: `NOTHING-LEFT-HANGING`
  Status: `active`
  Goal: `every unfinished thing the records name has an owner, or a reason it needs none`
  Children: `NOTHING-LEFT-HANGING.1`, `NOTHING-LEFT-HANGING.2`, `NOTHING-LEFT-HANGING.3`, `NOTHING-LEFT-HANGING.4`

- ID: `NOTHING-LEFT-HANGING.1`
  Status: `done`
  Goal: `A census with definitions, denominators and a classification.`
  Acceptance: `scripts/hanging_item_census.py over docs/tasks and docs/decisions. Define each class and test the patterns against constructed cases first. Separate an item naming a leaf from one that does not, and read a sample by hand to state the precision. Report per tree, heaviest first. Include Open Questions sections and the Honest limits sections of 25 decisions, which the first count left out.`
  Verification: `python3 -B scripts/hanging_item_census.py --self-test passed 13/13. The baseline at 57360955 read 118 task records, 145 numbered decisions and 1,423 declared leaves. It found 1,897 candidate blocks: 1,455 prose, 322 from Open Questions and 120 from Honest limits in 29 decisions. The scan found 137 blocks with nonterminal leaf references, 683 with terminal references, 46 with unresolved references and 1,031 with no explicit leaf reference. These are counts of blocks, so a leaf can appear more than once. Manual sample at the eight midpoint positions in each source group after sorting by path and line: 2/8 prose, 4/8 Open Questions and 2/8 Honest limits named a concrete action or unanswered question on their own terms. That is 8/24 in this sample, without checking whether later work resolved the historical items. The remainder includes unchanged-output notes, measurements, answered questions and scope limits. Use this census for triage and verify each claimed disposition against current evidence.`
  Commit: `NOTHING-LEFT-HANGING.1 — measure unfinished-record candidates`

- ID: `NOTHING-LEFT-HANGING.2`
  Status: `active`
  Children: `.2a` (review format and first five blocks), `.2b` (next group in the same record), `.2c` (count reviewed blocks from the census), `.2d` (resume the structured-emission review), `.2e` (review the largest remaining record), `.2f` (continue structured-emission triage), `.2g` (continue live-document adoption triage), `.2h` (review the fifth part's owner roster), `.2i` (continue sealed containment triage), `.2j` (resume sealed emission triage), `.2k` (review the second containment part), `.2l` (review the first containment boundary), `.2m` (check the archive catalogue), `.2n` (review the third containment part), `.2o` (review command verification records), `.2p` (review index and registry follow-ups), `.2q` (review structured-emission decisions and evidence), `.2r` (correct multi-output task descriptions), `.2s` (review CI gate records), `.2t` (review the next third-part containment records), `.2u` (review historical containment verification), `.2v` (review fourth-part containment records), `.2w` (review trust-hardening records), `.2x` (review unused-signal-bits records), `.2y` (continue command verification review), `.2z` (repair table cell counting), `.2aa` (review the structured-emission successor), `.2ab` (correct structured-emission overlap descriptions), `.2ac` (continue workflow audit review), `.2ad` (review capability breadth records), `.2ae` (correct Mealy and breadth guidance), `.2af` (continue CI gate review), `.2ag` (finish the second containment part), `.2ah` (review the shadow enumeration sweep), `.2ai` (continue trust-hardening review), `.2aj` (finish the third containment part), `.2ak` (review claim-verification adoption), `.2al` (correct the book on claim checks), `.2am` (finish the fourth containment part), `.2an` (review coverage steering), `.2ao` (correct steering guidance), `.2ap` (finish the first containment part), `.2aq` (review multi-clock and CDC records), `.2ar` (correct the clock-domain crossing guidance), `.2as` (bound differential simulator build workers), `.2at` (finish the command verification records), `.2au` (repair the resume-pointer evidence command)
  Goal: `Triage: every real item gets an owner, a resolution, or a reason.`
  Acceptance: `Work through the census heaviest first. An item whose work already landed gets its pointer. An item needing work gets a leaf in the tree whose lane owns it. An item deliberately declined gets the reason. Corrections are additive. Report the count at each slice, and do not close until the census reads zero unclassified.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.2a`
  Status: `done`
  Goal: `Review the first five blocks in the largest baseline record, with durable source locators and evidence for each disposition.`
  Acceptance: `Use baseline 57360955 and the 133 candidates in STRUCTURED-EMISSION-EXPANSION.md. Read the five blocks and the current leaf or product evidence they name. Preserve the sealed source. Record reviewed blocks by baseline line and give each one an evidence-backed disposition. Use the same unit for the next group.`
  Verification: `Reviewed all five selected blocks against their completion records and the current book. Four historical documentation commits touched both chapters. All 18 JSON schema_version fields across agent-mcp.md and api-tools.md match the current 1.75 constant. The old analyze example version changed at fd8aa7c6. Nested generate shipped in the successor. The interface and modport choice retains its recorded deferred owner. The sealed source blob matches the baseline. Five of 133 blocks in the first record are reviewed, leaving 128 there and 1,892 across the baseline. The next block begins on line 462.`
  Commit: `NOTHING-LEFT-HANGING.2a — review the first structured-emission records`

- ID: `NOTHING-LEFT-HANGING.2b`
  Status: `done`
  Goal: `Continue the structured-emission record review from the next baseline block.`
  Acceptance: `Review the twelve blocks from lines 462 through 861 after .2a's last source line. Reconcile the reviewed and remaining counts. Register the still-inline slice-aware function follow-up as a proposal in the current structured-emission task part, with a way to decide it.`
  Verification: `Reviewed all twelve listed baseline blocks. The cone-function, multi-output task, first combinational function, first generate loop, wider lane and nested generate references have matching completion records. The bit-slice variant still emits inline and now has proposed owner STRUCTURED-EMISSION-EXPANSION-2.5. The sealed source retained its baseline blob. Review counts are 17 of 133 in that source and 17 of 1,897 overall. The next unreviewed line is 867.`
  Commit: `NOTHING-LEFT-HANGING.2b — review function and loop follow-ups`

- ID: `NOTHING-LEFT-HANGING.2c`
  Status: `done`
  Goal: `Count reviewed blocks against the selected baseline through the census entry point.`
  Acceptance: `Use the authored source and line locators already recorded. Report valid distinct reviews and remaining candidates, with the highest-count unfinished record and its next line. Reject duplicate reviews, wrong revisions and unknown source lines. Check the real baseline against the 17 recorded reviews and keep the census diagnostic.`
  Verification: `The census accepts authored review tables through --review-file. It checks revision prefixes, exact candidate identities, distinct reviews and required table cells. The self-test passed 19/19. Text and JSON runs at 57360955 both found 17 reviewed and 1,880 remaining, with 116 in the sealed structured-emission record and next line 867. Navigation counts come from the successfully reconciled rows. The census remains diagnostic.`
  Commit: `NOTHING-LEFT-HANGING.2c — reconcile authored reviews with the census`

- ID: `NOTHING-LEFT-HANGING.2d`
  Status: `done`
  Goal: `Review the next bounded group in the sealed structured-emission record.`
  Acceptance: `Use the reconciled next locator at 57360955 line 867. Verify current evidence for each concrete issue in the selected group and append one disposition per baseline block. Recheck the overall and per-record counts through --review-file.`
  Verification: `Reviewed 17 blocks at baseline lines 867–1067. Matched the loop, combinational task, wider-lane projection, cone function and multi-output task work to their landed commits, current chapter sections and metrics. The historical alternative for interface and modport already has its deferred owner. The review totals 34 entries and the census moves the largest remaining record to the sealed live-document adoption predecessor, with 104 remaining starting on line 112.`
  Commit: `NOTHING-LEFT-HANGING.2d — resolve earlier loop and task records`

- ID: `NOTHING-LEFT-HANGING.2e`
  Status: `done`
  Goal: `Review the first bounded group from the largest remaining sealed record.`
  Acceptance: `Use --review-file to locate the next candidate in LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md at line 112 in 57360955. Check each concrete item against the current successor and its evidence. Preserve the sealed file and reconcile the review through the census.`
  Verification: `Reviewed eight baseline blocks in the sealed live-document adoption predecessor. Current --authority passes, including TOOLBOX.md and docs/toolbox. The historical apply/restore defect was fixed by NEGATIVE-CONTROL-MODE-FIDELITY.1. The registry has three remaining pending per-part definitions with deferred owners in the fifth task part. The sealed predecessor matches its 57360955 Git blob. The census gives 42 reviewed, 1,855 remaining, and its next candidate is the structured-emission record at line 1074.`
  Commit: `NOTHING-LEFT-HANGING.2e — review early containment records`

- ID: `NOTHING-LEFT-HANGING.2f`
  Status: `done`
  Goal: `Review the next structured-emission group selected by the remaining counts.`
  Acceptance: `Use --review-file to locate the next candidate at baseline line 1074. Record a bounded group after verifying current dispositions, preserve the sealed record, and derive the next review position.`
  Verification: `Reviewed 24 baseline blocks on multi-output tasks, wider groups and procedural muxes. Verified the metrics in their delivery revisions, the earlier JSON refresh completions, and the eight-member group bound in both its implementation and current book section. The cap has a stated scope rationale. The sealed structured-emission object matches the baseline. Census reconciliation returns 66 reviewed, 1,831 remaining and the next line 191 in the sealed live-document adoption record.`
  Commit: `NOTHING-LEFT-HANGING.2f — review task groups and mux projections`

- ID: `NOTHING-LEFT-HANGING.2g`
  Status: `done`
  Goal: `Continue the live-document adoption review where the census resumes.`
  Acceptance: `Review a bounded group starting on line 191 at baseline 57360955. Check each concrete item against the current successor and its record. Reconcile authored dispositions through --review-file.`
  Verification: `Reviewed 14 blocks at baseline lines 191–328. The operations check returned 0 and archive retrieval recovered both retained records. The old zero-drift expectation still differs from the current debt report and is already owned by deferred successor LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.10. The obsolete baseline control was fixed at c2e0da15. The sealed source matches its baseline blob. Review counts are 80 reviewed, 1,817 remaining, with the largest outstanding file LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md starting at line 37.`
  Commit: `NOTHING-LEFT-HANGING.2g — review containment and archive follow-ups`

- ID: `NOTHING-LEFT-HANGING.2h`
  Status: `done`
  Goal: `Review the first bounded group from the fifth containment part.`
  Acceptance: `Review the first 15 prose and summary blocks and the 61 ordinary deferred frontier rows from lines 637–698 at 57360955. Verify each frontier row against its current declared leaf and preserve its deferred status. Support a reviewed line range with exact candidate endpoints, distinct membership and explicit evidence. Reconcile all 76 reviews through --review-file.`
  Verification: `Reviewed 15 contextual blocks in the fifth containment part and matched the 61 candidate rows from lines 637–698 to distinct current leaves whose status is deferred. Line 643 is a superseded row outside the candidate set. --binding-axis remains diagnostic as ruled by .69. The census range control verifies endpoints, gaps, invalid order and overlap. All 23 self-tests passed. Reconciliation counts 156 reviewed and 1,741 remaining, with the largest outstanding source at baseline line 335 of the sealed adoption predecessor.`
  Commit: `NOTHING-LEFT-HANGING.2h — verify the deferred owner roster`

- ID: `NOTHING-LEFT-HANGING.2i`
  Status: `done`
  Goal: `Continue the sealed live-document adoption review.`
  Acceptance: `Use --review-file to locate the next candidate at baseline line 335. Read a bounded set, verify the live dispositions, preserve sealed source bytes and reconcile the new counts.`
  Verification: `Reviewed 20 baseline blocks from lines 335–580. Traced the older ownership transfers, the index normalization and authority policy, the date-field gate and the generated digest replacement. The remaining work-unit filename case retains its deferred owner. The live part-change and authority checks passed. The sealed record stays byte-identical. The census gives 176 reviewed and 1,721 remaining, with the largest outstanding source at structured-emission line 1248.`
  Commit: `NOTHING-LEFT-HANGING.2i — review frontier and rollover records`

- ID: `NOTHING-LEFT-HANGING.2j`
  Status: `done`
  Goal: `Review the next structured-emission frontier and verification records.`
  Acceptance: `Use --review-file to locate the next candidate at baseline line 1248. Verify a bounded group against landed behavior and present-day ownership, preserve the sealed source, and reconcile the next position.`
  Verification: `Reviewed 25 baseline blocks through line 1653. Verified the eighth- and ninth-surface docs and metrics, four historical example changes in 715209f1 and all 18 current example versions. The current book and source implement the four-state CasezMux correction from 1908a0d8. The successor records nested generate as delivered and interface/modport as deferred. The sealed source matches its baseline Git object. Counts are 201 reviewed and 1,696 remaining, with the largest remaining record at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md line 25.`
  Commit: `NOTHING-LEFT-HANGING.2j — review priority-chain delivery records`

- ID: `NOTHING-LEFT-HANGING.2k`
  Status: `done`
  Goal: `Review the next bounded group from the second containment part.`
  Acceptance: `Start at baseline line 25 with --review-file. Verify each concrete item against current operations, policy or its owner. Preserve sealed sources and reconcile the census.`
  Verification: `Reviewed 15 blocks through baseline line 256. The current --authority check passes for decisions, knowledge and evidence. --operations reports five reused requirements each for the Knowledge Map root and shard set. The current book describes both generated set checks. Verified the catalogue execution, both generic navigation follow-ups and evidence debt supersession against the successor leaf records. The sealed source matches its baseline Git object. Counts are 216 reviewed and 1,681 remaining, with the largest remaining record at the first containment part, line 582.`
  Commit: `NOTHING-LEFT-HANGING.2k — review bounded index adoption records`

- ID: `NOTHING-LEFT-HANGING.2l`
  Status: `done`
  Goal: `Review the next bounded group from the first containment part.`
  Acceptance: `Start at baseline line 582 with --review-file. Trace the transferred and outstanding work to current owners, preserve the sealed source, and reconcile the remaining count.`
  Verification: `Reviewed 18 candidates through baseline line 921. Removed the closed-row archive catalogue entry using scripts/negative_control.sh and ran the doctrine driver. All 15 checks passed with the row absent and both descriptors present. The harness restored the original bytes and mode. Descriptor retrieval validates the objects, and the archive catalogue has no counterpart in the enumeration check. Registered the catalogue repair at .2m. The sealed source matches its baseline Git object. Counts are 234 reviewed and 1,663 remaining, with the largest outstanding source at the third containment part, line 97.`
  Commit: `NOTHING-LEFT-HANGING.2l — review containment and archive ownership`

- ID: `NOTHING-LEFT-HANGING.2m`
  Status: `done`
  Goal: `Keep the archive descriptor catalogue complete and navigable.`
  Acceptance: `Use the existing ENUMERATION-PARITY check to compare docs/archive/README.md catalogue links against the tracked Markdown descriptors. The current driver passes after deleting the task-tree-index-closed-rows.md row, so a reader can lose the route to a retained record without a diagnostic. Prove that the new pair reports missing, extra and duplicate rows, preserves the normal retrieval check, and is registered in the current repository policy and book.`
  Verification: `The catalogue has a dedicated enumeration region and one row per tracked Markdown descriptor. Pair 13 checks the first-cell links, rejects repeated targets and compares exact filenames. bash -n passed and the clean enumeration check passed with both descriptors. Four scripts/negative_control.sh probes returned the expected exit 1 from check_enumeration_parity.sh: a missing closed-rows link, a link to an absent descriptor, a repeated link, and an unlinked row. The harness restored both text and mode for each probe. scripts/verify_changes_archive.sh recovered both historical files. scripts/book_gate.sh built and tested with mdBook 0.4.40 and Rust 1.98.0. The archive front-door registry entry names ENUMERATION-PARITY.`
  Commit: `NOTHING-LEFT-HANGING.2m — verify the archive catalogue`

- ID: `NOTHING-LEFT-HANGING.2n`
  Status: `done`
  Goal: `Review the next bounded group from the third containment part.`
  Acceptance: `Start at baseline line 97 with --review-file. Follow each concrete issue to the current behavior or owner and preserve the sealed source.`
  Verification: `Reviewed 14 blocks through baseline line 273. Verified the compliance driver registration and original breach repairs, the ledger ruling and index, the bootstrap width and warning repairs, and the roadmap reduction. The live development-notes index check reproduces the root and 29 shards from 573 sections. Current frontier checks pass and the sealed source matches its baseline Git object. Counts are 248 reviewed and 1,649 remaining, with the largest outstanding source at REVERIFY-EXECUTABILITY.md line 63.`
  Commit: `NOTHING-LEFT-HANGING.2n — review ledger and roadmap records`

- ID: `NOTHING-LEFT-HANGING.2o`
  Status: `done`
  Goal: `Review the first bounded group from the command verification record.`
  Acceptance: `Start at baseline line 63 of REVERIFY-EXECUTABILITY.md with --review-file. Check the concrete issues against the current runner, policy and owning leaves. Record the dispositions against the baseline.`
  Verification: `Reviewed 18 candidates through baseline line 236. Traced the field reader, comment handling, prerequisite and expectation repairs and verified the current staged-card contract. The reverify-run, inert-leg and expectation census self-tests passed 14/14, 16/16 and 9/9. The source matches the baseline Git object. Counts are 266 reviewed and 1,631 remaining. The next candidate is the second containment part, line 271.`
  Commit: `NOTHING-LEFT-HANGING.2o — review command verification repairs`

- ID: `NOTHING-LEFT-HANGING.2p`
  Status: `done`
  Goal: `Review the next bounded group from the second containment part.`
  Acceptance: `Resume at baseline line 271. Verify index and registry follow-ups against current policy, gates and owners. Preserve the sealed source and reconcile the census.`
  Verification: `Reviewed 21 blocks through baseline line 874. Verified the index layout, archive-era ownership transfer, registry checker and lane census against current code and successor records. gen_task_index.py --check reproduced the root and 69 shards. control_task_index_shards.py passed 19/19, including the private fixture's clean parity with the archive pair present. lane_frontier_census.py --self-test passed 16/16. The sealed source matches its baseline Git object. Counts are 287 reviewed and 1,610 remaining, with the largest outstanding source at structured-emission line 1694.`
  Commit: `NOTHING-LEFT-HANGING.2p — review index and registry follow-ups`

- ID: `NOTHING-LEFT-HANGING.2q`
  Status: `done`
  Goal: `Review the next structured-emission decisions and evidence records.`
  Acceptance: `Resume at baseline line 1694 from --review-file. Confirm current projection behavior, settled scope and any outstanding owner against the primary implementation and book. Preserve the sealed source.`
  Verification: `Reviewed the final 50 candidates in the sealed source through line 2910, completing all 133 there. Verified the original loop and task choices, their later variants, the CasezMux correction and all 18 current API example versions. The existing slice and interface/modport owners remain as recorded. The current CLI help still describes the multi-output task as a pair, reproduced with target/release/anvil --help. The short guide and scenario descriptions also carry the old pair wording. The group limit is eight in code and the book. Scheduled correction at .2r. The sealed source matches its baseline Git object. Counts are 337 reviewed and 1,560 remaining, with the largest outstanding source at CI-GATE-HEALTH.md line 54.`
  Commit: `NOTHING-LEFT-HANGING.2q — finish the sealed emission review`

- ID: `NOTHING-LEFT-HANGING.2r`
  Status: `done`
  Goal: `Describe the multi-output task's actual group size in the CLI and reports.`
  Acceptance: `Reproduce the old help with anvil --help and verify the current group limit in the implementation. Replace pair-only wording in the CLI, configuration and report descriptions, and the short guide. Keep accurate pair examples and historical delivery notes. Verify the built CLI and scenario behavior, the existing projection tests and the current book.`
  Verification: `The pinned release build passed. The built anvil --help and all three tool_matrix --multi-output-task-gate --list-scenarios descriptions state two to eight gates. The book's seed-3 command emits its two-output task. The seed-3 default and explicit probability zero produce identical bytes. Nine forced seeds with the sequential matrix settings emitted five two-output and two three-output tasks. cargo +1.98.0 test --release --lib multi_output_task passed 22/22 after a restart with stable host headroom. The pinned all-target check, format and Clippy gate passed, and the mdBook gate built and tested successfully.`
  Commit: `NOTHING-LEFT-HANGING.2r — describe multi-output task groups`

- ID: `NOTHING-LEFT-HANGING.2s`
  Status: `done`
  Goal: `Review the first bounded group from the CI gate record.`
  Acceptance: `Resume at baseline line 54 of CI-GATE-HEALTH.md. Check each concrete item against current workflow facts and its owner, preserve published evidence, and reconcile --review-file.`
  Verification: `Reviewed 19 candidates through baseline line 195. Verified the full-history checkout, 30-minute CI timeout, tracked lockfile, test-profile optimization, workflow parse and post-push reader. The current workflow parser passed all five files, and the local tool wrappers report Rust 1.98.0 and mdBook 0.4.40 from the workflow. The historical hosted results retain their recorded scope. The next toolchain upgrade remains deferred under CI-GATE-HEALTH.27. The source matches the baseline Git object. Counts are 356 reviewed and 1,541 remaining, with the largest outstanding source at the third containment part, line 365.`
  Commit: `NOTHING-LEFT-HANGING.2s — review CI and scratch repair records`

- ID: `NOTHING-LEFT-HANGING.2t`
  Status: `done`
  Goal: `Review the next bounded group from the third containment part.`
  Acceptance: `Resume at baseline line 365. Reconcile the remaining historical priority, claim and control records with their current owner or resolution. Preserve the sealed source and reconcile the census.`
  Verification: `Reviewed 19 candidates through baseline line 699. Verified the retained roadmap and checker owners, the published claim corrections, the index and README reductions, and the containment gate's invocation of delegated checks. The current --authority report and README growth check passed. verify_reported_claim.py --self-test passed 7/7. The sealed source matches its baseline Git object. Counts are 375 reviewed and 1,522 remaining, with the largest outstanding source at the first containment part, line 941.`
  Commit: `NOTHING-LEFT-HANGING.2t — review containment claim records`

- ID: `NOTHING-LEFT-HANGING.2u`
  Status: `done`
  Goal: `Review the next bounded group of historical containment verification records.`
  Acceptance: `Resume at baseline line 941 of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md. Read the referenced checks, confirm their dispositions and preserve the sealed source. Reconcile --review-file.`
  Verification: `Reviewed 25 baseline candidates through line 999. Verified the date-field measure and enforcement, archive retention, original lookup dependency, live partition declaration, and successor owners. Current part-change, partition, task-index reproduction, frontier agreement and both archive retrieval checks passed. The source matches the baseline Git object. Counts are 400 reviewed and 1,497 remaining, with the largest outstanding source at the fourth containment part, line 86.`
  Commit: `NOTHING-LEFT-HANGING.2u — review containment verification`

- ID: `NOTHING-LEFT-HANGING.2v`
  Status: `done`
  Goal: `Review the next bounded group in the fourth containment record.`
  Acceptance: `Resume at baseline line 86 of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md. Classify each concrete item by evidence or named owner. Preserve the sealed source and reconcile the census.`
  Verification: `Reviewed 19 candidates through baseline line 551. Traced the rollover and successor checks, corrected measurements, field limits and navigation choices. The current memory-architecture and containment checks passed. The selector, inapplicable-part and quantum controls passed 49/49. The source matches the baseline Git object. Counts are 419 reviewed and 1,478 remaining. The next source is TRUST-HARDENING.md, line 39.`
  Commit: `NOTHING-LEFT-HANGING.2v — review fourth-part containment records`

- ID: `NOTHING-LEFT-HANGING.2w`
  Status: `done`
  Goal: `Review the next bounded group in the trust-hardening record.`
  Acceptance: `Resume at baseline line 39 of TRUST-HARDENING.md. Check delivered user-facing behavior and verification, resolve concrete owners, and preserve explicit operator prerequisites. Reconcile the census.`
  Verification: `Reviewed 15 candidates through baseline line 434. The five release trace settings generated identical seed-1 RTL; trace line counts were 0, 35, 138, 3931 and 10363. The installed version comparison correctly exits 1 for case-qualifier drift. The Action integration tests passed 10/10 and the existing soak verdict is readable for UTC December 6. Verified the book, packaging scope, existing owners and baseline source identity. Counts are 434 reviewed and 1,463 remaining, with the largest outstanding source at UNUSED-BITS-OF-SIGNAL.md line 86.`
  Commit: `NOTHING-LEFT-HANGING.2w — review release and RTL checks`

- ID: `NOTHING-LEFT-HANGING.2x`
  Status: `done`
  Goal: `Review the next bounded group in the unused-signal-bits record.`
  Acceptance: `Resume at baseline line 86 of UNUSED-BITS-OF-SIGNAL.md. Check each concrete item against the delivered generation behavior, verification and declared scope. Preserve the source and reconcile the census.`
  Verification: `Reviewed 25 candidates through baseline line 249. Checked both builder call paths, the shared emitted-fold counter, post-construction repair and fallback, historical measurements and the completed flop attribution. Six release pipeline tests passed. Static-fold census and dead-signal attribution controls passed 9/9 and 31/31. Both matrix selectors remain present. The 43,436 and 43,437 source values describe two recorded runs with the same warning count. The current source matches the baseline. Counts are 459 reviewed and 1,438 remaining. The next source is REVERIFY-EXECUTABILITY.md, line 242.`
  Commit: `NOTHING-LEFT-HANGING.2x — review unused-signal-bit records`

- ID: `NOTHING-LEFT-HANGING.2y`
  Status: `done`
  Goal: `Review the next bounded group in the command verification record.`
  Acceptance: `Resume at baseline line 242 of REVERIFY-EXECUTABILITY.md. Trace resolved defects, preserve scoped observations and track every open item to an owner. Reconcile the census.`
  Verification: `Reviewed 19 candidates through baseline line 794. The escape, arrow and inert-leg controls passed 30/30. A private Markdown fixture confirmed the table check exits 0 when a heading follows the closing pipe while the pinned book renderer omits that heading. With a separate line the renderer includes it. Assigned the repair to .2z. Adding its record moved the measured task-part p90 from 30 to 31 and the first hook run rejected the stale declaration. Re-derived the targets from that measurement, kept the frozen ceilings and passed the current containment check. Part five .11 still owns the derivation issue. The source matches the baseline. Counts are 478 reviewed and 1,419 remaining, with the largest outstanding source at STRUCTURED-EMISSION-EXPANSION-2.md line 47 after the repair.`
  Commit: `NOTHING-LEFT-HANGING.2y — review command verification follow-ups`

- ID: `NOTHING-LEFT-HANGING.2z`
  Status: `done`
  Goal: `Reject rendered table rows whose final extra cell can hide a heading or other content.`
  Acceptance: `Reproduce the two-column row with a heading after the final pipe. Fix scripts/check_markdown_tables.sh to count actual cells for the tables it already reads, including optional trailing pipes and escaped pipes, so extra content is detected and valid rows with an omitted trailing pipe pass. Retain the existing orphan, fence and grandfathered-short-row behavior. Verify both render outcomes, exercise focused controls and update the doctrine and book.`
  Verification: `Count actual cells in the existing leading-pipe scan for both header and body, using the same escape rule for counting and for the dropped-content diagnostic. The five added cases all failed before the repair and pass after it. The private fixture now reports one extra cell at the joined heading and passes the separated heading. The pinned mdBook renderer shows the heading only in the separated page. The current tracked scan preserves the same four historic exceptions and passes, and all 21 private controls pass. Updated the doctrine and Architecture chapter. mdBook 0.4.40 build and test on Rust 1.98.0 passed. The next review record moves the measured p90 to 32. The related targets are re-derived and the frozen ceilings are unchanged.`
  Commit: `NOTHING-LEFT-HANGING.2z — count Markdown table cells correctly`

- ID: `NOTHING-LEFT-HANGING.2aa`
  Status: `done`
  Goal: `Review the next bounded group in the structured-emission successor.`
  Acceptance: `Resume at baseline line 47 of STRUCTURED-EMISSION-EXPANSION-2.md. Trace each concrete item to a delivered change, recorded scope ruling or owner. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 37 candidates in the successor at the baseline. Its only later task content is the recorded .5 proposal and related navigation. Reproduced the documentation issue at seed 4: with nested emission alone, one nested loop. With the single-level loop enabled, one single-level and zero nested loops. With either earlier function or task enabled, five functions or tasks respectively and zero nested loops. Explicit zero and default emit identical RTL. At seed 15 the priority case and plain CasezMux decoders co-occur (two priority cases and two projected CasezMux gates). The current scenario list still makes the disputed claims. Assigned the correction to .2ab. Counts are 515 reviewed and 1,382 remaining. The next audit source after the repair is UNGATED-PRACTICE-AUDIT.md, line 108.`
  Commit: `NOTHING-LEFT-HANGING.2aa — review structured emission follow-ups`

- ID: `NOTHING-LEFT-HANGING.2ab`
  Status: `done`
  Goal: `Correct the published description of competing structured emissions.`
  Acceptance: `Use the release CLI to compare a seed with a nested replication against earlier function, task and single-level loop claimants. Check the qualifier co-occurrence path and its plain CasezMux decoder. Correct the affected book sections, guide, live fact card, source explanations and scenario descriptions without changing eligibility, pass order or RTL. Add the source's measured recount to the original question and keep the original historical observation identifiable.`
  Verification: `Rebuilt anvil and tool_matrix, checked the corrected qualifier and saturation scenario descriptions, and reproduced the .2aa seed-4 and seed-15 outcomes. Five captured RTL samples are byte-identical across the edit. The five saturation seeds each emit functions and both case-mux chains, with zero retained marks in the six competing projections. The canonical Knowledge Map command now reads live metric fields in a unique repository-local directory and passed with Verilator, ten nested loops and zero single-level loops. Pinned mdBook build/test and link checks, current containment, release rebuild, all-target check and pinned format/Clippy passed. The existing diagnostic test checks the revised co-occurrence message; the mandatory source checks run before this commit lands. The next audit source is UNGATED-PRACTICE-AUDIT.md, line 108.`
  Commit: `NOTHING-LEFT-HANGING.2ab — describe emission pass overlap`

- ID: `NOTHING-LEFT-HANGING.2ac`
  Status: `done`
  Goal: `Review the next bounded group in the workflow audit record.`
  Acceptance: `Resume at baseline line 108 of UNGATED-PRACTICE-AUDIT.md. Trace each concrete work item to an existing owner, a verified repair or a recorded scope ruling. Preserve historical evidence and reconcile the census.`
  Verification: `Reviewed all 36 candidates in the source against committed workflow, claim and scratch controls. The command-shape, commit-wrapper, scratch-census and part-change checks passed 86, 22, 23 and 29 controls respectively. The boot-volume checks also passed. The baseline source is unchanged. The census reports 551 reviewed, 1,346 remaining, and CAPABILITY-BREADTH-EXPANSION.md line 57 next.`
  Commit: `NOTHING-LEFT-HANGING.2ac — review workflow audit repairs`

- ID: `NOTHING-LEFT-HANGING.2ad`
  Status: `done`
  Goal: `Review the capability breadth history and remaining owners.`
  Acceptance: `Resume at baseline line 57 of CAPABILITY-BREADTH-EXPANSION.md. Trace dated observations and open items to current generation, tool checks and documented scope. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 32 candidates and confirmed the baseline blob is unchanged. The current seed-3 book example matches the emitted Mealy decode. Setting zero matches the default RTL and the two module counts are zero and one. Five focused FSM and qualifier tests passed. Replaying two historical warning cases and checking the RTL with Yosys SAT located the remaining post-reset shift at duplication seed 20. SIGNOFF-AUTOMATION-EXPANSION.4l owns it. The census reports 583 reviewed and 1,314 remaining, with CI-GATE-HEALTH.md baseline line 202 next after the scheduled repairs.`
  Commit: `NOTHING-LEFT-HANGING.2ad — review capability breadth`

- ID: `NOTHING-LEFT-HANGING.2ae`
  Status: `done`
  Goal: `Align Mealy FSM guidance and capability breadth status with the current generator.`
  Acceptance: `Check the seed-3 example's two next-state decodes and both output modes. Make clear in the book that the selector feeds next-state logic in both modes and also feeds Mealy output logic. Preserve the supported reset contract, demonstrate the live counters in the fact card, and correct the roadmap's superseded SV option and completed qualifier status. Hand off to the remaining shift warning in SIGNOFF-AUTOMATION-EXPANSION.4l, then resume the audit at CI-GATE-HEALTH.md baseline line 202.`
  Verification: `With the seed-3 book settings, the Moore and Mealy exports have the same next-state and register RTL. There are two selector cases in Moore and four in Mealy. The executable fact card linted the enabled artifact and checked flat counts 0 and 1. The added bounded seed-7 CLI example instantiated one Mealy module definition twice, and the design count is 1. Pinned mdBook build/test and all 389 link targets passed. The roadmap now distinguishes the completed third strand from the superseded version-distinctive proposal. Phase labels are unchanged. The resume pointer moves to the pending shift repair.`
  Commit: `NOTHING-LEFT-HANGING.2ae — clarify Mealy FSM guidance`

- ID: `NOTHING-LEFT-HANGING.2af`
  Status: `done`
  Goal: `Continue the CI gate and version record review.`
  Acceptance: `Resume after the signoff shift work at baseline line 202 of CI-GATE-HEALTH.md. Reconcile workflow repairs and owned pins with the current checks. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed the remaining 30 candidates and verified the source matches its baseline blob. Current hygiene, book-gate, tree-format and shared-root fixture controls pass 27, 39, 13 and 10 cases respectively. The live fixture census reports zero fixed paths across 40 sites. The later measured control-sweep ruling, owner's cadence and deferred Rust upgrade retain their scope. Census reports 613 reviewed, 1,284 remaining and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md baseline line 880 next.`
  Commit: `NOTHING-LEFT-HANGING.2af — review CI gate follow-ups`

- ID: `NOTHING-LEFT-HANGING.2ag`
  Status: `done`
  Goal: `Review the remaining second-part containment records.`
  Acceptance: `Resume at baseline line 880 of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md. Trace declared ceilings, change controls and deferred work to their current checks and owners. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed the remaining 29 candidates from the second containment part and verified its baseline identity. All six delegated containment modes passed. The current task index reproduces 69 shards and frontier agreement reports zero drift. The catalogue, index-bound, lane census and rollover self-tests pass 16, 18, 16 and 7 cases. The census reports 642 reviewed, 1,255 remaining and SHADOW-ENUMERATION-SWEEP.md baseline line 227 next.`
  Commit: `NOTHING-LEFT-HANGING.2ag — finish second containment review`

- ID: `NOTHING-LEFT-HANGING.2ah`
  Status: `done`
  Goal: `Review the shadow enumeration sweep records.`
  Acceptance: `Resume at baseline line 227 of SHADOW-ENUMERATION-SWEEP.md. Confirm prior repairs against the maintained enumeration and verify the owners or reasons for remaining items. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 28 candidates and confirmed the baseline source identity. Nineteen current Rust tests pass across CLI override application, coverage merge, gate registration, adapter schemas and catalogue. Enumeration parity passes for the live documentation and registry pairs. The census reports 670 reviewed, 1,227 remaining and TRUST-HARDENING.md baseline line 575 next.`
  Commit: `NOTHING-LEFT-HANGING.2ah — review enumeration parity records`

- ID: `NOTHING-LEFT-HANGING.2ai`
  Status: `done`
  Goal: `Continue the trust-hardening review from its earlier checkpoint.`
  Acceptance: `Resume at baseline line 575 of TRUST-HARDENING.md. Trace remaining observations to current generator, tool and documentation behavior. Preserve the baseline evidence and explicit operator holds. Reconcile the census.`
  Verification: `Reviewed the remaining 28 candidates and confirmed the baseline blob is unchanged. Twenty-one focused Rust tests pass across CLI tool reports, missing-tool handling, simulator status and versioned generation. Current seed-3 CLI output matches byte for byte between the legacy and interleaved spellings. The host reports Verilator 5.054 and Yosys 0.68+post. Existing downstream and operator prerequisites retain their scope. Census reports 698 reviewed, 1,199 remaining and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md baseline line 794 next.`
  Commit: `NOTHING-LEFT-HANGING.2ai — review trust-hardening follow-ups`

- ID: `NOTHING-LEFT-HANGING.2aj`
  Status: `done`
  Goal: `Review the remaining third-part containment records.`
  Acceptance: `Resume at baseline line 794 of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md. Verify the disposition of historical collection repairs and trace applicable outstanding owners. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 27 remaining candidates and confirmed the baseline blob matches. Fifty-five controls pass across the ledger, Roadmap and README probes and isolated index checks. Ledger parity accounts for 574 sections and its 33 file links resolve. The bootstrap check reports ok on all three axes. Authority, operations, debt and partitions declarations pass. The census reports 725 reviewed, 1,172 remaining and CLAIM-VERIFICATION-ADOPTION.md baseline line 11 next.`
  Commit: `NOTHING-LEFT-HANGING.2aj — finish third-part containment review`

- ID: `NOTHING-LEFT-HANGING.2ak`
  Status: `done`
  Goal: `Review the claim-verification adoption records.`
  Acceptance: `Resume at baseline line 11 of CLAIM-VERIFICATION-ADOPTION.md. Trace historical claim-evidence changes against the maintained verifier and the owners of the outstanding work. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed 24 candidates and confirmed the baseline blob matches. Fifty-six focused controls pass across the three adoption probes and executable-card runner. The neutral body matches the owner-named external source, 18,166 B with SHA-256 prefix 9f99df25209c43af. The containment check confirms six declaration modes now run within the doctrine driver. .2al owns the stale book wording. The census reports 749 reviewed, 1,148 remaining and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md baseline line 564 as the next review after the correction.`
  Commit: `NOTHING-LEFT-HANGING.2ak — review claim-verification adoption`

- ID: `NOTHING-LEFT-HANGING.2al`
  Status: `done`
  Goal: `Correct the book's account of which claim checks run during commits.`
  Acceptance: `In book/src/architecture.md the claim-verification chapter says none of the declaration tools runs in the commit gate, categorically excludes prose checks, and reads a historical registry count as current. Reproduce the discrepancy by running scripts/check_live_doc_containment.py, reading the pre-commit driver and PASS-ORDER-CLAIMS scope, and checking COMMIT.md step 2a for staged cards. Date the historical measurements and align the book, local adoption note, and the equivalent passage in DOCTRINE_ENFORCEMENT.md and its pass-order references. Keep the vendored policy body byte-identical. Build and test the pinned book, then return to the census at fourth containment part baseline line 564.`
  Verification: `The current containment checker executed all six declaration modes with exit 0. The pass-order check covered 155 sites and all repairable claims agree with the derived order. mdBook 0.4.40 built and tested under rustdoc 1.98.0. Both new headings render, 389 internal link targets resolve and the generated book carries zero task or decision citations. The policy body is byte-identical to both HEAD and the owner-named source. The prose now dates the adoption figures and explains the two scoped commit checks and the diagnostic.`
  Commit: `NOTHING-LEFT-HANGING.2al — document current claim checks`

- ID: `NOTHING-LEFT-HANGING.2am`
  Status: `done`
  Goal: `Review the remaining fourth-part containment records.`
  Acceptance: `Resume at baseline line 564 of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md. Trace the earlier adoption, reference and declaration work and confirm current owners for unresolved items. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 24 remaining candidates and confirmed the baseline blob matches. Thirty-eight controls pass across the part-depth and empty-sample instruments. Current debt, partitions and frontier checks pass. At f0164f6d the read-budget census reports 229,405 of 262,144 B. The pressure probe reports no required read-path rollover in its 26 live records. Existing debt and read-path owners are retained. The census reports 773 reviewed, 1,124 remaining and COVERAGE-STEERED-GENERATION.md baseline line 51 next.`
  Commit: `NOTHING-LEFT-HANGING.2am — finish fourth-part containment review`

- ID: `NOTHING-LEFT-HANGING.2an`
  Status: `done`
  Goal: `Review the coverage-steered generation records.`
  Acceptance: `Resume at baseline line 51 of COVERAGE-STEERED-GENERATION.md. Verify claimed steering and coverage behavior through the focused current entry points. Identify owners for outstanding observations, preserve the baseline evidence and reconcile the census.`
  Verification: `Reviewed all 22 candidates and confirmed the baseline blob matches. Twenty-nine current focused tests pass across config, knob rolls, coverage, CLI and snapshots, with one pre-existing ignored snapshot test. CLI seed 42 confirms byte-identical neutral output and reproduces the hierarchy example at 0 of 5 versus 5 of 5 fires. A memory_prob weight of 2.0 at seed 1 changes motif fires from 0 to 1 in one attempt. The same setup at seed 42 produces equal observed counts. The current schema is 1.75 and the steering table has 51 unique rows in nine categories. .2ao owns the documentation discrepancies. The census reports 795 reviewed, 1,102 remaining and LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md baseline line 1000 after the correction.`
  Commit: `NOTHING-LEFT-HANGING.2an — review coverage-steered generation`

- ID: `NOTHING-LEFT-HANGING.2ao`
  Status: `done`
  Goal: `Correct steering guidance and explain the scope of its observed rates.`
  Acceptance: `Correct the stale memory_prob rejection and unfinished motif scope in book/src/algorithm.md and the historical coverage_readout schema wording in book/src/agent-mcp.md and book/src/knobs.md. Verify the seed-1 memory example and the seed-42 equal outcome. Treat rates as observations over eligible rolls. Explain that hierarchy parent-flop sites share the same steering key and pooled counts. Align corresponding USER_GUIDE.md wording and date the Roadmap's historical closure count. Preserve the compiler-enforced common primitive and current CLI behavior. Run the runnable examples, pinned book gate and enumeration parity, then return to the census at first containment part baseline line 1000.`
  Verification: `Ran the book's two memory commands and repeated them at seed 42. Each run records one attempt. Seed 1 fires zero versus one and seed 42 fires zero in both. The reserved library_prob error matches the guide, and neutral versus unsteered seed-42 RTL is byte-identical. The main book and guide explain eligibility and pooled parent-flop counts without changing the existing configuration key. All seven documented category lists pass parity. mdBook 0.4.40 under rustdoc 1.98.0 builds and tests the book and its 389 internal link targets resolve. The Roadmap dates the original count and retains the deferred schedule.`
  Commit: `NOTHING-LEFT-HANGING.2ao — document current coverage steering`

- ID: `NOTHING-LEFT-HANGING.2ap`
  Status: `done`
  Goal: `Review the remaining first-part containment records.`
  Acceptance: `Resume at baseline line 1000 of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md. Check the disposition of the historical registry and adoption observations, preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 19 remaining candidates and confirmed the baseline blob matches. Fifty-three controls pass across the collection seal and frontier validator. Both archive descriptors reproduce from their Git objects, 69 index shards regenerate, and the authority and frontier checks pass. The containment standard's current body matches the owner-named source byte-for-byte, with SHA-256 prefix 1ba14d30477188ed. Census reports 814 reviewed, 1,083 remaining and MULTI-CLOCK-CDC.md baseline line 30 next.`
  Commit: `NOTHING-LEFT-HANGING.2ap — finish first-part containment review`

- ID: `NOTHING-LEFT-HANGING.2aq`
  Status: `done`
  Goal: `Review the multi-clock and clock-domain crossing records.`
  Acceptance: `Resume at baseline line 30 of MULTI-CLOCK-CDC.md. Trace the delivered clock-domain, synchronizer and documentation behavior through focused current checks. Preserve the baseline source, keep the remaining conditions owned, and reconcile the census.`
  Verification: `Reviewed all 19 candidates and confirmed the baseline blob matches. Twenty-four focused generator, emitter and matrix coverage tests pass. Current release CLI produces the implicit single-clock case with promotion off and one chain in two explicit domains when enabled. Both two- and three-stage artifacts pass Verilator lint and Yosys synthesis. The emitted first B stage samples an A-domain flop, each subsequent B stage samples its predecessor, and the final B stage drives the synchronized output. .2ar owns current book and Roadmap corrections and the focused digital trace check. The census reports 833 reviewed, 1,064 remaining and REVERIFY-EXECUTABILITY.md baseline line 820 after the correction.`
  Commit: `NOTHING-LEFT-HANGING.2aq — review multi-clock generation`

- ID: `NOTHING-LEFT-HANGING.2ar`
  Status: `done`
  Goal: `Correct the book on the clock-domain crossing path and current scope.`
  Acceptance: `Correct the statement in book/src/sequential.md that the generator never emits a B-domain flop directly sampling an A-domain flop. Explain the first destination stage and final output, and order the documented promotion steps to match the implementation. Align the Phase 6 Roadmap wording with the shipped single-bit synchronizer and retain the broader handshake deferral. Exercise the normal differential driver for the focused two- and three-stage examples with named clock stimulus and coverage limits. Run the pinned book gate. Resume the census at REVERIFY-EXECUTABILITY.md baseline line 820 after the worker-limit follow-up identified during simulation.`
  Verification: `The normal library differential driver ran both seed-42 variants under its same-period clock schedule. Icarus and Verilator agree on 64 post-reset samples and 256 compared tokens per variant with zero masked tokens. A local wrapper observed two production -j 0 launches and lowered each to one worker for the replay. .2as owns the production admission fix. mdBook 0.4.40 under rustdoc 1.98.0 builds and tests the updated book. Both changed passages render and all 389 internal link targets resolve. Roadmap phases retain their completed status.`
  Commit: `NOTHING-LEFT-HANGING.2ar — document the clock-domain crossing`

- ID: `NOTHING-LEFT-HANGING.2as`
  Status: `done`
  Goal: `Keep differential simulator builds within a single worker.`
  Acceptance: `The source command in src/diff_sim/mod.rs uses -j 0 for Verilator binary builds. The wrapper log from .2ar records two requests on the ordinary public comparison path. That delegates parallelism to the simulator and can oversubscribe shared host memory even when the caller has one worker. Set one build worker at the shared launch point, retain the stimulus sequence and report behavior, and document the chosen bound. Verify via the ordinary two- and three-stage comparison, with a logging wrapper that observes the arguments without rewriting them. Run the required commit checks with recent native RAM headroom measurements. Then resume the census at REVERIFY-EXECUTABILITY.md baseline line 820.`
  Verification: `Built the release library with one Cargo job. /usr/bin/time -l reported maximum resident set size 1,271,054,336 B for that invocation. Used the current public library comparison path for both seed-42 variants. The observer saw --binary -j 1 twice and forwarded both commands unchanged. Each variant still reports 64 compared samples, 256 compared tokens, zero masked tokens and agreement. The pinned mdBook build, doctests and all 389 internal link targets pass. Source tests and commit checks run through the commit wrapper.`
  Commit: `NOTHING-LEFT-HANGING.2as — bound differential simulator workers`

- ID: `NOTHING-LEFT-HANGING.2at`
  Status: `done`
  Goal: `Review the remaining executable-card verification records.`
  Acceptance: `Resume at baseline line 820 of REVERIFY-EXECUTABILITY.md. Trace the existing command and evidence dispositions using the maintained focused verification instruments. Preserve the baseline source and reconcile the census.`
  Verification: `Reviewed all 19 candidates and confirmed the baseline blob matches. Sixty-six controls pass for field quoting, Markdown pipe rendering, staged execution, expectation timing and command regions. The current 0099 field runs and prints the derived read budget. The 0051 field returns 0 while reporting a breach because the registry now has two direct staged-set readers. .2au owns the repair. Census reports 852 reviewed, 1,045 remaining and SEMANTIC-INTROSPECTION-EXPANSION.md baseline line 70 after the correction.`
  Commit: `NOTHING-LEFT-HANGING.2at — finish command verification review`

- ID: `NOTHING-LEFT-HANGING.2au`
  Status: `done`
  Goal: `Repair the resume-pointer verification for the current staged checks.`
  Acceptance: `Decision 0051's current field reports BREACH and exits 0 because it expects only TASK-TREE-OWNERSHIP to read the staged set. TREE-FORMATTED now reads it too. Preserve the policy: MEMORY.md follows resumable state and a code change without such a change can leave it untouched. Amend the evidence command with a dated explanation, check the current direct reader scope and exercise ownership and formatting through their existing staged-input fixture. Make unmet evidence claims fail the command. Verify a passing case and a discriminating failure without changing the project's actual Git index. Run the updated card through the maintained runner and resume the census at SEMANTIC-INTROSPECTION-EXPANSION.md baseline line 70.`
  Verification: `The amended card derives both direct readers from the registry and runs them with the same tracked code-and-task path fixture. The named runner reports exit 0, and the log includes a pass from each check. Three controls return exit 1 for a stale reader set, a missing owning task file and a missing fixture input. Each emits the expected diagnostic. The controls leave the staged diff byte-identical. All 14 runner self-tests pass. The book already describes both checks and staged card replay. The census remains at 852 reviewed and 1,045 remaining.`
  Commit: `NOTHING-LEFT-HANGING.2au — repair resume-pointer verification`

- ID: `NOTHING-LEFT-HANGING.2av`
  Status: `done`
  Goal: `Review the first semantic introspection records.`
  Acceptance: `Begin at line 70 of SEMANTIC-INTROSPECTION-EXPANSION.md at baseline 57360955. Review an initial bounded range of declarations, trace their implementation or successor owners, confirm current query behavior with focused checks, and reconcile the census.`
  Verification: `Reviewed all 18 candidates and confirmed baseline blob identity. The current tool advertises fourteen queries. All fourteen return live schema 1.75 results with complete configurations and valid targets. Five book calls supply partial configuration objects and fail. The two instance calls also fail with u0 on a complete configuration, while u_0 succeeds. Four memory forms return the corresponding payloads. Four seed-3 CLI runs verify all five flat motif counters. The current error includes unrelated target forms, and the schema reference omits the route to ten worked examples. Follow-ups .2aw, .2ax and .2ay own these issues. The census reports 870 reviewed, 1,027 remaining and UNUSED-BITS-OF-SIGNAL.md baseline line 271 after these repairs.`
  Commit: `NOTHING-LEFT-HANGING.2av — review semantic introspection`

- ID: `NOTHING-LEFT-HANGING.2aw`
  Status: `done`
  Goal: `Make the configured analysis examples runnable.`
  Acceptance: `The module_reachability, flop_dependencies, fsm_provenance, instance_provenance and instance_input_bindings examples in the book send partial Config objects and return invalid config. Both instance examples also name u0, which returns -32602 with a complete seed-42 configuration. Document how to obtain and send complete configurations. Replay the five examples and use the real instance name and exact response excerpts. Correct the instance-input tracing instructions and verify the covered inputs and result shapes through the ordinary local tool. Run the pinned book checks.`
  Verification: `Replayed the three printed dump-config commands, all five configured requests, and the node:30 driver lookup through local release entry points. Every response excerpt matches the tool output, including the four bindings on u_0. The parent xor has operands 20 and 29. The tools reference explains the full config and seed precedence. Pinned mdBook build/test, the three new rendered anchor targets, 390 internal link targets and the zero-citation budget passed.`
  Commit: `NOTHING-LEFT-HANGING.2aw — fix configured analysis examples`

- ID: `NOTHING-LEFT-HANGING.2ax`
  Status: `done`
  Goal: `Complete the book's analysis schema navigation.`
  Acceptance: `The schema reference documents four result shapes while the tool exposes fourteen and the tutorial carries examples of all fourteen. Add a table of the live query-to-payload mapping with links to the existing examples, document the serialized empty-array rules, and correct the reach_path missing-sink description. Verify against the live response keys, an empty payload and an unreachable node. Run the pinned book checks.`
  Verification: `The fourteen table rows exactly match tools/list and the nonempty live arrays. The enabled continuous-read example reports mem_read as a reader of its address and async_read in a path step. A default seed-7 memory query returns query plus results: [] with no memory_provenance key. The seed-42 hierarchy node:0 returns an empty path, zero depth and no sink, agreeing with node_reach. The book and maintained wire schema now describe these rules in one place each. Fourteen rendered examples resolve, all 406 internal link targets pass, and the pinned book build and tests pass. .2ba owns stale copies in the two knowledge cards.`
  Commit: `NOTHING-LEFT-HANGING.2ax — document all analysis result arrays`

- ID: `NOTHING-LEFT-HANGING.2ay`
  Status: `done`
  Goal: `Make the unknown analysis target error relevant to its query.`
  Acceptance: `Request instance_input_bindings for u0 using the complete book seed-42 hierarchy configuration. The server correctly returns -32602 but adds output_support and input_reach target guidance unrelated to the requested query. Keep the error code and the rejected target and query. Remove the unrelated guidance and verify the exact error text for an instance query and the established output_support case. Update the book's API reference with a checked error example.`
  Verification: `The old stdio binary returns -32602 with the unrelated suffix for both unknown targets and resolves u_0. The updated server tests check the exact query-specific message for u0 and no_such_output and the unchanged code. All 31 focused release analysis tests pass. Pinned Rust formatting and all-target Clippy pass. The pinned mdBook build/test passed, the exact message renders with its backticks, and all 407 internal link targets resolve. The guide and API reference describe the same error.`
  Commit: `NOTHING-LEFT-HANGING.2ay — clarify analysis target errors`

- ID: `NOTHING-LEFT-HANGING.2az`
  Status: `done`
  Goal: `Finish reviewing existing unused-signal-bit records.`
  Acceptance: `Resume at UNUSED-BITS-OF-SIGNAL.md baseline line 271. Trace the remaining candidates in that file, run focused controls that do not need a compiler rebuild while the host is reserved for a peer, and reconcile the census.`
  Verification: `Reviewed all 18 remaining candidates and confirmed baseline blob identity. The two diagnostics pass 5 and 9 controls and four focused release tests pass from the existing commit test binary. Both matrix switches remain present. Seed 7 emits 108,300 identical bytes with default and explicit zero knobs. At seeds 1, 7 and 42 the fold totals at zero are 29, 56 and 30 and each is zero at one. KNOB-ERGONOMICS-AND-PRESETS.6 owns the default ruling. Census reports 888 reviewed, 1,009 remaining, and OVERFLOW-DESTINATION-INSTRUMENTATION.md baseline line 7 next for records only.`
  Commit: `NOTHING-LEFT-HANGING.2az — finish unused-signal-bit review`

- ID: `NOTHING-LEFT-HANGING.2bb`
  Status: `done`
  Goal: `Account for the historical overflow instrumentation records.`
  Acceptance: `Review the 17 candidates from line 7 of OVERFLOW-DESTINATION-INSTRUMENTATION.md at baseline 57360955. Trace the historical measurements, ratified meanings and remaining deferral without changing the overflow task or resuming instrumentation. Verify the current relevant contract with lightweight checks and reconcile the census.`
  Verification: `Reviewed all 17 candidates and confirmed baseline blob identity. The memory check passes at seven lines and 429 bytes. The table check verifies 7,432 rows across 880 tables, and all 18 frontier agreement controls pass. The live task metadata and generated index both say deferred. The maintained frontier row advertises .4 as next, and the check accepts that row and rejects a pause notice with hides-open-work because it reads the node status alone. .2bc owns both the row and checker correction. Census reports 905 reviewed and 992 remaining, with decision 0016 baseline line 27 after the correction.`
  Commit: `NOTHING-LEFT-HANGING.2bb — review overflow records`

- ID: `NOTHING-LEFT-HANGING.2bc`
  Status: `done`
  Goal: `Respect tree-level pauses in the cross-tree frontier check.`
  Acceptance: `The maintained overflow row says .4 next even though the tree and generated index say deferred. The checker accepts .4 next and rejects the accurate None active row because it reads leaf status without tree status. Reuse the canonical tree metadata reader. Accept the pause notice and reject the false next claim while preserving first-open checks on active trees and explicit deferred leaves. Update the row, instrument record and book. Prove the old row fails and the corrected row passes while the original task file stays byte-identical. Resume the census at decision 0016 baseline line 27.`
  Verification: `The checker reuses the established tree and status parsers on the same text. Twenty self-tests pass, including the two pause cases and the explicit deferred-leaf case. The live index passes all 26 rows. A local scratch copy containing the exact former row exits 1 with a single claims-deferred-tree diagnostic. The original task file has the same Git blob as the baseline, and its .4 and .9 statuses are pending and superseded. The memory check, pinned mdBook build/test and all 407 internal link targets pass.`
  Commit: `NOTHING-LEFT-HANGING.2bc — honor tree pauses in the task index`

- ID: `NOTHING-LEFT-HANGING.2bd`
  Status: `done`
  Goal: `Review the fifth structured emission surface decision.`
  Acceptance: `Review the 16 candidates starting at line 27 of decision 0016 at baseline 57360955. Trace the delivered cone function and successor work, verify the current user entry point and focused contracts, and reconcile the census.`
  Verification: `Reviewed all 16 candidates and confirmed baseline blob identity. Twelve focused cone tests pass. The current book seed produces exactly its two excerpts and the schema 1.75 counter rises from zero to one. Explicit zero and default agree for the sample. Both RTL variants pass Verilator lint and Icarus elaboration, and Icarus compares all 4,096 input patterns with the expected expression. The dedicated matrix gate remains discoverable. Census reports 921 reviewed, 976 remaining and AGENT-APP-INTEGRATION.md baseline line 73 next.`
  Commit: `NOTHING-LEFT-HANGING.2bd — review cone function delivery`

- ID: `NOTHING-LEFT-HANGING.2be`
  Status: `done`
  Goal: `Reconcile the historical app-integration records.`
  Acceptance: `Review the 16 candidates beginning at line 73 of AGENT-APP-INTEGRATION.md at baseline 57360955. Trace the delivered local routes and explicit rollout deferrals against their current owners and the book. Verify a bounded local path while preserving hosted and directory holds, and reconcile the census.`
  Verification: `Reviewed all 16 candidates and confirmed baseline blob identity. The current ordinary stdio server advertises fourteen tools and returns seed-42 ID 520b57b37baca40a at schema 1.75. Its SV resource matches all 72,103 CLI bytes. The local preview advertises generate, introspect and analyze. Its seed-42 result is 8b0c20ffe2bae638 and matches all 220 CLI bytes with the preview's effective config. The installed-client regression helper rejects the correct ordinary descriptor because its ID and URI are pinned to 494072a81212846d. The preview walkthrough also cites an older ID. .2bf owns both repairs. The deferred rollout owners remain unchanged. Census reports 937 reviewed, 960 remaining and BOOK-PARAGRAPH-BLOBS.md baseline line 70 after the repair.`
  Commit: `NOTHING-LEFT-HANGING.2be — review local app integration`

- ID: `NOTHING-LEFT-HANGING.2bf`
  Status: `done`
  Goal: `Derive the local app replay expectation from the current release binaries.`
  Acceptance: `Reproduce the verifier rejection using a normal generate seed 42 response from the current anvil-mcp and the older fixed ID in check_local_mcp_hosts.py. Derive the expected descriptor and artifact URI from the corresponding local CLI introspection, then pass the expectation to each client check. Preserve independent descriptor validation and prove a different artifact is rejected. Run the installed local fixtures where available and compare the ordinary CLI and server outputs. Explain the current-run expectation in the book and revise its preview example to use the returned run ID. Verify the preview by replaying its effective configuration. Hosted and directory work stays deferred.`
  Verification: `The replay now reads one reference from the current release CLI before the host trials. Its ordinary seed-42 descriptor is accepted, and four controls reject a different seed, a stale ID, a different URI and a different artifact kind. Claude Code 2.1.335, Kimi Code 2.9.0 and Codex CLI 0.174.0 pass the normal installed-client script with fresh local profiles. Codex reads all 72,103 RTL bytes, matching the CLI. The local preview result matches the 220-byte CLI replay at its returned effective settings. The book explains the returned URI and current-build comparison. Pinned mdBook, 407 internal links and the citation check pass.`
  Commit: `NOTHING-LEFT-HANGING.2bf — fix local app replay expectations`

- ID: `NOTHING-LEFT-HANGING.2bg`
  Status: `done`
  Goal: `Review the book paragraph containment records.`
  Acceptance: `Review the 16 candidates starting at line 70 of BOOK-PARAGRAPH-BLOBS.md at baseline 57360955. Trace the delivered readability rules and current checks, verify the current contract with focused controls, and reconcile the census.`
  Verification: `Reviewed all 16 candidates and confirmed baseline blob identity. Nine sentence-boundary controls, ten link controls and the live citation check pass. The ANVIL book registry uses an unbounded maintained reference and applies chapter link and enumeration checks. The current diagnostic reports six hits among 3,462 breaks in 31 chapters. Every hit precedes a single-line book-test annotation immediately followed by a code fence. .2bh owns the diagnostic correction. .4 owns the stale .3 split status. Census reports 953 reviewed, 944 remaining and PHASE-6-ADVANCED-MOTIFS.md baseline line 33 after .2bh.`
  Commit: `NOTHING-LEFT-HANGING.2bg — review book paragraph records`

- ID: `NOTHING-LEFT-HANGING.2bh`
  Status: `done`
  Goal: `Correct false detections of sentence splits before annotated code examples.`
  Acceptance: `Reproduce six false positives with reverify_paragraph_split.py. Recognize a single-line HTML comment followed immediately by a code fence as a block start. Prove ordinary comments cannot hide a suspicious prose break, preserve the existing controls, and rerun the current book scan. Record the correction in the fact card and explain the diagnostic scope with the book's authoring checks.`
  Verification: `Both scanner versions examine the same 3,463 boundaries across 31 chapters. The previous version flags the six annotated examples and the corrected version flags zero. All 11 self-tests pass, including the paired controls that keep the ordinary-comment finding visible and keep all fixture boundaries in the denominator. The fact card and book document the scoped diagnosis. Pinned mdBook build and tests, 407 book links and the citation check pass.`
  Commit: `NOTHING-LEFT-HANGING.2bh — recognize annotated code boundaries`

- ID: `NOTHING-LEFT-HANGING.2bi`
  Status: `done`
  Goal: `Reconcile the advanced memory and FSM milestone records.`
  Acceptance: `Review the 15 candidates starting at line 33 of PHASE-6-ADVANCED-MOTIFS.md at baseline 57360955. Trace the memory and generated-state encoding scopes to the recorded signoffs, confirm current behavior through the normal entry point with focused checks, and resolve the later CDC and Mealy ownership. Reconcile the census.`
  Verification: `Twelve focused tests pass. The legacy single-port and simple-dual-port samples each infer one memory, and binary, one-hot and Gray FSM samples have the expected state constants. All five pass Verilator and both current Yosys modes. Explicit zero and default agree for seed 3. Both forced seed-3 hierarchy examples classify their sequential leaf definition as combinational because the definition counter tests only explicit flops. .2bj owns the fix and fsm_prob wording. The two original reports are unavailable. Census: 968 reviewed, 929 remaining, decision 0044 baseline line 54 next after .2bj.`
  Commit: `NOTHING-LEFT-HANGING.2bi — review advanced motif delivery`

- ID: `NOTHING-LEFT-HANGING.2bj`
  Status: `done`
  Goal: `Count memory and FSM leaf definitions as sequential.`
  Acceptance: `Use the shared module state predicate for hierarchy leaf metrics. Reproduce seed 3 with --hierarchy-depth 1 --num-leaf-modules 1 and force each motif in isolation. Each design must report one sequential and zero combinational leaf definitions, with its sequential instance count preserved. Cover flop and combinational controls. Explain both definitions and instances in the book and wire guide, and clarify which leaves fsm_prob selects.`
  Verification: `All 19 metrics tests, pinned book, format, lint and type checks pass. Seed 3 counts each memory, FSM and flop definition as sequential, with two reused occurrences. The plain leaf reports one combinational definition and two combinational instances. All four RTL files match baseline bytes.`
  Commit: `NOTHING-LEFT-HANGING.2bj — count sequential leaf definitions`

- ID: `NOTHING-LEFT-HANGING.2bk`
  Status: `pending`
  Goal: `Keep the census review within the task read path.`
  Acceptance: `Measure the next decision 0044 review against the read reference. Use the declared continuation if it cannot fit, and retain all 968 dispositions.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.2bl`
  Status: `deferred`
  Goal: `Correct the Rustdoc for carries_sequential_state_in.`
  Acceptance: `The None branch includes flops, memories and FSMs. Update its comment during the next IR source slice or after publication.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.2ba`
  Status: `done`
  Goal: `Correct two knowledge cards describing analysis wire results.`
  Acceptance: `The reach-path card says absent sink serializes as null, and the node-readers card limits readers to gates. Live examples at .2ax show an omitted sink on seed-42 hierarchy node:0 and a continuous memory read among the address's readers. Amend both records with these results and correct their related payload compatibility wording. Run both staged commands after the current analysis compiler slot becomes available.`
  Verification: `Both card commands pass from the warm release test binary. Four reader tests, seven path tests and the shared continuous-memory regression pass, with no rebuild. The live seed-7 config gives address node 3 a mem_read reader mem:0 at node 4 and the reverse edge in node_drivers. The seed-42 hierarchy node 0 has depth zero, an empty path, zero reach targets and no sink key. The dated card amendments match the checked examples and the book. All four Markdown field controls and 407 book links pass.`
  Commit: `NOTHING-LEFT-HANGING.2ba — align analysis knowledge cards`

- ID: `NOTHING-LEFT-HANGING.3`
  Status: `pending`
  Goal: `A check so no new item hangs.`
  Acceptance: `A record sentence announcing unfinished work must name a leaf or give a reason. Decide the shape from the census precision, since a noisy gate gets ignored. Prove it with a negative control. Sequenced as governance work under 0041, after the product queue, unless the owner says otherwise.`
  Verification: `pending`
  Commit: `pending`

- ID: `NOTHING-LEFT-HANGING.4`
  Status: `pending`
  Goal: `Find the leaves whose status disagrees with their own record.`
  Acceptance: `A scan reports KNOB-ERGONOMICS-AND-PRESETS.2, SEMANTIC-INTROSPECTION-EXPANSION.12b and .13b, and STRUCTURED-EMISSION-EXPANSION.10 as marked pending while a Result field says they are done, and the four presets KNOB-ERGONOMICS-AND-PRESETS.2 describes do ship. BOOK-PARAGRAPH-BLOBS.3 still describes .3b as pending despite .3a, .3b and .3c being done. The opposite direction matters more: done with nothing behind it. Measure both over every tree, correct additively, and tell frontier_integrity.py about it if the shape is mechanical. A status that lies makes every count of open work wrong.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 2.63 | `NOTHING-LEFT-HANGING.2bk` | `pending` | Keep the next census review within the read path. |
| 3 | `NOTHING-LEFT-HANGING.3` | `pending` | Without this, the count grows back. |
| 4 | `NOTHING-LEFT-HANGING.4` | `pending` | A status that lies makes every count of open work wrong. |

## Decisions

- `2026-11-06`: **Census before triage.** Reading 1,700 hits by hand with loose patterns would waste the effort.
- `2026-12-07` (`.2a`): Cite the baseline revision, repository-relative source and beginning line for each reviewed block. Check each concrete item against a completion, an owner or a recorded scope decision. Keep review notes with this task when the source is sealed.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.1` | `python3 -B scripts/hanging_item_census.py --self-test` and `--revision 57360955 --json`. | 13 controls passed. 1,897 candidates in 263 records. Eight of 24 sampled blocks identify a concrete action or question. |
| `2026-12-07` | `.2a` | Verify five baseline locators, the corresponding Git changes, current book versions, and the sealed source object. | Five reviewed. All 18 example versions match `1.75`. The next baseline block starts at line 462. |
| `2026-12-07` | `.2b` | Verify twelve baseline locators, the cited feature commits, the Slice predicate and the successor task record. | Twelve more reviewed. One proposal gained an owning leaf. The next baseline block starts at line 867. |
| `2026-12-07` | `.2c` | Run `python3 -B scripts/hanging_item_census.py --self-test` and the `--review-file` comparison in text and JSON. | 19 controls passed. Seventeen reviewed, 1,880 remaining. The largest unfinished record has 116 rows left and starts at line 867. |
| `2026-12-07` | `.2d` | Inspect the loop and task delivery commits and corresponding book sections, then reconcile the review table with `--review-file`. | 34 reviewed, 1,863 remaining. The next candidate is line 112 of the sealed live-document adoption record. |
| `2026-12-07` | `.2e` | Verify the original containment and mode-fidelity commits, current registry ownership, and `python3 -B scripts/live_doc_inventory.py --authority`. | Eight reviewed. Current authority passed. The review census gives 42 reviewed and 1,855 remaining. |
| `2026-12-07` | `.2f` | Verify historical metrics, the task-member limit, the example refresh commits and the current book, then reconcile the review baseline. | 24 more reviewed. The census gives 66 reviewed and 1,831 remaining. |
| `2026-12-07` | `.2g` | Run `python3 -B scripts/live_doc_inventory.py --operations`, `--debt` and `scripts/verify_changes_archive.sh`, then reconcile the baseline. | 14 reviewed. Both archive descriptors retrieve their content. The zero-drift issue has its deferred owner. |
| `2026-12-07` | `.2h` | Check the 61 explicit owners against declared statuses, run `--binding-axis` and exercise `--review-file` with a range. | 23 tests passed. 76 more reviewed, including the deferred roster. The superseded row remains outside the candidate count. |
| `2026-12-07` | `.2i` | Verify adopted leaf IDs, primary Git changes, current `--authority` and `part_change_gate.py --basis tip`, and reconcile the review baseline. | 20 more reviewed. The current record counts agree and the sealed source matches its baseline. |
| `2026-12-07` | `.2j` | Inspect historical delivery and the CasezMux correction, compare the live metric and example versions with the book, verify the sealed blob, and reconcile the review baseline. | 25 more reviewed. The example versions match `1.75`, and the interface/modport deferral has its existing owner. |
| `2026-12-07` | `.2k` | Reconcile `--review-file`, run `live_doc_inventory.py --authority` and `--operations`, verify the current registry, and trace the successor owners. | 15 more reviewed. The live checks passed. The root and shards each have five reused requirements, and outstanding navigation work retains its deferred owners. |
| `2026-12-07` | `.2l` | Check the original retirement and resolution commits, remove and restore one archive catalogue row with `scripts/negative_control.sh`, and reconcile `--review-file`. | 18 more reviewed. The doctrine driver returned 0 while the row was absent. The repair is first in sequence at `.2m`. |
| `2026-12-07` | `.2m` | Run script syntax, clean enumeration, four archive Markdown probes, archive retrieval, and the pinned book gate. | The clean checks passed. Each missing, extra, repeated or unlinked row fails the catalogue check. Both archive descriptors still retrieve their historical files. |
| `2026-12-07` | `.2n` | Verify the corresponding delivery revisions, successor owner chain, `gen_dev_notes_index.py --check`, the sealed blob, and `--review-file`. | 14 more reviewed. The current development-notes index and all 29 shards reproduce from the ledger. |
| `2026-12-07` | `.2o` | Inspect field and policy changes, run runner and census self-tests, verify source identity, and reconcile `--review-file`. | 18 more reviewed. All 39 targeted controls passed. |
| `2026-12-07` | `.2p` | Check `gen_task_index.py --check`, the private shard controls, the lane census self-test, the sealed blob, and `--review-file`. | 21 more reviewed. All 69 index shards reproduce, and all 35 focused controls passed. |
| `2026-12-07` | `.2q` | Confirm the structured-emission delivery changes, current book versions, projection limits, CLI help and sealed source, then reconcile `--review-file`. | The final 50 blocks finish the 133 in that source. The CLI's pair wording needs correction and is owned by `.2r`. |
| `2026-12-07` | `.2r` | Pinned release build, CLI help and matrix scenario listing, nine forced seed samples, seed-3 default comparison, 22 Rust checks, all-target check, pinned hygiene and pinned book gate. | The CLI and scenario descriptions report two to eight gates. Seven observed groups include two triples, explicit zero matches default bytes for the checked seed, and all 22 focused tests passed. |
| `2026-12-07` | `.2s` | Check the current workflow parser and tool pins, the original CI repairs and hosted confirmations, scratch ownership, source identity, and `--review-file`. | 19 more reviewed. Five workflow files parse and both pins match the current workflow. The upcoming Rust upgrade retains its deferred owner. |
| `2026-12-07` | `.2t` | Trace the delivered corrections and deferrals, run the claim checker self-test, README growth check, `--authority`, and `--review-file`. | 19 more reviewed. All seven claim controls and both live checks passed. |
| `2026-12-07` | `.2u` | Run tip part-change, frontier and index agreement, index reproduction, `--partitions`, archive retrieval and `--review-file`. Compare the sealed object. | 25 more reviewed. All live checks passed, and both archive descriptors still retrieve. |
| `2026-12-07` | `.2v` | Verify fourth-part source identity and owners, then run memory architecture, containment, selector, inapplicable-part and quantum checks and `--review-file`. | 19 more reviewed. Both live checks and all 49 focused controls passed. |
| `2026-12-07` | `.2w` | Compare release trace output at five settings, query installed tool versions, run the 10 Action tests, read saved soak status and reconcile the baseline. | 15 more reviewed. Trace settings leave the RTL bytes identical, the expected version drift is reported and the Action tests pass. |
| `2026-12-07` | `.2x` | Run six selected release pipeline tests, 40 census controls, check both scenario selectors and the source identity, and reconcile `--review-file`. | 25 more reviewed. All 46 focused checks pass. The two measured signal counts belong to two dates. |
| `2026-12-07` | `.2y` | Run the three focused command censuses, verify the source and render two private Markdown fixture pages. | 19 more reviewed and 30 checks pass. The heading loss is reproduced, and `.2z` is first to act. |
| `2026-12-07` | `.2z` | Compare the joined and separated heading through the table check and pinned renderer, run the focused controls, live Markdown check and pinned book gate. | The joined extra cell is now rejected, all 21 controls pass, and the live scan retains the same four exceptions by digest. |
| `2026-12-07` | `.2aa` | Review the successor history, compare generation variants with the release CLI, check qualifier co-occurrence and reconcile the census. | All 37 candidates in the source reviewed. Both loop competition and the plain CasezMux decoder contradict descriptions still printed by the CLI. `.2ab` owns the repair. |
| `2026-12-07` | `.2ab` | Compare the rebuilt release output, list both matrix scenarios, inspect five saturated runs, run the card command, and check book, containment and pinned source hygiene. | The text matches the live overlap and decoder behavior. Five pre-edit RTL samples match byte for byte, and both case-mux chains appear in each saturation run. |
| `2026-12-07` | `.2ac` | Review workflow history and rerun the four focused control suites and boot-volume checks. | All 36 candidates reconciled. The current controls pass and existing custody and check boundaries hold. |
| `2026-12-07` | `.2ad` | Compare the Mealy book example and readout, run five focused tests, restore two historical Yosys cases and check the remaining shift with SAT. | All 32 candidates accounted for. The guide correction and the remaining shift warning have named owners. |
| `2026-12-07` | `.2ae` | Compare both output modes, verify the current fact card and the bounded hierarchy example, then run the pinned book and link checks. | The selector feeds next-state logic in both modes. One Mealy definition is counted even when instantiated twice. |
| `2026-12-07` | `.2af` | Reconcile historical CI records, run the four focused control suites, check live fixture paths and verify the baseline blob. | All 30 cases reviewed, 89 controls pass, and the fixture census finds zero fixed names. |
| `2026-12-07` | `.2ag` | Verify containment declarations, index reproduction, frontier agreement and the catalogue, bounds, lane and rollover controls. | The second containment part is complete. All live checks and 57 controls pass. |
| `2026-12-07` | `.2ah` | Read the original decision and implementation commits, run the focused Rust tests and live enumeration parity, and verify the source blob. | All 28 candidates resolved against current behavior or dated decisions. All 19 Rust tests and enumeration checks pass. |
| `2026-12-07` | `.2ai` | Run focused tool, simulator and version tests, compare the ordinary CLI spellings, and check currently installed tools against the historical evidence. | The 28 candidates are accounted for. Twenty-one tests pass and existing operator prerequisites remain recorded. |
| `2026-12-07` | `.2aj` | Reproduce ledger indexes, check relative links, run the focused probe controls and compare current containment declarations. | All 27 candidates are accounted for. Fifty-five controls pass and the 33 file links resolve. |
| `2026-12-07` | `.2ak` | Run focused adoption and card-runner controls, compare the policy body byte for byte, and execute the containment checker. | All 24 candidates are accounted for. Fifty-six controls pass, and the book discrepancy has an owner. |
| `2026-12-07` | `.2al` | Run the six declaration checks, scoped pass-order check and pinned book gate. Compare the neutral policy body to its sources. | All checks pass. The book and policy describe the current checks and preserve the adoption measurements as historical. |
| `2026-12-07` | `.2am` | Re-derive the read budget and rollover verdict and run focused controls for the part selector and empty sample. | All 24 candidates are accounted for. Thirty-eight controls pass and existing follow-ups retain their owners. |
| `2026-12-07` | `.2an` | Run focused Rust tests and compare CLI introspection and neutral emission. Check the steering taxonomy against its table. | All 22 candidates are accounted for. Twenty-nine focused tests pass, and the steering documentation correction has an owner. |
| `2026-12-07` | `.2ao` | Run the exact documented commands, compare the emitted error and neutral RTL, and build and test the pinned book. | All checks pass. The guide and book describe the current keys, eligible rolls, and pooled telemetry. |
| `2026-12-07` | `.2ap` | Verify archive retrieval, index regeneration and the current policy body. Run focused collection and frontier controls. | All 19 candidates are accounted for. Fifty-three controls pass and both archive descriptors reproduce. |
| `2026-12-07` | `.2aq` | Run focused Rust tests, generate two- and three-stage examples, inspect the crossing, and verify through Verilator and Yosys. | All 19 candidates are accounted for. Twenty-four tests pass and both emitted variants pass the two downstream checks. |
| `2026-12-07` | `.2ar` | Compare the two generated clock-domain examples through the differential driver with one Verilator worker and check the pinned book. | All 128 post-reset samples agree without masking. The book and Roadmap describe the delivered crossing. |
| `2026-12-07` | `.2as` | Rebuild the library serially, observe the worker argument without rewriting it, compare both stimulus traces and check the pinned book. | Both launches request one worker and all 128 post-reset samples agree. |
| `2026-12-07` | `.2at` | Run five focused control sets and execute two named evidence cards. Inspect the result text as well as each exit status. | All 19 candidates are accounted for. Sixty-six controls pass. The stale scope check in 0051 has an owner. |
| `2026-12-07` | `.2au` | Execute 0051, inspect both check outputs, run three failure cases without staging their fixtures, and run the runner's self-tests. | The original passes. All three controls exit 1 with the expected reason. The staged diff is identical and all 14 runner tests pass. |
| `2026-12-07` | `.2av` | Trace the delivered design and source records, replay fourteen queries with complete inputs, and check four flat motif configurations. | All 18 candidates are accounted for. The replay confirms three open issues with assigned fixes and verifies all five flat counters. |
| `2026-12-07` | `.2aw` | Run the three book config exports, five analysis calls and the parent driver lookup. Compare the reply excerpts and check the rendered book. | All examples resolve, all excerpt values agree, and the pinned book and links pass. |
| `2026-12-07` | `.2ax` | Match all array keys and anchors to live replies, query an absent memory and an unreachable node, and check continuous-read adjacency and path steps. | The fourteen result rows agree. Empty optional arrays and absent sinks are omitted, and the continuous read appears in both relations. The pinned book checks pass. |
| `2026-12-07` | `.2az` | Trace the historical dispositions, replay fourteen diagnostic controls and four focused tests, and compare the current defaults and fold counts. | All eighteen records are accounted for. The explicit-off RTL matches and the enabled sample has zero folds. |
| `2026-12-07` | `.2ay` | Reproduce both old stdio errors, run the focused analysis suite with the two exact message checks, and verify the book and its links. | All 31 analysis tests pass. Both errors keep -32602 and identify the target and query. The book renders the checked message. |
| `2026-12-07` | `.2ba` | Replay both amended card commands and their local examples. Check Markdown parsing and book links. | The reader edge agrees in both directions, the unreachable node omits sink, and the twelve distinct Rust tests pass. |
| `2026-12-07` | `.2bb` | Reconcile seventeen records and check the memory, table and task status. Try both versions of the overflow row against the current checker. | Historical work and the pause have durable owners. The row check ignores the tree status and .2bc owns the correction. |
| `2026-12-07` | `.2bc` | Run the frontier self-tests, the live check, a stale-row control, memory verification and the pinned book. | All twenty controls and the live rows pass. The stale row fails and the deferred task file is byte-identical. |
| `2026-12-07` | `.2bd` | Verify sixteen dispositions, run twelve focused tests, compare book RTL and exercise the live tool paths. | Both variants elaborate, the enabled variant emits one cone function, and all 4,096 input combinations agree. |
| `2026-12-07` | `.2be` | Trace sixteen records and compare current ordinary and preview stdio responses with the CLI. Run the existing host verifier against the ordinary result. | Both local server paths agree with the CLI. The replay verifier and the preview walkthrough use old IDs and have a repair owner. |
| `2026-12-07` | `.2bf` | Check the current reference and four failure controls, run the three installed client fixtures, replay the preview and verify the book. | All three client trials and both byte comparisons pass. The book uses the returned URI. |
| `2026-12-07` | `.2bg` | Check the baseline blob and closure commits. Run the boundary, link and citation diagnostics and inspect the book registry and the six flagged passages. | Six report hits are complete paragraphs before code annotations. The unbounded book contract is in place and the diagnostic correction has an owner. |
| `2026-12-07` | `.2bh` | Replay both scanners on the current book, run eleven boundary fixtures, and verify the pinned book and its links. | Six reports become zero on the same 3,463 boundaries. Both comment controls and the book checks pass. |
| `2026-12-07` | `.2bi` | Verify five memory and FSM RTL samples and run twelve focused tests. Compare the seed-3 hierarchical definition and instance counts. | All RTL checks and tests pass. Memory and FSM leaf definitions both report the wrong class. `.2bj` owns the metrics and book corrections. |
| `2026-12-07` | `.2bj` | Run metrics tests and compare four CLI cases. | All counts and RTL comparisons pass. |

### Structured-emission review

Source `docs/tasks/STRUCTURED-EMISSION-EXPANSION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 26 | Example refresh resolved. Later feature choices have owners. | `.19b.3` at `715209f1` refreshed both book chapters. `STRUCTURED-EMISSION-EXPANSION-2.1b.3` closed the nested generate documentation. `STRUCTURED-EMISSION-EXPANSION-2.2` records the deferred interface and modport choice. |
| 104 | Example refresh, stale analyze version and masked CasezMux work resolved. | `.17b.3` at `ee34e4c6` refreshed the examples, `SEMANTIC-INTROSPECTION-EXPANSION.6b.2` at `fd8aa7c6` updated the old analyze examples, and `.19b.3` documented the masked chain. The successor covers the remaining feature choices as above. |
| 163 | Both deferred example refreshes and the recorded CasezMux follow-up resolved. | `.17b.3` and `.15b.3` at `470699ef` updated the two chapters. `.19b.3` documented the masked chain. |
| 261 | Seventh-surface examples and CaseMux chain resolved. Later feature choices have owners. | `.15b.3` updated the examples, `.17b.3` documented the priority chain, and the successor's `.1b.3` and `.2` carry the other two choices. |
| 354 | Sixth-surface examples and wider task documentation resolved. | `.12b.3` at `ca2ffb79` updated the examples. `.13c` at `f6c9c1a0` documented wider groups. |
| 462 | Cone function, multi-output task and nested generate resolved. | `.10b.3` at `6125ea51` closed the cone-function documentation. `.12b.3` and the successor's `.1b.3` cover the two later surfaces. |
| 543 | Wider-lane loop resolved. | `.8b` at `afb57186` implemented the part-select projection, documented as the fourth surface. |
| 731 | Slice-aware function projection proposed. | The Slice exclusion remains in `src/ir/function_emit.rs`. `STRUCTURED-EMISSION-EXPANSION-2.5` owns the prototype and its checks. |
| 774 | First combinational function delivered. | `15844d98` implemented the projection. `.2b.2c` at `d6a8517e` closed its book documentation. The snapshot note describes the off setting. |
| 788 | Multi-gate function follow-up resolved. | `.10b.3` documents the separately controlled cone function as the fifth surface. |
| 795 | First combinational function implementation and documentation resolved. | `.2b.1` and `.2b.2c` contain the implementation and documentation. The identity and snapshot text records the intended behavior. |
| 801 | First combinational function implementation resolved. | `.2b.1` landed the opt-in rule with the default-off behavior described in the first-surface chapter. |
| 802 | Slice-aware function projection proposed. | Same proposal as line 731. The current book describes inline Slice emission. |
| 815 | Metric delivered. | `.2b.2a` at `503ce60f` added `num_emitted_combinational_functions`. The remaining snapshot note describes the off setting. |
| 840 | First loop and nested-loop follow-up resolved. | `.4b.3` at `909c82a9` closed the first loop documentation. `STRUCTURED-EMISSION-EXPANSION-2.1b.3` at `26bfdb3e` documented the nested form. |
| 854 | Wider-lane part-select resolved. | `.8b` implements the wider-lane projection. The original loop remains documented under `.4b.3`. |
| 861 | Original loop surface, metric and documentation resolved. | The user documentation closes `.4b.3`. The loop metric and check are recorded in `.4b.2`. |
| 867 | First loop implemented. | `.4b.1` at `2bf81211` implemented the loop. The identity note records the intended default behavior. |
| 868 | First loop result recorded. | `.4b.1` delivered the annotation and projection. Wider lanes subsequently shipped in `.8b`. |
| 881 | First loop metric delivered. | `.4b.2a` at `678b6826` added `num_emitted_generate_loops`. |
| 906 | Combinational task design delivered. | `.6b.1` at `55761f9a` implemented the opt-in task. The third-surface chapter documents selection and its limits. |
| 927 | Combinational task closeout delivered. | `.6b.1`, `.6b.2` and `.6b.3` cover emission, verification and documentation. |
| 933 | Combinational task implementation delivered. | `.6b.1` is the implementation record. The snapshot and signature clauses describe its preservation contract. |
| 934 | Combinational task result documented. | `.6b.1` retains the selection exclusions. `.6b.3` at `7163d722` documents the current third-surface behavior. |
| 947 | Task metric delivered. | `.6b.2a` at `5f6822b2` added `num_emitted_combinational_tasks`. |
| 972 | Wider loop delivered. Further candidates have dispositions. | `.8b` records the wide loop. `.12b.3` closes richer task documentation. The successor's `.1b.3` closed nested generate and `.2` retains the deferred interface choice. |
| 979 | Wider-lane documentation and implementation resolved. | `.8b` and the fourth-surface chapter describe the part-select projection. |
| 993 | Wider-lane checks and documentation recorded. | `.8b` landed at `afb57186`, with the forced-loop verification summarized in the fourth-surface chapter. |
| 1002 | Cone choice and its alternatives have dispositions. | `.10b.3` records the fifth-surface closeout. `.12b.3` covers multi-output tasks. The successor's `.1b.3` and `.2` resolve or retain the remaining choices. |
| 1009 | Cone-function work delivered. | `.10b.3` documents the separately controlled opt-in surface. The first-function note describes the established knob contract. |
| 1036 | Cone-function metric and check delivered. | `.10b.2` at `015a09b7` added `num_emitted_cone_functions` and the matrix check. |
| 1060 | Multi-output task delivered. | `.12b.1` at `cae38ceb` implemented the projection. `.12b.3` closed the sixth-surface documentation. |
| 1062 | Deferred example refresh resolved. | `.12b.3` at `ca2ffb79` updated the book examples. This is the same refresh as line 354. |
| 1067 | Multi-output task design delivered. | `.12b.1` records the implementation. The design text gives separate reasons for declining shared predicate and suppressed-wire alternatives. |
| 1074 | Sixth-surface implementation completed. | `.12b.1` emits the task, `.12b.2` records its counter and check, and `.12b.3` closes documentation. |
| 1076 | Sixth-surface example refresh completed. | `.12b.3` at `ca2ffb79` completed the example update. |
| 1081 | Sixth-surface annotation and projection completed. | `.12b.1` at `cae38ceb` implemented the opt-in task. The identity note records the annotations' scope. |
| 1094 | Deferred examples updated. | `.12b.3` updated the book examples after the metric in `.12b.2a`. |
| 1095 | Metric and later example refresh completed. | `.12b.2a` at `21bc84c5` added `num_emitted_multi_output_tasks`. `.12b.3` closed the refresh. |
| 1110 | Sixth-surface documentation delivered. | `.12b.3` and the current sixth-surface section cover the documented task behavior. |
| 1111 | Example refresh confirmed. | The `ca2ffb79` diff updates the two affected chapters, as in line 354. |
| 1119 | Wider-group implementation completed. | `.13b` at `68aeea24` widened grouping past pairs. `.13c` documented the result. |
| 1125 | Group-size boundary retained with an explicit reason. | `.13b` bounds groups at eight members to keep individual tasks readable and permit several groups in a dense module. The sixth-surface chapter documents that limit. |
| 1140 | Wider-group closeout completed. | `.13c` at `f6c9c1a0` added documentation for the wider groups. |
| 1141 | Wider-group documentation and historical decision reference complete. | `.13c` records the completed follow-up. The current sixth-surface chapter documents it. |
| 1149 | Single-mux and N-way CaseMux projections delivered. | `.15b.3` closes the seventh surface, and `.17b.3` closes the N-way priority chain. |
| 1162 | Single-mux design implemented and later N-way variant delivered. | `.15b.1` at `5d2fdaa7` implements the single-mux path. `.17b.1` adds the separate CaseMux projection. |
| 1175 | Single-mux emission delivered. | `.15b.1` added the emitter path. The identity statement describes the mark's scope. |
| 1182 | Single-mux metric and deferred examples completed. | `.15b.2` at `2fc1a16b` adds the counter and gate. `.15b.3` closes the refresh. |
| 1183 | Seventh-surface documentation followed its check. | `.15b.3` at `470699ef` updates both example chapters. |
| 1190 | Seventh-surface documentation completed. | `.15b.3` closed the knob documentation and example refresh. |
| 1191 | Seventh-surface examples and old analyze examples updated. | `.15b.3` refreshed the cited outputs. `fd8aa7c6` refreshed the old analyze examples. |
| 1198 | N-way priority-chain follow-up delivered. | `.17b.1` at `45645334` added the separate CaseMux projection. `.17b.3` documented it. |
| 1199 | Wildcard CasezMux follow-up delivered. | `.19b.3` closes the distinct masked priority-chain surface. |
| 1212 | CaseMux design delivered, with the separate CasezMux follow-up closed. | `.17b.1` implements CaseMux. `.19b.3` documents CasezMux. |
| 1225 | CaseMux implementation delivered. | `.17b.1` contains the live path and its tests. The identity and exclusion clauses report implementation scope. |
| 1232 | Metric and deferred examples completed. | `.17b.2a` at `58ffa1e4` adds `num_emitted_case_mux_if_chains`. `.17b.3` refreshes the examples. |
| 1233 | Examples and matrix check completed. | `.17b.2b` records the matrix check. `.17b.3` at `ee34e4c6` updates the example chapters. |
| 1248-1249 | Eighth-surface documentation and example refresh completed. | `ee34e4c6` updates both example chapters. The CasezMux follow-up shipped separately and its four-state selection was repaired at `1908a0d8`. |
| 1282 | Ninth-surface delivery closed. | `61b8c8e2`, `3d944fd3`, `925c1035` and `715209f1` deliver the projection, metric, check and docs. `1908a0d8` updates emission and the book for four-state selection. |
| 1287 | Ninth-surface projection delivered and later corrected. | `61b8c8e2` adds the original opt-in projection. `1908a0d8` replaces masked comparisons with an ordinal decoder that preserves first-match `casez` behavior. The untouched-IR clause describes the scope of the projection. |
| 1300 | Metric delivered. Snapshot language records scope. | `3d944fd3` adds the metric. Its current value is the number of retained `casez_mux_if_gates`. |
| 1301 | Metric and later example refresh completed. | The `3d944fd3` diff adds the metric and `715209f1` updates one agent-mcp and three api-tools examples, regardless of the older estimate. The two chapters now match schema `1.75` throughout. |
| 1316-1317 | Ninth-surface documentation delivered and updated for the later repair. | `715209f1` adds the original example and knob documentation. The current ninth-surface section shows and explains the decoder from `1908a0d8`. |
| 1330 | Ninth-surface work closed. The historical continuation has current dispositions. | The four delivery commits at line 1282 close this group. `26bfdb3e` closes nested generate. `STRUCTURED-EMISSION-EXPANSION-2.2` owns deferred interface/modport. `fd8aa7c6` refreshes the old analyze examples. |
| 1403 | Eighth-surface follow-ups have landed or have an owner. | The eighth-surface docs landed at `ee34e4c6`. The subsequent CasezMux and nested-generate work, interface/modport deferral and analyze updates are accounted for at line 1330. |
| 1452 | Next-surface candidates have current dispositions. | CaseMux closed at `ee34e4c6`, CasezMux at `715209f1`, and nested generate at `26bfdb3e`. Interface/modport stays deferred under `STRUCTURED-EMISSION-EXPANSION-2.2`. |
| 1459 | Wider-group follow-up delivered. | `68aeea24` implements the extension to eight members and `f6c9c1a0` documents the current sixth-surface behavior. |
| 1493-1494 | Seventh-surface metric, check, and example refresh delivered. | `2fc1a16b` adds the metric and matrix check. `470699ef` updates the examples and chapter. |
| 1498 | Wider-group docs closed. | `f6c9c1a0` adds the wider-group section with an example. The decision already recorded the follow-up. |
| 1500 | Wider-group design carried through to delivery. | `.13a` records the design. `68aeea24` implements the grouping rule and `f6c9c1a0` documents it. |
| 1501-1503 | Sixth-surface metric and example refresh delivered. | `21bc84c5` adds `num_emitted_multi_output_tasks`. `ca2ffb79` updates the examples and closes sixth-surface docs. |
| 1506 | Multi-output task graduated from candidate to a delivered projection. | `cae38ceb` implements the opt-in task. `ca2ffb79` closes its docs and `68aeea24` widens the groups. |
| 1511 | Cone function and original runner-up delivered. | `6125ea51` closes the cone function. `ca2ffb79` closes multi-output tasks. The later nested-generate design and docs close at `26bfdb3e`. |
| 1514 | Wider-lane follow-up delivered. The other candidates have dispositions. | `.8b` at `afb57186` implements the part-select and the fourth-surface chapter documents it. Nested generate shipped at `26bfdb3e`. Interface/modport stays owned by the deferred successor leaf. |
| 1566 | Seventh-surface design and CaseMux follow-up delivered. | `5d2fdaa7` adds the Mux projection. `45645334` adds the CaseMux follow-up. Both have dedicated book sections. |
| 1604 | Multi-output task delivered. Default language records scope. | `cae38ceb` adds the separate opt-in probability and `ca2ffb79` documents it. |
| 1629 | Previously deferred multi-output task candidate delivered. | `cae38ceb` implements the supported pair. The sixth-surface chapter explains its independent operands and input deduplication. |
| 1653 | Cone-function follow-up and related candidates have dispositions. | `6125ea51`, `ca2ffb79` and `26bfdb3e` close the cone function, multi-output task and nested-generate work. Interface/modport stays deferred. Separate knobs and existing IR are recorded scope decisions. |
| 1694 | Wider-lane design implemented. | `afb57186` uses the existing loop knob and metric. The fourth-surface chapter shows the indexed part-select. The snapshot clause describes the historical default scope. |
| 1724 | Generate-loop decision delivered. | `c57d5b46` selects the surface. `2129035e` adds its gate and `909c82a9` documents it. |
| 1748 | Single-gate function design delivered. | `095e4714` selects it and `15844d98` adds the projection. The first-surface chapter documents the default and exclusions. |
| 1766 | Historical registration superseded by delivery. | The original lane shipped nine surfaces and sealed. `26bfdb3e` records the successor's tenth surface. |
| 1771 | First-surface selection answered. | `095e4714` records decision `0012`. The alternatives have their current dispositions at line 1330 and in the combinational task delivery. |
| 1774 | Second-surface selection answered. | `c57d5b46` records decision `0013`. The loop is documented in its own chapter section. |
| 1776-1778 | Loop design details settled and implemented. | `0f821d71` picks the annotation and rendering. `909c82a9` documents the original loop. The current book lists both the CLI flag and the config key. |
| 1785 | Forced loop corpus demonstrated. | `2129035e` records the emission coverage result and adds the dedicated matrix check. |
| 1790 | Third-surface selection answered. | `b90bdffb` records decision `0014`. `55761f9a` implements the selected combinational task. |
| 1794 | Task integration choice implemented and documented. | `7b6a5007` records the design. `55761f9a` implements the task variable and assignment shown in the third-surface chapter. |
| 1808-1810 | Ninth-surface example refresh and metric completed. | `3d944fd3` adds the metric and `715209f1` updates the examples. `1908a0d8` corrects four-state behavior and updates the ninth-surface chapter. |
| 1814-1816 | Eighth-surface metric and example refresh completed. | `58ffa1e4` adds the metric and `ee34e4c6` updates the book. |
| 1826-1828 | Sixth-surface metric and example refresh completed. | `21bc84c5` adds the metric and `ca2ffb79` updates the book examples. |
| 1836 | Cone-function delivery and related candidates accounted for. | `6125ea51` closes the cone function. `ca2ffb79` and `26bfdb3e` close the original runner-up and nested generate. Interface/modport remains deferred. |
| 1864-1866 | Ninth-surface historical refresh closed. | The metric and docs are in `3d944fd3` and `715209f1`, with the current correction in `1908a0d8`. |
| 1870-1872 | Eighth-surface refresh and earlier analyze samples accounted for. | `ee34e4c6` refreshes the eighth-surface examples and `fd8aa7c6` updates the older analyze samples. The current example versions agree with the schema constant. |
| 1874-1875 | CaseMux design delivered and CasezMux follow-up closed. | `45645334` implements the CaseMux chain. `61b8c8e2` adds the CasezMux projection and `1908a0d8` corrects first-match behavior. |
| 1876-1877 | Seventh-surface check and refresh completed. | `2fc1a16b` adds the metric and matrix check. `470699ef` updates the examples and user documentation. |
| 1883 | Wider-group design and current help correction delivered. | `87905282` records the design, `68aeea24` implements the limit of eight, and `f6c9c1a0` documents it. `.2r` corrects the retained pair wording and verifies both CLI entry points. |
| 1884-1886 | Sixth-surface refresh closed. | `21bc84c5` adds the metric. `ca2ffb79` completes the user docs and example refresh. |
| 1889 | Deferred runner-up shipped as the sixth surface. | `cae38ceb` adds the multi-output task. `ca2ffb79` documents it and `68aeea24` later widens the groups. |
| 1894 | Cone-function follow-up shipped. | `081583d7` adds the projection and `6125ea51` documents it. Multi-output tasks and nested generate shipped separately. |
| 1897 | Wider-lane follow-up shipped. | `afb57186` adds the wide part-select, and the fourth-surface chapter documents its coverage. |
| 1926 | Ninth-surface deferred examples refreshed. | `715209f1` updates the four cited historical examples, as verified at line 1301. |
| 1990 | Eighth-surface deferred examples refreshed. | `ee34e4c6` updates the example chapters after the metric in `58ffa1e4`. |
| 2033-2058 | CasezMux follow-up shipped and its selector semantics corrected. | `45645334` delivers CaseMux. `715209f1` closes the original CasezMux delivery and `1908a0d8` changes the emitted selection to preserve four-state behavior. |
| 2084-2100 | Seventh-surface docs and gate complete. | `2fc1a16b` adds the check. `470699ef` closes the documentation and refreshes the examples. |
| 2180-2213 | Wider-group follow-up delivered. | `68aeea24` widens the grouping rule and `f6c9c1a0` documents the real three-member example and group limit. |
| 2233-2278 | Sixth-surface metric and deferred examples complete. | `21bc84c5` adds the counter and `ca2ffb79` completes the example refresh. |
| 2335 | Originally deferred multi-output task shipped. | `cae38ceb` implements the projection and `ca2ffb79` closes the docs. |
| 2407-2419 | Cone-function design and original remaining options have dispositions. | `081583d7` and `6125ea51` deliver the function. `ca2ffb79` and `26bfdb3e` close tasks and nested generate. Interface/modport remains deferred. |
| 2483 | Wider-lane follow-up delivered. | `afb57186` extends the replication predicate and emitter path. The current fourth-surface section shows the part-select. |
| 2665-2767 | Original loop and its wide-lane follow-up documented. | `909c82a9` closes the original loop docs. `afb57186` adds and documents the wider form under the same knob. |
| 2887 | Single-gate function delivered, and slice-aware projection has an owner. | `15844d98` adds the first projection. `GateOp::Slice` is still excluded from that predicate. `STRUCTURED-EMISSION-EXPANSION-2.5` owns the proposed slice extension. |
| 2910 | Multi-level cone follow-up delivered. | `081583d7` implements the cone function and `6125ea51` documents it. The original annotation scope is recorded in its first-surface design. |

### Structured-emission successor review

Source `docs/tasks/STRUCTURED-EMISSION-EXPANSION-2.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 47 | Default byte stability is a standing requirement with tests. | `9bc3ed15` adds the default-off nested loop knob and keeps the snapshot coverage. The current generator explicitly gates each annotation pass at its configured positive probability. |
| 66-67 | Tenth surface picked and alternate held under a recorded boundary. | `ed19fb5c` compares both candidates. Decision `0105` and `9bc3ed15` select composite-count replication, and `.2` retains the interface case. |
| 73-79 | Implementation, metrics, docs and interaction work delivered. | `9bc3ed15` implements the surface, `f9e9b59b` adds the metric and gate, `26bfdb3e` documents it, and `124cd7a8` enrols it for the shared gate following `dd1ad82b`'s calibration. |
| 87 | Initial shape measurement corrected. | `512d0b41` distinguishes within-module nested replications from name collisions across modules. Decision `0105` preserves the old and corrected scoped figures. |
| 94 | Shared text sentinel replaced with exact metrics. | `f9e9b59b` separates the single- and two-level metrics. Containment part five's `.66b` frees space for the gate guidance and records the scoped measurements. |
| 101 | Documentation shipped and the overlap explanation was later corrected. | `26bfdb3e` introduces the nested loop chapter and guidance. The current function and task selectors also accept replication `Concat` gates. `.2ab` corrects the stale exclusivity wording. |
| 122 | Rechecked quantities corrected and concurrent test fixture repaired. | `a196d7a7` narrows the sample claims and their figures. `CI-GATE-HEALTH.10` fixes the independently observed fixture collision. |
| 127-129 | Interface and modport remain deferred. | `.2` preserves the ruling for both lanes and states what downstream acceptance would reopen it. The review uses the historical test result at its recorded scope. |
| 135-136 | Hand-kept count repair and its correction delivered. | `91c59016` derives the supported set from configuration. `a0ddb199` corrects the propagation account and preserves the measured outcomes. |
| 150 | Positional claim instrument delivered. | `36a15abe` derives order from the flat and design builders, with `24617a92` adding the doctrine and its controls. `.4f` holds the recompilation cost question. |
| 164 | Changed count-language cases addressed. | `167de185` uses the structural producer and records the three correct forms it preserves. |
| 171 | Fact cards and historical decision corrected under their edit contracts. | `ae427e79` records the corrected live card prose and an additive decision `0029` amendment. |
| 177 | Owner-requested re-audit completed. | `9683a77d` re-derives and qualifies eight earlier statements. The remaining items have `.4e` and `.4f` owners. |
| 185-206 | Restore fix completed and sibling controls repaired. | `0fd182e7` fixes this control and checks the exit trap. `CONTROL-SURFACE-HEALTH.6a` through `.6c` move the other three to isolated fixtures. |
| 219-225 | Split follow-up and numbered scope reconciled. | `f36ffef4` splits the restore work and `6b8cd73f`, `f16bf0e7` and `0fd182e7` close its leaves. The active source's `.5` keeps the separate proposed slice projection. |
| 234 | Source-edit rebuild measurement retains its owner. | `b17521b0` lands the replay instrument. `STRUCTURED-EMISSION-EXPANSION-2.4f` still owns the measurement and the hook placement decision. |
| 252-265 | Tenth-surface choice and deferred alternative recorded. | `ed19fb5c` and the `.2` ruling preserve the distinct scope of the historical interface fixtures. |
| 269 | Module-scoped recount delivered. | `512d0b41` and decision `0105` correct 2 of 3,789 to 0 of 3,789. `.2ab` attaches that correction to the original question while dating the earlier count. |
| 278 | Cross-lighting fixed at both readers. | `f9e9b59b` replaces the broad token check with the separate metric fields for each loop surface. |
| 289 | Third nested level remains a possible later pick. | `.1b` ships two levels. Decision `0134` supplies the criteria for selecting a further surface if measured value warrants it. |
| 293 | The shared replication pool is documented. | `26bfdb3e` documents the two controls together and `124cd7a8` adds co-occurrence evidence. `.2ab` corrects the overstatement about other overlaps. |
| 310-334 | Detailed evidence and corrections landed as recorded above. | `ae427e79` and `91c59016` cover the record and count changes. `a196d7a7`, `512d0b41` and `ed19fb5c` preserve the calibration, initial measurement and selection evidence at its own scope. |
| 516 | Record-layer correction completed. | `ae427e79` closes the original scoped repair. The later rebuild-cost question remains with `.4f`, as in line 234. |
| 635 | Count residuals assigned and repaired. | `91c59016` delivers the handed-off repair and `a0ddb199` corrects its explanation, as in line 136. |
| 717 | Lane choice delivered and alternate retained. | `9bc3ed15` delivers the chosen shape. `.2` preserves the alternate and its unblock condition. |

### Live-document adoption review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 112 | Policy adoption completed. | Decision `0052` records the adoption. `README.md` links the repository's `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`. |
| 127 | Extensionless bootstrap coverage resolved. | `.2` at `f91fcf97` classifies the inventory. `.cursorrules` and `.windsurfrules` have explicit registry records. |
| 134 | Read-ceiling distinction completed. | `.3` at `345263c7` added the separate read measures. The current bootstrap scopes the subject read in Tier 2. The failed control described an earlier attempted invocation. |
| 148 | Limit declaration and mode-fidelity issues resolved. | `.4a` at `0c300aaa` recorded implied density. `NEGATIVE-CONTROL-MODE-FIDELITY.1` at `22218984` fixed preserving executable modes during apply and restore. |
| 162 | Update-quantum derivation completed. | `.4b1` at `b543ad5a` introduced the derivation. The follow-up at `5c118887` records the measured ceiling and its correction. |
| 176 | Maintained-reference policy adopted. Remaining part definitions have owners. | `.4b2a` at `b86a14d5` added the class rules. The registry's three pending definitions point to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.5` and `.42`, both deferred. |
| 177 | Authority and navigation responsibilities are recorded. | `.4b2a` implemented the authority measure. The current registry carries the remaining deferred owners as in line 176. The current `--authority` check passed. |
| 184 | Historical partition pressure and stale authority tally have dispositions. | `.5b` at `5d92644e` handled the denominator. `.20` at `8947f36c` removed the stale tally. The current authority report passed for `TOOLBOX.md`. |
| 191 | Operations coverage and map partition follow-up delivered. | `.4b2c` at `3b629e1c` records the operations. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5c2` delivers the bounded map, and `.20` resolves the stale authority tally. |
| 204 | Debt-baseline registration completed. | `.5a` at `cb39d71a` pins the resulting records. The mode-control defect referenced from `.4a` was fixed by `NEGATIVE-CONTROL-MODE-FIDELITY.1`. |
| 211 | Debt coverage delivered. The card expectation remains owned. | `.5b` at `5d92644e` added the missing debt dimensions. The current report has nonzero drift and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.10` owns the expected-value correction. `.20` repaired the stale authority tally. |
| 257 | Historical measurement corrected. | `.8a2` at `9fa93691` breaks out the sources and revises `.8a`'s interpretation. |
| 262 | Corrective analysis delivered. | `.8a2` records the measured correction and includes the instrument change. |
| 264 | Corrected result acted on. | `.8b` at `e0a71bd3` retires the live ledger. `docs/archive/changes-md.md` supplies the exact source identity. |
| 271 | Retained ledger retrieval verified. | The archive descriptor and current archive check recover `CHANGES.md` from Git. |
| 299 | Closed-tree history retained. | `.10b` at `70c75b03` moves the closed rows out of the active index, with a matching archive descriptor. |
| 300 | Active frontier normalization delivered. | `.10c2` at `387200fb` establishes a single frontier per active record. |
| 306 | Closed-row recoverability check delivered. | `.10a` at `3191ca76` records the checked row set and its controls. |
| 307 | Residual tokens and scanner limit recorded. | `.10a` records the outcomes and the knowledge card `an-exact-token-residue-cannot-see-its-own-prefix` describes the lexical limit. |
| 314 | Closed-row removal and retrieval completed. | `.10b` records the terminal-status boundary. The current archive check retrieves the original index. |
| 321 | Active-row review completed. | `.10c2` records the reduction. `.10c1` and `.10c1a` cover the parser and pinned baseline. |
| 328 | Descriptor, missing-path checks and baseline control have outcomes. | `.10d` at `96080ec9` records the descriptor. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2` delivered the adopted compliance checks. `c2e0da15` pins the control baseline. |
| 335-342 | The index parser and its baseline control have separate delivered fixes. | `.10c1` at `57560d99` narrows the parser. `.10c1a` at `c2e0da15` pins the old parser and restores the control evidence. |
| 348-349 | Active rows reduced and the duplicate owner reconciled. | `.10c2` at `387200fb` established one frontier per row. `OVERFLOW-DESTINATION-INSTRUMENTATION.9` explicitly became superseded by `.10c2`. |
| 392 | Read-path warning remediation completed. | `.15` transferred to the second part's `.14`, then to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.8`, which records the delivered read-path repair. |
| 407 | Readability premise resolved and scope recorded. | `.16a` at `66c03446` records the scoped read. The capability-lane observation describes that measured snapshot. |
| 413 | The original two constraints have separate dispositions. | `.16b1` delivers the historical ID front door. `.16b2` settles the aggregate declaration. `.16b3a` executes the measured seal. |
| 423 | Complete front door delivered. | `dd341e89` implements the retained identifier lookup. The generated index and declared ownership remain checked in the commit workflow. |
| 430 | Aggregate declaration and outstanding part authority accounted for. | `.16b2` at `950eba3a` separates the aggregate from per-part debt. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.2` records the per-part target ruling. |
| 446 | Seal performed with the follow-up target ruled separately. | `.16b3a` at `b15d2425` records the seal. The successor's `.2` adopted and resolved `.16b3c` under decision `0066`. |
| 452-453 | The fixed-size date field and its enforcement delivered. | `.16b3b` at `16b3ab50` states the contract. The successor's `.3` gates the previous and proposed field sizes. The live tip comparison passed. |
| 480 | Work-unit filename case remains owned. | `.18` transferred through the later parts to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.6`, which remains deferred. The old measurement describes the class at registration. |
| 487 | Collection classifications and navigation dispositions delivered. | The successor's `.4a` and `.4b2` classify decisions and knowledge. Its `.4c` records the evidence collection navigation treatment. |
| 495 | Commit authority tally replaced by a resolution check. | `.20` at `8947f36c` adds the resolution assertion and removes the drifting count. The current authority report passes. |
| 500-501 | Bounded map and root view delivered. | The successor's `.5c2` delivers the map partition and updates its consumers. The current mdBook describes the bounded shards and root. |
| 535 | Generated digest width debt superseded. | `ARTIFACT-CLEANUP.3` removed the generated reports from Git and preserved their recipes. The fifth part's `.9` records the supersession. |
| 571 | Frontier ambiguity repaired. | `.26` at `c1f68b06` checks the single next-row contract. The current frontier check validates the repository. |
| 580 | Seal result retained as historical evidence. | `.16b3a` records the measured first seal. Its predecessor and successor links remain resolvable. |
| 582 | Frontier conflict repair delivered. | `c1f68b06` checks the single selectable next row and records which conventions remain supported. |
| 585 | One-value date rule delivered, with enforcement in the successor. | `16b3ab50` establishes the fixed-size field contract. `2763e617` adds its change-scoped check and verification. |
| 591 | Active index row repair delivered. | `387200fb` reduces the frontier cells and documents their row contract. `f2c2617e` later preserves the priority order while removing duplicate columns. |
| 594 | Closed rows retained and the deferred row excluded from the seal. | `70c75b03` records the split and adds the archive descriptor. Current retrieval recovers the historical file. The overflow metadata hold still applies. |
| 596 | Commit-derived aggregate authority delivered. | `b86a14d5` implements it. `8947f36c` adds direct resolution and removes the hand-kept totals. Current `--authority` passes. |
| 600 | Stale authority tally replaced by its direct check. | `8947f36c` resolves the commit id against task definitions. The current report derives its counts. |
| 606 | Closed-row comparison and retention completed. | `3191ca76` records the token analysis with its stated limits. `70c75b03` executes the seal and declares the version locator. |
| 623 | Navigation follow-up retains its owner. | `.17` transfers through the successor parts to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.5`. |
| 624 | Filename case retains its owner. | `.18` transfers to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.6`, as in line 480. |
| 640 | Resolution rule applied to the three collection decisions. | `0058` establishes the rule. `0068` rules on the unspent archive operation, and the second part's `.4a`, `.4b2` and `.4c` deliver the three reference classes. |
| 659 | Aggregate authority includes id resolution. | `b86a14d5` implements derivation. `8947f36c` closes the older shape-only limitation in the authority report. |
| 706 | Diagnostic and enforcement paths delivered. | `97bb4702` implements the ceiling check and `c2c8cc81` registers it in the driver. `--debt` still reports the measurements and their declaration health. |
| 895 | Retirement complete. | Decision `0053` and the current `docs/archive/changes-md.md` descriptor preserve the version locator. |
| 898 | Ledger overlap measured and ruled on. | `75c3f449` and decision `0090` record the measurement and choose partitioning. The remaining execution is deferred in `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.39`. |
| 900 | Registry format chosen and checked. | The JSON registry is live. Decision `0081` and `.7a` in part two record the control-plane schema and executable validation. |
| 903 | Projection claim holds after later collection reclassification. | The map is regenerated from canonical cards and decisions. `593efd4e` reclassifies the knowledge collection as a maintained reference. |
| 908 | Archive catalogue check delivered at `.2m`. | Removing only the `task-tree-index-closed-rows.md` row previously left all 15 checks green. The new parity pair names the missing filename for the same change, and the retrieval check still recovers both descriptors. |
| 921 | Ledger role and treatment settled, with execution owned. | Decision `0090` rules on containment for the rolling ledger. The registry still records that class, and the deferred execution remains with part five's `.39`. |
| 941-945 | Date-field change delivered and enforced. | `16b3ab50` preserves the motivating measurements and `2763e617` adds the change-scoped check. The current tip check passed. The counts describe their original corpus. |
| 952-953 | Frontier conflicts and duplicate ordered rows repaired. | `c1f68b06` records the affected rows and keeps their richer completion records. The current frontier and index agreement checks pass. |
| 958-959 | Duplicate link labels removed with the corrected counts. | `4e534266` records the before-and-after values and keeps the original targets. |
| 963 | Historical index overage repaired. | `b15d2425` records the shortened citation and the measured result under the same ceiling. |
| 971 | Aggregate declaration delivered. | `950eba3a` separates the aggregate from per-part debt. The successor's `.2` records the per-part ruling. |
| 976-977 | Lookup prerequisite and both limits resolved. | `dd341e89` introduces the identifier front door. Current lookup generation checks the root plus 69 shards. `950eba3a` and `b15d2425` settle the declaration and execute the seal. |
| 978 | Authority tally repair delivered. | `8947f36c` replaces the stale tallies with a direct resolution check, as in line 659. |
| 979 | Transition debt and claim correction have dispositions. | `5d92644e` establishes the coverage. Part three's `.11b` executes the roadmap change. Part five's `.7`, `.8` and `.10` retain the deferred decisions, knowledge and claim work, and `.9` records the evidence supersession. |
| 980 | Operations and their follow-ups have owners. | `3b629e1c` records the operations and archive contract checks. The map followed in part two's `.5c2`, and part five's `.39` retains the deferred ledger work. |
| 981-982 | Declarations delivered and later classification recorded. | `25b6ef12` and `b86a14d5` deliver the two inventory modes. The current partition report passed. The successor's `.4a`, `.4b2` and `.4c` settle the collection classifications. Part five's `.5`, `.6` and `.42` retain the outstanding navigation and filename cases. |
| 983 | Readability premise resolved and proposal superseded. | `66c03446` records the scoped read. `db7af1ea` supersedes the earlier candidate `CAPABILITY-BREADTH-EXPANSION.1` with the evaluated scope. |
| 989-991 | Closed-row comparison, parser repair and seal delivered. | `3191ca76`, `57560d99` and `70c75b03` supply the source records. Both archive descriptors retrieve successfully, and `.2m` covers the catalogue gap. |
| 993 | Update quantum adopted with its correction. | `b543ad5a` adds derivation and `5c118887` corrects the ceiling record, as in line 162. |
| 995-996 | Read-axis distinction and classification delivered. | `345263c7` distinguishes the read measures and `f91fcf97` classifies the two extensionless bootstrap files along with the Markdown inventory. |
| 998-999 | Corrected measurement and ledger retirement delivered. | `9fa93691` redoes the measurement and `e0a71bd3` retires the live ledger. The archive identity check still retrieves the original. |

### Second containment part review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 25 | Registration headroom restored and priority order retained. | `f2c2617e` and the amendment to decision `0069` keep `Tree` and `Current frontier` after verifying that the word comparison could not account for row order. The current task index agreement check covers the derived frontier. |
| 136 | Deferred frontier row and adoption completed. | `bcd489c3` performs the first rollover and adoption. `fd875535` records the resulting bound and workflow, and `d481b34b` verifies the window check. |
| 168-169 | Decision-register migration delivered. Per-part debt retains an owner. | `ade03451` classifies the collection and records the changed checks. The current authority report passes for decisions. The debt passes from `.18` through the intervening parts to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.7`. |
| 177 | Whole-index condition resolved. Broader predicate work has an owner. | `084c2864` removes the catalogue and bounds the root file. `593efd4e` completes the collection migration. Decision `0077` has its additive correction at `653f3f4c`. The predicates from `.33` remain deferred under `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.16`. |
| 190-191 | Knowledge collection migrated and recursive navigation recorded. | `24ed6fe4` measures the trie and `593efd4e` completes the migration. `.37` and decision `0079` settle how to report recursive depth, which the current authority report derives from the files. The per-card debt remains deferred in `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.8`. |
| 198 | Evidence navigation delivered and historical line debt superseded. | `b32e29fb` adds the rule-based front door. `21cc6c48` replaces the generated digests with authored closure records. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.9` records the supersession. |
| 212 | Both bounded-map obligations and catalogue review completed. | `0d446125` removes repeated commands. `1d688f00` implements the shard set and `084c2864` removes the duplicate catalogue. |
| 227 | Sharding ruling implemented and the catalogue handled separately. | `32c0385c` records the design. `1d688f00` implements it. `084c2864` bounds the complete root file. The earlier model's header exclusion is historical measurement scope. |
| 234 | Shards are bounded. The wide-index case and count claims retain owners. | The live operations check accounts for both the root and shard set. Part five's `.15` owns the extra-wide index case. Its `.12` owns moving claims; the old authority tally has been replaced by a derived count. |
| 241-242 | Duplicate catalogue reviewed and removed by rule. | `6a86abf4` identifies the retained source pointer. `01315b15` makes the ruling in decision `0078`. `084c2864` executes it with the gate. |
| 249 | Catalogue ruling executed and unrelated conditions assigned. | `084c2864` implements exact-file precedence and the execution checks. `d64ff66a` corrects the earlier floor verdict. Part five's `.19` and `.12` still own the predicate and moving-claim follow-ups. |
| 256 | Catalogue removal completed, and subsequent classification landed. | `084c2864` removes the duplicate and retires its measurement. `593efd4e` completes the classification. Part five's `.16` retains the generic bound and completeness follow-up. |
| 271 | Task-index design and delivery split completed. | `9ea030d9` settles the layout and `742252e8` delivers it. `8ec2c7fc` corrects the measurements from the registration. The compliance checker landed separately. |
| 277-278 | Index layout ruling carried through to the delivered trie. | Decision `0080` at `9ea030d9` measures the boundary and records the scope. `742252e8` implements the trie and both index checks. |
| 285-286 | Index generation and page classification delivered. Route-depth aggregation retains its owner. | `9c44e94b` distinguishes member-bearing pages. `742252e8` delivers the bounded shards and controls. The aggregation from `.38` transfers to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.20`. |
| 300 | Bounded identifier shards and their checks delivered. | `742252e8` delivers the generator and parity check. The current generator check reproduces the root and all 69 shards. The book documents the lookup and stale-shard checks. |
| 315 | Registry control plane and driver delivered. Remaining record-size debt is owned. | `3591653f` supplies the control-plane checker and `c2c8cc81` registers it. The record-size work from `.41` transfers to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.22`. The scratch migration is recorded as completed in the original verification. |
| 458 | Historical malformed table rows and the live format check have dispositions. | `ead7c046` repairs the recoverable rows and adds distinct loss controls. The current table check keeps the pinned historical rows and runs in the doctrine driver. |
| 476 | Live index agreement delivered. The sealed heading issue retains its owner. | `c15bc008` adds `index_frontier_agreement.py`. The duplicate-heading follow-up transfers from `.31` to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.13`. |
| 484-486 | Lane census delivered and its follow-up assigned. | `5e15c748` implements the census and `814e1823` corrects the historical report. `db7af1ea` supersedes the old capability candidate. The remaining registration work transfers to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.14`. |
| 494 | Registration follow-up retains its deferred owner. | `.32` transfers to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.14`. The historical scope and the need to remeasure before selecting work are recorded in the predecessor. |
| 551 | Wide-index treatment remains deferred. | `.5b3` transfers to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.15`. The registered check still enforces the bound over emitted files. |
| 594 | Knowledge collection migration and depth treatment delivered. | `593efd4e` executes the migration and decision `0079` settles recursive depth. The current authority report lists the collection. |
| 600 | Registration headroom repaired and priority order retained. | `f2c2617e` and the amendment to `0069` give the result, as at line 25. |
| 603 | Map shards delivered and the wide-index case assigned. | `1d688f00` implements the shards, `084c2864` removes the catalogue, and `593efd4e` completes the collection migration. Part five's `.15` retains the open width question. |
| 634 | Lane census and follow-up accounted for. | The instrument and historical correction are at `5e15c748` and `814e1823`. Part five's `.14` still owns the follow-up. |
| 648 | Historical frontier snapshot. | `593efd4e` completed `.4b`'s migration after `084c2864` met its condition. The measured depth ruling is recorded separately in `0079`. |
| 686 | Frontier row moved as part of the rollover. | `bcd489c3` performs the adoption and row move. `d481b34b` verifies the window check. |
| 874 | Ownership transfer completed. Reconfirmation is part of each adopted task. | `bcd489c3` records the transfer and resulting declared leaves. The open question states the boundary of that transfer, and each adopted acceptance carries its own remeasurement step. |

### Third containment part review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 97 | Compliance checks delivered and original failures dispositioned. | `97bb4702` adds the checks, `87b7df7a` and `8f4a1b3b` address the width and aggregate breaches, and `0c82c721` repairs the two live debt owners. `9ec050cb` settles the ratchet before `c2c8cc81` registers the check. Deferred control maintenance retains part five's `.12`. |
| 104 | Driver registration and follow-up restore repair delivered. | `c2c8cc81` executes registered checks directly and records its corrected probe count. `22218984` fixes restoring executable modes. The registry record reduction and sweep registration remain deferred in part five's `.22` and `.37`. |
| 112 | Ledger split has current owners. | `75c3f449` rules on partitioning. `79ae5fc7` delivers the index. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.39` owns the rest of the execution. |
| 120-121 | Evidence and ruling delivered. | `75c3f449` measures overlap and records the corrected claims alongside decision `0090`. `d1e402da` records the part boundaries under decision `0091`. Execution is owned as at line 112. |
| 136 | Bounded ledger index and its controls delivered. | `fadc9e93` shares the shard planner, `79ae5fc7` emits the index, and `b3aed21e` adds its remaining controls. The current generator check reproduces the index and shards. |
| 188 | Bootstrap width and warning handled in their two slices. | `87b7df7a` lifts the long procedure from the table. `0f00f9a3` updates the warning treatment and registry ownership. |
| 202 | Mandatory-read reduction and warning follow-ups accounted for. | `0f00f9a3` executes decision `0087`. `369701a6` fixes the quantum and ceiling derivation. The separate Unicode issue remains deferred in part five's `.34`. |
| 224 | Roadmap analysis split carried through to execution. | `7a60e563` delivers the proof and ruling. `8f4a1b3b` executes it. |
| 230-231 | Roadmap evidence and ruling delivered. | `7a60e563` records the probe and decision `0082`. Part five's `.24` owns the question about the seven non-phase sections. |
| 237-238 | Roadmap reduction delivered and further treatment assigned. | `8f4a1b3b` executes the ruling and re-pins the baseline downward. The outstanding questions are deferred in part five's `.24` and `.25`. |
| 273 | Owners corrected and final original breach settled. | `0c82c721` corrects the two owners. `9ec050cb` discharges the remaining ratchet interpretation before registration. The current doctrine driver passes. |
| 365 | Non-phase Roadmap sections retain an owner. | The question transfers from `.30` to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.24`. The prior closed-phase ruling maintains its separate scope. |
| 383 | Check-identity question retains an owner. | The original measured near miss and its correction are retained in this record and `e1bb3191`. The ruling transfers from `.36` to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.26`. |
| 402 | Controls repaired and remaining registry interpretation settled. | `40cf21f9` derives current carriers and runs the two control sets. `9ec050cb` resolves the separately owned ratchet issue. |
| 436 | Claim-verification treatment ruled. | `bd66f440` records the limit on prose enforcement and delivers a diagnostic. The book explains the publishing contract. `71ed34d7` later repairs the diagnostic's controls. |
| 447 | Challenged findings corrected. | `a2f2456a` re-runs the findings and corrects the sealing citation, key-growth claim, hosted check scope and interpretation of the update quantum. |
| 456 | README inventory reduction delivered. Remaining routing question remains owned. | `962ca61c` routes material to its existing homes and `5b03ad16` applies the downward re-pin. The duplicate routing description transfers to part five's deferred `.28`. |
| 464-465 | Task front-door rules retained and the duplicate wording reduced. | `7cd96b47` performs the measured reduction and records the retained rules. `7870e47c` follows through on the transition debt. The routing follow-up has the owner named at line 456. |
| 525 | Health-target rule settled and follow-ups assigned. | `853ba4d5` records decision `0086`. Applying the structural correction remains deferred in part five's `.31`. The shard fragmentation question remains deferred in `.32`. |
| 533 | Shard fragmentation retains a deferred owner. | The question transfers from `.51` to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.32`. The current shard bound is still checked. |
| 569 | Closed-phase part target question retains a deferred owner. | The question transfers from `.31` to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.25`. The prior reduction remains delivered as at lines 237–238. |
| 581 | Compliance-verdict measurement made available through the normal tool. | `94ce74e2` adds the diagnostic and records why the prose gate was declined. `369701a6` and `f947dda8` handle the related bootstrap quantum and width issues. |
| 603-604 | Ledger accumulator boundaries ruled. Execution remains owned. | `d1e402da` records decision `0091` and the existing subheadings used as parts. The remaining rolling-ledger work stays deferred in `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.39`. |
| 613 | Published claim corrections complete. | `0a4fa1e2` records the re-derived evidence and corrects the naming and derivation claims. The delegation test it examines is delivered by `5176f6dd`. |
| 645 | Task-part pressure question retains an owner. | The question transfers from `.29` to deferred `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.23`. The corrected basis remains identified in the sealed source. |
| 673 | Delegated declarations now run. Broader follow-ups retain owners. | `5176f6dd` runs the inventory checks through the containment gate. The current authority report passes. Part five's `.33` owns estimator refresh, and `.36` owns the prose-to-dispatch claim. |
| 691 | Created-fixture claim controls repaired. | `71ed34d7` isolates the test corpus. The current claim checker passes seven focused controls. The general inquiry about scheduling the wider control sweep remains deferred in part five's `.37`. |
| 699 | Control-sweep scheduling retains a deferred owner. | The choice transfers from `.63` to `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.37`, with the existing cost and determinism requirements. |

### Fourth containment part review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 86 | Fourth seal executed and the predecessor's links preserved. | `e10d8232` records the measured rollover and successor pointers. The current part's source is unchanged from the baseline. |
| 103 | The classification was already present and the remaining work has dispositions. | `360b5171` measures the part units. `edaf62ac` and `f9d9122d` deliver navigation and part declarations. Part five's `.5` and `.42` retain the two remaining classes of work. |
| 110 | Routing assessment delivered and its findings owned. | `3196c63d` records the routing and read-path checks. Part five's `.55` and `.58` retain the extractor and the Toolbox read limit. Part four's `.63b` moves the Toolbox members and part five's `.56` holds their size debt. |
| 371-377 | Successor owners checked and the unowned index work assigned. | `9e99fcf4` adds the sealed-owner check. The current containment check passes. The index reduction remains deferred at part five's `.41`. |
| 385 | Resume-pointer section limits delivered. | `c07edf22` records the reduction. `53e98f30` adds the growth and field-content checks. Current memory-architecture checks pass. |
| 406 | Rank and historical byte figures corrected. | `1c9d50dd` records the corrected measurements. Part five's `.42` retains the separate raw-versus-masked measure question. |
| 413 | Resume-pointer routing and ratchet delivered, and verification repaired. | `53e98f30` and decision `0094` record the change. `a4b8021e` fixes measurement-derived check inputs. The current memory-architecture check passes. |
| 426 | Correction to the explanation remains owned. | `5664a195` gives the measured parent-name accounting. Part five's `.45` owns correction of the historical wording. |
| 454 | Status vocabulary issue remains owned. | `573e5cec` expands the parser check to row-less nodes. The separate historical vocabulary ruling remains deferred at part five's `.49`. |
| 472-479 | Selector delivered, with follow-ups retained. | `5664a195` adds the nested selector and `bd58da18` isolates the debt dimensions. All 13 current selector controls pass. Part five's `.39`, `.45` and `.46` retain the outstanding ledger, explanation and catalogue work. |
| 493-494 | Dependency discharged and navigation precondition applied. | `bd58da18` records decision `0095`; `edaf62ac` resolves the user guide case. Part five's `.5`, `.42` and `.49` retain navigation, measurement and status work for the other cases. |
| 507-508 | Empty sample treatment delivered and the published figures corrected. | `2d8643fe` records decision `0097`; `e972d6a5` records the three corrections. The current quantum probe passes 12 controls. Part five's `.51` and `.52` retain the line debt and error-class follow-ups. |
| 523 | The per-surface measurement unit is implemented. | `9c282ee5` delivers the selector-aware measurement. Probe rows S6 through S8 verify the live subject and the declared selector. Part five's `.40` retains the separate ceiling-derivation case. |
| 530 | Seven declarations delivered, with unminted cases and corrections owned. | `f9d9122d` records the mint and refusal. Part five's `.5`, `.42`, `.48`, `.53` and `.54` retain navigation, measurement, stale control, class target and comment correction work. |
| 551 | User guide navigation repaired. | `edaf62ac` delivers the heading reduction. Part five's `.5` retains the two unresolved navigation cases under decision `0095`. |

### Fifth containment part review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 37 | The remaining mandate has owners in this part. | `.1` records the adoption and `.65` establishes the deferral and its condition. |
| 528 | Owner-directed scope completed. | `.67` at `9d475a07` adds the task-index registry entry. Its authority and the cap are recorded separately. |
| 549 | Section-growth question remains deferred. | `.68` declares the two unmet dimensions and the predicate that would justify reopening. |
| 557 | Binding-axis report delivered and milestone declined. | `.69` at `edd3d47a` added the report. The live `--binding-axis` invocation still reports the axes without adding a limit. |
| 563 | Deferral rule preserved. | Decision `0104` and `.65` define the cap and the condition for resuming a deferred leaf. |
| 564 | Cap applied to the declared task roster. | `.65` at `13fab725` records the disposition. The remaining declared owners in lines 637–698 are verified below. |
| 583 | Guide reduction delivered. The re-pin question remains deferred. | `.66b` completed the reduction and `.35` retains the re-pin decision. |
| 584 | Guide reduction and its supporting record delivered. | `b1a90e5e` reduces the guide and preserves the evidence in the book. `.35` remains deferred. |
| 596 | The exceptional reopening closed. | `.66a` measured the issue and `.66b` delivered the reduction. The reopening rule remains under decision `0104`. |
| 608 | Deferred work retains its identifiers. | `.65` and decision `0104` retain the owners and resumption condition. |
| 630 | Section-growth follow-up remains deferred. | The frontier refers to `.68`, as in line 549. |
| 632 | Guide reduction completed. | `.66b` at `b1a90e5e` records the byte reduction and the retained evidence. |
| 633 | Historical pressure note has a measured resolution. | `.66a` and `.66b` measure and resolve the guide block. Their records retain the correction to the preliminary figures. |
| 635 | Deferral decision applied. | `.65` records the completed cap action and the criterion to reopen. |
| 636 | Read-path warning treatment recorded. | `.2` records the warning boundary and decision `0103` gives the registration condition. |
| 637-698 | The 61 deferred frontier candidates retain their owners. | Each candidate names a distinct leaf declared deferred in this part. Line 643 belongs to the superseded `.9` row and is outside the census. |

### Command verification review

Source `docs/tasks/REVERIFY-EXECUTABILITY.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 63 | Command pointer and its control repaired. | `0d3beaca` corrects decision `0051`'s published command and moves the stale census control to constructed inputs. Decision `0117` later settles the execution procedure. |
| 70 | Moving-value annotations given a durable rule. | `b00199cc` records dated observations and the ruling in decision `0114`. The remaining annotations were handled in `.5a` through `.5c`. |
| 81 | Both defects found by the historical execution sample repaired. | `3270c551` fixes the quoted-field reader and `4afcf1b5` fixes the tool prerequisite and reproducer. The unrun fields define the scope of the historical measurement. |
| 87-88 | Whole-corpus gate declined and staged-card verification adopted. | `77b97565` records decision `0117`, implements `--changed`, and adds the commit checklist step. The earlier diagnoses already landed as at line 81. |
| 95 | Quoted-field parser repaired with documented scope. | `3270c551` fixes outer quote handling and re-runs the affected fields. It preserves the literal shell content and the separate field-format ruling. |
| 101 | Tool prerequisite and command repaired. | `4afcf1b5` adds the prerequisite and makes the evidence command produce its own required input. The static check remains diagnostic under decision `0117`. |
| 114 | Escaped and prose cases have separate completed owners. | `882414ac` repairs the escapes. `32cf2da4` and `10edda58` repair the seven prose-field cases. |
| 121 | Escaped fields and their additional command issues repaired. | `882414ac` records all six re-runs and their distinct fixes. The seven prose cases shipped separately as at line 114. |
| 170 | Expectation census corrected before editing the remaining cards. | `71dc2a94` fixes the predicate and its controls. `1ed08c47` and `a4b8021e` finish the resulting list. |
| 177 | Dated annotations corrected and the remaining execution case handled separately. | `1ed08c47` updates the seven records. Its historical test excludes the write leg, and `3b43dcf8` later updates and re-runs the a-clean-residual field. |
| 184 | Moving-value repairs completed and comment handling fixed separately. | `a4b8021e` removes the last two moving expectations. The later `.6` batches repair the inactive command legs. |
| 196 | Comment census predicates corrected. | `11b9c891` implements the resolved referent check. `57360955` closes later refinements to detecting first-stage logging. The current census self-test passes. |
| 202 | Fully inactive command fields repaired. | `b73643c5` moves both runnable programs before their annotations and records their subsidiary command fixes. |
| 215 | Dedicated runner delivered and remaining failures assigned to repairs. | `9ad65937` adds the testable runner. `3b43dcf8` repairs the quoted backtick case and other first-batch failures. `77b97565` adds the staged-card entry point. |
| 222 | First command-region batch completed. | `3b43dcf8` records all 13 re-runs, including corrections for additional command failures. The remaining prose references are explained in the record. |
| 229 | Second command-region batch completed. | `ede62e94` records the 18 re-runs and the corrected rule and expectation claims. The residual prose cases are recorded separately. |
| 236 | Third command-region batch and later escape review completed. | `25b24014` records the command corrections. `f659c802` and `56cc2c25` handle the later escape review and correction. The concurrent control observation passed in isolation and the current sweep contract uses a quiescent tree. |
| 242-243 | Final command-region batch completed. | `723885a8` records 18 repairs and the remaining prose-only results. The current inert-leg control still distinguishes comments, real continuations and quoted characters. |
| 250 | Doubled escape issue repaired, with a corrected baseline. | `f659c802` repairs the fields and `56cc2c25` corrects the count and scoped diagnosis. All eight current escape controls pass. |
| 263-264 | Bare arrow and the two hidden command issues repaired. | `0507295a` moves prose into its comment region, fixes the malformed option and dates the moving expectation. All six current arrow controls pass. |
| 271 | Inert-leg false matches measured and the token boundary fixed. | `ff94b0bc` repairs the keyword token and explains the surviving prose hits. All 16 current inert-leg controls pass. |
| 292 | Shell comment-region rule fixed in both consumers. | `2c7e8460` shares the quote-aware producer. The current inert-leg self-test checks both a quoted hash and a real comment. |
| 311 | Measurement complete and execution model ruled. | `0737dbf0` records the cost and eligibility limits of the sample. `77b97565` adopts staged-card verification with the shared-reader sweep trigger. |
| 317 | Format repairs complete and the execution question settled. | `3270c551` fixes the later outer-quote reader regression. Decision `0117` settles which commands run and when. |
| 535 | Commit tallies in prose handled by the measured-basis rule. | Decision `0130` requires a concrete basis for prose claims and records the measured reasons for declining a prose gate. |
| 573 | Published escaping and command pointer repaired. | `0d3beaca` repairs both issues, as in line 63. |
| 596 | Control fixture made independent of the repaired live card. | `0d3beaca` moves the behavior check to a constructed case. |
| 633 | Expectation predicate and repairs completed. | `71dc2a94` corrects the selection, and `1ed08c47` delivers the scoped annotations. |
| 650 | Scoped verification and follow-ups completed. | `1ed08c47` records the five inspected checks. `3b43dcf8` repairs and runs the previously skipped write leg. The dated inversion claim is corrected in decision `0093`. |
| 767 | Reproduced dropped heading and repaired at `.2z`. | The current table check exits 0 for a two-column row ending in a pipe followed by `## Changelog`. The pinned book renderer drops the heading there and renders it when moved to its own line. The old check compared separators. `.2z` compares cells and rejects the extra one. |
| 782 | Historical execution question resolved within the chosen scope. | `0737dbf0` runs the eligible sample. Decision `0117` owns the current staged-card contract and documents the full-corpus limits. |
| 785 | Prose-tally gate explicitly declined. | Decision `0130` records rejected predicates and assigns authors the measured-basis check, as in line 535. |
| 790 | Historical execution assurance has an accepted limit. | Decision `0117` section (d) defines the time gap and requires a consumer sweep when the shared reader changes. The question names no particular verification with unsupported evidence. |
| 794 | Stale duplicate removed from the live declaration's explanation. | The `docs/decisions/` navigation record now explains how `index_entries` is re-derived, with the old count explicitly tied to its historical revision. `01315b15` replaces the stale duplicate with the derivation explanation. |

### CI gate review

Source `docs/tasks/CI-GATE-HEALTH.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 54 | Workflow parse repair delivered. | `0bfe6bbd` quotes the command and `816e25c5` adds parser coverage. The current workflow check passes for all five files, and the Action self-test still has scoped triggers. |
| 90 | Test-profile and timeout repairs delivered. | `8928e055` changes the test optimization profile and records the runtime comparison. `Cargo.toml` still sets optimization in the test profile and CI uses a 30-minute timeout. |
| 96-97 | First live verification routed through the later hosted runs. | `4539ad85` records the visibility limit and the shallow checkout cause. `e960ce47` verifies the history-dependent step, and `4b93b397` records the subsequent successful CI run. |
| 104 | Full-history checkout and its hosted confirmation delivered. | `d51a282f` sets checkout depth zero and `e960ce47` records the next run. The current CI workflow uses that depth. |
| 123-124 | Post-push history and lockfile confirmation delivered. | `e960ce47` records the check and the downstream lint result. `de0bef73` provides the tracked lockfile. `4b93b397` records the later successful CI run. |
| 131 | Workflow parser check delivered and installed. | `816e25c5` registers the check. The current five-file parse passes. |
| 145 | Push follow-through is part of the current commit workflow. | `9c1fb5ae` and `9806c5b2` establish the step. `cfeea099` provides `scripts/ci_verdict.sh`, which `COMMIT.md` now calls after a push. |
| 153 | Known process fixture collisions addressed in their delivery revisions. | `fd9bdec7` and `b3274b74` isolate fixtures. The current process scratch resolver takes a label and stays under the workspace sandbox root. |
| 160 | Shared-path policy and diagnostic disposition recorded. | `43a532f5` documents the current resolver contract and retains the census as a diagnostic. Its decision covers the intentional shared paths. |
| 167 | Process-scoped dump naming delivered and followed through. | `db7b7759` introduces process-scoped names while preserving content-addressed IDs. `834d2804` later resolves the dump-hook directory parity. |
| 174 | Scratch sweep behavior and its scope settled. | `ca155eae` delivers the cleanup treatment, and `763f77fc` executes the recoverability checks for older scratch. |
| 179-181 | Limited cleanup completed and retained evidence kept under current ownership rules. | `763f77fc` records deletion only after proof and retains the ambiguous corpora. `ARTIFACT-CLEANUP.1` owns recurring cleanup and `2351651c` enforces protected scratch and evidence boundaries. No new deletion is inferred from the historic figures. |
| 188 | Pinned-toolchain repairs and hosted review completed. | `42843170` and `603f7b31` address the reported issues. `4b93b397` verifies the next run, and `8e807497` makes the local lint check read the CI pin. The next toolchain upgrade remains deferred under `.27`. |
| 194-195 | Hosted CI confirmation completed for its named run. | `4b93b397` records the success and identifies which separate workflows were outside that run. The current post-push reader is documented in `COMMIT.md`. |

### Trust-hardening review

Source `docs/tasks/TRUST-HARDENING.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 39 | Release tracing restored. | `b151bd16` restores tracing at every level. The current release binary produced the same seed-1 RTL across five settings and emitted successively more trace lines from low through debug. The book documents the levels in Knobs and Architecture. |
| 111 | Version drift check delivered. | `e2c95c8c` adds the version-only check. The current case-qualifier command exits 1 and identifies the recorded and installed versions as expected for drift. The book explains the scope. |
| 117 | Broader downstream verification remains owned. | `TRUST-HARDENING.6` explicitly defers the revalidation to the planned downstream gate run. The focused version comparison leaves that evidence pending. |
| 169 | Opt-in netlist comparison delivered. | `a20d1ed3` introduces the column and shared verifier. The release build help and the book describe the cycle bound from reset, both synthesis plans and the opt-in behavior. |
| 257 | Settled-pass IR checks delivered. | `bf695842` adds the test-build boundary instrumentation. The recorded scope is 40 boundaries across the sampled flat and hierarchical builds. |
| 288-295 | Compaction checks and touching-boundary regression delivered. | `1f8546bd` records the scoped campaign, and `4f547a88` adds the actual comparison regression. Both changes point to their committed tests. |
| 301 | External tool selector discrepancy remains owned. | `TRUST-HARDENING.12c` defers the retest until a future version is considered. The original campaign uses exact candidate names. |
| 366 | Matrix acceptance coverage delivered. | `457d0f47` adds counts for completed, incomplete and absent tool observations. Its historical one-seed scope is explicit. |
| 372 | Prior standalone census preservation remains owned. | `TRUST-HARDENING.13c4` records the fixed-directory issue and the requirements for preserving existing reports. The audit used read-only evidence. |
| 380 | Bounded local campaign and saved-verdict reader delivered. | `bd71b3a8` adds both entry points. The existing saved verdict for UTC December 6 reads `clean` through `--status`. |
| 399 | Both macOS packaging configurations are committed. | `5309f451` changes the runner labels and archive options. The local package and digest checks are recorded, and the claim is scoped to the local replay. |
| 426-427 | Action profile input wired to the CLI. | `460aa1ff` fixes the action and adds the argument check. All 10 current Action tests pass with their contained fixtures. |
| 434 | The synthesizability and structural-rules descriptions were corrected. | `94bb0072` updates the relevant book chapters for procedural blocks, memory declarations and sequential shapes. The current book describes procedural muxes and tasks, including the later group-size clarification in `.2r`. |

### Unused-signal-bits review

Source `docs/tasks/UNUSED-BITS-OF-SIGNAL.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 86 | Retired branch disposition and separate-clone custody recorded. | `adb07e5a` preserves the analysis, and `31f9fe3e` removes the stale local registrations. Decisions `0118` and `0041` record the off-volume clone's owner custody. |
| 107 | Source-selection decision implemented and measured. | `37f016bb` records `0131`. `7d87470d` delivers and re-measures the real knob, and `24735d84` delivers the scoped gate. |
| 113-114 | Default-off slice source selection delivered in both builders. | `7d87470d` implements the shared selector. Both call sites remain in `src/gen/cone.rs`, and the focused pipeline test verifies absence of rolls at zero, source reuse and repeatability. The book states the measurement's scope and remaining cases. |
| 135 | Construction-time decision strategy ruled and implemented. | `113b5ec6` records decision `0122`, and `740467ae` delivers the shared builder change. `eac7cacc` shares the emission fold condition with metrics. |
| 146-147 | The operand rule, shared call path and generation controls delivered. | `740467ae` adds the default-off knob for the three structured operations. Both focused end-to-end fold and default checks pass. The later per-module repair remains in the same documented scope. |
| 152-154 | Two cleanup causes measured and post-construction treatment delivered. | `4c64ce18` corrects the attribution and `723a4b50` records the census and decision `0124`. `86163eb5` applies the treatment. All nine current census controls pass. |
| 161-162 | Post-construction repair delivered and checked. | `86163eb5` puts the repair before compaction and after the proof passes. Current pipeline checks verify elimination on the sampled build and no combinational cycle. `c8205434` handles the later combination with no same-width leaf. |
| 168-169 | Formatting failure repaired and its enforcement owner recorded. | `8086b55f` contains the formatting correction. `c212324b` records the existing asymmetry between source hygiene and commit gates. |
| 176 | Historical producer results and corrected recheck paths preserved. | `5d1169cb` records the re-run. `fa5d5618` fixes the admissibility check at the reader. The cited cadence and counts describe the original date. |
| 182 | Cause and retired builder claims reconciled. | `4c64ce18` records two sufficient cleanup causes. `TRUST-HARDENING.19c` later removes the retired Rust builder while retaining the strategy alias. |
| 187-189 | Shared emitter counter delivered. | `eac7cacc` derives the count through the emitter's fold condition. The focused count comparison passed in the current pipeline binary. |
| 195-203 | The then-planned measurement and gate were delivered. | `01085956` records the 40-seed result at 43,436 declared signals. `bdacbc86` separately re-measures 43,437 and updates the book. Decision `0131` records the later value. Both runs measured 284 `UNUSEDSIGNAL` warnings at the raised setting. `35ab4320` delivers the gate. |
| 209 | Gate delivered with measured failure and success. | `35ab4320` records the scenario floor and tool checks. The current matrix still exposes the decision-operand gate. |
| 215-216 | Remaining combinational-only fold repaired. | `c8205434` adds the existing-node fallback with a fan-in walk. Current pipeline checks verify the operand and cycle behavior. |
| 228 | Unread flop attribution completed. | `ee82e6bb` records 16 of 16 whose reader is folded away. The current attribution self-test passes 31 rows, including the flop-to-declaration join. |
| 249 | Original comparison retains its corpus scope. | `723a4b50` records the 40-module treatment before the repair. `c8205434` gives the third cause in a different, combinational-only configuration. |

### Workflow audit review

Source `docs/tasks/UNGATED-PRACTICE-AUDIT.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 108-110 | Command exit preservation and the guard verdict reader delivered. | `c0764a34` records the pipeline failures, hook and verdict check. The current command-shape probe passes all 86 controls. |
| 281-282 | The commit message now survives a rejected commit. | `a079309d` adds the wrapper and synthetic commit controls. The current wrapper probe passes all 22 cases, including rejection. |
| 288-289 | Citation coverage measured and its scope recorded. | `19f84801` measures the evidence paths. Decision `0055` defines the eligible population and `9e532458` records the resulting citation classes. |
| 296 | Twelve retained evidence pointers migrated. | Decision `0056` scopes the classes and `9e532458` delivers the migration. |
| 303 | Staged-source checks reconciled with the commit specification. | `7abbd229` corrects the checklist to match the changed-source checks and recorded rules. |
| 310 | Repository-local default for transient paths delivered. | `9ffe163c` records the bootstrap change. The current boot-volume and shell scratch checks pass. |
| 317 | Host tool scratch investigation and scoped controls delivered. | `73341f88`, `51b4f564`, `49dc5420` and `4be067c3` complete `.9a` through `.9d`. The historical protocol and offline harness checked 18 cases and six controls. The current census self-test passes 23 cases. |
| 371 | Historical registration observation reconciled. | `d170c371` withdraws it as a new finding and `f2b21a20` records the sole treatment under `VOLUME-DATA-LOCALITY.12`. Decisions `0041` and `0118` record owner custody. |
| 396 | Duplicate of the historical registration observation. | `d170c371` and `f2b21a20` give its disposition. `31f9fe3e` removes stale local registrations. |
| 408 | Project path ownership and host scratch scope documented. | Decisions `0041` and `0118` record custody. `.9` owns the host-tool transaction evidence, and `.12` closes the registration record. |
| 434 | Historical scratch class delivered under its scoped owner. | `36088d96` records the historical class label and `.9d` completes its planned treatment. |
| 562 | Duplicate registration account retained as history. | `d170c371` withdraws the separate finding. `.12` records the custody boundary and `31f9fe3e` clears the stale local metadata. |
| 598 | Later parser repair and focused fixtures delivered. | `57360955` recognizes the explicit wrapper log option only in the first pipeline stage. Its fixtures cover the real option and seven lookalikes. |
| 639-642 | Repeated closure entries for commit checklist, citations and command status. | `.6`, `.3` and `.2` point to `7abbd229`, `19f84801` and `c0764a34` respectively. The current controls confirm the command status scope. |
| 647 | Rollover handling delivered at both check entry points. | `d5f05c3e`, `73407860` and `6038427b` record the staged and tip checks and their policy. |
| 776-784 | Authority classification and commit-control follow-up settled. | `0e4654fe`, decision `0054` and `7abbd229` record the rulings. The field checks assert required shape. Any future authority re-hosting remains conditional on a specific change. |
| 799 | Residual checklist coverage bounded by a recorded decision. | Decision `0054` retains the gap and names the conditions that would justify revisiting it. |
| 807 | Claim wording and false predicates handled under their declared class. | `.5` and decisions `0130` and `0056` record the manual measured-basis rule and the reasons for declining prose heuristics. |
| 816 | Tracked-path check scope recorded. | Decision `0054` documents the check boundary. `.9d` records the runtime exception and local destination controls. |
| 853-859 | Repeated delivery references resolved. | The citation migration is in `9e532458`, the host scratch work in `.9`, the checklist update in `7abbd229`, the scope decision in `0054` and the command-status repair in `c0764a34`. |
| 889 | Durable command evidence recorded. | `3dda8da4` adds the scoped record alongside the owning work. |
| 907 | Historical registration repeat resolved through the existing owner. | `f2b21a20` closes `.12`, and `31f9fe3e` removes the stale local registrations. The separate owner-held clone is outside this audit. |
| 1030 | The commit specification reconciliation was completed. | `7abbd229` closes `.6` and records the applicable check scope. |

### Capability breadth review

Source `docs/tasks/CAPABILITY-BREADTH-EXPANSION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 57 | Applicable coverage gates delivered. | `b8ee1ceb` adds the Mealy scenario and `955e387f` adds the direct case qualifier gate. The `.7` branch documents construct-specific acceptance. |
| 75 | Original version-distinctive premise superseded. | `db7af1ea` resolves `.6d` and decision `0134` records the criteria. Enum and multidimensional packed declarations belong to the 2012-legal work. |
| 92-97 | Core Mealy generation delivered. | `dc7df685` puts a selectable table on the existing FSM. The current two construction tests pass, and seed 3 produces the same RTL with Mealy omitted and set to zero. |
| 125 | Example still generates the displayed transition and output cases. | `df21b5cd` ships the example. The current per-module Mealy count changes from zero to one when enabled. `.2ae` owns the stale explanation and fact-card verification. |
| 137-150 | Direct qualifiers, categories and coverage delivered. | `18e75ad9` establishes the `qualifiers` steering category and retained annotations. `955e387f` adds the measured interaction and tool plans. |
| 171-180 | Qualifier metrics and acceptance delivered. | `c1cc6a1f` introduces the two counts and `955e387f` covers the tool plans. The current co-occurrence test passes. The original 359 is the dated bank figure. |
| 192-193 | The requested campaign ran and its follow-ups acquired owners. | `c6361a44`, `fa35797b` and `39704c99` deliver the instrument, triage and run. The later decisions remain in each finding's lane. |
| 649 | Memory port contract verified at the earlier focused scope. | Decision `0138` and the authored `tests/fixtures/memory_forms_contract.sv` define the three timing and collision contracts, with 256 reference patterns recorded under `.7d.1`. |
| 1470 | Additional equivalent spelling pairs retain their owner and evidence requirement. | `.7l.2` remains deferred with the criteria it must satisfy. |
| 1580 | Historical pre-probe limitation was superseded by measurement. | Decision `0044` and `.3` give the direct qualifier findings. `955e387f` adds the maintained gate. |
| 1609 | Original up-opt selection resolved by the scope decision. | `db7af1ea` and decision `0134` record the verdict and the accepted 2012-legal additions. |
| 1615-1620 | Whole-FSM output choice and IR disposition recorded. | Decision `0024` and `dc7df685` deliver the table and opaque `FsmOut`. Mealy blocks remain excluded from FSM dedup. `54990673` and `ce865605` expose selector support via the dedicated provenance query. |
| 1623 | Direct qualifier design correction delivered. | `18e75ad9` uses a separate category and rolls `unique` ahead of `priority`. The current co-occurrence control confirms the maintained projection boundary. |
| 1641 | Original preset restriction applies to its dated scope. | `.4a` and `.4b.1` keep the direct qualifier knobs outside the structured emission preset. The existing book measurements using `qualifiers-max` name a campaign profile. |
| 1649 | Procedural if qualifier branch delivered. | `533acfbc` and `cb2b3cb0` implement and gate `unique`, `priority` and `unique0` on eligible `if` chains. The current tool-plan control passes. Open direct-case and FSM choices remain subject to the criteria in `0134`. |
| 1739 | Generated dual-port behavior verified. | `42e34cad` records paired runs over the same 256-pattern reference and catches an altered collision priority. |
| 1805 | Dated metric and schema proof retained. | `c1cc6a1f` records the introduction at 1.28. The book and current introspection use the maintained metric names. |
| 1810 | Original calibration findings accounted for. | `0ce0104d`, `fa1d529e`, `5dfb3444` and `5e193ada` deliver the four fixes. The evidence-bank case was reclassified under `.5b` with its reason. |
| 1812 | Mealy guide and runnable behavior verified with schema succession. | `df21b5cd` ships the original description. The current flat and hierarchical counters are explained in the book. `.2ae` corrects the still-current card. |
| 1939 | Initial pending entry discharged by later owners. | `.2` shipped the Mealy strand, and `.6d` superseded the original selection premise under decision `0134`. |
| 1953-1983 | Repeated Mealy delivery records supported. | Decision `0024`, `dc7df685`, `c8b05620`, `b8ee1ceb` and `df21b5cd` provide the design, generation, metric, scenario and documentation evidence. |
| 1991 | Third strand opened and shipped its first construct. | Decision `0044`, `18e75ad9` and `955e387f` give the design, selectors and gate. `.2ae` reconciles the stale mixed roadmap status. |
| 2107 | Historical findings reconciled, including a reproduced warning later repaired. | `45512fee` fixes F6, `a81d244d` fixes F7, and `.4b` and `.4i` in signoff handle F8b narrowly. The historical dedup-identity seed 15 warning is absent on the current ten-module hierarchy. Duplication seed 20 reproduced a warning during this review. `57f02614` resolves it under `SIGNOFF-AUTOMATION-EXPANSION.4l`. |
| 2228 | Direct qualifier documentation and strand closure delivered. | `f0eb8fbb` closes `.4b.3` and the enclosing implementation. `.2ae` updates the roadmap's present-tense status. |

### CI gate follow-up review

Source `docs/tasks/CI-GATE-HEALTH.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 202 | Pin freshness check delivered. | `d56129d0` and decision `0109` place the check in the publication workflow. Today's local checks read the committed pin. `.27` owns the newer candidate. |
| 209 | Local hygiene pin reader delivered. | `8e807497` and decision `0108` establish the binding and distinct failure outcomes. All 27 current hygiene controls pass. |
| 216 | Local book build and test use the CI versions. | `cfcbb3db` introduces the gate and `3fa93883` records the hosted confirmation. All 39 current book-gate controls pass, including the live command. |
| 230 | The formatted-tree requirement is registered at its declared scope. | `e8ba32ac` records the evidence and ruling. `3b0d41a9` delivers the staged-source check. |
| 236-237 | Scope-aware formatting check delivered and still active. | `3b0d41a9` adds the check and controls. The current 13 cases pass, including the changed private source, its restoration and the missing-tool outcome. |
| 251 | Rust upgrade stays with its publication owner. | `.27` records `1.98.0` as the verified pin and the date of the later stable observation. This slice checks consumption of the pin. |
| 256 | Hosted-run gap traced and repaired. | `4539ad85` records the shallow checkout and missed steps. `d51a282f` delivers full history, and `e960ce47` and `4b93b397` record the subsequent hosted checks. |
| 282 | Dated pin freshness ruling recorded. | Decision `0109` puts the check at publication. The historical stable reading belongs to its August run. |
| 288 | Local tool binding and proof boundary documented. | Decision `0108` and `8e807497` provide the reason and the named reversal condition. `.26` applies a separate check to formatting state. |
| 298 | The dated CI proposal has a measured successor. | `b4cdeb30` records the original ruling. `4498b101` measures the complete sweep and uses it at control-surface milestones. The deterministic subset question remains deferred under part five's `.37`. |
| 344 | Historical count discrepancy explained. | The same tree's August 12 re-audit attributes it to buffered log pairing. The test binary measurement and the misleading flush time are distinct observations. |
| 347 | Scheduled CI remains a policy question with a recorded scope. | Decision `0041` §d.5 supersedes the older cadence cited here. The current CI workflow has no schedule and the question requires an owner policy choice. |
| 365-366 | Pin-reader controls and historical lint disagreement verified. | `8e807497` and `42843170` carry the controls and fixes. The maintained gate executed format and Clippy on `1.98.0`. |
| 371 | Dated hosted diagnostic accounted for. | `4539ad85` records the failed pre-repair run. `d51a282f`, `de0bef73` and `cfeea099` deliver the three follow-ups assigned from that run. |
| 372 | Scratch disposition settled using affirmative evidence. | `763f77fc` records committed byte matches, reproducibility checks and empty directories. The current artifact cleanup record governs later work. |
| 373 | Negative-control backup layout repaired. | `db7b7759` records the content-addressed layout and tests. The current formatting control distinguishes retained backups from the coordination lock. |
| 374-375 | Fixture collisions repaired, and the proposed broad check declined on its measured false positives. | `b3274b74` delivers the process-scoped fixtures, while `43a532f5` records the scope rulings. The current census finds zero fixed names in 40 call sites, and all ten controls pass. |
| 377 | Dated runtime improvement came from the test profile. | `8928e055` establishes the profile and scoped replay. `Cargo.toml` still sets test `opt-level = 2`. |
| 405 | Fixture repair and reproducer delivered. | `b3274b74` installs the resolver and records the overlapping-process comparison. The maintained census still sees the repaired class. |
| 407 | Repeated test-profile record resolved. | `8928e055` supplies the exact change. The historical runtime and the current setting are recorded separately. |
| 463 | Pin-binding decision delivered. | `8e807497` supplies the local command and decision `0108` its scope. The 27 current controls still pass. |
| 492 | Checkout depth and hosted confirmation delivered. | `d51a282f` sets full history in CI. `e960ce47` and `4b93b397` record the hosted verification. |
| 499 | Earlier hosted failures have named fixes. | Full history, the authored lockfile and the verdict-reader outcomes are delivered by `.15`, `.16` and `.17`. |
| 509 | Repeated scratch disposition already resolved. | `763f77fc` records which paths were established recoverable. The original observation retains its dated scope. |
| 569 | Duplicate frontier row removed under its owning containment work. | The dated adoption record assigns the cleanup to `.26`. Current frontier and index agreement checks pass. |
| 570 | Test-profile choice remains in effect. | `8928e055` records the compared profiles. The current manifest retains the selected test profile. |
| 659 | Book test failure repaired at the source. | `74f0979e` marks both prose fences as text. The current pinned book gate passes its build and tests. |

### Second containment part follow-up review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 880 | Historical promotion question settled. | `211961d8` registers the question. `79274a7e` measures the longer history and retains the original order. `921dc998` subsequently delivers the shorter resume pointer. |
| 899 | Shared host and separate owners were delivered. | Decision `0065` records the division. `2763e617` adds the change-basis check and the original workflow audit tracks its own follow-up. |
| 920 | Registry precondition delivered and adopted compliance work completed. | `3591653f` supplies the validated declarations. `97bb4702` adds the compliance legs in part three. The current checker passes all six delegated modes. |
| 996 | Mandatory knowledge front door cleared the measured blocker. | `01315b15` records decision `0078`, and `084c2864` removes the duplicate catalogue and installs the rule. |
| 1071 | Control-plane floor and owner resolution delivered. | `3591653f` records the blocker's failed first run and its corrected subject. The current checker validates the declared surface domains and owners. |
| 1073-1075 | Task index readers updated for the distributed lookup set. | `ac709587` inventories the reader shapes and `742252e8` delivers the lookup split. `ae225a17` moves derived indexes out of tracking. The current 69 shards regenerate. |
| 1080 | Lookup facts received the appropriate scope ruling. | `593efd4e` records the known-fact collection classification and the bounded lookup role. The current containment modes derive the declared classes. |
| 1083-1085 | Duplicate catalogue measured and later removed under its rule. | `6a86abf4`, `d64ff66a`, `01315b15` and `084c2864` cover the measured distinction, corrected probe and removal. The current catalogue probe passes 16 controls. |
| 1086 | Resolvable-quantity proposal has a deferred owner. | `163c7891` registers it. The adoption chain goes through part three's `.23` and part four's `.18` to part five's `.17`. |
| 1087-1088 | Original index evidence and additive correction are preserved. | `48248300` delivers the scope ruling and `653f3f4c` corrects two claimed figures. The current bound probe passes all 18 controls. |
| 1089 | Sharded knowledge projection delivered. | `32c0385c` and `1d688f00` record the bound and emission. `ae225a17` records the current regenerated destinations. |
| 1093 | Lane portfolio census and scope correction delivered. | `5e15c748` measures the initial window and `814e1823` corrects its overclaims. The current census passes all 16 controls. |
| 1094 | Index and frontier now agree at the maintained entry point. | `c15bc008` adds the comparison and `5d370217` records the separate placement issue. Its surviving duplicate-heading question stays with part five's `.13`. |
| 1097 | Control lifetime investigation retains a deferred owner. | `7322157b` registers the measured scope. Adoption through part three's `.18` and part four's `.13` ends at part five's `.12`. |
| 1098 | Redundant projection removed by changing its generator. | `0d446125` records the edit and measured reduction. The later artifact policy routes its derived output to ignored storage. |
| 1100-1101 | Evidence and decision collection rulings delivered. | `b32e29fb` and `ade03451` record their distinct authority contracts. The current declaration and retrieval checks pass. |
| 1107 | Original rollover measurement and execution recorded. | `fd875535` records the measured first split under decision `0064`. All seven current rollover probe controls pass. |
| 1128 | Knowledge lookup shard boundaries delivered. | `1d688f00` implements decision `0076`. Current generation follows the artifact-rule destinations established in `ae225a17`. |
| 1140 | The rejected operation premise has all three dispositions. | `0e87d1b5` records decision `0068`. The decision, evidence and knowledge successors are `.4a`, `.4c` and `.4b2`. |
| 1313 | Catalogue follow-up delivered and cross-link proposal transferred. | `01315b15` and `084c2864` settle the catalogue. The distinct cross-link work follows part three's `.25` and part four's `.20` to part five's deferred `.19`. |
| 1427 | Historical portfolio numbers are dated and later corrected. | `5e15c748` records the original window and `814e1823` adds the scope corrections. |
| 1480 | Registration capacity treatment delivered. | `b68cb705` records decision `0069` and `f2c2617e` separates the workflow standard and view. Later gate history supersedes the earlier numerical ceiling. |
| 1531 | The archival-member-bound finding received separate owners. | Decision `0068` and the three `.4` successors give each collection its measured disposition. |
| 1549 | Historical target remeasurement and residue were recorded. | Decision `0066` carries the derivation. `0c82c721` repairs the owner fields. Part five's `.11` retains the deferred multiplicand issue. |

### Shadow enumeration review

Source `docs/tasks/SHADOW-ENUMERATION-SWEEP.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 227 | The classification was delivered as a decision. | `9ffabea2` introduces decision `0033` and the directed review. Its changed files are documentation. |
| 240 | CLI override correspondence is checked. | `9a082e90` adds both the all-fields and one-field application tests. Both pass against the current field set. |
| 268 | The original override controls were exercised. | `9a082e90` records the omission, cross-wiring and incomplete fixture cases. The maintained test fixture remains an exhaustive literal. |
| 283 | Adapter registration drives the MCP schemas. | `75057a4e` renders the schema sets from `registered_adapter_ids`. The current test walks controlled tool schemas and compares them with the live registry. |
| 325 | Adapter propagation checks were delivered. | `75057a4e` records the registration-only control. Current schema, advertised prose, unknown-tool message and resource catalogue tests pass. |
| 403 | Gate registration is protected by the command metadata check. | `4f9720f1` derives the expected registrations from Clap. Current registration, gate selection and report checks pass. |
| 440 | Gate activation and per-scenario floors are checked together. | `4f9720f1` records the omitted-row control. The maintained tests check coverage activation and unit floors through CLI parsing. |
| 488 | Coverage accumulator checks remain active in both forms. | `25b4ebf2` records the cross-wiring control. Eight current coverage accumulation tests pass. |
| 541-552 | The class and discovery limit were settled. | Decision `0033` records the semantic classification and the original directed sweep. Current named pairs are checked at their maintained entry points. |
| 559 | CLI override follow-up delivered. | `9a082e90` gives the original field measurement and the two guards. The historical field count belongs to that revision. |
| 564-573 | Matrix gate design and refusal recorded. | `4f9720f1` derives activation from the registered flag. The default scenario set can still carry the Phase 1 gate. The maintained registration and activation tests pass. |
| 582-593 | Exhaustive fixture and single-field checks delivered. | `9a082e90` records the fixture contract and demonstrates why each leg detects a different fault. Current tests pass both legs. |
| 598-609 | Derived allow-lists and emitted-schema walk delivered. | `75057a4e` derives schema sets and messages from registration. The live test walks the emitted tool list and checks the tools that expose adapter selection. |
| 616-624 | Docs pair storage and coverage scope ruled. | `8f94cf08` records the pair table and book allow-list checks. The current enumeration check passes the registered book and guide surfaces. |
| 631-640 | Documentation parity repaired and covered. | `8f94cf08` records the stale registry copies and removes the duplicated counts. The current full parity check passes. |
| 667 | Repeated classification verification retained. | `9ffabea2` records the scoped documentation change and decision `0033`. |

### Trust-hardening follow-up review

Source `docs/tasks/TRUST-HARDENING.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 575 | Tool-reported internal faults have their own verdict. | `7511e87f` implements the reporting change. The current diagnostic-classification test passes, and the book explains the exit-status distinction. |
| 582 | External reporting retains its existing owner and prerequisite. | `.24` retains the filing decision. `.39` records the tested version scope for the separate shift mismatch. |
| 590 | Simulator initialization aligned on the tested memory model. | `f50a7832` implements the shared defined initial state. The current book explains the setup and the limits of the comparison. |
| 596-597 | Per-seed and summary simulator status delivered. | `1269ae97` adds the reporting, and `d1d2aa92` extends coverage to the profile set. The current summary and CLI integration checks pass. |
| 604 | Missing tool reporting delivered. | `ed30fffb` distinguishes tool availability from tool outcomes. The current five CLI integration checks pass. |
| 611 | Historical shift mismatch and version correction scoped in the record. | `b6b3505c` attributes the RTL mismatch, and `83d27fad` widens the observed condition and checks the newer compiler over the profile set. |
| 618 | The requested-profile comparison coverage was restored. | `d1d2aa92` records the 55-seed replay and the uncovered book example. Its token and profile counts belong to that run. |
| 624 | Host version now matches the tested newer build. | The current executable reports Verilator 5.054, as also measured in the task's December 3 validation. `.30` retains its shared-tool decision and full revalidation scope. |
| 632 | CLI and shared DUT validation use the version-aware emitter. | `c07add75` fixes that path. The current opt-in overlay test still verifies the 2023 mode and the fallback in older modes. |
| 639 | Simulator execution failures carry their reporting details. | `2f69d63e` implements the distinction and deadline. All 11 current CLI simulator-report controls pass. |
| 653 | Hierarchical memory controls have the documented port contract. | `05a88f45` changes both binders, and the most recent committed source check passes both generated memory-control regressions. |
| 709 | Negative control baseline is verified before applying the planned change. | `7c81c795` records the observed false pass and delivers the check. Current containment and enumeration controls also prove restored baselines. |
| 730 | Inputless generated designs can be compared. | `ba3bdf95` records the seed window and changes the simulator stimulus path. The earlier unexplained disposition is now documented. |
| 782 | Yosys host update and revalidation remain deferred. | `.50` records the operator prerequisite. The current executable reports 0.68+post at the measured revision. |
| 1049 | The later downstream verification remains explicitly owned. | `.6` retains the feature-set completion trigger. The focused checks for this review cover the cited local behavior. |
| 1057-1060 | Existing external and shared-tool owners retained. | `.50`, `.24`, `.30` and `.43` remain deferred with their prerequisites. Current tool observations are scoped above. |
| 1068 | Supervisor cleanup work remains deferred. | `.77` owns the work under the recorded workflow-maintenance sequencing. |
| 1176 | Dated diagnostics led to distinct tool verdict handling. | `7511e87f` records the historical examples and changes the inference from tool output. The current synthetic classification control passes. |
| 1218 | Vendor follow-up remains active as a dependency. | `7db83cd6` records the current disposition and compatibility recheck under `.43`. |
| 1289 | Paired replay and tool-version comparison were delivered with named limits. | `4aad8403` records the original run and the two-simulator confirmation. The book describes the supported replay outcomes. |
| 1308 | Initial simulator reporting checks remain reproducible. | `1269ae97` records the original comparison gap. Current CLI and summary checks pass on the maintained interface. |
| 1326 | The unused Rust builder was retired and the CLI alias retained. | `4fcb177d` records the retirement. The current release CLI emits identical seed-3 RTL through the legacy and interleaved spellings. |
| 1334 | Compatibility follow-up remains assigned. | `7db83cd6` records the vendor dependency. `.43` keeps the recheck with the downstream compatibility work. |
| 1395 | The measured 100-case result and later warning owner are tracked. | `98b897b5` records the bounded equivalence census and the outstanding warning separately. The existing operator review hold retains its scope. |

### Third containment part follow-up review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 794 | Ruling on ledger classes delivered. | Decision `0090` records the destination test and date seam. Part five's `.39` owns the remaining execution. |
| 799 | Ledger section index delivered. | `79ae5fc7` adds the index and `ae225a17` makes it an ignored view. Current parity accounts for all 574 sections. |
| 811 | Closed-phase content decision delivered. | Decision `0082` specifies the retained verdict and the per-section evidence route. `8f4a1b3b` applies it. |
| 817 | Forward-looking ownership repaired. | `0c82c721` resolves the original owner fields. Current authority and debt declarations pass their owner checks. |
| 857 | Task-tree navigation rules retained. | `7cd96b47` routes the measured duplicates and preserves the rules named by the portable guide. |
| 892 | Containment workload measurement remains deferred. | Part five's `.23` retains the denominator and scope requirements. |
| 894 | Initial compliance sequencing decision resolved. | `97bb4702` records the failure-first choice and the four findings. `c2c8cc81` registers the check after the fixes. |
| 915 | Index controls and relative links verified. | `c9b90097` runs the controls against private inputs. The current generator reproduces 29 shards and all 33 file links resolve. Part five's `.38` owns the separate task-index case. |
| 917 | Shared planner delivered and bound ownership clarified. | `fadc9e93` shares the planner and fixes the published reader claims. The current two index generators reproduce their views. |
| 918 | Existing ledger substructure identified. | Decision `0091` sets the rule and preserves the dated-entry boundary. Current operations show four remaining requirements owned by part five's `.39`. |
| 919 | Earlier claim corrections delivered. | `0a4fa1e2` records the 12-revision comparison and corrects the dispatcher claim and growth basis. Its comparison is scoped to the named span. |
| 920 | Ledger class evidence and its measurement floor delivered. | `75c3f449` and decision `0090` record the corrected count and independent heading floor. The six current probe controls pass. |
| 921 | Ledger decision split was executed in stages. | `0a4fa1e2` corrects the historical growth figure. The index is delivered and remaining execution belongs to part five's `.39`. |
| 926 | Bootstrap width and quantum corrections jointly clear the current verdict. | `f947dda8` and `369701a6` deliver the two repairs. Current width is 337 B and all three axes read `ok`. The separate re-pin procedure question stays with `.35`. |
| 929 | Bootstrap read guidance reduced and retained. | `0f00f9a3` records the routing under decision `0087`. The later debt treatment and current measurement are covered at line 926. |
| 930 | Target spacing settled and structural application owned. | Decision `0086` records the rule. Part five's `.31` retains the reviewed structural-term update. |
| 933 | Rule routing and probe link resolution delivered. | `7cd96b47` records the two routed duplicates and the shared resolver. The current README residue controls pass. |
| 935 | README inventory routing delivered. | `962ca61c` records the transfer and verifies link custody. The eleven current probe controls pass. |
| 941 | Containment check runs through the registered driver. | `c2c8cc81` delivers direct dispatch. The `.37` correction in `a2f2456a` establishes how the hook invokes the driver. |
| 947 | Owner repair and follow-ups accounted for. | `0c82c721` repairs the forward-looking fields. The subsequent debt and ratchet work is covered at line 1047. |
| 948 | Roadmap reduction and status correction delivered. | `8f4a1b3b` reduces the section and corrects the contradiction. Current numbered phase headings are all `done`. Part five's `.24` and `.25` retain the open questions. |
| 949 | Closed-phase partition and evidence route tested. | `7a60e563` delivers the probe and decision `0082`. All eight current roadmap controls pass, including the lossy splitter case. |
| 950 | Roadmap analysis and implementation split complete. | `7a60e563` establishes the content rule and `8f4a1b3b` applies the resulting links and reduction. |
| 1009 | Ledger partition ruling complete. | Decision `0090` rules on each class and records why routing would lose content. The remaining execution is owned as at line 794. |
| 1021 | Separate contracts for current entries and sampling provenance recorded. | Part five's `.33` owns estimator refresh. The existing navigation declarations continue to pass `--partitions`. |
| 1046 | Roadmap reduction and separate remaining target question accounted for. | `8f4a1b3b` delivers the reduction. Part five's `.25` retains the target question. |
| 1047 | Debt owners and ratchet ruling accounted for. | `.32` records each of its four debt dispositions. Decision `0083` and `9ec050cb` settle the checker interpretation. Current `--debt` passes. |

### Claim-verification adoption review

Source `docs/tasks/CLAIM-VERIFICATION-ADOPTION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 11 | Standing adoption instruction fulfilled. | `013486d9` vendors the standard. `63ce88d0` updates it and moves the local riders to decision `0130`. The current neutral body matches the source byte for byte. |
| 25 | Adoption ruling delivered through the existing mechanisms. | Decision `0071` records the division between claim measurement, controls and reproducible producers. It declines a general prose gate. |
| 34 | Original overlap measurement delivered. | `104a6ee8` records the population and separate results for the three legs. The current census passes its 18 constructed controls. |
| 40 | Gaps recorded with scope and later checks. | Decisions `0071` through `0074` document adoption findings. Decision `0117` adds the change-scoped executable-card step. |
| 48 | Adoption complete in the project-owned copy. | `013486d9` provides the in-repository standard. The current source comparison confirms the later vendor update. |
| 54 | Standard checklist partitioned and executed. | `.1a` through `.1f` record the measurement, controls, promotions and local copy. The book carries the adoption explanation. |
| 55 | Seed audit used as the basis for the completed measurement. | `.1a` records the results. The historical control counts and source files belong to that adoption run. |
| 63-65 | Claim-tag decision and measurement delivered. | `104a6ee8` and decision `0071` record the declined tag and separate strengths of the three legs. The successor executable-card step has its own narrower scope. |
| 72 | Current neutral body matches the changed source. | The original digest is historical. `63ce88d0` records the current 18,166 B body, reproduced with SHA-256 prefix `9f99df25209c43af`. |
| 79 | Four cited candidates dispositioned. | Decision `0074` records the promoted link tools and the earlier promotion used as historical evidence. All three current link instruments are tracked. |
| 85-86 | Both adoption probes delivered. | `73c68fed` establishes the selected populations. Thirteen published-constant and eleven untracked-producer controls pass. `.2al` owns the stale book account of declaration checks. |
| 92 | Control discovery and later scheduling accounted for. | `b84554d3` delivers tracked discovery. `4498b101` records the current milestone cadence for the complete sweep. |
| 110 | Book-link control promotion delivered. | `12de4d90` delivers the control. `CONTROL-SURFACE-HEALTH.6a` later isolates its fixture. |
| 167 | Inline claim tag declined on measured scope. | Decision `0071` records the ruling. Decision `0117` instead requires executing eligible changed cards through an existing command field. |
| 172 | Recurring control sweep policy settled with one deferred follow-up. | `4498b101` sets the milestone cadence. Part five of containment `.37` retains the deterministic-subset question. |
| 190 | Promotion evidence and historical counts retained. | `12de4d90` records the before-and-after checks of the four original candidates. The current tracked set includes the three promoted link instruments. |
| 193 | Both original sweeps delivered and present behavior measured. | `73c68fed` records the adoption result. The current containment check runs six declaration modes. `.2al` owns correction of the old manual-only book statement. |
| 203 | Tracked controls and discovery support delivered. | `12de4d90` adds the three files and extends the sweep's summary parser. |
| 213 | Adoption closed with a readable local standard. | `013486d9` closes the original directive, and `63ce88d0` adopts the newer source. The current external reference has the same body. |
| 221 | Historical link evidence triage complete. | Decision `0074` and `12de4d90` preserve the distinct dispositions and promote reproducible inputs. |
| 252 | Historical scope split complete. | `.1a` through `.1d` hold the completed results. The original population counts remain tied to their adoption sample. |

### Fourth containment part follow-up review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 564 | Malformed field-span question remains owned. | The adjoining correction records 13 sites in nine files at the measured revision. Part five's `.50` retains the repair decision for immutable records. |
| 600 | Read-budget measurement delivered. | `9c626882` and `b83156cd` establish the measurement and correct its input set. The current census reports 229,405 B of 262,144 B at `f0164f6d`. `.3` in part five retains the enforcement question. |
| 608 | Catalogue bound decision split and executed. | `1df3b5c9` defines the per-member contract and `6c03f225` performs the relocation. The historical edit probabilities describe the old catalogue. |
| 615 | Distinct read and containment triggers delivered. | `622bf017` and decision `0102` prescribe the ordering. The current pressure probe reports five read-path warnings and zero required rollovers among 26 live records. |
| 636 | Per-member instrument catalogue rule delivered. | Decision `0098` defines the member boundary. The current part-depth probe passes 26 controls. Part five's `.56` retains the instrument records' debt. |
| 643 | Earlier TOOLBOX relocation block was resolved. | The ruling in `0099` made the transfer possible and `6c03f225` completed it. Part five's `.56` through `.59` retain the four residual items. |
| 648 | Toolbox collection debt remains owned. | Part five's `.56` retains the separate instrument contract. Current `--partitions` and `--debt` report the collection against its pinned limit. |
| 678 | Doctrine collection debt remains owned. | Part five's `.60` retains the single-section record contract. Current `--partitions` and `--debt` report the collection against its pinned limit. |
| 738 | Local doctrine records moved out of the portable body. | `371c2735` records the historical byte and word comparison. Today's catalogue check covers 15 doctrine records. |
| 739 | Fifth rollover delivered through the read-path trigger. | Decision `0102` defines the subject. `421d1014` executes the rollover in the successor. Its `.2` records the separate warning disposition. |
| 824 | Historical open-question routing is traceable. | Part five's `.1` transfers the remaining leaf owners. Its frontier records the current deferred statuses. |
| 873 | Doctrine body split delivered and later references kept current. | Decision `0101` and `371c2735` record the split's measured effect. The current source's pass-order scope was clarified at `f0164f6d`. |
| 877 | Earlier catalogue reduction dependency is resolved. | `4b297128` records the block and the later `6c03f225` executes the catalogue move. The remaining whole-file read issue belongs to part five's `.58`. |
| 879 | Historical catalogue growth evidence led to a delivered member scheme. | The split in `d83a21c7` led to decision `0098` and the executable relocation. The present catalogue has 130 named members at exact parity. |
| 885 | Empty-sample calculation implemented. | `2d8643fe` delivers decision `0097`. All 12 current focused controls pass. Part five's `.51` retains the remaining line debt. |
| 892 | Declaration work split and delivered. | `5664a195` implements the selector and `bd58da18` records the dimension decision. The separate raw-versus-masked attribution issue remains owned by part five's `.44`. |
| 894 | Corrected historical size comparisons retained. | `1c9d50dd` records the rank correction, the skipped comparison and the basis moved by publication. Its numbers belong to that revision. |
| 897 | Book classification and reference comparison delivered. | `a8dcbc79` records the reference inventory and prior book classification. The current part-depth controls pass. |
| 900 | Fourth rollover and missing container field repaired. | `e10d8232` seals the earlier record after declaring its three children. The current frontier check reports zero violations. |
| 908 | Doctrine instance move delivered. | `371c2735` is the recorded implementation for decision `0101`. |
| 944 | Later doctrine-record questions remain assigned. | Part five's `.60`, `.61` and `.62` respectively own per-record debt, the classifier's member-path recognition and portable adoption instructions. |
| 956 | Empty-sample rule delivered and follow-ups assigned. | `2d8643fe` records the minted records. Part five's `.51` and `.52` retain the line-debt and delegated-failure distinctions. |
| 964 | Historical split executed under separate owners. | `5664a195`, `bd58da18` and `2d8643fe` carry the selector, dimension and empty-sample results. The masked-section reporting issue stays with part five's `.44`. |
| 971 | Sealed owners repointed and resulting debt tracked. | `9e99fcf4` adds the sealed-owner check after repointing the existing fields. Part five's `.41` retains the remaining task-tree index debt. |

### Coverage-steered generation review

Source `docs/tasks/COVERAGE-STEERED-GENERATION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 51 | Steering and later coverage expansion delivered. | `2530bfdd` adds the multiplier, `c4c78435` brings the hierarchy sites through it, and `af8bd9c2` and `4a15ecdd` extend it to motifs and emission. |
| 59 | Design choices resolved and in-run adaptation deferred. | Decision `0023` records the external feedback loop. `12416c19` delivers the derive helper and CLI, and the Roadmap retains the deferred schedule. |
| 74 | Original steering contract has focused current checks. | Six snapshots pass and the explicit neutral CLI weight reproduces the default seed-42 RTL. Current weight validation and roll controls pass. |
| 108-110 | Original book and API docs shipped with the then-current schema. | `605ec44e` delivered the documentation. Current CLI introspection reports schema `1.75`. `.2ao` owns the stale schema and eligibility wording. |
| 116 | Shared roll path and hierarchy effect verified. | `c4c78435` shares the primitive. The current CLI reproduces the book's seed-42 hierarchy example at 0 of 5 versus 5 of 5 fires. |
| 129-131 | Roll ownership and historical cause correction implemented. | `c4c78435` moves roll recording beside `roll_knob_into`. `2d447c3e` makes the counter fields private. The three current roll tests pass. |
| 143 | Former motif-key gap closed. | `af8bd9c2` adds `memory_prob` to the motif category. Current seed 1 accepts weight 2.0 and moves memory selection from 0 to 1 fire in one attempt. `.2ao` owns the stale book rejection example. |
| 159 | Motif registration and telemetry delivered. | `af8bd9c2` implements the named rolls. Current motif readout shows an eligible attempt, and the current registry derives the key list from its rows. |
| 180 | Counter fields and mutation path scoped. | `2d447c3e` makes the maps private, with read-only accessors. `absorb` moves pending motif counts and the current unit tests confirm the readout projection. |
| 188 | Single source for IDs, names and categories delivered. | `f3359265` removes the repeated handwritten table. The current table has 51 unique rows in nine categories and documented category parity passes. |
| 202 | Hierarchy route fix remains reproducible. | `c4c78435` implements the shared roll path. The current CLI example reproduces the measured 0 of 5 to 5 of 5 change. |
| 211 | In-run adaptation remains deferred under the recorded scope. | The Roadmap retains the condition for a future `.7`. The existing helper derives weights between runs. |
| 268 | Steering primitive decision settled. | Decision `0023` records the single-roll multiplier and the rationale for the separate scheduling decision. |
| 276 | Runtime target representation and entry points delivered. | `12416c19` implements CLI overrides and the derive helper. Current exact config and CLI tests pass. |
| 280 | The existing key steers and counts both parent-flop paths. | `src/gen/hierarchy.rs` applies `HierarchyParentFlopProb` to composed cone and dedicated helper decisions. `.2ao` owns explicit documentation of the pooled readout and preserves the single configuration key. |
| 289 | Shared primitive placement settled. | `c4c78435` implements `src/ir/knob_roll.rs` with the counter type and `roll_knob_into`. |
| 318 | Historical serialization transition delivered. | `2530bfdd` omits empty steering from serialization and `51518917` adds the readout. The current serialization control passes. |
| 329 | Current rate and reproducibility controls cover the original proof shape. | Neutral seed-42 emission is byte-identical and the current hierarchy example reports both attempts and fires. `.2ao` owns clarification of what equal counts in a single sample establish. |
| 367 | Registration followed by the recorded completed slices. | The subsequent task commits deliver the steering model, configuration, readout and category expansion. |

### First containment part follow-up review

Source `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 1000 | Initial ledger recoverability analysis had a narrower basis. | The subsequent `.8a2` and `.8b` records extend the comparison and deliver retirement. Both current archive descriptors reproduce from their Git objects. |
| 1002 | Adoption and later policy update verified. | `d0426bd0` vendors the original body. `3f053b58` adopts the newer source. The current bodies match after their adoption fences, with SHA-256 prefix `1ba14d30477188ed`. |
| 1008 | Date-field rule and enforcement delivered. | `16b3ab50` records the rule. `2763e617` adds the change-scoped check in the second part and keeps the historic records intact. |
| 1010 | Collection replay check retained in a focused fixture. | `f16ff125` adds the L4c check. The current collection seal control passes all 21 cases. |
| 1011 | Frontier disagreements repaired and checked. | `c1f68b06` records the repairs and adds the validator. It now passes 32 controls and reports zero current violations. |
| 1012 | Derived authority history replaces a pinned tally. | `c19a53d1` adds the predicate and its cases. The authority report passes and the collection control verifies the restored result. |
| 1013 | Duplicate path display removed from the live index. | `4e534266` records the reduction. The current index regenerates 69 shards and frontier agreement passes. |
| 1015 | Task-tree rollover rule delivered. | Decision `0062` and `b15d2425` record the first continuation. The current index and collection controls verify the maintained references. |
| 1016 | Rollover, date rule, and target question resolved in their own slices. | `b15d2425` and `16b3ab50` implement the first two. Decision `0066` records the measured target limit in the successor. |
| 1018 | Split preserved separate roles for navigation and retention. | `dd341e89` delivers the front door. Current archive retrieval checks confirm the two retained objects. |
| 1019 | Authority fields moved to derived checks. | `8947f36c` removes the pinned tallies. The current authority report re-derives the applicable declarations. |
| 1031 | Duplicate test and index archive executed. | `3191ca76` records the evidence and `70c75b03` moves the closed rows. The current descriptor retrieves the declared historical object. |
| 1048 | Last-updated field contract and enforcement complete. | Decision `0063` sets the bounded date rule. `2763e617` implements the follow-up with a named comparison basis. |
| 1067 | Vacuous shard comparison removed. | `90def07c` removes the length-only predicate and gives the substantive boundary check as evidence. Current task-index generation and frontier agreement pass. |
| 1085 | Alternate frontier ordering conventions preserved. | `c1f68b06` records the measured reason. The current validator's fixture suite accepts the supported conventions. |
| 1169 | Historical split led to owned navigation, count and rollover work. | The original child leaves record the different pressure axes. The current collection and archive checks exercise their maintained interfaces. |
| 1326 | Terminal status retained as the archive boundary. | `70c75b03` uses the resolved status rule. Current frontiers retain deferred work and the old index archive retrieves successfully. |
| 1355 | Index proof and transition remain traceable. | `3191ca76` records the proof before `70c75b03` executes the move. The current archive descriptor passes. |
| 1502 | Change ledger retired with explicit custody. | `e0a71bd3` records the retirement. Current retrieval reproduces the declared 2,691,675 B and validates the archive digest. |

### Multi-clock and CDC review

Source `docs/tasks/MULTI-CLOCK-CDC.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 30 | The original single-clock deferral was followed by the shipped one-bit crossing. | `717a801c` adds promotion and `42a93c66` wires coverage. `.2ar` owns the stale Phase 6 wording about single-clock generation. |
| 80 | Documentation replaced the original general deferral. | `0d772b1c` describes the shipped two-stage path. Current versions cover configurable chain length and clock/reset controls. `.2ar` owns the remaining path-description correction. |
| 93-95 | Design inventory and first implementation complete. | `11ec811d` records the selected first-cut primitive and scope. `6d27a4b5` extends it to N stages. `SIGNOFF-SURFACE-EXPANSION` retains the general CDC fabric deferral. |
| 138 | Original book work delivered. | `0d772b1c` documents both the implicit single-clock case and explicit domains. The current example is reproducible with the release CLI. |
| 140 | Two-stage example and later stages verified. | The seed-42 comparison reports zero explicit domains with promotion disabled, two domains and one chain when enabled. The focused run confirms two and three stages. |
| 147 | All original implementation leaves have recorded deliverables. | `616b5c7b`, `5a141f90`, `717a801c`, `42a93c66` and `0d772b1c` cover the IR, primitive, promotion, matrix and documentation. Current focused controls pass. |
| 151 | Historical sequencing served its stated purpose. | `11ec811d` starts the research slice. The implementation and book closure followed. The original follow-up count belongs to that session. |
| 155 | Hierarchy binding and delivered crossing behavior resolved for the lane. | The current generator tests confirm instantiated children retain single-domain bindings. The separate handshake and cross-domain state choices remain in the broader CDC scope boundary. |
| 160 | Generated reset scope is explicit for the implemented primitive. | Each destination stage uses its B-domain reset. Promotion requires a declared primary clock and reset. Reset synchronizers remain deferred in `SIGNOFF-SURFACE-EXPANSION`. |
| 166 | Knob shape implemented and extended. | `717a801c` introduces `multi_clock_prob`. `6d27a4b5` adds `cdc_synchronizer_stages` with the two-stage default. The current CLI sample exercises both fields. |
| 170 | Delivered downstream path confirmed through the normal tool checks. | `42a93c66` wires the default matrix scenarios. Current two- and three-stage artifacts pass ordinary Verilator lint and Yosys synthesis. The differential driver recognizes both clocks. `.2ar` owns the focused trace comparison for these examples. |
| 190 | Design note is historical evidence for the selected lane. | `11ec811d` records the initial proposal. The shipped scopes are the matrix and generator commits at line 147, plus the N-stage extension. |
| 200 | Original research matches the released feature boundary. | The tier catalogue is retained in the development notes. The chosen first tier and its N-stage extension are implemented. |
| 205 | Original book update was delivered. | `0d772b1c` replaces the broad deferral in the then-current book. `.2ar` owns the stale claim about the synchronizer's first-stage D input. |
| 209 | Opening record reconciled with closure. | The closure record delivers the first-cut scope. Remaining primitive families retain the recorded deferral. |
| 218 | Current RTL and prose scope were checked. | Both variants place the first bridge flop in domain B with its D input driven by the A-domain Q. The output uses the final B-domain stage. `.2ar` owns the book correction. |
| 223 | Cross-domain scope expanded through a separate owned leaf. | `6d27a4b5` and its task record keep the single-bit interface while making destination chain length configurable. |

### Command verification follow-up review

Source `docs/tasks/REVERIFY-EXECUTABILITY.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 820 | Original repair delivered. Current changed-set measurement has drifted. | `0d3beaca` replaces the deleted producer and repairs quoting. Executing decision `0051` now prints a `BREACH` for two readers and still returns 0. `.2au` owns the current verification-card repair. |
| 821 | Time-sensitive figures given a dated basis. | `b00199cc` records decision `0114` and repairs `0099`. The current card runs successfully and reports the expected budget line. |
| 823 | Published annotations brought into the dated format. | `1ed08c47` records the seven repairs. The current expectation census passes all nine controls. |
| 825 | Historical scope mistake corrected. | `2c7e8460` shares quote-aware comment handling and records the corrected baseline and predicate. Current inert-leg controls pass. |
| 826 | Inert command-leg classification corrected. | `11b9c891` records the inspected false matches and fixes the checks. The current self-test passes all 16 cases. |
| 830 | First repaired command group delivered. | `3b43dcf8` records all thirteen executions and the subsidiary repairs. Current field and execution controls pass. |
| 831 | Second repaired command group delivered. | `ede62e94` records the corrected commands and claim wording. The measured result belongs to that run. |
| 833 | Final inert-leg repair group delivered. | `723885a8` records the moved command legs and separate escaped-pattern work. The maintained parser and inert-leg fixtures pass. |
| 837 | Escaped-field commands repaired and checked. | `882414ac` records the six executions and the clean-tree observation. The current reader accepts both documented scalar quote styles. |
| 842 | Both scalar forms and Markdown table cells handled. | `3270c551` repairs the shared parser and checks the twenty-field sample. Its current 23 field and four pipe controls pass. |
| 843 | Original cost sample and the adoption decision are recorded separately. | `0737dbf0` records the execution sample. Decision `0117` limits recurring execution to staged eligible cards and named checks for changed shared readers. |
| 922 | Parser scope implemented in the common reader. | `3270c551` fixes the primitive and re-runs the original group. Current quote-form controls pass. |
| 941 | Cost and execution policy completed in order. | `0737dbf0` measures the historical sample and `77b97565` lands the staged-card step. Its current self-test passes fourteen cases. |
| 1054 | Escape and redirect interpretation repaired. | `882414ac` records the focused replay and its clean-tree comparison. The related prose-arrow work was handled separately by `0507295a`. |
| 1075 | Challenged readouts were re-measured and corrected. | The `.9` record retains separate verdicts for the five historical findings. Current quoting and expectation checks pass. |
| 1178 | Remaining escaped patterns were repaired as separate work. | `f659c802` repairs the fields and `56cc2c25` corrects the earlier sample and count. |
| 1238 | First command-region group and second defects repaired. | `3b43dcf8` records the reproduced distinction and the executed fixes. The maintained checks still distinguish executable text from its annotation. |
| 1359 | Dated observations and current instrument scope separated. | Decision `0114` records the publishing rule. The current `0099` field reports a measured total and the unchanged budget basis. |
| 1370 | The original deleted-script and quoting problems were repaired. | `0d3beaca` records the original result. `.2au` owns the new check-list drift reproduced at line 820. |

### Semantic introspection review

Source `docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 70 | Support query delivered. | `63d26229` records the design. `cc2b5bcb` and `e7fa265c` supply the graph traversal and tool. The current seed-7 `o_0` request returns one support cone. |
| 213 | Flop dependency design and delivery resolved. | `f84af48b`, `21a8ee22` and `fd8aa7c6` record design, core and wire delivery. The current complete seed-7 sequential configuration returns 32 entries. |
| 249 | Memory provenance delivered for all retained memory forms. | `221d7462`, `305b5a59` and `fd0852ac` close the original scope. The current tool reports simple dual port, asynchronous read, byte write with byte-enable support, and true dual port with `port_b` in separate runs. |
| 285 | FSM provenance delivered. | `cabe6962`, `54990673` and `ce865605` record design, core and wire delivery. The current complete seed-7 request returns one three-state Gray-encoded FSM and its `sel` support. |
| 422 | Parent-side instance bindings delivered. | `ef16fbac` and `ea28272a` implement the extension. The seed-42 design returns `u_0` and `u_1`. `u_0` has clock, reset and two data bindings. |
| 537 | Forward path witness delivered. | `e0e7b8ee`, `03b29a74` and `4bb18223` record the design and both implementation slices. For `node:4` at seed 7, `reach_path` returns one step, `not`, and the same output reached in `node_reach`. |
| 566 | Corrected field census was a dated diagnostic. | `c6361a44` records the campaign finding. `5dfb3444` corrects the bounded search and adds explicit flat-lane metrics. |
| 568 | Flat motif metrics are live. | Four seed-3 CLI runs each report schema 1.75 and a single module. The default has five zero counters. Enabling FSM, memory and aggregates separately gives one FSM, one memory and two projected sides respectively. |
| 569 | Flat motif delivery and regression checks have a record. | `5dfb3444` carries the five added counts and their distinct nonvacuous controls. The four current CLI runs recheck the public fields without needing the historical compiler output. |
| 694 | Historical frontier resolved. | Both `.12b` children are done in the retained tree. The later `.17` is the recorded frontier. |
| 794 | Binding decision implemented across the parent boundary. | `1933d2ad` specifies the parent `NodeRef` derivation and child name lookup. The live `u_0` reply uses both primary-input and gate drivers and includes the actual bound control signals. |
| 915 | Top-module memory scope retained. | `design_memory_provenance` delegates to the top module. The current wire contract keeps the top-level query scope, with per-child query expansion eligible for the existing `.17` design review. |
| 926 | Fifth relation and its surface landed. | `f84af48b` owns the design, `21a8ee22` the pure graph, and `fd8aa7c6` the tool. A live result for `flop:0` includes its own index among its predecessors. |
| 1033 | Proposal became active and delivered. | `a31bf94b` and decision `0011` activate the lane and define the first relation. The earlier order of activation is historical. |
| 1038 | First query choice resolved. | Decision `0011` and `.1` pick `output_support`; the current registry retains it as the default. |
| 1077 | Initial analysis document and tool landed. | `e7fa265c` records the historical schema 1.3. Current `tools/list` advertises fourteen queries, and the original query returns schema 1.75. |
| 1124 | Five metric counters remain addressable. | `5dfb3444` lands the counters and shared derivation. The four current flat runs confirm all five keys and the per-module scope. |
| 1142 | Flat-lane reporting defect fixed. | `5dfb3444` closes `.16`. The current seed-3 FSM and memory examples return nonzero per-module counts directly. |

### Unused-signal-bits follow-up review

Source `docs/tasks/UNUSED-BITS-OF-SIGNAL.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 271 | Attribution correction landed. | `4c64ce18` reports two sufficient passes, with separate control and treatment population counts. The current attribution self-test confirms both arms are parsed and empty output has a floor. |
| 367 | Difference between the IR and emitted-text predicates settled. | `9c5db119` and decision `0120` record the original comparison. The present emitter and IR counter test passes. |
| 373 | Construction constraint delivered. | `113b5ec6` records the decision, `740467ae` puts the constraint in construction, and `86163eb5` repairs selectors made constant by later passes. The builder control passes. |
| 380 | Previously deferred unread registers attributed. | `ee82e6bb` traces all 16 sampled flops to readers removed by the same fold. The historical five were an earlier count. |
| 386 | Default decision has an explicit owner. | `KNOB-ERGONOMICS-AND-PRESETS.6` owns corpus costs and the owner ruling. On the current CLI both defaults are zero and explicit zero emits the same 108,300 bytes at seed 7. |
| 391 | General narrowing proposal has an explicit disposition. | Decisions `0118`, `0119` and `0131` preserve its premise, measured reach and replacement. The shipped knobs and remaining sampled classes are documented without a claim of zero warnings. |
| 395 | Acceptance and diagnostic scopes remain distinct. | The current Verilator adapter builds `--lint-only` with optional language selection. The book names `-Wall` for its measured warning attribution. |
| 409 | Slice source treatment delivered as measured. | `7d87470d` records the three historical arms and tests. The current builder and live sweep tests confirm opportunities and actual reuse. |
| 414 | Finalization repair delivered and checked. | `86163eb5` records the 40-seed result, existing controls and two discovered builder issues. Current CLI fold counters go to zero at seeds 1, 7 and 42 with the knob enabled. |
| 415 | Full-population experiment saved in an authored record. | `723a4b50` and decision `0124` use the emitted population and record the scoped counts. All nine current residue census controls pass. |
| 416 | Counter shares the emitter condition. | `eac7cacc` implements the shared condition. The current emitted-text comparison test passes. |
| 418 | Original constructor guarantee and later repair both have evidence. | `740467ae` tests the shared selector. The current builder test passes and the public sample reproduces the reduction. |
| 435 | Implemented successor is recorded. | `723a4b50` adds the current census and decision. `86163eb5` executes the resulting `.4a1a1` repair. |
| 441 | Both branches of the decision have completed owners. | `113b5ec6` records the implementation split. `.4a` closes and `ee82e6bb` completes `.5` attribution. |
| 466 | Claimed zero-fold sample is historical evidence. | `86163eb5` records the 40-seed check at the original revision. The current three-seed quick comparison covers the same enabled setting. |
| 468 | Population distinction is recorded and checkable. | `723a4b50` separates forced fixtures from emitted population. The current self-test refuses missing inputs and an impossible fold count. |
| 501 | Ruling and follow-up are complete. | Decision `0122` intentionally applies the treatment before construction. `.4a1a1` verifies the later repair and `.5` traces the remaining class. |
| 528 | Worktree disposition and product response are both recorded. | `adb07e5a` preserves the obsolete implementation's analysis, `31f9fe3e` records removed registrations and decision `0041` records custody. The later treatment and counters are covered above. |

### Overflow instrumentation record review

Source `docs/tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 7 | Owner pause remains in force. | Decision `0050` and the tree metadata record the pause. The generated index shows `deferred`. `.4` stays pending behind the pause, and `.9` has since been superseded. The maintained frontier row still labels `.4` as next. |
| 161 | Historical snapshot duplication led to a delivered replacement. | `0860b85c` records the token measurement. Decisions `0042` and `0050`, `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c2` and the current four-field pointer account for the original surfaces. |
| 240 | Standing directives relocated with recorded authority. | `4f3d5082` and `0041` record the original authorization and destinations. `6dbe0668` is the latest cadence decision in this tree's history. |
| 246 | Fact-card relocation delivered. | `6c0c9537` and the Verification Log name the twelve authored cards and retained references. The current memory check verifies the resume shape and knowledge index. |
| 247 | Byte-size obligation discharged. | `6c0c9537` records 6,037 B at the original step. `e8016177` installs the cap. The current pointer has seven lines and 429 B and passes the check. |
| 261 | Measurement gave the rendering defect its own work. | `bb446fcf` records the long-line census, structural table limitation and handoff to `.7` and `.8`. Both follow-ups are closed. |
| 268 | The table repair and its check landed. | `6b00357b` records the three original classes. The current table check parses 7,432 rows in 880 tables and accepts only its four recorded short-row exceptions. |
| 282 | Mixed index reshaping delivered by its successor. | Decision `0042` records the one-frontier contract. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10c2` owns and completed the original `.9` work. |
| 283 | Supersession has a completed owner and durable link. | The task marks `.9` superseded and names the delivered successor. Its commit subject is resolvable in the current Git history. |
| 306 | Relocation authority and evidence retained. | `4f3d5082` records the historical counts and preserves the owner's directives through `0041`. |
| 307 | Historical memory and card counts belong to the baseline. | `6c0c9537` records both measurements. The current resume field policy is decisions `0050` and `0051`. |
| 309 | Table structure finding has a completed remediation. | `bb446fcf` measures the cases. `6b00357b` fixes rendering, and the current table check verifies the tracked Markdown census. |
| 432 | Measurement, rendering repair and classification have separate owners. | `.6`, `.7` and `.8` landed in `bb446fcf`, `6b00357b` and `567d2846` respectively. |
| 450 | Registry boundaries retained. | `e8016177` installs the memory cap inside `MEMORY-ARCH`. The current registry still owns table rendering through `TABLE-RENDER-FIDELITY`. |
| 479 | Original relocation and proof recorded. | `6c0c9537` has the historical token comparison, measured bytes and knowledge-card change. Current verification uses the shorter resume pointer and generated index. |
| 480 | Historical directive trace is durable. | `4f3d5082` and decision `0041` carry the full reference and verbatim owner text. The memory pointer samples only current resume state. |
| 491 | Commit locator and retained-token evidence resolve. | `6c0c9537` resolves within the current append-only history. The shortened pointer and separate fact cards remain. |

### Cone function decision review

Source `docs/decisions/0016-structured-emission-fifth-surface-cone-function.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 27 | Fifth surface activated and delivered. | `46a377e2` chooses the surface after the wide-lane loop. The `.10a` design and three `.10b` commits close the work. |
| 57 | The richer-cone follow-up is delivered. | Decision `0012` supplies the original narrow function design. `081583d7` emits the longer cone. |
| 132 | Tool-clean claim has a dated sample scope. | Decision `0016` records the original probe's versions and cases. The current book seed passes Verilator and Icarus in both modes, and all 4,096 input patterns agree in Icarus. |
| 137 | The live source was an existing graph cone. | `081583d7` projects roots and their single-use interiors. The current output shows the same XOR and subtract inline and in a function. |
| 155 | Separate default-off control delivered. | `2d3a0ca9` fixes `cone_function_emit_prob`. The current `--introspect` result switches from zero to one at the book example, and explicit zero matches the default output. |
| 210 | Multi-output task delivered in a later surface. | Decision `0025` and `cae38ceb`, `ca2ffb79` own the sixth surface. `68aeea24` and `f6c9c1a0` deliver and document wider groups. |
| 217 | Nested generation later acquired a qualified carrier. | `STRUCTURED-EMISSION-EXPANSION-2.1a` picks its own source. `9bc3ed15`, `f9e9b59b` and `26bfdb3e` implement and document the separate tenth surface. |
| 222 | Interface and modport remain deferred. | `STRUCTURED-EMISSION-EXPANSION-2.2` records the later ruling and downstream unblock condition. The original observation is historical. |
| 244 | Default behavior and optional projection are both observable. | With the book settings, explicit zero and the omitted knob emit the same 319 bytes. Setting the knob to one emits the documented function, resulting in 493 bytes. |
| 247 | Multi-statement function closes the original proposal. | The current file matches the documented declarations and assignments. All 4,096 input combinations match the inline expression. |
| 260 | Knob name and selection unit pinned. | `2d3a0ca9` records the name and selects qualifying roots. `081583d7` implements the default-off behavior. |
| 263 | Interior admissibility and shared fan-out resolved. | The live tests cover single use, shared use, sibling marks, memory and FSM readers, and a root with no eligible interior. |
| 267 | Function-local order and naming delivered. | `081583d7` implements the pure cone walk and emits the ordered locals. On seed 4 the local `xor_0` precedes its consumer. |
| 269 | Sibling interaction has a maintained order and tests. | The book's pass-order section and current source define the sibling sequence. The cone test rejects a marked sibling gate. |
| 271 | Dedicated gate and telemetry delivered. | `015a09b7` adds `--cone-function-gate` and `num_emitted_cone_functions`. The switch and live schema 1.75 counter still reproduce. |
| 302 | Precedents and follow-up scope remain navigable. | The current book connects the two function surfaces and describes the retained single-use, shared-use, and sibling boundary rules. |

### App integration record review

Source `docs/tasks/AGENT-APP-INTEGRATION.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 73 | Local Kimi Code CLI trial recorded. | `275a8438` retains the tested version, stdio configuration, seed and validation result. The current book distinguishes the installed CLI proof from desktop UI verification. |
| 87 | Native package trials completed. | `2af794f7` records the macOS and Linux archives, versions and extracted commands. The book explains source installation and tagged archive selection. |
| 121 | Public distribution stays deferred. | `.5` retains the publisher and route prerequisites. The current roadmap says the same. |
| 141 | Bounded validator diagnostics delivered. | `cb82683a` supplies the ordinary failure diagnostic. `2330e830` preserves captured output when a pipe stays open. The API reference describes the diagnostic in the tool entry. |
| 149 | Local milestone and subsequent repairs completed. | `f667c3fb` records the pinned verification. `2330e830`, `53b0595a` and `261a1b41` close its launcher follow-ups. |
| 176 | Pinned local post-repair results are historical. | `261a1b41` records the named continuation after the time cap and the completed local checks. The present scope verifies the release server without claiming a fresh desktop trial. |
| 192 | Hosted trial has a named deferred owner. | `.4.1` and decision `0144` retain the concrete hosted need as the trigger. The local preview continues to emit the documented example. |
| 193 | Publication route decision is still deferred. | `.5` remains deferred in the task and generated index. No public trial was part of this review. |
| 210 | Web and mobile coverage remain scoped questions. | The task distinguishes these installation questions from the verified local Kimi Code CLI route, and the book preserves the distinction. |
| 211 | Hosted operation and policy decision tracked. | `af94379c` and decision `0144` define the generation-only profile. The tree elects local delivery pending a concrete hosted need. |
| 212 | Desktop scope discussion retained. | `f667c3fb` records the four routes, the shared circuit view, and what an actual desktop trial would prove. The book marks desktop UI verification pending. |
| 213 | Visual-controls discussion retained. | `2330e830` records first-run controls, searchable expansion and per-knob explanations in the owning work record. |
| 217 | Local completion and rollout prerequisites remain separate. | The task records both completed local milestones and names both rollout leaves. The generated index shows the parent as deferred. |
| 226 | Local status and follow-up are reconciled. | `f667c3fb` records the 1,437-test run and the three client trials. `.10` later closes the two launcher issues. The ordinary current server and CLI agree on the seed-42 artifact. |
| 231 | Failure diagnostic path was delivered and verified. | `cb82683a` records both revisions and workspace cleanup. `2330e830` and `53b0595a` extend the result through the descendant cases. |
| 246 | Original milestone commit resolves. | `f667c3fb` is present in the current history and joins to the completed `.9` leaf. |

### Book paragraph record review

Source `docs/tasks/BOOK-PARAGRAPH-BLOBS.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 70 | The original readability change and later book test repair landed. | `df7bc6e7` records whitespace-normalized proof and `CI-GATE-HEALTH.3` owns the two unlabelled example fences. The current pinned book gate built the book during `.2bf`. |
| 107 | The three successor repairs are complete. | `a385b763`, `afb98473` and `d825eb46` implement `.3a`, `.3b` and `.3c`. The old split status still names `.3b` as pending. `NOTHING-LEFT-HANGING.4` owns this discrepancy. |
| 115 | The removed duplicate registers have canonical destinations. | `a385b763` checks bank IDs, coverage names and rendered list membership. `0048` owns the link exception. |
| 266 | The list-continuation regression has its own check. | `df7bc6e7` repairs the indent. `d25bbe73` makes the rendered list signature and word-preservation tools reproducible. |
| 440 | The splittable IR paragraph was fixed inside its list item. | `afb98473` checks preserved words and unchanged list membership in `ir.md`. |
| 579 | The relative Markdown rewrite is covered. | `0046` documents the rewrite. The current link controls reject a relative escape and allow absolute URLs. |
| 604 | Absolute-link checking scope is recorded. | `0048` documents the accepted dependence on repository URLs. The local link controls treat the URLs as external. The historical HTTP checks are dated evidence. |
| 628 | The old convention claim was corrected. | `30a03464` records the narrow subsequent exception and leaves the incidental-reference rule in effect. |
| 656 | The paragraph-size decision is settled. | `9090ed89` records the owner's unbounded-content decision. The prose census is available on demand. |
| 660 | The print page follows chapter edits. | `scripts/book_prose_census.py` excludes the generated `print.html`. Its source chapters carry the readability repairs. |
| 663 | The two metric cells and query descriptions were accounted for. | `afb98473` accepts the metric lookup cells. `d825eb46` moves the query prose out of its table cell. |
| 669 | The remaining roll-calls received structural repairs. | `afb98473` converts the architecture roll-call. `d825eb46` restructures the analysis reference. |
| 676 | The source check remains useful with a scoped correction. | `reverify_paragraph_split.py --self-test` passes its nine controls. Six of 3,462 current breaks are flagged solely because the next line is an annotation before a fence. `.2bh` owns the correction. |
| 751 | The historical before-and-after proof is retained. | `df7bc6e7` reports the original measurements. `afb98473` then corrects four sentence breaks and verifies list membership. |
| 814 | Linking and list conversion followed the measured case. | `a385b763` removes three duplicate blocks. `afb98473` preserves the unique clause sequence in the remaining roll-calls. |
| 849 | The baseline instrument and follow-ups are accounted for. | `d25bbe73` promotes the corrected rendered census and list controls. `afb98473` fixes the original sentence splits. `CI-GATE-HEALTH.3` records the two code-fence repairs. |

The adopted containment policy describes the shared registry's `shipped_behavior`
record. ANVIL's local `book` record uses `maintained_reference` and
`fixed_aggregate_target: inapplicable`, with an explicitly unbounded prose
role. `POLICY-SOURCE-SYNC.3` owns checking the local registry mapping when the
deferred containment obligations resume.

### Advanced motif record review

Source `docs/tasks/PHASE-6-ADVANCED-MOTIFS.md` at `57360955`.

| Line | Disposition | Evidence |
| --- | --- | --- |
| 33 | The optional clock scope received a later owner. | `MULTI-CLOCK-CDC` delivered clock promotion and synchronizers. The Roadmap still defers general handshakes. |
| 65 | Memory IR and reachability are delivered. | `244cabd0` added the memory leaf. The current round-trip, reachability and opacity tests pass. |
| 93 | Memory closure has a dated result. | `8836522c` records the 219-scenario result. The inventory classifies the original report as unavailable. |
| 105 | FSM design and later Mealy scope have owners. | `4dddf0eb` records the Moore design. `CAPABILITY-BREADTH-EXPANSION.2b` delivers the Mealy extension. |
| 161 | The original single-clock boundary is historical. | `MULTI-CLOCK-CDC` records the subsequent opt-in domain addition and unchanged default. |
| 213 | All FSM delivery slices landed. | `ef0eef7b`, `9ee52855`, `725e7fc1`, `5db4ac92` and `13faa779` account for the split. |
| 272 | Both legacy memory ports still infer memory. | Seeds 0 and 1 each produce one `$mem_v2` and pass lint and both current synthesis modes. |
| 278 | The memory-design rationale remains traceable. | `ab491a8c` owns the original templates and inference probe. The latest CLI confirms both shapes. |
| 280 | All three FSM encodings still lower. | Seed 4 emits binary, 2 emits one-hot and 0 emits Gray for `--fsm-prob 1`. All pass the current downstream checks. |
| 304 | The original FSM probe remains historical evidence. | `4dddf0eb` has the design and `725e7fc1` adds the focused structural proof. |
| 310 | The scope of the historical memory gate is explicit. | `8836522c` records the Phase 4, 5 and 5b checks. The current sample checks scope themselves to the two legacy forms. |
| 322 | The FSM design change is identifiable. | The exact subject resolves to `4dddf0eb`. The subsequently implemented and verified slices remain in history. |
| 368 | Memory compaction still preserves its source cones. | The current focused test protects the write data and the other dependency cones. |
| 442 | The gate and later extension are accounted for. | `13faa779` closes the original Moore milestone. The Mealy decision and implementation live under `CAPABILITY-BREADTH-EXPANSION.2`. |
| 567 | Both historical milestone promotions landed. | `8836522c` promotes memory and `13faa779` closes Phase 6 with FSM coverage. The reports are unavailable. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `NOTHING-LEFT-HANGING.1 — measure unfinished-record candidates` | Add a repeatable census and bounded manual measurement as the input to triage. |
| `.2a` | `NOTHING-LEFT-HANGING.2a — review the first structured-emission records` | Record five dispositions against the pinned source and preserve the sealed record. |
| `.2b` | `NOTHING-LEFT-HANGING.2b — review function and loop follow-ups` | Review twelve more blocks and assign the slice-aware function proposal. |
| `.2c` | `NOTHING-LEFT-HANGING.2c — reconcile authored reviews with the census` | Join authored reviews to exact baseline locators and derive the next remaining row. |
| `.2d` | `NOTHING-LEFT-HANGING.2d — resolve earlier loop and task records` | Add 17 verified dispositions for earlier structured-emission work. |
| `.2e` | `NOTHING-LEFT-HANGING.2e — review early containment records` | Add eight dispositions and preserve the original sealed record. |
| `.2f` | `NOTHING-LEFT-HANGING.2f — review task groups and mux projections` | Record 24 dispositions for task groups and mux projections. |
| `.2g` | `NOTHING-LEFT-HANGING.2g — review containment and archive follow-ups` | Add fourteen reviewed containment and archive records. |
| `.2h` | `NOTHING-LEFT-HANGING.2h — verify the deferred owner roster` | Match the deferred frontier to declared leaves and reconcile the reviewed range. |
| `.2i` | `NOTHING-LEFT-HANGING.2i — review frontier and rollover records` | Add twenty reviewed entries and preserve existing owners and sealed source. |
| `.2j` | `NOTHING-LEFT-HANGING.2j — review priority-chain delivery records` | Record 25 dispositions, including the later four-state selection correction. |
| `.2k` | `NOTHING-LEFT-HANGING.2k — review bounded index adoption records` | Reconcile fifteen records with the current collection checks and successor owners. |
| `.2l` | `NOTHING-LEFT-HANGING.2l — review containment and archive ownership` | Record 18 dispositions and schedule the reproduced archive catalogue omission. |
| `.2m` | `NOTHING-LEFT-HANGING.2m — verify the archive catalogue` | Check that every tracked archive descriptor has exactly one link in the catalogue. |
| `.2n` | `NOTHING-LEFT-HANGING.2n — review ledger and roadmap records` | Add fourteen dispositions and confirm the ledger index still reproduces. |
| `.2o` | `NOTHING-LEFT-HANGING.2o — review command verification repairs` | Record 18 dispositions and verify the current runner and its two diagnostic censuses. |
| `.2p` | `NOTHING-LEFT-HANGING.2p — review index and registry follow-ups` | Reconcile 21 entries and verify the current task index and lane inventory checks. |
| `.2q` | `NOTHING-LEFT-HANGING.2q — finish the sealed emission review` | Complete the original structured-emission record and assign the current multi-output wording correction. |
| `.2r` | `NOTHING-LEFT-HANGING.2r — describe multi-output task groups` | Correct the stale pair wording in help, reports, source descriptions and documentation. |
| `.2s` | `NOTHING-LEFT-HANGING.2s — review CI and scratch repair records` | Add nineteen dispositions and verify the current workflow parser and tool pins. |
| `.2t` | `NOTHING-LEFT-HANGING.2t — review containment claim records` | Reconcile nineteen records with current diagnostic behavior and deferred owners. |
| `.2u` | `NOTHING-LEFT-HANGING.2u — review containment verification` | Reconcile 25 verification records and confirm current checks and archive identity. |
| `.2v` | `NOTHING-LEFT-HANGING.2v — review fourth-part containment records` | Add 19 dispositions and verify the current containment and measurement checks. |
| `.2w` | `NOTHING-LEFT-HANGING.2w — review release and RTL checks` | Record 15 dispositions and verify release tracing and Action inputs. |
| `.2x` | `NOTHING-LEFT-HANGING.2x — review unused-signal-bit records` | Add 25 dispositions and verify the maintained slice and decision-operand controls. |
| `.2y` | `NOTHING-LEFT-HANGING.2y — review command verification follow-ups` | Add 19 dispositions and schedule the reproduced table-rendering issue. |
| `.2z` | `NOTHING-LEFT-HANGING.2z — count Markdown table cells correctly` | Check the complete cell list, correct the diagnostics and document where the heading belongs. |
| `.2aa` | `NOTHING-LEFT-HANGING.2aa — review structured emission follow-ups` | Finish the successor review and register the reproduced guidance defect. |
| `.2ab` | `NOTHING-LEFT-HANGING.2ab — describe emission pass overlap` | Sync the guide, book, fact card and matrix descriptions with the existing pass order. |
| `.2ac` | `NOTHING-LEFT-HANGING.2ac — review workflow audit repairs` | Reconcile 36 entries against their owning changes and confirmed check scope. |
| `.2ad` | `NOTHING-LEFT-HANGING.2ad — review capability breadth` | Account for 32 records and own the reproduced guidance and shift-warning findings. |
| `.2ae` | `NOTHING-LEFT-HANGING.2ae — clarify Mealy FSM guidance` | Document the two consumers of the selector and the distinction between definition and instance counts. |
| `.2af` | `NOTHING-LEFT-HANGING.2af — review CI gate follow-ups` | Review 30 records and verify the current pin and scratch controls. |
| `.2ag` | `NOTHING-LEFT-HANGING.2ag — finish second containment review` | Reconcile 29 historical records with delivered checks and continuing owners. |
| `.2ah` | `NOTHING-LEFT-HANGING.2ah — review enumeration parity records` | Reconcile 28 records and check the maintained Rust and documentation pairs. |
| `.2ai` | `NOTHING-LEFT-HANGING.2ai — review trust-hardening follow-ups` | Confirm local tool behavior and trace historical checks and outstanding owners. |
| `.2aj` | `NOTHING-LEFT-HANGING.2aj — finish third-part containment review` | Account for the remaining ledger, Roadmap, bootstrap and ownership records. |
| `.2ak` | `NOTHING-LEFT-HANGING.2ak — review claim-verification adoption` | Account for the adopted policy, probes, controls and surviving work. |
| `.2al` | `NOTHING-LEFT-HANGING.2al — document current claim checks` | Correct book and policy descriptions of automated declaration checks and human review. |
| `.2am` | `NOTHING-LEFT-HANGING.2am — finish fourth-part containment review` | Account for the remaining part, reference and declaration records. |
| `.2an` | `NOTHING-LEFT-HANGING.2an — review coverage-steered generation` | Verify steering behavior and trace the original design, delivered scopes, and deferred schedule. |
| `.2ao` | `NOTHING-LEFT-HANGING.2ao — document current coverage steering` | Correct steering examples and explain the scope of observed coverage rates. |
| `.2ap` | `NOTHING-LEFT-HANGING.2ap — finish first-part containment review` | Account for the remaining registry, frontier and archive records. |
| `.2aq` | `NOTHING-LEFT-HANGING.2aq — review multi-clock generation` | Verify promotion, synchronizer shape and the delivered tool interfaces. |
| `.2ar` | `NOTHING-LEFT-HANGING.2ar — document the clock-domain crossing` | Describe the actual first stage and record the scoped simulator comparison. |
| `.2as` | `NOTHING-LEFT-HANGING.2as — bound differential simulator workers` | Set a one-worker limit on Verilator model builds in the shared comparison path. |
| `.2at` | `NOTHING-LEFT-HANGING.2at — finish command verification review` | Account for the remaining command records and register the reproduced evidence-card discrepancy. |
| `.2au` | `NOTHING-LEFT-HANGING.2au — repair resume-pointer verification` | Replay both direct checks and make incomplete evidence fail. |
| `.2av` | `NOTHING-LEFT-HANGING.2av — review semantic introspection` | Reconcile the original query records and register the current book and diagnostic repairs. |
| `.2aw` | `NOTHING-LEFT-HANGING.2aw — fix configured analysis examples` | Use complete configurations and verified payloads for all five examples. |
| `.2ax` | `NOTHING-LEFT-HANGING.2ax — document all analysis result arrays` | Link all fourteen worked examples and clarify the serialized result and path fields. |
| `.2az` | `NOTHING-LEFT-HANGING.2az — finish unused-signal-bit review` | Reconcile the remaining historical records and verify the current scoped behavior. |
| `.2ay` | `NOTHING-LEFT-HANGING.2ay — clarify analysis target errors` | Use the same precise error form for every analysis query. |
| `.2ba` | `NOTHING-LEFT-HANGING.2ba — align analysis knowledge cards` | Document continuous readers and omitted sinks, with focused reproduction commands. |
| `.2bb` | `NOTHING-LEFT-HANGING.2bb — review overflow records` | Reconcile the historical records and schedule the reproduced pause-status mismatch. |
| `.2bc` | `NOTHING-LEFT-HANGING.2bc — honor tree pauses in the task index` | Resolve frontier claims against both the tree pause and its leaf records. |
| `.2bd` | `NOTHING-LEFT-HANGING.2bd — review cone function delivery` | Trace the historical proposal to the shipped cone, its controls and the later surfaces. |
| `.2be` | `NOTHING-LEFT-HANGING.2be — review local app integration` | Verify both current local routes and own the reproduced replay expectation drift. |
| `.2bf` | `NOTHING-LEFT-HANGING.2bf — fix local app replay expectations` | Derive the seed-42 artifact from the CLI that shipped with the server and verify all local clients. |
| `.2bg` | `NOTHING-LEFT-HANGING.2bg — review book paragraph records` | Account for the original readability work and schedule the reproduced diagnostic correction. |
| `.2bh` | `NOTHING-LEFT-HANGING.2bh — recognize annotated code boundaries` | Handle the annotation boundary and retain a control for real breaks around prose comments. |
| `.2bi` | `NOTHING-LEFT-HANGING.2bi — review advanced motif delivery` | Trace the delivered memory and FSM scopes and assign the reproduced hierarchy count defect. |
| `.2bj` | `NOTHING-LEFT-HANGING.2bj — count sequential leaf definitions` | Count retained state in leaf definitions. |

## Changelog

- `2026-11-06`: Created from the owner's directive.
