# API Reference: Resources & Prompts

Beyond [tools](api-tools.md) (actions), the `anvil-mcp` server exposes two more
MCP capability kinds: **resources** (read-only data, addressed by URI) and
**prompts** (parameterized workflow templates).

## Resources

Resources are read-only blobs addressed by an `anvil://…` URI. List them with
`resources/list` and fetch one with `resources/read`:

```json
{ "jsonrpc": "2.0", "id": 1, "method": "resources/read",
  "params": { "uri": "anvil://catalog/knobs" } }
```

The response wraps the content:

```json
{ "jsonrpc": "2.0", "id": 1, "result": {
    "contents": [ { "uri": "anvil://catalog/knobs",
                    "mimeType": "application/json", "text": "{ … }" } ] } }
```

`resources/read` requires a `uri`; a missing `uri` or an unknown/unresolvable URI
is a protocol error (`-32602`).

`resources/templates/list` returns the five artifact URI templates, even
when the cache is empty. Each entry supplies `uriTemplate`, `name`,
`description` and `mimeType`. Catalogs and the audit log use exact URIs
listed by `resources/list`. [MCP resource templates](https://modelcontextprotocol.io/specification/2026-07-28/server/resources#resource-templates)

```json
{ "jsonrpc": "2.0", "id": 2, "method": "resources/templates/list", "params": {} }
```

HTTP connections share the artifact cache and completed audit records. A
client can read those resources while another client runs a tool. A live
`anvil://catalog/adapters` read shares the workload slot with tools and can
return `1001` while the slot is occupied. Retry that read after the active
workload completes. [MCP transport limits](api-reference.md#transports)

### Static resources (always present)

| URI | mimeType | Content |
| --- | --- | --- |
| `anvil://catalog/knobs` | `application/json` | the default `Config` — the full knob taxonomy with default values (the starting point you edit and pass back as a `config` argument) |
| `anvil://catalog/lanes` | `application/json` | the artifact lane catalog: `{ "default": "dut", "lanes": [ {name, description} … ] }` for `dut` / `microdesign` / `frontend` |
| `anvil://catalog/adapters` | `application/json` | the **downstream adapter catalog**: `{ "adapters": [ { id, binary, present, supports_facts } … ] }`, one entry per registered acceptance tool (today `verilator` / `yosys` / `iverilog` / `sv2v` / `slang`, the last two being the adapters added beyond the three originals — `sv2v`, a SystemVerilog→Verilog-2005 transpile accept/reject column, and `slang`, a strict independent elaborator that is the first **fact-bearing** adapter: `supports_facts = true`, projecting a SCHEMA-DERIVED `--ast-json` view of the top's ports + child instances), so you can discover which tools exist and which are installed (`present` — a live `<binary> --version` probe) over the API alone. The `id` is the token you pass in a `tools` array; `supports_facts` flags an adapter that exposes richer structured facts beyond accept/warn/reject |
| `anvil://catalog/presets` | `application/json` | the **knob preset registry** (`KNOB-ERGONOMICS-AND-PRESETS.2b.2a`): `{ "presets": [ { name, description, overrides } … ] }`, one entry per `--profile` bundle (`arithmetic-heavy` / `deep-hierarchy` / `structured-emission-max` / `sv2023-upopts`). `overrides` is the SCHEMA-DERIVED projection of the preset's `Config` field overrides with the unset knobs filtered out, so you see exactly what a preset changes. Apply one via the `profile` tool argument (below) |
| `anvil://catalog/knob-schema` | `application/json` | the **per-knob catalog** (`KNOB-ERGONOMICS-AND-PRESETS.2b.2b`): `{ "knobs": [ { name, group, ty, default, validation, cli_flag, config_only } … ] }`, one entry per `Config` field — a SCHEMA-DERIVED projection (names + defaults from `Config::default()`, `cli_flag` from the `Overrides` serde shape, `group`/`validation` classified). This is the richer companion to `anvil://catalog/knobs` (the bare `Config::default()` dump, kept unchanged): use it to discover every knob's group, default, validation summary, and whether it has a CLI flag |
| `anvil://catalog/matrix-gates` | `application/json` | Registered matrix gates. Each entry in `gates` has the CLI `flag`, the `scenario_set`, and a `unit_floor` carrying `scope` (`total_at_least` or `per_scenario`) and `units`. Pass the flag to [`matrix_plan`](api-tools.md#matrix_plan). |
| `anvil://audit/log` | `application/json` | Audit trail of completed controlled calls. `validate`, `minimize`, `hunt`, and `divergence` record per-tool details. `matrix_run` records the gate, base seed, effective total units and verdict. |

### Artifact resources (per cached `run_id`)

When `generate`, `generate_batch`, or another tool caches an artifact,
its concrete URIs appear in `resources/list`. To use a template,
substitute the `run_id` from the tool result and, for an analysis, its
`query`. Then pass the expanded URI to `resources/read`.

| URI template | mimeType | Content | Present when |
| --- | --- | --- | --- |
| `anvil://artifact/{run_id}/sv` | `text/x-systemverilog` | the emitted SystemVerilog | any cached artifact |
| `anvil://artifact/{run_id}/introspection` | `application/json` | the introspection document for the artifact | any cached artifact |
| `anvil://artifact/{run_id}/manifest` | `application/json` | the lane's expected-facts manifest | cached microdesign and frontend artifacts |
| `anvil://artifact/{run_id}/include/anvil_dut_assign.svh` | `text/x-systemverilog` | companion output-assignment header | cached DUT artifacts that use the header |
| `anvil://artifact/{run_id}/analysis/{query}` | `application/json` | the latest result for an [`analyze` query](api-tools.md#analyze) | once `analyze` has completed that query for the artifact |

When a tool already returns the concrete URI, pass it through verbatim.
For example, `generate` with seed `42` returns the SystemVerilog URI
`anvil://artifact/494072a81212846d/sv` for the default DUT.
[Artifact URI contract](api-introspection.md#the-introspection-document-envelope)

While cached, an artifact's SystemVerilog, introspection, manifest and
companion header return stable bytes. A new `analyze` call for the same
artifact and query replaces that analysis resource, including when `target`
changes. Keep the inline result if you need that exact projection. The
next completed batch replaces resources retained only by the previous
batch. Replay the same seed, config and stream position to restore an
expired batch resource.

## Prompts

Prompts package the agent loops end-to-end. Each is a parameterized template the
agent fetches with `prompts/get` and then executes by calling the [tools](api-tools.md)
in the order the prompt lays out. **A prompt adds no capability and computes no
new truth** — it is guidance that wires the existing tools into a workflow.

List them with `prompts/list`; render one with `prompts/get`:

```json
{ "jsonrpc": "2.0", "id": 1, "method": "prompts/get",
  "params": { "name": "explain_artifact", "arguments": { "seed": "42" } } }
```

```json
{ "jsonrpc": "2.0", "id": 1, "result": {
    "description": "…",
    "messages": [ { "role": "user", "content": { "type": "text", "text": "…" } } ] } }
```

**Prompt argument rules.** MCP prompt arguments are **strings** (note `"seed":
"42"` above, not `42`). A non-string argument, a missing **required** argument,
or an unknown prompt name is a protocol error (`-32602`).

### The five workflows

| Prompt | Arguments (required\*) | Tool chain |
| --- | --- | --- |
| `find_downstream_bug` | `seed?` (42), `tools?` (verilator,yosys), `yosys_mode?` (without-abc) | `generate` → `validate` → *(on failure)* `minimize` → read `anvil://audit/log` |
| `close_coverage_gap` | `target`\*, `seed?` (42) | `anvil://catalog/knobs` → `dump_config` → raise the gating knob + `introspect` to confirm the metric lit → `validate` |
| `minimize_reproducer` | `seed`\*, `tools?` (verilator,yosys), `yosys_mode?` (without-abc) | `minimize` → inspect `reductions` / surviving failures → read `anvil://audit/log` |
| `triage_tool_failures` | `seed?` (42), `tools?` (verilator,yosys), `yosys_mode?` (without-abc) | `validate` → classify the failing tool/mode from its `argv` + output → `anvil://audit/log` |
| `explain_artifact` | `seed?` (42) | `generate` → `introspect` (construction-truth) → read the `sv` resource → summarize |

(\* = required argument; the rest are optional with the default shown.)

For example, `prompts/get explain_artifact` with `seed = 42` renders a single
`user` message:

```text
Explain a generated artifact from construction-truth — ANVIL records
structure/provenance by construction, so read those facts instead of parsing
the SV.

Run this tool chain in order:
1. `generate` { "seed": 42 } -> `run_id`, `kind`, `top`.
2. `introspect` { "seed": 42 } -> read `artifact`, `config`, and
   `introspection.module_metrics` / `introspection.design_metrics`; these are
   ground truth.
3. `resources/read` `anvil://artifact/<run_id>/sv` -> the emitted SystemVerilog,
   if you need the source.
4. Summarize: lane, top module, width/depth/flop/motif structure, and which
   knobs shaped it. Do not claim whole-module intended behavior — ANVIL
   generates legal structure, not a spec.
```

---

See also: [Tools](api-tools.md) for the actions the prompts orchestrate, and
[Introspection & Analysis Schemas](api-introspection.md) for the document shapes
they read.
