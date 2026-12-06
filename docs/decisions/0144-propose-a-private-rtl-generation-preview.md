---
id: propose-a-private-rtl-generation-preview
title: Propose a private RTL generation preview
answers:
  - "what would ANVIL offer through a remote MCP service"
  - "how would remote users be isolated from one another"
  - "what needs owner approval before ANVIL can be hosted"
date: 2026-12-06
status: accepted
tags: [mcp, distribution, hosting, isolation]
evidence: docs/tasks/AGENT-APP-INTEGRATION.md (.1 and .3), docs/decisions/0133-loopback-is-not-private-and-a-network-client-names-no-files.md, src/mcp/http.rs, src/mcp/mod.rs
reverify: "rg -n 'struct SharedState|struct McpServer' src/mcp/mod.rs && rg -n 'HTTP_TOKEN_ENV|MAX_CONNECTIONS' src/mcp/http.rs"
---

# 0144 — Propose a private RTL generation preview

## Context

Claude Code, Kimi Code and Codex launched the local stdio server and
returned the same seed-42 descriptor. A private hosted preview would
serve people whose ChatGPT workspace runs plugins remotely. The HTTP
transport already bounds requests and checks its configured bearer
credential. The server process owns its artifact cache and audit log.
A shared process therefore has no per-user artifact boundary. A run
ID is deterministic and provides no authorization.
[Current HTTP policy](0133-loopback-is-not-private-and-a-network-client-names-no-files.md)
· [Request lifecycle](0143-bound-mcp-work-per-request.md)

## Design

Serve one seeded DUT at a time through the existing MCP protocol.
Expose `generate`, `introspect` and `analyze` with a server-owned
conservative configuration. Let clients select a seed and an analysis
query for an artifact they produced. Apply the same restrictions to
advertised schemas, listings, resource reads and dispatch. The
SystemVerilog, introspection and analysis documents belong to the same
principal that requested them. Local operators continue to run
downstream checks where their installed tools and files already live.

Start with a single approved workspace and tester running through
Secure MCP Tunnel. Use a short-lived preview worker isolated from the
workstation's regular MCP server. Give the worker its own user,
filesystem scope and cache. Keep the listener private, and allow
outbound connectivity for the tunnel client only. Run the worker
without locally installed validators in its execution environment.
Test the tunnel's connection, discovery, generation and resource
read with that tester before expanding access.
[OpenAI Secure MCP Tunnel](https://developers.openai.com/api/docs/guides/secure-mcp-tunnels)

Before any multi-user preview, authenticate each user with an OAuth
access token at the HTTPS gateway and validate its issuer, audience,
expiry and scope. Bind each user to a separate worker and route all
artifact requests through that worker. Apply the same checks to catalog,
discovery and tool methods. Vendor transport credentials establish
which host connected. User identity determines who may read an artifact.
Use protocol-defined authorization discovery for clients that need it.
[MCP authorization](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)

Enforce a bounded request body, one active generation or analysis
per user, and a global concurrency cap. Limit repeated calls before
allocating workers. Set a process memory and CPU limit, an end-to-end
deadline and a reply size ceiling. Treat a full queue as backpressure,
cancel abandoned work and terminate workers that exceed their budget.
Establish concrete admission limits with the small generation and
analysis examples before admitting another user. Reserve capacity
for discovery and ordinary resource reads.

Hold artifacts in the requesting user's worker memory and evict them
when the worker expires. Keep only aggregate request counts, latency
and coarse outcome codes for operations. Omit request bodies, seeds,
configurations, artifact text and credentials from retained logs.
Verify that errors and upstream logs obey the same retention rule.

## Options and cost

| Route | Capacity and cost |
| --- | --- |
| Local stdio | The supported route in the book. Uses the user's existing machine and optional validators. |
| One private tunnel trial | Uses an approved existing host and workspace. Confirmation of account entitlements and any model-use charges precedes the trial. |
| Small hosted preview | For comparison, DigitalOcean Regular Basic lists one vCPU with 1 GiB at USD 6/month and 2 GiB at USD 12/month. Use the 2 GiB figure as a planning estimate for one preview host, subject to the capacity checks above. Domain, identity, model usage and responder time have separate costs. |

Pricing reference checked 2026-12-06. These are comparison amounts,
with no instance or provider selected. [DigitalOcean Droplet pricing](https://www.digitalocean.com/pricing/droplets)

An anonymous hosted endpoint would need its own admission model,
budget and review. Recommend an authenticated preview first. A public
listing requires a publicly reachable endpoint and publisher approval.
Secure MCP Tunnel is the private trial route.
[OpenAI connection and testing requirements](https://developers.openai.com/plugins/deploy/connect-chatgpt)

## Owner decisions

Choose whether to proceed beyond local use. A private trial needs the
approved runtime host, Platform organization, ChatGPT workspace, tester
and the applicable tunnel role. A hosted preview also needs an approved
budget and identity provider. Publication needs separate approval of the
publisher identity, domain, user terms and support contact. Use secret
references for operator-provided credentials.

## Verification before staging

Locally prove the restricted tool list and its direct dispatch, reject
arguments outside the preview schema, and verify a valid generation
and a same-user resource read. Exercise denial of a resource read by a
second authorized identity, request limits, worker expiration and
cleanup before a second tester is admitted. Exercise the approved
private tunnel with a real host before declaring staging complete.
The check above re-reads the baseline source. It does not assert a
hosted implementation or capacity result.
