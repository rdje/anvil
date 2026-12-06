# SIGNOFF-AUTOMATION-EXPANSION: Broaden Downstream Signoff Automation

## Metadata

- Tree ID: `SIGNOFF-AUTOMATION-EXPANSION`
- Status: `active`
- Roadmap lane: `Quality — downstream signoff automation breadth`
- Created: `2026-06-15`
- Last updated: `2026-12-06`
- Owner: repo-local workflow

## Goal

Broaden the downstream signoff-acceptance automation beyond the current
per-phase gates, in service of the `project_anvil_north_star` purpose
(surface downstream-tool bugs via valid-by-construction,
downstream-acceptance-quality output). Candidate directions, to be
prioritized in `.1`:

- richer **tool/knob sweep coverage** — exercise the adversarial axis
  matrix (construction strategy, identity mode, factorization level,
  motif/category mix, sequential density, width/depth ranges, the
  probability knobs) without hidden bias toward whichever path is
  currently easiest;
- additional **simulator/frontend acceptance columns** where available
  (extending the Verilator / Yosys / Icarus / `--diff-sim` surface);
- additional **valid-by-construction synthesizable artifact families**
  beyond today's DUT / microdesign / frontend lanes.

This lane is Lane 3 of the three owner-directed post-phase capability
lanes; it is opened `proposed` and promoted to `active` after
`AGENT-MCP-EXPANSION` reaches handoff.

## Non-Goals

- No weakening of the warning-as-failure discipline; warnings stay
  failures, counterexamples are retained with exact seed + effective
  knobs and fed back into invariants/rewrites, never hidden behind
  suppressions.
- No generate-then-filter (rules-first only, per
  `feedback_rules_first_generation`).
- No whole-module spec/oracle or shadow simulator (per `ROADMAP.md`
  non-goal 4 / `book/src/non-goals.md`).
- No retirement of any existing gate or scenario axis (per
  `feedback_never_retire_strategies`).

## Acceptance Criteria

- Each landed leaf adds proven downstream-acceptance coverage (new
  sweep, column, or artifact family) with repo-owned, banked evidence
  (a `tool_matrix`/parity report or equivalent), not narrative claims.
- Default-off / byte-identical wherever a knob could change emitted RTL.
- Live docs (`USER_GUIDE.md`, `ROADMAP.md`, the relevant book chapter)
  updated for any new user-visible gate or column.
- Every leaf committed through `COMMIT.md` with its leaf ID in the
  subject.

## Task Tree

- ID: `SIGNOFF-AUTOMATION-EXPANSION`
  Status: `active`
  Goal: `Broaden downstream signoff automation (sweeps, columns, artifact families).`
  Children: `SIGNOFF-AUTOMATION-EXPANSION.1`, `SIGNOFF-AUTOMATION-EXPANSION.2`, `SIGNOFF-AUTOMATION-EXPANSION.3`, `SIGNOFF-AUTOMATION-EXPANSION.4` (itself `.4a` + `.4b`)

- ID: `SIGNOFF-AUTOMATION-EXPANSION.1`
  Status: `done`
  Goal: `Design/decision leaf: inventory the current gates/columns/axes, identify the single highest-value next signoff-automation increment, and scope the first implementation leaf (and split the tree).`
  Acceptance: `A decision record naming the chosen first increment with rationale; no source change; docs/workflow validation clean.`
  Result: `Inventoried the current signoff surface (4 acceptance columns Verilator/Yosys-without-abc/Yosys-with-abc/iverilog-compile + opt-in --diff-sim, all DUT-lane only; ~112 saw_* coverage facts; phase1-4 + share/structured/hierarchy gates; non-DUT lanes only in separate parity gates). Recorded decision 0006: the first increment is "richer adversarial knob-sweep coverage" — promote currently-unswept-but-existing generator knobs (operand/mux-arm duplication, width_parameterization_prob, aggregate/aggregate_array_prob, memory×fsm interplay) into explicit first-class tool_matrix scenario axes + saw_* coverage facts (+ a focused gate), so they fire by construction not by chance, closing ROADMAP steering gap 3's hidden-bias hole. Chosen on the deciding-factor test "a day-one failure must be a real downstream signal, not noise": a newly-swept LEGAL knob combo that trips Verilator/Yosys is the north-star signal, whereas a new aggressive-synth/techmap column produces non-actionable noise (the with-abc softening precedent), formal/SVA has no spec to prove (structure-first non-goal), and frontend stub-child corpora are not end-to-end synthesizable. Higher-ceiling paths (new tool columns; non-DUT lanes under acceptance) preserved as future leaves (nothing retired). Split the tree forward: added .2 (implement the first knob-sweep batch). Decision 0006 carries Knowledge Map answers front-matter. No source change.`
  Verification: `scripts/check_memory_architecture.sh (incl. 0006 indexed) + knowledge-map regen/check; docs/decision + task-tree edits; no source change`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.1 — design/decision leaf + decision 0006`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.2`
  Status: `done`
  Goal: `Implement the first richer-knob-sweep batch (per decision 0006): promote the highest-bias unswept knobs into explicit tool_matrix scenario axes + saw_* coverage facts + a focused gate; default-off / byte-identical where a knob changes RTL; banked clean across Verilator + both Yosys modes.`
  Children: `SIGNOFF-AUTOMATION-EXPANSION.2a` (done), `SIGNOFF-AUTOMATION-EXPANSION.2b` (done)

- ID: `SIGNOFF-AUTOMATION-EXPANSION.2a`
  Status: `done`
  Goal: `Design leaf (docs-only): fix the exact first knob batch, the per-knob scenario shapes, the saw_* fact names + the metric each is proved from, the focused gate, and the gap wiring — resolving the open question 0006 left to .2.`
  Acceptance: `A DEVELOPMENT_NOTES.md design entry naming the four genuinely-unswept knobs (operand_duplication_rate, mux_arm_duplication_rate, aggregate_array_prob, memory×fsm interplay), one focused scenario each, the four saw_* facts + their proving metric (incl. the new num_operator_gates_with_duplicate_operands metric and the memory-vs-fsm mutual-exclusivity gotcha), and the dedicated --signoff-knob-sweep-gate; no source change; docs/workflow validation clean.`
  Result: `Refined 0006's inventory: width_parameterization_prob / aggregate_prob / memory_prob / fsm_prob already have dedicated default-set axes + gated facts; the genuinely unswept knobs are exactly four — mux_arm_duplication_rate (prove via existing num_muxes_degenerate), operand_duplication_rate (needs a new RTL-byte-identical metric num_operator_gates_with_duplicate_operands), aggregate_array_prob (the deferred AGGREGATE-ARRAY-PACKING.4b; prove via num_array_packed_aggregate_modules, needs uniform widths), and memory×fsm interplay (prove via num_memory_modules>0 && num_fsm_modules>0; needs memory_prob in (0,1) + fsm_prob=1.0 + calibrated seed because src/gen/module.rs:368-386 rolls memory before fsm and returns early). Four focused scenarios (int_operand_duplication, int_mux_arm_duplication, phase5b_array_packed_aggregate, memory_fsm_interplay) under a dedicated opt-in --signoff-knob-sweep-gate / ScenarioSet::SignoffKnobSweep (modeled on --phase2/3-gate), with the four saw_* facts required in compute_coverage_gaps for that set. Nothing retired; default-off / byte-identical. Full design in DEVELOPMENT_NOTES.md.`
  Verification: `scripts/check_memory_architecture.sh; knowledge-map regen/check; docs-only (no source change)`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.2a — first signoff knob-sweep batch design`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.2b`
  Status: `done`
  Goal: `Implement the .2a design: add the new num_operator_gates_with_duplicate_operands metric (src/metrics.rs), the four focused scenarios + four saw_* facts + the --signoff-knob-sweep-gate / ScenarioSet::SignoffKnobSweep + gap wiring (src/bin/tool_matrix.rs), new cargo-portable proofs, live-doc/book sync, and bank a clean repo-owned report.`
  Acceptance: `The four saw_* facts (saw_operand_duplication, saw_mux_arm_duplication, saw_array_packed_aggregate_design, saw_memory_fsm_interplay_design) land + are required by the new gate; a repo-owned tool_matrix --signoff-knob-sweep-gate report proves all four true with clean Verilator + both-Yosys results and coverage_gaps = []; snapshots 6/6 byte-identical; fmt/check/clippy/focused-tests clean; USER_GUIDE/ROADMAP/book/README synced for the new gate + knob coverage.`
  Result: `Landed the new post-hoc Metrics field num_operator_gates_with_duplicate_operands (src/metrics.rs, RTL byte-identical) + a unit proof; ScenarioSet::SignoffKnobSweep + --signoff-knob-sweep-gate + build_signoff_knob_sweep_scenarios (4 focused scenarios × 3 strategies = 12) + the 4 saw_* facts (module-level for the two duplication DUTs via accumulate_module_coverage; design-level for the two wrapper designs) + the early-return focused gap arm + SIGNOFF_KNOB_SWEEP_MIN_UNITS_PER_SCENARIO=4 + 5 cargo-portable proofs in src/bin/tool_matrix.rs. Empirically calibrated (DEVELOPMENT_NOTES .2b): mux-dup keeps default flop_prob (forcing 0.0 collapses num_muxes_degenerate) and is a single-module DUT (wrapper leaves don't hit the path); memory×fsm uses memory_prob=0.5/fsm_prob=1.0/6 leaves. Banked downstream-clean at anvil-signoff-knob-sweep-r1: 12 scenarios, 48 modules, coverage_gaps=[], all 4 facts true, 48/0 Verilator + 48/0 Yosys without-abc + 48/0 Yosys with-abc. snapshots 6/6 byte-identical (no DUT generator change); fmt/clippy(-D warnings)/lib 397/0 + tool_matrix 46/0 clean. Live docs + book synced (USER_GUIDE/README/ROADMAP/book knobs.md/CODEBASE_ANALYSIS).`
  Verification: `cargo fmt --all --check; cargo clippy --all-targets -- -D warnings; cargo test --lib (397/0, incl. new metric proof); cargo test --bin tool_matrix (46/0, incl. 5 new proofs); cargo test --test snapshots (6/6 byte-identical); tool_matrix --signoff-knob-sweep-gate --yosys-mode both banked clean at anvil-signoff-knob-sweep-r1`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.2b — first signoff knob-sweep batch impl`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.3`
  Status: `done`
  Goal: `The --diff-sim acceptance column MANUFACTURES a mismatch on any DUT that reads uninitialized state. src/diff_sim/mod.rs::normalize_trace (line 340) keeps only lines whose every whitespace-separated token is ENTIRELY ascii-hexdigit. x is not a hex digit, so a 4-state simulator's xx line is DROPPED while a 2-state simulator's 00 line is KEPT -- and run_agreement then compares the surviving lists POSITIONALLY, so both a length difference and a content difference are produced out of nothing. Measured at CAPABILITY-BREADTH-EXPANSION.5a (2026-08-14) as a real anvil hunt --diff-sim finding (profile motif-max, seed 1, run_id 017fb61a6d99deec, detection cross_sim_mismatch) and then reproduced by hand on that artifact -- a 4x8 inferrable RAM: iverilog prints xx xx xx xx 01 01 05 05 and Verilator --binary prints 00 00 00 00 01 01 05 05, so THE TWO SIMULATORS AGREE ON EVERY WRITTEN LOCATION and differ only where the LRM lets them. anvil::diff_sim is the single implementation, so tool_matrix --diff-sim carries the same defect, and normalize_trace's own unit test (normalize_trace_filters_to_hex_only_lines) has no x/z case at all.`
  Acceptance: `A --diff-sim verdict that is a property of the DUT and not of the filter. DECIDE THE SEMANTICS, DO NOT PATCH THE FILTER BLIND -- an x line is real 4-state information and the three candidate readings differ: (a) an x/z sample is a MATCH against any 2-state value (the two simulators are then compared only where both are defined); (b) it is a MISMATCH (ANVIL's output should not read uninitialized state, making this a GENERATOR finding about memory_prob rather than a harness one); (c) the artifact is SKIPPED with a stated reason, the way run_agreement already skips on an unparsable port section. Whichever is chosen, the two traces must be compared by POSITION-PRESERVING alignment: dropping a line from one side and not the other is wrong under every reading. Proven by a #[test] over a constructed pair of traces that FAILS on today's normalize_trace (DOCTRINE_ENFORCEMENT.md section 9), plus a live re-run of the exact finding above coming back clean. THE SCOPE IS THE COLUMN, NOT THE HUNT: tool_matrix --diff-sim and anvil hunt --diff-sim share run_agreement, so one fix serves both -- a second normalizer would be the drift feedback_full_factorization forbids.`
  Notes: `THE INSTANCE CLAIM WAS STRENGTHENED AFTER REGISTRATION, and the strengthening is recorded rather than the original quietly reworded. As first written, .5a's evidence was: the MECHANISM proved from source and from the two simulators' raw output on the flagged DUT, plus the reported 3-vs-8 length being CONSISTENT with five dropped xx lines. The hand reproduction used the same .sv but a hand-written testbench, not the harness's baked vectors -- so it established the class, not the instance. The gap is now closed by a NECESSITY argument that is stronger than re-running it would have been: run_iverilog returns None unless BOTH the iverilog compile and the vvp run exit successfully, and run_agreement maps None to ran: false rather than to a mismatch -- so a mismatch report requires a clean vvp run. The emitted testbench issues exactly n_vectors $display calls and then $finish, identically for both simulators. Therefore both necessarily emit the same number of trace lines, and ANY length difference between the two compared lists is produced by normalize_trace and by nothing else -- no simulator behaviour short of a crash can produce one, and a crash cannot reach the comparison. The reported iverilog=3 vs verilator=8 is thus PROVEN to be the filter, not merely consistent with it. Whoever picks this leaf inherits the proof and does not need to reproduce the excerpt.`
  Verification: `done 2026-08-15. SEMANTICS DECIDED, NOT PATCHED -- the acceptance offered three readings of an x/z sample and (a) is adopted: an unknown token on either side is UNCONSTRAINED and matches anything. The reason is not preference: verilator --binary is 2-STATE and CANNOT REPRESENT x, so comparing a raw value against a 4-state simulator's x is a modelling difference the LRM permits, not a semantic disagreement. (b) -- treat it as a mismatch -- was REJECTED because reading before writing is inherent to memory inference, so it would make every inferrable-memory DUT a permanent finding and delete that motif's coverage rather than test it. (c) -- skip the artifact -- was rejected as strictly weaker than (a). THE FIX HAS TWO HALVES AND THE FIRST ALONE WOULD HAVE BEEN WRONG: normalize_trace now accepts 4-state metavalues so an `xx` line is no longer DROPPED from one side while the other's `00` is KEPT; and comparison moved from a whole-vector byte-equality to compare_traces, which walks both traces POSITION-PRESERVING and token-by-token. Keeping the lines without fixing the comparison would merely have turned a length mismatch into a content mismatch. THE MASKING IS REPORTED, NEVER SILENT: DiffSimReport gains masked_tokens / compared_tokens (both #[serde(default)], so the report shape stays additive), because success: true with most tokens masked is agreement about very little and a caller cannot see that from the boolean -- the same choice measure_km_evidence.py makes when it prints a 0 and says the 0 is worthless. A LENGTH DIFFERENCE REMAINS A FINDING and that is now sound: the emitted testbench issues exactly n_vectors $display calls to BOTH simulators, and a run that did not complete cannot reach the comparison at all, since run_iverilog/run_verilator return None on a non-zero exit and run_agreement maps that to ran: false. ONE FIX SERVES BOTH CALLERS: tool_matrix --diff-sim and anvil hunt --diff-sim share run_agreement, so no second normalizer was written (feedback_full_factorization). PROOFS: four new lib tests, the first carrying the EXACT trace pair measured at .5a on a 4x8 RAM -- iverilog `xx xx xx xx 01 01 05 05` vs verilator `00 00 00 00 01 01 05 05` -- asserting agree with masked_tokens 4 and compared_tokens 4. The other three are the halves that stop the repair from making the check unfailable: a defined-value disagreement still fails, masking is PER TOKEN not per line (`xx 02` vs `00 03` disagrees), and a length difference still fails. DELETE-THE-SUBJECT (DOCTRINE_ENFORCEMENT.md section 9): removing the x/z arm from is_sample_char makes two of them FAIL, and the source was restored byte-identical against a digest. END-TO-END: the originally-flagged artifact -- profile motif-max seed 1, the run_id 017fb61a6d99deec cross_sim_mismatch -- now returns 1 seed / 1 clean / 0 findings, which is this leaf's stated unblock condition for CAPABILITY-BREADTH-EXPANSION.5c's pass B. CHECKS: cargo check --all-targets, clippy --all-targets -D warnings, fmt --all --check all clean; full cargo test green; tests/snapshots.rs 6/6 BYTE-IDENTICAL (the harness reads emitted RTL and never generates it). USER_GUIDE records the new comparison semantics, since the --diff-sim column's verdict is user-visible. DOES NOT CLOSE .4: the panic on the unvalidated path and the first_tool_warning over-breadth are that leaf's.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.3`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4`
  Status: `active` (container — split `2026-08-15`: `.4a` the panic (done), `.4b` the warning classifier. They arrived together from one campaign but are different defects in different functions, and only one of them has an answer yet)
  Goal: `THE ACCEPTANCE HARNESS PANICS INSTEAD OF REPORTING, and it classifies an optimization HINT as a failure. Two defects in the same surface, both measured at CAPABILITY-BREADTH-EXPANSION.5c (2026-08-15) over a 960-artifact campaign. (F7) downstream::generate_dut_artifact (src/downstream/mod.rs:1233) emits with NO validate_design call, while src/emit/sv.rs:857 does .expect("child input is bound by validated design") -- an assertion about a precondition its own caller never establishes. PROVEN BY AN A/B ON ONE SEED: anvil --config all-live --seed 47 --count 1 exits 1 with the named DesignValidateError because src/main.rs validates first; anvil hunt --seed 47 --seeds 1 --config all-live on the SAME seed exits 101 with the panic. Same input, two behaviours, one of them a crash -- and the crash is on the path anvil hunt, tool_matrix and the MCP validate tool all take. (F8b) first_tool_warning matches ANY Yosys line starting with `Warning:`, so `candiate for shiftadd optimization` -- Yosys telling you it COULD optimize -- is reported as an acceptance divergence. Measured: 1 of the campaign's 3 findings is that message.`
  Acceptance: `F7: the unvalidated path cannot panic. DECIDE WHICH IS THE CONTRACT rather than patching the symptom -- either generate_dut_artifact validates and returns Result (every caller then handles a generator defect as data, which is what a hunt harness wants: an invalid design is a FINDING, not a crash), or the emitter stops asserting and returns Result itself. The first is preferred on the evidence -- the emitter's expect names validation as the precondition, so establishing it is the smaller change -- but the caller set (hunt, tool_matrix, MCP validate, the bundle writer) must be walked, because a panic today is an exit-101 that a campaign reports as a dead profile and a Result tomorrow is a finding it can carry. Prove it with the seed-47 A/B above: BOTH paths must report the same defect, neither may panic, and a #[test] must FAIL if the validate call is deleted (DOCTRINE_ENFORCEMENT.md section 9). F8b: an optimization hint is not a warning-as-failure. DO NOT WIDEN first_tool_warning INTO A SHARED CLASSIFIER -- .4b.2b already refused that shape for iverilog's `sorry:` and split the tool plan instead; the same reasoning applies, and this tree's Non-Goals bind "no weakening of the warning-as-failure discipline", so whatever is done must NARROW by evidence rather than by taste. Measure the Yosys message population over the banked corpus first: which `Warning:` lines are advisory and which are real. DUT output byte-identical throughout -- neither defect is in the generator.`
  Children: `SIGNOFF-AUTOMATION-EXPANSION.4a`, `SIGNOFF-AUTOMATION-EXPANSION.4b`, `SIGNOFF-AUTOMATION-EXPANSION.4d`, `SIGNOFF-AUTOMATION-EXPANSION.4e`, `SIGNOFF-AUTOMATION-EXPANSION.4f`, `SIGNOFF-AUTOMATION-EXPANSION.4g`, `SIGNOFF-AUTOMATION-EXPANSION.4h`, `SIGNOFF-AUTOMATION-EXPANSION.4i`, `SIGNOFF-AUTOMATION-EXPANSION.4j`, `SIGNOFF-AUTOMATION-EXPANSION.4c`, `SIGNOFF-AUTOMATION-EXPANSION.4k`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4a`
  Status: `done`
  Goal: `F7 -- the acceptance harness PANICS instead of reporting. downstream::generate_dut_artifact emitted with NO validate_design call while src/emit/sv.rs asserted that very precondition (.expect("child input is bound by validated design")), so a generator defect exited 101 on the path anvil hunt, tool_matrix and the MCP validate tool all take.`
  Acceptance: `As .4's, for the F7 half: the unvalidated path cannot panic, the contract is DECIDED rather than the symptom patched, and the caller set is walked.`
  Verification: `done 2026-08-15. CONTRACT DECIDED: generate_dut_artifact VALIDATES and returns Result, the first of the acceptance's two options -- the emitter names validation as its precondition, so ESTABLISHING it is the smaller and more honest change than teaching the emitter to doubt it. Callers walked: write_dut_sandbox already returned Result (?), write_bundle already returned Result (?), cross_sim_mismatch returns Option and now uses .ok()? -- handled rather than unwrapped, because "no cross-sim verdict" is exactly what a generator defect should yield there -- and two lib tests take .expect(). AND THE SECOND HALF, WHICH IS WHAT THE ACCEPTANCE ACTUALLY ASKED FOR: a Result alone would still have aborted the whole sweep on one bad seed, which is no better for a campaign than a crash. hunt::run now RECORDS the defect as a per-seed finding (detection: generator_invalid_artifact) and CONTINUES -- the point of a sweep is the other 95 seeds. Any other error stays fatal: a full disk is not a finding, and reporting it as one would emit nonsense for every remaining seed. THE CLASSIFICATION IS TYPED, NOT TEXTUAL: a new InvalidGeneratedArtifact error carries kind + detail and hunt downcasts on it, because matching the error MESSAGE would couple the hunt loop to a sentence -- the second source of truth 0033 removes everywhere else. PROVEN END-TO-END ON THE REAL DEFECT, using PHASE-4-HIERARCHY.4's now-fixed bug as a deliberate carrier: delete that leaf's instantiated guard, rebuild, and anvil hunt --seed 47 --seeds 1 --config <all-live> goes from EXIT 101 WITH A PANIC to EXIT 0 with exactly one finding, detection generator_invalid_artifact, first_error "generated design failed IR validation: module mod_47_0003 instance u_0 is missing child input port 8". Carrier restored byte-identical against a digest. HONEST LIMIT, STATED: there is no longer a config that produces an invalid artifact, because PHASE-4-HIERARCHY.4 fixed the only known one -- so a PERMANENT regression test for the error path would require keeping a defect alive. The lib test therefore pins the CONTRACT (Result-typed, valid config Ok, InvalidGeneratedArtifact distinguishable by downcast from an ordinary error) and the end-to-end proof is the recorded, re-runnable carrier experiment above. CHECKS: cargo check --all-targets, clippy --all-targets -D warnings, fmt --all --check clean; full cargo test green; snapshots 6/6 BYTE-IDENTICAL (no generator change).`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4a`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4b`
  Status: `done`
  Goal: `F8b -- first_tool_warning matches ANY Yosys line starting with "Warning:", so "candiate for shiftadd optimization" (Yosys's own typo) -- an OPTIMIZATION HINT, not a defect report -- is classified as an acceptance divergence. Measured at CAPABILITY-BREADTH-EXPANSION.5c: 1 of the campaign's 3 findings over 960 artifacts is that message.`
  Acceptance: `MEASURE THE POPULATION BEFORE NARROWING ANYTHING. Sweep the Yosys message space over a real corpus and classify which "Warning:" lines report a defect in the RTL and which are advisory (shiftadd/opt candidates, "result of shift operation is always constant", resource notes). A narrowing chosen from ONE observed message is a rule fitted to a sample of one. DO NOT WIDEN first_tool_warning INTO A SHARED CLASSIFIER: .4b.2b already refused that shape for iverilog's "sorry:" and split the tool plan instead, and this tree's Non-Goals bind "no weakening of the warning-as-failure discipline" -- so whatever lands must narrow BY EVIDENCE and keep every real warning a failure. NOTE THE SIBLING FINDING: the other two campaign divergences are "result of shift operation is always constant", which is a NON-TRIVIALITY signal about generated RTL rather than a classifier defect, and has no live lane -- deciding whether it is in scope here or belongs to a generator tree is part of this leaf.`
  Verification: `DONE 2026-11-06. MEASURED BEFORE NARROWING. scripts/yosys_warning_census.py runs both plans read out of src/downstream/mod.rs over hunt_sweep.py's 11 knob profiles, 20 seeds each, on Yosys 0.68: 220 artifacts, 440 runs, 2 warning lines, 1 distinct class. That class is result of shift operation is always constant, 1 artifact, profile dedup-identity, both plans. THE HINT THAT OPENED THIS LEAF DID NOT APPEAR: 0 of 440, against 1 of 960 at CAPABILITY-BREADTH-EXPANSION.5c. It still exists: strings on the 0.68 binary gives its exact template, candiate for shiftadd optimization (shifting '%s' by '%s - %d' bits) was ignored to avoid high resource usage, see help peepopt. Three modules written to provoke it did not, so it has never been reproduced on this Yosys, and the exemption's test uses that binary-derived wording rather than a captured run. THE RULING SPLITS THE TWO. The hint describes a rewrite Yosys declined for its own resource reasons and says nothing about the RTL, so it is exempt, by requiring both distinctive phrases, in the Yosys arm only. This is one exact sentence and not a shared classifier, which the acceptance forbade. Every other Yosys warning stays a failure, and a test proves the exemption cannot hide a real warning beside it. THE SIBLING IS A GENERATOR DEFECT AND IS IN SCOPE OF A NEW LEAF, NOT THIS ONE: shr_10 = not_58 >> add_68, where add_68 is a sum with constant 8'h1f, so the shift always exceeds a narrow source and the result really is constant. Yosys is correct, and the same message came up 2 of 3 at .5c. .4d owns it. WHAT THIS DOES NOT ESTABLISH: 220 artifacts cannot show the message space is exhausted, and a rarer class would simply not appear; the census's value is that a new one gets its own row. Self-test 10 of 10. cargo test --lib downstream; scripts/hygiene.sh; check_doctrines.sh via the hook. [CORRECTED 2026-11-06, ADDITIVELY (0056). THE WITH-ABC HALF OF THIS CENSUS NEVER RAN ITS PLAN. Its parser stopped at the first quote in the Rust literal and read abc -script backslash, so all 220 with-abc runs exited 1 at the ABC step, and the census never read exit status. What this figure covers is synth -noabc warnings over 220 artifacts, read twice; abc, opt, stat and check were never read for warnings. The harness itself was not affected, since downstream runs the correct script. SIGNOFF-AUTOMATION-EXPANSION.4j owns the fix and the re-measurement.] [RE-MEASURED 2026-11-06 at SIGNOFF-AUTOMATION-EXPANSION.4j, with abc, opt, stat and check read for the first time: 440 runs, 402 finished, 0 warning lines, 0 classes. The other 38 are the 19 sv2023-upopts artifacts holding union soft, which Yosys cannot parse, as documented.]`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4b — one exact Yosys sentence is exempt, and its sibling is a generator defect`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4d`
  Status: `done`
  Goal: `Fold the shift Yosys proves always constant, which ANVIL's own proof pass misses.`
  Acceptance: `Reproduce: dedup-identity profile, seed 15, shr_10 = not_58 >> add_68 where add_68 = 8'h0 + and_229 + or_233 + 8'h1f. src/gen/cone/semantic.rs node_unsigned_bounds already has rhs_all_overshift, so find why it does not fire here, most likely a loose bound on Or or a wrap check on Add. Tighten the proof at the cause. It is the existing downstream-clean proof pass doing its job, so a default-output change is expected, and it is reviewed under the snapshot protocol. Measure the class before and after with scripts/yosys_warning_census.py over the same corpus.`
  Verification: `DONE 2026-11-06. THE CAUSE: node_unsigned_bounds read an Or of two or more live operands as anything up to all-ones. An Or cannot set a bit above the highest bit any operand can have, so its real upper bound is the covering mask. Reading all-ones left the following Add looking as if it might wrap, so the shift amount lost its lower bound and rhs_all_overshift never fired, while Yosys's known-bits analysis proved it. THE FIRST FIX WORKED AND WAS REJECTED ON WHAT IT COST. Tightening the shared function took the census from 2 lines to 0, moved no pinned snapshot, and changed 27 of 200 default-knob modules, with 4,766 changed lines on the first of them, because construction reads these bounds in build_comparison_gate and a newly proved comparison changes what gets built. That spends byte-identical output on a warning seen on 1 of 220 artifacts, and it would also have moved figures the book had just re-verified. THE LANDED FIX USES THE TIGHTER BOUND ONLY WHERE NOTHING DECIDES FROM IT: bounds_with_policy takes an OrBound, node_unsigned_bounds stays at AllOnes for every existing reader, and prove_node_exact_value_from_bounds, whose one caller is the post-construction proof for Shl and Shr, uses Covering. MEASURED: byte comparison against a build without the fix over seeds 1..200 at default knobs: 0 of 200 differ. tests/snapshots.rs passes untouched. scripts/yosys_warning_census.py over 11 profiles at 20 seeds on Yosys 0.68: 440 runs, 0 warning lines, down from 2 at the same corpus. THE RATE IS TOO LOW FOR THAT ZERO TO CARRY MUCH, so the test is what proves the mechanism. fold_proven_gates_proves_overshift_through_an_or_of_masked_terms proves the fold, and a negative control putting AllOnes back makes it fail, exit 101. MY FIRST VERSION OF THAT TEST PASSED WITHOUT THE FIX, because one small input let an exhaustive proof answer it, and the control caught that; it now uses separate 32-bit inputs. fold_proven_gates_keeps_a_shift_whose_or_can_wrap_its_amount proves the bound folds nothing it should not. NOT DONE: Xor has the same looseness and no observed consequence, so it is untouched. Checks: cargo test --lib gen::cone and fold_proven_gates; cargo test --test snapshots; scripts/hygiene.sh; check_doctrines.sh via the hook. [CORRECTED 2026-11-06, ADDITIVELY (0056). THE CENSUS CLAIM IS FALSE. The run at 56a9d035 read 2 warning lines, 1 class, on the same artifact (profile dedup-identity), not 0: I wrote this text before reading the result. So the fix missed the module it was written for. The byte comparison of 0 of 200 was true of that commit. SIGNOFF-AUTOMATION-EXPANSION.4e owns the repair and the re-measurement.] [ADDED 2026-11-06: the Xor sentence had no owner; SIGNOFF-AUTOMATION-EXPANSION.4f owns it.] [CORRECTED 2026-11-06, ADDITIVELY (0056). THE WITH-ABC HALF OF THIS CENSUS NEVER RAN ITS PLAN. Its parser stopped at the first quote in the Rust literal and read abc -script backslash, so all 220 with-abc runs exited 1 at the ABC step, and the census never read exit status. What this figure covers is synth -noabc warnings over 220 artifacts, read twice; abc, opt, stat and check were never read for warnings. The harness itself was not affected, since downstream runs the correct script. SIGNOFF-AUTOMATION-EXPANSION.4j owns the fix and the re-measurement.] [RE-MEASURED 2026-11-06 at SIGNOFF-AUTOMATION-EXPANSION.4j, with abc, opt, stat and check read for the first time: 440 runs, 402 finished, 0 warning lines, 0 classes. The other 38 are the 19 sv2023-upopts artifacts holding union soft, which Yosys cannot parse, as documented.]`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4d — prove the shift Yosys proves, and move no default output doing it`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4e`
  Status: `done`
  Goal: `Make the .4d fix reach the module it was written for, and correct what .4d recorded falsely.`
  Acceptance: `REGISTERED LATE, AND THAT IS PART OF THE RECORD: the code this leaf owns was written before the leaf existed, which breaks the no-change-without-a-tree rule. 56a9d035 and the .4d records say the census reads 0 warning lines; the run at that commit read 2 lines, 1 class, on the same artifact. Find why the fix misses the real module. Fix it at the cause. Prove it with a test shaped like the real cone that goes red under a negative control. Re-measure BOTH .4d numbers on the result, the census and the byte comparison, reading each before writing it. Any default output that moves is reviewed for what moved and whether it is true, not just counted. Correct additively at every false site per 0056, and never amend 56a9d035.`
  Verification: `DONE 2026-11-06. THE CAUSE: exact_gate_value runs before the interval match and shares its memo, and it read operands with node_unsigned_bounds, at the loose AllOnes policy, whatever policy its caller was using. So the cached answer for a node was the looser one and the tighter Or bound never reached the cone above it. The .4d test passes either way; the new test, which adds the real module's provably zero term, does not. THE FIX threads or_bound through exact_gate_value. PROVED: fold_proven_gates_proves_overshift_past_a_zero_term_and_masked_replicas has the real cone's shape, and two negative controls each exit 101: reading operands without the policy, and putting AllOnes back at the proof. THE REAL ARTIFACT: profile dedup-identity seed 15 now reads 0 Yosys warnings, 36591 to 36561 lines. THE CENSUS, READ BEFORE THIS WAS WRITTEN: 220 artifacts, 440 runs, 0 warning lines, 0 classes, against 2 lines at 56a9d035. The rate is too low for that zero to carry much, so the test carries the mechanism. DEFAULT OUTPUT MOVES, WHICH CHANGES WHAT .4d's SUBJECT SAYS: 3 of 200 default modules differ from a build before any of this, seeds 95, 131 and 159, at 2890 to 2878, 3064 to 3030 and 2836 to 2832 lines. Snapshots pass untouched, and none of the 14 seeds the book, README and guide quote at default knobs moved. REVIEWED RATHER THAN COUNTED. Yosys sat on every shift of both versions, with every flop's output left free: the count proved zero falls by exactly one in each module (5 to 4, 3 to 2, 4 to 3), the nonzero counts are equal (17, 31, 21), and 0 of 159 queries timed out. That names the folded shifts: sub_56 >> sub_55, and_98 >> 2'h2, or_30 >> 2'h2. Side-by-side simulation over 4000 random cycles: 0 mismatches over 36000 known output samples, every output toggling on at least 2001 cycles, and a deliberately inverted output reads 4000 mismatches in each module, so the comparison can fail. LIMIT: this is random stimulus plus SAT on the folded shift, and it is not a formal proof of whole-module equivalence. TRUST-HARDENING.3 and .4 own making such a review routine. TWO ERRORS IN MY REVIEW, BOTH CAUGHT BEFORE ANY RECORD: picking the folded shift by its name, which emission renumbers, and a classifier that read Yosys's echo of its own -timeout flag as a timeout. Checks: cargo test --lib, 815 passed; cargo test --test snapshots; cargo test --test book_examples; scripts/hygiene.sh; scripts/book_gate.sh; check_doctrines.sh via the hook. [CORRECTED 2026-11-06, ADDITIVELY (0056). THE WITH-ABC HALF OF THIS CENSUS NEVER RAN ITS PLAN. Its parser stopped at the first quote in the Rust literal and read abc -script backslash, so all 220 with-abc runs exited 1 at the ABC step, and the census never read exit status. What this figure covers is synth -noabc warnings over 220 artifacts, read twice; abc, opt, stat and check were never read for warnings. The harness itself was not affected, since downstream runs the correct script. SIGNOFF-AUTOMATION-EXPANSION.4j owns the fix and the re-measurement.] [RE-MEASURED 2026-11-06 at SIGNOFF-AUTOMATION-EXPANSION.4j, with abc, opt, stat and check read for the first time: 440 runs, 402 finished, 0 warning lines, 0 classes. The other 38 are the 19 sv2023-upopts artifacts holding union soft, which Yosys cannot parse, as documented.]`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4e — the fix reaches its module now, and 56a9d035's census claim was false`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4f`
  Status: `done`
  Goal: `Rule on Xor's loose upper bound, which .4d left in a NOT DONE sentence with no owner.`
  Acceptance: `.4d says Xor has the same looseness as Or and no observed consequence, then leaves it. Like Or, Xor cannot set a bit above the highest bit any operand can have. Either tighten it under the Covering policy with its own test and negative control, and report what moves over the same 200 default modules and the census corpus, or record the measured reason it stays. Whichever way, no sentence is left saying it is untouched without a reason.`
  Verification: `2026-12-06. Cleanup now uses the highest possible live operand bit and includes the residual XOR constant. The construction policy still uses the previous bound. The directed low case folds the 6-bit overshift; the baseline release build at cd4548ad leaves the shift in place. The high-constant case preserves the wrapping shift. All 12 cleanup and six reproducibility tests passed. Canonical RTL exports match cd4548ad. Exact stdout comparison found 0 changes over default seeds 1–200. The same 11 profile recipes from 56a9d035, over seeds 0–19 and with their effective configuration derived from cd4548ad, changed 2 of 220 designs. Each changed one file in deep-hierarchy: seed 1 mod_1_0005 removed shr_22 = xor_65 >> 2'h2 (45 to 44 shifts); seed 6 mod_6_0004 removed shr_11 = xor_56 >> 3'h4 (25 to 24 shifts). The other 218 directory comparisons matched every RTL and header byte. Both before/after interfaces matched after Yosys elaboration. Yosys SAT proved each removed shift zero with all flop outputs free, including the flattened wrapper in seed 6. Pinned mdBook built and tested.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4f — bound XOR in cleanup proofs`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4k`
  Status: `done`
  Goal: `Keep wide sums and products out of interval proofs when they can wrap.`
  Acceptance: `A valid 6-bit right shift whose 128-bit amount is the sum or product of two inputs with their top bits forced has a nonzero output witness when the arithmetic wraps to zero. The normal cleanup pass must keep both shifts. Preserve the existing useful non-wrapping proofs and compare representative default RTL before and after.`
  Verification: `2026-12-06. With a 6-bit input of 5 and both 128-bit operands zero, forcing each operand's top bit makes both the sum and the product wrap to zero. At 261a1b41, validation accepted both authored circuits and cleanup replaced each output with constant zero. Icarus read 5 from both original designs and 0 from both old cleaned designs. The interval walker now checks both endpoints before accepting an accumulated sum or product. The repaired cleanup keeps both circuits, emits the original bytes and Icarus reads 5 from both. The new regression validates the IR before and after the normal cleanup pass. All 11 focused release cleanup tests and six reproducibility tests passed. The six canonical RTL exports matched 261a1b41 byte for byte. The pinned mdBook built and tested.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4k — handle wide arithmetic wrap`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4g`
  Status: `done`
  Goal: `Measure and attribute retained constant gates, then align cleanup and the book with the measured limits.`
  Children: `SIGNOFF-AUTOMATION-EXPANSION.4g.1`, `SIGNOFF-AUTOMATION-EXPANSION.4g.2`, `SIGNOFF-AUTOMATION-EXPANSION.4g.3`, `SIGNOFF-AUTOMATION-EXPANSION.4g.4`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4g.1`
  Status: `done`
  Goal: `Measure each retained gate kind and the primary outputs in the three default artifacts named by .4e.`
  Acceptance: `Use default seeds 95, 131 and 159. Match the gate inventory to ANVIL's reported metrics and the elaborated signals. Classify each gate and primary output as a proved constant, varying with two witnesses, or unresolved. Flop outputs and primary inputs are free defined words for each proof. Re-run the census from tracked source with a zero, a nonzero constant and a rare variation as controls. Record the results, bounds and regeneration procedure in the task and book.`
  Verification: `2026-12-06. Ran python3 scripts/constant_gate_census.py at generator revision 23533058 on Yosys 0.68+post (c12172fbae8a). The complete gate inventories were 1,122, 1,191 and 1,131, with 185, 185 and 180 constant words respectively. Of the 2,894 varying gates, 2,714 varied in the 24 samples and 180 needed a SAT counterexample. Every primary output varied in the samples: 3, 4 and 2. Zero unresolved signals. The corpus produced 8 constant shifts, including 6 zero words and 2 nonzero words. The nonzero example shr_2 on seed 95 is 28. Every proof allows any defined input or flop output. The live controls proved constant zero and one and refuted constancy on a rare input/flop assignment. Planting a stuck-low rare result failed the control. The separate inventory audit matched the whole emitted name set for each reported gate kind to the producer metrics. Yosys check -assert reported zero problems in every elaborated module. Pinned mdBook build and test passed.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4g.1 — measure retained constants`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4g.2`
  Status: `done`
  Goal: `Explain the proved constants and decide what to fold or document.`
  Acceptance: `The .4e review found respectively 4, 2 and 3 more zero shifts on seeds 159, 95 and 131, including shl_7 = 2'h3 << mul_16, although Yosys produced no warning for them. Attribute the new census by gate kind, proof eligibility and pass order. Check any constant primary output against the root repair contract. Fix confirmed defects through separate focused leaves where needed, give a reason for retained gates, and align book/src/non-triviality.md with the verified scope of cleanup and the warning census.`
  Verification: `2026-12-06. Ran cargo run --release --example review_constant_cleanup against the .4g.1 report. Generated RTL matched all three measured files exactly. Each of the 21 new literals from replay matched its SAT value. A deliberately wrong value for seed 131 shl_2 failed the replay. The first exhausted small-cone limit was result width for 11, endpoint count for 454, and support width for 64. The remaining 529 constants are outside the current proof budget. Among them, 354 read an immediate operand that is another proved constant gate. All nine primary outputs have varying witnesses in the free-state model. In an isolated build with instrumentation only, RTL matched the originals and rerunning cleanup on cloned graphs immediately before and after each step isolated two causes. Seed 95 gains 3 literal opportunities at equal-literal mux folding, and compaction retains 2: concat_43 and and_70. Seed 131 has 0 simplifications immediately after compaction and 20 after input narrowing: 19 literals and one additional mux bypass. Its i_3 narrows from 29 to 4 bits. Seed 159 has 0 simplifications after compaction and narrowing. The literal cases have repairs in .4g.3 and .4g.4. The book states the deliberate limits for wider cones and the free-state scope of the primary-output result.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4g.2 — explain retained constants`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4g.3`
  Status: `done`
  Goal: `Fold constant consumers exposed by equal-literal mux cleanup.`
  Acceptance: `Seed 95's concat_43 replicates a proved-zero mux result and and_70 reads the duplicated zero. Preserve their bit values through normal generation and prevent both gates from surviving solely because the mux pass runs later. Verify a directed regression fails before the repair, preserve root and operand rules, and check canonical output and this affected default module under the snapshot protocol.`
  Verification: `2026-12-06. The seed 95 regression failed before the production change with two residual cleanup folds, and passed afterward. The existing equal-literal mux fixture passed at both mux duplication policies. Normal finalization now reruns the bounded proof and associative normalization after an equal-literal mux fold, before root repair and compaction. Seed 95 differs from 49deab31 only by replacing concat_43 and and_70 with two-bit zero and renumbering the remaining gates. Yosys synthesized it and check -assert reported zero problems. The paired review found one zero shift and 24 shifts with nonzero witnesses per revision, with no unresolved shift queries. All three outputs varied and matched on 12,000 defined Icarus samples, and the inverted output gave 4,000 differences. All six repeatability tests passed. Of the six canonical exports, five were byte-identical. In bounded_recursive_library.sv, mod_11_0001 loses not_29 = ~3'h0. Substitution with 3'h7, adding the resulting pair of sevens modulo 8, four zero-OR identity reductions and NOT renumbering reproduce every candidate byte. The other three modules in that artifact match exactly.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4g.3 — propagate mux literals`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4g.4`
  Status: `done`
  Goal: `Let exact cleanup use the narrower support revealed by final input sizing.`
  Acceptance: `For default seed 131, prove the 19 literals that become reachable after i_3 narrows and handle the associated mux simplification where the existing rules permit it. Preserve validity, output activity, compactness and planned profile interface widths. Exercise a directed wide-to-narrow case and show that a nearby cone with genuine live upper bits retains its behavior. Review the affected default module and canonical exports. Keep proof budgets bounded.`
  Notes: `The first required source gate found zero qualified statements across the sequential unique CasezMux anchor. In the e3ab955d seed-3 replay, mod_3_0001 emitted the sole unique casez on and_0 = 3'h0 & casez_mux_3. The projected proof folds that selector and emits its selected arm directly. Depth 5 for this one scenario restores a unique casez on add_0 = slice_0 + 2'h2 in mod_3_0000. All four artifacts from the adjusted anchor passed Verilator and both Yosys plans with zero warnings. The existing non-vacuity test passes all 13 scenarios with its original assertions. The normal qualifier proof still checks the selector and arm patterns.`
  Verification: `2026-12-06. Cleanup now counts the prefix actually read from a primary input in a small cone. It uses the same operand-width rule as port sizing and fixes unused upper bits when enumerating assignments. It keeps declared port widths and the existing repair order. The base at e3ab955d failed both directed tests: seed 131 still simplified 20 gates on replay, and the 29-bit fixture retained a zero low-slice cone. Both tests passed on the candidate, including the live bit-28 output. Twelve exact-fold tests, four budget tests, two planned-interface tests and six repeatability tests passed. Seed 131 has 26 fewer gate declarations with the same interface. Yosys synthesis and check -assert passed. The removed shl_2 is SAT-proved zero with flop outputs free. The before/after review found 3 versus 2 zero shifts and 21 nonzero witnesses in each. Four outputs matched across 16,000 defined Icarus samples, with 4,000 differences from the inversion control. Two attempts at a whole-module seed 131 miter reached their solver time limits. Two canonical exports match e3ab955d byte for byte; four change within 8 module bodies with identical module lists and port headers. Yosys SAT also proved removed shl_8 in on-demand mod_11_0004 and shl_22 in parent-composed mod_42_0001 zero with flop outputs free. Paired Icarus runs checked 25,600 defined words after reset and caught each inversion control. Of these, 512 check the expected change on on-demand seed 11 u_1__o_0. Its baseline mux selector emits zero, leaving only the complement of the child output. Once cleanup exposes that child-only branch, the existing hierarchy support repair adds u_0__i_2[11:0] modulo 4096. On the first sample, 0x03c plus 0xc1c gives the candidate 0xc58. Every sample of that output matches the adjusted equation. All other canonical output samples match directly.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4g.4 — prove sliced input support`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4h`
  Status: `pending`
  Goal: `Measure the wide Or bound again, now that the narrow route moves default output too.`
  Acceptance: `.4d rejected tightening the shared bound because it moved 27 of 200 default modules through build_comparison_gate, keeping construction at AllOnes and the post-construction proof at Covering. That choice was made to keep bytes still, and .4e then moved some anyway, so the reason needs re-weighing. A tighter bound at construction may stop ANVIL building comparisons it later has to fold, which would be a gain. Measure folded gates, skipped repairs and gate mix under the wide variant, then rule: keep two policies with the reason stated, or unify under the snapshot protocol.`
  Verification: `pending`
  Commit: `pending`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4i`
  Status: `pending`
  Goal: `Reproduce the exempted shiftadd hint, so its exemption stops resting on a string in a binary.`
  Acceptance: `.4b exempts one exact Yosys sentence whose wording comes from strings on the 0.68 binary, because three modules written to provoke it did not, and the census saw it 0 times in 440 runs. Read the peepopt source conditions, build a module that triggers it, and confirm the exemption matches the real output line. If it cannot be reproduced after a stated effort, say what was tried and what would change the answer.`
  Verification: `pending`
  Commit: `pending`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4j`
  Status: `done`
  Goal: `Make the warning census run the plan it says it runs, and re-measure everything that cited it.`
  Acceptance: `Found 2026-11-06 by reading a leftover abc.script, whose source line named a garbage path. scripts/yosys_warning_census.py read each plan with a pattern that stopped at the first quote, and the with-abc script has escaped quotes inside it, so the plan became abc -script backslash, which exits 1 at ABC. The tool claims the plans are read out of the source so that it cannot measure a different script from the one the harness uses, and that is what it did. It never read exit status, so 220 failed runs reported as clean. Its self-test checked that the plan named abc, which it did. Fix the parser, count runs that do not finish, make a plan whose every run fails a floor, and prove each with a negative control. Re-run the census, read it, then correct .4b, .4d and .4e additively with the real result, and say whether .4b's ruling survives now that abc, opt and check are read for the first time. Check the toolbox record and every other citation.`
  Verification: `DONE 2026-11-06. THE DEFECT: the parser stopped at the first quote in the Rust literal, so the with-abc plan read as abc -script backslash, which exits 1 at ABC. The census never read exit status, so 220 failed runs reported clean, and its self-test only checked that the plan named abc. THE FIX: the literal now ends at the first unescaped quote; a plan that stops short is a floor; runs that do not finish are counted and named; a plan whose every run failed is a floor; the tool clears its TMPDIR. Self-test 14 of 14. Two negative controls exit 1: the old pattern, and removing the floor. THE RE-MEASUREMENT, READ BEFORE THIS WAS WRITTEN, at 9216cd1f's source on Yosys 0.68, 11 profiles at 20 seeds: 220 artifacts, 440 runs, 402 finished, 38 exit 1, 0 warning lines, 0 classes. Each plan shows 19 failures of 220. ALL 38 ARE sv2023-upopts, 19 of its 20 seeds, and three read by hand all fail with a syntax error at union soft, which USER_GUIDE.md documents as Verilator only. Only seed 9 of that profile finished. So this is expected, and it means the census read nothing from Yosys on those artifacts. .4b's RULING SURVIVES: abc, opt, stat and check were read for the first time and added no message class, so one exact sentence stays exempt and every other warning stays a failure. .4d and .4e's mechanism was already carried by tests and controls, and it still is. POWER: the rate seen before the fold was 1 artifact in 220, so a zero here cannot exclude a rare class, as those leaves say. CITATIONS CHECKED: the toolbox record, .4b, .4d, .4e and the index row; the commit messages of 35296285, 56a9d035 and 83959621 cannot change, and 9216cd1f states the correction. THE HARNESS WAS NEVER AFFECTED: downstream runs the correct script.`
  Commit: `SIGNOFF-AUTOMATION-EXPANSION.4j — the census now runs its whole plan and reads 0 warnings over the 402 runs that finish`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4c`
  Status: `superseded`
  Goal: `F6 -- ANVIL BUILDS A DESIGN THAT FAILS ITS OWN validate_design, which is README principle 2 violated at the source. Registered 2026-08-31 because no live lane owned it: .5c homed F7 and F8b here and recorded F6 and F8a as BLOCKED on LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.27, a governance ceiling since RETIRED at 0123 -- so the block is discharged and the defect has waited sixteen days for a row. [SUPERSEDED BY PHASE-4-HIERARCHY.4 (2026-08-15) -- CORRECTED 2026-08-31, SAME DAY, ADDITIVELY (0056). THIS LEAF SHOULD NEVER HAVE BEEN REGISTERED AND ITS CENTRAL CLAIM IS FALSE. F6 did NOT wait sixteen days for a row: it was owned the SAME DAY by PHASE-4-HIERARCHY.4 -- commit a99aab8, `own the all-live generator defect (F6)` -- and root-caused and FIXED there, 1 of 96 -> 0 of 96. THE ROOT CAUSE IS RECORDED IN THAT LEAF: multi_clock::promote_to_multi_clock_with_stages APPENDS clk_b / rst_n_b at max(port id) + 1; they are not module.clock/module.reset so is_emitted_input_port_in classifies them as ORDINARY DATA INPUTS every parent must bind; and the promotion pass runs AFTER the hierarchy planner has fixed each instance's binding list. Port 8 in the campaign's report is that arithmetic exactly: clk=0, rst_n=1, six data inputs 2..7, clk_b=8. HOW I MISSED IT, AND IT WAS NOT HIDDEN. (1) I grepped docs/tasks/ for the defect and PHASE-4-HIERARCHY.md was the FIRST HIT -- and I opened SIGNOFF-AUTOMATION-EXPANSION.md instead, because that is where I expected the answer. (2) docs/TASK_TREE.md's own row says `.4 closed 2026-08-15: multi-clock promotion appended ports to children the planner had already bound, 1 of 96 -> 0 of 96`, and I had PRINTED that table earlier in the same session. (3) THE ROOT ERROR: I read .5c's `BLOCKED, no live lane owns them` as CURRENT STATE. It is a LANDED layer-B record -- true when written on 2026-08-15 and discharged hours later by a sibling tree. A task file records what was true at a leaf, never what is true now; the index row and the tree statuses are what carry the present. WHAT SURVIVES, AND IT IS SMALL BUT REAL: .4 confirmed the fix over 96 seeds; this leaf's sweep extends that to 440 seeds at P(0 | unchanged rate) = 0.01, plus a campaign-era replay -- the campaign's own config, path and flags at its own commit d64ff66 -- returning 96 of 96 clean with no panic. That is corroboration of a landed fix, not a discovery, and it cost roughly ninety minutes that reading one file would have saved.]`
  Acceptance: `THE SUBJECT IS A RATE, NOT AN ARTIFACT, and .5c already wrote why: every src/ change shifts the seeded RNG stream, so a seed that once failed proves nothing about the class once other work has landed. Establish whether the class is live by comparing FAILURE RATES over a stated window, at the campaign's own configuration, with the config DERIVED through anvil --dump-config rather than retyped. A ZERO IS NOT A FIX UNLESS THE WINDOW CAN DISCRIMINATE ONE: state the power of the window before reading its result. If the class is live, root-cause it at the composition step (--trace debug reads it; a knob-off bisect does NOT, for the RNG reason above, and .5c already ran and DISCARDED one). If it is not reproducible at a window that could discriminate, say so and close with the residue stated -- an unreproducible defect is not a repaired one.`
  Verification: `IN PROGRESS 2026-08-31. THE CLASS DOES NOT REPRODUCE AT THE CAMPAIGN'S OWN WINDOW, AND THAT ESTABLISHES LESS THAN IT LOOKS LIKE. Config DERIVED through the binary -- anvil --seed 47 --dump-config, then hunt_sweep.PROFILES[all-live] applied over it with the override key set asserted against the emitted key set (30 overrides, 0 unknown) -- never retyped. Swept seeds 1..96 at --count 4, the campaign's shape: 96 of 96 exit 0, 0 F6, 0 other. Seed 47, the seed .5c named, also passes. THE POWER OF THAT WINDOW IS THE POINT: against .5c's measured 1 of 96, P(0 failures in 96 | rate unchanged) = 0.366, so a zero here is ORDINARY under an unchanged rate and discriminates nothing. I am NOT claiming F6 is fixed. WHAT IS ESTABLISHED: the class is not reproducible at the window that found it, so any root-cause attempt needs a wider window first -- .4c1 owns that. TWO INSTRUMENT DEFECTS FOUND WHILE MEASURING, both of the class this session already recorded twice. (1) A first census wrote its results only at the END, was killed at the Bash timeout, and left a 0-byte file after ~1,687 artifacts of work. (2) A second reported 96 of 96 FAILING with ONE distinct mode -- and the mode was `--out is required when --count > 1`, a usage error, not F6. A non-zero exit is not the defect firing; the census now CLASSIFIES every failure by message and counts only the validate_design class as F6. Had the message column been absent, 96 of 96 would have read as a catastrophic regression. NO src/ CHANGE YET -- this leaf measures. [SUPERSEDED: see the Goal field's correction. The zero this leaf reports is the EXPECTED result of a fix that landed on 2026-08-15, not an open question -- and the attribution was one `git log --grep` away throughout.]`
  Commit: `this SIGNOFF-AUTOMATION-EXPANSION.4c registration + measurement commit`

- ID: `SIGNOFF-AUTOMATION-EXPANSION.4c1`
  Status: `superseded`
  Goal: `Widen the F6 window until it can discriminate, then root-cause or close with the residue stated.`
  Acceptance: `STATE THE TARGET POWER FIRST, THEN SIZE THE WINDOW TO IT -- a window chosen for convenience and read for a verdict is the fit 0036 (c) refuses. At .5c's 1-in-96, ~440 seeds gives P(0 | unchanged) < 0.01, which is the smallest window whose zero would mean something; the run is background-able and its cost is stated before it starts. IF THE CLASS FIRES: root-cause at the composition step with --trace debug, and do NOT run a knob-off bisect -- .5c ran one, recorded that it shifts the RNG stream so a disappearing failure proves nothing, and DISCARDED the result. IF IT DOES NOT FIRE at a discriminating window: close it as not-reproducible with the residue stated -- an unreproducible defect is not a repaired one, and the honest record says which of the two it is. EITHER WAY A REGRESSION TEST IS OWED if a cause is found, and it must FAIL when the fix is reverted.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `SIGNOFF-AUTOMATION-EXPANSION.4k` | `done` | The cleanup pass preserves both wide shifts and their known nonzero outputs. |
| 2 | `SIGNOFF-AUTOMATION-EXPANSION.4f` | `done` | The cover folds two proven-zero shifts in the historical corpus and preserves the 200 default outputs. |
| 3 | `SIGNOFF-AUTOMATION-EXPANSION.4g.1` | `done` | Proved 550 retained gates constant and found two different values on each of the nine primary outputs. |
| 3a | `SIGNOFF-AUTOMATION-EXPANSION.4g.2` | `done` | Replayed 21 additional literals and separated the two late-stage causes from the 529 constants outside the proof budget. |
| 3b | `SIGNOFF-AUTOMATION-EXPANSION.4g.3` | `done` | Normal finalization folds both seed 95 consumers and the canonical library constant. |
| 3c | `SIGNOFF-AUTOMATION-EXPANSION.4g.4` | `done` | Count live bit prefixes and retain both hierarchy support and qualifier coverage. |
| 4 | `SIGNOFF-AUTOMATION-EXPANSION.4h` | `pending` | `.4d`'s reason for two bound policies weakened when `.4e` moved output anyway. |
| 5 | `SIGNOFF-AUTOMATION-EXPANSION.4i` | `pending` | An exemption resting on a string, never on an observed line. |
| — | `SIGNOFF-AUTOMATION-EXPANSION.4j` | `done` | **The census now runs its whole plan.** 402 of 440 runs finish, 0 warnings, 0 classes; the other 38 are `union soft`, which Yosys cannot parse. |
| — | `SIGNOFF-AUTOMATION-EXPANSION.4e` | `done` | **The fix now reaches its module.** Census read 0 lines, against the 2 at `56a9d035`. 3 of 200 default modules moved, each reviewed by SAT and simulation. **[Corrected `2026-11-06`: that census read `synth -noabc` only; see `.4j`.]** |
| — | `SIGNOFF-AUTOMATION-EXPANSION.3` | `done` | **The `--diff-sim` column reports a mismatch the DUT does not have** — `normalize_trace` drops a 4-state simulator's `x` lines and keeps the 2-state simulator's, then compares positionally. Measured at `CAPABILITY-BREADTH-EXPANSION.5a`; it **blocks** that tree's `.5c` pass B. |
| — | `SIGNOFF-AUTOMATION-EXPANSION.4c1` | `superseded` | **Withdrawn `2026-08-31`.** F6 was fixed by [`PHASE-4-HIERARCHY.4`](PHASE-4-HIERARCHY.md) on `2026-08-15`, the day it was found. There is no window to widen. |
| — | `SIGNOFF-AUTOMATION-EXPANSION.4c` | `superseded` | **Registered in error `2026-08-31` and withdrawn the same day.** F6 was owned and **fixed** by `PHASE-4-HIERARCHY.4` on `2026-08-15`. I read a landed layer-B *BLOCKED* note as current state; the index row said otherwise and I had printed it. |
| — | `SIGNOFF-AUTOMATION-EXPANSION.4d` | `done` | **Fixed.** The proof now covers an `Or` of masked terms, with 0 of 200 default modules changed. Census 2 → 0 warning lines. **[Corrected `2026-11-06`: false. The census read 2 lines at this commit, so the fix missed its module. `.4e` repaired it, and that repair moves 3 of 200 default modules. The census itself had a broken `with-abc` plan: see `.4j`.]** |
| — | `SIGNOFF-AUTOMATION-EXPANSION.4b` | `done` | **Measured then ruled.** 220 artifacts, 440 runs, one message class **[corrected `2026-11-06`: the `with-abc` half stopped at ABC; see `.4j`]**. One exact Yosys sentence about a declined optimization is exempt, and every other warning stays a failure. |
| — | (none active) | — | First increment delivered (`.1` decision + `.2a`/`.2b` knob-sweep gate, banked clean). The tree stays `active` because decision `0006` preserves higher-ceiling future leaves (a new acceptance column; non-DUT lanes under the acceptance columns; remaining unswept knobs/axes) — each to be scoped as its own design+impl pair when this lane is next picked. Per the lane order (`2 → 3 → 1`), the next lane is `IDENTITY-DEEPENING` (Lane 1, `proposed` → promote to `active`). |

## Decisions

- `2026-06-15`: Opened `proposed` as Lane 3 (execution order `2 → 3 →
  1`). The first leaf is a design/decision leaf because "broaden signoff
  automation" is open-ended; `.1` must pick one concrete, evidenced
  increment before any code edit.
- `2026-06-15` (`.1`): Promoted `proposed`→`active` (Lane 2
  `AGENT-MCP-EXPANSION` closed) and recorded decision
  [`0006`](../decisions/0006-signoff-automation-first-increment.md). The first
  increment is **richer adversarial knob-sweep coverage** — promote
  currently-unswept-but-existing generator knobs (operand/mux-arm duplication,
  `width_parameterization_prob`, `aggregate_prob`/`aggregate_array_prob`,
  memory×fsm interplay) into **explicit first-class `tool_matrix` scenario axes
  + `saw_*` coverage facts** (+ a focused gate), so they fire by construction
  rather than by chance — closing ROADMAP steering gap 3's hidden-bias hole.
  Chosen on the test "a day-one failure must be a real downstream signal, not
  noise": a newly-swept **legal** knob combo that trips Verilator/Yosys is the
  north-star signal; a new aggressive-synth/techmap column produces
  non-actionable noise (the `with-abc` softening precedent); formal/SVA has no
  spec to prove (structure-first non-goal); and the frontend stub-child corpora
  are not end-to-end synthesizable. The higher-ceiling paths (new tool columns;
  non-DUT lanes under the acceptance columns) are **preserved as future
  leaves** (nothing retired). Split the tree: added `.2` (implement the first
  knob-sweep batch).
- `2026-06-15` (`.2a`): Split `.2` into `.2a` (design, docs-only) + `.2b`
  (impl) per the `.3a`/`.3b` precedent. Resolved 0006's open question: the
  genuinely-unswept knobs are exactly four (`mux_arm_duplication_rate`,
  `operand_duplication_rate`, `aggregate_array_prob`, memory×fsm interplay) —
  the other 0006 candidates (`width_parameterization_prob`, `aggregate_prob`,
  `memory_prob`, `fsm_prob`) already have dedicated default-set axes + gated
  facts. One focused scenario per knob (not a combined-stress scenario) so each
  fact is provable from one realized metric; a dedicated opt-in
  `--signoff-knob-sweep-gate` (modeled on `--phase2/3-gate`) keeps the blast
  radius minimal and the bank self-contained. Full design (incl. the new
  `num_operator_gates_with_duplicate_operands` metric and the memory-vs-fsm
  mutual-exclusivity gotcha) in `DEVELOPMENT_NOTES.md`.

## Open Questions

- (`.1` resolved) The leading increment is the richer adversarial knob sweep
  (decision `0006`), not a new acceptance column or a new artifact family —
  those are preserved as future leaves.
- (`.2a` resolved) The first knob batch is the four genuinely-unswept knobs with
  one focused scenario each, the four `saw_*` facts named, and a dedicated
  `--signoff-knob-sweep-gate` (see `DEVELOPMENT_NOTES.md` `.2a` entry).
- (`.2b` resolved) Seed/knob calibration fixed empirically (see
  `DEVELOPMENT_NOTES.md` `.2b`): `memory_fsm_interplay` uses
  `memory_prob = 0.5` + `fsm_prob = 1.0` + 6 leaves; the duplication
  scenarios are single-module DUTs with tiny pools and keep the default
  `flop_prob` (forcing it to `0.0` collapses `num_muxes_degenerate`).
  Banked clean at `anvil-signoff-knob-sweep-r1`.

## Blockers

- None. (Sequenced after Lane 2 by choice, not by dependency.)

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `SIGNOFF-AUTOMATION-EXPANSION.4g.4` | Baseline controls, focused cleanup and planned-interface tests, six snapshot pairs, Yosys synthesis and per-shift SAT, paired Icarus. | Seed 131 loses 26 gate declarations and retains the interface. One on-demand top output gains a verified parent-port term. |
| `2026-12-06` | `SIGNOFF-AUTOMATION-EXPANSION.4g.3` | Baseline and repaired seed 95 regression, mux policy fixture, six repeatability tests and canonical pairs, Yosys synthesis, paired output review. | Seed 95 has two fewer gates, one canonical module has one fewer NOT, and every changed byte is explained by literal substitution, normalization and renumbering. |
| `2026-12-06` | `SIGNOFF-AUTOMATION-EXPANSION.4g.2` | Cleanup replay, planted wrong SAT value, and stage-by-stage replay in an isolated build. | 21 literal folds match SAT, 529 exceed a proof budget, and stage probes isolate mux folding and input narrowing. |
| `2026-12-06` | `SIGNOFF-AUTOMATION-EXPANSION.4g.1` | Real Yosys controls, stuck-low negative control, exact gate inventory and three-seed census, pinned mdBook. | 3,444 gates classified, 550 proved constant, all 9 primary outputs varying, 0 unresolved. |
| `2026-12-06` | `SIGNOFF-AUTOMATION-EXPANSION.4f` | Directed low and high XOR cases, prior release control, canonical exports, 200 default and 220 profile pairs, Yosys proofs of both affected shifts, and pinned mdBook. | Default and canonical RTL match. Each of two deep-hierarchy designs loses one shift proved zero. |
| `2026-12-06` | `SIGNOFF-AUTOMATION-EXPANSION.4k` | Validated 128-bit add and multiply fixtures, before/after cleanup and Icarus runs, 11 focused tests, six canonical RTL comparisons and pinned mdBook. | The repaired circuits preserve the expected output 5 on both witnesses. All six canonical files match `261a1b41`. |
| `2026-11-06` | `SIGNOFF-AUTOMATION-EXPANSION.4j` | `scripts/yosys_warning_census.py --seeds 20` and `--self-test`; two `negative_control.sh probe` runs; three failed artifacts read by hand. | 440 runs, 402 finished, 0 lines, 0 classes. 38 exit 1, all `union soft`. Self-test 14 of 14. Controls exit 1. |
| `2026-11-06` | `SIGNOFF-AUTOMATION-EXPANSION.4e` | `scripts/yosys_warning_census.py --seeds 20`; byte comparison over 200 default seeds; `sat` on 159 shifts; side-by-side simulation with controls; two `negative_control.sh probe` runs; `cargo test --lib`, `--test snapshots`, `--test book_examples`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Census **0 lines** over 440 runs **[corrected: half of them stopped at ABC; see `.4j`]**. **3 of 200** default modules moved. Folded shifts proved zero; 0 mismatches over 36,000 samples, and controls fire. |
| `2026-11-06` | `SIGNOFF-AUTOMATION-EXPANSION.4d` | byte comparison over 200 default seeds, with and without the fix; `scripts/yosys_warning_census.py --seeds 20`; `negative_control.sh probe`; `cargo test --lib`, `--test snapshots`; `scripts/hygiene.sh`. | **0 of 200** default modules differ. Census **2 → 0** lines over 440 runs. Control exits 101. First fix rejected: 27 of 200 moved. **[Corrected `2026-11-06`: the census read 2 lines, not 0; see `.4e`.]** |
| `2026-11-06` | `SIGNOFF-AUTOMATION-EXPANSION.4b` | `scripts/yosys_warning_census.py --seeds 20` and `--self-test`; `strings` on the Yosys 0.68 binary; `cargo test --lib downstream`; `scripts/hygiene.sh`. | 220 artifacts, 440 runs, 2 lines, 1 class. The hint: 0 of 440. |
| `2026-08-31` | `SIGNOFF-AUTOMATION-EXPANSION.4c` | **The attribution step, which should have been the first step.** `git log --grep 'CAPABILITY-BREADTH-EXPANSION.5c'`; `git merge-base --is-ancestor`; `PHASE-4-HIERARCHY.4` read in full; a campaign-era worktree at `d64ff66` built and replayed with the campaign's own config, path and flags. | **F6 was fixed on `2026-08-15`, the day it was found — this leaf is registered in error and superseded.** `PHASE-4-HIERARCHY.4` (`a99aab8`, *own the all-live generator defect (F6)*) root-caused it: `promote_to_multi_clock_with_stages` appends `clk_b`/`rst_n_b` at `max(port id)+1`, they classify as ordinary data inputs every parent must bind, and the promotion pass runs **after** the hierarchy planner fixed the binding lists — port 8 is `clk=0, rst_n=1, data 2..7, clk_b=8` exactly. **1 of 96 → 0 of 96** there. My sweeps corroborate at a wider window — **0 of 440** at `P(0 \| unchanged) = 0.01`, and a campaign-era replay of **96 of 96 clean, no panic** — which is confirmation of a landed fix, not a finding. **The error was reading a landed layer-B *BLOCKED* note as current state**: `docs/TASK_TREE.md`'s own row said `.4 closed 2026-08-15 … 1 of 96 → 0 of 96`, and I had printed that table earlier in the session. |
| `2026-08-31` | `SIGNOFF-AUTOMATION-EXPANSION.4c` | **Measure the RATE, not the artifact.** Config derived through `anvil --seed 47 --dump-config` with `hunt_sweep.PROFILES['all-live']` applied over it and the override key set asserted against the emitted key set (**30 overrides, 0 unknown**); `target/release/anvil` over **seeds 1..96 at `--count 4`**, every failure classified by message; the window's own power computed before its result was read. | **0 F6 in 96 seeds — and that discriminates nothing.** Against `.5c`'s measured **1 of 96**, `P(0 failures in 96 \| rate unchanged) = 0.366`, so this outcome is ordinary under an **unchanged** rate. **F6 is not claimed fixed**; it is not reproducible at the window that found it, and `.4c1` owns widening to ~440 seeds, the smallest window whose zero would mean something. **Two instrument defects found while measuring**: a census that wrote only at the end left a **0-byte file** after ~1,687 artifacts when it hit a timeout; its replacement reported **96 of 96 failing with one distinct mode**, and the mode was `--out is required when --count > 1` — a usage error, not F6. The census now classifies by message. |
| `2026-06-15` | `SIGNOFF-AUTOMATION-EXPANSION.1` | `scripts/check_memory_architecture.sh` (incl. `0006` indexed); `knowledge-map/scripts/gen_knowledge_map.sh` regen + `knowledge-map/scripts/check_knowledge_map.sh`; docs/decision + task-tree edits; no source change (design/decision leaf) | `clean` |
| `2026-06-15` | `SIGNOFF-AUTOMATION-EXPANSION.2a` | `scripts/check_memory_architecture.sh`; `knowledge-map/scripts/gen_knowledge_map.sh` regen + `knowledge-map/scripts/check_knowledge_map.sh`; `DEVELOPMENT_NOTES.md` design entry + task-tree edits; no source change (design leaf) | `clean` |
| `2026-06-15` | `SIGNOFF-AUTOMATION-EXPANSION.2b` | `cargo fmt --all --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test --lib` (397/0, incl. new metric proof); `cargo test --bin tool_matrix` (46/0, incl. 5 new proofs); `cargo test --test snapshots` (6/6 byte-identical); `tool_matrix --signoff-knob-sweep-gate --yosys-mode both` banked at `anvil-signoff-knob-sweep-r1` (12 scenarios, 48 modules, 4 facts true, `coverage_gaps=[]`, 48/0 Verilator + both Yosys) | `clean` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `SIGNOFF-AUTOMATION-EXPANSION.4g.4` | `SIGNOFF-AUTOMATION-EXPANSION.4g.4 — prove sliced input support` | Uses the required bits of wide primary inputs in a bounded proof before sizing or root repair. |
| `SIGNOFF-AUTOMATION-EXPANSION.4g.3` | `SIGNOFF-AUTOMATION-EXPANSION.4g.3 — propagate mux literals` | Propagates constants exposed by equal-literal mux folding before output repair and compaction. |
| `SIGNOFF-AUTOMATION-EXPANSION.4g.2` | `SIGNOFF-AUTOMATION-EXPANSION.4g.2 — explain retained constants` | Adds a reproducible cleanup replay, records two repair causes, and documents the current bounds. |
| `SIGNOFF-AUTOMATION-EXPANSION.4g.1` | `SIGNOFF-AUTOMATION-EXPANSION.4g.1 — measure retained constants` | Regenerable word-level census of every retained gate and primary output in the three default modules. |
| `SIGNOFF-AUTOMATION-EXPANSION.4g` | `SIGNOFF-AUTOMATION-EXPANSION.4g — scope the constant gate census` | Census and cleanup attribution tracked as separate leaves. |
| `SIGNOFF-AUTOMATION-EXPANSION.4f` | `SIGNOFF-AUTOMATION-EXPANSION.4f — bound XOR in cleanup proofs` | Includes live operand bounds and the constant left after parity reduction. |
| `SIGNOFF-AUTOMATION-EXPANSION.4k` | `SIGNOFF-AUTOMATION-EXPANSION.4k — handle wide arithmetic wrap` | Preserves unsigned interval soundness at the 128-bit boundary. |
| `SIGNOFF-AUTOMATION-EXPANSION.4j` | `SIGNOFF-AUTOMATION-EXPANSION.4j — the census now runs its whole plan and reads 0 warnings over the 402 runs that finish` | First half at `9216cd1f`, which stated the correction. |
| `SIGNOFF-AUTOMATION-EXPANSION.4e` | `SIGNOFF-AUTOMATION-EXPANSION.4e — the fix reaches its module now, and 56a9d035's census claim was false` | Corrects `.4d`; `56a9d035`'s message cannot be changed. |
| `SIGNOFF-AUTOMATION-EXPANSION.4d` | `SIGNOFF-AUTOMATION-EXPANSION.4d — prove the shift Yosys proves, and move no default output doing it` | A generator proof fix. |
| `SIGNOFF-AUTOMATION-EXPANSION.4b` | `SIGNOFF-AUTOMATION-EXPANSION.4b — one exact Yosys sentence is exempt, and its sibling is a generator defect` | Ships the census. |
| `SIGNOFF-AUTOMATION-EXPANSION.4c` | `SIGNOFF-AUTOMATION-EXPANSION.4c — the defect was fixed the day it was found, and the row said so` | Supersedes `.4c`/`.4c1`; corrections appended, landed fields not rewritten. **No `src/` change.** |
| `SIGNOFF-AUTOMATION-EXPANSION.4c` | `SIGNOFF-AUTOMATION-EXPANSION.4c — F6 gets a row, and a zero that discriminates nothing` | Registers F6 sixteen days after it was recorded blocked on a retired governance ceiling. Measured, not fixed. |
| `SIGNOFF-AUTOMATION-EXPANSION.1` | `SIGNOFF-AUTOMATION-EXPANSION.1 — design/decision leaf + decision 0006` | Decision `0006`; first increment = richer knob-sweep coverage; `.2` added; frontier → `.2`. |
| `SIGNOFF-AUTOMATION-EXPANSION.2a` | `SIGNOFF-AUTOMATION-EXPANSION.2a — first signoff knob-sweep batch design` | `.2` split into `.2a`+`.2b`; four unswept knobs + four `saw_*` facts + dedicated `--signoff-knob-sweep-gate` fixed; frontier → `.2b`. |
| `SIGNOFF-AUTOMATION-EXPANSION.2b` | `SIGNOFF-AUTOMATION-EXPANSION.2b — first signoff knob-sweep batch impl` | New metric + `ScenarioSet::SignoffKnobSweep` + `--signoff-knob-sweep-gate` + 4 `saw_*` facts; banked clean (`r1`); `.2` container done. |

## Changelog

- `2026-12-06` (`.4g`): Split the residual constant-gate census from the cleanup limits and repair decisions.
- `2026-12-06` (`.4f`): Extended the cleanup bound to XOR and proved the two folds observed in the comparison corpus.
- `2026-12-06` (`.4k`): Fixed wide addition and multiplication bounds before continuing the XOR review.
- `2026-11-06` (`.4j`): **Closed.** The corrected census reads 402 of 440 runs finished, 0 warnings, 0 classes. `.4b`'s ruling survives.
- `2026-11-06` (`.4j`): **The census's `with-abc` half never ran.** Found by reading a leftover temp directory. `.4b`, `.4d` and `.4e` are corrected additively, and the re-measurement is in flight.
- `2026-11-06` (`.4e`–`.4i`): **`.4d`'s census claim corrected: it read 2 lines, not 0.** `.4e` owns the repair, registered after its code was written, which is stated in the leaf. `.4f`, `.4g`, `.4h` and `.4i` give owners to things that sat in prose or came out of the review.
- `2026-06-15`: Created task tree (Lane 3), opened `proposed`, via
  `CAPABILITY-LANE-OWNERSHIP.1`.
- `2026-06-15`: `.1` done — promoted `proposed`→`active` (Lane 2 closed);
  recorded decision `0006` (first increment = richer adversarial knob-sweep
  coverage: promote unswept knobs into explicit matrix axes + coverage facts,
  closing ROADMAP gap 3's hidden bias; new-tool-column and non-DUT-acceptance
  paths preserved as future leaves). Split the tree: added `.2` (implement the
  first knob-sweep batch). No source change; frontier advanced to `.2`.
- `2026-06-15`: `.2` split into `.2a` (design, docs-only) + `.2b` (impl) per
  the `.3a`/`.3b` precedent. `.2a` done — fixed the four genuinely-unswept
  knobs, one focused scenario each, the four `saw_*` facts + their proving
  metric (incl. the new `num_operator_gates_with_duplicate_operands` metric and
  the memory-vs-fsm mutual-exclusivity gotcha), and the dedicated
  `--signoff-knob-sweep-gate`; design recorded in `DEVELOPMENT_NOTES.md`. No
  source change; frontier advanced to `.2b`.
- `2026-06-15`: `.2b` done — implemented the `.2a` design (new metric in
  `src/metrics.rs`; `ScenarioSet::SignoffKnobSweep` + `--signoff-knob-sweep-gate`
  + 4 focus configs + 4 `saw_*` facts + early-return gap arm + 5 proofs in
  `src/bin/tool_matrix.rs`). Banked downstream-clean at
  `anvil-signoff-knob-sweep-r1` (12 scenarios, 48 modules, 4 facts true,
  `coverage_gaps = []`, 48/0 Verilator + both Yosys). DUT byte-identical
  (snapshots 6/6). `.2` container done. The tree stays `active` with
  higher-ceiling future leaves preserved (decision `0006`); per the lane order
  the next lane is `IDENTITY-DEEPENING`.
- `2026-08-15`: `.4` registered — **the acceptance harness panics instead of reporting.** Measured at
  [`CAPABILITY-BREADTH-EXPANSION.5c`](CAPABILITY-BREADTH-EXPANSION.md) over a 960-artifact campaign, and
  proven by an A/B on one seed: `anvil --seed 47 --count 1` exits **1** with a named
  `DesignValidateError`, while `anvil hunt` on the **same seed** exits **101** with a panic at
  `src/emit/sv.rs:857` — because `downstream::generate_dut_artifact` emits with no `validate_design` call
  while the emitter asserts exactly that precondition. The crash is on the path `anvil hunt`,
  `tool_matrix` and the MCP `validate` tool all take, so a generator defect reads as a dead profile rather
  than as a finding. Registered here with `.3` because both are defects in the **acceptance surface** this
  tree's Goal names, not in the generator. It also carries **F8b**: `first_tool_warning` matches any Yosys
  line starting with `Warning:`, so `candiate for shiftadd optimization` — an optimization *hint* — was
  reported as an acceptance divergence, 1 of the campaign's 3 findings.
- `2026-08-15`: `.4` **split into `.4a` (done) and `.4b`**, because the two defects arrived from one
  campaign but live in different functions and only one has an answer. **`.4a` — the harness no longer
  panics.** `generate_dut_artifact` now validates and returns `Result`, and — the half that actually
  mattered — `hunt::run` records a generator defect as a per-seed finding
  (`detection: generator_invalid_artifact`) and **continues**, because a `Result` that still aborted the
  sweep is no better for a campaign than a crash. The classification is **typed**
  (`InvalidGeneratedArtifact` + downcast), never a message match, so a full disk stays fatal while a
  generator defect stays data. **Proven on the real defect** by using `PHASE-4-HIERARCHY.4`'s now-fixed
  bug as a deliberate carrier: with that guard removed, `anvil hunt` on the same seed goes from **exit
  101 with a panic** to **exit 0 with one finding** naming the unbound port. **Honest limit**: no config
  produces an invalid artifact any more, so a permanent regression test would need a live defect kept
  alive — the lib test pins the contract and the carrier experiment is recorded and re-runnable.
- `2026-08-15`: `.3` **done — the `--diff-sim` column no longer manufactures findings.**
  `normalize_trace` kept only all-hex lines, so a 4-state simulator's `xx` sample was
  **dropped** while the 2-state simulator's `00` for the same sample was **kept**, and the
  survivors were compared **positionally** — producing both a length and a content mismatch
  out of nothing on any DUT that reads uninitialized state, i.e. **every inferrable memory**.
  **The semantics were decided, not patched**: an unknown token is *unconstrained* and
  matches anything, because `verilator --binary` is 2-state and cannot represent `x` —
  treating it as a mismatch would have made every memory DUT a permanent finding. **Both
  halves were needed**: keeping the lines without moving to a position-preserving,
  token-wise comparison would only have converted a length mismatch into a content one.
  **The masking is reported** (`masked_tokens` / `compared_tokens`), because agreement with
  most tokens masked is agreement about very little. Four lib tests, the first carrying the
  exact `.5a` trace pair; two of them fail when the x/z arm is deleted. The originally
  flagged artifact (`motif-max` seed 1) now returns **0 findings**, which is
  `CAPABILITY-BREADTH-EXPANSION.5c`'s stated unblock condition for pass B. `.4` — the panic
  on the unvalidated path and `first_tool_warning`'s over-breadth — stays open.
- `2026-08-14`: `.3` registered — **the `--diff-sim` acceptance column manufactures a
  `cross_sim_mismatch` on any DUT that reads uninitialized state.** `normalize_trace` keeps
  only all-hex lines, so a 4-state simulator's `xx` is dropped while a 2-state simulator's
  `00` is kept, and the survivors are compared positionally. Detected as a real
  `anvil hunt --diff-sim` finding and reproduced by hand at
  [`CAPABILITY-BREADTH-EXPANSION.5a`](CAPABILITY-BREADTH-EXPANSION.md), where the two
  simulators turn out to **agree on every written location**.
  **Homed here rather than in `DIFFERENTIAL-SIMULATION`, and the reason is a lane match, not
  a vacancy.** That tree built the harness and closed `2026-05-24`; this tree's own Goal
  names *"additional simulator/frontend acceptance columns … extending the Verilator /
  Yosys / Icarus / `--diff-sim` surface"*, and its Non-Goals bind *"counterexamples are
  retained with exact seed + effective knobs"* — a counterexample that is an artifact of the
  filter is a defect in exactly that clause. **The alternative was measured and rejected**:
  reopening `DIFFERENTIAL-SIMULATION` costs a new row in `docs/TASK_TREE.md`, which sits at
  **20,248 B against a 20,480 B inclusive ceiling `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.17`
  forbids raising** — one such row fits in the whole repository right now, and `.5b` spent it
  on `PHASE-5B-AGGREGATES`, where no live lane covers the subject at all.
  Frontier moves from *none* to `.3`. **This leaf blocks `CAPABILITY-BREADTH-EXPANSION.5c`'s
  pass B**, which is why it is ordered first.
