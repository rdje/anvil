# API Reference: Tools

The `anvil-mcp` server exposes the tools below, called with `tools/call`.
For the authoritative list at any commit, ask the server itself — it is the
registry, and this page is a description of it:

<!-- book-test: skip — needs the `anvil-mcp` binary on PATH; this is the reader's own environment, not a build artifact the harness can assume -->
```bash
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | anvil-mcp
```

```json
{ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
  "params": { "name": "<tool>", "arguments": { … } } }
```

A successful call returns the result document in `structuredContent`, with
`isError: false`. `content[0].text` carries the same document serialized as
JSON for clients that read text blocks. Tool errors return `isError: true`
and a text message. The examples below show the result document.
[Response examples](api-reference.md#the-error-model)

Each `tools/list` entry includes a display title, tool annotations, and the
`outputSchema` for its `structuredContent`. The schema describes stable
envelope fields and permits additional fields in versioned payloads. The
read-only annotation covers tools that return generated artifacts or read
existing reports. The four controlled tools can create working files and
audit records, and list `readOnlyHint: false` and `destructiveHint: false`.
[MCP tool specification](https://modelcontextprotocol.io/specification/2025-11-25/server/tools#structured-content)

Tools are either **pure** (read-only — no generation side effects, no shell, no
external tools) or **controlled** (they run real downstream tools through the
fixed allow-list, sandboxed + RAM-guarded + audit-logged).

| Tool | Class | One line |
| --- | --- | --- |
| [`generate`](#generate) | pure | build + cache the `(seed, lane, knobs)` artifact, return its `run_id` + resource URIs |
| [`generate_batch`](#generate_batch) | pure | advance one seeded DUT stream and return each position's resource URIs |
| [`plan_target`](#plan_target) | pure | generate one circuit from structural goals and report the observed properties |
| [`matrix_plan`](#matrix_plan) | pure | preview ordered matrix scenarios and effective unit counts |
| [`matrix_run`](#matrix_run) | controlled | validate up to 32 matrix units and return the report |
| [`introspect`](#introspect) | pure | the versioned introspection document for `(seed, lane, knobs)` |
| [`dump_config`](#dump_config) | pure | the effective `Config` after validation |
| [`analyze`](#analyze) | pure | a derived-relation query over the DUT IR graph |
| [`coverage`](#coverage) | pure | the DUT run's achieved-coverage readout (per-knob/category fire rates + histograms) |
| [`coverage_gaps`](#coverage_gaps) | pure | project the gap list out of a recorded `tool_matrix` report |
| [`validate`](#validate) | controlled | run the vetted tools on one artifact; per-tool reports + verdict |
| [`minimize`](#minimize) | controlled | delta-debug a failing `(seed, knobs)` to a smaller reproducer |
| [`hunt`](#hunt) | controlled | the turnkey fuzz → detect → minimize sweep |
| [`divergence`](#divergence) | controlled | classify cross-tool acceptance disagreement |

Common argument types used throughout:

- **`seed`** — `integer ≥ 0`, the deterministic RNG seed.
- **`config`** — `object`, a full effective `Config` exactly as
  [`dump_config`](#dump_config) emits it. Omit for defaults. (DUT lane only.)
- **`profile`** — `string`, a curated preset that replaces the fields it names
  in `config` or in ANVIL's defaults. An explicit `seed` is applied last.
  See [`anvil://catalog/presets`](./api-resources-prompts.md#static-resources-always-present)
  for preset names and the fields each one changes. An unknown name returns a
  tool error. (DUT lane only.)
- **`tools`** — `array` of `"verilator" | "yosys" | "iverilog" | "sv2v" |
  "slang"`. A **fixed allow-list** — no arbitrary commands or binary paths.
  Default `["verilator", "yosys"]`. (`sv2v` is an `sv2v`
  SystemVerilog→Verilog-2005 transpile accept/reject column; `slang` is a strict
  independent SystemVerilog elaborator and the first **fact-bearing** adapter
  (`supports_facts = true` — it projects a SCHEMA-DERIVED `--ast-json` view of
  the top's ports + child instances). Both are absent on most hosts today, so
  selecting one is a friendly no-op until the binary is installed — check the
  [`anvil://catalog/adapters`](./api-resources-prompts.md) `present` field.)
- **`yosys_mode`** — `"without-abc" | "with-abc" | "both"`, default
  `"without-abc"`. `both` runs Yosys twice (two labelled invocations).

---

## Pure tools

### `generate`

Generate an artifact for `(seed, lane, knobs)`, cache it, and return its
content-addressed `run_id` and resource URIs.

CLI `--count` advances one seeded generator through multiple artifact
positions. Growing the count preserves the earlier positions. Successive
seeds passed to `generate` start separate streams. For seed 42, its second
CLI batch artifact differs from the first artifact at seed 43.

**Parameters**

| Name | Type | Required | Default | Notes |
| --- | --- | --- | --- | --- |
| `seed` | integer ≥ 0 | no | `0` | deterministic seed |
| `lane` | `"dut"` \| `"microdesign"` \| `"frontend"` | no | `"dut"` | artifact lane |
| `config` | object | no | defaults | **DUT lane only** |
| `profile` | string | no | none | **DUT lane only**: a curated knob preset (see [`anvil://catalog/presets`](./api-resources-prompts.md)); layered `config → profile → seed` |
| `n_params` | integer ≥ 0 | no | `5` | **microdesign / frontend**: parameter/localparam count |
| `n_children` | integer ≥ 0 | no | `2` | **frontend**: child-instance count |
| `trace` | `"none"` \| `"low"` \| `"medium"` \| `"high"` \| `"debug"` | no | `"none"` | include generator events in the result. `"off"` is an alias for `"none"` |

For signed DUT generation, set `signed_arithmetic_prob` in the full
`config` from `dump_config`. A value such as `0.65` lets a single cone
mix signed and ordinary operators. The CLI uses the same setting as
`--signed-arithmetic-prob`. [Signed scalar operations](knobs.md#signed-scalar-operations)

Set `config.extended_logic_prob` to enable logical connectives, negated
reductions, XNOR and case comparisons. The introspection resource shows
the retained operators in `gates_by_kind` and `num_extended_logic_gates`.
Query `analyze` with `node_drivers` to inspect each operator's name,
operand references and result width.
[Extended logic operators](knobs.md#extended-logic-operators)

Set `config.fsm_state_enum` to declare generated FSM state with an enum.
`fsm_provenance` reports the state declaration kind.
[Enum state declarations](sequential.md#enum-state-declarations)

Set `config.stateful_cone_prob` to add logic around selected memories or FSMs.
For example, set it and `config.memory_prob` to `1.0` with
`config.memory_form` set to `"async-read"` in the configuration from
`dump_config`. To compose an FSM, set `config.fsm_prob` and
`config.stateful_cone_prob` to `1.0`. The XORs appear in `gates_by_kind`.
[Memory paths](construct-inventory.md#combinational-memory-paths) ·
[FSM paths](sequential.md#combinational-fsm-paths)

Set `config.enum_case_outputs` to generate literal-valued case results
with enum declarations. `config.case_mux_prob` controls case selection.
Use `node_drivers` to locate the declared results.
[Enum case results](knobs.md#enum-case-results)

Set `config.two_state_outputs` to declare ordinary outputs as `bit`.
`num_emitted_two_state_output_ports` gives the actual module or design count.
[Two-state outputs](knobs.md#two-state-outputs)

Set `config.integer_output_type` to request a native integer
declaration for matching fixed-width outputs. The metric
`native_integer_output_ports_by_type` reports actual counts by keyword.
[Native integer outputs](knobs.md#native-integer-outputs)

Set `config.direct_packed_array_ports` to put both packed dimensions on
an eligible port declaration. The metric `num_emitted_direct_packed_array_ports`
counts those declarations. [Direct packed-array ports](knobs.md#direct-packed-array-ports)

Set `config.packed_union_output_drives` to route output assignments
through equal-width packed unions. The metric
`num_emitted_packed_output_unions` counts the declarations.
[Packed output unions](knobs.md#packed-output-unions)

Set `config.output_bits_width` to size output forwarding declarations
at elaboration. The width query metrics count the emitted `$bits`
and guarded table `$clog2` calls.
[Elaboration-time output widths](knobs.md#elaboration-time-output-widths)

Set `config.bit_query_prob` to select `$countones`, `$onehot`, and
`$onehot0`. Use `num_bit_query_gates` for the total or
`gates_by_kind` for the individual counts.
[Combinational bit queries](knobs.md#combinational-bit-queries)

Set `config.output_assignment_macros` to expand output assignment
keywords through local macros. The metric
`num_emitted_output_assignment_macros` counts actual invocations.
[Output assignment macros](knobs.md#output-assignment-macros)

Set `config.output_assignment_include` to use the portable assignment
header. The result's `resources.include_files` maps the header's
relative path to its `resources/read` URI. Save it beside the exported
HDL, which is inside `designs` for a grouped artifact.
[Output assignment includes](knobs.md#output-assignment-includes)

Set `config.module_compilation_directives` to wrap each generated
definition in compilation directives. The metric
`num_emitted_module_directive_blocks` counts the wrapped definitions.
[Module compilation directives](knobs.md#module-compilation-directives)

Set `config.width_parameter_type` to `"int"`, `"untyped"`, or `"logic"`
for generated width parameters. The metric
`width_parameter_declarations_by_type` counts actual declarations.
[Width parameter types](knobs.md#width-parameter-types)

Set `config.constant_literal_radix` to `"binary"` to write sized DUT integer
constants in binary. `"hex"` is the default. The artifact and its request
metadata use the selected setting.
[Sized integer literals](knobs.md#sized-integer-literals)

Set `config.unbased_output_select` to `true` with `config.output_generate_form`
set to `"if"` or `"case"`. The metric `unbased_output_select_literals`
reports counts by the actual one-bit selector literal.
[Unbased output selectors](knobs.md#unbased-output-selectors)

Set `config.package_power_widths` to `true` to use packaged integer
width constants in retained concrete power tables. The `sv` resource
contains each package ahead of its module, including in grouped output.
[Package-qualified power widths](knobs.md#package-qualified-power-widths)

Set `config.if_chain_qualifier` to `"unique"`, `"priority"`, or `"unique0"`
alongside the corresponding case-mux chain probability. The metric
`if_chain_qualifiers_by_kind` counts actual qualified chains.
[Qualifiers on procedural if chains](structured-emission.md#qualifiers-on-procedural-if-chains)

Set `config.keep_gate_signal` to mark the first eligible module-scope
gate declaration with `(* keep *)`. The metric
`num_emitted_keep_attributes` counts the emitted annotations.
[Synthesis keep attributes](knobs.md#synthesis-keep-attributes)

**Result** — the artifact descriptor: the `run_id`, the `kind`
(`"module"` / `"design"`), the `top` name, and the `anvil://artifact/<run_id>/…`
resource URIs (`sv`, `introspection`, and `manifest` for the non-DUT lanes).

For a hierarchical DUT with `config.group_design_modules` enabled,
`generate` also returns `grouped_sv_path`, such as
`designs/mod_42_0002.sv`. The `sv` resource contains that file's bytes.
See [Grouped design files](hierarchy.md#grouped-design-files).

**Example**

```json
{ "name": "generate", "arguments": { "seed": 42 } }
```
```json
{ "run_id": "520b57b37baca40a", "lane": "dut", "kind": "module",
  "top": "mod_42_0000",
  "resources": {
    "sv": "anvil://artifact/520b57b37baca40a/sv",
    "introspection": "anvil://artifact/520b57b37baca40a/introspection" } }
```

#### Generation trace

```json
{ "name": "generate", "arguments": { "seed": 42, "trace": "medium" } }
```

A traced result adds `trace.text` and `trace.truncated` to the artifact
descriptor. `low` includes info events, `medium` adds debug events, and
`high` adds trace events. `debug` also includes individual generator
decisions, such as gate selection and interning. The microdesign and
frontend lanes report a lane-start event. Traces have no timestamps or
terminal formatting.

`trace.text` holds a prefix of whole events up to 256 KiB of UTF-8 before
JSON escaping. When `trace.truncated` is `true`, the call produced more
events than the response can hold. The client can save `trace.text` as a
file. The CLI's `--trace-file` writes the full trace to a local destination.
Tracing captures events from the current call. A concurrent generation
request leaves that trace and its artifact descriptor unchanged. Repeating
the same seed, effective settings, and trace level gives the same trace,
`run_id`, and resource URIs.

### `generate_batch`

Generate between 1 and 8 DUT artifacts from one seeded generator. The sequence
matches CLI `--count`. Request a larger count to extend the same sequence.

```json
{ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
  "params": { "name": "generate_batch", "arguments": { "seed": 42, "count": 2 } } }
```

| Name | Type | Required | Default |
| --- | --- | --- | --- |
| `count` | integer from 1 to 8 | yes | |
| `seed` | integer ≥ 0 | no | effective config seed |
| `config` | object | no | defaults |
| `profile` | string | no | none |

The result contains `seed` and an ordered `artifacts` array. Each entry
has the DUT [`generate`](#generate) fields and a zero-based `stream_index`.
Position zero shares the single-artifact `run_id`. Later positions have
their own addresses, and a larger count preserves the earlier ones. For
a hierarchical config, each position is a complete design. Its `sv`
resource contains the combined design in module order.

Read each entry's resource URIs with `resources/read`. The server retains
the latest completed batch and replaces its resources as a unit. The
combined SystemVerilog and introspection text for a batch is limited to
16 MiB. A count or size error leaves the previous batch available. The tool
uses the generation workload slot and its 120-second request budget.

### `plan_target`

Generate one DUT using the same [request fields](api-introspection.md#structural-target-previews)
as `anvil plan-target`. All fields are optional. The default request
previews a combinational leaf with seed `0`.

```json
{ "name": "plan_target", "arguments": {
    "seed": 7, "memory_form": "async-read", "stateful_logic": true, "max_gates": 0
} }
```

The result contains `target`, `checks`, and `introspection`. Each check
reports the requested and observed values and a `met` boolean. This
example reports the async memory and its three XOR gates. The gate limit
has `met: false`, and the preview remains available.

Pass the URI at `introspection.artifact.sv.uri` to `resources/read` for
the exact SystemVerilog. Use `introspection.request.seed` and
`introspection.request.knobs` with ordinary generation to replay it. An
invalid combination, such as selecting both a memory form and an FSM,
returns a tool error. The tool uses the generation workload slot and its
120-second request budget.

### `matrix_plan`

Preview the same scenario set selected by `tool_matrix --list-scenarios`.
The result includes the ordered scenario names, descriptions, seeds and
artifact kinds. It also reports the effective units per scenario, total
units and coverage-gap policy.

| Name | Type | Default |
| --- | --- | --- |
| `gate` | one registered CLI gate flag | default scenario set |
| `base_seed` | integer from 0 to 2⁶⁴ − 1 | `0` |
| `modules_per_scenario` | positive integer | `1` |
| `fail_on_coverage_gap` | boolean | `false` |

Read [the matrix gate catalog](api-resources-prompts.md#static-resources-always-present)
for the registered flags, scenario sets and floors. Pass the flag exactly
as returned, including the leading `--`. An active gate raises the units to
its floor and enables coverage-gap failure.

```json
{ "name": "matrix_plan", "arguments": {
    "gate": "--phase1-gate", "base_seed": 42, "modules_per_scenario": 2
} }
```

This plan returns the 17 default scenarios with a requested count of 2,
an effective count of 59 per scenario and `total_modules: 1003`. The
returned `fail_on_coverage_gap` is `true`. Bounds errors are reported
before a plan is returned.

### `matrix_run`

Run the ordinary validation columns for the default matrix or one
registered gate. The effective plan may contain up to 32 units, including
any increase from the gate's floor. Use [`matrix_plan`](#matrix_plan) to
check the count before running a gate. The example above previews 1,003
units and requires the repository CLI to execute.

| Name | Type | Default |
| --- | --- | --- |
| `plan` | object with the `matrix_plan` arguments | default set, seed `0`, one unit per scenario |
| `tools` | nonempty array of registered adapter IDs | `["verilator", "yosys"]` |
| `yosys_mode` | `without-abc`, `with-abc`, or `both` | `without-abc` |

The focused gates retain the validators they require in the CLI. For
example, `--gate-primitives-gate` requires Verilator and Yosys. A gate that
requires both Yosys modes and Icarus enables those checks automatically.

```json
{ "name": "matrix_run", "arguments": {
    "plan": { "base_seed": 42 }, "tools": ["verilator"]
} }
```

The result contains `ok` and `report`. The report has the same scenario
metrics, tool summaries and coverage gaps as an ordinary CLI matrix run.
Check `report.tool_summary.acceptance` for completed, incomplete and
skipped checks. A completed run can return `ok: false` when a tool check
fails or the selected plan treats a reported coverage gap as a failure.
The report remains available in either case. For the seed-42 example with
Verilator installed, the `verilator` row records 17 accepted units. To
inspect the gaps, pass `report` as the inline input to
[`coverage_gaps`](#coverage_gaps).

This operation takes the shared workload slot and has a 600-second
deadline. Clients that supply a progress token receive updates counting
completed scenarios. The shared progress interval coalesces closely
spaced updates. The compact JSON result is limited to 8 MiB. Paths
in the report describe files within the temporary workspace, which is
removed after the call. Save the returned report on the client to keep it.
Use the repository CLI for a persistent corpus (`--out`) and checkpoint
reuse (`--resume`). The optional `--diff-sim` and `--divergence` columns
use the local matrix toolchain and corpus. Netlist equivalence and its
cycle and time limits belong to the CLI's solver setup.

### `introspect`

Return the versioned **introspection document** for `(seed, lane, knobs)` — the
config echo plus metrics (DUT), or the lane-manifest resource pointer
(microdesign / frontend). Accepts `seed`, `lane`, and the selected lane's
`config`/`profile` or `n_params`/`n_children` arguments. Use
[`generate`](#generate) for a trace. Every field is `SCHEMA-DERIVED`.
Full envelope: [Introspection & Analysis
Schemas](api-introspection.md).

```json
{ "name": "introspect", "arguments": { "seed": 42 } }
```
```json
{ "schema_version": "1.75", "anvil_version": "0.1.0", "lane": "dut",
  "request": { "seed": 42, "lane": "dut", "knobs": { "…": "Config" },
               "run_id": "520b57b37baca40a" },
  "artifact": { "kind": "module", "top": "mod_42_0000",
                "sv": { "uri": "anvil://artifact/520b57b37baca40a/sv",
                        "bytes": 72103 } },
  "introspection": { "module_metrics": { "…": "Metrics" },
                     "coverage_readout": { "…": "achieved coverage readout" } },
  "warnings": [ "coverage section absent: single-artifact generate" ] }
```

### `dump_config`

Return the **effective `Config`** after applying any preset and validating the
result. Call this tool without `config` to obtain a complete configuration you
can edit and pass to another tool.

**Optional parameters** are `seed`, `config` and `profile`.

```json
{ "name": "dump_config", "arguments": { "seed": 42 } }
```
```json
{ "seed": 42, "min_width": 1, "max_width": 64, "flop_prob": 0.3, "…": "…" }
```

For example, `deep-hierarchy` sets the maximum hierarchy depth to `3`, even
when the supplied `config` sets it to `1`. An explicit `seed: 7` changes the
configuration's seed to `7`. Inspect the result of `dump_config` to see which
settings the tools will use.

### `analyze`

Answer a derived-**relation** query over the DUT `(seed, config)` IR by pure
graph traversal — relations, never behaviour (no shadow simulator). The result
schemas are documented on [Introspection & Analysis Schemas](api-introspection.md);
this entry covers the call surface.

Omit `config` to start from the default knobs. To change knobs, pass the whole
effective configuration object from `anvil --dump-config` or the `dump_config`
tool. An explicit `seed` overrides the seed inside that object. [Dump config](#dump_config)

**Parameters**

| Name | Type | Required | Default | Notes |
| --- | --- | --- | --- | --- |
| `seed` | integer ≥ 0 | no | `0` | |
| `config` | object | no | defaults | DUT lane only |
| `profile` | string | no | none | a curated knob preset (see [`anvil://catalog/presets`](./api-resources-prompts.md)) |
| `query` | `"output_support"` \| `"input_reach"` \| `"flop_reset_provenance"` \| `"module_reachability"` \| `"flop_dependencies"` \| `"memory_provenance"` \| `"fsm_provenance"` \| `"node_drivers"` \| `"node_readers"` \| `"instance_provenance"` \| `"instance_input_bindings"` \| `"longest_path"` \| `"node_reach"` \| `"reach_path"` | no | `"output_support"` | the relation kind |
| `target` | string | no | all | meaning depends on `query` (below) |

`target` by query: `output_support` → an output port name or `"flop:<id>"` (the
flop's data and enable cones); `input_reach` → a source (input name, `"flop:<id>"` Q, or
`"<instance>.<port>"`); `flop_reset_provenance` → `"flop:<id>"`;
`module_reachability` → a module name; `flop_dependencies` → `"flop:<id>"`;
`memory_provenance` → `"mem:<id>"`; `fsm_provenance` → `"fsm:<id>"`;
`node_drivers` / `node_readers` / `node_reach` / `reach_path` → `"node:<id>"`; `instance_provenance`
(design-only) / `instance_input_bindings` → a child instance name; `longest_path` →
an output port name or `"flop:<id>"` (the `output_support` namespace); `node_reach` →
`"node:<id>"` (the output ports and flop data or enable inputs it reaches);
`reach_path` → `"node:<id>"` (one representative longest combinational fan-OUT
path from the node forward to a boundary sink — an output port name or `"flop:<id>"` — the
forward complement to `longest_path` and the path-witness for `node_reach`). Omit `target` for
*every* element.

**Errors** — an unknown `query` or `target` → protocol error `-32602`.
An unknown target error names the target and the query. In the seed-42
hierarchy example, requesting `instance_input_bindings` for `u0` returns
`` unknown target `u0` for query `instance_input_bindings` ``. Use the generated
instance name `u_0`. [Hierarchy example](agent-mcp.md#instance_input_bindings--per-child-instance-input-bindings-the-parent-side-dual)

**Result** — a `DerivedAnalysisDocument` (the `introspect` envelope with an
`analysis` payload). The server retains the latest result for the artifact
and query at `anvil://artifact/<run_id>/analysis/<query>`. A subsequent call
for the same artifact and query replaces that resource even when it
requests a different `target`.

```json
{ "name": "analyze",
  "arguments": { "seed": 7, "query": "output_support", "target": "o_0" } }
```
```json
{ "schema_version": "1.75", "lane": "dut", "request": { "seed": 7, "run_id": "…" },
  "analysis": { "query": "output_support",
    "results": [ { "target": "o_0", "support_inputs": ["i_1"],
                   "support_flops": [], "support_instance_outputs": [],
                   "cone_nodes": 3, "cone_depth": 2 } ] } }
```

### `coverage`

Return the DUT `(seed, config)` run's **achieved-coverage readout** — the **read**
half of [coverage steering](agent-mcp.md#coverage-steered-generation). A pure
projection of the metrics ANVIL already records (no new truth, no tool spawn); the
same readout is also embedded in [`introspect`](#introspect)'s `coverage_readout`.
DUT lane only.

**Parameters:** `seed`, `config`, `profile` (all optional — same shape as
`dump_config`).

**Result** — a `CoverageDocument` (the `introspect` envelope with a `coverage`
payload): `knob_fire_rates` and `category_fire_rates` (each `{ attempts, fires,
fire_rate }`, where `fire_rate = fires / attempts` over the construction-time
rolls), plus the `gate_kind_histogram`, `gate_operand_count_histogram`, and
`gate_depth_histogram`. For a hierarchy `design` the counts aggregate across all
child modules. `fire_rate` is rounded to parts-per-million so the document is
byte-stable; `attempts`/`fires` are the exact integers.

```json
{ "name": "coverage", "arguments": { "seed": 42 } }
```
```json
{ "schema_version": "1.75", "lane": "dut", "request": { "seed": 42, "run_id": "…" },
  "coverage": {
    "knob_fire_rates": { "flop_prob": { "attempts": 295, "fires": 36, "fire_rate": 0.122034 } },
    "category_fire_rates": { "state": { "attempts": 331, "fires": 53, "fire_rate": 0.160121 } },
    "gate_kind_histogram": { "and": 136, "mux": 158 },
    "gate_operand_count_histogram": { "2": 497, "3": 269 },
    "gate_depth_histogram": { "1": 21, "2": 26 } } }
```

### `coverage_gaps`

Project the already-computed coverage-gap list out of a recorded
`tool_matrix_report.json`. **Read-only**: no generation, no tool spawn, no
recompute — the single gap computation stays in `tool_matrix`.

**Parameters** (provide exactly one):

| Name | Type | Required | Notes |
| --- | --- | --- | --- |
| `report` | object | one of | the parsed `tool_matrix_report.json`, inline (no filesystem access) |
| `report_path` | string | one of | path to a file named `tool_matrix_report.json`, read + parsed read-only (never executed). Any other file name is refused, and so is any path over HTTP, where a client passes `report` instead. |

**Result** — the recorded `coverage_gaps` array, a `gap_count`, the dark `saw_*`
coverage facts (recorded booleans still `false`), and the downstream tool
pass/fail counts.

```json
{ "name": "coverage_gaps", "arguments": { "report_path": "./tool-matrix/tool_matrix_report.json" } }
```
```json
{ "gap_count": 0, "coverage_gaps": [], "dark_facts": [],
  "verilator": { "pass": 1005, "fail": 0 } }
```

---

## Controlled tools

Controlled tools select downstream programs from a **fixed allow-list**
(<!--enum:adapter-ids-->`verilator` / `yosys` / `iverilog` / `sv2v` / `slang`<!--/enum:adapter-ids-->).
ANVIL chooses the per-run sandbox directory, the RAM guard can decline work
under memory pressure, and completed reports are logged to `anvil://audit/log`.

ANVIL checks its generated circuit before emitting the SystemVerilog or
starting a downstream program. If that check fails, `validate` returns a tool
error describing the generator's validation failure. The CLI's `anvil hunt`
and the MCP `hunt` tool record it as `generator_invalid_artifact` and go on to
the next seed.
For warnings or rejections from a downstream program, check its language mode
and supported syntax before attributing the result. See
[Acceptance divergence across tools](synthesizability.md#acceptance-divergence-across-tools).

### `validate`

Generate the `(seed, config)` DUT artifact into a sandbox and run the selected
vetted tools on it; return structured per-tool reports + an overall verdict.

**Parameters:** `seed`, `config`, `tools` (default `["verilator","yosys"]`),
`yosys_mode` (default `"without-abc"`).

**Result** — a `ValidateReport`: `run_id`, `lane`, `kind`, `top`, `sandbox`, a
`tools` array of per-tool `ToolInvocation`s (`tool`, `argv`, `success`,
`exit_code`, `stdout_log`/`stderr_log`, `error`), the overall `ok`, and a
`declined` reason if the RAM guard stopped early or no selected tool could run.
Yosys `both` yields two entries. Check `tools_not_run` for selected adapters
that did not start or could not read the artifact format.

For a failed tool entry, read `error` first. If the verdict already includes
an explanation, the reply keeps it. If the tool writes a diagnostic,
`error` can carry a preview of its stderr, with stdout as a fallback.
The preview is capped at 4,096 UTF-8 bytes and marks truncation.
If an inherited output pipe stays open, ANVIL keeps diagnostics already
read when its bounded wait for the pipe expires.
In macOS local sessions, timeouts and cancellations use the validator's
process ID to find and stop its current descendants. This works when the
host restricts the system process-listing service.

For example, the entry for a validator that exits with an unsupported
option can include these fields.

```json
{
  "tool": "verilator",
  "success": false,
  "exit_code": 2,
  "error": "Unsupported lint option"
}
```

> **Where the sandbox lands.** ANVIL writes its working data on **your
> project's own filesystem volume**, never the OS temp directory: it uses
> `$ANVIL_SANDBOX_ROOT` if you set it, otherwise
> `<project root>/.cache/anvil-sandbox`, where the root is the nearest
> ancestor holding a `.git` or `Cargo.toml` marker (falling back to the
> current directory). A temp directory would sit on a different volume
> whenever the project lives on a mounted disk, and is purged behind your
> back — which is fatal for an artifact you intended to keep. The
> MCP removes the run directory before returning the reply. The log names
> describe files produced during the run. For full output, read the
> generated artifact and run the same validator locally.
>
> **Why the directory ends in `-p<pid>`.** `run_id` is a *content address*, so
> two runs of the same `(seed, knobs)` agree on it by design — and would
> otherwise agree on the whole directory, under a root two processes on one
> checkout both resolve. Since the directory is removed on the way out, two
> concurrent runs at one seed had one of them delete the sandbox from under a
> tool the other was still running. The process id separates the directory and
> leaves the address alone: **`run_id` is unchanged**, and it stays what you
> reproduce from and resolve `anvil://artifact/<run_id>/…` by.

```json
{ "name": "validate", "arguments": { "seed": 42, "tools": ["verilator", "yosys"] } }
```
```json
{ "run_id": "3f1c…", "lane": "dut", "kind": "module", "top": "mod_42_0000",
  "sandbox": ".cache/anvil-sandbox/anvil-validate-3f1c…-p8421",
  "tools": [ { "tool": "verilator", "success": true, "exit_code": 0, "error": null },
             { "tool": "yosys-without-abc", "success": true, "exit_code": 0, "error": null } ],
  "ok": true, "declined": null }
```

### `minimize`

Delta-debug a failing `(seed, config)` to a smaller failing reproducer, using
`validate` as the failure oracle: shrink size bounds and disable optional motifs
while a downstream tool still rejects the artifact. Deterministic, **seed held
fixed** (it pins the reproducer), budget-bounded. It searches only the *input*
`(seed, knobs)` space — it never mutates emitted RTL.

**Parameters**

| Name | Type | Required | Default | Notes |
| --- | --- | --- | --- | --- |
| `seed` | integer ≥ 0 | no | `0` | held fixed |
| `config` | object | no | defaults | the failing knob profile |
| `tools` | array | no | `["verilator","yosys"]` | the oracle tools |
| `yosys_mode` | enum | no | `"without-abc"` | |
| `max_oracle_calls` | integer ≥ 1 | no | `200` | hard ceiling on `validate` evaluations |

**Result** — a report with `reproduced_initial` (`false` ⇒ the case is
downstream-clean, nothing to shrink), `reductions` (which knobs shrank), and
`final_validation` (the surviving failing-tool reports), plus the minimized
`run_id`.

```json
{ "name": "minimize", "arguments": { "seed": 99, "config": { "…": "the failing Config" } } }
```

### `hunt`

The **turnkey loop**: fuzz a deterministic seed sweep, run the vetted tools on
each artifact, detect any reject/warning (and, with `diff_sim`, a cross-simulator
trace mismatch; and, with `divergence`, a cross-tool acceptance disagreement),
auto-`minimize` eligible failures, and return a structured `HuntReport`. For
findings with generated RTL, read the source and introspection from
`anvil://artifact/<run_id>/{sv,introspection}`. A
`generator_invalid_artifact` finding supplies the seed, run ID and validation
diagnostic in the report. That circuit failed validation before emission, so
the server creates no artifact resources for it.

**Parameters**

| Name | Type | Required | Default | Notes |
| --- | --- | --- | --- | --- |
| `seed` | integer ≥ 0 | no | config's seed | base seed; the sweep fuzzes `seed .. seed+seeds` |
| `seeds` | integer 1–256 | no | `16` | number of consecutive seeds |
| `config` | object | no | defaults | the knob profile every seed uses |
| `profile` | string | no | none | a curated knob preset, layered on `config` |
| `tools` | array | no | `["verilator","yosys"]` | |
| `yosys_mode` | enum | no | `"without-abc"` | |
| `minimize` | boolean | no | `true` | shrink eligible failures |
| `max_oracle_calls` | integer ≥ 1 | no | `200` | per-failure minimize ceiling |
| `diff_sim` | boolean | no | `false` | also check cross-simulator trace agreement. If a simulator is absent the seed stays clean and was not compared, and the result says so |
| `divergence` | boolean | no | `false` | Compare cross-tool acceptance results. Disagreements and timeouts keep their original artifacts. |

**Result** — a `HuntReport`: `lane`, `base_seed`, `seeds`, a `verdicts` array
(per-seed `run_id` + verdict), a `failures` array (each with `seed`, `run_id`,
`failing_tool`, `detection`, the minimized reproducer, …), and a `summary`
(`n_clean`, `n_failures`). A clean sweep (`n_failures = 0`) is the expected
steady state. `detection` names what happened, including `reject`, `warning`, `crash`,
`timeout` and `interrupted`. A run that exits normally carries neither `signal` nor
`timed_out`.

Hunt findings record checkout paths relative to the project root in `failing_argv`,
`divergence.sandbox`, diagnostic lines, and the CLI's `bundle.path`. For example, a
default sandbox appears as `.cache/anvil-sandbox/anvil-validate-…`. The report
describes the original tool run, whose sandbox may have been removed.

```json
{ "name": "hunt", "arguments": { "seed": 1, "seeds": 16, "tools": ["verilator","yosys"] } }
```
```json
{ "lane": "dut", "base_seed": 1, "seeds": 16,
  "verdicts": [ { "seed": 1, "run_id": "…", "ok": true }, "…" ],
  "failures": [], "summary": { "n_clean": 16, "n_failures": 0 } }
```

**`ok` covers the tools that ran.** `hunt` and `validate` test the text the CLI writes
for the same `(seed, config)`, at the config's `sv_version`, and Verilator runs in the
matching `--language` when that is not the default. Yosys and Icarus cannot parse
`union soft`, so on a seed that holds it they are not run, and `tools_not_run` says so,
per verdict and in the summary. A tool that could not start at all is reported the same
way, since it has said nothing about the design: a missing tool is not a bug in that
tool, and one tool answering while another never started is not a disagreement. A seed
where no selected tool could run is `declined`, neither clean nor a finding. Neither
field appears when every tool ran:

```json
{ "verdicts": [ { "seed": 1, "run_id": "…", "ok": true,
    "tools_not_run": [ { "tool": "yosys",
      "reason": "the artifact holds union soft, an IEEE 1800-2023 construct this tool cannot parse" } ] } ],
  "summary": { "n_clean": 1, "n_failures": 0, "tools_not_run": { "yosys": 1 } } }
```

**With `diff_sim: true`, `ok` alone does not say the simulators agreed.** A seed stays
`ok` when the check could not run, so each verdict that reached it carries a `diff_sim`
object and the summary tallies them. Neither appears when the check was not asked for.
This is the same sweep with `iverilog` missing:

```json
{ "verdicts": [ { "seed": 1, "run_id": "…", "ok": true,
    "diff_sim": { "ran": false, "success": false, "n_samples": 0,
                  "skip_reason": "iverilog and/or verilator absent from $PATH",
                  "masked_tokens": 0, "compared_tokens": 0 } } ],
  "summary": { "n_clean": 1, "n_failures": 0,
    "diff_sim": { "n_asked": 1, "n_ran": 0, "n_not_run": 1, "n_faulted": 0,
                  "compared_tokens": 0, "masked_tokens": 0 } } }
```

| Field | Meaning |
| --- | --- |
| `n_asked` | Seeds that reached the check, which are those every tool accepted |
| `n_ran` | Seeds where both simulators ran and their traces were compared |
| `n_not_run` | Seeds where it could not run. `skip_reason` on the verdict says why |
| `n_faulted` | Seeds where a simulator failed on the design. Each is also a finding, named `crash`, `timeout`, `interrupted` or `reject`, with the simulator's own name in `failing_tool` and the details in `diff_sim.fault` |
| `compared_tokens` | Comparisons performed |
| `masked_tokens` | Comparisons skipped because one side was unknown. The shared zero start covers memories and resetless flops. A nonzero count records unknowns that remain in the trace |

### `divergence`

The acceptance comparison generates the `(seed, config)` DUT, runs the
selected tools, and reports differences among their verdicts. Check the
tools' language modes and supported subsets before attributing a disagreement.
Each divergent `run_id` is cached. To compare several seeds in a sweep, call
[`hunt`](#hunt) with `divergence: true`.

**Parameters:** `seed`, `config`, `tools` (default `["verilator","yosys"]`;
**≥ 2 labelled tools** must run for a divergence to be possible — `yosys_mode:
"both"` alone yields two labels), `yosys_mode` (default `"without-abc"`; `both`
contributes two labelled verdicts, so a without-abc-vs-with-abc disagreement is
itself a divergence).

> The tool-version-vs-version axis (one tool *kind*, two caller-supplied
> binaries) is a **library surface only** — deliberately **not** exposed here,
> because an allow-listed kind with an arbitrary caller-supplied binary path is a
> larger trust surface than the fixed-binary controlled tools. See
> [Acceptance divergence across tools](synthesizability.md#acceptance-divergence-across-tools).

**Result** — a `DivergenceReport`: `run_id`, `lane`, `kind`, `top`, `sandbox`, a
`verdicts` array of per-tool decisions, `diverged`, the classified `divergences`
(each `{ kind, tools }` with `kind` = `accept_reject` / `accept_warn` / `warn_reject`),
and optional `declined`. Crashes count on the rejecting side and keep the
`crash` verdict. Timeouts, interruptions, and failed starts stay in the
individual tool results. Here the no-ABC Yosys run reached its deadline.

```json
{ "name": "divergence", "arguments": { "seed": 42, "tools": ["verilator","yosys"], "yosys_mode": "both" } }
```
```json
{ "run_id": "3f1c…", "lane": "dut", "kind": "module", "top": "mod_42_0000",
  "sandbox": ".cache/anvil-sandbox/anvil-divergence-3f1c…-p8421",
  "verdicts": [ { "tool": "verilator", "verdict": "accept", "exit_code": 0 },
                { "tool": "yosys-without-abc", "verdict": "timeout", "exit_code": null },
                { "tool": "yosys-with-abc", "verdict": "accept", "exit_code": 0 } ],
  "diverged": false, "divergences": [] }
```

---

See also: [Resources & Prompts](api-resources-prompts.md) for the `anvil://…`
data each tool caches, and [Introspection & Analysis Schemas](api-introspection.md)
for the `introspect` / `analyze` document shapes.

## Provenance

<!--provenance-->
- Named presets and override order: `KNOB-ERGONOMICS-AND-PRESETS.2b.2a`.
- Validation before emission: `SIGNOFF-AUTOMATION-EXPANSION.4a`.
<!--/provenance-->
