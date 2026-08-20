# `scripts/commit_slice.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

a commit message destroyed by a cleanup that ran although the commit did **not** land.
`COMMIT.md` steps 7–9 in one process: it clears `git_message_brief.txt` **only** on success,
refuses an empty or missing brief, and ends with `commit_slice: EXIT <n>` so the verdict
survives a pipe

## Output

the new `HEAD` line on success; on failure, a loud "brief left INTACT" and git's own status
