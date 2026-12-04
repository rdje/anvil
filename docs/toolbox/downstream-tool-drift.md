# Downstream tool version drift

Use the local version check before relying on a previously banked matrix
result. It reads the current gate registry and probes the Verilator,
Yosys and Icarus binaries on `PATH`.

```bash
python3 scripts/downstream_tool_drift.py
python3 scripts/downstream_tool_drift.py --plan case-qualifier-gate
```

Each `Rerun` line names the `tool_matrix` flag and gives the changed or
unavailable version evidence. Use the affected gate's documented
options and a fresh output directory under `.cache/scratch/` when
revalidating. The check itself runs only the version commands.

| Exit | Meaning |
| --- | --- |
| `0` | All selected tools match the versions recorded for their plans. |
| `1` | At least one installed version differs from its recorded version. |
| `2` | The comparison is incomplete or invalid, with no established difference. |

[The baseline table](../downstream-tool-baselines.tsv) is an authored record
of tool versions stated for completed matrix runs. A question mark represents
a missing version for that tool. Plans without a row appear as unrecorded.
Older records may give only the release number. The check compares those
records at release precision, and compares a recorded version suffix when
one is available. Record the observed versions and a reference to the run
when refreshing a baseline after verification.

In the recorded case-qualifier run, Verilator 5.046 and Yosys 0.64 both
accepted the corpus. On the host with Verilator 5.054 and Yosys 0.68+post,
the check returns `1` and names `--case-qualifier-gate`.

The drift control uses three version-only executables on a test
`PATH` under `.cache/scratch/`. With the case-qualifier record's versions,
the scoped command returns `0`. Changing just the Verilator banner from
`Verilator 5.046` to `Verilator 5.047` returns `1` and names the qualifier
gate. An Icarus probe that prints a valid banner and exits unsuccessfully
returns `2` when the other versions match.
