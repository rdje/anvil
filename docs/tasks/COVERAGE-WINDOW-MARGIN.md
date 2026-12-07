# COVERAGE-WINDOW-MARGIN: a fixed seed window is a margin nobody measured

## Metadata

- Tree ID: `COVERAGE-WINDOW-MARGIN`
- Status: `done`
- Roadmap lane: `Quality / signoff-grade emission — test-suite integrity`
- Created: `2026-08-31`
- Last updated: `2026-12-07`
- Owner: repo-local workflow (opened on a measured near-miss found while landing `POOL-INDEX-STALENESS.3`)

## Goal

`tests/pipeline.rs` samples **existence** properties over fixed windows of seeds — *"every
op in this category shows up somewhere in `0..N`"*. Each such window is a **margin**: the
distance between `N` and the worst seed at which the property actually first holds. The
original tests left those margins unmeasured, so a change that merely perturbs the RNG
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

**[CORRECTED `2026-08-31` at `.1a`, additively — it is TWO, not one.** `steering_shifts_motif_category_construct_distribution` declares `const SEEDS: u64 = 24` and sweeps `0..SEEDS`, at `tests/pipeline.rs:8124`. **The second half of the sentence survives**: `SEEDS` carries no derivation, so `SEED_WINDOW` really is the only window with one. The count was wrong because the producer that took it keyed on `0..<literal>u64`, which is what `.0` said it counted — a scope stated honestly and then read as the population. **And the population itself is 56, not 50**: `for seed in 0..W` over every tracked `*.rs` finds 52 in `tests/pipeline.rs` and **4 more in `src/`** unit tests, which `.0`'s own Open Questions predicted was a lower bound.]**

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
  Status: `done`
  Goal: `Every fixed seed window in the test suite either has a measured margin or is known not to need one.`
  Children: `COVERAGE-WINDOW-MARGIN.0`, `COVERAGE-WINDOW-MARGIN.1`, `COVERAGE-WINDOW-MARGIN.2`, `COVERAGE-WINDOW-MARGIN.3`, `COVERAGE-WINDOW-MARGIN.4`, `COVERAGE-WINDOW-MARGIN.5`

- ID: `COVERAGE-WINDOW-MARGIN.0`
  Status: `done`
  Goal: `Register this tree: 50 fixed seed windows sample existence properties with no recorded derivation, and the first one to be spent surfaced as a failure naming the wrong cause.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria, docs/TASK_TREE.md carries its row, and the measurement that opened it is recorded with what it does and does not establish.`
  Verification: `DONE 2026-08-31. Registered from a near-miss measured while landing POOL-INDEX-STALENESS.3, which spent a five-seed margin nobody had written down and produced a failure that read as a lost generator capability. THE CLAIM IS BOUNDED: 50 sweeps, 46 test functions, 11 window sizes is the WHOLE population of for-seed-in-0..N literals in tests/pipeline.rs, re-derived on the landed tree at the moment of writing -- an earlier reading of 51 was taken BEFORE the same slice replaced one literal with a named constant, and is corrected additively at both sites that published it. What is NOT established: how many of the 50 assert an EXISTENCE property (the ones that have a margin at all) versus a per-seed invariant (which have none), and .1 owes that partition with its criterion written down first. The producer is scripts/category_coverage_margin.py, which parses the one test it was built for; generalizing that parse is .1's work. NO src/ CHANGE.`
  Commit: `this COVERAGE-WINDOW-MARGIN.0 commit`

- ID: `COVERAGE-WINDOW-MARGIN.1`
  Status: `done`
  Goal: `Partition the 50 sweeps into existence-sampling and per-seed-invariant, then measure the worst first-hit seed for every member of the first set.`
  Children: `COVERAGE-WINDOW-MARGIN.1a`, `COVERAGE-WINDOW-MARGIN.1b`
  Acceptance: `THE CRITERION IS WRITTEN BEFORE THE SPLIT, because a criterion fitted after the counts are known is fitted to them. State it, then apply it, then report BOTH counts and the residue the criterion could not classify -- a sweep whose assertion is neither shape is a finding, not a rounding error. THEN MEASURE: for each existence sweep, the worst first-hit seed over a window well past its declared one, and its margin. A PRODUCER WITH A FLOOR: scripts/category_coverage_margin.py parses ONE test's config table today; extending it must keep the floors that caught its own first defect -- a config whose knobs put the bucket outside bucket_live measured 209 gates and zero comparisons while a "0 gates" floor passed cleanly. Every extracted config must be checked against --dump-config, and a sweep whose knobs cannot be derived is REPORTED, never guessed. DO NOT WIDEN ANY WINDOW IN THIS LEAF -- .2 rules the treatment on these numbers.`
  Verification: `SPLIT 2026-08-31, before the measurement, on a dependency rather than on size. The partition is a READING deliverable and the measurement is an INSTRUMENT one -- docs/TASK_TREE.md's Splitting Rules name design and diagnostics as independently reviewable -- and the second depends entirely on the first: measuring the worst first-hit seed of a sweep that has no margin is wasted, and .1's own acceptance calls the partition its FIRST job. The split is forced rather than chosen: .1a's first act moved the denominator, from 50 sweeps in one file to 56 over four, so the population .1b must measure was not the population .1 was written against. .1a takes the criterion, the producer and the partition; .1b takes the worst first-hit seed of every EXISTENCE window it names.`
  Commit: `Split at COVERAGE-WINDOW-MARGIN.1a. Closed by COVERAGE-WINDOW-MARGIN.4 — classify actual Rust sweep assertions`

- ID: `COVERAGE-WINDOW-MARGIN.1a`
  Status: `done`
  Goal: `Write the criterion first, then partition every fixed seed window by whether it has a margin at all.`
  Acceptance: `THE CRITERION IS WRITTEN BEFORE THE SPLIT, and it lives in the producer's own docstring so a reader cannot get the partition without it. Report BOTH counts and the residue the criterion could not classify -- a sweep whose assertion is neither shape is a FINDING, not a rounding error. THE UNIVERSE IS DECLARED, NOT ASSUMED: .0 counted for-seed-in-0..literal-u64 in tests/pipeline.rs and said so, and its own Open Questions recorded that src/ unit tests were unswept and the count was a LOWER BOUND, so this leaf closes that bound. A NAMED WINDOW IS RESOLVED, NEVER GUESSED, and an unresolvable one is REPORTED. DO NOT MEASURE ANY MARGIN HERE and do not widen any window -- .1b measures, .2 rules.`
  Verification: `DONE 2026-08-31. THE CRITERION WAS WRITTEN BEFORE ANY COUNT and is the docstring of scripts/seed_window_partition.py: an assertion AFTER the loop over accumulated state is EXISTENCE (N is a budget, shrink it and the test can fail with the generator unchanged); assertions only INSIDE the loop are INVARIANT (N is a sample size, any N >= 1 is sound); a post-loop assertion that is not existential is a THIRD bucket, reported and never forced. One refinement fixed in advance so it could not be tuned later: a sweep asserting BOTH is classified by its POST-LOOP assertion, because that is the one a small N can starve. THE POPULATION IS 56, NOT 50: for-seed-in-0..W over every tracked *.rs gives 52 in tests/pipeline.rs and 4 in src/ unit tests. TWO named windows, both RESOLVED from their own const: SEEDS = 24 and SEED_WINDOW = 128 -- so .0's exactly one window is not a literal is FALSE and is corrected additively, while its second half survives, since SEEDS carries no derivation. MECHANICAL PARTITION: 23 EXISTENCE (41.1 percent) - 25 INVARIANT (44.6) - 4 THIRD (7.1) - 4 UNCLASSIFIED (7.1) - 0 with no assertion. THE FOUR UNCLASSIFIED ARE RULED BY READING AND THEY ARE A FOURTH SHAPE THE CRITERION DID NOT NAME: a post-loop threshold that is a FUNCTION OF N. total_parameterized >= strategies.len() * 6, total_mem >= strategies.len() * 6 and checked >= strategies.len() * factorizations.len() * 4 are SATURATING -- both sides shrink with N, so nothing can be starved and they are invariants written as counts; projected * 2 >= total is a FRACTION and joins the statistical bucket. RULED TOTALS: 23 have a margin, 28 do not, 5 are statistical. THE PRODUCER IS NOT TUNED TO REPRODUCE THAT RULING, deliberately -- the mechanical numbers stand as emitted and the ruling is recorded here, which is the report-a-population-and-rule-by-reading shape INSTRUMENT-CATALOGUE-MEMBERSHIP.1 uses. THREE DEFECTS THIS LEAF FOUND IN ITSELF, ALL BY RUNNING IT, AND EACH FIXED ONLY BECAUSE IT WAS PROVABLE WITHOUT THE COUNTS. (1) ATTRIBUTION: the criterion says enclosing #[test] fn and the code took the innermost fn, so two inner helpers that RETURN their counts to the asserting test read as asserts nothing at all -- a finding that was an artefact. (2) A WORD-BOUNDARY BUG: the existential pattern was \b(...|> 0\b|...), and \b before an alternative starting with > can never hold, because the character before > is a space and > is non-word. It could not match total_fires > 0 for a purely structural reason -- demonstrated on the literal string, with no count involved -- and fixing it moved 9 sweeps out of the residue. (3) SCOPE: four #[test] fns hold TWO sweeps each, so a region running to the end of the test swallowed the second loop and read its in-loop assertions as the first loop's post-loop ones. The after-region now ends at the next sweep, and the COST IS STATED: a test accumulating in both loops and asserting once at the very end has its first sweep truncated away from that assertion and lands in the residue, to be ruled by reading. CHECKS RUN: python3 scripts/seed_window_partition.py --self-test 11/11, including a LIVE floor that a zero population is a broken extractor and that every live window resolves; the partition itself; cargo check --all-targets; scripts/check_doctrines.sh; scripts/frontier_integrity.py; scripts/index_frontier_agreement.py. NO src/ CHANGE and NO WINDOW WIDENED.`
  Commit: `this COVERAGE-WINDOW-MARGIN.1a commit`

- ID: `COVERAGE-WINDOW-MARGIN.1b`
  Status: `done`
  Goal: `Measure the worst first-hit seed, and therefore the margin, of every EXISTENCE window .1a named.`
  Acceptance: `THE SUBJECT IS THE 23 EXISTENCE SWEEPS AND NOTHING ELSE -- the 28 with no margin and the 5 statistical ones are out of scope by .1a's ruling, and re-including one would be measuring a quantity that is not defined for it. FOR EACH: the worst seed at which the property the sweep samples for FIRST holds, measured over a window well past the declared one, and the margin that follows. A PRODUCER WITH A FLOOR: scripts/category_coverage_margin.py parses ONE test's config table today and its floors are what caught its own first defect -- a config whose knobs put the bucket outside bucket_live measured 209 gates and zero comparisons while a 0 gates floor passed cleanly. Extending it must keep that: every extracted config is checked against anvil --dump-config, and a sweep whose knobs cannot be derived is REPORTED, never guessed. THE COST IS REAL AND IS PART OF THE PLAN: this builds a release binary and shells out per seed per property, so the leaf states its wall-clock and may run the 23 in batches, but it may not silently sample a subset -- an unmeasured sweep is reported as unmeasured. DO NOT WIDEN ANY WINDOW: .2 rules the treatment on these numbers.`
  Children: `.1b.1` (gate-category sweep), `.1b.2` (remaining recorded sweeps)
  Verification: `2026-12-07. Run the same partition against 827a239c and 7935940a. The mechanical total changed from 56 to 61. All 23 existence rows keep the same file, test function and declared window. The five additional unclassified rows are outside this leaf's historical population. Split the implementation at the existing gate-category probe so its effective-config check and result can land and be used by the remaining measurements. All 23 historical entries are accounted for. Twenty-two have a measured existence condition, including the positive controls of two paired comparisons. The forced packed-struct loop requires success in every sample. Reclassification of the probe output is owned by .4.`
  Commit: `Closed by COVERAGE-WINDOW-MARGIN.1b.2b.2b — measure native seed sweeps`

- ID: `COVERAGE-WINDOW-MARGIN.1b.1`
  Status: `done`
  Goal: `Measure the gate-category window from the current test's effective config.`
  Acceptance: `Read the category configs and expected operations from gate_categories_are_exercisable_end_to_end. Reject unsupported config expressions and check each reconstructed config with anvil --dump-config before generation. Preserve the existing coverage floors and verify a deliberately different category config is rejected or measured exactly. Run the six category cases through the declared window and a longer bound. Record worst first-hit seeds, margin, and elapsed time. Keep the test's window and the remaining 22 sweeps separate.`
  Verification: `2026-12-07. The category probe reads all literal overrides, both widths and each expected-operation list from the test, then checks the exact effective config through the live CLI. Eleven parser controls pass, including changed weights and probabilities, unsupported expressions, duplicate names and the empty bucket. The real CLI echoes a changed gate weight of 9 and flop probability of 0.25. A planted effective-seed mismatch is rejected before generation. At 7935940a, --seeds 128 and --seeds 256 finish in 0.286 s and 0.265 s on this host. Both traverse the same 58 seeds in total, stopping as soon as each category is covered. For the declared window of 128, arith, bitwise, shift and struct finish at seed zero with margin 127, compare at 14 with margin 113, and reduce at 38 with margin 89. There are no missing operations. The native category test, partition controls and pinned book pass.`
  Commit: `COVERAGE-WINDOW-MARGIN.1b.1 — verify category seed margins`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2`
  Status: `done`
  Goal: `Measure the other 22 existence sweeps in the historical population.`
  Acceptance: `Use the historical partition's file and test-function identity to match every sweep. Record each measured window and any sweep whose exact configuration or condition cannot be observed. Keep the per-sweep floors and avoid changing the test windows.`
  Children: `.1b.2a` (coefficient and shift probes), `.1b.2b` (remaining 19 sweeps)
  Verification: `2026-12-07. The 22 remaining test identities match the historical cohort. Separate the three local emitted-shape tests from the more varied predicates so each measurement can check its configuration and observable directly.`
  Commit: `Closed by COVERAGE-WINDOW-MARGIN.1b.2b.2b — measure native seed sweeps`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2a`
  Status: `done`
  Goal: `Measure the coefficient, constant shift and variable shift existence windows.`
  Acceptance: `Use the test's seed window and reconstruct each literal Config without guessing. Check the exact effective config through the live CLI, including the deprecated GraphFirst alias. Measure the same RTL predicates as the tests, including the variable shift's independent IR fact. Check first hits through the declared and extended bounds, keep the windows unchanged, and run the three native tests.`
  Verification: `2026-12-07. The instrument reads each test's literal config and seed loop and round-trips the graph-first strategy through the real CLI. The coefficient, constant-shift and variable-shift tests all complete at seed zero with margins of 15, 31 and 31. Declared runs at 16, 32 and 32 seeds and extended runs at 32, 64 and 64 seeds give the same reports. Each pair takes 0.072, 0.212 and 0.016 s on this host. The variable-shift probe requires both the IR metric and emitted RTL, and its control omits each condition in turn. The current native constant-shift text predicate accepts a literal on the left of a variable shift. An independent RHS check on the seed-zero artifact confirms a real constant amount, so the first-hit result stands. The native tests, all 13 probe controls and pinned book pass. The false positive is owned by .3 and the 19 other sweeps by .1b.2b.`
  Commit: `COVERAGE-WINDOW-MARGIN.1b.2a — measure coefficient and shift windows`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2b`
  Status: `done`
  Goal: `Account for the remaining 19 existence sweeps after coefficient and shift coverage.`
  Acceptance: `Keep every remaining historical test in the measurement record. Split by the actual conditions and reachable configuration surfaces as needed. Record a precise reason for each unmeasured condition and preserve the declared windows.`
  Children: `.1b.2b.1` (current counter probes), `.1b.2b.2` (remaining 15 sweeps)
  Verification: `2026-12-07. Extract the four default-config existence tests with native CLI metrics first. The remaining 15 tests retain their current source and windows.`
  Commit: `Closed by COVERAGE-WINDOW-MARGIN.1b.2b.2b — measure native seed sweeps`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2b.1`
  Status: `done`
  Goal: `Measure the constant-fold, peephole, compaction and knob-attempt windows.`
  Acceptance: `Use each native test's default config, seed bound, metric field or expected knob list. Check the effective CLI config. Measure the first positive counter or the last first-hit knob attempt. Preserve the native per-seed and aggregate invariants, exercise the native tests, and record the 40, 40, 40 and 20 seed windows alongside the measured margins.`
  Verification: `2026-12-07. The exact test configs round-trip through the release CLI. All three native counters and each of the 15 expected knob attempt counters are positive at seed zero. The declared bounds of 40, 40, 40 and 20 leave margins of 39, 39, 39 and 19. Their doubled bounds reproduce the same results. The four pairs took 0.128, 0.155, 0.153 and 0.139 seconds locally. All four native tests pass across their original windows. All 16 probe controls and the category, motif and counter modes pass. cargo check --all-targets, pinned hygiene and pinned mdBook pass. Refreshed the seed-42 book example from the live CLI, which measures 637/2134, 49/272 and 81/161 for sharing, coefficient and combinational mux encoding. The older example came from the April 17 rollout of the counters. No generator code or roadmap phase labels changed.`
  Commit: `COVERAGE-WINDOW-MARGIN.1b.2b.1 — measure counter seed margins`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2b.2`
  Status: `done`
  Goal: `Measure the remaining 15 historically registered existence sweeps.`
  Acceptance: `Read the real test condition and config for each sweep. Separate native-only predicates and compare against live CLI data where the surfaces match. Account for all 15 and describe any unmet measurement dependency.`
  Children: `.1b.2b.2a` (five hierarchy sweeps), `.1b.2b.2b` (ten other sweeps)
  Verification: `2026-12-07. The five hierarchy tests have one positive design-metric condition per strategy and validate the graph in each sampled seed. The other ten require further RTL or IR checks, or measure aggregate conditions rather than independent first hits.`
  Commit: `Closed by COVERAGE-WINDOW-MARGIN.1b.2b.2b — measure native seed sweeps`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2b.2a`
  Status: `done`
  Goal: `Measure the four hierarchy route and one parent-local-flop existence sweeps.`
  Acceptance: `Read the strategy lists, literal configs, seed bounds and positive metric guards from the native tests. Echo the effective CLI config for all 20 test/strategy cases. Measure first hits at declared and doubled bounds. Run all five native tests for the graph validity and metric consistency assertions they enforce. Preserve every window.`
  Verification: `2026-12-07. The first CLI replay raised Extra data because hierarchy mode emits a design metrics object followed by per-module objects on stderr. A seed-zero sequential sibling-route replay emitted one design record and three module records. The probe now decodes that sequence in order and rejects malformed streams. All 20 test/strategy cases echo their exact config and reach their target at seed zero for bounds of 32 and 64, yielding margins of 31. Both bounds for all cases took 2.430 seconds together on this host. All five native tests and 20 probe controls pass. Existing category, motif and counter results are unchanged. cargo check --all-targets, pinned hygiene and pinned mdBook pass. The native windows and generator behavior are unchanged.`
  Commit: `COVERAGE-WINDOW-MARGIN.1b.2b.2a — measure hierarchy seed margins`

- ID: `COVERAGE-WINDOW-MARGIN.1b.2b.2b`
  Status: `done`
  Goal: `Account for the remaining ten source, surface and cross-config sweeps.`
  Acceptance: `Measure independent first hits using the same native predicates where available. Account for fixed-sample conditions and aggregate comparisons explicitly, with a precise record of any unmeasured condition.`
  Verification: `2026-12-07. The ten exact native tests pass in the checkout and at both bounds in two isolated replays from c853c134. All 20 observation streams match between replays. The final replay uses the locked dependencies and takes 2.548 seconds total at declared bounds and 4.681 seconds at doubled bounds, excluding the build. The release CLI echoes the extracted settings for slice and concat, aggregates, FSM presence and width overrides in all four strategy selections. The native-sweep table records the first hits, full-window conditions and paired reductions. Changed-bound and changed-predicate controls reject stale observation points. cargo check --all-targets, pinned hygiene, pinned mdBook and both task frontier checks pass. No checkout test window or generator code changes.`
  Commit: `COVERAGE-WINDOW-MARGIN.1b.2b.2b — measure native seed sweeps`

- ID: `COVERAGE-WINDOW-MARGIN.2`
  Status: `done`
  Goal: `Rule the treatment on .1's margins, with the refusals recorded.`
  Acceptance: `AT LEAST FOUR OPTIONS, and the leaf owes the enumeration: (i) derive every existence window from its measurement and carry the table in the test, as POOL-INDEX-STALENESS.3 did for one; (ii) derive only those whose measured margin is below a stated threshold, which needs the threshold derived rather than picked; (iii) leave the windows and add an instrument at a named step, the 0109 shape, accepting that nothing runs it between invocations; (iv) widen uniformly, which is the cheapest edit and the one that hides which windows were actually thin. THE COST ARGUMENT MUST BE MEASURED, NOT ASSERTED: a widened window is free on the PASSING path only where the sweep breaks out early, and a sweep that runs to completion pays every extra seed on every run -- so the ruling states, per option, what it costs the cargo test wall-clock that COMMIT.md step 1 pays. WHETHER ANYTHING WATCHES A MARGIN IS PART OF THE RULING, and if the answer is nothing, the accepted risk is stated beside the decision rather than left implied.`
  Verification: `2026-12-07. Measured four window options against the same 23 historically registered tests in a scratch release build. All 12 timed runs pass. The declared median is 10.608 seconds and uniform doubling is 17.672 seconds. Both focused FSM changes add samples and their wall-clock ranges overlap the declared range. Retain the native test windows and use the coverage probe at COMMIT.md step 1 when a coverage assertion fails. Accept that the remaining slack can shift during passing changes between probe runs. The decision below records the other options, timings and test work. The category, motif, counter and hierarchy CLI probes pass at bound 256 and take 0.298, 0.200, 0.294 and 1.173 seconds on this host. Pinned hygiene and mdBook pass.`
  Commit: `COVERAGE-WINDOW-MARGIN.2 — keep measured seed windows`

- ID: `COVERAGE-WINDOW-MARGIN.3`
  Status: `done`
  Goal: `Require a literal shift amount in the constant-shift test and its measurement.`
  Acceptance: `The current test sees a shift operator and a hexadecimal token anywhere on the same line. The harmless control assign shl_0 = 4'h1 << i_0; passes even though the RHS is a signal. Seed zero of the real test contains a literal shift amount, so the .1b.2a measurement is sound. Check the RHS in both the native test and the diagnostic. Exercise the false-positive control and a real constant-RHS control. Keep the 32-seed test window and normal generation behavior.`
  Verification: `2026-12-07. The old textual predicate accepted the variable amount in assign shl_0 = 4'h1 << i_0;. Both the Rust test and Python diagnostic now require a complete sized hexadecimal or binary literal after the shift. Both reject a left-only literal and a compound amount, and accept the two literal radices. The two native shift tests and all 14 probe controls pass. The three motif first hits remain seed zero and the declared windows are 16, 32 and 32. cargo check --all-targets, pinned hygiene and pinned mdBook pass. Only the test and measurement change.`
  Commit: `COVERAGE-WINDOW-MARGIN.3 — check the right operand of shifts`

- ID: `COVERAGE-WINDOW-MARGIN.4`
  Status: `done`
  Goal: `Correct the partition probe's Rust block boundaries and mixed assertion classification.`
  Acceptance: `Reproduce the packed-aggregate false existence classification caused by braces in format strings. Prove the loop closes after the per-seed assertions and classify its all-samples count accordingly. Distinguish the non-vacuity floor from the paired reduction clauses in both static-fold comparisons. Re-derive the population, compare each changed classification with the source, and preserve the original historical census as a dated measurement.`
  Verification: `2026-12-07. The packed-aggregate forced-on loop at tests/pipeline.rs:9160 formerly closed at 9227 in the probe, 19 lines before its actual close. Braces in format strings pulled an in-loop sv.contains check into the post-loop region. Masking comments and literals preserves offsets and reaches the actual close at 9246. Per-assertion parsing separates fixed integer floors, accumulated-set equality, scaled counts and paired comparisons. Both fold comparisons preserve their positive control under mixed classification. The before/after comparison at ec345a5d has the same 61 keys and resolved bounds over seven files. Eighteen labels change. Five unclassified become existence, four unclassified become third, one existence becomes third, five existence become mixed and three third become mixed. Each change was checked against its Rust assertions. The result is 22 existence, 25 invariant, eight mixed and six third. The historical table remains the record of the original census. All 20 controls pass. cargo check --all-targets, pinned hygiene, pinned mdBook and both frontier checks pass. No Rust tests or windows changed.`
  Commit: `COVERAGE-WINDOW-MARGIN.4 — classify actual Rust sweep assertions`

- ID: `COVERAGE-WINDOW-MARGIN.5`
  Status: `done`
  Goal: `Account for first-hit components outside the historical measurement cohort.`
  Acceptance: `Read the three known-bit proofs, the wide-port IR test and the memory-control route test before measuring their fixed coverage floors. For the state, hierarchy and emission steering comparisons, measure only independent non-vacuity conditions and retain the whole-window rate checks. Use exact native inputs or report an unavailable measurement dependency. Do not change the existing windows.`
  Children: `.5a` (three steering floors), `.5b` (five native coverage floors)
  Verification: `2026-12-07. The repaired partition identifies five existence sweeps that were previously unclassified and three steering comparison sweeps with independent coverage floors. This follow-up owns those eight recognized components outside the 23-entry historical cohort.`
  Commit: `Closed by COVERAGE-WINDOW-MARGIN.5b — measure native proof coverage floors`

- ID: `COVERAGE-WINDOW-MARGIN.5a`
  Status: `done`
  Goal: `Measure the independent coverage floors in the state, hierarchy and emission steering tests.`
  Acceptance: `Use each test's native config, steering arms and live metric counters. Compare the effective CLI config. Read hierarchy attempts from the top module record, and count only the emission category's knobs in the emission sweep. Report first prefixes at declared and doubled bounds. Run each native test to retain its full-window rate comparison.`
  Verification: `2026-12-07. Extracted the three native configs, category weights and hierarchy knob list, and verified all eight effective configs with anvil --dump-config. Read hierarchy attempts from the design's top-module metrics. The ten emission KnobId entries agree with the CLI category totals at seed zero in all three emission arms. State (unsteered, 4x), hierarchy (unsteered, 3x, 0.05x) and emission (unsteered, 2x, 0.15x) reach all measured floors at seed zero. State windows 40/80 leave 39 seeds, hierarchy 12/24 leaves 11, and emission 8/16 leaves 7 in the declared windows. Unsteered emission records 6796 attempts at seed zero versus the required >100. CLI whole-window inequalities pass at both bounds and all three native tests pass at their original bounds. Combined declared rates are 0.154569 to 0.598505 for state and 0.399113 to 0.798118 or 0.059971 for emission. Each hierarchy knob passes both directions. The book's seed-42 hierarchy example still reports zero of five unsteered and five of five steered. No generator or native test changed.`
  Commit: `COVERAGE-WINDOW-MARGIN.5a — measure steering coverage floors`

- ID: `COVERAGE-WINDOW-MARGIN.5b`
  Status: `done`
  Goal: `Measure five native proof and integration coverage floors.`
  Acceptance: `Use the three known-bit tests and the wide-port and memory-control tests directly. Read the actual fixed counts and preserve each per-sample assertion. Report the first prefix reaching all relevant floors and the measured bounds.`
  Verification: `2026-12-07. Measured each seed's contribution in the exact native tests from an isolated committed snapshot. Retained all proof and integration assertions and paired each declared bound with twice that bound. The first prefixes coincide in every replay. The exhaustive known-bit floors reach seed 17 of 24 and the sequential flop proof reaches seed 26 of 64. Hierarchy proof bit-level floors reach seed 3 of 5; the fixed requirement of 15 sampled designs uses all five. Both variants of the wide-port IR driver reach their two-design floor at seeds 2 and 1 of 16. The memory-control sweep reaches all four floors at seed 1 of 48. All six native entry points pass in the unchanged checkout and at both replay bounds. The build used locked dependencies. cargo check --all-targets, pinned hygiene, pinned mdBook and both task frontier checks pass. No native test or product behavior changed.`
  Commit: `COVERAGE-WINDOW-MARGIN.5b — measure native proof coverage floors`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `COVERAGE-WINDOW-MARGIN.1` | `done` | Original partition recorded and every entry of its 23-sweep measurement cohort examined. |
| — | `COVERAGE-WINDOW-MARGIN.1a` | `done` | **Landed `2026-08-31`.** Criterion written first, then the partition: **56** sweeps over 4 files — **23 EXISTENCE** (have a margin) · **25 INVARIANT** · **4 statistical** · **4 unclassified**, the last ruled by reading into 3 *saturating* and 1 *fraction*, a **fourth shape** the criterion did not name. Ruled: **23 have a margin, 28 do not, 5 are statistical**. |
| — | `COVERAGE-WINDOW-MARGIN.1b` | `done` | All 23 historical entries accounted for against their actual predicates. |
| 1.1 | `COVERAGE-WINDOW-MARGIN.1b.1` | `done` | All six exact configs reproduce the recorded first-hit seeds. |
| — | `COVERAGE-WINDOW-MARGIN.1b.2` | `done` | Accounted for the remaining 22 windows in the historical registration. |
| 1.2.1 | `COVERAGE-WINDOW-MARGIN.1b.2a` | `done` | All three motifs first appear at seed zero. |
| 1.2.1.5 | `COVERAGE-WINDOW-MARGIN.3` | `done` | The test and diagnostic require a complete literal shift amount. |
| — | `COVERAGE-WINDOW-MARGIN.1b.2b` | `done` | The other 19 windows are covered by CLI and native replay. |
| 1.2.2.1 | `COVERAGE-WINDOW-MARGIN.1b.2b.1` | `done` | All three counters and all 15 knob attempt counters first register at seed zero. |
| — | `COVERAGE-WINDOW-MARGIN.1b.2b.2` | `done` | Five hierarchy tests and ten native tests accounted for. |
| 1.2.2.2.1 | `COVERAGE-WINDOW-MARGIN.1b.2b.2a` | `done` | All 20 test and strategy pairs reach their target at seed zero. |
| 1.2.2.2.2 | `COVERAGE-WINDOW-MARGIN.1b.2b.2b` | `done` | Ten native tests pass at both bounds and all 23 historical entries are accounted for. |
| 1.2.3 | `COVERAGE-WINDOW-MARGIN.4` | `done` | Same 61 sweep identities and bounds, with 18 corrected classifications. |
| 2 | `COVERAGE-WINDOW-MARGIN.2` | `done` | Retain declared bounds and use the probes during coverage failure diagnosis. |
| — | `COVERAGE-WINDOW-MARGIN.5` | `done` | All eight newly recognized first-hit components accounted for. |
| 3.1 | `COVERAGE-WINDOW-MARGIN.5a` | `done` | All three steering coverage floors reached at seed zero and all rate comparisons pass. |
| 3.2 | `COVERAGE-WINDOW-MARGIN.5b` | `done` | Five native sweeps and both wide-port driver variants pass at both bounds. |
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

### Treatment of the historical windows

The timed cohort is the 21 integration tests and two library tests
identified in the historical registration. Run the exact test filters
serially in a release scratch build. Change only the selected seed
bounds between profiles. The timing excludes compilation and includes
both test executables. A declared-bound warm-up precedes three
measured runs per profile in rotated order. All 12 measured runs pass.

| Option | Bounds used in the timing run | Median and observed range |
| --- | --- | --- |
| Derive every existence bound | Use the larger of the declared bound and twice the first-hit prefix length. Only the two FSM fixtures expand, from six to ten seeds. | 10.303 s (9.868–10.471 s) |
| Enlarge only the thinnest bounds | Require one spare seed after a one-seed shift, so margins below two qualify. The two FSM fixtures expand from six to twelve. | 10.632 s (10.175–10.960 s) |
| Keep the bounds and use the probe in diagnosis | All declared bounds. A failing coverage check triggers the matching probe at commit workflow step 1. | 10.608 s (9.726–10.856 s) |
| Widen the original cohort uniformly | Double the bounds of all 23 originally registered sweeps. | 17.672 s (17.349–17.988 s) |

The two FSM-only profiles add 80 and 120 seed cases, respectively.
Their timing ranges overlap the declared case. In the uniformly doubled
profile, ten loops exit at the same first-hit seed. The other 13 loops
run their full bounds and add 572 seed cases. The median rises by
7.064 seconds for the selected tests.

Keep the declared bounds. A first-hit-derived rule ties the test to a
specific set of observed draws. The thin-window option would change two
fixtures that share the same encoding selection and still has no bound
on future seed drift. Uniform widening adds work to passing suites,
including the full-window parts of tests that also have a first-hit
condition. The existing derived 128-seed category window keeps
its rationale and measured coverage.

The ordinary tests still check their declared properties. The probes
run during diagnosis when a coverage assertion fails, as documented
in [commit workflow](../../COMMIT.md#when-to-run-this-workflow).
The remaining risk is that slack can narrow during a passing change
before the next probe invocation.

## Open Questions

Resolved on `2026-12-07`. The treatment keeps margins beside the tests
and uses the probes on demand. The current census covers 61 sweeps over
seven Rust files.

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

### Native sweep observations

The native replay keeps each test's predicates and configurations in a
scratch copy. It compares the declared and doubled bounds. All ten
tests pass at both bounds. The table gives a first-hit margin for each
existence condition and reports the separate obligations alongside it.

| Native test | Declared seeds | First hit and margin | Other observations |
| --- | ---: | --- | --- |
| Slice and concat | 64 | Both at 0 in all four strategy selections. Margin 63. | Each strategy stops after its first seed at both bounds. |
| Forced packed struct | 6 | Full-window projection invariant. | All 24 forced samples project at the declared bound and all 48 at the doubled bound. The default-off assertions also pass. |
| Packed array | 12 | Array at 0. Margin 11. | 41 of 48 samples at the declared bound and 85 of 96 at the doubled bound. |
| Forced FSM and encodings | 6 | Gray at 0, OneHot at 2, Binary at 4. Margin 1 for the encoding set. | All 24 forced samples construct an FSM at the declared bound and all 48 at the doubled bound. |
| FSM template and opacity | 6 | Gray at 0, OneHot at 2, Binary at 4. Margin 1 for the encoding set. | The template and opacity assertions cover 96 and 192 designs across the strategy and factorization selections. |
| Width overrides | 4 | Four distinct widths already appear at 0. Margin 3 for the two-width threshold. | Every instance override and its emitted value are checked. |
| Foldable structured-gate reduction | 8 | Positive control at 0. Control margin 7. | Cumulative comparison is 159 to 0 at the declared bound and 335 to 0 at the doubled bound. |
| Static-fold counter reduction | 8 | Positive control at 0. Control margin 7. | Cumulative comparison is 159 to 0 at the declared bound and 335 to 0 at the doubled bound. |
| Emitter and static-fold counter agree | 8 | Structured and folded gates at 0. Margin 7. | 159 of 487 and 335 of 949 structured gates fold. The emitter-text count agrees with the metrics across all cases. |
| Direct builders and constant selectors | 8 | Positive control at 0. Margin 7. | The controls have 218 and 404 constant decision operands. Every raised-knob case has zero. |

Both paired reduction checks require the cumulative inequality in
addition to a positive control. Their control margins describe the
non-vacuity condition. The packed struct count scales with sample count
and requires projection on every forced sample.

### Current proof and integration floors

The replay sums each configuration's contributions up to the same seed
index and unions the gate-operation labels in the exhaustive proof.
The first prefixes below agree at both bounds. The specialized
wide-port sweep is one helper used by two test entry points.

| Floor | Declared and replay bounds | Last first hit | Declared margin |
| --- | --- | ---: | ---: |
| Exhaustive known bits, gate, known-gate, checked-bit and operation counts | 24 and 48 | 17 | 6 |
| Flop facts, touched flops, wholly fixed flops and checked bits | 64 and 128 | 26 | 37 |
| Hierarchical known bits, checked, gained and instance-output bits | 5 and 10 | 3 | 1 |
| Hierarchical proof, 15 tested designs across three configs | 5 and 10 | 4 | 0 |
| Wide-port stimulus, clocked IR path, two qualifying modules | 16 and 32 | 2 | 13 |
| Wide-port stimulus, combinational IR path, two qualifying modules | 16 and 32 | 1 | 14 |
| Hierarchical memory, children, direct controls, helper controls and routed write data | 48 and 96 | 1 | 46 |

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.5b` | Per-seed native observations in all six test entry points at declared and doubled bounds. | All assertions pass and all first prefixes agree. The hierarchy proof's design count occupies the whole original window. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.5a` | Exact config echoes for eight steering arms, CLI metrics at declared and doubled bounds, emission category totals, three native tests and the book's seed-42 example. | State, hierarchy and emission first reach their floors at seed zero. The measured margins are 39, 11 and 7. Both window sizes preserve all tested rate inequalities. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.2` | Warmed serial release timings, 23 exact test filters, four profiles run three times, diagnostic CLI modes and pinned mdBook. | All profiles pass. Uniform doubling adds 7.064 seconds to the selected-test median. Retained the original bounds and documented when to run diagnostics. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.4` | 20 positive and negative probe controls, before/after identity and bound comparison, and source review of 18 changed labels. | The packed-struct count is recognized as full-sample, and paired comparisons retain their independent non-vacuity floors. The census remains 61 and now reports four populated buckets. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.1b.2b.2b` | Ten checkout tests, 20 native result streams reproduced in isolated replays, CLI cross-checks, two observation-anchor controls, pinned lint and book. | All ten tests pass at both bounds. FSM encoding coverage has a one-seed margin in both tests. The full-sample packed struct count and paired reductions are reported by their actual conditions. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.1b.2b.2a` | Five native tests, 20 probe controls, both hierarchy bounds, exact config echoes, JSON result and regression runs of the three older probe modes. | Seed zero satisfies all 20 hierarchy metric conditions. The probe reads the actual design-and-module metrics stream. Thirteen of 23 historical existence sweeps have been measured. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.1b.2b.1` | Four native tests, all 16 probe controls, category/motif/counter commands, exact config echoes and declared versus doubled bounds. | Seed zero satisfies each measured counter condition. The native tests continue to enforce their full-window properties. Eight of the 23 historical existence sweeps have now been measured. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.3` | Native shift tests, controls for both literal radices and two false positives, 64-seed motif probe, `cargo check --all-targets`, pinned hygiene and book. | All focused checks pass. The old false positive is rejected and all three first hits and seed windows remain the same. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.1b.2a` | Exact test config round trips, declared and doubled seed bounds, native motif tests, probe controls, independent literal shift RHS check and pinned mdBook. | Three windows measured at seed zero with margins 15, 31 and 31. The textual false-positive control is scheduled under `.3`. |
| `2026-12-07` | `COVERAGE-WINDOW-MARGIN.1b.1` | Both probe self-tests, altered and mismatching live config controls, 128 and 256 seed bounds, native category test and pinned mdBook. | The probe checks the effective config and reproduces all six first hits. Compare and reduce leave margins of 113 and 89 seeds. The other four leave 127 each. |
| `2026-08-31` | `COVERAGE-WINDOW-MARGIN.1a` | **Write the criterion, then apply it — and re-derive the population first.** `python3 scripts/seed_window_partition.py --self-test` (**11 rows**, two of them against the LIVE tree); the partition itself; `cargo check --all-targets`; `bash scripts/check_doctrines.sh`; `scripts/frontier_integrity.py`; `scripts/index_frontier_agreement.py`. No `src/` change, **no window widened**. | **56 sweeps over 4 files, not 50 over 1** — `for seed in 0..W` over every tracked `*.rs` finds **52** in `tests/pipeline.rs` and **4** in `src/`, closing the lower bound `.0`'s own Open Questions predicted. **Two named windows, not one** (`SEEDS = 24`, `SEED_WINDOW = 128`), both resolved from their own `const` — `.0`'s *exactly one* is corrected additively, while its second half survives because `SEEDS` carries no derivation. **Mechanical partition: 23 EXISTENCE · 25 INVARIANT · 4 statistical · 4 unclassified · 0 assertion-free.** The four unclassified are **a fourth shape the criterion did not name** — a post-loop threshold that is a *function of `N`*, where both sides shrink together — ruled by reading into **3 saturating** invariants written as counts and **1 fraction**. **Ruled totals: 23 have a margin, 28 do not, 5 are statistical**, and the producer is deliberately **not** tuned to reproduce that ruling. **Three defects found by running it**, each fixed only because it was provable without the counts: innermost-`fn` attribution against a criterion that says `#[test] fn`; a `\b` before an alternation branch beginning with `>`, which cannot match `total_fires > 0` at all (**+9** sweeps once repaired); and an after-region that swallowed the second loop in the four test `fn`s holding two. |
| `2026-08-31` | `COVERAGE-WINDOW-MARGIN.0` | **Register the class, and re-derive its size at the moment of writing.** The population counted over the landed tree (`for seed in 0..<literal>u64` across `tests/*.rs`, attributed to its enclosing `fn`); `scripts/category_coverage_margin.py --self-test` (8/8); `scripts/check_doctrines.sh`. No `src/` change. | **50 sweeps, 46 test functions, 11 window sizes, one derivation.** The single derived window is the one that already failed. **An earlier reading of 51 was stale on arrival** — taken before the same slice replaced one literal with the named constant — and is corrected additively where it was published, rather than rewritten. What is measured is the population; what is **not** measured is how much of it samples for existence at all, which is `.1`'s partition and is deliberately left open rather than estimated here. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `COVERAGE-WINDOW-MARGIN.5b` | `COVERAGE-WINDOW-MARGIN.5b — measure native proof coverage floors` | Verify five proof and integration sweeps at both bounds and close the tree. |
| `COVERAGE-WINDOW-MARGIN.5a` | `COVERAGE-WINDOW-MARGIN.5a — measure steering coverage floors` | Read the exact state, hierarchy and emission coverage floors alongside their native rate comparisons. |
| `COVERAGE-WINDOW-MARGIN.2` | `COVERAGE-WINDOW-MARGIN.2 — keep measured seed windows` | Record the four measured choices and name coverage-failure diagnosis as the probe step. |
| `COVERAGE-WINDOW-MARGIN.4` | `COVERAGE-WINDOW-MARGIN.4 — classify actual Rust sweep assertions` | Repair the scope and assertion parser, document corrected counts and own the newly recognized components. |
| `COVERAGE-WINDOW-MARGIN.1b.2b.2b` | `COVERAGE-WINDOW-MARGIN.1b.2b.2b — measure native seed sweeps` | Add an isolated native replay, record the remaining ten sweeps, and schedule the partition probe repair. |
| `COVERAGE-WINDOW-MARGIN.1b.2b.2a` | `COVERAGE-WINDOW-MARGIN.1b.2b.2a — measure hierarchy seed margins` | Measure five hierarchy tests and handle the ordered CLI metrics stream. |
| `COVERAGE-WINDOW-MARGIN.1b.2b.1` | `COVERAGE-WINDOW-MARGIN.1b.2b.1 — measure counter seed margins` | Measure four default-config counter conditions and recheck the book's seed-42 example. |
| `COVERAGE-WINDOW-MARGIN.3` | `COVERAGE-WINDOW-MARGIN.3 — check the right operand of shifts` | Reject literals on the left and compound shift amounts in the constant-shift test and its diagnostic. |
| `COVERAGE-WINDOW-MARGIN.1b.2a` | `COVERAGE-WINDOW-MARGIN.1b.2a — measure coefficient and shift windows` | Measure three native tests through the CLI and track the shift predicate repair. |
| `COVERAGE-WINDOW-MARGIN.1b.1` | `COVERAGE-WINDOW-MARGIN.1b.1 — verify category seed margins` | Check exact test configs through the live CLI and record the measured window. |
| `COVERAGE-WINDOW-MARGIN.1a` | `COVERAGE-WINDOW-MARGIN.1a — the criterion first, and the population was not the one the tree was written against` | Splits `.1`; adds `scripts/seed_window_partition.py` + record + row. **No `src/` change.** |
| `COVERAGE-WINDOW-MARGIN.0` | `COVERAGE-WINDOW-MARGIN.0 — a fixed seed window is a margin, and nobody measured one` | Registers this tree from a near-miss measured while landing `POOL-INDEX-STALENESS.3`. Corrects the stale `51` additively at both sites that published it. **No `src/` change.** |

## Changelog

- `2026-08-31` (`.1a`, **the criterion first, and the population was not the one the tree was written against**): the criterion is the producer's own docstring and was written before any count — a post-loop assertion over accumulated state is a **budget**, an in-loop one is a **sample size** — with the both-assert refinement fixed in advance. Applied over every tracked `*.rs` rather than one file, the population is **56**, not 50, and there are **two** named windows rather than one. **23 sweeps have a margin, 28 do not, 5 are statistical**, and the 4 the criterion could not reach are a **fourth shape** it did not name: a threshold that is a function of `N`. They are ruled **by reading** and the predicate is left untuned. **The instrument found three defects in itself**, each provable without the counts — wrong `fn` scope, a `\b` that could never match, and an after-region that swallowed the next loop — which together moved 13 sweeps between buckets.

- `2026-08-31` (`.0`): **registered.** A coverage sweep's fixed seed window is a margin, and
  the first one this repository ever spent surfaced as a failure naming a lost generator
  capability rather than a thin sample. 50 such windows, 46 test functions, 11 sizes, and
  exactly one carries a derivation — the one that failed. The population is stated whole
  because the interesting subset cannot be chosen before `.1` writes the criterion down.
