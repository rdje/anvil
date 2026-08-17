#!/usr/bin/env bash
#
# scripts/check_doctrines.sh — ANVIL's doctrine-enforcement registry + driver.
#
# See DOCTRINE_ENFORCEMENT.md. This is the single general enforcer for portable
# architecture #4: it runs every registered doctrine check, COLLECTS ALL RESULTS
# (it does not stop at the first failure), META-CHECKS that each registered check
# exists and is executable (so a registry entry is never a dangling promise),
# prints a per-doctrine PASS/FAIL report, and exits nonzero iff any check failed.
#
# Called by .githooks/pre-commit (E3) and .github/workflows/ci.yml (E4). The same
# driver fires identically no matter which harness (or human) made the commit.
#
# Add a doctrine = write scripts/check_<id>.sh obeying the DOCTRINE_ENFORCEMENT.md
# §4 contract (exit code is the verdict; deterministic; scope-aware where relevant;
# reads the repo, mutates nothing) and add one line to the DOCTRINES array below.
#
# NOTE: deliberately NOT `set -e` — the driver must run every check and aggregate.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

# --- Registry: "id|what-it-proves|path/to/check.sh" (the single source of truth) ---
# Mirror DOCTRINE_ENFORCEMENT.md §10. Heavy oracle doctrines (tests/snapshots.rs
# byte-identical reproducibility, the tool_matrix --<surface>-gate downstream gates)
# stay where they re-execute the real generator + tools (cargo test / local matrix
# per COMMIT.md) and are referenced there, not duplicated into this fast gate.
DOCTRINES=(
  "MEMORY-ARCH|durable 4-layer memory-architecture invariants (MEMORY_ARCHITECTURE.md §9), including layer B's frontier being single-valued and agreeing with its own nodes (.26)|scripts/check_memory_architecture.sh"
  "KNOWLEDGE-MAP|the derived KNOWLEDGE_MAP.md is in sync with its fact sources|knowledge-map/scripts/check_knowledge_map.sh"
  "TASK-TREE-OWNERSHIP|a staged code change co-stages an owning docs/tasks/*.md task file, which carries its Verification Log — the sole live-doc evidence leg since CHANGES.md was retired (2026-05-17 doctrine; COMMIT.md task-tree rule #2); non-code commits exempt|scripts/check_task_tree_ownership.sh"
  "NO-BOOT-VOLUME-REFS|no tracked file stores on or points at the boot volume, and std::env::temp_dir() is confined to src/paths.rs (decision 0031); policy docs + append-only history exempt|scripts/check_no_boot_volume_refs.sh"
  "EVIDENCE-CITATIONS|every cited evidence bank is digest-backed under docs/evidence/ or explicitly classified in its frozen inventory (decision 0030 + its 2026-07-30 amendment); the grandfathered list cannot grow|scripts/check_evidence_citations.sh"
  "ENUMERATION-PARITY|every declared docs/script enumeration pair is in parity with the set it mirrors (decision 0033); classified pairs only — this is not a shadow detector|scripts/check_enumeration_parity.sh"
  "README-GROWTH|README.md stays a landing page within its reviewed line and byte caps, and the project-owned README_POLICY.md exists beside it (decision 0036; owner directive 2026-07-30, recorded in README_POLICY.md)|scripts/check_readme_growth.sh"
  "TABLE-RENDER-FIDELITY|no tracked *.md table row over-splits past its header, since GFM drops the excess cells and that content never reaches a rendered page (OVERFLOW-DESTINATION-INSTRUMENTATION.6 measured 36 such rows dropping 57,283 characters); escape-aware and fence-aware, silent on short rows|scripts/check_markdown_tables.sh"
  "BOOK-LINK-TARGETS|every markdown link target in book/src resolves to a real file INSIDE book/src (decision 0046) — mdBook rewrites .md to .html, so a link out of book/src renders dead while resolving on GitHub, and mdbook build exits 0 on it; source-level so no mdbook is needed, count-floored, fence-aware, anchors deliberately out of scope|scripts/check_book_link_targets.sh"
  "WORKFLOW-PARSE|every tracked .github/workflows/* and action.yml PARSES (ruby psych) and carries at least one mapping document, so GitHub can schedule it at all (CI-GATE-HEALTH.7). A plain YAML scalar cannot hold a colon-space, which kept a workflow from ever running for 7 weeks while nothing in the repo opened .github/workflows/ with a parser; no parser installed is a LOUD FAILURE, never a skip|scripts/check_workflow_parse.sh"
  "ARCHIVE-RETRIEVAL|every docs/archive/ descriptor's retired content is still RETRIEVABLE — the locator resolves, git show succeeds, and the bytes reproduce the declared line/byte/SHA-256 identity (decision 0053). A version object is conditional retention, not a self-proving archive; count-floored, so an empty docs/archive/ fails rather than passes vacuously|scripts/verify_changes_archive.sh"
  "LIVE-DOC-CONTAINMENT|the live-document size-containment control plane is finite and every governed surface obeys it (LIVE_DOCUMENT_SIZE_CONTAINMENT.md, decision 0052) — the registry validates as a DOCUMENT (canonical form, closed schema/kind/lifecycle domains, fail-closed record keys, both limit tiers well-formed, an entered transition debt naming its record and holding its pin across revisions, tracked declared paths) and every surface sits inside its INCLUSIVE ceiling with an owned remediation and a registered generation/retrieval control. Unconditional like README-GROWTH: a breach arrives by revert or merge|scripts/check_live_doc_containment.py"
)

fail=0
meta_fail=0
declare -a results=()

note() { printf '[doctrines] %s\n' "$1" >&2; }

for entry in "${DOCTRINES[@]}"; do
  id="${entry%%|*}"
  rest="${entry#*|}"
  proves="${rest%%|*}"
  script="${rest##*|}"

  # Meta-check: a registered check must exist and be executable (no dangling promise).
  if [[ ! -f "${script}" ]]; then
    note "META-FAIL: ${id} — registered check missing: ${script}"
    results+=("META  ${id}  (${script} missing)")
    meta_fail=1; fail=1
    continue
  fi
  if [[ ! -x "${script}" ]]; then
    note "META-FAIL: ${id} — registered check not executable: ${script} (chmod +x it)"
    results+=("META  ${id}  (${script} not executable)")
    meta_fail=1; fail=1
    continue
  fi
  # Meta-check: it must carry a shebang, because the driver EXECUTES it (below) rather
  # than handing it to an interpreter of the driver's choosing. Without one, exec fails
  # and the shell silently falls back to running the file with `sh` — a wrong-interpreter
  # path that produces a verdict nobody chose. Loud, never silent.
  if [[ "$(head -c 2 "${script}")" != '#!' ]]; then
    note "META-FAIL: ${id} — registered check carries no shebang: ${script}"
    results+=("META  ${id}  (${script} has no shebang)")
    meta_fail=1; fail=1
    continue
  fi

  # Run the check; its exit code is the verdict. Do NOT abort the driver on failure.
  #
  # EXECUTED, NOT `bash`-ED, AND THAT IS THE STANDARD RATHER THAN A PREFERENCE.
  # DOCTRINE_ENFORCEMENT.md §4(1) opens *"a doctrine check is ANY EXECUTABLE that obeys
  # this contract"*, and §4 closes with *"any project, ANY LANGUAGE, can add doctrines
  # that just work with the driver."* Hardcoding `bash` here contradicted both: it made
  # the language of every check a property of the driver, so a Python check registered
  # by its own path was run as a bash script and failed on its first line. Measured at
  # `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7a`, handed forward as a named input to
  # `-3.3`, and repaired here in the general form rather than worked around with a
  # per-check shim — a shim would have made the registry point at a launcher instead of
  # at the check, and the next language would have needed its own.
  # The meta-checks above are what make this safe: `-x` was already required, and the
  # shebang assertion is new precisely because direct execution is what consults it.
  # Behaviour-preserving for the eleven checks that predate it — all eleven carry
  # `#!/usr/bin/env bash`, measured, so `bash "${script}"` and `"./${script}"` differ in
  # nothing for them.
  if "./${script}"; then
    results+=("PASS  ${id}")
  else
    note "FAIL: ${id} — ${proves}"
    results+=("FAIL  ${id}")
    fail=1
  fi
done

note "===== doctrine report ====="
for r in "${results[@]}"; do note "${r}"; done

if [[ "${fail}" -ne 0 ]]; then
  [[ "${meta_fail}" -ne 0 ]] && note "REGISTRY ERROR: a registered check is missing or not executable."
  note "one or more doctrines FAILED — commit blocked. See DOCTRINE_ENFORCEMENT.md."
  exit 1
fi

note "all ${#DOCTRINES[@]} registered doctrines hold."
exit 0
