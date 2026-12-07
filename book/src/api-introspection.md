# API Reference: Introspection & Analysis Schemas

This page documents the **document shapes** the [`introspect`](api-tools.md#introspect)
and [`analyze`](api-tools.md#analyze) tools return (and that
`anvil --introspect` prints): the introspection envelope, the fourteen `analyze`
query result arrays, and the `schema_version` stability contract. The exact,
field-by-field wire contract is
[`docs/AGENT_INTROSPECTION_SCHEMA.md`](https://github.com/rdje/anvil/blob/main/docs/AGENT_INTROSPECTION_SCHEMA.md);
this page is the navigable summary.

All of it is **`SCHEMA-DERIVED`**: every field is a projection of something ANVIL
already computed by construction (`Config`, `Metrics` / `DesignMetrics`, the IR
graph). No new truth, no behavioural oracle.

## `anvil --introspect` (one-shot DUT CLI)

Add `--introspect` to a **single-artifact DUT** run (`--count 1`, omit `--out`)
to print the introspection document to stdout.

<!-- book-test: skip — illustrative invocation; the runnable `cargo run --release -- --seed 42 --introspect` proof lives in the agent-mcp tutorial chapter -->
```bash
anvil --seed 42 --introspect
```

The `introspect` MCP tool returns the same document for the matching DUT
request. For microdesign and frontend, select the corresponding `lane` in
the [MCP introspection request](api-tools.md#introspect). Their standalone CLI
commands emit SystemVerilog and an expected-facts manifest.

## The introspection document envelope

Every document is a thin, versioned envelope:

```json
{
  "schema_version": "1.75",
  "anvil_version": "0.1.0",
  "lane": "dut",
  "request": {
    "seed": 42,
    "lane": "dut",
    "knobs": { "…": "the full effective Config" },
    "run_id": "520b57b37baca40a"
  },
  "artifact": {
    "kind": "module",
    "top": "mod_42_0000",
    "sv": { "uri": "anvil://artifact/520b57b37baca40a/sv", "bytes": 72103 },
    "sv_sha256": null,
    "manifest": null
  },
  "introspection": {
    "module_metrics": { "avg_fanout": "…", "num_falling_edge_flops": 0,
                        "num_resetless_flops": 0,
                        "num_enabled_flops": 0,
                        "num_signed_gates": 0,
                        "num_guarded_arithmetic_gates": 0,
                        "num_extended_logic_gates": 0,
                        "gates_by_kind": { "…": "…" } },
    "coverage_readout": { "knob_fire_rates": { "…": "…" }, "category_fire_rates": { "…": "…" },
                          "gate_kind_histogram": { "…": "…" } }
  },
  "warnings": [ "coverage section absent: single-artifact generate, not a tool_matrix run" ]
}
```

| Field | Meaning |
| --- | --- |
| `schema_version` | the document schema version (currently `1.75`) — see [stability](#schema_version-stability-contract) |
| `anvil_version` | the generating `anvil` crate version |
| `lane` | `dut` / `microdesign` / `frontend` |
| `request` | the echoed `seed` / `lane` / `knobs`, the content-addressed `run_id`, and the DUT `stream_index` when greater than zero |
| `artifact` | the descriptor: `kind` (`module` / `design`), `top`, the `sv` resource pointer (`uri` + byte length — never inlined), optional `sv_sha256`, and the lane `manifest` pointer |
| `introspection` | the payload (below) |
| `warnings` | non-fatal notes (e.g. coverage is absent for a single artifact) |

An absent `request.stream_index` means position zero. To replay a DUT
at position `i`, call [`generate_batch`](api-tools.md#generate_batch) with
the echoed seed and knobs and a count of at least `i + 1`.

A hierarchical DUT with `group_design_modules` enabled carries
`artifact.grouped_sv_path`, the relative destination used by directory
output. Read `artifact.sv.uri` for the file bytes. The field is absent
for flat modules and ordinary per-module layouts.

ANVIL decodes its serialized floating-point metrics back to the original
binary64 values. This preserves fractional metrics such as `avg_fanout` when
a document is parsed again.

**Payload by artifact kind:**

- a **module** carries `module_metrics` — exactly `metrics::compute(&module)`, the
  same metrics the manifest carries, re-projected under a stable key;
- a **design** carries `design_metrics` plus a per-child `modules` list;
  the per-child entries are `module_metrics` objects too, so every fact below
  is available at both levels of a hierarchical run;
- the **microdesign / frontend** lanes carry the expected-facts manifest
  (`microdesign_manifest` / `frontend_manifest`), also served as the
  `anvil://artifact/<run_id>/manifest` resource.

Since schema `1.12`, a DUT **module** or **design** also carries
`coverage_readout` — the achieved-coverage readout (below).

`coverage` (the matrix `saw_*` facts) is **absent** for a single artifact — a
lone module cannot prove a `saw_*` coverage fact; that coverage is a property of a
`tool_matrix` sweep, and the document says so in `warnings`. It is **distinct**
from the per-run `coverage_readout`, which every DUT artifact carries.

### Motif presence is on `module_metrics` (schema `1.29`)

`design_metrics` is **absent** from a `module` document — a flat run generates
no `Design` — so any fact that lives only there is unreachable in the default
lane. That used to include the three richer motifs, whose only counters were
the `design_metrics` fields `num_fsm_modules`, `num_mealy_fsm_modules`,
`num_memory_modules`, `num_packed_aggregate_modules` and
`num_array_packed_aggregate_modules`, each of which counts **modules**.

Since `1.29`, `module_metrics` carries the per-module counts directly:

| key | what it counts |
| --- | --- |
| `num_fsms` | generated-encoding FSM blocks in this module |
| `num_mealy_fsms` | of those, how many are Mealy (`<= num_fsms`) |
| `num_memories` | inferrable memory blocks in this module |
| `num_packed_aggregate_groups` | packed-aggregate interface **sides** projected: `0`, `1` or `2` |
| `num_array_packed_aggregate_groups` | of those, how many are `ArrayPacked` rather than `StructPacked` |

All five read `0` under the default knobs, so a consumer diffing a default
`1.29` document against a `1.28` one sees five new keys and no changed value.

Two reading notes worth carrying:

- **`fsms_merged` is not a presence count.** It counts FSM blocks the
  state-sharing pass merged *away*, so it reads `0` on a module carrying a real
  FSM. Use `num_fsms`.
- **The aggregate counts are sides, not a presence bit.** A module carries at
  most one packed-aggregate layout whose input and output groups are
  independently optional, so `2` means both halves of the interface were
  projected and `1` means one was.

### Sequential leaf definitions and instances

`design_metrics.num_sequential_leaf_modules` counts library leaf definitions
with flops, memories, or FSMs. `num_combinational_leaf_modules` counts the
other leaf definitions. Each definition contributes once, even if it is
unused. `num_sequential_instances` and `num_combinational_instances` count
occurrences in the instantiated hierarchy. An occurrence is sequential if
its module or a descendant carries state.

```bash
cargo run --release -- --seed 3 --hierarchy-depth 1 --num-leaf-modules 1 \
  --num-child-instances 2 --fsm-prob 1 --introspect
```

This example reports one sequential leaf definition and two sequential
instances. Both combinational counts are zero.

### Retained memory forms (schema `1.40`)

`num_async_read_memories`, `num_byte_write_memories` and
`num_true_dual_port_memories` count retained blocks of each form. A flat
run with `--memory-prob 1 --memory-form byte-write` reports one byte-write
memory in `module_metrics`. If one library module contains that memory
and four instances reuse it, `design_metrics` still reports one block.
`num_memory_modules` counts definitions containing any memory, including
the legacy forms. Reading an older report defaults absent counts to zero.

### Retained guarded arithmetic (schema `1.38`)

`num_guarded_arithmetic_gates` counts the settled `guarded_div`, `guarded_rem`,
`square` and `cube` gates. Read `module_metrics.gates_by_kind` for the individual
operation counts. `design_metrics.num_guarded_arithmetic_gates` sums each
emitted module definition once, including definitions reused by several
instances. Older metric reports read back with zero when the count is absent.

### Emitted instance arrays (schema `1.49`)

`num_emitted_instance_arrays` counts array declarations.
`num_emitted_instance_array_elements` counts the child instances within
those declarations. `design_metrics` sums each emitted definition once,
even when multiple parents instantiate it. `num_instances` continues to
count the logical instances. Both new counts default to zero in older
reports.

The `modules[]` entry for an arrayed parent carries a map named
`instance_array_elements`. For example, `{"u_2":"u_2[1]","u_3":"u_2[0]"}`
maps original logical identities to HDL names local to that parent.
The map is absent for a module with scalar instances only.

### Emitted gate primitives (schema `1.51`)

`num_emitted_gate_primitives` counts source declarations.
`num_elaborated_gate_primitive_lanes` counts the scalar instances
after expanding the generate loops. A scalar gate contributes one to
each counter, and a four-bit gate contributes one declaration and
four lanes. Design counts sum emitted definitions. Missing fields in
older reports default to zero.

### Emitted portless children (schema `1.52`)

`num_emitted_no_port_module_headers` counts module definitions with no port list.
`num_emitted_no_port_instances` counts child declarations with empty
parentheses. Each design count sums the per-module counts across the
emitted definitions. See [Portless children](hierarchy.md#portless-children).

### Emitted defparam overrides (schema `1.53`)

`num_emitted_defparam_overrides` counts statements in a module definition
and sums the counts across a design's emitted definitions. It is zero
when no width binding uses this spelling. See
[Defparam width overrides](hierarchy.md#defparam-width-overrides).

### Emitted generate syntax (schema `1.54`)

| Counter | What it counts |
| --- | --- |
| `num_emitted_output_generate_ifs` | Output-driving generate `if`/`else` constructs |
| `num_emitted_output_generate_cases` | Output-driving generate `case` constructs |
| `num_emitted_inline_genvars` | Generated `for` headers that declare their genvar inline |
| `num_emitted_bare_generate_constructs` | Generated `for`, `if` and `case` constructs outside explicit `generate` regions |

Each nested `for` counts separately. Loop counts include replication and
wide gate primitives. A module with zero output drives contributes no
conditional output constructs. Design counts sum the emitted module
definitions. See [Inline genvar declarations](structured-emission.md#inline-genvar-declarations)
and [Elaboration of output assignments](ir.md#elaboration-of-output-assignments).

### Emitted port headers and parameter overrides (schema `1.55`)

| Counter | What it counts |
| --- | --- |
| `num_emitted_non_ansi_port_headers` | Headers with at least one port named in the list and declared in the body |
| `num_emitted_named_param_overrides` | Child declarations with a named `#(.W(value))` override list |
| `num_emitted_positional_param_overrides` | Child declarations with a positional `#(value)` override list |

A shared override on an array counts once. Scalar `defparam` statements
have their [own counter](#emitted-defparam-overrides-schema-153).
Measurements use visible ports and the declared child parameter. Per-module
reports and design totals use the same definition lookup as emission.

### Emitted port connections (schema `1.56`)

| Counter | What it counts |
| --- | --- |
| `num_emitted_implicit_named_connections` | Short `.port` associations for exact same-name bindings |
| `num_emitted_wildcard_connections` | `.*` tokens, one per eligible child declaration |
| `num_emitted_positional_connections` | Positional slots, including empty slots |
| `num_emitted_open_positional_connections` | Empty slots within the positional count |

A wildcard token may cover several ports. A wildcard request with zero
same-name bindings contributes zero. Counts are per source declaration,
so an array contributes one association list. Design metrics sum these
counts across definitions. See [Instance connections](hierarchy.md#instance-connections).

### Retained extended logic (schema `1.57`)

`num_extended_logic_gates` counts retained `logical_and`, `logical_or`,
`red_nand`, `red_nor`, `red_xnor`, `xnor`, `case_eq` and `case_neq` gates.
Use `gates_by_kind` to read the individual counts. The design aggregate
sums the definitions, including any shared definition once.
[Extended logic operators](knobs.md#extended-logic-operators)

### Emitted FSM state enums (schema `1.58`)

`num_emitted_fsm_state_enums` counts state type declarations, one per
selected FSM. Design metrics sum those counts across definitions.
`fsm_provenance.state_declared_as_enum` reports the declaration type
for each FSM. [Enum state declarations](sequential.md#enum-state-declarations)

### Emitted case result enums (schema `1.59`)

`num_emitted_case_result_enums` counts `enum logic` declarations for
eligible case results. `node_drivers` reports `result_declared_as_enum`
when a gate emits one of these declarations. The field is absent from
other nodes. [Enum case results](knobs.md#enum-case-results)

### Emitted two-state outputs (schema `1.60`)

`num_emitted_two_state_output_ports` counts `output bit` declarations
in the ANSI header or the non-ANSI declaration block. The design
count sums definitions. Aggregate port typedefs and portless
definitions contribute zero. [Two-state outputs](knobs.md#two-state-outputs)

### Native integer output declarations (schema `1.61`)

`native_integer_output_ports_by_type` maps each emitted native keyword
to the number of ordinary output declarations in the module or design.
The map uses keys `byte`, `shortint`, `int`, `longint`, and `integer`.
It is empty when no output qualifies. [Native integer outputs](knobs.md#native-integer-outputs)

### Direct packed-array ports (schema `1.62`)

`num_emitted_direct_packed_array_ports` counts aggregate input and output
declarations that spell both packed dimensions on the port. The design
metric sums definitions. [Direct packed-array ports](knobs.md#direct-packed-array-ports)

### Packed output unions (schema `1.63`)

`num_emitted_packed_output_unions` counts ordinary equal-width packed
unions declared on output drives. The design metric sums definitions.
[Packed output unions](knobs.md#packed-output-unions)

### Elaboration-time width queries (schema `1.64`)

`num_emitted_bits_width_queries` counts output forwarding queries.
`num_emitted_clog2_width_queries` counts index width queries for
guarded power tables. Each module contributes one `$clog2` query
per distinct table width. [Elaboration-time output widths](knobs.md#elaboration-time-output-widths)

### Combinational bit queries (schema `1.65`)

`num_bit_query_gates` counts retained `$countones`, `$onehot`,
and `$onehot0` operations. The design metric sums definitions.
`gates_by_kind` and `node_drivers` identify each operator by name.
[Combinational bit queries](knobs.md#combinational-bit-queries)

### Output assignment macros (schema `1.66`)

`num_emitted_output_assignment_macros` counts output assignment keyword
invocations in the physical HDL, including both written arms of a
generate construct. Design metrics sum module definitions.
[Output assignment macros](knobs.md#output-assignment-macros)

### Module compilation directives (schema `1.67`)

`num_emitted_module_directive_blocks` counts one block per wrapped
module definition. The design metric includes every wrapped definition,
including a portless child.
[Module compilation directives](knobs.md#module-compilation-directives)

### Synthesis keep attributes (schema `1.68`)

`num_emitted_keep_attributes` counts the keep attribute on an eligible
gate declaration. Each definition contributes zero or one.
[Synthesis keep attributes](knobs.md#synthesis-keep-attributes)

### Companion includes (schema `1.69`)

`num_emitted_output_assignment_includes` counts the include directive
in each driven definition that uses the shared assignment header.
`artifact.include_files` maps each relative header filename to its
resource URI and byte count. Save the header at that relative path
beside the HDL.
[Output assignment includes](knobs.md#output-assignment-includes)

### Width parameter declarations (schema `1.70`)

`width_parameter_declarations_by_type` counts the emitted width
parameters under `int`, `untyped`, or `logic`. Each parameterized
definition contributes one count. The design metric sums definitions.
[Width parameter types](knobs.md#width-parameter-types)

### Unbased output selectors (schema `1.71`)

`unbased_output_select_literals` counts the observed `ANVIL_OUTPUT_SELECT`
initializers under the literal keys `'0` and `'1`. Direct and portless
definitions contribute zero. Existing unselected-arm zero assignments
are outside this metric. Design metrics sum the module maps.
[Unbased output selectors](knobs.md#unbased-output-selectors)

### Guarded power width packages (schema `1.72`)

`num_emitted_power_width_packages` counts package declarations.
`num_emitted_package_power_width_references` counts the qualified constants
used to size guarded power tables. Each referenced width has a matching
`localparam int` in the same source file. Design metrics sum definitions.
[Package-qualified power widths](knobs.md#package-qualified-power-widths)

### Procedural if qualifiers (schema `1.73`)

`if_chain_qualifiers_by_kind` counts emitted qualifiers under `unique`,
`priority`, or `unique0`. Plain chains and statically folded selectors
contribute zero. Design metrics sum module definitions.
[Qualifiers on procedural if chains](structured-emission.md#qualifiers-on-procedural-if-chains)

### `coverage_readout` — the achieved-coverage readout (schema `1.12`)

`coverage_readout` reports each knob's attempts and successful rolls,
totals for knob categories, and construct histograms. The standalone
[`coverage`](api-tools.md#coverage) tool returns the same object in
its `coverage` payload for the same resolved request.

```json
{
  "knob_fire_rates": {
    "flop_prob": { "attempts": 295, "fires": 36, "fire_rate": 0.122034 }
  },
  "category_fire_rates": {
    "state": { "attempts": 331, "fires": 53, "fire_rate": 0.160121 }
  },
  "gate_kind_histogram": { "and": 136, "mux": 158 },
  "gate_operand_count_histogram": { "2": 497, "3": 269 },
  "gate_depth_histogram": { "1": 21, "2": 26 }
}
```

| Field | Meaning |
| --- | --- |
| `knob_fire_rates` | per-knob (keyed by knob name) `{ attempts, fires, fire_rate }` — the empirical fire rate `fires / attempts` over the construction-time rolls. Only knobs rolled at least once appear. |
| `category_fire_rates` | the same cell pooled over each coarse category (<!--enum:steer-categories-->`state` / `selectors` / `datapath` / `terminals` / `sharing` / `hierarchy` / `motifs` / `emission` / `qualifiers`<!--/enum:steer-categories-->) — attempt-weighted. Note that `motifs` rolls at most once per module while `emission` rolls once per candidate gate, so their attempt counts differ by orders of magnitude; that is why they are separate categories rather than one. `qualifiers` is separate from `emission` for a different reason: its knobs claim only the gates the `emission` projections declined, so pooling the two would average a self-cancelling mixture. |
| `gate_kind_histogram` | count of emitted gates per `GateOp` kind. |
| `gate_operand_count_histogram` | histogram of gate operand counts (arity). |
| `gate_depth_histogram` | histogram of per-gate combinational depth. |

For a **design** the counts aggregate across all child modules. `attempts` /
`fires` are the exact integers; `fire_rate` is rounded to parts-per-million so the
document stays byte-stable.

## `analyze` result schemas

`analyze` returns a `DerivedAnalysisDocument` with the same envelope as
`introspect` and an `analysis` body. Read `analysis.query` to choose the
result array. `analysis.results` is always present and contains the
`output_support` rows. The other arrays appear only when they have rows.
For example, `memory_provenance` on the default seed-7 module returns
`{"analysis":{"query":"memory_provenance","results":[]}}` inside the envelope.
An explicitly requested target that cannot be found gets error `-32602`.
[Tool parameters](api-tools.md#analyze)

| Worked example | Array in `analysis` | What each row describes |
| --- | --- | --- |
| [`output_support`](agent-mcp.md#derived-relation-queries-analyze) | `results` | The transitive fan-in of an output or flop input |
| [`input_reach`](agent-mcp.md#input_reach--the-dual-fan-out) | `reach_results` | The outputs and flop inputs reached by a named source |
| [`flop_reset_provenance`](agent-mcp.md#flop_reset_provenance--per-flop-resetdata-provenance) | `flop_provenance` | A flop's reset, data selection and enable |
| [`module_reachability`](agent-mcp.md#module_reachability--which-modules-are-reachable-from-the-top) | `module_reachability` | A module's minimum hierarchy depth and direct children |
| [`flop_dependencies`](agent-mcp.md#flop_dependencies--the-register-to-register-dependency-graph) | `flop_dependencies` | A flop's register predecessors, successors and feedback |
| [`memory_provenance`](agent-mcp.md#memory_provenance--per-memory-port-provenance) | `memory_provenance` | A memory's shape and the fan-in of its input ports |
| [`fsm_provenance`](agent-mcp.md#fsm_provenance--per-fsm-provenance) | `fsm_provenance` | An FSM's shape and the fan-in of its selector |
| [`node_drivers`](agent-mcp.md#node_drivers--per-node-immediate-1-hop-driver-adjacency) | `node_drivers` | An IR node's immediate operands |
| [`node_readers`](agent-mcp.md#node_readers--per-node-immediate-1-hop-reader-adjacency) | `node_readers` | The IR nodes that immediately read it |
| [`instance_provenance`](agent-mcp.md#instance_provenance--per-child-instance-descent-design-only) | `instance_provenance` | The fan-in of each child output within its module |
| [`instance_input_bindings`](agent-mcp.md#instance_input_bindings--per-child-instance-input-bindings-the-parent-side-dual) | `instance_input_bindings` | The parent node driving each bound child input |
| [`longest_path`](agent-mcp.md#longest_path--the-deepest-dependency-chain-the-witness-for-cone_depth) | `longest_path` | One deepest combinational fan-in path to the target |
| [`node_reach`](agent-mcp.md#node_reach--a-nodes-transitive-fan-out-the-transitive-complement-to-node_readers) | `node_reach` | The outputs and flop inputs reached by an IR node |
| [`reach_path`](agent-mcp.md#reach_path--a-nodes-longest-fan-out-path-the-path-witness-for-node_reach) | `reach_path` | One deepest combinational path from an IR node to a sink |

### `output_support` — an output's fan-in cone

The transitive **combinational fan-in support cone** of each target (what it
depends on). Payload key: `results`.

```json
{ "analysis": { "query": "output_support",
  "results": [ {
    "target": "o_0",
    "support_inputs": ["i_1"],
    "support_flops": [],
    "support_instance_outputs": [],
    "cone_nodes": 3,
    "cone_depth": 2 } ] } }
```

| Field | Meaning |
| --- | --- |
| `target` | the output port, or `"flop:<id>"` for a flop's data and enable cones |
| `support_inputs` / `support_flops` / `support_instance_outputs` | the support **leaves**: primary inputs, flop Qs (the cone stops at the register boundary), and child-instance outputs |
| `cone_nodes` | number of distinct fan-in nodes |
| `cone_depth` | number of combinational steps on the deepest path |

For an authored asynchronous memory read, analysis follows the read address
and counts the word selection as one step. A read of `ra ^ wa` whose result
feeds a `not` reports support from `ra` and `wa` and depth three. The forward
path lists `xor`, `async_read` and `not`. A registered memory read remains a
boundary for the support and path queries.

### `input_reach` — the dual fan-out

The **transpose** of `output_support`: what a source reaches. Payload key:
`reach_results`. Computed by inverting the support cones, so the two queries
cannot drift.

```json
{ "analysis": { "query": "input_reach",
  "reach_results": [ {
    "target": "i_1",
    "reaches_outputs": ["o_0"],
    "reaches_flops": [],
    "fanout_targets": 1 } ] } }
```

`"flop:<id>"` as a *source* is the flop's **Q** (its fan-out); as an
`output_support` *target* it is the flop's **D** cone — same register boundary,
opposite direction.

### `flop_reset_provenance` — per-flop reset/data provenance

A direct projection of each `Flop` (no graph walk). Payload key:
`flop_provenance`.

```json
{ "analysis": { "query": "flop_reset_provenance",
  "flop_provenance": [ {
    "flop": 0, "width": 8,
    "has_reset": true, "reset_kind": "async", "reset_value": "0",
    "default_behavior": "zero", "mux_kind": "one_hot", "mux_arms": 2,
    "has_d": true } ] } }
```

| Field | Values |
| --- | --- |
| `reset_kind` | `none` / `sync` / `async` |
| `reset_value` | the reset value as a **decimal string** (exact for 128-bit values) |
| `default_behavior` | `zero` (load 0 when no select asserted) / `hold` (keep `Q`) |
| `mux_kind` | `none` / `one_hot` / `encoded`, with `mux_arms` the arm count |
| `has_d` | whether a `D` cone is present |
| `enable_node` | one-bit capture condition node ID, included for an explicitly enabled flop |

When a module has no flops and the query omits `target`, the call succeeds
with `results: []` and no `flop_provenance` key.

### `module_reachability` — the design module tree

A min-depth BFS over `Design.modules` + the `Module.instances[].module` edges
(no gate-graph walk). Most useful on a hierarchy design. Payload key:
`module_reachability`.

```json
{ "analysis": { "query": "module_reachability",
  "module_reachability": [
    { "module": "child_a", "reachable": true, "depth": 1, "instantiates": [], "instance_count": 0 },
    { "module": "top",     "reachable": true, "depth": 0,
      "instantiates": ["child_a", "child_b"], "instance_count": 2 } ] } }
```

| Field | Meaning |
| --- | --- |
| `reachable` | reachable from `design.top` |
| `depth` | min instance-graph distance from the top (`0` = top); present only when reachable |
| `instantiates` | the distinct child module names it directly instantiates (sorted) |
| `instance_count` | its direct-instance count (`≥ instantiates.len()` when a child is instantiated more than once) |

A dead (unreachable) module is reported `reachable: false` with no `depth`.

## Structural target previews

Use `anvil plan-target <REQUEST_JSON>` to preview one DUT from a structural
goal. The command prints a JSON object with `systemverilog` and `report`.
Each `report.checks` entry gives the property, its `requested` and `observed`
values, and a `met` boolean. A missed bound is a successful preview with
`met: false`. Invalid combinations fail before generation.

| Request field | Meaning |
| --- | --- |
| `seed` | Reproduce the same preview with the same request. Defaults to `0`. |
| `memory_form` | Select `legacy`, `async-read`, `byte-write`, or `true-dual-port`. |
| `fsm_output` | Select a `moore` or `mealy` state machine. Set at most one of `memory_form` and `fsm_output`. |
| `stateful_logic` | Add and measure XOR cones around the selected memory or state machine. Defaults to `false`. |
| `hierarchy` | Use the `deep-hierarchy` preset and measure whether leaf depth is 2–3. Combine it only with `seed`. Defaults to `false`. |
| `output_width`, `num_outputs` | Request exact dimensions on a standalone DUT. |
| `max_gates`, `max_gate_depth` | Measure upper bounds on gate count and combinational gate depth. |
| `min_fanout` | Measure a lower bound on the largest observed fanout. |

A depth goal can lower the construction depth limit. Gate count and
fanout thresholds affect the measurements reported for the same circuit.

With no memory, state machine, or hierarchy selected, the preview is a
combinational leaf. Each memory and state machine form defines its own
port count. Legacy memories and state machines use data widths of at
least two bits. Byte-write memories require data widths of at least
sixteen bits in multiples of eight. Inspect the reported measurements for
the dimensions of the actual circuit.

The config and metrics are available at `report.introspection`. The equivalent Rust API is
`anvil::introspect::target::preview_target`. MCP clients can send the same
request to [`plan_target`](api-tools.md#plan_target) and open the resulting
SystemVerilog resource.

### Preview and replay an asynchronous memory

Run this example from the repository root with Python 3 available. It
requests XOR logic around a memory and sets a zero-gate bound to show an
unmet check. The generated circuit is kept with the preview. The final
`cmp` checks that the saved config and seed replay the exact SystemVerilog.

```bash
mkdir -p .cache/scratch
run_dir=$(mktemp -d .cache/scratch/target-preview.XXXXXX)
cat > "$run_dir/request.json" <<'JSON'
{"seed":7,"memory_form":"async-read","stateful_logic":true,"max_gates":0}
JSON
cargo run --release -- plan-target "$run_dir/request.json" > "$run_dir/preview.json"
seed=$(python3 - "$run_dir" <<'PY'
import json
from pathlib import Path
import sys

run_dir = Path(sys.argv[1])
preview = json.loads((run_dir / "preview.json").read_text())
request = preview["report"]["introspection"]["request"]
(run_dir / "config.json").write_text(json.dumps(request["knobs"]))
(run_dir / "preview.sv").write_text(preview["systemverilog"])
print(request["seed"])
PY
)
cargo run --release -- --config "$run_dir/config.json" --seed "$seed" > "$run_dir/replay.sv"
cmp "$run_dir/preview.sv" "$run_dir/replay.sv"
```

The requested memory and XOR logic are present. `checks` reports a gate
count of three against the zero-gate bound, and the final `cmp` succeeds.

Try `{"seed":7,"fsm_output":"mealy","stateful_logic":true}` for a state
machine or `{"seed":7,"hierarchy":true}` for a hierarchy. To preview a
combinational leaf with two four-bit outputs and a gate depth goal, use
`{"seed":7,"output_width":4,"num_outputs":2,"max_gate_depth":3}`.

## `schema_version` stability contract

The document schema is **`1.75`** and evolves under a strict MINOR/MAJOR policy
(the full per-version changelog is the canonical §7 of
`docs/AGENT_INTROSPECTION_SCHEMA.md`):

Schema 1.75 adds configuration fields for logic around stateful blocks and
spelling of sized integer literals. The schema version is part of each
content address, so the same request receives a new address under 1.75.

- A **MINOR** bump adds fields or payload arrays and preserves the JSON
  types of existing fields. A counter can cover more shapes as the IR
  grows. The version label advances. New
  `analyze` query payloads appear only when requested. The **fourteen**
  derived queries are:

  - `output_support`, `input_reach`, `flop_reset_provenance` and
    `module_reachability` (the original four queries)
  - `flop_dependencies` (`1.17 → 1.18`)
  - `memory_provenance` (`1.18 → 1.19`)
  - `fsm_provenance` (`1.19 → 1.20`)
  - `node_drivers` (`1.20 → 1.21`)
  - `node_readers` — the exact transpose of `node_drivers` — (`1.21 → 1.22`)
  - `instance_provenance` — per-child-instance descent into the child module's
    graph (the third opaque-leaf boundary-opener, design-only) — (`1.22 → 1.23`)
  - `instance_input_bindings` — its parent-side dual, the parent node driving
    each child input port — (`1.23 → 1.24`)
  - `longest_path` — one representative longest combinational fan-in path per
    target, the gate chain realizing `output_support`'s `cone_depth` (the
    witness for the scalar depth) — (`1.24 → 1.25`)
  - `node_reach` — a node's transitive combinational fan-OUT (the output ports +
    flop `D` cones it reaches; the transitive complement to `node_readers`, the
    node-addressed generalization of `input_reach`) — (`1.25 → 1.26`)
  - `reach_path` — one representative longest combinational fan-OUT path from a
    node forward to a boundary sink, the gate chain witnessing one of
    `node_reach`'s targets (the forward complement to `longest_path`, exactly as
    `longest_path` realizes `output_support`'s scalar `cone_depth`) — (`1.26 →
    1.27`).

  The structured-emission and capability metric
  counts grew the schema the same way: `1.11 → 1.12` added the `coverage_readout`
  section + the standalone `coverage` tool document, `1.12 → 1.13` added
  `design_metrics.num_mealy_fsm_modules`, `1.13 → 1.14` added
  `module_metrics.num_emitted_multi_output_tasks`, and
  `1.14 → 1.15`/`1.16`/`1.17` added the procedural-mux / `case`-mux / `casez`-mux
  emit counts.
- a **MAJOR** bump would be a breaking change to an existing field — none has
  occurred.

So an agent can pin a MINOR floor and rely on every field it already reads
staying put. Combined with content-addressing (same `(seed, knobs)` ⇒ same
`run_id` ⇒ same bytes), the API is deterministic and forward-compatible.

---

See also: [Tools](api-tools.md) (`introspect` / `analyze` call surfaces) and
[Overview & Protocol](api-reference.md) (the envelope, errors, versioning).

## Provenance

<!--provenance-->
- Coverage telemetry and the original analysis queries: `COVERAGE-STEERED-GENERATION` and decision `0011`.
- Mealy FSM and multi-output task metrics: decisions `0024` and `0025`.
<!--/provenance-->
