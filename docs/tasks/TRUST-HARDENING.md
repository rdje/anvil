# TRUST-HARDENING: find the ways ANVIL can be wrong without anyone noticing, and close them

## Metadata

- Tree ID: `TRUST-HARDENING`
- Status: `active`
- Roadmap lane: `Quality / robustness`
- Created: `2026-11-06`
- Last updated: `2026-11-06`
- Owner: repo-local workflow (owner directive 2026-11-06: robust, rock-solid, trustworthy)

## Goal

The owner asked for ANVIL to be robust, rock-solid and trustworthy, and for issues to be found proactively. Today's work shows what that is up against. A flag can do nothing in the shipped build while its table reads correctly. A removed tool option can fail every `with-abc` run for 62 days. A commit can state a result nobody read.

Each leaf here names a specific way to be wrong silently, says how it was found, and says what would prove it closed. Some are measured defects, and others are absent defenses that a check of the records could not find anywhere. **A check that found no tree does not prove no coverage exists, so each leaf starts by confirming that.**

## Non-Goals

- **Not a rewrite of what works.** Each leaf closes a named gap.
- **Not generate-then-filter.** A new check observes; ANVIL's validity stays by construction.

## Acceptance Criteria

- Every leaf ends in a fix with a control, or in a recorded reason it needs none.
- A reader can see from this tree what is defended and what is not.

## Task Tree

- ID: `TRUST-HARDENING`
  Status: `active`
  Goal: `find the ways ANVIL can be wrong without anyone noticing, and close them`
  Children: `TRUST-HARDENING.1`, `TRUST-HARDENING.2`, `TRUST-HARDENING.3`, `TRUST-HARDENING.4`, `TRUST-HARDENING.5`, `TRUST-HARDENING.6`, `TRUST-HARDENING.7`, `TRUST-HARDENING.8`, `TRUST-HARDENING.9`, `TRUST-HARDENING.10`, `TRUST-HARDENING.11`, `TRUST-HARDENING.12`, `TRUST-HARDENING.13`, `TRUST-HARDENING.14`, `TRUST-HARDENING.15`, `TRUST-HARDENING.16`, `TRUST-HARDENING.17`, `TRUST-HARDENING.18`, `TRUST-HARDENING.19`, `TRUST-HARDENING.20`, `TRUST-HARDENING.21`, `TRUST-HARDENING.22`, `TRUST-HARDENING.23`, `TRUST-HARDENING.24`, `TRUST-HARDENING.25`, `TRUST-HARDENING.26`, `TRUST-HARDENING.27`, `TRUST-HARDENING.28`, `TRUST-HARDENING.29`, `TRUST-HARDENING.30`, `TRUST-HARDENING.31`, `TRUST-HARDENING.32`, `TRUST-HARDENING.33`, `TRUST-HARDENING.34`, `TRUST-HARDENING.35`, `TRUST-HARDENING.36`, `TRUST-HARDENING.37`, `TRUST-HARDENING.38`

- ID: `TRUST-HARDENING.1`
  Status: `done`
  Goal: `Make --trace levels mean what the guide says in the build people run.`
  Acceptance: `MEASURED 2026-11-06, seed 1. Release build: low, medium, high and debug are byte-identical at 34 lines. Debug build: 34, 145, 3984 and 10349 lines. Cargo.toml sets tracing release_max_level_info, so everything below info is compiled out of release, while USER_GUIDE.md tabulates what each level shows and book/src/architecture.md says debug is strictly more verbose than high, with no mention of a build. Measure what lifting the cap costs in generation time, then either lift it, or make the flag refuse or warn and correct every document. Records that advise --trace debug for root-causing need checking too. A test must fail if the levels collapse again.`
  Verification: `DONE 2026-11-06. THE DEFECT: Cargo.toml set tracing release_max_level_info, so low, medium, high and debug were byte-identical in release at 34 lines on seed 1, while USER_GUIDE.md tabulated what each shows and every build instruction says --release. It had been that way since tracing landed at b533288b, and every test of it ran in the dev profile, which the cap does not touch. MEASURED BEFORE DECIDING, two builds of one source, 7 alternating rounds so host drift lands on both: default 40 seeds -0.8 %, structured-emission-max 5 seeds +3.0 %, all-live 2 seeds +1.4 %, with overlapping spreads, so within noise on this shared host; binary 3,688,768 to 3,735,424 bytes. So the cap is lifted rather than the flag made to warn. THE RESULT: release now shows 34, 145, 3984 and 10349 lines at the four levels, and its debug trace is byte-identical to the debug build's. Generated output: 47 compared across three workloads, 0 differ, and tracing does not change it at any level. Two release runs give the same trace bytes, as the guide promises. GUARDS, tests/trace_levels.rs: the manifest may not cap levels, since a dev-profile test cannot see a release-only cap, and each level must show more than the one below while leaving the output alone. Two negative controls exit 101: putting the cap back, and disabling the debug flag. RECORDS THAT ADVISED --trace debug FOR ROOT-CAUSING are now true in release, and RULE-18-COMPACTION.2, which placed its stage counts at info level because debug was compiled out, is dated and stays. NOT DONE: an MCP path for the trace, MCP-COMPLETENESS.4. A worst-case workload for cost was not sought, so a very small module or a hotter path could show more than this. Checks: cargo test --test trace_levels; cargo test --lib; --test snapshots; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.1 — --trace did nothing in release, and lifting the cap costs nothing measurable`

- ID: `TRUST-HARDENING.2`
  Status: `done`
  Goal: `Check the non-goals chapter against what is actually delivered.`
  Acceptance: `book/src/non-goals.md says there is no coverage model and no gap analysis, no bundled oracle, no testbenches and that users run differential testing themselves. ANVIL ships coverage_gaps, coverage steering, a diff-sim column and modules_sequentially_equivalent, a bounded evaluator inside dedup. Read each non-goal against the code, then correct the chapter or the code, one claim at a time. The owner directive to do a systematic gap analysis also needs that sentence revisited, and CAPABILITY-BREADTH-EXPANSION.6 depends on it. The owner reviews this chapter, so the changes get surfaced.`
  Verification: `DONE 2026-11-06, each sentence read against the code. FACTUAL CORRECTIONS, NO BOUNDARY MOVED. Bundled oracle: it told users to run differential testing themselves while --diff-sim and hunt --diff-sim deliver it, on installed tools, so the boundary, no simulator of ours saying what a design ought to compute, stands. It also said no evaluator of its own, while src/ir/compact.rs evaluates cones exhaustively up to 12 support bits and dedup proves equality by bisimulation; those decide whether ANVIL's own rewrite is sound and never judge a tool, and the chapter now says so and says that using them to judge a tool would need a decision. Testbenches: no artifact holds one, which is the boundary, but src/diff_sim builds one privately with initial and $display, holding no expected values. Header: it promised seed, knobs, node count and generation time, and the real line names the generator and module, and a generation time would break reproducibility. Coverage: it said no coverage model and no gap analysis while coverage, coverage_gaps and --steer ship and a construct census is under way; no guarantee is the boundary, and it stands. Realistic designs: memory and FSM motifs use recognized shapes, now said. HELD AS WRITTEN: no non-synthesizable output, 0 of 327 at TRUST-HARDENING.18; no grammar engine; no general CDC fabric; no formal proof. FOR THE OWNER, NOT DECIDED HERE: CAPABILITY-PROPOSALS .11 to .13 and .24 to .26 press on these boundaries, and TRUST-HARDENING.8 drives installed tools and looks inside this line, though the owner may want to say so. Checks: scripts/book_gate.sh; check_doctrines.sh via the hook.`
  Commit: `TRUST-HARDENING.2 — the non-goals chapter described things ANVIL now does, and its boundaries still hold`

- ID: `TRUST-HARDENING.3`
  Status: `pending`
  Goal: `Prove each IR rewrite preserves behaviour, pass by pass.`
  Acceptance: `Today a fold was reviewed by hand with Yosys SAT and differential simulation. Nothing does that routinely for constant folding, flattening, peepholes or gate merging, and a wrong rewrite still yields valid RTL, so no downstream tool would notice. Confirm what exists, then add a check that compares each pass before and after over a corpus, using the existing bounded evaluator or a downstream tool, with a planted wrong rewrite as its negative control. State the bound honestly.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.4`
  Status: `pending`
  Goal: `Make reviewing a default-output move a tool.`
  Acceptance: `The .4e review was done by hand: SAT-prove each shift zero in both designs, simulate both side by side on random stimulus, assert the outputs toggle, and break a design to prove the comparison can fail. My first attempt named the wrong shift, because emission renumbers, and my first classifier misread Yosys own echo of its command as a timeout. Package the review with its controls so the next move gets it by default.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.5`
  Status: `pending`
  Goal: `Notice when a host tool moves.`
  Acceptance: `Yosys 0.68 and Verilator 5.050 were installed 2026-09-05, per their Homebrew receipts. The removed abc -fast was found 2026-11-06, 62 days later, by a gate run for another reason. CI never runs the downstream gates, by design. Add a small local check that compares installed tool versions with those of the last banked run and names the plans to re-run, with a control proving a version change goes red. Keep the CI decision unless evidence says otherwise.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.6`
  Status: `pending`
  Goal: `Re-bank every downstream gate on the current tools.`
  Acceptance: `YOSYS-ABC-COMPAT says a fresh sweep belongs to a deferred verification at the end of the feature set. No record I can find owns that verification, so this leaf does. Published N/0 figures were read on Verilator 5.046 and Yosys 0.64 unless dated later. Run all gates one at a time under ram_guard, bank the digests, and root-cause any that went red. State which figures were re-read.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.7`
  Status: `pending`
  Goal: `Sample the knob space, not just curated profiles.`
  Acceptance: `hunt_sweep.py runs 11 curated profiles, and a search of the records finds no random-knob or swarm campaign. Measure whether random feature subsets find what the profiles miss, comparing failure rates and classes over a stated budget, with the survey in .cache/scratch/capability-inventory/sota.md as a starting reference. Respect that any invalid config is a finding about validation rather than a tool bug. [ADDED 2026-11-06: compilers went from 73 to 104 distinct crash bugs in one week under swarm testing (Groce et al., via Regehr's post), but the survey found no replication on HDL tools, so this is an experiment and not an expectation. downstream prob_knobs() already enumerates the features that can be driven to 0.]`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.8`
  Status: `active`
  Goal: `Check that synthesis preserves behaviour, not only that it finishes.`
  Acceptance: `Downstream gates ask whether a tool accepts the RTL. A synthesis tool that silently changes behaviour passes every one. A search of the records finds no RTL-versus-netlist equivalence check. Yosys own equiv and sat passes are installed, and on 2026-11-06 sat settled all 159 shift queries on three default modules with none reaching a 20 s limit. Build it as a tool-matrix column, state its bound, and plant a known mismatch as the control. This is the check most likely to find wrong-code bugs, which is the point of a generator like this. Read it against the bundled-oracle non-goal first, since it uses downstream tools and not ANVIL own evaluator. [CORRECTED 2026-11-06, ADDITIVELY (0056): most likely is not established. A survey of the literature finds wrong-code bugs are the majority of what fuzzers report (Verismith 7 of 11, TransFuzz 20 of 31, VeriEQ 29 of 33), but TransFuzz split Verilator 18, CXXRTL 8, Icarus 3, Yosys 2, so simulation differentials matter as much: CAPABILITY-PROPOSALS.17 and .18. FEASIBILITY MEASURED, NOT A BUG HUNT: the survey's bounded Yosys miter proved 38 of 41 depth-3 modules at 4 cycles and 39 of 46 at 8, caught 52 of 52 inverted-output controls, and timed out on default-size seeds 100 to 102 at 20 s. My own re-run: seeds 101 and 103 proved, 104 timed out at 60 s, and every inverted-output control gave a counterexample. So cost is heavy-tailed and needs a per-case timeout and a verdict for it. TRAPS: equiv_opt -assert left 872 cells unproven on one module and is not a drop-in; a module with no reset has no in_rst_n, so the script errors on it; both sides share Yosys's front end, a known blind spot, so replay each counterexample in simulation.]`
  Children: `TRUST-HARDENING.8a`, `TRUST-HARDENING.8b`, `TRUST-HARDENING.8c`, `TRUST-HARDENING.8d`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.8a`
  Status: `done`
  Goal: `Ask whether synthesis preserves behaviour, by a bounded proof with its bound and its controls stated.`
  Acceptance: `scripts/rtl_netlist_equiv.py runs RTL against its own netlist through both plans, over every profile Yosys can parse. A timeout is no answer, an error is never a proof, a planted mismatch must be caught, and small designs with known answers run first on the real tool. A difference from all-zero state is asked again from unknown state, because a synthesis tool may pick a value for what the RTL leaves unknown, and it is dismissed only if a mismatch planted in that same design is still caught.`
  Verification: `DONE 2026-11-06. scripts/rtl_netlist_equiv.py, 24 of 24 self-test rows. MEASURED at a462242b on Yosys 0.68, 5 seeds, 4 cycles, 30 s per question, both plans, 2,192 s: 100 cases, 68 proved, 2 refines_unknown, 30 timeout, 0 counterexample, 0 error. 13 planted mismatches: every one of the 10 profiles caught one and 3 were timeouts. THREE THINGS THIS HAD TO GET RIGHT, EACH FOUND BY RUNNING IT. (1) With free initial values, every design holding a memory read as a difference with no tool at fault, so both sides start from zero. (2) Zero is not what Yosys assumed. all-live seed 2 differed on both plans. Replayed in Icarus from real unknowns, RTL and netlist agree on all 348 of 400 output bits the RTL defines and the other 52 are unknown in both. Memory u_1.u_0 stores only 13'h06fd, so Yosys reads it as that constant, which folds the next memory's write enable to 0, while from zero the RTL writes it. So a difference from zero is asked again from unknown state, and dismissed only if that proves and a mismatch planted in that same design is caught. (3) I misread miter -equiv as ignoring bits the RTL leaves unknown, and the real design's proof looked like confirmation. It proved only because the netlist was unknown on those same bits. A small design with a known answer disagreed, and -ignore_gold_x asks the question I meant. A control now reaches designs written as several files, since all-live had none of its own. NOT COVERED: beyond 4 cycles; 30 cases with no answer, .8d; a proof from zero is not asked again; the shared front end; sv2023-upopts, which Yosys cannot parse; replay by hand, .8b; a tool_matrix column, .8c. Checks: --self-test; two full censuses; a hand replay; scripts/book_gate.sh; scripts/check_doctrines.sh.`
  Commit: `TRUST-HARDENING.8a — a bounded proof now asks whether synthesis preserves behaviour, and its one difference was the bench's starting state`

- ID: `TRUST-HARDENING.8b`
  Status: `pending`
  Goal: `Replay every counterexample in a simulator automatically.`
  Acceptance: `The tool says a counterexample is a lead until replayed, and today that replay is by hand: I did it once for all-live seed 2 with a scratch script. Parse the model's stimulus, write the netlist, run RTL and netlist in Icarus from real unknowns, and compare bit by bit, with a planted mismatch proving the comparison can fail. A difference on a bit the RTL defines is a confirmed finding; anything else stays a lead, with the reason. WATCH: async2sync keeps clocking its register during reset, so after reset release the model's state can differ from a simulator's. Both sides share it, so it creates no false difference, but a replay can stop matching the model's values at that step, and the replay must say which step it can vouch for.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.8c`
  Status: `pending`
  Goal: `Make the equivalence check a tool_matrix column.`
  Acceptance: `The parent's Acceptance asks for a column, and .8a is a standalone census. Add an opt-in column with the same verdicts, off the wire when not asked for, and the bound in the report. Its cost is the design question: a census of 100 cases took over half an hour, so it cannot join a default run.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.8d`
  Status: `pending`
  Goal: `Get an answer on the profiles that only time out.`
  Acceptance: `On the census before .8a closed, 30 of 100 cases were a timeout: dedup-identity and deep-hierarchy every time, arithmetic-heavy 8 of 10, types-max 2 of 10. A timeout is reported honestly as no answer, but it means this check says nothing about those profiles at all. Measure what the time goes on, then try the cheap routes first: a longer limit on a few cases to find out whether they ever finish, a smaller generation size, fewer cycles, or proving one module at a time. State what remains unanswered.`
  Verification: `pending`
  Commit: `pending`


- ID: `TRUST-HARDENING.9`
  Status: `pending`
  Goal: `Actually run the adapters the allowlist advertises.`
  Acceptance: `validate allows slang and sv2v, and neither is installed on this host, so nothing here has read them recently. Establish when each last ran. Decide how to get them: the shared host and project-volume rules apply, so prefer a build under this volume and ask the owner before a system-wide install. Then bank a run or record why not. slang is a strict standards reader, so its verdicts are worth having.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.10`
  Status: `pending`
  Goal: `Property-based tests for config parsing and IR invariants.`
  Acceptance: `A search of the records and tests finds no property-based testing. Check hand-written coverage, then add generated tests for: any Config value is either rejected cleanly or generates a valid design, serde round-trips, and IR invariants survive each pass. A panic on a bad config is a defect. Measure before choosing a dependency.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.11`
  Status: `pending`
  Goal: `A scale ladder: how large can ANVIL go, and what does it cost?`
  Acceptance: `No record found states generation time and memory against design size. Measure a ladder with peak memory and time under ram_guard, find what breaks first, and publish the limits. WORKLOAD-MEMORY-SAFETY may hold part of this, so read it first.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.12`
  Status: `pending`
  Goal: `Measure the test suite itself with mutation testing.`
  Acceptance: `Negative controls prove individual checks can fail, and mutation testing asks the same of the whole suite. Run a tool such as cargo-mutants on the riskiest modules, starting with src/ir/compact.rs and src/gen/cone/semantic.rs, read the survivors, and turn each into a test or a recorded reason. Bound the cost; this host is shared.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.13`
  Status: `pending`
  Goal: `State the power of every campaign, and run them on a schedule.`
  Acceptance: `The census zero in .4d was too weak to carry much at 1 artifact in 220. Any campaign that reports a zero should state what rate it could have detected. Add a recurring local soak on a stated cadence, with results banked, and decide how a regression reaches the owner.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.14`
  Status: `pending`
  Goal: `Bind a stated result to the run that produced it.`
  Acceptance: `f35b2d1d states a census result I wrote before reading the run; the run said otherwise. This repeats re-derive-at-the-moment-of-writing, so memory is not enough. Design something mechanical: a census writes a receipt, and a check compares a commit brief with the receipt, or a smaller thing that works. Prove a control catches the f35b2d1d shape. Sequenced with the CLAIM-SHAPE-SHADOW-RUN work, which it must not duplicate.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.15`
  Status: `pending`
  Goal: `Confirm dependency audit, code coverage and a release process exist.`
  Acceptance: `The search hits for cargo-audit and coverage tooling were incidental, and no tree owns a release process. Read what exists. For each, either it exists and is named here, or it gets a leaf with a measured reason, including what anvil-mcp version 0.1.0 means to a plugin user.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.16`
  Status: `pending`
  Goal: `Confirm output is byte-identical across operating systems and across thread counts.`
  Acceptance: `A seed is a promise. Search hits on this were incidental, though snapshots passing on both macOS and CI Linux would be partial evidence. Read what exists, then compare a corpus across Linux and macOS, and under varied thread settings, with a stated denominator. Any difference is a defect in reproducibility, root-caused and owned.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.17`
  Status: `done`
  Goal: `Make the GitHub Action's documented profile input work.`
  Acceptance: `action.yml documents a profile input, and USER_GUIDE.md shows it in an example. scripts/anvil_hunt_action.sh passes it as anvil hunt --profile, and the binary answers: error: unexpected argument --profile found, exit 2 (reproduced 2026-11-06 on the CLI; the Action itself was not run). So anyone using that input gets a failed job. Decide: give hunt a profile, which also needs an MCP path for 0017, or remove the input and the example. Then run the script end to end with the input set, and add a test that fails if the Action passes a flag the binary does not accept.`
  Verification: `DONE 2026-11-06. THE DEFECT: action.yml documents a profile input, USER_GUIDE.md shows it, and scripts/anvil_hunt_action.sh passed it as anvil hunt --profile, which the binary refused with exit 2. Any job setting it failed. Nothing noticed because the self-test never set it. THE FIX: anvil hunt takes --profile through resolve_config, the same resolver as the top-level flag, so a preset layers the same way, and an unknown name is refused listing what exists. With no profile it stays the seed stamp and validate it was. MCP's shared parser already honoured profile on hunt, and only its schema failed to say so, so that half was a schema fix. PROVED WITH REAL TOOLS: the real script with the real binary, INPUT_PROFILE=arithmetic-heavy, seeds 5 to 6, Verilator and Yosys: it ran hunt with --profile arithmetic-heavy, exit 0, 0 findings, n_clean 2. The Action itself on a GitHub runner was not run, since nothing is pushed; the self-test workflow now sets the input, so CI covers it on the next push. GUARD: tests/action_flags.rs reads every flag from the script instead of listing them and checks it against hunt --help, so a flag added there is checked the day it appears; it also drives the real script against a stub binary. Four controls, each a real failing test when re-run strictly: the script passing an unknown flag, the input dropped, the resolver ignored, the schema entry removed. NOT DONE: profile on validate, minimize and divergence, whose schemas also omit it while the parser accepts it, MCP-COMPLETENESS.2. Checks: cargo test --test action_flags; --bin anvil hunt; --lib the_hunt_schema_advertises; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.17 — the Action's documented profile input failed every job that set it, and now works`

- ID: `TRUST-HARDENING.18`
  Status: `done`
  Goal: `Correct what the book and comments claim about generated output, where the corpus says otherwise.`
  Acceptance: `Checked 2026-11-06. book/src/structural-rules.md Rule 11 says no tasks, always_comb is not emitted for datapaths, and the emitter has no code path for them: default seeds 1 to 3 emit 66, 84 and 62 always_comb lines, and one structured-emission-max module has 707 task automatic. book/src/synthesizability.md shows reg for memories and says there is exactly one flop template: the emitter writes logic, memories have their own always_ff, and FSMs and multi-clock write more. Also to read and fix: book/src/structured-emission.md still listing shipped task and nested generate as future, and declined interface as likely; src/emit/sv.rs header saying single clock and its comment that every construct is 1800-2012; the same comment in src/config.rs; USER_GUIDE.md saying eight coarse categories; its aggregate-array row not saying the knob is inert alone; scripts/hunt_sweep.py saying every default-off surface is live. Rule 11 is a claim of structural absence, so check its other clauses too. The owner reviews the book, so this ranks high. Each correction needs an example run at the time of writing. CAPABILITY-BREADTH-EXPANSION.6e owns stopping these drifting again.`
  Verification: `DONE 2026-11-06. EACH CORRECTION RE-MEASURED AT WRITING, over 327 files from 10 seeds of each of the 11 campaign profiles at the current binary. Rule 11 said no tasks, that always_comb is not emitted for datapaths, and that the emitter has no code path for them: always_comb is in 299 files and task automatic in 39. Rule 11's real list holds: initial, delays, system tasks, dynamic arrays, class, event, fork, wait, plain always, always_latch and reg are in 0 of 327. It now says what it asks of a procedural block, and that the diff-sim testbench uses some of these and never ships. synthesizability.md said exactly one flop template and no other always_ff shapes: 241 blocks have the template and 13 are memories, with 1 reset-shaped block per file at most, plus a second per domain on a multi-clock module, shown for seed 5. Its memory example used reg, which is in 0 of 327, and it now shows what seed 1 actually emits, with the command, under the book's runnable-example test. Its link named Rule 5 by a title that no longer exists. structured-emission.md listed shipped task and nested generate as future and declined interface as likely; Icarus 13.0 re-probed still rejects a modport port. Comments in src/emit/sv.rs and src/config.rs described one clock and no construct above 2012; USER_GUIDE.md said eight steer categories where the binary has nine; its aggregate-array row did not say the knob does nothing alone, and alone it is byte-identical on seed 1; hunt_sweep.py said every default-off surface is live. NOT DONE: the rest of the book was not read against the corpus, so other stale claims can remain, and CAPABILITY-BREADTH-EXPANSION.6e owns a check that stops this drifting. The non-goals chapter is .2. No generated output moves; the only code touched is comments. Checks: cargo test --test book_examples; cargo test --lib; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.18 — the book said no tasks and no always_comb, and every generated corpus disagrees`

- ID: `TRUST-HARDENING.19`
  Status: `pending`
  Goal: `Reach or remove what generation never produces.`
  Acceptance: `An inventory scan on 2026-11-06 reports: the for_fold_src_N local in src/emit/sv.rs looks unreachable; ResetKind None and Sync exist in the IR while generators set Async and the emitter never reads them; lane printers can write 13 operators the builders never construct, so the evaluator arms for them are never exercised by generated artifacts; typedef logic [N][W] appears in 0 of 220 artifacts and no gate covers it; CDC N-flop appears in none of the profiles. library_prob and use_async_reset are settable over MCP and documented as unused, so the 96 of 96 knobs include dead ones. Confirm each by reading, since these come from a scan plus source reading. Then each gets a profile and a gate, or is deleted, or keeps a stated reason. Unreached code passes every gate by never running.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.20`
  Status: `pending`
  Goal: `Make the hunt profiles do what their names say.`
  Acceptance: `MEASURED 2026-11-06. motif-max seed 1 is 466 bytes and types-max 383, against about 80 KB for a default module (median over 20 seeds: 427 and 495 bytes against 80110 stripped), because the lanes they enable return small template modules with no cone. all-live has nested generate at 0.0, soft union at 0.0 and stays at SV 2012, under a comment saying every default-off surface is live. The scan also finds 50 of 96 config keys identical in all 11 profiles, and thin sampling: multi-clock in 1 of 220 artifacts, struct 8, FSM 11, memory 20. Every campaign and census reads through these profiles, including the warning census (SIGNOFF-AUTOMATION-EXPANSION.4j) and the earlier 960-artifact campaign, so their knob-space reach is smaller than it sounds, and records describing that reach need checking. Fix the set, state what each profile exercises from a measurement, and add a check that a profile generates what its name promises. Relates to .7.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.21`
  Status: `done`
  Goal: `Report a tool crash as a crash and a tool hang as a hang, and put a deadline on every tool.`
  Acceptance: `READ 2026-11-06. src/downstream/mod.rs run_tool calls Command output with no deadline, so one hung tool stalls a whole sweep with no verdict. A signal death has status.code() None, and tool_verdict falls through to Reject, so a segfault in Yosys reads as an ordinary rejection, and classify_detection in src/hunt/mod.rs labels it reject. A crash or a hang is an unambiguous tool bug and is the most valuable non-wrong-code finding there is, and published fuzzers report both as their own classes. Add Crash and Timeout verdicts with a per-tool deadline that kills the process group, which YOSYS-ABC-COMPAT.3 also needs, so do those together. Thread the new verdicts through hunt, tool_matrix and MCP with the schema bump. Prove with a stub tool that segfaults and one that sleeps, each with a negative control. The deadline must not turn the ABC default-script cost into a false positive, so it needs a stated default and an override.`
  Verification: `DONE 2026-11-06, together with YOSYS-ABC-COMPAT.3. BEFORE: run_tool called Command output with no deadline, so one hung tool stalled a sweep with no verdict. A signal death has no exit code and fell through to Reject, so a segfault was filed with ordinary rejections. AFTER: six verdicts, adding crash, timeout and interrupted. Crash is a fault signal or an exit of 128 plus one, since wrapper scripts report that way. Interrupted is a stop from outside, such as ram_guard, which must not be filed as a tool bug. hunt names all three in detection. In divergence, a crash or timeout counts on the rejecting side with its own verdict shown, and an interrupted tool sides with nobody. THE DEADLINE: 600 s per tool, ANVIL_TOOL_DEADLINE_SECS overrides, a bad value is reported and the default used. It covers run_tool, tool_version and all of diff_sim. Past it the tool and everything it started are killed. THE DESIGN CHOICE: this walks the process tree instead of giving the tool its own process group, because ram_guard aborts by signalling the job's group and Ctrl-C the foreground one, so a separate group would escape both while holding its memory. The cost is a small window where a process started just after the walk survives. Output is drained on threads, so a tool writing more than a pipe holds cannot deadlock, and a descendant holding the pipe cannot become the same hang: it costs 5 s. PROVED BY REAL RUNS: a real Yosys stalled in yosys-abc on the 7-line module, at a 5 s deadline, was killed with abc still running under it, in 5.43 s, with no process and no directory left, by an ignored-by-default test. A real gate through real tools, tool_matrix --nested-generate-loop-gate --yosys-mode both --iverilog-compile: Verilator 12/0, Yosys both modes 12/0, Icarus 12/0, with 0 temporary roots left and the count of yosys-abc directories in the system temp unchanged across the run. BANKED REPORTS DO NOT MOVE: both fields stay off the wire on a normal exit, and an old report still reads. 11 negative controls, one per guard, each exit 101: crash, interrupted, timeout, wire shape, deadline, tree kill, pipe hold, TMPDIR set, temporary root removed, hunt detection, divergence. NOT COVERED: a crash inside something a tool starts and survives reads as reject, such as yosys-abc dying while Yosys reports an error and exits 1, and the book says so. The whole of one hunt call still has no time limit, and seeds no upper bound, MCP-COMPLETENESS.7. The deadline is a process setting and not per call, so MCP-COMPLETENESS.2 has to classify it. The minimizer treats any failure as still failing, and a timeout can now cost up to the deadline per oracle call, which is unmeasured. Windows kills only the direct child, and no one has run that path here. Checks: cargo test --lib; --test snapshots; --test divergence_e2e; --test diff_sim; --test hunt_e2e; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.21 — a segfault was reading as a rejection and a hang stalled the sweep, and both have verdicts now`

- ID: `TRUST-HARDENING.22`
  Status: `pending`
  Goal: `Make a negative control able to say it failed for the wrong reason.`
  Acceptance: `Found 2026-11-06 while proving TRUST-HARDENING.17: scripts/negative_control.sh probe counts any non-zero exit as fires, and cargo exits 101 for a compile error as well as a failing test, so a control that merely breaks compilation reads exactly like one that shows a guard works. One did, because the test it targeted did not compile. RE-CHECKED: a strict re-run of 29 Rust controls from today (.cache/scratch/reg/verify_controls.py) found 29 of 29 are a probe pass with a named failing test, so what was cited holds, and that was luck rather than the tool. Older recorded controls have not been re-checked. Add a mode that requires the failure to be the expected kind, and report fired-by-build-failure as its own outcome. The script already has a compiler-checked case where a build failure IS the landing, so that needs saying explicitly rather than being lost. Prove it with a case table. Then sample older recorded controls and report what share were vacuous. A related trap: a control that unsets TMPDIR writes into the real system temp, as the tmpset one did.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.23`
  Status: `done`
  Goal: `Recognise a tool's own report of an internal fault, whatever its exit code.`
  Acceptance: `Measured 2026-11-06. Icarus 13.0 prints internal error: NetProc::nex_input not implemented and exits 0, so tool_verdict reads Accept, since first_tool_warning scans Icarus output for warning: only. Verilator 5.050 prints %Error: Internal Error and exits 1, which reads Reject. Yosys and ABC reporting a failed child read the same way. So the clearest tool bugs are filed as clean or as ordinary rejections, and TRUST-HARDENING.21's crash verdict only sees signals and 128-plus exits. Extend tool_verdict per tool, from patterns read out of real output, so these read Crash. Test against the three reproducers in .24, with negative controls, and confirm no current gate's clean output matches.`
  Verification: `DONE 2026-11-06. BEFORE: Icarus 13.0 prints internal error and exits 0, so tool_verdict read Accept, since first_tool_warning scans Icarus output for warning: only. Verilator 5.050 prints %Error: Internal Error and exits 1, which read Reject. AFTER: tool_internal_fault reads each tool's output, internal_fault goes on the invocation and off the wire when false, success goes false, and the verdict is Crash, so hunt reports crash. PATTERNS COME FROM REAL OUTPUT ONLY. Yosys has none, since no run has shown what its report looks like, and a guess could turn a real refusal into a false crash; the book says so. PROVED ON REAL TOOLS: the do...while and break reproducers from .24 on Verilator 5.050 and Icarus 13.0 both read Crash, with Icarus still exiting 0, by an ignored-by-default test. A real gate through every tool stays clean, so no false crash: tool_matrix --nested-generate-loop-gate --yosys-mode both --iverilog-compile, 12/0 across Verilator, both Yosys modes and Icarus. 5 strict controls, each a named failing test and not a compile error: the verdict ignoring the field, success ignoring it, each pattern disabled, and a pattern widened to any %Error, which must not read a real refusal as a fault. NOT COVERED: Yosys; a child's crash a tool survives and reports as its own error; sv2v and slang, which have no reproducer. Checks: cargo test --lib; --test snapshots; --test divergence_e2e; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.23 — a tool reporting its own internal fault could read as a clean accept, and now reads as a crash`

- ID: `TRUST-HARDENING.24`
  Status: `deferred`
  Goal: `Report three tool bugs upstream, if the owner says so.`
  Acceptance: `Deferred to the owner, since filing is outward-facing; the consequence of waiting is that maintainers stay unaware. Found 2026-11-06 by CAPABILITY-BREADTH-EXPANSION.6b, all in legal code, on Verilator 5.050 and Icarus 13.0. Before filing, search each tracker directly, since my searches found no report and cannot prove there is none, and retest on current master. [ADDED 2026-11-06: this matters more than it looked. The mismatch in .28 turned out to be fixed upstream two releases ago, and this host is two releases behind, so these three may be too. .30 owns the retest.] Reproducers are in this tree's Decisions.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.25`
  Status: `done`
  Goal: `Say what a memory's unknown read can reach, and whether a generated design should allow it.`
  Acceptance: `FOUND 2026-11-06 reading all-live seed 2. Memory u_1.u_0 writes word 3 and reads word 0, both constant once Yosys folds them, and it only ever stores 13'h06fd, so its read is unknown for ever in a simulator. That read feeds the write enable of memory u_1.u_1, so the second memory is never written in a 4-state simulator and one 13-bit top output is unknown on all 4 replayed cycles. NOT A CLAIMED BUG: the LRM allows it, and diff_sim already masks an unknown on either side and says why. THE HAZARD: an unknown in a condition does not stay unknown. A 4-state simulator takes the else branch and prints a defined value, while a 2-state one may take the other, which diff_sim would not mask and would report as a false mismatch. MEASURE: how often a read port can never see a written word, how many output bits stay unknown after warmup, and whether any defined-versus-defined difference comes from this. It needs .26 first, because today's hunt cannot show whether the check ran or what it masked. Then rule on whether all-live should be allowed to call such a memory live.`
  Verification: `DONE 2026-11-06. THE HAZARD WAS REAL AND WAS PRODUCING FALSE FINDINGS. Over motif-max and all-live, 32 seeds each, all-live seeds 6 and 10 gave cross_sim_mismatch and survived the known Verilator pass being off, so that bug did not explain them. Zeroing every memory in Icarus made them agree exactly, 64 of 64 rows on both, and without the zeroing they differ on defined values. An unknown selector takes a case's default and prints a defined value, while a 2-state simulator reading 0 takes a real arm, and the LRM allows both. Seed 10 printed no unknown digit at all and differed on 54 of 64 rows, so no masking could ever have seen it. hunt would have filed both as candidate tool bugs. THE FIX: both simulators now start memories from one defined state, Verilator by --x-initial 0 and Icarus by initial statements in its own copy of the text, since it has no such option. Across every profile the emitter writes 45 memories, 45 read registers and 45 unreset blocks, so that is all the unreset state there is. Verilator keeps the verbatim text. AFTER: the same 64 designs, 256 vectors: 0 mismatches, 0 faults, 52,224 compared, 0 masked, against 12,447 compared and 609 masked at 64 vectors before. A sweep of 11 profiles, seeds 1 to 5: 55 asked, 50 ran, 5 not run for union soft, 0 faulted, 25,280 compared, 0 masked, and only the 2 known mismatches. So a real difference still reads as one, also by test on the known Verilator bug. VECTORS RE-MEASURED, since .29's table quoted masked figures this makes stale: 8 took 159.9 s and compared 3,160. 64 took 171.2 s and compared 25,280, which is 7.1 % more time. 512 took 369.9 s and compared 202,240. All masked 0 and found the same 2. The book and the constant's comment now say this. THE RULING THIS LEAF ASKED FOR: nothing to change on all-live's name. There, live means the default-off surfaces are on together in one design, per hunt_sweep's own comment, and not that each memory does anything. Whether they do is a real and separate question, because from the defined start 19 of 27 memories in all-live have a read register that never leaves zero over 256 vectors, in 11 of 13 designs, against 0 of 15 in motif-max. .33 owns that. WHAT THIS GIVES UP: nothing here compares how two simulators treat unknowns, which is allowed to differ, so that was never a finding. masked_tokens stays reported, and a non-zero count now means unreset state the emitter added and this does not know about. No gate watches that yet. 6 strict controls, each making a named test fail: the zeroed copy not used, read registers not zeroed, names matched loosely, memories not zeroed, every comparison reading agree, and Icarus reading the plain text. NOT CONTROLLED: --x-initial 0, since Verilator already reads 0 by default here, so removing it changes nothing to observe. Checks: cargo test --lib diff_sim::, --test diff_sim with --ignored; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.25 — a memory's unknown read was producing false simulator mismatches, and both simulators now start from one defined state`

- ID: `TRUST-HARDENING.26`
  Status: `done`
  Goal: `Make anvil hunt --diff-sim say whether it ran and how much it masked.`
  Acceptance: `MEASURED 2026-11-06: anvil hunt --seed 1 --seeds 1 --tools verilator --diff-sim prints byte-identical output with iverilog on PATH and with it hidden, ok true both ways. cross_sim_mismatch returns only a mismatch, so a run with ran false, for any of its skip reasons, reads as clean, and masked_tokens, documented as what makes weak agreement visible, is dropped on the floor for every clean seed. So a user who asked for the check cannot tell it never happened. My own six clean all-live seeds are unusable as evidence for this reason. ACCEPTANCE: each seed reports ran, the skip reason and the compared and masked counts, the summary counts seeds that did not run, and a requested check that ran on nothing is not a silent success. Control: hide a simulator and read the report. Also look at the same silence in the MCP hunt tool and the GitHub Action, which read the same report.`
  Verification: `DONE 2026-11-06. BEFORE: anvil hunt --seed 1 --seeds 1 --tools verilator --diff-sim printed byte-identical output with iverilog hidden, ok true both ways, and masked_tokens was dropped for every clean seed. AFTER: each seed that reaches the check carries a diff_sim report, the summary tallies asked, ran, not-run, compared and masked, and both stay off the wire when the check was not asked for, so banked reports do not move. The terminal says so when a seed goes uncompared, since the exit stays 0. The Action fails a job that asked for the check and ran it on nothing, whatever fail-on-finding says, and warns on part of a sweep. The MCP schema and audit log carry it, and hunt_sweep prints a table. MEASURED across 11 profiles, seeds 1 to 5, verilator and iverilog: 55 asked, 49 ran, 6 not run, 2,148 tokens compared, 20 masked. types-max ran on 0 of 5 and all-live on 4 of 5, because the port parser refuses a packed-struct port, so that whole profile had never been compared and read as clean: .29. motif-max masked 12 of 64 and all-live 8 of 208: .25. dedup-identity seeds 2 and 4 are real defined-versus-defined mismatches between the simulators: .28. [CORRECTED 2026-11-06, ADDITIVELY (0056): the compared total is 3,148, not 2,148. I summed the table by hand, and the re-derivation ran in the same command as the commit, so it printed after the commit had landed. The commit message keeps the wrong figure, since history is not rewritten.] 7 strict controls, each making a named test fail, where a compile error would read as silent: the report dropped from a clean verdict, the tally miscounted, the summary on when not asked, the terminal notice removed, the notice always firing, the Action's failure disabled, and the Action reading a job that did not ask. The empty-PATH test holds on any host, since the MCP hunt tool takes an empty tool list. Checks: cargo test --lib hunt::, --test action_flags, --test hunt_diff_sim_report, --test hunt_e2e -- --ignored hunt_diff_sim; hunt_sweep --self-test; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.26 — hunt --diff-sim read clean when it never ran, and saying so found an unchecked profile and a real mismatch`

- ID: `TRUST-HARDENING.27`
  Status: `done`
  Goal: `Stop filing a missing tool as a candidate bug in that tool.`
  Acceptance: `MEASURED 2026-11-06: anvil hunt --seed 1 --seeds 1 --tools verilator --no-minimize with verilator hidden from PATH gives n_failures 1, failing_tool verilator, first_error No such file or directory (os error 2), detection reject. The module docs call a finding a candidate downstream-tool bug, so an installation problem is filed as a bug in a tool that never ran. It is at least loud, which is why it is not first. Give it its own outcome, say so in the report and the book, and decide what a sweep with nothing to run should say. Read the same path through validate, tool_matrix, the MCP tools and the Action, since they share it. Control: hide each tool and read the report.`
  Verification: `DONE 2026-11-06. BEFORE: anvil hunt --seed 1 --seeds 1 --tools verilator --no-minimize with verilator hidden gave n_failures 1, detection reject, first_error No such file or directory, on a tool that never ran. AFTER, THE SAME COMMAND: n_failures 0, n_declined 1, tools_not_run verilator 1, and the terminal says so. A real sweep with every tool there is unchanged: 3 seeds on verilator, yosys and iverilog, 3 clean, nothing reported missing. tool_verdict gains NotStarted, read from the result: a process that ran has an exit code or a signal, so neither means the spawn failed. That is read from the result and not from a PATH search, which would have to know about .exe and would race with the run. validate records such a tool in tools_not_run and keeps running the others. With nothing left to run the seed is declined, neither clean nor a finding. In a version comparison, a version that never started gives no answer, so a mistyped shim path no longer reads as two versions disagreeing, and with --divergence a missing tool no longer reads as one tool accepting and another rejecting. THIS COULD HAVE MADE THINGS WORSE, SO IT IS HANDLED: a missing tool was at least loud, and with it no longer a finding a runner with no tools would go green on findings=0. The Action now fails a job where no seed was checked, whatever fail-on-finding says, and warns when a selected tool did not run. A real rejection beside a missing tool is still a finding, by test. 9 strict controls, each making a named test fail: a missing tool kept as a run, nothing declined, a rejection read as absent, a crash read as never started, the verdict's new branch removed, a version that never started counted as an answer, and the Action's failure, warning and not-checked logic. NOT CHANGED: tool_matrix still fails a run with a missing tool, which is loud and names it, and I read that as correct for a gate. anvil hunt still always exits 0, so a hand run that checked nothing is visible in the report and the terminal but not the exit code. Checks: cargo test --lib, --test hunt_missing_tool, --test action_flags, --test hunt_simulator_faults, --test hunt_diff_sim_report, --test divergence_e2e; the real command; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.27 — a missing tool was filed as a candidate bug in that tool, and is now reported as not having run`

- ID: `TRUST-HARDENING.28`
  Status: `done`
  Goal: `Root-cause the real mismatches between Icarus and Verilator on dedup-identity seeds 2 and 4.`
  Acceptance: `FOUND 2026-11-06, the first sweep that read this report: anvil hunt --seed 2 --seeds 1 --config <dedup-identity> --tools verilator,iverilog --diff-sim gives cross_sim_mismatch with 0 masked of 216 tokens, so both simulators printed defined values and disagree. One output column differs on the shown rows of seed 2, for example 00027f against 027f80 and 2e99fa against 365113. Seed 4 differs on three columns, for example 16ffb5 against 16fdbd and a497a1 against abbe59. Hunts have reported these since the check existed, and the run I relied on before .26 happened not to include them. [CORRECTED 2026-11-06, ADDITIVELY (0056): the first half was a guess I did not check. Upstream's bisect puts the bug in v5.048, so it can only have appeared since then.] NOT YET A TOOL BUG: it may be either simulator or ANVIL's own width or expression emission. Find the output and its cone, minimize, ask a third opinion from Yosys, and read the LRM on the construct before naming a culprit. An ANVIL defect gets fixed here with a control. A tool bug gets a reproducer, and filing stays the owner's call.`
  Verification: `DONE 2026-11-06. THE CULPRIT IS VERILATOR 5.050, AND UPSTREAM HAS ALREADY FIXED IT, so there is nothing to file. Its DFG peephole folds (a >> b) >> c into a >> (b + c), and computes the sum in the width of the shift-amount operand, so it wraps. HOW IT WAS NAMED: the mismatch reproduced on the harness's exact testbench, and disappeared under --trace, which is why my first dump of every net found 13,329 nets agreeing. Across 36 Verilator builds on seed 2, only --trace, -O0, -fno-dfg and -fno-dfg-peephole agree with Icarus, and the same four on seed 4 where I tried them. THE RULE, MEASURED ON LONE MODULES, ONE BUILD PER PAIR, against arithmetic done in Python: 174 pairs over both operators and 2, 3, 4 and 32-bit literals. All 98 whose sum fits are right. All 76 whose sum does not fit are wrong, and each equals a shift by the wrapped sum. No exceptions either way. A plain 32-bit literal cannot reach it at these amounts, and ANVIL usually writes the narrowest literal, 313 of the 317 shifts in these two designs, which is why it does. THIRD OPINION: Icarus, Yosys eval and Verilator with the pass off all give 0013f8 for a >> 3'h4 >> 3'h4 on 22'h13f800, and Verilator 5.050 gives 13f800. UPSTREAM: verilator/verilator#7955, closed 2026-07-28 by PR #7977, which the 5.052 changelog lists as Fix DFG nested shifts with overflowing shift amount, introduced in v5.048 with v5.046 unaffected by the reporter's bisect. TWO PROBES OF MINE WERE WRONG ON THE WAY: logic s = expr is an initial value and not an assign, and a matrix of 1,696 modules in one file reported 0 wrong while the same pair failed alone, so surroundings hide this bug. I stopped trusting that zero because one case I had just seen fail was in it. NOT CHECKED: a fixed Verilator, since this host has 5.050 and no autoconf, so that rests on upstream's statement and is .30's job. I did not trace each of seed 4's 3 columns to its one wrapping shift. Checks: the commands above, with the figures asserted by the closing script; scripts/book_gate.sh; scripts/check_doctrines.sh.`
  Commit: `TRUST-HARDENING.28 — the simulator mismatch is a real Verilator wrong-code bug, found independently, and already fixed upstream`

- ID: `TRUST-HARDENING.29`
  Status: `done`
  Goal: `Compare the designs the simulator check cannot read today, and give it enough stimulus to mean something.`
  Acceptance: `MEASURED 2026-11-06: types-max ran on 0 of 5 seeds and all-live on 4 of 5, because parse_dut_ports refuses an input or output typed as a packed struct, so every types-max design has gone uncompared and read as clean. Drive such ports through a flat testbench derived from the type, or say in a measured way what stays out. ALSO: DIFF_SIM_VECTORS is 8 in hunt, so each design gets 8 samples, which is thin for a bug hunt, as the mismatch in .28 shows, since it needed the right seeds to appear. Measure what more vectors find against what they cost, and do not raise it on a guess.`
  Verification: `DONE 2026-11-06. MEASURED across 11 profiles, seeds 1 to 5, through hunt: 55 asked, 55 ran, 0 not run, 25,763 tokens compared, 157 masked, where .26's sweep read 49 ran, 6 not run and 3,148 compared. The only findings are the 2 known mismatches from .28. PORTS: a corpus of 110 designs across every profile holds three shapes, so the parser now reads plain logic, a width named by a parameter, and a packed struct with plain fields. The testbench drives each as a flat vector, and what it cannot size it names in the report. VECTORS, ON 55 DESIGNS OF WHICH 50 RAN: 8 took 135.6 s, compared 3,132 and masked 28. 64 took 142.4 s, compared 25,123 and masked 157. 512 took 312.9 s, compared 201,170 and masked 1,070. All three found the same 2 mismatches, so more vectors found nothing new on these designs. 64 is still worth it at 5.0 % more time, since it compares 8 times as much and cuts motif-max's masked share from 18.8 % to 5.7 %. all-live stays at 7.4 % at every count, which is the permanently unknown output in .25. hunt and tool_matrix now share one constant. FOUND ON THE WAY: run_agreement resolved a relative work directory twice, so the book's own tool_matrix --diff-sim --out ./x compared nothing: 2 rows, both ran false, exit 0. It now gives 2 rows that ran and 320 comparisons, and the coverage fact fires. A relative path can also be a skip no longer. The 5 that did not run in the vector measurement are sv2023-upopts through the CLI's text, which is .31. 8 strict controls, each making a named test fail: a struct field miscounted, a parameter ignored, a module matched by substring, a typed port not sized, the reason dropped from the report, stimulus zeroed, hunt at 8 vectors, and the relative path. One first read silent, since the stimulus line appears 4 times and my substitution changed only the first, which was on another path, so the probe was right to refuse it. NOT COVERED: a typedef field that is not plain logic, which is a named skip, though the corpus holds none. Struct ports wider than 128 bits get zeros above bit 127, since vectors are 128 bits per port. Checks: cargo test --lib diff_sim::, --test diff_sim with --ignored, --test hunt_e2e -- --ignored hunt_diff_sim; a real sweep; a real tool_matrix run before and after; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.29 — every profile now reaches the simulator check, with 64 vectors, and the book's own example had been comparing nothing`

- ID: `TRUST-HARDENING.30`
  Status: `deferred`
  Goal: `Move this host to a Verilator without the known wrong-code bug, if the owner says so, and retest.`
  Acceptance: `Deferred to the owner, since it changes a tool on a shared machine, and every banked figure names Verilator 5.050. The newest release is 5.054, dated 2026-11-01. THE CONSEQUENCE OF WAITING: a hunt here with --diff-sim keeps reporting a bug upstream fixed in 5.052, and that known mismatch can hide a new one in the same output. AFTER THE MOVE: run the reproducer in this tree's Decisions on it, since .28 rests on upstream's statement that it is fixed; re-run the sweep from .26 and see what is left on dedup-identity; retest the three reproducers in .24 before anyone files them; re-run scripts/construct_census.py probe, which CAPABILITY-PROPOSALS.29 already wants when a tool moves; and update what the book and USER_GUIDE.md say about versions, one of which still says 5.046.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.31`
  Status: `done`
  Goal: `Make hunt and the shared artifact path emit the SystemVerilog version the config asks for.`
  Acceptance: `MEASURED 2026-11-06, found because sv2023-upopts ran in hunt and failed in Icarus through the CLI. generate_dut_artifact calls emit::to_sv and to_sv_design, which use the default version, while src/main.rs calls the versioned forms with cfg.sv_version. On sv2023-upopts seed 1, hunt's artifact has 0 union soft in 70,940 bytes, and anvil --seed 1 --config has 15 in 72,403. THREE CONSEQUENCES: hunt --profile sv2023-upopts has never exercised the one feature it exists for, and reads clean; a finding's repro.sh recipe is not the text that was tested, on any config with a non-default sv_version; and validate, tool_matrix --diff-sim and the MCP tools share this path. CARE: only passing the version through turns every run into a reject from Icarus and Yosys, which cannot parse union soft, and a tool not supporting a target is not a bug in that tool. So the fix has to decide how a target maps to tools, matching what tool_matrix --sv-version-gate already does with --language, and say which tools declined. Check run_id, the banked reports and hunt_reproducer_recipe_is_byte_identical, which only covers defaults. Control: a recipe test on a 2023 config, which fails today.`
  Verification: `DONE 2026-11-06. BEFORE: generate_dut_artifact ignored sv_version, so on sv2023-upopts seed 1 hunt tested 0 union soft in 70,940 bytes while anvil --seed 1 --config wrote 15 in 72,403. AFTER: the shared path emits the config's target, so hunt, validate, tool_matrix --diff-sim and the MCP tools test the text the CLI writes, and a finding's recipe regenerates it, by a test that needs no tool, at the default, 2017 and 2023, as a module and as a design. Verilator runs in the matching --language, and at the default target the argv is unchanged, so banked reports do not move. ON DECISION 0010'S RULING: Yosys and Icarus cannot parse union soft and have no 1800-2023 mode, so on an artifact that holds it they are recorded as not run, per seed and in the summary, and the terminal says so. It is read from the emitted text and not the knobs, since a probability below 1 may not fire on a seed. A seed where no selected tool can read it is declined: neither clean nor a finding. The simulator check needs two simulators and says why it cannot run. sv2v and slang are not on this host, so they run and answer for themselves. THE FIRST REAL HUNT OVER union soft: 32 seeds, verilator, yosys and iverilog, 32 clean, 0 findings. 31 carried the overlay, and those 31 ran Verilator alone in 2023 mode. WHAT THE OVERLAY COMPUTES IS NOW TESTED ONCE, BY HAND, on one simulator: the same seed emitted at 2017 and at 2023, 16 seeds, 15 with the overlay, 64 samples each, all equal, with a mismatch planted in that comparison caught on 64 of 64 rows. That is a first data point for CAPABILITY-PROPOSALS.1. 9 strict controls, each making a named test fail: both emission calls back to unversioned, the language dropped, the language always on, tools run regardless, nothing declined, the verdict's list dropped, the terminal notice removed, and the comparison's skip removed. That last one ran the test for real and wrote a directory into the repository, so its work path moved under the sandbox root. NOT COVERED: run on 16 seeds by hand, the 2017-versus-2023 comparison is not a gate, so nothing keeps it true. Verilator's acceptance is the only tool evidence on union soft, since neither other tool can read it. Checks: cargo test --lib, --test hunt_e2e with --ignored, --test hunt_diff_sim_report, --test snapshots, --test divergence_e2e; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.31 — hunt tested different text from what the CLI emits, so union soft had never been hunted, and now it has`

- ID: `TRUST-HARDENING.32`
  Status: `done`
  Goal: `Tell a simulator that failed from a simulator that was not there.`
  Acceptance: `FOUND 2026-11-06 reading run_agreement for .29. run_iverilog and run_verilator return None on any failure, printing to stderr, and the report then reads ran false with a skip reason, the same outcome as a simulator being absent. .21 and .23 gave tool runs crash, timeout and internal-fault verdicts, and none of that reaches this path. So a Verilator segfault on legal RTL, or a compiled model that dies, would read as a skip on the check most likely to meet one, since --binary compiles and runs C++ the lint-only gate never does. MEASURED SO FAR: 0 such rows in the .29 sweep, so this is a hole and not a known miss. Carry the failing side, its exit status and signal and first error into DiffSimReport, count them apart from not-run in the hunt summary, and read a fault as a finding. Control: a stub simulator that crashes, and one that exits 1.`
  Verification: `DONE 2026-11-06. BEFORE: any failure in the simulator check read ran false with a skip reason, the same as a simulator not being installed. AFTER: each step runs under the tool deadline, and a failure on the design becomes a ToolInvocation in diff_sim.fault, read by tool_verdict with no second classifier, so hunt reports a finding named crash, timeout, interrupted or reject, with failing_tool iverilog-compile, vvp, verilator or verilator-model. The summary counts n_faulted apart from n_not_run. A tool that cannot start is still a skip, since that says nothing about the design. repro.sh says a simulator failed, and not that two simulators disagreed. PROVED ON REAL TOOL BUGS: the do...while reproducer from .24 on Verilator 5.050 gives tool verilator, internal_fault true, exit 1, and the error names V3Cfg.cpp. The break reproducer on Icarus 13.0 gives tool iverilog-compile, internal_fault true and exit 0, so reading the exit status alone would have called it clean. PROVED ON ANY HOST by stub simulators first on PATH, with a real SIGSEGV from vvp and from a compiled model, a real SIGTERM, a real hang under a 2 s deadline, a refusal, and internal errors. Well-behaved stubs agree, a disagreement stays a mismatch, and a missing vvp is a skip. NO FALSE FINDING: a sweep of 11 profiles, seeds 1 to 5, gave 55 asked, 50 ran, 5 not run, 0 faulted, 25,123 compared and 157 masked, and the same 2 known mismatches. The 5 not run are sv2023-upopts, from .31. THAT SWEEP RAN BEFORE THE VERSION FIX BELOW, which only touches fault reports. ALSO FIXED, FOUND READING THE REAL OUTPUT: tool_version ran --version on Icarus, which refuses it, so the recorded version read iverilog: illegal option -- -. It now uses -V for iverilog and vvp, and reads Icarus Verilog version 13.0. My first version of this step also ran the model that had just crashed in order to ask its version, and no longer does. 10 strict controls, each making a named test fail: a fault not read as a finding, every fault called reject, the fault dropped from the report, the internal-fault check removed, a fault counted as a skip, a hang not read as a timeout, repro.sh calling it a mismatch, a missing tool read as run, vvp run outside the step, and the version flag. NOT COVERED: tool_matrix carries diff_sim.fault in its report but does not fail on it, matching how it treats a mismatch, so a column run reads the same as before unless someone reads the field. Checks: cargo test --lib, --test hunt_simulator_faults, --test hunt_diff_sim_report, --test diff_sim, --test hunt_e2e with --ignored; hunt_sweep --self-test; a real sweep; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.32 — a simulator that crashed read as one that was absent, and now reads as a finding`

- ID: `TRUST-HARDENING.33`
  Status: `done`
  Goal: `Find out why most memories in all-live never affect anything, and whether the generator should allow that.`
  Acceptance: `MEASURED 2026-11-06, from a defined start over 256 vectors. motif-max: 15 memories, 0 with a read register that never leaves zero. all-live: 27 memories in 13 designs, 19 never leave zero, in 11 of those 13 designs. NOT A PROOF: 256 vectors can miss a long sequence, and a memory storing only zeros looks the same. all-live seed 2 is provable and worked through in .8a: Yosys folds one write enable to 0, and the other memory writes word 3 and reads word 0, both constant. UNMEASURED GUESS: in motif-max a memory's ports reach the outside, while in all-live a parent drives them from logic that folds constant, and ANVIL's own fold passes do not see across an instance. MEASURE: for each stuck read, are its write enable, addresses and write data constant under Yosys; compare the shapes with motif-max. THEN RULE: fix the wiring, count it as a generation-quality defect, or state it as a limit, and check what book/src/non-triviality.md promises against it. It matters for trust, since a campaign saying it exercised memories mostly did not.`
  Verification: `DONE 2026-11-06, A MEASUREMENT AND A RULING, NO CODE. WHY A MEMORY'S READ NEVER LEAVES ZERO, classified over 256 vectors from a defined start, sampled before each rising edge: motif-max, 15 memories, all 15 live. all-live, 27 memories: 8 live, 8 never written, 5 only ever store zero, 6 never read a word written non-zero, and 0 unexplained. motif-max's ports reach the top level. all-live's are driven by a parent, through its existing routes for a child input, and many take 1 or 2 distinct values. THAT ASKED A BIGGER QUESTION, SO I MEASURED IT: is this memories, or is it everything? The share of nets that never change after reset, 5 seeds each: default 28.2 %, arithmetic-heavy 27.9 %, types-max 39.2 %, duplication 39.8 %, deep-hierarchy 43.5 %, dedup-identity 62.5 %, motif-max 63.3 %, qualifiers-max 65.5 %, structured-emission-max 66.4 %, all-live 85.2 %. A net that never moves cannot reveal a wrong value, so this bounds what every oracle here can see. MOSTLY THE GENERATOR, NOT THE STIMULUS: split against Yosys's own netlist, 3 seeds each, of the nets that never moved, 43.4 % to 63.0 % are driven by a literal, 13.0 % to 30.1 % are still computed and were merely not reached, and the rest are gone from the netlist, unused or aliases, which says nothing either way. In default that is about 18 % of all nets constant after synthesis. THE RULING: a coverage defect, not a correctness one. book/src/non-triviality.md promises that an output's cone is not wholly constant, and nothing here breaks that. But a campaign saying it exercised memories mostly did not, and a file's size says little about how much logic it tests. So .35 makes this a tool and tells the book, and .34 fixes the memory wiring and measures the result with that tool, in that order. LIMITS: 256 vectors can miss a long sequence, so never-moved is a lead on a computed net and not a proof. gone can undercount constants. Scratch scripts only: .35 makes them reproducible. Checks: three measurements, with the figures asserted by the closing script.`
  Commit: `TRUST-HARDENING.33 — most memories in all-live do nothing, and that turned out to be one case of how little of a design moves`

- ID: `TRUST-HARDENING.34`
  Status: `pending`
  Goal: `Make a generated memory do something, by driving its ports from logic that moves.`
  Acceptance: `From .33: in all-live 19 of 27 memories never affect anything, and in motif-max 0 of 15 do not, and the difference is what drives the ports. src/gen/hierarchy.rs picks a route for each child input, and a memory's write enable, addresses and write data take that route like any other. DESIGN QUESTION: exposing every memory port to the parent makes it live and loses the cross-module driving those routes exist to test. Try keeping the data route and exposing only the write enable and addresses, then measure both against the tool from .35 before choosing. CARE: memory_prob defaults to 0, so default output must stay byte-identical, by snapshot. It moves every profile with memories in a hierarchy, so re-read the campaign figures. ACCEPTANCE: the stuck share in all-live falls measurably, 0 new mismatches or faults, tools stay clean, and a control.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.35`
  Status: `done`
  Goal: `Measure how much of a generated design moves, as a tool, and say it in the book.`
  Acceptance: `From .33: 27.9 % to 85.2 % of nets never change after reset, and most of those are constant after synthesis. It lives in scratch scripts today. Promote them to scripts/activity_census.py, with a self-test, floors on an empty denominator, a control that a net made constant reads as constant and one made to toggle does not, and the stimulus stated. Give book/src/non-triviality.md a section saying what the promise covers and what it does not, with the table, since the owner reviews the book and a reader would assume a 3 MB design tests 3 MB of logic. Then ask whether a campaign should report it, and whether the generator should steer on it, in CAPABILITY-PROPOSALS: an obvious cheap oracle-strength number that nothing reports today.`
  Verification: `DONE 2026-11-06. scripts/activity_census.py, 21 of 21 self-test rows, 7 of them on real tools, with a small design holding one net of each kind and the answers stated in advance. It takes the --diff-sim testbench and defined start from a new diff_sim_bench example, so there is no second port parser. MEASURED at dfb5282a, 5 seeds, 256 vectors, 50 designs, none skipped. Never moved: arithmetic-heavy 27.9 %, default 28.2 %, types-max 39.2 %, duplication 39.8 %, deep-hierarchy 43.5 %, dedup-identity 62.5 %, motif-max 63.3 %, qualifiers-max 65.5 %, structured-emission-max 66.4 %, all-live 85.2 %. Of those nets, 43.4 % to 63.4 % are provably constant in Yosys's netlist. THE NUMBER THAT MATTERS MOST: 65 of 393 top outputs never moved, and 40 are provably constant, about a tenth, including default. Rule 9 says of such an output that synthesis reduces it to a wire tied to the constant and nothing downstream is exercised, and it is enforced on structural dependencies, which can be non-empty while the value is fixed. default seed 2 shows it in the emitted text: assign case_mux_0 = 28'hbbd81a3 and assign o_0 = case_mux_0, a CaseMux with a constant selector and a literal arm. scripts/constant_output_root_census.py reads only assign o_N = literal, and reports 0 of 97 where that alias form gives 3 of 512 over 200 seeds. NOT A REGRESSION: the commit before today's fold work gives the same 3, by a build in a separate worktree. .36 owns it. The book's non-triviality chapter and Rule 9 now say what the promise covers and what it does not, with this table. CAPABILITY-PROPOSALS.31 owns reporting this in a campaign and steering on it. NOT COVERED: never-moved is a lead on a computed net; constant is one tool's folding and undercounts, since a net Yosys removed reads gone; only Icarus runs. Checks: --self-test; a full census; scripts/rtl_netlist_equiv.py --self-test after sharing its plan reader; scripts/hygiene.sh; scripts/book_gate.sh; scripts/check_doctrines.sh.`
  Commit: `TRUST-HARDENING.35 — a tool now says how much of a design moves, and a tenth of top outputs turned out to be constant`

- ID: `TRUST-HARDENING.36`
  Status: `done`
  Goal: `Stop a top output being a constant behind a name, which Rule 9 exists to prevent.`
  Acceptance: `MEASURED 2026-11-06. By scripts/activity_census.py, 40 of 393 top outputs are provably constant after synthesis, 2 of 10 in default. In the emitted text, over 200 default seeds, 3 of 512 ports chase through plain assigns to a literal: seed 2 o_0 through case_mux_0, seeds 96 and 171 through casez_mux, while repair_constant_output_roots and scripts/constant_output_root_census.py see none, since the root is a gate with non-empty structural dependencies, from arms it can never select. CAUSE KNOWN FOR THOSE 3: emit prints a CaseMux with a constant selector as a continuous assign of the selected arm, and that arm is a literal. UNKNOWN FOR THE REST: why Yosys finds 40 and the text shows far fewer. Measure how many fold through a stuck flop or a chain of gates. FIX THE EASY CLASS FIRST: why fold_proven_gates leaves that gate standing, whether the repair should use the same proof, and teach the census to chase names. Then measure how far the 40 falls with the tool, and state what remains and why. Rule 9's text must then match what is enforced. Not a regression: the commit before today's fold work gives the same 3.`
  Verification: `DONE 2026-11-06, FOR THE CLASS IT COULD NAME. BEFORE: over 200 default seeds, 3 of 512 output ports chased through plain assigns to a literal, on seeds 2, 96 and 171, and repair_constant_output_roots and the census both saw none. Read from the IR, seed 2's root is a CaseMux with selector Constant 2 and a literal arm 2, and its dependencies come only from arms it can never select. fold_proven_gates has a rule for a constant-selector Mux and none for these, and its prover's cost bound counts the dead arms' leaves. AFTER: the repair asks the emitter's own predicate, resolve_static_structured_gate, following a selected arm, so there is one definition of what resolves statically, and what it picks as a replacement gets the same question. The census follows names too, and reads 3 on the old binary and 0 of 512 on the new. WHAT MOVED, READ AND NOT ASSUMED: of 200 default modules exactly 3 are not byte-identical, the 3 named. One golden moved, bounded_recursive_library, in 1 of its 4 modules, mod_11_0003, where an output was 5'h0 through case_mux_4: 1 such output before and 0 after, accepted under COMMIT.md's protocol after reading the diff, with Yosys clean and Verilator -Wall at 73 warnings against 76, in the same classes. 200 default seeds through Verilator, both Yosys plans and Icarus: 200 clean. Default-config output otherwise does not move. HOW FAR IT REACHED, by the tool from .35: constant top outputs fall from 40 of 393 to 30 of 387, so this was real and partial. default goes from 2 to 1. Of the 30 left, Yosys folds 24 with combinational rules alone, and 6 need a flop proved stuck, by a tiered run. .37 owns those. 2 strict controls, each making a named test fail: the root check removed, and a selected arm not followed. Testing the test: its reader first called 5'hc & or_1 & xor_2 a literal, since it starts with one, which is now a row of its own. NOT COVERED: 30 outputs, and interior nets, since this only asks about roots. Checks: cargo test --lib, --test constant_output_roots, --test snapshots, --test pipeline; a real hunt; a full census; scripts/hygiene.sh; scripts/book_gate.sh.`
  Commit: `TRUST-HARDENING.36 — a top output could be a literal behind a name, which Rule 9 exists to prevent, and now it cannot`

- ID: `TRUST-HARDENING.37`
  Status: `done`
  Goal: `Name why the other 30 constant top outputs are constant, and fix what a reading of the IR can reach.`
  Acceptance: `From .36: 30 of 387 top outputs stay provably constant after synthesis. Yosys folds 24 with combinational rules alone, and 6 need a flop proved stuck. START WITH default seed 3 o_2, driven by concat_70, since it is one module with no hierarchy. Many of the rest sit at u_x__ ports, so a child's output may be constant only because its parent ties an input, which no per-module fold can see. MEASURE: for each of the 30, does it fold at module level or only after flatten, and what is the smallest form. THEN RULE per class: extend fold_proven_gates, whose prover is deliberately cheap, add a whole-design repair, or state a limit in the book with the number. Watch the cost: the prover's bound exists for a reason, and a repair moves output, so read what moves as .36 did.`
  Verification: `DONE 2026-11-07, FOR WHAT ONE MODULE CAN SEE. WHY THEY WERE CONSTANT, read one at a time: a mask clearing the bits a slice reads, x & ~x, a for-fold of a known-zero chunk, and above all a flop stuck at its reset value, which was 10 of the 11 left at default. The fold passes reason about whole values, so none of that was in reach. src/ir/known_bits.rs tracks each bit, as LLVM's KnownBits does, in one pass with no bound on inputs, and reasons about flops by induction: assume every flop holds its reset value, drop any bit its next-state logic does not preserve, repeat until nothing changes. THE RULING: asked only about output roots, since Rule 9 is about outputs. Interior logic that folds stays, on purpose, because it is what exercises a tool's optimizer, and the Verilator shift bug was found in such logic. RESULT, by scripts/activity_census.py: constant top outputs 40 of 393 before .36, 30 of 387 after it, 15 of 386 now. 0 in seven of the ten profiles. Over 200 default seeds, 1 of 512, seed 42. A build partway through read 7 on the census's seeds, since moving a root moves what is wired above it, so 5 hierarchical seeds are noisy and that 7 is not claimed. WHAT REMAINS, MEASURED: 10 of the 15 read a child's output, which a per-module analysis treats as unknown, and 5 stay within the top and are not explained. .38 owns both. SOUNDNESS, SINCE A WRONG KNOWN BIT WOULD BE SILENT: per-gate against the exhaustive evaluator on real generated gates, with floors of over 2,000 gates and 100,000 bits. Induction cycle by cycle on real modules from reset with random inputs, also floored. ON REAL TOOLS: all 19 outputs this newly proved constant held exactly one value over 1,024 vectors in Icarus on the old text. THAT CHECK FIRST READ AS A BUG: 4 replaced outputs were moving, and they were roots already a literal, which the old repair had replaced too, so the old text's output was not the root it had asked about. The repair's log now says which is which. A second probe of mine could not match instout_0_3 or read an always_comb block and reported that all 15 stayed in the top, and I distrusted it because I expected otherwise. WHAT MOVED: 16 of 200 default modules, and every changed output that was not replaced has different input ports, since the testbench assigns stimulus by port. 3 goldens, each read and accepted under COMMIT.md's protocol, with Verilator and Icarus clean: 2 with 0 constant outputs before and after, and bounded_recursive_library going from 0 to 1, the one cross-instance side effect. 200 default seeds on Verilator, both Yosys plans and Icarus: 200 clean. 12 strict controls, each making a named test fail: AND, slice, mux select, mux meet, adder carry and multiply rules each broken, induction not dropping knowledge in two tests, induction assuming nothing, the complement rule off, and the root check off for gates and for flops. An earlier run of them was stopped and redone, since the pinned test was already failing and they would have fired on that, with the mutation in flight restored through the tool. NOT COVERED: those 15 outputs; interior constants, on purpose; a memory read and an instance output are always unknown. Checks: cargo test --lib, --test constant_output_roots, --test snapshots and the hunt suites; scripts/hygiene.sh; scripts/book_gate.sh; scripts/check_doctrines.sh.`
  Commit: `TRUST-HARDENING.37 — a per-bit analysis now keeps most constant top outputs out, proved against evaluation and simulation`

- ID: `TRUST-HARDENING.38`
  Status: `pending`
  Goal: `Reach the top outputs that stay constant only across an instance, and explain the rest.`
  Acceptance: `From .37: 15 of 386 top outputs stay provably constant, all in hierarchical profiles, plus 1 of 512 at default on seed 42. 10 of the 15 read a child's output, which known_bits treats as unknown. A child's output can be fixed whatever its inputs, or only because its parent ties an input, so a design-level pass would need each child's facts and the parent's bindings together, and a fix may belong in how a parent wires a child, which also decides .34. 5 of the 15 stay within the top module by a walk of its assigns and blocks, and those are unexplained: deep-hierarchy seed 2, dedup-identity seeds 3, 4 and 5, all-live seed 4. Start by asking whether known_bits reaches them at all, since parents do go through the repair, and whether the walk is right. Seed 42's o_2 reads a for-fold XOR that folds to 0, which is about equal chunks and not known bits. WATCH: moving a root moves what is wired above it, so measure on more than 5 seeds before believing a small change.`
  Verification: `pending`
  Commit: `pending`




## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `TRUST-HARDENING.34` | `pending` | A campaign says it exercised memories, and in one profile most do nothing. |
| 2 | `TRUST-HARDENING.38` | `pending` | 15 top outputs stay constant, 10 of them across an instance and 5 unexplained. |
| 3 | `TRUST-HARDENING.8b` | `pending` | A counterexample is only a lead until replayed, and replay is by hand. |
| 4 | `TRUST-HARDENING.8c` | `pending` | The parent asks for a column, and this is still a standalone census. |
| 5 | `TRUST-HARDENING.8d` | `pending` | A third of the cases get no answer at all. |
| 6 | `TRUST-HARDENING.20` | `pending` | Two of eleven profiles barely generate, and every campaign reads through them. |
| 7 | `TRUST-HARDENING.19` | `pending` | Unreached code passes every gate by never running. |
| 8 | `TRUST-HARDENING.3` | `pending` | A wrong rewrite would be invisible to every current check. |
| 9 | `TRUST-HARDENING.4` | `pending` | Hand review already made two errors that a tool would not. |
| 10 | `TRUST-HARDENING.5` | `pending` | **62 days of silent failure.** |
| 11 | `TRUST-HARDENING.6` | `pending` | A promise with no owner until now. |
| 12 | `TRUST-HARDENING.7` | `pending` | No record of it anywhere, and it is cheap to try. |
| 13 | `TRUST-HARDENING.9` | `pending` | An advertised tool with no recent reading. |
| 14 | `TRUST-HARDENING.10` | `pending` | Config space has 96 knobs and hand-written tests cover corners. |
| 15 | `TRUST-HARDENING.11` | `pending` | An unstated limit is a surprise waiting for a user. |
| 16 | `TRUST-HARDENING.12` | `pending` | Today's first `.4d` test passed without its fix. |
| 17 | `TRUST-HARDENING.13` | `pending` | A zero with no stated power proves little. |
| 18 | `TRUST-HARDENING.14` | `pending` | The failure is mine and it recurred. |
| 19 | `TRUST-HARDENING.15` | `pending` | Hygiene a production tool is expected to have. |
| 20 | `TRUST-HARDENING.16` | `pending` | A seed is a promise, and I have not seen it checked across platforms. |
| 21 | `TRUST-HARDENING.22` | `pending` | A control can go red for the wrong reason and read as proof. |
| 22 | `TRUST-HARDENING.24` | `deferred` | Filing upstream is the owner's call. |
| 23 | `TRUST-HARDENING.30` | `deferred` | Moving a tool on a shared machine is the owner's call. |
| — | `TRUST-HARDENING.21` | `done` | **A segfault read as a rejection and a hang stalled the sweep.** Six verdicts and a deadline now, proved by a real Yosys stall and a real 12/0 gate. |
| — | `TRUST-HARDENING.1` | `done` | **`--trace` did nothing in release.** Lifting the cap costs nothing measurable, and the levels now show 34, 145, 3984 and 10349 lines. |
| — | `TRUST-HARDENING.17` | `done` | **A documented Action input failed every job that set it.** `hunt` takes `--profile` now, and a test reads the script's flags. |
| — | `TRUST-HARDENING.18` | `done` | **The book said no tasks and no `always_comb`.** 299 and 39 of 327 files disagreed. Rule 11, the flop and memory templates and the future-surface list now say what is true. |
| — | `TRUST-HARDENING.2` | `done` | **The chapter described things ANVIL now does.** Differential testing, a private testbench, coverage readouts. No boundary moved. |
| — | `TRUST-HARDENING.23` | `done` | **A tool's internal fault could read as a clean accept.** Now a crash, proved on the real reproducers, with a real gate staying clean. |
| — | `TRUST-HARDENING.8a` | `done` | **Accept-or-reject could never see a wrong-code bug.** A bounded proof now asks, with 68 of 100 cases proved, 30 with no answer, and no counterexample. |
| — | `TRUST-HARDENING.26` | `done` | **A check that never ran read as clean.** It now says so, per seed and in the summary, and saying so found `.28` and `.29` at once. |
| — | `TRUST-HARDENING.28` | `done` | **Two simulators disagreed on defined values.** A real Verilator wrong-code bug, found independently and already fixed upstream. |
| — | `TRUST-HARDENING.29` | `done` | **A whole profile had never been compared, and the book's own example compared nothing.** 55 of 55 designs now reach the check, with 64 vectors. |
| — | `TRUST-HARDENING.31` | `done` | **Hunt tested different text from what the CLI emits.** They now match at every target, and `union soft` has had its first real hunt. |
| — | `TRUST-HARDENING.32` | `done` | **A simulator that crashed read as one that was absent.** It is now a finding, proved on two real tool bugs and on stubs with real signals. |
| — | `TRUST-HARDENING.27` | `done` | **A missing tool was filed as a bug in that tool.** It is now reported as not having run, and a job that checked nothing cannot go green. |
| — | `TRUST-HARDENING.25` | `done` | **A memory's unknown read was producing false simulator mismatches.** Both simulators now start from one defined state, and only the real mismatches remain. |
| — | `TRUST-HARDENING.33` | `done` | **Most memories in `all-live` do nothing.** One case of a wider finding: 27.9 % to 85.2 % of nets never change. A coverage defect, owned by `.34` and `.35`. |
| — | `TRUST-HARDENING.35` | `done` | **Nothing reported how much of a design moves.** A tool does now: 27.9 % to 85.2 % of nets never change, and 40 of 393 top outputs are constant. |
| — | `TRUST-HARDENING.36` | `done` | **A top output could be a literal behind a name.** Now it cannot, on 200 default seeds, and constant outputs fell from 40 to 30 of about 390. |
| — | `TRUST-HARDENING.37` | `done` | **Most constant top outputs came from reasoning no pass did.** A per-bit analysis with induction takes them from 30 to 15 of about 390, and to 1 of 512 at default. |

## Decisions

- `2026-11-06`: **Defects first.** `.1` and `.2` are wrong today, and the rest are missing defenses.
- `2026-11-06`: **Each leaf confirms absence before building.** A keyword search of 114 trees can miss the words a tree actually uses.

- `2026-11-07`: **Per-bit reasoning is asked only about output roots.** Folding every interior net it proves constant would make the output cleaner and the campaign weaker: logic a tool can fold is what exercises that tool's optimizer, and the Verilator shift bug in `.28` was found in exactly such logic. Rule 9 is about outputs, so that is where this acts.

- `2026-11-06`: **The reproducer for `.28`, kept here because scratch does not last.** Verilator 5.050 with `--binary`, fixed upstream in 5.052 by `verilator/verilator#7977`. This prints `13f800`, and Icarus, Yosys and `-fno-dfg-peephole` all give `0013f8`. It needs the module on its own: 1,696 such modules in one file all read right, and `--trace` also hides it.

  ```systemverilog
  module m(input logic [21:0] a, output logic [21:0] y);
      logic [21:0] s;
      assign s = a >> 3'h4;
      assign y = s >> 3'h4;
  endmodule
  module tb;
      logic [21:0] a;
      wire [21:0] y;
      m u(.a(a), .y(y));
      initial begin a = 22'h13f800; #1; $display("%h", y); $finish; end
  endmodule
  ```

- `2026-11-06`: **The three reproducers for `.24`, kept here because scratch does not last.** All are legal code.

  Verilator 5.050, `verilator --lint-only`: `%Error: Internal Error: ../V3Cfg.cpp:226: Non-convergent branch - multiple Exit blocks?`, exit 1. The same loop in a function is fine, and so is `while`.

  ```systemverilog
  module p(input logic [7:0] a, output logic [7:0] y);
  always_comb begin
      y = a;
      do y = y + 8'd1; while (y < 8'd2);
  end
  endmodule
  ```

  Icarus 13.0, `iverilog -g2012`: `internal error: NetProc::nex_input not implemented` on `NetBreak`, then **exit 0**. `continue` gives the same on `NetContinue`. Fine in a function and in `always_ff`.

  ```systemverilog
  module p(input logic [7:0] a, input logic [7:0] b, output logic [7:0] y);
  always_comb begin y = a; for (int i = 0; i < 4; i++) begin if (i == 2) break; y = y + b; end end
  endmodule
  ```

  Icarus 13.0, `iverilog -g2012`: `Assertion failed: (ivl_expr_value(expr) == IVL_VT_STRING), function draw_sfunc_string, file eval_string.c, line 177`, exit 134.

  ```systemverilog
  module p(input logic [7:0] a, output logic [7:0] y);
  assign y = a;
  string s = $typename(a);
  endmodule
  ```

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-11-07` | `TRUST-HARDENING.37` | `cargo test --lib`, `--test constant_output_roots`, `--test snapshots` and the hunt suites; soundness against the evaluator, against cycle simulation and on Icarus; a 200-seed hunt; a full census; 12 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 19 of 19 newly proved outputs held one value. Constant outputs 15 of 386. |
| `2026-11-06` | `TRUST-HARDENING.36` | `cargo test --lib`, `--test constant_output_roots`, `--test snapshots`, `--test pipeline`; 200 modules diffed against the old binary; a 200-seed hunt on real tools; a full census; 2 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 3 modules and 1 golden moved, all this class. 40 constant outputs became 30. |
| `2026-11-06` | `TRUST-HARDENING.35` | `scripts/activity_census.py --self-test` and a full census; `scripts/rtl_netlist_equiv.py --self-test`; a build of the commit before today's fold work; `scripts/hygiene.sh`; `scripts/book_gate.sh`; `scripts/check_doctrines.sh`. | 50 designs. 65 of 393 outputs never moved, 40 provably constant. Not a regression. |
| `2026-11-06` | `TRUST-HARDENING.33` | Three measurements over real tools, figures asserted by the closing script. | 19 of 27 memories stuck, all explained. 27.9 % to 85.2 % of nets never change. |
| `2026-11-06` | `TRUST-HARDENING.25` | `cargo test --lib diff_sim::`, `--test diff_sim` with `--ignored`; 64 designs before and after; a regression sweep; a re-measured vector table; 6 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 2 false mismatches gone, 0 masked, 2 real mismatches kept. |
| `2026-11-06` | `TRUST-HARDENING.27` | `cargo test --lib`, `--test hunt_missing_tool`, `--test action_flags`, `--test hunt_simulator_faults`, `--test hunt_diff_sim_report`, `--test divergence_e2e`; the real command; 9 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | The command now reads 0 failures, 1 declined. A real sweep is unchanged. |
| `2026-11-06` | `TRUST-HARDENING.32` | `cargo test --lib`, `--test hunt_simulator_faults`, `--test hunt_diff_sim_report`, `--test diff_sim`, `--test hunt_e2e` with `--ignored`; `hunt_sweep --self-test`; two real tool bugs; a real sweep; 10 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Both real bugs read as faults. 0 faulted across 55 designs, so no false finding. |
| `2026-11-06` | `TRUST-HARDENING.31` | `cargo test --lib`, `--test hunt_e2e` with `--ignored`, `--test hunt_diff_sim_report`, `--test snapshots`, `--test divergence_e2e`; a real 32-seed hunt; a hand 2017-versus-2023 comparison; 9 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 32 clean, 31 with the overlay. 16 of 16 seeds computed the same at both targets. |
| `2026-11-06` | `TRUST-HARDENING.29` | `cargo test --lib diff_sim::`, `--test diff_sim` with `--ignored`, `--test hunt_e2e -- --ignored hunt_diff_sim`; a real sweep; a real `tool_matrix` run before and after; 8 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 55 of 55 ran, 25,763 compared. `tool_matrix` went from comparing nothing to 320. |
| `2026-11-06` | `TRUST-HARDENING.28` | The harness's exact testbench; 36 Verilator flag builds; 174 lone-module builds against arithmetic; Yosys `eval`; upstream's issue and PR read; `scripts/book_gate.sh`; `scripts/check_doctrines.sh`. | 98 of 98 right when the sum fits, 76 of 76 wrong when it does not. Nothing to file. |
| `2026-11-06` | `TRUST-HARDENING.26` | `cargo test --lib hunt::`, `--test action_flags`, `--test hunt_diff_sim_report`, `--test hunt_e2e -- --ignored hunt_diff_sim`; `hunt_sweep --self-test`; a sweep of 11 profiles; 7 strict controls; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 55 asked, 49 ran, 6 not run. 2 real mismatches and 1 unchecked profile found. |
| `2026-11-06` | `TRUST-HARDENING.8a` | `scripts/rtl_netlist_equiv.py --self-test`; two full censuses; a hand replay in Icarus from real unknowns; `scripts/book_gate.sh`; `scripts/check_doctrines.sh`. | 100 cases: 68 proved, 2 `refines_unknown`, 30 timeout. Controls caught in all 10 profiles. |
| `2026-11-06` | `TRUST-HARDENING.23` | Real reproducers on real tools; a real gate; 5 strict controls; `cargo test --lib`, `--test snapshots`, `--test divergence_e2e`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Both read `crash`. Gate 12/0. All 5 controls are real failing tests. |
| `2026-11-06` | `TRUST-HARDENING.2` | Each sentence read against the code; `scripts/book_gate.sh`. | Five descriptions corrected, four non-goals hold as written, and no boundary moved. |
| `2026-11-06` | `TRUST-HARDENING.18` | A fresh corpus of 327 files, keyword and `always_ff` scan with comments stripped; Icarus re-probe; `cargo test --test book_examples`, `--lib`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | 11 forbidden constructs in 0 of 327; `always_comb` in 299; `task automatic` in 39. |
| `2026-11-06` | `TRUST-HARDENING.17` | The real script and binary with real tools; `cargo test --test action_flags`, `--bin anvil hunt`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Exit 0, 0 findings, 2 clean, with `--profile` on the command line. |
| `2026-11-06` | `TRUST-HARDENING.1` | Two builds timed over 7 alternating rounds; 47 outputs compared; `cargo test --test trace_levels`; two `negative_control.sh probe` runs; `cargo test --lib`, `--test snapshots`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Cost within noise. 0 of 47 outputs moved. Controls exit 101. |
| `2026-11-06` | `TRUST-HARDENING.21` | A real Yosys stall at a 5 s deadline; a real `tool_matrix` gate; 11 `negative_control.sh probe` runs; `cargo test --lib`, `--test snapshots`, `--test divergence_e2e`, `--test diff_sim`, `--test hunt_e2e`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Stall killed with `yosys-abc`, nothing left. Gate 12/0 across every tool. All 11 controls exit 101. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `TRUST-HARDENING.37` | `TRUST-HARDENING.37 — a per-bit analysis now keeps most constant top outputs out, proved against evaluation and simulation` | Moves 16 of 200 default modules and 3 reviewed goldens. |
| `TRUST-HARDENING.36` | `TRUST-HARDENING.36 — a top output could be a literal behind a name, which Rule 9 exists to prevent, and now it cannot` | Moves 3 of 200 default modules and 1 reviewed golden. |
| `TRUST-HARDENING.35` | `TRUST-HARDENING.35 — a tool now says how much of a design moves, and a tenth of top outputs turned out to be constant` | A tool, an example and the book. No generated output moves. |
| `TRUST-HARDENING.33` | `TRUST-HARDENING.33 — most memories in all-live do nothing, and that turned out to be one case of how little of a design moves` | Records only. |
| `TRUST-HARDENING.25` | `TRUST-HARDENING.25 — a memory's unknown read was producing false simulator mismatches, and both simulators now start from one defined state` | Changes what the simulator check compares, and no generated output. |
| `TRUST-HARDENING.27` | `TRUST-HARDENING.27 — a missing tool was filed as a candidate bug in that tool, and is now reported as not having run` | Changes output only where a tool could not start. |
| `TRUST-HARDENING.32` | `TRUST-HARDENING.32 — a simulator that crashed read as one that was absent, and now reads as a finding` | Off the wire when nothing failed. |
| `TRUST-HARDENING.31` | `TRUST-HARDENING.31 — hunt tested different text from what the CLI emits, so union soft had never been hunted, and now it has` | Text and argv move only where `sv_version` is not the default. |
| `TRUST-HARDENING.29` | `TRUST-HARDENING.29 — every profile now reaches the simulator check, with 64 vectors, and the book's own example had been comparing nothing` | `n_samples` moves from 8 to 64 where the check is asked for. |
| `TRUST-HARDENING.28` | `TRUST-HARDENING.28 — the simulator mismatch is a real Verilator wrong-code bug, found independently, and already fixed upstream` | Book and records only. No code moves. |
| `TRUST-HARDENING.26` | `TRUST-HARDENING.26 — hunt --diff-sim read clean when it never ran, and saying so found an unchecked profile and a real mismatch` | Off the wire when not asked for, so banked reports do not move. |
| `TRUST-HARDENING.8a` | `TRUST-HARDENING.8a — a bounded proof now asks whether synthesis preserves behaviour, and its one difference was the bench's starting state` | A script; no generated output moves. |
| `TRUST-HARDENING.23` | `TRUST-HARDENING.23 — a tool reporting its own internal fault could read as a clean accept, and now reads as a crash` | Banked reports do not move. |
| `TRUST-HARDENING.2` | `TRUST-HARDENING.2 — the non-goals chapter described things ANVIL now does, and its boundaries still hold` | Book only. |
| `TRUST-HARDENING.18` | `TRUST-HARDENING.18 — the book said no tasks and no always_comb, and every generated corpus disagrees` | Book and comments only. |
| `TRUST-HARDENING.17` | `TRUST-HARDENING.17 — the Action's documented profile input failed every job that set it, and now works` | Adds a flag; no output moves. |
| `TRUST-HARDENING.1` | `TRUST-HARDENING.1 — --trace did nothing in release, and lifting the cap costs nothing measurable` | Removes a compile-time cap. |
| `TRUST-HARDENING.21` | `TRUST-HARDENING.21 — a segfault was reading as a rejection and a hang stalled the sweep, and both have verdicts now` | With `YOSYS-ABC-COMPAT.3`. |

## Changelog

- `2026-11-07`: `.38` registered from `.37`.
- `2026-11-06`: `.37` registered from `.36`.
- `2026-11-06`: `.36` registered from `.35`.
- `2026-11-06`: `.34` and `.35` registered from `.33`.
- `2026-11-06`: `.33` registered from `.25`'s census.
- `2026-11-06`: `.31` and `.32` registered while doing `.29`.
- `2026-11-06`: `.30` registered from `.28`, and `.26`'s compared total corrected additively.
- `2026-11-06`: `.28` and `.29` registered from the first sweep that read `.26`'s report. `.27` registered while testing `.26`.
- `2026-11-06`: `.8` split into `.8a` to `.8d`. `.25` and `.26` registered from reading its one counterexample.
- `2026-11-06`: `.22` registered. A strict re-run found all 29 of today's Rust controls are real failing tests, and the tool could not have told me.
- `2026-11-06`: `.17` to `.20` registered from an inventory scan of 300 generated artifacts, each main claim re-checked by hand first. One claim did not hold as reported: `use_async_reset` has no CLI flag and is documented unused, so it is a dead knob and not a misbehaving one.
- `2026-11-06`: Created from the owner's directive and from today's measured failures.
