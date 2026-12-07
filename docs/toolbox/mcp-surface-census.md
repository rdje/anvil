# `scripts/mcp_surface_census.py`

The census finds ANVIL's release binaries through Cargo metadata and
reads their help, including advertised subcommands. It records long
options with any displayed short aliases. Over stdio it reads the MCP
tool schemas, knob catalog and keys of the effective seed-zero config.

```bash
cargo build --release --bins
python3 scripts/mcp_surface_census.py --self-test
```

The JSON goes to stdout. Save it under `.cache/scratch/` when comparing
revisions. `--surface-only` prints the collected entry points and schema
fields. The usual census also checks each classification against the
live tool and config fields. Each of the 13 config witnesses uses one
initialized stdio session and checks the full effective config. Queue
or protocol errors include the request ID and server message.
`--self-test` checks that an unclassified option, an absent mapped
property and a missing matrix gate each fail.

The December 6, 2026 run after `MCP-COMPLETENESS.4` classified 227
entries, including 220 options, five actions and two environment
settings. It found 159 MCP paths, 21 local entries and 47 assigned
follow-ups. MCP returns trace text through `generate.trace`; local CLI
file routing is a client-side choice.

After `MCP-COMPLETENESS.3.2`, the same 227 entries include 160 MCP
paths and 46 follow-ups. The 21 local entries are unchanged. The census
checks `--count` against the live `generate_batch.count` property.

After `MCP-COMPLETENESS.3.3.3`, matrix planning brings the count to 198
MCP paths, 21 local entries and eight execution follow-ups. The census
compares gate names from CLI help, the `matrix_plan.gate` schema enum and
the MCP gate catalog.

After `MCP-COMPLETENESS.3.4.3`, the census records 199 MCP entries and
28 local controls, with no gaps. `tool_matrix run` maps to `matrix_run`.
The census checks that its nested plan arguments match `matrix_plan`
and maps ordinary tool selection to `matrix_run.tools` and
`matrix_run.yosys_mode`.

After `KNOB-ERGONOMICS-AND-PRESETS.8c`, the census records 202 MCP entries
and 30 local controls. `anvil plan-target` maps to `plan_target`. The
census reads the actual `cli_option` from each knob catalog entry, and
the flag-spelling control rejects an invented `--steering` option.
