# `scripts/commit_slice.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

a commit message destroyed by a cleanup that ran although the commit did **not** land.
`COMMIT.md` steps 7–9 in one process: it clears `git_message_brief.txt` **only** on success,
refuses an empty or missing brief, and ends with `commit_slice: EXIT <n>` so the verdict
survives a pipe

**and a source change landing without the tests that read what it builds.** A staged change
under `src/`, or to `Cargo.toml` or `Cargo.lock`, first has to pass `cargo test --release
--no-fail-fast --lib --bins` plus every target in `tests/` but two, about 36 s once built. A
failure refuses the commit with exit 2, names the failing tests, leaves the brief intact and
writes the whole run to `.cache/scratch/commit-slice/tests.log`. `TRUST-HARDENING.37` broke a test
in the `tool_matrix` binary, and 6 commits carried it because the checks chosen for each slice
never ran that target. The list is read from `tests/`, so a new target joins by existing.

It leaves out `tests/pipeline.rs` and `tests/book_examples.rs`, which take about 4 minutes, so
`COMMIT.md` still asks for the whole `cargo test` on a change that reaches generation. Nothing
checks that, and a plain `git commit` skips this gate altogether.

## Output

the new `HEAD` line on success; on failure, a loud "brief left INTACT" and git's own status;
on failing tests, their names and exit 2
