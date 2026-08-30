# VALIDATE-RULE-NEGATIVE-CONTROLS: an IR validation rule nothing can fire is a rule the emitter is entitled to trust and nobody guards

## Metadata

- Tree ID: `VALIDATE-RULE-NEGATIVE-CONTROLS`
- Status: `active`
- Roadmap lane: `Quality / gate quality — IR validation`
- Created: `2026-08-30`
- Last updated: `2026-08-30`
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
  Children: `VALIDATE-RULE-NEGATIVE-CONTROLS.0`, `VALIDATE-RULE-NEGATIVE-CONTROLS.1`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.0`
  Status: `done`
  Goal: `Register this tree: a validation rule UNUSED-BITS-OF-SIGNAL.4a3 now depends on was measured surviving its own deletion with 805 lib tests green, and no tree owned the class.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria; docs/TASK_TREE.md carries its row; and the finding is recorded with the experiment that produced it rather than as an assertion.`
  Verification: `DONE 2026-08-30. Registered on a MEASUREMENT, not a suspicion: src/ir/validate.rs was mutated in place (the CasezMux constant-pattern check gated behind `if false &&`), cargo test --lib run, and the tree restored from a pre-mutation copy with git status clean afterwards. Both runs report 805 passed / 0 failed / 2 ignored, so the rule is invisible to the suite. The mutation was verified to have LANDED before the run was believed -- git diff --stat showed 1 insertion, 1 deletion -- which is NEGATIVE-CONTROL-HARNESS leg 3 and the exact failure 0047 exists to catch: a substitution that does not match leaves the tree unchanged, the suite passes, and that is indistinguishable from a rule that IS covered. NO REMEDY IS WRITTEN HERE: one rule is an instance, and .1 measures the class first.`
  Commit: `VALIDATE-RULE-NEGATIVE-CONTROLS.0 — a rule the suite cannot see`

- ID: `VALIDATE-RULE-NEGATIVE-CONTROLS.1`
  Status: `pending`
  Goal: `Measure the class: how many of src/ir/validate.rs's rules survive deletion with cargo test green, which ones, and which are covered only by a neighbouring positive test.`
  Acceptance: `THE PRODUCER IS TRACKED AND FLOORED, or the number is a session observation. Sweep the rules mechanically -- each early-return / Err construction in validate() and validate_design() is a candidate -- and for each one assert THE MUTATION LANDED before reading the suite's verdict (0047, NEGATIVE-CONTROL-HARNESS leg 3): a substitution that matched nothing reports `survives` for a rule that is in fact covered, which inverts the finding. FLOOR ON THE DENOMINATOR: the sweep must fail loudly if it enumerates 0 rules or if the unmutated baseline is not green, which is TOOLBOX.md section 8's comfortable-zero failure and the one this measurement is most exposed to. REPORT PER RULE, NOT A TOTAL: `n of m rules survive` is a count, and UNUSED-BITS-OF-SIGNAL.1 established in this repository that a count is not a characterisation -- name each surviving rule and say whether a positive test on a neighbouring path already exercises the code it guards, because those need different remedies. IT MAY NOT: write a test for any rule in this leaf; propose a remedy before the class is sized; or run cargo test per rule without a stated wall-clock budget -- validate() carries dozens of rules and a full suite per mutation is measured in hours, so the leaf must either scope the suite (cargo test --lib) or scope the rule set, and SAY WHICH and why. VERIFY AT THE RESULT: the tracked sweep re-runs from a clean tree, leaves git status clean, and its self-test proves it can report BOTH outcomes on constructed input.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `VALIDATE-RULE-NEGATIVE-CONTROLS.1` | `pending` | Measure the class before any remedy is sized. One rule is an instance; the tree's whole acceptance turns on how many others behave the same way, and the sweep's own floor is the part most likely to go wrong. |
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
| `2026-08-30` | `VALIDATE-RULE-NEGATIVE-CONTROLS.0` | **The negative control itself, with its landing asserted first.** `perl -0777 -pi` gating the `CasezMux` constant-pattern check behind `if false &&`; `git --no-pager diff --stat -- src/ir/validate.rs` (**1 insertion, 1 deletion** — the mutation landed); `cargo test --lib`; restore from a pre-mutation copy; `git status --short` clean; `cargo check --all-targets`. | **The rule is invisible to the suite: 805 passed / 0 failed, identical to the unmutated baseline.** So the equivalence `UNUSED-BITS-OF-SIGNAL.4a3` relies on rests on a rule nothing demonstrates is load-bearing. Tree restored byte-for-byte; `cargo check` green afterwards. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `VALIDATE-RULE-NEGATIVE-CONTROLS.0` | `VALIDATE-RULE-NEGATIVE-CONTROLS.0 — a rule the suite cannot see` | Registers the tree; corrects `UNUSED-BITS-OF-SIGNAL.4a3`'s acceptance, whose constraint was published on the falsified reading. |

## Changelog

- `2026-08-30`: Created task tree, on an owner challenge to `UNUSED-BITS-OF-SIGNAL.4a2`'s
  published findings. The finding as published (*the instrument could over-count*) was
  **falsified** — `ir::validate` closes the gap — and re-deriving it produced this one: the rule
  that closes it survives its own deletion with the library suite green.
