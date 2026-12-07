# `scripts/validator_rule_coverage.py`

The inventory lists rejection sites in the module and design validators,
including local functions they call. It reads `src/ir/validate.rs` before
the test module and masks comments and literals so examples and diagnostic
messages cannot become candidates.

```bash
python3 scripts/validator_rule_coverage.py
python3 scripts/validator_rule_coverage.py --json
python3 scripts/validator_rule_coverage.py --self-test
```

Each row gives a source line, function, error name and an ordinal for
repeated errors in that function. The JSON form also gives offsets
for the exact rejection expression in the source used by the inventory.

The current inventory has 115 sites. A hundred are blocks containing
only an early rejection. The other fifteen include binding branches,
required results, a tail return and a tail expression. These each
need a different test method to preserve the rest of the validator's
control flow.

The source inventory counts sites. The library baseline and subsequent
controls determine which tests depend on their behavior. The
[validation-coverage task tree](../tasks/VALIDATE-RULE-NEGATIVE-CONTROLS.md)
records the measurement scope.

## Test runner calibration

`--controls` builds an isolated release library test binary from the
committed source. It uses the repository-local Cargo cache at
`.cache/scratch/cargo-home` and runs the existing library tests serially.
The native HTTP tests need access to loopback sockets.

```bash
RUSTUP_TOOLCHAIN="$(scripts/hygiene.sh --print-toolchain)" python3 scripts/validator_rule_coverage.py --controls
```

In the scratch copy, the test-only code logs each reached guard and its
test name. The calibration verifies a known covered guard with its
exact witness test, rejects an unknown guard ID, and reruns the full
library suite with the casez constant-pattern guard selected. The
valid casez fixture also runs by itself, so the positive control
remains repeatable as other library tests change. The command prints
the scratch path for the native logs and the JSON reachability record.

The initial release baseline reached 42 registered guards in 30 tests.
The flop-ID control failed its expected witness and the casez control
passed the library suite without any test reaching that guard at the
time. The casez pattern and wildcard rejection tests now exercise it
through two separate fixtures.

## Replay the observed witnesses

Pass the repository-relative scratch path printed by `--controls` to
replay each supported guard against the tests that reached it.

```bash
python3 scripts/validator_rule_coverage.py --replay .cache/scratch/validator-rule-coverage.RUN
```

The runner checks that the Rust sources and Cargo inputs still match
the calibrated snapshot. It requires the selected guard marker and
the native verdict for each replay. The recorded result is 41
detected guards, 58 guards the baseline never reaches, and 16 sites
outside the single-return replay scope. The async-read cycle check
is one of the held-out sites because it terminates the traversal.
