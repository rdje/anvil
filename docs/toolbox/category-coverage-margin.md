# `scripts/category_coverage_margin.py`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**How much margin a fixed-seed coverage sweep has left** — the distance between the seed
window a test declares and the worst seed at which the property it samples for actually
first appears.

`tests/pipeline.rs`'s `gate_categories_are_exercisable_end_to_end` asserts an *existence*
property: for each gate category, every expected op shows up somewhere in a fixed window of
seeds. The loop breaks as soon as it has seen them all, so a passing run says nothing about
how close it came. That distance is the margin, and **nothing measured it** — not the test,
not any gate, not the instrument catalogue.

## The measurement that produced this file

`POOL-INDEX-STALENESS.3` narrowed the dep-bearing picker's admissibility test, which
changes the candidate list and therefore the draw order. `cargo test` came back:

```
category reduce: expected to exercise {"red_and", "red_or", "red_xor"},
saw {"red_or", "red_xor"}
```

read at face value, an op the generator had stopped producing. Measured over 128 seeds,
before and after, with the fix removed through `scripts/negative_control.sh`:

| category | worst first-hit seed, pre-fix | landed |
| --- | --- | --- |
| `bitwise` / `arith` / `struct` / `shift` | 0 | 0 |
| `compare` | 14 | 14 |
| `reduce` | **26** | **38** |

The window was **32**. `red_and` fires on roughly **one seed in 64** at those knobs
(1 of 64 landed, 4 of 64 pre-fix, over a 37-gate population), so the category was passing
with **five seeds of margin** and a change that merely perturbed the draw order spent it.
Nothing was lost: `red_and` is still produced, at seed 38 instead of seed 23.

**The window is now derived rather than fitted.** `SEED_WINDOW` is 128 — more than 3× the
measured worst — because fitting it to 39 would repeat the mistake `0036` §(c) and `0040`
§(c) both refuse. Each category breaks out on its own first full hit, so a generous window
costs nothing on the passing path; it is spent only when the property genuinely fails,
which is exactly when a diagnostic wants more seeds.

## Why the category table is read off the test

**A hand-written copy of that table gets the widths wrong, and its natural floor cannot
catch it.** `pick_gate`'s `bucket_live` only lets `compare` and `reduce` fire at
`target_width == 1`. The first draft of this instrument put `compare` at width 4, where the
bucket is never live and `pick_gate` falls through its `total == 0` branch to `And`: the
probe reported **209 gates and zero comparisons**, and a *"NOT ALL SEEN in 128"* verdict
that was entirely its own fault. A *"0 gates"* floor passes cleanly there, because there
were plenty of gates — they were just all the wrong op.

The probe reads the literal config fields, expected operations, and
`SEED_WINDOW` from the category test. It checks each resulting config with
`anvil --dump-config` before generating any RTL for that category. The
self-test checks that `compare` and `reduce` use width one, that literal
weights and probabilities survive parsing, and that unsupported config
expressions and empty category weights fail the probe.

At `7935940a`, comparisons needed seed 14 and reductions needed seed 38
to cover their expected operations. Each other category completed at seed
zero. The declared window of 128 leaves 113 seeds for comparisons, 89 for
reductions, and 127 for each other category. The run with a bound of 256
found the same first-hit seeds and stopped when each category was complete.

## Floors

Every one exists because its absence produces a plausible number rather than an error:

| floor | what it refuses |
| --- | --- |
| the test function is present | a renamed subject reporting an empty table as *"no problems"* |
| `SEED_WINDOW` is a named constant | a literal back in the loop, leaving margins with nothing to measure against |
| exactly one live bucket per category | a mixed measurement read as one category's |
| every override key exists in `--dump-config` | an override set drifted from the binary's own `Config` |
| the effective config echoes every extracted value | a measurement made with different settings |
| a non-zero gate count per category | *"the op is missing"* where the truth is *"the probe measured nothing"* |
| a per-invocation deadline (`120 s`) | a stalled sweep and a clean one publishing the same figure (`0126`) |

## NOT a gate

It uses a release binary and runs it once per seed, so it cannot meet
`DOCTRINE_ENFORCEMENT.md` §4(3)/(4); its exit code reports **instrument** health, never the
repository's compliance. The property itself is asserted by the `cargo test` oracle, which
is the right place for a lost op to be caught. What that oracle *cannot* do is tell a lost
op apart from a spent margin — it reports both as the same set difference — and that
distinction is this instrument's whole subject.
After a coverage failure, increase `--seeds` to check whether the first hit moved past the test window.
For native-only predicates, use the [native replay](native-seed-window-margin.md).

## Invocation

```bash
cargo build --release
python3 scripts/category_coverage_margin.py            # every category, 128 seeds
python3 scripts/category_coverage_margin.py --seeds 256
python3 scripts/category_coverage_margin.py --only reduce
python3 scripts/category_coverage_margin.py --motifs --seeds 64
python3 scripts/category_coverage_margin.py --counters --seeds 80
python3 scripts/category_coverage_margin.py --hierarchy --seeds 64
python3 scripts/category_coverage_margin.py --json
python3 scripts/category_coverage_margin.py --self-test # 20 rows, no binary
```

## Coefficients and shift amounts

`--motifs` reads the coefficient and shift test configs and their declared
seed windows. It checks them through the same CLI config echo. The
variable-shift check uses the IR's variable-shift count and looks for a
variable amount in the emitted RTL. The constant-shift test and its
measurement require a complete sized hexadecimal or binary literal on the
right of the shift. Both checks reject a signal or a computed expression
as the amount.

| Test | Declared window | First hit | Margin |
| --- | ---: | ---: | ---: |
| Coefficient | 16 | 0 | 15 |
| Constant shift | 32 | 0 | 31 |
| Variable shift | 32 | 0 | 31 |

## Default-config counters

`--counters` reads the metric names, seed bounds and expected knob list
from the native tests. It checks the effective config and finds the first
positive counter for each condition. The knob-attempt result uses the
latest first attempt among the 15 expected knobs.

| Counter | Declared window | First hit | Margin |
| --- | ---: | ---: | ---: |
| `fold_identities_applied` | 40 | 0 | 39 |
| `peephole_rewrites_applied` | 40 | 0 | 39 |
| `nodes_compacted` | 40 | 0 | 39 |
| `knob_roll_attempts` | 20 | 0 | 19 |

The native tests still enforce their full-window conditions, including
Rule 18 and design validity during compaction, and aggregate fires at
most attempts per knob.

## Hierarchy routes and parent-local flops

`--hierarchy` reads each test's strategy list and first positive design
metric guard. The CLI writes a design metrics object followed by
per-module objects in hierarchy mode. The probe validates that order
and reads the design record. The native tests also require successful
design validation and consistent metric counts.

Sibling routes, parent-composed routes, their registered forms and
parent-local flops all first occur at seed zero in the measured run.
This holds across Sequential, Shuffled, Interleaved and the GraphFirst
alias. With a native window of 32 seeds, each case has 31 seeds of
margin. The results match when the probe bound is doubled.

The CLI probe accounts for 13 of the historically recorded 23 sweeps.
The [native replay](native-seed-window-margin.md) observes the other ten,
including the tests with full-window and paired comparison conditions.
