# Claim and work-record checks

See [Toolbox §11](../../TOOLBOX.md).

## What it pinpoints

| Check | Command from the repository root |
| --- | --- |
| Run one claim's published recipe, or use `--changed` for staged claims. | `python3 scripts/reverify_run.py CARD` |
| Find invalid shell syntax and wrapper mismatches. | `python3 scripts/reverify_paste_fidelity_census.py` |
| Find command legs hidden inside a trailing comment. | `python3 scripts/reverify_inert_leg_census.py` |
| Find arrows that the shell treats as redirects. | `python3 scripts/reverify_arrow_census.py` |
| Find doubled-backslash candidates by quoting context. | `python3 scripts/reverify_doubled_backslash_census.py` |
| Find candidate input paths the recipe does not create. | `python3 scripts/reverify_precondition_census.py` |
| Find predictions phrased as expectations about mutable results. | `python3 scripts/reverify_expectation_census.py` |
| Classify the recipes by cost and execution prerequisites. | `python3 scripts/reverify_corpus_cost.py` |
| Summarize an existing tool matrix report in local scratch. | `bash scripts/evidence_digest.sh REPORT anvil-BANK --leaf ID --claim 'CLAIM'` |
| Inspect resume-pointer status over the last `N` commits. | `bash scripts/measure_pointer_staleness.sh N` |
| Compare stored debt positions with a task tree's frontier at a revision. | `python3 scripts/ordered_frontier_position_census.py REV:TREE` |

## Output

The recipe runner prints execution results. The command scans report candidates
for review. The evidence digest derives a local summary, and the two history
commands report their joins and unmatched entries. Use the runner's `--help`
for card selection and the individual script headers for the census options.
