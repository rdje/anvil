# ANVIL Agent-Introspection Schema (`AGENT-INTROSPECTION-MCP.2`)

- Owning task-tree leaf: `AGENT-INTROSPECTION-MCP.2`
- Status: **design / docs-only** (no code; this leaf defines the contract
  that the `.3` emitter and the `.4` MCP server stand on)
- Architecture record: [`docs/decisions/0004-agent-introspection-mcp-lane.md`](decisions/0004-agent-introspection-mcp-lane.md)
- Created: `2026-06-14`

> One-line thesis: **the introspection schema is a thin, versioned
> *envelope* around facts ANVIL already records — every payload field is the
> serde projection of an existing `metrics` / `manifest` / `config` /
> coverage struct, so the schema adds a stable shape and a version number,
> never a second source of truth that could drift.**

This document is the contract. It does **not** add any computed value, and it
deliberately does **not** re-list the fields of the existing structs (that
would fork the single source of truth — see §2 and the doctrine in
`docs/decisions/0004`). It pins the *envelope*, maps every embedded section to
its exact source, and states the versioning policy.

---

## 1. Scope and relationship to the lane

The `AGENT-INTROSPECTION-MCP` lane (decision `0004`) exposes ANVIL to an AI
agent as a thin, read-mostly adapter **beside** the deterministic generator
core. Its highest-value workflow is the bug-hunting loop: `generate →
validate → minimize → emit reproducer`. For an agent to drive that loop it
needs a **stable, versioned, machine-shaped** view of *construction truth*.

- `.2` (this doc) specifies that view: the introspection JSON **schema**.
- `.3` implements the *emission surface* (`anvil introspect` / a structured
  JSON dump) that produces documents conforming to this schema, additively
  and DUT-byte-identically.
- `.4` exposes the same documents as MCP **resources**; `.5` adds the
  controlled `validate` / `minimize` tools; `.6` packages the prompts; `.7`
  documents the lane in the book + USER_GUIDE and closes the tree.

Nothing here changes the default `anvil` build or the `--artifact dut`
byte-identical contract. The schema is *descriptive of existing facts*, so a
conforming emitter is a pure re-projection, not a new generation path.

The MCP `generate` tool also accepts a `trace` level and can return bounded
generation-event text with its artifact descriptor. The descriptor and
trace are outside the versioned introspection envelope. See the
[generation trace contract](../book/src/api-tools.md#generation-trace).

For successful MCP tool calls, `structuredContent` carries the same JSON
document as the serialized text block. `tools/list` advertises an
`outputSchema` for that document, including the versioned envelope's
required keys where applicable.
[MCP response examples](../book/src/api-reference.md#the-error-model)

---

## 2. Design principle — derived, not re-implemented (zero new computed truth)

This is the load-bearing invariant, inherited verbatim from `0004` ("the
schema is *derived* from the existing `metrics`/`manifest`/`config`, never a
parallel re-implementation that can drift") and from the Knowledge Map's
anti-archaeology principle.

**Invariant SCHEMA-DERIVED.** Every field in an introspection document is one
of exactly two kinds:

1. **Envelope field** — defined *by this document* (§4). These are new, but
   they are pure metadata (version strings, the request echo, a content
   address, resource pointers). They carry no analysis ANVIL did not already
   perform. This document is their single source of truth.
2. **Payload field** — a field re-projected, unchanged, from an existing Rust
   struct via `serde` (§6). The Rust struct is its single source of truth;
   this document references the struct, names its provenance, and **does not
   copy its field list**. A conforming emitter MUST obtain payload sections by
   `serde`-serializing the live struct value, never by re-deriving fields.

**Consequence.** "Lists every field + provenance" (the `.2` acceptance
criterion) is satisfied at the doctrinally-correct granularity: this document
enumerates **every envelope field explicitly** (it owns them) and maps **every
embedded payload section to the exact struct / file / producer that owns its
fields** (§6), plus enumerates each large struct's **category groups** so a
reviewer sees full coverage without the schema becoming a drifting field
mirror. The leaf-level field list lives in code, where it cannot fall out of
sync, and is enumerated by `serde` at emit time.

**No new computed truth.** The adapter computes nothing. `metrics::compute`,
`metrics::compute_design`, the manifest builders, `--dump-config`, and the
`tool_matrix` coverage roll-up already exist and already run; the emitter only
chooses which of their outputs to place under which envelope key.

---

## 3. Determinism and identity

ANVIL artifacts are pure functions of `(seed, knobs, lane, version, stream_index)`
(`README.md` principle 3; `0004` "determinism collapses the service session
into a content-addressed cache"). The schema makes that tuple explicit so a
document is self-identifying and reproducible:

- An introspection document is itself a deterministic function of
  `(schema_version, anvil_version, lane, seed, canonicalized knobs, stream_index)`. Two runs
  of a conforming emitter with the same inputs MUST produce byte-identical
  documents (modulo any field the schema explicitly marks volatile — there are
  none in v1.0; wall-clock, host names, and absolute paths are forbidden in
  the envelope, mirroring the determinism rules ANVIL already enforces).
- `request.run_id` is a **content address**: a hash over the canonical
  encoding of `(schema_version, anvil_version, lane, seed, knobs)` and the
  stream index when greater than zero. Identical inputs ⇒ identical `run_id` ⇒ the cache hit `0004`
  relies on. (The exact hash function is an implementation detail fixed by
  `.4`; the schema only requires that it is a pure function of those inputs and
  is recorded as a hex string.)
- `stream_index` defaults to zero when absent. In a DUT batch it is the
  position reached by advancing one generator seeded with `seed`. A standalone
  DUT and the first batch artifact share an address. The batch count is outside
  the tuple, so changing the count preserves the preceding addresses.

`plan_target` wraps a standalone preview's introspection document as
`introspection` alongside the `target` and `checks` fields. The document's
identity uses the effective config and seed. The structural goal labels and
check results are outside this tuple. Read `introspection.artifact.sv.uri`
for the emitted source of that preview.

---

## 4. The introspection envelope (v1.4)

The top-level object. **Every field below is owned by this document.** Types
use TypeScript-ish notation for brevity; the wire format is JSON.

```
IntrospectionDocument {
  schema_version: string        // e.g. "1.0"; semver, see §7. REQUIRED.
  anvil_version:  string        // crate version, env!("CARGO_PKG_VERSION")
                                //   = "0.1.0" today. REQUIRED.
  lane:           "dut" | "microdesign" | "frontend"   // REQUIRED.
  request: {                    // the determinism tuple, echoed. REQUIRED.
    seed:   integer             // u64; the generation seed.
    lane:   same as top-level `lane`.
    knobs:  object              // see §6.1 — the effective Config (dut) OR
                                //   the lane param echo (microdesign/frontend).
    run_id: string              // content address (hex), see §3. REQUIRED.
    stream_index?: integer      // zero-based DUT position. Present only for positions ≥ 1.
  }
  artifact: {                   // descriptor of the produced artifact. REQUIRED.
    kind:   "module" | "design" | "microdesign" | "frontend"
    top:    string | null       // top/module name; null for a bare leaf dump.
    sv:     ResourceRef         // pointer to the emitted SystemVerilog (§6.6);
                                //   NOT inlined by default (bulk → resource).
    sv_sha256: string | null    // optional content hash of the .sv resource.
    manifest: ResourceRef | null// pointer to the lane manifest resource, if any.
    grouped_sv_path?: string    // relative save path for a grouped DUT design.
  }
  introspection: IntrospectionPayload   // the structured facts. REQUIRED.
  warnings: string[]            // non-fatal notes (e.g. "coverage section
                                //   absent: single-artifact generate, not a
                                //   matrix run"). REQUIRED (may be empty).
}

ResourceRef {                   // a deliberate, fetch-on-demand pointer
  uri:   string                 // "anvil://artifact/<run_id>/<part>" (MCP) or a
                                //   filesystem path (CLI dump). `<part>` is one
                                //   the server RESOLVES: `sv`, `introspection`,
                                //   `manifest`, `analysis/<query>`.
  bytes: integer | null         // size hint, if known.
}
```

**A `ResourceRef` is a pointer that resolves, and that is a contract rather than a
convention.** The `uri` must be readable through MCP `resources/read` verbatim, without a
consumer rewriting it. This example read `"anvil://artifact/<run_id>/top.sv"` until
`2026-08-30`, and so did the code: the `artifact.sv` descriptor minted `…/<top>.sv` while
the server has only ever accepted `…/sv`, so following the pointer this document specifies
returned `INVALID_PARAMS`. Repaired at `MCP-ARTIFACT-URI-RESOLUTION.1`; the scheme is now
minted in one place (`introspect::artifact_resource_uri`) that the resolver's own part
constants come from, and `every_published_artifact_uri_resolves` **follows** each URI a
document publishes rather than reconstructing it.

**This did NOT move `schema_version`, and the argument is here rather than implied.** §7's
MAJOR clause covers removing/renaming a field, changing its type, units or meaning, and any
change a pinned consumer could **misread**. None applies: the field, its type and its meaning
(*where to fetch the SV*) are unchanged — what changed is that the value now satisfies the
contract this section already stated. Bumping would say the contract changed, when in fact
the implementation had never met it, and every bug fix would then be a schema event. The
honest limit, stated rather than hidden: a consumer that **parsed the module name out of the
URI string** does break — though it was parsing a pointer it could not follow, and
`artifact.top` has always carried that name. A bump would also churn every `run_id`, since
§3's content address hashes `schema_version`, for a change that adds no new truth.

`IntrospectionPayload` is the union of the sections in §6; which sections are
present depends on `lane` and on whether the producing call was a
single-artifact generate or a `tool_matrix` run (see §5).

---

## 5. Section presence by lane / call

| Section (envelope key)      | `dut` module | `dut` design | `microdesign` | `frontend` | Needs matrix run |
| --- | --- | --- | --- | --- | --- |
| `config`                    | ✅ | ✅ | echo¹ | echo¹ | — |
| `module_metrics`            | ✅ | per child | — | — | — |
| `design_metrics`            | — | ✅ | — | — | — |
| `microdesign_manifest`      | — | — | ✅ | — | — |
| `frontend_manifest`         | — | — | — | ✅ | — |
| `coverage_readout`          | ✅ | aggregate³ | — | — | — |
| `coverage`                  | optional² | optional² | optional² | optional² | ✅ |
| `artifact.sv` (resource)    | ✅ | ✅ | ✅ | ✅ | — |

¹ The non-DUT lanes are parameterized by their lane params
(`--lane-n-params`, `--lane-n-children`), not the full DUT `Config`; their
`request.knobs` echoes those lane params (§6.1). ² `coverage` is only
meaningful for a `tool_matrix` sweep (it aggregates the `saw_*` facts and
`coverage_gaps` across a scenario corpus); a single-artifact `generate` omits
it and records a `warnings[]` note. ³ `coverage_readout` (§6.8) is the
single-artifact **achieved-coverage** projection — distinct from the
matrix-only `coverage` section: it is derived from *this run's own* roll
telemetry + construct histograms, so it is present for every DUT module
(its module's metrics) and DUT design (the **aggregate** across child metrics).
The non-DUT lanes carry no `Metrics`, so they omit it.

---

## 6. Section → source provenance map

For each embedded section: its JSON type, the Rust struct that owns its
fields, the source file, the producing function, and the `serde` guarantee.
Per §2, the struct is the single source of truth for its field list.

### 6.1 `config` — the effective knobs

| | |
| --- | --- |
| **JSON** | object (the serde map of every knob) |
| **Source struct** | `Config` |
| **File** | `src/config.rs` |
| **Producer** | `--dump-config` today (`serde_json::to_value(&cfg)`); the DUT manifest's `config` scalar (`src/main.rs`) |
| **Serde guarantee** | exact serde projection of `Config`; new knobs carry `#[serde(default)]`, which is what keeps the schema additive (§7) |

The standalone MCP `anvil://catalog/knob-schema` resource lists the
complete configurable field set, including settings omitted at their
defaults by the compact wire format. Its `cli_option` field identifies
the actual flag when one is available.

`Config` knob **category groups** (full field list owned by `src/config.rs`):
`seed`; structural bounds (`min/max_inputs`, `min/max_outputs`,
`min/max_width`, `max_depth`, `max_nodes_per_module`); process-safety governor
(`max_rss_mb`, `ram_abort_pct`); probability knobs (`flop_prob`, `share_prob`,
`terminal_reuse_prob`, `constant_prob`, `library_prob`); literal spelling
(`constant_literal_radix`, `hex` or `binary`); gate-mix weights
(`gate_{bitwise,arith,struct,compare,reduce}_weight`); operator arity
(`min/max_gate_arity`); coefficient motif (`coefficient_prob`,
`min/max_coefficient`); shift-amount motif (`const_shift_amount_prob`,
`min/max_shift_amount`, `gate_shift_weight`); comparand motif
(`const_comparand_prob`, `min/max_comparand`); structured-block motifs
(`priority_encoder_prob`, `case_mux_prob`, `casez_mux_prob`, `for_fold_prob`);
sequential bounds (`max_flops_per_module`, `min/max_mux_arms`,
`flop_qfeedback_prob`, `flop_sync_reset_prob`, `flop_resetless_prob`,
`flop_mux_encoding_prob`, `comb_mux_prob`,
`comb_mux_encoding_prob`); hierarchy (the `hierarchy_*`, `num_*`,
`*_child_instances*`, `*_parent_cone_instance*`, `*_parent_flop*` family);
hierarchy emission (`instance_arrays`, `instance_connection_style`,
`group_design_modules`, `gate_primitives`);
module dedup (`hierarchy_module_dedup`, `hierarchy_semantic_module_dedup`);
Phase 5 (`width_parameterization_prob`); Phase 5b (`aggregate_prob`,
`aggregate_array_prob`); Phase 6 (`memory_prob`, `fsm_prob`); multi-clock
(`multi_clock_prob`, `cdc_synchronizer_stages`); clocking
(`use_async_reset`, `active_high_reset`, `falling_edge_clock`);
construction (`construction_strategy`, `graph_first_pool_size`); identity /
factorization (`identity_mode`, `factorization_level`,
`operand_duplication_rate`, `mux_arm_duplication_rate`, `max_ast_instances`).
Enum value sets are owned by `ConstructionStrategy`, `HierarchyChildSourceMode`,
`IdentityMode`, `FactorizationLevel` in the same file.

### 6.2 `module_metrics` — per-module structural facts

| | |
| --- | --- |
| **JSON** | object |
| **Source struct** | `Metrics` |
| **File** | `src/metrics.rs` |
| **Producer** | `metrics::compute(&Module)` for standalone DUTs, `metrics::compute_design_modules(&Design)` for definitions in a design. The CLI manifest uses the corresponding projection. |
| **Serde guarantee** | exact serde projection of `Metrics`; emitted-empty maps omitted as today |

`Metrics` **category groups** (fields owned by `src/metrics.rs`): module id;
size (incl. `num_sync_reset_flops`, `num_active_high_async_reset_flops`,
`num_falling_edge_flops`, `num_resetless_flops`, `num_enabled_flops`, `num_signed_gates`,
`num_guarded_arithmetic_gates`, `num_extended_logic_gates`,
`num_clock_domains`, `num_cdc_2_flop_synchronizers`,
`num_cdc_synchronizer_chains`, `max_cdc_synchronizer_stages`); per-gate-kind
distribution (`gates_by_kind`); constants distribution; mux shape; concat
shape; shift shape; sharing / fanout; flops; AST-instance saturation;
operand-arity distribution; combinational depth; factorization-ladder
telemetry (`fold_identities_applied`, `peephole_rewrites_applied`,
`flatten_associative_applied`, `nodes_compacted`, `flops_merged`,
`bisimulation_flops_merged`, `fsms_merged`, `semantic_gates_merged`,
`nested_associative_operand_count`);
per-knob probability-roll counters (`knob_roll_attempts`, `knob_roll_fires`);
block-build counters; **motif presence** (`num_fsms`, `num_mealy_fsms`,
`num_memories`, `num_packed_aggregate_groups`,
`num_array_packed_aggregate_groups` — schema `1.29`,
`SEMANTIC-INTROSPECTION-EXPANSION.16`); **two-level `generate for` emit count**
(`num_emitted_nested_generate_loops` — schema `1.30`,
`STRUCTURED-EMISSION-EXPANSION-2.1b.2`); **static-fold counters**
(`num_statically_folded_case_mux_blocks`,
`num_statically_folded_casez_mux_blocks`,
`num_statically_folded_for_fold_blocks` — schema `1.31`,
`UNUSED-BITS-OF-SIGNAL.4a2`).

**The static-fold counters are a second quantity about the block-build
counters' own subject, and they do not correct them.** `num_case_mux_blocks`
and its two siblings count blocks **built**, live during construction, which is
the right number for the `case_mux_prob` monotonicity check `USER_GUIDE.md` and
`book/src/knobs.md` use them for. What no ANVIL surface could report was how
many of those constructions the **emitter resolves away**: a `CaseMux` /
`CasezMux` / `ForFold` whose decision operand is constant is printed as a plain
`assign` of the surviving arm, and the losing arms are declared, driven, and
read by nobody (decision
[`0122`](decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md)
attributed **99.2 %** of ANVIL's read-nowhere `UNUSEDSIGNAL` class to exactly
that form). The counters are derived **post-hoc over the resulting IR** through
`emit::sv::resolve_static_structured_gate` — the same function the emitter
renders from, so a counter that disagrees with the emitted text is not
representable. They are also what makes `dynamic_decision_operand_prob`
observable: raising it drives all three toward zero.

**Motif presence is per-module, and that is what makes the default lane
queryable.** The three richer motifs used to be counted only by the
`DesignMetrics` fields in §6.3, which count *modules*. A non-hierarchical run
produces a `Module`, not a `Design`, so it emits no `design_metrics` section
at all (§5) and the motif it really contained went unreported — measured at
`CAPABILITY-BREADTH-EXPANSION.5a` (`2026-08-14`): a flat `--fsm-prob 1.0` run
emits a real FSM and `--introspect` named no metric for it. The one
`fsm`-shaped field that existed, `fsms_merged`, is a **dedup statistic** (FSM
blocks merged *away* by state sharing) and reads `0` on a module carrying a
real FSM, so a search of this struct looked satisfied while the fact was
absent. The five fields close that against decision `0017`'s *queryable via
`--introspect`* clause.

The two levels are **two facts, not two copies**: a per-module count answers
*how many does this module carry*, a per-design count answers *how many
modules carry at least one*. Neither can go stale — both are recomputed from
the IR on every run through one shared predicate (`metrics::motif_counts`),
and an in-crate proof asserts each `num_*_modules` equals the number of
modules whose per-module count is non-zero.

Schema 1.40 adds `num_async_read_memories`, `num_byte_write_memories` and
`num_true_dual_port_memories` to both levels. `module_metrics` counts blocks
within a definition. `design_metrics` sums those blocks across emitted
definitions, counting a definition once even when several instances use it.

The fanout counters include each memory read or write binding and each FSM
selector binding. A node bound to more than one port contributes one use
per binding, including a shared read and write address. These are local
structural uses of the node.

Schema 1.49 adds `num_emitted_instance_arrays` and
`num_emitted_instance_array_elements` at both levels. They count
declarations and grouped logical instances respectively. The design
count sums emitted definitions. A `ModuleMetricsEntry` in
`introspection.modules` includes the optional object
`instance_array_elements` when its module emits an array. This maps
logical instance names to indexed HDL names in that parent and is
derived from the same IR groups as emission and the counts.

Schema 1.51 adds `num_emitted_gate_primitives` and
`num_elaborated_gate_primitive_lanes` to module and design metrics.
They count source declarations and scalar instances respectively.
The design counters sum all module definitions, and both counts use
the same primitive selection as the emitter.

Schema 1.52 adds `num_emitted_no_port_module_headers` and
`num_emitted_no_port_instances` to module and design metrics. They count
definitions with no port list and child declarations with empty parentheses.
Design metrics sum the counts across emitted definitions.

Schema 1.53 adds `num_emitted_defparam_overrides` to module and design
metrics. It counts width bindings rendered as `defparam` statements.
The design count sums statements across the emitted definitions.

Schema 1.54 adds `num_emitted_output_generate_ifs`,
`num_emitted_output_generate_cases`, `num_emitted_inline_genvars` and
`num_emitted_bare_generate_constructs`. The output counts require drives.
The loop counts follow the actual replication and wide primitive selections,
including both headers of a nested loop. Design metrics sum these counts
across emitted definitions.

Schema 1.55 adds `num_emitted_non_ansi_port_headers`,
`num_emitted_named_param_overrides` and `num_emitted_positional_param_overrides`.
A header requires at least one visible port. An inline override counts
once per declaration, including an array sharing one value. Per-module
reports resolve child interfaces in the complete design.

Schema 1.56 adds `num_emitted_implicit_named_connections`,
`num_emitted_wildcard_connections`, `num_emitted_positional_connections`
and `num_emitted_open_positional_connections`. They count emitted source
associations. There is one wildcard count per eligible declaration and
the open positional count is a subset of the positional slots. The design
totals sum definitions and an array contributes one source list.

Schema 1.57 adds `num_extended_logic_gates` to module and design metrics.
It sums the `logical_and`, `logical_or`, `red_nand`, `red_nor`, `red_xnor`,
`xnor`, `case_eq` and `case_neq` entries in each module's `gates_by_kind`.
The design totals count each module definition once. The request config
echo includes `extended_logic_prob`, defaulting to zero.

Schema 1.58 adds `num_emitted_fsm_state_enums` to module and design
metrics. The `fsm_state_enum` option emits one typedef for each retained
FSM. The design aggregate counts each module definition once.

Schema 1.59 adds `num_emitted_case_result_enums` and `enum_case_outputs`.
The metric counts declarations for retained dynamic case results with
concrete widths and literal arms. Design totals sum the definitions.

Schema 1.60 adds `two_state_outputs` and
`num_emitted_two_state_output_ports`. Module metrics count ordinary output
ports declared as `bit`. Design metrics sum those counts across definitions,
including child definitions once regardless of their instance count.

Schema 1.61 adds `integer_output_type` and
`native_integer_output_ports_by_type`. The latter maps emitted native
integer keywords to declaration counts, summed across definitions
in design metrics. The map is empty when there are no qualifying
declarations. The packed `bit` count remains specific to that keyword.

Schema 1.62 adds `direct_packed_array_ports` and
`num_emitted_direct_packed_array_ports`. The latter counts each packed
array port whose two dimensions appear directly on its ANSI or non-ANSI
declaration. Design metrics sum those counts across definitions.

Schema 1.63 adds `packed_union_output_drives` and
`num_emitted_packed_output_unions`. The latter counts each ordinary
packed union declared for an output drive. Design metrics sum the
counts across definitions.

Schema 1.64 adds `output_bits_width`, `num_emitted_bits_width_queries`
and `num_emitted_clog2_width_queries`. The counters count elaboration
queries on output forwarding declarations and guarded power table
indices. Each table width contributes one `$clog2` query per definition.

Schema 1.65 adds `bit_query_prob`, `num_bit_query_gates`, and the
`countones`, `onehot`, and `onehot0` gate kinds. Module and design
metrics count retained queries. The node driver query reports the
operator name, operand reference and result width.

Schema 1.66 adds `output_assignment_macros` and
`num_emitted_output_assignment_macros`. The metric counts emitted
output assignment keyword invocations, including both written arms
of a generate if or case. Design metrics sum module definitions.

Schema 1.67 adds `module_compilation_directives` and
`num_emitted_module_directive_blocks`. The metric counts one emitted
directive block per wrapped definition, including a portless child.
Design metrics sum module definitions.

Schema 1.68 adds `keep_gate_signal` and `num_emitted_keep_attributes`.
The metric counts the attribute on an eligible gate declaration.
Design metrics sum module definitions.

Schema 1.69 adds `output_assignment_include` and
`num_emitted_output_assignment_includes`. The count measures included
assignment headers per wrapped definition. `artifact.include_files`
maps relative header names to resource references when the artifact
has a companion include.

Schema 1.70 adds `width_parameter_type` and
`width_parameter_declarations_by_type`. The map counts actual width
parameter declarations under `int`, `untyped`, or `logic`. Design
metrics sum module definitions.

Schema 1.71 adds `unbased_output_select` and `unbased_output_select_literals`.
The map counts actual one-bit output generate selector initializers under
the keys `'0` and `'1`. The design map sums module definitions.

Schema 1.72 adds `package_power_widths`, `num_emitted_power_width_packages`
and `num_emitted_package_power_width_references`. A concrete emitting
module contributes one package and one qualified reference per retained
table width. Design metrics sum module definitions.

Schema 1.73 adds `if_chain_qualifier` and `if_chain_qualifiers_by_kind`.
The map uses the emitted qualifier keywords and design metrics sum module
definitions. Plain chains contribute zero.

### 6.3 `design_metrics` — per-design composition facts

| | |
| --- | --- |
| **JSON** | object |
| **Source struct** | `DesignMetrics` |
| **File** | `src/metrics.rs` |
| **Producer** | `metrics::compute_design(&Design)`; the DUT manifest per-design element's `metrics` (`src/main.rs`) |
| **Serde guarantee** | exact serde projection of `DesignMetrics` |

`DesignMetrics` **category groups** (fields owned by `src/metrics.rs`): design
id; retained flop-form counts (`num_sync_reset_flops`,
`num_active_high_async_reset_flops`, `num_falling_edge_flops`, `num_resetless_flops`,
`num_enabled_flops`); retained signed, guarded arithmetic and extended logic
gates (`num_signed_gates`, `num_guarded_arithmetic_gates`,
`num_extended_logic_gates`, counted once per emitted module definition);
hierarchy-aware identity instrumentation (`canonical_module_signatures`,
`semantic_module_signatures`, the distinct/duplicate counts, the Phase-5/5b/6
module counts, incl. `num_mealy_fsm_modules` — the Mealy-FSM-bearing module count,
decision `0024`); overall size; composition ratios; hierarchy shape (incl. the
`*_by_depth` maps); top interface (the large `top_*` child-input-binding /
parent-cone-instance / parent-composed family); composition across the whole
hierarchy (the `hierarchy_*` family); child-interface load (the
`child_input_bindings_from_*` family + fractions); sequential / combinational
mix; weighted child complexity; reuse histogram
(`instantiated_module_histogram`).

`canonical_module_signatures` includes the memory input bindings and the FSM
transition and output tables for modules that contain those blocks. The
signature describes local structure. Structural dedup also compares the
resolved child definitions and parameter bindings at each instance.

### 6.4 `coverage` — adversarial-matrix coverage facts

| | |
| --- | --- |
| **JSON** | object |
| **Source struct** | `CoverageSummary` (incl. `coverage_gaps: string[]` and the `saw_*` boolean facts) |
| **File** | `src/bin/tool_matrix.rs` |
| **Producer** | a `tool_matrix` run (the harness aggregates per-scenario reports) |
| **Serde guarantee** | exact serde projection of `CoverageSummary` |

Provenance note: coverage facts are a property of a **matrix sweep**, not of a
single artifact (a lone module cannot prove `saw_recursive_hierarchy_*`). The
schema therefore exposes `coverage` only when the producing call ran the
matrix; otherwise it is absent with a `warnings[]` note. The agent's
`close_coverage_gap` / `triage_tool_failures` prompts (`.6`) consume this
section together with `coverage_gaps`.

### 6.5 `microdesign_manifest` / `frontend_manifest` — lane expected-facts

These are small and stable; every field is listed (they are the lane oracles'
expected-facts manifests, already byte-stable and parity-gated).

`microdesign_manifest` ← `microdesign::Manifest` (`src/microdesign/mod.rs`,
`build_manifest` / `emit_manifest`): `seed`, `top`, `params`, `localparams`,
`widths`, `generate`, `package_constants`, `const_exprs`.

`frontend_manifest` ← `frontend::Manifest` (`src/frontend/mod.rs`,
`build_manifest` / `emit_manifest`): `seed`, `top`, `packages`, `top_params`,
`top_localparams`, `instances`, `generate_branches`.

Serde guarantee: exact serde projection of the named struct; these are the
same JSON the lanes already write to `<top>.json` / stderr, so introspection
adds zero new truth for the non-DUT lanes.

### 6.6 `artifact.sv` — the emitted SystemVerilog (resource)

| | |
| --- | --- |
| **JSON** | `ResourceRef` (pointer, not inlined) |
| **Source** | `emit::to_sv(&Module)` / `emit::to_sv_in_design(&Module, &Design)`; the lane `LaneArtifact.sv` for non-DUT lanes (`src/umbrella/mod.rs`) |
| **Rationale** | `0004` "structured queries, not bulk dumps": the agent fetches the full `.sv` deliberately as a resource, not embedded in every introspection reply |
| **URI** | `anvil://artifact/<run_id>/sv`, minted by `introspect::artifact_resource_uri` and read back verbatim — see §4's `ResourceRef` contract and the `MCP-ARTIFACT-URI-RESOLUTION.1` repair |

**The `bytes` hint describes the resource the `uri` points at, and a test asserts it.**
That pairing is what turns the descriptor into something a consumer can check: it fetches
the URI and compares the length. `every_published_artifact_uri_resolves` does exactly that
for both descriptor mint sites (`kind: "module"` and `kind: "design"`).

### 6.7 `analysis` — derived-relation queries (the `analyze` surface)

`SEMANTIC-INTROSPECTION-EXPANSION` (decision `0011`, schema `1.3`) adds a
**derived-RELATION** query surface: *what does this output structurally depend
on?* It is **not** part of the default `IntrospectionDocument` (the default
`--introspect` payload stays lean — decision `0011` Q2). Instead it is a
sibling document, the **`DerivedAnalysisDocument`**, returned by the pure MCP
`analyze` tool. The resource `anvil://artifact/<run_id>/analysis/<query>`
serves the latest completed result for that artifact and query. A later
call with a different target replaces the value at the same URI.

| | |
| --- | --- |
| **JSON** | the introspection **envelope** (`schema_version` / `anvil_version` / `lane` / `request` / `artifact` / `warnings`, §4) with `introspection` replaced by an `analysis` payload |
| **Source struct** | `DerivedAnalysisDocument { …envelope…, analysis: DerivedAnalysis }` |
| **File** | `src/introspect/mod.rs` (envelope) + `src/introspect/analyze.rs` (`DerivedAnalysis` / `SupportCone` / `ReachResult` / `FlopProvenance` / `ModuleReachability` / `FlopDependencies` / `MemoryProvenance` / `FsmProvenance` / `NodeDrivers` / `NodeReaders` / `InstanceProvenance` / `InstanceInputBindings` / `InstanceInputBinding` / `LongestPath` / `PathStep` / `NodeReach` / `NodeRef`) |
| **Producer** | `output_support`: `module_support_cones` / `design_support_cones`; `input_reach`: `module_input_reach` / `design_input_reach`; `flop_reset_provenance`: `module_flop_provenance` / `design_flop_provenance`; `module_reachability`: `module_module_reachability` / `design_module_reachability`; `flop_dependencies`: `module_flop_dependencies` / `design_flop_dependencies`; `memory_provenance`: `module_memory_provenance` / `design_memory_provenance`; `fsm_provenance`: `module_fsm_provenance` / `design_fsm_provenance`; `node_drivers`: `module_node_drivers` / `design_node_drivers`; `node_readers`: `module_node_readers` / `design_node_readers`; `instance_provenance`: `module_instance_provenance` / `design_instance_provenance`; `instance_input_bindings`: `module_instance_input_bindings` / `design_instance_input_bindings`; `longest_path`: `module_longest_path` / `design_longest_path`; `node_reach`: `module_node_reach` / `design_node_reach`; `reach_path`: `module_reach_path` / `design_reach_path` — all pure (`introspect::analyze::*`) over the already-emitted `Module` / `Design`; wrapped by `introspect::derived_analysis_document` |
| **Serde guarantee** | exact serde projection of `DerivedAnalysis`; `BTreeSet` → sorted `Vec` ⇒ byte-stable |

**Invariant SCHEMA-DERIVED holds.** `DerivedAnalysis` is a pure post-hoc
traversal of the IR graph the generator already produced (the same graph
`metrics::compute` walks) — **no new computed truth, no IR field, no generator
change**, exactly like the `coverage_gaps` projection. It reports **relations**
(structural dependency), never behaviour: the `0004` no-shadow-simulator /
structure-first boundary is the permanent ceiling.

`DerivedAnalysis` **category groups** (fields owned by `src/introspect/analyze.rs`):
the `query` kind (`output_support`, `input_reach`, `flop_reset_provenance`, and
`module_reachability` — the four named kinds from decision `0011` — plus
`flop_dependencies`, the **fifth** kind, `memory_provenance`, the **sixth**,
`fsm_provenance`, the **seventh**, `node_drivers`, the **eighth**,
`node_readers`, the **ninth**, `instance_provenance`, the **tenth**,
`instance_input_bindings`, the **eleventh**, `longest_path`, the **twelfth**,
`node_reach`, the **thirteenth**, and `reach_path`, the **fourteenth**, all added
under the lane's open-ended-breadth clause) + **one of fourteen parallel result vecs**,
the one the query kind populates (the others are empty and, except for the
always-present `results`, omitted via `skip_serializing_if`):

- **`results: Vec<SupportCone>`** — the `output_support` payload. A `SupportCone`
  is the transitive **combinational** fan-in support of one target — an output
  port, or a flop `D` addressed `"flop:<id>"`: the primary-input port names
  (`support_inputs`), flop ids (`support_flops`, a register boundary — the cone
  feeding a flop's `D` is the separate `"flop:<id>"` target), and child-instance
  outputs (`support_instance_outputs`, the cone stops at the instance boundary),
  plus `cone_nodes` (distinct fan-in nodes) and `cone_depth` (maximum number of
  combinational steps). Registered memory reads and FSM outputs terminate the
  cone. A continuous memory read contributes one step and follows its address.
- **`reach_results: Vec<ReachResult>`** (schema `1.5`, `SEMANTIC-INTROSPECTION-EXPANSION.3b.2`)
  — the `input_reach` payload, the **dual fan-out** of `output_support`. A
  `ReachResult` is what one **source** structurally reaches: `target` is the
  source (an input port name, a flop `Q` addressed `"flop:<id>"`, or a
  child-instance output `"<instance>.<port>"`), `reaches_outputs` are the output
  port names whose support cone contains it, `reaches_flops` are the flop ids
  whose `D` cone contains it, and `fanout_targets` is their total. It is computed
  by **inverting** the support cones, so `X` reaches `Y` iff `Y`'s `SupportCone`
  lists `X` — the two queries cannot drift. `reach_results` carries
  `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, so an
  `output_support` document never serializes the key and stays byte-identical
  across the `1.4 → 1.5` bump; an `input_reach` document carries it with
  `results: []`.
- **`flop_provenance: Vec<FlopProvenance>`** (schema `1.6`, `SEMANTIC-INTROSPECTION-EXPANSION.4b.2`)
  — the `flop_reset_provenance` payload: per-flop **reset/data provenance** (*is
  this register reset-defined or data-driven, and how is its next state built?*).
  A `FlopProvenance` is a direct projection of one `Flop`: `flop` (id, addressed
  `"flop:<id>"`), `width`, `has_reset`, `reset_kind` (`"none"`/`"sync"`/`"async"`),
  `reset_value` (the `u128` reset value as a **decimal string** — exact on any JSON
  consumer), `default_behavior` (`"zero"` for `ZeroDefault`, `"hold"` for
  `QFeedback` — what `D` becomes when no mux select is asserted), `mux_kind`
  (`"none"`/`"one_hot"`/`"encoded"`), `mux_arms` (arm/data-slot count), and
  `has_d`. It is a direct read of `Module.flops` (no graph walk). `flop_provenance`
  carries the same `skip_serializing_if`, so `output_support`/`input_reach`
  documents stay byte-identical across the `1.5 → 1.6` bump; a
  `flop_reset_provenance` document carries it with `results: []`.
- **`module_reachability: Vec<ModuleReachability>`** (schema `1.7`, `SEMANTIC-INTROSPECTION-EXPANSION.5b.2`)
  — the `module_reachability` payload: which modules in a design are reachable from
  `design.top` via the instance graph. A `ModuleReachability` is a projection of the
  design's module table + instance edges: `module` (the module name), `reachable`
  (from the top over the `Module.instances[].module` edges), `depth` (the minimum
  instance-graph distance from the top — `0` for the top; present iff `reachable`,
  omitted otherwise), `instantiates` (the distinct child module names it directly
  instantiates, sorted), and `instance_count` (its direct-instance count, `>=
  instantiates.len()`). Computed by a min-depth BFS from `design.top` — a pure
  projection of `Design.modules` + the instance edges, no gate-graph walk; one entry
  per module, sorted by module name. `module_reachability` carries the same
  `skip_serializing_if`, so the prior three documents stay byte-identical across the
  `1.6 → 1.7` bump; a `module_reachability` document carries it with `results: []`.
  Unlike the prior three queries, `target` is a **module name** (not a port name or
  `"flop:<id>"`), the natural identifier for a module-level query.
- **`flop_dependencies: Vec<FlopDependencies>`** (schema `1.18`, `SEMANTIC-INTROSPECTION-EXPANSION.6b.2`)
  — the `flop_dependencies` payload: the module's **register-to-register dependency
  graph**. A `FlopDependencies` is, per flop: `flop` (id, addressed `"flop:<id>"`),
  `depends_on_flops` (direct register **predecessors** — flop ids whose `Q` feeds
  this flop's `D` cone, i.e. its D-cone `support_flops`), `driven_flops` (direct
  register **successors** — the transpose across the module), and `self_dependent`
  (whether `flop ∈ depends_on_flops`: a self-feedback register — a
  counter/accumulator). It is the register-level analog of `module_reachability` (a
  graph over a node class), but reuses the `output_support`/`input_reach` cone
  machinery — a direct register-graph edge `A → B` (`B ∈ depends_on_flops(A)`) means
  `B`'s `Q` feeds `A`'s `D` through pure combinational logic (one register-stage
  hop). Each edge is individually derivable from `output_support`/`input_reach` on a
  `"flop:<id>"` target, but no single one of those returns the whole register graph;
  per the agent-audience completeness rule this is the complete graph **view** in one
  query — a relation, never behaviour. `target` is `"flop:<id>"` (omit for every
  flop). `flop_dependencies` carries the same `skip_serializing_if`, so the prior
  four documents stay byte-identical across the `1.17 → 1.18` bump; a
  `flop_dependencies` document carries it with `results: []`.
- **`memory_provenance: Vec<MemoryProvenance>`** (schema `1.19`, `SEMANTIC-INTROSPECTION-EXPANSION.7b.2`)
  — the `memory_provenance` payload: per inferrable memory block, its **port
  provenance**. A `MemoryProvenance` is, per memory: `mem` (id, addressed
  `"mem:<id>"`), the structural shape `addr_width` / `data_width` / `kind`
  (`"single_port"`, `"simple_dual_port"`, `"async_read"`, `"byte_write"` or `"true_dual_port"`) /
  `single_port`, and the `SupportCone` of
  the address, data and enable bindings — `read_addr_support` / `write_addr_support` /
  `write_data_support` / `write_enable_support` (each a full support cone, `target`
  `"mem:<id>.<port>"`). Byte-masked memories also include
  `byte_enable_support` with target `"mem:<id>.byte_en"`. True dual-port
  memories include `port_b` with `address_support`, `write_data_support` and
  `write_enable_support`. The targets end in `.addr_b`, `.wdata_b` and `.we_b`.
  The top-level binding fields describe port A. The query opens the registered-read
  boundary**: support cones terminate at a registered `MemRead`
  (counted, listed nowhere); `memory_provenance` instead reports what drives a
  memory's *input* ports — built by the **same** support-cone machinery, without
  recursing *through* the memory's stored contents (a register boundary). For a
  `SinglePort` memory the read and write addresses are the same node, so the two
  address cones carry identical support (`single_port` flags this). It is a pure read
  of `Module.memories` + the per-port cones — no IR field, no generator change.
  `memory_provenance` carries the same `skip_serializing_if`, so the prior five
  documents stay byte-identical across the `1.18 → 1.19` bump; a `memory_provenance`
  document carries it with `results: []`. `target` is `"mem:<id>"` (omit for every
  memory).
- **`fsm_provenance: Vec<FsmProvenance>`** (schema `1.20`, `SEMANTIC-INTROSPECTION-EXPANSION.8b.2`)
  — the `fsm_provenance` payload: per generated-encoding FSM block, its **provenance**.
  An `FsmProvenance` is, per FSM: `fsm` (id, addressed `"fsm:<id>"`), the structural
  shape `num_states` / `encoding` (`"binary"` / `"one_hot"` / `"gray"`) / `state_width`
  (the encoded `state_q` register width) / `sel_width` / `out_width` / `is_mealy`
  (Mealy output decode over `(state_q, sel)` vs Moore over state only), and the
  `SupportCone` of its one generated input port — `sel_support` (a full support cone,
  `target` `"fsm:<id>.sel"`). It is the **direct sibling of `memory_provenance`**: the
  query that **opens the documented opaque-`FsmOut`-leaf boundary**, exactly as
  `memory_provenance` opened the `MemRead` one. The six prior queries terminate a
  support cone at an `FsmOut` (counted, listed nowhere); `fsm_provenance` instead
  reports what drives the FSM's transition-select `sel` input — built by the **same**
  support-cone machinery, without recursing *through* the FSM's registered state (a
  register boundary) and without surfacing the transition/output table *values* (the
  construction-time-resolved state-machine behaviour, deliberately out of scope — a
  relation, never behaviour). An FSM has exactly one generated input cone (`sel`); the
  table values are construction-time constants, not cones. It is a pure read of
  `Module.fsms` + the `sel` cone — no IR field, no generator change. `fsm_provenance`
  carries the same `skip_serializing_if`, so the prior six documents stay byte-identical
  across the `1.19 → 1.20` bump; a `fsm_provenance` document carries it with `results:
  []`. `target` is `"fsm:<id>"` (omit for every FSM).
  Schema `1.58` adds `state_declared_as_enum`, which specifies how the
  state and next-state variables are declared.

- **`node_drivers: Vec<NodeDrivers>`** (schema `1.21`, `SEMANTIC-INTROSPECTION-EXPANSION.9b.2`)
  — the `node_drivers` payload: per IR node, its **immediate (1-hop) driver
  adjacency**. A `NodeDrivers` is, per node: `node` (id = its index in `Module.nodes`,
  addressed `"node:<id>"`), `kind` (`"primary_input"` / `"constant"` / `"flop_q"` /
  `"mem_read"` / `"fsm_out"` / `"instance_output"` / `"gate"`), `op` (for a `Gate`, its
  `GateOp` as a stable base-op string e.g. `"and"` / `"mux"` / `"slice"`; omitted for a
  leaf), `width`, and `drivers` — the list of its direct operand `NodeRef`s **in operand
  order**. A continuous memory read lists its current address. A `NodeRef` is
  one operand's `node` (id), `kind`, and
  `name` (a resolved handle: an input port name / `"flop:<id>"` / `"mem:<id>"` /
  `"fsm:<id>"` / `"<instance>.<port>"`, or `"node:<id>"` for an interior gate /
  constant). It is the **atomic node-level primitive complementing the transitive
  `output_support` cone**: where a `SupportCone` collapses the whole fan-in to its
  boundary leaves and names neither the interior gates it crossed nor their ops,
  `node_drivers` exposes the node-level fan-in graph one hop at a time **and** surfaces
  each node's `GateOp` — genuinely new information no prior query carries. An agent can
  re-issue it per operand, walking the DAG hop by hop. It is a pure
  single one-hop pass over `Module.nodes` (no transitive walk) — no IR field, no
  generator change. `node_drivers` carries the same `skip_serializing_if`, so the prior
  seven documents stay byte-identical across the `1.20 → 1.21` bump; a `node_drivers`
  document carries it with `results: []`. `drivers` are in operand order, **not** sorted
  (operand order is semantically meaningful; it stays deterministic). `target` is
  `"node:<id>"` (omit for every node); a leaf node is a known-but-empty entry, not an
  error.
  Schema `1.59` reports `result_declared_as_enum: true` for a declared enum
  case result. Other nodes omit the field.

- **`node_readers: Vec<NodeReaders>`** (schema `1.22`, `SEMANTIC-INTROSPECTION-EXPANSION.10b.2`)
  — the `node_readers` payload: the **exact transpose of `node_drivers`** — per IR node, its
  **immediate (1-hop) readers**. A `NodeReaders` is, per node: `node` (id = its index in
  `Module.nodes`, addressed `"node:<id>"`), `kind` and `op` and `width` describing the
  **subject** node (the same vocabulary as `NodeDrivers`, mirrored field-for-field), and
  `readers` — the list of nodes that list this node as a **direct operand**, as `NodeRef`s
  in **ascending node-id order** (sorted + deduplicated, unlike `node_drivers`' operand
  order: a node's readers are a set; a reader that reads the subject twice, e.g. `x & x`,
  appears once). A reader is a gate or a continuous memory read. Together with `node_drivers` an
  agent can walk the construction DAG in **either direction** one hop at a time, with the
  provable duality `B ∈ node_drivers(A).drivers` ⇔ `A ∈ node_readers(B).readers`. Only
  node-to-node operand fan-out is reported: a node that drives a module output port or a
  flop `D` and has no node operands consuming it has an **empty `readers`**.
  Use `input_reach` for the cone-level fan-out. It is a pure one-pass transpose of
  the node-operand relation — no IR field, no generator change. `node_readers` carries the
  same `skip_serializing_if`, so the prior eight documents stay byte-identical across the
  `1.21 → 1.22` bump; a `node_readers` document carries it with `results: []`. `target` is
  `"node:<id>"` (omit for every node); a node with no readers is a known-but-empty entry, not
  an error.

- **`instance_provenance: Vec<InstanceProvenance>`** (schema `1.23`,
  `SEMANTIC-INTROSPECTION-EXPANSION.11b.2`) — the `instance_provenance` payload: for each
  child instance in a design's top, the support cone of each child output port built **inside
  the child module's own node graph**. It is the **third opaque-leaf boundary-opener** —
  opening `Node::InstanceOutput`, the sibling of `memory_provenance`'s `MemRead` +
  `fsm_provenance`'s `FsmOut` (the three opaque leaves a support cone terminates at) — and the
  **first and only query that crosses the module boundary** (every other query lives in one
  module's node graph), which is exactly why it is **design-only**: a bare `Module` carries the
  `InstanceOutput` leaves but not the child module definitions needed to descend. An
  `InstanceProvenance` is, per child instance: `instance` (its name, the entity), `module` (the
  child module it instantiates), `role` (`"planned_child"`, `"parent_cone"` or `"no_port_child"`), and
  `output_support` — one `SupportCone` per child **output port** (in the child's declaration
  order), each with `target = "<instance>.<child-output-port-name>"` (the exact name the other
  queries give that leaf) and child-**internal** support leaves (the child's input ports, flops,
  and grand-child instance outputs). Each cone is built by the **same** `build_cone` machinery
  `output_support` uses — only the walked `Module` is the child, not the analyzed top — so it is
  a pure projection, no IR field, no generator change. `instance_provenance` carries the same
  `skip_serializing_if`, so the prior nine documents stay byte-identical across the
  `1.22 → 1.23` bump; an `instance_provenance` document carries it with `results: []`. `target`
  is a child instance **name** (omit for every instance); a child with no output ports is a
  known-but-empty entry, an unknown instance name is an error. The single-module
  (`module_instance_provenance`) variant is the degenerate no-child-definitions case (instances
  with empty cones). Scope boundary (future): no input-binding chaining; descends exactly one
  level (grand-child outputs are cone leaves).

- **`instance_input_bindings: Vec<InstanceInputBindings>`** (schema `1.24`,
  `SEMANTIC-INTROSPECTION-EXPANSION.12b.2`) — the `instance_input_bindings` payload: the
  **parent-side dual of `instance_provenance`**. For each child instance in a design's top, the
  **parent node** driving each of the child's **input** ports — read from the instance's `inputs`
  binding table (`Instance.inputs: Vec<(PortId, NodeId)>`). Where `instance_provenance` *descends
  into the child* to report each output's support cone (in the child's terms), this query *ascends
  to the parent* to report what drives each input (in the parent's terms); chaining the two traces
  a parent signal across the module boundary through a child output and back. An
  `InstanceInputBindings` is, per child instance: `instance` (its name, the entity), `module` (the
  child module it instantiates), `role` (`"planned_child"`, `"parent_cone"` or `"no_port_child"`), and
  `input_bindings` — one `InstanceInputBinding { port, driver }` per **bound** child input port (in
  ascending child PortId order). `port` is the child input **port name** in a design (or the
  `"port<id>"` fallback in a bare module); `driver` is the parent node as a `NodeRef` (`node` /
  `kind` / resolved `name` — a parent input name, a parent `"flop:<id>"`, a sibling
  `"<sibling>.<port>"`, or a parent `"node:<id>"`), resolved in the parent's graph by the **same**
  `node_ref_of` helper `node_drivers` uses — a pure read, no IR field, no generator change.
  `instance_input_bindings` carries the same `skip_serializing_if`, so the prior ten documents stay
  byte-identical across the `1.23 → 1.24` bump; an `instance_input_bindings` document carries it
  with `results: []`. `target` is a child instance **name** (omit for every instance); an instance
  with no data bindings is a known-but-empty entry, an unknown instance name is an error. Unlike
  `instance_provenance`, the single-module (`module_instance_input_bindings`) variant is
  **non-degenerate** — the parent driver lives in the bare module's own graph, so it carries real
  bindings; only the child input port *name* degrades to `"port<id>"`. Scope boundary (the
  `node_drivers` one-hop precedent): `driver` is the immediate (1-hop) parent node — chain
  `output_support` / `node_drivers` on `driver.node` for the transitive parent cone.
- **`longest_path: Vec<LongestPath>`** (schema `1.25`,
  `SEMANTIC-INTROSPECTION-EXPANSION.13b.2`) — the `longest_path` payload: one representative
  **longest combinational fan-in path** of a target. It is the **witness for `output_support`'s
  scalar `cone_depth`** and the **transitive complement to `node_drivers`**: where `output_support`
  collapses the whole fan-in to its boundary leaves (and reports `cone_depth` only as a number) and
  `node_drivers` shows a single node's 1-hop operands, and `longest_path` returns the ordered
  combinational steps realizing the deepest path. A `LongestPath` is, per resolved target: `target` (an
  output port name, or `"flop:<id>"` — the **same namespace as `output_support`**), `depth` (the
  step count, `== path.len() == output_support(target).cone_depth`), `path` (the ordered
  `PathStep { node, op, width }` records from the driver toward the leaf), and `leaf` (the terminal boundary leaf as a
  `NodeRef` — a primary input / flop `"flop:<id>"` / instance output / `"mem:<id>"` / `"fsm:<id>"` /
  constant; omitted only when the target is **undriven**). The chain is made unique + byte-stable by
  a deterministic tie-break that chooses the smallest operand node id when depths match.
  Gates use their operation names and a continuous read uses `"async_read"`. The depth is
  structural and uses no delay model. A pure two-pass walk of the existing node graph — no IR field, no
  generator change. `longest_path` carries the same `skip_serializing_if`, so the prior eleven
  documents stay byte-identical across the `1.24 → 1.25` bump; a `longest_path` document carries it
  with `results: []`. `target` is an output port name or `"flop:<id>"` (omit for every output); a
  resolvable-but-undriven target is a known-but-empty entry (empty `path`, no `leaf`), an unknown
  target is an error.
- **`node_reach: Vec<NodeReach>`** (schema `1.26`,
  `SEMANTIC-INTROSPECTION-EXPANSION.14b.2`) — the `node_reach` payload: per IR node, its
  **transitive combinational fan-OUT** — the boundary sinks it reaches. It is the **transitive
  complement to `node_readers`**, completing the node-addressed driver/reader × 1-hop/transitive
  matrix (`node_drivers` = backward 1-hop, `node_readers` = forward 1-hop, `longest_path` = backward
  transitive, `node_reach` = the forward-transitive corner), and the **node-addressed generalization
  of `input_reach`** (which is seeded only at cone-leaf sources). A `NodeReach` is, per node: `node`
  (id, addressed `"node:<id>"`), `kind` / `op` / `width` (the node-family header, mirroring
  `NodeReaders`), `reaches_outputs` (the output port names whose driving node is in the node's
  forward closure, sorted), `reaches_flops` (the flop ids whose `D` node is in the closure, sorted),
  and `fanout_targets` (their total). It is computed by a **forward-closure walk** over the reader
  index (the transpose of operands), including continuous read addresses. The walk records
  flop `D` sinks and stops at registered stages. The sinks are output ports and flop `D` cones
  (symmetric with `input_reach`;
  a node that only feeds a child-instance input reaches nothing — chain `instance_input_bindings` →
  `instance_provenance` to cross the module boundary). Provable consistency:
  `node_reach("node:<PrimaryInput-of-i>").{reaches_outputs, reaches_flops} ==
  input_reach(i).{reaches_outputs, reaches_flops}`. A pure walk of the existing node graph — no IR
  field, no generator change. `node_reach` carries the same `skip_serializing_if`, so the prior
  twelve documents stay byte-identical across the `1.25 → 1.26` bump; a `node_reach` document carries
  it with `results: []`. `target` is `"node:<id>"` (omit for every node); a node that reaches no
  sink is a known-but-empty entry, an out-of-range / malformed target is an error.

- **`reach_path: Vec<ReachPath>`** (schema `1.27`,
  `SEMANTIC-INTROSPECTION-EXPANSION.15b.2`) — the `reach_path` payload: per start node, one
  representative **longest combinational fan-OUT path** — the ordered combinational steps
  from the node *forward* to a boundary **sink**. It is the **forward-transitive witness**: the
  **forward complement to `longest_path`** (the backward fan-in witness) and the **path-witness for
  `node_reach`** (the forward fan-out *set*) — `node_reach` reports *which* sinks a node reaches,
  `reach_path` reports the longest chain *to* one of them, exactly as `longest_path` realizes
  `output_support`'s scalar `cone_depth`. A `ReachPath` is, per node: `node` (id, `"node:<id>"`),
  `depth` (the step count `== path.len()`), `path` (the ordered chain, each a
  `PathStep { node, op, width }` — the **same** step type as `longest_path`), and `sink`
  (`Option<String>` — the boundary sink in the `output_support`/`longest_path` target namespace: an
  output port name, or `"flop:<id>"`; `None` iff the node reaches no sink). It is computed by a
  greedy forward descent using the greatest remaining depth to a sink along the reader index (the operand
  transpose), ties broken by smallest reader id ⇒ a unique byte-stable path; the **register boundary
  is automatic** (a flop is not a `Gate`). Provable consistency:
  `reach_path(n).sink.is_some() == (node_reach(n).fanout_targets > 0)`, the chosen `sink ∈
  node_reach(n)`'s sink set, and `depth == path.len()`. The depth is structural, as in
  `longest_path`. A pure walk of the existing node graph — no IR field, no
  generator change. `reach_path` carries the same `skip_serializing_if`, so the prior thirteen
  documents stay byte-identical across the `1.26 → 1.27` bump; a `reach_path` document carries it with
  `results: []`. `target` is `"node:<id>"` (omit for every node); a node that reaches no sink is a
  known-but-empty entry (empty `path`, `sink: null`), an out-of-range / malformed target is an error.

`target = None` ⇒ all targets/sources/flops/modules/memories/FSMs/nodes/instances (per the
agent-audience completeness rule); an unknown `query` or `target` is rejected with
JSON-RPC `-32602`.

### 6.8 `coverage_readout` — achieved-coverage readout (the steering read surface)

`COVERAGE-STEERED-GENERATION` (decision `0023`, schema `1.12`) adds the **read**
half of construction-time coverage steering: *what did this run actually
exercise?* It is the achieved coverage the steering **prior** (the `.2a`
`roll_knob` probability multiplier) is meant to bend, and the input an outer
measure→derive→re-steer loop (decision `0023` §4) reads to compute the next
[`SteeringConfig`]. Unlike the `analysis` surface (§6.7, kept out of the default
document), the readout is **embedded** in the default DUT
`IntrospectionPayload` under `coverage_readout`, **and** returned standalone by
the pure MCP `coverage` tool as the sibling `CoverageDocument` (envelope reuse +
a single `coverage` payload) — the **same** projection feeds both, so they
cannot drift.

| | |
| --- | --- |
| **JSON** | object: `knob_fire_rates` + `category_fire_rates` (maps of `{attempts, fires, fire_rate}`) + `gate_kind_histogram` + `gate_operand_count_histogram` + `gate_depth_histogram` |
| **Source struct** | `coverage::CoverageReadout` / `coverage::KnobCoverage` |
| **File** | `src/introspect/coverage.rs` (the projection) + `src/introspect/mod.rs` (the `coverage_readout` payload key + the `CoverageDocument` envelope) |
| **Producer** | `coverage::module_coverage(&Metrics)` (a `module` artifact) / `coverage::design_coverage(&[Metrics])` (the cross-child aggregate of a `design`); wrapped for the MCP tool by `introspect::coverage_document` |
| **Serde guarantee** | exact projection of the run's `Metrics`; every map is a `BTreeMap`, `fire_rate` is a round-half-up integer-ppm quotient (6 dp) → byte-stable |

**Invariant SCHEMA-DERIVED holds.** A `CoverageReadout` computes **zero new
generator truth** — it is a pure function of the per-knob roll counters
(`knob_roll_attempts` / `knob_roll_fires`) and the gate-kind / operand-arity /
depth histograms `Metrics` already records. The one *derived* quantity is the
empirical **fire rate** (`fires / attempts`, the division an agent would
otherwise do) plus its per-`KnobId::category` roll-up
(<!--enum:steer-categories-->`state` / `selectors` / `datapath` / `terminals` / `motifs` / `emission` / `qualifiers` / `sharing` / `hierarchy`<!--/enum:steer-categories--> —
the same coarse taxonomy a `SteeringConfig` targets). `attempts` / `fires` are
the **exact** integers; `fire_rate` is rounded to parts-per-million via integer
arithmetic so the field is byte-identical across evaluation contexts (the
determinism contract, §3 — a raw `f64` division can differ by 1 ULP between two
call sites). The matrix-only `saw_*` coverage facts are **not** here (§6.4): a
lone artifact cannot prove them. `coverage_readout` carries
`#[serde(default, skip_serializing_if = "Option::is_none")]`, so the non-DUT
lanes (no `Metrics`) omit it and a `1.11` consumer ignores the new key.

[`SteeringConfig`]: ../src/config.rs

---

## 7. Versioning policy

The introspection contract is versioned with `schema_version`, a `MAJOR.MINOR`
string carried in every document (§4). The policy is anchored to the `serde`
behaviour the source structs already use.

- **MINOR bump (backward-compatible).** Adding a new envelope field, a new
  embedded section, or surfacing struct fields that are added with
  `#[serde(default)]`. Existing consumers keep working: unknown keys are
  ignored by tolerant readers, and absent new keys fall back to defaults. The
  many `#[serde(default)]` annotations already on `Config` / `Metrics` /
  `DesignMetrics` fields are exactly what makes additive growth a MINOR change.
- **MAJOR bump (breaking).** Removing or renaming an envelope field; changing
  a field's type or units; changing the meaning of an existing field; removing
  a section; or any change that an existing consumer pinned to the prior
  `schema_version` could misread. A struct field rename in `metrics`/`config`
  that reaches the wire surface is a MAJOR change and travels with a
  `schema_version` MAJOR bump.
- **Lockstep with `anvil_version`.** `anvil_version` (crate version) is always
  present so an agent can distinguish "same schema, newer generator" (facts may
  differ in value) from "newer schema" (shape may differ). Today both are
  early: `schema_version = "1.75"`, `anvil_version = "0.1.0"`.
- **Negotiation.** The `.4` MCP server / `.3` CLI surface advertise the
  `schema_version`(s) they emit. A consumer pins or range-matches on
  `schema_version`; an emitter asked for an unsupported version MUST refuse
  explicitly (a typed error), never silently emit a different shape.
- **Determinism preserved across versions.** A version bump never introduces
  wall-clock, randomness, or host-specific data into the envelope; documents
  stay pure functions of `(schema_version, anvil_version, lane, seed, knobs, stream_index)`
  (§3).

This document defines **`schema_version = "1.75"`**.

- **`1.0` → `1.1` (`IDENTITY-DEEPENING.2b`).** Additive MINOR bump:
  surfaced the new `Metrics::bisimulation_flops_merged` field (the opt-in
  bounded bisimulation flop-merge count) in `module_metrics`. Backward
  compatible — a `1.0` consumer simply ignores the new key. No envelope
  field was removed, renamed, or retyped; determinism is preserved.
- **`1.1` → `1.2` (`SV-VERSION-TARGETING.2b.1`).** Additive MINOR bump:
  surfaced the new `Config::sv_version` field (the opt-in `--sv-version`
  emission-target capability, an `SvVersion` enum serialized as the bare
  year `"2012"`/`"2017"`/`"2023"`, `#[serde(default)]` = `"2012"`) in
  `request.knobs`. Backward compatible — a `1.1` consumer ignores the new
  key, and an absent key reads back as the `"2012"` floor. No envelope
  field was removed, renamed, or retyped; the default-`dut` artifact stays
  byte-identical, so determinism is preserved.
- **`1.2` → `1.3` (`SEMANTIC-INTROSPECTION-EXPANSION.2b`).** Additive MINOR
  bump: added the derived-relation **analysis** surface (§6.7) — the pure MCP
  `analyze` tool + the sibling `DerivedAnalysisDocument` (envelope reuse + an
  `analysis: DerivedAnalysis` payload). The **default `IntrospectionDocument`
  shape is unchanged** — only its `schema_version` string advances — so a `1.2`
  consumer of the default `--introspect` document keeps working; the new
  document is reached only via the opt-in `analyze` tool. No envelope field was
  removed, renamed, or retyped; `analysis` is SCHEMA-DERIVED (a pure IR-graph
  projection, §6.7) so it adds no new computed truth; the default-`dut`
  artifact stays byte-identical and determinism is preserved.
- **`1.3` → `1.4` (`IDENTITY-DEEPENING.3b.2b.2a`).** Additive MINOR bump:
  surfaced the new `DesignMetrics::sequential_module_proof_signatures`
  (`Vec<Option<u64>>`, one sequential proof-class id per module) and
  `DesignMetrics::num_sequentially_duplicate_module_pairs` fields (the
  whole-leaf-module sequential-equivalence projection) in `design_metrics`. Both
  are `#[serde(default)]`, so a `1.3` consumer ignores them and an absent key
  reads back as empty / `0`. RTL-invisible (a post-hoc `DesignMetrics`
  projection — exactly the additive-growth case §7 names); the default-`dut`
  artifact stays byte-identical, so determinism is preserved.
- **`1.4` → `1.5` (`SEMANTIC-INTROSPECTION-EXPANSION.3b.2`).** Additive MINOR
  bump: added the **second** derived-query kind `input_reach` (§6.7) — the dual
  fan-out of `output_support`. `DerivedAnalysis` gains a second
  `reach_results: Vec<ReachResult>` field, `#[serde(default,
  skip_serializing_if = "Vec::is_empty")]`, so an `output_support` analysis
  document is **byte-identical to `1.4`** (the key is omitted) and only an
  `input_reach` document carries it (with `results: []`). A `1.4` consumer of an
  `output_support` document keeps working unchanged; the new kind is reached only
  via `analyze {query: "input_reach"}`. No envelope field was removed, renamed,
  or retyped; `reach_results` is SCHEMA-DERIVED (a pure inversion of the support
  cones, §6.7) so it adds no new computed truth; the default-`dut` artifact stays
  byte-identical and determinism is preserved.
- **`1.5` → `1.6` (`SEMANTIC-INTROSPECTION-EXPANSION.4b.2`).** Additive MINOR
  bump: added the **third** derived-query kind `flop_reset_provenance` (§6.7) —
  per-flop reset/data provenance. `DerivedAnalysis` gains a third
  `flop_provenance: Vec<FlopProvenance>` field, `#[serde(default,
  skip_serializing_if = "Vec::is_empty")]`, so `output_support` / `input_reach`
  documents are **byte-identical to `1.5`** (the key is omitted) and only a
  `flop_reset_provenance` document carries it (with `results: []`). A `1.5`
  consumer of the prior documents keeps working unchanged; the new kind is reached
  only via `analyze {query: "flop_reset_provenance"}`. No envelope field was
  removed, renamed, or retyped; `flop_provenance` is SCHEMA-DERIVED (a direct
  projection of `Module.flops`, §6.7) so it adds no new computed truth; the
  default-`dut` artifact stays byte-identical and determinism is preserved.
- **`1.6` → `1.7` (`SEMANTIC-INTROSPECTION-EXPANSION.5b.2`).** Additive MINOR
  bump: added the **fourth** derived-query kind `module_reachability` (§6.7) —
  which modules in a design are reachable from `design.top` via the instance graph.
  `DerivedAnalysis` gains a fourth `module_reachability: Vec<ModuleReachability>`
  field, `#[serde(default, skip_serializing_if = "Vec::is_empty")]`, so
  `output_support` / `input_reach` / `flop_reset_provenance` documents are
  **byte-identical to `1.6`** (the key is omitted) and only a `module_reachability`
  document carries it (with `results: []`). A `1.6` consumer of the prior documents
  keeps working unchanged; the new kind is reached only via `analyze {query:
  "module_reachability"}`. No envelope field was removed, renamed, or retyped;
  `module_reachability` is SCHEMA-DERIVED (a pure BFS projection of `Design.modules`
  + the instance edges, §6.7) so it adds no new computed truth; the default-`dut`
  artifact stays byte-identical and determinism is preserved. This is the **fourth
  and last named query kind** from decision `0011`.
- **`1.7` → `1.8` (`STRUCTURED-EMISSION-EXPANSION.2b.2a`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_combinational_functions` field (the count
  of gates a module emits as a combinational `function automatic` projection —
  `Module.function_emit_gates.len()`, the opt-in `function_emit_prob` knob,
  decision `0012`) in `module_metrics`. `#[serde(default)]`, so a `1.7` consumer
  ignores the new key and an absent key reads back as `0`. RTL-invisible (a
  post-hoc structural count of an emitter-surface annotation — exactly the
  additive-growth case §7 names, like the `1.0 → 1.1` `bisimulation_flops_merged`
  Metrics-field bump); the default-`dut` artifact stays byte-identical, so
  determinism is preserved. (The companion `function_emit_prob` *knob* was added
  to `request.knobs` at `.2b.1` under the existing version via `#[serde(default)]`,
  per the default-off probability-knob precedent — `soft_union_slice_prob` /
  `aggregate_prob` / `memory_prob` / `fsm_prob` / `multi_clock_prob`; this bump is
  for the new derived **metric**, not the knob.)
- **`1.8` → `1.9` (`STRUCTURED-EMISSION-EXPANSION.4b.2a`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_generate_loops` field (the count of
  `{N{x}}` replication gates a module emits as a single-level `generate for` loop
  projection — `Module.generate_loop_gates.len()`, the opt-in
  `generate_loop_emit_prob` knob, decision `0013`) in `module_metrics`.
  `#[serde(default)]`, so a `1.8` consumer ignores the new key and an absent key
  reads back as `0`. RTL-invisible (a post-hoc structural count of an
  emitter-surface annotation — exactly the additive-growth case §7 names, like the
  `1.7 → 1.8` `num_emitted_combinational_functions` Metrics-field bump); the
  default-`dut` artifact stays byte-identical, so determinism is preserved. (The
  companion `generate_loop_emit_prob` *knob* was added to `request.knobs` at
  `.4b.1` under the existing version via `#[serde(default)]`, per the default-off
  probability-knob precedent — `function_emit_prob` / `soft_union_slice_prob` /
  `aggregate_prob` / `memory_prob` / `fsm_prob` / `multi_clock_prob`; this bump is
  for the new derived **metric**, not the knob.)
- **`1.9` → `1.10` (`STRUCTURED-EMISSION-EXPANSION.6b.2a`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_combinational_tasks` field (the count of
  combinational gates a module emits as a `task automatic` projection —
  `Module.task_emit_gates.len()`, the opt-in `task_emit_prob` knob, decision
  `0014`) in `module_metrics`. `#[serde(default)]`, so a `1.9` consumer ignores the
  new key and an absent key reads back as `0`. RTL-invisible (a post-hoc structural
  count of an emitter-surface annotation — exactly the additive-growth case §7
  names, like the `1.8 → 1.9` `num_emitted_generate_loops` Metrics-field bump); the
  default-`dut` artifact stays byte-identical, so determinism is preserved. (The
  companion `task_emit_prob` *knob* was added to `request.knobs` at `.6b.1` under
  the existing version via `#[serde(default)]`, per the default-off
  probability-knob precedent; this bump is for the new derived **metric**, not the
  knob.) MINOR is an integer, so this is `1.9 → 1.10` (ten), not a decimal.
- **`1.10` → `1.11` (`STRUCTURED-EMISSION-EXPANSION.10b.2`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_cone_functions` field (the count of
  combinational *cones* a module emits as a multi-gate `function automatic`
  projection — `Module.cone_function_gates.len()`, the opt-in
  `cone_function_emit_prob` knob, decision `0016`) in `module_metrics`.
  `#[serde(default)]`, so a `1.10` consumer ignores the new key and an absent key
  reads back as `0`. RTL-invisible (a post-hoc structural count of an
  emitter-surface annotation — exactly the additive-growth case §7 names, like the
  `1.9 → 1.10` `num_emitted_combinational_tasks` Metrics-field bump); the
  default-`dut` artifact stays byte-identical, so determinism is preserved. This
  metric is **separate** from `num_emitted_combinational_functions` (the
  single-gate `function_emit_prob` surface); the cone surface has its own knob, so
  the shipped single-gate surface is untouched. (The companion
  `cone_function_emit_prob` *knob* was added to `request.knobs` at `.10b.1` under
  the existing version via `#[serde(default)]`, per the default-off
  probability-knob precedent; this bump is for the new derived **metric**, not the
  knob.) MINOR is an integer, so this is `1.10 → 1.11` (eleven), not a decimal.
- **`1.11` → `1.12` (`COVERAGE-STEERED-GENERATION.2b`).** Additive MINOR bump:
  added the achieved-coverage **readout** (§6.8) — the new
  `IntrospectionPayload::coverage_readout` section (`coverage::CoverageReadout`)
  on every DUT `module` / `design` document, plus the sibling `CoverageDocument`
  returned by the pure MCP `coverage` tool. It projects the run's per-knob +
  per-category empirical fire rates (`fires / attempts`) and the gate-kind /
  operand-arity / depth histograms — the read half of coverage-steered
  generation (decision `0023`). `coverage_readout` carries `#[serde(default,
  skip_serializing_if = "Option::is_none")]`, so the non-DUT lanes (no `Metrics`)
  omit the key and a `1.11` consumer ignores it. SCHEMA-DERIVED (a pure
  projection of the `Metrics` ANVIL already records — the `1.0 → 1.1`
  `bisimulation_flops_merged` additive-growth precedent §7 names — with the
  `fire_rate` rounded to integer parts-per-million so the field is byte-stable
  across evaluation contexts); the default-`dut` **artifact** (`.sv`) stays
  byte-identical and determinism is preserved. MINOR is an integer, so this is
  `1.11 → 1.12` (twelve), not a decimal.
- **`1.12` → `1.13` (`CAPABILITY-BREADTH-EXPANSION.2b.1`).** Additive MINOR bump:
  surfaced the new `DesignMetrics::num_mealy_fsm_modules` field (§6.3) — the count
  of design modules carrying at least one **Mealy** FSM (a `Fsm` whose output is
  decoded over the current state *and* input; decision `0024`). SCHEMA-DERIVED (a
  pure filter over `Module::fsms` for `mealy_outputs.is_some()` — the `1.0 → 1.1`
  additive-growth precedent), `<= num_fsm_modules`, `0` for every default-off
  design (`fsm_mealy_prob == 0.0`). Backward compatible — a `1.12` consumer ignores
  the new integer key; no field was removed/renamed/retyped; the default-`dut`
  **artifact** (`.sv`) stays byte-identical and determinism is preserved. MINOR is
  an integer, so this is `1.12 → 1.13` (thirteen), not a decimal.
- **`1.13` → `1.14` (`STRUCTURED-EMISSION-EXPANSION.12b.2`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_multi_output_tasks` field — the count of
  co-supported gate groups the emitter projects as one multi-output combinational
  `task automatic` (decision `0025`). SCHEMA-DERIVED (a count of
  `Module::multi_output_task_groups`, an emitter-surface annotation — the
  `1.7 → 1.8` `num_emitted_combinational_functions` additive-growth precedent), `0`
  for every default-off module (`multi_output_task_emit_prob == 0.0`). Backward
  compatible — a `1.13` consumer ignores the new integer key; no field was
  removed/renamed/retyped; the default-`dut` **artifact** (`.sv`) stays
  byte-identical and determinism is preserved. MINOR is an integer, so this is
  `1.13 → 1.14` (fourteen), not a decimal.
- **`1.14` → `1.15` (`STRUCTURED-EMISSION-EXPANSION.15b.2`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_mux_if_blocks` field — the count of 2:1
  `Mux` gates the emitter projects as a procedural `always_comb` `if`/`else` block
  (decision `0027`, the lane's seventh structured surface and its first
  procedural-conditional one). SCHEMA-DERIVED (a count of `Module::mux_if_gates`,
  an emitter-surface annotation — the `1.7 → 1.8`
  `num_emitted_combinational_functions` additive-growth precedent), `0` for every
  default-off module (`mux_if_emit_prob == 0.0`). Backward compatible — a `1.14`
  consumer ignores the new integer key; no field was removed/renamed/retyped; the
  default-`dut` **artifact** (`.sv`) stays byte-identical and determinism is
  preserved. MINOR is an integer, so this is `1.14 → 1.15` (fifteen), not a decimal.
  The current count follows the emitted blocks. A marked mux with three literal
  operands remains an inline ternary and contributes zero.
- **`1.20` → `1.21` (`SEMANTIC-INTROSPECTION-EXPANSION.9b.2`).** Additive MINOR bump:
  added the **eighth** derived `analyze` query kind `node_drivers` — per IR node its
  **immediate (1-hop) driver adjacency**: `kind` / `width` / gate `op` (for a `Gate`) +
  the list of its direct operand `NodeRef`s (`node` / `kind` / resolved `name`) **in
  operand order**, carried by an eighth `DerivedAnalysis.node_drivers: Vec<NodeDrivers>`
  parallel vec (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The fourth
  query beyond decision `0011`'s four named kinds — the **atomic node-level primitive
  complementing the transitive `output_support` cone**: where a cone collapses to its
  boundary leaves and names neither interior gates nor their ops, `node_drivers` exposes
  the node-level fan-in graph one hop at a time and surfaces each node's `GateOp`.
  SCHEMA-DERIVED (a single one-hop pass over `Module.nodes` — not new computed truth).
  Backward compatible: the `node_drivers` key is `skip_serializing_if`-omitted on every
  other `analyze` document, so the seven prior query documents and the default-`dut`
  **artifact** (`.sv`) stay byte-identical; a `1.20` consumer ignores the new query kind.
  MINOR is an integer, so this is `1.20 → 1.21` (twenty-one), not a decimal.
- **`1.21` → `1.22` (`SEMANTIC-INTROSPECTION-EXPANSION.10b.2`).** Additive MINOR bump:
  added the **ninth** derived `analyze` query kind `node_readers` — the **exact transpose
  of `node_drivers`**: per IR node its **immediate (1-hop) readers** (the nodes that list
  it as a direct operand), as `NodeRef`s in **ascending node-id order** (sorted +
  deduplicated), with the subject node's `kind` / `op` / `width` mirrored from
  `NodeDrivers`, carried by a ninth `DerivedAnalysis.node_readers: Vec<NodeReaders>`
  parallel vec (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The fifth
  query beyond decision `0011`'s four named kinds — the **node-level fan-out dual of
  `node_drivers`**, with the provable duality `B ∈ node_drivers(A).drivers` ⇔
  `A ∈ node_readers(B).readers`, so an agent can walk the construction DAG in either
  direction one hop at a time. Only node-to-node operand fan-out is reported (output-port /
  flop-`D` drives are out of scope — the exact transpose of `node_drivers`' operand-only
  fan-in). SCHEMA-DERIVED (a one-pass transpose of the node-operand relation — not new
  computed truth). Backward compatible: the `node_readers` key is
  `skip_serializing_if`-omitted on every other `analyze` document, so the eight prior query
  documents and the default-`dut` **artifact** (`.sv`) stay byte-identical; a `1.21`
  consumer ignores the new query kind. MINOR is an integer, so this is `1.21 → 1.22`
  (twenty-two), not a decimal.
- **`1.28` → `1.29` (`SEMANTIC-INTROSPECTION-EXPANSION.16`).** Additive MINOR bump:
  surfaced five new `Metrics` fields — `num_fsms`, `num_mealy_fsms`, `num_memories`,
  `num_packed_aggregate_groups`, `num_array_packed_aggregate_groups`, the **per-module**
  motif-presence counts. **What it repairs:** the three richer motifs
  (generated-encoding FSM, inferrable memory, packed-aggregate interface) were counted
  **only** by the `DesignMetrics` fields in §6.3, which count *modules* — and a
  non-hierarchical run produces a `Module`, not a `Design`, so it emits no
  `design_metrics` section at all (§5). Measured at `CAPABILITY-BREADTH-EXPANSION.5a`
  (`2026-08-14`): `anvil --seed 3 --count 1 --fsm-prob 1.0` emits a real FSM
  (`fsm_state_0` / `fsm_next_0`, the nested `case(state)` next-state block, the
  `localparam` encoding) and `--memory-prob 1.0` a real 4×8 inferrable RAM, and
  `--introspect` reported **no metric for either** — so decision `0017`'s *queryable via
  `--introspect`* clause did not hold in the **default** lane. The finding's premise was
  re-derived before the fix with a brace-balanced parse of the struct body (the first
  method truncated at a fixed line window and under-counted): of `Metrics`' **69** fields
  the only one matching `fsm|mem|aggregate|union|param|packed` was `fsms_merged` — a
  **dedup** statistic counting FSM blocks merged *away* by the state-sharing pass, which
  reads `0` on a module carrying a real FSM. **Honest mitigation, stated because it bounds
  the severity:** `coverage_readout` did record the fire (`fsm_prob` attempts 1 / fires 1
  on that run), so the construct was not unobservable — the metrics surface and the
  steering surface simply disagreed about which lane reports a motif, and that
  disagreement was the defect. **Shape:** per-module counts on `Metrics`, the shape the
  rest of the surface already uses (`num_flops`, `num_instances`, `num_clock_domains`, the
  nine `num_emitted_*`). The rejected alternative was emitting `design_metrics` for a
  one-module run: the artifact *is* a `Module`, so `artifact.kind` would have to lie, and
  `DesignMetrics`' hierarchy and composition families are meaningless for a leaf — a
  section of near-total zeros is noise, not queryability. The aggregate count is a
  **side** count (`0`/`1`/`2`) rather than a presence bit, because a module carries at
  most one `AggregateLayout` whose `inputs`/`outputs` groups are independently optional —
  so it says *which half* of the interface was projected, which the per-design field
  cannot. **The per-design fields are NOT thereby a `0033` shadow, and the test was
  applied rather than waved through:** rule (a) requires *derivable ∧ growth-coupled ∧
  **silent***, and the third fails — both levels are recomputed from the IR on every run,
  so neither is a hand-maintained copy that can fall out of date, and they answer
  different questions (*how many in this module* vs *how many modules carry at least
  one*). What **would** have been a second mechanism is the *predicate*, so the five
  counts are factored into one `metrics::motif_counts` helper that `compute` and
  `compute_design` both call (`feedback_full_factorization`), with an in-crate proof
  asserting each `num_*_modules` equals the count of modules whose per-module count is
  non-zero. That proof is negative-controlled on all five legs; the control **found a real
  defect in the proof itself** — the first version raised `memory_prob` and `fsm_prob`
  together, and because the generator rolls memory first and returns early on a hit it
  built **zero** FSMs, leaving the FSM leg comparing `0 == 0`. Each leg now configures the
  motif it tests and asserts its own non-vacuity. SCHEMA-DERIVED (pure reads of
  `Module::fsms` / `::memories` / `::aggregate_layout`); all five `#[serde(default)]`, so
  a `1.28` consumer ignores five new integer keys; all five read `0` under the default
  knobs; the `dut` **artifact** (`.sv`) stays byte-identical (snapshots 6/6) and
  determinism is preserved. MINOR is an integer, so this is `1.28 → 1.29` (twenty-nine),
  not a decimal.
- **`1.74` → `1.75` (`CAPABILITY-BREADTH-EXPANSION.14a`).** Adds
  `stateful_cone_prob` to the effective configuration and its existing
  named coverage maps. This version also accounts for the additive
  `constant_literal_radix` setting from `.7l.1`. Omitted values default
  to `0.0` and `hex` respectively. The schema version participates in
  resource addressing.
- **`1.73` → `1.74` (`MCP-COMPLETENESS.3.2`).** Adds the optional
  `request.stream_index` for DUT positions after zero. The schema version
  participates in content addressing, so addresses advance together.
- **`1.72` → `1.73` (`CAPABILITY-BREADTH-EXPANSION.7k.1`).** Adds the
  `if_chain_qualifier` setting and emitted procedural qualifier counts.
- **`1.71` → `1.72` (`CAPABILITY-BREADTH-EXPANSION.7j.3`).** Adds the
  `package_power_widths` setting and emitted package and reference counts.
- **`1.70` → `1.71` (`CAPABILITY-BREADTH-EXPANSION.7j.2`).** Adds the
  `unbased_output_select` setting and emitted selector literal counts.
- **`1.69` → `1.70` (`CAPABILITY-BREADTH-EXPANSION.7j.1`).** Adds the
  `width_parameter_type` setting and emitted declaration counts by type.
- **`1.68` → `1.69` (`CAPABILITY-BREADTH-EXPANSION.7i.4`).** Adds the
  `output_assignment_include` setting, counts, and companion resources.
- **`1.67` → `1.68` (`CAPABILITY-BREADTH-EXPANSION.7i.3`).** Adds the
  `keep_gate_signal` setting and emitted synthesis attribute counts.
- **`1.66` → `1.67` (`CAPABILITY-BREADTH-EXPANSION.7i.2`).** Adds the
  `module_compilation_directives` setting and emitted block counts.
- **`1.65` → `1.66` (`CAPABILITY-BREADTH-EXPANSION.7i.1`).** Adds the
  `output_assignment_macros` setting and retained macro invocation counts.
- **`1.64` → `1.65` (`CAPABILITY-BREADTH-EXPANSION.7h.2`).** Adds the
  `bit_query_prob` setting and retained bit-query gate counts.
- **`1.63` → `1.64` (`CAPABILITY-BREADTH-EXPANSION.7h.1`).** Adds the
  `output_bits_width` setting and retained width query counts.
- **`1.62` → `1.63` (`CAPABILITY-BREADTH-EXPANSION.7g.6`).** Adds the
  `packed_union_output_drives` setting and actual packed union counts.
- **`1.61` → `1.62` (`CAPABILITY-BREADTH-EXPANSION.7g.5`).** Adds the
  `direct_packed_array_ports` setting and actual declaration counts.
- **`1.60` → `1.61` (`CAPABILITY-BREADTH-EXPANSION.7g.4`).** Adds the
  `integer_output_type` setting and counts keyed by native type.
- **`1.59` → `1.60` (`CAPABILITY-BREADTH-EXPANSION.7g.3`).** Adds the
  `two_state_outputs` setting and actual output declaration counts.
- **`1.58` → `1.59` (`CAPABILITY-BREADTH-EXPANSION.7g.2`).** Adds the
  `enum_case_outputs` option, retained case result enum counts and the
  optional `result_declared_as_enum` field of `node_drivers`.
- **`1.57` → `1.58` (`CAPABILITY-BREADTH-EXPANSION.7g.1`).** Adds the
  `fsm_state_enum` option, retained enum declaration counts and the
  `state_declared_as_enum` field of FSM provenance.
- **`1.56` → `1.57` (`CAPABILITY-BREADTH-EXPANSION.7f.1`).** Adds the
  `extended_logic_prob` setting and retained extended logic count.
- **`1.55` → `1.56` (`CAPABILITY-BREADTH-EXPANSION.7e.12.3`).** Adds
  implicit named, wildcard and positional connection counts, including open slots.
- **`1.54` → `1.55` (`CAPABILITY-BREADTH-EXPANSION.7e.12.2`).** Adds
  non-ANSI header and direct override counts from design-aware module metrics.
- **`1.53` → `1.54` (`CAPABILITY-BREADTH-EXPANSION.7e.12.1`).** Adds
  emitted output generate, inline genvar and bare construct counts.
- **`1.52` → `1.53` (`CAPABILITY-BREADTH-EXPANSION.7e.11.1`).** Adds the
  optional `defparam_overrides` config setting and actual statement counts.
- **`1.51` → `1.52` (`CAPABILITY-BREADTH-EXPANSION.7e.10.1`).** Adds the
  optional `no_port_module` config setting, emitted header and instance counts,
  and the `no_port_child` analysis role.
- **`1.50` → `1.51` (`CAPABILITY-BREADTH-EXPANSION.7e.9.1`).** Adds
  the optional `gate_primitives` setting and counts of emitted primitive
  declarations and elaborated scalar lanes at module and design level.
- **`1.49` → `1.50` (`CAPABILITY-BREADTH-EXPANSION.7e.8.2`).** Adds
  the optional `group_design_modules` setting and `artifact.grouped_sv_path`
  for a hierarchical DUT packaged as a complete file. MCP generate reports
  the same relative path alongside the existing SystemVerilog resource.
- **`1.48` → `1.49` (`CAPABILITY-BREADTH-EXPANSION.7e.7.1`).** Adds
  the optional `instance_arrays` setting and emitted array and element
  counts at module and design level. Per-module entries include the
  `instance_array_elements` name map where elements are grouped.
- **`1.47` → `1.48` (`CAPABILITY-BREADTH-EXPANSION.7e.6.3`).** Adds
  `positional` to `instance_connection_style`. The DUT emits actual
  expressions in child port order and keeps empty slots for open outputs.
- **`1.46` → `1.47` (`CAPABILITY-BREADTH-EXPANSION.7e.6.2`).** Adds
  `wildcard` to `instance_connection_style`. A single `.*` supplies the
  matching named bindings, and all other associations remain explicit.
- **`1.45` → `1.46` (`CAPABILITY-BREADTH-EXPANSION.7e.6.1`).** Optional
  `instance_connection_style` selects named or implicit named associations
  in DUT instances. Omission selects explicit named associations.
- **`1.44` → `1.45` (`CAPABILITY-BREADTH-EXPANSION.7e.5`).** Optional
  `non_ansi_ports` in the effective config puts DUT port names in the module
  header and moves their declarations into the body. Omission selects ANSI.
- **`1.43` → `1.44` (`CAPABILITY-BREADTH-EXPANSION.7e.4.2`).** Optional
  `positional_param_overrides` in the effective config selects positional
  spelling for the child width override. Omission selects named spelling.
- **`1.42` → `1.43` (`CAPABILITY-BREADTH-EXPANSION.7e.3`).** Optional
  `bare_generate` in the effective config selects implicit generate regions
  around selected DUT constructs. Omission selects explicit region delimiters.
- **`1.41` → `1.42` (`CAPABILITY-BREADTH-EXPANSION.7e.2`).** Optional
  `inline_genvar` in the effective config declares each generate loop
  iterator in its `for` header. Omission selects separate declarations.
- **`1.40` → `1.41` (`CAPABILITY-BREADTH-EXPANSION.7e.1`).** Optional
  `output_generate_form` in the effective config selects generate-if or
  generate-case output assignments. Configs that omit it use direct assignments.
- **`1.39` → `1.40` (`CAPABILITY-BREADTH-EXPANSION.7d.7.1`).** Adds
  retained asynchronous-read, byte-write and true dual-port memory counts
  to module and design metrics. Older documents default each absent count
  to zero.
- **`1.38` → `1.39` (`CAPABILITY-BREADTH-EXPANSION.7d.6`).** An optional
  `memory_form` config field selects the memory template. Generated memories
  can report `async_read`, `byte_write` and `true_dual_port` provenance.
  The byte-masked form includes `byte_enable_support`, and the true dual-port
  form includes `port_b`. Configs that omit the form use the legacy selection.
- **`1.37` → `1.38` (`CAPABILITY-BREADTH-EXPANSION.7c.5.1`).** Adds
  `num_guarded_arithmetic_gates` to module and design metrics. It sums the
  retained `guarded_div`, `guarded_rem`, `square` and `cube` gates. A design
  counts each emitted module definition once. Older documents default the
  absent field to zero.
- **`1.36` → `1.37` (`CAPABILITY-BREADTH-EXPANSION.7b.5.1`).** Adds
  `num_signed_gates` to module and design metrics. Each emitted module
  definition contributes its retained signed gates once. `gates_by_kind`
  names the operations, and arithmetic shifts contribute to the existing
  shift-amount counters. Older documents default the absent count to zero.
- **`1.35` → `1.36` (`CAPABILITY-BREADTH-EXPANSION.7a.6.4`).** Adds
  `num_enabled_flops` to module and design metrics. It counts retained
  flops with an explicit one-bit capture condition. Each emitted module
  definition contributes its count once. Older documents default the absent
  field to zero. Enabled flop provenance includes the optional `enable_node`.
- **`1.34` → `1.35` (`CAPABILITY-BREADTH-EXPANSION.7a.5.5`).** Adds
  `num_resetless_flops` to module and design metrics. It counts retained
  flops with `ResetKind::None`. A design counts each emitted module
  definition once. Older documents default the absent field to zero.
- **`1.33` → `1.34` (`CAPABILITY-BREADTH-EXPANSION.7a.4.5`).** Adds
  `num_falling_edge_flops` to module and design metrics. It counts retained
  flops whose declared clock samples on its falling edge, regardless of
  reset kind. A design counts each emitted module definition once. An
  older document with the field absent deserializes as zero.
- **`1.32` → `1.33` (`CAPABILITY-BREADTH-EXPANSION.7a.3.4`).** Adds
  `num_active_high_async_reset_flops` to module and design metrics. It counts
  retained asynchronous flops whose declared reset asserts high. Each emitted
  module definition contributes once to the design count. An older document
  with the field absent deserializes as zero.
- **`1.31` → `1.32` (`CAPABILITY-BREADTH-EXPANSION.7a.2`).** Adds
  `num_sync_reset_flops` to module and design metrics. It counts retained
  synchronous-reset flops in the module or across the emitted module
  definitions in a design. A missing field in an older metrics document
  deserializes as zero.
- **`1.30` → `1.31` (`UNUSED-BITS-OF-SIGNAL.4a2`).** Additive MINOR bump:
  surfaced three new `Metrics` fields — `num_statically_folded_case_mux_blocks`,
  `num_statically_folded_casez_mux_blocks` and
  `num_statically_folded_for_fold_blocks`, the per-op count of structured gates the
  emitter **resolves at emit time** into a plain `assign` instead of a procedural
  block (decision
  [`0122`](decisions/0122-a-dropped-arm-is-not-built-the-fold-condition-is-decidable-before-the-arms.md)
  §(g)). All three are `#[serde(default)]` `u32`, so a `1.30` consumer that omits
  them still deserialises, and adding them changes no emitted RTL — they are a
  structural read of the finished IR, and `tests/snapshots.rs` is untouched.
  **Why three keys rather than one:** the built counters they pair with are already
  split per op, and a single total could not say *which* construction is being
  resolved away — the same argument the `1.29 → 1.30` entry makes one paragraph
  below, on a different pair.
  **Why they are not a correction of the built counters:** those count blocks
  *built* and are correct for that; these count what the emitter does with them
  afterwards. The two answer different questions and both are published.
  **The condition is shared, not restated.** `emit::sv::resolve_static_structured_gate`
  is the single implementation of the emitter's fold condition and both the renderer
  and the counter read it; an in-crate proof
  (`static_fold_counter_agrees_with_the_emitted_text`) additionally holds the count
  against the characters `to_sv` produced, gate for gate, over 3 motifs × 3
  strategies × 8 seeds. MINOR is an integer, so this is `1.30 → 1.31`
  (thirty-one), not a decimal.
- **`1.29` → `1.30` (`STRUCTURED-EMISSION-EXPANSION-2.1b.2`).** Additive MINOR bump:
  surfaced one new `Metrics` field — `num_emitted_nested_generate_loops`, the count of
  `{K{x}}` replication gates the emitter renders as a **two-level (nested)**
  `generate for` loop (the tenth structured-emission surface; decision
  [`0105`](decisions/0105-a-re-rendering-is-recognised-by-what-it-emits-not-by-the-shape-it-was-pinned-to.md)).
  `#[serde(default)]` `usize`, `0` under the default knobs
  (`nested_generate_loop_emit_prob` defaults to `0.0`), so a `1.29` consumer that omits
  it still deserialises and the default `.sv` artifact is byte-identical.
  **Why it is a separate key rather than a widening of `num_emitted_generate_loops`:**
  the two surfaces share one candidate pool — a nested candidate is a single-level
  candidate whose replication count factors as `A*B`, `A, B >= 2` — and are kept
  disjoint only by the pass ordering, so one count could not say *which* surface fired.
  Nor can the emitted text: a nested block contains the same `generate` keyword the
  single-level block is recognised by, which is why the repo-owned
  `tool_matrix --nested-generate-loop-gate` reads its `saw_nested_generate_loop_emit`
  fact off this metric instead of off the SV text. MINOR is an integer, so this is
  `1.29 → 1.30` (thirty), not a decimal.
- **`1.27` → `1.28` (`CAPABILITY-BREADTH-EXPANSION.4b.2a`).** Additive MINOR bump:
  surfaced two new `Metrics` fields — `num_emitted_unique_cases` and
  `num_emitted_priority_cases`, the counts of emitted `case` / `casez` statements carrying
  the IEEE 1800-2017 §12.5.3 **`unique`** / **`priority`** qualifier (decision `0044`, the
  lane's first **case-qualifier** construct). Two keys rather than one because the two are
  different assertions — `unique` claims FULL **and** PARALLEL, `priority` claims FULL only —
  with different downstream tool plans, so a combined count could not answer the question
  either the gate or an agent actually asks. SCHEMA-DERIVED (the two halves of
  `Module::case_qualifiers`, an emitter-surface annotation — the `1.7 → 1.8`
  `num_emitted_combinational_functions` additive-growth precedent), and **exact**: the
  annotation pass excludes constant-selector gates (statically collapsed to a continuous
  `assign`) and gates already projected to an `if`/`else if` chain by the eighth/ninth
  surfaces (no `case` keyword to prefix), so every counted gate emits exactly one qualified
  statement. Because the pass rolls `unique` first and skips the `priority` roll on a hit,
  each metric equals its knob's `knob_roll_fires` entry exactly, and the two sum to
  `case_qualifiers.len()`. Both read `0` for every default-off module (`unique_case_prob ==
  priority_case_prob == 0.0`). Backward compatible — a `1.27` consumer ignores the two new
  integer keys; no field was removed/renamed/retyped; the default-`dut` **artifact** (`.sv`)
  stays byte-identical and determinism is preserved. Note this is the first metric bump for a
  construct that **decorates** a rendering instead of replacing one: unlike the nine
  `num_emitted_*` projection counts, a non-zero value here does not mean a gate rendered
  differently — it means a gate rendered identically plus a keyword. MINOR is an integer, so
  this is `1.27 → 1.28` (twenty-eight), not a decimal.
- **`1.26` → `1.27` (`SEMANTIC-INTROSPECTION-EXPANSION.15b.2`).** Additive MINOR bump:
  added the **fourteenth** derived `analyze` query kind `reach_path` — the **forward-transitive
  witness**: for a start node addressed `"node:<id>"`, one representative longest combinational
  fan-OUT path (the ordered interior-`Gate` chain to a boundary sink — an output port / `"flop:<id>"`,
  the `output_support`/`longest_path` target namespace), carried by a fourteenth
  `DerivedAnalysis.reach_path: Vec<ReachPath>` parallel vec (reusing the `longest_path` `PathStep`
  type). It is the **forward complement to `longest_path`** (the backward fan-in witness) and the
  **path-witness for `node_reach`** (the forward fan-out *set*): `node_reach` reports *which* sinks a
  node reaches, `reach_path` the longest gate-chain *to* one of them, exactly as `longest_path`
  realizes `output_support`'s scalar `cone_depth`. Provable consistency
  `reach_path(n).sink.is_some() == (node_reach(n).fanout_targets > 0)`, the chosen `sink ∈
  node_reach(n)`'s sink set, `depth == path.len()`; structural gate-depth, **not** timing; the
  register boundary is automatic (a flop is not a `Gate`). SCHEMA-DERIVED (a greedy forward descent
  over a sink-aware gate-height memo — not new computed truth). Backward compatible: the `reach_path`
  key is `skip_serializing_if`-omitted on every other query document, so the thirteen prior `analyze`
  documents and the default-`dut` **artifact** (`.sv`) stay byte-identical; a `1.26` consumer ignores
  the new query kind. MINOR is an integer, so this is `1.26 → 1.27` (twenty-seven), not a decimal.
- **`1.25` → `1.26` (`SEMANTIC-INTROSPECTION-EXPANSION.14b.2`).** Additive MINOR bump:
  added the **thirteenth** derived `analyze` query kind `node_reach` — the **transitive
  combinational fan-OUT** of a node addressed `"node:<id>"`: the boundary sinks it reaches
  (`reaches_outputs` output ports + `reaches_flops` flop `D` cones + `fanout_targets`), with the
  node-family header (`node` / `kind` / `op` / `width`, mirroring `NodeReaders`), carried by a
  thirteenth `DerivedAnalysis.node_reach: Vec<NodeReach>` parallel vec
  (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The ninth query beyond decision
  `0011`'s four named kinds — the **transitive complement to `node_readers`**, completing the
  node-addressed driver/reader × 1-hop/transitive matrix (`node_drivers` backward 1-hop,
  `node_readers` forward 1-hop, `longest_path` backward transitive, `node_reach` the
  forward-transitive corner), and the **node-addressed generalization of `input_reach`** (which is
  seeded only at cone-leaf sources) — with the provable consistency
  `node_reach("node:<PrimaryInput-of-i>") == input_reach(i)`. The register boundary is **automatic**
  (a flop is not a `Gate` ⇒ no reader edge ⇒ the forward walk records the flop `D` sink and never
  crosses into the next stage's `Q`); the sinks are output ports + flop `D` cones only (symmetric
  with `input_reach`). SCHEMA-DERIVED (a pure forward-closure walk over the reader index — the
  transpose of operands — not new computed truth). Backward compatible: the `node_reach` key is
  `skip_serializing_if`-omitted on every other `analyze` document, so the twelve prior query
  documents and the default-`dut` **artifact** (`.sv`) stay byte-identical; a `1.25` consumer
  ignores the new query kind. MINOR is an integer, so this is `1.25 → 1.26` (twenty-six), not a
  decimal.
- **`1.24` → `1.25` (`SEMANTIC-INTROSPECTION-EXPANSION.13b.2`).** Additive MINOR bump:
  added the **twelfth** derived `analyze` query kind `longest_path` — one representative
  **longest combinational fan-in path** of a target (an output port / `"flop:<id>"`, the
  `output_support` namespace): the ordered chain of interior gates (each a `PathStep { node, op,
  width }`) realizing the `output_support` cone's scalar `cone_depth`, terminating at a boundary
  leaf (a `NodeRef`), carried by a twelfth
  `DerivedAnalysis.longest_path: Vec<LongestPath>` parallel vec
  (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The eighth query beyond decision
  `0011`'s four named kinds — the **witness for `output_support`'s scalar `cone_depth`** (provably
  `longest_path(t).depth == output_support(t).cone_depth`) and the **transitive complement to
  `node_drivers`** (the full longest chain vs one hop). It is **structural gate-depth, NOT a timing
  critical path** (ANVIL has no delay model). SCHEMA-DERIVED (a pure two-pass walk of the existing
  node graph — a `node_depth` memo = the recurrence `visit` returns, then a greedy max-child-depth
  descent with ties broken by smallest operand node id ⇒ a unique byte-stable path; not new
  computed truth). Backward compatible: the `longest_path` key is `skip_serializing_if`-omitted on
  every other `analyze` document, so the eleven prior query documents and the default-`dut`
  **artifact** (`.sv`) stay byte-identical; a `1.24` consumer ignores the new query kind. MINOR is
  an integer, so this is `1.24 → 1.25` (twenty-five), not a decimal.
- **`1.23` → `1.24` (`SEMANTIC-INTROSPECTION-EXPANSION.12b.2`).** Additive MINOR bump:
  added the **eleventh** derived `analyze` query kind `instance_input_bindings` — the
  **parent-side dual of `instance_provenance`**: for each child instance in a design's top, its
  `module` / `role` + the **parent node** (a `NodeRef`) driving each of the child's **input**
  ports (read from the instance's `inputs` binding table), carried by an eleventh
  `DerivedAnalysis.instance_input_bindings: Vec<InstanceInputBindings>` parallel vec
  (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The seventh query beyond
  decision `0011`'s four named kinds. `instance_provenance` *descends into the child* for each
  output; `instance_input_bindings` *ascends to the parent* for each input — chaining the two
  traces a parent signal across the module boundary. SCHEMA-DERIVED (a pure read of
  `Instance.inputs`, the parent driver resolved via the same `node_ref_of` helper — not new
  computed truth). Unlike `instance_provenance` (design-only), the single-module variant is
  **non-degenerate** (the parent driver lives in the bare module's graph; only the child port
  *name* degrades to `"port<id>"`). Backward compatible: the `instance_input_bindings` key is
  `skip_serializing_if`-omitted on every other `analyze` document, so the ten prior query
  documents and the default-`dut` **artifact** (`.sv`) stay byte-identical; a `1.23` consumer
  ignores the new query kind. MINOR is an integer, so this is `1.23 → 1.24` (twenty-four), not a
  decimal.
- **`1.22` → `1.23` (`SEMANTIC-INTROSPECTION-EXPANSION.11b.2`).** Additive MINOR bump:
  added the **tenth** derived `analyze` query kind `instance_provenance` — for each child
  instance in a design's top, its `module` / `role` + the support cone of each child output
  port built **inside the child module's own node graph**, carried by a tenth
  `DerivedAnalysis.instance_provenance: Vec<InstanceProvenance>` parallel vec
  (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The sixth query beyond
  decision `0011`'s four named kinds — the **third opaque-leaf boundary-opener** (opens
  `Node::InstanceOutput`, the sibling of `memory_provenance`'s `MemRead` + `fsm_provenance`'s
  `FsmOut`) and the **first and only query that crosses the module boundary**, hence
  **design-only** (a bare `Module` lacks the child-definition table needed to descend); the
  single-module variant is the degenerate no-child-definitions case. SCHEMA-DERIVED (reuses
  `build_cone` with the child as its walked module — not new computed truth). Backward
  compatible: the `instance_provenance` key is `skip_serializing_if`-omitted on every other
  `analyze` document, so the nine prior query documents and the default-`dut` **artifact**
  (`.sv`) stay byte-identical; a `1.22` consumer ignores the new query kind. MINOR is an
  integer, so this is `1.22 → 1.23` (twenty-three), not a decimal.
- **`1.19` → `1.20` (`SEMANTIC-INTROSPECTION-EXPANSION.8b.2`).** Additive MINOR bump:
  added the **seventh** derived `analyze` query kind `fsm_provenance` — per
  generated-encoding FSM its shape (`num_states`/`encoding`/`state_width`/`sel_width`/
  `out_width`/`is_mealy`) plus the support cone of its one generated input, the
  transition-select cone `sel` (`sel_support`), carried by a seventh
  `DerivedAnalysis.fsm_provenance: Vec<FsmProvenance>` parallel vec
  (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The third query beyond
  decision `0011`'s four named kinds, and the second to **open a documented opaque-leaf
  boundary** — the `FsmOut` sibling of the `1.19` `MemRead` one (it reports what drives
  the FSM's `sel` input without recursing through its registered state, and without
  surfacing the transition/output table values). SCHEMA-DERIVED (a reuse of the
  `output_support` cone machinery over the FSM's `sel` cone — not new computed truth).
  Backward compatible: the `fsm_provenance` key is `skip_serializing_if`-omitted on every
  other `analyze` document, so the six prior query documents and the default-`dut`
  **artifact** (`.sv`) stay byte-identical; a `1.19` consumer ignores the new query kind.
  MINOR is an integer, so this is `1.19 → 1.20` (twenty), not a decimal.
- **`1.18` → `1.19` (`SEMANTIC-INTROSPECTION-EXPANSION.7b.2`).** Additive MINOR bump:
  added the **sixth** derived `analyze` query kind `memory_provenance` — per inferrable
  memory its shape (`addr_width`/`data_width`/`kind`/`single_port`) plus the support cone
  of each of its four driving ports (`read_addr_support`/`write_addr_support`/
  `write_data_support`/`write_enable_support`), carried by a sixth
  `DerivedAnalysis.memory_provenance: Vec<MemoryProvenance>` parallel vec
  (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The second query beyond
  decision `0011`'s four named kinds, and the first to **open the documented
  opaque-`MemRead`-leaf boundary** (it reports what drives a memory's input ports without
  recursing through its stored contents). SCHEMA-DERIVED (a reuse of the `output_support`
  cone machinery per memory port — not new computed truth). Backward compatible: the
  `memory_provenance` key is `skip_serializing_if`-omitted on every other `analyze`
  document, so the five prior query documents and the default-`dut` **artifact** (`.sv`)
  stay byte-identical; a `1.18` consumer ignores the new query kind. MINOR is an integer,
  so this is `1.18 → 1.19` (nineteen), not a decimal.
- **`1.17` → `1.18` (`SEMANTIC-INTROSPECTION-EXPANSION.6b.2`).** Additive MINOR bump:
  added the **fifth** derived `analyze` query kind `flop_dependencies` — the
  register-to-register dependency graph (per flop its direct register predecessors
  `depends_on_flops`, successors `driven_flops`, and a `self_dependent` self-feedback
  flag), carried by a fifth `DerivedAnalysis.flop_dependencies: Vec<FlopDependencies>`
  parallel vec (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). The first
  query beyond decision `0011`'s four named kinds (the lane's open-ended-breadth clause).
  SCHEMA-DERIVED (a reuse of the `output_support`/`input_reach` cone machinery — each
  flop's D-cone `support_flops` are its predecessors, the transpose gives successors — not
  new computed truth). Backward compatible: the `flop_dependencies` key is
  `skip_serializing_if`-omitted on every other `analyze` document, so the four prior query
  documents and the default-`dut` **artifact** (`.sv`) stay byte-identical; a `1.17`
  consumer ignores the new query kind. MINOR is an integer, so this is `1.17 → 1.18`
  (eighteen), not a decimal.
- **`1.16` → `1.17` (`STRUCTURED-EMISSION-EXPANSION.19b.2a`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_casez_mux_if_chains` field — the count of
  dynamic-selector `CasezMux` gates the emitter projects as a procedural `always_comb`
  `if`/`else if` **masked** priority chain (`(sel & care_mask) == value_masked`; decision
  `0029`, the lane's ninth structured surface; the wildcard generalization of the `1.16`
  `num_emitted_case_mux_if_chains` bare-equality `CaseMux` chain). SCHEMA-DERIVED (a count of
  `Module::casez_mux_if_gates`, an emitter-surface annotation — the `1.7 → 1.8`
  `num_emitted_combinational_functions` additive-growth precedent), `0` for every default-off
  module (`casez_mux_if_emit_prob == 0.0`). Backward compatible — a `1.16` consumer ignores
  the new integer key; no field was removed/renamed/retyped; the default-`dut` **artifact**
  (`.sv`) stays byte-identical and determinism is preserved. MINOR is an integer, so this is
  `1.16 → 1.17` (seventeen), not a decimal. Decision `0140` later changed the
  emitted conditions to ordinal comparisons after native `casez` decoding.
  The metric retains the same meaning and field name.
- **`1.15` → `1.16` (`STRUCTURED-EMISSION-EXPANSION.17b.2a`).** Additive MINOR bump:
  surfaced the new `Metrics::num_emitted_case_mux_if_chains` field — the count of
  dynamic-selector `CaseMux` gates the emitter projects as a procedural `always_comb`
  `if`/`else if` **priority chain** (decision `0028`, the lane's eighth structured
  surface; the N-way generalization of the `1.15` `num_emitted_mux_if_blocks` 2:1 `Mux`
  → `if`/`else`). SCHEMA-DERIVED (a count of `Module::case_mux_if_gates`, an
  emitter-surface annotation — the `1.7 → 1.8` `num_emitted_combinational_functions`
  additive-growth precedent), `0` for every default-off module (`case_mux_if_emit_prob
  == 0.0`). Backward compatible — a `1.15` consumer ignores the new integer key; no
  field was removed/renamed/retyped; the default-`dut` **artifact** (`.sv`) stays
  byte-identical and determinism is preserved. MINOR is an integer, so this is
  `1.15 → 1.16` (sixteen), not a decimal.

---

## 8. Non-goals (restating the lane guardrails for this surface)

- **No new computed truth** (§2). The schema re-projects existing facts only.
- **No inferred whole-module "intended behavior."** ANVIL has none by
  doctrine; the schema exposes structure / provenance / coverage /
  resolved-facts, never claimed functional intent (`0004` "honest scope").
- **No stateful session fields** (`run_until`, signal-over-time, waveform
  handles): ANVIL is a pure `(seed, knobs) → artifact` function (`0004`
  non-goals).
- **No bulk `.sv`/manifest inlined by default**: those are resources (§6.6).
- **No effect on the default build**: a conforming emitter is additive and
  keeps `--artifact dut` byte-identical (verified at `.3` via snapshots).

---

## 9. Deferred to implementation leaves

These are intentionally out of scope for `.2` (they are transport / surface
shape, not the data contract) and are tracked in the
[`AGENT-INTROSPECTION-MCP`](tasks/AGENT-INTROSPECTION-MCP.md) Open Questions:

- The exact CLI shape of the `.3` emission surface (`anvil introspect …`) and
  whether it shares the `--artifact` selector.
- The MCP transport (stdio first) and crate layout (separate `anvil-mcp`
  target) — `.4`.
- The `run_id` hash function and the content-addressed cache layout — `.4`.
- Whether `validate` ships in the first MCP cut or stays CLI-only — `.5`.

## 10. Acceptance self-check (`.2`)

- ✅ Stable, versioned schema specified, **derived strictly** from existing
  `metrics` / `manifest` / `config` / coverage (§2, §6).
- ✅ Every envelope field listed with its type (§4); every embedded section
  mapped to its source struct / file / producer / serde guarantee (§6).
- ✅ Confirms **zero new computed truth** (invariant SCHEMA-DERIVED, §2).
- ✅ Versioning policy stated (§7), with `schema_version = "1.75"`.
- ✅ Docs-only; no code; DUT byte-identical contract untouched.
