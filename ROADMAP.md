# Roadmap

> **Reading an evidence-bank citation.** A bare `anvil-<name>` below names the
> **run** that produced a result, not a directory you can open. Banks cited
> before decision [`0030`](docs/decisions/0030-durable-closure-evidence-citations.md)
> lived under the OS temp dir and are **gone**; they are listed as historical
> breadcrumbs in [`docs/evidence/INVENTORY.md`](docs/evidence/INVENTORY.md) §1,
> and the way to re-verify one is to re-run its named gate command at the commit
> the claim was made. Banks recorded since `0030` carry a committed digest in
> [`docs/evidence/`](docs/evidence/README.md).

`anvil` grows in phases. Each phase delivers a working generator with a
larger expressive subset. No phase should land without end-to-end tests
and at least one `.sv` artifact run through Yosys or Verilator as a
synthesizability smoke check. Those sweeps are validation evidence, not
the product target: Verilator and Yosys check that generated HDL is
syntax/elaboration/synthesis acceptable, while the intended downstream
consumers are the broader class of tools that accept synthesizable HDL.

That quality bar coexists with breadth. `anvil` is meant to grow into a
signoff-grade random synthesizable RTL generator whose legal, unusual,
feature-rich designs can help expose bugs in parsers, elaborators, RTL
compilers, linters, simulators, synthesizers, and similar downstream
consumers, not by relying on malformed input or low-quality noise.

Whole-module intended functionality is not a roadmap goal. The roadmap
optimizes for structurally rich, legitimate, synthesizable RTL that
tools can ingest; local motifs may be functionally correct blocks, but
the top-level module usually has no meaningful specification.

## Broader artifact-family mandate (2026-04-20)

The user broadened the project direction explicitly: today's
"leaf-module typed circuit generator" is the starting point, not the
destination. ANVIL should grow into the go-to tool for pseudo-random
HDL artifact generation more broadly, which means the roadmap now needs
to cover more than one output family.

The important constraint is **separation of lanes, not dilution of the
current one**:

- the current signoff-grade synthesizable RTL lane remains
  valid-by-construction and tool-clean by default;
- oracle-backed micro-design corpora are new artifact families,
  not a weakening of the existing lane; and
- broader source-level frontend/elaboration artifacts also remain
  valid-by-construction and synthesizable, not a license to blur
  invalid files into the project scope.

The first explicitly-requested families beyond the current lane are now
delivered:

- an **oracle-backed micro-design mode** for small self-contained `.sv`
  files with known expected facts;
- a **source-level parameter / hierarchy / package IR** for compact
  elaboration- and frontend-oriented artifacts;
- **explicit expected-facts manifests** for those corpora; and
- additional **valid-by-construction synthesizable artifact families**
  rather than one single leaf-module output style.

## Four steering gaps from the codebase suitability assessment (2026-04-20)

The current codebase is suited to the product goal as a **foundation**,
but these four gaps must stay explicit. They are already spread across
the phased plan below; this section makes them durable as a steering map
instead of leaving them implicit.

1. **Feature breadth / legal design-space width**
   The current lane is grounded in the Phase 1/2/3 leaf-module kernel
   and now has a live Phase 4 hierarchy planner above it. Reaching
   "complex to very complex synthesizable RTL" still requires broader
   hierarchy composition plus Phases 5, 5b, and 6 to land as real
   generator surfaces: parameterization, packed aggregates, memories,
   FSMs, and other legal interaction-heavy motifs. Beyond that, ANVIL
   also needs broader artifact families: oracle-backed micro-designs,
   frontend/elaboration accept corpora, and other valid-by-construction
   synthesizable artifact families. Every new category, knob, and
   artifact family must be exercised in generation paths, tests,
   metrics, and downstream tool sweeps; dead knobs or paper-only
   categories are regressions.

2. **`NodeId` as identity / full-factorization mode**
   The strong-form target is: under `identity_mode = node-id`,
   equivalent expressions anywhere in any output cone or flop-D cone
   should converge to one `NodeId`, so sharing of gates, blocks,
   modules, and flops is as high as the current build knows how to
   prove. The doctrinal bar is stronger than syntactic resemblance:
   two cones should share one identity only when ANVIL can prove they
   implement the same functionality with respect to the same canonical
   leaf endpoints. Today's implementation covers normalized
   combinational identity plus a closed bounded semantic fragment at the
   `e-graph` rung for small-support gate cones over the same canonical
   endpoints, including gate-to-existing-endpoint / constant folds when
   helper endpoints cancel out and tiny 12-endpoint-bit proofs that fit
   the current node/work budget, together with
   conservative post-drain flop merging and deterministic generated-FSM
   merging over the same endpoint-preserving proof discipline, plus the
   opt-in `bisimulation_flop_merge` pass (`IDENTITY-DEEPENING.2b`) that
   merges flops proven sequentially equivalent *up to a state
   correspondence* — e.g. mutually-recursive registers — via bounded
   greatest-fixpoint bisimulation over that same proof budget (default-off
   / byte-identical, node-id / e-graph only, resetless flops excluded);
   and the opt-in `hierarchy_sequential_module_dedup` pass
   (`IDENTITY-DEEPENING.3b`, decision
   [`0008`](docs/decisions/0008-identity-deepening-whole-module-sequential-equivalence.md))
   that now merges **whole stateful flops-only leaf modules** proven
   sequentially equivalent via a bounded *cross-module* bisimulation (the
   `.2b` partition refinement lifted to the disjoint union of the two
   modules' flops, primary inputs unified by `(PortId, width)`) plus
   bounded output-cone equality under the resulting quotient, reusing the
   same 12-bit/128-node/131072-work budget (default-off / byte-identical,
   node-id / e-graph only). It is the sequential generalization of
   `dedup_semantic_modules` (the zero-flop case), added beside it; surfaced
   by `DesignMetrics::sequential_module_proof_signatures` +
   `num_sequentially_duplicate_module_pairs` (introspection schema `1.4`)
   and banked downstream-clean. Still open work: broader *whole-module*
   sequential equivalence for modules with memories / FSMs / child
   instances / parameters / aggregates / multiple clock domains,
   retimed-state equivalence, memory-state merging beyond the current
   instance-local proof boundary, and hierarchy equivalence beyond
   canonical structural module signatures — each a named, excluded
   boundary, none retired. Current
   inferrable memories deliberately remain state-by-instance because
   their stored contents are not reset-defined, and current module dedup
   deliberately does not merge semantically-equivalent-but-structurally
   different module bodies.
   This mode must remain
   user-controllable from the CLI:
   `--identity-mode relaxed` is the real semantic off-switch.
   Within `node-id`, `--factorization-level` remains an
   implementation/proof-depth and stress-coverage dial while the build
   climbs toward the doctrine; it must not be treated as redefining what
   `node-id` means.

3. **Signoff-quality downstream-acceptance industrialization**
   Seed-level cleanliness is not enough. The project needs automated
   Verilator/Yosys validation evidence across seeds, construction
   strategies, identity modes, factorization levels, category mixes,
   flop/no-flop cases, and deeper hierarchy/memory/FSM features, plus
   broader optional simulator/frontend acceptance columns where they
   are available. `tool_matrix --iverilog-compile` now adds Icarus
   Verilog compile/elaboration acceptance (`iverilog -g2012`) as an
   opt-in warning-clean column; the focused `SIGNOFF-SURFACE-EXPANSION.3`
   smoke is clean at 17/0 across Verilator, both repo-owned Yosys
   modes, and Icarus compile.
   Counterexamples must be retained with exact seed+config evidence and
   fed back into IR invariants or rewrites, not hidden behind warning
   suppressions. The intended steady-state remains: generated RTL is
   boringly acceptable to mainstream downstream HDL consumers by default.

   The adversarial space must be modeled as an explicit axis matrix, not
   as one vague notion of "randomness". Construction strategy, identity
   mode, factorization level, motif/category selection, sequential
   density, width/depth ranges, and the probability knobs must be
   exercised without hidden bias from whichever implementation path is
   currently easiest.

   Progress (`SIGNOFF-AUTOMATION-EXPANSION.2b`, `2026-06-15`): the first
   batch of previously-implicit knobs is now promoted into explicit
   first-class matrix axes under `tool_matrix --signoff-knob-sweep-gate`
   — `operand_duplication_rate`, `mux_arm_duplication_rate`,
   `aggregate_array_prob`, and the memory×fsm interplay — each with one
   focused scenario per construction strategy and a `saw_*` coverage
   fact so it fires by construction, not by chance. Banked
   downstream-clean at `anvil-signoff-knob-sweep-r1` (12 scenarios,
   48 modules, `coverage_gaps = []`, `48/0` Verilator + both Yosys).
   Remaining knobs/axes and the higher-ceiling paths (new acceptance
   columns; non-DUT lanes under the acceptance columns) stay named
   future leaves of that lane — nothing retired.

4. **Structure-first, not whole-module specification-first**
   ANVIL optimizes for structural legitimacy, synthesizability,
   complexity, factorization pressure, and downstream-tool ingestibility
   rather than intended top-level behavior. Features that create locally
   meaningful or functionally correct blocks are welcome, but ANVIL is
   not turning into a bundled oracle or spec-driven synthesis engine.
   Expected-facts manifests for specific artifact families are fine; a
   full shadow simulator remains out of scope.
   When choosing between slices, prefer new legal interaction surfaces
   and stronger by-construction invariants over post-hoc whole-module
   "meaningfulness" scoring.

## Owner-directed capability lanes (2026-06-15)

Beyond the closed numbered phases and the open post-phase identity lane
(`IDENTITY-DEEPENING`), owner roadmap steering on `2026-06-15` named three
new capability lanes, each now task-tree-owned (`docs/TASK_TREE.md`):

1. **`SV-VERSION-TARGETING`** (`done` — closed `2026-06-16`) — an
   opt-in `--sv-version <2012|2017|2023>` gate (`Config::sv_version`) that
   targets a chosen IEEE 1800 standard valid-by-construction: **down-gating**
   (never emit a construct newer than the target — a standard-validity
   guarantee) and **up-opting** (deliberately emit a higher standard's
   distinctive synthesizable constructs, each proven downstream-clean in the
   matching tool standard mode). Default byte-identical; rules-first; a new
   per-version downstream acceptance axis. Decision
   [`0009`](docs/decisions/0009-sv-version-targeting.md); this directly serves
   the north star (expose version-specific downstream-tool bugs) and adds an
   explicit `sv_version` adversarial axis (steering gap 3) plus version-targeted
   breadth (steering gap 1). **Progress:** `.1` (decision `0009`) + `.2a`
   (design detail) + `.2b.1` (`SvVersion` enum + `--sv-version` knob +
   versioned emitter capability bound + introspection schema `1.2`) + `.2b.2a`
   (downstream `--language 1800-20xx` selector + focused real-tool acceptance
   proof) + `.2b.2b` (repo-owned `tool_matrix --sv-version-gate` +
   `ScenarioSet::SvVersionSweep` + per-version `saw_sv_version_*_targeted_acceptance`
   coverage facts, banked clean at `anvil-sv-version-gate-r1`: 9 scenarios /
   18 units / `coverage_gaps = []` / `18/0` Verilator + both Yosys) all **done**.
   `.2` (plumbing + down-gating + per-version acceptance axis) is complete, and
   the **first version-distinctive up-opt now ships** (decision
   [`0010`](docs/decisions/0010-sv-version-first-upopt-soft-packed-union.md)): a
   default-off `soft_union_slice_prob` knob renders a *proper low-bits* `Slice`
   (`a[hi:0]`) through an internal IEEE 1800-2023 `union soft` overlay
   (`u.w = src; gate = u.n`) — behaviour-preserving (packed-union members are
   LSB-aligned) and genuinely 2023 (heterogeneous-width packed-union members are
   legal only as `union soft`, §7.3.1) — fired only when both the knob is on
   **and** the target permits 2023; below 2023 it down-gates to the plain slice.
   `.3` is split into `.3a` (design — **done**), `.3b.1` (mechanism design-detail
   — **done**: an emitter overlay of a low-bits `Slice`, **not** an
   `AggregateKind` sibling, because a union is not concatenation-equivalent), and
   `.3b.2` (impl) → `.3b.2a` (**done**: the `Config::soft_union_slice_prob` knob +
   `src/ir/soft_union.rs` gen-time pass + the `permits(Sv2023)`-gated emitter
   overlay + the divergence/down-gate proofs + a banked Verilator `--language
   1800-2023` acceptance test in `tests/sv_version_downstream.rs`; default-off /
   byte-identical, snapshots 6/6) + `.3b.2b` (**done** `2026-06-16`: the
   repo-owned matrix up-opt gate — a tenth `sv2023_soft_union_upopt`
   `--sv-version-gate` scenario that genuinely emits the `union soft` overlay,
   run Verilator-only with Yosys/Icarus recorded no-op, lighting the
   `saw_sv_version_2023_soft_union_upopt` coverage fact; banked clean
   `anvil-sv-version-gate-upopt-r1`: 10 scenarios / 20 units /
   `coverage_gaps=[]` / Verilator 20/0 / Yosys 18/0 both modes). **The
   `SV-VERSION-TARGETING` tree is now CLOSED** — down-gating + up-opting +
   per-version downstream acceptance axis all delivered; further version-distinctive
   up-opts are open-ended post-tree breadth (no finite completion point, not a
   blocker, nothing retired). Default byte-identical throughout. This closes
   ROADMAP steering gap 1's "version-targeted breadth" with a real,
   downstream-proven 2023 construct (not just the 2012-floor down-gate).
2. **`STRUCTURED-EMISSION-EXPANSION`** (`active` — **activated `2026-06-16` by
   explicit owner directive**) — richer structured synthesizable SV surfaces
   (function/task, interface/modport, nested generate), valid-by-construction;
   bigger and more open-ended. Decision
   [`0012`](docs/decisions/0012-structured-emission-first-surface-combinational-function.md)
   picks the **first** surface: a default-off, valid-by-construction combinational
   `function automatic` emit-projection of an existing cone (over interface/modport
   — weak/version-inconsistent Yosys synth — and nested generate — bigger blast
   radius). **Progress:** `.1` (decision `0012`) + `.2a` (impl design-detail) +
   `.2b.1` (**done `2026-06-16`**: the live surface — `Config::function_emit_prob`
   + `Module.function_emit_gates` + `src/ir/function_emit.rs` gen-time mark + the
   `to_sv_with_modules` `<wire>__f` `function automatic` decl/positional-body/call
   rendering; 9 lib proofs; default-off / DUT byte-identical, snapshots 6/6; forced
   `function_emit_prob=1.0` sweep clean across Verilator `--lint-only` + both Yosys
   modes + Icarus, `anvil-fe-r2/`; `Slice` excluded from the first cut — a
   bit-select uses only a sub-range of its operand so a full-width param trips
   `-Wall UNUSEDSIGNAL`; still emitted inline, nothing retired, slice-aware
   projection = follow-up). `.2b.2` pre-split into `.2b.2a` (**done**:
   `Metrics::num_emitted_combinational_functions` ⇒ introspection schema MINOR
   bump `1.7 → 1.8`; default-off / DUT byte-identical) + `.2b.2b` (**done
   `2026-06-16`**: the repo-owned `tool_matrix --function-emit-gate` —
   `ScenarioSet::FunctionEmitSweep` + `build_function_emit_sweep_scenarios`
   [one comb-only `function_emit_prob=1.0` DUT × three construction strategies]
   + `ModuleReport.emitted_combinational_function` SV-text detection +
   `saw_combinational_function_emit` coverage fact + gap enforcement; banked
   clean `anvil-function-emit-gate-r1` [3 scenarios / 12 modules / 608
   emitted functions / `coverage_gaps = []` / `12/0` Verilator + both Yosys +
   Icarus compile]; default-off / DUT byte-identical, snapshots 6/6) + `.2b.2c`
   (**done `2026-06-16`**: the user-facing closeout — a new `How It Works` book
   chapter `book/src/structured-emission.md` with a byte-verified before/after
   example + the `function_emit_prob` knob entry in `book/src/knobs.md`,
   `USER_GUIDE.md`, and the README "Current CLI truth" (that README section was
   deleted as a duplicate by `README-POLICY-ADOPTION.2`, decision `0036`;
   `USER_GUIDE.md` owns it now); a Knowledge Map how-to
   card `combinational-function-emit`; docs-only / DUT byte-identical). **The
   first structured surface (the combinational `function automatic`
   emit-projection) is now delivered end-to-end** — `.2`/`.2b`/`.2b.2` all
   close. **`.3` design done `2026-06-16`** (decision
   [`0013`](docs/decisions/0013-structured-emission-second-surface-generate-loop.md),
   by owner steer *"structured emission: next surface"* → `generate`): the
   **second** surface is a default-off, valid-by-construction **`generate for`
   loop** emit-projection of an existing `{N{x}}` replication (index-regular by
   construction), chosen over `task` (also clean for *simple combinational void*
   tasks on the current toolchain — the leading **future** candidate, `.5+`, not
   retired), `interface`/`modport` (still weak Yosys synth), and
   constant-predicate `generate if` (dead untaken branch; the frontend lane
   already exercises it). Empirically grounded clean across Verilator `-Wall` +
   both Yosys modes + Icarus; the DUT emitter has no `generate`/`genvar` today,
   the frontend lane has `generate if`. Rules-first / default-off
   `generate_loop_emit_prob` ⇒ byte-identical; downstream gate
   `saw_generate_loop_emit`. The **second surface is now delivered end-to-end**
   (`.4a` design-detail + `.4b.1` live + `.4b.2` metric-schema-`1.9` + gate +
   `.4b.3` docs). The **third surface** (decision
   [`0014`](docs/decisions/0014-structured-emission-third-surface-combinational-task.md))
   — a default-off combinational **`task automatic`** emit-projection of a single
   gate, called from `always_comb` — is **also delivered end-to-end** (`.5`
   design + `.6a` design-detail + `.6b.1` live + `.6b.2` metric-schema-`1.10` +
   `tool_matrix --task-emit-gate` + `.6b.3` docs). The **fourth surface**
   (decision
   [`0015`](docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md),
   autonomously picked `2026-06-17` at the no-frontier boundary) is a default-off
   **wider-lane `generate for` part-select** — a behaviour-preserving broadening
   of the second surface from the 1-bit lane to `LW >= 1` (a `{N{x}}` replication
   whose lane is `LW` bits renders `assign <wire>[gi*LW +: LW] = <x>;`; `LW==1`
   stays the byte-identical `[gi]` form), the recorded wider-lane follow-up. It
   **reuses** the existing `generate_loop_emit_prob` knob + `num_emitted_generate_loops`
   metric (no new knob / no schema bump). Chosen over `interface`/`modport`
   (**empirically disqualified**: Icarus syntax-fails the modport port + both
   Yosys modes warn on the implicit interface-member decl) and nested/multi-level
   `generate` (clean but bigger blast radius); a fresh probe (Verilator 5.046
   `-Wall` + Yosys 0.64 both modes + Icarus 13.0) accepts the wider-lane
   part-select warning-clean + iverilog-sim-proven `== {N{x}}`. The **fourth
   surface is now delivered end-to-end** (`.7` design + `.8a` design-detail +
   `.8b` impl): `src/ir/generate_loop.rs` `gate_qualifies` relaxed to `LW >= 1`
   (`width == N*LW`) + the `src/emit/sv.rs` `render_generate_loop_block`
   `[gi*LW +: LW]` part-select branch (`LW==1` `[gi]` kept byte-identical),
   reusing `generate_loop_emit_prob` + `num_emitted_generate_loops` (no new knob
   / no schema bump); downstream-clean (a per-seed ON-vs-OFF sweep emits 9
   wider-lane part-selects, Verilator `-Wall` Δ=0 + Yosys both modes + Icarus;
   `--generate-loop-gate` regression-clean 12/0). The **fifth surface**
   (decision
   [`0016`](docs/decisions/0016-structured-emission-fifth-surface-cone-function.md),
   leaves `.9`/`.10b`) — a default-off combinational `function automatic`
   emit-projection of a whole **cone** (a root gate plus its single-use interior
   gates, deepening the first surface from one gate to a cone over the cone's
   boundary leaves) under its own `cone_function_emit_prob` knob (introspection
   schema `1.11`, `num_emitted_cone_functions`) — is **delivered end-to-end**
   (`src/ir/cone_function_emit.rs` + the emitter render + `tool_matrix
   --cone-function-gate`, banked clean `anvil-cone-function-gate-r1`). The
   **sixth surface** (decision
   [`0025`](docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md),
   leaves `.11`/`.12b`/`.13`) — a default-off multi-output combinational
   `task automatic` that co-emits a **co-supported, fan-in-independent group**
   (`k >= 2`, bounded at 8 members, generalizing the third surface from one
   `output` to several with a deduplicated input list; first shipped as a pair,
   then widened to `k>2`) under its own `multi_output_task_emit_prob` knob
   (introspection schema `1.14`, `num_emitted_multi_output_tasks`) — is
   **delivered end-to-end** (`src/ir/multi_output_task_emit.rs` + the emitter
   render + `tool_matrix --multi-output-task-gate`, banked clean
   `anvil-mo-k3-gate-r1` with a genuine `k=3` group). **Six structured
   surfaces delivered end-to-end.** The **seventh surface** (decision
   [`0027`](docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md),
   leaf `.14` design landed `2026-06-22`) — a default-off, valid-by-construction
   **procedural `always_comb` `if`/`else`** emit-projection of a `Mux` gate (the 2:1
   selection it renders today as the `(sel)?(a):(b)` ternary), written into a
   per-gate `<wire>__cv` output var with the existing net driven by a passthrough
   `assign` — is **picked and designed**; it is the **first procedural-conditional
   construct** in the lane (none of the six prior surfaces emits a procedural
   `if`/`else`). It reuses the decision-`0014` single-gate-task output-var +
   passthrough mechanism; own `mux_if_emit_prob` knob + `num_emitted_mux_if_blocks`
   metric (schema `1.14 → 1.15` at impl) + `--mux-if-gate` / `saw_mux_if_emit`
   (`__cv` detection). A fresh probe (Verilator `-Wall` 2012/2017/2023 + both Yosys
   modes + Icarus + iverilog sim-equiv 20000 vectors) is clean. The `.15a` impl
   design-detail and **`.15b.1` (the live source change)** are landed: the projection
   ships behind the opt-in `mux_if_emit_prob` knob (new `src/ir/mux_if_emit.rs` +
   `Module.mux_if_gates` + the `emit/sv.rs` `always_comb if/else` block + passthrough;
   10 lib proofs; default-off / DUT byte-identical, snapshots 6/6; forced-sweep
   downstream-clean across 5 seeds + ON-vs-OFF sim-equiv 20000 vectors). The seventh
   surface is now **delivered end-to-end**: `.15b.2` added the
   `num_emitted_mux_if_blocks` metric @ introspection schema `1.14 → 1.15` + the
   repo-owned `tool_matrix --mux-if-gate` + `saw_mux_if_emit` (banked clean
   `anvil-mux-if-gate-r1` — 3 scenarios / 12 modules / 12 emitting a `__cv` block /
   215 blocks / `coverage_gaps = []` / `12/0` Verilator + both Yosys + Icarus), and
   `.15b.3` landed the user docs (the `book/src/structured-emission.md` seventh-surface
   section with a byte-verified seed-1 example, the `mux_if_emit_prob` /
   `--mux-if-emit-prob` / `--mux-if-gate` entries in book/knobs + USER_GUIDE + README,
   the book example-JSON `1.14 → 1.15` refresh, and the `mux-if-emit` KM card). **Seven
   structured surfaces delivered end-to-end.** The **eighth surface** (decision
   [`0028`](docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md),
   leaves `.16` design + `.17a` impl design-detail + `.17b.1` live source landed
   `2026-06-22`) — a default-off, valid-by-construction
   procedural `always_comb` `if`/`else if` **priority chain** emit-projection of a
   dynamic-selector `CaseMux` gate (the N-way selection it renders today as the parallel
   `case (sel) … default` statement) — is now **live behind the opt-in
   `case_mux_if_emit_prob` knob** (`src/ir/case_mux_if_emit.rs` + `Module.case_mux_if_gates`
   + the `emit/sv.rs` structured-case `case`→`if`/`else if` body branch + 9 lib proofs;
   default-off / DUT byte-identical, snapshots 6/6; a forced sweep is Verilator `-Wall` Δ=0
   vs OFF + both Yosys + Icarus clean + generated-RTL ON-vs-OFF sim-equiv over 20000
   vectors); it is the recorded
   decision-`0027` follow-up, genuinely distinct from the seventh surface (the N-way
   `CaseMux` chain vs the single 2:1 `Mux` conditional) and from the existing `case`
   render (sequential-priority `if`/`else if` vs parallel-match `case`). Unlike the
   seventh surface it needs **no** `__cv` output-var + passthrough — a `CaseMux` is
   already an `always_comb`-written `logic` var, so only the block body swaps
   `case…endcase` → `if…else`. Own `case_mux_if_emit_prob` knob +
   `num_emitted_case_mux_if_chains` metric (schema `1.15 → 1.16` at impl) +
   `--case-mux-if-gate` / `saw_case_mux_if_emit` (metric-keyed detection, no new text
   token). A fresh probe (Verilator `-Wall` 2012/2017/2023 + both Yosys modes [32 cells,
   no warnings] + Icarus + iverilog sim-equiv to the parallel `case` over 20000 vectors +
   an exhaustive selector sweep) is clean. The `num_emitted_case_mux_if_chains` metric is
   now surfaced at introspection schema **`1.16`** (`.17b.2a`; live `--introspect` confirms
   `0` default / `53` forced). The repo-owned `tool_matrix --case-mux-if-gate` /
   `saw_case_mux_if_emit` (metric-keyed, `ScenarioSet::CaseMuxIfSweep` +
   `case_mux_prob`-biased focus config × 3 strategies) **landed `.17b.2b`** — banked clean
   `anvil-case-mux-if-gate-r1` (3 scenarios / 12 modules / 12 emitting a chain / 83
   chains / `coverage_gaps = []` / 12/0 Verilator + both Yosys + Icarus). The user docs
   **landed `.17b.3`** (the `book/src/structured-emission.md` eighth-surface section with a
   byte-verified seed-1 before/after + the `case_mux_if_emit_prob` entries in
   book/knobs/USER_GUIDE/README + the deferred book example-JSON `schema_version` `1.15 →
   1.16` refresh + a `case-mux-if-emit` KM card; `mdbook build`/`book_examples`
   3/3/`check_knowledge_map` clean) ⇒ **`.17b` / `.17` close; the EIGHTH structured surface
   is delivered end-to-end** and the lane returns to a no-frontier boundary. Chosen over
   nested/multi-level `generate` (no
   by-construction source — operand-uniqueness CSE shares the inner `{N{x}}` so the
   existing single-level loop already fires on the outer `{M{y}}`) and
   `interface`/`modport` (empirically **disqualified** — Icarus syntax-fails the modport
   port and both Yosys modes warn on the implicit interface-member decl). The **ninth
   surface** (decision
   [`0029`](docs/decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md),
   leaf `.18` design landed `2026-06-23`) — a default-off, valid-by-construction procedural
   `always_comb` `if`/`else if` **masked** priority chain `(sel & care_mask) == value_masked`
   emit-projection of a wildcard `CasezMux` gate (the N-way wildcard selection it renders
   today as the parallel `casez (sel) … default` statement), writing the gate's existing
   `always_comb`-written `logic` var (no `__cv` passthrough, the eighth-surface precedent) —
   is **picked and designed**. It generalizes the eighth surface's bare-equality `CaseMux`
   chain to the wildcard `CasezMux`, reusing the established `care_mask = (~wildcard_mask) &
   sel_mask` idiom from `metrics.rs`/`compact.rs`. A fresh probe **disqualified** the concise
   `sel ==? pattern` wildcard-equality form (Yosys `0.64` rejects `==?` in both repo modes)
   and proved the lowered masked-AND form clean across Verilator `-Wall` 2012/2017/2023 +
   both Yosys modes + Icarus, exhaustively iverilog `vvp` sim-equivalent to the `casez`
   (128/128 disjoint + 128/128 a hand-built overlapping-priority probe). Own
   `casez_mux_if_emit_prob` knob + `num_emitted_casez_mux_if_chains` metric (schema
   `1.16 → 1.17` at impl) + metric-keyed `--casez-mux-if-gate` / `saw_casez_mux_if_emit`.
   The **ninth surface is now delivered end-to-end** (`2026-06-23`): `.19a` design-detail +
   `.19b.1` live (`src/ir/casez_mux_if_emit.rs` + `Module.casez_mux_if_gates` + the
   `emit/sv.rs` `casez…endcase → masked if/else if` body branch, no `__cv`) + `.19b.2a`
   metric `num_emitted_casez_mux_if_chains` @ introspection schema `1.17` + `.19b.2b`
   repo-owned `tool_matrix --casez-mux-if-gate` / metric-keyed `saw_casez_mux_if_emit`
   (banked clean `anvil-casez-mux-if-gate-r1`: 3 scenarios / 12 modules / 108 chains /
   `coverage_gaps = []` / 12/0 Verilator + both Yosys + Icarus) + `.19b.3` user docs.
   Default-off / DUT byte-identical throughout. **Nine structured surfaces delivered
   end-to-end**; the lane returned to a **no-active-frontier boundary** and the tree was
   **sealed `2026-08-13`** at that boundary, its ids still resolving there. nested/multi-level
   `generate` and `interface`/`modport` were carried forward as the vetted future surfaces,
   each with its own decision. Serves ROADMAP steering gap 1 (richer structured emission).
   Nothing retired.

   **The lane continues as `STRUCTURED-EMISSION-EXPANSION-2`, and the TENTH surface is live**
   (`2026-08-26`). `.1a` picked it on a fresh six-leg probe — nested/multi-level `generate`
   over `interface`/`modport`, which **Icarus rejects outright** (`syntax error` on a modport
   port at both `-g2012` and `-g2005-sv`), deferred-not-retired with a testable unblock
   condition. `.1b.1` then shipped it **and superseded `.1a`'s candidate rule on measurement**
   (decision [`0105`](docs/decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md)):
   the pinned *replication of a replication* is **0 of 3,789** emitted replications,
   module-scoped, 0 of them in the flat lane where the gate must run; and rendering it from the
   innermost lane strands the inner wire into a new `-Wall` `UNUSEDSIGNAL`, i.e. a **nonzero
   ON-vs-OFF delta**, which is this lane's own defect criterion. (Both figures are `.1b.1a`
   corrections: `.1b.1` published *2 of 3,789* from a leg that grepped multi-module files
   whole, and called the delta a *rejection* — the shipped `--lint-only` adapter accepts it.) **This re-derived, from generated output, the reason the eighth-surface pick already
   recorded in June** — *"no by-construction source"* — which `.1a` did not reconcile against.
   The shipped rule factors the replication count (`K = A*B`, `A,B >= 2`), emits
   the same construct — identical up to the genvar names — and reaches **44 %** of flat-lane replications
   with 10 of 12 forced seeds emitting a block. Own `nested_generate_loop_emit_prob` knob +
   `--nested-generate-loop-emit-prob` flag + `KnobId::NestedGenerateLoopEmitProb` (the
   `emission` category becomes **ten**) + membership of `structured-emission-max` at the
   shared `STRUCTURED_EMISSION_MAX_PROB`. Default-off / DUT byte-identical (snapshots 6/6).
   `.1b.2` delivered the observability half (`2026-08-27`): the
   `num_emitted_nested_generate_loops` metric @ schema **`1.29 → 1.30`** and the repo-owned
   `tool_matrix --nested-generate-loop-gate`, clean on its first run — 3 scenarios / 12
   modules / 7 emitting / 22 blocks / `coverage_gaps = []` / `12/0` Verilator + both Yosys
   modes + Icarus, digest banked. Its coverage fact is **metric-keyed**, and that forced a
   repair to the SECOND surface: `emitted_generate_loop` was
   `sv_text.contains("generate")`, which a nested block also satisfies, so a nested-only
   module lit the single-level surface's fact. Both are now read off their exact metrics —
   measured on the new bank, 7 of 12 files contain `generate` and `saw_generate_loop_emit`
   stays dark, while `--generate-loop-gate` re-runs clean.
   `.1b.3` documented it as shipped (`2026-08-27`): a book chapter section, a `knobs.md` entry, a
   USER_GUIDE bullet and a KM card, with **both** body forms byte-verified from real generated
   output and the wider-lane form measured at **2 of 1,222** blocks over 60 forced seeds. It also
   corrected a book claim the tenth surface made **false** rather than stale — *"every sibling
   exclusion is vacuous in practice"* — since the two `generate` surfaces now share one candidate
   pool.
   `.1b.4` ran the decision-`0032` max-min **recalibration** over nine surfaces (`2026-08-27`)
   and **`0.25` stands** — but the criterion is what moved. `0.30`, a grid point `0032` stepped
   over, is the argmax of **both** the eight- and nine-surface floor at 20 seeds and is **not
   separable** from `0.25` (paired `t = +1.85` / `+2.07`, 4–5 of 20 seeds worse). On the
   eight-surface floor every other point **is** separated (`|t| = 3.15…7.98`); on the
   nine-surface floor **none** is (`|t| ≤ 2.63`), so that criterion selects no grid point at
   all. The nine-surface floor is pinned by the tenth
   surface at every `p`, whose **isolated ceiling is 60.0** against **350.4** for the next
   smallest — a **5.8×** population gap no probability closes. Producer:
   `scripts/structured_emission_max_calibration.py`, whose `--control` reproduces `0032`'s
   published table exactly.
   `.1b.5` closed the strand (`2026-08-27`): the tenth surface **joins**
   `distinct_emit_surfaces`, measured first and raised second — every universal interaction
   scenario reaches **9** distinct surfaces in one downstream-accepted module and the 2023 one
   **10**, so `ALL_EMIT_SURFACES` goes `8 → 9` and its version-gated sibling `9 → 10`, gate
   clean at the raised bar and banked. Both gated names **lost their count**: a tenth surface
   made `ALL_NINE_EMIT_SURFACES` wrong in its *name* before its value, and nothing checks a
   number baked into an identifier.
   **The tenth surface is delivered end to end and `.1` is closed.** The lane stays open-ended —
   a further surface becomes `.3` when it is picked, on its own evidence.
3. **`SEMANTIC-INTROSPECTION-EXPANSION`** (`active` — **activated `2026-06-16`
   by explicit owner directive**: deep semantic introspection first-class +
   everything MCP-queryable via a top-notch API). A first-class, versioned,
   MCP-queryable, **SCHEMA-DERIVED derived-RELATION** query surface beyond
   today's structural/metric projection: a `DerivedAnalysis` introspection
   section (schema `1.3`) + a pure MCP `analyze` tool answering *what depends on
   what* over the already-emitted IR by pure graph traversal — **relations, not
   behaviour** (the decision `0004` no-shadow-simulator / structure-first
   boundary, ROADMAP steering gap 4, is the permanent ceiling). Decision
   [`0011`](docs/decisions/0011-semantic-introspection-derived-query-surface.md);
   `.1` + `.2` + `.3` + `.4` + `.5` **done** — **all four named derived queries
   delivered end-to-end**: the output **support cone** (`output_support`, `.2`),
   its dual fan-out (`input_reach`, `.3`), **per-flop reset/data provenance**
   (`flop_reset_provenance`, `.4`), and **per-module reachability** from the top
   via the instance graph (`module_reachability`, `.5`), as the pure
   `src/introspect/analyze.rs` core + the pure MCP `analyze` tool + the
   `DerivedAnalysisDocument` (schema `1.7`) + book/USER_GUIDE/schema-doc/KM, DUT
   byte-identical. `.6` **done** (`2026-06-23`) adds a **fifth** derived query,
   `flop_dependencies` — the **register-to-register dependency graph** (per flop its
   direct register predecessors/successors + a self-feedback flag; the register-level
   analog of `module_reachability`, reusing the support/reach cone machinery; schema
   `1.18`), the first query beyond decision `0011`'s four named kinds, under the lane's
   open-ended-breadth clause: `.6a` design-detail + `.6b.1` pure core + `.6b.2` surface
   (registry + `run_analyze` dispatch + `analyze_schema` enum + book/USER_GUIDE/
   schema-doc/README/KM + e2e `anvil-mcp` smoke), DUT byte-identical. `.7` **done**
   (`2026-06-23`) adds a **sixth** derived query, `memory_provenance` — per-inferrable
   -memory **port provenance** (each `Memory`'s shape + the support cone of each of its
   four driving ports: read/write address, write data, write enable; schema `1.19`), the
   **second** query beyond decision `0011`'s four named kinds and **the first to open the
   documented opaque-`MemRead`-leaf boundary** (the prior queries terminate a support cone
   at a `MemRead`; this one reports what drives the memory's input ports, reusing the same
   `build_cone` machinery, without recursing through its contents): `.7a` design-detail +
   `.7b.1` pure core + `.7b.2` surface (registry + `run_analyze` dispatch + `analyze_schema`
   enum + book/USER_GUIDE/schema-doc/README/KM + e2e `anvil-mcp` smoke), DUT byte-identical.
   `.8` **done** (`2026-06-23`) adds a **seventh** derived query, `fsm_provenance` —
   per-generated-encoding-FSM **provenance** (each `Fsm`'s shape — `num_states`/`encoding`/
   `state_width`/`sel_width`/`out_width`/`is_mealy` — + the support cone of its one generated
   input, the transition-select cone `sel`; schema `1.20`), the **third** query beyond
   decision `0011`'s four named kinds and the **second to open a documented opaque-leaf
   boundary** — the `Node::FsmOut` sibling of `.7`'s `MemRead` (the prior queries terminate a
   support cone at an `FsmOut`; this one reports what drives the FSM's `sel` input, reusing the
   same `build_cone` machinery, without recursing through its registered state and without
   surfacing the transition/output table values): `.8a` design-detail + `.8b.1` pure core +
   `.8b.2` surface (registry + `run_analyze` dispatch + `analyze_schema` enum +
   book/USER_GUIDE/schema-doc/README/KM + e2e `anvil-mcp` smoke), DUT byte-identical.
   `.9` **done** (`2026-06-23`) adds an **eighth** derived query, `node_drivers` —
   per-node **immediate (1-hop) driver adjacency** (each IR node's kind/width/gate-`op`
   + its direct operand `NodeRef`s — operand id/kind/resolved handle — in operand order;
   schema `1.21`), the **fourth** query beyond decision `0011`'s four named kinds: the
   **atomic node-level primitive complementing the transitive `output_support` cone**
   (where a cone collapses to its boundary leaves and names neither interior gates nor
   their ops, `node_drivers` exposes the node-level fan-in graph one hop at a time and
   surfaces each node's `GateOp`): `.9a` design-detail + `.9b.1` pure core (a single
   one-hop pass over `m.nodes`, no transitive walk) + `.9b.2` surface (registry +
   `run_analyze` dispatch + `analyze_schema` enum + book/USER_GUIDE/schema-doc/README/KM
   + e2e `anvil-mcp` smoke), DUT byte-identical.
   `.10` **done** (`2026-06-24`) adds a **ninth** derived query, `node_readers` — the
   **exact transpose of `node_drivers`**: per-node **immediate (1-hop) reader adjacency**
   (each IR node's readers — the nodes that list it as a direct operand — in ascending
   node-id order; schema `1.22`), the **fifth** query beyond decision `0011`'s four named
   kinds and the node-level fan-out dual of `node_drivers`, with the provable duality
   `B ∈ node_drivers(A) ⇔ A ∈ node_readers(B)` so an agent can walk the construction DAG
   in either direction one hop at a time: `.10a` design-detail + `.10b.1` pure core (one
   pass transposing each `Gate`'s operands via a `BTreeMap<u32,BTreeSet<u32>>` reader
   index) + `.10b.2` surface (registry + `run_analyze` dispatch + `analyze_schema` enum +
   book/USER_GUIDE/schema-doc/README/KM + e2e `anvil-mcp` smoke), DUT byte-identical.
   `.11` **done** (`2026-06-24`) adds a **tenth** derived query, `instance_provenance` — for
   each child instance in a design's top, the support cone of each child output port built
   **inside the child module's own node graph** (schema `1.23`), the **sixth** query beyond
   decision `0011`'s four named kinds and the **third opaque-leaf boundary-opener** —
   completing the trilogy with `memory_provenance` (`.7`, `Node::MemRead`) and
   `fsm_provenance` (`.8`, `Node::FsmOut`) by opening the `Node::InstanceOutput` leaf — and
   the **first and only derived query that crosses the module boundary** (every prior query
   lives in one module's node graph), which is exactly why it is **design-only** (a bare
   `Module` carries the `InstanceOutput` leaves but not the child-definition table needed to
   descend; the single-module variant is the degenerate no-child-defs case): `.11a`
   design-detail + `.11b.1` pure core (reusing `build_cone` unchanged with the child as its
   walked module — `InstanceProvenance { instance, module, role, output_support:
   Vec<SupportCone> }` reusing `SupportCone`) + `.11b.2` surface (registry + `run_analyze`
   dispatch + `analyze_schema` enum + schema `1.22 → 1.23` + book/USER_GUIDE/schema-doc/
   README/KM + e2e `anvil-mcp` smoke), DUT byte-identical.
   `.12` **done** (`2026-06-24`) adds an **eleventh** derived query, `instance_input_bindings` —
   the **parent-side dual of `instance_provenance` `.11`**: for each child instance in a
   design's top, the **parent node** (`NodeRef`) driving each child **input** port, read from
   the instance's `inputs` binding table (schema `1.24`), the **seventh** query beyond decision
   `0011`'s four named kinds. `.11` descends *into* the child for each output; `.12` ascends to
   the *parent* for each input — chaining the two traces a parent signal across the module
   boundary. Unlike `.11` (design-only), `.12`'s single-module variant is **non-degenerate**
   (the parent driver lives in the bare module's graph; only the child input port *name*
   degrades to `"port<id>"`): `.12a` design-detail + `.12b.1` pure core (a pure read of
   `Instance.inputs` — `InstanceInputBindings { instance, module, role, input_bindings }` +
   `InstanceInputBinding { port, driver: NodeRef }` reusing `NodeRef`) + `.12b.2` surface
   (registry + `run_analyze` dispatch + `analyze_schema` enum + schema `1.23 → 1.24` +
   book/USER_GUIDE/schema-doc/README/TOOLBOX/KM + an e2e `anvil-mcp` smoke that found-and-corrected
   a control-port doc bug), DUT byte-identical.
   `.13` **done** (`2026-06-24`) adds a **twelfth** derived query, `longest_path` — for a target
   (an output port / `"flop:<id>"`, the `output_support` namespace), one representative **longest
   combinational fan-in path**: the ordered chain of interior gates (each with its op) realizing
   `output_support`'s scalar `cone_depth`, terminating at a boundary leaf (`NodeRef`). The
   **witness for the scalar `cone_depth`** and the **transitive complement to `node_drivers`**;
   structural gate-depth NOT timing; provably `longest_path(t).depth == output_support(t).cone_depth`;
   the **eighth** query beyond decision `0011`'s four named kinds. `.13a` design-detail + `.13b.1`
   pure core (two pure passes — a `node_depth` memo + a greedy max-child-depth descent, ties →
   smallest operand node id ⇒ a unique byte-stable path; `LongestPath { target, depth, path:
   Vec<PathStep>, leaf: Option<NodeRef> }` reusing `NodeRef`) + `.13b.2` surface (registry +
   `run_analyze` dispatch + `analyze_schema` enum + schema `1.24 → 1.25` +
   book/USER_GUIDE/schema-doc/README/TOOLBOX/KM + an e2e `anvil-mcp` smoke), DUT byte-identical.
   `.14` **done** (`2026-06-24`) adds a **thirteenth** derived query, `node_reach` — for a node
   addressed `"node:<id>"`, its **transitive combinational fan-OUT**: the boundary sinks it reaches
   (`reaches_outputs` output ports + `reaches_flops` flop `D` cones + `fanout_targets`). The
   **transitive complement to `node_readers`** completing the node-addressed driver/reader ×
   1-hop/transitive 2×2 matrix (`node_drivers`/`node_readers`/`longest_path`/`node_reach`), and the
   node-addressed **generalization of `input_reach`** that **subsumes** the per-FSM/per-memory reach
   candidate (address a `MemRead`/`FsmOut` node by `kind`; none retired); provably
   `node_reach("node:<PrimaryInput-of-i>") == input_reach(i)`; sinks output ports + flop `D`s only
   (symmetric with `input_reach`); the register boundary is automatic (a flop is not a `Gate` ⇒ no
   reader edge). The **ninth** query beyond decision `0011`'s four named kinds. `.14a` design-detail
   + `.14b.1` pure core (transpose operands → reader index, forward-closure BFS, classify sinks;
   `NodeReach { node, kind, op, width, reaches_outputs, reaches_flops, fanout_targets }`) + `.14b.2`
   surface (registry + `run_analyze` dispatch + `analyze_schema` enum + schema `1.25 → 1.26` +
   book/USER_GUIDE/schema-doc/README/TOOLBOX/KM + an e2e `anvil-mcp` smoke; the live smoke
   cross-checked `node_reach == input_reach` for every primary input — no spec-vs-reality bug),
   DUT byte-identical.
   `.15` **done** (`2026-06-24`) adds a **fourteenth** derived query, `reach_path` — the
   **forward-transitive witness**: for a start node `"node:<id>"`, one representative longest
   combinational fan-OUT path to a boundary sink (an output port, or a flop `D` as
   `"flop:<id>"`); the forward complement to `longest_path` (`.13`) and the path-witness for
   `node_reach` (`.14`), reusing `PathStep` + a new `ReachPath` payload, at schema `1.27`.
   `.16` **done** (`2026-08-15`) is the lane's first **metrics** leaf rather than a relation
   leaf, and it repairs a gap rather than adding breadth: the `fsm` / `memory` /
   packed-aggregate motifs were counted **only** by `DesignMetrics` fields that count
   *modules*, and a non-hierarchical run produces a `Module`, not a `Design`, so it emits no
   `design_metrics` at all — a flat `--fsm-prob 1.0` run emitted a real FSM and
   `--introspect` reported no metric for it (measured at `CAPABILITY-BREADTH-EXPANSION.5a`).
   Five per-module counts on `Metrics` (`num_fsms`, `num_mealy_fsms`, `num_memories`,
   `num_packed_aggregate_groups`, `num_array_packed_aggregate_groups`) at schema
   `1.28 → 1.29` close it, so decision `0017`'s *queryable via `--introspect`* clause now
   holds in the **default** lane. Both levels read one shared `motif_counts` predicate
   (`feedback_full_factorization`), with a per-family agreement proof holding the join; DUT
   byte-identical (snapshots 6/6).
   **No active frontier** — further derived-query kinds (recursive multi-level instance descent; a
   two-endpoint witness-path; instance-input reach sinks) remain
   open-ended breadth, not a blocker, none retired. Extends
   `AGENT-INTROSPECTION-MCP` / `AGENT-MCP-EXPANSION`.

Nothing is retired; all three are tracked task trees, and the
`IDENTITY-DEEPENING.3b.2b` frontier (cross-module whole-module sequential
equivalence) is now **delivered** (`2026-06-16`): the opt-in
`hierarchy_sequential_module_dedup` pass merges whole stateful flops-only leaf
modules proven sequentially equivalent by a bounded cross-module bisimulation,
banked downstream-clean and surfaced at introspection schema `1.4`. The
`IDENTITY-DEEPENING` lane stays `active` with no current frontier — the deeper
module-equivalence boundaries (memory / FSM / wrapper / retimed-state) remain
named, not-started future leaves (open-ended, not a blocker, none retired).

## Phase 0 — Scaffolding (done)

- Cargo project, module skeleton, CLI entry point.
- Design docs (`book/`) capturing the core algorithm.
- `Module`, `Port`, `Net`, `Node`, `Gate`, `Flop` IR types defined.
- CLI accepts `--seed`, `--count`, `--out`, `--config`, `--dump-config`.

**Exit criteria (met locally):** `cargo build`, `cargo test`,
`cargo clippy -D warnings`, `cargo fmt --check` all clean. Reproducibility
test passes byte-identical output for the same seed.

## Phase 1 — Single-module MVP (done)

One module, no hierarchy, no inter-module sharing. Combinational *and*
sequential logic from the start — flops are part of the same fanin-cone
recursion (Q is a leaf, D opens a new sub-cone, worklist drains).

- Random N inputs, M outputs, random widths per port.
- Per-output fanin cone recursion with depth budget.
- Gate set: bitwise (`and`, `or`, `xor`, `not`), arithmetic
  (`+`, `-`, `==`, `<`), `mux`, `slice`, `concat`, constants.
- **Sequential discipline:** single `clk` (posedge) and single `rst_n`
  (async, active-low) shared by every flop in the module. One
  `always_ff @(posedge clk or negedge rst_n)` block per module.
- Width propagates top-down; dependency set propagates bottom-up.
- Non-triviality: every output and every flop-D cone has dep-set ≥ 1,
  enforced at cone root.
- Tree-shaped cones only (each internal signal has one consumer).
- SV emitter produces `module` + `assign` + `always_ff`.

**Exit criteria:** 1000 modules generated from random seeds, all parse
and elaborate in Verilator without error, all Yosys-synthesize to
non-empty netlists, both with and without flops. **Met locally.** The
repo-owned `tool_matrix` harness now has a completed current-code Phase
1 report at
`anvil-tool-matrix-phase1-real-r21/tool_matrix_report.json`:

- `scenario_count = 15`
- `modules_per_scenario = 67`
- `total_modules = 1005`
- `coverage_gaps = []`
- `Verilator pass/fail = 1005/0`
- `Yosys without-abc pass/fail = 1005/0`
- `Yosys with-abc pass/fail = 1005/0`

That completed run exercises the full built-in adversarial matrix across
construction strategies, identity modes, factorization levels, and the
share-heavy / motif-heavy stress profiles. The harness treats warnings
as failures, so this is a real zero-warning closure, not a noisy green
run.

## Phase 2 — Signal sharing (DAG cones) (done)

- Signal pool of already-created internal wires.
- Per-operand `share_prob` decision: recurse (tree) or reuse (DAG).
  Mixing is the default — a single gate's operands can freely combine
  shared and freshly-built sub-cones.
- Under `identity_mode = node-id` with effective factorization level
  `>= cse`, a conservative post-drain flop merge now extends sharing to
  state elements too: flops collapse when ANVIL can prove their D-cones
  implement the same currently-normalized functionality over the same
  canonical leaf endpoints, together with the same `width` and reset
  semantics. At effective level `e-graph`, a bounded semantic
  post-construction gate merge is also live for small-support
  combinational cones over the same canonical leaf variables, with
  12-bit shallow truth-table proofs admitted only inside the current
  node/work budget.
- Dep-set propagation correctly handles shared fanout.
- Fanout stress: a single wire can drive many consumers.
- Anti-collapse rules still apply post-share (no `x ^ x` even when both
  operands come from pool reuse).

**Exit criteria (met locally):** generator produces cones with
controlled sharing factor; synthesis still succeeds; no multi-driver
violations; Verilator lint passes on a representative seed sweep with
`share_prob` ∈ {0.0, 0.3, 0.9}. The repo-owned `tool_matrix` harness
now has a completed current-code Phase 2 sharing report at
`anvil-tool-matrix-phase2-share-r1/tool_matrix_report.json`:

- `scenario_count = 18`
- `modules_per_scenario = 12`
- `total_modules = 216`
- `coverage_gaps = []`
- `Verilator pass/fail = 216/0`
- `Yosys without-abc pass/fail = 216/0`
- `Yosys with-abc pass/fail = 216/0`
- normalized sharing sweep:
  - `share_prob = 0.0`: `shared_node_fraction = 0.4122`,
    `avg_nodes/module = 4727.56`
  - `share_prob = 0.3`: `shared_node_fraction = 0.4232`,
    `avg_nodes/module = 3525.01`
  - `share_prob = 0.9`: `shared_node_fraction = 0.4386`,
    `avg_nodes/module = 2117.76`

The normalized metric matters: raw `total_shared_nodes` falls as
`share_prob` rises because stronger reuse collapses the graph. The gate
therefore proves controllability with `shared_node_fraction`
(`total_shared_nodes / total_nodes`) while also recording the expected
node-count collapse.

## Phase 3 — Structured combinational ops (done)

- `case`/`casez` expressions. **Both landed as structured
  combinational case-style blocks: dynamic selectors emit
  `always_comb case` / `always_comb casez`, while constant selectors
  lower to continuous `assign` statements.**
- Priority encoders, one-hot decoders. **Priority encoder landed
  (Rule 17).**
- Reduction operators (`&`, `|`, `^` unary). **Selectable gate
  category landed.**
- Shift by variable amount. **Landed.** `Shl` / `Shr` now have both
  surfaces: constant-amount shifts via the Rule 19 motif
  (`const_shift_amount_prob`) and variable-amount shifts via the
  ordinary recursive operand path when that coin misses.
- Generic `Slice` / `Concat` as selectable surfaces. **Landed.**
  They are no longer helper-only width-adapter / block-assembly shapes;
  the structured picker now emits real non-degenerate `Slice` and
  variadic `Concat` gates directly.
- `for`-loop unrolled logic (statically bounded). **Landed.** The leaf
  kernel now has a structured bounded `always_comb` for-loop fold over
  packed chunks via `for_fold_prob` and `GateOp::ForFold`; constant
  packed sources lower to a continuous `assign` of the folded literal.
- Linear-combination compound motif (`Σ sᵢ·cᵢ`, etc.) **landed.**

Phase 3 is now **done**. The previously explicit breadth gaps are
landed (`case`, `casez`, variable shifts, generic selectable `Slice` /
`Concat`, bounded unrolled logic), and the repo-owned closure evidence
now exists too via
`anvil-tool-matrix-phase3-structured-r4/tool_matrix_report.json`
(`21` scenarios, `10` modules/scenario, `210` total modules,
`coverage_gaps = []`, and `210/0` pass-fail in Verilator plus both
repo-owned Yosys modes).

**Exit criteria:** motif library covers common synthesizable idioms and
the structured surface has its own representative clean-run closure
evidence.

## Phase 4 — Hierarchy (done)

**Status:** `done` as of `2026-05-16`. Both Phase 4 task trees are
complete: [`HIERARCHY-AWARE-IDENTITY`](docs/tasks/HIERARCHY-AWARE-IDENTITY.md)
(all five leaves, r85–r87 — the doctrine "NodeId = identity of an
expression" now extends to "ModuleId = identity of a hierarchical module
template" under the opt-in `Config::hierarchy_module_dedup` knob) and
[`PHASE-4-HIERARCHY`](docs/tasks/PHASE-4-HIERARCHY.md) (the
Surface-Inventory audit `.1` proved the instrumented hierarchy surface
is fully landed-proven, and `.3` closed Phase 4 against the explicit
exit criteria below). Phase 4's `rN`-named linear coverage slices landed
under the rN cadence; multi-slice sub-objectives were task-tree-managed
per [docs/TASK_TREE.md](docs/TASK_TREE.md). Phase 4 is **closed by a
deliberate, evidence-backed scope cut** (see `PHASE-4-HIERARCHY`
Decisions): the implemented surface is declared a sufficient real
design/instance layer; the residual "broader registered hierarchy
patterns" is open-ended capability-deepening with no completion point
and is **not** a Phase 4 blocker. No mode or strategy was retired — every
implemented route remains; further breadth, if ever pursued, lands as
post-Phase-4 `rN` slices without reopening the phase.

Post-closure identity follow-up `HIERARCHY-DEDUP-PRUNE.1` tightened the
opt-in module-dedup cleanup: after a real structural merge, definitions
that were reachable before dedup but become unreachable from the top are
pruned; no-merge calls are preserved, and pre-existing
under-instantiated library modules are not removed by the reachability
cleanup unless the structural dedup merge itself collapses them.

**Exit criteria (met):** Phase 4 closes when all of the following hold,
each visible in a repo-owned artifact (not narrative):

1. ANVIL emits real multi-file hierarchical `Design`s — a declared top
   plus instantiated children, design-level validated — across both the
   legacy exact wrapper lane and the bounded recursive lane, including
   mixed leaf depth and per-depth branching. *(met: r87, `artifact_kind
   = "design"`, recursive + wrapper scenarios)*
2. Both child-sourcing modes (`library` reuse/under-instantiation and
   `on-demand` profiled child synthesis) are exercised. *(met: r87
   `saw_on_demand_child_sourcing`, `saw_profiled_child_interface_synthesis`,
   `saw_reused_child_definition`, `saw_underinstantiated_library`)*
3. The full instrumented hierarchy routing/composition surface
   (combinational + registered sibling and parent-composed child-input
   binding, parent-cone helper instances and multi-helper budgets,
   parent-local flops, parent-port-composed parent outputs, recursive
   non-top variants, hierarchy-aware identity/dedup) is proven by gated
   coverage facts. *(met: r87 — 92 Phase4-gated hierarchy `saw_*` facts
   all `true`, `coverage_gaps = []`)*
4. The closing matrix gate is downstream-clean. *(met: r87 — 210
   scenarios, 840 designs, `840/0` in Verilator and both repo-owned
   Yosys modes)*
5. The surface is a sufficient real design/instance layer to unblock
   Phase 5 parameterization. *(met: criteria 1–4 jointly satisfy the
   Phase 5 hard prerequisite; remaining parameter-aware work belongs to
   Phase 5 by roadmap decree, not Phase 4)*

Scope note: "broader registered hierarchy patterns" is open-ended
capability-deepening, not an exit criterion; per the `PHASE-4-HIERARCHY`
audit it has no finite completion point and is explicitly excluded from
the Phase 4 bar (no mode/strategy retired; future breadth is optional
post-Phase-4 `rN` work). Closing artifact:
`anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`.

**Repo-owned Phase 4 hierarchy closure (latest full bank met locally):** the refreshed
hierarchy gate now exists at
`anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`
with multi-file output, correct top declaration, design-level
validation, representative wrapper and recursive profiles,
`210` scenarios, `840` total designs, `coverage_gaps = []`, and clean Verilator + Yosys
elaboration/synthesis on the broadened hierarchy matrix
(`840/0` in Verilator plus both repo-owned Yosys modes).

**Where the working went, per source rather than by a blanket pointer.** The per-slice
landed-work enumeration and the ~40 focused targeted-evidence blocks this section used to
carry were shed under
[`0082`](docs/decisions/0082-a-closed-phase-keeps-its-verdict-and-sheds-its-evidence.md):
a closed phase keeps its **verdict** and sheds the **working** that produced it. The working
is not gone and it is not all in one place, which is why this names three destinations
instead of one —
[`PHASE-4-HIERARCHY`](docs/tasks/PHASE-4-HIERARCHY.md) and
[`HIERARCHY-AWARE-IDENTITY`](docs/tasks/HIERARCHY-AWARE-IDENTITY.md) hold the per-leaf
Verification Logs (`0053` makes the owning task leaf the only live-doc evidence surface);
the hierarchy planner's construction rules, routing modes and helper-instance vocabulary are
documented in the book (`book/src/hierarchy.md`, reached from
[`book/src/SUMMARY.md`](book/src/SUMMARY.md)); and the gate banks named above are classified
in [`docs/evidence/INVENTORY.md`](docs/evidence/INVENTORY.md). `git log --grep
'PHASE-4-HIERARCHY'` reconstructs the slice order the enumeration used to restate.


## Phase 5 — Parameterization (done)

**Status:** `done` as of `2026-05-17`. Delivered by the
[`PHASE-5-PARAMETERIZATION`](docs/tasks/PHASE-5-PARAMETERIZATION.md)
task tree (`.1` design → `.2.1` scaffold → `.2.2.*` soundness gate,
rules-first parameterizable-leaf constructor, instantiation
substitution → `.2.3` parameter-aware identity → `.2.4` matrix gate).
Original intent of the phase:

- Generated modules take `parameter` declarations for widths.
- Instantiation picks parameter values from allowed ranges.
- Parameter-dependent widths propagate correctly through cone generation.
- Parameter-aware identity must remain sound: different parameter values
  cannot accidentally alias to one `NodeId` or one module template
  unless the resulting structure is genuinely equivalent.
- IR-level design recorded in `book/src/ir.md` "Future extensions /
  Parameters and generics" and `DEVELOPMENT_NOTES.md` "Phase 5
  parameterization design".

**Exit criteria (met):** Phase 5 closes when all of the following hold,
each visible in a repo-owned artifact (not narrative):

1. ANVIL emits modules with a real width `parameter`
   (`module M #(parameter int W = D) (input [W-1:0] …, output
   [W-1:0] …)`), valid by construction, built rules-first (the
   width-homogeneous `build_parameterizable_leaf`, not
   generate-then-filter). *(met: `width_parameterization_prob` opt-in;
   `is_width_generic` soundness gate; default-off byte-identical.)*
2. Instances pick parameter values reproducibly from the allowed range
   and override via `#(.W(v))`, with the design still passing
   `validate_design` (resolved-width child-port checks). *(met:
   `Instance.param_bindings`; per-instance `g.rng` pick; focused proof
   `width_parameterization_instances_override_at_multiple_values` shows
   ≥2 distinct in-range overrides of one template across all four
   `ConstructionStrategy` values.)*
3. Parameter-aware identity is sound: two parameterizable templates
   differing only in design width share one canonical signature; a
   concrete module never aliases a parameterized one; `dedup_modules`
   unchanged; the H-A-I.1/.2/.4 regressions still pass. *(met:
   `.2.3` `canonical_module_signature` marker + width sentinel.)*
4. A repo-owned matrix gate proves parameterized designs
   downstream-clean. *(met: `anvil-tool-matrix-phase5-p1/tool_matrix_report.json`
   — 213 scenarios, 852 designs, `coverage_gaps = []`,
   `saw_width_parameterized_design = true`, Verilator 852/0,
   Yosys-without-abc 852/0, Yosys-with-abc 852/0.)*

Scope note: parameter-aware *child selection* and *parameter-driven
parent generation* (a parent choosing children/structure as a function
of a parameter) are open-ended capability-deepening with no finite
completion point — they are **not** a Phase 5 blocker (same
deliberate, evidence-backed scope-cut doctrine used to close Phase 4).
No mode/strategy retired; default-off keeps every prior artifact
byte-identical; further breadth, if pursued, lands as optional
post-Phase-5 `rN`/task-tree work without reopening the phase. Closing
artifact: `anvil-tool-matrix-phase5-p1/tool_matrix_report.json`.

`CAPABILITY-BREADTH-EXPANSION.7h.1` adds an opt-in `$bits` query
that sizes a forwarding declaration from the elaborated output type.
The same expression sizes both members of an enabled packed union.

`CAPABILITY-BREADTH-EXPANSION.7h.2` adds combinational bit queries on
ordinary cones. The count result has enough bits for every possible
operand value, and the one-hot predicates return one bit.
`.7h.3` gates the retained source and metrics for all five system
functions through Verilator, both Yosys plans and Icarus.

`CAPABILITY-BREADTH-EXPANSION.7i.1` adds local preprocessor macros for
DUT output assignments. `.7i.2` adds compilation directive blocks to
generated module definitions. `.7i.3` adds a synthesis keep attribute
on a retained gate declaration. `.7i.4` packages a portable output
assignment header. `.7i.5` gates the retained preprocessor forms,
companion headers, and synthesis attributes through the installed tools.
`.9` carries the assignment header into diagnostic artifact bundles and
regenerates the bundled DUT through normal directory output.

`CAPABILITY-BREADTH-EXPANSION.7j.1` adds logic and untyped width
parameters to the existing DUT parameterization. Child overrides and
interface widths follow the original parameter environment.
`.7j.2` adds unbased zero and one initializers to the generated
one-bit output selectors.
`.7j.3` uses package-qualified integer width constants in concrete
guarded power table entry counts.
`.7j.4` checks the parameter declarations, selectors and qualified width
constants through the focused parameter and package gate.
`.7k.1` adds the three procedural if qualifiers to full, disjoint
case-mux chains. `.7k.2` gates both chain forms through Verilator and
Yosys and checks the unqualified control in Icarus.
`.8` completed the pinned CI-equivalent checks and all 15 downstream
family gates through `.7k`. `.10` preserves four-state CasezMux selection
with a first-match decoder followed by the procedural data selection chain.
`.11` restricts direct `unique casez` to provably disjoint matching over
the selector's four-state domain.
`.12` preserves the inline two-input mux's value for all four selector states
when it is rendered as a procedural conditional.
`.13` emits muxes with three literal operands inline and counts only the
procedural mux blocks actually emitted.
`.7l.1` exposes binary spelling for sized IR integer constants through the
typed configuration. The paired experiment verified 100 generated DUTs
through synthesis and four-state simulation with the same widths and values
in both forms.
`.6e` verifies the construct inventory's emitted column against selected
DUT sources and preserves the historical census replay.

## Phase 5b — Synthesizable aggregates (done)

**Status:** done as of 2026-05-18 (exit criteria met and banked at
`anvil-tool-matrix-phase5b-p1`). Scheduled alongside Phase 5; order was
not fixed. **The phase label is unchanged; its owning tree is not.**
`PHASE-5B-AGGREGATES` was reopened `done` → `active` on `2026-08-14` for
`.3`, a defect found in what the phase shipped —
`aggregate_prob` / `aggregate_array_prob` are inert in the default
single-module lane (0 of 12 seeds emit, 0 of 12 even roll), measured at
[`CAPABILITY-BREADTH-EXPANSION.5a`](docs/tasks/CAPABILITY-BREADTH-EXPANSION.md).
A defect found in a delivered surface three months later is a new leaf,
not a re-litigation of the exit criteria.

The sub-paths have different costs and benefits (full analysis in
`book/src/ir.md` "Future extensions / Synthesizable aggregates"):

- **Packed struct / union / array** — emitter-layer change only; IR
  stays flat. Low cost. Primary value: parser / elaboration coverage
  in downstream tools. Can land independently of Phase 4.
- **Unpacked arrays** — the memory-inference pattern. Covered by
  Phase 6 below.
- **Unpacked struct / union for datapath** — deprioritised because these
  forms are mostly non-synthesizable in the intended datapath use.
- **Enums** — `CAPABILITY-BREADTH-EXPANSION.7g` covers typed declarations
  and assignments. Tool probes found a distinct type-checking path when
  assigning a ternary expression to an enum variable.
- **Two-state bit outputs** — `CAPABILITY-BREADTH-EXPANSION.7g.3` adds
  opt-in `bit` declarations for ordinary outputs, with X/Z conversion at
  each selected output port and independent binary-input agreement checks.
- **Native integer outputs** — `CAPABILITY-BREADTH-EXPANSION.7g.4` adds
  five fixed-width integer declarations for matching ordinary outputs.
  The emitter preserves unsigned port arithmetic and reports each actual type.
- **Direct packed-array ports** — `CAPABILITY-BREADTH-EXPANSION.7g.5`
  can put both packed ranges directly on the existing aggregate port,
  preserving the bit order and width of its typedef form.
- **Packed output unions** — `CAPABILITY-BREADTH-EXPANSION.7g.6`
  uses a single writer and two equal-width member views on each
  selected DUT output drive.
- **Data type acceptance gate** — `CAPABILITY-BREADTH-EXPANSION.7g.7`
  checks the emitted declaration counts and all four acceptance columns
  for nine ordinary DUT scenarios.

**Exit criteria (met):**

1. **Packed-aggregate emission as a flat-IR projection, valid by
   construction.** Architecture (P): an additive `Default`-able
   `Module.aggregate_layout` annotation consulted only by the emitter;
   construction, validators, CSE keys and `canonical_module_signature`
   are all untouched. A packed `struct` is LRM-defined bit-equivalent
   to the concatenation of its members, so the boundary-alias
   projection (`typedef struct packed` + one aggregate port/side +
   alias wires/assigns) is a semantically-empty regrouping. Opt-in
   `Config::aggregate_prob` (serde-default `0.0`); default-off is
   byte-identical for fixed seeds across all `ConstructionStrategy`
   values (`PHASE-5B-AGGREGATES.2.1`).
2. **Not inert; sound identity.** Organic existence proven — with
   default port ranges the projection fires on ~85 % of organic
   single-module designs, so no rules-first pivot was needed (unlike
   Phase 5 width-homogeneity). The annotation is deliberately **not**
   hashed into module identity: a module and its aggregate-projected
   twin share one `canonical_module_signature` and dedup-collapse
   (`PHASE-5B-AGGREGATES.2.2`).
3. **Repr matrix gate, verified downstream-clean.** The repo-owned
   `Phase4Hierarchy` gate, now including the `phase5b_packed_aggregate`
   scenario, ran to completion (background, exit 0) and the banked
   artifact `anvil-tool-matrix-phase5b-p1/tool_matrix_report.json`
   was verified CLEAN: **216 scenarios / 864 designs**,
   `coverage_gaps = []`, **Verilator 864/0**, **Yosys without-abc
   864/0**, **Yosys with-abc 864/0**, `saw_packed_aggregate_design =
   true`; Phase 5 (`saw_width_parameterized_design`) and Phase 4
   (`saw_recursive_hierarchy_module_dedup_active`) regressions stay
   clean (`PHASE-5B-AGGREGATES.2.3` scenario/metrics/gap,
   `PHASE-5B-AGGREGATES.2.4` verify + promote).

**Scope note (not blockers; no mode retired):** the `.2.1` scaffold is
deliberately scoped to `AggregateKind::StructPacked` only
(`UnionPacked`/`ArrayPacked` need a same-width group), to
**non-instantiated** modules (parent-side aggregate connections are
deferred so hierarchy child connections stay byte-identical), and
skips Phase 5 `param_env` modules (the param/aggregate cross-product
is deferred). These are open-ended capability deepenings recorded in
the tree's Decisions; they are explicitly **not** Phase 5b blockers
and land as optional post-Phase-5b sub-slices without reopening the
phase. Unpacked arrays remain Phase 6; unpacked datapath/enums stay
deprioritised. The `ArrayPacked` sub-slice is now task-tree-owned and
in progress under
[`AGGREGATE-ARRAY-PACKING`](docs/tasks/AGGREGATE-ARRAY-PACKING.md)
(default-off `aggregate_array_prob`; does not reopen Phase 5b);
`UnionPacked` stays deferred because a union aliases distinct ports and
is not a faithful projection.

## Phase 6 — Advanced motifs (done)

- Memories (single-port, dual-port, with inferrable patterns only).
  **Memory motif delivered (2026-05-18, `PHASE-6-ADVANCED-MOTIFS.2`
  container done).** A first-class `Memory` block (additive
  `Default`-empty `Module.memories`) + an opaque `Node::MemRead`
  leaf (sibling to `FlopQ`, never CSE'd; load-bearing `compact.rs`
  reachability) renders the empirically-validated synchronous
  write / registered read template Yosys infers as `$mem_v2`,
  behind the opt-in `Config::memory_prob` (serde-default `0.0` →
  byte-identical). Verified downstream-clean against the real
  repo-owned `Phase4Hierarchy` gate — closing artifact
  `anvil-tool-matrix-phase6-p1`: **219 scenarios / 876
  designs, `coverage_gaps = []`, 876/0 Verilator + both Yosys
  (`without_abc`/`with_abc`), `saw_inferrable_memory_design =
  true`**, with Phase 4/5/5b regressions still proven in the same
  banked artifact (`saw_width_parameterized_design`,
  `saw_packed_aggregate_design`,
  `saw_recursive_hierarchy_module_dedup_active` = true).
  `SinglePort` + `SimpleDualPort` only; `param_env`-skipped /
  non-instantiated library leaves are the scaffold scope (recorded,
  not blockers). Memory delivery **advances** Phase 6; it does not
  close it.
- FSMs with explicitly generated state encodings. **FSM motif
  delivered (2026-05-20, `PHASE-6-ADVANCED-MOTIFS.3` container done
  → tree CLOSED).** A first-class `Fsm` block (additive
  `Default`-empty `Module.fsms`) + an opaque `Node::FsmOut` leaf
  (sibling to `FlopQ`/`MemRead`, never CSE'd; identical
  `compact.rs` reachability obligation as `MemRead`) +
  encoding-derived `localparam` state constants + async-reset
  state register + `always_comb` next-state / Moore-output `case`s
  on the shared `clk`/`rst_n`, behind the opt-in `Config::fsm_prob`
  (serde-default `0.0` → byte-identical). Verified downstream-clean
  against the real repo-owned `Phase4Hierarchy` gate — closing
  artifact `anvil-tool-matrix-phase6-fsm-p1`: **222 scenarios
  / 888 designs, `coverage_gaps = []`, 888/0 Verilator + both
  Yosys (`without_abc`/`with_abc`), `saw_fsm_design = true` and
  `saw_inferrable_memory_design = true`**, with Phase 4/5/5b
  regressions still proven in the same banked artifact
  (`saw_width_parameterized_design`,
  `saw_packed_aggregate_design`,
  `saw_recursive_hierarchy_module_dedup_active` = true). All three
  generated encodings (binary / one-hot / gray) are emitted by
  rule; Moore-output only (Mealy is a recorded post-`.3`
  extension, not a Phase-6 blocker).
- Optional post-delivery work adds width-preserving combinational expressions
  around standalone memories and FSMs. The default-off
  `stateful_cone_prob` control works for all memory forms and both Moore
  and Mealy FSMs. The combined verification passed 27 paired simulations,
  both synthesis plans, CLI and MCP replay, and the full pinned local
  suite. The [capability breadth record](docs/tasks/CAPABILITY-BREADTH-EXPANSION.md)
  documents the covered combinations.
- Multi-clock with CDC-safe handshakes — optional, expensive. Until
  this lands, every module remains fully synchronous to a single clock.
- These motifs are not just feature-count work; they are a major part of
  the legal interaction richness needed for ANVIL to help find
  downstream tool bugs without sacrificing downstream-acceptance quality.

**Exit criteria (met):** Phase 6 closes when both substantive
sub-objectives — the inferrable-memory motif **and** the
generated-encoding FSM motif — are verified delivered against the
banked `Phase4Hierarchy` gate (`coverage_gaps = []`, all-pass
Verilator + both Yosys, the corresponding `saw_*_design` facts
true, P4/P5/P5b regressions clean in the same artifact). Both
are met: the memory motif against
`anvil-tool-matrix-phase6-p1` (219/876, 2026-05-18) and the
FSM motif against `anvil-tool-matrix-phase6-fsm-p1` (222/888,
2026-05-20). r87 no-aspirational-claims: the verified reports
precede this promotion. Multi-clock CDC is the
explicitly-optional, separately-prioritised deferral and was
**not** a Phase 6 closure blocker; it remains a future,
separately-prioritised item (every module stays fully synchronous
to a single clock until/unless that lane is taken up).

## Phase 7 — Oracle-backed micro-design artifacts (done)

- A new artifact family for **small, self-contained `.sv` files
  with known expected facts** rather than broad cone complexity.
  **Delivered (2026-05-20, `PHASE-7-ORACLE-MICRODESIGN` tree
  CLOSED.)**
- Initial target landed (`rtl_const_expr`-style corpora):
  - parameter / localparam dependency chains;
  - widths and ranges derived from expressions (`[DEPTH-1:0]`, etc.);
  - generate conditions and loop bounds driven by expressions;
  - package-qualified constant use;
  - precedence-sensitive arithmetic / shift / comparison / equality /
    bitwise / logical / ternary expressions.
- Typical artifact size: one module, or a tiny cluster of modules when
  the pressure point needs local hierarchy.
- Every emitted file gets an **expected-facts manifest** capturing
  parameter values, resolved ranges, generate decisions, and other
  obviously-checkable elaboration facts. The generator IS the
  oracle: every const-expr/parameter value is resolved at
  construction time (one `ChaCha8` stream per seed) and the same
  resolved value is shipped in the manifest + held symbolic in the
  emitted `.sv` (the gap is exactly what front-end elaboration is
  supposed to close). A separate top-level module `src/microdesign/`
  carries the IR + evaluator + emitters; the DUT lane stays
  byte-identical by construction (default-off; never invoked from
  the DUT generate path).

**Exit criteria (met):** Phase 7 closes when a parity gate against
a real downstream consumer reports exact agreement on the
tool-supported fact categories across a reproducible corpus, with
a verified-clean banked artifact (r87 no-aspirational-claims). The
gate is the repo-owned `parity_against_real_yosys_write_json`
`#[ignore]` test in `tests/microdesign_parity.rs`; the cargo-
portable comparator core (`ToolReport`/`Divergence` ×
17 variants/`compare_manifest_to_tool_report_in_scope`) +
`FactCategory`+`ParityScope` live in `src/microdesign/`. Closing
artifact `anvil-microdesign-parity-phase7-yosys-p1/` (15
files: 5 × {`mc_<seed>.sv`, `mc_<seed>.json`, `mc_<seed>.yosys.json`}
for the reproducibility seeds `{0, 1, 7, 42, 12345}`): `cargo
test --test microdesign_parity -- --ignored
parity_against_real_yosys_write_json --nocapture` against yosys
0.64 exits 0 with "parity gate clean across 5 seeds" and zero
retained counterexamples. Per-seed fact agreement verified
including the previously-divergent seed 7 (P4 = -1; both sides
report `widths.sig.bits = 8` post-`.2c.2b.1`'s
non-negative-modulo-idiom fix) and both generate branches
(seed 12345 takes `g_else`, the others take `g_taken`).

**Scope caveat (explicit):** yosys 0.64 `write_json` exposes 4 of
the 7 manifest fact categories — Seed/Top/Params/Widths/Generate.
Localparams and package-qualified constants are folded by the
elaborator and not name-introspectable from `write_json` alone;
the parity comparator scopes accordingly. Richer-AST coverage via a
future microdesign-specific AST extractor would surface the
folded categories and is a recorded post-Phase-7 follow-up that
**does NOT** retract Phase 7 closure — ANVIL's by-construction
oracle already covers all 7 categories in the manifest; the parity
gate exercises whatever the tool reports.

**Notable surfacing during closure:** the very first real-tool
run of the parity gate found an ANVIL-self-consistency bug in the
`width_expr` emitter (oracle used `rem_euclid`, SV used `%`;
diverged for negative `last.value`). This is exactly what `.1`
designed the gate to do — surface oracle/downstream semantic
disagreement at the fact-by-fact level, not a single "tool exit
non-zero" bit. The bug was fixed in `.2c.2b.1`, re-run was clean,
ROADMAP promotion strictly followed the verified artifact.

## Phase 8 — Frontend/elaboration accept corpora (done)

- A source-level artifact family for **compact elaboratable
  hierarchies** rather than only the current circuit-IR leaf
  modules. **Delivered (2026-05-20, `PHASE-8-FRONTEND-ACCEPT`
  tree CLOSED.)**
- Initial surfaces landed (the minimum-viable set sufficient to
  stress every elaboration axis the parity gate checks):
  - ANSI parameter lists with default expressions kept symbolic
    in the emit;
  - parameter / localparam chains (top-level parameters; body
    localparams chained over earlier names);
  - module instantiation with **named** parameter-override
    bindings (ordered bindings are a recorded extension, not a
    closure blocker — named is the modern SV style downstream
    tools document best);
  - package-qualified constant use (`acc_<seed>_pkg::K`);
  - `generate if / else` over a parameter predicate.
- Source-level **AST IR** (`SourceUnit` → `Package` → `Module` →
  `ModuleItem`) in `src/frontend/` — a separate generator path
  that never touches the DUT lane (default-off byte-identical,
  per the same rules-first construction-time-evaluator pattern
  Phase 7 established). Cross-tree reuse of Phase 7's `ConstExpr`
  / `eval` / `expr_to_sv` at the expression layer keeps the
  full-factorization doctrine satisfied — Phase 7's hard-won
  non-negative-modulo-idiom fix (the `.2c.2b.1` semantic
  alignment) carries forward for free, which is exactly why
  Phase 8's parity gate came back clean on the first try.
- An **elaborated-facts manifest** carries every fact yosys (or
  any richer-AST tool) needs to verify: per-package localparams,
  top parameter / localparam values + symbolic expressions, the
  full instance tree (`inst_name` → `child_module` → per-binding
  resolved values), and per-label generate-branch decisions.
  `BTreeMap` ordering ⇒ byte-stable JSON.

**Exit criteria (met):** Phase 8 closes when a parity gate
against a real downstream elaborator reports exact agreement on
the tool-supported fact categories across a reproducible corpus,
with a verified-clean banked artifact (r87 no-aspirational-
claims). The gate is the repo-owned
`parity_against_real_yosys_hierarchy_write_json` `#[ignore]` test
in `tests/frontend_parity.rs`; the cargo-portable comparator core
(`ToolReport`/`InstanceToolReport`/`Divergence` × 23 variants
including the hierarchy-aware `Instance*` additions /
`FactCategory` / `ParityScope` /
`compare_manifest_to_tool_report_in_scope`) lives in
`src/frontend/`. Closing artifact
`anvil-frontend-parity-phase8-yosys-p1/` (15 files: 5 ×
`{acc_<seed>.sv, acc_<seed>.json, acc_<seed>.yosys.json}` for
the reproducibility seeds `{0, 1, 7, 42, 12345}`): `cargo test
--test frontend_parity -- --ignored
parity_against_real_yosys_hierarchy_write_json` against yosys
0.64 exits 0 with "parity gate clean across 5 seeds" and zero
retained counterexamples. Per-seed fact agreement verified
including both generate branches (seed 12345 takes `g_else`, the
others take `g_taken`) and the load-bearing hierarchy-aware
Phase-8 axis (every seed has 2 instances × 4 per-instance
per-binding values matched against yosys's `.cells[<inst>].parameters`).

**Scope caveat (explicit):** yosys 0.64's `hierarchy + write_json`
exposes 5 of the 7 manifest fact categories — Seed / Top /
TopParams / Instances / GenerateBranches. Top localparams and
package-qualified constants are folded by yosys's elaborator and
not name-introspectable from `write_json` alone; the parity
comparator scopes accordingly via `yosys_hierarchy_scope`.
`SIGNOFF-SURFACE-EXPANSION.2` adds the richer optional Verilator
JSON-AST gate
`tests/frontend_parity.rs::parity_against_real_verilator_json_frontend_ast`
for local Verilator builds that support `--json-only`. It parses
Verilator's specialized child modules and direct package/top
parameter declarations, enforces `ParityScope::all()` across all 7
Phase-8 categories, and is verified clean across the 5 reproducibility
seeds with artifacts in
`target/tmp/frontend-parity-signoff-verilator-json`. `slang` remains
optional and was not present in the local tool environment.

**Notable during closure:** Phase 8's parity gate came back
clean on the **first** real-tool run, **without** needing a
fix-and-retry slice (contrast with Phase 7's `.2c.2b.1`
`width_expr` non-negative-modulo-idiom fix). The reason is
exactly the cross-tree reuse the full-factorization doctrine
asks for: Phase 8's emit composes Phase 7's `expr_to_sv`, so
Phase 7's hard-won expression-layer fix carries forward at zero
incremental cost. An empirical-probe-driven discovery during
`.2c.2`'s split — that yosys's `proc; opt` collapses
empty-bodied child instances out of `.cells` — was the only
Phase-8-specific tool-capability dependency surfaced, and was
folded into `.2c.2a`'s yosys invocation (omit `proc; opt`).

## Phase 9 — Multi-artifact ANVIL umbrella (done)

- An **artifact-family selector** so one tool drives all of the
  valid-by-construction synthesizable families without overloading
  one generator path with contradictory promises. **Delivered
  (2026-05-20, `PHASE-9-MULTI-ARTIFACT-UMBRELLA` tree CLOSED.)**
- Unified reproducibility, manifests, seed handling, knob plumbing,
  corpus output layout, and downstream-check shape across the three
  delivered artifact lanes — via the `pub trait ArtifactLane`
  in `src/umbrella/` (`name`/`validate_knobs`/`generate(seed)`/
  `check_plan`) + the `LaneArtifact{lane, seed, sv,
  manifest: Option<String>}` carrier + the `CheckPlan` enum
  (`SynthAccept` for L1; `ParityVsManifest` for L2/L3).
- Preserves the doctrinal lane separation by design (explicit
  anti-goal recorded in `.1`'s `DEVELOPMENT_NOTES` entry: never
  collapse the three lanes' rules-first generators into one
  "random SV generator"; only their plumbing unifies):
  - L1 **synthesizable DUT RTL lane** — `DutLane` wrapping
    `src/gen/` (Phases 1–6);
  - L2 **oracle-backed micro-design lane** — `MicrodesignLane`
    wrapping `src/microdesign/` (Phase 7);
  - L3 **frontend/elaboration accept lane** — `FrontendLane`
    wrapping `src/frontend/` (Phase 8);
  - future synthesizable lanes plug in by implementing the same
    `ArtifactLane` trait.
- A top-level **`--artifact <lane>` CLI flag** on the `anvil`
  binary (default `dut`) dispatches via `Box<dyn ArtifactLane>`.
  `--artifact dut` falls through to the historical code path
  UNCHANGED (early-return guard at the top of `fn main`); the
  load-bearing **byte-identical default-`dut` contract**
  (`BOOK-EXAMPLES-RUNNABLE` + every CI gate) is preserved by
  construction + verified by
  `tests/book_examples::every_runnable_book_bash_block_succeeds`.

**Exit criteria (met):** ANVIL can honestly present itself as the
go-to tool for pseudo-random HDL artifact generation, with
explicit mode/lane selection instead of one blurred notion of
"random SV files". Closure evidence:

- The `ArtifactLane` trait + all 3 lane impls landed in
  `src/umbrella/` (`PHASE-9-MULTI-ARTIFACT-UMBRELLA.2a`/`.2b`);
- 8 cargo-portable umbrella proofs incl. per-lane byte-identical
  regression (L1/L2/L3) + cross-lane heterogeneous dispatch
  through `Box<dyn ArtifactLane>`;
- `--artifact <lane>` CLI flag landed in `src/main.rs`
  (`.2c`) with the byte-identical default-`dut` early-return;
- `cargo test --test book_examples` ran clean — 3/3 in 80s —
  proving every runnable book bash block still exits 0
  byte-identically through the new code path (load-bearing vs
  `BOOK-EXAMPLES-RUNNABLE`);
- Full `cargo test` green throughout: lib **244**, pipeline 121,
  snapshots 6, microdesign_parity 15+1, frontend_parity 12+2,
  bin tests 5+29+3, doc-tests unchanged.

**Notable during closure:** the cross-lane heterogeneous dispatch
proof (`cross_lane_dispatch_through_dyn_artifact_lane` in `.2b`)
landed BEFORE `.2c`'s CLI work — meaning the CLI dispatch via
`Box<dyn ArtifactLane>` was correct-by-construction the moment it
compiled, because the trait + dispatch contract had already been
proven cargo-portably. The book/CI byte-identical verification
came back clean on the first run, validating the
default-`dut`-early-return-guard architecture.

## All 9 numbered roadmap phases delivered

With Phase 9 closed, every numbered roadmap phase from 0 through
9 is now delivered:

- Phase 0 — initialization (done historically).
- Phase 1 — Single-module MVP (done).
- Phase 2 — Signal sharing / DAG cones (done).
- Phase 3 — Structured combinational ops (done).
- Phase 4 — Hierarchy (done 2026-05-16; closing artifact r87).
- Phase 5 — Width parameterization (done 2026-05-17;
  `anvil-tool-matrix-phase5-p1`).
- Phase 5b — Synthesizable aggregates (done 2026-05-18;
  `anvil-tool-matrix-phase5b-p1`).
- Phase 6 — Advanced motifs: memories + FSMs (done 2026-05-20;
  `anvil-tool-matrix-phase6-p1` + `-phase6-fsm-p1`).
- Phase 7 — Oracle-backed micro-design artifacts (done
  2026-05-20; `anvil-microdesign-parity-phase7-yosys-p1/`).
- Phase 8 — Frontend/elaboration accept corpora (done
  2026-05-20; `anvil-frontend-parity-phase8-yosys-p1/`).
- Phase 9 — Multi-artifact ANVIL umbrella (done 2026-05-20).

Five post-phase follow-up trees are tracked in `docs/TASK_TREE.md` as
of `2026-06-05`, and all five are now exhausted to their current
proof/tool boundaries:

- `COMBINATIONAL-SEMANTIC-IDENTITY` is closed for the current broader
  same-endpoint combinational semantic identity frontier beyond the
  bounded gate-to-gate merge.
- `SEQUENTIAL-COINDUCTIVE-IDENTITY` is closed for the current bounded
  proof model: flop identity now includes clock/reset domain, exact
  reset-defined self-hold flops can merge, deterministic FSM exact-table
  sharing remains covered, and broader coinduction is blocked until a
  transition-relation proof and/or extra IR domain facts exist.
- `MEMORY-STATE-IDENTITY` is closed for the current memory-inference
  lane: reset-less memories remain state-by-instance, and the
  reset-defined-memory merge candidate is blocked because the reset-all
  array probe is not warning-clean `$mem_v2` memory inference in Yosys.
- `HIERARCHY-SEMANTIC-IDENTITY` is closed after landing the first two bounded
  semantic module-identity classes: opt-in pure-combinational leaf
  modules and bounded pure-combinational wrappers with recursively
  proven children can merge beyond canonical structural signatures when
  `(PortId, width)` interfaces and small truth-table proofs match.
  Unsupported stateful, memory/FSM, parameterized, aggregate, oversized,
  and unsafe hierarchy-cycle classes are explicitly recorded as deferred
  proof boundaries.
- `SIGNOFF-SURFACE-EXPANSION` is closed for the current richer CDC,
  AST/source extractor, simulator/tool parity, and resource-aware
  signoff sweep frontier.
  `.1` landed the next CDC primitive: configurable N-flop 1-bit
  synchronizer chains via `cdc_synchronizer_stages`, with default
  2-stage behavior preserved and general CDC fabrics still deferred.
  `.2` landed the optional Verilator JSON-AST frontend parity gate,
  which checks all 7 Phase-8 manifest categories when local Verilator
  supports `--json-only`; `slang` was absent locally and is not
  required. `.3` landed the optional Icarus Verilog compile/elaboration
  matrix column and the static structured-gate lowering needed for
  warning-clean Icarus acceptance. `.4` records that there is no
  remaining frontier inside this tree: broader CDC fabrics, proprietary
  or absent tools, larger RAM-sensitive full-suite sweeps, and new
  artifact-family stress surfaces require future task-tree leaves.

The previously separate quality/capability follow-ups are closed:
`DIFFERENTIAL-SIMULATION` landed its cross-simulator semantic-agreement
lane on `2026-05-24`, and `MULTI-CLOCK-CDC` landed the opt-in
multi-clock/2-flop-synchronizer lane on `2026-05-24`.

## Post-phase capability lanes (owner-directed, 2026-06-15)

After the `AGENT-INTROSPECTION-MCP` tree closed (`2026-06-15`), the
project reached full task-tree exhaustion: every numbered phase and
every post-phase tree was `done`. The owner then authorized three new
post-phase capability lanes ("do these in any order"), now registered as
task trees via `CAPABILITY-LANE-OWNERSHIP.1` and tracked in
`docs/TASK_TREE.md`. None reopens a closed phase; each is open-ended
capability-deepening that lands as task-tree leaves. Agent-chosen
execution order is `2 → 3 → 1`:

- `AGENT-MCP-EXPANSION` (`done` — closed `2026-06-15`) — broadened the
  read-mostly agent/MCP interface (coverage-gap MCP tool, non-DUT lanes
  over MCP, optional HTTP transport); every lane invariant from decision
  `0004` preserved, default `--artifact dut` byte-identical.
- `SIGNOFF-AUTOMATION-EXPANSION` (`active`) — broaden downstream
  signoff automation (richer adversarial knob sweeps, additional
  simulator/frontend acceptance columns, new valid-by-construction
  artifact families), warning-as-failure preserved. `.1` (decision
  `0006`) + `.2` **delivered** the first richer-knob-sweep increment
  (`tool_matrix --signoff-knob-sweep-gate` + the four `saw_*` coverage
  facts, banked clean `anvil-signoff-knob-sweep-r1`). The arithmetic
  checks covered the bounds that support cleanup. The 128-bit wrap
  repair preserves two shifted outputs, and the XOR bound removes two
  proven-zero shifts in the historical profile corpus. On the three
  default seeds in the constant gate census, replay identified two
  cleanup gaps. Literal propagation now follows equal-literal mux
  folding, and bounded cleanup uses the required bits of sliced
  primary inputs. The shared OR bound stays conservative after the
  200-seed comparison. The directed indexed-window test verifies the
  exempt synthesis hint in both Yosys plans. The lane has no current
  frontier.
- `IDENTITY-DEEPENING` (`active`) — advance steering gap 2
  (NodeId-as-identity): bounded hierarchical/module semantic identity
  beyond canonical structural signatures and broader bounded sequential
  equivalence, proof discipline and budgets unchanged. `.1` chose the
  first extension (decision `0007`); `.2` (`= .2a` design + `.2b` impl)
  **delivered** the opt-in bounded **bisimulation flop merge**
  (`merge_bisimilar_flops`); `.3` (`.3b.2b`, decision `0008`)
  **delivered** the opt-in cross-module **whole-module sequential
  equivalence** dedup (`hierarchy_sequential_module_dedup`, introspection
  schema `1.4`) — all default-off / byte-identical, banked
  downstream-clean across Verilator + both Yosys + Icarus. The lane stays
  `active` with no current frontier (deeper memory/FSM/wrapper/retimed
  module-equivalence boundaries are named future leaves).

## Owner-directed usability + capability lanes (2026-06-17)

On `2026-06-17` the owner directed seven new lanes — six "make ANVIL more
usable" lanes and one capability-breadth lane — and a binding cross-cutting
**API-first mandate**. All are registered as task trees (before any
implementation) via `USABILITY-LANE-OWNERSHIP.1`, tracked in
`docs/TASK_TREE.md`. None reopens a closed phase; each is open-ended
capability/usability work that lands as task-tree leaves, design-first.

**The API-first mandate** — decision
[`0017`](docs/decisions/0017-api-first-everything-mcp-accessible.md): every
meaningful ANVIL feature must be fully **MCP-accessible, controllable, steerable,
and queryable**; deep semantic introspection is first-class. It is a standing
**API-completeness gate** on every lane (a feature is not `done` until its
controls are MCP-settable, its actions MCP-invocable, and its queryable facts
exposed SCHEMA-DERIVED via `--introspect`/`analyze`). The `SCHEMA-DERIVED` /
structure-first / no-shadow-simulator ceiling (decision `0004`, steering gap 4)
is unchanged. `SEMANTIC-INTROSPECTION-EXPANSION` + `AGENT-MCP-EXPANSION` are the
cross-cutting homes for this deepening.

[`MCP-COMPLETENESS.3`](docs/tasks/MCP-COMPLETENESS.md) verifies the shipped
action surface. MCP can generate seeded batches, preview matrix plans and run
bounded matrix validation. The live census maps every CLI entry to an MCP
route or a recorded reason for local operation. Artifact discovery advertises
the URI templates for cached artifacts. `MCP-COMPLETENESS.9` closed the tree
after the pinned Rust and mdBook gates and the final live release checks passed.

[`AGENT-APP-INTEGRATION`](docs/tasks/AGENT-APP-INTEGRATION.md) carries the next
work on host packaging and installation trials. The book records the current
[MCP host requirements](book/src/agent-mcp.md#mcp-host-requirements), the
[private Claude Code marketplace](book/src/agent-mcp.md#install-from-a-private-claude-code-marketplace),
[local Kimi Code registration](book/src/agent-mcp.md#set-up-kimi-code),
and [local Codex registration](book/src/agent-mcp.md#set-up-codex-and-chatgpt-desktop).
The [installation guide](book/src/getting-started.md#install) covers
unreleased source builds, tagged packages, and optional validators.
The [MCP validation report](book/src/api-tools.md#validate) keeps a bounded
diagnostic for ordinary downstream failures after sandbox cleanup.
[Decision 0144](docs/decisions/0144-propose-a-private-rtl-generation-preview.md)
defines a private generation preview and the checks before staging.
The [local preview](book/src/agent-mcp.md#try-the-generation-preview-locally)
exercises the restricted tools and artifact cache before a private host trial.
The [host regression check](book/src/agent-mcp.md#repeat-the-host-checks)
replays the installed local clients independently of any hosted account.
The December 6 local milestone passed the full pinned Rust and mdBook
gates and the three installed-client trials. Desktop UI and hosted
connections remain open. Validator diagnostics are retained when a child
keeps an output pipe open. macOS timeout and cancellation clean up
descendants when the system process-listing service is unavailable.
Both launcher repairs passed the post-repair pinned verification and live
local client replay. Hosted and directory work stays deferred.

The seven lanes (north-star-ordered). Lanes 1, 2, and 6 are
**delivered** (trees closed: lanes 1+2 `2026-06-17`, lane 6
`2026-06-22`); lanes 3, 4, 5, and 7 have each shipped substantial
increments and stay `active`. Lane 2 (`ACCEPTANCE-DIVERGENCE-HUNTING`,
decision `0019`) shipped end-to-end — `.2a` (the shared
`downstream::tool_verdict` accept/warn/reject classifier extract), `.2b` (the
`src/divergence/` library core: `divergence::run` + the report types, reusing
`validate` + the shared classifier), `.2c.1` (the `hunt::run` fold:
`HuntRequest.divergence` → an `acceptance_divergence` finding via the extracted
`classify_report`), and `.2c.2` (the `tool_matrix --divergence` column reusing
`classify_report` over the tools the matrix already ran + the opportunistic
`saw_acceptance_divergence` fact — closing `.2c`), `.2d` (the controlled MCP
`divergence` tool + the `hunt` `divergence` axis + the `anvil hunt --divergence`
CLI shim — the decision-`0017` API-completeness surface), and `.2e` (the
tool-version-vs-version axis as a library surface: `DivergenceOptions.tool_specs`
+ `ToolInvocation.version` + `downstream::{ToolSpec, tool_version,
prepare_dut_sandbox, validate_tool_specs}` + `divergence::classify_version_mismatch`,
composing the one hardened orchestration with no forked invocation set), and
`.2f` (the real-tool e2e gate `tests/divergence_e2e.rs` + the
book/USER_GUIDE/README/KM closeout + the version-axis surfacing decision:
`tool_specs` stays **library-only**, not exposed over MCP/CLI — an allow-listed
kind with a caller-supplied binary path is a larger trust surface than the
fixed-binary tools — recorded as future breadth, nothing retired) — **closing the
tree**. The
other five remain `active` with a design-first `.1` ADR frontier:

1. `BUG-HUNT-ORCHESTRATION` — **DONE (`2026-06-17`, tree closed).** A turnkey,
   MCP-driven fuzz → detect → auto-minimize → reproducer-bundle loop composing the
   existing `downstream` (`validate`/`minimize`) + extracted `diff-sim`
   (`run_agreement`) + `introspect` surfaces into one `hunt::run`, surfaced **two
   ways** — the `anvil hunt` CLI subcommand (ANVIL's first) and the controlled
   `hunt` MCP tool (decision `0017`: both thin shims over the same loop). The
   CLI's `--out` bundles each available reproducer and MCP serves those as
   resources. An ANVIL validation failure keeps its diagnostic in the report
   because the generator produced no emitted source.
   Decision [`0018`](docs/decisions/0018-bug-hunt-orchestration-loop.md); tree
   `BUG-HUNT-ORCHESTRATION` (`.1`–`.2e`), default `anvil` build / DUT
   byte-identical.
2. `ACCEPTANCE-DIVERGENCE-HUNTING` — **DONE (`2026-06-17`, tree closed;
   decision [`0019`](docs/decisions/0019-acceptance-divergence-hunting.md)).** A
   "tool A accepts / tool B rejects" (and version-vs-version) divergence finder +
   report, complementing `--diff-sim` (cross-sim trace agreement) with the
   orthogonal *acceptance* axis. Pinned as a **first-class, default-off,
   SCHEMA-DERIVED detector with one shared home** (`src/divergence/`'s
   `divergence::run`, composing the existing `run_verilator`/`run_yosys`/
   `run_iverilog_compile` + a `tool_verdict` accept/warn/reject classifier
   extracted from `hunt::run`) reused by **three surfaces** — a `hunt::run`
   detection axis, a `tool_matrix` column, and a controlled MCP `divergence` tool +
   CLI shim (decision `0017`). Reproducers reuse the hunt bundle / matrix retention;
   `saw_acceptance_divergence` is opportunistic (all-agree is the
   valid-by-construction steady state); version-vs-version is the later increment.
   Pre-split `.2` → `.2a`…`.2f`; **`.2a` done** (the shared
   `downstream::tool_verdict` classifier extract) **+ `.2b` done** (the
   `src/divergence/` library core: `divergence::run` reusing the one
   `downstream::validate` orchestration + the shared classifier) **+ `.2c.1` done**
   (`2026-06-17`, the `hunt::run` fold: `HuntRequest.divergence` → an
   `acceptance_divergence` finding via the extracted `classify_report`, classifying
   the tools `validate` already ran — no minimize, the `cross_sim_mismatch`
   rationale) **+ `.2c.2` done** (`2026-06-17`, the `tool_matrix --divergence`
   column: `ModuleReport`/`DesignReport.divergence` populated by the same
   `classify_report` over the per-unit invocations the matrix already ran — a pure
   projection, no extra spawn and no tool-clean precondition — gated by the shared
   per-axis subset, lighting the opportunistic `saw_acceptance_divergence` fact,
   never a coverage gate; closes `.2c`) **+ `.2d` done** (`2026-06-17`, the
   decision-`0017` API-completeness surface: a controlled MCP `divergence` tool
   (`run_divergence`, a single-`(seed,cfg)` shim over `divergence::run`, caching the
   divergent `run_id` + an audit record) + the `hunt` tool's `divergence` axis arg +
   the `anvil hunt --divergence` CLI shim; +4 MCP proofs, lib 535/0, snapshots 6/6 +
   book_examples, real-tool CLI sanity clean) **+ `.2e` done** (`2026-06-17`, the
   tool-version-vs-version axis as a **library surface** composing the one hardened
   orchestration — no forked invocation set: `downstream::ToolInvocation.version`
   (serde-absent on default paths ⇒ byte-identical reports/checkpoints),
   `tool_version` (best-effort `--version`, axis-only), `ToolSpec {kind
   allow-listed, binary caller-supplied, label}`, the extracted shared
   `DutSandbox`/`prepare_dut_sandbox` (`validate` refactored onto it,
   byte-identical), `validate_tool_specs` (reuses `prepare_dut_sandbox` + the
   vetted `run_*` + `MemGuard`; one relabeled+version-stamped invocation per spec;
   single Yosys mode for the axis) + `divergence::{DivergenceOptions.tool_specs,
   ToolDecision.version, classify_version_mismatch (a distinct relation over the
   same `tool_verdict`, not a second classifier)}`; +8 proofs, lib 543/0, snapshots
   6/6, real-tool `validate`-refactor regression clean; library-only) **+ `.2f`
   done** (`2026-06-17`, the real-tool e2e gate `tests/divergence_e2e.rs` — an
   all-agree real-tool sweep records `diverged=false` across Verilator + both Yosys
   modes and an injected accept/reject pair classifies `accept_reject`, all via the
   public API — plus the book/USER_GUIDE/README/KM closeout and the version-axis
   surfacing decision: `tool_specs` stays library-only, not exposed over MCP/CLI,
   recorded as future breadth). **Tree closed.** Default
   `anvil` build / DUT byte-identical.
3. `DOWNSTREAM-ADAPTER-EXPANSION` — a generic, API-selectable adapter interface +
   new acceptance columns (slang / sv2v / Surelog-UHDM / commercial wrappers).
   **`.1` design ADR done (`2026-06-17`, decision
   [`0020`](docs/decisions/0020-downstream-adapter-interface.md)):** the reach
   becomes pluggable through a **closed, compile-time `Adapter` registry** over the
   one `run_tool` runner + the one `tool_verdict` classifier (the trait carries only
   argv + a warning predicate + an optional SCHEMA-DERIVED `extract_facts` hook;
   built-ins re-expressed byte-identically, `AcceptanceTool` not retired). The
   verdict is unchanged, so every added column is a new comparable verdict in
   `divergence::run` + a new selectable tool in `hunt`/`validate` **for free**.
   First adapter = **`sv2v`** (`.2b`, accept/reject transpile column); second =
   **`slang`** (`.2c`, JSON-AST fact hook) — live probe found `slang`/`sv2v`/
   `surelog` absent, so first cuts ship structural + a friendly no-op + an
   `#[ignore]` real-tool gate. API-completeness (`0017`): selectable via the existing
   `tools` arg, queryable via the existing reports + a new adapter-catalog
   projection; allow-list/sandbox (`0004`) + the `0019.2f` caller-supplied-binary
   library-only boundary preserved. `.2` pre-split → `.2a` (registry refactor +
   catalog) / `.2b` (sv2v) / `.2c` (slang); `.2d+` future. **`.2a` split + `.2a.1`
   done (`2026-06-17`):** `src/downstream/mod.rs` gains the closed `Adapter`
   registry core (`trait Adapter` + `AdapterRunCx`/`AdapterTarget` + 3 built-ins
   delegating verbatim to the existing `run_*` + `static ADAPTER_REGISTRY`/
   `adapters()` + `AcceptanceTool::adapter()`), with `validate` routed through it
   byte-identically (lib 545/0, snapshots 6/6, tool_matrix 75/0). **`.2a.2` done**
   — the `anvil://catalog/adapters` MCP discoverability resource (`{id, binary,
   present, supports_facts}` over `downstream::adapter_catalog()`, decision `0017`).
   **`.2a.3` + `.2b` (sv2v) + `.2c` (slang) all delivered** — the `Adapter`
   registry now carries the `sv2v` SystemVerilog→Verilog-2005 transpile accept
   column (`tool_matrix --sv2v`) and the `slang` elaboration accept column
   (`tool_matrix --slang`; the first **fact-bearing** adapter, with a `--ast-json`
   `slang_facts` hook), both selectable via the `validate`/`hunt`/`divergence`
   `tools` arg + `anvil hunt --tools`; absent on most hosts ⇒ friendly no-op +
   `#[ignore]` real-tool gate. **The `.2` implementation is complete; the tree
   stays `active` with no current frontier** (`surelog`/UHDM + a generic
   commercial-wrapper adapter are open-ended `.2d+` future picks).
   Default-off / DUT byte-identical.
4. `KNOB-ERGONOMICS-AND-PRESETS` — **delivered** (decision
   [`0021`](docs/decisions/0021-knob-ergonomics-presets-and-queryable-catalog.md)):
   16 previously config-file-only knobs promoted to first-class CLI flags + the
   curated 4-preset `--profile` registry (`arithmetic-heavy` / `deep-hierarchy` /
   `structured-emission-max` / `sv2023-upopts`) with `default→config→profile→
   explicit→seed` byte-stable resolution + a SCHEMA-DERIVED queryable knob catalog
   + `anvil://catalog/presets`. The catalog covers the complete config field
   set and supplies the actual CLI flags. The `plan-target` subcommand
   and `plan_target` MCP tool share one config recommendation and measured
   preview for [structural targets](docs/tasks/KNOB-ERGONOMICS-AND-PRESETS.md).
5. `CI-PACKAGING-DISTRIBUTION` — **delivered** (decision
   [`0022`](docs/decisions/0022-ci-packaging-prebuilt-binaries-and-github-action.md)):
   the `v*`-tag release matrix (`.github/workflows/release.yml` — per-platform
   `anvil`+`anvil-mcp` archives + `SHA256SUMS`) + the drop-in composite GitHub
   Action (root `action.yml`) wrapping `anvil hunt` so a downstream-tool
   maintainer adds one `uses:` step and gets red CI + reproducer-bundle artifacts
   on any finding; user-installed tools (no vendoring). CI-infra only ⇒ DUT
   byte-identical. The lane stays `active` with no current frontier.
6. `COVERAGE-STEERED-GENERATION` — the `.1`/`.2` scope **DONE (`2026-06-22`, closed;
   decision [`0023`](docs/decisions/0023-coverage-steered-generation.md)); the tree
   REOPENED `2026-07-30` as `active` with a new `.3` node** (decision
   [`0034`](docs/decisions/0034-one-steering-aware-knob-roll-primitive.md)) on a
   measured defect in the shipped surface: `src/gen/hierarchy.rs` defines **seven roll
   primitives of its own** that record the same `knob_rolls` telemetry as `roll_knob`
   while omitting the steering multiplier, so **6 of the 22 `KnobId`s never reach the
   prior** and the whole documented `hierarchy` steering category is a **silent no-op**
   (a 9× weight leaves the recorded fire counts bit-identical; an 800× category spread
   emits byte-identical SV). This is steering gap 3 in miniature — *"the probability
   knobs must be exercised without hidden bias from whichever implementation path is
   currently easiest"* — and it is why the lane's API-completeness claim (decision
   `0017`) held for 16 of 22 knobs rather than all of them. `.3b` folds every roll onto
   one steering-aware primitive and makes a second primitive a compile error; `.4` then
   takes steering's *width* (the 16 Bernoulli knobs with no `KnobId` at all — the
   recorded decision-`0023` follow-up). The closed `.1`/`.2` scope is not revisited.

   **TREE CLOSED `2026-07-31` at `.6`.** Steering is complete in all three
   dimensions: **reach** (`.3` + `.5` — every `KnobId` is steered at every one of
   its roll sites, and a second prior-skipping primitive is a compile error),
   **width** (`.4` — all **38** knobs that actually roll have a `KnobId`, a
   category and per-roll telemetry; three are excluded *by kind* and say so
   loudly, so decision `0017`'s API-completeness gate now holds for every
   capability that rolls), and **maintainability** (`.6` — the `KnobId` list is
   *derived* from one `knob_ids!` table, so adding the 39th knob is one row and
   there is no second list to forget; `.4b.1`'s `index()` guard retired with the
   list it guarded, taking its documented tail-truncation gap with it). The one
   deferred decision-`0023` follow-up, the **in-generator adaptive schedule**
   (re-deriving steering weights *during* a `--count` run rather than between
   runs), was deferred at `.1` by design, blocks nothing, and would reopen the
   tree as `.7`.

   The delivered `.1`/`.2` scope: construction-time coverage-feedback steering
   (rules-first, never
   generate-then-filter; byte-stable per steering-config) with an API-settable
   target + API-queryable achieved coverage. Delivered as `.2a` (the `roll_knob`
   per-category/per-knob probability-prior **multiplier** — measurable
   distribution shift, no filter, byte-identical when unset), `.2b` (the
   SCHEMA-DERIVED `coverage_readout` in `--introspect` + the MCP `coverage` tool,
   schema `1.12`), `.2c.1` (the `derive_steering_from_coverage` helper + the
   `--steer` CLI shim; target also settable via `Config.steering` over
   MCP/`--config` per decision `0017`), and `.2c.2` (book/USER_GUIDE/KM). Every
   acceptance criterion met; snapshots 6/6 byte-identical throughout. Routing the
   remaining raw `gen_bool` / weighted-choice sites through `roll_knob` is now
   **owned by `.4`**, whose `.4a` design ADR landed `2026-07-30` (decision
   [`0035`](docs/decisions/0035-steering-width-motif-and-emission-knobs.md)): of the
   **41** validated probability knobs, **22** are already steerable and **16** more
   join under two new categories (`motifs`, `emission`), while **3** are excluded by
   kind. That closes the decision-`0017` API-completeness gate for every capability
   that actually rolls, and it makes ANVIL's nine structured-emission surfaces
   measurable per-gate for the first time — the missing input to the
   measure→derive→re-steer loop over the DUT lane's densest artifacts. The
   in-generator adaptive schedule remains an open-ended follow-up (decision `0023`'s
   Rejected alternatives) that lands as an optional new `.N` leaf without reopening
   the closed `.1`/`.2` scope.
7. `CAPABILITY-BREADTH-EXPANSION` — two strands. (`.2`) **Mealy FSM outputs**
   (extending the Phase-6 Moore-only `Fsm`) are **delivered** (decision
   [`0024`](docs/decisions/0024-mealy-fsm-outputs.md)): the default-off
   `fsm_mealy_prob` knob adds a second nested `case (state)` → `case (sel)`
   input-dependent output decode driving the opaque `Node::FsmOut`
   (`num_mealy_fsm_modules`, introspection schema `1.13`, the `phase6_mealy_fsm`
   `tool_matrix` scenario + `saw_mealy_fsm_design` gate); the state register stays
   Moore-clocked. (`.1`) more SV-2017/2023 up-opts (enum/typedef, packed multidim
   arrays, more 2023 constructs continuing the `union soft` pattern) stays a
   **deferred-not-retired** future strand — deferred twice on measurement (the `.2a`
   probe found the named candidates not version-distinctive; the `2026-08-01` probe
   added the structural reason, that post-2012 SV additions are overwhelmingly
   *verification* features a synthesizable generator cannot emit, leaving essentially
   `union soft`). (`.3`) A **third strand** opened `2026-08-01` (decision
   [`0044`](docs/decisions/0044-capability-breadth-unique-priority-case-qualifiers.md))
   for **2012-legal synthesizable breadth** — constructs the emitter does not produce at
   all — deliberately *beside* `.1` rather than a reframing of it, because *"which
   post-2012 construct is distinctive"* and *"which 2012-legal construct is missing"* are
   different questions and `.1` is the only place the repo asks the first. First pick: the
   default-off `unique` / `priority` **case qualifiers** on `CaseMux` / `CasezMux`
   (`unique_case_prob` / `priority_case_prob`, `num_emitted_{unique,priority}_cases` at
   introspection schema `1.27 → 1.28`, a `tool_matrix --case-qualifier-gate` with
   per-qualifier tool plans). A qualifier is an **assertion**, so it is emittable only
   because both asserted properties are free from the emitter — the always-present
   `default:` arm gives FULL and the sequential arm indices give PARALLEL — measured over
   **50,761** emitted `case`/`casez` blocks (100 % both, 0 violations) and runtime-proven
   by `verilator --assert` (zero violations; the negative control fires). `.3` design done;
   **`.4` in progress** — `.4a` (impl design-detail, `2026-08-01`) resolved `0044`'s five Open
   Questions and pinned every impl point; `.4b.1` (`2026-08-01`) shipped **the live surface**
   (the annotation pass + the two default-off knobs + the emitter prefix, in a new `qualifiers`
   steering category), and `.4b.2a` (`2026-08-01`) made it **queryable** —
   `num_emitted_{unique,priority}_cases` at introspection schema `1.27 → 1.28`; and `.4b.2b`
   (`2026-08-01`) shipped the repo-owned **`--case-qualifier-gate`** — 13 scenarios, three
   coverage facts, per-qualifier tool plans — banked clean at `anvil-case-qualifier-gate-r1`
   (52 modules, 359 qualified statements, `coverage_gaps = []`, Verilator + both Yosys 52/0,
   Icarus 28/0 = exactly the non-`unique` modules); and `.4b.3` (`2026-08-01`) shipped the
   **user docs** — the book's *"A different kind of thing: case qualifiers"* section, the
   `knobs.md` case-qualifier section, the `USER_GUIDE` rows, and a KM card — **closing `.4`
   and the whole case-qualifier strand**. The construct is live, queryable, gated and
   documented. (`.5`) An owner-directed **hunt-at-scale** leaf opened `2026-08-14` — *run
   `anvil hunt` at scale and let the findings nominate the work*, the evidence `.1` was
   deferred twice for want of — and split at `.5a` (`2026-08-14`) into `.5a` (the campaign
   harness `scripts/hunt_sweep.py` + the calibration that sized it, **done**), `.5b` (home
   the five findings calibration produced) and `.5c` (the sweep). It produces **findings**,
   not constructs: each is registered in the tree that owns its subject, never here.
   `.7` owns the accepted 2012 synthesizable additions (decision
   [`0134`](docs/decisions/0134-what-makes-a-construct-worth-adding.md)). Its
   flop forms include opt-in synchronous reset, active-high asynchronous
   reset, falling-edge clocks, resetless flops and explicit enables.
   Their retained counts are covered by `--flop-forms-gate`.
   Signed scalar generation is opt-in across all three construction
   strategies. Introspection reports retained signed gates, and
   `--signed-operators-gate` checks all eight forms within each strategy.
   The signed syntax is documented in the
   [construct inventory](book/src/construct-inventory.md). Guarded division,
   remainder and constant powers are available through the authored IR and
   the opt-in `guarded_arithmetic_prob` setting. Schema `1.38` reports retained
   guarded operations, and `--guarded-arithmetic-gate` checks all four forms
   within each strategy. These two gates cover the shipped
   [operator breadth proposal](docs/tasks/CAPABILITY-PROPOSALS.md).
   The book records the bounded proof costs and the emitted syntax. The
   extended memory contracts have an authored reference
   and verified generic inference. Authored asynchronous reads emit through
   the ordered memory IR and account for current addresses in analysis.
   Authored byte-masked writes retain independent lane enables in inference.
   Authored true dual-port memory has two registered reads and two writes
   on the shared clock. Structural dedup preserves distinct child memory
   definitions. `memory_form` selects all three templates through the CLI,
   config and MCP. Schema 1.40 counts retained blocks of each form. All nine
   form/strategy cases pass downstream acceptance and retain the expected
   inferred ports. The syntax inventory and the 256-pattern generated
   simulator reference cover all three forms. DUT output assignments can
   use generate-if or generate-case regions. Generated replication loops
   support inline genvar declarations. Loops and output forms can use
   implicit regions. Validated width overrides can use positional spelling.
   DUT port declarations can use ANSI or non-ANSI spelling. Instance
   connections support implicit named, wildcard and positional
   associations. Compatible child instances can emit as arrays.
   The reusable gate checks array counts and includes a state replay.
   Directory-output errors preserve completed manifest records. A
   directory run can write each design in a single file. Eligible bitwise
   gates can use scalar primitives and have a reusable count and truth-table
   check. No-port modules are next in the
   [capability breadth task tree](docs/tasks/CAPABILITY-BREADTH-EXPANSION.md).

Nothing is retired; the default `anvil` build and `--artifact dut` stay
byte-identical. Recommended first lane: `BUG-HUNT-ORCHESTRATION` (with
`KNOB-ERGONOMICS-AND-PRESETS` + `DOWNSTREAM-ADAPTER-EXPANSION` feeding it).

## Non-goals

- Testbenches, assertions, coverage — `anvil` generates DUT code only.
- Non-synthesizable constructs (`initial`, delays, system tasks beyond
  `$display` in debug comments).
- Language coverage beyond the synthesizable SV subset.
- Bundled oracle / reference simulator — `anvil` does not embed a
  shadow RTL semantics engine. Generated artifacts can still stress
  downstream tools, but by being high-quality legal RTL with explicit
  expected-facts contracts rather than by turning `anvil` into a second
  simulator.
