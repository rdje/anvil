# `scripts/live_doc_inventory.py --update-profile`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

what one **ordinary update** to a surface actually costs — the transaction quantum every
milestone and every ceiling's headroom is derived from. Net byte delta per commit, in
**bytes** (`docs/TASK_TREE.md`'s row contract makes one task tree one line, so its
line-delta distribution reports a typical update of 1 line where the real one is ~578 B),
from one `git log --raw` pass plus one `cat-file --batch-check` — two subprocesses per
surface, not one per commit

## Output

per-surface commits / growth-commits / median / p90 / max, plus the surfaces with **no**
measured update
