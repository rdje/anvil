---
id: semantic-introspection-node-readers
title: ANVIL's analyze tool answers node_readers — per-node immediate (1-hop) reader adjacency, the exact transpose of node_drivers (schema 1.22)
answers:
  - "what immediately reads an ANVIL IR node"
  - "what is the node_readers query"
  - "what nodes consume an ANVIL IR node"
  - "how do I walk the ANVIL gate graph fan-out one hop at a time over MCP"
  - "what is a NodeReaders"
  - "how is node_readers different from node_drivers"
  - "is node_readers the transpose of node_drivers"
  - "which introspection schema version adds node_readers"
  - "how is an IR node's fan-out addressed in the analyze tool"
  - "does node_readers keep the other analyze queries byte-identical"
  - "the ninth analyze derived query kind"
  - "how do I walk the ANVIL construction DAG in either direction"
date: 2026-06-24
status: current
tags: [introspection, mcp, analyze, node, gate, reader, fan-out, adjacency, transpose, derived-relation, schema, structure-first]
evidence: src/introspect/analyze.rs (QUERY_NODE_READERS, NodeReaders, DerivedAnalysis.node_readers, module_node_readers/design_node_readers, node_readers_with, the transpose proof node_readers_is_the_exact_transpose_of_node_drivers); src/mcp/mod.rs (run_analyze node_readers dispatch + analyze_schema enum + the 2 mcp proofs); src/introspect/mod.rs (SCHEMA_VERSION = 1.22); docs/AGENT_INTROSPECTION_SCHEMA.md (section 6.7 + the 1.21 -> 1.22 changelog); book/src/agent-mcp.md; docs/tasks/SEMANTIC-INTROSPECTION-EXPANSION.md
reverify: cargo test --release --lib introspect::analyze::tests::node_readers && cargo test --release --lib introspect::analyze::tests::async_memory_address_is_part_of_combinational_analysis
---

# `SEMANTIC-INTROSPECTION-EXPANSION.10` — the `node_readers` derived query

`node_readers` is the **ninth** derived-relation query of the MCP `analyze`
tool (introspection schema **`1.22`**), beside `output_support`
([[semantic-introspection-analyze-tool]]), `input_reach`
([[semantic-introspection-input-reach]]), `flop_reset_provenance`
([[semantic-introspection-flop-reset-provenance]]), `module_reachability`
([[semantic-introspection-module-reachability]]), `flop_dependencies`
([[semantic-introspection-flop-dependencies]]), `memory_provenance`
([[semantic-introspection-memory-provenance]]), `fsm_provenance`
([[semantic-introspection-fsm-provenance]]), and `node_drivers`
([[semantic-introspection-node-drivers]]). It is the **fifth query beyond
decision `0011`'s four named kinds**, added under the lane's open-ended-breadth
clause. It answers *which nodes immediately read this node?* — a relation over
the IR by pure projection, never behaviour (the `0004` no-shadow-simulator /
structure-first ceiling).

It is the **exact transpose of `node_drivers`**. Where `node_drivers` reports a
node's fan-**in** (its direct operands), `node_readers` reports its fan-**out**
(the nodes that list it as a direct operand). It is the node-level analog of
`input_reach` ↔ `output_support`: one walks operand edges forward, the other
inverts the same edge set. With both queries an agent can walk the construction
DAG in **either direction** one hop at a time, with the provable duality
`B ∈ node_drivers(A).drivers` ⇔ `A ∈ node_readers(B).readers` — so the two
cannot drift.

- **Query / tool:** `analyze {query: "node_readers", target?}` (DUT lane only).
  `target` is `"node:<id>"` (the same address vocabulary `node_drivers`
  introduced); omit ⇒ the **whole node-level fan-out adjacency** (every node,
  ascending id). Cached + served as
  `anvil://artifact/<run_id>/analysis/node_readers`.
- **Result — a `NodeReaders` per node:** `node` (id = its index in `Module.nodes`),
  `kind` / `op` / `width` describing the **subject** node (mirroring `NodeDrivers`
  field-for-field; `op` omitted for a leaf), and `readers` — the nodes that read it,
  each a `NodeRef` (the same struct `node_drivers` uses), in **ascending node-id
  order** (sorted + deduplicated). A gate reader has kind `"gate"` and name
  `"node:<id>"`. A continuous memory read also consumes its address as an
  operand and can appear as a `"mem_read"` reader with a `"mem:<id>"` handle.
- **Derivation — one pass transposing the operand relation:** `node_readers_with`
  uses `combinational_reader_index`, which iterates `Module.nodes` once. For
  each node `r` and each combinational operand `o`, the index records `r` in
  `readers[o]`. `node_readers_with` resolves those entries through `node_ref_of`.
  The `BTreeSet` sorts and deduplicates entries, including the two references
  to `x` in `x & x`. The design variant reads the top module's graph.
- **Boundary:** the result covers node-to-node operand edges. A node with no
  operand readers has `readers: []`. Use `node_reach` to find the output ports
  and flop update inputs that a node reaches.
- **Schema shape (`1.21 → 1.22`, additive MINOR):** `DerivedAnalysis` gains a **ninth**
  parallel vec `node_readers: Vec<NodeReaders>` with
  `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. A `node_readers`
  response with rows carries this array alongside `results: []`. Other queries
  omit the empty `node_readers` array. The envelope carries the current schema version.
- **Sorted, not operand order:** `readers` are sorted + deduplicated (a node's readers
  are a *set*), the opposite of `node_drivers`' operand-order `drivers` (an operand
  *list*).
- **Errors / contract:** an unknown `query`, or an unknown / out-of-range
  `"node:<id>"` (`id >= nodes.len()`), ⇒ JSON-RPC `-32602`. A known node with no
  readers returns one entry with `readers: []`. SCHEMA-DERIVED /
  default-off: a pure post-hoc projection — the default `anvil` build and
  `--artifact dut` stay byte-identical.

## Amendment of December 7, 2026

Earlier wording described gate operands only. Export the complete configuration
with `anvil --dump-config --seed 7 --memory-prob 1 --memory-form async-read`, then
call `analyze` with that configuration, `query: "node_readers"` and `target: "node:3"`.
The address reports node 4 as a reader of kind `mem_read`. Query `node_drivers`
for `node:4` to see the same edge from the other direction. The verification
command now exercises the reader query and continuous-memory regression tests.

See [[semantic-introspection-node-drivers]], [[semantic-introspection-instance-provenance]],
[[semantic-introspection-analyze-tool]],
[[semantic-introspection-fsm-provenance]],
[[semantic-introspection-memory-provenance]],
[[semantic-introspection-flop-dependencies]],
[[semantic-introspection-input-reach]],
[[semantic-introspection-flop-reset-provenance]],
[[semantic-introspection-module-reachability]],
[[semantic-introspection-node-reach]] (its transitive forward complement),
[[semantic-introspection-derived-query-surface]], and [[agent-introspection-schema]].
