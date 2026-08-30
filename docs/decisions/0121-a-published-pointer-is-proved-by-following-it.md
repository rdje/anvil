---
id: a-published-pointer-is-proved-by-following-it
title: A published pointer is proved by **following** it — and repairing a value that never resolved is not a schema event
answers:
  - "does repairing a broken uri bump schema_version"
  - "why did the artifact sv uri not resolve"
  - "what is the anvil artifact resource uri scheme"
  - "which artifact parts does resources read accept"
  - "how do i test that a published uri works"
  - "why did no test catch the dangling artifact uri"
  - "does a bug fix to a field value change the introspection schema"
date: 2026-08-30
status: accepted
tags: [decision, mcp, introspection, schema-versioning, testing, defect]
evidence: src/introspect/mod.rs `artifact_resource_uri` + the four `ARTIFACT_PART_*` constants (the single mint); src/mcp/mod.rs `every_published_artifact_uri_resolves` (the test that follows rather than constructs); docs/AGENT_INTROSPECTION_SCHEMA.md §4 and §6.6 (the contract the code now meets); docs/tasks/MCP-ARTIFACT-URI-RESOLUTION.md (`.0` the measurement, `.1` this repair)
reverify: "grep -qF 'pub fn artifact_resource_uri' src/introspect/mod.rs && grep -qF 'fn every_published_artifact_uri_resolves' src/mcp/mod.rs && test $(grep -c 'format!(.anvil://artifact/' src/introspect/mod.rs) -eq 1 && grep -qE 'SCHEMA_VERSION: &str = .1[.]31.;' src/introspect/mod.rs   # FOUR STRUCTURAL LEGS. Leg 1 is the single mint this record is about; leg 2 is the test whose ABSENCE let the defect ship, asserted by name because the repair without it repeats. Leg 3 is the factorization stated as a COUNT rather than as prose -- exactly one raw format! of the scheme survives in the producing module, and it is inside artifact_resource_uri itself, so a fifth copy growing back fails here; the count is the claim. Leg 4 pins the schema version this record rules did NOT move, so a later bump has to come past this record rather than around it. [AMENDED 2026-08-30 AT UNUSED-BITS-OF-SIGNAL.4a2, ADDITIVELY PER 0056: THE PIN FIRED, WHICH IS THE ONLY REASON THIS SENTENCE EXISTS. .4a2 bumped 1.30 -> 1.31 to surface three additive #[serde(default)] Metrics fields, the leg went red, and the bump came past this record -- the Corrections section below. The pin now reads 1.31; the ASSERTION is unchanged, which is that no bump happens silently.] THE DEFECT ITSELF IS DELIBERATELY NOT RE-DERIVED HERE: proving the URI resolves requires RUNNING the server and reading a resource, which is a process spawn, so it sits in the ineligible half 0117 measures. Its command is in the ## Re-derivation section and it is one cargo test. DATED OBSERVATION per 0114, 2026-08-30: before this repair, MCP analyze, MCP introspect and CLI --introspect all published anvil://artifact/<run_id>/<top>.sv and resources/read returned INVALID_PARAMS unknown artifact part; resources/list, generate and the hunt bundle published .../sv, which resolved. Five independent format! sites minted the scheme; one disagreed."
---

# 0121 — A published pointer is proved by following it

- Date: `2026-08-30`
- Status: accepted
- Owning tree: `MCP-ARTIFACT-URI-RESOLUTION.1`

## Context

[`MCP-ARTIFACT-URI-RESOLUTION.0`](../tasks/MCP-ARTIFACT-URI-RESOLUTION.md) measured a defect
found while *using* the introspection surface: the `ArtifactDescriptor` every introspection
document carries published `anvil://artifact/<run_id>/<top>.sv`, and `resources/read` has
only ever accepted `sv` / `introspection` / `manifest` / `analysis/<query>`. Three publishing
surfaces were affected — MCP `analyze`, MCP `introspect`, CLI `--introspect` — while
`resources/list`, `generate` and the `hunt` reproducer bundle published the resolving form.

`docs/AGENT_INTROSPECTION_SCHEMA.md` §4's own example showed the dangling form, and §6.6
described it as a pointer *"the agent fetches the full `.sv` deliberately as a resource"* —
which it could not.

## Decision

**(a) `…/sv` is canonical, and the vote was never close.** The resolver, `resources/list`,
`generate` and the `hunt` bundle all use it; one struct did not. The two mint sites in
`src/introspect/mod.rs` are repaired.

**(b) THE REPAIR IS THE FACTORIZATION, NOT THE TWO CHARACTERS.** Five call sites across three
modules each `format!`ed the scheme for themselves, which is what let one drift. There is now
one mint — `introspect::artifact_resource_uri(run_id, part)` — and four `ARTIFACT_PART_*`
constants that the **resolver's own match arms** read, so producer and consumer share one
vocabulary instead of two that happened to agree. **The honest limit is stated in the code:**
nothing type-checks a `&str` against a match arm, so this does not make a mismatch impossible.
It makes the scheme *edit-once*, which is the property that was missing.

**(c) THIS DOES NOT MOVE `schema_version`, and the argument is the point.** §7's MAJOR clause
covers removing or renaming a field, changing its type, units or meaning, and *any change a
pinned consumer could misread*. None applies. The field, its type and its meaning — *where to
fetch the SV* — are unchanged; what changed is that the value now satisfies the contract §6.6
already stated. **A bump would assert that the contract changed, when what happened is that
the implementation had never met it** — and on that reading every bug fix becomes a schema
event.

Two things make the ruling stronger rather than merely convenient, and both are recorded so a
later reader can disagree with the reasoning rather than guess at it:

- **The honest cost, stated:** a consumer that parsed the module name **out of the URI string**
  does break. It was parsing a pointer it could not follow, and `artifact.top` has always
  carried that name — but it is a real break and it is not hidden here.
- **A bump would also churn every `run_id`.** §3's content address hashes `schema_version`, so
  `1.30 → anything` re-addresses every artifact in the repository and every recorded id, for a
  change that adds no new truth. That is a worse outcome than the defect was.

**(d) THE TEST IS THE HALF THAT STOPS THIS RETURNING, AND ITS SHAPE IS THE FINDING.** Every
resource test in `src/mcp/mod.rs` `format!`s the URI it is about to read. Those tests prove the
**resolver** works and say nothing about whether a **document** points at something real —
which is exactly the seam the defect lived in, and why a 800-test suite never saw it.
`every_published_artifact_uri_resolves` takes each URI **out of the document that published
it** and feeds that exact string back, which is the only thing an agent can do with a pointer.
It covers `introspect`, `analyze`, `generate`, `resources/list`, and — through a hierarchy
config — the **design** descriptor, the second mint site, which had the same bug and no test
of its own. It also asserts the `bytes` hint against the fetched length, so the descriptor's
two fields have to describe the same object.

## Consequences

- A published pointer is now readable verbatim on every surface. The book's three stale
  examples (`api-tools.md`, `agent-mcp.md`, `api-introspection.md`) and the schema doc's §4
  example are corrected — they had all copied the dangling form.
- **The general rule, worth more than the incident:** *a test that constructs the artifact it
  validates measures one side of a join.* Where a producer publishes a handle and a consumer
  resolves one, the test has to carry the handle across. This is `TOOLBOX.md` §11's *a mention
  is not an invocation* on a fourth axis — there the predicate had to read the caller; here it
  has to read the **publisher**.
- Nothing gates the class. This is one test over one scheme, not a doctrine: a check that
  "every published URI resolves" would have to start a server and read resources, which
  `DOCTRINE_ENFORCEMENT.md` §4(3)/(4) puts out of reach. `cargo test` is the oracle.

## Corrections

### (a) Leg 4's pin FIRED at `1.30 → 1.31`, and the bump is admitted where this record's was not

**Additive per [`0056`](0056-citation-pointer-repair-versus-claim-rewrite.md); §(c) stands as
landed and this section governs the pin, not the ruling.** `UNUSED-BITS-OF-SIGNAL.4a2`
(`2026-08-30`) surfaced three new `Metrics` fields — the per-op static-fold counters — and
`schema_version` moved `1.30 → 1.31`. Leg 4 went **red on that commit**, before it was staged,
which is exactly the behaviour the leg was written for: *a later bump has to come past this
record rather than around it.*

**Nothing in §(c) is withdrawn.** That ruling is about a **bug fix** — a field whose value had
never satisfied the contract §6.6 already stated — and its argument is that bumping there would
assert a contract change that did not happen. `.4a2` is the other case, and
`docs/AGENT_INTROSPECTION_SCHEMA.md` §7 rules it in terms: *"surfacing struct fields that are
added with `#[serde(default)]`"* is an additive MINOR bump. New published keys **are** a
contract change; a repaired value is not.

**§(c)'s second bullet — the `run_id` churn — is real here and is the accepted cost.** §3's
content address hashes `schema_version`, so every artifact in the repository and every recorded
`run_id` is re-addressed by this bump. That was an argument against churning for **no new
truth**; `.4a2` adds three published facts, and every prior additive MINOR bump paid the same
price for the same reason. Stated rather than left for a reader to rediscover from a changed id.

## Re-derivation

```bash
cargo test --lib mcp::tests::every_published_artifact_uri_resolves     # the join
bash scripts/negative_control.sh probe src/introspect/mod.rs \
  's/uri: artifact_resource_uri\(&run_id, ARTIFACT_PART_SV\),/uri: format!("anvil:\/\/artifact\/{run_id}\/{}.sv", "x"),/g' \
  fires cargo test --lib mcp::tests::every_published_artifact_uri_resolves
```

The second command restores the defect and requires the test to **fire** — measured
`2026-08-30` as `PROBE OK: expected fires, observed fires (check exit 101)`. A test that
passes both with and without the fix would be checking nothing, which is the failure
[`0047`](0047-negative-control-carrier-is-the-mutation.md) exists to catch.
