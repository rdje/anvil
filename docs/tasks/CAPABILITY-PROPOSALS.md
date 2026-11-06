# CAPABILITY-PROPOSALS: proposals that would make ANVIL more powerful, efficient and flexible, each kept alive until adopted or declined

## Metadata

- Tree ID: `CAPABILITY-PROPOSALS`
- Status: `active`
- Roadmap lane: `Capability / proposals`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (owner request 2026-11-06)

## Goal

The owner asked for proposals that make ANVIL more powerful, efficient and flexible, kept alive in a tree until addressed.

Every leaf here is `proposed`, which means captured and **not accepted**. Each states the idea, why it might be worth it, what evidence exists, and the cheapest experiment that would decide it. A search of the records on `2026-11-06` found no earlier tree for the ideas marked *absent*, but a keyword search can miss a differently worded record, so each leaf's first step is to confirm that.

**Three of these press on stated non-goals** (`.11`, `.12`, `.13`). They are captured anyway, flagged for the owner's ruling, and not built without it. Construct breadth (*which SystemVerilog is missing*) is `CAPABILITY-BREADTH-EXPANSION.6`'s question, and robustness defects are `TRUST-HARDENING`'s; this tree holds what is left.

## Non-Goals

- **No proposal becomes work without passing its experiment.**
- **No silent crossing of a non-goal.** The owner rules on those.

## Acceptance Criteria

- Every leaf ends adopted, with a tree of its own, or declined with a measured reason.
- An evidence-backed ranking exists for the owner to read.

## Task Tree

- ID: `CAPABILITY-PROPOSALS`
  Status: `active`
  Goal: `proposals that would make ANVIL more powerful, efficient and flexible, each kept alive until adopted or declined`
  Children: `CAPABILITY-PROPOSALS.1`, `CAPABILITY-PROPOSALS.2`, `CAPABILITY-PROPOSALS.3`, `CAPABILITY-PROPOSALS.4`, `CAPABILITY-PROPOSALS.5`, `CAPABILITY-PROPOSALS.6`, `CAPABILITY-PROPOSALS.7`, `CAPABILITY-PROPOSALS.8`, `CAPABILITY-PROPOSALS.9`, `CAPABILITY-PROPOSALS.10`, `CAPABILITY-PROPOSALS.11`, `CAPABILITY-PROPOSALS.12`, `CAPABILITY-PROPOSALS.13`, `CAPABILITY-PROPOSALS.14`, `CAPABILITY-PROPOSALS.15`, `CAPABILITY-PROPOSALS.16`

- ID: `CAPABILITY-PROPOSALS.1`
  Status: `proposed`
  Goal: `Metamorphic pairs: render one design through different surfaces and require the tool to agree with itself.`
  Acceptance: `POWER. ANVIL already renders the same logic many ways: assign versus always_comb, case versus if, function versus inline, generate versus flat. Emit one IR through two renderings and any difference a single tool reports between them is a wrong-code bug, found with no simulator of ours and no second tool. Absent from the records. This is the hardware form of equivalence modulo inputs. EXPERIMENT: pair 100 seeds by hand and compare with Yosys sat and simulation. It needs renderings that do not shift the RNG, so .2 helps.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.2`
  Status: `proposed`
  Goal: `Keyed RNG streams, so a change to one decision stops moving every other.`
  Acceptance: `EFFICIENCY AND TRUST. The generator has one stream (src/gen/mod.rs: ChaCha8Rng::seed_from_u64(cfg.seed)), and the records already say every src change shifts it, a knob-off bisect is invalid for that reason, and a failing seed stops reproducing when other work lands. Deriving a stream per module and decision site would make knob bisection meaningful, make reduction stronger, and shrink default-output churn. Absent from the records. COST: one rebaseline of every snapshot and seed-quoted example. EXPERIMENT: prototype on a branch and measure bytes moved by a no-op change and by a knob-off.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.3`
  Status: `proposed`
  Goal: `Measure which tool code a corpus reaches, and steer toward what it misses.`
  Acceptance: `POWER. Build Verilator and Yosys with coverage instrumentation under this volume, run the corpus, and read which tool code each knob adds. That gives CAPABILITY-BREADTH-EXPANSION.6 a measured answer to what a construct is worth instead of an argument. Absent from the records. EXPERIMENT: one tool, 11 profiles, coverage per profile. The tools are read as black boxes and nothing outside this repository is modified.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.4`
  Status: `proposed`
  Goal: `Treat pathological tool cost as a finding, and reduce on it.`
  Acceptance: `POWER. A 58-line ANVIL module takes ABC default script past 300 s, finishing at 494.95 s to shave 13977 ANDs to 13956, and 7 lines reproduce a stall (YOSYS-ABC-COMPAT.2). That is a tool bug class hunts do not look for on purpose. Add time and memory verdicts against a size-scaled baseline, a reducer oracle that can express too slow, and a finding class for it. EXPERIMENT: run the corpus under per-tool time limits and report outliers against size.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.5`
  Status: `proposed`
  Goal: `A corpus and campaign store: re-run yesterday on today tools.`
  Acceptance: `POWER AND TRUST. Keep campaign results with tool versions and findings grouped by normalised signature, and make campaigns resumable. Re-running a saved corpus when a tool moves would have found the abc -fast break the day it happened rather than 62 days later. Absent from the records. EXPERIMENT: a minimal store over hunt output, then one replay across two tool versions.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.6`
  Status: `proposed`
  Goal: `Upstream-ready bug bundles.`
  Acceptance: `EFFICIENCY. Reduced testcase, exact command, tool version, expected and actual, ready to file. Several trees mention parts of this, so read what anvil hunt already writes and name only the gap. Filing stays the owner decision.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.7`
  Status: `proposed`
  Goal: `More targets: place-and-route, FPGA flows and user-declared tools.`
  Acceptance: `FLEXIBILITY. No record mentions OpenROAD, nextpnr, Vivado or Quartus. DOWNSTREAM-ADAPTER-EXPANSION owns adapters, so read it first. A config-declared adapter would let a user with a licensed tool use ANVIL without a code change, but it interacts with the allowlist and MCP-COMPLETENESS.1, so a design must keep arbitrary command execution off the MCP surface.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.8`
  Status: `proposed`
  Goal: `Other output languages from the same IR.`
  Acceptance: `FLEXIBILITY. The IR is close to language-neutral. VHDL, or a FIRRTL or CIRCT input, would reach tools SystemVerilog cannot, and cross-language equivalence is a new oracle. High cost and every emitter guarantee needs re-proving. Absent from the records. EXPERIMENT: a paper estimate from the size of src/emit, before any code.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.9`
  Status: `proposed`
  Goal: `A stable library API and language bindings.`
  Acceptance: `FLEXIBILITY. Establish what Rust API is public and what it promises. Evaluate a Python binding for notebooks and CI scripts. The first question is what users actually call; MCP may already cover it.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.10`
  Status: `proposed`
  Goal: `Ask for properties, get a config.`
  Acceptance: `EFFICIENCY AND FLEXIBILITY. Today a user or agent sets some of 96 knobs and reads back metrics. Accept a target such as depth, fan-out, gate mix or motif counts, and search for a config that reaches it, reporting what it achieved. It builds on the coverage steering that exists, so read COVERAGE-STEERED-GENERATION first. It suits agents especially.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.11`
  Status: `proposed`
  Goal: `NON-GOAL: self-checking testbenches driven by the IR evaluator.`
  Acceptance: `POWER. With a stimulus and predicted outputs, one simulator can be checked alone, catching wrong-code bugs that differential runs miss when simulators share them. CONFLICTS with book/src/non-goals.md: no testbenches, no bundled oracle, on the argument that an interpreter adds a second correctness question. Note modules_sequentially_equivalent is already a bounded evaluator. Needs an owner ruling, and TRUST-HARDENING.2 should settle what that chapter means first.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.12`
  Status: `proposed`
  Goal: `NON-GOAL: assertions, to stress formal tools.`
  Acceptance: `POWER. Properties that hold by construction would turn formal engines into a new target. CONFLICTS with no assertions. Needs an owner ruling.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.13`
  Status: `proposed`
  Goal: `NON-GOAL: realistic-shape stress such as buses, pipelines and arbiters.`
  Acceptance: `POWER. Optimizers are tuned to common shapes, and bugs may live there. CONFLICTS with no attempt at realistic designs, though the microdesign lane may already sit near this, so read it first. Needs an owner ruling.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.14`
  Status: `proposed`
  Goal: `A visual surface: an MCP App or editor view of a design.`
  Acceptance: `FLEXIBILITY. Claude documents MCP Apps that render interactive UI. Cone, reach and provenance results from analyze are graphs and would read better drawn. No record mentions any UI. Worth doing only after AGENT-APP-INTEGRATION.1 proves people use the integration.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.15`
  Status: `proposed`
  Goal: `Generation throughput and parallel campaigns.`
  Acceptance: `EFFICIENCY. Benchmark modules per second by size and profile, then ask whether a parallel count and parallel hunts pay off on a shared host. Measure first; the search hits for throughput were incidental.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.16`
  Status: `proposed`
  Goal: `Compose motifs inside one module, so a tool sees a memory or FSM next to real logic.`
  Acceptance: `POWER. src/gen/module.rs returns early into separate lanes for parameterized, memory and FSM modules, and the source says they are mutually exclusive. An inventory scan of 680 modules finds memory with flops 0, memory with case 0, memory with FSM 0, parameter with flops 0, parameter with case 0, and a memory module of 470 bytes that holds nothing else. So no tool has seen these constructs interact, and interaction is where optimizers tend to break. It is a large change that must stay valid by construction. EXPERIMENT: let a memory read and FSM output feed a cone as a terminal and a cone drive their inputs, on a branch, and measure downstream verdicts and bytes moved. Default stays byte-identical behind a knob.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `CAPABILITY-PROPOSALS.1` | `proposed` | Finds wrong-code bugs with no oracle of ours. |
| 2 | `CAPABILITY-PROPOSALS.2` | `proposed` | Would make knob-off bisection valid, which the records say it is not today. |
| 3 | `CAPABILITY-PROPOSALS.3` | `proposed` | Turns *worth adding* into a measurement. |
| 4 | `CAPABILITY-PROPOSALS.4` | `proposed` | Evidence from today: a real stall found by accident. |
| 5 | `CAPABILITY-PROPOSALS.5` | `proposed` | Regression across tool versions, which nothing does today. |
| 6 | `CAPABILITY-PROPOSALS.6` | `proposed` | Partly exists, so the gap needs naming. |
| 7 | `CAPABILITY-PROPOSALS.7` | `proposed` | Widens who ANVIL can stress. |
| 8 | `CAPABILITY-PROPOSALS.8` | `proposed` | Large, and captured so it is not lost. |
| 9 | `CAPABILITY-PROPOSALS.9` | `proposed` | Reach beyond agents and the CLI. |
| 10 | `CAPABILITY-PROPOSALS.10` | `proposed` | The natural interface for an agent. |
| 11 | `CAPABILITY-PROPOSALS.11` | `proposed` | **Needs an owner ruling.** |
| 12 | `CAPABILITY-PROPOSALS.12` | `proposed` | **Needs an owner ruling.** |
| 13 | `CAPABILITY-PROPOSALS.13` | `proposed` | **Needs an owner ruling.** |
| 14 | `CAPABILITY-PROPOSALS.14` | `proposed` | Later, and conditional on real use. |
| 15 | `CAPABILITY-PROPOSALS.15` | `proposed` | More findings per hour, if it pays. |
| 16 | `CAPABILITY-PROPOSALS.16` | `proposed` | No tool has seen a memory next to real logic from ANVIL. |

## Decisions

- `2026-11-06`: **`proposed` until its experiment says otherwise.** A proposal's appeal is not evidence.
- `2026-11-06`: **Non-goal conflicts are surfaced, not resolved here.**

## Open Questions

- The owner's rulings on `.11`, `.12` and `.13`.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |

## Changelog

- `2026-11-06`: Created from the owner's request. The state-of-the-art survey adds evidence as it arrives.
