# MCP-COMPLETENESS: make decision 0017 true: everything in ANVIL controllable, invocable and queryable over MCP, and safe to expose

## Metadata

- Tree ID: `MCP-COMPLETENESS`
- Status: `done`
- Roadmap lane: `Agent surface / API completeness`
- Created: `2026-11-06`
- Last updated: `2026-12-06`
- Owner: repo-local workflow (owner question 2026-11-06: is every aspect of ANVIL controllable via MCP)

## Goal

Decision `0017` says a feature that is not fully reachable over MCP is not done. Asked whether that holds, the answer measured on `2026-11-06` is **no**. Knobs are complete. Actions are not, nothing enforces the rule, and the HTTP transport accepted a hostile `Origin`.

The numbers are in `.0`. This tree closes the gaps and adds the check that keeps them closed. `AGENT-MCP-EXPANSION` delivered the surface and `SEMANTIC-INTROSPECTION-EXPANSION` owns the query kinds; this tree owns whether the whole adds up.

## Non-Goals

- **Not a free-form query language and not a behavioural oracle.** `0017`'s ceiling stands unless the owner rules otherwise, which `SEMANTIC-INTROSPECTION-EXPANSION.17` asks.
- **Not hosting.** Whether ANVIL runs as a public service is `AGENT-APP-INTEGRATION`'s question.

## Acceptance Criteria

- Every CLI flag and every action has an MCP path, or a recorded reason it has none.
- A check goes red when a new flag, gate or action arrives with neither.
- The transports meet the current MCP specification's security requirements, each proved by a test that fails without the fix.

## Task Tree

- ID: `MCP-COMPLETENESS`
  Status: `done`
  Goal: `make decision 0017 true: everything in ANVIL controllable, invocable and queryable over MCP, and safe to expose`
  Children: `MCP-COMPLETENESS.0`, `MCP-COMPLETENESS.1`, `MCP-COMPLETENESS.2`, `MCP-COMPLETENESS.3`, `MCP-COMPLETENESS.4`, `MCP-COMPLETENESS.5`, `MCP-COMPLETENESS.6`, `MCP-COMPLETENESS.7`, `MCP-COMPLETENESS.8`, `MCP-COMPLETENESS.9`, `MCP-COMPLETENESS.10`
  Verification: `Closed 2026-12-06. The final live census has 13 tools, 199 mapped CLI entries and 28 local controls across 227 entries. Resource discovery advertises five templates. The pinned Rust and mdBook milestone checks passed in .9.`
  Commit: `Milestone closed by .9. Report handling repair closed by .10.`

- ID: `MCP-COMPLETENESS.0`
  Status: `done`
  Goal: `Measure the surface against the CLI, by asking the running server.`
  Acceptance: `Measure, do not read the docs: tools/list, resources/list, prompts/list and a real HTTP request.`
  Verification: `DONE 2026-11-06, MEASURED: 10 tools, 6 resources, 5 prompts, 0 resource templates; tool annotations on 0 of 10 and outputSchema on 0 of 10. KNOBS COMPLETE: dump_config and the knob catalog list the same keys, none missing either way. analyze offers 14 relational query kinds. ACTIONS NOT COMPLETE: of anvil's flags with no knob, count, out, trace and trace-file have no MCP path; hunt's budget and out have none; tool_matrix has 40 flags and 19 gate modes and no MCP tool runs any of them; the sweep is a script only. ENFORCEMENT: the two code references to the API-completeness gate concern knob steerability; nothing compares the tool surface to the CLI. PROTOCOL: the server answers 2024-11-05 when asked for 2025-06-18, the current specification is 2026-07-28, and server/discover, a MUST there, returns method not found. HTTP: a POST with Origin https://evil.example returns 200 with the full tool list; GET returns 405; no authentication exists. coverage_gaps report_path reads any path: it opened Cargo.toml and reported a JSON parse error. The tool allowlist does hold: validate with tools [sh] is refused.`
  Commit: `this MCP-COMPLETENESS.0 commit`

- ID: `MCP-COMPLETENESS.1`
  Status: `done`
  Goal: `Fix the transport and file-read exposure: Origin, report_path, authentication, limits.`
  Acceptance: `Reproduce first. A hostile Origin gets 200 and report_path reads any file, including from a network client when --http binds beyond loopback. Write the threat model as a decision: who can reach this server on loopback, through a browser or DNS rebinding, and on a non-loopback bind. Then reject an invalid Origin with 403 as the specification requires, confine report_path to an allowed root or drop it for inline reports, refuse a non-loopback bind without authentication, and state the limits on body size, concurrency and run time. Prove each with a test that a negative control turns red. Report honestly what was and was not exploitable; do not assume either way.`
  Verification: `DONE 2026-11-06, with the threat model at 0133. MEASURED ON THE REAL BINARY, SAME PROBE BEFORE AND AFTER, raw requests carrying a browser's headers: hostile Origin with JSON, 200 then 403; hostile Origin with text/plain, the shape a browser sends cross-site with no preflight, 200 then 403; no Origin with text/plain, 200 then 415; null Origin, 200 then 403; rebinding Host, 200 then 403; localhost Origin and a normal client, 200 and 200. report_path over HTTP opened Cargo.toml and now refuses. An 8 MiB header line was accepted and is now cut off under 448 KiB. One idle client held the next client 30.0 s and now 5.0 s. Token mode: missing 401, wrong 401, right 200. A non-loopback bind with no token exits 2. Over stdio report_path refuses Cargo.toml and /etc/hosts and still reads a real tool_matrix_report.json. FOUND BY READING, BEYOND WHAT .0 MEASURED: no Content-Type check, unbounded header lines, and a read timeout a client could outlast one byte at a time, now a 30 s whole-request deadline. PROVED: 10 negative controls, one per guard (origin, host, content type, token, bind, header cap, deadline, the HTTP server being the network one, report_path over HTTP, report_path file name), each exit 101 with its guard disabled. THE EXPOSURE, STATED HONESTLY: no real browser was run, so this does not show a working exploit; it shows the server did nothing to stop one. The current specification requires this: servers MUST validate Origin and MUST answer 403. THE BREAK IS DELIBERATE: a client omitting Content-Type now gets 415, including curl -d as the book's examples did, and they are corrected; a non-loopback bind now needs a token. NOT COVERED: any local process can connect without a token; a running tool has no time limit and seeds no upper bound, so one hunt holds every client, owned by .7 and TRUST-HARDENING.21; reconnecting can still degrade the single-threaded loop; the token travels in clear without a TLS proxy; no conformance suite was run, owned by .6. So this transport is not fit for a public service yet. Checks: cargo test --lib, 828 passed; cargo test --test hunt_e2e; scripts/hygiene.sh; scripts/book_gate.sh; check_doctrines.sh via the hook.`
  Commit: `MCP-COMPLETENESS.1 — loopback is not private, so the HTTP transport now judges who is asking`

- ID: `MCP-COMPLETENESS.2`
  Status: `done`
  Goal: `A census of the surface and a check that keeps it complete.`
  Acceptance: `scripts/mcp_surface_census.py reads the live tools/list and every binary help text, and classifies each flag and action as: has an MCP path, or exempt with a recorded reason. Assert its denominators. A check fails when an entry has neither, and a negative control proves it fails. This is what makes 0017 true over time, and without it the next feature reopens the gap. [ADDED 2026-11-06: ANVIL_TOOL_DEADLINE_SECS is process-level, so an MCP client cannot set it per call, and the census must classify it.]`
  Children: `MCP-COMPLETENESS.2.1`, `MCP-COMPLETENESS.2.2`
  Verification: `The collector reads release help and the live MCP surface. The verifier classifies all 227 entries and rejects both an unclassified option and a missing mapped tool property.`
  Commit: `Closed by MCP-COMPLETENESS.2.2 — verify CLI entries against MCP`

- ID: `MCP-COMPLETENESS.2.1`
  Status: `done`
  Goal: `Read the shipped CLI and MCP surfaces from their normal entry points.`
  Acceptance: `Collect each Cargo binary's help and the advertised subcommand help. Read live tools/list, the knob catalog and effective configuration on stdio. Reject an empty or malformed surface and verify the counts.`
  Verification: `2026-12-06. The census discovers three binaries through Cargo metadata and reads the hunt subcommand. Release help has 146 long options in anvil, 12 in anvil hunt, 60 in tool_matrix, and two in anvil-mcp; the launcher writes help to stderr. The live catalog has 10 tools, 120 knobs and 120 effective configuration fields. The report matches after building all release binaries. The help parser preserves the -h alias and rejects empty help and a fragment without --help. A complete non-default steering Config round-trips via dump_config.`
  Commit: `MCP-COMPLETENESS.2.1 — collect the live API surface`

- ID: `MCP-COMPLETENESS.2.2`
  Status: `done`
  Goal: `Require a known MCP path, local reason or assigned gap for each CLI entry.`
  Acceptance: `Validate the mapping against the collected live tool schemas. Refuse an unclassified new flag and an absent mapped route in independent negative controls. Update the action-gap tasks using the measured denominators.`
  Verification: `2026-12-06. The checker classifies 220 reported options, five command or default actions and two process environment settings. 158 entries have a live path, 20 are local, and 49 have assigned gaps. The normal server echoes the complete config for 13 non-default CLI controls. Each reported MCP path is checked against live properties and validated config fields. Removing generate.lane and adding an unclassified flag each fail for the expected reason. The bulk/matrix work owns 47 gaps and trace owns two.`
  Commit: `MCP-COMPLETENESS.2.2 — verify CLI entries against MCP`

- ID: `MCP-COMPLETENESS.3`
  Status: `done`
  Goal: `Close the action gaps the census names.`
  Acceptance: `Address the 47 gaps assigned by .2.2. They cover batch generation and matrix execution, including 34 focused gate switches. Each gets an MCP path with the existing bounded execution discipline or a recorded product reason for local operation. Activate after .7 establishes long-call behavior.`
  Children: `MCP-COMPLETENESS.3.0`, `MCP-COMPLETENESS.3.1`, `MCP-COMPLETENESS.3.2`, `MCP-COMPLETENESS.3.3`, `MCP-COMPLETENESS.3.4`, `MCP-COMPLETENESS.3.5`
  Verification: `2026-12-06. Across the same 227 entries, all 47 assigned gaps now have a live route or a recorded local reason. Forty were verified through batch, plan and matrix execution routes. The seven local controls govern persistent output, checkpoints and optional instrumented columns. Full milestone verification follows resource discovery in .9.`
  Commit: `Closed by MCP-COMPLETENESS.3.5 — verify the completed action census`

- ID: `MCP-COMPLETENESS.3.0`
  Status: `done`
  Goal: `Own the batch and matrix slices and establish their first dependencies.`
  Acceptance: `Confirm the CLI batch stream and the census baseline before assigning implementation work. Partition the missing actions into independent product slices.`
  Verification: `2026-12-06. Release e5b2fdf8 produced byte-identical first two items for seed 42 at counts two and three. The first matched standalone seed 42. The second differed from standalone seed 43, so independent seed calls cannot preserve the batch sequence. The maintained surface census failed with a missing result. Its 14-message stdio burst received ten results and four 1001 queue-full errors in the observed run. .3.1 owns the blocking repair.`
  Commit: `MCP-COMPLETENESS.3.0 — define MCP batch and matrix slices`

- ID: `MCP-COMPLETENESS.3.1`
  Status: `done`
  Goal: `Restore the CLI-to-MCP census under bounded stdio admission.`
  Acceptance: `Submit the independent config witnesses in admitted requests. Verify all 13 full-config round trips, the live mapping and both existing negative census controls.`
  Verification: `2026-12-06. Census --self-test failed with a missing result on the bounded stdio release. The diagnostic run reported errors 1001 for four requests in the 14-message witness burst. Each independent config witness now opens an initialized session and compares its full config echo. The usual --self-test command passed all 13 witnesses and both independent negative controls, with 227 entries classified as 159 MCP paths, 21 local controls and 47 gaps.`
  Commit: `MCP-COMPLETENESS.3.1 — repair bounded stdio census witnesses`

- ID: `MCP-COMPLETENESS.3.2`
  Status: `done`
  Goal: `Expose bounded DUT batch generation over MCP.`
  Acceptance: `Preserve the CLI seeded stream, give each position a deterministic artifact identity, and expose its RTL and introspection resources. Apply request and retention bounds, verify flat and hierarchical batch parity, and document any wire schema transition.`
  Verification: `2026-12-06. generate_batch bounds one request to eight positions and 16 MiB of retained RTL and introspection text. In schema 1.74, position zero shares the single-artifact address; later positions carry request.stream_index. The Rust CLI parity test and live stdio probe matched flat and grouped CLI RTL, including the grouped companion header in the live probe. Increasing count from two to three preserved both addresses and RTL for the prefix. The unit test passed replay, admission, cancellation before publication, and complete replacement. Existing trace, HTTP and stdio lifecycle tests passed. Census --self-test found 160 MCP paths, 21 local controls and 46 gaps across 227 entries. Both independent census controls passed.`
  Commit: `MCP-COMPLETENESS.3.2 — serve bounded seeded DUT batches`

- ID: `MCP-COMPLETENESS.3.3`
  Status: `done`
  Goal: `Expose the matrix scenario and gate plan over MCP.`
  Acceptance: `Reuse the CLI's scenario selector and gate registry to describe the available plans and effective counts. Verify the scenario names and floors through both entry points.`
  Children: `MCP-COMPLETENESS.3.3.0`, `MCP-COMPLETENESS.3.3.1`, `MCP-COMPLETENESS.3.3.2`, `MCP-COMPLETENESS.3.3.3`
  Verification: `2026-12-06. The CLI and MCP share one 34-entry gate registry, scenario recipes and checked plan construction. Live stdio calls matched 461 ordered CLI scenario entries across the default and 34 gates, with effective floors and coverage policy. The release census derives gate names from live CLI help and compares them with the MCP schema and gate catalog.`
  Commit: `Closed by MCP-COMPLETENESS.3.3.3 — expose matrix planning over MCP`

- ID: `MCP-COMPLETENESS.3.3.0`
  Status: `done`
  Goal: `Measure the CLI catalog and assign matrix planning slices.`
  Acceptance: `Capture the ordered catalog through the released CLI and assign recipe relocation, shared planning and MCP exposure separately.`
  Verification: `2026-12-06. Released tool_matrix --list-scenarios returned 461 ordered entries across the default and each of 34 gates. The 17-entry Phase 1 set uses the same scenarios as the default. The largest base seed reproduces an addition-overflow panic in debug and a successful 17-entry list in release. The shared planner owns the repair in .3.3.2.`
  Commit: `MCP-COMPLETENESS.3.3.0 — assign matrix planning slices`

- ID: `MCP-COMPLETENESS.3.3.1`
  Status: `done`
  Goal: `Move the existing matrix scenario recipes into the library for reuse.`
  Acceptance: `Keep the CLI scenarios, their order, descriptions, seeds and effective configs intact. Verify the normal list for the default and all registered gates without running the scenario workloads.`
  Verification: `2026-12-06. Moved scenario definitions and recipes into src/matrix_scenarios.rs. Source comparison matched all 5,322 recipe lines after normalizing visibility, one formatted signature and two doc links. A fresh release CLI matched 461 ordered names and descriptions across the default and 34 gate lists. Three focused gate tests passed for scenario selection, unit floors, and report flags. The downstream drift audit still reads 34 flags in the original registry order.`
  Commit: `MCP-COMPLETENESS.3.3.1 — share matrix scenario recipes`

- ID: `MCP-COMPLETENESS.3.3.2`
  Status: `done`
  Goal: `Share the matrix gate registry and safe plan construction.`
  Acceptance: `Derive CLI selection, coverage policy and effective units from the single gate registry. Keep the downstream version audit reading that registry. Reject seed overflow before stepping the seed stream and reject overflow of total units in both build profiles. Correct the guide's claim of disjoint ranges for adjacent base seeds. Verify old ordinary plans and extreme-input refusals.`
  Verification: `2026-12-06. Prior debug panicked on the largest seed and prior release listed 17 entries. The planner now offsets relative recipe seeds with checked addition and checks the total-units multiplication. All 34 gate recipes yielded the previous full scenario configs at base seeds 0, 7 and 42. Debug and release both accepted the last valid default seed and rejected seed and total-unit overflow and simultaneous gate selections. The release matched all 461 entries across 35 scenario lists, plus the previous CLI help byte for byte. The downstream drift audit and option parity read the moved registry. Pinned all-target, format, Clippy and mdBook checks passed.`
  Commit: `MCP-COMPLETENESS.3.3.2 — share checked matrix planning`

- ID: `MCP-COMPLETENESS.3.3.3`
  Status: `done`
  Goal: `Publish the shared matrix plan via typed MCP discovery and calls.`
  Acceptance: `Expose every registered gate, ordered scenario descriptions, and effective counts from the common planner. Confirm the default and focused CLI plans against the MCP result and map supported plan options in the census.`
  Verification: `2026-12-06. The release matrix_plan tool and matrix-gates resource match all 35 CLI listings, 461 ordered scenario entries, and all 34 gate floors. Phase 1 at requested count two returns 17 scenarios at 59 units per scenario (1,003 total) and enables coverage-gap failure. Legacy and current stdio produce equal Phase 1 results. Focused plan, HTTP and stdio tests passed. Census --self-test found 198 MCP paths, 21 local controls and eight execution gaps across 227 entries. Unclassified option, absent mapped field and missing matrix gate controls each passed.`
  Commit: `MCP-COMPLETENESS.3.3.3 — expose matrix planning over MCP`

- ID: `MCP-COMPLETENESS.3.4`
  Status: `done`
  Goal: `Make the eligible matrix execution and report actions invocable.`
  Acceptance: `Reuse the existing ordinary validation checks with request budgets and admitted workloads. Return the resulting report through MCP. Record product reasons for runner-local checkpoint paths and any execution controls kept local.`
  Children: `MCP-COMPLETENESS.3.4.0`, `MCP-COMPLETENESS.3.4.1`, `MCP-COMPLETENESS.3.4.2`, `MCP-COMPLETENESS.3.4.3`
  Verification: `2026-12-06. The two shipped binaries retain their packaging. MCP uses the ordinary runner in-process. Both stdio revisions and HTTP match the normalized CLI report for all 17 Verilator-accepted units. Persistent output, checkpoint reuse and optional instrumented columns remain CLI controls.`
  Commit: `Closed by MCP-COMPLETENESS.3.4.3 — expose ordinary matrix validation`

- ID: `MCP-COMPLETENESS.3.4.0`
  Status: `done`
  Goal: `Measure an ordinary matrix run and assign execution slices.`
  Acceptance: `Verify the released package boundary, capture a direct CLI baseline with a registered validator, and assign code relocation, execution boundaries and exposure separately.`
  Verification: `2026-12-06. The release workflow packages anvil and anvil-mcp. The normal tool_matrix --base-seed 42 --skip-yosys run accepted 17 units across 17 scenarios with Verilator and wrote tool_matrix_report.json. All report and RTL files are in ignored scratch. Shared in-process execution keeps the release package layout and the existing runner.`
  Commit: `MCP-COMPLETENESS.3.4.0 — assign matrix execution slices`

- ID: `MCP-COMPLETENESS.3.4.1`
  Status: `done`
  Goal: `Move the existing matrix runner into the library for in-process reuse.`
  Acceptance: `Keep the CLI behavior and report intact. Move runner tests with their implementation and verify the ordinary CLI baseline and scenario listings through the binary entry point.`
  Verification: `2026-12-06. Moved the existing runner and 168 tests into src/matrix_runner.rs. The new CLI shell calls run_cli. Source comparison matched the original after normalizing crate paths, the entry-point name and the moved test invocation. The rebuilt release CLI matched 35 scenario lists and 461 ordered entries. The ordinary Verilator run matched the baseline report after normalizing the output directory and all 17 RTL files matched byte for byte. All-target type check, pinned formatting, Clippy and mdBook passed.`
  Commit: `MCP-COMPLETENESS.3.4.1 — share the matrix runner`

- ID: `MCP-COMPLETENESS.3.4.2`
  Status: `done`
  Goal: `Separate ordinary bounded execution and report construction from the CLI shell.`
  Acceptance: `Allow the shared runner to return its ordinary report to in-process callers. Keep CLI progress, local storage and exit rules at the CLI boundary. Check the request budget between units and keep the existing downstream deadline and cleanup behavior.`
  Verification: `2026-12-06. The in-process runner returns a report and caps each ordinary plan at 32 units before creating the workspace. The installed Verilator test returned 17 accepted units and confirmed cancellation before the second scenario. The rebuilt CLI matched all 35 listings, 461 ordered scenarios, the ordinary normalized report and all 17 RTL files. Pinned all-target, format, Clippy and mdBook checks passed.`
  Commit: `MCP-COMPLETENESS.3.4.2 — return bounded matrix reports`

- ID: `MCP-COMPLETENESS.3.4.3`
  Status: `done`
  Goal: `Publish ordinary bounded matrix validation and its report over MCP.`
  Acceptance: `Use the shared planner and ordinary runner with admitted workloads, a finite unit count and repository-derived transient storage. Return the report and verify it through normal MCP. Record local reasons for the runner's output, resume and optional instrumented columns and account for the execution rows in the census.`
  Verification: `2026-12-06. Legacy stdio, current stdio and HTTP/SSE each returned a 371,134-byte result matching the normalized seed-42 CLI report with 17 Verilator-accepted units. The request limiter coalesced closely spaced scenario updates into 11 messages in each observed run. Inadmissible HTTP arguments created no workspace. Stdio cancellation suppressed the result, removed the workspace and served the next request. Inline gap projection and audit records matched. Focused route and lifecycle tests passed. Live census classified 199 MCP entries and 28 local controls across 227, with all three negative controls passing.`
  Commit: `MCP-COMPLETENESS.3.4.3 — expose ordinary matrix validation`

- ID: `MCP-COMPLETENESS.3.5`
  Status: `done`
  Goal: `Verify the census against the completed batch and matrix surface.`
  Acceptance: `Account for all 47 assignments using exercised MCP routes or recorded reasons for local operation. Verify release behavior and the mdBook before closing the action gaps.`
  Verification: `2026-12-06. Compared the final release census against the 47 previously assigned rows. The key set still has 227 entries. Forty assigned rows now map to exercised MCP routes and seven have local reasons. Totals are 199 MCP routes and 28 local controls. All 13 config witnesses and three negative controls passed. Rechecked six flat and grouped batch artifacts against CLI bytes, 35 lists and 461 scenarios against CLI listings, and the 17-unit report on both stdio versions and HTTP/SSE. The pinned mdBook built and tested.`
  Commit: `MCP-COMPLETENESS.3.5 — verify the completed action census`

- ID: `MCP-COMPLETENESS.4`
  Status: `done`
  Goal: `Generation trace over MCP.`
  Acceptance: `An agent diagnosing a generator decision has no way to ask for the trace. Expose it through a tool or resource, after TRUST-HARDENING.1 makes the levels mean something in the shipped build.`
  Verification: `2026-12-06. generate.trace selects the CLI event levels through one request-scoped subscriber. Its text retains complete events up to 256 KiB and reports truncation. Release seed 1 returned 4,154 / 24,430 / 262,143 / 262,019 bytes at low / medium / high / debug, with truncation at high and debug. The four traces contain 32 / 134 / 560 / 595 generator events that match CLI messages. CLI source and full stderr matched the previous release across all levels and off; --trace-file matched stderr. Five traced release requests kept the same descriptors, HDL and introspection or manifest resources across flat and hierarchical DUT, microdesign, and frontend. Reversed requests kept the same traces and two invalid levels were rejected. Loopback HTTP returned the same bounded high trace. The census now records 159 MCP paths, 21 local entries and 47 assigned gaps. --trace-file is a client-local destination. Introspection documents still use schema 1.73.`
  Commit: `MCP-COMPLETENESS.4 — expose generation traces through MCP`

- ID: `MCP-COMPLETENESS.5`
  Status: `done`
  Goal: `Titles, annotations and output schemas on every tool.`
  Acceptance: `0 of 10 tools carry any. Give each a title, readOnlyHint or destructiveHint, and an outputSchema, and add a test that fails when a tool lacks them. Anthropic directory listing requires the title and the hint, and hosts use them for approval prompts, so this helps every client whether or not ANVIL is ever listed.`
  Verification: `2026-12-06. All ten live tool definitions now carry titles, annotations and output schemas. The maintained test calls all ten tools and matches the structured result, text JSON and required fields. A separate Draft 2020-12 validator accepted 18 normal release calls, including a bounded trace, a grouped design with an include, three lane documents, and controlled reports with empty tool selections. Required-field mutations failed for every tool and a string in trace.truncated failed validation. The official MCP 2024-11-05 and 2025-11-25 JSON Schemas both accepted the listing and results. Sixteen prior text responses matched byte for byte; the remaining two report values matched after ignoring their per-call scratch paths. An invalid trace kept its tool-error response and the live CLI census matched .4 byte for byte.`
  Commit: `MCP-COMPLETENESS.5 — describe MCP tool results`

- ID: `MCP-COMPLETENESS.6`
  Status: `done`
  Goal: `Move to a current MCP protocol revision without breaking existing clients.`
  Acceptance: `The server pins 2024-11-05. Current is 2026-07-28, which removes the initialize handshake and sessions, requires server/discover and resultType, and adds CacheableResult fields. Read each revision between them, tabulate what ANVIL must change, and decide which revisions to support and how negotiation works. Decide with evidence whether to keep the hand-rolled transport or adopt an SDK, measuring dependency and binary cost. Test against the official conformance tooling and at least one real host client. [ADDED 2026-11-06, read from the 2026-07-28 Streamable HTTP page: a notification answers 202 where this transport says 204; clients send MCP-Protocol-Version, Mcp-Method and Mcp-Name, and a server must check them against the body; Accept must list both JSON and event-stream; an unknown method answers 404, and GET answers 405, which this already does.]`
  Children: `MCP-COMPLETENESS.6.1`, `MCP-COMPLETENESS.6.2`, `MCP-COMPLETENESS.6.3`
  Verification: `Decision 0142 records the measured native transport choice. The legacy and current versions work through release stdio and HTTP. The final protocol gate in .6.3.2 confirms the implemented surface and documents the official runner's diagnostic-fixture limits.`
  Commit: `Closed by MCP-COMPLETENESS.6.3.2 — verify both MCP protocol revisions`

- ID: `MCP-COMPLETENESS.6.1`
  Status: `done`
  Goal: `Establish the compatibility contract for the protocol upgrade.`
  Acceptance: `Read the published protocol revisions and test the current binary at ordinary lifecycle and discovery entry points. Record the supported-revision and SDK decision using measured build and dependency costs. Identify the smallest wire changes and pick the official conformance and host-client checks.`
  Verification: `2026-12-06. The shipped release remains on 2024-11-05 and lists ten tools in Inspector 2.18.0. Normal modern discovery returns -32601 and list results lack modern framing. Read all four subsequent revisions and recorded the dual-era contract in decision 0142. The same-lockfile plain and RMCP 3.12.1 probes compiled with 53 and 121 package versions; stripped sizes were 3,458,840 and 7,860,248 bytes. The SDK's public result constructor supplies the modern result type that was absent when the probe reused a legacy result object. Inspector accepted all ten SDK tool descriptors after that correction. Official server-stateless reported 3 passes, 24 failures, 1 warning and 2 skips for the shipped binary and 21 passes, 4 unavailable diagnostic-fixture checks and 5 skips for the SDK probe.`
  Commit: `MCP-COMPLETENESS.6.1 — define MCP protocol compatibility`

- ID: `MCP-COMPLETENESS.6.2`
  Status: `done`
  Goal: `Implement the chosen protocol contract on the shipped transports.`
  Acceptance: `Land the lifecycle, discovery, result-shape and transport changes required by .6.1. Verify the supported legacy calls and the new normal client entry points as each slice lands.`
  Children: `MCP-COMPLETENESS.6.2.1`, `MCP-COMPLETENESS.6.2.2`
  Verification: `The two implementation slices verified current and legacy stdio and HTTP through release binaries and Inspector. Official conformance is tracked in .6.3.`
  Commit: `Closed by MCP-COMPLETENESS.6.2.2 — serve stateless MCP over HTTP`

- ID: `MCP-COMPLETENESS.6.2.1`
  Status: `done`
  Goal: `Implement the stateless message contract and expose it over stdio.`
  Acceptance: `Validate modern request metadata, implement discovery and unsupported-version replies, decorate successful results and retain legacy initialize. Exercise the release stdio binary with the legacy and modern Inspector clients.`
  Verification: `2026-12-06. Stdio accepts 2026-07-28 request metadata, reports both implemented revisions through server/discover and returns modern result metadata. Two focused Rust tests cover metadata errors, both wire modes, removed methods and a direct call with no handshake. Six release responses validated against the official 2026-07-28 JSON Schema. Seven legacy replies match the prior release byte for byte. Inspector 2.18.0 listed the same ten tool descriptors on both revisions and read the seed-42 configuration through modern stdio. Two removed methods, three malformed requests and one unsupported revision returned their specified JSON-RPC errors. The loopback HTTP baseline retained its legacy framing.`
  Commit: `MCP-COMPLETENESS.6.2.1 — add stateless MCP over stdio`

- ID: `MCP-COMPLETENESS.6.2.2`
  Status: `done`
  Goal: `Expose the modern message contract on the loopback HTTP transport.`
  Acceptance: `Route the modern endpoint through the shared dispatcher, enforce version and routing-header agreement, and return the specified HTTP statuses. Keep the existing transport access policy and exercise the legacy HTTP entry point.`
  Verification: `2026-12-06. Release HTTP serves stateless requests on /mcp. The built-in parser verifies version, method and applicable name or URI headers before dispatch, including Base64-encoded names. The 29 HTTP tests cover routing failures, accepted notifications, negotiation and the existing access policy. Loopback release checks confirmed discovery, an encoded catalog URI, configuration and media-type handling; four header mismatches return 400/-32020. Missing metadata returns 400/-32602, a removed method 404/-32601, accepted modern notifications 202 and legacy notifications 204. A GET without an Origin retains 405 and an unapproved Origin is refused with 403 before method handling. Inspector 2.18.0 lists the same ten tools on both HTTP versions. The stdio regression retains seven exact legacy replies and six valid current-version replies. The only new dependency is base64 0.23.1.`
  Commit: `MCP-COMPLETENESS.6.2.2 — serve stateless MCP over HTTP`

- ID: `MCP-COMPLETENESS.6.3`
  Status: `done`
  Goal: `Verify the supported protocol revisions with ordinary clients.`
  Acceptance: `Run the applicable official conformance checks and at least one supported host client against the shipped entry points. Recheck the older client path and record the coverage and limits in the mdBook.`
  Children: `MCP-COMPLETENESS.6.3.1`, `MCP-COMPLETENESS.6.3.2`
  Verification: `Six official scenarios and an Inspector artifact session ran on release 5eb5806e after both response repairs. The CI-equivalent Rust and mdBook gate passed on that source revision.`
  Commit: `Closed by MCP-COMPLETENESS.6.3.2 — verify both MCP protocol revisions`

- ID: `MCP-COMPLETENESS.6.3.1`
  Status: `done`
  Goal: `Repair the protocol responses found by the release conformance run.`
  Acceptance: `Return an empty resource-template listing with current cache fields and report unknown tools as protocol errors on the current revision. Preserve the existing legacy unknown-tool response. Verify both repairs before the final conformance run.`
  Verification: `2026-12-06. Release 37e2dd3a returned -32601 to resources/templates/list, failing the official caching scenario. The stateless scenario captured a completed tool error for its unregistered sampling fixture. The repaired release returns resourceTemplates=[] with current cache fields, returns HTTP 400 / JSON-RPC -32602 for an unknown tool on the current revision, and keeps the legacy HTTP 200 / isError response. Three stateless Rust tests pass, including the empty listing and the unknown-tool check with no audit records. Inspector still lists ten tools on both HTTP revisions; the stdio comparison matches seven prior legacy replies and six replies conform to the modern wire schema.`
  Commit: `MCP-COMPLETENESS.6.3.1 — correct MCP discovery responses`

- ID: `MCP-COMPLETENESS.6.3.2`
  Status: `done`
  Goal: `Record the protocol and Inspector results after the response fixes.`
  Acceptance: `Rerun the same official scenarios against the resulting release. Verify generation and resource reads in Inspector across both versions. Distinguish diagnostic-fixture cases from application checks and record their actual verdicts in the book.`
  Verification: `2026-12-06. Release 5eb5806e returned 51 passes and five skips across conformance 0.2.0-alpha.12 scenarios server-stateless, tools-list, resources-list, prompts-list, caching, and http-header-validation. Five scenarios returned exit 0. server-stateless returned exit 1 for four untestable cases requiring the runner's diagnostic sampling, streaming and logging tools. Inspector 2.18.0 lists the same ten tools on current and legacy HTTP. It generated a traced seed-42 artifact on the current revision and read 80,383 bytes through both revisions, matching the CLI and run_id 345d571d320c98b2. The pinned Rust 1.98.0 gate passed 1,418 tests with 33 ignored, including one ignored doctest. mdBook 0.4.40 build and test both passed. The staged artifact index check passed.`
  Commit: `MCP-COMPLETENESS.6.3.2 — verify both MCP protocol revisions`

- ID: `MCP-COMPLETENESS.7`
  Status: `done`
  Goal: `Long-running tools: progress, cancellation, and a server that is not wedged.`
  Acceptance: `Measure the original single-connection HTTP baseline during validation. Add progress and cancellation, and evaluate the Tasks extension. Define a deadline for every tool and a bounded MCP sweep.`
  Children: `MCP-COMPLETENESS.7.1`, `MCP-COMPLETENESS.7.2`, `MCP-COMPLETENESS.7.3`
  Verification: `HTTP serves ordinary reads beside one active workload. Both transports enforce request budgets, publish scoped progress and clean up cancelled work. The release clients and full pinned gate passed as recorded in .7.3.3.`
  Commit: `Closed by MCP-COMPLETENESS.7.3.3.2 — verify pinned MCP lifecycle gate`

- ID: `MCP-COMPLETENESS.7.1`
  Status: `done`
  Goal: `Measure responsiveness and define request-wide limits.`
  Acceptance: `Exercise the release server with a deliberately held validation step on valid generated RTL and a second client listing tools. Record the observed reply order and current limits. Define bounded request handling and the expected deadline, cancellation and progress behavior for both transports.`
  Verification: `2026-12-06. A one-seed release request reached a local validation fixture, then held it at a file gate. A second connection submitted tools/list. Neither connection had readable response bytes in the 250 ms observation window. Releasing the fixture returned one clean artifact and let the listing return ten tools. At that baseline HTTP accepted one connection at a time, the child deadline defaulted to 600 seconds, and parse_hunt_seeds accepted positive u32 values. Decision 0143 records bounded concurrency, request-wide limits, cancellation and scoped progress without a durable Tasks queue.`
  Commit: `MCP-COMPLETENESS.7.1 — define MCP request limits`

- ID: `MCP-COMPLETENESS.7.2`
  Status: `done`
  Goal: `Bound work and let ordinary clients make progress beside a running check.`
  Acceptance: `Implement the selected request-wide limits with bounded concurrency. Keep access rules and content-addressed artifacts consistent when requests overlap. Verify that a second client can read the tool catalog during a check.`
  Children: `MCP-COMPLETENESS.7.2.1`, `MCP-COMPLETENESS.7.2.2`
  Verification: `The held release fixture verified catalog and cached reads during validation. Request limits, process and sandbox cleanup, and a successful follow-up request were verified in .7.2.2.`
  Commit: `Closed by MCP-COMPLETENESS.7.2.2 — bound MCP request execution`

- ID: `MCP-COMPLETENESS.7.2.1`
  Status: `done`
  Goal: `Keep catalog reads responsive during one admitted workload.`
  Acceptance: `Bound concurrent HTTP connections and workload admission. Keep shared cache and audit access short. Repeat the held-validation baseline and prove the second client can read the complete catalog before the first workload is released. Preserve HTTP and stdio compatibility and access policy.`
  Verification: `2026-12-06. The release probe held one ordinary validation step on generated RTL. Before release, a second client listed all ten tools, read identical cached RTL and an empty audit log, and called dump_config. A second generation returned the busy tool error, a live adapter read returned 503/-32000, and a fifth connection received 503. Releasing the fixture returned one clean artifact, exposed the completed audit entry and let the second generation succeed on retry. The legacy and current tool listings matched. A depth-two artifact returned the same summary and 330,030 RTL bytes over HTTP and stdio. All 127 focused MCP tests and the pinned mdBook build/test passed.`
  Commit: `MCP-COMPLETENESS.7.2.1 — keep MCP reads responsive`

- ID: `MCP-COMPLETENESS.7.2.2`
  Status: `done`
  Goal: `Enforce whole-request deadlines and a sweep limit.`
  Acceptance: `Apply the budgets in decision 0143 and cap MCP sweep seeds. Bound downstream child time by the remaining request time and return an explicit deadline response. Verify cleanup and that a later ordinary request still succeeds.`
  Verification: `2026-12-06. A short scoped deadline interrupted an ordinary local validation fixture, reaped its process and removed its sandbox. The next validation succeeded. The HTTP regression checks an expired tool result, HTTP 504 with application error 1002 on a resource read, an empty cache and a successful fresh call. Release HTTP and stdio both rejected 257 seeds and advertised the cap of 256 with default 16. The held release fixture confirmed busy HTTP 503 with application error 1001. Decision 0143 records the correction of the legacy-range busy code from .7.2.1 to the current MCP application range. The focused run returned 129 passes, with 31 HTTP tests on the final code.`
  Commit: `MCP-COMPLETENESS.7.2.2 — bound MCP request execution`

- ID: `MCP-COMPLETENESS.7.3`
  Status: `done`
  Goal: `Ship cancellation and progress on the supported transports.`
  Acceptance: `Exercise progress and cancellation through normal current and legacy MCP entry points as applicable. Evaluate the tasks extension against the working behavior and document the supported contract.`
  Children: `MCP-COMPLETENESS.7.3.1`, `MCP-COMPLETENESS.7.3.2`, `MCP-COMPLETENESS.7.3.3`
  Verification: `Release tests verified token-scoped progress and cancellation on stdio and current HTTP. The Inspector and pinned verification results are recorded in .7.3.3.`
  Commit: `Closed by MCP-COMPLETENESS.7.3.3.2 — verify pinned MCP lifecycle gate`

- ID: `MCP-COMPLETENESS.7.3.1`
  Status: `done`
  Goal: `Add request-scoped progress and cancellation over stdio.`
  Acceptance: `Keep stdio input available during one admitted workload. Deliver opted-in progress on its token, route cancellation to the active request ID, and verify cleanup, quiet ordinary results and a later successful request in both protocol eras.`
  Verification: `2026-12-06. The release stdio test exercised both revisions with a local validator on valid generated RTL. It received progress with the original integer or string token. An unrelated cancellation kept the validation active, a ninth queued request received 1001, and the matching cancellation reaped the process and emptied its sandbox. All eight admitted listings returned in input order without a terminal line for the cancelled call. A repeated cancellation was ignored and a new generation returned an ordinary response. A focused progress test observed counts 1 and 2, then no update after cancellation. Existing release stdio checks continued to pass.`
  Commit: `MCP-COMPLETENESS.7.3.1 — add MCP stdio request controls`

- ID: `MCP-COMPLETENESS.7.3.2`
  Status: `done`
  Goal: `Support request-scoped events and cancellation over HTTP.`
  Acceptance: `Deliver opted-in progress over current HTTP SSE, stop owned work when its stream closes, and keep transfer limits and ordinary JSON responses. Verify a second client can still read the catalog.`
  Verification: `2026-12-06. The release HTTP test received progress and a terminal result on a generation stream, then verified that a second client listed all ten tools during an active validation stream. A competing streamed workload returned busy. Closing the validation stream reaped the fixture, removed its sandbox and allowed a later JSON generation to return the same result. All 31 focused HTTP tests passed, including bad routing and metadata on a request with a progress token. The release JSON compatibility probe verified both protocol eras, matching 330,030 RTL bytes across HTTP and stdio. The release stdio lifecycle and pinned mdBook checks passed.`
  Commit: `MCP-COMPLETENESS.7.3.2 — add MCP HTTP event streams`

- ID: `MCP-COMPLETENESS.7.3.3`
  Status: `done`
  Goal: `Verify the completed MCP request lifecycle.`
  Acceptance: `Check the release lifecycle through both normal transports and a supported client. Run deferred feature verification, record its scope and confirm the Tasks extension remains deferred under decision 0143.`
  Children: `MCP-COMPLETENESS.7.3.3.1`, `MCP-COMPLETENESS.7.3.3.2`
  Verification: `Release wire and client checks passed in .7.3.3.1. The full Rust and mdBook gate passed in .7.3.3.2.`
  Commit: `Closed by MCP-COMPLETENESS.7.3.3.2 — verify pinned MCP lifecycle gate`

- ID: `MCP-COMPLETENESS.7.3.3.1`
  Status: `done`
  Goal: `Verify MCP wire behavior and supported clients on the committed release.`
  Acceptance: `Rerun the official protocol scenarios and exercise current and legacy HTTP and stdio with Inspector. Validate the opt-in raw event stream and the negotiation boundary for the Tasks extension.`
  Verification: `2026-12-06. Release ccad050a ran six official conformance scenarios with 51 passes, five skips and four unavailable diagnostic-tool checks. Inspector 2.18.0 listed ten tools on both transports and both revisions. Opted-in current HTTP and stdio calls returned matching seed-42 results, and HTTP resource reads on both revisions matched 80,383 CLI bytes. The raw HTTP event stream emitted the original progress token followed by resultType complete. The raw application fields matched Inspector's projection after checking the wire discriminator separately. A Tasks-capable client discovered tools, resources and prompts, and its generation returned the normal complete result. Decision 0143 keeps durable task handles scoped to a future persistence requirement.`
  Commit: `MCP-COMPLETENESS.7.3.3.1 — verify MCP lifecycle clients`

- ID: `MCP-COMPLETENESS.7.3.3.2`
  Status: `done`
  Goal: `Run the full pinned gate on the completed MCP lifecycle.`
  Acceptance: `Run the full Rust and mdBook verification using the CI pins. Record measured results independently of the focused and client checks. Close .7 when the application lifecycle checks and this gate pass.`
  Verification: `2026-12-06. The pinned Rust 1.98.0 gate on source ccad050a passed format, Clippy and 1,425 tests, with 33 ignored across 28 verdicts. The pipeline passed all 144 tests and all five book-example tests passed. mdBook 0.4.40 built and tested the book. Native whole-host RAM was monitored during the suite. RESOURCE-SAFE-TOOLING.3 owns the observed macOS watchdog threshold discrepancy.`
  Commit: `MCP-COMPLETENESS.7.3.3.2 — verify pinned MCP lifecycle gate`

- ID: `MCP-COMPLETENESS.8`
  Status: `done`
  Goal: `Decide whether artifacts and catalog entries should be resource templates.`
  Acceptance: `0 resource templates are registered while the server mints artifact URIs. Decide from what clients do with them, and if templates help, add them with the URI resolver as the one source.`
  Verification: `2026-12-06. Inspector 2.18.0 saw no templates before the change and the same five after it on both protocol revisions over stdio and HTTP. Templates publish the existing URI patterns for source, introspection, manifest, assignment header and analysis. Both stdio revisions expanded and followed them, and 14 concrete artifact reads on each revision matched the prior release. The current result validated against the published schema. The book had promised all cached resources were byte-stable, but a seed-7 output_support query followed by a target o_0 query changed the same resource from two rows to one because the cache is keyed by artifact and query. The book and schema reference now state the latest-result contract. Pinned mdBook built and tested.`
  Commit: `MCP-COMPLETENESS.8 — advertise artifact resource templates`

- ID: `MCP-COMPLETENESS.9`
  Status: `done`
  Goal: `Run the full milestone checks after the MCP feature set is complete.`
  Acceptance: `After .8, run the pinned Rust and mdBook verification gates, check the release's batch, matrix and resource entry points, and record the results and any unavailable checks before closing MCP-COMPLETENESS.`
  Verification: `2026-12-06. scripts/hygiene.sh --with-tests passed on Rust 1.98.0 across 29 test targets with 1,434 passed, zero failed and 34 ignored by the default selection. The pipeline passed all 144 tests and all five book-example harness tests passed. scripts/book_gate.sh built and tested mdBook 0.4.40 under rustdoc 1.98.0. Release checks repeated six CLI/MCP batch comparisons, 35 matrix listings with 461 scenarios, a matching 17-unit report on both stdio revisions and HTTP, all five templates and 14 concrete reads on each stdio revision, and all 227 census classifications. The official tools-list, resources-list and caching scenarios passed 14 checks. The optional ordinary matrix boundary test ran separately and passed with Verilator 5.054.`
  Commit: `MCP-COMPLETENESS.9 — verify the completed MCP surface`

- ID: `MCP-COMPLETENESS.10`
  Status: `done`
  Goal: `Return an ANVIL validation finding through MCP without trying to recreate invalid RTL.`
  Acceptance: `Use a constructed two-finding sweep result through the production report publisher. Both diagnostics must survive, the generator failure must leave no artifact resource, and the following ordinary finding must remain readable using resources/read. The audit must record both findings. Verify that a normal hunt call still returns its report. Keep the report schema and other error handling compatible.`
  Verification: `2026-12-06. BOOK-EXPLAINS-ITSELF.3q identified that introspection calls the emitter after hunt has already recorded a validation failure. The constructed negative control initially failed because publication cached RTL for the invalid finding. With the shared detection kind checked before regeneration, the publisher serialized both findings, logged both kinds, withheld the invalid resource and served the following finding's RTL and content-addressed introspection. The seven focused MCP hunt checks passed, including a normal call through the tool dispatcher. Pinned mdBook built and tested, with zero dead local links. The control injects the report at publication, without changing generator behavior.`
  Commit: `MCP-COMPLETENESS.10 — preserve generator validation findings`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 9 | `MCP-COMPLETENESS.10` | `done` | The report preserves both findings and caches only the available artifact. |
| 1.1 | `MCP-COMPLETENESS.2.1` | `done` | The shipped help and live MCP catalog agree with the recorded denominators. |
| 1.2 | `MCP-COMPLETENESS.2.2` | `done` | All entries are classified and the independent controls fail as expected. |
| 2.0 | `MCP-COMPLETENESS.3.0` | `done` | The CLI stream and census admission defect are measured. |
| 2.1 | `MCP-COMPLETENESS.3.1` | `done` | All 13 independent witnesses and both negative controls pass. |
| 2.2 | `MCP-COMPLETENESS.3.2` | `done` | Bounded batches match CLI RTL and preserve addresses by stream position. |
| 2.3.0 | `MCP-COMPLETENESS.3.3.0` | `done` | Baseline listing and the seed boundary behavior are recorded. |
| 2.3.1 | `MCP-COMPLETENESS.3.3.1` | `done` | Library recipes produce the same 35 ordered CLI lists. |
| 2.3.2 | `MCP-COMPLETENESS.3.3.2` | `done` | Shared gate planning preserves ordinary plans and rejects numeric overflow. |
| 2.3.3 | `MCP-COMPLETENESS.3.3.3` | `done` | MCP exposes the shared plan and verifies the catalog against the CLI. |
| 2.4.0 | `MCP-COMPLETENESS.3.4.0` | `done` | Release packaging and an ordinary CLI run establish the reuse plan. |
| 2.4.1 | `MCP-COMPLETENESS.3.4.1` | `done` | The library runner matches the ordinary CLI report, RTL and listings. |
| 2.4.2 | `MCP-COMPLETENESS.3.4.2` | `done` | The in-process runner returns the ordinary report and honors work limits. |
| 2.4.3 | `MCP-COMPLETENESS.3.4.3` | `done` | The runtime returns the ordinary report and cleans up its workspace. |
| 2.5 | `MCP-COMPLETENESS.3.5` | `done` | All original action assignments have a verified route or a local reason. |
| 3 | `MCP-COMPLETENESS.4` | `done` | The generator returns a bounded trace on demand. |
| 4 | `MCP-COMPLETENESS.5` | `done` | All ten tools advertise metadata and a verified result schema. |
| 5.1 | `MCP-COMPLETENESS.6.1` | `done` | Decision `0142` records the measured tradeoff and supported revisions. |
| 5.2.1 | `MCP-COMPLETENESS.6.2.1` | `done` | The release binary serves both stdio revisions through one application dispatcher. |
| 5.2.2 | `MCP-COMPLETENESS.6.2.2` | `done` | The current and legacy HTTP paths pass the release checks. |
| 5.3.1 | `MCP-COMPLETENESS.6.3.1` | `done` | The release wire checks verify empty listings and current-version errors. |
| 5.3.2 | `MCP-COMPLETENESS.6.3.2` | `done` | The official checks, Inspector session and pinned gate are recorded. |
| 6.1 | `MCP-COMPLETENESS.7.1` | `done` | The held-validation baseline and limits are recorded in decision `0143`. |
| 6.2.1 | `MCP-COMPLETENESS.7.2.1` | `done` | The release catalog and cached RTL arrived before validation was released. |
| 6.2.2 | `MCP-COMPLETENESS.7.2.2` | `done` | Deadline responses, cleanup and the sweep cap are verified. |
| 6.3.1 | `MCP-COMPLETENESS.7.3.1` | `done` | Both stdio revisions passed progress, cancellation and ordered queue checks. |
| 6.3.2 | `MCP-COMPLETENESS.7.3.2` | `done` | The release stream delivers progress and cancels validation on closure. |
| 6.3.3.1 | `MCP-COMPLETENESS.7.3.3.1` | `done` | The release protocol and Inspector checks are recorded. |
| 6.3.3.2 | `MCP-COMPLETENESS.7.3.3.2` | `done` | The complete pinned Rust and mdBook gate passed. |
| 7 | `MCP-COMPLETENESS.8` | `done` | Both protocol revisions advertise five templates that expand to readable resources. |
| 8 | `MCP-COMPLETENESS.9` | `done` | The pinned full gates and final release entry-point checks passed. |
| — | `MCP-COMPLETENESS.1` | `done` | **Loopback is not private.** Hostile `Origin` and rebinding `Host` went `200` to `403`, and `report_path` no longer opens any file. 10 controls fire. |
| — | `MCP-COMPLETENESS.0` | `done` | **Knobs complete, actions not, and nothing enforces it.** |

## Decisions

- `2026-11-06`: **Security first.** `.1` precedes every new surface, because new tools on an exposed transport widen the exposure.
- `2026-11-06`: **The check is the deliverable, not the current list.** `.2` outlasts any list written today.

## Open Questions

- None.

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `MCP-COMPLETENESS.10` | Failing baseline at the report publisher, seven focused MCP hunt checks, pinned mdBook and rendered link scan. | The baseline served an artifact for the invalid finding. The repair preserves two findings, serves only the valid artifact, and passes all seven checks. No dead local links. |
| `2026-12-06` | `MCP-COMPLETENESS.9` | Full pinned Rust and mdBook, final release entry points and official discovery and caching scenarios. | 1,434 tests passed, 34 ignored, 14 official discovery and caching checks passed, and the live census accounted for all 227 entries. |
| `2026-12-06` | `MCP-COMPLETENESS.8` | Release URI expansion and comparison, MCP Inspector, published schema, focused Rust and pinned mdBook. | Five templates resolve. Four transport/revision combinations discover equal patterns, and the analysis contract describes the observed latest result. |
| `2026-12-06` | `MCP-COMPLETENESS.3.5` | Baseline versus final census, release batch and matrix calls, CLI parity, and pinned mdBook. | All 47 assignments accounted for, with 40 exercised paths and seven local controls. |
| `2026-12-06` | `MCP-COMPLETENESS.3.4.3` | Release stdio and HTTP/SSE, CLI report parity, audit, inline gaps, cancellation and live census. | All 17 units match the CLI. Invalid and cancelled calls leave no workspace. The census has no unassigned entries. |
| `2026-12-06` | `MCP-COMPLETENESS.3.4.2` | Oversized-plan and live Verilator cancellation tests, CLI report and RTL parity, pinned checks. | The ordinary report has 17 accepted units. Cancellation stops before scenario two, and oversized plans create no workspace. |
| `2026-12-06` | `MCP-COMPLETENESS.3.4.1` | Mechanical source comparison, fresh release listings and ordinary Verilator report and RTL comparison. | 168 tests moved. All 35 lists, the normalized report and 17 RTL files matched. |
| `2026-12-06` | `MCP-COMPLETENESS.3.4.0` | Release package workflow and default CLI matrix with Verilator. | Both shipped binaries are identified. The CLI accepted all 17 ordinary units and wrote the matrix report. |
| `2026-12-06` | `MCP-COMPLETENESS.3.3.3` | Live plan/CLI parity, both stdio revisions, transport and plan tests, and census `--self-test`. | 35 plans, 461 scenarios and 34 floors match. The census has 198 MCP paths and eight assigned execution gaps. |
| `2026-12-06` | `MCP-COMPLETENESS.3.3.2` | Full recipe config comparison at three seeds, debug and release CLI boundaries, listing and help parity, and pinned lint and book. | Ordinary plans match. Numeric overflow exits with an error in both profiles. All 34 gates remain registered. |
| `2026-12-06` | `MCP-COMPLETENESS.3.3.1` | Normalized source comparison, fresh release CLI list comparison and focused gate tests. | All 35 lists matched across 461 positions. Three gate tests passed. |
| `2026-12-06` | `MCP-COMPLETENESS.3.3.0` | Release default and each gate listing, plus the highest base seed in debug and release. | 461 entries across 35 catalogs. Debug panics at the seed boundary and release succeeds. Shared planning owns the repair. |
| `2026-12-06` | `MCP-COMPLETENESS.3.2` | Focused release Rust tests, live CLI/MCP byte comparisons, and release census `--self-test`. | All six live RTL comparisons and grouped headers matched. Stable addresses, retry, cancellation, and transport tests passed. `--count` maps to `generate_batch.count`. |
| `2026-12-06` | `MCP-COMPLETENESS.3.1` | Release surface census with `--self-test` after reproducing the oversized request burst. | All 13 complete-config echoes and both negative controls pass. Classification remains 159 MCP paths, 21 local controls and 47 gaps. |
| `2026-12-06` | `MCP-COMPLETENESS.3.0` | Release count-two and count-three prefix comparison, standalone seed comparison, full census and raw witness admission. | Seed 42 preserves its batch prefix as count grows. The second artifact differs from standalone seed 43. The 14-message witness burst hit the eight-message stdio queue. |
| `2026-12-06` | `MCP-COMPLETENESS.7.3.3.2` | `scripts/hygiene.sh --with-tests`, `scripts/book_gate.sh` and native host RAM readings. | Rust 1.98.0 passed 1,425 tests, with 33 ignored. Pipeline passed 144 and book examples passed five. mdBook 0.4.40 built and tested. |
| `2026-12-06` | `MCP-COMPLETENESS.7.3.3.1` | Six official scenarios, Inspector on HTTP and stdio, raw event stream and Tasks-capable discovery. | 51 protocol checks pass and five skip. Four diagnostic cases require additional tools. The release completes opted-in calls on both transports and preserves the seed-42 artifact. |
| `2026-12-06` | `MCP-COMPLETENESS.7.3.2` | Release HTTP and stdio lifecycle tests, ordinary JSON compatibility probe, 31 HTTP tests and pinned mdBook. | Progress precedes the final streamed result. Closing an active validation stream cleans up the process and sandbox. Catalog reads remain available and JSON behavior passes. |
| `2026-12-06` | `MCP-COMPLETENESS.7.3.1` | Release stdio lifecycle on both revisions, existing release stdio checks and focused progress test. | Matching cancellation reaches the active validator during a full queue, removes its sandbox and allows all eight admitted messages to finish in order. Progress counts increase and stop on cancellation. |
| `2026-12-06` | `MCP-COMPLETENESS.7.2.2` | Focused MCP and cleanup tests, held release fixture, HTTP and stdio seed-cap checks. | Deadline cleanup and follow-up succeed. HTTP reports 503/1001 for busy reads and 504/1002 for expired reads. Release clients see a 256-seed cap. |
| `2026-12-06` | `MCP-COMPLETENESS.7.2.1` | Held-validation release probe, four-connection cap, focused MCP tests and pinned mdBook. | Catalog, cached read and config finish during a held workload. Busy responses and retry pass, and the 127 MCP tests pass. |
| `2026-12-06` | `MCP-COMPLETENESS.7.1` | Held-validation release probe, current child-timeout source and published progress, cancellation and Tasks contracts. | The second client's listing waited for the held validation to finish. Decision `0143` defines bounds for the implementation slices. |
| `2026-12-06` | `MCP-COMPLETENESS.6.3.2` | Six official scenarios, Inspector HTTP generation and resource reads, CLI byte comparison, pinned Rust and mdBook gates. | 51 conformance checks pass, five skip, four require diagnostic fixtures. Both HTTP revisions read the same 80,383 bytes. Rust passes 1,418 tests and mdBook builds and tests. |
| `2026-12-06` | `MCP-COMPLETENESS.6.3.1` | Three focused stateless tests, the release loopback checks, Inspector, stdio schema and byte comparison, and pinned mdBook. | Template listing returns the empty array and cache hints. Unknown tools return the appropriate error shape on either revision. |
| `2026-12-06` | `MCP-COMPLETENESS.6.2.2` | 29 focused HTTP tests, loopback release requests, Inspector in both eras, stdio schema and compatibility checks, pinned lint and mdBook. | Both HTTP eras list the same ten tools. Current header and status rules pass, legacy notifications retain 204, and legacy stdio replies match byte for byte. |
| `2026-12-06` | `MCP-COMPLETENESS.6.2.1` | Stdio Rust tests, release wire comparison, official 2026-07-28 schema validation, modern and legacy Inspector calls, HTTP baseline and mdBook. | Six modern responses validate and seven legacy replies match byte for byte. Both Inspector modes list the same ten tools. |
| `2026-12-06` | `MCP-COMPLETENESS.6.1` | Published revision changelogs, release stdio and HTTP baseline, matched Cargo release probes, official runner and Inspector. | Keep the current dispatcher. The SDK probe added 68 package versions and 4,401,408 stripped bytes. The official scenario establishes the legacy baseline and fixture-dependent checks. |
| `2026-12-06` | `MCP-COMPLETENESS.5` | Maintained metadata test, release stdio calls, Draft 2020-12 schema validation, both published MCP wire schemas, text comparison and census. | 18 calls across all ten tools validate. Missing required fields and a mistyped trace flag fail. Text and structured payloads agree on every call that succeeded. |
| `2026-12-06` | `MCP-COMPLETENESS.4` | MCP trace unit test, CLI trace tests, previous and current release binaries, stdio and loopback HTTP calls, live census, pinned lint and book build. | All four trace levels match generator events from CLI. High and debug truncate within 256 KiB on whole-event boundaries. Five requests retain the same artifact resources and repeated traces match. |
| `2026-12-06` | `MCP-COMPLETENESS.2.2` | Live classification, 13 non-default config round-trips, `--self-test` and output comparisons. | 158 MCP paths, 20 local entries and 49 gaps across 227 entries. Both failure controls respond to the intended change. The surface-only output matches the original census byte for byte. |
| `2026-12-06` | `MCP-COMPLETENESS.2.1` | Release help, local MCP schema queries, configuration round-trip and malformed help controls. | Three binaries and four help surfaces expose 220 options. The live MCP response has 10 tools and 120 catalog entries. |
| `2026-11-06` | `MCP-COMPLETENESS.1` | The same live probe before and after; 10 `negative_control.sh probe` runs; `cargo test --lib`; `--test hunt_e2e`; `scripts/hygiene.sh`; `scripts/book_gate.sh`. | Hostile requests `200` → `403`/`415`. Idle hold 30.0 s → 5.0 s. All 10 controls exit 101. |
| `2026-11-06` | `MCP-COMPLETENESS.0` | The measurements quoted in this leaf's Verification field. | **Knobs complete, actions not, and nothing enforces it.** |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `MCP-COMPLETENESS.10` | `MCP-COMPLETENESS.10 — preserve generator validation findings` | Publishes internal validation diagnostics without routing the failed circuit into the emitter. |
| `MCP-COMPLETENESS.9` | `MCP-COMPLETENESS.9 — verify the completed MCP surface` | Records the full milestone checks and closes MCP-COMPLETENESS. |
| `MCP-COMPLETENESS.8` | `MCP-COMPLETENESS.8 — advertise artifact resource templates` | Discovers cached artifact URI patterns over both supported protocols. |
| `MCP-COMPLETENESS.3.5` | `MCP-COMPLETENESS.3.5 — verify the completed action census` | Verifies all 47 original action assignments and schedules the final milestone checks. |
| `MCP-COMPLETENESS.3.4.3` | `MCP-COMPLETENESS.3.4.3 — expose ordinary matrix validation` | Publishes bounded matrix execution and returns its report over MCP. |
| `MCP-COMPLETENESS.3.4.2` | `MCP-COMPLETENESS.3.4.2 — return bounded matrix reports` | Separates ordinary in-process reports from CLI saving and checks the request budget between units. |
| `MCP-COMPLETENESS.3.4.1` | `MCP-COMPLETENESS.3.4.1 — share the matrix runner` | Moves the existing runner and tests into the library. |
| `MCP-COMPLETENESS.3.4.0` | `MCP-COMPLETENESS.3.4.0 — assign matrix execution slices` | Records the ordinary runner baseline and the in-process reuse plan. |
| `MCP-COMPLETENESS.3.3.3` | `MCP-COMPLETENESS.3.3.3 — expose matrix planning over MCP` | Publishes the gate catalog and ordered, bounded plan metadata. |
| `MCP-COMPLETENESS.3.3.2` | `MCP-COMPLETENESS.3.3.2 — share checked matrix planning` | Shares the gate registry and checks seed and unit counts before running a plan. |
| `MCP-COMPLETENESS.3.3.1` | `MCP-COMPLETENESS.3.3.1 — share matrix scenario recipes` | Moves recipes into the library and preserves the CLI catalog. |
| `MCP-COMPLETENESS.3.3.0` | `MCP-COMPLETENESS.3.3.0 — assign matrix planning slices` | Owns recipe relocation, checked shared planning and typed MCP access. |
| `MCP-COMPLETENESS.3.2` | `MCP-COMPLETENESS.3.2 — serve bounded seeded DUT batches` | Publishes ordered DUT positions, versioned identities and bounded batch resources. |
| `MCP-COMPLETENESS.3.1` | `MCP-COMPLETENESS.3.1 — repair bounded stdio census witnesses` | Runs independent witnesses within stdio admission and surfaces JSON-RPC errors directly. |
| `MCP-COMPLETENESS.3.0` | `MCP-COMPLETENESS.3.0 — define MCP batch and matrix slices` | Records the stream contract and assigns the census, batch, matrix, and verification work. |
| `MCP-COMPLETENESS.7.3.3.2` | `MCP-COMPLETENESS.7.3.3.2 — verify pinned MCP lifecycle gate` | Closes request lifecycle verification and activates the remaining action gaps. |
| `MCP-COMPLETENESS.7.3.3.1` | `MCP-COMPLETENESS.7.3.3.1 — verify MCP lifecycle clients` | Records the release wire and client checks ahead of the pinned suite. |
| `MCP-COMPLETENESS.7.3.2` | `MCP-COMPLETENESS.7.3.2 — add MCP HTTP event streams` | Streams opt-in HTTP progress and cancels active work when the client closes its stream. |
| `MCP-COMPLETENESS.7.3.1` | `MCP-COMPLETENESS.7.3.1 — add MCP stdio request controls` | Keeps stdio input available during validation and scopes progress and cancellation to one request. |
| `MCP-COMPLETENESS.7.2.2` | `MCP-COMPLETENESS.7.2.2 — bound MCP request execution` | Applies per-call budgets and the sweep cap, and corrects application error codes. |
| `MCP-COMPLETENESS.7.2.1` | `MCP-COMPLETENESS.7.2.1 — keep MCP reads responsive` | Bounds connections and admits one workload while keeping ordinary reads available. |
| `MCP-COMPLETENESS.7.1` | `MCP-COMPLETENESS.7.1 — define MCP request limits` | Records the release baseline and selects bounded request lifecycle handling. |
| `MCP-COMPLETENESS.6.3.2` | `MCP-COMPLETENESS.6.3.2 — verify both MCP protocol revisions` | Records the release results and opens request lifecycle work. |
| `MCP-COMPLETENESS.6.3.1` | `MCP-COMPLETENESS.6.3.1 — correct MCP discovery responses` | Fixes two wire discrepancies found by conformance. |
| `MCP-COMPLETENESS.6.2.2` | `MCP-COMPLETENESS.6.2.2 — serve stateless MCP over HTTP` | Adds HTTP routing checks, response statuses and current endpoint support. |
| `MCP-COMPLETENESS.6.2.1` | `MCP-COMPLETENESS.6.2.1 — add stateless MCP over stdio` | Shares tool, prompt and resource dispatch between legacy and modern stdio. |
| `MCP-COMPLETENESS.6.1` | `MCP-COMPLETENESS.6.1 — define MCP protocol compatibility` | Registers the measured compatibility plan and its two implementation slices. |
| `MCP-COMPLETENESS.5` | `MCP-COMPLETENESS.5 — describe MCP tool results` | Publishes tool metadata and adds structured results beside the JSON text. |
| `MCP-COMPLETENESS.4` | `MCP-COMPLETENESS.4 — expose generation traces through MCP` | Shares CLI formatting and bounds the optional request trace. |
| `MCP-COMPLETENESS.2.2` | `MCP-COMPLETENESS.2.2 — verify CLI entries against MCP` | Connects each live entry to a schema route, local reason or task. |
| `MCP-COMPLETENESS.2.1` | `MCP-COMPLETENESS.2.1 — collect the live API surface` | Establishes the CLI and MCP inputs for the completeness check. |
| `MCP-COMPLETENESS.1` | `MCP-COMPLETENESS.1 — loopback is not private, so the HTTP transport now judges who is asking` | Threat model at `0133`. Deliberately breaks clients omitting `Content-Type`, and non-loopback binds with no token. |
| `MCP-COMPLETENESS.0` | this registration commit | Registers the tree. |

## Changelog

- `2026-12-06` (`.10`): Closed the report publication defect found in the book review.
- `2026-11-06` (`.1`): Fixed, and wider than registered: reading the transport found three more issues than `.0` measured.
- `2026-11-06`: Created from the owner's question and a live measurement of the server.
