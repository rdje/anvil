#!/usr/bin/env bash
#
# Single source of truth for ANVIL's memory-architecture invariants.
# Called by .githooks/pre-commit and by CI.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT_DIR}"

MEMORY_POINTER_LINE_CAP="${MEMORY_POINTER_LINE_CAP:-50}"

# --- the byte cap (decision 0040 §(c), OVERFLOW-DESTINATION-INSTRUMENTATION.3) ---
#
# WHY A SECOND AXIS. A line cap bounds a PROJECTION of a file, not the file, and
# content flows into the axis nobody measures. Measured here: after this line cap
# landed at 2d01e8e (2026-06-05) — truncating MEMORY.md from 2,399 lines /
# 306,099 B to 19 / 1,227 / 64 bytes-per-line — the line count went 19 -> 50 and
# STOPPED while bytes went 1,227 -> 20,311 (x16.6) and density 64 -> 406 B/line
# (x6.3), against 65 B/line for README.md. The cap bound perfectly on the axis it
# measured for two months while the file grew to 1.65x the byte cap its sibling
# landing page is held to. Nobody evaded anything; they wrote what they had to say
# on the one line the cap left. This is decision 0036 §(c)'s "prose density is the
# hidden variable" arriving in the file every session reads first.
#
# NOT A NEW DOCTRINE, deliberately. MEMORY-ARCH already owns this file's size, so
# the byte cap is a second assertion here rather than a registered check of its
# own; a second mechanism for one job is what feedback_full_factorization forbids.
#
# THE CAP IS DERIVED, NOT FITTED. Contract: "roughly one screen" at <= 50 lines
# (MEMORY_ARCHITECTURE.md §6). Demonstrated-achievable density for THIS file is
# 64 B/line (5043547, the first commit after the architecture landed, when the
# content was correctly layered); README.md — a LARGER contract — runs 65 B/line;
# decision 0036 measured 118 B/line as the highest legitimate prose density.
# Budgeting generously at ~120 B/line x 50 lines => 6,144 bytes, deliberately HALF
# README.md's 12,288, a resume pointer being a strictly smaller contract than a
# landing page.
#
# RAISING THE CAP IS NOT A FIX. If MEMORY.md exceeds it, information is in the
# wrong layer (MEMORY_ARCHITECTURE.md §6: "move it down to B or C"). Raising this
# number requires a new decision record stating that the resume-pointer contract
# itself expanded — not an edit to this line. See decision 0040 non-license 3.
MEMORY_POINTER_BYTE_CAP="${MEMORY_POINTER_BYTE_CAP:-6144}"
TASKS_DIR="docs/tasks"
DECISIONS_DIR="docs/decisions"
BOOTSTRAP_FILES=(
  "AGENTS.md"
  "CLAUDE.md"
  ".cursorrules"
  ".github/copilot-instructions.md"
  "GEMINI.md"
  ".windsurfrules"
)

fail=0
note() {
  printf '[memory-arch] FAIL: %s\n' "$1" >&2
  fail=1
}
ok() {
  printf '[memory-arch] ok:   %s\n' "$1"
}

if [[ -f MEMORY_ARCHITECTURE.md ]]; then
  ok "MEMORY_ARCHITECTURE.md present"
else
  note "MEMORY_ARCHITECTURE.md is missing"
fi

if [[ -f MEMORY.md ]]; then
  lines="$(wc -l < MEMORY.md | tr -d ' ')"
  if [[ "${lines}" -le "${MEMORY_POINTER_LINE_CAP}" ]]; then
    ok "MEMORY.md is ${lines} lines (<= cap ${MEMORY_POINTER_LINE_CAP})"
  else
    note "MEMORY.md is ${lines} lines (> cap ${MEMORY_POINTER_LINE_CAP})"
  fi

  bytes="$(wc -c < MEMORY.md | tr -d ' ')"
  if [[ "${bytes}" -le "${MEMORY_POINTER_BYTE_CAP}" ]]; then
    ok "MEMORY.md is ${bytes} bytes (<= cap ${MEMORY_POINTER_BYTE_CAP})"
  else
    note "MEMORY.md is ${bytes} bytes (> cap ${MEMORY_POINTER_BYTE_CAP})"
    # Routing hint. Both destinations are CLASSIFIED (decision 0040): layer B and
    # layer C are append-only records, which are SUPPOSED to grow and are never
    # capped — so this hint does not reproduce the hole it exists to close.
    printf '[memory-arch]   Layer A is a POINTER, not a summary. Move content down, do not trim prose:\n' >&2
    printf '[memory-arch]     a durable cross-cutting fact  -> docs/decisions/ (layer C, append-only)\n' >&2
    printf '[memory-arch]     an operating gotcha           -> docs/knowledge/ fact card (question-keyed)\n' >&2
    printf '[memory-arch]     per-unit work state           -> docs/tasks/ (layer B, append-only)\n' >&2
    printf '[memory-arch]     history of what changed       -> git log (CHANGES.md was retired at 0053)\n' >&2
    printf '[memory-arch]   Leave a POINTER behind, never a second copy (decisions 0033, 0038).\n' >&2
    printf '[memory-arch]   Raising this cap requires a new decision record, not an edit to the script.\n' >&2
  fi

  for needle in "active_work_unit" "next_action" "in_flight_uncommitted" "blockers"; do
    if grep -q "${needle}" MEMORY.md; then
      ok "MEMORY.md contains ${needle}"
    else
      note "MEMORY.md is missing ${needle}"
    fi
  done

  # --- the forbidden field (decision 0051, RESUME-POINTER-COMMIT-PATH-COUPLING.2) ---
  #
  # A `latest_commit:` field is a hand-copied projection of `git log -1`. It cannot be
  # correct: written before the commit it belongs to exists, it can only ever name that
  # commit's PREDECESSOR, so it is stale on arrival, and backfilling it cost a follow-up
  # commit per slice. MEMORY_ARCHITECTURE.md §12 already lists hand-maintained
  # current-state as an anti-pattern; this asserts it on the one file that must obey.
  #
  # WHY THIS ONE AND NOT "exactly one work unit". Decision 0050 deliberately declined a
  # gate over `active_work_unit`, because a roster reappearing is VISIBLE on sight. A
  # hash field is the opposite: it looks exactly like correct bookkeeping, so its return
  # would be silent — which is the property that earns a check (DOCTRINE_ENFORCEMENT §2).
  #
  # MATCHES THE FIELD SHAPE, NOT THE WORD. The file legitimately explains in prose why the
  # field is gone, and a whole-file substring match would fire on that explanation — the
  # §9 vacuity failure inverted: a check that cannot tell its subject from a mention of
  # its subject is wrong in whichever direction it errs.
  if grep -qE '^[-*[:space:]]*`?latest_commit`?[[:space:]]*:' MEMORY.md; then
    note "MEMORY.md declares a latest_commit field — a hand-copied hash is stale on arrival (decision 0051)"
    printf '[memory-arch]   HEAD is derived, never written: git log -1 --oneline\n' >&2
    printf '[memory-arch]   The durable commit<->tree join key is the leaf ID in the subject, already there.\n' >&2
  else
    ok "MEMORY.md declares no latest_commit field (HEAD stays derived)"
  fi
else
  note "MEMORY.md is missing"
fi

for file in "${BOOTSTRAP_FILES[@]}"; do
  if [[ ! -f "${file}" ]]; then
    note "${file} bootstrap pointer is missing"
    continue
  fi
  if grep -q "README.md" "${file}" && grep -q "MEMORY_ARCHITECTURE.md" "${file}"; then
    ok "${file} points at README.md and MEMORY_ARCHITECTURE.md"
  else
    note "${file} must point at README.md and MEMORY_ARCHITECTURE.md"
  fi
done

if [[ -d "${TASKS_DIR}" && -f docs/TASK_TREE.md ]]; then
  ok "${TASKS_DIR}/ and docs/TASK_TREE.md present"
else
  note "${TASKS_DIR}/ or docs/TASK_TREE.md is missing"
fi

# LAYER B IS ONLY RESUMABLE IF ITS FRONTIER IS SINGLE-VALUED, so this doctrine owns the
# claim (leaf .26). §5's read path is "open the active task-tree unit (B) -> its frontier
# row IS the precise next step", and docs/TASK_TREE.md's PNT rule says to pick the FIRST
# ELIGIBLE LEAF. A table offering two rows numbered 1, or a row whose Status contradicts
# the node it names, makes that instruction ambiguous — and .12a found a cold session
# could resolve it onto work that closed two commits earlier.
#
# WHY HERE AND NOT A TWELFTH DOCTRINE, decided on measurement rather than taste:
#   * check_task_tree_ownership.sh exits 0 early on a no-code commit — precisely the
#     commit class that edits these tables — so a leg there would be dead on arrival;
#   * no existing READER of these tables (task_tree_digest.py, task_part_pressure_probe.py,
#     gen_task_index.py) is invoked by the doctrine driver, and .10d already measured what
#     an unrun check costs: --classify read green for two commits while it was red;
#   * a twelfth doctrine is what .16b1 rejected on feedback_full_factorization.
# The claim is this doctrine's own, the checker runs unconditionally, and CI runs it too.
if frontier_out="$(python3 scripts/frontier_integrity.py 2>&1)"; then
  ok "every task tree's Current Frontier is single-valued and agrees with its own nodes"
else
  frontier_rc=$?
  if [[ "${frontier_rc}" -eq 2 ]]; then
    note "frontier-integrity could not read its own universe (exit 2) — an instrument failure, never a clean tree"
  else
    note "a task tree's Current Frontier is ambiguous — MEMORY_ARCHITECTURE.md §5 makes that row the resume step"
  fi
  printf '%s\n' "${frontier_out}" >&2
fi

# A FOURTH ASSERTION, leaf LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.3: a task file's
# `- Last updated:` field may not GROW. docs/TASK_TREE.md "Required Task File Sections" asks
# Metadata for a last updated DATE, "overwritten in place and never grown"; decision 0063
# could only write that as prose and named its own gap in §(f) — "the next author who appends
# a `Previously` link gets a green commit". Replayed through the predicate: 248 growth events
# over 44 parts, +72,360 B, the last of them the commit immediately BEFORE the prose rule.
#
# WHY HERE, AND WHY NOT A TWELFTH DOCTRINE. Decision 0065 §(b) binds this leg AND
# UNGATED-PRACTICE-AUDIT.10 to this host on the .26 precedent above, for the same measured
# reasons: check_task_tree_ownership.sh exits 0 early on a no-code commit — the exact commit
# class that edits these fields — and no existing reader of docs/tasks/ is in the driver. A
# twelfth doctrine carrying this subject FALSIFIES 0065 rather than implementing it.
#
# THE BASIS IS THE INDEX AGAINST HEAD, falling back to HEAD against HEAD~1 on a clean tree.
# That second half is not a convenience: after the commit — every CI checkout — worktree,
# index and HEAD are one object, so a worktree-vs-HEAD comparison is identically empty and
# would report green forever at the one layer that cannot be bypassed. Grandfathered by
# construction: the baseline is whatever landed, so the two frozen chains are never a breach.
if part_out="$(python3 scripts/part_change_gate.py 2>&1)"; then
  ok "no task file's \`- Last updated:\` field grew in this change"
else
  part_rc=$?
  if [[ "${part_rc}" -eq 2 ]]; then
    note "part-change gate could not read its own universe (exit 2) — an instrument failure, never a clean tree"
  else
    note "a task file's \`- Last updated:\` field GREW — docs/TASK_TREE.md asks Metadata for a date, overwritten in place (decision 0063)"
  fi
  printf '%s\n' "${part_out}" >&2
fi

if [[ -d "${DECISIONS_DIR}" && -f "${DECISIONS_DIR}/INDEX.md" ]]; then
  ok "${DECISIONS_DIR}/INDEX.md present"
  shopt -s nullglob
  for record in "${DECISIONS_DIR}"/[0-9][0-9][0-9][0-9]-*.md; do
    base="$(basename "${record}")"
    if grep -q "${base}" "${DECISIONS_DIR}/INDEX.md"; then
      ok "${base} indexed"
    else
      note "${base} missing from ${DECISIONS_DIR}/INDEX.md"
    fi
  done
  shopt -u nullglob
else
  note "${DECISIONS_DIR}/INDEX.md is missing"
fi

if grep -R -n -E 'SpecForge|specforge|Docling|docling|Ollama|qwen|LLM|VLM' \
  MEMORY_ARCHITECTURE.md README.md MEMORY.md docs/TASK_TREE.md \
  docs/tasks/MEMORY-ARCHITECTURE-DOC.md "${DECISIONS_DIR}" >/dev/null 2>&1; then
  note "donor-project-specific residue found in memory architecture files"
else
  ok "no donor-project-specific residue in memory architecture files"
fi

if [[ "${fail}" -ne 0 ]]; then
  printf '[memory-arch] memory-architecture check FAILED\n' >&2
  exit 1
fi

printf '[memory-arch] all memory-architecture invariants hold\n'
