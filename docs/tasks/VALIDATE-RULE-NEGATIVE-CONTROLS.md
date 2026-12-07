# VALIDATE-RULE-NEGATIVE-CONTROLS: an IR validation rule nothing can fire is a rule the emitter is entitled to trust and nobody guards

## Metadata

- Tree ID: `VALIDATE-RULE-NEGATIVE-CONTROLS`
- Status: `done`
- Roadmap lane: `Quality / gate quality — IR validation`
- Created: `2026-08-30`
- Last updated: `2026-12-07`
- Owner: repo-local workflow

## Goal

Know how many of `src/ir/validate.rs`'s rules survive their own negative control — that is,
how many can be **deleted outright with the whole library test suite still green** — and close
whatever that measurement shows is worth closing.

## The finding that opened this tree

Found `2026-08-30` while the owner asked whether `UNUSED-BITS-OF-SIGNAL.4a2`'s published
findings still held. One did not, and re-deriving it produced this one.

`.4a2` published that `scripts/dead_signal_attribution.py` approximates the emitter's static-fold
condition as *"operand 0 is a constant"*, which is **strictly weaker** than
`emit::sv::resolve_static_structured_gate` for `CasezMux` — whose arm patterns and wildcard masks
must be constants too — and that the tally *"could in principle over-count"*. **That is false.**
`src/ir/validate.rs` (the `CasezMux` arm, ~line 1024) rejects any module whose casez arm value or
wildcard is not a `Node::Constant`, so on any module that passes `validate` the two predicates are
**equivalent**, not merely in agreement. The gap is unreachable, and `.4a3`'s acceptance was
corrected accordingly.

**What replaces it is smaller, different, and measured.** The rule that closes the gap is
**untested**:

| Experiment (`2026-08-30`) | Result |
| --- | ---: |
| `cargo test --lib` on a clean tree | **805 passed, 0 failed** |
| `cargo test --lib` with the casez constant-pattern check disabled (`if false && !matches!(…)`) | **805 passed, 0 failed** |

Deleting the rule changes nothing any test can see. The only positive test in scope,
`accepts_casez_mux_with_constant_patterns`, asserts a **valid** module passes — which it does
either way. So the equivalence `.4a3` now relies on rests on a rule this repository cannot
demonstrate is load-bearing, and `src/emit/sv.rs`'s `render_casez_pattern` carries an
`unreachable!("casez patterns must be constant nodes")` that would become reachable if it were
ever relaxed.

**One rule is an instance, not a class**, and this repository's own discipline
(`UNUSED-BITS-OF-SIGNAL.1`: *a count is not a characterisation*) says measure the class before
sizing a remedy. That is `.1`, and it is deliberately not a fix.

## Non-Goals

- **Not a promise that every rule gets a negative test.** Some rules are structurally covered by
  a positive test on a neighbouring path; the measurement is what decides which are not, and the
  remedy is sized to what it finds.
- **Not a mutation-testing framework.** This repository already has
  [`scripts/negative_control.sh`](../../scripts/negative_control.sh) and decision
  [`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)'s carrier rule; the
  question is coverage of an existing instrument, not a new one.
- **Not a change to any validation rule's semantics.** Nothing here relaxes, tightens or
  re-scopes what `validate` accepts.

## Acceptance Criteria

- The population is characterised, not just counted: how many rules in `src/ir/validate.rs`
  survive deletion with `cargo test` green, which ones, and which are covered by a positive test
  on a neighbouring path rather than by their own.
- The measurement's own floor is asserted — a sweep that mutates nothing and reports a
  comfortable zero is the failure `TOOLBOX.md` §8 records, and it must fail loudly here.
- Whatever remedy is ruled is proportionate to the measurement and is recorded with its refused
  alternatives.
- The rule `UNUSED-BITS-OF-SIGNAL.4a3` now depends on — casez arm patterns are constants — is
  either guarded by a test or explicitly recorded as unguarded, with the consequence stated.

## Task Tree

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS`
  Status: `done`
  Goal: `Know which IR validation rules can be deleted with the test suite still green, and close what that measurement shows is worth closing.`
  Children: `VALIDATE-RULE-NEGATIVE-CONTROLS.0`, `VALIDATE-RULE-NEGATIVE-CONTROLS.1`, `VALIDATE-RULE-NEGATIVE-CONTROLS.2`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.0`
  Status: `done`
  Goal: `Register this tree: a validation rule UNUSED-BITS-OF-SIGNAL.4a3 now depends on was measured surviving its own deletion with 805 lib tests green, and no tree owned the class.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria; docs/TASK_TREE.md carries its row; and the finding is recorded with the experiment that produced it rather than as an assertion.`
  Verification: `DONE 2026-08-30. Registered on a MEASUREMENT, not a suspicion: src/ir/validate.rs was mutated in place (the CasezMux constant-pattern check gated behind `if false &&`), cargo test --lib run, and the tree restored from a pre-mutation copy with git status clean afterwards. Both runs report 805 passed / 0 failed / 2 ignored, so the rule is invisible to the suite. The mutation was verified to have LANDED before the run was believed -- git diff --stat showed 1 insertion, 1 deletion -- which is NEGATIVE-CONTROL-HARNESS leg 3 and the exact failure 0047 exists to catch: a substitution that does not match leaves the tree unchanged, the suite passes, and that is indistinguishable from a rule that IS covered. NO REMEDY IS WRITTEN HERE: one rule is an instance, and .1 measures the class first.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.0 — a rule the suite cannot see`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.1`
  Status: `done`
  Goal: `Measure the class: how many of src/ir/validate.rs's rules survive deletion with cargo test green, which ones, and which are covered only by a neighbouring positive test.`
  Children: `.1a` (inventory and baseline), `.1b` (isolated control runner), `.1c` (measure and interpret)
  Acceptance: `THE PRODUCER IS TRACKED AND FLOORED, or the number is a session observation. Sweep the rules mechanically -- each early-return / Err construction in validate() and validate_design() is a candidate -- and for each one assert THE MUTATION LANDED before reading the suite's verdict (0047, NEGATIVE-CONTROL-HARNESS leg 3): a substitution that matched nothing reports `survives` for a rule that is in fact covered, which inverts the finding. FLOOR ON THE DENOMINATOR: the sweep must fail loudly if it enumerates 0 rules or if the unmutated baseline is not green, which is TOOLBOX.md section 8's comfortable-zero failure and the one this measurement is most exposed to. REPORT PER RULE, NOT A TOTAL: `n of m rules survive` is a count, and UNUSED-BITS-OF-SIGNAL.1 established in this repository that a count is not a characterisation -- name each surviving rule and say whether a positive test on a neighbouring path already exercises the code it guards, because those need different remedies. IT MAY NOT: write a test for any rule in this leaf; propose a remedy before the class is sized; or run cargo test per rule without a stated wall-clock budget -- validate() carries dozens of rules and a full suite per mutation is measured in hours, so the leaf must either scope the suite (cargo test --lib) or scope the rule set, and SAY WHICH and why. VERIFY AT THE RESULT: the tracked sweep re-runs from a clean tree, leaves git status clean, and its self-test proves it can report BOTH outcomes on constructed input.`
  Verification: `2026-12-07. Measured the 115-site inventory using the full release baseline and isolated witness replays. The final cohort accounting is 41 detected, 58 unexercised and 16 excluded with stated reasons. The casez full-library control confirms the original gap at the current revision. The classified results are recorded below.`
  Commit: `Closed by VALIDATE-RULE-NEGATIVE-CONTROLS.1c — measure validator guard coverage`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.1a`
  Status: `done`
  Goal: `Enumerate the current validation checks and establish a timed native baseline.`
  Acceptance: `Read the entry points and local validators they call. Mechanically inventory actual Err constructions with stable test labels and source locations. Distinguish returns that can be bypassed in place from branches with a required binding or a different result contract. Prove a matching error is not silently dropped and use the exact library baseline to set the serial execution budget.`
  Verification: `2026-12-07. The inventory reads both validators and their local functions, ending before the unit test module. It finds 115 unique source sites, including 100 single-statement early returns, 11 else branches, two required-result lookups, one tail return and one tail expression. The casez constant-pattern check is check_gate_shape/GateArity/2, line 1365. Parser controls reject an empty inventory and distinguish nested expressions, string examples, the test module, binding branches, compound blocks and tail forms. The exact release direct-validator baseline is 37 passed. The full library baseline passes 1180 with six ignored in 107.13 seconds. Four socket tests in the first attempt were denied loopback by the sandbox; the unchanged suite passes when those binds are permitted. Verification uses one worker and stores outputs in repository-local scratch. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass. The site count is a census and carries no mutation verdicts.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.1a — inventory validator checks`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.1b`
  Status: `done`
  Goal: `Implement and verify a bounded test-only mutation runner.`
  Acceptance: `Use a repository-local scratch snapshot. Verify each selected guard is present and compiled before reading any verdict. Compare the unselected baseline with ordinary native tests and exercise one detected and one undetected mutation. Preserve the source checkout and report non-removable cases explicitly.`
  Verification: `2026-12-07. All 100 isolated guard markers are present exactly once in the compiled scratch source. The first instrumented baseline failed the path-isolation assertion because TMPDIR was the whole scratch checkout. The runner now creates a repository-local temporary directory beside ANVIL's sandbox. The same binary passes 1181 tests with six ignored in 95.13 seconds. Its test list matches all 1186 ordinary library test names plus the runner self-check. Forty-two guards are reached by 30 named tests. The known flop-ID guard is selected and skipped, and rejects_flop_id_mismatch fails. The valid casez fixture and the full library casez selection pass, with no casez guard reach event. The latter passes 1181 tests with six ignored in 95.67 seconds. The runner rejects an unregistered ID. Parser and rewrite controls, cargo check --all-targets, pinned hygiene and pinned mdBook pass. The tracked validator source and its tests are unchanged.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.1b — calibrate isolated controls`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.1c`
  Status: `done`
  Goal: `Measure individual rule coverage and characterize the surviving cases.`
  Acceptance: `Use the timed scope and checked runner. Record each result, the failing tests and whether a covered neighboring positive fixture exists. Keep remaining exclusions explicit and ground the remedy in the measured class.`
  Verification: `2026-12-07. Rechecked the calibrated source against all tracked Rust and Cargo inputs, then ran the exact baseline witness tests for each exercised guard. Every one of the 41 completed replays skips its selected return and causes a test failure. No completed replay survives. The first async-read cycle replay reached its 45-second bound; source inspection confirms the return terminates traversal of an active cycle. The final runner excludes that return and keeps its native witness in the record. Test output streams to on-volume logs. Fifty-eight guards are unexercised by the unmodified library suite and 16 are excluded from replay. The table identifies each unexercised site and the neighboring coverage where known. The source-location table matches all 58 sites. The parser and verdict controls, cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.1c — measure validator guard coverage`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2`
  Status: `done`
  Goal: `Add direct rejection coverage where the measured validator results warrant it.`
  Children: `.2a` (casez fixture), `.2b` (remaining coverage groups)

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2a`
  Status: `done`
  Goal: `Guard the casez requirement for constant pattern and wildcard operands.`
  Acceptance: `Start from a valid casez module. Exercise a non-constant pattern and a non-constant wildcard independently while preserving the other constraints. Assert the exact rejection path and verify that the isolated control is now detected.`
  Verification: `2026-12-07. The two tests use the shared valid casez fixture and change one same-width operand independently. Both assert the exact constant-pattern and wildcard error. In the on-volume release control, all four tests pass with the guard active, including the valid fixture and runner registration. Both rejection tests report skipping check_gate_shape/GateArity/2 and fail when that return is disabled. The valid fixture and registration still pass. The production region is byte-identical to the prior commit. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2a — cover casez constant operands`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b`
  Status: `done`
  Goal: `Resolve the remaining unexercised and excluded validation checks by family.`
  Children: `.2b.1` (scope), `.2b.2` (FSM row size), `.2b.3` (references and drives), `.2b.4` (memory), `.2b.5` (FSM shape), `.2b.6` (hierarchy), `.2b.7` (mux shapes), `.2b.11` (derived gate widths), `.2b.8` (remaining gate shapes), `.2b.9` (excluded sites), `.2b.10` (verification)

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.1`
  Status: `done`
  Goal: `Assign the remaining validator coverage work to exact checks and schedule the FSM row-size repair.`
  Acceptance: `Account for all 57 remaining single-return guards and 16 original exclusions. Give each fixture group a bounded scope. Verify the FSM row-size calculation and record the repair ahead of test-only groups.`
  Verification: `2026-12-07. Six fixture groups assign all 57 remaining unexercised returns disjointly using their historical source coordinates. The structural exclusions have their own leaf. Inspection of validate.rs, the public Fsm type and build_fsm_block confirms the unchecked arithmetic is reachable by a caller-built FSM and generated FSMs use selector widths of one or two. Both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.1 — scope validator follow-up`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.2`
  Status: `done`
  Goal: `Return a typed rejection when the FSM transition row size cannot be represented.`
  Acceptance: `A caller-built FSM can declare a selector width equal to usize::BITS and supply a matching selector signal and state-row count. The current row-size shift can overflow at this boundary. Use checked arithmetic and assert BadFsm at the boundary, retain the ordinary row-length verdict for the previous representable width and verify a valid narrow machine. Confirm generated FSMs remain valid through the existing pipeline and record the contract in the book.`
  Verification: `2026-12-07. The validator uses checked_shl to compute the row length and reports BadFsm when it cannot be represented. The overflow-checked native test passes with a valid one-bit selector, the row-length error at usize::BITS - 1 and the new typed error at usize::BITS. Both release pipeline FSM tests pass. Seed 3 with --fsm-prob 1 emits the same 1,391 bytes as the c0be49dc baseline and passes Verilator lint. The constant-output fixture also passes, confirming the corrected codebase description of allowed output roots. The inventory gains one binding branch and retains its 100 single-return guards. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.2 — check FSM row sizes`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.3`
  Status: `done`
  Goal: `Cover nine unresolved local references and drive checks.`
  Acceptance: `Exercise the gate operand, D and Q, three instance references, drive count and two encoded mux references at 347, 377, 400, 441, 449, 486, 751, 1140 and 1148. Mutate valid module or design fixtures and require exact errors from validate.`
  Verification: `2026-12-07. Five direct tests start from passing AND, flop, encoded mux and depth-one design fixtures. They require the exact rejection for a missing operand, a drive count of zero or two, undefined D and Q, undefined encoded selector and data references, instance slot mismatch, undefined input source and dangling instance output. The release validator subset passes all 45 tests. The production validator is byte-identical to fba5fe03. The book now states that a child output is optional, as demonstrated by accepts_design_with_unreferenced_child_output in the same subset. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.3 — test local IR references`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.4`
  Status: `done`
  Goal: `Cover three unresolved memory checks.`
  Acceptance: `Exercise the memory ID, positive address/data widths and memory read width at 500, 506 and 618 from a valid minimal memory fixture. Require the exact memory or read-node error.`
  Verification: `2026-12-07. Two new native tests reuse the existing valid simple-dual-port fixture. Wrong table ID, zero address width, zero data width and an incorrect read result each produce their exact typed error. The read test keeps the output port and its node at the same four-bit width, isolating the mismatch against the eight-bit memory word. The release ir::compact::tests::memory subset passes all five tests. Production memory compaction and validation are byte-identical to a52eaefd. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.4 — test memory shapes`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.5`
  Status: `done`
  Goal: `Cover thirteen unresolved FSM checks.`
  Acceptance: `Reuse valid Moore and Mealy fixtures to exercise 633, 639, 645, 657, 665, 673, 679, 686, 697, 707, 714, 720 and 737. Preserve preceding dimensions and references for each invalid field and assert the exact verdict.`
  Verification: `2026-12-07. Six new tests start from valid Moore or Mealy modules and isolate 12 assigned return sites. They check the FSM slot, zero states and widths, selector width, transition row count and targets, Moore and Mealy table shapes and values, and the exposed node width. The existing row-size regression also exercises the transition row-length rejection at historical line 673. All seven release rejects_fsm tests pass. Production validator bytes match 2600dcbf. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.5 — test FSM tables and widths`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.6`
  Status: `done`
  Goal: `Cover ten unresolved design hierarchy checks.`
  Acceptance: `Use coherent child and parent modules to isolate design naming, the top, profiles, phase-specific port requirements and binding/exposure contracts at 920, 927, 948, 957, 975, 1009, 1018, 1029, 1060 and 1068. Require exact errors from validate_design.`
  Verification: `2026-12-07. Six tests start from the passing depth-one design and require exact errors for a missing top, duplicate module names, mismatched planned input and output profiles, an incompatible portless instance, missing and duplicate child input bindings, input and output width mismatches, and duplicate output exposure. All 57 release validator tests pass. Production validator bytes match 935aac32. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.6 — test hierarchy guards`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.7`
  Status: `done`
  Goal: `Cover ten unresolved mux shape checks.`
  Acceptance: `Use passing mux, case and casez fixtures to isolate 1268, 1281, 1297, 1301, 1312, 1322, 1338, 1342, 1353 and 1375. Require the expected arity or width error with the intended operand index where present.`
  Verification: `2026-12-07. Three tests start from passing plain, case and casez muxes and exercise the ten assigned returns. The case mux test exceeds a two-bit selector's domain with five data arms. The casez test distinguishes incomplete triples, a zero-width selector, a wrong-width constant pattern or wildcard, and a wrong-width data arm. The assertions identify the gate, its operation and the exact operand or count. All 60 release validator tests pass. Production validator bytes match dd7db627. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.7 — test mux shapes`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.11`
  Status: `done`
  Goal: `Reject caller-built gates whose derived widths do not fit the public IR width type.`
  Acceptance: `Slice calculates hi-lo+1 and hi+1 as u32, Concat totals the operand widths as u32, and ForFold saturates trip_count*chunk_width. Node and GateOp accept caller-supplied u32 dimensions, so an input at the representational boundary can overflow or make an impossible packed shape appear valid. Exercise those boundary conditions via validate without allocating the represented payload, return a typed diagnostic, preserve the ordinary width errors and confirm neighboring valid shapes. Document the width contract and the disposition of the new validation branches.`
  Verification: `2026-12-07. The two native tests exercise four unrepresentable quantities and three neighboring representable shapes through validate. All cases report the expected verdict with overflow checking enabled. The two focused release pipeline tests pass across all configured construction routes. The seed-3 for-fold CLI sample matches the 2,180 bytes at 438fe752 and passes Verilator lint. The inventory gains four required-result sites and retains 100 single-return guards. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.11 — check derived gate widths`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.8`
  Status: `done`
  Goal: `Cover twelve unresolved non-mux gate shape checks.`
  Acceptance: `Exercise for-fold, reduction, bit-query, shift, resize, slice and concat sites 1391, 1394, 1402, 1411, 1460, 1473, 1494, 1508, 1514, 1517, 1526 and 1546. Verify each focused test exercises the intended predicate and error.`
  Verification: `2026-12-07. Five native tests exercise the twelve remaining returns using passing neighbors. They check the exact gate and error detail for for-fold count and widths, reduction result width, zero-width bit-query input, shift and resize operand counts, slice count and bounds and result width, and empty concat. All 67 release validator tests pass. Production source matches d186e64d. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.8 — test non-mux gate shapes`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.9`
  Status: `done`
  Goal: `Account for all excluded sites through their ordinary validators.`
  Acceptance: `Map each of the 16 original exclusions, the checked FSM row-size branch, and the four checked gate width calculations to an exact native witness or add the missing fixture. Preserve binding and traversal termination. Record any overlap where one error site delegates to a checked helper.`
  Verification: `2026-12-07. The direct-test table matches all 21 sites excluded by current inventory and replay rules. Four new passing fixtures exercise the seven gaps for memory owner, FSM selector and owner, child module and ports, and a cycle in the instance graph. The exact release subset passes all 14 named tests, including the two cycle checks with ordinary traversal. Both production Rust regions match fdc7a5c0. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.9 — test structural branches`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.10`
  Status: `done`
  Goal: `Verify the completed coverage repair.`
  Acceptance: `Run the current inventory, full library calibration and named witness replay once the fixtures land. Compare exact historical categories against the current guard roster, account for added and excluded checks, and investigate unexpected survival before closure. Run the pinned local CI gate and sync the book.`
  Verification: `2026-12-07. At 699a5090 the release coverage baseline passes 1,217 tests with six ignored, and 60 named tests exercise all 100 registered returns. Every one of the 99 replayed returns is detected, including all 41 previously detected returns and all 58 prior gaps. The two casez rejection tests identify the selected check independently, and the valid fixture passes. The 21 sites outside replay match the direct-test table, including four checked gate width calculations and one checked FSM row size added during the repair. The current inventory has 120 sites. The pinned local CI run passes 1,488 tests with zero failures and 36 ignored across 30 targets, all 15 repository checks, and mdBook build and tests.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.10 — verify validator coverage`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `VALIDATE-RULE-NEGATIVE-CONTROLS.1` | `done` | Visible sites accounted for with an unchanged baseline and exact witness replays. |
| 1.1 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1a` | `done` | 115 sites inventoried and the unchanged release library baseline passes. |
| 1.2 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1b` | `done` | Known detected and undetected controls reproduced in the isolated native runner. |
| 1.3 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1c` | `done` | 41 detected, 58 unexercised, 16 excluded. |
| 2.1 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2a` | `done` | Two direct tests independently detect the constant-pattern and wildcard guard. |
| 2.2.01 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.1` | `done` | All remaining checks have a bounded owner. |
| 2.2.02 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.2` | `done` | The validator returns `BadFsm` when the expected row length exceeds the integer range. |
| 2.2.03 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.3` | `done` | Five native tests exercise nine reference and drive guards. |
| 2.2.04 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.4` | `done` | Existing memory fixture verifies slot, dimension and read width rejection. |
| 2.2.05 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.5` | `done` | Seven passing FSM regressions exercise all 13 assigned guards. |
| 2.2.06 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.6` | `done` | Six depth-one design tests exercise all ten hierarchy guards. |
| 2.2.07 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.7` | `done` | Three native tests exercise all ten mux shape guards. |
| 2.2.08 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.11` | `done` | Unrepresentable derived widths return `GateWidthOverflow`. |
| 2.2.09 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.8` | `done` | Five native tests exercise the twelve assigned gate checks. |
| 2.2.10 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.9` | `done` | Four tests close the seven remaining gaps. All 21 sites map to passing direct tests. |
| 2.2.11 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.10` | `done` | All 99 supported returns detected and 21 other sites checked directly. |
| — | `VALIDATE-RULE-NEGATIVE-CONTROLS.0` | `done` | **Registered `2026-08-30` on a measured negative control**, not on a reading: 805 lib tests pass with the casez constant-pattern rule disabled, and the mutation was proved to have landed before the verdict was read. |

## Decisions

- `2026-08-30` (`.0`): **The tree is opened on the CLASS, not on the instance.** A single
  untested rule is repairable in one commit, and doing that would leave the question that
  matters — *how many others?* — unasked, which is the shape
  [`0119`](../decisions/0119-a-count-is-not-a-characterisation-and-the-population-is-mostly-dead-signals.md)
  named on a different subject. `.1` therefore measures and explicitly may not fix.
- `2026-08-30` (`.0`): **The instance is not repaired here either**, and that is deliberate
  rather than an omission: a test written now would be written against one rule's shape and would
  very likely be the wrong shape for the class `.1` is about to describe.

- `2026-12-07` (`.1a`): The first control cohort is the 100
  single-statement return guards. Each control can skip the one return
  and continue at that block boundary. The 15 other sites stay
  visible in the inventory. They include branches that establish
  bindings, two lookups using `?`, a required tail value and the
  hierarchy cycle return where continued traversal can recurse again.
  The `map_err` conversion that wraps an existing module error carries
  that verdict through the design API.
- `2026-12-07` (`.1a`): Use the full release library suite for the
  baseline, including the native validator tests. At the observed
  107.13 seconds, 100 full library runs alone would take almost three
  hours. The runner must record which named tests reach each guard in
  its unchanged run, first verify that the instrumented baseline
  passes, and exercise each reached guard against its witness tests.
  A guard with no observed caller is recorded as unexercised. An
  independently selected full-suite run checks the historical casez
  observation. If a branch is reached from an unidentified thread,
  measure it through the full library suite or report that evidence as
  incomplete. Allow up to 180 seconds per full run and 45 seconds per
  selected witness run, and keep timeout and build failures separate
  from observed test failures.

## Open Questions

- None. The inventory includes both validators. The repair uses direct
  fixtures grouped by contract, and the final run checks each eligible
  rejection against the tests that reach it.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.2b.10` | Run inventory self-tests, `--controls`, `--replay`, compare all historical site dispositions, and run pinned hygiene with tests, repository checks and pinned mdBook. | 99 of 99 eligible returns detected, including all 58 prior gaps. The 21 other sites match the direct tests. Local CI passes with 1,488 tests passed and 36 ignored. |
| `2026-12-07` | `.2b.9` | Compare the 21 current inventory IDs with the native-test table and run those exact 14 release tests. Run cargo check, pinned hygiene, mdBook and frontier checks. | All 14 pass, with exact matches for all named tests. Four new tests cover seven previously untested branches and preserve the ordinary binding and cycle checks. |
| `2026-12-07` | `.2b.8` | Run release `ir::validate::tests`, compare production bytes, run cargo check, pinned hygiene, pinned mdBook and both frontier checks. | All 67 pass. Five tests cover twelve assigned checks from passing gate fixtures. |
| `2026-12-07` | `.2b.11` | Run `derived_gate_widths`, the for-fold and selectable slice/concat release pipeline tests, byte-compare and lint the seed-3 sample, and run inventory, all-target, hygiene, mdBook and frontier checks. | Four invalid dimensions return the exact width error. Three representable boundaries pass. Both generated-circuit tests and the identical RTL sample pass their checks. |
| `2026-12-07` | `.2b.7` | Run release `ir::validate::tests`, compare production source bytes, run cargo check, pinned hygiene, pinned mdBook and both frontier checks. | All 60 pass. Three new tests exercise the ten assigned mux shape guards with exact counts and operand positions. |
| `2026-12-07` | `.2b.6` | Run release `ir::validate::tests`, compare production source bytes, run cargo check, pinned hygiene, pinned mdBook and both frontier checks. | All 57 tests pass. Six depth-one design tests isolate the ten assigned design errors with exact fields. |
| `2026-12-07` | `.2b.5` | Run release `ir::validate::tests::rejects_fsm`, compare production source bytes, run cargo check, pinned hygiene, pinned mdBook and both frontier checks. | Seven tests pass. Six new fixtures exercise 12 assigned returns and the existing boundary regression checks the remaining transition row-length return. |
| `2026-12-07` | `.2b.4` | Run release `ir::compact::tests::memory`, compare production source bytes, run cargo check, pinned hygiene, pinned mdBook and both frontier checks. | Five tests pass, exercising all three assigned guards and both zero dimensions independently. Production Rust is unchanged. |
| `2026-12-07` | `.2b.3` | Run the release `ir::validate::tests` subset, compare production source bytes, run cargo check, pinned hygiene, pinned mdBook and both frontier checks. | All 45 targeted tests pass. Five new tests exercise the nine assigned guards and check exact error fields. Production Rust is unchanged. |
| `2026-12-07` | `.2b.2` | Run the FSM row-size and constant-output unit tests, release pipeline `fsm_block` tests, seed-3 byte comparison and Verilator lint, validator inventory, cargo check, pinned hygiene and pinned mdBook. | All focused tests pass. The boundary returns the intended typed error, the sampled RTL is identical, and the inventory adds one binding branch. |
| `2026-12-07` | `.2b.1` | Check ownership against the historical site table, inspect FSM IR and generator dimensions, run both frontier checks. | Six fixture groups cover all 57 remaining returns. The 16 original exclusions and one discovered row-size repair have explicit owners. |
| `2026-12-07` | `.2a` | Compile the isolated release binary with the new direct validator tests and run the four-test subset with and without the selected casez return. | All four pass with the guard active. Both rejection tests fail and report the selected guard skip with it disabled. Registration and the valid fixture pass in both runs. |
| `2026-12-07` | `.1c` | Verify snapshot inputs, compare registration records, replay each selected witness and require its guard event and test outcome. | All 41 completed replays are detected. The 58 unexercised and 16 excluded sites are recorded individually by source location. |
| `2026-12-07` | `.1b` | Exact guarded source, native test-list parity, full unselected baseline, covered witness, unknown selector, valid casez fixture and full casez selection. | 42 of 100 guards reached. The covered witness fails as expected, the casez run passes, and the unknown selector is rejected. |
| `2026-12-07` | `.1a` | Inventory parser controls, unique site IDs, current casez location, 37 direct validator tests and one full library run with loopback. | 115 visible sites, including 100 first-cohort guards. The unchanged library passes 1180 tests with six ignored in 107.13 seconds. |
| `2026-08-30` | `VALIDATE-RULE-NEGATIVE-CONTROLS.0` | **The negative control itself, with its landing asserted first.** `perl -0777 -pi` gating the `CasezMux` constant-pattern check behind `if false &&`; `git --no-pager diff --stat -- src/ir/validate.rs` (**1 insertion, 1 deletion** — the mutation landed); `cargo test --lib`; restore from a pre-mutation copy; `git status --short` clean; `cargo check --all-targets`. | **The rule is invisible to the suite: 805 passed / 0 failed, identical to the unmutated baseline.** So the equivalence `UNUSED-BITS-OF-SIGNAL.4a3` relies on rests on a rule nothing demonstrates is load-bearing. Tree restored byte-for-byte; `cargo check` green afterwards. |

### Unexercised guards by source location

The line numbers refer to `src/ir/validate.rs` at `c93341a9`. Each
number names one distinct rejection site. The neighboring fixtures
explain nearby coverage. The initial library baseline reached none of
the listed rejection sites. The final replay detects every listed site.

| Lines | Rejection conditions | Neighboring fixture |
| --- | --- | --- |
| 347, 751 | Undefined gate operand and output drive count | `accepts_minimal_valid_module` validates an AND gate and its one output drive. |
| 377, 400 | Undefined flop D and Q | `validates_required_implicit_flop_controls` validates a flop with defined D and Q. |
| 441, 449, 486 | Instance slot and parent reference bounds | `accepts_valid_depth1_design` validates a child input binding and output exposure. |
| 500, 506, 618 | Memory ID, address/data widths and read width | `memory_leaf_roundtrips_validate_and_emit` validates a concrete memory and its read node. |
| 633, 639, 645, 657, 665, 673, 679, 686, 697, 707, 714, 720, 737 | FSM identity, dimensions, transition and output tables, and output node width | `fsm_leaf_roundtrips_validate_and_emit` and `build_fsm_block_is_mealy_when_knob_on` validate Moore and Mealy blocks. |
| 920, 927 | Unique module names and presence of the design top | `accepts_valid_depth1_design` validates two named modules with a defined top. |
| 948, 957 | Planned data-input and output widths | `instantiated_library_modules_keep_their_planned_flat_ports` validates planned interfaces. |
| 975 | Required interface of a portless child | `module_directives_cover_every_generated_definition` validates a design with a portless child. |
| 1009, 1018, 1029, 1060, 1068 | Duplicate or missing child bindings, duplicate exposure and input/output widths | `accepts_valid_depth1_design` and `validates_instance_width_parameter_bindings` exercise matching ports and resolved widths. |
| 1140, 1148 | Missing selector or data node for encoded flop mux | `assemble_flop_d_encoded_zero_default_top_is_mux` checks the constructor shape. The direct undefined-reference test uses one-hot form. |
| 1268, 1281 | Mux arity and data arm width | `comb_mux_block_produces_valid_output` validates generated mux cones. |
| 1297, 1301, 1312, 1322 | Case mux arm count, selector and data widths | `accepts_case_mux_with_explicit_default_domain` validates the matching widths and explicit default. |
| 1338, 1342, 1353, 1365, 1375 | Casez arity, selector and pattern widths, pattern constancy and data width | `accepts_casez_mux_with_constant_patterns` validates a constant-pattern fixture. |
| 1391, 1394, 1402, 1411 | For-fold operand count, trip count and source/result widths | `accepts_for_fold_with_packed_source` validates the packed source. |
| 1460 | Reduction output width | `extended_logic_gate_shapes_check_arity_and_width` accepts a one-bit reduction result and checks a neighboring arity error. |
| 1473 | Zero-width bit-query input | `bit_query_gates_check_arity_and_natural_result_width` exercises valid input widths and other shape checks. |
| 1494, 1508 | Shift and signed resize arity | `signed_gate_shapes_check_arity_and_width` passes valid signed shift and resize fixtures. |
| 1514, 1517, 1526 | Slice arity and bounds/result width | `rejects_slice_out_of_bounds` reaches the separate source-width guard. The slice-and-concat integration test exercises valid generation. |
| 1546 | Empty concat | `accepts_concat_variadic_replicate` validates a nonempty concat. |

The excluded binding branches are at 374, 385, 464, 568, 605,
651, 731, 838, 967, 1002 and 1053. Required-result lookups are
at 861 and 889. The tail expression at 865 supplies the result of
its helper. The async-read and hierarchy cycle returns at 807 and
1093 terminate traversal.

### Direct tests for sites outside the automated replay

The table uses the current inventory IDs. The two cycle checks retain
their ordinary traversal, and the branch tests use the required values
and bindings supplied by local fixtures.

| Site | Native test |
| --- | --- |
| `validate/FlopMissingD/1` | `ir::validate::tests::rejects_flop_missing_d` |
| `validate/UndefinedFlopNode/2` | `emit::sv::tests::emits_distinct_reset_kinds_and_clock_only_flops` checks the undefined enable. |
| `validate/DanglingFlopQ/1` | `ir::validate::tests::rejects_dangling_flopq_node` |
| `validate/UndefinedMemoryNode/1` | `ir::compact::tests::byte_write_memory_validates_data_and_mask_widths` checks the undefined byte-enable node. |
| `validate/DanglingMemRead/1` | `ir::compact::tests::memory_validation_rejects_read_of_unknown_memory` |
| `validate/UndefinedFsmSel/1` | `ir::validate::tests::rejects_undefined_fsm_selector_and_output_owner` checks the selector case. |
| `validate/BadFsm/5` | `ir::validate::tests::rejects_fsm_transition_row_size_outside_host_range` checks `usize::BITS`. |
| `validate/DanglingFsmOut/1` | `ir::validate::tests::rejects_undefined_fsm_selector_and_output_owner` checks the owner case. |
| `validate_async_read_paths/AsyncReadCycle/1` | `ir::compact::tests::async_memory_read_rejects_address_feedback_between_edges` |
| `validate_flop_controls/FlopDomainOutOfBounds/1` | `ir::validate::tests::rejects_bad_used_domain_indices_and_control_inputs` checks the domain index. |
| `validate_flop_control_port/MissingFlopControlPort/1` | `ir::validate::tests::validates_required_implicit_flop_controls` checks absent clock or reset controls. |
| `validate_flop_control_port/InvalidFlopControlPort/1` | `ir::validate::tests::rejects_bad_used_domain_indices_and_control_inputs` checks an invalid clock and reset input. |
| `validate_width_parameter_binding/UnknownChildParameter/1` | `ir::validate::tests::validates_instance_width_parameter_bindings` checks an unmatched parameter. |
| `validate_design/UnknownChildModule/1` | `ir::validate::tests::rejects_design_with_unknown_child_or_ports` checks the module reference. |
| `validate_design/UnknownChildInputPort/1` | `ir::validate::tests::rejects_design_with_unknown_child_or_ports` checks the input binding. |
| `validate_design/UnknownChildOutputPort/1` | `ir::validate::tests::rejects_design_with_unknown_child_or_ports` checks the output exposure. |
| `dfs/CyclicHierarchy/1` | `ir::validate::tests::rejects_design_with_an_instance_cycle` |
| `check_gate_shape/width_overflow/1` | `ir::validate::tests::derived_gate_widths_reject_unrepresentable_sizes` checks the for-fold source. |
| `check_gate_shape/width_overflow/2` | `ir::validate::tests::derived_gate_widths_reject_unrepresentable_sizes` checks the slice result. |
| `check_gate_shape/width_overflow/3` | `ir::validate::tests::derived_gate_widths_reject_unrepresentable_sizes` checks the slice source. |
| `check_gate_shape/width_overflow/4` | `ir::validate::tests::derived_gate_widths_reject_unrepresentable_sizes` checks the concat sum. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.2b.10` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.10 — verify validator coverage` | Compare the historical and current measurements, record full local CI and close the tree. |
| `.2b.9` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.9 — test structural branches` | Cover missing bindings and cyclic instantiation, and identify all direct tests for this group. |
| `.2b.8` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.8 — test non-mux gate shapes` | Cover the remaining gate size, count and index errors. |
| `.2b.11` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.11 — check derived gate widths` | Use checked arithmetic for slice, concat and for-fold dimensions. |
| `.2b.7` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.7 — test mux shapes` | Isolate plain, case and casez width and count checks. Record the adjacent derived-width repair. |
| `.2b.6` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.6 — test hierarchy guards` | Cover design names, planned widths, portless instances, bindings and exposures. |
| `.2b.5` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.5 — test FSM tables and widths` | Exercise FSM dimensions, table shapes, values, and node widths. |
| `.2b.4` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.4 — test memory shapes` | Use the existing memory fixture to verify slot, dimension and read width errors. |
| `.2b.3` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.3 — test local IR references` | Exercise undefined node references, instance bounds and drive cardinality using passing fixtures. |
| `.2b.2` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.2 — check FSM row sizes` | Reject unrepresentable transition row lengths through the existing `BadFsm` error. |
| `.2b.1` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b.1 — scope validator follow-up` | Schedule the FSM row-size repair, fixture groups and deferred verification. |
| `.2a` | `VALIDATE-RULE-NEGATIVE-CONTROLS.2a — cover casez constant operands` | Verify each operand independently and keep the valid casez fixture as a control. |
| `.1c` | `VALIDATE-RULE-NEGATIVE-CONTROLS.1c — measure validator guard coverage` | Replay named witnesses, record the termination exclusion and schedule direct coverage fixes. |
| `.1b` | `VALIDATE-RULE-NEGATIVE-CONTROLS.1b — calibrate isolated controls` | Verify runtime selection and test witnesses in scratch without changing the validator in the checkout. |
| `.1a` | `VALIDATE-RULE-NEGATIVE-CONTROLS.1a — inventory validator checks` | Add the source inventory, measure the native baseline and scope the isolated runner. |
| `VALIDATE-RULE-NEGATIVE-CONTROLS.0` | `VALIDATE-RULE-NEGATIVE-CONTROLS.0 — a rule the suite cannot see` | Registers the tree; corrects `UNUSED-BITS-OF-SIGNAL.4a3`'s acceptance, whose constraint was published on the falsified reading. |

## Changelog

- `2026-08-30`: Created task tree, on an owner challenge to `UNUSED-BITS-OF-SIGNAL.4a2`'s
  published findings. The finding as published (*the instrument could over-count*) was
  **falsified** — `ir::validate` closes the gap — and re-deriving it produced this one: the rule
  that closes it survives its own deletion with the library suite green.
