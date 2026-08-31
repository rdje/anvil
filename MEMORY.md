# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `CLAIM-SHAPE-SHADOW-RUN`
- next_action: `CLAIM-SHAPE-SHADOW-RUN.2` — the owner triggered a re-audit on `2026-08-31`, so rounds 1-3 can now be scored.
- in_flight_uncommitted: none
- blockers: none for `.2`; `.2b2` still needs a session that has not read `scripts/claim_assertions.py`.
