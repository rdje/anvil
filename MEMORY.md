# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `ARTIFACT-CLEANUP`
- next_action: `ARTIFACT-CLEANUP.1` — run the scheduled repository-local cleanup.
- in_flight_uncommitted: none.
- blockers: `.11b` awaits an operator-confirmed quiet window and 6 GiB host headroom. `.8d3` awaits operator review at `.cache/scratch/abc-fallback/operator-review/`.
