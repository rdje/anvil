# `scripts/structured_emission_max_calibration.py`

Catalogued under **11. Claim quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a published calibration whose criterion has stopped discriminating.** Decision
[`0032`](../decisions/0032-emit-surface-interaction-gate.md) §5 adopted
`STRUCTURED_EMISSION_MAX_PROB = 0.25` from a **max-min over eight** structured-emission
surfaces — *how well represented is the least-represented surface* — and instructed that the
max-min be **recalibrated** whenever a surface joins the `structured-emission-max` preset. A
tenth surface joined at `STRUCTURED-EMISSION-EXPANSION-2.1b.1`, so this re-runs that
experiment over whatever the preset sets today.

**Everything is derived through the binary, never copied.** The base shape is
`anvil --profile structured-emission-max --dump-config`; the **surface set** is the
`*_emit_prob` keys whose value that dump moves off a plain `--dump-config`, so a new surface
joins this experiment by joining the preset with nothing to re-type
([`0033`](../decisions/0033-shadow-enumeration-classification.md)).

**`--silence KNOB`** re-runs the sweep with one surface's knob held at `0.0`, so a **shared
candidate pool** shows up as a delta rather than being argued from the pass order. Measured
that way at `.1b.4`: silencing `generate_loop_emit_prob` roughly **doubles** the nested
surface's floor (`3.6 → 6.6` at `p = 0.25`), which is the competition — and the remaining gap
is population, not probability.

**NOT a gate.** Its exit code is instrument health: a broken derivation, an unknown override
key, a stale metric map, a vacuous grid point, or a control that no longer reproduces. The
verdict is the printed table.

## Output

one row per grid point — the per-seed minima, the mean minimum, and **which surface was
limiting** — plus the argmax. `--control` restricts to `0032`'s own eight and, when the seed
set is `0032`'s own `1–5`, checks the result against its published table.

## Four floors, because every leg here has a way of passing vacuously

- **`S1` unknown key.** Every override key is checked against the key set `--dump-config`
  really emits — the floor `scripts/hunt_sweep.py` already carries (`TOOLBOX.md` §4). It fires
  **earlier** than the binary and names the offending profile, where the binary names only the
  key. It was once the only guard: `Config` carried no `deny_unknown_fields`, so `--config`
  silently dropped an unknown key and the run measured the base shape under a different name.
  **Repaired at `KNOB-ERGONOMICS-AND-PRESETS.3` (`2026-08-15`)**; the floor is kept as
  belt-and-braces.
- **`S2` metric-map totality.** The knob → metric map is a **table**, because the names do not
  correspond (`function_emit_prob` → `num_emitted_combinational_functions`), and a stale table
  is the failure mode. Asserted total in **both** directions against the derived surface set,
  and every mapped key must be present in the emitted document.
- **`S3` non-vacuity.** A grid point where *every* surface reports `0` means the **shape** is
  wrong, not the probability. A row whose maximum is `0` is a hard failure.
- **`S4` control.** `--control` reproduces `0032`'s published table before any new number is
  read off the harness. It did, exactly — `51.4 / 73.8 / 70.2 / 37.0` at `0.15 / 0.25 / 0.35 /
  0.50`.

## The scoping repair the control needed, and why it is the interesting half

`0032` published a **5-seed** mean. Re-running the same experiment at **20** seeds reports
`70.8 / 66.5` where it published `73.8 / 70.2` — the ordering and the conclusion unchanged,
the sample different. A control that compared regardless of `--seeds` read that legitimate
widening as *the record is wrong*, which is the cry-wolf shape `TOOLBOX.md` §6 records: the
half that separates a floor from a nuisance is whether it stays **silent** on a near miss. The
comparison is now **scoped to `0032`'s own seed set and loudly refused outside it**, and both
directions are exercised — it reproduces at `1–5` and prints a `SKIPPED` line at any other
sample.
