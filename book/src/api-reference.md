# API Reference: Overview & Protocol

This is the **formal reference** for ANVIL's agent/automation API. The
[previous chapter](agent-mcp.md) is the narrative tutorial — *why* the API
exists and how to drive the bug-hunting loop. These reference pages are the
precise contract: every method, every parameter, every result, every error.

The API is **designed for machine consumers** (AI agents, CI scripts), so this
reference is written to be machine-precise: parameters are given as JSON Schema,
results as concrete shapes, and every tool carries a worked request → response
example. It is **accurate to the code** — the tool schemas here are the schemas
`tools/list` returns (source of truth: `src/mcp/mod.rs`).

Everything documented here is **opt-in and default-off**. The plain `anvil`
build and the byte-for-byte `--artifact dut` contract are unaffected.

## The two entry points

| Surface | Transport | Use it for |
| --- | --- | --- |
| `anvil --introspect` | one-shot CLI (stdout) | construction-truth for one `(seed, knobs)` from a script — see [Introspection & Analysis Schemas](api-introspection.md). |
| `anvil-mcp` | JSON-RPC 2.0 (stdio / HTTP) | an agent driving tools, resources, and prompts — the rest of this reference. |

Artifact introspection reads the same metrics, effective configuration,
coverage and structural IR relations over both entry points. MCP also
exposes the [controlled validation calls](api-tools.md#validate).

From a source checkout, build the release binaries and run
`python3 scripts/mcp_surface_census.py` to see the shipped options beside
the current tool and configuration fields. Each entry has a checked MCP
path or a reason for local operation. Use `--self-test` to check rejection
of an unclassified option, a missing MCP route and a missing matrix gate.
The pinned repository checks run through `scripts/hygiene.sh --with-tests`
and `scripts/book_gate.sh` from the source checkout.

## The reference pages

| Page | Covers |
| --- | --- |
| Overview & Protocol (this page) | the JSON-RPC envelope, transports, lifecycle methods, the error model, content-addressing, versioning |
| [Tools](api-tools.md) | generation, introspection, coverage and validation calls |
| [Resources & Prompts](api-resources-prompts.md) | the `anvil://…` resource URIs and the workflow prompts |
| [Introspection & Analysis Schemas](api-introspection.md) | the `--introspect` document, the `analyze` query result schemas, the wire contract |

## Transports

Stdio and HTTP share the tool, resource and prompt dispatcher.
HTTP also checks access, routing headers and response status.

- **stdio** (default) — newline-delimited JSON-RPC on stdin/stdout. One JSON
  object per line in, one per line out. Local hosts launch the server with
  this transport. [MCP host requirements](agent-mcp.md#mcp-host-requirements)

  <!-- book-test: skip — starts the long-lived anvil-mcp stdio server, not the generator CLI -->
  ```bash
  cargo build --release --bin anvil-mcp
  ./target/release/anvil-mcp        # reads JSON-RPC from stdin, writes to stdout
  ```

- **HTTP** (opt-in, `--http <addr>`) — one JSON-RPC request per HTTP `POST` body.
  `<addr>` is a bare port (binds loopback `127.0.0.1:<port>`, the safe default)
  or a full `IP:PORT`.

  <!-- book-test: skip — starts the long-lived anvil-mcp HTTP server, not the generator CLI -->
  ```bash
  ./target/release/anvil-mcp --http 8765         # binds 127.0.0.1:8765
  ```

  <!-- book-test: skip — POSTs to a running anvil-mcp HTTP server over the network -->
  ```bash
  curl -s -X POST http://127.0.0.1:8765/ \
    -H 'Content-Type: application/json' \
    -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
  ```

Current clients POST to `/mcp` and send the two accepted media types,
`MCP-Protocol-Version`, and `Mcp-Method`. Tool calls, resource reads and
prompt requests also send `Mcp-Name` with the tool name, resource URI or
prompt name. These header values must match the request. The server
returns `400` for header mismatches and invalid request metadata, `404`
for missing methods, `406` when the required media types are absent,
and `202` for an accepted modern notification.
[Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http)

<!-- book-test: skip — POSTs to a running anvil-mcp HTTP server over the network -->
```bash
curl -s -X POST http://127.0.0.1:8765/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -H 'MCP-Protocol-Version: 2026-07-28' \
  -H 'Mcp-Method: tools/list' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}'
```

> **Security.** The *controlled* tools (`validate` / `minimize` / `hunt` /
> `divergence`) run real downstream tools, so HTTP **binds loopback by default**, and
> a non-loopback address is refused at startup unless `ANVIL_MCP_TOKEN` is set. A
> request answers `403` for an `Origin` or loopback `Host` that is not this machine,
> `415` without `Content-Type: application/json`, `401` without a set token, and `431`
> over 64 KiB of headers. Over HTTP, `coverage_gaps` refuses `report_path`. The
> per-call guardrails (fixed allow-list, sandboxed temp dir, RAM guard, audit log)
> apply on both transports. See [Who the HTTP transport will talk
> to](agent-mcp.md#who-the-http-transport-will-talk-to).

HTTP accepts up to four concurrent connections. An additional connection
receives HTTP `503`. Each admitted connection has a 5-second idle read
limit, 30 seconds to send a request and 5 seconds to receive an ordinary
JSON reply once transmission starts. A single application workload can run at a time.
While it runs, other clients can list tools and prompts, read cached
artifacts and call `dump_config`. Reading `anvil://catalog/adapters`
uses the workload slot because it runs live version probes.

A competing tool call returns HTTP `200` with `isError: true` and the
text `server busy. Retry after the active workload completes.` A busy
adapter-catalog read returns application error `1001` with HTTP `503`
on the current protocol and HTTP `200` on the legacy route.

### Generation preview

Use the [generation preview](agent-mcp.md#try-the-generation-preview-locally)
to offer only seeded DUT generation, introspection, and structural analysis
through either transport. Each call requires a seed. HTTP preview listeners
use a loopback address, and each server process caches one artifact.

### Application deadlines

Stdio and HTTP apply these budgets from application dispatch. HTTP request
and reply transfers have the separate limits above.

| Request | Time budget |
| --- | ---: |
| Discovery, catalog and resource reads, prompts, `dump_config` and `matrix_plan` | 30 seconds |
| `generate`, `generate_batch`, `introspect`, `analyze`, `coverage`, `coverage_gaps` | 120 seconds |
| `validate`, `matrix_run`, `minimize`, `hunt`, `divergence` | 600 seconds |

Each downstream program receives the smaller of its configured limit and
the remaining request time. If the request expires, ANVIL stops the active
program using its existing process-tree cleanup. In-process stages stop at
their next checkpoint. The workload slot stays occupied through cleanup.

An expired tool call returns `isError: true` with the text `request deadline
exceeded`. When a metadata or resource request expires, the JSON-RPC error
code is `1002`. Current HTTP returns `504` for that error, and legacy HTTP
returns `200` with the JSON-RPC error body.

### Stdio progress and cancellation

Stdio executes admitted requests in input order, with up to eight messages
waiting for dispatch. A request with an ID that arrives when the queue is
full receives application error `1001`. The reader continues to accept
cancellation notifications while one request runs.

To receive progress for a tool call, include a string or integer
`params._meta.progressToken`. ANVIL sends `notifications/progress` with the
same token and an increasing count of completed stages. When stages finish
close together, the count can skip a number. Ordinary requests without a
progress token write only their response.

For example, request progress on a current-version validation call.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"validate","arguments":{"seed":42,"tools":["verilator"]},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{},"progressToken":"seed-42"}}}
```

To cancel that call, send this notification on the same stdio connection.

```json
{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":24}}
```

ANVIL stops the matching active tool or live adapter read, cleans up and
continues dispatching. A cancelled request produces no terminal response.
Unknown and completed IDs are ignored. Legacy stdio uses the same token
and cancellation fields.
[Current MCP cancellation](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation)
[Legacy MCP cancellation](https://modelcontextprotocol.io/specification/2024-11-05/basic/utilities/cancellation)

### HTTP event streams

On the current revision, an application workload sent to `/mcp` with a
valid progress token receives a `text/event-stream` response. The stream
carries progress for that token and ends after the final JSON-RPC response.
Each event has a five-second write limit. Idle streams send comment lines
that clients can ignore. Calls without a progress token use an ordinary
JSON reply, as do legacy HTTP calls.

<!-- book-test: skip — POSTs to a running anvil-mcp HTTP server over the network -->
```bash
curl -sN -X POST http://127.0.0.1:8765/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -H 'MCP-Protocol-Version: 2026-07-28' \
  -H 'Mcp-Method: tools/call' \
  -H 'Mcp-Name: generate' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"generate","arguments":{"seed":42},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{},"progressToken":"seed-42"}}}'
```

Close the response stream to cancel that request. ANVIL checks for closure
while the operation is quiet, stops its active downstream program, and
keeps the workload slot until cleanup finishes. Other clients can list tools
and read available resources while the stream is active.
[MCP Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http)

## The JSON-RPC envelope

Every request and response is a JSON-RPC 2.0 object.

**Request:**

```json
{ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
  "params": { "name": "generate", "arguments": { "seed": 42 } } }
```

**Success response:**

```json
{ "jsonrpc": "2.0", "id": 1, "result": { "...": "method-specific" } }
```

**Protocol-error response:**

```json
{ "jsonrpc": "2.0", "id": 1, "error": { "code": -32602, "message": "…" } }
```

A request with no `id` (a *notification*) is accepted but produces no response.

## Lifecycle methods

| Method | Params | Result |
| --- | --- | --- |
| `initialize` | legacy client info | `protocolVersion`, `capabilities`, `serverInfo`, `instructions` |
| `ping` | legacy only | `{}` |
| `server/discover` | current request metadata | `supportedVersions`, `capabilities`, `instructions`, and result metadata |
| `tools/list` | — | `{ "tools": [ { name, title, description, inputSchema, outputSchema, annotations } … ] }` |
| `tools/call` | `{ name, arguments }` | a **tool result** (see [the error model](#the-error-model)) |
| `resources/list` | — | `{ "resources": [ { uri, name, mimeType } … ] }` |
| `resources/templates/list` | — | `{ "resourceTemplates": [ { uriTemplate, name, description, mimeType } … ] }` with cache fields on the current revision |
| `resources/read` | `{ uri }` | `{ "contents": [ { uri, mimeType, text } ] }` |
| `prompts/list` | — | `{ "prompts": [ { name, description, arguments } … ] }` |
| `prompts/get` | `{ name, arguments }` | `{ description, messages }` |

Legacy clients use `initialize`. It reports the protocol version and the
three capabilities the server implements.

```json
{
  "protocolVersion": "2024-11-05",
  "capabilities": { "tools": {}, "resources": {}, "prompts": {} },
  "serverInfo": { "name": "anvil-mcp", "version": "0.1.0" },
  "instructions": "ANVIL agent-introspection. Pure tools: … Controlled tools: …"
}
```

Current clients declare the version and capabilities in every request.
They can call `server/discover` before listing or invoking tools.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "server/discover",
  "params": {
    "_meta": {
      "io.modelcontextprotocol/protocolVersion": "2026-07-28",
      "io.modelcontextprotocol/clientCapabilities": {}
    }
  }
}
```

Discovery lists `2026-07-28` and `2024-11-05` in `supportedVersions`.
Current results carry `resultType: "complete"` and the server identity in
`_meta`. Discovery, resource reads and listings also carry `ttlMs: 0`
and `cacheScope: "private"`. An unsupported requested version returns
`-32022` with the supported versions. Missing required request metadata
returns `-32602`.
[MCP discovery](https://modelcontextprotocol.io/specification/2026-07-28/server/discover)

## The error model

ANVIL distinguishes **two layers** of error, exactly as the MCP spec intends:

### Protocol errors (the JSON-RPC `error` field)

Malformed requests, routing failures and application errors outside a tool
result appear in the response's `error` field with a JSON-RPC code.

| Code | Name | When |
| --- | --- | --- |
| `-32700` | parse error | the request body was not valid JSON |
| `-32601` | method not found | an unknown `method` |
| `-32602` | invalid params | a missing or ill-typed argument, an unknown tool on `2026-07-28`, an unknown resource URI or prompt, or an unknown `analyze` query or target |
| `1001` | server busy | a live adapter catalog read while a workload occupies the slot, or a full stdio queue |
| `1002` | request deadline exceeded | an expired discovery, resource or prompt request |

```json
{ "jsonrpc": "2.0", "id": 7, "error": { "code": -32602,
  "message": "analyze: unknown target \"o_99\"" } }
```

### Tool-execution errors (`isError` inside a successful result)

A `tools/call` that routed correctly but whose tool *failed* returns a **normal
JSON-RPC `result`** whose content carries `isError: true`. This is the MCP
convention: the call succeeded at the protocol layer; the tool reports its own
failure in-band so the agent can read the message and react.

```json
{ "jsonrpc": "2.0", "id": 3, "result": {
    "content": [ { "type": "text", "text": "tool not on allow-list: vcs" } ],
    "isError": true } }
```

A tool-level error fires for a downstream adapter off the allowed list,
a generation failure or an unknown tool on the legacy revision. A successful tool
result sets `isError: false` and returns a JSON object in
`structuredContent`. The same object is serialized in `content[0].text`.
Use the advertised `outputSchema` to validate the structured object.

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "content": [
      { "type": "text", "text": "{\"run_id\":\"494072a81212846d\",\"lane\":\"dut\",\"kind\":\"module\",\"top\":\"mod_42_0000\",\"resources\":{\"sv\":\"anvil://artifact/494072a81212846d/sv\",\"introspection\":\"anvil://artifact/494072a81212846d/introspection\"}}" }
    ],
    "structuredContent": {
      "run_id": "494072a81212846d",
      "lane": "dut",
      "kind": "module",
      "top": "mod_42_0000",
      "resources": {
        "sv": "anvil://artifact/494072a81212846d/sv",
        "introspection": "anvil://artifact/494072a81212846d/introspection"
      }
    },
    "isError": false
  }
}
```

## Content-addressing & determinism

Every artifact is identified by a **content-addressed `run_id`**: a hash of
`(schema_version, anvil_version, lane, seed, knobs)`. Same inputs ⇒ same `run_id`
⇒ byte-identical output, forever (seeded ChaCha8; no wall-clock, no `thread_rng`,
no hash-map iteration in output paths). So `generate` then
`resources/read anvil://artifact/<run_id>/sv` always returns the same bytes, and
a reproducer is fully described by its `(seed, knobs)`.

## Versioning & stability

Stdio and HTTP support stateless `2026-07-28` requests and the
`2024-11-05` initialization path. Current HTTP clients use `/mcp`, and
legacy clients can use their existing JSON POST endpoint.
[MCP versioning and compatibility](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning)

### Protocol verification

On December 6, 2026, the release at `ccad050a` passed 51 checks in six
official conformance scenarios for `2026-07-28`. Five scenarios exited
successfully: tool, resource and prompt listing, caching, and HTTP
header validation. The stateless scenario passed 21 checks and skipped
five. It reported four failures as untestable because they require
dedicated diagnostic tools for sampling, streaming or logging.
[Official conformance runner](https://github.com/modelcontextprotocol/conformance)

MCP Inspector 2.18.0 listed the same ten tools on both revisions over
HTTP and stdio. Its opted-in seed-42 calls returned matching application
results over the current revision. The raw HTTP stream carried the
original progress token and the final `complete` result. The HTTP reads
on both revisions matched all 80,383 bytes of the CLI artifact.

Discovery returned the tools, resources and prompts capabilities to a
Tasks-capable client, and its generation used the same request lifecycle.
Durable task handles remain deferred until a product requirement needs
persistence across reconnections.
[MCP Tasks extension](https://modelcontextprotocol.io/extensions/tasks/overview)

The pinned Rust 1.98.0 suite passed 1,425 tests, with 33 ignored. All 144
pipeline tests and five book-example tests passed. mdBook 0.4.40 built and
tested the book.

The CLI-to-MCP census checks 13 representative configurations through
independent stdio calls and compares the complete effective config with
the CLI output.

`initialize.result.serverInfo.version` identifies the server's Cargo package
version, currently `0.1.0`. The same build uses it for `anvil_version`
in introspection documents. A GitHub release tag identifies the downloadable
archive selected by the Action. A source build can report its Cargo package
version before any release has been published for that version.

Two independent version numbers govern compatibility:

- **MCP protocol** — `protocolVersion` in the legacy handshake and
  `io.modelcontextprotocol/protocolVersion` in current request metadata.
  Reported by `initialize`.
- **`schema_version`** — the version of the **introspection / analysis
  documents** (`--introspect`, the `introspect`, `analyze`, and `coverage`
  tools). The current version and policy are in
  [Introspection & Analysis Schemas](api-introspection.md#schema_version-stability-contract).
  - a **MINOR** bump (e.g. `1.26 → 1.27`) is **additive** — a new optional field or a
    new payload section, preserving existing JSON field types. `1.12`
    added the `coverage_readout` section + the standalone `coverage` tool document;
    `1.13` added `num_mealy_fsm_modules`; `1.14` added `num_emitted_multi_output_tasks`;
    `1.15`/`1.16`/`1.17` added the `mux_if` / `case_mux_if` / `casez_mux_if`
    emit-projection counts; and the ten later `analyze` queries each added one
    payload section — `flop_dependencies` (`1.18`), `memory_provenance` (`1.19`),
    `fsm_provenance` (`1.20`), `node_drivers` (`1.21`), `node_readers` (`1.22`),
    `instance_provenance` (`1.23`), `instance_input_bindings` (`1.24`),
    `longest_path` (`1.25`), `node_reach` (`1.26`), and `reach_path` (`1.27`).
    See [Introspection & Analysis Schemas](api-introspection.md) (and §7 of
    `docs/AGENT_INTROSPECTION_SCHEMA.md`) for the full changelog;
  - a **MAJOR** bump would be a breaking change to an existing field.

Underpinning both is the **`SCHEMA-DERIVED` invariant**: every value the API
returns is a *projection* of something ANVIL already computed by construction —
`Config`, `Metrics` / `DesignMetrics`, the IR graph, the recorded coverage. The
API adds **no new computed truth** and runs **no behavioural oracle / shadow
simulator** (decision `0004` / `0011`). If a fact is not already established by
construction, the API does not invent it.

## Where to go next

- [Tools](api-tools.md) — the 10 callable actions, with full input schemas.
- [Resources & Prompts](api-resources-prompts.md) — the `anvil://…` data and the
  packaged workflows.
- [Introspection & Analysis Schemas](api-introspection.md) — the document
  envelope and the `analyze` result shapes.
- The field-by-field wire contract: [`docs/AGENT_INTROSPECTION_SCHEMA.md`](https://github.com/rdje/anvil/blob/main/docs/AGENT_INTROSPECTION_SCHEMA.md).
