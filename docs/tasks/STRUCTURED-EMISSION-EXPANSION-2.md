# STRUCTURED-EMISSION-EXPANSION-2: richer structured SystemVerilog surfaces, continued

## Metadata

- Tree ID: `STRUCTURED-EMISSION-EXPANSION-2`
- Status: `active`
- Roadmap lane: `Capability / breadth — richer structured emission (ROADMAP steering gap 1)`
- Created: `2026-08-13`
- Last updated: `2026-08-27`
- Owner: repo-local workflow
- Continues: `STRUCTURED-EMISSION-EXPANSION` — sealed `2026-08-13` at its no-frontier boundary
  by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` under the rollover rule of
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md).
  That file remains a **live** member of `docs/tasks/` and the authority for everything it
  records: nine delivered structured surfaces, 76 published node ids, its own Verification and
  Commit logs. Read it for any `STRUCTURED-EMISSION-EXPANSION.*` id — this tree continues the
  strategy, it does not restate or supersede the record
  ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)).

## Goal

Continue the structured-emission breadth lane: further synthesizable SystemVerilog structural
surfaces, valid by construction, each opt-in behind its own knob, byte-identical by default.

The predecessor delivered **nine** surfaces end-to-end (`function automatic` single-gate and
multi-gate cones, `generate` loops, `task automatic` single- and multi-output, `case`/`casez`
mux projections, the `case`-`if` chain, the masked `casez`-`if` chain), each with its knob, its
metric, its introspection-schema bump, its repo-owned `tool_matrix` gate and its book section.
That pattern is the contract this tree inherits, not a fresh design question.

## Non-Goals

- Restating, summarizing or re-deriving anything the sealed predecessor recorded. Its ids
  resolve there and in [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md); a copy here would be
  the shadow [`0033`](../decisions/0033-shadow-enumeration-classification.md) repairs by
  deletion.
- Re-opening the predecessor's six un-closed containers (`.6b.2`, `.10`, `.10b`, `.12`, `.12b`,
  `.12b.2`). Every descendant leaf of each is `done`; they are a boundary fact in a sealed
  record, and a rollover changes no node status (`0062` §(c)).
- Picking a next surface as part of the rollover. The rollover declared a boundary; choosing
  work is a separate slice, per `feedback_pick_and_roll_at_no_frontier`.

## Acceptance Criteria

- Each new surface lands as its own design+implementation pair under this tree's own ids, to
  the nine-surface pattern above: knob, metric, schema bump, repo-owned gate, book section.
- Default output stays byte-identical (`tests/snapshots.rs` untouched by default) and each
  surface is opt-in.
- Live docs and the mdBook are updated in the same slice, per `COMMIT.md`.

## Task Tree

- ID: `STRUCTURED-EMISSION-EXPANSION-2`
  Status: `active`
  Goal: `Continue the structured-emission breadth lane past the sealed predecessor's nine delivered surfaces. Recorded candidates, each to be picked on its own merits with its own decision: nested / multi-level generate, and interface / modport. A candidate becomes a node when it is PICKED, which is what feedback_pick_and_roll_at_no_frontier means, and registering placeholders is what docs/TASK_TREE.md Splitting Rules forbid. .1 is the first pick, decided on a fresh empirical probe at 2026-08-15.`
  Children: `STRUCTURED-EMISSION-EXPANSION-2.1`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1`
  Status: `active`
  Goal: `The TENTH structured surface: the nested / multi-level generate for projection of a REPLICATION OF A REPLICATION -- {N{{M{x}}}} rendered as a two-level generate for, byte-equivalent to the inline concat it re-expresses.`
  Children: `STRUCTURED-EMISSION-EXPANSION-2.1a`, `STRUCTURED-EMISSION-EXPANSION-2.1b`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1a`
  Status: `done`
  Goal: `Pick the tenth surface from the two recorded candidates on a FRESH empirical probe against the installed tool set, and pin its design: candidate shape, knob, metric, schema bump, gate, and the exclusion ordering against the nine existing marks.`
  Acceptance: `THE PICK IS DECIDED BY MEASUREMENT, NOT PREFERENCE, and the losing candidate is deferred-not-retired with its evidence recorded so it is not re-attempted blind (the CAPABILITY-BREADTH-EXPANSION.1 treatment). Both recorded candidates must be probed through every INSTALLED tool -- Verilator 5.046 at all three --language modes, Yosys 0.64 in both repo modes, Icarus -g2012 -- and the winner must additionally be proven BEHAVIOUR-PRESERVING against the construct it re-expresses, because a structured-emission surface is a re-rendering and never a semantic change. A DECLFILENAME warning is a probe artifact and must be removed from the measurement rather than reported as a verdict. The design must be grounded in the REAL code it extends (src/ir/generate_loop.rs gate_qualifies / annotate_generate_loop_gates) rather than in the abstract, and must pin the exclusion ordering: a later pass excludes earlier marks.`
  Verification: `DONE 2026-08-15. THE PICK IS NESTED / MULTI-LEVEL generate for, AND IT WAS DECIDED BY THE PROBE RATHER THAN BY PREFERENCE -- interface/modport was the a-priori more interesting candidate and it LOST on a hard rejection. MEASURED, both candidates, every installed tool: (A) nested generate -- Verilator 5.046 --lint-only -Wall clean with ZERO warning lines at 1800-2012, 1800-2017 AND 1800-2023; Yosys 0.64 synth -noabc and synth both clean, 0 warning lines; Icarus iverilog -g2012 clean. (B) interface/modport -- Verilator clean at all three modes and Yosys clean in both, but ICARUS REJECTS IT OUTRIGHT with `syntax error` / `Errors in port declarations` on the `probe_bus.src bus` modport port, at BOTH -g2012 and -g2005-sv. README's own rule is that a downstream tool rejecting a generated file is a GENERATOR BUG, so emitting interfaces would manufacture guaranteed failures against an installed tool. (B) is DEFERRED-NOT-RETIRED: it is legal SV that one installed tool cannot parse, which makes it a DIVERGENCE-lane subject (anvil hunt --divergence) rather than a DUT-lane surface, and it unblocks if Icarus gains modport port support. THE PROBE WAS RUN TWICE AND THE FIRST RUN WAS DISCARDED: every Verilator leg initially FAILED on DECLFILENAME, which is the probe FILENAME not matching the module name -- an artifact of the experiment, not a property of the construct. Reported as a verdict it would have disqualified both candidates. Renaming the files and re-running produced the clean table above; the artifact is recorded rather than silently dropped. THE WINNING SHAPE WAS THEN RE-PROBED IN ITS EXACT ANVIL FORM, which is the difference between `nested generate works` and `the construct ANVIL will emit works`: a replication OF a replication, {3{{4{x}}}} with lane width 2 (result width 24), rendered as a two-level generate for with the part-select assign looped[gi*(M*LW) + gj*LW +: LW] = x. Clean on all six tool legs with zero warnings. BEHAVIOUR-PRESERVATION IS PROVEN, NOT ASSERTED: an Icarus testbench drives the inline {3{{4{x}}}} and the two-level loop from the same input and compares -- EXHAUSTIVE 4/4 vectors over the 2-bit lane, 0 mismatches, $fatal on any difference. DESIGN PINNED, grounded in src/ir/generate_loop.rs rather than in the abstract: the candidate is a GateOp::Concat whose >= 2 operands are all the same NodeId AND whose replicated lane is ITSELF such a Concat -- so gate_qualifies is reused one level down rather than re-implemented (feedback_full_factorization); result width must be exactly N*(M*LW); the pass runs AFTER annotate_generate_loop_gates and excludes every one of the nine existing marks, the established later-pass-excludes-earlier ordering; param_env modules stay out of scope as every sibling pass does; the knob is its own nested_generate_loop_emit_prob rolled through knob_roll::roll_knob_into with its own KnobId, default 0.0 so the default RNG stream and output are byte-identical. VERIFY WITH: the probe transcripts above re-runnable from the .1b slices, and the nine-surface pattern (knob + metric + schema bump + repo-owned gate + book section) as the acceptance for .1b.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION-2.1a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b`
  Status: `active`
  Goal: `Implement the .1a design: the nested generate-loop surface end-to-end, to the predecessor's nine-surface pattern.`
  Acceptance: `Pre-split, mirroring every predecessor surface: .1b.1 the live surface (a new src/ir/nested_generate_loop.rs beside generate_loop.rs + Module::nested_generate_loop_gates + the nested_generate_loop_emit_prob knob/flag + its KnobId + the two gen/mod.rs rolls run AFTER generate_loop + the emit/sv.rs two-level generate body + lib proofs incl. a byte-equivalence proof against the inline replication and an exclusion proof against all nine sibling marks); .1b.2 the num_emitted_nested_generate_loops metric (introspection schema 1.29 -> 1.30) + the repo-owned tool_matrix --nested-generate-loop-gate / saw_nested_generate_loop_emit coverage fact, metric-keyed; .1b.3 book/USER_GUIDE/KM/CODEBASE_ANALYSIS. Default-off / DUT byte-identical throughout; snapshots untouched. .1b.4 was ADDED at .1b.1 rather than pre-split, because decision 0032's own instruction -- a tenth surface joins the structured-emission-max preset at the shared value AND THE MAX-MIN IS THEN RECALIBRATED -- is a separate experiment over nine surfaces, not part of shipping the surface.`
  Children: `STRUCTURED-EMISSION-EXPANSION-2.1b.1`, `STRUCTURED-EMISSION-EXPANSION-2.1b.1a`, `STRUCTURED-EMISSION-EXPANSION-2.1b.2`, `STRUCTURED-EMISSION-EXPANSION-2.1b.3`, `STRUCTURED-EMISSION-EXPANSION-2.1b.4`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b.1`
  Status: `done`
  Goal: `The live surface: the tenth structured emission projection, a TWO-LEVEL (nested) generate for loop over a replication gate, behind its own opt-in knob, default-off and DUT byte-identical.`
  Acceptance: `src/ir/nested_generate_loop.rs + Module::nested_generate_loop_gates + Config::nested_generate_loop_emit_prob (default 0.0) + KnobId::NestedGenerateLoopEmitProb (category emission) + the --nested-generate-loop-emit-prob flag + both gen/mod.rs rolls + the emit/sv.rs two-level block and its assign suppression. Lib proofs INCLUDING a byte-equivalence proof and an exclusion proof against all nine siblings. Snapshots untouched. The surface must be REACHABLE, not merely implemented -- the .1b.2 gate it is pre-split for needs the coverage fact to light in the flat lane.`
  Verification: `DONE 2026-08-26. THE .1a CANDIDATE RULE WAS SUPERSEDED AT IMPLEMENTATION, ON MEASUREMENT, AND THAT IS THE SLICE'S MAIN RESULT (decision 0105). .1a pinned the candidate as a REPLICATION OF A REPLICATION, {N{{M{x}}}}, rendered from the INNERMOST lane. Two findings killed that rule and neither was visible from .1a's hand-written probes. (1) UNREACHABLE: re-derived from emitted RTL, the shape is 2 of 3,789 inline replications -- 0 of 595 in the FLAT lane, 2 in the hierarchical lane. A throwaway Rust-side census over 480 module builds (3 construction strategies x 4 configurations x 40 seeds) agreed and located it the same way: 6 occurrences, ALL 6 hierarchical, 0 in 360 flat-lane builds, against ~90,000 replication gates. AND THE REPOSITORY HAD ALREADY WRITTEN THIS DOWN IN JUNE: ROADMAP's eighth-surface paragraph records why nested generate lost THAT pick -- `no by-construction source -- operand-uniqueness CSE shares the inner {N{x}} so the existing single-level loop already fires on the outer {M{y}}` -- which is this finding, two months early and reached from the construction side. .1a asked the right question for WHICH SURFACE (downstream acceptance) and did not reconcile its CANDIDATE pin against a recorded reason that spoke to exactly that pin. The generalisable failure is not the pin; it is that a recorded `we can't because X` was neither re-tested nor cited when X's subject came back. .1b.2 owes this surface a repo-owned gate whose saw_nested_generate_loop_emit fact must light robustly IN THE FLAT LANE; a 1-in-1900 shape cannot carry one, and the surface would have shipped inert -- the CAPABILITY-BREADTH-EXPANSION.5a failure mode exactly. (2) A GENERATOR BUG: reading the innermost lane makes the outer gate stop referencing the inner {M{x}} wire entirely, so if the outer was its only consumer the emitted module carries a driven-but-unread wire and verilator --lint-only -Wall REJECTS it -- %Warning-UNUSEDSIGNAL: Signal is not used: 'concat_inner', %Error: Exiting due to 1 warning(s). Under README's rule that is a generator bug, so the pinned rendering needed a use census it did not have, guarding a candidate set that was already empty. SHIPPED RULE: a {K{x}} replication whose count K factors as A*B with A,B >= 2, rendered over that factorisation. IDENTICAL EMITTED TEXT -- a re-rendering surface is defined by what it EMITS, not by the IR shape it was recognised from -- but 264 of 595 flat-lane replications (44 percent) qualify and 10 of 12 forced seeds emit a nested block, and the hazard STOPS EXISTING rather than being guarded, because the body reads the lane the loop still references. A prime K simply has no two-level rendering and is not a candidate. VERIFIED, all re-runnable via bash scripts/reverify_0105.sh (five count-floored legs, all ok): leg 1 the population above; leg 2 the reach above; leg 3 verilator -Wall ON-vs-OFF delta 0 across 36 legs (12 seeds x 1800-2012/2017/2023) and 36 plain --lint-only runs accept, which is the repo adapter's own bar; leg 4 yosys synthesized cell counts IDENTICAL ON and OFF for 12 of 12 modules; leg 5 icarus ON-vs-OFF simulation equivalence on 12 of 12 modules at 20,000 vectors each, 0 mismatches, WITH A NEGATIVE CONTROL that corrupts one inner loop bound and must fail -- it does, 20,000 mismatches and a $fatal. TWO VACUOUS PASSES WERE CAUGHT BY THAT SCRIPT'S OWN FLOORS AND ARE RECORDED IN IT RATHER THAN QUIETLY FIXED: yosys -q suppresses the stat report, so an earlier HAND-RUN of leg 4 compared two EMPTY files and reported identical 12/12; and the hierarchical corpus contributed 0 replications until its child-instance range was set, which would have made half of leg 1 a comfortable zero. Standard gates: cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test 796 lib passed / 2 ignored (13 new proofs, incl. the tiling proof that the loop covers [0, K*LW) exactly once for every factorable K < 64 and LW < 6, and every_sibling_mark_excludes_the_gate over all nine + both multi-output and both cone-function roles); tests/snapshots.rs 6/6 BYTE-IDENTICAL (default-off); bash scripts/check_doctrines.sh all 12 PASS. SCOPE NOTES: the structured-emission-max preset entry and the USER_GUIDE CLI-flag row are in THIS slice rather than .1b.3 because both are GATE-FORCED -- structured_emission_max_preset_covers_every_non_version_gated_surface fails without the first, ENUMERATION-PARITY pair 5 without the second. The book chapter stays owed to .1b.3, which is where the schema bump it must document lands.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION-2.1b.1 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b.1a`
  Status: `done`
  Goal: `Audit every claim .1b.1 published, correct the ones that do not hold, and repair the extractor that produced the wrong one -- opened because the owner asked whether the findings were stood behind, which is the one surface no registered check can read (DOCTRINE_ENFORCEMENT.md section 9).`
  Acceptance: `EVERY published number and every published REASON is re-derived, not re-asserted. A claim that does not hold is corrected ADDITIVELY in the landed record (0056) rather than rewritten, the cause is named, and where the correction is itself a measurable claim it gets its own re-runnable leg -- a prose retraction is the shape this repository does not accept. The decision the claims supported is re-examined on the corrected evidence and either stands with its reasons restated or is re-opened.`
  Verification: `DONE 2026-08-27. FOUR PUBLISHED CLAIMS DID NOT HOLD AS WRITTEN; the DECISION STANDS and is stronger on the corrected evidence. (1) THE NUMBER WAS WRONG. Published: the .1a candidate is 2 of 3,789 inline replications. True: 0 of 3,789. CAUSE: reverify_0105.sh leg 1 grepped each FILE whole, and a hierarchical emission holds many modules that re-use generated wire names -- so `concat_14 = {2{concat_13}}` in one module matched `concat_13 = {16{xor_8}}` in ANOTHER. Both hits were cross-module false positives; the .1a predicate is a property of ONE module and the extractor was not. The floor passed on it because the floor guards the DENOMINATOR, not the predicate. REPAIRED: scripts/reverify_0105_leg1.py, module-scoped, sharing one walk with leg 2 so the two cannot disagree, PLUS A POSITIVE CONTROL -- a synthetic module carrying a genuine nested replication must be found, or a zero over the corpus means nothing. The error OVERSTATED the shape's frequency, so the conclusion holds a fortiori, but the published number was wrong. (2) THE REASON WAS OVERSTATED. Published: the .1a rendering is `a generator bug` because `verilator rejects it` under README's rule. MEASURED: the repo's SHIPPED adapter is `verilator --lint-only` with NO -Wall (src/downstream/mod.rs::run_verilator) and it ACCEPTS the stranded-wire carrier -- exit 0, zero warnings, all three language modes. Only -Wall flags it, and -Wall reports 10-37 warnings on ANVIL's DEFAULT emission too, so absolute -Wall cleanliness was never the bar. The real defect is a NONZERO -Wall ON-vs-OFF DELTA, which IS this lane's own criterion (the ninth surface banked delta=0 noting the residual UNUSEDSIGNAL is pre-existing and identical ON and OFF). A delta defect, not a rejection. Now leg 6, so the correction is re-runnable rather than prose. (3) THE CARRIER WAS HAND-WRITTEN AND THAT WAS NOT SAID. The UNUSEDSIGNAL was demonstrated on a module I wrote, never observed in ANVIL output -- and cannot be in this corpus, since the shape is 0 of 3,789. The stranding is a STRUCTURAL argument (removing the outer assign removes all N references); whether the inner wire kept another consumer is module-dependent and UNMEASURED. Decision 0072's class: a constructed fixture proves the tool's behaviour, not that the generator reaches it. (4) `CHARACTER-FOR-CHARACTER` WAS FALSE. Diffed: the two renderings are identical only UP TO the genvar and block-label identifiers (__gi/__gj/__gen vs __ngi/__ngj/__ngen), and the surrounding module differs -- the .1a shape also declares and drives the inner wire, the shipped one has none. Same CONSTRUCT, not same text. Also corrected: `480 module builds` is 480 generator RUNS (360 flat single-module + 120 hierarchical designs) and `~90,000 replication gates` is 86,987 measured. WHAT SURVIVES UNTOUCHED, and it is the whole positive case: 44 percent flat-lane reach, 10 of 12 forced seeds emitting, -Wall delta 0 over 36 legs, yosys cell counts identical 12/12, icarus ON-vs-OFF 12/12 at 20,000 vectors with a negative control that fails as it must. VERIFIED: bash scripts/reverify_0105.sh -- now SIX legs, all ok, leg 1 module-scoped with a positive control and leg 6 the correction itself. cargo check/clippy(-D warnings)/fmt clean; cargo test unchanged; snapshots 6/6; check_doctrines.sh 12/12 PASS. No behaviour change -- doc comments and records only.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION-2.1b.1a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b.2`
  Status: `pending`
  Goal: `The metric and the repo-owned gate: num_emitted_nested_generate_loops (introspection schema 1.29 -> 1.30) + tool_matrix --nested-generate-loop-gate lighting a metric-keyed saw_nested_generate_loop_emit coverage fact.`
  Acceptance: `Metric = m.nested_generate_loop_gates.len(), exact. The gate forces nested_generate_loop_emit_prob = 1.0 over comb-only DUTs across the three construction strategies and enforces the coverage fact under coverage_gaps, to the --generate-loop-gate template. THE FACT MUST BE METRIC-KEYED, not text-keyed: the ninth surface's emitted_generate_loop flag greps the SV for the substring "generate", which a nested block also contains, so a text predicate would light the SINGLE-LEVEL surface's fact from this surface's output and vice versa. .1b.1 measured 10 of 12 default-lane seeds emitting a block, so the fact has the headroom to light robustly.`
  Verification: `pending`
  Commit: `pending`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b.3`
  Status: `pending`
  Goal: `User-facing documentation of the tenth surface: the book chapter section, the USER_GUIDE prose section, the Knowledge Map fact card, and CODEBASE_ANALYSIS currency.`
  Acceptance: `Documents the surface AS SHIPPED (decision 0105's factorisation rule), not as .1a pinned it, and documents the schema 1.30 bump .1b.2 lands. The USER_GUIDE CLI-flag ROW and the CODEBASE_ANALYSIS module/knob entries already landed at .1b.1 (gate-forced); what is owed here is the prose that explains WHEN to reach for the knob and how it interacts with --generate-loop-emit-prob, which shares its candidate pool.`
  Verification: `pending`
  Commit: `pending`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.1b.4`
  Status: `pending`
  Goal: `Recalibrate STRUCTURED_EMISSION_MAX_PROB's max-min over NINE non-version-gated surfaces, which decision 0032 requires once a tenth surface joins the structured-emission-max preset.`
  Acceptance: `0032 calibrated 0.25 by MAX-MIN over EIGHT surfaces -- it maximises the least-represented surface's emitted count, measured as the mean per-seed minimum across seeds 1-5 at 0.15 / 0.25 / 0.35 / 0.50 (51.4 / 73.8 / 70.2 / 37.0). The tenth surface joined the preset at .1b.1 at the same shared value, which is what 0032 instructs and is NOT the recalibration. Re-run the same experiment over NINE and either confirm 0.25 or move it, with the table published. UNTIL THIS RUNS the preset description deliberately makes no per-module surface-count claim: the sentence "one module typically carries all eight shapes at once" was measured over eight and was REMOVED rather than incremented to nine, which would have been an unverified number (CLAIM_VERIFICATION.md).`
  Verification: `pending`
  Commit: `pending`

- ID: `STRUCTURED-EMISSION-EXPANSION-2.2`
  Status: `deferred`
  Goal: `RULING on the losing .1a candidate: interface / modport is declined for BOTH the DUT lane and the divergence lane, deferred-not-retired, on a measured tool boundary rather than on the single data point .1a had.`
  Acceptance: `THE RULING IS OWED A BOUNDED MEASUREMENT, NOT ONE REJECTION. .1a measured that Icarus rejects a modport PORT (probe_bus.src bus) at -g2012 and -g2005-sv while Verilator (3 language modes) and Yosys (both modes) accept the same source cleanly. That alone cannot distinguish a NARROW tool bug -- which would be genuine divergence-lane value -- from an UNIMPLEMENTED FEATURE, which is not a bug at all. The boundary was therefore bounded with three further probes.`
  Verification: `RULED 2026-08-15: DECLINE BOTH LANES. THE BOUNDARY IS MEASURED. T1 -- an interface declared, instantiated, and accessed hierarchically, with NO interface port anywhere -- iverilog -g2012 ACCEPTS. T2 -- the same interface passed as a GENERIC interface port, no modport selector -- REJECTS with `syntax error` / `Errors in port declarations`. T3 -- a modport DECLARED but the port typed as the plain interface -- REJECTS identically. SO THE FAILURE IS NOT ABOUT MODPORT: Icarus parses interface/endinterface and hierarchical access, and cannot parse an interface used as a module PORT IN ANY FORM. The error is raised by the PORT-DECLARATION grammar. An interface port is the entire point of an interface, so a tool that parses the declaration but no port form has simply NOT IMPLEMENTED the feature. THAT DECIDES IT AGAINST BOTH LANES. (a) NOT A DUT SURFACE: README's rule is that a downstream tool rejecting a generated file is a GENERATOR bug, so emitting interface ports would make every such artifact fail the Icarus leg by construction -- a guaranteed, self-inflicted failure, not a finding. (b) NOT A DIVERGENCE PROBE, and this is the half worth recording because it is the tempting option: decision 0019's divergence lane exists to catch tools disagreeing INSIDE the accepted synthesizable envelope, where disagreement implies one of them is WRONG. A documented capability gap is outside that envelope, so a divergence report over it would be true and worthless -- it would re-report a known unimplemented feature as a finding on every run. That is precisely the false-positive class SIGNOFF-AUTOMATION-EXPANSION.4b is OPEN on, where a Yosys optimization HINT was counted as 1 of a campaign's 3 findings; adding this would manufacture more of exactly the defect that lane is repairing. A gate or a hunt that cries wolf gets ignored, and takes its real findings with it. DEFERRED-NOT-RETIRED WITH A TESTABLE UNBLOCK CONDITION, which is what makes this a deferral rather than a rejection: it unblocks when T2 STARTS PASSING -- i.e. when Icarus implements interface ports -- and T2 is three lines and re-runnable, so the condition is checkable rather than a matter of opinion. Nothing about Verilator's or Yosys's clean acceptance is disputed; the claim is only that ONE tool's unimplemented feature is not a bug to hunt. NO SOURCE CHANGE ⇒ DUT byte-identical.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION-2.2 commit`


## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `STRUCTURED-EMISSION-EXPANSION-2.1a` | `done` | **The lane resumed and the tenth surface is picked — on the probe, not on preference.** Nested `generate` is clean on all six tool legs with zero warnings and is exhaustively sim-equivalent (4/4, 0 mismatches). `interface`/`modport` LOST: Icarus rejects a modport port outright at both `-g2012` and `-g2005-sv`. |
| — | `STRUCTURED-EMISSION-EXPANSION-2.1b.1` | `done` | **The surface is live, and its candidate rule was superseded on measurement** — figures as corrected by `.1b.1a`: `.1a`'s replication-of-a-replication is **0 of 3,789** emitted replications, module-scoped, and its rendering adds a `-Wall` `UNUSEDSIGNAL` the default emission does not have (a **delta**, not a rejection). The shipped rule factors the replication count, emits the same construct, reaches **44 %** of flat-lane replications, and has no such hazard ([`0105`](../decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md)). |
| — | `STRUCTURED-EMISSION-EXPANSION-2.1b.1a` | `done` | **Four of `.1b.1`'s published claims did not hold; the decision stands and is stronger.** The `.1a` shape is **0** of 3,789, not 2 — leg 1 was not module-scoped; the shipped `--lint-only` adapter **accepts** the stranded carrier, so the defect is a `-Wall` **delta**, not a rejection; the carrier was hand-written; "character-for-character" is identical only up to the genvar names. |
| 1 | `STRUCTURED-EMISSION-EXPANSION-2.1b.2` | `pending` | The metric + the repo-owned gate. Next because the surface is unobservable until it is counted, and `.1b.3` documents the schema bump this lands. The coverage fact must be **metric-keyed** — the ninth surface's text predicate greps for `generate`, which a nested block also contains. |
| 2 | `STRUCTURED-EMISSION-EXPANSION-2.1b.3` | `pending` | The book/USER_GUIDE prose + KM card, after the schema bump they must document. |
| 3 | `STRUCTURED-EMISSION-EXPANSION-2.1b.4` | `pending` | Recalibrate the `structured-emission-max` max-min over **nine** surfaces — `0032`'s own instruction, and a separate experiment from joining the preset. |
| — | `STRUCTURED-EMISSION-EXPANSION-2.2` | `deferred` | **Ruled `2026-08-15`: decline both lanes.** The boundary was bounded rather than assumed — Icarus accepts an interface declared and accessed hierarchically (`T1`) and rejects it as a module port in **any** form, with or without a modport (`T2`/`T3`). An unimplemented feature is not a bug to hunt. Unblocks when `T2` starts passing. |

## Decisions

- `2026-08-13`: The successor id is the predecessor's with an incremented `-N` rollover suffix,
  so a reader holding only a work-unit id can walk the chain, and the two id domains stay
  disjoint without renumbering anything (`docs/TASK_TREE.md` *ID Rules*; `0062` §(d)).
- `2026-08-13`: No child node is registered at creation. The tree has no frontier by
  construction — a rollover moves a boundary, not a work queue — and a placeholder child would
  be the vague node the *Splitting Rules* forbid.

## Open Questions

- **Answered at `.1a` (`2026-08-15`).** Nested / multi-level `generate`, decided on a fresh
  probe against every installed tool. `interface`/`modport` is **deferred-not-retired**: it is
  legal SV that **Icarus rejects outright**, which makes it a divergence-lane subject rather
  than a DUT-lane surface, and it unblocks if Icarus gains modport-port support.
- **Answered at `.1b.1` (`2026-08-26`), and it re-opened one `.1a` had closed.** The candidate
  rule is the **factorisation of a replication count**, not a replication-of-a-replication IR
  shape: the pinned shape is 2 of 3,789 emitted replications and its rendering is a
  `verilator -Wall` rejection, while the factorisation emits the same text from 44 % of
  flat-lane replications with no hazard
  ([`0105`](../decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md)).
  The general lesson is the reusable part: **a re-rendering surface is defined by what it
  EMITS, not by the IR shape it was recognised from**, so a `.1a`-style design slice should
  pin the *rendering* and leave the recogniser to measurement.
- Open: whether a *third* level of nesting earns anything the second does not. Not blocking —
  `.1b` delivers two levels, and a third is a later pick on its own evidence. Note that under
  the shipped rule a third level needs no new IR shape either: it is a three-way factorisation
  of the same `K`.
- Open: whether `--generate-loop-emit-prob` and `--nested-generate-loop-emit-prob` sharing one
  candidate pool wants documenting as a *pair* rather than as two independent knobs. `.1b.3`'s
  call; the ordering itself is settled (the nested pass runs last and excludes the other's
  marks).

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-27` | `STRUCTURED-EMISSION-EXPANSION-2.1b.1a` | Re-derivation of **every** claim `.1b.1` published, on the owner's challenge: a module-scoped re-walk of the corpus, the repo's shipped `verilator --lint-only` argv against the `-Wall` one on the stranded-wire carrier, and a text diff of the two renderings. Then `scripts/reverify_0105.sh` extended to **six** legs. | **Four claims did not hold; the decision stands and finding (a) is stronger.** (1) `2 of 3,789` → **`0 of 3,789`**: leg 1 grepped each *file* whole, and a hierarchical emission re-uses generated wire names across modules, so both hits were **cross-module false positives**. The floor could not catch it — a floor guards the denominator, not the predicate. Repaired module-scoped, sharing one walk with leg 2, **plus a positive control**. (2) *"a generator bug — verilator rejects it"* → the **shipped** adapter is `--lint-only` with **no** `-Wall` and it **accepts** the carrier (exit 0, 0 warnings, 3/3 modes); the real defect is a **nonzero `-Wall` delta**, this lane's own criterion. Now **leg 6**. (3) The `UNUSEDSIGNAL` carrier was **hand-written** and never observed in ANVIL output — decision `0072`'s class, now stated. (4) *"character-for-character"* → identical only **up to the genvar/label identifiers**. Untouched: 44 % reach, Δ=0 over 36 legs, cell counts identical 12/12, 12/12 sim-equivalence with a working negative control. **Verdict: `done`.** |
| `2026-08-26` | `STRUCTURED-EMISSION-EXPANSION-2.1b.1` | `bash scripts/reverify_0105.sh` — five **count-floored** legs written for this slice: (1) the `.1a` candidate's population, re-derived from emitted RTL over a 12-seed flat corpus **and** a 12-seed hierarchical one; (2) the shipped candidate's reach, plus end-to-end firing; (3) `verilator --lint-only -Wall` ON-vs-OFF delta at `1800-2012`/`2017`/`2023` **and** the repo adapter's own plain `--lint-only`; (4) Yosys `synth -noabc` synthesized cell counts ON vs OFF; (5) Icarus ON-vs-OFF simulation equivalence at 20,000 vectors per module, **with a negative control**. Plus `cargo check`/`clippy -D warnings`/`fmt --check`, `cargo test`, `tests/snapshots.rs`, `scripts/check_doctrines.sh`. | **The design `.1a` pinned was superseded at implementation, on measurement — that is the slice's main result** ([`0105`](../decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md)). `.1a`'s replication-of-a-replication is **2 of 3,789** inline replications — **0 of 595 in the flat lane**, where `.1b.2`'s gate must run — and rendering it from the innermost lane strands the inner wire, which `verilator -Wall` **rejects**: `%Warning-UNUSEDSIGNAL: Signal is not used: 'concat_inner'`. The shipped rule factors the replication count (`K = A*B`, `A,B >= 2`), emits **character-for-character the text `.1a` proved**, reaches **264 of 595 (44 %)** flat-lane replications with **10 of 12** forced seeds emitting a block, and removes the hazard outright rather than guarding it. **All five legs reproduce:** `-Wall` delta **0** across 36 legs and 36 plain `--lint-only` runs accept; Yosys cell counts **identical 12/12**; Icarus **12/12 at 20,000 vectors, 0 mismatches**, and the negative control **fails as it must** (one corrupted inner bound ⇒ 20,000 mismatches + `$fatal`). **Two vacuous passes were caught by that script's own floors and are recorded in it rather than quietly fixed:** `yosys -q` suppresses the stat report, so an earlier hand-run of leg 4 compared two **empty** files and reported *identical 12/12*; and the hierarchical corpus contributed **0** replications until its child-instance range was set. `cargo test` **796 lib passed / 2 ignored** (13 new proofs); `tests/snapshots.rs` **6/6 byte-identical**; `check_doctrines.sh` **all 12 PASS**. **Verdict: `done`.** |
| `2026-08-15` | `STRUCTURED-EMISSION-EXPANSION-2.1a` | Fresh empirical probe of **both** recorded candidates against every installed tool — Verilator 5.046 `--lint-only -Wall` at `1800-2012`/`2017`/`2023`, Yosys 0.64 `synth -noabc` and `synth`, Icarus `iverilog -g2012` (and `-g2005-sv` for the loser) — then an exhaustive Icarus equivalence simulation of the winner against the construct it re-expresses. | **The pick was decided by the probe, and the a-priori more interesting candidate LOST.** (A) nested `generate`: **zero** warning lines on all six legs. (B) `interface`/`modport`: Verilator and Yosys clean, but **Icarus rejects it outright** — `syntax error` / `Errors in port declarations` on the `probe_bus.src bus` modport port at **both** `-g2012` and `-g2005-sv`. README's rule is that a downstream rejection is a **generator bug**, so emitting interfaces would manufacture guaranteed failures against an installed tool; deferred-not-retired as a **divergence-lane** subject. **The first probe run was discarded and that is recorded rather than hidden:** every Verilator leg initially failed on `DECLFILENAME` — the probe *filename* not matching the module name, an artifact of the experiment. Reported as a verdict it would have disqualified both candidates. **The winner was then re-probed in its exact ANVIL shape** — a replication *of* a replication, `{3{{4{x}}}}` at lane width 2, rendered as a two-level `generate for` with the part-select `looped[gi*(M*LW) + gj*LW +: LW]` — clean on all six legs, and **exhaustively sim-equivalent to the inline concat: 4/4 vectors over the 2-bit lane, 0 mismatches**, `$fatal` on any difference. Design pinned against the real `src/ir/generate_loop.rs` code, reusing `gate_qualifies` one level down rather than re-implementing it. No `src/` change in this slice ⇒ **DUT byte-identical**. **Verdict: `done`.** |
| `2026-08-13` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` | Registration only — this tree was created BY that leaf's rollover, so its evidence lives in that leaf's own Verification Log and in `0062`. No node of this tree has been executed. | `registered` |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `STRUCTURED-EMISSION-EXPANSION-2.1b.1a` | `STRUCTURED-EMISSION-EXPANSION-2.1b.1a — four claims audited, one number wrong, the call stands` | Opened on the owner's challenge. `0105` gains an additive **Correction** section (`0056`); `scripts/reverify_0105_leg1.py` makes leg 1 module-scoped with a positive control; leg 6 makes the reason-correction re-runnable. Doc comments in `src/ir/nested_generate_loop.rs` / `src/config.rs` corrected. No behaviour change. |
| `STRUCTURED-EMISSION-EXPANSION-2.1b.1` | `STRUCTURED-EMISSION-EXPANSION-2.1b.1 — the tenth surface, recognised by what it emits` | The tenth structured surface goes live behind `nested_generate_loop_emit_prob` (default `0.0`). New `src/ir/nested_generate_loop.rs`, `Module::nested_generate_loop_gates`, `KnobId::NestedGenerateLoopEmitProb`, the `--nested-generate-loop-emit-prob` flag, both `gen/mod.rs` rolls (last of the ten), and the `emit/sv.rs` two-level block. `.1a`'s candidate rule superseded on measurement — decision `0105` + `scripts/reverify_0105.sh`. Opened `.1b.2`/`.1b.3`/`.1b.4`. DUT byte-identical. |
| `STRUCTURED-EMISSION-EXPANSION-2.1a` | `STRUCTURED-EMISSION-EXPANSION-2.1a — the tenth surface, picked on the probe` | Opened `.1`, the **tenth** structured surface: the nested / multi-level `generate for` projection of a **replication of a replication**. Picked over `interface`/`modport`, which Icarus rejects outright. Clean on six tool legs, exhaustively sim-equivalent 4/4. Pre-split `.1b` → `.1b.1` live / `.1b.2` metric+gate / `.1b.3` docs. Docs/design only ⇒ DUT byte-identical. |
| `STRUCTURED-EMISSION-EXPANSION-2` | `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a — one more update does not fit` | Created by the rollover that sealed the predecessor. The subject carries the OWNING leaf's id, not this tree's: a registration commit naming its own new tree would mint an id the domain cannot contain yet — the defect `WORK-UNIT-ID-DOMAIN-GAP` owns and `0060` §(e) measured at 14 commits. |

## Changelog

- `2026-08-27`: **`.1b.1a` — the owner asked whether the findings were stood behind, and four of
  them did not hold as written.** The `.1a` shape is **0** of 3,789, not 2 (leg 1 was not
  module-scoped, and both hits were cross-module false positives); the shipped `--lint-only`
  adapter **accepts** the stranded carrier, so the defect is a `-Wall` **delta** rather than a
  rejection; that carrier was **hand-written** and the hazard was never observed on real
  output; and *"character-for-character"* is identical only up to the genvar names. **The
  decision stands, and finding (a) is stronger on the corrected number.** Corrections are
  additive (`0056`), the extractor is repaired with a positive control, and the
  reason-correction is now leg 6 rather than prose.
- `2026-08-26`: **`.1b.1` closed — the tenth surface is live, and `.1a`'s candidate rule was
  superseded on measurement.** The pinned replication-of-a-replication is **2 of 3,789**
  emitted replications (0 of 595 in the flat lane) and its rendering strands the inner wire
  into a `verilator -Wall` **UNUSEDSIGNAL rejection**; the shipped rule factors the replication
  count instead, emits the identical construct, and reaches **44 %** of flat-lane replications
  ([`0105`](../decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md),
  re-derived by `scripts/reverify_0105.sh`). `.1b` split into `.1b.1` live (done) / `.1b.2`
  metric+gate / `.1b.3` docs / `.1b.4` the `0032` max-min recalibration, which the tenth
  surface's arrival in `structured-emission-max` now owes. Frontier → `.1b.2`.
- `2026-08-15`: **The lane resumed — `.1` opened and `.1a` closed.** The tenth structured
  surface is the nested / multi-level `generate for` projection of a **replication of a
  replication** (`{N{{M{x}}}}`), picked on a fresh probe rather than on preference. The other
  recorded candidate, `interface`/`modport`, **lost on a hard rejection**: Icarus refuses a
  modport port at both `-g2012` and `-g2005-sv`, and README's rule makes a downstream
  rejection a generator bug — deferred-not-retired as a divergence-lane subject. The winner is
  clean on all six tool legs with zero warnings and **exhaustively sim-equivalent, 4/4
  vectors, 0 mismatches**. Frontier → `.1b`.
- `2026-08-13`: Created by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` as the successor of
  the sealed `STRUCTURED-EMISSION-EXPANSION`. Rule: `0062`.
