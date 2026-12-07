# CAPABILITY-PROPOSALS: proposals that would make ANVIL more powerful, efficient and flexible, each kept alive until adopted or declined

## Metadata

- Tree ID: `CAPABILITY-PROPOSALS`
- Status: `active`
- Roadmap lane: `Capability / proposals`
- Created: `2026-11-06`
- Last updated: `2026-12-07`
- Owner: repo-local workflow (owner request 2026-11-06)

## Goal

The owner asked for proposals that make ANVIL more powerful, efficient and flexible, kept alive in a tree until addressed.

Open ideas use `proposed`. Each states the idea, the evidence available, and
the smallest experiment that can decide it. Completed experiments record
their outcome and the implementation owner for adopted work. A search of
the records on `2026-11-06` found no earlier tree for the ideas marked
*absent*. Their first step is to confirm that search result.

**Six of these press on stated non-goals** (`.11`, `.12`, `.13`, `.24`, `.25`, `.26`). They are captured anyway, flagged for the owner's ruling, and not built without it. Construct breadth (*which SystemVerilog is missing*) is `CAPABILITY-BREADTH-EXPANSION.6`'s question, and robustness defects are `TRUST-HARDENING`'s; this tree holds what is left.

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
  Children: `CAPABILITY-PROPOSALS.1`, `CAPABILITY-PROPOSALS.2`, `CAPABILITY-PROPOSALS.3`, `CAPABILITY-PROPOSALS.4`, `CAPABILITY-PROPOSALS.5`, `CAPABILITY-PROPOSALS.6`, `CAPABILITY-PROPOSALS.7`, `CAPABILITY-PROPOSALS.8`, `CAPABILITY-PROPOSALS.9`, `CAPABILITY-PROPOSALS.10`, `CAPABILITY-PROPOSALS.11`, `CAPABILITY-PROPOSALS.12`, `CAPABILITY-PROPOSALS.13`, `CAPABILITY-PROPOSALS.14`, `CAPABILITY-PROPOSALS.15`, `CAPABILITY-PROPOSALS.16`, `CAPABILITY-PROPOSALS.17`, `CAPABILITY-PROPOSALS.18`, `CAPABILITY-PROPOSALS.19`, `CAPABILITY-PROPOSALS.20`, `CAPABILITY-PROPOSALS.21`, `CAPABILITY-PROPOSALS.22`, `CAPABILITY-PROPOSALS.23`, `CAPABILITY-PROPOSALS.24`, `CAPABILITY-PROPOSALS.25`, `CAPABILITY-PROPOSALS.26`, `CAPABILITY-PROPOSALS.27`, `CAPABILITY-PROPOSALS.28`, `CAPABILITY-PROPOSALS.29`, `CAPABILITY-PROPOSALS.30`, `CAPABILITY-PROPOSALS.31`

- ID: `CAPABILITY-PROPOSALS.1`
  Status: `done`
  Goal: `Metamorphic pairs: render one design through different surfaces and require the tool to agree with itself.`
  Acceptance: `POWER. ANVIL already renders the same logic many ways: assign versus always_comb, case versus if, function versus inline, generate versus flat. Emit one IR through two renderings and any difference a single tool reports between them is a wrong-code bug, found with no simulator of ours and no second tool. Absent from the records. This is the hardware form of equivalence modulo inputs. [ADDED 2026-11-06: a first data point, from TRUST-HARDENING.31. One seed emitted at 2017 and at 2023 differs only in how slices are written, and on Verilator 16 of 16 seeds, 15 with the overlay, gave equal traces over 64 samples, with a planted mismatch caught. It cost one small scratch program.] EXPERIMENT: pair 100 seeds by hand and compare with Yosys sat and simulation. It needs renderings that do not shift the RNG, so .2 helps. [CORRECTED 2026-11-06, ADDITIVELY (0056): the label is wrong. These pairs are equal on all inputs, which makes this metamorphic testing, as in VeriEQ (33 new bugs, all confirmed, 27 fixed, read from its abstract only); EMI proper is .23. And it need not wait for .2: the survey found flop declarations unchanged in all 262 differing sequential pairs. MEASURED, NOT A BUG HUNT: 438 pairs across 9 surfaces gave 429 proved, 9 timeouts (all one seed), 0 counterexamples, each knob alone at 1.0 on small modules; my own re-run proved 3 of 3 with mux_if_emit_prob. Not yet tried in simulation, which is the half that sees Verilator and Icarus.]`
  Verification: `2026-12-06. Accepted sized hexadecimal and binary constants as the first equivalent spelling pair. Generate standalone combinational DUTs with flop_prob 0, exactly two requested two-bit inputs, one or two two-bit outputs, max_depth 3, constant_prob 0.6, comb_mux_prob 1, comb_mux_encoding_prob 1 and two mux arms. Scan seeds 0 through 360 in order and take the 100 DUTs containing sized hex literals. Convert each sized hex literal to the same width and value in binary. Both instances read the same four-bit stimulus and case inequality compares every corresponding output. Yosys read_verilog -sv, prep -top compare -flatten and sat -verify -prove mismatch 0 proved all binary inputs. Icarus matched all 256 shared four-state stimulus vectors for each of the 100 pairs, totaling 25,600 comparisons. The 100 DUTs contain 345 converted literals and 261 seeds produced no converted literals. Invert the observed output of the first paired variant to reproduce a real mismatch in both tools. The experiment covers the literal spelling on these combinational DUTs. CAPABILITY-BREADTH-EXPANSION.7l.1 owns the native choice and its published replay.`
  Commit: `CAPABILITY-PROPOSALS.1 — prove the sized literal spelling pair`

- ID: `CAPABILITY-PROPOSALS.2`
  Status: `proposed`
  Goal: `Keyed RNG streams, so a change to one decision stops moving every other.`
  Acceptance: `EFFICIENCY AND TRUST. The generator has one stream (src/gen/mod.rs: ChaCha8Rng::seed_from_u64(cfg.seed)), and the records already say every src change shifts it, a knob-off bisect is invalid for that reason, and a failing seed stops reproducing when other work lands. Deriving a stream per module and decision site would make knob bisection meaningful, make reduction stronger, and shrink default-output churn. Absent from the records. COST: one rebaseline of every snapshot and seed-quoted example. EXPERIMENT: prototype on a branch and measure bytes moved by a no-op change and by a knob-off.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.3`
  Status: `proposed`
  Goal: `Measure which tool code a corpus reaches, and steer toward what it misses.`
  Acceptance: `POWER. Build Verilator and Yosys with coverage instrumentation under this volume, run the corpus, and read which tool code each knob adds. That gives CAPABILITY-BREADTH-EXPANSION.6 a measured answer to what a construct is worth instead of an argument. Absent from the records. EXPERIMENT: one tool, 11 profiles, coverage per profile. The tools are read as black boxes and nothing outside this repository is modified. [ADDED 2026-11-06: I ranked this among the strongest when proposing it, and the evidence for closing the loop does not support that. In GrayC's own ablation, guidance moved coverage under 1 percent and bugs 6 versus 4; the large gain came from program validity, which ANVIL has by construction. AFL on Yosys found no crash in 144 CPU-hours. It stays worth doing as a measurement to rank constructs, and not as a feedback loop.]`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.4`
  Status: `proposed`
  Goal: `Treat pathological tool cost as a finding, and reduce on it.`
  Acceptance: `POWER. A 58-line ANVIL module takes ABC default script past 300 s, finishing at 494.95 s to shave 13977 ANDs to 13956, and 7 lines reproduce a stall (YOSYS-ABC-COMPAT.2). That is a tool bug class hunts do not look for on purpose, and published work reports it: VeriEQ 4 hangs, TransFuzz 2 performance bugs. Add time and memory verdicts against a size-scaled baseline, a reducer oracle that can express too slow, and a finding class for it. EXPERIMENT: run the corpus under per-tool time limits and report outliers against size.`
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
  Status: `done`
  Goal: `Ask for properties, get a config.`
  Acceptance: `EFFICIENCY AND FLEXIBILITY. Today a user or agent sets some of 96 knobs and reads back metrics. Accept a target such as depth, fan-out, gate mix or motif counts, and search for a config that reaches it, reporting what it achieved. It builds on the coverage steering that exists, so read COVERAGE-STEERED-GENERATION first. It suits agents especially.`
  Verification: `2026-12-07. Measured CLI introspection at a shared soft node budget of 128, seeds 0 through 23 in two groups of 12. The default and four named presets yielded no matches for the requested compact combinational leaf, async memory with three XORs, Mealy FSM with two XORs, or compact leaf with a shared XOR. The deep-hierarchy preset reached the requested depth range of two through three in 24/24. Single deterministic config drafts reached both requested stateful shapes in 24/24. The compact and shared-XOR drafts reached their full measured criteria in 10/24 and 2/24 respectively. On seeds 24 through 47, exact two four-bit outputs with zero flops held in 24/24 for depth bounds two and three, while the compact gate and depth range held in 11/24 and 8/24. Asking for both stateful motifs in one leaf retained only memory, following the builder's precedence, in 24/24. Replayed one effective config per draft per cohort and compared request IDs and introspection. Adopt deterministic config drafting with a measured preview and explicit unmet structural goals under KNOB-ERGONOMICS-AND-PRESETS.8. The outer preview reports the artifact and its measurements for every draft. KNOB-ERGONOMICS-AND-PRESETS.7 owns a prerequisite catalog completeness repair.`
  Commit: `CAPABILITY-PROPOSALS.10 — measure structural target drafts`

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
  Status: `done`
  Goal: `Compose motifs inside one module, so a tool sees a memory or FSM next to real logic.`
  Acceptance: `POWER. src/gen/module.rs returns early into separate lanes for parameterized, memory and FSM modules, and the source says they are mutually exclusive. An inventory scan of 680 modules finds memory with flops 0, memory with case 0, memory with FSM 0, parameter with flops 0, parameter with case 0, and a memory module of 470 bytes that holds nothing else. So no tool has seen these constructs interact, and interaction is where optimizers tend to break. It is a large change that must stay valid by construction. EXPERIMENT: let a memory read and FSM output feed a cone as a terminal and a cone drive their inputs, on a branch, and measure downstream verdicts and bytes moved. Default stays byte-identical behind a knob.`
  Verification: `2026-12-06. Accepted focused memory and FSM composition under CAPABILITY-BREADTH-EXPANSION.14. On 7ae8905b, use --introspect on standalone seeds 0 through 15 for each of legacy, async-read, byte-write, true-dual-port, Moore, Mealy and default. All 96 forced stateful DUTs contained their chosen motif, with zero ordinary gates, flops or additional case muxes. All 16 default DUTs contained ordinary gates. A repository-local Rust experiment at seeds 0, 1, 7 and 15 for each stateful profile used Generator::generate_module, Module::intern_gate, validate and compact_node_ids. Mix an independent same-width input into each memory write data path or FSM selector and into each motif result with XOR. Also mix the async read address. No gate was removed by compaction. Compare against the uncomposed module connected through the equivalent XOR expressions at its boundary, with 80 Icarus cycles and observations before and after each edge. All 24 DUTs matched at 3,840 sample points. Omitting the output mask caused a mismatch in one control per profile. All 24 passed Verilator lint and Yosys synth with and without ABC, followed by check -assert. Two through four retained gates added 192 through 404 bytes per file. The native knob, dependency contracts and CLI/MCP parity remain implementation work.`
  Commit: `CAPABILITY-PROPOSALS.16 — prove stateful motif composition`

- ID: `CAPABILITY-PROPOSALS.17`
  Status: `proposed`
  Goal: `Compare one tool with itself under different settings.`
  Acceptance: `POWER, CHEAP. verilator -O0 against -O3, and -fno-<optimization>, flags confirmed in verilator --help on 5.050. Both sides are 2-state, so X masking disappears, and it needs no generator work. Evidence: different optimization levels was the most efficient technique and the most effective at optimization bugs in the one head-to-head found, on C only; DeLoSo reports 19 faults, 15 fixed on Vivado and Yosys from configuration diversity, read from its abstract only. ANVIL today compares verdicts across Yosys modes and has one Verilator argv. EXPERIMENT: a column over the existing corpus.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.18`
  Status: `proposed`
  Goal: `Make differential simulation deep enough to see state.`
  Acceptance: `POWER. DIFF_SIM_VECTORS is 8 in src/hunt/mod.rs, 3 of them fixed edge cases, so a sequential module is observed for 8 clocks after reset. TransFuzz measured throughput peaks at 38 to 2420 stimuli per circuit. Make the count a knob and measure mismatch yield against it rather than importing a number. Add CXXRTL as a third simulator, which accounts for 8 of TransFuzz 31 bugs and which the local Yosys can write, and post-synthesis simulation. No record found shows diff-sim run at campaign scale.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.19`
  Status: `proposed`
  Goal: `A reducer that shrinks the RTL, not just the knobs.`
  Acceptance: `EFFICIENCY. downstream minimize holds the seed and shrinks knobs by coordinate descent, and each knob change shifts the RNG, so a candidate is a different design. Published reducers work on the design: Verismith AST reducer median 11 lines against C-Reduce 61 on mis-synthesis, and FuzNet starts from the failing output fan-in cone, which fits this IR closely. Options: keep only the disagreeing output cone in the IR, run the existing compaction, re-validate; and bundle sv-bugpoint, which is slang-based. A reduced artifact is not reproducible from seed and knobs, so ship it as derived evidence with provenance and re-check it with slang and Verilator. Needed before upstream reports read well.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.20`
  Status: `proposed`
  Goal: `Group findings, so a campaign reports bugs rather than failures.`
  Acceptance: `EFFICIENCY. HuntReport is per seed and a finding is labelled only reject or warning. Verismith saw 7224 failing cases on one Yosys commit that were 4 distinct bugs, and FuzNet analysed 1730 failures to find 2 functional bugs. Group by tool, verdict and normalized first error line as a floor, and keep a known-bug suppression list. Note stack-hash dedup can also drop real bugs (Klees et al.), so state what grouping can hide. Depends on TRUST-HARDENING.21 for crash and timeout classes.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.21`
  Status: `proposed`
  Goal: `Run a campaign at the scale that finds bugs, and say what it could have detected.`
  Acceptance: `POWER AND TRUST. The largest on record here is 960 artifacts, about 1.3 hours, acceptance only, which can easily miss a class rarer than about 0.31 percent per artifact (rule of three). Verismith used 18000 CPU-hours and TransFuzz about 9216 process-hours. A search of the records finds no confirmed upstream bug from ANVIL. That is the strongest evidence gap in this project and should be said plainly. Sequence after TRUST-HARDENING.8 and .21, and .17, .18 and .20, within the shared host limit: this may need a dedicated machine, which is the owner decision. State power, bank results, and report what was found including nothing.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.22`
  Status: `done`
  Goal: `Operator breadth with by-construction guards: signed, divide, modulo, power, arithmetic shift.`
  Acceptance: `POWER. GateOp has none of them and 200 default modules contain 0 signed, /, %, ** or >>>. By title, at least 5 of TransFuzz 31 bugs involve an operator ANVIL never emits. Csmith precedent: guard undefined cases by construction, since a division by zero yields X and masks bugs. Costs: Verismith removed division and modulo for most testing because of solver cost, so this pushes against TRUST-HARDENING.8; and / % ** need checking against the synthesizable-only rule per tool. Feeds CAPABILITY-BREADTH-EXPANSION.6, whose rows include them; this leaf holds the IR-level design and evidence.`
  Verification: `2026-12-07. The dated inventory predates CAPABILITY-BREADTH-EXPANSION.7b and .7c. Follow 5acc25f7, 60f589a5 and 045a2303 for signed IR and generation, and ea8fe7dd, d0667927 and 96524f0b for guarded division, remainder and bounded powers. At 0b9e24fd rerun --signed-operators-gate and --guarded-arithmetic-gate, each with --base-seed 42 --yosys-mode both --iverilog-compile. Each gate emits six modules and passes Verilator, both Yosys modes and Icarus with zero warnings and gaps. All eight signed operations and all four guarded operations survive per strategy. Raw RTL includes both arithmetic shifts, the guarded / and % operators, and elaboration-time **. Guarded counts reproduce 47, 44 and 62. Signed counts move from historical 144, 132 and 165 to 142, 129 and 165 with the same prior config fields. Disable only the activity fallback added at be5387bc in an isolated copy of 0b9e24fd. It reproduces all six historical RTL files exactly and restores the old totals. Yosys SAT confirms that the replaced historical roots do vary at i_0 = 120 in Sequential and i_2 = 180 in Shuffled, compared with zero. The bounded repair samples missed those values and the direct-input fallback dropped five signed nodes during compaction. Both Interleaved files and two other signed files match the historical bytes. The live book now reports the current gate totals and explains the sampled repair. Generator code is unchanged by this record.`
  Commit: `CAPABILITY-PROPOSALS.22 — verify shipped arithmetic breadth`

- ID: `CAPABILITY-PROPOSALS.23`
  Status: `proposed`
  Goal: `Equivalence modulo inputs proper: input-guarded variants.`
  Acceptance: `POWER. EMI found 147 confirmed bugs in GCC and LLVM in 11 months, but was the least efficient of three in the only head-to-head found. In the IR, a guard driven by a free input cannot be pruned by synthesis, which avoids simulation profiling. Friction: ANVIL removes logic nothing reads, though a guard input counts as a read. Sequence after .1, which has a stronger oracle.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.24`
  Status: `proposed`
  Goal: `NON-GOAL: a separate lane of deliberately invalid inputs.`
  Acceptance: `POWER. ChiGen finds parser crashes and error-path bugs that maintainers acknowledged. CONFLICTS with README principle 2 and validity by construction, so it could only ever be a separate lane. A caution from the survey: Clang-Proto-Fuzzer was abandoned because developers were reluctant to fix what it found. Needs an owner ruling.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.25`
  Status: `proposed`
  Goal: `NON-GOAL: injecting real code into generated designs.`
  Acceptance: `POWER. Creal has the strongest number in this group, 132 reported, 121 confirmed unknown, 101 fixed in nine months, mostly miscompilations, but on C. CONFLICTS with no realistic designs and raises licensing questions on what is injected. Needs an owner ruling.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.26`
  Status: `proposed`
  Goal: `NON-GOAL: LLM-assisted generation.`
  Acceptance: `The weakest evidence in the survey: GI-RTL-Fuzz has no maintainer status, one run and a metric of its own. CONFLICTS with byte reproducibility and validity by construction. Captured so it is not lost; I do not recommend it.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.27`
  Status: `proposed`
  Goal: `Run the tools under sanitizers.`
  Acceptance: `POWER. A sanitized build can turn silent memory errors into crashes: ChiGen moved Verilator crashes from 47 to 52. A CAUTION with teeth: under ASan every ChiGen population, including human-written designs, shows 712 to 754 Yosys crashes, which suggests noise a generator should not claim. So baseline against human-written designs before counting anything. Build under this volume and treat the tools as black boxes. After TRUST-HARDENING.21.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.28`
  Status: `proposed`
  Goal: `Tune module size per oracle.`
  Acceptance: `EFFICIENCY. Default modules are a median 2636 lines over 40 seeds. Verismith found about 700 lines best overall, with shorter finding mis-synthesis and longer finding crashes, and equivalence checking times out on default-size modules. Line counts do not compare across generators, so measure yield and cost per oracle here. Interacts with .15.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.29`
  Status: `proposed`
  Goal: `Keep the construct probes as a recurring tool-bug check.`
  Acceptance: `POWER, AND CHEAP. A one-file probe per construct, run once, found three real tool bugs in legal code, including constructs ANVIL must decline for its own output because one tool refuses them. A DUT must suit every tool, and a probe corpus need not. So re-run scripts/construct_probes.py when a tool moves, compare to the last result, and report any new internal error or changed verdict, with TRUST-HARDENING.5 as the trigger. EXPERIMENT: grow the corpus with combinations of the constructs that found bugs, such as loop control inside always_comb, and see whether more appear.`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.30`
  Status: `proposed`
  Goal: `Triage a cross-simulator mismatch automatically.`
  Acceptance: `TRUST AND EFFICIENCY, FROM DOING IT BY HAND ON TRUST-HARDENING.28. A mismatch carries an excerpt and nothing else: no simulator versions, no attribution, no smaller design, since minimize's oracle only knows rejects. By hand, 36 Verilator flag builds at about 2 s each named the optimizer pass, and a two-line design then matched an upstream changelog entry, which ended the question. PROPOSAL: record both simulators' versions in DiffSimReport; on a mismatch, re-run with -O0, and when that agrees with the other simulator call it a candidate optimizer bug and bisect the flags; shrink with the diff-sim comparison as the oracle, alongside .23's reducer. WATCH: --trace changes the answer, so never dump to diagnose without re-checking the mismatch survives. EXPERIMENT: dedup-identity seeds 2 and 4 on Verilator 5.050 must name the DFG peephole pass, and a mismatch planted in the testbench must not name any optimizer. [ADDED 2026-11-07, from TRUST-HARDENING.39: this can go further than the pass, and name the pattern. verilator --stats lists the patterns that fired, and -fno-dfg-peephole-<pattern> turns one off, at about 3 s a build, so a bisect names it. And a known one is one rebuild: -fno-dfg-peephole-replace-shiftl-shiftl and -replace-shiftr-shiftr clear both real designs. CARE: two of those flags break the build on their own, so a failed build must read as no answer, and marking nets public_flat bisects to the site without dumping.]`
  Verification: `pending`
  Commit: `pending`

- ID: `CAPABILITY-PROPOSALS.31`
  Status: `proposed`
  Goal: `Report how much of a design moves in every campaign, and steer generation on it.`
  Acceptance: `TRUST AND POWER, FROM TRUST-HARDENING.35. A net that never moves cannot reveal a wrong value, and 27.9 % to 85.2 % of nets never move, depending on profile. No campaign reports this, so hunt reads the same whether it exercised logic or constants. PROPOSAL: put never-moved and provably-constant shares in the hunt report behind a flag, since it needs a simulation and a synthesis per seed, and let a knob or a seed filter prefer designs that move more, alongside the knob-to-coverage steering already delivered. WATCH: a share is easy to game, since many small toggling nets beat one large useful cone, so measure findings per design against activity before steering on it. EXPERIMENT: over a known bug such as the Verilator shift in TRUST-HARDENING.28, does activity predict finding it, on 200 seeds of default. [ADDED 2026-11-07, from TRUST-HARDENING.38: this has a use inside generation too. 8 of 393 top outputs stay constant through correlations that per-bit reasoning cannot see, and 33 of 393 never move. A cheap word-parallel simulation of an output root over a few hundred vectors would see them, and a repair needs no proof, since a false positive only swaps a root that did not move anyway. tests in src/ir/compact.rs hold a simulator of a whole hierarchy that could be promoted. Measure its cost on the largest profile, which is what decides this.] [ADDED 2026-11-07, from TRUST-HARDENING.41: refusing a constant selector took all-live from 84.4 % to 61.2 % without any steering, so a large part of this was a knob and not a need to steer. What is left: 77 % of still nets inherit it, and the largest place it starts is a case or casez that reads something moving and still holds one value, 7,702 of 15,256 over 4 seeds. Nets per input bit is not a useful steering signal, since it correlates at 0.71 and raising input bits does not help.]`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `CAPABILITY-PROPOSALS.1` | `done` | The sized hexadecimal and binary pair passed synthesis and four-state simulation. |
| 2 | `CAPABILITY-PROPOSALS.29` | `proposed` | **It already found three real tool bugs**, in minutes. |
| 3 | `CAPABILITY-PROPOSALS.30` | `proposed` | **Naming the culprit took 36 cheap builds by hand**, and a machine can do that. |
| 4 | `CAPABILITY-PROPOSALS.31` | `proposed` | Nothing says whether a campaign exercised logic or constants. |
| 5 | `CAPABILITY-PROPOSALS.17` | `proposed` | Well evidenced, cheap and independent. |
| 6 | `CAPABILITY-PROPOSALS.18` | `proposed` | Eight clocks cannot reach most state. |
| 7 | `CAPABILITY-PROPOSALS.20` | `proposed` | Scaling up without this drowns the results. |
| 8 | `CAPABILITY-PROPOSALS.19` | `proposed` | Needed before scale. |
| 9 | `CAPABILITY-PROPOSALS.21` | `proposed` | Establishes whether ANVIL finds real bugs. |
| 10 | `CAPABILITY-PROPOSALS.22` | `done` | The shipped signed and guarded gates verify the proposed operators in every strategy. |
| 11 | `CAPABILITY-PROPOSALS.4` | `proposed` | Evidence from today: a real stall found by accident. |
| 12 | `CAPABILITY-PROPOSALS.5` | `proposed` | Regression across tool versions, which nothing does today. |
| 13 | `CAPABILITY-PROPOSALS.2` | `proposed` | Would make knob-off bisection valid, which the records say it is not today. |
| 14 | `CAPABILITY-PROPOSALS.3` | `proposed` | Turns *worth adding* into a measurement. |
| 15 | `CAPABILITY-PROPOSALS.16` | `done` | The stateful composition experiment passed. Implementation is owned by CAPABILITY-BREADTH-EXPANSION.14. |
| 16 | `CAPABILITY-PROPOSALS.28` | `proposed` | Equivalence already times out at default size. |
| 17 | `CAPABILITY-PROPOSALS.6` | `proposed` | Partly exists, so the gap needs naming. |
| 18 | `CAPABILITY-PROPOSALS.15` | `proposed` | More findings per hour, if it pays. |
| 19 | `CAPABILITY-PROPOSALS.10` | `done` | Verified drafts and one measured preview per request advance under knob ergonomics. |
| 20 | `CAPABILITY-PROPOSALS.7` | `proposed` | Widens who ANVIL can stress. |
| 21 | `CAPABILITY-PROPOSALS.9` | `proposed` | Reach beyond agents and the CLI. |
| 22 | `CAPABILITY-PROPOSALS.8` | `proposed` | Large, and captured so it is not lost. |
| 23 | `CAPABILITY-PROPOSALS.23` | `proposed` | Weaker than `.1` on the evidence. |
| 24 | `CAPABILITY-PROPOSALS.27` | `proposed` | After crash verdicts exist. |
| 25 | `CAPABILITY-PROPOSALS.14` | `proposed` | Later, and conditional on real use. |
| 26 | `CAPABILITY-PROPOSALS.11` | `proposed` | **Needs an owner ruling.** |
| 27 | `CAPABILITY-PROPOSALS.12` | `proposed` | **Needs an owner ruling.** |
| 28 | `CAPABILITY-PROPOSALS.13` | `proposed` | **Needs an owner ruling.** |
| 29 | `CAPABILITY-PROPOSALS.24` | `proposed` | **Needs an owner ruling.** |
| 30 | `CAPABILITY-PROPOSALS.25` | `proposed` | **Needs an owner ruling.** |
| 31 | `CAPABILITY-PROPOSALS.26` | `proposed` | Weak evidence, and not recommended. |

## Decisions

- `2026-12-06`: Adopt the sized integer literal pair in
  `CAPABILITY-BREADTH-EXPANSION.7l.1`. Apply the same evidence requirement to
  additional spelling pairs.
- `2026-11-06`: **`proposed` until its experiment says otherwise.** A proposal's appeal is not evidence.
- `2026-11-06`: **Non-goal conflicts are surfaced, not resolved here.**

- `2026-11-06`: **Ordered by evidence, not by when I thought of it.** A survey of published work finds ANVIL's biggest gap is its oracle and not its generator: wrong-code bugs are most of what fuzzers report, and the default loop asks only whether a tool accepted the input. So the cheap oracles come first (`.1`, `.17`, `.18`, with `TRUST-HARDENING.8` and `.21`), then what makes scale usable (`.20`, `.19`), then scale itself (`.21`). I withdrew my ranking of `.3` near the top on what the evidence says, and `.2` rests on this repository's own records, with no outside evidence either way. **Limits:** nearly every published comparison is run by its winner, and bug counts do not compare across tools. Local probes show feasibility and are not a bug hunt.
- `2026-11-06`: **Sources, kept here because the full survey sits in scratch** (`.cache/scratch/capability-inventory/sota.md`): [Verismith](https://johnwickerson.github.io/papers/verismith_fpga20.pdf), [TransFuzz](https://www.usenix.org/system/files/conference/usenixsecurity25/sec24winter-prepub-328-solt.pdf), [VeriEQ](https://2026.splashcon.org/details/oopsla-2026/37/VeriEQ-Finding-Verilog-Simulators-and-Synthesizers-Bugs-with-Equivalence-Circuit-Tra), [FuzNet](https://www.doc.ic.ac.uk/~afd/papers/2026/FPGA.pdf), [ChiGen](https://arxiv.org/abs/2504.06295), [Swarm, via Regehr](https://experts.nau.edu/en/publications/swarm-testing/), [EMI](https://www.cs.ucdavis.edu/~su/publications/emi.pdf), [Csmith](https://users.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf), [GrayC](https://www.doc.ic.ac.uk/~afd/papers/2023/ISSTA.pdf).

## Open Questions

- The owner's rulings on `.11`, `.12`, `.13`, `.24`, `.25` and `.26`.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `CAPABILITY-PROPOSALS.1` | Width-preserving conversion, Yosys SAT, exhaustive Icarus stimulus and planted output inversion. | 100 changed pairs, 345 literals, 25,600 matching Icarus comparisons and both controls detected the inversion. |
| `2026-12-06` | `CAPABILITY-PROPOSALS.16` | CLI motif census, IR validation and compaction, paired Icarus simulation, Verilator lint and both Yosys synthesis paths. | 96 ordinary-gate-free stateful controls, 24 composed modules, 3,840 sample points and six output-mask mutation controls. |
| `2026-12-07` | `CAPABILITY-PROPOSALS.10` | Two preset and draft cohorts, extra compactness seeds, config replay and live catalog census. | Both stateful drafts and the hierarchy preset met their goals at 24/24. Compactness and fanout varied. The schema catalog omitted 13 declared settings. |
| `2026-12-07` | `CAPABILITY-PROPOSALS.22` | Current signed and guarded tool gates, raw RTL operator check, isolated activity fallback control and Yosys SAT on paired input witnesses. | All 12 artifacts pass lint, both synthesis plans and Icarus. Disabling the fallback restores the six historical signed files and explains the stale book totals. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `CAPABILITY-PROPOSALS.1` | `CAPABILITY-PROPOSALS.1 — prove the sized literal spelling pair` | Accepts the first width-preserving literal pair and assigns native implementation. |
| `CAPABILITY-PROPOSALS.16` | `CAPABILITY-PROPOSALS.16 — prove stateful motif composition` | Accepts default-off logic around memory and FSM blocks. |
| `CAPABILITY-PROPOSALS.10` | `CAPABILITY-PROPOSALS.10 — measure structural target drafts` | Accepts a measured structural preview and registers catalog repair and implementation. |
| `CAPABILITY-PROPOSALS.22` | `CAPABILITY-PROPOSALS.22 — verify shipped arithmetic breadth` | Reconcile the proposal and book with emitted signed and guarded operations and verified gate counts. |

## Changelog

- `2026-11-06`: `.31` added from `TRUST-HARDENING.35`.
- `2026-11-06`: `.30` added from `TRUST-HARDENING.28`, where triage by hand showed what a machine could do.
- `2026-11-06`: Created from the owner's request. The state-of-the-art survey adds evidence as it arrives.
