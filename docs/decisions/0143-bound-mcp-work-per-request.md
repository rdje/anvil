---
id: bound-mcp-work-per-request
title: Bound MCP work per request
answers:
  - "can a second MCP client read the catalog during a validation call"
  - "how will ANVIL enforce MCP request deadlines"
  - "how will MCP clients cancel a running request"
  - "will ANVIL use the MCP Tasks extension for long calls"
date: 2026-12-06
status: accepted
tags: [mcp, concurrency, deadlines, cancellation, progress]
evidence: docs/tasks/MCP-COMPLETENESS.md (.7.1), src/mcp/http.rs, src/downstream/bounded.rs, src/mcp/mod.rs
reverify: 'cargo test --lib mcp::http::tests && cargo test --release --test mcp_stdio_lifecycle --test mcp_http_lifecycle'
---

# 0143 — Bound MCP work per request

## Baseline

Release `46b0df8b` serves HTTP connections in sequence. A local fixture
confirmed that a one-seed call had entered validation on generated RTL,
then held the validator on a file gate. A second connection sent
`tools/list` during the hold. Neither socket was readable in the 250 ms
observation window. Releasing the validator let the first call report
one clean artifact and let the second client read ten tools. The
fixture controlled the ordering independently of host throughput.

At the baseline, the transport bounded an inbound request to 30 seconds. The
individual downstream program limit defaults to 600 seconds and is
configurable through `ANVIL_TOOL_DEADLINE_SECS`. A combined MCP tool call
has no overall time limit. `hunt.seeds` accepts any positive `u32`.

## Request contract

Keep catalog, prompt and resource readers available while one admitted
application workload runs. Bound accepted connections and request
buffers. Cache and audit operations use short shared-state accesses.
A competing workload receives a busy response, so a client can retry
after the active workload completes. This keeps generator and downstream
work within one admitted workload per server.

The HTTP implementation admits four connection workers and gives each reply
five seconds to transmit. The adapter catalog includes live tool-version
probes, so that read uses the workload slot and its probes share the
30-second resource-read budget.

| Tool class | Whole-request budget |
| --- | ---: |
| Tool, resource and prompt listing and reads, plus `dump_config` | 30 seconds |
| `generate`, `introspect`, `analyze`, `coverage`, `coverage_gaps` | 120 seconds |
| `validate`, `minimize`, `hunt`, `divergence` | 600 seconds |

Apply the budget from admission, independent of progress messages.
Limit each child to the smaller of its existing deadline and the
request's remaining time. Limit MCP `hunt` to 256 seeds. The normal
default stays 16. Expiry returns a request deadline error. Stop active
owned subprocesses through the existing process-tree cleanup and
check cancellation at safe boundaries in in-process work. Keep the
workload slot until the active operation has released its resources.

The `.7.2.1` adapter-busy response initially used `-32000`. The current
MCP revision reserves that range for legacy assignments. Use ANVIL
application codes `1001` for busy and `1002` for deadline expiry on
non-tool requests. Tool calls use their existing `isError` envelope.
[MCP error-code allocation](https://modelcontextprotocol.io/specification/2026-07-28/basic/index#error-codes)

## Progress and cancellation

Send progress for opted-in requests using their supplied token and an
increasing count of completed work. Use newline notifications over
stdio and request-scoped SSE over current HTTP. Route stdio cancellation
by the active request ID. A client closing its HTTP event stream cancels
that work. Preserve complete JSON responses on requests that use the
existing non-streaming path.
[MCP progress](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/progress) and [MCP cancellation](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation)

The stdio reader recognizes cancellation notices ahead of the ordered
dispatch queue. One request executes at a time and eight can wait. A
cancelled request stops at a checkpoint and releases its resources without
a terminal response. Requests rejected at queue capacity receive `1001`.
An opted-in progress count includes completed stages and rate-limits its
notifications to one every 100 milliseconds.

For current HTTP, validate the request before committing to an event stream.
An application workload with a valid progress token uses a four-event queue
and a connection writer with a five-second deadline for each frame. A quiet
stream writes a comment every 250 milliseconds so the writer observes a
closed socket while the workload waits. The worker releases the workload
slot after cleanup, and the connection joins the worker before closing.
Normal terminal responses finish their stream. The ordinary JSON path handles
requests without a token.

Use the request lifecycle for this work. The Tasks extension provides
durable handles, polling and resumption across client reconnections.
Those outcomes require a persistence and authorization contract of
their own. Revisit the extension when resumable jobs become an accepted
product requirement.
[MCP Tasks extension](https://modelcontextprotocol.io/extensions/tasks/overview)

The record's repeatable checks exercise current HTTP framing and event streams,
and the stdio lifecycle on both revisions. Recreate the ordering probe with
a local validator fixture that acknowledges entry and waits for release. Start a
one-seed request and wait for that acknowledgement before submitting
the second client's `tools/list` request.
