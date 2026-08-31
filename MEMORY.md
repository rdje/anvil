# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `CLAIM-SHAPE-SHADOW-RUN`
- next_action: `CLAIM-SHAPE-SHADOW-RUN.2` — score rounds 1-3 once the owner triggers the re-audit; else pick the next tree.
- in_flight_uncommitted: none
- blockers: the captured shadow rounds cannot be scored until the owner triggers a re-audit.
