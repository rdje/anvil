# `scripts/native_seed_window_margin.py`

The [coverage window task tree](../tasks/COVERAGE-WINDOW-MARGIN.md)
records ten sweeps whose predicates need the native test.
This probe runs those tests from a committed source snapshot in
`.cache/scratch/`. It writes observations beside the values used by the
assertions and runs each test with its declared seed bound and twice that
bound. The checkout and its test windows are untouched.

Run on the toolchain pinned in `.github/workflows/ci.yml`. The offline
build uses the Cargo dependency cache at `.cache/scratch/cargo-home`.
Populate it with the repository's locked dependencies before the replay
if needed.

```bash
RUSTUP_TOOLCHAIN="$(scripts/hygiene.sh --print-toolchain)" python3 scripts/native_seed_window_margin.py
```

The command prints the scratch path and timing for each native test.
Each log has `margin|seed|case|value...` rows carrying the test's own
observations. The probe checks the expected seed-loop count and requires
each observation point to occur exactly once before it builds the
snapshot. A test failure or missing observations fails the replay.

Use the first seed with a positive hit for existence checks and the
earliest seed at which a cumulative set is complete for checks that
require multiple distinct values. The recorded per-seed totals also
show how a paired comparison behaved at each bound. Tests that require
every sample to pass have no first-hit margin to measure.
