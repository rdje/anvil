# Code Base Analysis
Live analysis of the Rust workspace as it currently stands. Updated whenever a slice materially changes the workspace.

> **Reading an evidence-bank citation.** A bare `anvil-<name>` below names the
> **run** that produced a result, not a directory you can open. Banks cited
> before decision [`0030`](docs/decisions/0030-durable-closure-evidence-citations.md)
> lived under the OS temp dir and are **gone**; they are listed as historical
> breadcrumbs in [`docs/evidence/INVENTORY.md`](docs/evidence/INVENTORY.md) §1,
> and the way to re-verify one is to re-run its named gate command at the commit
> the claim was made. Banks recorded since `0030` carry a committed digest in
> [`docs/evidence/`](docs/evidence/README.md).

## Snapshot
- **Workspace:** single crate `anvil` (no Cargo workspace; flat layout).
- **Edition:** 2021.
- **Targets:** three binaries (`anvil` as Cargo's default run target; the auxiliary `tool_matrix` harness; and `anvil-mcp` — the read-only agent MCP server, `AGENT-INTROSPECTION-MCP.4`, an explicit `[[bin]]`), one library (`anvil`), one example (`generate_one`), integration tests (including `pipeline`; `book_examples` — the mdBook copy-paste-runnable gate; `snapshots` — the canonical repeat-generation and RTL export tests; `diff_sim` — the `DIFFERENTIAL-SIMULATION` cross-simulator harness proofs; `microdesign_parity` — the Phase-7 oracle-vs-tool parity proofs; `frontend_parity` — the Phase-8 frontend/elaboration parity proofs; `sv_version` — the `SV-VERSION-TARGETING.2b.1` down-gating / byte-identical emission proofs; `sv_version_downstream` — the `SV-VERSION-TARGETING.2b.2a` per-version `--language 1800-20xx` real-tool acceptance proofs; `hunt_e2e` — the `BUG-HUNT-ORCHESTRATION.2e` real-tool end-to-end gate driving the `anvil hunt` binary against Verilator [clean sweep + byte-identical reproducer recipe]; `divergence_e2e` — the `ACCEPTANCE-DIVERGENCE-HUNTING.2f` real-tool end-to-end gate [a portable synthetic accept/reject ⇒ `accept_reject` via the public API + `#[ignore]` all-agree real-tool sweep ⇒ `diverged=false` + `anvil hunt --divergence` inert on a clean sweep]; `sv2v_e2e` — the `DOWNSTREAM-ADAPTER-EXPANSION.2b` real-tool gate for the `sv2v` transpile adapter [a portable public-API proof that `sv2v` is a selectable/discoverable adapter + an `#[ignore]` real-tool gate asserting `sv2v` accepts ANVIL's DUT output, skipping green when `sv2v` is absent]; `slang_e2e` — the `DOWNSTREAM-ADAPTER-EXPANSION.2c` real-tool gate for the fact-bearing `slang` elaboration adapter [a portable public-API proof that `slang` is a selectable/discoverable adapter with `supports_facts = true` + an `#[ignore]` real-tool gate asserting `slang` accepts ANVIL's DUT output, skipping green when `slang` is absent]). Eight of them (`diff_sim`, `microdesign_parity`, `frontend_parity`, `sv_version_downstream`, `hunt_e2e`, `divergence_e2e`, `sv2v_e2e`, `slang_e2e`) each also carry a tool-gated `#[ignore]` end-to-end gate that runs only when the real downstream tool is present (`divergence_e2e`, `sv2v_e2e`, and `slang_e2e` additionally carry a portable, always-run proof).
- **External deps:** `rand`, `rand_chacha`, `clap`, `serde`, `serde_json`, `thiserror`, `anyhow`, `tracing`, `tracing-subscriber`. `serde_json` enables exact floating-point round trips. `tracing` preserves the configured trace levels in release builds (`TRUST-HARDENING.1`).
- **Differential reset stimulus:** `src/diff_sim/mod.rs` uses the declared
  port IDs and reset polarity in the Rust IR. Its plain-RTL path uses
  ANVIL's one-bit control port names. Both share clock drive, reset hold
  and release timing for active-low and active-high inputs.
  The declared edge controls when each bench drives and samples vectors.
  The Icarus copy starts memories and resetless flops at the same zero
  values as the Verilator model. The clock-only flop block reader
  recognizes both unconditional assignments and one-line guarded updates.
  The shared comparison path builds each Verilator model with one worker.
- **Flop enable:** Authored IR can supply an optional one-bit condition.
  The emitter gives reset priority and writes a guarded capture on the
  declared clock edge. Compaction retains both update inputs, and state
  sharing compares the enable in its transition signature. Flop support
  and dependency queries visit both inputs.
- **RTL/netlist equivalence:** The opt-in `tool_matrix` column reads verdicts from
  `scripts/rtl_netlist_equiv.py`. Its module fallback uses `scripts/rtl_netlist_modules.py`
  to match RTLIL interfaces and construct one miter per module after a whole-design timeout.
  Whole and local proofs assert active-low or active-high reset ports from
  the respective interface. Local proofs use the unflattened plan. Local
  differences reuse the two-simulator comparator with original module source and
  matched child-interface stubs. After an unresolved timeout, the same comparator
  can use a fixed-seed trace derived from the synthesized top interface. The report
  records `simulated_agree` separately from bounded proofs and rechecks old timeouts
  whose checkpoints predate the simulation fallback. The checker replays confirmed
  witnesses at Yosys pass checkpoints and the report preserves the result. All
  replay benches align rising and falling clock transitions within each step.
  Availability is probed once per run. Both checkpoint paths refresh a skipped
  equivalence column when a runner becomes available and the saved acceptance
  results qualify the unit.
- **Default-output review:** `scripts/default_output_review.py` audits direct
  emitted shifts independently in each flat RTL artifact. It reads widths
  from the elaborated module and asks Yosys whether each shift is zero with
  register outputs free. The same interface and deterministic Icarus replay
  exercise both artifacts and a copy with one output drive inverted.
- **Downstream tool version drift:** `scripts/downstream_tool_drift.py` reads
  the registered matrix flags and compares local tool versions with
  documented run provenance. It identifies mismatched and unrecorded plans.
- **Paired knob subsets:** `scripts/hunt_sweep.py --swarm` derives a curated
  and a subset configuration per seed and profile. It validates each through
  the public resolver and runs both through the same hunt plans. The shared
  subprocess runner in `scripts/tool_process.py` bounds each tool invocation.
  Comparison rates use complete pairs, and per-arm diagnostics retain
  findings from partially observed cases.
- **MSRV:** pinned to Rust 1.95 via `Cargo.toml` `rust-version = "1.95"`, and `release.yml` builds
  `--release --locked` against it (`RUST_TOOLCHAIN: '1.95'`, patch level floating).
- **Local Claude packaging:** `integrations/claude/` holds the authored marketplace
  and plugin manifests. `scripts/stage_claude_marketplace.py` copies them and a
  native `anvil-mcp` into an ignored workspace and versions the plugin from
  the bundled server's MCP handshake.
- **Local Kimi Code registration:** `integrations/kimi/mcp.json` declares
  the stdio command. Kimi Code resolves the installed server using PATH.
- **CI lint/test toolchain:** a SECOND and deliberately separate pin — `ci.yml`
  `CI_RUST_TOOLCHAIN: '1.98.0'`, exact. It was floating `stable` until `CI-GATE-HEALTH.19`, which is
  how a lint added in 1.98.0 turned E4 red with no change to the tree. The MSRV is the floor a *user*
  needs; this is the level the project *lints and tests* at, and they are not unified on purpose
  (decision [`0107`](docs/decisions/0107-cis-lint-toolchain-is-pinned-and-it-is-a-second-pin-not-the-msrv.md)).
  **The local gate reads that pin rather than repeating it** — `scripts/hygiene.sh`
  (`CI-GATE-HEALTH.22`) is the `fmt` + `clippy` command `COMMIT.md` step 1 names, and it
  resolves `CI_RUST_TOOLCHAIN` out of `ci.yml` itself, so E3 and E4 run one lint set and the
  number keeps exactly one authority. A repo-root `rust-toolchain.toml` was refused twice, the
  second time on blast radius: rustup resolves it for *every* cargo invocation under the root,
  re-aiming all three workflows (decision
  [`0108`](docs/decisions/0108-a-gate-that-fails-closed-at-the-point-of-use-does-not-need-a-doctrine.md)).
  **Whether the pin has gone stale is asked by `scripts/pin_freshness.sh` at `COMMIT.md` step 11**
  (`CI-GATE-HEALTH.21`) — never by a doctrine, because the answer needs the network, which
  `DOCTRINE_ENFORCEMENT.md` §4(3) forbids a registered check (decision
  [`0109`](docs/decisions/0109-a-network-dependent-obligation-is-carried-by-an-instrument-at-a-named-step.md)).
- **CI mdBook version:** a THIRD pin, and until `CI-GATE-HEALTH.23` it had no name — `v0.4.40`
  was written twice as a literal inside `ci.yml`'s download URL, with nothing reconciling the
  release tag against the asset name. It is now `ci.yml` `CI_MDBOOK_VERSION: '0.4.40'`, and
  `scripts/book_gate.sh` runs CI's two mdBook steps (`mdbook build book`, `mdbook test book`)
  locally against it — under CI's rustdoc as well, since `mdbook test` hands every untagged
  fence to `rustdoc`. **Every CI step now has a local mirror**: `check_doctrines.sh` for step 3,
  `hygiene.sh` for 6/7 and (with `--with-tests`) 8, `book_gate.sh` for 10/11. It is a SIBLING of
  `hygiene.sh` rather than a flag on it because two tool dependencies cannot share one exit code
  — a missing `mdbook` would suppress an obtainable lint verdict (decision
  [`0113`](docs/decisions/0113-two-tool-dependencies-cannot-share-one-exit-code.md)).
- **Package description:** `Cargo.toml` describes ANVIL as a random by-construction generator of synthesizable SystemVerilog RTL; do not use SV/UVM-style constrained-random terminology for the crate purpose.

## Suitability assessment against the product goal

Short answer: **yes as a foundation, not yet as a completed generator**.

The current architecture is well matched to ANVIL's direction:

- typed IR construction instead of grammar/text emission;
- one combinational identity chokepoint in `ir/types.rs`;
- post-drain state and reachability finalisation in `ir/compact.rs`;
- validator-owned invariants in `ir/validate.rs`;
- explicit knob/control plumbing in `config.rs`; and
- a deliberately dumb SV emitter in `emit/sv.rs`.

The IR stores reset polarity by input port. Flop blocks and FSMs use that
declaration, and the validator checks the role, direction and width of
each marked input. Sequential module comparison checks reset bindings and
polarity before establishing the reset base case. Hierarchical known-bit
analysis requires a parent reset that asserts at the same level as the
child's reset.

`active_high_reset` and `falling_edge_clock` select the reset assertion
level and clock edge for every generated DUT domain. Leaf and wrapper
builders declare their controls when they create the ports. A generated
CDC domain inherits both declarations from the primary domain.
Exact sequential sharing preserves independent resetless startup state.
Matching D inputs establish equality only when the flops capture them.
`flop_resetless_prob` selects ordinary resetless flops before the
synchronous-reset roll. The generator removes an unused reset after
the retained flops and child bindings are known.
`flop_enable_prob` gives ordinary flops a guard on an existing data-input
bit. Zero skips the enable roll and source selection. Dedicated CDC and
registered hierarchy flops continue to capture on their normal edges.
Metrics count retained falling-edge flops by clock domain, resetless flops
by reset kind, active-high asynchronous flops by reset port and kind,
and enabled flops by the presence of their capture condition.
The focused matrix covers synchronous reset, active-high asynchronous reset,
falling-edge clocks, resetless flops, and enabled flops.
Authored IR can declare falling-edge clock ports. The flop, FSM and memory
emitters use the declaration, and sequential identity compares clock edge.

Clock-domain promotion reserves its extra ports after hierarchy placement
is known. Standalone and uninstantiated modules can be promoted. The data
interface excludes the clock and reset ports declared on every domain.
Shared hierarchy bindings use each child's declared controls. A clock-only
child uses the parent clock, and a child with a reset also uses the shared
reset. This applies to planned children and parent-cone helpers.

That is the right base for a random by-construction, signoff-grade
synthesizable RTL generator. In this terminology, Verilator and Yosys
are validation tools used by this repository to check generated HDL
acceptance; the generated artifacts themselves target the broader class
of downstream HDL consumers such as parsers, elaborators, RTL compilers,
linters, simulators, and synthesis tools. The work still required falls
into four explicit gaps:

1. **Feature breadth / legal surface area / artifact-family breadth**
   The active generator is still grounded in the Phase 1/2/3
   leaf-module kernel, but it is no longer leaf-module-only. The
   previously explicit Phase 3 breadth gaps (`case`, `casez`, variable
   shifts, generic selectable `Slice` / `Concat`, bounded unrolled
   logic) are now landed, the dedicated Phase 3 structured-surface
   closure gate is landed, and Phase 4 hierarchy now has real depth-1
   and bounded recursive lanes with child sourcing, parent-side
   composition, registered routing, helper instances, and measurable
   design metrics. Parameterization, aggregates, memories, FSMs, and
   the multi-artifact lanes are real delivered surfaces. Beyond that,
   the newer user direction broadens the target beyond one output
   family: ANVIL now has separate DUT, oracle-backed micro-design, and
   frontend/elaboration accept artifact lanes. Broader
   identity/factorization strengthening has now been audited through
   closed post-phase task trees in `docs/TASK_TREE.md`:
   `COMBINATIONAL-SEMANTIC-IDENTITY`,
   `SEQUENTIAL-COINDUCTIVE-IDENTITY`, `MEMORY-STATE-IDENTITY`, and
   `HIERARCHY-SEMANTIC-IDENTITY`.
2. **`NodeId`-as-identity is only partially realized**
   `Module::intern_gate` gives a strong combinational canonicalization
   chokepoint. The bounded `e-graph` fragment now merges
   different-shape same-endpoint gate cones and can fold a proven gate
   to an earlier endpoint/constant when irrelevant helper endpoints
   cancel out. `merge_equivalent_flops` handles endpoint-preserving
   duplicate flop state, and `merge_equivalent_fsms` now handles
   deterministic duplicate generated FSM blocks. But "same expression
   anywhere in the cone forest means same `NodeId`" is still not fully
   true for broader sequential equivalence, memory-state merging beyond
   the current instance-local memory boundary, or future hierarchical
   objects.
3. **Downstream-acceptance confidence still needs broader automation beyond current phase gates**
   The repo now has strong internal validation and strong local smoke
   evidence. That includes a real `tool_matrix --phase1-gate` frontier
   pushed to 365 warning-clean modules in the older no-ABC lane, a
   later historical both-mode frontier at 570 completed checkpoints /
   571 emitted files, and a completed current-code resumable both-mode
   tree at `anvil-tool-matrix-phase1-real-r21` with a final
   `tool_matrix_report.json` at 1005 completed checkpoints / 1005
   emitted files, zero warning artifacts, full clean closure of all 15
   built-in scenarios, empty coverage gaps, and 1005/0 pass-fail in
   Verilator plus both repo-owned Yosys modes. `tool_matrix` also now
   has a same-binary fast-resume path that can skip replaying
   already-proven modules when the checkpoint fingerprint and saved-SV
   hash still match, and the live `r21` bank has already been upgraded
   in place to that checkpoint format. The latest focused current-code
   `e-graph` proof (`seed=8 / interleaved / node-id / e-graph /
   count=54`) is also clean 54/54 in Verilator and both repo-owned
   Yosys modes. On top of that, the new
   `anvil-tool-matrix-phase2-share-r1/tool_matrix_report.json`
   closes the representative Phase 2 sharing sweep locally: 216/0 in
   Verilator plus both repo-owned Yosys modes, `coverage_gaps = []`,
   and a monotone normalized `share_sweep` summary across
   `share_prob ∈ {0.0, 0.3, 0.9}`. The Phase 3 structured-surface gate
   is also closed at `anvil-tool-matrix-phase3-structured-r4`,
   and the latest full downstream-clean Phase 4 hierarchy gate is
   closed at `anvil-tool-matrix-phase4-hierarchy-r87` with 840/0
   in Verilator plus both repo-owned Yosys modes. `SIGNOFF-SURFACE-EXPANSION.3`
   also adds an opt-in Icarus Verilog compile/elaboration column to
   `tool_matrix`; the focused current-code smoke at
   `anvil-signoff-surface-iverilog-r1/tool_matrix_report.json`
   is clean at 17/0 in Verilator, 17/0 in Yosys without ABC, 17/0 in
   Yosys with ABC, and 17/0 in Icarus compile. So closure evidence
   now exists for the current Phase 1-4 surfaces; the remaining confidence
   gap is broader validation automation for future phases, richer knob
   sweeps, and the larger artifact-family space implied by the
   signoff-grade goal. The first richer-knob-sweep increment landed as
   `SIGNOFF-AUTOMATION-EXPANSION.2b`: `tool_matrix` gains a new
   `ScenarioSet::SignoffKnobSweep` + the opt-in `--signoff-knob-sweep-gate`
   flag + `build_signoff_knob_sweep_scenarios` (four focused
   single-knob scenarios × three construction strategies) + four `saw_*`
   coverage facts, backed by a new post-hoc `Metrics` field
   `num_operator_gates_with_duplicate_operands` in `src/metrics.rs`
   (RTL byte-identical — metrics are never emitted). It promotes four
   previously-unswept knobs (`operand_duplication_rate`,
   `mux_arm_duplication_rate`, `aggregate_array_prob`, memory×fsm
   interplay) into explicit axes, banked downstream-clean at
   `anvil-signoff-knob-sweep-r1` (12 scenarios, 48 modules,
   `coverage_gaps = []`, `48/0` Verilator + both Yosys). The focused
   gate's `compute_coverage_gaps` arm early-returns after the four facts,
   so it does not inherit the broad-motif richness the phase gates
   require. The local `scripts/constant_gate_census.py` measures retained
   gate words and primary outputs on three flat default DUTs. It matches
   the introspection inventory to Yosys net names, frees flop outputs,
   uses two defined values to witness variation, and asks SAT to check
   the remaining candidate constants. The `review_constant_cleanup`
   example reruns the built-in cleanup on the exact measured graphs
   and checks every new literal against its SAT value.
   The `scripts/or_bound_census.py` probe measures the shared OR-bound
   policy on the 200 default seeds in a repository-local build.
   The per-version acceptance gate landed the same way as
   `SV-VERSION-TARGETING.2b.2b`: `tool_matrix` gains a new
   `ScenarioSet::SvVersionSweep` + the opt-in `--sv-version-gate` flag +
   `build_sv_version_sweep_scenarios` (per IEEE 1800 target ×
   {comb leaf, seq leaf, recursive hierarchy design} = 9 `Interleaved`
   scenarios), each carrying `Config::sv_version` and emitted via the
   versioned `to_sv_versioned` / `to_sv_in_design_versioned` entry points;
   `verilator_language_for` runs Verilator in the matching
   `--language 1800-20xx` mode (via the `.2b.2a` `run_verilator(_design)`
   selector) only under the gate; four `saw_sv_version_*_targeted_acceptance`
   coverage facts (lit by `light_sv_version_acceptance` from
   `summarize_{coverage,design_coverage}` when Verilator ran-and-succeeded
   + a non-empty, clean Yosys vec) are enforced by an early-return arm in
   `compute_coverage_gaps` *before* the construction-strategy loop (so an
   Interleaved-only sweep is valid). `SV-VERSION-TARGETING.3b.2b` adds a
   tenth scenario, `soft_union_upopt_config` (slice-heavy, 2023-targeted,
   `soft_union_slice_prob = 1.0`), that genuinely emits the IEEE 1800-2023
   `union soft` overlay. Because Yosys/Icarus reject the syntax, such a
   scenario is detected by `scenario_emits_soft_union_overlay` and threaded
   as `verilator_only` through `run_module_scenario` →
   `resume_existing_module` / `materialize_prepared_module` →
   `run_module_tools` (Yosys vec empty + Icarus `None` — a recorded
   no-op); `ModuleReport.emitted_soft_union_overlay` (from the emitted SV
   text) gives `summarize_coverage` honest evidence to light the dedicated
   `saw_sv_version_2023_soft_union_upopt` fact (Verilator-only — never
   Yosys), enforced by `compute_coverage_gaps`. `MatrixReport.sv_version_gate`
   records the run. Banked downstream-clean at
   `anvil-sv-version-gate-upopt-r1` (10 scenarios, 20 units,
   `coverage_gaps = []`, Verilator `20/0`, Yosys `18/0` both modes — the
   up-opt scenario is the Yosys no-op). Default matrix runs stay
   byte-identical (selector `None`, `Sv2012`-floor emits).
   The combinational `function automatic` emit gate landed the same way as
   `STRUCTURED-EMISSION-EXPANSION.2b.2b`: `tool_matrix` gains a new
   `ScenarioSet::FunctionEmitSweep` + the opt-in `--function-emit-gate`
   flag + `build_function_emit_sweep_scenarios` (one comb-only
   `function_emit_focus_config` DUT × three construction strategies, all
   forcing `Config::function_emit_prob = 1.0`) + the
   `saw_combinational_function_emit` coverage fact + a new
   `ModuleReport.emitted_combinational_function` field. Detection mirrors
   the `union soft` precedent — `materialize_prepared_module` sets the
   field from `prepared.sv_text.contains("function automatic")`, and
   `summarize_coverage` lights the fact when an emitted module is accepted
   by Verilator **and** Yosys (a synthesizable function is universally
   accepted, so — unlike the Verilator-only `union soft` up-opt — the gate
   runs the full tool plan; Icarus, when `--iverilog-compile` is set, is
   enforced via the `ToolSummary::any_failed` bail). `compute_coverage_gaps`
   early-returns after the one fact (plus the universal
   construction-strategy coverage), so it does not inherit the broad-motif
   richness the phase gates require. `MatrixReport.function_emit_gate`
   records the run. Banked downstream-clean at
   `anvil-function-emit-gate-r1` (3 scenarios, 12 modules, 608
   emitted functions, `coverage_gaps = []`, `12/0` Verilator + both Yosys
   modes + Icarus compile). Default `function_emit_prob = 0.0` emission
   stays byte-identical.
   The SLICE READ SOURCE gate landed the same way as `UNUSED-BITS-OF-SIGNAL.2b`:
   `ScenarioSet::SliceReadSourceSweep` + `--slice-read-source-gate` +
   `build_slice_read_source_sweep_scenarios` (three strategies); `saw_slice_read_source`
   reads `Metrics::knob_roll_fires`, because `pick_slice_read_source` rolls only when a
   source exists. Banked `anvil-slice-read-source-gate-r1`.
   The DYNAMIC DECISION OPERAND gate landed the same way as
   `UNUSED-BITS-OF-SIGNAL.4a3b2`: `ScenarioSet::DecisionOperandSweep` + the opt-in
   `--decision-operand-gate` flag + `build_decision_operand_sweep_scenarios` (three
   structured motifs x three strategies). Unlike every other gate its contract is an
   absence, so `compute_coverage_gaps` requires `saw_structured_gate_with_no_static_fold`
   and treats `saw_static_fold` as a gap; both read `structured_gate_counts`, which keys
   off `Metrics::gates_by_kind` and the `num_statically_folded_*` metrics. Banked
   `anvil-decision-operand-gate-r3`.
   The TWO-LEVEL (nested) `generate for` emit gate landed the same way as
   `STRUCTURED-EMISSION-EXPANSION-2.1b.2`: a new
   `ScenarioSet::NestedGenerateLoopSweep` + the opt-in
   `--nested-generate-loop-gate` flag + `build_nested_generate_loop_sweep_scenarios`
   (one comb-only `nested_generate_loop_focus_config` DUT × three construction
   strategies, all forcing `Config::nested_generate_loop_emit_prob = 1.0` and
   LEAVING `generate_loop_emit_prob` at `0.0` — the two surfaces share one
   candidate pool and the nested pass runs last and excludes what the
   single-level pass claimed, so raising both would starve the surface under
   test) + the `saw_nested_generate_loop_emit` coverage fact + a new
   `ModuleReport.emitted_nested_generate_loop` field, METRIC-KEYED off
   `num_emitted_nested_generate_loops > 0`. Metric-keying is FORCED here rather
   than preferred: the surface does add tokens (`__ngi`/`__ngj`/`__ngen`), but a
   nested block carries the same `generate` keyword the single-level surface was
   detected by, so a text predicate lights each surface's fact from the other's
   output — which is why the sibling's predicate was re-keyed in the same slice.
   Banked downstream-clean with a committed digest
   (`docs/evidence/anvil-nested-generate-loop-gate-r1.md`): 3 scenarios, 12
   modules, 7 emitting, 22 nested blocks, `coverage_gaps = []`, `12/0` Verilator
   + both Yosys modes + Icarus compile — and `saw_generate_loop_emit` DARK on a
   run where 7 of 12 files contain `generate`, which is the repair measured on
   real output. Default `nested_generate_loop_emit_prob = 0.0` emission stays
   byte-identical.
   The `generate for` loop emit gate landed the same way as
   `STRUCTURED-EMISSION-EXPANSION.4b.2b`: a new
   `ScenarioSet::GenerateLoopSweep` + the opt-in `--generate-loop-gate` flag
   + `build_generate_loop_sweep_scenarios` (one comb-only
   `generate_loop_focus_config` DUT × three construction strategies, all
   forcing `Config::generate_loop_emit_prob = 1.0`) + the
   `saw_generate_loop_emit` coverage fact + a new
   `ModuleReport.emitted_generate_loop` field (set from
   `prepared.metrics.num_emitted_generate_loops > 0` since
   `STRUCTURED-EMISSION-EXPANSION-2.1b.2`; it read
   `prepared.sv_text.contains("generate")` until the TENTH surface landed, and
   that text predicate cannot separate the two `generate` surfaces — a nested
   block carries the same keyword, so a nested-only module lit this flag, this
   fact and a `distinct_emit_surfaces` member for a surface that never fired);
   `summarize_coverage` lights the
   fact on Verilator + Yosys acceptance (a `generate for` is universally
   synthesizable, like a function), and `compute_coverage_gaps` early-returns
   after the one fact. `MatrixReport.generate_loop_gate` records the run.
   Banked downstream-clean at `anvil-generate-loop-gate-r1` (3
   scenarios, 12 modules, 8 emitting a loop, `coverage_gaps = []`, `12/0`
   Verilator + both Yosys modes + Icarus compile). Default
   `generate_loop_emit_prob = 0.0` emission stays byte-identical.
   The combinational `task automatic` emit gate landed the same way as
   `STRUCTURED-EMISSION-EXPANSION.6b.2b`: a new
   `ScenarioSet::TaskEmitSweep` + the opt-in `--task-emit-gate` flag +
   `build_task_emit_sweep_scenarios` (one comb-only `task_emit_focus_config`
   DUT × three construction strategies, all forcing `Config::task_emit_prob =
   1.0`) + the `saw_combinational_task_emit` coverage fact + a new
   `ModuleReport.emitted_combinational_task` field (set from
   `prepared.sv_text.contains("task automatic")`); `summarize_coverage` lights
   the fact on Verilator + Yosys acceptance (a combinational `task` is
   universally synthesizable, like a function), and `compute_coverage_gaps`
   early-returns after the one fact. `MatrixReport.task_emit_gate` records the
   run. Banked downstream-clean at `anvil-task-emit-gate-r1` (3
   scenarios, 12 modules, 12 emitting a task, `coverage_gaps = []`, `12/0`
   Verilator + both Yosys modes + Icarus compile). Default `task_emit_prob =
   0.0` emission stays byte-identical.
   The multi-gate-cone `function automatic` emit gate landed the same way as
   `STRUCTURED-EMISSION-EXPANSION.10b.2`: a new
   `ScenarioSet::ConeFunctionSweep` + the opt-in `--cone-function-gate` flag +
   `build_cone_function_sweep_scenarios` (one comb-only
   `cone_function_focus_config` DUT × three construction strategies, all forcing
   `Config::cone_function_emit_prob = 1.0`; `terminal_reuse_prob = 0.3` keeps
   single-use cone interiors plentiful) + the `saw_cone_function_emit` coverage
   fact + a new `ModuleReport.emitted_cone_function` field (set from
   `prepared.sv_text.contains("__cf(")`, distinct from the single-gate
   `<wire>__f(` surface); `summarize_coverage` lights the fact on Verilator +
   Yosys acceptance (a cone function is universally synthesizable, like a
   single-gate function), and `compute_coverage_gaps` early-returns after the
   one fact. `MatrixReport.cone_function_gate` records the run. Banked
   downstream-clean at `anvil-cone-function-gate-r1` (3 scenarios, 12
   modules, 12 emitting a cone function / 148 cone functions, `coverage_gaps =
   []`, `12/0` Verilator + both Yosys modes + Icarus compile). Default
   `cone_function_emit_prob = 0.0` emission stays byte-identical.

   The multi-output combinational `task automatic` emit gate landed the same way
   (`STRUCTURED-EMISSION-EXPANSION.12b.2b`): a new
   `ScenarioSet::MultiOutputTaskSweep` + the opt-in `--multi-output-task-gate` flag
   + `build_multi_output_task_sweep_scenarios` (one comb-only
   `multi_output_task_focus_config` DUT × three construction strategies, all
   forcing `Config::multi_output_task_emit_prob = 1.0`; high `terminal_reuse_prob =
   0.6` + shallow `max_depth = 2` so co-supported, fan-in-independent sibling pairs
   exist) + the `saw_multi_output_task_emit` coverage fact + a new
   `ModuleReport.emitted_multi_output_task` field (set from
   `prepared.sv_text.contains("__mt(")`, distinct from the single-gate `<wire>__t(`
   and the cone `<root>__cf(` surfaces); `summarize_coverage` lights the fact on
   Verilator + Yosys acceptance, and `compute_coverage_gaps` early-returns after
   the one fact. `MatrixReport.multi_output_task_gate` records the run. Banked
   downstream-clean at `anvil-multi-output-task-gate-r1` (3 scenarios, 12
   modules, 6 emitting a multi-output task, `coverage_gaps = []`, `12/0` Verilator
   + both Yosys modes + Icarus compile). Default
   `multi_output_task_emit_prob = 0.0` emission stays byte-identical.
4. **The IR is optimized for structural legitimacy more than semantic
   richness today**
   That matches the project doctrine: whole-module intended behavior is
   usually arbitrary. The missing work is therefore not "add a
   bundled spec/oracle layer", but "add more legal, synthesizable,
   interaction-rich motifs, composition surfaces, and explicit
   expected-facts manifests where a particular artifact family needs
   them".

Taken literally against the user's `rtl_const_expr` / `rtl_frontend`
style request, the repo is now ready for the first delivered slices of
those artifact families. Phase 7 provides the oracle-backed
const-expression micro-design lane, Phase 8 provides the source-level
frontend/elaboration accept lane, and Phase 9 exposes all three lanes
through `--artifact <dut|microdesign|frontend>`. The immediate
five-tree post-phase follow-up batch is now exhausted to its current
proof/tool boundaries: combinational, sequential, memory, and hierarchy
identity are either landed or explicitly bounded, and the signoff
surface has richer CDC, Verilator JSON frontend parity, and Icarus
compile acceptance. Future work is not "create those lanes" anymore;
it must open new task-tree leaves for deeper signoff sweeps, broader
source-language constructs, or new proof domains.

## Module map

```
src/
├── main.rs           CLI entry point. Parses `Cli`, loads/merges
│                     `Config`, validates it, runs `Generator`, and
│                     writes stdout or per-file output with
│                     `manifest.json`. The shared stdout writer flushes
│                     artifacts and reports. A closed pipe ends output
│                     successfully. The directory-output manifest is
│                     written by `manifest::write_streamed_manifest`
│                     element-by-element (generate → emit `.sv` → build
│                     one metadata Value → stream → drop), so peak
│                     metadata memory is O(1) in `--count` rather than
│                     O(`--count`) (`WORKLOAD-MEMORY-SAFETY.2`).
│                     Artifact errors close the completed manifest
│                     records before propagating. CLI covers structure,
│                     sequential motifs, comb-mux / priority-encoder /
│                     coefficient / constant-shift / const-comparand
│                     motifs, construction strategy, factorization,
│                     tracing, metrics, and the opt-in `--introspect`
│                     agent-introspection dump (`AGENT-INTROSPECTION-MCP.3`,
│                     `src/introspect/`; single-artifact stdout only,
│                     default-off ⇒ byte-identical). Tracing:
│                     `init_tracing` wires a deterministic subscriber
│                     from `--trace <level>` + `--trace-file`;
│                     `TraceLevel` maps `low=INFO`, `medium=DEBUG`,
│                     `high/debug=TRACE`, with `debug` additionally
│                     enabling `trace_verbose!`.
│                     `BUG-HUNT-ORCHESTRATION.2d` adds ANVIL's **first
│                     subcommand**: an optional `#[command(subcommand)]
│                     command: Option<Commands>` on `Cli` (so `anvil --seed N
│                     …` parses with `command == None` ⇒ the existing generate
│                     flow runs unchanged ⇒ byte-identical default), the
│                     `Commands::Hunt(HuntCommand)` variant, and `main` dispatches
│                     it before the lane/DUT path (`run_hunt_command` →
│                     `build_hunt_request` → `anvil::hunt::run`, printing the
│                     `HuntReport` JSON to stdout). `HuntCommand` is the CLI
│                     projection of `HuntRequest` (`--seed`/`--seeds`/`--config`/
│                     `--tools`/`--yosys-mode`/`--no-minimize`/`--budget`/
│                     `--diff-sim`/`--out`); `--out` ⇒ `bundle_root` (the on-disk
│                     reproducer bundle the MCP path omits). `AcceptanceTool`
│                     gained `clap::ValueEnum` so `--tools verilator,yosys`
│                     parses. 5 cargo-portable proofs (flat-default-no-subcommand
│                     byte-identical guard, full-flag parse, defaults, zero-seeds
│                     rejected, arg→request mapping).
│                     `plan-target <REQUEST_JSON>` decodes a typed target
│                     and prints the shared planner's report and exact RTL.
│                     `tests/cli_stdout.rs` checks the CLI's observed result,
│                     incompatible motif diagnostic, and byte-exact replay
│                     via `--config` and `--seed`.
│
├── lib.rs            Public surface: re-exports Config, Generator, Module.
│                     Also exposes the `metrics` and `manifest` modules. Trace
│                     infrastructure: static TRACE_DEBUG: AtomicBool,
│                     set_trace_debug(bool), trace_debug_enabled(),
│                     and the `trace_verbose!` macro (exported) which
│                     gates tracing::trace! calls behind the debug
│                     flag so --trace debug is strictly more verbose
│                     than --trace high.
│
├── metrics.rs        Post-hoc structural metrics. `compute(&Module) →
│                     Metrics` plus `compute_design(&Design) →
│                     DesignMetrics` covering size, per-kind gate counts,
│                     constant distributions, mux/concat shape,
│                     fanout stats, flop distribution, AST-instance
│                     saturation, operand-arity distribution,
│                     combinational-depth histograms, factorization
│                     counters (`fold_identities_applied`,
│                     `peephole_rewrites_applied`,
│                     `flatten_associative_applied`,
│                     `nodes_compacted`), per-knob roll counters,
│                     block-build counters, and MOTIF PRESENCE
│                     (`num_fsms`, `num_mealy_fsms`, `num_memories`,
│                     `num_packed_aggregate_groups`,
│                     `num_array_packed_aggregate_groups`, schema 1.29,
│                     `SEMANTIC-INTROSPECTION-EXPANSION.16`). Those five
│                     and the `DesignMetrics` `num_*_modules` family read
│                     presence through ONE private helper, `motif_counts`
│                     — `compute` copies its counts, `compute_design`
│                     tests them for non-zero — so the two levels cannot
│                     fork; they are two facts (how many in this module
│                     vs how many modules carry one), not two copies, and
│                     `motif_counts_agree_with_design_module_counts_for_*`
│                     holds the join on all five legs.
│                     STATIC-FOLD COUNTERS
│                     (`num_statically_folded_case_mux_blocks`,
│                     `num_statically_folded_casez_mux_blocks`,
│                     `num_statically_folded_for_fold_blocks`, schema 1.31,
│                     `UNUSED-BITS-OF-SIGNAL.4a2`) are the emitter-resolved
│                     half of the three block-build counters: derived
│                     POST-HOC over the resulting IR, because a decision
│                     operand can become constant AFTER every builder has
│                     finished. The predicate is not restated here — it is
│                     `emit::sv::resolve_static_structured_gate`, the same
│                     function `render_static_structured_gate` renders
│                     from, so a counter and a renderer that disagree is
│                     not representable; `static_fold_counter_agrees_with_
│                     the_emitted_text` additionally holds the count
│                     against `to_sv`'s characters gate for gate.
│                     `nested_associative_
│                     operand_count` now counts only same-op nested
│                     slots that remain flattenable under the current
│                     duplicate policy, so preserved Add/Mul duplicate
│                     cases no longer read as missed flattening.
│                     Design metrics cover hierarchy composition
│                     directly: library coverage, unused-library
│                     fraction, instance reuse, top interface shape,
│                     control fanout, weighted child load/complexity,
│                     per-definition instantiation histograms, and
│                     parent-output helper routes through parent-local
│                     flops, plus stateful parent-port-composed
│                     parent-output support.
│                     Serde-serializable; embedded in `manifest.json`
│                     and printed with the `--metrics` flag.
│
├── manifest.rs       Streaming `manifest.json` writer
│                     (`WORKLOAD-MEMORY-SAFETY.2`).
│                     `write_streamed_manifest(w, scalars, array_key,
│                     elements)` writes a top-level
│                     `{ <scalars…>, "<array_key>": [ … ] }` object,
│                     streaming the array element-by-element so only one
│                     element Value is live at a time (peak metadata
│                     memory O(1) in artifact count). Byte-identical to
│                     the previous accumulate-then-`to_string_pretty`
│                     path: the surrounding framing is derived from serde
│                     via a placeholder split and each element is
│                     serde-pretty-printed then re-indented by its base
│                     depth. `streamed_matches_reference` proves the
│                     byte-identity against serde itself.
│
├── paths.rs          The single resolver for where ANVIL writes its own
│                     working data (`VOLUME-DATA-LOCALITY.2`).
│                     `sandbox_root()` resolves `$ANVIL_SANDBOX_ROOT` →
│                     `<marker-walked project root>/.cache/anvil-sandbox`
│                     → `<CWD>/.cache/anvil-sandbox`, and **never** the OS
│                     temp dir (a different filesystem volume whenever the
│                     checkout lives on a mounted disk, and silently
│                     purged). `find_project_root` walks ancestors for a
│                     `.git` / `Cargo.toml` marker, nearest wins. Consumed
│                     by `ValidateOptions::default()` (so `validate` /
│                     `minimize` / `hunt` / `divergence`, CLI **and** MCP,
│                     all inherit it). `process_scratch(label)`
│                     (`CI-GATE-HEALTH.10`) is the second, per-PROCESS
│                     resolver: `<sandbox_root>/<label>-p<pid>`, computed
│                     and never created; `process_scoped(label)`
│                     (`.12`) is the same rule as a **name** rather than a
│                     path, for the callers that already hold a
│                     caller-fixed root (decision `0004`) and so must not
│                     be handed a different one. The two are one function —
│                     `process_scratch(l) == sandbox_root().join(
│                     process_scoped(l))` — so the pid is spelled once.
│                     It exists because the root is one
│                     directory per CHECKOUT, so a fixture joining a fixed
│                     name onto it is unique among tests and shared among
│                     processes — safe under libtest's threads, a data race
│                     across two `cargo test` runs. Every test fixture under
│                     the root goes through it (`hunt`, `downstream`,
│                     `divergence`, `diff_sim`, `mcp`, this module's own
│                     `scratch`, the env-gated bisim dump in `ir/compact.rs`,
│                     and the `slang` / `sv2v` e2e tests), which is why it is
│                     `pub`: an integration test sees only the public API.
│                     **A process leaves its directories behind, and that is
│                     an ACCEPTED property** (`CI-GATE-HEALTH.13`): the entry
│                     sweep is scoped to the directory a caller is about to
│                     use, so nothing removes a previous process's. Measured
│                     with the two units kept apart — **14** per `cargo test`
│                     process, **14 → 28** across two runs at two pids, and
│                     **0 bytes**, every directory empty. Unbounded in inode
│                     count, zero in size, and inert because correctness never
│                     depends on a leftover being gone. Sweeping on exit was
│                     refused on cost (**19** test functions would each hold a
│                     guard for zero bytes) and a reaper on correctness (pid
│                     liveness is an OS query and a pid is reused, so a reaper
│                     can delete a *live* process's directory — `.10`'s class).
│                     `rm -rf .cache/anvil-sandbox` is always safe, for the
│                     same reason the leftovers are inert.
│                     Portability constraint: ANVIL is
│                     distributed (release binaries + composite Action), so
│                     an external user has no ANVIL checkout — hence the
│                     runtime marker-walk with a CWD fallback rather than a
│                     baked-in repo path.
│
├── mem_guard.rs      Opt-in internal RAM/RSS self-governor
│                     (`WORKLOAD-MEMORY-SAFETY.4`). Pure decision
│                     `evaluate(&MemLimits, &MemSample) → Option<AbortReason>`
│                     (RSS before host-%; disabled/`None` never trips)
│                     + best-effort dep-free OS reads mirroring
│                     `scripts/ram_guard.sh`: `read_process_rss_mb`
│                     (Linux `/proc/self/status` VmRSS; macOS `ps`) and
│                     `read_host_used_pct` (Linux `/proc/meminfo`; macOS
│                     `memory_pressure`). `MemGuard::from_config` (or
│                     `from_limits`, used by `downstream::validate`,
│                     `AGENT-INTROSPECTION-MCP.5.2`) / `check()`
│                     short-circuits to `None` when both knobs are off, so
│                     the default `--out` loop is byte-identical and draws
│                     RNG identically. `main.rs` checks it BETWEEN units in
│                     the streaming closures (decline-to-start-more, never
│                     mid-cone) and exits `99` with a seed+knobs message on a
│                     trip. Process-safety governor, not a generation knob:
│                     never alters emitted RTL.
│
├── config.rs         Config struct (knobs), Default impl, validate(),
│                     CLI Overrides struct, ConfigError taxonomy.
│                     `constant_literal_radix` selects hex or binary for the
│                     sized constant renderer and defaults to hex.
│                     KNOB-ERGONOMICS-AND-PRESETS.2b.1 (decision 0021):
│                     Overrides gains 16 promoted-knob fields (the
│                     emit_prob family, aggregate/memory/fsm/multi_clock
│                     probs, cdc stages, and the 4 dedup/identity bools)
│                     so they are now CLI-settable; a `Preset` struct +
│                     `presets()` registry (4 curated presets, single
│                     source of truth) + `preset_overrides`/`preset_names`;
│                     and the one shared `resolve_config(base, profile,
│                     overrides, seed)` resolver (default|--config ->
│                     --profile -> explicit -> seed -> validate) used by
│                     the CLI (and the MCP surface in .2b.2). New
│                     ConfigError::UnknownProfile.
│                     The knob catalog supplies defaults for fields
│                     elided from the compact config object. Its
│                     `cli_option` names the actual CLI flag, including
│                     `--steer` and `--child-instances-per-depth`.
│                     EMIT-SURFACE-INTERACTION-GATE.2 (decision 0032):
│                     two pub consts STRUCTURED_EMISSION_MAX_PROB (0.25)
│                     + STRUCTURED_EMISSION_MAX_SELECTOR_PROB (0.35), and
│                     the `structured-emission-max` preset re-pointed at
│                     them — .2 set all EIGHT non-version-gated
│                     *_emit_prob knobs (was 4) plus comb/case/casez_mux_
│                     prob, and it NOW SETS NINE: nested_generate_loop_
│                     emit_prob joined at STRUCTURED-EMISSION-EXPANSION-
│                     2.1b.1, so the group is TEN and the preset raises
│                     the nine non-version-gated members of it. Derive
│                     it rather than reading a count here — python3
│                     scripts/reverify_knob_presets.py diffs the two
│                     dumps (REVERIFY-EXECUTABILITY.12).
│                     NOT 1.0: the projections are mutually
│                     exclusive and run in a fixed order, so at 1.0 the
│                     first pass claims every gate and five surfaces emit
│                     nothing — re-measured over NINE at `.1b.4`, still
│                     3 of 9 emit, so it is now SIX that are silenced. New anti-drift test derives the required
│                     knob set from knob_catalog()'s structured_emission
│                     group minus the version-gated soft_union_slice_prob,
│                     so a tenth surface cannot silently omit itself.
│                     STRUCTURED-EMISSION-EXPANSION-2.3 promotes that
│                     derivation to ONE pub helper —
│                     non_version_gated_emit_surfaces() -> Vec<String>,
│                     beside pub const VERSION_GATED_EMIT_SURFACE — and
│                     points all four consumers at it (the two config
│                     tests, tool_matrix's interaction-gate shaping
│                     proof, tests/pipeline.rs's per-surface
│                     measurability test). It panics if the group stops
│                     containing the version-gated name, so a rename
│                     cannot turn the subtraction into a silent no-op.
│                     Three of those consumers still wrote the knob list
│                     out BY HAND and all three still listed EIGHT after
│                     .1b.5 raised the count to NINE, so the ninth
│                     surface was asserted by none of them.
│                     COVERAGE-STEERED-GENERATION.2a (decision 0023):
│                     SteeringConfig type (per_knob/per_category
│                     BTreeMaps of emphasis weights + weight()/
│                     effective_prob()/is_empty()/validate()), added to
│                     Config as `steering` (the only skip_serializing_if
│                     field ⇒ empty block omitted ⇒ --dump-config/
│                     --introspect byte-identical when unset). New
│                     ConfigError::SteeringWeight (finite, >= 0.0).
│                     .2c.1 adds SteeringConfig::set_weight (classifies a
│                     --steer key as a knob name → per_knob or a category →
│                     per_category, else ConfigError::UnknownSteerKey;
│                     reuses the KnobId taxonomy — one classifier), makes
│                     validate() pub, adds Overrides.steer (the repeatable
│                     --steer pairs), and applies preset-then-explicit steer
│                     in resolve_config before validate (explicit wins).
│                     ConstructionStrategy enum (clap::ValueEnum +
│                     serde): Sequential, Shuffled, Interleaved
│                     (default). GraphFirst variant retained as a
│                     silent alias for Interleaved — the original
│                     speculative pool-growth strategy was retired
│                     for producing Rule 18 violations.
│                     IdentityMode enum (`Relaxed`, `NodeId`) plus
│                     FactorizationLevel (derives PartialOrd/Ord):
│                     None, Cse, OperandUnique, Commutative,
│                     Associative, ConstantFold, Peephole, EGraph
│                     (default request). effective() now keeps the
│                     bounded live `e-graph` fragment under
│                     `identity_mode = node-id` instead of clamping
│                     everything above `Peephole` downward.
│                     Fine-grained knobs:
│                     max_ast_instances, mux_arm_duplication_rate,
│                     operand_duplication_rate, identity_mode,
│                     factorization_level.
│                     SvVersion enum (clap::ValueEnum + serde, derives
│                     PartialOrd/Ord; bare-year value spelling
│                     "2012"/"2017"/"2023"): the opt-in --sv-version
│                     emission-target capability gate (sv_version knob,
│                     #[serde(default)] = Sv2012 floor). permits() is the
│                     down-gating capability bound; ieee_standard() →
│                     "1800-20xx" for the per-version downstream axis
│                     (SV-VERSION-TARGETING.2b, decision 0009). The first
│                     up-opt (.3b.2a, decision 0010) adds the default-off
│                     `soft_union_slice_prob` knob (serde-only, validated
│                     0.0..=1.0): when > 0.0 AND sv_version permits 2023,
│                     proper low-bits Slice gates render as an internal
│                     `union soft` overlay (see `ir/soft_union.rs`).
│
├── ir/intern.rs      IR-TYPES-DECOMPOSITION.3 — the CANONICALIZATION
│                     ENGINE, split out of `ir/types.rs` because it answers
│                     "is this node the same expression as one I already
│                     have?", not "what is a circuit?". Five functions, moved
│                     VERBATIM (byte-identical lines, proven by a whole-file
│                     line census: zero original non-blank lines lost, and
│                     the only additions are the module doc + one `use`):
│                     `intern_gate` (structural interning + commutative
│                     operand normalization), `intern_constant`,
│                     `fold_constants`, `flatten_associative` (same-op
│                     splicing, AND/OR dedup, XOR pair cancellation) and
│                     `apply_peephole` (the rewriter: constant comparison,
│                     mux-const selector collapse, full-width slice and
│                     single-operand concat identities, double-NOT, NOT/EQ
│                     inversions, width-modular all-const evaluation).
│                     Constant right shifts respect the unsigned literal
│                     payload width. A left shift that could set a bit
│                     above bit 127 stays in the RTL. The interval and
│                     exhaustive cone proofs stop at wide values.
│                     Interning and settled-graph aggregation share
│                     checked arithmetic for wide constant payloads.
│                     Mask, comparison, and reduction rules distinguish
│                     the payload maximum from a full-width all-ones value.
│                     An inherent `impl Module` in a sibling module is legal
│                     in the defining crate, so NO call site changed and NO
│                     field visibility widened — `gate_instances` and
│                     `const_instances` were already `pub(crate)`. Blast
│                     radius was exactly `src/ir/` (3 files). The 37 engine
│                     tests moved with it and `fold_fixture` moved with them;
│                     `port`/`comb_child`/`seq_child` STAYED, because the
│                     fixture usage was measured per side and no fixture is
│                     needed by both — so nothing was duplicated
│                     (`feedback_full_factorization`).
│
│                     IR-TYPES-DECOMPOSITION.4 re-measured what was left in
│                     `ir/types.rs` after this move and CLOSED the tree:
│                     1,473 lines (from 4,069), every region answering "what
│                     is a <thing>?" — Module 29.7 %, nodes 24.6 %, tests
│                     12.1 %, `impl Module` accessors 11.2 %, blocks 10.3 %,
│                     ports/params/aggregates/domains 9.3 %, Design 0.3 %.
│                     The candidate third split (`.1`'s "~649 lines of
│                     port/clock-domain predicates") measured 302 lines, and
│                     its `impl Module` half is 16 small accessors over a
│                     struct declared 170 lines above them — a line-count
│                     boundary, not an ownership one. Net across three moves:
│                     4,069 -> 1,473, two single-purpose modules, ZERO call
│                     sites changed. `ir/compact.rs` (5,453 lines) is now the
│                     largest file under `src/ir/` and is UNMEASURED — noted,
│                     not folded in, since that would be splitting by size.
│
├── ir/knob_id.rs     IR-TYPES-DECOMPOSITION.2 — the STEERING TAXONOMY,
│                     split out of `ir/types.rs` because it answers "what
│                     can be steered, and in which coverage family?", not
│                     "what is a module?". Verified severable in BOTH
│                     directions before the move: nothing in the data model
│                     referenced `KnobId`, and the block referenced nothing
│                     from the data model.
│                     Since COVERAGE-STEERED-GENERATION.6 the file holds ONE
│                     hand-maintained list — the `knob_ids!` macro table, one
│                     row per `gen_bool(cfg.<prob>)` site in the shape
│                     `Variant => "wire name", "category";`. `enum KnobId`,
│                     `all()`, `name()` and `category()` all EXPAND from that
│                     table, so a new knob is one row and the four cannot
│                     disagree; `category_of_name()` is the one inversion of
│                     `name()`, written by hand beside them. That collapsed
│                     five parallel 38-entry tables into one and retired
│                     `.4b.1`'s exhaustive private `index()` + its
│                     `all_is_complete_and_ordered` ordering test, whose known
│                     residual gap (a TAIL truncation of `all()` was not
│                     caught) stopped existing with the list — rung R1 of
│                     decision 0033: retire a shadow, do not gate it forever.
│                     One test remains, on what a table row can still get
│                     wrong: names unique, name/category namespaces disjoint,
│                     `category_of_name` round-trips.
│                     `scripts/check_enumeration_parity.sh` parses the table's
│                     third column from here as the authoritative `--steer`
│                     taxonomy — that the check previously had to name
│                     `types.rs` was the evidence for the split, and its
│                     repoint to the table landed in `.6`'s own commit.
│                     Re-exported by `crate::ir`, so every
│                     `crate::ir::KnobId` path is unchanged.
│
├── ir/knob_roll.rs   COVERAGE-STEERED-GENERATION.3b (decision 0034) — the
│                     crate's SINGLE knob-roll primitive, and the module
│                     that makes "single" structural. Holds
│                     `KnobRollCounters` (moved here from `ir/types.rs`,
│                     re-exported so `Module.knob_rolls` and every
│                     `crate::ir::KnobRollCounters` path are unchanged) plus
│                     `roll_knob_into(&mut KnobRollCounters,
│                     &SteeringConfig, &mut impl Rng, KnobId, f64) -> bool`:
│                     one `SteeringConfig::effective_prob` multiply, one
│                     `gen_bool` draw, one telemetry write.
│                     `KnobRollCounters::record` is **private to this
│                     module**, so a second (unsteered) roll primitive is a
│                     COMPILE ERROR — repair rung R2, negative-controlled
│                     both ways at `.3b` (`error[E0624]: method 'record' is
│                     private`). Before `.3b` the primitive was a
│                     module-private `fn` in `gen/cone.rs`, invisible to
│                     `gen/hierarchy.rs`, which had forked seven unsteered
│                     copies — leaving 6 of 22 KnobIds and the whole
│                     documented `hierarchy` steering category silently
│                     inert for two months. Reached crate-wide through the
│                     `Generator::roll_knob(&mut self, m, knob, prob)` shim
│                     in `gen/mod.rs`.
│
├── ir/soft_union.rs  SV-VERSION-TARGETING.3b.2a first up-opt. Gen-time
│                     `annotate_soft_union_slices(m, rng, prob)` pass
│                     (rolled at the `gen/mod.rs` call site like
│                     `aggregate_prob`; param-env modules skipped) marks
│                     proper low-bits `GateOp::Slice{lo:0}` gates (over a
│                     non-constant, strictly-wider source) into the new
│                     emitter-surface `Module.soft_union_slice_gates`
│                     (BTreeSet<NodeId>, not hashed into identity). The
│                     emitter (`emit/sv.rs::soft_union_slice_overlay`)
│                     realizes the IEEE-1800-2023 `union soft` overlay
│                     (`u.w = src; gate = u.n`) ONLY under
│                     `SvVersion::permits(Sv2023)`; below 2023 it
│                     down-gates to the plain `src[hi:0]`. Behaviour-
│                     preserving (LSB-aligned members), default-off
│                     byte-identical (snapshots 6/6). Banked Verilator
│                     `--language 1800-2023` clean
│                     (`tests/sv_version_downstream.rs`); Yosys/Icarus
│                     reject the syntax → recorded no-op.
│
├── ir/function_emit.rs  STRUCTURED-EMISSION-EXPANSION.2b.1 — the first
│                     richer-structured emit surface (decision 0012).
│                     Gen-time `annotate_function_emit_gates(m, rng, prob)`
│                     pass (rolled at the `gen/mod.rs` call site like
│                     `soft_union`, after it; param-env modules skipped)
│                     marks *computational* `Node::Gate`s — not structured
│                     (CaseMux/CasezMux/ForFold), **not `Slice`**, ≥1
│                     operand, not already `union soft`-marked — into the
│                     new emitter-surface `Module.function_emit_gates`
│                     (BTreeSet<NodeId>, not hashed into identity, disjoint
│                     from `soft_union_slice_gates`). The emitter
│                     (`emit/sv.rs::function_emit_gate` +
│                     `render_gate_function_decl`/`_body`/`_call`) renders
│                     each marked gate as a behaviour-preserving
│                     `function automatic logic[W-1:0] <wire>__f(positional
│                     params)` decl + a `assign <wire> = <wire>__f(...)`
│                     call. Default-off (`function_emit_prob == 0.0`)
│                     byte-identical (snapshots 6/6). `Slice` excluded
│                     because a bit-select uses only a sub-range of its
│                     operand (a full-width param trips `-Wall
│                     UNUSEDSIGNAL`); still emitted inline (nothing
│                     retired), slice-aware projection = follow-up. Forced
│                     `function_emit_prob=1.0` sweep clean across Verilator
│                     `--lint-only` + Yosys both modes + Icarus
│                     (`anvil-fe-r2/`). Repo-owned gate + coverage
│                     fact = `.2b.2`.
│
├── ir/generate_loop.rs  STRUCTURED-EMISSION-EXPANSION.4b.1 — the second
│                     richer-structured emit surface (decision 0013).
│                     Gen-time `annotate_generate_loop_gates(m, rng, prob)`
│                     pass (rolled at the `gen/mod.rs` call site like
│                     `function_emit`, after it; param-env modules skipped)
│                     marks `{N{x}}` replication `Node::Gate`s — a
│                     `GateOp::Concat` of ≥2 operands all the same `NodeId`,
│                     any lane width LW≥1 (⇒ result width == N*LW), not
│                     already function-emit-marked (nor `union soft`-marked) —
│                     into the new emitter-surface `Module.generate_loop_gates`
│                     (BTreeSet<NodeId>, not hashed into identity, disjoint
│                     from `function_emit_gates`). The emitter
│                     (`emit/sv.rs::generate_loop_gate` +
│                     `render_generate_loop_block`) renders each marked gate
│                     as a behaviour-preserving single-level `genvar
│                     <wire>__gi; generate for (gi=0; gi<N; gi=gi+1) begin :
│                     <wire>__gen <body>; end endgenerate` (body
│                     `<wire>[gi] = <x>` for LW==1, `<wire>[gi*LW +: LW] =
│                     <x>` for LW>1) and suppresses the inline
│                     `assign <wire> = {N{x}};`.
│                     The unrolled loop is byte-equivalent to the inline
│                     replication. Default-off (`generate_loop_emit_prob ==
│                     0.0`) byte-identical (snapshots 6/6). Wider-lane
│                     part-select now ships (`.8b`, decision 0015): LW==1
│                     stays the byte-identical `[gi]` body, LW>1 emits the
│                     `[gi*LW +: LW]` part-select — nothing retired. Forced
│                     `generate_loop_emit_prob=1.0`
│                     sweep clean across Verilator `--lint-only` (+`-Wall`
│                     Δ=0 vs OFF) + Yosys both modes + Icarus
│                     (`anvil-gl-r1/`). Repo-owned gate + coverage fact
│                     = `.4b.2`.
│
├── ir/task_emit.rs  STRUCTURED-EMISSION-EXPANSION.6b.1 — the third
│                     richer-structured emit surface (decision 0014).
│                     Gen-time `annotate_task_emit_gates(m, rng, prob)`
│                     pass (rolled at the `gen/mod.rs` call site like
│                     `function_emit`/`generate_loop`, after both;
│                     param-env modules skipped) marks combinational
│                     `Node::Gate`s — the same candidate set as
│                     `function_emit` (non-structured, non-`Slice`, ≥1
│                     operand) that is not already marked for the
│                     `function_emit` / `generate_loop` / `soft_union`
│                     projections — into the new emitter-surface
│                     `Module.task_emit_gates` (BTreeSet<NodeId>, not hashed
│                     into identity, disjoint from the sibling gate sets).
│                     The emitter (`emit/sv.rs::task_emit_gate` +
│                     `render_gate_task_decl` + `render_gate_task_call`,
│                     reusing `render_gate_function_body` for the body)
│                     renders each marked gate as a behaviour-preserving
│                     combinational `task automatic <wire>__t(output logic
│                     [W-1:0] o, input ...); o = <op over params>; endtask`
│                     + `logic [W-1:0] <wire>__tv; always_comb
│                     <wire>__t(<wire>__tv, <refs>);` and rewrites the gate's
│                     assign to the passthrough `assign <wire> =
│                     <wire>__tv;`. The decision 0012 single-gate
│                     `function automatic` parallel, but a *procedural* task
│                     called from `always_comb`. Default-off
│                     (`task_emit_prob == 0.0`) byte-identical (snapshots
│                     6/6). Forced `task_emit_prob=1.0` sweep clean across
│                     Verilator `--lint-only` (+`-Wall` Δ=0 vs OFF) + Yosys
│                     both modes + Icarus (`anvil-te-r1/`). Metric +
│                     repo-owned gate + coverage fact = `.6b.2`.
│
├── ir/cone_function_emit.rs  STRUCTURED-EMISSION-EXPANSION.10b.1 — the
│                     fifth richer-structured emit surface (decision 0016).
│                     Gen-time `annotate_cone_function_gates(m, rng, prob)`
│                     pass (rolled at the `gen/mod.rs` call site LAST, after
│                     all four sibling projections; param-env modules
│                     skipped) walks combinational cones: a root `Node::Gate`
│                     (admissible — non-structured, non-`Slice`, ≥1 operand,
│                     not sibling-marked) absorbs its **single-use** interior
│                     gates (use-count == 1 across all module consumers —
│                     gate operands + drives + flop d/mux + instance inputs +
│                     (EMIT-SURFACE-INTERACTION-GATE.4) memory
│                     we/waddr/wdata/raddr + fsm sel — so suppressing each is
│                     provably safe; `compute_use_counts` carries a table of
│                     EVERY NodeId-bearing Module field, because this is the
│                     one pass whose correctness is an exhaustive-enumeration
│                     property: an over-count is conservative, an under-count
│                     deletes a declaration a live consumer still names. The
│                     two block rows were missing until .4 — unreachable only
│                     because build_memory_leaf/build_fsm_block make gate-free
│                     modules, an accident of shape rather than an invariant;
│                     adding them is byte-identical, proven by a 30-module
│                     pre/post corpus diff), needing ≥1
│                     interior, into the new emitter-surface
│                     `Module.cone_function_gates` (BTreeMap<NodeId,
│                     Vec<NodeId>> root→topo-ordered interiors, not hashed
│                     into identity, disjoint from the sibling gate sets).
│                     The emitter (`emit/sv.rs::render_cone_function_decl` +
│                     `render_cone_function_call` + `render_cone_gate_expr` +
│                     `cone_function_params`/`cone_operand_ref`) renders each
│                     cone as one behaviour-preserving `function automatic
│                     <root>__cf(<boundary-leaf params>)` with one
│                     function-local per interior gate (topo order, constants
│                     folded inline) returning the root, rewrites the root's
│                     assign to a call, and **suppresses each interior gate's
│                     module wire AND inline assign** (it lives only as a
│                     function-local). Deepens the decision 0012 single-gate
│                     `function_emit` to a whole cone (multi-statement body +
│                     function-local decls); its OWN `cone_function_emit_prob`
│                     knob so the single-gate surface stays byte-identical
│                     (nothing retired). Default-off
│                     (`cone_function_emit_prob == 0.0`) byte-identical
│                     (snapshots 6/6). Forced `cone_function_emit_prob=1.0`
│                     sweep: 18 cone functions / 8 seeds clean across
│                     Verilator `--lint-only` (+`-Wall` Δ=0 vs OFF) + Yosys
│                     both modes + Icarus (`anvil-cf-sweep/`). Metric +
│                     repo-owned gate + coverage fact = `.10b.2`.
│
├── ir/multi_output_task_emit.rs  STRUCTURED-EMISSION-EXPANSION.12b.1 (pair) +
│                     .13b (wider k>2 groups) — the sixth richer-structured emit
│                     surface (decision 0025).
│                     Gen-time `annotate_multi_output_task_groups(m, rng, prob)`
│                     pass (rolled at the `gen/mod.rs` call site AFTER the four
│                     single-gate projections, BEFORE cone_function; param-env
│                     modules skipped) groups a co-supported **k >= 2** set of
│                     admissible combinational gates (the same candidate set as
│                     `task_emit`, not sibling-marked): scanning ascending
│                     `NodeId`, one `gen_bool(prob)` roll per ungrouped leader,
│                     then greedily admitting every ungrouped higher-`NodeId`
│                     candidate that (a) **connected-co-supports** the group —
│                     shares a **non-constant** direct operand with at least one
│                     current member (`connected_co_support`) — and (b) is
│                     mutually fan-in-independent with **every** current member
│                     (`independent_of_all` over the `in_fanin` bounded backward
│                     DFS — else the shared `always_comb` task call would close a
│                     combinational cycle), up to
│                     `MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`. A group forms iff
│                     `>= 1` partner is admitted (so `k=2` is the exact subset).
│                     The group lands in the new
│                     emitter-surface `Module.multi_output_task_groups`
│                     (BTreeMap<NodeId, Vec<NodeId>> leader→partners, not hashed
│                     into identity, disjoint from the sibling gate sets). The
│                     emitter (`emit/sv.rs::render_multi_output_task_decl` +
│                     `render_multi_output_task_call` +
│                     `multi_output_task_params`, reusing `render_cone_gate_expr`
│                     with an empty interior-set for a deduplicated body) renders
│                     each group as one behaviour-preserving multi-output
│                     `task automatic <leader>__mt(output ... o0, o1, input ...
│                     a0, ...); o0 = ...; o1 = ...; endtask` + per-member
│                     `logic <m>__mtv;` + one `always_comb <leader>__mt(...)`
│                     call, and rewrites each member's assign to the passthrough
│                     `assign <m> = <m>__mtv;` (members KEEP their module wires —
│                     co-equal roots, not absorbed, so no use-count rule).
│                     `cone_function_emit::sibling_marked` extended to exclude
│                     members. Generalizes the decision 0014 single-gate task to
│                     a co-supported group with its own `multi_output_task_emit_prob`
│                     knob + `--multi-output-task-emit-prob` flag so the
│                     single-gate surface stays byte-identical (nothing retired).
│                     Default-off (`multi_output_task_emit_prob == 0.0`)
│                     byte-identical (snapshots 6/6). Forced
│                     `multi_output_task_emit_prob=1.0` sweep: __mt fires on
│                     4/5 seeds, clean across Verilator `--lint-only` (+`-Wall`
│                     Δ=0 vs OFF, 2012/2017/2023) + Yosys both modes + Icarus,
│                     and exhaustively sim-equiv to the inline reference
│                     (`anvil-mo-sweep/`). Metric + repo-owned gate +
│                     coverage fact = `.12b.2`.
│
├── ir/mux_if_emit.rs  STRUCTURED-EMISSION-EXPANSION.15b.1 — the seventh
│                     richer-structured emit surface (decision 0027).
│                     Gen-time `annotate_mux_if_gates(m, rng, prob)` pass
│                     (rolled at the `gen/mod.rs` call site AFTER
│                     cone_function; param-env modules skipped) marks 2:1
│                     `GateOp::Mux` gates (exactly three operands, a 1-bit
│                     selector) NOT already marked by any sibling projection —
│                     because it runs after six, `gate_qualifies` excludes the union
│                     of `function_emit_gates` / `generate_loop_gates` /
│                     `task_emit_gates` / `soft_union_slice_gates`, the
│                     multi-output-task members (`multi_output_task_groups` keys
│                     ∪ values) and the cone-function roots ∪ interiors
│                     (`cone_function_gates` keys ∪ flattened values); one
│                     `gen_bool(prob)` roll per candidate into the new
│                     emitter-surface `Module.mux_if_gates: BTreeSet<NodeId>`
│                     (not hashed into identity, disjoint from the siblings).
│                     The emitter (`emit/sv.rs`) renders each marked mux as a
│                     procedural `always_comb` block writing a `<wire>__cv`
│                     output var — `logic [W-1:0] <wire>__cv; always_comb begin
│                     if (<sel>) <wire>__cv = <a>; else <wire>__cv =
│                     (<sel>) ? (<a>) : (<b>); end` —
│                     and rewrites the gate's assign to the passthrough `assign
│                     <wire> = <wire>__cv;` (keeping `<wire>` a net; operand refs
│                     via the existing `node_ref`). The first
│                     procedural-conditional construct in the lane: the
│                     `if` branch forwards `a` for `1`. The `else` branch
│                     evaluates the same ternary as the inline rendering,
│                     preserving the mux result for `0`, `X` and `Z` (decision 0014
│                     single-gate-task output-var + passthrough mechanism, but a
│                     bare `always_comb if/else`). Its OWN `mux_if_emit_prob`
│                     knob + `--mux-if-emit-prob` flag so the shipped surfaces
│                     stay byte-identical (nothing retired). Default-off
│                     (`mux_if_emit_prob == 0.0`) byte-identical (snapshots 6/6;
│                     10 lib proofs). Forced `mux_if_emit_prob=1.0` sweep: every
│                     plain mux (121–195/seed) projects to a `__cv` block, clean
│                     across Verilator `-Wall` (Δ=0 vs OFF, 2012/2017/2023) +
│                     Yosys both modes + Icarus, and a comb-only ON-vs-OFF run
│                     is sim-equiv over 20000 vectors (`anvil-muxif-genproof.*`).
│                     Metric (`num_emitted_mux_if_blocks`, schema 1.14→1.15) +
│                     repo-owned `--mux-if-gate` + coverage fact = `.15b.2`.
│                     The same final-operand test governs emission and the
│                     count. A mux with three literals uses its inline ternary.
│
├── ir/case_mux_if_emit.rs  STRUCTURED-EMISSION-EXPANSION.17b.1 — the
│                     eighth richer-structured emit surface (decision 0028).
│                     Gen-time `annotate_case_mux_if_gates(m, rng, prob)` pass
│                     (rolled at the `gen/mod.rs` call site LAST, after mux_if;
│                     param-env modules skipped) marks **dynamic-selector**
│                     `GateOp::CaseMux` gates — `gate_qualifies` requires a
│                     `CaseMux` with `>= 1` arm whose selector (`operands[0]`)
│                     is NOT a `Node::Constant` (a constant selector is
│                     statically collapsed to a continuous assign by
│                     `render_static_structured_gate`, never an `always_comb`
│                     block) and not already marked by any sibling projection
│                     (vacuous — no other pass marks a `CaseMux` — but kept for
│                     robustness); one `gen_bool(prob)` roll per candidate into
│                     the new emitter-surface `Module.case_mux_if_gates:
│                     BTreeSet<NodeId>` (not hashed into identity). The emitter
│                     (`emit/sv.rs`) re-expresses each marked `CaseMux`'s
│                     `always_comb` body from the parallel `case (sel) … default`
│                     to a procedural `if`/`else if` **priority chain** (`if (sel
│                     == W'd0) g = arm_0; else if … else g = D'h0;`) — the labels
│                     `W'd{i}` are distinct constants, so the chain == the
│                     parallel match (behaviour-preserving), and the trailing
│                     `else` carries the former `default`. Unlike the seventh
│                     surface, a `CaseMux` is already an `always_comb`-written
│                     `logic` var, so there is NO `<wire>__cv` output-var +
│                     passthrough — only the block body swaps (the parallel
│                     `case`/`endcase` is suppressed for a marked gate). Its OWN
│                     `case_mux_if_emit_prob` knob + `--case-mux-if-emit-prob`
│                     flag (separate from `mux_if_emit_prob`; nothing retired).
│                     Default-off (`case_mux_if_emit_prob == 0.0`) byte-identical
│                     (snapshots 6/6; 9 lib proofs incl. the constant-selector
│                     exclusion + the end-to-end emit proof). Forced
│                     `case_mux_if_emit_prob=1.0` sweep (seed 2, comb-only,
│                     `case_mux_prob=0.9`): 7 `CaseMux` blocks → 7 priority chains
│                     (14 `else if`, 0 residual `case`), Verilator `-Wall` Δ=0 vs
│                     OFF (2012/2017/2023) + Yosys both modes + Icarus clean, and
│                     ON==OFF sim-equiv over 20000 vectors (`scratchpad/probe8/`).
│                     Metric (`num_emitted_case_mux_if_chains`, schema 1.15→1.16)
│                     = `.17b.2a`; repo-owned `tool_matrix --case-mux-if-gate`
│                     (`ScenarioSet::CaseMuxIfSweep` + `case_mux_prob`-biased
│                     `case_mux_if_focus_config` × 3 strategies + METRIC-KEYED
│                     `emitted_case_mux_if` [`num_emitted_case_mux_if_chains > 0`,
│                     no new text token] + `saw_case_mux_if_emit`) = `.17b.2b`,
│                     banked clean `anvil-case-mux-if-gate-r1` (3 scenarios /
│                     12 modules / 12 emitting a chain / 83 chains /
│                     `coverage_gaps = []` / 12/0 Verilator + both Yosys + Icarus).
│
├── ir/casez_mux_if_emit.rs  STRUCTURED-EMISSION-EXPANSION.19b.1 — the
│                     ninth richer-structured emit surface (decision 0029),
│                     the wildcard generalization of the eighth. Gen-time
│                     `annotate_casez_mux_if_gates(m, rng, prob)` pass (rolled
│                     at the `gen/mod.rs` call site LAST, after case_mux_if;
│                     param-env modules skipped) marks **dynamic-selector**
│                     `GateOp::CasezMux` gates — `gate_qualifies` requires a
│                     `CasezMux` with `>= 1` `(value, mask, data)` arm
│                     (`operands.len() >= 4`) whose selector (`operands[0]`) is
│                     NOT a `Node::Constant` and not already marked by any
│                     sibling projection (incl. `case_mux_if_gates`; vacuous but
│                     kept for robustness); one `gen_bool(prob)` roll per
│                     candidate into the new emitter-surface
│                     `Module.casez_mux_if_gates: BTreeSet<NodeId>` (not hashed
│                     into identity). The emitter (`emit/sv.rs`) decodes
│                     the first native `casez` match to a local ordinal in
│                     each marked gate's `always_comb` block (decision 0140).
│                     The `if`/`else if` chain compares distinct ordinals
│                     to select data, and the final `else` gives the original
│                     zero default. The native decoder preserves selector Z
│                     wildcard behavior. It stays plain when the chain uses
│                     an if qualifier. `--casez-mux-if-emit-prob` controls
│                     these annotations independently of the CaseMux knob.
│                     The default is zero and preserves native source. Metric
│                     (`Metrics::num_emitted_casez_mux_if_chains` = `len()`,
│                     introspection schema 1.16→1.17) = `.19b.2a` (done);
│                     repo-owned `tool_matrix --casez-mux-if-gate` (metric-keyed
│                     `ScenarioSet::CasezMuxIfSweep` + `casez_mux_if_focus_config`
│                     × 3 strategies, BOTH `comb_mux_prob` + `case_mux_prob` zeroed)
│                     = `.19b.2b` (done; banked clean
│                     `anvil-casez-mux-if-gate-r1`: 3 scenarios / 12 modules /
│                     12 emitting a chain / 108 chains / `coverage_gaps = []` /
│                     `saw_casez_mux_if_emit` / 12/0 Verilator + both Yosys +
│                     Icarus).
│
├── ir/nested_generate_loop.rs  STRUCTURED-EMISSION-EXPANSION-2.1b.1 — the
│                     TENTH richer-structured emit surface (decision 0105), and
│                     `generate_loop`'s own surface rendered one level deeper.
│                     Gen-time `annotate_nested_generate_loop_gates(m, steering,
│                     rng, prob)` pass (rolled at the `gen/mod.rs` call site LAST
│                     of the ten, after `casez_mux_if`; param-env modules
│                     skipped) marks `{K{x}}` replication `Node::Gate`s whose
│                     count `K` FACTORS as `A*B` with `A,B >= 2`, into
│                     `Module.nested_generate_loop_gates: BTreeSet<NodeId>` (not
│                     hashed into identity). The replication SHAPE is
│                     `generate_loop::gate_qualifies` — reused, now `pub(crate)`,
│                     never re-implemented — so the two surfaces cannot drift on
│                     what a replication is; this pass adds only
│                     `balanced_factors(k)` (largest divisor `a` with `a*a<=k`,
│                     `b=k/a`; `None` for `k<4` and every prime, which is exactly
│                     the set with no two-level rendering). The emitter
│                     (`emit/sv.rs::nested_generate_loop_gate` +
│                     `render_nested_generate_loop_block`, re-checking the pass's
│                     OWN predicate) renders `genvar <wire>__ngi; genvar
│                     <wire>__ngj; generate for (ngi<A) begin : <wire>__ngen for
│                     (ngj<B) begin : <wire>__ngen_inner <body>; end end
│                     endgenerate` — body `<wire>[ngi*B + ngj] = <x>` for LW==1
│                     and `<wire>[ngi*(B*LW) + ngj*LW +: LW] = <x>` for LW>1,
│                     following `generate_loop`'s own decision-0015 convention —
│                     and suppresses the inline `assign <wire> = {K{x}};`. Group
│                     `ngi*B + ngj` enumerates `[0,K)` exactly once ⇒
│                     byte-equivalent. Both loop passes can use composite
│                     replications, and the nested pass skips marks from the
│                     earlier single-level loop. Function and task projections
│                     can also claim these replications. The `nested_generate_loop_emit_prob` knob
│                     (default 0.0) + `--nested-generate-loop-emit-prob` flag +
│                     `KnobId::NestedGenerateLoopEmitProb` (category `emission`,
│                     which becomes TEN) + membership of `structured-emission-max`
│                     at `STRUCTURED_EMISSION_MAX_PROB` (0032's instruction; the
│                     max-min RECALIBRATION over nine surfaces RAN at
│                     `.1b.4` and 0.25 STANDS: 0.30 scores higher on both
│                     criteria but is not separable (paired t +1.85 / +2.07
│                     over 20 seeds, 4-5 seeds worse), and the criterion
│                     itself degenerated — the floor is pinned by this
│                     surface at every grid point because its isolated
│                     ceiling is 60.0 against 350.4 for the next smallest.
│                     Producer: scripts/structured_emission_max_calibration.py). Default-off byte-identical (snapshots 6/6; 13 lib
│                     proofs incl. the tiling proof that the loop covers
│                     `[0,K*LW)` exactly once for every factorable K<64 × LW<6,
│                     and the exclusion proof over all nine siblings + both
│                     multi-output and both cone-function roles). Measured at
│                     `.1b.1`, re-runnable via `scripts/reverify_0105.sh`:
│                     44 % of flat-lane replications qualify, 10/12 forced seeds
│                     emit a block, Verilator `-Wall` Δ=0 over 36 legs, Yosys
│                     cell counts identical 12/12, Icarus ON-vs-OFF 12/12 at
│                     20 000 vectors with a negative control that must fail.
│                     Metric (`num_emitted_nested_generate_loops` =
│                     `nested_generate_loop_gates.len()`, schema 1.29→1.30) +
│                     repo-owned `tool_matrix --nested-generate-loop-gate`
│                     (metric-keyed `saw_nested_generate_loop_emit`) landed at
│                     `.1b.2`, banked clean 12/12; book/USER_GUIDE prose + KM
│                     card = `.1b.3`.
├── ir/case_qualifier.rs  CAPABILITY-BREADTH-EXPANSION.4b.1 — the first
│                     **case-qualifier** surface (decision 0044), and the first
│                     per-gate emit annotation that is NOT one of the ten
│                     projections: it *decorates* a rendering rather than
│                     replacing one. `pub enum CaseQualifier { Unique, Priority }`
│                     (+ `prefix()` → `"unique "` / `"priority "`) lives here,
│                     with `Module.case_qualifiers: BTreeMap<NodeId,
│                     CaseQualifier>` as the carrier — a MAP, so "at most one
│                     qualifier per gate" is unrepresentable-otherwise rather
│                     than asserted. Gen-time
│                     `annotate_case_qualifiers(m, steering, rng, unique_p,
│                     priority_p)` runs TENTH, after `casez_mux_if`, in both
│                     `gen/mod.rs` paths; param-env modules skipped.
│                     `gate_qualifies` takes a `GateOp::CaseMux` (`>= 2`
│                     operands) or `GateOp::CasezMux` (`>= 4`) whose selector is
│                     NOT a `Node::Constant` and which is NOT in
│                     `case_mux_if_gates` / `casez_mux_if_gates`. The latter
│                     uses plain `casez` to decode a procedural chain.
│                     Decision 0141 limits the `unique` roll to provably
│                     disjoint labels. Multi-arm `CasezMux` also requires a
│                     selector operation whose result excludes Z.
│                     The `priority` roll follows a skipped or missed
│                     `unique` roll, and each roll is
│                     skipped at probability 0.0 — so `fires(knob)` equals that
│                     knob's emitted count exactly (`gen_bool` consumes a draw at
│                     p==0.0, and the steering multiplier cannot lift 0.0).
│                     Both rolls go through the one `roll_knob_into` primitive
│                     with new `KnobId::{UniqueCaseProb, PriorityCaseProb}` in
│                     their OWN `qualifiers` steering category — deliberately
│                     NOT `emission`, which is the nine PROJECTIONS: a
│                     qualifier claims only gates those projections declined,
│                     so pooling the two would average a self-cancelling
│                     mixture (the reason decision 0035 split `motifs` off).
│                     The emitter and metrics share `emitted_case_qualifier`
│                     to apply the same proof to retained markers. An empty
│                     map preserves default emission. Both direct statement
│                     forms carry a default arm. Knobs `unique_case_prob` /
│                     `priority_case_prob` (+ `--unique-case-prob` /
│                     `--priority-case-prob`), default 0.0, in their own
│                     `case_qualifier` `knob_group` — deliberately NOT
│                     `structured_emission`, whose membership the
│                     `structured-emission-max` preset drift test turns into
│                     preset membership. Carries the durable FULL+PARALLEL
│                     property test (two `#[cfg(test)]` predicates: PARALLEL off
│                     the IR by pairwise `((v_i^v_j) & c_i & c_j) == 0` plus a
│                     label-width check; FULL off the emitted text by a
│                     nesting-aware `default:`-per-block scan whose openers match
│                     by SUBSTRING because the FSM emitter nests `S0: case (sel)`
│                     on the arm-label line) over the real `Generator`, with
│                     firing negative controls — the tracked replacement for the
│                     `.3` scratch corpus checker. 15 lib proofs; default-off DUT
│                     byte-identical (snapshots 6/6).
│                     `.4b.2a` (done) adds the two metrics
│                     `Metrics::num_emitted_{unique,priority}_cases` — one filter
│                     per qualifier over `case_qualifiers`, `#[serde(default)]`,
│                     at introspection schema 1.27→1.28. TWO metrics, not one:
│                     the gate has to pick a per-qualifier tool plan (Icarus
│                     prints `sorry:` for `unique`, is silent for `priority`), so
│                     a combined count would force it to re-derive the split from
│                     the config. Exact — the pass excludes both
│                     statically-collapsed and chain-projected gates — and
│                     knob-aligned: each metric == that knob's `fires`, and the
│                     two sum to `case_qualifiers.len()` (pinned by
│                     `metrics_count_emitted_case_qualifiers_per_qualifier`).
│                     `.4b.2b` (done) adds the repo-owned
│                     `tool_matrix --case-qualifier-gate` +
│                     `ScenarioSet::CaseQualifierSweep`: 13 scenarios
│                     ({unique,priority} x {case_mux,casez_mux} x 3
│                     strategies, plus ONE co-occurrence scenario with the
│                     chain knobs at 0.25 — the only place the pass's
│                     non-vacuous exclusion fires end-to-end), 3 coverage
│                     facts, metric-keyed detection, and PER-QUALIFIER tool
│                     plans via a new `scenario_emits_unique_case_qualifier`
│                     threaded as a SECOND bool beside `verilator_only`,
│                     gating the Icarus column ALONE (verilator_only would
│                     also drop both Yosys modes). Banked clean
│                     `anvil-case-qualifier-gate-r1`: 52 modules / 359
│                     qualified statements / coverage_gaps = [] / Verilator
│                     52/0 / Yosys 52/0 both modes / Icarus 28/0 = exactly
│                     the non-unique modules. `.4b.3` (done) documents the
│                     construct: book/src/structured-emission.md "A different
│                     kind of thing: case qualifiers" (NOT "the tenth
│                     surface", placed after "Combining the surfaces"),
│                     book/src/knobs.md "Case-qualifier knobs" as its own
│                     heading, USER_GUIDE prose + 2 CLI-table rows, and the
│                     KM card docs/knowledge/case-qualifiers-unique-priority.md.
│                     THE WHOLE CASE-QUALIFIER STRAND IS CLOSED: live,
│                     queryable, gated, documented.
│                     EMIT-SURFACE-INTERACTION-GATE.3 (decision 0032) — the
│                     first gate over the surfaces' INTERACTION rather than any
│                     one surface: `ScenarioSet::EmitSurfaceInteraction` + the
│                     opt-in `--emit-surface-interaction-gate` +
│                     `all_emit_surfaces_focus_config(strategy, seed, prob)`
│                     (prob is a PARAMETER — the gate runs both the intermediate
│                     and the 1.0 saturation extreme) +
│                     `all_emit_surfaces_with_version_gated_focus_config` (adds
│                     the version-gated surface; `soft_union_slice_prob > 0.0`
│                     routes it down the existing `verilator_only` plan with no
│                     gate-specific plumbing). Co-occurrence is a PROJECTION —
│                     `distinct_emit_surfaces(&ModuleReport)` counts the TEN
│                     projection `emitted_*` booleans that already exist, so
│                     there is no new token, no new metric, and `ModuleReport`
│                     (which is also the `--resume` checkpoint payload) is
│                     unwidened. The two case-QUALIFIER booleans stay out: a
│                     qualifier decorates a rendering rather than replacing one.
│                     Facts `saw_multi_surface_emit_interaction` (>= 2),
│                     `saw_all_emit_surfaces_in_one_module` (>= 9), and the
│                     Verilator-only
│                     `saw_all_emit_surfaces_with_version_gated_in_one_module`
│                     (>= 10; requiring Yosys would make it unreachable, since
│                     Yosys rejects `union soft`), plus the recorded-not-gated
│                     `max_distinct_emit_surfaces` (merged with `max`).
│                     THRESHOLDS 8->9 AND 9->10 AT `.1b.5`, ON MEASUREMENT:
│                     the tenth surface's knob joined the focus config and the
│                     universal scenarios reach 9 in 2-3 of 4 modules each, the
│                     2023 one reaching 10. BOTH GATED NAMES LOST THEIR COUNT
│                     in the same slice -- `ALL_NINE_EMIT_SURFACES` held 9 and
│                     the tenth surface made the NAME wrong before the value.
│                     Banked clean with a committed digest
│                     (`docs/evidence/anvil-emit-surface-interaction-r2.md`):
│                     5 scenarios / 20 modules / `coverage_gaps = []` /
│                     Verilator 20/0 / Yosys 16/0 both modes / Icarus 16/0;
│                     8 surfaces per module in the three universal scenarios,
│                     9 in the 2023 scenario, exactly 3 under saturation.
│
├── microdesign/      Phase 7 oracle-backed micro-design lane
│   └── mod.rs        (`PHASE-7-ORACLE-MICRODESIGN`). A **separate
│                     generator path** from the DUT lane, NOT threaded
│                     through `ir`: a source-level const-expr /
│                     parameter dependency-DAG IR (`ConstExpr`,
│                     `ParamDecl`, `ConstExprUnit`) + the
│                     construction-time `eval`/`resolve` evaluator (the
│                     oracle: every `ParamDecl.value` resolved once at
│                     build time) + the reproducible rules-first
│                     `build_constexpr_unit(seed,n)` (ChaCha8). Plus
│                     (`.2b`) the un-resolved SV emitter (`emit_sv` —
│                     `rtl_const_expr` family) + the JSON
│                     expected-facts manifest emitter
│                     (`emit_manifest`/`Manifest`), both from the same
│                     oracle. Parity harness + repo-owned gate are
│                     `.2c`. Never invoked by the DUT path ⇒ DUT lane
│                     byte-identical (Phase 9 wires the selector).
├── frontend/        Phase 8 source-level frontend/elaboration accept
│   └── mod.rs        lane (`PHASE-8-FRONTEND-ACCEPT`). A **separate
│                     generator path** from the DUT lane: a source-level
│                     AST IR (`SourceUnit`/`Package`/`Module`/`Instance`/
│                     `GenerateIf`/`ParamDecl`/`ParamBinding`) +
│                     construction-time `elaborate()` evaluator (the
│                     oracle) + un-elaborated `emit_sv` + elaborated-facts
│                     `emit_manifest` + a hierarchy-aware parity comparator.
│                     Reuses Phase 7's `ConstExpr`/`eval`/`expr_to_sv`.
│                     Never invoked by the DUT path ⇒ DUT lane
│                     byte-identical.
├── umbrella/        Phase 9 multi-artifact selector + shared plumbing
│   └── mod.rs        (`PHASE-9-MULTI-ARTIFACT-UMBRELLA`). `pub trait
│                     ArtifactLane` + `LaneArtifact` carrier + `CheckPlan`
│                     enum + `LaneError` + `DutLane`/`MicrodesignLane`/
│                     `FrontendLane` impls. Only the plumbing unifies
│                     (seed→artifact, byte-stable output, optional
│                     manifest, downstream check plan); the three lanes'
│                     rules-first generators stay decoupled. `main.rs`
│                     selects via `--artifact <dut|microdesign|frontend>`
│                     (default `dut`, byte-identical to the historical
│                     no-flag path).
├── diff_sim/        Cross-simulator semantic-agreement harness core
│   └── mod.rs        (`DIFFERENTIAL-SIMULATION` + `BUG-HUNT-ORCHESTRATION.2a`).
│                     Used by `bin/tool_matrix.rs`'s opt-in `--diff-sim` column:
│                     normalizes fixed-width-hex traces from iverilog +
│                     verilator and byte-compares them, proving emitted SV
│                     is *semantically equivalent* across two independent
│                     simulators, not merely accepted. `.2a` lifted the full
│                     SV-text-driven run+compare pipeline out of the
│                     `tool_matrix` binary into this library module — the
│                     `DiffSimReport` row, `DutPort` + `parse_dut_ports`
│                     (the strict-subset port parser), `emit_testbench_for_ports`,
│                     and the `run_agreement(work_dir, top, sv_text, n_vectors)
│                     -> DiffSimReport` entry (port-parse → testbench →
│                     dual-simulator run → trace compare; friendly no-op when a
│                     simulator is absent). `tool_matrix`'s per-module
│                     `run_diff_sim_for_module` is now a thin wrapper over it, so
│                     the bug-hunt loop (decision `0018`) and the
│                     acceptance-divergence lane reuse the same hardened surface
│                     (the `downstream` full-factorization pattern). Byte-identical:
│                     emitted `tb.sv` + serialized `DiffSimReport` unchanged.
├── divergence/      Acceptance-divergence detector
│   └── mod.rs        (`ACCEPTANCE-DIVERGENCE-HUNTING`, decision `0019`). A
│                     default-off, `SCHEMA-DERIVED` finder for where downstream
│                     tools *disagree* on whether a valid-by-construction artifact
│                     is legal — the complement of `diff_sim`'s cross-*simulator*
│                     trace axis. `.2b` (the library core): `DivergenceOptions`
│                     (wraps `ValidateOptions`, the `MinimizeOptions` precedent),
│                     `ToolDecision` (a labelled tool + its `downstream::ToolVerdict`
│                     + exit code + first message — a projection of one
│                     `ToolInvocation`), `Divergence{kind,tools}`, `DivergenceReport`,
│                     and `run(seed,cfg,&DivergenceOptions) -> DivergenceReport`.
│                     `run` composes the one hardened `downstream::validate`
│                     orchestration (which runs every enabled tool/mode to
│                     completion, no short-circuit) and projects its per-tool
│                     invocations into accept/warn/reject verdicts via the shared
│                     `downstream::tool_verdict` (no second classifier / no second
│                     sandbox loop), then classifies disagreement: a `Divergence`
│                     per present pair-class (`accept_reject`/`accept_warn`/
│                     `warn_reject`), deterministic (sorted tools, fixed order).
│                     Timeouts stay in the individual decisions, outside those
│                     groups. Hunt points a disagreement at a failing member.
│                     Yosys `both` ⇒ two labelled verdicts, so without-abc-vs-
│                     with-abc is itself a divergence. Adds no generator path and
│                     no behavioural oracle (decision `0004`). `.2c.1` adds the pure
│                     `classify_report(&ValidateReport) -> DivergenceReport` (the
│                     projection half of `run`, no tool runs) so the `hunt` loop
│                     classifies the tools `validate` already ran on a finding — the
│                     `hunt::run` axis (`HuntRequest.divergence` → an
│                     `acceptance_divergence` finding) is now wired. `.2c.2` wires
│                     the second surface: the `tool_matrix --divergence` column
│                     (`ModuleReport`/`DesignReport.divergence`) reuses the same
│                     `classify_report` over the per-unit invocations the matrix
│                     **already ran** (a pure projection — no extra tool spawn, so
│                     no tool-clean precondition, unlike `--diff-sim`), gated by the
│                     shared per-axis subset, lighting the opportunistic
│                     `saw_acceptance_divergence` fact (never a coverage gate).
│                     `.2d` wires the third surface: a controlled MCP `divergence`
│                     tool (`mcp::run_divergence`, a single-`(seed,cfg)` shim over
│                     `run`, caching the divergent `run_id` + an audit record) + the
│                     `hunt` `divergence` axis arg + the `anvil hunt --divergence`
│                     CLI shim (decision `0017`). `.2e` adds the tool-version-vs-
│                     version axis: `DivergenceOptions.tool_specs: Vec<ToolSpec>`
│                     (empty ⇒ the same-version path via `validate`, byte-identical;
│                     non-empty ⇒ the version axis via
│                     `downstream::validate_tool_specs`), `ToolDecision.version`
│                     (projected from `ToolInvocation.version`, absent-when-`None`),
│                     and `classify_version_mismatch` — a single `version_mismatch`
│                     when same-kind verdicts disagree (a distinct *relation* over
│                     the same `tool_verdict`, not a second classifier). `run`
│                     dispatches on `tool_specs`; `assemble_report` is the shared
│                     projection behind `classify_report` (cross-tool) and
│                     `classify_report_versions` (version axis). **The version axis
│                     stays library-only** — `.2f` decided **not** to expose
│                     `tool_specs` over MCP/CLI (an allow-listed kind + a
│                     caller-supplied binary path is a larger trust surface than the
│                     fixed-binary tools, decision `0004`; safe exposure needs an
│                     operator-configured registry, recorded as future breadth in
│                     decision `0019`). `.2f` also lands the real-tool e2e gate
│                     `tests/divergence_e2e.rs` (portable synthetic accept/reject ⇒
│                     `accept_reject` via the public API + `#[ignore]` all-agree
│                     real-tool sweep ⇒ `diverged=false`). **Tree closed.** Default
│                     `anvil` build / DUT byte-identical.
├── downstream/      Hardened downstream-tool invocation surface
│   ├── bounded.rs    Runs child tools within the application and tool deadlines.
│   │                 Both output pipes are drained concurrently. The caller keeps
│   │                 captured bytes if an inherited writer holds a pipe open.
│   │                 macOS uses the native parent-PID query for descendant cleanup.
│   │                 The subprocess stays in the caller's process group.
│   └── mod.rs        (`AGENT-INTROSPECTION-MCP.5.1`). The single source of
│                     truth for the acceptance-tool command lines:
│                     `run_verilator(_design)` (`--lint-only`, plus an
│                     optional `--language 1800-20xx` per-version selector —
│                     `None` = today's exact argv, byte-identical;
│                     SV-VERSION-TARGETING.2b.2a),
│                     `run_yosys(_design)` + `yosys_invocations(_design)`
│                     (`synth` scripts, `YosysMode` without/with-abc/both),
│                     `run_iverilog_compile(_design)` + the `*_argv` builders
│                     (`-g2012`), the spawn core `run_tool` +
│                     `first_tool_warning` (warning-as-failure), the
│                     `ToolInvocation` report row, the shared
│                     `tool_verdict(&ToolInvocation) -> ToolVerdict`
│                     accept/warn/reject classifier (`ACCEPTANCE-DIVERGENCE-
│                     HUNTING.2a` — the single accept/warn/reject definition,
│                     reused by `hunt`'s detection and the upcoming divergence
│                     detector; no second classifier), `yosys_mode_slug`, and the
│                     double-quote escapers. Extracted verbatim from
│                     `bin/tool_matrix.rs` (which now `use`s them) so the
│                     `.5.2`/`.5.3` agent `validate`/`minimize` tools reuse the
│                     existing hardened invocations instead of forking a second
│                     source of truth (the `diff_sim` full-factorization
│                     pattern). Behavior-preserving: serialized
│                     `ToolInvocation` shape unchanged ⇒ banked matrix reports +
│                     `--resume` checkpoints stay valid.
│                     `.5.2` adds the controlled `validate(seed, &Config,
│                     &ValidateOptions) -> ValidateReport` orchestration here:
│                     generate the DUT artifact deterministically into a fresh
│                     per-run sandbox (`<root>/anvil-validate-<run_id>-p<pid>/`
│                     since `CI-GATE-HEALTH.12` — the pid separates the
│                     directory two concurrent runs of one `(seed, knobs)`
│                     would otherwise share and delete under each other,
│                     while the content-addressed `run_id` is unchanged), run
│                     the selected vetted tools (the `AcceptanceTool` allow-list
│                     — fixed binary names), ram-guard via `MemGuard` before each
│                     spawn (decline-to-start-more), and return per-tool
│                     `ToolInvocation`s + an overall verdict. No arbitrary shell,
│                     no agent-supplied path. Reuses `introspect::content_run_id`
│                     for the shared content address.
│                     Ordinary MCP validation fills a missing failure explanation
│                     from a bounded log preview before sandbox cleanup.
│                     `.5.3` adds the controlled `minimize(seed, &Config,
│                     &MinimizeOptions) -> MinimizeReport` delta-debugger here: a
│                     deterministic coordinate-descent (`search_minimal`, generic
│                     over the failure oracle) that bisects integer size bounds
│                     toward their floors and drives optional-motif probabilities
│                     to `0.0`, to a fixpoint, using `validate` as a pure failure
│                     oracle (seed held fixed; every candidate re-checked with
│                     `Config::validate` before the generator; hard-capped by
│                     `max_oracle_calls`). Reports `reduced` knobs +
│                     `final_validation` (the surviving failure).
│                     `BUG-HUNT-ORCHESTRATION.2b.2a` extracts the shared
│                     `generate_dut_artifact(cfg) -> (kind, top, sv)` (the
│                     design-vs-module dispatch `validate` used inline). It
│                     returns `ConfigError` for invalid knobs before building IR. The
│                     bug-hunt loop regenerates exactly what `validate` accepted
│                     without copying the branch; `validate` now calls it
│                     (byte-identical). `.2b.2b` adds its introspection
│                     analogue `introspect_dut_artifact(seed, cfg) ->
│                     IntrospectionDocument` (same dispatch, projecting through
│                     the pure `introspect::module_document`/`design_document`)
│                     so the reproducer-bundle emitter builds construction-truth
│                     from the one home, not a fourth copy of the branch.
│                     `ACCEPTANCE-DIVERGENCE-HUNTING.2e` adds the version-axis
│                     primitives: `ToolInvocation.version: Option<String>`
│                     (`#[serde(default, skip_serializing_if)]` ⇒ absent on every
│                     default path, so banked reports + `--resume` checkpoints stay
│                     byte-identical); `tool_version(binary)` (best-effort
│                     `<binary> --version`, axis-only); `ToolSpec { kind:
│                     AcceptanceTool, binary, label }` (kind allow-listed, binary
│                     caller-supplied); the extracted shared `DutSandbox` +
│                     `prepare_dut_sandbox(seed,cfg,root,prefix)` generate→sandbox→
│                     write lifecycle (`validate` refactored onto it at
│                     `prefix="anvil-validate"`, byte-identical); and
│                     `validate_tool_specs(seed,cfg,specs,opts) -> ValidateReport`
│                     — the version-axis sibling of `validate` reusing
│                     `prepare_dut_sandbox` + the vetted `run_*` primitives +
│                     `MemGuard`, one relabeled+version-stamped invocation per spec
│                     (Yosys single-mode for the axis: `Both`→`WithoutAbc`).
│                     `DOWNSTREAM-ADAPTER-EXPANSION.2a.1` (decision `0020`) adds
│                     the **closed, compile-time adapter registry**: a `pub trait
│                     Adapter { id, binary, run(&AdapterRunCx) -> Vec<ToolInvocation> }`
│                     + `AdapterRunCx`/`AdapterTarget{Module,Design}` + three
│                     built-in unit-struct adapters (`Verilator`/`Yosys`/`Icarus`)
│                     whose `run` delegates **verbatim** to the existing `run_*`
│                     primitives, a closed `pub fn adapters() -> &'static [&'static
│                     dyn Adapter]` (`static ADAPTER_REGISTRY`; `Adapter: Sync` ⇒
│                     `&dyn Adapter: Sync`), and `AcceptanceTool::adapter()` mapping
│                     the enum into it (the enum stays the canonical built-in
│                     identity — not retired). `validate` now dispatches through
│                     `tool.adapter().run(&cx)` instead of a hard-coded match —
│                     byte-identical (same labels/argv/order; Yosys `Both` still 2
│                     rows; `adapter.binary() == tool.binary()`; mem-guard checked
│                     once per selected tool). It is the pluggable seam new tools
│                     plug into (`sv2v` `.2b`, `slang` `.2c`); not a runtime plugin /
│                     not an agent-supplied command, so the `0004` fixed-allow-list
│                     holds. `validate_tool_specs` + the `tool_matrix` columns route
│                     through the registry at `.2a.3`.
│                     `.2a.2` adds the **adapter catalog**: a defaulted
│                     `Adapter::supports_facts()` (built-ins `false`; `slang` `.2c`
│                     overrides) + `AdapterInfo { id, binary, present, supports_facts }`
│                     + `pub fn adapter_catalog()` — a `SCHEMA-DERIVED` projection of
│                     `adapters()` with a live `tool_version()` PATH probe for
│                     `present`, served as the `anvil://catalog/adapters` MCP resource
│                     (decision `0017` discoverability).
│                     `.2b.1` lands the **first new adapter, `sv2v`**: a 4th
│                     `AcceptanceTool` variant (`from_name`/`binary` `"sv2v"`) +
│                     `run_sv2v`/`run_sv2v_design` primitives (`sv2v <file>` module;
│                     `sv2v --top=<top> <files…>` design; transpile accept/reject, no
│                     fact hook) + an `Sv2vAdapter` + a 4th `ADAPTER_REGISTRY` entry +
│                     a `first_tool_warning` `"sv2v"` arm. So `sv2v` is selectable via
│                     the `tools` arg (`validate`/`divergence`/`hunt`/`minimize`) and
│                     discoverable in `adapter_catalog()` — the `mcp` `tools` schema
│                     enums + the `parse_validate_tools` allow-list error are updated
│                     to four. No `tool_matrix` column yet (that is `.2b.2`); `sv2v` is
│                     absent on most hosts ⇒ a friendly no-op. Default-off / DUT
│                     byte-identical. `.2b.2` adds the `tool_matrix` `--sv2v`
│                     column (in `src/bin/tool_matrix.rs`, mirroring
│                     `--iverilog-compile`): `Cli.sv2v`/`sv2v_bin`,
│                     `ModuleReport`/`DesignReport.sv2v: Option<ToolInvocation>`
│                     (serde `skip_serializing_if`), the checkpoint field +
│                     `--resume` guard, the `ToolSummary.sv2v_passed/failed` tally
│                     (in `any_failed`) + console line + `MatrixReport.sv2v_enabled`,
│                     `unit_divergence` inclusion — all gated on a `tool_version`
│                     presence probe so a requested-but-absent `sv2v` records no
│                     column and never bails (the friendly no-op). `tests/sv2v_e2e.rs`
│                     is the `#[ignore]` real-tool gate. Default-off ⇒ banked
│                     reports + `--resume` + snapshots byte-identical.
│                     `.2c.1` lands the **second new adapter, `slang`**, and the
│                     trait's **first `extract_facts` fact hook**: a defaulted
│                     `Adapter::extract_facts(&AdapterRunCx, &ToolInvocation) ->
│                     Option<AdapterFacts>` (built-ins + `sv2v` keep the `None`
│                     default ⇒ byte-identical) + the `AdapterFacts` /
│                     `AdapterPortFact` / `AdapterInstanceFact` serde projections +
│                     an `AdapterTarget::stem()` accessor + a 5th `AcceptanceTool`
│                     variant (`from_name`/`binary` `"slang"`) +
│                     `run_slang`/`run_slang_design` primitives (`slang <file> -q
│                     --ast-json <stem>.slang.json` module; `--top <top>` design) +
│                     a `SlangAdapter` (`supports_facts() => true`; `extract_facts`
│                     reads the `--ast-json` side file via the pure
│                     `parse_slang_ast_facts(&Value, want_top)` over slang's verified
│                     schema — `design.members` → top `Instance` → `body.members`:
│                     `Port {name,direction,type}` + child `Instance {name,
│                     definition}`) + a 5th `ADAPTER_REGISTRY` entry + a
│                     `first_tool_warning` `"slang"` arm. `slang` is selectable via
│                     the `tools` arg and discoverable in `adapter_catalog()`
│                     (`supports_facts=true`) — the `mcp` `tools` schema enums +
│                     `parse_validate_tools` allow-list error updated to five. No
│                     `tool_matrix` column / no live report fact-surfacing yet (that
│                     is `.2c.2`); `slang` is absent on most hosts ⇒ a friendly
│                     no-op. Default-off / DUT byte-identical.
│                     `.2c.2a` adds the `tool_matrix --slang` elaboration column
│                     (in `src/bin/tool_matrix.rs`, a faithful `--sv2v` mirror):
│                     `Cli.slang`/`slang_bin`, `ModuleReport`/`DesignReport.slang:
│                     Option<ToolInvocation>` (serde `skip_serializing_if`) dispatched
│                     via `AcceptanceTool::Slang.adapter().run(&cx)` (the
│                     `ModuleToolColumns` tuple grows 4→5), checkpoint field +
│                     `--resume` guard, `ToolSummary.slang_passed/failed` (in
│                     `any_failed`) + console line + `MatrixReport.slang_enabled`,
│                     `unit_divergence` inclusion — all gated on a `tool_version`
│                     presence probe (the friendly no-op). `tests/slang_e2e.rs` is the
│                     portable proof + `#[ignore]` real-tool accept gate. Default-off
│                     ⇒ banked reports + `--resume` + snapshots byte-identical.
│                     `.2c.2b` makes the `extract_facts` hook live in the report:
│                     `ModuleReport`/`DesignReport.slang_facts: Option<AdapterFacts>`
│                     (serde `skip_serializing_if` ⇒ byte-identical when off), populated
│                     by building the slang column's `AdapterRunCx` explicitly and
│                     calling `AcceptanceTool::Slang.adapter().extract_facts(&cx,&inv)`
│                     over the `<stem>.slang.json` side file (`ModuleToolColumns` 5→6).
│                     The `slang_e2e` `#[ignore]` gate now asserts real-slang facts
│                     (top + ≥1 port). No `saw_slang_facts` coverage fact (a plain bool
│                     would change every report's `CoverageSummary`; the requirement is
│                     met by the off-the-wire field). **`DOWNSTREAM-ADAPTER-EXPANSION.2`
│                     is complete** (registry + catalog + `sv2v` + `slang`); the tree
│                     stays `active` with no current frontier (`.2d+` surelog/UHDM /
│                     commercial-wrapper are open-ended future picks).
├── hunt/            Turnkey downstream bug-hunt loop
│   └── mod.rs        (`BUG-HUNT-ORCHESTRATION`, decision `0018`). A **thin
│                     orchestrator** — `run(&HuntRequest) -> Result<HuntReport>`
│                     — that composes `downstream::validate` / `minimize` into one
│                     deterministic fuzz → detect (reject/warning) → minimize
│                     loop over a seed sweep (`base_seed .. +seeds`). Adds **no**
│                     detector (detection is `!ValidateReport.ok`, which already
│                     folds reject+warning) and **no** minimizer of its own. The
│                     `HuntRequest` carries a `ValidateOptions` (so the sandbox is
│                     caller-set, never agent-supplied — decision `0004`); the
│                     `HuntReport` (`verdicts` / `failures` / `summary`) is a
│                     `SCHEMA-DERIVED` projection of `ValidateReport` /
│                     `MinimizeReport` / `ToolInvocation` / `DiffSimReport` — no
│                     new computed truth, no shadow oracle (decisions `0017` /
│                     `0004`). `.2b.1` is the loop core (reject/warning detection);
│                     `.2b.2a` folds the optional **cross-simulator** axis — when
│                     `HuntRequest.diff_sim` is set, each validate-clean artifact is
│                     re-checked via `diff_sim::run_agreement` (regenerating the SV
│                     through the shared `downstream::generate_dut_artifact`), and a
│                     trace disagreement is a `cross_sim_mismatch` finding (not
│                     minimized — the `validate` oracle can't reproduce it).
│                     `.2b.2b` adds the **reproducer-bundle emitter**: a
│                     `HuntRequest.bundle_root: Option<PathBuf>` (caller-set,
│                     never agent-supplied — decision `0004`) makes each finding
│                     write a self-contained directory `<bundle_root>/<run_id>/`
│                     (`repro.sv` via `generate_dut_artifact`, `knobs.json` =
│                     the effective/minimized `Config`, `introspection.json` via
│                     `introspect_dut_artifact`, `hunt-verdict.json` = the
│                     `HuntFailure`, `tool-logs/NOTE.txt`, and a one-command
│                     `repro.sh` that regenerates the `.sv` then replays the
│                     failing tool's `argv` with the ephemeral sandbox path
│                     substituted to `repro.sv`). Include-backed bundles
│                     keep `anvil_dut_assign.svh` beside `repro.sv` and
│                     publish that relative file in introspection.
│                     Their `regenerate.sh` uses normal directory output
│                     to rebuild the DUT and companion. `HuntFailure.bundle:
│                     Option<HuntBundle>` carries the path + `anvil://` resource
│                     URIs. Prefers the minimized reproducer when minimize
│                     confirmed a smaller still-failing config. The MCP `hunt`
│                     tool (`.2c`) + the `anvil hunt` CLI (`.2d`) shim over `run`.
│                     `ACCEPTANCE-DIVERGENCE-HUNTING.2c.1` folds the optional
│                     **acceptance-divergence** axis — when `HuntRequest.divergence`
│                     is set, a finding where one selected tool accepted what
│                     another rejected/warned is refined to an
│                     `acceptance_divergence` (via `divergence::classify_report`
│                     over the tools `validate` already ran; `HuntFailure.divergence`
│                     carries the report; not minimized, like `cross_sim_mismatch`).
│                     Default-off / DUT byte-identical (no generate/emit path).
├── introspect/      Agent-introspection emission surface
│   ├── mod.rs        Owns the `anvil://artifact/<run_id>/<part>` resource-URI
│                     scheme in ONE place — `artifact_resource_uri` plus the
│                     `ARTIFACT_PART_SV` / `_INTROSPECTION` / `_MANIFEST` /
│                     `_ANALYSIS_PREFIX` constants that `mcp`'s resolver match
│                     arms read (`MCP-ARTIFACT-URI-RESOLUTION.1`, decision
│                     `0121`). Five sites across three modules used to mint it
│                     independently and one disagreed: the `ArtifactDescriptor`
│                     published `…/<top>.sv`, which `resources/read` refuses, so
│                     the pointer every introspection document carried resolved
│                     nowhere. Enforced by `mcp`'s
│                     `every_published_artifact_uri_resolves`, which FOLLOWS each
│                     published URI rather than reconstructing it.
│   │                 (`AGENT-INTROSPECTION-MCP.3`). Builds the versioned
│                     introspection document specified in
│                     `docs/AGENT_INTROSPECTION_SCHEMA.md` out of facts ANVIL
│                     already records (`Config` / `Metrics` /
│                     `DesignMetrics`). Invariant SCHEMA-DERIVED: zero new
│                     computed truth — every payload field is a serde
│                     projection of an existing struct; the new fields are
│                     only the envelope metadata (`schema_version` `"1.32"`
│                     — additive MINOR bumps: 1.2→1.3 derived-relation
│                     analyze surface, 1.3→1.4 `DesignMetrics` sequential
│                     proof-signature fields, 1.4→1.5/1.6/1.7 the
│                     `input_reach` / `flop_reset_provenance` /
│                     `module_reachability` analyze query kinds,
│                     1.7→1.8 the `Metrics::num_emitted_combinational_functions`
│                     count (`STRUCTURED-EMISSION-EXPANSION.2b.2a`),
│                     1.8→1.9 the `Metrics::num_emitted_generate_loops`
│                     count (`STRUCTURED-EMISSION-EXPANSION.4b.2a`),
│                     1.9→1.10 the `Metrics::num_emitted_combinational_tasks`
│                     count (`STRUCTURED-EMISSION-EXPANSION.6b.2a`),
│                     1.10→1.11 the `Metrics::num_emitted_cone_functions`
│                     count (`STRUCTURED-EMISSION-EXPANSION.10b.2`), and
│                     1.11→1.12 the `coverage_readout` section + the
│                     standalone MCP `coverage` query
│                     (`COVERAGE-STEERED-GENERATION.2b`, decision 0023),
│                     1.12→1.13 the `DesignMetrics::num_mealy_fsm_modules`
│                     count (`CAPABILITY-BREADTH-EXPANSION.2b.2a`), and
│                     1.13→1.14 the `Metrics::num_emitted_multi_output_tasks`
│                     count (`STRUCTURED-EMISSION-EXPANSION.12b.2a`), and
│                     1.14→1.15 the `Metrics::num_emitted_mux_if_blocks`
│                     count (`STRUCTURED-EMISSION-EXPANSION.15b.2`), and
│                     1.15→1.16 the `Metrics::num_emitted_case_mux_if_chains`
│                     count (`STRUCTURED-EMISSION-EXPANSION.17b.2a`),
│                     1.16→1.17 the `Metrics::num_emitted_casez_mux_if_chains`
│                     count (`STRUCTURED-EMISSION-EXPANSION.19b.2a`), and
│                     1.17→1.18 the fifth `flop_dependencies` analyze query
│                     kind (`SEMANTIC-INTROSPECTION-EXPANSION.6b.2`), and
│                     1.18→1.19 the sixth `memory_provenance` analyze query
│                     kind (`SEMANTIC-INTROSPECTION-EXPANSION.7b.2`), and
│                     1.19→1.20 the seventh `fsm_provenance` analyze query
│                     kind (`SEMANTIC-INTROSPECTION-EXPANSION.8b.2`), and
│                     1.20→1.21 the eighth `node_drivers` analyze query
│                     kind (`SEMANTIC-INTROSPECTION-EXPANSION.9b.2`), and
│                     1.21→1.22 the ninth `node_readers` analyze query
│                     kind — the exact transpose of `node_drivers`
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.10b.2`), and
│                     1.22→1.23 the tenth `instance_provenance` analyze
│                     query kind — per-child-instance descent into the
│                     child module's graph, the third opaque-leaf
│                     boundary-opener, design-only
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.11b.2`), and
│                     1.23→1.24 the eleventh `instance_input_bindings`
│                     analyze query kind — the parent-side dual of
│                     `instance_provenance` (the parent node driving each
│                     child input port)
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.12b.2`), and
│                     1.24→1.25 the twelfth `longest_path` analyze query
│                     kind — one representative longest combinational
│                     fan-in path per target, the gate chain realizing
│                     `output_support`'s `cone_depth` (the witness for
│                     the scalar depth; structural gate-depth, not timing)
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.13b.2`), and
│                     1.25→1.26 the thirteenth `node_reach` analyze query
│                     kind — a node's transitive combinational fan-OUT
│                     (the output ports + flop `D` cones it reaches; the
│                     transitive complement to `node_readers`, the
│                     node-addressed generalization of `input_reach`)
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.14b.2`), and
│                     1.26→1.27 the fourteenth `reach_path` analyze query
│                     kind — a node's longest combinational fan-OUT path
│                     to a boundary sink (the forward complement to
│                     `longest_path`, the path-witness for `node_reach`)
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.15b.2`), and
│                     1.27→1.28 the two `Metrics::num_emitted_unique_cases` /
│                     `num_emitted_priority_cases` case-qualifier counts —
│                     the first metric bump for a construct that DECORATES a
│                     rendering instead of replacing one
│                     (`CAPABILITY-BREADTH-EXPANSION.4b.2a`), and
│                     1.28→1.29 the five `Metrics` MOTIF-PRESENCE counts
│                     `num_fsms` / `num_mealy_fsms` / `num_memories` /
│                     `num_packed_aggregate_groups` /
│                     `num_array_packed_aggregate_groups` — the first bump
│                     that repairs a LANE gap rather than publishing a new
│                     construct: the three motifs were counted only by
│                     `DesignMetrics` fields that count MODULES, and a flat
│                     run emits no `design_metrics` at all
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.16`), and
│                     1.29→1.30 the `Metrics::num_emitted_nested_generate_loops`
│                     count — the TENTH structured-emission surface's, kept a
│                     separate key from `num_emitted_generate_loops` because the
│                     two share one candidate pool and are disjoint only by pass
│                     order, so one count could not say WHICH fired, and the
│                     emitted text cannot either (a nested block carries the same
│                     `generate` keyword)
│                     (`STRUCTURED-EMISSION-EXPANSION-2.1b.2`), and
│                     1.30→1.31 the three `Metrics::num_statically_folded_*`
│                     counters — the emitter-resolved half of the
│                     block-build counters, split per op for the same
│                     reason (one total could not say WHICH construction is
│                     being resolved away) and NOT a correction of them
│                     (`UNUSED-BITS-OF-SIGNAL.4a2`);
│                     the default introspection-document shape now carries
│                     `coverage_readout` on DUT module/design documents.
│                     The sibling `DerivedAnalysisDocument` +
│                     `derived_analysis_document` builder (and the parallel
│                     `CoverageDocument` + `coverage_document` builder, .2b)
│                     reuse this envelope with an `analysis`/`coverage` payload),
│                     `anvil_version`, `lane`, the `request` echo with a
│                     content-addressed FNV-1a `run_id`, the `artifact`
│                     `ResourceRef`s, `warnings`). Pure `module_document` /
│                     `design_document` builders; read-only and additive,
│                     reached only via the default-off `--introspect` CLI flag
│                     on a single-artifact stdout run (rejects `--out` /
│                     `--count > 1`), so the default build + the streamed
│                     `--out` path stay byte-identical. `coverage` + the
│                     `microdesign`/`frontend` lane-manifest sections are
│                     deferred (matrix-only / `.4`+). `content_run_id` is `pub`
│                     (`.5.2`) so `validate` shares the one content address.
│   ├── target.rs     Structural target requests, typed config resolution,
│                     and one measured DUT preview. `preview_target` uses
│                     the ordinary generator, emitter and introspection
│                     builders. Its report includes requested and observed
│                     properties, and the effective seed and config support
│                     byte-exact replay. Focused tests cover replay, an unmet
│                     bound and incompatible motifs.
│   ├── analyze.rs    (`SEMANTIC-INTROSPECTION-EXPANSION.2b.1`). The pure
│                     derived-RELATION analysis core (decision `0011`): the
│                     output **support cone**. `DerivedAnalysis { query,
│                     results: Vec<SupportCone> }` + `SupportCone { target,
│                     support_inputs[], support_flops[],
│                     support_instance_outputs[], cone_nodes, cone_depth }`
│                     (serde + `Default`; `BTreeSet` → sorted `Vec` ⇒
│                     deterministic). `module_support_cones(&Module, …)` /
│                     `design_support_cones(&Design, …)` do a memoized
│                     **combinational** fan-in DFS over the existing IR graph
│                     (`nodes` operands + `drives`): `Gate` recurses; `FlopQ`
│                     is a register-boundary support leaf (cone feeding `D` is
│                     the separate target `"flop:<id>"`); `InstanceOutput`
│                     stops at the instance boundary; `Constant` counts but is
│                     no support source; opaque `MemRead`/`FsmOut` terminate
│                     the cone. `target=None` ⇒ all outputs; unknown target ⇒
│                     no cone (the `.2b.2` MCP `analyze` tool maps that to
│                     `-32602`). Invariant SCHEMA-DERIVED: no IR field, no
│                     generator change — DUT byte-identical (not wired to any
│                     emit path). 9 in-crate cone-correctness proofs.
│                     `SEMANTIC-INTROSPECTION-EXPANSION.3b.1` adds the dual
│                     `input_reach` core: `QUERY_INPUT_REACH` + `ReachResult {
│                     target, reaches_outputs[], reaches_flops[], fanout_targets
│                     }` + a **second** `DerivedAnalysis.reach_results:
│                     Vec<ReachResult>` field (`#[serde(default,
│                     skip_serializing_if)]` ⇒ `output_support` docs stay
│                     byte-identical) + `module_input_reach`/`design_input_reach`,
│                     which **invert** the support relation (build every target's
│                     cone, bucket `T` under each `X ∈ support(T)`) ⇒ dual-consistency
│                     by construction. `target=None` ⇒ all sources (inputs, flop
│                     Qs, instance outputs); `"flop:<id>"` source = the Q's
│                     fan-out (direction set by the query kind); unknown source ⇒
│                     no result. `.3b.2` registers `input_reach` in
│                     `supported_query_kinds()` together with the `run_analyze`
│                     dispatch and bumps the schema `1.4 → 1.5`. 7 in-crate reach
│                     proofs (the transpose of the cone proofs). DUT byte-identical.
│                     `.4b.1` adds the third query core `flop_reset_provenance`:
│                     `QUERY_FLOP_RESET_PROVENANCE` + `FlopProvenance { flop,
│                     width, has_reset, reset_kind, reset_value (decimal string),
│                     default_behavior, mux_kind, mux_arms, has_d }` + a **third**
│                     `DerivedAnalysis.flop_provenance` vec (`skip_serializing_if`)
│                     + `module_flop_provenance`/`design_flop_provenance` — a
│                     direct projection of `Module.flops` (ascending id; enums →
│                     strings), no graph walk. `target=None` ⇒ all flops;
│                     `"flop:<id>"` ⇒ one; unknown ⇒ none. `.4b.2` registers the
│                     kind in `supported_query_kinds()` with the `run_analyze`
│                     dispatch and bumps the schema `1.5 → 1.6`. 5 in-crate proofs.
│                     DUT byte-identical. `.5b.1` adds the fourth query core
│                     `module_reachability`: `QUERY_MODULE_REACHABILITY` +
│                     `ModuleReachability { module, reachable, depth:
│                     Option<usize> (skip-if-None), instantiates[], instance_count
│                     }` + a **fourth** `DerivedAnalysis.module_reachability` vec
│                     (`skip_serializing_if`) + `design_module_reachability` (a BFS
│                     from `design.top` over the `Module.instances[].module`
│                     instance-graph edges of a name→`Module` index; min-depth;
│                     one entry per module sorted by name; absent top ⇒ all
│                     unreachable) / `module_module_reachability` (the bare-module
│                     degenerate one-node case). `target` = a **module name**
│                     (`None` ⇒ all; unknown ⇒ none). `.5b.2` registers the kind
│                     in `supported_query_kinds()` with the `run_analyze` dispatch
│                     and bumps the schema `1.6 → 1.7`; 2 MCP proofs (+ e2e smoke).
│                     6 in-crate proofs. DUT byte-identical. A **fifth** query,
│                     `flop_dependencies` (`SEMANTIC-INTROSPECTION-EXPANSION.6b.1`),
│                     adds `QUERY_FLOP_DEPENDENCIES` + `FlopDependencies { flop,
│                     depends_on_flops[], driven_flops[], self_dependent }` + a
│                     fifth `DerivedAnalysis.flop_dependencies` `skip_serializing_if`
│                     vec + `module_flop_dependencies`/`design_flop_dependencies`
│                     (the register→register dependency graph: each flop's D-cone
│                     `support_flops` are its predecessors, the transpose gives
│                     successors, `self_dependent` = `flop ∈ depends_on_flops`) —
│                     reusing the `build_cone` support machinery. `.6b.2` registers it
│                     in `supported_query_kinds()` with the `run_analyze` dispatch
│                     (`module`/`design_flop_dependencies`) + the `analyze_schema`
│                     enum + schema `1.17 → 1.18` + book/USER_GUIDE/schema-doc/KM + an
│                     e2e `anvil-mcp` smoke (2 MCP proofs). 6 in-crate proofs;
│                     DUT byte-identical. A **sixth** query, `memory_provenance`
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.7b.1`), adds
│                     `QUERY_MEMORY_PROVENANCE` + `MemoryProvenance { mem,
│                     addr_width, data_width, kind, single_port, +4 per-port
│                     `SupportCone`s (raddr/waddr/wdata/we) }` + a sixth
│                     `DerivedAnalysis.memory_provenance` `skip_serializing_if` vec +
│                     `module_memory_provenance`/`design_memory_provenance` (the
│                     per-inferrable-memory port provenance: `build_cone` per port,
│                     **opening the documented opaque-`MemRead`-leaf boundary** — it
│                     reports what drives a memory's input ports without recursing
│                     through its contents) — reusing the `build_cone` support
│                     machinery; `"mem:<id>"` addressing. `.7b.2` registers it in
│                     `supported_query_kinds()` with the `run_analyze` dispatch
│                     (`module`/`design_memory_provenance`) + the `analyze_schema`
│                     enum (the `"mem:<id>"` target) + schema `1.18 → 1.19` +
│                     book/USER_GUIDE/schema-doc/KM + an e2e `anvil-mcp` smoke
│                     (2 MCP proofs). 7 in-crate proofs; DUT byte-identical. A
│                     **seventh** query, `fsm_provenance`
│                     (`SEMANTIC-INTROSPECTION-EXPANSION.8b.1`), adds
│                     `QUERY_FSM_PROVENANCE` + `FsmProvenance { fsm, num_states,
│                     encoding, state_width, sel_width, out_width, is_mealy,
│                     sel_support: SupportCone }` + a seventh
│                     `DerivedAnalysis.fsm_provenance` `skip_serializing_if` vec +
│                     `module_fsm_provenance`/`design_fsm_provenance` (the
│                     per-generated-encoding-FSM provenance: `build_cone` over
│                     `Fsm::sel`, **opening the documented opaque-`FsmOut`-leaf
│                     boundary** — it reports what drives the FSM's one generated
│                     input cone `sel` + the FSM's structural shape, without
│                     surfacing the transition/output table *values*) — reusing the
│                     `build_cone` support machinery; `"fsm:<id>"` addressing. Not in
│                     `supported_query_kinds()` yet (the registry entry +
│                     `run_analyze` dispatch land in `.8b.2`). 8 in-crate proofs;
│                     DUT byte-identical. **`node_drivers`** (`.9b.1`, the EIGHTH
│                     derived query): per-node **immediate (1-hop) driver adjacency**
│                     — `NodeDrivers { node, kind, op: Option<String>, width,
│                     drivers: Vec<NodeRef> }` + `NodeRef { node, kind, name }`;
│                     `module_node_drivers`/`design_node_drivers` + the
│                     `node_drivers_with` driver do a **single one-hop pass** over
│                     `m.nodes` (no transitive walk — the purest projection alongside
│                     `flop_reset_provenance`), surfacing each node's `GateOp` (new
│                     info no cone query carries) + its operands in **operand order**
│                     (not sorted — order is semantically meaningful) with resolved
│                     handles; `"node:<id>"` addressing (a leaf ⇒ known-but-empty).
│                     Not in `supported_query_kinds()` yet (joins with the
│                     `run_analyze` dispatch in `.9b.2`). 6 in-crate proofs;
│                     DUT byte-identical. **`node_readers`** (`.10b.1`, the NINTH
│                     derived query): per-node **immediate (1-hop) reader adjacency**
│                     — the **exact transpose of `node_drivers`** —
│                     `NodeReaders { node, kind, op: Option<String>, width,
│                     readers: Vec<NodeRef> }` (reusing `NodeRef`);
│                     `module_node_readers`/`design_node_readers` + the
│                     `node_readers_with` driver build a `BTreeMap<u32,BTreeSet<u32>>`
│                     reader index by transposing each `Gate`'s operands (readers
│                     sorted+deduped ascending — the `x & x` double-operand reader
│                     once; output-port/flop-`D` drives out of scope, so
│                     `B ∈ drivers(A) ⇔ A ∈ readers(B)`); `"node:<id>"` addressing
│                     (a node no gate reads ⇒ known-but-empty). Wired to the MCP
│                     surface in `.10b.2`: in `supported_query_kinds()` + the
│                     `run_analyze` dispatch (`module`/`design_node_readers`) + the
│                     `analyze_schema` enum + schema `1.21 → 1.22`; 5 in-crate proofs
│                     (incl. the transpose proof) + 2 mcp proofs; DUT
│                     byte-identical. **`instance_provenance`** (`.11b.1`, the TENTH
│                     derived query, the THIRD opaque-leaf boundary-opener — opens
│                     `Node::InstanceOutput`, the sibling of `.7`'s `MemRead` + `.8`'s
│                     `FsmOut`): for each child instance in a design's top,
│                     `InstanceProvenance { instance, module, role,
│                     output_support: Vec<SupportCone> }` — the support cone of each
│                     child output port built **inside the child module's graph** by
│                     reusing `build_cone` unchanged (only the walked `Module` changes:
│                     the child, not the top — the **first query that crosses the module
│                     boundary**, hence **Design-only**). `design_instance_provenance`
│                     descends via the `design.modules` name index +
│                     `format_instance_leaf_design`; `module_instance_provenance` is the
│                     degenerate no-child-defs case (instances with empty cones); a
│                     shared `instance_provenance_analysis` constructor + an
│                     `instance_role_str` helper; instance-**name** addressing
│                     (instances sorted by name; unknown ⇒ none). Wired to the MCP
│                     surface in `.11b.2`: in `supported_query_kinds()` + the
│                     `run_analyze` dispatch (`module`/`design_instance_provenance`) +
│                     the `analyze_schema` enum + schema `1.22 → 1.23`; 10 in-crate
│                     proofs (incl. the cross-boundary descent proof) + 2 mcp proofs;
│                     DUT byte-identical. The
│                     parallel-vec pattern
│                     now carries fourteen query kinds (`results`/`reach_results`/
│                     `flop_provenance`/`module_reachability`/`flop_dependencies`/
│                     `memory_provenance`/`fsm_provenance`/`node_drivers`/`node_readers`/
│                     `instance_provenance`/`instance_input_bindings`/`longest_path`/
│                     `node_reach`/`reach_path`),
│                     each a `skip_serializing_if` vec the `query` discriminates.
│                     **`instance_input_bindings`** (`.12b.1`, the ELEVENTH derived
│                     query, the **parent-side dual of `instance_provenance`** — the
│                     future extension `.11a` named): for each child instance in a
│                     design's top, `InstanceInputBindings { instance, module, role,
│                     input_bindings: Vec<InstanceInputBinding { port, driver: NodeRef }> }`
│                     — the parent node driving each child **input** port, read from
│                     `Instance.inputs` (driver resolved in the **top's** graph via
│                     `node_ref_of`; child def names the port, fallback `"port<id>"`).
│                     `design_instance_input_bindings` / `module_instance_input_bindings`
│                     (the latter **non-degenerate** — the parent driver lives in the
│                     bare module's own graph; the contrast with `instance_provenance`) +
│                     the shared `instance_input_bindings_analysis` constructor;
│                     instance-**name** addressing (instances sorted by name; bindings
│                     ascending child PortId). Wired to the MCP surface in `.12b.2`: in
│                     `supported_query_kinds()` + the `run_analyze` dispatch
│                     (`module`/`design_instance_input_bindings`) + the `analyze_schema`
│                     enum + schema `1.23 → 1.24`; 8 in-crate proofs (incl. the
│                     cross-boundary binding proof + the non-degenerate module-variant
│                     proof) + 2 mcp proofs; DUT byte-identical.
│                     **`longest_path`** (`.13b.1`, the TWELFTH derived query — the
│                     **witness for `output_support`'s scalar `cone_depth`** + the
│                     **transitive complement to `node_drivers`**): for a target (an
│                     output port / `"flop:<id>"`, the `output_support` namespace), one
│                     representative LONGEST combinational fan-in path —
│                     `LongestPath { target, depth, path: Vec<PathStep { node, op, width }>,
│                     leaf: Option<NodeRef> }` (every `PathStep` a `Gate`; the terminal
│                     leaf reuses `NodeRef`). `module_longest_path` / `design_longest_path`
│                     + the shared `longest_path_with` driver + `build_longest_path` (two
│                     pure passes — a `node_depth` memo = the recurrence `visit` returns,
│                     then a greedy max-child-depth descent, ties → smallest operand node
│                     id ⇒ a unique byte-stable path) + the `node_depth` helper + the
│                     `longest_path_analysis` constructor. Structural gate-depth NOT timing;
│                     the provable `longest_path(t).depth == output_support(t).cone_depth`.
│                     Wired to the MCP surface in `.13b.2`: in `supported_query_kinds()` +
│                     the `run_analyze` dispatch (`module`/`design_longest_path`) + the
│                     `analyze_schema` enum + schema `1.24 → 1.25`; 8 in-crate proofs (incl.
│                     the depth==cone_depth consistency proof + the deterministic tie-break
│                     proof) + 2 mcp proofs. DUT byte-identical.
│                     **`node_reach`** (`.14b.1`, the THIRTEENTH derived query — the
│                     **transitive complement to `node_readers`**, completing the
│                     node-addressed driver/reader × 1-hop/transitive 2×2 matrix; the
│                     node-addressed generalization of `input_reach` that **subsumes** the
│                     per-FSM/per-memory reach candidate): for a node addressed `"node:<id>"`,
│                     the transitive combinational fan-OUT — `NodeReach { node, kind, op,
│                     width, reaches_outputs, reaches_flops, fanout_targets }` (node-family
│                     header like `NodeReaders` + the `ReachResult` payload). `module_node_reach`
│                     / `design_node_reach` + the shared `node_reach_with` driver (transpose
│                     operands → reader index [the `node_readers_with` pass], forward-closure
│                     BFS from the target node, classify sinks = output ports whose driver ∈
│                     closure + flops whose `D` ∈ closure; register boundary automatic — a
│                     flop is not a `Gate` ⇒ no reader edge) + the `node_reach_analysis`
│                     constructor. Provable `node_reach("node:<PrimaryInput-of-i>") ==
│                     input_reach(i)`; sinks output ports + flop `D`s only (symmetric with
│                     `input_reach`). 8 in-crate proofs (incl. the node_reach↔input_reach
│                     consistency proof + the register-boundary proof + the instance-input-only
│                     boundary proof). Wired to the MCP surface in `.14b.2`: in
│                     `supported_query_kinds()` + the `run_analyze` dispatch
│                     (`module`/`design_node_reach`) in both arms + the vec-aware `-32602`
│                     guard + the `analyze_schema` enum + schema `1.25 → 1.26`; 2 mcp proofs.
│                     DUT byte-identical.
│                     **`reach_path`** (`.15b.1`, the FOURTEENTH derived query — the
│                     **forward-transitive WITNESS**: the forward complement to `longest_path`
│                     + the path-witness for `node_reach`): for a start node `"node:<id>"`, one
│                     representative LONGEST combinational fan-OUT path — `ReachPath { node,
│                     depth, path: Vec<PathStep>, sink: Option<String> }` (**reuses `PathStep`**;
│                     `sink` in the `output_support`/`longest_path` target namespace — an output
│                     port name / `"flop:<id>"`; the forward mirror of `LongestPath` with
│                     `target → node`, `leaf:NodeRef → sink:String`). `module_reach_path` /
│                     `design_reach_path` + the shared `reach_path_with` driver + `build_reach_path`
│                     (greedy forward descent along the max-`gate_reach_height` reader, ties →
│                     smallest reader id ⇒ a unique byte-stable path) + the `gate_reach_height`
│                     sink-aware forward-height memo (`if cont>0 {1+cont} else if drives_sink(g)
│                     {1} else {0}`) + the `drives_sink` / `pick_sink` helpers + the
│                     `reach_path_analysis` constructor. Structural gate-depth NOT timing; the
│                     register boundary automatic (a flop is not a `Gate`). Provable
│                     `reach_path(n).sink.is_some() == (node_reach(n).fanout_targets > 0)` +
│                     `sink ∈ node_reach`'s sink set + `depth == path.len()`. 8 in-crate proofs
│                     (incl. the reach_path↔node_reach consistency proof + the register-boundary
│                     proof + the leaf-direct-sink proof + the longest-chain proof + the
│                     deterministic tie-break proof). Wired to the MCP surface in `.15b.2`: in
│                     `supported_query_kinds()` + the `run_analyze` dispatch
│                     (`module`/`design_reach_path`) in both arms + the vec-aware `-32602` guard +
│                     the `analyze_schema` enum + schema `1.26 → 1.27`; 2 mcp proofs (incl. a live
│                     reach_path↔node_reach cross-check). DUT byte-identical.
│   └── coverage.rs   (`COVERAGE-STEERED-GENERATION.2b`, decision `0023`). The
│                     achieved-coverage **readout** — the read half of
│                     coverage-steered generation. `CoverageReadout {
│                     knob_fire_rates, category_fire_rates (maps of KnobCoverage
│                     { attempts, fires, fire_rate }), gate_kind_histogram,
│                     gate_operand_count_histogram, gate_depth_histogram }` +
│                     `module_coverage(&Metrics)` (a module) /
│                     `design_coverage(&[Metrics])` (the cross-child aggregate).
│                     Pure projection of the `Metrics` ANVIL already records
│                     (per-knob roll counters + construct histograms): SCHEMA-
│                     DERIVED, zero new truth (decision `0011` precedent). The
│                     one derived value is the empirical fire rate
│                     (`fires/attempts`) + its per-`KnobId::category` roll-up
│                     (mirrors the `SteeringConfig` per-knob + per-category
│                     model). `fire_rate` is a round-half-up integer-ppm quotient
│                     then one exact `u64 → f64 / 1e6` — byte-stable across
│                     evaluation contexts (a raw f64 division diverged by 1 ULP
│                     between call sites; the introspection doc must be
│                     byte-identical). Embedded in the default DUT document
│                     (`IntrospectionPayload::coverage_readout`) AND returned by
│                     the MCP `coverage` tool (same projection, no drift). 6
│                     in-crate proofs. DUT `.sv` byte-identical.
│                     `COVERAGE-STEERED-GENERATION.2c.1` adds the outer-loop
│                     **derive** step: `derive_steering_from_coverage(&CoverageReadout,
│                     &DeriveParams) -> SteeringConfig` — a pure read→config
│                     function (per category `weight = clamp(target_share /
│                     max(observed, eps), 0, max_weight)`, milli-quantized for
│                     byte-stability, neutral weights omitted). Not a filter / no
│                     generation ⇒ the feedback lives in the orchestration
│                     (`feedback_rules_first_generation`). +3 proofs.
├── mcp/             Read-only in-process MCP server
│   ├── mod.rs        (`AGENT-INTROSPECTION-MCP.4`). A dependency-light
│                     JSON-RPC 2.0 dispatcher (`McpServer::handle`, a pure
│                     `Value → Option<Value>`) over the MCP stdio transport
│                     (newline-delimited JSON). Exposes the deterministic
│                     generator as pure/safe **tools** (`generate`,
│                     `introspect`, `dump_config`) + **resources** (the cached
│                     `.sv` / introspection document, addressed by the
│                     content-addressed `run_id`, plus static `knobs`/`lanes`/
│                     `adapters` catalogs — the last being the
│                     `DOWNSTREAM-ADAPTER-EXPANSION.2a.2` `anvil://catalog/adapters`
│                     discoverability resource over `downstream::adapter_catalog()`).
│                     `plan_target` uses the ordinary artifact workload slot
│                     and shared structural planner. The report wraps the
│                     introspection document and registers the already rendered
│                     SystemVerilog through `cache_artifact_with_sv`. Stdio
│                     tests compare the report and resource bytes with the CLI.
│                     `.5.2` adds the controlled `validate` tool (a
│                     thin adapter over `downstream::validate`: parses the
│                     tool allow-list + `yosys_mode`, fixes the sandbox to the OS
│                     temp dir, audit-logs each call) and the read-only
│                     `anvil://audit/log` resource; the three original tools stay
│                     pure (no FS/exec). `.5.3` adds the controlled `minimize`
│                     tool (a thin adapter over `downstream::minimize` with the
│                     same guardrails + an optional `max_oracle_calls`,
│                     audit-logged); the shared `tools`/`yosys_mode` parsing is
│                     factored into `parse_validate_tools`/`parse_yosys_mode_arg`
│                     so `validate`/`minimize` cannot drift.
│                     **Current mechanism (`SHADOW-ENUMERATION-SWEEP.6`):** every
│                     agent-facing statement of the tool allow-list is **derived**
│                     from `downstream::adapters()` through the one
│                     `registered_adapter_ids() -> Vec<&'static str>` helper — the
│                     `tools` argument's JSON-schema `enum` in all four controlled
│                     tools, the `parse_validate_tools` unknown-tool error,
│                     `validate`'s tool description, and the server `instructions`.
│                     Those were seven hand-typed copies of the registry, two of
│                     which had already fallen behind it (the `instructions` named
│                     three adapters, `validate`'s description four, vs a registry
│                     of five); registering an adapter is now the only edit a new
│                     tool needs. Guarded by three derived tests, the schema one
│                     walking the emitted `tools/list` rather than the four sites by
│                     name. Earlier `.2b.1`/`.2c.1` notes below describe those enums
│                     as hand-updated, which is what those slices did at the time.
│                     `.6` adds the third
│                     MCP primitive — **prompts** (`prompts/list`/`prompts/get`,
│                     advertised in `initialize`): a fixed `PROMPTS` registry of
│                     `PromptSpec { name, description, args, render: PromptRender }`
│                     whose pure renderers instantiate the five agent-workflow
│                     chains (`find_downstream_bug`, `close_coverage_gap`,
│                     `minimize_reproducer`, `triage_tool_failures`,
│                     `explain_artifact`) over the *existing* tools/resources with
│                     sample-arg substitution; `prompts/get` validates name +
│                     string-arg type + required args (clean `-32602`). Prompts add
│                     no capability and no new truth. `AGENT-MCP-EXPANSION.2` adds
│                     the pure `coverage_gaps` tool (`project_coverage_gaps` /
│                     `load_coverage_report` / `coverage_gaps_projection`): it
│                     relays the already-computed `coverage_gaps` out of a recorded
│                     `tool_matrix_report.json` (inline `report` OR `report_path`),
│                     plus run metadata, tool pass/fail, and the dark `saw_*` facts
│                     — a `serde_json::Value` key projection (never mirrors the
│                     bin-private `CoverageSummary`), read-only (no generate / no
│                     spawn / no recompute), so the single gap computation stays in
│                     `tool_matrix` (decision `0005`). `AGENT-MCP-EXPANSION.3b`
│                     routes `generate`/`introspect` over the non-DUT lanes via a
│                     `lane` arg (default `dut`): `build_and_cache_lane` drives the
│                     umbrella `MicrodesignLane`/`FrontendLane`, `CachedArtifact`
│                     gains a `manifest`, `resources_read`/`resources_list` serve
│                     `anvil://artifact/<run_id>/manifest`, and
│                     `introspect::manifest_lane_document` builds the non-DUT
│                     envelope as a `Value` (keeping the typed DUT path
│                     byte-identical) that inlines the lane manifest under the
│                     schema's `microdesign_manifest`/`frontend_manifest` payload
│                     key (§5/§6.5) plus the `artifact.manifest` ResourceRef (§4);
│                     `content_run_id` was refactored to `content_run_id_for_knobs`
│                     so non-DUT scoped knobs (`n_params`/`n_children`) feed the
│                     content address (DUT output unchanged). Driven by the
│                     `anvil-mcp` bin; the whole protocol surface is unit-tested
│                     in-process. Separate target ⇒ default `anvil` build /
│                     `--artifact dut` unaffected.
│                     `SEMANTIC-INTROSPECTION-EXPANSION.2b.2` adds the pure
│                     `analyze` tool (`run_analyze`): a DUT-only derived-RELATION
│                     query over the IR graph (regenerates the `Module`/`Design`,
│                     dispatches by `query` kind, wraps the relation in a
│                     `DerivedAnalysisDocument`). `.3b.2` adds the `input_reach`
│                     branch (`module_input_reach`/`design_input_reach`) and
│                     `.4b.2` the `flop_reset_provenance` branch
│                     (`module_flop_provenance`/`design_flop_provenance`), and
│                     `.5b.2` the `module_reachability` branch
│                     (`module_module_reachability`/`design_module_reachability`,
│                     schema `1.6 → 1.7`) beside
│                     `output_support` (`{module,design}_support_cones`), with
│                     `.6b.2`/`.7b.2`/`.8b.2`/`.9b.2` adding the
│                     `flop_dependencies`/`memory_provenance`/`fsm_provenance`/`node_drivers`
│                     branches (`{module,design}_{flop_dependencies,memory_provenance,
│                     fsm_provenance,node_drivers}`, schema → `1.21`); the
│                     unknown-target test checks the result vec the query
│                     populates. Unknown `query`/`target` ⇒ `-32602`
│                     (JSON-RPC error, like `prompts/get`); the result is cached
│                     in a `CachedArtifact.analyses` map and served as
│                     `anvil://artifact/<run_id>/analysis/<query>` (added to
│                     `resources_list`/`resources_read`). No FS/spawn — pure.
│                     `COVERAGE-STEERED-GENERATION.2b` adds the pure `coverage`
│                     tool (`run_coverage`): DUT-only (rejects non-DUT like
│                     `analyze`), regenerates the artifact and reuses the
│                     `coverage_readout` already embedded in its introspection
│                     document (one projection, not two), wraps it in a
│                     `CoverageDocument`, caches the base artifact. No FS/spawn —
│                     pure. Registered in `tools/list`.
│                     `BUG-HUNT-ORCHESTRATION.2c` adds the controlled `hunt`
│                     tool (`run_hunt`): a thin shim over `anvil::hunt::run`
│                     parsing `seeds`/`minimize`/`max_oracle_calls`/`diff_sim`
│                     (shared `parse_max_oracle_calls`/`parse_hunt_seeds`/
│                     `parse_bool_arg` helpers; `run_minimize` now reuses
│                     `parse_max_oracle_calls`) + the same tool allow-list /
│                     OS-temp sandbox. `bundle_root = None` for MCP (no on-disk
│                     bundle — the agent reads artifacts from the cache);
│                     `publish_hunt_report` caches resources for available
│                     reproducers (original and minimized) and returns the
│                     report. Generator validation failures remain in the
│                     report without regeneration. One `hunt` audit record
│                     carries the sweep parameters, summary, and every
│                     finding's tool and detection kind. No
│                     introspection schema bump (the `HuntReport` is a tool
│                     result, not part of the introspection document).
│                     `ACCEPTANCE-DIVERGENCE-HUNTING.2d` adds the controlled
│                     `divergence` tool (`run_divergence`): a single-`(seed,cfg)`
│                     shim over `divergence::run` (same `tools`/`yosys_mode` input
│                     as `validate`), returning the `DivergenceReport`, caching the
│                     divergent `run_id` (only when `diverged`) so
│                     `anvil://artifact/<run_id>/{sv,introspection}` resolve, + a
│                     top-level `divergence` audit record. It also flips the
│                     `.2c.1` placeholder `divergence:false` in `run_hunt` to a
│                     real `divergence:bool` arg (the hunt-axis over MCP). No
│                     introspection schema bump (no new resource type).
│                     `resources/templates/list` uses the artifact URI builders
│                     and the same part constants that `resources/read` accepts.
│   ├── http.rs      (`AGENT-MCP-EXPANSION.4b`). The optional hand-rolled
│                     HTTP/1.1 POST transport beside stdio, re-exported as
│                     `mcp::serve_http` + `mcp::resolve_http_addr`. Pure framing
│                     helpers (`read_http_request` over `BufRead`,
│                     `write_http_response` over `Write`), the `Request` enum,
│                     `handle_http_connection` (one request per connection,
│                     ingress and reply deadlines, dispatch through the shared
│                     modern or legacy request handler). `serve_http` admits up
│                     to four connection workers. `McpServer` shares the cache,
│                     audit log and a workload slot across those workers. It
│                     serializes cached payloads after releasing the state lock.
│                     A current workload with a progress token uses SSE. A
│                     bounded event queue lets the connection relay progress
│                     and detect closure while the dispatcher waits for a tool.
│                     `resolve_http_addr` applies the loopback default
│                     (bare port ⇒ `127.0.0.1:port`; `IP:port` honored +
│                     non-loopback flag). NO new Cargo dependency (`std::net` /
│                     `std::io` / `std::time` / `std::thread`); focused HTTP tests
│                     include real-socket round-trips and shared admission checks.
│   ├── preview.rs   The opt-in generation preview's fixed DUT settings, input
│                     schemas, argument checks, and resource URI scope. The
│                     dispatcher keeps the current artifact in the worker cache.
│                     HTTP preview listeners require loopback.
│   ├── matrix.rs    Matrix plan and gate catalog projections over `matrix_plan`.
│                     `matrix_run` admits checked ordinary plans and returns
│                     a bounded report from an owned temporary workspace.
│   └── stdio.rs     An input reader handles cancellation notices while the
│                     dispatcher consumes an ordered, eight-message queue.
│                     Progress and responses are flushed as JSON-RPC lines.
├── matrix_scenarios.rs
│                     Matrix scenario sets and construction recipes.
│                     The CLI uses these for listings and corpus generation.
│                     Coverage checks use the same emission-count cases.
├── matrix_plan.rs    Matrix CLI option declarations, gate registry and
│                     checked seed and unit-count planning.
├── matrix_runner.rs  Matrix execution, checkpoints, report assembly,
│                     and the runner's regression tests. The ordinary run
│                     checks the request budget between units and returns
│                     its report in memory. The CLI writes its own report.
├── bin/
│   ├── anvil_mcp.rs Thin transport shell over `mcp::McpServer` (the `anvil-mcp`
│   │                target, `AGENT-INTROSPECTION-MCP.4`). Default: the stdio
│   │                dispatcher in `mcp::serve_stdio`, which reads JSON-RPC lines
│   │                and writes responses and opted-in progress. With the opt-in
│   │                `--http <addr>` flag (`AGENT-MCP-EXPANSION.4b`, hand-parsed,
│   │                no clap) it dispatches to `mcp::serve_http` instead
│   │                (loopback default + a non-loopback stderr warning). All
│   │                logic lives in `mcp`; this is transport selection only.
│   └── tool_matrix.rs Delegates to the library runner.
│                     **Gate registry (`SHADOW-ENUMERATION-SWEEP.3`,
│                     decision `0033`).** A gate is declared exactly
│                     once, in `matrix_plan.rs` as `GATES: &[GateSpec]` — `flag`,
│                     `enabled: fn(&Cli) -> bool`, `scenario_set`, and a
│                     `UnitFloor::{TotalAtLeast, PerScenario}` (the two
│                     unit shapes are modelled, not flattened: Phase
│                     1/2/3 specify a total corpus size, every later
│                     gate a per-scenario floor). `select_gate` and
│                     `build_plan` both use the same registry, so the scenario-set
│                     selection, the unit floor, the mutual-exclusion
│                     check and its message can no longer fall behind
│                     the flag set. Above all,
│                     `RunPlan.fail_on_coverage_gap` is now **derived** —
│                     `fail_on_coverage_gap || gate.is_some()` —
│                     where it used to be a fifteen-term disjunction
│                     whose omission left the coverage-gap `bail!`
│                     disarmed, i.e. **a gate that could not fail**
│                     (decision `0033` severity S3: its clean exit would
│                     be banked as a `0030` digest and cited). Deriving
│                     it from `ScenarioSet` instead was evaluated and
│                     rejected — `--phase1-gate` maps to
│                     `ScenarioSet::Default`, so that form would have
│                     silently disarmed the Phase 1 gate. The table
│                     itself cannot fall behind the CLI:
│                     `every_cli_gate_flag_is_registered` derives the
│                     expected flag set from clap's own `Cli` metadata
│                     (no second hand-written list), and three sibling
│                     guards pin distinct scenario sets, the
│                     arms-the-gate + raises-units invariant per gate
│                     (turning each flag on through `Cli::try_parse_from`,
│                     which also proves the `flag` strings are real), and
│                     the `MatrixReport` gate-field coverage.
│                     `MatrixReport` derives `Default` solely for that
│                     last test; the run path still fills every field.
│                     Repo-owned downstream-tool matrix harness. Its
│                     Verilator/Yosys/iverilog invocation primitives now live
│                     in `anvil::downstream` (`AGENT-INTROSPECTION-MCP.5.1`);
│                     the binary `use`s them and keeps the scenario/coverage/
│                     resume/report orchestration.
│                     Builds a curated scenario set over
│                     construction strategy, identity mode,
│                     factorization level, and two stress profiles;
│                     generates per-scenario corpora, runs Verilator
│                     and Yosys, optionally compiles/elaborates with
│                     Icarus Verilog, writes per-module
│                     `.module-report.json` checkpoints plus the final
│                     `tool_matrix_report.json`, aggregates
│                     metrics/coverage facts, and exits non-zero on
│                     tool failures. `--phase1-gate` lifts the run to
│                     >=1000 total modules with coverage-gap failure
│                     enabled; `--resume` reuses compatible
│                     per-module checkpoints, now with a same-binary
│                     fast path that restores generator RNG state from
│                     saved generator checkpoints when the runtime
│                     fingerprint and emitted-`sv` hash still match,
│                     and bootstraps older trees from saved `.sv`
│                     artifacts otherwise. Also doubles as the first
│                     executable "axis matrix" proof surface.
│                     Yosys is now a first-class harness axis too:
│                     `--yosys-mode <without-abc|with-abc|both>`
│                     selects the current stable `synth -noabc`
│                     baseline, the explicit ABC-enabled
│                     `synth -noabc; abc -script "+strash;dretime;map"; opt -fast; check`
│                     harness path, or both as separate sub-runs per
│                     file. `--iverilog-compile` shells
│                     `iverilog -g2012` and records a warning-clean
│                     compile/elaboration result without running a
│                     testbench. `--phase2-share-gate` now adds the
│                     repo-owned representative `share_prob`
│                     sweep, and its report records a normalized
│                     `share_sweep` summary so stronger sharing can be
│                     proven even when the raw shared-node count falls
│                     because the graph itself is collapsing.
│                     Current recorded real frontiers: 365 clean
│                     modules on the older no-ABC gate; a historical
│                     372-checkpoint / 373-emitted-file both-mode tree
│                     (`r18`) with zero warning artifacts; the later
│                     historical `r20` tree at 570 completed
│                     checkpoints / 571 emitted `.sv` files; and the
│                     completed current-code both-mode tree (`r21`) at
│                     1005 completed checkpoints / 1005 emitted `.sv`
│                     files, also warning-clean throughout. The
│                     completed current-code Phase 2 share-sweep tree
│                     (`anvil-tool-matrix-phase2-share-r1`) adds
│                     216 warning-clean modules over the 18-scenario
│                     representative sharing matrix.
│                     Because `--resume` is intentionally byte-stable,
│                     later proof-driven `.sv` changes turn old trees
│                     into evidence only; `r18` and `r20` are
│                     historical while `r21` matches current code. The
│                     whole saved `r21` bank now carries the newer
│                     fast-resume metadata too, so future same-binary
│                     resumes on that tree can restore generator state
│                     directly instead of replaying the old checkpoints
│                     again.
│
├── ir/
│   ├── mod.rs        Re-exports `types::*`, `compact::*`, and validate.
│   ├── types.rs      Core types: Module, Port, Direction, Node, GateOp,
│   │                 Flop, ResetKind, DepSet, Design, KnobId,
│   │                 KnobRollCounters. GateOp derives Hash (dedup key).
│   │                 Node kinds: PrimaryInput / Constant / FlopQ / Gate.
│   │                 Module carries construction-time dedup tables:
│   │                 gate_instances: HashMap<(GateOp, Vec<NodeId>,
│   │                 u32), Vec<NodeId>>, const_instances:
│   │                 HashMap<(u32, u128), Vec<NodeId>>, per-module
│   │                 knob mirrors (`max_ast_instances`,
│   │                 `mux_arm_duplication_rate`,
│   │                 `operand_duplication_rate`,
│   │                 `identity_mode`,
│   │                 `factorization_level`), and live counters for
│   │                 block-builds / factorization / sequential-merge /
│   │                 compaction / knob rolls.
│   │                 API: intern_gate(op, operands, width, deps) →
│   │                 (NodeId, is_new) and intern_constant(width,
│   │                 value) → (NodeId, is_new). intern_gate runs the
│   │                 full currently-implemented factorization ladder:
│   │                 associative flattening → commutative sort →
│   │                 constant folding → peephole rewrites → AST-cap
│   │                 CSE, with `identity_mode = Relaxed` forcing the
│   │                 effective level to None and bypassing dedup
│   │                 entirely.
│   │                 Both methods emit `trace_verbose!` 🔗 new /
│   │                 ♻️ reuse events.
│   ├── compact.rs    Post-construction IR finalization helpers.
│   │                 `merge_equivalent_flops(&mut Module)` is a
│   │                 conservative post-drain state-sharing pass:
│   │                 under `identity_mode = NodeId` with effective
│   │                 level `>= Cse`, flops collapse when their
│   │                 D-cones are proven equal over the same canonical
│   │                 leaf endpoints by the current proof subset:
│   │                 normalized structural signature first, plus a
│   │                 bounded semantic signature for small-support
│   │                 cones (`width`, reset, and endpoint-aware proof;
│   │                 up to 12 endpoint-support bits only inside the
│   │                 current node/work budget).
│   │                 Different endpoint variables do not merge.
│   │                 `merge_equivalent_gates(&mut Module)` is the
│   │                 first live bounded `e-graph` fragment:
│   │                 under `identity_mode = node-id` and effective
│   │                 `EGraph`, small-support combinational cones
│   │                 proven equal over the same canonical leaf
│   │                 variables collapse to one gate; tiny 12-bit
│   │                 support cones are admitted only when
│   │                 assignment-count × cone-node-count stays within
│   │                 the old 10-bit work envelope. Then
│   │                 `merge_equivalent_flops(&mut Module)` applies
│   │                 the analogous endpoint-aware proof discipline
│   │                 to flop state elements. The opt-in
│   │                 `merge_bisimilar_flops(&mut Module)`
│   │                 (`IDENTITY-DEEPENING.2b`, gated on
│   │                 `Module::bisimulation_flop_merge` +
│   │                 node-id / e-graph) then runs a bounded
│   │                 greatest-fixpoint partition refinement that merges
│   │                 flops proven sequentially equivalent up to a state
│   │                 correspondence (e.g. mutually-recursive registers):
│   │                 it threads a `FlopQ -> class rep` quotient through
│   │                 the same proof functions and reuses the shared
│   │                 `finalize_flop_merge` rewrite the exact pass now
│   │                 also calls; resetless flops are excluded (no reset
│   │                 base case); default-off / byte-identical. Its
│   │                 bucket -> refinable-partition -> greatest-fixpoint
│   │                 refinement core is factored into the non-mutating
│   │                 `bisimulation_partition(&Module) -> Option<Vec<Vec<FlopId>>>`
│   │                 helper (`IDENTITY-DEEPENING.3b.2a`); `merge_bisimilar_flops`
│   │                 keeps its collapse + `finalize_flop_merge` tail and stays
│   │                 byte-identical. The cross-module whole-leaf-module
│   │                 sequential-equivalence proof
│   │                 `modules_sequentially_equivalent(&Module, &Module) -> bool`
│   │                 (`IDENTITY-DEEPENING.3b.2b.1`) reuses that helper on a
│   │                 temporary combined module (`build_combined_module`, A's and
│   │                 B's primary inputs unified by `(PortId, width)`): it runs the
│   │                 bisimulation partition on the union state, then proves every
│   │                 output drive cone equal under the final quotient. Pure /
│   │                 non-mutating; consumed by `dedup_sequential_modules`.
│   │                 `merge_equivalent_fsms(&mut Module)` applies it
│   │                 to deterministic generated FSM blocks with
│   │                 matching selector proof, encoding, transition
│   │                 table, Moore-output table, and output width.
│   │                 `fold_proven_gates(&mut Module)`
│   │                 keeps the general cleanup exact prover tiny-only,
│   │                 but still revisits compare gates with the bounded
│   │                 unsigned-compare proof and shift gates with a
│   │                 bounds-only exact check, so large-endpoint
│   │                 `x >= 0` or `1 >> rhs` tautologies do not leak
│   │                 through.
│   │                 `compact_node_ids(&mut Module)` now
│   │                 BFSes from output drives, discovers live flops
│   │                 through actually-consumed `FlopQ` leaves, drops
│   │                 unreachable nodes plus dead flops, remaps
│   │                 surviving NodeIds / FlopIds and virtual flop/FSM
│   │                 deps, and rebuilds dedup tables. Called from
│   │                 `gen::module::generate_leaf_module`; counts are
│   │                 surfaced as `Metrics::semantic_gates_merged`,
│   │                 `Metrics::flops_merged`,
│   │                 `Metrics::bisimulation_flops_merged`,
│   │                 `Metrics::fsms_merged`, and
│   │                 `Metrics::nodes_compacted`.
│   └── validate.rs   Module invariant checker: operands and drive
│                     roots defined, drive count == 1, flop ids dense,
│                     flop-held NodeIds live, canonical
│                     `Flop.q <-> Node::FlopQ` backrefs, dep-set
│                     non-empty, and per-gate arity + operand-width +
│                     output-width rules for every GateOp variant.
│                     Also exports `validate_design(&Design)` for
│                     design-level hierarchy checks (top exists,
│                     child modules exist, bindings are complete,
│                     output exposure is complete, acyclic module
│                     graph). Has inline unit tests covering valid
│                     and invalid hand-built IRs.
│   ├── dedup.rs      Opt-in hierarchy module identity passes:
│                     `dedup_modules` collapses structurally-identical
│                     Module definitions by canonical signature;
│                     `dedup_semantic_modules` collapses non-top
│                     pure-combinational, state-free concrete modules
│                     by a bounded whole-module truth-table proof
│                     (same PortId/width interface, <=12 input-support
│                     bits, <=128 reachable nodes). The semantic proof
│                     covers instance-free modules plus bounded
│                     pure-combinational wrappers whose children are
│                     also inside the proof boundary; it keeps leaves
│                     and wrappers in separate proof classes and skips
│                     ancestor/descendant wrapper merge groups.
│                     `dedup_sequential_modules` (`IDENTITY-DEEPENING.3b.2b.1`,
│                     opt-in `Config::hierarchy_sequential_module_dedup`,
│                     node-id / e-graph) is the sequential generalization: it
│                     collapses stateful flops-only leaf modules proven
│                     observationally equivalent by the cross-module
│                     bisimulation `compact::modules_sequentially_equivalent`,
│                     grouping candidates with a cheap structural pre-filter
│                     (interface + flop multiset) and greedy-by-representative
│                     grouping (sound because sequential equivalence is
│                     transitive). That grouping is factored into a
│                     non-mutating `group_sequentially_equivalent_modules`
│                     (`IDENTITY-DEEPENING.3b.2b.2a`) shared by the pass and
│                     the `DesignMetrics` sequential proof metric, so the
│                     metric's counted duplicate pairs are exactly what the
│                     pass collapses. All three rewrite Instance.module
│                     references to the survivor and, after a real merge, prune
│                     definitions that were reachable before dedup but
│                     are no longer reachable from the design top.
│                     No-merge calls and pre-existing
│                     under-instantiation are not reachability-pruned.
│   ├── param.rs      Phase 5 parameterization helpers
│   │                 (`PHASE-5-PARAMETERIZATION`): `WidthExpr` /
│   │                 `ParamEnv` resolution behind the IR's
│   │                 `Instance.param_bindings`, supporting rules-first
│   │                 width-generic parameterizable leaves and per-instance
│   │                 `#(.W(v))` overrides with resolved-width validation.
│   └── aggregate.rs  Phase 5b synthesizable-aggregate layout
│                     (`PHASE-5B-AGGREGATES`): the `Default`-able
│                     `Module.aggregate_layout` annotation
│                     (`AggregateLayout`/`AggregateKind`/`AggregateGroup`)
│                     consulted only by the emitter for the packed-`struct`
│                     (and `ArrayPacked`) boundary projection; flat IR /
│                     validators / dedup untouched, so the projected twin
│                     dedup-collapses and the default path stays
│                     byte-identical.
│
├── gen/
│   ├── mod.rs        Generator struct (rng + cfg + next_module_index),
│   │                 generate_module(), generate_design(). Depth 0
│   │                 still routes into the mature leaf-module lane;
│   │                 hierarchy dispatches to either the legacy exact
│   │                 depth-1 wrapper lane or the newer bounded
│   │                 recursive lane. `generate_design` runs opt-in
│   │                 structural module dedup, then opt-in bounded
│   │                 semantic module dedup only under node-id/e-graph,
│   │                 before parameter/aggregate/multi-clock projection.
│   │                 The multi-clock and aggregate projections both SKIP
│   │                 instantiated modules (PHASE-4-HIERARCHY.4 / .2.1):
│   │                 each changes a module's port surface, and both run
│   │                 AFTER the planner has bound every instance's inputs.
│   ├── module.rs     Leaf-module top-level generator: pick port counts,
│   │                 pick widths, seed signal pool with primary inputs,
│   │                 build a cone per primary output. Dispatches on
│   │                 cfg.construction_strategy: Sequential/Shuffled
│   │                 use the recursive build_cone_with_retry path;
│   │                 Interleaved (default) + the deprecated
│   │                 GraphFirst alias both delegate to
│   │                 `cone::build_outputs_interleaved` (frame machine).
│   │                 Drives recorded in declaration order regardless.
│   │                 Finalisation after flop drain: summarize
│   │                 `Flop.mux` metadata to drop dead operand refs,
│   │                 bounded semantic gate merge at the live
│   │                 `EGraph` fragment, endpoint-aware flop merge,
│   │                 orphan audit before compaction,
│   │                 `compact_node_ids`, post-compaction orphan audit,
│   │                 shrink surviving primary inputs to the highest
│   │                 live bit, then prune dead data-input ports from
│   │                 the emitted surface. This is still the Phase
│   │                 1/2/3 leaf kernel; hierarchy composes above it
│   │                 rather than collapsing inter-module generation
│   │                 into it. `m.semantic_gates_merged`,
│   │                 `m.flops_merged`, `m.fsms_merged`, and `m.nodes_compacted`
│   │                 record the removal counts.
│   ├── hierarchy.rs  Current Phase 4 planner. Keeps the legacy exact
│   │                 depth-1 wrapper lane alive, and also lands a
│   │                 bounded recursive lane driven by
│   │                 `min_hierarchy_depth..=max_hierarchy_depth` and
│   │                 `min_child_instances_per_module..=max_child_instances_per_module`.
│   │                 The recursive lane now keeps every leaf depth
│   │                 inside the requested interval, can mix
│   │                 shallow/deep branches when the interval is open
│   │                 and the structure allows it, chooses each
│   │                 non-leaf module's child count inside the
│   │                 requested interval. Both hierarchy
│   │                 lanes now also expose explicit child sourcing
│   │                 (`library` vs `on-demand`), and both build real
│   │                 parent-side logic over child `InstanceOutput`
│   │                 leaves and parent data ports, including mixed
│   │                 parent-port / child-output parent outputs,
│   │                 sibling-routed child-input binding,
│   │                 parent-composed child-input cones, registered
│   │                 child-input routes, and optional local parent
│   │                 flops. Exact-depth recursive profiles now also
│   │                 prove helper-through-state parent-composed,
│   │                 direct sibling, direct registered sibling,
│   │                 multi-stage direct registered sibling, registered
│   │                 parent-composed, and multi-stage registered
│   │                 parent-composed helper routes below the top parent.
│   │                 First-class helper
│   │                 instantiation inside
│   │                 parent cone choice is now live for parent-composed
│   │                 child-input cones, direct sibling routes, direct
│   │                 registered sibling-route D inputs, registered
│   │                 child-input D cones, and parent-output cones,
│   │                 with an explicit per-parent budget. Opt-in
│   │                 module-dedup identity is live through
│   │                 `ir/dedup.rs`; broader helper placement beyond
│   │                 those routes and deeper hierarchy equivalence
│   │                 remain open.
│   ├── cone.rs       Fanin-cone recursion + interleaved frame machine
│   │                 (strategy core). `CONE-DECOMPOSITION` split the former
│   │                 5551-line file into a `cone/` submodule dir. `cone.rs`
│   │                 holds build_cone_with_retry, build_outputs_interleaved,
│   │                 process_signal_frame, deliver, build_cone, roll_knob,
│   │                 node_budget_reached, the SignalFrame/GateFrame frames,
│   │                 the FlopWorklist alias) plus the inline tests. Each
│   │                 submodule is re-exported via `pub(crate) use <sub>::*`
│   │                 so callers share the `crate::gen::cone` namespace.
│   ├── cone/semantic.rs   value-set / unsigned-bounds / exact-value proofs.
│   │                     Addition and multiplication use checked interval endpoints.
│   │                     A possible wrap falls back to the full output-width range.
│   │                     Cleanup can use covering bounds for OR and XOR.
│   │                     An XOR bound includes any remaining constant operand.
│   │                     For a slice, project enumerated source values once.
│   │                     A wider source within the proof limit gives an exact slice or its full domain.
│   │                 (pure `&Module` analysis; ~1360 lines).
│   ├── cone/primitives.rs IR gate makers (make_constant/_eq_const/_mux/
│   │                 _and/_mul/_sub/_nary_add/_nary_mul, build_comparison_gate,
│   │                 replicate_to_width).
│   ├── cone/terminals.rs  terminal/pool selection + gate-shape policy
│   │                 (pick_terminal[_dep_bearing], make_width_adapter,
│   │                 pick_gate, input_widths_for, anti-collapse, try_share,
│   │                 node_deps).
│   ├── cone/flops.rs      flop D-cone drains + assemblers (drain_flop_worklist
│   │                 + one_hot/encoded, assemble_flop_d_*, build_flop_leaf,
│   │                 pick_reset_value, ceil_log2, pick_mux_arm_count).
│   ├── cone/motifs.rs     structured block/motif builders (comb-mux / case /
│   │                 casez / for-fold, priority encoder,
│   │                 linear-combination, shift, comparand, or_reduce_terms).
│   │                 `dynamic_decision_operand` (UNUSED-BITS-OF-SIGNAL.4a1,
│   │                 decision 0122): refuses a `Node::Constant` as the
│   │                 decision operand of the three RECURSIVE structured
│   │                 builders — the emitter's own fold condition, tested one
│   │                 statement before the arms are built. Knob
│   │                 `dynamic_decision_operand_prob`, default 0.0, guarded
│   │                 `> 0.0` so the default draws nothing from the RNG.
│   │                 Necessary but NOT sufficient: the post-construction
│   │                 proof passes re-create the condition (0122 §(A), .4a1a).
│   ├── cone/snapshot.rs   construction-snapshot rollback machinery.
│   │                 Public: FlopWorklist alias, build_cone_with_retry,
│   │                 build_outputs_interleaved, drain_flop_worklist,
│   │                 build_cone.
│   │                 build_cone branches: flop block (build_flop_leaf),
│   │                 comb-mux block (build_comb_mux / *_one_hot /
│   │                 *_encoded), operator gate (pick_gate +
│   │                 input_widths_for). Both block branches pick
│   │                 style and arms via the shared min/max_mux_arms
│   │                 knob.
│   │                 Per-flop drain: drain_flop_one_hot, drain_flop_encoded.
│   │                 Helpers: build_flop_leaf, pick_reset_value,
│   │                 pick_mux_arm_count (M ∈ {0, 2..=max}),
│   │                 ceil_log2, assemble_flop_d_one_hot, assemble_flop_d_encoded,
│   │                 make_constant, make_eq_const, make_mux,
│   │                 replicate_to_width, make_and,
│   │                 make_none_selected, or_reduce_terms,
│   │                 try_share (DAG-sharing operand picker),
│   │                 pick_terminal (with lazy width-adapter fallback
│   │                 and exclusion filter), make_width_adapter, pick_gate,
│   │                 input_widths_for, violates_anti_collapse, node_deps.
│   │                 Q is a leaf in the current cone; D opens either
│   │                 a direct cone (M=0), a one-hot OR-of-masks mux
│   │                 (M>=2, OneHot), or a chained-ternary encoded
│   │                 mux (M>=2, Encoded) via the worklist. Comb muxes
│   │                 use the same two shapes minus any Q-feedback term.
│   │                 DAG sharing: per-operand `share_prob` decides
│   │                 share-vs-recurse; internal gates enter the pool
│   │                 as they are built.
│   │                 Width-adapter detail: non-multiple up-width
│   │                 adaptation now builds an exact-width Concat
│   │                 (`{src[rem-1:0], src, ...}`) instead of an
│   │                 oversized replicated Concat plus a low Slice,
│   │                 eliminating dead high bits in emitted SV.
│   │                 Interleaved strategy: build_outputs_interleaved
│   │                 + process_signal_frame + deliver with a
│   │                 SignalFrame queue and a GateFrame in-flight
│   │                 table. Gates finalize when their last operand
│   │                 resolves. Blocks (flop, comb-mux) still build
│   │                 synchronously within one frame step.
│   │                 GraphFirst strategy: retired. The CLI variant
│   │                 is routed to Interleaved. Original phase-1
│   │                 speculative pool growth produced 13–27 %
│   │                 orphan gates per module (Rule 18 violation).
│   │                 The Rust speculative builder and its pool-only
│   │                 helpers were removed by TRUST-HARDENING.19c.
│   │                 build_cone snapshot/rollback: before operand
│   │                 construction, build_cone snapshots m.nodes,
│   │                 m.flops, pool, worklist, gate_instances, and
│   │                 const_instances. On anti-collapse rejection the
│   │                 snapshot is fully restored — operand sub-trees
│   │                 built speculatively never become orphans.
│   │                 process_signal_frame anti-collapse fallback:
│   │                 the interleaved frame machine can't snapshot
│   │                 per-gate (siblings committed already) so it
│   │                 reuses one of the existing operands as the
│   │                 result NodeId instead of calling pick_terminal
│   │                 (which would create a fresh orphan-prone node).
│   │                 Dep-bearing terminal picker:
│   │                 pick_terminal_dep_bearing(g, m, pool, width,
│   │                 exclude) — returns only a dep-bearing matching-
│   │                 width pool entry or a dep-bearing width-adapter.
│   │                 Panics if the pool has no dep-bearing entry
│   │                 (invariant violation). Used by dynamic selectors,
│   │                 output repair, and hierarchy source selection.
│   │                 Generator-side comparison cleanliness is also
│   │                 enforced here: `obvious_unsigned_compare_result`
│   │                 combines unsigned bounds with an exact
│   │                 finite-set proof engine that is now both
│   │                 budgeted and support-capped (up to 8 bits wide,
│   │                 current endpoint-support cap = 3).
│   │                 Coefficient motif: when pick_gate returns
│   │                 Add/Sub/Mul and coefficient_prob fires,
│   │                 build_linear_combination_{recursive,pool}
│   │                 assembles a compound tree via
│   │                 assemble_add_linear_combination /
│   │                 assemble_sub_linear_combination /
│   │                 assemble_mul_linear_combination.
│   │                 Constant shift-amount motif: when pick_gate
│   │                 returns Shl/Shr and const_shift_amount_prob
│   │                 fires, build_shift_const_amount emits
│   │                 `value OP const` with a pick_shift_amount
│   │                 literal clamped to [0, W-1].
│   │                 The pipeline test and seed-margin probe require
│   │                 a complete sized hexadecimal or binary shift amount.
│   │                 Controls cover a literal value with a variable amount.
│   │                 Shl/Shr added to pick_gate's new shifts bucket
│   │                 (weight gate_shift_weight, default 1);
│   │                 disabled at target_width == 1.
│   │                 Constant comparand motif: when pick_gate returns
│   │                 a comparison op (Eq/Neq/Lt/Gt/Le/Ge) and
│   │                 const_comparand_prob fires,
│   │                 build_comparison_const_comparand emits
│   │                 `lhs_signal OP const` — LHS from the usual path,
│   │                 RHS a literal drawn from
│   │                 [min_comparand, max_comparand] clamped to
│   │                 [0, 2^K-1]. Additive to signal-vs-signal
│   │                 comparisons.
│   │                 Priority-encoder block: when
│   │                 priority_encoder_prob fires at a compatible
│   │                 target width (ceil_log2(N) == W for some N in
│   │                 [min_mux_arms, max_mux_arms]), emits a chained
│   │                 ternary over N 1-bit requests:
│   │                 req_0 ? 0 : req_1 ? 1 : ... : 0. Skipped (fall
│   │                 through to gate path) when no compatible N.
│   └── pool.rs       SignalPool: list of (node, width, deps) entries. `deps` is a
│                     COPY taken at add time and is a stale index after any in-place
│                     node rewrite; admissibility reads the node (`0125`).
│                     Methods: add, of_width, iter, is_empty.
│                     Cloneable for snapshot/rewind during retry.
│
└── emit/
    ├── mod.rs        Re-exports to_sv, to_sv_in_design, to_sv_design and
    │                 their `*_versioned(.., SvVersion)` counterparts.
    └── sv.rs         IR → String pretty-printer. Assumes invariants hold.
                      `to_sv*` entry points delegate to `to_sv*_versioned`
                      with `SvVersion::default()` (Sv2012), so existing
                      callers are byte-identical; `sv_version` threads to
                      `to_sv_with_modules` as the down-gating capability
                      bound, consulted via `SvVersion::permits` at
                      version-distinctive construct sites (none yet — the
                      whole subset is 1800-2012-valid, so every target is
                      byte-identical today; SV-VERSION-TARGETING.2b.1).
                      No validation. Fixed 4-space indent. Naming:
                      build_names walks m.nodes once, assigns each
                      Gate node a `<kind>_<per-kind-counter>` name
                      (and_0, mux_3, etc.); flops are flop_<id>;
                      instance outputs are `instout_<instance>_<port>`;
                      non-gate nodes resolve via node_ref. Now emits
                      real child-module instantiations too when given
                      design context. See Rule 12 in
                      book/src/structural-rules.md.
```

## Dependency direction
```
main  →  lib  →  gen  →  ir
                  │       ↑
                  ↓       │
                 emit ────┘
```

`ir` is a leaf. `gen` and `emit` both depend on `ir` but not on each other. This permits independent unit-testing of `emit` against hand-built IRs.

## Phase coverage map

| Phase | Status        | Code touched | Notes |
|-------|---------------|--------------|-------|
| 0 — Scaffolding              | done         | All files (initial) | Historical scaffold landed; current HEAD builds/tests/lints/formats clean again (see Build hygiene). |
| 1 — Single-module MVP        | done         | `gen/cone.rs`, `gen/module.rs`, `emit/sv.rs`, `gen/pool.rs`, `ir/types.rs`, `ir/compact.rs`, `metrics.rs` | Combinational + sequential cone recursion functional; flop worklist drained; `always_ff` emitted; single CLK + single RST_N (async). 22 structural rules enforced (Rules 1-22). Zero orphans restored at module finalisation via Rule-18 construction discipline plus `compact_node_ids`; final compaction now also drops dead flops whose `Q` is never observed, and the emitted input surface is trimmed to live ports/bits. Factorization ladder is live through a bounded `EGraph` fragment, with post-construction semantic gate merging for small-support cones, post-remap associative re-normalisation on the settled graph, a late mixed-associative-constant cleanup pass on that same settled graph, endpoint-preserving post-drain flop merging, deterministic generated-FSM block merging under `identity_mode = node-id`, strict Add/Mul remap-pruning under `operand_duplication_rate < 1.0`, a final exact-value cleanup pass (`fold_proven_gates`) for downstream-tool cleanliness that keeps the general exact prover tiny-only (width <= 8, support <= 12 bits, <= 3 canonical leaf endpoints, and the cleanup node/work budget) while still revisiting compare gates with the bounded unsigned-compare proof and shift gates with a bounds-only exact check, plus a tiny-domain rhs fallback for shift overshift proofs when narrow boolean-mask arithmetic keeps the rhs domain small even though the whole cone is large. Exit gate now closed locally via `anvil-tool-matrix-phase1-real-r21/tool_matrix_report.json` (1005 modules, `coverage_gaps = []`, 1005/0 in Verilator and both repo-owned Yosys modes). |
| 2 — Sharing                  | done         | `gen/cone.rs`, `ir/types.rs`, `ir/compact.rs` | Per-operand `share_prob` hook wired; internal gates enter the pool as they are built. Construction-time CSE (Rule 21) + operand-uniqueness (Rule 8 extended) + commutative normalization (Rule 21b) + associative flattening + constant folding + peephole rewrites all enforced via `intern_gate`; the live bounded `EGraph` fragment now merges small-support combinational cones post-construction under `identity_mode = node-id`, duplicate flops and deterministic generated FSM blocks merge post-drain when they are proven equal over the same canonical leaf endpoints by the same proof discipline, and all four settled combinational passes prune aliases that would introduce repeated strict Add/Mul operands. Final compaction cleans orphaned intermediates and dead state from these rewrites. Exit gate now closed locally via `anvil-tool-matrix-phase2-share-r1/tool_matrix_report.json` (216 modules, `coverage_gaps = []`, 216/0 in Verilator and both repo-owned Yosys modes). The representative sweep proves controllability with normalized `shared_node_fraction` rather than raw shared-node count, because stronger reuse collapses total node count. |
| 3 — Structured combinational | done         | `gen/cone.rs`, `ir/types.rs`, `emit/sv.rs`, `ir/validate.rs`, `metrics.rs`, `bin/tool_matrix.rs`, `ir/compact.rs` | Priority-encoder block (Rule 17), combinational mux block (Rule 15), procedural case-mux block (`always_comb case` for dynamic selectors, continuous `assign` for constant selectors), procedural casez-mux block (`always_comb casez` with non-overlapping wildcard patterns for dynamic selectors, continuous `assign` for constant selectors), structured bounded `for`-fold blocks (`always_comb` + `for (int i = 0; i < N; i++)` over packed chunks for dynamic sources, continuous `assign` for constant sources), generic selectable `Slice` / variadic `Concat`, coefficient motif, both shift-amount paths (`const_shift_amount_prob` plus the ordinary variable-amount path), const-comparand motif, and reduction-category gate picking are all landed. The dedicated structured-surface closure gate now exists in `tool_matrix` as `--phase3-structured-gate`, and it is closed locally via `anvil-tool-matrix-phase3-structured-r4/tool_matrix_report.json` (210 modules, `coverage_gaps = []`, 210/0 in Verilator and both repo-owned Yosys modes). The runtime hotspot that surfaced while proving that gate was addressed at the real seam: large settled cones with tiny support now skip semantic merge proofs and fall back to structural proof instead of stalling in `semantic_cone_proof`. |
| 4 — Hierarchy                | done         | `gen/hierarchy.rs`, `ir/types.rs`, `ir/compact.rs`, `ir/validate.rs`, `ir/dedup.rs`, `emit/sv.rs`, `main.rs`, `metrics.rs`, `bin/tool_matrix.rs` | Closed `2026-05-16` (`PHASE-4-HIERARCHY.3` scope-cut against explicit ROADMAP exit criteria; closing artifact r87). Has the legacy exact depth-1 wrapper planner and bounded recursive planner. The wrapper lane exercises exact, reuse, and under-instantiation profiles via `num_child_instances`; the recursive lane uses `min_hierarchy_depth..=max_hierarchy_depth`, `min_child_instances_per_module..=max_child_instances_per_module`, and optional per-depth child-instance overrides. Both lanes expose explicit `hierarchy_child_source_mode = library \| on-demand`, parent-side output cones over child instance outputs plus parent data ports, sibling-routed and parent-composed child-input binding, registered sibling and registered parent-composed binding through parent-local flops, parent-local child-input cones, optional local parent flops, and parent-cone helper instances for child-input, sibling-route, registered-D, and parent-output sources. The recursive lane now proves helper-through-state parent-composed routing, direct sibling helper routing, direct registered sibling helper routing, multi-stage direct registered sibling helper routing, registered parent-composed helper D-cone routing, registered parent-composed helper D-cone routing with mixed parent-port support, multi-stage registered parent-composed helper routing, parent-output helper routing, parent-output helper routing with mixed parent-port support, stateful parent-output helper routing, stateful parent-output helper routing with mixed parent-port support, unregistered parent-composed helper child-input routing with mixed parent-port support, stateful parent-composed helper child-input routing with mixed parent-port support, direct registered sibling mixed-support routing, recursive non-top direct registered sibling mixed-support routing, recursive non-top no-helper parent-port-composed output routing, recursive non-top stateful no-helper parent-port-composed output routing, recursive non-top stateful no-helper unregistered parent-composed mixed-support child-input routing, recursive non-top parent-local flops as a first-class gated coverage fact, recursive parent-local flops gated at exact hierarchy depth 3, recursive non-top unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 3 without helpers, recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 3 without helpers or state, recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 3 without helpers, recursive non-top stateful parent-composed mixed-support child inputs gated at exact hierarchy depth 3 without helpers, recursive non-top parent-local flops gated at exact hierarchy depth 4, recursive non-top mixed-support child inputs gated at exact hierarchy depth 4 without helpers, recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 4 without helpers or state, recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 4 without helpers, recursive non-top stateful parent-composed mixed-support child inputs gated at exact hierarchy depth 4 without helpers, recursive non-top parent-local flops gated at exact hierarchy depth 5, recursive non-top mixed-support child inputs gated at exact hierarchy depth 5 without helpers, recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 5 without helpers or state, recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 5 without helpers, recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 5 without helpers, recursive non-top parent-local flops gated at exact hierarchy depth 6, recursive non-top mixed-support child inputs gated at exact hierarchy depth 6 without helpers, recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 6 without helpers or state, recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 6 without helpers, recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 6 without helpers (2,2 calibrated), recursive non-top parent-local flops gated at exact hierarchy depth 7, recursive non-top mixed-support child inputs gated at exact hierarchy depth 7 without helpers (2,2 calibrated), recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 7 without helpers or state, recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 7 without helpers, registered mixed-support routing, no-helper multi-stage registered parent-composed routing, no-helper multi-stage registered sibling routing, and no-helper multi-stage registered mixed-support routing below the top parent in exact-depth-2 trees. Hierarchy manifests/reports carry exact per-design `DesignMetrics`, including child-input provenance, registered/multistage/helper fractions, helper-instance budgets, parent-output helper support, helper-through-flop support, direct and stateful helper mixed-support output fractions, unregistered helper child-input mixed-support fractions, stateful helper-through-flop mixed-support child-input fractions, direct registered sibling mixed-support fractions, local parent-state counts, top-interface shape, depth histograms, per-depth branching summaries, and weighted child load. Module names are reserved from one generator-global sequence. The latest full downstream-clean repo-owned Phase 4 bank is `anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json` (840 designs, `coverage_gaps = []`, 840/0 in Verilator and both repo-owned Yosys modes), and it covers wrapper exact/reuse/under-instantiation, recursive depth `2`, mixed recursive depth range `2:3`, child-source modes, child-instance profiles `2`, `4`, `2:3`, `1:3`, per-depth override `0=4:4,1=2:2`, registered mixed-support routing, recursive non-top registered mixed-support routing, multi-stage registered parent-composed routing, recursive non-top multi-stage registered parent-composed no-helper routing, multi-stage registered sibling routing, recursive non-top multi-stage registered sibling no-helper routing, recursive non-top multi-stage registered mixed-support no-helper routing, recursive non-top registered parent-composed helper mixed-support routing, recursive non-top parent-output helper mixed-support routing, registered sibling routing, direct registered sibling mixed-support routing, helper-backed child-input and parent-output routing, recursive non-top helper routes, recursive non-top multi-helper budgets, local parent flops, parent-side composition, and mixed parent-port / child-output parent outputs, recursive non-top stateful parent-port-composed parent outputs without helpers, recursive non-top stateful unregistered parent-composed mixed-support child-input routing through parent-local Qs without helpers, recursive non-top parent-local flops gated as a first-class coverage fact, recursive parent-local flops gated at exact hierarchy depth 3, recursive non-top unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 3 without helpers, recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 3 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 3 without helpers, and recursive non-top stateful parent-composed mixed-support child inputs gated at exact hierarchy depth 3 without helpers, and recursive non-top parent-local flops gated at exact hierarchy depth 4, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 4 without helpers, and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 4 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 4 without helpers, and recursive non-top stateful parent-composed mixed-support child inputs gated at exact hierarchy depth 4 without helpers, and recursive non-top parent-local flops gated at exact hierarchy depth 5, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 5 without helpers, and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 5 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 5 without helpers, and recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 5 without helpers — closing the depth-5 sweep, and recursive non-top parent-local flops gated at exact hierarchy depth 6 — opening the depth-6 axis, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 6 without helpers, and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 6 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 6 without helpers, and recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 6 without helpers (2,2 calibrated) — closing the depth-6 sweep, and recursive non-top parent-local flops gated at exact hierarchy depth 7 — opening the depth-7 axis, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 7 without helpers (2,2 calibrated), and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 7 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 7 without helpers, recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 7 without helpers (2,2 calibrated) — closing the depth-7 sweep, recursive non-top registered parent-composed child-input bindings that chain through three or more parent-local flop stages without helpers — opening a chain-depth axis above the closed depth-3..7 sweeps, a recursive non-top internal parent saturating a parent-cone helper budget of 5 helpers — extending the helper-budget axis above the previous budget-3 baseline, and per-module canonical signatures as the first slice of hierarchy-aware identity instrumentation, plus a depth-1 wrapper-lane scenario proving the planner can emit structurally-duplicate Module definitions under tight constraints (HIERARCHY-AWARE-IDENTITY.2). The current mixed-support batch includes stateful parent-composed helper child-input mixed-support metrics and Phase 4 coverage facts, with coverage-only dry-run evidence at `anvil-tool-matrix-phase4-stateful-helper-child-input-mixed-check/tool_matrix_report.json`. The same mixed-support batch also includes unregistered parent-composed helper child-input mixed-support metrics and Phase 4 coverage facts, with coverage-only dry-run evidence at `anvil-tool-matrix-phase4-parent-helper-child-input-mixed-check/tool_matrix_report.json`. The same mixed-support batch also includes stateful parent-output helper mixed-support metrics and Phase 4 coverage facts, plus required decision-site attempts for the plain `hierarchy_sibling_route_prob` knob, with coverage-only dry-run evidence at `anvil-tool-matrix-phase4-mixed-helper-check/tool_matrix_report.json`. `r50` superseded those coverage-only dry runs with full downstream-clean evidence, `r51` added direct registered sibling mixed-support evidence, `r52` added recursive non-top direct registered sibling mixed-support evidence, and `r53` carries them forward while adding recursive non-top unregistered parent-composed mixed-support child-input evidence, `r54` adds recursive no-state parent-port-composed parent-output evidence, `r55` adds recursive stateful parent-port-composed parent-output evidence, `r56` adds recursive stateful unregistered parent-composed mixed-support child-input evidence, `r57` gates recursive non-top parent-local flops as a first-class coverage fact, `r58` extends parent-local-flop gating to exact hierarchy depth 3, `r59` extends mixed-support child-input gating to exact hierarchy depth 3, `r60` extends parent-port-composed parent-output gating to exact hierarchy depth 3, `r61` extends stateful parent-port-composed parent-output gating to exact hierarchy depth 3, `r62` extends stateful parent-composed mixed-support child-input gating to exact hierarchy depth 3 — completing the depth-3 push, `r63` opens the depth-4 axis with parent-local flops at exact hierarchy depth 4, `r64` extends the depth-4 axis to mixed-support child inputs, `r65` extends the depth-4 axis to parent-port-composed parent outputs, `r66` extends the depth-4 axis to stateful parent-port-composed parent outputs, `r67` closes the depth-4 sweep with stateful parent-composed mixed-support child inputs, `r68` opens the depth-5 axis with parent-local flops, `r69` extends the depth-5 axis with mixed-support child inputs, `r70` extends the depth-5 axis with parent-port-composed parent outputs, `r71` extends the depth-5 axis with stateful parent-port-composed parent outputs, `r72` closes the depth-5 sweep with stateful unregistered parent-composed mixed-support child inputs, `r73` opens the depth-6 axis with parent-local flops, `r74` extends the depth-6 axis with mixed-support child inputs (2,2 calibrated), `r75` extends the depth-6 axis with parent-port-composed parent outputs, `r76` extends the depth-6 axis with stateful parent-port-composed parent outputs, `r77` closes the depth-6 sweep with stateful unregistered parent-composed mixed-support child inputs (2,2 calibrated), `r78` opens the depth-7 axis with parent-local flops, `r79` extends the depth-7 axis with mixed-support child inputs (2,2 calibrated), `r80` extends the depth-7 axis with parent-port-composed parent outputs, `r81` extends the depth-7 axis with stateful parent-port-composed parent outputs, `r82` closes the depth-7 sweep with stateful unregistered parent-composed mixed-support child inputs (2,2 calibrated), `r83` opens a chain-depth axis above the closed depth-3..7 sweeps with three-stage registered parent-composed chain coverage, `r84` extends the helper-budget axis above the previous budget-3 baseline with parent-cone helper budget 5 coverage, `r85` adds canonical module signatures as the first slice of hierarchy-aware identity instrumentation, `r86` closes HIERARCHY-AWARE-IDENTITY.2 by proving the planner can emit structurally-duplicate Module definitions under tight constraints, and `r87` closes HIERARCHY-AWARE-IDENTITY.4 + .5 by implementing the post-finalisation module-dedup pass under the opt-in `Config::hierarchy_module_dedup` knob (tree complete). `r48` is now the previous recursive non-top registered parent-composed helper mixed-support full bank; `r49` is the previous recursive non-top parent-output helper mixed-support full bank; `r50` is the previous accumulated mixed-support hierarchy full bank; `r51` is the previous direct registered sibling mixed-support hierarchy full bank; `r52` is the previous recursive direct registered sibling mixed-support hierarchy full bank; `r53` is the previous recursive parent-composed mixed-support child-input hierarchy full bank, `r54` is the previous recursive parent-port-composed parent-output hierarchy full bank, `r55` is the previous recursive stateful parent-port-composed parent-output hierarchy full bank, `r56` is the previous recursive stateful unregistered parent-composed mixed-support child-input hierarchy full bank, `r57` is the previous hierarchy full bank that gated recursive non-top parent-local flops as a first-class coverage fact, `r58` is the previous hierarchy full bank that pushed recursive parent-local flops to exact hierarchy depth 3, `r59` is the previous hierarchy full bank that pushed recursive non-top unregistered parent-composed mixed-support child inputs to exact hierarchy depth 3 without helpers, `r60` is the previous hierarchy full bank that pushed recursive non-top parent-port-composed parent outputs to exact hierarchy depth 3 without helpers or state, `r61` is the previous hierarchy full bank that pushed recursive non-top stateful parent-port-composed parent outputs to exact hierarchy depth 3 without helpers, `r62` is the previous hierarchy full bank that closed the depth-3 push with recursive non-top stateful parent-composed mixed-support child inputs at exact hierarchy depth 3 without helpers, `r63` is the previous hierarchy full bank that opened the depth-4 axis with recursive non-top parent-local flops at exact hierarchy depth 4, `r64` is the previous hierarchy full bank that extended the depth-4 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 4 without helpers, `r65` is the previous hierarchy full bank that extended the depth-4 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 4 without helpers or state, `r66` is the previous hierarchy full bank that extended the depth-4 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 4 without helpers, `r67` is the previous hierarchy full bank that closed the depth-4 sweep with recursive non-top stateful parent-composed mixed-support child inputs at exact hierarchy depth 4 without helpers, `r68` is the previous hierarchy full bank that opened the depth-5 axis with recursive non-top parent-local flops at exact hierarchy depth 5, `r69` is the previous hierarchy full bank that extended the depth-5 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 5 without helpers, `r70` is the previous hierarchy full bank that extended the depth-5 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 5 without helpers or state, `r71` is the previous hierarchy full bank that extended the depth-5 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 5 without helpers, `r72` is the previous hierarchy full bank that closed the depth-5 sweep with recursive non-top stateful unregistered parent-composed mixed-support child inputs at exact hierarchy depth 5 without helpers, `r73` is the previous hierarchy full bank that opened the depth-6 axis with recursive non-top parent-local flops at exact hierarchy depth 6, `r74` is the previous hierarchy full bank that extended the depth-6 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 6 without helpers (2,2 calibrated), `r75` is the previous hierarchy full bank that extended the depth-6 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 6 without helpers or state, `r76` is the previous hierarchy full bank that extended the depth-6 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 6 without helpers, `r77` is the previous hierarchy full bank that closed the depth-6 sweep with recursive non-top stateful unregistered parent-composed mixed-support child inputs at exact hierarchy depth 6 without helpers (2,2 calibrated), `r78` is the previous hierarchy full bank that opened the depth-7 axis with recursive non-top parent-local flops at exact hierarchy depth 7, `r79` is the previous hierarchy full bank that extended the depth-7 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 7 without helpers (2,2 calibrated), `r80` is the previous hierarchy full bank that extended the depth-7 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 7 without helpers or state, `r81` is the previous hierarchy full bank that extended the depth-7 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 7 without helpers, `r82` is the previous hierarchy full bank that closed the depth-7 sweep with recursive non-top stateful unregistered parent-composed mixed-support child inputs at exact hierarchy depth 7 without helpers (2,2 calibrated), `r83` is the previous hierarchy full bank that opened a chain-depth axis above the closed depth-3..7 sweeps with recursive non-top registered parent-composed three-stage chain coverage, `r84` is the previous hierarchy full bank that extended the helper-budget axis above the previous budget-3 baseline with recursive non-top parent-cone helper budget 5 coverage, `r85` is the previous hierarchy full bank that added canonical module signatures as the first slice of hierarchy-aware identity instrumentation, `r86` is the previous hierarchy full bank that closed HIERARCHY-AWARE-IDENTITY.2 by proving the planner can emit structurally-duplicate Module definitions under tight constraints, and `r87` is the current hierarchy full bank that closes HIERARCHY-AWARE-IDENTITY.4 + .5 by implementing the post-finalisation module-dedup pass under the opt-in `Config::hierarchy_module_dedup` knob (tree complete). Focused targeted evidence includes `cargo test recursive_hierarchy_parent_outputs_mix_helper_instances_with_parent_ports_below_top`, `cargo test metrics::tests::design_metrics_capture_stateful_parent_cone_instance_mixed_output_support`, `cargo test metrics::tests::design_metrics_capture_multiple_parent_cone_instance_budget`, `cargo test metrics::tests::design_metrics_capture_parent_composed_parent_cone_instance_flop_routes`, `cargo test registered_sibling_mixed_support`, `cargo test hierarchy_registered_sibling_routes_can_mix_parent_port_support`, and `cargo test recursive_hierarchy_registered_sibling_routes_can_mix_parent_port_support_below_top`, `cargo test recursive_hierarchy_parent_outputs_mix_parent_ports_below_top_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_outputs_mix_parent_ports_below_top_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_composed_routes_mix_parent_ports_below_top_without_helpers`, `cargo test recursive_hierarchy_parents_can_emit_local_flops_below_top`, `cargo test recursive_hierarchy_parents_can_emit_local_flops_at_depth_3`, `cargo test recursive_hierarchy_parent_composed_routes_mix_parent_ports_at_depth_3_without_helpers`, `cargo test recursive_hierarchy_parent_outputs_mix_parent_ports_at_depth_3_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_outputs_mix_parent_ports_at_depth_3_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_composed_routes_mix_parent_ports_at_depth_3_without_helpers`, `cargo test recursive_hierarchy_parents_can_emit_local_flops_at_depth_4`, `cargo test recursive_hierarchy_parent_composed_routes_mix_parent_ports_at_depth_4_without_helpers`, `cargo test recursive_hierarchy_parent_outputs_mix_parent_ports_at_depth_4_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_outputs_mix_parent_ports_at_depth_4_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_composed_routes_mix_parent_ports_at_depth_4_without_helpers`, `cargo test recursive_hierarchy_parents_can_emit_local_flops_at_depth_5`, `cargo test recursive_hierarchy_parent_composed_routes_mix_parent_ports_at_depth_5_without_helpers`, `cargo test recursive_hierarchy_parent_outputs_mix_parent_ports_at_depth_5_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_outputs_mix_parent_ports_at_depth_5_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_composed_routes_mix_parent_ports_at_depth_5_without_helpers`, `cargo test recursive_hierarchy_parents_can_emit_local_flops_at_depth_6`, `cargo test recursive_hierarchy_parent_composed_routes_mix_parent_ports_at_depth_6_without_helpers`, `cargo test recursive_hierarchy_parent_outputs_mix_parent_ports_at_depth_6_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_outputs_mix_parent_ports_at_depth_6_without_helpers`, `cargo test recursive_hierarchy_stateful_parent_composed_routes_mix_parent_ports_at_depth_6_without_helpers`, `cargo test recursive_hierarchy_parents_can_emit_local_flops_at_depth_7`, `cargo test recursive_hierarchy_parent_composed_routes_mix_parent_ports_at_depth_7_without_helpers`, `cargo test recursive_hierarchy_parent_outputs_mix_parent_ports_at_depth_7_without_helpers`, and `cargo test recursive_hierarchy_stateful_parent_outputs_mix_parent_ports_at_depth_7_without_helpers` alongside the earlier recursive helper and registered-route tests. Hierarchy-aware identity is delivered (HIERARCHY-AWARE-IDENTITY tree, r85–r87). Broader registered hierarchy routing/composition is open-ended capability-deepening explicitly scope-cut out of the Phase 4 bar (no mode retired; optional post-Phase-4 `rN` work). Phase 4 is closed; Phase 5 (parameterization) is next. |
| 5 — Parameterization         | done         | `ir/types.rs` (`WidthExpr`/`ParamEnv`/`Instance.param_bindings`), `ir/param.rs`, `config.rs`, `gen/module.rs` (`build_parameterizable_leaf`), `gen/hierarchy.rs`, `ir/validate.rs`, `emit/sv.rs`, `metrics.rs`, `bin/tool_matrix.rs` | Closed `2026-05-17` (`PHASE-5-PARAMETERIZATION` tree). Rules-first width-homogeneous parameterizable leaves (`is_width_generic` soundness gate), opt-in `width_parameterization_prob` (default-off byte-identical), per-instance `#(.W(v))` overrides with resolved-width validate, parameter-aware `canonical_module_signature`. Closing artifact `anvil-tool-matrix-phase5-p1` (213 scenarios / 852 designs, `coverage_gaps=[]`, 852/0 Verilator + both Yosys). Parameter-aware child selection / parameter-driven parent generation are open-ended post-phase work (scope-cut, not a blocker). |
| 5b — Synthesizable aggregates | done        | `ir/types.rs` (`AggregateLayout`/`AggregateKind`/`AggregateGroup`), `ir/aggregate.rs`, `ir/mod.rs`, `config.rs` (`aggregate_prob`), `gen/mod.rs`, `emit/sv.rs`, `metrics.rs`, `bin/tool_matrix.rs` | Closed `2026-05-18` (`PHASE-5B-AGGREGATES` tree). Architecture (P) emitter-only packed-`struct` projection: additive `Default`-able `Module.aggregate_layout` annotation consulted only by the emitter; flat IR / validators / CSE / `canonical_module_signature` untouched (projected twin dedup-collapses). Non-rolling `annotate_aggregate` pass + seeded per-module roll at the `gen/mod.rs` post-pass scoped to **non-instantiated** modules; boundary-alias emitter (`typedef struct packed` + one aggregate port/side + alias wires/assigns); opt-in `aggregate_prob` (default-off byte-identical). Organic existence ~85% (no rules-first pivot). Closing artifact `anvil-tool-matrix-phase5b-p1` (216 scenarios / 864 designs, `coverage_gaps=[]`, 864/0 Verilator + both Yosys, `saw_packed_aggregate_design=true`). Scaffold scope: `StructPacked` only / non-instantiated only / skips Phase 5 `param_env` modules — `union`/`array`, parent-side aggregate connections, param×aggregate cross-product are open-ended post-phase sub-slices (scope-cut, not a blocker). |
| 6 — Advanced motifs          | **done (2026-05-20)** | `ir/types.rs` (`Memory`/`MemKind`/`Node::MemRead`/`Fsm`/`FsmEncoding`/`Node::FsmOut`/`DepAtom::{MemVirtual,FsmVirtual}`), `ir/compact.rs` (load-bearing reachability), `ir/validate.rs` (steps 5b/5c), `config.rs` (`memory_prob`/`fsm_prob`), `gen/module.rs` (`build_memory_leaf`/`build_fsm_block`), `emit/sv.rs`, `metrics.rs`, `bin/tool_matrix.rs`, `tests/pipeline.rs` | **Phase 6 closed (2026-05-20, `PHASE-6-ADVANCED-MOTIFS` tree done).** Both substantive motifs landed and are verified downstream-clean against the banked `Phase4Hierarchy` gate. **Memory motif (delivered 2026-05-18, `.2` container done):** first-class `Memory` block (additive `Default`-empty `Module.memories`) + opaque `Node::MemRead` leaf (sibling to `FlopQ`, never CSE'd; load-bearing `compact.rs` reachability keeps `we`/`waddr`/`wdata`/`raddr` cones alive) + reset-less emitter `$mem_v2`-inferrable synchronous template + opt-in `memory_prob` (default-off byte-identical); closing artifact `anvil-tool-matrix-phase6-p1` (219/876, `coverage_gaps=[]`, 876/0 Verilator + both Yosys, `saw_inferrable_memory_design=true`). `MEMORY-STATE-IDENTITY.1` confirmed the reset-defined boundary: a reset-all unpacked-array probe is Verilator-clean but Yosys warns and lowers it to registers, so the current memory-inference motif remains reset-less and memory state remains identity-by-instance. **FSM motif (delivered 2026-05-20, `.3.4b` done, closes Phase 6):** first-class `Fsm` block + opaque `Node::FsmOut` (sibling to `FlopQ`/`MemRead`, never CSE'd; same reachability obligation as `MemRead`) + encoding-derived emitter (binary / one-hot / gray) — async-reset state register + `always_comb` next-state / Moore-output `case`s on the shared `clk`/`rst_n` — behind opt-in `fsm_prob` (default-off byte-identical); closing artifact `anvil-tool-matrix-phase6-fsm-p1` (222/888, `coverage_gaps=[]`, 888/0 Verilator + both Yosys, `saw_fsm_design=true` AND `saw_inferrable_memory_design=true`; P4/P5/P5b regressions still proven in the same banked report). Scaffold scope: memory `SinglePort`/`SimpleDualPort` only, `param_env`-skipped/non-instantiated; FSM Moore by default, with the recorded **Mealy** extension now landing via `CAPABILITY-BREADTH-EXPANSION.2b.1` (decision `0024`): the opt-in `fsm_mealy_prob`/`--fsm-mealy-prob` knob adds an optional `Fsm.mealy_outputs: Option<Vec<Vec<u128>>>` 2-D output table decoded combinationally over `(state_q, sel)` (the proven nested `case(state_q)->case(sel)` emitter form), `FsmOut` unchanged opaque, Mealy FSMs conservatively excluded from `merge_equivalent_fsms`; default-off => Moore byte-identical (snapshots 6/6), all-tool-clean (Verilator -Wall 2012/2017/2023 + both Yosys + Icarus). The Mealy capability is **queryable** via `DesignMetrics::num_mealy_fsm_modules` (introspection schema `1.12 -> 1.13`, `.2b.2a`) and **gated** by the `saw_mealy_fsm_design` `tool_matrix` coverage fact + the focused `phase6_mealy_fsm` scenario (= `phase6_fsm` + `fsm_mealy_prob=1.0`) folded into the `Phase4Hierarchy` set with detection/merge/gap + a non-vacuity test (`.2b.2b`, scenario count 222->225, gate designs 888->900). Proven downstream-clean at the exact gate-scenario level by a focused harness-faithful run (seed 7, the `phase6_mealy_fsm` shape: 1 wrapper + 4 Mealy FSM leaves) ACCEPT warning-clean across Verilator `--top-module` + Yosys both modes + Icarus `-g2012 -s top`; the `--phase4-hierarchy-gate` run enforces `coverage_gaps=[]` incl. `saw_mealy_fsm_design` (gap-enforcement + non-vacuity unit-proven), the 224 non-Mealy scenarios unchanged from the r87 / `phase6-fsm-p1` banks, so the focused Mealy scenario is the only new design surface. The separately-prioritised multi-clock CDC follow-up is also closed (`MULTI-CLOCK-CDC`, 2026-05-24), adding opt-in multi-clock promotion plus a by-construction 2-flop synchronizer lane. |
| 7 — Oracle-backed micro-design artifacts | **done (2026-05-20)** | `src/microdesign/mod.rs` (own source-level const-expr/parameter IR + construction-time oracle + `expr_to_sv` + `emit_sv` + `Manifest` + `emit_manifest` + `ToolReport`/`Divergence`/`FactCategory`/`ParityScope`/`compare_manifest_to_tool_report_in_scope` parity comparator core); `tests/microdesign_parity.rs` (15 cargo-portable proofs + 1 tool-gated `#[ignore]` `parity_against_real_yosys_write_json` end-to-end harness with the yosys-specific `parse_yosys_binary_param` + `yosys_write_json_to_tool_report` extractor) | **Phase 7 closed (`PHASE-7-ORACLE-MICRODESIGN` tree done, 2026-05-20):** `rtl_const_expr`-family micro-designs delivered. Generator IS the oracle: every const-expr/parameter value is resolved at construction time (one `ChaCha8` stream per seed) and shipped in a JSON manifest while held symbolic in the emitted `.sv` (the gap = front-end elaboration). Parity gate against real yosys 0.64 verified clean on closing artifact `anvil-microdesign-parity-phase7-yosys-p1/` (5 reproducibility seeds × {`.sv`, `.json`, `.yosys.json`}; `cargo test -- --ignored parity_against_real_yosys_write_json` exits 0 with "parity gate clean across 5 seeds"); per-seed fact agreement verified including the previously-divergent seed 7 (P4=-1; both sides bits=8 post-`.2c.2b.1` non-negative-modulo-idiom fix) and both generate branches (seed 12345 takes `g_else`, others take `g_taken`). The closing run found and fixed an ANVIL-self-consistency bug in `width_expr` (oracle used `rem_euclid`, SV used `%`; diverged for negative `last.value`) — exactly what `.1` designed the gate to surface. Scope caveat: yosys 0.64 `write_json` exposes 4 of 7 manifest fact categories (Seed/Top/Params/Widths/Generate); localparams + package-constants are folded — richer-AST coverage via a future microdesign-specific AST extractor is a recorded post-Phase-7 follow-up that does NOT retract closure (ANVIL's by-construction oracle already covers all 7 categories). DUT lane stays byte-identical by construction (microdesign is a separate top-level module never invoked from `src/gen/`). |
| 8 — Frontend/elaboration accept corpora | **done (2026-05-20)** | `src/frontend/mod.rs` (own source-level AST IR `SourceUnit`/`Package`/`Module`/`ModuleItem`/`Instance`/`GenerateIf`/`ParamDecl`/`ParamBinding` + `elaborate()` construction-time elaboration-evaluator + `emit_sv` + `emit_manifest` + the Phase-8-specific parity comparator `ToolReport`/`InstanceToolReport`/`Divergence` × 23 variants/`FactCategory`/`ParityScope`/`compare_manifest_to_tool_report_in_scope`/`synthetic_tool_report_from_manifest` with hierarchy-aware `Instance*` additions); `tests/frontend_parity.rs` (15 cargo-portable proofs + 3 tool-gated `#[ignore]` tests incl. `parity_against_real_yosys_hierarchy_write_json` and `parity_against_real_verilator_json_frontend_ast`; Yosys extractor reads `.cells[<inst>].{type, parameters}`, Verilator JSON extractor reads top/package param `VAR` values, specialized child-module GPARAMs reached through `CELL.modp`, and surviving `GENBLOCK`s) | **Phase 8 closed (`PHASE-8-FRONTEND-ACCEPT` tree done, 2026-05-20):** depth-1 elaboratable hierarchies delivered (one package + one top module + N child stub instances + chained body localparams + named-binding parameter overrides + generate-if). Generator IS the oracle: every `ParamDecl.value`/`ParamBinding.resolved`/`GenerateIf.taken` is resolved at construction time (one `ChaCha8` stream per seed) and shipped in a JSON manifest while held *symbolic* in the emitted `.sv`. Parity gate against real yosys 0.64 verified clean on closing artifact `anvil-frontend-parity-phase8-yosys-p1/` (5 reproducibility seeds × {`.sv`, `.json`, `.yosys.json`}; `cargo test -- --ignored parity_against_real_yosys_hierarchy_write_json` exits 0 with "parity gate clean across 5 seeds" on **first try**); per-seed fact agreement verified including both generate branches exercised (seed 12345 takes `g_else`, others take `g_taken`) AND the load-bearing hierarchy-aware Phase-8 axis (every seed has 2 instances × 4 per-instance per-binding values matched against yosys's `.cells[<inst>].parameters`). **Cross-tree reuse of Phase 7's `ConstExpr`/`eval`/`expr_to_sv`** kept the full-factorization doctrine satisfied AND carried Phase 7's `.2c.2b.1` non-negative-modulo-idiom fix forward at zero incremental cost — Phase 8's gate came back clean on first try, contrast with Phase 7's needing a fix-and-retry. Scope caveat: yosys 0.64 `hierarchy + write_json` exposes 5 of 7 manifest fact categories (Seed/Top/TopParams/Instances/GenerateBranches); top_localparams + package_constants are folded. `SIGNOFF-SURFACE-EXPANSION.2` adds the optional Verilator JSON-AST gate for local builds supporting `--json-only`; it enforces all 7 categories via `ParityScope::all()` and is clean across the same 5 seeds with artifacts in `target/tmp/frontend-parity-signoff-verilator-json`. `slang` was absent locally and is not required for this path. An empirical-probe-driven discovery during `.2c.2`'s split — that yosys's `proc; opt` collapses empty-bodied child instances out of `.cells` — was the only Phase-8-specific Yosys capability dependency surfaced, and was folded into the `.2c.2a` extractor's invocation (`hierarchy -top` only, no `proc; opt`). DUT lane stays byte-identical by construction (`frontend` is a separate top-level module never invoked from `src/gen/`). |
| 9 — Multi-artifact umbrella  | **done (2026-05-20)** | `src/umbrella/mod.rs` (`ArtifactLane` trait + `LaneArtifact` carrier — incl. the builder-truth `top` filename stem, `LANE-OUT-FILENAME.1` — + `CheckPlan` enum + `LaneError` + `DutLane`/`MicrodesignLane`/`FrontendLane` impls + 9 cargo-portable proofs incl. per-lane byte-identical regression, cross-lane heterogeneous `dyn` dispatch, and per-lane `top` builder-truth); `src/main.rs` (`--artifact <lane>` CLI flag with `ArtifactKind::{Dut,Microdesign,Frontend}`; default `dut` falls through to historical code path UNCHANGED via early-return guard; `run_non_dut_lane` helper dispatches via `Box<dyn ArtifactLane>`); load-bearing byte-identical default-`dut` contract verified by `tests/book_examples::every_runnable_book_bash_block_succeeds` passing 3/3 in 80s AFTER the CLI change | **Phase 9 closed (`PHASE-9-MULTI-ARTIFACT-UMBRELLA` tree done, 2026-05-20):** the artifact-family selector + shared plumbing landed; ANVIL now ships THREE complementary lanes selectable via one tool (DUT RTL Phases 1–6 + microdesign Phase 7 + frontend Phase 8). The explicit anti-goal from `.1` is preserved: only the plumbing (seed→artifact, byte-stable output, optional manifest, downstream check plan) unifies; the three lanes' rules-first generators stay decoupled in their own modules. The default `--artifact dut` invocation is byte-identical to today's no-flag invocation — load-bearing for `BOOK-EXAMPLES-RUNNABLE` + every CI gate, enforced from `.2a` forward by `dut_lane_is_byte_identical_to_direct_generator_path` AND verified end-to-end at `.2c` by `every_runnable_book_bash_block_succeeds`. The cross-lane heterogeneous dispatch proof (landed in `.2b`) made the CLI dispatch correct-by-construction the moment it compiled. **All 9 numbered roadmap phases now delivered.** The post-phase `DIFFERENTIAL-SIMULATION` and `MULTI-CLOCK-CDC` trees are closed as of 2026-05-24; the five 2026-06-05 post-phase follow-up trees in `docs/TASK_TREE.md` are now closed or explicitly bounded at their current proof/tool limits. |

## Invariants currently enforced

In code (constructors / generator):
- The combinational remap guard in `src/ir/compact.rs` preserves distinct
  mux data branch IDs at `mux_arm_duplication_rate = 0.0`, along with the
  existing Add/Mul operand policy. Exact folding checks the guard during
  intermediate rewrites and again before committing the remap set.
- `WORKLOAD-MEMORY-SAFETY.3` enforces a per-module construction-time node
  budget. `Config::max_nodes_per_module` (sentinel `0` = unlimited,
  default) is checked by `cone::node_budget_reached`, OR-ed into both
  `force_leaf` decisions (`process_signal_frame`, `build_cone`). Once
  `Module::nodes` reaches the budget, construction steers to existing terminals (rules-first; never truncates a
  finished cone), bounding peak per-module memory. Default `0` keeps the
  recursion (and RNG) byte-identical; effect measured by `Metrics::num_nodes`.
- `SIGNOFF-SURFACE-EXPANSION.1` extends the closed multi-clock CDC
  lane from exact 2-flop synchronizers to configurable N-flop 1-bit
  synchronizer chains. `Config::cdc_synchronizer_stages` defaults to
  `2` and validates `>= 2`; `src/gen/multi_clock.rs` builds the chain
  by construction in the destination domain; `Metrics` now separates
  exact-2 counts from stage-count-agnostic chain counts and maximum
  stage depth; `tool_matrix` has a dedicated
  `int_multi_clock_3flop_sync` scenario and
  `saw_cdc_nflop_synchronizer` coverage fact. General CDC fabrics
  (async FIFO, gray-code pointer transfer, req/ack word handshakes,
  pulse synchronizers, reset synchronizers) remain outside current
  ANVIL scope.
- `SIGNOFF-SURFACE-EXPANSION.2` extends the Phase-8 frontend parity
  harness with an optional Verilator JSON-AST extractor. It is
  test-harness only, not a DUT-generation path: cargo-portable tests
  prove the parser/extractor on synthetic JSON, and the ignored real
  gate `parity_against_real_verilator_json_frontend_ast` enforces all
  7 frontend manifest categories when Verilator supports `--json-only`.
- `SIGNOFF-SURFACE-EXPANSION.3` extends `tool_matrix` with an optional
  Icarus Verilog compile/elaboration column (`--iverilog-compile`).
  It shells `iverilog -g2012`, records `iverilog_compile` reports, and
  treats warnings as failures. The same slice changed static structured
  gate emission so constant-selector case/casez muxes and
  constant-source for-folds lower to continuous `assign` statements;
  dynamic selectors/sources still emit the procedural structured
  surfaces.
- `Module::intern_gate` / `intern_constant` enforce the currently-implemented combinational factorization ladder (Rule 21 / 21b / 21c): associative flattening, commutative sort on `And`/`Or`/`Xor`/`Add`/`Mul`, constant folding, peephole rewrites, then AST-cap CSE keyed by `(op, operands, width)` / `(width, value)`. `identity_mode = Relaxed` forces the effective level to `None`; `identity_mode = NodeId` uses `FactorizationLevel::effective()`, which now keeps the bounded `EGraph` fragment live at the top rung. Doctrinally, `node-id` still means full factorization (`NodeId` = expression identity); the ladder is the current build's enforcement/proof-depth dial inside that doctrine, not a competing definition of `node-id`.
- `Config::validate()` rejects out-of-range knobs.
- `Generator::new()` seeds RNG deterministically.
- `gen::module::generate_leaf_module` produces port counts within knob ranges.
- `gen::cone::build_cone_with_retry` retries up to 4× on empty-dep-set cone roots; snapshots `m.nodes`, `m.flops`, pool, worklist, `gate_instances`, `const_instances` before each attempt and restores on empty-dep retry.
- `gen::cone::build_cone` snapshots the same state before operand construction. On anti-collapse rejection, restores the snapshot and returns `pick_terminal` as fallback. No orphan leaks from rejected recursive gates.
- `gen::cone::process_signal_frame` (interleaved) uses an existing operand as anti-collapse fallback (not `pick_terminal`) because per-gate snapshot is infeasible once sibling frames have committed.
- `gen::module::summarize_flop_mux_metadata` clears construction-only mux operand references once `flop.d` exists, so metadata-only select/data cones do not survive liveness/compaction.
- `ir::compact::merge_equivalent_gates` is the first live post-construction combinational `EGraph` fragment. It runs only under `identity_mode = NodeId` with effective level `>= EGraph`, and merges gates by endpoint-preserving proof forms: same width, same canonical primary-input / flop-Q leaf endpoints, and same currently-proven functionality. For small-support cones the proof may be semantic (bounded truth table up to 12 endpoint-support bits, 128 cone nodes, and `assignment_count * cone_node_count <= 131072`); otherwise it falls back to the normalized structural proof. Different endpoint variables do not merge; `ENDPOINT-IDENTITY-BOUNDARY.1` proves same-shaped cones over disjoint primary-input endpoints stay distinct.
- `ir::compact::merge_equivalent_flops` is the first stateful extension of the NodeId-as-identity contract. It runs after D-cones exist, only under `identity_mode = NodeId` with effective level `>= Cse`, and merges flops by a reset/domain-safe proof subset: same `width`, `reset_kind`, `reset_val`, `Module::flop_domain`, and either the same D-cone proof over canonical primary-input / flop-Q endpoints or exact reset-defined self-hold (`D == own Q` on both flops). The ordinary D-cone proof is structural over the normalized IR by default, with the same bounded semantic truth-table signature used for small-support gate cones. The self-hold proof is the narrow coinductive exception: reset establishes equality and `D == Q` preserves it. The pass rewires duplicate Q consumers, remaps virtual flop deps, remaps explicit `flop_domains` entries, renumbers surviving flops, and rebuilds dedup tables. Different endpoint variables, different clock domains, reset-less self-hold, reset mismatches, and width mismatches do not merge.
- Authored `GateOp::Signed` nodes carry explicit resize, comparison,
  arithmetic shifts and fixed-width arithmetic. The gate and module
  proofs share the signed bit-vector evaluator, and each operator has
  its own identity tag and metric name. Inline and procedural emitters
  share the cast renderer. Inline negation uses a signed operand wire.
  `signed_arithmetic_prob` opts into these forms at the scalar picker
  shared across construction strategies.
- `num_signed_gates` counts retained signed nodes at module and design
  scope. Signed shifts share the variable and constant shift metrics.
  The design total counts each emitted module definition once.
- Interleaved frame delivery supplies a one-bit zero when it rejects a
  signed comparison of a node with itself.
- `tool_matrix --signed-operators-gate` requires all eight retained
  signed operator forms separately per construction strategy.
- `scripts/construct_census.py scan-files` measures token occurrences
  for selected RTL. The full census renderer writes its report under
  `.cache/scratch/construct-census/`.
- The authored guarded-arithmetic fixture compares zero-protected
  division and remainder and elaborated square and cube tables against
  integer reference results at four and eight bits.
- `GateOp::Guarded` now carries authored division and remainder. The
  bounded evaluators share the zero-to-one divisor rule. Inline and
  procedural rendering share the sized guard, including symbolic widths.
- `GateOp::Power` carries a square or cube. The emitter shares one
  elaborated table per width and exponent. Power tables accept widths up
  to eight bits, including the legal overrides of a symbolic width.
- `guarded_arithmetic_prob` chooses the four guarded forms through the
  shared scalar picker at widths two through eight. The default skips
  the roll in both builders.
- `num_guarded_arithmetic_gates` counts retained `Guarded` and `Power`
  nodes in each module and across each design's emitted definitions.
- `tool_matrix --guarded-arithmetic-gate` requires each of the four retained
  forms within every construction strategy and classifies them as arithmetic.
- The authored guarded-arithmetic fixture proves in both Yosys synthesis
  plans at widths four and eight. The bounded proof-size comparison and
  generated spelling counts are in the mdBook.
- `GateOp::Logic` keeps logical connectives, negated reductions, binary
  XNOR and case comparisons distinct through validation, bounded binary
  evaluation and the shared inline and helper expression renderer.
  `extended_logic_prob` defaults to zero. `num_extended_logic_gates`
  counts retained nodes and `gates_by_kind` names each form.
- `tool_matrix --extended-logic-gate` requires the eight kinds in each
  construction strategy. The pre-optimization cell census distinguishes
  case comparisons from ordinary equality on binary-input DUTs.
- `fsm_state_enum` selects a shared state and next-state enum type per FSM.
  The emitter reuses sized values from `FsmEncoding`, and the ordinary
  state decode writes enum constants or copies a same-type variable.
  The metrics and FSM provenance read the retained module annotation.
- `enum_case_outputs` builds literal case arms. A shared emitter predicate
  selects retained dynamic case results with concrete widths for anonymous
  enum declarations. Result expressions use the declared member names in
  both case statements and priority chains. Metrics and `node_drivers`
  use the same predicate.
- `two_state_outputs` changes the emitted type of ordinary output ports.
  The header renderer and metrics share the port iterator that excludes
  aggregate members. The RTL differential reader sizes those `bit` ports
  in both header styles, including widths resolved at a parameter default.
- `integer_output_type` selects one native keyword for eligible fixed-width
  outputs. The shared type selection checks both the concrete width and
  its parameter binding. The renderer declares each eligible port
  `unsigned`, and the differential reader uses the native width table.
- `direct_packed_array_ports` renders both ranges of an eligible aggregate
  port directly. Typedef emission and actual declaration counts follow the
  same selection. Instantiated library definitions keep their flat ports
  even when the standalone module generator selected an aggregate layout.
- `packed_union_output_drives` wraps each selected original output
  assignment in one ordinary packed union of the output width.
  The emitter writes the unsigned member and reads the signed view at
  the same width. Generated output regions declare it in the chosen arm.
- `output_bits_width` queries each driven output's type at elaboration.
  The forwarding wire or equal-width union uses that result. The guarded
  power table emitter and `$clog2` metrics share the power widths selected
  from the retained IR.
- `GateOp::BitQuery` preserves `$countones`, `$onehot` and `$onehot0`
  through the common scalar picker, binary evaluators and expression
  renderers. Validation checks each natural result width.
- The data type and system function `tool_matrix` gates compare the
  first artifact's metrics and source counts against each case's expected
  counts. Both require warning-free acceptance in Verilator, both Yosys
  plans and Icarus for every artifact.
- `output_assignment_macros` changes the emitted assignment keyword in
  ordinary DUT output drives. Each module scopes its own macro
  definitions, and the metric counts actual invocations in each arm.
- `module_compilation_directives` wraps each DUT definition with a
  deterministic compiler state boundary, including the portless child
  inserted after the other emission options are set.
- The emitter and metrics share the `keep_gate_signal` selection of
  the first eligible gate declaration. Cone function interiors stay
  local to the function, and the attribute can attach to its root wire.
- `output_assignment_include` uses the same authored macro definitions
  as inline emission. The CLI manifest and MCP resources identify the
  relative companion header and the controlled validation workspace
  supplies it to the tools.
- The preprocessor matrix gate checks the complete directive boundaries,
  macro invocations, and keep annotations in the first artifact of each
  scenario. Its grouped scenario resolves the companion header beside
  the grouped SystemVerilog file.
- `width_parameter_type` changes the emitted header declaration while
  sharing the existing parameter environment and width validation. The
  differential reader resolves the default width from all three forms.
- The authored memory fixture verifies asynchronous read timing, byte masks
  and shared-clock dual-port collisions. It infers one `$mem_v2` per top with
  the expected read timing and port counts.
- Node compaction roots and remaps every retained memory input and FSM
  selector, including blocks whose outputs have no consumers.
- Canonical module signatures include memory input bindings and FSM
  transition and output tables. Structural dedup keeps distinct state
  definitions in those cases.
- Memory write ports carry their enable, address and data bindings.
  Read addresses are ordered by slot, and memory read leaves and proof
  endpoints carry that slot. Compaction and projection traverse the port
  sources through the memory record.
- Authored `MemKind::AsyncRead` separates the continuous read from the
  clocked write. Validation checks for cycles along its local address
  dependencies, including a Mealy FSM's selector where present.
- Continuous memory reads expose their address in support, reach and path
  queries while retaining the memory-state identity. Gate-depth statistics
  resolve those address paths in dependency order.
- Authored `MemKind::ByteWrite` binds one mask bit per byte. Validation,
  compaction and signatures include that binding. The emitter reuses the
  ordinary slice renderer for data and enables, including constant bindings.
- Authored `MemKind::TrueDualPort` validates two read/write bindings on
  one clock. Its two registered read slots retain separate dependency and
  proof endpoints, and its write process gives B same-address priority.
- Structural dedup compares the resolved child and parameter bindings at
  each instance slot in addition to the local module signature. It
  rewrites equivalent children before considering their wrappers again.
- `memory_form` selects a memory template after the existing probability
  roll. Generated true dual-port leaves expose two read outputs. Parent
  bindings expose memory addresses, write enables and byte masks through
  both planned children and parent-cone helpers.
- `motif_counts` classifies retained memory blocks by form. Design metrics
  sum the module counts across definitions, independent of instance reuse.
- `stateful_cone_prob` adds independent same-width XOR inputs to memory
  writes and outputs. The asynchronous read address also receives an XOR.
  The read node's dependency helper includes its address support when
  computing the output gate's dependencies.
- The same option adds independent selector and output XOR inputs to FSMs.
  The Mealy output gate retains the selector's current input support as
  well as the dependency on registered state.
- Compaction, orphan checks and fanout share the memory and FSM input
  iterator. Fanout counts each binding and compaction retains each
  reachable source.
- The memory-form matrix selects one case per form and construction strategy.
  Each unit must retain exactly one block of the selected form.
- The gate runs `memory -nomap` on each emitted leaf and checks inferred
  port counts, clock bindings, transparency and byte-enable grouping.
- The syntax census counts memory forms per local declaration, including
  when several modules share one file and reuse a memory identifier.
- The memory behavior fixture can bind the three CLI-generated modules
  by name and check all of them against the same independent word model.
- The DUT emitter can place final output assignments in a generate-if or
  generate-case region. A local constant selects the original drives.
  The one-bit constant can use an unbased fill. Metrics use the same
  literal selection and count it only when the region is emitted.
- Concrete guarded power tables can size their entry counts with a
  qualified integer constant. The package stays in the module's source
  chunk, and module metrics reuse the table width set.
- `tool_matrix --parameter-package-gate` compares the actual parameter
  declarations, selector literals and declared package widths
  with recorded metrics, then requires all four acceptance columns.
- The DUT emitter qualifies selected procedural case-mux chains with
  disjoint explicit conditions. CasezMux uses a native casez decoder to
  choose the first matching arm and preserve four-state behavior. The final
  else supplies the default. Metrics follow the same selection and static folding.
- `tool_matrix --if-qualifiers-gate` counts the qualified CaseMux and
  CasezMux chains in source and metrics. The plain control carries the
  required Icarus column, and all cases carry Verilator and both Yosys plans.
- The single-level and nested replication emitters can declare genvars
  in the loop headers. Both spellings use the same bounds and indexing.
- The DUT emitter uses one region wrapper for replication loops and
  output generate forms. The optional region delimiters preserve the
  original named scopes and assignments.
- Design validation resolves a child's width override once per instance.
  The parameter must be declared, unique and within its allowed range
  before the resolved value governs parameterized connection widths.
- Positional override emission uses that declaration's first slot and
  keeps the same width binding as named override emission.
- The DUT emitter uses one port order and one type calculation for both
  ANSI and non-ANSI module declarations.
- Implicit instance associations use the same parent signal as the
  child port's name. Nonmatching expressions and open outputs stay explicit.
- Wildcard instances group those same-name bindings under one `.*`.
  An explicitly open port stays open even when a matching signal exists.
- Positional instances use the child's emitted input and output order.
  An unbound output contributes an empty slot even at the end of the list.
- `src/ir/instance_array.rs` groups adjacent children only when the
  child definition, parameter bindings and wired output sets match.
  RTL emission and introspection consume the same grouping.
- `tool_matrix --instance-arrays-gate` checks declaration and element
  counts in each scenario's first design, with a scalar width control.
- Grouped directory output streams each design to `designs/<top>.sv`
  and records that path for every module. It uses the same module
  chunks as stdout and MCP.
- `tool_matrix` prepares physical design sources and per-definition
  report entries separately, so a grouped scenario gives its adapters
  one source and checkpoints the exact combined bytes.
- `tool_matrix --hierarchy-syntax-gate` requires actual source counts
  for the earlier syntax options and compares grouped and split sources
  for the same design and definition order.
- `src/ir/primitive_emit.rs` selects plain concrete bitwise gates
  for scalar primitive emission. The emitter and metrics share the
  selection, with one generated scalar lane per bit of a wide gate.
- `tool_matrix --gate-primitives-gate` checks declaration and lane counts
  for scalar, vector and expression-control modules.
- `gen::hierarchy::add_no_port_child` adds one portless leaf after the
  normal design passes when `no_port_module` is enabled. Its definition
  omits the port list and its `NoPortChild` instance emits `()`. Validation
  checks the child's interface, and module and design metrics count both
  spellings.
- `tool_matrix --no-port-modules-gate` requires one header and instance
  in each selected hierarchy and zero in the disabled and flat controls.
- `Module::defparam_bindings` selects typed width bindings for scalar
  `defparam` statements. The emitter, array partition and metrics use
  that selection so every rendered override has a scalar target.
- `tool_matrix --defparam-gate` checks statement and array counts in
  scalar and mixed hierarchies plus a direct-override control.
- `emit::sv::generate_syntax_counts` reuses the output, replication and
  primitive-loop selections to count inline genvars and bare constructs
  in module and design metrics.
- `metrics::compute_design_modules` supplies the child definition lookup
  to per-module counts in introspection, CLI manifests and tool_matrix.
  The emitter's selectors determine the header and direct override counts
  in both module and design reports.
- The emitter and connection counters share `instance_connections`.
  Grouping determines each source list before the selector classifies
  implicit named, wildcard and positional associations.
- At the default mux duplication rate, the exact and bisimulation flop
  passes and the Moore FSM pass protect the separate state endpoints of
  a mux before applying the state partition. A retained state keeps its
  consumers through dense renumbering, including multiple `FsmOut` nodes
  on one authored FSM.
- After mixed-constant folding on the settled graph, `fold_equal_literal_muxes` checks
  both data operands of default-rate muxes for equal sized literal values.
  When a mux becomes a literal, finalization reruns bounded exact cleanup
  and associative normalization before output repair and liveness compaction.
- `ir::compact::cleanup_exact_assignments` uses each primary input's
  required low-bit prefix when the declared widths exceed the support
  budget. It shares the slice-read rule with final port sizing and
  leaves declared widths alone.
- The sequential unique CasezMux test scenario in `matrix_scenarios.rs`
  uses depth 5 to retain a dynamic, Z-excluding selector under cleanup.
- `gen::module::generate_leaf_module` now re-runs associative normalisation on the settled graph via `ir::compact::flatten_posthoc_associative_gates` after remap-producing passes (`fold_proven_gates`, `merge_equivalent_gates`). This keeps `nested_associative_operand_count` at zero for legal flattening opportunities and restores idempotent `And` / `Or` / `Xor` duplicate normal forms even when a later remap changes which already-built node an operand points at.
- Before output repair, finalization supplies inductive flop intervals to the unsigned right-shift amount proof. The pass replaces a generated shift with zero only if its minimum amount reaches the operand width after reset. The public free-state cleanup retains its independent proof.
- `gen::module::generate_leaf_module` now repairs any settled-graph output drive root whose deps have collapsed to empty after the late proof-cleanup passes. The repair swaps in a dep-bearing exact-width source (or width-adapter) before final compaction so finalized outputs stay functions of primary inputs and/or flop-Q leaves rather than trivial constants.
- `gen::module::finalize_generated_module` reports the Rule 18 stage counts on its `module finalized` trace line (`orphans_at_entry`, `orphans_before_compact`, `gates_at_entry`, `gates_before_compact`, `gates_after_compact`, `flops_before_compact`; censused by `scripts/orphan_sweep_census.py`, `RULE-18-COMPACTION.1`). `gen::module::generate_leaf_module` runs `count_orphan_gates(m)` after the merge / before compaction as a Rule 18 safety-net audit, then `compact_node_ids`, then a second orphan audit; `m.semantic_gates_merged`, `m.flops_merged`, and `m.nodes_compacted` record the numbers of removed duplicates / unreachable nodes.
- `gen::module::shrink_primary_inputs_to_live_width` reduces each surviving primary input to the highest bit any live consumer touches; `prune_unused_input_ports` removes data-input ports with no surviving `PrimaryInput` node.
- `gen::cone::pick_terminal` prefers matching-width pool entries with non-empty deps; on no width-match, builds a width-adapter (`make_width_adapter`) from the widest dep-bearing pool entry; only emits a constant when the entire pool has empty deps.
- `gen::cone::build_cone` consults `cfg.share_prob` per operand: with that probability it calls `try_share` to return an existing matching-width pool entry (with deps, honoring `exclude`); otherwise it recurses. Fresh `Gate` nodes enter the pool on creation, so later operand decisions in the same call chain can share them.
- `gen::cone::make_width_adapter` produces a Slice (when source > target) or an exact-width Concat (when source < target), using a leading low Slice only for the remainder chunk in non-multiple expansions. Deps propagate from the source.
- `gen::cone::violates_anti_collapse` rejects duplicate operands in `And`/`Or`/`Xor` whenever the effective factorization level is `>= OperandUnique`, rejects duplicate operands in `Add`/`Mul` at the same levels when `operand_duplication_rate < 1.0`, rejects `x - x`, `x == x`, `x != x` at 2-arity, and rejects `mux(s, a, a)` when `mux_arm_duplication_rate < 1.0`. `or_reduce_terms` dedups input terms before chaining Ors; `make_none_selected` routes through it. See `book/src/structural-rules.md` Rule 8.
- `gen::cone::pick_gate` only offers comparison ops when the parent target width is 1.
- `ir::case_mux_arm` applies the explicit-arm range to the full resolved selector. Emission, known-bit analysis, the gate proof and the whole-module proof share this lookup and use the case default when no arm fits.
- `gen::cone::build_flop_leaf` allocates `Flop` (with random `FlopKind`) and `FlopQ` together; `Flop.q` always points at the new `FlopQ` node; `Flop.d` and `Flop.mux` are filled later by `drain_flop_worklist`.
- All flops use `ResetKind::Async` unconditionally (single-CLK / single-RST_N synchronous discipline).
- `pick_mux_arm_count` returns M from {0, 2, 3, ..., max_mux_arms}. M = 1 is excluded by design.
- `drain_flop_worklist` constructs each flop's D as one of:
  - (a) a direct recursive cone when M=0;
  - (b) one-hot mux `OR_i({N{sel_i}} & data_i)` (+ `{N{none_selected}} & Q` for `QFeedback`) for the OneHot style;
  - (c) encoded-select chained-ternary mux over `Eq(sel, k)` with a fall-through of 0 (ZeroDefault) or Q (QFeedback) for the Encoded style. QFeedback+Encoded replaces `data_0` with Q.
  The style is picked per-flop via `cfg.flop_mux_encoding_prob`. Sub-cones pass `exclude = None`: this flop's Q is a freely-reachable leaf inside its own D-cone sub-cones. See `book/src/structural-rules.md` Rule 2 for the authoritative statement; Rule 3 covers the explicit QFeedback mux term.
- `pick_terminal_dep_bearing(g, m, pool, width, exclude)` is a strict variant of `pick_terminal`: only admits (1) a random dep-bearing matching-width pool entry or (2) a width-adapter from the widest dep-bearing pool entry. Its callers include `dynamic_decision_operand`, constant-output repair in `src/gen/module.rs`, and hierarchy child-input/helper/source-selection routes in `src/gen/hierarchy.rs`. The active recursive/interleaved leaf output-cone builders still construct most internal signals through `build_cone`. Panics if the pool has no admissible entry (invariant). See `book/src/structural-rules.md` Rule 20. **Its dep-bearing guarantee WAS implemented by an INDEX and was not structural at either time** (`POOL-INDEX-STALENESS`, ruled at decision `0125`): the guarantee was the pool's `!deps.is_empty()` filter over a `DepSet` **copied** when the node was added. `ir::compact::fold_proven_gates` rewrites a gate into a `Node::Constant` **in place**, leaving that copy describing what the node used to be, so after `finalize_generated_module`'s cleanup passes this helper **could** return a constant — measured over 200 default-knob modules at **6,782 of 298,975** pool entries in **182 of 200** modules, reaching the artifact through the default-on `repair_constant_output_roots` on **2 of 513** output ports. The earlier reading *"construction-time only"* is **false**: the index is already contaminated on **4 of 298,975** entries before any cleanup pass runs, written by `ir::intern::Module::intern_gate` returning the id of a node it did not create (`fold_constants`, **6 of 77,762** short-circuits) while the caller records the asked-for gate's `DepSet`. **REPAIRED AT THE READER at `POOL-INDEX-STALENESS.3` (`2026-08-31`), and the index is deliberately left stale**: admissibility is now a property of the node, decided by **one** predicate — `cone::is_dep_bearing_source(m, e)`, `!e.deps.is_empty() && !matches!(m.nodes[e.node as usize], Node::Constant { .. })` — called from **both** picker tiers, from the post-construction sibling, and from **eleven** `src/gen/hierarchy.rs` pre-checks through its guard form `cone::pool_has_dep_bearing_source(m, pool, exclude)`. `0125` named eight of those guards (the `!entry.deps.is_empty()` sites); the other three build a temporary pool filtered on `has_ports()` / `has_flop_virtuals()` / `has_instance_output_virtuals()`, each of which implies non-empty deps but **not** a non-constant node, so they are the same class and were narrowed with them. A guard that tested the record while the picker tested the node could pass where the picker finds nothing, turning a silent defect into the panic above. The repair also asserts its own result is not a `Node::Constant` (option (vi), a floor rather than a treatment) as a hard `assert!` **live in release builds** — `debug_assert!` would compile away in exactly the regime every gate, census and corpus run uses, and the floor was observed firing at seed 3 of a `--release` build with the predicate re-broken. Measured on the landed tree: constant-driven output ports **2 → 0 of 513** with the denominator held at 513, the reader **2 → 0 of 28** with the denominator held at 28, and the index unmoved at 4 / 6,782 of 298,975. Two `tests/snapshots.rs` snapshots moved and were accepted deliberately in the same slice; one of them loses a degenerate child module whose whole body was `assign o_0 = 1'h0;`. **`.4` (`2026-08-31`) then ENFORCES the guarantee at the picker's own exit, because filtering the candidate is not sufficient**: tier 2 interns through `make_width_adapter`, and `intern_gate` returns an id it did not create in **four** ways, not three. The three folds cannot turn a `Slice` / multi-operand `Concat` over a non-constant source into a constant — `flatten_associative` and `fold_constants` return `None` for those ops, `apply_peephole`'s branches need a `Node::Constant` operand — but the **AST-cap dedup table** can: `gate_instances` is not maintained by `fold_proven_gates`'s in-place rewrite, `rebuild_instance_tables` runs inside `compact_node_ids` *after* the repairs, and at the default `max_ast_instances = 1` the dedup path is the **common** case. `pick_terminal_dep_bearing` therefore `assert!`s its returned node is not a `Node::Constant`, live in release, so every caller inherits the guarantee rather than only the one whose repair carries a floor. Byte-identical, and that is measured rather than expected: **0 of 7,671** picker calls return a constant — flat default 200 seeds **21 tier 1 + 7 tier 2 = 28**, `deep-hierarchy` 120 seeds **3,866 + 3,777 = 7,643** of which **7,533 are construction-time**, closing an honest limit `0125` left open. Producer: `scripts/constant_output_root_census.py --tier-split`, whose floor requires the tiers to account for every repair call — the check that caught a wrong `tier 1 = 0` before it was published. `pick_terminal_dep_bearing_post_construction(g, m, pool, width, gate)` shares the exact-width selection path and excludes literal nodes. It prefers leaf endpoints, with an extra fan-in walk through parent input bindings for child outputs. The fallback searches existing earlier nodes, preserving the operand order used by the metrics depth walk.
- `repair_constant_output_roots` in `src/gen/module.rs` uses known bits to
  identify constant roots. For supported replacement cones,
  `sampled_output_changes` reuses the IR evaluator across reset-start
  captures. A sampled steady candidate falls back to a width-adapted
  primary data input.
- `repair_static_fold_decision_operands` in `src/gen/module.rs` applies the dynamic decision check again after the last constant-fold round and before compaction (decision `0124`). It recomputes the changed gate's `DepSet` and reports substitutions and skips in the finalize trace. A hierarchical parent can search its full pool if the preferred pool has no safe exact-width source. Its output-root repair continues to use the child-dependent pool. The `0.0` default bypasses the pass. The 40-module flat calibration recorded 0 retained static folds at `1.0`.
- `pick_coefficient(g, width)` clamps the draw range to `[max(min_coefficient,1), min(max_coefficient, 2^W-1)]` so the emitted `width`-bit `Constant` can never overflow its declared width. Width=1 forces c=1; larger widths see the unclamped range up to `2^W-1`. See `book/src/structural-rules.md` Rule 19.
- Associative operators (`And`, `Or`, `Xor`, `Add`, `Mul`) are N-arity with N drawn from `[cfg.min_gate_arity, cfg.max_gate_arity]` each emission. `Sub` stays strictly 2-arity (not associative). Non-operators retain their natural operand counts. See `book/src/structural-rules.md` Rule 14 and the "Operators vs blocks" preamble.
- The full catalog of enforced invariants lives in `book/src/structural-rules.md`. This file's invariants lists above are a summary with pointers to the catalog.
- `pick_terminal` filters out the excluded `NodeId` from every candidate set (matching-width, dep-bearing, fallback adapter source).
- `build_cone`, `process_signal_frame`, `pick_terminal`, and `drain_flop_worklist` route every leaf/cone probability choice through `roll_knob`, populating `m.knob_rolls` for measurability of `flop_prob`, `comb_mux_prob`, `priority_encoder_prob`, `coefficient_prob`, `const_shift_amount_prob`, `const_comparand_prob`, `constant_prob`, `terminal_reuse_prob`, `comb_mux_encoding_prob`, `flop_mux_encoding_prob`, `share_prob`, and `flop_qfeedback_prob`. The hierarchy binding decisions in `gen/hierarchy.rs` roll the hierarchy probability knobs through **the same** primitive, naming their `KnobId` inline at each of their seven decision sites: `hierarchy_sibling_route_prob`, `hierarchy_registered_sibling_route_prob`, `hierarchy_registered_sibling_mixed_support_prob`, `hierarchy_registered_child_input_cone_prob`, `hierarchy_child_input_cone_prob`, `hierarchy_parent_cone_instance_prob`, and `hierarchy_parent_flop_prob`. *(Until `COVERAGE-STEERED-GENERATION.3b` they did **not** — seven local `roll_hierarchy_*` helpers recorded into the same `m.knob_rolls` sink while skipping the steering prior, which is exactly the split this sentence used to describe as ordinary structure. See decision `0034`.)*
- `COVERAGE-STEERED-GENERATION.3b` (decision `0034`): the roll primitive moved to `src/ir/knob_roll.rs` as `roll_knob_into(&mut KnobRollCounters, &SteeringConfig, &mut impl Rng, KnobId, f64)`, reached crate-wide through the `Generator::roll_knob(&mut self, m, knob, prob)` shim in `gen/mod.rs`; `cone::roll_knob(g, m, knob, prob)` survives only as a free-function alias so its 37 call sites keep their spelling. `KnobRollCounters::record` is **private to `ir::knob_roll`**, so a second roll primitive is a compile error (`error[E0624]`) rather than a review question — the structural close of the two-month window in which `gen/hierarchy.rs`'s seven local helpers left 6 of the 22 `KnobId`s, and the whole documented `hierarchy` steering category, unreachable by the prior. Unsteered emission byte-identical (snapshots 6/6); steered hierarchy emission now changes, proven by `steering_shifts_hierarchy_category_construct_distribution` (both weight directions, per-knob) and negative-controlled by reintroducing the pre-`.3b` shape.
- `COVERAGE-STEERED-GENERATION.2a` (decision `0023`): the roll primitive applies the construction-time steering prior before its single `gen_bool` draw — `effective_prob = g.cfg.steering.effective_prob(knob, prob)` = `clamp01(prob * weight(knob))`, where `weight` resolves per-knob → per-category (`KnobId::category()`: <!--enum:steer-categories-->`state`/`selectors`/`datapath`/`terminals`/`motifs`/`emission`/`qualifiers`/`sharing`/`hierarchy`<!--/enum:steer-categories-->) → neutral `1.0`. Rules-first: exactly one draw per roll, no rejection path ⇒ byte-stable per `(seed, knobs, steering-config)`; an empty `SteeringConfig` short-circuits to today's exact `prob.min(1.0)` ⇒ DUT byte-identical (snapshots 6/6). The SCHEMA-DERIVED achieved-coverage readout (`--introspect`/MCP) + `--steer` CLI shim + outer measure→derive→re-steer helper + book/USER_GUIDE/KM land in `.2b`/`.2c`.
- `gen::module::generate_leaf_module` reserves port id 0 for `clk` and 1 for `rst_n`. Neither is added to the signal pool, so cones cannot terminate at them.
- `Config::validate()` still enforces the legacy exact wrapper lane
  (`hierarchy_depth ∈ {0,1}`, `num_leaf_modules >= 1` when exact
  hierarchy is enabled, `num_child_instances > 0` rejected in leaf-only
  mode), but current HEAD also validates the bounded recursive lane:
  exact legacy wrapper knobs and recursive range knobs are mutually
  exclusive, bounded ranges must satisfy `1 <= min <= max`, repeated
  `child_instances_per_depth` overrides must also satisfy
  `1 <= min <= max`, they may only target realized internal parent
  depths inside `[0, max_hierarchy_depth - 1]`, and `num_leaf_modules`
  is intentionally restricted to the legacy exact wrapper lane.

In `ir::validate::validate`:
- Operand `NodeId`s in range.
- Every drive root `NodeId` exists, and each output port has exactly
  one drive.
- Every flop table slot keeps the dense canonical relation
  `m.flops[idx].id == idx`.
- Every flop has a `d` set.
- `Flop.d`, `Flop.q`, and every `NodeId` held inside `FlopMux`
  point at live nodes.
- `Flop.q` points at `Node::FlopQ { flop: self.id, width:
  self.width }`.
- Every `Node::FlopQ` references a real flop, matches the owning
  flop's width, and is that flop's canonical `q` node.
- Caller-built output roots may be literals or constant expressions.
- FSM transition rows have `2^sel_width` entries. The validator rejects
  a selector width whose row size cannot be represented as `usize`.
- Slice, concat and for-fold widths use checked `u32` arithmetic. The
  validator reports `GateWidthOverflow` for an unrepresentable width.
- Per-gate arity: each `GateOp` variant has a fixed or variadic-with-min operand count.
- Per-gate operand widths: `And/Or/Xor/Add/Sub/Mul` / `Not` require operand width == output width; `Mux` requires sel 1-bit + two data operands at output width; `Eq/Neq/Lt/Gt/Le/Ge` require equal-width operands + 1-bit output; `RedAnd/RedOr/RedXor` require 1-bit output; `Shl/Shr` require value operand at output width (shift amount unconstrained); `Slice{hi,lo}` requires `hi >= lo`, `out_w == hi-lo+1`, source width > `hi`; `Concat` requires sum of operand widths == output width.

In `ir::validate::validate_design`:
- Every module name in `Design.modules` is unique.
- The generator now reserves module names through one global sequence,
  so hierarchy output also avoids cross-design filename collisions when
  `--count N --out DIR` emits multiple designs into the same directory.
- `Design.top` names a real module.
- Every instance references a real child module.
- Every child emitted input port is bound exactly once, at the right
  width.
- Every referenced child output port maps to a real
  `Node::InstanceOutput` of matching width in the parent; unused child
  outputs may stay unconnected.
- The module-instance graph is acyclic.

## Testing surface

- The Phase 7 and Phase 8 real Yosys parity checks run in fixture
  directories whose paths contain spaces. Each compares the tool's
  report with the generated manifest across five fixed seeds.
- The MCP result comparison includes the empty resource-template list.
  The unknown-tool case checks the current protocol error and the legacy
  tool error and verifies that it adds no audit records.
- HTTP tests cover current discovery and response status, standard
  routing headers, encoded names and dispatch prevention on mismatches.
  Existing loopback tests also cover the legacy response shape.
- `src/request_budget.rs` scopes a monotonic deadline to each MCP application
  call. Generator stages and downstream steps check it before continuing.
  The shared child runner uses the remaining budget when it is shorter than
  the per-program limit. The timeout checks cover the HTTP error and tool
  result, sandbox removal and successful follow-up work.
- The bounded runner tests cover normal exits, large output on both
  streams, and an inherited writer that holds both pipes open. The latter
  checks the time bound and the exact diagnostic text on each stream.
- The stdio lifecycle test runs both protocol revisions with a local validation
  fixture, checks progress and cancellation by request ID, and follows with
  ordinary listing and generation. The request context keeps progress scoped
  to the originating token and lets the child runner stop on cancellation.
  The diagnostic fixture checks stderr preference, stdout fallback, UTF-8
  truncation, and workspace cleanup for both protocol revisions.
- The HTTP lifecycle test follows a progress event to its terminal result and
  closes a second stream during validation. It checks that an ordinary listing
  succeeds during validation and that the next workload runs after cleanup.
- MCP stdio tests verify discovery and per-request metadata and compare
  application results across both protocol revisions. The shared
  result framing and version checks live in `src/mcp/protocol.rs`.
- The MCP metadata test invokes each listed tool and compares its
  structured result with the original text payload and the required
  fields in `src/mcp/result_schema.rs`.
- `scripts/check_local_mcp_hosts.py` exercises the installed Claude Code,
  Kimi Code and Codex clients in fresh profiles on the repository volume.
  The two Messages clients use scripted replies on loopback. All three
  check the seed-42 descriptor against the current CLI introspection reply.
  Codex also reads the artifact and compares the RTL bytes with the CLI.
- `tests/mcp_batch.rs` compares the RTL of a flat and a grouped
  hierarchical DUT batch against CLI `--count`. The MCP unit test
  checks stable stream identities, replay, and full-batch replacement
  in the shared resource cache.
- `src/mcp/mod.rs` checks that generation traces are repeatable, limited
  to the current call and 256 KiB of text, and distinct at `high` and
  `debug`. CLI and MCP share `src/generation_trace.rs` for event format
  and verbosity.
- `scripts/mcp_surface_census.py` checks the release CLI help against
  live MCP tool schemas and config round-trips. Its self-test removes a
  mapped property, adds an unclassified option and removes a matrix gate
  in separate controls.

- `src/ir/types.rs` — inline unit tests covering commutative normalization, constant folding, mixed-constant aggregation, peephole rewrites, all-constant evaluation, associative flattening, identity-mode gates, unsigned-boundary tautologies, const-selector mux collapse, and the design-aware control-port visibility rule for sequential vs comb-only descendants.
- `src/ir/compact.rs` — bounded output-table comparisons around each settled combinational pass exercise exact folds, mixed constant folds, associative flattening and gate merging. Selected merge fixtures also compare the graph after liveness compaction. Construction tests compare `intern_gate` at adjacent rungs and require a rewrite for each observed expression.
  The memory fixture also checks validation of table slots, dimensions and
  read widths.
- `src/ir/validate.rs` — inline tests cover valid modules, constant outputs, gate and drive references, output drive counts, flop IDs and D/Q and mux references, gate shapes, and local instance references. Separate `casez` tests check pattern and wildcard constancy.
  The FSM fixture checks dimensions, transition targets, Moore and Mealy
  output tables, and selector and output node widths.
  The depth-one design fixture checks the top and module names, planned
  widths, portless instances, and child bindings and exposures.
  Separate fixtures cover unknown child references and a two-module cycle.
  Plain, `case` and `casez` mux fixtures check operand counts and widths.
  Other gate fixtures check for-fold packing, reductions, bit queries,
  shifts, signed resize, slice and concat.
- `src/gen/cone.rs` — inline unit tests covering flop assemblers, `ceil_log2`, `pick_mux_arm_count`, width-adapter cases, comb-mux generation, DAG-sharing sanity, anti-collapse, dep-bearing terminal picking, coefficient-width clamping, dynamic overshift proofs, exact-selector `CaseMux` / `CasezMux` bounds cleanup, exact small-set budgeting, support caps, priority-encoder width-domain guards, selectable Slice/Concat shape guards, CLI alias behavior, and category / leaf-knob exercise coverage.
- `src/gen/mod.rs` — an inline unit test proving that a saved generator checkpoint reproduces the exact next module after restore.
- `src/gen/invariant_tests.rs` validates the module and design at settled boundaries on the actual generator path. The checkpoints compile into the unit-test build. The test checks that sharing, compaction, elaborated ports, and function projection change the sampled IR.
- `src/gen/hierarchy.rs` — inline unit tests covering control-port propagation, exact-profiled parent module shaping, recursive depth ranges, per-depth branching overrides, and current recursive hierarchy invariants.
- `src/gen/module.rs` — inline unit tests covering primary-input width shrinking, the "do not shrink full-width non-slice uses" guard, instance-input binding width preservation, and the orphan-gate consumer audit for instance inputs.
- `src/emit/sv.rs` — inline unit tests pinning emitter output on hand-built IRs: module header + endmodule + port declarations + passthrough assign, conditional omission of clk/rst_n when zero flops, canonical `always_ff @(posedge clk or negedge rst_n)` header with active-low reset branch, operator and constant rendering, Slice / Concat rendering, scalar-slice emission without illegal `[0:0]` on scalar `logic`, constant-slice folding to legal literals, Mux ternary form, both procedural case surfaces, the procedural bounded `for` surface, explicit unconnected child-output emission (`.port()`), and the exact hierarchy control-port doctrine for comb-only wrappers, direct sequential wrappers, and grandparent wrappers.
- `src/metrics.rs` — inline unit tests for empty-module, per-kind gate, flop-shape metrics, constant-vs-variable shift-rhs classification, and hierarchy design metrics for reuse, under-instantiation, parent-side composition, direct sibling helper routes, parent-cone helper-instance output support, stateful parent-output helper mixed-support output metrics, budgeted parent-cone helper allocation, unregistered helper child-input mixed-support metrics, registered helper-sourced child-input D cones, direct registered sibling helper routes, stateful parent-composed helper child-input routes, stateful parent-composed helper child-input mixed-support metrics, direct registered sibling mixed-support metrics, bounded recursive tree shape, per-depth branching profiles, and profiled on-demand interface realization.
- `src/manifest.rs` — inline tests compare successful streaming with ordinary JSON serialization. `propagates_element_error_with_completed_manifest` checks the exact completed prefix and original error for both module and design arrays.
- `src/microdesign/mod.rs` — inline unit tests. `.2a`:
  `eval_matches_known_values` (operator precedence, shift/bitwise,
  comparisons/logicals→1/0, truncating div/mod toward zero,
  ternary+unary, a localparam dependency chain),
  `eval_reports_div_by_zero_and_undefined_param` (defensive
  `EvalError` paths), `build_is_reproducible_and_seed_sensitive`
  (byte-identical IR+values per seed; distinct seeds differ),
  `stored_values_are_consistent_with_a_fresh_reeval` (the
  load-bearing oracle-no-drift invariant). `.2b`:
  `emit_sv_is_valid_unresolved_shape` (package/module/symbolic
  parameter+localparam/`PKG_REF`/`W_SIG`+`sig`/`generate
  if-else`/`endmodule`; chained decls render their symbolic expr),
  `manifest_mirrors_the_oracle` (valid JSON; every
  params/localparams/widths/generate/package_constants/const_exprs
  fact equals the `.2a` oracle), `sv_and_manifest_are_byte_reproducible`
  (same seed → identical `.sv`+`.json` across rebuilds; distinct
  seeds differ).
- `src/ir/compact.rs` — inline unit tests for bounded semantic gate merge, gate-to-endpoint semantic folding, endpoint-aware state merge, relaxed-mode bypass, reset-signature separation, self-feedback non-merge, cleanup exact-proof eligibility caps, 12-bit shallow semantic proof admission, merge/cleanup work-budget skips, the landed `ForFold` exact evaluator, late mixed-constant cleanup on the settled graph with bounded before-and-after output tables and a valid wrong-aggregate control, post-remap idempotent duplicate cleanup, no-op compaction, orphan removal, dead-flop removal, strict post-remap duplicate protection, instance-input remapping during compaction, topological-order preservation, and the large-low-support semantic-merge budget guard.
- `src/bin/tool_matrix.rs` — inline unit tests covering scenario-name uniqueness, full factorization-rung coverage, full construction-strategy coverage, coverage-gap detection, the Phase-1 / Phase-2 / Phase-3 / Phase-4 gate run-plan math, representative `share_prob`-sweep coverage, Phase-3 structured-surface coverage, the refreshed Phase-4 hierarchy coverage facts (wrapper and recursive depths, child-instance profiles, per-depth override profiles, reuse, under-instantiation, mixed parent-output coverage, parent-cone helper-output coverage, parent-output helper mixed-support coverage, stateful helper-through-flop mixed-support output coverage, unregistered helper child-input mixed-support coverage, stateful helper-through-flop child-input mixed-support coverage, registered helper-sourced child-input coverage, registered helper mixed-support coverage, registered mixed-support routing coverage, recursive non-top registered mixed-support coverage, multi-stage registered routing coverage, recursive non-top multi-stage registered no-helper routing coverage, recursive non-top direct-helper coverage, recursive non-top direct-registered-helper coverage, recursive non-top multi-stage direct-registered-helper coverage, recursive non-top helper-through-state coverage, recursive fact derivation from `DesignMetrics`, and required knob-attempt coverage including the plain `hierarchy_sibling_route_prob` route axis, the registered sibling mixed-support route axis, and recursive non-top registered sibling mixed-support coverage, recursive non-top unregistered parent-composed mixed-support child-input coverage, and recursive non-top parent-port-composed output coverage), design-level metrics/report embedding, design-level Yosys invocation shaping, legacy `.sv` bootstrap resume, same-binary generator-checkpoint resume for both module and design artifacts, `sv`-hash mismatch rejection, and legacy-checkpoint upgrade.
- `tests/pipeline.rs` — integration tests covering cross-seed validity, reproducibility across strategies, motif sweeps, both constant- and variable-shift surfaces, the landed procedural case/casez/for-fold surfaces, the landed selectable `Slice` / `Concat` surface, the hierarchy surface (legacy depth-1 wrapper exact/reuse/under-instantiation plus bounded recursive tree shape, per-depth branching profiles, exact profiled on-demand child interfaces, sibling-routed child inputs, parent-composed child-input bindings, parent-cone helper-instance child-input bindings, direct sibling helper routes, recursive non-top direct sibling helper routes, recursive non-top direct registered sibling helper routes, recursive non-top multi-stage direct registered sibling helper routes, recursive non-top multi-stage registered sibling routes without helpers, recursive non-top multi-stage registered mixed-support routes without helpers, recursive non-top multi-stage registered parent-composed helper routes, recursive non-top registered parent-composed helper routes, recursive non-top registered parent-composed helper mixed-support routes, unregistered parent-composed helper child-input mixed-support routes, parent-cone helper-instance parent-output composition, recursive non-top parent-output helper mixed-support composition, budgeted parent-cone helper allocation, budgeted parent-output helper composition, recursive non-top parent-output helper budget composition, stateful parent-output helper routing through parent-local flops, recursive non-top stateful parent-output helper routing through parent-local flops, recursive non-top stateful parent-output helper budget composition, registered helper-sourced child-input D cones, direct registered sibling helper routes, multi-stage direct registered sibling routes through earlier parent-local Qs, multi-stage direct registered sibling helper routes through helper-sourced parent Qs, multi-stage registered parent-composed helper routes through helper-sourced parent Qs, stateful parent-composed helper child-input routes through parent-local flops, recursive non-top stateful parent-composed helper child-input routes through parent-local flops, local parent flops, registered sibling-routed child-input bindings, direct registered sibling mixed-support child-input bindings, recursive non-top direct registered sibling mixed-support child-input bindings, recursive non-top unregistered parent-composed mixed-support child-input bindings without helper instances, recursive non-top parent-port-composed parent-output bindings without helper instances or parent-local state, registered parent-composed child-input bindings, registered mixed-support child-input bindings, recursive non-top registered mixed-support child-input bindings, multi-stage registered parent-composed child-input bindings, recursive non-top multi-stage registered parent-composed child-input bindings without helpers, mixed parent-port / child-output parent outputs, and module-name uniqueness across batched hierarchy designs), the first parent-side composition surface over child outputs, all live gate categories, zero-orphan / zero-duplicate-operand doctrine guards, input-surface finalisation, associative / constant-fold / peephole / compaction counters, knob-roll telemetry, and `ir_node_order_violation_census` — the `IR-NODE-ORDER-CLAIM.1` producer, which reports how many gates read an operand at or above their own `NodeId` at default knobs over a 40-seed window (**0.41–0.52 %** of gates in **32–36 of 40** modules across three windows, **540 of 540** of them `Constant`; the window is moved with `IR_NODE_ORDER_SEED_START`) and asserts only its **denominators**, because the ruling on the falsified `compact_node_ids` invariant is `.2`'s; and `ir_node_order_metrics_depth_is_order_independent`, which recomputes `max_gate_depth` by memoized recursion and requires agreement with `metrics.rs`'s **ascending forward** depth pass — the one enumerated consumer that assumes operands precede their gate, sound only while every outranking operand is a `Constant` (measured **40/40** modules, deepest 94); and `ir_node_order_outranking_operands_are_constants`, the gate decision `0127` installs in place of the false invariant — *a gate's operands precede it unless the operand is a `Constant`* — floored on both the gate count and on the class being non-empty, so a window that stopped sampling it cannot pass silently.
- `tests/book_examples.rs` — std-only mdBook copy-paste-runnable gate (`BOOK-EXAMPLES-RUNNABLE.2.2`, 2026-05-18). Its tests: `every_runnable_book_bash_block_succeeds` (builds release `anvil` once; parses every ```bash fence in `book/src/*.md`; honours the `<!-- book-test: skip — <reason> -->` sentinel; substitutes `cargo run --release --`→`"$ANVIL"`; **panics** on any unclassified residual `cargo`/bare-`anvil`/external-tool so a gap can never be silent; runs each non-skipped block via `bash -eu -o pipefail` in a fresh temp CWD, offline, child stdio→temp files (not pipes — a default module is ≈86 KB > the ≈64 KB OS pipe buffer; a piped+undrained wait deadlocks), defensive 600 s timeout, asserts exit 0), `harness_detects_a_broken_command` (negative control — a broken flag must fail, so green is non-vacuous), `skip_sentinels_have_reasons`, and `skip_sentinel_reason_rejects_reasonless_sentinels`. CI gates this via `cargo test` + the `.github/workflows/ci.yml` `mdbook test book` step.
  The classifier recognizes a bare command on the first line and on indented
  lines. The child process receives the executable path through its environment.
- `tests/snapshots.rs` — generates each canonical case twice and compares the bytes. The ignored export test materializes the same six cases in `.cache/scratch/reproducibility/` for the between-revision review in `COMMIT.md`.
- `examples/generate_one.rs` — the minimal library-usage example (`cargo run --example generate_one`): `Config { seed, ..default }` → `Generator::new` → `generate_module()` → `anvil::emit::to_sv`, printed to stdout. It asserts nothing, so it is not a test; it is a live COMPILE gate on the public library surface — `cargo check --all-targets` and `cargo test --all-targets` build it, so a breaking change to `Config`, `Generator` or `emit::to_sv` fails the `COMMIT.md` hygiene box rather than rotting in prose.
- `tests/yosys_shiftadd_hint.rs` exercises the live Yosys hint exemption and its adjoining rewrite boundary through both downstream synthesis plans. Run it explicitly with Yosys on `PATH`.
- **Test counts are deliberately not printed here.** They decay the moment a test
  lands, and this file used to carry a second copy of the per-file list that
  `book/src/architecture.md` published — the two had rotted to *different* wrong
  values for the same file (`src/metrics.rs`: the book said 18, this file said 20,
  the truth was 31). Derive them instead, with the commands
  `book/src/architecture.md` "Testing strategy" publishes: `grep -c '#[test]' <file>`
  for one file, the `grep -rc` + `awk` one-liner for the crate, and
  `cargo test --lib -- --list | tail -1` for what actually runs. Doc-tests: 0.
- No external Verilator / Yosys smoke tests are wired into `cargo test`
  yet. A repo-owned `tool_matrix` harness now exists for broader
  sweeps; the smoke matrix is green, the full current-code Phase 1
  gate is now closed via
  `anvil-tool-matrix-phase1-real-r21/tool_matrix_report.json`
  (1005 modules, `coverage_gaps = []`, and 1005/0 pass-fail in
  Verilator plus both repo-owned Yosys modes), and the representative
  Phase 2 sharing gate is now closed via
  `anvil-tool-matrix-phase2-share-r1/tool_matrix_report.json`
  (216 modules, `coverage_gaps = []`, and 216/0 pass-fail in Verilator
  plus both repo-owned Yosys modes), and the new dedicated Phase 3
  structured gate is now closed via
  `anvil-tool-matrix-phase3-structured-r4/tool_matrix_report.json`
  (210 modules, `coverage_gaps = []`, and 210/0 pass-fail in Verilator
  plus both repo-owned Yosys modes). A first real hierarchy smoke now
  exists too at `anvil-hierarchy-smoke-r1`, clean in Verilator,
  Yosys `synth -noabc`, and the repo-owned ABC path for a depth-1
  wrapper design. A focused current-code parent-composition smoke now
  exists too at `anvil-hier-parent-compose-smoke-r1`, clean in the
  same three lanes while its manifest proves `top_parent_composed_outputs > 0`
  and `top_instance_output_dependency_fraction = 1.0`. The dedicated
  latest full downstream-clean Phase 4 hierarchy gate is closed at
  `anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`
  (840 designs, `coverage_gaps = []`, and 840/0 pass-fail in Verilator
  plus both repo-owned Yosys modes). That refreshed report now covers
  wrapper exact / reuse / under-instantiation plus recursive depth `2`,
  mixed recursive depth range `2:3`, explicit child-sourcing modes
  `library` and `on-demand`, child-instance profiles `2`, `4`, `2:3`,
  and `1:3`, the per-depth override profile `0=4:4,1=2:2`, real mixed
  shallow/deep recursive realization, real on-demand child sourcing,
  exact profiled child-interface synthesis, real parent-side composition above instance outputs, real sibling-routed hierarchy child inputs, real registered sibling-routed child inputs, direct registered sibling mixed-support child-input bindings, real registered parent-composed child-input bindings, registered mixed-support child-input bindings, recursive non-top registered mixed-support child-input bindings, multi-stage registered parent-composed child-input bindings, recursive non-top multi-stage registered parent-composed child-input bindings without helpers, multi-stage registered sibling-routed child-input bindings, recursive non-top multi-stage registered sibling-routed child-input bindings without helpers, recursive non-top multi-stage registered mixed-support child-input bindings without helpers, multi-stage direct registered sibling helper bindings, recursive non-top multi-stage direct registered sibling helper bindings, recursive non-top multi-stage registered parent-composed helper bindings, real parent-composed child-input bindings, parent-cone helper-instance child-input bindings, parent-output helper-instance composition, recursive non-top parent-output helper routing, recursive non-top stateful parent-output helper routing, recursive non-top parent-output multi-helper budget evidence, recursive non-top child-input multi-helper budget evidence, recursive non-top stateful multi-helper budget evidence, stateful parent-output helper routing through parent-local flops, recursive non-top stateful parent-output helper routing through parent-local flops, stateful parent-composed helper child-input routing through parent-local flops, recursive non-top stateful parent-composed helper child-input routing through parent-local flops, recursive non-top direct sibling helper routing, recursive non-top direct registered sibling helper routing, recursive non-top multi-stage direct registered sibling helper routing, recursive non-top multi-stage registered parent-composed helper routing, recursive non-top registered parent-composed helper routing, recursive non-top registered parent-composed helper mixed-support routing, recursive non-top parent-output helper mixed-support routing, budgeted multi-helper allocation, registered parent-composed helper-sourced child-input D cones, real mixed parent-port / child-output parent outputs, and real local parent flops, stateful helper-backed parent-output mixed-support routing, unregistered parent-composed helper child-input mixed-support routing, stateful helper-through-flop child-input mixed-support routing, direct registered sibling mixed-support routing, and recursive non-top direct registered sibling mixed-support routing, and recursive non-top unregistered parent-composed mixed-support child-input routing without helper instances, and recursive non-top parent-port-composed parent-output routing without helper instances or parent-local state, recursive non-top parent-port-composed parent-output routing that mixes parent data ports, child outputs, and parent-local Qs without helper instances, recursive non-top stateful unregistered parent-composed mixed-support child-input routing through parent-local Qs without helper instances, recursive non-top parent-local flops gated as a first-class coverage fact, recursive parent-local flops gated at exact hierarchy depth 3, recursive non-top unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 3 without helpers, recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 3 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 3 without helpers, and recursive non-top stateful parent-composed mixed-support child inputs gated at exact hierarchy depth 3 without helpers, and recursive non-top parent-local flops gated at exact hierarchy depth 4, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 4 without helpers, and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 4 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 4 without helpers, and recursive non-top stateful parent-composed mixed-support child inputs gated at exact hierarchy depth 4 without helpers, and recursive non-top parent-local flops gated at exact hierarchy depth 5, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 5 without helpers, and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 5 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 5 without helpers, and recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 5 without helpers — closing the depth-5 sweep, and recursive non-top parent-local flops gated at exact hierarchy depth 6 — opening the depth-6 axis, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 6 without helpers, and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 6 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 6 without helpers, and recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 6 without helpers (2,2 calibrated) — closing the depth-6 sweep, and recursive non-top parent-local flops gated at exact hierarchy depth 7 — opening the depth-7 axis, and recursive non-top mixed-support child inputs gated at exact hierarchy depth 7 without helpers (2,2 calibrated), and recursive non-top parent-port-composed parent outputs gated at exact hierarchy depth 7 without helpers or state, and recursive non-top stateful parent-port-composed parent outputs gated at exact hierarchy depth 7 without helpers, recursive non-top stateful unregistered parent-composed mixed-support child inputs gated at exact hierarchy depth 7 without helpers (2,2 calibrated) — closing the depth-7 sweep, recursive non-top registered parent-composed child-input bindings that chain through three or more parent-local flop stages without helpers — opening a chain-depth axis above the closed depth-3..7 sweeps, a recursive non-top internal parent saturating a parent-cone helper budget of 5 helpers — extending the helper-budget axis above the previous budget-3 baseline, and per-module canonical signatures as the first slice of hierarchy-aware identity instrumentation, plus a depth-1 wrapper-lane scenario proving the planner can emit structurally-duplicate Module definitions under tight constraints (HIERARCHY-AWARE-IDENTITY.2). The `r61` full downstream-clean report also records the direct sibling helper route, direct registered sibling helper route, stateful parent-output helper route, multi-stage direct registered sibling helper route, multi-stage registered parent-composed helper route, recursive non-top parent-output helper route, recursive non-top parent-output helper mixed-support route, recursive non-top stateful parent-output helper route, recursive non-top parent-output multi-helper budget evidence, recursive non-top child-input multi-helper budget evidence, recursive non-top stateful multi-helper budget evidence, recursive non-top registered mixed-support routing, recursive non-top multi-stage registered parent-composed no-helper routing, recursive non-top multi-stage registered sibling no-helper routing, recursive non-top multi-stage registered mixed-support no-helper routing, and recursive non-top registered parent-composed helper mixed-support routing. The stale-total-budget `r22` run is clean but insufficient root-cause evidence at 126 designs; `r23` is the historical pre-direct-helper full bank; `r24` is the historical coverage-only direct-helper policy proof; `r25` is the previous direct-helper full bank, `r26` is the previous multi-stage registered sibling bank, `r27` is the previous stateful parent-output helper bank, `r28` is the previous multi-stage direct registered sibling helper bank, `r29` is the previous multi-stage registered parent-composed helper bank, `r30` is the previous stateful parent-composed helper full bank, `r31` is the previous recursive helper-state full bank, `r32` is root-cause evidence for the exact-selector `CaseMux` / `CasezMux` shift-cleanup fix, `r33` is the pre-compact-normalization recursive direct-helper bank, `r34` is the previous recursive direct-helper full bank, `r35` is the previous recursive direct registered-helper full bank, `r36` is the previous recursive registered parent-composed helper full bank, `r37` is the previous recursive non-top multi-stage direct registered helper full bank, `r38` is the previous recursive non-top multi-stage registered parent-composed helper full bank, `r39` is the previous recursive non-top parent-output helper full bank, `r40` is the previous recursive non-top stateful parent-output helper full bank, `r41` is the previous recursive non-top parent-output multi-helper budget full bank, `r42` is the previous recursive non-top stateful multi-helper budget full bank, `r43` is the previous recursive non-top child-input multi-helper budget full bank, `r44` is the previous recursive non-top registered mixed-support routing full bank, `r45` is the previous recursive non-top registered parent-composed multistage no-helper full bank, `r46` is the previous recursive non-top registered sibling multistage no-helper full bank, `r47` is the previous recursive non-top registered mixed-support multistage no-helper full bank, `r48` is the previous recursive non-top registered parent-composed helper mixed-support full bank, `r49` is the previous recursive non-top parent-output helper mixed-support full bank, `r50` is the previous accumulated mixed-support hierarchy full bank, `r51` is the previous direct registered sibling mixed-support hierarchy full bank, and `r52` is the previous recursive direct registered sibling mixed-support hierarchy full bank, and `r53` is the previous recursive parent-composed mixed-support child-input hierarchy full bank, and `r54` is the previous recursive parent-port-composed parent-output hierarchy full bank, `r55` is the previous recursive stateful parent-port-composed parent-output hierarchy full bank, `r56` is the previous recursive stateful unregistered parent-composed mixed-support child-input hierarchy full bank, and `r57` is the previous hierarchy full bank that gated recursive non-top parent-local flops as a first-class coverage fact, `r58` is the previous hierarchy full bank that pushed recursive parent-local flops to exact hierarchy depth 3, `r59` is the previous hierarchy full bank that pushed recursive non-top unregistered parent-composed mixed-support child inputs to exact hierarchy depth 3, `r60` is the previous hierarchy full bank that pushed recursive non-top parent-port-composed parent outputs to exact hierarchy depth 3, `r61` is the previous hierarchy full bank that pushed recursive non-top stateful parent-port-composed parent outputs to exact hierarchy depth 3, and `r62` is the previous hierarchy full bank that closed the depth-3 push, `r63` is the previous hierarchy full bank that opened the depth-4 axis, and `r64` is the previous hierarchy full bank that extended the depth-4 axis to mixed-support child inputs, `r65` is the previous hierarchy full bank that extended the depth-4 axis to parent-port-composed parent outputs, and `r66` is the previous hierarchy full bank that extended the depth-4 axis to stateful parent-port-composed parent outputs, `r67` is the previous hierarchy full bank that closed the depth-4 sweep, `r68` is the previous hierarchy full bank that opened the depth-5 axis, `r69` is the previous hierarchy full bank that extended the depth-5 axis with mixed-support child inputs, `r70` is the previous hierarchy full bank that extended the depth-5 axis with parent-port-composed parent outputs, `r71` is the previous hierarchy full bank that extended the depth-5 axis with stateful parent-port-composed parent outputs, `r72` is the previous hierarchy full bank that closed the depth-5 sweep with stateful unregistered parent-composed mixed-support child inputs, `r73` is the previous hierarchy full bank that opened the depth-6 axis with parent-local flops, and `r74` is the previous hierarchy full bank that extended the depth-6 axis with mixed-support child inputs, `r75` is the previous hierarchy full bank that extended the depth-6 axis with parent-port-composed parent outputs, and `r76` is the previous hierarchy full bank that extended the depth-6 axis with stateful parent-port-composed parent outputs, `r77` is the previous hierarchy full bank that closed the depth-6 sweep with stateful unregistered parent-composed mixed-support child inputs, `r78` is the previous hierarchy full bank that opened the depth-7 axis, and `r79` is the previous hierarchy full bank that extended the depth-7 axis with mixed-support child inputs, and `r80` is the previous hierarchy full bank that extended the depth-7 axis with parent-port-composed parent outputs, and `r81` is the previous hierarchy full bank that extended the depth-7 axis with stateful parent-port-composed parent outputs. The `r82` full downstream-clean report records
  `saw_hierarchy_parent_port_composed_outputs = true`,
  `saw_hierarchy_registered_mixed_support_routing = true`,
  `saw_hierarchy_registered_sibling_mixed_support_routing = true`,
  `saw_recursive_hierarchy_registered_sibling_mixed_support_routing = true`,
  `saw_hierarchy_mixed_support_child_inputs = true`,
  `saw_recursive_hierarchy_mixed_support_child_inputs = true`,
  `saw_recursive_hierarchy_parent_port_composed_outputs = true`,
  `saw_recursive_hierarchy_registered_mixed_support_routing = true`,
  `saw_hierarchy_registered_multistage_routing = true`,
  `saw_recursive_hierarchy_registered_multistage_routing = true`,
  `saw_recursive_hierarchy_registered_multistage_mixed_support_routing = true`,
  `saw_hierarchy_registered_multistage_sibling_routing = true`,
  `saw_recursive_hierarchy_registered_multistage_sibling_routing = true`,
  `saw_hierarchy_registered_multistage_parent_cone_instance_routing = true`,
  `saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing = true`,
  `saw_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing = true`,
  `saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing = true`,
  `saw_hierarchy_parent_composed_parent_cone_instance_flop_routing = true`,
  `saw_hierarchy_parent_cone_instance_routing = true`,
  `saw_hierarchy_parent_cone_instance_outputs = true`,
  `saw_recursive_hierarchy_parent_cone_instance_outputs = true`,
  `saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs = true`,
  `saw_recursive_hierarchy_parent_cone_instance_flop_outputs = true`,
  `saw_recursive_multiple_parent_cone_instances_per_parent = true`,
  `saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs = true`,
  `saw_recursive_multiple_parent_cone_instances_per_parent_through_flops = true`,
  `saw_multiple_parent_cone_instances_per_parent = true`,
  `saw_hierarchy_registered_parent_cone_instance_routing = true`,
  `saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing = true`,
  `saw_hierarchy_direct_sibling_parent_cone_instance_routing = true`,
  `saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing = true`,
  `saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing = true`,
  `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing = true`,
  `saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs = true`,
  `saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs = true`,
  `saw_hierarchy_parent_cone_instance_mixed_support_routing = true`,
  `saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing = true`,
  `saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`,
  and
  `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`, so the earlier
  coverage-only probes at
  `anvil-tool-matrix-phase4-parent-port-coverage-r1/tool_matrix_report.json`,
  `anvil-tool-matrix-phase4-registered-mixed-r1/tool_matrix_report.json`,
  and `anvil-tool-matrix-phase4-registered-multistage-r1/tool_matrix_report.json`
  are now historical policy breadcrumbs rather than the strongest
  current evidence. The earlier coverage-only proof at
  `anvil-tool-matrix-phase4-recursive-direct-helper-r32/tool_matrix_report.json`
  and
  `anvil-tool-matrix-phase4-recursive-helper-state-r31/tool_matrix_report.json`
  are now historical policy breadcrumbs because the full `r87` bank
  carries the recursive non-top helper routes through Verilator and both
  repo-owned Yosys modes.
  The focused smokes at
  `anvil-hier-reuse-smoke-r1`,
  `anvil-hier-under-smoke-r2`,
  `anvil-hier-range-smoke-r1`, and
  `anvil-hier-depth-profile-smoke-r1`, and
  `anvil-hier-mixed-depth-smoke-r1`, and
  `anvil-hier-profiled-ondemand-smoke-r1`, and
  `anvil-hier-sibling-routing-smoke-r1`,
  `anvil-hier-child-input-cone-smoke-r1`,
  `anvil-hier-parent-state-smoke-r1`,
  `anvil-hier-registered-sibling-smoke-r1`,
  `anvil-hier-registered-child-input-cone-smoke-r2`,
  `anvil-parent-cone-instance-smoke-r1`, and
  `cargo test recursive_hierarchy_sibling_routes_can_use_helper_instances_below_top`, and
  `cargo test recursive_hierarchy_registered_sibling_routes_can_use_helper_instances_below_top`,
  `cargo test recursive_hierarchy_registered_sibling_routes_can_chain_helper_instances_below_top`,
  `cargo test recursive_hierarchy_registered_sibling_routes_can_chain_without_helpers_below_top`, and
  `cargo test hierarchy_sibling_routes_can_use_helper_instances`, and
  `cargo test hierarchy_registered_sibling_routes_can_use_helper_instances` remain useful targeted
  proofs, while the old `anvil-tool-matrix-phase4-hierarchy-r7`
  report is now the historical wrapper-baseline artifact, `r9` is the
  pre-mixed recursive bank, `r10` is the pre-on-demand mixed-depth
  bank, `r11` is the first explicit child-sourcing bank, `r15` is the
  pre-parent-state bank, `r16` is the pre-registered-sibling-route
  bank, `r17` is the pre-registered-parent-composed-route bank, `r18`
  is the first registered-parent-composed bank, `r20` is the
  pre-parent-cone helper-instance bank, `r31` is the previous recursive
  helper-state bank, `r32` is the failed direct-helper run that exposed
  the CaseMux/Casez warning-cleanup gap, `r33` is the
  pre-compact-normalization recursive direct-helper bank, `r34` is the
  previous recursive direct-helper bank, `r35` is the previous recursive
  direct registered-helper bank, `r36` is the previous recursive registered parent-composed helper bank, `r37` is the previous recursive non-top multi-stage direct registered helper bank, `r38` is the previous recursive non-top multi-stage registered parent-composed helper bank, `r39` is the previous recursive non-top parent-output helper bank, `r40` is the previous recursive non-top stateful parent-output helper bank, `r41` is the previous recursive non-top parent-output multi-helper budget bank, `r42` is the previous recursive non-top stateful multi-helper budget bank, `r43` is the previous recursive non-top child-input multi-helper budget bank, `r44` is the previous recursive non-top registered mixed-support routing bank, `r45` is the previous recursive non-top registered parent-composed multistage no-helper bank, `r46` is the previous recursive non-top registered sibling multistage no-helper bank, `r47` is the previous recursive non-top registered mixed-support multistage no-helper bank, `r48` is the previous recursive non-top registered parent-composed helper mixed-support bank, `r49` is the previous recursive non-top parent-output helper mixed-support bank, `r50` is the previous accumulated mixed-support hierarchy full bank, `r51` is the previous direct registered sibling mixed-support hierarchy full bank, `r52` is the previous recursive direct registered sibling mixed-support hierarchy full bank, `r53` is the previous recursive parent-composed mixed-support child-input hierarchy full bank, `r54` is the previous recursive parent-port-composed parent-output hierarchy full bank, `r55` is the previous recursive stateful parent-port-composed parent-output hierarchy full bank, `r56` is the previous recursive stateful unregistered parent-composed mixed-support child-input hierarchy full bank, `r57` is the previous hierarchy full bank that gated recursive non-top parent-local flops as a first-class coverage fact, `r58` is the previous hierarchy full bank that pushed recursive parent-local flops to exact hierarchy depth 3, `r59` is the previous hierarchy full bank that pushed recursive non-top unregistered parent-composed mixed-support child inputs to exact hierarchy depth 3 without helpers, `r60` is the previous hierarchy full bank that pushed recursive non-top parent-port-composed parent outputs to exact hierarchy depth 3 without helpers or state, `r61` is the previous hierarchy full bank that pushed recursive non-top stateful parent-port-composed parent outputs to exact hierarchy depth 3 without helpers, `r62` is the previous hierarchy full bank that closed the depth-3 push with recursive non-top stateful parent-composed mixed-support child inputs at exact hierarchy depth 3 without helpers, `r63` is the previous hierarchy full bank that opened the depth-4 axis with recursive non-top parent-local flops at exact hierarchy depth 4, `r64` is the previous hierarchy full bank that extended the depth-4 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 4 without helpers, `r65` is the previous hierarchy full bank that extended the depth-4 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 4 without helpers or state, `r66` is the previous hierarchy full bank that extended the depth-4 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 4 without helpers, `r67` is the previous hierarchy full bank that closed the depth-4 sweep with recursive non-top stateful parent-composed mixed-support child inputs at exact hierarchy depth 4 without helpers, `r68` is the previous hierarchy full bank that opened the depth-5 axis with recursive non-top parent-local flops at exact hierarchy depth 5, `r69` is the previous hierarchy full bank that extended the depth-5 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 5 without helpers, `r70` is the previous hierarchy full bank that extended the depth-5 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 5 without helpers or state, `r71` is the previous hierarchy full bank that extended the depth-5 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 5 without helpers, `r72` is the previous hierarchy full bank that closed the depth-5 sweep with recursive non-top stateful unregistered parent-composed mixed-support child inputs at exact hierarchy depth 5 without helpers, `r73` is the previous hierarchy full bank that opened the depth-6 axis with recursive non-top parent-local flops at exact hierarchy depth 6, `r74` is the previous hierarchy full bank that extended the depth-6 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 6 without helpers (2,2 calibrated), `r75` is the previous hierarchy full bank that extended the depth-6 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 6 without helpers or state, `r76` is the previous hierarchy full bank that extended the depth-6 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 6 without helpers, `r77` is the previous hierarchy full bank that closed the depth-6 sweep with recursive non-top stateful unregistered parent-composed mixed-support child inputs at exact hierarchy depth 6 without helpers (2,2 calibrated), `r78` is the previous hierarchy full bank that opened the depth-7 axis with recursive non-top parent-local flops at exact hierarchy depth 7, `r79` is the previous hierarchy full bank that extended the depth-7 axis with recursive non-top mixed-support child inputs at exact hierarchy depth 7 without helpers (2,2 calibrated), `r80` is the previous hierarchy full bank that extended the depth-7 axis with recursive non-top parent-port-composed parent outputs at exact hierarchy depth 7 without helpers or state, `r81` is the previous hierarchy full bank that extended the depth-7 axis with recursive non-top stateful parent-port-composed parent outputs at exact hierarchy depth 7 without helpers, `r82` is the previous hierarchy full bank that closed the depth-7 sweep with recursive non-top stateful unregistered parent-composed mixed-support child inputs at exact hierarchy depth 7 without helpers (2,2 calibrated), `r83` is the previous hierarchy full bank that opened a chain-depth axis above the closed depth-3..7 sweeps with recursive non-top registered parent-composed three-stage chain coverage, `r84` is the previous hierarchy full bank that extended the helper-budget axis above the previous budget-3 baseline with recursive non-top parent-cone helper budget 5 coverage, `r85` is the previous hierarchy full bank that added canonical module signatures as the first slice of hierarchy-aware identity instrumentation, `r86` is the previous hierarchy full bank that proved the planner can emit structurally-duplicate Module definitions under tight constraints (HIERARCHY-AWARE-IDENTITY.2), `r87` is the current hierarchy full bank that implements the post-finalisation module-dedup pass under the opt-in `Config::hierarchy_module_dedup` knob and proves it downstream-clean (HIERARCHY-AWARE-IDENTITY.4 + .5; tree complete), and the aborted `r8`
  rerun is historical
  runtime evidence that the Phase 4 gate should use a
  hierarchy-focused sequential leaf profile instead of silently
  borrowing the fattest Phase 1 leaf-stress shape.

## Known weaknesses (visible in code today)

- The broader signoff-grade cleanliness matrix described in
  `ROADMAP.md` now has a repo-owned implementation in
  `src/bin/tool_matrix.rs`, and the focused smoke matrix is currently
  green after `SIGNOFF-SURFACE-EXPANSION.1`: 17/17 clean in Verilator
  and 17/17 clean in Yosys under `--yosys-mode without-abc`, with
  `coverage_gaps = []` and both CDC facts lit. The harness now treats
  warnings as failures, so "green" here means no errors and no
  warnings, not merely zero non-zero exits. The repo-owned gate surface
  now also includes the dedicated `--phase2-share-gate`, whose
  normalized `share_sweep` summary proves that stronger `share_prob`
  increases the *fraction* of shared nodes even though the raw shared
  node count falls as the graph collapses.
- `NodeId`-as-identity is still conservative for state, but it is no
  longer flop-only: endpoint-preserving duplicate flops and
  deterministic generated FSM blocks merge under the live proof
  discipline. Opt-in module-dedup identity exists for hierarchy
  templates; current memories remain state-by-instance under a focused
  full-factorization regression because their stored contents are not
  reset-defined; opt-in hierarchy module dedup remains structural-only
  under a focused regression; broader sequential equivalence,
  memory-state merging beyond that boundary, and deeper hierarchical
  equivalence remain open work.
- Phase 4 is no longer only the first depth-1 slice. The legacy exact
  wrapper lane is still real, and the repo-owned Phase 4 gate now also
  banks the current representative bounded-recursive hierarchy surface,
  including the mixed-depth recursive axis and explicit `library` vs
  `on-demand` child sourcing. Current HEAD now also has a real
  combinational sibling-routing surface, parent-composed child-input
  cone surface, parent-cone helper-instance child-input route,
  parent-cone helper-instance parent-output route,
  budgeted parent-cone helper allocation,
  registered helper-sourced child-input D cones,
  direct sibling helper routing,
  direct registered sibling helper routing,
  multi-stage direct registered sibling helper routing,
  optional local parent flops, a registered sibling-route surface that
  can now chain through earlier parent-local Qs, a registered parent-composed
  child-input route surface, and mixed parent-port / child-output
  parent outputs. Current HEAD also lets direct registered sibling routes
  mix parent-port support into the sibling/helper-backed D path without
  registered parent-composed classification. Current HEAD also lets the registered
  parent-composed child-input route mix parent data ports with sibling
  outputs and chain through earlier parent-local Qs, and lets
  parent-composed helper child-input routes consume helper-sourced
  parent-local Qs without becoming registered child-input bindings,
  including below the top parent in an exact-depth-2 recursive
  hierarchy. Direct registered sibling routing can also chain through
  earlier parent-local Qs below the top parent without helper instances
  or parent-composed D logic, and the registered mixed-support route now
  has a direct metric/proof for combining parent ports, child outputs,
  and earlier parent-local Qs below the top parent without helpers.
  Direct sibling helper routing, direct
  registered sibling
  helper routing, multi-stage direct registered sibling helper routing,
  registered parent-composed helper D-cone routing, registered
  parent-composed helper mixed-support routing, parent-output helper
  routing, parent-output helper mixed-support routing, stateful parent-output helper routing, and multi-helper budget evidence are also proved below the top parent in the recursive
  exact-depth-2 lane. These surfaces are proved
  numerically in focused smokes and the full downstream-clean `r87`
  hierarchy bank. The `r87` bank requires
  `saw_hierarchy_parent_port_composed_outputs`,
  `saw_hierarchy_registered_mixed_support_routing`,
  `saw_hierarchy_registered_sibling_mixed_support_routing`,
  `saw_recursive_hierarchy_registered_sibling_mixed_support_routing`,
  `saw_recursive_hierarchy_registered_mixed_support_routing`,
  `saw_hierarchy_registered_multistage_routing`,
  `saw_recursive_hierarchy_registered_multistage_routing`,
  `saw_recursive_hierarchy_registered_multistage_mixed_support_routing`,
  `saw_hierarchy_registered_multistage_sibling_routing`,
  `saw_recursive_hierarchy_registered_multistage_sibling_routing`, and
  `saw_hierarchy_registered_multistage_parent_cone_instance_routing`,
  `saw_hierarchy_parent_composed_parent_cone_instance_flop_routing`,
  `saw_hierarchy_parent_cone_instance_routing`,
  `saw_hierarchy_parent_cone_instance_outputs`,
  `saw_recursive_multiple_parent_cone_instances_per_parent`,
  `saw_multiple_parent_cone_instances_per_parent`,
  `saw_hierarchy_registered_parent_cone_instance_routing`,
  `saw_hierarchy_direct_sibling_parent_cone_instance_routing`,
  `saw_hierarchy_direct_registered_sibling_parent_cone_instance_routing`,
  `saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing`,
  `saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing`,
  `saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing`,
  `saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing`,
  `saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing`,
  `saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing`,
  `saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs`,
  `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing`,
  `saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs`,
  `saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs`,
  `saw_hierarchy_parent_cone_instance_mixed_support_routing`,
  `saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing`,
  `saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing`, and
  `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing`.
  The next honest work is broader helper-instance placement beyond the current
  parent-composed child-input, stateful parent-composed child-input,
  recursive non-top stateful parent-composed child-input,
  recursive non-top direct sibling, recursive non-top direct registered
  sibling, recursive non-top multi-stage direct registered sibling,
  recursive non-top multi-stage registered parent-composed helper,
  recursive non-top registered parent-composed helper, recursive non-top parent-output helper, recursive non-top stateful parent-output helper, recursive non-top parent-output multi-helper budget, recursive non-top child-input multi-helper budget, recursive non-top stateful multi-helper budget, direct sibling,
  direct registered sibling, registered child-input,
  budgeted parent-output helper, stateful parent-output helper, and
  multi-stage direct registered helper slices,
  broader registered
  hierarchy routing/composition where it is structurally warranted, and
  future hierarchy-aware identity.
- `emit::sv::render_gate` for `Concat` joins operand names with commas (correct SV); the IR does not currently distinguish per-operand widths in storage because every current producer of `Concat` either replicates a single source or concatenates uniform-width bits. When variadic `Concat` with mixed widths becomes a real motif, the IR shape is still adequate (widths are a property of each operand node, not of the `Concat` itself), but a generator-side helper will need to compose such shapes carefully.

## Build hygiene
- `cargo check --all-targets` — clean.
- `cargo test` — **COMPLETED full-suite green (`CI-GATE-HEALTH.5b`,
  `2026-08-12`): 194 s wall including the build, 0 failures.** This
  supersedes the long-standing "monitored attempt stopped at 90.7 % RAM;
  not a completed full-suite result" note, which was true under the old
  build profile. The crate had **no `[profile]` section at all**, so the
  whole suite compiled at `opt-level = 0`; `[profile.test] opt-level = 2`
  (with `debug-assertions` and `overflow-checks` written explicitly, so no
  assertion coverage is lost) took `tests/pipeline.rs` from **959.18 s to
  76.77 s** locally. **The cost is no longer concentrated:** per-target,
  `book_examples` 82.69 s, `pipeline` 76.77 s, and every other target under
  **0.32 s** — where `pipeline` had been 89.0 % of the CI step.
- `cargo test --test snapshots` — clean (6/6 byte-identical snapshot
  guard); unaffected by the profile change, which is what proves the DUT
  output is byte-identical.
- `cargo test --test book_examples` — clean (3/3).
- `cargo clippy --all-targets -- -D warnings` — clean.
- `cargo fmt --all --check` — clean.
- `mdbook build book` — clean.
- The pre-commit hook and CI run `scripts/check_artifact_index.sh` against
  the Git index, then materialize the three documentation indexes with
  `scripts/refresh_indexes.sh` for the doctrine checks.
- `MEMORY-ARCH` uses the same staged or clean-tip comparison for task-part
  date fields and rollover capacity. The capacity check reads the earlier
  registry and update history, and checks reciprocal same-change successors.
- `NO-BOOT-VOLUME-REFS` checks indexed shell scripts for one-line `mktemp`
  substitutions without a template. The wider scratch census reports
  ambiguous destinations for review.
- Claude Code routes `Write`, `Edit`, and literal single-line Bash output
  destinations through the scratch device check. The protocol probe exercises
  the callback against the checkout and another device using only metadata.
  Its `--live` option checks all three routes in the local Claude Code executable
  through the repository's loopback fixture and isolated scratch settings.
- The verification pipeline hook uses `scripts/hooks/pipeline_segments.py`
  for operator detection with the shared shell quote scanner and skips
  complete here-documents with supported literal contents.
  The hook checks each pipeline's first command. It accepts a logged wrapper
  through the wrapper's explicit `--log FILE` option before `-- COMMAND`.
- `scripts/check_doctrines.sh` — the doctrine-enforcement registry+driver
  (`DOCTRINE-ENFORCEMENT-ADOPTION`, decision `0026`) — clean: every registered
  doctrine `PASS` (<!--enum:doctrine-ids-->`MEMORY-ARCH` → `scripts/check_memory_architecture.sh`;
  `KNOWLEDGE-MAP` → `knowledge-map/scripts/check_knowledge_map.sh`;
  `TASK-TREE-OWNERSHIP` → `scripts/check_task_tree_ownership.sh`;
  `NO-BOOT-VOLUME-REFS` → `scripts/check_no_boot_volume_refs.sh`;
  `EVIDENCE-CITATIONS` → `scripts/check_evidence_citations.sh`;
  `ENUMERATION-PARITY` → `scripts/check_enumeration_parity.sh`;
  `README-GROWTH` → `scripts/check_readme_growth.sh`;
  `TABLE-RENDER-FIDELITY` → `scripts/check_markdown_tables.sh`;
  `BOOK-LINK-TARGETS` → `scripts/check_book_link_targets.sh`;
  `BOOK-CITATIONS` → `scripts/check_book_citations.py`;
  `ARCHIVE-RETRIEVAL` → `scripts/verify_changes_archive.sh`;
  `LIVE-DOC-CONTAINMENT` → `scripts/check_live_doc_containment.py` — **the first non-shell
  check**, which is why the driver now *executes* a registered check rather than running it
  under `bash`, with a shebang meta-check beside the existing `-x` one. Since
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.60`, its leg `D` runs the six
  `scripts/live_doc_inventory.py` declaration modes
  its own class-subtraction table routes to and adopts each exit code, which is what turned
  four routed doctrine bullets from unenforced into gated;
  `WORKFLOW-PARSE` → `scripts/check_workflow_parse.sh`;
  `PASS-ORDER-CLAIMS` → `scripts/check_pass_order_claims.sh`, which shells out to
  `scripts/pass_order_census.py --check` and is the first check whose subject is a claim
  in prose — registrable because it is a JOIN against the pass order `src/gen/mod.rs`
  executes rather than a predicate over prose;
  `TREE-FORMATTED` → `scripts/check_tree_formatted.sh`, scope-aware on the ownership
  check's own `code_re` and the only registered check that shells to a **toolchain** —
  the pin is read out of `ci.yml` through `scripts/workflow_env.sh`, so E3 and E4 cannot
  fork, and a pure-docs commit is exempt and needs no `rustup`<!--/enum:doctrine-ids-->). The driver
  collects all results, meta-checks each registered check exists+executable,
  and exits nonzero on any breach. `.githooks/pre-commit` (E3) and
  `.github/workflows/ci.yml` (E4) both run it; the two code-scoped checks are
  scope-aware (non-code commits exempt). The standard + live registry is
  `DOCTRINE_ENFORCEMENT.md`, whose §10 rows have linked out to one record per
  doctrine under `docs/doctrines/` since
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.65` (grouped in
  `live_doc_inventory.COLLECTIONS`, held against the table by `ENUMERATION-PARITY`
  pair 12 while pair 1 goes on holding the same table against the driver); ANVIL's own diagnostic toolbox + the
  acceptance-checklist is `TOOLBOX.md`, whose catalogue rows have linked out to
  one record per instrument under `docs/toolbox/` since
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b` (the collection is grouped in
  `live_doc_inventory.COLLECTIONS` and held at exact parity with the front door's
  rows by `ENUMERATION-PARITY` pair 11). This list is kept in parity with the
  driver by `ENUMERATION-PARITY` itself (`SHADOW-ENUMERATION-SWEEP.7`); it had
  gone two doctrines stale before that check existed, which is why it no longer
  carries a hand-written count. Since `LIVE-DOC-REGISTRY-SHADOWS.3` the check
  reads only the text inside this site's `<!--enum:doctrine-ids-->` fence rather
  than grepping the whole file, and a **missing fence is a hard failure**:
  decision `0037` measured the whole-file predicate **vacuous at 3 of its 10
  sites** — both `book/src/api-tools.md` and `book/src/agent-mcp.md` still passed
  with the downstream allow-list *deleted*, because `verilator` and `yosys` are
  ordinary words in a chapter about running them. The general rule is that such a
  check is strong in inverse proportion to how ordinary its ids are in the
  document checked, so it is weakest exactly where the enumeration matters most;
  this site survived only because doctrine ids are coined tokens.
- Generator-output smoke: focused current default `tool_matrix`
  (`cargo run --bin tool_matrix -- --out
  anvil-signoff-surface-nflop-r1 --fail-on-coverage-gap
  --yosys-mode without-abc`) is 17/17 clean in Verilator and 17/17
  clean in Yosys, `coverage_gaps = []`, with
  `saw_multi_clock_design`, `saw_cdc_2_flop_synchronizer`, and
  `saw_cdc_nflop_synchronizer` all true. Historical larger banks remain
  useful evidence for the pre-`SIGNOFF-SURFACE-EXPANSION.1` surface,
  including `anvil-tool-matrix-phase1-real-r21` (1005/0 in
  Verilator and both repo-owned Yosys modes), Phase 2 share r1, Phase 3
  structured r4, and Phase 4 hierarchy r87.
- `src/gen/cone.rs` now owns an always-on generator-side comparison
  proof in addition to the factorization ladder. The proof combines a
  conservative unsigned-bounds engine with an exact finite-set engine
  for comparison operands up to 8 bits wide, and it is used in every
  comparison-emission path (recursive, interleaved, and
  constant-comparand helpers). The exact-proof helpers now also
  short-circuit on absorbing / saturating exact prefixes and duplicate
  XOR parity, so small-width exact results are not lost just because an
  irrelevant tail depends on a wider cone. That exact finite-set engine
  is now explicitly budgeted, memoizes both exact and unknown results,
  and is further capped to small-support cones (current cap: 3
  canonical leaf endpoints), so the proof remains useful on narrow
  cones without turning into a runtime trap on correlation-heavy shared
  cartesian searches. The cheap exact/bounds layer also now carries the
  reflexive arithmetic identity `x - x = 0`, because that fact must
  stay available even when the heavier finite-set prover declines a
  cone. The cheap layer also follows exact `CaseMux` and `CasezMux`
  selector arms, and falls back to conservative arm unions when the
  selector is not exact, so procedural case shapes feed the same
  warning-clean shift bounds as ternary muxes. This is an enforced
  output-cleanliness invariant, not a user
  knob.
