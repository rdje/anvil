# AGENT-APP-INTEGRATION: let people and agents use ANVIL from inside ChatGPT, Claude, Kimi and similar apps

## Metadata

- Tree ID: `AGENT-APP-INTEGRATION`
- Status: `active`
- Roadmap lane: `Agent surface / distribution`
- Created: `2026-11-06`
- Last updated: `2026-12-06`
- Owner: repo-local workflow (owner proposal 2026-11-06)

## Goal

The owner proposed integrating ANVIL through the plugin systems of ChatGPT, Claude and Kimi, so an agent or a person can use it from those apps.

**Two different products sit inside that sentence.** A *local* integration runs ANVIL and Verilator, Yosys and Icarus on the user's machine: the host launches a stdio server and the tools are already there. A *remote* one needs a public HTTPS service, which means running EDA tools on someone's input, in a sandbox, at someone's cost. The first is cheap and most of the value. The second is what ChatGPT's directory path requires.

The dated [MCP host requirements](../../book/src/agent-mcp.md#mcp-host-requirements)
in the mdBook own the current transport, authentication, installation and review
details. The local installation trials use that matrix to select their setup.

## Non-Goals

- **No submission, listing or public deployment without the owner's explicit say.** Each is outward-facing and needs legal pages and a verified identity in the owner's name.
- **No weakening of the sandbox to fit a host.** A host whose rules require that is declined and the reason recorded.

## Acceptance Criteria

- ANVIL works from at least one real host end to end, with the steps in the book as a worked example.
- Each host has a recorded status: works, blocked by what, or declined and why.
- No host integration lands on a server that has not passed `MCP-COMPLETENESS.1`.

## Task Tree

- ID: `AGENT-APP-INTEGRATION`
  Status: `active`
  Goal: `let people and agents use ANVIL from inside ChatGPT, Claude, Kimi and similar apps`
  Children: `AGENT-APP-INTEGRATION.0`, `AGENT-APP-INTEGRATION.1`, `AGENT-APP-INTEGRATION.2`, `AGENT-APP-INTEGRATION.3`, `AGENT-APP-INTEGRATION.4`, `AGENT-APP-INTEGRATION.5`, `AGENT-APP-INTEGRATION.6`, `AGENT-APP-INTEGRATION.7`

- ID: `AGENT-APP-INTEGRATION.0`
  Status: `done`
  Goal: `A dated requirement matrix per host, from primary sources only.`
  Acceptance: `For ChatGPT and Codex, Claude Code, Claude apps, Kimi Code CLI, the Kimi app, and any other host found: transports, authentication, required tool metadata, local versus remote, how a user installs, review and legal requirements. Cite the page and the date read. Third-party blogs do not count. Name what could not be established, and resolve the Kimi app question by reading Moonshot pages or say it is unanswered. Host rules move, so record how the matrix is re-read.`
  Verification: `2026-12-06. Read current vendor sources and updated the book matrix. OpenAI documents direct stdio registration in ChatGPT Desktop and a partner-allowlisted desktop-only directory route. Moonshot documents MCP plugins in Kimi web and a personal plugin builder in Kimi Work. The Kimi Code CLI and desktop use the active project and user mcp.json contract. Anthropic documents a separate Claude Desktop extension submission form. Cursor's November 30 announcement and its redirected MCP documentation establish the Grok Build name and retained .cursor configuration path. This desktop has Codex CLI 0.174.0, Claude Code 2.1.335 and Kimi Code CLI 2.8.1. The next slice owns actual ANVIL installation trials. The pinned mdBook built and tested.`
  Commit: `AGENT-APP-INTEGRATION.0 — verify MCP host requirements`

- ID: `AGENT-APP-INTEGRATION.1`
  Status: `active`
  Goal: `Local integration first: a package a user installs and uses.`
  Acceptance: `Package anvil-mcp for local stdio hosts: a Claude Code plugin through an unlisted marketplace first, the plugin bundle form the Claude directory now takes, and a config snippet for Kimi Code CLI. Report clearly when a downstream tool is absent rather than failing obscurely. Prove each by running it in the real host on a clean setup, recording what was done, not just by validating the manifest.`
  Verification: `pending`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.2`
  Status: `pending`
  Goal: `A clean install story for the server and its tools.`
  Acceptance: `How a user gets the binary and the EDA tools on macOS and Linux, including version requirements and what happens on an unsupported tool version. Builds on CI-PACKAGING-DISTRIBUTION, which ships the release workflow. Test from a clean environment.`
  Verification: `pending`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.3`
  Status: `pending`
  Goal: `Decide what a remote ANVIL is, as a decision record.`
  Acceptance: `Which tools a public server offers: generate, introspect and analyze are pure and cheap; validate, minimize and hunt run EDA tools on arbitrary configs. Tenant isolation, resource limits, abuse, cost, retention of user configs, anonymous versus OAuth. State the recommended shape with costs, and name what only the owner can decide.`
  Verification: `pending`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.4`
  Status: `pending`
  Goal: `Remote transport and a staging deployment.`
  Acceptance: `Implement what .3 decides, on a server that has passed MCP-COMPLETENESS.1, .5 and .6 and with .7 for long runs. Prove with a real host connecting to staging through a tunnel, with no public listing.`
  Verification: `pending`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.5`
  Status: `pending`
  Goal: `Host listings, on the owner decision only.`
  Acceptance: `The material each host requires: website, support, privacy and terms pages, domain challenge, verified identity, test cases, demo video. Prepare and show it; submit nothing until the owner approves each submission.`
  Verification: `pending`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.6`
  Status: `pending`
  Goal: `The book teaches it, with examples per host.`
  Acceptance: `A chapter a reader can follow for each working host, with the commands that ran, kept honest by the existing book checks.`
  Verification: `pending`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.7`
  Status: `pending`
  Goal: `A regression check per working host.`
  Acceptance: `Hosts and specifications move, so an integration that worked once proves little. Script what can be scripted, and record a dated manual check for what cannot.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `AGENT-APP-INTEGRATION.0` | `done` | The dated mdBook matrix has current primary sources and explicit gaps. |
| 2 | `AGENT-APP-INTEGRATION.1` | `active` | Prove local packaging and installation in the current clients. |
| 3 | `AGENT-APP-INTEGRATION.2` | `pending` | A plugin is only as good as its install. |
| 4 | `AGENT-APP-INTEGRATION.3` | `pending` | A design question to settle before any code. |
| 5 | `AGENT-APP-INTEGRATION.4` | `pending` | Needs `.3` and the MCP-side leaves. |
| 6 | `AGENT-APP-INTEGRATION.5` | `pending` | Outward-facing, so the owner decides each one. |
| 7 | `AGENT-APP-INTEGRATION.6` | `pending` | The owner reviews the book. |
| 8 | `AGENT-APP-INTEGRATION.7` | `pending` | Keeps the integration alive after it lands. |

## Decisions

- `2026-11-06`: **Local before remote.** The EDA tools already live on the user's machine.
- `2026-12-06`: Direct local MCP registration in ChatGPT Desktop expands the available installation routes. Review through the public directories remains a separate owner decision.

## Open Questions

- Which Kimi web and mobile accounts can install a given personal plugin, and where does its MCP server execute? The vendor documents support by surface and leaves those details for an installation trial. The local Kimi Code CLI path is independently documented.
- Should ANVIL be offered as a public service at all? That is a question of cost, liability and identity for the owner. `.3` prepares the decision.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `AGENT-APP-INTEGRATION.0` | Vendor setup and publication sources, installed client versions and pinned mdBook. | The host matrix distinguishes direct registration, personal plugins and public review. Kimi web MCP plugins and ChatGPT Desktop local setup are documented. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `AGENT-APP-INTEGRATION.0` | `AGENT-APP-INTEGRATION.0 — verify MCP host requirements` | Owns the sourced integration matrix in the mdBook. |

## Changelog

- `2026-11-06`: Created from the owner's proposal, with requirements read from primary sources.
