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
  Children: `TRUST-HARDENING.1`, `TRUST-HARDENING.2`, `TRUST-HARDENING.3`, `TRUST-HARDENING.4`, `TRUST-HARDENING.5`, `TRUST-HARDENING.6`, `TRUST-HARDENING.7`, `TRUST-HARDENING.8`, `TRUST-HARDENING.9`, `TRUST-HARDENING.10`, `TRUST-HARDENING.11`, `TRUST-HARDENING.12`, `TRUST-HARDENING.13`, `TRUST-HARDENING.14`, `TRUST-HARDENING.15`, `TRUST-HARDENING.16`

- ID: `TRUST-HARDENING.1`
  Status: `pending`
  Goal: `Make --trace levels mean what the guide says in the build people run.`
  Acceptance: `MEASURED 2026-11-06, seed 1. Release build: low, medium, high and debug are byte-identical at 34 lines. Debug build: 34, 145, 3984 and 10349 lines. Cargo.toml sets tracing release_max_level_info, so everything below info is compiled out of release, while USER_GUIDE.md tabulates what each level shows and book/src/architecture.md says debug is strictly more verbose than high, with no mention of a build. Measure what lifting the cap costs in generation time, then either lift it, or make the flag refuse or warn and correct every document. Records that advise --trace debug for root-causing need checking too. A test must fail if the levels collapse again.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.2`
  Status: `pending`
  Goal: `Check the non-goals chapter against what is actually delivered.`
  Acceptance: `book/src/non-goals.md says there is no coverage model and no gap analysis, no bundled oracle, no testbenches and that users run differential testing themselves. ANVIL ships coverage_gaps, coverage steering, a diff-sim column and modules_sequentially_equivalent, a bounded evaluator inside dedup. Read each non-goal against the code, then correct the chapter or the code, one claim at a time. The owner directive to do a systematic gap analysis also needs that sentence revisited, and CAPABILITY-BREADTH-EXPANSION.6 depends on it. The owner reviews this chapter, so the changes get surfaced.`
  Verification: `pending`
  Commit: `pending`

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
  Acceptance: `hunt_sweep.py runs 11 curated profiles, and a search of the records finds no random-knob or swarm campaign. Measure whether random feature subsets find what the profiles miss, comparing failure rates and classes over a stated budget, with the survey in .cache/scratch/capability-inventory/sota.md as a starting reference. Respect that any invalid config is a finding about validation rather than a tool bug.`
  Verification: `pending`
  Commit: `pending`

- ID: `TRUST-HARDENING.8`
  Status: `pending`
  Goal: `Check that synthesis preserves behaviour, not only that it finishes.`
  Acceptance: `Downstream gates ask whether a tool accepts the RTL. A synthesis tool that silently changes behaviour passes every one. A search of the records finds no RTL-versus-netlist equivalence check. Yosys own equiv and sat passes are installed, and on 2026-11-06 sat settled all 159 shift queries on three default modules with none reaching a 20 s limit. Build it as a tool-matrix column, state its bound, and plant a known mismatch as the control. This is the check most likely to find wrong-code bugs, which is the point of a generator like this. Read it against the bundled-oracle non-goal first, since it uses downstream tools and not ANVIL own evaluator.`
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

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `TRUST-HARDENING.1` | `pending` | **A measured defect:** a documented flag does nothing in the shipped build. |
| 2 | `TRUST-HARDENING.2` | `pending` | The chapter that says what ANVIL refuses, and it looks stale. |
| 3 | `TRUST-HARDENING.3` | `pending` | A wrong rewrite would be invisible to every current check. |
| 4 | `TRUST-HARDENING.4` | `pending` | Hand review already made two errors that a tool would not. |
| 5 | `TRUST-HARDENING.5` | `pending` | **62 days of silent failure.** |
| 6 | `TRUST-HARDENING.6` | `pending` | A promise with no owner until now. |
| 7 | `TRUST-HARDENING.7` | `pending` | No record of it anywhere, and it is cheap to try. |
| 8 | `TRUST-HARDENING.8` | `pending` | Accept-or-reject can never see a wrong-code bug. |
| 9 | `TRUST-HARDENING.9` | `pending` | An advertised tool with no recent reading. |
| 10 | `TRUST-HARDENING.10` | `pending` | Config space has 96 knobs and hand-written tests cover corners. |
| 11 | `TRUST-HARDENING.11` | `pending` | An unstated limit is a surprise waiting for a user. |
| 12 | `TRUST-HARDENING.12` | `pending` | Today's first `.4d` test passed without its fix. |
| 13 | `TRUST-HARDENING.13` | `pending` | A zero with no stated power proves little. |
| 14 | `TRUST-HARDENING.14` | `pending` | The failure is mine and it recurred. |
| 15 | `TRUST-HARDENING.15` | `pending` | Hygiene a production tool is expected to have. |
| 16 | `TRUST-HARDENING.16` | `pending` | A seed is a promise, and I have not seen it checked across platforms. |

## Decisions

- `2026-11-06`: **Defects first.** `.1` and `.2` are wrong today, and the rest are missing defenses.
- `2026-11-06`: **Each leaf confirms absence before building.** A keyword search of 114 trees can miss the words a tree actually uses.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |

## Changelog

- `2026-11-06`: Created from the owner's directive and from today's measured failures.
