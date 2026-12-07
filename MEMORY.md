# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `DUMP-HOOK-SANDBOX-PARITY`
- next_action: `DUMP-HOOK-SANDBOX-PARITY.3` — fix the dump check's prerequisite status and run both hooks in a sandbox directory with spaces.
- in_flight_uncommitted: none.
- blockers: `.11b` awaits an operator-confirmed quiet window and 6 GiB host headroom. `.8d3` awaits operator review at `.cache/scratch/abc-fallback/operator-review/`.
