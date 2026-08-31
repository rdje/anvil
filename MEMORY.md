# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `COVERAGE-WINDOW-MARGIN`
- next_action: `COVERAGE-WINDOW-MARGIN.1` — partition the 50 seed sweeps, criterion first, then measure each existence window's worst first-hit seed.
- in_flight_uncommitted: none
- blockers: `CLAIM-SHAPE-SHADOW-RUN.2` waits on an owner-triggered re-audit; its `.2b2` needs a session that has not read `scripts/claim_assertions.py`.
