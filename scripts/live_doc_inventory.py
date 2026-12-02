#!/usr/bin/env python3
"""Derive the live-document inventory and its route graph from the tree.

LIVE_DOCUMENT_SIZE_CONTAINMENT.md adoption checklist step 2:
"Inventory every live document, generated view, collection, route, and historical
terminal; follow routes transitively."

WHY THIS IS A SCRIPT AND NOT A LIST. A hand-maintained inventory mirroring the set of
tracked documents is derivable, growth-coupled and silent -- decision 0033's three-part
test, passed on all three counts -- so writing one down would create the exact shadow
this project repairs by deletion. The authority is `git ls-files`; this script is the
derivation, and every consumer (the .6 registry, the .7 checker) reads it rather than a
copy of it.

TWO ROUTE KINDS, DELIBERATELY SEPARATED. The doctrine requires it:

  "Reader navigation and author overflow are different route kinds. A reader may
   legitimately navigate to immutable history. [...] Derive author candidates from
   enforcers' emitted failure guidance as well as hand-authored route data; an
   undeclared path-shaped hint is a real pressure edge and must fail closed."

  * NAV   -- a markdown link from one tracked document to another. Harmless to point at
             history: a reader choosing to open an archive is not pressure.
  * FLOW  -- a destination a *tool* tells an *author* to move content INTO. These are the
             pressure edges, and ANVIL's are emitted by the doctrine checks themselves
             (a cap failure prints "move it to X"). An author does what the failing gate
             says, so a hint naming an uncontained neighbour is a containment hole no
             amount of prose elsewhere closes.

Deterministic by construction: sorted output, no clock, no randomness, repo-relative
paths only. Reads the repository and mutates nothing (DOCTRINE_ENFORCEMENT.md §4).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# A "collection" is a directory whose members are one-unit-per-file and are read by
# lookup rather than by reading through. Declared here because membership is derived
# but the GROUPING is a judgement -- and a judgement in a script is reviewable, whereas
# the same judgement spread across prose is not.
COLLECTIONS = (
    "docs/tasks/",
    "docs/decisions/",
    "docs/knowledge/",
    "book/src/",
    "docs/evidence/",
    # The Knowledge Map's shard set (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b2`). It
    # is a collection by this tuple's own test -- one unit per file, reached by lookup from
    # the map's root index rather than read through -- and grouping it matters: without it
    # every one of the 200-odd generated shards derives as its own singleton surface and
    # the registry would owe a record per shard for an artifact that is regenerated whole.
    "KNOWLEDGE_MAP-shards/",
    # The task-tree collection index's node-id shard set
    # (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b2`, decision `0080`). The same test and
    # the same reason as the line above, measured rather than assumed: `--classify` reported
    # **54 undeclared surfaces** the moment the set landed, one per shard, for an artifact the
    # generator emits whole. A reader reaches one shard by descending the front door's index
    # with the id they hold — a lookup, never a read-through.
    "docs/TASK_TREE_INDEX-shards/",
    # The rationale ledger's section shard set
    # (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c2`). The same test and the same reason
    # again, and again measured rather than assumed: `--classify` reported **5 undeclared
    # surfaces** the moment the set landed, one per shard, and `--operations` raised a
    # `KeyError` on the collection path because a collection that is not grouped has no
    # aggregate to report. A reader reaches one shard by descending the front door's index
    # with the heading's own tokens — a lookup, never a read-through.
    "DEVELOPMENT_NOTES_INDEX-shards/",
    # The instrument catalogue's member set
    # (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63b`, decisions `0098` and `0099`). The
    # same test as every line above and, for the first time on this tuple, an AUTHORED
    # collection rather than a generated one: one instrument per file, reached by following
    # the row a reader already found in `TOOLBOX.md`'s catalogue. It is grouped for the same
    # measured reason — ungrouped, `--classify` owes the registry one record per instrument
    # for a set whose members are bounded, and governed, as one.
    "docs/toolbox/",
    # The doctrine registry's member set
    # (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.65`, decision `0101`). The second AUTHORED
    # collection on this tuple and the same test: one doctrine per file, reached from the row
    # a reader already found in `DOCTRINE_ENFORCEMENT.md` §10. Grouped for the reason every
    # line above is — ungrouped, the registry owes one record per DOCTRINE for a set
    # `ENUMERATION-PARITY` already holds as one, in two directions and against two
    # authorities (pair 1 against the driver, pair 12 against these files).
    "docs/doctrines/",
)

# Files that emit author-overflow guidance. Derived from the enforcement surface rather
# than listed by hand: anything that can fail a commit can tell an author where to put
# the bytes that made it fail.
ENFORCER_GLOBS = ("scripts/", "knowledge-map/scripts/", ".githooks/")

# THE UNIVERSE IS "LIVE DOCUMENTS", NOT "*.md" -- corrected at .2, and the correction is
# the point rather than a tidy-up. `.1` proved `residual 0` and the proof was sound over
# the set it walked: every tracked *.md is inventoried. But two of the six harness
# bootstrap pointers -- `.cursorrules` and `.windsurfrules` -- are prose documents that
# simply carry no extension, so a *.md universe cannot see them and the residual read 0
# while 2 live documents were missing. That is 0055's finding in a second instrument: a
# clean residual proves an extractor covered ITS universe, never that the universe was
# the right one.
#
# The repair keeps the derivation and widens it: the bootstrap set is read out of
# `scripts/check_memory_architecture.sh`'s own BOOTSTRAP_FILES array -- the same
# enforcement surface flow_edges() already mines, and the authority MEMORY-ARCH enforces
# -- so no name is hand-listed here and adding a seventh pointer file needs no edit to
# this script. Scripts, hooks and `.gitignore` stay OUT: the doctrine governs documents,
# and stating that boundary is the point of writing it down.
MEMORY_ARCH_CHECK = "scripts/check_memory_architecture.sh"
BOOTSTRAP_ARRAY_RE = re.compile(r"^BOOTSTRAP_FILES=\(\s*$")

FENCE_RE = re.compile(r"^\s*(```|~~~)")
# Markdown inline links. Whole-file (not line-wise) because a link's TEXT may wrap across
# a newline -- the failure BOOK-LINK-INTEGRITY.3 measured and fixed in its own extractor.
LINK_RE = re.compile(r"\[[^\]]*\]\(\s*(<[^>]*>|[^)\s]+)")
# A path-shaped token inside enforcer output: a repo-relative path or a directory.
HINT_RE = re.compile(r"\b((?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_.-]+\.(?:md|jsonl|json|sh|rs|toml)|(?:[A-Za-z0-9_.-]+/)+)")


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def tracked() -> list[str]:
    return sorted(p for p in sh("git", "ls-files").splitlines() if p)


def index_files(index: str) -> list[str]:
    """Files present in a generated index, including its materialized shard set."""
    root = Path(ROOT)
    shard_dir = root / (index.removesuffix(".md") + "-shards")
    files = [str(path.relative_to(root)) for path in sorted(shard_dir.glob("*.md"))
             if path.is_file()]
    if (root / index).is_file():
        files.insert(0, index)
    return files


def documentation_paths() -> list[str]:
    """Authored repository files and the three locally materialized index views."""
    files = set(tracked())
    for index in ("KNOWLEDGE_MAP.md", TASK_INDEX, "DEVELOPMENT_NOTES_INDEX.md"):
        files.update(index_files(index))
    return sorted(files)


def bootstrap_docs() -> list[str]:
    """The harness bootstrap pointers, read out of the check that enforces them.

    Returns every entry of `BOOTSTRAP_FILES`, `.md` ones included; the caller keeps only
    what the `*.md` sweep missed. Count-floored: this array is what MEMORY-ARCH iterates,
    so an empty read means the parse broke, not that the pointers vanished.
    """
    names, inside = [], False
    for line in open(os.path.join(ROOT, MEMORY_ARCH_CHECK), encoding="utf-8"):
        if BOOTSTRAP_ARRAY_RE.match(line):
            inside = True
            continue
        if inside:
            if line.strip() == ")":
                break
            m = re.match(r'^\s*"([^"]+)"\s*$', line)
            if m:
                names.append(m.group(1))
    if not names:
        raise SystemExit(
            f"live_doc_inventory: FLOOR: parsed 0 entries from {MEMORY_ARCH_CHECK}'s "
            "BOOTSTRAP_FILES — the extractor is broken, not the repository"
        )
    return names


def strip_fences(text: str) -> str:
    """Blank out fenced code blocks, keeping line count stable.

    Load-bearing rather than tidy: a documented example link inside a fence is an
    example, not a route, and counting it would cry wolf -- the same reasoning
    check_book_link_targets.sh proved both ways with a neutered fence mask.
    """
    out, fenced = [], False
    for line in text.split("\n"):
        if FENCE_RE.match(line):
            fenced = not fenced
            out.append("")
            continue
        out.append("" if fenced else line)
    return "\n".join(out)


def measure(path: str) -> dict:
    """The five axes, measured on every surface -- never on a sample.

    0040 named maximum content-line bytes as "the axis nobody measures" and then measured
    it on one file; docs/TASK_TREE.md's 39,591-byte line is what that omission cost.
    Raw content bytes exclude LF and an optional preceding CR, per the neutral body.
    """
    with open(os.path.join(ROOT, path), "rb") as fh:
        raw = fh.read()
    lines = raw.split(b"\n")
    if lines and lines[-1] == b"":
        lines.pop()
    widest = max((len(ln[:-1] if ln.endswith(b"\r") else ln) for ln in lines), default=0)
    return {"lines": len(lines), "bytes": len(raw), "max_line_bytes": widest}


def nav_edges(docs: list[str]) -> list[tuple[str, str]]:
    """Reader navigation: tracked doc -> tracked file, resolved relative to the source."""
    edges = set()
    trackedset = set(documentation_paths())
    for src in docs:
        text = strip_fences(open(os.path.join(ROOT, src), encoding="utf-8", errors="replace").read())
        for m in LINK_RE.finditer(text):
            target = m.group(1).strip("<>")
            if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", target) or target.startswith("#"):
                continue  # external scheme or same-page anchor: not a repository route
            target = target.split("#", 1)[0].split("?", 1)[0]
            if not target:
                continue
            resolved = os.path.normpath(os.path.join(os.path.dirname(src), target))
            if resolved in trackedset:
                edges.add((src, resolved))
            elif resolved + "/" in COLLECTIONS or os.path.isdir(os.path.join(ROOT, resolved)):
                edges.add((src, resolved.rstrip("/") + "/"))
    return sorted(edges)


def flow_edges() -> list[tuple[str, str]]:
    """Author overflow: destinations named in enforcer output that an author must obey."""
    edges = set()
    enforcers = [p for p in tracked() if p.startswith(ENFORCER_GLOBS) and not p.endswith(".md")]
    for src in enforcers:
        try:
            text = open(os.path.join(ROOT, src), encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        for line in text.split("\n"):
            # Only lines that PRINT guidance to a human; a path in ordinary logic is not
            # an instruction to move content there.
            if not re.search(r"(printf|echo|note|FAIL|hint|->)", line):
                continue
            if not re.search(r"->|move|route|belongs|instead", line, re.I):
                continue
            for m in HINT_RE.finditer(line):
                dest = m.group(1)
                if dest.startswith(("scripts/", ".githooks/", "knowledge-map/scripts/")):
                    continue  # naming another check is not an overflow destination
                # Reject a single-character path segment: hint text says "layer B", and
                # "B/" is prose caught by a path shape, not a directory. This is the ONLY
                # filter here, and it is a parse fix rather than a judgement -- the
                # extractor stays deliberately OVER-collecting, because the doctrine makes
                # an undeclared path-shaped hint fail closed. Deciding which candidates are
                # genuine pressure edges is a DECLARATION, and declarations belong in .6's
                # registry where they are reviewable; a hand-curated exclusion list here
                # would be the shadow 0033 repairs by deletion.
                if any(len(seg) < 2 for seg in dest.rstrip("/").split("/")):
                    continue
                edges.add((src, dest))
    return sorted(edges)


# ---------------------------------------------------------------------------------
# THE FIFTH AXIS: READ PATH (leaf .3)
# ---------------------------------------------------------------------------------
# The four axes above (lines, bytes, max content-line bytes, collection file-count/
# aggregate) are all properties of a FILE. The read path is not: it is a property of the
# relation between a file and the reader the project actually obliges to open it. The
# same 318 KB is a non-event in a surface reached by grep and a hard failure in one a
# session must read on every bootstrap -- so the axis is a JOIN of three derived facts,
# never a size threshold on its own.
#
#   1. OPENABLE  -- can a reader take the whole surface in ONE read? Measured against two
#                   observed tool ceilings, not a chosen one (see below).
#   2. TIER      -- is the read MANDATORY, subject-scoped, or by-lookup? Derived from
#                   SESSION_BOOTSTRAP.md's own tier tables and its Tier-2 prose; never
#                   re-typed here (0033).
#   3. REACH     -- how many navigation hops from the tool-neutral entrypoint? A surface
#                   no route reaches has no reader path at all, whatever its size.
#
# The breach predicate is the join, not any single leg: A READ THE CONTRACT REQUIRES IN
# FULL, THAT CANNOT BE TAKEN IN ONE READ. Stating it as a conjunction is what stops the
# axis from degenerating into "big files are bad", which .4 (targets) owns and .3 must not
# pre-empt: 833 KB reached by grep is a non-event, and 75 KB a session must read in full
# is a failure.
#
# THERE ARE TWO CEILINGS, NOT ONE, AND THE BYTE CEILING IS NOT THE BINDING ONE.
# Both were observed directly while executing this leaf, and modelling only the first is
# the same error .1 and .2 each made once -- an instrument whose universe was fixed before
# the thing it measures was understood:
#
#   * HARD REFUSAL at 262,144 B. `docs/TASK_TREE.md` was refused outright, twice: at .0
#     (296.3 KiB) and again here (310.7 KiB, "exceeds maximum allowed size (256KB)").
#   * SILENT TRUNCATION well below that, on a *token* budget the byte figure cannot see.
#     `docs/tasks/LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.md` -- the ACTIVE tree's own
#     file, a Tier-2 read the contract requires "in full" -- returned a PARTIAL view at
#     74,746 B, 3.5x UNDER the byte ceiling, because its 30,831 tokens exceeded a 25,000
#     cap. Measuring bytes alone reports 2 of 86 task trees as unreadable; the ceiling
#     that actually binds reports 16, and the file this leaf was written from is one of
#     them.
#
# Both are ENVIRONMENT facts and neither is a health target: .4 derives targets from
# ANVIL's own reviewed survivors, and a tool's ceiling is exactly the kind of imported
# number the neutral body forbids treating as health. They are parameters for that reason
# -- --read-limit and --truncate-limit move them, which is also how the predicate is
# calibrated without mutating a single file (decision 0047 rung R1: a control with no
# match step cannot fail to land).
BOOTSTRAP_CONTRACT = "SESSION_BOOTSTRAP.md"
ENTRYPOINT = "README.md"
TIER_HEADING_RE = re.compile(r"^##\s+Tier\s+(\d+)\b")
ANY_SECTION_RE = re.compile(r"^##\s")
BACKTICK_RE = re.compile(r"`([^`]+)`")
# A path whose basename carries a <PLACEHOLDER>: the contract's way of naming "one member
# of this collection, chosen per leaf" -- e.g. `docs/tasks/<TREE>.md`.
PLACEHOLDER_PATH_RE = re.compile(r"^[A-Za-z0-9_./-]*/[^/]*<[^>]+>[^/]*$")

# THE TIER-1 READ BUDGET, PARSED FROM THE RECORD THAT DERIVED IT (leaf `-4.62`).
# `0049` §(a) derived a budget for the WHOLE Tier-1 set — "that, doubled, rounded up to the next
# binary round number: 256 KiB = 262,144 B" — from a demonstrated-sufficient 114,689 B, explicitly
# NOT fitted to the file set, and landed it with ~55 % headroom. Nothing has ever compared the tier
# against it: this file measures whether each surface can be OPENED and never sums the tier.
#
# IT IS PARSED, NOT TYPED. A constant here would be a hand-maintained copy of an already-
# authoritative number — decision 0033's three-part test on all three counts — and the record is
# the authority for a bound it derived. A missing or unparseable figure is a FLOOR, not a default,
# because a budget that silently reads as absent is a bound nobody is held to.
#
# AND IT IS NOT `READ_LIMIT_BYTES`, WHICH HAPPENS TO BE THE SAME INTEGER. That one is the observed
# per-FILE hard refusal; this one is a budget for a SET. Two different quantities wearing one
# number is how a reader who greps for it finds the wrong bound, so they are named apart here.
TIER_BUDGET_RECORD = "docs/decisions/0049-the-bootstrap-read-is-scoped-to-the-work.md"
TIER_BUDGET_RE = re.compile(r"rounded up to the next binary round number:\s*\d+\s*KiB\s*=\s*"
                            r"([\d,]+)\s*B")
# THE BUDGET'S SET, PARSED FROM THE SAME RECORD'S `reverify` LINE — and it is NOT the Tier-1 TABLE.
# The first version of this leg summed the surfaces `read_tiers()` derives from
# SESSION_BOOTSTRAP.md's Tier-1 table and compared them against this budget. That is a category
# error and it is the one `0099` §(c) had just written up: two sets, one name. They differ for
# principled reasons and in BOTH directions —
#   * `SESSION_BOOTSTRAP.md` is in the BUDGET and not in the table: a contract does not list
#     itself, but the `PostCompact` hook re-injects it, so a session pays for it every cycle.
#   * `docs/TASK_TREE.md` is in the TABLE and not in the budget: Tier 1 reads only its *rule*
#     sections, so `0049` §(a) excludes it as one of "the tree-specific items".
# So the budget's set is read from the record that derived the budget, and the two sets are
# reported side by side rather than silently substituted for one another.
TIER_BUDGET_SET_RE = re.compile(r"F=\[([^\]]+)\]")


def _budget_record_text() -> str:
    try:
        with open(os.path.join(ROOT, TIER_BUDGET_RECORD), encoding="utf-8") as fh:
            return fh.read()
    except OSError:
        raise SystemExit(f"live-doc-census: FLOOR: {TIER_BUDGET_RECORD} is unreadable — the record "
                         "that derived the Tier-1 budget is its authority, and a budget that reads "
                         "as absent is a bound nobody is held to")


def tier_budget_bytes() -> int:
    """`0049` §(a)'s derived Tier-1 budget, read from the record. Floors if it cannot be found."""
    m = TIER_BUDGET_RE.search(_budget_record_text())
    if not m:
        raise SystemExit(f"live-doc-census: FLOOR: no Tier-1 budget parsed from "
                         f"{TIER_BUDGET_RECORD} — the record moved or was re-worded, and a budget "
                         "that reads as absent is a bound nobody is held to")
    return int(m.group(1).replace(",", ""))


def tier_budget_set() -> list[str]:
    """The paths `0049`'s own `reverify` sums — the budget's set, never the tier TABLE's.

    Floors on absence AND on an untracked member: a set that silently loses a file under-counts
    the tier, which is exactly how the first version of this leg published a wrong number.
    """
    m = TIER_BUDGET_SET_RE.search(_budget_record_text())
    if not m:
        raise SystemExit(f"live-doc-census: FLOOR: no fixed-tier file set parsed from "
                         f"{TIER_BUDGET_RECORD}'s reverify — the budget's denominator is that set, "
                         "and summing a different one is a category error, not an approximation")
    paths = re.findall(r"'([^']+)'", m.group(1))
    missing = [p for p in paths if not os.path.exists(os.path.join(ROOT, p))]
    if not paths or missing:
        raise SystemExit(f"live-doc-census: FLOOR: the Tier-1 budget set parses to {paths!r} and "
                         f"{missing!r} do not exist — an under-counted tier reads as compliance")
    return paths


READ_LIMIT_BYTES = 262_144

# The truncation ceiling, stated as its measurement rather than as a bare constant so the
# calibration can be re-checked and re-derived. HONEST LIMIT, stated because it is the
# weakest number in this file: ONE observation. Density varies with prose (this
# repository's markdown is unusually token-dense -- backticked identifiers, long
# hyphenated leaf ids, heavy punctuation -- so 2.42 B/token is far below the ~4 B/token
# rule of thumb for plain English), which means the byte-equivalent is an ESTIMATE and the
# only hard fact is the observation itself. It is reported as a distinct, separately
# labelled class from the hard refusal for exactly that reason: a certain measurement and
# an estimated one must not be added together and presented as one number.
OBSERVED_TRUNCATION_BYTES = 74_746
OBSERVED_TRUNCATION_TOKENS = 30_831
READ_TOKEN_CAP = 25_000
TRUNCATE_LIMIT_BYTES = int(READ_TOKEN_CAP * OBSERVED_TRUNCATION_BYTES / OBSERVED_TRUNCATION_TOKENS)

REGISTRY = os.environ.get("LIVE_DOC_REGISTRY", "docs/live-doc-registry.json")

# THE OVERRIDE IS A TEST SEAM, AND IT ANNOUNCES ITSELF. `0047` rung R1 prefers a mutation
# that cannot silently no-op, and a control whose carrier is a live *defect* expires the day
# that defect is repaired — which is exactly what happened when `-2.4b2` migrated the last
# `unmet` collection out of `partitioned_canonical` and took four rows of
# `control_partition_declarations.sh` with it. Those rows must move to a CONSTRUCTED
# registry rather than be deleted (the predicate does not stop mattering because nothing
# currently violates it), and a constructed registry needs a way in.
#
# THE HAZARD IS OBVIOUS AND IS CLOSED BY DISCLOSURE RATHER THAN BY TRUST: a run pointed at
# another registry could report green about a file nobody meant to check. So whenever the
# override is in effect every mode prints the path it actually read, on its first line — a
# green verdict under an override is then self-identifying rather than indistinguishable
# from a green verdict about the repository. No mode of this script is in
# `scripts/check_doctrines.sh`, so the seam cannot reach a gate.
if REGISTRY != "docs/live-doc-registry.json":
    print(f"live-doc: READING AN OVERRIDDEN REGISTRY: {REGISTRY} "
          "(LIVE_DOC_REGISTRY is set — this verdict is NOT about docs/live-doc-registry.json)",
          file=sys.stderr)
# The doctrine's eight classes. Copied from the neutral body's own table, which is the
# authority; a local adoption may ADD a class, and one would be added here.
LIFECYCLES = {
    "bounded_snapshot",
    "partitioned_canonical",
    "maintained_reference",
    "generated_projection",
    "rolling_ledger",
    "archive_terminal",
    "external_terminal",
    "frozen_legacy",
}


def classify_report(surfaces: dict) -> int:
    """Join the DERIVED surface set against the DECLARED classification (leaf .2).

    Two residuals, in both directions, because either one alone is satisfiable by a
    mistake: a surface with no record is an unclassified live document (the doctrine's
    first failure), and a record naming no surface is a declaration about something that
    is not there. Count-floored so a broken parse fails loudly instead of reporting a
    comfortable zero — the failure mode measure_km_evidence.py was built around.
    """
    path = os.path.join(ROOT, REGISTRY)
    if not os.path.exists(path):
        print(f"live-doc-classify: FAIL: {REGISTRY} is missing", file=sys.stderr)
        return 1
    with open(path, encoding="utf-8") as fh:
        reg = json.load(fh)

    records = reg.get("surfaces", [])
    if len(records) < 10:
        print(
            f"live-doc-classify: FLOOR: parsed {len(records)} records from {REGISTRY} "
            "— the registry read is broken, not the repository",
            file=sys.stderr,
        )
        return 1

    declared = {}
    dupes, bad_class, missing_field = [], [], []
    for rec in records:
        p = rec.get("path", "")
        if p in declared:
            dupes.append(p)
        declared[p] = rec
        if rec.get("lifecycle") not in LIFECYCLES:
            bad_class.append((p, rec.get("lifecycle")))
        for field in ("surface_id", "path", "kind", "lifecycle", "canonical_source", "owner", "role"):
            if not rec.get(field):
                missing_field.append((p, field))

    unclassified = sorted(set(surfaces) - set(declared))
    orphaned = sorted(set(declared) - set(surfaces))

    counts: dict[str, int] = {}
    for rec in records:
        counts[rec.get("lifecycle", "?")] = counts.get(rec.get("lifecycle", "?"), 0) + 1

    print(f"live-doc-classify: {len(surfaces)} derived surfaces, {len(records)} declared records")
    for cls in sorted(counts):
        print(f"live-doc-classify:   {cls:<24}{counts[cls]:>3}")
    unused = sorted(LIFECYCLES - set(counts))
    print(f"live-doc-classify:   classes unused: {', '.join(unused) if unused else '(none)'} "
          f"— each must be explained in the registry's classes_declared_unused")
    for cls in unused:
        if cls not in reg.get("classes_declared_unused", {}):
            print(f"live-doc-classify: FAIL: class {cls} is unused and unexplained", file=sys.stderr)
            return 1

    bad = 0
    for p in unclassified:
        print(f"live-doc-classify: FAIL: derived surface with no record: {p}", file=sys.stderr)
        bad = 1
    for p in orphaned:
        print(f"live-doc-classify: FAIL: record names no derived surface: {p}", file=sys.stderr)
        bad = 1
    for p in dupes:
        print(f"live-doc-classify: FAIL: two records for {p} — a surface carries exactly one class",
              file=sys.stderr)
        bad = 1
    for p, cls in bad_class:
        print(f"live-doc-classify: FAIL: {p} declares lifecycle {cls!r}, not one of the doctrine's",
              file=sys.stderr)
        bad = 1
    for p, field in missing_field:
        print(f"live-doc-classify: FAIL: {p} is missing required field {field!r}", file=sys.stderr)
        bad = 1

    if bad:
        return 1
    print("live-doc-classify: ok: every derived surface carries exactly one declared lifecycle, "
          "and every record names a surface that exists")
    return 0


def surface_key(path: str, surfaces: dict) -> str | None:
    """Map any repository path onto the surface that owns it, or None if none does.

    Both directions matter: a collection is itself a surface, and every member of one
    resolves to that collection rather than to itself. A tracked path that is not a live
    document (a script, a workflow file) owns no surface and returns None -- deliberately,
    because the read-path graph is over DOCUMENTS.
    """
    if path in surfaces:
        return path
    owner = next((c for c in COLLECTIONS if path.startswith(c)), None)
    return owner if owner and owner in surfaces else None


def read_tiers(surfaces: dict) -> tuple[dict, list, dict]:
    """Derive each surface's mandatory-read tier from SESSION_BOOTSTRAP.md's own tables.

    DERIVED, NOT LISTED. SESSION_BOOTSTRAP.md is the read contract's authority; a copy of
    its tiers in this file would be a hand-maintained mirror of an already-authoritative
    set -- decision 0033's three-part test, passed on all three counts. So the tiers are
    parsed out of the contract itself and widen with it.

    TIER 2 HAS NO TABLE, AND SKIPPING IT WOULD LOSE THE BINDING CASE. The contract states
    "there is no static list here by construction", the subject being derived per leaf --
    but its item 1 still names one read explicitly and unconditionally: "open its owning
    `docs/tasks/<TREE>.md` in full". That is a MANDATORY in-full read of a collection
    member, and a census that only read the two tables would classify docs/tasks/ as an
    optional `subject` while the session running it was paging through one of its members.

    So Tier-2 items carrying the phrase "in full" contribute their PLACEHOLDER-BEARING
    path tokens -- `docs/tasks/<TREE>.md`, i.e. "one member of this collection, chosen per
    leaf". The placeholder is the predicate, deliberately, and its limit is worth stating:
    item 2 also says "in full" while naming `CODEBASE_ANALYSIS.md`, where the "in full"
    attaches to the SOURCE the change touches and the file is explicitly "the map, never
    the substitute". A per-item lexical tag would mis-promote it; requiring a placeholder
    picks out exactly the per-leaf-member shape and cannot reach a plain filename. This is
    narrow on purpose -- 0054 measured what a lexical predicate over prose is worth -- and
    it is an instrument's classification, not a gate's verdict.

    Returns (tier-by-surface, unmatched backticked tokens, per-tier matched counts).
    """
    path = os.path.join(ROOT, BOOTSTRAP_CONTRACT)
    tier_of: dict[str, str] = {}
    unmatched: list[tuple[str, str]] = []
    counts: dict[str, int] = {}
    current: str | None = None
    saw_tier1_section = False

    def admit(tier: str, token: str) -> None:
        key = surface_key(token, surfaces)
        if key is None and PLACEHOLDER_PATH_RE.match(token):
            key = surface_key(os.path.dirname(token) + "/", surfaces)
        if key is None:
            unmatched.append((tier, token))
            return
        # First tier wins: a surface named in Tier 1 is mandatory even if a later tier
        # also mentions it. Stating the rule keeps a future duplicate from silently
        # demoting a mandatory read.
        tier_of.setdefault(key, tier)
        counts[tier] = counts.get(tier, 0) + 1

    for line in open(path, encoding="utf-8"):
        m = TIER_HEADING_RE.match(line)
        if m:
            current = f"tier{m.group(1)}"
            if current == "tier1":
                saw_tier1_section = True
            continue
        if ANY_SECTION_RE.match(line):
            current = None
            continue
        if current is None:
            continue
        if current == "tier2":
            if "in full" in line:
                for token in BACKTICK_RE.findall(line):
                    if PLACEHOLDER_PATH_RE.match(token.strip()):
                        admit("tier2_full", token.strip())
            continue
        if not line.lstrip().startswith("|"):
            continue
        cells = line.strip().strip("|").split("|")
        first = cells[0] if cells else ""
        if set(first.strip()) <= {"-", ":", " "}:
            continue  # the header separator row
        for token in BACKTICK_RE.findall(first):
            admit(current, token.strip())

    if not saw_tier1_section:
        raise SystemExit(
            f"live-doc-census: FLOOR: no '## Tier 1' section in {BOOTSTRAP_CONTRACT} — "
            "the tier extractor is broken, not the repository"
        )
    for required in ("tier1", "tier2_full"):
        if not any(t == required for t in tier_of.values()):
            raise SystemExit(
                f"live-doc-census: FLOOR: parsed 0 {required} surfaces from "
                f"{BOOTSTRAP_CONTRACT} — the tier extractor is broken, not the repository"
            )
    return tier_of, sorted(set(unmatched)), counts


def reach_hops(surfaces: dict, nav: list) -> dict:
    """Navigation distance in hops from the tool-neutral entrypoint, over the nav graph.

    This is the reader's actual route: MEMORY_ARCHITECTURE.md §7 makes README.md the
    entrypoint every harness is routed to, so "how far is this surface from there" is a
    measurement of the read path rather than a proxy for one. A surface at no finite
    distance is reachable only by someone who already knows it exists.

    Count-floored: the entrypoint must reach something, or the nav extractor broke.
    """
    adj: dict[str, set[str]] = defaultdict(set)
    for src, dest in nav:
        a, b = surface_key(src, surfaces), surface_key(dest, surfaces)
        if a is not None and b is not None and a != b:
            adj[a].add(b)

    hops = {ENTRYPOINT: 0}
    frontier = [ENTRYPOINT]
    while frontier:
        nxt = []
        for node in frontier:
            for peer in sorted(adj.get(node, ())):
                if peer not in hops:
                    hops[peer] = hops[node] + 1
                    nxt.append(peer)
        frontier = nxt

    if len(hops) < 2:
        raise SystemExit(
            f"live-doc-census: FLOOR: {ENTRYPOINT} reaches 0 surfaces — the navigation "
            "extractor is broken, not the repository"
        )
    return hops


MANDATORY_IN_FULL = ("tier1", "tier2_full")

# ---------------------------------------------------------------------------------
# AXIS LIVENESS (leaf .4a)
# ---------------------------------------------------------------------------------
# A two-axis cap pair (lines, bytes) implies a density: bytes_cap / lines_cap. Only the
# axis whose implied density crosses the surface's ACHIEVABLE density band can ever bind;
# the other is arithmetically unreachable. ANVIL has exactly two hand-derived cap pairs and
# BOTH have a dead line axis -- .13 recorded this for MEMORY.md as a fact about that file,
# and it is a property of every pair this project sets.
#
# THIS IS NOT AN ARGUMENT FOR LOWERING A LINE CAP. Fitting a cap to current size is what
# 0036 §(c) and 0040 §(c) both refused, and .13 says so explicitly. A dead axis costs
# nothing and revives if density falls. What is wrong is the CLAIM: DOCTRINE_ENFORCEMENT.md
# §10 tells the reader both axes are load-bearing, for both doctrines, and at the observed
# densities neither line axis can fire. The rule this mode enforces is therefore about
# DECLARATION: state a pair's implied density beside it, so a dead axis is visible when it
# is minted rather than discovered two months later.
#
# The subject mapping below is AUTHORITATIVE, not a shadow (0033 test 1): no set in this
# repository enumerates "which check caps which surface" -- §10's table is prose about
# doctrines, not a machine-readable pairing -- so there is nothing this can fall out of date
# against. The VALUES are never copied; they are read from the enforcing script, which is
# the authority, so a cap change here needs no edit.
CAP_PAIRS = (
    ("README.md", "scripts/check_readme_growth.sh", "LINE_CAP", "BYTE_CAP"),
    ("MEMORY.md", "scripts/check_memory_architecture.sh",
     "MEMORY_POINTER_LINE_CAP", "MEMORY_POINTER_BYTE_CAP"),
)


def _cap_value(script: str, var: str) -> int:
    """Read one cap constant out of the shell check that enforces it."""
    text = open(os.path.join(ROOT, script), encoding="utf-8").read()
    m = re.search(rf'^{re.escape(var)}=(?:"\$\{{{re.escape(var)}:-)?(\d+)', text, re.M)
    if not m:
        raise SystemExit(
            f"live-doc-axes: FLOOR: no {var} found in {script} — the cap extractor is "
            "broken, not the repository"
        )
    return int(m.group(1))


def axis_liveness_report(surfaces: dict) -> int:
    """Report, for every declared cap pair, whether BOTH axes can actually bind."""
    print(f"{'SURFACE':<14}{'LINES':>7}{'BYTES':>8}{'B/LINE':>8}"
          f"{'LINE CAP':>10}{'BYTE CAP':>10}{'IMPLIED':>9}{'BYTE CAP BINDS AT':>19}{'LINE AXIS':>12}")
    dead = []
    for subject, script, lvar, bvar in CAP_PAIRS:
        s = surfaces[subject]
        lines, byts = s["lines"], s["bytes"]
        lcap, bcap = _cap_value(script, lvar), _cap_value(script, bvar)
        density = byts / lines
        implied = bcap / lcap
        binds_at = bcap / density
        live = binds_at >= lcap
        if not live:
            dead.append(subject)
        print(f"{subject:<14}{lines:>7}{byts:>8}{density:>8.1f}"
              f"{lcap:>10}{bcap:>10}{implied:>9.1f}{binds_at:>16.1f} ln"
              f"{('live' if live else 'VESTIGIAL'):>12}")
    print(f"\n{len(CAP_PAIRS)} ENFORCED cap pair(s); {len(dead)} with a VESTIGIAL line axis"
          + (f" — {', '.join(dead)}" if dead else ""))
    print("A line axis is vestigial when the byte cap binds first at the surface's own")
    print("density. It is NOT a reason to lower the line cap — fitting a cap to current")
    print("size is what 0036 §(c) and 0040 §(c) refused. It IS a reason to stop claiming")
    print("both axes are load-bearing, and to declare a pair's implied density when set.")
    return declared_limits_report(surfaces)


# ---------------------------------------------------------------------------------
# THE DECLARED LIMITS (leaf .4b1)
# ---------------------------------------------------------------------------------
# .4a settled the METHOD; .4b applies it. Every number a surface declares is either a
# JUDGEMENT stated with its derivation (the health target, read off the contract's own
# enumerable content) or ARITHMETIC over that judgement and the measured transaction
# quantum. This mode re-derives the arithmetic half and FAILS when a declared value does
# not reproduce -- so the expensive failure mode the .4/.4a split exists to prevent, one
# wrong number among many under a ratchet that makes raising it costly, is caught by the
# instrument rather than by a reader two months later.
#
# WHAT IS DELIBERATELY NOT RE-DERIVED: the CEILING of a surface entering as transition
# debt. Its derivation is `baseline + quantum` at a stated date, and a checker that
# recomputed it from the LIVE baseline would let the ceiling ratchet UP every time the
# surface grew -- the exact self-authorizing move the doctrine forbids ("a surface
# declaration cannot authorize itself"). It is therefore a frozen number here, verified
# only against the declared derivation, and .5 pins the baseline it was taken from.
#
# NOT A GATE, like --census: absent from scripts/check_doctrines.sh. The doctrine's
# unconditional checker is .6b/.7's job, and building it here would be the second
# mechanism for one job that feedback_full_factorization forbids.
ROUND_BYTES, ROUND_LINES, ROUND_MAXLINE = 1024, 16, 256

# The three measured axes, in the order every report prints them.
AXES = ("lines", "bytes", "max_line_bytes")


def _roundup(value: float, unit: int) -> int:
    import math

    return int(math.ceil(value / unit) * unit)


def warning_milestone(target: dict, quantum: int) -> dict:
    """The `warning` milestone one surface's health target and quantum imply, on both axes.

    ONE copy, shared by `--axis-liveness`'s `declared_limits_report`, `--partitions`'
    aggregate leg and `--state --assume-quantum` (`feedback_full_factorization`). It was
    **three** copies until `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.59`, and two of them
    agreed: the hypothetical rounded `quantum / the DECLARED implied density` while the two
    assertions took `ceil(quantum / the ARITHMETIC density)`. They disagreed on **3 of 13**
    aggregate records — `task-tree-index` 273 vs 274, `session-bootstrap` 222 vs 223,
    `archive-front-door` 93 vs 94 — and the landed declaration matched the **assertion** on
    all three, so no record was ever wrong and only the reader was misled. It misled one:
    `-3.52`'s acceptance published the hypothetical's **223**, which fails `--axis-liveness`
    by name.

    THE LINE FORM IS DERIVED, NOT CHOSEN, and the derivation is an identity rather than a
    preference. Writing `d = target.bytes / target.lines`, the largest line count whose
    implied size still fits under the byte warning is

        floor((target.bytes - quantum) / d) = floor(target.lines - quantum/d)
                                            = target.lines - ceil(quantum/d)

    exactly, for integral `target.lines`. So `ceil` **is** *"the last line that still fits
    below the byte warning"*, and `round` is not: at `quantum = 2496` it returns 223 for
    `session-bootstrap`, whose implied 14,931 B already exceeds that surface's 14,912 B byte
    warning — the line axis would read `ok` while the byte axis read `warning`, which is the
    two axes disagreeing about when one ordinary update stops fitting.

    The ARITHMETIC density is used rather than the declared one for the same reason:
    `--partitions` accepts a declared `implied_density_bytes_per_line` within `0.05` of the
    arithmetic, so a consumer that divides by the declared value inherits a tolerance the
    assertion does not have.
    """
    import math

    density = target["bytes"] / target["lines"]
    return {"lines": target["lines"] - math.ceil(quantum / density),
            "bytes": target["bytes"] - quantum}


def milestone_state(m: dict, lim: dict) -> tuple[str, dict]:
    """Where a measurement sits against one surface's declared limits.

    ONE copy of the milestone predicate, shared by --axis-liveness and --debt.
    feedback_full_factorization: a second copy would drift, and the two reports
    disagreeing about whether a surface is past rollover is precisely the failure a
    debt record exists to make un-arguable.

    Returns the worst axis state plus the per-axis verdict, because collapsing to one
    label loses real facts -- MEMORY.md is past ROLLOVER on bytes while ALSO past its
    max-line target, and a debt record that recorded only "rollover" would drop the
    axis .4b1 had to debt-size the ceiling for.

    max_line_bytes carries a target and a ceiling but NO milestones: a single line is
    not appended to incrementally, so there is nothing for a warning to warn about.
    Over its target is therefore `warning` -- the same treatment .4b1's report gave it.
    """
    tgt, mile, ceil_ = lim["health_target"], lim["milestones"], lim["ceiling"]
    per: dict[str, str] = {}
    for axis in AXES:
        if m[axis] > ceil_[axis]:
            per[axis] = "OVER-CEILING"
        elif axis == "max_line_bytes":
            per[axis] = "warning" if m[axis] > tgt[axis] else "ok"
        elif m[axis] > mile["rollover_required"][axis]:
            per[axis] = "rollover"
        elif m[axis] > mile["warning"][axis]:
            per[axis] = "warning"
        else:
            per[axis] = "ok"
    order = ("ok", "warning", "rollover", "OVER-CEILING")
    worst = max(per.values(), key=order.index)
    return worst, per


def declared_limits_report(surfaces: dict) -> int:
    """Re-derive every declared limit block from its own stated inputs."""
    import math

    path = os.path.join(ROOT, REGISTRY)
    with open(path, encoding="utf-8") as fh:
        reg = json.load(fh)
    records = reg.get("surfaces", [])

    limited = [r for r in records if r.get("limits")]
    snapshots = [r for r in records if r.get("lifecycle") == "bounded_snapshot"]
    if not limited:
        print("live-doc-limits: FLOOR: 0 records carry a limits block — the registry read "
              "is broken, not the repository", file=sys.stderr)
        return 1

    print(f"\n{'SURFACE':<40}{'LN':>5}{'TARGET LN':>10}{'BYTES':>9}{'TARGET B':>10}"
          f"{'IMPLIED':>9}{'BINDS':>7}{'STATE':>10}")
    bad, states = 0, {}
    for rec in sorted(limited, key=lambda r: r["path"]):
        p, lim = rec["path"], rec["limits"]
        if lim.get("kind") != "fixed_aggregate":
            continue
        s = surfaces[p]
        tgt, mile, ceil_ = lim["health_target"], lim["milestones"], lim["ceiling"]
        quantum = lim["transaction_quantum"]["bytes"]

        implied = tgt["bytes"] / tgt["lines"]
        if abs(implied - lim["implied_density_bytes_per_line"]) > 0.05:
            print(f"live-doc-limits: FAIL: {p} declares implied density "
                  f"{lim['implied_density_bytes_per_line']}, arithmetic gives {implied:.1f}",
                  file=sys.stderr)
            bad = 1
        exp_warn = warning_milestone(tgt, quantum)
        for axis, got, exp in (("bytes", mile["warning"]["bytes"], exp_warn["bytes"]),
                               ("lines", mile["warning"]["lines"], exp_warn["lines"])):
            if got != exp:
                print(f"live-doc-limits: FAIL: {p} warning.{axis} is {got}, "
                      f"target - quantum gives {exp}", file=sys.stderr)
                bad = 1
        for axis in ("lines", "bytes"):
            if mile["rollover_required"][axis] != tgt[axis]:
                print(f"live-doc-limits: FAIL: {p} rollover_required.{axis} is "
                      f"{mile['rollover_required'][axis]}, health target is {tgt[axis]} — "
                      "ordinary appends stop AT the health target", file=sys.stderr)
                bad = 1
        if "enforced_by" not in ceil_:
            exp_ceiling = _roundup(tgt["bytes"] + quantum, ROUND_BYTES)
            if not lim.get("debt_sized_ceiling") and ceil_["bytes"] != exp_ceiling:
                print(f"live-doc-limits: FAIL: {p} ceiling.bytes is {ceil_['bytes']}, "
                      f"target + quantum rounded up gives {exp_ceiling}", file=sys.stderr)
                bad = 1
        for axis, unit in (("lines", ROUND_LINES), ("bytes", ROUND_BYTES),
                           ("max_line_bytes", ROUND_MAXLINE)):
            # The rounding assertion holds only for ceilings THIS doctrine mints. An
            # ENFORCED ceiling is read from the shell check that owns it (README-GROWTH's
            # 250 lines, MEMORY-ARCH's 50) and those predate the rounding rule; asserting
            # it against them would demand an edit to a cap this leaf has no authority to
            # touch -- and lowering a cap as a side effect of a tidiness rule is exactly
            # what 0036 §(c) and 0040 §(c) refused.
            if "enforced_by" not in ceil_ and ceil_[axis] % unit:
                print(f"live-doc-limits: FAIL: {p} ceiling.{axis} {ceil_[axis]} is not a "
                      f"multiple of the declared rounding unit {unit}", file=sys.stderr)
                bad = 1
            if ceil_[axis] < tgt[axis]:
                print(f"live-doc-limits: FAIL: {p} ceiling.{axis} is below its health "
                      "target — a ceiling is a quarantine boundary above the target",
                      file=sys.stderr)
                bad = 1

        state, _ = milestone_state(s, lim)
        states[p] = state
        binds = "bytes" if (tgt["bytes"] / (s["bytes"] / s["lines"])) < tgt["lines"] else "lines"
        print(f"{p:<40}{s['lines']:>5}{tgt['lines']:>10}{s['bytes']:>9}{tgt['bytes']:>10}"
              f"{implied:>9.1f}{binds:>7}{state:>10}")

    missing = [r["path"] for r in snapshots if not r.get("limits")]
    for p in missing:
        print(f"live-doc-limits: FAIL: bounded_snapshot {p} carries no limits block — "
              "the class a fixed aggregate cap lands on (0040 §(j))", file=sys.stderr)
        bad = 1

    tally = {}
    for st in states.values():
        tally[st] = tally.get(st, 0) + 1
    print(f"\n{len(states)} surface(s) with a fixed aggregate cap, all arithmetic re-derived: "
          + ", ".join(f"{k}={v}" for k, v in sorted(tally.items())))
    unmeasured = [r["path"] for r in records if not r.get("limits")]
    if unmeasured:
        print(f"{len(unmeasured)} surface(s) still UNMEASURED (never 'compliant') — the "
              "classes whose limit is not a fixed aggregate cap, owned by .4b2")
    else:
        # .4b2c landed the last block. The distinction the sentence above drew still
        # holds and is worth keeping visible: this mode re-derives the ONE class a fixed
        # aggregate cap legitimately lands on, and a green line here says nothing about
        # the other 23 -- their arithmetic is --authority's, --partitions' and
        # --operations'. A count of zero is not a claim that everything is bounded.
        print(f"0 surface(s) UNMEASURED — all {len(records)} carry a limits block since "
              ".4b2c. The other 23 declare a limit of a different KIND; re-derive them "
              "with --authority, --partitions and --operations, never from this line")
    return 1 if bad else 0


# ---------------------------------------------------------------------------------
# TRANSITION DEBT (leaf .5a)
# ---------------------------------------------------------------------------------
# The doctrine admits a surface that is already past a milestone at adoption time only
# as EXPLICIT TRANSITION DEBT, and only "with its exact measured baseline, named
# remediation owner, deadline or ordered frontier, and unchanged ceiling". This mode
# holds each of those four clauses to something a reader can re-run.
#
# THE RECORD'S OWN STATE IS RECOMPUTED FROM ITS OWN PINNED BASELINE, NEVER FROM THE
# LIVE TREE. `state_at_pin` and `axes_past_milestone` are facts about the day the debt
# was entered, so re-deriving them from today's file would manufacture a "stale
# declaration" failure every time the surface moved a byte -- and would quietly turn a
# pinned historical fact into a live claim nobody authorised. Recomputed from the
# baseline they are arithmetic, they are falsifiable, and they cannot go stale.
#
# ACTUAL *BELOW* BASELINE IS A FAILURE, and it is the doctrine's own "stale debt
# headroom" made mechanical: "an atomic content reduction may lower [the baseline] so
# the ceiling can ratchet down". A baseline left standing above a surface that has
# shrunk preserves headroom the migration already paid for -- the ratchet running
# backwards. The tolerance is ONE TRANSACTION QUANTUM rather than one byte, because
# the doctrine's unit here is a transaction ("an atomic content reduction") and the
# quantum is this repository's measured size for one; a smaller shrink is noise.
#
# OVER-CEILING IS REPORTED, NOT FAILED, and the boundary is deliberate. Like --census
# and --axis-liveness this mode is absent from scripts/check_doctrines.sh: its exit
# code reports INSTRUMENT AND DECLARATION health -- a broken extractor, an unowned
# debt, a rewritten baseline, a raised ceiling -- never the repository's compliance
# with its own limits. Failing here on docs/TASK_TREE.md's live breach would make the
# instrument unrunnable on the one day it is most needed, which is the reason .3 gave
# for keeping the census out of the driver. Actual usage above an inclusive ceiling is
# on the doctrine's minimum fail list for THE CHECKER, and that checker is .6b/.7's.
#
# THE PREVIOUS REVISION COMES FROM GIT, so the two clauses that are only meaningful
# across time -- a baseline that cannot increase, a ceiling that cannot be raised --
# are checked against something the author of this commit did not write. --prev-registry
# points that comparison at a constructed file instead, which is how its controls are
# carried: a rung-R1 parameter sweep (0047) with no substitution to mis-apply.
#
# ---------------------------------------------------------------------------------
# TRANSITION DEBT ACROSS EVERY LIMIT KIND (leaf .5b)
# ---------------------------------------------------------------------------------
# .5a pinned debt for the 13 `fixed_aggregate` surfaces .4b1 limited. .4b2 then limited the
# other 23 with THREE limit kinds that mint no milestone at all -- `authority_governed`
# (the doctrine forbids a fixed aggregate target on maintained_reference outright),
# `partitioned` and `operation_bounded` (per-part milestones are inapplicable because what
# relieves per-part pressure is PARTITION, not an append). So "past a milestone" does not
# generalize, and without this block the mode would have had nothing to say about 23 of 36
# records while reporting a clean five.
#
# WHAT DOES GENERALIZE IS THE DENOMINATOR. The doctrine admits transition debt only with
# "its exact measured baseline, named remediation owner, deadline or ordered frontier, and
# unchanged ceiling" -- every clause of which presupposes a LIMIT the surface is past. A
# debt subject is therefore a record carrying a DERIVED target the tree measures ABOVE, and
# the dimension that target lives on follows from the limit kind:
#
#   fixed_aggregate    -> aggregate_axes  lines / bytes / max_line_bytes vs milestones
#   partitioned        -> per_part        a part's bytes vs its contract-derived target
#   operation_bounded  -> per_part        the same, on the one declared cost-model block
#   authority_governed -> navigation      entry hops / index depth vs the class targets
#
# THE DIMENSION IS DERIVED FROM THE LIMIT KIND, NEVER DECLARED. A `dimension` field beside
# `limits.kind` would be derivable from it, growth-coupled to it and silent when it fell
# behind -- decision 0033's three-part shadow test passing on all three counts -- and it
# would have forced an edit to five landed .5a records to add a value they already imply.
#
# AN `unmet` LIMIT IS NOT DEBT, AND THAT IS THIS LEAF'S OWN NAMED TRAP: "a surface with no
# limit is UNMEASURED, and unmeasured is not the same as past-warning, so pinning debt for
# it would be a declaration with no denominator." Eleven requirements across the registry
# are `unmet` -- four file counts, four aggregates, five ledger requirements, two projection
# requirements -- and every one is a MISSING MECHANISM owned by .9/.16b/.19/.21, not a
# surface over a number. A debt record pinned against one FAILS here rather than being
# banked as diligence, and a surface whose ONLY gap is an unmet limit is not a debt subject
# at all: docs/evidence/ measures 0 parts over its derived target and carries no record.
#
# THE ACROSS-TIME CLAUSE FOR A CLASS WITH NO CEILING IS ITS TARGET, and nothing checked it.
# maintained_reference mints no ceiling anywhere, so "unchanged ceiling" has nothing to
# bind; what an author could do instead is raise entry_hops_target or index_depth_target
# until the breach disappears -- which .17's acceptance forbids in those words ("it may not
# raise the entry_hops target to make the breach disappear") and which no mode observed.
# The navigation dimension therefore carries `target_unchanged_since`, and this mode holds
# the CLASS BLOCK's two targets against the previous registry revision: the same monotonic
# argument the ceiling clause makes, applied to the only number that class has.
DEBT_REQUIRED_COMMON = (
    "pinned_by_leaf", "pinned_date", "baseline", "baseline_measurement",
    "state_at_pin", "remediation_owner", "ordered_frontier_position",
)
# The aggregate-axes shape, unchanged from .5a: its five landed records must keep validating
# byte for byte, so this leaf ADDS dimensions rather than re-shaping the one that exists.
DEBT_REQUIRED = DEBT_REQUIRED_COMMON + (
    "axes_past_milestone", "allowance_bytes", "allowance_source", "ceiling_unchanged_since",
)
DEBT_REQUIRED_BY_DIMENSION = {
    "aggregate_axes": DEBT_REQUIRED,
    "per_part": DEBT_REQUIRED_COMMON + (
        "parts_past_target", "allowance_bytes", "allowance_source",
        "ceiling_unchanged_since",
    ),
    "navigation": DEBT_REQUIRED_COMMON + ("targets_past", "target_unchanged_since"),
}
# SILENCE IS A BREACH AND SO IS INVENTION -- .4b2c's requirement-set discipline, applied to
# the debt record. The declared key set must EQUAL the required set once the one optional
# field is removed, so an omitted clause and an invented limit nobody reviewed both fail.
DEBT_OPTIONAL = ("note",)
DEBT_DIMENSION = {
    "fixed_aggregate": "aggregate_axes",
    "partitioned": "per_part",
    "operation_bounded": "per_part",
    "authority_governed": "navigation",
}
DEBT_BASELINE_KEYS = {
    "aggregate_axes": AXES,
    "per_part": ("parts", "parts_over_target", "worst_part",
                 "worst_lines", "worst_bytes", "worst_max_line_bytes"),
    "navigation": ("entry_hops", "index_depth", "index_entries"),
}
# The baseline axes each dimension holds MONOTONIC NON-INCREASING across revisions. Only
# numbers appear here: `worst_part` is a name, and a repair that moves the worst part to a
# different file is not a widened baseline.
DEBT_MONOTONIC_KEYS = {
    "aggregate_axes": AXES,
    "per_part": ("parts_over_target", "worst_lines", "worst_bytes", "worst_max_line_bytes"),
    "navigation": ("index_depth",),
}
LEAF_ID_RE = re.compile(r"^- ID: `([A-Z][A-Z0-9-]+(?:\.[0-9A-Za-z-]+)*)`", re.M)
# The collection's COMPLETE front-door index (leaf .16b1): one identity row per member
# plus the node-id domain, generated by scripts/gen_task_index.py and held at exact
# parity with docs/tasks/ by ENUMERATION-PARITY. Named here because task_leaf_ids()
# resolves owner ids in the union of the files and this index.
TASK_INDEX = "docs/TASK_TREE_INDEX.md"


def part_pressure(parts: list[dict], target_bytes: int) -> dict:
    """One part list measured against one per-part target.

    ONE copy of the per-part predicate, shared by --partitions, --operations and --debt,
    for the reason milestone_state() gives for the milestone predicate: two reports
    disagreeing about whether a surface is over target is precisely what a debt record
    exists to make un-arguable. The worst figure is taken PER AXIS, because the
    byte-heaviest part is not always the one carrying the widest line.
    """
    return {
        "parts": len(parts),
        "parts_over_target": sum(1 for m in parts if m["bytes"] > target_bytes),
        "worst_part": max(parts, key=lambda m: m["bytes"])["name"] if parts else None,
        "worst_lines": max((m["lines"] for m in parts), default=0),
        "worst_bytes": max((m["bytes"] for m in parts), default=0),
        "worst_max_line_bytes": max((m["max_line_bytes"] for m in parts), default=0),
    }


def nav_state(measured: dict) -> tuple[str, dict]:
    """Where one navigation measurement sits against the two class targets.

    Returns the label plus the per-target verdict, exactly as milestone_state() does for
    the aggregate axes -- collapsing to one word would drop the fact that a surface can be
    both unreachable AND indexed too deep, which is two repairs and not one.

    THE DEPTH COMPARISON IS MADE ONLY WHERE THE FIXED TARGET APPLIES (`-2.37`, decision
    `0079`). It does not apply to a RECURSIVE index, and that is a statement about the
    ARTIFACT rather than a licence any record can grant itself: `index_shape()` reports
    `paged` from the tree, so the eligibility is measured, never declared. The number is
    still measured, still declared and still drift-checked -- what changes is what it is
    compared against, which is why nothing is hidden by this branch.
    """
    past: dict[str, str] = {}
    if measured["entry_hops"] is None:
        past["entry_hops"] = "unreachable"
    elif measured["entry_hops"] > ENTRY_HOPS_TARGET:
        past["entry_hops"] = "over-target"
    # ABSENT MEANS THE TARGET APPLIED, and that default is the ratchet rather than a
    # convenience: --debt calls this on a PINNED baseline, which is a historical
    # measurement it may not rewrite, and a baseline carrying no such field necessarily
    # predates `0079` — under which contract the target applied to every shape. Defaulting
    # the other way would retire a pinned breach by adding a key nobody wrote.
    if (measured.get("fixed_index_depth_target", INDEX_DEPTH_TARGET) != "inapplicable"
            and measured["index_depth"] > INDEX_DEPTH_TARGET):
        past["index_depth"] = "over-target"
    if not past:
        return "ok", past
    return ("UNREACHED" if past.get("entry_hops") == "unreachable" else "debt"), past


def navigation_state(path: str, rec: dict, hops: dict) -> tuple[str, dict, dict]:
    """One maintained_reference surface's navigation measurement, label and verdict.

    ONE copy, shared by --authority and --debt, for the reason milestone_state() gives:
    two reports describing the same surface differently is what a debt record exists to
    make un-arguable. `entry_hops` is None where no route from the entrypoint reaches the
    surface -- an infinite distance, a stronger breach than a finite one, labelled so.
    """
    # The complete index is the front door's own completeness declaration where it has one
    # -- the same field --partitions' front-door clause reads, so the document a reader is
    # promised is the document this measures. No second declaration to keep in step.
    comp = ((rec.get("limits") or {}).get("front_door") or {}).get("completeness") or {}
    shape = index_shape(path, rec.get("front_door"), comp.get("index"), comp.get("kind"),
                        comp.get("generator"))
    # A `query_contract` door produces no member count, so the measurement says so in the
    # registry's own vocabulary rather than in a sentinel a reader has to decode -- the same
    # word `file_count` uses on this class, for the same reason: an absent bound must be
    # DECLARED inapplicable, never left as silence.
    entries = "inapplicable" if shape["entries"] is None else shape["entries"]
    # A RECURSIVE INDEX TAKES NO FIXED DEPTH TARGET, and the eligibility is read from the
    # TREE (`-2.37`, decision `0079`). Same word `index_entries` and `file_count` already
    # use on this class, for the same doctrine sentence -- an absent fixed target must be
    # DECLARED inapplicable, never left as silence and never softened into a bigger number.
    #
    # THE BIT READ HERE IS `distributes_members`, NOT `paged`, AND THE NARROWING IS MEASURED
    # (`-2.6b1`, amending `0079`). `0079`'s argument is that the per-file bound and a fixed
    # depth target cannot BOTH hold -- which is true when the paging carries the MEMBERS, and
    # false when an index pages only a lookup set while still naming every member in its root.
    # Reading `paged` here would let a surface of the second shape declare a target it plainly
    # reaches `inapplicable`, which is the move `0079` itself forbids and §6.1's classification
    # asserted ahead of its measurement. `_paged_index_shape` derives both bits in one walk.
    depth_target = ("inapplicable" if shape["distributes_members"]
                    else INDEX_DEPTH_TARGET)
    measured = {"entry_hops": hops.get(path), "index_depth": shape["depth"],
                "index_entries": entries, "index": shape["index"],
                "fixed_index_depth_target": depth_target}
    label, past = nav_state(measured)
    return label, measured, past


def part_state(base: dict, target: dict, ceiling: dict) -> tuple[str, dict]:
    """Where a per-part measurement sits against its own target and its frozen ceiling.

    The per-part sibling of milestone_state(), and it mints no milestones for the reason
    both class blocks record: what relieves per-part pressure is PARTITION, not an append,
    so there is no ordinary transaction for a warning to warn about. What remains is the
    doctrine's other pair -- the health target and the inclusive enforcement ceiling.
    """
    per: dict[str, str] = {}
    for axis, worst in (("lines", base["worst_lines"]), ("bytes", base["worst_bytes"]),
                        ("max_line_bytes", base["worst_max_line_bytes"])):
        if ceiling.get(axis) and worst > ceiling[axis]:
            per[axis] = "OVER-CEILING"
        elif target.get(axis) and worst > target[axis]:
            per[axis] = "over-target"
        else:
            per[axis] = "ok"
    order = ("ok", "over-target", "OVER-CEILING")
    return max(per.values(), key=order.index), per


def _per_part_block(lim: dict) -> dict | None:
    """The one block carrying a per-part health target, whichever kind declares it.

    `partitioned` puts it at `per_part`; `operation_bounded` puts it inside the containment
    requirement whose UNIT is derivable even where its EXTENT is not -- the cost-model node
    --operations already re-derives. Located by that marker rather than by a hardcoded path,
    so a third operation-bounded class needs no edit here.

    `authority_governed` reads the same `per_part` key since `.16b2`, because that class
    bounds each part too -- it replaces only the FIXED AGGREGATE CAP with exact per-change
    authority. Most of its records carry a status and no arithmetic; per_part_state()
    already returns None on a block with no numeric target, so the two shapes coexist with
    no flag deciding between them.
    """
    if lim.get("kind") in ("partitioned", "authority_governed"):
        return lim.get("per_part")
    for blk in (lim.get("containment") or {}).values():
        if not isinstance(blk, dict):
            continue
        for node in blk.values():
            if isinstance(node, dict) and node.get("cost_model"):
                return node
    return None


def debt_dimension(lim: dict) -> str:
    """The dimension a limit block mints a target on — derived from what it DECLARES.

    A per-kind constant was enough while each kind minted exactly one dimension. `.16b2`
    ends that: a maintained_reference COLLECTION mints navigation targets from its class
    AND an arithmetic per-part target of its own, and the kind alone cannot say which one
    a debt baseline is pinned against. Reading the block instead keeps the property that
    made the constant safe -- the dimension is still DERIVED and never declared, because
    an author cannot move it without deleting the arithmetic block, which --partitions
    (numbers absent) and --authority (`derived` with no health target) both fail on.

    It reproduces DEBT_DIMENSION exactly on every kind that mints one dimension, and where
    it does NOT, debt_report() requires the record to be the one shape this widening was
    written for -- so a departure from the kind map is a checked event, never a silent one.
    """
    blk = _per_part_block(lim) or {}
    if (blk.get("health_target") or {}).get("bytes"):
        return "per_part"
    return DEBT_DIMENSION[lim["kind"]]


def per_part_state(path: str, lim: dict) -> dict | None:
    """Measured per-part debt facts for one record, or None if it mints no part target."""
    blk = _per_part_block(lim)
    if not blk or not lim.get("part_selector"):
        return None
    target = (blk.get("health_target") or {}).get("bytes")
    if not target:
        return None
    parts = _measure_parts(lim)
    if not parts:
        raise SystemExit(f"live-doc-debt: FLOOR: {path}'s part selector matched 0 parts — "
                         "the selector is broken, not the repository")
    state = part_pressure(parts, target)
    state["target"] = blk.get("health_target") or {}
    state["ceiling"] = blk.get("ceiling") or {}
    state["quantum_bytes"] = (blk.get("ceiling_basis") or {}).get("quantum_bytes", 0)
    return state


def task_index_paths() -> list[str]:
    """Every file the collection's front-door id domain is spread across, root first.

    THE DOMAIN IS A SET OF FILES SINCE `-2.6b2` (decision `0080`), AND EVERY READER FOLLOWS IT
    THROUGH THIS ONE FUNCTION rather than each deriving the shard directory for itself. The
    root still carries the ids inline when a repository's whole domain fits one file, so BOTH
    shapes are covered — the same choice the widened `ENUMERATION-PARITY` pair makes, and for
    the reason `-2.5c2` recorded on the sibling surface: a generator that emits two shapes must
    not be read by an extractor that knows only the current one.

    The generated index and shards are local views. The caller must materialize them
    before using the index to resolve historical task IDs.
    """
    return index_files(TASK_INDEX)


def task_leaf_ids() -> tuple[set[str], int]:
    """Every task-tree node id in the domain — the collection's files AND its index.

    A "named remediation owner" that names nothing is the self-tick §6.1 disqualifies,
    so the name is RESOLVED rather than read. Count-floored against a DERIVED floor,
    not a fitted one: every tree file declares at least its own root node, so the id
    count cannot legitimately fall below the file count. An extractor that matched
    nothing would otherwise let every owner check pass vacuously — the §9 failure, in
    the leg that exists to prove an owner exists at all.

    THE DOMAIN IS THE UNION, AND THAT IS THE POINT OF `.16b1`. Every commit subject
    carries a work-unit id that must resolve here (`MEMORY_ARCHITECTURE.md` §8), and
    `.16b` measured that 222 of 479 governed-era commit-touch events resolve ONLY in a
    terminal tree's file — so a collection that can never seal a member is the price of
    reading the files alone. `docs/TASK_TREE_INDEX.md` carries the id domain, and it is a
    generated projection held at exact parity with these files by `ENUMERATION-PARITY`,
    so TODAY the union adds nothing and every number this module reports is unchanged.
    What it buys is that the domain OUTLIVES a member: after an archive transition the
    index keeps the ids the departed file declared, and resolution stays green.
    """
    files = [p for p in sh("git", "ls-files", "docs/tasks").splitlines() if p.endswith(".md")]
    ids: set[str] = set()
    for p in sorted(files):
        with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
            ids |= set(LEAF_ID_RE.findall(fh.read()))
    if len(ids) < len(files):
        raise SystemExit(
            f"live-doc-debt: FLOOR: parsed {len(ids)} leaf id(s) from {len(files)} task "
            "file(s) — every tree declares at least its own root, so the extractor is "
            "broken, not the repository"
        )
    index_paths = task_index_paths()
    index_ids: set[str] = set()
    for p in index_paths:
        try:
            with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
                index_ids |= set(LEAF_ID_RE.findall(fh.read()))
        except OSError:
            continue
    if not index_ids:
        raise SystemExit(
            f"live-doc-debt: FLOOR: parsed 0 node id(s) from {TASK_INDEX} and its "
            f"{len(index_paths) - 1} shard(s) — the collection's front-door index carries "
            "the id domain, so an empty read is a broken extractor, not an empty domain"
        )
    return ids | index_ids, len(files)


def _prev_registry(prev_path: str | None) -> tuple[dict, str]:
    """The registry as it stood BEFORE this working tree — the across-time authority."""
    if prev_path:
        with open(os.path.join(ROOT, prev_path), encoding="utf-8") as fh:
            return json.load(fh), prev_path
    try:
        return json.loads(sh("git", "show", f"HEAD:{REGISTRY}")), f"HEAD:{REGISTRY}"
    except subprocess.CalledProcessError:
        return {}, f"HEAD:{REGISTRY} (absent)"


def _debt_measure(path: str, rec: dict, surfaces: dict, hops: dict) -> tuple:
    """(dimension, label, measurement) for one limited record, dispatched on limit kind.

    A label of `None` means the record mints no target on its dimension at all -- the two
    archive_terminal descriptors, whose class takes IDENTITY bounds and no growth bound, and
    any surface whose only gaps are `unmet`. Those are not debt subjects: an `unmet` limit
    is a missing MECHANISM with its own owner, never a surface over a number.
    """
    lim = rec["limits"]
    dim = debt_dimension(lim)
    if dim == "aggregate_axes":
        label, axes = milestone_state(surfaces[path], lim)
        return dim, label, {"axes": axes, "bytes": surfaces[path]["bytes"]}
    if dim == "per_part":
        st = per_part_state(path, lim)
        if st is None:
            return dim, None, None
        label, per = part_state(st, st["target"], st["ceiling"])
        st["past"] = {a: v for a, v in per.items() if v != "ok"}
        return dim, label, st
    label, measured, past = navigation_state(path, rec, hops)
    measured["past"] = past
    return dim, label, measured


def departure_breach(path: str, rec: dict, nav_label: str, nav_past: dict) -> str | None:
    """Why this record may not leave its kind's default debt dimension, or `None`.

    `debt_dimension()` reads the declaration's shape so a class minting TWO dimensions can be
    pinned against the right one; the risk that buys is a record drifting onto a dimension
    nobody intended, so a departure is a CHECKED event (`.16b2`).

    WHO MAY DEPART WAS NARROWED TO A `collection` BECAUSE THE SINGLETONS HAD NO PARTS, AND
    DECISION 0093 ENDED THAT (`-4.3b2`, decision 0095). The guard's own stated reason -- the
    doctrine requires this class to bound each part while replacing the fixed aggregate cap with
    exact per-change authority -- is a fact about the CLASS and says nothing about the kind, so
    the eligibility is the class. WHAT IT STILL BINDS IS ONE SHAPE, AND THE FIRST DRAFT OF THIS
    SENTENCE GOT IT WRONG: it said `23 of 42 limited records, every one of another lifecycle`,
    and the control refuted that -- `_per_part_block` reads `per_part` for `partitioned` and
    `authority_governed` only, and `partitioned` already DEFAULTS to `per_part`, so
    `authority_governed` is the only kind that can depart at all and the other 23 cannot reach
    this branch. It binds a FOREIGN lifecycle wearing `authority_governed`, and it is that
    shape's only observer: constructed in a worktree at `-4.3b2`, `--classify`, `--authority`,
    `--partitions` and `--operations` all exit 0 on it. An incidental observer is not an owner,
    which is `-4.51`'s subject.

    WHAT REPLACES THE KIND TEST IS AN ORDERING ONE, AND IT IS THE HALF THAT MATTERS. A record
    holds ONE `transition_debt` and `DEBT_REQUIRED_BY_DIMENSION` gives each dimension a DIFFERENT
    required key set, so a record that departs onto `per_part` while its NAVIGATION dimension is
    still past a target can declare only one of the two breaches it has -- and declaring the
    per-part one silently retires the navigation baseline, which is the rewrite 0083 and 0084
    forbid. The honest state for such a surface is the one the class already has:
    `per_part.status: pending` naming the leaf that discharges the navigation debt.

    MEASURED BEFORE IT WAS WRITTEN: silent on all 42 records today -- the four collections that
    already depart read `ok` on navigation -- and it fires on exactly the 3 maintained_reference
    singletons whose navigation is not `ok` and whose parts are over the class target. So it has
    a subject (0068) without having one today, which is what a guard placed ahead of a mint is
    for.

    THE NAVIGATION VERDICT IS A PARAMETER, not something this function measures, so a control
    sweeps it at rung R1 with no file to edit and no substitution to mis-apply (0047, and
    TOOLBOX.md section 6's `prefer a parameter sweep`). Its producer is `navigation_state()`,
    exercised live by that control's own `L2` row so the pair is not testing only itself.
    """
    lim = rec["limits"]
    if debt_dimension(lim) == DEBT_DIMENSION[lim["kind"]]:
        return None
    if rec.get("lifecycle") != MAINTAINED_REFERENCE:
        return (f"{path} is measured on the {debt_dimension(lim)!r} dimension, not the "
                f"{DEBT_DIMENSION[lim['kind']]!r} its kind {lim['kind']!r} defaults to — "
                "only a maintained_reference record may carry an arithmetic per-part block "
                "beside its class navigation targets")
    if nav_label != "ok":
        owner = ((rec.get("transition_debt") or {}).get("remediation_owner")
                 or "no navigation owner is declared")
        past = ", ".join(f"{k}={v}" for k, v in sorted(nav_past.items())) or "no axis named"
        return (f"{path} mints an arithmetic per-part target while its NAVIGATION dimension "
                f"reads {nav_label!r} ({past}) — a record holds ONE transition_debt with ONE "
                "dimension's key set, so this can only be declared by retiring the navigation "
                "baseline, which 0083/0084 forbid. Leave per_part.status `pending` naming "
                f"{owner}, and mint the target once that debt is discharged (0095)")
    return None


# The axis `--debt`'s `per_part` arithmetic actually measures. DERIVED rather than typed:
# `_debt_row` reads `baseline["worst_bytes"]` / `live["worst_bytes"]` against
# `ceiling["bytes"]`, so a reader who changes that arithmetic and forgets this constant is
# caught by `--binding-axis`'s own floor below, which re-derives the same key from
# `DEBT_BASELINE_KEYS` and refuses if it stops naming exactly one axis.
PER_PART_REPORTED_AXIS = "bytes"


def binding_axis_report(as_json: bool) -> int:
    """Which per-part axis will block an author FIRST, per partitioned collection.

    `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.69`. `--debt` holds a per-part baseline
    monotonic on **all three** axes (`DEBT_MONOTONIC_KEYS["per_part"]`), and then reports
    headroom on **one** of them: `_debt_row`'s per_part branch reads `worst_bytes` against
    `ceiling["bytes"]`. So a collection whose LINE headroom reaches zero shows nothing at
    all in the mode that exists to watch per-part pressure — which is how
    `docs/toolbox/` came to sit at **0** lines of headroom on two records while `--debt`
    reported it comfortable at 12,295 of 13,312 bytes.

    THE COMPARISON IS RELATIVE, AND THAT IS A DECISION RATHER THAN A CONVENIENCE. Lines,
    bytes and max-content-line bytes are incommensurable units, so "which binds first"
    cannot be answered in absolute headroom — 223 B of 585,728 and 0 lines of 160 are both
    at the wall, and the byte figure is numerically the larger. Each axis's worst part is
    therefore scored as `headroom / ceiling`, and the binding axis is the smallest. The
    absolute figure is printed beside it so the reading is checkable.

    IT MINTS NO LIMIT AND CHANGES NO VERDICT. The exit code is instrument health — a floor,
    never a compliance judgement — because the ratchet forbids raising the ceiling this
    would otherwise be an argument for, and `.69` rules that surfacing the axis is the whole
    treatment. Deterministic, reads the repository, mutates nothing.
    """
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)

    # FLOOR 0 — the reported axis is re-derived, not trusted. If `_debt_row`'s per_part
    # branch ever stops pinning exactly one `worst_<axis>` key this mode's whole premise
    # ("one axis is reported, three are ratcheted") is false and it must refuse.
    pinned = [k[len("worst_"):] for k in DEBT_BASELINE_KEYS["per_part"]
              if k.startswith("worst_") and k[len("worst_"):] in AXES]
    if PER_PART_REPORTED_AXIS not in pinned or len(pinned) < 2:
        raise SystemExit(
            "live-doc-binding-axis: FLOOR: the per_part baseline pins "
            f"{pinned} — this mode exists because THREE axes ratchet while ONE is "
            "reported, and that premise no longer holds")

    rows: list[dict] = []
    for rec in reg.get("surfaces", []):
        lim = rec.get("limits") or {}
        blk = _per_part_block(lim)
        if not blk or not lim.get("part_selector"):
            continue
        ceiling = blk.get("ceiling") or {}
        if not ceiling:
            continue
        parts = _measure_parts(lim)
        if not parts:
            raise SystemExit(
                f"live-doc-binding-axis: FLOOR: {rec['path']}'s part selector matched 0 "
                "parts — the selector is broken, not the repository")
        axes: dict[str, dict] = {}
        for axis in AXES:
            cap = ceiling.get(axis)
            if cap is None:
                continue
            head = sorted((cap - p[axis], p["name"]) for p in parts)
            axes[axis] = {
                "ceiling": cap,
                "worst_headroom": head[0][0],
                "worst_part": head[0][1],
                "relative": head[0][0] / cap,
                "at_or_past": sum(1 for h, _ in head if h <= 0),
                # the distribution `.69` asks for, in the only bucketing that survives
                # three incommensurable units: fraction of the ceiling still free
                "within_10pct": sum(1 for h, _ in head if h <= cap * 0.10),
                "within_25pct": sum(1 for h, _ in head if h <= cap * 0.25),
            }
        if not axes:
            raise SystemExit(
                f"live-doc-binding-axis: FLOOR: {rec['path']} declares a per-part ceiling "
                "naming none of the three axes")
        binding = min(axes, key=lambda a: axes[a]["relative"])
        rows.append({
            "path": rec["path"], "surface_id": rec.get("surface_id"),
            "parts": len(parts), "binding_axis": binding,
            "reported_axis": PER_PART_REPORTED_AXIS,
            "tracked": binding == PER_PART_REPORTED_AXIS,
            "axes": axes,
        })

    # FLOOR 1 — an empty population reads exactly like a healthy one.
    if not rows:
        raise SystemExit("live-doc-binding-axis: FLOOR: 0 partitioned collections found — "
                         "the registry walk is broken, not the repository")

    if as_json:
        json.dump({"reported_axis": PER_PART_REPORTED_AXIS, "collections": rows},
                  sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    untracked = [r for r in rows if not r["tracked"]]
    print(f"per-part BINDING AXIS over {len(rows)} partitioned collection(s); `--debt` "
          f"reports `{PER_PART_REPORTED_AXIS}` for every one of them")
    print(f"\n{'COLLECTION':<34}{'PARTS':>7}{'BINDS ON':>17}{'HEADROOM':>11}"
          f"{'OF CEILING':>12}{'AT/PAST':>9}{'<=10%':>7}  TRACKED  WORST PART")
    for r in sorted(rows, key=lambda r: r["axes"][r["binding_axis"]]["relative"]):
        a = r["axes"][r["binding_axis"]]
        print(f"{r['path']:<34}{r['parts']:>7}{r['binding_axis']:>17}"
              f"{a['worst_headroom']:>11}{100 * a['relative']:>11.1f}%"
              f"{a['at_or_past']:>9}{a['within_10pct']:>7}  "
              f"{'yes    ' if r['tracked'] else 'NO     '}  "
              f"{os.path.basename(a['worst_part'])[:38]}")
    print(f"\n{len(rows) - len(untracked)} of {len(rows)} collection(s) bind on the axis "
          f"`--debt` reports; {len(untracked)} bind on an axis NO reported mode tracks.")
    print("The per-part baseline is held monotonic on all THREE axes "
          "(DEBT_MONOTONIC_KEYS), so the")
    print("untracked axes are RATCHETED but their headroom is never printed — a part can "
          "reach zero")
    print("without any report saying so, and the next author to add one line pays a "
          "compression detour.")
    print("\nRELATIVE, not absolute: the three axes are incommensurable, so `headroom / "
          "ceiling` is what makes")
    print("`0 lines of 160` and `223 B of 585,728` comparable. Both are at the wall; the "
          "byte figure is larger.")
    print("\nNOT A GATE, and no limit is minted: the exit code is instrument health. "
          "`-5.69` ruled that")
    print("surfacing the axis is the treatment, and that a per-part WARNING milestone is "
          "refused — the")
    print("derivation `warning = target - T` needs a per-part quantum, and the quantum is "
          "measured in")
    print("BYTES by construction (a line is not a unit on every surface), so the axis that "
          "binds most often")
    print("is the one with no T to subtract.")
    return 0


def debt_report(surfaces: dict, nav: list, prev_path: str | None, as_json: bool) -> int:
    """Verify every transition-debt declaration, and report the live gap it covers."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    records = reg.get("surfaces", [])
    # EVERY LIMITED RECORD IS IN SCOPE SINCE .5b, dispatched on its limit kind. It was
    # scoped to `fixed_aggregate` at .4b2a for a real reason -- milestone_state() reads a
    # health_target / milestones / ceiling triple that only that kind carries, and adding
    # the 14 authority_governed blocks crashed this mode with a bare KeyError -- but the
    # scoping answered "which arithmetic runs" with "which surfaces have debt", and those
    # are different questions. .4b2 limited 23 surfaces on three kinds that mint no
    # milestone; this mode would otherwise have reported a clean five and been silent
    # about all 23. The dimension is DERIVED from the kind (DEBT_DIMENSION), never declared.
    limited = {r["path"]: r for r in records if (r.get("limits") or {}).get("kind")}
    # PRESENCE, not truthiness -- found by this leg's own control. `"transition_debt": {}`
    # is falsy in Python, so `r.get(...)` skipped an EMPTY declaration entirely: the
    # phantom and required-field legs both went quiet on a record that declares a debt
    # and says nothing about it. A key that is present is a claim, and a claim with no
    # content is the one shape a declaration check must never treat as absent.
    debts = {p: r for p, r in limited.items() if "transition_debt" in r}

    prev, prev_label = _prev_registry(prev_path)
    prev_by_path = {r["path"]: r for r in prev.get("surfaces", [])}
    prev_classes = prev.get("class_limits", {})
    classes = reg.get("class_limits", {})
    owners, task_files = task_leaf_ids()
    hops = reach_hops(surfaces, nav)

    bad, rows = 0, []

    def fail(msg: str) -> None:
        nonlocal bad
        print(f"live-doc-debt: FAIL: {msg}", file=sys.stderr)
        bad = 1

    if not limited:
        print("live-doc-debt: FLOOR: 0 records carry a limits block — the registry read "
              "is broken, not the repository", file=sys.stderr)
        return 1

    unknown = sorted({r["limits"]["kind"] for r in limited.values()} - set(DEBT_DIMENSION))
    for kind in unknown:
        fail(f"limits.kind {kind!r} maps to no debt dimension — a new limit kind must "
             "declare which target its debt is measured against, or it is unmeasured")
    if unknown:
        return 1

    # A DIMENSION THAT LEAVES ITS KIND'S DEFAULT IS A CHECKED EVENT (`.16b2`, widened at
    # `-4.3b2`). The predicate is `departure_breach()` above, which takes the navigation verdict
    # as an ARGUMENT so a control can sweep it without touching a file (rung R1); what is here
    # is only the walk that supplies it.
    for p, r in sorted(limited.items()):
        lim = r["limits"]
        if debt_dimension(lim) == DEBT_DIMENSION[lim["kind"]]:
            continue
        if r.get("lifecycle") == MAINTAINED_REFERENCE:
            nav_label, _nav_measured, nav_past = navigation_state(p, r, hops)
        else:
            nav_label, nav_past = "ok", {}
        breach = departure_breach(p, r, nav_label, nav_past)
        if breach:
            fail(breach)

    measured = {p: _debt_measure(p, r, surfaces, hops) for p, r in sorted(limited.items())}

    # (a) COVERAGE. Every limited surface past a target TODAY must carry a debt record.
    #     This is the §9 acceptance test's target: delete the subject — every
    #     transition_debt block — and this fires once per debt surface rather than
    #     passing quietly.
    for p, (_dim, label, _m) in measured.items():
        if label not in (None, "ok") and p not in debts:
            fail(f"{p} is past a declared target ({label}) and carries NO transition_debt "
                 "— the doctrine admits it only as explicit debt with a named owner")

    # (b) NO PHANTOM DEBT, and (b2) NO DEBT WITHOUT A DENOMINATOR. A record on a surface
    #     inside every target is a declaration the migration already paid; a record on a
    #     surface with no derived target at all is the trap this leaf was written around
    #     — `unmet` means the bounding mechanism does not exist, not that the surface is
    #     over something.
    for p in sorted(debts):
        _dim, label, _m = measured[p]
        if label is None:
            fail(f"{p} carries a transition_debt but its limits derive NO target on any "
                 "axis — an `unmet` limit is a missing mechanism with its own owner, and "
                 "debt pinned against one is a declaration with no denominator")
        elif label == "ok":
            fail(f"{p} carries a transition_debt but now sits inside every declared "
                 "target — the debt exception ENDS when the migration lands; close it")

    for p, rec in sorted(debts.items()):
        d, lim = rec["transition_debt"], rec["limits"]
        dim, live_state, live = measured[p]
        if live is None:
            continue

        # THE ANSWERED SET MUST EQUAL THE REQUIRED SET — .4b2c's discipline applied to the
        # debt record. Silence is a breach because a dimension with four clauses has four
        # ways to look compliant by omission; INVENTION is a breach because a limit nobody
        # reviewed is exactly what the ratchet exists to keep out.
        required = DEBT_REQUIRED_BY_DIMENSION[dim]
        declared = set(d) - set(DEBT_OPTIONAL)
        missing, extra = sorted(set(required) - declared), sorted(declared - set(required))
        if missing:
            fail(f"{p} transition_debt ({dim}) omits {', '.join(missing)}")
        if extra:
            fail(f"{p} transition_debt ({dim}) declares {', '.join(extra)}, which this "
                 "dimension does not define — an unreviewed clause in a debt record")
        if missing or extra:
            continue
        base_missing = sorted(set(DEBT_BASELINE_KEYS[dim]) - set(d["baseline"]))
        if base_missing:
            fail(f"{p} baseline omits {', '.join(base_missing)} — an 'exact measured "
                 f"baseline' on the {dim} dimension names every one of its axes")
            continue

        # (c) THE OWNER IS RESOLVED, not trusted.
        if d["remediation_owner"] not in owners:
            fail(f"{p} names remediation owner {d['remediation_owner']}, which is not a "
                 f"task-tree node id in any of the {task_files} docs/tasks/ file(s)")

        # (c2) A POSITIVE ALLOWANCE REQUIRES A NON-EMPTY SAMPLE (`-4.3b3b`, decision 0097).
        #      0085 made the allowance's DIMENSION binding; this holds its DENOMINATOR.
        #      `update_profile` reports a surface that has never grown as 0 growth commits
        #      and declares it UNMEASURED in its own footer -- so a positive allowance on
        #      such a surface cannot have been measured on it, and the only ways to get one
        #      are to borrow another surface's figure or to invent one. Both are the fit
        #      0036 (c) and 0086 (b) forbid, and the borrowed form is measurable: handed
        #      the class's smallest ordinary quantum (2,825 B), both zero-sample surfaces
        #      minted at `-4.3b3b` read `+ALLOW OVER` -- a breach manufactured by the
        #      denominator rather than by any growth, which is 0088's inflated-quantum
        #      finding arriving on this clause instead of on the warning milestone.
        #      ONE-SIDED BY CONSTRUCTION, and that is what stops it crying wolf: an
        #      allowance of 0 beside a large sample is conservative rather than wrong, so
        #      only the direction that cannot be right is asserted -- the same choice
        #      part_change_gate.py makes about a field that may shrink.
        #      The profile is read ONLY when the allowance is positive, so a compliant
        #      record costs nothing; measured, the mode goes 0.35 s -> ~1.2 s.
        if d.get("allowance_bytes"):
            sample = update_profile(p)["growth_commits"]
            if sample == 0:
                fail(f"{p} declares allowance_bytes {d['allowance_bytes']} on a surface "
                     "with ZERO growth commits — an allowance measured over an empty "
                     "sample is not a measurement, and a borrowed one manufactures a "
                     "breach no growth justifies (0085 fixed the allowance's DIMENSION; "
                     "this is its DENOMINATOR). Declare 0 and say so in allowance_source")

        # (d) THE RECORD IS INTERNALLY CONSISTENT: its declared state is arithmetic over
        #     its OWN baseline, so a hand-typed label cannot contradict its own numbers.
        if dim == "aggregate_axes":
            pin_state, pin_per = milestone_state(d["baseline"], lim)
            past_key = "axes_past_milestone"
        elif dim == "per_part":
            pin_state, pin_per = part_state(d["baseline"], live["target"], live["ceiling"])
            past_key = "parts_past_target"
        else:
            pin_state, pin_per = nav_state(d["baseline"])
            pin_per = dict(pin_per)
            past_key = "targets_past"
        if d["state_at_pin"] != pin_state:
            fail(f"{p} declares state_at_pin {d['state_at_pin']}, but its own pinned "
                 f"baseline gives {pin_state}")
        derived_past = ({a: v for a, v in pin_per.items() if v != "ok"}
                        if dim != "navigation" else pin_per)
        if dict(d[past_key]) != derived_past:
            fail(f"{p} declares {past_key} {dict(d[past_key])}, but its own pinned "
                 f"baseline gives {derived_past}")

        # (e) THE BASELINE NEVER WIDENS, and (f) THE CEILING IS NEVER RAISED — both
        #     across time, against a revision this commit's author did not write.
        before = prev_by_path.get(p, {})
        prev_debt = before.get("transition_debt")
        if prev_debt and set(DEBT_BASELINE_KEYS[dim]) <= set(prev_debt.get("baseline", {})):
            for axis in DEBT_MONOTONIC_KEYS[dim]:
                was, now = prev_debt["baseline"][axis], d["baseline"][axis]
                if was is not None and now is not None and now > was:
                    fail(f"{p} baseline.{axis} moved {was} → {now} against {prev_label}; a "
                         "debt baseline is monotonic NON-INCREASING — only an atomic "
                         "content reduction may move it, and only downwards")
        _debt_ratchet(p, dim, lim, before, classes, prev_classes, prev_label, fail)

        # (g) STALE DEBT HEADROOM: the surface shrank by more than one transaction and the
        #     baseline was left standing, so the ceiling cannot ratchet down. The unit is
        #     the surface's own quantum on the two sized dimensions; on `navigation` there
        #     is no quantum and no ceiling, so any improvement at all is stale headroom.
        rows.append(_debt_row(p, d, dim, live_state, live, lim, fail))

    if as_json:
        json.dump({"prev": prev_label, "debts": rows}, sys.stdout, indent=2, sort_keys=True)
        print()
        return 1 if bad else 0

    print(f"prior revision for the across-time clauses: {prev_label}")
    print(f"\n{'SURFACE':<44}{'DIMENSION':>15}{'PIN':>13}{'LIVE':>13}{'BASELINE':>10}"
          f"{'ACTUAL':>10}{'DRIFT':>8}{'CEILING':>10}{'+ALLOW':>11}  OWNER")
    for r in rows:
        cell = (lambda v: "—" if v is None else str(v))
        print(f"{r['path']:<44}{r['dimension']:>15}{r['state_at_pin']:>13}"
              f"{r['live_state']:>13}{cell(r['baseline']):>10}{cell(r['actual']):>10}"
              f"{cell(r['drift']):>8}{cell(r['ceiling']):>10}"
              f"{r['allowance_verdict']:>11}  {r['remediation_owner'].split('.')[-1]}")
    print(f"\n  the measured axis per dimension: aggregate_axes = the surface's bytes; "
          "per_part = its worst part's\n  bytes against the frozen per-part ceiling; "
          "navigation = steps below the front door (no ceiling exists).")
    print("  THE per_part BASELINE RATCHETS ON THREE AXES AND THIS COLUMN REPORTS ONE "
          "(`-5.69`): lines and\n  max-content-line headroom are held monotonic and never "
          "printed, so a part can reach ZERO on\n  the axis that binds it while this row "
          "reads comfortable. Run `--binding-axis` for which one\n  binds per collection.")
    starved = [r for r in rows if r["allowance_verdict"] == "OVER"]
    covered = sum(1 for _p, (_d, lb, _m) in measured.items() if lb not in (None, "ok"))
    print(f"\n{len(debts)} transition-debt record(s) over {len(limited)} limited surface(s) "
          f"({covered} past a declared target); {len(owners)} owner id(s) resolvable across "
          f"{task_files} task file(s)")
    print(f"{len(starved)} record(s) where baseline + one owned allowance does NOT fit below "
          "the ceiling — the doctrine's")
    print("\"current baseline plus owned allowance must fit below the ceiling\" clause: "
          + (", ".join(r["path"] for r in starved) if starved else "none"))
    byc = [r["path"] for r in rows if r["allowance_verdict"] == "by-constr"]
    print(f"{len(byc)} record(s) report `by-constr` rather than `fits`: a debt-sized "
          "per-part ceiling WAS derived as")
    print("roundup(worst + quantum), so that clause re-asserts its own arithmetic and "
          "cannot fail. Stated, not passed.")
    print("`n/a` is the navigation dimension, which mints no ceiling at all — its "
          "across-time bound is the CLASS TARGET.")
    print("OVER-CEILING is REPORTED here, never failed: this mode's exit code is "
          "declaration health, not")
    print("repository compliance. The unconditional checker that fails on it is .6b/.7's.")
    return 1 if bad else 0


def _debt_ratchet(p: str, dim: str, lim: dict, before: dict, classes: dict,
                  prev_classes: dict, prev_label: str, fail) -> None:
    """The across-time clause that forbids moving the bound instead of paying the debt.

    On the two sized dimensions the bound is a CEILING and the doctrine states the clause
    outright: "a debt entry requires an unchanged ceiling". `navigation` has no ceiling
    anywhere — maintained_reference mints none — so the same move is available one level
    up, on the CLASS TARGET, and nothing observed it. .17's acceptance forbids it in its
    own words: "it may not raise the entry_hops target to make the breach disappear."
    """
    if dim == "navigation":
        cls, prev_cls = (classes.get(MAINTAINED_REFERENCE, {}),
                         prev_classes.get(MAINTAINED_REFERENCE, {}))
        for field in ("entry_hops_target", "index_depth_target"):
            was, now = prev_cls.get(field), cls.get(field)
            if isinstance(was, int) and isinstance(now, int) and now > was:
                fail(f"{p} sits under class target {field}, which moved {was} → {now} "
                     f"against {prev_label}; this class mints no ceiling, so its TARGET is "
                     "what a debt entry holds unchanged — raising it makes the breach "
                     "disappear without paying it")
        return
    prev_ceiling = _debt_ceiling(before.get("limits") or {}, dim)
    now_ceiling = _debt_ceiling(lim, dim)
    for axis in AXES:
        was, now = prev_ceiling.get(axis), now_ceiling.get(axis)
        if isinstance(was, int) and isinstance(now, int) and now > was:
            fail(f"{p} ceiling.{axis} moved {was} → {now} against {prev_label}; a debt "
                 "entry requires an UNCHANGED ceiling and raising one you have just "
                 "breached is the self-authorizing move the doctrine forbids")


def _debt_ceiling(lim: dict, dim: str) -> dict:
    """The ceiling a debt record on this dimension is held against."""
    if not lim:
        return {}
    if dim == "aggregate_axes":
        return lim.get("ceiling") or {}
    blk = _per_part_block(lim) or {}
    return blk.get("ceiling") or {}


def _debt_row(p: str, d: dict, dim: str, live_state: str, live: dict, lim: dict,
              fail) -> dict:
    """One report row, plus the stale-headroom verdict its dimension supports."""
    ceiling = _debt_ceiling(lim, dim)
    if dim == "aggregate_axes":
        # UNCHANGED from .5a: the unit is the limit block's own measured quantum, which is
        # what those five landed records were validated against.
        base, actual = d["baseline"]["bytes"], live["bytes"]
        quantum = lim["transaction_quantum"]["bytes"]
        ceil_bytes = ceiling.get("bytes")
    elif dim == "per_part":
        # The unit is the record's DECLARED owned allowance, because no per-part quantum
        # exists to read: --update-profile walks `git log --raw`, which sizes a FILE, and
        # a part of ROADMAP.md or DEVELOPMENT_NOTES.md is a `##` section inside one.
        base, actual = d["baseline"]["worst_bytes"], live["worst_bytes"]
        quantum = d["allowance_bytes"]
        ceil_bytes = ceiling.get("bytes")
    else:
        # No bytes and no ceiling on this dimension: the measured axis is DEPTH, and the
        # quantum is zero because there is no ordinary transaction that deepens an index
        # by a fraction of a step. Any improvement at all is therefore stale headroom.
        base, actual, quantum, ceil_bytes = (d["baseline"]["index_depth"],
                                             live["index_depth"], 0, None)
    if actual + quantum < base:
        fail(f"{p} measures {actual} against a pinned baseline of {base} on the {dim} "
             f"dimension — more than one transaction quantum ({quantum}) of stale "
             "headroom; lower the baseline so the ceiling can ratchet down")
    if dim == "navigation":
        verdict = "n/a"
    elif dim == "per_part" and (_per_part_block(lim) or {}).get("debt_sized_ceiling"):
        # THE CLAUSE IS SATISFIED BY CONSTRUCTION HERE, AND SAYING SO IS THE POINT.
        # .4b2b/.4b2c derived a debt-sized per-part ceiling as roundup(worst + quantum),
        # so "baseline + one quantum fits below the ceiling" re-asserts the arithmetic
        # that built the ceiling and can never fail. Printing `fits` would manufacture a
        # passed test out of a tautology -- TOOLBOX.md §8's "it prints a 0 and tells you
        # the 0 is worthless", in the clause the doctrine states rather than the census.
        verdict = "by-constr"
    else:
        verdict = ("fits" if base + d["allowance_bytes"] <= (ceil_bytes or 0) else "OVER")
    return {
        "path": p, "dimension": dim, "state_at_pin": d["state_at_pin"],
        "live_state": live_state, "baseline": base, "actual": actual,
        "drift": actual - base, "ceiling": ceil_bytes,
        "allowance_bytes": d.get("allowance_bytes"),
        "allowance_verdict": verdict,
        "remediation_owner": d["remediation_owner"],
    }


# ---------------------------------------------------------------------------------
# AUTHORITY-GOVERNED LIMITS (leaf .4b2a)
# ---------------------------------------------------------------------------------
# maintained_reference is the ONE class the doctrine forbids a fixed aggregate cap on:
# "A fixed aggregate target there is dishonest because legitimate scope changes with the
# product." What it requires instead is "fixed per-part limits, a complete mandatory index
# with its own line/byte bounds, bounded direct navigation, and exact aggregate baseline
# plus signed per-change delta", enforced by "a revision-aware adapter [that rejects]
# stale, inexact, reused, or banked authority". So this mode mints almost no size numbers.
# What it holds is a DECLARATION SHAPE.
#
# ANVIL ALREADY HAS THE AUTHORITY ADAPTER AND IT IS NOT A REGISTRY FIELD. Every commit
# carries a work-unit id in its subject (.githooks/commit-msg); TASK-TREE-OWNERSHIP gates
# the owning docs/tasks/ file as co-staged; and git derives the exact signed byte delta per
# commit (update_profile(), above). The pair (authority, delta) is therefore DERIVABLE from
# the commit object, and a hand-kept authority ledger inside the registry would be 0033's
# shadow -- derivable, growth-coupled, silent -- and feedback_full_factorization's second
# mechanism for one job, at the same time. The adapter is revision-aware BY CONSTRUCTION
# rather than by a rule anyone has to follow: a subject is part of the commit it names, so
# an authority cannot be stale, inexact, reused or banked. It is bound to exactly one
# revision and one delta and cannot be detached from either.
#
# THE CLAIM IS MEASURED, NOT ASSERTED, because the leaf's acceptance said to measure it:
# the hook checks the subject's SHAPE, never that the id RESOLVES against docs/tasks/. Over
# the governed era the residue for THIS CLASS is zero -- and the same predicate fails 17
# times repo-wide, so the zero is a measurement rather than a tautology. THE HONEST LIMIT
# IS PRINTED BESIDE IT: resolution is measured here and gated nowhere. Nothing re-runs this
# at commit time until .7 registers the containment checker in the driver.
#
# NAVIGATION DEPTH IS ONE UNIT -- STEPS BELOW THE FRONT DOOR -- so a singleton's heading
# tree and a collection's summary file are comparable rather than two scales:
#   * singleton  -- the front door is the file's own top-level heading; a `##` section is
#                   one step down, a `###` subsection two.
#   * collection -- the front door is the declared front_door member; a top-level index
#                   entry is one step down, a nested entry two.
#
# THE DEPTH TARGET IS DERIVED FROM THE ONE INDEX THIS REPOSITORY ALREADY HOLDS COMPLETE,
# never fitted to what the surfaces measure. book/src/SUMMARY.md is the only complete
# mandatory index in the tree that two doctrines gate on every commit -- ENUMERATION-PARITY
# holds it against the chapter set, BOOK-LINK-TARGETS holds its links -- which makes it
# this class's reviewed instance in the strong sense .4b constraint (1) demands, and it
# nests to 2. FITTING WOULD HAVE GIVEN 3, because 3 is what the worst surface measures; the
# gap between 2 and 3 is precisely the debt .5b pins and .11 repairs, and enlarging the
# number so everything passes is the inversion .4b constraint (1) forbids.
#
# THE ANCHOR IS RE-MEASURED AND MUST STILL PRODUCE THE DECLARED NUMBER, and that is
# deliberately NOT the same as letting the target track the anchor. If SUMMARY.md ever
# nests deeper, this FAILS and a human re-reviews; it never silently follows the anchor
# upward. A target that re-derived itself from a live surface is .4b1's `provisional_input`
# failure -- a fitted input wearing a derivation -- and the ratchet running backwards.
MAINTAINED_REFERENCE = "maintained_reference"
COMMIT_MSG_HOOK = ".githooks/commit-msg"
# Read from the hook that ENFORCES it, never copied -- the discipline _cap_value() applies
# to the two enforced cap constants. One translation is applied and it is stated rather
# than performed silently: POSIX `[[:space:]]` has no Python spelling, so it becomes `\s`.
HOOK_UNIT_ID_RE = re.compile(r"^\s*unit_id='([^']+)'", re.M)
HEADING_RE = re.compile(r"^(#{1,6})\s+\S")
# AN INDEX ENTRY IS A LINE A READER CAN FOLLOW TO ONE INDEXED THING, and it has three
# carriers rather than one. The bullet form is mdBook's; the prefix form is its unbulleted
# `[Introduction](…)` top-level entry; the ROW form is a table-shaped index, which
# `.16b2` added because this repository's two complete collection indexes are tables.
# Measured before adding it: the bullet-only reader scored docs/TASK_TREE_INDEX.md at
# **1 entry** for 88 members and docs/TASK_TREE.md at 4 for 18 -- and the declaration
# check would have PASSED on either, because it compares a declared number against the
# same broken measurement. A vacuous pass is the §9 failure this repository refuses.
# The prefix form is anchored to END OF LINE deliberately: a prose paragraph that merely
# BEGINS with a link is not an entry, and the un-anchored form counted one such line in
# docs/TASK_TREE_INDEX.md's own header prose. Anchoring changes nothing for the anchor
# index (book/src/SUMMARY.md stays 29 entries nesting to 2) because its prefix entry is a
# whole line -- proved by re-running --authority across the change, not assumed.
INDEX_ENTRY_RE = re.compile(r"^([ \t]*)([-*])[ \t]+\[[^\]]*\]\(")
INDEX_PREFIX_RE = re.compile(r"^\[[^\]]*\]\([^)]*\)[ \t]*$")
INDEX_ROW_RE = re.compile(r"^[ \t]*\|.*\[[^\]]*\]\(")
INDENT_PER_LEVEL = 2

ENTRY_HOPS_TARGET = 1
INDEX_DEPTH_TARGET = 2
INDEX_DEPTH_ANCHOR = "book/src/SUMMARY.md"
# Tallies this mode DERIVES from git. Declaring one is a breach, not a redundancy (.20):
# they are derivable, growth-coupled and silent when they fall behind, so a stored copy is
# 0033's shadow — and unlike a size it can never be written correctly even once, because the
# commit that writes it is one of the commits it counts.
DERIVED_AUTHORITY_FIELDS = frozenset(
    {"governed_commits", "authorized_commits", "unresolved_authority"}
)


def _hook_subject_pattern() -> tuple[re.Pattern, str]:
    """The commit-subject work-unit-id pattern, read from the hook that enforces it."""
    with open(os.path.join(ROOT, COMMIT_MSG_HOOK), encoding="utf-8") as fh:
        m = HOOK_UNIT_ID_RE.search(fh.read())
    if not m:
        raise SystemExit(
            f"live-doc-authority: FLOOR: no unit_id pattern found in {COMMIT_MSG_HOOK} — "
            "the hook extractor is broken, not the repository"
        )
    ere = m.group(1)
    return re.compile(ere.replace("[[:space:]]", r"\s")), ere


def _hook_era() -> str:
    """The commit that INSTALLED the subject gate — the era boundary, derived not typed.

    Before it, a subject carrying no work-unit id is compliant with the contract of its
    day, so pooling those commits into the residue would report a 50 % failure rate for a
    rule that did not exist yet. The boundary is read out of git rather than pinned as a
    constant so it cannot go stale against a re-installed hook.
    """
    out = sh("git", "log", "--diff-filter=A", "--format=%H", "--", COMMIT_MSG_HOOK).split()
    if not out:
        raise SystemExit(
            f"live-doc-authority: FLOOR: git records no commit adding {COMMIT_MSG_HOOK} — "
            "the era derivation is broken, not the repository"
        )
    return out[-1]  # git log is newest-first; the oldest add is the install


def authority_residue(paths: list[str], ids: set[str]) -> dict:
    """Per surface: governed-era commits, and how many name a RESOLVABLE work-unit id."""
    pattern, _ = _hook_subject_pattern()
    era = _hook_era()
    governed = set(sh("git", "rev-list", f"{era}..HEAD").split()) | {era}
    out: dict[str, dict] = {}
    for path in paths:
        touched, shaped, resolved, unresolved = 0, 0, 0, []
        for line in sh("git", "log", "--format=%H%x1f%s", RENAME_SAFE,
                       "HEAD", "--", path).splitlines():
            if not line.strip():
                continue
            h, subject = line.split("\x1f", 1)
            if h not in governed:
                continue
            touched += 1
            m = pattern.match(subject)
            if not m:
                unresolved.append((h, "<no work-unit id in the subject>"))
                continue
            shaped += 1
            token = m.group(0).rstrip().rstrip("—:-").strip()
            if token in ids:
                resolved += 1
            else:
                # The FULL hash, because `.16b2` pins the historical residue by exact
                # membership and a 8-char prefix is not an identity.
                unresolved.append((h, token))
        out[path] = {"governed_commits": touched, "shaped": shaped,
                     "resolved": resolved, "unresolved": unresolved}
    return out


def era_unresolvable(ids: set[str]) -> dict[str, str]:
    """Every governed-era commit whose subject names no id resolving in `ids`.

    THE ERA-WIDE COMPLEMENT OF authority_residue(), and it exists because `.16b2` found
    that the residue is a property of the ERA rather than of a surface. Reclassifying
    docs/tasks/ into maintained_reference put the collection under the class's one
    repository-compliance leg for the first time and it came back RED with 13 events --
    none of them caused by that leaf, all of them pre-existing, and all inside the class
    block's own already-recorded "the same predicate fails 17 times elsewhere".

    Three root causes, measured rather than guessed, and every named tree EXISTS:
      * `<TREE>.0` (14 commits, 7 trees) -- .githooks/commit-msg requires at least one
        dot-segment, docs/TASK_TREE.md's ID Rules admit only POSITIVE integers as child
        segments, and a tree-REGISTRATION commit has no leaf yet. The only subject that
        satisfies the hook is therefore one the id domain can never contain.
      * `RESUME-POINTER-CONTRACT.0/.1` (3 commits) -- a finding-and-closure tree that
        declares no `- ID:` node at all, so nothing in it can resolve.
      * `MEMORY.md — …` (1 commit) -- the hook's SHAPE pattern accepts any `NAME.ext`,
        so a filename passed as a work-unit id.

    The forward repair is owned by WORK-UNIT-ID-DOMAIN-GAP; this function is what lets the
    historical set be pinned EXACTLY instead of the leg being softened.
    """
    pattern, _ = _hook_subject_pattern()
    era = _hook_era()
    # THE SAME GOVERNED SET authority_residue() builds, built the same way rather than an
    # equivalent-looking range: these two must not be able to disagree about which commits
    # the era contains, or a pinned member could be outside the set that produced it.
    governed = set(sh("git", "rev-list", f"{era}..HEAD").split()) | {era}
    out: dict[str, str] = {}
    for line in sh("git", "log", "--format=%H%x1f%s", "HEAD").splitlines():
        if not line.strip():
            continue
        h, subject = line.split("\x1f", 1)
        if h not in governed:
            continue
        m = pattern.match(subject)
        if not m:
            out[h] = "<no work-unit id in the subject>"
            continue
        token = m.group(0).rstrip().rstrip("—:-").strip()
        if token not in ids:
            out[h] = token
    return out


# A QUERY CONTRACT NAMES NO MEMBER BY DESIGN, so a member is exactly ONE step below the
# door: the reader applies the rule and is at the member, with no intermediate list to
# descend. That is a property of the KIND rather than of any document -- and it is the class
# MINIMUM, so it can never be a way to come in under a depth target an enumerating door
# would miss.
QUERY_CONTRACT_DEPTH = 1


def _paged_index_shape(path: str, index: str, hop: int,
                       generator: str | None) -> dict | None:
    """`{entries, depth}` for an index that pages, or `None` when it does not page.

    THE UNIT IS THE MEMBER, WHICH IS THE WHOLE POINT. `-2.4b`'s acceptance names the trap in
    advance: the map is keyed by QUESTION, so counting its rows measures neither members nor
    anything the class bounds. Here `entries` is *how many members the door names across all
    its pages* and `depth` is *the most steps below the door any member takes to reach* —
    both in the reader's units, so the class targets mean what they say.

    MEMBERSHIP IS DERIVED FROM THE COLLECTION PATH, never from a second declaration: a link
    under `path` is a member. That also keeps the walk out of members, without which a member
    linked from another member would shorten its own measured depth.

    A PAGE IS A FILE THAT DECLARES ITSELF GENERATED *BY THIS GENERATOR*, and that predicate
    took two corrections, both in the flattering direction and both caught by requiring the
    change to be INERT on every existing surface.

    The first cut followed *any* tracked non-member link — but that is not "a page of this
    index", it is a CITATION. `docs/TASK_TREE_INDEX.md` cites `LIVE_DOCUMENT_SIZE_CONTAINMENT.md`
    and decision records; following them widened `docs/tasks/` to depth 3 / 94 entries and
    manufactured a debt out of a document's bibliography.

    The second cut asked whether the linked file *contains the generator path*. It does not
    discriminate either: a decision record naming `scripts/gen_task_index.py` in its
    `evidence:` front matter passed, and `docs/tasks/` moved again. **A MENTION IS NOT A
    DECLARATION** — `0071`'s rule arriving on a third axis. So the test is the generated
    artifact's own banner (`AUTO-GENERATED` / `GENERATED FILE`) **and** the generator path
    together, which is a thing only a generator writes about its own output.

    Returns `None` when no page beyond the index is reachable — i.e. the index does not page —
    so every flat front door keeps the existing model untouched.
    """
    if not generator:
        return None
    trackedset = set(documentation_paths())
    seen = {index}
    frontier = [(index, 0)]
    pages = 0
    members: dict[str, int] = {}
    while frontier:
        cur, d = frontier.pop()
        try:
            with open(os.path.join(ROOT, cur), encoding="utf-8") as fh:
                body = strip_fences(fh.read())
        except OSError:
            continue
        for m in re.finditer(r"\]\(([^)#]+)", body):
            tgt = os.path.normpath(os.path.join(os.path.dirname(cur), m.group(1)))
            if tgt not in trackedset or tgt == index:
                continue
            if tgt.startswith(path):
                if tgt not in members or d + 1 < members[tgt]:
                    members[tgt] = d + 1
            elif tgt not in seen:
                seen.add(tgt)
                try:
                    with open(os.path.join(ROOT, tgt), encoding="utf-8") as fh:
                        head = fh.read(2048)
                except OSError:
                    continue
                if generator in head and ("AUTO-GENERATED" in head
                                          or "GENERATED FILE" in head):
                    pages += 1
                    frontier.append((tgt, d + 1))
    if not pages or not members:
        return None
    # `paged` SAYS THE INDEX HAS PAGES; `distributes_members` SAYS THE PAGING MOVED A MEMBER,
    # AND ONLY THE SECOND IS WHAT `0079`'s DEPTH-TARGET ELIGIBILITY MEANS. Measured at
    # `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b1` on two constructed cases: an index that
    # names every member in its ROOT and pages only a LOOKUP set returns `paged: True` at member
    # depth 1, exactly as `docs/knowledge/` — whose pages carry the members themselves — returns
    # `paged: True` at depth 2. The flag could not tell them apart, and `0079` read it as
    # *"the fixed target is unreachable"*, which is true of the second shape and false of the
    # first. Both bits come from THIS walk over THIS data, so they are one derivation reporting
    # two facts rather than two mechanisms with a step to keep.
    #
    # THE ALTERNATIVE WAS MEASURED AND REJECTED: returning `None` here (so the flat model
    # applies) reads `entries` 93 and `depth` 2 for a sharded task index — the declared values —
    # but only because the flat branch counts `INDEX_ENTRY_RE` lines and a shard entry rendered
    # `- **label** → [link](…)` is not one. Render it `- [label](…)` and the same branch reads
    # 147. That is a pass on an accident of the render, which is the vacuity class `0037`
    # measured; the paged branch counts MEMBERS and is render-independent.
    return {"index": index, "depth": hop + max(members.values()),
            "entries": len(members), "paged": True,
            "distributes_members": max(members.values()) > 1}


def index_shape(path: str, front_door: str | None,
                complete_index: str | None = None,
                completeness_kind: str | None = None,
                generator: str | None = None) -> dict:
    """Steps below the front door, and the size of the COMPLETE mandatory index.

    Fence-masked, for the reason strip_fences() already gives: a heading or a link inside
    a fenced block is an EXAMPLE, not structure, and counting one would cry wolf.

    THE INDEX MEASURED IS THE COMPLETE ONE, WHICH IS NOT ALWAYS THE FRONT DOOR (`.16b2`).
    The doctrine bounds "a bounded complete mandatory index and navigation depth", and
    where a collection's front door DELEGATES completeness to a generated index one step
    away, measuring the door counts the wrong set and understates the reader's descent by
    exactly that step. So the entries come from the complete index and the hop into it is
    added to the depth -- which keeps ONE scale across both shapes: book/src/SUMMARY.md is
    itself complete (0 + 2 = 2) and docs/tasks/ delegates to a flat table (1 + 1 = 2).
    """
    target = complete_index or front_door or path
    hop = 1 if (front_door and complete_index and complete_index != front_door) else 0
    with open(os.path.join(ROOT, target), encoding="utf-8") as fh:
        text = strip_fences(fh.read())

    # THE THIRD FRONT-DOOR SHAPE (`-2.4c`). The doctrine admits three completeness proofs
    # and the entry-counting branch below can only read two of them: a `query_contract`
    # door states an EXPANSION RULE and names no member, deliberately -- `docs/evidence/`
    # adopted one at `.16b1` precisely because a row per bank would be a second copy of a
    # set the filesystem already enumerates. So the floor below was CORRECT to fire on it,
    # and the repair is not to loosen the floor: it is to stop asking for a count that the
    # contract does not produce. `entries` is None here, which `authority_report()` renders
    # as `inapplicable` and requires the record to declare -- never silence, and never a
    # number, which would be the enumeration this contract exists to avoid.
    if front_door and completeness_kind == "query_contract":
        return {"index": target, "depth": hop + QUERY_CONTRACT_DEPTH, "entries": None,
                "paged": False, "distributes_members": False}

    # THE FOURTH SHAPE: AN INDEX THAT PAGES. The branch below models nesting as INDENTATION
    # inside one file, which is what a hand-written table of contents does. A generated index
    # may instead express its nesting as SEPARATE FILES — a trie of shards, each linking to
    # the next — and against that shape the indent model is not merely imprecise, it is
    # confidently wrong in both fields at once: every entry sits at column 0, so it reports
    # `depth 1` while the reader descends 2 or 3; and the entries it counts are trie NODES
    # where the class wants MEMBERS. Both errors flatter, and both would pass a target the
    # surface does not meet — the classification-ahead-of-measurement `DOCTRINE_ENFORCEMENT.md`
    # §6.1 disqualifies.
    #
    # SCOPED SO IT IS INERT WHERE IT DOES NOT APPLY: it engages only when the walk finds a
    # page beyond the index itself. `docs/decisions/INDEX.md` links only to records, so it
    # pages nowhere and keeps the flat model; so do `book/src/SUMMARY.md` and
    # `docs/TASK_TREE_INDEX.md`. Measured: not one other surface's HOPS/DEPTH/ENTRIES moves.
    if front_door and completeness_kind == "generated_index":
        paged = _paged_index_shape(path, target, hop, generator)
        if paged is not None:
            return paged

    if front_door:
        # A collection's index: every entry line is one entry, and its nesting is the
        # reader's descent. A prefix entry carrying no bullet (mdBook's
        # `[Introduction](…)`) and a table row are both top-level entries, hence level 1.
        levels = []
        for ln in text.split("\n"):
            m = INDEX_ENTRY_RE.match(ln)
            if m:
                levels.append(1 + len(m.group(1)) // INDENT_PER_LEVEL)
            elif INDEX_PREFIX_RE.match(ln) or INDEX_ROW_RE.match(ln):
                levels.append(1)
        if not levels:
            raise SystemExit(
                f"live-doc-authority: FLOOR: 0 index entries extracted from {target} — "
                "the index extractor is broken, not the repository"
            )
        # A top-level entry is already ONE step below the front door, so the level IS the
        # depth here -- unlike the heading branch, where the front door is itself a heading
        # and must be subtracted off. Same unit, two carriers.
        return {"index": target, "depth": hop + max(levels), "entries": len(levels),
                "paged": False, "distributes_members": False}

    heads = [len(m.group(1)) for m in
             (HEADING_RE.match(ln) for ln in text.split("\n")) if m]
    if not heads:
        # Silent rather than fatal, and only here: a surface may legitimately carry no
        # heading at all (a one-section template), which is depth 0 and an EMPTY index.
        # The collection floor above cannot take that reading, because a front door with
        # no entries means the extractor missed, not that the collection is empty.
        return {"index": target, "depth": 0, "entries": 0, "paged": False,
                "distributes_members": False}
    top = min(heads)
    return {"index": target, "depth": max(heads) - top,
            "entries": sum(1 for h in heads if h == top + 1), "paged": False,
            "distributes_members": False}


# THE ADMISSIBLE `per_part.status` VALUES -- a CLOSED set, and a swept PARAMETER of the
# predicate below so a control can prove any one of them load-bearing without editing a
# file (rung R1, `0047`; the shape `departure_breach` already uses for the navigation
# verdict). `inapplicable` is the FOURTH and arrived at
# `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3a`, executing decision `0093`'s verdict for
# `knowledge-map/templates/FACT_TEMPLATE.md`: a surface that declares no `##` section has no
# part for a per-part limit to bound, so the honest record is the VERDICT rather than a
# number. It is admitted on this registry's own established terms and mints no new rule --
# `class_limits` already carries `fixed_aggregate_reason`, `per_part_milestones_reason` and
# `growth_limits_reason`, and `.4b2a`'s rule for a fixed aggregate target is the precedent:
# an inapplicable limit is a STATEMENT with an authority and a reason, never an omission.
PER_PART_STATUSES = ("declared", "derived", "pending", "inapplicable")


def per_part_status_breaches(path: str, pp: dict, lim: dict, owner_ids, task_files: int,
                             admitted=None) -> list[str]:
    """Why this record's `per_part` declaration is not admissible, or `[]`.

    Lifted out of `authority_report` at `-4.3b3a` for the reason `departure_breach` was
    written that way: a predicate wired inline into a 380-line report can only be exercised
    by constructing a whole registry and re-running the mode, and a control that has to
    build its own input is blind to a defect in the code that would have produced it.
    Taking the admitted set as an ARGUMENT is what makes the fourth status falsifiable at
    rung R1 -- sweep it back to the pre-`-4.3b3a` triple and a compliant `inapplicable`
    record must go from silent to breaching, with no file edited and no substitution to
    mis-apply.

    THE FOUR SHAPES, and what each owes:

    * `declared` -- limits reused from doctrines already gating the parts, NAMED, because
      this class reuses gates and never re-implements them (`book/src/`).
    * `derived` -- an arithmetic block `--partitions` owns. Nothing is re-derived here:
      what is asserted is that the record is IN that selection (a `part_selector`) and that
      the block is not empty (a `health_target.bytes`). Re-checking the arithmetic would be
      the second mechanism `feedback_full_factorization` forbids.
    * `pending` -- the partition does not exist yet, so the limit defers to a leaf that
      RESOLVES against `docs/tasks/`, never to a string.
    * `inapplicable` -- the surface has no part for a limit to bound. It owes an
      `authority` and a `reason`, and it owes the ABSENCE of the arithmetic: a record
      claiming no part while carrying a part selector or a health target asserts both
      halves of a contradiction, and a bare status is the one thing a verdict cannot be.
    """
    admitted = PER_PART_STATUSES if admitted is None else tuple(admitted)
    status = pp.get("status")
    out: list[str] = []
    if status not in admitted:
        return [f"{path} declares per_part.status {status!r}; expected "
                + ", ".join(repr(s) for s in admitted)]
    if status == "declared":
        if not (pp.get("reuses_doctrines") or []):
            out.append(f"{path} declares per-part limits but names no reused doctrine -- "
                       "this class reuses gates, never re-implements them")
    elif status == "derived":
        if not lim.get("part_selector"):
            out.append(f"{path} declares per-part limits DERIVED but carries no "
                       "part_selector -- the selector is what puts a record in "
                       "--partitions' scope, so without it nothing re-derives the numbers")
        if not (pp.get("health_target") or {}).get("bytes"):
            out.append(f"{path} declares per-part limits DERIVED and no "
                       "per_part.health_target.bytes -- 'derived' names an arithmetic "
                       "block; an empty one is 'pending' with the owner left out")
    elif status == "pending":
        if pp.get("owner") not in owner_ids:
            out.append(f"{path} defers per-part limits to owner {pp.get('owner')!r}, which "
                       f"resolves against no node in {task_files} task file(s)")
    elif status == "inapplicable":
        for field in ("authority", "reason"):
            if not str(pp.get(field) or "").strip():
                out.append(f"{path} declares per-part limits INAPPLICABLE and names no "
                           f"{field} -- on this registry's own terms an inapplicable limit "
                           "is a statement with an authority and a reason (.4b2a), never "
                           "an omission wearing a status")
        if lim.get("part_selector") or (pp.get("health_target") or {}).get("bytes"):
            out.append(f"{path} declares per-part limits INAPPLICABLE while carrying a "
                       "part_selector or a health_target -- the verdict says the surface "
                       "has no part to bound and the arithmetic says it has; a record may "
                       "not assert both halves of that contradiction")
    return out


def authority_report(surfaces: dict, nav: list, as_json: bool) -> int:
    """Re-derive every number the maintained_reference class declares (leaf .4b2a)."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    records = [r for r in reg.get("surfaces", []) if r["lifecycle"] == MAINTAINED_REFERENCE]
    if not records:
        print("live-doc-authority: FLOOR: 0 maintained_reference records — the registry "
              "read is broken, not the repository", file=sys.stderr)
        return 1

    ids, task_files = task_leaf_ids()
    _, ere = _hook_subject_pattern()
    residue = authority_residue([r["path"] for r in records], ids)
    hops = reach_hops(surfaces, nav)

    # THE ANCHOR MUST STILL PRODUCE THE DECLARED TARGET. Never "the target is whatever the
    # anchor measures": a moved anchor FAILS here so a human re-reviews the number.
    anchor = index_shape("book/src/", INDEX_DEPTH_ANCHOR)
    bad = 0
    if anchor["depth"] != INDEX_DEPTH_TARGET:
        print(f"live-doc-authority: FAIL: the depth target {INDEX_DEPTH_TARGET} was derived "
              f"from {INDEX_DEPTH_ANCHOR}, which now nests to {anchor['depth']} — re-review "
              "the target against the anchor; do NOT edit the number to match",
              file=sys.stderr)
        bad = 1

    # THE CLASS POLICY IS DECLARED ONCE, NOT FOURTEEN TIMES. The reason a fixed aggregate
    # target is inapplicable is a property of the CLASS, so 14 per-record copies of it
    # would be the 0033 shadow inside the very file that exists to stop shadows -- and
    # feedback_full_factorization's second mechanism. Each record declares the VERDICT
    # ("inapplicable"); the class block carries the reason and the two targets, and the
    # targets must agree with the derivation above or the data and the script have forked.
    policy = reg.get("class_limits", {}).get(MAINTAINED_REFERENCE, {})
    if not policy.get("fixed_aggregate_reason"):
        print(f"live-doc-authority: FAIL: class_limits.{MAINTAINED_REFERENCE} declares no "
              "fixed_aggregate_reason — 'explicitly inapplicable rather than silently "
              "unlimited' is a statement, not an omission", file=sys.stderr)
        bad = 1
    # THE SCOPE OF THE DEPTH TARGET IS CLASS POLICY, so it is declared ONCE beside the
    # derivation rather than in each record that takes the route (`-2.37`). Held the same
    # way `fixed_aggregate_reason` is, and for the doctrine's same sentence: a target that
    # does not apply to every shape in its class must say so, not go quiet on one of them.
    if not policy.get("index_depth_target_scope"):
        print(f"live-doc-authority: FAIL: class_limits.{MAINTAINED_REFERENCE} declares no "
              "index_depth_target_scope — the target is derived from a FLAT anchor and a "
              "recursive index takes no fixed target (decision 0079), so which shapes it "
              "binds is a statement, not an omission", file=sys.stderr)
        bad = 1
    for field, exp in (("entry_hops_target", ENTRY_HOPS_TARGET),
                       ("index_depth_target", INDEX_DEPTH_TARGET),
                       ("index_depth_anchor", INDEX_DEPTH_ANCHOR)):
        if policy.get(field) != exp:
            print(f"live-doc-authority: FAIL: class_limits.{MAINTAINED_REFERENCE}.{field} "
                  f"is {policy.get(field)!r}, this derivation gives {exp!r}", file=sys.stderr)
            bad = 1

    # THE HISTORICAL RESIDUE IS PINNED EXACTLY, NEVER FORGIVEN BY SHAPE (`.16b2`).
    # EVIDENCE-CITATIONS §1 already settled how this repository holds a historical fact
    # that cannot be repaired in place: pin it by entry count AND membership digest,
    # "because it is a historical fact -- so it cannot grow; unpinned it would be the
    # escape hatch that makes the doctrine decorative". Same treatment, same reasons.
    # The set is held EQUAL to what git derives, so a new unresolvable id fails here on
    # the commit that mints it, and a residue that has been REPAIRED fails too -- loudly,
    # asking for a re-pin, rather than leaving a forgiveness standing for nothing.
    gf = policy.get("authority_grandfathered") or {}
    grandfathered = gf.get("commits") or {}
    derived_residue = era_unresolvable(ids)
    if not gf:
        print(f"live-doc-authority: FAIL: class_limits.{MAINTAINED_REFERENCE} declares no "
              "authority_grandfathered block — the governed era's unresolvable work-unit "
              "ids are a measured fact; silence about them is not zero of them",
              file=sys.stderr)
        bad = 1
    else:
        if gf.get("owner") not in ids:
            print(f"live-doc-authority: FAIL: the grandfathered residue names owner "
                  f"{gf.get('owner')!r}, which resolves against no node in {task_files} "
                  "task file(s) — a standing exemption with no owner is an exemption "
                  "nobody will ever close", file=sys.stderr)
            bad = 1
        if not gf.get("reason"):
            print("live-doc-authority: FAIL: the grandfathered residue states no reason — "
                  "an unexplained exemption is the escape hatch this pin exists to close",
                  file=sys.stderr)
            bad = 1
        if gf.get("count") != len(grandfathered):
            print(f"live-doc-authority: FAIL: the grandfathered residue declares count "
                  f"{gf.get('count')!r} over {len(grandfathered)} member(s)",
                  file=sys.stderr)
            bad = 1
        digest = hashlib.sha256(
            "".join(f"{h}\n" for h in sorted(grandfathered)).encode()).hexdigest()
        if digest != gf.get("membership_sha256"):
            print(f"live-doc-authority: FAIL: the grandfathered residue's membership "
                  f"digest is {digest}, the record pins {gf.get('membership_sha256')!r} — "
                  "the set was edited without re-pinning it", file=sys.stderr)
            bad = 1
        for h in sorted(set(grandfathered) - set(derived_residue)):
            print(f"live-doc-authority: FAIL: {h[:8]} is grandfathered and its work-unit "
                  "id RESOLVES — a phantom exemption, and the ratchet only runs down: "
                  "remove it and re-pin the digest", file=sys.stderr)
            bad = 1
        for h in sorted(set(derived_residue) - set(grandfathered)):
            print(f"live-doc-authority: FAIL: {h[:8]} ({derived_residue[h]!r}) names a "
                  "work-unit id that resolves against nothing and is NOT in the pinned "
                  "historical set — this class is bounded by exact per-change authority, "
                  "and a new unresolvable id is that bound failing", file=sys.stderr)
            bad = 1

    rows = []
    for rec in sorted(records, key=lambda r: r["path"]):
        p, lim = rec["path"], rec.get("limits")
        if not lim:
            print(f"live-doc-authority: FAIL: maintained_reference {p} carries no limits "
                  "block — a record with no limit is UNMEASURED, never compliant",
                  file=sys.stderr)
            bad = 1
            continue
        if lim.get("kind") != "authority_governed":
            print(f"live-doc-authority: FAIL: {p} declares limits.kind "
                  f"{lim.get('kind')!r}; maintained_reference takes authority_governed — "
                  "the class the doctrine forbids a fixed aggregate cap on", file=sys.stderr)
            bad = 1
            continue

        # (4) A FIXED AGGREGATE TARGET MUST BE DECLARED INAPPLICABLE, WITH A REASON. The
        # doctrine's words: "fixed aggregate targets are explicitly inapplicable rather
        # than silently unlimited", so silence here is a breach and so is a number.
        agg = lim.get("fixed_aggregate_target")
        if agg != "inapplicable":
            print(f"live-doc-authority: FAIL: {p} declares fixed_aggregate_target {agg!r} — "
                  "this class takes 'inapplicable' (the reason is the class block's), "
                  "never a number and never silence", file=sys.stderr)
            bad = 1

        nav_dec = lim.get("navigation", {})
        # ONE navigation predicate, shared with --debt since .5b: the report that names a
        # surface debt and the record that pins that debt must not be able to disagree.
        nav_label, nav_meas, _nav_past = navigation_state(p, rec, hops)
        measured_hops = nav_meas["entry_hops"]
        for field, got, exp in (
            ("entry_hops", nav_dec.get("entry_hops"), measured_hops),
            # THE INDEX ITSELF IS NOW HELD, not just its two numbers (`.16b2`). It was a
            # documentation field no leg read, so a record could name one document and be
            # measured against another -- and the numbers would still reconcile, because
            # both sides came from the measured document. The declaration must name the
            # file the depth and entry count were taken from.
            ("index", nav_dec.get("index"), nav_meas["index"]),
            ("index_depth", nav_dec.get("index_depth"), nav_meas["index_depth"]),
            ("index_entries", nav_dec.get("index_entries"), nav_meas["index_entries"]),
            # THE ROUTE OUT OF THE FIXED DEPTH TARGET IS DRIFT-CHECKED LIKE EVERY OTHER
            # FIGURE, which is what stops a record adopting it (`-2.37`). Both sides come
            # from the measurement: a flat index declaring `inapplicable` fails, and a
            # recursive one declaring the number fails too.
            ("fixed_index_depth_target", nav_dec.get("fixed_index_depth_target"),
             nav_meas["fixed_index_depth_target"]),
        ):
            if got != exp:
                print(f"live-doc-authority: FAIL: {p} declares {field} {got!r}, "
                      f"the tree measures {exp!r}", file=sys.stderr)
                bad = 1

        # AN INAPPLICABLE MEMBER COUNT MUST NAME WHAT BOUNDS THE INDEX INSTEAD (`-2.4c`).
        # The comparison above already stops a record having it both ways -- a query-contract
        # door with a declared number fails, and an enumerating door declaring
        # `inapplicable` fails too, because both sides come from the measurement. What it
        # cannot catch is the record that declares the right word and then says nothing
        # about the bound, which is the doctrine's "explicitly inapplicable rather than
        # silently unlimited" failing one level down from where `file_count` meets it.
        if nav_dec.get("index_entries") == "inapplicable":
            if not nav_dec.get("index_entries_replaced_by"):
                print(f"live-doc-authority: FAIL: {p} declares index_entries "
                      "'inapplicable' and names nothing in its place — the class bounds a "
                      "COMPLETE MANDATORY INDEX, so a door that enumerates no member owes "
                      "the rule and the door's own limits that bound it instead",
                      file=sys.stderr)
                bad = 1
            if not nav_dec.get("index_entries_authority"):
                print(f"live-doc-authority: FAIL: {p} declares index_entries "
                      "'inapplicable' with no authority — an absent bound is a decision "
                      "with an owner, never a shape a record can adopt for itself",
                      file=sys.stderr)
                bad = 1

        # AN INAPPLICABLE DEPTH TARGET OWES THE SAME TWO THINGS (`-2.37`, decision `0079`),
        # and the obligation runs BOTH WAYS so the route cannot leak. A recursive index
        # names what governs its depth instead; a flat one may not carry the fields at all,
        # because a replacement named where the target still applies reads as a waiver the
        # record does not have -- and that half is what a control can fire on.
        depth_inapplicable = nav_dec.get("fixed_index_depth_target") == "inapplicable"
        for field, need in (("index_depth_governed_by", "names nothing in its place — the "
                             "class bounds NAVIGATION DEPTH, so an index that takes no "
                             "fixed target owes the rule that bounds it instead"),
                            ("index_depth_authority", "has no authority — an inapplicable "
                             "target is a decision with an owner, never a shape a record "
                             "can adopt for itself")):
            if depth_inapplicable and not nav_dec.get(field):
                print(f"live-doc-authority: FAIL: {p} declares fixed_index_depth_target "
                      f"'inapplicable' and {need}", file=sys.stderr)
                bad = 1
            elif not depth_inapplicable and nav_dec.get(field):
                print(f"live-doc-authority: FAIL: {p} carries {field} while the tree "
                      f"measures its index as FLAT, so the fixed depth target "
                      f"{INDEX_DEPTH_TARGET} applies — a replacement may not be named "
                      "where nothing was replaced", file=sys.stderr)
                bad = 1

        # (2)/(3)/(4) PER-PART LIMITS, delegated to `per_part_status_breaches` since
        # `-4.3b3a` so the predicate is reachable at rung R1 with its admitted set as a
        # swept parameter. The four shapes and what each owes are that function's
        # docstring; nothing was re-worded on the way out, and the fourth --
        # `inapplicable`, decision `0093`'s verdict for a surface with no `##` at all --
        # is the only addition.
        pp = lim.get("per_part", {})
        for note in per_part_status_breaches(p, pp, lim, ids, task_files):
            print(f"live-doc-authority: FAIL: {note}", file=sys.stderr)
            bad = 1

        # (1) THE AUTHORITY RESIDUE IS MEASURED AND REPORTED — NEVER DECLARED (leaf .20).
        # .4b2a stored governed_commits / authorized_commits / unresolved_authority in the
        # registry and compared them here. That comparison went red in the very commit that
        # recorded it green, and no achievable number fixes it: a commit TALLY is a property
        # of HISTORY, and the commit writing the tally is one of the commits it counts, so
        # the fixpoint that converges for a size (TOOLBOX.md §10) cannot converge for a
        # count. It is decision 0051's ruling on a hand-copied hash in a second instrument,
        # and 0033's shadow test passes on all three counts — derivable, growth-coupled,
        # silent. The irony was the evidence: the same record argues that a hand-kept
        # authority ledger "would be derivable, growth-coupled and silent" and then kept
        # three. Repaired by DELETION (0033's R1), so a declared field FAILS CLOSED.
        auth, r = lim.get("aggregate_change_authority", {}), residue[p]
        stored = sorted(set(auth) & DERIVED_AUTHORITY_FIELDS)
        for field in stored:
            print(f"live-doc-authority: FAIL: {p} declares {field}, a tally this mode "
                  "DERIVES from git. The commit that writes such a number is one of the "
                  "commits it counts, so it is stale on arrival (0051) — delete it and let "
                  "the report carry what git measures", file=sys.stderr)
            bad = 1

        # THE CLAIM IS NOT WEAKENED BY THE DELETION, WHICH IS THIS LEAF'S EXPLICIT LIMIT.
        # The stored `unresolved_authority: 0` was gating a REAL property by accident: a
        # future commit whose work-unit id did not resolve moved the measurement away from
        # the declaration and fired. Deleting the field without this leg would have removed
        # that. So the property is asserted DIRECTLY, on the doctrine's own words — "a
        # revision-aware adapter must reject stale, inexact, reused, or banked authority" —
        # which needs no stored number to compare against and cannot go stale.
        # A PINNED MEMBER IS REPORTED, NOT FORGIVEN SILENTLY. It moves out of `unresolved`
        # and into its own column, so the surface's live residue stays the number that
        # fails and the historical one stays visible on every run.
        live = [(sha, subj) for sha, subj in r["unresolved"] if sha not in grandfathered]
        pinned = len(r["unresolved"]) - len(live)
        for sha, subject in live:
            print(f"live-doc-authority: FAIL: {p} was changed by {sha[:8]} whose subject "
                  f"({subject!r}) names no work-unit id resolving against docs/tasks/ — "
                  "this class is bounded by exact per-change authority and nothing else, "
                  "so an unresolvable one is the bound itself failing", file=sys.stderr)
            bad = 1

        rows.append({
            "path": p, "entry_hops": measured_hops,
            "index_depth": nav_meas["index_depth"],
            "index_entries": nav_meas["index_entries"], "state": nav_label,
            "fixed_index_depth_target": nav_meas["fixed_index_depth_target"],
            "governed_commits": r["governed_commits"], "authorized": r["resolved"],
            "unresolved": [list(u) for u in live], "grandfathered": pinned,
            "per_part": pp.get("status"),
        })

    if as_json:
        json.dump({"anchor": anchor, "target_entry_hops": ENTRY_HOPS_TARGET,
                   "target_index_depth": INDEX_DEPTH_TARGET, "surfaces": rows},
                  sys.stdout, indent=2, sort_keys=True)
        print()
        return 1 if bad else 0

    print(f"work-unit-id pattern, read from {COMMIT_MSG_HOOK}: {ere}")
    print(f"depth target {INDEX_DEPTH_TARGET} re-derived from {INDEX_DEPTH_ANCHOR}: "
          f"{anchor['entries']} entries nesting to {anchor['depth']}")
    # ENTRIES is 14 wide because a query-contract door reports `inapplicable` (13 chars) and
    # the old 8 ran it into its neighbour — the same squeeze `-2.4a` fixed in --partitions,
    # arriving here for the same reason: a word replaced a number. PER-PART is 14 for the
    # THIRD instance of it, at `-4.3b3a`: the fourth per_part.status is `inapplicable` too,
    # and at 10 it printed `0inapplicable` with no gap. The report degrades once per new
    # word, which is why the column is sized to the vocabulary rather than to today's rows.
    print(f"\n{'SURFACE':<44}{'HOPS':>5}{'DEPTH':>6}{'ENTRIES':>14}{'COMMITS':>8}"
          f"{'AUTH':>6}{'RESID':>6}{'PINNED':>7}{'PER-PART':>14}{'STATE':>10}")
    for r in rows:
        print(f"{r['path']:<44}{('-' if r['entry_hops'] is None else r['entry_hops']):>5}"
              f"{r['index_depth']:>6}{str(r['index_entries']):>14}{r['governed_commits']:>8}"
              f"{r['authorized']:>6}{len(r['unresolved']):>6}{r['grandfathered']:>7}"
              f"{str(r['per_part']):>14}{r['state']:>10}")

    # THE FLOOR IS SCOPED TO THE HISTORY WALK, NOT TO THE DECLARATIONS. Summing over `rows`
    # would make it fire whenever every record failed an earlier assertion -- reporting a
    # broken extractor when what is actually broken is the registry, which the FAILs above
    # already say. `residue` is computed for every record regardless of its limits block,
    # so it isolates the one thing this floor exists to catch.
    touched = sum(r["governed_commits"] for r in residue.values())
    if not touched:
        print("live-doc-authority: FLOOR: 0 governed-era commits touch any surface in this "
              "class — the history walk is broken, not the repository", file=sys.stderr)
        return 1
    auth_total = sum(r["resolved"] for r in residue.values())
    pinned_total = sum(r["grandfathered"] for r in rows)
    unres = sum(len(r["unresolved"]) for r in rows)
    unreached = [r["path"] for r in rows if r["state"] == "UNREACHED"]
    # SCOPED TO THE RECORDS THE TARGET APPLIES TO (`-2.37`), and the ones it does not are
    # printed WITH THEIR MEASURED DEPTH rather than dropped: an inapplicable target
    # reclassifies a number, it does not retire it.
    deep = [r["path"] for r in rows
            if r["fixed_index_depth_target"] != "inapplicable"
            and r["index_depth"] > INDEX_DEPTH_TARGET]
    recursive = [f"{r['path']} (depth {r['index_depth']})" for r in rows
                 if r["fixed_index_depth_target"] == "inapplicable"]
    print(f"\n{len(rows)} maintained_reference surface(s); NO fixed aggregate target on any "
          "of them —")
    print("the doctrine calls one dishonest here, so each declares it INAPPLICABLE with a "
          "reason.")
    print(f"aggregate-change authority: {auth_total} of {touched} governed-era commit-touch "
          f"events name a work-unit id that RESOLVES against {task_files} task file(s); "
          f"residue {unres}, plus {pinned_total} event(s) over "
          f"{len(grandfathered)} PINNED historical commit(s) (owner "
          f"{gf.get('owner')}, digest-held so the set can only shrink).")
    print("The hook gates the id's SHAPE; that it RESOLVES is asserted HERE and by nothing "
          "else, so a")
    print("nonzero residue FAILS. Since .20 that is this mode's ONE repository-compliance "
          "leg — the tallies")
    print("beside it are reported, never declared. Nothing RE-RUNS it until .7 registers "
          "the checker in the driver.")
    print(f"navigation: target is <= {ENTRY_HOPS_TARGET} hop from {ENTRYPOINT} and "
          f"<= {INDEX_DEPTH_TARGET} step(s) below the front door.")
    print(f"  no route from {ENTRYPOINT} at all ({len(unreached)}): "
          + (", ".join(unreached) if unreached else "none"))
    print(f"  index deeper than the target ({len(deep)}): "
          + (", ".join(deep) if deep else "none"))
    print(f"  RECURSIVE index, fixed target inapplicable ({len(recursive)}): "
          + (", ".join(recursive) if recursive else "none"))
    print("    ⇒ decision 0079: depth <= 2 over a trie IS the flat partition 0076 refuted, "
          "so the")
    print("      bound and the fixed target cannot both hold. Each such record names what "
          "governs")
    print("      its depth instead, and its measured depth stays declared and drift-checked "
          "above.")
    print("The first two classes are pinned transition debt since .5b (owners .17 and .11), "
          "not")
    print("compliance. Every other")
    print("leg of this mode's exit code is DECLARATION health — a drifted declaration, a "
          "missing reason, an")
    print("unresolvable owner — never compliance with the targets, which is .6b/.7's "
          "checker.")
    return 1 if bad else 0


# ---------------------------------------------------------------------------------
# FIXED-BOUND PARTITIONS (leaf .4b2b)
# ---------------------------------------------------------------------------------
# partitioned_canonical is the class the doctrine bounds with numbers rather than with
# authority: "Stable semantic partitions, bounded table of contents, per-part/file-count/
# aggregate limits, and link/reconstruction checks." Three numbers per surface, and this
# mode re-derives all three.
#
# THE PER-PART TARGET COMES FROM THE PART'S CONTRACT, NEVER FROM WHAT THE PARTS WEIGH.
# That is .4b constraint (1), and it bites hardest here: 17 of this collection set's
# members are past the read-path truncation ceiling and 3 past the hard one, so today's
# sizes ARE the debt and measuring them would bless it. Each part therefore costs
#
#     lines = contract_sections x SECTION_LINES + fixed_lines
#             + per_member_lines x multiplicand
#     bytes = nearest KiB of (lines x DENSITY)
#
# where the section count is read off the document that DEFINES the part (docs/TASK_TREE.md
# "Required Task File Sections"; MEMORY_ARCHITECTURE.md's Context -> Decision ->
# Consequences; knowledge-map/templates/FACT_TEMPLATE.md; docs/evidence/README.md's
# generated shape), and SECTION_LINES / DENSITY / ROW_BYTES are ANVIL's own reviewed
# survivor constants -- READ from README.md's landed .4b1 record rather than re-typed
# here, the same discipline _cap_value() applies to the two enforced caps. A class block
# that forked from .4b1 would be two derivations wearing one method.
#
# PER-PART MILESTONES ARE INAPPLICABLE, and that is a class fact rather than an omission.
# The doctrine's warning exists so an ordinary APPEND stops with room for the rollover
# transaction. The transaction that relieves per-part pressure here is not an append at
# all -- it is PARTITION (split the tree, supersede the record, shard the chapter), which
# is a file-count event. Deriving one anyway from the surface quantum makes it negative
# on three of five surfaces, which is exactly how .4b1 disqualified `max`. max_line_bytes
# already carries a target and a ceiling with no milestones for the same reason
# (milestone_state()); this generalizes that treatment to the part.
#
# THE FILE-COUNT TARGET MUST COME FROM SOMETHING THAT COUNTS MEMBERS. .4b2's rule --
# a front door's line budget divided by one row IS the member budget -- yields the LIVE
# WINDOW here, not the member count: .10b sealed docs/TASK_TREE.md to one row per OPEN
# tree, so its 13-row budget counts what is open and says nothing about the 88 files on
# disk. A collection's member count is bounded by the operation that REMOVES members, and
# where that operation does not exist the honest declaration is `unmet` with the operation
# named and an owner that RESOLVES -- never a number, which would be a bound asserted
# against a mechanism nobody has built.
PARTITIONED_CANONICAL = "partitioned_canonical"
# The two lifecycles that bound a collection part by part, each with its one limit kind.
# They differ on the AGGREGATE half and nowhere else: partitioned_canonical carries fixed
# file-count and aggregate numbers, maintained_reference replaces them with exact
# per-change authority — the doctrine's own "unless a product-sized maintained-reference
# contract replaces fixed aggregate caps with exact per-change authority".
PARTS_KIND = {PARTITIONED_CANONICAL: "partitioned",
              MAINTAINED_REFERENCE: "authority_governed"}
REVIEWED_SURVIVOR = "README.md"
HEADING_LEVEL_RE = {n: re.compile(r"^#{%d}\s+\S" % n) for n in range(1, 7)}


def _nearest(value: float, unit: int) -> int:
    lo = int(value // unit) * unit
    return lo if (value - lo) < (lo + unit - value) else lo + unit


def reviewed_constants(reg: dict) -> tuple[dict, list[str]]:
    """The three reviewed constants, READ from the landed .4b1 record that owns them.

    README.md is ANVIL's only reviewed live survivor and .4b1 already derived its target
    from it: 6 sections x 26 lines = 156, at 65 B/line, widest content line 384 B. Reading
    them back means a later class cannot fork from the snapshot class -- and the
    cross-check is arithmetic over a landed field, so a typo in either place fails here.

    SHARED BY --partitions AND --operations, and factored out at .4b2c for that reason.
    They are ANVIL's reviewed-survivor constants rather than one class's property: a
    ledger entry and a decision record are costed by the same section, and a root-view
    row by the same content line. Two readers of one authority; a second copy for the
    second reader would be exactly the shadow the discipline exists to prevent.
    """
    rec = next((r for r in reg.get("surfaces", []) if r["path"] == REVIEWED_SURVIVOR), None)
    if not rec or not rec.get("limits"):
        raise SystemExit(
            "live-doc-partitions: FLOOR: no limits block for the reviewed survivor "
            f"{REVIEWED_SURVIVOR} — the constants are read from it, so this is a broken "
            "registry read, not a repository state"
        )
    lim = rec["limits"]
    policy = reg.get("class_limits", {}).get(PARTITIONED_CANONICAL, {})
    bad: list[str] = []
    if not policy:
        bad.append(f"class_limits.{PARTITIONED_CANONICAL} is absent — the class's shared "
                   "constants and its per-part-milestone verdict are declared ONCE, not "
                   "once per surface")
        return {}, bad
    sections = policy.get("reviewed_section_count")
    lines = policy.get("reviewed_section_lines")
    if not isinstance(sections, int) or not isinstance(lines, int):
        bad.append(f"class_limits.{PARTITIONED_CANONICAL} declares reviewed_section_count "
                   f"{sections!r} / reviewed_section_lines {lines!r}; both must be integers")
        return {}, bad
    if sections * lines != lim["health_target"]["lines"]:
        bad.append(f"{sections} sections x {lines} lines = {sections * lines}, but "
                   f"{REVIEWED_SURVIVOR}'s landed health target is "
                   f"{lim['health_target']['lines']} lines — the class block has forked "
                   "from the record it derives from")
    for field, got, exp in (
        ("achievable_density_bytes_per_line",
         policy.get("achievable_density_bytes_per_line"),
         lim["achievable_density_bytes_per_line"]),
        ("reviewed_row_bytes", policy.get("reviewed_row_bytes"),
         lim["health_target"]["max_line_bytes"]),
        ("reviewed_survivor", policy.get("reviewed_survivor"), REVIEWED_SURVIVOR),
    ):
        if got != exp:
            bad.append(f"class_limits.{PARTITIONED_CANONICAL}.{field} is {got!r}; "
                       f"{REVIEWED_SURVIVOR}'s landed record gives {exp!r}")
    return {"section_lines": lines, "density": policy.get("achievable_density_bytes_per_line"),
            "row_bytes": policy.get("reviewed_row_bytes"),
            "rounding": policy.get("rounding", {})}, bad


def class_constants(reg: dict) -> tuple[dict, list[str]]:
    """The reviewed constants plus the two declarations partitioned_canonical owes."""
    const, bad = reviewed_constants(reg)
    if not const:
        return const, bad
    policy = reg.get("class_limits", {}).get(PARTITIONED_CANONICAL, {})
    if not policy.get("per_part_milestones_reason"):
        bad.append(f"class_limits.{PARTITIONED_CANONICAL} declares no "
                   "per_part_milestones_reason — 'inapplicable' is a statement, not an "
                   "omission (the same rule .4b2a applies to a fixed aggregate target)")
    if not policy.get("file_count_rule"):
        bad.append(f"class_limits.{PARTITIONED_CANONICAL} declares no file_count_rule — "
                   "the member budget's source is the one thing .4b2b's traps are about")
    return const, bad


def _section_part(name: str, body: list[str], level: int) -> dict:
    """One heading section, measured on the three axes.

    The heading LINE is reconstructed rather than copied -- `name` + `level` hashes + one
    space + one newline -- which is why a part's cost is the same whichever scan produced
    it, and why the nested selector below degenerates to the flat one BYTE FOR BYTE where
    there is nothing to descend into.
    """
    widths = [len(ln.encode()) for ln in body]
    return {"name": name, "lines": len(body) + 1,
            "bytes": sum(w + 1 for w in widths) + len(name.encode()) + level + 2,
            "max_line_bytes": max(widths + [len(name.encode()) + level + 1])}


def _flat_sections(text: str, level: int) -> list[tuple[str, list[str]]]:
    """(name, body) per heading AT `level` -- a FLAT scan: a shallower heading is not a
    boundary, and everything before the first heading at this level is dropped."""
    head = HEADING_LEVEL_RE[level]
    out: list[tuple[str, list[str]]] = []
    name, body = None, []
    for line in text.split("\n"):
        if head.match(line):
            if name is not None:
                out.append((name, body))
            name, body = line[level:].strip(), []
        elif name is not None:
            body.append(line)
    if name is not None:
        out.append((name, body))
    return out


def nested_sections(text: str, level: int) -> list[tuple[str, list[str], int]]:
    """Level N WITHIN level N-1 -- the selector decision 0093 (d) specifies.

    Partition at the PARENT level; within each parent section emit its pre-child preamble
    (when non-empty) plus one part per child heading if it has any, otherwise the whole
    section. Returns each part with the heading level it is costed at, so `_section_part`
    charges a `###` part for three hashes and a whole `##` section for two.

    THREE PROPERTIES, asserted on the live population by scripts/control_nested_parts.py:

    1. NO BYTE IS DROPPED. A child heading LINE leaves the body and becomes the part's
       NAME, which `_section_part` charges at `len(name) + level + 2` -- exactly that line's
       own bytes plus its newline -- so the heading accounting is EXACTLY NEUTRAL and the
       claim is a reconstruction one: each parent's body rebuilds from its parts byte for
       byte. Costed coverage never FALLS, and the assertion is one-sided because it RISES,
       by up to 4.53 pp. THE MECHANISM OF THE RISE IS THE PARENT'S NAME REPEATED INTO EVERY
       CHILD PART'S NAME: a split section costs `len(" \u00abpreamble\u00bb")` plus
       `k x (len(parent_name) + len(" / "))` more than the flat one -- derived, and exact on
       119 of 119 sections of the live class. Decision 0093 (d) explains the rise as `k
       heading lines instead of one`, which is the half that is neutral; the landed sites
       carrying that clause are `-4.49`'s, registered rather than edited here. The PROPERTY
       is unchanged either way, and asserting equality is the claim `-4.3a`'s own control
       refuted.
    2. NO PART SPANS A PARENT BOUNDARY -- which is exactly what the flat scan at `level`
       cannot promise: there, a `##` line is not a boundary at all.
    3. IT DEGENERATES TO THE PARENT PARTITION wherever no child heading exists -- 6 of the
       14 maintained_reference singletons -- so ONE selector serves both admissible depths
       and no record needs a second vocabulary.

    ITS HONEST GAP, stated rather than discovered: this is NOT the class-conditional
    selector decision 0091 (c) needs, which descends only inside DEVELOPMENT_NOTES.md's
    accumulator sections because a dated entry may not be split. Unconditional nesting
    would descend into both. Supplying that predicate is `-4.40`'s.
    """
    child = HEADING_LEVEL_RE[level]
    out: list[tuple[str, list[str], int]] = []
    for name, body in _flat_sections(text, level - 1):
        idx = [i for i, line in enumerate(body) if child.match(line)]
        if not idx:
            out.append((name, body, level - 1))
            continue
        if idx[0] > 0:
            out.append((f"{name} \u00abpreamble\u00bb", body[:idx[0]], level - 1))
        for j, i in enumerate(idx):
            end = idx[j + 1] if j + 1 < len(idx) else len(body)
            out.append((f"{name} / {body[i][level:].strip()}", body[i + 1:end], level))
    return out


def _parts(sel: dict) -> list[dict]:
    """Every part of one surface, measured. Count-floored by the caller.

    Two carriers, one unit. A COLLECTION's parts are files; a SINGLETON's are its
    top-level heading sections -- the same unit index_shape() already uses for a
    singleton's navigation depth, so ROADMAP.md's "parts are phases, not files" needs no
    second vocabulary. Fence-masked for the reason strip_fences() gives: a `##` inside a
    fenced block is an example, not a partition.

    A `sections` selector declaring `nested: true` reads `heading_level` as the level to
    descend TO and partitions at its parent (decision 0093 (d), leaf `-4.3b1`). ABSENCE of
    the key is the flat scan, unchanged byte for byte -- which is what the two landed
    `sections` records rely on.
    """
    if sel.get("kind") == "files":
        exclude = set(sel.get("exclude", []))
        out = []
        for path in documentation_paths():
            if not re.fullmatch(sel["glob"].replace(".", r"\.").replace("*", "[^/]*"), path):
                continue
            if path in exclude:
                continue
            m = measure(path)
            m["name"] = path
            out.append(m)
        return sorted(out, key=lambda m: m["name"])

    level = sel["heading_level"]
    with open(os.path.join(ROOT, sel["file"]), encoding="utf-8") as fh:
        text = strip_fences(fh.read())
    if sel.get("nested"):
        return [_section_part(name, body, lvl)
                for name, body, lvl in nested_sections(text, level)]
    return [_section_part(name, body, level) for name, body in _flat_sections(text, level)]


def _derive_part_target(pp: dict, k: dict) -> dict:
    """The per-part health target, re-derived from the declared contract inputs."""
    lines = (pp.get("contract_sections", 0) * k["section_lines"]
             + pp.get("fixed_lines", 0)
             + pp.get("per_member_lines", 0) * pp.get("multiplicand", 0))
    return {"lines": lines, "bytes": _nearest(lines * k["density"], ROUND_BYTES)}


def _node_multiplicand(paths: list[str]) -> int:
    """p90 task-tree nodes per part — re-measured, never trusted from the declaration.

    The contract states no node bound (docs/TASK_TREE.md's Splitting Rules split on
    reviewability, not on count), so this multiplicand is MEASURED and says so. What is
    NOT measured is the cost of a node: that comes from the Node Rules' own record shape,
    which is why a 30 KB `Acceptance:` line is debt rather than the derivation's input.
    """
    counts = []
    for path in paths:
        n = 0
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            for line in fh:
                if re.match(r"^\s*-\s+ID:\s+`", line):
                    n += 1
        counts.append(n)
    counts.sort()
    if not counts:
        raise SystemExit("live-doc-partitions: FLOOR: 0 parts to measure a multiplicand "
                         "over — the part selector is broken, not the repository")
    return counts[int(0.9 * (len(counts) - 1))]


# ---------------------------------------------------------------------------------
# A TARGET NO ADMISSIBLE DERIVATION CAN REACH (leaf -2.2, decision 0066)
# ---------------------------------------------------------------------------------
# `.16b3c` left a per-part target with two admissible outcomes -- re-derive the per-member
# cost from the evidence contract, or record the target UNREACHABLE for the parts whose
# contract-protected evidence alone already exceeds it -- and one forbidden one, fitting
# the number to today's sizes. `-2.2` measured the first and found it insufficient rather
# than merely unchosen, so this leg holds the second.
#
# WHAT IT RE-DERIVES IS THE CEILING OF THE DERIVATION SPACE, NOT ONE CANDIDATE IN IT.
# _derive_block_target names exactly two cost models -- prose at the achievable density
# and a ROW at the reviewed content line -- and the row constant is also the per-part
# `max_line_bytes` target, so no contract-compliant part may carry a wider line. The most
# any admissible re-derivation can mint for an N-line contract is therefore
# `lines x max_line_bytes`, and a declaration that claims unreachability has to reproduce
# that product from its own two declared factors or it is asserting a bound nobody checked.
#
# THE MEMBER SET IS DERIVED AND MAY NOT BE STORED. A list of floored parts here would be
# derivable from the tree, growth-coupled to it, and silent when it fell behind -- decision
# `0033`'s three-part shadow test on all three counts -- and `.20` already repaired exactly
# that shape by deleting three stored tallies and asserting the property directly. So the
# forbidden keys FAIL CLOSED rather than merely being absent, which is `.20`'s second
# lesson: absence alone leaves the next author free to re-add the number that caused it.
#
# PRESENCE IS DERIVED TOO, AND THAT IS WHAT KEEPS THE LEG FROM PASSING VACUOUSLY.
# A leg that only validated a block it found would be silent on the block's DELETION --
# `DOCTRINE_ENFORCEMENT.md` §9's acceptance test failing on the day it was written. So the
# floored set is measured from the tree with `task_part_pressure_probe.dissect`, the one
# extractor that already owns what the evidence leg IS, and the block is REQUIRED exactly
# where that count is nonzero and FORBIDDEN where it is zero. The import is lazy because
# the probe imports this module; by the time this runs, this module is in `sys.modules`
# and fully initialized, so the cycle never forms. Reused rather than re-implemented --
# a second evidence extractor is what `feedback_full_factorization` forbids, and it would
# be the half that drifts.
UNREACHABLE_BLOCK = "unreachable_for_floored_parts"
UNREACHABLE_REQUIRED = ("status", "authority", "decision", "predicate", "floor",
                        "floor_authority", "why_not_re_derived", "consequence",
                        "membership", "measured_by", "derivation_upper_bound_bytes",
                        "derivation_upper_bound_derivation")
UNREACHABLE_FORBIDDEN = ("members", "member_count", "count", "parts", "floored_parts")


def _evidence_floored(parts: list[dict], target: int, file_parts: bool) -> int:
    """How many of a surface's parts carry MORE contract-protected evidence than target.

    Zero for a collection whose parts have no `Verification:` field and no
    `## Verification Log` — which is every collection but `docs/tasks/`, so the scope of
    the declaration below is a fact about the tree rather than a choice made here. Zero
    too for a SINGLETON, whose parts are heading sections rather than paths: a section
    cannot carry a leaf's evidence record, and reading one as a filename is exactly the
    conflation `_parts()`'s two carriers make easy.
    """
    if not file_parts:
        return 0
    import task_part_pressure_probe as probe  # lazy: probe imports this module

    field_re = re.compile(r"^ {2}" + re.escape(probe.EVIDENCE_FIELD) + r":")
    floored = 0
    for m in parts:
        d = probe.dissect(m["name"], field_re)
        if d["evidence_field_bytes"] + d["evidence_log_bytes"] > target:
            floored += 1
    return floored


def unreachable_declaration(path: str, pp: dict, parts: list[dict], tracked_paths,
                            file_parts: bool) -> int:
    """One `unreachable_for_floored_parts` block, re-derived — presence included."""
    blk = pp.get(UNREACHABLE_BLOCK)
    floored = _evidence_floored(parts, pp.get("health_target", {}).get("bytes", 0),
                                file_parts)
    if blk is None:
        if floored:
            print(f"live-doc-partitions: FAIL: {path} has {floored} part(s) whose "
                  "contract-protected evidence ALONE exceeds the per-part target and "
                  f"declares no {UNREACHABLE_BLOCK} — a target no permitted operation can "
                  "reach is unreachable, and unmeasured is not compliant", file=sys.stderr)
            return 1
        return 0
    if not floored:
        print(f"live-doc-partitions: FAIL: {path} declares {UNREACHABLE_BLOCK} with 0 "
              "floored part(s) — a claim with no subject, and the evidence floor is "
              "append-only, so this reads as a broken extractor rather than a repair",
              file=sys.stderr)
        return 1
    bad = 0
    if not isinstance(blk, dict):
        print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK} is "
              f"{type(blk).__name__}, not a record", file=sys.stderr)
        return 1
    for field in UNREACHABLE_REQUIRED:
        if not blk.get(field):
            print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK} declares no "
                  f"{field} — an unreachable target states its authority, its floor and "
                  "the bound it could not reach, or it is an excuse rather than a "
                  "declaration", file=sys.stderr)
            bad = 1
    for field in UNREACHABLE_FORBIDDEN:
        if field in blk:
            print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK} stores "
                  f"{field!r} — the floored set is DERIVED on every run (0033, and the "
                  "repair .20 already made once); storing it re-creates the shadow this "
                  "block exists without", file=sys.stderr)
            bad = 1
    if blk.get("status") != "unreachable":
        print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK}.status is "
              f"{blk.get('status')!r}; this block asserts one thing and takes "
              "'unreachable'", file=sys.stderr)
        bad = 1
    if blk.get("membership") != "derived":
        print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK}.membership is "
              f"{blk.get('membership')!r}; the only admissible value is 'derived'",
              file=sys.stderr)
        bad = 1
    tgt = pp.get("health_target", {})
    want = tgt.get("lines", 0) * tgt.get("max_line_bytes", 0)
    got = blk.get("derivation_upper_bound_bytes")
    if got != want:
        print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK}."
              f"derivation_upper_bound_bytes is {got!r}; health_target.lines x "
              f"health_target.max_line_bytes gives {want} — the bound has forked from the "
              "two factors it is the product of", file=sys.stderr)
        bad = 1
    if not want:
        print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK} has no factors to "
              "re-derive its bound from — an unreachable claim with no arithmetic behind "
              "it is unfalsifiable", file=sys.stderr)
        bad = 1
    cited = re.findall(r"[\w./-]+\.(?:py|sh)", str(blk.get("measured_by", "")))
    if not any(c in set(tracked_paths) for c in cited):
        print(f"live-doc-partitions: FAIL: {path} {UNREACHABLE_BLOCK}.measured_by names "
              f"no tracked instrument (found: {', '.join(cited) or 'nothing'}) — the set "
              "is derived, so something in the tree has to derive it", file=sys.stderr)
        bad = 1
    return bad


# ---------------------------------------------------------------------------------
# THE FRONT-DOOR COMPLETENESS CLAUSE (leaf .16b1)
# ---------------------------------------------------------------------------------
# LIVE_DOCUMENT_SIZE_CONTAINMENT.md, verbatim:
#
#   "A collection front door must state what completeness means. A literal table of
#    contents proves every member, a generated index names its reproducible source, or
#    an explicit query contract defines the complete target expansion. Presence of an
#    index file alone proves none of these."
#
# The last sentence is the whole reason this exists. Until `.16b1` the registry declared
# a `front_door.path` for every collection and NOTHING asked what that door proves --
# which is precisely "presence of an index file alone", the case the doctrine names as
# proving none of the three. Measured when this clause first ran: docs/tasks/'s door named
# 18 of 88 members and docs/evidence/'s named 1 of 3.
#
# THREE PROOFS, EXACTLY THE DOCTRINE'S THREE, each mechanised as the strongest assertion
# available to it rather than as a declaration the author controls:
#
#   literal_toc      every part must be NAMED in the front door's own text.
#   generated_index  same naming assertion against the named index, plus a generator that
#                    exists and a freshness check REGISTERED in the doctrine driver -- the
#                    reuse-by-name assertion .4b2c added for the same reason (a named
#                    check that nothing runs is DOCTRINE_ENFORCEMENT.md §11's dangling
#                    promise). When the index is not the front door itself, the front door
#                    must NAME it, which is the doctrine's "direct navigation".
#   query_contract   the expansion rule must appear VERBATIM in the front door, and the
#                    glob the registry selects parts with must be the rule the document
#                    states. That binds the document to the selector in both directions:
#                    change either alone and this fails.
#
# WHY NOT "the index names >= N members": a count is satisfiable by a stale door that
# happens to be long. The assertion is per part, and it is floored, so a reader that
# matched nothing dies loudly instead of reporting a comfortable zero.
FRONT_DOOR_PROOFS = ("literal_toc", "generated_index", "query_contract")


def generated_index_pages(index: str, trackedset, member_paths) -> list:
    """`(path, text)` for a generated index AND every generated page reachable from it.

    A GENERATED INDEX MAY PAGE ITS CONTENT, AND ANY READER ASKING *"does the front door name
    every member?"* HAS TO FOLLOW IT. `KNOWLEDGE_MAP.md` names its members in the shards it
    links to, not in itself, so a one-file reader reports `names 0 of 94` — a broken reader,
    not a broken front door.

    TRANSITIVE, because the paging is a trie: one hop reached 92 of 94, the two stragglers
    sitting four levels down behind index nodes that link to further index nodes.

    AND IT NEVER STEPS INTO A MEMBER, which is what keeps this a completeness proof rather
    than a weakening: if the walk could enter a part, a member named only by ANOTHER MEMBER
    would count as named by the door. Under this rule `docs/decisions/`'s index — whose links
    all go to records — is followed exactly nowhere, so its verdict is unchanged.

    DERIVED, NEVER DECLARED: a page list in the registry would be the shadow `0033` repairs
    by deletion, and it would go stale on the very event this exists to survive — the
    generator changing how it pages.

    Returned as `(path, text)` PAIRS rather than one concatenation, because a link resolves
    relative to the file that carries it: a shard writes `../docs/knowledge/x.md`, which
    means nothing from the map's directory. A caller that only counts names may join them;
    one that resolves links must not.
    """
    seen = {index}
    frontier = [index]
    out = []
    while frontier:
        cur = frontier.pop()
        with open(os.path.join(ROOT, cur), encoding="utf-8") as fh:
            body = fh.read()
        out.append((cur, body))
        for m in re.finditer(r"\]\(([^)#]+)", body):
            tgt = os.path.normpath(os.path.join(os.path.dirname(cur), m.group(1)))
            if tgt in trackedset and tgt not in seen and tgt not in member_paths:
                seen.add(tgt)
                frontier.append(tgt)
    return sorted(out)


def front_door_completeness(p: str, lim: dict, fd: dict, parts: list[dict],
                            trackedset: list[str]) -> int:
    """Prove one collection front door states — and keeps — a completeness contract."""
    fd_path = fd.get("path")
    comp = fd.get("completeness")
    if not isinstance(comp, dict):
        print(f"live-doc-partitions: FAIL: {p}'s front door {fd_path} states no "
              "completeness contract. The doctrine accepts a literal table of contents, "
              "a generated index naming its reproducible source, or an explicit query "
              "contract — and says outright that the presence of an index file alone "
              "proves none of them", file=sys.stderr)
        return 1

    bad = 0
    kind = comp.get("kind")
    if kind not in FRONT_DOOR_PROOFS:
        print(f"live-doc-partitions: FAIL: {p} declares front-door completeness kind "
              f"{kind!r}; the doctrine names {', '.join(FRONT_DOOR_PROOFS)}",
              file=sys.stderr)
        return 1

    index = comp.get("index", fd_path)
    if index not in trackedset:
        print(f"live-doc-partitions: FAIL: {p}'s completeness contract names index "
              f"{index!r}, which is not a tracked file", file=sys.stderr)
        return 1
    text = open(os.path.join(ROOT, index), encoding="utf-8").read()

    if kind == "query_contract":
        # WHITESPACE-NORMALISED ON BOTH SIDES, and that is measured discipline rather
        # than leniency: prose is hard-wrapped, so an exact-substring test would fail the
        # first time somebody reflowed the paragraph — the cry-wolf failure that gets a
        # gate deleted. Pair 5 of ENUMERATION-PARITY strips whitespace for exactly this
        # reason, after `rustfmt` split one field across two lines.
        flat = " ".join(text.split())
        rule = " ".join((comp.get("expansion_text") or "").split())
        if not rule or rule not in flat:
            print(f"live-doc-partitions: FAIL: {p} declares a query contract whose "
                  f"expansion rule {rule!r} does not appear in {index} — the contract is "
                  "what the DOCUMENT states, never what the registry says it states",
                  file=sys.stderr)
            bad = 1
        if comp.get("expansion_glob") != lim.get("part_selector", {}).get("glob"):
            print(f"live-doc-partitions: FAIL: {p}'s query contract expands to "
                  f"{comp.get('expansion_glob')!r} while its part selector reads "
                  f"{lim.get('part_selector', {}).get('glob')!r} — a stated expansion "
                  "that is not the selector bounds a different collection", file=sys.stderr)
            bad = 1
        return bad

    if kind == "generated_index":
        gen = comp.get("generator")
        if gen not in trackedset:
            print(f"live-doc-partitions: FAIL: {p}'s generated index names generator "
                  f"{gen!r}, which is not a tracked file — a generated index must name "
                  "its REPRODUCIBLE source", file=sys.stderr)
            bad = 1
        check = comp.get("check")
        if check not in registered_doctrines():
            print(f"live-doc-partitions: FAIL: {p}'s generated index names freshness "
                  f"check {check!r}, which is not registered in {DOCTRINE_DRIVER} — a "
                  "generated file nothing re-derives is a completeness claim, not a proof",
                  file=sys.stderr)
            bad = 1
        if index != fd_path:
            # Either spelling counts. A markdown link between two files in the same
            # directory is written RELATIVE, so demanding the repo-relative path would
            # force an unnatural link into the document to satisfy a checker — and
            # `BOOK-LINK-TARGETS` exists because a link that renders wrong is worse than
            # one that reads oddly.
            rel = os.path.relpath(index, os.path.dirname(fd_path))
            with open(os.path.join(ROOT, fd_path), encoding="utf-8") as fh:
                door = fh.read()
            if index not in door and f"({rel})" not in door:
                print(f"live-doc-partitions: FAIL: {p}'s front door {fd_path} does "
                      f"not name its completeness index {index} — the doctrine's "
                      "'incomplete direct navigation' fail item, one hop up",
                      file=sys.stderr)
                bad = 1

    if kind == "generated_index":
        # THE FRONT DOOR IS THE GENERATED SET, NOT THE INDEX FILE. Reused, never forked
        # (`feedback_full_factorization`): `mandatory_index_bound_probe.py` walks the same
        # pages through the same helper, so the two cannot come to disagree about what the
        # door is. Names are location-insensitive here, so the pages may be joined; the
        # probe resolves LINKS and therefore keeps them apart.
        #
        # WHY THIS READER WAS INVISIBLE TO THE CONSUMER CENSUS: that instrument classifies a
        # reader by the SECTION NAME it mentions, and this one parses the map's member names
        # without naming a section at all. A census keyed on section names cannot see a
        # reader that never says one.
        member_paths = {m["name"] for m in parts}
        text = "\n".join(body for _, body in
                         generated_index_pages(index, trackedset, member_paths))

    named = {m["name"] for m in parts
             if m["name"] in text or os.path.basename(m["name"]) in text}
    if not named:
        print(f"live-doc-partitions: FLOOR: {index} names 0 of {len(parts)} part(s) of "
              f"{p} — the naming reader is broken, not the front door", file=sys.stderr)
        return 1
    missing = [m["name"] for m in parts if m["name"] not in named]
    if missing:
        print(f"live-doc-partitions: FAIL: {p}'s {kind} front door {index} names "
              f"{len(named)} of {len(parts)} member(s); it proves every member or it "
              f"proves none. Missing: {', '.join(missing[:5])}"
              f"{' …' if len(missing) > 5 else ''}", file=sys.stderr)
        bad = 1
    return bad


def partitions_report(surfaces: dict, as_json: bool) -> int:
    """Re-derive every number a record with declared PARTS carries (leaves .4b2b, .16b2).

    SELECTED BY TWO CLASSES RATHER THAN ONE, since `.16b2`. Per-part limits, member
    accounting and the front-door completeness clause are properties of a COLLECTION WITH
    PARTS; the doctrine asks maintained_reference for exactly the same per-part bound and
    replaces only its fixed aggregate cap with exact per-change authority. Scoping this
    mode to one lifecycle would therefore have deleted four live mechanisms from
    docs/tasks/ the moment it was reclassified — and deleted them SILENTLY, which is the
    shape TOOLBOX.md §10 warns about: before removing a derived declaration, ask what its
    comparison was catching that nothing else does.

    THE SELECTOR ALONE IS NOT THE PREDICATE, and trying it that way is instructive: two
    `operation_bounded` singletons declare a heading-level part selector for --debt's
    per-part dimension, and selecting on the key pulled both into a mode that does not own
    their arithmetic. So the predicate is the CLASS, with the selector deciding only which
    maintained_reference records have parts at all — a partitioned_canonical record with
    no limits block is still selected, so that stays a failure rather than an absence.
    """
    import math

    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    records = [r for r in reg.get("surfaces", [])
               if r["lifecycle"] == PARTITIONED_CANONICAL
               or (r["lifecycle"] == MAINTAINED_REFERENCE
                   and (r.get("limits") or {}).get("part_selector"))]
    if not records:
        print("live-doc-partitions: FLOOR: 0 records declare parts — the registry "
              "read is broken, not the repository", file=sys.stderr)
        return 1

    const, bad_notes = class_constants(reg)
    ids, task_files = task_leaf_ids()
    bad = 0
    for note in bad_notes:
        print(f"live-doc-partitions: FAIL: {note}", file=sys.stderr)
        bad = 1
    if not const:
        return 1

    rows = []
    for rec in sorted(records, key=lambda r: r["path"]):
        p, lim = rec["path"], rec.get("limits")
        if not lim:
            print(f"live-doc-partitions: FAIL: partitioned_canonical {p} carries no limits "
                  "block — a record with no limit is UNMEASURED, never compliant",
                  file=sys.stderr)
            bad = 1
            continue
        # THE CLASS↔KIND BINDING IS 1:1 AND STAYS THAT WAY. Two lifecycles declare parts;
        # each takes exactly one limit kind, so a record cannot borrow one class's
        # aggregate contract while wearing the other's label.
        want = PARTS_KIND[rec["lifecycle"]]
        if lim.get("kind") != want:
            print(f"live-doc-partitions: FAIL: {p} declares limits.kind "
                  f"{lim.get('kind')!r}; {rec['lifecycle']} takes {want!r}", file=sys.stderr)
            bad = 1
            continue

        parts = _parts(lim["part_selector"])
        if not parts:
            print(f"live-doc-partitions: FLOOR: {p}'s part selector matched 0 parts — the "
                  "selector is broken, not the repository", file=sys.stderr)
            return 1

        # EVERY MEMBER IS ACCOUNTED FOR: a part, the front door, or a DECLARED other
        # member. The doctrine's first minimum-fail item is "an undeclared live surface",
        # and inside a collection that reads at member granularity -- docs/evidence/ holds
        # a digest set, a front door AND a classification register, and a declaration that
        # silently covered two of the three would bound the collection on paper only.
        if rec["kind"] == "collection":
            declared = ({m["name"] for m in parts} | {lim.get("front_door", {}).get("path")}
                        | set(lim.get("other_members", {})))
            stray = sorted(m for m in documentation_paths()
                           if m.startswith(p) and m.endswith(".md") and m not in declared)
            for m in stray:
                print(f"live-doc-partitions: FAIL: {p} member {m} is neither a part, the "
                      "front door, nor a declared other_member — an undeclared member is "
                      "an unbounded one", file=sys.stderr)
                bad = 1

        # (3) THE FRONT DOOR IS USUALLY A MEMBER OF ITS OWN COLLECTION, and which it is
        # decides whether one number is applied twice or two numbers land on one file. It
        # is DECLARED per surface and checked against the tree, because getting it wrong
        # silently applies a part budget to an index that legitimately holds one row per
        # member -- which would make docs/decisions/ look bounded at nine records.
        fd = lim.get("front_door", {})
        fd_path, membership = fd.get("path"), fd.get("membership")
        names = {m["name"] for m in parts}
        if membership == "member":
            if fd_path in names:
                print(f"live-doc-partitions: FAIL: {p} declares its front door {fd_path} a "
                      "MEMBER carrying its own bound, yet the part selector still matches "
                      "it — a front door held to the part budget is one number applied "
                      "where two are needed", file=sys.stderr)
                bad = 1
            if not fd.get("own_limits"):
                print(f"live-doc-partitions: FAIL: {p}'s front door {fd_path} is a member "
                      "and declares no own_limits — 'two numbers on one file' is a "
                      "declaration, not an omission", file=sys.stderr)
                bad = 1
        elif membership == "external":
            reg_paths = {r["path"] for r in reg.get("surfaces", [])}
            if fd_path not in reg_paths:
                print(f"live-doc-partitions: FAIL: {p} declares an EXTERNAL front door "
                      f"{fd_path!r}, which is not a registered surface — an external front "
                      "door is bounded by its own record or by nothing", file=sys.stderr)
                bad = 1
        elif membership != "self":
            print(f"live-doc-partitions: FAIL: {p} declares front_door.membership "
                  f"{membership!r}; expected 'member', 'external' or 'self'", file=sys.stderr)
            bad = 1

        # (1b) THE FRONT DOOR MUST STATE WHAT COMPLETENESS MEANS (leaf .16b1).
        if rec["kind"] == "collection":
            bad |= front_door_completeness(p, lim, fd, parts, documentation_paths())

        # (2) THE PER-PART TARGET IS ARITHMETIC OVER THE CONTRACT'S OWN SECTION COUNT.
        pp = lim.get("per_part", {})
        exp = _derive_part_target(pp, const)
        tgt = pp.get("health_target", {})
        for axis in ("lines", "bytes"):
            if tgt.get(axis) != exp[axis]:
                print(f"live-doc-partitions: FAIL: {p} per_part.health_target.{axis} is "
                      f"{tgt.get(axis)!r}, the declared contract inputs give {exp[axis]}",
                      file=sys.stderr)
                bad = 1
        if tgt.get("max_line_bytes") != const["row_bytes"]:
            print(f"live-doc-partitions: FAIL: {p} per_part.health_target.max_line_bytes is "
                  f"{tgt.get('max_line_bytes')!r}; the reviewed content line is "
                  f"{const['row_bytes']}", file=sys.stderr)
            bad = 1
        if tgt.get("lines"):
            implied = tgt["bytes"] / tgt["lines"]
            if abs(implied - pp.get("implied_density_bytes_per_line", -1)) > 0.05:
                print(f"live-doc-partitions: FAIL: {p} declares per-part implied density "
                      f"{pp.get('implied_density_bytes_per_line')}, arithmetic gives "
                      f"{implied:.1f}", file=sys.stderr)
                bad = 1
        if pp.get("milestones") != "inapplicable":
            print(f"live-doc-partitions: FAIL: {p} declares per_part.milestones "
                  f"{pp.get('milestones')!r}; a part is bounded by PARTITION, not by an "
                  "append, so this class takes 'inapplicable' with the class block's "
                  "reason", file=sys.stderr)
            bad = 1

        # A MEASURED MULTIPLICAND IS RE-MEASURED. .4b1's `provisional_input` failure was a
        # number that looked derived and was today's count; the repair is not to ban the
        # statistic but to re-run it, so a drifted declaration fails here.
        if pp.get("multiplicand_source") == "measured":
            got = _node_multiplicand([m["name"] for m in parts])
            if got != pp.get("multiplicand"):
                print(f"live-doc-partitions: FAIL: {p} declares multiplicand "
                      f"{pp.get('multiplicand')!r}, the tree now measures {got}",
                      file=sys.stderr)
                bad = 1
        elif pp.get("multiplicand", 0) and pp.get("multiplicand_source") != "contract":
            print(f"live-doc-partitions: FAIL: {p} declares a multiplicand with source "
                  f"{pp.get('multiplicand_source')!r}; expected 'measured' or 'contract'",
                  file=sys.stderr)
            bad = 1

        # A TARGET NO ADMISSIBLE DERIVATION CAN REACH (leaf -2.2).
        bad |= unreachable_declaration(
            p, pp, parts, tracked(),
            lim["part_selector"].get("kind") == "files")

        # THE CEILING. A surface whose worst part is already over target enters as DEBT and
        # its ceiling is FROZEN at that reading (.4b constraint 2): recomputing it from the
        # live worst part would ratchet it UP every time a part grew, which is the
        # self-authorizing move the doctrine forbids. So a debt ceiling is checked for
        # SHAPE and for its frozen basis, never re-derived; only a healthy surface's
        # ceiling is re-derived from target + one contract section.
        ceil_ = pp.get("ceiling", {})
        worst = {axis: max(m[axis] for m in parts)
                 for axis in ("lines", "bytes", "max_line_bytes")}
        if pp.get("debt_sized_ceiling"):
            basis = pp.get("ceiling_basis", {})
            if basis.get("worst_part_bytes", 0) < tgt.get("bytes", 0):
                print(f"live-doc-partitions: FAIL: {p} declares a debt-sized ceiling whose "
                      f"frozen basis {basis.get('worst_part_bytes')!r} is not above the "
                      "health target — then it is not debt", file=sys.stderr)
                bad = 1
            if not basis.get("frozen_at"):
                print(f"live-doc-partitions: FAIL: {p}'s debt-sized ceiling names no "
                      "frozen_at date — an unfrozen debt ceiling ratchets upward with the "
                      "surface it is meant to quarantine", file=sys.stderr)
                bad = 1
        else:
            exp_b = _roundup(tgt.get("bytes", 0) + const["section_lines"] * const["density"],
                             ROUND_BYTES)
            exp_l = _roundup(tgt.get("lines", 0) + const["section_lines"], ROUND_LINES)
            for axis, got, want in (("bytes", ceil_.get("bytes"), exp_b),
                                    ("lines", ceil_.get("lines"), exp_l),
                                    ("max_line_bytes", ceil_.get("max_line_bytes"),
                                     2 * const["row_bytes"])):
                if got != want:
                    print(f"live-doc-partitions: FAIL: {p} per_part.ceiling.{axis} is "
                          f"{got!r}; target + one contract section gives {want}",
                          file=sys.stderr)
                    bad = 1
        for axis, unit in (("lines", ROUND_LINES), ("bytes", ROUND_BYTES),
                           ("max_line_bytes", ROUND_MAXLINE)):
            if ceil_.get(axis, 0) % unit:
                print(f"live-doc-partitions: FAIL: {p} per_part.ceiling.{axis} "
                      f"{ceil_.get(axis)} is not a multiple of the rounding unit {unit}",
                      file=sys.stderr)
                bad = 1
            if ceil_.get(axis, 0) < tgt.get(axis, 0):
                print(f"live-doc-partitions: FAIL: {p} per_part.ceiling.{axis} is below its "
                      "health target — a ceiling is a quarantine boundary above the target",
                      file=sys.stderr)
                bad = 1

        # (1) FILE COUNT AND AGGREGATE. Either a number that re-derives, or `unmet` with a
        # bounding operation named and an owner that RESOLVES against docs/tasks/ -- never
        # silence, and never a number standing in for a mechanism nobody has built.
        fc, agg = lim.get("file_count", {}), lim.get("aggregate", {})
        # THE MAINTAINED-REFERENCE REPLACEMENT IS DECLARED PER DIMENSION, NOT ASSUMED FROM
        # THE CLASS (`.16b2`). The doctrine replaces the fixed aggregate CAPS with exact
        # per-change authority and says the verdict must be recorded "explicitly
        # inapplicable rather than silently unlimited" — so on this class both dimensions
        # must SAY inapplicable, name the authority that decided it, and point at the
        # mechanism that took over. Silence still reads as unmeasured, and a number here
        # would be the fixed cap the class forbids arriving under a different key.
        authority_bound = lim["kind"] == "authority_governed"
        for field, block in (("file_count", fc), ("aggregate", agg)):
            status = block.get("status")
            if authority_bound:
                if status != "inapplicable":
                    print(f"live-doc-partitions: FAIL: {p} {field}.status is {status!r}; "
                          "a maintained_reference collection takes 'inapplicable' — the "
                          "doctrine calls a fixed aggregate target dishonest on this class",
                          file=sys.stderr)
                    bad = 1
                    continue
                if block.get("replaced_by") != "aggregate_change_authority":
                    print(f"live-doc-partitions: FAIL: {p} {field} is inapplicable and "
                          f"names replaced_by {block.get('replaced_by')!r} — an "
                          "inapplicable limit must name the mechanism that took the job, "
                          "or it is an exemption wearing a classification",
                          file=sys.stderr)
                    bad = 1
                if not block.get("authority"):
                    print(f"live-doc-partitions: FAIL: {p} {field} is inapplicable and "
                          "names no authority — the doctrine admits the replacement only "
                          "under a reviewed contract, which is a decision with an owner",
                          file=sys.stderr)
                    bad = 1
                if not lim.get("aggregate_change_authority"):
                    print(f"live-doc-partitions: FAIL: {p} {field} defers to "
                          "aggregate_change_authority, which the record does not declare "
                          "— the replacement points at nothing", file=sys.stderr)
                    bad = 1
                continue
            if status == "inapplicable":
                print(f"live-doc-partitions: FAIL: {p} {field}.status is 'inapplicable' "
                      "on a partitioned collection — only the maintained-reference "
                      "contract may replace a fixed aggregate cap, and only by adopting "
                      "the class and its per-change authority", file=sys.stderr)
                bad = 1
                continue
            if status == "unmet":
                if not block.get("bounding_operation"):
                    print(f"live-doc-partitions: FAIL: {p} {field} is unmet and names no "
                          "bounding_operation — 'unbounded' is a finding only when the "
                          "missing operation is named", file=sys.stderr)
                    bad = 1
                if block.get("owner") not in ids:
                    print(f"live-doc-partitions: FAIL: {p} {field} defers to owner "
                          f"{block.get('owner')!r}, which resolves against no node in "
                          f"{task_files} task file(s)", file=sys.stderr)
                    bad = 1
            elif status == "derived":
                if not isinstance(block.get("target"), (int, dict)):
                    print(f"live-doc-partitions: FAIL: {p} {field} is derived but declares "
                          f"target {block.get('target')!r}", file=sys.stderr)
                    bad = 1
            else:
                print(f"live-doc-partitions: FAIL: {p} {field}.status is {status!r}; "
                      "expected 'derived' or 'unmet'", file=sys.stderr)
                bad = 1
        if fc.get("status") == "derived" and agg.get("status") == "derived":
            # THE AGGREGATE IS ARITHMETIC, NOT A SECOND JUDGEMENT: file-count x per-part.
            # It lands only where the file count is derived, which is the whole point of
            # the class -- an aggregate bound over an unbounded member set is a number
            # with nothing behind it.
            agg_t = agg.get("target", {})
            exp_agg = {"bytes": fc["target"] * tgt.get("bytes", 0),
                       "lines": fc["target"] * tgt.get("lines", 0)}
            for axis in ("bytes", "lines"):
                if agg_t.get(axis) != exp_agg[axis]:
                    print(f"live-doc-partitions: FAIL: {p} aggregate.target.{axis} is "
                          f"{agg_t.get(axis)!r}; file_count {fc['target']} x per-part "
                          f"{tgt.get(axis)} gives {exp_agg[axis]}", file=sys.stderr)
                    bad = 1
            # An AGGREGATE is appended to -- one more part, one more section -- so unlike
            # the per-part axis it does carry the doctrine's two ordered milestones, on
            # exactly .4b1's arithmetic: warning = target - quantum, rollover = target.
            quantum = agg.get("transaction_quantum", {}).get("bytes")
            mile = agg.get("milestones", {})
            if not isinstance(quantum, int):
                print(f"live-doc-partitions: FAIL: {p} declares a derived aggregate with no "
                      "measured transaction_quantum.bytes — the milestone denominator is "
                      "measured (--update-profile), never chosen", file=sys.stderr)
                bad = 1
            elif agg_t.get("lines"):
                exp_warn = warning_milestone(agg_t, quantum)
                for axis, got, exp in (
                    ("bytes", mile.get("warning", {}).get("bytes"), exp_warn["bytes"]),
                    ("lines", mile.get("warning", {}).get("lines"), exp_warn["lines"]),
                ):
                    if got != exp:
                        print(f"live-doc-partitions: FAIL: {p} aggregate warning.{axis} is "
                              f"{got!r}, target - quantum gives {exp}", file=sys.stderr)
                        bad = 1
                for axis in ("bytes", "lines"):
                    if mile.get("rollover_required", {}).get(axis) != agg_t[axis]:
                        print(f"live-doc-partitions: FAIL: {p} aggregate "
                              f"rollover_required.{axis} is "
                              f"{mile.get('rollover_required', {}).get(axis)!r}, health "
                              f"target is {agg_t[axis]} — ordinary appends stop AT the "
                              "health target", file=sys.stderr)
                        bad = 1
            agg_c = agg.get("ceiling", {})
            for axis, unit in (("lines", ROUND_LINES), ("bytes", ROUND_BYTES),
                               ("max_line_bytes", ROUND_MAXLINE)):
                if agg_c.get(axis, 0) % unit or agg_c.get(axis, 0) < agg_t.get(axis, 0):
                    print(f"live-doc-partitions: FAIL: {p} aggregate.ceiling.{axis} "
                          f"{agg_c.get(axis)!r} is off the rounding unit {unit} or below "
                          "its health target", file=sys.stderr)
                    bad = 1

        # THE AGGREGATE IS THE SURFACE, NOT THE SUM OF ITS PARTS. A collection's front door
        # and its declared other_members are members too, and a singleton's preamble sits
        # above its first section -- summing only the parts understates ROADMAP.md by its
        # 30-line preamble and docs/decisions/ by an 84 KB index. The measured surface is
        # what a ceiling quarantines, so it is what gets reported.
        total = surfaces[p]["bytes"]
        # ONE per-part predicate, shared with --operations and --debt since .5b.
        press = part_pressure(parts, tgt.get("bytes", 0))
        rows.append({
            "path": p, "parts": press["parts"], "part_unit": lim.get("part_unit"),
            "target_bytes": tgt.get("bytes"),
            "parts_over_target": press["parts_over_target"],
            "worst_part": press["worst_part"],
            "worst": worst, "aggregate_bytes": total,
            "file_count_status": fc.get("status"), "aggregate_status": agg.get("status"),
            "front_door": membership,
        })

    if as_json:
        json.dump({"constants": const, "surfaces": rows}, sys.stdout, indent=2,
                  sort_keys=True)
        print()
        return 1 if bad else 0

    print(f"constants read from {REVIEWED_SURVIVOR}'s landed .4b1 record: "
          f"{const['section_lines']} lines/section, {const['density']} B/line, "
          f"reviewed content line {const['row_bytes']} B")
    # The two status columns are 14 wide because `inapplicable` is 13 characters and the
    # old 9 ran it into its neighbour -- `externalinapplicableinapplicable`. Cosmetic, and
    # fixed here rather than registered because `.16b2` created the first instance and
    # `-2.4a` created the second, so the report degrades once per reclassification.
    print(f"\n{'SURFACE':<20}{'PARTS':>6}{'TARGET B':>10}{'OVER':>6}{'WORST B':>9}"
          f"{'WORST LINE':>11}{'AGGREGATE':>11}{'FRONT DOOR':>12}{'COUNT':>14}{'AGG':>14}")
    for r in rows:
        print(f"{r['path']:<20}{r['parts']:>6}{r['target_bytes']:>10}"
              f"{r['parts_over_target']:>6}{r['worst']['bytes']:>9}"
              f"{r['worst']['max_line_bytes']:>11}{r['aggregate_bytes']:>11}"
              f"{str(r['front_door']):>12}{str(r['file_count_status']):>14}"
              f"{str(r['aggregate_status']):>14}")
    for r in rows:
        print(f"  {r['path']:<20} part = {r['part_unit']}; worst is {r['worst_part']}")

    unmet = [r["path"] for r in rows if r["file_count_status"] == "unmet"]
    # THE LABEL NAMES THE MODE'S OWN PREDICATE, not one of the two classes it selects.
    # It read "partitioned_canonical surface(s)" from `.4b2b` until `-2.4a`, by which point
    # 2 of the 5 rows were maintained_reference — a report describing its own scope wrongly,
    # in the mode whose whole subject is a declaration drifting from what it declares.
    print(f"\n{len(rows)} surface(s) declaring PARTS (partitioned_canonical, or "
          "maintained_reference with a part selector); per-part limits on all of them, "
          f"file-count UNMET on {len(unmet)}:")
    print("  " + (", ".join(unmet) if unmet else "none"))
    print("A member count is bounded by the operation that REMOVES members. Where that")
    print("operation does not exist the limit is recorded unmet with its owner, never as a")
    print("number — a bound asserted against a mechanism nobody built is the promise")
    print(".4b2's split found docs/tasks/ already carrying.")
    print("Everything over target is transition debt for .5b, not compliance. This mode's")
    print("exit code is DECLARATION health — a drifted number, a missing reason, an")
    print("unresolvable owner — never the repository's compliance, which is .6b/.7's.")
    return 1 if bad else 0


# ---------------------------------------------------------------------------------
# OPERATION-BOUNDED CLASSES (leaf .4b2c)
# ---------------------------------------------------------------------------------
# The three classes whose growth has STOPPED or whose overflow LEAVES by a declared
# operation: rolling_ledger (1), generated_projection (1), archive_terminal (2). They do
# not share a number the way partitioned_canonical's five do -- a ledger is bounded by a
# seal, a projection by regeneration and sharding, a terminal by being sealed already --
# so what they share is a SHAPE, and this mode enforces the shape.
#
# THE SHAPE: every requirement the doctrine names for a class must be ANSWERED by every
# record of that class, with exactly one of four verdicts.
#
#   derived       a number or fact this mode re-derives from the tree
#   reused        a doctrine check that already proves it -- and that is REGISTERED
#   unmet         no operation exists: name the missing operation and a resolving owner
#   inapplicable  the class cannot take this kind of limit, with the reason stated once
#
# SILENCE IS THE BREACH THIS SHAPE EXISTS TO CATCH. .4b2a established that a missing
# verdict is as much a failure as a wrong number ("no fixed aggregate target anywhere in
# the class, and silence is a breach as much as a number is"); here it generalizes,
# because a class with five requirements has five ways to look compliant by omission. The
# answered set must equal the required set EXACTLY -- a missing requirement fails, and so
# does an invented one.
#
# THE REQUIREMENT LIST IS A DECOMPOSITION OF ONE SENTENCE, AND THE SENTENCE IS HELD.
# `required_containment` is hand-written: it splits the doctrine's own Lifecycle-classes
# cell into named parts. That is decision 0033's shadow unless something watches the
# sentence, so each class block stores the cell VERBATIM and this mode re-reads it from
# LIVE_DOCUMENT_SIZE_CONTAINMENT.md and compares. If the doctrine's wording moves, this
# FAILS and a human re-derives the list -- deliberately NOT "the list is whatever the cell
# says today", which would follow a changed contract silently. Same anchor discipline
# .4b2a applied to book/src/SUMMARY.md.
#
# REUSE-BY-NAME IS CHECKED, WHICH IS THE ONE THING THE REUSED CHECKS CANNOT DO FOR
# THEMSELVES. .6a settled that this registry NAMES a check rather than absorbing it, and
# .4b2a reused two doctrines the same way -- but nothing ever asserted that a named id is
# actually in scripts/check_doctrines.sh's registry. A `reused` verdict pointing at an
# unregistered doctrine is DOCTRINE_ENFORCEMENT.md §11's dangling promise wearing a
# composition rule, so the driver's array is parsed and the id must be in it.
OPERATION_CLASSES = ("rolling_ledger", "generated_projection", "archive_terminal")
OPERATION_KIND = "operation_bounded"
DOCTRINE_BODY = "LIVE_DOCUMENT_SIZE_CONTAINMENT.md"
DOCTRINE_DRIVER = "scripts/check_doctrines.sh"
KM_CONF = "knowledge-map/scripts/knowledge_map.conf"
KM_CONF_LOCAL = ".knowledge_map.conf"
LIFECYCLE_ROW_RE = re.compile(r"^\|\s*`([a-z_]+)`\s*\|(.*)\|\s*$")
DRIVER_ID_RE = re.compile(r'^\s*"([A-Z][A-Z0-9-]*)\|')
KM_SCAN_DIRS_RE = re.compile(r"KM_SCAN_DIRS:=([^}\"]*)")
FRONT_MATTER_RE = re.compile(r"\A---\n(.*?)\n---\n", re.S)
ANSWERS_BLOCK_RE = re.compile(r"^answers:(.*?)(?=^\S|\Z)", re.S | re.M)
ANSWERS_ITEM_RE = re.compile(r"^\s+-\s+\S", re.M)
ROW_FACT_RE = re.compile(r"\[([^\]]+)\]\(")
VERDICTS = ("derived", "reused", "unmet", "inapplicable")
# A growth budget cannot appear anywhere in a sealed record: the class takes identity
# bounds, and a sealed unit that could accept one would not be sealed.
GROWTH_KEYS = ("health_target", "ceiling", "milestones", "transaction_quantum")


def doctrine_containment(needed: set[str]) -> dict[str, str]:
    """Each lifecycle class's required-containment cell, read from the doctrine's table.

    Count-floored on a DERIVED floor: every class the registry actually uses must be
    found. A neutered extractor then fails here instead of reporting that no anchor
    drifted -- the vacuous pass DOCTRINE_ENFORCEMENT.md §9 measures.
    """
    out: dict[str, str] = {}
    with open(os.path.join(ROOT, DOCTRINE_BODY), encoding="utf-8") as fh:
        for line in strip_fences(fh.read()).split("\n"):
            m = LIFECYCLE_ROW_RE.match(line)
            if not m:
                continue
            cells = [c.strip() for c in m.group(2).split("|")]
            if len(cells) == 2:
                out[m.group(1)] = cells[1]
    missing = sorted(needed - set(out))
    if missing:
        raise SystemExit(
            f"live-doc-operations: FLOOR: {DOCTRINE_BODY}'s lifecycle table yielded no row "
            f"for {', '.join(missing)} — the anchor extractor is broken, not the repository"
        )
    return out


def registered_doctrines() -> set[str]:
    """The doctrine ids the driver actually runs, parsed from its own DOCTRINES array."""
    ids = {m.group(1) for line in open(os.path.join(ROOT, DOCTRINE_DRIVER), encoding="utf-8")
           for m in [DRIVER_ID_RE.match(line)] if m}
    if not ids:
        raise SystemExit(
            f"live-doc-operations: FLOOR: parsed 0 doctrine ids from {DOCTRINE_DRIVER} — "
            "the registry extractor is broken, not the repository"
        )
    return ids


def _km_scan_dirs() -> list[str]:
    """The fact directories the GENERATOR scans, read from its own config.

    Not a glob typed here: the map's universe is `KM_SCAN_DIRS`, and reading it means a
    third fact directory widens this measurement without an edit. Precedence follows the
    config's own documented order -- a repo-root override wins over the bundle default.
    """
    for conf in (KM_CONF_LOCAL, KM_CONF):
        path = os.path.join(ROOT, conf)
        if not os.path.exists(path):
            continue
        m = KM_SCAN_DIRS_RE.search(open(path, encoding="utf-8").read())
        if m and m.group(1).split():
            return m.group(1).split()
    raise SystemExit(
        f"live-doc-operations: FLOOR: no KM_SCAN_DIRS in {KM_CONF} — the generator's own "
        "scan set is unreadable, so the multiplicand has no universe"
    )


def _answer_key_counts() -> list[int]:
    """`answers:` keys per fact, over the set the generator scans. Count-floored."""
    dirs = _km_scan_dirs()
    counts = []
    for path in tracked():
        if not path.endswith(".md") or not any(path.startswith(d + "/") for d in dirs):
            continue
        fm = FRONT_MATTER_RE.match(open(os.path.join(ROOT, path), encoding="utf-8").read())
        if not fm:
            continue
        block = ANSWERS_BLOCK_RE.search(fm.group(1) + "\n")
        if not block:
            continue
        body = block.group(1)
        n = (len([x for x in body.strip().strip("[]").split(",") if x.strip()])
             if body.strip().startswith("[") else len(ANSWERS_ITEM_RE.findall(body)))
        if n:
            counts.append(n)
    if not counts:
        raise SystemExit(
            "live-doc-operations: FLOOR: 0 facts carry an `answers:` list under "
            f"{' '.join(dirs)} — the front-matter parser is broken, not the repository"
        )
    return sorted(counts)


MULTIPLICAND_MEASURES = {
    "answer_keys_p90": lambda: _percentile(_answer_key_counts(), 0.9),
}


def _row_parts(sel: dict) -> list[dict]:
    """The rows of a generated question index, optionally grouped by the fact they point at.

    A projection's parts are neither files nor heading sections: they are the rows the
    read path scans. Grouping by fact answers the question a budget is actually about --
    what does one card cost the view a session loads -- and the ungrouped rows stay
    available to the caller through the same measurement.

    THE ROWS MAY LIVE IN A SET OF FILES RATHER THAN IN ONE SECTION, and the selector says
    which. When a generated index is bounded by sharding, its front door holds ENTRIES and
    the rows move into the shard set; a selector that only read the section would then
    measure a projection with no parts -- a surface reporting itself perfectly contained
    because its subject moved. `dir` is read in addition to `file`, so both shapes work and
    the small-map case needs no second selector.

    THE ROW PREDICATE IS THE GENERATOR'S OWN GRAMMAR (`- "question" -> [id](path)`), not
    `- `: a shard index entry is also a list item, and admitting it would count navigation
    furniture as content and group it under the shard name instead of the fact.
    """
    rows = []
    files = []
    if sel.get("file"):
        files.append((sel["file"], sel.get("section")))
    for name in sorted(os.listdir(os.path.join(ROOT, sel["dir"]))) \
            if sel.get("dir") and os.path.isdir(os.path.join(ROOT, sel["dir"])) else []:
        if name.endswith(".md"):
            files.append((os.path.join(sel["dir"], name), None))
    for path, section in files:
        inside = section is None
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            for line in strip_fences(fh.read()).split("\n"):
                if line.startswith("## "):
                    inside = section is None or line[3:].strip() == section
                    continue
                if inside and line.startswith('- "'):
                    # A shard renders the link one level down; normalized so a row reads
                    # identically whichever file holds it and groups under the same fact.
                    rows.append(re.sub(r"\]\((?:\.\./)+", "](", line))
    if sel.get("group_by") != "fact":
        return [{"name": r[:60], "lines": 1, "bytes": len(r.encode()) + 1,
                 "max_line_bytes": len(r.encode())} for r in rows]
    groups: dict[str, list[int]] = {}
    for row in rows:
        m = ROW_FACT_RE.search(row)
        if m:
            groups.setdefault(m.group(1), []).append(len(row.encode()))
    return sorted(({"name": k, "lines": len(v), "bytes": sum(w + 1 for w in v),
                    "max_line_bytes": max(v)} for k, v in groups.items()),
                  key=lambda m: m["name"])


def _derive_block_target(blk: dict, k: dict) -> dict:
    """A derived block's health target, re-derived from its own declared contract inputs.

    TWO COST MODELS, and picking the wrong one is the mistake this makes visible. Prose
    costs at the achievable density; a generated index row costs a ROW, which is what
    .4b1 did for docs/TASK_TREE.md's index table and what a root view of one-line
    question keys is. A root view costed at 65 B/line would budget 910 bytes for 14 rows
    that cannot be written in less than 384 each.
    """
    lines = (blk.get("contract_sections", 0) * k["section_lines"]
             + blk.get("fixed_lines", 0)
             + blk.get("per_member_lines", 0) * blk.get("multiplicand", 0))
    if blk.get("cost_model") == "row":
        return {"lines": lines, "bytes": lines * k["row_bytes"]}
    return {"lines": lines, "bytes": _nearest(lines * k["density"], ROUND_BYTES)}


def _derive_debt_ceiling(basis: dict, tgt: dict, row_bytes: int) -> dict:
    """A debt-sized ceiling, RE-DERIVED from its own frozen basis.

    Stronger than the shape check .4b2b gives the same field, and cheaply so: a frozen
    basis is stored data, so re-deriving from it is reproducible on every run and still
    cannot ratchet upward with the live worst part -- which is the whole reason the basis
    is frozen. Per axis, from the worst value ON THAT AXIS, because the widest part and
    the longest part are usually different parts.
    """
    import math

    q = basis.get("quantum_bytes", 0)
    density = tgt["bytes"] / tgt["lines"] if tgt.get("lines") else 1
    return {
        "bytes": _roundup(basis.get("worst_part_bytes", 0) + q, ROUND_BYTES),
        "lines": _roundup(basis.get("worst_part_lines", 0) + math.ceil(q / density),
                          ROUND_LINES),
        "max_line_bytes": _roundup(basis.get("worst_part_max_line_bytes", 0) + row_bytes,
                                   ROUND_MAXLINE),
    }


def _check_derived_block(p: str, name: str, blk: dict, k: dict, out: list) -> None:
    """Re-derive one nested per-part block: target, density, milestones, ceiling."""
    exp = _derive_block_target(blk, k)
    tgt = blk.get("health_target", {})
    for axis in ("lines", "bytes"):
        if tgt.get(axis) != exp[axis]:
            out.append(f"{p} {name}.health_target.{axis} is {tgt.get(axis)!r}, the "
                       f"declared contract inputs give {exp[axis]}")
    if tgt.get("max_line_bytes") != k["row_bytes"]:
        out.append(f"{p} {name}.health_target.max_line_bytes is "
                   f"{tgt.get('max_line_bytes')!r}; the reviewed content line is "
                   f"{k['row_bytes']}")
    if tgt.get("lines"):
        implied = tgt["bytes"] / tgt["lines"]
        if abs(implied - blk.get("implied_density_bytes_per_line", -1)) > 0.05:
            out.append(f"{p} {name} declares implied density "
                       f"{blk.get('implied_density_bytes_per_line')}, arithmetic gives "
                       f"{implied:.1f}")
    if blk.get("milestones") != "inapplicable":
        out.append(f"{p} {name}.milestones is {blk.get('milestones')!r}; these classes "
                   "are relieved by an OPERATION (seal, shard) and never by stopping an "
                   "append, so the milestone pair takes 'inapplicable' with the class "
                   "block's reason")
    # A MEASURED MULTIPLICAND IS RE-MEASURED, never trusted from the declaration -- the
    # repair .4b1's fitted input earned, applied to the statistic rather than banning it.
    if blk.get("multiplicand_source") == "measured":
        measure = MULTIPLICAND_MEASURES.get(blk.get("multiplicand_measure"))
        if measure is None:
            out.append(f"{p} {name} declares multiplicand_measure "
                       f"{blk.get('multiplicand_measure')!r}, which names no measurement "
                       f"this mode can re-run (known: {', '.join(MULTIPLICAND_MEASURES)})")
        else:
            got = measure()
            if got != blk.get("multiplicand"):
                out.append(f"{p} {name} declares multiplicand {blk.get('multiplicand')!r}, "
                           f"the tree now measures {got}")
    elif blk.get("multiplicand", 0):
        out.append(f"{p} {name} declares a nonzero multiplicand with source "
                   f"{blk.get('multiplicand_source')!r}; expected 'measured' or 'contract'")

    ceil_ = blk.get("ceiling", {})
    if blk.get("debt_sized_ceiling"):
        basis = blk.get("ceiling_basis", {})
        if not basis.get("frozen_at"):
            out.append(f"{p} {name}'s debt-sized ceiling names no frozen_at date — an "
                       "unfrozen debt ceiling ratchets upward with the surface it is "
                       "meant to quarantine")
        if basis.get("worst_part_bytes", 0) < tgt.get("bytes", 0):
            out.append(f"{p} {name} declares a debt-sized ceiling whose frozen basis "
                       f"{basis.get('worst_part_bytes')!r} is not above the health "
                       "target — then it is not debt")
        exp_c = _derive_debt_ceiling(basis, tgt or {"lines": 1, "bytes": 1}, k["row_bytes"])
        for axis in AXES:
            if ceil_.get(axis) != exp_c[axis]:
                out.append(f"{p} {name}.ceiling.{axis} is {ceil_.get(axis)!r}; the frozen "
                           f"basis re-derives {exp_c[axis]}")
    else:
        exp_b = _roundup(tgt.get("bytes", 0) + k["section_lines"] * k["density"], ROUND_BYTES)
        exp_l = _roundup(tgt.get("lines", 0) + k["section_lines"], ROUND_LINES)
        for axis, got, want in (("bytes", ceil_.get("bytes"), exp_b),
                                ("lines", ceil_.get("lines"), exp_l),
                                ("max_line_bytes", ceil_.get("max_line_bytes"),
                                 2 * k["row_bytes"])):
            if got != want:
                out.append(f"{p} {name}.ceiling.{axis} is {got!r}; target + one contract "
                           f"section gives {want}")
    for axis, unit in (("lines", ROUND_LINES), ("bytes", ROUND_BYTES),
                       ("max_line_bytes", ROUND_MAXLINE)):
        if ceil_.get(axis, 0) % unit:
            out.append(f"{p} {name}.ceiling.{axis} {ceil_.get(axis)} is not a multiple of "
                       f"the rounding unit {unit}")
        if ceil_.get(axis, 0) < tgt.get(axis, 0):
            out.append(f"{p} {name}.ceiling.{axis} is below its health target — a ceiling "
                       "is a quarantine boundary above the target")


def _has_growth_key(node) -> str | None:
    """The first growth-budget key anywhere inside a record, or None."""
    if isinstance(node, dict):
        for key, value in node.items():
            if key in GROWTH_KEYS:
                return key
            found = _has_growth_key(value)
            if found:
                return found
    elif isinstance(node, list):
        for item in node:
            found = _has_growth_key(item)
            if found:
                return found
    return None


def operations_report(surfaces: dict, as_json: bool) -> int:
    """Re-derive every number and verdict the three operation-bounded classes declare."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    records = [r for r in reg.get("surfaces", []) if r["lifecycle"] in OPERATION_CLASSES]
    if not records:
        print("live-doc-operations: FLOOR: 0 records in the three operation-bounded "
              "classes — the registry read is broken, not the repository", file=sys.stderr)
        return 1

    const, notes = reviewed_constants(reg)
    anchors = doctrine_containment({r["lifecycle"] for r in records})
    driver_ids = registered_doctrines()
    ids, task_files = task_leaf_ids()
    tiers, _, _ = read_tiers(surfaces)
    policies = reg.get("class_limits", {})

    # CLASS BLOCKS FIRST: the requirement list, the anchor it decomposes, and a reason for
    # every 'inapplicable' verdict the class itself declares.
    required: dict[str, list[str]] = {}
    for cls in sorted({r["lifecycle"] for r in records}):
        policy = policies.get(cls)
        if not policy:
            notes.append(f"class_limits.{cls} is absent — the requirement list and the "
                         "class's inapplicability reasons are declared ONCE, not once "
                         "per surface")
            continue
        req = policy.get("required_containment")
        if not isinstance(req, list) or not req:
            notes.append(f"class_limits.{cls}.required_containment is {req!r} — an empty "
                         "requirement list makes every record pass vacuously, which is "
                         "the failure DOCTRINE_ENFORCEMENT.md §9 measures")
            continue
        required[cls] = req
        if policy.get("required_containment_anchor") != anchors[cls]:
            notes.append(
                f"class_limits.{cls}.required_containment_anchor has drifted from "
                f"{DOCTRINE_BODY}'s own cell.\n"
                f"    declared: {policy.get('required_containment_anchor')!r}\n"
                f"    doctrine: {anchors[cls]!r}\n"
                "    The list above decomposes that sentence; re-derive it by hand.")
        for key, value in sorted(policy.items()):
            if value == "inapplicable" and not policy.get(f"{key}_reason"):
                notes.append(f"class_limits.{cls}.{key} is 'inapplicable' with no "
                             f"{key}_reason — a verdict is a statement, not an omission")

    bad = 1 if notes else 0
    for note in notes:
        print(f"live-doc-operations: FAIL: {note}", file=sys.stderr)
    if not const:
        return 1

    rows = []
    for rec in sorted(records, key=lambda r: r["path"]):
        p, cls, lim = rec["path"], rec["lifecycle"], rec.get("limits")
        fails: list[str] = []
        derived_blocks: list[str] = []
        if not lim:
            print(f"live-doc-operations: FAIL: {cls} {p} carries no limits block — a "
                  "record with no limit is UNMEASURED, never compliant", file=sys.stderr)
            bad = 1
            continue
        if lim.get("kind") != OPERATION_KIND:
            print(f"live-doc-operations: FAIL: {p} declares limits.kind "
                  f"{lim.get('kind')!r}; the operation-bounded classes take "
                  f"{OPERATION_KIND!r}", file=sys.stderr)
            bad = 1
            continue

        # THE ANSWERED SET MUST EQUAL THE REQUIRED SET EXACTLY.
        answers = lim.get("containment", {})
        req = required.get(cls, [])
        for missing in sorted(set(req) - set(answers)):
            fails.append(f"{p} does not answer the {cls} requirement {missing!r} — "
                         "silence is a breach as much as a wrong number is")
        for extra in sorted(set(answers) - set(req)):
            fails.append(f"{p} answers {extra!r}, which class_limits.{cls} does not "
                         "require — an unlisted requirement is a limit nobody reviewed")

        for name in req:
            blk = answers.get(name)
            if not isinstance(blk, dict):
                continue
            status = blk.get("status")
            if status not in VERDICTS:
                fails.append(f"{p} {name}.status is {status!r}; expected one of "
                             f"{', '.join(VERDICTS)}")
                continue
            if status == "unmet":
                if not blk.get("bounding_operation"):
                    fails.append(f"{p} {name} is unmet and names no bounding_operation — "
                                 "'unbounded' is a finding only when the missing "
                                 "operation is named")
                if blk.get("owner") not in ids:
                    fails.append(f"{p} {name} defers to owner {blk.get('owner')!r}, which "
                                 f"resolves against no node in {task_files} task file(s)")
            elif status == "reused":
                if blk.get("check") not in driver_ids:
                    fails.append(f"{p} {name} reuses {blk.get('check')!r}, which is not "
                                 f"registered in {DOCTRINE_DRIVER} — reuse-by-name is a "
                                 "dangling promise unless the named check actually runs")
                if not blk.get("why_no_new_check"):
                    fails.append(f"{p} {name} reuses a check and states no "
                                 "why_no_new_check — composition is a decision, not a "
                                 "shortcut")
            elif status == "derived":
                if not blk.get("derivation"):
                    fails.append(f"{p} {name} is derived and states no derivation")
            elif not policies.get(cls, {}).get(f"{name}_reason") and not blk.get("reason"):
                fails.append(f"{p} {name} is inapplicable with no reason, in the record "
                             f"or in class_limits.{cls}")

            for sub, node in sorted(blk.items()):
                if isinstance(node, dict) and node.get("cost_model"):
                    _check_derived_block(p, f"{name}.{sub}", node, const, fails)
                    derived_blocks.append(f"{name}.{sub}")

            # THE TWO REQUIREMENTS NOTHING CHECKED BEFORE THIS LEAF.
            if name == "retention_owner" and status == "derived":
                section = blk.get("section")
                body = _section_body(p, section) if section else None
                if not body:
                    fails.append(f"{p} declares its retention contract in a "
                                 f"`## {section}` section, which is absent or empty in "
                                 "the descriptor — ARCHIVE-RETRIEVAL proves the object is "
                                 "there, never that a contract says who keeps it")
            if name == "bootstrap_read_exclusion" and status == "derived":
                tier = tiers.get(surface_key(p, surfaces) or p)
                if tier in MANDATORY_IN_FULL:
                    fails.append(f"{p} is an archive_terminal named in read tier {tier!r} "
                                 "— the class's own containment excludes it from "
                                 "mandatory bootstrap reads")

        # A SEALED RECORD MAY NOT CARRY A GROWTH BUDGET ANYWHERE.
        if cls == "archive_terminal":
            if lim.get("growth_limits") != "inapplicable":
                fails.append(f"{p} declares growth_limits {lim.get('growth_limits')!r}; "
                             "archive_terminal takes identity bounds and records the "
                             "growth verdict as 'inapplicable' rather than omitting it")
            found = _has_growth_key(lim)
            if found:
                fails.append(f"{p} carries a {found!r} budget; a sealed unit that could "
                             "accept a growth budget would not be sealed")

        parts = _measure_parts(lim) if lim.get("part_selector") else []
        if lim.get("part_selector") and not parts:
            print(f"live-doc-operations: FLOOR: {p}'s part selector matched 0 parts — the "
                  "selector is broken, not the repository", file=sys.stderr)
            return 1

        for note in fails:
            print(f"live-doc-operations: FAIL: {note}", file=sys.stderr)
        if fails:
            bad = 1

        tgt = next((n.get("health_target", {}) for blk in answers.values()
                    if isinstance(blk, dict)
                    for n in blk.values()
                    if isinstance(n, dict) and n.get("cost_model")), {})
        verdicts = {v: sum(1 for n in req
                           if isinstance(answers.get(n), dict)
                           and answers[n].get("status") == v) for v in VERDICTS}
        # ONE per-part predicate, shared with --partitions and --debt since .5b.
        press = part_pressure(parts, tgt.get("bytes", 0))
        rows.append({
            "path": p, "lifecycle": cls, "requirements": len(req), "verdicts": verdicts,
            "derived_blocks": sorted(derived_blocks),
            "part_unit": lim.get("part_unit"), "parts": press["parts"],
            "target_bytes": tgt.get("bytes"),
            "parts_over_target": press["parts_over_target"],
            "worst_part": press["worst_part"],
            "worst": {axis: max((m[axis] for m in parts), default=0) for axis in AXES},
            "aggregate_bytes": surfaces[p]["bytes"],
            "unmet": sorted(n for n in req if isinstance(answers.get(n), dict)
                            and answers[n].get("status") == "unmet"),
        })

    if as_json:
        json.dump({"constants": const, "required": required, "surfaces": rows},
                  sys.stdout, indent=2, sort_keys=True)
        print()
        return 1 if bad else 0

    print(f"anchors read from {DOCTRINE_BODY}'s lifecycle table; {len(driver_ids)} "
          f"doctrine ids read from {DOCTRINE_DRIVER}; constants from "
          f"{REVIEWED_SURVIVOR}'s landed .4b1 record")
    print(f"\n{'SURFACE':<44}{'REQ':>4}{'DER':>4}{'REU':>4}{'UNM':>4}{'INA':>4}"
          f"{'PARTS':>7}{'TARGET B':>10}{'OVER':>6}{'WORST B':>9}{'AGGREGATE':>11}")
    for r in rows:
        v, dash = r["verdicts"], "—"
        cells = ((f"{r['parts']:>7}", f"{r['target_bytes']:>10}",
                  f"{r['parts_over_target']:>6}", f"{r['worst']['bytes']:>9}")
                 if r["part_unit"] else
                 (f"{dash:>7}", f"{dash:>10}", f"{dash:>6}", f"{dash:>9}"))
        print(f"{r['path']:<44}{r['requirements']:>4}{v['derived']:>4}{v['reused']:>4}"
              f"{v['unmet']:>4}{v['inapplicable']:>4}" + "".join(cells)
              + f"{r['aggregate_bytes']:>11}")
    for r in rows:
        if r["part_unit"]:
            print(f"  {r['path']:<44} part = {r['part_unit']}; worst is {r['worst_part']}")
    print()
    # THE ARITHMETIC RAN, AND THE REPORT SAYS SO. A requirement can be `unmet` in its
    # EXTENT while its UNIT is fully derived -- both surfaces below are exactly that --
    # so a verdict tally alone would read as "nothing was re-derived here" and hide the
    # numbers this leaf actually mints.
    for r in rows:
        if r["derived_blocks"]:
            print(f"  {r['path']:<44} re-derived: {', '.join(r['derived_blocks'])}")
    print()
    for r in rows:
        if r["unmet"]:
            print(f"  {r['path']:<44} UNMET: {', '.join(r['unmet'])}")
    total_unmet = sum(len(r["unmet"]) for r in rows)
    print(f"\n{len(rows)} operation-bounded surface(s) across "
          f"{len({r['lifecycle'] for r in rows})} class(es); {total_unmet} requirement(s) "
          "recorded UNMET with a named operation and a resolving owner.")
    print("An UNMET requirement is a finding, not a deferral: it says the bound cannot be")
    print("derived because the operation that would bound it does not exist yet. A number")
    print("minted there would be a bound asserted against a mechanism nobody built.")
    print("Everything over target is transition debt for .5b, not compliance. This mode's")
    print("exit code is DECLARATION health — a drifted number, a drifted anchor, an")
    print("unregistered reused check, an unresolvable owner — never the repository's")
    print("compliance with its own limits, which is .6b/.7's.")
    return 1 if bad else 0


def _section_body(path: str, section: str) -> str:
    """The body of one top-level `##` section of a tracked file, or '' if absent."""
    body, inside = [], False
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        for line in strip_fences(fh.read()).split("\n"):
            if line.startswith("## "):
                inside = line[3:].strip() == section
                continue
            if inside:
                body.append(line)
    return "\n".join(body).strip()


def _measure_parts(lim: dict) -> list[dict]:
    """One part list, dispatched on the selector kind the record declares."""
    sel = lim["part_selector"]
    return _row_parts(sel) if sel.get("kind") == "rows" else _parts(sel)


# ---------------------------------------------------------------------------------
# THE TRANSACTION QUANTUM (leaf .4b)
# ---------------------------------------------------------------------------------
# The doctrine sets the warning milestone by a rule, not by a fraction: it "must leave
# enough capacity for the largest normal update plus the rollover transaction", and it
# sets the enforcement ceiling with "only transaction-sized headroom". Both clauses name
# the SAME quantity -- one ordinary update to this surface -- so it is measured once here
# and used on both sides of the health target.
#
# MEASURED IN BYTES, NEVER IN LINES, and that is a finding rather than a preference.
# docs/TASK_TREE.md's row contract makes one whole task tree ONE LINE, so its line-delta
# distribution reports a median update of 1 line where the real update is several KB. A
# line is not a unit on a surface whose structure does not make it one -- the same lesson
# .3 learned on the maximum-content-line axis, reappearing in the update measure.
#
# ONE `git log` PASS, NOT ONE PROCESS PER COMMIT. `--raw` prints the blob OIDs on both
# sides of every change, and `cat-file --batch-check` sizes them all in a single process,
# so a collection with 540 touching commits costs two subprocesses rather than a thousand.
#
# THE STATISTIC IS p90, AND max IS DISQUALIFIED BY MEASUREMENT RATHER THAN BY TASTE.
# MEMORY.md's largest positive delta is 6,770 B against a contract that allows the whole
# file 6,144 -- an audit or a re-layering, which is precisely the transaction the rollover
# milestone exists to trigger, not an "ordinary append". Deriving headroom from it would
# make the warning negative. p90 keeps the tail visible (it is reported beside the figure)
# without letting one migration commit dictate a milestone forever.
RENAME_SAFE = "--no-renames"  # --follow cannot be combined with --raw over a directory


def _percentile(sorted_vals: list[int], q: float) -> int:
    """Nearest-rank percentile. Deterministic, no numpy, exact on the observed set."""
    if not sorted_vals:
        return 0
    import math

    idx = min(len(sorted_vals) - 1, max(0, math.ceil(q * len(sorted_vals)) - 1))
    return sorted_vals[idx]


def _percentile_floor(q: float) -> int:
    """The smallest sample size at which this estimator's q-percentile can differ from the max.

    A PERCENTILE BELOW THIS IS A MAXIMUM WEARING A PERCENTILE'S NAME, and that is a property of
    the estimator rather than of the data: nearest-rank picks index `ceil(q*n)-1`, which is the
    last index for every n small enough that `ceil(q*n) == n`. For q=0.9 the answer is 10 --
    at n=9 the index is 8, the ninth of nine.

    It matters because the registry FREEZES a p90 as a surface's "largest normal update": a
    figure pinned from a young surface pins an outlier and can never be raised again. Measured
    at `-3.46a`: 19 of 40 surfaces sit below this floor, and ZERO of the 21 above it have
    p90 == max, so the degeneracy this marks is entirely explained by sample size and never by
    a tie in the data.

    Derived by search rather than by a closed form, so the answer follows THIS implementation
    and cannot drift from it if `_percentile` changes.
    """
    import math

    n = 1
    while n < 1000:
        if math.ceil(q * n) - 1 < n - 1:
            return n
        n += 1
    return n


def update_profile(path: str) -> dict:
    """Per-commit NET byte delta for one surface, over its whole tracked history.

    A SINGLETON'S CREATION IS NOT AN UPDATE TO IT, and dropping it is not tidying: with
    the creation commit in, every surface written once and never edited reports a
    "typical update" equal to its entire contents -- knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md
    would claim an 11,299 B ordinary update, which is the whole file. A COLLECTION keeps
    every commit, because adding a member (a new decision record, a new fact card) IS that
    collection's ordinary update rather than its creation.

    The cost is stated rather than hidden: 8 singletons then have ZERO measured updates,
    and a surface with no measurement is declared unmeasured in the registry -- never
    silently given a number.
    """
    out = sh("git", "log", "--format=C %H", "--raw", "--no-abbrev", RENAME_SAFE,
             "HEAD", "--", path)
    commits: list[list[tuple[str, str]]] = []
    for line in out.splitlines():
        if line.startswith("C "):
            commits.append([])
        elif line.startswith(":") and commits:
            f = line.split()
            if len(f) >= 4:
                commits[-1].append((f[2], f[3]))

    is_collection = path.endswith("/")
    if not is_collection and commits:
        oldest = commits[-1]  # git log is newest-first
        if oldest and all(set(old) == {"0"} for old, _ in oldest):
            commits.pop()

    oids = {s for ch in commits for pair in ch for s in pair if set(s) != {"0"}}
    sizes: dict[str, int] = {}
    if oids:
        proc = subprocess.run(
            ["git", "cat-file", "--batch-check"], cwd=ROOT, check=True,
            input="\n".join(sorted(oids)) + "\n", capture_output=True, text=True,
        )
        for line in proc.stdout.splitlines():
            f = line.split()
            if len(f) >= 3 and f[1] == "blob":
                sizes[f[0]] = int(f[2])

    deltas = [sum(sizes.get(new, 0) - sizes.get(old, 0) for old, new in ch) for ch in commits]
    growth = sorted(d for d in deltas if d > 0)
    floor = _percentile_floor(0.9)
    return {
        "commits": len(deltas),
        "growth_commits": len(growth),
        "max": _percentile(growth, 1.0),
        "p90": _percentile(growth, 0.9),
        "median": _percentile(growth, 0.5),
        # DEGENERATE means the p90 above IS the max, by construction rather than by data.
        # Carried in the record so a consumer that FREEZES this number cannot quote it as
        # "the largest normal update" without the caveat travelling with it (`-3.46a`).
        "p90_sample_floor": floor,
        "p90_degenerate": bool(growth) and len(growth) < floor,
    }


def update_profile_report(surfaces: dict, as_json: bool) -> int:
    """Every surface's ordinary-update size, measured from this repository's own history."""
    prof = {name: update_profile(name) for name in sorted(surfaces)}
    if as_json:
        json.dump(prof, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0
    print(f"{'SURFACE':<44}{'COMMITS':>9}{'GROWTH':>8}{'MEDIAN':>9}{'p90':>9}{'MAX':>9}"
          f"{'MAX/p90':>9}")
    for name, p in prof.items():
        ratio = (p["max"] / p["p90"]) if p["p90"] else 0.0
        print(f"{name:<44}{p['commits']:>9}{p['growth_commits']:>8}{p['median']:>9}"
              f"{p['p90']:>9}{p['max']:>9}{ratio:>9.1f}"
              f"{'  p90=MAX by construction' if p['p90_degenerate'] else ''}")
    total = sum(p["commits"] for p in prof.values())
    if total < len(surfaces):
        print(f"live-doc-updates: FLOOR: {total} post-creation commits across "
              f"{len(surfaces)} surfaces — the history walk is broken, not the repository",
              file=sys.stderr)
        return 1
    unmeasured = [n for n, p in prof.items() if not p["growth_commits"]]
    print(f"\n{len(prof)} surfaces, {total} post-creation commits. Net byte delta per")
    print("commit; growth commits only (a commit that shrinks a surface adds no pressure),")
    print("and a singleton's creation commit excluded — it is not an update to the file.")
    print("p90 is the declared transaction quantum: max is the migration tail, and on")
    print("MEMORY.md it exceeds the whole file's byte cap, so it is not an ordinary update.")
    floor = _percentile_floor(0.9)
    degen = [n for n, p in prof.items() if p["p90_degenerate"]]
    below = [n for n, p in prof.items() if p["growth_commits"] < floor]
    print(f"BELOW THE p90 SAMPLE FLOOR OF {floor}: {len(below)} surface(s) = {len(degen)} MARKED "
          f"`p90=MAX by construction` + {len(below) - len(degen)} with no measurement at all.")
    print(f"Nearest-rank picks index ceil(0.9*n)-1, which IS the last index for every n < "
          f"{floor}, for ANY data,")
    print("so a marked p90 is a maximum wearing a percentile's name. The two states are kept")
    print("apart deliberately: an unmeasured surface is declared unmeasured (line below), while")
    print("a marked one HAS a number that a record may freeze — and freezing it pins an outlier")
    print("that can never be raised again. Name it a max, or measure more (`-3.46a`).")
    print(f"never updated since creation: {len(unmeasured)}"
          + (f" — {', '.join(unmeasured)}" if unmeasured else "")
          + "  (declared unmeasured, never given a number)")
    return 0


def census_report(surfaces: dict, members: dict, nav: list,
                  hard: int, soft: int, as_json: bool) -> int:
    """The governed census: every surface, all five axes, deterministically.

    DELIBERATELY NOT A GATE, and absent from scripts/check_doctrines.sh. It reports; it
    does not adjudicate. The breaches it prints are INPUT to .5 (pinned transition debt)
    and .6b/.7 (the registry and its checker) -- exactly the boundary TOOLBOX.md already
    draws for book_prose_census.py. So the exit code reports INSTRUMENT health (a broken
    floor, a broken extractor), never the repository's compliance: a census that failed
    whenever it found something would be unrunnable on the day it is most needed.
    """
    tier_of, unmatched, tier_counts = read_tiers(surfaces)
    hops = reach_hops(surfaces, nav)

    rows = {}
    for name, s in surfaces.items():
        if s["kind"] == "collection":
            per = sorted(((measure(m)["bytes"], m) for m in members[name]), reverse=True)
            worst_bytes, worst_member = per[0]
            over_hard = [m for b, m in per if b > hard]
            over_soft = [m for b, m in per if b > soft]
        else:
            worst_bytes, worst_member = s["bytes"], name
            over_hard = [name] if worst_bytes > hard else []
            over_soft = [name] if worst_bytes > soft else []
        tier = tier_of.get(name, "subject")
        rows[name] = {
            "kind": s["kind"],
            "files": s.get("files", 1),
            "lines": s["lines"],
            "bytes": s["bytes"],
            "max_line_bytes": s["max_line_bytes"],
            # The read path, per surface. For a COLLECTION the unit is the member: an
            # aggregate is never read in one go, so the worst single read is what a
            # reader actually pays and the aggregate belongs to the fourth axis.
            "read_unit_bytes": worst_bytes,
            "read_unit": worst_member,
            "single_read_refused": worst_bytes > hard,
            "single_read_truncated": worst_bytes > soft,
            "members_over_hard": len(over_hard),
            "members_over_soft": len(over_soft),
            "tier": tier,
            "hops_from_entrypoint": hops.get(name),
            "mandatory_in_full": tier in MANDATORY_IN_FULL,
            "read_path_breach": tier in MANDATORY_IN_FULL and worst_bytes > soft,
        }

    breaches = sorted(n for n, r in rows.items() if r["read_path_breach"])
    refused = sorted(n for n, r in rows.items() if r["single_read_refused"])
    truncated = sorted(n for n, r in rows.items()
                       if r["single_read_truncated"] and not r["single_read_refused"])
    unreachable = sorted(n for n, r in rows.items() if r["hops_from_entrypoint"] is None)

    if as_json:
        json.dump(
            {
                "read_limit_bytes": hard,
                "truncate_limit_bytes": soft,
                "truncate_limit_calibration": {
                    "observed_bytes": OBSERVED_TRUNCATION_BYTES,
                    "observed_tokens": OBSERVED_TRUNCATION_TOKENS,
                    "token_cap": READ_TOKEN_CAP,
                    "samples": 1,
                },
                "surfaces": dict(sorted(rows.items())),
                "read_path_breaches": breaches,
                "single_read_refused": refused,
                "single_read_truncated": truncated,
                "unreachable_from_entrypoint": unreachable,
                "tier_source": BOOTSTRAP_CONTRACT,
                "tier_tokens_matched": dict(sorted(tier_counts.items())),
                "tier_tokens_unmatched": [list(t) for t in unmatched],
            },
            sys.stdout,
            indent=2,
            sort_keys=True,
        )
        print()
        return 0

    print(f"{'SURFACE':<44}{'TIER':>11}{'FILES':>6}{'LINES':>8}{'BYTES':>10}"
          f"{'MAXLINE':>9}{'READ':>10}{'1-READ':>10}{'HOPS':>6}")
    for name, r in sorted(rows.items(), key=lambda kv: -kv[1]["read_unit_bytes"]):
        hop = "-" if r["hops_from_entrypoint"] is None else str(r["hops_from_entrypoint"])
        verdict = ("REFUSED" if r["single_read_refused"]
                   else "truncated" if r["single_read_truncated"] else "ok")
        print(
            f"{name:<44}{r['tier']:>11}{r['files']:>6}{r['lines']:>8}{r['bytes']:>10}"
            f"{r['max_line_bytes']:>9}{r['read_unit_bytes']:>10}{verdict:>10}{hop:>6}"
        )

    agg = sum(r["bytes"] for r in rows.values())
    print(f"\naxes 1-4: {len(rows)} surfaces, {sum(r['files'] for r in rows.values())} files, "
          f"{sum(r['lines'] for r in rows.values())} lines, {agg} bytes, "
          f"worst content line {max(r['max_line_bytes'] for r in rows.values())} B")
    print(f"axis 5 (read path): hard refusal > {hard} B (observed, exact) | "
          f"truncation > {soft} B (estimated from {OBSERVED_TRUNCATION_TOKENS} tokens at "
          f"{OBSERVED_TRUNCATION_BYTES} B, cap {READ_TOKEN_CAP}; 1 sample)")
    print(f"tiers derived from {BOOTSTRAP_CONTRACT}: "
          f"{', '.join(f'{k}={v}' for k, v in sorted(tier_counts.items())) or 'none'}"
          f"  (mandatory in full: {', '.join(MANDATORY_IN_FULL)})")
    print(f"  REFUSED whole-file: {len(refused)}" + (f" — {', '.join(refused)}" if refused else ""))
    print(f"  TRUNCATED whole-file (under the byte ceiling, over the token ceiling): "
          f"{len(truncated)}" + (f" — {', '.join(truncated)}" if truncated else ""))
    print(f"  unreachable from {ENTRYPOINT}: {len(unreachable)}"
          + (f" — {', '.join(unreachable)}" if unreachable else ""))
    # THE BOUND THE PER-FILE AXIS NEVER SUMMED TO (leaf `-4.62`). A surface can be individually
    # openable while the SET a session must read every time is far past the budget that was
    # derived for it — and the compaction hook charges that set once per cycle, not once per
    # session (`0049` §(a)), so the ratio understates the cost.
    budget, bset = tier_budget_bytes(), tier_budget_set()
    sizes = {p: os.path.getsize(os.path.join(ROOT, p)) for p in bset}
    tier_total = sum(sizes.values())
    share = tier_total / budget * 100 if budget else 0
    print(f"  TIER-1 READ BUDGET ({TIER_BUDGET_RECORD.split('/')[-1].split('-')[0]}, parsed): "
          f"{tier_total} B against {budget} B = {share:.1f} %"
          + ("  — OVER" if tier_total > budget else "  — within"))
    for p, b in sorted(sizes.items(), key=lambda kv: -kv[1]):
        print(f"      {p:<34}{b:>9} B  {b / budget * 100:5.1f} % of budget")
    # THE TWO SETS, SIDE BY SIDE, because substituting one for the other is what produced this
    # leg's first (wrong) number. Reported rather than reconciled: they differ on purpose.
    table = {n for n, r in rows.items() if r["tier"] == "tier1"}
    only_budget, only_table = sorted(set(bset) - table), sorted(table - set(bset))
    print(f"      the BUDGET's set ({len(bset)}) is not the Tier-1 TABLE's ({len(table)}): "
          f"budget-only {only_budget or 'none'}; table-only {only_table or 'none'}")
    print("      table-only members are read in PART (rule sections), so the figure above is a "
          "LOWER bound on what a session actually reads.")
    print(f"  READ-PATH BREACHES (mandatory in full AND not readable in one read): {len(breaches)}")
    for name in breaches:
        r = rows[name]
        detail = (f"{r['members_over_soft']} of {r['files']} members over the truncation "
                  f"ceiling, {r['members_over_hard']} refused outright"
                  if r["kind"] == "collection"
                  else f"{r['read_unit_bytes']} B, "
                       f"{'refused' if r['single_read_refused'] else 'truncated'}")
        print(f"    {name} [{r['tier']}] — {detail}")
    if unmatched:
        # Printed, never silently dropped. Most are correct by design -- Tier 3 names
        # `git log`, `src/`, `tests/` -- but a token that SHOULD have matched and did not
        # is how a tier silently empties, so the reader gets the list rather than a count.
        print(f"  tier tokens naming no live-document surface: {len(unmatched)} "
              f"(expected: the contract also routes non-document surfaces)")
        for tier, token in unmatched:
            print(f"    {tier}: {token}")
    return 0


def state_report(sid_or_path: str, assume_quantum: int | None, as_json: bool) -> int:
    """One surface's compliance state, EVERY axis printed, from the functions the gate calls.

    WHY THIS MODE EXISTS, and it is a defect this repository committed rather than a
    convenience. `-3.8b` published *"correcting the quantum discharges this debt"*, derived by
    reconstructing the milestone comparison in prose arithmetic over TWO axes. The record's
    state is decided by `compliance_state()`, which takes the WORST of THREE -- and the third,
    `max_line_bytes`, was the one that held the surface at `warning`. The claim was false and
    would have deleted a record leg `C2` still requires (`-3.54`).

    `0047` prefers REMOVING THE NEED over watching harder, and a prose predicate over the
    claim is refused three times already (`0075`, `0071` §(c), `-3.42`) -- so the treatment is
    neither a gate nor a reminder: it is making the real predicate trivially callable, for the
    hypothetical as well as for today. THREE landed acceptances (`-3.47`, `-3.52`, `-3.55`)
    already require the verdict to be *"called directly and quoted"*; until now nothing made
    that cheaper than reconstructing it.

    IT RE-IMPLEMENTS NOTHING (`feedback_full_factorization`). The verdict is
    `check_live_doc_containment.compliance_state` -- imported lazily, since that module imports
    this one -- and the per-axis detail is `milestone_state` / `part_state`. A fork here would
    reproduce the very defect the mode exists to remove.

    EVERY AXIS IS PRINTED, WHICH IS THE MECHANISM. The failure was not a miscalculation; it
    was an axis never brought into view. A reader of this output cannot miss one.

    NOT A GATE: any state exits 0. A floor -- unknown surface, no limits block, an empty axis
    set -- exits 2, distinct from a breach, per this repository's exit-code convention.
    """
    import copy
    from importlib import import_module

    path = os.path.join(ROOT, REGISTRY)
    with open(path, encoding="utf-8") as fh:
        reg = json.load(fh)
    records = reg.get("surfaces", [])
    if not records:
        print("live-doc-state: FLOOR: the registry declares no surfaces", file=sys.stderr)
        return 2

    hits = [r for r in records
            if r.get("surface_id") == sid_or_path or r.get("path") == sid_or_path]
    if len(hits) != 1:
        print(f"live-doc-state: FLOOR: {sid_or_path!r} matches {len(hits)} record(s); "
              f"name a surface_id or a path", file=sys.stderr)
        return 2
    rec = hits[0]
    lim = rec.get("limits")
    if not lim:
        print(f"live-doc-state: FLOOR: {rec['surface_id']} declares no limits — "
              f"a record with no limit is UNMEASURED, never compliant", file=sys.stderr)
        return 2

    C = import_module("check_live_doc_containment")
    sid = rec["surface_id"]

    def verdict(limits: dict) -> tuple[str, str | None, dict]:
        dim, state = C.compliance_state(rec, limits, sid)
        per: dict[str, str] = {}
        if dim == "aggregate_axes":
            per = milestone_state(C.measure_surface(rec["path"], sid), limits)[1]
        elif dim == "per_part":
            st = per_part_state(rec["path"], limits)
            if st is not None:
                per = part_state(st, st["target"], st["ceiling"])[1]
        return dim, state, per

    dim, state, per = verdict(lim)
    # THE FLOOR IS SCOPED TO A CONTRADICTION, NOT TO AN ABSENCE, and it was NARROWED on its
    # own first run across the population. `compliance_state` documents `(dim, None)` as a
    # legitimate *not computed* -- `navigation` by design, and a per-part block declaring no
    # numeric target -- which is 5 of 40 live records. A floor on `not per` fired on all five
    # for being CORRECT, which is the cry-wolf rate that got `frontier_integrity.py`'s fifth
    # assertion dropped. What is genuinely broken is a verdict WITH no axes behind it.
    if state is not None and dim in ("aggregate_axes", "per_part") and not per:
        print(f"live-doc-state: FLOOR: {sid} returned state {state!r} on dimension {dim!r} "
              f"with NO per-axis verdict behind it — the measurement is broken, not the "
              f"surface", file=sys.stderr)
        return 2

    out = {"surface_id": sid, "path": rec["path"], "dimension": dim,
           "state": state, "axes": per, "hypothetical": None}

    hyp = None
    if assume_quantum is not None:
        tgt = lim.get("health_target") or {}
        dens = lim.get("implied_density_bytes_per_line")
        if dim != "aggregate_axes" or not tgt.get("bytes") or not dens:
            print(f"live-doc-state: FLOOR: --assume-quantum needs an aggregate_axes record "
                  f"with a byte target and an implied density; {sid} has neither",
                  file=sys.stderr)
            return 2
        lim2 = copy.deepcopy(lim)
        # THE HYPOTHETICAL USES THE ASSERTION'S OWN ARITHMETIC (`-3.59`). It computed its
        # own until then, and the number it printed was the one an author would DECLARE —
        # so a divergence here does not mislead a reader, it lands a failing registry.
        lim2["milestones"]["warning"] = warning_milestone(tgt, assume_quantum)
        hdim, hstate, hper = verdict(lim2)
        hyp = {"quantum": assume_quantum, "warning": lim2["milestones"]["warning"],
               "dimension": hdim, "state": hstate, "axes": hper}
        out["hypothetical"] = hyp

    if as_json:
        json.dump(out, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    print(f"live-doc-state: {sid}  ({rec['path']})")
    print(f"  dimension  {dim}")
    shown = state if state is not None else (
        "(not computed) — compliance_state declares this dimension's state elsewhere: "
        "`navigation` is --authority's, and a per-part block with no numeric target has no "
        "arithmetic to compare. NOT a pass.")
    print(f"  VERDICT    {shown}   <- check_live_doc_containment.compliance_state(), "
          f"the function leg C2 reads")
    print("  per axis   " + ("  ".join(f"{a}={v}" for a, v in per.items()) or "(none)"))
    if dim == "aggregate_axes":
        m = C.measure_surface(rec["path"], sid)
        tgt, mile, ceil_ = lim["health_target"], lim["milestones"], lim["ceiling"]
        print(f"  {'axis':<16}{'actual':>10}{'warning':>10}{'rollover':>10}"
              f"{'target':>10}{'ceiling':>10}")
        for a in AXES:
            print(f"  {a:<16}{m[a]:>10}{mile['warning'].get(a, '—'):>10}"
                  f"{mile['rollover_required'].get(a, '—'):>10}"
                  f"{tgt.get(a, '—'):>10}{ceil_.get(a, '—'):>10}")
        print("  max_line_bytes mints NO milestones — over its TARGET reads `warning`, and "
              "the record takes the WORST axis.")
    if hyp:
        print(f"  --- HYPOTHETICAL, declared nothing: quantum {hyp['quantum']} B "
              f"=> warning {hyp['warning']} ---")
        print(f"  VERDICT    {hyp['state']}")
        print("  per axis   " + "  ".join(f"{a}={v}" for a, v in hyp['axes'].items()))
        if hyp["state"] == state:
            print(f"  the verdict does NOT move: still {state}. An axis outside the "
                  f"hypothesis is holding it.")
    print("NOT A GATE: exit 0 is instrument health. The verdict above is the gate's own, "
          "reused rather than reconstructed.")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true", help="emit the full inventory as JSON")
    ap.add_argument("--classify", action="store_true",
                    help=f"join the derived surfaces against {REGISTRY} (leaf .2)")
    ap.add_argument("--census", action="store_true",
                    help="the governed five-axis census, read path included (leaf .3)")
    ap.add_argument("--axis-liveness", action="store_true",
                    help="for every declared cap pair, whether BOTH axes can bind (leaf .4a)")
    ap.add_argument("--update-profile", action="store_true",
                    help="per-surface ordinary-update size in BYTES, from this "
                         "repository's own history — the transaction quantum (leaf .4b)")
    ap.add_argument("--binding-axis", action="store_true",
                    help="which per-part axis blocks an author FIRST, per partitioned "
                         "collection — the axis `--debt` does not report")
    ap.add_argument("--debt", action="store_true",
                    help="verify every transition-debt declaration and report the live "
                         "gap it covers (leaf .5a)")
    ap.add_argument("--authority", action="store_true",
                    help="re-derive every number the maintained_reference class declares: "
                         "per-change authority, navigation depth, per-part status (leaf .4b2a)")
    ap.add_argument("--partitions", action="store_true",
                    help="re-derive every number the partitioned_canonical class declares: "
                         "per-part, file-count, aggregate (leaf .4b2b)")
    ap.add_argument("--operations", action="store_true",
                    help="re-derive every verdict the three operation-bounded classes "
                         "declare — rolling_ledger, generated_projection, "
                         "archive_terminal (leaf .4b2c)")
    ap.add_argument("--state", metavar="SURFACE",
                    help="one surface's compliance state with EVERY axis printed, from "
                         "compliance_state() itself — never reconstructed (leaf -3.56)")
    ap.add_argument("--assume-quantum", type=int, metavar="BYTES",
                    help="re-run --state against a HYPOTHETICAL transaction quantum, "
                         "deriving warning = target - quantum; declares nothing")
    ap.add_argument("--prev-registry", metavar="PATH",
                    help="repo-relative file to use as the PRIOR registry revision for "
                         f"--debt's across-time clauses (default: git show HEAD:{REGISTRY})")
    ap.add_argument("--read-limit", type=int, default=READ_LIMIT_BYTES, metavar="BYTES",
                    help=f"hard single-read refusal ceiling (default {READ_LIMIT_BYTES}, "
                         "an OBSERVED tool limit — not a health target)")
    ap.add_argument("--truncate-limit", type=int, default=TRUNCATE_LIMIT_BYTES, metavar="BYTES",
                    help=f"single-read truncation ceiling (default {TRUNCATE_LIMIT_BYTES}, "
                         "estimated from one observed token-cap truncation — not a health target)")
    args = ap.parse_args()

    all_tracked = documentation_paths()
    trackedset = set(all_tracked)
    docs = [p for p in all_tracked if p.endswith(".md")]
    extension_less = sorted(
        p for p in bootstrap_docs() if not p.endswith(".md") and p in trackedset
    )
    docs = sorted(docs + extension_less)

    surfaces: dict[str, dict] = {}
    coll_members: dict[str, list[str]] = defaultdict(list)
    for p in docs:
        owner = next((c for c in COLLECTIONS if p.startswith(c)), None)
        if owner:
            coll_members[owner].append(p)
        else:
            surfaces[p] = {"kind": "singleton", **measure(p)}
    for c, members in coll_members.items():
        per = [measure(m) for m in members]
        surfaces[c] = {
            "kind": "collection",
            "files": len(members),
            "lines": sum(x["lines"] for x in per),
            "bytes": sum(x["bytes"] for x in per),
            "max_line_bytes": max(x["max_line_bytes"] for x in per),
            "largest_member": max(members, key=lambda m: measure(m)["bytes"]),
        }

    if args.state:
        return state_report(args.state, args.assume_quantum, args.json)

    if args.assume_quantum is not None:
        print("live-doc-state: FLOOR: --assume-quantum is meaningless without --state",
              file=sys.stderr)
        return 2

    if args.classify:
        return classify_report(surfaces)

    if args.axis_liveness:
        return axis_liveness_report(surfaces)

    if args.update_profile:
        return update_profile_report(surfaces, args.json)

    if args.binding_axis:
        return binding_axis_report(args.json)

    if args.debt:
        return debt_report(surfaces, nav_edges(docs), args.prev_registry, args.json)

    if args.authority:
        return authority_report(surfaces, nav_edges(docs), args.json)

    if args.partitions:
        return partitions_report(surfaces, args.json)

    if args.operations:
        return operations_report(surfaces, args.json)

    if args.census:
        return census_report(surfaces, coll_members, nav_edges(docs),
                             args.read_limit, args.truncate_limit, args.json)

    nav, flow = nav_edges(docs), flow_edges()

    # THE RESIDUAL. An inventory that silently omits a file is worse than none, so the
    # count-floor here is an identity: every tracked *.md is either a singleton surface
    # or a member of exactly one collection. Anything else is a bug in this script.
    covered = len([p for p in docs if p in surfaces]) + sum(len(v) for v in coll_members.values())
    residual = len(docs) - covered

    if args.json:
        json.dump(
            {
                "surfaces": dict(sorted(surfaces.items())),
                "routes": {"nav": [list(e) for e in nav], "flow": [list(e) for e in flow]},
                "residual": residual,
            },
            sys.stdout,
            indent=2,
            sort_keys=True,
        )
        print()
        return 0 if residual == 0 else 1

    print(f"{'SURFACE':<34}{'KIND':>11}{'FILES':>7}{'LINES':>9}{'BYTES':>12}{'MAXLINE':>9}")
    for name, s in sorted(surfaces.items(), key=lambda kv: -kv[1]["bytes"]):
        print(
            f"{name:<34}{s['kind']:>11}{s.get('files', 1):>7}"
            f"{s['lines']:>9}{s['bytes']:>12}{s['max_line_bytes']:>9}"
        )
    print(
        f"\ntracked live docs: {len(docs)} ({len(docs) - len(extension_less)} *.md"
        f" + {len(extension_less)} extension-less bootstrap pointer(s))"
        f"  |  surfaces: {len(surfaces)}"
        f" ({sum(1 for s in surfaces.values() if s['kind']=='collection')} collections)"
        f"  |  total bytes: {sum(measure(p)['bytes'] for p in docs)}"
    )
    print(f"routes: {len(nav)} reader-navigation, {len(flow)} author-overflow")
    print(f"residual (tracked live docs not inventoried): {residual}")
    if flow:
        print("\nAUTHOR-OVERFLOW EDGES (the pressure edges):")
        for src, dest in flow:
            print(f"  {src}  ->  {dest}")
    return 0 if residual == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
