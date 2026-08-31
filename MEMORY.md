# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `COVERAGE-WINDOW-MARGIN`
- next_action: `COVERAGE-WINDOW-MARGIN.1b` — measure the worst first-hit seed of the 23 existence windows, and only those.
- in_flight_uncommitted: none
- blockers: `CLAIM-SHAPE-SHADOW-RUN.2` waits on an owner-triggered re-audit; its `.2b2` needs a session that has not read `scripts/claim_assertions.py`.
