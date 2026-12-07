---
id: acceptance-divergence
title: How to detect cross-tool acceptance divergence — the `tool_matrix --divergence` column, the `anvil hunt --divergence` axis, and the MCP `divergence` tool
answers:
  - "how do I detect when one tool accepts and another rejects ANVIL output"
  - "how do I run an acceptance-divergence check"
  - "how do I turn on the tool_matrix divergence column"
  - "how do I run anvil hunt with divergence detection"
  - "how do I find verilator-vs-yosys acceptance disagreements"
  - "what is a DivergenceReport and what fields does it have"
  - "how is acceptance divergence different from --diff-sim"
  - "how do I detect tool-version-vs-version disagreement"
  - "is the divergence version axis exposed over MCP or the CLI"
  - "how do I confirm the divergence detector works end to end"
  - "what does saw_acceptance_divergence mean"
date: 2026-06-17
status: current
tags: [divergence, acceptance, downstream, tool_matrix, hunt, mcp, reproducer, usability, north-star]
evidence: src/divergence/mod.rs (`divergence::run` / `classify_report` / `classify_version_mismatch` + `DivergenceReport`/`ToolDecision`/`Divergence`/`DivergenceOptions`); src/downstream/mod.rs (`tool_verdict` + `validate`/`validate_tool_specs`/`ToolSpec`/`ToolInvocation.version`/`tool_version`); src/matrix_plan.rs (`--divergence`); src/matrix_runner.rs (`unit_divergence` + `saw_acceptance_divergence`); src/hunt/mod.rs (`HuntRequest.divergence` → `acceptance_divergence` finding); src/mcp/mod.rs (the controlled `divergence` tool `run_divergence`); src/main.rs (`anvil hunt --divergence`); tests/divergence_e2e.rs (the real-tool e2e gate); book/src/synthesizability.md ("Acceptance divergence across tools"); book/src/agent-mcp.md (the `divergence` tool); docs/decisions/0019-acceptance-divergence-hunting.md
reverify: "set -o pipefail; ANVIL_SANDBOX_ROOT=$PWD/.cache/scratch/acceptance-compare-card ./target/release/anvil hunt --seed 1 --seeds 3 --tools verilator,yosys --yosys-mode both --divergence | python3 -c 'import json,sys; s=json.load(sys.stdin)[sys.argv[1]]; sys.exit(0 if s[sys.argv[2]] == 3 and s[sys.argv[3]] == 0 and not s.get(sys.argv[4]) else 1)' summary n_clean n_failures tools_not_run"
---

# `ACCEPTANCE-DIVERGENCE-HUNTING` — detecting cross-tool acceptance divergence

ANVIL compares how downstream tools respond to the same generated RTL. When
verdicts differ, check the selected language mode and supported construct
subset before attributing the result. `--diff-sim` compares simulation traces
after tools accept the design. The opt-in acceptance comparison is shared by
the following entry points under decision [[acceptance-divergence-hunting]].

- **`tool_matrix --divergence`** — a per-unit `DivergenceReport` over the tools
  the matrix already ran (no extra spawn; no tool-clean precondition):
  ```
  cargo run --bin tool_matrix -- --divergence --out ./tool-matrix
  ```
- **`anvil hunt --divergence`** — a swept finding with
  `detection = "acceptance_divergence"` (not minimized — the `validate` oracle
  can't preserve a cross-tool *disagreement*):
  ```
  anvil hunt --seed 1 --seeds 16 --tools verilator,yosys --divergence
  ```
- **the MCP `divergence` controlled tool** — for an agent (single `(seed, config)`
  shim over `divergence::run`; caches each divergent `run_id`; audit-logged).

`downstream::tool_verdict` supplies each reported verdict. `accept`, `warn`, and
`reject` form the `accept_reject`, `accept_warn`, and `warn_reject` comparison
classes. A crash goes on the rejecting side and keeps its `crash` verdict.
Timeouts, interruptions and failures to start stay outside the cross-tool
comparison. `--yosys-mode both` supplies one label per synthesis plan.

The reverify command needs a release build and Verilator and Yosys on `PATH`.
It checks three completed DUTs with both Yosys plans. Run
`cargo test --release --test divergence_e2e -- --include-ignored --test-threads=1`
for the portable classification fixture and the real-tool agreement tests.

`saw_acceptance_divergence` is **opportunistic, never a required gate** — on
valid-by-construction RTL the steady state is that all tools **agree**
(`diverged: false`), so a required-divergence gate would fail on clean output.

The **tool-version-vs-version** axis (one allow-listed kind, two caller-supplied
binaries — e.g. `verilator-5.046` vs `verilator-4.228` — classified
`version_mismatch`) is a **library surface only**
(`downstream::validate_tool_specs` + `DivergenceOptions.tool_specs`): an
allow-listed kind with an arbitrary caller-supplied binary path is a larger trust
surface than the fixed-binary tools, so it is deliberately **not** exposed over
MCP/CLI (decision `0019` `.2f` follow-up; nothing retired).

See [[acceptance-divergence-hunting]] for the design (the verdict/classifier, the
report shape, the three surfaces, the reproducer reuse, the honesty boundary) and
`book/src/synthesizability.md` → "Acceptance divergence across tools" for the
user-facing contract.
