# `tests/snapshots.rs` (`insta`)

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

a *real* change in generated SystemVerilog for a canonical `(seed, config)` — the
byte-identical contract

## Output

snapshot pass/fail; an intended change is a deliberate `cargo insta accept` in the same
slice (`COMMIT.md` INSTA-SNAPSHOTS protocol)
