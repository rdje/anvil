# `scripts/hooks/block_status_destroying_pipe.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

a verification command piped into anything — `cargo test | tail -25` reports **tail's**
status (always `0`), so a failing run reads as a pass and the transcript is truncated on
top. Wired as a `PreToolUse` hook in `.claude/settings.json`, so it *blocks* rather than
reminds. `git commit` / `git push` are heads too since `UNGATED-PRACTICE-AUDIT.4`

## Output

exit `2` + the safe forms. Narrow by construction: only this project's verification heads,
so `git log | tail` and `git diff | tail` never fire
