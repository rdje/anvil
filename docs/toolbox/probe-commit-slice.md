# `scripts/probe_commit_slice.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

The probe checks which shell separators clear a commit message after Git
returns a rejection. A rejected command short-circuits `&&`. A semicolon
or an unconditional next command still reaches cleanup. A pipeline without
`pipefail` reports its last command's status, so a successful `tail` also
allows cleanup after `&&`. An accepted command confirms the cleanup is reachable.

The probe runs the real wrapper against private Git and Cargo commands.
The Git stand-in reads a staged-path list and records the exact message on
acceptance. The assertions compare message bytes, commit attempts, exit status
and the final verdict. The Cargo stand-in records its arguments and supplies
a controlled test status. Source paths and the lockfile exercise the test
gate. Documentation paths exercise the path filter. The ordinary commit
workflow provides real Git and hook integration evidence.

## Output

22 pass or fail rows and an exit status. Each run has its own directory in
`.cache/scratch/`, removed on exit. The probe creates no Git repository,
stages no files and builds no Rust targets.
