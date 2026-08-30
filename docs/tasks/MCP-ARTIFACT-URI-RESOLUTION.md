# MCP-ARTIFACT-URI-RESOLUTION: the introspection document advertises an artifact URI the server refuses to read

## Metadata

- Tree ID: `MCP-ARTIFACT-URI-RESOLUTION`
- Status: `active`
- Roadmap lane: `Capability — deeper agent/introspection surface (defect found while using it)`
- Created: `2026-08-30`
- Last updated: `2026-08-30`
- Owner: repo-local workflow

## Goal

Every artifact-resource URI ANVIL **publishes** must be one ANVIL's own resource reader
**resolves**. Today the `ArtifactDescriptor` mints one that does not, so an agent following
the pointer the schema documents gets `INVALID_PARAMS` instead of the SystemVerilog.

## The measurement that opened this tree

Found `2026-08-30` while building `scripts/dead_signal_attribution.py`
(`UNUSED-BITS-OF-SIGNAL.3`), which needed to read an artifact it had just analysed. Every
line below is re-derivable with the recipe in `## Re-derivation`.

| Surface | URI it publishes for the emitted SV | `resources/read` resolves it? |
| --- | --- | --- |
| MCP `analyze` → `artifact.sv.uri` | `anvil://artifact/<run_id>/<top>.sv` | **NO** — `unknown artifact part` |
| MCP `introspect` → `artifact.sv.uri` | `anvil://artifact/<run_id>/<top>.sv` | **NO** — `unknown artifact part` |
| CLI `--introspect` → `artifact.sv.uri` | `anvil://artifact/<run_id>/<top>.sv` | **NO** — `unknown artifact part` |
| MCP `resources/list` | `anvil://artifact/<run_id>/sv` | yes, 108,771 bytes |
| MCP `generate` → `resources.sv` | `anvil://artifact/<run_id>/sv` | yes |
| `hunt` reproducer bundle (`src/hunt/mod.rs`) | `anvil://artifact/<run_id>/sv` | yes |

**One resource, two mints, and the dangling one is the one the schema documents.** The
resolver in `src/mcp/mod.rs` accepts exactly four parts — `sv`, `introspection`, `manifest`,
`analysis/<query>` — and falls through to `unknown artifact part in …` for anything else.
The two mint sites that disagree are `src/introspect/mod.rs:342` (module) and `:391`
(design), both `format!("anvil://artifact/{run_id}/{}.sv", …)`.
`docs/AGENT_INTROSPECTION_SCHEMA.md` §4's `ResourceRef` example
(`"anvil://artifact/<run_id>/top.sv"`) documents the dangling form, and §6.6 calls it a
pointer *"the agent fetches the full `.sv` deliberately as a resource"* — which it cannot.

**THIS IS A DEFECT, NOT A PREFERENCE, AND THE ASYMMETRY IS WHY.** It is not that two
conventions coexist: one of them **works** and is used by three surfaces plus the resolver,
and the other **cannot work anywhere** and is used by one struct. No consumer can be relying
on the broken form, because following it has only ever returned an error.

**WHY NO GATE SAW IT.** `resources/list` and the descriptor are built by different functions
and nothing joins them; the MCP unit tests exercise `resources/read` with URIs they construct
themselves rather than with the URI the document under test published. A published pointer
is only proved by **following it**, and nothing followed this one.

## Non-Goals

- **Not a redesign of the resource URI scheme.** The scheme works; one producer disagrees
  with it. Widening the resolver to accept both forms is a candidate repair, not a licence
  to grow the scheme.
- **Not a general audit of every URI ANVIL publishes.** If `.1` finds the class is wider
  than this one struct, that becomes its own leaf rather than scope creep inside the fix.

## Acceptance Criteria

- Every artifact URI published by any ANVIL surface resolves through `resources/read`, or is
  documented as not being a resource pointer at all.
- The repair is **ruled**, not assumed: which of the two forms is canonical, and whether
  changing the published value moves `schema_version` under
  `docs/AGENT_INTROSPECTION_SCHEMA.md`'s own MAJOR/MINOR policy.
- `docs/AGENT_INTROSPECTION_SCHEMA.md` §4 and §6.6 agree with what the code emits.
- A test **follows** a published URI rather than constructing one, so the class cannot
  silently return.

## Task Tree

- ID: `MCP-ARTIFACT-URI-RESOLUTION`
  Status: `active`
  Goal: `Every artifact URI ANVIL publishes is one ANVIL resolves.`
  Children: `MCP-ARTIFACT-URI-RESOLUTION.0`, `MCP-ARTIFACT-URI-RESOLUTION.1`

- ID: `MCP-ARTIFACT-URI-RESOLUTION.0`
  Status: `done`
  Goal: `Register this tree: the introspection ArtifactDescriptor publishes an artifact URI the MCP resource reader refuses, and it is the form the schema documents.`
  Acceptance: `The tree file exists with its Goal, Non-Goals and Acceptance Criteria; docs/TASK_TREE.md carries its row; and the finding is stated with the exact surfaces, the exact error, and a re-derivation recipe that needs nothing from the session that found it.`
  Verification: `DONE 2026-08-30. Re-derived on a clean tree at HEAD e9fc9fb: MCP analyze and introspect both publish artifact.sv.uri = anvil://artifact/4c944cdf0c72a17f/mod_7_0000.sv at seed 7; resources/read on that exact string returns INVALID_PARAMS 'unknown artifact part in anvil://artifact/4c944cdf0c72a17f/mod_7_0000.sv'; resources/list advertises anvil://artifact/4c944cdf0c72a17f/sv and resources/read on THAT returns the 108771-byte artifact, byte-identical to cargo run -- --seed 7 --count 1 --out. CLI --introspect publishes the same dangling form. generate publishes resources.sv = .../sv, which resolves. Mint sites: src/introspect/mod.rs:342 and :391. Resolver: src/mcp/mod.rs, four accepted parts. NOT FIXED IN THIS LEAF -- the repair carries a schema-version ruling and belongs to .1. NO src/ CHANGE.`
  Commit: `MCP-ARTIFACT-URI-RESOLUTION.0 — a published artifact URI the server refuses to read`

- ID: `MCP-ARTIFACT-URI-RESOLUTION.1`
  Status: `done`
  Goal: `Rule the canonical form, repair the mint sites and the schema document, and make a test FOLLOW a published URI so the class cannot return silently.`
  Acceptance: `THE RULING COMES FIRST AND IT IS NOT OBVIOUS IN ONE RESPECT. The direction is clear -- the resolver, resources/list, generate and the hunt bundle all use /sv, and only the ArtifactDescriptor disagrees -- so the repair is to mint /sv at src/introspect/mod.rs:342 and :391. What the leaf OWES A RULING ON is whether that moves schema_version: docs/AGENT_INTROSPECTION_SCHEMA.md's policy calls "changing the meaning of an existing field" a MAJOR bump, and this changes a published VALUE from one that never resolved to one that does. Argue it explicitly against that policy rather than picking the convenient answer, and record the argument; if the honest reading is a bump, take the bump. THE TEST IS THE HALF THAT STOPS THE CLASS RETURNING: an assertion that constructs a URI and reads it proves nothing -- this defect survived a test suite that does exactly that. The test must take the URI OUT OF a published document (analyze's artifact.sv.uri, introspect's, and generate's resources.sv) and feed it to resources/read, so the producer and the resolver are joined by the thing an agent actually does. Check whether the design lane (src/introspect/mod.rs:391) has the same defect and the same test. Also decide what --introspect's CLI consumer is owed, since it publishes a URI to a resource server it is not talking to. Update docs/AGENT_INTROSPECTION_SCHEMA.md section 4 and 6.6 to match what the code emits, and add the schema-history entry if the version moves.`
  Verification: `DONE 2026-08-30. RULED, REPAIRED, AND THE REPAIR IS THE FACTORIZATION RATHER THAN THE TWO CHARACTERS -- decision 0121. (a) CANONICAL FORM: .../sv. The resolver, resources/list, generate and the hunt bundle all used it; one struct did not. (b) FIVE MINT SITES ACROSS THREE MODULES became ONE: introspect::artifact_resource_uri(run_id, part) plus ARTIFACT_PART_SV / _INTROSPECTION / _MANIFEST / _ANALYSIS_PREFIX, and the MCP resolver match arms now read those same constants, so producer and consumer share one vocabulary instead of two that happened to agree. THE HONEST LIMIT IS IN THE CODE: nothing type-checks a &str against a match arm, so this is edit-once, not impossible-to-break. (c) SCHEMA_VERSION DOES NOT MOVE, and the argument is recorded rather than assumed. Section 7's MAJOR clause covers removing/renaming a field, changing its type, units or meaning, and any change a pinned consumer could MISREAD; none applies -- the field, its type and its meaning (where to fetch the SV) are unchanged, and what changed is that the value now satisfies the contract section 6.6 ALREADY STATED. A bump would assert the contract changed when the implementation had never met it, and on that reading every bug fix is a schema event. TWO THINGS RECORDED SO A LATER READER CAN DISAGREE WITH THE REASONING RATHER THAN GUESS AT IT: a consumer that parsed the module name OUT OF THE URI STRING does break (it was parsing a pointer it could not follow, and artifact.top has always carried that name) -- stated, not hidden; and a bump would CHURN EVERY run_id, because section 3's content address hashes schema_version, re-addressing every artifact for a change that adds no new truth. (d) THE TEST IS THE HALF THAT STOPS THIS RETURNING AND ITS SHAPE IS THE FINDING: every resource test in src/mcp/mod.rs format!s the URI it then reads, which proves the RESOLVER works and says nothing about whether a DOCUMENT points at something real -- the exact seam this defect lived in, and why an 800-test suite never saw it. every_published_artifact_uri_resolves takes each URI OUT OF the document that published it and feeds that exact string back. It covers introspect, analyze, generate, resources/list, and -- through a hierarchy config -- THE DESIGN DESCRIPTOR, the second mint site, which had the same bug and no test of its own; it also asserts the bytes hint against the fetched length so the descriptor's two fields must describe the same object. THE TEST IS PROVED ABLE TO FIRE: scripts/negative_control.sh restores the old mint and the test fails (PROBE OK: expected fires, observed fires, check exit 101). DOCS BROUGHT INTO LINE: schema section 4's ResourceRef example and its resolvable-part list, section 6.6's URI row and the bytes-hint pairing, and THREE BOOK CHAPTERS that had copied the dangling form into their examples (api-tools.md, agent-mcp.md, api-introspection.md), plus a vocabulary note in api-resources-prompts.md. CLI --introspect: it publishes the same descriptor, so it is repaired by the same change; the pointer names an MCP resource server the CLI is not talking to, which is a property of the scheme rather than a defect, and section 4 now says the uri is an MCP URI or a filesystem path. CHECKS RUN: cargo test (all suites green, tests/snapshots.rs included, ZERO .snap changes -- no src/emit or src/gen touched, so the DUT is byte-identical); cargo check --all-targets; scripts/hygiene.sh EXIT 0 on CI's pinned 1.98.0, after it caught 2 clippy needless-borrow errors and 4 fmt diffs this leaf introduced; scripts/book_gate.sh EXIT 0; scripts/check_doctrines.sh; 0121's reverify executed through scripts/reverify_run.py with ALL FOUR LEGS FALSIFIED via negative_control.sh -- and the reverify itself caught a defect in its own leg 4 before it landed, a grep -qF whose dots were written as if they were wildcards.`
  Commit: `MCP-ARTIFACT-URI-RESOLUTION.1 — one mint for a resource URI, and a test that follows it`

## Current Frontier

**No frontier — every leaf is `done` and the tree's Acceptance Criteria are met.** Every
artifact URI ANVIL publishes now resolves; the repair is ruled and recorded
([`0121`](../decisions/0121-a-published-pointer-is-proved-by-following-it.md)); the schema
document and the code agree; and a test **follows** a published URI rather than constructing
one. **The tree is not sealed:** `0121` §(b)'s limit is real — shared constants make the
scheme edit-once, not unbreakable — and a further leaf becomes `.2` when one is *picked*,
which is what the *Splitting Rules* mean by refusing a placeholder.

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| — | `MCP-ARTIFACT-URI-RESOLUTION.1` | `done` | **Ruled, repaired, and the repair is the factorization.** Five mint sites became one that the resolver's own constants come from; `schema_version` does **not** move, argued against §7's policy; and the test now takes the URI **out of** the document that published it. |
| — | `MCP-ARTIFACT-URI-RESOLUTION.0` | `done` | **Registered on a re-derivation, not on a recollection.** Every figure was re-taken on a clean tree at `e9fc9fb`, after the session that stumbled on it had already landed. |

## Decisions

- `2026-08-30` (`.0`): **This gets its own tree rather than a leaf under
  `SEMANTIC-INTROSPECTION-EXPANSION`.** That tree's open work is *breadth* — further derived
  query kinds — and its frontier says so. A published pointer that does not resolve is a
  **defect in a delivered surface**, not breadth, and giving it a leaf inside a breadth tree
  would file it where nobody looks for defects.
- `2026-08-30` (`.0`): **The finding is recorded with its re-derivation and not with its
  provenance story.** It was found by an instrument that needed the artifact it had just
  analysed; that is how it surfaced, and it is not evidence. What is evidence is the recipe
  below, which needs nothing from that session.
- `2026-08-30` (`.0`): **Registering this tree breached `docs/TASK_TREE.md`'s byte ceiling,
  exactly as `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.12` predicted, and it was repaired by
  restoring the row contract rather than by raising anything.** `TOOLBOX.md` §10 had recorded
  that file at **20,436 B against a 20,480 B inclusive ceiling** and written *"the next tree
  that opens breaches it"*. This is that tree: adding the row took it to **20,738 B** and
  `LIVE-DOC-CONTAINMENT` went RED. The repair is the one the doctrine prescribes — the
  ratchet forbids raising a ceiling — and it was available because exactly one row was over
  its declared **384 B** budget: `REVERIFY-EXECUTABILITY` at **578 B**, carrying a paragraph
  its own tree file already holds (a [`0033`](../decisions/0033-shadow-enumeration-classification.md)
  shadow). Trimmed to **283 B**, this tree's own row written at **262 B**, file now
  **20,415 B**. **That slack is spent:** no row is over budget any more, so the next tree to
  open has **65 B** of headroom and no contract-restoring repair left. Surfaced to the owner
  rather than acted on — `0104` §(c) makes a RED registered gate the reopening test for the
  capped containment tree, and whether this transient one counts is the owner's call, not
  this tree's.

> **[CORRECTED `2026-08-30`, ADDITIVELY PER [`0056`](../decisions/0056-citation-pointer-repair-versus-claim-rewrite.md)'s
> shape — the bullet above is left exactly as written.]** It cites
> `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.12` **twice and wrongly, in both halves**, and
> the id it names is real — which is the bad case, because it resolves, to the wrong leaf.
> Re-derived on the owner's question:
>
> - **The prediction belongs to the SEALED PREDECESSOR's `.12`**, not to `-5.12`. The
>   sentence *"The next tree that opens breaches it"* is in
>   `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.12`'s acceptance, which also says *"this leaf
>   owns `docs/TASK_TREE.md`'s debt"*. The `-5` suffix was appended by conflating a sealed
>   tree with its successor.
> - **`-5.12` is a different subject entirely** — *"a control row that asserts a DEFECT
>   expires when the defect is repaired"*. It has nothing to do with this surface.
> - **The CURRENT owner is `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.41`**, `deferred`,
>   read from `docs/live-doc-registry.json`'s own `remediation_owner` — the field the gate
>   reads — rather than from `TOOLBOX.md` §10's prose, which is where the wrong id came
>   from. `-5.41`'s goal names why: the debt *"was owned by a container that can never act"*.
>
> **The finding is unaffected and is now better sourced than when it was written.** The
> predecessor `.12` names two candidate operations for this surface and **both are already
> spent**: sealing closed rows (`.10b` sealed every one — re-measured, **0** of the 23 rows
> is a terminal-status tree, so there is nothing left to seal) and stripping the *File*
> column's duplicated link text (~900 B — that column no longer exists; `0069`/`-2.27` cut
> the row contract from five cells to two). The third, spent here, was the one row over its
> 384 B budget. Measured `2026-08-30`: **20,431 B**, headroom **49**, **0** rows over budget,
> and the index table is only **26.6 %** of the file — the remaining **14,989 B** is the
> Tier-1 rule text, which is not this table's to trim. **What may NOT be claimed** is that
> no reduction exists at all; that is `-5.41`'s question. What is measured is that the three
> operations the debt's own record names are gone.

- `2026-08-30` (`.0`): **Registering a SMALL tree TIGHTENED `docs/tasks/`'s derived per-part
  target, and the number is worth knowing before the next one.** That target's multiplicand
  is a **measured p90** of nodes-per-tree (`_node_multiplicand`, re-measured on every run and
  never trusted from the declaration). This tree has **3** nodes; inserting it shifted the
  sorted array by one position at an index sitting on a gap — `[…, 18, 19, 23, 24, …]` — so
  the p90 fell **23 → 19** and, through the contract arithmetic
  (`8 sections × 26 lines + 10 lines × multiplicand`), the target fell **438 → 398 lines**
  and **28,672 → 25,600 B**, with the implied density and the floored-parts upper bound
  following. Parts over target went **49 → 51**. Each of the four numbers was taken from the
  checker's own refusal rather than computed here, and the whole move was re-derived
  independently before it was accepted. **It tightens rather than relaxes**, so it is not the
  fit-the-cap-to-the-size move [`0036`](../decisions/0036-readme-landing-page-restoration.md) §(c)
  forbids — but it does mean a *small* tree makes a *stricter* collection target, which is a
  sensitivity nobody had met and which the next registration will meet again.

## Open Questions

- **Does repairing a value that never resolved move `schema_version`?** The policy's MAJOR
  clause names *"changing the meaning of an existing field"*. The meaning does not change —
  the field is still *"where to fetch the SV"* — but the bytes on the wire do. `.1` owns the
  argument; it may not pick the cheap answer without making the case.
- **Is `--introspect`'s CLI consumer owed anything different?** It receives a URI naming an
  MCP resource server it is not connected to. Resolving or not, that pointer is only
  actionable under MCP. `.1` decides whether that is fine, documented, or wrong.

- **`docs/TASK_TREE.md` has 65 B of headroom and no contract-restoring repair left** — not
  this tree's question, and recorded here because this tree is what consumed the last of it
  (see the `.0` decision above). It belongs to
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.12`, which is **deferred** under the
  [`0104`](../decisions/0104-the-containment-adoption-is-capped-and-a-red-gate-is-what-reopens-it.md)
  cap. Whether the RED gate this registration produced satisfies `0104` §(c)'s reopening
  test is the **owner's** call; it is surfaced, not assumed. **[Leaf id corrected
  `2026-08-30` — the owner is `-5.41`, not `-5.12`; see the correction block under
  `## Decisions`.]**

## Blockers

- None.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-08-30` | `MCP-ARTIFACT-URI-RESOLUTION.1` | `cargo test` (every suite, `tests/snapshots.rs` included); `cargo check --all-targets`; `scripts/hygiene.sh` on CI's pinned `1.98.0`; `scripts/book_gate.sh`; `scripts/check_doctrines.sh`; `cargo test --lib mcp::tests::every_published_artifact_uri_resolves` run **with and without** the fix through `scripts/negative_control.sh probe`; `0121`'s `reverify:` through `scripts/reverify_run.py` with all four legs falsified. | **Every published artifact URI resolves, and the test proves it can fail.** The negative control restores the old mint and the test goes red (`check exit 101`). `hygiene.sh` caught 2 clippy `needless_borrow` errors and 4 `fmt` diffs this leaf introduced, on the toolchain CI runs — both repaired before the commit. **Zero `.snap` changes**: no `src/emit` or `src/gen` was touched, so the DUT stays byte-identical. |
| `2026-08-30` | `MCP-ARTIFACT-URI-RESOLUTION.0` | A clean-tree re-derivation at `e9fc9fb`: `analyze`, `introspect` and `generate` over one `anvil-mcp` stdio session; `resources/list`; `resources/read` on both URI forms; `cargo run -- --seed 7 --count 1 --introspect`; a byte comparison of the resolving resource against the on-disk artifact; `git grep` for every `anvil://artifact/` mint site. | **Confirmed on three publishing surfaces.** `analyze`, `introspect` and CLI `--introspect` all publish `…/<top>.sv`, which `resources/read` refuses with `unknown artifact part`; `resources/list`, `generate` and the `hunt` bundle all publish `…/sv`, which resolves and returns the 108,771-byte artifact byte-identical to the emitted file. Two mint sites, `src/introspect/mod.rs:342` and `:391`. **Registering the row breached `docs/TASK_TREE.md`'s ceiling** (20,738 B vs 20,480) and `LIVE-DOC-CONTAINMENT` went RED; repaired by trimming the one row over its 384 B budget (`REVERIFY-EXECUTABILITY`, 578 → 283 B, a `0033` shadow of its own tree file) to **20,415 B**. **And it moved a derived target**: `docs/tasks/`'s measured p90 multiplicand fell 23 → 19 because this tree has 3 nodes and the p90 index sits on a gap, tightening the per-part target 438 → 398 lines / 28,672 → 25,600 B (parts over target 49 → 51). Every refreshed number was taken from the checker's own refusal. All 13 doctrines PASS. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `MCP-ARTIFACT-URI-RESOLUTION.1` | `MCP-ARTIFACT-URI-RESOLUTION.1 — one mint for a resource URI, and a test that follows it` | Repairs both descriptor mint sites and factors the scheme into `introspect::artifact_resource_uri` + four part constants the resolver reads; adds `every_published_artifact_uri_resolves`; decision `0121`; schema §4/§6.6 and three book chapters corrected. |
| `MCP-ARTIFACT-URI-RESOLUTION.0` | `MCP-ARTIFACT-URI-RESOLUTION.0 — a published artifact URI the server refuses to read` | Registers this tree and its `docs/TASK_TREE.md` row. **No `src/` change.** |

## Re-derivation

```bash
cargo build --bin anvil-mcp
printf '%s\n' \
  '{"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}' \
  '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"introspect","arguments":{"seed":7}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"resources/list","params":{}}' \
  '{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"anvil://artifact/4c944cdf0c72a17f/mod_7_0000.sv"}}' \
  '{"jsonrpc":"2.0","id":4,"method":"resources/read","params":{"uri":"anvil://artifact/4c944cdf0c72a17f/sv"}}' \
  | ./target/debug/anvil-mcp
```

Response `1` publishes `artifact.sv.uri` ending `/mod_7_0000.sv`; response `2` advertises the
same artifact as `…/sv`; response `3` is an error; response `4` is the artifact. The `run_id`
is content-addressed and stable for `(seed 7, default knobs)` at this `schema_version`; if it
moves, take it from response `1`'s `request.run_id`.

## Changelog

- `2026-08-30` (`.0`, correction): **A citation that resolved, to the wrong leaf.** Asked
  whether the findings still held, a re-derivation found `.0`'s ceiling-breach decision citing
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.12` for both the prediction and the ownership,
  and it is neither: the prediction is the **sealed predecessor's** `.12`, and the current
  owner is **`-5.41`**, read from the registry field the gate actually reads rather than from
  `TOOLBOX.md` §10's prose. Corrected additively; the wrong text stands. **The finding
  survived and got better sourced** — the two other operations the debt's own record names are
  both already spent, re-measured today.

- `2026-08-30` (`.1`): **Closed on the same day it opened, and the ruling is the durable
  part.** `schema_version` does **not** move — argued against §7's own policy rather than
  chosen for convenience, with both costs stated. The scheme is minted once and the resolver
  reads the same constants. And the test that was missing now **follows** a published URI
  instead of rebuilding it, which is the shape that let an 800-test suite carry a dangling
  pointer through three surfaces.

- `2026-08-30`: **Created, from a defect met while using the surface.**
  `UNUSED-BITS-OF-SIGNAL.3` needed to read the artifact it had just analysed and could not
  follow the URI the analysis published. Registered rather than reported: a published pointer
  that returns `INVALID_PARAMS` is a defect in a delivered agent surface, and this repository
  fixes defects rather than logging them.
