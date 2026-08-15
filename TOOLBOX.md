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

### 1. Construction introspection — *"why did the generator build this?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `--trace <low\|medium\|high\|debug>` (`--trace-file F`) | the exact construction path: strategy chosen, phase transitions, per-cone/per-frame events, motif dispatch, terminal picks, anti-collapse rollbacks, every `pick_gate` / intern / depth/width/NodeId (`debug`) | `anvil --seed 42 --trace high` | deterministic trace to stderr (or `--trace-file`) |
| `--dump-config` | the *effective* knobs after `default → --config → --profile → explicit → seed` resolution — the first thing to check when a run behaves unexpectedly | `anvil --seed 42 --profile deep-hierarchy --dump-config` | effective `Config` as JSON |
| `--metrics` | post-hoc structural telemetry (35+ per-module counters + hierarchy metrics) — did the knob actually fire? how many flops / shared nodes / emitted functions? | `anvil --seed 42 --metrics` | metrics JSON to stderr |

### 2. Structural / semantic introspection — *"what does the emitted IR actually depend on?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `--introspect` (schema `1.29`) | the SCHEMA-DERIVED projection of `Config`/`Metrics`/`DesignMetrics` + a content-addressed `run_id` + the `coverage_readout` (per-knob/per-category achieved fire rates + gate/operand/depth histograms) | `anvil --seed 42 --introspect` | introspection JSON to stdout (single-artifact run; `docs/AGENT_INTROSPECTION_SCHEMA.md`) |
| MCP `analyze` | derived-relation queries over the DUT IR (fourteen kinds): `output_support` (an output's transitive support cone), `input_reach` (its dual fan-out), `flop_reset_provenance` (per-flop reset/data provenance), `module_reachability` (which modules a design reaches from the top), `flop_dependencies` (per-flop register-to-register predecessors/successors + self-feedback flag), `memory_provenance` (per-inferrable-memory shape + its read/write-port support cones), `fsm_provenance` (per-generated-FSM shape + its transition-select `sel` support cone), `node_drivers` (per-node immediate 1-hop driver adjacency + `GateOp`), `node_readers` (its transpose — per-node immediate 1-hop reader adjacency), `instance_provenance` (per-child-instance descent — each child output's support cone built inside the child module's graph; design-only), `instance_input_bindings` (its parent-side dual — the parent node driving each child input port), `longest_path` (one representative longest combinational fan-in path per target — the gate chain realizing `output_support`'s `cone_depth`; the witness for the scalar depth), `node_reach` (per-node transitive combinational fan-OUT — the output ports + flop `D` cones it reaches; the transitive complement to `node_readers`, the node-addressed generalization of `input_reach`), `reach_path` (per-node longest combinational fan-OUT path — the gate chain to a boundary sink; the forward complement to `longest_path`, the path-witness for `node_reach`) | `anvil-mcp` tool `analyze` `{query, target}` | derived-relation JSON (no new computed truth) |
| MCP `coverage` / `coverage_gaps` | the achieved-coverage readout (same as `--introspect`'s `coverage_readout`) and the recorded `tool_matrix` gap list | `anvil-mcp` tools `coverage` / `coverage_gaps` | coverage JSON |

### 3. Downstream acceptance — *"does a tool reject ANVIL's output, and which one?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `validate` (CLI/MCP) | per-tool accept/warn/reject verdicts through the hardened allow-list runner (`verilator`/`yosys`/`iverilog`/`sv2v`/`slang`) + the `tool_verdict` classifier | `anvil-mcp` tool `validate` `{sv, tools}` | per-tool `ToolReport` |
| `tool_matrix` | the repo-owned scenario sweeps and gates: `--phase1..4-gate`, the structured-surface `--function-emit-gate` / `--generate-loop-gate` / `--task-emit-gate` / `--cone-function-gate` / `--multi-output-task-gate`, `--signoff-knob-sweep-gate`, `--sv-version-gate`; `--yosys-mode <without-abc\|with-abc\|both>`, `--iverilog-compile`, `--sv2v`, `--slang` | `cargo run --bin tool_matrix -- --out ./tm --phase4-hierarchy-gate --yosys-mode both` | per-module/-design pass-fail + `tool_matrix_report.json` (`coverage_gaps = []` is the exit criterion) |
| `tool_matrix --diff-sim` | **semantic** disagreement: cross-simulator trace mismatch (iverilog ↔ verilator), not just acceptance | `cargo run --bin tool_matrix -- --diff-sim --out ./tm` | per-DUT `diff_sim` field + `saw_design_with_cross_simulator_agreement` |
| `divergence` (CLI/MCP; `tool_matrix --divergence`) | **acceptance** disagreement: one tool accepts while another warns/rejects valid-by-construction RTL | `anvil-mcp` tool `divergence` / `anvil hunt --divergence` | a `DivergenceReport` (accept_reject / accept_warn / warn_reject classes) |

### 4. Reduce a finding to a minimal reproducer — *"what is the smallest failing case?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `minimize` (CLI/MCP) | the minimal still-failing RTL for a rejected artifact (budgeted shrink) | `anvil-mcp` tool `minimize` `{sv, tools, budget}` | minimized `.sv` + trace |
| `anvil hunt` | the turnkey loop: fuzz a deterministic seed sweep → detect (reject/warn, optional `--diff-sim` / `--divergence`) → auto-minimize → emit a self-contained reproducer bundle | `anvil hunt --seeds 100 --tools verilator,yosys --yosys-mode both --out ./bundle` | a JSON `HuntReport` + per-finding reproducer bundle (`--out`) |
| `manifest.json` | the seed + **effective knobs** that produced any `--out` artifact — the reproduction key to attach to every bug report | written per `--out` run | `manifest.json` (per-module / per-design) |
| MCP `anvil://artifact/<run_id>/{sv,introspection}` | the cached artifacts for a hunt finding's `run_id`, served as resources | `anvil-mcp` resource read | the `.sv` / introspection doc |
| `scripts/hunt_sweep.py` | **the corner a seed sweep never leaves.** `anvil hunt` fuzzes seeds at ONE knob profile, so a campaign run at defaults re-measures the corner every snapshot and every gate already cover; this drives the **knob axis** — 11 profiles, of which seven exist for the surfaces no `config::presets()` preset raises (motifs, types, qualifiers, dedup/identity, duplication, and `all-live`, which fires **26 of 26** declared knobs in one design). The four curated profiles are **derived through the binary** (`anvil --profile X --dump-config`), never copied — `presets()` is already their authority (`0033`). **Its load-bearing part is a floor, not the loop:** `Config` has no `deny_unknown_fields`, so `anvil --config` **silently drops an unknown key** — measured, a config with `fsm_prob` typed `fsm_probb` at `1.0` emits output byte-identical to the default and exits `0` — which would make a hand-written profile set measure the default under eleven names. Every override key is therefore checked against the key set `--dump-config` really emits, and an unknown one is a **hard failure** (exit `2`). The firing census splits a profile's declared surface four ways because they are four different facts, and only one of them is a defect signal: **never rolled** (roll-capable, `0` attempts — the pass does not run in this lane) is not *rolled and lost*, and neither is **not roll-based**, whose silence is correct. Roll-capability is **derived from the binary** (`anvil --steer <name>=1.0` exits `1` on a non-knob), after a first cut pinned a list and cried wolf on the two duplication *thresholds* beside a real finding | `python3 scripts/hunt_sweep.py --derive-only --firing-seeds 20` · `--profiles <a,b>` · `--seeds N` · `--diff-sim` · `--self-test` | per-profile firing verdict, then per-profile cost / clean / findings, then every finding with its `run_id`. **10 rung-R1 `--self-test` rows** — `S1` is the unknown-key floor, `S3` deletes a profile's overrides so it collapses onto the control, `S8` requires the roll-capability probe to reject a fabricated name **and** accept some real knob (a phrasing no new `KnobId` row can go stale against), and `S9` rebinds that probe to each constant and requires every declared knob to swap buckets — a leg returning a constant passes neither half. **NOT a gate**: the exit code is instrument health, so a campaign that finds ten rejections exits `0` while a tripped floor exits `2` |

### 5. Reproducibility & resource safety — *"is the output still byte-stable, and is the run bounded?"*

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `tests/snapshots.rs` (`insta`) | a *real* change in generated SystemVerilog for a canonical `(seed, config)` — the byte-identical contract | `cargo test --test snapshots` (or `cargo insta test`) | snapshot pass/fail; an intended change is a deliberate `cargo insta accept` in the same slice (`COMMIT.md` INSTA-SNAPSHOTS protocol) |
| `--max-rss-mb <MiB>` / `--ram-abort-pct <1..=100>` | runaway memory inside ANVIL's own process — abort an `--out` run cleanly (exit `99` + seed+knobs on stderr) once RSS / host RAM% crosses the ceiling | `anvil --seed 42 --count 1000 --out ./g --max-rss-mb 8192` | clean deterministic abort; never changes emitted RTL |
| `scripts/ram_guard.sh` | runaway memory in an *external* job (a heavy `cargo test` / matrix sweep) — kill it before the host thrashes. **Also the safe way to read a long run's verdict:** its final line is always `ram_guard: EXIT <n>`, and `--log FILE` keeps the full transcript while printing a bounded summary | `scripts/ram_guard.sh --threshold 90 --log .cache/run.log -- cargo test` (note the `--` separator) | guarded run + bounded tail + the real status as the last line |
| `scripts/hooks/block_status_destroying_pipe.sh` | a verification command piped into anything — `cargo test \| tail -25` reports **tail's** status (always `0`), so a failing run reads as a pass and the transcript is truncated on top. Wired as a `PreToolUse` hook in `.claude/settings.json`, so it *blocks* rather than reminds. `git commit` / `git push` are heads too since `UNGATED-PRACTICE-AUDIT.4` | fires automatically; the tracked control is `scripts/hooks/probe_block_status_destroying_pipe.sh` (34 cases), and `BLOCK_HOOK=<file>` points it at a `git show HEAD:` baseline to prove a head addition is load-bearing | exit `2` + the safe forms. Narrow by construction: only this project's verification heads, so `git log \| tail` and `git diff \| tail` never fire |
| `scripts/commit_slice.sh` | a commit message destroyed by a cleanup that ran although the commit did **not** land. `COMMIT.md` steps 7–9 in one process: it clears `git_message_brief.txt` **only** on success, refuses an empty or missing brief, and ends with `commit_slice: EXIT <n>` so the verdict survives a pipe | `scripts/commit_slice.sh` (replaces the hand-sequenced `git commit -F …` then `truncate -s 0 …`) | the new `HEAD` line on success; on failure, a loud "brief left INTACT" and git's own status |
| `scripts/measure_test_cost.sh` | **which tests** a slow `cargo test` target actually spends its time in — the question a per-binary total cannot answer, and the one that decides the repair, since a suite dominated by ONE test and a suite of many uniformly slow tests need opposite fixes. Runs each test **alone** (`--report-time` is nightly-only) and reports total / median / mean and the top-N with their shares. `TEST_NAMES_FILE=<file>` restricts a second pass to the rows a cheap parallel sweep promoted. **Count-floored** — it refuses to report a distribution over a subset, which is how its first run caught `xargs -I{}` silently recording 1 of 134 rows | `scripts/measure_test_cost.sh pipeline 8` then `TEST_NAMES_FILE=top.txt scripts/measure_test_cost.sh pipeline 1` | per-test TSV + the distribution; `CI-GATE-HEALTH.5a` measured `recursive_hierarchy_*` at **79.5 %** of `tests/pipeline.rs` |
| `scripts/probe_commit_slice.sh` | **which shell separator actually destroys an unlanded message** — the question the KM card got wrong for a week. Part 1 re-runs the five hand-sequenced shapes against a throwaway repo whose hook rejects (`&&` is **safe**; `;`, an unconditional next command, and a **piped** commit are not, because the pipe defeats the `&&`); Part 2 proves the helper above. Row E is the anti-vacuity control — without it, "preserved" also passes for a truncate that never runs | `bash scripts/probe_commit_slice.sh` | 13 rows PASS/FAIL + exit status; sandbox under `.cache/`, rebuilt per run |

### 6. Gate quality — *"can this check actually fire, and did my experiment run?"*

The instruments above pinpoint issues in ANVIL's **artifacts**. This one pinpoints an issue in
ANVIL's **gates** — or rather in the experiment used to trust one.

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `scripts/negative_control.sh` | a negative control whose **mutation never landed** — `sed -i` / `perl -pi -e` exit `0` whether or not the pattern matched, so a mistyped substitution leaves the tree unchanged, the check passes, and that reads exactly like a control that correctly did not fire. `apply` refuses a zero-count substitution *before* any verdict can be read; `restore` is verified with `cmp`; `probe` runs the whole cycle against a **declared** expectation | `scripts/negative_control.sh probe <file> '<perl-subst>' <fires\|silent> <cmd…>` · `--self-test` | per-probe PASS/FAIL; exit `9` means *the experiment did not run* (distinct from `2`, a broken expression) |
| `scripts/control_workflow_parse.sh` | whether `WORKFLOW-PARSE` can fire — its first row replays the **real** `2026-06-21` line that kept a workflow from ever being scheduled, so if that row stops firing the gate has stopped protecting what it was written for. Asserts the near-misses silent (the block-scalar repair, a quoted value, a colon with no following space, the `on:` key YAML 1.1 reads as boolean true, a multi-document file), and proves the **missing-parser** path fails *loudly and by name* rather than skipping — on a PATH built to exclude `ruby`, since trimming `PATH` is not enough where `ruby` lives beside `git` in `/usr/bin` | `bash scripts/control_workflow_parse.sh` | 13 rows PASS/FAIL + exit status; sandbox under `.cache/`, rebuilt per run |
| `scripts/control_task_tree_index_probe.py` | whether the index-recoverability probe's floor is scoped to the **table** or to the **section** — the difference between a floor and a nuisance. 14 constructed fixtures (`0047` rung R1), each declaring the repaired parser's verdict **and** the `git show HEAD:` baseline's, because a control that exercises only the new code proves it self-consistent and never proves the repair mattered. Rows **M**/**N** are the anti-vacuity leg: `parse_rows`' full per-row product is hashed and compared across the repair at two revisions, so *"the floor moved and no figure did"* is measured rather than asserted. A missing baseline is a **hard failure** (exit `2`, distinct from a row failure's `1`), never a skip | `python3 scripts/control_task_tree_index_probe.py` | 14 rows PASS/FAIL + exit status; sandbox under `.cache/`, rebuilt per run |
| `scripts/frontier_integrity.py` | a task tree's `## Current Frontier` that a session cannot act on unambiguously — **two rows numbered `1`**, one leaf in two rows, a row whose `Status` contradicts the node it names, or a **container in an ordered slot** (`docs/TASK_TREE.md` Current Frontier Rules). `MEMORY_ARCHITECTURE.md` §5 makes that row *the* resume step, so this is a resumability defect, not tidiness — found at `.12a`, **17 violations over 6 trees**, two of them leaves complete and committed while their node still read `pending`. **Convention-independent:** 18 trees drop a closed leaf's order to `—`, 32 keep it, so order-sequence contiguity is deliberately **not** asserted. Floors on zero files / tables / rows / nodes at **exit 2**, distinct from a violation's `1`. **A LIVE GATE CAN PARSE ITS TWO SIDES AT DIFFERENT DEPTHS, AND ITS OWN REPORT IS WHAT HIDES THAT** (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.28`): the frontier-row filter was `[A-Z0-9-]+\.[0-9A-Za-z]+` — **one dot** — while `NODE_ID` reads any depth and `docs/TASK_TREE.md` *ID Rules* define `<TREE>.1.1.1` unbounded, so a deeper row was dropped by a bare `continue` and all four assertions passed over it in silence. **47 of 317 rows (14.8 %) across 8 trees**, deepest `IDENTITY-DEEPENING.3b.2b.2a` — and `270 row(s); 0 violation(s)` printed the **accepted** count, so a missing seventh of the subject read exactly like a clean repository. Widening found **0** new violations, so nothing was masked; what was wrong is that nothing *could* have been. **Why eleven green control rows never saw it — the transferable half:** `F1`–`F11` build `rows` dicts and hand them straight to `violations()`, so they **bypass the extractor entirely**, and a control that constructs its own input cannot see a defect in the code that would have produced it. `parse()` is now `parse_text()` + a file wrapper and rows **`P1`–`P5` parse TEXT**, proved load-bearing by rebinding `ROW_LEAF` to the pre-fix pattern in-process (rung R1 — no file touched, so `exit 9` cannot occur). **A fifth assertion was designed, measured and DROPPED rather than shipped:** *every backticked leaf cell must match the id grammar* would convert silent drops into loud reports, but flags **56 of 373** live cells — frontier table **shape** is heterogeneous (one tree's frontier is prose; two use suffix-only `.1` references) — and a gate that cries wolf gets deleted, taking its real coverage with it | `python3 scripts/frontier_integrity.py` · `--self-test` | per-violation lines + a totals line; **16 rung-R1 `--self-test` rows**; run as one leg of `MEMORY-ARCH` on every commit and in CI |
| `scripts/lane_frontier_census.py` | **which roadmap LANES still have registered, workable leaves — and which have run dry.** `docs/TASK_TREE.md` *PNT Selection Rules* tell a session to pick the first eligible leaf in the first active tree, and nothing reported what that instruction was choosing **from**, so PNT keeps landing wherever the leaves are. Measured `2026-08-15`: **91 trees, 73 lanes, 20 families, 38 workable leaves** — `Workflow` **30 (78.9 %)**, with `Live-doc hygiene` **92.1 % governance**; `Capability` **2** (one deferred on external tooling) and **`Usability` ZERO** across 6 lanes with 3 live trees. **Three legs, never summed:** COVERAGE (every tree carries `- Roadmap lane:` — the derivation's own floor, since lane is read per tree and **never** from a list here), WORKABLE, FAMILY. **THE TREE-STATUS FILTER IS THE LEG TO UNDERSTAND**: the `sealed` predecessor carries **20** `pending` leaves *correctly* — `-2.1` adopted them under successor ids and `0062`/`0064` forbid re-statusing a sealed record — so a census reading NODE status alone reports that lane at **42** instead of 22 and the repository at **58** instead of 38. `deferred` is deliberately **not** filtered: a parked tree still has unfinished work. **The lane field is not a partition** (73 strings / 91 trees), so *"this lane is dry"* is the **normal** end state; the **family** prefix is where the question is well-posed, and it is derived from the field's own punctuation — near-synonyms (`Docs`/`Documentation`) are **reported as they are**, because normalizing them would be the hardcoded list this instrument may not have. **NOT a gate, and that is the ruling rather than an omission**: 16 of 20 families are dry and nearly all *should* be, so a dryness gate fires on the majority of its subject for the correct reason | `python3 scripts/lane_frontier_census.py` · `--json` · `--self-test` | the three legs, then every workable leaf by lane and every stranded one. **16 rung-R1 `--self-test` rows**: `A1`–`A7` cover every live prefix shape including a no-space slash that must **not** split; **`B1`/`B2` hold the sealed trap in both directions** — 2 workable **and** 20 reported *stranded*, because a silent exclusion is indistinguishable from a parser bug; `C1` sweeps one tree to **0/1/5** so a leg returning a constant passes none of the three; `F2` asserts the real repository clean on the coverage floor **first** (§7's saturated-instrument trap) |
| `scripts/index_frontier_agreement.py` | **a `docs/TASK_TREE.md` index row that contradicts the tree it advertises** — the sibling of the leg above, and the gap between them is why this class had no owner: `frontier_integrity.py` holds a tree against **its own** nodes and never against the row advertising it. Measured at `-2.28` at **3 of 20 rows**, and **2** by the time `-2.29` ran — that leaf had repaired this tree's own row in the commit that registered it. Two advertised **closed** leaves; one read *"None active"* over an ordered `pending` one, **and that is the direction that costs work**: *PNT Selection Rules* send a session to the index **first**, so the row makes it skip the tree and that leaf is never picked. **ONLY THE HEAD OF THE CELL IS READ, and that is the whole cry-wolf defence** — the row contract is *"the leaf that is NEXT, plus at most one clause saying why"*, and **6 of 20** live rows name closed leaves in that clause, so *every leaf named must be open* would fire on 6 correct rows. **Generating the cell was rejected on the contract rather than on taste:** `-2.27` measured the cells at **0.0 % residue**, which reads as a licence to derive them until you notice the clause is prose no generator can produce (`CI-GATE-HEALTH`'s is a fact about a push cadence). **The tree-side answer is the first open ORDERED leaf, never order-1** — 32 trees keep a closed leaf's order, so `OVERFLOW-DESTINATION-INSTRUMENTATION` correctly advertises `.4` at **order 9**. The tree side is `frontier_integrity.parse` **reused, never forked**, so the two legs cannot parse one document two ways. Floors at **exit 2** on zero rows, zero claims or zero resolved trees, distinct from a drift's `1` | `python3 scripts/index_frontier_agreement.py` · `--self-test` | per-drift lines + a totals line; **18 rung-R1 `--self-test` rows**, `P1`–`P6` parsing TEXT so the extractor is exercised rather than bypassed, `S1` holding convention B silent and `S3`/`S4` a **prose** frontier silent by construction; run as one leg of `MEMORY-ARCH` on every commit and in CI |
| `scripts/part_change_gate.py` | **what a commit CHANGES in one part** — the reusable per-part harness, and its first assertion: a task file's `- Last updated:` field may not **grow**. `docs/TASK_TREE.md` asks Metadata for a *date, overwritten in place*; `0063` §(f) could only write that as prose. **The basis is the ruling, not a detail** (`0067`): a change-scoped check has three candidate bases and *they coincide the moment the commit lands*, so the obvious *worktree vs `HEAD`* is identically empty at every CI checkout and would read green forever at the layer `0057` says nothing in the repo can observe. It reads the **INDEX against `HEAD`** when something is staged — the index is what lands, so an unstaged growth is silent — and falls back to **`HEAD` against `HEAD~1`** on a clean tree. **Grandfathered by construction**: the baseline is read from git per part, so no pinned set exists to drift. `--replay` re-derives the class from history **with its population** — **248 of 314 at-risk rewrites, 79.0 %**, +72,360 B over 44 parts — and **refuses a zero-exposure window**, printing it vacuous rather than clean; `--since REV` derives a window instead of hand-counting one. Both were added at `-2.24`, after the bare count let `0067` publish an observance claim over an **empty** sample; `--census` re-derives the premise (**92** field lines over 91 parts, the two frozen chains at 33,890 B and 21,782 B — a *smaller* number here is a retro-edit and a failure per `0063` §(d)). **18 rung-R1 `--self-test` rows**, exit-code discriminated: `S4` fires on accretion containing no `Previously` at all, `S5` on a **second** field line — the third syntax, which a per-line predicate is silent on — `S6`/`S8` stay silent on a shrink and on growth elsewhere in the same part, and `F2`/`F3` are §9's *delete the subject* at exit 2. **`UNGATED-PRACTICE-AUDIT.10` attaches to this harness rather than rebuilding it** (`0065` §(c)) | `python3 scripts/part_change_gate.py` · `--self-test` · `--census` · `--replay` · `--basis` | the basis, parts examined, universe size, and each growth with its byte delta; run as one leg of `MEMORY-ARCH` on every commit and in CI |
| `scripts/pinned_git_tally_census.py` | a control row that asserts a **literal against a number git history moves** — stale on arrival, because the commit writing the literal is one of the commits it counts (`0051`; the shape `.20` deleted from the registry and `.25` found alive in `control_task_collection_seal_probe.py` row `L4`, pinned at 222 → 455 → red at 576). **Its candidates are not all of its title's class, and that is the point of not calling them verdicts:** it selects by *magnitude*, so `.27` classified `control_task_index.py`'s `[42]` as a literal pinned to **arithmetic** — `len(sha256(x).hexdigest()[:42])` is 42 for every input — the opposite cause to a moving tally and equally unfalsifiable, which only the question *"can this ever be false?"* separates. The set went **8 → 7** files on that deletion, so the census is known to track a repair rather than merely to have been run once. **Reach is derived and transitive** (direct `git` call, or a local import/invocation of a script that has one) over **every tracked `.py`/`.sh`/shebang file repo-wide, never a curated list of controls** — the `.8a2`→`.8b` lesson. **Sign is the discriminator:** a literal `0`/`1` is a structural claim, `>= 2` is a tally. Subscript indices and row prose are pruned — a false positive it first reported **against itself** | `python3 scripts/pinned_git_tally_census.py` · `--json` · `--self-test` | universe / git-reaching / candidate counts, then each site as `file line [literals]`. **Candidates, not verdicts:** classification belongs to the owning leaf |
| `scripts/control_markdown_tables.sh` | whether `TABLE-RENDER-FIDELITY`'s **three** assertions can fire — an over-split row, and a row in no table at all — and, the half that matters more, whether they stay **silent** on every plausible near-miss: a fenced pseudo-table, an indented-code one, an escaped pipe, a short row, a blockquoted row. A **constructed fixture** (`0047` rung R1), so there is no substitution to mis-apply. **Since `-2.25` a third assertion and 3 more rows**: a **trailing** short row (a blanked column) and a **leading** one (every later value under the wrong heading) both FIRE, where this control previously asserted a short row **silent** — a reversal recorded in the row itself rather than quietly flipped. **`M1`/`M2` are the pin's own anti-vacuity pair**: the same short row, pinned and unpinned, must be forgiven and then fire — a pin that forgave everything passes `M1` and fails `M2`. The pin is a **swept parameter** out of necessity, the fixture having no `docs/tasks/` to hold the 4 unrepairable rows | `bash scripts/control_markdown_tables.sh` | 15 rows PASS/FAIL + exit status; sandbox under `.cache/`, rebuilt per run |
| `scripts/sweep_controls.py` | **a control that is RED on the unmutated tree and that nothing re-runs** — `CLAIM_VERIFICATION.md` §7 item 4 (*fire every control and confirm it goes RED*) made re-runnable. **The universe is DERIVED, never listed** (`0033`): three disjoint, precedence-ordered classes from `git ls-files` — `control_*.{sh,py}`, `probe_*`/`reverify_*`, and any tracked `*.py`/`*.sh` whose text declares `--self-test` — so a control added tomorrow is swept the day it lands. **THE VERDICT IS THE EXIT CODE AND ONLY THE EXIT CODE**, discriminated `0` green · `1` RED · `2` BROKEN · `9` [`0047`](docs/decisions/0047-negative-control-carrier-is-the-mutation.md)'s *the experiment did not run* · anything else UNKNOWN reported as itself — because §6's own opening paragraph records a control that reported four PASSes it had not earned when a bash syntax error exited `2` on every case. Row counts are parsed and published as **lexical and supplementary**; their one load-bearing use is the **DISAGREEMENT** leg, an executable that prints a failing row and exits `0`. **`git status --porcelain` is taken either side of every member**, so a control that mutates a real file and fails to restore it is caught — the one property no control can assert about itself. **Measured `2026-08-15` at `CLAIM-VERIFICATION-ADOPTION.1c`: 31 executables, 474 rows, 258 s — 4 RED, and all four for the SAME reason, which was not the reason any of them was written to fail** ([`0072`](docs/decisions/0072-a-constructed-fixture-protects-the-input-not-the-premise.md)): a fixture can be rung-R1 **constructed** and its **premise** still pinned to a live fact about the repository — a registry literal, a leaf's status, an OWNER cost of `0`, a `+1/−1` delta meaning *exactly one part is sealed*. **A premise is hardest to see when it currently reads `0`.** **NOT A GATE** and absent from the driver: the wall-clock column is nondeterministic (`DOCTRINE_ENFORCEMENT.md` §4(3)) and one member costs 162 s (§4(7)) — so **nothing re-runs this sweep either**, which is the class it exists to find, one level up. **Honest limit:** it proves each control **runs and reports**, never that its rows still exercise their subject; that is §9's *delete the subject*, per control | `python3 scripts/sweep_controls.py` · `--list` · `--only <substring>` · `--json` · `--self-test` | per-executable exit code, verdict, wall-clock and rows, then five finding classes (RED · BROKEN · NO-RUN · DISAGREEING · LEFT THE TREE DIRTY). **19 rung-R1 `--self-test` rows**; `S0` asserts the live derivation clears every floor first, `S2` is *delete the subject*, `S3` holds class precedence so the three counts still sum, and **`F6` is the recursion guard the instrument earned by finding itself in its own universe** — named `control_sweep.py`, it classified into the `control` class and would have swept itself forever |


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
defect in the only surface they see. These instruments measure that surface. All three read the
**rendered** book, so `mdbook build book` runs first.

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `scripts/book_prose_census.py` | wall-of-text blocks: every rendered prose block over a threshold, with its source anchor and **what could actually repair it** (`SPLITTABLE` / `RUN-ON` / `LIST-ITEM` / `TABLE-CELL`). Code (`<pre>`) is excluded and `<li>`/`<td>`/`<blockquote>` are counted, because a `<p>`-only regex census was blind to 5 of 11 oversized blocks | `scripts/book_prose_census.py --threshold 1500` · `--json` | per-block table + denominator, over-threshold count, worst block, oversized mass |
| `scripts/book_list_signature.py` | a book edit that silently **changed list structure** — dropping a list item's continuation indent promotes the continuation out of its `<li>` and ends the list, with `mdbook build` exiting `0` | `--save F` before the edit, `--compare F` after | per-chapter `<li>` count + content SHA; exit `1` on any change |
| `scripts/prove_words_unchanged.py` | that an edit was **whitespace-only** — collapses all whitespace and requires byte-identity against a git ref. Strictly stronger than `git diff --ignore-blank-lines`, which cannot permit a break at a sentence that begins mid-line | `scripts/prove_words_unchanged.py --ref HEAD book/src/*.md` | per-file `OK`/`DIFF` + the located divergence |
| `scripts/prove_clauses_unchanged.py` | that a **run-on → markdown-list** conversion dropped, invented, reworded or **reordered** no clause. That edit is not whitespace-only — it removes the separating commas and the `and`/`plus` connectives — so the word proof necessarily fires and proves nothing; this one removes exactly what a list conversion may change and requires the remaining word *sequence* to be identical | `scripts/prove_clauses_unchanged.py --ref HEAD book/src/*.md` | per-file `OK`/`CLAUSES DIFFER` + the located divergence |
| `scripts/prove_clauses_unchanged.py --allow-move` | that a **lift** — moving a run out of a container it does not fit, e.g. a GFM cell that cannot hold a block-level list — dropped or invented no **word**. A lift is a reordering of the file by construction, so the default mode fires on it and reports nothing useful. The unit is the **word, not the clause**, and that is measured rather than stylistic: a list conversion deletes the separators that *define* a clause boundary, so a clause multiset reports a spurious *N removed / 1 added* on a correct edit | `scripts/prove_clauses_unchanged.py --allow-move --ref HEAD book/src/*.md` | per-file `OK`/`WORDS DIFFER` + every word added and removed |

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
Whether anything should *watch* paragraph size is `BOOK-PARAGRAPH-BLOBS.2`'s question, and decision
[`0047`](docs/decisions/0047-negative-control-carrier-is-the-mutation.md) prefers removing the need
over watching harder.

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

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `scripts/offvolume_scratch_census.py` | **a tracked script that creates scratch off the repository volume** — `0031` §1 at runtime, under a green driver. Universe **derived** (`git ls-files '*.sh' '*.py'`, the published claim's own denominator), never listed. **A MENTION IS NOT A CALL, and the false positive is live**: `scripts/claim_leg_census.py` names `mktemp` inside a docstring describing this very breach, so a hit counts only in **command position** and never on a comment line — `0071`'s *mention vs invocation* on a second axis. **The classifier's bias runs AGAINST the comfortable reading**: a site is ON-VOLUME only when its own call text names a repo-derived destination (`ROOT`, `.cache`, `BACKUP_DIR`), so anything ambiguous is reported as a breach. **The severity leg is the REACH**, derived from the driver's own `DOCTRINES` array: a site inside a registered check runs at **E3 and E4 — every commit, no exceptions**. **TWO UNITS, NEVER CONFLATED**: measured `2026-08-15` at `CLAIM-VERIFICATION-ADOPTION.1d` as **5 off-volume calls at 4 sites** (one line carries two `mktemp`s) against **2** on-volume, and `UNGATED-PRACTICE-AUDIT.11` published **four SITES** — so the finer count is disclosed rather than published as a contradiction. Its first cut used a greedy argument capture that swallowed the second call on that line and looked correct. **NOT A GATE**, and the disposition is `UNGATED-PRACTICE-AUDIT.11`'s: it owns the four repairs, the ruling on whether the doctrine gains a leg, and the control that must fire on a bare `mktemp` while staying silent on both compliant forms | `python3 scripts/offvolume_scratch_census.py` · `--json` · `--self-test` | the two units with their reach, then every off-volume call with its source line and gate state, then the on-volume repair pattern. **15 rung-R1 `--self-test` rows**; `S0` clears the live floors first, `S1b` is the two-calls-on-one-line row the first cut failed, `S3` replays the live docstring false positive, `S6` asserts the bias direction, and `F4` floors on an empty ON-VOLUME class because this repository's two compliant sites are `.11`'s own named repair pattern |

---

### 10. Live-document containment — *"is this document governed, and by what?"*

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` (decision [`0052`](docs/decisions/0052-live-document-size-containment-adoption.md))
requires every long-lived document to declare a lifecycle, an owner, a canonical source and
the operation that bounds it. These two modes are the derivation and the join; the limits,
milestones and checker are later leaves of `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`.

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `scripts/live_doc_inventory.py` | which documents exist, how big they are on all five axes, and where reader-navigation and **author-overflow** routes lead — the latter derived from enforcers' own failure hints, because a gate that tells an author *"move it to X"* is a real pressure edge | `python3 scripts/live_doc_inventory.py` · `--json` | per-surface table + route counts + the residual, which must be `0` |
| `scripts/live_doc_inventory.py --classify` | a live document nobody has classified, a declaration naming a document that is not there, two records for one path, a lifecycle outside the doctrine's eight, or an unused class left unexplained | `python3 scripts/live_doc_inventory.py --classify` | per-class counts + both residuals; exit `1` on any breach |
| `scripts/live_doc_inventory.py --axis-liveness` | a two-axis cap pair with a **dead axis** — the pair implies a density (`bytes_cap / lines_cap`), and only the axis whose implied density crosses the surface's achievable band can ever bind. **Both** of ANVIL's hand-derived pairs have a vestigial *line* axis. Reads each cap from the script that **enforces** it, never a copy. **Also re-derives every limit the registry declares** — implied density, both milestones and the ceiling — from that surface's own health target and measured transaction quantum, so a mistyped number fails here rather than shipping under a ratchet that makes raising it expensive | `python3 scripts/live_doc_inventory.py --axis-liveness` | per-pair measured vs implied density, the line count at which the byte cap binds, and the verdict; then per limited surface its actual-vs-target state (`ok` / `warning` / `rollover` / `OVER-CEILING`) and a `FAIL:` line for every number that does not reproduce |
| `scripts/live_doc_inventory.py --authority` | a `maintained_reference` declaration that has drifted from the tree — the class the doctrine forbids a **fixed aggregate cap** on, so the only thing bounding it is *exact fresh authority for every aggregate change*. Re-derives every leg and fails on any drift. **The per-change authority is REPORTED, never declared** — `.20` deleted the three stored tallies from all 14 records and made them **fail closed**, because a commit tally is a property of *history* and the commit that writes it is one of the commits it counts, so no written value is ever right at the moment it is written (`0051`). What the mode asserts instead is the property itself: the work-unit id must **resolve**, with the pattern read from `.githooks/commit-msg` and the era boundary derived from `git log --diff-filter=A`, never typed — and a **nonzero residue FAILS**, naming the commit and its subject. That is this mode's one repository-compliance leg; every other is declaration health. It also re-derives **navigation depth** in one unit — *steps below the front door*, so a singleton's heading tree and a collection's index file are one scale — and **per-part** status, whose deferred owner is **resolved** against `docs/tasks/` rather than trusted. The depth target is derived from `book/src/SUMMARY.md`, the one complete mandatory index `ENUMERATION-PARITY` and `BOOK-LINK-TARGETS` already hold on every commit, and **the anchor is re-measured every run: if it moves, this FAILS rather than following it upward**. **Since `.16b2` it also holds the declared `navigation.index` against the measured one** — that field was documentation no leg read, so a record could name one document and be measured against another and the two numbers would still reconcile — accepts a third per-part status, **`derived`** (an arithmetic block `--partitions` owns, asserted by the record carrying a part selector rather than by naming a mode), and **pins the governed era's unresolvable work-unit ids** by count + SHA-256 with the declared set held **EQUAL** to what git derives: a new one fails on the commit that mints it, a repaired one fails too and asks for a re-pin. **That pin is not a softening — it is what let the leg stay a hard failure after it first found something**; the 17 members and why they cannot be repaired are `0060` §(e) and [[a-registration-commit-cannot-name-a-resolvable-id]] | `python3 scripts/live_doc_inventory.py --authority` · `--json` | per-surface hops / depth / entries / authority tally / pinned count, then the two debt classes — surfaces with **no route at all** and surfaces past the depth target |
| `scripts/live_doc_inventory.py --partitions` | a declaration whose number has stopped following from the contract it was derived from, over **every record that declares PARTS**. **Two classes since `.16b2`, not one:** `partitioned_canonical`, plus `maintained_reference` where a part selector is declared — per-part limits, member accounting and front-door completeness are properties of a *collection with parts*, and the doctrine asks the second class for exactly the same per-part bound while replacing only its fixed aggregate cap with exact per-change authority. Scoping this mode by lifecycle would have deleted four live mechanisms from `docs/tasks/` the moment it was reclassified, **silently**. Selecting on the *part selector alone* was tried and is wrong: two `operation_bounded` singletons declare one for `--debt`. On the authority-governed class `file_count`/`aggregate` must read **`inapplicable`**, name `aggregate_change_authority` as the replacement and an authority that decided it — and a `partitioned` collection may **not** borrow that contract. Re-derives all three: **per-part** (`contract_sections × 26 + fixed + per_member × multiplicand`, at 65 B/line), **file-count**, and **aggregate** (`file_count × per_part`, minted only where the file count is derived). The three constants are **read from `README.md`'s landed `.4b1` record**, never re-typed, so this class cannot fork from the snapshot class. A **measured** multiplicand is re-measured rather than trusted; a debt-sized ceiling is checked for shape and frozen basis, never recomputed from the live worst part. Every member must be a **part, the front door, or a declared `other_member`**. **Since `.16b1` it also decides the doctrine's front-door completeness clause** — *presence of an index file alone proves nothing* — with the doctrine's own three proofs: a `literal_toc` and a `generated_index` must **name every member** (floored, so a reader matching nothing dies loudly), a `generated_index` must additionally name a tracked generator and a check **registered in the driver** and be named by its own front door, and a `query_contract` must state its expansion **verbatim in the document** with that rule held equal to the part selector. **Since `-2.4c` the third proof also has a navigation consequence** ([`0068`](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)): a `query_contract` door names no member, so `--authority` measures its `index_entries` as **`inapplicable`** rather than counting, and the record must then name `index_entries_replaced_by` and `index_entries_authority` — the *explicitly inapplicable rather than silently unlimited* obligation `file_count` already carries, one level down. Its depth is **1 by construction** (the reader applies the rule and is *at* the member), which is the class **minimum** and so cannot undercut a target an enumerating door would meet. `index_shape()`'s count floor was **not loosened**: it fired correctly, and loosening a count floor is what lets every navigation leg pass vacuously. **Since `-2.2` it also holds the `unreachable_for_floored_parts` declaration** ([`0066`](docs/decisions/0066-a-target-no-admissible-derivation-can-reach.md)) — a part whose contract-protected evidence leg *alone* exceeds the per-part target cannot reach that target by any operation this repository permits, so the record declares the **rule** and this leg re-derives the bound the claim rests on: `health_target.lines × health_target.max_line_bytes`, which is the ceiling of the **whole** derivation space because `_derive_block_target` admits exactly two cost models and the row constant is also the max-line target. **The set is derived and so is the block's PRESENCE**, which is the half that matters: a leg that only validated a block it *found* would be silent on that block's deletion — `DOCTRINE_ENFORCEMENT.md` §9's acceptance test failing on the day it was written — so the floored count is measured with `task_part_pressure_probe.dissect` (reused, never re-implemented) and the block is **required** where it is nonzero, **forbidden** where it is zero. A stored `members` / `count` / `parts` key is a **hard failure**, the `.20` treatment applied before the shadow can grow back | `python3 scripts/live_doc_inventory.py --partitions` · `--json` | per-surface parts / target / over-target count / worst part / worst line / aggregate / front-door treatment, then the file-count verdict per surface |
| `scripts/control_partition_declarations.sh` | whether `--partitions` can fire, and — the half that matters more — whether it stays **silent** on a near miss. **30** rows since `-2.2`: the per-part arithmetic, the measured multiplicand, both constants forked from the record they are read from, the derived aggregate detached from its factors, the **four maintained-reference replacement legs** (`.16b2`), an unresolvable `unmet` owner, an unnamed missing operation, both member-accounting legs, an unfrozen debt ceiling, `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject* **three** times, both count floors, and **three** length-preserving prose edits that must not move a number. **Rows `V1`–`V7` are the ones to read** (`0066`): the unreachability bound forked from the two factors it is the product of, the floored set **stored** rather than derived, the floor named with no authority, unreachability relabelled as *debt*, a named deriver that is not in the tree — and **`V6`, which deletes the declaration outright and must FIRE**, the row that stops the whole leg from passing vacuously. **Two rows of this control went stale in the same slice that added them and the instrument caught it**: `-2.2` moved the target and the density constant, and rows `A`/`B` reported *the mutation never landed* (`negative_control.sh`'s `exit 9`) rather than a verdict — which is the failure that mode exists for, arriving on a control's own maintenance rather than on a typo. Discriminates the exit code (`1` fired · `0` silent · anything else **the check is broken**) and asserts the unmutated tree silent first, against §7's saturated-instrument trap | `bash scripts/control_partition_declarations.sh` | 23 rows PASS/FAIL + exit status; log under `.cache/scratch/` |
| `scripts/live_doc_inventory.py --operations` | a class requirement that is neither met nor named — the three **operation-bounded** classes (`rolling_ledger` 1 · `generated_projection` 1 · `archive_terminal` 2) share no arithmetic, so what it holds is a **shape**: the doctrine's own containment sentence per class, decomposed into named requirements, every one answered `derived` / `reused` / `unmet` / `inapplicable`, with the answered set held **equal** to the required set — a class with five requirements has five ways to look compliant by omission. The decomposed sentence is stored verbatim and **re-compared against `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`**, so a moved contract fails rather than being followed. A `reused` verdict must name a doctrine **registered in `scripts/check_doctrines.sh`** — the dangling promise `DOCTRINE_ENFORCEMENT.md` §11 names, and the one thing the reused checks cannot assert about themselves. A debt ceiling is **re-derived from its frozen basis** rather than shape-checked | `python3 scripts/live_doc_inventory.py --operations` · `--json` | per-surface verdict tally, the re-derived sub-blocks, per-part debt, and every `unmet` requirement with its operation and owner |
| `scripts/control_operation_declarations.sh` | whether `--operations` can fire, and — the half that matters more — whether it stays **silent** on a near miss. 24 rows: the derived arithmetic, a debt ceiling edited away from its basis **and the basis edited away from its ceiling** (the leg a shape check passes), the measured multiplicand and its named measurement, the shared constants, a minted milestone, an unresolvable `unmet` owner, an unnamed operation, reuse-by-name broken **in the registry and in the driver**, the doctrine anchor, a growth budget on a sealed record, an archive promoted into a mandatory read tier, an unanswered requirement, `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject* twice, three count floors, and two near misses that must stay silent. **Three rows mutate a file that is not the registry** — the doctrine body, the driver and the read contract, the three authorities the mode reads rather than copies — and two of those repair an executable's mode bit by hand (`NEGATIVE-CONTROL-MODE-FIDELITY.1`), the carrier being the doctrine driver itself. Discriminates the exit code (`1` fired · `0` silent · anything else **the check is broken**) and asserts the unmutated tree silent first | `bash scripts/control_operation_declarations.sh` | 24 rows PASS/FAIL + exit status; log under `.cache/scratch/` |
| `scripts/control_authority_declarations.sh` | whether `--authority` can fire, and — the half that matters more — whether it stays **silent** on a near miss. 23 rows: nine drifted declarations (including the declared **index** naming a file the depth was not measured from), the **six grandfathering legs** — count, digest, phantom member, owner, reason, and the subject deleted outright — the flattened **anchor**, `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject* twice, both count floors, and two length-preserving prose edits that must not move a number. **It discriminates the exit code, and that is why it exists rather than 14 `negative_control.sh probe` calls** — that helper decides with `[ "$rc" -ne 0 ] && observed="fires"`, so a **crash** reads as a verdict (§6's conflation, which cost `control_markdown_tables.sh` four unearned PASSes). Here `1` = fired, `0` = silent, anything else = **the check is broken**. It also asserts the unmutated tree is silent **first**, against §7's saturated-instrument trap | `bash scripts/control_authority_declarations.sh` | 23 rows PASS/FAIL + exit status; log under `.cache/scratch/` |
| `scripts/live_doc_inventory.py --update-profile` | what one **ordinary update** to a surface actually costs — the transaction quantum every milestone and every ceiling's headroom is derived from. Net byte delta per commit, in **bytes** (`docs/TASK_TREE.md`'s row contract makes one task tree one line, so its line-delta distribution reports a typical update of 1 line where the real one is ~578 B), from one `git log --raw` pass plus one `cat-file --batch-check` — two subprocesses per surface, not one per commit | `python3 scripts/live_doc_inventory.py --update-profile` · `--json` | per-surface commits / growth-commits / median / p90 / max, plus the surfaces with **no** measured update |
| `scripts/live_doc_inventory.py --debt` | a surface past a declared target with **no owned remediation**, a debt baseline that was quietly **raised**, a bound raised under a debt entry, an **empty** debt declaration, debt pinned against a limit that does not exist, or a shrunk surface whose baseline was left standing — the ratchet running backwards. Owner ids are **resolved** against `docs/tasks/`, never trusted; each record's state is recomputed from its **own pinned baseline**, so a pinned historical fact cannot go stale into a live claim. **Since `.5b` it covers all four limit kinds, on a dimension DERIVED from the kind** — `fixed_aggregate` → `aggregate_axes`, `partitioned`/`operation_bounded` → `per_part`, `authority_governed` → `navigation` — because *"past a milestone"* does not generalize to three classes that mint no milestone, while the doctrine's actual requirement (an **exact measured baseline** against a limit) does. `--prev-registry` points the across-time clauses at a constructed prior instead of `git show HEAD:` — a rung-R1 control with no substitution to mis-apply, and the only way to reach them in the commit that pins a record | `python3 scripts/live_doc_inventory.py --debt` · `--json` · `--prev-registry F` | per-surface dimension, pin state, live state, baseline, actual, drift, ceiling, owner; plus the records where **baseline + one owned allowance does not fit below the ceiling** |
| `scripts/control_debt_declarations.sh` | whether `--debt` can fire across all three dimensions, and — the half that matters more — whether it stays **silent** on a near miss. 20 rows: three rung-R1 constructed priors (a widened baseline, a raised per-part ceiling, a raised **class target**), an unresolvable owner, a state label contradicting its own baseline, a verdict naming an unbreached axis, an omitted clause **and an invented one**, a baseline missing an axis, debt against an `unmet` limit, an empty debt on an `ok` surface, a stale baseline, `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject* twice, the count floor, and five near misses that must stay silent. Discriminates the exit code (`1` fired · `0` silent · anything else **the check is broken**) and asserts the unmutated tree silent first | `bash scripts/control_debt_declarations.sh` | 20 rows PASS/FAIL + exit status; log under `.cache/scratch/` |
| `scripts/task_tree_index_recoverability_probe.py` | content in `docs/TASK_TREE.md`'s index table that exists **only** there — the per-row duplicate proof the containment doctrine's rule 5 requires *before* a row may be removed with a link. Residue is scored cumulatively over three widening corpora (the row's own tree file, every tree file, every tracked file), and it reports an **anatomy** — identifier / numeric / prose — because a percentage is not a verdict. Its unparsed-line floor is scoped to the **table**, not to the section around it (`.10c1`): scoped to the section it reported `.10b`'s own protocol-required note as 15 rows that failed to parse, and a floor that fires on correct input carries no information **Since `-2.27` it parses BOTH row shapes**, and the reason is its own control: the live table is `Tree \| Current frontier` since [`0069`](docs/decisions/0069-a-standard-and-a-view-under-one-cap.md) removed the three cells the generated index already holds at exact parity, but row **M** replays a **pre-seal** five-cell revision through `git show`, so a parser that understood only today's table would floor on that replay and take the control's strongest row with it. The **File target is now DERIVED** (`docs/tasks/<TREE>.md`) when the cell is absent — which is exactly why that cell was removable, and without it the strictest `own_tree` corpus would have silently read 100 % residue. **Its measurement is what licensed the removal**: residue **0.0 %, 20 of 20 rows fully recoverable** from `docs/tasks/` alone — and the caveat it cannot state itself is that it scores **words**, so it is blind to the table's one unique content, the priority **ORDER** | `python3 scripts/task_tree_index_recoverability_probe.py` · `--corpus <layer>` · `--json` | per-corpus residue table, the anatomy, the least-recoverable rows, and every line **inside the table** that failed to parse |
| `scripts/task_collection_seal_probe.py` | **what a member LEAVING `docs/tasks/` would cost — before a byte moves.** Half one is the collection profile every containment leaf needs (members, terminal/open split, aggregate, parts past the registry's own per-part target, read from the registry and never re-typed). Half two is the **departure cost**, and it exists because this collection is not what an archive candidate usually is: a closed tree's file is not rarely-read evidence, it is the **resolution table** for the work-unit id — `MEMORY_ARCHITECTURE.md` §8's join key, and the token `.4b2a` designated as the *only* bound on the `maintained_reference` surfaces — 15 of them since `.16b2` put this very collection in that class. **Four legs, reported separately and never summed** (the doctrine's step 4 forbids forcing disjoint arithmetic onto overlapping products): AUTHORITY (governed-era commit-touch events that stop resolving — the leg `--authority` **fails closed** on since `.20`, so a nonzero count is a red gate in the commit that seals), OWNER (registry owner ids), PATH (dead `docs/tasks/<TREE>.md` pointers), ID (mentions that lose their referent). **Since `.16b1` the AUTHORITY leg reads 0**, because the id domain also lives in `docs/TASK_TREE_INDEX.md`, which is not a member and cannot depart — the repair, not a softened measurement; the generated index is the probe's one named exclusion from the citation legs, since its pointers are *re-derived* by the departure being costed. **Not a gate** — the exit code is instrument health, so a 222-event cost prints at exit 0 while a citation scan matching nothing anywhere exits 1 | `python3 scripts/task_collection_seal_probe.py` · `--seal-set terminal\|open\|all\|none\|<TREE>…` · `--json` | collection profile + the worst parts, then the four legs with an anatomy per leg |
| `scripts/control_task_collection_seal_probe.py` | whether that probe's floors can **fire** and — the half that matters more — whether it stays **silent** on a near miss. 19 rows, **rung R1 throughout**: the carriers are a swept parameter and an in-process rebinding, so `negative_control.sh`'s `exit 9` and `NEGATIVE-CONTROL-MODE-FIDELITY.1`'s mode-only diff **cannot occur**. Five floors neutered one at a time; a usage error discriminated from a floor (`2`, never `1`); and the **partition rows**, which are the strongest leg — `terminal` + `open` must equal `all` on every one of the four legs while `none` is zero with its universe positive, an identity three independent runs have to agree on and an author cannot fake by choosing a convenient number. **Row L4 is the one to copy elsewhere**: it starves the front-door index of the terminal trees' ids and the AUTHORITY cost comes straight back, so the zero that leg now reports is proved to track the artefact rather than to have gone dead. **Its expectation moved 222 → 455 at `.16b2`, and the move is the finding rather than a chore** — reclassifying `docs/tasks/` put its own 481 commit-touch events inside the class, so the universe went 482 events over 14 surfaces to 950 over 15 and the exposure that repair holds at zero **more than doubled** while the zero did not move. A repair's value is a property of the universe it protects, and that universe is not fixed. Discriminates the exit code (`1` fired · `0` silent · anything else **the probe is broken**) and asserts the unmutated tree silent first, against §7's saturated-instrument trap | `python3 scripts/control_task_collection_seal_probe.py` | 19 rows PASS/FAIL + exit status |
| `scripts/collection_bound_operation_probe.py` | **whether the operation a registry record names as a collection's MEMBER BOUND has a subject at all** — the sibling of the two probes above, which cost a member *leaving* and a member *growing*, where this one asks whether a member can leave. Selects the collections **from the registry** (`limits.file_count.status == "unmet"`), never from a list, so a fourth cannot slip past. Selects on `unmet` **or** `inapplicable` — both mean *no operation bounds this member count*, one before the ruling and one after — because selecting `unmet` alone would have dropped a collection out of the universe **in the commit that acted on the measurement**, leaving `0068`'s own falsifier unwatched for the collection it was most about (`-2.4a`'s amendment). **Three legs, never summed** ([`0068`](docs/decisions/0068-an-operation-that-has-never-had-a-subject-is-not-a-bound.md)): **SUBJECT** — members in the retirement state the named operation acts on, read from that state's own declared carrier, with `unrepresentable` a **distinct verdict** from `0` because `docs/evidence/`'s 8 enforced digest fields carry no status at all; **REMOVAL** — members ever deleted or renamed out over **all** history, the operation's *effect* rather than its marker, so it needs no per-collection vocabulary and is the leg that generalises; **PRECONDITION** — `archive_terminal`'s own *"not needed in ordinary reading"* made measurable as inbound references from outside, split by whether the citing file is a **Tier-1 mandatory read** or a **registered doctrine check**, both derived (from `SESSION_BOOTSTRAP.md` and the driver's `DOCTRINES` array) rather than listed. Measured `2026-08-14` over four collections: subject **72 of 91** (`docs/tasks/`) · **0 of 68** · **0 of 92** · **unrepresentable**, **0** removals ever anywhere, **1,078** / **418** / **495** / **15** references. **The `docs/tasks/` row is the one to read**: a genuinely NON-empty retirement class, still rejected on the precondition leg alone — `0060` §(a)'s hand-made ruling re-derived mechanically, and the proof that the SUBJECT leg is not a constant. Members come from `live_doc_inventory._parts` **reused** — a forked selector read `docs/decisions/` at 68 where the registry's own reader says 67, having dropped the `exclude`. **The citation leg is a deliberate UNDER-count**: a stem match catches every link and path mention but misses a bare backticked `` `0046` ``, and the bias argues *against* the conclusion the probe is cited for. **NOT a gate** — the exit code is instrument health, so an unbounded collection prints at exit `0` while a floor trips at `2` | `python3 scripts/collection_bound_operation_probe.py` · `--json` · `--self-test` | the three legs per collection; **15 rung-R1 control rows**. **`S7` is the one to read, not `S1`/`S2`**: it holds two collections with **opposite** subject verdicts in one run, which a leg returning a constant passes neither half of, where the synthetic sweep can only approximate it. `S0` asserts the real repository silent **first** (§7's saturated-instrument trap); `S1`/`S2` are the two halves of one leg (sweep the live value ⇒ every member carrying a state flips; leave it ⇒ none does); `S4` proves a Status-less index row reads **unknown** rather than `accepted`; `S8` holds the widened universe open so executing a ruling can never again shrink the record's own falsifier; and `F1`–`F6` are six floors including §9's *delete the subject* — `F1` **failed rather than passing** when the selector widened, the row catching its own staleness |
| `scripts/task_part_pressure_probe.py` | **what a `docs/tasks/` part is MADE OF, and how soon it reaches its ceiling** — the sibling of the seal probe above, which costs a member *leaving* where this one costs a member *growing*. Four legs since `.16b3a`, never summed. **ROLLOVER:** the verdict each headroom figure earns against the trigger `docs/live-doc-registry.json` declares ([`0062`](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)) — rollover-required below **one** ordinary update, warning below **two**, both read and never typed, and the probe **floors** on a declared threshold below 1 because the rollover is itself a write to the part it seals. Plus the SEAL legs: which parts are `sealed`, where each seal landed, and **whether anything has written to one since** — located with `git log -S` on the declaration rather than taken from the author, though it is 0 *by construction* in the commit that performs a seal, which reads `uncommitted`. **ANATOMY:** bytes per section against the 12 names `docs/TASK_TREE.md` actually requires, with a third class for **accretion** — headings no contract names — and the widest content line attributed **to its section**, which is the half a bare max-line figure drops and the half that caught the registry's own misattribution (`0061` §(d)). **EVIDENCE FLOOR:** the bytes `COMMIT.md` step 2 and `DOCTRINE_ENFORCEMENT.md` §6 protect — a leaf's `Verification:` field and the tree's `## Verification Log` — which is the floor under any per-part target, so a part whose floor already exceeds the target **cannot meet it by any permitted operation**. **HEADROOM:** each part's own measured quantum against the frozen ceiling, in **transactions** rather than bytes. Nothing re-typed: selector, target and ceiling from the registry, section names from the workflow, the quantum from `live_doc_inventory.update_profile` | `python3 scripts/task_part_pressure_probe.py` · `--json` · `--target` / `--ceiling` (rung-R1 sweeps) | three-leg report; `0061` measured **1,185,432 B = 29.6 %** evidence, **14 of 89** parts floored above target, and the largest part at **0.9** transactions |
| `scripts/control_task_part_pressure_probe.py` | whether that probe's floors can **fire** and — the half that matters more — whether it stays **silent** on a near miss. **29** rows since `.16b3a`, **rung R1 throughout** (swept parameters + in-process rebinding, so `negative_control.sh`'s `exit 9` and `NEGATIVE-CONTROL-MODE-FIDELITY.1`'s mode-only diff cannot occur). **Rows M–U9 are the ones to read, not B–H:** the floors only prove the probe *can* fail, while **M–Q are partition identities three independently-computed products must satisfy** (`required + accretion + title == aggregate`; the widest line reproduces against a raw re-scan), **R–T and U1–U3 are sweeps a leg returning a constant cannot pass** (`--target` reaches both endpoints and moves monotonically; `--ceiling` moves *every* part's headroom by exactly the swept delta; `--trigger` reaches 0 and every part with a forward quantum), **U4–U7 break the DECLARATION the rollover leg reads** rather than the probe, and **U8 deletes the subject** — make the seal declaration invisible and the frozen part is rollover-required again, so the reported zero is known to track the artefact instead of having gone dead, while **U9** fabricates the post-seal write that leg reports 0 of. Discriminates the exit code (`1` fired · `0` silent · `2` usage · anything else **the probe is broken**) and asserts the unmutated tree silent first. **Costs ~80 s and the reason is a deliberate trade**: the probe reuses `update_profile` per part rather than forking a faster one-pass walk, so it pays one `git log` per member × ~24 probe runs since `.16b3a` added nine — `feedback_full_factorization` bought with wall-clock, stated rather than discovered | `python3 scripts/control_task_part_pressure_probe.py` | 29 rows PASS/FAIL + exit status |
| `scripts/last_updated_field_recoverability_probe.py` | **whether a one-value metadata field is holding anything the repository could not get elsewhere** — the rule-5 duplicate proof for `docs/tasks/`'s `- Last updated:` field, whose contract asks for a *date* and which carries a completion journal. Five widening corpora, ordered by **where the contract says the content belongs** rather than by convenience: `none` (the rung-R1 endpoint, floored — it must cover nothing), the file's own `## Verification Log` + `## Commit Log`, the rest of the same file, commit bodies matching the tree id, then every tracked file with **the subject excised from each member**, since a surface that covers itself makes the residue 0 by construction. Reports an **anatomy** (identifier / numeric / prose), because a percentage answers *how much* and only the anatomy answers *what would be lost* — `.8a` read 37.1 % and concluded *seal*, `.8a2` bucketed the same residue and reversed it. **Its residue is an UPPER BOUND and the reason is worth knowing before you read one:** `words()` matches `[a-z0-9_]+`, so an identifier like `pinned_magnitudes` tokenizes **whole** and a bare plural inside it never matches — which is exactly how `.16b3b`'s single surviving word turned out to be a tokenization artifact rather than a fact ([`0063`](docs/decisions/0063-a-one-value-field-is-not-a-completion-journal.md)) | `python3 scripts/last_updated_field_recoverability_probe.py` · `--json` · `--corpus <layer>` · `--worst N` | the five-layer residue table, the anatomy of what survives, and the least-recoverable fields with their byte and chain-link counts. **Candidates, not a verdict** — exit `2` means a floor tripped and the numbers mean nothing |
| `scripts/rollover_minimal_cost_probe.py` | **what a seal actually costs in the part it seals, and what open work it would strand** — the two questions a rollover cannot be decided without, printed side by side because either alone is half the verdict. The mandatory write is **derived from the checks, never from the precedent**: `SEAL_TOKEN` is imported from `task_part_pressure_probe.py` and the `- Successor:` prefix is extracted from the pattern `gen_task_index.py` matches with, so renaming either is a **floor failure** rather than a silently cheaper seal. That distinction is the whole point of the instrument — `0062` pinned the cost at **1,735 B** from its own first execution, four later readings inherited it as the operation's size, and the mandatory write is **57 B** because `active` and `sealed` are both six characters (control row **R1**; **R2** sweeps a status word of another length to prove the delta is computed). Narrative is reported **priced and optional**, so a dated `- Sealed:` field is a choice rather than an inheritance. The open-node census uses `frontier_integrity.py`'s parse, so *node* means the same thing in both, and separates leaves from containers — a container needs no successor id, a leaf cannot be completed once its file is closed to writes (`COMMIT.md` step 2) | `python3 scripts/rollover_minimal_cost_probe.py` · `--part TREE` · `--self-test` | per-part bytes / headroom / minimal seal / FITS verdict, the itemized write, and the open leaves a naive seal strands. **7 control rows**, rung R1 throughout: **R4** sweeps the inclusive boundary (cost == headroom fits, one byte less does not) and **R5** reproduces the live 1,735 B vs 374 B reading, so a probe reporting everything as fitting FAILS rather than reassures ([`0064`](docs/decisions/0064-a-rollover-adopts-the-open-work-it-cannot-rewrite.md)) |
| `scripts/km_projection_profile.py` | **what `KNOWLEDGE_MAP.md` is MADE OF, and how much of it is one field copied** — the measurement that has to happen *before* a bound is designed, since a bound is fitted to whatever was measured. **Three legs, never summed: COMPOSITION** (bytes per section, located by the document's own `## ` headings), **DUPLICATION** (for each per-**fact** field the root view repeats: the first copy per fact, every copy after it, and whether the catalog holds a counterpart), and **PER-FACT** (the class's own unit — p90 answer keys × the reviewed content line, both **read** rather than typed). Measured `2026-08-14` **before `-2.5a`**: the question text a question index exists to hold was **10.1 %** of the root view, while `reverify` repeats cost **481,936 B — 44.4 % of the whole file**, with **0** facts lacking a catalog counterpart. **`-2.5a` removed it**: the map went **1,085,719 → 555,072 B (−48.9 %)**, the root view **797,503 → 266,856 B (−66.5 %)**, and facts over the per-fact target **51 of 158 → 0**. The probe is now that repair's **regression guard** as much as the measurement that motivated it. **The duplicate is proved at the GENERATOR, not at the output**, which is the stronger claim rule 5 needs: `gen_knowledge_map.sh` feeds one `awk` variable into both the per-answer `Q` record and the per-fact `F` record, so the copies are identical **by construction** and stay so for cards not yet written — where a byte comparison of today's output establishes only today. **`ROW_FIELDS` is authoritative, not a shadow** (`0033` test 1) and is **floored against the generator's own `Emits:` contract**, so a field emitted and not described is a hard failure rather than a silent omission. **NOT a gate** — the exit code is instrument health, so a surface that is half copy prints at exit `0` | `python3 scripts/km_projection_profile.py` · `--json` · `--self-test` | composition, duplication and per-fact tables; **11 rung-R1 control rows**, `S0` asserting the real repository clean **first**. **THREE ROWS DIED WHEN THE DEFECT THEY DESCRIBED WAS REPAIRED, and rewriting them is the lesson**: a row written against a *defect* expires with it, where a row written against the *invariant* does not. `S2a` now asserts no per-fact field but `date` survives in the root view (the regression guard), `S2b`/`S2c` prove on **constructed** rows that the leg still fires and still reports an orphan — a zero being worthless without them — and `S4` asserts every row matches the declared **grammar**, so a new per-row field fails here rather than being measured as growth. `F3` deletes a field from `ROW_FIELDS` and requires the generator floor to fire; it **failed on its first run**, because the generator's `Emits:` line ends in commentary and a fullmatch silently dropped the very field the floor exists to catch, and it **failed again** after `-2.5a` when its carrier stopped being emitted — so the carrier is now **derived** from the generator rather than named. `S1` is a partition identity: the three sections must reproduce the file byte for byte |
| `scripts/changes_recoverability_probe.py` | the same question for the retired `CHANGES.md`, and the surviving instrument of the measurement that justified deleting it — it reads the content through the archive descriptor's own locator, so it outlives its subject | `python3 scripts/changes_recoverability_probe.py --layers` · `--rev REV` | per-entry residue, the era split, and the cumulative per-layer coverage |
| `scripts/task_tree_digest.py` | **a task file too big to open in one read** — and the reflex to report that as *"this lane cannot be worked on"*. It streams line-by-line, never a whole-file view, and emits the working set a session actually selects from: tree id, status, roadmap lane, the `## Current Frontier` verbatim, and every non-terminal node with **leaf and container discriminated** (only leaves are executable — `docs/TASK_TREE.md` *Current Frontier Rules*). Works identically at 9 KB and 571 KB. Its floor is scoped to the **collection**, not the file: the extractor is broken only if it finds nothing *anywhere*, and a task file that legitimately carries no nodes is **reported by name at exit 0** | `python3 scripts/task_tree_digest.py` · `<TREE>…` · `--detail` · `--open-only` | per-tree digest + the leaf/container split, and a `NOTE:` naming any file with no task-tree node |
| `scripts/gen_task_index.py` | **the collection front door that has to be COMPLETE.** `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires a front door to state what completeness means, and `.10b` left `docs/TASK_TREE.md` naming 18 of 88 members. This generates `docs/TASK_TREE_INDEX.md`: one identity row per member — tree, status, lane, node count, live-or-sealed locator, and since `.16b3a` the **rollover `Continuation` link in both directions** ([`0062`](docs/decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)) — plus the **node-id domain** every commit subject resolves in, emitted in the declaring files' own `- ID: ` syntax so one pattern reads both sides. Identity only: **never** a frontier restatement (`0042`). The member set is the registry's own part selector re-run against `git ls-files`, and it streams per line, so it costs the same on a 9 KB tree and a 571 KB one. `--check` is the whole-file freshness predicate for an author; the gate is two `ENUMERATION-PARITY` pairs | `python3 scripts/gen_task_index.py` · `--check` · `--stdout` · `--json` | the written path with its member and id counts, or a named drift with the first differing lines |
| `scripts/control_task_index.py` | whether that generator's floors fire, whether `--check` can tell fresh from stale from absent, and whether the front-door completeness clause fires on each of the **eight** ways a contract can be false while staying silent on all four real declarations. **26** rows since `.16b3a`, whose `M1` holds every rollover link resolving in BOTH directions and whose `L6` blanks one direction and requires the pair to fire. Mostly rung R1 (in-process rebinding, fabricated arguments); the parity rows are **rung R2 and say so** — that gate is a shell script reading a fixed tracked path, so they edit the real file, and they carry the three obligations that class needs: the mutation is **asserted to have landed**, the restore runs in a `finally`, and the restore is **proved by SHA-256** against the bytes read first | `python3 scripts/control_task_index.py` | 26 rows PASS/FAIL + exit status |
| `scripts/live_doc_inventory.py --census` | a document the read contract obliges a session to read **in full** that cannot be read in one call — the fifth axis, which is a **join** (mandatory-in-full ∧ not-readable) rather than a size threshold, so a 833 KB surface reached by grep stays silent while a 75 KB mandatory one does not. Also reports navigation distance from `README.md`, so a surface no route reaches is visible as such | `python3 scripts/live_doc_inventory.py --census` · `--json` · `--read-limit` / `--truncate-limit` | five-axis table + refused/truncated/unreachable/breach lists |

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
implied 122.9. That is **both** of ANVIL's pairs, so it is a property of the method rather
than a fact about one file — recorded in [`0040`](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md)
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
local commit gate was non-executable until it was repaired by hand. Until that tree lands,
**a control that mutates an executable repairs the mode itself and says why**; and after
any control run, read `git status` for a file whose only change is `100755 → 100644`.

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
the departing sealed row paid for the rest). Raising the number was the one repair not available.

### 11. Claim quality — *"is this published number earned, and can a reader re-run it?"*

`CLAIM_VERIFICATION.md` (owner directive `§17`, `2026-08-15`; adopted at
[`0071`](docs/decisions/0071-a-provenance-tag-is-a-self-tick.md)) defines *"checked"* as
**three dimensionally different questions** — re-derive · falsify · make durable — on the
thesis that *checking a claim twice does not make it twice as verified, because a repeated
pass repeats its own blind spot.* §9 above is the local half of leg 3 (*promote anything
that outlives the slice*); this instrument is the measurement of how far that actually holds.

| Instrument | Pinpoints | Invocation | Output |
|---|---|---|---|
| `scripts/claim_leg_census.py` | **a published claim whose producer no reader can run** — measured over this repository's dominant publishing surface, the `Verification:` field of every node in `docs/tasks/` (**479 published of 546**, `2026-08-15`). **The three legs are measured at DIFFERENT STRENGTHS and the report says so rather than averaging them.** Legs 1 and 2 are **lexical and therefore UPPER BOUNDS** — *"names a runnable producer or a canonical toolchain command"* (**≤ 78.3 %**) and *"names a control"* (**≤ 10.9 %**) — because a field that MENTIONS `scripts/foo.py` matches identically to one that ran it, and the bias runs **toward** the flattering reading, which is the direction that must never be published as a count. **Leg 3 is STRUCTURAL, and that is the whole design.** Its own first question is *"is the producer tracked?"*, which is a fact about the tree, so every producer-shaped token is resolved against `git ls-files` **and** against `git log --diff-filter=A` — four buckets: `tracked` **203** · `retired` **5** (absent at `HEAD`, recoverable with `git show`, and NOT a breach — [`0056`](docs/decisions/0056-citation-pointer-repair-versus-claim-rewrite.md) already rules them legitimate) · `untracked` **4**, the breach proper · `none` **267 — 55.7 %**, naming no producer at all. **THE `retired` BUCKET IS A CORRECTION THIS CENSUS SHIPPED WITH, and it is the transferable half:** a three-bucket first cut reported **9** breaches, five of them citing checks this repository *deliberately* retired (`check_diagnosis_evidence.sh` with `CODE-CHANGE-EVIDENCE`, `markdown_table_continuity_census.py` into `check_markdown_tables.sh`), so publishing 9 would have cried wolf on compliance — caught because the number was hand-checked against the repository's own vocabulary before it was written down. **The lexical form of leg 3 was designed and REFUSED**, in advance rather than after: *"does the field say whether the claim is watched?"* is prose over prose, and [`0055`](docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md) §(c) already measured what that is worth here — a predicate that passes the one case it was built for is measuring nothing. The leg-2 vocabulary's `control_*` half is **derived from `git ls-files`**, so a control added tomorrow enters it without an edit. **NOT a gate**, and that is a ruling with a number behind it (`0071` §(c)): the narrow predicate fires on **0.8 %** and is blind to the **267** where both motivating breaches live, while the wide one cries wolf on 55.7 % of fields correct by the convention in force when they were written | `python3 scripts/claim_leg_census.py` · `--json` · `--worst N` · `--self-test` | the three legs with their strengths, then every never-existing citation by node, every retired one, and the longest `none`-bucket claims. **18 rung-R1 `--self-test` rows** (constructed text + in-process rebinding, so `negative_control.sh`'s `exit 9` cannot occur). **`S3`/`S3b`/`S3c` are the trio to read, not `S1`**: never-existing ⇒ breach, retired-but-recoverable ⇒ **not** a breach, and the **same field** flipping between them when only the *history* is swept — a leg returning a constant passes none of the three. `S0` asserts the real repository clears every floor **first** (§7's saturated-instrument trap); `S2` is §9's *delete the subject*; `S10` holds worst-case-wins on a field citing one live and one ghost producer; and `F1`–`F5` are five floors at **exit 2**, of which `F4` refuses an all-`pending` population as **vacuous** rather than reporting a clean `0/0` |
| `scripts/untracked_producer_census.py` | **an IGNORED file that a published claim cites as its producer** — `CLAIM_VERIFICATION.md` §7 item 3 made re-runnable. Universe **derived**, never listed (`git ls-files --others --ignored --exclude-standard`), so a new ignored directory is in scope the day it appears. Measured `2026-08-15`: **91,939** ignored files, **52** script-shaped, **1** excluded as a tracked-basename collision — correctness rather than tidiness, since a claim citing `foo.py` cites the *tracked* `foo.py` — ⇒ **51** candidates, **7** cited, **4** real. **THE COMPLEMENT OF `claim_leg_census.py`, NOT A SECOND COPY, and `census2.py` is the proof:** that census walks the *claims* and asks what they cite; this one walks the *scratch* and asks what cites it. `census2.py` resolves in neither `git ls-files` nor history, so the first reports it **never-existing**; this one finds it on disk under `target/tmp/`. Neither alone yields the verdict that matters — *cited · absent from git · still recoverable* — which is the difference between a claim that must be re-labelled and one that can still be promoted. **The citation leg is a DECLARED over-count and three of seven hits are false positives, verified rather than assumed:** the `repro.sh` rows are ANVIL's own **product output** (`anvil hunt --out` emits one per finding, documented in `USER_GUIDE.md` and `book/src/agent-mcp.md`), so basename matching read prose about a *feature* as a producer citation. The bias is deliberate — it over-reports, which argues **against** the comfortable reading — and every hit prints its citing file and line. **Candidates, not verdicts.** **NOT a gate** | `python3 scripts/untracked_producer_census.py` · `--json` · `--self-test` | universe, candidates by top-level directory, every cited candidate with where it is cited, and the uncited remainder. **11 rung-R1 `--self-test` rows.** `S3`/`S4` are the pair to read: the ignored twin of a tracked basename is **excluded**, and sweeping the tracked set makes the same file a candidate again — so the exclusion is proved live rather than hardcoded. `S2` is §9's *delete the subject*; five floors at **exit 2**, including *zero published claims*, because a sweep with nothing to have produced means nothing |
| `scripts/published_constant_census.py` | **a constant that is a function of the repository — derived, gated, or carried** (`CLAIM_VERIFICATION.md` §5B / §7 item 2). **THE SCOPE RULING IS THE FIRST DELIVERABLE**, since the sweep is unbounded without one. *Excluded:* dated historical measurements in layer-B and layer-C records — a claim about a **past** tree, which `0038`/`0031` forbid rewriting and which re-deriving would **replace rather than check**. *Excluded:* **policy caps**, and that is a ruling — [`0036`](docs/decisions/0036-readme-landing-page-restoration.md) §(c) and [`0040`](docs/decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md) §(c) both *refuse* to fit a cap to current size, so a cap is deliberately **not** a function of the tree and §5B does not reach it. **Three legs, never summed.** REGISTRY: **464** declared numeric constants — **56** pinned baselines under `transition_debt.baseline` (frozen, ratchet down only) and **408** the `live_doc_inventory.py` modes re-derive and fail on — over a floor of **1,158 strings visited**. GATING PATH: the **15-script execution closure** of `check_doctrines.sh` carries **6** — `GRANDFATHERED_COUNT=72` digest-pinned, which is §5B's own prescribed gate verbatim, plus five policy caps. REACH: **0 of 4** named re-derivers is *executed* by the driver. **That last line is the whole residue: §5B says *derived OR gated*, and this repository satisfies the first disjunct and not the second.** **NOT a gate** | `python3 scripts/published_constant_census.py` · `--json` · `--self-test` | the three legs with their floors, every carried constant with its gate state, and the per-re-deriver reach verdict. **13 rung-R1 rows**; `S4`/`S5` hold *mention vs invocation* in both directions, `S6` covers **both** literal shapes (an env-var default hid three real caps from a first cut), `S7` gives the same constant two verdicts with and without a digest, and **`S1b` nests a constant two levels deep so a walk that never recurses FAILS** — the row the incident below earned |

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
