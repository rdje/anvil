---
id: add-stateless-mcp-to-the-existing-server
title: Add stateless MCP to the existing server
answers:
  - "which MCP protocol revisions will ANVIL support"
  - "how will legacy and stateless MCP requests coexist"
  - "why keep ANVIL's MCP dispatcher instead of adopting RMCP"
  - "what did ANVIL measure against the official MCP conformance runner"
date: 2026-12-06
status: accepted
tags: [mcp, compatibility, stdio, http, protocol, dependencies]
evidence: docs/tasks/MCP-COMPLETENESS.md (.6.1), src/mcp/mod.rs, src/mcp/http.rs
reverify: 'cargo test --lib mcp::tests::listed_tools_describe_their_structured_results'
---

# 0142 — Add stateless MCP to the existing server

## Context

The December 6, 2026 release build at `5929a4ff` answered an initialization
request for `2025-11-25` with `2024-11-05`. MCP Inspector 2.18.0 listed all
ten tools on that path. `server/discover` returned `-32601` on stdio and
HTTP, with HTTP status 200. A modern `tools/list` request received the
legacy result shape. HTTP notifications returned 204 and GET returned 405.

| Revision | Relevant changes |
| --- | --- |
| [2024-11-05](https://modelcontextprotocol.io/specification/2024-11-05/basic/lifecycle) | Initialize-based negotiation and newline stdio. This is the revision ANVIL advertises today, including in its JSON POST compatibility path. |
| [2025-03-26](https://modelcontextprotocol.io/specification/2025-03-26/changelog) | Streamable HTTP and tool annotations. JSON-RPC batching appeared here and was removed in the next revision. |
| [2025-06-18](https://modelcontextprotocol.io/specification/2025-06-18/changelog) | Structured tool results, output schemas, titles and the HTTP protocol-version header. The tool metadata slice already provides the additive result and descriptor fields. |
| [2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/changelog) | JSON Schema 2020-12 default, experimental tasks and clarifications on transport and tool errors. Initialize remains the lifecycle entry point. |
| [2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/changelog) | Per-request version and capabilities, `server/discover`, typed results, cache fields, routing headers and revised HTTP statuses. This is the current revision as checked on December 6, 2026. |

## Decision

Keep the current dispatcher and add `2026-07-28` beside the existing
`2024-11-05` path. Legacy initialize continues to select `2024-11-05`.
Modern discovery advertises both supported versions and the actual tool,
resource and prompt capabilities. An unsupported version returns the
requested version and the supported list.
[MCP versioning and compatibility](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning)

Modern requests carry protocol version and client capabilities in
`params._meta`. Servers identify themselves in result metadata. Completed
results carry `resultType: "complete"`. Discovery and cacheable resource
and list operations supply `ttlMs: 0` and `cacheScope: "private"`.
Modern calls to removed methods such as `initialize` and `ping` return
method-not-found. Wire decoration is shared by stdio and HTTP, with
legacy result fields preserved on the legacy path.
[MCP discovery](https://modelcontextprotocol.io/specification/2026-07-28/server/discover)

Modern HTTP uses `/mcp`, checks the request version and routing headers
against the body and returns the status required for the resulting
protocol outcome. Keep the existing loopback, authorization and local
file-access contracts in [decision 0133](0133-loopback-is-not-private-and-a-network-client-names-no-files.md).
Long tool progress and optional task support belong to
`MCP-COMPLETENESS.7`. Resource templates belong to `.8`.
[Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http)

## Measurements and verification scope

Two release probes linked ANVIL against the same resolved baseline
packages on macOS arm64 with Rust 1.98.0. The plain probe built the
shipped entry-point source. The SDK probe mounted RMCP 3.12.1 over stdio
and Axum HTTP and forwarded `tools/list` to ANVIL. SDK default features
were disabled. It enabled `base64`, `server`, `transport-io` and
`transport-streamable-http-server`. Tokio provided the runtime.
[Official Rust SDK](https://docs.rs/rmcp/3.12.1/rmcp/)

| Probe | Normal and build package versions, excluding probe | Release bytes | Bytes after `strip -x` |
| --- | ---: | ---: | ---: |
| Plain | 53 | 4,197,536 | 3,458,840 |
| SDK | 121 | 10,345,456 | 7,860,248 |

The SDK introduced 68 package versions and 4,401,408 stripped bytes
in a tools-list-only adapter. The Inspector received matching tool IDs,
titles and input and output schemas from the modern SDK probe and the
legacy shipped server. The first SDK probe deserialized the old result
object and omitted `resultType`. Using `ListToolsResult::with_all_items`
supplied the required discriminator and the Inspector accepted it.

The official conformance runner `0.2.0-alpha.12` ran `server-stateless`
over loopback. The shipped server had 3 passes, 24 failures, 1 warning
and 2 skips. The corrected probe had 21 passes, 5 skips and 4 failures
marked untestable because the scenario expects dedicated diagnostic
tools for sampling, logging or streaming. Keep these controls distinct
from application capability results. The upgrade will run the
applicable lifecycle and listing checks and verify ordinary use from
Inspector 2.18.0. Capture the official runner's complete verdict and
explain fixture-dependent checks in `.6.3`.
[Official conformance runner](https://github.com/modelcontextprotocol/conformance)

The repeatable check in the record header covers the application's
native tool contract. The SDK and baseline probes were session-local
measurements, with generated output in ignored project scratch.
