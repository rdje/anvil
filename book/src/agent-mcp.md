# Driving anvil from an AI Agent (Introspection + MCP)

`anvil`'s whole reason for existing is to surface **downstream-tool bugs**
with RTL that is legal by construction. The fastest way to do that at scale is
a loop:

> generate → validate against Verilator / Yosys / iverilog → on a rejection,
> shrink `(seed, knobs)` to a minimal reproducer → file it.

This chapter is about handing that loop to an **AI agent**. `anvil` exposes a
thin, read-mostly *introspection* surface and an [MCP][mcp] server so an agent
can run the loop itself — without ever touching the deterministic generator
core.

Everything here is **opt-in and default-off**. The plain `anvil` build, and
the byte-for-byte `--artifact dut` contract, are completely unaffected. If you
never use these features, nothing changes.

> **This chapter is the tutorial.** For the precise, machine-readable contract —
> every method, parameter, result, resource, prompt, and error — see the formal
> **API Reference**: [Overview & Protocol](api-reference.md) ·
> [Tools](api-tools.md) · [Resources & Prompts](api-resources-prompts.md) ·
> [Introspection & Analysis Schemas](api-introspection.md).

[mcp]: https://modelcontextprotocol.io

## The two entry points

| Surface | What it is | Use it when |
| --- | --- | --- |
| `anvil --introspect` | A one-shot CLI flag that prints a structured JSON **introspection document** instead of SystemVerilog. | You want construction-truth for one `(seed, knobs)` from a script. |
| `anvil-mcp` | A separate binary: a small [MCP][mcp] server (JSON-RPC over **stdio** by default, or **HTTP** with `--http`) exposing tools, resources, and workflow prompts. | You want an AI agent (Claude Code, Codex, Grok Build, …) to drive the loop. |

Both read the **same facts** ANVIL already records — metrics, the effective
config, coverage. Neither computes anything new. (The full field-by-field
contract is [`docs/AGENT_INTROSPECTION_SCHEMA.md`](https://github.com/rdje/anvil/blob/main/docs/AGENT_INTROSPECTION_SCHEMA.md);
the architecture is decision record `0004`.)

## `anvil --introspect`

Add `--introspect` to a **single-artifact** run (no `--out`, `--count 1`) and
ANVIL prints a versioned JSON document describing what it built:

```bash
cargo run --release -- --seed 42 --introspect
```

```json
{
  "schema_version": "1.74",
  "anvil_version": "0.1.0",
  "lane": "dut",
  "request": {
    "seed": 42,
    "lane": "dut",
    "knobs": { "...": "the full effective Config" },
    "run_id": "494072a81212846d"
  },
  "artifact": {
    "kind": "module",
    "top": "mod_42_0000",
    "sv": { "uri": "anvil://artifact/494072a81212846d/sv", "bytes": 80383 },
    "sv_sha256": null,
    "manifest": null
  },
  "introspection": {
    "module_metrics": { "avg_fanout": "...", "gates_by_kind": { "...": "..." } },
    "coverage_readout": {
      "knob_fire_rates": {
        "flop_prob": { "attempts": 295, "fires": 36, "fire_rate": 0.122034 }
      },
      "category_fire_rates": {
        "state": { "attempts": 331, "fires": 53, "fire_rate": 0.160121 }
      },
      "gate_kind_histogram": { "and": 136, "mux": 158, "...": 0 },
      "gate_operand_count_histogram": { "2": 497, "3": 269 },
      "gate_depth_histogram": { "1": 21, "2": 26, "...": 0 }
    }
  },
  "warnings": [
    "coverage section absent: single-artifact generate, not a tool_matrix run"
  ]
}
```

Things worth knowing:

- **`run_id` is a content address.** It hashes the schema version, ANVIL
  version, lane, seed and effective knobs. Later DUT batch positions also
  include the stream index. Repeating the same inputs reproduces the address
  and document bytes.
- **The `.sv` is a pointer, not inlined.** Bulk output is fetched deliberately
  (as a resource over MCP, or just generate it directly without `--introspect`).
- **`module_metrics`** here *is* `metrics::compute(&module)` — the same metrics
  the manifest already carries — re-projected under a stable key. A `design`
  run carries `design_metrics` and a per-child `modules` list instead.
- **`coverage_readout`** (schema `1.12`) is the run's **achieved coverage** —
  per-knob and per-category empirical fire rates (`fires / attempts` over the
  construction-time rolls) plus the gate-kind / operand-arity / depth histograms.
  It is a SCHEMA-DERIVED projection of the metrics ANVIL already records (no new
  truth), and it is the **read** half of [coverage steering](#coverage-steered-generation):
  you read what was exercised, then steer the next run toward what wasn't. For a
  `design` it aggregates across all child modules. (The same readout is also
  returned standalone by the MCP [`coverage`](#tools) tool.) The `fire_rate` is
  rounded to parts-per-million so the document is byte-stable;
  `attempts`/`fires` are the exact integers.
- **The matrix-only `coverage` section is absent** for a single artifact: a lone
  module can't prove a `saw_recursive_hierarchy_*` coverage fact. That kind of
  coverage is a property of a `tool_matrix` sweep, and the document says so in
  `warnings`. (It is distinct from the per-run `coverage_readout` above.)

`--introspect` is additive: omit it and you get SystemVerilog exactly as
before.

## `anvil-mcp`: the MCP server

`anvil-mcp` is a separate binary that speaks newline-delimited JSON-RPC 2.0 on
stdio. The [installation guide](getting-started.md#install) covers source
builds, tagged packages, and optional validators. To build just the server:

<!-- book-test: skip — builds/runs the separate anvil-mcp binary (a long-lived stdio server), not the generator CLI -->
```bash
cargo build --release --bin anvil-mcp
./target/release/anvil-mcp     # reads JSON-RPC from stdin, writes responses to stdout
```

You normally don't talk to it by hand — you register it with your agent. For
example, in Claude Code:

<!-- book-test: skip — external `claude` CLI with a placeholder path; agent-setup illustration -->
```bash
claude mcp add anvil -- /path/to/anvil/target/release/anvil-mcp
```

Once connected, the agent sees three kinds of capability: **tools** (actions),
**resources** (read-only data), and **prompts** (packaged workflows).

Read `anvil://catalog/adapters` to see which optional downstream programs
the server can start. An absent program has `present: false`. If every
validator requested by `validate` is unavailable, the result has `ok: false`,
a textual `declined` reason, and the affected entries in `tools_not_run`.
[Adapter discovery](api-resources-prompts.md#static-resources-always-present)

### Install from a private Claude Code marketplace

Use a Bash-compatible shell from the ANVIL checkout with Python 3.9 or later
and Claude Code available. The staging script bundles the native build and
sets the plugin version from the bundled server. The commands keep the
marketplace and the trial's Claude settings under `.cache/scratch/`.

<!-- book-test: skip — installs a local package in the external Claude Code client -->
```bash
cargo build --release --locked --bin anvil-mcp
anvil_marketplace=$(python3 scripts/stage_claude_marketplace.py)
anvil_checkout=$(pwd)
export CLAUDE_CONFIG_DIR="$anvil_checkout/${anvil_marketplace%/marketplace}/client"
claude plugin validate "$anvil_checkout/$anvil_marketplace"
claude plugin marketplace add "$anvil_checkout/$anvil_marketplace"
claude plugin install anvil@anvil-local
claude mcp list
```

`claude mcp list` should show `plugin:anvil:anvil` as connected. Start
`claude` in the same shell for the [generation check](#verify-a-local-connection).

For a prebuilt native executable inside the checkout, pass its
repository-relative path to `stage_claude_marketplace.py --binary`.
Run the staging and registration steps again after moving the checkout.
On macOS, Claude Code 2.1.335 installed the trial from a path with spaces
and invoked `generate` over the real stdio connection. The call was driven
by scripted Messages responses on loopback. [Claude Code marketplace setup](https://code.claude.com/docs/en/plugins/create-marketplace)

### Set up Kimi Code

Put `anvil-mcp` on the PATH that Kimi Code inherits. Add the `anvil` entry
from `integrations/kimi/mcp.json` under `mcpServers` in your user
`~/.kimi-code/mcp.json` or workspace `.kimi-code/mcp.json`. Merge the
entry if the file already exists. Kimi Code asks you to trust a workspace
before enabling its local stdio servers. Start a new session after editing
the configuration and use `/mcp` to see the registered servers and tools.
[Kimi Code MCP setup](https://www.kimi.com/code/docs/en/kimi-code-cli/customization/mcp)

To try it with fresh settings, run these commands from the ANVIL checkout
in a Bash-compatible shell. The profile lives inside the checkout.

<!-- book-test: skip — launches the external Kimi Code CLI with a fresh local profile -->
```bash
cargo build --release --locked --bin anvil-mcp
mkdir -p .cache/scratch/agent-app-integration/kimi
anvil_kimi_profile=$(mktemp -d "$PWD/.cache/scratch/agent-app-integration/kimi/profile.XXXXXX")
cp integrations/kimi/mcp.json "$anvil_kimi_profile/mcp.json"
KIMI_CODE_HOME="$anvil_kimi_profile" PATH="$PWD/target/release:$PATH" kimi
```

Set up a model provider in that profile with `/login` or `/provider`.
Approve `mcp__anvil__generate` if prompted during the
[generation check](#verify-a-local-connection).
[Kimi Code provider setup](https://www.kimi.com/code/docs/en/kimi-code-cli/configuration/providers.html)

On macOS, Kimi Code CLI 2.8.1 discovered all 13 ANVIL tools and called
the real stdio server with a clean profile and scripted Messages
responses on loopback. It returned the expected seed-42 descriptor
and reported a successful Verilator check. With Verilator removed
from the server process's PATH, the client returned the declined
validation. Kimi Code Desktop uses the same config format according
to its guide. [Kimi Code Desktop settings](https://www.kimi.com/code/docs/en/kimi-code-desktop/settings-and-extensions.html)

### Set up Codex and ChatGPT Desktop

From the ANVIL checkout, build the release server and start Codex with an
invocation-scoped stdio entry. The command looks up the binary on PATH.
In Codex, use `/mcp` to see the connection before running the
[generation check](#verify-a-local-connection).

<!-- book-test: skip — launches the external Codex CLI with a local MCP registration -->
```bash
cargo build --release --locked --bin anvil-mcp
PATH="$PWD/target/release:$PATH" codex -c 'mcp_servers.anvil.command="anvil-mcp"'
```

For regular use, install the executable on the host's PATH and add
the table below to your Codex config. A trusted project can also keep
the table in `.codex/config.toml`.

```toml
[mcp_servers.anvil]
command = "anvil-mcp"
```

In ChatGPT Desktop, open **Settings → MCP servers**, add a server
named `anvil`, choose **STDIO**, and enter the installed executable as
the command. Use the executable's full path if the desktop app has a
different PATH from your shell. Open a local thread and use `/mcp` to see
available servers. The desktop app and CLI share MCP settings when they
use the same Codex host. [OpenAI's MCP setup guide](https://learn.chatgpt.com/docs/extend/mcp)

On macOS, Codex CLI 0.174.0 loaded the invocation-scoped stdio entry.
Its app-server listed all 13 tools and five resource templates, called
`generate` for seed `42`, and read the returned SystemVerilog URI.
The source matched the generator CLI output byte for byte. This trial
covered the local app-server protocol. The Desktop walkthrough follows
the vendor guide and awaits a desktop UI trial.

### Verify a local connection

After starting the client with its local ANVIL connection, send this prompt.

> Call ANVIL's generate tool with seed 42 and default DUT settings.
> Return the run ID and its SystemVerilog resource URI.

The expected run ID is `494072a81212846d`, and the resource URI is
`anvil://artifact/494072a81212846d/sv`. The generation call uses the
local binary. The interactive chat still needs a working model provider.
In a client that supports MCP resource reads, read the URI in the same
connection. Codex's app-server trial read an exact match to the
generator CLI's seed-42 output.

If the server does not appear, check the binary path and the profile or
workspace from the setup steps. Claude Code reports the connection under
the installed plugin, and Kimi Code or Codex reports the local `anvil`
entry under `/mcp`. Restart the client after editing its saved config.

To check a local validator, ask to validate seed `42` with Verilator.
An installed validator returns a tool verdict. A missing executable
appears in `tools_not_run`; with no runnable validator the reply
also gives a `declined` reason. Install the named validator and restart
the client with the executable on its PATH before retrying.
[Validation report](api-tools.md#validate)

### Repeat the host checks

After updating a client or rebuilding ANVIL, run the regression check from
the checkout. It needs the local release binaries, Python 3.9 or later,
and the selected clients on PATH.

<!-- book-test: skip — uses locally installed agent clients and a loopback model fixture -->
```bash
cargo build --release --locked --bin anvil --bin anvil-mcp
python3 scripts/check_local_mcp_hosts.py
python3 scripts/check_local_mcp_hosts.py --host kimi
```

The script uses fresh profiles under `.cache/scratch/`. It installs
the Claude Code marketplace, checks Kimi's missing-validator response,
and reads the Codex artifact through its app-server. Claude Code and
Kimi use scripted model responses on loopback. The script prints the
client version and verifies the seed-42 descriptor.

For a desktop UI check, use the app's local connection settings and repeat
the [generation check](#verify-a-local-connection). Record the app version,
connection status, and returned run ID. On December 6, 2026 the three
CLI checks passed again with the validator launcher repairs. The pinned
Rust suite passed 1,437 tests, and mdBook built and tested. The desktop
setup steps follow vendor documentation. Verification in the desktop UI
is pending.

### MCP host requirements

Primary sources checked on **2026-12-06**. The project starts with local
registration and installation tests. Directory publication is tracked
separately and requires the project owner's approval.

| Host | Connection and setup | Credentials and tool discovery |
| --- | --- | --- |
| ChatGPT Desktop | In **Settings → MCP servers**, add a local STDIO command or a Streamable HTTP URL. Select a local thread to use a local server. | HTTP supports bearer credentials and OAuth. Check the workspace's MCP controls and `/mcp` availability. [ChatGPT and Codex setup](https://learn.chatgpt.com/docs/extend/mcp) |
| ChatGPT web and hosted Work | Connect a Streamable HTTP endpoint from Plugins. Secure MCP Tunnel supports private development connections to a local stdio or HTTP server. A published remote MCP plugin needs a public HTTPS endpoint. | Set up the endpoint's advertised authentication and review the tools shown in the plugin. Verify local and cloud executor access separately. [Connect and test](https://developers.openai.com/plugins/deploy/connect-chatgpt) [Local and cloud setup](https://learn.chatgpt.com/docs/extend/mcp) |
| Codex CLI and IDE | Run `codex mcp add` or add an `mcp_servers` table in `config.toml`. A trusted project can use `.codex/config.toml`. A local marketplace can distribute a plugin. | Local stdio launches the configured command. Streamable HTTP supports bearer tokens and OAuth. Project and organization controls apply. Codex defaults tool calls to 60 seconds and supports a per-server `tool_timeout_sec`. [MCP configuration](https://learn.chatgpt.com/docs/extend/mcp) [Plugin packaging](https://developers.openai.com/plugins/build/plugins) |
| Claude Code | Register the binary with `claude mcp add` or use `.mcp.json`. Plugins can declare MCP servers and install through a private marketplace. Claude Code documents stdio, Streamable HTTP, legacy SSE and WebSocket. | Remote HTTP supports OAuth and configured headers. WebSocket uses headers. Project-scope servers require workspace approval. [MCP setup](https://code.claude.com/docs/en/mcp) [Create a marketplace](https://code.claude.com/docs/en/plugins/create-marketplace) |
| Claude web, mobile, Desktop and Cowork | Add a custom remote connector through Claude's connector settings. Anthropic's cloud reaches the endpoint. Claude Desktop also installs local `.mcpb` extensions, and a plugin with local MCP can run in Cowork and Claude Code. | Custom remote connectors can use OAuth or configured request headers where the host permits them. Directory rules for authenticated remote connectors require OAuth 2.0. [Remote connectors](https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp) [Connector settings](https://support.claude.com/en/articles/11176164-use-connectors-to-extend-claude-s-capabilities) [Local and remote surfaces](https://support.claude.com/en/articles/11725091-when-to-use-desktop-and-web-connectors) |
| Kimi Code CLI and Kimi Code Desktop | Register local stdio, HTTP or legacy SSE in `.kimi-code/mcp.json` or the user `mcp.json`. The CLI also offers `/mcp-config`. The desktop application reads the same configuration. | Remote entries support headers, a bearer token from an environment variable or interactive OAuth. Project stdio requires workspace trust. New sessions load config changes. [CLI MCP](https://www.kimi.com/code/docs/en/kimi-code-cli/customization/mcp) [Desktop settings](https://www.kimi.com/code/docs/en/kimi-code-desktop/settings-and-extensions.html) |
| Kimi web, mobile and Kimi Work | The web app supports MCP and skills in plugins. Kimi lists plugin use on web, mobile and Work, with availability varying by surface. In Kimi Work, Plugin Builder imports an MCP service or plugin into the Personal catalog. | Some plugins prompt for OAuth. The reviewed web and mobile guides establish plugin use. They leave the execution location of arbitrary stdio entries unspecified. [Plugin overview](https://www.kimi.com/en/help/plugins-and-skills/overview) [Kimi plugin surfaces](https://www.kimi.com/features/plugins) [Create a personal plugin](https://www.kimi.com/en/help/plugins-and-skills/create) |
| Grok Build (formerly Cursor) | In the Agents Window, set up stdio, Streamable HTTP or SSE through Customize or `.cursor/mcp.json`. The Terminal UI supports its own config and reads the project JSON for compatibility. Hosted agents use their configured servers. | HTTP supports OAuth and configured headers. Team policy controls availability. Local registration and private marketplaces support a rollout within a team. [Product announcement](https://forum.cursor.com/t/cursor-is-now-grok-build/179623) [MCP setup](https://docs.grok.com/build/agents-window/mcp) [Plugins](https://docs.grok.com/build/agents-window/plugins) |

#### Directory review requirements

| Route | Requirements and known limits |
| --- | --- |
| OpenAI remote MCP plugin | Submit a plugin ZIP with a verified developer or business identity. The portal verifies the HTTPS domain and scans the actual tool descriptors, schemas and annotations. Unauthenticated and OAuth connections have portal flows. API-key submissions require contacting OpenAI. Prepare publisher site and support information, privacy and terms URLs, five positive and three negative review cases, a walkthrough video and reviewer access when sign-in is required. [Submission](https://developers.openai.com/plugins/deploy/submission) [MCP review](https://developers.openai.com/plugins/deploy/app-review) |
| OpenAI desktop-only MCP plugin | Directory submission of a local MCP package requires partner allowlisting and the standard publisher verification. The plugin uses an stdio `mcp.json` entry and is installed through the ChatGPT desktop app for local threads. [Desktop-only submissions](https://developers.openai.com/plugins/deploy/desktop-only) |
| Anthropic directory | Developers on paid plans can submit a remote connector or a GitHub-hosted plugin through the developer portal. Claude Desktop also documents a dedicated extension submission form. The software policy calls for verified contact and support, working examples, testing access where applicable, privacy information for data or remote services, agreed terms and accurate tool titles and annotations, including `readOnlyHint` and `destructiveHint`. [Developer portal](https://claude.com/changelog/claude-directory-submission-portal) [Desktop extensions](https://support.claude.com/en/articles/10949351-getting-started-with-local-mcp-servers-on-claude-desktop) [Directory policy](https://support.claude.com/en/articles/13145358-anthropic-software-directory-policy) |
| Kimi marketplace | Create and test a personal plugin, submit it from its details page and give a contact email. Moonshot reviews the plugin and its tests. The public instructions leave a detailed publisher checklist and mandatory MCP tool metadata unspecified. [Kimi publication process](https://www.kimi.com/en/help/plugins-and-skills/publish) |
| Grok Build Marketplace | Public plugins are open source and pass a curated review. Updates are reviewed as well. The vendor leaves a detailed publisher legal checklist unspecified in the reviewed pages. [Marketplace security and review](https://docs.grok.com/build/agents-window/help/security-and-privacy/marketplace-security) |

Before an installation or submission trial, re-read the linked setup and
review pages for that host. Record the date, the client version, and any
changed transport, authentication, required metadata or review fields.

#### Try the generation preview locally

Start `anvil-mcp --generation-preview` for stdio, or run the preview
on the local HTTP endpoint below. The profile exposes `generate`,
`introspect`, and `analyze` with the fixed settings used by the
[first module example](getting-started.md#your-first-module).

<!-- book-test: skip — launches the local HTTP MCP server -->
```bash
./target/release/anvil-mcp --generation-preview --http 8765
```

Send `{"seed":42}` to `generate`. Its run ID is `288e217dd898290b`
and its `sv` resource contains the example module. Call `introspect`
with the same seed for construction facts. For a structural query,
call `analyze` with `{"seed":42,"query":"output_support","target":"o_0"}`.
`tools/list` reports the other supported queries. A successful call for
a new seed replaces the previous artifact and its analyses in the cache.

The HTTP preview binds to loopback. Its cache is scoped to the process.
The planned private tunnel trial requires an approved tester and a worker
isolated from the regular server. A later multi-user preview would authenticate
each user and give them a separate worker.

### Transports: stdio (default) and HTTP

`anvil-mcp` speaks the same JSON-RPC protocol over two transports:

- **stdio** (the default) — newline-delimited JSON-RPC on stdin/stdout, the
  transport local hosts use when they launch the binary.
- **HTTP** (opt-in, `--http <addr>`) — one JSON-RPC request per HTTP `POST`,
  for agents or scripts that prefer a socket. Current clients use `/mcp`
  and send routing headers to the shared dispatcher.
  [Streamable HTTP request example](api-reference.md#transports)

`<addr>` is either a **bare port** — which binds loopback (`127.0.0.1:<port>`),
the safe default — or a full `IP:PORT`:

<!-- book-test: skip — starts the long-lived anvil-mcp HTTP server, not the generator CLI -->
```bash
cargo build --release --bin anvil-mcp
./target/release/anvil-mcp --http 8765        # binds 127.0.0.1:8765 (loopback)
```

Then POST JSON-RPC to it — each call is one request:

<!-- book-test: skip — talks to a running anvil-mcp HTTP server over the network -->
```bash
curl -s -X POST http://127.0.0.1:8765/ \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

#### Who the HTTP transport will talk to

The controlled tools run real downstream programs, and loopback is not private:
a web page open in your own browser can send requests to `127.0.0.1`. So the
transport checks who is asking before it reads the body:

| The request has | Answer | Why |
| --- | --- | --- |
| An `Origin` that is not this machine, such as `https://evil.example` or `null` | `403` | A page on another site is asking. |
| A `Host` that is not loopback, on a loopback bind | `403` | DNS rebinding: an attacker's domain made to resolve to `127.0.0.1`. |
| A `Content-Type` other than `application/json` | `415` | `text/plain` is how a browser posts cross-site with no preflight. |
| No token, or the wrong one, when a token is set | `401` | |
| Over 64 KiB of headers | `431` | One header line could otherwise grow without limit. |

A client that is not a browser sends no `Origin`, so scripts and agents only need
the `Content-Type` shown above. A page served from this machine, such as
`http://localhost:3000`, is still allowed.

**Files.** Over HTTP, `coverage_gaps` refuses `report_path`, since a network client
does not get to name files on this machine, so pass the report inline as `report`.
Over stdio, `report_path` must name a file called `tool_matrix_report.json`. Before
this rule it would open any path, and its error said whether the file existed.

**Beyond this machine.** A non-loopback address is refused at startup unless a token
is set. Read from the environment, it stays out of the process list:

<!-- book-test: skip — starts the long-lived anvil-mcp HTTP server, not the generator CLI -->
```bash
ANVIL_MCP_TOKEN=change-me ./target/release/anvil-mcp --http 0.0.0.0:8765
curl -s -X POST http://server:8765/ \
  -H 'Authorization: Bearer change-me' \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}'
```

This transport does not encrypt anything, including the token, so put TLS in front
of it on any network you do not fully trust.

**What this does not cover:**

- Any process on this machine can reach a loopback port. Set a token if you share
  the machine.
- HTTP serves up to four connections. During an active workload, use another
  connection to list tools or read a cached artifact. Retry a competing workload
  after the first completes. [Connection limits and busy responses](api-reference.md#transports)
- Application deadlines apply on both transports. A downstream program can
  use only the remaining request time, up to its configured limit. `hunt`
  accepts 1–256 seeds and defaults to 16. [Application deadlines](api-reference.md#application-deadlines)

The per-call guardrails (fixed allow-list, sandboxed temp dir, RAM guard, audit log)
apply on both transports.

### Tools

Stdio and HTTP accept current stateless requests and legacy initialization.
[Protocol version and discovery](api-reference.md#lifecycle-methods)

Stdio clients can request progress with a token and cancel an active tool
by its request ID while validation is running.
[Stdio progress and cancellation](api-reference.md#stdio-progress-and-cancellation)

Current HTTP clients can use the same progress token to receive a response
stream. Closing the stream cancels its request.
[HTTP event streams](api-reference.md#http-event-streams)

`tools/list` supplies display titles, annotations and output schemas. Tool
results provide `structuredContent` alongside their JSON text block.
[API response examples](api-reference.md#the-error-model)

```text
generate · generate_batch · matrix_plan · matrix_run · introspect · analyze · coverage · dump_config · coverage_gaps · validate · minimize · hunt · divergence
```

| Tool | Pure? | What it does |
| --- | --- | --- |
| `generate` | ✅ pure | Build the `(seed, config)` artifact for a `lane` (default `dut`), cache it, return its `run_id` + resource URIs. Set `trace` to include a [bounded generation trace](api-tools.md#generation-trace). |
| `generate_batch` | ✅ pure | Advance one seeded DUT stream and return up to eight artifacts in order. [Batch generation](api-tools.md#generate_batch) |
| `matrix_plan` | ✅ pure | Preview the selected matrix's scenarios and effective unit count. [Matrix plan](api-tools.md#matrix_plan) |
| `matrix_run` | controlled | Validate a default or focused matrix of up to 32 units and return its report. [Matrix execution](api-tools.md#matrix_run) |
| `introspect` | ✅ pure | Return the versioned introspection document (config echo + metrics + the `coverage_readout`) for that `lane`. |
| `analyze` | ✅ pure | Answer a derived-**relation** query over the DUT `(seed, config)` IR by pure graph traversal — the fourteen `query` kinds are listed under [Derived-relation queries](#derived-relation-queries-analyze). Relations, not behaviour. |
| `coverage` | ✅ pure | Return the DUT `(seed, config)` run's **achieved-coverage readout** — per-knob **and** per-category empirical fire rates (`fires / attempts`) plus the gate-kind / operand-arity / depth histograms (for a hierarchy design, aggregated across child modules). The **read** half of [coverage steering](#coverage-steered-generation): read what was exercised, then steer the next run. SCHEMA-DERIVED from the metrics ANVIL already records — no new truth, no tool spawn. The same readout is also embedded in `introspect`'s `coverage_readout`. |
| `dump_config` | ✅ pure | Return the effective `Config` after validation. |
| `coverage_gaps` | ✅ pure | Project the already-computed `coverage_gaps` out of a recorded `tool_matrix_report.json` (inline `report` **or** `report_path`) — *what is not yet exercised* — so the agent can steer generation at the dark surfaces. Read-only: no generation, no tool spawn, no recompute. |
| `validate` | controlled | Generate into a sandboxed temp dir and run the selected vetted tools (<!--enum:adapter-ids-->`verilator` / `yosys` / `iverilog` / `sv2v` / `slang`<!--/enum:adapter-ids-->); return per-tool reports + an overall verdict. |
| `minimize` | controlled | Delta-debug a failing `(seed, config)` to a smaller reproducer, using `validate` as the failure oracle. |
| `hunt` | controlled | The **turnkey loop**: fuzz a deterministic seed sweep (`seed` .. `seed + seeds`), run the vetted tools on each artifact, detect any reject/warning (and, with `diff_sim`, a cross-simulator trace mismatch; and, with `divergence`, a cross-*tool* acceptance disagreement), auto-`minimize` each failure, and return a structured `HuntReport` (per-seed `verdicts` + `failures` + `summary`). A thin shim over `validate`/`minimize` — no detector or minimizer of its own. Each failing `run_id` is cached, so `anvil://artifact/<run_id>/{sv,introspection}` resolve for the reproducer. Also available as the `anvil hunt` CLI subcommand (the same `hunt::run` over the command line, where `--out` drops an on-disk reproducer bundle per finding instead — see the User Guide). |
| `divergence` | controlled | **Acceptance-divergence detector**: generate the `(seed, config)` artifact, run the selected vetted tools on it, and classify whether they **disagree** on its legality — one accepts while another warns or rejects. On legal-by-construction RTL every such disagreement is a real downstream-tool bug. Returns a `DivergenceReport` with per-tool verdicts and classified disagreements such as `accept_reject`. A timeout stays in the corresponding tool verdict, outside the disagreement groups. The complement of `diff_sim`'s cross-*simulator* **trace** axis — this is the cross-*tool* **acceptance** axis. `yosys_mode = both` contributes two labelled verdicts, so a without-abc-vs-with-abc disagreement is itself a divergence. Each divergent `run_id` is cached, so `anvil://artifact/<run_id>/{sv,introspection}` resolve. A single-`(seed, config)` shim over the same detector the `hunt` `divergence` axis uses — to sweep many seeds, call `hunt` with `divergence: true`. |

The eight **pure** tools are read-only: no generation side effects, no shell, no
external tools. (`coverage_gaps` may read a report file you point it at, but it
*runs* nothing — it relays the gap list `tool_matrix` already computed, so the
two can never drift; `analyze` and `coverage` only project the IR / metrics the
generator already produced — relations and counts, never a behavioural
simulation.) The five *controlled*
tools (`validate`, `matrix_run`, `minimize`, `hunt`, and `divergence`)
run real downstream tools through ANVIL's
existing hardened invocations:

- a **fixed allow-list** of tool names (`verilator`, `yosys`, `iverilog`,
  `sv2v`, `slang`) — an unknown name is a clean error, never a spawn. (`sv2v`
  is the first adapter added beyond the three originals: an `sv2v`
  SystemVerilog→Verilog-2005 **transpile** accept/reject column — a clean
  transpile accepts, a non-zero exit or a warning is a finding. `slang` is the
  second, and the first **fact-bearing** adapter: a strict, fast, independent
  SystemVerilog elaborator — a clean elaboration accepts, a warning/reject is a
  finding — that *additionally* projects a SCHEMA-DERIVED `--ast-json` view of
  the top's ports + child instances (the optional `extract_facts` hook;
  `supports_facts = true` in the catalog). Both are absent on
  most hosts today, so selecting them is a friendly no-op until the binary is on
  `PATH`; the adapter catalog's `present` field tells you which tools are
  installed.) That allow-list is **derived** from the closed adapter registry
  wherever the API states it — the `tools` argument's JSON-schema `enum` on all
  four controlled tools, the unknown-tool error, `validate`'s description, and
  the server `instructions` — so the API can never advertise fewer tools than it
  accepts (`SHADOW-ENUMERATION-SWEEP.6`; before that leaf the `instructions`
  named three adapters and `validate`'s description four, against a registry of
  five). Registering an adapter is the only edit a new tool needs;
- a **sandboxed** per-run temp directory (the agent never supplies a path);
- the **RAM guard** declines to start more work under memory pressure;
- **no arbitrary shell** is ever exposed;
- every call is **audit-logged** with its reproducible `(run_id, seed)` and the
  exact command line (see the `anvil://audit/log` resource).

`minimize` searches only the **input** `(seed, knobs)` space and holds the seed
fixed — it never mutates or "repairs" emitted RTL. That would violate
valid-by-construction; ANVIL stays the source of truth.

The `divergence` detector also has a **tool-version-vs-version** axis (one
allow-listed tool *kind*, two caller-supplied binaries — e.g. `verilator-5.046`
vs `verilator-4.228` — classified `version_mismatch`). That axis is a **library
surface only** and is deliberately **not** exposed over MCP or the CLI: an
allow-listed kind paired with an *arbitrary caller-supplied binary path* is a
larger trust surface than the fixed-binary controlled tools (decision `0004`),
so exposing it would need its own trust-boundary design (an operator-configured
version-binary registry, never an agent-supplied path). The agent-facing
`divergence` tool runs the fixed allow-list, same as `validate`.

### Resources

Static catalogs, the audit log, and the cached artifacts:

```text
anvil://catalog/knobs          the default Config (the knob taxonomy)
anvil://catalog/lanes          the artifact lanes (dut / microdesign / frontend)
anvil://catalog/adapters       the downstream adapter catalog (id/binary/present/supports_facts)
anvil://catalog/presets        the --profile preset registry (name/description/overrides)
anvil://catalog/knob-schema    the per-knob catalog (name/group/type/default/validation/cli_flag/config_only)
anvil://catalog/matrix-gates    the matrix gate catalog (flag/scenario set/unit floor)
anvil://audit/log              the audit trail of completed controlled calls
anvil://artifact/<run_id>/sv               the emitted SystemVerilog
anvil://artifact/<run_id>/introspection    the introspection document
anvil://artifact/<run_id>/manifest         the lane's expected-facts manifest (microdesign / frontend)
anvil://artifact/<run_id>/include/anvil_dut_assign.svh    the companion header for DUTs that use it
anvil://artifact/<run_id>/analysis/<query> a derived-relation analysis (output_support / input_reach / flop_reset_provenance / module_reachability / flop_dependencies / memory_provenance / fsm_provenance / node_drivers / node_readers / instance_provenance / instance_input_bindings / longest_path / node_reach / reach_path)
```

`resources/templates/list` advertises the five artifact URI patterns.
`resources/list` returns the concrete URIs available to read. Analysis
resources serve the latest result per artifact and query. The batch cache
holds the latest completed batch. [Resource discovery](api-resources-prompts.md#resources)

### Derived-relation queries: `analyze`

`analyze` answers *what does this output structurally depend on?* over the DUT
IR — a **relation**, derived by pure graph traversal, never a behavioural
simulation (anvil has no shadow simulator by doctrine).

**The fourteen query kinds:**

- `query` = `output_support` (the default): each target's transitive
  combinational fan-in **support cone** (*what does this output depend on?*).
- `query` = `input_reach`: the **dual fan-out** (*what does this source
  reach?*).
- `query` = `flop_reset_provenance`: per-flop **reset/data provenance** (*is
  this register reset-defined, and how is its next state built?*).
- `query` = `module_reachability`: which modules in a design are **reachable**
  from the top via the instance graph (*what's in this design's module tree, and
  what's dead?*).
- `query` = `flop_dependencies`: the **register-to-register dependency graph**
  (*how do this module's registers feed each other?*).
- `query` = `memory_provenance`: per inferrable memory its shape + the **support
  cone of each of its four ports** (*what drives this memory's read/write
  address, write data, and write enable?*).
- `query` = `fsm_provenance`: per generated-encoding FSM its shape + the
  **support cone of its transition-select `sel` input** (*what drives this FSM's
  state machine?*).
- `query` = `node_drivers`: per IR node its **immediate (1-hop) driver
  adjacency** — kind, width, gate op, and its direct operand drivers in operand
  order (*what immediately drives this node, and what op is it?*).
- `query` = `node_readers`: the **exact transpose** — per IR node its immediate
  (1-hop) **readers** (the nodes that read it), in ascending node-id order
  (*what immediately reads this node?*).
- `query` = `instance_provenance` (design-only): for each child instance in the
  top, its module/role + the **support cone of each child output port built
  inside the child module's graph** (*what, inside this child, drives each of
  its outputs?*) — the only query that crosses the module boundary.
- `query` = `instance_input_bindings`: the **parent-side dual** — for each child
  instance, the **parent node driving each child input port** (*what does the
  parent feed each of this child's inputs?*), so chaining it with
  `instance_provenance` traces a parent signal across the module boundary.
- `query` = `longest_path`: for a target (an output port / `"flop:<id>"`), one
  representative **longest combinational fan-in path** — the ordered chain of
  interior gates (each with its op) realizing `output_support`'s scalar
  `cone_depth`, ending at a boundary leaf (*show me the deepest dependency
  chain, gate by gate*); the witness for the scalar `cone_depth`, structural
  gate-depth not timing.
- `query` = `node_reach`: for a node (`"node:<id>"`), its **transitive
  combinational fan-OUT** through output ports and flop data or enable cones (*what
  does this node ultimately drive?*); the transitive complement to
  `node_readers` and the node-addressed generalization of `input_reach`.
- `query` = `reach_path`: for a node (`"node:<id>"`), one representative
  **longest combinational fan-OUT path** — the ordered gate chain from the node
  to a boundary sink (an output port / `"flop:<id>"`) (*show me the deepest
  thing this node drives, gate by gate*); the **forward complement to
  `longest_path`** and the **path-witness for `node_reach`** (`node_reach` =
  which sinks, `reach_path` = the longest chain to one), structural gate-depth
  not timing.

The first query kind, `output_support` (the default), returns each target's
transitive **combinational fan-in support cone**:

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "output_support", "target": "o_0" } }
```

A reply (a `DerivedAnalysisDocument` — the same envelope as `introspect`, with an
`analysis` payload):

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "analysis": {
    "query": "output_support",
    "results": [
      {
        "target": "o_0",
        "support_inputs": ["i_1"],
        "support_flops": [],
        "support_instance_outputs": [],
        "cone_nodes": 3,
        "cone_depth": 2
      }
    ]
  }
}
```

- `target` addresses an **output port name**, or a flop's `D` input as
  `"flop:<id>"`; omit it to get a cone for **every** output.
- `support_inputs` / `support_flops` / `support_instance_outputs` are the
  combinational support **leaves** the target depends on. A flop `Q` is a
  register boundary (the cone stops there; query `"flop:<id>"` for what feeds its
  `D`); a child-instance output stops at the instance boundary.
- `cone_nodes` is the number of distinct fan-in nodes; `cone_depth` is the
  combinational gate depth.
- An unknown `query` or `target` is rejected with JSON-RPC `-32602`.

The result is cached and also served as the
`anvil://artifact/<run_id>/analysis/output_support` resource. Every field is a
pure projection of the IR the generator already built — no new computed truth
(the `SCHEMA-DERIVED` invariant).

#### `input_reach` — the dual fan-out

The second query kind, `input_reach`, is the **transpose** of `output_support`:
instead of *what does this output depend on?* it answers *what does this source
reach?* The `target` is a **source** — an input port name, a flop `Q` as
`"flop:<id>"`, or a child-instance output `"<instance>.<port>"` (omit for every
source):

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "input_reach", "target": "i_1" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "analysis": {
    "query": "input_reach",
    "reach_results": [
      {
        "target": "i_1",
        "reaches_outputs": ["o_0"],
        "reaches_flops": [],
        "fanout_targets": 1
      }
    ]
  }
}
```

- The payload is a separate `reach_results` array (not `results`), so an
  `output_support` reply is byte-identical to before the `1.4 → 1.5` bump — the
  `reach_results` key is simply absent there.
- `reaches_outputs` / `reaches_flops` are the outputs and flop `D`-cones the
  source reaches; `fanout_targets` is their total. It is computed by **inverting**
  the support cones, so a source reaches a target exactly when that target's
  support cone lists it — `output_support` and `input_reach` cannot drift.
- `"flop:<id>"` as a *source* is the flop's **Q** (its fan-out); as an
  `output_support` *target* it is the flop's **D** cone. Same register boundary,
  opposite direction — the `query` kind chooses.
- Served as `anvil://artifact/<run_id>/analysis/input_reach`; unknown source →
  `-32602`.

#### `flop_reset_provenance` — per-flop reset/data provenance

The third query kind, `flop_reset_provenance`, answers *is each flop
reset-defined or data-driven, and how is its next state built?* It is a direct
projection of each `Flop` — no graph walk. The `target` is `"flop:<id>"` (omit
for every flop):

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "flop_reset_provenance" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "analysis": {
    "query": "flop_reset_provenance",
    "flop_provenance": [
      {
        "flop": 0,
        "width": 8,
        "has_reset": true,
        "reset_kind": "async",
        "reset_value": "0",
        "default_behavior": "zero",
        "mux_kind": "one_hot",
        "mux_arms": 2,
        "has_d": true
      }
    ]
  }
}
```

- The payload is a third `flop_provenance` array (not `results` / `reach_results`),
  again `skip_serializing_if`, so `output_support` / `input_reach` replies stay
  byte-identical across the `1.5 → 1.6` bump.
- `reset_kind` is `none` / `sync` / `async`; `default_behavior` is `zero`
  (load 0 when no select asserted) or `hold` (keep `Q`); `mux_kind` is `none` /
  `one_hot` / `encoded` with `mux_arms` the arm count; `reset_value` is the reset
  value as a **decimal string** (exact for 128-bit values).
- An ordinary flop selected by `flop_resetless_prob` reports
  `reset_kind: "none"` and `has_reset: false`. Pass the same effective Config
  to `generate` and `analyze` to inspect the emitted flop's provenance.
- An explicitly enabled flop includes the condition's `enable_node`. The
  `output_support` query for its `flop:<id>` target includes both the data
  and enable cones. Set `flop_enable_prob` in the same full config used
  for `generate` and `analyze` to query an enabled generated DUT.
- Served as `anvil://artifact/<run_id>/analysis/flop_reset_provenance`; an unknown
  `"flop:<id>"` → `-32602`. A flopless module yields an empty result (no flops to
  report), not an error.

#### `module_reachability` — which modules are reachable from the top

The fourth query kind, `module_reachability`, answers *which modules in a design
are reachable from `design.top` via the instance graph, and how does each one sit
in it?* It is a pure min-depth BFS over `Design.modules` + the
`Module.instances[].module` edges — no gate-graph walk. The `target` is a **module
name** (omit for every module). It is most useful on a hierarchy design (a single
combinational/sequential DUT is one module, reported as a trivial root at depth 0).
`config` is the full effective `Config` (from `dump_config`); the hierarchy knobs
shown are what make the artifact a design:

```json
{ "name": "analyze", "arguments": { "seed": 42, "config": { "hierarchy_depth": 1, "num_leaf_modules": 2, "num_child_instances": 2 }, "query": "module_reachability" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 42, "run_id": "…" },
  "artifact": { "kind": "design", "top": "top" },
  "analysis": {
    "query": "module_reachability",
    "module_reachability": [
      { "module": "child_a", "reachable": true, "depth": 1, "instantiates": [], "instance_count": 0 },
      { "module": "child_b", "reachable": true, "depth": 1, "instantiates": [], "instance_count": 0 },
      { "module": "top", "reachable": true, "depth": 0, "instantiates": ["child_a", "child_b"], "instance_count": 2 }
    ]
  }
}
```

(module names illustrative.)

For arrayed DUT children, use the logical instance names in analysis
queries. The introspection resource's per-module
`instance_array_elements` maps them to indexed HDL names. See
[Emitted instance arrays](api-introspection.md#emitted-instance-arrays-schema-149).

To package a DUT design as a single file, set `group_design_modules`
in the config. Both `generate` and introspection report the relative
save path. See [Grouped design files](hierarchy.md#grouped-design-files).

Set `no_port_module` in the hierarchy config to add `u_no_ports` to the
top. The `instance_input_bindings` and `instance_provenance` queries show
its `no_port_child` role and empty binding and support lists. See
[Portless children](hierarchy.md#portless-children).

Set `defparam_overrides` in `config` to render validated width bindings
as `defparam` statements. The SystemVerilog resource contains the scalar
instance paths, and introspection reports `num_emitted_defparam_overrides`.
See [Defparam width overrides](hierarchy.md#defparam-width-overrides).

- The payload is a fourth `module_reachability` array (not `results` /
  `reach_results` / `flop_provenance`), again `skip_serializing_if`, so the prior
  three replies stay byte-identical across the `1.6 → 1.7` bump.
- Each entry is one module: `reachable` (from the top), `depth` (the minimum
  instance-graph distance from the top — `0` for the top; present only when
  reachable), `instantiates` (the distinct child module names it directly
  instantiates, sorted) and `instance_count` (its direct-instance count, `>=
  instantiates.len()` when a child is instantiated more than once). Entries are
  sorted by module name; a dead (unreachable) module is reported `reachable: false`
  with no `depth`.
- Unlike the prior three queries, `target` is a **module name** (not a port name or
  `"flop:<id>"`). Served as
  `anvil://artifact/<run_id>/analysis/module_reachability`; an unknown module name →
  `-32602`.

#### `flop_dependencies` — the register-to-register dependency graph

The fifth query kind, `flop_dependencies`, answers *how do this module's registers
feed each other?* For each flop it returns its direct register **predecessors**
(`depends_on_flops` — flops whose `Q` reaches its `D` through pure combinational
logic, one register-stage hop), its direct **successors** (`driven_flops`, the
transpose), and `self_dependent` (whether it feeds itself — a counter/accumulator).
It is the register-level analog of `module_reachability`, reusing the
`output_support` / `input_reach` cone machinery. The `target` is `"flop:<id>"` (omit
for every flop). Pair it with a sequential DUT (`flop_prob` high) so there are
registers to relate:

```json
{ "name": "analyze", "arguments": { "seed": 7, "config": { "flop_prob": 1.0 }, "query": "flop_dependencies" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "artifact": { "kind": "module", "top": "…" },
  "analysis": {
    "query": "flop_dependencies",
    "flop_dependencies": [
      { "flop": 0, "depends_on_flops": [], "driven_flops": [1], "self_dependent": false },
      { "flop": 1, "depends_on_flops": [0], "driven_flops": [], "self_dependent": false },
      { "flop": 2, "depends_on_flops": [2], "driven_flops": [2], "self_dependent": true }
    ]
  }
}
```

(flop ids illustrative: flop 0 → flop 1 is a pipeline stage; flop 2 is a
self-feedback counter.)

- The payload is a fifth `flop_dependencies` array (not `results` / `reach_results`
  / `flop_provenance` / `module_reachability`), again `skip_serializing_if`, so the
  prior four replies stay byte-identical across the `1.17 → 1.18` bump.
- Every datum is derivable from `output_support` / `input_reach` on a `"flop:<id>"`
  target, but `flop_dependencies` returns the **whole register graph in one query**
  (the agent-audience completeness rule) — a relation over the IR, never behaviour.
- Served as `anvil://artifact/<run_id>/analysis/flop_dependencies`; an unknown or
  out-of-range `"flop:<id>"` → `-32602`.

#### `memory_provenance` — per-memory port provenance

The sixth query kind, `memory_provenance`, answers *what drives this memory's
ports?* For each inferrable memory it returns its structural shape (`addr_width`,
`data_width`, `kind`, `single_port`) plus support cones for the read address,
write address, write data and write enable. The query follows input bindings
up to the memory state boundary. Each port cone is a `SupportCone` (target `"mem:<id>.<port>"`),
built by the same machinery `output_support` uses. The `target` is `"mem:<id>"`
(omit for every memory). Pass the full JSON from `anvil --dump-config --seed 7 --memory-prob 1`
as `config` and set `query` to `memory_provenance`. Add `--memory-form byte-write`
to the dump command to get `byte_enable_support`. Select `true-dual-port` to
get a `port_b` object with the second address, write data and enable cones.

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "artifact": { "kind": "module", "top": "…" },
  "analysis": {
    "query": "memory_provenance",
    "memory_provenance": [
      {
        "mem": 0,
        "addr_width": 4,
        "data_width": 8,
        "kind": "simple_dual_port",
        "single_port": false,
        "read_addr_support":   { "target": "mem:0.raddr", "support_inputs": ["ra"], "support_flops": [], "support_instance_outputs": [], "cone_nodes": 1, "cone_depth": 0 },
        "write_addr_support":  { "target": "mem:0.waddr", "support_inputs": ["wa"], "support_flops": [], "support_instance_outputs": [], "cone_nodes": 1, "cone_depth": 0 },
        "write_data_support":  { "target": "mem:0.wdata", "support_inputs": ["wd"], "support_flops": [0], "support_instance_outputs": [], "cone_nodes": 3, "cone_depth": 1 },
        "write_enable_support": { "target": "mem:0.we",   "support_inputs": [], "support_flops": [], "support_instance_outputs": [], "cone_nodes": 1, "cone_depth": 0 }
      }
    ]
  }
}
```

(ports illustrative: the write data is `wd ^ Q0`, so its cone carries both the input
`wd` and flop 0; the write enable is a constant, so its cone has no support source.)

- The payload is a sixth `memory_provenance` array (not `results` / `reach_results`
  / `flop_provenance` / `module_reachability` / `flop_dependencies`), again
  `skip_serializing_if`, so the prior five replies stay byte-identical across the
  `1.18 → 1.19` bump.
- For a `single_port` memory the read and write address cones carry identical
  support (one shared address node) — `single_port` flags it.
- Served as `anvil://artifact/<run_id>/analysis/memory_provenance`; an unknown or
  out-of-range `"mem:<id>"` → `-32602`. With `memory_prob` default-off (no memory),
  the array is empty.

#### `fsm_provenance` — per-FSM provenance

The seventh query kind, `fsm_provenance`, is the **direct sibling of
`memory_provenance`** for the FSM motif. For each generated-encoding FSM it returns
its structural shape (`num_states`, `encoding` — `binary` / `one_hot` / `gray` —
`state_width`, `state_declared_as_enum`, `sel_width`, `out_width`, `is_mealy`) plus the support cone of its one
generated input port, the transition-select cone `sel`. It is the query that **opens
the boundary the opaque `FsmOut` leaf hides**: the other queries terminate a support
cone at an FSM output; `fsm_provenance` instead reports what drives the FSM's `sel`
input — without recursing through its registered state, and without surfacing the
transition/output table *values* (that is state-machine behaviour, not a relation).
The `sel` cone is a full `SupportCone` (target `"fsm:<id>.sel"`), built by the same
machinery `output_support` uses. The `target` is `"fsm:<id>"` (omit for every FSM).
Pair it with `fsm_prob` high so there is an FSM:

```json
{ "name": "analyze", "arguments": { "seed": 7, "config": { "fsm_prob": 1.0, "fsm_state_enum": true }, "query": "fsm_provenance" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "artifact": { "kind": "module", "top": "…" },
  "analysis": {
    "query": "fsm_provenance",
    "fsm_provenance": [
      {
        "fsm": 0,
        "num_states": 4,
        "encoding": "one_hot",
        "state_width": 4,
        "state_declared_as_enum": true,
        "sel_width": 1,
        "out_width": 2,
        "is_mealy": false,
        "sel_support": { "target": "fsm:0.sel", "support_inputs": ["s"], "support_flops": [], "support_instance_outputs": [], "cone_nodes": 1, "cone_depth": 0 }
      }
    ]
  }
}
```

(shape illustrative: a 4-state one-hot Moore FSM whose `sel` is the input `s`; a
`binary`/`gray` encoding would report `state_width` `ceil(log2 num_states)`, and a
Mealy output decode would set `is_mealy: true`.)

- The payload is a seventh `fsm_provenance` array (not `results` / `reach_results`
  / `flop_provenance` / `module_reachability` / `flop_dependencies` /
  `memory_provenance`), again `skip_serializing_if`, so the prior six replies stay
  byte-identical across the `1.19 → 1.20` bump.
- An FSM has exactly one generated input cone (`sel`) — its transition/output tables
  are construction-time constants, so the query reports the FSM's shape, not its
  behaviour.
- Served as `anvil://artifact/<run_id>/analysis/fsm_provenance`; an unknown or
  out-of-range `"fsm:<id>"` → `-32602`. With `fsm_prob` default-off (no FSM), the
  array is empty.

#### `node_drivers` — per-node immediate (1-hop) driver adjacency

The eighth query kind, `node_drivers`, is the **atomic node-level primitive
complementing the transitive `output_support` cone**. For each IR node it returns the
node's `kind` (`primary_input` / `constant` / `flop_q` / `mem_read` / `fsm_out` /
`instance_output` / `gate`), `width`, gate `op` (for a `gate`; omitted for a leaf), and
its `drivers` — the list of its direct operands **in operand order**, each a `NodeRef`
of `node` (id), `kind`, and a resolved `name` (an input port name, `"flop:<id>"`,
`"mem:<id>"`, `"fsm:<id>"`, `"<instance>.<port>"`, or `"node:<id>"` for an interior
gate / constant). Where `output_support` collapses a whole cone to its boundary leaves
and names neither the interior gates it crossed nor their ops, `node_drivers` exposes
the node-level fan-in graph **one hop at a time** and surfaces each node's `GateOp` —
information no cone query carries. An agent can re-issue it for each operand that is
itself a gate, walking the DAG hop by hop. The `target` is `"node:<id>"` (omit for
every node; a leaf node is a known-but-empty entry, not an error):

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "node_drivers", "target": "node:4" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "artifact": { "kind": "module", "top": "…" },
  "analysis": {
    "query": "node_drivers",
    "node_drivers": [
      {
        "node": 4,
        "kind": "gate",
        "op": "or",
        "width": 8,
        "drivers": [
          { "node": 3, "kind": "gate", "name": "node:3" },
          { "node": 2, "kind": "primary_input", "name": "c" }
        ]
      }
    ]
  }
}
```

(shape illustrative: node 4 is an `or` gate whose operands are the interior gate
`node:3` and the input `c`, in operand order.)

- The payload is an eighth `node_drivers` array (not `results` / `reach_results` /
  `flop_provenance` / `module_reachability` / `flop_dependencies` /
  `memory_provenance` / `fsm_provenance`), again `skip_serializing_if`, so the prior
  seven replies stay byte-identical across the `1.20 → 1.21` bump.
- `drivers` are in **operand order** (not sorted) — operand order is semantically
  meaningful (`a - b` ≠ `b - a`) and still deterministic.
- `target = None` returns the **whole node-level adjacency** in one reply (every node,
  ascending id). Served as `anvil://artifact/<run_id>/analysis/node_drivers`; an unknown
  or out-of-range `"node:<id>"` → `-32602`.

#### `node_readers` — per-node immediate (1-hop) reader adjacency

The ninth query kind, `node_readers`, is the **exact transpose of `node_drivers`**.
Where `node_drivers` answers *"what immediately drives this node?"* (its operands),
`node_readers` answers the dual *"which nodes immediately read this node?"* (the nodes
that list it as a direct operand). It is the node-level analog of `input_reach` ↔
`output_support`: one walks operand edges forward, the other inverts the same edge set.
For each node it returns the subject node's `kind` / `op` / `width` (mirroring
`node_drivers`) and its `readers` — the nodes that read it, each a `NodeRef`, in
**ascending node-id order** (sorted + deduplicated; a reader that reads the subject
twice, like `x & x`, appears once). With both queries an agent walks the construction
DAG in **either direction** one hop at a time, with the provable duality
`B ∈ node_drivers(A) ⇔ A ∈ node_readers(B)`. The `target` is `"node:<id>"` (omit for
every node; a node no gate reads is a known-but-empty entry, not an error):

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "node_readers", "target": "node:3" } }
```

```json
{
  "schema_version": "1.74",
  "lane": "dut",
  "request": { "seed": 7, "run_id": "…" },
  "artifact": { "kind": "module", "top": "…" },
  "analysis": {
    "query": "node_readers",
    "node_readers": [
      {
        "node": 3,
        "kind": "gate",
        "op": "and",
        "width": 8,
        "readers": [
          { "node": 4, "kind": "gate", "name": "node:4" },
          { "node": 5, "kind": "gate", "name": "node:5" }
        ]
      }
    ]
  }
}
```

(shape illustrative: the interior gate `node:3` is read by gates `node:4` and `node:5`,
in ascending node-id order. Readers are always gates — only a gate has operands.)

- The payload is a ninth `node_readers` array (not `results` / `reach_results` /
  `flop_provenance` / `module_reachability` / `flop_dependencies` /
  `memory_provenance` / `fsm_provenance` / `node_drivers`), again `skip_serializing_if`,
  so the prior eight replies stay byte-identical across the `1.21 → 1.22` bump.
- `readers` are **sorted + deduplicated** (a node's readers are a set), unlike
  `node_drivers`' operand order. Only node-to-node operand fan-out is reported — a node
  that only drives an output port or a flop `D` has an empty `readers` (use `input_reach`
  for the cone-level fan-out).
- `target = None` returns the **whole node-level fan-out adjacency** in one reply (every
  node, ascending id). Served as `anvil://artifact/<run_id>/analysis/node_readers`; an
  unknown or out-of-range `"node:<id>"` → `-32602`.

#### `instance_provenance` — per-child-instance descent (design-only)

The tenth query kind, `instance_provenance`, is the **third opaque-leaf boundary-opener**.
Every other query terminates a support cone at a child-instance output — the opaque
`Node::InstanceOutput` leaf, recorded as `"<instance>.<port>"`. `instance_provenance` opens
that boundary the way `memory_provenance` opened `MemRead` and `fsm_provenance` opened
`FsmOut`: for each child instance in a design's top it reports **what, inside the child,
drives each of the child's outputs** — the support cone of each child output port built
**inside the child module's own node graph** (in the child's terms: its input ports, its
flops, its grand-child instance outputs). It is the **only query that crosses the module
boundary**, which is exactly why it is **design-only**: a bare module carries the
`InstanceOutput` leaves but not the child module definitions needed to descend. The `target`
is a child instance **name** (omit for every instance).

```json
{ "name": "analyze", "arguments": { "seed": 42, "config": { "hierarchy_depth": 1, "num_leaf_modules": 2, "num_child_instances": 2 }, "query": "instance_provenance", "target": "u0" } }
```

```json
{
  "schema_version": "1.74",
  "artifact": { "kind": "design", "top": "mod_42_0002" },
  "analysis": {
    "query": "instance_provenance",
    "instance_provenance": [
      {
        "instance": "u0",
        "module": "mod_42_0000",
        "role": "planned_child",
        "output_support": [
          { "target": "u0.o_0", "support_inputs": ["i_0", "i_1"], "support_flops": [], "support_instance_outputs": [], "cone_nodes": 3, "cone_depth": 1 }
        ]
      }
    ]
  }
}
```

(shape illustrative: instance `u0` instantiates child `mod_42_0000`; its output `o_0` is, *inside
that child*, driven by the child's inputs `i_0`/`i_1` — the cone lives in the child's graph.)

- The payload is a tenth `instance_provenance` array (not `results` / … / `node_readers`),
  again `skip_serializing_if`, so the prior nine replies stay byte-identical across the
  `1.22 → 1.23` bump.
- Each cone's `target` is `"<instance>.<child-output-port>"` — the exact name the other
  queries give that leaf — and its support leaves are **child-internal**. The cone descends
  exactly one level (a grand-child instance output is a leaf, not recursed); chain by
  re-querying with the child as a new top.
- `target = None` returns every child instance in the top. Served as
  `anvil://artifact/<run_id>/analysis/instance_provenance`; an unknown instance name →
  `-32602`. The single-module form is the degenerate no-child-definitions case (instances
  with empty cones).

#### `instance_input_bindings` — per-child-instance input bindings (the parent-side dual)

The eleventh query kind, `instance_input_bindings`, is the **parent-side dual of
`instance_provenance`**. Where `instance_provenance` *descends into the child* to report what
drives each child **output** (in the child's terms), `instance_input_bindings` *ascends to the
parent* to report **what, in the parent, drives each child input** — read straight from the
instance's binding table. For each child instance in the top it lists each bound child input
port with the **parent node** driving it (a `NodeRef`: a parent input name, a parent
`"flop:<id>"`, a sibling `"<sibling>.<port>"`, or a parent `"node:<id>"`). Chaining the two
queries closes the loop the opaque `InstanceOutput` leaf hides — *what does the parent feed this
child input?* (`instance_input_bindings`) → *what does that child output depend on inside the
child?* (`instance_provenance`). The `target` is a child instance **name** (omit for every
instance).

```json
{ "name": "analyze", "arguments": { "seed": 42, "config": { "hierarchy_depth": 1, "num_leaf_modules": 2, "num_child_instances": 2 }, "query": "instance_input_bindings", "target": "u0" } }
```

```json
{
  "schema_version": "1.74",
  "artifact": { "kind": "design", "top": "mod_42_0002" },
  "analysis": {
    "query": "instance_input_bindings",
    "instance_input_bindings": [
      {
        "instance": "u0",
        "module": "mod_42_0000",
        "role": "planned_child",
        "input_bindings": [
          { "port": "i_0", "driver": { "node": 1, "kind": "primary_input", "name": "i_1" } },
          { "port": "i_1", "driver": { "node": 7, "kind": "instance_output", "name": "u1.o_0" } }
        ]
      }
    ]
  }
}
```

(shape illustrative: child `u0`'s input `i_0` is driven by the parent's input `i_1`; its input
`i_1` is driven by sibling instance `u1`'s output `o_0` — both resolved in the *parent's* graph.)

- The payload is an eleventh `instance_input_bindings` array (not `results` / … /
  `instance_provenance`), again `skip_serializing_if`, so the prior ten replies stay
  byte-identical across the `1.23 → 1.24` bump.
- Each binding's `driver` is the **immediate (1-hop)** parent node; chain `output_support` /
  `node_drivers` on `driver.node` (`"node:<id>"`) for the transitive parent cone. The query
  reports **every** entry of the instance's binding table — for a clocked child the `clk` /
  `rst_n` bindings (driven by the parent's `clk` / `rst_n`) appear alongside the data inputs.
- Unlike `instance_provenance` (design-only), the **single-module form is non-degenerate** — the
  parent driver lives in the bare module's own graph, so it carries real bindings; only the child
  input port *name* degrades to `"port<id>"`.
- `target = None` returns every child instance in the top. Served as
  `anvil://artifact/<run_id>/analysis/instance_input_bindings`; an unknown instance name →
  `-32602`.

#### `longest_path` — the deepest dependency chain (the witness for `cone_depth`)

The twelfth query kind, `longest_path`, answers *show me the deepest dependency chain* for a
target. Where `output_support` reports the **set** of leaves a target depends on plus a scalar
`cone_depth`, and `node_drivers` reports a single node's **1-hop** operands, `longest_path` returns
the **ordered chain of interior gates** — each with its op — realizing that deepest path, ending at
a boundary leaf. It is the **witness** for `output_support`'s scalar `cone_depth` (by construction
`longest_path(t).depth == output_support(t).cone_depth`) and the **transitive complement** to
`node_drivers`. It is **structural gate-depth, not a timing critical path** (ANVIL has no delay
model). `target` is an output port name or `"flop:<id>"` — the same namespace as `output_support`.

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "longest_path", "target": "o_0" } }
```

```json
{
  "schema_version": "1.74",
  "artifact": { "kind": "module", "top": "mod_7_0000" },
  "analysis": {
    "query": "longest_path",
    "longest_path": [
      {
        "target": "o_0",
        "depth": 3,
        "path": [
          { "node": 41, "op": "or", "width": 8 },
          { "node": 37, "op": "and", "width": 8 },
          { "node": 22, "op": "xor", "width": 8 }
        ],
        "leaf": { "node": 4, "kind": "primary_input", "name": "i_1" }
      }
    ]
  }
}
```

(shape illustrative: output `o_0`'s deepest combinational chain is 3 gates — `or` → `and` → `xor` —
terminating at primary input `i_1`; `depth` equals `output_support("o_0").cone_depth`.)

- The payload is a twelfth `longest_path` array, again `skip_serializing_if`, so the prior eleven
  replies stay byte-identical across the `1.24 → 1.25` bump.
- `path` is the interior-gate chain ordered from the target's driver toward the leaf; every step is
  a `Gate`, so `op` is always present. `leaf` is the terminal boundary leaf (a primary input, flop
  `"flop:<id>"`, instance output, `"mem:<id>"`, `"fsm:<id>"`, or constant), omitted only when the
  target is undriven. The chain is unique + byte-stable (at each gate, descend the max-depth
  operand, ties broken by smallest node id).
- Re-address any interior gate (`"node:<id>"`) with `node_drivers` to branch off the path; `depth`
  is exactly `output_support(target).cone_depth`.
- `target = None` returns one path per output port. Served as
  `anvil://artifact/<run_id>/analysis/longest_path`; an unknown target → `-32602`.

#### `node_reach` — a node's transitive fan-OUT (the transitive complement to `node_readers`)

The thirteenth query kind, `node_reach`, answers *what does this node ultimately reach?* for a node
addressed `"node:<id>"`. It is the **forward-transitive corner** completing the node-addressed
matrix: `node_drivers` is backward 1-hop, `node_readers` is forward 1-hop, `longest_path` is the
backward transitive chain, and `node_reach` is the **transitive complement to `node_readers`** — one
hop becomes the whole forward closure. It is also the **node-addressed generalization of
`input_reach`** (which only accepts cone-leaf *sources*): the reach **sinks** are the output ports
the node drives (`reaches_outputs`) and the flop data or enable cones it feeds (`reaches_flops`), exactly the
`input_reach` sink set — so `node_reach("node:<the PrimaryInput node of input i>")` equals
`input_reach(i)`. The **register boundary is automatic**: a flop is not a gate, so the forward walk
records a reached data or enable input and stops at that flop boundary. `target` is
`"node:<id>"` — the same namespace as `node_drivers` / `node_readers`.

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "node_reach", "target": "node:4" } }
```

```json
{
  "schema_version": "1.74",
  "artifact": { "kind": "module", "top": "mod_7_0000" },
  "analysis": {
    "query": "node_reach",
    "node_reach": [
      {
        "node": 4,
        "kind": "primary_input",
        "width": 8,
        "reaches_outputs": ["o_0", "o_1"],
        "reaches_flops": [2],
        "fanout_targets": 3
      }
    ]
  }
}
```

(shape illustrative: node 4 — the `PrimaryInput` for input `i_1` — combinationally reaches outputs
`o_0` and `o_1` and the `D` cone of flop 2; `fanout_targets = 2 + 1 = 3`. The same reply for input
`i_1` comes from `input_reach`, by construction.)

- The payload is a thirteenth `node_reach` array, again `skip_serializing_if`, so the prior twelve
  replies stay byte-identical across the `1.25 → 1.26` bump.
- The reach sinks are output ports and flop data or enable inputs, as in `input_reach`. A node
  that only feeds a child-instance input reaches nothing here — chain `instance_input_bindings` →
  `instance_provenance` to follow a signal across the module boundary.
- `target = None` returns one entry per IR node (ascending id). Served as
  `anvil://artifact/<run_id>/analysis/node_reach`; an unknown / out-of-range target → `-32602`.

#### `reach_path` — a node's longest fan-OUT path (the path-witness for `node_reach`)

The fourteenth query kind, `reach_path`, answers *show me the deepest thing this node drives, gate by
gate.* Where `node_reach` reports the **set** of boundary sinks a node reaches, `reach_path` reports
one representative **longest combinational fan-OUT path** — the ordered chain of interior gates from
the node forward to a boundary **sink**. It is the **forward complement to `longest_path`** (the
backward fan-in witness) and the **path-witness for `node_reach`**, exactly as `longest_path` is the
chain realizing `output_support`'s scalar `cone_depth`. The path **reuses `longest_path`'s
`PathStep`** (`{ node, op, width }`); the terminal `sink` is in the `output_support`/`longest_path`
target namespace (an output port name, or `"flop:<id>"`), so it chains straight into a follow-up
`longest_path` / `output_support` query. `target` is `"node:<id>"` — the same namespace as
`node_reach`.

```json
{ "name": "analyze", "arguments": { "seed": 7, "query": "reach_path", "target": "node:4" } }
```

```json
{
  "schema_version": "1.74",
  "artifact": { "kind": "module", "top": "mod_7_0000" },
  "analysis": {
    "query": "reach_path",
    "reach_path": [
      {
        "node": 4,
        "depth": 2,
        "path": [
          { "node": 11, "op": "and", "width": 8 },
          { "node": 17, "op": "or", "width": 8 }
        ],
        "sink": "o_0"
      }
    ]
  }
}
```

(shape illustrative: from node 4, the longest forward gate-chain is `and(11) → or(17)`, ending at the
gate that drives output `o_0` — so `depth = 2 = path.len()` and `sink = "o_0"`.)

- The payload is a fourteenth `reach_path` array, again `skip_serializing_if`, so the prior thirteen
  replies stay byte-identical across the `1.26 → 1.27` bump.
- Provable consistency with `node_reach`: `reach_path(n).sink` is present **iff**
  `node_reach(n).fanout_targets > 0`, and the chosen `sink` is one of `node_reach(n)`'s sinks. The
  register boundary is automatic (a flop is not a gate), and it is **structural gate-depth, not
  timing** (the `longest_path` honesty boundary). A node that reaches no sink has an empty `path` and
  `sink: null`.
- `target = None` returns one entry per IR node (ascending id). Served as
  `anvil://artifact/<run_id>/analysis/reach_path`; an unknown / out-of-range target → `-32602`.

### All three lanes, not just DUT

`generate` and `introspect` take an optional `lane` argument (`dut` —
the default — `microdesign`, or `frontend`), so the agent can drive all three
artifact families through the same tools. The non-DUT lanes take their own
scoped knobs (`n_params`, and `n_children` for `frontend`) instead of the DUT
`Config`, and each carries a deterministic **expected-facts manifest** — the
same one the Phase 7/8 parity gates check. That manifest is both inlined in the
introspection document (`microdesign_manifest` / `frontend_manifest`) and served
as the `anvil://artifact/<run_id>/manifest` resource:

```json
{ "name": "generate", "arguments": { "lane": "microdesign", "seed": 7, "n_params": 4 } }
```

The DUT lane has no semantic manifest (its check plan is synthesis acceptance,
not parity), so `anvil://artifact/<run_id>/manifest` is absent for `dut`.

### Prompts (workflows)

The five **prompts** package the agent loops end-to-end. Each is a
parameterized template the agent fetches with `prompts/get` and then executes
by calling the tools above in the order the prompt lays out. A prompt adds no
capability and computes no new truth — it is guidance that wires the existing
tools into a workflow.

| Prompt | Arguments | Chain |
| --- | --- | --- |
| `find_downstream_bug` | `seed?`, `tools?`, `yosys_mode?` | generate → validate → *(on failure)* minimize → read audit log |
| `close_coverage_gap` | `target` (required), `seed?` | knobs catalog → dump_config → raise the gating knob + introspect to confirm the metric lit → validate |
| `minimize_reproducer` | `seed` (required), `tools?`, `yosys_mode?` | minimize → inspect reductions / surviving failures → read audit log |
| `triage_tool_failures` | `seed?`, `tools?`, `yosys_mode?` | validate → classify the failing tool/mode from its `argv` + output → audit log |
| `explain_artifact` | `seed?` | generate → introspect (construction-truth) → read the `.sv` resource → summarize |

For example, `prompts/get explain_artifact` with `seed = 42` renders:

```text
Explain a generated artifact from construction-truth — ANVIL records
structure/provenance by construction, so read those facts instead of parsing
the SV.

Run this tool chain in order:
1. `generate` { "seed": 42 } -> `run_id`, `kind`, `top`.
2. `introspect` { "seed": 42 } -> read `artifact`, `config`, and
   `introspection.module_metrics` / `introspection.design_metrics`; these are
   ground truth.
3. `resources/read` `anvil://artifact/<run_id>/sv` -> the emitted SystemVerilog,
   if you need the source.
4. Summarize: lane, top module, width/depth/flop/motif structure, and which
   knobs shaped it. Do not claim whole-module intended behavior — ANVIL
   generates legal structure, not a spec.
```

## Coverage-steered generation

By default ANVIL is uniform-random-ish: every construction-time choice is a
seeded roll against a fixed knob probability, so most draws land on common
constructs and rare ones stay under-exercised. **Coverage steering** biases that
choice distribution toward the under-hit constructs — so a fixed runtime budget
probes more of the legal design space and finds bugs faster. It is a
**construction-time prior, never a filter**: ANVIL multiplies a knob's
probability *before* the single roll; it never builds artifacts and discards the
off-target ones (the project's first doctrine — rules-first, no
generate-then-filter). Output stays byte-stable per `(seed, knobs,
steering-config)`, and with no steering it is byte-identical to today.

The three pieces form an **outer** measure → derive → re-steer loop (the feedback
lives in *your* orchestration, not inside the generator — each pass is still a
pure function of its inputs):

1. **Measure** — read the achieved coverage. Call the `coverage` tool (or read
   `coverage_readout` from `introspect`): per-category and per-knob empirical fire
   rates over the last run's rolls.
2. **Derive** — turn that readout into a steering target. The library helper
   `introspect::coverage::derive_steering_from_coverage(&readout, &params)` does
   it deterministically: for each category, `weight = clamp(target_share /
   max(observed_share, ε), 0, max_weight)`, so an **under-hit** category gets a
   weight `> 1` (more emphasis) and an over-hit one gets `< 1`. The result is a
   `SteeringConfig` (a map of category/knob → weight).
3. **Re-steer** — generate again with that steering target. Set it via the
   `config` block (the `steering` field is part of `Config`, so it rides every
   `generate` / `introspect` / `validate` / `hunt` call), or, from the CLI, with
   the `--steer` shim:

```bash
# Emphasize state (flops) and a specific knob; de-emphasize the selector family.
cargo run --release -- --seed 42 --steer state=4 --steer coefficient_prob=3 --steer selectors=0.5
```

The steering target is the durable, reproducible artifact a sweep or a CI finding
pins to: re-running with the same `(seed, knobs, steering-config)` is
byte-identical forever. The taxonomy a category key uses is the fixed set
<!--enum:steer-categories-->`state` / `selectors` / `datapath` / `terminals` / `sharing` / `hierarchy` /
`motifs` / `emission` / `qualifiers`<!--/enum:steer-categories-->; a key may also be any individual knob name (e.g.
`flop_prob`). Two of those are worth telling apart before you steer by category:
`motifs` picks *what kind of module this is* and rolls at most once per module,
while `emission` picks how an already-built cone is *rendered* and rolls once per
candidate gate — so a single module contributes thousands of `emission` attempts
against one `motifs` attempt. See
[Knobs and Reproducibility](knobs.md) for the per-knob roll-rate contract and
[The Fanin Cone Algorithm](algorithm.md#construction-time-coverage-steering) for
the steering mechanism.

## The bug-hunting loop, end to end

The loop, step by step:

1. **`generate`** a DUT for a seed.
2. **`validate`** it against `verilator` + `yosys`.
3. If the verdict is **`ok`**, the RTL is downstream-clean — pick another seed
   and repeat.
4. If a vetted tool **rejected** (or warned on) valid-by-construction RTL, that is
   a candidate **downstream-tool bug** (not an ANVIL bug). **`minimize`** shrinks
   the knobs to a small reproducer, holding the seed fixed.
5. Read **`anvil://audit/log`** for the exact, reproducible command lines and
   file it.

Because ANVIL's output is legal by construction, *a rejection is the signal*.
The agent is an experiment driver and explainer; it is **never** a signoff
oracle — ANVIL's manifests, metrics, and the real tools' results remain the
source of truth.

### One command: the `hunt` loop

You do not have to wire those steps together by hand. The **`hunt`** tool runs
the whole loop — fuzz a deterministic seed sweep → detect any reject/warning
(and, with `diff_sim`, a cross-simulator trace mismatch) → auto-`minimize` each
failure → emit a reproducer — and returns one structured `HuntReport`
(per-seed `verdicts` + `failures` + `summary`). It is a thin shim over
`validate`/`minimize`; it adds no detector and no minimizer of its own.

It is available **two ways, both shims over the same loop** (decision `0017`):

- the **MCP `hunt` tool** — an agent calls it with the sweep controls and reads
  each failing reproducer back as an `anvil://artifact/<run_id>/{sv,introspection}`
  resource (the cache is populated for every finding); the sweep is recorded in
  `anvil://audit/log`;
- the **`anvil hunt` CLI subcommand** — the same loop from the shell, printing the
  `HuntReport` JSON to stdout, with `--out <dir>` additionally dropping a
  self-contained reproducer bundle directory per finding.

<!-- book-test: skip — runs the real downstream tools (verilator/yosys); the hunt loop is tool-gated -->
```bash
# Fuzz seeds 1..16 against Verilator + Yosys; print a JSON HuntReport.
anvil hunt --seed 1 --seeds 16 --tools verilator,yosys

# Hunt a knob profile, dropping a reproducer bundle per finding.
anvil --seed 1 --dump-config > profile.json
anvil hunt --seeds 64 --config profile.json --tools verilator --out ./hunt-bundles
```

An `--out` bundle stores the emitted RTL as `repro.sv`, the effective
configuration as `knobs.json`, construction facts as `introspection.json`,
and the diagnostic as `hunt-verdict.json`. Its `tool-logs/` directory
describes the captured diagnostic. See the User Guide's *`anvil hunt`*
section for the full flag list.
Resolve a reported `bundle.path` inside the project from the project root,
including when invoking `hunt` from a subdirectory. The bundle's verdict
uses the same path conventions as stdout.

The usual `repro.sh` operates from the bundle directory and places tool
outputs beside the source. When `output_assignment_include` is enabled,
the bundle supplies `regenerate.sh` to rebuild the DUT files from the
recorded seed and knobs using ANVIL's directory output. Run it with
`anvil` on `PATH`, even after moving the bundle. When `repro.sv` includes
`anvil_dut_assign.svh`, the header sits beside it and the
`artifact.include_files` entry in `introspection.json` uses that filename.

Since ANVIL's output is legal by construction, a clean sweep (`n_failures = 0`)
is the **expected** result — `hunt` is the engine that surfaces the rare
genuine downstream-tool bug, not a generator of ANVIL failures.

## What this lane deliberately does *not* do

- **No new generation path and no output repair.** The agent drives the
  existing rules-first generator; it never mutates or filters emitted RTL.
- **No second source of truth.** The introspection schema is a *projection* of
  the existing `metrics` / `config` / manifest / coverage structs. If a metric
  isn't already computed by construction, the agent can't see it here.
- **No stateful simulator session.** ANVIL is a pure `(seed, knobs) → artifact`
  function; there is no `run_until`, no `force_signal`, no waveform DB. (See
  [non-goals](non-goals.md).)
- **No arbitrary shell, and no effect on the default build.** Controlled tools
  run only the fixed allow-list, sandboxed and RAM-guarded; the default `anvil`
  build and `--artifact dut` stay byte-identical.

## Where to look next

- The wire contract, field by field: [`docs/AGENT_INTROSPECTION_SCHEMA.md`](https://github.com/rdje/anvil/blob/main/docs/AGENT_INTROSPECTION_SCHEMA.md).
- The architecture and the simulator-advice transfer analysis: decision record
  `0004` (`docs/decisions/0004-agent-introspection-mcp-lane.md`).
- The knob taxonomy the agent tunes: [Knobs and Reproducibility](knobs.md).
- What ANVIL is for, in one page: [The Core Idea](core-idea.md).
