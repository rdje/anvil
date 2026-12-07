# `scripts/hooks/block_status_destroying_pipe.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

a verification command piped into anything — `cargo test | tail -25` reports **tail's**
status (always `0`), so a failing run reads as a pass and the transcript is truncated on
top. Wired as a `PreToolUse` hook in `.claude/settings.json`, so it *blocks* rather than
reminds. `git commit` / `git push` are heads too since `UNGATED-PRACTICE-AUDIT.4`.

**AN ALLOWLIST OF MEMBERS AGES; THE POPULATION IT WAS DRAWN FROM DOES NOT**
(`UNGATED-PRACTICE-AUDIT.13`, `2026-08-31`). `.4` fixed the script half of the head list and
the repository kept minting verdict carriers: of the **9** tracked `scripts/*.sh` printing the
`<name>: EXIT` line, **1** was a head. The consequence was a **bypass, not a gap** —
`scripts/hygiene.sh --with-tests` runs `cargo +<pin> test`, so the bare command blocked while
the wrapper around it did not. `control_*` and `measure_*` are now **families**, since those
prefixes name controls and measurement instruments whose entire output *is* the evidence.

**TWO EXEMPTIONS, NAMED RATHER THAN IMPLIED.** `ram_guard.sh` is exempt **only with `--log`**:
its `EXIT <n>` line fixes the status half and the log fixes the transcript half, and bare
`ram_guard` answers only the first. `commit_slice.sh` is exempt outright — ruled at `.4`, **not
reversed** at `.13` — because the message-destruction fault is structurally impossible through
it and its transcript is the doctrine driver's, which is cheap and idempotent.

The exception reads `--log FILE` from the first command's wrapper options
before `-- COMMAND`. A path with spaces can be quoted. The next pipeline stage
and the wrapped command's own arguments cannot establish the exception.

Each line is divided into command segments using actual shell operators. Quoted
or escaped bars and separators, output redirections and comments have no effect
on the split. Both `|` and `|&` count as pipes. A logged pipeline leaves later
segments subject to the same check. A complete here-document with a simple
identifier delimiter is skipped when quoted or when its unquoted body has no
expansion or continuation markers. Supported forms include `<<'EOF'`, `<<EOF`,
`<<-EOF`, and multiple bodies in opener order. The opener and later commands
are checked. Expanding, incomplete, or ambiguous forms keep line-based checks.

## Output

exit `2` + the safe forms. Narrow by construction: only this project's verification heads,
so `git log | tail` and `git diff | tail` never fire. The control is
`scripts/hooks/probe_block_status_destroying_pipe.sh` — **86 rows**, and the section to read
is **THE DERIVATION**: it greps every `scripts/*.sh` for the verdict-line convention and
requires each member to be a head or one of the two named exemptions, floored at 6 carriers so
a broken grep is loud rather than comfortable. That join had **no subject** before `.13`,
which is why four carriers landed unguarded. `BLOCK_HOOK=<file>` points the probe at a
`git show HEAD:` baseline — rung R1, no match step to no-op — and `.13`'s widening turns
**14** rows RED there while every MUST-ALLOW row stays green.
