# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `AGENT-APP-INTEGRATION`
- next_action: `AGENT-APP-INTEGRATION.10.1` — retain available validator output when a descendant holds its output pipe open.
- in_flight_uncommitted: none.
- blockers: `.11b` awaits an operator-confirmed quiet window and 6 GiB host headroom. `.8d3` awaits operator review at `.cache/scratch/abc-fallback/operator-review/`.
