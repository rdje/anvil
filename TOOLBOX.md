# ANVIL Toolbox

The catalog of **ANVIL's own diagnostic instruments** — the tools ANVIL ships to
*pinpoint issues ANVIL may have* — plus the **acceptance-checklist template** every
code change must satisfy before it commits.

This file is part of the doctrine-enforcement kit (`DOCTRINE_ENFORCEMENT.md`). The
`TASK-TREE-OWNERSHIP` doctrine (`scripts/check_task_tree_ownership.sh`) gates the
co-staging the checklist in Part 2 depends on; the acceptance gate itself is the
`COMMIT.md` workflow.

> When a generated artifact misbehaves — a downstream tool rejects it, a flop drives the
> wrong thing, an output looks trivial, a knob seems to fire by chance, two tools
> disagree — reach for the matching instrument below **first**, before reading `src/`.
> ANVIL is built to be introspected: every fact about a run is queryable, and every
> finding reduces to a minimal, reproducible seed+knobs bundle.

---

## Part 1 — ANVIL's diagnostic toolbox

All instruments are deterministic for a fixed `(seed, knobs)` and emit no wall-clock /
thread / colour noise, so their output is itself re-checkable evidence.

**How to read a catalogue row, and where the rest of it lives.** Sections 5–7 and 9–12
carry one row per **member**: the instrument, a one-line summary of what it pinpoints, and
its invocation. That row is the whole front door — the full account of what the instrument
pinpoints, and what it emits, is its record under [`docs/toolbox/`](docs/toolbox), reached
by the row's own link. The split is decisions [`0098`](docs/decisions/0098-a-part-whose-contract-is-one-row-per-member-is-bounded-at-the-member.md) and
[`0099`](docs/decisions/0099-the-tier-1-read-budget-is-a-bound-nothing-summed-to.md): this file
is a mandatory-in-full Tier-1 read, and a read contract cannot carry a member list whose growth
law is one row per instrument. Sections 1–4 and 8 are unchanged, and that is derived rather than
tidy — their rows document ANVIL's own CLI and MCP surfaces, which name no repository file, so
they are not members of anything. The row set and the member set are held at exact parity in
both directions by `ENUMERATION-PARITY` pair 11.

### 1. Construction introspection — *"why did the generator build this?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `--trace <low\|medium\|high\|debug>` (`--trace-file F`) | the exact construction path: strategy chosen, phase transitions, per-cone/per-frame events, motif dispatch, terminal picks, anti-collapse rollbacks, every `pick_gate` / intern / depth/width/NodeId (`debug`) | `anvil --seed 42 --trace high` | deterministic trace to stderr (or `--trace-file`) |
| `--dump-config` | the *effective* knobs after `default → --config → --profile → explicit → seed` resolution — the first thing to check when a run behaves unexpectedly | `anvil --seed 42 --profile deep-hierarchy --dump-config` | effective `Config` as JSON |
| `--metrics` | post-hoc structural telemetry (35+ per-module counters + hierarchy metrics) — did the knob actually fire? how many flops / shared nodes / emitted functions? | `anvil --seed 42 --metrics` | metrics JSON to stderr |

### 2. Structural / semantic introspection — *"what does the emitted IR actually depend on?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `--introspect` (schema `1.31`) | the SCHEMA-DERIVED projection of `Config`/`Metrics`/`DesignMetrics` + a content-addressed `run_id` + the `coverage_readout` (per-knob/per-category achieved fire rates + gate/operand/depth histograms) | `anvil --seed 42 --introspect` | introspection JSON to stdout (single-artifact run; `docs/AGENT_INTROSPECTION_SCHEMA.md`) |
| MCP `analyze` | derived-relation queries over the DUT IR (fourteen kinds): `output_support` (an output's transitive support cone), `input_reach` (its dual fan-out), `flop_reset_provenance` (per-flop reset/data provenance), `module_reachability` (which modules a design reaches from the top), `flop_dependencies` (per-flop register-to-register predecessors/successors + self-feedback flag), `memory_provenance` (per-inferrable-memory shape + its read/write-port support cones), `fsm_provenance` (per-generated-FSM shape + its transition-select `sel` support cone), `node_drivers` (per-node immediate 1-hop driver adjacency + `GateOp`), `node_readers` (its transpose — per-node immediate 1-hop reader adjacency), `instance_provenance` (per-child-instance descent — each child output's support cone built inside the child module's graph; design-only), `instance_input_bindings` (its parent-side dual — the parent node driving each child input port), `longest_path` (one representative longest combinational fan-in path per target — the gate chain realizing `output_support`'s `cone_depth`; the witness for the scalar depth), `node_reach` (per-node transitive combinational fan-OUT — the output ports + flop `D` cones it reaches; the transitive complement to `node_readers`, the node-addressed generalization of `input_reach`), `reach_path` (per-node longest combinational fan-OUT path — the gate chain to a boundary sink; the forward complement to `longest_path`, the path-witness for `node_reach`) | `anvil-mcp` tool `analyze` `{query, target}` | derived-relation JSON (no new computed truth) |
| MCP `coverage` / `coverage_gaps` | the achieved-coverage readout (same as `--introspect`'s `coverage_readout`) and the recorded `tool_matrix` gap list | `anvil-mcp` tools `coverage` / `coverage_gaps` | coverage JSON |

### 3. Downstream acceptance — *"does a tool reject ANVIL's output, and which one?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `validate` (CLI/MCP) | per-tool accept/warn/reject verdicts through the hardened allow-list runner (`verilator`/`yosys`/`iverilog`/`sv2v`/`slang`) + the `tool_verdict` classifier | `anvil-mcp` tool `validate` `{sv, tools}` | per-tool `ToolReport` |
| `tool_matrix` | the repo-owned scenario sweeps and gates: `--phase1..4-gate`, the structured-surface `--function-emit-gate` / `--generate-loop-gate` / `--task-emit-gate` / `--cone-function-gate` / `--multi-output-task-gate`, `--signoff-knob-sweep-gate`, `--sv-version-gate`; `--yosys-mode <without-abc\|with-abc\|both>`, `--iverilog-compile`, `--sv2v`, `--slang`, `--netlist-equiv` | `cargo run --bin tool_matrix -- --out ./tm --phase4-hierarchy-gate --yosys-mode both` | per-module/-design pass-fail + `tool_matrix_report.json` (`coverage_gaps = []` is the exit criterion) |
| `tool_matrix --diff-sim` | **semantic** disagreement: cross-simulator trace mismatch (iverilog ↔ verilator), not just acceptance | `cargo run --bin tool_matrix -- --diff-sim --out ./tm` | per-DUT `diff_sim` field + `saw_design_with_cross_simulator_agreement` |
| `divergence` (CLI/MCP; `tool_matrix --divergence`) | **acceptance** disagreement: one tool accepts while another warns/rejects valid-by-construction RTL | `anvil-mcp` tool `divergence` / `anvil hunt --divergence` | a `DivergenceReport` (accept_reject / accept_warn / warn_reject classes) |

### 4. Reduce a finding to a minimal reproducer — *"what is the smallest failing case?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `minimize` (CLI/MCP) | the minimal still-failing RTL for a rejected artifact (budgeted shrink) | `anvil-mcp` tool `minimize` `{sv, tools, budget}` | minimized `.sv` + trace |
| `anvil hunt` | the turnkey loop: fuzz a deterministic seed sweep → detect (reject/warn, optional `--diff-sim` / `--divergence`) → auto-minimize → emit a self-contained reproducer bundle | `anvil hunt --seeds 100 --tools verilator,yosys --yosys-mode both --out ./bundle` | a JSON `HuntReport` + per-finding reproducer bundle (`--out`) |
| `manifest.json` | the seed + **effective knobs** that produced any `--out` artifact — the reproduction key to attach to every bug report | written per `--out` run | `manifest.json` (per-module / per-design) |
| MCP `anvil://artifact/<run_id>/{sv,introspection}` | the cached artifacts for a hunt finding's `run_id`, served as resources | `anvil-mcp` resource read | the `.sv` / introspection doc |
| `scripts/hunt_sweep.py` | **the corner a seed sweep never leaves.** `anvil hunt` fuzzes seeds at ONE knob profile, so a campaign run at defaults re-measures the corner every snapshot and every gate already cover; this drives the **knob axis** — one default control, four presets, and six breadth profiles (motifs, types, qualifiers, dedup/identity, duplication, and `all-live`). The mixed profile targets IEEE 1800-2012 and includes nested generation; `sv2023-upopts` covers the 2023 overlay. The four curated profiles are **derived through the binary** (`anvil --profile X --dump-config`), never copied — `presets()` is already their authority (`0033`). **Its load-bearing part is a floor, not the loop:** it fails **earlier** than the binary and names the offending **profile**, where `anvil --config` names only the key. It was once the *only* guard — `Config` carried no `deny_unknown_fields`, so a config with `fsm_prob` typed `fsm_probb` at `1.0` emitted output byte-identical to the default and exited `0`, which would have made a hand-written profile set measure the default under eleven names. **Repaired at `KNOB-ERGONOMICS-AND-PRESETS.3` (`2026-08-15`)**: an unknown key is now a named, non-zero error. The floor is kept as belt-and-braces. Every override key is therefore checked against the key set `--dump-config` really emits, and an unknown one is a **hard failure** (exit `2`). The firing census splits a profile's declared surface four ways because they are four different facts, and only one of them is a defect signal: **never rolled** (roll-capable, `0` attempts — the pass does not run in this lane) is not *rolled and lost*, and neither is **not roll-based**, whose silence is correct. Roll-capability is **derived from the binary** (`anvil --steer <name>=1.0` exits `1` on a non-knob), after a first cut pinned a list and cried wolf on the two duplication *thresholds* beside a real finding | `python3 scripts/hunt_sweep.py --derive-only --firing-seeds 20` · `--profiles <a,b>` · `--seeds N` · `--diff-sim` · `--swarm` · `--self-test` | paired failure rates and diagnostic signatures in swarm mode, or per-profile firing verdict, then per-profile cost / clean / findings, then every finding with its `run_id`. **18 `--self-test` rows**, 11 of them rung R1 and `S11`–`S17` using real generated manifests or resolved configs — `S1` is the unknown-key floor, `S3` deletes a profile's overrides so it collapses onto the control, `S8` requires the roll-capability probe to reject a fabricated name **and** accept some real knob (a phrasing no new `KnobId` row can go stale against), and `S9` uses a synthetic silent declaration to verify both probe-controlled buckets. `S13`–`S15` check motif, type and nested-loop coverage; `S16` checks identity prerequisites and `S17` checks both emitted duplication shapes. **NOT a gate**: the exit code is instrument health, so a campaign that finds ten rejections exits `0` while a tripped floor exits `2` |

### 5. Reproducibility & resource safety — *"is the output still byte-stable, and is the run bounded?"*

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`tests/snapshots.rs`](docs/toolbox/snapshots-insta.md) | byte repeatability across canonical runs and an export for comparing revisions | `cargo test --test snapshots` |
| `--max-rss-mb <MiB>` / `--ram-abort-pct <1..=100>` | runaway memory inside ANVIL's own process — abort an `--out` run cleanly (exit `99` + seed+knobs on stderr) once RSS / host RAM% crosses the ceiling (output: clean deterministic abort; never changes emitted RTL) | `anvil --seed 42 --count 1000 --out ./g --max-rss-mb 8192` |
| [`scripts/ram_guard.sh`](docs/toolbox/ram-guard.md) | runaway memory in an *external* job (a heavy `cargo test` / matrix sweep) — kill it before the host thrashes. | `scripts/ram_guard.sh --threshold 90 --log .cache/run.log -- cargo test` (note the `--` separator) |
| [`scripts/hooks/block_status_destroying_pipe.sh`](docs/toolbox/hooks-block-status-destroying-pipe.md) | a verification command piped into anything — `cargo test \| tail -25` reports **tail's** status (always `0`), so a failing run reads as a pass and the transcript is truncated on top. | fires automatically; the tracked control is `scripts/hooks/probe_block_status_destroying_pipe.sh` (56 cases), and `BLOCK_HOOK=<file>` points it at a `git show HEAD:` baseline to prove a head addition is load-bearing |
| [`scripts/commit_slice.sh`](docs/toolbox/commit-slice.md) | a commit message destroyed by a cleanup that ran although the commit did **not** land, and a source change landing without the tests that read what it builds. | `scripts/commit_slice.sh` (replaces the hand-sequenced `git commit -F …` then `truncate -s 0 …`) |
| [`scripts/measure_test_cost.sh`](docs/toolbox/measure-test-cost.md) | **which tests** a slow `cargo test` target actually spends its time in | `scripts/measure_test_cost.sh pipeline 8` then `TEST_NAMES_FILE=top.txt scripts/measure_test_cost.sh pipeline 1` |
| [`scripts/probe_commit_slice.sh`](docs/toolbox/probe-commit-slice.md) | **which shell separator actually destroys an unlanded message** — the question the KM card got wrong for a week. | `bash scripts/probe_commit_slice.sh` |

### 6. Gate quality — *"can this check actually fire, and did my experiment run?"*

The instruments above pinpoint issues in ANVIL's **artifacts**. This one pinpoints an issue in
ANVIL's **gates** — or rather in the experiment used to trust one.

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`scripts/mcp_surface_census.py`](docs/toolbox/mcp-surface-census.md) | Shipped CLI options and live MCP tool and configuration fields. | `python3 scripts/mcp_surface_census.py` |
| [`scripts/negative_control.sh`](docs/toolbox/negative-control.md) | whether a mutation lands and a passing baseline fails for the expected reason. The probe verifies restoration and accepts named Cargo test failures or explicit compiler errors. | `scripts/negative_control.sh probe <file> '<perl-subst>' <expectation> <cmd…>` · `baseline <cmd…>` · `--self-test` |
| [`scripts/ci_verdict.sh`](docs/toolbox/ci-verdict.md) | **CI's verdict for a commit, and above all when there ISN'T one** — the `COMMIT.md` step 11 obligation `0057` says no gate can carry, made runnable. Three outcomes, never two; it replaces `gh run watch --exit-status`, which cannot run non-interactively at all. | `scripts/ci_verdict.sh` · `--sha <rev>` · `--timeout-seconds N` |
| [`scripts/control_ci_verdict.sh`](docs/toolbox/control-ci-verdict.md) | whether that reader can tell its **three** outcomes apart — and, the half that matters more, whether *could not determine* stays out of the other two. | `bash scripts/control_ci_verdict.sh` |
| [`scripts/hygiene.sh`](docs/toolbox/hygiene.md) | **a local hygiene verdict that is not CI's verdict** — `fmt` + `clippy` run on the toolchain `ci.yml` itself pins, READ rather than copied, so E3 and E4 share one lint set and `.21`'s bump reaches both with one edit. Three outcomes: a gate that cannot run refuses BY NAME and never falls back to the default toolchain. | `scripts/hygiene.sh` · `--with-tests` · `--print-toolchain` |
| [`scripts/check_dependency_advisories.sh`](docs/toolbox/check-dependency-advisories.md) | Checks `Cargo.lock` offline against the selected crates.io advisory snapshot and reports both input digests. | `scripts/check_dependency_advisories.sh refresh` · `scripts/check_dependency_advisories.sh check` |
| [`scripts/control_hygiene.sh`](docs/toolbox/control-hygiene.md) | whether that reader **refuses every way of not having a pin** — a renamed key, a commented-out one, a job-local one, `release.yml`'s MSRV pin standing in for it — while staying silent on the real file, and whether the refusal is what decides. 27 rows. | `bash scripts/control_hygiene.sh` |
| [`scripts/pin_freshness.sh`](docs/toolbox/pin-freshness.md) | **a pinned lint toolchain that has silently gone stale** — the cost `.19` accepted when it pinned `ci.yml`. It cannot be a doctrine (§4(3) forbids the network), so it is an instrument named at `COMMIT.md` step 11, exactly like `ci_verdict.sh`. Three outcomes; `rustup check`'s own exit code is **not** used as one — measured **100** while reporting an available update. | `scripts/pin_freshness.sh` |
| [`scripts/control_pin_freshness.sh`](docs/toolbox/control-pin-freshness.md) | whether that reader can tell **stale** from **fresh** — including `1.100.0` vs `1.98.0`, which a string comparison gets backwards, and an absent `stable` line, which must never read as a clean bill of health. 20 rows. | `bash scripts/control_pin_freshness.sh` |
| [`scripts/registry_derivation_census.py`](docs/toolbox/registry-derivation-census.md) | **a registry sentence that derives a number the declaration beside it no longer holds** — §9's blind spot inside the registry, where the mode re-derives the number and never reads the prose. **Not a gate:** after the repair the best predicate still fires 6 times with **0** real, which is why [`0111`](docs/decisions/0111-a-derivation-states-the-formula-and-a-dated-instantiation.md) refuses one. | `python3 scripts/registry_derivation_census.py` · `--self-test` |
| [`scripts/control_hook_modes.sh`](docs/toolbox/control-hook-modes.md) | whether the driver's **hook-mode meta-check** can fire — git **silently skips** a hook it cannot execute, so one lost mode bit turns E3 off for every clone with no signal, and the leg sits in a meta-check that almost never speaks. 11 rows, and no file's mode is touched. | `bash scripts/control_hook_modes.sh` |
| [`scripts/control_pass_order_claims.sh`](docs/toolbox/control-pass-order-claims.md) | whether `PASS-ORDER-CLAIMS` can fire — and, the half that matters more, whether it stays **silent** on the tenth surface's own correct sentences. **The carrier is the ORDER, not the prose** wherever a row can be written that way: `A1` swaps two passes and edits no document. Every row discriminates the **exit code**, because `2` (*the derivation could not be made*) must never read as a breach. **Writing it found two defects in the census** — a raw pre-filter that skipped any file whose only claim spanned a comment break, and a declaration outranking a pass name in **subject position**. 10 rows. | `bash scripts/control_pass_order_claims.sh` |
| [`scripts/control_tree_formatted.sh`](docs/toolbox/control-tree-formatted.md) | whether `TREE-FORMATTED` can fire — and, **the half that matters more, whether it stays SILENT on a docs-only commit**. That is not the usual reason: this is the only registered check that shells to a **toolchain**, and scope-awareness is the entire reason that is affordable, so a check firing correctly on an unformatted tree AND on a docs commit would have bought the class at the cost of every docs commit in every clone. Every row discriminates the **exit code** — `0` silent, `1` a breach, `2` *the gate could not run* — because collapsing the last two would erase the design the check exists to have. 11 rows. **Writing it hit `negative_control.sh`'s exit-9 class on the first try**: `apply` slurps with `perl -0777`, so the substitution needed `/m`, and the instrument said so rather than reporting a silent control. | `bash scripts/control_tree_formatted.sh` |
| [`scripts/control_workflow_parse.sh`](docs/toolbox/control-workflow-parse.md) | whether `WORKFLOW-PARSE` can fire — its first row replays the **real** `2026-06-21` line that kept a workflow from ever being scheduled | `bash scripts/control_workflow_parse.sh` |
| [`scripts/control_commit_msg_pattern.py`](docs/toolbox/control-commit-msg-pattern.md) | whether the commit-subject shape gate can **fire on a filename** — and whether it stays silent on every id shape this repository mints, checked against the extracted pattern **and** against the hook actually executing | `python3 scripts/control_commit_msg_pattern.py` |
| [`scripts/control_task_tree_index_probe.py`](docs/toolbox/control-task-tree-index-probe.md) | whether the index-recoverability probe's floor is scoped to the **table** or to the **section** — the difference between a floor and a nuisance. | `python3 scripts/control_task_tree_index_probe.py` |
| [`scripts/category_coverage_margin.py`](docs/toolbox/category-coverage-margin.md) | **how much MARGIN a fixed-seed coverage sweep has left** — the distance between the window a test declares and the worst seed at which the property it samples for actually first appears. `gate_categories_are_exercisable_end_to_end` reported `red_and` as an op the generator had stopped producing; it was still produced, at seed 38 instead of 23, against a window of **32** it had been clearing with **five seeds** nobody had measured. **The probe reads the literal config and operations from `tests/pipeline.rs` and verifies the effective settings with `--dump-config`** — `pick_gate`'s `bucket_live` only lets `compare`/`reduce` fire at width 1, so a hand-written table guessing width 4 measures the `total == 0` fallback and reports **209 gates and zero comparisons**, which a *0 gates* floor passes cleanly. **NOT a gate**: it runs the release binary per seed; the `cargo test` oracle owns the property, and what it cannot do is tell a **lost op** from a **spent margin**. | `python3 scripts/category_coverage_margin.py` · `--seeds N` · `--motifs` · `--counters` · `--hierarchy` · `--only <name>` · `--json` · `--self-test` |
| [`scripts/native_seed_window_margin.py`](docs/toolbox/native-seed-window-margin.md) | Observe ten native seed sweeps at their declared and doubled bounds in an isolated snapshot. Keeps the assertions and exact configs in place while recording first hits and cumulative counts. | `python3 scripts/native_seed_window_margin.py` |
| [`scripts/seed_window_partition.py`](docs/toolbox/seed-window-partition.md) | **which fixed seed windows have a margin that can be SPENT, and which have none.** A sweep written `for seed in 0..N` is two things wearing one syntax: an assertion AFTER the loop over accumulated state makes `N` a **budget** (shrink it and the test fails with the generator unchanged), while an assertion INSIDE it makes `N` a **sample size** and any `N ≥ 1` is sound. **THE CRITERION IS THE MODULE'S DOCSTRING AND WAS WRITTEN BEFORE ANY COUNT**, with one refinement fixed in advance — a sweep asserting both is classified by its POST-LOOP assertion, the only one a small `N` can starve. **THE UNIVERSE IS DECLARED AND WIDER THAN THE TREE THAT OPENED IT**: `COVERAGE-WINDOW-MARGIN.0` counted `0..<literal>u64` in `tests/pipeline.rs` and said so; this sweeps every tracked `*.rs` — **56** sweeps over **4** files, **4** of them in `src/`, closing a bound `.0`'s own Open Questions predicted. A **named** window is resolved from its `const`, never guessed. Measured `2026-08-31`: **23 existence · 25 invariant · 4 statistical · 4 unclassified**, and the residue is a **fourth shape the criterion did not name** — a post-loop threshold that is a *function of N*, where both sides shrink together — **ruled by reading and NOT tuned back into the predicate**. **THREE DEFECTS IT FOUND IN ITSELF, EACH PROVABLE WITHOUT THE COUNTS**: it took the innermost `fn` where the criterion says `#[test] fn`; its existential pattern put `\b` before an alternation whose branch begins with `>`, which can never hold, so it could not match `total_fires > 0` at all (**+9** sweeps once fixed); and four test `fn`s hold two sweeps each, so the after-region swallowed the next loop. **NOT a gate** | `python3 scripts/seed_window_partition.py` · `--json` · `--self-test` |
| [`scripts/frontier_integrity.py`](docs/toolbox/frontier-integrity.md) | a task tree's `## Current Frontier` that a session cannot act on unambiguously | `python3 scripts/frontier_integrity.py` · `--self-test` |
| [`scripts/lane_frontier_census.py`](docs/toolbox/lane-frontier-census.md) | **which roadmap LANES still have registered, workable leaves — and which have run dry.** | `python3 scripts/lane_frontier_census.py` · `--json` · `--self-test` |
| [`scripts/index_frontier_agreement.py`](docs/toolbox/index-frontier-agreement.md) | **a `docs/TASK_TREE.md` index row that contradicts the tree it advertises** — the sibling of the leg above, and the gap between them is why this class had no owner | `python3 scripts/index_frontier_agreement.py` · `--self-test` |
| [`scripts/part_change_gate.py`](docs/toolbox/part-change-gate.md) | **what a commit CHANGES in one part** — the reusable per-part harness, and its first assertion | `python3 scripts/part_change_gate.py` · `--self-test` · `--census` · `--replay` · `--basis` |
| [`scripts/pinned_git_tally_census.py`](docs/toolbox/pinned-git-tally-census.md) | a control row that asserts a **literal against a number git history moves** — stale on arrival, because the commit writing the literal is one of the commits it counts | `python3 scripts/pinned_git_tally_census.py` · `--json` · `--self-test` |
| [`scripts/control_markdown_tables.sh`](docs/toolbox/control-markdown-tables.md) | whether `TABLE-RENDER-FIDELITY`'s **three** assertions can fire | `bash scripts/control_markdown_tables.sh` |
| [`scripts/control_book_link_targets.sh`](docs/toolbox/control-book-link-targets.md) | whether **`BOOK-LINK-TARGETS` can fire**, and whether it stays silent on every near-miss. | `bash scripts/control_book_link_targets.sh` |
| [`scripts/control_nested_parts.py`](docs/toolbox/control-nested-parts.md) | whether the **nested part selector**'s three specified properties can fire — and whether the selector `0093` §(d) **refused** gets the opposite verdict from the one it specified. | `python3 scripts/control_nested_parts.py` |
| [`scripts/control_debt_dimension_departure.py`](docs/toolbox/control-debt-dimension-departure.md) | whether the **debt-dimension departure guard** can still fire after it was widened — and whether the ordering half it gained has a subject. | `python3 scripts/control_debt_dimension_departure.py` |
| [`scripts/sweep_controls.py`](docs/toolbox/sweep-controls.md) | **a control that is RED on the unmutated tree and that nothing re-runs** — `CLAIM_VERIFICATION.md` §7 item 4 (*fire every control and confirm it goes RED*) made re-runnable. | `python3 scripts/sweep_controls.py` · `--list` · `--only <substring>` · `--json` · `--self-test` |
| [`scripts/hand_rolled_restore_census.py`](docs/toolbox/hand-rolled-restore-census.md) | **a control that mutates a LIVE tracked file and puts it back ITSELF** rather than through `negative_control.sh`, which already owns the backup, the no-op refusal, mode fidelity and a verified restore. **The predicate is DYNAMIC and that is the design**: three predicates over script text report **1**, **2** and **26 of 90**, and all three miss the script that HAD the defect — its mutation target arrives through a variable and a function parameter, so no reading of the source can bound it. Runs every member in an isolated worktree and watches `st_mtime_ns`, which sees a mutation that was faithfully RESTORED — the case `git status` cannot. Measured `2026-08-30`: **4 hand-rolled, 4 delegating, 82 touching nothing — and 1 LEFT THE TREE DIRTY**, a fifth RED `sweep_controls.py` does not see — not because the live tree is special, but because the sweep's **own earlier members** create the `.cache/` the failing `cp` needs, *even from a fresh clone*. That figure read **0** until this instrument's own reset stopped preserving `.cache/` between members: **a convenient number produced by the harness's own precondition is the one to re-derive**. **NOT a gate** — the exit code is instrument health. | `python3 scripts/hand_rolled_restore_census.py` · `--json` · `--only <substring>` · `--self-test` |
| [`scripts/precommit_cargo_cost_replay.py`](docs/toolbox/precommit-cargo-cost-replay.md) | **what a pre-commit check that shells out to `cargo` costs in the regime a developer actually pays.** §4(7) kept `PASS-ORDER-CLAIMS` at pre-commit on **two** timings; `.4d` observed a third at **97.56 s**. There are **three** regimes — `cold`, `edited` (a real `src/` edit on a warm cache — the pre-commit case) and `warm` — and `touch`ing a file is a **fourth**, which re-links but recompiles nothing and is roughly what the original 3.52 s measured. So `edited` is replayed from **real commit diffs**. The invocation is **extracted** from `pass_order_census.py`, never typed. Floors on a sample that is indistinguishable from `warm` — the *harness manufactured the number* trap, guarded in advance. **NOT a gate**; wall-clock is nondeterministic and labelled. | `python3 scripts/precommit_cargo_cost_replay.py` · `--commits N` · `--json` · `--self-test` |
| [`scripts/concurrent_fixture_race_probe.py`](docs/toolbox/concurrent-fixture-race-probe.md) | **a fixture unique among TESTS and shared among PROCESSES** — two `cargo test` runs on one clone racing it, where the panic names the writer under test, not the fixture. | `python3 scripts/concurrent_fixture_race_probe.py` · `--rounds N` · `--serialize` · `--self-test` |
| [`scripts/shared_root_fixture_census.py`](docs/toolbox/shared-root-fixture-census.md) | **every path derived from the shared scratch root**, classified by whether two concurrent processes would share it — the population and the cry-wolf denominator behind `.11`'s refusal to gate it. | `python3 scripts/shared_root_fixture_census.py` · `--json` · `--self-test` |


**A CONTROL SWEEP READS THE LIVE TREE, SO NOTHING MAY EDIT THAT TREE WHILE ONE IS RUNNING.**
`sweep_controls.py` costs minutes and the temptation is to start it and keep working. Measured
at `-2.5c2`: a sweep launched before the live-doc edits reported **2 RED** controls and **4
that left the tree dirty**, and every one of them passed cleanly when re-run on a quiescent
tree. The controls were reading `MEMORY.md`, the owning task file and the registry *while they
were being rewritten*. This is the `cargo`-lock hazard below in a second guise, and it is worse
here because the contaminated verdict is **a list of named failures** rather than an inflated
number — it looks exactly like a finding, and chasing it costs more than the sweep saved. Run
it last, on a tree you have stopped touching, and re-run it if anything moved.

**Parallelism buys wall-clock and costs accuracy — say which one you are quoting.** Running the
per-test sweep `-P 8` inflates every figure by CPU contention, unequally, so it supports a **ranking**
and not a number. Measured at `CI-GATE-HEALTH.5a`: 7.1 % and 13.5 % inflation on the top two rows,
which did not reorder them. Sweep wide and contended to find the family; re-run `-P 1` on what it
promotes to get a figure worth writing down. And beware the hazard that leaf inflicted on itself —
a concurrent `cargo build` shares the `target/` lock, so *nothing else may touch cargo while a
timing run is live*; if something did, say which way the contamination errs.

**A nonzero exit is not automatically "the check fired", and conflating the two costs a control its
whole value.** `control_markdown_tables.sh` first reported **four PASSes it had not earned**: an
unescaped backtick inside the check's own failure message made bash exit **2** — a syntax error, not
a verdict — on every case, and a bare *"nonzero means it fired"* test read a gate that never ran as
a gate firing on all four defects. It is decision `0047`'s *the experiment never ran*, arriving
through the **verdict** instead of through the mutation, and no mutation-hygiene tool can catch it.
So a control must **discriminate the exit code**: `1` is a breach, `0` is silent, anything else is
*the check is broken* — and that discrimination is itself worth controlling, by re-breaking the
check and confirming the report changes.

**Reach for a mutation that cannot no-op first** (decision
[`0047`](docs/decisions/0047-negative-control-carrier-is-the-mutation.md), rung R1): an in-language
mutation inside a `#[test]`, a compiler-checked probe, a constructed fixture, a `git show HEAD:`
baseline, or a mutation-free test seam has no *match* step, so the failure this instrument catches
cannot occur. Use the instrument when the subject genuinely **is** file text. It is deliberately
**not** a registered doctrine: a control's mutation is reverted before the commit by construction,
so there is nothing for a gate to read.

**A parameter sweep is rung R1 and is usually available for free.** If the predicate under test
compares against a *constant you can pass in*, moving the constant proves the predicate is live
without touching a single file — so there is no substitution to mis-type and no `exit 9` to hit.
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.3` calibrated the read-path predicate this way, sweeping
`--read-limit` / `--truncate-limit` to **0 / 2 / 8** breaches and showing the 8 are exactly the
mandatory-in-full set. Prefer this over a mutation whenever the threshold is already a flag; if it
is not a flag, making it one is often cheaper than writing the control.

**Two ways a control against this instrument goes wrong, both hit at `.3` and both cheap to avoid:**

- **`perl -0777` means `^` and `$` do NOT anchor per line.** `apply` slurps the whole file, so
  `s/^## Tier 1 /…/` matches only if that text starts the *file*. A pattern that looks obviously
  correct returns `exit 9` — *the experiment did not run* — and the instrument is telling the truth.
  Drop the anchor, or add `/m`.
- **A "silent" control against a measuring instrument must be LENGTH-PRESERVING.** A census that
  reports byte counts fires on *any* byte change by construction, so `signal` → `sign` reads as
  "the control fired" when all it proved is that the file got shorter. Swap words of equal length
  (`stop` → `halt`) so the only thing that can move is the verdict. This is the **saturated
  instrument** trap of §7 in a second guise: check the proof is silent *before* the mutation, and
  make sure the mutation cannot move the proof for a reason unrelated to the claim.

### 7. Book readability — *"is the rendered book readable, and did my book edit change only what I meant?"*

The owner reviews the **book**, not the code (`COMMIT.md` §9), so a defect in the rendered HTML is a
defect in the only surface they see. These instruments measure that surface. **Every one below whose
region is `book/book-out/` needs `mdbook build book` run first** — stated as a property rather than
as a count, because the count was *"all three"* while the table already held five, and `.1f` added
two more (decision `0033`'s R1: remove the copy rather than maintain it).

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`scripts/book_prose_census.py`](docs/toolbox/book-prose-census.md) | wall-of-text blocks: every rendered prose block over a threshold | `scripts/book_prose_census.py --threshold 1500` · `--json` |
| [`scripts/book_list_signature.py`](docs/toolbox/book-list-signature.md) | a book edit that silently **changed list structure** — dropping a list item's continuation indent promotes the continuation out of its `<li>` and ends the list, with `mdbook build` exiting `0` | `--save F` before the edit, `--compare F` after |
| [`scripts/prove_words_unchanged.py`](docs/toolbox/prove-words-unchanged.md) | that an edit was **whitespace-only** — collapses all whitespace and requires byte-identity against a git ref. | `scripts/prove_words_unchanged.py --ref HEAD book/src/*.md` |
| [`scripts/prove_clauses_unchanged.py`](docs/toolbox/prove-clauses-unchanged.md) | that a **run-on → markdown-list** conversion dropped, invented, reworded or **reordered** no clause. | `scripts/prove_clauses_unchanged.py --ref HEAD book/src/*.md` |
| [`scripts/book_link_scan.py`](docs/toolbox/book-link-scan.md) | **a dead link in the RENDERED book** — the surface the owner reads, where `BOOK-LINK-TARGETS`' source-level check cannot see an anchor. | `mdbook build book` then `python3 scripts/book_link_scan.py` |
| [`scripts/book_link_source.py`](docs/toolbox/book-link-source.md) | **the same question asked of the AUTHORED side** — a second, independent derivation over `book/src/*.md`, modelling mdBook's `.md` → `.html` rewrite so the two can be reconciled. | `mdbook build book` then `python3 scripts/book_link_source.py` |
| [`scripts/prove_clauses_unchanged.py --allow-move`](docs/toolbox/prove-clauses-unchanged-allow-move.md) | that a **lift** — moving a run out of a container it does not fit into — dropped, invented, reworded or reordered no clause | `scripts/prove_clauses_unchanged.py --allow-move --ref HEAD book/src/*.md` |
| [`scripts/book_gate.sh`](docs/toolbox/book-gate.md) | **a local mdBook verdict that is not CI's verdict** — `ci.yml` steps 10 and 11 were the only CI steps with NO local mirror, and they are the two that were dark for nine weeks. Reads `CI_MDBOOK_VERSION` out of `ci.yml`, runs `mdbook test` under CI's rustdoc too, and REFUSES rather than skipping when that mdBook is absent. | `scripts/book_gate.sh` · `--print-version` · `--print-mdbook` |
| [`scripts/control_book_gate.sh`](docs/toolbox/control-book-gate.md) | whether that gate refuses **every mdBook that is not CI's** — and, the half that matters more, whether an ABSENT one is `exit 2` rather than a green for two steps that never ran. 39 rows. | `bash scripts/control_book_gate.sh` |

**Pick the proof that matches the edit, and know what it cannot see.** `prove_words_unchanged.py`
permits nothing, so it is the proof for a whitespace-only split and it is *useless* on a list
conversion (it fires by construction). `prove_clauses_unchanged.py` permits exactly the separators
and connectives a list conversion removes — and is therefore **blind to an edit that only adds or
removes an `and`/`plus`/`or`**, measured rather than assumed (`BOOK-PARAGRAPH-BLOBS.3b`). Its
`--allow-move` mode permits a *move* as well, and is therefore blind to **reordering** — the exact
property the default mode exists to have — so it is opt-in and must never be the only proof cited.
Neither sees a **paragraph break inserted inside a sentence**, and the census *rewards* one by
reporting a smaller block — see [[paragraph-split-can-cut-a-sentence-in-half]] for the source-level
predicate that does catch it.

**A lift takes two proofs, not one, because content and remainder are separate questions.**
`--allow-move` is the cheap re-runnable summary; on its own it cannot tell a lift from a shuffle. Pair
it with an explicit comparison of the *moved run's own sequence* (extract it from both sides and
require byte-identity) and of the *file with that run excised*. `BOOK-PARAGRAPH-BLOBS.3c` ran both:
14/14 items identical in order, and 54,791 = 54,791 normalized remainder chars.

**A control on a file the proof is already firing on proves nothing** — the instrument is
**saturated** and fires whatever you do. Both `.3b` and `.3c` hit this and had to move the carrier to
a file that still passes cleanly. Check that the proof is *silent before the mutation* before reading
any verdict from it.

**Use the list signature with either of them — each is blind exactly where the other fires.** Measured on one carrier
(a paragraph break inside a list item, given no continuation indent): the word proof reports `OK`
(90,542 → 90,542 normalized chars — it collapses the very whitespace that carries list nesting) while
the list signature **FIRES** on the changed content SHA. That blindness is by construction, not a bug;
`BOOK-PARAGRAPH-BLOBS.1` shipped exactly this regression with only the word proof in hand.

**The census is deliberately not a gate**, and is absent from `scripts/check_doctrines.sh`. Its
1,500-character default was read off a distribution — a reporting convenience, not a derived limit.
Nothing watches paragraph size and nothing may: the owner's `2026-11-04` instruction puts no size
limit on the book (`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`, user-facing book exception; `BOOK-PARAGRAPH-BLOBS.2`).

### 8. Retrieval-layer quality — *"does this card's evidence actually lead anywhere?"*

`KNOWLEDGE-MAP` asserts a fact card's `evidence:`/`reverify:` fields are **present**. It has never
asserted that a cited path exists, that the named file says anything about the card, or that a
`reverify:` covers more than one of the card's claims — and `UNGATED-PRACTICE-AUDIT.4` hit all three
at once with a card that sent readers to a file holding neither incident it was cited for.

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `scripts/measure_km_evidence.py` | a card whose `evidence:` leads nowhere — every cited path resolved and **classified**, because most unresolved paths are correct by design (`BANK` gate corpora are `EVIDENCE-CITATIONS`' subject, `ARCHIVED` `former_path`s are `ARCHIVE-RETRIEVAL`'s, `RETIRED` carries its own resolving git locator, and only `UNEXPLAINED` is a defect). Also reports the `reverify:`-coverage denominator over the **whole** fact set, `docs/knowledge` **and** `docs/decisions` | `python3 scripts/measure_km_evidence.py` | per-class counts, every `ARCHIVED` / `RETIRED` / `UNEXPLAINED` citation by file, the ARCHIVED self-description sub-count, and leg 3's vacuity verdict |
| `scripts/control_km_evidence.sh` | the census reporting a comfortable zero because its extractor matched nothing — a constructed fixture (`0047` rung R1) proving a missing path lands in `UNEXPLAINED`, an archive `former_path` in `ARCHIVED`, a bank corpus in `BANK`, a **resolving** locator in `RETIRED` while a non-resolving one and a bare *"retired"* do **not**, and that an **empty** fact set trips the floor | `bash scripts/control_km_evidence.sh` | 9 rows PASS/FAIL + exit status |

**Leg 3 is the one to read carefully: it prints a `0` and tells you the `0` is worthless.** The cheap
*"does the cited file mention what the card is about?"* predicate flags **0 of 128** — and the census
runs that same predicate against the pre-repair state of the card known to have been wrong, where it
**passes**, because two ordinary words from the card's id (`gated`, `workflow`) appear in a file that
says nothing about its subject. A predicate that passes the one case it was built for is measuring
nothing ([`0055`](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) §(c)),
so the verdict is printed beside the number rather than left for a reader to work out.

**Neither is a doctrine, and that is decided rather than pending.** A raw path-resolution gate fires
on 22 cards of which 21 are compliant — 95 % cry-wolf, measured — and a classified one would
re-implement two other doctrines' vocabularies to stay quiet about their artifacts. Both counts are
expected to move as the repository grows, which is what makes these instruments rather than gates.

**Reach for the census after retiring anything.** A retirement breaks every citation pointing at
what it removed, in files the retiring commit never touches, and **nothing observes that** —
`0053` left twelve such citations behind and they were found a week later, by census.
[`0056`](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) rules what may then be
edited (the **pointer**, additively; never the **claim**) and how the repair is earned: a `RETIRED`
citation must name a git locator that **resolves**, because a class granted to whatever an author
asserts about their own citation is the self-authorizing check this repository refuses everywhere
else. Rows **G** and **H** of the control are what prove that, and they are the ones to read.

### 9. Where an instrument's by-products go — *"I need somewhere to put this log"*

Every instrument above emits something an author then wants to keep for a few minutes: a
`--trace-file`, a `ram_guard --log` transcript, a `--out` corpus, a probe's throwaway sandbox, an
extracted table. **All of it goes under `.cache/scratch/`** — repo-relative, gitignored, on the
repository volume — and **never** under the temp directory a harness offers at start-up. The rule
behind that path is [`docs/decisions/0031`](docs/decisions/0031-ssd-volume-exclusivity.md) §1,
pointed at rather than restated; the default itself is stated in `SESSION_BOOTSTRAP.md` and in every
harness bootstrap pointer.

It is worth knowing *why* this sits in a toolbox rather than only in a decision record. The
violation that prompted it was committed by an author who had read `0031` twenty minutes earlier,
under a fully green `scripts/check_doctrines.sh` — because `scripts/check_no_boot_volume_refs.sh`
reads **tracked** files by construction and untracked scratch leaves no tree for any pre-commit
check to inspect ([`0054`](docs/decisions/0054-ungated-practice-treatments-and-the-prose-gate-limit.md)
§(d) declines widening it on exactly that structural ground). **Nothing will catch this for you.**
That is the whole reason the path is named next to the instruments that produce the files.

**Promote anything that outlives the slice.** A probe or checker that a later leaf will re-run is
evidence, not scratch, and belongs in `scripts/` — `UNGATED-PRACTICE-AUDIT.2` had to promote its own
census out of `.cache/scratch/` one commit after landing it, because a claim whose only leg is prose
is a claim nobody can re-check.

**The paragraph above is about the scratch an AUTHOR chooses. This instrument is about the scratch
TRACKED SOURCE creates**, which is the half a pre-commit check *can* see and which
`NO-BOOT-VOLUME-REFS` structurally cannot: that doctrine matches absolute-path **shapes**, and
`mktemp` names no path — its destination is resolved from the environment at runtime.

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`scripts/offvolume_scratch_census.py`](docs/toolbox/offvolume-scratch-census.md) | **a tracked script that creates scratch off the repository volume** — `0031` §1 at runtime, under a green driver. | `python3 scripts/offvolume_scratch_census.py` · `--json` · `--self-test` |
| [`scripts/artifact_cleanup.py`](docs/toolbox/artifact-cleanup.md) | Plans or removes owned scratch. It protects cited files, active fixtures and nested repositories, and holds the Cargo lock through incremental cleanup. Dry run by default. | `python3 scripts/artifact_cleanup.py` · `--apply` · `--record` · `--self-test` |

---

### 10. Live-document containment — *"is this document governed, and by what?"*

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` (decision [`0052`](docs/decisions/0052-live-document-size-containment-adoption.md))
requires every long-lived document to declare a lifecycle, an owner, a canonical source and
the operation that bounds it. These two modes are the derivation and the join; the limits,
milestones and checker are later leaves of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`.

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`scripts/live_doc_inventory.py`](docs/toolbox/live-doc-inventory.md) | which documents exist, how big they are on all five axes, and where reader-navigation and **author-overflow** routes lead | `python3 scripts/live_doc_inventory.py` · `--json` |
| [`scripts/live_doc_inventory.py --classify`](docs/toolbox/live-doc-inventory-classify.md) | a live document nobody has classified, a declaration naming a document that is not there, two records for one path, a lifecycle outside the doctrine's eight, or an unused class left unexplained | `python3 scripts/live_doc_inventory.py --classify` |
| [`scripts/check_live_doc_containment.py`](docs/toolbox/check-live-doc-containment.md) | **the registry read as a DOCUMENT** — the doctrine's *"each registry must itself be finite"*, which had **no subject** until `-2.7a` | `python3 scripts/check_live_doc_containment.py` · `--self-test` · `LIVE_DOC_REGISTRY=<path>` · `LIVE_DOC_DOCTRINE=<path>` |
| [`scripts/live_doc_inventory.py --axis-liveness`](docs/toolbox/live-doc-inventory-axis-liveness.md) | a two-axis cap pair with a **dead axis** — the pair implies a density (`bytes_cap / lines_cap`), and only the axis whose implied density crosses the surface's achievable band can ever bind. | `python3 scripts/live_doc_inventory.py --axis-liveness` |
| [`scripts/live_doc_inventory.py --authority`](docs/toolbox/live-doc-inventory-authority.md) | a `maintained_reference` declaration that has drifted from the tree | `python3 scripts/live_doc_inventory.py --authority` · `--json` |
| [`scripts/live_doc_inventory.py --partitions`](docs/toolbox/live-doc-inventory-partitions.md) | a declaration whose number has stopped following from the contract it was derived from, over **every record that declares PARTS**. | `python3 scripts/live_doc_inventory.py --partitions` · `--json` |
| [`scripts/control_partition_declarations.sh`](docs/toolbox/control-partition-declarations.md) | whether `--partitions` can fire, and — the half that matters more — whether it stays **silent** on a near miss. | `bash scripts/control_partition_declarations.sh` |
| [`scripts/live_doc_inventory.py --operations`](docs/toolbox/live-doc-inventory-operations.md) | a class requirement that is neither met nor named — the three **operation-bounded** classes (`rolling_ledger` 1 · `generated_projection` 1 · `archive_terminal` 2) share no arithmetic | `python3 scripts/live_doc_inventory.py --operations` · `--json` |
| [`scripts/control_operation_declarations.sh`](docs/toolbox/control-operation-declarations.md) | whether `--operations` can fire, and — the half that matters more — whether it stays **silent** on a near miss. | `bash scripts/control_operation_declarations.sh` |
| [`scripts/control_authority_declarations.sh`](docs/toolbox/control-authority-declarations.md) | whether `--authority` can fire, and — the half that matters more — whether it stays **silent** on a near miss. | `bash scripts/control_authority_declarations.sh` |
| [`scripts/control_per_part_inapplicable.py`](docs/toolbox/control-per-part-inapplicable.md) | whether the **fourth `per_part.status`** can fire, and — the half that matters more — whether admitting it forgave anything else. | `python3 scripts/control_per_part_inapplicable.py` |
| [`scripts/live_doc_inventory.py --state <surface>` · `--assume-quantum N`](docs/toolbox/live-doc-inventory-state-surface-assume-quantum-n.md) | **a compliance-state claim RECONSTRUCTED instead of read** — `-3.8b` published *"correcting the quantum discharges this debt"* from prose arithmetic over **two** axes | `python3 scripts/live_doc_inventory.py --state session-bootstrap --assume-quantum 2496` · `--json` |
| [`scripts/control_warning_milestone.py`](docs/toolbox/control-warning-milestone.md) | **three consumers of one milestone that did not agree, and whether the factoring that fixed them is real.** | `python3 scripts/control_warning_milestone.py` |
| [`scripts/live_doc_inventory.py --update-profile`](docs/toolbox/live-doc-inventory-update-profile.md) | what one **ordinary update** to a surface actually costs — the transaction quantum every milestone and every ceiling's headroom is derived from. | `python3 scripts/live_doc_inventory.py --update-profile` · `--json` |
| [`scripts/live_doc_inventory.py --debt`](docs/toolbox/live-doc-inventory-debt.md) | a surface past a declared target with **no owned remediation** | `python3 scripts/live_doc_inventory.py --debt` · `--json` · `--prev-registry F` |
| [`scripts/live_doc_inventory.py --binding-axis`](docs/toolbox/live-doc-inventory-binding-axis.md) | **which per-part axis blocks an author FIRST, and whether any reported mode tracks it.** `--debt` holds a per-part baseline monotonic on **all three** axes and reports headroom on **one** — its `per_part` branch reads `worst_bytes` against `ceiling["bytes"]` — so a collection whose LINE headroom reaches zero shows nothing in the mode that exists to watch per-part pressure. Measured `2026-08-31` over **20** partitioned collections: **13 bind on an axis no reported mode tracks**, and the registered instance is `docs/toolbox/` at **0 lines of 160** with **2** parts at the ceiling and **4** within 10 %, while `--debt` calls it comfortable at 12,295 of 13,312 bytes. The comparison is **relative, and that is a decision**: three incommensurable units mean `0 lines of 160` and `223 B of 585,728` are both at the wall and the byte figure is numerically larger, so the binding axis is the smallest `headroom / ceiling`. **It mints no limit and changes no verdict** — `-5.69` ruled that surfacing the axis is the whole treatment and **refused** a per-part warning milestone, because `warning = target − T` needs a per-part quantum and the quantum is measured in **bytes by construction** (a line is not a unit on every surface), so the axis that binds most often is the one with no `T` to subtract. **NOT a gate** | `python3 scripts/live_doc_inventory.py --binding-axis` · `--json` |
| [`scripts/control_debt_declarations.sh`](docs/toolbox/control-debt-declarations.md) | whether `--debt` can fire across all three dimensions, and — the half that matters more — whether it stays **silent** on a near miss. | `bash scripts/control_debt_declarations.sh` |
| [`scripts/singleton_part_quantum_probe.py`](docs/toolbox/singleton-part-quantum-probe.md) | **the PER-PART transaction quantum of every `maintained_reference` singleton, beside the FILE figure `--update-profile` reports.** | `python3 scripts/singleton_part_quantum_probe.py` · `--json` · `--self-test` |
| [`scripts/route_containment_probe.py`](docs/toolbox/route-containment-probe.md) | **every author-overflow ROUTE, joined against the registry** — the doctrine's *a route ending at an uncontrolled neighbour* fail item, which nothing asserted | `python3 scripts/route_containment_probe.py` · `--json` · `--self-test` |
| [`scripts/control_empty_sample_quantum.py`](docs/toolbox/control-empty-sample-quantum.md) | whether `--debt`'s **empty-sample allowance** leg can FIRE — and, the half that matters more, whether it stays SILENT on the near miss that separates it from the size of the number. | `python3 scripts/control_empty_sample_quantum.py` |
| [`scripts/roadmap_section_residue_probe.py`](docs/toolbox/roadmap-section-residue-probe.md) | **what `ROADMAP.md` is MADE OF, and how much of a closed phase the tree could already tell you** | `python3 scripts/roadmap_section_residue_probe.py` · `--json` · `--self-test` · `--subject F` |
| [`scripts/readme_section_residue_probe.py`](docs/toolbox/readme-section-residue-probe.md) | **what `README.md` is MADE OF, and which of its blocks a richer canonical source is already carrying** | `python3 scripts/readme_section_residue_probe.py` · `--json` · `--self-test` · `--subject F` |
| [`scripts/task_tree_index_recoverability_probe.py`](docs/toolbox/task-tree-index-recoverability-probe.md) | content in `docs/TASK_TREE.md`'s index table that exists **only** there — the per-row duplicate proof the containment doctrine's rule 5 requires *before* a row may be removed with a link. | `python3 scripts/task_tree_index_recoverability_probe.py` · `--corpus <layer>` · `--json` |
| [`scripts/task_collection_seal_probe.py`](docs/toolbox/task-collection-seal-probe.md) | **what a member LEAVING `docs/tasks/` would cost — before a byte moves.** | `python3 scripts/task_collection_seal_probe.py` · `--seal-set terminal\|open\|all\|none\|<TREE>…` · `--json` |
| [`scripts/control_task_collection_seal_probe.py`](docs/toolbox/control-task-collection-seal-probe.md) | whether that probe's floors can **fire** and — the half that matters more — whether it stays **silent** on a near miss. | `python3 scripts/control_task_collection_seal_probe.py` |
| [`scripts/collection_bound_operation_probe.py`](docs/toolbox/collection-bound-operation-probe.md) | **whether the operation a registry record names as a collection's MEMBER BOUND has a subject at all** | `python3 scripts/collection_bound_operation_probe.py` · `--json` · `--self-test` |
| [`scripts/task_part_pressure_probe.py`](docs/toolbox/task-part-pressure-probe.md) | **what a `docs/tasks/` part is MADE OF, how soon it reaches its ceiling, and — since `0102` — whether the member a session must open IN FULL can be opened in one call at all.** | `python3 scripts/task_part_pressure_probe.py` · `--history` · `--json` · `--target` / `--ceiling` / `--read-limit` (rung-R1 sweeps) |
| [`scripts/control_task_part_pressure_probe.py`](docs/toolbox/control-task-part-pressure-probe.md) | whether that probe's floors can **fire** and — the half that matters more — whether it stays **silent** on a near miss. | `python3 scripts/control_task_part_pressure_probe.py` |
| [`scripts/last_updated_field_recoverability_probe.py`](docs/toolbox/last-updated-field-recoverability-probe.md) | **whether a one-value metadata field is holding anything the repository could not get elsewhere** | `python3 scripts/last_updated_field_recoverability_probe.py` · `--json` · `--corpus <layer>` · `--worst N` |
| [`scripts/part_depth_probe.py`](docs/toolbox/part-depth-probe.md) | **what a PART is for each `maintained_reference` singleton — and whether that depth is the surface's own or the one that produces a better number.** | `python3 scripts/part_depth_probe.py` · `--json` · `--self-test` |
| [`scripts/rollover_minimal_cost_probe.py`](docs/toolbox/rollover-minimal-cost-probe.md) | **what a seal actually costs in the part it seals, and what open work it would strand** | `python3 scripts/rollover_minimal_cost_probe.py` · `--part TREE` · `--self-test` |
| [`scripts/tool_matrix_part_budget.py`](docs/toolbox/tool-matrix-part-budget.md) | **how large a reduction of a debt-pinned part may actually LAND in one commit** — the upper bound is the gate's own stale-headroom leg, asked rather than re-derived, beside the anatomy the operation is picked from. | `python3 scripts/tool_matrix_part_budget.py` · `--surface F` · `--fence ID` · `--json` · `--self-test` |
| [`scripts/km_projection_profile.py`](docs/toolbox/km-projection-profile.md) | **what `KNOWLEDGE_MAP.md` is MADE OF, and how much of it is one field copied** — the measurement that has to happen *before* a bound is designed, since a bound is fitted to whatever was measured. | `python3 scripts/km_projection_profile.py` · `--json` · `--self-test` |
| [`scripts/changes_recoverability_probe.py`](docs/toolbox/changes-recoverability-probe.md) | the same question for the retired `CHANGES.md`, and the surviving instrument of the measurement that justified deleting it | `python3 scripts/changes_recoverability_probe.py --layers` · `--rev REV` |
| [`scripts/task_tree_digest.py`](docs/toolbox/task-tree-digest.md) | **a task file too big to open in one read** — and the reflex to report that as *"this lane cannot be worked on"*. | `python3 scripts/task_tree_digest.py` · `<TREE>…` · `--detail` · `--open-only` |
| [`scripts/gen_task_index.py`](docs/toolbox/gen-task-index.md) | **the collection front door that has to be COMPLETE.** | `python3 scripts/gen_task_index.py` · `--check` · `--stdout` · `--json` |
| [`scripts/gen_dev_notes_index.py`](docs/toolbox/gen-dev-notes-index.md) | **the ledger's front door, which did not exist and could not have been a list.** | `python3 scripts/gen_dev_notes_index.py` · `--check` · `--stdout` · `--json` |
| [`scripts/control_dev_notes_index.py`](docs/toolbox/control-dev-notes-index.md) | whether the ledger index's floors can **fire**, and — the half that matters more — whether they stay **silent** on a near miss. | `python3 scripts/control_dev_notes_index.py` |
| [`scripts/control_task_index.py`](docs/toolbox/control-task-index.md) | whether that generator's floors fire, whether `--check` can tell fresh from stale from absent, and whether the front-door completeness clause fires | `python3 scripts/control_task_index.py` |
| [`scripts/live_doc_inventory.py --census`](docs/toolbox/live-doc-inventory-census.md) | a document the read contract obliges a session to read **in full** that cannot be read in one call | `python3 scripts/live_doc_inventory.py --census` · `--json` · `--read-limit` / `--truncate-limit` |
| [`scripts/km_consumer_census.py`](docs/toolbox/km-consumer-census.md) | **who reads `KNOWLEDGE_MAP.md`, and which of them reads its SHAPE rather than its name** | `python3 scripts/km_consumer_census.py` · `--json` · `--self-test` |
| [`scripts/km_catalog_duplication_probe.py`](docs/toolbox/km-catalog-duplication-probe.md) | **what an id-keyed lookup costs now that the only id-keyed surface is gone.** | `python3 scripts/km_catalog_duplication_probe.py` · `--json` · `--self-test` |
| [`scripts/control_knowledge_map_shards.sh`](docs/toolbox/control-knowledge-map-shards.md) | whether `KNOWLEDGE-MAP`'s **set-wide** derive-and-diff can fire, and — the half that matters more — whether it stays silent on every near miss. | `bash scripts/control_knowledge_map_shards.sh` |
| [`scripts/km_navigation_depth_probe.py`](docs/toolbox/km-navigation-depth-probe.md) | **what a RECURSIVE index costs a reader to descend** — measured on the **emitted** shard set, where `km_shard_boundary_probe.py` below sizes a *design* from a declared lower-bound cost model. | `python3 scripts/km_navigation_depth_probe.py` · `--target N` · `--bound N` · `--json` · `--self-test` |
| [`scripts/km_shard_boundary_probe.py`](docs/toolbox/km-shard-boundary-probe.md) | **whether a shard boundary actually BOUNDS a shard** — the design question the profile above cannot answer | `python3 scripts/km_shard_boundary_probe.py` · `--bound N` · `--audit` · `--json` · `--self-test` |
| [`scripts/mandatory_index_bound_probe.py`](docs/toolbox/mandatory-index-bound-probe.md) | **which adjectives of `maintained_reference`'s *"bounded complete mandatory index"* anything actually asserts** — and the answer is that **`bounded` is asserted by NOTHING**. | `python3 scripts/mandatory_index_bound_probe.py` · `--json` · `--self-test` · `--read-limit` / `--truncate-limit` (rung-R1 sweeps) |
| [`scripts/task_index_shard_boundary_probe.py`](docs/toolbox/task-index-shard-boundary-probe.md) | **whether a shard boundary bounds `docs/TASK_TREE_INDEX.md`, whose two declared sets have two different read paths** | `python3 scripts/task_index_shard_boundary_probe.py` · `--bound N` · `--shard-header N` · `--json` · `--self-test` |
| [`scripts/task_index_consumer_census.py`](docs/toolbox/task-index-consumer-census.md) | **who reads `docs/TASK_TREE_INDEX.md`, and who reaches it WITHOUT EVER NAMING IT** | `python3 scripts/task_index_consumer_census.py` · `--json` · `--self-test` |
| [`scripts/control_paged_index_shape.py`](docs/toolbox/control-paged-index-shape.md) | whether the **paged-index verdict** can tell a lookup page from a distributed member — the negative control for the eligibility narrowing `0079`'s `2026-08-17` amendment makes. | `python3 scripts/control_paged_index_shape.py` |
| [`scripts/control_task_index_shards.py`](docs/toolbox/control-task-index-shards.md) | whether the task-index shard set's **two** gates can fire, and — the half that matters more — whether they stay silent on the near miss that separates them. | `python3 scripts/control_task_index_shards.py` |

**"Too big for one read" is not "unreadable", and treating it as such cost a wrong
recommendation.** A whole-file read ceiling (262,144 B) bounds ONE call, not the file.
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16` was registered asserting that two capability
trees *"cannot be opened at all"* and therefore could not have their next leaf **chosen** —
by a session that had read a 272 KB file by slicing it minutes earlier. Corrected at `.16a`:
both stream end to end, and all four "unreachable" trees gave up status, lane, frontier and
open nodes in about two minutes. **Reach for `task_tree_digest.py`, `offset`/`limit`, or
`grep -n '^## '` to locate a section — never report a size as a blocker.** The measurement
the size claim had been standing in front of is the one that mattered: of 63 open nodes
across 88 trees, only **26 are leaves** and exactly **one** is in a capability lane.

**A residue figure is an UPPER BOUND, and the survivors are hand-checked as substrings
before one is called unique.** Both probes match **whole tokens**, so a name that appears in
the corpus only inside a *longer* name reports as existing nowhere: `.10a` had
`width_parameterization` survive against the entire tree while
`width_parameterization_prob` sits in six live documents. The bias is kept deliberately —
substring subtraction would turn a stated over-count into an unstated under-count, which is
the direction that loses information — so the rule is procedural rather than algorithmic:
read the **anatomy**, not the percentage, and `git grep` every non-prose survivor. `.8a`
concluded *seal, do not delete* from a percentage and `.8a2` reversed it from the buckets.
The general lesson is a card: [[an-exact-token-residue-cannot-see-its-own-prefix]].

**The universe is *live documents*, not `*.md`, and that distinction cost a real miss.**
The first form globbed `*.md` and reported `residual 0` while `.cursorrules` and
`.windsurfrules` — tracked prose with no extension — sat outside it. The set is now derived
from `scripts/check_memory_architecture.sh`'s own `BOOTSTRAP_FILES` array, so it widens
itself. The general lesson is a card:
[[a-clean-residual-only-covers-its-own-universe]].

**`docs/live-doc-registry.json` is data, and what it does not yet contain is deliberate.**
It carries lifecycle, canonical source, owner and the information **role** that produced
each class. It carries **no limits** — a record with no limit is *unmeasured*, never
*compliant*, and the file says so in its own header.

**The read path has TWO ceilings and the loud one is not the binding one.** A byte ceiling
(262,144 B) refuses outright and names itself; a token ceiling (25,000 tokens ≈ 60,609 B at
this repository's prose density) returns a **partial view** and reports success. **Refined `2026-08-14` at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.12`: a SECOND and THIRD observed truncation put the density at 2.73 and 2.96 B/token (mean 2.85), so the token ceiling measures ≈ 71,227 B — the one-observation figure was an UNDER-estimate.** It is still extrapolated and still an environment fact that moves; decision `0070` derives `MEMORY.md`'s cap from it with a safety factor of ~2 for exactly that reason. Measuring
only the first says **2** of 86 task trees cannot be read in full; measuring the one that
binds says **16**, and the file `.3` was written from is one of the 14 the byte figure
missed. The census therefore declares the two separately and never sums them — the byte
figure is exact, the token figure is extrapolated from **one** observed truncation. Neither
is a health target: `.4` derives those from ANVIL's own survivors, and a tool's ceiling is
an environment fact. The general lesson is a card:
[[a-capacity-ceiling-is-rarely-one-number]].

**A cap pair can have a dead axis, and stating the implied density is what makes it
visible.** `README.md` runs 67.3 B/line against its pair's implied 49.2, so its byte cap
binds at 182.5 lines and the 250-line cap is unreachable; `MEMORY.md` runs 194.5 against an
implied 122.9. **Re-measured `2026-08-19` at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.43`,
and three of those four figures had gone stale — only one of them here.** `--axis-liveness`
now reads `README.md` at **69.0** against an unchanged implied 49.2 (drift in the file, not
caused by any leaf named on this page) and `MEMORY.md` at **147.6** against an implied
**128.0**. The implied figure moved at `0070`, which raised that pair 6,144/50 → 32,768/256;
the actual moved *here*, when `0092` cut the file 2,984 → 1,771 B. **The claim itself is
unchanged and still measured:** both pairs still report `VESTIGIAL`, `README.md`'s byte cap
binding at 178.0 lines and `MEMORY.md`'s at 222.0. Only the numbers were refreshed, and each
is attributed to what moved it rather than to this leaf. That is **both** of ANVIL's pairs,
so it is a property of the method rather than a fact about one file — recorded in [`0040`](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md)
§(i). **It is not a reason to lower a line cap:** fitting a cap to current size is what
`0036` §(c) and `0040` §(c) both refused, and a dead axis costs nothing and revives if
density falls. It *is* a reason to stop claiming both axes are load-bearing.
**And the axis dies in the CEILING, not in the pair** — `0040` §(l): a ceiling budgets
density at the top of the legitimate range while its line axis stays at the contract's
stated number, so its implied density always exceeds the achievable one. Expect
`VESTIGIAL` on every ceiling this method mints and on no health target.

**One measured number sets both the warning and the ceiling's headroom.** The doctrine's
warning clause (*"enough capacity for the largest normal update plus the rollover
transaction"*) and its ceiling clause (*"only transaction-sized headroom"*) name the same
quantity, so `--update-profile` measures it once and `0040` §(k) places it symmetrically:
`warning = target − T`, `ceiling = target + T`. The rule is falsifiable and was falsified
before use — on `README.md` it reproduces `0036`'s hand-set **12,288 B** cap exactly.
**Three traps are already paid for, so do not re-derive them:** measure `T` in bytes
(a line is not a unit on every surface); `max` is disqualified because `MEMORY.md`'s largest
delta exceeds its whole cap and makes the warning negative; and a surface bounded by
something other than a rollover — the six bootstrap pointers, bounded by body parity — gets
a **zero** rollover allowance, which their 10 B warning milestone is how you find out.

**The census is deliberately not a gate — but `--classify` is not the census, and conflating
them cost a commit.** Like `book_prose_census.py`, `--census` is absent from
`scripts/check_doctrines.sh`: its exit code reports *instrument* health (a broken floor, a
broken extractor), never the repository's compliance.
**`--classify` is the exception, and it is stated here because the sentence above was read as
covering every mode.** Its exit code IS a repository-compliance verdict: *"derived surface with
no record"* is a fact about the tree. So a red `--classify` means the repository is
non-compliant, and — since it is *also* absent from the driver — **nothing re-runs it.**
Measured at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10d`: it exited 1 for a whole commit while
`.10b`'s Verification Log recorded it green, because the seal created a tracked live document
with no registry record and no gate looked again. That is `DOCTRINE_ENFORCEMENT.md` §6.1's leg 1
without leg 3. **Re-run it by hand after anything that adds, moves or removes a tracked
document**, until `.7` registers the containment checker in the driver — the doctrine's minimum
fail list already names *"an undeclared live surface"*, so that registration closes the class. A census that failed whenever it
found something would be unrunnable on the day it is most needed. The breaches it prints
are input to `.5` (pinned debt) and `.6b`/`.7` (the registry and its checker).
**`--debt` draws the same line and it matters more there**, because that mode *knows* a
surface is over its ceiling and still exits `0`: its verdict is **declaration health** — an
unowned debt, a rewritten baseline, a raised ceiling — never the repository's compliance
with its own limits. *Actual usage above an inclusive ceiling* is on the doctrine's minimum
fail list for **the checker**, and that checker is `.6b`/`.7`'s.

**A restore that is byte-faithful can still be mode-blind, and an executable carrier is
where that bites.** `negative_control.sh restore` prints *"verified byte-identical to the
backup"* while silently dropping the executable bit — `.4a` measured it,
`NEGATIVE-CONTROL-MODE-FIDELITY.1` owns it, and it fired again at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2a` on a row that mutates
`.githooks/commit-msg` to prove the work-unit-id pattern is read rather than hardcoded.
The tree it left behind was a mode-only diff — `git diff --stat` shows `| 0` — and the
local commit gate was non-executable until it was repaired by hand.

**REPAIRED `2026-08-27` at `NEGATIVE-CONTROL-MODE-FIDELITY.1`, and the standing instruction
above it is withdrawn** — a control no longer repairs the mode by hand. The defect was at
**apply**, not only at restore: `> "$tmp"` creates a fresh file at the umask default and `mv`
is a rename, so the temp inode's mode becomes the subject's. `apply` now writes its result
**into** the subject rather than moving a file over it — this tree's own `2026-08-16`
ruling §(a), executed verbatim — and **asserts the mode afterwards**, repairing and
failing if it moved; `restore`
sets the mode from the backup, asserts it, and the success line names the mode it checked
rather than claiming byte-identity alone. **Proved on an executable carrier**, because on a
0644 file the bit cannot be lost and every row would pass regardless — `--self-test` is 19
rows, with a seam that disables the carry and requires `apply` to fail on its own assertion.
**One trap is worth carrying past this tool:** `mode_of` validates its OUTPUT rather than
`stat`'s exit code, because GNU `stat -f` does not fail on a BSD flag — it means *filesystem
status*, succeeds, and prints block counts, which a status-trusting first draft returned as a
permission mode. Reading `git status` for a `100755 → 100644` diff after a control run stays
good practice; it is no longer the only thing standing between you and one.

**A debt baseline is pinned at the RESULTING tree, and the reason generalizes past this
doctrine.** The commit that pins a size *changes* the size: it writes the tree's row into
`docs/TASK_TREE.md` and amends `MEMORY.md`, both of which are surfaces being pinned. A
reading taken before those edits is understated the moment it lands, and the doctrine
forbids ever raising a baseline again — so the number would be permanently wrong by
construction rather than merely stale. The pin is therefore a **fixpoint**: edit,
re-measure, re-write, until `--debt` prints `drift 0`. This is the observer effect
[`0055`](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) and
[`0056`](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) record in a
third instrument, and it takes their treatment: state it in advance rather than leave it
for the next reader.

**A CLASS THAT MINTS NO CEILING STILL HAS SOMETHING A DEBT ENTRY MUST HOLD UNCHANGED, and it
is one level up.** The doctrine's clause is *"a debt entry requires an unchanged ceiling"* —
and `maintained_reference` mints no ceiling anywhere, because a fixed aggregate target on
that class is the one the doctrine calls dishonest. So on the `navigation` dimension the
clause binds nothing, while the move it exists to prevent stays fully available: raise
`entry_hops_target` or `index_depth_target` until the breach disappears.
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.17`'s acceptance forbids exactly that in its own
words — *"it may not raise the entry_hops target to make the breach disappear"* — and until
`.5b` no mode observed it. `--debt` now holds both class targets against the previous
registry revision. **The general form is worth carrying to `.6b`:** when a clause names an
artifact a class does not have, look for the artifact that plays its role rather than
recording the clause inapplicable.

**A CLAUSE CAN BE SATISFIED BY THE ARITHMETIC THAT BUILT IT, AND PRINTING `fits` THERE
MANUFACTURES A PASSED TEST.** `.4b2b`/`.4b2c` derive a debt-sized per-part ceiling as
`roundup(worst_part + quantum)`. The doctrine then asks whether *baseline + one owned
allowance* fits below that ceiling — which, with the allowance being that same quantum,
re-asserts the ceiling's own derivation and can never fail. `--debt` prints **`by-constr`**
rather than `fits` on those six records, the same choice §8 makes when it *"prints a 0 and
tells you the 0 is worthless"*. The one live case is `docs/evidence/`, whose ceiling is
derived rather than debt-sized, and it reads **OVER** — because one ordinary update to that
collection *adds* a digest rather than growing one, which is the per-part unit mismatch
`.4b2b` recorded when it disqualified per-part milestones, reappearing in a second clause.

**`unmet` IS NOT DEBT, AND THE DISTINCTION IS THE WHOLE OF WHAT A BASELINE MEANS.** Eleven
requirements across the registry are recorded `unmet` — four file counts, four aggregates,
five ledger requirements, two projection requirements. Every one is a **missing mechanism**
with its own owner (`.9`, `.16b`, `.19`, `.21`), not a surface over a number, so there is no
denominator to pin a baseline against and `--debt` **fails** on a record that tries. The two
`archive_terminal` descriptors are the clean case of the same rule: their class takes
identity bounds and no growth bound, so they derive no target and are correctly not debt
subjects. A surface with no limit is *unmeasured*, never *compliant* — and never *in debt*.

**That fixpoint converges for a SIZE and not for a COUNT OF COMMITS, and the difference is
worth knowing before you chase one.** A size is a property of *content*, which is fully
known before the commit lands — so edit, re-measure, re-write terminates. A commit tally is
a property of *history*, and the commit that writes the tally is one of the commits it
counts, so no written value is ever right at the moment it is written. Measured at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.4b2b`: `--authority` exited 1 at `b86a14d` because
that commit touched `TOOLBOX.md` to document the very mode whose tally it was pinning
(31 → 32). This is decision
[`0051`](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)'s
ruling on a hand-copied hash arriving in a second instrument, and `0033`'s three-part shadow
test passes on the stored tally on all three counts. **The repair was deletion, not a bigger
number** — `.20` removed all three fields from all 14 records and let the mode report what
git measures. **Two things that repair taught, both worth carrying.** First, deleting a field
is not enough: the fields now **fail closed**, because absence alone leaves the next author
free to re-add the number that caused it, which is how a repaired shadow grows back.
Second — and this is the part that is easy to miss — **the stored number was gating something
real by accident.** `unresolved_authority: 0` fired whenever a future commit's work-unit id
stopped resolving, so deleting it silently would have been a weakening recorded as a cleanup;
the property is now asserted *directly*, on the doctrine's own *"must reject stale, inexact,
reused, or banked authority"*, and fires on the **first** unresolvable authority rather than
the first one that differs from a hand-written count. **Before removing a derived declaration,
ask what its comparison was catching that nothing else does.**

**A RED MODE DISABLES ITS OWN NEGATIVE CONTROL, and the cost is silent.** Every control here
asserts the unmutated tree silent *before* any row runs (§7's saturated-instrument trap), so
while `--authority` was red `control_authority_declarations.sh` **refused to run at all** —
correctly, nothing was banked — and none of its rows could discriminate anything for four
commits. `.4b2c` had to establish by other means that its shared-reader refactor had not
touched that mode. So the cost of leaving a check red is never one line of output: it is that
the instrument's own evidence goes offline until the line is repaired.

**AN ADDITIVE OPERATION CANNOT REPAY A SIZE BASELINE, AND ASKING WHAT AN OPERATION CAN
ARITHMETICALLY MOVE IS CHEAPER THAN EXECUTING IT.** `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3`
carried a named remediation — *split an oversized live tree into two trees*, additively — for two
leaves before anyone checked it against the dimension it was pinned on. The pinned dimension is
**worst-part bytes**; an additive split leaves the sealed file byte-identical, so **571,398 →
571,398** and **39 → 39** parts over target. Decision
[`0061`](docs/decisions/0061-an-additive-operation-cannot-repay-the-baseline-it-is-additive-to.md)
records it: such an operation can **freeze** a baseline and never repay one. **The general check
takes one line and belongs before the owner is named**, not after: write down the figure the record
pins, then ask what the operation does to *that* figure.

**AND ASK WHAT FLOOR SITS UNDER THE TARGET, because a target below it is not debt.** The same run
found the evidence leg `0053` collapsed onto the task leaf — a leaf's `Verification:` field plus the
tree's `## Verification Log`, which `COMMIT.md` and §6 forbid trimming — at **1,185,432 B, 29.6 %**
of `docs/tasks/`, with **14 of 89 parts whose floor ALONE exceeds the whole-file target**. Those
parts cannot reach it by any permitted operation, so the honest label is **unreachable**, not
*in debt* — the distinction §10 already draws for `unmet`, arriving from the other direction. The
cause was in the derivation rather than the parts: a node was costed at its record **shape**
(10 lines, 650 B) where the doctrine fixes its **content** (measured **2,936 B**).

**RANK SIZE REMEDIATION BY TRANSACTIONS TO THE CEILING, NEVER BY SIZE — they nominate different
parts.** Against a ceiling the ratchet forbids raising, *how big is it* is the wrong question and
*how many ordinary updates does it have left* is the right one. Measured: the largest part had
**0.9** and had reached that state with no instrument asking, while the part actually **spending**
its headroom was the adoption tree itself at **4.9** — 272,260 → 472,603 B in twelve commits with 25
open nodes. **The tree that owns the containment doctrine breaches first, while executing the leaf
meant to contain the collection.** A sealed-in-practice tree grows at zero whatever it weighs; an
active one spends headroom every slice.

**A BULK NORMALIZATION OVER A TASK FILE RETRO-EDITS LAYER B SILENTLY, AND `git diff --stat` REPORTS
IT AS ONE NUMBER.** While landing `.16b3` a one-line pass — strip inner backticks from node fields,
so a nested code span cannot break a `Verification:` value — matched **26 fields, 22 of them landed
records of `done` leaves**. That is the operation [`0038`](docs/decisions/0038-changes-md-position-repair-by-pointer.md)
and [`0031`](docs/decisions/0031-ssd-volume-exclusivity.md) forbid, and the one `0061` names as its
own escape (1), reached by **tooling rather than by intent** — no gate observes it, because a task
file is expected to change in the commit that edits it. **Scope any normalization pass to the lines
the slice authored**, and prove it: the diff must touch no other node. The same slice also lost a
table to `s.index('## Changelog')` matching the string **inside a Verification Log row it had just
written** — `TABLE-RENDER-FIDELITY` caught that one, which is the difference between the two.
**Anchor a structural search (`^## Changelog$`), never a substring.**

**This section was appended rather than inserted, and that was not aesthetic.** Three other
files cite `TOOLBOX.md` by *section number*, and inserting here would have renumbered §9
under all of them. Cite these sections by **heading name** where you can; a number is a
pointer that a later author moves without meaning to.

**A RULE WHOSE REMEDY IS ITSELF A WRITE MUST FIRE WHILE THERE IS STILL ROOM TO RUN IT.**
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a` had to place a per-part rollover trigger, and the
obvious reading of the doctrine's *"ordinary appends stop"* is a trigger at zero headroom. That is
wrong for an arithmetic reason worth carrying past this doctrine: the rollover **is** a write to the
part it seals — the boundary declaration a reader needs to walk the chain, measured at **1,735 B** —
so a part sitting exactly at its ceiling cannot be sealed either. The threshold is therefore **one
transaction**, which is not a rounding choice but the condition under which the remedy is still
executable, and [`0062`](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)
records it as a refinement of `0061` §(a): an additive rollover cannot *reduce* a part and does not
leave it *byte-identical* either — it grows it by exactly the declaration and holds it there. **Ask
what the fix costs in the unit being bounded, then set the trigger above it.**

**AND A DEBT RECORD EARNS ITS KEEP THE FIRST TIME IT CONSTRAINS A DIFFERENT LEAF.** The same slice
found `docs/TASK_TREE.md` at **20,436 B against a 20,480 B inclusive ceiling — 44 bytes** — so the
rollover protocol could not be written into the workflow document at any length. `.12` already owned
that debt and had already written *"the next tree that opens breaches it"*; what was new is that the
figure stopped being a line in a report and **decided where a sibling leaf's prose went** (one dense
vocabulary row stayed, the contract moved to `docs/tasks/TEMPLATE.md`, the argument to layer C, and
the departing sealed row paid for the rest). Raising the number was the one repair not available. **[The 20,480 B ceiling this paragraph measures against was RETIRED on `2026-08-30` at [`0123`](docs/decisions/0123-a-cap-over-two-growth-laws-is-retired-by-declaring-the-partition.md) — `docs/TASK_TREE.md` is now `partitioned_canonical` and carries a per-**part** ceiling and no whole-file one. The account above stands as landed and the lesson is unchanged; only the number's subject is gone. Pointer repaired, claim untouched ([`0056`](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)) — and repaired rather than left, because [`0039`](docs/decisions/0039-sweep-exemption-past-vs-present-and-recorded-recall.md) §(a) asks its question of the **enclosing record**, not of the sentence, and this file is a live catalogue about the present: *about the present ⇒ in scope, dated or not*.]**

### 11. Claim quality — *"is this published number earned, and can a reader re-run it?"*

`CLAIM_VERIFICATION.md` (owner directive `§17`, `2026-08-15`; adopted at
[`0071`](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md)) defines *"checked"* as
**three dimensionally different questions** — re-derive · falsify · make durable — on the
thesis that *checking a claim twice does not make it twice as verified, because a repeated
pass repeats its own blind spot.* §9 above is the local half of leg 3 (*promote anything
that outlives the slice*); this instrument is the measurement of how far that actually holds.

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`scripts/replay_declaration_health.sh`](docs/toolbox/replay-declaration-health.md) | **how long a DECLARATION stayed wrong while the gate stayed green** — the pair, replayed at every landed commit in a range. | `scripts/replay_declaration_health.sh <rev-range> [mode …]` |
| [`scripts/development_notes_residue_probe.py`](docs/toolbox/development-notes-residue-probe.md) | **what `DEVELOPMENT_NOTES.md` is MADE OF, and how much of it `docs/decisions/` could already tell you** | `python3 scripts/development_notes_residue_probe.py` · `--json` · `--self-test` |
| [`scripts/verify_reported_claim.py`](docs/toolbox/verify-reported-claim.md) | **a sentence an agent REPORTED that was composed at output time rather than committed.** | `python3 scripts/verify_reported_claim.py '<sentence>' …` · `--file F` · `--self-test` |
| [`scripts/claim_leg_census.py`](docs/toolbox/claim-leg-census.md) | **a published claim whose producer no reader can run** — measured over this repository's dominant publishing surface | `python3 scripts/claim_leg_census.py` · `--json` · `--worst N` · `--self-test` |
| [`scripts/untracked_producer_census.py`](docs/toolbox/untracked-producer-census.md) | **an IGNORED file that a published claim cites as its producer** — `CLAIM_VERIFICATION.md` §7 item 3 made re-runnable. | `python3 scripts/untracked_producer_census.py` · `--json` · `--self-test` |
| [`scripts/published_constant_census.py`](docs/toolbox/published-constant-census.md) | **a constant that is a function of the repository — derived, gated, or carried** (`CLAIM_VERIFICATION.md` §5B / §7 item 2). | `python3 scripts/published_constant_census.py` · `--json` · `--self-test` |
| [`scripts/prose_interval_census.py`](docs/toolbox/prose-interval-census.md) | **a claim asserted mid-sentence in layer-C prose, which the census above structurally cannot see** | `python3 scripts/prose_interval_census.py` · `--scope sentence` · `--json` · `--self-test` |
| [`scripts/instrument_catalogue_census.py`](docs/toolbox/instrument-catalogue-census.md) | **a tracked instrument that no catalogue names**, so the Tier-1 front door cannot route to it. `ENUMERATION-PARITY` pair 11 holds rows against records in both directions — but both are *the catalogue*, and nothing compares it to the instruments that exist. Reports a **population**, classifies nothing: `INSTRUMENT-CATALOGUE-MEMBERSHIP.1` rules by reading. **NOT a gate.** | `python3 scripts/instrument_catalogue_census.py` · `--json` · `--list` · `--self-test` |
| [`scripts/pass_order_census.py`](docs/toolbox/pass-order-census.md) | **a published `runs last` claim the executed pass order contradicts** — the ORDERING sibling of the count class `-2.3` closed, and a **join** rather than a reading: the chain is derived from `src/gen/mod.rs` (both lanes, asserted equal on every shared pass), the projection sub-chain from the binary, and a sentence's subject from the declaration, call site or filename it belongs to. Files are flattened before matching, because `.3a` measured that a **line-keyed** census misses four defects hiding behind one line break. `--check` judges only STRUCTURALLY-attributed sites: a `prose` subject is the nearest pass name, and here that name is routinely the *sibling being excluded*. Registered as `PASS-ORDER-CLAIMS` at `-2.4a`. **Cost re-measured at `-2.4d` over multiple samples, and the single-sample figures it replaces were both wrong**: **1.31 s** warm (median of 4) against the driver's **21.48 s** uncontended — and a **rebuild after a real source edit was observed at 97.56 s**, a case the original argument never measured | `python3 scripts/pass_order_census.py` · `--check` · `--json` · `--self-test` |
| [`scripts/pass_order_census.py --counts`](docs/toolbox/pass-order-census-counts.md) | **a published COUNT of the emit-surface set that the set has outgrown** — the CARDINAL sibling of the ordering join above, and the phrasings `-2.3`'s `non-version-gated` key could not reach. **Two denominators, both derived and not the same set**: all ten surfaces, the nine *per-gate* ones, and *"the N **other**"* minus the subject. `-2.3`'s discriminator is mechanical — a **quantifier** (*at most one*), a **pairwise** statement (*the two … are mutually exclusive*) and a correct count are all true under their own reading, and cutting them took the worklist from 25 to **14**. `STALE-AND-ENUMERATES` is a *different repair*: the list is stale too. **Not a gate** — which denominator a sentence means is a reading | `python3 scripts/pass_order_census.py --counts` · `--json` |
| [`scripts/structured_emission_max_calibration.py`](docs/toolbox/structured-emission-max-calibration.md) | **a published calibration whose CRITERION stopped discriminating** — decision `0032` adopted `STRUCTURED_EMISSION_MAX_PROB` from a max-min over eight surfaces; re-running it over the current set is what says whether the number is still earned. | `python3 scripts/structured_emission_max_calibration.py` · `--control` · `--silence KNOB` · `--grid` · `--seeds` · `--json` |
| [`scripts/claim_shape_census.py`](docs/toolbox/claim-shape-census.md) | **a published universal that could have been an assertion** — the class `POOL-INDEX-STALENESS.3` landed in a `src/` doc comment (*"what tier 2 mints can never itself be a `Node::Constant`"*, argued from three of `intern_gate`'s **four** foreign-id paths) under thirteen green doctrines, none of which reads a claim in prose. **THE SCOPE RULING IS THE FIRST DELIVERABLE**: a sentence carrying a declared universal marker **and** a code referent, over two corpora with two denominators — `src/` doc comments and tracked `*.md` body prose. Bare `every` / `only` are excluded on a measurement (488 and 459 of 12,510 doc-comment lines — the register's two commonest universals), ordering claims because `PASS-ORDER-CLAIMS` already joins them, and claims about runs because no assertion can hold one. **TWO POPULATIONS, SEPARATED FROM THE START, BECAUSE THEIR CEILINGS DIFFER**: `cardinality` is a JOIN over a derivable set and is gate-able; `behavioural` is not derivable from source text at all and is ASSERTABLE instead; a fire that is neither is a third bucket, **reported and never forced**. Measured **at the immutable basis `6e87bd8`**, never *"at HEAD"*: **6,021 fires** — `src/` 559 (163 · 310 · 86), `*.md` 5,462 — from 9,176 marker-carrying sentences of 141,566, of which 3,155 name no referent. **The referent widening is measured, not tasteful**: single-word type names (`Config`, `Slice`, `Concat`, `Node`) cost **+82 fires (+1.4 %)** and close a miss class, and a miss is this experiment's only disqualifier. *(`.1b` corrected every markdown-derived figure here: `.1` published them from a reading taken **before** the commit whose own prose they count.)* **NOT A GATE** — the exit code is instrument health; deployment is `CLAIM-SHAPE-SHADOW-RUN.3`'s ruling against `.1`'s pre-written criterion. | `python3 scripts/claim_shape_census.py` · `--range REV-RANGE` · `--referent-scope block\|sentence` · `--show N` · `--json` · `--self-test` |
| [`scripts/claim_assertions.py`](docs/toolbox/claim-assertions.md) | **the captured claims as EXECUTABLE assertions — the adjudicator is a process.** `CLAIM-SHAPE-SHADOW-RUN.2a`, on an owner directive: a claim is made by one process and challenged by a **different, unrelated** one sharing no context that could skew the outcome. `.2`'s re-audit had to be recorded under an independence caveat; this dissolves it rather than working around it, and it is the tree's own thesis applied to the tree — *a claim which can be an assertion should never be a sentence*. **FOUR PROPERTIES**: every body RE-DERIVES (the expected side is computed, the claim's literal is what is under test); each assertion runs in **its own child process**, with the distinct-pid count asserted as a floor so an in-process regression cannot print the same verdicts; the order is **seeded**, not wall-clock, so the run reproduces AND is decoupled from authoring; and `--order-independence` re-runs under a second seed and refuses on any disagreement, which is coupling in the harness and never a finding about a claim. **FOUR OUTCOMES, not two**: `HOLDS`, `FAILS`, `WITHDRAWN` (the claim is no longer at its site — corrected out, so it is not a standing claim), `NO-RUN`. **Each assertion binds to a NEEDLE** — a verbatim substring of the published sentence — and refuses to score anything if the claim is not where it was published, because an assertion carrying an unverified copy of its own claim can be quietly reworded into something easier to satisfy. **NOT a gate** | `python3 scripts/claim_assertions.py` · `--seed N` · `--order-independence` · `--run-one ID` · `--json` |
| [`scripts/claim_assertions.py --challenge`](docs/toolbox/claim-assertions-challenge.md) | **a published claim that NOBODY ANSWERED, in a population the author did not get to choose.** `.2a`'s challenger covered the narrowest of the owner's functions: the author picked which 10 of 19 captured claims to convert, while the owner picked nothing and asked about everything at once — measured at `CLAIM-SHAPE-SHADOW-RUN.2b1` as **7 of 20** `(round, claim)` pairs carrying neither an assertion nor a recorded refusal, in a registry that looked complete. **THREE PROPERTIES AND NO INTELLIGENCE**, because the owner is *"an independent process that has no idea of your internals"* and what worked was a CONTENT-FREE trigger arriving AFTER the claim: it runs over landed immutable revisions; it never reads what a claim says (the join is over identity keys); and it **ENUMERATES THE POPULATION ITSELF** from `claim_shape_census.py --range`, re-run per round. **PARITY IN BOTH DIRECTIONS** — an enumerated fire with no answer is a breach, so **silence stops being an option**, and an answer naming an identity the population does not contain is a breach too. An answer is an assertion **or** a recorded refusal carrying its reason; an empty cell is neither. **THE PAIR/CLAIM ARITHMETIC IS DERIVED, NOT TYPED**: `.1b2` found *20 pairs, 19 distinct sentences* BY HAND, and it mattered — it meant `.1`'s cumulative minimum of 20 was short by one. **The key is `path:line#ordinal`**, because `…SHADOW-RUN.md:113` carries two fires both marked `impossible`. **WHAT IT DOES NOT COVER IS PRINTED WITH ITS SIZE AND COVERED BY NOTHING**: **3 of 19** enumerated claims are answered by a refusal, and of the five owner interventions `.2b` classified, **four** refuted an explanation, caught a behaviour, caught a communication failure or caught an error in design reasoning — none decidable by any assertion. Authorship coupling is `.2b2`'s. Three outcomes, never two. **NOT a gate** | `python3 scripts/claim_assertions.py --challenge` · `--json` · `--self-test` |

**A WALK THAT NEVER CALLED ITSELF PUBLISHED `0` OF `464`, AND `0` WAS THE PLAUSIBLE ANSWER.**
Sizing the registry's constant population, an ad-hoc walk printed **0 numeric leaves**, and
the sentence *"the registry stores no numbers at all — by design and by repair"* was drafted
from it. The walk defined its recursion and **never called it**; it printed the accumulator.
The real figure is **464**. What makes this worth recording rather than embarrassing is that
**nothing about the output looked wrong**: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.20` really
did delete every stored tally and make those fields fail closed, so `0` was exactly the number
the repository's own history made expectable. A result that confirms what you already believe
is the one a broken instrument gets away with. It was caught by **promoting the measurement
into a floored instrument** — the census reports *strings visited* beside its result, so a zero
with a zero denominator is loud — which is `CLAIM_VERIFICATION.md`'s leg 3 paying for itself
inside the leaf that adopted it.

**A MENTION IS NOT AN INVOCATION, and the naive derivation over-counted by 3.7× in the
direction that flattered the conclusion.** Asking *"how much of the control surface does
`scripts/check_doctrines.sh` reach?"* by transitive **substring** — does a control's name
appear in the driver or in any registered check? — returns **11 of 27**. It is wrong:
`check_markdown_tables.sh` names `control_markdown_tables.sh` in a comment describing the
control written *for* it, which is a citation, not an execution. Re-derived with an
invocation predicate (an interpreter token immediately before the path, comment lines
excluded): **3 of 27**, and all three — `frontier_integrity.py`,
`index_frontier_agreement.py`, `part_change_gate.py` — run in their **check** mode as legs
of `MEMORY-ARCH`. `grep -- '--self-test'` over the driver and all 11 registered checks
returns **nothing**, so **0 of 27 control modes execute at E3 or E4**. The general form is
the one `0071` §(d) names on a third axis the same day: **a number taken from a surface
other than the one being reported.** When a claim is about *execution*, the predicate must
be about execution.

**CORRECTION — additive, no landed byte rewritten** (`0056`), `2026-08-17` at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`. **The grep sentence above is now false and its
conclusion is still true, which is the whole lesson.** Registering `LIVE-DOC-CONTAINMENT` made
the registry **12** checks, and the twelfth — `scripts/check_live_doc_containment.py` — contains
`--self-test` **3** times, so that grep no longer returns nothing. Re-derived over the driver and
all twelve. **The conclusion survives because nothing invokes it:** `grep -- '--self-test'` over
`scripts/check_doctrines.sh`, `.githooks/pre-commit` and `.github/workflows/ci.yml` returns
nothing, and the driver runs each check with **no arguments**, so **0 control modes still execute
at E3 or E4**. That gap is the paragraph's own point arriving one level deeper: the grep was a
**proxy** measuring whether the string is *present in a gated file*, and presence is a
**mention**, not an **invocation** — the same distinction `0071` draws, on a fourth axis. A
predicate about execution must read the **caller**, which is what the corrected derivation does.

### 12. Emitted-artifact quality — *"is ANVIL's own RTL boringly clean, and where is it not?"*

Sections 1–4 ask what a tool *says* about one artifact. This one asks what a **population**
of artifacts is made of when a tool complains about it — the difference between a count and a
characterisation. It exists because `UNUSED-BITS-OF-SIGNAL.0` produced the first and
`0118` then reasoned about the treatment space from it.

| Instrument | Pinpoints | Invocation |
|---|---|---|
| [`scripts/dead_signal_attribution.py`](docs/toolbox/dead-signal-attribution.md) | **which emitted FORM produces a signal the text reads nowhere** — the dominant `UNUSEDSIGNAL` class, and the half the census above sizes without explaining. It also puts the two disagreeing predicates side by side on one artifact: ANVIL's Rule-18 audit logs `orphans=0` for a module verilator finds 27 dead signals in. **The IR and the artifact come from ONE source** — a single `anvil-mcp` session yields `analyze query=node_drivers` and the `.sv` that analysis describes — so there is no *"did the corpus match the IR?"* assumption to be wrong about. **The node-to-name join is verified per file, never replayed**: `analyze` collapses `ForFold`'s sub-kind while the emitter mints it, so a replayed name is wrong for exactly that family (32 of 1,438 on `mod_7_0000`) and right for every other — the silent partial failure a positional-and-verified join does not have. Measured `2026-08-30`, 40 modules one per seed: of **591** read-nowhere signals, **586 (99.2 %)** are gates every one of whose IR readers is a **statically folded** `case_mux`/`casez_mux`, **0** have a live reader, and **5** are flop `Q` registers. Two independent derivations of the fold — the IR condition and the emitted `assign`-vs-`always_comb` shape — agree exactly (1,296 of 1,296). **NOT a gate**: it builds a binary, writes a corpus and shells out. **`--decision-operand-prob P` adds the one knob axis it has** (`UNUSED-BITS-OF-SIGNAL.4a3a`), with the `Config` **derived through `anvil --dump-config`** and floored on the *value* — a hand-built config naming a key wrong emits the default byte-for-byte and exits `0`, which would publish the control under a treated label. The default arm sends no `config` at all, so it reproduces `0120`'s figures rather than resembling them, and it does: **907 / 591 / 1,296 of 3,720**, re-derived `2026-08-30`. At `1.0` the read-nowhere class is **0 of 43,436** declared signals. **Its empty-class floor was REPAIRED by that result rather than tripped by it**: refusing every zero was right until a treatment produced a real one, so the floor now asserts the **denominator** — no modules, no declared signals, or warnings of *neither* class is still a floor; zero read-nowhere under parsed warnings is a **result** | `python3 scripts/dead_signal_attribution.py` · `--decision-operand-prob P` · `--slice-read-source-prob P` · `--seed-start N` · `--seeds N` · `--json` · `--self-test` |
| [`scripts/unused_bits_census.py`](docs/toolbox/unused-bits-census.md) | **which emitted shapes carry Verilator's `UNUSEDSIGNAL` warnings, in what proportion** — per gate op, per consumer shape, per construction strategy, denominators stated. Its parse is checked against **verilator itself** on every file, in both warning classes, and a disagreement aborts before a number is published — which is how it found its own first defect (an `input` port is in the population; an `output` is not). Op names are derived from `src/emit/sv.rs` on every run, never copied, and an unknown prefix is a hard failure. Measured `2026-08-30`: **71.7 %** of warnings are signals read **nowhere**, which narrowing does not address at all, against **8.5 %** for the sole-`Slice[hi:0]` case the retired branch's pass covered. **Refuses to force a warning into one of `0118`'s five categories** — they are properties of a rewrite's reach, and cat 5 describes signals that are never warned. **NOT a gate**: it writes a corpus and shells out. **Corroborated across four seeds** at `.1a` — the ordering holds on every one and the rewritable fraction sits in a 4.9–5.5 % band — and **floored at three of the four curated knob presets**, which is the instrument refusing rather than a gap: every disagreement measured is `missed`-only, so where the parse is wrong the census **under-counts** and cannot invent a warning. | `python3 scripts/unused_bits_census.py` · `--seed N` · `--count N` · `--strategies all` · `--corpus DIR` · `--json` · `--self-test` |
| [`scripts/static_fold_pass_attribution.py`](docs/toolbox/static-fold-pass-attribution.md) | **which post-construction pass re-creates a condition the builders were constrained to avoid.** `dynamic_decision_operand_prob` removes every constant decision operand AT THE BUILDERS; a residue still reaches the module because `finalize_generated_module`'s cleanup passes can canonicalize a *semantically* constant operand back into a `Node::Constant`. **Two passes, not four**: `fold_proven_gates` and `merge_equivalent_gates` are each individually sufficient; `flatten_posthoc_associative_gates` and `fold_mixed_associative_constants` are not causes. **The lesson outranks the answer** — the first published attribution inferred *four redundant causes* from *disabling any one does not help*, which does not follow; the second ran the right sweep against a **pass/fail** test that asserts a *reduction*, and a reduction survives in both arms, so a green test returned a third wrong answer. **The count is the subject; a verdict is not**, so every configuration reports the measured `(control, treated)` pair. Floors at exit `2` when a configuration prints no measurement, because a missing number and a measured `0` are the same character and opposite facts. **NOT a gate**: it builds, mutates a tracked file and shells out | `python3 scripts/static_fold_pass_attribution.py` · `--quick` · `--json` · `--self-test` |
| [`scripts/static_fold_residue_census.py`](docs/toolbox/static-fold-residue-census.md) | **how much of a construction-time guarantee survives to the finished IR, on the population the generator actually EMITS.** The sibling above says *which* passes re-create the fold condition; this says *how much*, at default knobs rather than on a forced-motif fixture. Numerator and denominator come from **one** `--introspect` run — the `.4a2` fold counters against `gate_kind_histogram` — so there is no *did the two runs agree?* assumption. **The denominator is not `num_case_mux_blocks`**, which counts blocks BUILT (6,971) against 3,720 PRESENT in the finished IR; dividing by the wrong one gives 18.6 % for 34.8 %, and the first draft did exactly that, so built/present/folded are printed side by side and a `folded > present` module is a hard floor. Measured `2026-08-30`, 40 modules one per seed: control **1,296 of 3,720** folded (34.8 %, 37 of 40 modules), treated **80 of 5,129** (1.6 %, **28 of 40** — the fixture's `5` reads as a rare tail and the real class is in most modules), and `--attribute` **0 of 5,358 in 0 of 40** with both causal passes disabled, which closes `0122`'s falsifiable claim: no third producer. The control row reproduces `0120`'s six cells **to the unit** from a surface sharing no code with it. **The two arms are different corpora** — the knob draws from the RNG — so the tool prints that beside the comparison and compares shares, not counts. **NOT a gate**: it shells out to a release binary, and `--attribute` mutates a tracked file | `python3 scripts/static_fold_residue_census.py` · `--attribute` · `--seed-start N` · `--seeds N` · `--json` · `--self-test` |
| [`scripts/constant_output_root_census.py`](docs/toolbox/constant-output-root-census.md) | **a module output driven by a constant literal** — the artifact-level consequence of the stale signal pool, in a **default-on** repair whose failure is otherwise invisible. `repair_constant_output_roots` exists to stop an output root collapsing to a constant, and replaces it via `pick_terminal_dep_bearing`, whose *cannot return a `Constant`* guarantee is a filter over **pool entries**; `fold_proven_gates` rewrites a gate into a `Node::Constant` **in place**, so the entry describes what the node used to be and the repair is handed the very thing it repairs. **It reads the ARTIFACT, not the generator** — the first version of this number came from an `eprintln!` that was then reverted, leaving a published figure with no producer. **Three denominators, because the smallest one flatters**: measured `2026-08-30`, **2 of 28 repair calls (7.1 %)**, **2 of 513 output ports**, **2 of 200 modules** (seeds 3, 38). Attribution is **leave-one-active**: `fold_proven_gates` alone reproduces the identical two, and `compact.rs`'s *second* in-place constant rewrite is **not a cause** — found by reading, cleared by measuring. The reader-side remedy takes it to **0**, re-derived at `.2` as **2 → 0 of 513**. The port denominator holds at 513 in **every** arm, so a moved population cannot read as a result. **`--guarantee-exposure` reads the INDEX rather than a caller's luck** (`POOL-INDEX-STALENESS.2`), which is what a call-site probe alone cannot do: a helper nothing calls reports a comfortable zero whatever the pool holds. Measured over 200 modules — **4 of 298,975** pool entries name a `Node::Constant` under a non-empty `DepSet` *as construction leaves it* (falsifying `.1`'s stated starting fact) against **6,782 of 298,975** in **182 of 200** modules where the repair reads it, while the helper returns one on **2 of 28** calls, **all 28 from the repair**. **`--attribute-construction` names that construction-time writer** and it is **not an in-place rewrite**, so no derivation over `compact.rs` — including row `S9` — could contain it: `intern_gate` returns the id of a node it did not create (`fold_constants` **6 of 77,762**; `apply_peephole` 0 of 61,956; `flatten_associative` 0 of 21), an **upper bound** on pool contamination because not every caller adds to the pool. Every binary invocation carries a **deadline**, because a stalled run and a clean sweep publish the same number. **REPAIRED `2026-08-31` at `POOL-INDEX-STALENESS.3`, and the arm INVERTED with it**: the baseline is now **0 of 513 in 0 of 200**, the reader **0 of 28** with the denominator held at 28, and the INDEX deliberately unmoved at 4 / 6,782 of 298,975 — the guarantee was repaired at the reader, not at the record. `--attribute` no longer applies the candidate repair, because applying a landed one proves nothing; it **removes** the treatment and the identical two ports return. It takes out **two** subjects, forced rather than thorough: `0125` adopted (i) *with* (vi), and with only the predicate removed the floor fires and the generator aborts, leaving nothing to count — so `--floor-fires` is its own arm, and it fired at **seed 3 in a `--release` build**, which is the `debug_assert!` question settled by observation. **`--tier-split` exists because the whole-function probe cannot say WHICH tier returned**, and tier 2 is the one whose exclusion is not structural — it interns through `make_width_adapter`, where `intern_gate`'s **AST-cap dedup** can hand back a node `fold_proven_gates` rewrote in place. Measured **0 of 7,671** (flat 21+7=28; `deep-hierarchy` 3,866+3,777=7,643, of which **7,533 construction-time**, a lane `0125` recorded as unmeasured). **Its floor is a RECONCILIATION, not a print check**: the tiers must account for every repair call, which is the only reason a first run reporting `tier 1 = 0` — from an anchor that also matched `pick_terminal`'s byte-identical tier-3 line — was caught instead of published. **NOT a gate**: it shells out, and the attribution modes mutate a tracked file | `python3 scripts/constant_output_root_census.py` · `--attribute` · `--floor-fires` · `--tier-split` · `--attribute-writers` · `--call-rate` · `--guarantee-exposure` · `--attribute-construction` · `--seeds N` · `--json` · `--self-test` |
| [`scripts/construct_census.py`](docs/toolbox/construct-census.md) | **which SystemVerilog constructs ANVIL emits**, measured across the campaign profiles or explicit source files. The full report renders into local scratch. | `python3 scripts/construct_census.py all` |
| [`scripts/activity_census.py`](docs/toolbox/activity-census.md) | **how much of a generated design moves at all, per profile, and whose problem the rest is.** A net that never moves cannot reveal a wrong value, so this bounds what every oracle can see. Splits what never moved against Yosys's netlist, into provably constant, still computed, and removed, and says why a memory's read never moved. **NOT a gate** | `python3 scripts/activity_census.py` · `--seeds N` · `--vectors N` · `--profiles a,b` · `--json` · `--self-test` |
| [`scripts/rtl_netlist_equiv.py`](docs/toolbox/rtl-netlist-equiv.md) | **whether Yosys preserves what a design computes, by bounded SAT and simulation of RTL against its own netlist.** Every other check asks whether a tool accepted a design, which cannot see a tool that changes what it computes. States its bound, plants a mismatch in every profile, asks a difference again from unknown state, and replays each counterexample in Icarus and in two-state Verilator from 18 start states before calling it `confirmed`. **NOT a gate** | `python3 scripts/rtl_netlist_equiv.py` · `--seeds N` · `--cycles N` · `--limit S` · `--profiles a,b` · `--json` · `--self-test` · `--design F... --work D` and `--instruments --work D` for `tool_matrix --netlist-equiv` |
| [Default-output review](docs/toolbox/default-output-review.md) | Audits shifts and compares artifacts under the same Icarus stimulus. Companion censuses measure retained constants and the effect of the shared OR bound. | `python3 scripts/default_output_review.py BEFORE.sv AFTER.sv` · `python3 scripts/constant_gate_census.py` · `python3 scripts/or_bound_census.py` |
| [`scripts/downstream_tool_drift.py`](docs/toolbox/downstream-tool-drift.md) | Compares installed HDL tool versions with recorded matrix runs and names the plans that need revalidation. | `python3 scripts/downstream_tool_drift.py` · `--plan GATE` |
| [`scripts/yosys_warning_census.py`](docs/toolbox/yosys-warning-census.md) | **which `Warning:` lines Yosys actually says about ANVIL's RTL, across the knob space.** The harness fails on any of them, so a message that is not about the design needs measuring before it is exempted. Normalizes messages rather than matching a list, so a new one gets its own row. **NOT a gate** | `python3 scripts/yosys_warning_census.py` · `--seeds N` · `--profiles a,b` · `--json` · `--self-test` |
| [`scripts/orphan_sweep_census.py`](docs/toolbox/orphan-sweep-census.md) | **how much of "zero orphan gates" is construction and how much is the sweep after it, and which mechanism left each orphan.** `orphans=0` is read after `compact_node_ids`, a reachability sweep. This adds up the stage counts on the `module finalized` trace line, so it holds no second definition of an orphan. `--attribute` probes a patched copy in a throwaway worktree. **NOT a gate** | `python3 scripts/orphan_sweep_census.py` · `--attribute` · `--without-sweep` · `--seeds N` · `--seed-start N` · `--pass-arg=ARG` · `--json` · `--self-test` |
| [`scripts/ir_node_order_attribution.py`](docs/toolbox/ir-node-order-attribution.md) | **the population behind a falsified IR invariant, and which pass — and which BRANCH — produces it.** `compact_node_ids` calls `operand_id < gate_id` an *"(IR invariant)"*; `.0` measured it false at two seeds and named no producer. **THE POPULATION IS AN INTERVAL, and `.1` published one window as the population**: three windows of 40 seeds give 197/37,809 · 164/40,278 · 179/35,792 → **0.41–0.52 % of gates in 32–36 of 40 modules**, one violating operand per gate. The partition that **replicated** is the flat one — **540 of 540** violating operands are `Node::Constant`. **The attribution is ONE pass**: disabling `fold_mixed_associative_constants` takes it **197 → 0** with the denominator held at **37,830** against 37,809. Three reduce without closing (**29** / **178** / **193**); eight return the baseline numerator AND denominator to the byte. **The pass whose comment carries the claim is the one measured not to break it**: disabling `compact_node_ids` RAISES it to **250 of 46,526** — a **net** remover of 53, and *net* is load-bearing — and alone it produces **0 of 44,014**. **AND THE MECHANISM IS NOT AN APPEND.** `--attribute-intern`: of 505 aggregate installs, **279** outrank their gate — only **35 (12.5 %)** by the fresh append `.1` published, **244 (87.5 %)** by dedup-table **reuse**, which returns the **highest** id of its key in **244 of 244** cases (**228** with a real choice). `197/197 Constant` is satisfied by both branches, which is `0122` §(D)'s does-not-discriminate failure one level below the pass question. **ALL THREE ARMS, because neither subsumes the other**: all **15** isolation arms measure **0**, so the producer needs an earlier pass to create what it aggregates. **The count is the subject; a verdict is not** — an unmeasurable configuration prints `UNMEASURABLE`, never a digit, a multi-pass disable is a PRODUCT so a part matching nothing trips the exit-9 refusal, and **every child carries a deadline** because [`0126`](docs/decisions/0126-a-freshly-built-binary-can-stall-before-main-and-a-gate-cannot-tell.md)'s pre-`main` stall floored one window at `EXIT 124` rather than shrinking it. **NOT a gate**: it builds, mutates two tracked files and shells out | `python3 scripts/ir_node_order_attribution.py` · `--quick` · `--attribute-intern` · `--seed-start N` · `--only <substring>` · `--json` · `--self-test` |

**`--strategies all` HAS THREE INDEPENDENT COLUMNS, NOT FOUR.** `graph-first` is a
deprecated alias for `interleaved` and the two corpora are byte-identical (verified at seed
7, `n=20`, every `.sv`). The instrument still runs it, because the value is still legal at
the CLI and a reader who sees it in a report needs to know which column is a duplicate
rather than a corroboration.

## Part 2 — The acceptance checklist a code change must satisfy

Mirror of the `COMMIT.md` non-negotiable checklist, expressed as **earned, not ticked**
boxes (`DOCTRINE_ENFORCEMENT.md` §6.1): every box cites a **named, re-runnable oracle**,
so the gate (CI / the local `COMMIT.md` run) can re-execute exactly that and earn the
box independently of the tick. A self-ticked-but-false box dies at the oracle re-run.

A change is a **code change** if it stages `src/`, `tests/`, `examples/`, `build.rs`, or
a behaviour-altering `Cargo.toml`/`Cargo.lock`. Pure docs / workflow commits are exempt
from the code-only boxes (the scope-aware checks pass them through).

- [ ] **CODE HYGIENE** — oracle: `cargo check --all-targets` · `cargo clippy
  --all-targets -- -D warnings` · `cargo fmt --all --check` all green.
- [ ] **NO UNINTENDED DRIFT (byte-identical)** — oracle: `cargo test` incl.
  `tests/snapshots.rs`. A snapshot change is *either* a bug (fix the cause, do not touch
  the `.snap`) *or* an intended output change accepted via `cargo insta accept` **in the
  same slice** that caused it.
- [ ] **DOWNSTREAM-CLEAN** (only if generator output changed) — oracle: the relevant
  `tool_matrix --<surface>-gate` / `--phase*-gate` reports `coverage_gaps = []` with the
  tool columns clean; or, for a focused change, a seed spot-check (`verilator
  --lint-only` + `yosys -p "read_verilog -sv …; synth -noabc"`). Record the run path.
- [ ] **DIAGNOSIS (WHY+WHERE)** (for a bug-fix) — evidence: the root cause located with an
  ANVIL instrument from Part 1 (a `--trace` excerpt, an `analyze` support cone, a
  `validate` / `divergence` rejection trace), pasted in the owning task leaf.
- [ ] **VERIFICATION (effect)** — evidence: the measured before→after (a metric delta, a
  REJECT→PASS, byte-identical determinism across the canonical seeds) in the owning task
  leaf's Verification Log, and in the commit message body.
- [ ] **TASK-TREE OWNERSHIP** — structural (`scripts/check_task_tree_ownership.sh`): a
  task-tree leaf owns the change *before* the edit; the owning `docs/tasks/*.md` is
  updated in the same commit; the leaf id is in the commit subject (`commit-msg` hook).
- [ ] **LIVE-DOC EVIDENCE** — **merged into TASK-TREE OWNERSHIP above; there is no longer a
  separate box.** `CODE-CHANGE-EVIDENCE` was retired with `CHANGES.md` at decision
  [`0053`](docs/decisions/0053-changes-md-retirement.md), because its last remaining assertion
  was that file's co-staging. The evidence requirement did not weaken — it *collapsed onto the
  leaf*: `DOCTRINE_ENFORCEMENT.md` §6 already located the measured result in the owning task
  leaf, and `TASK-TREE-OWNERSHIP` already gates that leaf as co-staged, so one mechanism now
  does the job two did (`feedback_full_factorization`). `MEMORY.md` had left this assertion
  earlier and for a related reason — it records where the *work* stopped, not what the *diff*
  did — keeping only its own doctrine, `MEMORY-ARCH`, for size, shape and required fields
  ([`0051`](docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md)).
- [ ] **BOOK SYNC** — if the change touched a documented concept (algorithm, IR, knobs,
  synthesizability, non-triviality, sequential motifs, hierarchy, structured emission),
  the relevant `book/src/*.md` chapter is updated (the book must not drift).

The first two structural boxes are mechanically gated at pre-commit (E3) + CI (E4) via
the driver; the oracle boxes are earned at `cargo test` / the local `tool_matrix` run and
in CI. See `DOCTRINE_ENFORCEMENT.md` §10 for the live registry.
