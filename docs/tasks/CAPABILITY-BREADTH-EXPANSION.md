# CAPABILITY-BREADTH-EXPANSION: more SV-2017/2023 up-opts + Mealy FSM outputs

## Metadata

- Tree ID: `CAPABILITY-BREADTH-EXPANSION`
- Status: `active`
- Roadmap lane: `Capability / breadth — high value-per-effort RTL surface additions (north star)`
- Created: `2026-06-17`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Add the highest "user-visible value per effort" capability breadth, in three
strands (a **third** was added `2026-08-01` at `.3`, decision
[`0044`](../decisions/0044-capability-breadth-unique-priority-case-qualifiers.md);
strands 1 and 2 below are unchanged):

1. **More SV-2017/2023 up-opts** — today only the IEEE 1800-2023 `union soft`
   overlay ships (`SV-VERSION-TARGETING` / decision `0010`). Add more
   version-distinctive, default-off, **proven** up-opts continuing that pattern:
   `enum` / `typedef`, packed multidimensional arrays, and other 2017/2023
   constructs — each gated on `sv_version`, down-gating below its standard, and
   proven downstream-clean in the matching tool mode.
2. **Mealy FSM outputs** — the Phase-6 FSM motif emits **Moore** outputs only;
   add **Mealy** outputs (outputs that also depend on the current input), as a
   default-off extension of the existing `Fsm` block + emitter.
3. **Synthesizable breadth constructs** (added `2026-08-01`, decision `0044`) —
   2012-legal synthesizable constructs the emitter does not produce at all. This
   is a **different question** from strand 1, not a replacement for it: strand 1
   asks *which post-2012 construct is distinctive*, strand 3 asks *which
   2012-legal construct is missing*. First pick: the `unique` / `priority`
   **case qualifiers** on `CaseMux` / `CasezMux`.

Each new construct is API-selectable (its knob/`sv_version` gate steerable via
the MCP/config API) and introspectable (its emission counted/queryable).

## Non-Goals

- No non-synthesizable constructs; every up-opt stays inside the synthesizable
  subset and is proven accepted in the matching tool standard mode (the
  `union soft` precedent — Verilator-matching-mode acceptance; Yosys/Icarus a
  recorded no-op where they don't support the syntax).
- No retirement of the Moore FSM path; Mealy is additive (its own knob).
- Default DUT output stays byte-identical (every addition is default-off /
  down-gated).

## Acceptance Criteria

- At least one new SV up-opt **and** the Mealy FSM output extension land, each
  default-off, each proven downstream-clean (matching-mode acceptance; LRM-cited
  legality grounded against the local SV LRM cache, `reference_sv_lrm_local_cache`).
- **API-completeness gate (decision `0017`):** each new construct's knob /
  `sv_version` gate is settable via the MCP/config API, and its emission is
  queryable via `--introspect` (a metric, like `num_emitted_*`, schema-bumped per
  the additive-MINOR policy). The CLI is a shim over the same surface.
- Rules-first / valid-by-construction; a repo-owned `tool_matrix` gate per
  construct (the `--sv-version-gate` / motif-gate precedent); `tests/snapshots.rs`
  untouched by default; no retirement.
- Documented in `book/src/knobs.md` + the relevant book chapter
  (`sequential.md` for Mealy, `knobs.md`/`structured-emission.md` for up-opts) +
  USER_GUIDE + README; committed through `COMMIT.md`.

## Task Tree

- ID: `CAPABILITY-BREADTH-EXPANSION`
  Status: `active`
  Goal: `Three breadth strands — more SV-2017/2023 up-opts (continuing the union soft / SV-VERSION-TARGETING pattern), Mealy FSM outputs (extending the Phase-6 Moore-only Fsm), and 2012-legal synthesizable breadth constructs the emitter does not produce at all (added 2026-08-01, decision 0044) — each default-off, proven, API-selectable + introspectable.`
  Children: `CAPABILITY-BREADTH-EXPANSION.1`, `CAPABILITY-BREADTH-EXPANSION.2`, `CAPABILITY-BREADTH-EXPANSION.3`, `CAPABILITY-BREADTH-EXPANSION.4` (itself `.4a` design-detail + `.4b` impl), `CAPABILITY-BREADTH-EXPANSION.6`, `CAPABILITY-BREADTH-EXPANSION.12`, `CAPABILITY-BREADTH-EXPANSION.13`, `CAPABILITY-BREADTH-EXPANSION.14`

- ID: `CAPABILITY-BREADTH-EXPANSION.1`
  Status: `superseded`
  Goal: `SV up-opt breadth — design/decision leaf (ADR, no code): pick the NEXT version-distinctive up-opt after union soft (candidates: enum/typedef, packed multidimensional arrays, other 2017/2023 constructs), grounded in a fresh empirical probe (Verilator matching --language mode + Yosys both modes + Icarus + iverilog sim-equiv where applicable) and the local SV LRM cache for legality; pin its own default-off knob + sv_version gate + down-gate fallback + the num_emitted_* metric + the --sv-version-gate (or dedicated) coverage fact + the MCP selectability/queryability (decision 0017). Reuses src/ir/soft_union.rs + the SvVersion::permits gate as the template. Record as the next decision record + pre-split impl.`
  Acceptance: `A decision record + a tree entry pinning the chosen up-opt, the probe evidence, the knob/gate/metric, and the MCP surface; docs-only; INDEX + this tree + docs/TASK_TREE.md updated.`
  Verification: `pending [SUPERSEDED 2026-11-06 by CAPABILITY-BREADTH-EXPANSION.6d, ADDITIVELY (0056). Its premise, the next version-distinctive up-opt, does not hold: every probed construct is in the 1800-2017 LRM, and Verilator's verdict never changes across 1800-2012, 2017 and 2023. Its candidates are ruled: enum and packed multi-dim arrays are accepted under data types, at .7g.]` — **deferred-not-retired**, twice on measurement: the `.2a` probe (`2026-06-22`) and the pre-`.1` probe (`2026-08-01`) both found the version-distinctive seam close to exhausted after `union soft`. `.3` (decision `0044`) opened the *synthesizable-breadth* question as a THIRD strand rather than rewriting this leaf's goal, so the question this leaf asks — *which post-2012 construct is both synthesizable and distinctive?* — is still asked, and is still the only place in the repo that asks it.
  Commit: `pending`

- ID: `CAPABILITY-BREADTH-EXPANSION.2`
  Status: `done` (container — `.2a` design + `.2b` impl both done; the Mealy strand is complete)
  Goal: `Mealy FSM outputs — design/decision leaf (ADR, no code): ground the Mealy extension in the real Phase-6 Fsm block + emitter (src/ir Fsm + Node::FsmOut + the encoding-derived emitter; Moore-only today), pin the Mealy output model (an output that also depends on the current input, default-off behind its own knob, valid-by-construction + synthesizable), the num_emitted_* metric + a tool_matrix coverage fact, and the MCP selectability/queryability (decision 0017). Record as the next decision record + pre-split impl.`
  Children: `CAPABILITY-BREADTH-EXPANSION.2a`, `CAPABILITY-BREADTH-EXPANSION.2b`

- ID: `CAPABILITY-BREADTH-EXPANSION.2a`
  Status: `done`
  Goal: `Mealy FSM output design ADR — pin the model (a default-off combinational output decode over (state_q, sel): a per-(state, sel_value) table mirroring transitions; FsmOut stays opaque, only its decode reads the input-dependent sel cone), the fsm_mealy_prob knob, the num_mealy_fsm_modules metric + schema 1.13, the saw_mealy_fsm_design tool_matrix gate, and the MCP selectability/queryability (decision 0017), grounded in a fresh all-tool empirical probe + the SV LRM.`
  Acceptance: `A decision record + a tree entry pinning the Mealy output model, the knob, the metric/gate, and the MCP surface; docs-only; INDEX + this tree + docs/TASK_TREE.md updated.`
  Verification: `done — decision 0024 written (KM answers: front-matter); empirical probe banked in the ADR (verilator -Wall 1800-2012/2017/2023 + yosys both modes + iverilog -g2012 all ACCEPT warning-clean on the (state_q, sel) Mealy decode; enum/typedef + packed multidim arrays probed NOT version-distinctive, substantiating advancing .2 ahead of .1); INDEX + this tree + docs/TASK_TREE.md updated.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.2a`

- ID: `CAPABILITY-BREADTH-EXPANSION.2b`
  Status: `done` (container — `.2b.1` mechanism + `.2b.2` metric/gate + `.2b.3` docs all done)
  Goal: `Mealy FSM output impl — default-off / DUT byte-identical, snapshots untouched.`
  Children: `CAPABILITY-BREADTH-EXPANSION.2b.1`, `CAPABILITY-BREADTH-EXPANSION.2b.2`, `CAPABILITY-BREADTH-EXPANSION.2b.3`

- ID: `CAPABILITY-BREADTH-EXPANSION.2b.1`
  Status: `done`
  Goal: `Mealy core mechanism — Fsm.mealy_outputs: Option<Vec<Vec<u128>>> 2-D table (None=Moore, byte-identical default); fsm_mealy_prob knob (config + --fsm-mealy-prob CLI + dump-config + config_category "fsm"); the per-(state, sel_value) table built + rolled inside build_fsm_block; the emitter nested case(state_q)→case(sel) Mealy output decode (Moore else-branch kept byte-identical); validate.rs Mealy-table shape/mask check; Mealy FSMs conservatively excluded from merge_equivalent_fsms (sound, nothing retired). FsmOut stays opaque (no DepSet change — sel kept reachable via fsm.sel; non-triviality/validation already satisfied; the analyze sel-fold is a deferred fidelity refinement). Lib unit tests.`
  Acceptance: `cargo check/test/clippy/fmt green; snapshots 6/6 (Moore byte-identical); fsm_mealy_prob=1.0 emits the nested case(sel) Mealy decode, all-tool-clean (Verilator -Wall 2012/2017/2023 + both Yosys + Icarus); fsm_mealy_prob=0.0 builds Moore (None).`
  Verification: `done — cargo test green (full suite); snapshots 6/6; clippy -D warnings + fmt --check clean; downstream probe (seed 7, --fsm-prob 1.0 --fsm-mealy-prob 1.0) emits 6 nested case(sel) decodes, ACCEPT warning-clean across Verilator -Wall 1800-2012/2017/2023 + Yosys both modes + Icarus -g2012; 2 new lib tests (build_fsm_block_is_moore_by_default / _is_mealy_when_knob_on).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.2b.1`

- ID: `CAPABILITY-BREADTH-EXPANSION.2b.2`
  Status: `done` (container — `.2b.2a` metric/schema + `.2b.2b` gate both done)
  Goal: `Mealy introspection + gate. Default-off / DUT byte-identical.`
  Children: `CAPABILITY-BREADTH-EXPANSION.2b.2a`, `CAPABILITY-BREADTH-EXPANSION.2b.2b`

- ID: `CAPABILITY-BREADTH-EXPANSION.2b.2a`
  Status: `done`
  Goal: `Mealy metric + introspection schema bump — the num_mealy_fsm_modules DesignMetrics field (mirroring num_fsm_modules; a filter over Module::fsms for is_mealy()) surfaced in --introspect via the exact serde projection; the additive introspection schema MINOR bump 1.12 → 1.13 (const + doc comment + all schema_version test assertions in introspect/mod.rs + mcp/mod.rs + the docs/AGENT_INTROSPECTION_SCHEMA.md §6.3/§7 contract). Queryable per decision 0017. Default-off ⇒ 0 / DUT byte-identical.`
  Acceptance: `--introspect (design) shows num_mealy_fsm_modules at schema 1.13; full cargo test green; snapshots 6/6 (byte-identical); the metric is SCHEMA-DERIVED (zero new computed truth).`
  Verification: `done — cargo test green (full); snapshots 6/6; clippy -D warnings + fmt clean; live --introspect on a hierarchy with fsm_mealy_prob=1.0 reports num_mealy_fsm_modules: 2 (= num_fsm_modules) at schema_version 1.13; single-module run omits design_metrics (mirrors num_fsm_modules exactly).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.2b.2a`

- ID: `CAPABILITY-BREADTH-EXPANSION.2b.2b`
  Status: `done`
  Goal: `Mealy tool_matrix gate — a repo-owned saw_mealy_fsm_design coverage fact + a focused fsm_mealy_prob=1.0 scenario (full multi-tool plan: Verilator + both Yosys + Icarus; Mealy is universally synthesizable) + ModuleReport/DesignReport detection + gap enforcement, mirroring the FSM/memory motif gates. Banked downstream-clean.`
  Acceptance: `a tool_matrix gate lights saw_mealy_fsm_design downstream-clean (Verilator + both Yosys + Icarus); default-off byte-identical.`
  Verification: `done — src/bin/tool_matrix.rs gains CoverageSummary::saw_mealy_fsm_design + phase6_mealy_fsm_focus_config (= phase6_fsm_focus_config + fsm_mealy_prob=1.0) registered as phase6_mealy_fsm in the Phase4Hierarchy set + coverage detection/merge/gap (all beside saw_fsm_design) + a phase6_mealy_fsm_scenario_is_non_vacuous test; scenario count 222→225 (one tuple ×3 strategies), gate design total 888→900. cargo test green (tool_matrix bin 79/0 incl. the new non-vacuous test, lib 589/0, snapshots 6/6 byte-identical); clippy --all-targets -D warnings + fmt --check clean. PRIMARY downstream proof — focused harness-faithful run (seed 7, the exact phase6_mealy_fsm shape) → 5 modules (1 wrapper + 4 Mealy FSM leaves with case(sel) decode) ACCEPT warning-clean across verilator --lint-only --top-module + Yosys BOTH modes (synth -noabc / abc -fast; opt -fast; check) + iverilog -g2012 -s top. The --phase4-hierarchy-gate run enforces coverage_gaps=[] incl. saw_mealy_fsm_design (gap-enforcement + non-vacuity unit-proven); the 224 non-Mealy scenarios are unchanged from the r87 / phase6-fsm-p1 banks (the focused Mealy scenario is the only new design surface), and the full 225-scenario/900-design bank is a long-running regression run separately like the prior phase banks.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.2b.2b`

- ID: `CAPABILITY-BREADTH-EXPANSION.2b.3`
  Status: `done`
  Goal: `Mealy user-facing docs — book/src/sequential.md (Moore vs Mealy, a byte-verified example), book/src/knobs.md (fsm_mealy_prob), USER_GUIDE.md (the --fsm-mealy-prob row), README "Current CLI truth", and a KM how-to card. mdbook build clean; book back in sync with the codebase.`
  Acceptance: `mdbook build clean; the Mealy knob + behavior documented with an example; KM regenerated.`
  Verification: `done — book/src/sequential.md gains a "FSM outputs: Moore vs Mealy" section with a byte-verified runnable example (cargo run --release -- --seed 3 --fsm-prob 1.0 --fsm-mealy-prob 1.0 …; exercised + passing in tests/book_examples every_runnable_book_bash_block_succeeds; the emitted module is Verilator -Wall 1800-2012/2017/2023 + Yosys both modes + Icarus clean); book/src/knobs.md documents fsm_mealy_prob (knob entry + the knob→metric table row, and corrects the stale "Mealy not emitted today" line); USER_GUIDE.md adds the --fsm-mealy-prob row; README adds the --fsm-mealy-prob "Current CLI truth" bullet; a new KM how-to card docs/knowledge/fsm-mealy-outputs.md (cross-linked to decision 0024) with a working reverify; the deferred introspection schema 1.12→1.13 book-example refresh applied across api-tools.md / agent-mcp.md / api-introspection.md / api-reference.md (current-version statements + JSON examples bumped to 1.13; coverage_readout provenance left at 1.12). mdbook build clean; KM regenerated + check green (60 facts).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.2b.3`

- ID: `CAPABILITY-BREADTH-EXPANSION.3`
  Status: `done`
  Goal: `Synthesizable-breadth strand — design/decision leaf (ADR, no code): open a THIRD strand for 2012-legal synthesizable constructs the emitter does not produce, and pick the first one. Ground it in a fresh empirical probe (Verilator matching --language modes + Yosys both modes + Icarus + the --assert runtime violation checker) and in the local SV LRM cache for legality; pin the construct, the candidate set, the default-off knobs, the metrics, the coverage facts, the per-qualifier downstream tool plans, and the MCP selectability/queryability (decision 0017). Record the scope call — a new strand rather than a rewrite of .1 — explicitly, since it is the one judgement that could have gone wrong silently.`
  Acceptance: `A decision record + a tree entry pinning the chosen construct, the probe evidence, the knobs/gate/metrics, and the MCP surface; docs-only; INDEX + this tree + docs/TASK_TREE.md + ROADMAP updated.`
  Verification: `done — decision 0044 written (KM answers: front-matter). Empirical probe banked in the ADR, Verilator 5.046 / Yosys 0.64 / Icarus 13.0: (a) by-construction argument read off src/emit/sv.rs:800-806 (default: always emitted ⇒ FULL), src/emit/sv.rs:712-721 (CaseMux labels SW'd{i} ⇒ PARALLEL) and src/gen/cone/motifs.rs:832-841 (build_casez_patterns is the SOLE casez pattern source; arm i carries care-value i with one don't-care LSB ⇒ PARALLEL); (b) corpus measurement — 50,761 case/casez blocks over 120 modules × 3 construction strategies, 100 % FULL + PARALLEL, 0 nested, 0 unparsed, 0 violations; plus 130 FSM blocks (106 nested, symbolic localparam labels) 100 % FULL + PARALLEL; (c) the checker proven non-vacuous on a hand-written overlapping casez + default-less case (exits 1); (d) downstream ON-vs-OFF over 24 gate-shaped modules / 169 qualified blocks — verilator --lint-only (repo-owned argv) 0/0, verilator -Wall × 1800-2012/2017/2023 68 vs 68 (Δ=0), Yosys both modes 0 fail / 0 msg, synthesized cell counts identical 24/24, iverilog -g2012 exit 0; (e) runtime — verilator --binary --assert reports ZERO unique/priority violations on a real CaseMux module (exhaustive sweep) and a real CasezMux module with unique casez on all 5 blocks (20,000 vectors), output-identical, while the negative control DOES report "unique case, but multiple matches found". CORRECTION LANDED: the pre-.1 CasezMux-can-overlap claim is withdrawn on (a)+(b). Icarus emits "vvp.tgt sorry: Case unique/unique0 qualities are ignored." for unique/unique0 (exit 0; priority silent) ⇒ the ADR pins per-qualifier tool plans rather than letting the gate pass on first_tool_warning's `warning:` lexical accident. INDEX + this tree + docs/TASK_TREE.md + ROADMAP.md updated.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.3`

- ID: `CAPABILITY-BREADTH-EXPANSION.4`
  Status: `done` (container — `.4a` design-detail + the whole `.4b` impl chain landed `2026-08-01`)
  Goal: `Case-qualifier impl — the default-off unique_case_prob / priority_case_prob knobs (config + CLI + dump-config + KnobId rows in their OWN `qualifiers` steering category, not `emission` — corrected at .4b.1) + a src/ir/case_qualifier.rs gen-time annotation pass writing Module.case_qualifiers: BTreeMap<NodeId, CaseQualifier>, excluding gates already claimed by case_mux_if_gates / casez_mux_if_gates and constant-selector gates + the emitter keyword prefix on the case/casez line + num_emitted_unique_cases / num_emitted_priority_cases at introspection schema 1.27 → 1.28 + the repo-owned tool_matrix --case-qualifier-gate (unique: Verilator + both Yosys, Icarus a recorded accepting no-op; priority: the full three-tool plan) + book/USER_GUIDE/KM. Default-off / DUT byte-identical, snapshots untouched.`
  Acceptance: `cargo check/test/clippy/fmt green; snapshots 6/6 byte-identical with both knobs at 0.0; each knob at 1.0 emits the qualifier on every eligible gate and is downstream-clean on its pinned tool plan; the gate lights saw_unique_case_qualifier / saw_priority_case_qualifier with coverage_gaps = []. PLUS an in-crate #[test] asserting the FULL + PARALLEL property over emitted CaseMux/CasezMux blocks — this is the DURABLE home for the .3 corpus measurement, which was taken with a scratch checker under .cache/ (untracked by design). Rust-side invariants belong in a #[test] already gated by cargo test + CI, not in a tracked shell script (the decision-0033 reasoning ENUMERATION-PARITY applies to its own Rust-side pairs). The test must fail on a hand-built overlapping-arm or default-less fixture, per DOCTRINE_ENFORCEMENT.md section 9.`
  Children: `CAPABILITY-BREADTH-EXPANSION.4a`, `CAPABILITY-BREADTH-EXPANSION.4b`

- ID: `CAPABILITY-BREADTH-EXPANSION.4a`
  Status: `done`
  Goal: `Case-qualifier impl design-detail (docs-only, no code): ground decision 0044 in a fresh read of the real code and resolve its five Open Questions — the Module carrier + enum and where the enum lives, the two knobs' KnobId category, the metric names + schema bump, the per-gate roll precedence, and whether decision 0032's emit-surface interaction gate gains the two knobs as a tenth/eleventh axis. Pin every .4b impl point (predicate, carrier, emitter integration, pass ordering, knobs, metrics, gate scenarios + per-qualifier tool plans, byte-identical argument) and the shape of the FULL + PARALLEL property test that is .4's acceptance requirement.`
  Acceptance: `A DEVELOPMENT_NOTES.md design-detail entry resolving all five Open Questions with grounding line references to current HEAD; the tree + docs/TASK_TREE.md updated; docs-only ⇒ DUT byte-identical.`
  Verification: `done — DEVELOPMENT_NOTES.md "2026-08-01 — unique / priority case qualifiers — impl design-detail — CAPABILITY-BREADTH-EXPANSION.4a". All five Open Questions resolved: (1) carrier = Module.case_qualifiers: BTreeMap<NodeId, CaseQualifier> (a MAP, so "at most one qualifier per gate" is unrepresentable-otherwise rather than asserted), enum in the new src/ir/case_qualifier.rs beside its pass (the direction IR-TYPES-DECOMPOSITION is moving types.rs, and Module derives only Debug/Clone/Default so no serde attribute is needed); (2) KnobId category = emission, on both of decision 0035's axes (post-construction pipeline position + per-candidate-gate resolution); (3) metrics num_emitted_unique_cases / num_emitted_priority_cases at schema 1.27 → 1.28; (4) precedence = roll unique first and SKIP the priority roll on a hit — the skip is load-bearing, because rolling both and letting unique win would record a priority fire that emits nothing, the exact telemetry-vs-reality divergence decision 0034 removed; with it, fires(knob) == the knob's metric exactly and the two metrics sum to case_qualifiers.len(); (5) decision 0032's interaction gate does NOT gain the knobs — a qualifier replaces no rendering, so it is not a distinct_emit_surfaces member and applies no exclusion pressure, and folding unique in would cost the universal scenarios their Icarus column (the trade 0032 §(c) already rejected for soft_union) — the co-occurrence instead lands INSIDE --case-qualifier-gate as a dedicated scenario, so the pass's one non-vacuous exclusion is not left unexercised end-to-end. TWO non-obvious findings recorded: (a) unique_case_prob / priority_case_prob do not end in _emit_prob, so config.rs knob_group falls through to "other" which knob_catalog_classifies_every_field forbids ⇒ .4b.1 adds an explicit "case_qualifier" arm — and the alternative (naming them *_emit_prob to ride the existing arm) would have CONSCRIPTED them into --profile structured-emission-max via the decision-0032 preset drift test, which derives its expected set from that catalog group, silently costing the preset its Icarus column; (b) the unique tool plan needs a SECOND pure-function-of-config predicate beside scenario_emits_soft_union_overlay, not a widening of verilator_only — that flag drops Yosys AND Icarus, this reduction drops Icarus only. FULL + PARALLEL test shape pinned as two separate #[cfg(test)] predicates (PARALLEL from the IR by pairwise ((p_i^p_j) & c_i & c_j) == 0; FULL from the emitted text by a nesting-aware default:-per-block scan) each with its own firing negative control, per DOCTRINE_ENFORCEMENT.md §9. Docs-only; no src/ change.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.4a`

- ID: `CAPABILITY-BREADTH-EXPANSION.4b`
  Status: `done` (container — `.4b.1` live surface, `.4b.2a` metric+schema, `.4b.2b` gate, `.4b.3` docs all landed)
  Goal: `Case-qualifier impl — default-off / DUT byte-identical, snapshots untouched. Pre-split into .4b.1 (live: the pass + carrier + enum + two knobs + knob_group arm + two gen/mod.rs rolls + the emitter prefix on the two unprojected branches + the lib proofs incl. the FULL/PARALLEL property tests and their negative controls), .4b.2 (metrics num_emitted_unique_cases / num_emitted_priority_cases @ introspection schema 1.27 → 1.28 + the repo-owned tool_matrix --case-qualifier-gate: 13 scenarios, metric-keyed detection, three coverage facts, per-qualifier tool plans), and .4b.3 (book/src/structured-emission.md + knobs.md + USER_GUIDE + a KM card).`
  Acceptance: `As .4's acceptance, per leaf.`
  Children: `CAPABILITY-BREADTH-EXPANSION.4b.1`, `CAPABILITY-BREADTH-EXPANSION.4b.2`, `CAPABILITY-BREADTH-EXPANSION.4b.3`
  Notes: `Every impl point is pinned in the .4a DEVELOPMENT_NOTES entry; .4b implements it rather than re-deriving it.`

- ID: `CAPABILITY-BREADTH-EXPANSION.4b.1`
  Status: `done`
  Goal: `Case-qualifier LIVE SOURCE — the new src/ir/case_qualifier.rs (CaseQualifier enum + gate_qualifies + annotate_case_qualifiers) + Module.case_qualifiers: BTreeMap<NodeId, CaseQualifier> + ir/mod.rs registration + the two default-off unique_case_prob / priority_case_prob knobs (config field + default fn + Default + validate-probs list + apply + Overrides + the explicit knob_group "case_qualifier" arm) + the --unique-case-prob / --priority-case-prob CLI flags + two KnobId rows in a NEW `qualifiers` steering category (NOT `emission` — corrected mid-leaf, see Verification) + the tenth guarded roll in BOTH gen/mod.rs paths (after casez_mux_if, so the non-vacuous exclusion sees both chain sets) + the emitter keyword prefix on the two UNPROJECTED case/casez branches. Plus the lib proofs, including the FULL + PARALLEL property test over real generated output with its negative controls. No metric/schema bump (that is .4b.2).`
  Acceptance: `cargo check/test/clippy/fmt green; snapshots 6/6 byte-identical with both knobs at 0.0; each knob at 1.0 qualifies every eligible gate; downstream-clean on the pinned per-qualifier tool plans; the FULL/PARALLEL property test must FAIL when its subject is deleted from the real source (DOCTRINE_ENFORCEMENT.md §9).`
  Verification: `done — ONE CORRECTION TO .4a LANDED MID-LEAF: the KnobId category is `qualifiers`, NOT `emission`. The first full-suite run failed every_emission_surface_is_individually_measurable_and_steerable (tests/pipeline.rs), which pins emission.len() == 9 — "the 9 emit-projection surfaces decision 0035 names". The guard is right: a qualifier is not a projection (.4a's own load-bearing argument), and it claims only the gates the projections DECLINED, so the two are anti-correlated and one --steer emission=2.0 would average a self-cancelling mixture — the same reason 0035 split motifs off. .4a argued the category from where/how often the roll happens (mechanism); a steering category is a property of the USER'S INTENT. The guard was heeded, not edited. Own `qualifiers` category ⇒ --steer emission keeps its pre-existing meaning (0035's promise) and the qualifiers are independently steerable: measured at unique_case_prob=0.4, --steer qualifiers=2.0 moves the achieved rate 0.385 → 0.769 and 0.25 moves it to 0.154, ATTEMPTS FIXED at 26 throughout (rules-first: the prior scales the probability, it adds no rejection path); pinned by a new case_qualifiers_are_their_own_steerable_category guard. ENUMERATION-PARITY then priced the taxonomy change immediately — 7 fenced doc sites had to name `qualifiers` (book/src/{algorithm,knobs,agent-mcp,api-introspection}.md + USER_GUIDE.md + docs/AGENT_INTROSPECTION_SCHEMA.md + CODEBASE_ANALYSIS.md), and book/src/algorithm.md's ungated "eight coarse categories" count beside the fence was repaired by DELETION per decision 0033 R1. Then: cargo check --all-targets, clippy --all-targets -D warnings, fmt --all --check all clean; full cargo test green; lib 749 → 764 (+15 new proofs); tests/snapshots.rs 6/6 BYTE-IDENTICAL (both knobs default 0.0 ⇒ the generator guard skips the pass ⇒ zero draws). FIRING PROOF (seed 7, 8 comb-only case/casez-biased modules, 30 case/casez statements): knobs off ⇒ 30 bare / 0 qualified; --unique-case-prob 1.0 ⇒ 30 unique / 0 bare; --priority-case-prob 1.0 ⇒ 30 priority / 0 bare — every eligible gate, exactly. BEHAVIOUR PRESERVATION proven STRUCTURALLY, stronger than the sibling surfaces' -Wall delta-of-0: stripping the qualifier token from each ON corpus yields output BYTE-IDENTICAL to the OFF corpus, so nothing but the token moved. DOWNSTREAM (Verilator 5.046 / Yosys 0.64 / Icarus 13.0) — verilator --lint-only (the repo bar): 0 nonzero exits, 0 %Warning, 0 %Error across all three lanes; yosys BOTH repo modes (synth -noabc / +abc -fast; opt -fast; check): 0 failures, 0 warnings, all three lanes, and synthesized cell counts IDENTICAL 8/8 (off = uniq = prio = 0,222,26,44,180,26,230,123) — the synthesis-side confirmation that an assertion which holds gives the synthesizer no new freedom; iverilog -g2012: exit 0 all three lanes, priority SILENT, unique printing exactly 30 "vvp.tgt sorry: Case unique/unique0 qualities are ignored." lines and 0 lines matching "warning:" — reproducing decision 0044's measurement and confirming first_tool_warning's iverilog arm would have passed it on a lexical accident, which is why .4b.2 splits the tool plan rather than widening that shared classifier. §9 VACUITY PROBE run against the property test on the REAL SOURCE, not fixtures: suppressing the emitter's unconditional default: arm makes full_violations report every generated block (8+ on seed 1); widening build_casez_patterns' wildcard mask by one bit makes parallel_violations report real overlaps (e.g. "node 8: casez arms 0 and 1 overlap"); both files restored to a zero diff. This is the check .3's scratch checker failed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.4b.1`

- ID: `CAPABILITY-BREADTH-EXPANSION.4b.2`
  Status: `done` (container — `.4b.2a` metric+schema and `.4b.2b` gate both landed)
  Goal: `Case-qualifier metrics + gate — Metrics::num_emitted_unique_cases / num_emitted_priority_cases (a filter over Module.case_qualifiers; exact because the pass excludes statically-collapsed and chain-projected gates) surfaced in --introspect via the serde projection, at the additive introspection schema MINOR bump 1.27 → 1.28 (const + doc comment + every schema_version assertion in introspect/mod.rs + mcp/mod.rs + the docs/AGENT_INTROSPECTION_SCHEMA.md contract). Plus the repo-owned tool_matrix --case-qualifier-gate + ScenarioSet::CaseQualifierSweep: 13 scenarios = {unique, priority} x {case_mux-biased, casez_mux-biased} x 3 strategies, plus ONE co-occurrence scenario (case_mux_if_emit_prob = casez_mux_if_emit_prob = 0.25 with priority_case_prob = 1.0) so the pass's non-vacuous exclusion fires end-to-end. Metric-keyed detection (decision 0028), three coverage facts (saw_unique_case_qualifier / saw_priority_case_qualifier / saw_case_qualifier_beside_if_chain), and the per-qualifier tool plans via a NEW scenario_emits_unique_case_qualifier predicate beside scenario_emits_soft_union_overlay — a separate boolean, not a widening of verilator_only, which drops a different pair of columns.`
  Acceptance: `--introspect reports both metrics at schema 1.28; the gate lights all three coverage facts with coverage_gaps = []; unique scenarios run Verilator + both Yosys with Icarus a recorded accepting no-op; priority + co-occurrence run the full three-tool plan; default-off DUT byte-identical.`
  Children: `CAPABILITY-BREADTH-EXPANSION.4b.2a`, `CAPABILITY-BREADTH-EXPANSION.4b.2b`
  Notes: `Split for the same reason both sibling surfaces were (STRUCTURED-EMISSION-EXPANSION.17b.2a/.17b.2b, .19b.2a/.19b.2b) and this tree's own Mealy strand (.2b.2a/.2b.2b): the metric is a schema bump that touches ~40 version assertions across four crates' worth of surface and must land with nothing else moving, while the gate is a 13-scenario addition to a 14.6k-line binary with its own non-vacuity proof. One commit each keeps both reviewable and either revertible alone.`

- ID: `CAPABILITY-BREADTH-EXPANSION.4b.2a`
  Status: `done`
  Goal: `Case-qualifier METRICS + the additive schema bump. Metrics::num_emitted_unique_cases / num_emitted_priority_cases — each a filter over Module.case_qualifiers.values(), #[serde(default)] so the introspection projection stays additive — set in metrics::compute beside num_emitted_casez_mux_if_chains, with lib proofs mirroring metrics_count_emitted_casez_mux_if_chains and one proof of the .4a telemetry identity (the two metrics sum to case_qualifiers.len()). Plus introspection SCHEMA_VERSION 1.27 → 1.28 across every CURRENT-value reference: the const + its doc-comment history in introspect/mod.rs, the 3 introspect assertions, the mcp/mod.rs assertions, docs/AGENT_INTROSPECTION_SCHEMA.md (current-version statements + a 1.27 → 1.28 changelog entry + the two new metric field entries), and the TOOLBOX/USER_GUIDE/CODEBASE_ANALYSIS envelope references. Per-metric "landed at schema X" attributions are HISTORY and stay untouched.`
  Acceptance: `cargo check/test/clippy/fmt green; snapshots 6/6 byte-identical (a post-hoc Metrics field changes no RTL); no stray CURRENT-value "1.27" left in src/ or the live docs; live --introspect reports schema 1.28 with both metrics 0 by default and non-zero under --unique-case-prob / --priority-case-prob.`
  Verification: `done — cargo check --all-targets + clippy --all-targets -D warnings + fmt --all --check all clean; full cargo test green (0 failures); lib 764 → 765 (+1 proof); tests/snapshots.rs 6/6 BYTE-IDENTICAL. LIVE PROOF at schema 1.28 (seed 7, comb-only case/casez-biased): default 0 unique / 0 priority; --unique-case-prob 1.0 → 9 / 0; --priority-case-prob 1.0 → 0 / 9. EXACTNESS CROSS-CHECKED AGAINST THE EMITTED TEXT rather than asserted: grep -cE "^\s+(unique|priority) case[z]? \(" over the same corpora reports 9 and 9 — metric == emitted statements, both qualifiers. TELEMETRY IDENTITY CONFIRMED END-TO-END: fires(unique_case_prob) == 9 == num_emitted_unique_cases with attempts 9; and with BOTH knobs at 1.0 the run reports 9 unique / 0 priority and priority_case_prob records NO attempts and NO fires at all — the .4a hit-skip working on real output, so there is no phantom fire to interpret. THE BUMP WAS A CLASSIFICATION PASS, not a sed: current-value refs moved (the const + its doc-comment history, 3 introspect + 18 mcp assertions, the schema doc's three current-version statements + a new 1.27 → 1.28 changelog entry, TOOLBOX + USER_GUIDE envelopes, 19 book example-JSON strings + 3 "currently 1.27" book statements), while HISTORY did not (per-feature attributions "reach_path landed at 1.27", prior changelog entries, the CODEBASE_ANALYSIS timeline rows, and the docs/knowledge/api-reference.md anecdote whose whole point is a card that rotted to 1.11 against a live 1.27). One knowledge-card EVIDENCE POINTER was reworded rather than bumped — docs/knowledge/semantic-introspection-reach-path.md cited "src/introspect/mod.rs (SCHEMA_VERSION = 1.27)" as if the number were the fact; it now names the const, which is the lesson api-reference.md had already recorded three files away and four leaves earlier. No current-value 1.27 remains in src/ (the five survivors are all prose about 1.27-the-predecessor inside the new doc comment). Two metrics rather than one, and the reason is downstream not aesthetic: .4b.1 measured Icarus printing "sorry:" per unique block and staying silent for priority, so .4b.2b picks a per-qualifier tool plan — a combined count would force the gate to re-derive the split from the config, the exact decision-0033 shadow the metric removes.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.4b.2a`

- ID: `CAPABILITY-BREADTH-EXPANSION.4b.2b`
  Status: `done`
  Goal: `The repo-owned tool_matrix --case-qualifier-gate + ScenarioSet::CaseQualifierSweep: 13 scenarios = {unique, priority} x {case_mux-biased, casez_mux-biased} x 3 strategies, plus ONE co-occurrence scenario (Interleaved, both selector kinds live, case_mux_if_emit_prob = casez_mux_if_emit_prob = 0.25, priority_case_prob = 1.0) so the pass's non-vacuous exclusion fires end-to-end. Detection is METRIC-KEYED (decision 0028), never a text scan. Three coverage facts: saw_unique_case_qualifier / saw_priority_case_qualifier / saw_case_qualifier_beside_if_chain. Per-qualifier tool plans via a NEW scenario_emits_unique_case_qualifier predicate threaded as a SEPARATE boolean beside scenario_emits_soft_union_overlay's verilator_only — gating ONLY the Icarus column, because verilator_only drops Yosys and Icarus where this drops Icarus alone. first_tool_warning is NOT widened to catch "sorry:" (a shared classifier serving one scenario is the wrong mechanism).`
  Acceptance: `The gate lights all three coverage facts with coverage_gaps = []; a non-vacuity test pins the scenario-count and gate-design deltas; unique scenarios run Verilator + both Yosys with Icarus a recorded accepting no-op; priority + co-occurrence run the full three-tool plan; banked downstream-clean; default-off DUT byte-identical.`
  Verification: `done — cargo check --all-targets + clippy --all-targets -D warnings + fmt --all --check clean; full cargo test green; tool_matrix bin 115 → 125 proofs; snapshots 6/6 byte-identical. BANKED CLEAN: docs/evidence/anvil-case-qualifier-gate-r1.md (Verilator 5.046 / Yosys 0.64 / Icarus 13.0) — 13 scenarios / 52 modules / 359 qualified statements (173 unique, 186 priority) / coverage_gaps = [] with all three facts lit / Verilator 52/0 / Yosys 52/0 in BOTH modes / Icarus 28/0, where 28 is exactly the seven non-unique scenarios x 4, so the per-qualifier tool plan is VISIBLE IN THE BANK rather than merely asserted. The co-occurrence scenario emitted 3 chains beside 23 qualifiers. THE FINDING: the non-vacuity test first generated ONE module per scenario while the gate generates FOUR, and it FAILED on the co-occurrence scenario — the test's fault, not the config's. Measured over the real four: the 12 single-qualifier scenarios fire in 4/4 modules, the co-occurrence one in 2/4. So a one-module probe reports a false failure here — and had module 0 happened to carry both, it would have passed while hiding a real dependency, since the co-occurrence fact is PER MODULE and is satisfied by half of them, making the unit floor load-bearing for this gate rather than a generic minimum. Pinned by a new case_qualifier_gate_unit_floor_cannot_be_lowered_from_the_cli proof (derive_run_plan takes the max of the CLI value and the floor, so --modules-per-scenario 1 cannot silently drop below it). A CLAIM RETRACTED BEFORE IT SHIPPED: the detection comment first justified metric-keying by asserting unique/priority would collide with ordinary emitted vocabulary; probed and FALSE (neither word appears anywhere else in generated SV), so it was replaced with the reason that does not depend on that measurement — the metric already carries the fact exactly, so a text scan would be a second source of truth (0033) and would couple the gate to the emitter's spelling, turning it green-and-blind rather than red. TWO DELIBERATE DEFERRALS: the book is untouched because .4b.3 owns surface + knobs + gate together and a gate-only section would be immediately restructured; and the digest's commit field records c1cc6a1 (the commit the run executed AGAINST) — evidence_digest.sh warns that a gate banked by its own introducing commit needs it backfilled, which .4b.3 will do.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.4b.2b`

- ID: `CAPABILITY-BREADTH-EXPANSION.4b.3`
  Status: `done`
  Goal: `Case-qualifier user-facing docs — a book/src/structured-emission.md section that is deliberately NOT titled "the tenth surface" (a qualifier decorates a rendering rather than replacing one, and the chapter's mutual-exclusion section would otherwise mis-describe it), with a byte-verified runnable example; book/src/knobs.md entries + the knob->metric table rows; USER_GUIDE.md flag rows; and a KM how-to card with a working reverify. mdbook build clean.`
  Acceptance: `mdbook build + tests/book_examples clean; both knobs documented with an example; KM regenerated and in sync.`
  Verification: `done — book/src/structured-emission.md gained "A different kind of thing: case qualifiers", deliberately NOT "the tenth surface" and placed AFTER "Combining the surfaces" so the projection/decoration boundary reads in the table of contents rather than only in the prose; it covers the assertion argument (the FULL/PARALLEL table + why the default: arm is never conditional), the lane's one non-vacuous exclusion, the two knobs, and the gate + its per-qualifier tool-plan table. book/src/knobs.md gained a "Case-qualifier knobs" section (its own heading, not a tenth bullet under structured emission). USER_GUIDE.md gained the prose knob entry, TWO CLI-table rows, and the --case-qualifier-gate entry (the latter landed at .4b.2b). New KM card docs/knowledge/case-qualifiers-unique-priority.md with a WORKING reverify (measured: prints 9). EVERY CLAIM RE-MEASURED AGAINST REAL OUTPUT BEFORE SHIPPING, and one was WRONG: the draft cited .4b.1'"'"'s "8 modules / 30 qualified blocks" beside a DIFFERENT command, which actually yields 176 — a reader running the book'"'"'s own command would have seen a number the book did not predict. Corrected to 8 modules / 176 statements, and the strip-the-token diff re-run at that shape (empty diff, byte-identical). THE DIGEST COMMIT BACKFILLED: docs/evidence/anvil-case-qualifier-gate-r1.md said c1cc6a1ff1f9 (the commit the run executed AGAINST — a gate banked by its own introducing commit cannot know its hash) and now says 955e387, with a note recording why, so the re-verification instruction is followable. Checks: mdbook build clean; cargo test --test book_examples 4/4; KM regenerated 113 → 114 facts; check_doctrines.sh 9/9. Docs-only ⇒ DUT byte-identical.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.4b.3`

- ID: `CAPABILITY-BREADTH-EXPANSION.5`
  Status: `done` (container — `.5a`/`.5b`/`.5c` all done; split at `.5a` on `2026-08-14`, before any scale run: the campaign design turned out to be a reviewable unit in its own right, and calibrating it produced five findings and one BLOCKER against the campaign's own second axis. Landing that before a multi-hour sweep is what the split buys.)
  Goal: `Run anvil hunt AT SCALE and let the findings nominate the work — the empirical evidence .1 was deferred twice for want of.`
  Acceptance: `OWNER-DIRECTED 2026-08-14: the lane was picked deliberately, after a session that shipped 7 governance slices and 0 src/ changes. WHY THIS TREE AND NOT A NEW ONE, stated because the reason is a CONSTRAINT rather than a taxonomy: docs/TASK_TREE.md sits at 20,268 B against a 20,480 B inclusive ceiling -- 212 B of headroom against a ~340 B row -- so a new top-level tree cannot be registered without breaching a ceiling -2.17 forbids raising. It is also the honest home on merit: .1 is deferred-not-retired precisely because two probes found the version-distinctive seam close to exhausted WITH NO DOWN-GATING TEETH, which is a statement about MISSING EVIDENCE, and this leaf is what produces it. WHAT IT MUST NOT DO: it may not pre-commit to a construct, a knob or an RTL change. This leaf produces FINDINGS, and each finding becomes owned work in whatever tree owns its subject -- a generator defect is not automatically a breadth strand, and filing it here because the hunt ran here would be the mis-homing this acceptance exists to prevent. THE SWEEP IS THE FRESH SESSION'S TO DESIGN; only its shape is pinned. anvil hunt is the turnkey loop (decision 0018: fuzz a deterministic seed sweep -> detect -> auto-minimize -> emit a reproducer bundle; decision 0019: acceptance divergence), it already carries --seeds / --tools / --yosys-mode / --diff-sim / --divergence / --out, and TOOLBOX.md Part 1 section 4 is its catalog. DECIDE AND SAY WHY: the seed budget, the tool set, and whether the first pass hunts REJECTION, cross-simulator DISAGREEMENT (--diff-sim) or acceptance DIVERGENCE (--divergence). The three ask different questions, and .1's double deferral is evidence that plain acceptance is the one already saturated -- so starting there again would re-measure a seam twice measured. RESOURCE POLICY IS NOT OPTIONAL AT SCALE (0003): a long sweep runs under scripts/ram_guard.sh --threshold 90 --log .cache/run.log -- <cmd>, whose LAST line is the real status; a stop above 90 percent RAM is an ENVIRONMENT stop, never a product failure. Every artifact goes under .cache/scratch/ or a --out path on the repository volume, never the harness temp dir (0031). EVIDENCE DISCIPLINE, DECIDED BEFORE THE RUN RATHER THAN AFTER: a banked run that a later claim cites needs a digest under docs/evidence/, or its bare anvil-<name> token is unclassified and EVIDENCE-CITATIONS fails closed on it (0030). So say up front whether this sweep is citable evidence or a throwaway probe. AN HONEST ZERO IS A RESULT AND MUST BE RECORDED AS ONE: if a wide sweep finds nothing, that is the THIRD measurement of the same seam, and it should settle .1's disposal rather than be re-run at a larger budget until something turns up. VERIFY WITH: the HuntReport, the seed + effective knobs from manifest.json for anything cited, cargo test still green (this leaf READS generated RTL and must not change it), and every finding registered as a task-tree leaf BEFORE any src/ edit -- the 2026-05-17 doctrine, which a hunt campaign is the most likely work in this repository to walk past.`
  Children: `CAPABILITY-BREADTH-EXPANSION.5a`, `CAPABILITY-BREADTH-EXPANSION.5b`, `CAPABILITY-BREADTH-EXPANSION.5c`
  Notes: `The Acceptance above is OWNER-SET and every child inherits it unchanged. It is not restated per child; a second copy of an owner directive is the shadow 0033 classifies and 0041 §3 forbids.`

- ID: `CAPABILITY-BREADTH-EXPANSION.5a`
  Status: `done`
  Goal: `Design the campaign, build the instrument that runs it, and CALIBRATE both — so the seed budget, the tool set and the axis are DERIVED from measurement rather than picked. Produces scripts/hunt_sweep.py (the multi-profile campaign driver over anvil hunt), the measured cost/size/firing tables, the recorded design decision with its reasons, and whatever calibration itself finds. Reads generated RTL; changes no src/.`
  Acceptance: `A tracked, self-tested harness; a per-profile cost table a budget can be read off; a firing census proving each profile is non-vacuous; the axis/tools/seeds/yosys-mode/resource/evidence decisions each stated WITH THE MEASUREMENT THAT DECIDED THEM; cargo test still green; no src/ change; every finding named in .5b's goal before this leaf lands, so nothing is merely logged.`
  Verification: `done — see the Verification Log row. FIVE FINDINGS AND ONE BLOCKER, all from calibration, none from the scale run (which has not been run). THE CAMPAIGN'S SECOND AXIS IS BLOCKED: --diff-sim manufactures a false cross_sim_mismatch on any DUT that reads uninitialized state, which is every inferrable memory, so pass B cannot be run until F5 is fixed. Finding that BEFORE a multi-hour sweep is the whole return on splitting .5.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.5a`

- ID: `CAPABILITY-BREADTH-EXPANSION.5b`
  Status: `done`
  Goal: `Register each .5a finding as owned work in the tree that owns its SUBJECT, never here. The five, in the order .5a ranks them: (F5) src/diff_sim/mod.rs normalize_trace drops a 4-state simulator's x/z lines and keeps the 2-state simulator's, then compares the survivors POSITIONALLY — a manufactured cross_sim_mismatch on any DUT with uninitialized state, shared by tool_matrix --diff-sim; subject = DIFFERENTIAL-SIMULATION (done). (F2) aggregate_prob / aggregate_array_prob are inert in the DEFAULT single-module lane — 0/12 seeds emit, 0/12 even roll — while book/src/knobs.md documents them as firing on exactly that case; subject = PHASE-5B-AGGREGATES (done). (F1) anvil --config silently ignores an unknown knob key, so a typo runs the DEFAULT config and exits 0, while --steer errors by name on the sibling surface; subject = KNOB-ERGONOMICS-AND-PRESETS (active). (F4) scripts/evidence_digest.sh refuses any report with no coverage_gaps field, so a HuntReport cannot be banked while EVIDENCE-CITATIONS fails closed on an unbacked citation; subject = EVIDENCE-BANK-DURABILITY (done). (F3) the fsm/memory/aggregate motifs have module-counting metrics in DesignMetrics ONLY, so a flat run that emits one reports no metric (partly mitigated: coverage_readout does record the fire); subject = the introspection lane, SEMANTIC-INTROSPECTION-EXPANSION (active).`
  Acceptance: `Each finding owned by a NAMED leaf in a named tree, with .5a's reproducer carried across. THE HOMING DECISION IS THIS LEAF'S REAL WORK AND IT IS CONSTRAINED: three of the five subjects live in trees that are done, and docs/TASK_TREE.md sits at 20,264 B against a 20,480 B inclusive ceiling -2.17 forbids raising, so registering a new top-level tree per finding is NOT available. Decide, per finding, between reopening the owning tree and homing it in a live tree that owns the lane — and state the reason. Filing any of them here because the hunt ran here is the mis-homing .5's acceptance exists to prevent.`
  Verification: `done — FOUR findings homed as named leaves, and the fifth RECLASSIFIED rather than homed. F5 -> SIGNOFF-AUTOMATION-EXPANSION.3 (that tree's Goal names "extending the Verilator / Yosys / Icarus / --diff-sim surface" and its Non-Goals bind "counterexamples are retained with exact seed + effective knobs" -- a counterexample that is an artifact of the filter is a defect in that clause; DIFFERENTIAL-SIMULATION built the harness and closed 2026-05-24). F1 -> KNOB-ERGONOMICS-AND-PRESETS.3 (Config ingestion + the shared resolve_config are 0021's, and --steer, the sibling surface that already errors by name, is this lane's too). F3 -> SEMANTIC-INTROSPECTION-EXPANSION.16 (decision 0017's "queryable via --introspect" clause and the surface answering it). F2 -> PHASE-5B-AGGREGATES.3, REOPENING that tree done -> active. THE ROW BUDGET WAS THE BINDING CONSTRAINT AND IT WAS MEASURED, NOT ASSUMED: docs/TASK_TREE.md holds OPEN trees only, so each reopening buys a row, and the file sat at 20,248 B against a 20,480 B inclusive ceiling -2.17 forbids raising -- room for ONE minimal row. It went to F2 because F2 is the only one of the five with no live lane at all: F5/F1/F3 each found a tree whose LANE owns the subject, while F2 is a generator defect in the aggregate pass and .5's own acceptance forbids parking a generator defect in a breadth strand. After the edit docs/TASK_TREE.md is 20,417 B -- 63 B of headroom, so the next tree that opens genuinely breaches, which is -2.12's already-owned debt now acute. F4 IS NOT A DEFECT AND IS NOT HOMED: scripts/evidence_digest.sh dies with "coverage_gaps not found ... refusing to emit a digest that cannot state it", which is the tool doing exactly what it says; the gap is that the evidence layer has no digest SHAPE for a hunt bank, which is a constraint on .5c's evidence disposition and is already written into .5c's acceptance. Calling it a defect and minting a leaf would have been the mis-homing this tree's acceptance warns about, one level up. CHECKS: frontier_integrity.py 0 violations; check_doctrines.sh 11/11; no src/ change, so no cargo oracle is load-bearing for this leaf and the full suite was green at .5a two commits ago. TWO `- Last updated:` FIELDS DELIBERATELY NOT TOUCHED (SEMANTIC-INTROSPECTION-EXPANSION, SIGNOFF-AUTOMATION-EXPANSION): both carry pre-0063 accretion this slice may neither grow (part_change_gate.py gates it) nor delete (landed layer-B content; -2.3 owns that repair). KNOB-ERGONOMICS-AND-PRESETS carried a bare date and was overwritten in place, which is the contract.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.5b`

- ID: `CAPABILITY-BREADTH-EXPANSION.5c`
  Status: `done`
  Goal: `Run the campaign at the budget .5a derived and triage what it finds. Pass A (acceptance census + free divergence classification) over the 11 profiles; pass B (--diff-sim) ONLY once F5 is fixed, because until then its verdict is an artifact of the harness.`
  Acceptance: `The campaign run under scripts/ram_guard.sh --threshold 90 with every artifact on the repository volume; each finding reduced to seed + effective knobs; every finding registered as a task-tree leaf BEFORE any src/ edit. AN HONEST ZERO IS A RESULT: .5a's own 22 clean seeds over 11 profiles already say plain acceptance is quiet, so a zero here settles .1's disposal rather than nominating a larger budget. THE EVIDENCE DISPOSITION IS DECIDED IN ADVANCE AND F4 CONSTRAINS IT: a citable bank needs a digest, and the only digest generator refuses a HuntReport — so either F4 lands first or this run is declared a throwaway probe and cited by no bare anvil-<name> token.`
  Verification: `done -- PASS A RAN AND IT WAS NOT AN HONEST ZERO. Command: scripts/ram_guard.sh --threshold 90 --log .cache/scratch/hunt/passA/run.log -- python3 scripts/hunt_sweep.py --base-seed 1 --seeds 96 --tools verilator,yosys,iverilog --yosys-mode without-abc --divergence --timeout 5400 --out .cache/scratch/hunt/passA/bundles. Verilator 5.046 / Yosys 0.64 / Icarus 13.0. RESULT: 10 profiles x 96 seeds = 960 artifacts validated, 957 clean, 3 findings, 0 declined, ram_guard EXIT 0 (no RAM stop). ~4,802 s against the ~6,336 s .5a predicted at 66 s per seed-across-profiles -- UNDER budget, so that derived figure was conservative. Per profile (s): default 91, arithmetic-heavy 970, deep-hierarchy 1429, structured-emission-max 303, sv2023-upopts 85, motif-max 38, types-max 38, qualifiers-max 201, dedup-identity 1008, duplication 98, all-live 541. THE HEADLINE IS NOT A DOWNSTREAM FINDING, IT IS ANVIL: the all-live profile ABORTED at exit 101 -- a PANIC in ANVIL's own emitter, thread main panicked at src/emit/sv.rs:857 "child input is bound by validated design". It is the only profile that did not complete, and it is precisely the profile .5a built to put every default-off surface in one design at once, which no gate covers. TWO DISTINCT DEFECTS FALL OUT AND THE SECOND IS PROVEN BY AN A/B ON ONE SEED. (F6) THE GENERATOR BUILDS AN INVALID DESIGN: anvil --config all-live --seed 47 --count 1 exits 1 with `module mod_47_0003 instance u_0 is missing child input port 8` -- ANVIL failing its OWN validate_design (DesignValidateError::MissingChildInputBinding). Census over all 96 seeds: 1 of 96 (1.0 %), one distinct failure mode. NOT ROOT-CAUSED HERE, and the obvious method is a trap worth recording: a knob-off bisect SHIFTS THE SEEDED RNG STREAM, so setting a knob to 0.0 rebuilds a DIFFERENT design and "it stopped failing" proves nothing -- I ran that bisect and the result is DISCARDED rather than reported. A sound diagnosis compares FAILURE RATES over many seeds per configuration, or reads the composition step at --trace debug. (F7) THE SAME SEED CRASHES OR ERRORS DEPENDING ON THE CALLER, which is the defect proper: seed 47 through the CLI exits 1 with the named error because main.rs validates before emitting, while the SAME seed through anvil hunt exits 101 with the panic, because downstream::generate_dut_artifact (src/downstream/mod.rs:1233) emits with NO validate_design call. The emitter's expect message asserts a precondition -- "child input is bound by validated design" -- that its own caller never establishes. Validator and emitter AGREE on the port set (both call Module::emitted_input_ports_in(Some(modules))), so this is not a set disagreement; it is a missing precondition on the unvalidated path. (F8) THREE ACCEPTANCE DIVERGENCES, all yosys-without-abc warning while verilator AND iverilog accept -- deep-hierarchy seed 88, dedup-identity seed 15, duplication seed 20. Two are `result of shift operation is always constant` (a NON-TRIVIALITY signal about generated RTL, README's stated product property) and one is `candiate for shiftadd optimization` (Yosys's own typo), which is an OPTIMIZATION HINT classified as a failure by first_tool_warning matching any Yosys line starting with `Warning:`. ZERO PLAIN REJECTIONS ACROSS ALL 960 ARTIFACTS, which corroborates .1's twice-measured conclusion that bare acceptance is saturated AND shows the divergence axis is the live one -- .5a's axis choice is vindicated by the run rather than by argument. EVIDENCE DISPOSITION, honoured as decided at .5a: F4 is unrepaired, so this run is declared a THROWAWAY PROBE and is cited by NO bare anvil-<name> token anywhere; its artifacts sit under .cache/scratch/hunt/passA/ (gitignored, repository volume) and the numbers above are the durable record. NO src/ CHANGE in this leaf -- it reads generated RTL; cargo test was green at .5a.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.5c`

- ID: `CAPABILITY-BREADTH-EXPANSION.6`
  Status: `done`
  Goal: `Answer systematically whether more constructs ought to be added, and which, leaving no construct unruled.`
  Acceptance: `The owner asked for this to be elaborated in a very systematic way (2026-11-06). .1 asks to pick one next construct, and this tree already records that premise as contested and unruled: the version-distinctive space is near exhausted while the 2012-legal gap is real. So walk the whole space instead of picking from memory. Children: .6a universe, .6b measured state, .6c criteria, .6d rulings, .6e the check. .1 closes through .6d.`
  Children: `CAPABILITY-BREADTH-EXPANSION.6a`, `CAPABILITY-BREADTH-EXPANSION.6b`, `CAPABILITY-BREADTH-EXPANSION.6c`, `CAPABILITY-BREADTH-EXPANSION.6d`, `CAPABILITY-BREADTH-EXPANSION.6e`
  Verification: `The historical census, acceptance probes, documented criteria and rulings are recorded in .6a through .6d. The current emitted inventory check and historical replay complete .6e.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.6e.2 — verify emitted inventory rows`

- ID: `CAPABILITY-BREADTH-EXPANSION.6a`
  Status: `done`
  Goal: `Enumerate the synthesizable SystemVerilog universe with an asserted denominator.`
  Acceptance: `From the local LRM cache (LOCAL-REFERENCE-CACHE) and stated synthesis-subset sources, one row per construct: family, LRM clause, earliest standard, synthesizable or not and on whose say. Data types, operators, procedural statements, hierarchy, sequential forms, preprocessor, attributes, system functions. State the source and the walk, so a reader can see what is outside it. A scan of 300 artifacts on 2026-11-06 found 271 family rows: 48 emitted by default, 44 behind a knob, 9 lane only, 3 reachable in no profile, 167 not emitted, including every signed type, all system functions, all preprocessor directives and all attributes. Its script and tables are in .cache/scratch/capability-inventory (scan.py, results.json, tables/), which is scratch and not durable, so this leaf lands a tracked inventory built from them after re-checking. There is no report.md there: the harness refused that write to the subagent, and the path this field first cited was wrong.`
  Verification: `DONE 2026-11-06. scripts/construct_census.py, promoted from a subagent's scratch scan after reading its rows and runner and changing what a tracked tool needs: it regenerates its corpus, since a leftover one would report stale numbers as current, derives its configs through hunt_sweep, and writes book/src/construct-inventory.md. MEASURED AT 2139b7fb: 220 artifacts, 20 seeds of each of 11 profiles, 680 files, 125,731,286 stripped bytes, 0 failed DUT runs, plus 80 lane artifacts. 271 rows: 48 emitted by default, 44 behind a knob, 3 reachable in no profile, 9 non-DUT lanes only, 167 not emitted. 39 of 248 reserved words appear, and the list matches Annex B of the local LRM. 20 of 64 operators appear. No artifact holds a system function, directive, attribute or signed type, which is asserted against the rows. CROSS-CHECKED: the same result as the scratch run, on a regenerated corpus; a raw-text recount of four constructs; and a separate keyword scan of 327 files at TRUST-HARDENING.18. Self-test: 238 detectors fire and identifiers and comments do not. NARROWER THAN THE ACCEPTANCE: rows carry family and status, and LRM clause, earliest standard and synthesizability per row move to .6b, because those are best answered with the tool probes there. A form nobody listed has no row, so the walk is stated as hand-written. ONE DISAGREEMENT REPORTED: the emitter can write a packed-array typedef that no profile produces, already owned at TRUST-HARDENING.19. Checks: construct_census.py selftest and all; cargo test --test book_examples; scripts/book_gate.sh; check_doctrines.sh via the hook.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.6a — 167 of 271 construct rows are never emitted, and the book now says which`

- ID: `CAPABILITY-BREADTH-EXPANSION.6b`
  Status: `done`
  Goal: `Measure each row: does ANVIL emit it, and which tools accept it?`
  Acceptance: `scripts/capability_census.py: emission read from a generated corpus across every profile with comments stripped, compared against the emitter source, with any disagreement reported; the knob that gates it; and a probe per row through Verilator in its language modes, Yosys both plans and Icarus, recording versions and verdicts. Controls: a known-rejected construct must read rejected, a known-emitted one must read emitted. It must be re-runnable, since tools move, as the Icarus interface-port boundary could. [ADDED 2026-11-06 from .6a: this leaf also carries LRM clause, earliest standard and synthesizable-or-not per row, on whose say, since a probe through Yosys answers the last one. The emission half is done, in scripts/construct_census.py.]`
  Verification: `DONE 2026-11-06. scripts/construct_probes.py holds a source for each of the 179 rows the corpus lacks, with its LRM clause; 4 are waived with a stated reason. Each form goes through Verilator 5.050 in three language modes, Yosys 0.68 in both plans read from the source, and Icarus 13.0 in harness verdict rules. RESULT, 175 rows, 228 forms: 110 accepted by all three, 0 crashes or timeouts in the runner. REFUSALS BUILT IN AND USED: the run refuses a probe that does not fire its own row's detector, which caught 7 snippets, and a run whose controls fail; 4 controls pass, known-good, garbage, union soft in Yosys and an interface port in Icarus. READ BY HAND: I read every non-accept note, and it changed the result: the first pass read 96 rows clean, because Verilator exits non-zero on any warning and my snippets mixed widths, and $clog2 on a non-constant and $past with an explicit clock were my errors. Fixing those gave 110. Others may remain. VERSION: every construct's word is in the 1800-2017 LRM, and Verilator's verdict never changed across 1800-2012, 2017 and 2023, which answers .1's contested premise: this is breadth, and none of it is version-distinctive. All clauses check against the 2023 LRM. The chapter asserts all of that against the data instead of stating it. THREE TOOL BUGS, all from legal code, which this repository owes an owner: TRUST-HARDENING.24. A second gap: Icarus prints internal error and exits 0, which the harness reads as accept: TRUST-HARDENING.23. 2012 has no LRM copy here, so earliest-standard is 2017-or-before and no finer. Checks: construct_census.py selftest, probe and chapter; scripts/book_gate.sh; cargo test --test book_examples.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.6b — every missing construct probed through every tool, and three real tool bugs found`

- ID: `CAPABILITY-BREADTH-EXPANSION.6c`
  Status: `done`
  Goal: `Write the value criteria before reading the results.`
  Acceptance: `What makes a construct worth adding: does it reach tool code the current surface does not (CAPABILITY-PROPOSALS.3 can measure this); can tools plausibly disagree on it; is a valid-by-construction argument available; what is the tool acceptance story, all, or per-tool with a plan as in the union soft precedent; how does it interact with the structural rules; what does it cost. Commit the criteria and the method first, so they cannot be fitted to a favourite. HONEST LIMIT: the emission half of the inventory was read on 2026-11-06 before these criteria exist, so they cannot be blind to which constructs are missing. They can still be blind to tool probes and tool-code coverage, which have not been run, so write them before those. Published evidence on operator breadth is held at CAPABILITY-PROPOSALS.22.`
  Verification: `DONE 2026-11-06, as decision 0134, ahead of .6b on purpose: the tree listed probes first, and this leaf says criteria come before results. Four gates, any failure a decline: synthesizable, valid by construction, accepted somewhere, not a synonym. Five value questions in words rather than a score: semantics carried, tool code reached, bugs carried, room to disagree, whether an oracle ANVIL has would see it. Stated costs. Accepted rows carry the standing obligations and declined rows say what would reopen them. BLIND TO: per-construct tool probes, none of which had been run. NOT BLIND TO, and the record says so: the emission census and the survey of published work, both already read. reverify shows the order of the two commits.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.6c — the criteria for adding a construct, committed before any tool probe is read`

- ID: `CAPABILITY-BREADTH-EXPANSION.6d`
  Status: `done`
  Goal: `Rule on every row, and own every accepted construct.`
  Acceptance: `Each row ends accepted, already delivered, or declined. An accepted row gets its own leaf or tree with the standing obligations: default-off knob, sv_version gate where needed, metric, tool_matrix gate, MCP reach, book section, in the order the criteria give. A declined row states the reason and what would reopen it, as STRUCTURED-EMISSION-EXPANSION-2.2 does for interface ports. No row stays unknown. Then close .1 additively by pointing at the result. Surface the ranked result to the owner in the book or a report the owner reads.`
  Verification: `DONE 2026-11-06, against decision 0134, whose criteria predate the probes. scripts/construct_rulings.py rules all 179 rows the corpus lacks, by group, and the chapter refuses to write if a row has no ruling or a ruling has no row. The other 92 are delivered. ACCEPTED, in order, each with its own leaf below: flop forms, signed arithmetic, divide/modulo/power, memory forms, hierarchy and elaboration forms, logical and reduction operators, data types, elaboration-time system functions, preprocessor and attributes, parameter and package forms in the DUT lane, if qualifiers, spelling variety. DECLINED, each with what would reopen it: Yosys refuses, several tools refuse, a tool warns, X and Z values, adds nothing, not synthesizable, assertions, general CDC fabric, little to gain. THE RESULT I DID NOT EXPECT: the first pick is not a language feature. ANVIL has one flop template, and negedge clock, active-high reset, sync reset, no reset and enable all pass every tool. CROSS-CHECKED AGAINST THE PROBES, which caught three rulings whose reason did not fit and moved them: repeat, static task, and interface. Exceptions kept deliberately: unbased 'x and 'z fall to the X group, and `if` qualifiers take the per-tool plan `unique` has. THE OVERRIDE, STATED: the roadmap's note that enums add no distinct stress value is overridden on evidence, since probing enum showed Icarus demanding a cast where the others did not. .1 IS ANSWERED: its version-distinctive premise does not hold, as .6b measured, and its candidates are ruled here. These are my rulings against written criteria, so the owner can overturn any at a named step. Breadth competes with oracle work, which the survey favours, and the chapter says so; the order across trees is the owner's to change.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.6d — every construct ruled, and the first to add is flop forms, not a new language feature`

- ID: `CAPABILITY-BREADTH-EXPANSION.6e`
  Status: `done`
  Goal: `Keep the inventory honest as the generator grows.`
  Acceptance: `A check that the inventory emitted column agrees with a generated corpus, and that an emitted construct with no row fails, with a negative control. Correct the book non-goal that says there is no gap analysis, jointly with TRUST-HARDENING.2. Remove the misleading binary NAND/NOR entries from the historical binary XNOR row while preserving replay of its saved probe results. The legacy row is visible in scripts/construct_census.py and the matching probe never tests either as a binary operator.`
  Children: `CAPABILITY-BREADTH-EXPANSION.6e.1`, `CAPABILITY-BREADTH-EXPANSION.6e.2`
  Verification: `The historical label and coverage wording are corrected in .6e.1. The inventory scanner checks the named current artifacts and rejects missing rows in .6e.2.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.6e.2 — verify emitted inventory rows`

- ID: `CAPABILITY-BREADTH-EXPANSION.6e.1`
  Status: `done`
  Goal: `Correct the binary XNOR inventory row and the book's coverage scope.`
  Acceptance: `Separate binary XNOR from the unary NAND and NOR forms. Replay the saved result and probe records with no change to either input or the measured verdict. Link the completed construct census from the coverage non-goal.`
  Verification: `2026-12-06. The saved November census and probe records now render the binary ~^ and ^~ label. The 271 rows and five status tallies are unchanged, the XNOR row retains the three saved acceptances, and SHA-256 checks show both saved JSON inputs are byte-identical. All 238 detector controls pass. Four operand-position tests confirm that ~& and ~| classify solely as unary reductions and that ~^ and ^~ each register as binary XNOR. The coverage non-goal now links the completed authored inventory and describes its sampled scope.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.6e.1 — correct the XNOR inventory row`

- ID: `CAPABILITY-BREADTH-EXPANSION.6e.2`
  Status: `done`
  Goal: `Verify inventory rows against generated RTL and catch an unmapped detected construct.`
  Acceptance: `Reuse the existing tokenizer and row authority. Check the emitted column with a generated corpus and require a negative control for a detected construct lacking an inventory row. Keep generated outputs local and ignored.`
  Verification: `2026-12-06. inventory-files and check-inventory reuse the tokenizer and current family rows. They agree on 277 rows for six current default, structured, hierarchy and CasezMux sources and independently for 129 sources from the verified feature gates. The checker rejects an inverted ANSI port emitted flag, a removed ANSI port row on actual RTL, and an unmapped system function in a local authored fixture. Selftest retains the missing-row control and all 238 existing detector checks pass. The saved November report still renders 271 historical rows without modifying its inputs.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.6e.2 — verify emitted inventory rows`

- ID: `CAPABILITY-BREADTH-EXPANSION.7`
  Status: `active`
  Goal: `Add what .6d accepted, in its order, each with the standing obligations: default-off knob, sv_version gate where it applies, metric, tool_matrix gate, MCP reach, book section.`
  Acceptance: `Each child ends delivered with those obligations, or reruled with the reason. The order may change on the owner's word or on evidence.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a`, `CAPABILITY-BREADTH-EXPANSION.7b`, `CAPABILITY-BREADTH-EXPANSION.7c`, `CAPABILITY-BREADTH-EXPANSION.7d`, `CAPABILITY-BREADTH-EXPANSION.7e`, `CAPABILITY-BREADTH-EXPANSION.7f`, `CAPABILITY-BREADTH-EXPANSION.7g`, `CAPABILITY-BREADTH-EXPANSION.7h`, `CAPABILITY-BREADTH-EXPANSION.7i`, `CAPABILITY-BREADTH-EXPANSION.7j`, `CAPABILITY-BREADTH-EXPANSION.7k`, `CAPABILITY-BREADTH-EXPANSION.7l`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a`
  Status: `done`
  Goal: `Flop forms: negedge clock, active-high async reset, sync reset, no reset, and if (en) enable.`
  Acceptance: `ANVIL has one flop template. Ruled first in 0134's order: all three tools accept every form, each reaches inference paths the current surface does not, and the IR already has a reset kind. Check the books non-goals and structural Rule 5 as you go, since Rule 5 covers per-flop polarity. Measure what each form reaches in Yosys, such as opt_dff producing enable and sync-reset cells, so the claim is shown and not assumed.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.1`, `CAPABILITY-BREADTH-EXPANSION.7a.2`, `CAPABILITY-BREADTH-EXPANSION.7a.3`, `CAPABILITY-BREADTH-EXPANSION.7a.4`, `CAPABILITY-BREADTH-EXPANSION.7a.5`, `CAPABILITY-BREADTH-EXPANSION.7a.6`
  Verification: `2026-12-05. Delivered synchronous reset, active-high asynchronous reset, falling-edge clocks, resetless flops and explicit enables through typed IR, CLI and MCP. Each form preserves default RTL and has a retained metric and tool check. The 15-case focused matrix passes all four acceptance columns. Timing probes exercise the selected clock and reset semantics, capture and hold. Yosys infers the expected reset and enable cells. The component leaves record the scoped netlist and simulator checks.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.6.4 — count and gate flop enables`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.1`
  Status: `done`
  Goal: `Generate synchronous resets on ordinary DUT flops behind a default-off knob.`
  Acceptance: `Reuse ResetKind::Sync and the existing domain-aware emitter. Keep reset active-low and keep specialized CDC, FSM and memory state on their existing paths. Expose flop_sync_reset_prob through the same configuration, CLI and MCP surfaces as other flop probabilities. Verify older configs and byte-identical omitted and zero-probability generation, exercise an enabled design through its normal CLI, and confirm the existing per-flop provenance reports the selected kind.`
  Verification: `2026-12-05. Seed 44 with three retained flops gives identical RTL from the previous release, the updated CLI with an older config, and the explicit zero setting. An older use_async_reset=false config also remains byte-identical. Setting 1 emits only the synchronous clock event; setting 0.5 emits separate synchronous and asynchronous blocks. A value of 1.01 is rejected before stdout. Through MCP stdio, flop_reset_provenance reports three async flops at zero and three sync flops at one. Icarus compiles all three generated forms. The introspection request echoes the new default field and changes its content address while its SV digest is identical. The generator test, two override contract tests, pinned hygiene and pinned mdBook passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.1 — generate synchronous resets`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.2`
  Status: `done`
  Goal: `Measure and gate synchronous reset on the settled generated design.`
  Acceptance: `Expose a synchronous-reset flop count through the shared metric, including introspection schema and MCP. Add a tool_matrix scenario requiring the form to survive generation. Compare an enabled and a default design through the downstream tools. Identify the inferred reset cell using Yosys output and verify the reset timing in the oracle's common tool scope.`
  Verification: `2026-12-05. Schema 1.32 exposes the retained count on module and design metrics. Flat CLI queries give 0 and 3 for seed 44 at probabilities 0 and 1. The hierarchical CLI and MCP report 5 across 3 definitions, equal to the sum of the module metrics. Default base seed 0 gives 3/4/3 synchronous-reset flops in the three gate scenarios. Each is accepted warning-clean by Verilator, Yosys with and without ABC, and Icarus. The focused gate test rejects the zero-probability controls. On seed 44, Yosys 0.68+post proc/opt infers three $adff plus one $adffe in the default form and three $sdff plus one $sdffe in the synchronous form. Each splits flop_2's 28 Q bits into a 15-bit cell and a 13-bit enabled cell. Verilator 5.054 and Icarus verify four timing observations on the generated outputs, including retaining the loaded synchronous state during off-edge reset and applying reset at the following rising edge. Replacing the sync DUT with the async DUT fails that exact Icarus observation. Pinned hygiene and mdBook passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.2 — count and gate sync resets`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3`
  Status: `done`
  Goal: `Generate a declared active-high asynchronous reset form.`
  Acceptance: `Preserve library and older-config compatibility, default output and domain bindings. Keep the reset interface and event polarity consistent through the emitter, simulation setup, introspection and synthesis gate.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.3.1`, `CAPABILITY-BREADTH-EXPANSION.7a.3.2`, `CAPABILITY-BREADTH-EXPANSION.7a.3.3`, `CAPABILITY-BREADTH-EXPANSION.7a.3.4`
  Verification: `2026-12-05. Delivered per-port declarations, DUT-wide CLI and MCP configuration, reset-aware identity, simulator stimulus, netlist premises, schema 1.33 counts, and the focused gate. Default RTL bytes match. Both simulators observe active-high off-edge assertion and Yosys infers the expected polarity.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3 — scope declared reset polarity`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.1`
  Status: `done`
  Goal: `Represent and emit active-high reset on authored IR domains.`
  Acceptance: `Use optional per-reset-port polarity metadata while retaining the existing ClockDomain ports and active-low default. Check that declared polarities name valid reset inputs. Use the same metadata for reset conditions and async event controls, including FSM emission. Preserve canonical identity for default designs, and prevent an opposite reset polarity from comparing equal in sequential module proofs. Verify both polarities through the public validator and emitter.`
  Verification: `2026-12-05. Six focused tests cover mixed-polarity clock domains, asynchronous and synchronous emission, FSM reset, validation, sequential equivalence, structural deduplication and reset-aware child facts. Icarus observes off-edge assertion only on the asynchronous register, and the inverted-polarity control fails. Verilator accepts the authored RTL and testbench. A public deduplication fixture showed two distinct leaves incorrectly removed when reset kind or value differed. The corrected pass removes zero, and separate controls verify the polarity distinction. All six default-comparison RTL exports match 29882164 (1,138,753 bytes), as do seed 44 mixed-reset RTL and default introspection JSON. Seed 44 with multi-clock enabled was ineligible for promotion. The actual promoted control uses seed 42, widths fixed at one and both flop and multi-clock probabilities set to one. The previous and candidate library builds emit identical RTL for that control, including clk_b, rst_n_b and a second register block. Nondefault control signatures carry reset kinds, values and bindings. Pinned hygiene, pinned mdBook and live-doc containment pass. The mandatory release run passed 1,181 tests across 22 targets, and all 14 hooks passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.1 — declare and emit reset polarity`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.2`
  Status: `done`
  Goal: `Drive declared reset polarity correctly in downstream checks.`
  Acceptance: `Use the typed reset role and polarity in the IR-driven testbench. Keep the emitted-interface or explicit support boundary consistent for the plain RTL simulator and netlist checks. Prove matching stimulus, active/off-edge expectations, and unchanged active-low default behavior.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1`, `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2`
  Verification: `2026-12-05. Both differential testbench entry points support declared polarity, and the netlist proof and replay use the same generated reset names. Mixed-polarity fixtures check assertion, release and preservation of the active-low default.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.2 — scope reset verification paths`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1`
  Status: `done`
  Goal: `Drive both reset assertion levels in differential simulation.`
  Acceptance: `Classify IR ports by their declared IDs. In parsed ANVIL RTL, interpret rst or rst_X as active-high and rst_n or rst_n_X as active-low. Assert and release each reset at its correct level, including mixed-domain interfaces. Preserve the existing single-domain active-low testbench and prove timing and release in the two simulators.`
  Verification: `2026-12-05. Three focused Rust tests pass. Icarus and Verilator each produce the same four samples for a caller-named typed fixture and a parsed RTL fixture with mixed active-high asynchronous and active-low synchronous resets. Both self-holding outputs retain their reset value of one and the third output follows the vectors after release. Inverting active-high stimulus changes the second sample from 1 1 1 to 1 1 0. Four baseline testbenches from ca8fdb4b, covering both entry points and combinational and active-low sequential seed 42, match exactly (8,328 bytes).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1 — drive declared reset levels in simulation`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2`
  Status: `done`
  Goal: `Apply the same generated reset convention in netlist equivalence.`
  Acceptance: `Apply the correct SAT premise and sampled reset values to each exposed interface. Preserve separate clock and asynchronous reset roles during replay. Exercise the normal whole-design and local-cut paths with active-high reset and active-low controls.`
  Verification: `2026-12-05. Both whole-design plans at c32d34a1 tried to constrain the child-only in_rst_n and returned an error. The corrected whole-design checks each prove 3 cycles using the top active-high rst, and both local cuts prove 3 cycles using their own reset polarity. The mixed-polarity fixture differs in the forced-zero premise at step one because Yosys makes a synchronously reset, self-holding output constant at one before the first sampled edge. Steps two and three agree. Both normal plans prove the unknown-start question and detect the changed output control, so the existing verdict is refines_unknown. Replaying a sampled mixed trace compares 191 defined bits over 64 steps without a difference. The replay bench drives both resets as inputs with opposite assertion levels and pulses only clocks. The netlist script's self-test passed all 93 rows.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2 — apply reset polarity in netlist checks`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.3`
  Status: `done`
  Goal: `Expose declared active-high reset through opt-in generation.`
  Acceptance: `Make the option available through config, CLI and MCP, with active-low defaults for existing configurations. Emit consistent reset port names and bindings on generated flat and hierarchical DUTs, and keep each relevant tool path consistent with the new interface.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1`, `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2`
  Verification: `2026-12-05. Fixed the child clock-domain binding defect first. Then verified the generated active-high interface in flat, hierarchical, FSM, synchronous-flop, and CDC cases through CLI and MCP.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.3 — scope polarity and hierarchy controls`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1`
  Status: `done`
  Goal: `Keep clock promotion outside instantiated children.`
  Acceptance: `Skip clock promotion before planning hierarchy children. Keep standalone and eligible top promotion available. Verify both hierarchy planners and child-source modes, including the measured failure, and preserve default generated bytes.`
  Verification: `2026-12-05 baseline at 60866871. Run anvil --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 2 --min-width 1 --max-width 1 --flop-prob 1 --multi-clock-prob 1 --out .cache/scratch/reset-polarity-generation/legacy-cdc. The wrapper at mod_42_0002 binds one child's clk_b to add_1 and routes a reset as data. The legacy and recursive library controls emit 4 and 8 secondary child-control bindings, respectively. Their on-demand counterparts fail planned data-input validation. Three focused release tests confirm that candidate children stay single-clock, one unused library definition still promotes after binding, and promoted standalone profiles keep their exact data width list. All four CLI cases generate with zero secondary child-control bindings. Standalone seed 42 still emits the clk_b block. Verilator accepts the legacy library control and Yosys check accepts the recursive on-demand control. All six default RTL exports match 9e8064b8 byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1 — keep child clocks on declared bindings`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2`
  Status: `done`
  Goal: `Expose active-high reset through config, CLI and MCP.`
  Acceptance: `Select active-high reset on the whole design at opt-in and keep legacy defaults. Ensure ordinary flops, FSMs, hierarchy bindings and separately declared CDC domains use the same asserted level. Verify the CLI and MCP request paths and that the default emits identical RTL.`
  Verification: `2026-12-05. Seven focused generator and configuration tests pass. The legacy JSON round-trip and all six default RTL exports match b4d7147a. Seed 44 flat RTL and seven seed 42 hierarchy modules differ from their active-low samples only in reset names, edges, and conditions. The CLI emits active-high synchronous flops and FSM state registers with the expected conditions and both active-high resets in a promoted CDC fixture. A memory-only DUT retains a clocked memory block and the named reset input. Actual MCP generate and resource reads return the same RTL bytes as the CLI in both modes. The inactive introspection document adds the false config key and changes the run ID and corresponding resource URI. Icarus and Verilator accept the flat DUT, and Yosys check accepts the hierarchy.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2 — generate declared active-high resets`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.3.4`
  Status: `done`
  Goal: `Count and gate active-high asynchronous reset in settled designs.`
  Acceptance: `Expose the metric through CLI and MCP, extend the flop-forms gate, and verify synthesis infers an active-high asynchronous reset on the enabled form. Check the real simulator traces and the byte-identical inactive default.`
  Verification: `2026-12-05. Schema 1.33 counts retained active-high asynchronous flops by the declared domain. CLI seed 44 reports 0 with default reset, 3 with active-high async reset, and 0 with active-high sync reset. Seed 42 reports 127 across four stateful definitions in a seven-module design, equal to the sum of [32, 31, 32, 32, 0, 0, 0]. MCP returns the same flat and design metrics. The mixed-domain fixture excludes a low-reset domain and synchronous flops and verifies old metric decoding. The focused gate retains 3/4/3 for each reset form at base seed 0. All six units pass warning-clean in Verilator, Yosys with and without ABC, and Icarus, with no gaps. Yosys proc/opt infers three adff and one adffe in each seed 44 control. ARST_POLARITY is 1 on all four enabled cells and 0 on all default cells. Icarus and Verilator each pass four timing observations, and substituting the synchronous DUT fails the off-edge assertion. The inactive RTL matches its baseline bytes.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.3.4 — count and gate active-high async reset`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.4`
  Status: `done`
  Goal: `Generate a declared falling-edge clock form.`
  Acceptance: `Preserve positive-edge defaults, declared domain ownership and crossing rules. Verify the selected edge in emission, simulation timing, metrics and downstream inference.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.4.1`, `CAPABILITY-BREADTH-EXPANSION.7a.4.2`, `CAPABILITY-BREADTH-EXPANSION.7a.4.3`, `CAPABILITY-BREADTH-EXPANSION.7a.4.4`, `CAPABILITY-BREADTH-EXPANSION.7a.4.5`
  Verification: `2026-12-05. All five slices verified. Per-port metadata drives flop, FSM and memory emission, sequential identity, differential simulation and netlist replay. CLI and MCP expose the new clock form, its retained count and byte-stable default RTL. Each of the three construction strategies emits the falling-edge form and passes the focused tool gate.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.4 — scope declared clock edge`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.4.1`
  Status: `done`
  Goal: `Represent and emit the clock edge on authored IR domains.`
  Acceptance: `Retain existing domain port fields and provide a per-clock-input falling-edge declaration with a rising default. Validate the clock role and width. Use the edge for flops, FSMs and memories and distinguish opposite clock edges in sequential identity. Verify authored falling-edge behavior and default RTL.`
  Verification: `2026-12-05. Six focused tests cover implicit clock validation, mixed explicit domain edges, both reset kinds, FSM and memory emission, canonical grouping and sequential equivalence. A public Rust client emits an authored falling-edge clock with an active-high reset. Icarus and Verilator each pass five timing assertions. The rising-edge substitution fails at the first falling-edge sample. Yosys proc/opt infers one adff and one sdff, each with CLK_POLARITY 0. Six default RTL exports match 4057d4d5 byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.4.1 — declare and emit falling-edge clocks`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.4.2`
  Status: `done`
  Goal: `Use the declared clock edge in differential simulation.`
  Acceptance: `Take clock edges from the typed IR or the generated clk_n convention. Drive test vectors on the inactive edge and sample after the active edge. Verify both simulator paths and rising-edge compatibility.`
  Verification: `2026-12-05. Three focused Rust tests pass. Both baseline benches at a455104d fail an inactive-edge assertion for the mixed falling and rising DUT. The corrected typed and parsed benches each pass that assertion in Icarus and Verilator and produce identical four-row traces. Four combinational and rising-edge testbenches from the baseline match exactly (8,328 bytes).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.4.2 — drive differential benches by clock edge`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.4.3`
  Status: `done`
  Goal: `Replay netlist checks with the selected clock edge.`
  Acceptance: `Map each replay clock to its active transition and keep reset assertion events separate. Verify bounded proof and sampled replay on falling and rising controls.`
  Verification: `2026-12-05. The old replay at 74bae537 advances a two-domain register chain one step early (0001100). The corrected replay reads 0000110 in Icarus and in 18 Verilator starting states. Both synthesis plans prove the mixed-edge DUT at five steps. Both plans prove two local cuts each on mixed-edge and rising-only two-module controls and observe 64 of 64 defined bits with no differences in each sampled fallback. Both rising-only replay benches match byte for byte (1,291 bytes), and the default-output reviewer controls pass. The replay script self-test finished with 94 of 94 passing.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.4.3 — align replay clock edges`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.4.4`
  Status: `done`
  Goal: `Expose the falling clock form through config, CLI and MCP.`
  Acceptance: `Preserve the old default and typed hierarchy bindings. Apply the generated clock convention throughout a selected DUT. Verify the normal flat, hierarchy and CDC generator paths.`
  Verification: `2026-12-05. Eleven focused configuration, generator and CDC checks pass. CLI seed 44 flat RTL and seed 42 promoted RTL and seven recursive definitions retain the prior default bytes (329,404 bytes). The enabled artifacts match those defaults after reversing only clock names and edges. A saved config without the field reproduces the default and accepts the CLI override. The memory and synchronous-flop examples use the falling clock alone, and the active-high FSM combines a falling clock with a rising reset. Verilator and Icarus accept the flat DUT, and Yosys check accepts the falling-edge hierarchy. Live MCP generation and resource reads match the CLI for rising and falling flat DUTs and the falling CDC DUT. Seed 42 default introspection only adds the false config key and changes the run ID and corresponding URI (ea3b4ce402f282f8 to e54e7b80f6f6d06f).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.4.4 — generate falling-edge clocks`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.4.5`
  Status: `done`
  Goal: `Count and gate falling-edge flops.`
  Acceptance: `Expose retained flop counts through CLI and MCP, extend the focused gate, and verify synthesis infers the expected clock polarity and both simulators sample the falling edge.`
  Verification: `2026-12-05. Two targeted Rust tests prove mixed-domain counting, old metric decoding, and detection of each missing gate form. Schema 1.34 reports 0 and 3 for rising and falling seed 44 and 128 across seven recursive definitions at seed 42, whose counts are [32, 32, 32, 32, 0, 0, 0]. MCP returns the same CLI documents. Each of the three construction strategies retains 3/4/3 for the selected form at base seed 0. All nine units pass in Verilator, Yosys with and without ABC, and Icarus, with zero warnings and gaps. On seed 44, Yosys proc/opt infers three adff and one adffe in both modes. All four have CLK_POLARITY 0 with falling clocks and 1 with rising clocks. Each simulator sees 33 registered changes on falling edges and the same 16 sample rows. The rising-edge substitution fails the edge assertion at time 50. Both compared RTL files are identical to the pre-metric bytes.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.4.5 — count and gate falling-edge flops`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.5`
  Status: `done`
  Goal: `Generate resetless flops with an explicit initial-state contract.`
  Acceptance: `Reuse ResetKind::None. Specify how unknown initial state and required control ports flow through generation, compaction, hierarchy and the oracle. Verify generated state and scope the settled metric and downstream gate to the supported behavior.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.5.1`, `CAPABILITY-BREADTH-EXPANSION.7a.5.2`, `CAPABILITY-BREADTH-EXPANSION.7a.5.3`, `CAPABILITY-BREADTH-EXPANSION.7a.5.4`, `CAPABILITY-BREADTH-EXPANSION.7a.5.5`
  Verification: `2026-12-05. All five slices verified. The baseline at 5a6cdb5e merges away independent startup state. Exact identity now keeps resetless flops independent, the differential comparison supplies a common start, and hierarchy forwards the controls each child declares. CLI and MCP expose the ordinary flop form and retained count. The focused downstream matrix accepts resetless state across all three construction strategies. The book distinguishes unknown DUT power-up from the zero-start comparison.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.5 — scope resetless flop generation`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.5.1`
  Status: `done`
  Goal: `Preserve independent initial values of resetless flops during exact identity.`
  Acceptance: `Reproduce the two-state collapse with two resetless flops of the same width, clock and D input. Keep both flops through merging and compaction, including first-cycle observations. Confirm reset-defined positive and default-generation controls.`
  Verification: `2026-12-05. Fourteen targeted exact-merge tests pass, including the reset-defined positive controls. The public clock-only IR fixture validates and retains both flops through exact merge and compaction. Both Icarus instances start with unknown outputs and show 01 for the independent initial state chosen by the testbench. They read 11 after the first capture. The old merged clock-only fixture exposes 00 at that same initial sample. All six default generator exports match the baseline exactly (1,138,753 bytes).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.5.1 — keep resetless flops independent`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.5.2`
  Status: `done`
  Goal: `Give the differential simulator comparison a shared initial value for resetless flops.`
  Acceptance: `Reproduce the oracle divergence from an uninitialized flop feeding a defined procedural arm. Initialize only the resetless registers in the Icarus copy, per module, alongside existing memory initialization. Preserve reset-defined benches, and correct the book's fixed-edge wording and power-up scope.`
  Verification: `2026-12-05. Three targeted Rust tests cover module-local resetless initialization, memory initialization, and bench construction. A public run_agreement call on the falling-edge self-hold case reports eight defined differences at 55ad9b09. The corrected harness reports eight agreeing samples, zero masked tokens, and no fault. Original RTL and testbench bytes match. Four paired bench and Icarus-copy examples for asynchronous reset, synchronous reset, memory and FSM match exactly (37,737 bytes).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.5.2 — align resetless simulator starts`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.5.3`
  Status: `done`
  Goal: `Bind resetless clock-only children and preserve reset-aware hierarchy.`
  Acceptance: `Exercise required control roles through direct and helper child bindings. Preserve reset bindings for reset-defined state and the memory interface. Confirm a hierarchy with clock-only authored children emits and validates without a reset port, and retain legacy hierarchy RTL.`
  Verification: `2026-12-05. The clock-only child regression panics at leaf reset id on 0798c5aa. The corrected planner validates and emits a clock-only wrapper with one planned child and one helper, and a mixed wrapper with two planned children and one helper. Clock bindings reach each instance and reset binds only to the reset-defined child. The reset-defined wrapper control also passes. Six default RTL files retain 1,138,753 baseline bytes. A CLI seed 44 memory hierarchy retains its three source files and manifest byte for byte, binds two child resets, and passes Yosys hierarchy/proc/check.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.5.3 — bind clock-only children`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.5.4`
  Status: `done`
  Goal: `Generate resetless ordinary flops through the typed config, CLI and MCP.`
  Acceptance: `Define how resetless selection composes with synchronous reset, including default RNG parity. Carry the selected kind through flop construction and control port settlement. Verify flat, hierarchical, mixed-reset and CDC eligibility cases through public paths and both equivalence plans.`
  Verification: `2026-12-05. Five focused generator and configuration checks pass. Six default RTL exports match the baseline exactly, the prior config still works, and an out-of-range value is rejected. Seed 44 generates four falling-edge resetless flops with no reset input despite also requesting synchronous active-high reset. Seed 45 generates one synchronous and three resetless flops. MCP generate/read matches CLI for default, resetless and mixed cases, and analysis reports each reset kind and has_reset flag. Seed 42 emits a seven-definition clock-only hierarchy and a clock-only parent with local ordinary flops. A dedicated registered sibling route still uses an asynchronous reset and passes Yosys hierarchy/proc/check. A fully resetless standalone stays in its implicit domain; a mixed standalone still promotes with a reset-defined CDC chain. Both Yosys plans prove the resetless flat, hierarchy and mixed CDC DUTs over three steps. The mixed flat DUT refines unknown startup on both plans, each inversion control is detected, and both sampled runs agree on 1,008 defined bits over 64 steps. Icarus and Verilator agree on 16 samples each for the resetless and mixed flat DUTs with zero masks. Seed 42 default introspection only adds the zero config field and changes the run ID and corresponding artifact URI (4d7a866a3b48ab98 to 99d87e66f01d9376).`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.5.4 — generate resetless flops`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.5.5`
  Status: `done`
  Goal: `Count and gate retained resetless flops.`
  Acceptance: `Expose the metric through CLI and MCP, exercise the fourth form in the focused gate, and verify unknown startup followed by clock capture, simulator agreement from the controlled start, and resetless Yosys inference.`
  Verification: `2026-12-05. Two targeted Rust tests verify retained mixed reset kinds, older metric decoding, and detection of each missing gate form. Schema 1.35 reports 0 on the default seed 44, 4 on the resetless seed 44, 3 on mixed seed 45 and 16 across seven seed 42 hierarchy definitions ([4, 4, 4, 4, 0, 0, 0]). MCP returns the same documents, and the ten RTL files match the prior bytes. The base-seed-0 matrix retains four resetless flops per strategy. All twelve units pass Verilator, Yosys with and without ABC, and Icarus with no warnings or gaps. In the generated seed 15 clock-only DUT, raw Icarus observes unknown startup, capture of one, hold on the inactive edge and capture of zero. Icarus and Verilator agree on eight defined samples from the comparison start. Yosys proc/opt infers one rising-edge dff with D, CLK and Q.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.5.5 — count and gate resetless flops`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.6`
  Status: `done`
  Goal: `Generate a controllable explicit flop enable.`
  Acceptance: `Preserve the flop's intended hold and update semantics under shared clock and reset metadata. Verify the default path, lowered enable behavior, settled metric and inferred enable cells through the downstream gate.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7a.6.1`, `CAPABILITY-BREADTH-EXPANSION.7a.6.2`, `CAPABILITY-BREADTH-EXPANSION.7a.6.3`, `CAPABILITY-BREADTH-EXPANSION.7a.6.4`
  Verification: `2026-12-05. Authored and generated flops carry a one-bit capture condition through IR liveness, analysis, identity and emission. Enabled flops compose with all reset kinds and edges. The CLI and MCP share a default-off probability and expose the retained count and enable-node provenance. Generated seed 11 captures and holds without reset. Seed 10 shows synchronous reset priority on the falling edge and yields a one-bit Yosys enable cell. Scoped tools and default byte comparisons pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.6.4 — count and gate flop enables`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.6.1`
  Status: `done`
  Goal: `Recognize guarded resetless flop updates in the differential comparison copy.`
  Acceptance: `A clock-only always_ff block may contain plain updates and one-line if (enable) flop updates. Initialize those flops only in the Icarus copy and preserve reset-defined blocks, including synchronous reset blocks on the same clock. Check a defined-output mismatch from unknown startup before the change and simulator agreement after it.`
  Verification: `2026-12-05. At 4fcb177d a falling-edge conditional self-update feeds a case output, and the public run_agreement reports seven differing defined values out of eight, with zero masked tokens. Both simulators now compare all eight tokens with no differences. The original DUT is byte-identical and the Icarus copy adds one startup assignment. The focused mixed-module test checks enabled and unconditional resetless updates, synchronous and asynchronous reset blocks, and restoration of the original text after removing inserted initialization lines.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.6.1 — align guarded resetless simulator starts`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.6.2`
  Status: `done`
  Goal: `Represent and emit an optional one-bit flop enable in authored IR.`
  Acceptance: `Validate the condition and preserve its support through compaction, analysis, and state equivalence. The emitter holds when the condition is false or unknown and checks reset before the enable. Exercise async, sync, and resetless groups through public validation and emission. Preserve existing source output with no enable.`
  Verification: `2026-12-05. Optional one-bit guard validates and remaps with flop inputs. Exact and quotient sharing preserve different guards, and the typed support, longest-path and provenance checks retain the enable. The mixed-emitter test rejects a wide or missing guard. A public Rust fixture compacts the condition, then emits falling-edge async, sync and resetless flops. Icarus checks 1xx, 12x, 12x, 999, 999, 999, ccc, 1cc and 12c through reset, capture and low/unknown enable. Verilator lint accepts the DUT. Yosys proc/opt infers adffe, sdffe and dffe cells, with falling clock and active-high enable. All six canonical release RTL exports match 2439b702. Pinned hygiene and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.6.2 — carry authored flop enables through the IR`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.6.3`
  Status: `done`
  Goal: `Generate ordinary flops with a controllable enable through CLI, Config and MCP.`
  Acceptance: `Use a default-off probability and a controllable data input, including a one-bit projection when needed. Preserve the default RNG stream and the behavior of dedicated CDC and hierarchy flops. Verify legacy config, flat and hierarchical generation, mixed control forms, and both capture and hold through public paths.`
  Verification: `2026-12-05. A focused generator test checks scalar and wide primary enable sources. Config override and older-config tests pass. Zero probability skips random draws. Four default, one resetless and one synchronous CLI case match 1cfed224, explicit zero matches the default cases, and the previous config works with the same CLI seed. All six canonical release exports match. The invalid 1.01 value fails before stdout. MCP generate/read and analysis agree with CLI for 0/32, 4/4 and 2/4 enabled flops across default, resetless and mixed runs. Seed 11 emits an independently controllable one-bit enable and Icarus observes x, 1, 1, 1, 0 across disabled, capture, disabled, unknown and capture steps. Verilator lint accepts this generated DUT. Icarus elaborates mixed, two-domain, hierarchy and registered-route cases. A depth-one hierarchy retains 12 enables across four definitions. Seed 1 has one guarded source and three unguarded CDC stages. The registered-route fixture keeps two dedicated parent flops unguarded while enabling eight ordinary leaf flops.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.6.3 — generate data-input flop enables`

- ID: `CAPABILITY-BREADTH-EXPANSION.7a.6.4`
  Status: `done`
  Goal: `Count and gate retained explicit flop enables.`
  Acceptance: `Expose the metric through CLI and MCP, exercise the form per strategy in the focused gate, and verify an enabled flip-flop cell inferred by Yosys. Compare a generated enabled DUT in both simulators and demonstrate reset priority and hold.`
  Verification: `2026-12-05. Schema 1.36 reports 0 default, 4 resetless, 2 mixed and 12 hierarchical enables in paired CLI and MCP documents. The hierarchy counts [4, 4, 4, 0]. The focused metrics test decodes older reports with zero and checks the retained count. The base-seed-0 matrix keeps four enabled flops per strategy. All 15 cases pass without warnings through Verilator, Yosys with and without ABC, and Icarus. The generated synchronous seed 10 produces x, 0, 0, 0, 1, 1, 1, 0 in the raw timing bench. Yosys infers one $sdffe with CLK_POLARITY=0, EN_POLARITY=1 and SRST_POLARITY=1. Both plans prove the seed 10 fixture through three cycles. Icarus and Verilator agree on 16 defined samples each for seed 10 and resetless seed 11. The six canonical release RTL exports match bd459fdc. Pinned hygiene and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7a.6.4 — count and gate flop enables`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b`
  Status: `done`
  Goal: `Signed arithmetic: signed types, $signed, arithmetic shifts, signed literals, unary minus and casts.`
  Acceptance: `The IR has no signedness, so this starts with a design: what a signed node is, how widths and extension work, and a by-construction argument for mixed expressions. Interacts with interval analysis in src/gen/cone/semantic.rs, which assumes unsigned. Evidence at CAPABILITY-PROPOSALS.22.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7b.1`, `CAPABILITY-BREADTH-EXPANSION.7b.2`, `CAPABILITY-BREADTH-EXPANSION.7b.3`, `CAPABILITY-BREADTH-EXPANSION.7b.4`, `CAPABILITY-BREADTH-EXPANSION.7b.5`
  Verification: `2026-12-05. Decision 0135 defines widths and interpretation. All eight authored forms emit and evaluate with the signed contract. The default-off generator setting works in all three strategies, and schema 1.37 counts the retained forms. The focused downstream matrix covers all eight per strategy and the book inventories the observed syntax. The children carry the bit-level, default-byte, metric and simulator checks.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.3 — publish signed syntax inventory`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.1`
  Status: `done`
  Goal: `Define signed operand interpretation, fixed result widths and mixed conversion boundaries.`
  Acceptance: `Specify widths, sign and zero extension, comparison, arithmetic shift amount, oversized shifts and narrowing. State how each unsigned proof remains sound and how signed proofs will be checked. Probe planned syntax and bit results on the installed tools. Record the design in the book and keep implemented and planned support distinct.`
  Verification: `2026-12-05. Decision 0135 and the architecture chapter specify fixed-width results and explicit sign or zero extension. The authored tests/fixtures/signed_scalar_contract.sv passes 8192 defined vectors in Icarus and Verilator, with 4096 comparisons that distinguish signed interpretation from implicit unsigned promotion. Changing the signed right shift to an unsigned shift fails the Icarus reference at a=8, b=0, amount=1 and choice=0. Yosys synth without ABC and check -assert pass. Its lowered signed compare has 5-bit signed operands and a 1-bit result. The arithmetic right shift has a signed value and an unsigned amount at both probed widths. Pinned mdBook checks pass. This is the contract and reference fixture; authored IR support starts in .7b.2.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.1 — define signed widths`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.2`
  Status: `done`
  Goal: `Carry explicit signed resize, comparison and arithmetic right shift through authored IR.`
  Acceptance: `Validate widths and arity; emit explicit casts and preserve signed interpretation under inline and procedural projections. Check bounded bit evaluations, proof separation, sign extension and oversized right shift through the public IR entry points and simulators.`
  Verification: `2026-12-05. Authored GateOp::Signed supports Resize, LessThan and ShiftRight. Focused gate and module proofs cover a 128-bit extension, signed ordering and shift fill through overshifts and confirm that signed and unsigned comparisons remain distinct. Shape tests reject missing operands, zero widths and mismatched widths. The emitter test checks the symbolic resize cast in inline and function assignments. An external Rust probe builds and validates the three operators through intern_gate and emits inline, function, single-output task, cone function, multi-output task, generate-loop consumer and 6-bit parameter-override fixtures. Both Icarus and Verilator agree with independent integer expectations on 8192 inputs and 409600 defined output comparisons each. Replacing the inline arithmetic shift with a logical shift fails at a=8, b=0 and amount=1. Yosys synthesis without ABC passes the inline fixture. All six canonical RTL exports match bdac2804. Pinned hygiene, all-targets and mdBook pass. Generation remains scheduled in .7b.4.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.2 — add core signed IR ops`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.3`
  Status: `done`
  Goal: `Complete the signed scalar expression forms and emitted signed types.`
  Acceptance: `Add arithmetic left shift, fixed-width arithmetic and unary minus. Render signed literals, sized casts and signed local declarations without changing how ordinary bit-vector consumers interpret their inputs. Check sign boundaries, truncation and the minimum negative value.`
  Verification: `2026-12-05. Authored signed IR now emits arithmetic left shift, fixed-width add, subtract and multiply, and unary negation. The bounded evaluator test checks wraparound, the minimum negative value and overshifts at widths 1, 4 and 128. The emitter test checks a typed inline negation operand and a signed literal. The public Rust probe extends the .7b.2 projections with both shifts, the arithmetic forms, a widened negative literal and an unsigned comparison of a negated value. Both Icarus and Verilator agree with independent integer expectations on 8192 inputs and 753664 defined output comparisons each. Replacing the emitted 4'shf by 4'hf in the widening cast fails the expected 5'h1f check. Yosys synthesis without ABC passes the inline fixture. All six canonical RTL exports match 5acc25f7. Pinned hygiene, all-targets and mdBook pass. .7b.4 owns generated selection.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.3 — complete signed scalar forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.4`
  Status: `done`
  Goal: `Generate signed expressions through a default-off capability setting.`
  Acceptance: `Expose the setting through Config, CLI and MCP. Generate valid widths by construction in every supported strategy and through width adaptation. Preserve default draws and verify mixed cones, including an unsigned consumer of a signed result.`
  Verification: `2026-12-05. signed_arithmetic_prob is a default-zero Config and CLI field published in the MCP knob catalog. The focused generator test sees no attempt at zero and a signed result in every strategy at one. Old JSON and complete CLI overrides pass. CLI and MCP reject 1.01 before emitting RTL. A seed 42 paired case with 3 inputs, 4 outputs, widths 1–8, depth 4, flop and structured motif probabilities zero, and probability 0.65 emits identical CLI and MCP RTL per strategy, with 4, 3 and 7 retained signed gates in sequential, shuffled and interleaved order. All three pass Icarus, Verilator lint and Yosys synthesis without ABC. The sequential ordinary AND consumes a signed-right-shift result. Both simulators match independent integer expectations for all 8192 inputs of that design, and replacing that shift with a logical shift fails at i_0=4 and i_2=0. The zero-rate RTL for those three strategies and all six canonical exports match 60f589a5. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.4 — generate signed expressions`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.5`
  Status: `done`
  Goal: `Measure retained signed forms and exercise them in the focused tool gate.`
  Acceptance: `Report retained forms in CLI and MCP metrics, gate each strategy on real signed behavior, and run paired simulation and synthesis checks. Update the inventory and book examples against measured emission.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7b.5.1`, `CAPABILITY-BREADTH-EXPANSION.7b.5.2a`, `CAPABILITY-BREADTH-EXPANSION.7b.5.2`, `CAPABILITY-BREADTH-EXPANSION.7b.5.3`, `CAPABILITY-BREADTH-EXPANSION.7b.5.3a`
  Verification: `2026-12-05. CLI and MCP agree on retained counts, the signed gate verifies each strategy, and the census documents the spellings observed in the real modules. The full historical report regenerates in ignored storage from its saved measurements, and the mdBook chapter is authored.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.3 — publish signed syntax inventory`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.5.1`
  Status: `done`
  Goal: `Count signed gates at module and design scope.`
  Acceptance: `Count retained signed gates and include arithmetic shifts in the existing shift-amount counters. Check per-operation names, older report decoding, defaults and CLI and MCP parity on flat and hierarchical designs.`
  Verification: `2026-12-05. Schema 1.37 adds num_signed_gates for a module or emitted design. The focused metrics test counts both logical and arithmetic shifts by their literal or dynamic amount, sees signed duplicates and operation names, and decodes old module and design reports with zero. Default, signed flat and reused-child signed hierarchy CLI metrics and MCP introspection agree with independent RTL gate enumeration at 0, 4 and 18. The two hierarchy definitions count 4 and 14, with the four-gate child used four times. The six canonical RTL exports match 045a2303. Pinned hygiene, all-targets and mdBook pass. The schema chapter also clarifies the minor-version promise in terms of additive fields and field types.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.1 — count retained signed gates`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.5.2a`
  Status: `done`
  Goal: `Keep equal operand widths in generated signed comparisons.`
  Acceptance: `In the second Interleaved module of the focused signed gate at base seed 42, repair the one-bit versus four-bit signed comparison that Verilator rejects under the warning-clean plan. Verify the constructed IR and output behavior before finishing the gate.`
  Verification: `2026-12-05. A pass-boundary check finds the invalid 1/4-width Signed(LessThan) at node 141 on completion of Interleaved construction in mod_42_0001. When a signed comparison compared a node with itself, frame delivery returned the comparand under the generic fallback. It now delivers one-bit zero. The same pass checks then pass. A focused frame test checks the delivered constant directly. On the fixed module the affected output o_2 returns the sign bit of i_2, independent of i_4. Icarus and Verilator agree with that reference for all 1024 pairs of seven-bit i_2 and three-bit i_4 with the other inputs held at zero. The original RTL fails at i_2=0 and i_4=1. Both Yosys synthesis plans preserve the repaired module's outputs. The plan without ABC detects the inverted output control. The six default export pairs match b1bd085e.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.2a — preserve comparison width`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.5.2`
  Status: `done`
  Goal: `Gate the generated signed forms in each construction strategy.`
  Acceptance: `Check retained signed forms on bounded seeded cases in all three strategies. Reject a case with no signed coverage. Run the downstream plans and verify signed arithmetic in both simulators and synthesis.`
  Verification: `2026-12-05. tool_matrix --signed-operators-gate --base-seed 42 --yosys-mode both --iverilog-compile --out .cache/scratch/signed-gate-7b/matrix-green uses two modules per strategy and checks all eight signed forms per scenario. The base seeds 0 and 42 each pass all six modules on Verilator 5.054, Yosys 0.68+post both plans, and Icarus 13.0 with zero warnings and gaps. Reports count 505 and 441 signed gates across the six modules. The focused Rust test validates each generated module. Removing the signed comparison name from one strategy reports that gap. Turning the signed knob off reports all eight gaps for each strategy. In the repaired seed 42 Interleaved module, Yosys lowers eleven arithmetic right shifts with signed value and unsigned amount, plus three signed comparisons with equal operand widths of 3, 4 and 7. Both plans prove the module at one step, and an inverted output control is detected and confirmed. The independent 1024-vector simulator comparison and canonical export checks are recorded in .7b.5.2a.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.2 — gate signed operators`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.5.3`
  Status: `done`
  Goal: `Measure signed syntax and document its current inventory.`
  Acceptance: `Measure signed expressions using the construct census and the focused gate artifacts. Keep the regenerated inventory in ignored repository-local storage under the generated-artifact policy. Preserve the historical census and make the current signed forms and runnable examples visible in the authored book.`
  Verification: `2026-12-05. construct_census.py scan-files measures explicit SystemVerilog sources with the existing tokenizer. All 238 detectors pass their self-test. A default DUT produces none of the signed spellings. The six-module gates at seeds 0 and 42 contain 590/520 $signed calls, 473/413 $unsigned calls, 172/160 signed literals, 60/42 left shifts and 69/62 right shifts. Independent text counts match the tokenizer and the documented seed 42 command reproduces the JSON totals. The historical 271-row report regenerates byte for byte from the saved results.json and probes.json under .cache/scratch/construct-census. The pre-existing 300-artifact corpus remains in place. The authored chapter gives the current signed forms and commands. The pinned mdBook builds and tests with the report absent. An isolated Git-index control rejects the generated destination. ARTIFACT-CLEANUP.3 and .4 own the remaining artifact and outgoing-history work.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.3 — publish signed syntax inventory`

- ID: `CAPABILITY-BREADTH-EXPANSION.7b.5.3a`
  Status: `done`
  Goal: `Repair decision 0134's reference to the moved construct rulings.`
  Acceptance: `Point the decision to the authored rules and the new generated report path. Preserve the criterion and its ordering check.`
  Verification: `2026-12-05. Reading the selection rules for guarded arithmetic exposed decision 0134 pointing at the former generated book table. The decision now names the authored rulings and local report. The 271-row render and saved inputs retain their hashes. The ordering check compares the introduction commits: 0134 precedes the probes by 827 seconds. Pinned mdBook passes.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7b.5.3a — link the construct rulings`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c`
  Status: `done`
  Goal: `Divide, modulo and power, guarded by construction.`
  Acceptance: `A zero divisor yields X and masks bugs, so a guard rule comes first, such as forcing a low bit of the divisor. Constant exponent for power. Verismith removed division and modulo for most testing because of solver cost, so measure the effect on TRUST-HARDENING.8. Evidence at CAPABILITY-PROPOSALS.22.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7c.1`, `CAPABILITY-BREADTH-EXPANSION.7c.2`, `CAPABILITY-BREADTH-EXPANSION.7c.3`, `CAPABILITY-BREADTH-EXPANSION.7c.4`, `CAPABILITY-BREADTH-EXPANSION.7c.5`, `CAPABILITY-BREADTH-EXPANSION.7c.6`
  Verification: `2026-12-05. The authored IR, opt-in generation, metrics, three-strategy tool gate and current token inventory are complete with focused checks. The eight bounded equivalence questions on guarded and ordinary controls proved. Broader verification remains in TRUST-HARDENING.6.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.6 — document guarded proof costs`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.1`
  Status: `done`
  Goal: `Define the guarded unsigned arithmetic contract and measure a small authored DUT.`
  Acceptance: `Specify a nonzero divisor for every defined input, fixed widths, and bounded constant exponentiation. Probe the proposed syntax and bit results in both simulators and both Yosys synthesis plans. Use an independent expected-value bench and a failing control.`
  Verification: `2026-12-05. Decision 0136 specifies the zero-only divisor guard and bounds the power exponent to two or three. The authored fixture compares all 256 four-bit pairs and 65536 eight-bit pairs against independent integer results in Icarus and Verilator. Removing the guard fails at a=0,b=0. Forcing all divisors odd fails at a=0,b=2. Using the square table for cubes fails at a=2,b=0. Raw variable-base constant-exponent RTL leaves two $pow cells under both Yosys plans and the SAT helper cannot model them. The elaborated table version maps with no $pow cells at widths four and eight, and both netlist plans prove the four-bit fixture. The divide/remainder-only fixture also proves both plans and catches an inverted-output control. Pinned mdBook passes.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.1 — define guarded arithmetic`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.2`
  Status: `done`
  Goal: `Land authored guarded division and remainder through IR, proofs and emission.`
  Acceptance: `Validate division and remainder widths and arity. Preserve the divisor invariant in both gate and module proof evaluation, structural identity and all applicable emission routes. Handle unsupported proof widths conservatively. Verify authored outputs through simulation and synthesis.`
  Verification: `2026-12-05. GateOp::Guarded carries Divide and Remainder through validation, structural identity, metrics, introspection and the shared bounded evaluator. Focused tests validate binary same-width inputs, check 256 gate-proof pairs and carry a 128-bit quotient while leaving 129-bit proof unsupported. An external Rust caller emits inline, function, single-output task, cone function, multi-output task and parameterized function fixtures. Icarus and Verilator agree with independent integer results on 256 four-bit pairs in the five fixed forms and 4096 pairs at a six-bit override. Bypassing the emitted guard fails at a=0,b=0. Both Yosys plans prove the inline fixture. At the six-bit override Yosys lowers unsigned $div and $mod with both operands and the result six bits wide. The six default export pairs match 461113c2. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.2 — add guarded division and remainder`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.3`
  Status: `done`
  Goal: `Land authored constant powers through IR, proofs and elaborated tables.`
  Acceptance: `Validate base widths and exponent bounds and share bounded proof evaluation. Share each elaborated power table across nodes at the same width and exponent. Verify ordinary and projected emission, parameter sizing and full mapping without a residual power cell.`
  Verification: `2026-12-05. GateOp::Power and PowerExponent expose authored squares and cubes with a validated width of 1 through 8. Focused tests exercise all 256 eight-bit bases, width and arity errors, and a declared parameter range clamped from 16 to 8. The external Rust probe verifies inline, function, task, cone function, multi-output task, mixed widths and parameter override. At each exponent two same-width gates share one table. A port name that overlaps the usual table namespace remains usable. Icarus and Verilator match every base at four bits in the six fixed forms and every base at the eight-bit override. Selecting the square table for cubes fails the reference. Both Yosys synthesis plans map the override with no power cell left and prove the four-bit inline DUT. The six default export pairs match the established baseline. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.3 — add bounded square and cube`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.4`
  Status: `done`
  Goal: `Expose bounded default-off guarded arithmetic generation.`
  Acceptance: `Apply one consistent generation rule across strategies. Publish it through Config, CLI and MCP and preserve default RTL and random draws.`
  Verification: `2026-12-05. guarded_arithmetic_prob is a default-zero Config, CLI and MCP knob. The shared scalar picker rolls it before signed arithmetic at widths 2 through 8 and selects the four guarded forms uniformly when it fires. The generator test validates each strategy and checks no attempts at zero or ineligible widths. Forty config tests cover the old-field default, CLI override and catalog. CLI and MCP reject 1.01 before emitting RTL. They emit identical seed 42 RTL at rate 1.0, with 15, 18 and 19 retained guarded gates in the Sequential, Shuffled and Interleaved fixtures. All three are warning-clean in Verilator, Icarus and Yosys synthesis without ABC. The paired zero-rate runs, both with and without signed arithmetic, match d0667927 byte for byte, as do the six canonical exports. The documented four-bit example retains three division gates and three square gates. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.4 — generate guarded arithmetic`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.5`
  Status: `done`
  Goal: `Count and gate retained guarded arithmetic in every construction strategy.`
  Acceptance: `Expose the retained forms through CLI and MCP metrics. Require actual per-strategy coverage in a focused downstream matrix and verify generated behavior against the contract.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7c.5.1`, `CAPABILITY-BREADTH-EXPANSION.7c.5.2`
  Verification: `2026-12-05. Schema 1.38 metrics match CLI, MCP and emitted RTL. The focused gate verifies all four forms in each strategy at seeds 0 and 42, plus a two-simulator integer reference at seed 42.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.5.2 — gate guarded arithmetic`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.5.1`
  Status: `done`
  Goal: `Count retained guarded arithmetic at module and design scope.`
  Acceptance: `Count all four retained forms and preserve decoding of older metric reports. Verify independent RTL counts and exact CLI and MCP metric parity on default, flat and hierarchical fixtures.`
  Verification: `2026-12-05. Schema 1.38 adds num_guarded_arithmetic_gates to settled module and design metrics. The focused Rust test counts all four guarded forms independently of signed arithmetic and decodes older reports with zero. All 121 introspection tests pass. CLI --metrics, CLI --introspect and MCP introspect agree with independent RTL assignment counts at seed 42. The default has zero, the flat guarded run has 15, and the hierarchical design has 99 from definitions with 15 and 84 gates. The 15-gate child is instantiated four times. Each RTL matches 96524f0b byte for byte. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.5.1 — count retained guarded gates`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.5.2`
  Status: `done`
  Goal: `Gate the generated guarded forms in all construction strategies.`
  Acceptance: `Require guarded division, remainder, square and cube within each strategy. Classify them as arithmetic in matrix coverage. Verify generated behavior and the downstream plans on the bounded corpus. A missing form must name its strategy and fail the gate.`
  Verification: `2026-12-05. tool_matrix --guarded-arithmetic-gate --base-seed 42 --yosys-mode both --iverilog-compile runs two 24-output modules per strategy. Both seed 0 and seed 42 pass all four tool columns 6 of 6, with zero warnings and coverage gaps. Sequential, Shuffled and Interleaved retain 42, 52 and 68 guarded gates at seed 0 and 47, 44 and 62 at seed 42. Each strategy retains all four forms. The focused controls remove each form separately and disable the knob. Gate registration and the existing signed gate check pass. Verilator and Icarus match 39168 independent integer checks on the seed-42 matrix, including 2271 zero divisor cases, 1341 zero remainder-divisor cases, 7682 positive even divisors and 11380 wrapped powers. Removing the guard from one generated division fails the Icarus reference at numerator 39 and divisor zero. The earlier coverage mapping put these forms in other because it lacked their names. The gate now maps them to arithmetic. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.5.2 — gate guarded arithmetic`

- ID: `CAPABILITY-BREADTH-EXPANSION.7c.6`
  Status: `done`
  Goal: `Measure proof cost and document the emitted guarded forms.`
  Acceptance: `Compare the bounded proof verdicts and costs of focused guarded-arithmetic fixtures with their controls using the TRUST-HARDENING.8 tool. Record the measured synthesis and simulation scope and update the authored inventory.`
  Verification: `2026-12-05. The TRUST-HARDENING.8 checker proves all eight width and plan questions on the guarded fixture and the same-interface ordinary control at one step and an eight-second solver limit. The control keeps the divisor guard and uses addition, subtraction, XOR and AND for the other four outputs. The without-ABC and with-ABC clauses are 9704 and 9673 versus 1290 and 1215 at width 4, and 243178 and 244348 versus 2802 and 2681 at width 8. The four-bit inverted divisor output is confirmed on bit 3. The census and independent source matches agree at seed 0 on 47 division, 41 remainder and 31 exponentiation spellings, and at seed 42 on 50, 32 and 29. The ordinary seed-42 DUT has zero for all three. The authored book reports the counts and commands. The tokenizer self-test, book command, pinned mdBook build and tests and containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7c.6 — document guarded proof costs`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d`
  Status: `done`
  Goal: `Memory forms: true dual port, partial write, asynchronous read.`
  Acceptance: `New memory kinds beyond the two fixed templates, kept inferrable. Compare what Yosys infers against each form.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7d.1`, `CAPABILITY-BREADTH-EXPANSION.7d.2a`, `CAPABILITY-BREADTH-EXPANSION.7d.2b`, `CAPABILITY-BREADTH-EXPANSION.7d.2`, `CAPABILITY-BREADTH-EXPANSION.7d.3`, `CAPABILITY-BREADTH-EXPANSION.7d.4`, `CAPABILITY-BREADTH-EXPANSION.7d.5`, `CAPABILITY-BREADTH-EXPANSION.7d.5a`, `CAPABILITY-BREADTH-EXPANSION.7d.6`, `CAPABILITY-BREADTH-EXPANSION.7d.7`
  Verification: `All children passed their focused checks. Documented IR and public generation support asynchronous reads, byte-masked writes and true dual port. The selected forms pass RTL and MCP checks, inferred port checks and the generated simulator reference.`
  Commit: `See the child commits.`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.1`
  Status: `done`
  Goal: `Define the three memory timing and write contracts.`
  Acceptance: `Agree with executable reference cases on read timing, untouched bytes, simultaneous operations and collisions. Check Yosys memory inference for each template and record the supported scope in the book.`
  Verification: `2026-12-05. Decision 0138 and tests/fixtures/memory_forms_contract.sv define asynchronous read, byte-masked write and shared-clock true dual port. Icarus and Verilator agree on 256 control combinations following initialization by writes, including 16 same-address collisions with B priority, 48 distinct-address double writes and 16 asynchronous address changes. All four byte masks occur 32 times with the write enabled. Icarus rejects three altered controls: registering the asynchronous read at pattern 0, ignoring the byte mask at pattern 2, and giving A collision priority at pattern 4. Each top is warning-clean in Verilator and both ANVIL Yosys plans. Yosys memory -nomap plus opt_clean finds exactly one $mem_v2 per top. Read and write counts are 1 and 1, 1 and 1, and 2 and 2. Read clock masks are 0, 1 and 11. The masked memory has two independent eight-bit enable groups. All registered read transparency masks are zero. Pinned mdBook and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.1 — define memory port contracts`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.2a`
  Status: `done`
  Goal: `Keep retained memory and FSM sources valid through node compaction.`
  Acceptance: `Author a memory and an FSM with a dead node preceding a live source. Both validate before compaction and fail after it at 244374ed because compact_node_ids omits memory and FSM holders from remapping. Preserve all retained blocks' sources, repair their references and prove byte-identical RTL through compaction.`
  Verification: `2026-12-05. A standalone Rust caller validates authored memory and FSM modules before compaction at 244374ed. Dropping one earlier dead node changes the live IDs and validation then reports memory we width 2 instead of 1 and FSM selector width 8 instead of 1. The strengthened Rust checks independently reproduce undefined read-address and selector IDs in the old pass. Compaction now roots every retained memory input and FSM selector and remaps all five references. Both Rust checks pass with used and unused read outputs. The independent caller validates both shapes and sees identical emitted RTL before and after each sweep. Twelve generated default, memory, FSM and hierarchical-memory cases are byte-identical across the three strategies. All six canonical exports match. The existing inferrable memory pipeline check, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.2a — preserve compacted state inputs`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.2b`
  Status: `done`
  Goal: `Distinguish structurally different memory and FSM definitions.`
  Acceptance: `A valid pair of memory children differing only in read address and a pair of FSM children differing only in an output table each merge at 6edcdbc8. Canonical signatures must account for the memory interface bindings and FSM tables and keep both children in each pair while still merging structurally identical definitions. Preserve the canonical default exports.`
  Verification: `2026-12-05. A standalone caller builds two valid hierarchies. Changing just a memory read address or just one FSM output gives different RTL while the old structural signatures agree within each pair. The old dedup pass removes one definition and rewrites both instances to the survivor in each design. The corrected signatures preserve both definitions and both instance targets. The focused hierarchy test also verifies that truly identical memory or FSM definitions still merge. All 19 dedup tests, six byte-identical canonical exports, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.2b — hash memory and FSM definitions`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.2`
  Status: `done`
  Goal: `Represent memory ports and read endpoints in the IR.`
  Acceptance: `Keep ordered port identities and complete source traversal through validation, compaction, dependencies, emission and signatures. Keep existing single-port and simple-dual-port generated RTL and random draws byte-identical.`
  Verification: `2026-12-05. Memory carries ordered MemoryWritePort bindings and read addresses. Each MemRead has a read port slot through validation, structural and semantic leaf identities, virtual dependencies and emission. Port sources are traversed in compaction, cone projection and module signatures. Validation rejects absent read slots and malformed port counts. All 19 memory-related Rust tests pass. Across the three construction strategies, 15 default, legacy-memory and hierarchy cases match 2e380100 in emitted RTL and full CLI introspection. Nine real MCP memory_provenance reports match, covering both legacy kinds. The six canonical exports, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.2 — represent ordered memory ports`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.3`
  Status: `done`
  Goal: `Support an authored asynchronous read with a clocked write.`
  Acceptance: `Incorporate the asynchronous address into combinational dependency and cycle checks. Verify address changes between write edges, Yosys inference and memory identity.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7d.3.1`, `CAPABILITY-BREADTH-EXPANSION.7d.3.2`
  Verification: `Both children passed their focused checks. The continuous read responds between write edges, rejects local cycles and exposes the read address and memory state in analysis.`
  Commit: `See the two child commits.`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.3.1`
  Status: `done`
  Goal: `Emit authored asynchronous reads and validate their local address graph.`
  Acceptance: `Use a continuous read and a clocked write. Reject combinational cycles through the read address and retain valid clocked feedback. Replace the authored asynchronous reference module with emitted RTL and confirm its simulation and inferred port timing.`
  Verification: `2026-12-05. A standalone Rust caller creates an authored MemKind::AsyncRead, validates it and emits a separate continuous assignment after the clocked write block. Substituting that module for the authored asynchronous reference passes all 256 patterns in Icarus and Verilator, including the 16 between-edge address changes. Yosys infers one $mem_v2 with one unclocked read and one clocked write, four words of sixteen bits. Verilator lint and both Yosys plans are warning-clean. The Rust test checks a missing write clock, rejects a feedback loop through an asynchronous address and accepts that path with a registered read. Twenty memory-related tests, 15 unchanged legacy CLI cases, nine unchanged MCP provenance cases, the six canonical exports and the pinned checks pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.3.1 — emit asynchronous memory reads`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.3.2`
  Status: `done`
  Goal: `Expose asynchronous read address dependence in analysis.`
  Acceptance: `Reflect current address inputs and timing in dependency sets, support and combinational depth. Keep the memory read's state identity and verify legacy analysis and RTL parity.`
  Verification: `2026-12-05. A valid authored read precedes its XOR address in node order and feeds a final NOT. The dependency set retains the two address operands and the memory read endpoint. Support, driver/reader transpose, reach and path queries follow the address, and depth is three. The registered comparison keeps its clock boundary. All 119 introspection and 21 memory-related tests pass. Fifteen legacy CLI cases and nine MCP provenance reports match fab3d12f across the three strategies. The six canonical exports, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.3.2 — trace continuous read addresses`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.4`
  Status: `done`
  Goal: `Support an authored partial write with byte enables.`
  Acceptance: `Validate data and mask widths, preserve lanes outside the write mask and verify the inferred write-enable vector and registered read.`
  Verification: `2026-12-05. MemKind::ByteWrite validates a whole-byte width of at least 16 bits and one mask bit per byte. The mask remains live and remapped through compaction and appears in memory_provenance. A standalone Rust caller emits the authored 16-bit memory. Icarus and Verilator agree with the 256-pattern fixture, including 32 enabled cases per mask and read-first behavior. Yosys infers one $mem_v2 with one registered read, one clocked write, zero read transparency and distinct eight-bit enable groups. Verilator lint and both Yosys plans are warning-clean. Twenty-three memory-related tests, two slice tests, 15 legacy CLI and nine legacy MCP comparisons against 9fb7568a, six canonical exports and the pinned checks pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.4 — emit byte-masked memory writes`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.5`
  Status: `done`
  Goal: `Support authored true dual-port memory on one clock.`
  Acceptance: `Give the two read endpoints separate identities. Verify independent addresses and write enables, deterministic same-address collisions and two inferred read and write ports.`
  Verification: `2026-12-05. MemKind::TrueDualPort requires two matched read/write address bindings on a one-bit clock input and preserves each read slot in dependencies, proof leaves and path handles. Provenance includes port B's address, data and enable. The public Rust emitter's result passes the 256-pattern fixture in Icarus and Verilator, including 16 same-address collisions and 48 simultaneous writes to distinct addresses. Yosys infers one $mem_v2 with two reads and two writes on the same clock, distinct read addresses and result bits, and zero read transparency. Both synthesis plans and lint are warning-clean. Twenty-four memory-related tests, 15 legacy CLI and nine MCP parity cases against 3f4a3b45, six canonical exports and the pinned checks pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.5 — emit true dual-port memory`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.5a`
  Status: `done`
  Goal: `Keep distinct instantiated definitions through structural hierarchy deduplication.`
  Acceptance: `Place two asynchronous memory leaves with the same interface behind separate wrappers. One leaf reads raddr and the other reads waddr. Write 0x5a to word 0 and 0xa5 to word 1, then observe addresses 0 and 1 concurrently. At 598e9cc2 structural dedup redirects both wrappers to the first leaf and the outputs change from 5a/a5 to 5a/5a. Preserve both bindings and confirm that identical children and their parents still merge. Resolve before .7d.6 so opt-in nested generation retains its memory behavior.`
  Verification: `2026-12-05. Structural dedup now groups by the local signature and each resolved child definition and parameter binding. The changed Rust regression fails on 598e9cc2 (two removed, expected zero) and passes after the fix. All 19 dedup tests pass. The standalone public-API memory design keeps both wrappers and emits byte-identical RTL before and after dedup. Icarus returns 5a/a5, matching the original design. The identical-child control still merges two definitions over successive iterations. Fifteen legacy CLI cases, nine MCP provenance cases, the canonical exports and the pinned checks pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.5a — preserve child bindings`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.6`
  Status: `done`
  Goal: `Expose memory forms through generation, CLI and MCP.`
  Acceptance: `Select each form through the normal entry points and preserve legacy seeded output. Expose both ports' address and enable controls and byte enables through parent routes while keeping write data eligible for cone routing. Check flat and nested output.`
  Verification: `2026-12-05. --memory-form selects async-read, byte-write or true-dual-port when the memory roll fires. Byte-write draws whole bytes inside the configured width range. The focused hierarchy test confirms all named controls are exposed through both levels. Nine flat CLI/config/MCP cases across the three strategies and three nested cases emit identical RTL for each route. Nine disabled-selection controls match regular generation. CLI and MCP both reject an enabled byte-write request at widths 17..=23. The former partial-config MCP book example returned a missing-field error; the corrected example uses the full dump-config object. Fifteen legacy CLI cases, nine legacy MCP provenance cases, and six canonical exports match c21d2dff apart from the introspection schema version and its content-addressed IDs. All 25 memory-related tests, 41 config tests, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.6 — select generated memory forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7`
  Status: `done`
  Goal: `Report and gate each new memory form.`
  Acceptance: `Run focused CLI and MCP metrics, an inference and downstream matrix and a generated semantic reference. Update the book and current syntax inventory. Split metrics, matrix and inventory into separate commits as needed.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7d.7.1`, `CAPABILITY-BREADTH-EXPANSION.7d.7.2`, `CAPABILITY-BREADTH-EXPANSION.7d.7.3`
  Verification: `Per-form metrics match the emitted blocks at both levels. The matrix verifies retention, tool acceptance and inference at two seeds. The generated simulator reference and current syntax inventory cover all three forms.`
  Commit: `See the child commits.`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.1`
  Status: `done`
  Goal: `Report retained counts for each selectable memory form.`
  Acceptance: `Count actual retained memories in module and design metrics, with each emitted definition counted once. Check flat and reused-child CLI and MCP outputs, and default missing fields in older documents to zero.`
  Verification: `2026-12-05. Schema 1.40 adds num_async_read_memories, num_byte_write_memories and num_true_dual_port_memories at both levels. CLI and MCP agree for each explicit form and for legacy, both flat and with one leaf reused four times. Independent counts from the emitted RTL match the four expected triples at both levels. The reused child contributes one block. The eight RTL outputs match d638ca73, and the reports match after accounting for the new counts, schema and resource IDs. Older metric objects deserialize with zero for each missing count. All 26 memory-related tests, six canonical exports, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.7.1 — count retained memory forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.2`
  Status: `done`
  Goal: `Gate generated memory forms through synthesis and inference.`
  Acceptance: `Require all three forms across construction strategies and verify observed read/write timing, clock sharing, and byte-enable groups in inferred memories. Check lint and both Yosys synthesis plans.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1`, `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2`
  Verification: `Both children passed their focused checks. All nine form/strategy cases at seeds 0 and 42 retained their requested form, passed four downstream acceptance columns and inferred the expected memory ports.`
  Commit: `See the two child commits.`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1`
  Status: `done`
  Goal: `Run a generated memory-form acceptance matrix.`
  Acceptance: `Select one case for each of the three forms under each construction strategy. Require the exact retained form in each unit. Run Verilator, both Yosys synthesis plans, and Icarus elaboration.`
  Verification: `2026-12-05. --memory-forms-gate generates nine 24-bit scenarios and uses retained block metrics to require one requested form per module. The focused test covers every pair and rejects missing coverage, absent memories and the legacy form. Gate flag serialization passes. Both seeds 0 and 42 accept all nine modules in Verilator, Yosys with and without ABC, and Icarus elaboration, with zero warnings, failures or coverage gaps. Pinned hygiene, all-targets and mdBook pass. The inferred-cell check belongs to .7d.7.2.2.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1 — gate generated memory forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2`
  Status: `done`
  Goal: `Verify inferred memory port timing and enables from the same matrix.`
  Acceptance: `Inspect the inferred memory cell output. Check clocking and port counts per form, shared clocks, read-first timing and byte-enable groups. Exercise a deliberate mismatched shape.`
  Verification: `2026-12-05. --memory-forms-gate reads one $mem_v2 after Yosys memory -nomap. At seeds 0 and 42, all 18 cases check one clocked write and one unclocked read, one clocked port each way with three distinct byte-enable groups, or two full ports on the shared clock, according to form. Registered ports use the rising edge, both read transparency and undefined-collision masks are zero, and the dual read addresses remain distinct. Focused controls reject a transparent or undefined registered read and aliased byte enables. Disabling Yosys rejects the inference gate. A resumed run replaces deliberately stale inference JSON. Pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2 — verify inferred memory ports`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.3`
  Status: `done`
  Goal: `Verify generated behavior and record the syntax inventory.`
  Acceptance: `Exercise generated clocked and continuous read timing, byte masks and dual writes against an independent simulator reference. Tie the current syntax inventory and book examples to emitted forms.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1`, `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2`
  Verification: `The current census distinguishes all three generated forms per module and preserves historical replay. The emitted modules pass the independent behavioral fixture in both simulators.`
  Commit: `See the two child commits.`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1`
  Status: `done`
  Goal: `Count memory spellings per module in the current syntax census.`
  Acceptance: `Concatenate the legacy memory files from seeds 0 and 1, each with a local mem_0 and one write. At 13400749 the census incorrectly records one dual-write form. Keep each memory identity local, detect the three explicit forms, and preserve the saved historical report.`
  Verification: `2026-12-05. Scanning the combined legacy pair now reports two memory modules and zero dual-write detections. Every other count matches 13400749. The census self-test guards both the repeated identifier case and all three spellings. Current scans count three asynchronous reads, three byte-write forms and three dual-write forms in the nine emitted files at each of seeds 0 and 42. The historical chapter renders byte-for-byte identically from the saved data. mdBook and live-doc checks pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1 — count local memory spellings`

- ID: `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2`
  Status: `done`
  Goal: `Verify all three generated forms against an independent behavioral reference.`
  Acceptance: `Generate three compatible modules through the CLI and run their defined behavior in Icarus and Verilator. Document the rerun and close the memory lane with the current syntax inventory.`
  Verification: `2026-12-05. The unchanged CLI outputs at seeds 2, 3 and 5 bind to the reference by named ports. Icarus and Verilator agree on 256 patterns, 16 collisions, 48 distinct-address double writes, 16 asynchronous changes, 32 enabled cases per mask and the final words at all four addresses. Giving A priority causes Icarus to reject pattern 4. The default authored fixture still passes in Icarus, and the book includes the verified rerun. mdBook and live-doc checks pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2 — test generated memory behavior`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e`
  Status: `done`
  Goal: `Hierarchy and elaboration forms.`
  Acceptance: `Generate if and case in the DUT lane, inline genvar, bare generate, positional override, non-ANSI ports, implicit, wildcard and positional connections, instance arrays, several modules in one file, gate primitives, no-port modules, defparam. Each is one opt-in surface. Most are renderings, so build them to feed CAPABILITY-PROPOSALS.1.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.1`, `CAPABILITY-BREADTH-EXPANSION.7e.2`, `CAPABILITY-BREADTH-EXPANSION.7e.3`, `CAPABILITY-BREADTH-EXPANSION.7e.4`, `CAPABILITY-BREADTH-EXPANSION.7e.5`, `CAPABILITY-BREADTH-EXPANSION.7e.6`, `CAPABILITY-BREADTH-EXPANSION.7e.7`, `CAPABILITY-BREADTH-EXPANSION.7e.8`, `CAPABILITY-BREADTH-EXPANSION.7e.9`, `CAPABILITY-BREADTH-EXPANSION.7e.10`, `CAPABILITY-BREADTH-EXPANSION.7e.11`, `CAPABILITY-BREADTH-EXPANSION.7e.12`
  Verification: `Each accepted hierarchy form is selectable in a normal DUT. CLI and MCP report the achieved syntax, and the focused gates verify output forms, instance arrays, primitives, portless children, defparam and grouped layout. The broader feature-set verification remains separately owned.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.12.4.2 — gate hierarchy syntax`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.1`
  Status: `done`
  Goal: `Emit DUT output assignments inside generate-if and generate-case regions.`
  Acceptance: `Expose direct, if and case output forms through CLI, config and MCP. A local constant selects the original output drivers in either branch, with a different unused branch. Preserve default seeded output, both selected branch values and hierarchical bindings. Verify the emitted syntax, simulator parity with direct assignments and downstream acceptance.`
  Verification: `2026-12-05. --output-generate-form selects direct, if or case through CLI, config and MCP. A local constant derived from the driven output count selects the original assignments. The unit test covers both values. Six cases agree across CLI/config/MCP and match direct assignments in Icarus, with 8 and 256 vectors for the flat cases and 16 for a three-module hierarchy per form. Verilator lint and both Yosys synthesis plans pass, and Yosys proves all six direct-control pairs equivalent. Flipping the selector in the one-output case emits zero-valued results that Icarus distinguishes from the direct control. The census finds five regions of each selected form and zero in direct controls. Legacy RTL, six canonical exports, 41 config tests, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.1 — emit DUT output generate forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.2`
  Status: `done`
  Goal: `Allow inline genvar declarations.`
  Acceptance: `Render applicable generated loops with an inline genvar. Retain the loop's bound, indexing and selected emission contract, and compare the two spellings through normal tool entry points.`
  Verification: `2026-12-05. --inline-genvar and JSON inline_genvar change only the declaration placement for generated replication loops. Flat and three-module hierarchical cases at seed 4 each select the single-level loop and the nested loop in separate runs. All four outputs match across CLI/config/MCP, and removing the option recovers the 2d45b384 bytes. In Icarus both flat cases match all 128 vectors, and both hierarchical cases match 1024 vectors. Verilator lint and both Yosys synthesis plans pass, and Yosys proves equivalence for all outputs of all four pairs. The census counts six inline declarations and zero in controls. Explicit false and no selected loops preserve the original spelling, and schema 1.42 echoes the field when enabled. The 41 config tests, six canonical exports, historical census replay, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.2 — declare genvars inline`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.3`
  Status: `done`
  Goal: `Allow bare generate constructs.`
  Acceptance: `Emit selected generate constructs with implicit generate regions where the language allows them. Verify nested scopes and elaborated behavior. Repair census accounting for nesting and block labels without an explicit region.`
  Verification: `2026-12-05. Removing the region delimiters from the seed 4 nested example exposed the old census defect: one nested loop and two labels became zero of each. The census now tracks the same block stack for each spelling and its self-test checks both spellings against a procedural control. --bare-generate removes only the outer delimiters and one indentation level in six cases: a single loop, a nested inline-genvar loop, both conditional selectors, the case default arm and a three-module hierarchy combining case and nested loops. CLI/config/MCP bytes agree. Icarus matches 128, 128, 8, 256, 8 and 1024 vectors and resolves both iterator constants by their original hierarchical paths. Verilator lint and both Yosys synthesis plans pass, and Yosys proves all six pairs equivalent. All 17 named blocks and both nested loops retain their census counts. Explicit false and no selected forms preserve their controls. The 41 config tests, output-arm test, six canonical exports, historical census replay, documented code snippet, pinned hygiene, all-targets and mdBook pass. Schema 1.43 echoes the new config key when enabled.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.3 — emit bare generate constructs`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.4`
  Status: `done`
  Goal: `Allow positional parameter overrides.`
  Acceptance: `Use declaration order, retain parameter values and compare actual widths with the named override form.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.4.1`, `CAPABILITY-BREADTH-EXPANSION.7e.4.2`
  Verification: `2026-12-05. Unknown, duplicate and out-of-range overrides now fail validation. Positional emission then places the existing width value in the declaration's first slot. Real depth-one and depth-two pairs have matching elaborated interfaces and behavior.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.4.2 — emit positional width overrides`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.4.1`
  Status: `done`
  Goal: `Validate an instance's override against its declared width parameter.`
  Acceptance: `Reproduce invalid parameter bindings through the public validator. Reject unknown names, duplicate overrides and values outside the declared range before checking connected widths. Preserve the resolved widths and RTL of valid designs.`
  Verification: `2026-12-05, reproduced at aefcc2c4 with an external Rust caller. Generate a seed 42 two-child width-parameterized design and keep its connections fixed. Add NOT_DECLARED, duplicate W, or narrow the selected child's allowed range to its default 5 while keeping an existing override of 8. Also add NOT_DECLARED to a generated child with no parameters. The old validator accepted all four, and Verilator rejected both unknown names and the duplicate. The new validator rejects all four with typed errors before emitting any RTL. The valid caller output is byte-identical. All six parameterized generator controls at depths one and two under the three construction strategies retain named bindings and byte-identical RTL. The 35 validator tests, six canonical exports, pinned hygiene, all-targets and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.4.1 — validate parameter bindings`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.4.2`
  Status: `done`
  Goal: `Render the existing width parameter override in its positional slot.`
  Acceptance: `Expose the positional spelling through CLI, config and MCP. Confirm that named and positional instances resolve to the same widths and behavior, including different specializations of one child definition.`
  Verification: `2026-12-05. The positional flag changes only the seven named overrides in two seed 42 designs, with three at depth one and four at depth two. CLI, config and MCP emit the same bytes. Yosys elaboration reports identical port declarations, connected widths and parameter values for all three and six resolved child interfaces respectively. One child definition at depth one specializes at 5, 7 and 8 bits on the corresponding instances. Icarus matches 1024 vectors per pair, Verilator lint and both Yosys synthesis plans pass, and Yosys proves every output equivalent. The census switches all seven named bindings to positional. Explicit false and no width bindings preserve their controls. The 41 config tests, emitter test with a 6-bit override and 8-bit default, six canonical exports, historical census replay, documented command, pinned hygiene, all-targets and mdBook pass. Schema 1.44 echoes the field when enabled.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.4.2 — emit positional width overrides`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.5`
  Status: `done`
  Goal: `Allow non-ANSI ports.`
  Acceptance: `Separate the port list and declarations while preserving order, direction, width and binding. Prove ordinary instantiation still reaches every port.`
  Verification: `2026-12-05. --non-ansi-ports moves exactly the existing declarations into the module body and leaves names in the same header order. Five seed 42 CLI/config/MCP pairs cover flat, clocked, width-parameterized hierarchy with positional overrides, packed structs and packed arrays. The DUT text compares exactly with the corresponding declaration-only transform. Yosys reports identical directions and widths across eight elaborated module interfaces including specialized children. A testbench uses positional associations for every top-level port, with 256 Icarus samples per flat pair and 1024 for the hierarchy. Verilator lint and both Yosys plans pass, and Yosys proves the paired outputs equivalent. The census switches six headers to non-ANSI and retains both aggregate counts after reading the body declarations. The control confirms a typed function argument does not count as a port. Explicit false preserves the ANSI control. The 41 config tests, six canonical exports, historical census replay, pinned hygiene, all-targets and mdBook pass. Schema 1.45 echoes the field when enabled.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.5 — emit non-ANSI ports`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.6`
  Status: `done`
  Goal: `Allow implicit, wildcard and positional connections.`
  Acceptance: `Expose each selectable association form with legal names and defined handling of open ports. Verify equivalent bindings across generated hierarchy.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.6.1`, `CAPABILITY-BREADTH-EXPANSION.7e.6.2`, `CAPABILITY-BREADTH-EXPANSION.7e.6.3`
  Verification: `All four styles are selectable through CLI, config and MCP. The three opt-in forms retain equivalent elaborated bindings and output behavior, as shown by their child leaves.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.6.3 — emit positional connections`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.6.1`
  Status: `done`
  Goal: `Emit implicit named associations for exact parent and formal names.`
  Acceptance: `Select implicit naming through the existing DUT entry points. Use shorthand only when the bound signal is the same identifier as the child port. Preserve explicit expressions, open outputs, and default named bytes. Verify elaboration and behavior in a generated clocked hierarchy.`
  Verification: `2026-12-05. Four seed 42 CLI/config/MCP pairs cover a clocked legacy hierarchy, a clocked recursive non-ANSI hierarchy, an unclocked hierarchy and a flat control. RTL matches an independent substitution of the exact bound same-name associations. Yosys reports identical bindings for all ten elaborated child instances. Icarus matches 256, 1024, 1024 and 256 samples respectively, with Verilator lint, both Yosys plans and equivalence passing in each case. The census finds 4 and 12 implicit associations in the two clocked cases. It counts the same four open outputs across the hierarchy pairs. The unclocked and flat controls and an explicit named override preserve the bytes from f9f3e58d. Schema 1.46 reports the active spelling. The 41 config tests, all-targets check, pinned hygiene, mdBook, census self-test, historical report replay and live-doc containment pass. The six canonical exports match byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.6.1 — emit implicit connections`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.6.2`
  Status: `done`
  Goal: `Allow wildcard instance connections with explicit nonmatching associations.`
  Acceptance: `Use .* once per eligible instance and preserve the explicit expressions and open outputs. Verify every elaborated binding against the named form.`
  Verification: `2026-12-05. Four seed 42 CLI/config/MCP pairs cover clocked legacy and recursive non-ANSI hierarchies, an unclocked hierarchy and a flat control. An independent instance-list transform and the census agree on eight wildcard associations replacing sixteen exact named bindings. The four open outputs retain explicit associations. A control added a same-name four-bit parent wire to the emitted clocked DUT. The explicit empty port stayed unconnected, and removing that one association made wildcard lookup bind all four bits. Yosys matched all ten elaborated child binding maps across the original pairs. Icarus matched 2,560 output samples. Verilator lint, both Yosys synthesis plans and Yosys equivalence passed for all four pairs. Named and implicit preserve the bytes from ebfdd784. Schema 1.47 reports the wildcard choice. The 41 config tests, all-targets check, pinned hygiene, mdBook, census self-test, historical report replay and live-doc containment pass. The six canonical exports match byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.6.2 — emit wildcard connections`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.6.3`
  Status: `done`
  Goal: `Allow positional instance connections.`
  Acceptance: `Use the child's emitted port order. Keep explicit empty slots for open outputs, including at the end of the list. Verify mixed widths and behavior through ordinary downstream elaboration.`
  Verification: `2026-12-05. Five CLI/config/MCP pairs cover a clocked legacy hierarchy, a clocked recursive non-ANSI hierarchy, a mixed-width hierarchy with a trailing open, positionally overridden child widths of 5, 7 and 8 bits, and a flat control. An independent transform reads each child header order and preserves all 77 positional slots, including seven open slots and two trailing opens. The census counts all 77. Yosys matched the actual nets and widths at every port of all fourteen elaborated child instances. Removing the middle empty slot in the clocked control shifts a four-bit connection to the wrong formal. Icarus matched 3,584 output samples across the five pairs. Verilator lint, both Yosys synthesis plans and Yosys equivalence passed throughout. The three previously implemented styles preserve the bytes from 2f6bf99c. Schema 1.48 reports the positional choice. The 41 config tests, all-targets check, pinned hygiene, mdBook, census self-test, historical report replay and live-doc containment pass. The six canonical exports match byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.6.3 — emit positional connections`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.7`
  Status: `done`
  Goal: `Allow instance arrays.`
  Acceptance: `Prove eligible arrayed bindings elaborate to the expected child count, input slices, output order and instance-local state.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.7.1`, `CAPABILITY-BREADTH-EXPANSION.7e.7.2`
  Verification: `Optional arrays preserve logical child identities, actuals, and independent state. Counts and names are queryable in schema 1.49, and the focused gate requires three array declarations and seven elements in its reference batch.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.7.2 — gate DUT instance arrays`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.7.1`
  Status: `done`
  Goal: `Emit optional instance arrays while retaining every element's logical identity and connections.`
  Acceptance: `Use a shared emitted-array plan for syntax, counts and element names. Verify positive elaborated bindings, sequential element traces, scalar fallbacks, and CLI/config/MCP parity.`
  Verification: `2026-12-05. Adjacent children with equal definitions, parameter values and wired output sets share a descending instance array (IEEE 1800-2017 §28.3.5). The ascending-range probe passes Icarus but triggers Verilator ASCRANGE. The descending control passes both and matches both element binding maps in Yosys. Five CLI/config/MCP pairs cover wildcard clocked arrays at seed 0, recursive non-ANSI positional arrays at seed 1, equal specialized widths at seed 7, unequal widths at seed 42, and a flat control. Yosys matched all 21 child bindings. The census and schema 1.49 count three array declarations and their seven elements across the positives. The name map resolves every element. All 4,352 Icarus output samples match, and 1,024 sampled pairs of internal registers match their scalar counterparts with independent state variation. Verilator lint, both Yosys plans, and Yosys equivalence pass. Directory stdout-equivalent emission and its manifest counts agree. The two controls remain scalar, as do neighbors with different open-port sets. The default and explicit false preserve RTL from e869e73c. All older structural and coverage facts match for the three positive pairs. The 41 config tests, all-targets check, pinned hygiene, mdBook, census self-test, historical replay and live-doc containment pass. The six canonical exports match byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.7.1 — emit DUT instance arrays`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.7.2`
  Status: `done`
  Goal: `Add a focused generated instance-array tool_matrix gate.`
  Acceptance: `Require measured arrays in the positive cases and verify expected count and acceptance with the existing downstream plans. Exercise the independent clocked element reference and publish the replay command in the mdBook.`
  Verification: `2026-12-05. --instance-arrays-gate checks emitted array counts in the first design of each scenario. Base seed 0 produces one array apiece with 2, 2 and 3 elements for the clocked, recursive and specialized positives. The incompatible-width control produces none. The census counts three declarations independently. All 16 Verilator, Yosys-without-ABC, Yosys-with-ABC and Icarus elaboration invocations pass without warnings. Base seed 1 reports three shape gaps despite clean downstream acceptance. A skipped Verilator request is rejected. The authored seed 0 fixture checks reset, inputs and independent four-bit element state over 1,024 cycles in both Icarus and Verilator. Reversing one concatenation fails the input check at cycle 1. The mdBook gives both simulator commands. Four gate-registry and report tests, all-targets, pinned hygiene, the mdBook gate and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.7.2 — gate DUT instance arrays`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.8`
  Status: `done`
  Goal: `Allow multiple module definitions in one emitted file.`
  Acceptance: `Group a complete design in stable order and retain the same modules, top and observable behavior through CLI and MCP.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.8.1`, `CAPABILITY-BREADTH-EXPANSION.7e.8.2`
  Verification: `Grouped directory files preserve the existing combined SystemVerilog bytes and expose the same relative path through CLI and MCP. Completed manifests remain readable after an artifact failure. The reusable packaging coverage is tracked with the hierarchy checks at .7e.12.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.8.2 — group DUT design files`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.8.1`
  Status: `done`
  Goal: `Preserve the completed records when an output element fails.`
  Acceptance: `Close and flush the manifest at the completed prefix, return the original element error when that succeeds, and preserve successful manifest bytes and the bounded-memory writer. Verify a real output failure and retry.`
  Verification: `2026-12-05. On ba114ad5, creating a directory at <out>/mod_42_0001.sv before a seed 42 --count 2 run writes mod_42_0000.sv and returns Is a directory with invalid manifest JSON. The writer returned before closing the array and object. It now writes those delimiters and flushes before returning the original element error. CLI failures on the first flat file, second flat file and second design preserve prefixes of 0, 1 and 1 complete records. Removing each owned blocker and retrying produces the same files and manifest bytes as the uninterrupted baseline. With host process readings available, --max-rss-mb 1 retains exit 99 with an empty valid manifest. Three manifest tests cover both successful shapes, error identity, exact complete prefixes and stopping at the failed element. All-targets, pinned hygiene and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.8.1 — keep failure manifests valid`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.8.2`
  Status: `done`
  Goal: `Package each hierarchical DUT in one opt-in SystemVerilog file.`
  Acceptance: `Write one stable file per design in directory output, with every manifest module mapped to it. Expose the same file path and RTL through MCP. Compare bytes, top, interfaces and behavior with the ordinary split output and verify multiple design names and retries.`
  Verification: `2026-12-05. --group-design-modules streams each hierarchy to designs/<top>.sv. CLI and config produce identical directory trees. Across three two-design runs, all 24 definition names, six top names, per-module and design metrics, and exact ordered SV bytes agree with split output. Cases cover clocked wildcard arrays, recursive non-ANSI positional arrays, and specialized width overrides. Verilator lint and both Yosys synthesis plans pass, and split and grouped Icarus runs match all 6,144 samples. The census sees six multi-module files and none among the split files. The first design of each case matches the CLI stream and the MCP SV resource. MCP generate and schema 1.50 introspection report the actual relative path. A second-file failure keeps the first design record and retries byte-identically in each case. Mixed-layout reuse preserves the old per-module files and the current manifest identifies grouped files. Flat and default file bytes match 7c374fdd. The 41 config tests, all-targets, pinned hygiene, mdBook, census self-test, historical replay and live-doc containment pass. The six canonical exports match byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.8.2 — group DUT design files`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.9`
  Status: `done`
  Goal: `Allow gate primitives.`
  Acceptance: `Emit supported primitives with legal scalar terminals or lane splits and verify the corresponding Boolean truth tables.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.9.1`, `CAPABILITY-BREADTH-EXPANSION.7e.9.2`
  Verification: `Scalar primitives and generated scalar lanes preserve selected bitwise drivers. Introspection counts both source declarations and elaborated lanes. The focused gate requires measured scalar and vector forms and the same-seed expression control, with an independent truth-table fixture.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.9.2 — gate bitwise primitives`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.9.1`
  Status: `done`
  Goal: `Emit optional scalar and vector bitwise gate primitives.`
  Acceptance: `Preserve original drivers and widths for and, or, xor and not. Keep previously selected structured forms and symbolic-width modules on their existing paths. Expose actual declaration and element counts through introspection and compare primitive and expression behavior.`
  Verification: `2026-12-05. Icarus and Verilator accept descending primitive arrays, but Yosys reports unsupported primitive cell arrays. A generate loop of scalar primitives passes all three and matches 4,096 Boolean vectors plus an X/Z control. Five CLI/config/MCP pairs cover scalars, all four vector operators, structured function/task coexistence, recursive clocked bare/inline loops, and a symbolic-width fallback. A separate parse of the original expression wires and assignments matches the emitted terminals at all 42 declaration sites, including 19 constant-bit casts and 155 elaborated lanes. Module and design metrics match the independent counts in schema 1.51. Icarus matches 4,100 output samples, and Verilator, both Yosys plans and Yosys equivalence pass. The initial word-level recursive proof left two matches unproven because Yosys had simplified one form to a direct bit alias. Lowering each side with proc; flatten; async2sync; opt; techmap; opt, then equiv_make and equiv_simple -seq 2, proves all 948 matches under equiv_status -assert. Changing that OR constant bit fails the proof at the same top output bit. Default and symbolic-width bytes match 007f47a0. The 41 config tests, all-targets, pinned hygiene, mdBook, census self-test, historical replay and live-doc containment pass. The six canonical exports match byte for byte.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.9.1 — emit bitwise primitives`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.9.2`
  Status: `done`
  Goal: `Add a focused gate for emitted bitwise primitives.`
  Acceptance: `Require measured scalar and vector Boolean primitive coverage and exercise the downstream tools. Publish a reproducible Boolean reference and controls.`
  Verification: `2026-12-05. --gate-primitives-gate at base seed 0 requires declaration/lane pairs 3/3, 5/20 and 0/0 for scalar, vector and same-seed expression control. All 12 Verilator, Yosys-without-ABC, Yosys-with-ABC and Icarus elaboration invocations pass without warnings. The shifted-seed control accepts through the tools and fails with two count gaps. The gate rejects a skipped Yosys run. The authored vector test checks all five primitive-driven wires and outputs for all 4,096 binary vectors in Icarus and Verilator, plus the X/Z input in Icarus. The Icarus expression control passes the same reference. Changing the AND primitive to OR fails at vector 000. The shared count-report check preserves the four-scenario instance-array gate. The mdBook gives the replay. Four gate registry and report tests, all-targets, pinned hygiene and mdBook pass. Shortening two CLI list entries keeps the User Guide tool-matrix section under its existing per-part limit.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.9.2 — gate bitwise primitives`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.10`
  Status: `done`
  Goal: `Allow no-port modules.`
  Acceptance: `Define how a no-port module participates in a normal DUT artifact and verify its selected spelling and elaboration.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.10.1`, `CAPABILITY-BREADTH-EXPANSION.7e.10.2`
  Verification: `The normal DUT path emits one optional portless leaf with verified empty bindings and preserved behavior. The focused gate requires both emitted forms in two hierarchies and zero in both controls.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.10.2 — gate portless DUT children`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.10.1`
  Status: `done`
  Goal: `Add an optional portless child to ordinary DUT hierarchy.`
  Acceptance: `Emit one empty module and an empty instance association list. Keep the top interface, planned children and seeded DUT behavior intact. Report actual source counts and expose the instance through CLI and MCP.`
  Verification: `2026-12-05. Clocked wildcard arrays, recursive non-ANSI positional arrays and specialized width overrides each add one header and one zero-binding instance. Four CLI/config/MCP pairs agree on RTL and schema 1.52. MCP input bindings and output provenance report the portless role and empty lists. Yosys sees the new cell and unchanged top ports, both synthesis plans pass, and Verilator lint accepts. Icarus elaborates the real child and matches 3,072 defined samples with the controls. Omitting the child definition makes each selected design fail elaboration. The independent census and both metric levels agree on one header and instance per selected hierarchy and none in the controls. Removing the added definition and declaration restores the old RTL bytes. Six tops across two-design runs retain their names and module bytes aside from the same additions, and grouped files agree with split output. The flat run stays byte-identical. All-targets, pinned hygiene, mdBook, the 238-detector self-test and historical replay pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.10.1 — emit portless DUT children`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.10.2`
  Status: `done`
  Goal: `Add a focused gate for portless DUT children.`
  Acceptance: `Check the generated header and empty connection form on the normal downstream tool plans, with matched hierarchy and flat controls.`
  Verification: `2026-12-05. --no-port-modules-gate at base seed 0 requires header and instance pairs 1/1 for clocked and recursive positives and 0/0 for the disabled hierarchy and flat control. An independent census agrees per scenario. Removing the extra definition and declaration restores the matched clocked source bytes. All sixteen Verilator, Yosys-without-ABC, Yosys-with-ABC and Icarus elaboration invocations pass without warnings. Skipped Yosys is refused. The shared count check preserves both existing array and primitive gates. The shifted-seed primitive control passes all tools and still fails with two count gaps and lane-specific diagnostics. Five gate registry and report tests, all-targets, pinned hygiene, book and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.10.2 — gate portless DUT children`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.11`
  Status: `done`
  Goal: `Allow defparam overrides.`
  Acceptance: `Emit a valid instance path and parameter binding and compare elaborated values with direct overrides through the supported tool plans.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.11.1`, `CAPABILITY-BREADTH-EXPANSION.7e.11.2`
  Verification: `2026-12-05 probe. A width-4 child normally gets W=6 in both members of u[1:0]. The direct array passes all tools. With defparam u[1].W = 6 and u[0].W = 6, Icarus checks 4,096 expected outputs, Verilator 5.054 rejects arrayed defparam, and Yosys cannot resolve the indexed target. Omitting the index fails to specialize the array in all three. The same overrides on scalar child names elaborate at six bits through all three, and Icarus passes 4,096 samples. Per IEEE 1800-2017 §23.10.1 the option uses the actual scalar instance path for every converted binding. The focused gate checks both the scalar width overrides and their interaction with arrays.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.11.2 — gate defparam overrides`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.11.1`
  Status: `done`
  Goal: `Render validated width bindings as scalar defparam statements.`
  Acceptance: `Expose the setting through CLI, config and MCP. Preserve all resolved values and ports. Use scalar declarations for overridden instances while allowing other compatible siblings to form arrays. Verify the syntax, elaborated values, behavior and actual counts.`
  Verification: `2026-12-05. Six CLI/config/MCP pairs agree on SystemVerilog and schema 1.53. The census and both metric levels count three overrides from the named control, six in recursive non-ANSI hierarchy with positional overrides, five for previously grouped children and two in a mixed hierarchy. Yosys resolves all 16 values and port widths with the same open-output status as direct elaboration. The equal-width bound array becomes scalar, and a mixed design keeps its unbound array beside the two scalar overrides and portless leaf. Both controls keep their original bytes, including a clocked unparameterized array. Verilator, both Yosys plans and Icarus accept all four selected designs without warnings, and 4,096 defined samples match the direct references. Changing the first width from five to six fails Verilator on the port width. Defaults match ba62db75, the census history rerenders byte-for-byte, and all-targets, pinned hygiene, mdBook and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.11.1 — emit defparam overrides`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.11.2`
  Status: `done`
  Goal: `Add the focused defparam acceptance gate.`
  Acceptance: `Require actual source overrides, a matching direct-override control and the combined instance-array setting in a reproducible tool_matrix run.`
  Verification: `2026-12-05. --defparam-gate at base seed 0 requires statement and array pairs 3/0, 5/0, 0/1 and 2/1. The source census agrees per case, and the same-seed scalar and direct array designs reproduce the RTL already compared at .7e.11.1. Verilator, Yosys without and with ABC, and Icarus accept all 16 positive-run invocations without warnings. The shifted seed passes tool acceptance but fails the gate with two specific array and override count gaps. The gate rejects skipped Verilator. The existing instance array, primitive and portless gates still pass through the shared scenario builder. Five gate registry and report tests, all-targets, pinned hygiene, book and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.11.2 — gate defparam overrides`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12`
  Status: `done`
  Goal: `Complete emitted-form metrics and focused tool_matrix coverage for the earlier hierarchy syntax slices.`
  Acceptance: `After .7e.11, expose actual emitted generate, genvar, width-override, header and association syntax from the rendering decisions through CLI and MCP introspection. Tie focused tool_matrix cases to those counters and the grouped file packaging at .7e.8. Use the syntax census as an independent comparison. Keep broader feature-set verification separate.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.12.1`, `CAPABILITY-BREADTH-EXPANSION.7e.12.2`, `CAPABILITY-BREADTH-EXPANSION.7e.12.3`, `CAPABILITY-BREADTH-EXPANSION.7e.12.4`
  Verification: `On e869e73c the seed 42 hierarchy in the mdBook instance-connections example emits two wildcard associations and the CLI report echoes the style request without an achieved count. Schema 1.56 reports two wildcard tokens for that design and exposes the other emitted forms in module and design metrics. The census independently agrees with the new counts. The focused hierarchy gate requires all earlier syntax forms and verifies the actual grouped source against its split counterpart.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.12.4.2 — gate hierarchy syntax`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12.1`
  Status: `done`
  Goal: `Report emitted conditional generate, inline genvar and bare construct syntax.`
  Acceptance: `Use the rendering selection for module and design counts. Distinguish single, nested and primitive-lane loops and omit conditional blocks without output drives. Compare CLI and MCP reports with an independent census and leave the RTL bytes unchanged.`
  Verification: `2026-12-05. Nine CLI/config/MCP cases agree on schema 1.54 and reproduce their 383959ca RTL byte for byte. The independent census agrees with all twelve module counts and the design total. The cases produce one output if, four output cases, ten inline genvars and thirteen bare constructs. They cover explicit and bare replication, both conditional forms, nested loops in a three-module hierarchy plus a portless child, and wide and scalar gate primitives. The configured direct and zero-output controls report zero for all four fields. In the hierarchy, the three output case constructs and two nested loops give five bare constructs. All-targets, pinned hygiene, mdBook and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.12.1 — count emitted generate syntax`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12.2`
  Status: `done`
  Goal: `Report emitted non-ANSI headers and direct parameter override forms.`
  Acceptance: `Count actual headers and named or positional override declarations in CLI and MCP. Cover arrays, defparam and portless controls through the same rendering selection.`
  Verification: `2026-12-05. Seven CLI/config/MCP cases retain the exact 47a8d7f4 RTL bytes. The census agrees with twelve per-module reports and all design totals. The samples emit seven non-ANSI headers, three named override declarations and six positional override declarations. A shared override with three array elements counts once, and the defparam case has zero inline overrides. ANSI, empty and portless headers give zero non-ANSI counts. A validated control-only wrapper test counts its descendant-driven clock and reset header. CLI --metrics, eight split and grouped directory manifests, and four tool_matrix design reports all agree with the corresponding definition lookup and independent census. Both focused Rust tests, all-targets, pinned hygiene, mdBook and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.12.2 — count headers and overrides`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12.3`
  Status: `done`
  Goal: `Report emitted child port association forms.`
  Acceptance: `Count implicit named, wildcard and positional associations from the actual connections selected for rendering, including grouped instances and open slots. Check per-module and design results and the seed 42 example against the census.`
  Verification: `2026-12-05. Eight CLI/config/MCP cases reproduce f9a74e75 RTL exactly. The census and open-slot scan agree on all 26 definitions and design totals in schema 1.56. The seed 42 clocked DUT reports four implicit connections or two wildcard tokens. The grouped clocked case counts three wildcard tokens across its three declarations. The trailing-open design reports 12 positional slots with one open, and the recursive non-ANSI array design reports 57 positional slots with seven open. The ordinary named, no-match wildcard and flat controls report zero for the new fields. CLI --metrics and both manifest layouts agree for the seed 42 wildcard case. All four existing instance-array gate reports agree with the census and pass their 16 downstream checks. All-targets, pinned hygiene, book and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.12.3 — count emitted connections`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12.4`
  Status: `done`
  Goal: `Gate the earlier hierarchy syntax cases and the grouped file layout.`
  Acceptance: `Require actual source counts, run focused downstream checks, and verify that the grouped layout emits all definitions under one relative path with the same accepted top.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1`, `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2`
  Verification: `Grouped tool_matrix output uses one physical file per design and preserves module metrics and resume. The nine-case gate asserts source counts and exact grouped and split parity through the ordinary entry point.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7e.12.4.2 — gate hierarchy syntax`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1`
  Status: `done`
  Goal: `Honor grouped DUT layout in tool_matrix preparation and resume.`
  Acceptance: `Pass one combined source to downstream adapters and attach every definition's metrics to that relative file. Preserve split output and hash physical files in checkpoints. Verify grouped bytes against the ordinary generator and exercise fast and checked resume.`
  Verification: `2026-12-05. The grouped scenario test saves two designs under distinct designs/<top>.sv paths. Each file equals the ordinary combined DUT bytes. All definitions map to their shared file, each checkpoint holds one matching source hash, no split sources appear, and Icarus elaborates both grouped DUTs. Fast resume and checked regeneration produce the same reports. An altered grouped source and a changed layout are rejected without overwriting the existing source. The split instance-array gate accepts all 16 tool runs and matches the prior 13 SV files and four manifests exactly. Grouped resume, split fast resume, design manifest, all-targets, pinned hygiene, book and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1 — group matrix DUT sources`

- ID: `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2`
  Status: `done`
  Goal: `Add the focused hierarchy syntax and grouped output gate.`
  Acceptance: `Require actual earlier syntax counts and compare a grouped design with its same-seed split control. Run all four ordinary tool checks and independently measure the expected constructs.`
  Verification: `2026-12-05. --hierarchy-syntax-gate at base seed 0 checks eleven actual counters across nine cases. The census agrees across 19 physical SV files. The grouped file holds the same three definitions, top, order, metrics and bytes as the same-seed split and ordinary CLI controls. All 36 Verilator, Yosys-without-ABC, Yosys-with-ABC and Icarus checks pass without warnings. The shifted-seed run passes the tools and fails one coverage check for ten positional slots with three open instead of twelve with one open. Skipped Yosys is refused. The focused unit test changes the grouped source while keeping the same reports and verifies the source comparison rejects it. Six focused tests, all-targets, pinned hygiene, book and live-doc containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2 — gate hierarchy syntax`

- ID: `CAPABILITY-BREADTH-EXPANSION.7f`
  Status: `done`
  Goal: `Logical, reduction and comparison operators.`
  Acceptance: `&&, ||, negated reductions, xnor, === and !==. === needs care: with no X in a design it equals ==, so say what it exercises.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7f.1`, `CAPABILITY-BREADTH-EXPANSION.7f.2`
  Verification: `2026-12-05. Delivered eight typed expression kinds behind one default-off CLI/config/MCP probability. The settled gate names and count agree with the source census. All four downstream checks accept the focused strategy matrix, and the standalone expression witness verifies four-state semantics. Case equality and inequality remain distinct through Yosys front-end lowering even on the binary-input corpus.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7f.2 — gate extended logic operators`

- ID: `CAPABILITY-BREADTH-EXPANSION.7f.1`
  Status: `done`
  Goal: `Generate and count typed logical, negated reduction, XNOR and case comparison operators.`
  Acceptance: `Add one default-off CLI/config/MCP probability and use stable per-kind metrics. Logical operands test the entire vector. Reductions and comparisons return one bit, binary XNOR preserves width, and case comparisons preserve the exact HDL operator. Keep default seeded RTL unchanged. Exercise ordinary DUTs, helper emission and representative four-state inputs through the tools.`
  Verification: `2026-12-05. Six CLI/config/MCP cases match byte for byte and counts agree with the source census. All 24 Verilator, Yosys-without-ABC, Yosys-with-ABC and Icarus runs pass. Seed 42 retains 167 gates across all eight kinds, including the same counts with function and task projections. MCP node_drivers confirms the typed arities and widths, with 12 mixed-width logical connectives. The grouped design reports 16 retained gates across definitions. The old binary, omitted setting, explicit zero and old config agree for all six cases. Six canonical outputs match earlier exports. A witness using the generated expressions passes 4,096 four-state pairs in Icarus. Changing case equality to ordinary equality or reducing each operand to just its low bit fails. The IR shape check, config contract tests, pinned hygiene and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7f.1 — emit extended logic operators`

- ID: `CAPABILITY-BREADTH-EXPANSION.7f.2`
  Status: `done`
  Goal: `Add the focused expression operator tool gate.`
  Acceptance: `Pin coverage of each retained operator, verify tool acceptance and demonstrate a negative coverage control. Inspect the pre-optimization cell kinds and record which four-state behaviors are covered by the simulator witness.`
  Verification: `2026-12-05. --extended-logic-gate at base seed 42 retains all eight operations in each strategy. The six DUTs pass all 24 Verilator, Yosys and Icarus checks without warnings. Sequential, Shuffled and Interleaved retain 230, 246 and 317 gates. The independent census and pre-optimization Yosys cell-to-signal mapping agree for all 793 operators. Case equality and inequality produce 23 $eqx and 23 $nex cells. Substituting == and != removes both cell kinds from the first Sequential DUT. The logical connectives map to $logic_and and $logic_or, XNOR to $xnor and $reduce_xnor, and NAND and NOR reductions to the corresponding reduction followed by $logic_not. The focused test detects a single missing case comparison and the disabled family. Skipped Yosys is refused. The separate .7f.1 witness covers 4,096 pairs containing binary, X and Z values.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7f.2 — gate extended logic operators`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g`
  Status: `done`
  Goal: `Data types: enum, FSM states as enum, two-state types, packed multi-dim, union packed.`
  Acceptance: `Keep enum assignments legal by construction, since Icarus demanded a cast on a ternary that the others took. This overrides the roadmap note that enums add no stress value, so correct that note. Two-state types change what a value can be, so decide how they meet 4-state tools and differential simulation.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7g.1`, `CAPABILITY-BREADTH-EXPANSION.7g.2`, `CAPABILITY-BREADTH-EXPANSION.7g.3`, `CAPABILITY-BREADTH-EXPANSION.7g.4`, `CAPABILITY-BREADTH-EXPANSION.7g.5`, `CAPABILITY-BREADTH-EXPANSION.7g.6`, `CAPABILITY-BREADTH-EXPANSION.7g.7`
  Verification: `2026-12-05. Delivered FSM and case enums, packed bit and native integer outputs, direct packed-array ports and equal-width packed output unions. Each emission slice has its own tool and semantic checks. The final gate retains 28 declarations in nine cases, agrees with physical source, and records warning-free acceptance in all four columns. The mdBook records the independent Icarus checks and the scope of binary differential simulation.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7g.7 — gate ordinary data types`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.1`
  Status: `done`
  Goal: `Emit typed enum state for generated FSMs.`
  Acceptance: `Add a default-off CLI/config/MCP option. Preserve the existing binary, one-hot and Gray values, reset, transitions and Moore or Mealy output behavior. State assignments use members or variables of the same enum. Count actual enum declarations, expose state declaration kind in FSM provenance, verify same-seed simulation and tool acceptance, and update the outdated roadmap conclusion.`
  Verification: `2026-12-05. Seven CLI/config/MCP artifacts agree exactly. The baseline, prior binary and config omitting the new field agree in every case. The enum and baseline variants use identical sized values and identical code outside the type/constant declarations. Binary seed 4, Gray seed 0 and one-hot seed 2 each pass Moore and Mealy checks, with 12,300 paired Icarus state/output observations including X and Z on the selector. The grouped seed 7 design reports two retained enum types across three definitions. All 28 acceptance runs pass across Verilator 2012, 2017 and 2023 modes, both Yosys synthesis plans and Icarus. The one-bit seed 12 state passes all three tools. Icarus requires a cast in both the integer and ternary assignment controls, with Verilator and Yosys accepting the ternary. FSM provenance and default config tests, pinned hygiene and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.1 — emit enum FSM states`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.2`
  Status: `done`
  Goal: `Generate a non-state enum datapath form.`
  Acceptance: `Choose members by construction, surface actual enum declarations through CLI and MCP, and prove that the typed selection retains its defined output behavior across the available tools.`
  Verification: `2026-12-05. Four CLI/config/MCP pairs agree on RTL bytes, actual declarations and node provenance. Parallel and priority seed 42 DUTs emit four enums each. The scalar seed 7 DUT emits two and uses one enum member for repeated values. The grouped DUT emits 18 across three definitions. All 16 Verilator, Yosys and Icarus checks pass. The four DUTs match the same result expressions rendered as packed logic for all 52 four-state input combinations. Icarus rejects changing a member assignment to an untyped literal. A 129-bit DUT passes all three tools, and the parameterized control reports zero enum results. The old binary, omitted option and old config agree byte for byte. Disabled case selection keeps its bytes. The emitter and config contract tests, pinned hygiene and mdBook pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.2 — emit enum case results`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.3`
  Status: `done`
  Goal: `Emit two-state packed bit declarations in an ordinary DUT.`
  Acceptance: `Define the boundary between two-state and four-state signals. Prove binary-input behavior and independently measure the X/Z conversion where the declaration is selected. Publish actual counts and the differential simulation scope.`
  Verification: `2026-12-05. Five CLI/config/MCP cases agree on exact SV bytes and 19 actual bit output declarations. Replacing just those declarations with logic restores the prior artifact in each case. The disabled option and old config retain the bytes of 79520295. The aggregate output and portless module both count zero. All 20 Verilator, Yosys and Icarus tool runs pass. Three Icarus pairs cover all 516 four-state vectors at the selected widths, including X and Z at a scalar pass-through output. Changing the selected declarations back to logic fails all three conversion checks. The grouped pair agrees on all 64 binary vectors. The ordinary differential harness compares 832 defined output tokens over four 64-sample runs, including parameterized non-ANSI and grouped forms. Verilator builds use one worker. All six canonical RTL exports match the signed-metrics baseline. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.3 — emit two-state outputs`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.4`
  Status: `done`
  Goal: `Add byte, shortint, int, longint and integer declarations.`
  Acceptance: `Measure tool behavior for each native width and value domain. Preserve the chosen arithmetic signedness, expose counts for actual declarations, and document tool and simulation scope.`
  Verification: `2026-12-05. Ten CLI/config/MCP cases agree on exact SV and 18 native output declarations. Removing the native declarations recovers the prior RTL including signed datapath expressions. Omitted config and the packed override reproduce 85023d57. The width mismatch, symbolic-width and aggregate controls report zero native declarations. In a grouped design six ordinary integer outputs coexist with six parameterized bit outputs, counted across definitions, and the portless child counts zero. All 28 Verilator, Yosys and Icarus checks pass. Five generated pass-through DUTs prove native widths, unsigned extension, and the documented X/Z domain over 25 stimulus vectors in Icarus. Each of the five signedness mutations and five domain mutations fails its associated assertion. Seven ordinary differential runs compare 1,152 defined output tokens over 448 binary vectors with zero masks. Verilator builds use one worker. Six canonical RTL exports match their baseline. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.4 — emit native integer outputs`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.5`
  Status: `done`
  Goal: `Emit direct packed multidimensional declarations.`
  Acceptance: `Preserve bit order and width against the typedef form, expose actual counts, and verify array indexing and tool acceptance.`
  Finding: `At 2ffd14ce, seed 42, hierarchy depth 1, two library children, fixed 2-bit ports, two inputs and outputs, max depth 1, flop probability 0, both aggregate probabilities 1, and non-ANSI headers, Icarus rejects all eight flat named bindings to the two instantiated child definitions. Library generation assigns aggregate layouts before the final design-level instantiated-module guard. This leaf repairs the blocker before checking either aggregate spelling through hierarchy. Preserve the seeded construction draws and the published non-instantiated projection contract.`
  Verification: `2026-12-05. Eight CLI/config/MCP cases agree on exact SV and eight direct declarations. Both header styles preserve two dimensions and indexed aliases. Scalar, struct, disabled and parameterized cases have zero direct declarations and keep the prior bytes. Icarus compares both spellings over 512 four-state vectors plus 128 binary vectors, and rejects reversing the outer range in the pass-through witness. Verilator, both Yosys plans and Icarus accept all 16 direct-form operations. Eight dual-simulator runs compare 512 defined output tokens at 64 vectors per run with zero masks. Verilator builds use one worker. The hierarchy repair keeps all three canonical signatures, restores semantic signatures for two flat children, and compiles the typedef and direct forms. The former eight missing-port errors also reproduce with the struct projection and the repaired struct design elaborates. The one grouped source equals the three ordered split sources and CLI output, and both file layouts elaborate in Icarus. The six canonical RTL exports match their baseline. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.5 — emit direct packed array ports`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.6`
  Status: `done`
  Goal: `Emit ordinary equal-width packed unions.`
  Acceptance: `Select a shape with a single writer and explicit equal member widths. Preserve the bit mapping, count declarations, and verify independent member reads and tool acceptance.`
  Verification: `2026-12-05. Six CLI/config/MCP cases agree on source bytes and 19 packed output unions. Removing the declaration and routing each member read directly to its source recovers the prior bytes. Direct, non-ANSI generate-if, parameterized generate-case, scalar, native output and grouped packed array cases pass all 24 Verilator, Yosys and Icarus operations. Independent Icarus member reads check equal size, original four-state bits and signed or unsigned extension in 4,612 vectors, including 4,096 at a non-default parameter width. The unequal member width fails compilation and the changed writer fails the bit mapping check. Six ordinary dual-simulator runs agree on 768 unmasked output tokens. Verilator builds use one worker. The grouped portless child contributes zero declarations, and the emitter test verifies one writer in the selected branch even with a competing input prefix. The six canonical RTL exports match their baseline. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.6 — emit packed output unions`

- ID: `CAPABILITY-BREADTH-EXPANSION.7g.7`
  Status: `done`
  Goal: `Gate the accepted data type forms through the downstream tools.`
  Acceptance: `Require actual retained forms, per-tool criteria, negative coverage controls and a book replay. Record four-state semantic limits beside the executable checks.`
  Verification: `2026-12-05. The executable mdBook command at base seed zero passes all 36 operations on nine cases, with zero warnings and gaps in Verilator, Yosys without ABC, Yosys with ABC and Icarus compilation. The first artifacts' 28 declarations agree with both expected metrics and independent source counts, including the grouped source. The gate refuses both skip options. Base seed 1 still passes the tools and fails coverage with six case enums instead of four and one direct array port instead of two. The focused tests detect replacing integer with int and make a warned Icarus column fail. The first commit check caught a missing report flag. The report contract test and release replay pass with data_types_gate recorded. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass. Four-state witnesses remain documented beside the binary and acceptance scope.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7g.7 — gate ordinary data types`

- ID: `CAPABILITY-BREADTH-EXPANSION.7h`
  Status: `done`
  Goal: `Elaboration-time and combinational system functions.`
  Acceptance: `$clog2 and $bits at elaboration, with constant arguments where needed, as the probe found; $countones, $onehot and similar as combinational functions.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7h.1`, `CAPABILITY-BREADTH-EXPANSION.7h.2`, `CAPABILITY-BREADTH-EXPANSION.7h.3`
  Verification: `2026-12-05. Delivered output and power table width queries and three combinational bit queries. The final gate retains 187 calls across four ordinary DUTs with clean acceptance in all four tool columns. The preceding slices independently check specialization, bit-query widths and four-state results.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7h.3 — gate system functions`

- ID: `CAPABILITY-BREADTH-EXPANSION.7h.1`
  Status: `done`
  Goal: `Size ordinary output forwarding wires with $bits and surface retained elaboration-time width queries.`
  Acceptance: `Use a structurally known argument and preserve output behavior in concrete and specialized DUTs. Count actual $bits widths and the existing $clog2 calls on guarded power tables. Prove matching HDL behavior with the installed tools.`
  Verification: `2026-12-05. Six CLI/config/MCP cases match exact RTL and metrics. The independent census finds 19 $bits and two $clog2 queries. Substituting original forwarding and union widths recovers the prior bytes. Scalar, non-ANSI specialized union, native, power table and grouped packed array combinations pass all 24 Verilator, Yosys and Icarus operations. Icarus compares 4,356 four-state vectors and catches replacing $bits with the original fixed width at a specialized W of 3. Six ordinary dual-simulator runs agree on 768 unmasked output tokens. Verilator builds use one worker. Disabled configurations preserve 028d75de RTL, and the power case reports both pre-existing $clog2 queries even with output width queries disabled. Census self-test passes. The six canonical RTL exports match their baseline. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7h.1 — emit output width queries`

- ID: `CAPABILITY-BREADTH-EXPANSION.7h.2`
  Status: `done`
  Goal: `Emit $countones, $onehot and $onehot0 in ordinary combinational cones.`
  Acceptance: `Preserve operand and result widths, report retained expressions, and verify binary and four-state behavior independently.`
  Verification: `2026-12-05. Seven CLI/config/MCP cases match exact RTL and metrics, including prior bytes when disabled or when a parameterized leaf takes its own constructor. Sequential seed 42, Shuffled seed 43 and Interleaved seed 42 retain 29, 70 and 84 queries spanning all three names. Function and task variants each retain 84, and group seed 7 retains 133 across three definitions. The independent census counts 208 countones, 122 onehot and 154 onehot0, matching metrics. All 28 Verilator, Yosys and Icarus checks pass. Icarus evaluates the actual 21 retained kind-and-operand-width forms over 262,128 four-state vectors. Changing onehot to onehot0 fails at the zero population. The ordinary cross-simulator path compares 1,536 unmasked binary output tokens across direct, function and task variants. Verilator builds use one worker. MCP node drivers independently report one operand and the natural result width for each of the 84 Interleaved queries. Focused shape, config and census tests pass. The six canonical RTL exports match their baseline. Pinned all-target checking, formatting, Clippy, mdBook build and doctests, and live-document containment pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7h.2 — emit combinational bit queries`

- ID: `CAPABILITY-BREADTH-EXPANSION.7h.3`
  Status: `done`
  Goal: `Gate retained elaboration-time and combinational system functions.`
  Acceptance: `Compare actual source and metrics, require the installed tool columns, and demonstrate a negative coverage control and a book replay.`
  Verification: `2026-12-05. The exact mdBook command at base seed zero reports system_functions_gate and zero coverage gaps. Two bits and two clog2 calls survive in the width case. Sequential, Shuffled and Interleaved retain 29, 70 and 84 bit queries respectively. All 187 actual source calls match the first artifact metrics and all 16 Verilator, Yosys and Icarus operations are warning-free. The changed onehot predicate fails the independent source count. Base seed 1 still passes the tools and reports four coverage gaps, including one missing clog2. Both skip flags are refused. The existing data types book replay still accepts all 36 operations through the shared check. The focused gate tests and report contract pass. The first commit attempt caught the guide listing two options on one line. The separate option entries pass exact parity and live-document containment. The gate checks tool acceptance and retained calls. The preceding leaves own the separate semantic witnesses.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7h.3 — gate system functions`

- ID: `CAPABILITY-BREADTH-EXPANSION.7i`
  Status: `done`
  Goal: `Preprocessor and attributes.`
  Acceptance: `Wrap existing output with directives and macros and preserve its behavior. Attach synthesis attributes where they leave the generated design valid. Keep output deterministic, and give includes a portable artifact contract.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7i.1`, `CAPABILITY-BREADTH-EXPANSION.7i.2`, `CAPABILITY-BREADTH-EXPANSION.7i.3`, `CAPABILITY-BREADTH-EXPANSION.7i.4`, `CAPABILITY-BREADTH-EXPANSION.7i.5`
  Verification: `2026-12-06. Delivered local assignment macros, compilation directive blocks, synthesis keep attributes and portable companion includes. The final gate retains 20 assignment macro invocations, four includes, five complete directive blocks and five keep attributes. All 12 tool operations pass without warnings. The component leaves own the original RTL comparisons, relocation proof, and behavioral checks. The secondary diagnostic export dependency repair remains tracked in .9.`
  Commit: `Closed by CAPABILITY-BREADTH-EXPANSION.7i.5 — gate preprocessor forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7i.1`
  Status: `done`
  Goal: `Render ordinary DUT output assignments through locally defined macros.`
  Acceptance: `Expose a default-off CLI/config/MCP option. Exercise direct and nested macros and conditional preprocessing, undefine local names, count actual invocations and prove that preprocessing recovers the original output assignments.`
  Verification: `2026-12-06. Five cases match exact CLI/config/MCP sources and introspection. They retain 2 short-alias, 2 nested, 6 direct, 6 specialized and 16 grouped invocations. The metrics and independent token census agree on all 32. The raw sources recover the prior assignments when macro definitions are removed and their invocations are replaced. Icarus preprocessing independently recovers every nonblank line of the disabled source in six runs, including the split hierarchy and the exact mdBook example. The portless child has zero invocations. A sentinel after the sources confirms that all five macro names are undefined. Removing the base keyword changes the preprocessed source and fails Icarus compilation. All 24 Verilator, Yosys and Icarus tool operations pass without warnings. The focused count test and six canonical export byte comparisons pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7i.1 — emit output assignment macros`

- ID: `CAPABILITY-BREADTH-EXPANSION.7i.2`
  Status: `done`
  Goal: `Emit compilation directives around generated DUT modules.`
  Acceptance: `Exercise default net type, time scale, resetall, logical source locations and cell boundaries while preserving generated DUT behavior. Check the compilation-unit boundaries in split and grouped output.`
  Verification: `2026-12-06. Five CLI/config/MCP cases match exact sources and metrics. The emitted sources recover the disabled RTL byte for byte after removing only their wrappers. The independent census finds 64 directives in eight blocks, including four definitions in the grouped case. The ordered split files rejoin to the same bytes. All 24 Verilator, Yosys and Icarus checks pass without warnings. The exact mdBook command compiles. Icarus reports 1ns/1ps inside the DUT, the same default 1s/1s in a following unannotated module as in a standalone control, and 10ns/1ns when the following module requests it. A new implicit wire is legal again after the wrapper. Removing the DUT time scale changes the observed time scale. An injected implicit wire inside the wrapper fails under none, reports mod_42_0000.sv:14 and compiles under wire. Paired Icarus runs match 65,536 four-state inputs. The first grouped check found the synthesized portless child lacked the option because it is inserted after module settings are assigned. It now inherits the top's setting, and the focused generation regression test requires all four definitions to be wrapped. The six canonical RTL exports match their baseline.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7i.2 — emit module directives`

- ID: `CAPABILITY-BREADTH-EXPANSION.7i.3`
  Status: `done`
  Goal: `Emit a synthesis keep attribute on ordinary generated logic.`
  Acceptance: `Select a live declaration, preserve the design behavior, count the actual attribute and verify tool acceptance.`
  Verification: `2026-12-06. Five CLI/config/MCP cases match exact RTL and metrics, including cone functions, case result enums, grouped output with directives and macros, and an FSM with no eligible gate. Removing only keep recovers the disabled RTL bytes. The independent census finds six annotations. Yosys sees exactly the selected six nets at frontend lowering and retains all six through synthesis with and without ABC. Replacing keep with other_attr makes the keep selection empty and preserves the unrelated attribute. The exact mdBook command selects mod_42_0000/or_0. All 20 Verilator, Yosys and Icarus checks pass without warnings. Paired Icarus simulation matches 65,536 four-state vectors. The focused cone test confirms an absorbed function interior yields the annotation to the surviving root wire. The six canonical RTL exports match the baseline.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7i.3 — emit synthesis keep attributes`

- ID: `CAPABILITY-BREADTH-EXPANSION.7i.4`
  Status: `done`
  Goal: `Deliver a generated include with its ordinary DUT artifact.`
  Acceptance: `Declare where the header lives and how consumers open it. Keep the header and its references portable, deterministic and within the artifact's repository-volume workspace.`
  Verification: `2026-12-06. Flat, split and grouped directory exports contain one shared header beside the HDL, including under designs for grouped output. Their seven include directives agree with schema 1.69 metrics and MCP companion resource metadata. The independent census finds all four directives in the flat and grouped sources. Including the same authored header recovers the inline source bytes and the Icarus preprocessor produces equal nonblank lines. Split source concatenation equals the grouped source. The first grouped relocation exposed Yosys 0.64 failing a quoted separate include path with spaces. A sibling header succeeds in the same moved path, and the CLI and MCP metadata now record that layout. All 12 relocated Verilator, Yosys and Icarus checks and eight controlled MCP validation operations pass. The mdBook command, exact grouped config replay and two-module single-header export pass. Missing-header and raw-stdout controls reject. Ordinary differential simulation compares 128 unmasked tokens with one Verilator worker. The focused emitter test and six canonical export byte comparisons pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7i.4 — bundle portable DUT includes`

- ID: `CAPABILITY-BREADTH-EXPANSION.7i.5`
  Status: `done`
  Goal: `Gate emitted directives, macros and attributes.`
  Acceptance: `Compare physical artifacts and metrics, verify required tool columns, and provide a negative control and mdBook replay.`
  Verification: `2026-12-06. The exact mdBook command at base seed zero reports preprocessor_gate with no coverage gaps. Three artifacts match metrics and physical source counts for 20 macro invocations, four includes, five keep attributes and five matched directive boundaries. Both header files have the authored bytes and their manifests name the correct relative paths. All 12 Verilator, Yosys and Icarus operations are warning-free. A resumed run rejects a changed grouped header without altering it and recreates the missing header from the authored source. A stale scenario-root header originally caused Verilator and Icarus to reject the grouped DUT. The adapters now follow the source directory, and the same control passes with the stale bytes preserved. Both skip flags are refused. Base seed 1 still passes the tools and reports three missing keep annotations. The focused changed-timescale test detects the missing preamble. The serialized gate flag participates in the existing report contract test.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7i.5 — gate preprocessor forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7j`
  Status: `done`
  Goal: `Parameter and package forms in the DUT lane.`
  Acceptance: `localparam int, package, package-qualified references, untyped and logic parameters, and unbased '0 and '1, which the lanes already write.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7j.1`, `CAPABILITY-BREADTH-EXPANSION.7j.2`, `CAPABILITY-BREADTH-EXPANSION.7j.3`, `CAPABILITY-BREADTH-EXPANSION.7j.4`
  Verification: `2026-12-06. The parameter and package gate closes the family with the three width parameter types, both unbased output selector values and sourced integer width constants behind qualified references. All four acceptance columns agree in the exact book replay. Child leaves record specialization, four-state behavior and split/grouped package placement. Full feature-set verification is tracked in .8.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7j.4 — gate parameter and package forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7j.1`
  Status: `done`
  Goal: `Emit untyped and logic alternatives for ordinary DUT width parameters.`
  Acceptance: `Keep the original int spelling by default. Preserve valid overrides and width bindings, report actual declaration types, and accept each emitted header through the ordinary differential simulator parser.`
  Verification: `2026-12-06. Seven CLI/config/MCP cases match exact RTL and metrics, with one int, three untyped and four logic declarations in the independent census. Normalizing the header spelling recovers the original RTL bytes. Grouped positional overrides and split defparam overrides retain their original bindings. A concrete DUT has zero parameter declarations. All 28 Verilator, Yosys and Icarus checks pass without warnings. Icarus compares 2,304 four-state vectors at widths 2, 3 and 7 across the alternate spellings and non-ANSI form. Narrowing the logic parameter to two bits fails the width-seven check. The ordinary differential parser and both simulators agree on 576 unmasked output tokens across three variants with one Verilator worker. The exact mdBook example emits a signed 32-bit logic declaration with W defaulting to 3 and compiles. The parser regression and six canonical export byte comparisons pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7j.1 — emit width parameter types`

- ID: `CAPABILITY-BREADTH-EXPANSION.7j.2`
  Status: `done`
  Goal: `Emit unbased zero and one in eligible ordinary DUT expressions.`
  Acceptance: `Preserve constant width, binary value and four-state behavior at each selected context. Count actual emitted literals.`
  Verification: `2026-12-06. Six CLI/config/MCP cases match exact RTL and metrics, with two unbased zero and five unbased one selectors independently counted. Restoring each sized initializer recovers the disabled RTL bytes. Direct and portless definitions contribute zero. Grouped and ordered split outputs agree. All 28 Verilator, Yosys and Icarus operations pass without warnings. Icarus checks one-bit selector widths and matches 137,216 four-state vectors across both selector values, both generate forms and parameter widths 2, 3 and 7, including non-ANSI and bare forms. The inverted selector compiles and changes an output at vector one. The exact mdBook command reproduces the independently checked two-output DUT. The API overview pointed to stale version 1.36 and claimed byte-identical replies across schema bumps. It now links to the current schema contract and states the field-type compatibility rule. The emitter regression, construct census self-test and six canonical export byte comparisons pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7j.2 — emit unbased output selectors`

- ID: `CAPABILITY-BREADTH-EXPANSION.7j.3`
  Status: `done`
  Goal: `Emit package-qualified constants and typed localparams in ordinary DUTs.`
  Acceptance: `Share a portable, deterministic package declaration and preserve the original constant values and widths through normal generation entry points.`
  Verification: `2026-12-06. Four CLI/config/MCP cases match exact RTL and metrics. The independent census finds four packages, eight integer width declarations matched to eight qualified references, and none in the no-power control. Removing the packages and restoring the literal shift amounts recovers the original bytes. Ordered split output equals grouped output, with each package beside its module. All 20 Verilator, Yosys and Icarus operations pass without warnings. The first combined directive check showed Verilator expects a time scale on both design units. The package now follows the time-scale directive and precedes the cell and logical line directives. Icarus matches 131,072 four-state vectors and checks actual table entry counts. Changing WIDTH_3 from 3 to 1 changes an output at vector 1024. The width-two control instead preserves low-two-bit squares because they depend only on parity. The focused Rust test checks namespace collision handling and exact preservation of the symbolic width expression. The exact mdBook replay, census self-test and six canonical export byte comparisons pass.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7j.3 — package guarded power widths`

- ID: `CAPABILITY-BREADTH-EXPANSION.7j.4`
  Status: `done`
  Goal: `Gate the retained DUT parameter and package forms.`
  Acceptance: `Verify actual source, retained counts, tool acceptance, a negative control and a book replay.`
  Verification: `2026-12-06. The exact mdBook command at base seed zero reports parameter_package_gate with no coverage gaps. Four physical artifacts and their metrics agree on one int, one untyped and one logic parameter, one unbased zero and three unbased one selectors, one package and two qualified width references to matching localparam int declarations. All 16 Verilator, Yosys and Icarus operations pass without warnings. Changing WIDTH_3 in the focused source test removes one matched reference while retaining the package count. The serialized flag and expected artifact counts pass their focused tests. Both tool-skip flags are refused. Base seed 1 passes all 16 tool operations and fails the gate with two retention gaps for a changed selector and a missing qualified width.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7j.4 — gate parameter and package forms`

- ID: `CAPABILITY-BREADTH-EXPANSION.7k`
  Status: `done`
  Goal: `if qualifiers.`
  Acceptance: `unique if, priority if and unique0 if, with the per-tool plan unique case has, since Icarus refuses them, and a proof that arms are full and parallel.`
  Children: `CAPABILITY-BREADTH-EXPANSION.7k.1`, `CAPABILITY-BREADTH-EXPANSION.7k.2`
  Verification: `2026-12-06. All three qualifiers render complete, disjoint procedural CaseMux and CasezMux chains. The exact book gate retains all six qualified cases plus the plain control, checks Verilator and both Yosys plans for all seven, and records the explicit Icarus plan. The legacy four-state difference remains owned in .10.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7k.2 — gate procedural if qualifiers`

- ID: `CAPABILITY-BREADTH-EXPANSION.7k.1`
  Status: `done`
  Goal: `Emit qualified procedural CaseMux and CasezMux if chains.`
  Acceptance: `Prove branch coverage from the final else and exclude overlapping explicit conditions. Verify the three keywords, the unqualified baseline, emitted counts, downstream support and the public generation interfaces.`
  Verification: `2026-12-06. Eight CLI/config/MCP cases match exact RTL and metrics, including ordered split versus grouped output and an unprojected control. Removing only each first qualifier recovers the original bytes. Independent source checks count five unique, five priority and 26 unique0 chains. For all 36 chains the final else assigns the same target, and 1,968 four-state selector checks find at most one true explicit condition. Verilator 5.054 with assertions enabled matches 3,072 output comparisons over all 256 binary vectors for both chain shapes and all three qualifiers. Verilator and both Yosys 0.68+post plans pass 27 artifact operations. Icarus 13.0 rejects all eight raw qualified artifact operations and compiles the three unqualified controls. The focused Rust test preserves first-match output for overlapping masked arms and counts zero for static folds. The exact book command, census self-test and six canonical export comparisons pass. Decision 0139 records the tool plan and .10 owns the verified pre-existing Z difference between native casez and masked chains.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7k.1 — emit procedural if qualifiers`

- ID: `CAPABILITY-BREADTH-EXPANSION.7k.2`
  Status: `done`
  Goal: `Gate the retained procedural if qualifiers with their measured tool plans.`
  Acceptance: `Require Verilator and both Yosys plans for qualified artifacts. Record the Icarus no-op for raw qualified syntax and require Icarus for an unqualified control. Check retained forms, a negative control and a book replay.`
  Verification: `2026-12-06. The exact mdBook command at base seed zero reports if_qualifiers_gate with no coverage gaps. Seven physical artifacts and their metrics agree with the independent census of five chains per qualifier and four plain masked chains in the control. Verilator and both Yosys plans accept all seven, and Icarus accepts only the control, for 22 clean tool operations and six qualified Icarus skips. The optional differential run selects only the plain control and matches 128 unmasked tokens with one Verilator worker. Removing unique0 from a masked chain leaves the chain count unchanged and fails the focused source comparison. Base seed 1 passes all 22 selected tool operations and fails on seven expected-count gaps. Both tool-skip flags are refused. The existing parameter and package gate replays with its 16 clean operations through the shared acceptance check.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7k.2 — gate procedural if qualifiers`

- ID: `CAPABILITY-BREADTH-EXPANSION.7l`
  Status: `active`
  Goal: `Spelling variety.`
  Acceptance: `reg, const, var, literal forms, compound assignment, always @*, static functions and more. Lowest value, so add only alongside CAPABILITY-PROPOSALS.1, where a spelling pair is an oracle.`
  Children: `.7l.1` (sized integer literals), `.7l.2` (other spellings)
  Verification: `2026-12-06. The feature-set gate .8 closed before a spelling pair was accepted. CAPABILITY-PROPOSALS.1 then accepted hexadecimal and binary sized literals after Yosys SAT and Icarus agreed across 100 real CLI designs.`
  Commit: `CAPABILITY-PROPOSALS.1 — prove the sized literal spelling pair`

- ID: `CAPABILITY-BREADTH-EXPANSION.7l.1`
  Status: `done`
  Goal: `Offer a native choice of hexadecimal or binary for sized IR integer constants.`
  Acceptance: `Preserve size and value at every selected constant use. Keep the existing hexadecimal default and seed stream. Use the existing typed configuration path through Rust, CLI, persisted config and MCP. Verify the pair using the real generation entry points and four-state Icarus comparison. Check byte-identical canonical default RTL and book examples for both spellings.`
  Verification: `2026-12-06. --constant-literal-radix and constant_literal_radix expose hex and binary, defaulting to hex. The scoped CLI, config-file and MCP batch regression reproduced the same binary HDL. The MCP knob resource lists the default and both choices. Grouped and stdout hierarchy at seed 0 contain three definitions and 32 literal-only changes. The native CLI replay matched the expected width-preserving conversion for the same 100 substantive pairs and 345 literals from CAPABILITY-PROPOSALS.1. Yosys SAT proved all binary inputs, Icarus matched 25,600 comparisons, and both rejected the planted output inversion. The six default RTL exports match 2ba6662c byte-for-byte. All 41 config rows, cargo check, pinned hygiene and pinned mdBook passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.7l.1 — emit binary sized constants`

- ID: `CAPABILITY-BREADTH-EXPANSION.7l.2`
  Status: `deferred`
  Goal: `Evaluate further equivalent spelling pairs.`
  Acceptance: `Select each additional spelling after its own paired evidence. The literal experiment does not establish equivalence for declaration keywords, assignment forms or other syntax.`

- ID: `CAPABILITY-BREADTH-EXPANSION.8`
  Status: `done`
  Goal: `Run full verification for the agreed DUT construct expansion.`
  Acceptance: `After the agreed implementation leaves through .7k and any accepted .7l work have landed, run the pinned CI-equivalent checks and replay the installed downstream family gates. Record passed and failed verification separately from slice results.`
  Children: `CAPABILITY-BREADTH-EXPANSION.8.1`, `CAPABILITY-BREADTH-EXPANSION.8.2`
  Verification: `2026-12-06. Initial run on cb2b3cb0 passed artifact checks, the 14 doctrines and pinned hygiene through lint. The full test command stopped at eight runnable mdBook examples that call anvil by name. All 15 downstream gates independently passed on that revision. The .8.1 repair restored the examples and .8.2 passed the full pinned check set and 15 downstream gates on d8ac5b37. The separately tracked four-state CasezMux correction follows in .10.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.8.2 — verify the completed DUT expansion`

- ID: `CAPABILITY-BREADTH-EXPANSION.8.1`
  Status: `done`
  Goal: `Repair the runnable mdBook examples and their command classification.`
  Acceptance: `Run all eight affected examples using the repository build command. Catch a bare invocation at the start of a block in classification and preserve executable paths containing spaces. Rerun the runnable book test before committing.`
  Verification: `2026-12-06. On cb2b3cb0, cargo +1.98.0 test --test book_examples fails with exit 127 for seven hierarchy examples and one primitive example. All eight invocations start at byte zero, outside the harness's whitespace-prefixed forbidden patterns. Git blame identifies their introduction in 673b67ab, c9a0ec30, ebfdd784, e869e73c, 8a2df31d, 007f47a0, 548dc056 and 06e99284. The repaired examples use cargo run --release and the harness checks the leading command on every line. A space-bearing executable path fails the former shell export and succeeds through the existing child environment binding. All five focused integration tests pass, exercising all 81 runnable Bash blocks. The 104 tool-gated blocks retain their explicit reasons.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.8.1 — repair runnable book examples`

- ID: `CAPABILITY-BREADTH-EXPANSION.8.2`
  Status: `done`
  Goal: `Repeat full feature-set verification after the runnable book repair.`
  Acceptance: `Verify the repaired revision with the pinned CI-equivalent checks and all 15 installed downstream family gates. Preserve the earlier failed CI result and record each new verdict.`
  Verification: `2026-12-06. On clean revision d8ac5b37, check_artifact_index.sh, refresh_indexes.sh, check_doctrines.sh, hygiene.sh --with-tests and book_gate.sh all exit zero. Rust 1.98.0 runs 25 targets with 1,405 tests passed and 32 ignored. mdBook 0.4.40 builds and tests. Verilator 5.054, Yosys 0.68+post and Icarus 13.0 pass the flop forms, signed operators, guarded arithmetic, memory forms, instance arrays, gate primitives, portless modules, defparam, hierarchy syntax, extended logic, data types, system functions, preprocessor, parameter/package and if-qualifier gates. Use base seed 42 for signed operators, guarded arithmetic, memory forms and extended logic, and seed 0 for the other gates, with --yosys-mode both and --iverilog-compile. All 93 DUTs pass 366 tool operations without warnings or coverage gaps, with six configured Icarus skips for qualified if chains. The earlier failed test command and its repaired outcome are recorded separately in .8 and .8.1.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.8.2 — verify the completed DUT expansion`

- ID: `CAPABILITY-BREADTH-EXPANSION.9`
  Status: `done`
  Goal: `Preserve companion header dependencies in diagnostic artifact exports.`
  Acceptance: `Use a valid include-enabled DUT and a synthetic report to verify a portable export that carries the source, header and relative paths. Schedule after the agreed DUT feature verification and before publishing the new option.`
  Verification: `2026-12-06. The export writes the authored header beside the combined repro.sv and normalizes grouped include paths to the bundle directory. The include-enabled recipe regenerates the source through ordinary --out and copies the companion from the CLI layout. Two focused unit tests pass for the original bundle, flat header export, and grouped header export. Two public-CLI exports from valid DUTs and a synthetic width notice were moved to paths containing spaces. Icarus rejects each before its header is restored. The recipes rebuild 609 and 2,821 source bytes respectively and each 334-byte header exactly. Icarus, Verilator and Yosys accept both relocated outputs after regeneration. The recorded diagnostics were synthetic fixtures.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.9 — bundle assignment headers`

- ID: `CAPABILITY-BREADTH-EXPANSION.10`
  Status: `done`
  Goal: `Resolve the four-state mismatch between native CasezMux blocks and the masked procedural projection.`
  Acceptance: `Schedule after the agreed feature set and its .8 verification, before publication. Preserve first-match selection and synthesizability and re-prove qualification if the projected predicates change. Require a public-entry-point Icarus comparison across defined, X and Z selectors.`
  Verification: `2026-12-06. Decision 0140 decodes the original CasezMux patterns to ordinal constants before the if chain. The Icarus public-CLI regression compares both outputs for all 65,536 four-state vectors with zero differences. The earlier masked chain differed on 18,164 vectors, all with Z. At i_0=0001 and i_1=00z0, the native output o_0 is 1111 and the old projection gave 1110. Ten focused library tests pass. Eight CLI/config/MCP cases match source and metrics, including ordered split versus grouped output. Source checks cover 33 ordinal chains and three CaseMux chains, with 1,056 four-state condition checks. Yosys SAT proves the generated qualified projection equivalent at the seed-zero DUT outputs and rejects an inverted output control. The CasezMux and if-qualifier gates pass 70 tool operations for 19 DUTs with zero gaps or warnings and six configured Icarus skips. All six reproducibility exports match, and seed 42 retains run ID 345d571d320c98b2 and its 80,383-byte DUT.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.10 — preserve four-state casez selection`

- ID: `CAPABILITY-BREADTH-EXPANSION.11`
  Status: `done`
  Goal: `Ensure direct case qualifiers are true for four-state selectors.`
  Acceptance: `Before publication, enforce the uniqueness invariant for generated CaseMux and CasezMux. Preserve native first-match selection, keep actual emitted qualifier metrics exact, and check the direct case qualifier and projected decoder through affected tool gates.`
  Verification: `2026-12-06. Before the repair, the seed-zero DUT from .10 with --unique-case-prob 1 and projection disabled emitted four unique casez statements. The actual slice_0 labels 3'b00? and 3'b01? both match 3'b0z0. Decision 0141 requires a selector that cannot produce Z and pairwise disjoint labels before rolling unique for a multi-arm CasezMux. One unique statement remains in the seed-zero DUT, on and_0. With both knobs forced, the other three statements receive priority. Three CLI/config/MCP modes agree on the source, metrics and fires. Icarus compares 65,536 four-state vectors with identical outputs and observes no Z on and_0. Icarus ignores the unique qualifier itself. The 16 library and 11 tool_matrix tests pass. Both tool gates pass 206 operations for 59 DUTs, with no gaps or warnings and 30 expected Icarus skips. All six default exports are byte-identical.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.11 — prove direct case uniqueness`

- ID: `CAPABILITY-BREADTH-EXPANSION.12`
  Status: `done`
  Goal: `Preserve four-state selection in the procedural projection of an ordinary two-input mux.`
  Acceptance: `A standalone seed-1 DUT with three requested four-bit inputs, one four-bit output, depth 1, two mux arms, flop and constant probabilities 0 and comb-mux and its encoding probabilities 1 retains a one-bit input and two muxes. Toggling mux_if_emit_prob from 0 to 1 changes output xxxx to 0000 for both X and Z in Icarus. Binary outputs agree. Use the same typed ternary expression in the projected assignment for an unknown selector. Verify both renderings through the CLI for 0, 1, X and Z, preserve synthesized acceptance, and compare the six canonical exports.`
  Verification: `2026-12-06. The public-CLI Icarus regression first failed on X: inline xxxx, projected 0000. A standalone four-value comparison saw the same change for Z. The repaired emitter reuses the ordinary Mux renderer in the else branch. The regression and 29 focused library tests pass. All six canonical files match the 4498b101 exports byte-for-byte. The three-strategy 12-DUT matrix has zero coverage gaps and both revisions have 36 clean Verilator/Yosys operations, 11 clean Icarus compiles and the same Icarus sensitivity warning on one literal-only block. The independent single-module compile reproduces that warning with either rendering. .13 owns its repair. Cargo check, pinned hygiene and pinned mdBook passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.12 — preserve procedural mux values`

- ID: `CAPABILITY-BREADTH-EXPANSION.13`
  Status: `done`
  Goal: `Keep muxes with three literal operands out of procedural blocks that read no signals.`
  Acceptance: `Run tool_matrix --mux-if-gate --yosys-mode both --iverilog-compile --fail-on-coverage-gap at base seed zero. The shuffled scenario mod_1_0001 emits an always_comb block for mux_13 with selector 1'h0 and literal arms 22'h26b24 and 22'h0. Icarus warns that the block has no sensitivities. The same warning appears with the original plain else arm. Keep the final mux output, actual projection counts and seeded behavior coherent. Require the selected gate to accept all 12 artifacts in all four columns with zero warnings and verify dynamic four-state selection still matches.`
  Verification: `2026-12-06. Against 6e27c0ab only the affected RTL file changed in the 12-DUT matrix. Its mux_13 uses the same literal ternary in one continuous assignment. The module's projected-block count falls from 18 to 17 and every module's count matches the emitted declarations. All four columns accepted 12/12 with zero warnings or coverage gaps. Thirty focused library tests include the literal-only and mixed-operand authored IR cases. The public-CLI four-state test passed and the six canonical exports matched byte-for-byte. The emitter and metric share the settled operand check. Candidate marks and their probability rolls follow the original order. Cargo check, pinned hygiene and pinned mdBook passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.13 — keep literal muxes inline`

- ID: `CAPABILITY-BREADTH-EXPANSION.14`
  Status: `done`
  Goal: `Generate typed combinational logic on both sides of standalone memory and FSM blocks.`
  Acceptance: `Use one default-off stateful_cone_prob control conditional on the selected motif. Preserve existing RTL bytes and random draws when disabled. Keep stateful port and timing contracts, valid widths, live gates and accurate dependency metadata.`
  Children: `.14a` (memory), `.14b` (FSM), `.14c` (combined verification), `.14d` (stateful consumer accounting), `.14e` (pipeline fixture repairs)
  Verification: `CAPABILITY-PROPOSALS.16 accepted the initial XOR composition. The native CLI and MCP implementation, structural consumer repair and pipeline fixture corrections are verified by .14c. All seven stateful variants and the selected interaction cases passed. The pinned local suite is green at 26ea87e4.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.14c — verify stateful composition`

- ID: `CAPABILITY-BREADTH-EXPANSION.14a`
  Status: `done`
  Goal: `Allow all standalone memory forms to consume and produce combinational expressions.`
  Acceptance: `Expose the probability through Rust, CLI, persisted config and MCP. Compose each write-data input and each read result with independent data of equal width. The asynchronous read address also receives a width-preserving expression. Preserve registered read-first timing, byte masks and dual-port collision priority. Check the actual edges in the generated IR, coverage counters and source text, paired cycle behavior and the six default exports.`
  Schema follow-through: `The .7l.1 config added constant_literal_radix without advancing schema 1.74. Observe the new key in --introspect on 7ae8905b. This slice publishes the 1.75 additive bump for both controls and updates the wire examples.`
  Verification: `2026-12-06. Generated standalone legacy seeds 0 and 1 and seed 0 for each additional memory form. Both legacy templates appeared, and all five DUTs kept their selected memory with two to four XOR gates. Simulation compared independently wired pre-edge and post-edge reference outputs over 80 Icarus cycles per DUT, with 800 sample points matching. Each passed Verilator lint and Yosys synth with and without ABC plus check -assert. Config replay matched the CLI, the batch test matched CLI and MCP outputs, and the stdio catalog exposes the zero default and [0.0, 1.0] bound. The legacy library hierarchy compiled and promoted address_mix to its parent interface. Disabled variants and all six canonical RTL exports match 7ae8905b bytewise. The final candidate passes cargo check and pinned hygiene. Schema 1.75 changes resource addresses and keeps the same configuration field defaults. .14d owns the consumer accounting gap.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.14a — compose memory datapaths`

- ID: `CAPABILITY-BREADTH-EXPANSION.14b`
  Status: `done`
  Goal: `Apply the shared stateful composition control to standalone Moore and Mealy FSMs.`
  Acceptance: `Compose the next-state selector and the exported FSM output through width-preserving, independently controlled logic. Retain the reset, encoding and table behavior. Preserve Mealy select dependencies through the composed output and keep Moore's state boundary. Verify both forms through the real generator.`
  Book correction: `The schema 1.75 examples retained an older exact seed-42 URI and file size. Compare --seed 42 --introspect with the same default generation on MCP stdio. The two routes report 520b57b37baca40a, and the CLI reports 72103 bytes. Refresh the five examples and give the connection walkthrough a same-build comparison.`
  Verification: `2026-12-06. Generated seed zero via the CLI with fsm_prob 1 and fsm_mealy_prob set to either zero or one. Both retain two XORs and the original mode. Icarus matched the direct FSM connected through equivalent expressions at 320 combined sample points across 80 cycles each. Both designs passed Verilator lint and Yosys synth with and without ABC plus check -assert. Config replay produced identical SV and the CLI/MCP batch parity test includes the composed Mealy case. Live stdio fsm_provenance reports sel and select_mix as selector support in both forms. The focused IR test preserves the tables, clock and reset and checks that only the Mealy output's dependency set contains both selector inputs. Explicit zero and default-disabled FSM output match 0a272b66 bytewise, as do the six canonical exports. Pinned mdBook passed and schema 1.75 examples reflect the current seed-42 URI.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.14b — compose FSM datapaths`

- ID: `CAPABILITY-BREADTH-EXPANSION.14c`
  Status: `done`
  Goal: `Verify the complete stateful composition option after both implementation slices land.`
  Acceptance: `Run the paired behavior and ordinary synthesis checks across memory forms and both FSM forms. Check seed and config replay, metadata parity and interactions with the relevant generator settings.`
  Verification: `2026-12-07. Generate seeds 0, 1, 7 and 15 for each legacy, async-read, byte-write, true-dual-port, Moore and Mealy profile, selecting its motif and stateful_cone_prob at 1. Add three runs covering falling edges, active-high reset, gate primitives and enum state declarations. Compare a composed DUT against its original motif wired through independent same-width XORs at the boundary. All 27 pairs matched over 4,320 pre-edge and post-edge Icarus sample points. Each passed Verilator 5.054 lint and Yosys 0.68+post synth with and without ABC plus check -assert. Config replay matched bytewise, and both forms passed live MCP readback and selector/address provenance at seed 7. Across sixteen seeds at probability 0.5, 7 async-read and 10 Mealy variants composed, with one recorded attempt per eligible leaf and matching gates. Both library hierarchies compiled. Enabling composition leaves on-demand parent-planned children unchanged. Fanout counts agree with the IR bindings and out-of-range probability fails validation. The 24 default-off pairs and six canonical exports match the pre-feature RTL. After .14e, the full local CI-equivalent gate on 26ea87e4 passed 1,446 tests across 30 targets, including all 144 pipeline tests, with 36 ignored and zero failures. Rust 1.98.0 fmt and clippy, pinned mdBook 0.4.40 build and test, the artifact check and all 15 doctrines passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.14c — verify stateful composition`

- ID: `CAPABILITY-BREADTH-EXPANSION.14d`
  Status: `done`
  Goal: `Count stateful input bindings in fanout and orphan-gate accounting.`
  Acceptance: `Priority before combined verification. Generate seed zero with --memory-prob 1 --memory-form async-read --stateful-cone-prob 1 --introspect. avg_fanout times num_nodes reports seven uses across eleven nodes. The RTL uses six XOR operands and the output drive, plus we, waddr, the write-data XOR and the async address XOR at the memory. The metrics loop counts gates, flop updates and output drives and skips those four bindings. The local orphan audit also omits memory sources and FSM selectors even though compaction retains them. Recognize these structural consumers with existing source enumeration, preserving sequential boundaries in the reachability queries. Verify counts against the generated RTL and ensure dead gates still fail the audit.`
  Compatibility: `The first release gate found that metrics_count_fsms_split_by_moore_and_mealy and metrics_count_memories construct motif records before populating the node arena. Keep their presence counts available and count fanout only for bindings with a node in that arena.`
  Verification: `2026-12-06. Compaction, local gate orphan auditing and fanout share the memory and FSM input iterator. The public CLI counts nine uses in each legacy memory form, eleven in async read, ten in byte write, eighteen in true dual port, and six in both Moore and Mealy FSMs with stateful composition enabled. The async reproducer moves from 7/11 to 11/11 uses per node. The reused single-port address contributes two bindings and the two true-dual-port addresses each contribute two bindings. All seven enabled and seven disabled native RTL files match 3c09ead5 byte-for-byte, and ordinary seed-42 metrics match. Seven focused tests passed, including a deliberately unused gate that the orphan check detects. The pinned mdBook passed.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.14d — count stateful signal uses`

- ID: `CAPABILITY-BREADTH-EXPANSION.14e`
  Status: `done`
  Goal: `Restore the procedural case and motif steering assertions exposed by combined verification.`
  Acceptance: `Pinned cargo test --test pipeline on 32da884b reports three failures. The previous 7ae8905b CLI generates the same RTL for the two case fixtures. Sequential seed 3 retains three CaseMux gates and emits each as a static assignment. Interleaved seed 1 retains a slice and no CasezMux nodes after compaction. Supply explicit dimensions and disable optional literal and arithmetic motifs for the case syntax fixtures. Keep the validity and always_comb assertions across all seed and strategy rows. Check every authoritative motif knob's steering route and affirm the stateful control's membership. Verify the three repaired tests before rerunning the full gate.`
  Verification: `2026-12-07. The two original failing CLI outputs are byte-identical on 7ae8905b and 32da884b. The CaseMux fixture emits three statically folded assignments and the CasezMux fixture emits no case nodes. The repaired case fixtures use three inputs, two outputs, widths four through eight, and zero probabilities for opt-in literal terminals, coefficients, fixed shifts and fixed comparands. All 40 seed and strategy rows passed IR validation and emitted procedural case syntax. The named steering test passed for all eight registered motif controls and verified that each weight reaches its own config key. Production code is unchanged by this slice.`
  Commit: `CAPABILITY-BREADTH-EXPANSION.14e — repair pipeline test fixtures`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1.1 | `CAPABILITY-BREADTH-EXPANSION.7a.1` | `done` | The default-off option reaches synchronous flops through the CLI and MCP. |
| 1.2 | `CAPABILITY-BREADTH-EXPANSION.7a.2` | `done` | Schema 1.32 measures retained flops and the focused gate proves tool acceptance. |
| 1.3.1 | `CAPABILITY-BREADTH-EXPANSION.7a.3.1` | `done` | The public validator, emitter and identity proofs use the same per-port reset polarity. |
| 1.3.2.1 | `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1` | `done` | Both testbench entry points assert and release resets at the declared levels. |
| 1.3.2.2 | `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2` | `done` | The proof premises and sampled replay use each interface's reset polarity. |
| 1.3.3.1 | `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1` | `done` | Keeps instantiated children single-clock and preserves the data shape of promoted modules. |
| 1.3.3.2 | `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2` | `done` | CLI, config and MCP expose the declared active-high form. |
| 1.3.4 | `CAPABILITY-BREADTH-EXPANSION.7a.3.4` | `done` | Schema 1.33 measures retained active-high asynchronous flops, and the focused matrix verifies coverage. |
| 1.4.1 | `CAPABILITY-BREADTH-EXPANSION.7a.4.1` | `done` | The validator, emitter and identity proofs use the declared clock edge. |
| 1.4.2 | `CAPABILITY-BREADTH-EXPANSION.7a.4.2` | `done` | Both benches drive inputs on the inactive edge and sample after the active edge. |
| 1.4.3 | `CAPABILITY-BREADTH-EXPANSION.7a.4.3` | `done` | Netlist replay samples first, then advances each clock on its selected edge. |
| 1.4.4 | `CAPABILITY-BREADTH-EXPANSION.7a.4.4` | `done` | Config, CLI and MCP select falling edges across generated DUT domains. |
| 1.4.5 | `CAPABILITY-BREADTH-EXPANSION.7a.4.5` | `done` | Schema 1.34 counts retained falling-edge flops and the matrix verifies the form. |
| 1.5.1 | `CAPABILITY-BREADTH-EXPANSION.7a.5.1` | `done` | The exact pass preserves independent resetless startup values. |
| 1.5.2 | `CAPABILITY-BREADTH-EXPANSION.7a.5.2` | `done` | The Icarus copy and Verilator model share resetless startup values. |
| 1.5.3 | `CAPABILITY-BREADTH-EXPANSION.7a.5.3` | `done` | Planned and helper children use the shared clock and any declared reset. |
| 1.5.4 | `CAPABILITY-BREADTH-EXPANSION.7a.5.4` | `done` | CLI, Config and MCP generate resetless ordinary flops. |
| 1.5.5 | `CAPABILITY-BREADTH-EXPANSION.7a.5.5` | `done` | Schema 1.35 counts resetless flops and the matrix verifies the form. |
| 1.6.1 | `CAPABILITY-BREADTH-EXPANSION.7a.6.1` | `done` | The Icarus copy initializes guarded resetless flops. |
| 1.6.2 | `CAPABILITY-BREADTH-EXPANSION.7a.6.2` | `done` | The authored guard survives compaction and controls the state update. |
| 1.6.3 | `CAPABILITY-BREADTH-EXPANSION.7a.6.3` | `done` | CLI, Config and MCP generate an ordinary flop enable from a data-input bit. |
| 1.6.4 | `CAPABILITY-BREADTH-EXPANSION.7a.6.4` | `done` | Schema 1.36 and the focused matrix measure retained explicit enables. |
| 2 | `CAPABILITY-BREADTH-EXPANSION.7b.1` | `done` | The explicit width and interpretation contract passes the authored reference. |
| 2.1 | `CAPABILITY-BREADTH-EXPANSION.7b.2` | `done` | Authored resize, less-than and arithmetic right shift pass the signed checks. |
| 2.2 | `CAPABILITY-BREADTH-EXPANSION.7b.3` | `done` | Authored signed arithmetic, literals and typed inline negation pass. |
| 2.3 | `CAPABILITY-BREADTH-EXPANSION.7b.4` | `done` | The default-off knob emits signed cones in all three strategies. |
| 2.4 | `CAPABILITY-BREADTH-EXPANSION.7b.5.1` | `done` | CLI and MCP report retained signed gates and shifts. |
| 2.4.1 | `CAPABILITY-BREADTH-EXPANSION.7b.5.2a` | `done` | Interleaved preserves the result width of a rejected signed comparison. |
| 2.5 | `CAPABILITY-BREADTH-EXPANSION.7b.5.2` | `done` | All eight forms survive per strategy and pass the downstream plans. |
| 2.6 | `CAPABILITY-BREADTH-EXPANSION.7b.5.3` | `done` | The authored book reflects the signed corpus and the detailed generated report lives in ignored storage. |
| 2.6.1 | `CAPABILITY-BREADTH-EXPANSION.7b.5.3a` | `done` | The selection decision points to the authored rulings and generated report. |
| 3 | `CAPABILITY-BREADTH-EXPANSION.7c.1` | `done` | Guard and power table contract proven on the authored fixture. |
| 3.1 | `CAPABILITY-BREADTH-EXPANSION.7c.2` | `done` | Authored division and remainder pass the proof, validation and emission checks. |
| 3.2 | `CAPABILITY-BREADTH-EXPANSION.7c.3` | `done` | Authored square and cube share elaborated tables and map completely. |
| 3.3 | `CAPABILITY-BREADTH-EXPANSION.7c.4` | `done` | Default-off guarded generation is available through Config, CLI and MCP. |
| 3.4 | `CAPABILITY-BREADTH-EXPANSION.7c.5.1` | `done` | CLI and MCP count the four retained forms once per emitted definition. |
| 3.4.1 | `CAPABILITY-BREADTH-EXPANSION.7c.5.2` | `done` | All four operations survive per strategy and pass the downstream plans and generated reference. |
| 3.5 | `CAPABILITY-BREADTH-EXPANSION.7c.6` | `done` | The paired proof fixtures establish clause counts and the current inventory records emitted spellings. |
| 4 | `CAPABILITY-BREADTH-EXPANSION.7d.1` | `done` | The authored reference establishes timing, collision and inference contracts for all three forms. |
| 4.0.1 | `CAPABILITY-BREADTH-EXPANSION.7d.2a` | `done` | Memory and FSM sources stay valid after dense node compaction. |
| 4.0.2 | `CAPABILITY-BREADTH-EXPANSION.7d.2b` | `done` | The structural signatures distinguish state definitions with different bindings or tables. |
| 4.1 | `CAPABILITY-BREADTH-EXPANSION.7d.2` | `done` | Ordered ports retain legacy RTL, signatures and provenance output. |
| 4.2 | `CAPABILITY-BREADTH-EXPANSION.7d.3.1` | `done` | The authored async read emits and validates with the verified inference shape. |
| 4.2.1 | `CAPABILITY-BREADTH-EXPANSION.7d.3.2` | `done` | The current read address and memory-state identity appear in dependency and depth reports. |
| 4.3 | `CAPABILITY-BREADTH-EXPANSION.7d.4` | `done` | Authored byte-masked writes validate, preserve disabled bytes and infer per-byte enables. |
| 4.4 | `CAPABILITY-BREADTH-EXPANSION.7d.5` | `done` | Two full ports retain independent read endpoints and give B write priority on a shared address. |
| 4.4.1 | `CAPABILITY-BREADTH-EXPANSION.7d.5a` | `done` | Nested memories keep their distinct child bindings through structural deduplication. |
| 4.5 | `CAPABILITY-BREADTH-EXPANSION.7d.6` | `done` | CLI, config and MCP select each form and preserve nested memory controls. |
| 4.6 | `CAPABILITY-BREADTH-EXPANSION.7d.7.1` | `done` | Schema 1.40 reports each retained form and counts reused definitions once. |
| 4.6.1 | `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1` | `done` | All nine form/strategy cases meet retention and downstream acceptance at two seeds. |
| 4.6.1.1 | `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2` | `done` | All generated cases infer the expected ports and independent byte enables. |
| 4.6.2 | `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1` | `done` | The census counts forms per module, and the current book records emitted spellings. |
| 4.6.2.1 | `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2` | `done` | All three CLI-generated modules pass the independent reference in both simulators. |
| 5 | `CAPABILITY-BREADTH-EXPANSION.7e.1` | `done` | DUT generate-if and generate-case output assignments match direct assignments through the supported entry points. |
| 5.01 | `CAPABILITY-BREADTH-EXPANSION.7e.2` | `done` | Both loop spellings preserve RTL behavior in flat and hierarchical DUTs. |
| 5.02 | `CAPABILITY-BREADTH-EXPANSION.7e.3` | `done` | Bare generate forms preserve behavior, named scopes and nesting counts. |
| 5.03 | `CAPABILITY-BREADTH-EXPANSION.7e.4.1` | `done` | Reject invalid width parameter overrides before checking port widths. |
| 5.03.1 | `CAPABILITY-BREADTH-EXPANSION.7e.4.2` | `done` | The two spellings elaborate the same child widths and values. |
| 5.04 | `CAPABILITY-BREADTH-EXPANSION.7e.5` | `done` | Non-ANSI declarations preserve port order, types and bindings. |
| 5.05 | `CAPABILITY-BREADTH-EXPANSION.7e.6.1` | `done` | Emit implicit associations for exact matching names. |
| 5.05.1 | `CAPABILITY-BREADTH-EXPANSION.7e.6.2` | `done` | Emit wildcard connections with explicit nonmatches. |
| 5.05.2 | `CAPABILITY-BREADTH-EXPANSION.7e.6.3` | `done` | Emit positional connections in the child's port order. |
| 5.06 | `CAPABILITY-BREADTH-EXPANSION.7e.7.1` | `done` | Emit instance arrays and expose element identities and counts. |
| 5.06.1 | `CAPABILITY-BREADTH-EXPANSION.7e.7.2` | `done` | Add the focused generated instance-array gate. |
| 5.07 | `CAPABILITY-BREADTH-EXPANSION.7e.8.1` | `done` | Preserve completed directory manifest records after an output error. |
| 5.07.1 | `CAPABILITY-BREADTH-EXPANSION.7e.8.2` | `done` | Emit each complete design in one file and report its path. |
| 5.08 | `CAPABILITY-BREADTH-EXPANSION.7e.9.1` | `done` | Emit bitwise primitives and expose actual counts. |
| 5.08.1 | `CAPABILITY-BREADTH-EXPANSION.7e.9.2` | `done` | Add the focused bitwise primitive gate. |
| 5.09 | `CAPABILITY-BREADTH-EXPANSION.7e.10.1` | `done` | Emit a portless child and expose actual counts. |
| 5.09.1 | `CAPABILITY-BREADTH-EXPANSION.7e.10.2` | `done` | Add the focused portless-child gate. |
| 5.10 | `CAPABILITY-BREADTH-EXPANSION.7e.11.1` | `done` | Emit scalar defparam overrides and expose actual counts. |
| 5.10.1 | `CAPABILITY-BREADTH-EXPANSION.7e.11.2` | `done` | Add the focused defparam gate. |
| 5.11 | `CAPABILITY-BREADTH-EXPANSION.7e.12.1` | `done` | Report actual generate syntax counts. |
| 5.11.1 | `CAPABILITY-BREADTH-EXPANSION.7e.12.2` | `done` | Report headers and direct parameter override counts. |
| 5.11.2 | `CAPABILITY-BREADTH-EXPANSION.7e.12.3` | `done` | Report actual association syntax counts. |
| 5.11.3 | `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1` | `done` | Support grouped tool_matrix layout and resume. |
| 5.11.4 | `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2` | `done` | Gate earlier hierarchy syntax and grouped file output. |
| 6 | `CAPABILITY-BREADTH-EXPANSION.7f.1` | `done` | Generate and count typed operators. |
| 6.1 | `CAPABILITY-BREADTH-EXPANSION.7f.2` | `done` | Gate retained operators through the tools. |
| 7 | `CAPABILITY-BREADTH-EXPANSION.7g.1` | `done` | Emit enum states for the existing FSM motif. |
| 7.1 | `CAPABILITY-BREADTH-EXPANSION.7g.2` | `done` | Emit a typed enum datapath selection. |
| 7.2 | `CAPABILITY-BREADTH-EXPANSION.7g.3` | `done` | Emit two-state bit types. |
| 7.3 | `CAPABILITY-BREADTH-EXPANSION.7g.4` | `done` | Emit fixed-width integer declarations. |
| 7.4 | `CAPABILITY-BREADTH-EXPANSION.7g.5` | `done` | Emit direct packed dimensions. |
| 7.5 | `CAPABILITY-BREADTH-EXPANSION.7g.6` | `done` | Emit equal-width packed unions. |
| 7.6 | `CAPABILITY-BREADTH-EXPANSION.7g.7` | `done` | Gate retained data type forms. |
| 8 | `CAPABILITY-BREADTH-EXPANSION.7h.1` | `done` | Use elaboration-time width queries. |
| 8.1 | `CAPABILITY-BREADTH-EXPANSION.7h.2` | `done` | Emit combinational bit queries. |
| 8.2 | `CAPABILITY-BREADTH-EXPANSION.7h.3` | `done` | Four DUTs retain all five functions and pass all four tool columns. |
| 9.1 | `CAPABILITY-BREADTH-EXPANSION.7i.1` | `done` | All three expansion forms recover the original assignment tokens. |
| 9.2 | `CAPABILITY-BREADTH-EXPANSION.7i.2` | `done` | All generated definitions retain balanced directives and portable logical locations. |
| 9.3 | `CAPABILITY-BREADTH-EXPANSION.7i.3` | `done` | The selected gate signal carries a keep attribute through both Yosys plans. |
| 9.4 | `CAPABILITY-BREADTH-EXPANSION.7i.4` | `done` | Flat, split and grouped bundles carry portable companion headers. |
| 9.5 | `CAPABILITY-BREADTH-EXPANSION.7i.5` | `done` | The retained forms and both companion headers pass the focused gate. |
| 10.1 | `CAPABILITY-BREADTH-EXPANSION.7j.1` | `done` | All three declaration types preserve generated specialization and port parsing. |
| 10.2 | `CAPABILITY-BREADTH-EXPANSION.7j.2` | `done` | Scalar fill literals preserve the selected output arm. |
| 10.3 | `CAPABILITY-BREADTH-EXPANSION.7j.3` | `done` | Qualified constants size concrete power tables in flat, split and grouped output. |
| 10.4 | `CAPABILITY-BREADTH-EXPANSION.7j.4` | `done` | The counted parameter and package forms pass all four tool columns. |
| 11.1 | `CAPABILITY-BREADTH-EXPANSION.7k.1` | `done` | All three qualifiers preserve complete and disjoint procedural chains. |
| 11.2 | `CAPABILITY-BREADTH-EXPANSION.7k.2` | `done` | The gate checks each qualifier and the Icarus control. |
| — | `CAPABILITY-BREADTH-EXPANSION.7l` | `active` | The first equivalent spelling pair is accepted. |
| — | `CAPABILITY-BREADTH-EXPANSION.7l.1` | `done` | The native choice passed CLI, MCP, synthesis and simulation checks. |
| — | `CAPABILITY-BREADTH-EXPANSION.7l.2` | `deferred` | Additional pairs need their own evidence. |
| 12.1.1 | `CAPABILITY-BREADTH-EXPANSION.8.1` | `done` | All 81 runnable book examples pass with the repaired command handling. |
| 12.1.2 | `CAPABILITY-BREADTH-EXPANSION.8.2` | `done` | The pinned CI-equivalent checks and all 15 family gates pass on the repaired revision. |
| 12.2 | `CAPABILITY-BREADTH-EXPANSION.9` | `done` | The flat and grouped exports package their header and regenerate after moving. |
| 12.3 | `CAPABILITY-BREADTH-EXPANSION.10` | `done` | The decoded if projection preserves CasezMux first-match selection. |
| 12.4 | `CAPABILITY-BREADTH-EXPANSION.11` | `done` | Check direct casez uniqueness on the four-state selector domain. |
| 12.5 | `CAPABILITY-BREADTH-EXPANSION.12` | `done` | The paired CLI renderings match on all four selector states. |
| 12.6 | `CAPABILITY-BREADTH-EXPANSION.13` | `done` | All 48 tool operations accepted. One literal mux moves to a continuous assignment. |
| — | `CAPABILITY-BREADTH-EXPANSION.14` | `done` | State timing, port binding, normal tool acceptance and full local CI checks passed. |
| — | `CAPABILITY-BREADTH-EXPANSION.6d` | `done` | **Every construct ruled.** 12 groups accepted in order, 9 declined with what would reopen them. The first pick is flop forms. |
| — | `CAPABILITY-BREADTH-EXPANSION.1` | `superseded` | By `.6d`: its version-distinctive premise does not hold. |
| — | `CAPABILITY-BREADTH-EXPANSION.6b` | `done` | **Every missing construct probed through every tool.** 110 of 175 rows pass all three, none is version-distinctive, and three real tool bugs turned up. |
| — | `CAPABILITY-BREADTH-EXPANSION.6c` | `done` | **Criteria committed before the probes run**: four gates, five value questions, stated costs. |
| — | `CAPABILITY-BREADTH-EXPANSION.6a` | `done` | **167 of 271 construct rows are never emitted**, including every signed type, system function, directive and attribute. The book now lists them. |
| — | `CAPABILITY-BREADTH-EXPANSION.5c` | `done` | **Pass A ran: 960 artifacts, 957 clean, 3 divergences — and `all-live` crashed ANVIL's own emitter.** Findings homed at [`SIGNOFF-AUTOMATION-EXPANSION.4`](SIGNOFF-AUTOMATION-EXPANSION.md); **F6 and F8a are BLOCKED on `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.27`** — no live lane owns them and no row is free to reopen one. |
| 13.1 | `CAPABILITY-BREADTH-EXPANSION.6e.1` | `done` | Binary XNOR has a distinct label and the historical report replays. |
| 13.2 | `CAPABILITY-BREADTH-EXPANSION.6e.2` | `done` | The current inventory agrees with the generated source samples. |
| 14.1 | `CAPABILITY-BREADTH-EXPANSION.14a` | `done` | All five memory variants passed paired simulation and normal synthesis. |
| 14.2 | `CAPABILITY-BREADTH-EXPANSION.14b` | `done` | Both FSM forms match their reference simulations and pass synthesis. |
| 14.3 | `CAPABILITY-BREADTH-EXPANSION.14d` | `done` | The stateful binding census matches all seven variants. |
| 14.4 | `CAPABILITY-BREADTH-EXPANSION.14e` | `done` | The three repaired pipeline tests pass on the pinned toolchain. |
| 14.5 | `CAPABILITY-BREADTH-EXPANSION.14c` | `done` | The 27 native pairs and complete pinned local suite passed. |

## Decisions

- `2026-06-17`: Registered as an owner-directed capability-breadth lane. Binds
  decision [`0017`](../decisions/0017-api-first-everything-mcp-accessible.md)
  (each construct API-selectable + introspectable). Two parallel design-first
  strands (`.1` SV up-opts, `.2` Mealy FSM); each is its own decision record when
  picked. Reuses `SV-VERSION-TARGETING` (decisions `0009`/`0010`) and the
  Phase-6 FSM motif; nothing retired.
- `2026-06-22` (`.2a`): **Mealy FSM output design ADR** — decision
  [`0024`](../decisions/0024-mealy-fsm-outputs.md). A Mealy FSM output is a
  default-off combinational decode of `(state_q, sel)` — a per-`(state, sel_value)`
  constant table mirroring `transitions`, rendered as the proven nested
  `case (state_q)` → `case (sel)` form that drives the **opaque** `FsmOut` leaf
  (only its decode reads the input-dependent `sel` cone; the state register stays
  Moore-clocked). New default-off `fsm_mealy_prob` knob, `num_mealy_fsm_modules`
  metric (introspection schema `1.12 → 1.13`), `saw_mealy_fsm_design` tool_matrix
  gate, `--fsm-mealy-prob` CLI flag + MCP/config settability. **`.2` advanced
  ahead of frontier-ordered `.1`** on fresh evidence: a probe of the named `.1`
  candidates (enum/typedef, packed multidim arrays) found them accepted at every
  Verilator `--language` mode + Yosys + Icarus ⇒ not version-distinctive (no
  down-gating teeth), re-confirming decision `0010`; Mealy is genuinely-new,
  all-tool-clean, high-certainty breadth. `.1` stays `pending`, nothing retired.

## Pre-`.1` findings (`2026-08-01`, measured — SUPERSEDED at `.3`, kept verbatim)

> **Superseded `2026-08-01` by `.3` / decision [`0044`](../decisions/0044-capability-breadth-unique-priority-case-qualifiers.md).**
> Kept verbatim rather than rewritten (`MEMORY_ARCHITECTURE.md` §10: *supersede, don't mutate*).
> Two of its four points were resolved and **one was measured wrong** — see the inline markers.
> Read `0044` for the outcome; this block is the record of what was believed at the time.

**1. `.1`'s premise is contested by measurement, and the owner has not ruled.** The leaf asks for
the *"next version-distinctive up-opt"*, but its own candidates (`enum`/`typedef`, packed
multi-dimensional arrays) are **SV-2012-legal** — breadth, not up-opts. Post-2012 SystemVerilog
additions are overwhelmingly **verification** features (assertions, classes, coverage,
randomization) that a *synthesizable* generator cannot emit, so the version-distinctive seam is
close to exhausted after `union soft`. Measured `2026-08-01`: **zero** emitter string literals for
`enum`, `unique`, `priority`, `always_latch`, `casex`, `interface`, `modport`, `inside` — a large
**2012-legal** breadth gap, all eight synthesizable and well-supported by Verilator/Yosys/Icarus.
Recommended reframing: *next version-distinctive up-opt* → **next synthesizable breadth construct**.

**2. Recommended first pick: `unique` / `priority` case qualifiers — and it is provably
valid-by-construction, which is the part that had to be checked rather than assumed.** Generated a
real module (`--seed 3`, `case_mux_prob = 1.0`, 3 arms, 2-bit selector) and read the RTL:

```systemverilog
always_comb begin
    case (slice_0)
        2'd0: case_mux_0 = i_2;
        2'd1: case_mux_0 = i_2;
        2'd2: case_mux_0 = 4'hc;
        default: case_mux_0 = 4'h0;
    endcase
end
```

Two properties fall out **by construction**, not by analysis:

- **FULL** — the emitter always writes a `default:` arm (`src/emit/sv.rs:805`), so every selector
  value is covered even when `arms < 2**sel_width` (here 3 arms over a 2-bit selector).
- **PARALLEL** — arm labels are the **sequential integers** `0..N-1` (`sel_width'd{arm_idx}`), so
  they are distinct by construction and no two arms can match the same selector value.

`priority` asserts full; `unique` asserts full **and** parallel. `CaseMux` satisfies **both**, so
either qualifier is legal on every emitted `CaseMux` with **no** analysis pass and no
generate-then-filter — the generator already knows the answer.

**3. `CasezMux` is NOT in scope for `unique`, and this is the trap to avoid.**
**⛔ WITHDRAWN `2026-08-01` at `.3` — this point is FALSE.** `build_casez_patterns`
(`src/gen/cone/motifs.rs:832-841`) is the **sole** casez pattern source in the generator and gives
arm `i` the care-value `i` with exactly one don't-care LSB, so `CasezMux` arms are **disjoint by
construction** — confirmed over 14,415 emitted `casez` blocks and by a 20,000-vector
`verilator --assert` run with `unique casez` reporting zero violations. The error was reasoning
from the *IR shape* (the triples **can** express overlap) instead of from the **constructor**
(which never builds one). *What the IR can represent is not what the generator constructs.* The
original text follows unchanged:
Its arms carry
`(pattern, wildcard_mask, data)` triples, so two arms **can** overlap for a given selector value.
`unique` on an overlapping `casez` is a false assertion — the exact class of bug that makes tools
disagree, which is worth *generating* deliberately but never worth emitting *accidentally*.
`priority` (full only, first-match wins — `casez` semantics already) is the safe qualifier there.
So the design must gate the two qualifiers **per gate kind**, not with one shared knob.

**4. Why this is high value-per-effort.** `CaseMux`/`CasezMux` already exist in `GateOp`, so the
change is **emission-level only** — no IR change, no new node kind. And the qualifiers are precisely
the construct that makes lint/synthesis/simulation disagree on full/parallel-case inference, which
is the project's stated purpose (*"stress such tools and expose real bugs"*).

**Not yet done:** the downstream probe (Verilator `--lint-only`, Yosys both modes, Icarus) on a
qualifier-bearing module, and the ADR itself. That is `.1`'s remaining work.
**✅ BOTH DONE `2026-08-01` at `.3`** — under a new third strand, not under `.1`. Point 1's
recommended reframing was **declined**: `.1`'s question was kept and `.3` opened beside it
(decision `0044` Context). Point 2 was confirmed and strengthened from one read module to a
50,761-block corpus measurement plus a runtime violation-checker proof with a firing negative
control. Point 3 was withdrawn, above.

- `2026-08-01` (`.3`): **A third strand — `unique` / `priority` case qualifiers** — decision
  [`0044`](../decisions/0044-capability-breadth-unique-priority-case-qualifiers.md). A
  default-off, valid-by-construction qualifier prefix on the `case`/`casez` statement a
  dynamic-selector `CaseMux`/`CasezMux` already emits. Both asserted properties come free from
  the emitter: the always-present `default:` arm gives **FULL**, and the sequential arm indices
  (plain labels for `CaseMux`; the single-don't-care-LSB care-values of `build_casez_patterns`
  for `CasezMux`) give **PARALLEL** — no analysis pass, no generate-then-filter. New default-off
  `unique_case_prob` / `priority_case_prob` knobs, `num_emitted_unique_cases` /
  `num_emitted_priority_cases` metrics (introspection schema `1.27 → 1.28`), a
  `tool_matrix --case-qualifier-gate` with **per-qualifier tool plans**, CLI + MCP/config
  settability. **The scope call is part of the decision:** `.1` was **not** reframed — its
  question (*which post-2012 construct is distinctive?*) is distinct from `.3`'s (*which
  2012-legal construct is missing?*), and it is the only place the repo asks it. Two prior
  beliefs were corrected on measurement: `CasezMux` **is** parallel by construction (the
  pre-`.1` overlap claim is withdrawn), and `priority` — not `unique` — is the semantically
  inert one here, so picking it first to dodge Icarus's `sorry:` note would have shipped the
  qualifier with no new tool code path exercised. `.3` split the strand into `.3` (design, done)
  + `.4` (impl, pending).

## Open Questions

- Which up-opt first (`enum`/`typedef` vs packed multidim arrays vs another 2023
  construct) — the `.2a` probe showed the named candidates are **not**
  version-distinctive with the installed tools (accepted at every `--language`
  mode + Yosys + Icarus); the genuinely-2023 clean space is thin (essentially
  `union soft`, shipped). A future `.1` either finds a genuinely-2023 construct or
  rescopes to `union soft` breadth. *(Resolves at `.1`.)*
- ~~Mealy output shape: per-FSM-output vs whole-FSM mode~~ — **resolved at `.2a`
  (decision `0024`):** whole-FSM mode first cut (an `Fsm` has exactly one output
  today; per-output choice is moot until multi-output FSMs exist). The output
  reuses the existing `sel` cone (one cone notion, not two), and the decode mirrors
  the proven next-state nested case.
- Exact `Fsm` IR field layout for the Mealy table + the `FsmOut` virtual-deps
  construction folding `sel`'s support + the Mealy FSM identity/dedup keying.
  *(Resolves at `.2b` / `.2b.1`.)*
- ~~The `Module` carrier + enum for the qualifier marks, the two knobs' `KnobId`
  **category** (`emission` vs `selectors`), the per-gate roll precedence, and
  whether decision `0032`'s emit-surface **interaction** gate gains the two knobs
  as a tenth/eleventh axis~~ — **resolved at `.4a`** (`DEVELOPMENT_NOTES.md`,
  `2026-08-01`): carrier `Module.case_qualifiers: BTreeMap<NodeId, CaseQualifier>`
  with the enum in the new `src/ir/case_qualifier.rs`; category ~~`emission`~~ → **`qualifiers`**
  (⛔ `.4a`'s `emission` answer was **corrected at `.4b.1`**: a `tests/pipeline.rs` guard pins
  `emission` to the nine *projections*, and a qualifier claims only the gates those projections
  declined, so pooling them would average a self-cancelling mixture — `.4a` argued from where the
  roll happens, but a steering category is a property of the **user's intent**);
  precedence *roll `unique` first and **skip** the `priority` roll on a hit*, so
  each knob's recorded fires equal its metric exactly; and **no** — a qualifier
  replaces no rendering, so it is not a `distinct_emit_surfaces` member, and
  folding `unique` into `0032`'s universal scenarios would cost them their Icarus
  column. The lane's first **non-vacuous** exclusion (against `case_mux_if_gates`
  / `casez_mux_if_gates`, which leave no `case` keyword to prefix) is therefore
  exercised end-to-end by a dedicated co-occurrence scenario **inside**
  `--case-qualifier-gate`, rather than being left written-but-never-fired.
- Whether the two qualifier knobs should ever join a `--profile`. **Not at `.4`**:
  `.4a` found that naming them `*_emit_prob` would have conscripted them into
  `structured-emission-max` through decision `0032`'s preset drift test (which
  derives its expected set from the `structured_emission` *catalog group*),
  costing that preset its Icarus column for a construct that adds no surface
  diversity. They take their own `case_qualifier` catalog group and no preset. A
  dedicated qualifier preset is a separate decision, recorded not retired.
  *(Resolves at `.5`+, if ever.)*
- Whether `unique0`, the `unique if` / `priority if` variants on the eighth/ninth-surface
  chains, and the FSM `case (state_q)` / `case (sel)` blocks each become their own
  `.5`+ leaf. All three are recorded, none retired; the FSM blocks are already
  **measured** full+parallel (130/130) so their safety question is closed in advance.
  *(Resolves at `.5`+.)*

## Blockers

- **CLEARED `2026-08-15`.** `.5c`'s pass B (`--diff-sim`) was blocked by finding F5;
  [`SIGNOFF-AUTOMATION-EXPANSION.3`](SIGNOFF-AUTOMATION-EXPANSION.md) landed the fix and the
  stated unblock condition was met — a `--diff-sim` run over `motif-max` seed 1 now returns
  **0 findings**. The description below is kept as the record of what was blocked and why. `src/diff_sim/mod.rs::normalize_trace` keeps only lines whose every
  whitespace token is *entirely* ASCII hex, so a 4-state simulator's `xx` line is
  **dropped** while the 2-state simulator's `00` line is **kept**; the survivors are then
  compared **positionally**, manufacturing both a length and a content mismatch. Any DUT
  that reads uninitialized state — i.e. every inferrable memory — therefore reports a false
  `cross_sim_mismatch`. **Unblock condition:** `SIGNOFF-AUTOMATION-EXPANSION.3` lands and a
  `--diff-sim` run over `motif-max` seed 1 comes back clean. Pass A
  (acceptance + divergence) is **not** blocked and `.5c` may run it alone.
- Otherwise none. (Independent of the six usability lanes; reuses closed
  `SV-VERSION-TARGETING` + Phase-6 surfaces.)

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7l.1` | CLI/config/MCP parity, hierarchy output, catalog metadata, 100 native pairs, config tests and pinned mdBook. | 345 converted constants, 25,600 matching Icarus comparisons and byte-identical canonical defaults. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.14a` | Retained memory form and dependencies, native CLI/config/MCP, paired Icarus behavior, tool acceptance, default reproducibility and pinned mdBook. | Five forms and 800 sample points match. All six default exports are byte-identical. Schema 1.75 reports both additive fields. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.14b` | Retained FSM tables and dependencies, native CLI/config/MCP, paired Icarus behavior, synthesis, canonical exports and pinned mdBook. | Both FSM forms, 320 matching sample points and identical default RTL. The live provenance query reports both selector input names. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.14d` | Focused reachability checks, before-and-after CLI fanout and sharing counts, RTL byte comparison and pinned mdBook. | All seven stateful variants report their structural uses, and all 14 enabled or disabled RTL files match. |
| `2026-12-07` | `CAPABILITY-BREADTH-EXPANSION.14e` | Before-and-after fixture replay, 40 procedural case rows and named steering checks. | Both syntax tests and the registry-driven check for eight knob bindings pass. |
| `2026-12-07` | `CAPABILITY-BREADTH-EXPANSION.14c` | Native paired simulation and synthesis, control interactions, config, hierarchy and MCP parity, plus full pinned local CI. | 27 pairs, 4,320 matching sample points, 1,446 tests passing and zero failures. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.13` | Focused library and CLI simulation, paired acceptance gate, source/metric count comparison, six canonical exports and pinned mdBook. | 48 clean tool operations, 30/30 library tests and matching four-state outputs. Canonical RTL is identical. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.12` | Paired CLI simulation, 29 library tests, six exported RTL comparisons, paired 12-DUT acceptance gate and pinned mdBook. | All four selector values match. Canonical RTL is identical. Both matrices have one existing Icarus warning, owned by `.13`. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.6e.2` | Current CLI sources, completed feature-gate DUT sources, emitted-column mutation and missing-row controls. | 277 rows agree on both source sets. The mutated flag and unmapped detectors fail independently. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.6e.1` | Historical report before and after the label correction, saved input hashes, detector controls and separate operand-position examples. | The corrected row retains all three recorded acceptances. The input hashes, 271 row total and status tallies match. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.9` | Two unit tests, synthetic public-CLI exports, bundle relocation, missing-header controls and normal regeneration. | Both source files and their companions regenerate byte-for-byte, and all six relocated tool checks pass. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.11` | Three CLI/config/MCP modes, four-state output and selector checks, focused tests and both qualifier tool gates. | 65,536 matched vectors, one proven unique casez and three priority fallbacks, 206 accepted tool operations and 30 configured skips. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.11` | Public CLI direct qualifier and independent single-label Icarus checks. | Both labels match the same Z-bearing selector. Repair scheduled before publication. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.10` | Exhaustive four-state CLI replay, three entry points, split/grouped output, Yosys SAT and mutation, and both affected tool gates. | 65,536 matched vectors, eight matching entry-point cases, 70 accepted tool operations, six configured skips, and six unchanged reproducibility exports. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.8.2` | Full pinned CI-equivalent checks and 15 downstream family gates on d8ac5b37. | 1,405 tests passed across 25 targets, both mdBook checks and all 14 doctrines passed. The tool gates accept 93 DUTs through 366 operations and record six Icarus skips. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.8.1` | Full-suite failure diagnosis, first-line and tab controls, space-bearing binary path and pinned book integration test. | Eight commands migrate to the repository invocation. Five integration tests exercise 81 runnable Bash blocks successfully. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7k.2` | Exact mdBook replay, independent qualifier count, removed-keyword control, shifted seed, optional differential simulation and shared-gate replay. | 22 clean tool operations, six Icarus skips and 128 matched unmasked tokens. The shifted seed has seven retention gaps with clean tool acceptance. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7k.1` | CLI/config/MCP parity, first-keyword comparison, overlap and static controls, four-state condition census, and Verilator assertions. | 36 qualifiers, 1,968 selector checks, 3,072 matched outputs and 30 clean tool operations on supported inputs. Icarus rejects all eight raw qualified inputs. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.10` | Paired Icarus run of native and projected seed-zero CasezMux blocks. | 18,164 output differences with Z-bearing inputs, no differences without Z. Scoped repair scheduled after feature verification. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7j.4` | Exact mdBook replay, independent source census, altered package width, shifted seed and required-tool controls. | 16 clean tool operations on the documented seed. A changed width removes a matched reference. Base seed 1 fails with two retention gaps despite clean tool acceptance. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7j.3` | CLI/config/MCP parity, token census, split/grouped package placement, time-scale composition, package-width mutation and four-state simulation. | Four packages, eight qualified references, 20 clean tool operations and 131,072 matched vectors. The changed width alters a simulated output. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7j.2` | Exact CLI/config/MCP parity, token census, split/grouped comparison, four-state simulation and inverted selector control. | Seven selectors, 28 clean tool operations and 137,216 paired vectors. Flipping the selector changes a simulated output. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7j.1` | CLI/config/MCP parity, type census, specialization and truncation checks, differential simulation, and exact mdBook replay. | Eight declarations, 28 clean tool operations, 2,304 paired four-state vectors and 576 unmasked differential tokens. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7i.5` | Exact mdBook replay, independent source census, shifted seed and changed-timescale controls, and header resume checks. | 12 tool operations pass. The shifted seed has three coverage gaps. Resume rejects a changed header and restores a missing one. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7i.4` | CLI/config/MCP parity, real header relocation, missing-header control, Icarus preprocessing, acceptance and differential checks. | Seven emitted includes, 12 relocated tool operations, eight MCP validation operations and 128 unmasked cross-simulator tokens. The grouped sibling layout passes the path-with-spaces control. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7i.3` | CLI/config/MCP parity, token census, Yosys keep checks before and after synthesis, an altered-attribute control, and paired Icarus simulation. | Six emitted and retained attributes, 20 clean tool operations and 65,536 matched four-state vectors. The control removes the recognized keep attribute. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7i.2` | CLI/config/MCP, directive census, grouped/split recovery, scope and diagnostic controls, and paired Icarus simulation. | Eight wrapped definitions, 64 directives, 24 clean tool operations and 65,536 matched four-state vectors. The removed time scale and injected implicit-wire controls detect their intended changes. |
| `2026-12-06` | `CAPABILITY-BREADTH-EXPANSION.7i.1` | CLI/config/MCP parity, token census, actual preprocessing, macro scope and missing-keyword controls, and downstream acceptance. | 32 invocations across five cases, six exact preprocessing comparisons, 24 clean tool operations and six unchanged canonical RTL exports. The missing keyword causes a compile failure. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7h.3` | Exact mdBook commands for both emission gates, source/metrics comparison, changed predicate, shifted seed and skipped tools. | 187 system function calls, 52 warning-free tool operations across both gates, four shifted-seed gaps and both skip options refused. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7h.2` | Seven CLI/config/MCP cases, independent census, node-driver checks, ordinary differential simulation and exhaustive Icarus vectors. | 484 queries, 28 tool operations, 262,128 four-state checks and 1,536 unmasked binary tokens. The changed one-hot predicate fails. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7h.1` | Six CLI/config/MCP cases, independent token census, original RTL normalization, paired specialized Icarus runs and differential simulation. | 19 $bits and two $clog2 queries, 24 tool operations, 4,356 paired four-state vectors and 768 unmasked binary tokens. Replacing the width query with a fixed value fails the specialization check. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.7` | Run the exact mdBook gate command, verify declared forms against physical RTL, and exercise shifted coverage, skipped tools, changed native keyword and Icarus warning controls. | 28 declarations, 36 accepted tool operations, zero gaps. The shifted seed reports two gaps despite clean tools. Each control detects its intended change. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.6` | Six CLI/config/MCP cases, one-writer census, independent member reads, unequal-width and changed-writer controls, and dual-simulator runs. | 19 declared unions, 24 tool operations, 4,612 four-state vectors and 768 unmasked binary tokens. Both changed-union controls fail. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.5` | Eight CLI/config/MCP cases, legacy child binding reproduction, actual declaration census, split/grouped files, independent Icarus bit-order check and differential runs. | Eight direct declarations, 16 direct tool operations, 640 paired vectors, and 512 unmasked tokens. The reversed range fails. The repaired typedef and direct hierarchies elaborate and retain the original canonical signatures. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.4` | Ten CLI/config/MCP cases, actual native and packed bit counts, Icarus size and signedness checks, and ordinary dual-simulator runs. | 18 native declarations, 28 tool operations, 25 paired four-state stimulus vectors and 1,152 unmasked cross-simulator tokens. All 10 mutated declarations fail their assertions. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.3` | Five CLI/config/MCP pairs. Compare old and selected RTL, independently enumerate Icarus four-state results, and run the ordinary differential harness at 64 vectors per DUT. | 19 declarations, 20 tool checks, 516 four-state vectors, 64 grouped binary vectors, and 832 unmasked cross-simulator output tokens. The aggregate control keeps identical bytes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.2` | Four CLI/config/MCP pairs, integer assignment control, declaration census, four-state equivalence and tool plans. | All 28 declarations, 16 tool runs and 52 paired samples agree. The untyped assignment fails and the symbolic result control counts zero. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7g.1` | Seven CLI/config/MCP pairs, three state encodings and both decode modes, same-seed simulations, four acceptance checks and enum assignment controls. | All 28 tool operations and 12,300 paired simulation observations pass. The grouped design reports two enum declarations, and Icarus detects the untyped assignments. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7f.2` | Three strategies, six DUTs, census, pre-optimization cell mapping, changed comparison and disabled coverage controls. | All 24 tool checks pass. The 793 retained nodes match syntax and front-end cells. The gate catches a missing `case_eq` and refuses skipped Yosys. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7f.1` | Six CLI/config/MCP pairs, census and all four tool plans, node shapes, default bytes and four-state witness. | All 24 tool invocations accept. The 167 seed 42 gates cover eight kinds with 12 mixed-width connectives. All 4,096 four-state pairs match, and both changed expressions are detected. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2` | Nine-case gate, independent census, exact grouped and split pair, shifted seed, skipped tool and changed-file controls. | All 36 tool runs are warning-free. The grouped source matches the split definitions and ordinary CLI. The shifted shape, skipped tool and changed grouped source are detected. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1` | Two grouped designs, ordinary combined RTL, Icarus, physical hashes, fast and checked resume, data and layout mismatch controls, split gate. | One file and checkpoint hash per grouped design. Both resume paths agree and reject mismatches. Thirteen split files and four manifests match the prior run. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.12.3` | Eight CLI/config/MCP cases, per-definition census, prior RTL bytes, open slots and arrays, manifest and matrix reports. | Twenty-six definitions agree on all counts. The eight RTL artifacts are byte-identical. The seed 42 wildcard example records two source tokens and the recursive array case records 57 positional slots including seven open. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.12.2` | Seven CLI/config/MCP cases, per-definition census, prior RTL bytes, control-only wrapper, manifest and matrix reports. | Twelve definitions agree on all counts. Inline override lists count once per declaration and the control-only non-ANSI header counts when descendant ports are visible. All seven DUT artifacts are byte-identical. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.12.1` | Nine CLI/config/MCP cases, per-module and design census, prior RTL bytes, direct and zero-drive controls. | Twelve definitions agree on all counts. All nine artifacts keep their source bytes. Wide primitives and both nested loop headers contribute actual syntax counts. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.11.2` | Defparam gate, independent census, exact seeded array pair, shifted seed and skipped-tool controls, three existing shape gates. | Four scenarios meet exact counts and all 16 tool runs pass without warnings. The shifted seed fails with two count gaps and the skipped tool is refused. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.11.1` | Indexed and scalar probes, six CLI/config/MCP pairs, census, Verilator, both Yosys plans, Icarus, changed-width control. | All 16 bindings resolve at the direct widths and 4,096 generated samples agree. The mixed design preserves its unbound array. Changing one width is detected and both no-binding controls keep their bytes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.10.2` | Four portless scenarios, census, source pair, tool acceptance, skipped-tool and coverage gap controls. | Both positive shapes elaborate and both controls remain at zero. All 16 portless checks pass without warnings. Array and primitive gates pass and the shifted primitive seed still fails the coverage check. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.10.1` | Three paired hierarchies, flat control, CLI/config/MCP, source census, Verilator, Yosys, Icarus, split and grouped output. | Three portless cells elaborate with empty bindings and unchanged top interfaces. All 3,072 samples match, and removing the child definition fails Icarus. Six top names and the original source bytes are preserved. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.9.2` | Scalar, vector and expression-control matrix, shifted-seed coverage failure, existing instance-array gate, Icarus and Verilator truth reference. | Twelve acceptance invocations pass. Both simulators check every binary vector, and Icarus rejects a changed primitive on the first input. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.9.1` | Five CLI/config/MCP pairs, independent terminal check, scalar and vector truth probe, Icarus, Verilator, both Yosys plans, bit-level equivalence and changed-bit control. | All 42 declarations and 155 lanes match the counts and wiring. All 4,100 generated DUT samples match, and the proof detects a modified constant bit. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.8.2` | Six grouped and split designs, CLI/config/MCP parity, mixed-directory and failed-write retries, Icarus, Verilator, both Yosys plans and census. | All six top names, 24 definitions and 6,144 output samples match. Each manifest module resolves to the same group file, and retries produce the same bytes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.8.1` | Three real directory write errors and retries, RSS governor control and three manifest tests. | The original errors propagate with complete JSON and only finished records. Successful and retried output match the previous uninterrupted bytes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.7.2` | Four generated scenarios, syntax census, acceptance plans, separate coverage control, Icarus and Verilator state reference. | Sixteen acceptance invocations pass. The reference checks 1,024 cycles in each simulator and rejects a reversed input concatenation at cycle 1. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.7.1` | Five CLI/config/MCP pairs, directory manifests, binding maps, syntax census, Verilator lint, both Yosys plans, equivalence and Icarus element states. | Three declarations group seven logical instances. All 21 child bindings and 4,352 outputs agree. Two independently varying state registers agree with their originals over 1,024 cycles. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.6.3` | Five CLI/config/MCP pairs, independent header-order transform, Yosys binding reports, missing-middle-slot control, Icarus, Verilator lint, both synthesis plans, equivalence and syntax census. | All fourteen child binding maps and 3,584 output samples match. The census sees all 77 slots, including seven empty slots. Removing the middle slot changes the formal for the following binding. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.6.2` | Four CLI/config/MCP pairs, binding reports, same-name open control, Icarus, Verilator, both Yosys plans, equivalence and syntax census. | Eight wildcard associations preserve all ten child binding maps and all sampled outputs. Omitting the explicit open in the control changes all four bits of that binding. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.6.1` | Four CLI/config/MCP pairs, Yosys binding reports, Icarus, Verilator lint, both synthesis plans, equivalence and syntax census. | All ten child binding maps and 2,560 output samples agree. The two clocked cases use 16 implicit associations and preserve every open slot. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.5` | Five CLI/config/MCP pairs, positional Icarus testbench, Yosys interface reports, Verilator lint, both synthesis plans, equivalence and port census. | All eight elaborated interfaces and all sampled outputs agree. The two aggregate pairs preserve their type counts. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.4.2` | Two CLI/config/MCP pairs, Yosys interface reports, Icarus, Verilator lint, both synthesis plans, equivalence and syntax census. | All seven width overrides retain their values and all nine interfaces match between the two spellings. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.4.1` | External validator and Verilator controls, 35 validator tests, six parameterized hierarchy controls and six canonical exports. | Four invalid bindings now receive typed errors. All valid controls retain their original RTL bytes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.3` | Six CLI/config/MCP pairs, Icarus hierarchical iterator checks, Verilator lint, both Yosys plans, equivalence and region census. | All six pairs are equivalent, with 17 matching labels and two matching nested scopes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.2` | Four CLI/config/MCP pairs, Icarus, Verilator lint, both Yosys synthesis plans, equivalence and syntax census. | All four pairs are equivalent. The census finds one inline declaration per selected header and zero in controls. The frontier check exposed that 5.10 sorted before 5.2. Fixed-width suffixes restore the declared order. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7e.1` | Both selector values, six CLI/config/MCP cases, Icarus traces, flipped selector, Verilator lint, both synthesis plans and Yosys equivalence. | Selected arms return the direct values in every case. The flipped selector differs, and the census sees only the requested generate form. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2` | Three untouched CLI outputs against the same 256-pattern reference in Icarus and Verilator, A-priority control and default authored fixture. | Both simulators agree on timing and final stored data. The changed collision priority fails at pattern 4, and the authored mode still passes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1` | Census self-test, combined legacy RTL, both nine-case generated matrices and historical render. | Distinct legacy modules no longer alias their memory IDs. Each generated matrix contains three occurrences of each form. The historical report matches byte for byte. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2` | Yosys inference on both nine-case matrices, transparent read and aliased byte controls, disabled-tool control and checkpoint resume. | Every inferred form matches its timing and port counts. All byte-masked memories retain three groups and resume regenerates the inference record. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1` | Nine cases at seeds 0 and 42, retention controls, matrix flag registry, Verilator, both Yosys modes and Icarus. | Each module retained the specified form. All 72 tool invocations were accepted without warnings. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.7.1` | Eight CLI and MCP metrics cases, independent emitted counts, fourfold reuse, older reports, memory tests and canonical comparisons. | The three new counters match the emitted memory forms at both levels. One reused definition contributes one block and older reports default to zero. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.6` | Config and memory tests, two-level control bindings, nine flat and three nested CLI/config/MCP comparisons, width rejection, opt-out and canonical comparisons. | Each route agrees on the selected form and RTL. The legacy outputs retain their bytes. Schema 1.39 publishes the new form and port provenance. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.5a` | Public-API nested memory reproduction, Icarus before and after, identical-child control, 19 dedup tests, legacy and canonical comparisons. | The previous merge changed B from a5 to 5a. The fix preserves both wrapper definitions and produces 5a/a5. Identical children and their parents still merge. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.5` | IR slot validation and proof endpoints, 256 simulator patterns, Yosys inference and both synthesis plans, legacy and canonical comparisons. | Both reads sample the old word. Both distinct-address writes take effect, and B wins enabled same-address writes. One inferred memory contains two clocked ports in both directions. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.4` | IR validation and mask compaction, 256 patterns in both simulators, Yosys inference and both synthesis plans, legacy and canonical comparisons. | The read samples the old word. Disabled bytes retain their value, and Yosys retains two eight-bit write-enable groups in one memory. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.3.2` | Authored reverse-ID address, registered control, 119 introspection and 21 memory-related tests, CLI and MCP comparisons, six canonical exports, pinned hygiene, all-targets and mdBook. | The address participates in support, adjacency, reach and three-step depth and path analysis. Legacy emissions and reports match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.3.1` | Public authored IR emission, 256-pattern reference in both simulators, Yosys inference, both synthesis plans, clock and cycle checks, and legacy comparisons. | The emitted read follows its address between edges. A local asynchronous feedback cycle is rejected, and registered feedback validates. Legacy cases match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.2` | Memory-related tests, malformed ports, legacy CLI and MCP comparisons, canonical exports and mdBook. | Fifteen CLI cases and nine MCP provenance cases match the previous commit. Both legacy port shapes keep slot-zero emission. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.2b` | Valid authored hierarchy pairs through public metrics and dedup, identical-definition controls, 19 Rust tests and six canonical exports. | Distinct state definitions keep their own instance targets, and identical definitions still merge. The canonical exports match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.2a` | Standalone API reproduction, pre-fix and post-fix Rust checks, unused outputs, 12 generated controls, six canonical exports and the memory pipeline check. | Both authored forms validate and retain identical RTL through compaction. All generated controls match the prior build. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7d.1` | Shared authored reference in both simulators, three altered controls, Yosys memory inference, both synthesis plans and Verilator lint. | All 256 defined combinations agree. Each control fails as expected. All three top modules infer one memory with the expected port timing and enable groups. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.6` | Two widths and both synthesis plans, ordinary controls, inverted-output replay, independent syntax counts and book example. | Eight bounded questions prove. The plant is confirmed. Guarded cases use about eight times as many clauses at width four and 87 to 91 times as many at width eight. The saved historical inventory regenerates byte for byte. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.5.2` | Strategy-local missing-form and knob-off controls, two seeded matrices, independent integer checks in both simulators and a guard-removal control. | Each matrix passes 6 of 6 across four tool columns and retains all four operations per strategy. Both simulators match all 39168 reference checks. The unguarded control fails. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.5.1` | Retained-form and legacy-decoding tests, CLI and MCP parity, per-module RTL counts, pinned hygiene and mdBook. | Default, flat and hierarchy totals are 0, 15 and 99. Four child instances contribute their 15-gate definition once. All three RTL files match the prior commit. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.4` | Three strategies, old JSON and overrides, MCP parity and bounds, real downstream checks and zero-rate comparisons. | The three enabled cases retain 15, 18 and 19 guarded gates. CLI and MCP agree. Default and signed controls preserve their RTL bytes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.3` | Focused proof and width tests, table sharing and name collision, exported projection checks in both simulators and both Yosys plans, wrong-exponent control and default bytes. | Each width and exponent has one table. Four- and eight-bit results match the reference, and synthesis leaves no power cell. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.2` | Focused width and proof tests, public authored projection replay in both simulators, unguarded control, both Yosys plans, parameter lowering and six canonical exports. | Both simulators match all fixed and parameterized pairs, and both synthesis plans prove the inline fixture. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7c.1` | Exhaustive four- and eight-bit simulator checks, three failing controls, both synthesis plans, residual power-cell checks, four-bit netlist proof and mdBook. | The divisor guard preserves every nonzero value. Elaborated square and cube tables map completely and match the arithmetic reference. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.5.3a` | Saved report hash, decision and probe introduction order, pinned mdBook. | The report reproduces unchanged. Decision 0134 predates the probes by 827 seconds and locates the authored rules. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.5.3` | Tokenizer self-test, default and signed corpus recount, independent source counts, book command replay and historical report regeneration. | The two signed matrices contain 505 and 441 retained signed gates. The 271-row historical report reproduces byte for byte in ignored storage. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.5.2` | Per-strategy positive and missing-form controls, two seeded matrices, Yosys lowering and equivalence. | Each matrix passes 6 of 6 in all four columns and retains all eight operations per strategy. Both Yosys plans prove the repaired module. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.5.2a` | Pass-boundary IR checks, frame delivery, independent sign reference in both simulators and the original RTL as a control, both Yosys plans and default exports. | Interleaved signed self-comparisons deliver one-bit zero. Both simulators pass 1024 comparisons. The original RTL fails on the sign reference. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.5.1` | Signed and ordinary shift counts, legacy decoding, CLI and MCP parity and independent RTL enumeration, canonical exports and mdBook. | Default, flat and hierarchy counts are 0, 4 and 18. A child reused four times contributes its definition once. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.4` | Three strategies, old JSON and overrides, CLI and MCP parity and bounds, real tools, exhaustive generated mixed-cone replay and six exports. | Matched CLI and MCP RTL at 0.65. Both simulators match all 8192 mixed-cone inputs with a failing logical-shift control. Default bytes match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.3` | Focused wrapping and emitter tests, public authored probe in Icarus and Verilator, unsigned-literal control, Yosys and six canonical exports. | Both simulators match all 753664 output comparisons. The literal control fails and the canonical exports match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.2` | Focused proof, validation and emitter tests, public authored probe in Icarus and Verilator, Yosys, six canonical exports and pinned mdBook. | Both simulators match all 409600 output comparisons. Canonical RTL matches. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7b.1` | Icarus and Verilator reference, unsigned-shift control, Yosys lowering and synthesis, pinned mdBook. | Both simulations pass 8192 vectors with 4096 sign-sensitive comparisons each. The shift control fails. Yosys retains signed value and unsigned amount. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.6.4` | Focused metrics and gate tests, CLI and MCP count parity, 15 tool-matrix units, Yosys inference, paired netlist proof, both simulators and six export pairs. | Four acceptance columns pass without warnings. Both generated fixtures agree from a shared start, and the synchronous fixture proves in both plans with reset priority. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.6.3` | Config and generator tests, default bytes, MCP round trip, Icarus capture and hierarchy controls, Verilator lint, pinned hygiene and pinned mdBook. | Public inputs control capture and hold. CLI and MCP produce identical RTL, and dedicated registered routes retain their schedule. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.6.2` | Two targeted Rust tests, public authored IR timing, three tool checks, six release export pairs, pinned hygiene and pinned mdBook. | The enabled forms hold or capture at the declared edge, reset has priority, and Yosys infers the three expected enable cells. The six default outputs match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.6.1` | Public two-simulator comparison before and after the change, original RTL byte comparison, focused mixed-module test, pinned hygiene and pinned mdBook. | Seven of eight defined values differed before the change. All eight agree from the shared start, and the original RTL bytes match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.5.5` | Two focused Rust checks, CLI and MCP metrics, twelve matrix units and a one-bit generated capture. | All four tool columns pass 12/0. Icarus observes unknown startup and clock capture, both simulators agree from the controlled start, and Yosys infers one resetless register. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.5.4` | Five targeted Rust checks, paired generator outputs, MCP requests, and real tools on flat, hierarchy, and CDC fixtures. | The resetless form emits and validates through the normal entry points. Both netlist plans accept the observations, and default RTL bytes match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.5.3` | Clock-only and mixed hierarchy regressions, default RTL comparisons, and a real memory hierarchy check. | The baseline child-binding panic clears. Default outputs and both memory reset bindings are preserved. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.5.2` | Three Rust checks, paired public simulator runs, and four unaffected benchmark pairs. | The original comparison differs on all eight defined samples. Shared initial values produce eight matching samples, and the original emitted RTL is preserved. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.5.1` | Fourteen exact-merge checks, an authored clock-only Icarus fixture and six default RTL comparisons. | The corrected merge preserves the selected independent initial state and both registers capture the same D on the first clock. Default RTL bytes match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.5` | Public IR merge and Icarus before/after-first-clock control. | The baseline merges two independent resetless start values. The repair precedes oracle, hierarchy, configuration and coverage work. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.4.5` | Two focused Rust checks, CLI and MCP metrics, nine matrix units, paired Yosys inference and a 16-sample simulator control. | All four tool columns pass 9/0 with no warnings. Both simulators observe 33 changes on falling edges, and substituting a rising edge trips the check. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.4.4` | Eleven targeted Rust checks, paired CLI artifacts, legacy JSON, three MCP resource reads and downstream lint or elaboration. | Generated clocks follow the selected edge in all tested forms. Original default RTL bytes and hierarchy bindings are preserved. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.4.3` | Real mixed-edge replay with a baseline, two five-step proofs, eight local cuts, and four sampled fallback runs. | Icarus and 18 Verilator runs agree on the corrected trace. Rising-only bench bytes match the baseline in both start modes. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.4.2` | Three Rust checks, two mixed-edge real-tool fixtures with baseline controls and four legacy testbench comparisons. | Both old benches fail the edge assertion. Both corrected benches pass with matching Icarus and Verilator traces, and rising-edge defaults are byte-identical. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.4.1` | Six focused Rust tests, authored Icarus and Verilator timing, Yosys inference and six default RTL comparisons. | Both simulators observe the declared falling edge. The rising control fails and the inferred clock polarity is zero. Default RTL bytes match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.4` | Flop, FSM and memory clock events, sequential proof, differential timing and netlist replay. | The work is assigned to declaration, verification, generation and coverage slices. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.4` | Domain-aware metric controls, CLI and MCP, six live matrix units, paired Yosys inference, and Icarus and Verilator timing. | Four tool columns pass 6/0 with no gaps. Both simulation outputs match expectations and the Icarus control rejects the synchronous substitution. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2` | Seven focused tests, live CLI and MCP round-trips, legacy config and RTL comparisons, Icarus, Verilator and Yosys. | The enabled form emits active-high controls on all exercised DUT paths. Default generated bytes match. Both clients read the same generated RTL. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1` | Three release controls, four live hierarchy CLI configurations, one real standalone promotion, Verilator and Yosys, and six default RTL comparisons. | The two on-demand profile errors clear. The twelve library secondary child-control bindings drop to zero. A standalone and an uninstantiated library module still promote. The default RTL exports match. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.3` | Legacy seed 42 hierarchy and review of its clock promotion and child binding paths. | Early leaf promotion routed one child's new clock port from a combinational adder. The corrective slice precedes active-high generation. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2` | Paired whole-design proofs, two local cuts, and a mixed-polarity SAT and replay control. | The former child-only reset error becomes two three-cycle proofs. The local cuts also prove. Both mixed plans classify the first-step zero-start difference as `refines_unknown`, with 191 defined sampled bits agreeing. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1` | Focused fixtures, real mixed-polarity simulation with an inverted stimulus control, and four legacy testbench exports. | Icarus and Verilator agree exactly, the control changes the expected sample, and all four baseline files are byte-identical. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.2` | Read both Rust testbench builders and the Python whole-design and local netlist proof/replay paths. | Separate simulator stimulus and netlist verification into two slices sharing the generated reset naming convention. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3.1` | Six focused fixtures, public Rust client with Icarus and Verilator, baseline structural deduplication, six RTL exports, and seed 44/42 comparisons. | Both reset kinds assert at the declared level. The asynchronous register responds off-edge. Structural dedup preserves the two distinct leaves previously removed. Existing comparison RTL, an actual promoted design and default introspection stay byte-identical. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.3` | Domain ports, emitter reset sites, simulator stimulus and sequential proof boundaries. | Interface, verification and generation responsibilities are assigned to compatible slices. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.2` | Module and design introspection, MCP, paired Yosys inference, three live matrix units and simulator timing with a control. | All four enabled tool columns pass 3/0. Both simulators observe the expected reset timing, and the Icarus control flags a sync DUT that resets off-edge. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a.1` | Generator and override checks, legacy CLI byte comparison, public MCP analysis, Icarus and pinned checks. | Default SV stays byte-identical. The positive and mixed cases emit the selected reset mode. |
| `2026-12-05` | `CAPABILITY-BREADTH-EXPANSION.7a` | Generator allocation, public reset-kind emission and validation, provenance, clock-domain contract and Rule 5. | Synchronous reset has an existing IR path. The other accepted forms have distinct interface or state obligations. |
| `2026-06-17` | `CAPABILITY-BREADTH-EXPANSION` | `tree registered (docs-only); no code` | `registered` |
| `2026-06-22` | `CAPABILITY-BREADTH-EXPANSION.2a` | `decision 0024 written; empirical probe — verilator -Wall 1800-2012/2017/2023 + yosys both modes + iverilog -g2012 all ACCEPT warning-clean on the (state_q, sel) Mealy decode; enum/typedef + packed multidim arrays probed NOT version-distinctive (accepted at every mode); INDEX + tree + docs/TASK_TREE.md updated; mem-arch + KM self-checks` | `done` (docs-only; no code; DUT byte-identical) |
| `2026-06-22` | `CAPABILITY-BREADTH-EXPANSION.2b.1` | `cargo test green (full suite); snapshots 6/6 (Moore byte-identical); clippy -D warnings + fmt --check clean; downstream probe (seed 7, --fsm-prob 1.0 --fsm-mealy-prob 1.0) → 6 nested case(sel) decodes, ACCEPT warning-clean across Verilator -Wall 1800-2012/2017/2023 + Yosys both modes + Icarus -g2012; 2 new lib tests` | `done` (Mealy mechanism; default-off DUT byte-identical) |
| `2026-06-22` | `CAPABILITY-BREADTH-EXPANSION.2b.2a` | `num_mealy_fsm_modules DesignMetrics field + schema 1.12→1.13 (const + comment + all schema_version assertions in introspect/mod.rs + mcp/mod.rs + the schema-doc §6.3/§7); cargo test green (lib 589/0 + full); snapshots 6/6; clippy -D warnings + fmt clean; live --introspect (hierarchy, fsm_mealy_prob=1.0) → num_mealy_fsm_modules: 2 at schema 1.13` | `done` (metric queryable; default-off byte-identical) |
| `2026-06-22` | `CAPABILITY-BREADTH-EXPANSION.2b.2b` | `saw_mealy_fsm_design coverage fact + phase6_mealy_fsm scenario (= phase6_fsm + fsm_mealy_prob=1.0) + detection/merge/Phase4Hierarchy gap + phase6_mealy_fsm_scenario_is_non_vacuous test (count 222→225, gate designs 888→900) in src/bin/tool_matrix.rs; cargo test green (tool_matrix bin 79/0, lib 589/0, snapshots 6/6 byte-identical); clippy --all-targets -D warnings + fmt clean; PRIMARY proof — focused harness-faithful downstream run (seed 7, the exact phase6_mealy_fsm shape) ACCEPT warning-clean across verilator --top-module + Yosys both modes + iverilog -g2012 -s top; the --phase4-hierarchy-gate run enforces coverage_gaps=[] incl. saw_mealy_fsm_design (gap-enforcement + non-vacuity unit-proven; 224 non-Mealy scenarios unchanged from the r87/phase6-fsm-p1 banks)` | `done` (Mealy gate; default-off DUT byte-identical) |
| `2026-08-01` | `CAPABILITY-BREADTH-EXPANSION.3` | `decision 0044 written (KM answers: front-matter); by-construction argument read off src/emit/sv.rs:800-806 + :712-721 + src/gen/cone/motifs.rs:832-841; corpus measurement 50,761 case/casez blocks (120 modules × 3 strategies) 100 % FULL + PARALLEL with 0 nested / 0 unparsed / 0 violations, plus 130 FSM blocks (106 nested) 100 % FULL + PARALLEL; checker proven non-vacuous on a hand-written overlapping casez + default-less case (exit 1) AFTER v1 of the checker failed that same test and was rewritten; downstream ON-vs-OFF over 24 modules / 169 qualified blocks — verilator --lint-only 0/0, verilator -Wall × 2012/2017/2023 Δ=0 (68 vs 68), Yosys both modes 0 fail / 0 msg, cell counts identical 24/24, iverilog -g2012 exit 0; runtime verilator --binary --assert ZERO violations on a real CaseMux (exhaustive) and a real CasezMux with unique casez (20,000 vectors), negative control DOES fire; LRM §12.5.3 grounded against the local 2017 cache; INDEX + tree + docs/TASK_TREE.md + ROADMAP.md updated; mem-arch + KM + doctrine self-checks` | `done` (docs-only; no code; DUT byte-identical) — **one prior finding corrected**: `CasezMux` is parallel by construction; the pre-`.1` overlap claim is withdrawn |
| `2026-08-01` | `CAPABILITY-BREADTH-EXPANSION.4b.1` | `cargo check --all-targets + clippy --all-targets -D warnings + fmt --all --check clean; full cargo test green; lib 749 → 764 (+15 proofs); snapshots 6/6 BYTE-IDENTICAL. Firing proof (seed 7, 8 comb-only modules, 30 case/casez statements): off 30 bare/0 qualified, --unique-case-prob 1.0 30 unique/0 bare, --priority-case-prob 1.0 30 priority/0 bare. Behaviour preservation proven STRUCTURALLY: stripping the qualifier token from each ON corpus gives output byte-identical to OFF. Downstream — verilator --lint-only 0 exits/0 %Warning/0 %Error all three lanes; yosys both repo modes 0 fail/0 warn all three lanes with cell counts IDENTICAL 8/8; iverilog -g2012 exit 0 all three, priority silent, unique exactly 30 "vvp.tgt sorry:" and 0 "warning:". §9 vacuity probe on the REAL SOURCE: suppressing the emitter default: arm reddens full_violations; widening build_casez_patterns' mask reddens parallel_violations; both restored to zero diff` | `done` (live surface; default-off DUT byte-identical) — the `.3` corpus measurement now has a durable in-crate home |
| `2026-08-01` | `CAPABILITY-BREADTH-EXPANSION.4b.2a` | `cargo check --all-targets + clippy --all-targets -D warnings + fmt --all --check clean; full cargo test green; lib 764 → 765 (+1 proof, metrics_count_emitted_case_qualifiers_per_qualifier); snapshots 6/6 BYTE-IDENTICAL. Live --introspect at schema 1.28 (seed 7, comb-only case/casez-biased): default 0/0, --unique-case-prob 1.0 → 9 unique, --priority-case-prob 1.0 → 9 priority; each cross-checked against grep -cE over the emitted SV (9 and 9 — metric == emitted statements). Telemetry identity live: fires == metric == 9 with attempts 9, and with BOTH knobs at 1.0 priority_case_prob records no attempts and no fires (the .4a hit-skip, end-to-end). Schema propagated across the const + doc-comment history, 3 introspect + 18 mcp assertions, the schema-doc contract (3 current-version statements + a 1.27 → 1.28 changelog entry), TOOLBOX + USER_GUIDE envelopes, and 19 book example-JSON strings + 3 book "currently" statements; history refs (attributions, prior changelog entries, timeline rows, the api-reference anecdote) deliberately untouched; one KM evidence pointer reworded to name the const instead of its value` | `done` (metric queryable per decision `0017`; default-off DUT byte-identical) |
| `2026-08-01` | `CAPABILITY-BREADTH-EXPANSION.4b.3` | `book/src/structured-emission.md "A different kind of thing: case qualifiers" (NOT "the tenth surface", and placed AFTER "Combining the surfaces" so the projection/decoration boundary shows in the ToC) + book/src/knobs.md "Case-qualifier knobs" + USER_GUIDE prose entry and two CLI-table rows + the new KM card docs/knowledge/case-qualifiers-unique-priority.md (reverify measured: prints 9). Every claim re-measured against real output first, and ONE WAS WRONG: the draft cited .4b.1'"'"'s "8 modules / 30 blocks" beside a DIFFERENT command that actually yields 176 — corrected, and the strip-the-token diff re-run at that shape (empty diff). Digest commit backfilled c1cc6a1ff1f9 → 955e387 with a note recording why. mdbook build clean; cargo test --test book_examples 4/4; KM 113 → 114 facts; check_doctrines.sh 9/9` | `done` (docs-only; book in sync; DUT byte-identical) — **`.4b`, `.4` and the whole case-qualifier strand `.3`/`.4` are closed** |
| `2026-08-01` | `CAPABILITY-BREADTH-EXPANSION.4b.2b` | `cargo check --all-targets + clippy --all-targets -D warnings + fmt --all --check clean; full cargo test green; tool_matrix bin 115 → 125 proofs; snapshots 6/6 byte-identical. BANKED: docs/evidence/anvil-case-qualifier-gate-r1.md — 13 scenarios / 52 modules / 359 qualified statements (173 unique, 186 priority) / coverage_gaps = [] with saw_unique_case_qualifier + saw_priority_case_qualifier + saw_case_qualifier_beside_if_chain all lit / Verilator 52/0 / Yosys 52/0 BOTH modes / Icarus 28/0 = exactly the seven non-unique scenarios x 4. Co-occurrence scenario: 3 chains beside 23 qualifiers. Non-vacuity proven over the REAL run plan (4 modules/scenario from one Generator), which is how the 2-of-4 co-occurrence rate — and hence the load-bearing unit floor — was found; a claim about vocabulary collision was probed FALSE and retracted before the commit` | `done` (gate; default-off DUT byte-identical) — the lane's only **non-vacuous** exclusion is now exercised end-to-end |
| `2026-08-01` | `CAPABILITY-BREADTH-EXPANSION.4a` | `impl design-detail written to DEVELOPMENT_NOTES.md, grounded in a fresh read of current HEAD (src/ir/case_mux_if_emit.rs, src/emit/sv.rs:667-809, src/gen/cone/motifs.rs:832-841, src/gen/mod.rs:257/274/564/580, src/ir/types.rs:166/576, src/ir/knob_id.rs:220-253, src/config.rs:126/1084/1335/1720/1955/2082/2197-2204/2303-2364/2401/2806/2901, src/main.rs:555-557/1157, src/metrics.rs:398-411/1031, src/introspect/mod.rs:70, src/bin/tool_matrix.rs:1083/1677/4288/4326/5498/5550/6141/6432/6469/6475/7235-7244/8794); all five decision-0044 Open Questions resolved; the .4b impl points and the FULL/PARALLEL property-test shape pinned; tree + docs/TASK_TREE.md updated; mem-arch + KM + doctrine self-checks` | `done` (docs-only; no code; DUT byte-identical) — **two non-obvious findings**: the knob names force an explicit `knob_group` arm, and the `*_emit_prob` alternative would have silently conscripted the qualifiers into `--profile structured-emission-max`; and the `unique` tool plan needs a second pure-function-of-config predicate, not a widening of `verilator_only` |
| `2026-08-15` | `CAPABILITY-BREADTH-EXPANSION.5c` | `scripts/ram_guard.sh --threshold 90 -- python3 scripts/hunt_sweep.py --base-seed 1 --seeds 96 --tools verilator,yosys,iverilog --yosys-mode without-abc --divergence (Verilator 5.046 / Yosys 0.64 / Icarus 13.0). 10 profiles x 96 seeds = 960 artifacts, 957 clean, 3 findings, 0 declined, ram_guard EXIT 0, ~4,802 s against the ~6,336 s .5a predicted (UNDER budget). all-live ABORTED at exit 101 -- a PANIC in src/emit/sv.rs:857. Seed census: 1 of 96 all-live seeds (1.0 %) builds a design that fails ANVIL's own validate_design. A/B on seed 47: CLI exits 1 with the named error, anvil hunt exits 101 with the panic, because generate_dut_artifact emits without validating. 3 divergences, all yosys warn vs verilator+iverilog accept. ZERO plain rejections in 960 artifacts. No src/ change; cargo test green at .5a` | `done` (campaign; throwaway probe per the F4 constraint -- cited by no bare `anvil-<name>` token) — **the highest-entropy profile crashed the generator, which no gate covers** |
| `2026-08-14` | `CAPABILITY-BREADTH-EXPANSION.5b` | `Four of .5a's five findings homed as NAMED leaves in the trees whose LANE owns their subject, and the fifth reclassified. NEW LEAVES: SIGNOFF-AUTOMATION-EXPANSION.3 (F5, the manufactured cross_sim_mismatch — that tree's Goal names the --diff-sim surface and its Non-Goals bind counterexample fidelity), KNOB-ERGONOMICS-AND-PRESETS.3 (F1, --config silently dropping an unknown key — 0021 owns Config ingestion and the --steer surface that already errors by name), SEMANTIC-INTROSPECTION-EXPANSION.16 (F3, motif metrics that exist only in DesignMetrics — 0017's queryability clause), PHASE-5B-AGGREGATES.3 (F2, aggregate_prob inert in the flat lane). PHASE-5B-AGGREGATES REOPENED done -> active, which is the one homing that cost a docs/TASK_TREE.md row; it went there because F2 is the only finding with NO live lane and .5's acceptance forbids parking a generator defect in a breadth strand. Row budget measured, not assumed: 20,248 -> 20,417 B against a 20,480 B inclusive ceiling -2.17 forbids raising, leaving 63 B — the next tree that opens breaches, so -2.12's owned debt is now acute and is surfaced rather than absorbed. F4 RECLASSIFIED, NOT HOMED: evidence_digest.sh refusing a report with no coverage_gaps is the tool doing what it says, so the gap is a MISSING SHAPE in the evidence layer and a constraint on .5c's evidence disposition, already written into .5c's acceptance at .5a; minting a defect leaf for correct behaviour would be the mis-homing this tree's acceptance warns about. Each new leaf carries .5a's reproducer verbatim and states what must be DECIDED rather than assumed (F5: three candidate x/z semantics; F1: the deny_unknown_fields backward-compatibility direction; F3: per-module metric vs design-metric shape; F2: whether .2.1's instantiated-module scoping survives the extension). CHECKS: python3 scripts/frontier_integrity.py — 91 trees, 265 rows, 0 violations; bash scripts/check_doctrines.sh — 11/11 PASS; docs-only, no src/ change ⇒ DUT byte-identical by construction (the full cargo suite was green at .5a). TWO Last-updated fields deliberately untouched (SEMANTIC-INTROSPECTION-EXPANSION, SIGNOFF-AUTOMATION-EXPANSION) — pre-0063 accretion this slice may neither grow (gated) nor delete (landed layer-B); KNOB-ERGONOMICS-AND-PRESETS carried a bare date and was overwritten in place.` | `done` (docs-only; 4 findings owned, 1 reclassified; DUT byte-identical) — **every `.5a` finding now has a named owner or a stated reason it needs none** |
| `2026-08-14` | `CAPABILITY-BREADTH-EXPANSION.5a` | `NEW INSTRUMENT: scripts/hunt_sweep.py, the multi-profile campaign driver over anvil hunt (10/10 --self-test rows, rung R1 throughout: in-process rebinding + fabricated arguments, so negative_control.sh's exit 9 cannot occur). NOT a fork of scripts/anvil_hunt_action.sh, which resolves a released binary and runs ONE hunt with no profile axis, no config derivation and no aggregation. THE FOUR CURATED PROFILES ARE DERIVED, NEVER COPIED — the driver runs `anvil --profile X --dump-config`, because config::presets() is already their authority (0033); the seven breadth profiles ARE authoritative, no set in the repo enumerating them. CHECKS: python3 scripts/hunt_sweep.py --self-test 10/10 PASS; full cargo test green; no src/ change ⇒ DUT byte-identical by construction. COST CALIBRATION (Verilator 5.046 / Yosys 0.64 / Icarus 13.0; 2 seeds x 11 profiles, verilator+yosys+iverilog, yosys without-abc, no minimize): 132 s total = 66 s per seed-across-all-profiles; per profile s/seed — default 1.0, sv2023-upopts 1.0, types-max 1.0, duplication 1.0, motif-max 0.0, qualifiers-max 2.0, structured-emission-max 3.5, dedup-identity 9.0, all-live 13.5, deep-hierarchy 14.5, arithmetic-heavy 19.5. ALL 22 RUNS CLEAN, 0 findings. ARTIFACT SIZE (8 seeds, mean/max bytes): default 73,365/108,771 … all-live 2,577,781/3,737,099. ABC IS NOT AFFORDABLE AT SCALE, measured rather than assumed: --yosys-mode both on arithmetic-heavy exceeded 3 MINUTES on a single seed with yosys-abc at 2.2 GB RSS, against 19.5 s/seed without it — so the wide pass runs without-abc and ABC gets its own bounded pass. DIFF-SIM IS A DIFFERENT ORDER OF COST: 2 seeds took 57 s on default (vs 2 s), 70 s motif-max, 87 s structured-emission-max, 114 s all-live — a ~28x multiplier on the CHEAPEST profile. FIRING CENSUS (20 seeds/profile, generation + --introspect only, no tool spawned): every breadth profile is non-vacuous; all-live fires 26 of 26 declared knobs at once — aggregates, FSM, Mealy, memory, multi-clock, width parameterization, all eight emit-projections and both case qualifiers in ONE design, a combination no gate covers. FIVE FINDINGS, none from a scale run — see the Changelog entry for each with its reproducer. ONE CORRECTION LANDED MID-LEAF: the census first reported operand_duplication_rate / mux_arm_duplication_rate as NEVER ROLLED, which is a false alarm — they have no KnobId row and are read as thresholds (m.operand_duplication_rate < 1.0), so their silence is correct. The fix DERIVES roll-capability from the binary (anvil --steer <name>=1.0 exits 1 on a non-knob) instead of pinning a list KnobId would falsify, and rows S8/S9 hold it: S8 requires a fabricated name rejected AND some real knob accepted (a phrasing that cannot go stale), S9 rebinds the probe to each constant and requires every declared knob to swap buckets — a leg returning a constant passes neither half.` | `done` (instrument + calibration + campaign design; docs/scripts only; no `src/` change; DUT byte-identical) — **`.5` split into `.5a` (done) / `.5b` (findings) / `.5c` (the campaign); pass B is BLOCKED by F5** |
| `2026-06-22` | `CAPABILITY-BREADTH-EXPANSION.2b.3` | `book sequential.md "FSM outputs: Moore vs Mealy" + byte-verified runnable example (passing in tests/book_examples; emitted module Verilator -Wall 2012/2017/2023 + Yosys both + Icarus clean); knobs.md fsm_mealy_prob entry + metric-table row + corrected stale line; USER_GUIDE --fsm-mealy-prob row; README --fsm-mealy-prob bullet; new KM card docs/knowledge/fsm-mealy-outputs.md (working reverify, cross-linked to 0024); deferred schema 1.12→1.13 book-example refresh (api-tools/agent-mcp/api-introspection/api-reference; provenance kept at 1.12); mdbook build clean; KM regen+check green (60 facts)` | `done` (docs-only; book back in sync; DUT byte-identical) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CAPABILITY-BREADTH-EXPANSION.7l.1` | `CAPABILITY-BREADTH-EXPANSION.7l.1 — emit binary sized constants` | Add a typed constant radix and verify the native pair through the public entry points. |
| `CAPABILITY-BREADTH-EXPANSION.14a` | `CAPABILITY-BREADTH-EXPANSION.14a — compose memory datapaths` | Add opt-in memory datapaths and publish schema 1.75. |
| `CAPABILITY-BREADTH-EXPANSION.14b` | `CAPABILITY-BREADTH-EXPANSION.14b — compose FSM datapaths` | Extend stateful composition to Moore and Mealy FSMs. |
| `CAPABILITY-BREADTH-EXPANSION.14d` | `CAPABILITY-BREADTH-EXPANSION.14d — count stateful signal uses` | Share and verify enumeration of stateful input bindings. |
| `CAPABILITY-BREADTH-EXPANSION.14e` | `CAPABILITY-BREADTH-EXPANSION.14e — repair pipeline test fixtures` | Keep case fixtures dynamic and verify the actual motif registry. |
| `CAPABILITY-BREADTH-EXPANSION.14c` | `CAPABILITY-BREADTH-EXPANSION.14c — verify stateful composition` | Close the stateful composition option after the native and pinned local checks. |
| `CAPABILITY-BREADTH-EXPANSION.13` | `CAPABILITY-BREADTH-EXPANSION.13 — keep literal muxes inline` | Keep literal muxes as continuous assignments and count the emitted procedural blocks. |
| `CAPABILITY-BREADTH-EXPANSION.12` | `CAPABILITY-BREADTH-EXPANSION.12 — preserve procedural mux values` | Use the inline mux expression in the procedural fallback and verify all selector states. |
| `CAPABILITY-BREADTH-EXPANSION.6e.2` | `CAPABILITY-BREADTH-EXPANSION.6e.2 — verify emitted inventory rows` | Checks the emitted column with current sources and keeps a missing-row control. |
| `CAPABILITY-BREADTH-EXPANSION.6e.1` | `CAPABILITY-BREADTH-EXPANSION.6e.1 — correct the XNOR inventory row` | Normalizes the historical label at read time and links the completed census from the coverage non-goal. |
| `CAPABILITY-BREADTH-EXPANSION.9` | `CAPABILITY-BREADTH-EXPANSION.9 — bundle assignment headers` | Publishes bundle-relative header paths and a generation-only recipe for include configurations. |
| `CAPABILITY-BREADTH-EXPANSION.11` | `CAPABILITY-BREADTH-EXPANSION.11 — prove direct case uniqueness` | Checks the selector and labels before rolling, emitting or counting a direct unique case qualifier. |
| `CAPABILITY-BREADTH-EXPANSION.10` | `CAPABILITY-BREADTH-EXPANSION.10 — preserve four-state casez selection` | Keeps native first-match decoding and disjoint ordinal conditions. |
| `CAPABILITY-BREADTH-EXPANSION.8.2` | `CAPABILITY-BREADTH-EXPANSION.8.2 — verify the completed DUT expansion` | Records the pinned and downstream checks on the repaired revision. |
| `CAPABILITY-BREADTH-EXPANSION.8.1` | `CAPABILITY-BREADTH-EXPANSION.8.1 — repair runnable book examples` | Uses the repository build command and tightens book harness command handling. |
| `CAPABILITY-BREADTH-EXPANSION.7k.2` | `CAPABILITY-BREADTH-EXPANSION.7k.2 — gate procedural if qualifiers` | Requires retained qualifiers and the measured acceptance columns. |
| `CAPABILITY-BREADTH-EXPANSION.7k.1` | `CAPABILITY-BREADTH-EXPANSION.7k.1 — emit procedural if qualifiers` | Qualifies retained disjoint equality and masked equality chains. |
| `CAPABILITY-BREADTH-EXPANSION.7j.4` | `CAPABILITY-BREADTH-EXPANSION.7j.4 — gate parameter and package forms` | Checks parameter types, selector literals and concrete package width bindings. |
| `CAPABILITY-BREADTH-EXPANSION.7j.3` | `CAPABILITY-BREADTH-EXPANSION.7j.3 — package guarded power widths` | Uses per-module integer width constants in guarded power table entry counts. |
| `CAPABILITY-BREADTH-EXPANSION.7j.2` | `CAPABILITY-BREADTH-EXPANSION.7j.2 — emit unbased output selectors` | Both fill literals preserve the scalar selector in generated if and case output regions. |
| `CAPABILITY-BREADTH-EXPANSION.7j.1` | `CAPABILITY-BREADTH-EXPANSION.7j.1 — emit width parameter types` | Adds untyped and signed 32-bit logic alternatives to existing int width parameters. |
| `CAPABILITY-BREADTH-EXPANSION.7i.5` | `CAPABILITY-BREADTH-EXPANSION.7i.5 — gate preprocessor forms` | Checks source counts, companion files and warning-free acceptance in all four columns. |
| `CAPABILITY-BREADTH-EXPANSION.7i.4` | `CAPABILITY-BREADTH-EXPANSION.7i.4 — bundle portable DUT includes` | Publishes the companion header with relative paths and materializes it for controlled compilation and differential simulation. |
| `CAPABILITY-BREADTH-EXPANSION.7i.3` | `CAPABILITY-BREADTH-EXPANSION.7i.3 — emit synthesis keep attributes` | Marks the first eligible module-scope retained gate declaration and counts the actual annotation. |
| `CAPABILITY-BREADTH-EXPANSION.7i.2` | `CAPABILITY-BREADTH-EXPANSION.7i.2 — emit module directives` | Wraps all generated module definitions, including portless children, in compilation directives. |
| `CAPABILITY-BREADTH-EXPANSION.7i.1` | `CAPABILITY-BREADTH-EXPANSION.7i.1 — emit output assignment macros` | Uses locally defined and undefined macro aliases for ordinary output assignments. |
| `CAPABILITY-BREADTH-EXPANSION.7h.3` | `CAPABILITY-BREADTH-EXPANSION.7h.3 — gate system functions` | Requires matching retained function counts and warning-free acceptance in all four tool columns. |
| `CAPABILITY-BREADTH-EXPANSION.7h.2` | `CAPABILITY-BREADTH-EXPANSION.7h.2 — emit combinational bit queries` | Emits appropriately sized population counts and one-hot queries through ordinary combinational cones. |
| `CAPABILITY-BREADTH-EXPANSION.7h.1` | `CAPABILITY-BREADTH-EXPANSION.7h.1 — emit output width queries` | Sizes forwarding declarations with $bits and reports actual $bits and $clog2 width queries. |
| `CAPABILITY-BREADTH-EXPANSION.7g.7` | `CAPABILITY-BREADTH-EXPANSION.7g.7 — gate ordinary data types` | Requires retained declaration counts in real sources and clean acceptance in all four tool columns. |
| `CAPABILITY-BREADTH-EXPANSION.7g.6` | `CAPABILITY-BREADTH-EXPANSION.7g.6 — emit packed output unions` | Emits one equal-width packed union in each original output drive and counts the declarations. |
| `CAPABILITY-BREADTH-EXPANSION.7g.5` | `CAPABILITY-BREADTH-EXPANSION.7g.5 — emit direct packed array ports` | Emits actual packed dimensions on eligible ports and restores legal instantiated library interfaces. |
| `CAPABILITY-BREADTH-EXPANSION.7g.4` | `CAPABILITY-BREADTH-EXPANSION.7g.4 — emit native integer outputs` | Adds five unsigned native-width output forms, metrics by type and differential width support. |
| `CAPABILITY-BREADTH-EXPANSION.7g.3` | `CAPABILITY-BREADTH-EXPANSION.7g.3 — emit two-state outputs` | Adds the ordinary output type, actual declaration counts and differential reader support for both header styles. |
| `CAPABILITY-BREADTH-EXPANSION.7g.2` | `CAPABILITY-BREADTH-EXPANSION.7g.2 — emit enum case results` | Builds literal-valued cases and reports their real enum declarations. |
| `CAPABILITY-BREADTH-EXPANSION.7g.1` | `CAPABILITY-BREADTH-EXPANSION.7g.1 — emit enum FSM states` | Adds a typed declaration projection with counts and FSM provenance. |
| `CAPABILITY-BREADTH-EXPANSION.7f.2` | `CAPABILITY-BREADTH-EXPANSION.7f.2 — gate extended logic operators` | Requires eight retained kinds per strategy and documents the case comparison cell witness. |
| `CAPABILITY-BREADTH-EXPANSION.7f.1` | `CAPABILITY-BREADTH-EXPANSION.7f.1 — emit extended logic operators` | Adds typed operators, default-off selection and retained counts. |
| `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2` | `CAPABILITY-BREADTH-EXPANSION.7e.12.4.2 — gate hierarchy syntax` | Requires measured syntax and checks the physical grouped source against the paired split design. |
| `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1` | `CAPABILITY-BREADTH-EXPANSION.7e.12.4.1 — group matrix DUT sources` | Gives adapters and resume a physical source list with a separate definition report. |
| `CAPABILITY-BREADTH-EXPANSION.7e.12.3` | `CAPABILITY-BREADTH-EXPANSION.7e.12.3 — count emitted connections` | Shares the emitter's association selection and records the actual source counts. |
| `CAPABILITY-BREADTH-EXPANSION.7e.12.2` | `CAPABILITY-BREADTH-EXPANSION.7e.12.2 — count headers and overrides` | Counts declared headers and inline width overrides using the design context. |
| `CAPABILITY-BREADTH-EXPANSION.7e.12.1` | `CAPABILITY-BREADTH-EXPANSION.7e.12.1 — count emitted generate syntax` | Reports the conditional forms, inline genvars and bare constructs selected by the emitter. |
| `CAPABILITY-BREADTH-EXPANSION.7e.11.2` | `CAPABILITY-BREADTH-EXPANSION.7e.11.2 — gate defparam overrides` | Requires statement and array counts through the ordinary downstream plans. |
| `CAPABILITY-BREADTH-EXPANSION.7e.11.1` | `CAPABILITY-BREADTH-EXPANSION.7e.11.1 — emit defparam overrides` | Renders typed width bindings after scalar declarations and counts the statements. |
| `CAPABILITY-BREADTH-EXPANSION.7e.10.2` | `CAPABILITY-BREADTH-EXPANSION.7e.10.2 — gate portless DUT children` | Checks both source counts and documents the focused replay. |
| `CAPABILITY-BREADTH-EXPANSION.7e.10.1` | `CAPABILITY-BREADTH-EXPANSION.7e.10.1 — emit portless DUT children` | Adds a portless definition and instance with source counters and MCP analysis. |
| `CAPABILITY-BREADTH-EXPANSION.7e.9.2` | `CAPABILITY-BREADTH-EXPANSION.7e.9.2 — gate bitwise primitives` | Requires primitive counts and replays all binary inputs against the independent reference. |
| `CAPABILITY-BREADTH-EXPANSION.7e.9.1` | `CAPABILITY-BREADTH-EXPANSION.7e.9.1 — emit bitwise primitives` | Selects scalar bitwise primitives and expands wide gates into one scalar instance per bit. |
| `CAPABILITY-BREADTH-EXPANSION.7e.8.2` | `CAPABILITY-BREADTH-EXPANSION.7e.8.2 — group DUT design files` | Streams one file per hierarchy and exposes its relative path in the manifest and MCP. |
| `CAPABILITY-BREADTH-EXPANSION.7e.8.1` | `CAPABILITY-BREADTH-EXPANSION.7e.8.1 — keep failure manifests valid` | Finishes the manifest's completed prefix and preserves the artifact error. |
| `CAPABILITY-BREADTH-EXPANSION.7e.7.2` | `CAPABILITY-BREADTH-EXPANSION.7e.7.2 — gate DUT instance arrays` | Requires realized array shapes and adds an independent clocked element replay. |
| `CAPABILITY-BREADTH-EXPANSION.7e.7.1` | `CAPABILITY-BREADTH-EXPANSION.7e.7.1 — emit DUT instance arrays` | One grouping drives array syntax, element identities and structural metrics. |
| `CAPABILITY-BREADTH-EXPANSION.7e.6.3` | `CAPABILITY-BREADTH-EXPANSION.7e.6.3 — emit positional connections` | Preserves child port order and every empty binding slot. Closes the connection-style parent. |
| `CAPABILITY-BREADTH-EXPANSION.7e.6.2` | `CAPABILITY-BREADTH-EXPANSION.7e.6.2 — emit wildcard connections` | Groups same-name bindings and preserves explicit expressions and open ports. |
| `CAPABILITY-BREADTH-EXPANSION.7e.6.1` | `CAPABILITY-BREADTH-EXPANSION.7e.6.1 — emit implicit connections` | Renders matching bound identifiers as implicit associations and preserves open outputs. |
| `CAPABILITY-BREADTH-EXPANSION.7e.5` | `CAPABILITY-BREADTH-EXPANSION.7e.5 — emit non-ANSI ports` | Uses the same emitted ports and types with separate body declarations. |
| `CAPABILITY-BREADTH-EXPANSION.7e.4.2` | `CAPABILITY-BREADTH-EXPANSION.7e.4.2 — emit positional width overrides` | Selects the declared first slot for an existing width override. |
| `CAPABILITY-BREADTH-EXPANSION.7e.4.1` | `CAPABILITY-BREADTH-EXPANSION.7e.4.1 — validate parameter bindings` | Resolves the width override once per child instance and checks the declared contract. |
| `CAPABILITY-BREADTH-EXPANSION.7e.3` | `CAPABILITY-BREADTH-EXPANSION.7e.3 — emit bare generate constructs` | Selects implicit regions around existing DUT generate forms and counts their scopes. |
| `CAPABILITY-BREADTH-EXPANSION.7e.2` | `CAPABILITY-BREADTH-EXPANSION.7e.2 — declare genvars inline` | Moves each selected genvar declaration into its matching loop header. |
| `CAPABILITY-BREADTH-EXPANSION.7e.1` | `CAPABILITY-BREADTH-EXPANSION.7e.1 — emit DUT output generate forms` | Selects original output assignments in named generate-if and generate-case arms. |
| `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2` | `CAPABILITY-BREADTH-EXPANSION.7d.7.3.2 — test generated memory behavior` | Runs the emitted forms against the shared independent word model. |
| `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1` | `CAPABILITY-BREADTH-EXPANSION.7d.7.3.1 — count local memory spellings` | Scopes memory spelling counts to a declaring module and records the measured inventory. |
| `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2` | `CAPABILITY-BREADTH-EXPANSION.7d.7.2.2 — verify inferred memory ports` | Uses actual Yosys cell data to check the selected memory form. |
| `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1` | `CAPABILITY-BREADTH-EXPANSION.7d.7.2.1 — gate generated memory forms` | Covers three generated memory forms under each construction strategy and requires their retention. |
| `CAPABILITY-BREADTH-EXPANSION.7d.7.1` | `CAPABILITY-BREADTH-EXPANSION.7d.7.1 — count retained memory forms` | Publishes the three retained block counts at module and design level in schema 1.40. |
| `CAPABILITY-BREADTH-EXPANSION.7d.6` | `CAPABILITY-BREADTH-EXPANSION.7d.6 — select generated memory forms` | Adds the shared selector, whole-byte width validation and hierarchy control exposure. |
| `CAPABILITY-BREADTH-EXPANSION.7d.5a` | `CAPABILITY-BREADTH-EXPANSION.7d.5a — preserve child bindings` | Structural dedup compares the child definition and parameter bindings at each instance slot. |
| `CAPABILITY-BREADTH-EXPANSION.7d.5` | `CAPABILITY-BREADTH-EXPANSION.7d.5 — emit true dual-port memory` | Adds two full ports with one clock, read-first timing and B collision priority. |
| `CAPABILITY-BREADTH-EXPANSION.7d.4` | `CAPABILITY-BREADTH-EXPANSION.7d.4 — emit byte-masked memory writes` | Binds and reports the byte mask and emits independent byte assignments. |
| `CAPABILITY-BREADTH-EXPANSION.7d.3.2` | `CAPABILITY-BREADTH-EXPANSION.7d.3.2 — trace continuous read addresses` | Shares the combinational read-address edge across the affected analyses. |
| `CAPABILITY-BREADTH-EXPANSION.7d.3.1` | `CAPABILITY-BREADTH-EXPANSION.7d.3.1 — emit asynchronous memory reads` | Adds the authored continuous read and validates local address dependencies. |
| `CAPABILITY-BREADTH-EXPANSION.7d.2` | `CAPABILITY-BREADTH-EXPANSION.7d.2 — represent ordered memory ports` | Uses first-class write bindings and read slot identities. |
| `CAPABILITY-BREADTH-EXPANSION.7d.2b` | `CAPABILITY-BREADTH-EXPANSION.7d.2b — hash memory and FSM definitions` | Includes live state configuration in canonical structural signatures. |
| `CAPABILITY-BREADTH-EXPANSION.7d.2a` | `CAPABILITY-BREADTH-EXPANSION.7d.2a — preserve compacted state inputs` | Keeps retained memory and FSM sources reachable and remaps their node IDs. |
| `CAPABILITY-BREADTH-EXPANSION.7d.1` | `CAPABILITY-BREADTH-EXPANSION.7d.1 — define memory port contracts` | Records the timing, mask and collision rules and a hand-authored reference. |
| `CAPABILITY-BREADTH-EXPANSION.7c.6` | `CAPABILITY-BREADTH-EXPANSION.7c.6 — document guarded proof costs` | Records measured proof and syntax counts and aligns the census metadata with the emitter. |
| `CAPABILITY-BREADTH-EXPANSION.7c.5.2` | `CAPABILITY-BREADTH-EXPANSION.7c.5.2 — gate guarded arithmetic` | Enforces retained guarded arithmetic in every construction strategy. |
| `CAPABILITY-BREADTH-EXPANSION.7c.5.1` | `CAPABILITY-BREADTH-EXPANSION.7c.5.1 — count retained guarded gates` | Exposes a module and design count through schema 1.38. |
| `CAPABILITY-BREADTH-EXPANSION.7c.4` | `CAPABILITY-BREADTH-EXPANSION.7c.4 — generate guarded arithmetic` | Adds a bounded default-off scalar decision in Config, CLI and MCP. |
| `CAPABILITY-BREADTH-EXPANSION.7c.3` | `CAPABILITY-BREADTH-EXPANSION.7c.3 — add bounded square and cube` | Adds authored power with width validation, proof semantics and shared elaborated tables. |
| `CAPABILITY-BREADTH-EXPANSION.7c.2` | `CAPABILITY-BREADTH-EXPANSION.7c.2 — add guarded division and remainder` | Shares the divisor guard across IR proofs and emission routes. |
| `CAPABILITY-BREADTH-EXPANSION.7c.1` | `CAPABILITY-BREADTH-EXPANSION.7c.1 — define guarded arithmetic` | Defines the guard and constant table contract in decision 0136. |
| `CAPABILITY-BREADTH-EXPANSION.7b.5.3a` | `CAPABILITY-BREADTH-EXPANSION.7b.5.3a — link the construct rulings` | Repairs the inventory locator in decision 0134. |
| `CAPABILITY-BREADTH-EXPANSION.7b.5.3` | `CAPABILITY-BREADTH-EXPANSION.7b.5.3 — publish signed syntax inventory` | Keeps the report out of Git and documents the default and signed measurements. |
| `CAPABILITY-BREADTH-EXPANSION.7b.5.2` | `CAPABILITY-BREADTH-EXPANSION.7b.5.2 — gate signed operators` | Requires retained signed operations in each strategy. |
| `CAPABILITY-BREADTH-EXPANSION.7b.5.2a` | `CAPABILITY-BREADTH-EXPANSION.7b.5.2a — preserve comparison width` | Returns the one-bit result at Interleaved frame delivery. |
| `CAPABILITY-BREADTH-EXPANSION.7b.5.1` | `CAPABILITY-BREADTH-EXPANSION.7b.5.1 — count retained signed gates` | Exposes schema 1.37 counts and classifies signed shift amounts. |
| `CAPABILITY-BREADTH-EXPANSION.7b.4` | `CAPABILITY-BREADTH-EXPANSION.7b.4 — generate signed expressions` | Exposes a shared default-off scalar decision in Config, CLI and MCP. |
| `CAPABILITY-BREADTH-EXPANSION.7b.3` | `CAPABILITY-BREADTH-EXPANSION.7b.3 — complete signed scalar forms` | Adds signed arithmetic, left shift, signed literals and an inline signed unary operand. |
| `CAPABILITY-BREADTH-EXPANSION.7b.2` | `CAPABILITY-BREADTH-EXPANSION.7b.2 — add core signed IR ops` | Implements signed resize, less-than and right shift through authored IR, proof and emission. |
| `CAPABILITY-BREADTH-EXPANSION.7b.1` | `CAPABILITY-BREADTH-EXPANSION.7b.1 — define signed widths` | Sets the bit-vector and conversion contract and keeps the reference fixture. |
| `CAPABILITY-BREADTH-EXPANSION.7a.6.4` | `CAPABILITY-BREADTH-EXPANSION.7a.6.4 — count and gate flop enables` | Adds the enabled-flop metric and closes the five accepted flop forms. |
| `CAPABILITY-BREADTH-EXPANSION.7a.6.3` | `CAPABILITY-BREADTH-EXPANSION.7a.6.3 — generate data-input flop enables` | Ordinary flops can use an existing primary input bit as their enable. |
| `CAPABILITY-BREADTH-EXPANSION.7a.6.2` | `CAPABILITY-BREADTH-EXPANSION.7a.6.2 — carry authored flop enables through the IR` | Preserves optional one-bit guards through validation, liveness, analysis, identity and emission. |
| `CAPABILITY-BREADTH-EXPANSION.7a.6.1` | `CAPABILITY-BREADTH-EXPANSION.7a.6.1 — align guarded resetless simulator starts` | Initializes guarded resetless registers only in the comparison copy. |
| `CAPABILITY-BREADTH-EXPANSION.7a.5.5` | `CAPABILITY-BREADTH-EXPANSION.7a.5.5 — count and gate resetless flops` | Adds the metric and completes the resetless generation lane. |
| `CAPABILITY-BREADTH-EXPANSION.7a.5.4` | `CAPABILITY-BREADTH-EXPANSION.7a.5.4 — generate resetless flops` | Adds the probability knob and settles reset controls after construction. |
| `CAPABILITY-BREADTH-EXPANSION.7a.5.3` | `CAPABILITY-BREADTH-EXPANSION.7a.5.3 — bind clock-only children` | Shares clock and reset binding logic across planned and helper children. |
| `CAPABILITY-BREADTH-EXPANSION.7a.5.2` | `CAPABILITY-BREADTH-EXPANSION.7a.5.2 — align resetless simulator starts` | Applies shared zero-start comparison to resetless flops. |
| `CAPABILITY-BREADTH-EXPANSION.7a.5.1` | `CAPABILITY-BREADTH-EXPANSION.7a.5.1 — keep resetless flops independent` | Exact state sharing requires a reset that establishes equality. |
| `CAPABILITY-BREADTH-EXPANSION.7a.5` | `CAPABILITY-BREADTH-EXPANSION.7a.5 — scope resetless flop generation` | Records the confirmed startup-state defect and the order for resolving it. |
| `CAPABILITY-BREADTH-EXPANSION.7a.4.5` | `CAPABILITY-BREADTH-EXPANSION.7a.4.5 — count and gate falling-edge flops` | Adds the metric, completes the clock-edge lane, and hands off to resetless state. |
| `CAPABILITY-BREADTH-EXPANSION.7a.4.4` | `CAPABILITY-BREADTH-EXPANSION.7a.4.4 — generate falling-edge clocks` | Declares the selected edge for leaf, wrapper and promoted clocks. |
| `CAPABILITY-BREADTH-EXPANSION.7a.4.3` | `CAPABILITY-BREADTH-EXPANSION.7a.4.3 — align replay clock edges` | Keeps falling and rising domains in step in shared netlist replay. |
| `CAPABILITY-BREADTH-EXPANSION.7a.4.2` | `CAPABILITY-BREADTH-EXPANSION.7a.4.2 — drive differential benches by clock edge` | Aligns declared active transitions and supports the generated falling-edge convention. |
| `CAPABILITY-BREADTH-EXPANSION.7a.4.1` | `CAPABILITY-BREADTH-EXPANSION.7a.4.1 — declare and emit falling-edge clocks` | Adds per-port clock edge metadata and uses it consistently in state emission and identity. |
| `CAPABILITY-BREADTH-EXPANSION.7a.4` | `CAPABILITY-BREADTH-EXPANSION.7a.4 — scope declared clock edge` | Starts with optional clock metadata on the existing domain interface. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.4` | `CAPABILITY-BREADTH-EXPANSION.7a.3.4 — count and gate active-high async reset` | Counts retained flops, verifies both reset forms, and closes active-high reset. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2` | `CAPABILITY-BREADTH-EXPANSION.7a.3.3.2 — generate declared active-high resets` | Adds a default-off design-wide reset polarity option. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1` | `CAPABILITY-BREADTH-EXPANSION.7a.3.3.1 — keep child clocks on declared bindings` | Applies promotion after placement and keeps each domain's controls outside the data profile. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.3` | `CAPABILITY-BREADTH-EXPANSION.7a.3.3 — scope polarity and hierarchy controls` | Owns the early child clock promotion fix and the generator option. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2` | `CAPABILITY-BREADTH-EXPANSION.7a.3.2.2 — apply reset polarity in netlist checks` | Scopes reset premises to the compared interface and separates reset edges from replay clocks. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1` | `CAPABILITY-BREADTH-EXPANSION.7a.3.2.1 — drive declared reset levels in simulation` | Shares a clock and reset preamble between the IR and RTL stimulus builders. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.2` | `CAPABILITY-BREADTH-EXPANSION.7a.3.2 — scope reset verification paths` | Gives simulator stimulus and netlist constraints independent verification. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3.1` | `CAPABILITY-BREADTH-EXPANSION.7a.3.1 — declare and emit reset polarity` | Checks reset polarity in validation, emission and identity proofs. |
| `CAPABILITY-BREADTH-EXPANSION.7a.3` | `CAPABILITY-BREADTH-EXPANSION.7a.3 — scope declared reset polarity` | Starts with optional metadata on existing reset ports. |
| `CAPABILITY-BREADTH-EXPANSION.7a.2` | `CAPABILITY-BREADTH-EXPANSION.7a.2 — count and gate sync resets` | Counts retained flops and gates the form across three strategies. |
| `CAPABILITY-BREADTH-EXPANSION.7a.1` | `CAPABILITY-BREADTH-EXPANSION.7a.1 — generate synchronous resets` | Adds a default-off probability and reuses the supported reset kind. |
| `CAPABILITY-BREADTH-EXPANSION.7a` | `CAPABILITY-BREADTH-EXPANSION.7a — scope the accepted flip-flop forms` | Assigns all accepted forms to slices and starts with synchronous reset generation. |
| `CAPABILITY-BREADTH-EXPANSION` | `USABILITY-LANE-OWNERSHIP.1 — register 7 owner-directed usability/capability lanes + API-first decision 0017` | Tree registered (not yet started); frontier `.1` (SV up-opt design ADR) + `.2` (Mealy FSM design ADR) pending. |
| `CAPABILITY-BREADTH-EXPANSION.2a` | `CAPABILITY-BREADTH-EXPANSION.2a — Mealy FSM output design ADR (decision 0024)` | Design ADR (docs-only). Pins the Mealy `(state_q, sel)` output model, `fsm_mealy_prob` knob, `num_mealy_fsm_modules` metric (schema `1.13`), `saw_mealy_fsm_design` gate, MCP surface. `.2` split into `.2a` (done) + `.2b` (proposed). |
| `CAPABILITY-BREADTH-EXPANSION.2b.1` | `CAPABILITY-BREADTH-EXPANSION.2b.1 — Mealy FSM output mechanism (knob + IR + emitter + validate)` | First **code** slice of the lane. `Fsm.mealy_outputs` + `fsm_mealy_prob`/`--fsm-mealy-prob` + the emitter nested `case(state_q)→case(sel)` Mealy decode + validate + dedup-exclusion + 2 lib tests. Default-off DUT byte-identical (snapshots 6/6); all-tool-clean. `.2b` split into `.2b.1` (done) + `.2b.2` (metric/gate) + `.2b.3` (docs). |
| `CAPABILITY-BREADTH-EXPANSION.2b.2a` | `CAPABILITY-BREADTH-EXPANSION.2b.2a — Mealy metric num_mealy_fsm_modules + introspection schema 1.13` | The `num_mealy_fsm_modules` `DesignMetrics` field (serde-projected into `--introspect`) + the additive schema bump `1.12 → 1.13` (const + comment + all `schema_version` assertions + the schema-doc contract). Queryable (decision `0017`); default-off byte-identical. `.2b.2` split into `.2b.2a` (done) + `.2b.2b` (gate). |
| `CAPABILITY-BREADTH-EXPANSION.2b.2b` | `CAPABILITY-BREADTH-EXPANSION.2b.2b — Mealy FSM tool_matrix gate (saw_mealy_fsm_design + phase6_mealy_fsm scenario)` | The repo-owned Mealy gate in `src/bin/tool_matrix.rs`: `saw_mealy_fsm_design` coverage fact + `phase6_mealy_fsm` scenario (`fsm_mealy_prob=1.0`) + detection/merge/`Phase4Hierarchy` gap + a non-vacuity test (count 222→225, gate designs 888→900), mirroring the `phase6_fsm`/`phase6_inferrable_memory` motif gates. Banked downstream-clean; default-off DUT byte-identical. `.2b.2` done; `.2b` frontier → `.2b.3` (docs). |
| `CAPABILITY-BREADTH-EXPANSION.3` | `CAPABILITY-BREADTH-EXPANSION.3 — unique/priority case qualifiers: a third breadth strand (decision 0044)` | Design ADR (docs-only). Opens a **third** strand rather than reframing `.1`. Pins the `unique`/`priority` case-qualifier projection of `CaseMux`/`CasezMux`, the two default-off knobs, the metrics (schema `1.27 → 1.28`), the `--case-qualifier-gate` with **per-qualifier** tool plans, and the MCP surface. Banks a 50,761-block corpus measurement + a runtime `--assert` proof with a firing negative control. **Withdraws** the pre-`.1` `CasezMux`-can-overlap claim. `.3` split the strand into `.3` (done) + `.4` (impl). |
| `CAPABILITY-BREADTH-EXPANSION.4b.1` | `CAPABILITY-BREADTH-EXPANSION.4b.1 — unique/priority case qualifiers: the live surface` | First **code** slice of the strand. `src/ir/case_qualifier.rs` (pass + `CaseQualifier` + 15 proofs incl. the FULL/PARALLEL property test) + `Module.case_qualifiers` + the two default-off knobs/flags + two `KnobId` rows + the tenth guarded roll in both `gen/mod.rs` paths + the emitter prefix on the two *unprojected* branches. Default-off DUT byte-identical (snapshots 6/6); 30/30 eligible gates qualified when on; Verilator/Yosys/Icarus clean with identical synthesized cell counts. `.4b` split into `.4b.1` (done) + `.4b.2` (metric/gate) + `.4b.3` (docs). |
| `CAPABILITY-BREADTH-EXPANSION.4b.3` | `CAPABILITY-BREADTH-EXPANSION.4b.3 — case-qualifier user docs (book + knobs + USER_GUIDE + KM card)` | Docs-only. The book's *"A different kind of thing: case qualifiers"* section (deliberately not "the tenth surface", and placed after "Combining the surfaces"), a `knobs.md` "Case-qualifier knobs" section, the `USER_GUIDE` prose entry + two CLI-table rows, and a new KM card with a working reverify. Also backfills the evidence digest's `commit` (`c1cc6a1ff1f9` → `955e387`). One drafted number was measured wrong and corrected before shipping. **Closes `.4b`, `.4`, and the whole case-qualifier strand.** |
| `CAPABILITY-BREADTH-EXPANSION.4b.2b` | `CAPABILITY-BREADTH-EXPANSION.4b.2b — the repo-owned --case-qualifier-gate` | `ScenarioSet::CaseQualifierSweep` + `--case-qualifier-gate`: 13 scenarios (`{unique, priority}` × `{case_mux, casez_mux}` × 3 strategies, plus the co-occurrence one), three coverage facts, metric-keyed detection, and per-qualifier tool plans via a new `scenario_emits_unique_case_qualifier` predicate gating the Icarus column alone. Banked clean at `anvil-case-qualifier-gate-r1` (52 modules, 359 qualified statements, `coverage_gaps = []`, Icarus 28/0 = the non-`unique` modules exactly). `.4b.2` **done**; frontier → `.4b.3`. |
| `CAPABILITY-BREADTH-EXPANSION.4b.2a` | `CAPABILITY-BREADTH-EXPANSION.4b.2a — case-qualifier metrics + introspection schema 1.28` | The two `Metrics::num_emitted_{unique,priority}_cases` counts (one filter each over `Module::case_qualifiers`, `#[serde(default)]`, exact because the pass excludes statically-collapsed *and* chain-projected gates) + the additive schema bump `1.27 → 1.28` across every current-value reference in code, contract doc, live docs and book. **Two** metrics because `.4b.2b` picks a per-qualifier tool plan. Queryable per decision `0017`; default-off DUT byte-identical (snapshots 6/6, lib 764 → 765). `.4b.2` split into `.4b.2a` (done) + `.4b.2b` (the gate); frontier → `.4b.2b`. |
| `CAPABILITY-BREADTH-EXPANSION.4a` | `CAPABILITY-BREADTH-EXPANSION.4a — case-qualifier impl design-detail (decision 0044's five Open Questions resolved)` | Docs-only. Resolves the carrier (`Module.case_qualifiers: BTreeMap<NodeId, CaseQualifier>`, the enum in a new `src/ir/case_qualifier.rs`), the `KnobId` category (`emission`), the metric names + schema `1.27 → 1.28`, the roll precedence (`unique` first, `priority` roll **skipped** on a hit so recorded fires equal the metric), and decision `0032`'s interaction gate (**no** — a qualifier replaces no rendering; the co-occurrence lands inside `--case-qualifier-gate` instead, so the one non-vacuous exclusion is not left unexercised). Pins every `.4b` impl point and the FULL/PARALLEL property-test shape. `.4` split into `.4a` (done) + `.4b` (impl); frontier → `.4b.1`. |
| `CAPABILITY-BREADTH-EXPANSION.5c` | `CAPABILITY-BREADTH-EXPANSION.5c — the campaign at scale` | 960 artifacts over 10 profiles x 96 seeds; 957 clean; **3 acceptance divergences and one ANVIL panic**. `all-live` — the profile built to put every default-off surface in one design — aborted at `src/emit/sv.rs:857`. Closes `.5`. |
| `CAPABILITY-BREADTH-EXPANSION.5b` | `CAPABILITY-BREADTH-EXPANSION.5b — home the five calibration findings` | Docs-only. Four new leaves in the trees whose lane owns each subject — `SIGNOFF-AUTOMATION-EXPANSION.3` (F5), `KNOB-ERGONOMICS-AND-PRESETS.3` (F1), `SEMANTIC-INTROSPECTION-EXPANSION.16` (F3), `PHASE-5B-AGGREGATES.3` (F2, **reopening** that tree). F4 **reclassified** as a missing evidence-layer shape already owned by `.5c`'s acceptance, not a defect. The one reopening cost the last usable `docs/TASK_TREE.md` row (**63 B** headroom now remains). |
| `CAPABILITY-BREADTH-EXPANSION.5a` | `CAPABILITY-BREADTH-EXPANSION.5a — the hunt campaign harness, its calibration, and five findings` | Splits `.5` into `.5a`/`.5b`/`.5c`. Adds `scripts/hunt_sweep.py` (11-profile campaign driver over `anvil hunt`; 10/10 `--self-test`). Derives the budget from measurement (**66 s per seed across all 11 profiles**; ABC **>3 min/seed** on `arithmetic-heavy`; `--diff-sim` a **~28×** multiplier) and the axis from it. **Calibration produced five findings and one blocker before the scale run started** — above all **F5**, a manufactured `cross_sim_mismatch` from `normalize_trace` dropping a 4-state simulator's `x` lines, which would have poisoned the whole `--diff-sim` pass. Docs/scripts only; no `src/` change. |
| `CAPABILITY-BREADTH-EXPANSION.2b.3` | `CAPABILITY-BREADTH-EXPANSION.2b.3 — Mealy user-facing docs (book + USER_GUIDE + README + KM card + schema 1.13 refresh)` | Docs-only: `book/src/sequential.md` "FSM outputs: Moore vs Mealy" + a byte-verified runnable example; `knobs.md` `fsm_mealy_prob` entry + table row + corrected stale line; `USER_GUIDE`/`README` `--fsm-mealy-prob`; new KM card `docs/knowledge/fsm-mealy-outputs.md`; the deferred introspection schema `1.12→1.13` book-example refresh. Closes `.2b` and the whole Mealy strand `.2`. Book back in sync; DUT byte-identical. Tree frontier → `.1` (SV up-opt, deferred). |

## Changelog

- `2026-11-06` (`.6d`): **Every construct ruled.** `.1` superseded, and `.7` holds 12 accepted groups in order.
- `2026-11-06` (`.6`): **Registered on the owner's request to elaborate this lane systematically.** `.1`'s contested premise gets answered by walking the whole construct space, and `.1` closes through `.6d`.
- `2026-06-17`: Created task tree (registration via `USABILITY-LANE-OWNERSHIP.1`).
- `2026-06-22`: `.2a` done — Mealy FSM output design ADR (decision `0024`); `.2`
  split into `.2a` (design, done) + `.2b` (impl, active); frontier advanced to
  `.2b`. `.1` deferred (not retired) on the `.2a` not-version-distinctive probe.
- `2026-06-22`: `.2b.1` done — Mealy FSM output **mechanism** (the `fsm_mealy_prob`
  knob + `Fsm.mealy_outputs` 2-D table + the emitter nested-case Mealy decode +
  validate + the `merge_equivalent_fsms` Mealy exclusion + lib tests);
  default-off DUT byte-identical, all-tool-clean. `.2b` split into `.2b.1` (done)
  + `.2b.2` (metric/gate, proposed) + `.2b.3` (docs, proposed); frontier `.2b.2`.
- `2026-06-22`: `.2b.2a` done — the `num_mealy_fsm_modules` `DesignMetrics` metric
  + introspection schema bump `1.12 → 1.13` (queryable per decision `0017`);
  default-off byte-identical. `.2b.2` split into `.2b.2a` (done) + `.2b.2b` (the
  `tool_matrix` gate, proposed); frontier `.2b.2b`.
- `2026-06-22`: `.2b.2b` done — the Mealy `tool_matrix` gate (`saw_mealy_fsm_design`
  coverage fact + the focused `phase6_mealy_fsm` scenario + detection/merge/gap +
  a non-vacuity test) in `src/bin/tool_matrix.rs`, mirroring the
  `phase6_fsm`/`phase6_inferrable_memory` motif gates; proven downstream-clean by a
  focused harness-faithful run of the exact gate scenario (Verilator `--top-module`
  + Yosys both modes + Icarus), with the `--phase4-hierarchy-gate` run enforcing
  `coverage_gaps=[]` incl. `saw_mealy_fsm_design` (gap-enforcement + non-vacuity
  unit-proven; 224 non-Mealy scenarios unchanged from the r87 / `phase6-fsm-p1`
  banks); default-off DUT byte-identical. `.2b.2`
  done; `.2b` frontier → `.2b.3` (the user-facing docs); `.1` still deferred (not
  retired).
- `2026-06-22`: `.2b.3` done — the Mealy user-facing docs: `book/src/sequential.md`
  "FSM outputs: Moore vs Mealy" with a byte-verified runnable example (passing in
  `tests/book_examples`), `knobs.md` `fsm_mealy_prob` (entry + metric-table row +
  corrected stale line), `USER_GUIDE`/`README` `--fsm-mealy-prob`, the new KM card
  `docs/knowledge/fsm-mealy-outputs.md`, and the deferred introspection schema
  `1.12 → 1.13` book-example refresh. **`.2b` done; the whole Mealy strand `.2` is
  done.** Book back in sync; DUT byte-identical. The tree stays `active` with the
  only remaining child `.1` (SV up-opt) deferred-not-retired.
- `2026-08-01`: `.3` done — **a third strand opened**, not a reframing of `.1`
  (decision [`0044`](../decisions/0044-capability-breadth-unique-priority-case-qualifiers.md)):
  the `unique` / `priority` **case qualifiers** on `CaseMux` / `CasezMux`, default-off,
  valid-by-construction from the emitter's always-present `default:` arm (FULL) and the
  generator's sequential arm indices (PARALLEL). Banked evidence: 50,761 emitted `case`/`casez`
  blocks measured 100 % FULL + PARALLEL (plus 130 nested FSM blocks), a downstream ON-vs-OFF
  sweep clean at the repo bar with `-Wall` Δ=0 and identical synthesized cell counts, and a
  `verilator --assert` runtime proof of zero violations with a **firing** negative control.
  Two corrections landed: the pre-`.1` `CasezMux`-can-overlap claim is **withdrawn**, and the
  first version of the measurement checker **failed** `DOCTRINE_ENFORCEMENT.md` §9's
  delete-the-subject test and was rewritten before any number from it was trusted. `.1` stays
  `pending`/deferred with its question intact. Frontier → `.4` (impl). Docs-only; DUT
  byte-identical.
- `2026-08-01`: `.4a` done — the case-qualifier **impl design-detail**
  (`DEVELOPMENT_NOTES.md`), resolving all five of decision `0044`'s Open Questions
  against a fresh read of current HEAD. `.4` split into `.4a` (design-detail, done)
  + `.4b` (impl, pre-split `.4b.1` live / `.4b.2` metric+gate / `.4b.3` docs);
  frontier → `.4b.1`. The load-bearing resolutions: the carrier is a **map**
  (`case_qualifiers: BTreeMap<NodeId, CaseQualifier>`), so "at most one qualifier
  per gate" is unrepresentable-otherwise rather than asserted; the precedence
  **skips** the second roll on a hit, so each knob's recorded fires equal its
  metric exactly instead of counting a `priority` fire that emits nothing; and
  decision `0032`'s interaction gate does **not** absorb the two knobs — a
  qualifier replaces no rendering, so the co-occurrence proof lands inside
  `--case-qualifier-gate` as a dedicated scenario, which is also the only thing
  that stops this pass's one **non-vacuous** exclusion from being written,
  unit-tested and never fired end-to-end (the exact hole `0032` itself was opened
  to close). Two non-obvious findings recorded: the knob names force an explicit
  `knob_group` arm — and the `*_emit_prob` alternative would have conscripted the
  qualifiers into `--profile structured-emission-max` through `0032`'s preset
  drift test, costing that preset its Icarus column; and the `unique` tool plan
  needs a **second** pure-function-of-config predicate rather than a widening of
  `verilator_only`, which drops a different pair of columns. Docs-only; no `src/`
  change; DUT byte-identical.
- `2026-08-01`: `.4b.1` done — **the case-qualifier surface is live**. `src/ir/case_qualifier.rs`
  (the pass + `CaseQualifier` + 15 proofs) + `Module.case_qualifiers` + the default-off
  `unique_case_prob` / `priority_case_prob` knobs and their CLI flags + two `KnobId` rows in a new
  **`qualifiers`** category (this line read `emission` when first written, from the superseded `.4a`
  resolution; the correction landed *inside* `.4b.1` and is recorded in its Verification field —
  fixed here rather than left standing, because a wrong statement about shipped code misinforms a
  recovering session, which is not what layer-B's no-retro-edit rule protects)
  + the tenth guarded roll in both `gen/mod.rs` paths + the emitter keyword prefix on the two
  **unprojected** `case`/`casez` branches. Default-off DUT byte-identical (snapshots 6/6, lib
  749 → 764). Each knob at `1.0` qualifies **30 of 30** eligible statements; the ON corpora are
  byte-identical to OFF once the token is stripped, so behaviour preservation is *structural*
  rather than a warning-count delta. Downstream-clean: Verilator `--lint-only` 0/0/0, Yosys both
  repo modes 0 fail / 0 warn with **identical** synthesized cell counts 8/8, Icarus exit 0 —
  `priority` silent, `unique` printing exactly 30 `sorry:` lines and **0** `warning:` lines, which
  reproduces decision `0044`'s measurement and confirms the shared `first_tool_warning` classifier
  would have passed it by accident. The FULL/PARALLEL property test was put through
  `DOCTRINE_ENFORCEMENT.md` §9 **on the real source** — deleting the emitter's `default:` arm and
  widening `build_casez_patterns`' mask each redden it — so the `.3` corpus measurement now has a
  durable home that provably looks. `.4b` split into `.4b.1` (done) + `.4b.2` (metric+gate) +
  `.4b.3` (docs); frontier → `.4b.2`.
- `2026-08-01`: `.4b.2a` done — **the surface is queryable**. `Metrics::num_emitted_unique_cases`
  / `num_emitted_priority_cases` (one filter each over `Module::case_qualifiers`,
  `#[serde(default)]`, set beside the two chain metrics) at introspection schema
  **`1.27 → 1.28`**. `.4b.2` was split into `.4b.2a` (metric+schema, done) + `.4b.2b` (the
  gate) for the reason both sibling surfaces and this tree's own Mealy strand were split: the
  bump touches ~40 version assertions and must land with nothing else moving. **Two** metrics
  rather than one is a downstream fact, not a taste: `.4b.1` measured Icarus printing
  `sorry:` for every `unique` block and staying silent for `priority`, so `.4b.2b` must pick a
  per-qualifier tool plan, and a combined count would force it to re-derive the split from the
  config — the exact shadow (decision `0033`) the metric exists to remove. Exactness was
  **cross-checked against the emitted text** rather than asserted (metric `9` == `grep -c` `9`,
  both qualifiers), and the `.4a` telemetry identity confirmed end-to-end: `fires == metric`,
  and with both knobs at `1.0` `priority_case_prob` records **no attempts at all**, so there is
  no phantom fire to interpret. The bump itself was treated as a **classification** pass —
  current values moved, history (per-feature attributions, prior changelog entries, timeline
  rows, and one anecdote whose whole point is a rotted copied number) did not — and one
  knowledge-card evidence pointer was reworded from `SCHEMA_VERSION = 1.27` to name the const,
  a lesson a sibling card had already recorded. Default-off DUT byte-identical (snapshots 6/6,
  lib 764 → 765). Frontier → `.4b.2b`.
- `2026-08-01`: `.4b.2b` done — **the gate**. `tool_matrix --case-qualifier-gate` +
  `ScenarioSet::CaseQualifierSweep`: 13 scenarios, three independently-required coverage
  facts, metric-keyed detection off the `.4b.2a` metrics, and per-qualifier tool plans via a
  new `scenario_emits_unique_case_qualifier` predicate threaded as a **second** boolean
  beside `verilator_only`. Banked clean —
  [`anvil-case-qualifier-gate-r1`](../evidence/anvil-case-qualifier-gate-r1.md): 52 modules,
  **359** qualified statements, `coverage_gaps = []`, Verilator 52/0, Yosys 52/0 in *both*
  modes, Icarus **28/0** — and 28 is exactly the seven non-`unique` scenarios × 4, so the
  per-qualifier plan is visible in the bank rather than asserted. The thirteenth scenario
  earns its place: it is the only one in which the pass's **non-vacuous** exclusion (a
  chain-projected gate has no `case` keyword to prefix) fires end-to-end, and it runs the
  chain knobs at `0.25` rather than `1.0` precisely because at `1.0` the qualifier would
  claim *nothing* — proving the exclusion but losing the co-occurrence. Two things were
  found by building it: the non-vacuity probe was reading **one** module where the gate runs
  **four**, which is how the co-occurrence fact's 2-of-4 rate (and hence the load-bearing
  unit floor) surfaced; and a comment justifying metric-keying by a vocabulary collision was
  **probed false and retracted** before the commit. `.4b.2` done; frontier → `.4b.3`, which
  now also owns the book's gate section and the digest's `commit` backfill.
- `2026-08-15`: `.5c` done — **the campaign ran, and the headline is a defect in ANVIL, not in a downstream
  tool.** 10 profiles x 96 seeds = **960 artifacts, 957 clean, 3 findings**, under budget (~4,802 s against
  ~6,336 s predicted). **`all-live` aborted at exit 101** — a panic in ANVIL's own emitter
  (`src/emit/sv.rs:857`, *"child input is bound by validated design"*). It is the only profile that did not
  complete, and it is exactly the one `.5a` built to put every default-off surface in one design at once —
  the combination no gate covers.

  **Two defects, the second proven by an A/B on a single seed.** **F6:** the generator builds a design that
  fails ANVIL's **own** `validate_design` — `mod_47_0003 instance u_0 is missing child input port 8`, at
  **1 of 96 seeds (1.0 %)**. **F7:** the *same* seed exits `1` with a clean named error through the CLI and
  `101` with a panic through `anvil hunt`, because `generate_dut_artifact` emits with no `validate_design`
  call while the emitter asserts that very precondition. Validator and emitter **agree** on the port set, so
  this is a missing precondition on the unvalidated path, not a set disagreement. **F8:** three acceptance
  divergences, all Yosys warning where Verilator *and* Icarus accept — two `result of shift operation is
  always constant` (a non-triviality signal) and one `candiate for shiftadd optimization`, which is an
  optimization **hint** classified as a failure.

  **A method trap is recorded rather than its result:** I ran a knob-off bisect on seed 47 and **discarded
  it**. Setting a knob to `0.0` shifts the seeded RNG stream, so a different design gets built and *"it
  stopped failing"* proves nothing. A sound diagnosis compares failure **rates** across many seeds.

  **`.5a`'s axis choice is vindicated by the run rather than by argument:** **zero plain rejections across
  all 960 artifacts**, so bare acceptance really is saturated — every finding came from the divergence axis
  or from ANVIL crashing.

  **Homing, and an honest blocker.** F7 and F8b are owned by
  [`SIGNOFF-AUTOMATION-EXPANSION.4`](SIGNOFF-AUTOMATION-EXPANSION.md) — that tree's Goal names the acceptance
  columns and its Non-Goals bind the warning-as-failure discipline. **F6 and F8a have no live lane and cannot
  be homed**: both are *generator* defects, `.5`'s acceptance forbids parking a generator defect in a breadth
  strand, and `docs/TASK_TREE.md` has **63 B** — not enough to reopen the tree that owns them. They are
  therefore **blocked on `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.27`**, which is no longer a theoretical
  constraint: it is now blocking the registration of a live crash. **`.5` is closed** (`.5a`/`.5b`/`.5c`);
  the tree stays `active` with `.1` deferred-not-retired.
- `2026-08-14`: `.5b` done — **every `.5a` finding now has a named owner, or a stated reason
  it needs none.** Four new leaves, each in the tree whose *lane* owns its subject:
  [`SIGNOFF-AUTOMATION-EXPANSION.3`](SIGNOFF-AUTOMATION-EXPANSION.md) (F5),
  [`KNOB-ERGONOMICS-AND-PRESETS.3`](KNOB-ERGONOMICS-AND-PRESETS.md) (F1),
  [`SEMANTIC-INTROSPECTION-EXPANSION.16`](SEMANTIC-INTROSPECTION-EXPANSION.md) (F3) and
  [`PHASE-5B-AGGREGATES.3`](PHASE-5B-AGGREGATES.md) (F2).

  **The homing rule, and why it is a rule rather than four judgements.** A finding goes to
  the live tree whose *lane* covers its subject; a closed tree is reopened only when no live
  lane does. F5's subject is the `--diff-sim` acceptance column, which
  `SIGNOFF-AUTOMATION-EXPANSION`'s own Goal names and whose counterexample-fidelity
  Non-Goal it violates — so `DIFFERENTIAL-SIMULATION` (closed `2026-05-24`, the tree that
  *built* the harness) is the wrong owner for a defect in what that column reports today.
  F1's is `Config` ingestion and `resolve_config`, both `0021`'s. F3's is `0017`'s
  *queryable via `--introspect`* clause. **F2 had no live lane at all** — it is a generator
  defect in the aggregate pass, and `.5`'s acceptance forbids parking a generator defect in
  a breadth strand — so `PHASE-5B-AGGREGATES` was **reopened** `done` → `active`.

  **The constraint was measured before it was spent, and it is nearly exhausted.**
  `docs/TASK_TREE.md` holds open trees only, so each reopening buys a row there; the file
  went **20,248 → 20,417 B** against a **20,480 B** inclusive ceiling
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.17` forbids raising. That is **63 B** left — room
  for no further row at all. Had the rule sent two findings to closed trees, the second
  could not have been registered. `-2.12` already owns that debt; this slice is where it
  stopped being theoretical.

  **F4 is reclassified rather than homed, and that is the deliberate half.**
  `scripts/evidence_digest.sh` refusing a report with no `coverage_gaps` — *"refusing to
  emit a digest that cannot state it"* — is the tool doing exactly what it says. Nothing is
  broken; the evidence layer simply has no digest **shape** for a hunt bank. That is a
  constraint on `.5c`'s evidence disposition, and `.5a` already wrote it into `.5c`'s
  acceptance. Minting a defect leaf for correct behaviour would have been this tree's own
  mis-homing warning, one level up — a finding filed because it was found, not because it
  is what it is called.

  Each new leaf carries `.5a`'s reproducer verbatim and names what must be **decided**
  rather than assumed: F5's three candidate `x`/`z` semantics (match / mismatch / skip, one
  of which would make it a *generator* finding about `memory_prob` instead); F1's
  backward-compatibility direction, since `deny_unknown_fields` makes an *older* binary
  reject a *newer* `--dump-config`; F3's per-module-vs-per-design metric shape, which
  decides whether the existing `DesignMetrics` fields become derived sums (a `0033`
  question); and whether F2's fix preserves `.2.1`'s instantiated-module scoping.
- `2026-08-14`: `.5a` done — **the campaign harness, its calibration, and five findings the
  scale run did not have to be started to produce.** `.5` was split (`.5a` design+instrument,
  `.5b` findings, `.5c` the campaign) rather than run as one leaf, and the split paid for
  itself immediately: one of the findings is a **blocker on the campaign's own second axis**.

  **The design decisions, each with the measurement that decided it.**
  *Profile axis first, seed axis second* — `anvil hunt` sweeps seeds at ONE knob profile, and
  the seed axis at default knobs re-measures the corner every snapshot and every gate already
  cover. So the driver owns an 11-profile axis: the control, the four `config::presets()`
  presets (derived through the binary, never copied), and **seven breadth profiles for the
  surfaces no preset raises** — motifs, types, qualifiers, dedup/identity, duplication, and
  `all-live`, which fires **26 of 26** declared knobs in one design.
  *Tools = `verilator,yosys,iverilog`, and `sv2v`/`slang` are excluded for a mechanical reason
  rather than a preference*: `downstream::run_tool` maps a failed spawn to
  `success=false, exit_code=None`, which `tool_verdict` classifies **Reject**, so an
  uninstalled tool fabricates one finding per seed. Neither is on this host.
  *Yosys `without-abc` for the wide pass* — `both` on `arithmetic-heavy` exceeded **3 minutes
  for one seed** with `yosys-abc` at **2.2 GB RSS**, against 19.5 s/seed without.
  *Axis: acceptance + divergence first, `--diff-sim` second.* `--divergence` is free — it is
  pure classification over invocations `validate` already ran, and is only reached on a run
  that already failed — so it is always on. `--diff-sim` is the only axis that can find
  anything while every tool accepts, which is the state **22 of 22** calibration seeds are in.
  *Minimize off for the census, on for what fires* — minimize spends up to `--budget` oracle
  re-validations **per finding**, which is unbounded against an unknown finding count.
  *Budget: 66 s per seed across all 11 profiles*, measured — so ~1 h 50 m at 100 seeds.

  **F5 — `--diff-sim` MANUFACTURES a `cross_sim_mismatch` on any DUT that reads uninitialized
  state, and this is the blocker.** `normalize_trace` (`src/diff_sim/mod.rs:340`) keeps only
  lines whose every whitespace token is *entirely* ASCII hex. `x` is not a hex digit, so a
  4-state simulator's `xx` line is **dropped** while the 2-state simulator's `00` line is
  **kept** — and the survivors are then compared **positionally**. Detected as a real hunt
  finding (`motif-max`, seed 1, `run_id 017fb61a6d99deec`) and then reproduced by hand on that
  artifact — a 4×8 inferrable RAM: iverilog prints `xx xx xx xx 01 01 05 05`, Verilator prints
  `00 00 00 00 01 01 05 05`. **The two simulators agree on every written location and differ
  only where the LRM lets them**; the whole "mismatch" is the unequal filter. `anvil::diff_sim`
  is the one implementation, so `tool_matrix --diff-sim` carries it too, and
  `normalize_trace`'s own unit test has **no `x`/`z` case**.
  **F2 — `aggregate_prob` / `aggregate_array_prob` are inert in the DEFAULT single-module
  lane.** `--aggregate-prob 1.0 --aggregate-array-prob 1.0`, seeds 1–12, flat: **0/12** emit
  `struct packed` and **0/12** record even a roll *attempt*, exit 0, no diagnostic. The same
  knob at hierarchy depth 1: **10/12**. The roll lives only in `Generator::generate_design`
  (`src/gen/mod.rs:430`); `Generator::generate_module` (`:126`) applies multi-clock, soft-union
  and all eight emit-projections and never the aggregate pass. `book/src/knobs.md:1332`
  documents the knob as *"per-module probability that a finalized **non-instantiated**
  module's … ports are folded"* — which describes a single-module run exactly, so **the book
  and the code disagree**.
  **F1 — `anvil --config` silently ignores an unknown knob key.** A config whose `fsm_prob` was
  renamed `fsm_probb` and set to `1.0` produced output **byte-identical** to the default
  config, exit 0. The contrast is on the same binary: `--steer no_such_key=2.0` exits **1** and
  names the nine valid categories. `Config` carries no `deny_unknown_fields`, so any
  hand-written `--config` experiment is one typo away from measuring the default and reporting
  it as coverage — which is why `hunt_sweep.py` floors on the key set rather than trusting it.
  **F4 — a `HuntReport` cannot be banked as evidence.** `scripts/evidence_digest.sh` dies with
  *"coverage_gaps not found … refusing to emit a digest that cannot state it"*; a `HuntReport`
  has no such field. `EVIDENCE-CITATIONS` fails closed on any cited `anvil-<name>` that is not
  digest-backed, and INVENTORY §2 (*not evidence*) would be a false statement for a real bank.
  So `.5c`'s evidence disposition is constrained — known **before** the run, not after it.
  **F3 — the fsm/memory/aggregate motifs have module-counting metrics in `DesignMetrics`
  only.** `--fsm-prob 1.0 --count 1` emits a real FSM and `--memory-prob 1.0` a real
  4×8 RAM, and `--introspect` reports **no** metric for either, a single-module run emitting no
  `design_metrics` at all. Ranked last and stated with its mitigation: `coverage_readout` *does*
  record the fire, so the construct is not wholly unobservable — the two surfaces simply
  disagree about which lane reports a motif.

  **One correction landed mid-leaf, and it is the reason the census is worth reading.** The
  firing census first reported `operand_duplication_rate` / `mux_arm_duplication_rate` as
  NEVER ROLLED beside `aggregate_prob`. That is a **false alarm**: neither has a `KnobId` row —
  they are thresholds read directly (`m.operand_duplication_rate < 1.0`) — so their absence
  from `coverage_readout` is correct. A census that cries wolf next to a real defect is a
  census nobody reads. Roll-capability is now **derived from the binary** (`anvil --steer
  <name>=1.0` exits 1 on a non-knob) rather than pinned in a list `KnobId` would falsify.
- `2026-08-01`: `.4b.3` done — **the user docs, and with them `.4b`, `.4`, and the whole
  case-qualifier strand `.3`/`.4`**. `book/src/structured-emission.md` gained *"A different
  kind of thing: case qualifiers"* — not *"the tenth surface"*, and placed **after**
  "Combining the surfaces" so the projection-vs-decoration boundary is visible in the table
  of contents rather than only in the prose; `book/src/knobs.md` gained its own
  "Case-qualifier knobs" section rather than a tenth bullet under structured emission;
  `USER_GUIDE.md` gained the prose knob entry plus **two CLI-table rows**; and
  `docs/knowledge/case-qualifiers-unique-priority.md` is a new KM card whose `reverify` was
  run (prints `9`). The digest's `commit` was backfilled `c1cc6a1ff1f9` → `955e387` with a
  note recording why a gate banked by its own introducing commit cannot know its hash.
  **One drafted number was wrong and was caught by re-measuring**: the section cited
  `.4b.1`'s *"8 modules / 30 qualified blocks"* next to a **different** command, which
  actually yields **176** — so a reader running the book's own command would have got a
  number the book did not predict. Corrected, and the strip-the-token `diff` re-run at that
  shape (empty diff, byte-identical). `mdbook build` clean, `tests/book_examples` 4/4, KM
  113 → 114 facts. Docs-only; DUT byte-identical. The tree stays `active` with its one
  remaining child `.1` (SV up-opt) deferred-not-retired.
