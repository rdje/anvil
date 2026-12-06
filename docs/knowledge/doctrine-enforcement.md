---
id: doctrine-enforcement
title: ANVIL's doctrines are mechanically enforced by scripts/check_doctrines.sh (the registry+driver)
answers:
  - "how are ANVIL's doctrines enforced"
  - "what is scripts/check_doctrines.sh"
  - "where is the doctrine registry and driver"
  - "how do I add a new enforced doctrine"
  - "what doctrines does the driver check"
  - "is task-tree ownership of code mechanically gated"
  - "what runs in the pre-commit hook and CI"
  - "what is TOOLBOX.md"
  - "where are ANVIL's own diagnostic tools listed"
  - "how do I run the doctrine checks"
  - "what is CODE-CHANGE-EVIDENCE / TASK-TREE-OWNERSHIP"
  - "what is the fourth portable architecture"
date: 2026-06-22
status: current
tags: [doctrine, enforcement, ci, hooks, task-tree, toolbox, process, portability]
reverify: bash scripts/check_doctrines.sh
evidence: DOCTRINE_ENFORCEMENT.md; scripts/check_doctrines.sh; scripts/check_diagnosis_evidence.sh (retired at 0053 with the live-doc it asserted; read it at git show 614ad7e:scripts/check_diagnosis_evidence.sh); scripts/check_task_tree_ownership.sh; scripts/check_memory_architecture.sh; scripts/check_no_boot_volume_refs.sh; scripts/check_evidence_citations.sh; scripts/check_enumeration_parity.sh; knowledge-map/scripts/check_knowledge_map.sh; TOOLBOX.md; .githooks/pre-commit; .github/workflows/ci.yml; docs/decisions/0026-doctrine-enforcement-adoption.md; docs/decisions/0033-shadow-enumeration-classification.md; docs/tasks/DOCTRINE-ENFORCEMENT-ADOPTION.md
---

ANVIL enforces every load-bearing doctrine with a deterministic check run from
one registry+driver, `scripts/check_doctrines.sh` (the fourth portable
architecture; standard `DOCTRINE_ENFORCEMENT.md`, decision `0026`). The driver
collects all results, meta-checks each registered check exists+executable
(`REGISTRY ERROR` on a dangling entry), prints a per-doctrine PASS/FAIL report,
and exits nonzero on any breach. The live registry (kept in parity with the
driver by `ENUMERATION-PARITY` itself; no count is stated here because a number
beside a list is a second copy of it):

- <!--enum:doctrine-ids-->`MEMORY-ARCH` → `scripts/check_memory_architecture.sh` (structural).
- `KNOWLEDGE-MAP` → `knowledge-map/scripts/check_knowledge_map.sh` (structural).
- `TASK-TREE-OWNERSHIP` → `scripts/check_task_tree_ownership.sh` (structural,
  scope-aware: a staged code change must co-stage an owning `docs/tasks/*.md`).
  **Since decision `0053` this is the SOLE live-doc evidence leg.** The retired
  `CODE-CHANGE-EVIDENCE` asserted `CHANGES.md` co-staging, and when that file
  was retired its last assertion went with it — the requirement did not weaken,
  it collapsed onto the leaf that `DOCTRINE_ENFORCEMENT.md` §6 already named as
  the home of the measured result (`feedback_full_factorization`).
- `NO-BOOT-VOLUME-REFS` → `scripts/check_no_boot_volume_refs.sh` (structural:
  no tracked file points at the boot volume; `temp_dir()` confined to
  `src/paths.rs`; decision `0031`).
- `EVIDENCE-CITATIONS` → `scripts/check_evidence_citations.sh` (structural,
  fail-closed: every cited evidence bank is digest-backed or classified;
  decision `0030`).
- `ENUMERATION-PARITY` → `scripts/check_enumeration_parity.sh` (structural:
  every declared docs/script enumeration pair matches the set it mirrors —
  including this list; decision `0033`).
- `README-GROWTH` → `scripts/check_readme_growth.sh` (structural: `README.md`
  stays a landing page within its reviewed line **and** byte caps, with the
  project-owned `README_POLICY.md` beside it; decision `0036`, owner directive
  `2026-07-30`. Not scope-aware — landing-page size is a property of the
  tree, not of a change).
- `TABLE-RENDER-FIDELITY` → `scripts/check_markdown_tables.sh` (structural: no
  tracked `*.md` table row over-splits past its header, because GFM drops the
  excess cells and that content never reaches a rendered page —
  `OVERFLOW-DESTINATION-INSTRUMENTATION.6` measured **36** such rows dropping
  **57,283** characters. Escape-aware and fence-aware; deliberately silent on
  rows with FEWER cells, which the spec pads without losing anything. A SECOND
  assertion since `MARKDOWN-TABLE-CONTINUITY.4`: a line that reads as a table
  row and is in NO table — a GFM table ends at the first non-row line, so a
  blank line ends it and later `|`-lines render as literal pipe-text or are
  absorbed into a preceding blockquote by lazy continuation. `.1` measured 33
  such rows / 36,458 B, **five of them this registry's own table**. Placed here
  rather than in an eleventh doctrine because this doctrine already owns
  markdown well-formedness and its parser already walks every table; negative-
  controlled on a constructed fixture by `scripts/control_markdown_tables.sh`).
- `BOOK-CITATIONS` → `scripts/check_book_citations.py` (structural, matches the
  pinned count of repository references outside chapter provenance and permits reductions).
- `BOOK-LINK-TARGETS` → `scripts/check_book_link_targets.sh` (structural: every
  markdown link target in `book/src` resolves to a real file **inside**
  `book/src` — decision `0046`. mdBook rewrites `.md` → `.html`, so a link out
  of the book renders dead while resolving on GitHub, and `mdbook build` exits
  `0`. **Escape is tested before existence**, because *"does the target exist?"*
  passes the defect: the repo-root file *does* exist. Source-level, so no
  `mdbook` is required; count-floored on a **derived** floor (`SUMMARY.md` must
  link every chapter); whole-file rather than line-wise, because a link's text
  may wrap across a newline; fence-aware. Anchors deliberately out of
  scope).
- `ARCHIVE-RETRIEVAL` → `scripts/verify_changes_archive.sh` (structural: every
  `docs/archive/` descriptor's retired content is still retrievable — the
  locator resolves, `git show` succeeds, and the bytes reproduce the declared
  line/byte/SHA-256 identity; decision `0053`. The digest leg is what makes it
  an **oracle** rather than a presence check: a descriptor can be edited, a
  digest cannot be made to match content that is not there. Count-floored, so
  an empty `docs/archive/` fails loudly instead of passing vacuously. Not
  scope-aware — a shallow re-clone or a history rewrite breaks retrievability
  without touching the directory).
- `WORKFLOW-PARSE` → `scripts/check_workflow_parse.sh` (structural: every
  tracked `.github/workflows/*` and `action.yml` PARSES and carries at least one
  mapping document; `CI-GATE-HEALTH.7`. A plain YAML scalar cannot hold a
  colon-space, so an ordinary `run: echo "… clean: no …"` aborts the whole
  document — that landed `2026-06-21` and the workflow had never once parsed
  seven weeks later, because nothing here opened `.github/workflows/` with a
  parser and the gate that would have caught it is CI, which could not start.
  Ruby psych, because python3 here has no pyyaml; `Psych.parse_stream`, so the
  verdict is pure syntax. **No parser installed is a LOUD FAILURE, never a
  skip.** The mapping half is anti-vacuity: an empty file parses into zero
  documents. Not scope-aware; count-floored; negative-controlled on a
  constructed fixture by `scripts/control_workflow_parse.sh`, 13
  rows).
- `LIVE-DOC-CONTAINMENT` → `scripts/check_live_doc_containment.py` (structural: the
  live-document size-containment control plane is finite and every governed surface
  obeys it — `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`, decision `0052`, registered at
  `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`. Twelve legs in two halves, and the
  ORDER is load-bearing: `L1`–`L9` validate the registry as a DOCUMENT, and only if all
  nine hold do `C1`–`C3` assert compliance — asserting surfaces against a control plane
  nothing validated is §9's vacuous pass arriving through the INPUT, the one direction
  *delete the subject* cannot find. THREE exit codes, not two: `2` means no verdict was
  reached, a named input from `.10d` where an unhandled `FileNotFoundError` exited `1`,
  the code a real breach uses. Not scope-aware, like `README-GROWTH`. Its debt leg holds
  the DECLARATION and not the measurement, ruled at `-3.33` ⇒ decision `0083`, with the
  pin compared across revisions on `0067`'s basis imported from `part_change_gate.py`.
  **THE FIRST NON-SHELL CHECK**, which is why the driver now executes a registered check
  directly instead of under `bash`: §4(1) says *any executable* and §4 closes with *any
  language*, so hardcoding an interpreter made a check's language a property of the
  driver. A shebang meta-check was added beside the existing `-x` one, since direct
  execution is what consults it. 49 rung-R1 `--self-test` rows on a constructed
  registry; 0.35–0.46 s against the driver's 15.1 s).
- `PASS-ORDER-CLAIMS` → `scripts/check_pass_order_claims.sh` (structural). A published
  *"runs last"* claim whose subject is read STRUCTURALLY names the last member of the
  scope its own sentence declares, joined against the order `src/gen/mod.rs` executes.
  **The first doctrine here whose subject is a claim in prose**, registrable only
  because it is a JOIN and not a predicate over prose — §9's cheap test (*two verbatim
  copies must get the same verdict*) passes by construction. A prose-only subject is
  reported, not gated; `docs/tasks/`, `DEVELOPMENT_NOTES.md` and the record layers are
  exempt because their contract forbids an in-place claim repair (`0056`). Cost
  re-measured at `-2.4d`: **1.31 s warm** (median of 4) against the driver's **21.48 s**
  uncontended — the published 1.08 s and 31.02 s were single samples and neither
  reproduced — with a rebuild after a real source edit observed at **97.56 s**, the case
  the original cost argument never measured (`-2.4f`).
- `TREE-FORMATTED` → `scripts/check_tree_formatted.sh` (structural, scope-aware). The
  tracked Rust source is formatted under the toolchain `ci.yml` pins, READ through
  `scripts/workflow_env.sh` rather than remembered. `cargo fmt --all --check` was red at
  `HEAD` for **five** commits and only E4 could see it. `0108` refused a doctrine over an
  **act**; *is the tree formatted* is a **state** of tracked files. **The only check here
  that shells to a toolchain**, so scope-awareness is what makes it affordable: a
  pure-docs commit is exempt and needs no `rustup`. Cost **0.40 s** median against the
  driver's **22.26 s** — 1.8 %, and not a compile. Three outcomes (`0`/`1`/`2`); the
  driver sees two, and §4(2)'s message separates them.<!--/enum:doctrine-ids-->

The two code-scoped checks exempt pure docs / workflow commits (they govern only
`src/`/`tests/`/`examples/`/`build.rs`/`Cargo.toml`/`Cargo.lock`). `.githooks/pre-commit`
(E3) and `.github/workflows/ci.yml` (E4) both run the driver. They are structural
co-staging proxies; the un-fakeable oracle leg is the `cargo test` + `tool_matrix`
re-run at `COMMIT.md`/CI and the `commit-msg` leaf-id gate (`DOCTRINE_ENFORCEMENT.md`
§6.1/§9). Add a doctrine = write `scripts/check_<id>.sh` (the §4 contract) + one
registry line. ANVIL's own bug-pinpointing instruments + the acceptance-checklist a
code change must satisfy are in the companion `TOOLBOX.md`.
