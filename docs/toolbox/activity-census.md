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

**A memory gets its own column**, since a campaign that says it exercised memories should mean it. A read register
that never leaves its starting zero is stuck, and the reason is read from its ports: `never written`, `only zero
written`, or `never reads a word written non-zero`. Anything else reads `unexplained`, which would be a bug here.

**It cannot call a broken run clean.** A small design with one net of each kind, with the answers stated in advance,
goes through the real tools first, and a wrong answer is a floor. So is an empty denominator, or a testbench that ran
fewer clock edges than vectors.

## How to run it

```bash
python3 scripts/activity_census.py --self-test                 # 21 rows, 7 of them on real tools
python3 scripts/activity_census.py --seeds 5                   # every profile: over ten minutes
python3 scripts/activity_census.py --seeds 2 --profiles default,all-live --vectors 64
```

Exit `0` measured, `2` a floor. Scratch goes under `.cache/scratch/activity-census/`, which each run wipes first, with
rows appended to `rows.jsonl` as they arrive and the total in `summary.json`.

**NOT a gate:** it builds and shells out, and a full run takes over ten minutes.

## How to read it

**Measured `2026-11-06`** at the commit after `efb5456f`, on Icarus 13.0 and Yosys 0.68, 5 seeds, 256 vectors. `sv2023-upopts` is skipped,
since Icarus cannot parse `union soft`.

| Profile | Nets | Never moved | Of those, `constant` | `computed` | `gone` | Top outputs that never moved | Of those, `constant` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `default` | 5,458 | 28.1 % | 57.3 % | 26.4 % | 16.2 % | 0 of 10 | 0 |
| `arithmetic-heavy` | 13,051 | 27.9 % | 63.7 % | 17.0 % | 19.3 % | 1 of 10 | 0 |
| `types-max` | 3,407 | 39.2 % | 59.7 % | 21.1 % | 19.3 % | 0 of 7 | 0 |
| `duplication` | 10,969 | 39.8 % | 43.4 % | 37.7 % | 18.8 % | 3 of 10 | 0 |
| `deep-hierarchy` | 114,494 | 44.1 % | 42.0 % | 33.2 % | 24.8 % | 7 of 147 | 2 |
| `dedup-identity` | 87,627 | 58.1 % | 59.6 % | 18.0 % | 22.4 % | 28 of 154 | 12 |
| `motif-max` | 3,455 | 63.3 % | 45.9 % | 26.4 % | 27.7 % | 0 of 8 | 0 |
| `qualifiers-max` | 29,551 | 65.5 % | 55.1 % | 19.8 % | 25.1 % | 3 of 10 | 0 |
| `structured-emission-max` | 36,979 | 66.4 % | 49.5 % | 19.1 % | 31.3 % | 3 of 10 | 0 |
| `all-live` | 125,053 | 84.4 % | 44.9 % | 12.1 % | 43.0 % | 2 of 21 | 1 |

Across all of them, 47 of 387 top outputs never moved and 15 are provably constant. That was 40 of 393 before `TRUST-HARDENING.36` and `.37`. **Read a change in one figure with care:** moving a root moves what is wired above it, and an earlier build of `.37` read 7 on these same seeds, so 5 seeds of a hierarchical profile are noisy. The memory column is separate and
small on 5 seeds. `TRUST-HARDENING.33` read 27 memories over 32 `all-live` seeds and 15 over `motif-max`: 19 stuck and
0 stuck. `.34` took `all-live` to 3 of 26, while its share of still nets only fell from 85.5 % to 84.4 %, and `.41` owns why.

**The wider designs move less.** `all-live` has 84.4 % of its nets still, against 28.1 % at `default`, and it is the
profile meant to turn the most on.

## Honest limits

- **Never-moved is a lead on a `computed` net, and not a proof.** 256 vectors can miss a long sequence.
- **A port wider than 128 bits is driven only in its low 128 bits.** 0 of 352 designs on the profiles have one. `.40` owns it.
- **`constant` means constant in the netlist Yosys wrote.** It is one tool's folding, and it undercounts, since a net
  Yosys removed reads `gone`.
- **Only Icarus runs**, since Verilator's internal nets depend on what it optimizes.
- **It says how much moves, not how much matters.** A moving net can still be masked before it reaches an output.
- **It is a census, and no campaign reports it yet.** `CAPABILITY-PROPOSALS.31` owns reporting it, and steering on it.
