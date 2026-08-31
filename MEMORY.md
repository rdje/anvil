# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `CLAIM-SHAPE-SHADOW-RUN`
- next_action: `CLAIM-SHAPE-SHADOW-RUN.2b2` — write the assertion body from the published sentence alone, then open the registry to compare.
- in_flight_uncommitted: none
- blockers: `.2` waits on an owner-triggered re-audit; `.2b2` must be run by a session that has not yet read `scripts/claim_assertions.py`.
