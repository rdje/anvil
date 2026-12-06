# `scripts/mcp_surface_census.py`

The census finds ANVIL's release binaries through Cargo metadata and
reads their help, including advertised subcommands. It records long
options with any displayed short aliases. Over stdio it reads the MCP
tool schemas, knob catalog and keys of the effective seed-zero config.

```bash
cargo build --release --bins
python3 scripts/mcp_surface_census.py
```

The JSON goes to stdout. Save it under `.cache/scratch/` when comparing
revisions. The December 6, 2026 run counted 220 options across four help
surfaces, 10 MCP tools and 120 catalog entries.
