# `scripts/replay_declaration_health.sh`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**how long a DECLARATION stayed wrong while the gate stayed green** — the pair, replayed at
every landed commit in a range. It exists because its own answer was published before it was
run: `-3.52` reported a red run from a **sample** of registry-touching revisions (7) as the
population (12), and `-3.60` reported *"all twelve doctrines passed on every one"* as an
**inference** from the pre-commit hook having let those commits land. `-3.64` replayed both
and the figures held — **12/12 driver-green against 12/12 `--authority`-red** — but a figure
whose producer lives in scratch cannot be re-derived by a reader (§9's rule,
`UNGATED-PRACTICE-AUDIT.2`'s precedent). **Read the pair, never a column:** red beside a
green driver is the class `-3.60` closed; red beside a red driver is the system working

## Output

one row per commit — the driver's exit code and each mode's — plus the reading rule. `0` the
replay ran, `2` a floor. **Not a gate and cannot be one:** it checks out history, so §4(4)'s
*mutates nothing* does not hold
