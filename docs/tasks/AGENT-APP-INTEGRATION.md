# AGENT-APP-INTEGRATION: let people and agents use ANVIL from inside ChatGPT, Claude, Kimi and similar apps

## Metadata

- Tree ID: `AGENT-APP-INTEGRATION`
- Status: `deferred`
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
  Status: `deferred`
  Goal: `let people and agents use ANVIL from inside ChatGPT, Claude, Kimi and similar apps`
  Children: `AGENT-APP-INTEGRATION.0`, `AGENT-APP-INTEGRATION.1`, `AGENT-APP-INTEGRATION.2`, `AGENT-APP-INTEGRATION.3`, `AGENT-APP-INTEGRATION.4`, `AGENT-APP-INTEGRATION.5`, `AGENT-APP-INTEGRATION.6`, `AGENT-APP-INTEGRATION.7`, `AGENT-APP-INTEGRATION.8`, `AGENT-APP-INTEGRATION.9`, `AGENT-APP-INTEGRATION.10`

- ID: `AGENT-APP-INTEGRATION.0`
  Status: `done`
  Goal: `A dated requirement matrix per host, from primary sources only.`
  Acceptance: `For ChatGPT and Codex, Claude Code, Claude apps, Kimi Code CLI, the Kimi app, and any other host found: transports, authentication, required tool metadata, local versus remote, how a user installs, review and legal requirements. Cite the page and the date read. Third-party blogs do not count. Name what could not be established, and resolve the Kimi app question by reading Moonshot pages or say it is unanswered. Host rules move, so record how the matrix is re-read.`
  Verification: `2026-12-06. Read current vendor sources and updated the book matrix. OpenAI documents direct stdio registration in ChatGPT Desktop and a partner-allowlisted desktop-only directory route. Moonshot documents MCP plugins in Kimi web and a personal plugin builder in Kimi Work. The Kimi Code CLI and desktop use the active project and user mcp.json contract. Anthropic documents a separate Claude Desktop extension submission form. Cursor's November 30 announcement and its redirected MCP documentation establish the Grok Build name and retained .cursor configuration path. This desktop has Codex CLI 0.174.0, Claude Code 2.1.335 and Kimi Code CLI 2.8.1. The next slice owns actual ANVIL installation trials. The pinned mdBook built and tested.`
  Commit: `AGENT-APP-INTEGRATION.0 — verify MCP host requirements`

- ID: `AGENT-APP-INTEGRATION.1`
  Status: `done`
  Goal: `Local integration first: a package a user installs and uses.`
  Acceptance: `Package anvil-mcp for local stdio hosts: a Claude Code plugin through an unlisted marketplace first, the plugin bundle form the Claude directory now takes, and a config snippet for Kimi Code CLI. Report clearly when a downstream tool is absent rather than failing obscurely. Prove each by running it in the real host on a clean setup, recording what was done, not just by validating the manifest.`
  Children: `AGENT-APP-INTEGRATION.1.0`, `AGENT-APP-INTEGRATION.1.1`, `AGENT-APP-INTEGRATION.1.2`, `AGENT-APP-INTEGRATION.1.3`
  Verification: `2026-12-06. The Claude Code plugin installed through a local marketplace using the Git-hosted plugin format that the Anthropic directory documents. Kimi Code and Codex launched the installed local server from their own stdio configuration. All three hosts returned the expected seed-42 descriptor. An empty PATH check reported all five downstream adapters absent, and the Kimi session returned an explicit declined validation for missing Verilator. The desktop and publication routes remain documented separately.`
  Commit: `AGENT-APP-INTEGRATION.1.3 — verify local Codex registration`

- ID: `AGENT-APP-INTEGRATION.1.0`
  Status: `done`
  Goal: `Establish the local binary and missing-adapter baseline, then assign each host trial.`
  Acceptance: `Confirm the current local Claude and Kimi client entry points, the release package boundary and the behavior of ordinary validation when a dependency is absent. Assign independently verifiable installation and package slices.`
  Verification: `2026-12-06. Installed Claude Code supports adding a local marketplace, installing a named plugin and checking MCP connection health. Installed Kimi Code provides the documented interactive configuration path and no MCP subcommand in --help. Codex exposes MCP configuration inspection. Release packages already build the same anvil-mcp binary to be staged for local use. An empty PATH check reported all five adapters absent, a textual declined reason and a Verilator tools_not_run entry. The request left the sandbox empty.`
  Commit: `AGENT-APP-INTEGRATION.1.0 — assign local host trials`

- ID: `AGENT-APP-INTEGRATION.1.1`
  Status: `done`
  Goal: `Package ANVIL for an unlisted Claude Code marketplace and exercise it locally.`
  Acceptance: `Keep the Claude plugin and marketplace manifests and the staging recipe as source. Stage the platform's anvil-mcp executable under ignored repository storage, with a launcher path that resolves from the installed plugin. Validate the same plugin bundle shape used by the directory and prove that the local marketplace installation reaches the real server using fresh repository-derived Claude state.`
  Verification: `2026-12-06. Staged version 0.1.0 from the copied native binary's initialize reply. Missing, outside-checkout and non-ANVIL binaries all failed with no incomplete package left. Claude Code 2.1.335 validated the marketplace with zero warnings, added it in a fresh repository-derived settings directory, installed anvil@anvil-local and reported plugin:anvil:anvil connected from a relocated path containing spaces. The installed client invoked generate through the bundled stdio server with a scripted loopback Messages endpoint and returned seed-42 run ID 494072a81212846d. Pinned mdBook built and tested.`
  Commit: `AGENT-APP-INTEGRATION.1.1 — package the Claude Code marketplace`

- ID: `AGENT-APP-INTEGRATION.1.2`
  Status: `done`
  Goal: `Supply and verify local Kimi Code configuration.`
  Acceptance: `Publish the current stdio configuration using the installed anvil-mcp executable and prove startup and discovery in a clean local Kimi Code session. Record any account requirement that prevents an interactive tool call and include the actionable missing-validator behavior in the guide.`
  Verification: `2026-12-06. Kimi Code CLI 2.8.1 with a clean repository-derived KIMI_CODE_HOME loaded integrations/kimi/mcp.json. Scripted loopback Messages replies exercised discovery of all 13 tools, generation of seed 42 with run ID 494072a81212846d and ordinary Verilator validation. The installed tool accepted the DUT. With PATH restricted in the server process, the same request returned a declined reason and one tools_not_run entry for Verilator, with no sandbox residue. The trial used no managed account or external inference. The mdBook includes the provider setup, local registration recipe and missing-validator remedy.`
  Commit: `AGENT-APP-INTEGRATION.1.2 — verify local Kimi Code registration`

- ID: `AGENT-APP-INTEGRATION.1.3`
  Status: `done`
  Goal: `Prove the direct OpenAI local registration route available from this machine.`
  Acceptance: `Use the installed Codex CLI's project or invocation-scoped configuration to prove local discovery. Document how the same server is registered in ChatGPT Desktop and distinguish any untested application behavior from the observed CLI result.`
  Verification: `2026-12-06. Codex CLI 0.174.0 reported the invocation-scoped stdio entry via mcp get --json. With a fresh repository-derived profile, its app-server discovered 13 live tools and five resource templates. An ephemeral thread called generate for seed 42 via mcpServer/tool/call and read the returned URI via mcpServer/resource/read. All 80383 SystemVerilog bytes matched the generator CLI. The trial used the local app-server and no hosted inference. ChatGPT Desktop setup comes from its current guide and the UI has yet to be exercised.`
  Commit: `AGENT-APP-INTEGRATION.1.3 — verify local Codex registration`

- ID: `AGENT-APP-INTEGRATION.2`
  Status: `done`
  Goal: `A clean install story for the server and its tools.`
  Acceptance: `How a user gets the binary and the EDA tools on macOS and Linux, including version requirements and what happens on an unsupported tool version. Builds on CI-PACKAGING-DISTRIBUTION, which ships the release workflow. Test from a clean environment.`
  Verification: `2026-12-06. Ran the Unix packaging commands from release.yml for macOS arm64 and Linux GNU x86-64. Both checksum-verified archives unpacked anvil, the MCP server and README. In a clean macOS PATH and a networkless Linux x86-64 QEMU guest with Debian GNU libc 2.41, the extracted CLI reported 0.1.0, the MCP server initialized and all five optional adapters were absent. Both platforms produced the same SHA-256 for the 80383-byte default seed-42 DUT and declined a requested missing Verilator without residue. The Linux native binaries were built with Rust 1.95.0 and the locked dependencies. On macOS, installed Verilator 5.054, Yosys 0.68+post c12172f and Icarus 13.0 each accepted the small book DUT. The incompatible-option fixture reported exit code 2 and a transient log filename. Follow-up .8 owns the missing diagnostic. Package manager instructions are sourced, and the trial did not run system package installs or publish a release.`
  Commit: `AGENT-APP-INTEGRATION.2 — verify native installation`

- ID: `AGENT-APP-INTEGRATION.3`
  Status: `done`
  Goal: `Decide what a remote ANVIL is, as a decision record.`
  Acceptance: `Which tools a public server offers: generate, introspect and analyze are pure and cheap; validate, minimize and hunt run EDA tools on arbitrary configs. Tenant isolation, resource limits, abuse, cost, retention of user configs, anonymous versus OAuth. State the recommended shape with costs, and name what only the owner can decide.`
  Verification: `2026-12-06. Decision 0144 describes a small generation-only private preview, ownership of artifact reads, request and process limits, retention, OAuth for multiple users and the owner's launch decisions. Rechecked the existing HTTP and cache boundaries, current OpenAI tunnel roles and workspace association, the MCP HTTP authorization spec and one published VM price table. The decision records the proposed design and the distinct staging proof.`
  Commit: `AGENT-APP-INTEGRATION.3 — define the private generation preview`

- ID: `AGENT-APP-INTEGRATION.4`
  Status: `deferred`
  Goal: `Remote transport and a staging deployment.`
  Acceptance: `Implement what .3 decides, on a server that has passed MCP-COMPLETENESS.1, .5 and .6 and with .7 for long runs. Prove with a real host connecting to staging through a tunnel, with no public listing.`
  Children: `AGENT-APP-INTEGRATION.4.0`, `AGENT-APP-INTEGRATION.4.1`

- ID: `AGENT-APP-INTEGRATION.4.0`
  Status: `done`
  Goal: `Prove the narrow generation-only profile on a local MCP endpoint.`
  Acceptance: `Add an opt-in profile that supports one seeded DUT with fixed settings and allows generate, introspect and analyze. Lists, schemas, resource templates and dispatch agree. Verify a normal tool and resource flow and refusal of calls outside the profile. Keep the existing local registration route usable.`
  Verification: `2026-12-06. The startup flag restricts both transports to generate, introspect and analyze. Both MCP revisions advertised three tools and three resource templates and rejected direct requests outside that catalog and schema. Seed 42 returned run ID 288e217dd898290b and all 220 RTL bytes matched the ordinary CLI first-module example. The analysis was readable by URI. Seed 43 replaced the earlier artifact and analysis. HTTP requires loopback. Default discovery, tool, resource, template and prompt replies matched the prior release. MCP surface census self-tests passed with 199 mapped actions and 29 local entries. Pinned hygiene and mdBook passed.`
  Commit: `AGENT-APP-INTEGRATION.4.0 — add the local generation preview`

- ID: `AGENT-APP-INTEGRATION.4.1`
  Status: `deferred`
  Goal: `Prove the isolated private profile through an approved staging tunnel.`
  Acceptance: `Identify the owner-approved host, Platform organization, ChatGPT workspace and tester, with the tunnel roles documented in decision 0144. Verify the worker limits and lifecycle, then connect a real ChatGPT host for discovery, generation and resource access. An operator decides whether to add any tester before multi-user ownership checks.`
  Verification: `2026-12-06. The owner delegated the operating decision. The current delivery stays local because the three tested clients already cover the use case. Revisit the tunnel when a concrete hosted user need establishes the runtime and workspace. Remote connection and user-isolation checks remain open.`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.5`
  Status: `deferred`
  Goal: `Host listings, on the owner decision only.`
  Acceptance: `The material each host requires: website, support, privacy and terms pages, domain challenge, verified identity, test cases, demo video. Prepare and show it; submit nothing until the owner approves each submission.`
  Verification: `Deferred until the owner selects a publication route and provides publisher identity and domain. The local configurations and host requirements are available in the book.`
  Commit: `pending`

- ID: `AGENT-APP-INTEGRATION.6`
  Status: `done`
  Goal: `The book teaches it, with examples per host.`
  Acceptance: `A chapter a reader can follow for each working host, with the commands that ran, kept honest by the existing book checks.`
  Verification: `2026-12-06. Replayed Claude Code 2.1.335 marketplace installation and generation, Kimi Code CLI 2.8.1 generation and missing-validator handling, and Codex CLI 0.174.0 app-server discovery, generation and resource read against the current release build. All three returned the seed-42 descriptor. Codex returned 80383 SystemVerilog bytes matching the generator CLI. The walkthroughs link to a shared worked prompt, expected descriptor and validator checks. The pinned mdBook built and tested.`
  Commit: `AGENT-APP-INTEGRATION.6 — verify the local host walkthroughs`

- ID: `AGENT-APP-INTEGRATION.7`
  Status: `done`
  Goal: `A regression check per working host.`
  Acceptance: `Hosts and specifications move, so an integration that worked once proves little. Script what can be scripted, and record a dated manual check for what cannot.`
  Verification: `2026-12-06. scripts/check_local_mcp_hosts.py passed with Claude Code 2.1.335, Kimi Code CLI 2.8.1 and Codex CLI 0.174.0. It verified a fresh Claude marketplace connection, Kimi generation and validation decline, and a byte-for-byte Codex resource read. Hiding Kimi from PATH produced an explicit prerequisite error. The book records the dated CLI run and manual desktop steps. Desktop observations from peers are tracked in the task verification when received.`
  Commit: `AGENT-APP-INTEGRATION.7 — automate the local host checks`

- ID: `AGENT-APP-INTEGRATION.8`
  Status: `done`
  Goal: `Make ordinary MCP validation failures actionable after the sandbox is removed.`
  Acceptance: `Return bounded diagnostic text for a started validator that rejects an option or source. Preserve existing verdict fields, leave no sandbox residue, and cover a harmless adapter fixture that prints a brief stderr diagnostic and exits nonzero. Document where the client can see the diagnostic.`
  Verification: `2026-12-06. The .2 fixture wrote a harmless unsupported-option message to stderr and exited 2. The original seed-42 MCP validate reply had error=null and a stderr_log name for a removed file. Ordinary MCP validation now fills an empty failure explanation with up to 4096 UTF-8 bytes from stderr, falling back to stdout. The stdio regression exercises both revisions, the real tool-call decoder and cleanup, short stderr, stdout fallback, UTF-8 truncation and a succeeding adapter. Existing error strings and local report construction remain in place. The pinned mdBook describes the preview.`
  Commit: `AGENT-APP-INTEGRATION.8 — retain validation failure diagnostics`

- ID: `AGENT-APP-INTEGRATION.9`
  Status: `done`
  Goal: `Verify the completed local host integration milestone.`
  Acceptance: `Run the pinned full Rust and mdBook verification after implementation. Replay the maintained host checks with the release server and confirm the launcher and MCP action census. Carry peer observations into the host record, with desktop or remote availability stated explicitly.`
  Verification: `2026-12-06. scripts/hygiene.sh --with-tests passed on Rust 1.98.0 across 29 targets with 1437 passed, zero failed and 34 ignored, including 144 pipeline and five book-example tests. scripts/book_gate.sh built and tested mdBook 0.4.40 under rustdoc 1.98.0. All three release host trials passed. The preview matched the CLI's 220 bytes over both transports and protocol revisions, and the default catalogs matched the retained pre-preview macOS package. MCP census self-tests passed with 199 MCP entries and 29 local entries. The initial restricted run denied four loopback fixtures and did not provide the process listing needed by two timeout fixtures. The native run passed all six. Follow-up .10 owns the two launcher defects the restriction exposed. The Codex peer confirmed its harness lacks a verified disposable ChatGPT Desktop profile. Kimi Desktop received no peer confirmation by closeout. Desktop UI and hosted trials remain unverified.`
  Commit: `AGENT-APP-INTEGRATION.9 — verify the local integration milestone`

- ID: `AGENT-APP-INTEGRATION.10`
  Status: `done`
  Goal: `Preserve validator diagnostics and clean up its child processes when the macOS process-listing service is unavailable.`
  Acceptance: `The ordinary validator deadline and cancellation paths keep available tool output and stop the process tree. Verify compatibility with local host and supervisor interruption.`
  Children: `AGENT-APP-INTEGRATION.10.1`, `AGENT-APP-INTEGRATION.10.2`, `AGENT-APP-INTEGRATION.10.3`

- ID: `AGENT-APP-INTEGRATION.10.1`
  Status: `done`
  Goal: `Return validator output already read when an inherited pipe stays open.`
  Acceptance: `Use a harmless shell fixture that writes to both streams and leaves an inherited pipe open. Verify the caller receives the available text within the existing wait bound and that successful and failed ordinary commands keep their output.`
  Verification: `2026-12-06. In the restricted .9 run, the local tool timeout returned an empty stdout log after the child wrote partial. The old collector sent its entire buffer only at EOF. The new collector exposes each completed read while the pipe stays open. The focused release command cargo test --release --lib downstream::bounded::tests passed all six checks. The expanded inherited-pipe test keeps both streams open, verifies complete partial and diagnostic lines within the existing wait bound, and stops its fixture. Compiling that same test with the preceding runner returned 101 and empty stdout; with this runner it returned 0. No request or report schema changes.`
  Commit: `AGENT-APP-INTEGRATION.10.1 — keep captured validator diagnostics`

- ID: `AGENT-APP-INTEGRATION.10.2`
  Status: `done`
  Goal: `Stop validator descendants on macOS when the system process-listing service is unavailable.`
  Acceptance: `Run the ordinary timeout and cancellation paths where pgrep cannot obtain the host process list. Confirm the direct tool and its harmless child exit, and preserve cleanup when the caller receives terminal or RAM supervisor interruption. Keep process ownership scoped to the current run.`
  Verification: `2026-12-06. In the restricted macOS run, pgrep exited 3 and the prior runner left one of two fixture processes alive on timeout. The native parent-PID query found the owned child; the repaired runner left zero of two alive. With 18 direct children the 16-entry buffer filled and the 32-entry retry returned all 18. The six bounded-runner checks and both stdio lifecycle tests passed in the restricted runner. Stdio cancellation on both protocol revisions stopped the shell and its child, cleared the sandbox, and allowed the same connection to generate again. Separate SIGINT and SIGTERM probes stopped the runner, tool and descendant in their original group. Other Unix systems retain pgrep. The native scan retains the existing point-in-time boundary noted in TRUST-HARDENING.21.`
  Commit: `AGENT-APP-INTEGRATION.10.2 — stop local validator descendants`

- ID: `AGENT-APP-INTEGRATION.10.3`
  Status: `done`
  Goal: `Run the post-repair local integration milestone checks.`
  Acceptance: `After both launcher repairs are committed, run the pinned full Rust and mdBook verification and replay the installed-client checks on the rebuilt release server. Record the native test result and the smaller confined-runtime checks separately.`
  Verification: `2026-12-06. The final Rust 1.98.0 verification covered all 29 targets with 1437 passed, zero failed and 34 ignored. The initial command reached its time cap after 119 of 144 pipeline cases passed. The same compiled target passed the 25 remaining cases by exact name, followed by all six later integration targets and doctests. Pinned format, lint, five executable book examples and both mdBook 0.4.40 checks passed. The release host script passed in Claude Code 2.1.335, Kimi Code 2.8.1 and Codex CLI 0.174.0. All eight focused tests also passed when pgrep could not query the host process list. The four preview paths returned the CLI's 220 RTL bytes, and default discovery matched the retained pre-preview macOS package. The MCP census passed with 199 MCP entries and 29 local entries. Desktop UI, hosted and listing trials remain deferred.`
  Commit: `AGENT-APP-INTEGRATION.10.3 — verify the launcher repairs`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `AGENT-APP-INTEGRATION.0` | `done` | The dated mdBook matrix has current primary sources and explicit gaps. |
| 2.0 | `AGENT-APP-INTEGRATION.1.0` | `done` | The current clients and missing-validator behavior establish the local baseline. |
| 2.1 | `AGENT-APP-INTEGRATION.1.1` | `done` | Claude Code installed the private package, launched the bundled binary and called generate. |
| 2.2 | `AGENT-APP-INTEGRATION.1.2` | `done` | Kimi Code reached the local stdio server and successfully called generate and validate. |
| 2.3 | `AGENT-APP-INTEGRATION.1.3` | `done` | Codex discovered the app-server tools, generated RTL and read it back by URI. |
| 3 | `AGENT-APP-INTEGRATION.2` | `done` | Verified clean native packages and documented optional validator installation. |
| 3.1 | `AGENT-APP-INTEGRATION.8` | `done` | MCP validation retains a bounded explanation after cleanup. |
| 4 | `AGENT-APP-INTEGRATION.3` | `done` | Decision 0144 scopes the private preview and names the owner's decisions. |
| 5.0 | `AGENT-APP-INTEGRATION.4.0` | `done` | The three-tool preview works over both local transports. |
| 5.1 | `AGENT-APP-INTEGRATION.4.1` | `deferred` | Revisit when a hosted user need calls for a tunnel. |
| 6 | `AGENT-APP-INTEGRATION.5` | `deferred` | Requires the owner's choice of publisher and publication route. |
| 7 | `AGENT-APP-INTEGRATION.6` | `done` | The three verified host setups share a worked generation and validation check. |
| 8 | `AGENT-APP-INTEGRATION.7` | `done` | The three local client trials have a repeatable script. |
| 9 | `AGENT-APP-INTEGRATION.9` | `done` | The pinned gates and release host trials passed. |
| 10.1 | `AGENT-APP-INTEGRATION.10.1` | `done` | Captured diagnostics survive a held pipe and the wait stays bounded. |
| 10.2 | `AGENT-APP-INTEGRATION.10.2` | `done` | macOS timeout and cancellation reap both fixture processes when pgrep is unavailable. |
| 10.3 | `AGENT-APP-INTEGRATION.10.3` | `done` | The pinned gates and local release client checks passed after both launcher repairs. |

## Decisions

- `2026-11-06`: **Local before remote.** The EDA tools already live on the user's machine.
- `2026-12-06`: Direct local MCP registration in ChatGPT Desktop expands the available installation routes. Review through the public directories remains a separate owner decision.
- `2026-12-06`: [Decision 0144](../decisions/0144-propose-a-private-rtl-generation-preview.md) defines a generation-only profile for a possible private trial. First prove it locally.
- `2026-12-06`: Keep delivery local for now. The owner delegated the operating decision and asked the agent to coordinate local client trials through ReasonBraid. A concrete hosted user need is the trigger to revisit staging.

## Open Questions

- Which Kimi web and mobile accounts can install a given personal plugin, and where does its MCP server execute? The vendor documents support by surface and leaves those details for an installation trial. The local Kimi Code CLI path is independently documented.
- Should ANVIL be offered as a public service at all? That is a question of cost, liability and identity for the owner. `.3` prepares the decision.
- Desktop experience discussed on `2026-12-06`. Reuse the local MCP server in each desktop app, including the separately documented [DeepSeek Harness desktop route](https://github.com/deepseek-ai/deepseek-harness/blob/master/docs/subsystems/mcp.md). A circuit view driven by ANVIL's design data could show a selected output's fan-in, hierarchy, registers, the exact RTL and observed validation results. [MCP Apps](https://apps.extensions.modelcontextprotocol.io/api/documents/overview.html) offers inline presentation in compatible hosts. A self-contained local HTML view gives other hosts the same circuit data. App-specific packaging, first run, update and removal should be verified in the actual desktop apps. This discussion leaves the current execution order in place.
- Visual controls discussed on `2026-12-06`. Every supported knob should have a suitable visual control and a plain-language explanation. Start with a preset, seed and circuit. Make further settings searchable and explain defaults, ranges and dependencies in place. Show which structures the generated design actually contains. Hover and keyboard focus should trace a signal, and selection should persist for inspection. Keep editing and generation responsive and verify the first-run workflow with people using the actual desktop app without the book. This is a discussion record.

## Blockers

- The local milestones are complete. A hosted user need or a publication decision can reopen the corresponding deferred leaf.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `AGENT-APP-INTEGRATION.10.3` | Full pinned Rust and mdBook verification, client replay and confined runtime checks. | 1437 Rust tests passed across 29 targets, including all 144 pipeline cases. All three live CLI clients and eight confined checks passed. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.10.2` | Restricted macOS timeout comparison, native child-list buffer probe, six bounded-runner tests, two stdio session tests, and SIGINT/SIGTERM group probes. | The original runner left a child behind. The repaired runner stopped both processes on timeout and cancellation, and both supervisor signals still stopped the whole fixture. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.10.1` | Six bounded-runner tests and the held-pipe fixture against the prior and current runners. | The prior runner lost output. The current runner returned both lines within the bound and passed the focused release checks. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.9` | Pinned Rust and mdBook, installed-client regression, both preview transports and both revisions, pre-preview release comparison, MCP census. | Rust passed 1437 tests. mdBook and all local release checks passed. Confined process handling has its own follow-up. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.7` | Repeatable Claude Code, Kimi and Codex host runs, missing-client control, and pinned mdBook. | All three verified the expected seed-42 artifact. Kimi reported missing Verilator and Codex returned the exact SystemVerilog. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.6` | Claude Code install, Kimi Code and Codex rediscovery, live local calls, pinned mdBook. | All three reached the current native build and returned the expected descriptor. Codex read the exact RTL and Kimi surfaced a missing validator. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.4.0` | Preview dispatcher and loopback-policy tests, live proof on both transports and protocol revisions, launcher census, pinned hygiene and mdBook. | All four client paths returned the expected RTL, denied out-of-scope requests and replaced the old cache entry on a new seed. Default catalogs matched the previous release. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.3` | HTTP and cache contracts, current vendor connection requirements and pricing, pinned mdBook. | The design scopes the private trial, separates the host and user identity boundaries and assigns the local and staged checks. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.8` | Focused stdio lifecycle tests, pinned hygiene and pinned mdBook. | Both protocol revisions returned early failure output in the tool entry and removed the sandbox. The existing cancellation and follow-up checks passed. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.2` | macOS arm64 and Linux GNU x86-64 clean archive installs, real macOS validator runs, incompatible-option control, and pinned mdBook. | Both installed servers initialized, and absent Verilator was explicit. The installed CLIs matched seed-42 source by SHA-256. Three real validators accepted the small book DUT. The control exposed the missing diagnostic owned by .8. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.1.3` | Installed Codex CLI configuration query, fresh app-server discovery, ephemeral generation and resource read, pinned mdBook. | 13 tools, five templates and a byte-for-byte match to the seed-42 CLI output. The book gives the desktop setup separately from observed CLI behavior. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.1.2` | Fresh Kimi Code CLI config, loopback model trial with installed and absent Verilator, and pinned mdBook. | Kimi saw all 13 tools and received the expected seed-42 descriptor. Validation reported a successful lint check and, in the isolated PATH trial, named the missing validator. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.1.1` | Marketplace staging, input failures, live Claude Code install, relocation and scripted loopback tool trial. | Version matches the bundled native binary. The relocated installation connected and returned the expected seed-42 artifact. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.1.0` | Installed client help, release packaging and live STDIO adapter catalog and ordinary validation under an empty PATH. | The known local clients can be tried separately. All five absent adapters and the declined Verilator check are explicit. |
| `2026-12-06` | `AGENT-APP-INTEGRATION.0` | Vendor setup and publication sources, installed client versions and pinned mdBook. | The host matrix distinguishes direct registration, personal plugins and public review. Kimi web MCP plugins and ChatGPT Desktop local setup are documented. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `AGENT-APP-INTEGRATION.10.3` | `AGENT-APP-INTEGRATION.10.3 — verify the launcher repairs` | Records full post-repair local verification and parks the remaining hosted and directory work. |
| `AGENT-APP-INTEGRATION.10.2` | `AGENT-APP-INTEGRATION.10.2 — stop local validator descendants` | Queries the native macOS parent PID relation for descendant cleanup. |
| `AGENT-APP-INTEGRATION.10.1` | `AGENT-APP-INTEGRATION.10.1 — keep captured validator diagnostics` | Keeps bytes received from inherited output pipes at the end of the bounded wait. |
| `AGENT-APP-INTEGRATION.9` | `AGENT-APP-INTEGRATION.9 — verify the local integration milestone` | Records pinned verification and owns the confined-validator follow-up. |
| `AGENT-APP-INTEGRATION.7` | `AGENT-APP-INTEGRATION.7 — automate the local host checks` | Adds a reusable local regression for the three clients. |
| `AGENT-APP-INTEGRATION.6` | `AGENT-APP-INTEGRATION.6 — verify the local host walkthroughs` | Adds a common worked generation checkpoint and troubleshooting. |
| `AGENT-APP-INTEGRATION.4.0` | `AGENT-APP-INTEGRATION.4.0 — add the local generation preview` | Adds the opt-in restricted profile and loopback contract. |
| `AGENT-APP-INTEGRATION.3` | `AGENT-APP-INTEGRATION.3 — define the private generation preview` | Defines the engineering scope and owner approvals for any remote rollout. |
| `AGENT-APP-INTEGRATION.8` | `AGENT-APP-INTEGRATION.8 — retain validation failure diagnostics` | Makes an ordinary validator rejection actionable from the MCP reply. |
| `AGENT-APP-INTEGRATION.2` | `AGENT-APP-INTEGRATION.2 — verify native installation` | Records the package checks, version expectations and install steps. |
| `AGENT-APP-INTEGRATION.1.3` | `AGENT-APP-INTEGRATION.1.3 — verify local Codex registration` | Records the direct Codex route and closes the local host trials. |
| `AGENT-APP-INTEGRATION.1.2` | `AGENT-APP-INTEGRATION.1.2 — verify local Kimi Code registration` | Adds the authored config and the verified local install instructions. |
| `AGENT-APP-INTEGRATION.1.1` | `AGENT-APP-INTEGRATION.1.1 — package the Claude Code marketplace` | Adds authored marketplace manifests, a staging recipe and the installed-host proof. |
| `AGENT-APP-INTEGRATION.1.0` | `AGENT-APP-INTEGRATION.1.0 — assign local host trials` | Establishes the binary and absence contract and owns each local trial. |
| `AGENT-APP-INTEGRATION.0` | `AGENT-APP-INTEGRATION.0 — verify MCP host requirements` | Owns the sourced integration matrix in the mdBook. |

## Changelog

- `2026-11-06`: Created from the owner's proposal, with requirements read from primary sources.
