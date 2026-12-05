# `scripts/activity_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1,
which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**how much of a generated design moves at all, per profile, and whose problem the rest is.** A net that never moves
cannot reveal a wrong value, so this bounds what every oracle here can see: simulator agreement and an equivalence
proof both say little about logic that holds one value. A file's size says even less, and nothing else reports this.

**The stimulus is stated, because the answer depends on it.** Each design runs in Icarus under the testbench
`--diff-sim` uses, from the same defined start: all-zeros, all-ones, walking-1, then seeded pseudo-random. It takes
that testbench from the `diff_sim_bench` example, so there is no second port parser or testbench to fall out of step.

**The split says whose problem it is.** Each net that never moved is looked up in the netlist Yosys writes through the
harness's own plan:

| Class | What it means | Points at |
| --- | --- | --- |
| `constant` | Yosys drives it from a literal, so no stimulus can move it there | The generator |
| `computed` | Yosys still computes it, so a stimulus might, as with `b == 64'h...` | The stimulus |
| `gone` | Yosys removed it, as unused or an alias of another net | Nothing either way, and `constant` can undercount for this reason |

**A memory gets its own column.** Two distinct defined read values after reset count as `live`. A steady defined
nonzero read and a trace with unresolved read values and no defined transition each get their own category. For a
read that stays at a defined zero, the tool checks port values before each rising edge. It can report `never
written`, `only zero written`, or `never reads a word written non-zero`. Unresolved write enables, enabled write
data and relevant addresses get separate reasons. `unexplained` means the sampled ports predict a nonzero read
despite the observed zero trace.

**It cannot call a broken run clean.** A small design with one net of each kind, with the answers stated in advance,
goes through the real tools first, and a wrong answer is a floor. So is an empty denominator, or a testbench that ran
fewer clock edges than vectors.

## How to run it

```bash
python3 scripts/activity_census.py --self-test                 # 33 rows, 7 of them on real tools
python3 scripts/activity_census.py --seeds 5                   # every profile: over ten minutes
python3 scripts/activity_census.py --seeds 2 --profiles default,all-live --vectors 64
python3 scripts/activity_census.py --seeds 1 --profiles default --vectors 32 --json
```

Exit `0` means at least one design was measured, and `2` means a measurement floor.
Each run gets its own directory under `.cache/scratch/activity-census/`. The command
prints the location and progress to stderr, appends rows to `rows.jsonl`, and writes
`summary.json` after the cohort finishes. `--json` writes the same report to stdout.
An all-skipped run still writes its report before exiting `2`.

Each profile totals attempted, measured and skipped designs. The report also gives
the vectors per design and any default profile exclusions. The measured designs
supply the totals for nets, outputs and memory read registers. Those totals describe
observations from the design traces, which can share logic and stimulus. See the
per-seed rows for skip reasons and the measured counts behind the profile totals.

**NOT a gate:** it builds and shells out, and a full run takes over ten minutes.

## How to read it

**Measured `2026-11-07`** at the commit after `ba3bdf95`, on Icarus 13.0 and Yosys 0.68, 5 seeds, 256 vectors. `sv2023-upopts` is skipped,
since Icarus cannot parse `union soft`.

| Profile | Nets | Never moved | Of those, `constant` | `computed` | `gone` | Top outputs that never moved | Of those, `constant` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `arithmetic-heavy` | 13,051 | 27.9 % | 63.7 % | 17.0 % | 19.3 % | 1 of 10 | 0 |
| `default` | 5,458 | 28.1 % | 57.3 % | 26.4 % | 16.2 % | 0 of 10 | 0 |
| `types-max` | 3,407 | 39.2 % | 59.7 % | 21.1 % | 19.3 % | 0 of 7 | 0 |
| `duplication` | 10,970 | 39.8 % | 43.4 % | 37.7 % | 18.8 % | 2 of 10 | 0 |
| `qualifiers-max` | 34,361 | 41.2 % | 52.0 % | 29.6 % | 18.4 % | 0 of 10 | 0 |
| `deep-hierarchy` | 114,494 | 44.1 % | 42.0 % | 33.2 % | 24.8 % | 7 of 147 | 2 |
| `structured-emission-max` | 43,195 | 44.8 % | 43.0 % | 29.2 % | 27.8 % | 0 of 10 | 0 |
| `motif-max` | 5,528 | 46.7 % | 40.5 % | 27.3 % | 32.2 % | 0 of 8 | 0 |
| `dedup-identity` | 86,287 | 60.3 % | 59.1 % | 19.7 % | 21.1 % | 15 of 160 | 5 |
| `all-live` | 189,796 | 61.2 % | 31.0 % | 36.6 % | 32.4 % | 1 of 32 | 0 |

Across all of them, 26 of 404 top outputs never moved and 7 are provably constant. That was 40 of 393 before `TRUST-HARDENING.36`, `.37` and `.38`, and 8 of 393 before `.41`. **Read a change in one figure with care:** moving a root moves what is wired above it, and an earlier build of `.37` read 7 on these same seeds, so 5 seeds of a hierarchical profile are noisy. The memory column is separate and
small on 5 seeds. `TRUST-HARDENING.33` read 27 memories over 32 `all-live` seeds and 15 over `motif-max`: 19 stuck and
0 stuck. `.34` took `all-live` to 3 of 26, while its share of still nets only fell from 85.5 % to 84.4 %. `.41` found the larger cause, and read 2 of 26 afterwards.

**A constant selector was the largest cause, and not the size of a design.** Refusing one took `all-live` from 84.4 % to 61.2 %,
`structured-emission-max` from 66.4 % to 44.8 %, `qualifiers-max` from 65.5 % to 41.2 % and `motif-max` from 63.3 % to 46.7 %, and the
other six rows are byte-identical. Nets per input bit tracks the share, at a rank correlation of 0.71 over 50 designs, and it is
not the cause: raising the input bits from 111 to 319 took 80.0 % to 82.0 %. The measurements are in `TRUST-HARDENING.41`, and
[the book](../../book/src/non-triviality.md#what-held-all-live-still) walks through them.

## Honest limits

- **Never-moved is a lead on a `computed` net, and not a proof.** 256 vectors can miss a long sequence.
- **`constant` means constant in the netlist Yosys wrote.** It is one tool's folding, and it undercounts, since a net
  Yosys removed reads `gone`.
- **Only Icarus runs**, since Verilator's internal nets depend on what it optimizes.
- **It says how much moves, not how much matters.** A moving net can still be masked before it reaches an output.
- **It is a census, and no campaign reports it yet.** `CAPABILITY-PROPOSALS.31` owns reporting it, and steering on it.
