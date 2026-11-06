---
id: loopback-is-not-private-and-a-network-client-names-no-files
title: Loopback is not private, and a network client names no files — who the MCP HTTP transport talks to
answers:
  - "who can reach the anvil-mcp http transport"
  - "why does anvil-mcp refuse a hostile origin"
  - "why does anvil-mcp require content type application json"
  - "does anvil-mcp http need a token"
  - "why is report_path refused over http"
  - "what does report_path accept"
  - "what does the mcp http transport not protect against"
date: 2026-11-06
status: accepted
tags: [decision, mcp, security, http, threat-model, honest-limits]
evidence: docs/tasks/MCP-COMPLETENESS.md (.0 measured it, .1 fixed it); src/mcp/http.rs (HttpPolicy and read_http_request); src/mcp/mod.rs (load_coverage_report); the current MCP specification at https://modelcontextprotocol.io/specification/latest (Origin validation)
reverify: "cargo test --lib mcp::http 2>&1 | grep -E 'test result'; grep -cF 'is_json_content_type' src/mcp/http.rs; grep -cF 'REPORT_FILE_NAME' src/mcp/mod.rs   # EVERY LEG IS BEFORE THIS COMMENT. Expect test result ok with no failures, and each grep above 0. This proves the guards exist and pass their tests. It says nothing about a real browser, which was never run."
---

# 0133 — Loopback is not private, and a network client names no files

- Date: `2026-11-06`
- Status: accepted
- Owning tree: `MCP-COMPLETENESS.1`
- Extends: [`0004`](0004-agent-introspection-mcp-lane.md), which sandboxes the controlled tools

## Context

The HTTP transport was designed around one rule, loopback by default, and it treated loopback as private. It is
not. A web page in the user's browser can send requests to `127.0.0.1`. Measured on the shipped binary before this
decision: a `POST` with `Origin: https://evil.example` and `Content-Type: text/plain` got `200`, which is the shape a
browser sends cross-site with no preflight. A `Host: evil.example` got `200`, which is the shape of DNS rebinding,
and rebinding lets the page read the answer as well. `coverage_gaps` opened any path it was given, and its errors
said whether the file existed and where parsing stopped. 8 MiB of one header line was accepted. One idle connection
held every other client for 30 s.

These were simulated with raw requests carrying a browser's headers. **No real browser was run**, so this does not
claim a working exploit. It claims the server did nothing to stop one.

## Threat model

| Who | Reaches the socket by | Stopped by |
| --- | --- | --- |
| A page on another site, in the user's browser | Cross-site `POST` | `Origin` is checked, `Content-Type` must be JSON |
| The same page, through DNS rebinding | A domain resolving to `127.0.0.1` | `Origin`, and `Host` on a loopback bind |
| A network client | A non-loopback bind | Refused unless a token is set |
| A slow or silent client | Any connection | Header cap, 5 s read, 30 s whole request |
| **Another process on this machine** | Loopback | **Nothing, unless a token is set** |

## Decision

**A request is judged before its body is read.** It gets `403` for a non-loopback `Origin`, including `null`; `403`
for a non-loopback `Host` on a loopback bind; `401` for a missing or wrong token when one is set; `415` unless it
declares `application/json`; and `431` past 64 KiB of headers. `Origin` validation is a MUST in the current MCP
specification. A client that is not a browser sends no `Origin` and is unaffected.

**A non-loopback bind with no token is refused.** It used to warn and serve. A warning hands the controlled tools to
anyone who can reach the socket, and a person who wants that can set a token. The token comes from the environment,
because a process's arguments are visible to every local user.

**A network client names no files.** `report_path` is refused over HTTP, and `report` covers the same need inline.
Locally it must name a file called `tool_matrix_report.json`, the only thing it is for, so it can no longer report
on other files.

## Rejected alternatives

- **Confine `report_path` to the working directory.** A host may launch the server with any working directory,
  including `/`, where this confines nothing. The file name says what the argument is for.
- **Allow a list of origins.** Nothing needs it today, and it can be added when something does.
- **Terminate TLS in this transport.** It would add a dependency to a transport that has none, and a proxy does it
  better. `AGENT-APP-INTEGRATION.3` decides what a public server looks like.

## Consequences

- **A client that omitted `Content-Type` now gets `415`.** That includes `curl -d`, which the book's own examples
  did, and they are corrected. This is a deliberate break.
- A non-loopback bind that worked before now exits `2` until a token is set.

## Honest limits

- **Any local process can still connect** unless a token is set.
- **A running tool has no time limit.** One long `hunt` holds every other client, and `seeds` has no upper bound.
  `MCP-COMPLETENESS.7` and `TRUST-HARDENING.21` own that, so this transport is not fit for a public service yet.
  [Corrected the same day, additively: `TRUST-HARDENING.21` gave each downstream program a 600 s deadline. A whole
  call still has no limit, which `MCP-COMPLETENESS.7` owns.]
- **One client can still degrade it** by reconnecting, since each silent connection holds the loop for up to 5 s.
- **The token is sent in clear** without a TLS proxy in front.
- **No real browser and no conformance suite was run.** `MCP-COMPLETENESS.6` owns conformance.
