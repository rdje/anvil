# `scripts/yosys_warning_census.py`

Catalogued under **12. Emitted-artifact quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1,
which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**which `Warning:` lines Yosys actually says about ANVIL's RTL, across the knob space.**
`downstream::first_tool_warning` fails a Yosys run on any such line, so a message that is not about
the design needs measuring before anything is exempted. A narrowing picked from one observed message
would be a rule fitted to a sample of one.

**The corpus is the knob space, not the seed axis.** It reuses `hunt_sweep.py`'s profiles, because a
seed sweep at default knobs re-measures what every gate already covers.

**It runs the harness's own plans**, read out of `src/downstream/mod.rs`, so it cannot measure a
different script from the one that decides pass or fail.

**Messages are normalized, not matched against a list.** Identifiers and numbers become placeholders,
so a message never seen before gets its own row. It classifies nothing: which rows report a defect is
for a ruling.

**Measured `2026-11-06`** on Yosys 0.68, 11 profiles at 20 seeds, both plans: 220 artifacts, 440 runs, 2
warning lines, 1 class, `result of shift operation is always constant`, on one artifact. **[Corrected the same
day: the `with-abc` runs in this figure all stopped at ABC, because the tool read a truncated plan and ignored exit
status. It covers `synth -noabc` only. The tool now counts runs that do not finish, and a plan whose every run fails
is a floor.]**

**Re-measured the same day with the whole plan:** 440 runs, 402 finished, 0 warning lines, 0 classes. The other 38
are the 19 `sv2023-upopts` artifacts holding `union soft`, a syntax error to Yosys, as documented, so the census reads
nothing from Yosys on those.

The `shiftadd` hint appeared zero times here and once in 960 artifacts on an
older Yosys. A directed check on Yosys 0.68+post confirms both synthesis plans
accept the hint and verifies the adjacent case where the rewrite runs. Run
`cargo test --release --test yosys_shiftadd_hint -- --ignored`.
[Indexed-window example](../../book/src/non-triviality.md#accepted-synthesis-hint)

**NOT a gate:** it builds and shells out. Exit `0` measured, `2` a floor: no artifact reached Yosys, a
Yosys run passed its deadline, every run of a plan failed, or the plans could not be read from the source. Yosys's temporary files
go under `.cache/scratch/` through `TMPDIR`.

To check a proposed result against a saved `--json` report, run
`python3 scripts/yosys_warning_census.py --check-claim REPORT ATTEMPTED COMPLETED WARNINGS`.
It prints the observed totals and the report digest. A mismatch exits `1`,
and missing or inconsistent evidence exits `2`. [Warning census in the book](../../book/src/non-triviality.md#yosys-warning-census)

## Output

For each class: its line count, the artifacts and profiles carrying it, the plans it appeared under, the
normalized message and one verbatim example. `--json` gives the same.

Each profile and plan also reports the number of distinct seeds with a
successful exit. Cells with zero observed warnings report the warning
rate that gives a 95% chance of at least one warning under an
independent, equal-rate seed model. A zero sample gives an unavailable
estimate. Warnings observed before unsuccessful exits retain their
message class. The JSON places these counts under
`denominators.by_profile`.

The 16 `--self-test` checks exercise plan parsing, message classification,
the failed-plan floor, and the sensitivity denominator.

## Running it

```bash
python3 scripts/yosys_warning_census.py --self-test
python3 scripts/yosys_warning_census.py                        # 11 profiles, 20 seeds each
python3 scripts/yosys_warning_census.py --seeds 3 --profiles all-live
```
