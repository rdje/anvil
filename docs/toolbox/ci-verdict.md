# `scripts/ci_verdict.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

**CI's verdict for a commit — and, above all, when there ISN'T one.** `COMMIT.md` step 11
carries the owner directive of `2026-08-17` ([`0041`](../decisions/0041-owner-standing-directives-recorded-in-layer-c.md)
§(g)) binding every push, and [`0057`](../decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md)
settles that **no gate can carry it**: `DOCTRINE_ENFORCEMENT.md` §4(3) requires a check to be
deterministic and network-free, while CI's verdict is a property of a *run*, lives behind an
API, and does not exist for an unpushed commit. So the obligation is discharged by someone
running something. This is that something.

**It replaces `gh run watch --exit-status`, which cannot run in a non-interactive session at
all.** With no run id and no TTY that command exits **1** printing *"run ID required when not
running interactively"* and watches nothing — an exit code that is not a verdict
(`TOOLBOX.md` §6's conflation, arriving in the workflow rather than in a control). A caller
reading nonzero as *CI FAILED* reports a red run that never ran; a caller treating it as
best-effort reports nothing. It had been prescribed since `2026-08-17` and was never once
executable by the agent asked to execute it.

**Three outcomes, never two**, which is the whole design: `0` every run concluded and none
failed · `1` at least one concluded failing, each named with the `gh run view … --log-failed`
that reads it · `2` **could not determine** — no `gh`, not authenticated, no run for this
commit, a run still in progress at the deadline, an unparseable reply, or a conclusion the
script does not know. Collapsing the third is how the directive would go decorative: folded
into failure it cries wolf on every network hiccup and is ignored within a week; folded into
success it reports a green CI for a commit nobody pushed.

**The abbreviated-sha trap is closed here rather than left for a caller.** `gh run list
--commit` matches only the **full** 40-character sha and returns `[]` for a short one —
measured: `--commit afafc1a` gives `[]`, the full sha gives three runs. An empty array is
indistinguishable from *never pushed*, so every revision is resolved through `git rev-parse`
first and a non-40-character result is a hard refusal.

**An unknown conclusion is not benign.** GitHub's vocabulary is split three ways, and a token
the script has never heard of lands in *could not determine* rather than falling through to
success.

## Output

A per-workflow conclusion list, then the verdict. The last line is always
`ci_verdict: EXIT <n>` as **content** — same reason [`ram_guard.sh`](ram-guard.md) and
[`commit_slice.sh`](commit-slice.md) do it: a pipeline reports its last stage's status, so the
verdict has to survive being piped. `CI_VERDICT_FIXTURE=<file>` replaces the `gh` call with a
recorded payload; it is the seam [`control_ci_verdict.sh`](control-ci-verdict.md) uses, and
what it does **not** cover is stated there.
