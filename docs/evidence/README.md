# `docs/evidence/` — authored closure evidence

A record ties a checkable conclusion to a revision, a command and an
observed result. The contract is [decision `0030`](../decisions/0030-durable-closure-evidence-citations.md)
and its amendments. `scripts/check_evidence_citations.sh` checks tracked
records and classifies citations.

**Complete target expansion.** The rule is that the members of this collection are exactly the tracked files matching `docs/evidence/anvil-*.md`.
`INVENTORY.md` classifies older bank
names and ordinary project terms. This front door and the inventory
are distinct from the per-bank records.

## Record a result

Author one concise record at `docs/evidence/<bank-name>.md`. Keep the
measured result, its limits and the recipe a reader can run. Include
these fields and an `Observed result` section.

| Field | Rule |
| --- | --- |
| `bank` | Matches the file's stem. |
| `claim` | States the conclusion the run supports. |
| `owning_leaf` | Names the task-tree leaf that owns it. |
| `commit` | Resolves to the revision that contains the code exercised. |
| `date` | Records the run date in `YYYY-MM-DD` form. |
| `command` | Gives the gate invocation with a repository-relative output destination. |
| `report_sha256` | Identifies the observed source report by its SHA-256. |
| `coverage_gaps` | Records the gate's coverage verdict. |

A run made before its banking commit may identify that commit's parent.
Use the revision that contains the implementation actually exercised,
and record a backfill in the result. If the original run cannot be
replayed, state which input or environment is missing. A fresh run is
new evidence with its own basis.

## Regenerate local evidence

Keep reports and corpora under `.cache/anvil-sandbox/`. To produce a
local summary for review, run the gate at the recorded revision, then
use the summary generator in the current checkout.

```bash
scripts/evidence_digest.sh <report.json> <bank-name> \
    --leaf <TREE.LEAF> --claim '<what this backs>' --commit <revision>
```

The default summary destination is
`.cache/anvil-sandbox/evidence-digests/<bank-name>.md`. `--out` accepts a
file under the repository's `.cache/` directory. Generated summaries,
raw reports and corpora stay in ignored storage. The digest self-test
checks coverage-gap extraction and gate-flag reconstruction.

## Cite a record

Cite the bank name or link to its authored record. The citation check
requires every bank-shaped token to resolve to a tracked record or an
inventory classification. The pinned pre-`0030` list in inventory §1
preserves the historical boundary. Inventory §2 classifies project
terms such as binary names and accepts new terms under review.
