# Task-tree collection index

<!-- GENERATED FILE — DO NOT EDIT.
     Source:     docs/tasks/ (`git ls-files`, via the part selector
                 `docs/live-doc-registry.json` declares)
     Regenerate: python3 scripts/gen_task_index.py
     Verify:     python3 scripts/gen_task_index.py --check
     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->

**What completeness means here.** This file is the *complete* front door of `docs/tasks/` —
a **generated index naming its reproducible source**, the second of the three proofs
[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../LIVE_DOCUMENT_SIZE_CONTAINMENT.md) accepts. Every
member is here, terminal ones included. The member set is the registry's own part selector
re-run against `git ls-files`, so this file cannot fall behind the collection without
failing a gate. [`docs/TASK_TREE.md`](TASK_TREE.md) remains the *workflow* document and the
live window over OPEN trees; it names this file as its completeness contract.

**What it is not.** Not a second copy of any tree's frontier
([`0042`](decisions/0042-task-tree-index-is-a-mixed-surface.md)): one identity row per
member, and nothing a tree file already says. Open a member for its frontier, or run
`python3 scripts/task_tree_digest.py` for the working set of every tree at any file size.

**Why the `Continuation` column is here.** A tree that reaches its per-part rollover trigger
is `sealed` and continued by a successor
([`0062`](decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)).
Both directions of that link are cells of the identity tuple below, so a rollover that names
its counterpart in only one file fails `ENUMERATION-PARITY` rather than passing quietly. A
`sealed` member's locator still reads `live`: it is closed to writes, not archived.

**Why the node ids are here, and where they are.** They are the domain in which every commit
subject's work-unit id resolves (`MEMORY_ARCHITECTURE.md` §8), and in which four registry
checks resolve their owner ids. A member that ever leaves this collection must not take that
domain with it, so the domain is held here and not only in the files — and it may **not** be
replaced by a resolution rule, because a departed tree file is gone where a rule would have
to reach it ([`0058`](decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md),
[`0059`](decisions/0059-a-projection-that-must-outlive-its-source.md) §(b)).

**How to reach one id.** The domain is a trie of **bounded** shards, ruled by
[`0080`](decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md): every emitted
file stays inside one read, and it is the id domain that leaves this file when it cannot —
because a reader holding one id opens **one** shard, where a reader asking *what the members
are* wants the whole table above. So descend the index below by the id's own tokens — the
tree id's hyphen-separated words, then its dot components — and scan the shard you land on.
**Do not bookmark a shard path:** the split is a pure recomputation, so a path moves when a
node divides.

## Members (99)

<!--enum:task-tree-identity-->
| Tree | Status | Roadmap lane | Nodes | Locator | Continuation |
| --- | --- | --- | --- | --- | --- |
| `ACCEPTANCE-DIVERGENCE-HUNTING` | `done` | Usability — acceptance-divergence bug-finder (north star, idea 2) | 11 | [live](tasks/ACCEPTANCE-DIVERGENCE-HUNTING.md) | — |
| `AGENT-INTROSPECTION-MCP` | `done` | Capability — agent-drivable introspection + MCP interface | 11 | [live](tasks/AGENT-INTROSPECTION-MCP.md) | — |
| `AGENT-MCP-EXPANSION` | `done` | Capability — agent/MCP interface breadth (post-AGENT-INTROSPECTION-MCP) | 10 | [live](tasks/AGENT-MCP-EXPANSION.md) | — |
| `AGGREGATE-ARRAY-PACKING` | `done` | Phase 5b follow-on — synthesizable aggregates (packed array) | 7 | [live](tasks/AGGREGATE-ARRAY-PACKING.md) | — |
| `BOOK-API-REFERENCE` | `done` | Docs / book — comprehensive API reference (owner-directed 2026-06-17) | 2 | [live](tasks/BOOK-API-REFERENCE.md) | — |
| `BOOK-EXAMPLES-RUNNABLE` | `done` | Quality — user-facing book correctness | 6 | [live](tasks/BOOK-EXAMPLES-RUNNABLE.md) | — |
| `BOOK-LANE-COVERAGE` | `done` | Documentation / book-sync (cross-cutting; no phase reopened) | 4 | [live](tasks/BOOK-LANE-COVERAGE.md) | — |
| `BOOK-LINK-INTEGRITY` | `closed` | Live-doc hygiene / book fidelity | 4 | [live](tasks/BOOK-LINK-INTEGRITY.md) | — |
| `BOOK-PARAGRAPH-BLOBS` | `active` | Live-doc hygiene / book fidelity | 9 | [live](tasks/BOOK-PARAGRAPH-BLOBS.md) | — |
| `BOOK-TEST-COUNT-SHADOWS` | `done` | Live-doc hygiene / shadow-enumeration residue | 3 | [live](tasks/BOOK-TEST-COUNT-SHADOWS.md) | — |
| `BOOTSTRAP-READ-CONTRACT` | `done` | Workflow / gate quality — session recovery | 6 | [live](tasks/BOOTSTRAP-READ-CONTRACT.md) | — |
| `BUG-HUNT-ORCHESTRATION` | `done` | Usability — turnkey bug-finder (north star, idea 1) | 12 | [live](tasks/BUG-HUNT-ORCHESTRATION.md) | — |
| `CAPABILITY-BREADTH-EXPANSION` | `active` | Capability / breadth — high value-per-effort RTL surface additions (north star) | 23 | [live](tasks/CAPABILITY-BREADTH-EXPANSION.md) | — |
| `CAPABILITY-LANE-OWNERSHIP` | `done` | Workflow / capability-lane task-tree ownership | 2 | [live](tasks/CAPABILITY-LANE-OWNERSHIP.md) | — |
| `CARGO-TMPDIR-SWEEP-REGRESSION` | `done` | Quality / live-doc + doctrine-check precision (no phase reopened) | 3 | [live](tasks/CARGO-TMPDIR-SWEEP-REGRESSION.md) | — |
| `CHANGES-ENTRY-PLACEMENT` | `closed` | Live-doc hygiene / evidence findability | 6 | [live](tasks/CHANGES-ENTRY-PLACEMENT.md) | — |
| `CI-GATE-HEALTH` | `active` | Workflow / gate quality — the E4 backstop | 27 | [live](tasks/CI-GATE-HEALTH.md) | — |
| `CI-PACKAGING-DISTRIBUTION` | `active` | Usability — drop-in CI packaging (north star, idea 5) | 6 | [live](tasks/CI-PACKAGING-DISTRIBUTION.md) | — |
| `CLAIM-PROSE-UNMEASURED` | `done` | Workflow / claim verification — the enforcement residue | 3 | [live](tasks/CLAIM-PROSE-UNMEASURED.md) | — |
| `CLAIM-VERIFICATION-ADOPTION` | `done` | Workflow / claim verification — the fifth portable architecture | 8 | [live](tasks/CLAIM-VERIFICATION-ADOPTION.md) | — |
| `COMBINATIONAL-SEMANTIC-IDENTITY` | `done` | NodeId as identity / full-factorization mode | 4 | [live](tasks/COMBINATIONAL-SEMANTIC-IDENTITY.md) | — |
| `CONE-DECOMPOSITION` | `done` | Code quality / maintainability — generator core readability | 8 | [live](tasks/CONE-DECOMPOSITION.md) | — |
| `CONTROL-SURFACE-HEALTH` | `active` | Workflow / gate quality — the control surface | 7 | [live](tasks/CONTROL-SURFACE-HEALTH.md) | — |
| `COVERAGE-INSTRUMENTATION` | `done` | Quality — test-discipline visibility | 4 | [live](tasks/COVERAGE-INSTRUMENTATION.md) | — |
| `COVERAGE-STEERED-GENERATION` | `done` | Usability / effectiveness — coverage-steered generation (north star, idea 6) | 19 | [live](tasks/COVERAGE-STEERED-GENERATION.md) | — |
| `DATED-COUNT-SWEEP-EXEMPTION` | `done` | Live-doc hygiene / shadow-enumeration residue | 4 | [live](tasks/DATED-COUNT-SWEEP-EXEMPTION.md) | — |
| `DIFFERENTIAL-SIMULATION` | `done` | Quality — signoff-level downstream consistency | 13 | [live](tasks/DIFFERENTIAL-SIMULATION.md) | — |
| `DOCTRINE-ENFORCEMENT-ADOPTION` | `done` | Workflow / mechanical doctrine enforcement | 7 | [live](tasks/DOCTRINE-ENFORCEMENT-ADOPTION.md) | — |
| `DOWNSTREAM-ADAPTER-EXPANSION` | `active` | Usability / breadth — more downstream tool reach (north star, idea 3) | 15 | [live](tasks/DOWNSTREAM-ADAPTER-EXPANSION.md) | — |
| `EMIT-SURFACE-INTERACTION-GATE` | `done` | Quality / signoff (steering gaps 1 + 3); serves `STRUCTURED-EMISSION-EXPANSION` | 6 | [live](tasks/EMIT-SURFACE-INTERACTION-GATE.md) | — |
| `ENDPOINT-IDENTITY-BOUNDARY` | `done` | NodeId as identity / full-factorization mode | 2 | [live](tasks/ENDPOINT-IDENTITY-BOUNDARY.md) | — |
| `EVIDENCE-BANK-DURABILITY` | `done` | Quality / evidence architecture (cross-cutting; no phase reopened) | 7 | [live](tasks/EVIDENCE-BANK-DURABILITY.md) | — |
| `HIERARCHY-AWARE-IDENTITY` | `done` | Phase 4 — Hierarchy | 6 | [live](tasks/HIERARCHY-AWARE-IDENTITY.md) | — |
| `HIERARCHY-DEDUP-PRUNE` | `done` | NodeId as identity / hierarchical module identity | 2 | [live](tasks/HIERARCHY-DEDUP-PRUNE.md) | — |
| `HIERARCHY-IDENTITY-BOUNDARY` | `done` | NodeId as identity / hierarchical module identity | 2 | [live](tasks/HIERARCHY-IDENTITY-BOUNDARY.md) | — |
| `HIERARCHY-SEMANTIC-IDENTITY` | `done` | NodeId as identity / hierarchical module identity | 4 | [live](tasks/HIERARCHY-SEMANTIC-IDENTITY.md) | — |
| `IDENTITY-DEEPENING` | `active` | NodeId as identity / full-factorization deepening | 16 | [live](tasks/IDENTITY-DEEPENING.md) | — |
| `INSTA-SNAPSHOTS` | `done` | Quality — reproducibility regressions | 4 | [live](tasks/INSTA-SNAPSHOTS.md) | — |
| `INSTRUMENT-CATALOGUE-MEMBERSHIP` | `active` | Workflow / retrieval — the front-door completeness leg | 4 | [live](tasks/INSTRUMENT-CATALOGUE-MEMBERSHIP.md) | — |
| `IR-TYPES-DECOMPOSITION` | `done` | Codebase hygiene / module ownership — owner-directed | 5 | [live](tasks/IR-TYPES-DECOMPOSITION.md) | — |
| `KNOB-ERGONOMICS-AND-PRESETS` | `active` | Usability — knob ergonomics + presets + full API steerability (north star, idea 4) | 10 | [live](tasks/KNOB-ERGONOMICS-AND-PRESETS.md) | — |
| `KNOWLEDGE-MAP-DOC` | `done` | Workflow / retrieval architecture | 4 | [live](tasks/KNOWLEDGE-MAP-DOC.md) | — |
| `LANE-OUT-FILENAME` | `done` | Quality / non-DUT lane CLI correctness (no phase reopened) | 2 | [live](tasks/LANE-OUT-FILENAME.md) | — |
| `LIVE-DOC-BOOK-ALIGNMENT` | `done` | Live docs / mdBook ↔ codebase alignment | 2 | [live](tasks/LIVE-DOC-BOOK-ALIGNMENT.md) | — |
| `LIVE-DOC-CODEBASE-ALIGNMENT` | `done` | Live docs / CODEBASE_ANALYSIS ↔ workspace alignment | 3 | [live](tasks/LIVE-DOC-CODEBASE-ALIGNMENT.md) | — |
| `LIVE-DOC-DRIFT-FIX` | `done` | Workflow / live-doc hygiene | 3 | [live](tasks/LIVE-DOC-DRIFT-FIX.md) | — |
| `LIVE-DOC-HYGIENE-BACKFILL` | `done` | Workflow / live-doc + task-tree hygiene | 3 | [live](tasks/LIVE-DOC-HYGIENE-BACKFILL.md) | — |
| `LIVE-DOC-IDENTITY-ALIGNMENT` | `done` | Live docs / NodeId identity status | 2 | [live](tasks/LIVE-DOC-IDENTITY-ALIGNMENT.md) | — |
| `LIVE-DOC-PATH-HYGIENE` | `done` | Workflow / live-doc hygiene | 2 | [live](tasks/LIVE-DOC-PATH-HYGIENE.md) | — |
| `LIVE-DOC-REGISTRY-SHADOWS` | `done` | Live-doc hygiene / shadow-enumeration residue | 4 | [live](tasks/LIVE-DOC-REGISTRY-SHADOWS.md) | — |
| `LIVE-DOC-ROADMAP-ALIGNMENT` | `done` | Live docs / roadmap follow-up status | 2 | [live](tasks/LIVE-DOC-ROADMAP-ALIGNMENT.md) | — |
| `LIVE-DOC-ROADMAP-LANE-STATUS-ALIGNMENT` | `done` | Live docs / roadmap owner-directed-lane status | 2 | [live](tasks/LIVE-DOC-ROADMAP-LANE-STATUS-ALIGNMENT.md) | — |
| `LIVE-DOC-TASK-TREE-INDEX-ALIGNMENT` | `done` | Live docs / task-tree index ↔ tree-file status alignment | 2 | [live](tasks/LIVE-DOC-TASK-TREE-INDEX-ALIGNMENT.md) | — |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2` | `sealed` | Workflow / doctrine adoption — live-document containment | 61 | [live](tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.md) | continues `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION`; successor `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3` | `sealed` | Workflow / doctrine adoption — live-document containment | 79 | [live](tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.md) | continues `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2`; successor `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4` | `sealed` | Workflow / doctrine adoption — live-document containment | 90 | [live](tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.md) | continues `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3`; successor `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5` |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5` | `deferred` | Workflow / doctrine adoption — live-document containment | 68 | [live](tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.md) | — |
| `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` | `sealed` | Workflow / doctrine adoption — live-document containment | 67 | [live](tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md) | successor `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2` |
| `LOCAL-REFERENCE-CACHE` | `active` | Workflow / tooling — local LRM grounding material | 3 | [live](tasks/LOCAL-REFERENCE-CACHE.md) | — |
| `MARKDOWN-TABLE-CONTINUITY` | `done` | Workflow / live-doc rendering fidelity | 5 | [live](tasks/MARKDOWN-TABLE-CONTINUITY.md) | — |
| `MEMORY-ARCHITECTURE-DOC` | `done` | Workflow / memory architecture | 6 | [live](tasks/MEMORY-ARCHITECTURE-DOC.md) | — |
| `MEMORY-IDENTITY-BOUNDARY` | `done` | NodeId as identity / full-factorization mode | 2 | [live](tasks/MEMORY-IDENTITY-BOUNDARY.md) | — |
| `MEMORY-STATE-IDENTITY` | `done` | NodeId as identity / full-factorization mode | 4 | [live](tasks/MEMORY-STATE-IDENTITY.md) | — |
| `MULTI-CLOCK-CDC` | `done` | Quality / Capability — relax the single-clock-domain invariant | 9 | [live](tasks/MULTI-CLOCK-CDC.md) | — |
| `NEGATIVE-CONTROL-HARNESS` | `closed` | Workflow / gate quality | 5 | [live](tasks/NEGATIVE-CONTROL-HARNESS.md) | — |
| `NEGATIVE-CONTROL-MODE-FIDELITY` | `done` | Workflow / gate quality | 4 | [live](tasks/NEGATIVE-CONTROL-MODE-FIDELITY.md) | — |
| `OVERFLOW-DESTINATION-INSTRUMENTATION` | `deferred` | Live-doc hygiene / doctrine-policy completeness | 12 | [live](tasks/OVERFLOW-DESTINATION-INSTRUMENTATION.md) | — |
| `PARITY-EXTRACTOR-ARM-SHAPE-GAP` | `closed` | Doctrine enforcement — a gate that under-verifies | 2 | [live](tasks/PARITY-EXTRACTOR-ARM-SHAPE-GAP.md) | — |
| `PARITY-EXTRACTOR-CHARSET-GAP` | `closed` | Doctrine enforcement — a gate that under-verifies | 3 | [live](tasks/PARITY-EXTRACTOR-CHARSET-GAP.md) | — |
| `PHASE-4-HIERARCHY` | `active` | Phase 4 — Hierarchy | 5 | [live](tasks/PHASE-4-HIERARCHY.md) | — |
| `PHASE-5-PARAMETERIZATION` | `done` | Phase 5 — Parameterization | 14 | [live](tasks/PHASE-5-PARAMETERIZATION.md) | — |
| `PHASE-5B-AGGREGATES` | `done` | Phase 5b — Synthesizable aggregates | 8 | [live](tasks/PHASE-5B-AGGREGATES.md) | — |
| `PHASE-6-ADVANCED-MOTIFS` | `done` | Phase 6 — Advanced motifs | 18 | [live](tasks/PHASE-6-ADVANCED-MOTIFS.md) | — |
| `PHASE-7-ORACLE-MICRODESIGN` | `done` | Phase 7 — Oracle-backed micro-design artifacts | 12 | [live](tasks/PHASE-7-ORACLE-MICRODESIGN.md) | — |
| `PHASE-8-FRONTEND-ACCEPT` | `done` | Phase 8 — Frontend/elaboration accept corpora | 10 | [live](tasks/PHASE-8-FRONTEND-ACCEPT.md) | — |
| `PHASE-9-MULTI-ARTIFACT-UMBRELLA` | `done` | Phase 9 — Multi-artifact ANVIL umbrella | 6 | [live](tasks/PHASE-9-MULTI-ARTIFACT-UMBRELLA.md) | — |
| `README-POLICY-ADOPTION` | `closed` | Workflow / live-doc hygiene — owner-directed README policy | 4 | [live](tasks/README-POLICY-ADOPTION.md) | — |
| `README-POLICY-PROVENANCE` | `done` | Live-doc hygiene / doctrine provenance | 2 | [live](tasks/README-POLICY-PROVENANCE.md) | — |
| `RESOURCE-SAFE-TOOLING` | `done` | Quality / workflow — resource-safe validation | 3 | [live](tasks/RESOURCE-SAFE-TOOLING.md) | — |
| `RESUME-POINTER-COMMIT-PATH-COUPLING` | `done` | Workflow / gate quality — commit path | 4 | [live](tasks/RESUME-POINTER-COMMIT-PATH-COUPLING.md) | — |
| `RESUME-POINTER-CONTRACT` | `closed` | Live-doc hygiene / memory-architecture | 3 | [live](tasks/RESUME-POINTER-CONTRACT.md) | — |
| `REVERIFY-EXECUTABILITY` | `active` | Workflow / claim verification — the re-derivation leg | 16 | [live](tasks/REVERIFY-EXECUTABILITY.md) | — |
| `ROADMAP-FOLLOWUP-OWNERSHIP` | `done` | Workflow / roadmap task-tree ownership | 2 | [live](tasks/ROADMAP-FOLLOWUP-OWNERSHIP.md) | — |
| `SEMANTIC-INTROSPECTION-EXPANSION` | `active` | Capability — deeper agent/introspection surface (extends AGENT-INTROSPECTION-MCP / AGENT-MCP-EXPANSION) | 73 | [live](tasks/SEMANTIC-INTROSPECTION-EXPANSION.md) | — |
| `SEQUENTIAL-COINDUCTIVE-IDENTITY` | `done` | NodeId as identity / full-factorization mode | 6 | [live](tasks/SEQUENTIAL-COINDUCTIVE-IDENTITY.md) | — |
| `SEQUENTIAL-IDENTITY` | `done` | NodeId as identity / full-factorization mode | 2 | [live](tasks/SEQUENTIAL-IDENTITY.md) | — |
| `SHADOW-ENUMERATION-SWEEP` | `closed` | Quality / defect-class elimination (cross-cutting; no phase reopened) | 8 | [live](tasks/SHADOW-ENUMERATION-SWEEP.md) | — |
| `SIGNOFF-AUTOMATION-EXPANSION` | `active` | Quality — downstream signoff automation breadth | 9 | [live](tasks/SIGNOFF-AUTOMATION-EXPANSION.md) | — |
| `SIGNOFF-SURFACE-EXPANSION` | `done` | Quality / signoff-level downstream confidence | 5 | [live](tasks/SIGNOFF-SURFACE-EXPANSION.md) | — |
| `STRUCTURED-EMISSION-EXPANSION-2` | `active` | Capability / breadth — richer structured emission (ROADMAP steering gap 1) | 12 | [live](tasks/STRUCTURED-EMISSION-EXPANSION-2.md) | continues `STRUCTURED-EMISSION-EXPANSION` |
| `STRUCTURED-EMISSION-EXPANSION` | `sealed` | Capability / breadth — richer structured emission (ROADMAP steering gap 1) | 76 | [live](tasks/STRUCTURED-EMISSION-EXPANSION.md) | successor `STRUCTURED-EMISSION-EXPANSION-2` |
| `SV-VERSION-TARGETING` | `done` | Capability / breadth — version-targeted synthesizable RTL (ROADMAP steering gaps 1 + 3) | 16 | [live](tasks/SV-VERSION-TARGETING.md) | — |
| `TASK-LEAF-COMMIT-SHADOW` | `active` | Live-doc hygiene / task-tree record integrity | 5 | [live](tasks/TASK-LEAF-COMMIT-SHADOW.md) | — |
| `UNGATED-PRACTICE-AUDIT` | `active` | Workflow / gate quality | 14 | [live](tasks/UNGATED-PRACTICE-AUDIT.md) | — |
| `USABILITY-LANE-OWNERSHIP` | `active` | Workflow — task-tree ownership of the owner-directed usability/capability lanes | 2 | [live](tasks/USABILITY-LANE-OWNERSHIP.md) | — |
| `USER-GUIDE-CLI-TABLE-SHADOW` | `closed` | Live-doc hygiene / shadow-enumeration residue | 8 | [live](tasks/USER-GUIDE-CLI-TABLE-SHADOW.md) | — |
| `VOLUME-DATA-LOCALITY` | `done` | Quality / data locality + path portability (cross-cutting; no phase reopened) | 9 | [live](tasks/VOLUME-DATA-LOCALITY.md) | — |
| `WORK-UNIT-ID-DOMAIN-GAP` | `done` | Workflow / gate quality — the work-unit id join key | 9 | [live](tasks/WORK-UNIT-ID-DOMAIN-GAP.md) | — |
| `WORKLOAD-MEMORY-SAFETY` | `done` | Quality / signoff — resource-safe generation (ANVIL's own runtime) | 6 | [live](tasks/WORKLOAD-MEMORY-SAFETY.md) | — |
<!--/enum:task-tree-identity-->

## Node id domain (1130)

One entry per top-level trie node. The ids themselves are in the shards; the pattern
`live_doc_inventory.LEAF_ID_RE` reads them there in the declaring files' own `- ID: `
syntax, and `ENUMERATION-PARITY` holds the union of every shard's fenced set against this
collection at exact parity in both directions.

- **acceptance** → [acceptance](TASK_TREE_INDEX-shards/acceptance.md) · 11 node ids
- **agent** → [agent](TASK_TREE_INDEX-shards/agent.md) · 21 node ids
- **aggregate** → [aggregate](TASK_TREE_INDEX-shards/aggregate.md) · 7 node ids
- **book** → [book](TASK_TREE_INDEX-shards/book.md) · 28 node ids
- **bootstrap** → [bootstrap](TASK_TREE_INDEX-shards/bootstrap.md) · 6 node ids
- **bug** → [bug](TASK_TREE_INDEX-shards/bug.md) · 12 node ids
- **capability** → [capability](TASK_TREE_INDEX-shards/capability.md) · 25 node ids
- **cargo** → [cargo](TASK_TREE_INDEX-shards/cargo.md) · 3 node ids
- **changes** → [changes](TASK_TREE_INDEX-shards/changes.md) · 6 node ids
- **ci** → [ci](TASK_TREE_INDEX-shards/ci.md) · 33 node ids
- **claim** → [claim](TASK_TREE_INDEX-shards/claim.md) · 11 node ids
- **combinational** → [combinational](TASK_TREE_INDEX-shards/combinational.md) · 4 node ids
- **cone** → [cone](TASK_TREE_INDEX-shards/cone.md) · 8 node ids
- **control** → [control](TASK_TREE_INDEX-shards/control.md) · 7 node ids
- **coverage** → [coverage](TASK_TREE_INDEX-shards/coverage.md) · 23 node ids
- **dated** → [dated](TASK_TREE_INDEX-shards/dated.md) · 4 node ids
- **differential** → [differential](TASK_TREE_INDEX-shards/differential.md) · 13 node ids
- **doctrine** → [doctrine](TASK_TREE_INDEX-shards/doctrine.md) · 7 node ids
- **downstream** → [downstream](TASK_TREE_INDEX-shards/downstream.md) · 15 node ids
- **emit** → [emit](TASK_TREE_INDEX-shards/emit.md) · 6 node ids
- **endpoint** → [endpoint](TASK_TREE_INDEX-shards/endpoint.md) · 2 node ids
- **evidence** → [evidence](TASK_TREE_INDEX-shards/evidence.md) · 7 node ids
- **hierarchy** → [hierarchy](TASK_TREE_INDEX-shards/hierarchy.md) · 14 node ids
- **identity** → [identity](TASK_TREE_INDEX-shards/identity.md) · 16 node ids
- **insta** → [insta](TASK_TREE_INDEX-shards/insta.md) · 4 node ids
- **instrument** → [instrument](TASK_TREE_INDEX-shards/instrument.md) · 4 node ids
- **ir** → [ir](TASK_TREE_INDEX-shards/ir.md) · 5 node ids
- **knob** → [knob](TASK_TREE_INDEX-shards/knob.md) · 10 node ids
- **knowledge** → [knowledge](TASK_TREE_INDEX-shards/knowledge.md) · 4 node ids
- **lane** → [lane](TASK_TREE_INDEX-shards/lane.md) · 2 node ids
- **live** → [live](TASK_TREE_INDEX-shards/live.md) · 390 node ids
- **local** → [local](TASK_TREE_INDEX-shards/local.md) · 3 node ids
- **markdown** → [markdown](TASK_TREE_INDEX-shards/markdown.md) · 5 node ids
- **memory** → [memory](TASK_TREE_INDEX-shards/memory.md) · 12 node ids
- **multi** → [multi](TASK_TREE_INDEX-shards/multi.md) · 9 node ids
- **negative** → [negative](TASK_TREE_INDEX-shards/negative.md) · 9 node ids
- **overflow** → [overflow](TASK_TREE_INDEX-shards/overflow.md) · 12 node ids
- **parity** → [parity](TASK_TREE_INDEX-shards/parity.md) · 5 node ids
- **phase** → [phase](TASK_TREE_INDEX-shards/phase.md) · 73 node ids
- **readme** → [readme](TASK_TREE_INDEX-shards/readme.md) · 6 node ids
- **resource** → [resource](TASK_TREE_INDEX-shards/resource.md) · 3 node ids
- **resume** → [resume](TASK_TREE_INDEX-shards/resume.md) · 7 node ids
- **reverify** → [reverify](TASK_TREE_INDEX-shards/reverify.md) · 16 node ids
- **roadmap** → [roadmap](TASK_TREE_INDEX-shards/roadmap.md) · 2 node ids
- **semantic** → [semantic](TASK_TREE_INDEX-shards/semantic.md) · 73 node ids
- **sequential** → [sequential](TASK_TREE_INDEX-shards/sequential.md) · 8 node ids
- **shadow** → [shadow](TASK_TREE_INDEX-shards/shadow.md) · 8 node ids
- **signoff** → [signoff](TASK_TREE_INDEX-shards/signoff.md) · 14 node ids
- **structured** → [structured](TASK_TREE_INDEX-shards/structured.md) · 88 node ids
- **sv** → [sv](TASK_TREE_INDEX-shards/sv.md) · 16 node ids
- **task** → [task](TASK_TREE_INDEX-shards/task.md) · 5 node ids
- **ungated** → [ungated](TASK_TREE_INDEX-shards/ungated.md) · 14 node ids
- **usability** → [usability](TASK_TREE_INDEX-shards/usability.md) · 2 node ids
- **user** → [user](TASK_TREE_INDEX-shards/user.md) · 8 node ids
- **volume** → [volume](TASK_TREE_INDEX-shards/volume.md) · 9 node ids
- **work** → [work](TASK_TREE_INDEX-shards/work.md) · 9 node ids
- **workload** → [workload](TASK_TREE_INDEX-shards/workload.md) · 6 node ids
