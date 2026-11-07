# `scripts/probe_commit_slice.sh`

Catalogued under **5. Reproducibility & resource safety** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

**which shell separator actually destroys an unlanded message** — the question the KM card
got wrong for a week. Part 1 re-runs the five hand-sequenced shapes against a throwaway repo
whose hook rejects (`&&` is **safe**; `;`, an unconditional next command, and a **piped**
commit are not, because the pipe defeats the `&&`); Part 2 proves the helper above. Row E is
the anti-vacuity control — without it, "preserved" also passes for a truncate that never
runs. Part 3 proves the test gate with a stand-in for `cargo`, so no row builds anything: a
source change is refused when tests fail and lands when they pass, a doc change never runs
them, and a path that merely has `src` in it does not count

## Output

22 rows PASS/FAIL + exit status; sandbox under `.cache/`, rebuilt per run
