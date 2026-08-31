# MEMORY — resume pointer (layer A)

## Current state
- active_work_unit: `IR-NODE-ORDER-CLAIM`
- next_action: `IR-NODE-ORDER-CLAIM.2` — enumerate what consumes IR node order, then rule on the false `operand_id < gate_id` claim.
- in_flight_uncommitted: none
- blockers: none. Product work comes before governance work until the product queue is empty.
