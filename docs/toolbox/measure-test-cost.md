# `scripts/measure_test_cost.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

**which tests** a slow `cargo test` target actually spends its time in — the question a
per-binary total cannot answer, and the one that decides the repair, since a suite dominated
by ONE test and a suite of many uniformly slow tests need opposite fixes. Runs each test
**alone** (`--report-time` is nightly-only) and reports total / median / mean and the top-N
with their shares. `TEST_NAMES_FILE=<file>` restricts a second pass to the rows a cheap
parallel sweep promoted. **Count-floored** — it refuses to report a distribution over a
subset, which is how its first run caught `xargs -I{}` silently recording 1 of 134 rows

## Output

per-test TSV + the distribution; `CI-GATE-HEALTH.5a` measured `recursive_hierarchy_*` at
**79.5 %** of `tests/pipeline.rs`
