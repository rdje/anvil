# VALIDATE-RULE-NEGATIVE-CONTROLS: an IR validation rule nothing can fire is a rule the emitter is entitled to trust and nobody guards

## Metadata

- Tree ID: `VALIDATE-RULE-NEGATIVE-CONTROLS`
- Status: `active`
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
  Status: `active`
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
  Status: `active`
  Goal: `Add direct rejection coverage where the measured validator results warrant it.`
  Children: `.2a` (casez fixture), `.2b` (remaining coverage groups)

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2a`
  Status: `done`
  Goal: `Guard the casez requirement for constant pattern and wildcard operands.`
  Acceptance: `Start from a valid casez module. Exercise a non-constant pattern and a non-constant wildcard independently while preserving the other constraints. Assert the exact rejection path and verify that the isolated control is now detected.`
  Verification: `2026-12-07. The two tests use the shared valid casez fixture and change one same-width operand independently. Both assert the exact constant-pattern and wildcard error. In the on-volume release control, all four tests pass with the guard active, including the valid fixture and runner registration. Both rejection tests report skipping check_gate_shape/GateArity/2 and fail when that return is disabled. The valid fixture and registration still pass. The production region is byte-identical to the prior commit. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.2a — cover casez constant operands`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.2b`
  Status: `pending`
  Goal: `Resolve the remaining unexercised and excluded validation checks by family.`
  Acceptance: `Split the measured set into bounded slices for references, hierarchy, memory and FSM shape, and gate shape. For each unresolved guard, add a focused rejection fixture or identify an independent check that covers the condition. For excluded structural branches, use direct rejection tests that preserve termination and bindings.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `VALIDATE-RULE-NEGATIVE-CONTROLS.1` | `done` | Visible sites accounted for with an unchanged baseline and exact witness replays. |
| 1.1 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1a` | `done` | 115 sites inventoried and the unchanged release library baseline passes. |
| 1.2 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1b` | `done` | Known detected and undetected controls reproduced in the isolated native runner. |
| 1.3 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1c` | `done` | 41 detected, 58 unexercised, 16 excluded. |
| 2.1 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2a` | `done` | Two direct tests independently detect the constant-pattern and wildcard guard. |
| 2.2 | `VALIDATE-RULE-NEGATIVE-CONTROLS.2b` | `pending` | Close other coverage gaps in bounded validator families. |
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

- Is the right remedy a test per surviving rule, or one property test over `validate` that
  asserts every rule rejects a constructed violation? The second scales with the rule set and the
  first does not — but the second needs a generator of violations, which may be harder than the
  rules it guards. `.1`'s measurement decides; it does not block the frontier.
- Does `validate_design`'s rule set belong in the same sweep as `validate`'s? They have different
  callers and different blast radii. `.1` states which it swept and why.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `.2a` | Compile the isolated release binary with the new direct validator tests and run the four-test subset with and without the selected casez return. | All four pass with the guard active. Both rejection tests fail and report the selected guard skip with it disabled. Registration and the valid fixture pass in both runs. |
| `2026-12-07` | `.1c` | Verify snapshot inputs, compare registration records, replay each selected witness and require its guard event and test outcome. | All 41 completed replays are detected. The 58 unexercised and 16 excluded sites are recorded individually by source location. |
| `2026-12-07` | `.1b` | Exact guarded source, native test-list parity, full unselected baseline, covered witness, unknown selector, valid casez fixture and full casez selection. | 42 of 100 guards reached. The covered witness fails as expected, the casez run passes, and the unknown selector is rejected. |
| `2026-12-07` | `.1a` | Inventory parser controls, unique site IDs, current casez location, 37 direct validator tests and one full library run with loopback. | 115 visible sites, including 100 first-cohort guards. The unchanged library passes 1180 tests with six ignored in 107.13 seconds. |
| `2026-08-30` | `VALIDATE-RULE-NEGATIVE-CONTROLS.0` | **The negative control itself, with its landing asserted first.** `perl -0777 -pi` gating the `CasezMux` constant-pattern check behind `if false &&`; `git --no-pager diff --stat -- src/ir/validate.rs` (**1 insertion, 1 deletion** — the mutation landed); `cargo test --lib`; restore from a pre-mutation copy; `git status --short` clean; `cargo check --all-targets`. | **The rule is invisible to the suite: 805 passed / 0 failed, identical to the unmutated baseline.** So the equivalence `UNUSED-BITS-OF-SIGNAL.4a3` relies on rests on a rule nothing demonstrates is load-bearing. Tree restored byte-for-byte; `cargo check` green afterwards. |

### Unexercised guards by source location

The line numbers refer to `src/ir/validate.rs` at `c93341a9`. Each
number names one distinct rejection site. The neighboring fixtures
explain nearby coverage. The initial library baseline reached none of
the listed rejection sites.
The casez constancy site at 1365 was subsequently covered by `.2a`.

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

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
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
