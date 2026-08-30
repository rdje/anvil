# COVERAGE-WINDOW-MARGIN: a fixed seed window is a margin nobody measured

## Metadata

- Tree ID: `COVERAGE-WINDOW-MARGIN`
- Status: `active`
- Roadmap lane: `Quality / signoff-grade emission — test-suite integrity`
- Created: `2026-08-31`
- Last updated: `2026-08-31`
- Owner: repo-local workflow (opened on a measured near-miss found while landing `POOL-INDEX-STALENESS.3`)

## Goal

`tests/pipeline.rs` samples **existence** properties over fixed windows of seeds — *"every
op in this category shows up somewhere in `0..N`"*. Each such window is a **margin**: the
distance between `N` and the worst seed at which the property actually first holds. None of
those margins is measured, declared, or watched, so a change that merely perturbs the RNG
stream can spend one and surface as a failure that **names the wrong cause**.

This tree owns the class: size it, decide which windows deserve a derivation, and decide
whether anything should watch a margin at all.

## The measurement that opened this tree

`POOL-INDEX-STALENESS.3` narrowed the dep-bearing picker's admissibility test, which changes
the candidate list and therefore every downstream draw. `cargo test` failed:

```
category reduce: expected to exercise {"red_and", "red_or", "red_xor"},
saw {"red_or", "red_xor"}
```

read at face value, an op the generator had stopped producing. Measured over 128 seeds in
both arms — the fix removed through `scripts/negative_control.sh` — with
`scripts/category_coverage_margin.py`:

| category | worst first-hit seed, pre-fix | landed |
| --- | --- | --- |
| `bitwise` / `arith` / `struct` / `shift` | 0 | 0 |
| `compare` | 14 | 14 |
| `reduce` | **26** | **38** |

The window was **32**. Nothing was lost: `red_and` fires on roughly **one seed in 64** at
those knobs and moved from seed 23 to seed 38. The category had been passing with **five
seeds of margin**, and no artifact in the repository recorded that.

## The population, measured `2026-08-31` on the landed tree

`tests/pipeline.rs` contains **50** `for seed in 0..<literal>u64` sweeps across **46** test
functions, in **11** distinct window sizes:

| window | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 20 | 32 | 40 | 64 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sweeps | 5 | 10 | 8 | 7 | 1 | 2 | 2 | 3 | 7 | 4 | 1 |

**Exactly one window in the file is not a literal** — `gate_categories_are_exercisable_end_to_end`'s
`SEED_WINDOW`, set to 128 from the table above by `POOL-INDEX-STALENESS.3` and carrying both
measured arms in a comment. It is the only one with a recorded derivation, and it is the one
that already failed.

**Not every sweep is a margin.** A sweep that asserts an *invariant* on each seed
(*"every generated module validates"*) has no margin at all — `N` is a sample size, and any
`N ≥ 1` is sound. A margin exists only where the sweep asserts that something **appears**
somewhere in the window. Separating those two populations is `.1`'s first job, and the count
above is deliberately the **whole** population rather than the interesting subset, because a
subset picked before the criterion is written is the criterion fitted to the answer.

## Non-Goals

- **Not a re-derivation of every window.** Measuring a margin costs a seed sweep per
  property; whether that is worth paying for a window of 4 is `.2`'s question, not an
  assumption this tree starts from.
- **Not a doctrine.** A margin is a property of *executing the generator*, which
  `DOCTRINE_ENFORCEMENT.md` §4(3)/(4) puts out of a check's reach. If something watches this
  class it will be an instrument at a named step, the shape `0109` records.
- **Not a change to what the tests assert.** The properties are right; only the sampling
  budget behind them is unexamined.

## Acceptance Criteria

- The population is **partitioned** by whether the sweep asserts an existence property (has
  a margin) or a per-seed invariant (has none), with the criterion written down before the
  split and the counts stated both ways.
- For every existence sweep, the worst first-hit seed is measured, so each window's margin is
  a number rather than an assumption.
- The treatment is ruled with refusals recorded — at least: derive every window from its
  measurement; derive only those below a stated margin threshold; leave them and add an
  instrument nothing runs; widen uniformly. The ruling states what it costs in wall-clock,
  because a widened window is only free on the **passing** path.
- Whether anything watches a margin is decided, and if nothing does, the accepted risk is
  stated in the same place as the decision.

## Task Tree

- ID: `COVERAGE-WINDOW-MARGIN`
  Status: `active`
  Goal: `Every fixed seed window in the test suite either has a measured margin or is known not to need one.`
  Children: `COVERAGE-WINDOW-MARGIN.0`, `COVERAGE-WINDOW-MARGIN.1`, `COVERAGE-WINDOW-MARGIN.2`

- ID: `COVERAGE-WINDOW-MARGIN.0`
  Status: `done`
  Goal: `Register this tree: 50 fixed seed windows sample existence properties with no recorded derivation, and the first one to be spent surfaced as a failure naming the wrong cause.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement that opened it is recorded with what it does and does not establish.`
  Verification: `DONE 2026-08-31. Registered from a near-miss measured while landing POOL-INDEX-STALENESS.3, which spent a five-seed margin nobody had written down and produced a failure that read as a lost generator capability. THE CLAIM IS BOUNDED: 50 sweeps, 46 test functions, 11 window sizes is the WHOLE population of for-seed-in-0..N literals in tests/pipeline.rs, re-derived on the landed tree at the moment of writing -- an earlier reading of 51 was taken BEFORE the same slice replaced one literal with a named constant, and is corrected additively at both sites that published it. What is NOT established: how many of the 50 assert an EXISTENCE property (the ones that have a margin at all) versus a per-seed invariant (which have none), and .1 owes that partition with its criterion written down first. The producer is scripts/category_coverage_margin.py, which parses the one test it was built for; generalizing that parse is .1's work. NO src/ CHANGE.`
  Commit: `this COVERAGE-WINDOW-MARGIN.0 commit`

- ID: `COVERAGE-WINDOW-MARGIN.1`
  Status: `pending`
  Goal: `Partition the 50 sweeps into existence-sampling and per-seed-invariant, then measure the worst first-hit seed for every member of the first set.`
  Acceptance: `THE CRITERION IS WRITTEN BEFORE THE SPLIT, because a criterion fitted after the counts are known is fitted to them. State it, then apply it, then report BOTH counts and the residue the criterion could not classify -- a sweep whose assertion is neither shape is a finding, not a rounding error. THEN MEASURE: for each existence sweep, the worst first-hit seed over a window well past its declared one, and its margin. A PRODUCER WITH A FLOOR: scripts/category_coverage_margin.py parses ONE test's config table today; extending it must keep the floors that caught its own first defect -- a config whose knobs put the bucket outside bucket_live measured 209 gates and zero comparisons while a "0 gates" floor passed cleanly. Every extracted config must be checked against --dump-config, and a sweep whose knobs cannot be derived is REPORTED, never guessed. DO NOT WIDEN ANY WINDOW IN THIS LEAF -- .2 rules the treatment on these numbers.`
  Verification: `pending`
  Commit: `pending`

- ID: `COVERAGE-WINDOW-MARGIN.2`
  Status: `pending`
  Goal: `Rule the treatment on .1's margins, with the refusals recorded.`
  Acceptance: `AT LEAST FOUR OPTIONS, and the leaf owes the enumeration: (i) derive every existence window from its measurement and carry the table in the test, as POOL-INDEX-STALENESS.3 did for one; (ii) derive only those whose measured margin is below a stated threshold, which needs the threshold derived rather than picked; (iii) leave the windows and add an instrument at a named step, the 0109 shape, accepting that nothing runs it between invocations; (iv) widen uniformly, which is the cheapest edit and the one that hides which windows were actually thin. THE COST ARGUMENT MUST BE MEASURED, NOT ASSERTED: a widened window is free on the PASSING path only where the sweep breaks out early, and a sweep that runs to completion pays every extra seed on every run -- so the ruling states, per option, what it costs the cargo test wall-clock that COMMIT.md step 1 pays. WHETHER ANYTHING WATCHES A MARGIN IS PART OF THE RULING, and if the answer is nothing, the accepted risk is stated beside the decision rather than left implied.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `COVERAGE-WINDOW-MARGIN.1` | `pending` | Partition the 50 sweeps, criterion first, then measure every existence window's worst first-hit seed. The one measured margin so far was **5 seeds** on a window of 32, and it was spent by a change that touched none of the code the test is about. |
| 2 | `COVERAGE-WINDOW-MARGIN.2` | `pending` | Rule the treatment on `.1`'s numbers, with the wall-clock cost of a widened window measured per option rather than asserted. |
| — | `COVERAGE-WINDOW-MARGIN.0` | `done` | **Registered `2026-08-31`.** 50 fixed windows, 46 test functions, 11 sizes, one derivation — and it is the window that already failed. |

## Decisions

- `2026-08-31` (`.0`): **A window is a margin, and a margin that nobody measured is spent
  without anyone noticing.** The failure this tree opens on did not report a thin sample; it
  reported `red_and` missing from a category, which is indistinguishable in the assertion's
  own output from the generator having lost the op. The `cargo test` oracle is the right
  place for a lost op to be caught and is structurally unable to tell the two apart — so the
  distinction needs a second measurement, not a louder assertion.
- `2026-08-31` (`.0`): **The population is stated whole, before the interesting subset is
  chosen.** 50 sweeps is every `for seed in 0..<literal>u64` in `tests/pipeline.rs`, not the
  subset that samples for existence. A subset picked before the criterion exists is the
  criterion fitted to the answer, which is the shape `0122` §(D) records in a different
  guise.
- `2026-08-31` (`.0`): **Fitting a window to the first passing value is refused in advance.**
  `POOL-INDEX-STALENESS.3` set `SEED_WINDOW` to 128 against a measured worst of 38 rather
  than to 39, on the reasoning [`0036`](../decisions/0036-readme-growth-cap-derivation.md)
  §(c) and [`0040`](../decisions/0040-overflow-destination-classification-and-the-unmeasured-axis.md)
  §(c) use to refuse fitting a cap to current size. Any treatment `.2` rules inherits that.

## Open Questions

- **Does a margin belong in the test, or beside it?** `SEED_WINDOW` carries its derivation as
  a comment, which cannot go stale silently only because a breach fails the test that holds
  it. A per-sweep table in one place would be easier to re-measure and easier to leave
  behind. `.2`'s question.
- **Is `tests/pipeline.rs` the whole universe?** The measurement above globs `tests/*.rs`
  and finds every literal window in `pipeline.rs` alone, but `src/` unit tests were not
  swept. The count is therefore a **lower bound** on the repository, stated as such.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-31` | `COVERAGE-WINDOW-MARGIN.0` | **Register the class, and re-derive its size at the moment of writing.** The population counted over the landed tree (`for seed in 0..<literal>u64` across `tests/*.rs`, attributed to its enclosing `fn`); `scripts/category_coverage_margin.py --self-test` (8/8); `scripts/check_doctrines.sh`. No `src/` change. | **50 sweeps, 46 test functions, 11 window sizes, one derivation.** The single derived window is the one that already failed. **An earlier reading of 51 was stale on arrival** — taken before the same slice replaced one literal with the named constant — and is corrected additively where it was published, rather than rewritten. What is measured is the population; what is **not** measured is how much of it samples for existence at all, which is `.1`'s partition and is deliberately left open rather than estimated here. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `COVERAGE-WINDOW-MARGIN.0` | `COVERAGE-WINDOW-MARGIN.0 — a fixed seed window is a margin, and nobody measured one` | Registers this tree from a near-miss measured while landing `POOL-INDEX-STALENESS.3`. Corrects the stale `51` additively at both sites that published it. **No `src/` change.** |

## Changelog

- `2026-08-31` (`.0`): **registered.** A coverage sweep's fixed seed window is a margin, and
  the first one this repository ever spent surfaced as a failure naming a lost generator
  capability rather than a thin sample. 50 such windows, 46 test functions, 11 sizes, and
  exactly one carries a derivation — the one that failed. The population is stated whole
  because the interesting subset cannot be chosen before `.1` writes the criterion down.
