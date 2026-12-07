---
id: combinational-task-emit
title: How ANVIL emits a combinational `task automatic` — the `task_emit_prob` gate emit-projection
answers:
  - "how do I make ANVIL emit a task automatic"
  - "how do I turn on task_emit_prob"
  - "how do I get ANVIL to print a task or always_comb task call"
  - "which gates qualify for task emission"
  - "how does ANVIL render an emitted combinational task"
  - "what is the output-var passthrough form in an emitted task"
  - "is ANVIL task emission combinational only"
  - "what is num_emitted_combinational_tasks"
  - "what does tool_matrix --task-emit-gate prove"
  - "how is the combinational task emit surface proven downstream-clean"
  - "where is task emission implemented"
  - "does task emission change the emitted RTL behaviour"
  - "how is task emission different from function emission"
date: 2026-06-16
status: current
tags: [structured-emission, task, always_comb, emission, knob, downstream, valid-by-construction, rules-first, matrix-gate, introspection]
evidence: src/ir/task_emit.rs (annotate_task_emit_gates); src/config.rs (task_emit_prob); src/main.rs (--task-emit-prob); src/gen/mod.rs (generate_module and generate_design rolls); src/emit/sv.rs (task_emit_gate, render_gate_task_decl, render_gate_task_call); src/metrics.rs (num_emitted_combinational_tasks); src/matrix_scenarios.rs (build_task_emit_sweep_scenarios); src/matrix_runner.rs (emitted_combinational_task, saw_combinational_task_emit); book/src/structured-emission.md (The third surface); docs/decisions/0014-structured-emission-third-surface-combinational-task.md; docs/tasks/STRUCTURED-EMISSION-EXPANSION.md (.6b.2b)
reverify: 'mkdir -p .cache/scratch && out=$(mktemp -d .cache/scratch/single-task.XXXXXX) && TMPDIR="$PWD/$out" ./target/release/anvil --seed 1 --task-emit-prob 1.0 --flop-prob 0.0 --constant-prob 0.0 --gate-struct-weight 0 --min-width 4 --max-width 4 --min-inputs 2 --max-inputs 3 --min-outputs 1 --max-outputs 1 --max-depth 2 > "$out/mod_1_0000.sv" && rg -Fq "task automatic shr_0__t" "$out/mod_1_0000.sv" && TMPDIR="$PWD/$out" verilator --lint-only "$out/mod_1_0000.sv"'
---

# `STRUCTURED-EMISSION-EXPANSION.6b` — the combinational `task automatic` emit-projection

ANVIL's **third richer-structured emission surface**
(decision [`0014`](../decisions/0014-structured-emission-third-surface-combinational-task.md))
re-renders a selected combinational gate as a `task automatic` called from
`always_comb` instead of an inline `assign <wire> = <op>;`. It is the
decision `0012` single-gate `function automatic` projection expressed as a
*procedural* `task` (an `output` arg written from `always_comb`) rather than a
value-returning `function` — a genuinely distinct elaboration surface.

- **Turn it on.** Set `--task-emit-prob` or `task_emit_prob` in a JSON
  config. The probability range is `0.0..=1.0` and the default is `0.0`.
  Build the release `anvil` and have Verilator on PATH to run the compact
  combinational example above.
- **What qualifies:** the gen-time pass
  `crate::ir::task_emit::annotate_task_emit_gates` rolls the probability on the
  seeded RNG per *qualifying* candidate and marks the winners in
  `Module.task_emit_gates` (`BTreeSet<NodeId>`, an emitter-surface annotation —
  flat IR / validators / CSE / `canonical_module_signature` untouched, disjoint
  from the sibling gate sets). The candidate set is **identical to
  `function_emit`**: an ordinary combinational `Gate` with `≥ 1` operand,
  excluding structured selectors (`CaseMux` / `CasezMux` / `ForFold`) and
  `Slice` bit-selects. It runs **after** the `function_emit` and
  `generate_loop` passes (so an already-marked gate is excluded — the four
  emit-projections are mutually exclusive on a gate) and skips Phase-5
  `param_env` modules.
- **Excluded (still emitted inline — nothing retired):** structured selectors
  (their own procedural rendering) and `Slice` (a full-width param would trip
  `-Wall UNUSEDSIGNAL`, the `function_emit` reason).
- **Rendering (`src/emit/sv.rs`):** for a marked gate `<wire>`, a task section
  (after the generate-loop section) emits
  `task automatic <wire>__t(output logic [W-1:0] o, input logic [Wi-1:0] a0, …);
  o = <op over a0..a{n-1}>; endtask` (`render_gate_task_decl`, whose body
  **reuses `render_gate_function_body` verbatim**) + `logic [W-1:0] <wire>__tv;`
  + `always_comb <wire>__t(<wire>__tv, <operand refs>);` (`render_gate_task_call`),
  and the per-gate assign loop rewrites the marked gate's assign to the
  passthrough `assign <wire> = <wire>__tv;` (the `task_emit_gate` defensive
  accessor gates it). This is the **output-var + passthrough** integration:
  `<wire>` stays a continuous-assign net, only the gate's own drive changes
  (the `function_emit` parallel).
- **Behaviour-preserving / combinational only:** the task writes exactly the
  gate's value into `<wire>__tv`, so the module's behaviour is unchanged. A
  flop's `Q` is a leaf parameter — the task never recurses through a register
  edge or instance boundary.
- **Introspection:** `Metrics::num_emitted_combinational_tasks`
  (`= m.task_emit_gates.len()`) surfaces in the `--introspect` `module_metrics`
  (schema `1.10`); default-off reads `0`.
- **Downstream gate.** `tool_matrix --task-emit-gate` sets the task
  probability to 1.0 in one combinational scenario per strategy. The
  emitted task flag and clean acceptance by Verilator and the selected
  Yosys plans light `saw_combinational_task_emit`. Add `--yosys-mode both
  --iverilog-compile` to run all four checks from the twelve-module
  `anvil-task-emit-gate-r1` record. In mixed-projection reports, the
  `task automatic` text test also lights `emitted_combinational_task`
  for multi-output tasks. Use `num_emitted_combinational_tasks` for the
  single-gate count. `STRUCTURED-EMISSION-EXPANSION-2.6` owns the flag repair.

See [[structured-emission-third-surface-combinational-task]] for the decision
(why a `task` third, over nested `generate` / `interface` / `modport`),
[[combinational-function-emit]] and [[generate-loop-emit]] for the sibling
surfaces, and `book/src/structured-emission.md` for the user-facing
walk-through.
