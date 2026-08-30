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

So the name, the live weight, both widths and the expected-op set are **parsed out of
`tests/pipeline.rs`**, and the declared `SEED_WINDOW` with them. Rows `T2` and `T8` of
`--self-test` are the ones that hold this: `T2` asserts `compare` and `reduce` parse at
width 1, and `T8` requires a category whose bucket has been zeroed to trip a floor rather
than measure the `And` fallback.

## Floors

Every one exists because its absence produces a plausible number rather than an error:

| floor | what it refuses |
| --- | --- |
| the test function is present | a renamed subject reporting an empty table as *"no problems"* |
| `SEED_WINDOW` is a named constant | a literal back in the loop, leaving margins with nothing to measure against |
| exactly one live bucket per category | a mixed measurement read as one category's |
| every override key exists in `--dump-config` | an override set drifted from the binary's own `Config` |
| a non-zero gate count per category | *"the op is missing"* where the truth is *"the probe measured nothing"* |
| a per-invocation deadline (`120 s`) | a stalled sweep and a clean one publishing the same figure (`0126`) |

## NOT a gate

It builds a release binary and shells out once per seed, so it cannot meet
`DOCTRINE_ENFORCEMENT.md` §4(3)/(4); its exit code reports **instrument** health, never the
repository's compliance. The property itself is asserted by the `cargo test` oracle, which
is the right place for a lost op to be caught. What that oracle *cannot* do is tell a lost
op apart from a spent margin — it reports both as the same set difference — and that
distinction is this instrument's whole subject.

## Invocation

```bash
cargo build --release
python3 scripts/category_coverage_margin.py            # every category, 128 seeds
python3 scripts/category_coverage_margin.py --seeds 256
python3 scripts/category_coverage_margin.py --only reduce
python3 scripts/category_coverage_margin.py --json
python3 scripts/category_coverage_margin.py --self-test # 8 rows, no binary
```

## Known limit

**It measures the margin of one test.** The same fixed-window sampling shape occurs **50**
times across `tests/pipeline.rs`, in **11** distinct window sizes (`0..4` through `0..64`),
and none of the others has a recorded derivation either. That class is owned by
[`COVERAGE-WINDOW-MARGIN`](../tasks/COVERAGE-WINDOW-MARGIN.md), whose `.1` generalises this
parse; the limit is stated here rather than left for the next author to discover it the way
this one was discovered: as a coverage failure naming the wrong cause.

**The count was published as 51 one commit earlier and was stale on arrival** — read
*before* the same slice replaced one of those literals with the named `SEED_WINDOW`.
Re-derived on the landed tree: **50** sweeps across **46** test functions. Recorded rather
than quietly fixed, because the instrument on this page exists for exactly that class of
mistake.
