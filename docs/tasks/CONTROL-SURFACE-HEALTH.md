# CONTROL-SURFACE-HEALTH: four controls are RED on the unmutated tree, and every candidate owner is terminal

## Metadata

- Tree ID: `CONTROL-SURFACE-HEALTH`
- Status: `done`
- Roadmap lane: Workflow / gate quality — the control surface
- Created: `2026-08-28`
- Last updated: `2026-12-06`
- Owner: repo-local workflow

## Goal

`python3 scripts/sweep_controls.py` reports **zero RED** on an unmutated tree, so that every
negative control in this repository is able to discriminate the thing it was written for.

## Non-Goals

- **Not a proposal to delete a failing control to reach zero.** `CLAIM_VERIFICATION.md` §7
  item 4 admits *fix or delete*, but a deletion is a ruling with its own argument — a control
  removed because it is inconvenient is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1
  disqualifies, arriving through the back door.
- **Not a reopening of the containment adoption.** Two of the four subjects are containment
  instruments, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5` is capped by
  [`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)
  §(c), which reopens it only when a **registered** check goes RED. A control is not a
  registered check, so that cap is untouched and this tree is the owner instead.
- **Not a proposal to register `sweep_controls.py` as a doctrine.** Its own docstring declines
  that on measurement — the timing column is nondeterministic and several members cost 30–80 s
  — and `DOCTRINE_ENFORCEMENT.md` §4(3) forbids a nondeterministic gate. Whether anything
  *else* should re-run it is `.5`'s question, asked after the four are green.
- **No `src/` change.** Workflow/instrument only ⇒ DUT byte-identical.

## Acceptance Criteria

- Each of the four REDs below is either **repaired** (the control fires on its subject and
  stays silent on the unmutated tree) or **deleted with a recorded argument** naming what
  coverage went with it.
- Every repair is proved by the control itself going green *and* by the row still firing on
  its mutation — a row that passes because it stopped asserting anything is the vacuity
  `DOCTRINE_ENFORCEMENT.md` §9 measures.
- `scripts/sweep_controls.py` reports `RED (0)` on a quiescent tree, and the run that says so
  is recorded with its wall-clock and its member count.
- `.5` states whether anything re-runs the sweep, with the by-product route considered first.

## Task Tree

- ID: `CONTROL-SURFACE-HEALTH`
  Status: `done`
  Goal: `Every negative control in the repository can discriminate its subject on an unmutated tree.`
  Children: `.0` (register the tree), `.1`–`.4` (one per standing RED), `.5` (decide whether anything re-runs the sweep), `.6` (the hand-rolled-restore class), `.7` (separate Git fixtures), `.8` (task-index shard fixture)

- ID: `CONTROL-SURFACE-HEALTH.0`
  Status: `done`
  Goal: `Register this tree: four controls are RED on the unmutated tree, nothing re-runs the sweep that finds them, and every tree that might have owned them is terminal.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, and docs/TASK_TREE.md carries its row. The four REDs are named with their exact failure text, and their causation is proved rather than assumed.`
  Verification: `FOUND BY RUNNING THE INSTRUMENT THAT EXISTS FOR EXACTLY THIS, on a quiescent tree, as TOOLBOX.md requires: python3 scripts/sweep_controls.py, 70 executables (control 29, probe 5, selftest 36), 577.3 s. Verdict RED 4, BROKEN 0, NO-RUN 0, DISAGREEING 0, LEFT-THE-TREE-DIRTY 0. CAUSATION PROVED, NOT ASSUMED, because the sweep ran while an uncommitted slice was in the tree and TOOLBOX.md records that a contaminated sweep reports named failures that look exactly like findings: all four were re-run inside a clean git worktree detached at HEAD (9c684b2) and ALL FOUR REPRODUCED with identical counts — 18 passed / 2 failed, 26 rows / 1 failed M1, the same USER_GUIDE.md floor, the same IndexError. So none is caused by the slice in flight, and all four predate it. OWNERSHIP SEARCH RUN RATHER THAN ASSUMED: the five trees naming these scripts are CLAIM-VERIFICATION-ADOPTION (done), NEGATIVE-CONTROL-MODE-FIDELITY (done), WORK-UNIT-ID-DOMAIN-GAP (done), LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4 (sealed) and -5 (deferred but capped by 0104 (c), which reopens only on a REGISTERED check going red — a control is not one). Every candidate owner is therefore unavailable, which is why this is a first mechanism and not a second.`
  Commit: `CONTROL-SURFACE-HEALTH.0 — register four controls RED on the unmutated tree`

- ID: `CONTROL-SURFACE-HEALTH.1`
  Status: `done`
  Goal: `Repair or retire control_debt_declarations.sh rows G and M, which fail for two DIFFERENT reasons.`
  Acceptance: `Row G reports "the mutation never landed (negative_control apply)" — negative_control.sh exit 9, the experiment did not run, which per 0047 is a fact about the CARRIER and not about the check. Its stated subject is "a navigation verdict naming an axis the pinned baseline does not breach", so the likely cause is that the pinned baseline moved and the row's premise went with it — 0072's finding that rung R1 protects a fixture's INPUT and never its PREMISE, which is the exact class CLAIM-VERIFICATION-ADOPTION.1c repaired in four other controls. Row M expects fires and observes silent on "an EMPTY debt on a surface inside every target: the phantom AND the falsy-{} leg", which is a different failure: the check is silent where the row says it should speak. Each must be diagnosed separately and neither may be repaired by weakening its assertion; a row that passes because it stopped asserting anything is DOCTRINE_ENFORCEMENT.md §9's vacuity. State for each whether the CHECK regressed or the ROW's premise expired.`
  Verification: `2026-12-06. Baseline in a private repository fixture passed 18 rows and reproduced both recorded failures. G's literal index_depth=over-target no longer matched. M inserted a duplicate transition_debt key in COMMIT.md, and JSON kept the existing later value. G now selects an actual navigation debt and adds one unbreached axis, then requires the exact pinned-baseline mismatch. M selects a measured healthy sized surface with no prior debt and requires the phantom-debt and omitted-fields diagnostics. The current cases select docs/AGENT_INTROSPECTION_SCHEMA.md and docs/evidence/ respectively. Both premises had expired. The production checker already reports each condition. All 20 rows passed on the repaired private checkout, with registry bytes restored. Bash syntax and pinned mdBook passed.`
  Commit: `CONTROL-SURFACE-HEALTH.1 — derive the debt control fixtures`

- ID: `CONTROL-SURFACE-HEALTH.2`
  Status: `done`
  Goal: `Repair control_task_index.py row M1 — a rollover link that resolves in one direction and not the other.`
  Acceptance: `M1 expects (True, True, 90) and observes (False, True, 90): "every rollover link resolves in BOTH directions (5 chain links, 6 members in a chain), and every other member reports none". The FORWARD direction fails while the reverse holds, and the member count is unchanged, so this is a broken link and not a miscount. docs/tasks/TEMPLATE.md fixes the contract — a sealed tree carries Sealed: and Successor:, the successor carries Continues:, and ENUMERATION-PARITY holds both against docs/TASK_TREE_INDEX.md's Continuation column — so the repair must say WHICH link is one-directional and whether the defect is in the tree files or in the row's expectation. Note the ordering hazard: ENUMERATION-PARITY is green today, so whatever M1 sees is something the parity pair does NOT assert, and finding that gap is the leaf's real output.`
  Verification: `2026-12-06. Replayed the M1 code from 9c684b2 and 740d3186 over the continuation cells derived from each revision's task metadata and checked against its index blob. The former reproduced (True, True, 90) expected and (False, True, 90) observed; the registration revision reproduced the same mismatch with 91. The old Python and shell extractors both omitted LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5's link-form Continues field, while its predecessor named its successor. 3b43dcf8 (REVERIFY-EXECUTABILITY.6c2) fixed both readers. The earlier 97bb4702 change fixed a distinct M1 parsing error for members with two links. The current control passed M1 with five reciprocal links involving seven members and 111 unlinked members, and the live enumeration gate passed. No second implementation repair is needed.`
  Commit: `CONTROL-SURFACE-HEALTH.2 — verify the historical rollover repair`

- ID: `CONTROL-SURFACE-HEALTH.3`
  Status: `done`
  Goal: `Discharge collection_bound_operation_probe.py's floor: USER_GUIDE.md is selected by the registry as a collection but carries no RETIREMENT entry.`
  Acceptance: `The floor's own words are "a collection whose retirement state nobody has described cannot be measured, and skipping it would report a smaller class than exists" — so it is a FLOOR firing correctly on a missing declaration, not a broken control, and the repair is in docs/live-doc-registry.json rather than in the probe. Must decide what USER_GUIDE.md's member-bound operation actually IS before writing one: it is a maintained_reference whose length tracks the product surface (0040 class B2), so the answer may be that it has no retirement and that this must be DECLARED rather than left absent. A record with no limit is unmeasured, never compliant — the registry's own header — and the same rule applies to an absent retirement.`
  Verification: `DONE — AND THIS LEAF'S OWN ACCEPTANCE WAS WRONG, WHICH RE-DERIVING FOUND BEFORE EXECUTING IT. The acceptance said the floor was firing correctly and that "the repair is in docs/live-doc-registry.json rather than in the probe". It is the other way round. USER_GUIDE.md is kind: singleton, and its file_count unit is "top-level sections" — its own ## headings. This probe's three legs are ALL about a member LEAVING a collection: a retirement state it can be marked with, a removal history, and archive_terminal's "not needed in ordinary reading". A section is none of those; it is a PART, bounded by --partitions, and an archive transition was never its candidate bound. So the defect is in the SELECTOR, which filtered on file_count.status alone and never asked whether the record was a collection at all. MEASURED RATHER THAN ARGUED: 16 registry records carry an unbounded file_count, of which 6 are collections and 10 are singletons — the probe was asking a collection's question of ten files, and the floor trips on the FIRST unlisted path, so a singleton entering the registry looked exactly like a collection nobody had described. TWO REPAIRS, AND THE SECOND WAS ONLY VISIBLE ONCE THE FIRST LANDED. (a) The selector now requires kind == collection. (b) With the singletons out, TWO GENUINE COLLECTIONS were still unlisted — docs/doctrines/ and docs/toolbox/ — which had entered the registry after the RETIREMENT table was written and which the singleton noise was hiding behind. Both are recorded unrepresentable, and their reason is STRONGER than docs/evidence/'s: membership is held at exact parity in BOTH directions against a catalogue row set by ENUMERATION-PARITY (pair 12 for doctrines, pair 11 for toolbox), so a record exists IFF its row exists and "retired but still present" is a state the gate forbids rather than merely one nobody writes. CHECKED, NOT ASSUMED: neither collection carries front matter, a status: or a supersedes: anywhere. THE CONTROL WAS EXTENDED SO THE NARROWING CANNOT BE UNDONE SILENTLY: S8's constructed fixture gained a FOURTH record, a singleton with an unbounded file_count that must be excluded — without it, kind could be dropped from the selector again and every row would still pass. Its message also stopped naming a literal 3 that the fixture had just moved, which is the pinned-literal class WORK-UNIT-ID-DOMAIN-GAP.4 repaired across three other controls. RESULT: probe exit 0, 6 collections selected (docs/tasks 97, docs/decisions 113, docs/knowledge 97, docs/evidence 5, docs/doctrines 12, docs/toolbox 97), --self-test 16 rows 0 failed. HOW LONG IT STOOD RED: USER_GUIDE.md's file_count was declared inapplicable at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c2 on 2026-08-19, so the probe had been red for nine days under a green driver — it is not a registered check, and nothing re-runs it. That is .5's input, measured here rather than asserted there. bash scripts/check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean. One instrument; no src/, tests/ or examples/ ⇒ DUT byte-identical.`
  Commit: `this commit`

- ID: `CONTROL-SURFACE-HEALTH.4`
  Status: `done`
  Goal: `Fix the sweep's classification of reverify_0105_leg1.py, which crashes on argv[1] and is reported as RED rather than BROKEN.`
  Acceptance: `Two defects, and the second is the one that generalizes. (a) sweep_controls.py invokes the script with NO arguments and it raises IndexError on sys.argv[1]; either it takes a default or the sweep must pass what it needs. (b) THE CLASSIFIER: an uncaught Python exception exits 1, and 1 is the sweep's code for "the control ran and something failed" — so a crash is indistinguishable from a verdict, and this run reported BROKEN/UNKNOWN as 0 while holding a traceback. That is exactly the conflation TOOLBOX.md §6 records costing control_markdown_tables.sh four unearned PASSes, arriving in the sweep's own reader. A traceback on stderr is a cheap discriminator and there may be better; whatever is chosen must be controlled, because a classifier nobody has watched misfire is a self-tick.`
  Verification: `2026-12-06. The selected leg used to report RED with zero BROKEN on IndexError. An explicit exit 1 and an exception had the same classification, and a timed-out child with partial output caused TypeError in the sweep. The argumentless leg now runs a positive and a cross-module control, returns GREEN with two passing rows, and uses the same scanner as the explicit corpus caller. Running the previous and current explicit commands on two fixture files produced identical eight-field output (1 2 1 2 2 0 1 1). Widening the nested match to whole-file scope failed only the cross-module control. All 24 sweep self-test rows passed, including RED versus BROKEN, a traceback on stdout, and both partial streams retained at exit 124. Pinned mdBook built and tested, with no dead local links. This slice ran the single live member and the constructed checks. The full sweep remains part of .5.`
  Commit: `CONTROL-SURFACE-HEALTH.4 — distinguish failed checks from crashes`

- ID: `CONTROL-SURFACE-HEALTH.5`
  Status: `done`
  Goal: `Decide whether anything re-runs the control sweep, with the by-product route considered before any mechanism.`
  Children: `.5a` (baseline), `.5b`–`.5l` (findings), `.5m` (follow-up baseline and recurrence)
  Acceptance: `Deliberately LAST: deciding what re-runs a sweep while four of its members are RED would pin a schedule to a broken baseline. The sweep's own docstring already declines doctrine registration on measurement (nondeterministic timing, 30-80 s members, DOCTRINE_ENFORCEMENT.md §4(3)), so a mechanism here must be something other than a registered check — a COMMIT.md step like ci_verdict.sh and pin_freshness.sh, a periodic obligation, or recorded acceptance. Recorded acceptance is a legitimate outcome. Must state the measured cost of the class it would prevent: how long these four had been RED, which is derivable from git and is not asserted here.`
  Verification: `2026-12-06 preflight. The sweep lists 114 members. Four direct invocations create or write a separate Git fixture repository and are tracked in .7. The full baseline awaits those repairs. Measured from the commits introducing the specific causes to their repairs: debt G's removed literal 109 days 3 h (edaf62ac to 21ac320c), debt M's duplicate-key premise 108 days 21 h (f9d9122d to 21ac320c), the ignored link-form backlink 2 days 1 h (421d101 to 3b43dcf8), USER_GUIDE.md entering the collection probe about 9 days (f9d9122d to 22097218), and the argumentless replication probe 101 days 19 h (512d0b41 to 507a7394). These are source-state intervals, not a daily replay of every control. The final sweep at ff950563 ran all 115 members in 1,066.2 s. 113 passed, two required a subject, and no member failed, crashed, disagreed with its own verdict or left worktree changes. Existing registered checks and the staged-card reverify step provide change-scoped evidence, but can miss controls whose subjects change in separate commits. The measured intervals above show the cost of that gap. Keep change-scoped controls in ordinary work and run the complete sweep at a control-surface milestone. Accept the gap between such milestones without imposing a periodic job or per-commit sweep.`
  Commit: `CONTROL-SURFACE-HEALTH.5m — close the control sweep baseline`

- ID: `CONTROL-SURFACE-HEALTH.5a`
  Status: `done`
  Goal: `Measure the current quiescent sweep and assign every confirmed finding.`
  Verification: `2026-12-06. Ran all 114 commands at 96dca446 with conservative workers and a read-only Git guard, 31 controls, 23 probes and 60 self-tests. 1201.2 s, 9 RED, 3 BROKEN, 2 NO-RUN, 1 DISAGREEING and 0 dirty. The guard refused GitHub CLI remote discovery and the restore census linked worktree. The CI control passed all 18 rows after restoring its read-only lookup, and the restore census passed all rows with a private worktree of this repository. Of the original 114, that leaves 8 RED, 2 BROKEN and 1 DISAGREEING to repair. reverify_downstream_dump.py and reverify_run.py intentionally decline a bare invocation when no subject is named. Their explicit self-tests passed 6 and 14 rows respectively. The shard and wrapper repairs were green in the complete run. The ordinary checkout was clean afterward. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5a — record the quiescent control baseline`

- ID: `CONTROL-SURFACE-HEALTH.5b`
  Status: `done`
  Goal: `Restore demonstrated second-clock coverage in the motif profile or identify the generator contract that lost it.`
  Acceptance: `The generator profile smoke test S13 at 96dca446 found dataflow in 39/40 designs and no module with two reported clock domains. Reproduce the emitted circuits and their metrics through ordinary generation, compare the effective profile and the supported promotion conditions, and repair the actual cause. Keep a check that distinguishes a usable second-clock example from a feature that never fires.`
  Verification: `2026-12-06. Reproduced 0 promotions over 40 ordinary motif-max generations, with dataflow in 39. Forcing parent-side flops still gave 0 promotions over the same 40 seeds. The generator skips instantiated children once their clock ports are bound and requires a one-bit flop-driven output with an existing clock and reset for the eligible top or standalone module. Keep the hierarchical structure checks on the existing profile. The paired standalone control checks seed 42 against 2 explicit domains and 1 two-flop chain with promotion enabled, and 0 and 0 with it disabled. All 24 selected checks passed. The documented CLI command emitted two always_ff blocks using separate clocks, and Icarus accepted the generated design. Pinned mdBook built and tested. No generator or profile configuration changed.`
  Commit: `CONTROL-SURFACE-HEALTH.5b — verify standalone clock promotion`

- ID: `CONTROL-SURFACE-HEALTH.5c`
  Status: `done`
  Goal: `Compare the claimed synthesis cell population without binding it to private wire widths.`
  Acceptance: `reverify_0105.sh leg 4 reports a cell-count change on seed 4 at 96dca446. Both explicit stat tables show 2,480 cells with the same per-type counts and port bits. Only internal wire bits differ, 5,408 versus 5,407. Compare the intended synthesis evidence, require a nonempty report and show that a real histogram difference still fails. Repeat the ordinary nested-generate corpus check.`
  Verification: `2026-12-06. Read final stat JSON after synth -noabc and require a complete flat module report. Cell counts must sum to the histogram, and comparison includes cell types, port count and port bits. Five helper controls passed. Seed 4 actual reports retain the one-bit internal difference and agree at 2,480 cells. Changing one AND cell and one OR cell in a copy held the total while producing exit 1. Removing the report content produced exit 2. All six legs of the selected corpus passed in 125.0 s on Yosys 0.68+post, including 12 identical cell and port signatures, 36 unchanged Verilator warning comparisons and all 12 Icarus simulations with a failing bound-mutation control. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5c — compare synthesized cell histograms`

- ID: `CONTROL-SURFACE-HEALTH.5d`
  Status: `done`
  Goal: `Restore the constant-root measurement at the current initial picker call.`
  Acceptance: `constant_output_root_census.py S8b fails because its verbatim let binding predates the fallback reassignment in 1f9c5877. Confirm the condition describes the initial pick and not the final replacement. Prove the insertion lands exactly once and exercise the named measurement with its floor.`
  Verification: `2026-12-06. The old call-rate invocation exited 2 with substitution exit 9 in a copy of the committed sources. The initial picker binding is mutable so later fallbacks can replace it. The direct and combined probe insertions each matched their intended tags exactly once in the copy, with the initial tag ahead of the first fallback. All 18 selected checks passed. The renamed text describes initial picks and the JSON fields remain compatible. The isolated release measurement on seeds 2–3 read both calls, 0 literal picks and 0 constant-driven ports among 6 outputs. The fixture restored its original generator source byte-for-byte, rebuilt from that source and was removed. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5d — restore the initial root pick census`

- ID: `CONTROL-SURFACE-HEALTH.5e`
  Status: `done`
  Goal: `Bring the node-order attribution inventory up to date with module finalization.`
  Acceptance: `ir_node_order_attribution.py S6 reports cfg, check_module_ir and fold_equal_literal_muxes as unclassified. Reconcile calls with the actual candidate contract, distinguish non-mutating constructs from graph rewrites, and preserve the unknown-call floor. A private one-definition fixture also showed that the same-return group accepts a two-pass disable when only one target matches. A constructed Cargo exit 101 with a valid census line was accepted despite a subsequent test assertion. Require each requested mutation exactly once and a successful producing test in either measurement mode before using any counts.`
  Verification: `2026-12-06. The cfg attribute is metadata and the test validator borrows the module. The equal-literal mux fold replaces graph nodes, making it the sixteenth candidate. Before the fix a two-pass same-return expression accepted one matched definition, and the census accepted a printed result after a producer failure. All 12 selected controls now pass. Applying the real expressions to private copies of both Rust files inserted each of the 16 return guards once and restored the bytes. Missing and duplicate fixtures both gave exit 9. The failed-producer controls cover the ordinary reader and intern attribution, including restore on intern failure. The existing pinned release executable ran the actual 40-seed test successfully; the parser read 259 of 37,388 gates and the test reported all 260 late operands as constants. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5e — validate node-order measurements`

- ID: `CONTROL-SURFACE-HEALTH.5f`
  Status: `done`
  Goal: `Derive the authority control's index-depth mismatch from a current record.`
  Acceptance: `control_authority_declarations.sh B exits 9 at mutation setup because the selector pins index_entries to 29. Change the intended current record once and require the index-depth diagnostic. The same record's part description repeats the obsolete 29 while its measured index and summary contain 30 entries. Keep the chapter rule in the description and use the measured field for the count.`
  Verification: `2026-12-06. The historical selector at b86a14d5 carried the book's 29-entry declaration, which became 30 at 60377136. Derive the current depth from the book record, require a unique match beside its front-door path, and alter only the depth. The private fixture reported the exact expected book/src/ depth mismatch, declared 3 versus measured 2. All 38 selected tests passed. The fixture regenerated its indexes, restored the changed registry, and left the live Git index, registry, hook and summary byte- and mtime-identical. The live summary has 30 entries and the part description now names its chapter rule without maintaining a second count. Live containment and pinned mdBook passed.`
  Commit: `CONTROL-SURFACE-HEALTH.5f — derive the book depth control`

- ID: `CONTROL-SURFACE-HEALTH.5g`
  Status: `done`
  Goal: `Give the format control its own backup inventory.`
  Acceptance: `The live workflow's negative-control directory contains only .lock, which the formatter control counts as a leftover backup. A controlled staged-source list confirmed the empty override fell back to the live Git read. The missing-scope row also read a missing workflow helper because its checker was copied at the wrong directory depth. Use a private tree and staged inventory, retain the actual rustfmt command, distinguish leftover backups from the lock and require the specific missing-scope diagnostic. Preserve the live tree and its backup state.`
  Verification: `2026-12-06. Reproduced the empty override choosing the staged code branch and found a missing workflow helper in the old scope-refusal transcript. The private copy runs the unchanged pinned formatter gate. A local Git stand-in feeds its ordinary diff command, including an empty staged set. Both refusal diagnostics, source restoration, the actual lock and a planted retained backup are asserted. All 13 selected cases passed with inherited live Git settings and an inherited code-scope override. The live source, scope checker, Git index and shared lock held their bytes, inode and mtime. The fixture was removed. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5g — isolate formatting control fixtures`

- ID: `CONTROL-SURFACE-HEALTH.5h`
  Status: `done`
  Goal: `Measure the generated Knowledge Map's reach from the materialized documentation inventory.`
  Acceptance: `km_navigation_depth_probe.py S0 and F7 see zero reachable shards because the generated map declares 340 but git ls-files supplies no generated views. A fresh private directory without the front door also produced FileNotFoundError instead of a named input refusal. Verify materialized views, retain tracked facts as the member set, and require a floor for a missing front door or a real declared/reachable mismatch.`
  Verification: `2026-12-06. Reuse index_files for materialized views and tracked for authored facts. All 14 selected controls passed. The ordinary JSON report reaches 340 declared shards and 97 tracked members, minimum-depth maximum 3 and worst route 5. In a private view, linking a physically present untracked fact left membership at 97. Removing one reachable leaf returned exit 2 with 340 declared and 339 reached. An unreadable leaf returned exit 2 and named its path. A missing root returned exit 2 with the refresh command. The live Git index and all 341 map views retained their bytes and mtimes. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5h — follow the generated map shards`

- ID: `CONTROL-SURFACE-HEALTH.5i`
  Status: `done`
  Goal: `Allow the mandatory-index check to follow documented generated front doors.`
  Acceptance: `mandatory_index_bound_probe.py refuses the generated Knowledge Map as untracked. Use the existing documentation inventory for front-door discovery and keep canonical authored members authoritative. With that inventory the shared walker counts 917 pages for the 341-page map and 450 for the 70-page task index by following ordinary cross-references. Limit the shared reader to the front door's generated page set and prove an authored cross-reference cannot supply a missing member link. The ordinary command's precondition failure also returns exit 1 despite the documented floor exit 2. Require the exact input diagnostic and exit 2 if a declared front door is missing.`
  Verification: `2026-12-06. All 18 self-test rows and the live --partitions gate passed. The Knowledge Map walk covered 341 generated pages and resolved all 97 cards. The task index walk covered 70 generated pages and resolved all 118 members. With no map root, the private copy named KNOWLEDGE_MAP.md and exited 2. With the root present and one card's generated links removed, a link from an authored README could not restore that card's link verdict. An untracked card did not change membership. Invalid ceilings exited 2, and the live Git index and all 341 views held their bytes and mtimes. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5i — bound the generated index walk`

- ID: `CONTROL-SURFACE-HEALTH.5j`
  Status: `done`
  Goal: `Keep the exact-token proof valid after adding width_parameter_type.`
  Acceptance: `The live token census has both width_parameterization_prob and width_parameter_type since c12bc27a. The deleted short spelling is still absent. Establish which historical claim is pinned and what the live predicate must assert, preserving the anti-vacuity substring control.`
  Verification: `2026-12-06. Replayed snapshots 3191ca76 and 3b43dcf8 and both sides of c12bc27a. Only the last revision introduces the second related token. The live proof listed both tokens and one substring occurrence. All five self-test rows and the selected sweep passed. In private corpora an additional related token passed. A standalone short token, a missing long token, and a missing literal substring each returned exit 1 with its own diagnostic. A short corpus returned exit 2. Updated the published command with a dated amendment and verified the pinned mdBook.`
  Commit: `CONTROL-SURFACE-HEALTH.5j — verify the two exact spellings`

- ID: `CONTROL-SURFACE-HEALTH.5k`
  Status: `done`
  Goal: `Preserve detection of writes after sealing without making a real history notice fail the detector's own control.`
  Acceptance: `The actual history reports a91c9733c after the seal of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3 and 21cc6c48c after the seal of LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION. The first is an additive claim correction and the second supersedes the obsolete evidence debt during artifact cleanup. Record those bounded dispositions without rewriting the task files or history. Keep real post-seal writes visible and show a positive and a clean case for U9.`
  Verification: `2026-12-06. The ordinary JSON probe reported two writes after sealing. a91c9733c added a claim correction within a single line after e10d8232e. 21cc6c48c superseded verification debt for retired generated evidence across four changed lines after fd8755358. These historical amendments remain visible in the report. U9 passed with matched sealed states showing no notice for a clean fixture and the exact three sentinel commit IDs for the changed fixture. Both report invocations exited 0. The selected sweep passed all 42 rows in 163.4 s, with no dirty result. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5k — isolate sealed history controls`

- ID: `CONTROL-SURFACE-HEALTH.5l`
  Status: `done`
  Goal: `Read the pass-order control's zero-failure summary without treating it as a failing row.`
  Acceptance: `control_pass_order_claims.sh exits 0 and prints 10 row(s) PASS, 0 FAIL. The sweep's fallback counts FAIL once because this summary shape is absent. Prove exact zero and nonzero cases and rerun the real member.`
  Verification: `2026-12-06. The saved baseline reproduced exit 0 with no parsed rows and one fallback FAIL match. The new parser accepts the exact pass-order totals line. The self-test passed all 26 rows, including a real subprocess with 10 passes and 0 failures and another with 8 passes and 2 failures at exit 0. Only the second fixture reported a disagreement. The selected live pass-order control reported 10 rows and 0 failures in 51.3 s, with no disagreement or dirty result. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5l — read pass-order control totals`

- ID: `CONTROL-SURFACE-HEALTH.5m`
  Status: `done`
  Goal: `Run the repaired quiescent baseline and decide when the sweep is warranted.`
  Acceptance: `Re-run after .5b–.5l. Permit read-only remote discovery and restrict intentional linked-worktree operations to the restore census fixture. Record measured elapsed time, every verdict class and explicit opt-in NO-RUN outcomes. Apply the recurrence acceptance on .5 and keep focused checks as the ordinary per-change workflow.`
  Verification: `2026-12-06. At ff950563, 31 controls, 24 probes and 60 self-tests ran serially in 1,066.2 s. GREEN 113, RED 0, BROKEN 0, NO-RUN 2, DISAGREEING 0, dirty 0. reverify_downstream_dump.py and reverify_run.py require a subject. Their explicit self-tests passed 6/6 and 14/14. The read-only CI lookup and the restore census passed, with all worktree operations confined to one temporary checkout under .cache/scratch. The checkout list and HEAD held, and the 879 index entries match HEAD by path, mode, object and normal stage. Raw index bytes changed. A stale private index reproduced the refresh through negative_control.sh and its git diff HEAD even with optional locks disabled. Setting diff.autoRefreshIndex=false in that private environment preserved the byte hash with every negative-control self-test row passing. This is Git stat-cache maintenance. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.5m — close the control sweep baseline`

- ID: `CONTROL-SURFACE-HEALTH.6`
  Status: `done`
  Children: `.6a` (book links), `.6b` (development notes index), `.6c` (task index)
  Goal: `HANDED OVER by STRUCTURED-EMISSION-EXPANSION-2.4e1 on 2026-08-30: three controls mutate a LIVE tracked file and put it back THEMSELVES rather than through scripts/negative_control.sh -- control_book_link_targets.sh (book/src/faq.md), control_dev_notes_index.py (a DEVELOPMENT_NOTES_INDEX shard) and control_task_index.py (docs/TASK_TREE_INDEX.md). ONE OF THEM IS ACTIVELY BROKEN ON A FRESH CLONE rather than merely at risk.`
  Acceptance: `WHY IT IS HERE AND NOT WHERE IT WAS FOUND. The fourth member of the class is control_pass_order_claims.sh, which STRUCTURED-EMISSION-EXPANSION-2 owns and closes at its own .4e2. These three belong to book links, the rationale-ledger index and the task index -- nothing to do with that tree's structured-emission breadth lane, so absorbing them there would be lane drift. This tree's lane IS Workflow / gate quality -- the control surface. THE LINK TO THIS TREE'S GOAL IS CAUSAL RATHER THAN RHETORICAL, and it is what makes this the right owner instead of a new tree: a hand-rolled restore is a CAUSE of the REDs this tree exists to eliminate. TOOLBOX.md section 6 records that a control reading a contaminated tree reports named failures that look exactly like findings, and .4a measured the mechanism -- control_pass_order_claims.sh mutated src/config.rs while backing up only three files, the cp failed, the row still printed ok, and the mutation stayed in the working tree. Every control that later read that file would have been reading a mutated one. THE MEASUREMENT IS RE-RUNNABLE, NOT ASSERTED: python3 scripts/hand_rolled_restore_census.py, which runs every member of sweep_controls.py's universe in an isolated worktree and watches st_mtime_ns, so it sees a mutation that was faithfully RESTORED -- the case git status structurally cannot, because a restored file has HEAD's content again. Re-run it rather than trusting this sentence; the population moves as controls are added. WHAT IS NOT YET DECIDED, and is this leaf's actual work: whether each of the three SHOULD delegate. negative_control.sh takes a perl substitution over an existing file, and at least one of these three constructs its subject rather than substituting into it -- for those, decision 0047's rung R1 says PREFER NOT TO NEED THE TOOL, and a constructed fixture that never touches the live tree is better than delegation, not worse. So the outcome per member is one of three and each needs its own argument: delegate, move the mutation into a sandbox so nothing tracked is touched at all, or record why the hand-rolled restore is correct here. A blanket rewiring of all three is the answer this acceptance forbids. NOTE THE OVERLAP WITH .2, which owns control_task_index.py for a DIFFERENT defect (row M1's one-directional rollover link). Same file, unrelated causes; do not bundle them into one commit -- COMMIT.md task-tree rule 3. ONE OF THE THREE IS NOT LATENT, AND IT IS A FIFTH RED THIS TREE'S OWN INSTRUMENT CANNOT SEE. control_book_link_targets.sh writes its backup to .cache/faq.md.control-backup WITHOUT mkdir -p, so on a tree that has no .cache/ the cp fails, the script mutates book/src/faq.md ANYWAY, all three restores fail with cp: cannot stat, and it exits 1 leaving the file mutated -- the identical shape .4a recorded for control_pass_order_claims.sh, and exactly what negative_control.sh closes (it mkdir -p's its backup dir and refuses to apply when it cannot back up). A FRESH CLONE HAS NO .cache/, so the failing condition is the ORDINARY one and the passing condition is the special one. WHY sweep_controls.py REPORTS FOUR REDs AND NOT FIVE: it runs every member with cwd=ROOT, the live tree, which always has .cache/ -- so this failure mode is outside what it can observe, by construction rather than by oversight. That is a finding about the SWEEP as much as about this control, and .5 (whether anything re-runs the sweep) is where the environment question belongs; it is recorded here rather than acted on, because widening the sweep is not this leaf's subject. THE OTHER TWO restored cleanly on the same run, so they ARE latent. Order the three accordingly -- the book-link one is a live RED, not a hygiene item. [CORRECTED 2026-08-30 AT STRUCTURED-EMISSION-EXPANSION-2.4e1a, ADDITIVELY PER 0056, ON AN OWNER CHALLENGE. The sentence above -- `it runs every member with cwd=ROOT, the live tree, which always has .cache/ -- so this failure mode is outside what it can observe, by construction rather than by oversight` -- is WRONG IN ITS REASON while its conclusion stands. A fresh clone has no .cache/, so `always` is not a property of the live tree; and nothing in the sweep's construction hides this, so `by construction` overstates a contingent fact. THE CAUSE IS THE SWEEP'S OWN ORDERING over a shared mutable directory: members 4, 5 and 6 in sort order all write under .cache/scratch, so it exists by the time member 7 runs, EVEN FROM A FRESH CLONE. That matters to THIS leaf rather than being a pedantic distinction, because it changes the remedy: the sweep would see this class if it reset .cache/ between members, which is a question for .5 (whether anything re-runs the sweep, and in what environment) and NOT a property that has to be lived with. MEASURED, A/B on one tree: without .cache/ the control exits 1 with passed=4 failed=6 and leaves book/src/faq.md modified; with it, exit 0 and 10/10. SIX OF TEN ROWS FAIL, so the control also stops discriminating -- the published account said only that the tree was left dirty.]`
  Verification: `2026-12-06. git ls-files found no entries for either generated index or their shard directories. git check-ignore confirmed both index files are ignored. The old controls wrote the FAQ or a shared generated view, and J3 tried to stage a stale fixture. The three children moved those edits into scratch and passed 10, 30 and 26 focused rows. Their before/after content and mtime observations show the live files remained intact. The broad sweep remains under .5.`
  Commit: `CONTROL-SURFACE-HEALTH.6 — assign three isolated restore repairs`

- ID: `CONTROL-SURFACE-HEALTH.6a`
  Status: `done`
  Goal: `Run the book-link control without editing a tracked chapter or assuming .cache exists.`
  Acceptance: `Use the shipped check against isolated chapter fixtures. Preserve all ten control outcomes, including the count floor. Start from a checkout without .cache, and verify that the source chapter and Git index remain untouched.`
  Verification: `2026-12-06. With no .cache, the previous command exited 1 with four passing rows and six failures in an isolated copy, and changed that copy's FAQ. The repaired script copied the tracked chapters into a unique fixture, ran the unchanged checker against those files using the same read-only index, and passed all ten rows including the extractor floor. In the fresh fixture, the starting FAQ bytes and mtime held and the inner scratch dir was removed. The main FAQ and Git index bytes and mtimes also matched. The actual sweep selected the repaired script and reported GREEN with no dirtied paths. An unrelated exit 1 during a test was classified BROKEN with exit 2, and cleanup still ran. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.6a — isolate the book link control`

- ID: `CONTROL-SURFACE-HEALTH.6b`
  Status: `done`
  Goal: `Confine development-notes index controls to generated fixtures.`
  Acceptance: `The generated index and shards are ignored. J3 still attempts to stage a generated shard as its stale witness. Exercise added, removed and stale rows through the current parity and generator contracts without staging any generated data. Keep the checkout's generated views intact.`
  Verification: `2026-12-06. The control builds both index views from copied tracked inputs and runs the unmodified parity predicate against that fixture. Extra and missing rows each produced their expected diagnostic. A surplus local shard was reported stale by the generator with no staging. All 30 rows passed directly and via the selected sweep. A before/after comparison found identical bytes and mtimes on the Git index and all 30 live development-notes views. Generation and --check agreed on the local view, and pinned mdBook built and tested with no dead local links. The generator's stale-view diagnostic now gives the local regeneration command.`
  Commit: `CONTROL-SURFACE-HEALTH.6b — isolate development index checks`

- ID: `CONTROL-SURFACE-HEALTH.6c`
  Status: `done`
  Goal: `Confine the task-index member and continuation checks to a fixture.`
  Acceptance: `The index is generated and ignored. Keep the member and continuation mutation checks and the author-facing stale check without modifying live generated views. Leave the separately tracked M1 predicate repair to .2.`
  Verification: `2026-12-06. The legacy command restored index bytes but changed the index mtime in an isolated baseline. The new parity tests ran against a private copy and confirmed member and rollover failures and the generator's stale-view diagnostic. K, K3, K4 and K7 had also been failing before their own assertions because the control took an inventory of tracked files only. Reusing the production documentation inventory restored the four intended outcomes. The selected sweep passed all 26 rows. A before/after comparison found the live Git index and all 70 task-index views unchanged in bytes and mtime. M1 and its historical repair remain owned by .2. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.6c — isolate task index checks`

- ID: `CONTROL-SURFACE-HEALTH.7`
  Status: `done`
  Goal: `Run the sweep's verification fixtures without writing another Git repository or staging generated fixture data.`
  Children: `.7a` (knowledge-map shards), `.7b` (Markdown tables), `.7c` (workflow parse), `.7d` (commit wrapper)
  Verification: `2026-12-06. At preflight all four direct commands created a separate Git repository, including two that committed fixture payloads. The four replacements passed their selected sweeps using filesystem discovery, a supplied inventory or a controlled command. Each verified preservation of the live Git index.`
  Commit: `CONTROL-SURFACE-HEALTH.7 — track repository-safe control fixtures`

- ID: `CONTROL-SURFACE-HEALTH.7a`
  Status: `done`
  Goal: `Verify knowledge-map shard generation and stale-file detection without a fixture Git repository.`
  Acceptance: `Use the supported fixture inventory path. Preserve the fresh, modified, missing, stale and floor checks. Confirm the Git index is untouched.`
  Verification: `2026-12-06. The shipped bundle scans the filesystem when Git has no root. The private control directory disallows discovery above it, clears inherited Git and map-output overrides, and verifies that the copied bundle cannot resolve a Git root before each invocation. All 15 rows passed directly and via the selected sweep. A run with explicit live Git paths, an alternate map destination and a one-byte inherited shard bound still passed, created no inherited output and left the Git index and all 341 live map files unchanged in hash and mtime. The fixture is removed on exit. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.7a — isolate knowledge map fixtures`

- ID: `CONTROL-SURFACE-HEALTH.7b`
  Status: `done`
  Goal: `Exercise Markdown table checks with a constructed tracked-file inventory.`
  Acceptance: `Preserve table grammar checks and the tracked-only control without creating a Git repository or staging the constructed document.`
  Verification: `2026-12-06. Copy the unchanged checker into private scratch. A fixture command supports git ls-files and applies the supplied path patterns to a file manifest. All 16 selected sweep rows passed, including grammar, pinned exceptions, an invalid file outside the manifest and the explicit empty-inventory floor. On paired direct checks, the same malformed document was accepted by omission and reported when listed. The real checker passed over tracked chapters and docs. Git index bytes and mtime held, and the fixture directory was removed. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.7b — isolate Markdown table fixtures`

- ID: `CONTROL-SURFACE-HEALTH.7c`
  Status: `done`
  Goal: `Exercise workflow parsing with a constructed tracked-file inventory.`
  Acceptance: `Verify the valid, invalid and tracked-only cases without creating a Git repository or staging generated workflow inputs.`
  Verification: `2026-12-06. The selected sweep passed all 14 workflow cases on a private inventory, including the absent Ruby parser, the empty-inventory floor and the malformed unlisted file. A paired run with that same file listed rejected it and named it in the diagnostic. The real gate passed over all five tracked workflows and composite actions. The live Git index kept its bytes and mtime, and the fixture directory was removed. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.7c — isolate workflow parser fixtures`

- ID: `CONTROL-SURFACE-HEALTH.7d`
  Status: `done`
  Goal: `Exercise commit wrapper outcomes without creating a fixture repository or committing fixture payloads.`
  Acceptance: `Preserve the accepted and rejected commit paths, the message lifetime checks and the source-test dispatch checks. Verify the wrapper against a controlled command fixture and cite the live workflow as its integration evidence.`
  Verification: `2026-12-06. The direct and selected-sweep runs passed all 22 rows. Each ordinary run compares the exact brief and accepted message bytes, exit and commit attempt, and verifies the Cargo test list and refusal. Adding premature truncation to a private copy of the wrapper failed F, H and I and left 19 passing rows. The selected run with explicit live Git environment paths left the real index bytes, mtime and HEAD unchanged and removed its fixture. Real Git and hook integration were exercised by the ordinary wrapper at 4baa14d7 and the source-test path at 255b864e. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.7d — isolate commit wrapper fixtures`

- ID: `CONTROL-SURFACE-HEALTH.8`
  Status: `done`
  Goal: `Keep the task-index shard control's generated inputs outside the live checkout and Git index.`
  Acceptance: `The selected member control_task_index_shards.py writes a constructed stale shard and attempts git add --intent-to-add against the real index before its reverse-parity check. Run its existing cases using the private parity fixture. Preserve the difference, missing and stale diagnostics, the prose-only near miss and the in-process generator checks. Compare the live index and views before and after the probe.`
  Verification: `2026-12-06. The direct and selected-sweep runs passed all 19 rows. The private fixture regenerated both indexes and exercised DIFFERS, MISSING, STALE and reverse parity by name. A prose edit outside the ID fence changed only the byte check. The new final reproduction check passed. A Git command guard verified that the selected sweep used only ls-files, rev-parse and status. Git index and all 70 live task-index views kept their bytes and mtimes, and the fixture directory was removed. Pinned mdBook built and tested.`
  Commit: `CONTROL-SURFACE-HEALTH.8 — isolate task-index shard checks`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `CONTROL-SURFACE-HEALTH.3` | `done` | **Done `2026-08-28` — and its own acceptance was wrong.** The floor was firing correctly on a *selector* defect, not a missing declaration: `USER_GUIDE.md` is a **singleton** whose `unit` is its own `##` sections, and a section cannot leave a collection. **16 records selected, 10 of them singletons.** Narrowing to `kind == collection` then exposed the two genuine collections the noise was hiding — `docs/doctrines/` and `docs/toolbox/`. Red for **nine days**. |
| — | `CONTROL-SURFACE-HEALTH.4` | `done` | Separates failed controls from Python crashes and preserves both output streams on timeout. |
| — | `CONTROL-SURFACE-HEALTH.6a` | `done` | All ten book-link controls run on copies in a fresh checkout. |
| — | `CONTROL-SURFACE-HEALTH.6b` | `done` | All 30 controls pass and leave the live generated view and Git index intact. |
| — | `CONTROL-SURFACE-HEALTH.6c` | `done` | All 26 task-index controls pass without rewriting the checkout's views. |
| — | `CONTROL-SURFACE-HEALTH.2` | `done` | The historical mismatch reproduces and the landed extraction repair passes both directions today. |
| — | `CONTROL-SURFACE-HEALTH.1` | `done` | All 20 rows pass with measured cases and diagnostic checks for G and M. |
| — | `CONTROL-SURFACE-HEALTH.7a` | `done` | All 15 controls pass using the bundle's filesystem scan. |
| — | `CONTROL-SURFACE-HEALTH.7b` | `done` | All 16 checks pass with a private tracked-file inventory. |
| — | `CONTROL-SURFACE-HEALTH.7c` | `done` | All 14 workflow controls pass using the fixture inventory. |
| — | `CONTROL-SURFACE-HEALTH.7d` | `done` | All 22 commit-wrapper controls pass using private commands. |
| — | `CONTROL-SURFACE-HEALTH.8` | `done` | All 19 shard cases passed without changing the live views or index. |
| — | `CONTROL-SURFACE-HEALTH.5a` | `done` | The 114-command baseline ran and every remaining finding has a repair leaf. |
| — | `CONTROL-SURFACE-HEALTH.5b` | `done` | The hierarchy checks and paired standalone clock control passed all 24 rows. |
| — | `CONTROL-SURFACE-HEALTH.5c` | `done` | Final Yosys cell and port statistics agreed on all 12 pairs. |
| — | `CONTROL-SURFACE-HEALTH.5d` | `done` | The isolated measurement observed both calls at the initial pick. |
| — | `CONTROL-SURFACE-HEALTH.5e` | `done` | All 16 candidate passes are covered by 12 passing measurement controls. |
| — | `CONTROL-SURFACE-HEALTH.5f` | `done` | All 38 authority controls passed and B reported the exact depth discrepancy. |
| — | `CONTROL-SURFACE-HEALTH.5g` | `done` | The 13 format controls exercise private staged inputs and backups. |
| — | `CONTROL-SURFACE-HEALTH.5h` | `done` | The navigation probe reaches all 340 generated shards and detects missing pages. |
| — | `CONTROL-SURFACE-HEALTH.5i` | `done` | The mandatory-index check measures the generated pages of each declared front door. |
| — | `CONTROL-SURFACE-HEALTH.5j` | `done` | The exact-token proof holds with two related identifiers. |
| — | `CONTROL-SURFACE-HEALTH.5k` | `done` | The report retains the two real amendments, and U9 proves both cases. |
| — | `CONTROL-SURFACE-HEALTH.5l` | `done` | The sweep reads the live pass-order control as ten passing rows. |
| — | `CONTROL-SURFACE-HEALTH.5m` | `done` | 113 passed and two probes intentionally required a subject. |

## Decisions

- `2026-08-28` (registration): **Registered rather than reported.** The standing directive is
  that a defect is handled only when a tree owns it
  ([`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md) §(a)/§(f)), and
  the owner's own policy is that logging is the first step and fixing is the end goal. Four
  REDs named in a session summary and left there is the disposal §(f) forbids.
- `2026-08-28` (registration): **Causation proved before registering.** `TOOLBOX.md` §6 records
  a sweep launched against a tree still being edited reporting **2 RED** and **4 dirty** that
  all passed on a quiescent re-run — *"it looks exactly like a finding, and chasing it costs
  more than the sweep saved."* So every RED was re-run in a **clean worktree detached at
  `HEAD`**, and all four reproduced with identical counts. Registering four contaminated
  verdicts would have been worse than not sweeping.
- `2026-08-28` (registration): **A first mechanism, not a second.** Ownership was searched, not
  assumed: all five trees naming these scripts are terminal, and the one that is merely
  `deferred` is capped by `0104` §(c) on a condition a control cannot satisfy. Had any been
  open, this work would have gone there.
- `2026-08-28` (registration): **The four are not one act.** They fail for four different
  reasons — an expired premise, a silent check, a correctly-firing floor over a missing
  declaration, and a crash misread as a verdict — so they are four leaves, ordered by whether
  their diagnosis is already in hand rather than by size.
- `2026-12-06`: Run the complete sweep at control-surface milestones and select
  focused controls during ordinary changes. Existing commit checks provide
  evidence for staged changes. A control's test premise can still drift between
  milestones when a separate change moves its subject.

## Open Questions

- **How long was each condition present?** `.5` records the source-state intervals
  and dates. Those intervals measure the lifetime of the triggering changes.
- **Does a RED control disable its own evidence for the leaves that cite it?** `TOOLBOX.md` §10
  records exactly that happening — while `--authority` was red, `control_authority_declarations.sh`
  refused to run at all and none of its rows could discriminate anything for four commits. Whether
  any *landed* verification in this repository rests on a control that was red at the time is a
  real question and is deliberately not opened here.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `.5m` | Serial sweep, both opt-in self-tests, index content audit, isolated index-refresh replay and pinned mdBook. | 115 commands in 1,066.2 s, 113 green, 2 expected skips and no other findings. |
| `2026-12-06` | `.5l` | Previous baseline replay, sweep self-test, selected live pass-order control and pinned mdBook. | 26/26 and 10/10. No reporting disagreement or dirty result. |
| `2026-12-06` | `.5k` | Live JSON, both commit diffs, selected control and pinned mdBook. | 42/42, including exact U9 commits. The audit still reports both historical writes. |
| `2026-12-06` | `.5j` | Historical snapshots, saved corpus variants, direct probe, self-test, selected sweep and pinned mdBook. | 5/5 self-test rows and all six fixture cases, including the historical control. |
| `2026-12-06` | `.5i` | Self-test, live partitions, private missing-root and authored cross-reference cases, snapshot comparison and pinned mdBook. | 18/18. The map resolves 97 fact cards across 341 pages. The task index resolves 118 members across 70 pages. |
| `2026-12-06` | `.5h` | Selected self-test, live JSON, missing-root, unreadable-leaf, missing-leaf and untracked-fact fixtures, snapshot comparison and pinned mdBook. | 14/14. All 340 generated shards resolve, and authored membership stays at 97. |
| `2026-12-06` | `.5g` | Legacy refusal reproduction, selected pinned-format control, inherited-state run, live file comparisons and pinned mdBook. | 13/13. Both diagnostics and the backup/lock distinction hold. The checkout and live lock were untouched. |
| `2026-12-06` | `.5f` | Historical registry selector, private selected sweep, exact B diagnostic, live hashes and mtimes, containment and pinned mdBook. | 38/38. B reports declared depth 3 and measured depth 2. All live files in the comparison held. |
| `2026-12-06` | `.5e` | Selected self-test, real source-copy substitutions, synthetic failed producer in both modes, live 40-seed test and pinned mdBook. | 12/12. Sixteen mutations applied once each and restored. Incomplete changes and unsuccessful runs are refused. |
| `2026-12-06` | `.5d` | Selected self-test, legacy invocation floor, both insertions, isolated two-seed release measurement, source comparison and pinned mdBook. | 18/18. The failed old insertion is detected, both current calls are counted and the private source is restored. |
| `2026-12-06` | `.5c` | Helper controls, paired actual seed-4 reports and modified copy, the selected 12-seed corpus and pinned mdBook. | 5/5 controls and all six corpus legs passed. A change to cell types with the same total was detected. |
| `2026-12-06` | `.5b` | Two 40-seed profile comparisons, selected sweep, paired CLI generation and manifest metrics, Icarus, pinned mdBook. | 24/24. Seed 42 reported 2 domains and 1 chain when enabled, 0 and 0 when disabled. |
| `2026-12-06` | `.5a` | Complete serial control baseline, live CI control rerun, private linked-worktree census, historical seal records and pinned mdBook. | 114 commands in 1,201.2 s, zero dirty. Two runner-only findings cleared. Eight RED, two BROKEN and one reporting disagreement are now assigned. |
| `2026-12-06` | `.8` | Direct run, selected sweep with read-only Git guard, index and view comparison, and pinned mdBook. | 19/19. The Git index and 70 live task-index views held their bytes and mtimes. |
| `2026-12-06` | `.7d` | Bash syntax, direct and selected sweep, copied-wrapper mutation, live Git index and HEAD comparison, and pinned mdBook. | 22/22. Premature cleanup fails its three rejection rows. Git index and HEAD unchanged by the probe. |
| `2026-12-06` | `.7c` | Selected sweep, paired tracked-file check, live workflow gate, index comparison and pinned mdBook. | 14/14 plus five live workflow and action files. Git index unchanged. |
| `2026-12-06` | `.7b` | Selected sweep, paired tracked-file check, live table gate, index comparison and pinned mdBook. | 16/16 with the fixture inventory. Real Git index unchanged. |
| `2026-12-06` | `.7a` | Direct run, selected sweep, inherited Git and map overrides, live checksum and mtime comparison, and pinned mdBook. | 15/15 with no fixture repository. Git index and 341 live map files stayed intact. |
| `2026-12-06` | `.1` | Private checkout A/B, exact G and M diagnostics, Bash syntax and pinned mdBook. | 18/20 to 20/20. Both stale premises repaired. The registry was restored byte-for-byte. |
| `2026-12-06` | `.2` | Replayed the historical parser and M1 against two Git snapshots. Checked the repairing diff, current M1 and enumeration parity. | The missing backlink reproduced at both snapshots. The repaired current view resolves all five links both ways. |
| `2026-12-06` | `.6c` | Isolated legacy baseline, selected sweep, Git and generated-view comparison, and pinned mdBook. | 26/26, including the four front-door cases recovered by the production inventory. Git index and 70 live views held their bytes and mtimes. |
| `2026-12-06` | `.6b` | Direct and selected-sweep control, Git index and view comparison, generator check and pinned mdBook. | 30/30. Extra, missing and stale files fire in the fixture. The Git index and 30 live views held their bytes and mtimes. |
| `2026-12-06` | `.6a` | Fresh fixture A/B, live selected sweep, diagnostic negative control, Bash syntax and pinned mdBook. | 4/10 to 10/10. The FAQ and Git index bytes and mtimes held. An unrelated checker failure returned BROKEN and removed its fixture. |
| `2026-12-06` | `.4` | Live selected probe, old/new corpus command, scope mutation, 24 sweep self-test rows and pinned mdBook. | Live probe GREEN with two passing controls. The scope test detects a cross-module false positive, the ordinary failure stays RED, the exception is BROKEN, and the timeout keeps both streams. |
| `2026-08-28` | `.3` | `THE ACCEPTANCE'S PREMISE WAS FALSE AND RE-DERIVING FOUND IT BEFORE EXECUTION. It said the repair belonged in the registry, not the probe; it is the other way round. USER_GUIDE.md is kind: singleton with unit "top-level sections", and this probe's three legs are all about a MEMBER LEAVING — a retirement marker, a removal history, archive_terminal's precondition. A section is a PART, bounded by --partitions. MEASURED: 16 records carry an unbounded file_count, 6 collections and 10 SINGLETONS, so the probe was asking a collection's question of ten files; the floor trips on the first unlisted path, so a singleton entering the registry was indistinguishable from an undescribed collection. REPAIR (a): the selector now requires kind == collection. REPAIR (b), visible only after (a): docs/doctrines/ and docs/toolbox/ were still unlisted, hidden behind the singleton noise — both recorded unrepresentable on a reason STRONGER than docs/evidence/'s, since ENUMERATION-PARITY holds each at exact parity in BOTH directions with its catalogue row set (pair 12, pair 11), so a record exists iff its row exists and "retired but still present" is a state the gate forbids. Verified rather than assumed: neither collection carries front matter, status: or supersedes:. CONTROL EXTENDED SO THE NARROWING CANNOT BE UNDONE SILENTLY: S8 gained a FOURTH constructed record, a singleton that must be excluded — without it, dropping kind from the selector would leave every row passing. S8's message also stopped naming a literal 3 the fixture had just moved (WORK-UNIT-ID-DOMAIN-GAP.4's pinned-literal class). RESULT: probe exit 0 over 6 collections; --self-test 16 rows, 0 failed. DURATION MEASURED, NOT ASSERTED: USER_GUIDE.md's file_count became inapplicable at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c2 on 2026-08-19, so this stood red NINE DAYS under a green driver, because it is not a registered check and nothing re-runs it. That figure is .5's input. bash scripts/check_doctrines.sh 12/12 PASS; check_markdown_tables.sh clean.` | `.3 done — the floor was right and the acceptance was not` (one instrument; no `src/` ⇒ DUT byte-identical) |
| `2026-08-28` | `.0` | `python3 scripts/sweep_controls.py on a quiescent tree: 70 executable(s) — control 29, probe 5, selftest 36 — 577.3 s. RED 4; BROKEN/UNKNOWN 0; NO-RUN 0; DISAGREEING 0; LEFT THE TREE DIRTY 0. All four re-run in a clean git worktree detached at HEAD (9c684b2) and all four REPRODUCED with identical counts, so causation is proved rather than assumed and none belongs to the slice that was in flight. Ownership searched across the five trees naming these scripts: all terminal, and the deferred one is capped on a condition a control cannot meet. Registration is docs-only.` | `registered` (docs-only; DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.5m` | `CONTROL-SURFACE-HEALTH.5m — close the control sweep baseline` | Record the complete run, the control cadence, and the index-refresh cause. |
| `.5l` | `CONTROL-SURFACE-HEALTH.5l — read pass-order control totals` | Decode the reported pass and failure counts and check both agreement outcomes. |
| `.5k` | `CONTROL-SURFACE-HEALTH.5k — isolate sealed history controls` | Exercise both post-seal reporting outcomes while retaining actual history notices. |
| `.5j` | `CONTROL-SURFACE-HEALTH.5j — verify the two exact spellings` | Preserve the historical observation and enforce the live whole-token and substring predicates. |
| `.5i` | `CONTROL-SURFACE-HEALTH.5i — bound the generated index walk` | Discover materialized front doors and follow only each index's generated pages. |
| `.5h` | `CONTROL-SURFACE-HEALTH.5h — follow the generated map shards` | Reuse the materialized map inventory and report missing or unreadable inputs. |
| `.5g` | `CONTROL-SURFACE-HEALTH.5g — isolate formatting control fixtures` | Use the real gate with private source, Git staged paths and backup storage. |
| `.5f` | `CONTROL-SURFACE-HEALTH.5f — derive the book depth control` | Derive the existing depth and assert both sides of the mismatch. |
| `.5e` | `CONTROL-SURFACE-HEALTH.5e — validate node-order measurements` | Include the literal mux fold and require complete mutations and a successful producer. |
| `.5d` | `CONTROL-SURFACE-HEALTH.5d — restore the initial root pick census` | Restores the probe at the initial call and keeps later candidates outside this measurement. |
| `.5c` | `CONTROL-SURFACE-HEALTH.5c — compare synthesized cell histograms` | Compare complete structured statistics and preserve detection of equal-total cell-type changes. |
| `.5b` | `CONTROL-SURFACE-HEALTH.5b — verify standalone clock promotion` | Pair the real promotion conditions with the disabled control and keep the hierarchy motif check. |
| `.5a` | `CONTROL-SURFACE-HEALTH.5a — record the quiescent control baseline` | Records measured verdicts and separates fixture limitations from repair work. |
| `.8` | `CONTROL-SURFACE-HEALTH.8 — isolate task-index shard checks` | Exercise both checkers on private generated views without staging. |
| `.7d` | `CONTROL-SURFACE-HEALTH.7d — isolate commit wrapper fixtures` | Checks message bytes, verdict and Cargo dispatch with private commands. |
| `.7c` | `CONTROL-SURFACE-HEALTH.7c — isolate workflow parser fixtures` | Uses the fixture file inventory with and without Ruby. |
| `.7b` | `CONTROL-SURFACE-HEALTH.7b — isolate Markdown table fixtures` | Uses a private file inventory and checks both inclusion and omission. |
| `.7a` | `CONTROL-SURFACE-HEALTH.7a — isolate knowledge map fixtures` | Uses the existing filesystem scanner in a controlled directory. |
| `.7` | `CONTROL-SURFACE-HEALTH.7 — track repository-safe control fixtures` | Registers the four direct fixture commands that block an unrestricted sweep. |
| `.1` | `CONTROL-SURFACE-HEALTH.1 — derive the debt control fixtures` | Derives the navigation mismatch and empty-debt cases from current records and makes each diagnostic an assertion. |
| `.2` | `CONTROL-SURFACE-HEALTH.2 — verify the historical rollover repair` | Closes the earlier defect from the existing code repair and a reproduced historical baseline. |
| `.6c` | `CONTROL-SURFACE-HEALTH.6c — isolate task index checks` | Moves member parity to a copied index and restores the front-door controls' generated-view inputs. |
| `.6b` | `CONTROL-SURFACE-HEALTH.6b — isolate development index checks` | Exercises ordinary parity and stale-view diagnostics without adding generated files to Git. |
| `.6a` | `CONTROL-SURFACE-HEALTH.6a — isolate the book link control` | Runs the unchanged link checker on copied chapters and validates the expected failure diagnostics. |
| `.6` | `CONTROL-SURFACE-HEALTH.6 — assign three isolated restore repairs` | Owns one book-link repair and two generated-view fixture repairs under separate leaves. |
| `.4` | `CONTROL-SURFACE-HEALTH.4 — distinguish failed checks from crashes` | Repairs argumentless invocation and separates runner failures from control verdicts. |
| `.3` | `CONTROL-SURFACE-HEALTH.3 — the floor was right and the acceptance was not` | One instrument (`scripts/collection_bound_operation_probe.py`) ⇒ DUT byte-identical. Narrows the selector to `kind == collection`, adds `RETIREMENT` entries for `docs/doctrines/` and `docs/toolbox/`, and extends `S8` with a singleton that must be excluded so the narrowing cannot be dropped silently. |
| `.0` (registration) | `CONTROL-SURFACE-HEALTH.0 — register four controls RED on the unmutated tree` | Docs-only; no work leaf executed yet. `.0` is this repository's registration-commit convention ([`0106`](../decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md) §(a)), required because `.githooks/commit-msg` rejects a subject naming no leaf and `--authority` fails a subject whose id resolves against nothing. |

## Changelog

- `2026-08-30` (`.6` **registered**): **A second defect class in this lane, handed over
  rather than absorbed where it was found.** `STRUCTURED-EMISSION-EXPANSION-2.4e1` measured
  how many tracked controls mutate a **live** tracked file and put it back **themselves**
  instead of through `scripts/negative_control.sh`, which already owns backup, the no-op
  refusal, mode fidelity and a **verified** restore. Three of the four members belong to book
  links, the rationale-ledger index and the task index — nothing to do with that tree's
  structured-emission breadth lane — so they are registered here, in the lane whose subject
  they are. The fourth is that tree's own and closes at its `.4e2`.
  **The link to this tree's Goal is causal, not rhetorical:** a hand-rolled restore is a
  *cause* of the REDs this tree exists to eliminate — `.4a` measured a control that mutated
  `src/config.rs`, failed its `cp`, printed `ok`, and left the mutation in the tree, after
  which every control reading that file was reading a mutated one.
  **One of the three is a FIFTH RED, and this tree's own sweep cannot see it.**
  `control_book_link_targets.sh` backs up into `.cache/` without `mkdir -p`, so on a clone
  that has no `.cache/` the `cp` fails, it mutates `book/src/faq.md` anyway, every restore
  fails with `cp: cannot stat`, and it exits `1` leaving the file mutated. A **fresh clone
  has no `.cache/`**, so the failing condition is the ordinary one.
  `scripts/sweep_controls.py` reports four REDs and not five because it runs every member
  with `cwd=ROOT` — the **live** tree, which always has `.cache/` — so this failure mode is
  outside what it can observe by construction.
  **[Corrected `2026-08-30` at `STRUCTURED-EMISSION-EXPANSION-2.4e1a`, additively per
  [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md), on an owner
  challenge: the two sentences above are right that the sweep does not see it and wrong about
  why.** A fresh clone has no `.cache/`, so *"always"* is not a property of the live tree, and
  nothing in the sweep's construction hides this — if that member sorted first it would be
  caught. **The cause is the sweep's own ordering over a shared mutable directory:** members
  4, 5 and 6 in sort order all write under `.cache/scratch`, so it exists by the time member 7
  runs, *even from a fresh clone*. That changes `.5`'s question rather than being pedantry —
  the sweep **would** see this class if it reset `.cache/` between members. Measured A/B on one
  tree: without `.cache/`, exit `1`, `passed=4 failed=6`, `book/src/faq.md` left modified; with
  it, exit `0`, `10/10`. **Six of ten rows fail**, so the control also stops discriminating —
  the published account said only that the tree was left dirty.] That is a finding about the sweep's
  **environment** as much as about the control, and it is recorded for `.5` rather than
  acted on here.
  **The first draft of this entry said `0 of the 3 left the tree dirty` and ordered `.6`
  last on the strength of it.** That number was an artefact of the census's own reset
  policy, which preserved `.cache/` between members — so by the time this control ran,
  an earlier member had created the directory. Corrected before the leaf landed, and worth
  carrying: *a convenient number produced by a harness's own precondition is the one to
  re-derive.* The other two members restored cleanly and **are** latent.
  The per-member outcome stays deliberately open — for a control that *constructs* its
  subject, [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md) rung R1
  says not to touch the live tree at all, which is **better** than delegating, so a blanket
  rewiring is the answer `.6`'s acceptance forbids.

- `2026-08-28` (`.3`): **The floor was firing correctly and the leaf's own acceptance was wrong — which re-deriving found before executing it.** The acceptance located the repair in the registry (*"decide what `USER_GUIDE.md`'s member-bound operation actually IS"*); the answer is that it does not have one, because it is **not a collection**. `USER_GUIDE.md` is a `singleton` whose `file_count` unit is its own `##` sections, and every leg of this probe is about a member *leaving*: a retirement marker, a removal history, `archive_terminal`'s *"not needed in ordinary reading"*. A section is a **part**, bounded by `--partitions`. **Measured: 16 records carry an unbounded `file_count` — 6 collections and 10 singletons**, so the probe had been asking a collection's question of ten files, and because the floor trips on the *first* unlisted path, a singleton entering the registry was indistinguishable from an undescribed collection. Narrowing the selector to `kind == collection` then exposed the repair that mattered and that the noise was hiding: **two genuine collections**, `docs/doctrines/` and `docs/toolbox/`, had entered after the `RETIREMENT` table was written and were still undescribed. Both are `unrepresentable`, on a **stronger** ground than `docs/evidence/`'s — `ENUMERATION-PARITY` holds each at exact parity **in both directions** with its catalogue row set, so *"retired but still present"* is a state the gate forbids rather than one nobody writes. The control gained a **fourth** constructed record, a singleton that must be excluded, so the narrowing cannot be undone without a row going red. **Red for nine days**, since `2026-08-19`, under a fully green driver — the cost of an instrument nothing re-runs, and `.5`'s input.

- `2026-08-28`: **Created, from a sweep run as the closing check of an unrelated leaf.**
  `scripts/sweep_controls.py` exists to find *"a control that is RED on the unmutated tree and
  that nothing re-runs"*, and it found **four** — `control_debt_declarations.sh` (rows G and M,
  failing for two different reasons), `control_task_index.py` (row M1, a rollover link
  resolving in one direction only), `collection_bound_operation_probe.py` (a floor firing
  correctly on a `USER_GUIDE.md` retirement declaration that does not exist), and
  `reverify_0105_leg1.py` (a crash on `argv[1]` that the sweep classifies as RED rather than
  BROKEN). **Causation was proved in a clean worktree at `HEAD` before anything was written
  down**, because `TOOLBOX.md` §6 records a contaminated sweep producing named failures
  indistinguishable from findings. **Every candidate owner is terminal**, which is what makes
  this a tree rather than a leaf on an existing one.
