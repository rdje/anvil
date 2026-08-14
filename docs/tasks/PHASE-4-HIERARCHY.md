# PHASE-4-HIERARCHY: Exhaust the Phase 4 hierarchy surface

## Metadata

- Tree ID: `PHASE-4-HIERARCHY`
- Status: `active`
- Roadmap lane: Phase 4 — Hierarchy
- Created: `2026-05-16`
- Last updated: `2026-05-16` (tree complete: `.1` done, `.2` superseded, `.3` done — Phase 4 closed)
- Owner: repo-local workflow

## Goal

Drive Phase 4 (Hierarchy) to honest, complete exhaustion: every remaining
hierarchy structural surface that ANVIL should support before Phase 5 is
landed, proven downstream-clean in the repo-owned Phase 4 matrix gate, and
documented — at which point `ROADMAP.md` Phase 4 can be promoted from
`in progress` to `done`.

"Exhaustion" here is finite and concrete: the set of remaining surfaces is
enumerated up front (leaf `.1`) so the tree has a bounded frontier rather
than an open-ended coverage grind. The completed sub-objective
`HIERARCHY-AWARE-IDENTITY` (r85→r87) is **not** re-tracked here; this tree
owns the remaining *breadth* of hierarchy structure.

## Non-Goals

- Parameterization of hierarchy (parameter-aware child selection,
  parameter-driven parent generation). That is Phase 5 by roadmap
  decree; this tree only ensures Phase 4 is a "real design/instance
  layer" so Phase 5 is unblocked.
- Hierarchy-aware identity. Already delivered by the closed
  `HIERARCHY-AWARE-IDENTITY` tree (`Config::hierarchy_module_dedup`).
- Multi-clock / CDC hierarchy. That is Phase 6.
- Retiring the `rN` cadence. `rN` remains the within-leaf slice cadence;
  this tree tracks the sub-objective decomposition, exactly as
  `HIERARCHY-AWARE-IDENTITY` did (its leaves landed as r85/r86/r87).

## Acceptance Criteria

- A definitive landed-vs-missing audit of the hierarchy surface exists,
  enumerating every remaining registered/helper/composition pattern as a
  concrete leaf (no open-ended "broader patterns" hand-wave).
- Each enumerated remaining surface is implemented as a construction-time
  rule (no generate-then-filter), default-off where it changes existing
  output, and proven downstream-clean in the Phase 4 hierarchy matrix
  gate (`coverage_gaps = []`, Verilator + both Yosys modes all-pass).
- `ROADMAP.md` gains an explicit Phase 4 exit-criteria block, and Phase 4
  is promoted to `done` only once those criteria are satisfied and
  visible in repo-owned artifacts.
- Live docs (`README.md`, `ROADMAP.md`, `USER_GUIDE.md`,
  `CODEBASE_ANALYSIS.md`, `book/src/hierarchy.md`, `book/src/knobs.md`)
  describe every new surface and knob.

## Task Tree

- ID: `PHASE-4-HIERARCHY`
  Status: `active` (reopened `2026-08-15` for `.4` — a defect in the composition `.1`/`.3` shipped, not new phase scope)
  Goal: `Land every remaining Phase 4 hierarchy surface, prove it downstream-clean, and exit-criteria-gate Phase 4 to done.`
  Children: `PHASE-4-HIERARCHY.1` (done), `PHASE-4-HIERARCHY.2` (superseded by .3), `PHASE-4-HIERARCHY.3` (done)

- ID: `PHASE-4-HIERARCHY.1`
  Status: `done`
  Goal: `Audit gen/hierarchy.rs + the Phase 4 coverage-fact set + the matrix scenario list and produce a definitive landed-vs-missing table of hierarchy surfaces. Output: a "Surface Inventory" section appended to this file. No behaviour change.`
  Acceptance: `This file gains a Surface Inventory table + conclusion; the tree's Children list and Current Frontier are rewritten from it; doc-only slice.`
  Verification: `Read-only audit of src/config.rs, src/gen/hierarchy.rs, src/bin/tool_matrix.rs (CoverageSummary + summarize_design_coverage + compute_coverage_gaps), README.md, ROADMAP.md, cross-referenced against the banked r87 report. Conclusion: 92 hierarchy saw_* facts are Phase4-gated and all true in r87, coverage_gaps=[], 840/0 downstream-clean — NO missing surface; "broader registered hierarchy patterns" is genuinely open-ended (capability-deepening, not a finite gap set). See Surface Inventory below.`
  Commit: `Docs(PHASE-4-HIERARCHY.1): Surface Inventory — Phase 4 hierarchy surface is landed-proven`

- ID: `PHASE-4-HIERARCHY.2`
  Status: `superseded`
  Goal: `(was) Implement the first missing hierarchy surface identified by .1.`
  Acceptance: `n/a`
  Verification: `Superseded by PHASE-4-HIERARCHY.3. Premise invalidated by .1: the audit found NO missing instrumented surface (gap list already empty in r87), and the residual roadmap text ("broader registered hierarchy patterns") is open-ended by construction, not a finite implementable leaf. Manufacturing permutation slices would be unbounded busywork, not completion. Replacement: .3 (exit-criteria scope-cut closure).`
  Commit: `n/a (superseded)`

- ID: `PHASE-4-HIERARCHY.3`
  Status: `done`
  Goal: `Phase 4 exit-criteria closure as a deliberate, evidence-backed scope cut: add an explicit Phase 4 exit-criteria block to ROADMAP.md, show the repo-owned r87 artifact satisfies it (coverage_gaps=[], 840/0 Verilator+both Yosys, full hierarchy saw_* surface proven, real design/instance layer sufficient to unblock Phase 5), and promote ROADMAP Phase 4 in progress -> done.`
  Acceptance: `ROADMAP.md has a Phase 4 exit-criteria block; the closing artifact is the banked r87 gate; ROADMAP Phase 4 label = done; README/CODEBASE_ANALYSIS/MEMORY/book synced; PHASE-4-HIERARCHY tree -> done.`
  Verification: `ROADMAP.md Phase 4 header -> (done) with a 5-point "Exit criteria (met)" block, each point tied to an r87 fact; r87 re-verified directly (scenario_count=210, total_modules=840, coverage_gaps=[], Verilator/Yosys-no-abc/Yosys-abc all 840/0, all 105 saw_* true, zero false). Synced: README.md, CODEBASE_ANALYSIS.md (phase row -> done), MEMORY.md (phase line), book/src/hierarchy.md ("Phase 4 status: done"), book/src/architecture.md. Doc-only slice (no .rs/Cargo); mdbook build clean.`
  Commit: `Phase 4: close Phase 4 (PHASE-4-HIERARCHY.3) — done via evidence-backed scope cut`

- ID: `PHASE-4-HIERARCHY.4`
  Status: `done`
  Goal: `THE GENERATOR BUILDS A DESIGN THAT FAILS ANVIL'S OWN VALIDATOR, and on the hunt path it CRASHES. Measured at CAPABILITY-BREADTH-EXPANSION.5c (2026-08-15) over a 960-artifact campaign: anvil --config <all-live> --seed 47 --count 1 exits 1 with `module mod_47_0003 instance u_0 is missing child input port 8` -- DesignValidateError::MissingChildInputBinding, i.e. a parent instance that does not bind every input port its child emits. Rate: 1 of 96 seeds (1.0 %), one distinct failure mode. It reproduces only under the campaign's all-live profile, which is the first configuration to run hierarchy TOGETHER WITH the post-construction passes (width parameterization, multi-clock promotion, packed aggregates, soft-union, the nine emit projections and both case qualifiers) -- a combination no tool_matrix gate covers, since decision 0032 widened interaction testing to the nine emit projections and stopped there. The all-live config is reproducible from scripts/hunt_sweep.py's PROFILES table.`
  Acceptance: `ROOT-CAUSE IT BEFORE FIXING, and do not trust the obvious method: a knob-off bisect SHIFTS THE SEEDED RNG STREAM, so setting any knob to 0.0 rebuilds a DIFFERENT design and "it stopped failing" proves nothing -- .5c ran that bisect and DISCARDED it. Compare failure RATES over many seeds per configuration, or read the composition step at --trace debug. THE LEADING HYPOTHESIS IS ORDERING AND IT IS STATED SO IT CAN BE FALSIFIED: Module::is_emitted_input_port_in suppresses a clock/reset port when the module does not carry sequential state, so a child's EMITTED input set is a function of design-wide state; Generator::generate_design runs dedup, width parameterization, multi-clock promotion, aggregate and soft-union passes AFTER the hierarchy planner has fixed each instance's input bindings. If any of those passes changes a child's sequential-state or port surface, previously-built parent bindings go stale and the validator is right. VERIFY the hypothesis against the artifact rather than adopting it -- port 8 on mod_47_0003 may equally be a data port the planner never bound. WHATEVER THE CAUSE, THE FIX IS RULES-FIRST (no generate-then-filter, feedback_rules_first_generation): repair the construction so the invalid design is never built, never a post-hoc patch of the binding map. PROVE IT: seed 47 clean on both paths; a seed sweep over the all-live profile showing 0 of 96 (the 1 of 96 is the before figure); tests/snapshots.rs BYTE-IDENTICAL, since every knob involved is default-off and the default DUT lane must not move; and a #[test] carrying a fixture that FAILS if the repair is reverted (DOCTRINE_ENFORCEMENT.md section 9). NOTE THE SIBLING: the same seed PANICS rather than erroring through anvil hunt, which is a separate defect in the acceptance harness owned by SIGNOFF-AUTOMATION-EXPANSION.4 -- fixing this leaf removes the input that triggers it but NOT the missing precondition, so neither leaf closes the other.`
  Verification: `done 2026-08-15 -- ROOT-CAUSED, FIXED, AND THE TEST EARNED ITS KEEP ONLY ON THE THIRD ATTEMPT. ROOT CAUSE, read from source and then confirmed by rate: multi_clock::promote_to_multi_clock_with_stages APPENDS two input ports (clk_b / rst_n_b) at max(port id) + 1. They are not module.clock/module.reset, so Module::is_emitted_input_port_in classifies them as ORDINARY DATA INPUTS every parent instance must bind -- and the promotion pass in Generator::generate_design runs AFTER the hierarchy planner has fixed each instance's binding list. Promoting an instantiated child there leaves every parent short exactly those two bindings. Port 8 in the campaign's report is that arithmetic: clk=0, rst_n=1, six data inputs 2..7, clk_b=8. THE CLOCK/RESET HYPOTHESIS WAS TESTED AND FALSIFIED FIRST: is_emitted_input_port_in suppresses clk/rst transitively, which looked like the cause until src/gen/module.rs:473 showed clk and rst_n are ALWAYS ports 0 and 1 -- so port 8 is a data port and that hypothesis was dropped rather than adopted. FIX (rules-first, no generate-then-filter): the generate_design multi-clock loop now SKIPS any module another module instantiates -- the identical .2.1 scaffold scoping the packed-aggregate pass twelve lines below already applies, for the identical reason. The guard PRECEDES the roll, following that same precedent: rolling first and skipping after would record a fire that emits nothing, the telemetry-vs-reality divergence CAPABILITY-BREADTH-EXPANSION.4a rejected. The `instantiated` walk is HOISTED so one mechanism serves both passes instead of two copies (feedback_full_factorization). EVIDENCE IS A RATE ACROSS FOUR CONFIGURATIONS, not one seed, because the guard precedes the roll and therefore SHIFTS THE SEEDED RNG STREAM -- re-running a formerly-failing seed proves nothing, the trap .5c recorded. At depth 2 / 2 children / flop_prob 1.0 / width 1, over seeds 1..40: WITHOUT the guard 9/40 invalid at multi_clock_prob=0.25, 11/40 at 0.35, 13/40 at 0.5, 18/40 at 0.75 -- MONOTONIC IN THE KNOB, which is what identifies the cause; WITH the guard 0/40 at all four. The campaign's own profile goes 1 of 96 -> 0 of 96, and all-live seed 47 now exits 0. TWO METHOD FAILURES OF MINE, RECORDED BECAUSE THEY COST REAL TIME: (1) the first rate probe swept seeds 1..40 while the ONLY failing seed in 1..96 is 47, so every configuration read 0/40 and the experiment could not have discriminated anything -- ~40 minutes, and a vacuous experiment of exactly the class 0047 names. A rate probe's range must CONTAIN the known instance. (2) The regression test was VACUOUS TWICE and both times passed with the guard deleted. Cause: a child is ALSO promoted at construction time, before binding, which is harmless -- and at multi_clock_prob = 1.0 EVERY child is promoted there, so the generate_design pass no-ops and the defect cannot occur. 0.0 < p < 1.0 is load-bearing, and only running DOCTRINE_ENFORCEMENT.md section 9's delete-the-subject probe found it; assuming the test worked would have shipped a fix guarded by nothing. THE TEST NOW FIRES: with the guard deleted it fails at seed 4 naming `mod_4_0004 instance u_0 is missing child input port 7`; with the guard it passes; both legs re-run and the source restored byte-identical against a digest each time. It also carries a NON-VACUITY leg asserting promotion actually fired. CHECKS: cargo check --all-targets, clippy --all-targets -D warnings, fmt --all --check all clean; full cargo test green; tests/snapshots.rs BYTE-IDENTICAL (default multi_clock_prob = 0.0 keeps the pass unrolled, so the default DUT lane cannot move). WHAT IT DOES NOT CLOSE: the same seed PANICS rather than erroring through anvil hunt, because generate_dut_artifact emits without validating -- fixing this removes the input that triggered it but NOT the missing precondition, which SIGNOFF-AUTOMATION-EXPANSION.4 owns. book/src/knobs.md records the narrowed scope, since a knob that no longer fires on hierarchy children is user-visible.`
  Commit: `PHASE-4-HIERARCHY.4`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `PHASE-4-HIERARCHY.4` | `done` | **Fixed `2026-08-15`.** The `generate_design` multi-clock pass appended `clk_b`/`rst_n_b` to instantiated children *after* the planner had bound them. Rate **9–18 of 40 → 0 of 40** across four probabilities; the campaign profile **1 of 96 → 0 of 96**. |

Phase 4's own delivery is unchanged and is **not** reopened — the tree is `active` only for
`.4`, a defect found three months later in what the phase shipped. Historically:
The `PHASE-4-HIERARCHY` tree was **complete**. All leaves resolved:
`.1` `done` (Surface Inventory — surface landed-proven), `.2`
`superseded` (no missing surface; premise invalidated), `.3` `done`
(Phase 4 closed against explicit ROADMAP exit criteria as a deliberate,
documented, evidence-backed scope cut; closing artifact r87). No active
frontier. ROADMAP Phase 4 = `done`; Phase 5 is the next numbered phase.

## Decisions

- `2026-05-16`: Phase 4 "complete exhaustion" is bounded by an explicit
  up-front Surface Inventory (leaf `.1`) rather than treated as an
  open-ended coverage grind. Rationale: the roadmap's "broader registered
  hierarchy patterns remain future work" is not a finite exit condition;
  a concrete enumerated inventory makes the frontier finite and the
  `done` promotion defensible.
- `2026-05-16`: `rN` is preserved as the within-leaf slice cadence. This
  tree only owns the decomposition, mirroring the closed
  `HIERARCHY-AWARE-IDENTITY` precedent. Consistent with the
  never-retire-strategies rule and `docs/TASK_TREE.md` adoption scope.
- `2026-05-16`: `ROADMAP.md` currently has no Phase 4 exit-criteria
  block. Authoring one is in-scope for this tree (leaf `.3`); Phase 4
  must not be promoted to `done` from narrative progress alone.
- `2026-05-16` (`.1` audit outcome): the instrumented Phase 4 hierarchy
  surface is **fully landed-proven** — 92 hierarchy `saw_*` facts are
  Phase4-gated and all `true` in the banked r87 report, with
  `coverage_gaps = []` and 840/0 downstream-clean (Verilator + both
  Yosys modes). There is **no missing surface to implement**. The
  roadmap's "broader registered hierarchy patterns remain future work"
  is genuinely open-ended capability-deepening, not a finite gap set, so
  it cannot be "drained". **Decision:** Phase 4 "complete exhaustion" is
  therefore a *deliberate, evidence-backed scope cut* — declare the
  proven 92-fact gated surface a sufficient real design/instance layer
  (the Phase 5 prerequisite), author explicit ROADMAP exit criteria that
  the r87 artifact already satisfies, and promote Phase 4 to `done`.
  This is **not** retiring any mode/strategy (never-retire-strategies is
  untouched — every implemented route stays); it stops an unbounded
  permutation grind that has no completion point. `.2` is `superseded`
  accordingly; the frontier is `.3` (closure).

## Open Questions

- Resolved by the `.1` audit: there are no `blocking-phase5` vs
  `breadth` MISSING rows to classify — the instrumented surface is
  entirely landed-proven. The only residual ("broader patterns") is
  open-ended by construction and explicitly scope-cut by the decision
  above. No open question blocks `.3`.

## Blockers

- None. `.3` is a doc-only closure slice over already-banked repo
  evidence (r87); no code change, no new gate run required (the closing
  artifact already exists and was independently verified during the
  session-recovery finalization of r87).

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-05-16` | `PHASE-4-HIERARCHY.1` | Read-only audit of config.rs / gen/hierarchy.rs / bin/tool_matrix.rs (CoverageSummary, summarize_design_coverage, compute_coverage_gaps) vs README/ROADMAP, cross-referenced to the banked r87 report. | Done. 92 Phase4-gated hierarchy `saw_*` facts all true in r87; `coverage_gaps = []`; 840/0 Verilator + both Yosys. No MISSING/AMBIGUOUS surface. "Broader patterns" = open-ended. Doc-only; no code touched. |
| `2026-05-16` | `PHASE-4-HIERARCHY.3` | r87 re-verified directly (210 scenarios, 840 designs, `coverage_gaps=[]`, Verilator/Yosys-no-abc/Yosys-abc all 840/0, 105 `saw_*` true / 0 false); ROADMAP exit-criteria block authored + Phase 4 → done; README/CODEBASE_ANALYSIS/MEMORY/book synced; doc-only (no .rs/Cargo); `mdbook build book` clean. | Done. Phase 4 closed by deliberate evidence-backed scope cut. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `PHASE-4-HIERARCHY.1` | `Docs: PHASE-4-HIERARCHY.1 Surface Inventory (surface landed-proven)` (`0219ac7`) | Audit slice; restructured the tree (`.2` superseded, frontier → `.3`). |
| `PHASE-4-HIERARCHY.3` | `Phase 4: close Phase 4 (PHASE-4-HIERARCHY.3) — done via scope cut` | Closes the tree and the roadmap phase. |

## Changelog

- `2026-05-16`: Created task tree as part of the directive to task-tree
  every remaining roadmap phase. Frontier opened at `.1` (Surface
  Inventory audit).
- `2026-05-16`: `.1` landed (`0219ac7`). Audit conclusion: Phase 4
  hierarchy surface is fully landed-proven (r87, gap list empty); no
  missing surface; "broader patterns" is open-ended. `.2` ->
  `superseded` (premise invalidated). Frontier rotated to `.3`.
- `2026-05-16`: `.3` landed. ROADMAP Phase 4 gained an explicit
  "Exit criteria (met)" block and was promoted `in progress` -> `done`
  on the re-verified r87 evidence; all live docs + book synced. Tree
  status -> `done`. Phase 4 complete; Phase 5 is next. This closes the
  `PHASE-4-HIERARCHY` tree and the PNT-to-exhaustion directive for
  Phase 4.

## Surface Inventory (`PHASE-4-HIERARCHY.1`)

Source: read-only audit of `src/config.rs`, `src/gen/hierarchy.rs`,
`src/bin/tool_matrix.rs` (`CoverageSummary` + `summarize_design_coverage`
+ `compute_coverage_gaps`), `README.md` lines ~800-836, `ROADMAP.md`
Phase 4 (~254-485), cross-referenced against the banked r87 report
`anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`
(210 scenarios, 840 designs, `coverage_gaps = []`, 840/0
Verilator + Yosys-no-abc + Yosys-with-abc).

**Headline:** of the 105 `CoverageSummary` `saw_*` fields, 92
hierarchy-specific facts are gated as Phase4 coverage gaps and **all are
`true` in r87**; 10 generic block facts are also gated and true; the
only non-gated facts are `saw_flop_merge` / `saw_semantic_gate_merge`
(intra-module identity, not a hierarchy surface) and `saw_variable_shift`
(a Phase 3 fact). **No hierarchy surface is MISSING or AMBIGUOUS.**

| Hierarchy surface family | Gating knob(s) | Status |
| --- | --- | --- |
| Hierarchy/multifile design, instance + instance-output nodes, declared top | `hierarchy_depth` / range | LANDED-PROVEN |
| Library reuse / under-instantiation; on-demand profiled child synthesis | `num_child_instances`, `hierarchy_child_source_mode` | LANDED-PROVEN |
| Combinational sibling routing; combinational parent-composed child-input cones (+mixed support, +recursive non-top) | `hierarchy_sibling_route_prob`, `hierarchy_child_input_cone_prob`, `hierarchy_parent_flop_prob` | LANDED-PROVEN |
| Registered sibling routing (+mixed support, +multi-stage, +recursive non-top) | `hierarchy_registered_sibling_route_prob`, `hierarchy_registered_sibling_mixed_support_prob` | LANDED-PROVEN |
| Registered parent-composed child-input (+mixed, +multi-stage, +3-stage chain, +recursive non-top) | `hierarchy_registered_child_input_cone_prob`, `hierarchy_parent_flop_prob` | LANDED-PROVEN |
| Parent-cone helper instances feeding child-input / sibling / registered-D / parent-output / through parent-local Q (+mixed, +recursive) | `hierarchy_parent_cone_instance_prob`, `max_parent_cone_instances_per_module` | LANDED-PROVEN |
| Multi-helper budgets (≥3, =5, child-input, through-flops, recursive non-top) | `max_parent_cone_instances_per_module` | LANDED-PROVEN |
| Parent-local flops; parent-port-composed parent outputs (stateful, recursive non-top, exact depths 3–7) | `hierarchy_parent_flop_prob` | LANDED-PROVEN |
| Recursive tree shape, mixed leaf depth, per-depth branching overrides | range knobs, `child_instances_per_module_by_depth` | LANDED-PROVEN |
| Hierarchy-aware identity (canonical signatures, structural-duplicate proof, opt-in module-dedup pass) | `hierarchy_module_dedup` | LANDED-PROVEN (HIERARCHY-AWARE-IDENTITY tree, r85–r87) |

**Conclusion.** Phase 4's implemented hierarchy surface is exhausted in
the only bounded sense available: every instrumented surface is landed
and proven downstream-clean in a repo-owned artifact, and the gap list
is empty. The residual roadmap phrase "broader registered hierarchy
patterns" is open-ended capability-deepening with no completion point;
treating it as a gap to drain would be an unbounded grind, not
completion. Phase 4 is therefore closed by `.3` as a deliberate,
documented, evidence-backed scope cut, not by manufacturing further
permutation slices.

- `2026-08-15`: **Tree REOPENED `done` → `active` for `.4`.** `CAPABILITY-BREADTH-EXPANSION.5c`'s
  960-artifact campaign found the generator building a design that fails ANVIL's **own**
  `validate_design` — `mod_47_0003 instance u_0 is missing child input port 8`, at **1 of 96 seeds
  (1.0 %)** under the `all-live` profile, the first configuration to run hierarchy *together with*
  every post-construction pass. The same seed **panics** on the `anvil hunt` path, which is a
  separate defect owned by [`SIGNOFF-AUTOMATION-EXPANSION.4`](SIGNOFF-AUTOMATION-EXPANSION.md);
  neither leaf closes the other. **Phase 4's delivery is not reopened** — `.1`/`.2`/`.3` stand, the
  `ROADMAP.md` Phase 4 label is untouched, and a defect found later in what a phase shipped is a new
  leaf, not a re-litigation of its exit criteria. Registration was itself blocked until
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.27` freed room in `docs/TASK_TREE.md` the same day.

- `2026-08-15`: `.4` **done — root-caused and fixed.** `promote_to_multi_clock_with_stages` appends
  `clk_b`/`rst_n_b` at `max(port id) + 1`; they are not `module.clock`/`module.reset`, so they are
  classified as ordinary data inputs every parent must bind — and the `generate_design` promotion pass
  runs **after** the hierarchy planner has fixed those bindings. The repair is the scoping the
  packed-aggregate pass already applies twelve lines below: **skip a module another module
  instantiates**, guard *before* the roll, with the `instantiated` walk hoisted so one mechanism serves
  both passes. **Evidence is a rate across four probabilities, not one seed** — the guard shifts the
  RNG stream, so a re-run seed proves nothing: **9/40, 11/40, 13/40, 18/40 invalid without it
  (monotonic in the knob) → 0/40 with it**, and the campaign profile **1 of 96 → 0 of 96**.
  **Two method failures are recorded with it**: a rate probe ranged 1..40 when the only failing seed
  was 47 (vacuous by construction), and a regression test that was vacuous **twice** because at
  `multi_clock_prob = 1.0` every child is already promoted at construction, so the pass under test
  no-ops — found only by running the delete-the-subject probe rather than trusting the test.
  `tests/snapshots.rs` byte-identical; `SIGNOFF-AUTOMATION-EXPANSION.4` still owns the panic.
