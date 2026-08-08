#!/usr/bin/env bash
#
# scripts/verify_changes_archive.sh — the ARCHIVE-RETRIEVAL doctrine.
#
# LIVE_DOCUMENT_SIZE_CONTAINMENT.md, "Archive descriptor contract":
#
#   "A version object is a conditional retention mechanism, not a self-proving
#    archive. Every version-object use must name a bounded retention contract
#    with an owner, an explicit reachability/backup guarantee, and an actionable
#    recovery procedure … and an executable proof that retrieval reproduces the
#    declared content."
#
# THIS IS THAT EXECUTABLE PROOF, and it is registered rather than merely shipped.
# The doctrine's atomic-transition protocol (step 6) says "a declared executable
# must actually run successfully, not merely exist"; DOCTRINE_ENFORCEMENT.md §6.1
# says the same thing in the general case — a box an author ticks is a claim, and
# only the oracle re-run earns it. An archive descriptor whose retrieval proof is
# never re-executed is precisely the "trust me" artifact §11 lists as an
# anti-pattern: it asserts that 2.6 MB of deleted history is still reachable, and
# nothing would notice the day that stopped being true.
#
# ── WHAT IT PROVES ────────────────────────────────────────────────────────────
# For every descriptor under docs/archive/ (each declaring a locator, a former
# path, and the line/byte/digest identity of the content at that locator):
#
#   1. the locator RESOLVES in this repository;
#   2. `git show <locator>:<former_path>` SUCCEEDS — i.e. the object is present,
#      not merely named, which is the leg a shallow or partial clone fails;
#   3. the retrieved bytes reproduce the declared line count, byte count and
#      SHA-256 EXACTLY.
#
# Leg 3 is what makes this an oracle rather than a presence check. A descriptor
# can be edited; a digest cannot be made to match content that is not there.
#
# ── WHY A DOCTRINE OF ITS OWN, AND NOT AN ASSERTION INSIDE ONE ────────────────
# `feedback_full_factorization` forbids a SECOND mechanism for a job that already
# has one — the test DOCTRINE_ENFORCEMENT.md §10 applied when it put MEMORY.md's
# byte cap inside MEMORY-ARCH rather than registering a new doctrine, and the test
# TABLE-RENDER-FIDELITY passed when no registered doctrine owned markdown
# well-formedness. Applied here: MEMORY-ARCH owns the resume pointer,
# README-GROWTH owns the landing page, EVIDENCE-CITATIONS owns gate-evidence bank
# classification, TASK-TREE-OWNERSHIP owns co-staging, ENUMERATION-PARITY owns
# declared list pairs, BOOK-LINK-TARGETS owns book link integrity,
# TABLE-RENDER-FIDELITY owns table shape, NO-BOOT-VOLUME-REFS owns paths. None of
# them has an opinion about whether a retired document is still retrievable. The
# subject is unowned, so this is the first mechanism, not a second.
#
# LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.6 will build the containment control
# plane, and "failed archive digest/retrieval proof" is on its minimum fail list.
# THIS CHECK IS NOT ABSORBED BY IT (settled at .6a, decision 0053's 2026-08-08
# amendment). That leaf's registry must NAME this check as docs/archive/'s
# retrieval control — which is what the doctrine's "generation or retrieval
# checks" field is for — and must not re-implement it.
#
# The decisive reason is the count floor. Standalone, the floor is a fact about
# the filesystem: docs/archive/ is non-empty or this fails. Absorbed, it would
# necessarily become "the registry declares an archive record" — a declaration
# under the author's own hand, so deleting the record would delete the assertion
# with it. That is a self-authorizing check, which the containment doctrine
# forbids everywhere else, and it is the §9 vacuity failure this floor exists to
# prevent. A merge would trade a floor that cannot be edited away for one that
# can. If .6 ever re-implements digest verification internally, THAT is the
# duplicate to delete — not this doctrine.
#
# ── NOT SCOPE-AWARE, DELIBERATELY ─────────────────────────────────────────────
# Retrievability is a property of the TREE, not of a change — the same choice
# README-GROWTH and BOOK-LINK-TARGETS make. A history rewrite, a graft, a shallow
# re-clone, or a force-push can break it without touching docs/archive/ at all,
# and a scope-aware check would never re-examine it.
#
# ── COUNT-FLOORED ─────────────────────────────────────────────────────────────
# Every other path through this check is a per-descriptor assertion, so with zero
# descriptors it would pass forever and silently. A tree that declares no archive
# is therefore a HARD FAILURE here, not a vacuous pass: ANVIL has retired a live
# document, so the descriptor's absence means it was deleted or never written —
# both breaches. Same reasoning as check_changes_entry_placement.sh's floor and
# check_enumeration_parity.sh's, for the same reason: a check that matches nothing
# must die loudly.
#
# ── HONEST LIMIT (DOCTRINE_ENFORCEMENT.md §9) ─────────────────────────────────
# This proves retrievability FROM THIS CLONE. It cannot prove the remote still
# has the objects, and it cannot prevent a history rewrite — it can only fail
# loudly after one. That is exactly why the descriptor must ALSO name a retention
# owner and a reachability guarantee in prose: the check is the tripwire, the
# contract is the remedy. Decision 0031 forbids rewriting history in this
# repository, which is what makes the objects stable in the first place.
#
# Reads the repository and git, mutates nothing. Deterministic: no clocks, no
# network, no randomness. POSIX/bash-3.2 compatible (no mapfile, no associative
# arrays).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${ROOT}"

ARCHIVE_DIR="docs/archive"

note() { printf '[archive-retrieval] %s\n' "$1" >&2; }
ok() { printf '[archive-retrieval] ok: %s\n' "$1"; }

# One extractor per declared field, used by both this check and by
# scripts/changes_recoverability_probe.py (via --print-locator). A second copy of
# a locator elsewhere would be the decision-0033 shadow this repository repairs by
# deletion, so nothing else may hard-code one.
field() { sed -n "s/^- \`$2\`: \`\{1,2\}\([^\`]*\)\`\{1,2\}.*/\1/p" "$1" | head -1; }

# --- --print-locator: the single source of truth for "where did it go" --------
if [ "${1:-}" = "--print-locator" ]; then
  d="${2:-${ARCHIVE_DIR}/changes-md.md}"
  loc="$(field "${d}" locator)"
  if [ -z "${loc}" ]; then
    note "FAIL: no \`locator\` field in ${d}"
    exit 1
  fi
  printf '%s\n' "${loc}"
  exit 0
fi

fail=0
seen=0

if [ ! -d "${ARCHIVE_DIR}" ]; then
  note "FAIL: ${ARCHIVE_DIR}/ does not exist."
  note "      ANVIL retired CHANGES.md at LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.8b;"
  note "      its retention contract lives here. An absent directory means the"
  note "      contract was deleted, so 2.6 MB of history is now retained by nothing"
  note "      but an unwritten assumption. This is the anti-vacuity floor: with no"
  note "      descriptors there is nothing to assert and the check would pass forever."
  exit 1
fi

for d in "${ARCHIVE_DIR}"/*.md; do
  [ -e "${d}" ] || continue
  case "${d}" in */README.md) continue ;; esac
  seen=$((seen + 1))

  id="$(field "${d}" surface_id)"
  former="$(field "${d}" former_path)"
  locator="$(field "${d}" locator)"
  want_lines="$(field "${d}" lines)"
  want_bytes="$(field "${d}" bytes)"
  want_sha="$(field "${d}" sha256)"

  for pair in "surface_id=${id}" "former_path=${former}" "locator=${locator}" \
    "lines=${want_lines}" "bytes=${want_bytes}" "sha256=${want_sha}"; do
    if [ -z "${pair#*=}" ]; then
      note "FAIL: ${d} is missing the required \`${pair%%=*}\` field."
      fail=1
    fi
  done
  [ -n "${locator}" ] && [ -n "${former}" ] || continue

  if ! git rev-parse --verify -q "${locator}^{commit}" >/dev/null 2>&1; then
    note "FAIL: ${d} — locator ${locator} does not resolve in this repository."
    note "      A shallow clone, a graft, or a rewritten history will do this."
    note "      Recovery: fetch the full history (git fetch --unshallow), or"
    note "      re-clone from the remote named in the descriptor's retention contract."
    fail=1
    continue
  fi

  if ! git show "${locator}:${former}" >/dev/null 2>&1; then
    note "FAIL: ${d} — git show ${locator}:${former} failed."
    note "      The commit resolves but the blob is unreachable: a partial clone"
    note "      (--filter=blob:none) will do this without failing the step above."
    fail=1
    continue
  fi

  # Recompute by PIPING the retrieval the descriptor tells a reader to run. Not via
  # a shell variable: command substitution strips trailing newlines, so a variable
  # round-trip would compare a digest of almost-the-content and call it identity.
  got_lines="$(git show "${locator}:${former}" | wc -l | tr -d ' ')"
  got_bytes="$(git show "${locator}:${former}" | wc -c | tr -d ' ')"
  if command -v shasum >/dev/null 2>&1; then
    got_sha="$(git show "${locator}:${former}" | shasum -a 256 | cut -d' ' -f1)"
  elif command -v sha256sum >/dev/null 2>&1; then
    got_sha="$(git show "${locator}:${former}" | sha256sum | cut -d' ' -f1)"
  else
    note "FAIL: neither shasum nor sha256sum is available — the digest leg cannot run."
    note "      This check must not degrade to a presence check silently; that is the"
    note "      DOCTRINE_ENFORCEMENT.md §9 vacuity failure it exists to avoid."
    fail=1
    continue
  fi

  d_fail=0
  [ "${got_lines}" = "${want_lines}" ] || {
    note "FAIL: ${d} — retrieved ${got_lines} lines, declared ${want_lines}."
    d_fail=1
  }
  [ "${got_bytes}" = "${want_bytes}" ] || {
    note "FAIL: ${d} — retrieved ${got_bytes} bytes, declared ${want_bytes}."
    d_fail=1
  }
  [ "${got_sha}" = "${want_sha}" ] || {
    note "FAIL: ${d} — retrieved SHA-256 ${got_sha}, declared ${want_sha}."
    d_fail=1
  }

  if [ "${d_fail}" -ne 0 ]; then
    note "      A descriptor declares the identity of content it no longer holds."
    note "      Sealed units are immutable: correct this with a SUPERSEDING descriptor"
    note "      recording what actually happened, never by editing the digest to match."
    fail=1
  else
    ok "${id}: git show ${locator}:${former} reproduces ${got_lines} lines / ${got_bytes} bytes / ${got_sha}"
  fi
done

if [ "${seen}" -eq 0 ]; then
  note "FAIL: ${ARCHIVE_DIR}/ contains no archive descriptor."
  note "      The anti-vacuity floor: every other path here is a per-descriptor"
  note "      assertion, so an empty directory would pass this check forever while"
  note "      proving nothing. See LIVE_DOCUMENT_SIZE_CONTAINMENT.md,"
  note "      'Archive descriptor contract'."
  exit 1
fi

if [ "${fail}" -ne 0 ]; then
  note "ARCHIVE-RETRIEVAL breached — commit blocked. See ${ARCHIVE_DIR}/README.md and"
  note "docs/decisions/0053-changes-md-retirement.md."
  exit 1
fi

ok "${seen} archive descriptor(s) verified by retrieval, not by assertion"
exit 0
