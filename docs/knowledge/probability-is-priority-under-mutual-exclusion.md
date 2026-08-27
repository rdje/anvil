---
id: probability-is-priority-under-mutual-exclusion
title: Under mutual exclusion with a fixed pass order, a probability knob is **priority**, not intensity — setting nine emit probabilities to `1.0` makes the second pass claim every gate and five later surfaces emit **zero**
answers:
  - "why does structured-emission-max emit only one surface"
  - "why did setting every emit probability to 1.0 reduce diversity"
  - "how should mutually exclusive emit probabilities be calibrated"
  - "what value maximises the least represented emission surface"
  - "what probability should a new structured-emission surface get"
  - "are max coverage and max diversity the same thing"
date: 2026-07-30
status: current
tags: [knobs, calibration, structured-emission, probability, preset, gotcha]
reverify: "cargo run -- --seed 42 --profile structured-emission-max --metrics"
evidence: docs/decisions/0032-emit-surface-interaction-gate.md (the full measurement and the max-min calibration); src/config.rs (`presets()`; the preset-covers-every-surface drift test)
---

The nine `*_emit_prob` knobs select **mutually exclusive** projections of the same gate, evaluated
in a **fixed pass order**. So a probability is not an intensity dial — it is a **priority**.

Measured: with all nine at `1.0`, `function_emit` (second in the order) claims every admissible
gate and **five later surfaces emit zero**. `--profile structured-emission-max` sets four surfaces
and emits **one**.

**Max *coverage* and max *diversity* are opposed here, and ANVIL wants diversity.** Calibrate by
**max-min** — the value that maximises the *least-represented* surface, measured at `0.25` — not
by pushing every knob up.

**A tenth surface joins at the shared intermediate value, never at `1.0`.** Full detail, the
measurement, and the drift test that keeps the preset honest:
[`0032`](../decisions/0032-emit-surface-interaction-gate.md).


## Correction — `STRUCTURED-EMISSION-EXPANSION-2.1b.4`, `2026-08-27`

Added rather than rewritten ([`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)):
the text above is what was published over **nine** knobs, and a **tenth** surface has since
joined the preset.

- **"five later surfaces emit zero" is now SIX.** Re-measured with all **nine**
  non-version-gated knobs at `1.0` over the preset's shape, seeds 1–5: **3 of 9** surfaces
  emit on every seed — the same three (`function`, `case_mux_if`, `casez_mux_if`) — so six are
  silenced. The tenth surface joins the silenced group rather than the survivors, and for the
  reason the card already gives: its candidates are `generate_loop`'s, which `function_emit`
  claimed first.
- **The `0.25` calibration was re-derived over nine and STANDS**, but the interesting result
  is that the criterion has stopped discriminating. `0.30` scores higher on **both** the
  eight- and nine-surface floor and is **not separable** from `0.25` — paired over 20 matched
  seeds, `t = +1.85` and `+2.07`, with 4 and 5 of 20 seeds *worse* — while every other grid
  point **is** separated (`t = 3.15 … 7.98`). The band is `0.25`–`0.30`; the number inside it
  is not something this experiment can choose.
- **Why the criterion degenerated, which is the part to carry.** `0032`'s max-min trades
  probability between surfaces with **comparable candidate pools**. The tenth surface's
  isolated ceiling — its knob alone at `1.0` under this shape — is **60.0**, against **350.4**
  for the next smallest and **4,055.0** for the largest. No probability closes a **5.8×**
  population gap, so the nine-surface floor is pinned by that one surface at every grid point
  and wanders between `4.5` and `6.0` across the whole sweep. **When a new surface's pool is an
  order of magnitude smaller than its siblings', max-min stops measuring the knob and starts
  measuring the pool.**
- **What the preset may now claim, because it was measured:** at `0.25`, all **nine** surfaces
  fire in one module on **20 of 20** seeds.

Re-runnable: `python3 scripts/structured_emission_max_calibration.py`, whose `--control`
reproduces `0032`'s published table exactly before any new figure is read off it, and whose
`--silence KNOB` shows a shared candidate pool as a delta (silencing `generate_loop_emit_prob`
roughly **doubles** the tenth surface's floor).


### Correction to the correction — `STRUCTURED-EMISSION-EXPANSION-2.1b.6`, `2026-08-27`

The bullet above says *"while every other grid point **is** separated (`t = 3.15 … 7.98`)"*. That
range is the **eight**-surface column only. On the **nine**-surface column nothing is separated
from `0.30`: `|t| = 1.21 / 1.82 / 2.63` against `0.20` / `0.35` / `0.40`. **The conclusion is
unchanged and stronger** — the nine-surface max-min does not select a grid point at all, which is
what a `5.8×` population gap predicts. Re-runnable:
`scripts/structured_emission_max_calibration.py --paired 0.30 [--control]`.
