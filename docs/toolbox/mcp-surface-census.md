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
live tool and config fields. `--self-test` verifies that an unclassified
option and an absent mapped property both fail.

The December 6, 2026 run classified 227 entries, including 220 options,
five actions and two environment settings. It found 158 MCP paths,
20 local entries and 49 assigned follow-ups.
