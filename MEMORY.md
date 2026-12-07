# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `COVERAGE-WINDOW-MARGIN`
- next_action: `COVERAGE-WINDOW-MARGIN.2` — choose how to use the measured historical margins and account for the cost of changing their bounds.
- in_flight_uncommitted: none.
- blockers: `.11b` awaits an operator-confirmed quiet window and 6 GiB host headroom. `.8d3` awaits operator review at `.cache/scratch/abc-fallback/operator-review/`.
