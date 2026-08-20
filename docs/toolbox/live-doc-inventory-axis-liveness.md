# `scripts/live_doc_inventory.py --axis-liveness`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

a two-axis cap pair with a **dead axis** — the pair implies a density (`bytes_cap /
lines_cap`), and only the axis whose implied density crosses the surface's achievable band
can ever bind. **Both** of ANVIL's hand-derived pairs have a vestigial *line* axis. Reads
each cap from the script that **enforces** it, never a copy. **Also re-derives every limit
the registry declares** — implied density, both milestones and the ceiling — from that
surface's own health target and measured transaction quantum, so a mistyped number fails
here rather than shipping under a ratchet that makes raising it expensive

## Output

per-pair measured vs implied density, the line count at which the byte cap binds, and the
verdict; then per limited surface its actual-vs-target state (`ok` / `warning` / `rollover`
/ `OVER-CEILING`) and a `FAIL:` line for every number that does not reproduce
