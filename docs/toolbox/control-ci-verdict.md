# `scripts/control_ci_verdict.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether [`ci_verdict.sh`](ci-verdict.md) can tell its **three** outcomes apart, and — the half
that matters more — whether *could not determine* stays out of the other two. Most of its rows
are about that third bucket rather than about pass/fail, because a two-outcome reader is
exactly the instrument this replaced.

**18 rows.** The two concluded verdicts (the real recorded payload, all-success, `cancelled`,
`timed_out`, and `skipped`/`neutral` proved **benign** rather than failing); the
could-not-determine bucket (**no runs**, in-progress, queued, unparseable, a JSON object
instead of an array, and an **unknown conclusion**, which must not fall through to success);
one failure among four clean runs still failing, so a bad row cannot be diluted by good ones;
and pending **outranking** a concluded failure, because a verdict is not final while a run may
still change.

**Row `G` is the one to read.** An empty array is what `gh` returns both for a commit that was
never pushed *and* for an abbreviated sha. Reporting it as success would hand back a green CI
for a commit no runner has ever seen — the fabricated-verdict class in its purest form.

**RUNG R1 THROUGHOUT** ([`0047`](../decisions/0047-negative-control-carrier-is-the-mutation.md)):
every fixture row is a constructed payload fed through `CI_VERDICT_FIXTURE`, so there is no
substitution to mis-type and `exit 9` cannot occur. No file is mutated and the network is
never touched by those rows.

**What the seam does NOT cover, stated rather than left to be discovered.** The fixture
replaces the `gh` **call**, so those rows exercise the classification and the exit-code
discrimination and *not* the invocation. Three things narrow that gap: row `F0` runs **first**
and floors the recorded payload against the three run ids only the `2026-08-27` push has — a
control whose "real recorded failure" was typed from memory is a control testing its author —
and rows `G1`–`G3` exercise the **live**, non-fixture path, `G1` proving a short sha reaches
the same verdict as the full one.

**Row `Z` is `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject probe**, and it is applied to a
copy rather than to the tracked file: with the failing-conclusion set emptied, the recorded
payload must stop reporting a failure. It comes back **`2`** rather than `0`, which is the
stronger result — the three-way split means deleting the bad set turns red into *unclassifiable*,
never into green.

## Output

18 rows PASS/FAIL + exit status; fixtures and per-row transcripts under
`.cache/scratch/control-ci-verdict/`. A row that fails prints the subject's own output
indented beneath it, so a failure is diagnosable without re-running by hand.
