# `scripts/task_tree_digest.py`

Catalogued under **10. Live-document containment** of [`TOOLBOX.md`](../../TOOLBOX.md) Part
1, which carries this instrument's one-line summary and its invocation.

## What it pinpoints

**a task file too big to open in one read** — and the reflex to report that as *"this lane
cannot be worked on"*. It streams line-by-line, never a whole-file view, and emits the
working set a session actually selects from: tree id, status, roadmap lane, the `## Current
Frontier` verbatim, and every non-terminal node with **leaf and container discriminated**
(only leaves are executable — `docs/TASK_TREE.md` *Current Frontier Rules*). Works
identically at 9 KB and 571 KB. Its floor is scoped to the **collection**, not the file: the
extractor is broken only if it finds nothing *anywhere*, and a task file that legitimately
carries no nodes is **reported by name at exit 0**

## Output

per-tree digest + the leaf/container split, and a `NOTE:` naming any file with no task-tree
node
