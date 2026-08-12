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
import json
import os
import re
import subprocess
import sys
from collections import defaultdict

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
    trackedset = set(tracked())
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

REGISTRY = "docs/live-doc-registry.json"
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
        exp_warn_bytes = tgt["bytes"] - quantum
        exp_warn_lines = tgt["lines"] - math.ceil(quantum / implied)
        for axis, got, exp in (("bytes", mile["warning"]["bytes"], exp_warn_bytes),
                               ("lines", mile["warning"]["lines"], exp_warn_lines)):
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
    print(f"{len(unmeasured)} surface(s) still UNMEASURED (never 'compliant') — the classes "
          "whose limit is not a fixed aggregate cap, owned by .4b2")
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
DEBT_REQUIRED = (
    "pinned_by_leaf", "pinned_date", "baseline", "baseline_measurement",
    "state_at_pin", "axes_past_milestone", "remediation_owner",
    "ordered_frontier_position", "allowance_bytes", "allowance_source",
    "ceiling_unchanged_since",
)
LEAF_ID_RE = re.compile(r"^- ID: `([A-Z][A-Z0-9-]+(?:\.[0-9A-Za-z-]+)*)`", re.M)


def task_leaf_ids() -> tuple[set[str], int]:
    """Every task-tree node id declared under docs/tasks/ — the owner domain.

    A "named remediation owner" that names nothing is the self-tick §6.1 disqualifies,
    so the name is RESOLVED rather than read. Count-floored against a DERIVED floor,
    not a fitted one: every tree file declares at least its own root node, so the id
    count cannot legitimately fall below the file count. An extractor that matched
    nothing would otherwise let every owner check pass vacuously — the §9 failure, in
    the leg that exists to prove an owner exists at all.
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
    return ids, len(files)


def _prev_registry(prev_path: str | None) -> tuple[dict, str]:
    """The registry as it stood BEFORE this working tree — the across-time authority."""
    if prev_path:
        with open(os.path.join(ROOT, prev_path), encoding="utf-8") as fh:
            return json.load(fh), prev_path
    try:
        return json.loads(sh("git", "show", f"HEAD:{REGISTRY}")), f"HEAD:{REGISTRY}"
    except subprocess.CalledProcessError:
        return {}, f"HEAD:{REGISTRY} (absent)"


def debt_report(surfaces: dict, prev_path: str | None, as_json: bool) -> int:
    """Verify every transition-debt declaration, and report the live gap it covers."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    records = reg.get("surfaces", [])
    # SCOPED TO THE KIND THIS MODE'S ARITHMETIC UNDERSTANDS. milestone_state() reads a
    # health_target / milestones / ceiling triple, which only a `fixed_aggregate` limit
    # carries; .4b2a's `authority_governed` limits have no milestones by construction,
    # because the doctrine forbids a fixed aggregate target on maintained_reference at
    # all. Before this scoping, adding those 14 blocks crashed this mode with a bare
    # KeyError -- a landed leaf breaking a sibling leaf's instrument, caught here before
    # it shipped rather than by the next reader. A surface with no milestone cannot be
    # "past" one, so it is not a debt subject; its own gaps are --authority's to report.
    limited = {r["path"]: r for r in records
               if (r.get("limits") or {}).get("kind") == "fixed_aggregate"}
    # PRESENCE, not truthiness -- found by this leg's own control. `"transition_debt": {}`
    # is falsy in Python, so `r.get(...)` skipped an EMPTY declaration entirely: the
    # phantom and required-field legs both went quiet on a record that declares a debt
    # and says nothing about it. A key that is present is a claim, and a claim with no
    # content is the one shape a declaration check must never treat as absent.
    debts = {p: r for p, r in limited.items() if "transition_debt" in r}

    prev, prev_label = _prev_registry(prev_path)
    prev_by_path = {r["path"]: r for r in prev.get("surfaces", [])}
    owners, task_files = task_leaf_ids()

    bad, rows = 0, []

    def fail(msg: str) -> None:
        nonlocal bad
        print(f"live-doc-debt: FAIL: {msg}", file=sys.stderr)
        bad = 1

    if not limited:
        print("live-doc-debt: FLOOR: 0 records carry a limits block — the registry read "
              "is broken, not the repository", file=sys.stderr)
        return 1

    # (a) COVERAGE. Every limited surface past a milestone TODAY must carry a debt
    #     record. This is the §9 acceptance test's target: delete the subject — every
    #     transition_debt block — and this fires five times instead of passing quietly.
    for p, rec in sorted(limited.items()):
        live_state, _ = milestone_state(surfaces[p], rec["limits"])
        if live_state != "ok" and p not in debts:
            fail(f"{p} is past a milestone ({live_state}) and carries NO transition_debt "
                 "— the doctrine admits it only as explicit debt with a named owner")

    # (b) NO PHANTOM DEBT. A debt record on a surface that is inside every milestone is
    #     a declaration with no denominator, and the doctrine ends the exception when
    #     the migration lands. Closing the record is the last step of paying it.
    for p in sorted(debts):
        live_state, _ = milestone_state(surfaces[p], limited[p]["limits"])
        if live_state == "ok":
            fail(f"{p} carries a transition_debt but now sits inside every milestone — "
                 "the debt exception ENDS when the migration lands; close the record")

    for p, rec in sorted(debts.items()):
        d, lim, m = rec["transition_debt"], rec["limits"], surfaces[p]

        missing = [k for k in DEBT_REQUIRED if k not in d]
        if missing:
            fail(f"{p} transition_debt omits {', '.join(missing)}")
            continue

        # (c) THE OWNER IS RESOLVED, not trusted.
        if d["remediation_owner"] not in owners:
            fail(f"{p} names remediation owner {d['remediation_owner']}, which is not a "
                 f"task-tree node id in any of the {task_files} docs/tasks/ file(s)")

        # (d) THE RECORD IS INTERNALLY CONSISTENT: its declared state is arithmetic over
        #     its OWN baseline, so a hand-typed label cannot contradict its own numbers.
        pin_state, pin_axes = milestone_state(d["baseline"], lim)
        if d["state_at_pin"] != pin_state:
            fail(f"{p} declares state_at_pin {d['state_at_pin']}, but its own pinned "
                 f"baseline gives {pin_state}")
        declared_axes = {k: v for k, v in d["axes_past_milestone"].items()}
        derived_axes = {a: v for a, v in pin_axes.items() if v != "ok"}
        if declared_axes != derived_axes:
            fail(f"{p} declares axes_past_milestone {declared_axes}, but its own pinned "
                 f"baseline gives {derived_axes}")

        # (e) THE BASELINE NEVER WIDENS, and (f) THE CEILING IS NEVER RAISED — both
        #     across time, against a revision this commit's author did not write.
        before = prev_by_path.get(p, {})
        prev_debt = before.get("transition_debt")
        if prev_debt:
            for axis in AXES:
                if d["baseline"][axis] > prev_debt["baseline"][axis]:
                    fail(f"{p} baseline.{axis} moved {prev_debt['baseline'][axis]} → "
                         f"{d['baseline'][axis]} against {prev_label}; a debt baseline is "
                         "monotonic NON-INCREASING — only an atomic content reduction may "
                         "move it, and only downwards")
        prev_ceiling = (before.get("limits") or {}).get("ceiling")
        if prev_ceiling:
            for axis in AXES:
                if lim["ceiling"][axis] > prev_ceiling[axis]:
                    fail(f"{p} ceiling.{axis} moved {prev_ceiling[axis]} → "
                         f"{lim['ceiling'][axis]} against {prev_label}; a debt entry "
                         "requires an UNCHANGED ceiling and raising one you have just "
                         "breached is the self-authorizing move the doctrine forbids")

        # (g) STALE DEBT HEADROOM: the surface shrank by more than one transaction and
        #     the baseline was left standing, so the ceiling cannot ratchet down.
        quantum = lim["transaction_quantum"]["bytes"]
        if m["bytes"] + quantum < d["baseline"]["bytes"]:
            fail(f"{p} measures {m['bytes']} B against a pinned baseline of "
                 f"{d['baseline']['bytes']} B — more than one transaction quantum "
                 f"({quantum} B) of stale headroom; lower the baseline so the ceiling "
                 "can ratchet down")

        live_state, _ = milestone_state(m, lim)
        fits = d["baseline"]["bytes"] + d["allowance_bytes"] <= lim["ceiling"]["bytes"]
        rows.append({
            "path": p,
            "state_at_pin": d["state_at_pin"],
            "live_state": live_state,
            "baseline_bytes": d["baseline"]["bytes"],
            "actual_bytes": m["bytes"],
            "drift_bytes": m["bytes"] - d["baseline"]["bytes"],
            "ceiling_bytes": lim["ceiling"]["bytes"],
            "allowance_bytes": d["allowance_bytes"],
            "headroom_bytes": lim["ceiling"]["bytes"] - m["bytes"],
            "allowance_fits_below_ceiling": fits,
            "remediation_owner": d["remediation_owner"],
        })

    if as_json:
        json.dump({"prev": prev_label, "debts": rows}, sys.stdout, indent=2, sort_keys=True)
        print()
        return 1 if bad else 0

    print(f"prior revision for the across-time clauses: {prev_label}")
    print(f"\n{'SURFACE':<28}{'PIN':>13}{'LIVE':>13}{'BASELINE':>10}{'ACTUAL':>10}"
          f"{'DRIFT':>8}{'CEILING':>10}{'HEADROOM':>10}{'+ALLOW':>8}  OWNER")
    for r in rows:
        print(f"{r['path']:<28}{r['state_at_pin']:>13}{r['live_state']:>13}"
              f"{r['baseline_bytes']:>10}{r['actual_bytes']:>10}{r['drift_bytes']:>8}"
              f"{r['ceiling_bytes']:>10}{r['headroom_bytes']:>10}"
              f"{('fits' if r['allowance_fits_below_ceiling'] else 'OVER'):>8}"
              f"  {r['remediation_owner'].split('.')[-1]}")
    starved = [r for r in rows if not r["allowance_fits_below_ceiling"]]
    print(f"\n{len(debts)} transition-debt record(s) over {len(limited)} limited surface(s); "
          f"{len(owners)} owner id(s) resolvable across {task_files} task file(s)")
    print(f"{len(starved)} record(s) where baseline + one owned allowance does NOT fit below "
          "the ceiling — the doctrine's")
    print("\"current baseline plus owned allowance must fit below the ceiling\" clause: "
          + (", ".join(r["path"] for r in starved) if starved else "none"))
    print("OVER-CEILING is REPORTED here, never failed: this mode's exit code is "
          "declaration health, not")
    print("repository compliance. The unconditional checker that fails on it is .6b/.7's.")
    return 1 if bad else 0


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
INDEX_ENTRY_RE = re.compile(r"^([ \t]*)(?:([-*])\s+)?\[[^\]]*\]\(")
INDENT_PER_LEVEL = 2

ENTRY_HOPS_TARGET = 1
INDEX_DEPTH_TARGET = 2
INDEX_DEPTH_ANCHOR = "book/src/SUMMARY.md"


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
                unresolved.append((h[:8], "<no work-unit id in the subject>"))
                continue
            shaped += 1
            token = m.group(0).rstrip().rstrip("—:-").strip()
            if token in ids:
                resolved += 1
            else:
                unresolved.append((h[:8], token))
        out[path] = {"governed_commits": touched, "shaped": shaped,
                     "resolved": resolved, "unresolved": unresolved}
    return out


def index_shape(path: str, front_door: str | None) -> dict:
    """Steps below the front door, and the size of the mandatory index.

    Fence-masked, for the reason strip_fences() already gives: a heading or a link inside
    a fenced block is an EXAMPLE, not structure, and counting one would cry wolf.
    """
    target = front_door or path
    with open(os.path.join(ROOT, target), encoding="utf-8") as fh:
        text = strip_fences(fh.read())

    if front_door:
        # A collection's index: every link in the front door is one entry, and its
        # nesting is the reader's descent. A prefix entry carrying no bullet (mdBook's
        # `[Introduction](…)`) is a top-level entry, hence level 1.
        levels = [1 + (len(m.group(1)) // INDENT_PER_LEVEL if m.group(2) else 0)
                  for m in (INDEX_ENTRY_RE.match(ln) for ln in text.split("\n")) if m]
        if not levels:
            raise SystemExit(
                f"live-doc-authority: FLOOR: 0 index entries extracted from {target} — "
                "the index extractor is broken, not the repository"
            )
        # A top-level entry is already ONE step below the front door, so the level IS the
        # depth here -- unlike the heading branch, where the front door is itself a heading
        # and must be subtracted off. Same unit, two carriers.
        return {"index": target, "depth": max(levels), "entries": len(levels)}

    heads = [len(m.group(1)) for m in
             (HEADING_RE.match(ln) for ln in text.split("\n")) if m]
    if not heads:
        # Silent rather than fatal, and only here: a surface may legitimately carry no
        # heading at all (a one-section template), which is depth 0 and an EMPTY index.
        # The collection floor above cannot take that reading, because a front door with
        # no entries means the extractor missed, not that the collection is empty.
        return {"index": target, "depth": 0, "entries": 0}
    top = min(heads)
    return {"index": target, "depth": max(heads) - top,
            "entries": sum(1 for h in heads if h == top + 1)}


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
    for field, exp in (("entry_hops_target", ENTRY_HOPS_TARGET),
                       ("index_depth_target", INDEX_DEPTH_TARGET),
                       ("index_depth_anchor", INDEX_DEPTH_ANCHOR)):
        if policy.get(field) != exp:
            print(f"live-doc-authority: FAIL: class_limits.{MAINTAINED_REFERENCE}.{field} "
                  f"is {policy.get(field)!r}, this derivation gives {exp!r}", file=sys.stderr)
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
        shape = index_shape(p, rec.get("front_door"))
        measured_hops = hops.get(p)
        for field, got, exp in (
            ("entry_hops", nav_dec.get("entry_hops"), measured_hops),
            ("index_depth", nav_dec.get("index_depth"), shape["depth"]),
            ("index_entries", nav_dec.get("index_entries"), shape["entries"]),
        ):
            if got != exp:
                print(f"live-doc-authority: FAIL: {p} declares {field} {got!r}, "
                      f"the tree measures {exp!r}", file=sys.stderr)
                bad = 1

        # (2)/(3) PER-PART LIMITS. book/src/ has real parts and an index two doctrines
        # already hold; every other member is a monolith whose parts do not exist yet, so
        # the doctrine's "semantic partition and complete navigation land first" makes the
        # only honest declaration a PENDING one -- with an owner that RESOLVES, never a
        # string. Reuse is asserted by name so nothing here re-implements a live gate.
        pp = lim.get("per_part", {})
        if pp.get("status") == "declared":
            reused = pp.get("reuses_doctrines") or []
            if not reused:
                print(f"live-doc-authority: FAIL: {p} declares per-part limits but names no "
                      "reused doctrine — this class reuses gates, never re-implements them",
                      file=sys.stderr)
                bad = 1
        elif pp.get("status") == "pending":
            owner = pp.get("owner")
            if owner not in ids:
                print(f"live-doc-authority: FAIL: {p} defers per-part limits to owner "
                      f"{owner!r}, which resolves against no node in {task_files} task "
                      "file(s)", file=sys.stderr)
                bad = 1
        else:
            print(f"live-doc-authority: FAIL: {p} declares per_part.status "
                  f"{pp.get('status')!r}; expected 'declared' or 'pending'", file=sys.stderr)
            bad = 1

        # (1) THE AUTHORITY RESIDUE IS DECLARED AND RE-MEASURED. A declaration that drifts
        # from the tree is the self-tick §6.1 disqualifies.
        auth, r = lim.get("aggregate_change_authority", {}), residue[p]
        for field, got, exp in (
            ("governed_commits", auth.get("governed_commits"), r["governed_commits"]),
            ("authorized_commits", auth.get("authorized_commits"), r["resolved"]),
            ("unresolved_authority", auth.get("unresolved_authority"), len(r["unresolved"])),
        ):
            if got != exp:
                print(f"live-doc-authority: FAIL: {p} declares {field} {got!r}, "
                      f"git measures {exp!r}", file=sys.stderr)
                bad = 1

        state = "ok"
        if measured_hops is None or measured_hops > ENTRY_HOPS_TARGET:
            state = "UNREACHED" if measured_hops is None else "debt"
        elif shape["depth"] > INDEX_DEPTH_TARGET:
            state = "debt"
        rows.append({
            "path": p, "entry_hops": measured_hops, "index_depth": shape["depth"],
            "index_entries": shape["entries"], "state": state,
            "governed_commits": r["governed_commits"], "authorized": r["resolved"],
            "unresolved": [list(u) for u in r["unresolved"]],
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
    print(f"\n{'SURFACE':<44}{'HOPS':>5}{'DEPTH':>6}{'ENTRIES':>8}{'COMMITS':>8}"
          f"{'AUTH':>6}{'RESID':>6}{'PER-PART':>10}{'STATE':>10}")
    for r in rows:
        print(f"{r['path']:<44}{('-' if r['entry_hops'] is None else r['entry_hops']):>5}"
              f"{r['index_depth']:>6}{r['index_entries']:>8}{r['governed_commits']:>8}"
              f"{r['authorized']:>6}{len(r['unresolved']):>6}{str(r['per_part']):>10}"
              f"{r['state']:>10}")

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
    unres = sum(len(r["unresolved"]) for r in residue.values())
    unreached = [r["path"] for r in rows if r["state"] == "UNREACHED"]
    deep = [r["path"] for r in rows if r["index_depth"] > INDEX_DEPTH_TARGET]
    print(f"\n{len(rows)} maintained_reference surface(s); NO fixed aggregate target on any "
          "of them —")
    print("the doctrine calls one dishonest here, so each declares it INAPPLICABLE with a "
          "reason.")
    print(f"aggregate-change authority: {auth_total} of {touched} governed-era commit-touch "
          f"events name a work-unit id that RESOLVES against {task_files} task file(s); "
          f"residue {unres}.")
    print("The hook gates the id's SHAPE. Resolution is MEASURED here and gated NOWHERE — "
          "the")
    print("un-fakeable leg arrives when .7 registers the containment checker in the driver.")
    print(f"navigation: target is <= {ENTRY_HOPS_TARGET} hop from {ENTRYPOINT} and "
          f"<= {INDEX_DEPTH_TARGET} step(s) below the front door.")
    print(f"  no route from {ENTRYPOINT} at all ({len(unreached)}): "
          + (", ".join(unreached) if unreached else "none"))
    print(f"  index deeper than the target ({len(deep)}): "
          + (", ".join(deep) if deep else "none"))
    print("Both classes are transition debt for .5b, not compliance. This mode's exit code "
          "is")
    print("DECLARATION health — a drifted declaration, a missing reason, an unresolvable "
          "owner —")
    print("never the repository's compliance with the targets, which is .6b/.7's checker.")
    return 1 if bad else 0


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
    return {
        "commits": len(deltas),
        "growth_commits": len(growth),
        "max": _percentile(growth, 1.0),
        "p90": _percentile(growth, 0.9),
        "median": _percentile(growth, 0.5),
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
              f"{p['p90']:>9}{p['max']:>9}{ratio:>9.1f}")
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
    ap.add_argument("--debt", action="store_true",
                    help="verify every transition-debt declaration and report the live "
                         "gap it covers (leaf .5a)")
    ap.add_argument("--authority", action="store_true",
                    help="re-derive every number the maintained_reference class declares: "
                         "per-change authority, navigation depth, per-part status (leaf .4b2a)")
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

    all_tracked = tracked()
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

    if args.classify:
        return classify_report(surfaces)

    if args.axis_liveness:
        return axis_liveness_report(surfaces)

    if args.update_profile:
        return update_profile_report(surfaces, args.json)

    if args.debt:
        return debt_report(surfaces, args.prev_registry, args.json)

    if args.authority:
        return authority_report(surfaces, nav_edges(docs), args.json)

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
