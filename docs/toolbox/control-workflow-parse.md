# `scripts/control_workflow_parse.sh`

Catalogued under **6. Gate quality** of [`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which
carries this instrument's one-line summary and its invocation.

## What it pinpoints

whether `WORKFLOW-PARSE` can fire — its first row replays the **real** `2026-06-21` line
that kept a workflow from ever being scheduled, so if that row stops firing the gate has
stopped protecting what it was written for. Asserts the near-misses silent (the block-scalar
repair, a quoted value, a colon with no following space, the `on:` key YAML 1.1 reads as
boolean true, a multi-document file), and proves the **missing-parser** path fails *loudly
and by name* rather than skipping — on a PATH built to exclude `ruby`, since trimming `PATH`
is not enough where `ruby` lives beside `git` in `/usr/bin`

## Output

13 rows PASS/FAIL + exit status; sandbox under `.cache/`, rebuilt per run
