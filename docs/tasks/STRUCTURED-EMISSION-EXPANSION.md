# STRUCTURED-EMISSION-EXPANSION: richer structured SystemVerilog surfaces

## Metadata

- Tree ID: `STRUCTURED-EMISSION-EXPANSION`
- Status: `sealed`
- Roadmap lane: `Capability / breadth — richer structured emission (ROADMAP steering gap 1)`
- Created: `2026-06-15`
- Sealed: `2026-08-13` at this file's own no-frontier boundary (`.19b`/`.19` closed
  `2026-06-23`) — **CLOSED TO NEW WRITES** by `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a`
  under the rollover rule of
  [`0062`](../decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md),
  which records the trigger that fired (0.9 ordinary updates of headroom — **not** size), what
  the seal does and does not move, and why no node status changed. Additive: nothing here was
  removed or rewritten, this file stays a **live** member of `docs/tasks/` rather than an
  archive ([`0058`](../decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md)),
  and every published id keeps resolving here and in
  [`docs/TASK_TREE_INDEX.md`](../TASK_TREE_INDEX.md). `- Last updated:` above is deliberately
  not extended — that field is the append chain `.16b3b` exists to bound
  ([`0061`](../decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md)
  §(d)) — so this date supersedes it.
- Successor: `STRUCTURED-EMISSION-EXPANSION-2` — the strategy continues there; no strategy is
  retired (`feedback_never_retire_strategies`), and the `.20+` candidates recorded below are
  the successor's to pick.
- Last updated: `2026-06-23` (**`.19b.3` landed — the ninth-surface user docs (DOCS-ONLY ⇒
  DUT byte-identical, no `src/`): a `book/src/structured-emission.md` "## The ninth surface: a
  masked if/else if priority chain" section with a byte-verified seed-1 before/after (the
  `casez (slice_0)` block vs the masked `if ((slice_0 & 2'h2) == …)` chain) + the chapter-intro
  surface list; the 4 deferred book example-JSON `schema_version` `1.16 → 1.17` (`agent-mcp.md`
  ×1 + `api-tools.md` ×3); the `casez_mux_if_emit_prob` entry in `book/src/knobs.md` /
  `USER_GUIDE.md` / README + a `--casez-mux-if-gate` matrix-gate entry; a
  `docs/knowledge/casez-mux-if-emit.md` KM card, `KNOWLEDGE_MAP.md` regenerated (69 → 70 facts /
  672 keys). `mdbook build` clean + `book_examples` 3/3 + `check_knowledge_map` OK. **`.19b.3` /
  `.19b` / `.19` close ⇒ the NINTH structured surface (the wildcard `CasezMux` masked `if`/`else
  if` priority chain, decision `0029`) is delivered end-to-end; NINE surfaces total.** The tree
  stays `active` at a no-frontier boundary (future `.20+`: nested/multi-level `generate`,
  `interface`/`modport`).**) Prior: **`.19b.2b` landed — the ninth-surface repo-owned downstream
  gate `tool_matrix --casez-mux-if-gate` (a CODE change, task-tree-owned by `.19b.2b`),
  templated 1:1 on `--case-mux-if-gate` (~30 touch points in `src/bin/tool_matrix.rs`):
  the `--casez-mux-if-gate` flag + `ScenarioSet::CasezMuxIfSweep` +
  `build_casez_mux_if_sweep_scenarios` + `casez_mux_if_focus_config` (comb-only node-id +
  e-graph, `casez_mux_if_emit_prob=1.0`, `casez_mux_prob=0.9`, and BOTH `comb_mux_prob` AND
  `case_mux_prob` forced to `0.0` — both roll before `casez_mux` in `cone.rs` and
  short-circuit it) × 3 strategies + METRIC-KEYED `ModuleReport.emitted_casez_mux_if`
  (`= num_emitted_casez_mux_if_chains > 0`, no new text token) +
  `CoverageSummary.saw_casez_mux_if_emit` + merge + `MatrixReport.casez_mux_if_gate` +
  run-plan/dispatch/mutual-exclusion/gap-arm/3 exhaustive match arms/2 slug arms/`test_cli`
  default + 8 `ModuleReport` fixtures + 5 cargo proofs. Co-located: a 1-line blank-line fix
  resolved a pre-existing rustfmt-1.9.0 fmt drift in the `.19b.2a` `metrics.rs` test (HEAD
  itself failed `cargo fmt --all --check`). `cargo check/clippy(-D warnings)/fmt` clean;
  `cargo test --bin tool_matrix` green incl. 5 new proofs; `--lib casez_mux_if` 10/10;
  snapshots 6/6 byte-identical. Banked clean `anvil-casez-mux-if-gate-r1`: 3 scenarios /
  12 modules / 12 emitting a chain / 108 chains / `coverage_gaps = []` /
  `saw_casez_mux_if_emit = true` / 12/0 Verilator + both Yosys modes + Icarus. `.19b.2`
  closes; frontier → `.19b.3` (docs). Default-off / DUT byte-identical. The lane stays
  `active`.**) Prior: **`.19b.2a` landed — the ninth-surface metric + introspection
  schema bump (`1.16 → 1.17`): `Metrics::num_emitted_casez_mux_if_chains` (`=
  m.casez_mux_if_gates.len()`, `#[serde(default)]`) + a lib proof
  (`metrics_count_emitted_casez_mux_if_chains`), surfaced at introspection schema `1.17` —
  all current-output refs bumped (`introspect/mod.rs` const + doc-comment history + 3
  assertions; 8 `mcp/mod.rs` assertions; the schema doc current-version ×3 + a new `1.16 →
  1.17` changelog entry; README envelope ×2 + USER_GUIDE envelope ×1 + the CODEBASE envelope
  line). Per-metric "landed at schema X" attributions (`num_emitted_case_mux_if_chains @
  1.16` etc.) left intact; the book example JSONs deferred to `.19b.3` (the `.17b.2a`/`.17b.3`
  precedent). The metric is **exact** (static-selector `CasezMux` excluded). `cargo test
  --lib` 635→636 (the new proof; all schema assertions at `"1.17"`); `clippy -D warnings` +
  `fmt` clean; snapshots 6/6 byte-identical; live `--introspect` shows `1.17` + the metric `0`
  default (seed 2) / `1` forced (seed 4, `casez_mux_if_emit_prob=1.0`). `.19b.2` pre-split →
  `.19b.2a` + `.19b.2b` (the repo-owned `tool_matrix --casez-mux-if-gate`); frontier →
  `.19b.2b`. Default-off / DUT byte-identical.**) Prior: **`.19b.1` landed — the LIVE ninth structured surface (the
  first source change of the ninth surface). The procedural `always_comb` `if`/`else if`
  **masked** priority-chain emit-projection of a dynamic-selector `CasezMux` gate (decision
  `0029`) goes live behind the opt-in `casez_mux_if_emit_prob` knob: new
  `src/ir/casez_mux_if_emit.rs` (`annotate_casez_mux_if_gates` — the `GateOp::CasezMux`
  predicate requiring a non-`Constant` selector + `operands.len() >= 4`, excluding `CaseMux` +
  `case_mux_if` + all sibling marks, run **last** after `case_mux_if`; 9 lib proofs) +
  `Module.casez_mux_if_gates: BTreeSet<NodeId>` + `ir/mod.rs` registration +
  `Config::casez_mux_if_emit_prob` + `--casez-mux-if-emit-prob` flag + two guarded
  `gen/mod.rs` rolls (after `case_mux_if`) + the `emit/sv.rs` `GateOp::CasezMux` body branch
  (`casez…endcase` → masked `if`/`else if` computing per-arm `care_mask = ~wildcard_mask &
  sel_mask` + `value_masked = pattern_value & care_mask` via the existing
  `constant_value`/`bitmask` helpers, emitting `(sel & SW'h{care}) == SW'h{val}` + the
  trailing `else W'h0`; the `:769` trailing-default suppression also excludes marked casez
  gates). Implemented exactly per `.19a` (no deviations). **Simpler than the seventh surface
  / like the eighth** — a `CasezMux` is already an `always_comb`-written `logic` var, so no
  `__cv` passthrough, only the body swaps. No metric/schema bump (the `.19b.2` metric bumps
  `1.16 → 1.17`; the knob rides the version). `cargo check`/`clippy -D warnings`/`fmt` clean;
  `cargo test --lib` 626→635 (9 new proofs); snapshots 6/6 byte-identical. Forced
  `casez_mux_if_emit_prob=1.0` sweep (`scratchpad/sweep19`, 6 seeds): every `casez` block →
  a masked chain (0 residual `casez`); Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023, 18
  comparisons) + both Yosys modes (0 issues) + Icarus (0 msg lines) clean; ON-vs-OFF
  sim-equiv (seed 1 8/8 + seed 4 128/128 with a real signal data arm, 0 mismatches).
  Default-off / DUT byte-identical. Frontier → `.19b.2`. The lane stays `active`.**) Prior: **`.19a` landed — the ninth-surface impl design-detail
  (no source change ⇒ DUT byte-identical): a `DEVELOPMENT_NOTES.md` entry grounding decision
  `0029` in a fresh read of the real `src/ir/case_mux_if_emit.rs` (the annotation-pass
  template), `src/emit/sv.rs` (the `GateOp::CasezMux` structured-case arm `:724`,
  `render_casez_pattern` `:2171`, the `constant_value`/`bitmask`/`casez_pattern_matches`
  helpers, the trailing-default suppression `:769`), `src/gen/cone/motifs.rs:832`
  (`build_casez_patterns`, `wildcard_bits=1`), `src/metrics.rs:2940` / `src/ir/compact.rs:603`
  (the `care_mask = (~wildcard_mask) & sel_mask` idiom), `src/gen/mod.rs` (the eighth-pass
  roll chain), `src/config.rs`, `src/main.rs`, `src/ir/types.rs`, `src/ir/mod.rs`,
  `src/introspect/mod.rs`. Pins all impl points: the **dynamic-selector** `CasezMux`
  candidate predicate (`operands[0]` not a `Node::Constant`, `operands.len() >= 4`; `CaseMux`
  + `case_mux_if`/sibling marks + `param_env` excluded); `Module.casez_mux_if_gates:
  BTreeSet<NodeId>`; the **in-place** emitter body branch `casez…endcase` → masked
  `if`/`else if` computing per-arm `care_mask = !wildcard_mask & sel_mask` + `value_masked =
  pattern_value & care_mask` from the arm's `(value, mask)` constants and emitting `(sel &
  SW'h{care}) == SW'h{val}` (**no `__cv`** — a `CasezMux` is already an `always_comb` var) +
  the trailing-default suppression tweak (`:769` also excludes marked casez gates); run
  `annotate_casez_mux_if_gates` last; the `casez_mux_if_emit_prob` knob + flag; the
  `num_emitted_casez_mux_if_chains` metric (schema `1.16 → 1.17`, exact); the **metric-keyed**
  `--casez-mux-if-gate` / `saw_casez_mux_if_emit` gate + a `casez_mux_prob`-biased focus
  config (zero `comb_mux_prob` + `case_mux_prob` — both roll earlier in `cone.rs`); the
  byte-identical/RNG argument. Pre-split `.19` → `.19a` (done) + `.19b` (impl, itself `.19b.1`
  live / `.19b.2` metric+gate / `.19b.3` docs); frontier → `.19b.1`. No source change ⇒ DUT
  byte-identical. The lane stays `active`.**) Prior: **`.18` landed — picked the NINTH structured surface (a
  procedural `always_comb` `if`/`else if` **masked** priority-chain emit-projection of a
  `CasezMux` gate, decision
  [`0029`](../decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md))
  autonomously at the no-frontier boundary per `feedback_pick_and_roll_at_no_frontier`;
  design/decision leaf, no source change (DOCS-ONLY ⇒ DUT byte-identical); frontier →
  `.19` (impl, pre-split `.19a`/`.19b`). The wildcard N-way `CasezMux` — rendered today as
  the parallel `casez (sel) … default` statement — is projected into an `if`/`else if`
  priority chain of **masked** equality tests `(sel & care_mask) == value_masked` writing
  the gate's existing `always_comb`-written `logic` var, **no `__cv` passthrough** (the
  eighth-surface precedent: a `CasezMux` is already an `always_comb` var). It generalizes
  the eighth surface's bare-equality `CaseMux` chain (decision `0028`) to the wildcard
  `CasezMux`, reusing the established `care_mask = (~wildcard_mask) & sel_mask` idiom from
  `metrics.rs` / `compact.rs`. **Fresh empirical probe this session (`scratchpad/probe`,
  grounded in a real ANVIL-emitted `casez_mux_0` block): the concise `sel ==? pattern`
  wildcard-equality form is DISQUALIFIED — Yosys `0.64` rejects `==?` (`syntax error,
  unexpected '?'`) in BOTH repo modes — so the lowered masked-AND form ships; it is
  Verilator `-Wall` 2012/2017/2023 + both Yosys modes (0 warnings, `check` passes) +
  Icarus `-g2012` clean, and iverilog `vvp` exhaustively sim-equivalent to the parallel
  `casez` (128/128 disjoint + 128/128 a hand-built overlapping-priority probe, 0
  mismatches).** Generator facts pinned: `build_casez_patterns` uses `wildcard_bits = 1`
  ⇒ arms non-overlapping, all-wildcard arm impossible ⇒ no constant-true condition. Own
  `casez_mux_if_emit_prob` knob + `num_emitted_casez_mux_if_chains` metric (schema `1.16 →
  1.17` at impl) + `--casez-mux-if-gate` / `saw_casez_mux_if_emit` (metric-keyed, no new
  text token). Decision `0029` + `INDEX.md` row + regenerated `KNOWLEDGE_MAP.md`; the
  parent node's stale `SIX surfaces`/children-to-`.13` summary brought current (EIGHT
  delivered, ninth picked; children now `.1`–`.19`); `docs/TASK_TREE.md` row updated.
  Default-off / DUT byte-identical. The lane stays `active`.**) Prior: **`.17b.3` landed — the eighth-surface USER DOCS; `.17b` /
  `.17` close ⇒ the EIGHTH structured surface is delivered end-to-end (DOCS-ONLY ⇒ DUT
  byte-identical, no `src/` touched). A `book/src/structured-emission.md` "## The eighth
  surface: a procedural `if`/`else if` priority chain" section (byte-verified seed-1
  before/after: a dynamic 1-bit-selector `CaseMux` parallel `case` → the `if (slice_0 ==
  1'd0) … else if … else …` chain, **no `__cv`**) + the chapter-intro surface list + the
  `case_mux_if_emit_prob` entry in `book/src/knobs.md` + USER_GUIDE + README "Current CLI
  truth" + the deferred book example-JSON `schema_version` `1.15 → 1.16` refresh (`api-tools`
  ×3 + `agent-mcp` ×1, plus the stale seed-42 `run_id` `3f1cad…` → `ee39c1e3df8192dd` — the
  `run_id` is an FNV hash over `lane+seed+knobs_json`, which gained `case_mux_if_emit_prob`
  at `.17b.1`; verified live: seed 42 → `ee39c1e3df8192dd` / schema `1.16` / 80383 bytes) +
  a `docs/knowledge/case-mux-if-emit.md` KM card (`KNOWLEDGE_MAP.md` regenerated). `mdbook
  build` clean; `cargo test --test book_examples` **3/3**; `check_knowledge_map.sh` OK; the
  card reverify runs CLEAN. Observed pre-existing drift NOT owned here: `agent-mcp.md`'s
  `analyze`-tool example JSONs sit at schema `1.11` (frozen across `.12`/`.13`/`.15`/`.17` —
  flagged for a dedicated docs pass). Lane returns to a no-frontier boundary; next surface
  (`CasezMux` masked chain / nested `generate` / `interface`) PNT-selected per
  `feedback_pick_and_roll_at_no_frontier`. The lane stays `active`.**) Prior: **`.17b.2b` landed — the eighth-surface repo-owned
  downstream gate `tool_matrix --case-mux-if-gate`, templated 1:1 on `--mux-if-gate` across
  ~30 touch points in `src/bin/tool_matrix.rs`: `CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO`
  + the `--case-mux-if-gate` flag + `ScenarioSet::CaseMuxIfSweep` +
  `build_case_mux_if_sweep_scenarios` + `case_mux_if_focus_config` + **METRIC-KEYED**
  `ModuleReport.emitted_case_mux_if` (`= prepared.metrics.num_emitted_case_mux_if_chains >
  0`, NOT a text token — a marked `CaseMux` emits no new identifier; a text scan for
  `if(==)` would also hit FSM decode blocks) + `CoverageSummary.saw_case_mux_if_emit` +
  merge + `MatrixReport.case_mux_if_gate` + run-plan/dispatch/mutual-exclusion/summarize
  block/gap arm/three exhaustive match arms/slug arms/`test_cli` default + 5 cargo-portable
  proofs + 8 fixtures. Focus config diverges from `--mux-if-gate` in ONE load-bearing way:
  `comb_mux_prob = 0.0` (not 0.1) + `case_mux_prob = 0.9`, because `comb_mux` rolls before
  `case_mux` in `cone.rs` and would otherwise starve the `case`-mux roll; no
  `comb_mux_encoding_prob` steering (a `CaseMux` selector is a dynamic cone by
  construction). `cargo check/clippy(-D warnings)/fmt` clean (one `doc_lazy_continuation`
  fixed — a wrapped doc line began with `+`); `cargo test --bin tool_matrix` 89→94 (5 new
  proofs); snapshots 6/6 byte-identical. Banked clean `anvil-case-mux-if-gate-r1`
  (3 scenarios / 12 modules / 12 emitting a chain / 83 chains / `coverage_gaps = []` /
  `saw_case_mux_if_emit = true` / 12/0 Verilator + both Yosys + Icarus). Default-off / DUT
  byte-identical. Frontier → `.17b.3` (user docs). The lane stays `active`.**) Prior: **`.17b.2a` landed — the eighth-surface metric +
  introspection schema bump (`1.15 → 1.16`): `Metrics::num_emitted_case_mux_if_chains` (`=
  m.case_mux_if_gates.len()`, `#[serde(default)]`) + a lib proof, surfaced at introspection
  schema `1.16` (all current-output refs bumped — `introspect` const + 3 assertions, 8
  `mcp` assertions, the schema doc current-version + a `1.15→1.16` changelog entry, README
  ×2 + USER_GUIDE ×1 + CODEBASE envelope; historical `num_emitted_mux_if_blocks @ 1.15`
  attributions intact; book JSONs deferred to `.17b.3`). The metric is **exact** (static
  selectors excluded). `cargo test --lib` 625→626 (the new proof; all schema assertions at
  `"1.16"`); snapshots 6/6 byte-identical; live `--introspect` shows `1.16` + the metric `0`
  default / `53` forced (seed 2). `.17b.2` pre-split → `.17b.2a` (this) + `.17b.2b` (the
  repo-owned `tool_matrix --case-mux-if-gate`); frontier → `.17b.2b`. Default-off / DUT
  byte-identical. The lane stays `active`.**) Prior: **`.17b.1` landed — the LIVE eighth structured surface (the
  first source change of the eighth surface). The procedural `always_comb` `if`/`else if`
  **priority chain** emit-projection of a dynamic-selector `CaseMux` gate (decision `0028`)
  goes live behind the opt-in `case_mux_if_emit_prob` knob: new `src/ir/case_mux_if_emit.rs`
  (`annotate_case_mux_if_gates` — the `GateOp::CaseMux` predicate requiring a non-`Constant`
  selector, excluding `CasezMux` + all sibling marks, run **last**; 9 lib proofs) +
  `Module.case_mux_if_gates: BTreeSet<NodeId>` + `ir/mod.rs` registration +
  `Config::case_mux_if_emit_prob` + `--case-mux-if-emit-prob` flag + two guarded
  `gen/mod.rs` rolls (after `mux_if`) + the `emit/sv.rs` structured-case body branch
  (`case…endcase` → `if`/`else if` over the same operand refs + `W'h0` default; parallel
  `case` suppressed for a marked gate). Implemented exactly per `.17a` (no deviations).
  **Simpler than the seventh surface** — a `CaseMux` is already an `always_comb`-written
  `logic` var, so no `__cv` passthrough, only the body swaps. No metric/schema bump (the
  `.17b.2` metric bumps `1.15 → 1.16`; the knob rides the version). `cargo check`/`clippy
  -D warnings`/`fmt` clean; `cargo test --lib` 616→625 (9 new proofs); `--bin tool_matrix`
  89 (unaffected); snapshots 6/6 byte-identical. Forced `case_mux_if_emit_prob=1.0` sweep
  (seed 2: 7 `CaseMux` → 7 chains): Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023) + both
  Yosys + Icarus clean; generated-RTL ON-vs-OFF sim-equiv over 20000 vectors. Default-off /
  DUT byte-identical. Frontier → `.17b.2`. The lane stays `active`.**) Prior: **`.17a` landed — the eighth-surface impl design-detail
  (no source change): a `DEVELOPMENT_NOTES.md` entry grounding decision `0028` in a fresh
  read of the real `src/ir/mux_if_emit.rs` (the annotation-pass template),
  `src/emit/sv.rs` (`render_static_structured_gate`'s `CaseMux` static-collapse test
  `constant_value(operands[0]).is_some()` `:2077`; the structured-case `always_comb` loop
  `:667`–`:753`), `src/gen/mod.rs` (the seven-pass roll chain), `src/config.rs`,
  `src/main.rs`, `src/ir/types.rs`. Pins all seven impl points: the **dynamic-selector**
  `CaseMux` candidate predicate (`operands[0]` not a `Node::Constant`, the inverse of the
  static-collapse test; `CasezMux` + sibling marks + `param_env` excluded);
  `Module.case_mux_if_gates: BTreeSet<NodeId>`; the **in-place** emitter body branch
  `case…endcase`→`if…else if` reusing the same operand refs + `W'h0` default (**no `__cv`
  passthrough** — a `CaseMux` is already an `always_comb` var, the simpler-than-seventh
  case); run `annotate_case_mux_if_gates` last; the `case_mux_if_emit_prob` knob + flag;
  the `num_emitted_case_mux_if_chains` metric (schema `1.15 → 1.16`, exact because static
  selectors are excluded); the **metric-keyed** `--case-mux-if-gate` /
  `saw_case_mux_if_emit` gate + `case_mux_prob`-biased focus config; the byte-identical/RNG
  argument. Pre-split `.17` → `.17a` (done) + `.17b` (impl, itself `.17b.1` live / `.17b.2`
  metric+gate / `.17b.3` docs); frontier → `.17b.1`. No source change ⇒ DUT byte-identical.
  The lane stays `active`.**) Prior: **`.16` landed — picked the EIGHTH structured surface
  (a procedural `always_comb` `if`/`else if` **priority chain** emit-projection of a
  `CaseMux` gate, decision
  [`0028`](../decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md))
  autonomously at the no-frontier boundary per `feedback_pick_and_roll_at_no_frontier`;
  design/decision leaf, no source change; frontier → `.17` (impl, pre-split
  `.17a`/`.17b`). The N-way `CaseMux` — rendered today as the parallel `case (sel) …
  default` statement — is projected into an `if`/`else if` priority chain writing the
  gate's existing `always_comb`-written `logic` var, **no `__cv` passthrough** (the
  simpler-than-seventh case: the `CaseMux` is already an `always_comb` var). It is
  genuinely distinct from the seventh surface (the N-way `CaseMux` chain vs the single
  2:1 `Mux` conditional) and from the existing `case` render (sequential-priority vs
  parallel-match). Reuses the structured-case `always_comb` section + the operand-ref
  rendering. Fresh probe this session (`scratchpad/probe8/`): Verilator `-Wall`
  2012/2017/2023 + both Yosys modes (32 cells, no warnings) + Icarus clean, iverilog
  `vvp` sim-equiv to the parallel `case` over 20000 vectors + an exhaustive selector
  sweep (`EQUIV OK`). Own `case_mux_if_emit_prob` knob + `num_emitted_case_mux_if_chains`
  metric (schema `1.15 → 1.16` at impl) + `--case-mux-if-gate` / `saw_case_mux_if_emit`
  (metric-keyed, no new text token); the `CasezMux` masked chain recorded `.18+`. Decision
  `0028` + `INDEX.md` row + regenerated `KNOWLEDGE_MAP.md`; the stale parent `.15`/`.15b`
  flipped `active`→`done` (children all done; the `.5`/`.6`/`.6b`/`.13` closed-parent
  convention); ROADMAP owner-directed-lane #2 + `docs/TASK_TREE.md` row updated.
  Default-off / DUT byte-identical. The lane stays `active`.**) Prior: **`.15b.3` landed — the user docs for the seventh
  structured surface; **`.15b` / `.15` close — the seventh surface (the procedural
  `always_comb` `if`/`else` projection of a `Mux`, decision `0027`) is delivered
  end-to-end; SEVEN structured surfaces total.** Docs-only ⇒ DUT byte-identical: a
  `book/src/structured-emission.md` "## The seventh surface: a procedural `if`/`else`"
  section (byte-verified seed-1 before/after — two muxes → two `__cv` `always_comb`
  `if`/`else` blocks + passthrough) + the `mux_if_emit_prob` knob entry in
  `book/src/knobs.md` + the `mux_if_emit_prob` knob + `--mux-if-gate` entries in
  `USER_GUIDE.md` + the `mux_if_emit_prob` + `--mux-if-gate` bullets in README
  "Current CLI truth" + the deferred book example-JSON `schema_version` `1.14 → 1.15`
  refresh (`api-tools.md` ×3, `agent-mcp.md` ×1) + the `docs/knowledge/mux-if-emit.md`
  KM how-to card (regenerated `KNOWLEDGE_MAP.md`). `ROADMAP.md` structured-emission
  lane updated (seventh surface delivered; lane at no-current-frontier). `mdbook build`
  + `check_knowledge_map` + `check_memory_architecture` green; `cargo test --test
  book_examples` **3/3** (the new bash block carries `<!-- book-test: skip -->`,
  preserving the byte-identical book-runnable contract). The lane stays `active` at a
  no-current-frontier boundary; the next surface (`.16`+: N-way `CaseMux` → `if`/`else
  if`, nested/multi-level `generate`, `interface`/`modport`) is PNT-selected at the
  boundary per `feedback_pick_and_roll_at_no_frontier`. None retired.**) Prior: **`.15b.2` landed — the metric + repo-owned gate for the
  seventh structured surface. `Metrics::num_emitted_mux_if_blocks`
  (`= m.mux_if_gates.len()`, `#[serde(default)]`) in `metrics::compute()` + 1 lib proof
  ⇒ introspection `SCHEMA_VERSION` `1.14 → 1.15` (bumped all current-output refs:
  `introspect/mod.rs` const + 3 lib assertions, 8 `mcp/mod.rs` assertions,
  `docs/AGENT_INTROSPECTION_SCHEMA.md` §7 current-version + a `1.14 → 1.15` changelog
  entry, README + USER_GUIDE envelope refs, `CODEBASE_ANALYSIS.md` envelope changelog;
  historical attributions [`num_emitted_multi_output_tasks` @ `1.14`] intact; book
  example JSONs deferred to `.15b.3` per the `.12b.2a`/`.12b.3` precedent) + the
  repo-owned `tool_matrix --mux-if-gate` (`ScenarioSet::MuxIfSweep` + a Mux-biased
  `mux_if_focus_config` [comb-only, `comb_mux_prob = 0.9` + `comb_mux_encoding_prob = 1.0`
  forcing the encoded chained-ternary path that builds plain `GateOp::Mux` gates] × the
  three strategies + `ModuleReport.emitted_mux_if` [`__cv` detection] + `saw_mux_if_emit`
  + `MatrixReport.mux_if_gate` + the gap arm + `MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO` units
  floor + 5 cargo-portable proofs + 8 fixture extensions), banked clean at
  `anvil-mux-if-gate-r1` (3 scenarios / 12 modules, `coverage_gaps = []`,
  `saw_mux_if_emit = true`, 12/12 modules emit `__cv` / 215 blocks, Verilator 12/0 +
  both Yosys 12/0 + Icarus 12/0). Templated on `--multi-output-task-gate`. Default-off /
  DUT byte-identical (`cargo test --lib` 615→616, snapshots 6/6, the `0.0` path never
  marks). Frontier → `.15b.3` (user docs: book/knobs/USER_GUIDE/README/KM). The lane
  stays `active`.**) Prior: **`.15b.1` landed — the LIVE seventh structured surface
  (the first source change). The procedural `always_comb` `if`/`else` emit-projection
  of a 2:1 `Mux` gate (decision `0027`) goes live: new `src/ir/mux_if_emit.rs`
  (`annotate_mux_if_gates` — the `GateOp::Mux` candidate predicate excluding all six
  sibling marks, run **last**; 10 lib proofs) + `Module.mux_if_gates: BTreeSet<NodeId>`
  + `ir/mod.rs` registration + `Config::mux_if_emit_prob` knob + `--mux-if-emit-prob`
  flag + two guarded `gen/mod.rs` rolls (after cone_function, single + design) +
  the `emit/sv.rs` procedural-block section (`logic [w-1:0] <name>__cv;` +
  `always_comb begin if (sel) <name>__cv = a; else <name>__cv = b; end`, operand refs
  via `node_ref`) + the gate-assign-loop `<name>__cv` passthrough. Implemented exactly
  per the `.15a` design (no deviations). No metric/schema bump (the `.15b.2` metric
  bumps `1.14 → 1.15`; the knob rides the version). Default-off / DUT byte-identical
  (`cargo test --lib` 605→615 incl. 10 new proofs; snapshots 6/6). Forced
  `mux_if_emit_prob=1.0` sweep (`anvil-muxif-genproof.*`): every plain mux
  (121–195/seed across 5 seeds) projects to a `__cv` block; Verilator `-Wall` Δ=0 vs
  OFF (2012/2017/2023) + Yosys both modes (no warnings) + Icarus clean; a comb-only
  ON-vs-OFF run is iverilog-sim-equiv over 20000 vectors (3 outputs). Frontier →
  `.15b.2` (metric + `--mux-if-gate`). The lane stays `active`.** Prior: **`.15a` landed — the seventh-surface impl
  design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0027`
  in a fresh read of the real `src/ir/task_emit.rs` (the candidate-predicate +
  one-roll-per-candidate template), `src/emit/sv.rs` (the `node_ref` operand
  resolver at `~644`, the task decl/call section at `~444`, the gate-assign-loop
  passthrough at `~578`, the procedural-block section at `~620`), `src/gen/mod.rs`
  (the six-pass roll chain at `~95`/`~330`), `src/config.rs` (the `*_emit_prob`
  knobs), `src/ir/types.rs` (the `*_gates` carriers). Pinned all seven impl points:
  (0) the `GateOp::Mux` candidate predicate excluding all six sibling marks (pass
  runs last); (1) `Module.mux_if_gates: BTreeSet<NodeId>`; (2) the new
  procedural-block emit section (`logic [w-1:0] <name>__cv;` + `always_comb begin if
  (sel) <name>__cv = a; else <name>__cv = b; end`, operand refs via the existing
  `node_ref`) + the gate-assign-loop `<name>__cv` passthrough branch; (3) run
  `annotate_mux_if_gates` **last** (minimal blast radius — no other pass changes);
  (4) `mux_if_emit_prob` knob + `--mux-if-emit-prob` flag; (5)
  `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15`); (6)
  `tool_matrix --mux-if-gate` / `saw_mux_if_emit` (`__cv` detection) + gate-shape
  calibration; (7) the byte-identical/RNG argument. Pre-split `.15` → `.15b` (impl,
  itself `.15b.1` live / `.15b.2` metric+gate / `.15b.3` docs); frontier → `.15b.1`.
  No source change. The lane stays `active`.** Prior: **`.14` landed — picked the SEVENTH structured surface
  (a procedural `always_comb` `if`/`else` emit-projection of a `Mux` gate, decision
  [`0027`](../decisions/0027-structured-emission-seventh-surface-procedural-if-else.md))
  autonomously at the no-frontier boundary per `feedback_pick_and_roll_at_no_frontier`;
  design/decision leaf, no source change; frontier → `.15` (impl, pre-split
  `.15a`/`.15b`). The 2:1 `Mux` — rendered today as the `(sel)?(a):(b)` ternary — is
  projected into a procedural conditional that writes a per-gate `<wire>__cv` output
  var with the existing net driven by a passthrough `assign`: the **first
  procedural-`if`/`else` construct** in the lane (none of the six delivered surfaces
  emits a procedural conditional — the `Mux` is a continuous-assign ternary,
  `CaseMux`/`CasezMux` are `case`/`casez`). Reuses the decision-`0014`
  single-gate-task output-var + passthrough mechanism. Fresh probe this session:
  Verilator `-Wall` 2012/2017/2023 + both Yosys modes (no warnings) + Icarus clean,
  iverilog `vvp` sim-equiv to the inline ternary over 20000 vectors. Own
  `mux_if_emit_prob` knob + `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15`
  at impl) + `--mux-if-gate` / `saw_mux_if_emit` (`__cv` detection); the N-way
  `CaseMux` → `if`/`else if` priority chain recorded `.16+`. Default-off / DUT
  byte-identical. The lane stays `active`.** Prior: **`.13c` landed — the user-facing docs closeout of the
  first *deepening* of the sixth surface (wider `k>2` multi-output `task automatic`
  groups); `.13c` / `.13` all close — the deepening is delivered end-to-end and the
  lane returns to no current frontier (open-ended; future surfaces `.14+`).
  Docs-only / DUT byte-identical: a `### Wider groups (k > 2)` subsection in
  `book/src/structured-emission.md` with a real seed-22 three-member task + the
  connected-co-support / all-member-independence rules + the 8-member cap; the
  sixth-surface intro + "What gets wrapped" + "How anvil proves it" generalized
  pair → group; the `multi_output_task_emit_prob` knob entry updated in
  `book/src/knobs.md` / `USER_GUIDE.md` / README; the KM card `multi-output-task-emit`
  refreshed (4 new answers, body pair → k>=2; KM 589 → 593 keys). `mdbook build` +
  `check_knowledge_map` + `check_memory_architecture` + `book_examples` 3/3 green.**
  Prior: **`.13b` landed — the LIVE k>2 widening of the sixth
  surface (the multi-output combinational `task automatic`). The whole change is in
  `src/ir/multi_output_task_emit.rs`: a `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`
  + two helpers (`connected_co_support` / `independent_of_all`) + the partner loop
  rewritten "find first + break" → "greedily admit every eligible partner up to the
  cap" (a group forms iff `>= 1` partner ⇒ `k=2` is the exact subset). **No
  emitter / config / metric / schema / knob change** (the emitter was already
  k-agnostic). 5 new k>2 lib proofs + all 10 pair proofs green (15 total); doc
  comments + `CODEBASE_ANALYSIS.md` brought current. Default-off / DUT
  byte-identical (`cargo test --lib` 600→605, snapshots 6/6). Gate re-bank
  `anvil-mo-k3-gate-r1` `coverage_gaps = []` / `12/0` all tools with a k=3
  group present; forced sweep seed 22 emits a genuine k=3 task, Verilator `-Wall`
  Δ=0 vs OFF + iverilog sim-equiv over 20000 vectors. Frontier → `.13c` (user
  docs).** Prior: **`.13a` landed — the design-detail (the greedy group-extension,
  connected co-support, generalized mutual fan-in independence, the const cap, the
  no-new-knob/metric/schema decision, the byte-identical/RNG argument).** Prior:
  **`.12b.3` landed — the multi-output task user-facing
  docs; `.12b.3` / `.12b` / `.12` all close — the SIXTH structured surface (the
  multi-output combinational `task automatic`, decision `0025`) is **delivered
  end-to-end**; the lane returned to no current frontier (open-ended; future
  surfaces `.13+`). Docs-only / DUT byte-identical: a `## The sixth surface` section
  in `book/src/structured-emission.md` (byte-verified seed-3 before/after) + the
  `multi_output_task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` /
  README + the KM card `multi-output-task-emit` (62 facts / 565 keys) + the deferred
  book example-JSON `schema_version` `1.13 → 1.14` refresh; `mdbook build` +
  `check_knowledge_map` + `check_memory_architecture` + `book_examples` 3/3 green.**
  Prior: **`.12b.2b` landed — the repo-owned `tool_matrix
  --multi-output-task-gate` (templated on `--cone-function-gate`):
  `ScenarioSet::MultiOutputTaskSweep` + `build_multi_output_task_sweep_scenarios`/
  `multi_output_task_focus_config` (comb-only `multi_output_task_emit_prob=1.0` × 3
  strategies; high `terminal_reuse_prob=0.6` + shallow `max_depth=2` +
  `min_outputs>=2`) + `ModuleReport.emitted_multi_output_task` (`__mt(` detection) +
  `saw_multi_output_task_emit` + `MatrixReport.multi_output_task_gate` + early-return
  gap arm + units floor + mutual-exclusion + 5 proofs + 8 ModuleReport + 1 Cli
  fixtures + README/USER_GUIDE/CODEBASE gate entries. **Banked clean**
  `anvil-multi-output-task-gate-r1` (3 scenarios / 12 modules / 6 emitting /
  `coverage_gaps=[]` / `12/0` all tools). `cargo test --bin tool_matrix` 84 +
  snapshots 6/6. `.12b.2b` / `.12b.2` close; frontier → `.12b.3` (docs).** Prior:
  **`.12b.2a` landed — the multi-output task metric +
  introspection schema `1.13 → 1.14`: `Metrics::num_emitted_multi_output_tasks`
  (= `m.multi_output_task_groups.len()`) in `module_metrics` ⇒ `SCHEMA_VERSION`
  `1.13→1.14` (doc comment + const + 3 introspect + 8 mcp assertions + schema doc +
  README + USER_GUIDE current refs + the drifted CODEBASE envelope brought current;
  book JSONs deferred to `.12b.3`) + a lib proof; `cargo test --lib` 600 +
  snapshots 6/6; end-to-end `--introspect` default 0 / forced 1 at schema 1.14.
  `.12b.2` split `.12b.2a` (done) + `.12b.2b` (the `tool_matrix` gate); frontier →
  `.12b.2b`.** Prior: **`.12b.1` landed — the multi-output combinational
  `task automatic` LIVE surface (first source change): `multi_output_task_emit_prob`
  knob + `--multi-output-task-emit-prob` flag + `Module.multi_output_task_groups` +
  new `src/ir/multi_output_task_emit.rs` (one-roll-per-leader pairing on a shared
  non-constant operand + the `in_fanin` bounded-DFS soundness check) + two
  `gen/mod.rs` rolls (after `task_emit`, before `cone_function`) +
  `cone_function` sibling exclusion + `src/emit/sv.rs` decl/call section (reusing
  `render_cone_gate_expr` with an empty interior_set) + per-gate passthrough + 11
  lib proofs. Default-off / DUT byte-identical (lib 599, snapshots 6/6); forced
  sweep `anvil-mo-sweep/` Verilator -Wall Δ=0 + Yosys both + Icarus clean +
  exhaustive sim-equiv. No metric/schema bump (knob rides the version; metric+gate
  at `.12b.2`). `.12b` split `.12b.1` (done) + `.12b.2` + `.12b.3`; frontier →
  `.12b.2`.** Prior: **`.12a` landed — the multi-output task impl
  design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0025`
  in the real `task_emit.rs`/`cone_function_emit.rs`/`sv.rs`/`gen/mod.rs`/`config.rs`
  and pinning all seven `.12b` impl choices (replicate predicate;
  `multi_output_task_groups` BTreeMap; one-roll-per-leader pairing on a shared
  non-constant operand; the `in_fanin` bounded-DFS soundness check; dedup-formal
  rendering reusing the cone primitives + `__mt`/`__mtv`; run after `task_emit`
  before `cone_function`; knob/flag/metric-`1.13→1.14`/gate). `.12` split `.12a`
  (done) + `.12b` (impl pending, pre-split `.12b.1`/`.12b.2`/`.12b.3`); frontier →
  `.12b`.** Prior: **`.11` landed — picked the SIXTH structured surface
  (the multi-output combinational `task automatic`, decision `0025`) autonomously
  at the no-frontier boundary per `feedback_pick_and_roll_at_no_frontier`;
  design/decision leaf, no source change; frontier → `.12` (impl, pre-split
  `.12a`/`.12b`). It generalizes the single-gate `task` (decision `0014`) to a
  co-supported group: a mutually-fan-in-independent **pair** of qualifying gates
  sharing a non-constant operand co-emitted into one `task automatic` with
  deduplicated input formals + per-member output args, called once from
  `always_comb`; reuses the cone-function dedup render primitives (decision `0016`).
  Soundness rule = mutual fan-in independence (no cycle through the shared task).
  Own `multi_output_task_emit_prob` knob + `num_emitted_multi_output_tasks` metric
  (schema `1.13 → 1.14` at impl) + `--multi-output-task-gate` / `saw_multi_output_task_emit`.
  Fresh probe this session: a 2-output combinational task is Verilator `-Wall`
  2012/2017/2023 + Yosys both modes + Icarus clean and iverilog-sim-equiv (5000
  vectors). Default-off / DUT byte-identical.** Prior: `.10b.3` landed — the user-facing docs closeout;
  the FIFTH structured surface (the multi-gate-cone `function automatic`, decision
  `0016`) is delivered end-to-end; `.10b.3` / `.10b` / `.10` all close; the lane
  returns to no current frontier (open-ended).** Docs-only / DUT byte-identical: a
  `## The fifth surface: a multi-gate-cone function automatic` section in
  `book/src/structured-emission.md` (byte-verified seed-4 before/after — the
  inline `xor_0 = i_1 ^ i_3; sub_0 = i_2 - xor_0;` cone becomes one `function
  automatic sub_0__cf(a0,a1,a2)` with a local `xor_0 = a0 ^ a2;` + return + the
  call, interior wire+assign suppressed; the single-use-interior rule; the
  separate `cone_function_emit_prob` knob; the five-way mutual exclusion; metric @
  schema `1.11` + the gate; a skip-sentinelled repro) + the
  `cone_function_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` /
  README + the KM how-to card `multi-gate-cone-function-emit` (KM 43→44 facts /
  351→364 keys). `mdbook build` + `check_knowledge_map` + `check_memory_architecture`
  + `book_examples` 3/3 green; book before/after byte-verified + downstream-clean.
  FIVE structured surfaces delivered end-to-end. Prior: **`.10b.2` landed — the
  cone-function metric
  (`Metrics::num_emitted_cone_functions`, introspection schema `1.10 → 1.11`) +
  the repo-owned `tool_matrix --cone-function-gate`; `.10b.2` closes; frontier →
  `.10b.3` (user docs).** Metric is the new derived `Metrics` field
  (`= m.cone_function_gates.len()`, `#[serde(default)]`) surfaced in
  `module_metrics` ⇒ `SCHEMA_VERSION` `1.10 → 1.11` (the `.6b.2a` precedent: the
  metric bumps; the `.10b.1` knob rode the version); bumped all current-output
  schema refs (9 assertions + schema doc + README + USER_GUIDE + 5 book example
  JSONs + CODEBASE envelope/changelog), historical attributions intact. Gate is
  `ScenarioSet::ConeFunctionSweep` + `build_cone_function_sweep_scenarios`/
  `cone_function_focus_config` (comb-only `cone_function_emit_prob=1.0` × 3
  strategies; `terminal_reuse_prob=0.3` keeps single-use cone interiors plentiful)
  + `ModuleReport.emitted_cone_function` (`__cf(` detection, distinct from the
  single-gate `__f(`) + `saw_cone_function_emit` + `MatrixReport.cone_function_gate`
  + early-return gap arm + 5 proofs + 6 fixtures + `test_cli` default, templated on
  `--task-emit-gate`. Banked clean `anvil-cone-function-gate-r1` (3 scenarios
  / 12 modules / 12 emitting a cone function / 148 cone functions /
  `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). `cargo test --lib`
  502 / `--bin tool_matrix` 73 / snapshots 6/6 byte-identical; end-to-end
  `--introspect` default `0` / forced `14` at schema `1.11`. Default-off / DUT
  byte-identical. Prior: **`.10b.1` landed — the multi-gate-cone `function
  automatic` LIVE surface (the first source change of the fifth surface); `.10b`
  split into `.10b.1` (done) + `.10b.2` (metric+gate) + `.10b.3` (docs); frontier
  → `.10b.2`.** Live emitter change: `Config::cone_function_emit_prob` (separate
  from `function_emit_prob`) + `Module.cone_function_gates: BTreeMap<NodeId,
  Vec<NodeId>>` + new `src/ir/cone_function_emit.rs` (use-count + single-use
  post-order cone-walk + greedy selection + interior reservation, run last) + two
  `gen/mod.rs` rolls + the `src/emit/sv.rs` cone-decl section + interior-suppression
  (net-decl + gate-assign) + 4 render helpers + 8 lib proofs. Two impl wrinkles:
  `node_ref` intrinsic names ⇒ a dedicated `render_cone_gate_expr`; an absorbed
  interior suppresses its module **wire** + assign (`use_count==1` safe). No metric
  / no schema bump (those at `.10b.2`). Default-off / DUT byte-identical (`cargo
  test --lib` 493→501; snapshots 6/6). Forced sweep `anvil-cf-sweep/` (8 seeds,
  18 cone functions): Verilator `-Wall` Δ=0 vs OFF + Yosys both + Icarus clean.
  Prior: **`.10a` landed — the multi-gate-cone `function
  automatic` impl design-detail; `.10` split into `.10a` (done) + `.10b` (impl
  pending); frontier → `.10b`.** Design-detail leaf, no source change (a
  `DEVELOPMENT_NOTES.md` entry). Grounded decision `0016` in the real
  `src/ir/function_emit.rs` (`gate_qualifies`), `src/introspect/analyze.rs`
  (`build_cone`/`visit` — the post-order walk + support-leaf boundary),
  `src/emit/sv.rs` (`render_gate_function_decl`/`_body`/`_call`), `src/gen/mod.rs`
  (run cone-function last in the roll chain), and `src/config.rs` (the knob list),
  resolving all five open questions: separate `cone_function_emit_prob` knob;
  walk-roots/roll-per-cone selection with interior reservation; absorb only
  admissible (non-structured/non-`Slice`), non-sibling-marked,
  single-use-within-cone interior gates (else boundary param; `Constant` folds
  inline); post-order topo body + module-wire-name locals + ascending-NodeId
  params; run last + `Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>>` +
  emitter interior-suppression; `num_emitted_cone_functions` (schema `1.10 →
  1.11`) + `--cone-function-gate` / `saw_cone_function_emit`. Prior: **`.9` landed
  — picked the FIFTH structured surface (the multi-gate-cone `function
  automatic`); decision `0016`; design/decision leaf, no source change; frontier →
  `.10` (impl, pre-split `.10a`/`.10b`).** At a no-active-frontier boundary, autonomously selected per
  `feedback_pick_and_roll_at_no_frontier`. A fresh empirical probe
  (`anvil-se9-probe/`, Verilator 5.046 `-Wall` + Yosys 0.64 both modes +
  Icarus 13.0) accepts a multi-gate-cone function (function-local temps + a
  topo-ordered statement body) with **zero `%Warning`** and iverilog-sim-proves
  it bit-equal to the inline cone over 4000 random vectors; the same probe
  confirms a multi-output `task` is also clean + sim-equiv (the deferred
  runner-up — policy-laden co-supported-sink source) and that nested/multi-level
  `generate` is clean but has no routine by-construction 2D source (factorization
  collapses `{N{ {M{x}} }}`). The fifth surface **deepens the FIRST surface**
  (decision `0012` took a single gate over its direct operands; the cone
  projection was its recorded follow-up): params = the cone's support leaves,
  body = topo-ordered function-local temps for the interior gates, return = root
  — behaviour-identical to the inline cone. Needs its **own** opt-in
  `cone_function_emit_prob` knob (so the shipped single-gate `function_emit_prob`
  surface stays byte-identical; nothing retired) + a `num_emitted_cone_functions`
  metric (schema `1.10 → 1.11` at impl) + a `--cone-function-gate` /
  `saw_cone_function_emit`. Split `.9` (design, done) + `.10` (impl, pending;
  pre-split `.10a`/`.10b`) + future `.11+`. Prior: **`.8b` landed — the FOURTH structured surface
  (the wider-lane `generate for` part-select) is delivered end-to-end; `.8b` /
  `.8` close; the lane returns to no-active-frontier (open-ended).** First source
  change of the fourth surface — two surgical edits: `src/ir/generate_loop.rs`
  `gate_qualifies` relaxed to `LW >= 1` (`width == N*LW`) + `src/emit/sv.rs`
  `render_generate_loop_block` branches `LW==1` (verbatim `[gi]`, byte-identical)
  vs `LW>1` (`[gi*LW +: LW]`), with `generate_loop_gate`'s defensive re-check
  mirrored. 4 lib proofs; book §"The fourth surface" (byte-verified seed-74
  before/after) + knobs/USER_GUIDE/README/CODEBASE_ANALYSIS/KM closeout. Reuses
  `generate_loop_emit_prob` + `num_emitted_generate_loops` — **no new knob / no
  new metric / no introspection schema bump**. `cargo test --lib` 493 +
  snapshots 6/6 byte-identical (default-off); a per-seed ON-vs-OFF downstream
  sweep (8 seeds, `anvil-gl8b/`) emits 9 wider-lane part-selects with
  Verilator `-Wall` Δ=0 + Yosys both + Icarus rc=0, and the `--generate-loop-gate`
  bank stays regression-clean (12/0). Prior: **`.8a` landed — the wider-lane
  `generate for` part-select impl design-detail; `.8` frontier → `.8b`.**
  Design-detail leaf,
  no source change (a `DEVELOPMENT_NOTES.md` entry). Grounded decision `0015` in
  the real `src/ir/generate_loop.rs` `gate_qualifies` + `src/emit/sv.rs`
  `generate_loop_gate`/`render_generate_loop_block` and resolved every open
  question: keep `generate_loop_gate` returning `(lane, N)` (recompute
  `LW = m.nodes[lane].width()` in the renderer — it already has `m`); branch the
  body `LW==1` (verbatim `[gi]`, byte-identical) vs `LW>1`
  (`[gi*LW +: LW]`); relax the predicate to `LW >= 1` / `width == N*LW`
  (`function_emit`/`soft_union` exclusions unchanged); the shipped 1-bit surface
  + its proofs + the `.4b` gate stay green; reuses `generate_loop_emit_prob` +
  `num_emitted_generate_loops` (no new knob / no schema bump). **Corpus-liveness
  proven**: a 300-module comb-only sweep (`anvil-widelane-probe/`) emits 20
  multi-bit-lane replications (of 448) — the surface fires on real generation
  (~4.5%), not hand-built-only. `.8b` impl shape recorded. Prior: **`.7` landed
  — picked the FOURTH structured surface (the wider-lane `generate for`
  part-select); decision `0015`; design/decision leaf, no source change;
  frontier → `.8`.** At a
  no-active-frontier boundary, autonomously selected per
  `feedback_pick_and_roll_at_no_frontier` the recorded wider-lane follow-up to
  the second surface. A fresh empirical probe this session (Verilator 5.046
  `-Wall` + Yosys 0.64 both modes + Icarus 13.0) accepts a wider-lane
  `generate for` part-select warning-clean and iverilog simulation proves it
  bit-equal to `{N{x}}`; the same probe **disqualifies** `interface`/`modport`
  (Icarus syntax-fails the modport port, both Yosys modes warn on the implicit
  `.data` decl — confirming the recorded weak-support claim) and records
  nested-generate as clean-but-bigger-blast-radius. The fourth surface broadens
  the `generate for` lane from 1-bit to `LW >= 1` via
  `assign <wire>[gi*LW +: LW] = <x>;`, reusing the existing
  `generate_loop_emit_prob` knob + `num_emitted_generate_loops` metric (no new
  knob / no schema bump). Split `.7` (design, done) + `.8` (impl, pending;
  pre-split `.8a` design-detail + `.8b`). Prior: **`.6b.3` landed — the
  user-facing closeout; the THIRD structured surface (the combinational
  `task automatic`) is delivered end-to-end; `.6b.3` / `.6b` / `.6` all close;
  the lane returns to no-active-frontier (open-ended).** Docs-only / DUT
  byte-identical: a `## The
  third surface: a combinational task automatic` section in
  `book/src/structured-emission.md` (byte-verified seed-1 before/after — the
  inline shift becomes the `task automatic` decl + `logic <wire>__tv` + the
  `always_comb` call + the passthrough `assign`; the function-surface candidate
  parallel; the output-var passthrough form; the four-way mutual exclusion; the
  metric @ schema `1.10` + the gate) + the `task_emit_prob` knob entry in
  `book/src/knobs.md` / `USER_GUIDE.md` / README + the KM how-to card
  `combinational-task-emit` (41 facts / 331 keys). `mdbook build` +
  `check_knowledge_map` + `check_memory_architecture` + `cargo test --test
  book_examples` 3/3 green. Prior: **`.6b.2b` landed — the repo-owned
  `tool_matrix --task-emit-gate`; `.6b.2` closes; frontier → `.6b.3`.**
  `src/bin/tool_matrix.rs` gains `--task-emit-gate` + `ScenarioSet::TaskEmitSweep`
  + `build_task_emit_sweep_scenarios`/`task_emit_focus_config` (comb-only
  `task_emit_prob=1.0` × 3 strategies) + `ModuleReport.emitted_combinational_task`
  (`"task automatic"` SV-text detection) + `saw_combinational_task_emit` +
  `MatrixReport.task_emit_gate` + early-return gap arm + 5 proofs + 6 fixture
  updates + the `test_cli` default; README + USER_GUIDE + CODEBASE_ANALYSIS gate
  entries. Banked clean `anvil-task-emit-gate-r1` (3 scenarios / 12 modules /
  12 emitting a task / `coverage_gaps=[]` / `12/0` Verilator + both Yosys +
  Icarus). No schema bump (harness-only); snapshots 6/6 byte-identical; `cargo
  test --bin tool_matrix` 68. Prior: **`.6b.2a` landed — the
  `num_emitted_combinational_tasks` metric + introspection schema `1.9 → 1.10`;
  `.6b.2` split into `.6b.2a` (done) + `.6b.2b` (the `tool_matrix` gate); frontier
  → `.6b.2b`.** `Metrics::num_emitted_combinational_tasks` (`= m.task_emit_gates.len()`,
  `#[serde(default)]`) surfaced in introspection `module_metrics` ⇒ `SCHEMA_VERSION`
  `1.9 → 1.10` (the metric bumps; the `.6b.1` knob rode the version). MINOR is an
  integer, so `1.9 → 1.10` (ten), not a decimal — recorded in the doc comment +
  schema changelog. Bumped all current-output schema refs (9 assertions + schema
  doc + README + USER_GUIDE + 5 book example JSONs + the CODEBASE_ANALYSIS envelope
  line); historical landing attributions left intact. Lib proof; default-off / DUT
  byte-identical (snapshots 6/6, lib 490); end-to-end introspect default `0` /
  forced `39`. Prior: **`.6b.1` landed — the combinational `task automatic`
  live surface; `.6b` split into `.6b.1` (done) + `.6b.2` (metric + gate) + `.6b.3`
  (docs closeout); frontier → `.6b.2`.** First source change since `.4b.1`. Live
  emitter change: `Config::task_emit_prob` (default `0.0`, config-file-only) +
  `Module.task_emit_gates` + new `src/ir/task_emit.rs`
  (`annotate_task_emit_gates`, the function-emit candidate predicate **plus**
  exclusion of the three sibling projections) + two guarded gen-time call-site
  rolls (after generate_loop) + the `to_sv_with_modules` `task_emit_gate`
  accessor + `render_gate_task_decl` (body via the reused
  `render_gate_function_body`) + `render_gate_task_call` (the `logic <wire>__tv`
  var + the `always_comb <wire>__t(<wire>__tv, …)` call) + the gate-assign-loop
  passthrough `assign <wire> = <wire>__tv;` + 11 lib proofs. Output-var +
  passthrough integration (the `.6a` first cut). No schema bump (the knob rides
  `#[serde(default)]`; the metric bumps `1.9→1.10` at `.6b.2`). Default-off / DUT
  byte-identical (snapshots 6/6; lib 489); forced `task_emit_prob=1.0` sweep clean
  across Verilator `--lint-only` (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus
  (`anvil-te-r1/`, 5 seeds, 4–39 tasks each). Prior: **`.6a` landed — the
  combinational `task automatic` impl design-detail; `.6` split into `.6a` (done)
  + `.6b` (impl pending); frontier → `.6b`.** Design-detail leaf, no source change
  (a `DEVELOPMENT_NOTES.md` entry + the tree split). Grounded decision `0014` in the real emitter (the
  `to_sv_with_modules` section template; the **reuse of `render_gate_function_body`**
  as the task body) and resolved all five points: the output-var + passthrough
  integration; gen-time `src/ir/task_emit.rs` + `Module.task_emit_gates`
  (function-emit predicate plus exclusion of the sibling projections);
  `task automatic` decl + `always_comb` call + assign-RHS swap;
  `Config::task_emit_prob` config-file-only default `0.0`;
  `num_emitted_combinational_tasks` metric (schema `1.9→1.10`) +
  `tool_matrix --task-emit-gate` / `saw_combinational_task_emit`. Prior: **`.5`
  landed — picked the THIRD structured surface
  (`task`); decision `0014`; frontier → `.6`.** Design/decision leaf, no source
  change. At a no-active-frontier boundary the owner directed *"pick any tree and
  roll"*; I autonomously selected `task` (the recorded leading candidate from
  decision `0013`). The third surface is a default-off, valid-by-construction
  combinational `task automatic` emit-projection of a single combinational gate
  (the decision `0012` single-gate parallel, but a procedural `task` with an
  `output` arg called from `always_comb`). Empirically grounded clean across
  Verilator `-Wall` + both Yosys + Icarus (both the direct-output and the
  output-var passthrough forms). Discipline / opt-in `task_emit_prob` /
  `saw_combinational_task_emit` gate; split `.5`/`.6`/`.7+`. Prior: **`.4b.3`
  landed — the user-facing closeout; the
  SECOND structured surface (the `generate for` loop) is delivered end-to-end;
  `.4b.3` / `.4b` / `.4` all close; the lane returns to no-active-frontier
  (open-ended).** Docs-only / DUT byte-identical: a `## The second surface: a
  generate for loop` section in `book/src/structured-emission.md` (byte-verified
  seed-12 before/after; the `{N{x}}` 1-bit-lane rule; the wider-lane exclusion;
  the `function_emit` mutual exclusion; the `gi = gi + 1` form; metric + gate) +
  the `generate_loop_emit_prob` knob entry in `book/src/knobs.md` /
  `USER_GUIDE.md` / README + the KM how-to card `generate-loop-emit` (39 facts /
  309 keys). `mdbook build` + `check_knowledge_map` + `check_memory_architecture`
  + `cargo test --test book_examples` 3/3 green. Prior: **`.4b.2b` landed — the
  repo-owned `tool_matrix --generate-loop-gate`; `.4b.2` closes; frontier →
  `.4b.3` (the user-facing closeout).** `src/bin/tool_matrix.rs` gains
  `--generate-loop-gate` +
  `ScenarioSet::GenerateLoopSweep` + `build_generate_loop_sweep_scenarios` +
  `ModuleReport.emitted_generate_loop` + `saw_generate_loop_emit` +
  `MatrixReport.generate_loop_gate` + 5 proofs + 6 fixture updates; README +
  USER_GUIDE + CODEBASE_ANALYSIS gate entries. Banked clean
  `anvil-generate-loop-gate-r1` (3 scenarios / 12 modules / 8 emitting a
  loop / `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). No schema
  bump (harness-only); snapshots 6/6 byte-identical; `cargo test --bin
  tool_matrix` 63. Prior: **`.4b.2a` landed — the `num_emitted_generate_loops`
  metric + introspection schema `1.8 → 1.9`; `.4b.2` split into `.4b.2a` (done) +
  `.4b.2b` (the `tool_matrix` gate, frontier).** `Metrics::num_emitted_generate_loops`
  (`= m.generate_loop_gates.len()`) surfaced in introspection `module_metrics` ⇒
  `SCHEMA_VERSION` `1.8→1.9` (the metric bumps; the `.4b.1` knob rode the version).
  Bumped all current-output schema refs (9 test assertions + schema doc + README +
  USER_GUIDE + 5 book example JSONs + the CODEBASE_ANALYSIS envelope line);
  historical landing attributions left intact. Lib proof; default-off / DUT
  byte-identical (snapshots 6/6, lib 478); end-to-end introspect default `0` /
  forced `50`. Prior: **`.4b.1` landed — the `generate for` loop live
  surface; `.4b` split into `.4b.1` (done) + `.4b.2` (gate + metric) + `.4b.3`
  (docs closeout); frontier → `.4b.2`.** Live emitter change:
  `Config::generate_loop_emit_prob` (default `0.0`, config-file-only) +
  `Module.generate_loop_gates` + new `src/ir/generate_loop.rs`
  (`annotate_generate_loop_gates`, candidate = a `{N{x}}` **1-bit-lane**
  replication `Concat` excluding function-emit marks) + two guarded gen-time
  call-site rolls (after function_emit) + the `to_sv_with_modules`
  `generate_loop_gate` accessor + `render_generate_loop_block` + the
  generate-block section + the assign-loop inline-replication suppression + 9 lib
  proofs. Increment form `gi = gi + 1` (portable; `gi++` not retired). No schema
  bump (default-off prob-knob precedent; the `.4b.2` metric bumps `1.8→1.9`).
  Default-off / DUT byte-identical (snapshots 6/6; lib 477); forced
  `generate_loop_emit_prob=1.0` sweep clean across Verilator `--lint-only`
  (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus (`anvil-gl-r1/`, 5 seeds,
  62–168 loops each). Prior: **`.4a` landed — the `generate for` loop impl
  design-detail; `.4` split into `.4a` (done) + `.4b` (impl pending); frontier →
  `.4b`.** Design-detail leaf, no source change (a `DEVELOPMENT_NOTES.md` entry +
  the tree split). Grounded decision `0013` in the real emitter — `render_gate`'s
  existing `{N{x}}` replication predicate (`Concat`, all-same-NodeId, `sv.rs:1159`)
  is the index-regular source; the `function_emit.rs`/`soft_union.rs` gen-time
  `annotate_*` + `Module` `BTreeSet<NodeId>` marker is the mechanism — and resolved
  all five `.4a` points: first-cut selection = a `{N{x}}` **1-bit-lane**
  replication `Concat` (excluding function-emit marks, run after function-emit);
  gen-time `src/ir/generate_loop.rs annotate_generate_loop_gates` +
  `Module.generate_loop_gates`; a `genvar <wire>__gi` / `generate for` block +
  assign-loop `continue` suppression; `Config::generate_loop_emit_prob`
  config-file-only default `0.0` byte-identical (a `num_emitted_generate_loops`
  metric in `.4b` bumps schema `1.8→1.9`); `tool_matrix --generate-loop-gate` /
  `saw_generate_loop_emit` (full Verilator + both Yosys plan). Flagged the
  gate-shape replication-availability risk for `.4b`. Self-checks clean. Prior:
  **`.3` landed — picked the SECOND structured
  surface, a `generate for` loop emit-projection; decision `0013`.** By owner
  steer (*"structured emission: next surface"* → `generate`): a default-off,
  valid-by-construction `generate for` loop projecting an existing `{N{x}}`
  replication (index-regular by construction), over `task` [leading future, also
  clean for simple comb void tasks], `interface`/`modport` [weak Yosys synth], and
  constant-predicate `generate if` [dead untaken branch]. Empirically grounded:
  Verilator `-Wall` + both Yosys + Icarus accept `generate for` clean; DUT emitter
  has no generate today; frontend lane has `generate if`. Split `.3` (done) + `.4`
  (impl; pre-split `.4a`/`.4b`) + future `.5+`. Frontier → `.4`. Design/decision
  leaf, no source change; self-checks clean. Prior: **`.2b.2c` landed — the
  user-facing closeout; the first structured surface is delivered end-to-end and
  `.2`/`.2b`/`.2b.2` all close**. New `How It Works` book chapter `book/src/structured-emission.md`
  (byte-verified seed-42 before/after; single-gate rule; `Slice`/structured
  exclusions; duplicate-operand positional params; combinational-only) + the
  `function_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` /
  README "Current CLI truth" (documented accurately as a config-file-only knob)
  + the Knowledge Map how-to card `combinational-function-emit` (KM 36→37 facts /
  272→286 keys). Docs-only / DUT byte-identical. `mdbook build` + `check_knowledge_map`
  + `check_memory_architecture` + `cargo test --test book_examples` 3/3 all green.
  The tree stays `active` as an open-ended lane with **no current frontier**;
  future surfaces (`task`/nested `generate`/`interface`/`modport`) are `.3+`,
  each its own decision when picked. Nothing retired. Prior: **`.2b.2b` landed** —
  the repo-owned `tool_matrix --function-emit-gate`: `ScenarioSet::FunctionEmitSweep` +
  `build_function_emit_sweep_scenarios` (comb-only `function_emit_prob=1.0` × 3
  strategies) + `ModuleReport.emitted_combinational_function` SV-text detection +
  `saw_combinational_function_emit` coverage fact + early-return gap enforcement +
  5 cargo-portable proofs; banked clean `anvil-function-emit-gate-r1` (3
  scenarios / 12 modules / 608 emitted functions / `coverage_gaps=[]` / `12/0`
  Verilator + both Yosys + Icarus); default-off / DUT byte-identical, snapshots
  6/6; **frontier → `.2b.2c`** the user-facing closeout. Prior: **`.2b.2` pre-split
  + `.2b.2a` landed** — `.2b.2` split into `.2b.2a` (metric + schema), `.2b.2b` (the `tool_matrix` gate, **frontier**), `.2b.2c` (book/USER_GUIDE/KM/README closeout). `.2b.2a` added `Metrics::num_emitted_combinational_functions` (`= function_emit_gates.len()`) ⇒ introspection schema MINOR bump `1.7 → 1.8` (the metric bumps; the `.2b.1` knob rode the version); 468 lib tests / snapshots 6/6 / mdbook all green; default-off / DUT byte-identical. Prior: **`.2b.1` live surface** — the first richer-structured emit surface goes live: `Config::function_emit_prob` + `Module.function_emit_gates` + new `src/ir/function_emit.rs` `annotate_function_emit_gates` (gen-time mark, the `soft_union.rs` precedent) + two generator call-site rolls (after soft_union) + `to_sv_with_modules` `<wire>__f` `function automatic` decl/positional-body/call rendering + 9 lib proofs. `Slice` excluded from the first cut (`-Wall UNUSEDSIGNAL` on a full-width param; still emitted inline, nothing retired; slice-aware projection = follow-up). No schema bump (default-off prob-knob precedent). Default-off / DUT byte-identical (snapshots 6/6); forced `function_emit_prob=1.0` sweep clean across Verilator `--lint-only` + both Yosys modes + Icarus (`anvil-fe-r2/`). Frontier → `.2b.2` (the repo-owned gate + metric + coverage fact + book/USER_GUIDE/KM closeout). Prior: `.2a` design-detail; `.1` design — decision `0012`.)
- Owner: repo-local workflow
- Note: registered `proposed` by owner roadmap steering (`2026-06-15`) as a named
  sibling of `SV-VERSION-TARGETING`; **activated `2026-06-16`** by explicit owner
  directive selecting this lane next.

## Goal

Broaden ANVIL's emitted SystemVerilog surface beyond today's flat
module/`always`/instance shape into richer **structured** constructs —
synthesizable, valid-by-construction — to give downstream tools more legal
structural variety to ingest: e.g. `function` / `task` bodies, `interface` /
`modport` boundaries, and nested / multi-level `generate` constructs. Each is a
new legal interaction surface (ROADMAP steering gap 1), not whole-module
behaviour.

## Non-Goals

- No generate-then-filter; every structured construct is valid-by-construction
  (`feedback_rules_first_generation`).
- No default output change until a construct is proven downstream-clean and
  opt-in (`feedback_never_retire_strategies`).
- Not whole-module specification / functional correctness (structure-first per
  ROADMAP steering gap 4).

## Acceptance Criteria

- Each landed structured surface is rules-first, opt-in / default byte-identical
  where it could change output, and proven downstream-clean (Verilator + both
  Yosys modes, and Icarus where applicable).
- Live docs + book + a Knowledge Map fact per durable surface.
- Every leaf committed through `COMMIT.md` with its leaf id.

## Task Tree

- ID: `STRUCTURED-EMISSION-EXPANSION`
  Status: `active`
  Goal: `Richer structured synthesizable SV surfaces (functions / generate / tasks / interfaces), valid-by-construction. NINE surfaces delivered end-to-end: combinational function automatic (.1+.2), generate for loop (.3+.4), combinational task automatic (.5+.6), the wider-lane generate for part-select (.7+.8, decision 0015), the multi-gate-cone function automatic (.9+.10, decision 0016), the multi-output combinational task automatic (.11+.12 incl. the wider k>2 deepening .13, decision 0025), the procedural always_comb if/else projection of a 2:1 Mux (.14+.15, decision 0027), the procedural always_comb if/else if priority chain of a plain CaseMux (.16+.17, decision 0028), and the procedural always_comb if/else if MASKED priority chain of a wildcard CasezMux (.18+.19, decision 0029). Further future surfaces (nested-multi-level generate / interface-modport) remain .20+, each its own decision; the tree stays active with no current frontier.`
  Children: `STRUCTURED-EMISSION-EXPANSION.1`, `STRUCTURED-EMISSION-EXPANSION.2`, `STRUCTURED-EMISSION-EXPANSION.3`, `STRUCTURED-EMISSION-EXPANSION.4`, `STRUCTURED-EMISSION-EXPANSION.5`, `STRUCTURED-EMISSION-EXPANSION.6`, `STRUCTURED-EMISSION-EXPANSION.7`, `STRUCTURED-EMISSION-EXPANSION.8`, `STRUCTURED-EMISSION-EXPANSION.9`, `STRUCTURED-EMISSION-EXPANSION.10`, `STRUCTURED-EMISSION-EXPANSION.11`, `STRUCTURED-EMISSION-EXPANSION.12`, `STRUCTURED-EMISSION-EXPANSION.13`, `STRUCTURED-EMISSION-EXPANSION.14`, `STRUCTURED-EMISSION-EXPANSION.15`, `STRUCTURED-EMISSION-EXPANSION.16`, `STRUCTURED-EMISSION-EXPANSION.17`, `STRUCTURED-EMISSION-EXPANSION.18`, `STRUCTURED-EMISSION-EXPANSION.19`

- ID: `STRUCTURED-EMISSION-EXPANSION.1`
  Status: `done`
  Goal: `Design/decision leaf: inventory candidate structured surfaces (function/task, interface/modport, nested generate), pick the first concrete synthesizable + downstream-clean one, define its valid-by-construction discipline + opt-in knob + downstream gate, and split the tree — before any code.`
  Acceptance: `A decision record naming the first surface, its construction discipline, and its downstream gate; no source change; self-checks clean.`
  Result: `Decision 0012. The first richer-structured surface is a default-off, opt-in, valid-by-construction combinational function automatic emitted as a behaviour-preserving projection of an existing combinational cone: a selected Gate node + its fan-in (stopping at the output_support support-leaf boundary — primary inputs / flop Qs / instance outputs / constants) rendered as function automatic logic[W-1:0] <name>(...) whose parameter list is the cone's support leaves and whose body is the straight-line evaluation of the cone's internal gates, returning the root; the use site becomes a call. Chosen over interface/modport (weak/version-inconsistent Yosys synth support ⇒ fails the both-Yosys-modes-clean bar) and nested generate (bigger emitter blast radius) and task (procedural/multi-output — a combinational function is the simpler first cut). Discipline: rules-first (wraps an already-valid cone; selection at construction time, never generate-then-filter); default-off function_emit_prob (default 0.0) ⇒ byte-identical, snapshots untouched; no new IR node / no new computed truth (the soft_union/aggregate emit-projection precedent). Downstream gate: a repo-owned gate proving Verilator + both Yosys modes + Icarus accept the emitted functions warning-clean, gated on a saw_combinational_function_emit coverage fact. Rejected: interface/modport first, nested generate first, task first, a semantic IR Function node, generate-then-filter, changing the default. Split into .1 (done) + .2 (impl) + future kinds (.3+: task, nested generate, interface/modport). Pre-split .2 → .2a (design-detail) + .2b (impl).`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.2`
  Status: `done`
  Goal: `Implement the first structured surface (the combinational function automatic emit-projection) per decision 0012: the function_emit_prob knob + the rules-first cone selection + the emitter rendering (function automatic decl + call site) + the downstream-clean gate + book/USER_GUIDE/KM. Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.2a`, `STRUCTURED-EMISSION-EXPANSION.2b`
  Result: `Done (closed by .2b.2c, 2026-06-16). The combinational function automatic emit-projection is delivered end-to-end: the function_emit_prob knob + Module.function_emit_gates + the gen-time annotate_function_emit_gates selection + the to_sv_with_modules <wire>__f decl/positional-body/call rendering (.2b.1), the num_emitted_combinational_functions metric + introspection schema 1.8 (.2b.2a), the repo-owned tool_matrix --function-emit-gate downstream-clean gate (.2b.2b, banked anvil-function-emit-gate-r1), and the book/USER_GUIDE/README/KM user-facing closeout (.2b.2c). Default-off / DUT byte-identical throughout (snapshots 6/6). Nothing retired.`

- ID: `STRUCTURED-EMISSION-EXPANSION.2a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground the combinational function automatic surface in the real src/emit/sv.rs to_sv_with_modules + the soft_union.rs / aggregate_layout emit-projection precedents + src/config.rs. Pin: (1) the cone-selection rule (which Gate nodes qualify; size/depth bounds so the function is non-trivial yet bounded; how it stays rules-first); (2) whether selection is a generation-time annotation (the soft_union.rs / aggregate_layout precedent — likely, so the IR carries the choice deterministically and emission projects it) or a pure emit-time pass; (3) the function signature + body rendering (parameter list = the cone's support leaves; local decls vs single return expr; width/logic typing); (4) the function_emit_prob knob semantics + default 0.0 byte-identical contract; (5) the downstream-gate scenario shape (saw_combinational_function_emit). DEVELOPMENT_NOTES design-detail entry + the .2b impl shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the five points grounded in real code; tree split recorded; no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES design-detail entry resolves all five points, grounded in a fresh read of src/emit/sv.rs (to_sv_with_modules gate-emission loop + build_names/node_ref/render_gate/param_width_decl_w), src/ir/soft_union.rs + Module.soft_union_slice_gates (the gen-time-annotation precedent), and the aggregate_layout projection. (1) First-cut cone selection = the MINIMAL cone: wrap ONE selected Node::Gate as a function automatic of its DIRECT operands (operands are already module wires/literals ⇒ zero sharing/scoping hazard; the multi-level-cone body with private-internal locals is a recorded follow-up). Candidate = a non-structured (not CaseMux/CasezMux/ForFold), non-soft_union-marked Gate with >= 1 operand; selection rules-first at gen time. (2) Gen-time annotation (the soft_union.rs precedent): a new src/ir/function_emit.rs annotate_function_emit_gates(m, rng, prob) rolls gen_bool(prob) per candidate into a new Module.function_emit_gates: BTreeSet<NodeId> (emitter-surface annotation only — flat IR/validators/CSE/canonical_signature untouched); call-site guard on prob > 0.0 ⇒ default byte-identical. (3) Signature = function automatic logic[W-1:0] <wire>__f(positional input logic[Wi-1:0] ai,...); body = op over the positional param names (a render_gate-parallel positional variant — positional, not node-id-mapped, to handle duplicate operands); call site = assign <wire> = <wire>__f(node_ref(o0),...); behaviour-preserving by construction. (4) Config::function_emit_prob (default 0.0) beside aggregate_prob/soft_union_slice_prob ⇒ default byte-identical, snapshots untouched; surfaced in dump-config/introspect (a Config-field schema MINOR bump, confirmed in .2b). (5) Downstream gate = Verilator + both Yosys modes + Icarus warning-clean on a saw_combinational_function_emit fact (+ a num_emitted_combinational_functions metric), shape in .2b.2. Pre-split .2b → .2b.1 (the live surface: knob + annotation + Module field + emitter rendering + lib proofs + Verilator lint) + .2b.2 (the repo-owned gate + metric + coverage fact + book/USER_GUIDE/KM). Rejected: multi-level cone body in the first cut, a pure emit-time pass, node-id operand→param mapping.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.2b`
  Status: `done`
  Goal: `Implement the .2a design: the function_emit_prob knob, the rules-first single-gate selection (gen-time annotation src/ir/function_emit.rs + Module.function_emit_gates), the function automatic emitter rendering (decl + positional-param body + call site) in to_sv_with_modules, lib proofs (behaviour-preserving + selected-by-construction + default-off byte-identical + CSE/canonical-signature untouched), the downstream-clean gate (Verilator + both Yosys modes + Icarus + the saw_combinational_function_emit fact + a num_emitted_combinational_functions metric), and book/USER_GUIDE/KM closeout. Default-off / DUT byte-identical (snapshots untouched).`
  Children: `STRUCTURED-EMISSION-EXPANSION.2b.1`, `STRUCTURED-EMISSION-EXPANSION.2b.2`
  Result: `Done (closed by .2b.2c, 2026-06-16). All of .2b.1 (live surface), .2b.2a (metric + schema 1.8), .2b.2b (the tool_matrix gate), and .2b.2c (docs closeout) complete. Default-off / DUT byte-identical.`

- ID: `STRUCTURED-EMISSION-EXPANSION.2b.1`
  Status: `done`
  Goal: `The live first-cut surface: Config::function_emit_prob (default 0.0, serde default) + Module.function_emit_gates: BTreeSet<NodeId> + src/ir/function_emit.rs annotate_function_emit_gates(m, rng, prob) (collect non-structured/non-soft_union Gate candidates, roll gen_bool(prob), mark) + the generator call-site roll (guarded prob > 0.0) + the to_sv_with_modules rendering (a function automatic decl section + positional-param body via a render_gate positional variant + the call-site assign) + lib proofs (a marked gate emits a behaviour-preserving function + call; default-off byte-identical; the mark leaves CSE/canonical_module_signature untouched) + a forced-knob Verilator --lint-only spot-check. Default-off / DUT byte-identical (snapshots 6/6).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new function_emit proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced function_emit_prob=1.0 sample lints clean under Verilator. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Config::function_emit_prob (default 0.0, default_function_emit_prob() serde default; added to the Default impl + the 0.0..=1.0 validation list) + Module.function_emit_gates: BTreeSet<NodeId> (Default-empty; emitter-surface annotation only — flat IR / validators / CSE / canonical_module_signature untouched, disjoint from soft_union_slice_gates) + new src/ir/function_emit.rs annotate_function_emit_gates(m, rng, prob) (gen-time mark; the soft_union.rs precedent; rolls gen_bool(prob) per qualifying candidate; skips param_env modules) + call-site rolls in BOTH generate_module and generate_design guarded on prob > 0.0, run AFTER the soft_union pass (so union soft marks are excluded) + src/emit/sv.rs rendering: a function automatic decl section (after the wire decls, before the gate assigns) emitting per marked gate function automatic logic[W-1:0] <wire>__f(input logic[Wi-1:0] a0,...); <wire>__f = <op over a0..a{n-1}>; endfunction, and a call-site substitution making the marked gate's assign become assign <wire> = <wire>__f(<operand refs>). Helpers: function_emit_gate (marked + defensively-revalidated lookup), render_gate_function_body (positional behaviour-preserving counterpart of render_gate), render_gate_function_decl, render_gate_function_call. FIRST-CUT SCOPING REFINEMENT: Slice EXCLUDED from candidacy — a forced function_emit_prob=1.0 verilator -Wall sweep flagged UNUSEDSIGNAL on every slice_*__f param (a bit-select reads only a sub-range of its operand, so a full-width param leaves bits unused); Slice still emits inline (NOTHING RETIRED), a slice-aware projection that passes only src[hi:lo] is a recorded follow-up. All other ops use operands in full and are warning-clean. NO schema bump (default-off prob-knob precedent: soft_union/aggregate/memory/fsm/multi_clock all rode the existing schema_version via #[serde(default)]; only the sv_version enum took a dedicated 1.1->1.2 bump; introspect schema tests stay green at 1.7). 9 lib proofs (mark/skip/structured/slice/soft-union/param-env exclusions + identity-and-node-count-untouched + end-to-end emit + duplicate-operand positional params).`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 467 passed / 2 ignored (incl. 9 new function_emit proofs; introspect schema_version 1.7 + umbrella DUT-byte-identical still green); cargo test --test snapshots 6/6 byte-identical (default-off). Forced function_emit_prob=1.0 sweep (5 seeds: 1/7/42/100/2024, 830-1299 functions each, banked anvil-fe-r2/): Verilator --lint-only 5/5 CLEAN (repo bar), 0 __f-param -Wall warnings (slice fix resolved every change-introduced warning; residual -Wall UNUSEDSIGNAL on ordinary gate wires is pre-existing — the function-emit-OFF baseline has 20), Yosys without-abc 5/5 + with-abc 5/5, Icarus iverilog -g2012 5/5 CLEAN.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.2b.2`
  Status: `done`
  Goal: `The repo-owned downstream gate + closeout for the combinational function automatic surface: a num_emitted_combinational_functions metric + a saw_combinational_function_emit coverage fact + a tool_matrix gate proving Verilator + both Yosys modes + Icarus accept the emitted functions warning-clean + book/USER_GUIDE/KM/README closeout. Default-off / DUT byte-identical. Pre-split (2026-06-16) into .2b.2a (metric + schema bump) + .2b.2b (the tool_matrix gate + coverage fact) + .2b.2c (docs closeout) — the metric is a Metrics field surfaced in introspection (schema MINOR bump, like 1.0->1.1 bisimulation_flops_merged); the tool_matrix gate is a large, fragile change (flag + ScenarioSet + config builder + coverage fact + detection + merge + gap enforcement + many ModuleReport/Cli test fixtures) that warrants its own focused slice; the book chapter + USER_GUIDE + KM + README CLI-truth entry are the user-facing closeout.`
  Children: `STRUCTURED-EMISSION-EXPANSION.2b.2a`, `STRUCTURED-EMISSION-EXPANSION.2b.2b`, `STRUCTURED-EMISSION-EXPANSION.2b.2c`
  Result: `Done (closed by .2b.2c, 2026-06-16). .2b.2a (metric + introspection schema 1.8), .2b.2b (the repo-owned tool_matrix --function-emit-gate, banked clean), and .2b.2c (book/knobs/USER_GUIDE/README/KM closeout) all complete. Default-off / DUT byte-identical.`

- ID: `STRUCTURED-EMISSION-EXPANSION.2b.2a`
  Status: `done`
  Goal: `The num_emitted_combinational_functions metric: add Metrics::num_emitted_combinational_functions (usize, #[serde(default)]) computed in metrics::compute() as m.function_emit_gates.len(); it surfaces in introspection module_metrics (the SCHEMA-DERIVED projection), so bump the introspection schema MINOR 1.7 -> 1.8 (SCHEMA_VERSION const + the 9 "1.7" test assertions in src/introspect/mod.rs + src/mcp/mod.rs + the docs/AGENT_INTROSPECTION_SCHEMA.md changelog/§7 lines). A lib proof that a module with marked function_emit_gates reports the count. Default-off / DUT byte-identical (a post-hoc Metrics field changes no emitted RTL; snapshots untouched).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the metric proof + the schema_version 1.8 assertions; cargo test --test snapshots 6/6 byte-identical; the schema doc records the 1.7 -> 1.8 additive MINOR bump. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metrics::num_emitted_combinational_functions: usize (#[serde(default)]) added to src/metrics.rs, computed in metrics::compute() as m.function_emit_gates.len() (a post-hoc structural count of an emitter-surface annotation; reads 0 by default, the configured count when function_emit_prob fired). Surfaced in introspection module_metrics (Metrics is the exact serde projection), so SCHEMA_VERSION bumped 1.7 -> 1.8 in src/introspect/mod.rs. The metric BUMPS the schema (new derived Metrics field — the 1.0->1.1 bisimulation_flops_merged precedent) whereas the .2b.1 knob did NOT (default-off prob-knob rides request.knobs via #[serde(default)]). Bumped all current-output schema refs to 1.8: the 9 schema_version assertions (src/introspect/mod.rs + src/mcp/mod.rs), the schema doc (1.7->1.8 changelog entry + the defines/lockstep/checklist lines), README (--introspect + analyze), USER_GUIDE (--introspect), the 5 book agent-mcp.md example JSONs, and the CODEBASE_ANALYSIS envelope line (which had drifted, frozen at 1.4). Historical "landed at schema X" attributions left intact. Lib proof metrics_count_emitted_combinational_functions (unmarked 0, marked 1).`
  Verification: `cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 468 passed / 2 ignored (the new metric proof + all schema_version assertions green at 1.8); cargo test --test snapshots 6/6 byte-identical (default-off; metric changes no RTL); end-to-end --introspect: default seed => schema_version 1.8 + num_emitted_combinational_functions 0; forced function_emit_prob=1.0 => 1.8 + 1256; mdbook build book OK.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.2b.2b`
  Status: `done`
  Goal: `The repo-owned tool_matrix gate: a saw_combinational_function_emit coverage fact + a --function-emit-gate flag (or a ScenarioSet) forcing function_emit_prob=1.0 over comb-only DUTs across the three construction strategies + a ModuleReport.emitted_combinational_function detection (from emitted SV or num_emitted_combinational_functions) + coverage-gap enforcement, proving Verilator + both Yosys modes + Icarus accept the emitted functions warning-clean. Bank a clean report. Default-off / DUT byte-identical. Template: --signoff-knob-sweep-gate; precedent for emitted-construct detection: the soft_union emitted_soft_union_overlay / saw_sv_version_2023_soft_union_upopt path. (Large, fragile change — many ModuleReport/Cli test fixtures must gain the new field.) Forced-sweep evidence already banked at anvil-fe-r2/ (5 seeds, 3 tools, both Yosys modes).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; the repo-owned gate is banked clean (Verilator + both Yosys + Icarus) with saw_combinational_function_emit lit and coverage_gaps=[]; snapshots 6/6 byte-identical; committed through COMMIT.md with the leaf id.`
  Result: `Done. src/bin/tool_matrix.rs gains the repo-owned --function-emit-gate, templated on --signoff-knob-sweep-gate (scaffolding) + the union soft up-opt (emitted-construct detection). New: --function-emit-gate CLI flag + ScenarioSet::FunctionEmitSweep + MatrixReport.function_emit_gate (wired into select_scenario_set [mutually exclusive], derive_run_plan [4 units/scenario floor + fail_on_coverage_gap], build_scenarios, scenario_set_slug, artifact_kind_slug). build_function_emit_sweep_scenarios + function_emit_focus_config: one comb-only single-module DUT (share_heavy_comb_only_config-shaped: node-id + e-graph, flop_prob = 0.0) with function_emit_prob = 1.0 across all three construction strategies (3 scenarios). ModuleReport.emitted_combinational_function (#[serde(default)]) set in materialize_prepared_module from prepared.sv_text.contains("function automatic") (mirrors emitted_soft_union_overlay). CoverageSummary.saw_combinational_function_emit lit in summarize_coverage when an emitted-function module is accepted by Verilator success AND a non-empty clean Yosys vec (a synthesizable function is universally accepted, so unlike the Verilator-only union soft up-opt the gate runs the full tool plan; Icarus, when --iverilog-compile is set, rides the ToolSummary::any_failed bail); merged in merge_coverage; enforced by an early-return arm in compute_coverage_gaps after the universal construction-strategy coverage (so no broad-motif richness leaks in). 5 cargo-portable proofs + the new field threaded through 6 ModuleReport fixtures. clippy::explicit_counter_loop fixed by switching the builder to .enumerate(). No schema bump (harness-only). Default function_emit_prob = 0.0 emission byte-identical (snapshots 6/6). Frontier -> .2b.2c.`
  Verification: `cargo check --bin tool_matrix clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --bin tool_matrix 58 passed / 1 ignored (incl. 5 new function-emit gate proofs); cargo test --lib 468 passed / 2 ignored (unchanged — harness-only); cargo test --test snapshots 6/6 byte-identical. Repo-owned downstream bank anvil-function-emit-gate-r1 (./target/release/tool_matrix --function-emit-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 608 emitted functions / coverage_gaps = [] / saw_combinational_function_emit = true / Verilator 12/0 / Yosys without-abc 12/0 / Yosys with-abc 12/0 / Icarus compile 12/0; all 12 modules emitted_combinational_function = true.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.2b.2c`
  Status: `done`
  Goal: `The user-facing closeout: a book chapter (or section) on structured emission / the combinational function automatic surface (under "How It Works" or "Reference") with examples; the USER_GUIDE function_emit_prob knob entry; the README "Current CLI truth" knob entry; and a Knowledge Map card if a durable how-to is warranted (decision 0012 already carries answers:). Default-off / DUT byte-identical (docs-only).`
  Acceptance: `book builds (mdbook build book); USER_GUIDE + README updated; KM regenerated + check_knowledge_map clean; self-checks clean; committed through COMMIT.md with the leaf id.`
  Result: `Done. New "How It Works" book chapter book/src/structured-emission.md (added to SUMMARY.md after factorization.md): the concept (emit-time projection of an already-valid cone, the soft_union/aggregate precedent), a byte-verified seed-42 before/after example (function_emit_prob 0.0 -> 1.0 adds the add_0__f decl + rewrites only that gate's assign to a call; everything else byte-identical), the single-gate first-cut rule, the Slice/structured-selector exclusions (Slice = -Wall UNUSEDSIGNAL on a full-width param; nothing retired), duplicate-operand positional params (concat_0__f(case_mux_0, case_mux_0)), combinational-only (flop Q is a leaf), the why-this-surface-first rationale, and the metric + tool_matrix --function-emit-gate proof. A skip-sentinelled repro bash block (config-file edit; not the default one-liner). function_emit_prob knob entry added to the canonical knob reference book/src/knobs.md (new "### Structured emission" subsection after the SystemVerilog-version subsection), USER_GUIDE.md (after the soft_union_slice_prob config-knob section), and the README "Current CLI truth" (a dedicated config-file-knob bullet before the tool_matrix --function-emit-gate gate bullet) — all documenting it accurately as a config-file-only knob (no CLI flag, like soft_union_slice_prob/aggregate_prob; the .2b.2b gate README/USER_GUIDE entries already landed). New Knowledge Map how-to card docs/knowledge/combinational-function-emit.md (id combinational-function-emit) with how-to question keys distinct from decision 0012's conceptual keys + a validated reverify command (dump-config -> set function_emit_prob=1.0 + comb-only -> generate -> grep "function automatic" -> verilator --lint-only). KM regenerated (36 -> 37 facts, 272 -> 286 question keys). Docs-only / DUT byte-identical (no source touched). With this leaf, .2b.2 / .2b / .2 all close: the first structured surface (the combinational function automatic emit-projection) is delivered end-to-end. The tree stays active as an open-ended lane with no current frontier; future surfaces (task / nested generate / interface/modport) are .3+, each its own decision when picked. Nothing retired.`
  Verification: `mdbook build book clean (HTML written, no broken-link warnings); bash knowledge-map/scripts/gen_knowledge_map.sh (37 facts / 286 keys) + bash knowledge-map/scripts/check_knowledge_map.sh OK (facts valid, ids unique, map in sync); bash scripts/check_memory_architecture.sh all invariants hold (0012 indexed); cargo test --test book_examples 3/3 (skip_sentinels_have_reasons + every_runnable_book_bash_block_succeeds green — the new repro block correctly skipped). Docs-only: no src/ touched, so cargo check/clippy/fmt unaffected; the seed-42 before/after and the seed-11 reverify were byte-verified against the release binary (function_emit_prob 0.0 vs 1.0 diff = exactly the add_0__f decl + the one assign; reverify emits 10 functions, Verilator clean).`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.3`
  Status: `done`
  Goal: `Design/decision leaf for the SECOND structured surface (owner steer: "structured emission: next surface" -> generate): re-confirm the candidate ranking (task / nested generate / interface-modport) with current tool evidence, pick the next concrete synthesizable + downstream-clean surface, define its valid-by-construction discipline + opt-in knob + downstream gate, and split the tree — before any code.`
  Acceptance: `A decision record naming the second surface, its construction discipline, and its downstream gate; an empirical tool-acceptance grounding; no source change; self-checks clean (mdbook + check_knowledge_map + check_memory_architecture). Committed through COMMIT.md with the leaf id.`
  Result: `Decision 0013. The second richer-structured surface is a default-off, opt-in, valid-by-construction generate for loop emitted as a behaviour-preserving projection of an existing REPLICATED construction — leading source = a GateOp::Concat of the {N{x}} form (an N-fold replication ANVIL already builds, e.g. assign concat_1 = {11{or_0}};), which is index-regular by construction, rendered as genvar gi; generate for (gi=0; gi<N; gi++) begin : <label> assign <wire>[gi] = <x>; end endgenerate (the unrolled loop == the inline replication). First cut = single-level generate for (the minimal faithful loop, the single-gate-function parallel); nested/multi-level generate = follow-up. Grounding (empirical, this session): the DUT emitter has NO generate/genvar today (src/emit/sv.rs); the frontend lane already emits generate if (src/frontend/mod.rs); a representative generate-for lane unroll + a replication->generate-for projection are accepted warning-clean by Verilator 5.046 -Wall + both repo Yosys modes + Icarus iverilog -g2012. Chosen over task (ALSO clean for simple combinational void tasks on this toolchain — so 0012's "weak task synth" is, precisely, a multi-output/side-effecting caution; task is the leading FUTURE candidate, .5+, not retired), interface/modport (still weak/inconsistent Yosys synth), and generate-if-only (constant predicate => dead untaken branch, lower DUT value; frontend lane already has it). Discipline: rules-first (marks an already-valid replication node at construction time; never generate-then-filter); default-off generate_loop_emit_prob (proposed name, default 0.0) => byte-identical, snapshots untouched; no new IR node / no new whole-module behaviour (the soft_union/aggregate/function_emit emit-projection precedent). Downstream gate: a repo-owned tool_matrix gate (templated on --function-emit-gate) proving Verilator + both Yosys modes + Icarus accept the emitted loops warning-clean, gated on a saw_generate_loop_emit coverage fact. Rejected: task first, interface/modport first, generate-if first, nested/multi-level generate in the first cut, a semantic IR generate node, generate-then-filter, changing the default. Split into .3 (done) + .4 (impl) + future (.5+: task [leading], nested/multi-level generate, interface/modport). Pre-split .4 -> .4a (design-detail) + .4b (impl) when picked. KM card structured-emission-second-surface-generate-loop (decision carries answers:).`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.4`
  Status: `done`
  Goal: `Implement the second structured surface (the generate for loop emit-projection) per decision 0013: the generate_loop_emit_prob knob + the rules-first replication-node selection + the emitter rendering (genvar + generate for + call-site suppression of the inline replication assign) + the downstream-clean gate (saw_generate_loop_emit) + book/USER_GUIDE/KM. Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.4a`, `STRUCTURED-EMISSION-EXPANSION.4b`
  Result: `Done (closed by .4b.3, 2026-06-16). The second structured surface — the generate for loop emit-projection of a {N{x}} 1-bit-lane replication (decision 0013) — is delivered end-to-end: .4a (design-detail) + .4b.1 (live surface: generate_loop_emit_prob knob + Module.generate_loop_gates + src/ir/generate_loop.rs + the to_sv_with_modules rendering + 9 lib proofs) + .4b.2a (num_emitted_generate_loops metric + introspection schema 1.9) + .4b.2b (the repo-owned tool_matrix --generate-loop-gate, banked anvil-generate-loop-gate-r1) + .4b.3 (book/knobs/USER_GUIDE/README/KM closeout). Default-off / DUT byte-identical throughout (snapshots 6/6). Nothing retired.`

- ID: `STRUCTURED-EMISSION-EXPANSION.4a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0013's generate for loop surface in the real src/emit/sv.rs to_sv_with_modules + the {N{x}} replication source (the render_gate Concat predicate) + the function_emit.rs / soft_union.rs gen-time-annotation precedents + src/config.rs. Pin: (1) the replication-node selection rule (which Concats qualify; index-regularity); (2) gen-time annotation (Module.generate_loop_gates) vs emit-time; (3) the genvar / generate for rendering + inline-assign suppression; (4) the generate_loop_emit_prob knob semantics (default 0.0 byte-identical); (5) the saw_generate_loop_emit downstream-gate shape. DEVELOPMENT_NOTES design-detail entry + the .4b impl shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the five points grounded in real code; tree split recorded; no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES design-detail entry resolves all five points, grounded in a fresh read of src/emit/sv.rs (render_gate's Concat replication predicate at sv.rs:1159 — operands.len() >= 2 && operands.iter().all(same NodeId) ⇒ {N{x}}; the to_sv_with_modules function-decl section template; build_names/node_ref/param_width_decl_w), src/ir/function_emit.rs + src/ir/soft_union.rs (the gen-time-annotation precedent + the function_emit_gate defensive re-check), src/gen/mod.rs (the two guarded call-site rolls), src/config.rs (default_function_emit_prob / validation list), and src/ir/mod.rs (pub mod registration). (1) First-cut selection = a {N{x}} replication Concat with a 1-BIT LANE (operands all the same NodeId, lane width == 1 ⇒ W == N ⇒ assign <wire>[gi] = <x> is byte-faithful); the common one-hot {W{sel}} broadcast idiom. Wider-lane part-select = recorded follow-up (nothing retired). Mutual exclusion with function_emit (which accepts Concat): run generate-loop annotation AFTER function_emit, exclude m.function_emit_gates (the soft_union→function_emit "later pass excludes earlier marks" precedent). (2) Gen-time annotation: new src/ir/generate_loop.rs annotate_generate_loop_gates(m, rng, prob) + Module.generate_loop_gates: BTreeSet<NodeId> (emitter-surface annotation only — flat IR / validators / CSE / canonical_module_signature untouched; param_env modules skipped); two guarded call-site rolls (generate_module + generate_design). (3) Rendering: a generate_loop_gate(m, idx) defensive accessor + a new generate-block section after the function-decl section emitting genvar <wire>__gi; generate for (<wire>__gi=0; <gi> < N; <gi>++) begin : <wire>__gen assign <wire>[<gi>] = <x>; end endgenerate; the per-gate assign loop continues past a marked gate to suppress the inline {N{x}} assign. gi++ probed clean; gi=gi+1 fallback. (4) Config::generate_loop_emit_prob (default 0.0, default_generate_loop_emit_prob serde default + Default + 0.0..=1.0 validation), config-file-only (no CLI flag, the function_emit_prob precedent) ⇒ default byte-identical, snapshots untouched; no introspection schema bump for the knob (rides request.knobs); a num_emitted_generate_loops metric in .4b would bump 1.8→1.9 (the .2b.2a precedent). (5) Downstream gate = tool_matrix --generate-loop-gate + ScenarioSet::GenerateLoopSweep (comb-only function-emit-gate parallel) + ModuleReport.emitted_generate_loop SV-text detection + saw_generate_loop_emit fact (Verilator + both Yosys, full plan — a generate for is universally synthesizable, unlike the Verilator-only union soft up-opt) + early-return gap enforcement; flagged the load-bearing gate-shape risk (the corpus must actually emit {N{x}} 1-bit replications — the one-hot mux-mask idiom — verified via the banked forced sweep). .4b impl shape recorded (single slice, or pre-split .4b.1 live / .4b.2 gate+metric / .4b.3 closeout if too broad). Rejected: wider-lane part-select first cut, pure emit-time pass, new IR Generate node, changing the default.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.4b`
  Status: `done`
  Goal: `Implement the .4a design: the generate_loop_emit_prob knob + Module.generate_loop_gates + src/ir/generate_loop.rs + the emitter rendering + lib proofs (.4b.1) + the repo-owned tool_matrix --generate-loop-gate + the num_emitted_generate_loops metric + saw_generate_loop_emit (.4b.2) + book/USER_GUIDE/README/KM closeout (.4b.3). Default-off / DUT byte-identical (snapshots untouched).`
  Children: `STRUCTURED-EMISSION-EXPANSION.4b.1`, `STRUCTURED-EMISSION-EXPANSION.4b.2`, `STRUCTURED-EMISSION-EXPANSION.4b.3`
  Result: `Done (closed by .4b.3, 2026-06-16). All of .4b.1 (live surface), .4b.2 (.4b.2a metric + schema 1.9 + .4b.2b the tool_matrix gate), and .4b.3 (docs closeout) complete. The generate for loop emit-projection is delivered end-to-end and downstream-clean (banked anvil-generate-loop-gate-r1). Default-off / DUT byte-identical.`

- ID: `STRUCTURED-EMISSION-EXPANSION.4b.1`
  Status: `done`
  Goal: `The live first-cut surface: Config::generate_loop_emit_prob (default 0.0, serde default) + Module.generate_loop_gates: BTreeSet<NodeId> + src/ir/generate_loop.rs annotate_generate_loop_gates(m, rng, prob) (collect {N{x}} 1-bit-lane replication Concat candidates excluding function_emit marks, roll gen_bool(prob), mark) + the two guarded generator call-site rolls (after function_emit) + the to_sv_with_modules generate_loop_gate accessor + render_generate_loop_block + the generate-block section + the assign-loop inline-replication suppression + lib proofs (a marked gate emits a behaviour-preserving generate for + the inline {N{x}} suppressed; default-off byte-identical; the mark leaves CSE/canonical_module_signature untouched) + a forced-knob Verilator/Yosys/Icarus spot-check. Default-off / DUT byte-identical (snapshots 6/6).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new generate_loop proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced generate_loop_emit_prob=1.0 sample lints clean under Verilator + both Yosys + Icarus. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Config::generate_loop_emit_prob (default 0.0, default_generate_loop_emit_prob() serde default; added to the Default impl + the 0.0..=1.0 validation list) + Module.generate_loop_gates: BTreeSet<NodeId> (Default-empty; emitter-surface annotation only — flat IR / validators / CSE / canonical_module_signature untouched, disjoint from function_emit_gates) + new src/ir/generate_loop.rs annotate_generate_loop_gates(m, rng, prob) (gen-time mark; the function_emit.rs precedent; candidate = a GateOp::Concat of the {N{x}} form — >= 2 operands all the same NodeId — with a 1-BIT LANE so result width == N and assign <wire>[gi] = <x> is byte-faithful; excludes function_emit_gates + soft_union_slice_gates; skips param_env modules) + call-site rolls in BOTH generate_module and generate_design guarded on prob > 0.0, run AFTER the function_emit pass (so function-emit marks are excluded) + src/emit/sv.rs rendering: a generate-block section (after the function-decl section, before the gate assigns) emitting per marked gate genvar <wire>__gi; generate for (<wire>__gi = 0; <wire>__gi < N; <wire>__gi = <wire>__gi + 1) begin : <wire>__gen assign <wire>[<wire>__gi] = <x>; end endgenerate, and the per-gate assign loop continues past a marked gate so the inline assign <wire> = {N{x}}; is suppressed. Helpers: generate_loop_gate (marked + defensively-revalidated lookup returning (lane, N)), render_generate_loop_block. INCREMENT FORM: gi = gi + 1 (the maximally-portable form; decision 0013 rendered gi++, .4a recorded gi=gi+1 as the portable fallback — implemented the fallback; verified clean; nothing retired). NO schema bump (default-off prob-knob precedent: the .2b.1 function_emit_prob knob also rode the existing schema_version via #[serde(default)]; the .4b.2 num_emitted_generate_loops metric bumps 1.8→1.9). 9 lib proofs (mark/skip single-operand/non-replication/wide-lane/function-emit-excluded/param-env + identity-and-node-count-untouched + end-to-end emit). 1-bit-lane replications are the common one-hot {W{sel}} mux-mask idiom: a forced generate_loop_emit_prob=1.0 default-config probe lit a generate for on 27/30 seeds.`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 477 passed / 2 ignored (incl. 9 new generate_loop proofs; introspect schema_version 1.8 + umbrella DUT-byte-identical still green); cargo test --test snapshots 6/6 byte-identical (default-off). Forced generate_loop_emit_prob=1.0 sweep (5 seeds 1-5, 62-168 loops each, banked anvil-gl-r1/): Verilator --lint-only 5/5 rc=0 / 0 warnings (repo bar), -Wall ON-vs-OFF delta = 0 (change adds no new warnings; residual -Wall UNUSEDSIGNAL is pre-existing, identical ON and OFF), Yosys without-abc 5/5, with-abc 5/5, Icarus iverilog -g2012 5/5.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.4b.2`
  Status: `done`
  Goal: `The repo-owned downstream gate + metric for the generate for loop surface. Pre-split (2026-06-16) into .4b.2a (the num_emitted_generate_loops metric + introspection schema bump 1.8→1.9 — done) + .4b.2b (the tool_matrix --generate-loop-gate + saw_generate_loop_emit coverage fact + ModuleReport.emitted_generate_loop detection + early-return gap enforcement — done). Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.4b.2a`, `STRUCTURED-EMISSION-EXPANSION.4b.2b`
  Result: `Done (closed by .4b.2b, 2026-06-16). .4b.2a (metric + introspection schema 1.9) + .4b.2b (the repo-owned tool_matrix --generate-loop-gate, banked clean anvil-generate-loop-gate-r1) both complete. Default-off / DUT byte-identical.`

- ID: `STRUCTURED-EMISSION-EXPANSION.4b.2a`
  Status: `done`
  Goal: `The num_emitted_generate_loops metric: add Metrics::num_emitted_generate_loops (usize, #[serde(default)]) computed in metrics::compute() as m.generate_loop_gates.len(); it surfaces in introspection module_metrics (the SCHEMA-DERIVED projection), so bump the introspection schema MINOR 1.8 → 1.9 (SCHEMA_VERSION const + the schema_version test assertions in src/introspect/mod.rs + src/mcp/mod.rs + the docs/AGENT_INTROSPECTION_SCHEMA.md changelog/§7 lines + README/USER_GUIDE/book current-output refs + the CODEBASE_ANALYSIS envelope line). A lib proof that a module with marked generate_loop_gates reports the count. Default-off / DUT byte-identical (a post-hoc Metrics field changes no emitted RTL; snapshots untouched).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the metric proof + the schema_version 1.9 assertions; cargo test --test snapshots 6/6 byte-identical; the schema doc records the 1.8 → 1.9 additive MINOR bump. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metrics::num_emitted_generate_loops: usize (#[serde(default)]) added to src/metrics.rs, computed in metrics::compute() as m.generate_loop_gates.len() (a post-hoc structural count of an emitter-surface annotation; reads 0 by default, the configured count when generate_loop_emit_prob fired). Surfaced in introspection module_metrics (Metrics is the exact serde projection), so SCHEMA_VERSION bumped 1.8 → 1.9 in src/introspect/mod.rs. The metric BUMPS the schema (new derived Metrics field — the 1.7→1.8 num_emitted_combinational_functions precedent) whereas the .4b.1 knob did NOT (default-off prob-knob rides request.knobs via #[serde(default)]). Bumped all current-output schema refs to 1.9: the 9 schema_version assertions (2 in src/introspect/mod.rs + 7 in src/mcp/mod.rs), the schema doc (1.8→1.9 changelog entry + the defines/checklist lines), README (--introspect + analyze), USER_GUIDE (--introspect), the 5 book agent-mcp.md example JSONs, and the CODEBASE_ANALYSIS envelope line. Historical "landed at schema X" attributions left intact (README/USER_GUIDE num_emitted_combinational_functions @ 1.8; sv-version @ 1.2; the schema-doc 1.7→1.8 changelog entry). Lib proof metrics_count_emitted_generate_loops (unmarked 0, marked 1).`
  Verification: `cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 478 passed / 2 ignored (the new metric proof + all schema_version assertions green at 1.9); cargo test --test snapshots 6/6 byte-identical (default-off; metric changes no RTL); end-to-end --introspect: default seed ⇒ schema_version 1.9 + num_emitted_generate_loops 0; forced generate_loop_emit_prob=1.0 ⇒ 1.9 + 50; mdbook build book OK.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.4b.2b`
  Status: `done`
  Goal: `The repo-owned tool_matrix gate: a saw_generate_loop_emit coverage fact + a --generate-loop-gate flag + ScenarioSet::GenerateLoopSweep + build_generate_loop_sweep_scenarios (a replication-rich comb-only DUT forcing generate_loop_emit_prob=1.0 across the three construction strategies — must actually emit {N{x}} 1-bit replications; the share-heavy comb config with one-hot mux-mask broadcasts is the source) + a ModuleReport.emitted_generate_loop detection (SV-text contains "generate"/"genvar", #[serde(default)]) + coverage-gap enforcement (early-return arm in compute_coverage_gaps), proving Verilator + both Yosys modes + Icarus accept the emitted loops warning-clean. Bank a clean report (anvil-generate-loop-gate-r1). Default-off / DUT byte-identical. Template: --function-emit-gate; the new field threaded through the ModuleReport fixtures.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; the repo-owned gate is banked clean (Verilator + both Yosys + Icarus) with saw_generate_loop_emit lit and coverage_gaps=[]; snapshots 6/6 byte-identical; committed through COMMIT.md with the leaf id.`
  Result: `Done. src/bin/tool_matrix.rs gains the repo-owned --generate-loop-gate, templated on --function-emit-gate (.2b.2b). New: --generate-loop-gate CLI flag + ScenarioSet::GenerateLoopSweep + MatrixReport.generate_loop_gate (wired into select_scenario_set [mutually exclusive], derive_run_plan [GENERATE_LOOP_SWEEP_MIN_UNITS_PER_SCENARIO=4 units/scenario floor + fail_on_coverage_gap], build_scenarios, scenario_set_slug "generate-loop-sweep", artifact_kind_slug "module"). build_generate_loop_sweep_scenarios + generate_loop_focus_config: one comb-only single-module DUT (function_emit_focus_config-shaped: node-id + e-graph, flop_prob = 0.0) with generate_loop_emit_prob = 1.0 across all three construction strategies (3 scenarios). ModuleReport.emitted_generate_loop (#[serde(default)]) set in materialize_prepared_module from prepared.sv_text.contains("generate"). CoverageSummary.saw_generate_loop_emit lit in summarize_coverage when an emitted-loop module is accepted by Verilator success AND a non-empty clean Yosys vec (a generate for is universally synthesizable like a function, so the gate runs the full tool plan; Icarus rides ToolSummary::any_failed); merged in merge_coverage; enforced by an early-return arm in compute_coverage_gaps after the universal construction-strategy coverage. 5 cargo-portable proofs + the new field threaded through 6 ModuleReport fixtures + the test_cli default. No schema bump (harness-only). Default generate_loop_emit_prob = 0.0 emission byte-identical (snapshots 6/6). Closes .4b.2 / frontier -> .4b.3.`
  Verification: `cargo check --bin tool_matrix clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --bin tool_matrix 63 passed / 1 ignored (incl. 5 new generate-loop gate proofs); cargo test --test snapshots 6/6 byte-identical (harness-only). Repo-owned downstream bank anvil-generate-loop-gate-r1 (--generate-loop-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 8 emitting a generate loop / coverage_gaps = [] / saw_generate_loop_emit = true / Verilator 12/0 / Yosys without-abc 12/0 / Yosys with-abc 12/0 / Icarus compile 12/0.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.4b.3`
  Status: `done`
  Goal: `The user-facing closeout: extend the How It Works book chapter book/src/structured-emission.md with the generate for loop surface (byte-verified before/after; the {N{x}} 1-bit-lane rule; the wider-lane exclusion; the gi=gi+1 form) + the generate_loop_emit_prob knob entry in book/src/knobs.md / USER_GUIDE.md / README "Current CLI truth" (config-file-only knob) + a Knowledge Map how-to card if warranted (decision 0013 already carries answers:). Default-off / DUT byte-identical (docs-only).`
  Acceptance: `book builds (mdbook build book); USER_GUIDE + README updated; KM regenerated + check_knowledge_map clean; self-checks clean; cargo test --test book_examples 3/3; committed through COMMIT.md with the leaf id.`
  Result: `Done. book/src/structured-emission.md gains a "## The second surface: a generate for loop" section (the index-regular {N{x}} source rationale; a BYTE-VERIFIED seed-12 before/after — the inline assign concat_0 = {5{slice_0}}; becomes the genvar/generate for block, everything else byte-identical; the 1-bit-lane qualification rule + the wider-lane part-select exclusion [nothing retired] + the function_emit mutual exclusion; the gi = gi + 1 increment note; the num_emitted_generate_loops metric @ schema 1.9 + the tool_matrix --generate-loop-gate proof; a skip-sentinelled repro bash block) + the chapter intro updated to note generate is now live. The generate_loop_emit_prob knob entry added to book/src/knobs.md (the ### Structured emission subsection, beside function_emit_prob), USER_GUIDE.md (after the function_emit_prob config-knob bullet; intro pluralised), and the README "Current CLI truth" (a config-file-only knob bullet after the function_emit_prob bullet). New Knowledge Map how-to card docs/knowledge/generate-loop-emit.md (id generate-loop-emit) with how-to question keys distinct from decision 0013's conceptual keys + a validated reverify command (dump-config -> set generate_loop_emit_prob=1.0 + small comb shape -> generate seed 12 -> grep "generate" -> verilator --lint-only). KM regenerated (38 -> 39 facts, 296 -> 309 question keys). The book example is byte-verified downstream-clean (Verilator -Wall with the matching filename + both Yosys + Icarus). Docs-only / DUT byte-identical (no source touched). With this leaf, .4b.3 / .4b / .4 all close: the second structured surface (the generate for loop emit-projection) is delivered end-to-end. The tree stays active as an open-ended lane with no current frontier; future surfaces (task / nested generate / interface/modport) are .5+, each its own decision when picked. Nothing retired.`
  Verification: `mdbook build book clean (HTML written, no broken-link warnings); bash knowledge-map/scripts/gen_knowledge_map.sh (39 facts / 309 keys) + bash knowledge-map/scripts/check_knowledge_map.sh OK (facts valid, ids unique, map in sync); bash scripts/check_memory_architecture.sh all invariants hold (0013 indexed); cargo test --test book_examples 3/3 (skip_sentinels_have_reasons + every_runnable_book_bash_block_succeeds green — the new repro block correctly skip-sentinelled). Docs-only: no src/ touched, so cargo check/clippy/fmt unaffected; the seed-12 before/after was byte-verified against the release binary (generate_loop_emit_prob 0.0 vs 1.0 diff = exactly the {5{slice_0}} replication becoming the genvar/generate for block) and the example lints clean under verilator --lint-only -Wall (matching filename) + both Yosys + Icarus.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.5`
  Status: `done`
  Goal: `Design/decision leaf for the THIRD structured surface (the leading future candidate from decision 0013: task): re-confirm the candidate ranking with current tool evidence, pick the next concrete synthesizable + downstream-clean surface, define its valid-by-construction discipline + opt-in knob + downstream gate, and split the tree — before any code.`
  Acceptance: `A decision record naming the third surface, its construction discipline, and its downstream gate; an empirical tool-acceptance grounding; no source change; self-checks clean (mdbook + check_knowledge_map + check_memory_architecture). Committed through COMMIT.md with the leaf id.`
  Result: `Decision 0014. The third richer-structured surface is a default-off, opt-in, valid-by-construction combinational task automatic emitted as a behaviour-preserving projection of a single combinational gate — the exact parallel of decision 0012's combinational function, but a procedural task with an output argument (called from always_comb) rather than a value-returning function. For a marked gate <wire> = op(o0,o1,…) of width W: task automatic <wire>__t(output logic [W-1:0] o, input logic [Wi-1:0] a0, …); o = a0 op a1 …; endtask + (minimal-blast-radius form) logic [W-1:0] <wire>__tv; always_comb <wire>__t(<wire>__tv, <operand refs>); assign <wire> = <wire>__tv; — so the existing <wire> net is driven from the task output, downstream refs unchanged. First cut = single-gate operand task (the decision 0012 single-gate parallel; zero sharing/scoping hazard). Grounding (empirical, this session): a combinational task automatic called from always_comb is accepted warning-clean by Verilator 5.046 -Wall + both repo Yosys modes + Icarus iverilog -g2012, in BOTH the direct-output form and the output-var + passthrough-assign minimal-blast-radius form. Chosen over nested/multi-level generate (deeper variant of an already-shipped surface; more emitter surgery) and interface/modport (still weak/inconsistent Yosys synth). task was already the recorded leading future candidate (decision 0013). Discipline: rules-first (mark an already-valid gate; never generate-then-filter), default-off task_emit_prob (proposed; default 0.0) ⇒ byte-identical / snapshots untouched, no new IR node / no new whole-module behaviour (the function_emit/generate_loop/soft_union precedent); mutually exclusive with the sibling projections; combinational only; structured selectors + Slice excluded (same reasons as function_emit); nothing retired. Downstream gate: tool_matrix --task-emit-gate (templated on --function-emit-gate) proving Verilator + both Yosys modes + Icarus accept the tasks warning-clean, gated on a saw_combinational_task_emit fact. Rejected: interface/modport first, nested generate first, multi-output/side-effecting task in the first cut, multi-gate-cone task body, a semantic IR Task node, generate-then-filter, changing the default. Split into .5 (done) + .6 (impl; pre-split .6a design-detail + .6b impl) + future (.7+: nested/multi-level generate, interface/modport, richer tasks). KM card structured-emission-third-surface-combinational-task (decision carries answers:).`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.6`
  Status: `done`
  Goal: `Implement the third structured surface (the combinational task automatic emit-projection) per decision 0014: the task_emit_prob knob + the rules-first single-gate selection (gen-time annotation + Module.task_emit_gates, excluding the sibling projections) + the emitter rendering (task automatic decl + the always_comb call + the output-var passthrough) + the downstream-clean gate (saw_combinational_task_emit) + the num_emitted_combinational_tasks metric + book/USER_GUIDE/KM. Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.6a`, `STRUCTURED-EMISSION-EXPANSION.6b`
  Result: `Done (closed by .6b.3, 2026-06-16). The third structured surface — the combinational task automatic emit-projection (decision 0014) — is delivered end-to-end: .6a (design-detail) + .6b.1 (live surface: task_emit_prob knob + Module.task_emit_gates + src/ir/task_emit.rs + the to_sv_with_modules task section reusing render_gate_function_body + 11 lib proofs) + .6b.2a (num_emitted_combinational_tasks metric + introspection schema 1.10) + .6b.2b (the repo-owned tool_matrix --task-emit-gate, banked anvil-task-emit-gate-r1) + .6b.3 (book/knobs/USER_GUIDE/README/KM closeout). Default-off / DUT byte-identical throughout (snapshots 6/6). Nothing retired.`

- ID: `STRUCTURED-EMISSION-EXPANSION.6a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0014's combinational task automatic surface in the real src/emit/sv.rs to_sv_with_modules (the function-decl / generate-block sections + the per-gate assign loop) + the function_emit.rs / generate_loop.rs gen-time-annotation precedents + src/config.rs / src/gen/mod.rs. Pin: (1) the net-vs-var integration; (2) gen-time annotation (Module.task_emit_gates) + candidate predicate; (3) the task automatic decl + body (reuse render_gate_function_body) + always_comb call rendering + suppression; (4) the task_emit_prob knob; (5) the saw_combinational_task_emit gate + num_emitted_combinational_tasks metric. DEVELOPMENT_NOTES design-detail entry + the .6b impl shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the five points grounded in real code; tree split recorded; no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES design-detail entry resolves all five points, grounded in a fresh read of src/emit/sv.rs (the to_sv_with_modules function-decl + generate-block sections as the structural template; the per-gate assign loop continue pattern; the REUSE of render_gate_function_body verbatim as the task body), src/ir/function_emit.rs + src/ir/generate_loop.rs (the gen-time-annotation chain), src/gen/mod.rs (the guarded call-site rolls), src/config.rs (default + validation), src/ir/mod.rs (pub mod registration). (1) Net-vs-var = the output-var + passthrough-assign form (keep <wire> a net, add logic <wire>__tv, always_comb <wire>__t(<wire>__tv, …), change the gate's assign RHS to <wire>__tv — only the gate's own drive changes, wire-decl section uniform, the function_emit parallel); <wire>-as-var rejected for the first cut (touches the wire-decl section). One always_comb per task gate. (2) Gen-time src/ir/task_emit.rs annotate_task_emit_gates(m, rng, prob) + Module.task_emit_gates: BTreeSet<NodeId>; candidate = the SAME predicate as function_emit (ordinary combinational Gate, not structured/Slice, ≥1 operand) PLUS exclusion of function_emit_gates + generate_loop_gates + soft_union_slice_gates; runs AFTER generate_loop (later pass excludes earlier marks); param_env skipped. (3) task_emit_gate accessor + a task automatic <wire>__t(output logic [W-1:0] o, input …); o = render_gate_function_body(op, widths); endtask decl + logic <wire>__tv; always_comb <wire>__t(<wire>__tv, <operand refs>); + the assign-RHS swap to <wire>__tv (positional args handle duplicate operands). (4) Config::task_emit_prob (default 0.0, config-file-only) ⇒ byte-identical, no schema bump for the knob. (5) num_emitted_combinational_tasks metric ⇒ schema 1.9→1.10; tool_matrix --task-emit-gate + ScenarioSet::TaskEmitSweep + ModuleReport.emitted_combinational_task (sv_text.contains("task automatic")) + saw_combinational_task_emit (Verilator + both Yosys, full plan). .6b impl shape recorded (pre-split .6b.1 live / .6b.2 metric+gate / .6b.3 docs per the .4b precedent). Rejected: <wire>-as-var first cut, multi-output/side-effecting task, multi-gate-cone body, a new IR Task node, changing the default.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.6b`
  Status: `done`
  Goal: `Implement the .6a design: Config::task_emit_prob (default 0.0) + Module.task_emit_gates + src/ir/task_emit.rs (annotate_task_emit_gates + the candidate predicate excluding the sibling projections) + the two guarded gen-time call-site rolls (after generate_loop) + the to_sv_with_modules task_emit_gate accessor + the task automatic decl (body via render_gate_function_body) + the logic <wire>__tv var + the always_comb call + the assign-RHS swap + lib proofs + the num_emitted_combinational_tasks metric (schema 1.9→1.10) + the repo-owned tool_matrix --task-emit-gate + ModuleReport.emitted_combinational_task + saw_combinational_task_emit + book/USER_GUIDE/KM. Default-off / DUT byte-identical (snapshots untouched). Pre-split into .6b.1 (live surface) + .6b.2 (metric + gate) + .6b.3 (docs closeout) per the .4b precedent.`
  Children: `STRUCTURED-EMISSION-EXPANSION.6b.1`, `STRUCTURED-EMISSION-EXPANSION.6b.2`, `STRUCTURED-EMISSION-EXPANSION.6b.3`
  Result: `Done (closed by .6b.3, 2026-06-16). All of .6b.1 (live surface), .6b.2 (.6b.2a metric + schema 1.10 + .6b.2b the tool_matrix gate), and .6b.3 (docs closeout) complete. The combinational task automatic emit-projection is delivered end-to-end and downstream-clean (banked anvil-task-emit-gate-r1). Default-off / DUT byte-identical.`

- ID: `STRUCTURED-EMISSION-EXPANSION.6b.1`
  Status: `done`
  Goal: `The live first-cut surface: Config::task_emit_prob (default 0.0, serde default) + Module.task_emit_gates: BTreeSet<NodeId> + src/ir/task_emit.rs annotate_task_emit_gates(m, rng, prob) (collect the function-emit candidate set — non-structured/non-Slice Gate with >= 1 operand — excluding function_emit_gates/generate_loop_gates/soft_union_slice_gates, roll gen_bool(prob), mark) + the two guarded generator call-site rolls (after generate_loop) + the to_sv_with_modules task_emit_gate accessor + render_gate_task_decl (task automatic <wire>__t(output logic [W-1:0] o, input ...); o = render_gate_function_body; endtask) + render_gate_task_call (logic [W-1:0] <wire>__tv; always_comb <wire>__t(<wire>__tv, <refs>);) + the gate-assign-loop passthrough assign <wire> = <wire>__tv; + lib proofs (a marked gate emits a behaviour-preserving task + always_comb call + passthrough; default-off byte-identical; the mark leaves CSE/canonical_module_signature untouched) + a forced-knob Verilator/Yosys/Icarus spot-check. Default-off / DUT byte-identical (snapshots 6/6).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new task_emit proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced task_emit_prob=1.0 sample lints clean under Verilator + both Yosys + Icarus. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Config::task_emit_prob (default 0.0, default_task_emit_prob() serde default; added to the Default impl + the 0.0..=1.0 validation list) + Module.task_emit_gates: BTreeSet<NodeId> (Default-empty; emitter-surface annotation only — flat IR / validators / CSE / canonical_module_signature untouched, disjoint from function_emit_gates/generate_loop_gates/soft_union_slice_gates) + new src/ir/task_emit.rs annotate_task_emit_gates(m, rng, prob) (gen-time mark; the function_emit.rs precedent; candidate = the function-emit candidate set PLUS exclusion of the three sibling projections; skips param_env modules) + call-site rolls in BOTH generate_module and generate_design guarded on prob > 0.0, run AFTER the generate_loop pass (so the sibling marks are excluded) + src/emit/sv.rs rendering: a task section (after the generate-loop section) emitting per marked gate task automatic <wire>__t(output logic [W-1:0] o, input logic [Wi-1:0] a0, ...); o = <op over a0..a{n-1}>; endtask (render_gate_task_decl, body REUSES render_gate_function_body verbatim) + logic [W-1:0] <wire>__tv; always_comb <wire>__t(<wire>__tv, <operand refs>); (render_gate_task_call), and the gate-assign loop rewrites the marked gate's assign to the passthrough assign <wire> = <wire>__tv;. Helpers: task_emit_gate (marked + defensively-revalidated lookup, mirrors function_emit_gate), render_gate_task_decl, render_gate_task_call. Output-var + passthrough integration (the .6a first cut; <wire> stays a net; <wire>-as-var rejected). NO schema bump (default-off prob-knob precedent: function_emit_prob/generate_loop_emit_prob also rode the existing schema_version via #[serde(default)]; the .6b.2 num_emitted_combinational_tasks metric bumps 1.9→1.10). 11 lib proofs (mark/prob-0/structured/Slice/each-sibling-exclusion/param-env + identity-and-node-count-untouched + end-to-end emit shape + duplicate-operand positional params). Frontier -> .6b.2.`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 489 passed / 2 ignored (incl. 11 new task_emit proofs; introspect schema_version 1.9 + umbrella DUT-byte-identical still green); cargo test --test snapshots 6/6 byte-identical (default-off). Forced task_emit_prob=1.0 sweep (5 seeds: 1/7/42/100/2024, 4-39 tasks each, banked anvil-te-r1/): Verilator --lint-only 5/5 CLEAN (repo bar) + -Wall ON-vs-OFF delta = 0 (the task projection adds no new warnings), Yosys without-abc 5/5 + with-abc 5/5, Icarus iverilog -g2012 5/5 CLEAN. (Tools: Verilator 5.046, Yosys 0.64, iverilog.)`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.6b.2`
  Status: `active`
  Goal: `The repo-owned downstream gate + metric for the combinational task automatic surface. Pre-split per the .4b.2 precedent into .6b.2a (the num_emitted_combinational_tasks metric = m.task_emit_gates.len() + introspection schema bump 1.9→1.10) + .6b.2b (the tool_matrix --task-emit-gate + ScenarioSet::TaskEmitSweep + ModuleReport.emitted_combinational_task SV-text detection ("task automatic") + saw_combinational_task_emit coverage fact + early-return gap enforcement, templated on --function-emit-gate / --generate-loop-gate; banked clean Verilator + both Yosys + Icarus). Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.6b.2a`, `STRUCTURED-EMISSION-EXPANSION.6b.2b`
  Result: `Done (closed by .6b.2b, 2026-06-16). .6b.2a (the num_emitted_combinational_tasks metric + introspection schema 1.10) + .6b.2b (the repo-owned tool_matrix --task-emit-gate, banked clean anvil-task-emit-gate-r1) both complete. Default-off / DUT byte-identical.`

- ID: `STRUCTURED-EMISSION-EXPANSION.6b.2a`
  Status: `done`
  Goal: `The num_emitted_combinational_tasks metric: add Metrics::num_emitted_combinational_tasks (usize, #[serde(default)]) computed in metrics::compute() as m.task_emit_gates.len(); it surfaces in introspection module_metrics (the SCHEMA-DERIVED projection), so bump the introspection schema MINOR 1.9 → 1.10 (SCHEMA_VERSION const + the schema_version assertions in src/introspect/mod.rs + src/mcp/mod.rs + the docs/AGENT_INTROSPECTION_SCHEMA.md changelog/version lines + README/USER_GUIDE current-output refs + the 5 book/src/agent-mcp.md example JSONs + the CODEBASE_ANALYSIS envelope line). A lib proof that a module with marked task_emit_gates reports the count. Default-off / DUT byte-identical (a post-hoc Metrics field changes no emitted RTL; snapshots untouched).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the metric proof + the schema_version 1.10 assertions; cargo test --test snapshots 6/6 byte-identical; the schema doc records the 1.9 → 1.10 additive MINOR bump. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metrics::num_emitted_combinational_tasks: usize (#[serde(default)]) added to src/metrics.rs, computed in metrics::compute() as m.task_emit_gates.len() (a post-hoc structural count of an emitter-surface annotation; reads 0 by default, the configured count when task_emit_prob fired). Surfaced in introspection module_metrics (Metrics is the exact serde projection), so SCHEMA_VERSION bumped 1.9 → 1.10 in src/introspect/mod.rs. The metric BUMPS the schema (new derived Metrics field — the 1.8→1.9 num_emitted_generate_loops precedent) whereas the .6b.1 knob did NOT (default-off prob-knob rides request.knobs via #[serde(default)]). MINOR is an integer, so 1.9 → 1.10 (ten), not a decimal — recorded in the SCHEMA_VERSION doc comment + the schema-doc changelog. Bumped all current-output schema refs to 1.10: the 9 schema_version assertions (2 in src/introspect/mod.rs + 7 in src/mcp/mod.rs), the schema doc (1.9→1.10 changelog entry + the early-example/defines/checklist lines), README (--introspect + analyze), USER_GUIDE (--sv-version --introspect row), the 5 book agent-mcp.md example JSONs, and the CODEBASE_ANALYSIS envelope line. Historical "landed at schema X" attributions left intact (README/USER_GUIDE num_emitted_generate_loops @ 1.9; num_emitted_combinational_functions @ 1.8; sv-version @ 1.2; the schema-doc 1.8→1.9 changelog entry). Lib proof metrics_count_emitted_combinational_tasks (unmarked 0, marked 1).`
  Verification: `cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 490 passed / 2 ignored (the new metric proof + all schema_version assertions green at 1.10); cargo test --test snapshots 6/6 byte-identical (default-off; metric changes no RTL); end-to-end --introspect: default seed ⇒ schema_version 1.10 + num_emitted_combinational_tasks 0; forced task_emit_prob=1.0 (seed 42) ⇒ 1.10 + 39; mdbook build book OK.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.6b.2b`
  Status: `done`
  Goal: `The repo-owned tool_matrix gate: a saw_combinational_task_emit coverage fact + a --task-emit-gate flag + ScenarioSet::TaskEmitSweep + build_task_emit_sweep_scenarios (one comb-only task_emit_prob=1.0 DUT forcing the task projection across the three construction strategies) + a ModuleReport.emitted_combinational_task detection (SV-text contains "task automatic", #[serde(default)]) + coverage-gap enforcement (early-return arm in compute_coverage_gaps), proving Verilator + both Yosys modes + Icarus accept the emitted tasks warning-clean. Bank a clean report (anvil-task-emit-gate-r1). Default-off / DUT byte-identical. Template: --function-emit-gate / --generate-loop-gate; the new field threaded through the ModuleReport fixtures + the test_cli default.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; the repo-owned gate is banked clean (Verilator + both Yosys + Icarus) with saw_combinational_task_emit lit and coverage_gaps=[]; snapshots 6/6 byte-identical; committed through COMMIT.md with the leaf id.`
  Result: `Done. src/bin/tool_matrix.rs gains the repo-owned --task-emit-gate, templated on --generate-loop-gate (.4b.2b). New: --task-emit-gate CLI flag + ScenarioSet::TaskEmitSweep + MatrixReport.task_emit_gate (wired into select_scenario_set [mutually exclusive], derive_run_plan [TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO=4 units/scenario floor + fail_on_coverage_gap], build_scenarios, scenario_set_slug "task-emit-sweep", artifact_kind_slug "module"). build_task_emit_sweep_scenarios + task_emit_focus_config: one comb-only single-module DUT (function_emit_focus_config-shaped: node-id + e-graph, flop_prob = 0.0) with task_emit_prob = 1.0 across all three construction strategies (3 scenarios). ModuleReport.emitted_combinational_task (#[serde(default)]) set in materialize_prepared_module from prepared.sv_text.contains("task automatic"). CoverageSummary.saw_combinational_task_emit lit in summarize_coverage when an emitted-task module is accepted by Verilator success AND a non-empty clean Yosys vec (a combinational task is universally synthesizable like a function, so the gate runs the full tool plan; Icarus rides ToolSummary::any_failed); merged in merge_coverage; enforced by an early-return arm in compute_coverage_gaps after the universal construction-strategy coverage. 5 cargo-portable proofs + the new field threaded through 6 ModuleReport fixtures + the test_cli default. No schema bump (harness-only). Default task_emit_prob = 0.0 emission byte-identical (snapshots 6/6). Closes .6b.2 / frontier -> .6b.3.`
  Verification: `cargo check --bin tool_matrix clean; cargo clippy --bin tool_matrix -- -D warnings clean; cargo fmt --all --check clean; cargo test --bin tool_matrix 68 passed / 1 ignored (incl. 5 new task-emit gate proofs); cargo test --test snapshots 6/6 byte-identical (harness-only). Repo-owned downstream bank anvil-task-emit-gate-r1 (--task-emit-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 12 emitting a task / coverage_gaps = [] / saw_combinational_task_emit = true / Verilator 12/0 / Yosys without-abc 12/0 / Yosys with-abc 12/0 / Icarus compile 12/0; all 12 modules emitted_combinational_task = true.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.6b.3`
  Status: `done`
  Goal: `The user-facing closeout: extend the How It Works book chapter book/src/structured-emission.md with the task automatic surface (byte-verified before/after; the single-gate rule; the output-var passthrough form; the always_comb call; the metric + gate) + the task_emit_prob knob entry in book/src/knobs.md / USER_GUIDE.md / README "Current CLI truth" (config-file-only knob) + a Knowledge Map how-to card if warranted (decision 0014 already carries answers:). Default-off / DUT byte-identical (docs-only).`
  Acceptance: `book builds (mdbook build book); USER_GUIDE + README updated; KM regenerated + check_knowledge_map clean; self-checks clean; cargo test --test book_examples 3/3; committed through COMMIT.md with the leaf id.`
  Result: `Done. book/src/structured-emission.md gains a "## The third surface: a combinational task automatic" section (the function-surface parallel; a BYTE-VERIFIED seed-1 before/after — the inline assign shr_0 = i_2 >> 2'h3; becomes the task automatic shr_0__t(...) decl + logic shr_0__tv; + always_comb shr_0__t(shr_0__tv, i_2, 2'h3); + the passthrough assign shr_0 = shr_0__tv;, everything else byte-identical; the same candidate set as function_emit; the structured/Slice exclusions; the four-way mutual exclusion; the output-var passthrough integration; combinational-only; the metric @ schema 1.10 + the tool_matrix --task-emit-gate proof; a skip-sentinelled repro bash block) + the chapter intro updated to list task as live. The task_emit_prob knob entry added to book/src/knobs.md (the ### Structured emission subsection, beside function_emit_prob/generate_loop_emit_prob), USER_GUIDE.md (after the generate_loop_emit_prob config-knob bullet), and the README "Current CLI truth" (a config-file knob bullet after the generate_loop_emit_prob bullet). New Knowledge Map how-to card docs/knowledge/combinational-task-emit.md (id combinational-task-emit) with how-to question keys distinct from decision 0014's conceptual keys + a validated reverify command (dump-config -> set task_emit_prob=1.0 + comb-only -> generate seed 1 -> grep "task automatic" -> verilator --lint-only). KM regenerated (40 -> 41 facts, 318 -> 331 question keys). The book example is byte-verified downstream-clean (Verilator -Wall with matching filename + both Yosys + Icarus). Docs-only / DUT byte-identical (no source touched). With this leaf, .6b.3 / .6b / .6 all close: the third structured surface (the combinational task automatic emit-projection) is delivered end-to-end. The tree stays active as an open-ended lane with no current frontier; future surfaces (nested/multi-level generate / interface/modport / richer tasks) are .7+, each its own decision when picked. Nothing retired.`
  Verification: `mdbook build book clean (HTML written, no broken-link warnings); bash knowledge-map/scripts/gen_knowledge_map.sh (41 facts / 331 keys) + bash knowledge-map/scripts/check_knowledge_map.sh OK (facts valid, ids unique, map in sync); bash scripts/check_memory_architecture.sh all invariants hold (0014 indexed); cargo test --test book_examples 3/3 (skip_sentinels_have_reasons + every_runnable_book_bash_block_succeeds green — the new repro block correctly skip-sentinelled). Docs-only: no src/ touched, so cargo check/clippy/fmt unaffected; the seed-1 before/after was byte-verified against the release binary (task_emit_prob 0.0 vs 1.0 diff = exactly the shr_0__t task decl + the logic shr_0__tv var + the always_comb call + the assign rewritten to the passthrough) and the example lints clean under verilator --lint-only -Wall (matching filename) + both Yosys + Icarus.`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.7`
  Status: `done`
  Goal: `Design/decision leaf: at the no-active-frontier boundary, pick the FOURTH structured surface, define its valid-by-construction discipline + opt-in knob + downstream gate, re-confirm with a fresh empirical tool-acceptance probe, and split the tree — before any code.`
  Acceptance: `A decision record naming the fourth surface, its construction discipline, and its downstream gate, grounded in a fresh empirical probe; no source change; self-checks clean.`
  Result: `Decision 0015. The fourth richer-structured surface is a default-off, opt-in, valid-by-construction wider-lane generate for part-select — a behaviour-preserving broadening of the second surface (decision 0013) from the 1-bit lane to a lane of any width LW >= 1. For a marked replication {N{x}} whose lane x is LW bits (result N*LW), it renders generate for (gi=0; gi<N; gi=gi+1) assign <wire>[gi*LW +: LW] = <x>; (the LW==1 case keeps the existing assign <wire>[gi] = <x>; verbatim ⇒ the shipped 1-bit surface stays byte-identical). Bit-group g of {N{x}} is exactly the lane, so the unrolled loop is byte-equivalent to the inline replication. Chosen over interface/modport (EMPIRICALLY DISQUALIFIED this session: Icarus syntax-fails the modport port + both Yosys modes warn on the implicit interface-member decl — confirms the recorded weak-support claim) and nested/multi-level generate (clean but bigger blast radius + no routine by-construction 2D source) and constant-predicate generate if (dead untaken branch; frontend lane already exercises it). Fresh empirical probe (Verilator 5.046 -Wall + Yosys 0.64 both modes + Icarus 13.0): wider-lane part-select universally warning-clean + iverilog-simulation-proven bit-equal to {4{b}}. Discipline: rules-first (broaden the annotate_generate_loop_gates predicate; never generate-then-filter); REUSES the existing generate_loop_emit_prob knob (default 0.0 ⇒ byte-identical, snapshots untouched) and the num_emitted_generate_loops metric (NO new knob / NO new metric / NO introspection schema bump); no new IR node / no new computed truth. Downstream gate: the existing tool_matrix --generate-loop-gate covers wider lanes once the predicate is relaxed; .8 adds a focused wider-lane assertion. Rejected: interface/modport fourth, nested generate fourth, generate if fourth, an explicit per-bit unroll, a new IR node/knob/metric/schema bump, generate-then-filter, changing the default. Split into .7 (done) + .8 (impl) + future (.9+: nested/multi-level generate, interface/modport, richer tasks). Pre-split .8 → .8a (design-detail) + .8b (impl).`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.8`
  Status: `done`
  Goal: `Implement the fourth structured surface (the wider-lane generate for part-select) per decision 0015: relax the generate_loop predicate from 1-bit-lane to LW >= 1 (width == N*LW); render the part-select loop body assign <wire>[gi*LW +: LW] = <x>; for LW > 1 while keeping the LW==1 body byte-identical; lib proofs (wider-lane mark; wider-lane emit shape; LW==1 still [gi] byte-identical; sim-faithful); prove the wider lane is exercised in tool_matrix --generate-loop-gate (Verilator + both Yosys + Icarus); book/USER_GUIDE update (replace the "wider lane stays inline" caveat). Default-off / DUT byte-identical (snapshots untouched). Reuses generate_loop_emit_prob + num_emitted_generate_loops (no new knob / no schema bump).`
  Children: `STRUCTURED-EMISSION-EXPANSION.8a`, `STRUCTURED-EMISSION-EXPANSION.8b`
  Result: `Done (closed by .8b, 2026-06-17). The fourth structured surface — the wider-lane generate for part-select — is delivered end-to-end: .8a (design-detail: resolved the open questions against the real generate_loop.rs/sv.rs + corpus-liveness probe) + .8b (the two surgical edits: relax gate_qualifies to LW >= 1 / width == N*LW + the render_generate_loop_block [gi*LW +: LW] branch for LW>1 keeping LW==1 byte-identical; 4 lib proofs; book/USER_GUIDE/README/knobs/CODEBASE_ANALYSIS/KM closeout; downstream-clean per-seed ON-vs-OFF sweep + the regression-clean --generate-loop-gate bank). Reuses generate_loop_emit_prob + num_emitted_generate_loops — no new knob, no new metric, no introspection schema bump. Default-off / DUT byte-identical (snapshots 6/6). Nothing retired.`

- ID: `STRUCTURED-EMISSION-EXPANSION.8a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0015 in the real src/ir/generate_loop.rs (gate_qualifies — the 1-bit-lane restriction to relax) + src/emit/sv.rs (generate_loop_gate returning (lane, N) — and whether to also return LW or recompute m.nodes[lane].width(); render_generate_loop_block — the [gi] vs [gi*LW +: LW] branch). Pin: (1) the relaxed predicate (LW >= 1, width == N*LW; keep the function-emit/soft_union exclusions); (2) the generate_loop_gate signature change ((lane, N) -> (lane, N) with LW recomputed, or (lane, N, LW)); (3) the render branch (LW==1 keeps [gi] byte-identical; LW>1 emits [gi*LW +: LW]); (4) the byte-identity contract for the shipped 1-bit surface (its proofs + the .4b gate must stay green unchanged); (5) the wider-lane downstream proof (a dedicated --generate-loop-gate wide-lane scenario/assertion vs asserting inside the existing gate, and whether a wider-lane coverage signal is warranted). DEVELOPMENT_NOTES design-detail entry + the .8b impl shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the five points grounded in real code; tree split recorded; no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES design-detail entry resolves all open questions grounded in a fresh read of src/ir/generate_loop.rs (gate_qualifies) + src/emit/sv.rs (generate_loop_gate ~1512, render_generate_loop_block ~1548) AND a corpus-liveness probe. CORPUS-LIVENESS: a 300-module comb-only sweep (anvil-widelane-probe/, seed 1, terminal_reuse_prob=0.95, gate_struct_weight=12, widths 4-16) emits 448 {N{x}} replications of which 20 have a multi-bit lane (LW>1) — e.g. {2{i_4}} 7b->14b, {3{case_mux_0}} 12b->36b, {6{i_1}} 8b->48b, {4{concat_7}} 20b->80b — so the broadened predicate fires on REAL generation (~4.5%), not hand-built-only; the existing --generate-loop-gate corpus exercises the new branch once relaxed. RESOLVED: (1) keep generate_loop_gate -> Option<(NodeId, usize)> (lane, N) unchanged; recompute LW = m.nodes[lane].width() in render_generate_loop_block (it already has m); (2) render branches if lw == 1 { assign <name>[<gi>] = <x>; } else { assign <name>[<gi>*LW +: LW] = <x>; } — do NOT collapse 1-bit into [gi*1 +: 1] (would change shipped bytes); (3) relax gate_qualifies: replace lane.width() != 1 || *width != operands.len() with lw = lane.width(); lw == 0 || *width != operands.len() * lw (any LW >= 1, width == N*LW), function_emit/soft_union exclusions unchanged, mirrored in the emitter defensive re-check; (4) byte-identity: 1-bit rendering verbatim so snapshots (default-off) + every shipped 1-bit generate_loop proof + the .4b gate stay green; reuses generate_loop_emit_prob + num_emitted_generate_loops => NO new knob / NO new metric / NO schema bump; (5) downstream proof = a deterministic lib emit-test (hand-built {3{x}} 4-bit lane -> assert [<gi>*4 +: 4]) + a 1-bit-still-[gi] byte-identity guard + the existing --generate-loop-gate bank stays clean and now also projects wider-lane corpus replications (sim faithfulness already proven in anvil-probe-se4/: assign y[gi*8 +: 8] = b ≡ {4{b}} under iverilog). .8b impl shape recorded (the two surgical edits + the lib proofs + the gate confirmation + the book/USER_GUIDE caveat replacement); pre-split .8b only if it grows beyond a clean single slice.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.8b`
  Status: `done`
  Goal: `Implement the .8a design: relax src/ir/generate_loop.rs gate_qualifies to LW >= 1 (width == N*LW); extend src/emit/sv.rs generate_loop_gate + render_generate_loop_block with the LW>1 part-select body (LW==1 unchanged); lib proofs (wider-lane mark; wider-lane emit shape; LW==1 byte-identical; identity/node-count untouched; an emit/sim faithfulness check); prove the wider lane exercised + downstream-clean in tool_matrix --generate-loop-gate (Verilator + both Yosys modes + Icarus); book/USER_GUIDE closeout (replace the "wider lane stays inline" caveat with the shipped wider-lane surface). Default-off / DUT byte-identical (snapshots untouched; no new knob / no schema bump). Pre-split further (.8b.1 live + .8b.2 gate/docs) if warranted when picked.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. new wider-lane proofs + the 1-bit-lane proofs unchanged; cargo test --test snapshots 6/6 byte-identical (default-off); the --generate-loop-gate bank stays clean and proves a wider-lane loop emitted + accepted; book/USER_GUIDE updated; committed through COMMIT.md with the leaf id.`
  Result: `Done — the fourth structured surface (the wider-lane generate for part-select) is delivered end-to-end as a single clean slice (no .8b.N pre-split needed). TWO surgical source edits: (1) src/ir/generate_loop.rs gate_qualifies relaxed — lane.width() != 1 || *width != operands.len() replaced with lw = lane.width() as usize; lw == 0 || *width != operands.len() * lw (any LW >= 1, width == N*LW; function_emit/soft_union + all-same-operand/N>=2 exclusions unchanged) + module/predicate doc updates; (2) src/emit/sv.rs — generate_loop_gate defensive re-check mirrored to the same LW >= 1 / width == N*LW condition (still returns (lane, N)); render_generate_loop_block computes lw = m.nodes[lane as usize].width() and branches: lw == 1 keeps the verbatim assign <name>[gi] = <x>; (shipped 1-bit surface byte-identical), lw > 1 emits assign <name>[gi*LW +: LW] = <x>; + doc updates. NO config/metrics/introspect change — reuses generate_loop_emit_prob + num_emitted_generate_loops (no new knob / no schema bump). 4 generate_loop test changes: wide_lane_replication_does_not_qualify -> wide_lane_replication_qualifies (marked==1), new mismatched_result_width_replication_does_not_qualify (width != N*LW rejected), new module_wide_replication helper + marked_wide_lane_gate_emits_part_select_loop (a {3{lane}} 4-bit lane renders [gi*4 +: 4] + suppresses inline + the 1-bit [gi] body is absent), new marked_one_bit_lane_keeps_index_body_byte_identical ([gi] kept, no +:). Book: book/src/structured-emission.md second-surface "What gets wrapped" rewritten to LW >= 1 + a new "## The fourth surface: wider lanes via a part-select" section with a BYTE-VERIFIED seed-74 before/after ({2{i_2}} 2-bit lane -> [gi*2 +: 2], fully -Wall clean) + reproduce recipe; knobs.md/USER_GUIDE/README generate_loop_emit_prob entries + the --generate-loop-gate description + CODEBASE_ANALYSIS generate_loop.rs block + the KM card generate-loop-emit (the "excluded wider lane" framing replaced with the shipped fourth surface). DOWNSTREAM: a forced generate_loop_emit_prob=1.0 per-seed ON-vs-OFF sweep over 8 single seeds with wider-lane replications (anvil-gl8b/) emits 9 wider-lane part-selects (e.g. [gi*14 +: 14], [gi*16 +: 16]) all Verilator -Wall delta=0 vs OFF + Yosys both modes + Icarus rc=0/0-warnings; the existing tool_matrix --generate-loop-gate bank stays regression-clean (anvil-generate-loop-gate-8b: 3 scenarios / 12 modules / coverage_gaps=[] / saw_generate_loop_emit / 12/0 Verilator + both Yosys + Icarus). Default-off / DUT byte-identical (snapshots 6/6). With .8b the fourth surface is delivered end-to-end; .8 / .8a / .8b all close; the lane returns to no-current-frontier (open-ended). Nothing retired.`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 493 passed / 2 ignored (incl. the 4 changed/new generate_loop proofs: wide_lane_replication_qualifies, mismatched_result_width_replication_does_not_qualify, marked_wide_lane_gate_emits_part_select_loop, marked_one_bit_lane_keeps_index_body_byte_identical); cargo test --test snapshots 6/6 byte-identical (default-off). Forced per-seed ON-vs-OFF wider-lane downstream sweep (anvil-gl8b/, 8 seeds 58/94/97/110/118/126/147/148): 9 wider-lane part-selects emitted, Verilator -Wall delta=0 on every seed, Yosys without-abc + with-abc + Icarus rc=0/0-warnings. Existing gate anvil-generate-loop-gate-8b regression-clean (12/0 all tools, coverage_gaps=[], saw_generate_loop_emit=true). mdbook build book clean; bash knowledge-map/scripts/gen_knowledge_map.sh (42 facts / 341 keys) + check_knowledge_map.sh OK; cargo test --test book_examples 3/3 (the new fourth-surface repro block skip-sentinelled). Book before/after byte-verified vs the release binary (seed 74, generate_loop_emit_prob 0.0 vs 1.0 diff = exactly the {2{i_2}} assign becoming the genvar/generate-for + [gi*2 +: 2] body).`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.9`
  Status: `done`
  Goal: `Design/decision leaf: at the no-active-frontier boundary, pick the FIFTH structured surface, define its valid-by-construction discipline + opt-in knob + downstream gate, re-confirm with a fresh empirical tool-acceptance probe, and split the tree — before any code.`
  Acceptance: `A decision record naming the fifth surface, its construction discipline, and its downstream gate, grounded in a fresh empirical probe; no source change; self-checks clean.`
  Result: `Decision 0016. The fifth richer-structured surface is a default-off, opt-in, valid-by-construction multi-gate-cone function automatic — a behaviour-preserving deepening of the FIRST surface (decision 0012, which took a single gate over its DIRECT operands; the cone projection was its recorded follow-up) from one gate to an entire combinational cone. For a selected root gate whose combinational fan-in (stopping at the output_support support-leaf boundary: primary inputs / flop Qs / instance outputs / constants) has >= 2 interior gates, the emitter renders function automatic logic[W-1:0] <root>__cf(<support-leaf params>) with one function-local logic temp per interior gate in topological order + return root, and the use site becomes a call — behaviour-identical to the inline per-gate chain. Chosen on the DECISIVE by-construction-source axis (decision 0015): any cone with >= 2 interior gates qualifies (pervasive), vs the multi-output task's policy-laden co-supported-sink groups and nested generate's absent 2D source. Fresh empirical probe (anvil-se9-probe/, Verilator 5.046 -Wall + Yosys 0.64 both modes + Icarus 13.0): the cone function is accepted with ZERO %Warning across all tools + iverilog-sim-proven bit-equal to the inline cone over 4000 vectors; the same probe confirms a multi-output task is also clean+sim-equiv (the deferred runner-up) and nested generate clean-but-no-2D-source. Discipline: rules-first (mark a root at construction time; never generate-then-filter); its OWN opt-in cone_function_emit_prob knob (default 0.0 => byte-identical, snapshots untouched) SEPARATE from function_emit_prob so the shipped single-gate surface is untouched (reusing function_emit_prob REJECTED — would change that knob's output / blur two surfaces); mutually exclusive with the four existing per-gate projections (the cone absorbs its interior gates); combinational only (stops at the support-leaf boundary); no new IR node / no new computed truth. Metric num_emitted_cone_functions (schema 1.10 -> 1.11 at impl). Downstream gate: a new tool_matrix --cone-function-gate (templated on --function-emit-gate) forcing cone_function_emit_prob=1.0 over comb-only DUTs across the three strategies, gated on saw_cone_function_emit, full Verilator + both Yosys + Icarus. Rejected: multi-output task fifth (deferred — policy-laden source), nested generate fifth (no by-construction 2D source), interface/modport (disqualified at 0015), reusing function_emit_prob, a semantic IR node, generate-then-filter, changing the default. Split into .9 (done) + .10 (impl) + future (.11+: multi-output task, nested/multi-level generate, interface/modport). Pre-split .10 -> .10a (design-detail) + .10b (impl).`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.10`
  Status: `pending`
  Goal: `Implement the fifth structured surface (the multi-gate-cone function automatic) per decision 0016: the cone_function_emit_prob knob (separate from function_emit_prob) + the rules-first cone selection (root with >= 2 interior gates, cone-walk to the output_support support-leaf boundary, mutually exclusive with the four existing per-gate projections) + the emitter rendering (function automatic decl with support-leaf params + function-local temps + topo-ordered body + return root + call site) + the num_emitted_cone_functions metric (schema 1.10 -> 1.11) + a downstream-clean --cone-function-gate / saw_cone_function_emit + book/USER_GUIDE/KM. Default-off / DUT byte-identical (snapshots untouched; the shipped single-gate function_emit surface untouched).`
  Children: `STRUCTURED-EMISSION-EXPANSION.10a`, `STRUCTURED-EMISSION-EXPANSION.10b`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. new cone-function proofs + the single-gate function_emit proofs unchanged; cargo test --test snapshots 6/6 byte-identical (default-off); the --cone-function-gate bank clean and proves a cone function emitted + accepted across Verilator + both Yosys + Icarus; book/USER_GUIDE/KM updated; each child committed through COMMIT.md with its leaf id.`

- ID: `STRUCTURED-EMISSION-EXPANSION.10a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0016 in the real src/ir/function_emit.rs (annotate_function_emit_gates + gate_qualifies — the single-gate predicate to fork from), src/introspect/analyze.rs (output_support — the cone-walk to the support-leaf boundary to reuse), and src/emit/sv.rs (the <wire>__f function decl/body/call path to extend to a multi-statement body). Pin: (1) the knob name (cone_function_emit_prob proposed) + the per-module roll/selection shape (mark a root then walk, or walk roots and roll per cone); (2) the interior-node admissibility set (which GateOps may be locals vs force a cone boundary — Slice/structured selectors/sibling-marked nodes), and fanout-interior-node handling (boundary-stop vs duplicate-into-function); (3) the topo-ordering + function-local-naming scheme; (4) the pass ordering + mutual-exclusion bookkeeping vs function_emit/generate_loop/task_emit/soft_union; (5) the num_emitted_cone_functions metric (schema 1.10 -> 1.11) + the --cone-function-gate / saw_cone_function_emit scenario shape. DEVELOPMENT_NOTES design-detail entry + the .10b impl shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the five points grounded in real code; tree split recorded; no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES design-detail entry resolves all five open questions grounded in a fresh read of src/ir/function_emit.rs (gate_qualifies + annotate_function_emit_gates), src/introspect/analyze.rs (build_cone ~729 + visit ~769 — the post-order fan-in walk + support-leaf boundary rules), src/emit/sv.rs (render_gate_function_decl/_body/_call ~1293-1399 + the function-decl section ~371 + the gate-assign inline-suppression ~440-500), src/gen/mod.rs (the soft_union->function_emit->generate_loop->task_emit roll chain ~91-125 + the design mirror ~293-327), src/config.rs (the *_emit_prob knob defaults/validation/dump-config). RESOLVED: (1) new Config::cone_function_emit_prob (default 0.0, config-file-only, separate from function_emit_prob); selection = walk root candidates (admissible op, not sibling-marked, cone has >= 1 absorbed interior gate) and gen_bool(p) per candidate in node order, reserving absorbed interiors so a later root cannot re-absorb them; param_env modules skipped. (2) Purpose-built post-order walk (mirrors analyze::visit's structure, does NOT call it — private + doc-shaped); a Gate is absorbed iff admissible (non-structured, non-Slice) AND not sibling-marked/reserved AND single-use-within-the-cone; otherwise it is a boundary param (keeps its inline assign); structural leaves (input/flopQ/instanceOutput) are params, Constant folds inline as a literal, the root is the return. Guarantees -Wall clean (every param used; multi-use gates stay external). (3) post-order DFS gives topo order; one `logic <w> <wire>;` local per absorbed interior gate (reuse the module wire name), assigns in topo order, then `<root>__cf = <root-expr>;`; body maps each operand NodeId -> in-function name (boundary leaf -> param aI [params ordered by ascending NodeId, one per distinct boundary], interior gate -> local wire name, Constant -> literal). (4) run annotate_cone_function_gates LAST (after task_emit) in both call-site chains, guarded on prob > 0.0 (default byte-identical); sibling-marked gates are never a root and never absorbed; IR change Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>> (root -> topo-ordered absorbed interior gate ids); the emitter renders render_cone_function_decl + the call and suppresses every absorbed interior gate's inline assign. (5) Metrics::num_emitted_cone_functions (= cone_function_gates.len()) => schema 1.10 -> 1.11; tool_matrix --cone-function-gate + ScenarioSet::ConeFunctionSweep + ModuleReport.emitted_cone_function (detect __cf() ) + saw_cone_function_emit, templated on --function-emit-gate, full Verilator + both Yosys + Icarus. .10b impl shape recorded (new src/ir/cone_function_emit.rs + Config + Module + emitter + lib proofs + metric/schema + gate + book/USER_GUIDE/KM; pre-split .10b.1 live / .10b.2 metric+gate / .10b.3 docs if warranted). No source change.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.10b`
  Status: `active`
  Goal: `Implement the .10a design: the cone_function_emit_prob knob + the new annotate_cone_function_gates pass + the multi-statement function rendering + lib proofs + the num_emitted_cone_functions metric + schema 1.10 -> 1.11 + the --cone-function-gate proof + book/USER_GUIDE/KM closeout. Default-off / DUT byte-identical. Pre-split into .10b.1 (live surface), .10b.2 (metric + gate), .10b.3 (user docs).`
  Children: `STRUCTURED-EMISSION-EXPANSION.10b.1`, `STRUCTURED-EMISSION-EXPANSION.10b.2`, `STRUCTURED-EMISSION-EXPANSION.10b.3`

- ID: `STRUCTURED-EMISSION-EXPANSION.10b.1`
  Status: `done`
  Goal: `The live cone-function emit surface: Config::cone_function_emit_prob (separate from function_emit_prob) + Module.cone_function_gates + new src/ir/cone_function_emit.rs (annotate_cone_function_gates — use-count, single-use post-order cone-walk, greedy node-order selection with interior reservation, run last) + two guarded gen/mod.rs call-site rolls (single + design, after task_emit) + the src/emit/sv.rs cone-decl section + interior-suppression (net-decl + gate-assign loops) + the render helpers + lib proofs. Default-off / DUT byte-identical. No metric / no schema bump (those land at .10b.2).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. new cone-function proofs + the single-gate function_emit proofs unchanged; cargo test --test snapshots 6/6 byte-identical (default-off); a forced cone_function_emit_prob=1.0 sweep emits cone functions accepted warning-clean by Verilator -Wall + both Yosys + Icarus (-Wall delta=0 vs OFF); committed through COMMIT.md with the leaf id.`
  Result: `Done. Live emitter change: src/config.rs cone_function_emit_prob knob (default 0.0, config-file-only, #[serde(default)], 0.0..=1.0 validated, in dump-config) + src/ir/types.rs Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>> (root -> topo-ordered absorbed interiors) + new src/ir/cone_function_emit.rs (annotate_cone_function_gates: compute_use_counts over ALL value-consumer sites [gate operands + drives + flop d/mux OneHot+Encoded + instance inputs]; admissible/sibling_marked/should_absorb predicates; post-order absorb_children single-use walk; greedy node-order selection reserving committed roots+interiors) + src/ir/mod.rs registration + src/gen/mod.rs two guarded rolls (after task_emit, single + design paths) + src/emit/sv.rs (a cone_interior set built once; the net-decl loop and gate-assign loop both skip absorbed interiors; a cone-decl section; the root call; four new helpers render_cone_function_decl/render_cone_function_call/render_cone_gate_expr/cone_function_params + cone_operand_ref) + 8 lib proofs. TWO impl wrinkles handled (recorded in DEVELOPMENT_NOTES): (1) node_ref resolves PrimaryInput/Constant/FlopQ intrinsically (ignores names[]), so the body needs a dedicated resolver-based render_cone_gate_expr, NOT a render_gate names-override; (2) an absorbed interior must suppress its module WIRE decl AND inline assign (use_count==1 makes this safe). No metric / no schema bump (the metric num_emitted_cone_functions + schema 1.10->1.11 land at .10b.2; the knob rides the version, the .6b.1/.4b.1 precedent). Default-off / DUT byte-identical (snapshots 6/6; cargo test --lib 493 -> 501). Forced cone_function_emit_prob=1.0 sweep (anvil-cf-sweep/, 8 seeds): 18 cone functions emitted, Verilator --lint-only -Wall delta=0 vs OFF on every seed, Yosys without-abc + with-abc + Icarus all clean. Nothing retired.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.10b.2`
  Status: `done`
  Goal: `Metric + repo-owned gate: Metrics::num_emitted_cone_functions (= m.cone_function_gates.len(), #[serde(default)]) surfaced in introspection module_metrics => SCHEMA_VERSION 1.10 -> 1.11 (bump all current-output schema refs: test assertions + schema doc + README + USER_GUIDE + book example JSONs + CODEBASE_ANALYSIS envelope line; historical attributions intact) + a lib proof; the tool_matrix --cone-function-gate (ScenarioSet::ConeFunctionSweep + build_cone_function_sweep_scenarios [comb-only cone_function_emit_prob=1.0 x 3 strategies] + ModuleReport.emitted_cone_function [__cf( SV-text detection] + saw_cone_function_emit + MatrixReport.cone_function_gate + early-return gap arm + proofs + fixture updates) + README/USER_GUIDE/CODEBASE_ANALYSIS gate entries. Banked clean (Verilator + both Yosys + Icarus). Default-off / DUT byte-identical (snapshots untouched).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib + --bin tool_matrix green incl. the metric proof + the new gate proofs; snapshots 6/6 byte-identical; the --cone-function-gate bank clean and proves a cone function emitted + accepted; end-to-end --introspect default 0 / forced N at schema 1.11; committed through COMMIT.md with the leaf id.`
  Result: `Done. Metric: Metrics::num_emitted_cone_functions: usize (#[serde(default)]) added to src/metrics.rs, computed in metrics::compute() as m.cone_function_gates.len() (a post-hoc structural count of an emitter-surface annotation; 0 by default, the configured count when cone_function_emit_prob fired); separate from num_emitted_combinational_functions (the single-gate surface). Surfaced in introspection module_metrics (Metrics is the exact serde projection), so SCHEMA_VERSION bumped 1.10 -> 1.11 in src/introspect/mod.rs (the new derived Metrics field BUMPS the schema — the .6b.2a/.4b.2a/.2b.2a precedent; the .10b.1 knob rode the version via #[serde(default)]). MINOR is an integer ⇒ 1.10 -> 1.11 (eleven), not a decimal — recorded in the doc comment + schema-doc changelog. Bumped all current-output schema refs to 1.11: the 9 schema_version assertions (2 in src/introspect/mod.rs + 7 in src/mcp/mod.rs), the schema doc (new 1.10->1.11 changelog entry + the early-example/defines/checklist lines), README (--introspect + analyze current refs), USER_GUIDE (--sv-version --introspect row), the 5 book agent-mcp.md example JSONs, and the CODEBASE_ANALYSIS envelope line + changelog list. Historical "landed at schema X" attributions left intact (num_emitted_combinational_tasks @ 1.10; num_emitted_generate_loops @ 1.9; num_emitted_combinational_functions @ 1.8; sv-version @ 1.2). Lib proof metrics_count_emitted_cone_functions (unmarked 0, marked 1). Gate: src/bin/tool_matrix.rs gains --cone-function-gate + ScenarioSet::ConeFunctionSweep + build_cone_function_sweep_scenarios/cone_function_focus_config (comb-only cone_function_emit_prob=1.0 x 3 construction strategies; terminal_reuse_prob=0.3 keeps single-use cone interiors plentiful — the one deliberate deviation from the task/function focus shape, since the cone surface only absorbs single-use interiors and high reuse drives CSE sharing that turns them multi-use) + ModuleReport.emitted_cone_function ("__cf(" SV-text detection, distinct from the single-gate "__f(" surface) + CoverageSummary.saw_cone_function_emit (lit on Verilator + Yosys acceptance) + MatrixReport.cone_function_gate + the early-return gap arm + mutual-exclusion + units floor (CONE_FUNCTION_SWEEP_MIN_UNITS_PER_SCENARIO=4) + 5 cargo-portable proofs + 6 ModuleReport fixture updates + the test_cli default. README/USER_GUIDE/CODEBASE_ANALYSIS gate entries added. Default-off / DUT byte-identical (snapshots 6/6).`
  Verification: `cargo check --lib --bin tool_matrix clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 502 passed / 2 ignored (501 + the new metric proof; all schema_version assertions green at 1.11); cargo test --bin tool_matrix 73 passed / 1 ignored (68 + 5 new cone-function gate proofs); cargo test --test snapshots 6/6 byte-identical (default-off). End-to-end --introspect: default (seed 42) ⇒ schema_version 1.11 + num_emitted_cone_functions 0; forced cone_function_emit_prob=1.0 (seed 42) ⇒ 1.11 + 14. Banked clean anvil-cone-function-gate-r1 (--cone-function-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 12 emitting a cone function / 148 cone functions / coverage_gaps=[] / 12/0 Verilator + 12/0 Yosys without-abc + 12/0 Yosys with-abc + 12/0 Icarus compile; saw_cone_function_emit=true. mdbook build book OK; check_memory_architecture + check_knowledge_map OK.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.10b.2 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.10b.3`
  Status: `done`
  Goal: `User-facing closeout (docs-only): a ## The fifth surface: a multi-gate-cone function automatic section in book/src/structured-emission.md (byte-verified before/after) + the cone_function_emit_prob knob entry in book/src/knobs.md / USER_GUIDE.md / README "Current CLI truth" (config-file-only knob) + a KM how-to card. mdbook build + check_knowledge_map + check_memory_architecture + book_examples 3/3 green. Docs-only / DUT byte-identical.`
  Acceptance: `mdbook build clean; KM gen+check OK; check_memory_architecture OK; cargo test --test book_examples 3/3; the new repro block skip-sentinelled if non-byte-stable; committed through COMMIT.md with the leaf id.`
  Result: `Done. book/src/structured-emission.md gains a "## The fifth surface: a multi-gate-cone function automatic" section: a BYTE-VERIFIED seed-4 before/after (the inline xor_0 = i_1 ^ i_3; sub_0 = i_2 - xor_0; cone becomes one function automatic sub_0__cf(a0,a1,a2) with a function-local xor_0 = a0 ^ a2; + return sub_0__cf = a1 - xor_0; + the call assign sub_0 = sub_0__cf(i_1,i_2,i_3);, the interior xor_0 wire + assign suppressed); the single-use-interior absorption rule; the separate cone_function_emit_prob knob vs single-gate function_emit_prob; the five-way mutual exclusion; combinational-only; the metric @ schema 1.11 + the tool_matrix --cone-function-gate proof; a skip-sentinelled repro bash block; the chapter intro updated to list the whole-cone function as a current surface. The cone_function_emit_prob knob entry added to book/src/knobs.md (the ### Structured emission subsection, beside function_emit_prob/generate_loop_emit_prob/task_emit_prob), USER_GUIDE.md (after the task_emit_prob config-knob bullet), and the README "Current CLI truth" (a config-file knob bullet after task_emit_prob). New Knowledge Map how-to card docs/knowledge/multi-gate-cone-function-emit.md (id multi-gate-cone-function-emit) with how-to question keys distinct from decision 0016's conceptual keys + a validated reverify (dump-config -> set cone_function_emit_prob=1.0 + comb-only -> generate seed 4 -> grep "__cf(" -> verilator --lint-only) + cross-links to [[structured-emission-fifth-surface-cone-function]] and [[combinational-function-emit]]. KM regenerated (43 -> 44 facts, 351 -> 364 question keys). The book example is byte-verified against anvil --seed 4 output and downstream-clean (Verilator -Wall rc=0 + both Yosys rc=0 + Icarus rc=0). Docs-only / DUT byte-identical (no source touched). With this leaf, .10b.3 / .10b / .10 all close: the fifth structured surface (the multi-gate-cone function automatic emit-projection) is delivered end-to-end. The tree stays active as an open-ended lane with no current frontier; future surfaces (multi-output tasks / nested-multi-level generate / interface-modport) are .11+, each its own decision when picked. Nothing retired.`
  Verification: `mdbook build book OK; bash knowledge-map/scripts/gen_knowledge_map.sh (44 facts / 364 keys) + check_knowledge_map.sh OK; bash scripts/check_memory_architecture.sh OK; cargo test --test book_examples 3/3 passed (75s; the new repro block carries the <!-- book-test: skip --> sentinel, preserving the byte-identical book-runnable contract). Docs-only ⇒ cargo check/clippy/fmt/test --lib unaffected (no src/ touched). The book before/after is byte-verified against anvil --seed 4 output and the ON form is downstream-clean (Verilator -Wall rc=0 / both Yosys rc=0 / Icarus rc=0).`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.10b.3 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.11`
  Status: `done`
  Goal: `Design/decision leaf: pick the SIXTH structured surface at the no-active-frontier boundary (feedback_pick_and_roll_at_no_frontier), define its valid-by-construction discipline + soundness rule + grouping policy + opt-in knob + downstream gate, and split the tree — before any code. Empirically grounded with the installed tools.`
  Acceptance: `A decision record naming the sixth surface, its construction discipline, the soundness rule, and its downstream gate; an empirical probe with the installed tools; no source change; self-checks clean.`
  Result: `Decision 0025. The sixth richer-structured surface is a default-off, opt-in, valid-by-construction multi-output combinational task automatic — a generalization of the third surface (decision 0014's single-gate task) from one output to several: a co-supported group of qualifying combinational gates (the .14 single-gate task candidate set: non-structured, non-Slice Gate, >= 1 operand, not sibling-marked) is co-emitted into ONE task automatic whose deduplicated input formals carry their shared support, called once from always_comb into per-member output vars, each member's net driven by a passthrough assign. First cut = a PAIR (k=2). Input formals = the deduplicated union of the members' non-constant direct operands (ascending NodeId); a SHARED operand becomes ONE formal feeding multiple outputs (the genuine co-supported sink); a Constant operand folds inline (the cone-function precedent). SOUNDNESS RULE: members must be mutually fan-in-independent (no member in another's transitive fan-in) — else the shared task closes a combinational cycle through the single always_comb call (Verilator UNOPTFLAT); cheap to check via a bounded backward DFS leveraging the IR's operand-topological NodeId invariant (intern_gate appends after its operands). GROUPING POLICY (rules-first): scan candidates ascending NodeId; pair the lowest ungrouped candidate with the next ungrouped candidate that (1) shares >= 1 non-constant direct operand and (2) is mutually fan-in-independent; each gate used by at most one group; rolled per leader on gen_bool(prob). Its OWN multi_output_task_emit_prob knob (default 0.0, + --multi-output-task-emit-prob CLI flag) — separate from task_emit_prob so the single-gate surface stays byte-identical (reusing task_emit_prob rejected). Mutually exclusive with the five existing per-gate projections; the pass runs after task_emit and before cone_function (which excludes multi-output members). Reuses the cone-function dedup render primitives (cone_function_params-style operand dedup + cone_operand_ref + render_cone_gate_expr with an empty interior set) + the single-gate task candidate predicate (feedback_full_factorization). New num_emitted_multi_output_tasks metric (= multi_output_task_groups.len()) ⇒ introspection schema 1.13 -> 1.14 at impl. Downstream gate: tool_matrix --multi-output-task-gate forcing multi_output_task_emit_prob=1.0 over comb-only DUTs across the three strategies, gated on saw_multi_output_task_emit (__mt( SV-text detection, distinct from __t( and __cf(), full Verilator + both Yosys + Icarus. Empirically grounded this session (anvil-se-motask-probe/): a 2-output combinational task is Verilator -Wall 2012/2017/2023 + Yosys both modes + Icarus clean and iverilog-vvp proves it bit-equal to the inline two assigns over 5000 random vectors. Rejected: positional non-deduplicated formals (no real co-support), grouping on a shared constant operand (folds inline ⇒ no shared formal), grouping fan-in-dependent members (cycle), wider k>2 groups in the first cut (pair is minimal/reviewable; .13+), reusing task_emit_prob, a semantic IR node, generate-then-filter, changing the default. Split .11 (done) + .12 (impl, pre-split .12a/.12b) + future .13+ (wider groups, nested/multi-level generate, interface/modport). No source change.`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.12`
  Status: `active`
  Goal: `Implement the sixth structured surface (the multi-output combinational task automatic emit-projection) per decision 0025: the multi_output_task_emit_prob knob + the --multi-output-task-emit-prob CLI flag + the rules-first co-supported-pair selection (gen-time annotation src/ir/multi_output_task_emit.rs + Module.multi_output_task_groups, with the mutual-fan-in-independence soundness rule) + the emitter rendering (deduplicated-formal multi-output task decl reusing the cone-function primitives + per-member always_comb call + passthrough assigns) + the cone_function sibling exclusion update + the num_emitted_multi_output_tasks metric + introspection schema 1.13 -> 1.14 + the tool_matrix --multi-output-task-gate downstream-clean gate + book/USER_GUIDE/KM closeout. Default-off / DUT byte-identical (snapshots untouched).`
  Children: `STRUCTURED-EMISSION-EXPANSION.12a`, `STRUCTURED-EMISSION-EXPANSION.12b`
  Result: `Done (closed by .12b.3, 2026-06-22). The sixth structured surface (the multi-output combinational task automatic emit-projection, decision 0025) is delivered end-to-end: .12a (design-detail) + .12b.1 (live surface: knob + flag + Module field + src/ir/multi_output_task_emit.rs + emitter + 11 proofs + forced sweep) + .12b.2a (metric + introspection schema 1.13->1.14) + .12b.2b (the repo-owned tool_matrix --multi-output-task-gate, banked clean anvil-multi-output-task-gate-r1) + .12b.3 (book/USER_GUIDE/README/KM docs + the deferred book schema-JSON refresh). Default-off / DUT byte-identical throughout (snapshots 6/6). Nothing retired.`

- ID: `STRUCTURED-EMISSION-EXPANSION.12a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0025 in the real src/ir/task_emit.rs (gate_qualifies), src/ir/cone_function_emit.rs (admissible/sibling_marked), src/emit/sv.rs (render_gate_task_decl/_call + the cone primitives cone_function_params/cone_operand_ref/render_cone_gate_expr + the per-gate assign loop), src/gen/mod.rs (the roll chain, both call sites), src/config.rs, src/metrics.rs, src/ir/types.rs. Pin: (1) the candidate predicate (replicate, the codebase convention); (2) the Module carrier Module.multi_output_task_groups: BTreeMap<NodeId, Vec<NodeId>> (leader -> partners); (3) the selection + one-roll-per-leader; (4) the mutual-fan-in-independence in_fanin bounded backward DFS soundness mechanism; (5) the deduplicated-formal rendering reusing render_cone_gate_expr with an empty interior_set + the __mt/__mtv naming + one always_comb per group; (6) the ordering (after task_emit, before cone_function) + the cone_function sibling exclusion; (7) the knob + metric (schema 1.13->1.14) + the tool_matrix gate + the gate-shape calibration. DEVELOPMENT_NOTES design-detail entry + the .12b impl shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the seven points grounded in real code; tree split recorded (.12b pre-split .12b.1/.12b.2/.12b.3); no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES "Multi-output task surface — impl design-detail — .12a" entry resolves all seven points grounded in a fresh read of the real code. (1) Replicate the 4-line admissibility matches! locally (each emit-projection pass already carries its own; not a full-factorization violation — the reuse is the body rendering + the candidate concept). (2) Module.multi_output_task_groups: BTreeMap<NodeId, Vec<NodeId>> keyed by leader (lowest NodeId) -> partner members, mirroring cone_function_gates; emitter-surface annotation only (flat IR/validators/CSE/canonical_signature untouched) + a member_set() helper. (3) src/ir/multi_output_task_emit.rs annotate_multi_output_task_groups(m, rng, prob): skip param_env; collect admissible non-sibling-marked candidates ascending NodeId; walk with a used set; ONE gen_bool(prob) roll per leader; on fire, pair with the next ungrouped candidate sharing a non-constant operand AND mutually fan-in-independent. (4) in_fanin(m, target, root) bounded backward DFS over Node::Gate operands with a visited set; the operand-topological NodeId invariant (intern_gate appends after operands) makes one direction automatic, but both checked for robustness. (5) decl reuses render_cone_gate_expr(op_j, operands_j, m, {}, params, names) with params = the deduplicated non-constant union of members' operands (ascending NodeId, cone_function_params adapted) ⇒ a shared non-constant operand becomes ONE a{i} feeding multiple o{j}; one always_comb per group; per-member <name>__mtv vars + passthrough assigns; members keep their wires (co-equal roots, no use-count rule); __mt/__mtv names (no __t( substring collision). (6) run after task_emit, before cone_function; extend cone_function_emit::sibling_marked to exclude multi-output members. (7) Config::multi_output_task_emit_prob (default 0.0) + --multi-output-task-emit-prob CLI flag; Metrics::num_emitted_multi_output_tasks ⇒ schema 1.13->1.14; tool_matrix --multi-output-task-gate + ScenarioSet::MultiOutputTaskSweep + ModuleReport.emitted_multi_output_task (__mt( detection) + saw_multi_output_task_emit; gate-shape calibration = high terminal_reuse_prob (~0.6) + shallow max_depth so co-supported independent sibling pairs exist. Pre-split .12b -> .12b.1 (live) / .12b.2 (metric+schema+gate) / .12b.3 (docs); frontier -> .12b. No source change. Rejected at this leaf: making task_emit::gate_qualifies pub (the convention is per-pass replication); a use-count suppression of member wires (members are co-equal roots, not absorbed interiors).`
  Verification: `done`
  Commit: `done`

- ID: `STRUCTURED-EMISSION-EXPANSION.12b`
  Status: `active`
  Goal: `Implement the .12a design: the multi_output_task_emit_prob knob + --multi-output-task-emit-prob CLI flag + Module.multi_output_task_groups + new src/ir/multi_output_task_emit.rs (annotate_multi_output_task_groups with the leader-roll pairing + the in_fanin soundness DFS) + two guarded gen-time rolls (after task_emit, before cone_function) + the cone_function sibling exclusion + the emitter rendering (deduplicated-formal multi-output task decl reusing the cone primitives + per-member always_comb call + passthrough assigns) + lib proofs + the num_emitted_multi_output_tasks metric (schema 1.13->1.14) + the tool_matrix --multi-output-task-gate downstream-clean gate + book/USER_GUIDE/README/KM closeout. Default-off / DUT byte-identical (snapshots untouched).`
  Children: `STRUCTURED-EMISSION-EXPANSION.12b.1`, `STRUCTURED-EMISSION-EXPANSION.12b.2`, `STRUCTURED-EMISSION-EXPANSION.12b.3`
  Result: `Done (closed by .12b.3, 2026-06-22). .12b.1 (live surface) + .12b.2 (.12b.2a metric + introspection schema 1.13->1.14, .12b.2b the repo-owned tool_matrix --multi-output-task-gate banked clean) + .12b.3 (book/USER_GUIDE/README/KM docs + the deferred book schema-JSON refresh) all complete. Default-off / DUT byte-identical throughout. The sixth structured surface is delivered end-to-end.`

- ID: `STRUCTURED-EMISSION-EXPANSION.12b.1`
  Status: `done`
  Goal: `The live multi-output task surface (first source change): Config::multi_output_task_emit_prob (default 0.0, validation, dump-config) + --multi-output-task-emit-prob CLI flag + Module.multi_output_task_groups: BTreeMap<NodeId,Vec<NodeId>> + new src/ir/multi_output_task_emit.rs (annotate_multi_output_task_groups: leader-roll pairing on a shared non-constant operand + the in_fanin bounded backward DFS soundness check) + src/ir/mod.rs registration + two guarded gen/mod.rs rolls (after task_emit, before cone_function) + extend cone_function_emit::sibling_marked + src/emit/sv.rs rendering (the multi-output task decl/call section reusing render_cone_gate_expr with an empty interior_set + the per-gate passthrough) + lib proofs + a forced multi_output_task_emit_prob=1.0 Verilator/Yosys/Icarus sweep. NO metric/schema bump (the knob rides the version; metric+gate at .12b.2). Default-off / DUT byte-identical (snapshots 6/6).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new multi_output_task proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced multi_output_task_emit_prob=1.0 sample emits __mt( and lints clean (Verilator -Wall Δ=0 vs OFF + both Yosys + Icarus) + is sim-equiv to the inline reference. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Config::multi_output_task_emit_prob (default 0.0, default_multi_output_task_emit_prob() serde default; added to the Default impl + the 0.0..=1.0 validation list + dump-config) + the --multi-output-task-emit-prob Option<f64> CLI flag (src/main.rs clap + the Overrides struct + apply_cli_overrides). Module.multi_output_task_groups: BTreeMap<NodeId, Vec<NodeId>> (Default-empty; emitter-surface annotation only — flat IR / validators / CSE / canonical_module_signature untouched, disjoint from the sibling gate sets). New src/ir/multi_output_task_emit.rs annotate_multi_output_task_groups(m, rng, prob): skip param_env; collect admissible (non-structured/non-Slice/>=1-operand) non-sibling-marked candidates ascending NodeId; one gen_bool(prob) roll per ungrouped leader; pair with the next ungrouped candidate sharing a non-constant operand AND mutually fan-in-independent (in_fanin bounded backward DFS over Node::Gate operands with a visited set); keyed leader→[partner]. src/ir/mod.rs registration. Two guarded gen/mod.rs rolls (single + design) AFTER task_emit, BEFORE cone_function. cone_function_emit::sibling_marked extended to exclude multi-output members (leader or partner). src/emit/sv.rs: the mo_task_member set + the multi-output task decl/call section (render_multi_output_task_decl + render_multi_output_task_call + multi_output_task_params, the body reusing render_cone_gate_expr with an EMPTY interior_set so a shared non-constant operand becomes one a{i} feeding multiple o{j}) + the per-gate assign-loop passthrough assign <m> = <m>__mtv; (members keep their module wires — co-equal roots, no use-count rule). 11 lib proofs (group/skip/no-shared-operand/shared-constant/fan-in-dependent/structured/slice/sibling/param-env exclusions + identity-and-node-count-untouched + end-to-end emit). NO schema bump (default-off prob-knob precedent; the .12b.2 metric bumps 1.13->1.14).`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 599 passed / 2 ignored (incl. 10 new multi_output_task_emit proofs; introspect schema_version 1.13 + umbrella DUT-byte-identical still green); cargo test --test snapshots 6/6 byte-identical (default-off). Forced multi_output_task_emit_prob=1.0 sweep (anvil-mo-sweep/, comb-only terminal_reuse_prob=0.6 max_depth=2 min_outputs=2, seeds 1/7/42/100): __mt( fires on all four (2-6 tasks each), Verilator --lint-only -Wall delta=0 vs OFF across 1800-2012/2017/2023, Yosys without-abc + with-abc OK, Icarus iverilog -g2012 OK; seed-7 module exhaustively sim-equivalent to the inline OFF reference over all 128 input values (GEN-RTL SIM-EQUIV OK); seed-100's lone -Wall warning is a pre-existing UNUSEDSIGNAL on an unrelated concat_0 wire (identical ON/OFF, delta=0).`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.12b.1 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.12b.2`
  Status: `active`
  Goal: `The metric + schema bump + repo-owned gate. Pre-split (2026-06-22) into .12b.2a (metric + schema 1.13->1.14) + .12b.2b (the tool_matrix --multi-output-task-gate) — the metric is a Metrics field surfaced in introspection (a careful current-output schema-ref bump, the .6b.2a precedent); the tool_matrix gate is a large, fragile change (flag + ScenarioSet + config builder + coverage fact + detection + merge + gap enforcement + many ModuleReport/Cli fixtures) warranting its own focused slice.`
  Children: `STRUCTURED-EMISSION-EXPANSION.12b.2a`, `STRUCTURED-EMISSION-EXPANSION.12b.2b`
  Result: `Done. .12b.2a (metric + introspection schema 1.13->1.14) + .12b.2b (the repo-owned tool_matrix --multi-output-task-gate, banked clean anvil-multi-output-task-gate-r1) both complete. Default-off / DUT byte-identical. Frontier → .12b.3 (docs).`

- ID: `STRUCTURED-EMISSION-EXPANSION.12b.2a`
  Status: `done`
  Goal: `The metric + schema bump: add Metrics::num_emitted_multi_output_tasks (usize, #[serde(default)]) computed in metrics::compute() as m.multi_output_task_groups.len(); it surfaces in introspection module_metrics (the SCHEMA-DERIVED projection), so bump the introspection schema MINOR 1.13 -> 1.14 (SCHEMA_VERSION const + doc comment + the 3 introspect + 8 mcp schema_version assertions + the docs/AGENT_INTROSPECTION_SCHEMA.md changelog/defines/checklist + README + USER_GUIDE current refs + CODEBASE_ANALYSIS envelope; historical attributions + the book example JSONs deferred to .12b.3 per the Mealy .2b.2a/.2b.3 precedent). A lib proof. Default-off / DUT byte-identical.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the metric proof + the schema_version 1.14 assertions; cargo test --test snapshots 6/6 byte-identical; the schema doc records the 1.13 -> 1.14 additive MINOR bump; end-to-end --introspect default 0 / forced N at schema 1.14. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metrics::num_emitted_multi_output_tasks: usize (#[serde(default)]) added to src/metrics.rs, computed in metrics::compute() as m.multi_output_task_groups.len() (a post-hoc structural count of an emitter-surface annotation; 0 by default, the configured group count when multi_output_task_emit_prob fired); separate from num_emitted_combinational_tasks (the single-gate surface). Surfaced in introspection module_metrics (Metrics is the exact serde projection), so SCHEMA_VERSION bumped 1.13 -> 1.14 in src/introspect/mod.rs (the new derived Metrics field BUMPS the schema — the .10b.2/.6b.2a/.4b.2a/.2b.2a precedent; the .12b.1 knob rode the version via #[serde(default)]). MINOR is an integer ⇒ 1.13 -> 1.14 (fourteen). Bumped all current-output schema refs to 1.14: the doc comment + SCHEMA_VERSION const + the 3 introspect schema_version assertions + the 8 mcp schema_version assertions, the schema doc (new 1.13->1.14 changelog entry + the early-example/defines/checklist lines), README (--introspect + analyze current refs), USER_GUIDE (--sv-version --introspect row), and the CODEBASE_ANALYSIS envelope line (which had drifted, frozen at "1.12" — brought current to "1.14" + the 1.12->1.13 + 1.13->1.14 list entries added). Historical "landed at schema X" attributions left intact (num_mealy_fsm_modules @ 1.13 in README/CODEBASE; the 1.12->1.13 changelog entry). The book/src example JSON schema_version refresh is deferred to .12b.3 (the Mealy .2b.2a/.2b.3 precedent). Lib proof metrics_count_emitted_multi_output_tasks (unmarked 0, marked 1).`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 600 passed / 2 ignored (599 + the new metric proof; all schema_version assertions green at 1.14); cargo test --test snapshots 6/6 byte-identical (default-off; metric changes no RTL). End-to-end --introspect: default (seed 42) ⇒ schema_version "1.14" + introspection.module_metrics.num_emitted_multi_output_tasks 0; forced multi_output_task_emit_prob=1.0 (seed 42) ⇒ "1.14" + 1. Frontier → .12b.2b.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.12b.2a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.12b.2b`
  Status: `done`
  Goal: `The repo-owned tool_matrix gate: a saw_multi_output_task_emit coverage fact + a --multi-output-task-gate flag + ScenarioSet::MultiOutputTaskSweep + build_multi_output_task_sweep_scenarios/focus config (comb-only multi_output_task_emit_prob=1.0 across the three construction strategies; terminal_reuse_prob high + shallow max_depth + min_outputs>=2 so co-supported independent pairs exist) + a ModuleReport.emitted_multi_output_task detection (__mt( SV-text token, distinct from __t( and __cf() + MatrixReport.multi_output_task_gate + coverage-gap enforcement, proving Verilator + both Yosys modes + Icarus accept the emitted tasks warning-clean. Bank a clean report. Default-off / DUT byte-identical. Template: --cone-function-gate.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --bin tool_matrix green incl. the new gate proofs; cargo test --test snapshots 6/6 byte-identical; the --multi-output-task-gate bank clean and proves a multi-output task emitted + accepted (saw_multi_output_task_emit, coverage_gaps=[]); README/USER_GUIDE/CODEBASE gate entries. Committed through COMMIT.md with the leaf id.`
  Result: `Done. src/bin/tool_matrix.rs gains --multi-output-task-gate + ScenarioSet::MultiOutputTaskSweep + build_multi_output_task_sweep_scenarios/multi_output_task_focus_config (comb-only multi_output_task_emit_prob=1.0 x 3 construction strategies; node-id + e-graph; high terminal_reuse_prob=0.6 + shallow max_depth=2 + min_outputs>=2 so co-supported fan-in-independent sibling pairs exist) + ModuleReport.emitted_multi_output_task (prepared.sv_text.contains("__mt("), distinct from the single-gate "__t(" and the cone "__cf(") + CoverageSummary.saw_multi_output_task_emit (lit on Verilator success + Yosys clean) + MatrixReport.multi_output_task_gate + the early-return gap arm + the units floor (MULTI_OUTPUT_TASK_SWEEP_MIN_UNITS_PER_SCENARIO=4) + mutual-exclusion + 5 cargo-portable proofs + the 8 ModuleReport + 1 Cli fixture updates + the test_cli/MatrixReport-fixture defaults. README/USER_GUIDE/CODEBASE_ANALYSIS gate entries added. Default-off / DUT byte-identical (snapshots 6/6).`
  Verification: `cargo check --all-targets clean; cargo clippy --bin tool_matrix -- -D warnings clean; cargo fmt --all --check clean; cargo test --bin tool_matrix 84 passed / 1 ignored (79 + 5 new gate proofs); cargo test --test snapshots 6/6 byte-identical. Banked clean anvil-multi-output-task-gate-r1 (--multi-output-task-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 6 emitting a multi-output task / coverage_gaps=[] / saw_multi_output_task_emit=true / 12/0 Verilator + 12/0 Yosys without-abc + 12/0 Yosys with-abc + 12/0 Icarus compile. Closes .12b.2b / .12b.2; frontier → .12b.3.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.12b.2b commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.12b.3`
  Status: `done`
  Goal: `User-facing closeout (docs-only): a ## The sixth surface: a multi-output task automatic section in book/src/structured-emission.md (byte-verified before/after) + the multi_output_task_emit_prob knob entry in book/src/knobs.md / USER_GUIDE.md / README "Current CLI truth" + a KM how-to card + the deferred book example-JSON schema 1.13->1.14 refresh. mdbook build + check_knowledge_map + check_memory_architecture + book_examples green. Docs-only / DUT byte-identical.`
  Acceptance: `mdbook build clean; KM gen+check OK; check_memory_architecture OK; cargo test --test book_examples green; the new repro block skip-sentinelled; the before/after byte-verified vs the release binary + downstream-clean; committed through COMMIT.md with the leaf id.`
  Result: `Done. book/src/structured-emission.md gains a "## The sixth surface: a multi-output task automatic" section: a BYTE-VERIFIED seed-3 before/after (the inline xor_0 = i_1 ^ i_2; not_0 = ~i_2; pair becomes one task automatic xor_0__mt(output o0, o1, input a0, a1) where the shared operand i_2 is the single formal a1 feeding BOTH outputs — the co-supported sink — + per-member <wire>__mtv vars + one always_comb + per-member passthrough assigns); the shared-non-constant-operand rule; the fan-in-independence soundness rule; members-keep-their-wires; the mutual exclusion + pass ordering; combinational-only; the metric @ schema 1.14 + the tool_matrix --multi-output-task-gate proof; a skip-sentinelled repro bash block; the chapter intro updated to list the multi-output task as a current surface. The multi_output_task_emit_prob knob entry added to book/src/knobs.md (the ### Structured emission subsection, after cone_function_emit_prob), USER_GUIDE.md (after the cone_function_emit_prob knob bullet), and the README "Current CLI truth" (after the cone_function_emit_prob bullet). New Knowledge Map how-to card docs/knowledge/multi-output-task-emit.md (id multi-output-task-emit) with how-to question keys + a validated reverify (dump-config -> set multi_output_task_emit_prob=1.0 + the seed-3 comb-only shape -> grep "__mt(" -> verilator --lint-only) + cross-links to [[structured-emission-sixth-surface-multi-output-task]], [[combinational-task-emit]], [[multi-gate-cone-function-emit]]. The deferred book/src example-JSON schema_version 1.13 -> 1.14 refresh landed too (api-tools/agent-mcp/api-introspection/api-reference current refs + the per-version changelog narrative; the historical num_mealy_fsm_modules @ 1.13 refs in sequential.md/knobs.md stay). KM regenerated (61 -> 62 facts, 551 -> 565 question keys). The book before/after is byte-verified against anvil --seed 3 output and downstream-clean (Verilator -Wall 2012/2017/2023 rc=0 + both Yosys rc=0 + Icarus rc=0). Docs-only / DUT byte-identical (no source touched). With this leaf, .12b.3 / .12b / .12 all close: the sixth structured surface (the multi-output task automatic emit-projection) is delivered end-to-end. The tree stays active as an open-ended lane with no current frontier; future surfaces (wider k>2 task groups / nested-multi-level generate / interface-modport) are .13+, each its own decision when picked. Nothing retired.`
  Verification: `mdbook build book OK; bash knowledge-map/scripts/gen_knowledge_map.sh (62 facts / 565 keys) + check_knowledge_map.sh OK; bash scripts/check_memory_architecture.sh OK; cargo test --test book_examples 3/3 passed (the new repro block carries the <!-- book-test: skip --> sentinel, preserving the byte-identical book-runnable contract). Docs-only => cargo check/clippy/fmt/test --lib unaffected (no src/ touched). The book before/after is byte-verified against anvil --seed 3 output and the ON form is downstream-clean (Verilator -Wall 2012/2017/2023 rc=0 / both Yosys rc=0 / Icarus rc=0).`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.12b.3 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.13`
  Status: `done`
  Result: `Done (closed by .13c, 2026-06-22). The first deepening of the sixth structured surface (the multi-output combinational task automatic, decision 0025) — wider k>2 co-supported task groups — is delivered end-to-end: .13a (design-detail) + .13b (the live widening of annotate_multi_output_task_groups: const cap + connected_co_support/independent_of_all + greedy partner extension; no emitter/config/metric/schema/knob change since the emitter was already k-agnostic; 5 new k>2 lib proofs; gate re-bank anvil-mo-k3-gate-r1 coverage_gaps=[] with a k=3 group + forced seed-22 k=3 task Verilator -Wall Δ=0 + sim-equiv) + .13c (user docs: book sixth-surface "Wider groups (k>2)" subsection with a byte-verified seed-22 k=3 example + knob entries + KM card). Default-off / DUT byte-identical throughout (snapshots 6/6). Nothing retired. The lane returns to no current frontier; further surfaces (nested/multi-level generate, interface/modport) are .14+.`
  Goal: `Deepen the sixth structured surface (the multi-output combinational task automatic, decision 0025) from the first-cut PAIR (k=2) to a bounded k>2 co-supported group — the recorded .13 follow-up. The emitter is already k-agnostic (multi_output_task_params / render_multi_output_task_decl / render_multi_output_task_call iterate members of any length; the carrier is BTreeMap<NodeId,Vec<NodeId>>), so the only source change is widening annotate_multi_output_task_groups to greedily collect all eligible partners (connected co-support + generalized mutual fan-in independence) up to a const cap. No new knob (reuse multi_output_task_emit_prob) / no new metric (num_emitted_multi_output_tasks counts groups, valid for any k) / no schema bump. Default-off / DUT byte-identical (snapshots untouched).`
  Children: `STRUCTURED-EMISSION-EXPANSION.13a`, `STRUCTURED-EMISSION-EXPANSION.13b`, `STRUCTURED-EMISSION-EXPANSION.13c`

- ID: `STRUCTURED-EMISSION-EXPANSION.13a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground the k>2 widening in the real src/ir/multi_output_task_emit.rs (annotate_multi_output_task_groups / admissible / sibling_marked / nonconst_operands / shares_nonconst_operand / in_fanin), src/emit/sv.rs (verify multi_output_task_params / render_multi_output_task_decl / render_multi_output_task_call are k-agnostic), src/gen/mod.rs (the two guarded call sites), src/config.rs. Pin: (1) the widening locus is annotate_multi_output_task_groups only — no emitter/knob/metric/schema change; (2) the greedy group-extension algorithm keeping the per-leader inline roll; (3) the connectivity rule = connected co-support (shares a non-constant operand with at least one current member); (4) the generalized soundness rule = mutual fan-in independence with all current members (inductively maintained); (5) a named const cap MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS; (6) the byte-identical + RNG-stream argument (default 0.0 not called; prob=1.0 gen_bool short-circuits ⇒ zero draws); (7) the .13b proof plan + rejected alternatives. DEVELOPMENT_NOTES design-detail entry + the .13b/.13c shape.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the points grounded in real code; tree split recorded (.13b impl + .13c docs); no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES "Wider (k>2) multi-output task groups — impl design-detail — .13a" entry resolves all points grounded in a fresh read of the real code. (0) The emitter is already k-agnostic (verified): the emit loop builds members = [leader] ++ partners, sorts, and the three render helpers iterate members of arbitrary length (o0..o{k-1} outputs, deduped a0..a{m-1} inputs, k __mtv vars + k passthroughs); the carrier already holds k-1 partners — so the ONLY source change is annotate_multi_output_task_groups (no emitter change, no new knob, no new metric, no schema bump). (1) Keep the one-gen_bool(prob)-roll-per-leader mechanism; on a fire, greedily collect ALL eligible partners in ascending NodeId up to the cap (a group forms iff >= 1 partner ⇒ k=2 is the exact subset, every pair proof holds). (2)+(3) Connectivity = connected co-support: gc joins iff it shares >= 1 non-constant operand with at least one current member (leader-anchored star rejected — narrower, no soundness gain). (4) Soundness = mutual fan-in independence with ALL current members (both in_fanin directions for robustness), inductively maintained ⇒ cycle-free for any k. (5) const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8 (leader + up to 7 partners) — bounded/reviewable, lets multiple groups form per module; raising/removing is a one-const follow-up. (6) Default 0.0 ⇒ pass not called (guarded > 0.0 both gen sites) ⇒ byte-identical; no snapshot sets the knob; at prob=1.0 gen_bool(1.0) short-circuits (rand 0.8 Bernoulli ALWAYS_TRUE, no draw) ⇒ zero RNG draws ⇒ no cone_function stream shift; the only change is wider groups at prob>0 (intended; gate re-banked). (7) .13b proofs = co-supported triple / connectivity-bounded / fan-in-dependent-excluded-at-k>2 / cap-respected / 3-output emit; all pair proofs stay green; + a forced k>=3 sweep + a gate re-bank. Pre-split .13 → .13b (live impl) + .13c (docs); frontier → .13b. No source change. Rejected: leader-anchored star co-support; an unbounded group; a new max-group-size config knob; an up-front roll-once-per-candidate refactor.`
  Verification: `this STRUCTURED-EMISSION-EXPANSION.13a commit`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.13a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.13b`
  Status: `done`
  Goal: `Implement the .13a design: widen src/ir/multi_output_task_emit.rs annotate_multi_output_task_groups to greedily collect all eligible partners (connected co-support via shares_nonconst_operand against any current member + generalized mutual fan-in independence via in_fanin against all current members) up to const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8; keep the per-leader inline gen_bool(prob) roll. Add k>2 lib proofs (co-supported triple, connectivity-bounded extension, fan-in-dependent exclusion at k>2, cap respected, 3-output emit) and keep all existing pair proofs green. NO emitter / knob / metric / schema change. Default-off / DUT byte-identical (snapshots 6/6). Forced multi_output_task_emit_prob=1.0 sweep proving k>=3 groups fire and are Verilator -Wall Δ=0 + both Yosys + Icarus clean; re-bank the tool_matrix --multi-output-task-gate (still coverage_gaps=[], saw_multi_output_task_emit).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new k>2 proofs + all pair proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced multi_output_task_emit_prob=1.0 sample emits a >=3-output __mt( task and lints clean (Verilator -Wall Δ=0 vs OFF + both Yosys + Icarus) + is sim-equiv to the inline reference; the --multi-output-task-gate re-bank stays clean. Committed through COMMIT.md with the leaf id.`
  Result: `Done. The whole change is in src/ir/multi_output_task_emit.rs: const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8 + two helpers (connected_co_support = shares a non-constant operand with at least one current member; independent_of_all = mutually fan-in-independent with every current member via in_fanin both directions) + the partner loop rewritten from "find the first partner and break" to "greedily admit every eligible ungrouped higher-NodeId candidate up to the cap"; a group forms iff >= 1 partner is admitted (k=2 is the exact subset). NO emitter/config/metric/schema/knob change — the emitter (render_multi_output_task_decl/_call/multi_output_task_params) was already k-agnostic, verified by the new 3-output emit proof. Doc comments updated (file header, module doc, the per-leader-roll + soundness paragraphs); CODEBASE_ANALYSIS.md pass description brought current (pair → k>=2). 5 new lib proofs (prob_one_groups_a_co_supported_triple, group_extends_only_to_connected_co_support, group_excludes_fan_in_dependent_member_when_widening, group_respects_the_member_cap, grouped_triple_emits_three_output_task) + all 10 existing pair proofs stay green (15 total). Default-off / DUT byte-identical (snapshots 6/6; the default 0.0 path never calls the pass).`
  Verification: `cargo fmt --all --check clean; cargo clippy --all-targets -- -D warnings clean; cargo test --lib 605 passed / 2 ignored (600 + 5 new k>2 proofs; introspect schema_version 1.14 + umbrella DUT-byte-identical still green); cargo test --test snapshots 6/6 byte-identical (default-off). Repo-owned gate re-bank anvil-mo-k3-gate-r1 (--multi-output-task-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 6 emitting a multi-output task / coverage_gaps = [] / saw_multi_output_task_emit = true / Verilator 12/0 / Yosys without-abc 12/0 / Yosys with-abc 12/0 / Icarus compile 12/0; a k=3 group (output formal o2) present among the emitted modules. Forced multi_output_task_emit_prob=1.0 comb-only sweep (terminal_reuse_prob=0.6, max_depth=2, min_outputs=2): seed 22 emits a genuine k=3 task shr_0__mt(o0,o1,o2, a0,a1,a2) co-emitting shr_0/mux_0/mux_1 over the deduplicated inputs i_4/slice_0/concat_0; Verilator -Wall (1800-2012) 0 real warnings ON and OFF (Δ=0; the lone line is the filename≠module DECLFILENAME artifact, identical both ways); iverilog+vvp prove the k=3 task bit-equal to the inline OFF reference over 20000 random vectors (SIM-EQUIV OK). Frontier → .13c.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.13b commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.13c`
  Status: `done`
  Goal: `User-facing closeout (docs-only): extend the "## The sixth surface: a multi-output task automatic" section in book/src/structured-emission.md to note the now-k>2 groups (a byte-verified before/after of a 3-member group; the connected-co-support + all-member-independence rules; the bounded cap) + a note in the multi_output_task_emit_prob knob entry (book/src/knobs.md / USER_GUIDE.md / README) that groups can be k>2 + update the KM card multi-output-task-emit + a decision 0025 cross-ref noting the .13 follow-up landed. mdbook build + check_knowledge_map + check_memory_architecture + book_examples green. Docs-only / DUT byte-identical.`
  Acceptance: `mdbook build clean; KM gen+check OK; check_memory_architecture OK; cargo test --test book_examples green; the before/after byte-verified vs the release binary + downstream-clean; committed through COMMIT.md with the leaf id.`
  Result: `Done. book/src/structured-emission.md: the sixth-surface intro reframed (co-supported PAIR → co-supported GROUP k>=2, up to 8) + a new "### Wider groups (k > 2)" subsection with a real seed-22 three-member task (shr_0/mux_0/mux_1; the shared select a0 feeds both o1 and o2, a2 feeds both o0 and o1) + the connected-co-support + all-member-independence rules + the 8-member cap + the Δ=0/sim-equiv note; the "What gets wrapped" bullets generalized pair → group / every member / the delivered k>=2 + cap; "How anvil proves it" updated (k=3 group in the gate bank + the new library proofs at every size). The multi_output_task_emit_prob knob entry updated in book/src/knobs.md + USER_GUIDE.md + README "Current CLI truth" (pairs → greedy co-supported group k>=2 up to 8, checked against every member, cycle-free at any size). KM card docs/knowledge/multi-output-task-emit.md updated (title, 4 new answers incl. "can a multi-output task have more than two outputs" / "what is the group size cap" / "what is connected co-support", evidence, body pair → k>=2 greedy extension + cap, bank path → anvil-mo-k3-gate-r1 with k=3); KM regenerated 64 facts / 589 → 593 keys. No decision-0025 mutation (the ADR already records the .13 follow-up; the tree Decisions section cross-refs). Docs-only / DUT byte-identical (no src/ touched). Closes .13c / .13 — the first deepening of the sixth surface delivered end-to-end; the lane returns to no current frontier.`
  Verification: `mdbook build book OK; bash knowledge-map/scripts/gen_knowledge_map.sh (64 facts / 593 keys) + check_knowledge_map.sh OK; bash scripts/check_memory_architecture.sh OK; cargo test --test book_examples 3/3 passed (73.76s; no new bash block — the k=3 example is a systemverilog fragment, byte-identical book-runnable contract preserved). Docs-only ⇒ cargo check/clippy/fmt/test --lib unaffected (no src/ touched). The k=3 fragment is a faithful transcription of anvil --seed 22 (forced multi_output_task_emit_prob=1.0 comb-only shape) and the ON form is downstream-clean (Verilator -Wall Δ=0 vs OFF + iverilog sim-equiv 20000 vectors, per .13b).`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.13c commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.14`
  Status: `done`
  Goal: `Pick the SEVENTH structured surface at the no-frontier boundary (feedback_pick_and_roll_at_no_frontier) and record it as a decision + design leaf (no source change). The surface = a default-off, valid-by-construction procedural always_comb if/else emit-projection of a Mux gate (the 2:1 selection it renders today as the (sel)?(a):(b) ternary), written into a per-gate <wire>__cv output var with the existing net driven by a passthrough assign — the first procedural-conditional construct in the lane. Run a fresh empirical probe (Verilator -Wall 2012/2017/2023 + both Yosys modes + Icarus + iverilog sim-equiv) before authoring the decision. Own mux_if_emit_prob knob + num_emitted_mux_if_blocks metric (schema 1.14 -> 1.15 at impl) + --mux-if-gate / saw_mux_if_emit (__cv detection). Split .14 (design) + .15 (impl, pre-split .15a/.15b) + future .16+.`
  Acceptance: `A decision record docs/decisions/0027-*.md + an INDEX row; the .14 leaf recorded (tree split, current frontier -> .15, decisions/verification/commit/changelog entries); ROADMAP owner-directed-lane #2 + TASK_TREE.md row updated; docs/workflow self-checks clean (check_doctrines.sh, check_knowledge_map.sh, check_memory_architecture.sh, mdbook build); no source change (DUT byte-identical). Committed through COMMIT.md with the leaf id.`
  Result: `Done. Decision 0027 picks the seventh structured surface — a default-off, valid-by-construction procedural always_comb if/else emit-projection of a Mux gate. The Mux ([sel, a, b], sel.width==1) renders today as the continuous-assign ternary assign <g> = (sel) ? (a) : (b); the projection re-expresses it as logic [W-1:0] <g>__cv; always_comb begin if (sel) <g>__cv = a; else <g>__cv = b; end assign <g> = <g>__cv; — the decision-0014 single-gate-task output-var + passthrough mechanism, but a bare always_comb if/else rather than a task call. It is the FIRST procedural-conditional construct in the lane: none of the six delivered surfaces emits a procedural if/else (the six are function/task/generate projections; the Mux ternary is a continuous assign; CaseMux/CasezMux are case/casez). Chosen over nested/multi-level generate (no by-construction source — operand-uniqueness CSE shares the inner {N{x}} into one wire so the existing single-level generate-for already fires on the outer {M{y}}; a doubly-nested {M{{N{x}}}} essentially never survives factorization) and interface/modport (empirically disqualified since .7: Icarus syntax-fails the modport port + both Yosys modes warn on the implicit interface-member decl). Own mux_if_emit_prob knob (separate from task/function knobs; reusing one rejected) + num_emitted_mux_if_blocks metric (schema 1.14 -> 1.15 at impl) + --mux-if-gate / saw_mux_if_emit (__cv detection, distinct from __f/__tv/__mtv/__cf/__mt). First cut = the 2:1 Mux; the N-way CaseMux -> if/else if priority chain is the recorded .16+ follow-up. Default-off / DUT byte-identical. Split .14 (design, this leaf) + .15 (impl, pre-split .15a design-detail + .15b impl) + future .16+. No source change.`
  Verification: `Fresh empirical probe this session (Verilator 5.046 + Yosys 0.64 + Icarus 13.0): the procedural always_comb if/else projection of a 2:1 mux into a <wire>__cv output var is accepted warning-clean by Verilator --lint-only -Wall under --language 1800-2012/2017/2023, by both repo Yosys modes (synth -noabc and synth -noabc; abc -fast; opt -fast; check — no warnings/errors on an explicit scan), and by iverilog -g2012; iverilog+vvp prove the if/else block bit-equal to the inline (sel)?(a):(b) ternary over 20000 random vectors (SIM-EQUIV OK). Docs-only => cargo check/clippy/fmt/test --lib unaffected (no src/ touched); DUT byte-identical. check_doctrines.sh green (4 doctrines); check_knowledge_map.sh + check_memory_architecture.sh green; mdbook build clean.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.14 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.15`
  Status: `done`
  Goal: `Implement the seventh structured surface (decision 0027): the procedural always_comb if/else emit-projection of a Mux gate. mux_if_emit_prob knob + Module.mux_if_gates carrier + new src/ir/mux_if_emit.rs gen-time mark + the emitter always_comb if/else block (<name>__cv output var) + the gate-assign-loop passthrough + num_emitted_mux_if_blocks metric (schema 1.14 -> 1.15) + tool_matrix --mux-if-gate / saw_mux_if_emit + book/USER_GUIDE/KM. Default-off / DUT byte-identical. Pre-split .15a (design-detail) + .15b (impl, itself .15b.1 live / .15b.2 metric+gate / .15b.3 docs).`
  Children: `STRUCTURED-EMISSION-EXPANSION.15a`, `STRUCTURED-EMISSION-EXPANSION.15b`

- ID: `STRUCTURED-EMISSION-EXPANSION.15a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0027 in the real src/ir/task_emit.rs (candidate predicate + one-roll-per-candidate template), src/emit/sv.rs (node_ref operand resolver, the task decl/call section, the gate-assign-loop passthrough, the procedural-block section), src/gen/mod.rs (the six-pass roll chain), src/config.rs (the *_emit_prob knobs), src/ir/types.rs (the *_gates carriers). Pin all seven impl points (candidate predicate excluding the six sibling marks; Module.mux_if_gates: BTreeSet<NodeId>; the emitter always_comb if/else block + <name>__cv var + passthrough; run annotate_mux_if_gates last; the mux_if_emit_prob knob + flag; the num_emitted_mux_if_blocks metric schema 1.14->1.15; the --mux-if-gate gate + saw_mux_if_emit + gate-shape calibration; the byte-identical/RNG argument). DEVELOPMENT_NOTES design-detail entry + the .15b shape + rejected alternatives. No source change.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the points grounded in real code; tree split recorded (.15b impl, pre-split .15b.1/.15b.2/.15b.3); no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES "Procedural if/else mux surface — impl design-detail — .15a" entry resolves all seven points grounded in a fresh read of the real code. (0) The candidate predicate (new src/ir/mux_if_emit.rs, mirror task_emit.rs): a GateOp::Mux gate (3 operands, 1-bit selector by IR invariant) not already marked by any sibling projection — because the pass runs LAST the exclusion is the union of function_emit_gates / generate_loop_gates / task_emit_gates / soft_union_slice_gates / multi_output_task_groups (keys + values) / cone_function_gates (keys + flattened values); only function/task/multi-output/cone can ever mark a Mux but all six excluded for robustness; collect-then-roll one gen_bool per candidate into m.mux_if_gates; skip param_env modules. (1) Module.mux_if_gates: BTreeSet<NodeId> beside task_emit_gates, serde-default-empty (a set, not a map — a marked Mux carries no payload, its operands are read straight from the node). (2) The emitter: a new procedural-block section (logic [w-1:0] <name>__cv; + always_comb begin if (sel) <name>__cv = a; else <name>__cv = b; end, operand refs via the same node_ref resolver the CaseMux block uses at sv.rs:644; 1-bit drops [w-1:0]) + the gate-assign-loop passthrough branch (assign <name> = <name>__cv; continue;) beside task_emit at sv.rs:578, BEFORE render_gate's inline ternary — keeps <name> a net (decision-0014 minimal-blast-radius). The Mux is NOT in the existing CaseMux/CasezMux/ForFold procedural loop so no change there. (3) Run annotate_mux_if_gates LAST (seventh guarded call site after cone_function in both gen/mod.rs paths, guarded > 0.0) so it only EXCLUDES already-marked gates — NO other pass changes (minimal blast radius); rejected: run it among the single-gate projections + teach multi_output_task/cone_function to exclude it (more edits, no benefit). (4) mux_if_emit_prob knob (default 0.0) + --mux-if-emit-prob flag (the task/cone knob pattern). (5) num_emitted_mux_if_blocks metric (= m.mux_if_gates.len()) ⇒ schema 1.14 -> 1.15 at .15b.2. (6) tool_matrix --mux-if-gate + ScenarioSet::MuxIfSweep + ModuleReport.emitted_mux_if (__cv detection) + saw_mux_if_emit, templated on --task-emit-gate, with a Mux-biased focus config (calibration risk recorded). (7) default 0.0 ⇒ pass not entered ⇒ zero draws ⇒ byte-identical; prob=1.0 gen_bool short-circuits ⇒ no extra draws; the mark leaves the flat IR / validators / CSE / canonical_module_signature untouched. .15b proof plan (6 lib proofs + snapshots 6/6 + forced sweep Δ=0 + sim-equiv) + the .15b pre-split (.15b.1/.15b.2/.15b.3) recorded. No source change. Rejected alternatives: <name>-as-var (drops passthrough, rewrites consumers); a 2-arm case(sel) (duplicates CaseMux); the N-way if/else-if chain in this cut (the .16+ follow-up).`
  Verification: `this STRUCTURED-EMISSION-EXPANSION.15a commit. Docs-only ⇒ cargo check/clippy/fmt/test --lib unaffected (no src/ touched); DUT byte-identical. bash scripts/check_doctrines.sh green (4 doctrines); check_knowledge_map.sh + check_memory_architecture.sh green (no card change — 0027 already carries answers:); mdbook build clean. Grounded line refs verified against current HEAD: node_ref sv.rs:1242, the CaseMux always_comb block sv.rs:644, the task_emit passthrough sv.rs:578, the gen/mod.rs roll chain 95-150 (single) / 330-383 (design), the Module *_gates fields types.rs:417-466, the *_emit_prob config defaults config.rs:106-114.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.15a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.15b`
  Status: `done`
  Goal: `Implement the seventh structured surface per the .15a design. Pre-split .15b.1 (live surface: knob + carrier + pass + emitter + lib proofs + forced-sweep downstream proof) + .15b.2 (num_emitted_mux_if_blocks metric @ schema 1.14->1.15 + tool_matrix --mux-if-gate + saw_mux_if_emit) + .15b.3 (user docs: book/knobs/USER_GUIDE/README/KM). Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.15b.1`, `STRUCTURED-EMISSION-EXPANSION.15b.2`, `STRUCTURED-EMISSION-EXPANSION.15b.3`

- ID: `STRUCTURED-EMISSION-EXPANSION.15b.1`
  Status: `done`
  Goal: `The live seventh-surface source change: Config::mux_if_emit_prob (default 0.0) + --mux-if-emit-prob flag + Module.mux_if_gates: BTreeSet<NodeId> + new src/ir/mux_if_emit.rs (annotate_mux_if_gates, the GateOp::Mux candidate predicate excluding all six sibling marks, run last) + src/ir/mod.rs registration + two guarded gen/mod.rs rolls (after cone_function, single + design) + src/emit/sv.rs procedural-block section (logic [w-1:0] <name>__cv; + always_comb if/else, operand refs via node_ref) + the gate-assign-loop <name>__cv passthrough + ~6 lib proofs. No metric/schema bump (the .15b.2 metric bumps 1.14->1.15; the knob rides the version). Default-off / DUT byte-identical (snapshots 6/6); a forced mux_if_emit_prob=1.0 sweep proving the always_comb if/else fires + Verilator -Wall Δ=0 vs OFF + both Yosys + Icarus + iverilog sim-equiv to the inline ternary.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new mux_if proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced mux_if_emit_prob=1.0 sample emits an always_comb if/else <name>__cv block + lints clean (Verilator -Wall Δ=0 vs OFF + both Yosys + Icarus) + is sim-equiv to the inline reference; CODEBASE_ANALYSIS + DEVELOPMENT_NOTES updated. Committed through COMMIT.md with the leaf id.`
  Result: `Done, implemented exactly per the .15a design (no deviations). New src/ir/mux_if_emit.rs: gate_qualifies (a GateOp::Mux with exactly 3 operands, not in function_emit_gates / generate_loop_gates / task_emit_gates / soft_union_slice_gates / multi_output_task_groups[keys|values] / cone_function_gates[keys|interiors]) + annotate_mux_if_gates (collect-then-roll one gen_bool(p) per candidate into m.mux_if_gates; param_env skipped) + 10 lib proofs (qualifies; prob-zero byte-identical; non-Mux excluded; function_emit/task_emit/cone-root-or-interior/mo-leader-or-partner excluded; param_env skipped; identity/node-count untouched; the end-to-end emit proof: a marked Mux emits logic [3:0] mux_0__cv; + always_comb begin if (sel) mux_0__cv = a; else mux_0__cv = b; end + assign mux_0 = mux_0__cv;, and unmarked is the inline assign mux_0 = (sel) ? (a) : (b);). Module.mux_if_gates: BTreeSet<NodeId> (ir/types.rs, serde-default-empty); ir/mod.rs registration. Config::mux_if_emit_prob (config.rs: default_mux_if_emit_prob=0.0 + #[serde(default)] field + Default-construction entry + the validate probs-list entry + the Overrides Option<f64> + the apply); --mux-if-emit-prob clap flag + overlay wiring (main.rs). Two guarded gen/mod.rs rolls AFTER cone_function (single generate_module + design generate_design). emit/sv.rs: a new procedural-block section (after the cone-function decl section) emitting logic + the always_comb if/else over node_ref operand refs (reusing param_width_decl_w for the __cv width) + the gate-assign-loop <name>__cv passthrough branch beside task_emit (intercepts the marked Mux before render_gate's inline ternary; <name> stays a net). No metric/schema bump (rides the version; .15b.2 bumps 1.14->1.15). CODEBASE_ANALYSIS.md gains the ir/mux_if_emit.rs module-tree entry; DEVELOPMENT_NOTES.md gains the .15b.1 impl-time note. Default-off / DUT byte-identical. Frontier → .15b.2.`
  Verification: `cargo check --all-targets clean; cargo fmt --all --check clean; cargo clippy --all-targets -- -D warnings clean; cargo test --lib 615 passed / 2 ignored (605 + 10 new mux_if proofs; umbrella DUT-byte-identical proofs green); cargo test --test snapshots 6/6 byte-identical (default-off — the 0.0 path never calls the pass). Forced mux_if_emit_prob=1.0 sweep anvil-muxif-genproof.*: across seeds 1/2/3/7/11 every plain Mux (121/143/132/144/195) projects to a __cv always_comb if/else block (ON __cv == OFF mux count exactly); Verilator --lint-only -Wall warning count ON == OFF (Δ=0) on all five (the pre-existing UNUSEDSIGNAL/etc warnings are identical ON/OFF — the projection adds none); Yosys synth -noabc and abc -fast; opt -fast; check both report 0 warnings/errors; iverilog -g2012 compiles (rc=0). Comb-only ON-vs-OFF sim-equiv (seed 3, --flop-prob 0 --comb-mux-prob 0.9, 128 muxes): iverilog+vvp prove the ON module bit-equal to OFF across 20000 random vectors on all 3 outputs (GEN-RTL SIM-EQUIV OK). The standalone construct probe (this session) already proved the if/else === (sel)?(a):(b) ternary over 20000 vectors. dump-config surfaces mux_if_emit_prob.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.15b.1 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.15b.2`
  Status: `done`
  Goal: `The seventh-surface metric + repo-owned downstream gate. Add Metrics::num_emitted_mux_if_blocks (= m.mux_if_gates.len(), #[serde(default)]) in metrics::compute() + a lib proof ⇒ bump introspection SCHEMA_VERSION 1.14 → 1.15 across all current-output refs (introspect const + assertions, mcp assertions, docs/AGENT_INTROSPECTION_SCHEMA.md current-version + a 1.14→1.15 changelog entry, README + USER_GUIDE + CODEBASE envelope; historical attributions intact; book example JSONs deferred to .15b.3) + the repo-owned tool_matrix --mux-if-gate (ScenarioSet::MuxIfSweep + a Mux-biased focus config × the three strategies + ModuleReport.emitted_mux_if [__cv detection] + saw_mux_if_emit + MatrixReport.mux_if_gate + the gap arm + units floor + 5 proofs + fixtures), banked clean. Templated on --multi-output-task-gate. Default-off / DUT byte-identical.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new metric proof; cargo test --bin tool_matrix green incl. 5 new mux-if-gate proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a banked clean --mux-if-gate report (coverage_gaps=[], saw_mux_if_emit=true, N/0 Verilator + both Yosys + Icarus); schema-version assertions (introspect + mcp) updated to 1.15; live docs (CHANGES/MEMORY/CODEBASE/README/USER_GUIDE/schema-doc) amended. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metric: Metrics::num_emitted_mux_if_blocks (= m.mux_if_gates.len(), #[serde(default)]) added beside num_emitted_multi_output_tasks + assigned in metrics::compute() + the metrics_count_emitted_mux_if_blocks lib proof (unmarked ⇒ 0, marked ⇒ 1). Schema: introspect/mod.rs SCHEMA_VERSION "1.14" → "1.15" + the const doc-comment rewritten to attribute 1.15 to num_emitted_mux_if_blocks (decision 0027) and demote 1.14 to the prior num_emitted_multi_output_tasks; 3 introspect lib assertions + 8 mcp lib assertions bumped to "1.15"; docs/AGENT_INTROSPECTION_SCHEMA.md §7 current-version statements (×3) → 1.15 + a new 1.14→1.15 changelog entry; README (×2 envelope refs) + USER_GUIDE (×1 envelope ref) + CODEBASE_ANALYSIS.md (envelope schema_version + a 1.14→1.15 list entry) bumped; the num_emitted_multi_output_tasks @ 1.14 historical attributions (metrics.rs comment, README/USER_GUIDE metric lines) left intact. Gate: tool_matrix gains const MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO = 4, the --mux-if-gate CLI flag, ScenarioSet::MuxIfSweep, ModuleReport.emitted_mux_if (sv_text.contains("__cv")), CoverageSummary.saw_mux_if_emit + merge, MatrixReport.mux_if_gate, the run-plan units+fail-on-gap branches, the mutual-exclusion count+message, select_scenario_set + build_scenarios dispatch, build_mux_if_sweep_scenarios + mux_if_focus_config (comb-only node-id+egraph, mux_if_emit_prob=1.0, comb_mux_prob=0.9, comb_mux_encoding_prob=1.0 forcing the encoded chained-ternary path that yields plain GateOp::Mux gates), the summarize-coverage block, the early-return gap arm, the slug arms, test_cli default, 5 cargo-portable proofs, and 8 ModuleReport fixture extensions. Banked clean anvil-mux-if-gate-r1 (3 scenarios, 12 modules, coverage_gaps=[], saw_mux_if_emit=true, 12/12 emitting __cv / 215 blocks, Verilator 12/0 + Yosys both 12/0 + Icarus 12/0, exit 0). Book example JSONs + knob user docs deferred to .15b.3. Default-off / DUT byte-identical. Frontier → .15b.3.`
  Verification: `cargo check --all-targets clean; cargo fmt --all --check clean; cargo clippy --all-targets -- -D warnings clean; cargo test --lib 616 passed / 2 ignored (615 + 1 new metrics_count_emitted_mux_if_blocks proof; umbrella DUT-byte-identical proofs green); cargo test --bin tool_matrix 89 passed / 1 ignored (84 + 5 new mux-if-gate proofs); cargo test --test snapshots 6/6 byte-identical (default-off — the 0.0 path never marks). Banked --mux-if-gate (--yosys-mode both --iverilog-compile) at anvil-mux-if-gate-r1: 3 scenarios, 12 modules, mux_if_gate=true, scenario_set=mux-if-sweep, coverage_gaps=[], saw_mux_if_emit=true, 12/12 modules emit a __cv block (215 total num_emitted_mux_if_blocks across the report — the metric flows through the per-module Metrics into the report), Verilator pass/fail 12/0, Yosys without-abc 12/0, with-abc 12/0, Icarus compile 12/0; gate exit code 0 (coverage-gap gate satisfied). All schema-version assertions read "1.15".`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.15b.2 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.15b.3`
  Status: `done`
  Goal: `The user-facing docs closeout for the seventh structured surface (the procedural always_comb if/else projection of a Mux, decision 0027): a book/src/structured-emission.md "## The seventh surface" section with a byte-verified before/after example, the mux_if_emit_prob knob entry in book/src/knobs.md + USER_GUIDE.md + README "Current CLI truth", the --mux-if-gate entry in USER_GUIDE + README, the deferred book example-JSON schema_version 1.14 -> 1.15 refresh, and a docs/knowledge/mux-if-emit.md KM how-to card. Docs-only / DUT byte-identical.`
  Acceptance: `book section + knob/flag/gate entries authored with a byte-verified example; book example-JSON schema bumps done; KM card added + KNOWLEDGE_MAP.md regenerated in sync; mdbook build + check_knowledge_map + check_memory_architecture green; cargo test --test book_examples 3/3 (the new bash block book-test: skip-marked); no src/ touched ⇒ DUT byte-identical. Committed through COMMIT.md with the leaf id.`
  Result: `Done — the SEVENTH structured surface is delivered end-to-end; .15b / .15 close. book/src/structured-emission.md gains a "## The seventh surface: a procedural if/else" section: intro (first procedural-conditional shape; reuses the 0014 output-var + passthrough; own mux_if_emit_prob knob; num_emitted_mux_if_blocks @ schema 1.15) + a byte-verified seed-1 before/after (two muxes — mux_0 = (slice_0)?(4'hf):(4'h0) and mux_1 = (eq_0)?(4'he):(mux_0) — projected to two <wire>__cv always_comb if/else blocks + passthrough assigns, generated from a small comb-only comb_mux_encoding_prob=1.0 shape and confirmed Verilator -Wall Delta=0 vs OFF + iverilog rc=0) + "What gets wrapped" + "How anvil proves it" + a book-test:skip "Reproducing it" block. book/src/knobs.md gains the mux_if_emit_prob entry; USER_GUIDE.md gains the mux_if_emit_prob knob entry + the --mux-if-gate matrix entry; README "Current CLI truth" gains the mux_if_emit_prob bullet + the --mux-if-gate bullet. Deferred book example-JSON schema_version bumps 1.14 -> 1.15 (api-tools.md x3, agent-mcp.md x1; the 1.11 analyze/coverage examples are pre-existing drift, out of scope). docs/knowledge/mux-if-emit.md KM how-to card added (mirroring multi-output-task-emit) + KNOWLEDGE_MAP.md regenerated. ROADMAP.md structured-emission lane updated (seventh surface delivered end-to-end; lane at no-current-frontier). No src/ touched ⇒ DUT byte-identical. The lane returns to a no-current-frontier boundary; .16+ (N-way CaseMux -> if/else if, nested/multi-level generate, interface/modport) PNT-selected at the boundary.`
  Verification: `Docs-only ⇒ no src/ touched ⇒ cargo check/clippy/fmt/test --lib + snapshots unaffected (DUT byte-identical). mdbook build book rc=0; bash knowledge-map/scripts/check_knowledge_map.sh OK (facts valid, ids unique, map in sync — mux-if-emit card indexed); bash scripts/check_memory_architecture.sh green; cargo test --test book_examples 3/3 passed in 82.65s (the new "## Reproducing it" bash block carries <!-- book-test: skip -->, preserving the byte-identical book-runnable contract). The byte-verified seed-1 example was generated from ./target/debug/anvil and confirmed: ON adds zero Verilator -Wall warnings vs OFF (Delta=0; the only warning is DECLFILENAME, identical ON/OFF and absent when the file is named after the module as the gate does), iverilog -g2012 compiles rc=0.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.15b.3 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.16`
  Status: `done`
  Goal: `Pick the EIGHTH structured surface at the no-frontier boundary (feedback_pick_and_roll_at_no_frontier) and record it as a decision + design leaf (no source change). The surface = a default-off, valid-by-construction procedural always_comb if/else if PRIORITY CHAIN emit-projection of a CaseMux gate (the N-way selection it renders today as a parallel case (sel) ... default statement) — the recorded decision-0027 follow-up, distinct from the seventh surface (N-way chain vs single 2:1 Mux conditional) and from the case render (sequential-priority vs parallel-match). Run a fresh empirical probe (Verilator -Wall 2012/2017/2023 + both Yosys modes + Icarus + iverilog sim-equiv) before authoring the decision. Own case_mux_if_emit_prob knob + num_emitted_case_mux_if_chains metric (schema 1.15 -> 1.16 at impl) + --case-mux-if-gate / saw_case_mux_if_emit (metric-keyed detection). Split .16 (design) + .17 (impl, pre-split .17a/.17b) + future .18+.`
  Acceptance: `A decision record docs/decisions/0028-*.md (with answers: front-matter) + an INDEX row + KNOWLEDGE_MAP.md regenerated in sync; the .16 leaf recorded (tree split, current frontier -> .17, decisions/verification/commit/changelog entries); the stale parent .15/.15b flipped done; ROADMAP owner-directed-lane #2 + TASK_TREE.md row updated; docs/workflow self-checks clean (check_doctrines.sh, check_knowledge_map.sh, check_memory_architecture.sh, mdbook build); no source change (DUT byte-identical). Committed through COMMIT.md with the leaf id.`
  Result: `Done. Decision 0028 picks the eighth structured surface — a default-off, valid-by-construction procedural always_comb if/else if priority-chain emit-projection of a CaseMux gate. The CaseMux renders today (the structured-case always_comb block) as a parallel case (sel) SW'dk: g = arm_k; default: g = W'h0; endcase; the projection re-expresses that case body as if (sel == SW'd0) g = arm_0; else if (sel == SW'd1) g = arm_1; ... else g = W'h0; — a priority chain of selector-equality tests, behaviour-preserving because the case labels SW'd0..SW'd{k-1} are distinct constants by construction (so priority == parallel) and the trailing else covers exactly the case default. Simpler than the seventh surface: the CaseMux is ALREADY an always_comb-written logic var, so NO <g>__cv output var + passthrough is needed (rejected as unnecessary) — only the always_comb body swaps case...endcase -> if...else. It is genuinely distinct from the seventh surface (N-way CaseMux chain vs single 2:1 Mux conditional; GateOp::CaseMux vs GateOp::Mux) and from the existing case render (sequential-priority if/else if vs parallel-match case — a different frontend/synth code path). Candidate = a CaseMux that renders as the dynamic always_comb case (render_static_structured_gate returns None — non-constant selector); CasezMux excluded (its casez ? wildcards need a masked comparison — the recorded follow-up); first cut = the plain equality CaseMux, mirroring the seventh surface scoping to the 2:1 Mux. Own case_mux_if_emit_prob knob (separate from mux_if_emit_prob; reusing one rejected) + num_emitted_case_mux_if_chains metric (schema 1.15 -> 1.16 at impl) + --case-mux-if-gate / saw_case_mux_if_emit (keyed on the metric > 0, since this surface introduces no new identifier token — strictly more robust than a text scan). Chosen over nested/multi-level generate (no by-construction source) and interface/modport (empirically disqualified since .7). Default-off / DUT byte-identical. Split .16 (design, this leaf) + .17 (impl, pre-split .17a design-detail + .17b impl) + future .18+. No source change. Also flipped the stale parent .15/.15b active -> done (all their children were done; the prior-surface convention marks closed surface parents done — .5/.6/.6b/.13).`
  Verification: `Fresh empirical probe this session (Verilator 5.046 + Yosys 0.64 + Icarus 13.0 + iverilog 13.0): the procedural always_comb if/else if priority chain (sel-width 3, 5 arms + default, 4-bit data) is accepted warning-clean by Verilator --lint-only -Wall under --language 1800-2012/2017/2023, by Yosys synth -noabc (32 cells: 20 $_MUX_ / 3 $_NOT_ / 9 $_OR_, no warnings) and synth -noabc; abc -fast; opt -fast; check (no warnings/errors), and by iverilog -g2012 (compile rc=0); iverilog+vvp prove the chain bit-equal to the parallel case (sel) ... default form over 20000 random vectors PLUS an exhaustive 8-value selector sweep (EQUIV OK). Probe files: scratchpad/probe8/{probe_chain.sv,probe_case.sv,tb_equiv.sv}. Docs-only => cargo check/clippy/fmt/test --lib unaffected (no src/ touched); DUT byte-identical. check_doctrines.sh green (4 doctrines); check_knowledge_map.sh green (0028 answers folded into the regenerated KNOWLEDGE_MAP.md); check_memory_architecture.sh green (0028 indexed); mdbook build clean.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.16 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.17`
  Status: `done`
  Goal: `Implement the eighth structured surface (decision 0028): the procedural always_comb if/else if priority-chain emit-projection of a CaseMux gate. case_mux_if_emit_prob knob + Module.case_mux_if_gates carrier + new src/ir/case_mux_if_emit.rs gen-time mark (dynamic-selector CaseMux predicate) + the emitter structured-case body branch (case...endcase -> if...else if over the same operand refs + W'h0 default) + num_emitted_case_mux_if_chains metric (schema 1.15 -> 1.16) + tool_matrix --case-mux-if-gate / saw_case_mux_if_emit (metric-keyed) + book/USER_GUIDE/KM. Default-off / DUT byte-identical. Pre-split .17a (design-detail) + .17b (impl, itself .17b.1 live / .17b.2 metric+gate / .17b.3 docs).`
  Children: `STRUCTURED-EMISSION-EXPANSION.17a`, `STRUCTURED-EMISSION-EXPANSION.17b`

- ID: `STRUCTURED-EMISSION-EXPANSION.17a`
  Status: `done`
  Goal: `Design-detail leaf (no source): ground decision 0028 in the real src/ir/mux_if_emit.rs (the annotation-pass template), src/emit/sv.rs (the structured-case always_comb loop + render_static_structured_gate's CaseMux static-collapse test), src/gen/mod.rs (the seven-pass roll chain), src/config.rs (the *_emit_prob knob touch points), src/main.rs (the clap flag + overlay), src/ir/types.rs (the *_gates carriers + GateOp::CaseMux). Pin all seven impl points (the dynamic-selector CaseMux candidate predicate excluding constant selectors + sibling marks + CasezMux; Module.case_mux_if_gates: BTreeSet<NodeId>; the in-place emitter case->if/else-if body branch reusing the same operand refs + W'h0 default; run annotate_case_mux_if_gates last; the case_mux_if_emit_prob knob + flag; the num_emitted_case_mux_if_chains metric schema 1.15->1.16; the metric-keyed --case-mux-if-gate gate + saw_case_mux_if_emit + case_mux_prob-biased focus config; the byte-identical/RNG argument). DEVELOPMENT_NOTES design-detail entry + the .17b shape + rejected alternatives. No source change.`
  Acceptance: `A DEVELOPMENT_NOTES design-detail entry resolving the points grounded in real code; tree split recorded (.17b impl, pre-split .17b.1/.17b.2/.17b.3); no source change; docs/workflow self-checks clean.`
  Result: `Done. DEVELOPMENT_NOTES "CaseMux if/else if priority-chain surface — impl design-detail — .17a" entry resolves all seven points grounded in a fresh read of the real code. The pass mirrors src/ir/mux_if_emit.rs but is SIMPLER (a CaseMux is already an always_comb-written logic var, so no <g>__cv output var + passthrough — only the always_comb body swaps case...endcase -> if...else if). (0) Candidate = a Node::Gate op GateOp::CaseMux whose selector operands[0] is NOT a Node::Constant (the dynamic-selector test — the exact inverse of render_static_structured_gate's CaseMux arm constant_value(operands[0]).is_some() at sv.rs:2077-2086), checked locally in ir/ with matches!(m.nodes[operands[0]], Node::Constant{..}) (no emit/ dependency), plus the robustness exclusion of every sibling mark (vacuous — no other pass marks a CaseMux); CasezMux excluded (casez ? wildcards need a masked comparison — the follow-up); param_env skipped. (1) Module.case_mux_if_gates: BTreeSet<NodeId> beside mux_if_gates (types.rs:537), serde-default-empty. (2) In the structured-case always_comb loop (sv.rs:667-753) branch the GateOp::CaseMux arm (:690-702) on m.case_mux_if_gates.contains(&idx): marked => if (sel == SW'd0) name = data_0; else if ... else name = W'h0; reusing the SAME sel/sel_width/node_ref(data) the case arm computes + the same W'h0 default (the shared :747 tail becomes the trailing else; endcase omitted); unmarked => case...endcase verbatim. The static-collapse continue at :685-687 already skips constant-selector CaseMux before this arm, and the predicate excludes them, so the two agree. (3) Run annotate_case_mux_if_gates LAST (eighth guarded call site after mux_if at gen/mod.rs:160 / :409; ordering not load-bearing for exclusion but follows the convention; minimal blast radius). (4) case_mux_if_emit_prob knob (default 0.0) mirroring mux_if_emit_prob's six config.rs touch points (default fn :118, field :1032, Default :1281, validate-probs :1664, apply :1893, Overrides :2018) + --case-mux-if-emit-prob clap flag (main.rs :551/:1171). (5) num_emitted_case_mux_if_chains (= case_mux_if_gates.len()) => schema 1.15 -> 1.16 at .17b.2; because static selectors are excluded, len() == the true emitted-chain count (no over-count). (6) tool_matrix --case-mux-if-gate + ScenarioSet::CaseMuxIfSweep + case_mux_if_focus_config (comb-only, node-id+egraph, case_mux_if_emit_prob=1.0, case_mux_prob biased high) + ModuleReport.emitted_case_mux_if = module_metrics.num_emitted_case_mux_if_chains > 0 (METRIC-KEYED, no new text token — strictly more robust than scanning if(==), which FSM decode blocks also contain) + saw_case_mux_if_emit; templated on --mux-if-gate. (7) default 0.0 => pass skipped => zero draws => byte-identical; prob=1.0 gen_bool short-circuits; the mark leaves the flat IR / validators / CSE / canonical_module_signature untouched (the mux_if marking_leaves_identity proof, replicated). .17b proof plan (~8 lib proofs + snapshots 6/6 + forced ON-vs-OFF sweep Δ=0 + sim-equiv 20000 vectors + the banked gate) + the .17b pre-split (.17b.1/.17b.2/.17b.3) recorded. No source change. Rejected alternatives: marking all CaseMux incl. static + relying on the emitter continue (metric over-counts); a <g>__pc output var + passthrough (unnecessary — already an always_comb var); reusing mux_if_emit_prob (separate surface); unique/priority if qualifiers (the bare chain is maximally portable).`
  Verification: `this STRUCTURED-EMISSION-EXPANSION.17a commit. Docs-only => no src/ touched => cargo check/clippy/fmt/test --lib unaffected (the .15b.2 bank holds: cargo test --lib 616 / --bin tool_matrix 89 / snapshots 6/6); DUT byte-identical. bash scripts/check_doctrines.sh green (4 doctrines); check_knowledge_map.sh + check_memory_architecture.sh green (no card change — 0028 already carries answers:); mdbook build clean. Grounded line refs verified against current HEAD: render_static_structured_gate sv.rs:2069 (CaseMux arm :2077-2086), the structured-case always_comb loop sv.rs:667-753 (static-collapse continue :685, CaseMux arm :690, default/endcase tail :747-749), the gen/mod.rs roll chain :89-160 (single) / :323-409 (design), the config.rs mux_if_emit_prob touch points :118/:1032/:1281/:1664/:1893/:2018, the main.rs flag :551/:1171, types.rs mux_if_gates :537 + GateOp::CaseMux :2341.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.17a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.17b`
  Status: `done`
  Goal: `Implement the eighth structured surface per the .17a design. Pre-split .17b.1 (live surface: case_mux_if_emit_prob knob + --case-mux-if-emit-prob flag + Module.case_mux_if_gates + new src/ir/case_mux_if_emit.rs (annotate_case_mux_if_gates, the dynamic-selector CaseMux predicate, run last) + src/ir/mod.rs registration + two guarded gen/mod.rs rolls (after mux_if) + the src/emit/sv.rs structured-case body branch (case->if/else-if) + ~8 lib proofs) + .17b.2 (num_emitted_case_mux_if_chains metric @ schema 1.15->1.16 + tool_matrix --case-mux-if-gate + saw_case_mux_if_emit (metric-keyed)) + .17b.3 (user docs: book/knobs/USER_GUIDE/README/KM). Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.17b.1`, `STRUCTURED-EMISSION-EXPANSION.17b.2a`, `STRUCTURED-EMISSION-EXPANSION.17b.2b`, `STRUCTURED-EMISSION-EXPANSION.17b.3` (the `.17b.2` metric+gate leaf pre-split into `.17b.2a` metric+schema + `.17b.2b` the repo-owned gate, per the `.6b.2a`/`.6b.2b` / `.12b.2a`/`.12b.2b` convention)

- ID: `STRUCTURED-EMISSION-EXPANSION.17b.1`
  Status: `done`
  Goal: `The live eighth-surface source change: Config::case_mux_if_emit_prob (default 0.0) + --case-mux-if-emit-prob flag + Module.case_mux_if_gates: BTreeSet<NodeId> + new src/ir/case_mux_if_emit.rs (annotate_case_mux_if_gates, the dynamic-selector CaseMux candidate predicate excluding constant selectors + CasezMux + sibling marks, run last) + src/ir/mod.rs registration + two guarded gen/mod.rs rolls (after mux_if, single + design) + the src/emit/sv.rs structured-case always_comb body branch (case...endcase -> if...else if over the same operand refs + W'h0 default; the parallel case/endcase suppressed for a marked gate) + ~8 lib proofs. No metric/schema bump (the .17b.2 metric bumps 1.15->1.16; the knob rides the version). Default-off / DUT byte-identical (snapshots 6/6); a forced case_mux_if_emit_prob=1.0 ON-vs-OFF generated-RTL sweep proving the priority chain fires + Verilator -Wall Delta=0 vs OFF + both Yosys + Icarus + iverilog sim-equiv to the parallel case.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new case_mux_if proofs; cargo test --bin tool_matrix green (unaffected); cargo test --test snapshots 6/6 byte-identical (default-off); a forced case_mux_if_emit_prob=1.0 sample emits an if/else-if priority chain + lints clean (Verilator -Wall Delta=0 vs OFF + both Yosys + Icarus) + is sim-equiv to the inline reference; CODEBASE_ANALYSIS + DEVELOPMENT_NOTES updated. Committed through COMMIT.md with the leaf id.`
  Result: `Done, implemented exactly per the .17a design (no deviations). New src/ir/case_mux_if_emit.rs: gate_qualifies (a GateOp::CaseMux with >= 1 arm whose selector operands[0] is NOT a Node::Constant — the dynamic-selector test; not in function_emit_gates / generate_loop_gates / task_emit_gates / soft_union_slice_gates / mux_if_gates / multi_output_task_groups[keys|values] / cone_function_gates[keys|interiors]) + annotate_case_mux_if_gates (collect-then-roll one gen_bool(p) per candidate into m.case_mux_if_gates; param_env skipped) + 9 lib proofs (prob_one marks a dynamic CaseMux; constant_selector excluded; prob_zero byte-identical; non-CaseMux excluded; CasezMux excluded; sibling-marked excluded; param_env skipped; identity/node-count untouched; the end-to-end emit proof: a marked dynamic CaseMux emits if (sel==W'd0) g = arm_0; else if ... else g = W'h0; and no case/endcase, unmarked emits case (sel) ... endcase). Module.case_mux_if_gates: BTreeSet<NodeId> (ir/types.rs, Module derives Default => empty); ir/mod.rs registration (alphabetical, rustfmt-sorted). Config::case_mux_if_emit_prob (config.rs: default_case_mux_if_emit_prob=0.0 + #[serde(default)] field + Default-construction entry + the validate probs-list entry + the Overrides Option<f64> + the apply); --case-mux-if-emit-prob clap flag + overlay wiring (main.rs). Two guarded gen/mod.rs rolls AFTER mux_if (single generate_module + design generate_design). emit/sv.rs: the GateOp::CaseMux match arm branches on m.case_mux_if_gates.contains(&(idx as NodeId)) (the if/else-if chain reusing the same sel/sel_width/node_ref(data) + W'h0 default vs the case body), and the shared default/endcase tail gains the same !contains(...) guard (a marked gate emits only its own trailing else). No metric/schema bump (rides the version; .17b.2 bumps 1.15->1.16). CODEBASE_ANALYSIS.md gains the ir/case_mux_if_emit.rs module-tree entry; DEVELOPMENT_NOTES.md gains the .17b.1 impl-time note. Default-off / DUT byte-identical. Frontier -> .17b.2.`
  Verification: `this STRUCTURED-EMISSION-EXPANSION.17b.1 commit. cargo check --all-targets clean (4.67s); cargo fmt --all --check clean (after rustfmt sorted the new ir/mod.rs decl alphabetically); cargo clippy --all-targets -- -D warnings clean; cargo test --lib 625 passed / 2 ignored (616 + 9 new case_mux_if proofs; umbrella DUT-byte-identical proofs green); cargo test --bin tool_matrix 89 passed / 1 ignored (unaffected — the new Config field defaults 0.0); cargo test --test snapshots 6/6 byte-identical (default-off — the 0.0 path never calls the pass). Forced case_mux_if_emit_prob=1.0 sweep (scratchpad/probe8/, comb-only --case-mux-prob 0.9, 8 seeds): every dynamic CaseMux projects to an if/else-if chain (seed 2: 7 CaseMux -> 7 chains, 14 else if, 0 residual case; seeds 1-5/11/13 similar; seed 7 has no CaseMux). Seed 2: Verilator --lint-only -Wall warning count ON == OFF (Delta=0) on all three standards (1800-2012/2017/2023 — the 3 pre-existing warnings are identical ON/OFF; the projection adds none, incl. for exhaustive selectors whose trailing else mirrors the case default); Yosys synth -noabc and abc -fast; opt -fast; check both 0 warnings/errors; iverilog -g2012 compiles (rc=0). Generated-RTL ON-vs-OFF sim-equiv (seed 2, both modules in one tb with the OFF module renamed mod_ref): iverilog+vvp prove the ON module bit-equal to OFF across 20000 random vectors on all 3 outputs (GEN-RTL SIM-EQUIV OK). The standalone construct probe (.16) already proved the chain === the parallel case over 20000 vectors + an exhaustive selector sweep. dump-config surfaces case_mux_if_emit_prob.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.17b.1 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.17b.2a`
  Status: `done`
  Goal: `The eighth-surface metric + introspection schema bump. Add Metrics::num_emitted_case_mux_if_chains (= m.case_mux_if_gates.len(), #[serde(default)]) in metrics::compute() + a lib proof ⇒ bump introspection SCHEMA_VERSION 1.15 -> 1.16 across all current-output refs (introspect const + doc-comment + 3 assertions, 8 mcp assertions, docs/AGENT_INTROSPECTION_SCHEMA.md current-version + a 1.15->1.16 changelog entry, README + USER_GUIDE + CODEBASE envelope; historical num_emitted_mux_if_blocks @ 1.15 attributions intact; book example JSONs deferred to .17b.3). Default-off / DUT byte-identical. Split .17b.2 into .17b.2a (this, metric+schema) + .17b.2b (the repo-owned tool_matrix --case-mux-if-gate).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new metric proof + all schema-version assertions at 1.16; cargo test --test snapshots 6/6 byte-identical (default-off); live --introspect shows schema_version 1.16 + num_emitted_case_mux_if_chains 0 default / > 0 forced; live docs amended. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metric: Metrics::num_emitted_case_mux_if_chains (= m.case_mux_if_gates.len(), #[serde(default)]) added beside num_emitted_mux_if_blocks + assigned in metrics::compute() + the metrics_count_emitted_case_mux_if_chains lib proof (unmarked => 0, marked dynamic CaseMux => 1). Exact because the annotation pass excludes constant-selector CaseMux, so every counted gate emits one chain. Schema: introspect/mod.rs SCHEMA_VERSION "1.15" -> "1.16" + the const doc-comment rewritten to attribute 1.16 to num_emitted_case_mux_if_chains (decision 0028) and demote 1.15 to the prior num_emitted_mux_if_blocks; 3 introspect lib assertions + 8 mcp lib assertions bumped to "1.16"; docs/AGENT_INTROSPECTION_SCHEMA.md "today both are early" example + "This document defines" + the §8 checklist line -> 1.16 + a new 1.15->1.16 changelog entry; README (×2: the --introspect envelope + the analyze schema) + USER_GUIDE (×1: the --sv-version row envelope ref) + CODEBASE_ANALYSIS.md (the envelope schema_version "1.15"->"1.16" + a 1.15->1.16 bump-list entry) bumped; the num_emitted_mux_if_blocks @ 1.15 historical landing attributions (README/USER_GUIDE knob-desc lines, CODEBASE metric entry + bump-list) left intact. Book example JSONs deferred to .17b.3 (the .15b.2/.15b.3 precedent). Default-off / DUT byte-identical. Frontier -> .17b.2b.`
  Verification: `this STRUCTURED-EMISSION-EXPANSION.17b.2a commit. cargo check --all-targets clean; cargo fmt --all --check clean; cargo clippy --all-targets -- -D warnings clean; cargo test --lib 626 passed / 2 ignored (625 + 1 new metrics_count_emitted_case_mux_if_chains proof; all introspect + mcp schema_version assertions green at "1.16"; umbrella DUT-byte-identical proofs green); cargo test --test snapshots 6/6 byte-identical (default-off — the metric is a post-hoc RTL-invisible count). Live --introspect: default (seed 42) => schema_version "1.16" + module_metrics.num_emitted_case_mux_if_chains 0; forced (seed 2, --flop-prob 0 --case-mux-prob 0.9 --case-mux-if-emit-prob 1.0) => "1.16" + 53. Historical "landed at schema X" attributions left intact (num_emitted_mux_if_blocks @ 1.15).`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.17b.2a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.17b.2b`
  Status: `done`
  Goal: `The eighth-surface repo-owned downstream gate. Add tool_matrix --case-mux-if-gate (ScenarioSet::CaseMuxIfSweep + a case_mux_prob-biased case_mux_if_focus_config × the three strategies + ModuleReport.emitted_case_mux_if = module_metrics.num_emitted_case_mux_if_chains > 0 [METRIC-KEYED, no new text token] + CoverageSummary.saw_case_mux_if_emit + MatrixReport.case_mux_if_gate + the gap arm + a units floor + ~5 proofs + fixtures), templated on --mux-if-gate, banked clean. Default-off / DUT byte-identical.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --bin tool_matrix green incl. the new gate proofs; cargo test --test snapshots 6/6 byte-identical; a banked clean --case-mux-if-gate report (coverage_gaps=[], saw_case_mux_if_emit=true, N/0 Verilator + both Yosys + Icarus); README + USER_GUIDE + CODEBASE gate entries. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Repo-owned tool_matrix --case-mux-if-gate landed, templated 1:1 on --mux-if-gate across ~30 touch points in src/bin/tool_matrix.rs: CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO = 4 + the --case-mux-if-gate CLI flag + ScenarioSet::CaseMuxIfSweep + build_case_mux_if_sweep_scenarios + case_mux_if_focus_config + ModuleReport.emitted_case_mux_if (METRIC-KEYED: = prepared.metrics.num_emitted_case_mux_if_chains > 0, NOT a text token — a marked CaseMux emits no new identifier, only the always_comb body swaps case→if/else-if; a text scan for if(==) would also match FSM decode blocks) + CoverageSummary.saw_case_mux_if_emit + merge + MatrixReport.case_mux_if_gate + run-plan units/fail-on-gap + select/build dispatch + mutual-exclusion count/msg + the summarize-module-coverage block + the early-return gap arm + the three exhaustive match arms (no-op / required_categories / required_knobs) + scenario_set_slug "case-mux-if-sweep" + artifact_kind_slug + test_cli default + 5 cargo-portable proofs + 8 fixture extensions. The focus config diverges from --mux-if-gate's Mux-biasing in ONE load-bearing way: it sets comb_mux_prob = 0.0 (not the default 0.1) and case_mux_prob = 0.9, because in cone.rs comb_mux rolls BEFORE case_mux and short-circuits — a high comb_mux_prob would starve the case-mux roll. No comb_mux_encoding_prob steering is needed (a CaseMux selector is a generated dynamic cone by construction; no encoding-path trap, the inverse of the seventh surface). Default-off (case_mux_if_emit_prob = 0.0) ⇒ DUT byte-identical. Banked clean anvil-case-mux-if-gate-r1.`
  Verification: `this STRUCTURED-EMISSION-EXPANSION.17b.2b commit. cargo check --all-targets clean; cargo fmt --all --check clean; cargo clippy --all-targets -- -D warnings clean (one doc_lazy_continuation fixed: reworded a wrapped doc line that began with "+" so it is not parsed as a markdown list bullet); cargo test --bin tool_matrix 89→94 passed / 1 ignored (5 new proofs: case_mux_if_gate_flag_defaults_false_and_parses, case_mux_if_gate_selects_set_and_raises_units, case_mux_if_gate_is_mutually_exclusive_with_other_gates, case_mux_if_sweep_scenarios_force_the_knob, case_mux_if_sweep_gaps_require_the_fact); cargo test --test snapshots 6/6 byte-identical (default-off). Banked clean ./target/release/tool_matrix --case-mux-if-gate --yosys-mode both --iverilog-compile --out anvil-case-mux-if-gate-r1: 3 scenarios / 12 modules / 12 emitting a chain / 83 chains, coverage_gaps = [], saw_case_mux_if_emit = true, case_mux_if_gate = true, Verilator 12/0 + Yosys without-abc 12/0 + Yosys with-abc 12/0 + Icarus compile 12/0, exit 0. Spot-checked emitted SV (int_nodeid_egraph_case_mux_if/mod_2_0000.sv): always_comb begin if (slice_0 == 1'd0) … else if (slice_0 == 1'd1) … end — exactly the designed priority chain.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.17b.2b commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.17b.3`
  Status: `done`
  Goal: `The eighth-surface user docs (DOCS-ONLY ⇒ DUT byte-identical, NOT code-gated). A book/src/structured-emission.md "## The eighth surface: a procedural if/else if priority chain" section (byte-verified before/after example) + the chapter-intro surface list + the case_mux_if_emit_prob entry in book/src/knobs.md + USER_GUIDE.md + README.md "Current CLI truth" + the deferred book example-JSON schema_version 1.15 -> 1.16 refresh (api-tools.md ×3 + agent-mcp.md ×1, also the stale seed-42 run_id 3f1cad578805bd04 -> ee39c1e3df8192dd from the .17b.1 Config-field addition) + a docs/knowledge/case-mux-if-emit.md KM card (KNOWLEDGE_MAP.md regenerated). On completion .17b / .17 close ⇒ EIGHTH surface delivered end-to-end.`
  Acceptance: `mdbook build book clean; cargo test --test book_examples green (the new Reproducing-it bash block is book-test: skip with a reason); bash knowledge-map/scripts/check_knowledge_map.sh OK (card valid, ids unique, map in sync); the byte-verified before/after example matches real emitter output; no src/ touched ⇒ DUT byte-identical. Committed through COMMIT.md with the leaf id.`
  Result: `Done. (1) book/src/structured-emission.md: a new "## The eighth surface: a procedural if/else if priority chain" section — the byte-verified seed-1 before/after (a dynamic 1-bit-selector CaseMux: parallel always_comb case -> if (slice_0 == 1'd0) ... else if (slice_0 == 1'd1) ... else ...; NO __cv passthrough since a CaseMux is already an always_comb var), the "what gets wrapped" boundary (dynamic-selector CaseMux only; constant-selector + CasezMux + plain Mux excluded; body swaps in place), the "how anvil proves it" two-mechanism block (the exact metric + the metric-keyed gate + lib proofs), the decision-0028 rationale + CasezMux follow-up, and the "Reproducing it" book-test: skip bash block; plus the chapter-intro surface list extended to name the procedural if/else and the if/else if priority chain. (2) book/src/knobs.md: the case_mux_if_emit_prob entry after mux_if_emit_prob (own knob, simpler-than-seventh no-__cv, exclusions, schema 1.16, metric-keyed gate). (3) USER_GUIDE.md + README.md "Current CLI truth": the case_mux_if_emit_prob knob bullet. (4) The deferred book example-JSON schema_version 1.15 -> 1.16 refresh (api-tools.md ×3 + agent-mcp.md ×1) + the stale seed-42 run_id 3f1cad578805bd04 -> ee39c1e3df8192dd (the run_id is an FNV hash over lane+seed+knobs_json, which gained case_mux_if_emit_prob at .17b.1; verified live: seed 42 -> ee39c1e3df8192dd, schema 1.16, 80383 bytes — all match the example). (5) docs/knowledge/case-mux-if-emit.md KM card (16 answers + evidence + a runnable reverify) + KNOWLEDGE_MAP.md regenerated. Observed pre-existing drift NOT in this leaf's scope: agent-mcp.md's analyze-tool examples sit at schema 1.11 (frozen across .12/.13/.15/.17 — a separate long-standing state, flagged for a dedicated docs pass, not expanded here). DOCS-ONLY ⇒ no src/ touched ⇒ DUT byte-identical. .17b / .17 close ⇒ EIGHTH surface delivered end-to-end; lane returns to a no-frontier boundary.`
  Acceptance-evidence: `mdbook build book clean; cargo test --test book_examples 3/3 (skip_sentinels_have_reasons + harness_detects_a_broken_command + every_runnable_book_bash_block_succeeds); check_knowledge_map.sh OK (facts valid, ids unique, map in sync); the card reverify runs CLEAN (seed 1 forced case_mux_if_emit_prob=1.0 -> 1 "else if (" + iverilog compiles); the before/after example is the real seed-1 emitter output (Verilator -Wall identical ON/OFF, Yosys + iverilog clean).`
  Commit: `ee34e4c`

- ID: `STRUCTURED-EMISSION-EXPANSION.18`
  Status: `done`
  Goal: `Design/decision leaf: pick the NINTH structured surface autonomously at the no-frontier boundary, define its valid-by-construction discipline + opt-in knob + downstream gate, run a fresh empirical probe, and split the tree — before any code.`
  Acceptance: `A decision record naming the ninth surface, its construction discipline, its candidate set, its opt-in knob, and its downstream gate, backed by a fresh empirical tool-acceptance + sim-equivalence probe; no source change; self-checks clean.`
  Result: `Decision 0029. The ninth richer-structured surface is a default-off, opt-in, valid-by-construction procedural always_comb if/else if MASKED priority-chain emit-projection of a wildcard CasezMux gate — a behaviour-preserving re-expression of the N-way wildcard selection the CasezMux renders today as a parallel casez statement (src/emit/sv.rs :724; render_casez_pattern :2171 builds the SW'b<bits> ?-pattern), projected into a chain of MASKED equality tests (sel & care_mask) == value_masked writing the gate's existing always_comb-written logic var. It generalizes the eighth surface's bare-equality CaseMux chain (decision 0028) to the wildcard CasezMux, reusing the established care_mask = (~wildcard_mask) & sel_mask idiom from metrics.rs:2940 / compact.rs:603 (match = (sel & care_mask) == (pattern & care_mask)). Candidate = a dynamic-selector CasezMux (selector operand not a Node::Constant; a constant-selector CasezMux statically collapses to a continuous assign and is excluded, keeping the chain count exact); CaseMux owned by the eighth surface, ForFold + all sibling marks excluded; the pass runs LAST. Simpler than the seventh surface — a CasezMux is already an always_comb-written logic var, so NO __cv output var + passthrough; only the always_comb body swaps casez...endcase -> if...else if (the eighth-surface precedent). FRESH EMPIRICAL PROBE this session (scratchpad/probe, grounded in a real ANVIL-emitted casez_mux_0 block): the concise sel ==? pattern wildcard-equality form is DISQUALIFIED — Yosys 0.64 read_verilog -sv rejects ==? with "syntax error, unexpected '?'" in BOTH repo modes — so the lowered masked-AND form ships; it is Verilator 5.046 -Wall --lint-only 1800-2012/2017/2023 + both Yosys modes (0 warnings, check passes) + Icarus iverilog -g2012 clean, and iverilog vvp EXHAUSTIVELY sim-equivalent to the parallel casez (128/128 disjoint vectors + 128/128 a hand-built overlapping-priority probe proving the chain preserves casez first-match priority in general, 0 mismatches). Generator facts pinned: build_casez_patterns (cone/motifs.rs:832) uses wildcard_bits=1 ⇒ arms NON-OVERLAPPING by construction + all-wildcard arm impossible ⇒ no constant-true condition. Own casez_mux_if_emit_prob knob + --casez-mux-if-emit-prob flag + num_emitted_casez_mux_if_chains metric (schema 1.16 -> 1.17 at impl) + --casez-mux-if-gate / saw_casez_mux_if_emit gate (metric-keyed, no new text token; casez_mux_prob-biased focus config with the correct earlier-selector-knob zeroing pinned at .19). Behaviour-preserving by construction; no new IR node / no new computed truth (the case_mux_if/mux_if precedent); default-off / DUT byte-identical. Rejected: the ==? operator (Yosys-rejected), reusing case_mux_if_emit_prob/mux_if_emit_prob, a __cv passthrough, unique/priority if qualifiers, a new IR node, generate-then-filter, changing the default. Split into .18 (done) + .19 (impl, pre-split .19a design-detail + .19b impl [.19b.1 live / .19b.2 metric+gate / .19b.3 docs]) + future (.20+: nested-multi-level generate / interface-modport). Decision 0029 + INDEX.md row + regenerated KNOWLEDGE_MAP.md; the stale parent-node SIX-surfaces/children-to-.13 summary brought current (EIGHT delivered, ninth picked, children .1-.19); docs/TASK_TREE.md row updated. No source change ⇒ DUT byte-identical.`
  Verification: `done`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.18 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.19`
  Status: `done`
  Goal: `Implement the ninth structured surface (the procedural always_comb if/else if MASKED priority-chain projection of a wildcard CasezMux) per decision 0029: the casez_mux_if_emit_prob knob + the gen-time annotation (a new src/ir/casez_mux_if_emit.rs beside case_mux_if_emit.rs) + Module.casez_mux_if_gates: BTreeSet<NodeId> + the emit/sv.rs structured-case body branch (casez...endcase -> masked if/else if over the same operand refs + per-arm care_mask/value_masked from the pattern/mask constants + W'h0 default; no __cv) + the num_emitted_casez_mux_if_chains metric (introspection schema 1.16 -> 1.17) + the metric-keyed tool_matrix --casez-mux-if-gate / saw_casez_mux_if_emit downstream-clean gate (casez_mux_prob-biased focus config) + book/USER_GUIDE/KM. Default-off / DUT byte-identical. Pre-split into .19a (design-detail, grounded in the real CasezMux emitter section + render_casez_pattern + the case_mux_if_emit.rs annotation precedent) + .19b (impl, itself .19b.1 live / .19b.2 metric+gate / .19b.3 docs).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test green incl. new casez_mux_if proofs + the schema 1.17 assertions; cargo test --test snapshots byte-identical (default-off); a repo-owned tool_matrix --casez-mux-if-gate banked clean (coverage_gaps = [] / saw_casez_mux_if_emit / Verilator + both Yosys + Icarus). Default-off / DUT byte-identical. Committed through COMMIT.md per slice with the leaf id.`
  Children: `STRUCTURED-EMISSION-EXPANSION.19a`, `STRUCTURED-EMISSION-EXPANSION.19b`
  Result: `Done 2026-06-23. .19a (impl design-detail, DEVELOPMENT_NOTES.md, no source) + .19b (the live impl: .19b.1 live source / .19b.2 metric+gate [.19b.2a schema 1.17 / .19b.2b tool_matrix --casez-mux-if-gate, banked clean anvil-casez-mux-if-gate-r1] / .19b.3 docs) all done. The NINTH structured surface — the procedural always_comb if/else if MASKED priority chain (sel & care_mask) == value_masked projecting a wildcard CasezMux (decision 0029) — is delivered end-to-end: live behind casez_mux_if_emit_prob, metered at introspection schema 1.17, proven downstream-clean, and documented in the book/knobs/USER_GUIDE/README/KM.`

- ID: `STRUCTURED-EMISSION-EXPANSION.19a`
  Status: `done`
  Goal: `Design-detail leaf (no source change): ground decision 0029 (the ninth surface) in a fresh read of the real code — src/ir/case_mux_if_emit.rs (the annotation-pass template), src/emit/sv.rs (the GateOp::CasezMux structured-case arm + render_casez_pattern + the constant_value/bitmask/casez_pattern_matches helpers + the trailing-default suppression), src/gen/cone/motifs.rs (build_casez_patterns), src/metrics.rs / src/ir/compact.rs (the care_mask idiom), src/gen/mod.rs (the roll chain), src/config.rs, src/main.rs, src/ir/types.rs, src/ir/mod.rs, src/introspect/mod.rs. Pin every .19b impl point (the dynamic-selector CasezMux candidate predicate, the carrier, the in-place masked-chain emitter branch + the trailing-default suppression tweak, run last, the knob/flag, the metric+schema 1.16→1.17, the metric-keyed gate + focus config, the byte-identical/RNG argument) + the .19b proof plan. DEVELOPMENT_NOTES.md design-detail entry.`
  Acceptance: `A DEVELOPMENT_NOTES.md design-detail entry resolving every impl point grounded in real code (with cited line numbers); the empirical form-selection result recorded (==? disqualified, masked-AND ships); tree split recorded; no source change; docs/workflow self-checks clean.`
  Result: `Done. A DEVELOPMENT_NOTES.md "## 2026-06-23 — CasezMux masked if/else if priority-chain surface — impl design-detail — STRUCTURED-EMISSION-EXPANSION.19a" entry, mirroring the eighth surface's .17a, grounding decision 0029 in the real code with cited line numbers and resolving impl points 0–7: (0) candidate = a GateOp::CasezMux with a non-Constant selector + operands.len() >= 4, excluding CaseMux/case_mux_if + sibling marks + param_env; (1) Module.casez_mux_if_gates: BTreeSet<NodeId> + ir/mod.rs registration; (2) the in-place emit/sv.rs CasezMux arm branch computing per-arm care_mask = !wildcard_mask & sel_mask + value_masked = pattern_value & care_mask from the (value, mask) constants via the existing constant_value/bitmask helpers, emitting (sel & SW'h{care}) == SW'h{val} chained + trailing else W'h0, NO __cv (a CasezMux is already an always_comb var), plus the :769 trailing-default suppression tweak to also exclude marked casez gates; (3) run annotate_casez_mux_if_gates LAST (after case_mux_if) in both gen/mod.rs paths; (4) Config::casez_mux_if_emit_prob + --casez-mux-if-emit-prob flag at all six config.rs touch points + Overrides; (5) Metrics::num_emitted_casez_mux_if_chains = m.casez_mux_if_gates.len() ⇒ schema 1.16→1.17, exact (static selectors excluded); (6) the metric-keyed tool_matrix --casez-mux-if-gate / saw_casez_mux_if_emit + a casez_mux_prob-biased focus config that must ZERO comb_mux_prob AND case_mux_prob (both roll before casez_mux in cone.rs — the eighth surface's short-circuit-chain trap generalized); (7) the byte-identical/RNG argument. The empirical form selection is recorded: the sel ==? pattern wildcard-equality form is DISQUALIFIED (Yosys 0.64 rejects ==? in both repo modes), the lowered masked-AND form ships (clean across Verilator -Wall 2012/2017/2023 + both Yosys + Icarus + exhaustive iverilog sim-equivalence). The .19b proof plan (~9 lib proofs mirroring case_mux_if_emit's + the live source change shape) is pinned. No source change ⇒ DUT byte-identical. Pre-split .19 → .19a (done) + .19b (impl, .19b.1 live / .19b.2 metric+gate / .19b.3 docs); frontier → .19b.1.`
  Verification: `done`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.19a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.19b`
  Status: `done`
  Goal: `Implement the .19a design: the live casez_mux_if surface (a new src/ir/casez_mux_if_emit.rs annotate_casez_mux_if_gates + Module.casez_mux_if_gates + ir/mod.rs registration + the casez_mux_if_emit_prob knob/flag + two gen/mod.rs rolls after case_mux_if + the emit/sv.rs CasezMux masked-chain body branch + the trailing-default suppression tweak + ~9 lib proofs), the num_emitted_casez_mux_if_chains metric (introspection schema 1.16→1.17), the metric-keyed tool_matrix --casez-mux-if-gate / saw_casez_mux_if_emit gate (casez_mux_prob-biased focus config, banked clean), and book/USER_GUIDE/KM. Default-off / DUT byte-identical. Pre-split into .19b.1 (live) + .19b.2 (metric+gate) + .19b.3 (docs).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test green incl. the new casez_mux_if proofs + the schema 1.17 assertions; cargo test --test snapshots byte-identical (default-off); a repo-owned tool_matrix --casez-mux-if-gate banked clean (coverage_gaps = [] / saw_casez_mux_if_emit / Verilator + both Yosys + Icarus). Default-off / DUT byte-identical. Committed through COMMIT.md per slice with the leaf id.`
  Children: `STRUCTURED-EMISSION-EXPANSION.19b.1`, `STRUCTURED-EMISSION-EXPANSION.19b.2`, `STRUCTURED-EMISSION-EXPANSION.19b.3`
  Result: `Done. .19b.1 (the live source change) done 2026-06-23; .19b.2 (metric + schema 1.16→1.17 [.19b.2a] + the repo-owned tool_matrix --casez-mux-if-gate [.19b.2b, banked clean anvil-casez-mux-if-gate-r1]) done 2026-06-23; .19b.3 (book ninth-surface section + chapter-intro list + knobs/USER_GUIDE/README entries + the deferred book example-JSON 1.16→1.17 + a casez-mux-if-emit KM card / KNOWLEDGE_MAP.md regenerated) done 2026-06-23. .19b closes ⇒ .19 closes ⇒ the NINTH structured surface is delivered end-to-end.`

- ID: `STRUCTURED-EMISSION-EXPANSION.19b.1`
  Status: `done`
  Goal: `The live ninth-surface source change: Config::casez_mux_if_emit_prob (default 0.0, serde default) + --casez-mux-if-emit-prob flag + Module.casez_mux_if_gates: BTreeSet<NodeId> + new src/ir/casez_mux_if_emit.rs annotate_casez_mux_if_gates (the dynamic-selector GateOp::CasezMux candidate, run last) + ir/mod.rs registration + two guarded gen/mod.rs call-site rolls (after case_mux_if) + the emit/sv.rs CasezMux masked-chain body branch + the trailing-default suppression tweak + ~9 lib proofs + a forced-knob downstream spot-check. Default-off / DUT byte-identical (snapshots 6/6).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the new casez_mux_if proofs; cargo test --test snapshots 6/6 byte-identical (default-off); a forced casez_mux_if_emit_prob=1.0 sweep emits masked chains accepted warning-clean by Verilator + both Yosys + Icarus and sim-equiv to the casez. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Config::casez_mux_if_emit_prob (default 0.0, default_casez_mux_if_emit_prob() serde default; added to the Default impl + the 0.0..=1.0 validation list + the apply + the Overrides Option<f64>) + the --casez-mux-if-emit-prob clap flag + overlay (main.rs) + Module.casez_mux_if_gates: BTreeSet<NodeId> (Default-empty; emitter-surface annotation only — flat IR / validators / CSE / canonical_module_signature untouched) + new src/ir/casez_mux_if_emit.rs annotate_casez_mux_if_gates (gen-time mark; the case_mux_if_emit.rs precedent; gate_qualifies = a GateOp::CasezMux with a non-Constant selector + operands.len() >= 4, excluding CaseMux + case_mux_if + all sibling marks; rolls gen_bool(prob) per candidate; skips param_env modules) + ir/mod.rs registration + two call-site rolls in BOTH generate_module and generate_design guarded on casez_mux_if_emit_prob > 0.0, run AFTER case_mux_if + src/emit/sv.rs rendering: the GateOp::CasezMux arm branches on m.casez_mux_if_gates.contains(&idx) — a marked gate emits the masked chain (per arm: care_mask = !wildcard_mask & sel_mask, value_masked = pattern_value & care_mask via the existing constant_value/bitmask helpers, kw (sel & SW'h{care}) == SW'h{val}) g = data; + a trailing else g = W'h0;), an unmarked gate the verbatim casez; the shared trailing-default/endcase tail (:769) now also excludes marked casez gates. The masked-AND form ships (the .18 probe disqualified sel ==? pattern — Yosys rejects ==?). NO schema bump (the .19b.2 metric bumps 1.16→1.17). 9 lib proofs (prob_one_marks_a_dynamic_casez_mux; constant_selector_casez_mux_is_excluded; prob_zero_marks_nothing_byte_identical; case_mux_gate_does_not_qualify; plain_mux_gate_does_not_qualify; sibling_marked_casez_mux_is_excluded; param_env_module_is_skipped; marking_leaves_identity_and_node_count_untouched; marked_casez_mux_emits_masked_priority_chain_unmarked_is_casez).`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 635 passed / 2 ignored (incl. 9 new casez_mux_if_emit proofs); cargo test --test snapshots 6/6 byte-identical (default-off). Forced casez_mux_if_emit_prob=1.0 sweep (scratchpad/sweep19, 6 seeds, comb-only casez_mux_prob=1.0): every casez block → a masked if/else if chain (3 masked arms each, 0 residual casez); Verilator -Wall ON-vs-OFF Δ=0 across 1800-2012/2017/2023 (18 comparisons); Yosys without-abc + abc-fast 0 issues; Icarus iverilog -g2012 0 msg lines; ON-vs-OFF iverilog sim-equiv seed 1 (8/8) + seed 4 (128/128, a real i_1 data arm), 0 mismatches.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.19b.1 commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.19b.2`
  Status: `done`
  Goal: `The metric + repo-owned gate. Pre-split into .19b.2a (metric + introspection schema 1.16 → 1.17) + .19b.2b (the repo-owned tool_matrix --casez-mux-if-gate) — the metric is a small Metrics-field schema MINOR bump, the gate a large/fragile harness change (the .17b.2a / .17b.2b precedent). Default-off / DUT byte-identical.`
  Children: `STRUCTURED-EMISSION-EXPANSION.19b.2a`, `STRUCTURED-EMISSION-EXPANSION.19b.2b`
  Result: `Done. .19b.2a (metric + schema 1.17) done 2026-06-23; .19b.2b (the repo-owned tool_matrix --casez-mux-if-gate, banked clean anvil-casez-mux-if-gate-r1: 12/12 emitting / 108 chains / coverage_gaps = [] / 12/0 Verilator + both Yosys + Icarus) done 2026-06-23. .19b.2 closes; frontier → .19b.3 (docs).`

- ID: `STRUCTURED-EMISSION-EXPANSION.19b.2a`
  Status: `done`
  Goal: `The num_emitted_casez_mux_if_chains metric: add Metrics::num_emitted_casez_mux_if_chains (usize, #[serde(default)]) computed as m.casez_mux_if_gates.len(); it surfaces in introspection module_metrics, so bump introspection schema MINOR 1.16 → 1.17 (SCHEMA_VERSION const + doc-comment history + all current-output assertions in introspect/mcp + the schema-doc current-version + a 1.16→1.17 changelog entry + README/USER_GUIDE/CODEBASE envelope refs). A lib proof. Per-metric landing attributions + book JSONs left for later. Default-off / DUT byte-identical (a post-hoc Metrics field changes no emitted RTL; snapshots untouched).`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --lib green incl. the metric proof + the schema_version 1.17 assertions; cargo test --test snapshots 6/6 byte-identical; the schema doc records the 1.16 → 1.17 additive MINOR bump; live --introspect shows 1.17 + the metric. Committed through COMMIT.md with the leaf id.`
  Result: `Done. Metrics::num_emitted_casez_mux_if_chains: usize (#[serde(default)]) added to src/metrics.rs, computed in metrics::compute() as m.casez_mux_if_gates.len() (a post-hoc structural count of an emitter-surface annotation; reads 0 by default, the configured count when casez_mux_if_emit_prob fired; EXACT because static-selector CasezMux are excluded). Surfaced in introspection module_metrics (Metrics is the exact serde projection), so SCHEMA_VERSION bumped 1.16 → 1.17 in src/introspect/mod.rs (const + the doc-comment history note). Bumped all current-output schema refs to 1.17: the 3 introspect assertions + 8 mcp assertions, the schema doc (current-version ×3 + a new 1.16→1.17 changelog entry above the 1.15→1.16 one), README envelope ×2 (--introspect + analyze), USER_GUIDE envelope ×1 (--sv-version), and the CODEBASE_ANALYSIS envelope line. Per-metric "landed at schema X" attributions (num_emitted_case_mux_if_chains @ 1.16 etc.) left intact (the .17b.2a convention); the 5 book agent-mcp.md example JSONs deferred to .19b.3. Lib proof metrics_count_emitted_casez_mux_if_chains (unmarked 0, marked 1). The metric BUMPS the schema (new derived Metrics field — the 1.0→1.1 bisimulation_flops_merged precedent) whereas the .19b.1 knob rode the version.`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean; cargo test --lib 636 passed / 2 ignored (the new metric proof + all schema_version assertions green at 1.17); cargo test --test snapshots 6/6 byte-identical (default-off; metric changes no RTL); end-to-end --introspect: default seed 2 ⇒ schema_version 1.17 + num_emitted_casez_mux_if_chains 0; forced casez_mux_if_emit_prob=1.0 (seed 4) ⇒ 1.17 + 1. No stray current "1.16" left in src.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.19b.2a commit`

- ID: `STRUCTURED-EMISSION-EXPANSION.19b.2b`
  Status: `done`
  Goal: `The repo-owned tool_matrix gate: a saw_casez_mux_if_emit coverage fact + a --casez-mux-if-gate flag + ScenarioSet::CasezMuxIfSweep forcing casez_mux_if_emit_prob=1.0 over comb-only DUTs × 3 strategies (casez_mux_if_focus_config with casez_mux_prob biased high and BOTH comb_mux_prob and case_mux_prob zeroed — both roll before casez_mux in cone.rs) + METRIC-KEYED ModuleReport.emitted_casez_mux_if (= module_metrics.num_emitted_casez_mux_if_chains > 0, no new text token) + CoverageSummary.saw_casez_mux_if_emit + merge + MatrixReport.casez_mux_if_gate + run-plan/dispatch/mutual-exclusion/summarize/gap arm/match arms/slug arms/test_cli default + proofs + fixtures, proving Verilator + both Yosys modes + Icarus accept the masked chains warning-clean. Bank clean anvil-casez-mux-if-gate-r1. Templated on --case-mux-if-gate. Default-off / DUT byte-identical.`
  Acceptance: `cargo check/clippy(-D warnings)/fmt clean; cargo test --bin tool_matrix green incl. the new gate proofs; snapshots 6/6 byte-identical; banked clean tool_matrix --casez-mux-if-gate (coverage_gaps = [] / saw_casez_mux_if_emit / Verilator + both Yosys + Icarus). Committed through COMMIT.md with the leaf id.`
  Result: `Done. The full --casez-mux-if-gate wiring landed in src/bin/tool_matrix.rs (~30 touch points mirroring --case-mux-if-gate 1:1): CASEZ_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO const + the --casez-mux-if-gate CLI flag + ScenarioSet::CasezMuxIfSweep + build_casez_mux_if_sweep_scenarios (one comb-only DUT × 3 construction strategies) + casez_mux_if_focus_config (node-id + e-graph, casez_mux_if_emit_prob=1.0, casez_mux_prob=0.9, flop_prob=0.0, and BOTH comb_mux_prob AND case_mux_prob forced to 0.0 — both roll before casez_mux in src/gen/cone.rs and short-circuit it, so the single-zero of --case-mux-if-gate generalizes to a double-zero) + METRIC-KEYED ModuleReport.emitted_casez_mux_if (= prepared.metrics.num_emitted_casez_mux_if_chains > 0; NO new text token — a marked CasezMux is already an always_comb logic var) + CoverageSummary.saw_casez_mux_if_emit + the merge_coverage |= + MatrixReport.casez_mux_if_gate + the cli→report mapping + run-plan units + fail_on_coverage_gap + the mutual-exclusion count + message + select_scenario_set + build_scenarios dispatch + the early-return gap arm + the 3 exhaustive "unreachable" match arms (categories/knobs/return) + scenario_set_slug "casez-mux-if-sweep" + artifact_kind_slug "module" + the test_cli default + the 8 ModuleReport fixtures + 5 cargo-portable proofs (flag parse / set-select+units / mutual-exclusion / knob-forcing / gap-requires-fact). Co-located hygiene: a 1-line blank-line fix to the .19b.2a metrics.rs test resolved a pre-existing rustfmt-1.9.0 fmt drift (a standalone comment vertically aligned to the preceding trailing-comment column — HEAD itself failed cargo fmt --all --check). Default-off / DUT byte-identical.`
  Verification: `cargo check --all-targets clean; cargo clippy --all-targets -- -D warnings clean; cargo fmt --all --check clean (the .19b.2a drift fixed); cargo test --bin tool_matrix green incl. the 5 new casez_mux_if_* proofs; cargo test --lib casez_mux_if 10/10 (metrics test intact after the whitespace edit); cargo test --test snapshots 6/6 byte-identical (default-off ⇒ DUT byte-identical). Banked downstream-clean anvil-casez-mux-if-gate-r1 (release tool_matrix --casez-mux-if-gate --yosys-mode both --iverilog-compile): 3 scenarios / 12 modules / 12 emitting a chain / 108 chains / coverage_gaps = [] / saw_casez_mux_if_emit = true / 12/0 Verilator + Yosys without-abc + Yosys with-abc + Icarus compile. bash scripts/check_doctrines.sh green (4 doctrines; code-scoped checks satisfied).`
  Commit: `STRUCTURED-EMISSION-EXPANSION.19b.2b — tool_matrix --casez-mux-if-gate` (`925c103`)

- ID: `STRUCTURED-EMISSION-EXPANSION.19b.3`
  Status: `done`
  Goal: `The ninth-surface user docs (DOCS-ONLY ⇒ DUT byte-identical): a book/src/structured-emission.md "## The ninth surface: a masked if/else if priority chain" section (byte-verified before/after) + the chapter-intro surface list + the casez_mux_if_emit_prob entry in book/src/knobs.md + USER_GUIDE.md + README.md "Current CLI truth" + the deferred book example-JSON schema_version 1.16 → 1.17 refresh + a docs/knowledge/casez-mux-if-emit.md KM card (KNOWLEDGE_MAP.md regenerated). On completion .19b / .19 close ⇒ the NINTH surface delivered end-to-end.`
  Acceptance: `mdbook build book clean; cargo test --test book_examples green; check_knowledge_map.sh OK; the byte-verified before/after example matches real emitter output; no src/ touched ⇒ DUT byte-identical. Committed through COMMIT.md with the leaf id.`
  Result: `Done. DOCS-ONLY ⇒ DUT byte-identical (no src/ touched). (1) book/src/structured-emission.md: a "## The ninth surface: a masked if/else if priority chain" section (a byte-verified seed-1 before/after captured from the real emitter — the casez (slice_0) 2'b0?/2'b1? block vs the masked if ((slice_0 & 2'h2) == 2'h0)/(== 2'h2) chain — plus What-gets-wrapped / How-anvil-proves-it / Reproducing-it subsections mirroring the eighth surface), and the chapter-intro surface list gains ", and a masked if/else if priority chain". (2) The 4 deferred book example-JSON schema_version "1.16" → "1.17" (book/src/agent-mcp.md ×1 + book/src/api-tools.md ×3). (3) The casez_mux_if_emit_prob knob entry in book/src/knobs.md + USER_GUIDE.md + a --casez-mux-if-gate matrix-gate entry in USER_GUIDE.md, plus README.md "Current CLI truth" casez_mux_if_emit_prob knob para + --casez-mux-if-gate gate para. (4) A docs/knowledge/casez-mux-if-emit.md KM card (templated on case-mux-if-emit.md, linking [[case-mux-if-emit]] + [[structured-emission-ninth-surface-casez-mux-masked-priority-chain]]); KNOWLEDGE_MAP.md regenerated (69 → 70 facts / 672 question keys). The before/after example was regenerated against a freshly-rebuilt anvil binary (a stale release binary initially lacked the .19b.1 --casez-mux-if-emit-prob flag — rebuilt --bin anvil before capturing).`
  Verification: `mdbook build book clean (HTML written, no warnings); cargo test --test book_examples 3/3 green (skip_sentinels_have_reasons + harness_detects_a_broken_command + every_runnable_book_bash_block_succeeds — the new Reproducing-it bash block carries a book-test: skip sentinel with a reason); bash knowledge-map/scripts/check_knowledge_map.sh OK (facts valid, ids unique, map in sync, casez-mux-if-emit indexed); the seed-1 before/after example byte-matches real emitter output (anvil --seed 1 --config <casez-focused> with/without --casez-mux-if-emit-prob 1.0; off == 0.0 byte-identical confirmed). No src/ touched ⇒ DUT byte-identical.`
  Commit: `this STRUCTURED-EMISSION-EXPANSION.19b.3 commit`

## Current Frontier

**SEALED `2026-08-13` — this tree has no frontier and can never have one again; work continues in
[`STRUCTURED-EMISSION-EXPANSION-2`](STRUCTURED-EMISSION-EXPANSION-2.md).** The text below is the
boundary state, retained exactly as it landed and **not** retro-edited (`0038`, `0031`), so where it
says the tree *"stays `active`"* it is recording what was true on `2026-06-23`; the `- Sealed:` field
in `## Metadata` supersedes it. Nothing beneath this line is a live frontier.

**No current frontier — the NINTH structured surface is DELIVERED END-TO-END (`.18` + `.19a` +
`.19b.1` + `.19b.2a` + `.19b.2b` + `.19b.3` all done); `.19b`/`.19` closed `2026-06-23`.** The
tree stays `active` at a no-frontier boundary: future surfaces (nested/multi-level `generate`,
`interface`/`modport`) are the recorded `.20+` candidates, each picked on its own merits with its
own decision (per `feedback_pick_and_roll_at_no_frontier`, the next lane is self-selected when
work resumes). **`.19b.3` (done)** landed the ninth-surface user docs (DOCS-ONLY ⇒ DUT
byte-identical): a `book/src/structured-emission.md` "## The ninth surface: a masked if/else if
priority chain" section with a byte-verified seed-1 before/after (the `casez (slice_0)` block vs
the masked `if ((slice_0 & 2'h2) == …)` chain) + the chapter-intro surface list + the
`casez_mux_if_emit_prob` entries in `book/src/knobs.md` / `USER_GUIDE.md` / README + a
`--casez-mux-if-gate` matrix-gate entry + the deferred book example-JSON `schema_version`
`1.16 → 1.17` (`agent-mcp.md` ×1 + `api-tools.md` ×3) + a `docs/knowledge/casez-mux-if-emit.md`
KM card (KNOWLEDGE_MAP.md regenerated, 69 → 70 facts / 672 keys); `mdbook build` clean +
`book_examples` 3/3 + `check_knowledge_map` OK. **`.19b.2b` (done)** landed the repo-owned
`tool_matrix --casez-mux-if-gate`
(metric-keyed, `ScenarioSet::CasezMuxIfSweep` + `casez_mux_if_focus_config` × 3 strategies with
BOTH `comb_mux_prob` and `case_mux_prob` zeroed) — banked clean
`anvil-casez-mux-if-gate-r1`: 3 scenarios / 12 modules / 12 emitting a chain / 108 chains /
`coverage_gaps = []` / `saw_casez_mux_if_emit = true` / 12/0 Verilator + both Yosys modes +
Icarus; a co-located 1-line blank-line fix resolved a pre-existing rustfmt-1.9.0 fmt drift in
the `.19b.2a` `metrics.rs` test. `.19b.2` closes; only the user docs at `.19b.3` remain before
`.19b`/`.19` close ⇒ the ninth surface delivered end-to-end. `.19b.2a` (done) added
`Metrics::num_emitted_casez_mux_if_chains` (`= m.casez_mux_if_gates.len()`, exact) ⇒
introspection schema `1.16 → 1.17` (all current-output refs; per-metric landing attributions +
book JSONs left intact/deferred); `cargo test --lib` 636, snapshots 6/6 byte-identical; live
`--introspect` `1.17` + `0` default / `1` forced. The repo-owned `tool_matrix
--casez-mux-if-gate` (metric-keyed) is next at `.19b.2b`; the user docs at `.19b.3`. `.19b.1` (done)
landed the live source change: the procedural `always_comb` `if`/`else if` **masked**
priority-chain emit-projection of a dynamic-selector `CasezMux` goes live behind the opt-in
`casez_mux_if_emit_prob` knob — new `src/ir/casez_mux_if_emit.rs` + `Module.casez_mux_if_gates`
+ `ir/mod.rs` registration + the knob/flag + two `gen/mod.rs` rolls (after `case_mux_if`) +
the `emit/sv.rs` `CasezMux` masked-chain body branch (`(sel & SW'h{care}) == SW'h{val}` via
the existing `constant_value`/`bitmask` helpers, no `__cv`) + the `:769` trailing-default
suppression tweak + 9 lib proofs. `cargo test --lib` 635, snapshots 6/6 byte-identical;
forced sweep (6 seeds) Verilator `-Wall` Δ=0 (2012/2017/2023) + both Yosys + Icarus clean +
ON-vs-OFF sim-equiv (seed 1 8/8 + seed 4 128/128). No metric/schema bump (the `.19b.2` metric
bumps `1.16 → 1.17`). The metric + the repo-owned `tool_matrix --casez-mux-if-gate` are next
at `.19b.2`; the user docs at `.19b.3`. `.19a`
(done) landed the impl design-detail — a `DEVELOPMENT_NOTES.md` entry grounding decision
`0029` in the real code (the `case_mux_if_emit.rs` template; the `emit/sv.rs` `CasezMux` arm
`:724` + `render_casez_pattern` `:2171` + the `constant_value`/`bitmask`/`casez_pattern_matches`
helpers + the `:769` trailing-default suppression; `build_casez_patterns` `wildcard_bits=1`;
the `metrics.rs`/`compact.rs` `care_mask` idiom; the roll chain; config/main/types/mod/introspect
touch points), pinning all impl points (the dynamic-selector `CasezMux` predicate; the
`casez_mux_if_gates` carrier; the in-place masked-chain emitter branch `(sel & SW'h{care}) ==
SW'h{val}` with no `__cv` + the trailing-default suppression tweak; run last; the knob/flag;
the metric + schema `1.16 → 1.17`; the metric-keyed `--casez-mux-if-gate` + a focus config
that zeros both `comb_mux_prob` and `case_mux_prob`; the byte-identical/RNG argument) + the
`.19b` proof plan. `.18` (done) — autonomously at
the prior no-frontier boundary (`feedback_pick_and_roll_at_no_frontier`) — picked the ninth
surface: a procedural `always_comb` `if`/`else if` **masked** priority-chain emit-projection
of a wildcard `CasezMux` gate (decision
[`0029`](../decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md)).
The wildcard N-way `CasezMux` (rendered today as the parallel `casez (sel) … default`
statement) is projected — under the opt-in `casez_mux_if_emit_prob` knob — into an
`if`/`else if` priority chain of **masked** equality tests `(sel & care_mask) ==
value_masked` writing the gate's existing `always_comb`-written `logic` var, **no `__cv`
passthrough** (the eighth-surface precedent). It generalizes the eighth surface's
bare-equality `CaseMux` chain (decision `0028`) to the wildcard `CasezMux`, reusing the
established `care_mask = (~wildcard_mask) & sel_mask` idiom from `metrics.rs` / `compact.rs`.
A fresh empirical probe this session (`scratchpad/probe`) DISQUALIFIED the concise `sel ==?
pattern` form (Yosys `0.64` rejects `==?` in both repo modes) and proved the lowered
masked-AND form clean across Verilator `-Wall` 2012/2017/2023 + both Yosys modes (0
warnings) + Icarus, exhaustively sim-equivalent to the `casez` (128/128 disjoint + 128/128
overlapping-priority, 0 mismatches). It will ship its own `casez_mux_if_emit_prob` knob +
`num_emitted_casez_mux_if_chains` metric (schema `1.16 → 1.17`) + the metric-keyed
`tool_matrix --casez-mux-if-gate` / `saw_casez_mux_if_emit` gate at `.19`. Design/decision
leaf only — no source change ⇒ DUT byte-identical. The lane stays `active`. The `.18` leaf
is `done`; the impl frontier is `.19` (`.19a` design-detail next). (Observed, NOT owned by
this leaf: the `agent-mcp.md` `analyze`-tool example JSONs sit at schema `1.11`, frozen
across the introspect-schema bumps — a separate long-standing staleness flagged for a
dedicated docs pass.)

**EIGHT structured surfaces were delivered end-to-end before this pick.** The eighth surface — the procedural `always_comb`
`if`/`else if` **priority chain** projection of a dynamic-selector `CaseMux` gate (decision
`0028`) — is complete: `.16` (design), `.17a` (impl design-detail), `.17b.1` (live source
change), `.17b.2a` (metric @ schema `1.16`), `.17b.2b` (the repo-owned `tool_matrix
--case-mux-if-gate`), and `.17b.3` (user docs) are all `done`; `.17b` / `.17` close. The
N-way `CaseMux` (rendered today as the parallel `always_comb case (sel) … default`) is
projected — under the opt-in `case_mux_if_emit_prob` knob — into an `if`/`else if` priority
chain over the same operand refs, **no `__cv` passthrough** (a `CaseMux` is already an
`always_comb`-written `logic` var, the simpler-than-seventh case). The surface ships
`src/ir/case_mux_if_emit.rs` + `Module.case_mux_if_gates` + the `case_mux_if_emit_prob`
knob/flag + two `gen/mod.rs` rolls (after `mux_if`) + the `emit/sv.rs` structured-case body
branch + 9 lib proofs (`.17b.1`), the `num_emitted_case_mux_if_chains` metric @ introspection
schema `1.16` + the **metric-keyed** `tool_matrix --case-mux-if-gate` (banked clean
`anvil-case-mux-if-gate-r1`: 3 scenarios / 12 modules / 12 emitting a chain / 83 chains /
`coverage_gaps = []` / `saw_case_mux_if_emit = true` / `12/0` Verilator + both Yosys + Icarus)
(`.17b.2a`/`.17b.2b`), and the user docs (`book/src/structured-emission.md` eighth-surface
section with a byte-verified seed-1 example + the `case_mux_if_emit_prob` entries in
book/knobs + USER_GUIDE + README + the deferred book example-JSON `1.15 → 1.16` refresh + the
`case-mux-if-emit` KM card) (`.17b.3`). Default-off / DUT byte-identical throughout (`cargo
test --lib` 626, `--bin tool_matrix` 94, snapshots 6/6, book_examples 3/3). The next surface
(the `CasezMux` masked priority chain, nested/multi-level `generate`, or `interface` /
`modport` — empirically disqualified since `.7`) is PNT-selected at the next no-frontier
boundary per `feedback_pick_and_roll_at_no_frontier`; each lands as its own design+decision
leaf, none retired. The lane stays `active`. (Observed, NOT owned by this tree: the
`agent-mcp.md` `analyze`-tool example JSONs sit at schema `1.11`, frozen across the `.12`/`.13`/`.15`/`.17`
introspect-schema bumps — a separate long-standing staleness flagged for a dedicated docs pass.)

SEVEN structured surfaces are delivered end-to-end. The seventh surface (the procedural `always_comb`
`if`/`else` emit-projection of a `Mux` gate, decision
[`0027`](../decisions/0027-structured-emission-seventh-surface-procedural-if-else.md))
is complete: `.14` (design), `.15a` (impl design-detail), `.15b.1` (live source
change), `.15b.2` (metric @ schema `1.15` + the repo-owned `tool_matrix --mux-if-gate`),
and `.15b.3` (user docs) all `done`; `.15b` / `.15` close. The 2:1 `Mux` (rendered today
as the `(sel)?(a):(b)` ternary) is projected — under the opt-in `mux_if_emit_prob` knob
— into a procedural conditional that writes a per-gate `<wire>__cv` output var, the
existing net driven by a passthrough `assign`: the **first procedural-`if`/`else`
construct** in the lane. The surface ships `src/ir/mux_if_emit.rs` +
`Module.mux_if_gates` + the `mux_if_emit_prob` knob/flag + the two `gen/mod.rs` rolls +
the `emit/sv.rs` procedural-block section + passthrough + 10 lib proofs (`.15b.1`), the
`num_emitted_mux_if_blocks` metric @ introspection schema `1.15` + the `--mux-if-gate`
gate (banked clean `anvil-mux-if-gate-r1`: 3 scenarios / 12 modules /
`coverage_gaps = []` / `saw_mux_if_emit = true` / 12/12 emitting `__cv` / 215 blocks /
`12/0` Verilator + both Yosys + Icarus) (`.15b.2`), and the user docs
(`book/src/structured-emission.md` seventh-surface section with a byte-verified seed-1
example + the `mux_if_emit_prob` / `--mux-if-emit-prob` / `--mux-if-gate` entries in
book/knobs + USER_GUIDE + README + the book example-JSON `1.14 → 1.15` refresh + the
`mux-if-emit` KM card) (`.15b.3`). Default-off / DUT byte-identical throughout
(`cargo test --lib` 616, `--bin tool_matrix` 89, snapshots 6/6, book_examples 3/3).

The eighth surface was **PNT-selected at the no-frontier boundary** per
`feedback_pick_and_roll_at_no_frontier` (`.16`, decision `0028`): the N-way `CaseMux` →
`if`/`else if` priority chain, the recorded follow-up of decision `0027`. The remaining
future candidates are the `CasezMux` masked priority chain, nested/multi-level
`generate`, and `interface`/`modport` (empirically disqualified since `.7`) — each lands
as its own design+decision leaf when picked, none retired. The lane stays `active`.

The prior *deepening* of the sixth surface — **wider (`k > 2`) co-supported
multi-output `task automatic` groups** (`.13`, the recorded `.13` follow-up of
decision `0025`) — is delivered end-to-end: `.13a` (design-detail) + `.13b` (the
live widening of `annotate_multi_output_task_groups` —
`const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8` + `connected_co_support` /
`independent_of_all` + greedy partner extension; **no emitter / config / metric /
schema / knob change** since the emitter was already k-agnostic; 5 new k>2 lib
proofs; gate re-bank `anvil-mo-k3-gate-r1` `coverage_gaps = []` with a k=3
group + forced seed-22 k=3 task Verilator `-Wall` Δ=0 + sim-equiv 20000 vectors) +
`.13c` (user docs — the book sixth-surface "Wider groups (`k > 2`)" subsection with
a byte-verified seed-22 k=3 example + the knob entries + the KM card). Default-off /
DUT byte-identical throughout (snapshots 6/6).

Before this deepening, **SIX**
structured surfaces are delivered end-to-end — the combinational `function automatic` (`.1`+`.2`), the
`generate for` loop (`.3`+`.4`), the combinational `task automatic` (`.5`+`.6`),
the wider-lane `generate for` part-select (`.7`+`.8`, decision `0015`), and the
**multi-gate-cone `function automatic`** (`.9`+`.10`, decision `0016`; banked clean
`anvil-cone-function-gate-r1`, introspection schema `1.11`), and the
**multi-output combinational `task automatic`** (`.11`+`.12`, decision `0025`:
`.11` design + `.12a` design-detail + `.12b.1` live surface + `.12b.2a` metric +
introspection schema `1.14` + `.12b.2b` repo-owned `--multi-output-task-gate` +
`.12b.3` user docs; banked clean `anvil-multi-output-task-gate-r1` — a
co-supported pair of mutually-fan-in-independent gates co-emitted into one `task
automatic` with deduplicated input formals + per-member output args, reusing the
cone-function dedup render primitives). Future surfaces — wider (`k > 2`) task
groups, nested/multi-level `generate`, `interface` / `modport` — are `.13+`, each
its own decision when picked at a no-frontier boundary per
`feedback_pick_and_roll_at_no_frontier` (none retired).

_Most recent completions:_

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `STRUCTURED-EMISSION-EXPANSION.15b.3` | `done` | The **user docs** closeout for the seventh surface — **`.15b` / `.15` close; SEVEN structured surfaces delivered end-to-end.** Docs-only ⇒ DUT byte-identical: a `book/src/structured-emission.md` "## The seventh surface: a procedural `if`/`else`" section (byte-verified seed-1 before/after — two muxes → two `<wire>__cv` `always_comb` `if`/`else` blocks + passthrough), the `mux_if_emit_prob` entry in `book/src/knobs.md` + `USER_GUIDE.md` + README "Current CLI truth", the `--mux-if-gate` entry in USER_GUIDE + README, the deferred book example-JSON `schema_version` `1.14 → 1.15` refresh (`api-tools.md` ×3, `agent-mcp.md` ×1), and a `docs/knowledge/mux-if-emit.md` KM how-to card (`KNOWLEDGE_MAP.md` regenerated). `ROADMAP.md` structured-emission lane updated (seventh surface delivered; lane at no-current-frontier). `mdbook build` + `check_knowledge_map` + `check_memory_architecture` green; `cargo test --test book_examples` **3/3** (the new "Reproducing it" bash block is `book-test: skip`). Lane returns to a no-frontier boundary; `.16+` (N-way `CaseMux` → `if`/`else if`, nested/multi-level `generate`, `interface`/`modport`) PNT-selected next. |
| — | `STRUCTURED-EMISSION-EXPANSION.15b.2` | `done` | The **metric + repo-owned gate** for the seventh surface. `Metrics::num_emitted_mux_if_blocks` (`= m.mux_if_gates.len()`, `#[serde(default)]`) + the `metrics_count_emitted_mux_if_blocks` lib proof ⇒ introspection `SCHEMA_VERSION` `1.14 → 1.15` across all current-output refs (`introspect/mod.rs` const + doc-comment + 3 assertions, 8 `mcp/mod.rs` assertions, `docs/AGENT_INTROSPECTION_SCHEMA.md` §7 current-version + a `1.14→1.15` changelog entry, README ×2 + USER_GUIDE ×1 envelope refs, `CODEBASE_ANALYSIS.md` envelope + a list entry; historical `num_emitted_multi_output_tasks @ 1.14` attributions intact; book example JSONs deferred to `.15b.3`). Repo-owned `tool_matrix --mux-if-gate`: `MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO = 4` + the CLI flag + `ScenarioSet::MuxIfSweep` + `build_mux_if_sweep_scenarios`/`mux_if_focus_config` (comb-only node-id+egraph, `mux_if_emit_prob=1.0`, `comb_mux_prob=0.9` + `comb_mux_encoding_prob=1.0` forcing the encoded chained-ternary path that builds plain `GateOp::Mux` gates) × 3 strategies + `ModuleReport.emitted_mux_if` (`__cv` detection) + `CoverageSummary.saw_mux_if_emit` + merge + `MatrixReport.mux_if_gate` + run-plan units/fail-on-gap + mutual-exclusion + select/build dispatch + summarize block + early-return gap arm + slug arms + `test_cli` default + 5 cargo-portable proofs + 8 fixture extensions. Banked clean `anvil-mux-if-gate-r1` (3 scenarios / 12 modules, `coverage_gaps = []`, `saw_mux_if_emit = true`, 12/12 emit `__cv` / 215 blocks, Verilator 12/0 + both Yosys 12/0 + Icarus 12/0, exit 0). Templated on `--multi-output-task-gate`. Default-off / DUT byte-identical (`cargo test --lib` 615→616, `--bin tool_matrix` 84→89, snapshots 6/6). Frontier → `.15b.3` (user docs). |
| — | `STRUCTURED-EMISSION-EXPANSION.15b.1` | `done` | The **live seventh structured surface** (first source change). New `src/ir/mux_if_emit.rs` (`annotate_mux_if_gates`: a `GateOp::Mux` candidate predicate excluding the union of all six sibling marks, run **last**; collect-then-roll one `gen_bool(p)` per candidate into `m.mux_if_gates`; param_env skipped) + 10 lib proofs + `Module.mux_if_gates: BTreeSet<NodeId>` (`ir/types.rs`) + `ir/mod.rs` registration + `Config::mux_if_emit_prob` knob + `--mux-if-emit-prob` flag (`config.rs` + `main.rs`: default `0.0`, validated `0.0..=1.0`, dump-config + the validate probs-list + the Overrides apply) + two guarded `gen/mod.rs` rolls (after `cone_function`, single + design) + the `emit/sv.rs` procedural-block section (`logic [w-1:0] <name>__cv;` + `always_comb begin if (sel) <name>__cv = a; else <name>__cv = b; end`, operand refs via `node_ref`, width via `param_width_decl_w`) + the gate-assign-loop `<name>__cv` passthrough (intercepts the marked Mux before `render_gate`'s inline ternary; `<name>` stays a net). Implemented exactly per `.15a` (no deviations). No metric/schema bump (the `.15b.2` metric bumps `1.14→1.15`; the knob rides the version). `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated. Default-off / DUT byte-identical (`cargo test --lib` 605→615, snapshots 6/6). Forced `mux_if_emit_prob=1.0` sweep (5 seeds): every plain mux (121–195/seed) → `__cv`, Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023) + both Yosys + Icarus clean; comb-only ON-vs-OFF iverilog sim-equiv over 20000 vectors (`anvil-muxif-genproof.*`). Frontier → `.15b.2`. |
| — | `STRUCTURED-EMISSION-EXPANSION.15a` | `done` | Impl design-detail (no source) for the seventh surface. A `DEVELOPMENT_NOTES.md` entry grounds decision `0027` in a fresh read of `src/ir/task_emit.rs` (the candidate-predicate + one-roll-per-candidate template), `src/emit/sv.rs` (`node_ref` operand resolver `sv.rs:1242`/used `:644`; the task decl/call section `~444`; the gate-assign-loop passthrough `:578`; the `CaseMux`/`CasezMux`/`ForFold` procedural-block loop `:620`), `src/gen/mod.rs` (the six-pass roll chain `~95`/`~330`), `src/config.rs` (`*_emit_prob` defaults `:106-114`), `src/ir/types.rs` (`*_gates` carriers `:417-466`). Pinned all seven impl points: (0) the `GateOp::Mux` candidate predicate excluding the union of all six sibling marks (pass runs **last**); (1) `Module.mux_if_gates: BTreeSet<NodeId>`; (2) a new emitter procedural-block section (`logic [w-1:0] <name>__cv;` + `always_comb begin if (sel) <name>__cv = a; else <name>__cv = b; end`, operand refs via the existing `node_ref`) + the gate-assign-loop `<name>__cv` passthrough branch (keeps `<name>` a net — decision-`0014` minimal-blast-radius); (3) run `annotate_mux_if_gates` last so **no other pass changes**; (4) `mux_if_emit_prob` knob + `--mux-if-emit-prob` flag; (5) `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15` at `.15b.2`); (6) `--mux-if-gate` / `saw_mux_if_emit` (`__cv` detection) + Mux-biased gate calibration; (7) the byte-identical/RNG argument. `.15b` proof plan + pre-split `.15b.1`/`.15b.2`/`.15b.3` + rejected alternatives recorded. No source change; self-checks clean. Frontier → `.15b.1`. |
| — | `STRUCTURED-EMISSION-EXPANSION.14` | `done` | Decision `0027`: picked the **SEVENTH** structured surface — a default-off, valid-by-construction **procedural `always_comb` `if`/`else`** emit-projection of a `Mux` gate. The 2:1 `Mux` (rendered today as the `(sel)?(a):(b)` ternary) is re-expressed as `logic [W-1:0] <g>__cv; always_comb begin if (sel) <g>__cv = a; else <g>__cv = b; end assign <g> = <g>__cv;` — the decision-`0014` single-gate-task **output-var + passthrough** mechanism, but a bare `always_comb if/else` rather than a task call. The **first procedural-conditional construct** in the lane (the six delivered surfaces are function/task/generate projections; the `Mux` is a continuous-assign ternary; `CaseMux`/`CasezMux` are `case`/`casez`). Chosen over nested/multi-level `generate` (no by-construction source — operand-uniqueness CSE shares the inner `{N{x}}` so the existing single-level loop already fires on `{M{y}}`) and `interface`/`modport` (empirically disqualified since `.7`). Own `mux_if_emit_prob` knob + `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15` at impl) + `--mux-if-gate` / `saw_mux_if_emit` (`__cv` detection). Fresh probe: Verilator `-Wall` 2012/2017/2023 + both Yosys modes (no warnings) + Icarus clean + iverilog sim-equiv to the inline ternary over 20000 vectors. The N-way `CaseMux` → `if`/`else if` chain recorded `.16+`. Split `.14` (design) + `.15` (impl, pre-split `.15a`/`.15b`) + future `.16+`. No source change. Frontier → `.15`. |
| — | `STRUCTURED-EMISSION-EXPANSION.13c` | `done` | User-facing docs closeout — **the first deepening of the sixth surface (wider `k>2` groups) delivered end-to-end**. `book/src/structured-emission.md`: the sixth-surface intro reframed (co-supported PAIR → GROUP `k>=2`, up to 8) + a new `### Wider groups (k > 2)` subsection with a **real seed-22 three-member task** (the shared select `a0` feeds both `o1` and `o2`, `a2` feeds both `o0` and `o1`) + the connected-co-support / all-member-independence rules + the 8-member cap + the Δ=0/sim-equiv note; "What gets wrapped" + "How anvil proves it" generalized pair → group (k=3 in the bank + new proofs at every size). The `multi_output_task_emit_prob` knob entry updated in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth". KM card `multi-output-task-emit` refreshed (title + 4 new answers incl. "can a multi-output task have more than two outputs" / the group-size cap / "connected co-support", evidence, body pair → k>=2 greedy extension + cap, bank → `anvil-mo-k3-gate-r1`); KM regenerated 64 facts / 589→593 keys. No decision-`0025` mutation (the ADR already records the `.13` follow-up). `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `book_examples` 3/3 green. Docs-only / DUT byte-identical. Closes `.13c` / `.13` — lane returns to no current frontier. |
| — | `STRUCTURED-EMISSION-EXPANSION.13b` | `done` | The **live `k>2` widening** of the sixth surface. Whole change in `src/ir/multi_output_task_emit.rs`: `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8` + `connected_co_support` / `independent_of_all` helpers + the partner loop rewritten "find first + break" → "greedily admit every eligible ungrouped higher-`NodeId` candidate up to the cap" (a group forms iff `>= 1` partner ⇒ `k=2` is the exact subset). **No emitter / config / metric / schema / knob change** — the emitter was already k-agnostic (verified by the new 3-output emit proof). 5 new k>2 lib proofs (co-supported triple, connectivity-bounded, fan-in-dependent exclusion at k>2, cap respected, 3-output emit) + all 10 pair proofs green (15 total); doc comments + `CODEBASE_ANALYSIS.md` brought current. Default-off / DUT byte-identical (`cargo test --lib` 600→605, snapshots 6/6). Gate re-bank `anvil-mo-k3-gate-r1` `coverage_gaps = []` / `saw_multi_output_task_emit = true` / `12/0` Verilator + both Yosys + Icarus with a k=3 group present; forced sweep seed 22 emits a genuine k=3 task `shr_0__mt(o0,o1,o2,…)`, Verilator `-Wall` Δ=0 vs OFF + iverilog sim-equiv over 20000 vectors. Frontier → `.13c` (user docs). |
| — | `STRUCTURED-EMISSION-EXPANSION.13a` | `done` | Design-detail (no source) for the first **deepening** of the sixth surface — widen the multi-output `task automatic` group from the pair (`k=2`) to a bounded `k>2` (the recorded `.13` follow-up of decision `0025`). A `DEVELOPMENT_NOTES.md` entry grounded in a fresh read confirms the **emitter is already k-agnostic** (`multi_output_task_params` / `render_multi_output_task_decl` / `render_multi_output_task_call` iterate `members` of any length; the carrier is `BTreeMap<NodeId,Vec<NodeId>>`), so the **only `.13b` source change** is `annotate_multi_output_task_groups`. Pinned: the greedy group-extension (keep the per-leader inline `gen_bool(prob)` roll; collect all eligible partners up to a cap); **connected co-support** (shares a non-constant operand with at least one current member — leader-anchored star rejected); **generalized mutual fan-in independence** with all current members (inductively maintained ⇒ cycle-free at any `k`); a named `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`; **no new knob / metric / schema** (the metric counts groups, valid for any `k`); the byte-identical/RNG argument (default `0.0` ⇒ pass not called; `prob=1.0` `gen_bool` short-circuits ⇒ zero draws). `.13b` proof plan + rejected alternatives recorded. Pre-split `.13` → `.13b` (impl) + `.13c` (docs); frontier → `.13b`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.12b.3` | `done` | User-facing docs closeout — **the sixth surface delivered end-to-end**. `book/src/structured-emission.md` gains a `## The sixth surface: a multi-output task automatic` section (byte-verified seed-3 before/after — the inline `xor_0 = i_1 ^ i_2; not_0 = ~i_2;` pair becomes one `task automatic xor_0__mt(...)` where the shared `i_2` is the single formal `a1` feeding both outputs — the co-supported sink; the shared-non-constant-operand + fan-in-independence rules; members keep their wires; metric @ schema `1.14` + the gate; a skip-sentinelled repro) + the `multi_output_task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" + the KM how-to card `multi-output-task-emit` (KM 61→62 facts / 551→565 keys) + the deferred book example-JSON `schema_version` `1.13 → 1.14` refresh. `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `book_examples` 3/3 green; book before/after byte-verified + downstream-clean. Docs-only / DUT byte-identical. Closes `.12b.3` / `.12b` / `.12` — the sixth structured surface delivered end-to-end; lane returns to no current frontier. |
| — | `STRUCTURED-EMISSION-EXPANSION.12b.2b` | `done` | The repo-owned `tool_matrix --multi-output-task-gate` (templated on `--cone-function-gate`): `ScenarioSet::MultiOutputTaskSweep` + `build_multi_output_task_sweep_scenarios`/`multi_output_task_focus_config` (comb-only `multi_output_task_emit_prob=1.0` × 3 strategies; high `terminal_reuse_prob=0.6` + shallow `max_depth=2` + `min_outputs≥2` so co-supported independent pairs exist) + `ModuleReport.emitted_multi_output_task` (`__mt(` detection) + `saw_multi_output_task_emit` + `MatrixReport.multi_output_task_gate` + the early-return gap arm + units floor + mutual-exclusion + 5 proofs + 8 ModuleReport + 1 Cli fixture updates + README/USER_GUIDE/CODEBASE gate entries. **Banked clean** `anvil-multi-output-task-gate-r1` (3 scenarios / 12 modules / **6 emitting a multi-output task** / `coverage_gaps=[]` / `saw_multi_output_task_emit=true` / `12/0` Verilator + both Yosys + Icarus compile). `cargo test --bin tool_matrix` 84 + snapshots 6/6 byte-identical. Default-off / DUT byte-identical. Closes `.12b.2b` / `.12b.2`; frontier → `.12b.3`. |
| — | `STRUCTURED-EMISSION-EXPANSION.12b.2a` | `done` | The metric + schema bump. `Metrics::num_emitted_multi_output_tasks` (= `m.multi_output_task_groups.len()`, `#[serde(default)]`) in `metrics::compute()` + lib proof; surfaced in introspection `module_metrics` ⇒ `SCHEMA_VERSION` `1.13 → 1.14` (doc comment + const + 3 introspect + 8 mcp `schema_version` assertions + the schema doc changelog/defines/checklist + README + USER_GUIDE current refs + the CODEBASE envelope line — brought current from a drifted "1.12"; book example JSONs deferred to `.12b.3` per the Mealy `.2b.2a`/`.2b.3` precedent; historical attributions intact). `cargo test --lib` 600 + snapshots 6/6 byte-identical; end-to-end `--introspect` default `0` / forced `1` at schema `1.14`. Default-off / DUT byte-identical. Frontier → `.12b.2b`. |
| — | `STRUCTURED-EMISSION-EXPANSION.12b.1` | `done` | The live multi-output task surface (first source change). `Config::multi_output_task_emit_prob` (default `0.0`) + `--multi-output-task-emit-prob` flag + `Module.multi_output_task_groups: BTreeMap<NodeId,Vec<NodeId>>` + new `src/ir/multi_output_task_emit.rs` (`annotate_multi_output_task_groups`: one-roll-per-leader pairing on a shared **non-constant** operand + the `in_fanin` bounded backward DFS soundness check) + `src/ir/mod.rs` registration + two guarded `gen/mod.rs` rolls (after `task_emit`, before `cone_function`) + `cone_function_emit::sibling_marked` extension + `src/emit/sv.rs` (the `mo_task_member` set + the decl/call section reusing `render_cone_gate_expr` with an **empty `interior_set`** + the per-gate passthrough; members keep their wires) + **11 lib proofs**. No metric/schema bump (the knob rides the version; `.12b.2` bumps `1.13→1.14`). Default-off / DUT byte-identical (`cargo test --lib` 589→599, snapshots 6/6). Forced `multi_output_task_emit_prob=1.0` sweep (`anvil-mo-sweep/`): `__mt(` fires 4/5 seeds (2–6 tasks), Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023) + Yosys both + Icarus, seed-7 **exhaustively sim-equiv** to the inline reference (all 128 inputs). Frontier → `.12b.2`. |
| — | `STRUCTURED-EMISSION-EXPANSION.12a` | `done` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0025` in the real `task_emit.rs` / `cone_function_emit.rs` / `sv.rs` (the cone primitives `cone_function_params`/`cone_operand_ref`/`render_cone_gate_expr` — reused with an **empty `interior_set`** so every member operand resolves to a folded literal or its dedup param `a{i}`) / `gen/mod.rs` / `config.rs`. Pinned all seven points: (1) replicate the 4-line admissibility predicate (the per-pass convention); (2) `Module.multi_output_task_groups: BTreeMap<NodeId, Vec<NodeId>>` (leader → partners, the `cone_function_gates` shape); (3) `src/ir/multi_output_task_emit.rs` with **one `gen_bool(prob)` roll per leader** + forward pairing on a shared non-constant operand; (4) the `in_fanin(m, target, root)` **bounded backward DFS** soundness check (operand-topological `NodeId` invariant makes one direction free; both checked for robustness); (5) deduplicated-formal rendering + `__mt`/`__mtv` naming + one `always_comb` per group + per-member passthrough `assign` (members keep their wires — co-equal roots, no use-count rule); (6) run after `task_emit`, before `cone_function` (extend `sibling_marked`); (7) `multi_output_task_emit_prob` knob + `--multi-output-task-emit-prob` flag + `num_emitted_multi_output_tasks` metric (schema `1.13→1.14`) + `--multi-output-task-gate` / `saw_multi_output_task_emit` + gate-shape calibration (high `terminal_reuse_prob` + shallow `max_depth`). Pre-split `.12b` → `.12b.1`/`.12b.2`/`.12b.3`; frontier → `.12b`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.11` | `done` | Decision `0025`: picked the SIXTH structured surface — a default-off, valid-by-construction **multi-output combinational `task automatic`** (generalize the single-gate task from one `output` to several: a co-supported group of qualifying gates co-emitted into ONE task with deduplicated input formals + per-member output args, called once from `always_comb`). First cut = a **pair** (`k=2`) sharing a non-constant operand; **soundness rule** = mutual fan-in independence (no cycle through the shared task). Reuses the cone-function dedup render primitives (`cone_function_params`/`cone_operand_ref`/`render_cone_gate_expr`) + the single-gate task candidate predicate. Own `multi_output_task_emit_prob` knob (single-gate surface stays byte-identical; reusing `task_emit_prob` rejected) + `num_emitted_multi_output_tasks` metric (schema `1.13 → 1.14` at impl) + `--multi-output-task-gate` / `saw_multi_output_task_emit` (`__mt(` detection). Fresh probe (`anvil-se-motask-probe/`): a 2-output combinational task is Verilator `-Wall` 2012/2017/2023 + Yosys both modes + Icarus clean and iverilog-sim-equiv (5000 vectors). The recorded deferred runner-up (decision `0016` `.9` probe). Split `.11` (design) + `.12` (impl, pre-split `.12a`/`.12b`) + future `.13+`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.10b.3` | `done` | User-facing docs closeout — the fifth surface delivered end-to-end. `book/src/structured-emission.md` gains a `## The fifth surface: a multi-gate-cone function automatic` section (byte-verified seed-4 before/after — `xor_0 = i_1 ^ i_3; sub_0 = i_2 - xor_0;` → `function automatic sub_0__cf(a0,a1,a2)` with a local `xor_0 = a0 ^ a2;` + return + the call, interior wire+assign suppressed; the single-use-interior rule; the separate `cone_function_emit_prob` knob; the five-way mutual exclusion; metric @ schema `1.11` + the gate; skip-sentinelled repro) + the `cone_function_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" + the KM how-to card `multi-gate-cone-function-emit` (KM 43→44 facts / 351→364 keys). `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `book_examples` 3/3 green; book before/after byte-verified + downstream-clean. Docs-only / DUT byte-identical. Closes `.10b.3` / `.10b` / `.10` — the fifth structured surface delivered end-to-end; lane returns to no current frontier. |
| — | `STRUCTURED-EMISSION-EXPANSION.10b.2` | `done` | Metric + repo-owned gate for the fifth surface. `Metrics::num_emitted_cone_functions` (= `m.cone_function_gates.len()`, `#[serde(default)]`) surfaced in introspection `module_metrics` ⇒ `SCHEMA_VERSION` `1.10 → 1.11` (the new derived metric bumps; the `.10b.1` knob rode the version). Bumped all current-output schema refs (9 assertions + schema doc + README + USER_GUIDE + 5 book example JSONs + CODEBASE envelope/changelog); historical attributions intact. Lib proof `metrics_count_emitted_cone_functions`. `tool_matrix --cone-function-gate` + `ScenarioSet::ConeFunctionSweep` + `build_cone_function_sweep_scenarios`/`cone_function_focus_config` (comb-only `cone_function_emit_prob=1.0` × 3 strategies; `terminal_reuse_prob=0.3` keeps single-use cone interiors plentiful) + `ModuleReport.emitted_cone_function` (`__cf(` detection, distinct from the single-gate `__f(`) + `saw_cone_function_emit` + `MatrixReport.cone_function_gate` + early-return gap arm + 5 proofs + 6 fixture updates + `test_cli` default + README/USER_GUIDE/CODEBASE gate entries. Banked clean `anvil-cone-function-gate-r1` (3 scenarios / 12 modules / 12 emitting a cone function / 148 cone functions / `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). `cargo test --lib` 502 / `--bin tool_matrix` 73 / snapshots 6/6 byte-identical. Default-off / DUT byte-identical. Closes `.10b.2`; frontier → `.10b.3`. |
| — | `STRUCTURED-EMISSION-EXPANSION.10b.1` | `done` | The live cone-function emit surface: `Config::cone_function_emit_prob` (separate from `function_emit_prob`) + `Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>>` + new `src/ir/cone_function_emit.rs` (`annotate_cone_function_gates` — `compute_use_counts` over all consumer sites, the post-order **single-use** cone-walk, greedy node-order selection with interior reservation, run last) + two guarded `gen/mod.rs` rolls (after `task_emit`, single + design) + the `src/emit/sv.rs` cone-decl section + interior-suppression (net-decl **and** gate-assign loops) + 4 render helpers + 8 lib proofs. Two impl wrinkles handled: `node_ref` resolves inputs/constants/flops intrinsically (⇒ a dedicated `render_cone_gate_expr`, not a `render_gate` override), and an absorbed interior suppresses its module **wire** decl + inline assign (`use_count==1` makes it safe). No metric / no schema bump (those at `.10b.2`). Default-off / DUT byte-identical (`cargo test --lib` 493→501, snapshots 6/6). Forced sweep (`anvil-cf-sweep/`, 8 seeds): 18 cone functions, Verilator `-Wall` Δ=0 vs OFF + both Yosys + Icarus clean. |
| — | `STRUCTURED-EMISSION-EXPANSION.10a` | `done` | Design-detail (no source): resolved decision `0016`'s five open questions against the real `function_emit.rs` (the single-gate predicate to fork), `analyze.rs` (`build_cone`/`visit` — the post-order walk + support-leaf boundary rules), `sv.rs` (`render_gate_function_decl/_body/_call` to extend to a multi-statement body), `gen/mod.rs` (the roll chain — run cone-function last), `config.rs` (the knob list). Pinned: `cone_function_emit_prob` (separate knob); absorb only admissible (non-structured/non-`Slice`), non-sibling-marked, **single-use-within-cone** interior gates (else boundary param; `Constant` folds inline); topo-order body + module-wire-name locals + ascending-NodeId params; `Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>>`; `num_emitted_cone_functions` (schema `1.10 → 1.11`) + `--cone-function-gate`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.9` | `done` | Decision `0016`: picked the FIFTH structured surface — the **multi-gate-cone `function automatic`** (deepen the first surface from a single gate to a whole combinational cone: params = support leaves, body = topo-ordered function-local temps for interior gates, return = root). Chosen on the by-construction-source axis (decision `0015`): any cone with `>= 2` interior gates qualifies (pervasive), vs the multi-output task's policy-laden source + nested generate's absent 2D source. Fresh probe (`anvil-se9-probe/`, Verilator `-Wall` + both Yosys + Icarus): zero `%Warning` + iverilog-sim-proven `==` the inline cone (4000 vec); multi-output task also clean+sim-equiv (deferred runner-up); nested generate clean-but-no-source. Its **own** `cone_function_emit_prob` knob (single-gate surface stays byte-identical; reusing `function_emit_prob` rejected) + `num_emitted_cone_functions` (schema `1.10→1.11` at impl) + `--cone-function-gate`. Split `.9` (design) + `.10` (impl, pre-split `.10a`/`.10b`) + future `.11+`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.8b` | `done` | Impl of the fourth surface (the wider-lane `generate for` part-select): relaxed `src/ir/generate_loop.rs` `gate_qualifies` to `LW >= 1` (`width == N*LW`) + the `src/emit/sv.rs` `render_generate_loop_block` `[gi*LW +: LW]` branch (`LW==1` `[gi]` kept byte-identical) + 4 lib proofs (`wide_lane_replication_qualifies`, `mismatched_result_width_replication_does_not_qualify`, `marked_wide_lane_gate_emits_part_select_loop`, `marked_one_bit_lane_keeps_index_body_byte_identical`) + book/knobs/USER_GUIDE/README/CODEBASE_ANALYSIS/KM closeout. Downstream-clean: a per-seed ON-vs-OFF sweep (8 seeds) emits 9 wider-lane part-selects with Verilator `-Wall` Δ=0 + Yosys both + Icarus rc=0; `--generate-loop-gate` regression-clean (12/0). Reuses `generate_loop_emit_prob` + `num_emitted_generate_loops` (no new knob / no schema bump). `cargo test --lib` 493; snapshots 6/6 byte-identical. Closes `.8b` / `.8` — the fourth structured surface delivered end-to-end. |
| — | `STRUCTURED-EMISSION-EXPANSION.8a` | `done` | Design-detail (no source): resolved decision `0015`'s open questions against the real `generate_loop.rs` `gate_qualifies` + `sv.rs` `generate_loop_gate`/`render_generate_loop_block` — keep `generate_loop_gate` returning `(lane, N)` (recompute `LW` in the renderer); branch `LW==1` (verbatim `[gi]`) vs `LW>1` (`[gi*LW +: LW]`); relax the predicate to `LW >= 1` / `width == N*LW` (exclusions unchanged); byte-identity contract for the shipped 1-bit surface; downstream proof = a deterministic lib emit-test + the existing `--generate-loop-gate`. **Corpus-liveness proven**: a 300-module sweep emits 20 multi-bit-lane replications (of 448) — the surface fires on real generation, not hand-built-only. No new knob / no schema bump. |
| — | `STRUCTURED-EMISSION-EXPANSION.7` | `done` | Decision `0015`: picked the FOURTH structured surface — the **wider-lane `generate for` part-select** (broaden the `generate for` lane from 1-bit to `LW >= 1`, rendering `assign <wire>[gi*LW +: LW] = <x>;`, closing the recorded wider-lane follow-up). A fresh empirical probe (Verilator 5.046 `-Wall` + Yosys 0.64 both modes + Icarus 13.0) accepts it warning-clean + iverilog-sim-proves it `== {N{x}}`; `interface`/`modport` empirically DISQUALIFIED (Icarus syntax-fail + both-Yosys implicit-decl warn); nested-generate recorded clean-but-bigger-blast-radius. Reuses the existing `generate_loop_emit_prob` knob + `num_emitted_generate_loops` metric (no new knob / no schema bump). Split `.7` (design) + `.8` (impl, pre-split `.8a`/`.8b`) + future `.9+`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.6b.3` | `done` | The user-facing closeout: a `## The third surface: a combinational task automatic` section in `book/src/structured-emission.md` (byte-verified seed-1 before/after — the inline `shr_0 = i_2 >> 2'h3` becomes the `task automatic`/`always_comb`/passthrough form; the function-surface candidate parallel; the output-var passthrough; the four-way mutual exclusion; the `gi`-free single-gate rule; metric @ schema `1.10` + gate) + the `task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" (config-file-only knob) + the KM how-to card `combinational-task-emit` (KM 40→41 facts / 318→331 keys). Docs-only / DUT byte-identical. `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. Closes `.6b.3` / `.6b` / `.6` — the third structured surface delivered end-to-end. |
| — | `STRUCTURED-EMISSION-EXPANSION.6b.2b` | `done` | The repo-owned `tool_matrix --task-emit-gate`: `--task-emit-gate` flag + `ScenarioSet::TaskEmitSweep` + `build_task_emit_sweep_scenarios`/`task_emit_focus_config` (one comb-only `task_emit_prob=1.0` DUT × three construction strategies) + `ModuleReport.emitted_combinational_task` SV-text detection (`"task automatic"`) + `saw_combinational_task_emit` coverage fact + `MatrixReport.task_emit_gate` + early-return gap enforcement + 5 proofs + 6 fixture updates + the `test_cli` default. Banked clean `anvil-task-emit-gate-r1` (3 scenarios / 12 modules / 12 emitting a task / `coverage_gaps = []` / `12/0` Verilator + both Yosys + Icarus compile). README + USER_GUIDE + CODEBASE_ANALYSIS gate entries. Templated on `--generate-loop-gate`. Default-off / DUT byte-identical (snapshots 6/6); `cargo test --bin tool_matrix` 68. |
| — | `STRUCTURED-EMISSION-EXPANSION.6b.2a` | `done` | The metric + schema bump: `Metrics::num_emitted_combinational_tasks` (`= m.task_emit_gates.len()`, `#[serde(default)]`) surfaced in introspection `module_metrics` ⇒ schema MINOR bump `1.9 → 1.10` (the metric bumps; the `.6b.1` knob rode the version). MINOR is an integer ⇒ `1.9 → 1.10` (ten), not a decimal. Bumped all current-output schema refs (9 assertions + schema doc + README + USER_GUIDE + 5 book example JSONs + the CODEBASE_ANALYSIS envelope line); historical landing attributions left intact. Lib proof; `cargo test --lib` 490 + snapshots 6/6 + mdbook green; end-to-end introspect default `0` / forced `39`. Precedented (`1.8→1.9` `num_emitted_generate_loops`). |
| — | `STRUCTURED-EMISSION-EXPANSION.6b.1` | `done` | Live surface delivered: `Config::task_emit_prob` + `Module.task_emit_gates` + new `src/ir/task_emit.rs` (`annotate_task_emit_gates`, the function-emit candidate predicate **plus** exclusion of the three sibling projections) + the two guarded gen-time call-site rolls (after generate_loop) + the `to_sv_with_modules` `task_emit_gate` accessor + `render_gate_task_decl` (body via the reused `render_gate_function_body`) + `render_gate_task_call` (the `logic <wire>__tv` var + the `always_comb <wire>__t(...)` call) + the gate-assign-loop passthrough `assign <wire> = <wire>__tv;` + 11 lib proofs. Output-var + passthrough integration (the `.6a` first cut). No schema bump (default-off prob-knob precedent; the `.6b.2` metric bumps `1.9→1.10`). Default-off / DUT byte-identical (snapshots 6/6; lib 489); forced `task_emit_prob=1.0` sweep clean across Verilator `--lint-only` (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus (`anvil-te-r1/`, 5 seeds, 4–39 tasks each). |
| — | `STRUCTURED-EMISSION-EXPANSION.6a` | `done` | Design-detail (no source): grounded decision `0014` in the real emitter (the `to_sv_with_modules` function-decl + generate-block sections as the template; the per-gate assign-loop `continue` pattern; the **reuse of `render_gate_function_body` verbatim** as the task body) + the `function_emit.rs`/`generate_loop.rs` gen-time-annotation chain. Pinned all five points: (1) the **output-var + passthrough-`assign`** integration (keep `<wire>` a net, add `logic <wire>__tv`, `always_comb <wire>__t(<wire>__tv, …)`, swap the gate's assign RHS to `<wire>__tv` — only the gate's own drive changes; `<wire>`-as-var rejected for the first cut); (2) gen-time `src/ir/task_emit.rs` `annotate_task_emit_gates` + `Module.task_emit_gates`, the function-emit predicate plus exclusion of the three sibling projections, run after generate_loop; (3) the `task automatic` decl + `always_comb` call + assign-RHS swap; (4) `Config::task_emit_prob` (config-file-only, default `0.0`, byte-identical); (5) `num_emitted_combinational_tasks` metric (schema `1.9→1.10`) + `tool_matrix --task-emit-gate` / `saw_combinational_task_emit`. `.6b` impl shape recorded. |
| — | `STRUCTURED-EMISSION-EXPANSION.5` | `done` | Decision `0014`: picked the third surface — a default-off, valid-by-construction combinational `task automatic` emit-projection of a single combinational gate (the decision `0012` single-gate parallel, but a procedural `task` with an `output` arg called from `always_comb`), over nested `generate` and `interface`/`modport`. `task` was the recorded leading candidate (decision `0013`). Empirically grounded this session: a combinational `task` called from `always_comb` is clean across Verilator `-Wall` + both Yosys + Icarus, in both the direct-output and the output-var passthrough forms. Discipline, opt-in `task_emit_prob`, `saw_combinational_task_emit` gate. Split `.5`/`.6`/`.7+`. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.4b.3` | `done` | The user-facing closeout of the SECOND surface: a `## The second surface: a generate for loop` section in `book/src/structured-emission.md` (byte-verified seed-12 before/after — the inline `{5{slice_0}}` becomes the `genvar`/`generate for` block; the `{N{x}}` 1-bit-lane rule; the wider-lane part-select exclusion; the `function_emit` mutual exclusion; the `gi = gi + 1` form; metric + gate) + the `generate_loop_emit_prob` knob entry in `book/src/knobs.md` (the `### Structured emission` subsection), `USER_GUIDE.md`, and the README "Current CLI truth" (config-file-only knob) + the Knowledge Map how-to card `generate-loop-emit` (KM 38→39 facts / 296→309 keys). Docs-only / DUT byte-identical. `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. |
| — | `STRUCTURED-EMISSION-EXPANSION.4b.2b` | `done` | The repo-owned `tool_matrix --generate-loop-gate`: `ScenarioSet::GenerateLoopSweep` + `build_generate_loop_sweep_scenarios` (one comb-only `generate_loop_emit_prob=1.0` DUT × three construction strategies) + `ModuleReport.emitted_generate_loop` SV-text detection + `saw_generate_loop_emit` coverage fact + early-return gap enforcement + 5 cargo-portable proofs + 6 fixture updates. Banked clean `anvil-generate-loop-gate-r1` (3 scenarios / 12 modules / 8 emitting a loop / `coverage_gaps = []` / `12/0` Verilator + both Yosys + Icarus compile). Templated on `--function-emit-gate`. Default-off / DUT byte-identical (snapshots 6/6). |
| — | `STRUCTURED-EMISSION-EXPANSION.4b.2a` | `done` | The metric `Metrics::num_emitted_generate_loops` (`= m.generate_loop_gates.len()`) surfaced in introspection `module_metrics` ⇒ schema MINOR bump `1.8 → 1.9`. Lib proof; `cargo test --lib` 478 + snapshots 6/6 + mdbook all green; end-to-end introspect default `0` / forced `50`. Precedented (`1.7→1.8` `num_emitted_combinational_functions`). Bumped all current-output schema refs (9 test assertions + schema doc + README + USER_GUIDE + 5 book example JSONs + the CODEBASE_ANALYSIS envelope line); historical landing attributions left intact. |
| — | `STRUCTURED-EMISSION-EXPANSION.4b.1` | `done` | Live surface delivered: `Config::generate_loop_emit_prob` + `Module.generate_loop_gates` + new `src/ir/generate_loop.rs` (`annotate_generate_loop_gates`, the `{N{x}}` 1-bit-lane replication candidate predicate excluding function-emit marks) + the two guarded gen-time call-site rolls (after function_emit) + the `to_sv_with_modules` `generate_loop_gate` accessor + `render_generate_loop_block` + the generate-block section + the assign-loop inline-replication suppression + 9 lib proofs. Increment form `gi = gi + 1` (the portable form; `gi++` not retired). No schema bump (default-off prob-knob precedent). Default-off / DUT byte-identical (snapshots 6/6; lib 477); forced `generate_loop_emit_prob=1.0` sweep clean across Verilator `--lint-only` (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus (`anvil-gl-r1/`, 5 seeds, 62–168 loops each). |
| — | `STRUCTURED-EMISSION-EXPANSION.4a` | `done` | Design-detail (no source): grounded decision `0013` in the real emitter (`render_gate`'s `Concat` replication predicate at `sv.rs:1159` — `operands.len() >= 2 && all-same-NodeId ⇒ {N{x}}`; the `to_sv_with_modules` function-decl-section template) + the `function_emit.rs`/`soft_union.rs` gen-time-annotation precedent + `src/config.rs`/`src/gen/mod.rs`. Pinned all five points: (1) selection = a `{N{x}}` replication `Concat` with a **1-bit lane** (⇒ `W == N`, `assign <wire>[gi] = <x>` byte-faithful), mutually exclusive with function-emit (excludes `m.function_emit_gates`, run after function_emit); (2) gen-time `annotate_generate_loop_gates` + `Module.generate_loop_gates`; (3) the `genvar <wire>__gi` / `generate for` rendering + the assign-loop `continue` suppression; (4) `Config::generate_loop_emit_prob` (default `0.0`, config-file-only, byte-identical); (5) `tool_matrix --generate-loop-gate` / `saw_generate_loop_emit` (full Verilator + both Yosys plan). Flagged the gate-shape risk (the corpus must emit `{N{x}}` 1-bit replications — the one-hot mux-mask idiom). `.4b` impl shape recorded. |
| — | `STRUCTURED-EMISSION-EXPANSION.3` | `done` | Decision `0013`: picked the second surface — a default-off, valid-by-construction `generate for` loop emit-projection of an existing `{N{x}}` replication (over `task` [leading future], `interface`/`modport`, and `generate if`), with its discipline, opt-in `generate_loop_emit_prob`, and downstream gate. Empirically grounded (Verilator `-Wall` + both Yosys + Icarus accept `generate for` clean; the DUT emitter has no generate today; the frontend lane has `generate if`). Split `.3`/`.4`/future. No source change. |
| — | `STRUCTURED-EMISSION-EXPANSION.2b.2c` | `done` | The user-facing closeout of the FIRST surface: a new `How It Works` book chapter `book/src/structured-emission.md` (byte-verified seed-42 before/after; single-gate rule; `Slice`/structured exclusions; duplicate-operand positional params; combinational-only; why-first rationale; metric + gate) + the `function_emit_prob` knob entry in `book/src/knobs.md` (new `### Structured emission` subsection), `USER_GUIDE.md`, and the README "Current CLI truth" (config-file-only knob) + the Knowledge Map how-to card `combinational-function-emit`. Docs-only / DUT byte-identical. `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. |
| — | `STRUCTURED-EMISSION-EXPANSION.2b.2b` | `done` | The repo-owned `tool_matrix --function-emit-gate`: `ScenarioSet::FunctionEmitSweep` + `build_function_emit_sweep_scenarios` (one comb-only `function_emit_prob=1.0` DUT × three construction strategies) + `ModuleReport.emitted_combinational_function` SV-text detection + `saw_combinational_function_emit` coverage fact + early-return gap enforcement + 5 cargo-portable proofs. Banked clean `anvil-function-emit-gate-r1` (3 scenarios / 12 modules / 608 emitted functions / `coverage_gaps = []` / `12/0` Verilator + both Yosys + Icarus compile). Templated on `--signoff-knob-sweep-gate` + the soft_union detection precedent. Default-off / DUT byte-identical (snapshots 6/6). |
| — | `STRUCTURED-EMISSION-EXPANSION.2b.2a` | `done` | The metric `Metrics::num_emitted_combinational_functions` (= `m.function_emit_gates.len()`) surfaced in introspection `module_metrics` ⇒ schema MINOR bump `1.7 -> 1.8`. Lib proof; 468 lib tests + snapshots 6/6 + mdbook all green; end-to-end introspect default `0` / forced `1256`. Precedented (1.0->1.1 `bisimulation_flops_merged`). |
| — | `STRUCTURED-EMISSION-EXPANSION.2b.1` | `done` | Live surface delivered: `Config::function_emit_prob` + `Module.function_emit_gates` + `src/ir/function_emit.rs` (`annotate_function_emit_gates`) + the gen-time call-site rolls + the `to_sv_with_modules` `<wire>__f` `function automatic` decl/positional-body/call rendering + 9 lib proofs + a forced-knob downstream sweep. **`Slice` excluded** (a bit-select uses only a sub-range ⇒ `-Wall UNUSEDSIGNAL` on a full-width param; still emitted inline, nothing retired). No schema bump (default-off prob-knob precedent). Default-off / DUT byte-identical (snapshots 6/6). |
| — | `STRUCTURED-EMISSION-EXPANSION.2a` | `done` | Design-detail (no source): pinned the first-cut single-gate "operand function" (minimal cone ⇒ zero sharing hazard), the gen-time annotation (`Module.function_emit_gates` + `annotate_function_emit_gates`, the `soft_union.rs` precedent), the `function automatic` signature/positional-body/call rendering, the `function_emit_prob` knob, and the downstream gate. Pre-split `.2b` → `.2b.1`/`.2b.2`. |
| — | `STRUCTURED-EMISSION-EXPANSION.1` | `done` | Decision `0012`: picked the combinational `function automatic` emit-projection as the first surface (over interface/modport + nested generate), with its valid-by-construction discipline, opt-in `function_emit_prob`, and downstream gate. Split `.1`/`.2`/future. No source change. |

## Decisions

- `2026-06-23` (`.18`, decision
  [`0029`](../decisions/0029-structured-emission-ninth-surface-casez-mux-masked-priority-chain.md)):
  the **ninth** structured surface is a default-off, valid-by-construction procedural
  `always_comb` `if`/`else if` **masked** priority chain emit-projection of a wildcard
  `CasezMux` gate. The `CasezMux` (rendered today as a parallel `casez (sel) … default`
  statement; `src/emit/sv.rs` `:724` + `render_casez_pattern` `:2171`) is re-expressed as
  a chain of **masked** equality tests `(sel & care_mask) == value_masked` — the existing
  `care_mask = (~wildcard_mask) & sel_mask` match idiom from `metrics.rs:2940` /
  `compact.rs:603` — writing the gate's existing `always_comb`-written `logic` var, **no
  `__cv` passthrough** (the eighth-surface precedent). It generalizes the eighth surface's
  bare-equality `CaseMux` chain (decision `0028`) to the wildcard `CasezMux`: a different IR
  candidate (`CasezMux` vs `CaseMux`), a masked compare vs a bare equality, and a wildcard
  `casez` source vs an equality `case`. Candidate = a **dynamic-selector** `CasezMux`
  (selector operand not a `Node::Constant`; a constant-selector `CasezMux` statically
  collapses to a continuous `assign` and is excluded, keeping the chain count exact);
  `CaseMux` owned by the eighth surface; `ForFold` + all sibling marks excluded; pass runs
  last. **Empirical probe this session DISQUALIFIED the concise `sel ==? pattern`
  wildcard-equality form** — Yosys `0.64` rejects `==?` (`syntax error`) in both repo modes
  — so the lowered masked-AND form ships; it is Verilator `-Wall` 2012/2017/2023 + both
  Yosys modes (0 warnings) + Icarus clean and exhaustively iverilog `vvp` sim-equivalent to
  the `casez` (128/128 disjoint + 128/128 overlapping-priority, 0 mismatches). Generator
  facts: `build_casez_patterns` (`cone/motifs.rs:832`) uses `wildcard_bits = 1` ⇒ arms
  non-overlapping, all-wildcard arm impossible ⇒ no constant-true condition. Own
  `casez_mux_if_emit_prob` knob (separate from `case_mux_if_emit_prob`/`mux_if_emit_prob`;
  reusing one rejected) + `num_emitted_casez_mux_if_chains` metric (schema `1.16 → 1.17` at
  impl) + `--casez-mux-if-gate` / `saw_casez_mux_if_emit` (metric-keyed, no new text token;
  `casez_mux_prob`-biased focus config). First cut = the wildcard `CasezMux`; nested /
  multi-level `generate` (no by-construction source) and `interface`/`modport` (empirically
  disqualified since `.7`/decision `0015`) remain `.20+`, each its own decision.

- `2026-06-22` (`.14`, decision
  [`0027`](../decisions/0027-structured-emission-seventh-surface-procedural-if-else.md)):
  the **seventh** structured surface is a default-off, valid-by-construction
  **procedural `always_comb` `if`/`else`** emit-projection of a `Mux` gate. The 2:1
  `Mux` (`[sel, a, b]`, `sel.width == 1`), rendered today as the continuous-assign
  ternary `assign <g> = (sel) ? (a) : (b);`, is re-expressed as a procedural
  conditional writing a per-gate `<g>__cv` output var, the existing net driven by a
  passthrough `assign` — the decision-`0014` single-gate-task output-var + passthrough
  mechanism, but a bare `always_comb if/else` rather than a task call. It is the
  **first procedural-conditional construct** in the lane: none of the six delivered
  surfaces emits a procedural `if`/`else` (the six are function/task/generate
  projections; the `Mux` is a continuous-assign ternary; `CaseMux`/`CasezMux` are
  `case`/`casez`). Chosen over nested/multi-level `generate` (no by-construction
  source — operand-uniqueness CSE shares the inner `{N{x}}` so the existing
  single-level `generate for` already fires on the outer `{M{y}}`) and
  `interface`/`modport` (empirically disqualified since `.7`/decision `0015`). Own
  `mux_if_emit_prob` knob (separate from the task/function knobs; reusing one
  rejected) + `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15` at impl) +
  `--mux-if-gate` / `saw_mux_if_emit` (`__cv` detection). First cut = the 2:1 `Mux`;
  the N-way `CaseMux` → `if`/`else if` priority chain is the recorded `.16+` follow-up.
  The ADR pins the discipline, the candidate set, the rejected alternatives, and the
  `.15a` open questions (pass ordering, the `Module` carrier, the emitter
  integration, the knob/metric/gate names). Default-off / DUT byte-identical. Split
  `.14` (design) + `.15` (impl, pre-split `.15a`/`.15b`) + future `.16+`.

- `2026-06-22` (`.13a`, no new decision record — covered by decision
  [`0025`](../decisions/0025-structured-emission-sixth-surface-multi-output-task.md),
  whose "Tree split → future (`.13`+)" + "Rejected alternatives → Wider groups
  (`k > 2`)" already enumerate this deepening): the first **deepening** of the
  sixth surface widens the multi-output `task automatic` group from the first-cut
  **pair** (`k = 2`) to a bounded **`k > 2`**. A deepening of an already-decided,
  proven surface needs no new ADR; the design-detail (the greedy group-extension
  algorithm, connected co-support, generalized mutual fan-in independence, the
  const cap, the no-new-knob/metric/schema decision, the byte-identical/RNG
  argument) is pinned in `DEVELOPMENT_NOTES.md` (the `.12a` design-detail
  precedent). The emitter was already written k-agnostic at `.12b.1`, so the only
  source change is `annotate_multi_output_task_groups`.

- `2026-06-22` (`.11`, decision [`0025`](../decisions/0025-structured-emission-sixth-surface-multi-output-task.md)):
  picked the **sixth** richer-structured surface autonomously at a
  no-active-frontier boundary (`feedback_pick_and_roll_at_no_frontier`). It is a
  default-off, opt-in, **valid-by-construction multi-output combinational `task
  automatic`** — a generalization of the third surface (decision `0014`'s
  single-gate task) from one `output` to several: a **co-supported group** of
  qualifying combinational gates (the single-gate task candidate set) is co-emitted
  into **one** `task automatic` whose **deduplicated input formals** carry their
  shared support, called once from `always_comb` into per-member output vars; each
  member's net is driven by a passthrough `assign`. First cut = a **pair** (`k=2`)
  sharing a **non-constant** operand (so the deduplicated task genuinely has a
  shared formal feeding multiple outputs — the co-supported sink). **Soundness
  rule:** the members must be **mutually fan-in-independent** (no member in
  another's transitive fan-in), else the shared task closes a combinational cycle
  through the single `always_comb` call (Verilator `UNOPTFLAT`) — cheaply checked
  via a bounded backward DFS leveraging the IR's operand-topological `NodeId`
  invariant (`intern_gate` appends after its operands). Grouping is **rules-first**
  (mark co-supported pairs at construction time; never generate-then-filter); its
  **own** opt-in `multi_output_task_emit_prob` knob (default `0.0` ⇒ byte-identical
  / snapshots untouched) + the `--multi-output-task-emit-prob` CLI flag, **separate
  from `task_emit_prob`** so the shipped single-gate surface stays byte-identical
  (reusing `task_emit_prob` **rejected**). Mutually exclusive with the five existing
  per-gate projections; the pass runs after `task_emit` and before `cone_function`
  (extended to exclude multi-output members). **Reuses the cone-function dedup
  render primitives** (`cone_function_params`-style operand dedup + `cone_operand_ref`
  + `render_cone_gate_expr` with an empty interior set) + the single-gate task
  candidate predicate — one body-render family, one selection predicate, no parallel
  machinery (`feedback_full_factorization`). Combinational only; no new IR node / no
  new computed truth. A new `num_emitted_multi_output_tasks` metric (=
  `multi_output_task_groups.len()`) MINOR-bumps the introspection schema `1.13 →
  1.14` at impl. Downstream gate: `tool_matrix --multi-output-task-gate` (templated
  on `--task-emit-gate` / `--cone-function-gate`) forces
  `multi_output_task_emit_prob = 1.0` over comb-only DUTs across the three
  strategies, gated on `saw_multi_output_task_emit` (`__mt(` SV-text detection,
  distinct from the single-gate `__t(` and the cone `__cf(`), full Verilator + both
  Yosys + Icarus. Empirically grounded this session (`anvil-se-motask-probe/`):
  a 2-output combinational task with a shared input formal is accepted with **zero
  `%Warning`** by Verilator 5.046 `-Wall` under `--language 1800-2012/2017/2023` +
  both repo Yosys modes + Icarus `iverilog -g2012`, and `iverilog`+`vvp` prove it
  **bit-equal to the inline two `assign`s** over 5000 random vectors. The recorded
  deferred runner-up (decision `0016`'s `.9` probe). Rejected: positional
  non-deduplicated formals (no real co-support), grouping on a shared constant
  operand (folds inline ⇒ no shared formal), grouping fan-in-dependent members
  (cycle), wider `k > 2` groups in the first cut (pair is minimal/reviewable; `.13+`),
  reusing `task_emit_prob`, a semantic IR node, generate-then-filter, and changing
  the default. Split `.11` (done) + `.12` (impl, pre-split `.12a`/`.12b`) + future
  `.13+` (wider task groups, nested/multi-level generate, interface/modport). No
  source change.

- `2026-06-17` (`.9`, decision [`0016`](../decisions/0016-structured-emission-fifth-surface-cone-function.md)):
  picked the **fifth** richer-structured surface autonomously at a
  no-active-frontier boundary (`feedback_pick_and_roll_at_no_frontier`). It is a
  default-off, opt-in, **valid-by-construction multi-gate-cone `function
  automatic`** — a behaviour-preserving **deepening of the first surface**
  (decision `0012`, which took a single gate over its direct operands; the cone
  projection was its recorded follow-up) from one gate to an entire combinational
  cone. For a selected root gate whose combinational fan-in (stopping at the
  `output_support` support-leaf boundary: primary inputs / flop `Q`s / instance
  outputs / constants) has `>= 2` interior gates, the emitter renders `function
  automatic logic[W-1:0] <root>__cf(<support-leaf params>)` with one
  function-local `logic` temp per interior gate in topological order + `return
  root`, and the use site becomes a call — behaviour-identical to the inline
  per-gate chain. Chosen on the **decisive by-construction-source axis** (decision
  `0015`): any cone with `>= 2` interior gates qualifies (pervasive), vs the
  multi-output task's policy-laden co-supported-sink groups and nested generate's
  absent 2D source. Empirically grounded this session (`anvil-se9-probe/`):
  the cone function is accepted with **zero `%Warning`** by Verilator 5.046
  `-Wall` + both repo Yosys modes + Icarus `iverilog -g2012`, and iverilog
  simulation proves it **bit-equal to the inline cone** over 4000 random vectors;
  the same probe confirms a multi-output `task` is also clean + sim-equiv (the
  deferred runner-up) and nested `generate` clean-but-no-2D-source. Discipline:
  rules-first (mark a root at construction time; never generate-then-filter); its
  **own** opt-in `cone_function_emit_prob` knob (default `0.0` ⇒ byte-identical /
  snapshots untouched), **separate from `function_emit_prob`** so the shipped
  single-gate surface stays byte-identical (reusing `function_emit_prob`
  **rejected** — it would change that knob's output / blur two surfaces);
  mutually exclusive with the four existing per-gate projections (the cone absorbs
  its interior gates); combinational only (stops at the support-leaf boundary); no
  new IR node / no new computed truth. A new `num_emitted_cone_functions` metric
  MINOR-bumps the introspection schema `1.10 → 1.11` at the impl. Downstream gate:
  a new `tool_matrix --cone-function-gate` (templated on `--function-emit-gate`)
  forces `cone_function_emit_prob = 1.0` over comb-only DUTs across the three
  strategies, gated on `saw_cone_function_emit`, full Verilator + both Yosys +
  Icarus. Rejected: multi-output task fifth (deferred — policy-laden source),
  nested generate fifth (no by-construction 2D source), `interface`/`modport`
  (disqualified at `0015`), reusing `function_emit_prob`, a semantic IR node,
  generate-then-filter, and changing the default. Split `.9` (done) + `.10`
  (impl, pre-split `.10a`/`.10b`) + future `.11+` (multi-output task, nested/
  multi-level generate, interface/modport). No source change.

- `2026-06-17` (`.7`, decision [`0015`](../decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md)):
  picked the **fourth** richer-structured surface autonomously at a
  no-active-frontier boundary (`feedback_pick_and_roll_at_no_frontier`). It is a
  default-off, opt-in, **valid-by-construction wider-lane `generate for`
  part-select** — a behaviour-preserving broadening of the second surface
  (decision `0013`) from the 1-bit lane to a lane of any width `LW >= 1`: a marked
  `{N{x}}` replication whose lane is `LW` bits (result `N*LW`) renders
  `generate for (gi=0; gi<N; gi=gi+1) assign <wire>[gi*LW +: LW] = <x>;`, while
  the `LW==1` case keeps the existing `assign <wire>[gi] = <x>;` verbatim (so the
  shipped 1-bit surface stays byte-identical). Bit-group `g` of `{N{x}}` is
  exactly the lane ⇒ byte-equivalent to the inline replication. Chosen over
  `interface`/`modport` (**empirically disqualified this session**: Icarus
  syntax-fails the modport port + both Yosys modes warn on the implicit
  interface-member decl — confirms the recorded weak-support claim), nested/
  multi-level `generate` (clean but bigger blast radius + no routine
  by-construction 2D source), and constant-predicate `generate if` (dead untaken
  branch; the frontend lane already exercises it). Empirically grounded this
  session: a wider-lane `generate for` part-select is accepted warning-clean by
  Verilator 5.046 `-Wall` + both repo Yosys modes + Icarus `iverilog -g2012`,
  and iverilog simulation proves the unrolled loop bit-equal to `{4{b}}`.
  Discipline: rules-first (broaden the `annotate_generate_loop_gates` predicate;
  never generate-then-filter); **reuses** the existing `generate_loop_emit_prob`
  knob (default `0.0` ⇒ byte-identical / snapshots untouched) and the
  `num_emitted_generate_loops` metric — **no new knob, no new metric, no
  introspection schema bump**; no new IR node / no new computed truth (the
  emit-projection precedent). Downstream gate: the existing
  `tool_matrix --generate-loop-gate` covers wider lanes once the predicate is
  relaxed; `.8` adds a focused wider-lane assertion. Split `.7` (done) + `.8`
  (impl; pre-split `.8a` design-detail + `.8b` impl) + future (`.9+`:
  nested/multi-level `generate`, `interface`/`modport`, richer tasks).
- `2026-06-16` (`.3`, decision [`0013`](../decisions/0013-structured-emission-second-surface-generate-loop.md)):
  picked the **second** richer-structured surface by explicit owner steer
  (*"structured emission: next surface"* → `generate`). It is a default-off,
  opt-in, **valid-by-construction `generate for` loop** emitted as a
  behaviour-preserving projection of an existing **replication** (leading source =
  a `{N{x}}` `Concat`, index-regular by construction, rendered as a single-level
  `generate for (genvar gi …) assign <wire>[gi] = <x>;` that unrolls to exactly
  the inline replication). Chosen over `task` (also clean for *simple combinational
  void* tasks on the current toolchain — so `0012`'s "weak task synth" is precisely
  a multi-output/side-effecting caution; `task` is the **leading future** candidate,
  `.5+`, not retired), `interface`/`modport` (still weak/inconsistent Yosys synth),
  and a constant-predicate `generate if` (dead untaken branch; the frontend lane
  already exercises it). Empirically grounded this session: the DUT emitter has no
  `generate`/`genvar` today; the frontend lane has `generate if`; and a
  representative `generate for` + a replication→loop projection are accepted
  warning-clean by Verilator 5.046 `-Wall` + both repo Yosys modes + Icarus.
  Discipline: rules-first (mark an already-valid replication node; never
  generate-then-filter), default-off `generate_loop_emit_prob` (proposed; default
  `0.0`) ⇒ byte-identical / snapshots untouched, no new IR node / no new whole-module
  behaviour (the `soft_union`/aggregate/`function_emit` precedent). Downstream gate:
  Verilator + both Yosys modes + Icarus accept the loops warning-clean, gated on a
  `saw_generate_loop_emit` fact. Split `.3` (done) + `.4` (impl; pre-split `.4a`
  design-detail + `.4b` impl) + future (`.5+`: `task`, nested/multi-level `generate`,
  `interface`/`modport`).
- `2026-06-16` (`.1`, decision [`0012`](../decisions/0012-structured-emission-first-surface-combinational-function.md)):
  activated the lane by explicit owner directive. The **first** richer-structured
  surface is a default-off, opt-in, **valid-by-construction combinational
  `function automatic`** emitted as a behaviour-preserving projection of an
  existing combinational cone (a `Gate` node + its fan-in, stopping at the
  `output_support` support-leaf boundary; the cone's support leaves are the
  function's parameter list; the body is the straight-line evaluation of the cone's
  internal gates, returning the root; the use site becomes a call). Chosen over
  `interface`/`modport` (weak/version-inconsistent Yosys synthesis ⇒ fails the
  both-Yosys-modes-clean bar) and nested `generate` (bigger emitter blast radius)
  and `task` (procedural/multi-output — a combinational function is the simpler
  first cut). Discipline: rules-first (no generate-then-filter; selection at
  construction time), default-off `function_emit_prob` (default `0.0`) ⇒
  byte-identical / snapshots untouched, no new IR node / no new computed truth (the
  `soft_union`/aggregate emit-projection precedent). Downstream gate: Verilator +
  both Yosys modes + Icarus accept the functions warning-clean, gated on a
  `saw_combinational_function_emit` fact. Split `.1` (done) + `.2` (impl) + future;
  pre-split `.2` → `.2a` (design-detail) + `.2b` (impl).
- `2026-06-15`: Registered `proposed` by owner roadmap steering as a named future
  capability lane. Not started; `SV-VERSION-TARGETING` was activated first.

## Open Questions

- Which structured surface is highest-leverage first (function/task vs
  interface/modport vs nested generate) — resolved by `.1` (function, decision
  `0012`).
- Which structured surface is next after the function — resolved by `.3`
  (`generate for`, decision `0013`, owner steer).
- The exact `generate for` index-regular source (`{N{x}}` replication leading) +
  selection mechanism (gen-time annotation vs emit-time) + genvar/loop rendering
  + the exact knob name — **resolved by `.4a`** (design-detail): first-cut source =
  a `{N{x}}` replication `Concat` with a **1-bit lane** (`render_gate`'s existing
  replication predicate, `sv.rs:1159`); **gen-time annotation**
  (`Module.generate_loop_gates` + `src/ir/generate_loop.rs`); a `genvar <wire>__gi`
  / `generate for` block + assign-loop `continue` suppression; knob
  `generate_loop_emit_prob` (config-file-only, default `0.0`); gate
  `tool_matrix --generate-loop-gate` / `saw_generate_loop_emit`.
- (`.4b`) Does the forced `generate_loop_emit_prob=1.0` comb-only gate corpus
  actually emit `{N{x}}` 1-bit replications (the one-hot mux-mask broadcast idiom)
  so the loops fire? Pinned as the load-bearing gate-shape risk at `.4a`; resolved
  at `.4b` by the banked forced-sweep evidence — `.4b.2b`'s
  `anvil-generate-loop-gate-r1` shows 8/12 modules emitting a loop, fact lit.
- Which structured surface is next after the `generate for` loop — resolved by
  `.5` (`task`, decision `0014`; the recorded leading candidate, autonomously
  selected at a no-frontier boundary per the owner *"pick any tree and roll"*
  directive).
- (`.6a`) The exact `task` net-vs-var integration (the output-var +
  passthrough-`assign` form vs making `<wire>` itself the `always_comb` var) +
  one-`always_comb`-per-call vs shared + the selection mechanism (gen-time
  annotation vs emit-time) + the exact knob name — deferred to `.6a`
  (design-detail) per decision `0014`. Both integration forms probed clean.

## Blockers

- None (not active by choice, not dependency).

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.19b.3` | **Ninth-surface user docs** (DOCS-ONLY ⇒ DUT byte-identical; no `src/` touched). `book/src/structured-emission.md` "## The ninth surface: a masked if/else if priority chain" section (byte-verified seed-1 before/after captured from the real emitter — the `casez (slice_0)` `2'b0?`/`2'b1?` block vs the masked `if ((slice_0 & 2'h2) == 2'h0)`/`(== 2'h2)` chain — + What-gets-wrapped / How-anvil-proves-it / Reproducing-it subsections) + the chapter-intro surface list (+ "a masked if/else if priority chain"); the 4 deferred book example-JSON `schema_version` `"1.16" → "1.17"` (`agent-mcp.md` ×1 + `api-tools.md` ×3); the `casez_mux_if_emit_prob` entry in `book/src/knobs.md` + `USER_GUIDE.md` + a `--casez-mux-if-gate` matrix-gate entry in `USER_GUIDE.md` + README "Current CLI truth" knob + gate paras; a `docs/knowledge/casez-mux-if-emit.md` KM card (links `[[case-mux-if-emit]]` + `[[structured-emission-ninth-surface-casez-mux-masked-priority-chain]]`), `KNOWLEDGE_MAP.md` regenerated (69 → 70 facts / 672 keys). **`mdbook build book` clean (HTML written, no warnings); `cargo test --test book_examples` 3/3 green (the new Reproducing-it bash block carries a `book-test: skip` sentinel with a reason); `bash knowledge-map/scripts/check_knowledge_map.sh` OK (facts valid / ids unique / map in sync / `casez-mux-if-emit` indexed).** The before/after byte-matches real emitter output (`anvil --seed 1 --config <casez-focused>` with/without `--casez-mux-if-emit-prob 1.0`; off == 0.0 byte-identical) — required rebuilding the stale `--bin anvil` release binary first (it lacked the `.19b.1` flag). `bash scripts/check_doctrines.sh` green (DOCS-ONLY exempt from the code-scoped checks). **`.19b.3` / `.19b` / `.19` close ⇒ the NINTH structured surface is delivered end-to-end.** Tree stays `active` at a no-frontier boundary. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.19b.2b` | **Ninth-surface repo-owned `tool_matrix --casez-mux-if-gate`** (CODE change — task-tree-owned by `.19b.2b`). The full gate wiring in `src/bin/tool_matrix.rs` (~30 touch points, 1:1 on `--case-mux-if-gate`): the flag + `ScenarioSet::CasezMuxIfSweep` + `build_casez_mux_if_sweep_scenarios` + `casez_mux_if_focus_config` (comb-only node-id+e-graph, `casez_mux_if_emit_prob=1.0`, `casez_mux_prob=0.9`, **BOTH** `comb_mux_prob` AND `case_mux_prob` zeroed — both short-circuit `casez_mux` in `cone.rs`) × 3 strategies + METRIC-KEYED `ModuleReport.emitted_casez_mux_if` (`= num_emitted_casez_mux_if_chains > 0`) + `CoverageSummary.saw_casez_mux_if_emit` + merge + `MatrixReport.casez_mux_if_gate` + run-plan/dispatch/mutual-exclusion/gap-arm/3 match arms/2 slug arms/`test_cli`/8 fixtures + 5 cargo proofs. Co-located: a 1-line blank-line fix to the `.19b.2a` `metrics.rs` test resolved a pre-existing rustfmt-1.9.0 fmt drift (HEAD failed `cargo fmt --all --check`). **`cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean (drift fixed); `cargo test --bin tool_matrix` green incl. the 5 new `casez_mux_if_*` proofs; `cargo test --lib casez_mux_if` 10/10; `cargo test --test snapshots` 6/6 byte-identical (default-off ⇒ DUT byte-identical).** **Banked clean `anvil-casez-mux-if-gate-r1`** (release `tool_matrix --casez-mux-if-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / 12 emitting a chain / 108 chains / `coverage_gaps = []` / `saw_casez_mux_if_emit = true` / **12/0** Verilator + Yosys without-abc + Yosys with-abc + Icarus compile. `bash scripts/check_doctrines.sh` green (4 doctrines; code-scoped `CODE-CHANGE-EVIDENCE` + `TASK-TREE-OWNERSHIP` satisfied). Default-off / DUT byte-identical. `.19b.2` closes; frontier → `.19b.3`. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.19b.2a` | **Ninth-surface metric + introspection schema bump `1.16 → 1.17`** (CODE change — task-tree-owned by `.19b`). `Metrics::num_emitted_casez_mux_if_chains` (`= m.casez_mux_if_gates.len()`, `#[serde(default)]`, exact) + the `metrics_count_emitted_casez_mux_if_chains` lib proof ⇒ `SCHEMA_VERSION` `"1.16" → "1.17"` across all current-output refs (`introspect/mod.rs` const + doc-comment history + 3 assertions; 8 `mcp/mod.rs` assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` current-version ×3 + a `1.16→1.17` changelog entry; README envelope ×2 + USER_GUIDE envelope ×1 + `CODEBASE_ANALYSIS.md` envelope), with per-metric `@ 1.16` landing attributions intact and the book JSONs deferred to `.19b.3`. **`cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` 635→636 (the new proof; all schema assertions at `"1.17"`); `cargo test --test snapshots` 6/6 byte-identical (default-off).** Live `--introspect`: default seed 2 ⇒ schema `1.17` + metric `0`; forced `casez_mux_if_emit_prob=1.0` seed 4 ⇒ `1.17` + `1`. No stray current `"1.16"` left in `src`. `bash scripts/check_doctrines.sh` green (4 doctrines; code-scoped checks satisfied). Default-off / DUT byte-identical. Frontier → `.19b.2b`. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.19b.1` | **The LIVE ninth structured surface** (CODE change — task-tree-owned by `.19b`). New `src/ir/casez_mux_if_emit.rs` (`annotate_casez_mux_if_gates`, the dynamic-selector `GateOp::CasezMux` predicate, run last; 9 lib proofs) + `Module.casez_mux_if_gates` + `ir/mod.rs` registration + `Config::casez_mux_if_emit_prob` + `--casez-mux-if-emit-prob` flag + two `gen/mod.rs` rolls (after `case_mux_if`) + the `emit/sv.rs` `GateOp::CasezMux` masked-chain body branch (`(sel & SW'h{care}) == SW'h{val}` via the existing `constant_value`/`bitmask` helpers, no `__cv`) + the `:769` trailing-default suppression tweak. **`cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` 626→635 (9 new proofs); `cargo test --test snapshots` 6/6 byte-identical (default-off ⇒ DUT byte-identical).** Forced `casez_mux_if_emit_prob=1.0` sweep (`scratchpad/sweep19`, 6 seeds, comb-only `casez_mux_prob=1.0`): every `casez` block → a masked chain (0 residual `casez`); Verilator `-Wall` ON-vs-OFF Δ=0 across 1800-2012/2017/2023 (18 comparisons); Yosys without-abc + abc-fast 0 issues; Icarus `iverilog -g2012` 0 msg lines; ON-vs-OFF iverilog sim-equiv seed 1 (8/8) + seed 4 (128/128, a real signal data arm), 0 mismatches. `bash scripts/check_doctrines.sh` green (4 doctrines; code-scoped `CODE-CHANGE-EVIDENCE` + `TASK-TREE-OWNERSHIP` satisfied — `CHANGES.md`/`MEMORY.md` + the owning task file co-staged). No metric/schema bump (the `.19b.2` metric bumps `1.16 → 1.17`). Default-off / DUT byte-identical. Frontier → `.19b.2`. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.19a` | **Ninth-surface impl design-detail** (no source change ⇒ DUT byte-identical). A `DEVELOPMENT_NOTES.md` design-detail entry grounding decision `0029` in a fresh read of the real code (`src/ir/case_mux_if_emit.rs` template; `src/emit/sv.rs` `GateOp::CasezMux` arm `:724` + `render_casez_pattern` `:2171` + `constant_value`/`bitmask`/`casez_pattern_matches` + the `:769` trailing-default suppression; `src/gen/cone/motifs.rs:832` `build_casez_patterns`; `src/metrics.rs:2940`/`src/ir/compact.rs:603` care-mask idiom; the `gen/mod.rs` roll chain; config/main/types/mod/introspect touch points), resolving impl points 0–7 (dynamic-selector `CasezMux` predicate; `casez_mux_if_gates` carrier; in-place masked-chain emitter branch `(sel & SW'h{care}) == SW'h{val}` + trailing-`else W'h0`, **no `__cv`**, + the `:769` suppression tweak; run last; knob/flag; metric + schema `1.16 → 1.17`; metric-keyed `--casez-mux-if-gate` + a focus config zeroing both `comb_mux_prob` and `case_mux_prob`; byte-identical/RNG) + the `.19b` proof plan. The empirical form selection is recorded (`sel ==? pattern` DISQUALIFIED — Yosys rejects `==?`; the masked-AND form ships). `bash scripts/check_doctrines.sh` green (DOCS-ONLY exempt from the code-scoped checks); `git diff --check` clean. No source change ⇒ DUT byte-identical. Frontier → `.19b.1`. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.18` | **Ninth-surface design/decision leaf — picked the wildcard `CasezMux` → masked `if`/`else if` priority chain** (DOCS-ONLY ⇒ no `src/` touched ⇒ DUT byte-identical). Decision `0029` (with KM front-matter) + `docs/decisions/INDEX.md` row + `KNOWLEDGE_MAP.md` regenerated + the task-tree updates (header, parent-node `Goal`/`Children` brought current `.1`–`.19`, `.18`/`.19` leaf entries, Current Frontier → `.19`, Decisions/Commit-Log/Changelog) + `docs/TASK_TREE.md` row + `CHANGES.md` + `MEMORY.md`. **Fresh empirical probe (`scratchpad/probe`, grounded in a real ANVIL-emitted `casez_mux_0` block — seed 4, `casez_mux_prob=1.0` comb-only): the `sel ==? pattern` form DISQUALIFIED — Yosys `0.64` `read_verilog -sv` rejects `==?` (`syntax error, unexpected '?'`) in BOTH modes (`synth -noabc` and `abc -fast`); the lowered masked-AND `(sel & care_mask) == value_masked` form CLEAN — Verilator `5.046` `-Wall --lint-only` 1800-2012/2017/2023 + both Yosys modes (0 warnings, `check` passes) + Icarus `iverilog -g2012`; iverilog `vvp` EXHAUSTIVELY sim-equivalent to the parallel `casez` (128/128 disjoint + 128/128 a hand-built overlapping-priority probe, 0 mismatches).** `bash knowledge-map/scripts/check_knowledge_map.sh` OK; `bash scripts/check_doctrines.sh` green (4 doctrines; DOCS-ONLY exempt from the code-scoped checks). DOCS-ONLY ⇒ DUT byte-identical. Frontier → `.19`. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.17b.3` | **Eighth-surface user docs — `.17b` / `.17` close ⇒ EIGHTH surface delivered end-to-end** (DOCS-ONLY ⇒ no `src/` touched ⇒ DUT byte-identical). `book/src/structured-emission.md` (the "## The eighth surface: a procedural `if`/`else if` priority chain" section with a byte-verified seed-1 before/after + the chapter-intro surface list) + `book/src/knobs.md` + `USER_GUIDE.md` + `README.md` "Current CLI truth" (the `case_mux_if_emit_prob` knob entry) + the deferred book example-JSON `schema_version` `1.15 → 1.16` refresh (`api-tools.md` ×3 + `agent-mcp.md` ×1) + the stale seed-42 `run_id` `3f1cad578805bd04 → ee39c1e3df8192dd` (the `run_id` is an FNV hash over `lane+seed+knobs_json`, which gained `case_mux_if_emit_prob` at `.17b.1`) + `docs/knowledge/case-mux-if-emit.md` (a 16-answer KM card + a runnable reverify) + `KNOWLEDGE_MAP.md` regenerated. `mdbook build book` clean; `cargo test --test book_examples` **3/3** (the new "Reproducing it" bash block is `book-test: skip` with a reason); `bash knowledge-map/scripts/check_knowledge_map.sh` OK (facts valid, ids unique, map in sync); the card reverify runs CLEAN (seed 1 forced `case_mux_if_emit_prob=1.0` ⇒ 1 `else if (` + iverilog compiles); live re-verification confirmed the example JSON values (seed 42 → `run_id ee39c1e3df8192dd` / `schema_version 1.16` / 80383 bytes). Observed pre-existing drift NOT in scope: `agent-mcp.md`'s `analyze` examples at schema `1.11` (flagged for a dedicated pass). DOCS-ONLY ⇒ DUT byte-identical. Lane returns to a no-frontier boundary. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.17b.2b` | **Repo-owned downstream gate** (`src/bin/tool_matrix.rs` only — `CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO` + the `--case-mux-if-gate` flag + `ScenarioSet::CaseMuxIfSweep` + `build_case_mux_if_sweep_scenarios`/`case_mux_if_focus_config` + **METRIC-KEYED** `ModuleReport.emitted_case_mux_if` [`= prepared.metrics.num_emitted_case_mux_if_chains > 0`, no new text token] + `CoverageSummary.saw_case_mux_if_emit` + merge + `MatrixReport.case_mux_if_gate` + run-plan units/fail-on-gap + select/build dispatch + mutual-exclusion count/msg + summarize-coverage block + the early-return gap arm + the three exhaustive match arms + `scenario_set_slug "case-mux-if-sweep"` + `artifact_kind_slug` + `test_cli` default + 5 cargo-portable proofs + 8 fixtures; templated 1:1 on `--mux-if-gate`. Focus config diverges in ONE way: `comb_mux_prob = 0.0` + `case_mux_prob = 0.9` because `comb_mux` rolls before `case_mux` in `cone.rs` and would otherwise starve the `case`-mux roll; no `comb_mux_encoding_prob` steering since a `CaseMux` selector is a dynamic cone by construction). `cargo check --all-targets` clean; `cargo fmt --all --check` clean; `cargo clippy --all-targets -- -D warnings` clean (one `doc_lazy_continuation` fixed — a wrapped doc line began with `+`); `cargo test --bin tool_matrix` **94 passed** / 1 ignored (89 + 5 new gate proofs); `cargo test --test snapshots` **6/6 byte-identical** (default-off). **Banked clean** `./target/release/tool_matrix --case-mux-if-gate --yosys-mode both --iverilog-compile --out anvil-case-mux-if-gate-r1`: 3 scenarios / 12 modules / **12 emitting a chain / 83 chains**, `coverage_gaps = []`, `saw_case_mux_if_emit = true`, `case_mux_if_gate = true`, Verilator **12/0** + Yosys without-abc **12/0** + Yosys with-abc **12/0** + Icarus compile **12/0**, exit 0. Spot-checked emitted SV: `always_comb begin if (slice_0 == 1'd0) … else if (slice_0 == 1'd1) … end` — exactly the designed priority chain. Default-off / DUT byte-identical. Frontier → `.17b.3`. | `done` |
| `2026-06-23` | `STRUCTURED-EMISSION-EXPANSION.17b.2a` | **Metric + introspection schema bump** (`src/metrics.rs` `num_emitted_case_mux_if_chains` field + `compute()` assignment + the `metrics_count_emitted_case_mux_if_chains` lib proof; `src/introspect/mod.rs` `SCHEMA_VERSION` `"1.15"→"1.16"` + the const doc-comment + 3 assertions; `src/mcp/mod.rs` 8 assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` "today both are early" + "This document defines" + §8 checklist + a new `1.15→1.16` changelog entry; README ×2 [`--introspect` envelope + `analyze` schema] + USER_GUIDE ×1 [`--sv-version` row] + `CODEBASE_ANALYSIS.md` [envelope `schema_version` + a `1.15→1.16` bump-list entry] bumped; historical `num_emitted_mux_if_blocks @ 1.15` landing attributions intact; book example JSONs deferred to `.17b.3`). `cargo check --all-targets` clean; `cargo fmt --all --check` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib` **626 passed** / 2 ignored (625 + 1 new metric proof; all introspect + mcp `schema_version` assertions green at `"1.16"`); `cargo test --test snapshots` **6/6 byte-identical** (default-off — the metric is a post-hoc RTL-invisible count). **Live `--introspect`**: default (seed 42) ⇒ `schema_version "1.16"` + `module_metrics.num_emitted_case_mux_if_chains 0`; forced (seed 2, `--flop-prob 0 --case-mux-prob 0.9 --case-mux-if-emit-prob 1.0`) ⇒ `"1.16"` + `53`. Default-off / DUT byte-identical. Pre-split `.17b.2` → `.17b.2a` (this) + `.17b.2b` (gate); frontier → `.17b.2b`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.17b.1` | **Live emitter change** (new `src/ir/case_mux_if_emit.rs` + `src/ir/mod.rs` registration + `Module.case_mux_if_gates: BTreeSet<NodeId>` in `src/ir/types.rs` + `Config::case_mux_if_emit_prob` knob/default/validate-probs-list/Overrides/apply in `src/config.rs` + `--case-mux-if-emit-prob` flag + overlay wiring in `src/main.rs` + two guarded `gen/mod.rs` rolls after `mux_if` [single + design] + the `src/emit/sv.rs` structured-case body branch [`GateOp::CaseMux` arm branches on `case_mux_if_gates.contains(&(idx as NodeId))` → `if`/`else if` chain vs `case`; the shared `default`/`endcase` tail gains the same `!contains(...)` guard]; `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated). Implemented exactly per `.17a` (no deviations). `cargo check --all-targets` clean (4.67s); `cargo fmt --all --check` clean (after rustfmt sorted the new `ir/mod.rs` decl alphabetically); `cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib` **625 passed** / 2 ignored (616 + 9 new `case_mux_if_emit` proofs incl. `constant_selector_case_mux_is_excluded` + the end-to-end emit proof; umbrella DUT-byte-identical proofs green); `cargo test --bin tool_matrix` **89 passed** / 1 ignored (unaffected — the new `Config` field defaults `0.0`); `cargo test --test snapshots` **6/6 byte-identical** (default-off — the `0.0` path never calls the pass). **Forced `case_mux_if_emit_prob=1.0` sweep** (`scratchpad/probe8/`, comb-only `--case-mux-prob 0.9`, 8 seeds): every dynamic `CaseMux` projects to an `if`/`else if` priority chain (seed 2: 7 `CaseMux` → 7 chains / 14 `else if` / **0 residual `case`**; seed 7 has no `CaseMux`). Seed 2: Verilator `--lint-only -Wall` warning count **ON == OFF (Δ=0)** across **1800-2012/2017/2023** (the 3 pre-existing warnings identical ON/OFF — the projection adds none, incl. for exhaustive selectors whose trailing `else` mirrors the `case` `default`); Yosys `synth -noabc` and `abc -fast; opt -fast; check` both **0 warnings/errors**; `iverilog -g2012` compiles (rc=0). **Generated-RTL ON-vs-OFF sim-equiv** (seed 2, both modules in one tb with the OFF module renamed `mod_ref`): `iverilog`+`vvp` prove the ON module **bit-equal to OFF across 20000 random vectors** on all 3 outputs (`GEN-RTL SIM-EQUIV OK`). The standalone construct probe (`.16`) already proved the chain **=== the parallel `case`** over 20000 vectors + an exhaustive selector sweep. `dump-config` surfaces `case_mux_if_emit_prob`. Default-off / DUT byte-identical. Frontier → `.17b.2`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.17a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` "CaseMux if/else if priority-chain surface — impl design-detail — `.17a`" entry + the `.17`/`.17a`/`.17b` tree registration + the `.16`→`.17a`→`.17b.1` frontier move; no `src/` touched). Grounded in a fresh read of `src/ir/mux_if_emit.rs` (the whole annotation-pass template), `src/emit/sv.rs` (`render_static_structured_gate` `:2069`–`:2110` — the `CaseMux` static-collapse test is `constant_value(operands[0]).is_some()` `:2077`–`:2086`; the structured-case `always_comb` loop `:667`–`:753` — the static-collapse `continue` `:685`, the `CaseMux` arm `:690`–`:702`, the `default`/`endcase` tail `:747`–`:749`), `src/gen/mod.rs` (the seven-pass `soft_union→…→mux_if` guarded roll chain `:89`–`:160` single / `:323`–`:409` design), `src/config.rs` (the `mux_if_emit_prob` touch points `:118`/`:1032`/`:1281`/`:1664`/`:1893`/`:2018`), `src/main.rs` (the clap flag `:551` + overlay `:1171`), `src/ir/types.rs` (`mux_if_gates` `:537`, `GateOp::CaseMux` `:2341`). Resolved all seven impl points (the **dynamic-selector** `CaseMux` candidate predicate — `operands[0]` not a `Node::Constant`, the inverse of the static-collapse test — excluding `CasezMux` + sibling marks; `Module.case_mux_if_gates: BTreeSet<NodeId>`; the **in-place** `always_comb` body branch `case…endcase`→`if…else if` reusing the same operand refs + `W'h0` default, **no `__cv` passthrough** since a `CaseMux` is already an `always_comb` var; run `annotate_case_mux_if_gates` last; the `case_mux_if_emit_prob` knob + flag; the `num_emitted_case_mux_if_chains` metric schema `1.15→1.16`, exact because static selectors are excluded; the **metric-keyed** `--case-mux-if-gate`/`saw_case_mux_if_emit` gate + `case_mux_prob`-biased focus config; the byte-identical/RNG argument) + the `.17b` proof plan + the pre-split `.17b.1`/`.17b.2`/`.17b.3` + rejected alternatives. `bash scripts/check_doctrines.sh` ✅ (4 doctrines); `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (no card change — `0028` already carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected (`cargo test --lib` 616 + `--bin tool_matrix` 89 + snapshots 6/6 per the `.15b.2` bank still hold). DUT byte-identical. Frontier → `.17b.1`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.16` | **Design/decision leaf, no source change.** Decision `0028` (`docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md`, with `answers:` front-matter) + `INDEX.md` row + `KNOWLEDGE_MAP.md` regenerated in sync + tree split (`.16` done + `.17` impl pending, pre-split `.17a`/`.17b`; frontier → `.17`) + the stale parent `.15`/`.15b` flipped `active`→`done` + ROADMAP owner-directed-lane #2 + `docs/TASK_TREE.md` row. **Fresh empirical tool-acceptance + simulation-equivalence probe** (this session, `scratchpad/probe8/`): the **procedural `always_comb` `if`/`else if` priority chain** projection of a `CaseMux` (selector width 3, 5 arms + `default`, 4-bit data) accepted **warning-clean** by **Verilator 5.046 `-Wall --lint-only`** under `--language 1800-2012`, `1800-2017`, **and** `1800-2023`, by **Yosys 0.64 both modes** (`synth -noabc` → 32 cells [20 `$_MUX_` / 3 `$_NOT_` / 9 `$_OR_`], no warnings; and `synth -noabc; abc -fast; opt -fast; check` — no warnings/errors), and by **Icarus `iverilog -g2012`** (compile rc=0), and **`iverilog`+`vvp` prove the chain bit-equal to the parallel `case (sel) … default` form** over **20000 random vectors + an exhaustive 8-value selector sweep** (`EQUIV OK`). `bash scripts/check_doctrines.sh` ✅ (4 doctrines); `bash scripts/check_memory_architecture.sh` ✅ (`0028` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (decision `0028` carries `answers:` — folded into the map); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected (`cargo test --lib` 616 + `--bin tool_matrix` 89 + snapshots 6/6 per the `.15b.2` bank still hold). DUT byte-identical. Frontier → `.17`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.15b.1` | **Live emitter change** (new `src/ir/mux_if_emit.rs` + `src/ir/mod.rs` registration + `Module.mux_if_gates: BTreeSet<NodeId>` in `src/ir/types.rs` + `Config::mux_if_emit_prob` knob/default/validate-probs-list/Overrides/apply in `src/config.rs` + `--mux-if-emit-prob` flag + overlay wiring in `src/main.rs` + two guarded `gen/mod.rs` rolls after `cone_function` [single + design] + the `src/emit/sv.rs` procedural-block section + the gate-assign-loop `<name>__cv` passthrough; `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated). `cargo check --all-targets` clean; `cargo fmt --all --check` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib` **615 passed** / 2 ignored (605 + 10 new `mux_if_emit` proofs incl. the end-to-end emit proof; umbrella DUT-byte-identical proofs green); `cargo test --test snapshots` **6/6 byte-identical** (default-off — the `0.0` path never calls the pass). **Forced `mux_if_emit_prob=1.0` sweep** `anvil-muxif-genproof.*` (seeds 1/2/3/7/11): every plain `Mux` (121/143/132/144/195) projects to a `__cv` `always_comb if/else` block (ON `__cv` count == OFF mux count exactly); Verilator `--lint-only -Wall` warning count **ON == OFF (Δ=0)** on all five (the pre-existing `UNUSEDSIGNAL`/etc warnings are identical ON/OFF — the projection adds none); Yosys `synth -noabc` and `abc -fast; opt -fast; check` both **0 warnings/errors**; `iverilog -g2012` compiles (rc=0). Comb-only **ON-vs-OFF sim-equiv** (seed 3, `--flop-prob 0 --comb-mux-prob 0.9`, 128 muxes): `iverilog`+`vvp` prove the ON module **bit-equal to OFF across 20000 random vectors** on all 3 outputs (`GEN-RTL SIM-EQUIV OK`). The standalone construct probe this session already proved `if/else === (sel)?(a):(b)` over 20000 vectors. `dump-config` surfaces `mux_if_emit_prob`. Default-off / DUT byte-identical. Frontier → `.15b.2`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.15a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` "Procedural if/else mux surface — impl design-detail — `.15a`" entry + the `.15`/`.15a`/`.15b` tree registration + the `.15a`→`.15b.1` frontier move; no `src/` touched). Grounded in a fresh read of `src/ir/task_emit.rs` (`gate_qualifies` + `annotate_task_emit_gates` — the collect-then-roll template), `src/emit/sv.rs` (`node_ref` `:1242` used in the `CaseMux` `always_comb` block `:644`/`:648`; the task decl/call section `:444-455`; the gate-assign-loop projection passthroughs `:566-605` incl. `task_emit` `:578`; the `CaseMux`/`CasezMux`/`ForFold` procedural-block loop `:620-641`), `src/gen/mod.rs` (the `soft_union → function_emit → generate_loop → task_emit → multi_output_task → cone_function` roll chain `:91-150` single + `:330-383` design), `src/config.rs` (`default_task_emit_prob`/`default_cone_function_emit_prob`/`default_multi_output_task_emit_prob` `:106-114`; the knob defs `:962-1011`), `src/ir/types.rs` (the `*_gates`/`*_groups` carriers `:417-466`). Resolved all seven impl points (candidate predicate excluding the six sibling marks since the pass runs last; `Module.mux_if_gates: BTreeSet<NodeId>`; the emitter `always_comb if/else` `<name>__cv` block + the gate-assign-loop passthrough; run `annotate_mux_if_gates` last ⇒ no other pass changes; `mux_if_emit_prob` knob + flag; `num_emitted_mux_if_blocks` metric schema `1.14→1.15`; `--mux-if-gate`/`saw_mux_if_emit` + Mux-biased calibration; the byte-identical/RNG argument) + the `.15b` proof plan + the pre-split `.15b.1`/`.15b.2`/`.15b.3` + rejected alternatives. `bash scripts/check_doctrines.sh` ✅ (4 doctrines); `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (no card change — `0027` already carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected (`cargo check --all-targets` clean at session start; `cargo test --lib` 605 + snapshots 6/6 per the `.13b` bank still hold). DUT byte-identical. Frontier → `.15b.1`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.14` | **Design/decision leaf, no source change.** Decision `0027` (`docs/decisions/0027-structured-emission-seventh-surface-procedural-if-else.md`) + `INDEX.md` row + tree split (`.14` done + `.15` impl pending, pre-split `.15a`/`.15b`; frontier → `.15`) + ROADMAP owner-directed-lane #2 + `docs/TASK_TREE.md` row. **Fresh empirical tool-acceptance + simulation-equivalence probe** (this session, `anvil-ifelse-probe.*`): the **procedural `always_comb` `if`/`else`** projection of a 2:1 `Mux` into a `<wire>__cv` output var (`if (sel) cv = a; else cv = b;` + passthrough `assign`) accepted **warning-clean** by **Verilator 5.046 `-Wall --lint-only`** under `--language 1800-2012`, `1800-2017`, **and** `1800-2023`, by **Yosys 0.64 both modes** (`synth -noabc` and `synth -noabc; abc -fast; opt -fast; check` — an explicit `grep -iE warning\|error` scan returned **NO warnings/errors**), and by **Icarus `iverilog -g2012`**, and **`iverilog`+`vvp` prove the `if`/`else` block bit-equal to the inline `(sel)?(a):(b)` ternary** over **20000 random vectors** (`SIM-EQUIV OK`). `bash scripts/check_doctrines.sh` ✅ (4 doctrines); `bash scripts/check_memory_architecture.sh` ✅ (`0027` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (decision `0027` carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected (`cargo check --all-targets` was clean at session start; `cargo test --lib` 605 + snapshots 6/6 per the `.13b` bank still hold). DUT byte-identical. Frontier → `.15`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.13c` | **User-facing docs closeout (docs-only / DUT byte-identical)** (`book/src/structured-emission.md` sixth-surface intro + new `### Wider groups (k > 2)` subsection [real seed-22 k=3 task] + "What gets wrapped"/"How anvil proves it" generalized pair → group; `book/src/knobs.md` + `USER_GUIDE.md` + README `multi_output_task_emit_prob` knob entries; KM card `docs/knowledge/multi-output-task-emit.md` [title + 4 new answers + evidence + body pair → k>=2 + bank path]; `KNOWLEDGE_MAP.md` regenerated). `mdbook build book` OK; `bash knowledge-map/scripts/gen_knowledge_map.sh` (**64 facts / 593 keys**, was 64 / 589) + `check_knowledge_map.sh` OK; `bash scripts/check_memory_architecture.sh` OK; `cargo test --test book_examples` **3/3 passed** (73.76s; no new bash block — the k=3 example is a `systemverilog` fragment, byte-identical book-runnable contract preserved). No `src/` touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected. The k=3 fragment is a faithful transcription of `anvil --seed 22` (forced `multi_output_task_emit_prob=1.0`) and the ON form is downstream-clean (Verilator `-Wall` Δ=0 vs OFF + iverilog sim-equiv 20000 vectors, per `.13b`). Closes `.13c` / `.13` — the first deepening of the sixth surface delivered end-to-end; lane returns to no current frontier. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.13b` | **Live emitter-surface widening** (`src/ir/multi_output_task_emit.rs` only: `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8` + `connected_co_support` / `independent_of_all` helpers + the greedy partner loop replacing "find-first-and-break" + 5 new k>2 lib proofs + doc-comment refresh; `CODEBASE_ANALYSIS.md` pass description brought current pair → k>=2; `DEVELOPMENT_NOTES.md` impl-time note). **No emitter / config / metric / schema / knob change.** `cargo fmt --all --check` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib` **605 passed** / 2 ignored (600 + 5 new k>2 proofs: `prob_one_groups_a_co_supported_triple`, `group_extends_only_to_connected_co_support`, `group_excludes_fan_in_dependent_member_when_widening`, `group_respects_the_member_cap`, `grouped_triple_emits_three_output_task`; the 10 existing pair proofs + introspect `schema_version` 1.14 + `umbrella` DUT-byte-identical still green); `cargo test --test snapshots` **6/6 byte-identical** (default-off — the `0.0` path never calls the pass). **Gate re-bank** `anvil-mo-k3-gate-r1` (`--multi-output-task-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / **6 emitting a multi-output task** / `coverage_gaps = []` / `saw_multi_output_task_emit = true` / Verilator `12/0` / Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile `12/0`; a **k=3 group** (output formal `o2`) present among the emitted modules. **Forced `multi_output_task_emit_prob=1.0` comb-only sweep** (`terminal_reuse_prob=0.6`, `max_depth=2`, `min_outputs=2`): seed 22 emits a genuine **k=3** task `shr_0__mt(o0,o1,o2, a0,a1,a2)` co-emitting `shr_0`/`mux_0`/`mux_1` over the deduplicated inputs `i_4`/`slice_0`/`concat_0`; Verilator `-Wall` (1800-2012) **0 real warnings ON and OFF (Δ=0)** — the lone line is the filename≠module `DECLFILENAME` harness artifact, identical both ways — and `iverilog`+`vvp` prove the k=3 task **bit-equal to the inline OFF reference over 20000 random vectors** (`SIM-EQUIV OK`). Frontier → `.13c`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.13a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` design-detail entry + the `.13`/`.13a`/`.13b`/`.13c` tree registration + the `.13a`→`.13b` frontier move; no `src/` touched). Grounded in a fresh read of `src/ir/multi_output_task_emit.rs` (`annotate_multi_output_task_groups` / `admissible` / `sibling_marked` / `nonconst_operands` / `shares_nonconst_operand` / `in_fanin`), `src/emit/sv.rs` (`multi_output_task_params` ~`1843` / `render_multi_output_task_decl` ~`1867` / `render_multi_output_task_call` ~`1914` — **verified k-agnostic**: all three iterate `members` of arbitrary length + the per-gate passthrough ~`583`), `src/gen/mod.rs` (the two `multi_output_task_emit_prob > 0.0`-guarded call sites ~`133`/`364`), `src/config.rs` (`default_multi_output_task_emit_prob` = `0.0`). Resolved all points: the widening locus is `annotate_multi_output_task_groups` only (no emitter/knob/metric/schema change); the greedy group-extension keeping the per-leader inline roll; connected co-support (shares a non-constant operand with at least one current member); generalized mutual fan-in independence with all current members (inductively maintained ⇒ cycle-free at any `k`); `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`; the byte-identical/RNG argument (default `0.0` ⇒ pass not called; `prob=1.0` `gen_bool(1.0)` short-circuits ⇒ zero draws) + the `.13b` proof plan + rejected alternatives. Pre-split `.13` → `.13b` (impl) + `.13c` (docs); frontier → `.13b`. `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (no card change — `0025` already carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test` unaffected (`cargo check --all-targets` was clean at session start; `cargo test --lib` 600 + snapshots 6/6 per the `.12b.3` bank still hold). | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.12b.3` | **User-facing docs closeout (docs-only / DUT byte-identical)** (`book/src/structured-emission.md` sixth-surface section + intro; `book/src/knobs.md` + `USER_GUIDE.md` + README `multi_output_task_emit_prob` knob entries; new KM card `docs/knowledge/multi-output-task-emit.md`; the deferred `book/src/{api-tools,agent-mcp,api-introspection,api-reference}.md` example-JSON `schema_version` `1.13 → 1.14` refresh; `KNOWLEDGE_MAP.md` regenerated). `mdbook build book` OK; `bash knowledge-map/scripts/gen_knowledge_map.sh` (62 facts / 565 keys) + `check_knowledge_map.sh` OK; `bash scripts/check_memory_architecture.sh` OK; `cargo test --test book_examples` **3/3 passed** (the new repro block carries the `<!-- book-test: skip -->` sentinel — byte-identical book-runnable contract preserved). The book seed-3 before/after is byte-verified against `anvil --seed 3` output and the ON form is downstream-clean (Verilator `-Wall` 2012/2017/2023 rc=0 + both Yosys rc=0 + Icarus rc=0). No `src/` touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected. Closes `.12b.3` / `.12b` / `.12` — the sixth structured surface delivered end-to-end; lane returns to no current frontier. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.12b.2b` | **Repo-owned `tool_matrix` gate** (`src/bin/tool_matrix.rs`: `--multi-output-task-gate` + `ScenarioSet::MultiOutputTaskSweep` + `build_multi_output_task_sweep_scenarios`/`multi_output_task_focus_config` + `ModuleReport.emitted_multi_output_task` (`__mt(` detection) + `CoverageSummary.saw_multi_output_task_emit` + `MatrixReport.multi_output_task_gate` + the merge/early-return-gap/units-floor/mutual-exclusion + 5 proofs + 8 ModuleReport + 1 Cli fixture updates + the `test_cli`/`MatrixReport`-fixture defaults; README + USER_GUIDE + CODEBASE_ANALYSIS gate entries). `cargo check --all-targets` clean; `cargo clippy --bin tool_matrix -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --bin tool_matrix` **84 passed** / 1 ignored (79 + 5 new gate proofs); `cargo test --test snapshots` **6/6 byte-identical** (harness-only). **Banked clean** `anvil-multi-output-task-gate-r1` (`--multi-output-task-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / **6 emitting a multi-output task** / `coverage_gaps = []` / `saw_multi_output_task_emit = true` / Verilator `12/0` / Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile `12/0`. Frontier → `.12b.3`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.12b.2a` | **Metric + schema bump** (`src/metrics.rs` `num_emitted_multi_output_tasks` field + `compute()` + lib proof `metrics_count_emitted_multi_output_tasks`; `src/introspect/mod.rs` `SCHEMA_VERSION` `1.13→1.14` + doc comment + 3 assertions; `src/mcp/mod.rs` 8 assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` new `1.13→1.14` changelog + defines/early-example/checklist; README `--introspect`+`analyze` current refs; USER_GUIDE `--sv-version --introspect` row; `CODEBASE_ANALYSIS.md` envelope line brought current from a drifted "1.12" → "1.14" + the `1.12→1.13`/`1.13→1.14` list entries). `cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **600 passed** / 2 ignored (599 + the new metric proof; all `schema_version` assertions green at `1.14`); `cargo test --test snapshots` **6/6 byte-identical** (default-off). End-to-end `--introspect`: default (seed 42) ⇒ `schema_version "1.14"` + `introspection.module_metrics.num_emitted_multi_output_tasks 0`; forced `multi_output_task_emit_prob=1.0` (seed 42) ⇒ `"1.14"` + `1`. Historical "landed at schema X" attributions left intact (`num_mealy_fsm_modules` @ 1.13). The book/src example JSON refresh is deferred to `.12b.3` (the Mealy `.2b.2a`/`.2b.3` precedent). Frontier → `.12b.2b`. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.12b.1` | **Live emitter change** (`src/config.rs` `multi_output_task_emit_prob` knob + default + `0.0..=1.0` validation + dump-config; `src/main.rs` `--multi-output-task-emit-prob` clap flag + overlay struct + apply; `src/ir/types.rs` `Module.multi_output_task_groups: BTreeMap<NodeId,Vec<NodeId>>`; new `src/ir/multi_output_task_emit.rs` `annotate_multi_output_task_groups` (one-roll-per-leader pairing on a shared non-constant operand + the `in_fanin` bounded backward DFS) + `src/ir/mod.rs` registration; `src/gen/mod.rs` two call-site rolls after `task_emit`, before `cone_function` (single + design); `src/ir/cone_function_emit.rs` `sibling_marked` extended to exclude multi-output members; `src/emit/sv.rs` `mo_task_member` set + the multi-output task decl/call section (`render_multi_output_task_decl`/`render_multi_output_task_call`/`multi_output_task_params`, body via the reused `render_cone_gate_expr` with an empty interior_set) + the per-gate passthrough; `DEVELOPMENT_NOTES.md` + `CODEBASE_ANALYSIS.md` updated). `cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **599 passed** / 2 ignored (incl. 10 new `multi_output_task_emit` proofs; introspect `schema_version` 1.13 + `umbrella` DUT-byte-identical still green); `cargo test --test snapshots` **6/6 byte-identical** (default-off). **Forced `multi_output_task_emit_prob=1.0` downstream sweep** (`anvil-mo-sweep/`, comb-only `terminal_reuse_prob=0.6` `max_depth=2` `min_outputs=2`, seeds 1/7/42/100): `__mt(` emitted on all four (2–6 tasks each), Verilator `--lint-only` `-Wall` **delta=0 vs OFF** across **1800-2012/2017/2023**, Yosys without-abc + with-abc + Icarus `iverilog -g2012` clean; the seed-7 module is **exhaustively sim-equivalent** to the inline OFF reference over all 128 input values (`GEN-RTL SIM-EQUIV OK`); seed-100's lone `-Wall` warning is a pre-existing `UNUSEDSIGNAL` on an unrelated `concat_0` wire (identical ON/OFF). No metric / no schema bump (the metric + schema `1.13 → 1.14` land at `.12b.2`; the knob rides the version — the `.10b.1`/`.6b.1` precedent). | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.12a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` design-detail entry + the `.12a`→`.12b` frontier move; no `src/` touched). Grounded in a fresh read of `src/ir/task_emit.rs` (`gate_qualifies`), `src/ir/cone_function_emit.rs` (`admissible`/`sibling_marked`/`compute_use_counts`), `src/emit/sv.rs` (`render_gate_task_decl`/`render_gate_task_call` + `cone_function_params`/`cone_operand_ref`/`render_cone_gate_expr` ~`1490`–`1600` + the per-gate assign loop ~`468`–`560` + `node_ref` ~`1189`), `src/gen/mod.rs` (the `soft_union→function_emit→generate_loop→task_emit→cone_function` roll chain ~`93`–`135` + the design mirror ~`306`–`353`), `src/config.rs` (the `*_emit_prob` defaults/validation/`Option<f64>` CLI overlay), `src/ir/types.rs` (`Module.intern_gate` operand-topological invariant confirmed: `node_id = nodes.len()` then `push` ⇒ operands < gate id). Resolved all seven points (replicate the predicate; `multi_output_task_groups: BTreeMap<NodeId,Vec<NodeId>>`; one-roll-per-leader pairing on a shared non-constant operand; the `in_fanin` bounded backward DFS soundness check; dedup-formal rendering reusing `render_cone_gate_expr` with an empty `interior_set` + `__mt`/`__mtv` naming + one always_comb per group + per-member passthrough; run after `task_emit` before `cone_function` + extend `sibling_marked`; the knob/flag/metric-schema-`1.13→1.14`/gate + gate-shape calibration) + recorded the `.12b` impl shape (pre-split `.12b.1`/`.12b.2`/`.12b.3`). `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` (61 facts / 551 keys) + `check_knowledge_map.sh` ✅ (no card change — `0025` already carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test` unaffected. | `done` |
| `2026-06-22` | `STRUCTURED-EMISSION-EXPANSION.11` | **Design/decision leaf, no source change.** Decision `0025` (`docs/decisions/0025-structured-emission-sixth-surface-multi-output-task.md`) + `INDEX.md` row + tree split (`.11` done + `.12` impl pending, pre-split `.12a`/`.12b`; frontier → `.12`). **Fresh empirical tool-acceptance + simulation-equivalence probe** (this session, `anvil-se-motask-probe/`): a **2-output combinational `task automatic`** with a deduplicated input list (one formal shared by both outputs), called once from `always_comb`, accepted with **zero `%Warning`** by **Verilator 5.046 `-Wall --lint-only`** under `--language 1800-2012`, `1800-2017`, **and** `1800-2023` (the lone transient warning was a `DECLFILENAME` filename≠module-name probe artifact, gone once the file matched the module name), **Yosys 0.64 both modes** (`synth -noabc` and `abc -fast; opt -fast; check`), and **Icarus `iverilog -g2012`**, and **`iverilog`+`vvp` prove it bit-equal to the inline two `assign`s** over 5000 random vectors (`SIM-EQUIV OK`). `bash scripts/check_memory_architecture.sh` ✅ (`0025` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (decision `0025` carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected (`cargo check --all-targets` was clean at session start; `cargo test --lib` 589 + snapshots 6/6 per the prior bank still hold). | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.10b.3` | **User-facing docs closeout (docs-only / DUT byte-identical)** (`book/src/structured-emission.md` fifth-surface section + intro; `book/src/knobs.md` + `USER_GUIDE.md` + README `cone_function_emit_prob` knob entries; new KM card `docs/knowledge/multi-gate-cone-function-emit.md`; `KNOWLEDGE_MAP.md` regenerated). `mdbook build book` OK; `bash knowledge-map/scripts/gen_knowledge_map.sh` (44 facts / 364 keys) + `check_knowledge_map.sh` OK; `bash scripts/check_memory_architecture.sh` OK; `cargo test --test book_examples` **3/3 passed** (75s; the new repro block carries the `<!-- book-test: skip -->` sentinel — byte-identical book-runnable contract preserved). The book seed-4 before/after is byte-verified against `anvil --seed 4` output and the ON form is downstream-clean (Verilator `-Wall` rc=0 + both Yosys rc=0 + Icarus rc=0). No `src/` touched ⇒ `cargo check/clippy/fmt/test --lib` unaffected. Closes `.10b.3` / `.10b` / `.10` — the fifth structured surface delivered end-to-end; lane returns to no current frontier. | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.10b.2` | **Metric + repo-owned gate** (`src/metrics.rs` `num_emitted_cone_functions` field + `compute()` + lib proof `metrics_count_emitted_cone_functions`; `src/introspect/mod.rs` `SCHEMA_VERSION` `1.10→1.11` + doc comment + 2 assertions; `src/mcp/mod.rs` 7 assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` new `1.10→1.11` changelog + current refs + checklist; README/USER_GUIDE current introspect-schema refs + 5 `book/src/agent-mcp.md` example JSONs + `CODEBASE_ANALYSIS.md` envelope/changelog; `src/bin/tool_matrix.rs` `--cone-function-gate` + `ScenarioSet::ConeFunctionSweep` + `build_cone_function_sweep_scenarios`/`cone_function_focus_config` + `ModuleReport.emitted_cone_function` + `saw_cone_function_emit` + `MatrixReport.cone_function_gate` + early-return gap arm + 5 proofs + 6 fixtures + `test_cli` default + README/USER_GUIDE/CODEBASE gate entries; `DEVELOPMENT_NOTES.md` updated). `cargo check --lib --bin tool_matrix` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **502 passed** / 2 ignored (501 + the new metric proof; all `schema_version` assertions green at `1.11`); `cargo test --bin tool_matrix` **73 passed** / 1 ignored (68 + 5 new cone-function gate proofs); `cargo test --test snapshots` **6/6 byte-identical** (default-off). End-to-end `--introspect`: default (seed 42) ⇒ `schema_version "1.11"` + `num_emitted_cone_functions 0`; forced `cone_function_emit_prob=1.0` (seed 42) ⇒ `1.11` + `14`. **Banked clean** `anvil-cone-function-gate-r1` (`--cone-function-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / **12 emitting a cone function** / **148 cone functions** / `coverage_gaps=[]` / `12/0` Verilator + `12/0` Yosys without-abc + `12/0` Yosys with-abc + `12/0` Icarus compile; `saw_cone_function_emit=true`. `mdbook build book` OK; `check_memory_architecture` + `check_knowledge_map` OK. Default-off / DUT byte-identical. Frontier → `.10b.3`. | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.10b.1` | **Live emitter change** (`src/config.rs` `cone_function_emit_prob` knob + default + `0.0..=1.0` validation + dump-config; `src/ir/types.rs` `Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>>`; new `src/ir/cone_function_emit.rs` `annotate_cone_function_gates` (use-count + single-use post-order cone-walk + greedy node-order selection + interior reservation) + `src/ir/mod.rs` registration; `src/gen/mod.rs` two call-site rolls after task_emit (single + design); `src/emit/sv.rs` `cone_interior` set + net-decl + gate-assign interior-suppression + cone-decl section + root call + the four `render_cone_*` / `cone_function_params` / `cone_operand_ref` helpers; `DEVELOPMENT_NOTES.md` + `CODEBASE_ANALYSIS.md` updated). `cargo check --lib` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **501 passed** / 2 ignored (incl. 8 new `cone_function_emit` proofs: `prob_one_marks_a_cone_with_its_interior`, `prob_zero_marks_nothing_byte_identical`, `a_zero_interior_root_is_not_marked`, `a_multi_use_interior_gate_is_not_absorbed`, `a_sibling_marked_gate_is_excluded`, `param_env_module_is_skipped`, `marking_leaves_identity_and_node_count_untouched`, `marked_cone_emits_multi_statement_function_unmarked_is_inline`; the umbrella DUT-byte-identical proofs still green); `cargo test --test snapshots` **6/6 byte-identical** (default-off). **Forced `cone_function_emit_prob=1.0` downstream sweep** (`anvil-cf-sweep/`, 8 seeds 1/2/7/12/42/100/2024/9999): **18 cone functions emitted**, Verilator `--lint-only` `-Wall` **delta = 0 vs OFF** on every seed (seed 2024's lone warning is pre-existing, identical ON/OFF), Yosys without-abc + with-abc **0 warn/err**, Icarus `iverilog -g2012` **0 lines** — all clean; sample (seed 1) `xor_0__cf(a0)` with a function-local `shl_0 = a0 << 2'h2;`, return `a0 ^ shl_0 ^ 8'h38` (constant folded inline), call `assign xor_0 = xor_0__cf(i_2);`, the interior `shl_0` wire + assign suppressed. No metric / no schema bump (the metric + schema `1.10 → 1.11` land at `.10b.2`; the knob rides the version — the `.6b.1`/`.4b.1` precedent). | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.10a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` design-detail entry + the `.10a`→`.10b` frontier move; no `src/` touched). Grounded in a fresh read of `src/ir/function_emit.rs` (`gate_qualifies` + `annotate_function_emit_gates`), `src/introspect/analyze.rs` (`build_cone` ~`729` + `visit` ~`769` — the post-order fan-in walk + the support-leaf boundary classification), `src/emit/sv.rs` (`render_gate_function_decl`/`_body`/`_call` ~`1293`–`1399` + the function-decl section ~`371` + the gate-assign inline-suppression ~`440`–`500`), `src/gen/mod.rs` (the `soft_union → function_emit → generate_loop → task_emit` roll chain ~`91`–`125` + the design mirror ~`293`–`327`), `src/config.rs` (the `*_emit_prob` knob defaults/validation/`dump-config`). Resolved all five open questions (separate `cone_function_emit_prob` knob; walk-roots-roll-per-cone selection with interior reservation; single-use-within-cone admission with structural leaves/`Slice`/structured/sibling-marked as boundary params + `Constant` folded inline; post-order topo body with module-wire-name locals + ascending-NodeId params; run last + `Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>>` + emitter suppression; `num_emitted_cone_functions` schema `1.10 → 1.11` + `--cone-function-gate`/`saw_cone_function_emit`) + recorded the `.10b` impl shape. `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` (43 facts / 351 keys) + `check_knowledge_map.sh` ✅ (no card change — `0016` already carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt/test` unaffected. | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.9` | **Design/decision leaf, no source change.** Decision `0016` (`docs/decisions/0016-structured-emission-fifth-surface-cone-function.md`) + `INDEX.md` row + tree split (`.9` done + `.10` impl pending, pre-split `.10a`/`.10b`; frontier → `.10a`). **Fresh empirical tool-acceptance probe** (this session, `anvil-se9-probe/`): a multi-gate-cone `function automatic` (function-local `logic` temps + a topo-ordered statement body, params = the cone support leaves) accepted with **zero `%Warning`** by **Verilator 5.046 `-Wall --lint-only`** + **Yosys 0.64 both modes** (`synth -noabc` and `abc -fast; opt -fast; check`) + **Icarus `iverilog -g2012`**, and **iverilog simulation proves it bit-equal to the inline cone `((a&b)\|c)^a`** over 4000 random vectors (`CONE-FN SIM EQUIV OK`); the same probe confirms a **multi-output combinational `task automatic`** is also warning-clean across all tools + sim-equiv over 4000 vectors (`MULTI-TASK SIM EQUIV OK`) — the deferred runner-up (policy-laden co-supported-sink source) — and records **nested/multi-level `generate`** clean across all tools but with no routine by-construction 2D source (factorization collapses `{N{ {M{x}} }}`). `bash scripts/check_memory_architecture.sh` ✅ (`0016` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` (42→43 facts) + `check_knowledge_map.sh` ✅ (decision `0016` carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected (`cargo check --all-targets` was clean at session start, `cargo test --lib` 493 + snapshots 6/6 per the `.8b` bank). | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.8b` | **Live emitter change** (`src/ir/generate_loop.rs` `gate_qualifies` relaxed to `LW >= 1` / `width == N*LW` + module/predicate doc; `src/emit/sv.rs` `generate_loop_gate` defensive re-check mirrored + `render_generate_loop_block` `lw==1` `[gi]` vs `lw>1` `[gi*LW +: LW]` branch + doc; 4 generate_loop test changes; `book/src/structured-emission.md` + `book/src/knobs.md` + `USER_GUIDE.md` + `README.md` + `CODEBASE_ANALYSIS.md` + `docs/knowledge/generate-loop-emit.md` updated). `cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **493 passed** / 2 ignored (incl. `wide_lane_replication_qualifies`, `mismatched_result_width_replication_does_not_qualify`, `marked_wide_lane_gate_emits_part_select_loop`, `marked_one_bit_lane_keeps_index_body_byte_identical`); `cargo test --test snapshots` **6/6 byte-identical** (default-off — the wider-lane branch is reached only when the knob is on). **Forced per-seed ON-vs-OFF wider-lane downstream sweep** (`anvil-gl8b/`, 8 seeds 58/94/97/110/118/126/147/148 each with a wider-lane replication): **9 wider-lane part-selects emitted** (e.g. `[gi*14 +: 14]`, `[gi*16 +: 16]`), Verilator `-Wall` **delta = 0** on every seed, Yosys without-abc + with-abc + Icarus `iverilog -g2012` **rc=0 / 0 warnings**. Existing gate `anvil-generate-loop-gate-8b` (`--generate-loop-gate --yosys-mode both --iverilog-compile`) **regression-clean**: 3 scenarios / 12 modules / `coverage_gaps = []` / `saw_generate_loop_emit = true` / `12/0` Verilator + both Yosys + Icarus. `mdbook build book` clean; `bash knowledge-map/scripts/gen_knowledge_map.sh` (42 facts / 341 keys) + `check_knowledge_map.sh` **OK**; `cargo test --test book_examples` **3/3** (the new fourth-surface repro block skip-sentinelled). Book before/after byte-verified vs the release binary (seed 74: `{2{i_2}}` → the genvar/generate-for + `[gi*2 +: 2]` body, fully `-Wall` clean). No new knob / no new metric / no schema bump. | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.8a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` design-detail entry; no `src/` touched). Grounded in a fresh read of `src/ir/generate_loop.rs` (`gate_qualifies`) + `src/emit/sv.rs` (`generate_loop_gate` ~1512, `render_generate_loop_block` ~1548) and a **corpus-liveness probe** (`anvil-widelane-probe/`: a 300-module comb-only sweep emits 448 `{N{x}}` replications, **20 with a multi-bit lane** — `{2{i_4}}` 7b→14b, `{3{case_mux_0}}` 12b→36b, `{6{i_1}}` 8b→48b, `{4{concat_7}}` 20b→80b — proving the broadened predicate fires on real generation, ~4.5%, not hand-built-only). Resolved every open question (keep `generate_loop_gate -> (lane, N)` + recompute `LW` in the renderer; `LW==1` `[gi]` byte-identical vs `LW>1` `[gi*LW +: LW]` branch; predicate `LW >= 1` / `width == N*LW` with exclusions unchanged; byte-identity contract; downstream proof = deterministic lib emit-test + the existing `--generate-loop-gate`). `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (no card change — `0015` already carries `answers:`). No source touched ⇒ `cargo check/clippy/fmt` unaffected. | `done` |
| `2026-06-17` | `STRUCTURED-EMISSION-EXPANSION.7` | **Design/decision leaf, no source change.** Decision `0015` (`docs/decisions/0015-structured-emission-fourth-surface-wide-lane-generate-loop.md`) + `INDEX.md` row + tree split (`.7` done + `.8` impl pending, pre-split `.8a`/`.8b`). **Fresh empirical tool-acceptance probe** (this session, `anvil-probe-se4/`): a wider-lane `generate for` part-select (`assign y[gi*8 +: 8] = b;` ≡ `{4{b}}`) accepted warning-clean by **Verilator 5.046 `-Wall --lint-only`** (with the `DECLFILENAME` filename-artifact suppressed) + **Yosys 0.64 both modes** (`synth -noabc` and `abc -fast; opt -fast; check`) + **Icarus `iverilog -g2012`**, and **iverilog simulation proves it bit-equal to `{4{b}}`** across sampled inputs (`ALL-MATCH`); the same probe **disqualifies `interface`/`modport`** (Icarus syntax-fails the modport-typed port; both Yosys modes warn `Identifier '\p.data'/'\intf.data' is implicitly declared`) and records nested-generate clean-but-bigger-blast-radius + `generate if` clean-but-dead-branch. `bash scripts/check_memory_architecture.sh` ✅ (`0015` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (decision `0015` carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected (`cargo check --all-targets` was clean at session start). | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.6b.3` | **User-facing closeout, docs-only** (a `## The third surface: a combinational task automatic` section in `book/src/structured-emission.md` + the intro update + the `task_emit_prob` knob entry in `book/src/knobs.md` `### Structured emission` + `USER_GUIDE.md` + README "Current CLI truth" + new KM card `docs/knowledge/combinational-task-emit.md`; no `src/` touched). `mdbook build book` clean (HTML written, no broken-link warnings); `bash knowledge-map/scripts/gen_knowledge_map.sh` (**41 facts / 331 keys**, was 40 / 318) + `bash knowledge-map/scripts/check_knowledge_map.sh` **OK** (facts valid, ids unique, map in sync); `bash scripts/check_memory_architecture.sh` **all invariants hold** (`0014` indexed); `cargo test --test book_examples` **3/3** (`skip_sentinels_have_reasons` + `every_runnable_book_bash_block_succeeds` green — the new repro block correctly skip-sentinelled). Docs-only ⇒ `cargo check/clippy/fmt` unaffected (no source). Byte-verified against the release binary: seed-1 `task_emit_prob` 0.0→1.0 diff = exactly the `shr_0__t` task decl + the `logic shr_0__tv` var + the `always_comb` call + the `assign` rewritten to the passthrough (rest byte-identical); the example lints clean under `verilator --lint-only -Wall` (matching filename) + both Yosys + Icarus. With this leaf `.6b.3`/`.6b`/`.6` all close — the third structured surface is delivered end-to-end; the lane returns to no-active-frontier. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.6b.2b` | **Repo-owned `tool_matrix` gate** (`src/bin/tool_matrix.rs`: `--task-emit-gate` + `ScenarioSet::TaskEmitSweep` + `build_task_emit_sweep_scenarios`/`task_emit_focus_config` + `ModuleReport.emitted_combinational_task` + `saw_combinational_task_emit` + `MatrixReport.task_emit_gate` + merge/early-return-gap + slugs + 5 proofs + 6 fixture updates + the `test_cli` default; README + USER_GUIDE + CODEBASE_ANALYSIS gate entries). `cargo check --bin tool_matrix` clean; `cargo clippy --bin tool_matrix -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --bin tool_matrix` **68 passed** / 1 ignored (incl. 5 new gate proofs); `cargo test --test snapshots` **6/6 byte-identical** (harness-only). Repo-owned bank `anvil-task-emit-gate-r1` (`--task-emit-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / **12 emitting a task** / `coverage_gaps = []` / `saw_combinational_task_emit = true` / Verilator `12/0` / Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile `12/0`; all 12 modules `emitted_combinational_task = true`. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.6b.2a` | **Metric + schema bump** (`src/metrics.rs` `num_emitted_combinational_tasks` field + `compute()` + a lib proof; `src/introspect/mod.rs` `SCHEMA_VERSION` `1.9→1.10` + its doc comment + 2 `schema_version` assertions; `src/mcp/mod.rs` 7 `schema_version` assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` `1.9→1.10` changelog entry + the early-example/defines/checklist lines; README `--introspect`+`analyze` current refs; USER_GUIDE `--sv-version --introspect` row; the 5 `book/src/agent-mcp.md` example JSONs; the `CODEBASE_ANALYSIS.md` envelope line). `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **490 passed** / 2 ignored (the new metric proof + all `schema_version` assertions green at `1.10`); `cargo test --test snapshots` **6/6 byte-identical** (default-off; metric changes no RTL). End-to-end `--introspect`: default ⇒ `schema_version "1.10"` + metric `0`; forced `task_emit_prob=1.0` (seed 42) ⇒ `1.10` + `39`. `mdbook build book` OK. MINOR is an integer ⇒ `1.9 → 1.10` (ten), not a decimal (recorded in the doc comment + changelog). Historical "landed at schema X" attributions left intact (`num_emitted_generate_loops` @ 1.9; `num_emitted_combinational_functions` @ 1.8; sv-version @ 1.2; the schema-doc `1.8→1.9` changelog entry). | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.6b.1` | **Live emitter change** (`src/config.rs` `task_emit_prob` knob + default + `0.0..=1.0` validation + dump-config; `src/ir/types.rs` `Module.task_emit_gates`; new `src/ir/task_emit.rs` `annotate_task_emit_gates` (the function-emit candidate predicate plus exclusion of the three sibling projections) + `src/ir/mod.rs` registration; `src/gen/mod.rs` two call-site rolls after generate_loop; `src/emit/sv.rs` `task_emit_gate` accessor + the task section (`render_gate_task_decl` reusing `render_gate_function_body` + `render_gate_task_call`) + the gate-assign-loop passthrough; `DEVELOPMENT_NOTES.md` + `CODEBASE_ANALYSIS.md` updated). `cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **489 passed** / 2 ignored (incl. 11 new `task_emit` proofs; introspect `schema_version` 1.9 + `umbrella` DUT-byte-identical still green); `cargo test --test snapshots` **6/6 byte-identical** (default-off). Forced `task_emit_prob=1.0` sweep (5 seeds 1/7/42/100/2024, 4–39 tasks each, banked `anvil-te-r1/`): Verilator `--lint-only` **5/5 CLEAN** (repo bar) + **`-Wall` ON-vs-OFF delta = 0** (the task projection adds no new warnings; the transient `DECLFILENAME` during the sweep was a filename≠module-name harness artifact, not a task warning), Yosys without-abc **5/5** + with-abc **5/5**, Icarus `iverilog -g2012` **5/5 CLEAN**. Output-var + passthrough integration (the `.6a` first cut). No schema bump (default-off prob-knob precedent; the `.6b.2` metric bumps `1.9→1.10`). | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.6a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` design-detail entry + the `.6` tree split; no `src/` touched). Grounded in a fresh read of `src/emit/sv.rs` (the `to_sv_with_modules` function-decl + generate-block sections as the structural template; the per-gate assign-loop `continue` pattern; the **reuse of `render_gate_function_body` verbatim** as the task body) + `src/ir/function_emit.rs` / `src/ir/generate_loop.rs` (the gen-time-annotation chain + the defensive `*_gate` accessor) + `src/gen/mod.rs` (the guarded call-site rolls) + `src/config.rs` (default + `0.0..=1.0` validation) + `src/ir/mod.rs` (`pub mod` registration). Resolved all five `.6a` points: (1) the output-var + passthrough-`assign` integration (`<wire>`-as-var rejected for the first cut); (2) gen-time `annotate_task_emit_gates` + `Module.task_emit_gates`, the function-emit predicate plus exclusion of the three sibling projections, run after generate_loop; (3) the `task automatic` decl + `always_comb` call + assign-RHS swap; (4) `Config::task_emit_prob` config-file-only default `0.0`; (5) `num_emitted_combinational_tasks` metric (schema `1.9→1.10`) + `tool_matrix --task-emit-gate` / `saw_combinational_task_emit`. Recorded the `.6b` impl shape (pre-split `.6b.1`/`.6b.2`/`.6b.3`). `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (no card change — `0014` already carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.5` | **Design/decision leaf, no source change.** Decision `0014` (`docs/decisions/0014-structured-emission-third-surface-combinational-task.md`) + `INDEX.md` row + tree split (`.5` done + `.6` impl pending, pre-split `.6a`/`.6b`). Empirical tool-acceptance grounding (this session): a combinational `task automatic` called from `always_comb` accepted warning-clean by **Verilator 5.046 `-Wall --lint-only`** + **Yosys 0.64 both modes** (`synth -noabc` and `abc -fast; opt -fast; check`) + **Icarus `iverilog -g2012`**, in **both** the direct-output form (the task writes the module output) and the minimal-blast-radius output-var + passthrough-`assign` form (the task writes a local `logic` var, a continuous `assign` drives the gate's net). Confirms decision `0013`'s narrowed `task` caution (simple combinational void tasks are clean; the weakness is multi-output/side-effecting). `bash scripts/check_memory_architecture.sh` ✅ (`0014` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (decision `0014` carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.4b.3` | **User-facing closeout, docs-only** (a `## The second surface: a generate for loop` section in `book/src/structured-emission.md` + the intro update + the `generate_loop_emit_prob` knob entry in `book/src/knobs.md` `### Structured emission` + `USER_GUIDE.md` + README "Current CLI truth" + new KM card `docs/knowledge/generate-loop-emit.md`; no `src/` touched). `mdbook build book` clean (HTML written, no broken-link warnings); `bash knowledge-map/scripts/gen_knowledge_map.sh` (**39 facts / 309 keys**, was 38 / 296) + `bash knowledge-map/scripts/check_knowledge_map.sh` **OK** (facts valid, ids unique, map in sync); `bash scripts/check_memory_architecture.sh` **all invariants hold** (`0013` indexed); `cargo test --test book_examples` **3/3** (`skip_sentinels_have_reasons` + `every_runnable_book_bash_block_succeeds` green — the new repro block correctly skip-sentinelled). Docs-only ⇒ `cargo check/clippy/fmt` unaffected (no source). Byte-verified against the release binary: seed-12 `generate_loop_emit_prob` 0.0→1.0 diff = exactly the `{5{slice_0}}` replication becoming the `genvar`/`generate for` block (rest byte-identical); the example lints clean under `verilator --lint-only -Wall` (matching filename) + both Yosys + Icarus. With this leaf `.4b.3`/`.4b`/`.4` all close — the second structured surface is delivered end-to-end. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.4b.2b` | **Repo-owned `tool_matrix` gate** (`src/bin/tool_matrix.rs`: `--generate-loop-gate` + `ScenarioSet::GenerateLoopSweep` + `build_generate_loop_sweep_scenarios`/`generate_loop_focus_config` + `ModuleReport.emitted_generate_loop` + `saw_generate_loop_emit` + `MatrixReport.generate_loop_gate` + merge/early-return-gap + slugs + 5 proofs + 6 fixture updates + the `test_cli` default; README + USER_GUIDE + CODEBASE_ANALYSIS gate entries). `cargo check --bin tool_matrix` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --bin tool_matrix` **63 passed** / 1 ignored (incl. 5 new gate proofs); `cargo test --test snapshots` **6/6 byte-identical** (harness-only). Repo-owned bank `anvil-generate-loop-gate-r1` (`--generate-loop-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / **8 emitting a generate loop** / `coverage_gaps = []` / `saw_generate_loop_emit = true` / Verilator `12/0` / Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile `12/0`. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.4b.2a` | **Metric + schema bump** (`src/metrics.rs` `num_emitted_generate_loops` field + `compute()` + a lib proof; `src/introspect/mod.rs` `SCHEMA_VERSION` `1.8→1.9` + its doc comment + 2 `schema_version` assertions; `src/mcp/mod.rs` 7 `schema_version` assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` `1.8→1.9` changelog entry + the defines/checklist lines; README `--introspect`+`analyze` current refs; USER_GUIDE `--introspect` ref; the 5 `book/src/agent-mcp.md` example JSONs; the `CODEBASE_ANALYSIS.md` envelope line). `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **478 passed** / 2 ignored (the new metric proof + all `schema_version` assertions green at `1.9`); `cargo test --test snapshots` **6/6 byte-identical** (default-off; metric changes no RTL). End-to-end `--introspect`: default ⇒ `schema_version "1.9"` + metric `0`; forced `generate_loop_emit_prob=1.0` ⇒ `1.9` + `50`. `mdbook build book` OK. Historical "landed at schema X" attributions left intact (`num_emitted_combinational_functions` @ 1.8; sv-version @ 1.2). | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.4b.1` | **Live emitter change** (`src/config.rs` `generate_loop_emit_prob` knob + `src/ir/types.rs` `Module.generate_loop_gates` + new `src/ir/generate_loop.rs` annotate pass + `src/ir/mod.rs` registration + `src/gen/mod.rs` two call-site rolls after function_emit + `src/emit/sv.rs` `generate for` block rendering + assign-loop suppression; `DEVELOPMENT_NOTES.md` + `CODEBASE_ANALYSIS.md` updated). `cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **477 passed** / 2 ignored (incl. 9 new `generate_loop` proofs; introspect `schema_version` 1.8 + `umbrella` DUT-byte-identical still green); `cargo test --test snapshots` **6/6 byte-identical** (default-off). Forced `generate_loop_emit_prob=1.0` sweep (5 seeds 1–5, 62–168 loops each, banked `anvil-gl-r1/`): Verilator `--lint-only` **5/5 rc=0 / 0 warnings** (repo bar), **`-Wall` ON-vs-OFF delta = 0** (the change adds no new warnings; residual `-Wall UNUSEDSIGNAL` is pre-existing, identical ON and OFF), Yosys without-abc **5/5** + with-abc **5/5**, Icarus `iverilog -g2012` **5/5**. Increment form `gi = gi + 1` (the portable form; `gi++` not retired). No schema bump (default-off prob-knob precedent; the `.4b.2` metric bumps `1.8→1.9`). | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.4a` | **Design-detail leaf, no source change** (a `DEVELOPMENT_NOTES.md` design-detail entry + the `.4` tree split; no `src/` touched). Grounded in a fresh read of `src/emit/sv.rs` (`render_gate`'s `Concat` replication predicate at `sv.rs:1159` + the `to_sv_with_modules` function-decl section + `build_names`/`node_ref`/`param_width_decl_w`), `src/ir/function_emit.rs` + `src/ir/soft_union.rs` (the gen-time-annotation precedent + `function_emit_gate` defensive re-check), `src/gen/mod.rs` (the two guarded call-site rolls), `src/config.rs` (`default_function_emit_prob` + the `0.0..=1.0` validation list), `src/ir/mod.rs` (`pub mod` registration). Resolved all five `.4a` points (selection = `{N{x}}` 1-bit-lane replication `Concat` excluding function-emit marks; gen-time `annotate_generate_loop_gates` + `Module.generate_loop_gates`; the `genvar <wire>__gi` / `generate for` rendering + assign-loop `continue` suppression; `Config::generate_loop_emit_prob` config-file-only default `0.0` byte-identical; `tool_matrix --generate-loop-gate` / `saw_generate_loop_emit` full Verilator + both Yosys plan) + flagged the gate-shape replication-availability risk + recorded the `.4b` impl shape. `bash scripts/check_memory_architecture.sh` ✅; `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (no card change — `0013` already carries `answers:`); `mdbook build book` ✅; `cargo test --test book_examples` 3/3 ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.3` | **Design/decision leaf, no source change.** Decision `0013` (`docs/decisions/0013-structured-emission-second-surface-generate-loop.md`) + `INDEX.md` row + tree split (`.3` done + `.4` impl pending, pre-split `.4a`/`.4b`). Empirical tool-acceptance grounding (this session): a `generate for` lane unroll + a replication→`generate for` projection accepted warning-clean by **Verilator 5.046 `-Wall --lint-only`** + **Yosys 0.64 both modes** (`synth -noabc` and `abc -fast; opt -fast; check`) + **Icarus `iverilog -g2012`**; a simple combinational void `task` is *also* clean (recorded — `task` is the leading future surface); confirmed the DUT emitter (`src/emit/sv.rs`) has no `generate`/`genvar` today and the frontend lane (`src/frontend/mod.rs`) already emits `generate if`. `bash scripts/check_memory_architecture.sh` ✅ (`0013` indexed); `bash knowledge-map/scripts/gen_knowledge_map.sh` + `check_knowledge_map.sh` ✅ (decision `0013` carries `answers:`); `mdbook build book` ✅. No source touched ⇒ `cargo check/clippy/fmt` unaffected. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.2b.2c` | **User-facing closeout, docs-only** (new `book/src/structured-emission.md` + `book/src/SUMMARY.md` link + `book/src/knobs.md` `### Structured emission` entry + `USER_GUIDE.md` knob section + README "Current CLI truth" bullet + new KM card `docs/knowledge/combinational-function-emit.md`; no `src/` touched). `mdbook build book` clean (HTML written, no broken-link warnings); `bash knowledge-map/scripts/gen_knowledge_map.sh` (**37 facts / 286 keys**, was 36 / 272) + `bash knowledge-map/scripts/check_knowledge_map.sh` **OK** (facts valid, ids unique, map in sync); `bash scripts/check_memory_architecture.sh` **all invariants hold** (`0012` indexed); `cargo test --test book_examples` **3/3** (`skip_sentinels_have_reasons` + `every_runnable_book_bash_block_succeeds` green — the new repro block correctly skip-sentinelled). Docs-only ⇒ `cargo check/clippy/fmt` unaffected (no source). Byte-verified against the release binary: seed-42 `function_emit_prob` 0.0→1.0 diff = exactly the `add_0__f` decl + the one `assign` rewritten to a call (rest byte-identical); the KM reverify recipe emits 10 functions, Verilator `--lint-only` CLEAN. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.2b.2b` | **Repo-owned `tool_matrix` gate** (`src/bin/tool_matrix.rs`: `--function-emit-gate` + `ScenarioSet::FunctionEmitSweep` + `build_function_emit_sweep_scenarios`/`function_emit_focus_config` + `ModuleReport.emitted_combinational_function` + `saw_combinational_function_emit` + merge/early-return-gap + 5 proofs + 6 fixture updates). `cargo check --bin tool_matrix` clean; `cargo clippy --all-targets -- -D warnings` clean (fixed a `clippy::explicit_counter_loop` via `.enumerate()`); `cargo fmt --all --check` clean; `cargo test --bin tool_matrix` **58 passed** / 1 ignored (incl. 5 new gate proofs); `cargo test --lib` **468 passed** / 2 ignored (unchanged); `cargo test --test snapshots` **6/6 byte-identical**. Repo-owned bank `anvil-function-emit-gate-r1` (`--function-emit-gate --yosys-mode both --iverilog-compile`): 3 scenarios / 12 modules / **608 emitted functions** / `coverage_gaps = []` / `saw_combinational_function_emit = true` / Verilator `12/0` / Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile `12/0`. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.2b.2a` | **Metric + schema bump** (`src/metrics.rs` `num_emitted_combinational_functions` + `src/introspect/mod.rs` `SCHEMA_VERSION` `1.7→1.8` + the 9 `schema_version` test assertions + the schema doc + README/USER_GUIDE/book current-output refs + the stale `CODEBASE_ANALYSIS` envelope line). `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` **468 passed** / 2 ignored (new metric proof + all `schema_version` assertions green at `1.8`); `cargo test --test snapshots` **6/6 byte-identical** (default-off). End-to-end `--introspect`: default ⇒ `schema_version "1.8"` + metric `0`; forced `function_emit_prob=1.0` ⇒ `1.8` + `1256`. `mdbook build book` OK. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.2b.1` | **Live emitter change** (`src/config.rs` knob + `src/ir/types.rs` `Module.function_emit_gates` + new `src/ir/function_emit.rs` annotate pass + `src/gen/mod.rs` two call-site rolls + `src/emit/sv.rs` `function automatic` decl/body/call rendering). `cargo check --all-targets` clean; `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean; `cargo test --lib` 467 passed / 2 ignored (incl. 9 new `function_emit` proofs; introspect `schema_version` 1.7 + `umbrella` DUT-byte-identical still green); `cargo test --test snapshots` **6/6 byte-identical** (default-off). Forced `function_emit_prob=1.0` sweep (5 seeds 1/7/42/100/2024, 830–1299 functions each, `anvil-fe-r2/`): Verilator `--lint-only` **5/5 CLEAN**, **0** `__f`-param `-Wall` warnings (`Slice` excluded; residual `-Wall UNUSEDSIGNAL` is pre-existing — OFF baseline has 20), Yosys without-abc **5/5** + with-abc **5/5**, Icarus `iverilog -g2012` **5/5 CLEAN**. | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.2a` | Design-detail leaf, **no source change** (grounded in a fresh read of `src/emit/sv.rs` — `to_sv_with_modules` gate-emission loop + `build_names`/`node_ref`/`render_gate`/`param_width_decl_w`; `src/ir/soft_union.rs` + `Module.soft_union_slice_gates` — the gen-time-annotation precedent; the `aggregate_layout` projection). `DEVELOPMENT_NOTES.md` design-detail entry (the five points + the `.2b` pre-split): first-cut single-gate "operand function"; gen-time `annotate_function_emit_gates` + `Module.function_emit_gates`; the `<wire>__f` `function automatic` decl + positional-param body + call; `function_emit_prob` (default `0.0` byte-identical); the `saw_combinational_function_emit` gate. `.2b` pre-split → `.2b.1`/`.2b.2`; frontier set to `.2b.1`. `bash scripts/check_memory_architecture.sh` + `bash knowledge-map/scripts/check_knowledge_map.sh` clean. Baseline `cargo check --all-targets` clean (no source touched). | `done` |
| `2026-06-16` | `STRUCTURED-EMISSION-EXPANSION.1` | Design/decision leaf, **no source change** (grounded in a fresh read of `src/emit/sv.rs` `to_sv_with_modules` + the `aggregate_layout` projection + `soft_union_slice_overlay`, `src/ir/soft_union.rs`, and the `aggregate_prob`/`soft_union_slice_prob` default-off emit-projection knobs in `src/config.rs`). Decision `0012` + `INDEX.md` row; tree activated (`proposed → active`); `.2`/`.2a`/`.2b` registered; frontier set to `.2a`. `bash scripts/check_memory_architecture.sh` + `bash knowledge-map/scripts/check_knowledge_map.sh` clean; `KNOWLEDGE_MAP.md` regenerated (decision `0012` carries `answers:` front-matter). Baseline `cargo check --all-targets` clean (from the prior gate; no source touched). | `done` |
| `2026-06-15` | `STRUCTURED-EMISSION-EXPANSION` | Tree registered `proposed` (ownership only, no leaf executed). | `done` (registration) |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `STRUCTURED-EMISSION-EXPANSION.19b.3` | `STRUCTURED-EMISSION-EXPANSION.19b.3 — ninth-surface user docs` (this commit) | DOCS-ONLY ⇒ DUT byte-identical (no `src/`). Closes `.19b`/`.19` — the NINTH structured surface delivered end-to-end. `book/src/structured-emission.md` ninth-surface section (byte-verified seed-1 before/after) + chapter-intro surface list; the 4 deferred book example-JSON `schema_version` `1.16 → 1.17` (`agent-mcp.md` + `api-tools.md` ×3); `casez_mux_if_emit_prob` entries in `book/src/knobs.md` / `USER_GUIDE.md` / README + a `--casez-mux-if-gate` matrix-gate entry; a `docs/knowledge/casez-mux-if-emit.md` KM card, `KNOWLEDGE_MAP.md` regenerated (70 facts / 672 keys). `mdbook build` clean + `book_examples` 3/3 + `check_knowledge_map` OK. Tree stays `active` at a no-frontier boundary (future `.20+`). |
| `STRUCTURED-EMISSION-EXPANSION.19b.2b` | `STRUCTURED-EMISSION-EXPANSION.19b.2b — tool_matrix --casez-mux-if-gate` (`925c103`) | The ninth-surface downstream gate, templated 1:1 on `--case-mux-if-gate`. `--casez-mux-if-gate` flag + `ScenarioSet::CasezMuxIfSweep` + `build_casez_mux_if_sweep_scenarios` + `casez_mux_if_focus_config` (comb-only, `casez_mux_if_emit_prob=1.0`, `casez_mux_prob=0.9`, BOTH `comb_mux_prob`+`case_mux_prob` zeroed) × 3 strategies + METRIC-KEYED `ModuleReport.emitted_casez_mux_if` + `saw_casez_mux_if_emit` + merge/report/run-plan/dispatch/mutual-exclusion/gap-arm/3 match arms/2 slug arms/`test_cli`/8 fixtures + 5 cargo proofs. Co-located 1-line fmt-drift fix in the `.19b.2a` `metrics.rs` test. `cargo check/clippy(-D warnings)/fmt` clean; `--bin tool_matrix` + `--lib casez_mux_if` + snapshots 6/6 green. Banked clean `anvil-casez-mux-if-gate-r1` (3 scenarios / 12 modules / 12 emitting / 108 chains / `coverage_gaps = []` / 12/0 Verilator + both Yosys + Icarus). `.19b.2` closes; frontier → `.19b.3`. Default-off / DUT byte-identical. |
| `STRUCTURED-EMISSION-EXPANSION.19b.2a` | `STRUCTURED-EMISSION-EXPANSION.19b.2a — casez-mux-if metric + introspection schema 1.17` (`3d944fd`) | Metric + schema bump. `Metrics::num_emitted_casez_mux_if_chains` (`= m.casez_mux_if_gates.len()`, exact) + a lib proof ⇒ introspection schema `1.16 → 1.17` across all current-output refs (introspect/mcp assertions, schema doc + a `1.16→1.17` changelog entry, README/USER_GUIDE/CODEBASE envelope); per-metric landing attributions intact, book JSONs deferred to `.19b.3`. `cargo test --lib` 636, snapshots 6/6 byte-identical; live `--introspect` `1.17` + `0`/`1`. Default-off / DUT byte-identical. Frontier → `.19b.2b`. |
| `STRUCTURED-EMISSION-EXPANSION.19b.1` | `STRUCTURED-EMISSION-EXPANSION.19b.1 — CasezMux masked priority-chain (live)` (`61b8c8e`) | Live emitter change — the ninth structured surface goes live. New `src/ir/casez_mux_if_emit.rs` + `Module.casez_mux_if_gates` + `ir/mod.rs` reg + `casez_mux_if_emit_prob` knob/`--casez-mux-if-emit-prob` flag + two `gen/mod.rs` rolls (after `case_mux_if`) + the `emit/sv.rs` `CasezMux` masked-chain body branch (`(sel & care) == val`, no `__cv`) + the trailing-default suppression tweak + 9 lib proofs. `cargo test --lib` 635, snapshots 6/6 byte-identical; forced sweep clean across Verilator `-Wall` (Δ=0) + both Yosys + Icarus + ON-vs-OFF sim-equiv. No schema bump (`.19b.2` bumps `1.16→1.17`). Default-off / DUT byte-identical. Frontier → `.19b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.19a` | `STRUCTURED-EMISSION-EXPANSION.19a — CasezMux masked priority-chain design-detail` (`f266d54`) | Design-detail leaf, no source change — grounds decision `0029` in the real code for the ninth surface. A `DEVELOPMENT_NOTES.md` entry pinning all `.19b` impl points (dynamic-selector `CasezMux` predicate; `casez_mux_if_gates` carrier; the in-place masked `(sel & care) == val` `if`/`else if` emitter branch, no `__cv`; run last; knob/flag; metric + schema `1.16→1.17`; metric-keyed `--casez-mux-if-gate` + focus config zeroing `comb_mux_prob`+`case_mux_prob`; byte-identical/RNG) + the `.19b` proof plan; records the empirical `==?`-disqualified / masked-AND-chosen result. DOCS-ONLY ⇒ DUT byte-identical. Frontier → `.19b.1`. |
| `STRUCTURED-EMISSION-EXPANSION.18` | `STRUCTURED-EMISSION-EXPANSION.18 — pick CasezMux masked chain surface` (`6aeecf6`) | Design/decision leaf, no source change — picks the **NINTH** structured surface. Decision `0029`: a procedural `always_comb` `if`/`else if` **masked** priority chain `(sel & care_mask) == value_masked` projecting a wildcard `CasezMux`, generalizing the eighth surface's bare-equality `CaseMux` chain. Fresh probe disqualified the `==?` form (Yosys-rejected) and proved the masked-AND form clean across all repo tools + exhaustively sim-equivalent. Own `casez_mux_if_emit_prob` knob + `num_emitted_casez_mux_if_chains` metric (schema `1.16→1.17`) + metric-keyed `--casez-mux-if-gate`. DOCS-ONLY ⇒ DUT byte-identical. Frontier → `.19` (impl, pre-split `.19a`/`.19b`). |
| `STRUCTURED-EMISSION-EXPANSION.17b.3` | `STRUCTURED-EMISSION-EXPANSION.17b.3 — eighth-surface user docs` | Eighth-surface user docs; **`.17b` / `.17` close ⇒ EIGHT structured surfaces delivered end-to-end**. DOCS-ONLY ⇒ DUT byte-identical (no `src/`). `book/src/structured-emission.md` (the eighth-surface section + byte-verified seed-1 example + chapter-intro list) + `book/src/knobs.md` + USER_GUIDE + README (the `case_mux_if_emit_prob` entry) + the deferred book example-JSON `schema_version` `1.15 → 1.16` + the stale seed-42 `run_id` refresh + a `case-mux-if-emit` KM card (`KNOWLEDGE_MAP.md` regenerated). `mdbook build` clean; `book_examples` 3/3; `check_knowledge_map` OK. Lane returns to a no-frontier boundary. |
| `STRUCTURED-EMISSION-EXPANSION.17b.2b` | `STRUCTURED-EMISSION-EXPANSION.17b.2b — repo-owned tool_matrix --case-mux-if-gate` | Repo-owned downstream gate for the EIGHTH surface, templated 1:1 on `--mux-if-gate` (~30 touch points, `src/bin/tool_matrix.rs` only). `CASE_MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO` + `--case-mux-if-gate` flag + `ScenarioSet::CaseMuxIfSweep` + `build_case_mux_if_sweep_scenarios`/`case_mux_if_focus_config` (`comb_mux_prob = 0.0` + `case_mux_prob = 0.9`; no encoding-path steering) + **METRIC-KEYED** `ModuleReport.emitted_case_mux_if` (`num_emitted_case_mux_if_chains > 0` — no new text token, unlike every sibling surface's `__cv`/`__t(`/`__mt(`/`__cf(`/`__f(`) + `CoverageSummary.saw_case_mux_if_emit` + merge + `MatrixReport.case_mux_if_gate` + gap arm + 5 cargo-portable proofs + 8 fixtures. `cargo check`/`clippy -D warnings`/`fmt` clean (one `doc_lazy_continuation` reworded); `cargo test --bin tool_matrix` 89→**94**; snapshots **6/6 byte-identical**. Banked clean `anvil-case-mux-if-gate-r1` (3 scenarios / 12 modules / 12 emitting a chain / 83 chains / `coverage_gaps = []` / `saw_case_mux_if_emit = true` / 12/0 Verilator + both Yosys + Icarus). Default-off / DUT byte-identical. Frontier → `.17b.3`. |
| `STRUCTURED-EMISSION-EXPANSION.17b.2a` | `STRUCTURED-EMISSION-EXPANSION.17b.2a — case-mux-if metric + introspection schema 1.16` | Metric + schema bump. `Metrics::num_emitted_case_mux_if_chains` (`= m.case_mux_if_gates.len()`, `#[serde(default)]`) in `src/metrics.rs` + a lib proof ⇒ introspection `SCHEMA_VERSION` `"1.15"→"1.16"` (`introspect/mod.rs` const + doc-comment + 3 assertions; 8 `mcp/mod.rs` assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` current-version ×3 + a `1.15→1.16` changelog entry; README ×2 + USER_GUIDE ×1 + `CODEBASE_ANALYSIS.md` envelope refs; historical `num_emitted_mux_if_blocks @ 1.15` landing attributions intact; book example JSONs deferred to `.17b.3`). Exact metric (static-selector `CaseMux` excluded ⇒ every counted gate emits one chain). `cargo check`/`clippy -D warnings`/`fmt` clean; `cargo test --lib` 625→**626** (1 new proof; all schema assertions at `1.16`); snapshots **6/6 byte-identical**. Live `--introspect`: schema `1.16` + metric `0` default (seed 42) / `53` forced (seed 2). Default-off / DUT byte-identical. Pre-split `.17b.2` → `.17b.2a`/`.17b.2b`; frontier → `.17b.2b`. |
| `STRUCTURED-EMISSION-EXPANSION.17b.1` | `STRUCTURED-EMISSION-EXPANSION.17b.1 — CaseMux if/else-if priority-chain emit-projection (live surface)` | Live emitter change — the eighth structured surface goes live. New `src/ir/case_mux_if_emit.rs` (`annotate_case_mux_if_gates`: a `GateOp::CaseMux` whose selector `operands[0]` is NOT a `Node::Constant` — the dynamic-selector test — excluding `CasezMux` + all sibling marks, run **last**; 9 lib proofs incl. the constant-selector exclusion + the end-to-end emit proof) + `Module.case_mux_if_gates: BTreeSet<NodeId>` + `ir/mod.rs` registration + `Config::case_mux_if_emit_prob` knob + `--case-mux-if-emit-prob` flag + two guarded `gen/mod.rs` rolls (after `mux_if`, single + design) + the `emit/sv.rs` structured-case body branch (`case…endcase` → `if`/`else if` chain over the same operand refs + `W'h0` default; the parallel `case`/`endcase` suppressed for a marked gate via the `!contains(...)` tail guard). Implemented exactly per `.17a` (no deviations). No metric/schema bump (the `.17b.2` metric bumps `1.15→1.16`; the knob rides the version). `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated. `cargo check`/`clippy -D warnings`/`fmt --check` clean; `cargo test --lib` 616→**625** (9 new proofs); `--bin tool_matrix` **89** (unaffected); snapshots **6/6 byte-identical** (default-off). Forced `case_mux_if_emit_prob=1.0` sweep (seed 2: 7 `CaseMux` → 7 chains / 14 `else if` / 0 residual `case`): Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023) + both Yosys modes + Icarus clean; generated-RTL ON-vs-OFF **sim-equiv over 20000 vectors** (`GEN-RTL SIM-EQUIV OK`). Default-off / DUT byte-identical. Pre-split `.17b` → `.17b.1`/`.17b.2`/`.17b.3`; frontier → `.17b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.17a` | `STRUCTURED-EMISSION-EXPANSION.17a — CaseMux priority-chain impl design-detail` | Design-detail leaf, no source change — grounds decision `0028` in the real code for the eighth surface's impl. A `DEVELOPMENT_NOTES.md` entry pinning all seven impl points against a fresh read of `src/ir/mux_if_emit.rs` (the annotation-pass template), `src/emit/sv.rs` (`render_static_structured_gate`'s `CaseMux` static-collapse test `constant_value(operands[0]).is_some()` + the structured-case `always_comb` loop), `src/gen/mod.rs` (the seven-pass roll chain), `src/config.rs`, `src/main.rs`, `src/ir/types.rs`. Key calls: candidate = a **dynamic-selector** `CaseMux` (`operands[0]` not a `Node::Constant` — the inverse of the static-collapse test; checked locally in `ir/`), `CasezMux` excluded (the `casez` masked-comparison follow-up); the emitter swaps the `always_comb` body **in place** (`case…endcase` → `if…else if` over the same operand refs + `W'h0` default) with **no `__cv` passthrough** (a `CaseMux` is already an `always_comb` var); `Module.case_mux_if_gates: BTreeSet<NodeId>`; run last; the `case_mux_if_emit_prob` knob + `--case-mux-if-emit-prob` flag; the `num_emitted_case_mux_if_chains` metric (schema `1.15 → 1.16`, exact because static selectors are excluded); the **metric-keyed** `--case-mux-if-gate` / `saw_case_mux_if_emit` gate (no new text token — strictly more robust than scanning `if(==)` which FSM decode blocks also contain) + a `case_mux_prob`-biased focus config; the byte-identical/RNG argument. `.17` split → `.17a` (done) + `.17b` (impl pending, pre-split `.17b.1`/`.17b.2`/`.17b.3`); frontier → `.17b.1`. Self-checks clean; DUT byte-identical. |
| `STRUCTURED-EMISSION-EXPANSION.16` | `STRUCTURED-EMISSION-EXPANSION.16 — pick CaseMux if/else-if priority-chain surface` | Design/decision leaf, no source change — picks the **EIGHTH** structured surface. Decision `0028` (`docs/decisions/0028-structured-emission-eighth-surface-case-mux-priority-chain.md`, with `answers:`) + `INDEX.md` row + `KNOWLEDGE_MAP.md` regenerated. The surface = a default-off, valid-by-construction procedural `always_comb` `if`/`else if` **priority chain** projection of a `CaseMux` (the N-way selection it renders today as a parallel `case (sel) … default`) — the recorded decision-`0027` follow-up. Distinct from the seventh surface (N-way chain vs single 2:1 `Mux` conditional) and the existing `case` render (sequential-priority vs parallel-match). Simpler than the seventh surface: the `CaseMux` is already an `always_comb`-written `logic` var, so no `__cv` passthrough — only the block body swaps `case…endcase` → `if…else`. Candidate = a dynamic-selector `CaseMux` (`render_static_structured_gate` None); `CasezMux` masked chain = the follow-up. Own `case_mux_if_emit_prob` knob + `num_emitted_case_mux_if_chains` metric (schema `1.15 → 1.16` at impl) + `--case-mux-if-gate` / `saw_case_mux_if_emit` (metric-keyed detection — no new text token). Fresh probe this session (`scratchpad/probe8/`): Verilator `-Wall` 2012/2017/2023 + both Yosys modes (no warnings) + Icarus clean, iverilog `vvp` sim-equiv to the parallel `case` over 20000 vectors + exhaustive sweep (`EQUIV OK`). Also flipped the stale parent `.15`/`.15b` `active`→`done` (children all done; the `.5`/`.6`/`.6b`/`.13` closed-parent convention). Split `.16` (design, this leaf) + `.17` (impl, pre-split `.17a`/`.17b`) + future `.18+`. ROADMAP owner-directed-lane #2 + `docs/TASK_TREE.md` row updated. Docs-only ⇒ DUT byte-identical. Frontier → `.17`. |
| `STRUCTURED-EMISSION-EXPANSION.15b.3` | `STRUCTURED-EMISSION-EXPANSION.15b.3 — seventh-surface user docs (book/knobs/USER_GUIDE/README/KM)` | Docs-only closeout of the seventh structured surface — **`.15b` / `.15` close; SEVEN surfaces delivered end-to-end.** `book/src/structured-emission.md` "## The seventh surface: a procedural `if`/`else`" section (byte-verified seed-1 before/after: `mux_0 = (slice_0)?(4'hf):(4'h0)` + `mux_1 = (eq_0)?(4'he):(mux_0)` → two `<wire>__cv` `always_comb` `if`/`else` blocks + passthroughs) + "What gets wrapped" + "How anvil proves it" + a `book-test: skip` "Reproducing it" block. `book/src/knobs.md` `mux_if_emit_prob` entry; `USER_GUIDE.md` `mux_if_emit_prob` knob entry + `--mux-if-gate` matrix entry; README "Current CLI truth" `mux_if_emit_prob` bullet + `--mux-if-gate` bullet. Deferred book example-JSON `schema_version` `1.14 → 1.15` refresh (`book/src/api-tools.md` ×3, `book/src/agent-mcp.md` ×1; the `1.11` analyze/coverage examples are pre-existing drift, out of scope). `docs/knowledge/mux-if-emit.md` KM how-to card (mirroring `multi-output-task-emit`) + `KNOWLEDGE_MAP.md` regenerated. `ROADMAP.md` structured-emission lane updated (seventh surface delivered end-to-end; lane at no-current-frontier). Docs-only ⇒ no `src/` touched ⇒ DUT byte-identical (`cargo test --lib`/snapshots unaffected). `mdbook build` rc=0; `check_knowledge_map` (map in sync, card indexed) + `check_memory_architecture` green; `cargo test --test book_examples` **3/3** in 82.65s (new bash block `book-test: skip`). The byte-verified example was generated from `./target/debug/anvil` (ON adds zero Verilator `-Wall` warnings vs OFF; iverilog `-g2012` rc=0). Lane returns to a no-frontier boundary. |
| `STRUCTURED-EMISSION-EXPANSION.15b.2` | `STRUCTURED-EMISSION-EXPANSION.15b.2 — seventh-surface metric (schema 1.15) + tool_matrix --mux-if-gate` | Metric + repo-owned gate: `Metrics::num_emitted_mux_if_blocks` (`= m.mux_if_gates.len()`, `#[serde(default)]`) in `src/metrics.rs` + the `metrics_count_emitted_mux_if_blocks` lib proof ⇒ introspection `SCHEMA_VERSION` `"1.14"→"1.15"` in `src/introspect/mod.rs` (const + doc-comment) with the 3 introspect + 8 mcp lib assertions bumped, `docs/AGENT_INTROSPECTION_SCHEMA.md` (§7 current-version ×3 + a `1.14→1.15` changelog entry), README ×2 + USER_GUIDE ×1 + `CODEBASE_ANALYSIS.md` envelope refs bumped (historical `num_emitted_multi_output_tasks @ 1.14` attributions intact). Repo-owned `tool_matrix --mux-if-gate` in `src/bin/tool_matrix.rs`: `MUX_IF_SWEEP_MIN_UNITS_PER_SCENARIO = 4` + the `--mux-if-gate` flag + `ScenarioSet::MuxIfSweep` + `build_mux_if_sweep_scenarios`/`mux_if_focus_config` (comb-only node-id+egraph, `mux_if_emit_prob=1.0`, `comb_mux_prob=0.9` + `comb_mux_encoding_prob=1.0`) × 3 strategies + `ModuleReport.emitted_mux_if` (`__cv` detection) + `CoverageSummary.saw_mux_if_emit` + merge + `MatrixReport.mux_if_gate` + run-plan units/fail-on-gap + mutual-exclusion + select/build dispatch + summarize block + early-return gap arm + slug arms + `test_cli` default + 5 cargo-portable proofs + 8 fixture extensions. `cargo check --all-targets`/`clippy -D warnings`/`fmt --check` clean; `cargo test --lib` **616** (615 + 1 metric proof) / 2 ignored; `cargo test --bin tool_matrix` **89** (84 + 5 gate proofs) / 1 ignored; `cargo test --test snapshots` **6/6 byte-identical** (default-off). Banked clean `anvil-mux-if-gate-r1` (`--yosys-mode both --iverilog-compile`): 3 scenarios, 12 modules, `mux_if_gate=true`, `scenario_set=mux-if-sweep`, `coverage_gaps=[]`, `saw_mux_if_emit=true`, 12/12 emit a `__cv` block / 215 total `num_emitted_mux_if_blocks`, Verilator 12/0 + Yosys without-abc 12/0 + with-abc 12/0 + Icarus 12/0, gate exit code 0. Templated on `--multi-output-task-gate`. Book example JSONs + knob user docs deferred to `.15b.3`. Default-off / DUT byte-identical. Frontier → `.15b.3`. |
| `STRUCTURED-EMISSION-EXPANSION.15b.1` | `STRUCTURED-EMISSION-EXPANSION.15b.1 — procedural if/else mux emit-projection (live surface)` | Live emitter change: `mux_if_emit_prob` knob + `--mux-if-emit-prob` flag + `Module.mux_if_gates: BTreeSet<NodeId>` + new `src/ir/mux_if_emit.rs` (`annotate_mux_if_gates`, the `GateOp::Mux` candidate predicate excluding all six sibling marks, run **last**) + `src/ir/mod.rs` registration + two guarded `gen/mod.rs` rolls (after `cone_function`, single + design) + the `src/emit/sv.rs` procedural-block section (`logic [w-1:0] <name>__cv;` + `always_comb if/else`, operand refs via `node_ref`) + the gate-assign-loop `<name>__cv` passthrough + 10 lib proofs. Implemented exactly per `.15a` (no deviations). No metric/schema bump (the `.15b.2` metric bumps `1.14→1.15`; the knob rides the version). `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated. Default-off / DUT byte-identical (`cargo test --lib` 605→615, snapshots 6/6). Forced `mux_if_emit_prob=1.0` sweep (`anvil-muxif-genproof.*`, 5 seeds): every plain mux (121–195/seed) → `__cv`, Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023) + Yosys both modes + Icarus clean; comb-only ON-vs-OFF iverilog sim-equiv 20000 vectors. Pre-split `.15b` → `.15b.1`/`.15b.2`/`.15b.3`; frontier → `.15b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.15a` | `STRUCTURED-EMISSION-EXPANSION.15a — procedural if/else mux impl design-detail` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0027`'s seventh surface in the real `task_emit.rs` (candidate predicate + one-roll-per-candidate template) / `sv.rs` (the `node_ref` operand resolver, the task decl/call section, the gate-assign-loop passthrough, the `CaseMux`/`CasezMux`/`ForFold` procedural-block loop) / `gen/mod.rs` (the six-pass roll chain) / `config.rs` (the `*_emit_prob` knobs) / `types.rs` (the `*_gates` carriers). Pinned all seven impl points: the `GateOp::Mux` candidate predicate excluding the union of all six sibling marks (pass runs **last**); `Module.mux_if_gates: BTreeSet<NodeId>`; the emitter `always_comb if/else` `<name>__cv` block + the gate-assign-loop passthrough (keeps `<name>` a net); run `annotate_mux_if_gates` last so **no other pass changes**; `mux_if_emit_prob` knob + `--mux-if-emit-prob` flag; `num_emitted_mux_if_blocks` metric (schema `1.14→1.15`); `--mux-if-gate`/`saw_mux_if_emit` (`__cv` detection) + Mux-biased calibration; the byte-identical/RNG argument. Split `.15` into `.15a` (done) + `.15b` (impl pending, pre-split `.15b.1`/`.15b.2`/`.15b.3`); frontier → `.15b.1`. No source change; self-checks clean. DUT byte-identical. |
| `STRUCTURED-EMISSION-EXPANSION.14` | `STRUCTURED-EMISSION-EXPANSION.14 — pick procedural if/else mux surface + decision 0027` | Design/decision leaf (no source): decision `0027` picks the **seventh** structured surface — a default-off, valid-by-construction **procedural `always_comb` `if`/`else`** emit-projection of a `Mux` gate. The 2:1 `Mux` (rendered today as `assign <g> = (sel)?(a):(b);`) is re-expressed as `logic [W-1:0] <g>__cv; always_comb begin if (sel) <g>__cv = a; else <g>__cv = b; end assign <g> = <g>__cv;` — the decision-`0014` single-gate-task **output-var + passthrough** mechanism, but a bare `always_comb if/else` rather than a task call. The **first procedural-conditional construct** in the lane (the six delivered surfaces are function/task/generate projections; the `Mux` is a continuous-assign ternary; `CaseMux`/`CasezMux` are `case`/`casez`). Autonomously selected at a no-frontier boundary (`feedback_pick_and_roll_at_no_frontier`); chosen over nested/multi-level `generate` (no by-construction source — CSE shares the inner `{N{x}}` so the single-level loop already fires on `{M{y}}`) and `interface`/`modport` (empirically disqualified since `.7`). **Fresh probe** (`anvil-ifelse-probe.*`): the projection is Verilator `-Wall` 2012/2017/2023 + both Yosys modes (no warnings) + Icarus clean and iverilog-sim-equiv to the inline ternary over 20000 vectors. Own `mux_if_emit_prob` knob + `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15` at impl) + `--mux-if-gate` / `saw_mux_if_emit` (`__cv` detection). N-way `CaseMux` → `if`/`else if` chain recorded `.16+`. `INDEX.md` row; KM picks up `0027` (carries `answers:`); tree split `.14`/`.15` (pre-split `.15a`/`.15b`)/`.16+`; frontier → `.15`. No source change; self-checks clean. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.13c` | `STRUCTURED-EMISSION-EXPANSION.13c — wider (k>2) multi-output task user docs` | Docs-only closeout: `book/src/structured-emission.md` sixth-surface intro reframed (pair → group `k>=2`, up to 8) + a `### Wider groups (k > 2)` subsection with a real seed-22 three-member task + the connected-co-support / all-member-independence rules + the cap; "What gets wrapped"/"How anvil proves it" generalized; the `multi_output_task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README; KM card `multi-output-task-emit` refreshed (4 new answers, body pair → k>=2, bank → `anvil-mo-k3-gate-r1`); KM 589→593 keys. `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. Closes `.13c` / `.13` — the first deepening of the sixth surface delivered end-to-end. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.13b` | `STRUCTURED-EMISSION-EXPANSION.13b — widen multi-output task groups to k>2 (live)` | The live `k>2` widening. Whole change in `src/ir/multi_output_task_emit.rs`: `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8` + `connected_co_support` / `independent_of_all` helpers + the partner loop rewritten "find-first-and-break" → greedy "admit every eligible ungrouped higher-`NodeId` candidate up to the cap" (a group forms iff `>= 1` partner ⇒ `k=2` is the exact subset). **No emitter / config / metric / schema / knob change** (the emitter was already k-agnostic). 5 new k>2 lib proofs + all 10 pair proofs green (15 total); doc comments + `CODEBASE_ANALYSIS.md` brought current. Default-off / DUT byte-identical (`cargo test --lib` 600→605, snapshots 6/6). Gate re-bank `anvil-mo-k3-gate-r1` `coverage_gaps = []` / `12/0` all tools, k=3 group present; forced sweep seed 22 k=3 task Verilator `-Wall` Δ=0 vs OFF + iverilog sim-equiv (20000 vectors). Frontier → `.13c`. |
| `STRUCTURED-EMISSION-EXPANSION.13a` | `STRUCTURED-EMISSION-EXPANSION.13a — wider (k>2) multi-output task groups impl design-detail` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding the first deepening of the sixth surface (widen the multi-output `task automatic` group from the pair `k=2` to a bounded `k>2`, the recorded `.13` follow-up of decision `0025`) in the real `multi_output_task_emit.rs` / `emit/sv.rs` (verified **k-agnostic** emitter) / `gen/mod.rs` / `config.rs`. Pinned: the widening locus is `annotate_multi_output_task_groups` only (no emitter/knob/metric/schema change); the greedy group-extension keeping the per-leader inline roll; **connected co-support**; **generalized mutual fan-in independence** (inductively maintained ⇒ cycle-free at any `k`); `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`; the byte-identical/RNG argument; the `.13b` proof plan. Split `.13` into `.13a` (done) + `.13b` (impl pending) + `.13c` (docs pending); frontier → `.13b`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.12b.3` | `STRUCTURED-EMISSION-EXPANSION.12b.3 — multi-output task user docs (sixth surface end-to-end)` | Docs-only closeout: a `## The sixth surface: a multi-output task automatic` section in `book/src/structured-emission.md` (byte-verified seed-3 before/after — the shared `i_2` becomes the single formal `a1` feeding both outputs; the shared-non-constant-operand + fan-in-independence rules; members keep their wires; metric @ schema `1.14` + the gate) + the `multi_output_task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" + KM how-to card `multi-output-task-emit` (62 facts / 565 keys) + the deferred book example-JSON `schema_version` `1.13 → 1.14` refresh. `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. Closes `.12b.3` / `.12b` / `.12` — the sixth structured surface delivered end-to-end. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.12b.2b` | `STRUCTURED-EMISSION-EXPANSION.12b.2b — repo-owned --multi-output-task-gate` | The repo-owned `tool_matrix --multi-output-task-gate` (templated on `--cone-function-gate`): `ScenarioSet::MultiOutputTaskSweep` + `build_multi_output_task_sweep_scenarios`/`multi_output_task_focus_config` (comb-only `multi_output_task_emit_prob=1.0` × 3 strategies; high `terminal_reuse_prob=0.6` + shallow `max_depth=2` + `min_outputs≥2`) + `ModuleReport.emitted_multi_output_task` (`__mt(` detection) + `saw_multi_output_task_emit` + `MatrixReport.multi_output_task_gate` + early-return gap arm + units floor + mutual-exclusion + 5 proofs + 8 ModuleReport + 1 Cli fixtures + README/USER_GUIDE/CODEBASE gate entries. Banked clean `anvil-multi-output-task-gate-r1` (3 scenarios / 12 modules / 6 emitting / `coverage_gaps=[]` / `12/0` all tools). `cargo test --bin tool_matrix` 84 + snapshots 6/6. Default-off / DUT byte-identical. Closes `.12b.2b` / `.12b.2`; frontier → `.12b.3`. |
| `STRUCTURED-EMISSION-EXPANSION.12b.2a` | `STRUCTURED-EMISSION-EXPANSION.12b.2a — multi-output task metric (schema 1.13→1.14)` | Metric: `Metrics::num_emitted_multi_output_tasks` (= `m.multi_output_task_groups.len()`, `#[serde(default)]`) in introspection `module_metrics` ⇒ `SCHEMA_VERSION` `1.13→1.14` (the new derived metric bumps; the `.12b.1` knob rode the version) + lib proof. Bumped all current-output schema refs (doc comment + const + 3 introspect + 8 mcp assertions + schema doc changelog/defines/checklist + README + USER_GUIDE; the CODEBASE envelope line brought current from a drifted "1.12"); historical attributions intact; book example JSONs deferred to `.12b.3` (Mealy precedent). `cargo test --lib` 600 + snapshots 6/6; end-to-end `--introspect` default `0` / forced `1` at schema `1.14`. Default-off / DUT byte-identical. Closes `.12b.2a`; frontier → `.12b.2b`. |
| `STRUCTURED-EMISSION-EXPANSION.12b.1` | `STRUCTURED-EMISSION-EXPANSION.12b.1 — multi-output task automatic emit-projection (live surface)` | Live emitter change: `multi_output_task_emit_prob` knob + `--multi-output-task-emit-prob` flag + `Module.multi_output_task_groups` + new `src/ir/multi_output_task_emit.rs` (one-roll-per-leader pairing on a shared non-constant operand + the `in_fanin` bounded backward DFS soundness check, run after `task_emit` before `cone_function`) + `cone_function` sibling exclusion + `src/emit/sv.rs` decl/call section (reusing `render_cone_gate_expr` with an empty interior_set for the dedup body) + per-gate passthrough + 11 lib proofs. Members keep their wires (co-equal roots, no use-count rule). No metric / no schema bump (the metric + schema `1.13→1.14` at `.12b.2`; the knob rides the version). Default-off / DUT byte-identical (snapshots 6/6, lib 589→599). Forced sweep `anvil-mo-sweep/`: `__mt(` 4/5 seeds, Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023) + Yosys both + Icarus clean, seed-7 exhaustively sim-equiv to the inline reference (128 inputs). Frontier → `.12b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.12a` | `STRUCTURED-EMISSION-EXPANSION.12a — multi-output task impl design-detail` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0025` in the real `task_emit.rs` / `cone_function_emit.rs` / `sv.rs` (the cone render primitives) / `gen/mod.rs` / `config.rs` / `types.rs`, resolving all seven impl points: replicate the admissibility predicate; `Module.multi_output_task_groups: BTreeMap<NodeId,Vec<NodeId>>` (leader→partners); the one-roll-per-leader pairing on a shared non-constant operand; the `in_fanin` bounded backward DFS soundness check (operand-topological `NodeId` invariant); deduplicated-formal rendering reusing `render_cone_gate_expr` with an empty `interior_set` + `__mt`/`__mtv` naming + one always_comb per group + per-member passthrough (members keep their wires); run after `task_emit` before `cone_function` + extend `sibling_marked`; the `multi_output_task_emit_prob` knob + `--multi-output-task-emit-prob` flag + `num_emitted_multi_output_tasks` metric (schema `1.13→1.14`) + `--multi-output-task-gate` / `saw_multi_output_task_emit` + gate-shape calibration. Split `.12` into `.12a` (done) + `.12b` (impl pending, pre-split `.12b.1`/`.12b.2`/`.12b.3`); frontier → `.12b`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.11` | `STRUCTURED-EMISSION-EXPANSION.11 — pick multi-output task surface + decision 0025` | Design/decision leaf (no source): decision `0025` picks the sixth structured surface — a default-off, valid-by-construction **multi-output combinational `task automatic`** (generalize the single-gate task from one `output` to several: a co-supported group of qualifying gates co-emitted into ONE task with deduplicated input formals + per-member output args, called once from `always_comb`). First cut = a **pair** (`k=2`) sharing a **non-constant** operand; **soundness rule** = mutual fan-in independence (no cycle through the shared task; cheap bounded backward DFS over the operand-topological `NodeId` invariant). Reuses the cone-function dedup render primitives + the single-gate task candidate predicate (`feedback_full_factorization`). Own `multi_output_task_emit_prob` knob + `--multi-output-task-emit-prob` flag (single-gate surface stays byte-identical; reusing `task_emit_prob` rejected) + `num_emitted_multi_output_tasks` metric (schema `1.13 → 1.14` at impl) + `--multi-output-task-gate` / `saw_multi_output_task_emit` (`__mt(` detection). Fresh probe (`anvil-se-motask-probe/`): 2-output task Verilator `-Wall` 2012/2017/2023 + Yosys both + Icarus clean + iverilog-sim-equiv (5000 vec). The recorded deferred runner-up (decision `0016` `.9` probe). `INDEX.md` row; KM picks up `0025` (carries `answers:`); tree split `.11`/`.12` (pre-split `.12a`/`.12b`)/`.13+`; frontier → `.12`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.10b.3` | `STRUCTURED-EMISSION-EXPANSION.10b.3 — multi-gate-cone function automatic user docs (fifth surface end-to-end)` | Docs-only closeout: a `## The fifth surface: a multi-gate-cone function automatic` section in `book/src/structured-emission.md` (byte-verified seed-4 before/after; the single-use-interior rule; the separate `cone_function_emit_prob` knob; the five-way mutual exclusion; metric @ schema `1.11` + the gate) + the `cone_function_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" (config-file-only knob) + KM how-to card `multi-gate-cone-function-emit` (44 facts / 364 keys). `mdbook build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. Closes `.10b.3` / `.10b` / `.10` — the fifth structured surface delivered end-to-end. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.10b.2` | `STRUCTURED-EMISSION-EXPANSION.10b.2 — cone-function metric (schema 1.10→1.11) + repo-owned --cone-function-gate` | Metric: `Metrics::num_emitted_cone_functions` (= `m.cone_function_gates.len()`, `#[serde(default)]`) in introspection `module_metrics` ⇒ `SCHEMA_VERSION` `1.10→1.11` (the new derived metric bumps; the `.10b.1` knob rode the version) + lib proof; all current-output schema refs bumped (9 assertions + schema doc + README + USER_GUIDE + 5 book JSONs + CODEBASE envelope/changelog), historical attributions intact. Gate: `tool_matrix --cone-function-gate` + `ScenarioSet::ConeFunctionSweep` + `build_cone_function_sweep_scenarios`/`cone_function_focus_config` (comb-only `cone_function_emit_prob=1.0` × 3 strategies; `terminal_reuse_prob=0.3`) + `ModuleReport.emitted_cone_function` (`__cf(` detection) + `saw_cone_function_emit` + `MatrixReport.cone_function_gate` + early-return gap arm + 5 proofs + 6 fixtures + `test_cli` default + README/USER_GUIDE/CODEBASE gate entries. Banked clean `anvil-cone-function-gate-r1` (3 scenarios / 12 modules / 12 emitting a cone function / 148 cone functions / `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). `cargo test --lib` 502 / `--bin tool_matrix` 73 / snapshots 6/6. Default-off / DUT byte-identical. Closes `.10b.2`; frontier → `.10b.3`. |
| `STRUCTURED-EMISSION-EXPANSION.10b.1` | `STRUCTURED-EMISSION-EXPANSION.10b.1 — multi-gate-cone function automatic emit-projection (live surface)` | Live emitter change: `cone_function_emit_prob` knob (separate from `function_emit_prob`) + `Module.cone_function_gates` + new `src/ir/cone_function_emit.rs` (use-count + single-use post-order cone-walk + greedy selection + interior reservation, run last) + two `gen/mod.rs` rolls (after task_emit) + `src/emit/sv.rs` cone-decl section + interior-suppression (net-decl + gate-assign) + 4 render helpers + 8 lib proofs. Two impl wrinkles: `node_ref` intrinsic names ⇒ dedicated `render_cone_gate_expr`; absorbed interior suppresses module wire + assign (`use_count==1` safe). No metric / no schema bump (the metric + schema `1.10→1.11` at `.10b.2`; the knob rides the version). Default-off / DUT byte-identical (snapshots 6/6, lib 493→501). Forced sweep `anvil-cf-sweep/` (8 seeds, 18 cone functions): Verilator `-Wall` Δ=0 vs OFF + both Yosys + Icarus clean. Pre-split `.10b` → `.10b.1`/`.10b.2`/`.10b.3`; frontier → `.10b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.10a` | `STRUCTURED-EMISSION-EXPANSION.10a — cone-function impl design-detail` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0016` in the real `function_emit.rs` (`gate_qualifies`), `analyze.rs` (`build_cone`/`visit` — the post-order walk + support-leaf boundary), `sv.rs` (`render_gate_function_decl`/`_body`/`_call` — extend to a multi-statement body), `gen/mod.rs` (the roll chain — run cone-function last), `config.rs` (the knob list). Resolved all five `.10a` points: (1) separate `cone_function_emit_prob` knob + walk-roots/roll-per-cone selection with interior reservation; (2) absorb only admissible (non-structured/non-`Slice`), non-sibling-marked, **single-use-within-cone** interior gates (else boundary param; `Constant` folds inline as a literal); (3) post-order topo body + module-wire-name locals + ascending-NodeId params; (4) run last in both call-site chains + `Module.cone_function_gates: BTreeMap<NodeId, Vec<NodeId>>` + emitter interior-suppression; (5) `num_emitted_cone_functions` metric (schema `1.10 → 1.11`) + `--cone-function-gate` / `saw_cone_function_emit`. Recorded the `.10b` impl shape (new `src/ir/cone_function_emit.rs` + Config + Module + emitter + proofs + metric/schema + gate + book; pre-split `.10b.1`/`.10b.2`/`.10b.3` if warranted). Split `.10` into `.10a` (done) + `.10b` (impl pending); frontier → `.10b`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.9` | `STRUCTURED-EMISSION-EXPANSION.9 — pick cone-function surface + decision 0016` | Design/decision leaf (no source): decision `0016` picks the fifth structured surface — a default-off, valid-by-construction **multi-gate-cone `function automatic`** (deepen the first surface from a single gate to a whole combinational cone: params = support leaves, body = topo-ordered function-local temps for interior gates, return = root), the recorded cone-projection follow-up of decision `0012`. Chosen on the by-construction-source axis (decision `0015`): any cone with `>= 2` interior gates qualifies (pervasive). Fresh empirical probe (`anvil-se9-probe/`, Verilator `-Wall` + both Yosys + Icarus) accepts it with zero `%Warning` + iverilog-sim-proves it `== {inline cone}` (4000 vec); it **disqualifies nothing new** but **defers** the multi-output task (also clean+sim-equiv, but policy-laden source) and nested generate (clean, no by-construction 2D source); `interface`/`modport` stays disqualified (`0015`). Its **own** `cone_function_emit_prob` knob (single-gate surface stays byte-identical; reusing `function_emit_prob` rejected) + `num_emitted_cone_functions` metric (schema `1.10 → 1.11` at impl) + `--cone-function-gate` / `saw_cone_function_emit`. `INDEX.md` row; KM card `structured-emission-fifth-surface-cone-function`; tree split `.9`/`.10` (pre-split `.10a`/`.10b`)/`.11+`; frontier → `.10a`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.8b` | `STRUCTURED-EMISSION-EXPANSION.8b — wide-lane generate-loop part-select surface` | Impl of the fourth structured surface: relaxed `generate_loop.rs` `gate_qualifies` to `LW >= 1` (`width == N*LW`) + the `sv.rs` `render_generate_loop_block` `[gi*LW +: LW]` branch (`LW==1` `[gi]` kept byte-identical) + the mirrored `generate_loop_gate` re-check + 4 lib proofs + book/knobs/USER_GUIDE/README/CODEBASE_ANALYSIS/KM closeout. Reuses `generate_loop_emit_prob` + `num_emitted_generate_loops` (no new knob / no schema bump). Downstream-clean (per-seed ON-vs-OFF sweep: 9 wider-lane part-selects, Verilator `-Wall` Δ=0 + Yosys both + Icarus; `--generate-loop-gate` regression-clean 12/0). `cargo test --lib` 493 + snapshots 6/6. Closes `.8b` / `.8` — the fourth structured surface delivered end-to-end; lane returns to no-frontier. |
| `STRUCTURED-EMISSION-EXPANSION.8a` | `STRUCTURED-EMISSION-EXPANSION.8a — wide-lane generate-loop impl design-detail` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0015` in the real `generate_loop.rs` `gate_qualifies` + `sv.rs` `generate_loop_gate`/`render_generate_loop_block` + a corpus-liveness probe (20/448 replications are multi-bit-lane ⇒ the surface fires on real generation). Resolved every open question: keep `generate_loop_gate -> (lane, N)` (recompute `LW` in the renderer); `LW==1` `[gi]` byte-identical vs `LW>1` `[gi*LW +: LW]` branch; predicate `LW >= 1` / `width == N*LW`; byte-identity contract; the lib-emit-test + `--generate-loop-gate` proof plan. No new knob / no schema bump. Split `.8` into `.8a` (done) + `.8b` (impl pending); frontier → `.8b`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.7` | `STRUCTURED-EMISSION-EXPANSION.7 — pick wide-lane generate-loop surface + decision 0015` | Design/decision leaf (no source): decision `0015` picks the fourth structured surface — a default-off, valid-by-construction **wider-lane `generate for` part-select** (broaden the `generate for` lane from 1-bit to `LW >= 1`, render `assign <wire>[gi*LW +: LW] = <x>;`, keep `LW==1` byte-identical), the recorded wider-lane follow-up to the second surface. Chosen via a fresh empirical probe (Verilator `-Wall` + both Yosys + Icarus clean + iverilog-sim-proven `== {N{x}}`) that **disqualifies** `interface`/`modport` (Icarus syntax-fail + both-Yosys implicit-decl warn) and records nested-generate as bigger-blast-radius. Reuses the existing `generate_loop_emit_prob` knob + `num_emitted_generate_loops` metric (no new knob / no schema bump). `INDEX.md` row; tree split `.7`/`.8` (pre-split `.8a`/`.8b`)/`.9+`; frontier → `.8a`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.6b.3` | `STRUCTURED-EMISSION-EXPANSION.6b.3 — combinational task automatic user docs` | Docs-only closeout: a `## The third surface: a combinational task automatic` section in `book/src/structured-emission.md` (byte-verified seed-1 before/after; the function-surface candidate parallel; the output-var passthrough form; the four-way mutual exclusion; the metric @ schema `1.10` + gate) + the `task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" (config-file-only knob) + KM how-to card `combinational-task-emit` (41 facts / 331 keys). Closes `.6b.3` / `.6b` / `.6` — the third structured surface delivered end-to-end. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.6b.2b` | `STRUCTURED-EMISSION-EXPANSION.6b.2b — task-emit tool_matrix gate` | The repo-owned `tool_matrix --task-emit-gate`: `ScenarioSet::TaskEmitSweep` + `build_task_emit_sweep_scenarios` (comb-only `task_emit_prob=1.0` × 3 strategies) + `ModuleReport.emitted_combinational_task` SV-text detection + `saw_combinational_task_emit` fact + `MatrixReport.task_emit_gate` + early-return gap enforcement + 5 proofs + 6 fixture updates + the `test_cli` default. Banked clean `anvil-task-emit-gate-r1` (3 scenarios / 12 modules / 12 emitting a task / `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). README + USER_GUIDE + CODEBASE_ANALYSIS gate entries. Templated on `--generate-loop-gate`. Default-off / DUT byte-identical (snapshots 6/6). Closes `.6b.2`; frontier → `.6b.3`. |
| `STRUCTURED-EMISSION-EXPANSION.6b.2a` | `STRUCTURED-EMISSION-EXPANSION.6b.2a — task emit metric + introspection schema 1.10` | `Metrics::num_emitted_combinational_tasks` (= `task_emit_gates.len()`) + introspection schema MINOR bump `1.9 → 1.10` (the metric bumps; the `.6b.1` knob rode the version). MINOR is an integer ⇒ `1.9 → 1.10` (ten), not a decimal. Bumped all current-output schema refs (9 test assertions + schema doc + README + USER_GUIDE + 5 book example JSONs + the CODEBASE_ANALYSIS envelope line); historical landing attributions left intact. Lib proof; default-off / DUT byte-identical (snapshots 6/6, lib 490); end-to-end introspect default `0` / forced `39`. Pre-split `.6b.2` → `.6b.2a`/`.6b.2b`; frontier → `.6b.2b`. |
| `STRUCTURED-EMISSION-EXPANSION.6b.1` | `STRUCTURED-EMISSION-EXPANSION.6b.1 — combinational task automatic emit-projection (live surface)` | Live emitter change: `task_emit_prob` knob + `Module.task_emit_gates` + new `src/ir/task_emit.rs` gen-time mark (the function-emit candidate predicate plus exclusion of the three sibling projections) + two generator call-site rolls (after generate_loop) + `to_sv_with_modules` `task_emit_gate` accessor + `render_gate_task_decl` (body via the reused `render_gate_function_body`) + `render_gate_task_call` (the `logic <wire>__tv` var + the `always_comb` call) + the gate-assign-loop passthrough `assign <wire> = <wire>__tv;` + 11 lib proofs. Output-var + passthrough integration (the `.6a` first cut). No schema bump (default-off prob-knob precedent). Default-off / DUT byte-identical (snapshots 6/6, lib 489); forced sweep clean across Verilator `--lint-only` (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus (`anvil-te-r1/`, 5 seeds, 4–39 tasks each). Pre-split `.6b` → `.6b.1`/`.6b.2`/`.6b.3`; frontier → `.6b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.6a` | `STRUCTURED-EMISSION-EXPANSION.6a — combinational task impl design-detail` | Design-detail (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0014`'s `task` surface in the real emitter (the `to_sv_with_modules` section template; the **reuse of `render_gate_function_body`** as the task body) + the `function_emit.rs`/`generate_loop.rs` chain, resolving all five `.6a` points (output-var + passthrough integration; gen-time `Module.task_emit_gates` excluding the sibling projections; the `task automatic` decl + `always_comb` call + assign-RHS swap; `task_emit_prob` config-file knob; `num_emitted_combinational_tasks` metric schema `1.9→1.10` + `tool_matrix --task-emit-gate`/`saw_combinational_task_emit`) + the `.6b` impl shape. Split `.6` into `.6a` (done) + `.6b` (impl pending); frontier → `.6b`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.5` | `STRUCTURED-EMISSION-EXPANSION.5 — pick task surface + decision 0014` | Design/decision leaf (no source): decision `0014` picks the third structured surface — a default-off, valid-by-construction combinational `task automatic` emit-projection of a single combinational gate (the decision `0012` single-gate parallel, but a procedural `task` called from `always_comb`), over nested `generate` + `interface`/`modport`. `task` was the recorded leading candidate (decision `0013`); autonomously selected at a no-frontier boundary per the owner *"pick any tree and roll"* directive. Empirically grounded clean across Verilator `-Wall` + both Yosys + Icarus (both the direct-output and the output-var passthrough forms). `INDEX.md` row; KM card `structured-emission-third-surface-combinational-task`; tree split `.5`/`.6`/`.7+`; frontier → `.6`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.4b.3` | `STRUCTURED-EMISSION-EXPANSION.4b.3 — generate-for loop user docs` | Docs-only closeout: a `## The second surface: a generate for loop` section in `book/src/structured-emission.md` (byte-verified seed-12 before/after; the `{N{x}}` 1-bit-lane rule; wider-lane exclusion; `function_emit` mutual exclusion; `gi = gi + 1`) + the `generate_loop_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" (config-file-only knob) + KM how-to card `generate-loop-emit` (39 facts / 309 keys). Closes `.4b.3` / `.4b` / `.4` — the second structured surface delivered end-to-end. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.4b.2b` | `STRUCTURED-EMISSION-EXPANSION.4b.2b — generate-loop tool_matrix gate` | The repo-owned `tool_matrix --generate-loop-gate`: `ScenarioSet::GenerateLoopSweep` + `build_generate_loop_sweep_scenarios` (comb-only `generate_loop_emit_prob=1.0` × 3 strategies) + `ModuleReport.emitted_generate_loop` SV-text detection + `saw_generate_loop_emit` fact + early-return gap enforcement + 5 proofs + 6 fixture updates. Banked clean `anvil-generate-loop-gate-r1` (3 scenarios / 12 modules / 8 emitting a loop / `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). README + USER_GUIDE + CODEBASE_ANALYSIS gate entries. Default-off / DUT byte-identical (snapshots 6/6). Closes `.4b.2`; frontier → `.4b.3`. |
| `STRUCTURED-EMISSION-EXPANSION.4b.2a` | `STRUCTURED-EMISSION-EXPANSION.4b.2a — generate-loop emit metric + introspection schema 1.9` | `Metrics::num_emitted_generate_loops` (= `generate_loop_gates.len()`) + introspection schema MINOR bump `1.8 → 1.9` (the metric bumps; the `.4b.1` knob rode the version). Bumped all current-output schema refs (9 test assertions + schema doc + README + USER_GUIDE + 5 book example JSONs + the CODEBASE_ANALYSIS envelope line); historical landing attributions left intact. Lib proof; default-off / DUT byte-identical (snapshots 6/6, lib 478); end-to-end introspect default `0` / forced `50`. Pre-split `.4b.2` → `.4b.2a`/`.4b.2b`; frontier → `.4b.2b`. |
| `STRUCTURED-EMISSION-EXPANSION.4b.1` | `STRUCTURED-EMISSION-EXPANSION.4b.1 — generate-for loop emit-projection (live surface)` | Live emitter change: `generate_loop_emit_prob` knob + `Module.generate_loop_gates` + new `src/ir/generate_loop.rs` gen-time mark (`{N{x}}` 1-bit-lane replication candidate excluding function-emit marks) + two generator call-site rolls (after function_emit) + `to_sv_with_modules` `generate_loop_gate` accessor + `render_generate_loop_block` + the generate-block section + assign-loop inline-replication suppression + 9 lib proofs. Increment form `gi = gi + 1` (portable; `gi++` not retired). No schema bump (default-off prob-knob precedent). Default-off / DUT byte-identical (snapshots 6/6, lib 477); forced sweep clean across Verilator `--lint-only` (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus (`anvil-gl-r1/`, 5 seeds). Pre-split `.4b` → `.4b.1`/`.4b.2`/`.4b.3`; frontier → `.4b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.4a` | `STRUCTURED-EMISSION-EXPANSION.4a — generate-for loop impl design-detail` | Design-detail leaf (no source): a `DEVELOPMENT_NOTES.md` entry grounding decision `0013`'s `generate for` loop surface in the real emitter (`render_gate`'s `Concat` replication predicate `sv.rs:1159`) + the `function_emit.rs`/`soft_union.rs` gen-time-annotation precedent, resolving all five `.4a` points (selection rule = `{N{x}}` 1-bit-lane replication excluding function-emit marks; gen-time `Module.generate_loop_gates`; `genvar`/`generate for` rendering + assign suppression; `generate_loop_emit_prob` config-file-only knob; `tool_matrix --generate-loop-gate` / `saw_generate_loop_emit`) + the `.4b` impl shape. Split `.4` into `.4a` (done) + `.4b` (impl pending); frontier → `.4b`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.3` | `STRUCTURED-EMISSION-EXPANSION.3 — pick generate-for surface + decision 0013` | Design/decision leaf (no source): decision `0013` picks the second structured surface — a default-off, valid-by-construction `generate for` loop emit-projection of an existing `{N{x}}` replication (over `task` [leading future], `interface`/`modport`, `generate if`), empirically grounded clean across Verilator `-Wall` + both Yosys + Icarus. `INDEX.md` row; KM card `structured-emission-second-surface-generate-loop`; tree split `.3`/`.4`/`.5+`; frontier → `.4`. No source change; self-checks clean. |
| `STRUCTURED-EMISSION-EXPANSION.2b.2c` | `STRUCTURED-EMISSION-EXPANSION.2b.2c — combinational function emit user docs` | Docs-only closeout: new `How It Works` book chapter `book/src/structured-emission.md` (byte-verified before/after; single-gate rule; `Slice`/structured exclusions; duplicate-operand positional params; combinational-only) + `function_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth" (config-file-only knob) + KM how-to card `combinational-function-emit` (37 facts / 286 keys). Closes `.2b.2` / `.2b` / `.2` — the first structured surface delivered end-to-end. DUT byte-identical. Nothing retired. |
| `STRUCTURED-EMISSION-EXPANSION.2b.2b` | `STRUCTURED-EMISSION-EXPANSION.2b.2b — function-emit tool_matrix gate` | The repo-owned `tool_matrix --function-emit-gate`: `ScenarioSet::FunctionEmitSweep` + `build_function_emit_sweep_scenarios` (comb-only `function_emit_prob=1.0` × 3 strategies) + `ModuleReport.emitted_combinational_function` SV-text detection + `saw_combinational_function_emit` fact + early-return gap enforcement + 5 proofs. Banked clean `anvil-function-emit-gate-r1` (3 scenarios / 12 modules / 608 functions / `coverage_gaps=[]` / `12/0` Verilator + both Yosys + Icarus). Default-off / DUT byte-identical (snapshots 6/6). |
| `STRUCTURED-EMISSION-EXPANSION.2b.2a` | `STRUCTURED-EMISSION-EXPANSION.2b.2a — emit metric + introspection schema 1.8` | `Metrics::num_emitted_combinational_functions` (= `function_emit_gates.len()`) + introspection schema MINOR bump `1.7 → 1.8` (the metric bumps; the `.2b.1` knob rode the version). Bumped all current-output schema refs (tests + schema doc + README + USER_GUIDE + 5 book example JSONs + the stale `CODEBASE_ANALYSIS` envelope line). Lib proof; default-off / DUT byte-identical (snapshots 6/6). |
| `STRUCTURED-EMISSION-EXPANSION.2b.1` | `STRUCTURED-EMISSION-EXPANSION.2b.1 — combinational function automatic emit-projection (live surface)` | Live emitter change: `function_emit_prob` knob + `Module.function_emit_gates` + `src/ir/function_emit.rs` gen-time mark + two generator call-site rolls (after soft_union) + `to_sv_with_modules` `<wire>__f` `function automatic` decl/positional-body/call rendering + 9 lib proofs. `Slice` excluded from the first cut (`-Wall UNUSEDSIGNAL` on a full-width param; still emitted inline, nothing retired). No schema bump (default-off prob-knob precedent). Default-off / DUT byte-identical (snapshots 6/6); forced sweep clean across Verilator + both Yosys + Icarus (`anvil-fe-r2/`). |
| `STRUCTURED-EMISSION-EXPANSION.2a` | `STRUCTURED-EMISSION-EXPANSION.2a — combinational function impl design-detail` | Design-detail (no source): pinned the first-cut single-gate "operand function" (minimal cone ⇒ zero sharing hazard), the gen-time `annotate_function_emit_gates` + `Module.function_emit_gates` annotation (the `soft_union.rs` precedent), the `function automatic` decl/positional-body/call rendering, the `function_emit_prob` knob, and the downstream gate. Pre-split `.2b` → `.2b.1`/`.2b.2`. |
| `STRUCTURED-EMISSION-EXPANSION.1` | `STRUCTURED-EMISSION-EXPANSION.1 — activate lane + decision 0012` | Decision `0012`: the first structured surface is a default-off, valid-by-construction combinational `function automatic` emit-projection of an existing cone (over interface/modport + nested generate). Activated the lane by owner directive; split `.1`/`.2`/future; pre-split `.2` → `.2a`/`.2b`. No source change. |
| `STRUCTURED-EMISSION-EXPANSION` | `SV-VERSION-TARGETING.1 — open SV-version lane + decision 0009` | Registered `proposed` alongside the activated `SV-VERSION-TARGETING` lane. |

## Changelog

- `2026-06-23`: **`.19b.2a` landed — the ninth-surface metric + introspection schema bump
  (`1.16 → 1.17`).** `Metrics::num_emitted_casez_mux_if_chains` (`= m.casez_mux_if_gates.len()`,
  `#[serde(default)]`, exact because static-selector `CasezMux` are excluded) + the
  `metrics_count_emitted_casez_mux_if_chains` lib proof ⇒ introspection `SCHEMA_VERSION` `"1.16"
  → "1.17"` across all current-output refs (`introspect/mod.rs` const + doc-comment history + 3
  assertions; 8 `mcp/mod.rs` assertions; `docs/AGENT_INTROSPECTION_SCHEMA.md` current-version ×3
  + a new `1.16→1.17` changelog entry; README envelope ×2 + USER_GUIDE envelope ×1 +
  `CODEBASE_ANALYSIS.md` envelope), with per-metric `@ 1.16` landing attributions intact and the
  5 book `agent-mcp.md` example JSONs deferred to `.19b.3` (the `.17b.2a`/`.17b.3` precedent). The
  metric BUMPS the schema (new derived `Metrics` field) whereas the `.19b.1` knob rode the
  version. `cargo test --lib` 635→636; snapshots 6/6 byte-identical; clippy `-D warnings` + fmt
  clean; live `--introspect` `1.17` + metric `0` default (seed 2) / `1` forced (seed 4).
  Default-off / DUT byte-identical. Frontier → `.19b.2b`.

- `2026-06-23`: **`.19b.1` landed — the LIVE ninth structured surface.** The procedural
  `always_comb` `if`/`else if` **masked** priority-chain emit-projection of a dynamic-selector
  `CasezMux` gate (decision `0029`) goes live behind the opt-in `casez_mux_if_emit_prob` knob.
  New `src/ir/casez_mux_if_emit.rs` (`annotate_casez_mux_if_gates` — the `GateOp::CasezMux`
  predicate requiring a non-`Constant` selector + `operands.len() >= 4`, excluding `CaseMux` +
  `case_mux_if` + all sibling marks, run **last** after `case_mux_if`; 9 lib proofs) +
  `Module.casez_mux_if_gates: BTreeSet<NodeId>` + `ir/mod.rs` registration +
  `Config::casez_mux_if_emit_prob` + `--casez-mux-if-emit-prob` flag + two guarded `gen/mod.rs`
  rolls + the `emit/sv.rs` `GateOp::CasezMux` body branch (`casez…endcase` → masked
  `if`/`else if`: per arm `care_mask = ~wildcard_mask & sel_mask`, `value_masked =
  pattern_value & care_mask` via the existing `constant_value`/`bitmask` helpers, emitting
  `(sel & SW'h{care}) == SW'h{val}` + trailing `else W'h0`; **no `__cv`**) + the `:769`
  trailing-default suppression tweak. Implemented exactly per `.19a`. No metric/schema bump
  (the `.19b.2` metric bumps `1.16 → 1.17`; the knob rides the version). `cargo test --lib`
  626→635 (9 new proofs); snapshots 6/6 byte-identical; clippy `-D warnings` + fmt clean.
  Forced `casez_mux_if_emit_prob=1.0` sweep (`scratchpad/sweep19`, 6 seeds): every `casez`
  block → a masked chain (0 residual `casez`); Verilator `-Wall` Δ=0 vs OFF (2012/2017/2023);
  both Yosys modes + Icarus clean; ON-vs-OFF sim-equiv (seed 1 8/8 + seed 4 128/128).
  Default-off / DUT byte-identical. Frontier → `.19b.2`.

- `2026-06-23`: **`.19a` landed — the ninth-surface impl design-detail (no source change).**
  A `DEVELOPMENT_NOTES.md` entry grounding decision `0029` in a fresh read of the real code
  and pinning all `.19b` impl points: the dynamic-selector `CasezMux` candidate predicate
  (`operands[0]` not a `Node::Constant`, `len >= 4`; `CaseMux` + `case_mux_if`/sibling marks +
  `param_env` excluded); the `Module.casez_mux_if_gates: BTreeSet<NodeId>` carrier; the
  **in-place** `emit/sv.rs` `CasezMux` body branch computing per-arm `care_mask =
  !wildcard_mask & sel_mask` + `value_masked = pattern_value & care_mask` from the arm's
  `(value, mask)` constants (the existing `constant_value`/`bitmask` helpers) and emitting
  `(sel & SW'h{care}) == SW'h{val}` chained + trailing `else W'h0` — **no `__cv`** (a
  `CasezMux` is already an `always_comb` var) — plus the `:769` trailing-default suppression
  tweak; run `annotate_casez_mux_if_gates` last; the `casez_mux_if_emit_prob` knob/flag; the
  `num_emitted_casez_mux_if_chains` metric (schema `1.16 → 1.17`, exact); the metric-keyed
  `--casez-mux-if-gate` / `saw_casez_mux_if_emit` gate + a focus config zeroing both
  `comb_mux_prob` and `case_mux_prob` (both roll before `casez_mux` in `cone.rs`); the
  byte-identical/RNG argument. Records the empirical form selection (`sel ==? pattern`
  DISQUALIFIED — Yosys rejects `==?`; the masked-AND form ships) + the `.19b` proof plan
  (~9 lib proofs + the live source shape). Frontier → `.19b.1`. No source change ⇒ DUT
  byte-identical.

- `2026-06-23`: **`.18` landed — picked the NINTH structured surface (decision `0029`).**
  A procedural `always_comb` `if`/`else if` **masked** priority-chain emit-projection of a
  wildcard `CasezMux` gate: the parallel `casez (sel) … default` is re-expressed as a chain
  of masked equality tests `(sel & care_mask) == value_masked` (the existing
  `metrics.rs`/`compact.rs` `care_mask = (~wildcard_mask) & sel_mask` idiom) writing the
  gate's existing `always_comb`-written `logic` var, **no `__cv` passthrough**. Generalizes
  the eighth surface's bare-equality `CaseMux` chain (decision `0028`). A fresh empirical
  probe DISQUALIFIED the concise `sel ==? pattern` form (Yosys `0.64` rejects `==?` in both
  repo modes) and proved the lowered masked-AND form clean across Verilator `-Wall`
  2012/2017/2023 + both Yosys modes + Icarus, exhaustively sim-equivalent to the `casez`
  (128/128 disjoint + 128/128 overlapping-priority, 0 mismatches). Own
  `casez_mux_if_emit_prob` knob + `num_emitted_casez_mux_if_chains` metric (schema `1.16 →
  1.17` at impl) + metric-keyed `--casez-mux-if-gate` / `saw_casez_mux_if_emit`. Decision
  `0029` + `INDEX.md` row + regenerated `KNOWLEDGE_MAP.md`; parent-node summary brought
  current; `docs/TASK_TREE.md` row updated. DOCS-ONLY ⇒ DUT byte-identical. Frontier →
  `.19` (impl, pre-split `.19a`/`.19b`).

- `2026-06-23`: **`.17b.2a` landed — the eighth-surface metric + introspection schema
  bump (`1.15 → 1.16`).** `Metrics::num_emitted_case_mux_if_chains` (`=
  m.case_mux_if_gates.len()`, `#[serde(default)]`) + a lib proof ⇒ introspection
  `SCHEMA_VERSION` `"1.15" → "1.16"` across all current-output refs (`introspect/mod.rs`
  const + doc-comment + 3 assertions; 8 `mcp/mod.rs` assertions;
  `docs/AGENT_INTROSPECTION_SCHEMA.md` current-version ×3 + a new `1.15→1.16` changelog
  entry; README ×2 + USER_GUIDE ×1 + `CODEBASE_ANALYSIS.md` envelope refs), with the
  historical `num_emitted_mux_if_blocks @ 1.15` landing attributions left intact and the
  book example JSONs deferred to `.17b.3` (the `.15b.2`/`.15b.3` precedent). The metric is
  **exact** — the annotation pass excludes constant-selector `CaseMux`, so every counted
  gate emits exactly one chain. `cargo check`/`clippy -D warnings`/`fmt` clean; `cargo test
  --lib` 625→**626** (the new `metrics_count_emitted_case_mux_if_chains` proof; all
  introspect + mcp `schema_version` assertions green at `"1.16"`); snapshots **6/6
  byte-identical** (default-off — the metric is a post-hoc RTL-invisible count). Live
  `--introspect`: schema `1.16` + `num_emitted_case_mux_if_chains` `0` default (seed 42) /
  `53` forced (seed 2). Default-off / DUT byte-identical. `.17b.2` pre-split → `.17b.2a`
  (this) + `.17b.2b` (the repo-owned `tool_matrix --case-mux-if-gate`); frontier →
  `.17b.2b`. The lane stays `active`.
- `2026-06-22`: **`.17b.1` landed — the LIVE eighth structured surface (the first source
  change of the eighth surface).** The procedural `always_comb` `if`/`else if` **priority
  chain** emit-projection of a dynamic-selector `CaseMux` gate (decision `0028`) goes live
  behind the opt-in `case_mux_if_emit_prob` knob: new `src/ir/case_mux_if_emit.rs`
  (`annotate_case_mux_if_gates` — the dynamic-selector `CaseMux` predicate `operands[0]`
  not a `Node::Constant`, excluding `CasezMux` + all sibling marks, run **last**; 9 lib
  proofs) + `Module.case_mux_if_gates: BTreeSet<NodeId>` + `ir/mod.rs` registration +
  `Config::case_mux_if_emit_prob` + `--case-mux-if-emit-prob` flag + two guarded
  `gen/mod.rs` rolls (after `mux_if`, single + design) + the `emit/sv.rs` structured-case
  body branch (the `GateOp::CaseMux` arm renders the `if`/`else if` chain over the same
  operand refs + `W'h0` default when marked; the parallel `case`/`endcase` is suppressed
  via the `!contains(...)` tail guard). Implemented exactly per the `.17a` design (no
  deviations). **Simpler than the seventh surface** — a `CaseMux` is already an
  `always_comb`-written `logic` var, so no `<g>__cv` output-var + passthrough, only the
  block body swaps. No metric/schema bump (the `.17b.2` metric bumps `1.15 → 1.16`; the
  knob rides the version). `cargo check`/`clippy -D warnings`/`fmt --check` clean;
  `cargo test --lib` 616→**625** (9 new proofs incl. the constant-selector exclusion + the
  end-to-end emit proof); `--bin tool_matrix` **89** (unaffected); snapshots **6/6
  byte-identical** (default-off). Forced `case_mux_if_emit_prob=1.0` sweep
  (`scratchpad/probe8/`, seed 2: 7 `CaseMux` → 7 chains / 14 `else if` / 0 residual
  `case`): Verilator `-Wall` **Δ=0 vs OFF** (2012/2017/2023) + both Yosys modes + Icarus
  clean; generated-RTL ON-vs-OFF **sim-equiv over 20000 vectors** (`GEN-RTL SIM-EQUIV
  OK`). `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated. Default-off / DUT
  byte-identical. Pre-split `.17b` → `.17b.1`/`.17b.2`/`.17b.3`; frontier → `.17b.2`
  (the metric + the repo-owned `--case-mux-if-gate`). The lane stays `active`.
- `2026-06-22`: **`.17a` landed — the eighth-surface impl design-detail (no source
  change).** A `DEVELOPMENT_NOTES.md` entry grounds decision `0028` in a fresh read of the
  real code and pins all seven impl points for the `CaseMux` → `if`/`else if`
  priority-chain surface. The pass mirrors `src/ir/mux_if_emit.rs` but is **simpler**: a
  `CaseMux` is already an `always_comb`-written `logic` var, so there is **no** `<g>__cv`
  output-var + passthrough — only the `always_comb` body swaps `case…endcase` →
  `if…else if`. Resolved: (0) the candidate is a **dynamic-selector** `CaseMux`
  (`operands[0]` not a `Node::Constant` — the inverse of `render_static_structured_gate`'s
  `CaseMux` static-collapse test `constant_value(operands[0]).is_some()`; checked locally
  in `ir/`), excluding `CasezMux` (its `casez` `?`-wildcards need a masked comparison — the
  follow-up) + sibling marks (vacuous) + `param_env`; (1) `Module.case_mux_if_gates:
  BTreeSet<NodeId>`; (2) the in-place emitter body branch reusing the same operand refs +
  `W'h0` default; (3) run `annotate_case_mux_if_gates` last (eighth guarded `gen/mod.rs`
  call site after `mux_if`); (4) `case_mux_if_emit_prob` knob + `--case-mux-if-emit-prob`
  flag mirroring `mux_if_emit_prob`'s six `config.rs` touch points; (5)
  `num_emitted_case_mux_if_chains` metric (schema `1.15 → 1.16`) — exact because static
  selectors are excluded; (6) the **metric-keyed** `--case-mux-if-gate` /
  `saw_case_mux_if_emit` gate (no new text token — more robust than scanning `if(==)`
  which FSM decode blocks also contain) + a `case_mux_prob`-biased focus config; (7) the
  byte-identical/RNG argument. `.17b` proof plan (~8 lib proofs + snapshots 6/6 + forced
  ON-vs-OFF sweep Δ=0 + sim-equiv) + the `.17b.1`/`.17b.2`/`.17b.3` pre-split + rejected
  alternatives recorded. `check_doctrines` (4) + `check_knowledge_map` +
  `check_memory_architecture` + `mdbook build` green; no `src/` touched ⇒ DUT
  byte-identical (the `.15b.2` bank holds). `.17` split → `.17a` (done) + `.17b` (impl
  pending); frontier → `.17b.1`. The lane stays `active`.
- `2026-06-22`: **`.16` landed — picked the EIGHTH structured surface (design/decision
  leaf, no source change).** Decision `0028` picks a default-off, valid-by-construction
  procedural `always_comb` `if`/`else if` **priority chain** emit-projection of a
  `CaseMux` gate (the N-way selection it renders today as a parallel `case (sel) …
  default` statement) — the recorded decision-`0027` follow-up. It is genuinely distinct
  from the seventh surface (the N-way `CaseMux` chain vs the single 2:1 `Mux`
  conditional; `GateOp::CaseMux` vs `GateOp::Mux`) and from the existing `case` render
  (sequential-priority `if`/`else if` vs parallel-match `case`). Simpler than the
  seventh surface: a `CaseMux` is **already** an `always_comb`-written `logic` var, so
  **no** `<g>__cv` output var + passthrough is needed — only the `always_comb` body swaps
  `case…endcase` → `if…else`. Candidate = a dynamic-selector `CaseMux`
  (`render_static_structured_gate` returns `None`); `CasezMux` (its `casez` wildcards
  need a masked comparison) is the recorded follow-up. Own `case_mux_if_emit_prob` knob +
  `num_emitted_case_mux_if_chains` metric (schema `1.15 → 1.16` at impl) +
  `--case-mux-if-gate` / `saw_case_mux_if_emit` (keyed on the metric `> 0` — no new text
  token). Chosen over nested/multi-level `generate` (no by-construction source) and
  `interface`/`modport` (empirically disqualified since `.7`). **Fresh empirical probe**
  this session (`scratchpad/probe8/`): Verilator `-Wall` 2012/2017/2023 + Yosys both
  modes (32 cells, no warnings) + Icarus + iverilog `vvp` sim-equiv to the parallel
  `case` over 20000 vectors + an exhaustive selector sweep (`EQUIV OK`). `INDEX.md` row +
  `KNOWLEDGE_MAP.md` regenerated; the stale parent `.15`/`.15b` flipped `active`→`done`
  (children all done; the `.5`/`.6`/`.6b`/`.13` closed-parent convention); ROADMAP
  owner-directed-lane #2 + `docs/TASK_TREE.md` row updated. `mdbook build` +
  `check_doctrines` (4) + `check_knowledge_map` + `check_memory_architecture` green; no
  `src/` touched ⇒ DUT byte-identical. Split `.16` (design) + `.17` (impl, pre-split
  `.17a`/`.17b`) + future `.18+`; frontier → `.17`. The lane stays `active`.
- `2026-06-22`: **`.15b.3` landed — the seventh-surface user docs; `.15b` / `.15`
  close; SEVEN structured surfaces delivered end-to-end.** Docs-only ⇒ DUT
  byte-identical: a `book/src/structured-emission.md` "## The seventh surface: a
  procedural `if`/`else`" section (byte-verified seed-1 before/after — two muxes →
  two `<wire>__cv` `always_comb` `if`/`else` blocks + passthrough) + the
  `mux_if_emit_prob` entry in `book/src/knobs.md` + `USER_GUIDE.md` + README
  "Current CLI truth" + the `--mux-if-gate` entry in USER_GUIDE + README + the
  deferred book example-JSON `schema_version` `1.14 → 1.15` refresh
  (`api-tools.md` ×3, `agent-mcp.md` ×1) + the `docs/knowledge/mux-if-emit.md` KM
  how-to card (regenerated `KNOWLEDGE_MAP.md`). `ROADMAP.md` structured-emission lane
  updated (seventh surface delivered; lane at no-current-frontier). `mdbook build` +
  `check_knowledge_map` + `check_memory_architecture` green; `cargo test --test
  book_examples` 3/3 (the new "Reproducing it" bash block is `book-test: skip`). The
  lane returns to a no-frontier boundary; `.16+` (N-way `CaseMux` → `if`/`else if`,
  nested/multi-level `generate`, `interface`/`modport`) PNT-selected next. None
  retired.
- `2026-06-22`: **`.15b.2` landed — the seventh-surface metric + repo-owned gate.**
  `Metrics::num_emitted_mux_if_blocks` (`= m.mux_if_gates.len()`, `#[serde(default)]`)
  in `metrics::compute()` + the `metrics_count_emitted_mux_if_blocks` lib proof ⇒
  introspection `SCHEMA_VERSION` `1.14 → 1.15` (bumped across all current-output refs:
  `introspect/mod.rs` const + doc-comment + 3 lib assertions, 8 `mcp/mod.rs`
  assertions, `docs/AGENT_INTROSPECTION_SCHEMA.md` §7 current-version statements + a new
  `1.14 → 1.15` changelog entry, README ×2 + USER_GUIDE ×1 + `CODEBASE_ANALYSIS.md`
  envelope refs; the `num_emitted_multi_output_tasks @ 1.14` historical attributions
  left intact; book example JSONs deferred to `.15b.3` per the `.12b.2a`/`.12b.3`
  precedent). Repo-owned `tool_matrix --mux-if-gate` (`ScenarioSet::MuxIfSweep` + a
  Mux-biased `mux_if_focus_config` [comb-only, `mux_if_emit_prob=1.0`,
  `comb_mux_prob=0.9` + `comb_mux_encoding_prob=1.0` forcing the encoded
  chained-ternary path that builds plain `GateOp::Mux` gates] × the three strategies
  + `ModuleReport.emitted_mux_if` [`__cv` detection] + `CoverageSummary.saw_mux_if_emit`
  + merge + `MatrixReport.mux_if_gate` + run-plan units/fail-on-gap + mutual-exclusion +
  select/build dispatch + summarize block + early-return gap arm + slug arms + 5
  cargo-portable proofs + 8 fixture extensions), templated on `--multi-output-task-gate`.
  `cargo check/clippy(-D warnings)/fmt` clean; `cargo test --lib` **616** (615 + 1) / 2
  ignored; `cargo test --bin tool_matrix` **89** (84 + 5) / 1 ignored; snapshots **6/6
  byte-identical** (default-off). Banked clean `anvil-mux-if-gate-r1`
  (`--yosys-mode both --iverilog-compile`): 3 scenarios, 12 modules, `coverage_gaps=[]`,
  `saw_mux_if_emit=true`, 12/12 emit a `__cv` block / 215 total
  `num_emitted_mux_if_blocks`, Verilator 12/0 + both Yosys 12/0 + Icarus 12/0, gate exit
  0. Default-off / DUT byte-identical. Frontier → `.15b.3` (user docs).
- `2026-06-22`: **`.15b.1` landed — the LIVE seventh structured surface (the first
  source change). The procedural `always_comb` `if`/`else` emit-projection of a 2:1
  `Mux` gate (decision `0027`) goes live** behind the opt-in `mux_if_emit_prob` knob:
  new `src/ir/mux_if_emit.rs` (`annotate_mux_if_gates` — the `GateOp::Mux` candidate
  predicate excluding all six sibling marks, run last; 10 lib proofs) +
  `Module.mux_if_gates: BTreeSet<NodeId>` + `ir/mod.rs` registration + the
  `mux_if_emit_prob` knob/flag + two guarded `gen/mod.rs` rolls (after `cone_function`,
  single + design) + the `emit/sv.rs` procedural-block section (`logic [w-1:0]
  <name>__cv;` + the `always_comb if/else`, operand refs via `node_ref`) + the
  gate-assign-loop `<name>__cv` passthrough. Implemented exactly per `.15a` (no
  deviations); `CODEBASE_ANALYSIS.md` + `DEVELOPMENT_NOTES.md` updated. No
  metric/schema bump (the `.15b.2` metric bumps `1.14→1.15`; the knob rides the
  version). Default-off / DUT byte-identical (`cargo check`/`clippy`/`fmt` clean,
  `cargo test --lib` 605→615 incl. 10 new proofs, snapshots 6/6). Forced
  `mux_if_emit_prob=1.0` sweep (`anvil-muxif-genproof.*`, 5 seeds): every plain
  mux (121–195/seed) → `__cv`, Verilator `-Wall` Δ=0 vs OFF + both Yosys modes (no
  warnings) + Icarus clean; comb-only ON-vs-OFF iverilog sim-equiv over 20000
  vectors. Pre-split `.15b` → `.15b.1` (done) + `.15b.2` (metric + `--mux-if-gate`) +
  `.15b.3` (docs); frontier → `.15b.2`.
- `2026-06-22`: **`.15a` landed — the seventh-surface impl design-detail (no source):
  a `DEVELOPMENT_NOTES.md` entry grounding decision `0027` in the real
  `task_emit.rs` / `sv.rs` / `gen/mod.rs` / `config.rs` / `types.rs` and resolving
  all seven impl points** (the `GateOp::Mux` candidate predicate excluding the six
  sibling marks since the pass runs last; `Module.mux_if_gates: BTreeSet<NodeId>`;
  the emitter `always_comb if/else` `<name>__cv` block + the gate-assign-loop
  passthrough; run `annotate_mux_if_gates` last ⇒ no other pass changes; the
  `mux_if_emit_prob` knob + flag; the `num_emitted_mux_if_blocks` metric schema
  `1.14→1.15`; the `--mux-if-gate` gate + `saw_mux_if_emit` + calibration; the
  byte-identical/RNG argument). Pre-split `.15` → `.15a` (done) + `.15b` (impl,
  pre-split `.15b.1`/`.15b.2`/`.15b.3`); frontier → `.15b.1`. `check_doctrines` +
  `check_knowledge_map` + `check_memory_architecture` + `mdbook build` green. No
  source change; DUT byte-identical.
- `2026-06-22`: **`.14` landed — picked the SEVENTH structured surface (a procedural
  `always_comb` `if`/`else` emit-projection of a `Mux` gate, decision `0027`)
  autonomously at the no-frontier boundary per `feedback_pick_and_roll_at_no_frontier`;
  design/decision leaf, no source change; frontier → `.15` (impl, pre-split
  `.15a`/`.15b`).** The 2:1 `Mux` (rendered today as the `(sel)?(a):(b)` ternary) is
  projected into a procedural conditional writing a per-gate `<wire>__cv` output var
  with the existing net driven by a passthrough `assign` — the first
  procedural-`if`/`else` construct in the lane (none of the six delivered surfaces
  emits a procedural conditional); reuses the decision-`0014` single-gate-task
  output-var + passthrough mechanism. Fresh probe (`anvil-ifelse-probe.*`):
  Verilator `-Wall` 2012/2017/2023 + both Yosys modes (no warnings) + Icarus clean,
  iverilog `vvp` sim-equiv to the inline ternary over 20000 vectors. Own
  `mux_if_emit_prob` knob + `num_emitted_mux_if_blocks` metric (schema `1.14 → 1.15`
  at impl) + `--mux-if-gate` / `saw_mux_if_emit` (`__cv` detection); the N-way
  `CaseMux` → `if`/`else if` priority chain recorded `.16+`. Decision `0027` +
  `INDEX.md` row + ROADMAP owner-directed-lane #2 + `docs/TASK_TREE.md` row. `mdbook
  build` + `check_doctrines` + `check_knowledge_map` + `check_memory_architecture`
  green. Default-off / DUT byte-identical. Nothing retired.
- `2026-06-22`: **`.13c` landed — the user-facing docs closeout of the first
  *deepening* of the sixth surface (wider `k>2` multi-output `task automatic`
  groups); `.13c` / `.13` all close — the deepening is delivered end-to-end and the
  lane returns to no current frontier (open-ended; future surfaces `.14+`).**
  Docs-only / DUT byte-identical: `book/src/structured-emission.md` — the
  sixth-surface intro reframed (co-supported pair → co-supported group `k>=2`, up to
  8) + a new `### Wider groups (k > 2)` subsection with a **real seed-22 three-member
  task** (`shr_0`/`mux_0`/`mux_1`; the shared select `a0` feeds both `o1` and `o2`,
  `a2` feeds both `o0` and `o1`) + the connected-co-support / all-member-independence
  rules + the 8-member cap + the Δ=0/sim-equiv note; the "What gets wrapped" + "How
  anvil proves it" bullets generalized pair → group (k=3 in the gate bank + new
  library proofs at every size). The `multi_output_task_emit_prob` knob entry
  updated in `book/src/knobs.md` / `USER_GUIDE.md` / README "Current CLI truth". The
  KM card `docs/knowledge/multi-output-task-emit.md` refreshed (title + 4 new answers
  incl. "can a multi-output task have more than two outputs" / the group-size cap /
  "connected co-support", evidence, body pair → `k>=2` greedy extension + cap, bank →
  `anvil-mo-k3-gate-r1`); `KNOWLEDGE_MAP.md` regenerated (64 facts / 589 → 593
  keys). No decision-`0025` mutation (the ADR already records the `.13` follow-up;
  the tree Decisions section cross-refs). `mdbook build` + `check_knowledge_map` +
  `check_memory_architecture` + `cargo test --test book_examples` 3/3 green. No
  `src/` touched ⇒ cargo unaffected.
- `2026-06-22`: **`.13b` landed — the LIVE `k>2` widening of the sixth surface (the
  multi-output combinational `task automatic`).** The whole change is in
  `src/ir/multi_output_task_emit.rs`: a `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`
  + two helpers (`connected_co_support` = shares a non-constant operand with at
  least one current member; `independent_of_all` = mutually fan-in-independent with
  every current member) + the partner loop rewritten from "find the first partner
  and break" to "greedily admit every eligible ungrouped higher-`NodeId` candidate
  up to the cap" (a group forms iff `>= 1` partner ⇒ `k=2` is the exact subset).
  **No emitter / config / metric / schema / knob change** — the emitter was already
  written k-agnostic, confirmed by the new 3-output emit proof. 5 new k>2 lib proofs
  + all 10 existing pair proofs green (15 total); doc comments + `CODEBASE_ANALYSIS.md`
  brought current (pair → `k>=2`); a `DEVELOPMENT_NOTES.md` impl-time note.
  Default-off / DUT byte-identical (`cargo test --lib` 600→605, snapshots 6/6 — the
  default `0.0` path never calls the pass). Gate re-bank `anvil-mo-k3-gate-r1`
  `coverage_gaps = []` / `saw_multi_output_task_emit = true` / `12/0` Verilator +
  both Yosys + Icarus with a **k=3 group** present; forced sweep seed 22 emits a
  genuine k=3 task `shr_0__mt(o0,o1,o2,…)`, Verilator `-Wall` **Δ=0 vs OFF** + iverilog
  **sim-equiv over 20000 vectors**. Frontier → `.13c` (user docs).
- `2026-06-22`: **`.13a` landed — the design-detail for the first *deepening* of
  the sixth surface: widen the multi-output `task automatic` group from the
  first-cut pair (`k=2`) to a bounded `k>2` (the recorded `.13` follow-up of
  decision `0025`).** Docs-only / no source: a `DEVELOPMENT_NOTES.md` design-detail
  entry that (after a fresh read) confirms the **emitter is already k-agnostic**
  (`multi_output_task_params` / `render_multi_output_task_decl` /
  `render_multi_output_task_call` iterate `members` of any length; the carrier is
  `BTreeMap<NodeId,Vec<NodeId>>`), so the **only `.13b` source change** is widening
  `annotate_multi_output_task_groups`. Pins the greedy group-extension (keep the
  per-leader inline `gen_bool(prob)` roll; collect all eligible partners up to a
  cap), **connected co-support** (shares a non-constant operand with at least one
  current member — leader-anchored star rejected), **generalized mutual fan-in
  independence** with all current members (inductively maintained ⇒ cycle-free at
  any `k`), a named `const MAX_MULTI_OUTPUT_TASK_GROUP_MEMBERS = 8`, the
  **no-new-knob / no-new-metric / no-schema-bump** decision (the metric counts
  groups), and the byte-identical/RNG argument (default `0.0` ⇒ the pass is not
  called; `prob=1.0` `gen_bool(1.0)` short-circuits ⇒ zero RNG draws). `.13b` proof
  plan + rejected alternatives recorded. Tree/`docs/TASK_TREE.md` registered `.13`/
  `.13a`/`.13b`/`.13c`; frontier → `.13b`. `check_memory_architecture` +
  `check_knowledge_map` + `mdbook build` ✅; no `src/` ⇒ cargo unaffected.
- `2026-06-22`: **`.12b.3` landed — the multi-output task user-facing docs; `.12b.3`
  / `.12b` / `.12` all close — the SIXTH structured surface (decision `0025`) is
  delivered end-to-end; the lane returns to no current frontier (open-ended).**
  Docs-only / DUT byte-identical: a `## The sixth surface: a multi-output task
  automatic` section in `book/src/structured-emission.md` (byte-verified seed-3
  before/after — the inline `xor_0 = i_1 ^ i_2; not_0 = ~i_2;` pair becomes one
  `task automatic xor_0__mt(...)` where the shared `i_2` is the single formal `a1`
  feeding both outputs — the co-supported sink; the shared-non-constant-operand +
  fan-in-independence rules; members keep their wires; the metric @ schema `1.14` +
  the `--multi-output-task-gate`; a skip-sentinelled repro) + the
  `multi_output_task_emit_prob` knob entry in `book/src/knobs.md` / `USER_GUIDE.md` /
  README "Current CLI truth" + the KM how-to card `multi-output-task-emit`
  (cross-linked to decision `0025`, with a working reverify; KM 61→62 facts /
  551→565 keys) + the deferred `book/src/{api-tools,agent-mcp,api-introspection,
  api-reference}.md` example-JSON `schema_version` `1.13 → 1.14` refresh (the
  historical `num_mealy_fsm_modules @ 1.13` refs in sequential.md/knobs.md stay).
  `mdbook build` + `check_knowledge_map` + `check_memory_architecture` +
  `cargo test --test book_examples` 3/3 green; the book before/after is
  byte-verified against `anvil --seed 3` output and downstream-clean.
  **SIX structured surfaces delivered end-to-end.**

- `2026-06-22`: **`.12b.2b` landed — the repo-owned `tool_matrix
  --multi-output-task-gate`; `.12b.2b` / `.12b.2` close; frontier → `.12b.3`.**
  Templated on `--cone-function-gate`: `src/bin/tool_matrix.rs` gains
  `--multi-output-task-gate` + `ScenarioSet::MultiOutputTaskSweep` +
  `build_multi_output_task_sweep_scenarios`/`multi_output_task_focus_config`
  (comb-only `multi_output_task_emit_prob=1.0` × 3 construction strategies;
  node-id + e-graph; high `terminal_reuse_prob=0.6` + shallow `max_depth=2` +
  `min_outputs>=2` so co-supported fan-in-independent sibling pairs exist) +
  `ModuleReport.emitted_multi_output_task` (`prepared.sv_text.contains("__mt(")`,
  distinct from the single-gate `__t(` and the cone `__cf(`) +
  `CoverageSummary.saw_multi_output_task_emit` (lit on Verilator success + Yosys
  clean) + `MatrixReport.multi_output_task_gate` + the merge + the early-return gap
  arm + the units floor + the mutual-exclusion + 5 cargo-portable proofs + the 8
  ModuleReport + 1 Cli fixture updates + README/USER_GUIDE/CODEBASE gate entries.
  **Banked clean** `anvil-multi-output-task-gate-r1` (3 scenarios / 12 modules
  / 6 emitting a multi-output task / `coverage_gaps = []` /
  `saw_multi_output_task_emit = true` / `12/0` Verilator + both Yosys modes +
  Icarus compile). `cargo test --bin tool_matrix` 84 + snapshots 6/6 byte-identical.
  Default-off / DUT byte-identical.

- `2026-06-22`: **`.12b.2a` landed — the multi-output task metric + introspection
  schema `1.13 → 1.14`; `.12b.2` split into `.12b.2a` (done) + `.12b.2b` (the
  `tool_matrix` gate); frontier → `.12b.2b`.** `Metrics::num_emitted_multi_output_tasks`
  (`= m.multi_output_task_groups.len()`, `#[serde(default)]`) in `metrics::compute()`
  + a lib proof; surfaced in introspection `module_metrics` ⇒ `SCHEMA_VERSION`
  `1.13 → 1.14` (the new derived metric bumps; the `.12b.1` knob rode the version).
  Bumped all current-output schema refs (the doc comment + the `SCHEMA_VERSION`
  const + the 3 introspect + 8 mcp `schema_version` assertions + the schema doc's
  `1.13→1.14` changelog/defines/early-example/checklist + README + USER_GUIDE
  current refs + the `CODEBASE_ANALYSIS.md` envelope line — brought current from a
  drifted "1.12" to "1.14" with the missing `1.12→1.13`/`1.13→1.14` list entries
  added); historical "landed at schema X" attributions left intact; the book/src
  example JSON `schema_version` refresh is deferred to `.12b.3` (the Mealy
  `.2b.2a`/`.2b.3` precedent). `cargo test --lib` 600 + snapshots 6/6 byte-identical;
  end-to-end `--introspect` default `0` / forced `1` at schema `1.14`. Default-off /
  DUT byte-identical.

- `2026-06-22`: **`.12b.1` landed — the multi-output combinational `task automatic`
  LIVE surface (the FIRST source change of the sixth surface); `.12b` split into
  `.12b.1` (done) + `.12b.2` (metric+gate) + `.12b.3` (docs); frontier → `.12b.2`.**
  Live emitter change implementing decision `0025` per the `.12a` design:
  `Config::multi_output_task_emit_prob` (default `0.0`) + the
  `--multi-output-task-emit-prob` CLI flag + `Module.multi_output_task_groups:
  BTreeMap<NodeId, Vec<NodeId>>` + new `src/ir/multi_output_task_emit.rs`
  (`annotate_multi_output_task_groups`: one `gen_bool(prob)` roll per ungrouped
  leader, paired with the next ungrouped candidate sharing a non-constant operand
  and mutually fan-in-independent via the `in_fanin` bounded backward DFS) +
  `src/ir/mod.rs` registration + two guarded `gen/mod.rs` rolls (after `task_emit`,
  before `cone_function`) + `cone_function_emit::sibling_marked` extended to exclude
  multi-output members + the `src/emit/sv.rs` decl/call section
  (`render_multi_output_task_decl`/`render_multi_output_task_call`/`multi_output_task_params`,
  the deduplicated-formal body reusing `render_cone_gate_expr` with an **empty
  `interior_set`**) + the per-gate passthrough `assign <m> = <m>__mtv;` (members
  keep their module wires — co-equal roots, no use-count rule) + 11 lib proofs.
  Two notes: the cone primitives composed for free (the `feedback_full_factorization`
  reuse the ADR predicted); members keep their wires. No metric / no schema bump
  (the metric + schema `1.13 → 1.14` land at `.12b.2`; the knob rides the version —
  the `.10b.1`/`.6b.1` precedent). Default-off / DUT byte-identical (`cargo test
  --lib` 589→599, snapshots 6/6). Forced `multi_output_task_emit_prob=1.0` sweep
  (`anvil-mo-sweep/`, 4 seeds): `__mt(` fires 4/5, Verilator `-Wall` Δ=0 vs
  OFF (2012/2017/2023) + Yosys both modes + Icarus clean, seed-7 exhaustively
  sim-equivalent to the inline reference (all 128 inputs).

- `2026-06-22`: **`.12a` landed — the multi-output task impl design-detail; `.12`
  split into `.12a` (done) + `.12b` (impl pending, pre-split `.12b.1`/`.12b.2`/`.12b.3`);
  frontier → `.12b`.** Design-detail leaf, no source change (a `DEVELOPMENT_NOTES.md`
  entry). Grounded decision `0025` in the real `src/ir/task_emit.rs`,
  `src/ir/cone_function_emit.rs`, `src/emit/sv.rs` (the cone render primitives
  `cone_function_params`/`cone_operand_ref`/`render_cone_gate_expr` — reused with an
  **empty `interior_set`** so every member operand resolves to a folded literal or
  its dedup param `a{i}`), `src/gen/mod.rs` (the roll chain), `src/config.rs`,
  `src/metrics.rs`, `src/ir/types.rs` (confirmed the operand-topological `NodeId`
  invariant). Pinned all seven impl points: replicate the admissibility predicate;
  `Module.multi_output_task_groups: BTreeMap<NodeId,Vec<NodeId>>` (leader→partners);
  one-roll-per-leader pairing on a shared non-constant operand; the `in_fanin`
  bounded backward DFS soundness check; dedup-formal rendering + `__mt`/`__mtv`
  naming + one always_comb per group + per-member passthrough (members keep their
  wires); run after `task_emit` before `cone_function` + extend `sibling_marked`;
  the knob/flag/metric-schema-`1.13→1.14`/gate + gate-shape calibration (high
  `terminal_reuse_prob` + shallow `max_depth`). No source change; self-checks clean.

- `2026-06-22`: **`.11` landed — picked the SIXTH structured surface (the
  multi-output combinational `task automatic`, decision `0025`); design/decision
  leaf, no source change; frontier → `.12` (impl, pre-split `.12a`/`.12b`).**
  Autonomous PNT selection at the no-active-frontier boundary
  (`feedback_pick_and_roll_at_no_frontier`) — the recorded deferred runner-up from
  the `.9` probe (decision `0016`). The surface generalizes the third surface
  (decision `0014`'s single-gate `task`) from one `output` to several: a
  **co-supported group** of qualifying combinational gates (the single-gate task
  candidate set) is co-emitted into **one** `task automatic` whose **deduplicated
  input formals** carry their shared support, called once from `always_comb` into
  per-member output vars; each member's net is driven by a passthrough `assign`.
  First cut = a **pair** (`k=2`) sharing a **non-constant** operand. **Soundness
  rule:** members must be **mutually fan-in-independent** (no cycle through the
  shared task; cheap bounded backward DFS over the operand-topological `NodeId`
  invariant). Rules-first; own `multi_output_task_emit_prob` knob +
  `--multi-output-task-emit-prob` flag (single-gate surface byte-identical; reusing
  `task_emit_prob` rejected); mutually exclusive with the five existing per-gate
  projections (runs after `task_emit`, before `cone_function`). **Reuses the
  cone-function dedup render primitives** + the single-gate task predicate
  (`feedback_full_factorization`). New `num_emitted_multi_output_tasks` metric
  (schema `1.13 → 1.14` at impl) + `tool_matrix --multi-output-task-gate` /
  `saw_multi_output_task_emit` (`__mt(` detection). Empirically grounded
  (`anvil-se-motask-probe/`): a 2-output combinational task is Verilator
  `-Wall` 2012/2017/2023 + Yosys both modes + Icarus clean and iverilog-sim-equiv
  over 5000 vectors. Decision `0025` + `INDEX.md` row + tree split. No source
  change; default-off / DUT byte-identical.

- `2026-06-17`: **`.10b.1` landed — the multi-gate-cone `function automatic` live
  surface (the FIRST source change of the fifth surface); `.10b` split into
  `.10b.1` (done) + `.10b.2` (metric+gate) + `.10b.3` (docs); frontier →
  `.10b.2`.** Live emitter change implementing decision `0016` per the `.10a`
  design: `Config::cone_function_emit_prob` (default `0.0`, config-file-only,
  separate from `function_emit_prob`) + `Module.cone_function_gates: BTreeMap<NodeId,
  Vec<NodeId>>` + new `src/ir/cone_function_emit.rs` (`annotate_cone_function_gates`
  — a complete-coverage `compute_use_counts`, the post-order **single-use**
  cone-walk, greedy node-order selection with interior reservation, run last after
  all four sibling projections) + `src/ir/mod.rs` registration + two guarded
  `src/gen/mod.rs` rolls (single + design, after `task_emit`) + the `src/emit/sv.rs`
  cone-decl section + interior-suppression in the net-decl **and** gate-assign loops
  + four render helpers (`render_cone_function_decl`/`render_cone_function_call`/
  `render_cone_gate_expr`/`cone_function_params` + `cone_operand_ref`) + 8 lib
  proofs. Two impl wrinkles handled (recorded in `DEVELOPMENT_NOTES.md`): `node_ref`
  resolves inputs/constants/flops intrinsically (so the body needs a dedicated
  resolver-based renderer, not a `render_gate` names-override), and an absorbed
  interior gate must suppress its module **wire** decl + inline assign
  (`use_count==1` makes it provably safe). No metric / no schema bump (the metric
  `num_emitted_cone_functions` + schema `1.10 → 1.11` land at `.10b.2`; the knob
  rides the version, the `.6b.1`/`.4b.1` precedent). Default-off / DUT
  byte-identical (`cargo test --lib` 493 → 501 incl. 8 new proofs; snapshots 6/6).
  Forced `cone_function_emit_prob=1.0` sweep (`anvil-cf-sweep/`, 8 seeds): 18
  cone functions emitted, Verilator `-Wall` Δ=0 vs OFF + Yosys both modes + Icarus
  all clean. `CODEBASE_ANALYSIS.md` gains the `ir/cone_function_emit.rs` module
  entry. Nothing retired.
- `2026-06-17`: **`.10a` landed — the multi-gate-cone `function automatic` impl
  design-detail; `.10` split into `.10a` (done) + `.10b` (impl pending); frontier
  → `.10b`.** Design-detail leaf, no source change (a `DEVELOPMENT_NOTES.md`
  entry). Grounded decision `0016` in the real `src/ir/function_emit.rs`
  (`gate_qualifies`), `src/introspect/analyze.rs` (`build_cone`/`visit` — the
  post-order fan-in walk + support-leaf boundary rules), `src/emit/sv.rs`
  (`render_gate_function_decl`/`_body`/`_call` — extend to a multi-statement
  body), `src/gen/mod.rs` (the roll chain — run cone-function last), and
  `src/config.rs` (the knob list), and resolved all five open questions: separate
  `cone_function_emit_prob` knob; walk-roots/roll-per-cone selection with interior
  reservation; absorb only admissible (non-structured/non-`Slice`),
  non-sibling-marked, **single-use-within-cone** interior gates (else boundary
  param; `Constant` folds inline); post-order topo body + module-wire-name locals
  + ascending-NodeId params; run last + `Module.cone_function_gates:
  BTreeMap<NodeId, Vec<NodeId>>` + emitter interior-suppression; the
  `num_emitted_cone_functions` metric (schema `1.10 → 1.11`) +
  `--cone-function-gate` / `saw_cone_function_emit`. `.10b` impl shape recorded.
  `scripts/check_memory_architecture.sh` + KM gen/check + `mdbook build book`
  clean. No source change.
- `2026-06-17`: **`.9` landed — picked the FIFTH structured surface (the
  multi-gate-cone `function automatic`); decision `0016`; design/decision leaf,
  no source change; frontier → `.10a`.** At a no-active-frontier boundary,
  autonomously selected per `feedback_pick_and_roll_at_no_frontier`. The fifth
  surface deepens the first surface (decision `0012` took a single gate over its
  direct operands; the cone projection was its recorded follow-up): for a root
  gate whose combinational fan-in cone (to the `output_support` support-leaf
  boundary) has `>= 2` interior gates, render `function automatic ... <root>__cf`
  with function-local temps (interior gates, topo order) + `return root` — a
  multi-statement procedural function body, behaviour-identical to the inline
  per-gate chain. Chosen on the by-construction-source axis (decision `0015`): any
  deep cone qualifies (pervasive), vs the multi-output task's policy-laden source
  + nested generate's absent 2D source. Fresh empirical probe
  (`anvil-se9-probe/`, Verilator 5.046 `-Wall` + Yosys 0.64 both modes +
  Icarus 13.0): zero `%Warning` across all tools + iverilog-sim-proven bit-equal
  to the inline cone over 4000 vectors; the multi-output task is also clean +
  sim-equiv (deferred runner-up); nested generate clean-but-no-source. Its **own**
  opt-in `cone_function_emit_prob` knob (so the shipped single-gate
  `function_emit_prob` surface stays byte-identical; reusing it rejected) + a
  `num_emitted_cone_functions` metric (schema `1.10 → 1.11` at impl) + a
  `--cone-function-gate` / `saw_cone_function_emit`. Decision `0016` +
  `INDEX.md` row + KM card `structured-emission-fifth-surface-cone-function`.
  Split `.9` (design, done) + `.10` (impl, pending; pre-split `.10a`/`.10b`) +
  future `.11+`. `scripts/check_memory_architecture.sh` + KM gen/check +
  `mdbook build book` clean. No source change; nothing retired.
- `2026-06-17`: **`.8b` landed — the FOURTH structured surface (the wider-lane
  `generate for` part-select) is delivered end-to-end; `.8b` / `.8` close; the
  lane returns to no-active-frontier (open-ended).** First source change of the
  fourth surface. Two surgical edits: `src/ir/generate_loop.rs` `gate_qualifies`
  relaxed (`lane.width() != 1 || *width != operands.len()` → `lw = lane.width();
  lw == 0 || *width != operands.len() * lw`, i.e. any `LW >= 1` with
  `width == N*LW`; the `function_emit`/`soft_union` + all-same-operand/`N>=2`
  exclusions unchanged) + `src/emit/sv.rs` (`generate_loop_gate` defensive
  re-check mirrored to the same condition, still returns `(lane, N)`;
  `render_generate_loop_block` computes `lw = m.nodes[lane].width()` and branches
  `lw == 1` → verbatim `assign <name>[gi] = <x>;` (the shipped 1-bit surface
  byte-identical) vs `lw > 1` → `assign <name>[gi*LW +: LW] = <x>;`). 4 lib test
  changes (`wide_lane_replication_qualifies`,
  `mismatched_result_width_replication_does_not_qualify`, the
  `module_wide_replication` helper + `marked_wide_lane_gate_emits_part_select_loop`,
  `marked_one_bit_lane_keeps_index_body_byte_identical`). Book: the second-surface
  "What gets wrapped" rewritten to `LW >= 1` + a new `## The fourth surface:
  wider lanes via a part-select` section (byte-verified seed-74 before/after,
  `{2{i_2}}` → `[gi*2 +: 2]`, fully `-Wall` clean) + the `generate_loop_emit_prob`
  entry in `knobs.md` / `USER_GUIDE.md` / README + the `--generate-loop-gate`
  description + the `CODEBASE_ANALYSIS.md` `generate_loop.rs` block + the KM card
  `generate-loop-emit` (the "excluded wider lane" framing replaced with the
  shipped fourth surface). **Reuses** `generate_loop_emit_prob` +
  `num_emitted_generate_loops` — no new knob / no new metric / no introspection
  schema bump. `cargo check/clippy -D warnings/fmt` clean; `cargo test --lib` 493
  + snapshots 6/6 byte-identical (default-off); a per-seed ON-vs-OFF downstream
  sweep (`anvil-gl8b/`, 8 seeds) emits 9 wider-lane part-selects with
  Verilator `-Wall` Δ=0 + Yosys both modes + Icarus rc=0; the
  `--generate-loop-gate` bank (`anvil-generate-loop-gate-8b`) stays
  regression-clean (12/0, `coverage_gaps=[]`, `saw_generate_loop_emit`); `mdbook
  build` + `check_knowledge_map` + `book_examples` 3/3 green. Default-off / DUT
  byte-identical. Nothing retired.
- `2026-06-17`: **`.8a` landed — the wider-lane `generate for` part-select impl
  design-detail; `.8` frontier → `.8b`.** Design-detail leaf, no source change (a
  `DEVELOPMENT_NOTES.md` entry). Grounded decision `0015` in the real
  `src/ir/generate_loop.rs` `gate_qualifies` + `src/emit/sv.rs`
  `generate_loop_gate`/`render_generate_loop_block` and resolved every open
  question (keep `generate_loop_gate -> (lane, N)` + recompute
  `LW = m.nodes[lane].width()` in the renderer; branch `LW==1` verbatim `[gi]`
  vs `LW>1` `[gi*LW +: LW]`; relax the predicate to `LW >= 1` / `width == N*LW`
  with the `function_emit`/`soft_union` exclusions unchanged; the byte-identity
  contract for the shipped 1-bit surface; the lib-emit-test + `--generate-loop-gate`
  proof plan). **Corpus-liveness proven**: a 300-module comb-only sweep
  (`anvil-widelane-probe/`) emits 448 `{N{x}}` replications, 20 with a
  multi-bit lane (`{2{i_4}}` 7b→14b, `{3{case_mux_0}}` 12b→36b, `{6{i_1}}`
  8b→48b, `{4{concat_7}}` 20b→80b) — the surface fires on real generation
  (~4.5%), not hand-built-only. Reuses `generate_loop_emit_prob` +
  `num_emitted_generate_loops` ⇒ no new knob / no new metric / no schema bump.
  `.8b` impl shape recorded (the two surgical edits + the lib proofs + the gate
  confirmation + the book/USER_GUIDE caveat replacement).
  `check_memory_architecture` + `check_knowledge_map` green; no source touched.
- `2026-06-17`: **`.7` landed — picked the FOURTH structured surface (the
  wider-lane `generate for` part-select); decision `0015`; frontier → `.8a`.**
  Design/decision leaf, no source change. At a no-active-frontier boundary,
  autonomously selected (`feedback_pick_and_roll_at_no_frontier`) the recorded
  wider-lane follow-up to the second surface (decision `0013` / the book both
  recorded "a wider lane would need a part-select body and stays inline — a
  recorded follow-up"). It broadens the `generate for` lane from 1-bit to
  `LW >= 1`: a `{N{x}}` replication whose lane is `LW` bits (result `N*LW`)
  renders `assign <wire>[gi*LW +: LW] = <x>;`, while `LW==1` keeps the existing
  `assign <wire>[gi] = <x>;` verbatim (the shipped 1-bit surface stays
  byte-identical); bit-group `g` of `{N{x}}` is exactly the lane ⇒
  byte-equivalent. A **fresh empirical probe** (Verilator 5.046 `-Wall` + Yosys
  0.64 both modes + Icarus 13.0, `anvil-probe-se4/`) accepts it
  warning-clean and iverilog simulation proves it bit-equal to `{4{b}}`; the same
  probe **disqualifies `interface`/`modport`** (Icarus syntax-fails the modport
  port; both Yosys modes warn on the implicit interface-member decl — confirming
  the recorded weak-support claim) and records nested-generate as
  clean-but-bigger-blast-radius + `generate if` as clean-but-dead-branch.
  Discipline: rules-first; **reuses** `generate_loop_emit_prob` +
  `num_emitted_generate_loops` (no new knob / no new metric / no schema bump);
  default-off / DUT byte-identical. `docs/decisions/0015-...md` + `INDEX.md` row;
  KM regenerated (decision `0015` carries `answers:`); tree split `.7` (done) +
  `.8` (impl pending, pre-split `.8a` design-detail + `.8b` impl) + future
  `.9+` (nested/multi-level `generate`, `interface`/`modport`, richer tasks).
  `check_memory_architecture` + `check_knowledge_map` + `mdbook build` green;
  no source touched. Nothing retired.
- `2026-06-16`: **`.6b.3` landed — the user-facing closeout; the THIRD structured
  surface (the combinational `task automatic`) is delivered end-to-end; `.6b.3` /
  `.6b` / `.6` all close; the lane returns to no-active-frontier (open-ended).**
  Docs-only / DUT byte-identical. `book/src/structured-emission.md` gains a `## The
  third surface: a combinational task automatic` section: the function-surface
  parallel, a **byte-verified seed-1 before/after** (the inline `assign shr_0 =
  i_2 >> 2'h3;` becomes the `task automatic shr_0__t(output logic [3:0] o, input
  …); o = a0 >> a1; endtask` decl + `logic [3:0] shr_0__tv;` + `always_comb
  shr_0__t(shr_0__tv, i_2, 2'h3);` + the passthrough `assign shr_0 = shr_0__tv;`
  — everything else byte-identical), the same candidate set as `function_emit`,
  the structured/`Slice` exclusions, the four-way mutual exclusion, the output-var
  passthrough integration, combinational-only, and the
  `num_emitted_combinational_tasks` metric (@ schema `1.10`) + the `tool_matrix
  --task-emit-gate` proof, plus a skip-sentinelled repro `bash` block; the chapter
  intro now lists `task` as live. The `task_emit_prob` knob is added to
  `book/src/knobs.md` (the `### Structured emission` subsection, beside
  `function_emit_prob` / `generate_loop_emit_prob`), `USER_GUIDE.md` (after the
  `generate_loop_emit_prob` config-knob bullet), and the README "Current CLI
  truth" (a config-file knob bullet). New Knowledge Map how-to card
  `docs/knowledge/combinational-task-emit.md` (id `combinational-task-emit`) with
  how-to question keys + a validated `reverify` command; KM regenerated 40→41
  facts / 318→331 keys. The book example is byte-verified downstream-clean
  (Verilator `-Wall` with the matching filename + both Yosys + Icarus). `mdbook
  build` + `check_knowledge_map` + `check_memory_architecture` + `cargo test
  --test book_examples` 3/3 green. With this leaf the third structured surface is
  delivered end-to-end; the tree stays `active` as an open-ended lane with no
  current frontier (future surfaces — nested/multi-level `generate`,
  `interface`/`modport`, richer tasks — are `.7+`). Nothing retired.
- `2026-06-16`: **`.6b.2b` landed — the repo-owned `tool_matrix --task-emit-gate`;
  `.6b.2` closes; frontier → `.6b.3`.** `src/bin/tool_matrix.rs` gains the
  `--task-emit-gate` CLI flag + `ScenarioSet::TaskEmitSweep` +
  `MatrixReport.task_emit_gate` (wired into `select_scenario_set` [mutually
  exclusive], `derive_run_plan` [`TASK_EMIT_SWEEP_MIN_UNITS_PER_SCENARIO=4`
  units/scenario floor + `fail_on_coverage_gap`], `build_scenarios`,
  `scenario_set_slug` "task-emit-sweep", `artifact_kind_slug` "module") +
  `build_task_emit_sweep_scenarios`/`task_emit_focus_config` (the
  `function_emit_focus_config`-shaped comb-only single-module DUT — node-id +
  e-graph, `flop_prob=0.0` — with `task_emit_prob=1.0` × all three construction
  strategies = 3 scenarios) + `ModuleReport.emitted_combinational_task`
  (`#[serde(default)]`, set from `prepared.sv_text.contains("task automatic")`) +
  `CoverageSummary.saw_combinational_task_emit` (lit in `summarize_coverage` when
  an emitted-task module is Verilator-success AND has a non-empty clean Yosys vec
  — a combinational task is universally synthesizable like a function, so the full
  tool plan; Icarus rides `ToolSummary::any_failed`) + merge in `merge_coverage` +
  an early-return arm in `compute_coverage_gaps` + 5 cargo-portable proofs + the
  new field threaded through 6 `ModuleReport` fixtures + the `test_cli` default;
  README + USER_GUIDE + CODEBASE_ANALYSIS gate entries. Banked clean
  `anvil-task-emit-gate-r1` (`--task-emit-gate --yosys-mode both
  --iverilog-compile`): 3 scenarios / 12 modules / **12 emitting a task** /
  `coverage_gaps = []` / `saw_combinational_task_emit = true` / Verilator `12/0` /
  Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile `12/0`. No
  schema bump (harness-only); `cargo test --bin tool_matrix` 68 / 1 ignored;
  snapshots 6/6 byte-identical (default `task_emit_prob = 0.0` emission
  unchanged). Closes `.6b.2`; frontier → `.6b.3`. Nothing retired.
- `2026-06-16`: **`.6b.2a` landed — the `num_emitted_combinational_tasks` metric +
  introspection schema `1.9 → 1.10`; `.6b.2` split into `.6b.2a` (done) + `.6b.2b`
  (the `tool_matrix` gate); frontier → `.6b.2b`.** `Metrics::num_emitted_combinational_tasks`
  (`= m.task_emit_gates.len()`, `#[serde(default)]`) computed in `metrics::compute()`
  and surfaced in introspection `module_metrics` (the SCHEMA-DERIVED projection) ⇒
  `SCHEMA_VERSION` `1.9 → 1.10` in `src/introspect/mod.rs`. The metric **bumps** the
  schema (new derived `Metrics` field — the `1.8→1.9` `num_emitted_generate_loops`
  precedent) whereas the `.6b.1` knob did **not** (default-off prob-knob rides
  `request.knobs` via `#[serde(default)]`). MINOR is an integer, so `1.9 → 1.10`
  (ten), not a decimal — recorded in the `SCHEMA_VERSION` doc comment + the
  schema-doc changelog. Bumped all current-output schema refs to `1.10`: the 9
  `schema_version` assertions (2 in `src/introspect/mod.rs` + 7 in `src/mcp/mod.rs`),
  the schema doc (`1.9→1.10` changelog entry + the early-example/defines/checklist
  lines), README (`--introspect` + `analyze`), USER_GUIDE (the `--sv-version
  --introspect` row), the 5 `book/src/agent-mcp.md` example JSONs, and the
  `CODEBASE_ANALYSIS` envelope line. Historical landing attributions left intact
  (`num_emitted_generate_loops` @ 1.9; `num_emitted_combinational_functions` @ 1.8;
  sv-version @ 1.2; the schema-doc `1.8→1.9` changelog entry). Lib proof
  `metrics_count_emitted_combinational_tasks`. `cargo clippy(-D warnings)/fmt`
  clean; `cargo test --lib` 490 / 2 ignored; snapshots 6/6 byte-identical
  (default-off; metric changes no RTL); end-to-end `--introspect` default `0` /
  forced `39`; `mdbook build` OK. Frontier → `.6b.2b`. Nothing retired.
- `2026-06-16`: **`.6b.1` landed — the combinational `task automatic` live
  surface; `.6b` split into `.6b.1` (done) + `.6b.2` (metric + gate) + `.6b.3`
  (docs closeout); frontier → `.6b.2`.** First source change since `.4b.1`. The
  third richer-structured emit surface (decision `0014`) goes live: ANVIL's DUT
  lane can project a single combinational gate into a procedural `task automatic`
  called from `always_comb`. Live emitter change: `Config::task_emit_prob`
  (default `0.0`, config-file-only) + `Module.task_emit_gates` + new
  `src/ir/task_emit.rs` (`annotate_task_emit_gates`, the function-emit candidate
  predicate **plus** exclusion of `function_emit_gates` / `generate_loop_gates` /
  `soft_union_slice_gates`) + two guarded gen-time call-site rolls (after
  generate_loop) + the `to_sv_with_modules` `task_emit_gate` accessor +
  `render_gate_task_decl` (`task automatic <wire>__t(output logic [W-1:0] o,
  input …); o = <body>; endtask`, body **reusing `render_gate_function_body`
  verbatim**) + `render_gate_task_call` (`logic [W-1:0] <wire>__tv; always_comb
  <wire>__t(<wire>__tv, <refs>);`) + the gate-assign-loop passthrough `assign
  <wire> = <wire>__tv;` + 11 lib proofs. Output-var + passthrough integration
  (the `.6a` first cut; `<wire>` stays a net; `<wire>`-as-var rejected). No schema
  bump (the knob rides `#[serde(default)]`; the `num_emitted_combinational_tasks`
  metric bumps `1.9→1.10` at `.6b.2`). `cargo check/clippy(-D warnings)/fmt`
  clean; `cargo test --lib` 489 / 2 ignored (incl. 11 new proofs); snapshots 6/6
  byte-identical (default-off). Forced `task_emit_prob=1.0` sweep clean across
  Verilator `--lint-only` (`-Wall` Δ=0 vs OFF) + both Yosys + Icarus
  (`anvil-te-r1/`, 5 seeds, 4–39 tasks each). Frontier → `.6b.2`. Nothing
  retired.
- `2026-06-16`: **`.6a` landed — the combinational `task automatic` impl
  design-detail; `.6` split into `.6a` (done) + `.6b` (impl pending); frontier →
  `.6b`.** Design-detail leaf, no source change (a `DEVELOPMENT_NOTES.md` entry +
  the tree split). Grounded decision `0014` in the real emitter — the
  `to_sv_with_modules` function-decl + generate-block sections are the structural
  template for a third (task) section, the per-gate assign-loop `continue` is the
  suppression pattern, and **`render_gate_function_body` is reused verbatim** as
  the task body (`o = a0 op a1 …` over positional params, with the `output` param
  `o` as LHS). Resolved all five `.6a` points: (1) the **output-var +
  passthrough-`assign`** integration (keep `<wire>` a net, add `logic
  <wire>__tv`, `always_comb <wire>__t(<wire>__tv, …)`, swap the gate's assign RHS
  to `<wire>__tv` — only the gate's own drive changes, the `function_emit`
  parallel; `<wire>`-as-var rejected for the first cut, one `always_comb` per task
  gate); (2) gen-time `src/ir/task_emit.rs annotate_task_emit_gates` +
  `Module.task_emit_gates`, candidate = the function-emit predicate **plus**
  exclusion of `function_emit_gates`/`generate_loop_gates`/`soft_union_slice_gates`,
  run after generate_loop (later pass excludes earlier marks); (3) a
  `task_emit_gate` accessor + the `task automatic <wire>__t(output …, input …)`
  decl + the `always_comb` call + the assign-RHS swap; (4)
  `Config::task_emit_prob` (config-file-only, default `0.0`, byte-identical, no
  schema bump for the knob); (5) a `num_emitted_combinational_tasks` metric
  (schema `1.9→1.10`) + `tool_matrix --task-emit-gate` + `ScenarioSet::TaskEmitSweep`
  + `ModuleReport.emitted_combinational_task` + `saw_combinational_task_emit`
  (full Verilator + both Yosys plan). Recorded the `.6b` impl shape (pre-split
  `.6b.1` live / `.6b.2` metric+gate / `.6b.3` docs per the `.4b` precedent).
  Self-checks clean (`mdbook build` + `check_knowledge_map` +
  `check_memory_architecture`). Frontier → `.6b`. Nothing retired.
- `2026-06-16`: **`.5` landed — picked the THIRD structured surface (`task`);
  decision `0014`.** Design/decision leaf, no source change. At a no-active-frontier
  boundary (the `generate for` surface fully delivered), the owner directed *"pick
  any tree and roll with it, you decide the best route"*; I autonomously selected
  the **third structured-emission surface** — `task`, the recorded leading future
  candidate from decision `0013` (highest-confidence/lowest-risk continuation with
  maximal warm context on the emitter/annotation/gate machinery). The third
  richer-structured surface is a default-off, valid-by-construction combinational
  **`task automatic`** emit-projection of a single combinational gate — the
  decision `0012` single-gate parallel, but a *procedural* `task` with an `output`
  argument called from `always_comb` (vs the value-returning `function`). For a
  marked gate `<wire> = op(o0,o1,…)`: `task automatic <wire>__t(output …, input
  …); o = a0 op a1 …; endtask` + (minimal-blast-radius) `logic <wire>__tv;
  always_comb <wire>__t(<wire>__tv, …); assign <wire> = <wire>__tv;`. **Empirically
  grounded this session:** a combinational `task` called from `always_comb` is
  accepted warning-clean by Verilator 5.046 `-Wall` + both repo Yosys modes +
  Icarus, in *both* the direct-output and the output-var passthrough forms —
  confirming decision `0013`'s narrowed caution (simple combinational void tasks
  are clean; the weakness is multi-output/side-effecting). Chosen over nested
  `generate` (deeper variant of an already-shipped surface) + `interface`/`modport`
  (still weak Yosys synth). Discipline: rules-first (mark an already-valid gate;
  no generate-then-filter), default-off `task_emit_prob` (proposed; default `0.0`)
  ⇒ byte-identical, no new IR node / no new whole-module behaviour; mutually
  exclusive with the sibling projections; combinational only; structured selectors
  + `Slice` excluded (same reasons as `function_emit`). Downstream gate
  (`saw_combinational_task_emit`). Decision `0014` + `INDEX.md` row + KM card
  `structured-emission-third-surface-combinational-task`. Tree split `.5` (done) +
  `.6` (impl; pre-split `.6a`/`.6b`) + future (`.7+`). Frontier → `.6`. Self-checks
  clean (`mdbook build` + `check_knowledge_map` + `check_memory_architecture`).
- `2026-06-16`: **`.4b.3` landed — the user-facing closeout; the second
  structured surface (the `generate for` loop) is delivered end-to-end; `.4b.3` /
  `.4b` / `.4` all close.** Docs-only / DUT byte-identical. `book/src/structured-emission.md`
  gains a `## The second surface: a generate for loop` section: the index-regular
  `{N{x}}` source rationale, a **byte-verified seed-12 before/after** (the inline
  `assign concat_0 = {5{slice_0}};` becomes the `genvar concat_0__gi; generate
  for (… = … + 1) begin : concat_0__gen assign concat_0[concat_0__gi] = slice_0;
  end endgenerate` block — everything else byte-identical), the `{N{x}}`
  1-bit-lane qualification rule (`W == N` ⇒ bit-faithful), the wider-lane
  part-select exclusion (a recorded follow-up; nothing retired), the
  `function_emit` mutual exclusion, the `gi = gi + 1` increment, and the
  `num_emitted_generate_loops` metric (@ schema `1.9`) + the `tool_matrix
  --generate-loop-gate` proof, plus a skip-sentinelled repro `bash` block; the
  chapter intro now notes `generate` is live. The `generate_loop_emit_prob` knob
  is added to `book/src/knobs.md` (the `### Structured emission` subsection,
  beside `function_emit_prob`), `USER_GUIDE.md` (after the `function_emit_prob`
  bullet; intro pluralised), and the README "Current CLI truth" (a config-file
  knob bullet). New Knowledge Map how-to card `docs/knowledge/generate-loop-emit.md`
  (id `generate-loop-emit`) with how-to question keys + a validated `reverify`
  command; KM regenerated 38→39 facts / 296→309 keys. The book example is
  byte-verified downstream-clean (Verilator `-Wall` with the matching filename +
  both Yosys + Icarus). `mdbook build` + `check_knowledge_map` +
  `check_memory_architecture` + `cargo test --test book_examples` 3/3 green.
  Docs-only ⇒ no `src/` touched. **The tree stays `active` as an open-ended lane
  with no current frontier**; future surfaces (`task` [leading], nested/multi-level
  `generate`, `interface`/`modport`) are `.5+`, each its own decision. Nothing
  retired.
- `2026-06-16`: **`.4b.2b` landed — the repo-owned `tool_matrix
  --generate-loop-gate`; `.4b.2` closes.** `src/bin/tool_matrix.rs` gains the
  `--generate-loop-gate` flag + `ScenarioSet::GenerateLoopSweep` +
  `build_generate_loop_sweep_scenarios`/`generate_loop_focus_config` (one
  comb-only `generate_loop_emit_prob=1.0` DUT × three construction strategies) +
  `MatrixReport.generate_loop_gate` (wired through `select_scenario_set`
  [mutually exclusive], `derive_run_plan` [4 units/scenario floor +
  fail-on-gap], `build_scenarios`, `scenario_set_slug` "generate-loop-sweep",
  `artifact_kind_slug` "module") + `ModuleReport.emitted_generate_loop`
  (`#[serde(default)]`, from `prepared.sv_text.contains("generate")`) +
  `CoverageSummary.saw_generate_loop_emit` (lit in `summarize_coverage` on
  Verilator success AND non-empty clean Yosys — a `generate for` is universally
  synthesizable like a function, so the full tool plan runs; Icarus rides the
  `ToolSummary::any_failed` bail) + `merge_coverage` + an early-return arm in
  `compute_coverage_gaps`. 5 cargo-portable proofs + the new field threaded
  through 6 `ModuleReport` fixtures + the `test_cli` default. README "Current
  CLI truth" + USER_GUIDE gate-list + `CODEBASE_ANALYSIS.md` tool_matrix section
  gain the `--generate-loop-gate` entry. No schema bump (harness-only). `cargo
  check --bin tool_matrix` + clippy `-D warnings` + fmt clean; `cargo test --bin
  tool_matrix` 63 / 1 ignored (5 new gate proofs); `cargo test --test
  snapshots` 6/6 byte-identical (harness-only). **Banked downstream-clean**
  `anvil-generate-loop-gate-r1` (`--generate-loop-gate --yosys-mode both
  --iverilog-compile`): 3 scenarios / 12 modules / **8 emitting a generate
  loop** / `coverage_gaps = []` / `saw_generate_loop_emit = true` / Verilator
  `12/0` / Yosys without-abc `12/0` / Yosys with-abc `12/0` / Icarus compile
  `12/0`. Frontier → `.4b.3` (the user-facing closeout). Nothing retired.
- `2026-06-16`: **`.4b.2a` landed — the `num_emitted_generate_loops` metric +
  introspection schema `1.8 → 1.9`; `.4b.2` split into `.4b.2a` (done) + `.4b.2b`
  (the gate).** `Metrics::num_emitted_generate_loops` (`= m.generate_loop_gates.len()`,
  `#[serde(default)]`) added to `src/metrics.rs` + computed in `compute()`,
  surfaced in introspection `module_metrics` ⇒ `SCHEMA_VERSION` bumped `1.8 → 1.9`
  in `src/introspect/mod.rs`. The metric **bumps** the schema (new derived
  `Metrics` field — the `1.7→1.8` `num_emitted_combinational_functions` precedent)
  whereas the `.4b.1` knob did **not** (default-off prob-knob rides `request.knobs`
  via `#[serde(default)]`). Bumped all current-output schema refs to `1.9`: the 9
  `schema_version` assertions (2 in `introspect/mod.rs` + 7 in `mcp/mod.rs`), the
  schema doc (`1.8→1.9` changelog entry + the defines/checklist lines), README
  (`--introspect` + `analyze`), USER_GUIDE (`--introspect`), the 5
  `book/src/agent-mcp.md` example JSONs, and the `CODEBASE_ANALYSIS.md` envelope
  line. Historical "landed at schema X" attributions left intact
  (`num_emitted_combinational_functions` @ `1.8`; sv-version @ `1.2`; the
  schema-doc `1.7→1.8` entry). Lib proof `metrics_count_emitted_generate_loops`
  (unmarked `0`, marked `1`). `cargo clippy -D warnings` + fmt clean; `cargo test
  --lib` 478 / 2 ignored; `cargo test --test snapshots` 6/6 byte-identical
  (default-off; the metric changes no RTL); end-to-end `--introspect` default ⇒
  `1.9` + `0`, forced `generate_loop_emit_prob=1.0` ⇒ `1.9` + `50`; `mdbook build`
  OK. Frontier → `.4b.2b`. Nothing retired.
- `2026-06-16`: **`.4b.1` landed — the `generate for` loop live surface; `.4b`
  split into `.4b.1` (done) + `.4b.2` (gate + metric) + `.4b.3` (docs closeout).**
  The second richer-structured emit surface (decision `0013`) goes live exactly
  per the `.4a` design. `Config::generate_loop_emit_prob` (default `0.0`,
  config-file-only) + `Module.generate_loop_gates: BTreeSet<NodeId>` + new
  `src/ir/generate_loop.rs annotate_generate_loop_gates` (candidate = a
  `GateOp::Concat` of the `{N{x}}` form — `≥ 2` operands all the same `NodeId` —
  with a **1-bit lane** so result width `== N`; excludes `function_emit_gates` +
  `soft_union_slice_gates`; `param_env` modules skipped) + the two guarded
  gen-time call-site rolls in `generate_module` + `generate_design` (after
  function_emit) + the `src/emit/sv.rs` rendering (`generate_loop_gate` accessor
  + `render_generate_loop_block` + a generate-block section after the
  function-decl section + the per-gate assign-loop `continue` suppressing the
  inline `{N{x}}`). Increment form `gi = gi + 1` (the maximally-portable form;
  decision `0013` rendered `gi++`, `.4a` recorded `gi = gi + 1` as the portable
  fallback — implemented the fallback, verified clean; `gi++` not retired). 9 lib
  proofs. No introspection schema bump (the default-off prob-knob rides
  `request.knobs` via `#[serde(default)]`, the `.2b.1` precedent; the `.4b.2`
  `num_emitted_generate_loops` metric bumps `1.8→1.9`). Default-off / DUT
  byte-identical (snapshots 6/6; `cargo test --lib` 477 / 2 ignored; clippy `-D
  warnings` + fmt clean). Forced `generate_loop_emit_prob=1.0` sweep (5 seeds,
  `anvil-gl-r1/`, 62–168 loops each): Verilator `--lint-only` 5/5 rc=0 / 0
  warnings, **`-Wall` ON-vs-OFF delta = 0**, Yosys without-abc 5/5 + with-abc
  5/5, Icarus `iverilog -g2012` 5/5. The 1-bit-lane `{W{sel}}` broadcast is the
  common one-hot mux-mask idiom — a forced-knob default-config probe lit a
  `generate for` on **27/30** seeds, so the surface is not rare. `CODEBASE_ANALYSIS.md`
  module map gains the `ir/generate_loop.rs` entry. Frontier → `.4b.2`. Nothing
  retired.
- `2026-06-16`: **`.4a` landed — the `generate for` loop impl design-detail;
  `.4` split into `.4a` (done) + `.4b` (impl pending).** Design-detail leaf, no
  source change (a `DEVELOPMENT_NOTES.md` entry + the tree split). Grounded
  decision `0013` in the real emitter: `render_gate`'s existing `{N{x}}`
  replication predicate (`Concat`, `operands.len() >= 2 && all-same-NodeId`,
  `sv.rs:1159`) **is** the index-regular source the loop projects; the
  `to_sv_with_modules` function-decl section is the structural template; the
  `function_emit.rs`/`soft_union.rs` `annotate_*` + `Module` `BTreeSet<NodeId>`
  marker + `function_emit_gate` defensive re-check are the mechanism mirrored.
  Resolved all five `.4a` points — (1) first-cut selection = a `{N{x}}`
  replication `Concat` with a **1-bit lane** (⇒ `W == N`, `assign <wire>[gi] =
  <x>` byte-faithful; the common one-hot `{W{sel}}` broadcast idiom), mutually
  exclusive with function-emit (which accepts `Concat`) by running the
  generate-loop annotation **after** function-emit and excluding
  `m.function_emit_gates` (the soft_union→function_emit "later pass excludes
  earlier marks" precedent); wider-lane part-select = recorded follow-up, nothing
  retired; (2) **gen-time annotation** `src/ir/generate_loop.rs
  annotate_generate_loop_gates` + `Module.generate_loop_gates`; (3) a
  `generate_loop_gate` accessor + a `genvar <wire>__gi; generate for (…;
  …<gi>++) begin : <wire>__gen assign <wire>[<gi>] = <x>; end endgenerate` block
  after the function-decl section + the per-gate assign-loop `continue` that
  suppresses the inline `{N{x}}`; (4) `Config::generate_loop_emit_prob` (default
  `0.0`, config-file-only — no CLI flag, the `function_emit_prob` precedent ⇒
  byte-identical, snapshots untouched; a `num_emitted_generate_loops` metric in
  `.4b` would bump schema `1.8→1.9`); (5) `tool_matrix --generate-loop-gate` +
  `ScenarioSet::GenerateLoopSweep` + `ModuleReport.emitted_generate_loop` +
  `saw_generate_loop_emit` (full Verilator + both Yosys plan — a `generate for`
  is universally synthesizable, unlike the Verilator-only `union soft` up-opt).
  Flagged the load-bearing gate-shape risk (the corpus must actually emit `{N{x}}`
  1-bit replications) for `.4b`; recorded the `.4b` impl shape (single slice or
  pre-split `.4b.1`/`.4b.2`/`.4b.3`). Self-checks clean (`mdbook build` +
  `check_knowledge_map` + `check_memory_architecture` + `book_examples` 3/3).
  Frontier → `.4b`.
- `2026-06-16`: **`.3` landed — picked the second structured surface
  (`generate for`); decision `0013`.** Design/decision leaf, no source change.
  By explicit owner steer (*"structured emission: next surface"* → `generate`),
  the second richer-structured surface is a default-off, valid-by-construction
  **`generate for` loop** emit-projection of an existing **replication** (leading
  source = a `{N{x}}` `Concat`, index-regular by construction, rendered as a
  single-level `generate for (genvar gi …) assign <wire>[gi] = <x>;` that unrolls
  to exactly the inline replication). Chosen over `task` (also clean for *simple
  combinational void* tasks on the current toolchain — the leading **future**
  candidate, `.5+`, not retired), `interface`/`modport` (still weak Yosys synth),
  and constant-predicate `generate if` (dead untaken branch; frontend lane already
  has it). **Empirically grounded this session:** the DUT emitter has no
  `generate`/`genvar`; the frontend lane has `generate if`; a representative
  `generate for` + a replication→loop projection are accepted warning-clean by
  Verilator 5.046 `-Wall` + both repo Yosys modes + Icarus. Discipline: rules-first
  (mark an already-valid replication node; no generate-then-filter), default-off
  `generate_loop_emit_prob` (proposed; default `0.0`) ⇒ byte-identical, no new IR
  node / no new whole-module behaviour. Downstream gate (`saw_generate_loop_emit`).
  Decision `0013` + `INDEX.md` row + KM card
  `structured-emission-second-surface-generate-loop`. Tree split `.3` (done) +
  `.4` (impl; pre-split `.4a`/`.4b`) + future (`.5+`). Frontier → `.4`. Self-checks
  clean (`mdbook build` + `check_knowledge_map` + `check_memory_architecture`).
- `2026-06-16`: **`.2b.2c` landed — the user-facing closeout; the first
  structured surface is delivered end-to-end.** Docs-only / DUT byte-identical.
  A new `How It Works` book chapter `book/src/structured-emission.md` (added to
  `book/src/SUMMARY.md` after `factorization.md`) teaches the combinational
  `function automatic` surface: the emit-time-projection concept (the
  `soft_union`/aggregate precedent), a **byte-verified seed-42 before/after**
  (`function_emit_prob` 0.0→1.0 adds the `add_0__f` decl and rewrites *only*
  that gate's `assign` to a call — everything else byte-identical), the
  single-gate first-cut rule, the `Slice`/structured-selector exclusions
  (`Slice` = `-Wall UNUSEDSIGNAL` on a full-width param; nothing retired),
  duplicate-operand positional params (`concat_0__f(case_mux_0, case_mux_0)`),
  combinational-only (a flop `Q` is a leaf), the why-this-surface-first
  rationale, and the metric + `tool_matrix --function-emit-gate` proof, plus a
  skip-sentinelled repro `bash` block. The `function_emit_prob` knob is added to
  the canonical knob reference `book/src/knobs.md` (new `### Structured emission`
  subsection), `USER_GUIDE.md` (after the `soft_union_slice_prob` config-knob
  section), and the README "Current CLI truth" (a dedicated bullet before the
  `tool_matrix --function-emit-gate` gate bullet) — all documenting it
  **accurately as a config-file-only knob** (no CLI flag, like
  `soft_union_slice_prob`/`aggregate_prob`; the `.2b.2b` gate README/USER_GUIDE
  entries already landed). A new Knowledge Map how-to card
  `docs/knowledge/combinational-function-emit.md` carries how-to question keys
  distinct from decision `0012`'s conceptual keys + a validated `reverify`
  command; KM regenerated 36→37 facts / 272→286 keys. `mdbook build` +
  `check_knowledge_map` + `check_memory_architecture` +
  `cargo test --test book_examples` 3/3 all green. Closes `.2b.2` / `.2b` /
  `.2`; the tree stays `active` as an open-ended lane with **no current
  frontier** (future `task`/nested `generate`/`interface`/`modport` surfaces are
  `.3+`, each its own decision). Nothing retired.
- `2026-06-16`: **`.2b.2b` landed — the repo-owned `tool_matrix --function-emit-gate`.**
  `src/bin/tool_matrix.rs` gains a new gate templated on `--signoff-knob-sweep-gate`
  (scaffolding) + the `union soft` up-opt (emitted-construct detection):
  `--function-emit-gate` CLI flag + `ScenarioSet::FunctionEmitSweep` +
  `MatrixReport.function_emit_gate` + `build_function_emit_sweep_scenarios` /
  `function_emit_focus_config` (one comb-only `function_emit_prob=1.0` DUT × three
  construction strategies) + `ModuleReport.emitted_combinational_function` (from
  `sv_text.contains("function automatic")`) + `CoverageSummary.saw_combinational_function_emit`
  (lit when an emitted-function module is Verilator-success + clean-Yosys; the
  fact requires BOTH tools because — unlike the Verilator-only `union soft`
  up-opt — a synthesizable function is universally accepted, so the gate runs the
  full tool plan) + merge + an early-return `compute_coverage_gaps` arm + 5
  cargo-portable proofs + 6 `ModuleReport` fixture updates. A
  `clippy::explicit_counter_loop` was fixed via `.enumerate()`. No schema bump
  (harness-only). Default `function_emit_prob = 0.0` emission byte-identical
  (snapshots 6/6). Banked downstream-clean `anvil-function-emit-gate-r1`
  (3 scenarios / 12 modules / 608 emitted functions / `coverage_gaps = []` /
  `12/0` Verilator + both Yosys modes + Icarus compile). Frontier → `.2b.2c`
  (the `anvil`-side `function_emit_prob` knob user docs + book chapter; the
  `tool_matrix` gate README/USER_GUIDE entries already landed here).
- `2026-06-16`: **`.2b.2` pre-split + `.2b.2a` landed.** Pre-split `.2b.2` into
  `.2b.2a` (metric + schema), `.2b.2b` (the `tool_matrix` gate), `.2b.2c` (book /
  USER_GUIDE / KM / README closeout) — the metric is a `Metrics` field surfaced in
  introspection (a precedented schema MINOR bump), the gate is a large/fragile
  harness change, and the user-facing docs are the closeout. **`.2b.2a` landed:**
  `Metrics::num_emitted_combinational_functions` (`= m.function_emit_gates.len()`,
  computed in `metrics::compute()`; `#[serde(default)]`) surfaced in introspection
  `module_metrics` ⇒ schema MINOR bump `1.7 → 1.8` (`SCHEMA_VERSION` + the 9
  `schema_version` test assertions + the schema-doc `1.7 → 1.8` changelog entry +
  the README / USER_GUIDE / 5 book `agent-mcp.md` current-output refs + the stale
  `CODEBASE_ANALYSIS` envelope line, which was frozen at `1.4`). The metric bumps
  the schema (new derived `Metrics` field — the `1.0 → 1.1` `bisimulation_flops_merged`
  precedent) whereas the `.2b.1` knob rode the version (default-off prob-knob
  precedent). Lib proof + end-to-end introspect (default `0`, forced `1256`); 468
  lib tests / snapshots 6/6 / mdbook build all green; default-off / DUT
  byte-identical. Frontier → `.2b.2b`.
- `2026-06-16`: **`.2b.1` live surface landed** — the first richer-structured
  emit surface (decision `0012`) goes live, default-off / DUT byte-identical.
  `Config::function_emit_prob` (default `0.0`) + `Module.function_emit_gates:
  BTreeSet<NodeId>` (emitter-surface annotation only; identity/CSE/validators
  untouched; disjoint from `soft_union_slice_gates`) + new
  `src/ir/function_emit.rs` `annotate_function_emit_gates(m, rng, prob)` (gen-time
  mark, the `soft_union.rs` precedent; skips `param_env` modules) + call-site
  rolls in `generate_module`/`generate_design` (after the soft_union pass) +
  `src/emit/sv.rs` rendering: a `function automatic` decl section + a call-site
  substitution (`assign <wire> = <wire>__f(<operand refs>);`), with
  `render_gate_function_body` the positional behaviour-preserving counterpart of
  `render_gate`. **First-cut scoping refinement: `Slice` excluded** — a forced
  `function_emit_prob=1.0` `verilator -Wall` sweep flagged `UNUSEDSIGNAL` on every
  `slice_*__f` param (a bit-select reads only a sub-range of its operand, so a
  full-width param leaves bits unused); `Slice` still emits inline (nothing
  retired), a slice-aware projection passing only `src[hi:lo]` is a recorded
  follow-up. **No schema bump** (the default-off prob-knob precedent —
  `soft_union`/`aggregate`/`memory`/`fsm`/`multi_clock` all rode the existing
  `schema_version` via `#[serde(default)]`; only the `sv_version` enum took a
  dedicated bump; introspect tests stay green at `1.7`). 9 lib proofs; snapshots
  6/6 byte-identical; forced sweep (5 seeds) clean across Verilator `--lint-only`
  + both Yosys modes + Icarus (`anvil-fe-r2/`). Frontier → `.2b.2` (the
  repo-owned gate + metric + coverage fact + book/USER_GUIDE/KM closeout).
- `2026-06-16`: **`.2a` design-detail landed** (no source change) — pinned the
  first concrete cut of the combinational `function automatic` surface, grounded in
  the real `to_sv_with_modules` + the `soft_union.rs` gen-time-annotation precedent.
  First cut = a **single-gate "operand function"** (the minimal cone: wrap one
  `Gate` as a `function automatic` of its direct operands — operands are already
  module wires/literals ⇒ **zero** sharing/scoping hazard; the multi-level cone body
  is a recorded follow-up). Mechanism: a gen-time `annotate_function_emit_gates(m,
  rng, prob)` pass (new `src/ir/function_emit.rs`) marks `Module.function_emit_gates:
  BTreeSet<NodeId>` (an emitter-surface annotation only — flat IR / validators / CSE
  / `canonical_module_signature` untouched), call-site-guarded on `function_emit_prob
  > 0.0` ⇒ default byte-identical. Rendering: a `<wire>__f` `function automatic
  logic[W-1:0]` decl with **positional** params (handles duplicate operands) + a body
  = `op` over the param names (a `render_gate` positional variant) + the call-site
  `assign <wire> = <wire>__f(<operand refs>);` — behaviour-preserving by
  construction. Downstream gate = Verilator + both Yosys modes + Icarus warning-clean
  on a `saw_combinational_function_emit` fact (+ a `num_emitted_combinational_functions`
  metric). Pre-split `.2b` → `.2b.1` (live surface, **new frontier**) + `.2b.2` (gate
  + closeout). Rejected: a multi-level cone body in the first cut, a pure emit-time
  pass, node-id operand→param mapping. Self-checks clean; baseline `cargo check`
  clean.
- `2026-06-16`: **Activated by explicit owner directive** (the owner selected this
  lane after `SEMANTIC-INTROSPECTION-EXPANSION` delivered all four query kinds).
  `.1` design landed — decision `0012`: the first richer-structured surface is a
  default-off, valid-by-construction combinational `function automatic`
  emit-projection of an existing combinational cone (the `output_support`
  support-leaf boundary gives its parameter list), chosen over `interface`/`modport`
  (weak Yosys synth support) and nested `generate` (bigger blast radius); opt-in
  `function_emit_prob` (default `0.0`) ⇒ byte-identical; downstream gate proves
  Verilator + both Yosys modes + Icarus accept it (`saw_combinational_function_emit`).
  Activated the tree (`proposed → active`), split `.1`/`.2`/future, pre-split `.2`
  → `.2a` (design-detail, **frontier**) + `.2b` (impl). No source change;
  self-checks clean.
- `2026-06-15`: Created and registered `proposed` (owner-directed sibling lane).
