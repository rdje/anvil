#!/usr/bin/env python3
"""The live-document containment checker — REGISTRY-VALIDITY and COMPLIANCE legs.

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` *Registry and mechanical enforcement* asks for
**one** deterministic checker over a data-only registry, run on the resulting tree for
every commit and CI build. This is that checker. It landed in two leaves, both of which
are now in this file:

  * `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7a` — the registry read as a DOCUMENT
    (legs `L1`–`L9`). Is the control plane there, well-formed and honoured? Are the
    identifier domains closed? Does an undeclared record key fail closed? Do the declared
    paths exist?
  * `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.2` — the COMPLIANCE legs (`C1`–`C3`): does
    each surface actually sit inside the limits its record declares, is every surface past
    a target owned by someone who can still act, and does every named check exist?

**WHY THAT ORDER, AND WHY IT IS NOT MERELY TIDINESS.** A compliance leg asserts surfaces
against *declarations*. Run over a control plane nothing has validated, it reports green
across records whose `limits` blocks may be missing, malformed or unbounded — and nobody
learns which. That is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass arriving through the
**input** rather than through the predicate, which is the one direction its *delete the
subject* test cannot find: the subject is still there, and it is the *authority over the
subject* that is missing. So the registry is proved finite first.

THE CLASS SUBTRACTION — WHAT THESE LEGS ASSERT, AND WHAT IS DELIBERATELY ELSEWHERE
---------------------------------------------------------------------------------
The doctrine's *At minimum, fail on* list has eleven bullets. Several already have an
owner, and re-asserting one here is the second mechanism `feedback_full_factorization`
forbids. The subtraction, re-derived rather than trusted:

    an undeclared live surface / routing destination  -> `live_doc_inventory.py --classify`
    malformed control-plane metadata / record / array -> `L1`-`L7` above (`-2.7a`)
    an absolute or escaping persisted path            -> `L8`, and `NO-BOOT-VOLUME-REFS`
    a missing owner, lifecycle or limit               -> `L9` (presence half)
    a stale generated projection / broken link        -> `KNOWLEDGE-MAP`, `ENUMERATION-PARITY`,
                                                         `BOOK-LINK-TARGETS`
    a mutable sealed unit / failed archive digest     -> `ARCHIVE-RETRIEVAL`
    a version object with no retention owner          -> `ARCHIVE-RETRIEVAL` + `--operations`
    ACTUAL USAGE ABOVE AN INCLUSIVE CEILING           -> **`C1`, here**
    warning without an OWNED remediation              -> **`C2`, here**
    an unauthorized ceiling increase / rewritten debt  -> `--debt`'s across-time clauses
    an oversized part, index or aggregate mismatch    -> `--partitions` / `--authority`

`C3` is what makes that table checkable rather than a reading exercise: 22 of 40 records
name a doctrine in `generation_or_retrieval_checks`, and **before this leaf nothing read
that key at all** — `registered_doctrines()` had exactly two callers, neither of them this
one. A reused check that is not registered is `DOCTRINE_ENFORCEMENT.md` §11's dangling
promise, sitting on the very field the subtraction is computed from.

THE VERDICT THIS FILE LANDS WITH IS RED, AND THAT IS ARGUED RATHER THAN INCIDENTAL
---------------------------------------------------------------------------------
Repairing a breach inside the leaf that first mechanized its detection erases the evidence
in the same commit and leaves no later run able to reproduce the finding — the
self-authorizing shape this repository refuses everywhere else. Each live breach is
another leaf's declared subject, and the check is registered NOWHERE until
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.3`, so a red verdict blocks no commit today.
`-3.3` sequences behind those repairs. That is the ratchet working, not a defect.

THE EXIT CODE IS THE VERDICT, AND IT DISCRIMINATES THREE STATES, NOT TWO
---------------------------------------------------------------------------
    0   every registry-validity leg holds
    1   a NAMED breach — the repository (or the registry) is non-compliant
    2   an INSTRUMENT FAULT or a tripped floor — the check could not reach a verdict

The third state is a named input from `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.10d`,
re-confirmed live at `-2.7`: `live_doc_inventory.py` raises an unhandled
`FileNotFoundError` when `git ls-files` reports a path that is not in the worktree, and
exits **1** — the same code it uses for a real residual breach — with a traceback.
§4(2) requires an explanation on breach and a traceback explains nothing; worse, the
caller reading only the exit code cannot tell *"the repository is non-compliant"* from
*"the instrument fell over"*. `TOOLBOX.md` §6 records what that conflation cost
`control_markdown_tables.sh` — four PASSes it had not earned, from a bash syntax error
exiting 2 on every case. **This checker must not inherit it**, so every path out of
`main()` is one of the three codes above and an unexpected exception is converted into a
named exit 2. A missing tracked file is either a named breach or a named instrument
fault; it is never a stack trace.

COUNT-FLOORED ON DERIVED FLOORS
-------------------------------
An extractor that silently matches nothing makes every assertion pass over an empty set
— `DOCTRINE_ENFORCEMENT.md` §9's vacuity, and the reason `ARCHIVE-RETRIEVAL` fails on an
empty `docs/archive/`. Every floor here is derived from a structural fact rather than
pinned to today's count, so none of them expires as the repository grows: the registry
must hold at least one record; a document must yield at least one scalar and one array;
the doctrine's lifecycle table must yield at least as many classes as the registry
actually uses; and `git ls-files` must be non-empty. A tripped floor is exit **2**,
never exit 0 and never exit 1.

DETERMINISTIC, READ-ONLY, PATH-AGNOSTIC (§4)
--------------------------------------------
No clock, no network, no randomness; sorted output; repo-relative paths resolved from
this file's own location; nothing is mutated. Two environment seams exist and announce
themselves — `LIVE_DOC_REGISTRY` (already `live_doc_inventory.py`'s) and
`LIVE_DOC_DOCTRINE` — so a constructed fixture can be pointed at without a substitution
that might silently fail to apply (`0047` rung R1).

NOTHING HERE IS REGISTERED YET. `-2.8` wires this into `scripts/check_doctrines.sh`,
`.githooks/pre-commit` and CI, and proves it can fire. **A named input for that leaf,
handed forward rather than left to be discovered:** the driver invokes every registered
check as `bash "${script}"`, so a `.py` cannot be registered directly — `-2.8` supplies
a shim or teaches the driver to dispatch on extension.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import frontier_integrity as fi  # noqa: E402  (path set above, deliberately)
import live_doc_inventory as inv  # noqa: E402  (path set above, deliberately)

ROOT = inv.ROOT

EXIT_OK = 0
EXIT_BREACH = 1
EXIT_FAULT = 2

REGISTRY = os.environ.get("LIVE_DOC_REGISTRY", "docs/live-doc-registry.json")
DOCTRINE = os.environ.get("LIVE_DOC_DOCTRINE", "LIVE_DOCUMENT_SIZE_CONTAINMENT.md")

# The five dimensions the doctrine names for a registry's own finiteness. Declared here
# because the checker must be able to say which one is MISSING from a control plane --
# a set derived from the control plane itself could not, since a deleted dimension would
# simply shrink the set it was derived from. That is the self-authorizing shape
# `ARCHIVE-RETRIEVAL` refuses when it floors on an empty `docs/archive/`.
DIMENSIONS = ("records", "record_bytes", "file_bytes", "array_items", "scalar_bytes")

# A tighter-limit entry states one of these. `derived` carries a number; the other two
# carry a reason and no number, and a reason is REQUIRED -- a bare `inapplicable` is the
# unfalsifiable claim `0068` refuses.
TIGHTER_STATUSES = ("derived", "inapplicable", "refused_on_measurement")

LEAF_ID_RE = re.compile(r"\b[A-Z][A-Z0-9-]{2,}(?:\.[0-9A-Za-z]+)+\b")

# WHERE A RECORD'S AGGREGATE (whole-surface) INCLUSIVE CEILING LIVES, PER `limits.kind`.
# `None` means the class mints no aggregate ceiling at all, which is a property of the
# class rather than an omission: `maintained_reference` is forbidden a fixed aggregate cap
# by the doctrine's own sentence and bounds each PART instead, and the three
# operation-bounded classes bound an operation plus a per-part cost model.
#
# THIS TABLE IS THE LEAF'S CENTRAL TRAP MADE ENUMERABLE, and the registry says so in its
# own `limits.kind` domain reason: *"ceiling semantics differ per value ... a leg that reads
# one path checks a third of the registry while printing a confident zero"*. A `limits.kind`
# value with no entry here is therefore an INSTRUMENT FAULT (exit 2), never a silent skip —
# the day a fifth kind is declared, this check stops rather than under-reports.
AGGREGATE_CEILING = {
    "fixed_aggregate": ("ceiling",),
    "partitioned": ("aggregate", "ceiling"),
    "authority_governed": None,
    "operation_bounded": None,
}

# A node that has reached one of these can take no further action, so naming it as the
# owner of an open remediation is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1
# disqualifies. `deferred` is deliberately NOT here: a parked node still has unfinished
# work, which is exactly what an owner is for (`docs/TASK_TREE.md` *Status Vocabulary*).
TERMINAL_STATUSES = ("done", "superseded")

# The fixture's "no bound here" value. Deliberately far above anything this repository can
# hold, so a self-test row's verdict is a property of the PREDICATE and never of what
# `README.md` happens to measure on the day it runs — the `-2.26` class (a row written
# against a live figure expires when the figure moves).
HUGE = 1_000_000_000


class Fault(Exception):
    """The check could not reach a verdict. Always becomes exit 2, never exit 1."""


# --------------------------------------------------------------------------- reading


def read_bytes(relpath: str, what: str) -> bytes:
    """Read a repo-relative file, or raise a NAMED fault.

    This function exists so that no `FileNotFoundError` ever reaches a traceback --
    the `.10d` defect, reproduced live at `-2.7`. The caller decides whether a missing
    file is a breach (a registry declares a path the tree does not have) or a fault
    (the registry itself is gone); this function only guarantees it is one of them.
    """
    path = os.path.join(ROOT, relpath)
    try:
        with open(path, "rb") as fh:
            return fh.read()
    except OSError as exc:
        raise Fault(f"cannot read {relpath} ({what}): {exc.strerror}") from None


def load_registry() -> tuple[dict, bytes]:
    raw = read_bytes(REGISTRY, "the live-doc registry")
    try:
        doc = json.loads(raw)
    except json.JSONDecodeError as exc:
        raise Fault(f"{REGISTRY} is not parseable JSON: {exc}") from None
    if not isinstance(doc, dict):
        raise Fault(f"{REGISTRY} does not hold a JSON object at its root")
    return doc, raw


def canonical_bytes(doc: dict) -> bytes:
    """The registry's declared canonical form. See `control_plane.measurement`."""
    return (json.dumps(doc, indent=2, ensure_ascii=False) + "\n").encode()


# ----------------------------------------------------------------------- measurement


def record_bytes(record: dict) -> int:
    """Compact, key-order-independent raw JSON bytes for one record.

    Key-order-independent on purpose: the figure must not move when a key is added in a
    different position or the file is re-indented, or a debt baseline that may never be
    raised would drift on a cosmetic edit.
    """
    return len(json.dumps(record, ensure_ascii=False, sort_keys=True).encode())


def walk(doc: object) -> tuple[list[int], list[int]]:
    """Every scalar's byte length and every array's cardinality, anywhere in the tree."""
    scalars: list[int] = []
    arrays: list[int] = []

    def rec(node: object) -> None:
        if isinstance(node, dict):
            for value in node.values():
                rec(value)
        elif isinstance(node, list):
            arrays.append(len(node))
            for value in node:
                rec(value)
        elif isinstance(node, str):
            scalars.append(len(node.encode()))

    rec(doc)
    return scalars, arrays


def lifecycle_domain() -> set[str]:
    """The lifecycle class names, DERIVED from the doctrine's own table.

    Never copied into the registry: the doctrine body is their authority, a local
    adoption may legitimately add a class there, and a copy would fall out of date in
    silence -- decision `0033`'s three-part shadow test, passed on all three counts.

    The table's first column is a backticked identifier, which is what makes this
    parseable without a markdown library.
    """
    text = read_bytes(DOCTRINE, "the containment doctrine").decode("utf-8", "replace")
    names: set[str] = set()
    in_table = False
    for line in text.splitlines():
        if line.startswith("| Class |"):
            in_table = True
            continue
        if in_table:
            if not line.startswith("|"):
                break
            cell = line.split("|")[1].strip()
            match = re.fullmatch(r"`([a-z_]+)`", cell)
            if match:
                names.add(match.group(1))
    return names


def node_statuses() -> dict[str, str]:
    """Every task-tree node id → the `Status` its own record declares.

    `frontier_integrity.parse` is REUSED rather than forked, on the precedent
    `index_frontier_agreement.py` set: two modules parsing one document two ways is the
    exact defect `-2.28` found INSIDE `frontier_integrity.py` itself, where the frontier
    row filter admitted one dot and the node pattern admitted any.

    Floored on a derived fact rather than a pinned count: `git ls-files docs/tasks` must
    return files, and those files must declare at least one node — every tree declares its
    own root. An empty map would make every owner verdict below pass over nothing.
    """
    try:
        files = fi.tree_files()
    except SystemExit as exc:
        raise Fault(f"task-tree files unavailable: {exc}") from None
    if not files:
        raise Fault("FLOOR: git ls-files docs/tasks returned no task file")
    out: dict[str, str] = {}
    for path in files:
        try:
            nodes, _ = fi.parse(path)
        except OSError as exc:
            raise Fault(f"cannot read {path} (a task file): {exc.strerror}") from None
        for nid, rec in nodes.items():
            out.setdefault(nid, str(rec.get("Status", "")))
    if not out:
        raise Fault(
            f"FLOOR: parsed 0 node id(s) from {len(files)} task file(s) — every tree "
            "declares at least its own root, so the extractor is broken, not the tree"
        )
    return out


def measure_surface(path: str, sid: str) -> dict:
    """One surface's three axes, via `live_doc_inventory.measure` — never re-implemented."""
    try:
        return inv.measure(path)
    except OSError as exc:
        raise Fault(f"cannot measure {sid}'s path {path} ({exc.strerror})") from None


def measure_parts(lim: dict, sid: str) -> list[dict]:
    """One surface's parts, via the selector dispatch `--partitions` and `--debt` share."""
    try:
        parts = inv._measure_parts(lim)
    except OSError as exc:
        raise Fault(f"cannot measure {sid}'s parts ({exc.strerror})") from None
    if not parts:
        raise Fault(
            f"FLOOR: {sid}'s part selector matched 0 parts — the selector is broken, not "
            "the repository"
        )
    return parts


def compliance_state(record: dict, lim: dict, sid: str) -> tuple[str, str | None]:
    """`(dimension, worst state)` for one record, or `(dimension, None)` where not computed.

    THE DIMENSION IS DERIVED, NEVER DECLARED — `live_doc_inventory.debt_dimension` reads the
    limits block's own shape, which is the same function `--debt` dispatches on, so the two
    cannot disagree about which target a surface is measured against.

    **`navigation` returns `None` deliberately, and the limit is stated rather than left to
    be discovered.** That dimension's state is a property of the reader-navigation GRAPH over
    every tracked document, which `--authority` owns and re-derives; recomputing it here
    would be a second walk of one graph. What binds those records instead is the owner clause
    below, which needs no measurement: a declared `transition_debt` is itself the claim that a
    gap remains, so an owner who has finished is wrong whether or not this file re-measures
    the gap. No `navigation` record mints a CEILING at all, so `C1` loses nothing.
    """
    dim = inv.debt_dimension(lim)
    if dim == "aggregate_axes":
        return dim, inv.milestone_state(measure_surface(record["path"], sid), lim)[0]
    if dim == "per_part":
        try:
            st = inv.per_part_state(record["path"], lim)
        except SystemExit as exc:
            raise Fault(f"{sid}: per-part measurement floored ({exc})") from None
        if st is None:
            return dim, None
        return dim, inv.part_state(st, st["target"], st["ceiling"])[0]
    return dim, None


def owner_verdict(owner: str, statuses: dict[str, str]) -> str | None:
    """Why this owner cannot act, or `None`.

    ONLY THE STATUS IS JUDGED HERE. That the id RESOLVES is already asserted — by `--debt`
    for a record's `transition_debt`, by `--operations` for an `unmet` requirement's owner,
    and by `L5` for the control plane's own debt — so re-asserting it would be the second
    mechanism `feedback_full_factorization` forbids. An unresolvable owner therefore reads
    as `None` here and fails there.

    **A deliberate non-assertion, measured before it was left out:** an owner living in a
    `sealed` tree resolves and is non-terminal, yet cannot be completed either, because the
    file that would record its `Verification:` is closed to writes. That class is
    `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.16`'s and covers 42+ fields — asserting it
    here would fire on a majority of the registry's owner fields for a reason this leaf did
    not measure, which is the cry-wolf rate that got `frontier_integrity.py`'s fifth
    assertion dropped at `-2.28`.
    """
    status = statuses.get(owner)
    if status in TERMINAL_STATUSES:
        return (f"remediation owner {owner!r} is `{status}` — a node that has finished "
                "cannot act, so the remediation is unowned")
    return None


# ---------------------------------------------------------------------------- checks


def check_compliance(doc: dict, statuses: dict[str, str]) -> tuple[list[str], dict]:
    """The COMPLIANCE legs (`C1`–`C3`). Returns (named breaches, printable stats)."""
    breaches: list[str] = []
    surfaces = doc["surfaces"]
    stats = {"limited": 0, "per_kind": {}, "aggregate_ceilings": 0,
             "per_part_ceilings": 0, "parts": 0, "past_target": 0, "named_checks": 0}

    limited = [r for r in surfaces if isinstance(r.get("limits"), dict) and r["limits"]]
    if not limited:
        raise Fault("FLOOR: 0 records carry a limits block — nothing to hold to anything")

    # ---- C1 ACTUAL USAGE ABOVE AN INCLUSIVE CEILING, dispatched per `limits.kind`.
    for record in limited:
        sid = record.get("surface_id", "<unnamed>")
        lim = record["limits"]
        kind = lim.get("kind")
        if kind not in AGGREGATE_CEILING:
            raise Fault(
                f"FLOOR: {sid} declares limits.kind {kind!r}, which this check has no "
                f"ceiling handler for (known: {sorted(AGGREGATE_CEILING)}). A new limit "
                "kind must say where its inclusive ceiling lives before it can be checked"
            )
        stats["limited"] += 1
        stats["per_kind"][kind] = stats["per_kind"].get(kind, 0) + 1

        where = AGGREGATE_CEILING[kind]
        node: object = lim
        for key in where or ():
            node = node.get(key) if isinstance(node, dict) else None
        ceiling = node if isinstance(node, dict) else None
        if where and ceiling:
            if record.get("kind") == "collection":
                raise Fault(
                    f"FLOOR: {sid} is a collection carrying an AGGREGATE ceiling. Every "
                    "such ceiling in this registry governs one file, so the measurement "
                    "here would silently be the front door's rather than the collection's"
                )
            path = record.get("path")
            if not isinstance(path, str) or not path:
                continue  # L8 already names a record with no path
            actual = measure_surface(path, sid)
            stats["aggregate_ceilings"] += 1
            for axis in inv.AXES:
                cap = ceiling.get(axis)
                if isinstance(cap, int) and not isinstance(cap, bool) and actual[axis] > cap:
                    # The percentage is a reading aid, not the verdict, so a ceiling of 0
                    # must not turn a real breach into a ZeroDivisionError the fault
                    # handler would then report as exit 2 — a breach dressed as a broken
                    # instrument, which is the `.10d` conflation arriving from the other
                    # side. Found by the in-process liveness probe, not by review.
                    pct = f"{actual[axis] / cap * 100:.1f} %" if cap else "unbounded ratio"
                    breaches.append(
                        f"CEILING: {sid} ({path}) {axis} is {actual[axis]} against an "
                        f"inclusive ceiling of {cap} ({pct}) — the doctrine's debt "
                        "exception can never excuse ceiling overflow, and raising the "
                        "ceiling is not a repair"
                    )

        block = inv._per_part_block(lim) or {}
        part_ceiling = block.get("ceiling")
        if isinstance(part_ceiling, dict) and part_ceiling and lim.get("part_selector"):
            parts = measure_parts(lim, sid)
            stats["per_part_ceilings"] += 1
            stats["parts"] += len(parts)
            for axis in inv.AXES:
                cap = part_ceiling.get(axis)
                if not isinstance(cap, int) or isinstance(cap, bool):
                    continue
                over = [p for p in parts if p[axis] > cap]
                if not over:
                    continue
                worst = max(over, key=lambda p: p[axis])
                # ONE LINE PER AXIS, naming the count and the worst member. A line per part
                # would bury the verdict on a collection with hundreds of members; a bare
                # count would not say where to look.
                breaches.append(
                    f"CEILING: {sid} has {len(over)} of {len(parts)} part(s) over the "
                    f"per-part {axis} ceiling of {cap}; worst is {worst['name']} at "
                    f"{worst[axis]}"
                )

    # ---- C2 A SURFACE PAST A TARGET NEEDS AN OWNED REMEDIATION, and an owner who has
    # finished is not an owner. The doctrine's "warning without an owned remediation".
    for record in limited:
        sid = record.get("surface_id", "<unnamed>")
        lim = record["limits"]
        dim, state = compliance_state(record, lim, sid)
        debt = record.get("transition_debt")
        if state not in (None, "ok"):
            stats["past_target"] += 1
            if not isinstance(debt, dict):
                breaches.append(
                    f"UNOWNED: {sid} measures `{state}` on its {dim} dimension and enters "
                    "no transition_debt — the doctrine admits a surface past a milestone "
                    "only with an exact baseline and a named remediation owner"
                )
        if isinstance(debt, dict):
            why = owner_verdict(str(debt.get("remediation_owner", "")).strip(), statuses)
            if why:
                breaches.append(f"UNOWNED: {sid}'s transition_debt {why}")

        for req, blk in sorted((lim.get("containment") or {}).items()):
            if not isinstance(blk, dict) or blk.get("status") != "unmet":
                continue
            if not blk.get("bounding_operation"):
                continue  # --operations already fails on an unmet block naming no operation
            why = owner_verdict(str(blk.get("owner", "")).strip(), statuses)
            if why:
                breaches.append(
                    f"UNOWNED: {sid}'s `{req}` requirement is still unmet and its {why}"
                )

    # ---- C3 A NAMED CHECK MUST ACTUALLY BE REGISTERED. Nothing read this key before
    # `-3.2`: `registered_doctrines()` had two callers, the front-door `generated_index`
    # leg and the `reused` verdict leg, and neither touches `generation_or_retrieval_checks`.
    registered = inv.registered_doctrines()
    if not registered:
        raise Fault("FLOOR: the doctrine driver registers no doctrine — the reader is broken")
    for record in surfaces:
        sid = record.get("surface_id", "<unnamed>")
        named = record.get("generation_or_retrieval_checks")
        if not isinstance(named, list):
            continue
        for check in named:
            stats["named_checks"] += 1
            if check not in registered:
                breaches.append(
                    f"DANGLING: {sid} names {check!r} as its generation/retrieval control, "
                    "which is not registered in the doctrine driver — reuse-by-name is a "
                    "promise unless the named check actually runs"
                )
    if not stats["named_checks"]:
        raise Fault(
            "FLOOR: no record names a generation_or_retrieval_check — the key this leg "
            "reads is absent everywhere, so the leg proves nothing"
        )
    return breaches, stats


def check_registry(doc: dict, raw: bytes, leaf_ids: set[str], tracked: set[str]) -> list[str]:
    """Every registry-validity leg. Returns the list of NAMED breaches (may be empty).

    Raises `Fault` for anything that is not a verdict about the repository.
    """
    breaches: list[str] = []
    surfaces = doc.get("surfaces")
    if not isinstance(surfaces, list) or not surfaces:
        raise Fault(f"FLOOR: {REGISTRY} holds no `surfaces` array — nothing to check")

    # L1 CANONICAL FORM. Asserted first: every figure below is measured on the parsed
    # document, so a file that does not re-serialize to itself makes them unreproducible.
    if canonical_bytes(doc) != raw:
        breaches.append(
            f"{REGISTRY} is not in its declared canonical form "
            "(json.dumps(indent=2, ensure_ascii=False) + LF, insertion order) — "
            "re-serialize it before any byte figure it carries can be trusted"
        )

    cp = doc.get("control_plane")
    if not isinstance(cp, dict):
        breaches.append(
            f"{REGISTRY} declares no `control_plane` — the doctrine requires "
            "schema-versioned metadata bounding record count, file bytes, per-record "
            "bytes, array cardinality and scalar bytes"
        )
        return breaches  # every leg below reads the control plane; stop with a real verdict.

    # L2 SCHEMA is the first closed domain: an unrecognized registry is refused outright
    # rather than half-read under assumptions that no longer hold.
    known = _domain(cp, "schema", "known_schema_versions")
    schema = doc.get("schema")
    if not known:
        breaches.append("control_plane.identifier_domains.schema.known_schema_versions is empty")
    elif schema not in known:
        breaches.append(
            f"schema {schema!r} is outside the declared domain {sorted(known)}"
        )

    fail_safe = cp.get("fail_safe")
    tighter = cp.get("tighter_limit")
    if not isinstance(fail_safe, dict) or not isinstance(tighter, dict):
        breaches.append("control_plane must carry both a `fail_safe` and a `tighter_limit` block")
        return breaches

    # L3 CONTROL PLANE WELL-FORMED — both tiers name every dimension, and a refusal
    # carries its reason. A bare `inapplicable` is an unfalsifiable claim (`0068`).
    for dim in DIMENSIONS:
        key = f"max_{dim}"
        value = fail_safe.get(key)
        if not isinstance(value, int) or isinstance(value, bool) or value <= 0:
            breaches.append(f"control_plane.fail_safe.{key} is missing or not a positive integer")
        entry = tighter.get(dim)
        if not isinstance(entry, dict):
            breaches.append(f"control_plane.tighter_limit.{dim} is missing")
            continue
        status = entry.get("status")
        if status not in TIGHTER_STATUSES:
            breaches.append(
                f"control_plane.tighter_limit.{dim}.status {status!r} is outside "
                f"{list(TIGHTER_STATUSES)}"
            )
        elif status == "derived":
            limit = entry.get("value")
            if not isinstance(limit, int) or isinstance(limit, bool) or limit <= 0:
                breaches.append(
                    f"control_plane.tighter_limit.{dim} is `derived` but carries no positive value"
                )
        elif not str(entry.get("reason", "")).strip():
            breaches.append(
                f"control_plane.tighter_limit.{dim} is `{status}` with no reason — a refusal "
                "without its measurement cannot be falsified"
            )

    # ---- the measured actuals. Derived here, never read from the registry (`0033`).
    scalars, arrays = walk(doc)
    if not scalars:
        raise Fault("FLOOR: the registry yielded 0 scalars — the walker is broken")
    if not arrays:
        raise Fault("FLOOR: the registry yielded 0 arrays — the walker is broken")
    per_record = {r.get("surface_id", f"<record {i}>"): record_bytes(r)
                  for i, r in enumerate(surfaces)}
    actual = {
        "records": len(surfaces),
        "record_bytes": max(per_record.values()),
        "file_bytes": len(raw),
        "array_items": max(arrays),
        "scalar_bytes": max(scalars),
    }

    # L4 FAIL-SAFE — the portable quarantine boundary. Never quoted as a health reading.
    for dim in DIMENSIONS:
        cap = fail_safe.get(f"max_{dim}")
        if isinstance(cap, int) and not isinstance(cap, bool) and actual[dim] > cap:
            breaches.append(
                f"FAIL-SAFE: {dim} is {actual[dim]} against a portable ceiling of {cap}"
            )

    # L5 TIGHTER LIMIT — a `derived` bound binds unless an entered transition debt covers
    # the overage with an exact baseline and an owner that RESOLVES to a task-tree leaf.
    for dim in DIMENSIONS:
        entry = tighter.get(dim)
        if not isinstance(entry, dict) or entry.get("status") != "derived":
            continue
        limit = entry.get("value")
        if not isinstance(limit, int) or isinstance(limit, bool):
            continue
        over = ({sid: n for sid, n in per_record.items() if n > limit}
                if dim == "record_bytes" else
                ({"<registry>": actual[dim]} if actual[dim] > limit else {}))
        if not over:
            continue
        debt = entry.get("transition_debt")
        if not isinstance(debt, dict):
            breaches.append(
                f"tighter limit: {dim} exceeds {limit} for "
                f"{', '.join(sorted(over))} with no transition_debt entered"
            )
            continue
        baseline = debt.get("baseline") or {}
        pinned = baseline.get(dim)
        owner = str(debt.get("remediation_owner", "")).strip()
        if not isinstance(pinned, int) or isinstance(pinned, bool):
            breaches.append(f"transition_debt for {dim} carries no exact measured baseline")
        elif max(over.values()) > pinned:
            breaches.append(
                f"transition_debt BASELINE for {dim} is {pinned} and actual is "
                f"{max(over.values())} — a debt baseline may fall and may never rise"
            )
        if not owner:
            breaches.append(f"transition_debt for {dim} names no remediation owner")
        elif owner not in leaf_ids:
            breaches.append(
                f"transition_debt remediation_owner {owner!r} resolves to no task-tree node id"
            )

    # L6 CLOSED IDENTIFIER DOMAINS. `lifecycle` is DERIVED from the doctrine's own table;
    # `kind` and `limits.kind` are this registry's own vocabulary and are declared.
    classes = lifecycle_domain()
    used = {r.get("lifecycle") for r in surfaces if isinstance(r, dict)}
    if len(classes) < len({c for c in used if isinstance(c, str)}):
        raise Fault(
            f"FLOOR: parsed {len(classes)} lifecycle class(es) from {DOCTRINE} while the "
            f"registry uses {len(used)} — the table extractor is broken, not the registry"
        )
    declared_kind = _domain(cp, "kind", "values")
    declared_limits_kind = _domain(cp, "limits.kind", "values")
    for record in surfaces:
        sid = record.get("surface_id", "<unnamed>")
        if record.get("lifecycle") not in classes:
            breaches.append(
                f"{sid}: lifecycle {record.get('lifecycle')!r} is outside the doctrine's "
                f"own class table ({DOCTRINE})"
            )
        if record.get("kind") not in declared_kind:
            breaches.append(f"{sid}: kind {record.get('kind')!r} is outside {sorted(declared_kind)}")
        limits = record.get("limits")
        if isinstance(limits, dict) and limits.get("kind") not in declared_limits_kind:
            breaches.append(
                f"{sid}: limits.kind {limits.get('kind')!r} is outside "
                f"{sorted(declared_limits_kind)}"
            )

    # L7 CLOSED RECORD KEY SET — unknown fields fail closed.
    keys = cp.get("record_keys")
    if not isinstance(keys, dict) or keys.get("unknown") != "fail_closed":
        breaches.append("control_plane.record_keys must declare `unknown: fail_closed`")
    else:
        required = set(keys.get("required") or ())
        allowed = required | set(keys.get("optional") or ())
        if not required:
            raise Fault("FLOOR: control_plane.record_keys.required is empty")
        for record in surfaces:
            sid = record.get("surface_id", "<unnamed>")
            missing = sorted(required - set(record))
            unknown = sorted(set(record) - allowed)
            if missing:
                breaches.append(f"{sid}: missing required record key(s): {', '.join(missing)}")
            if unknown:
                breaches.append(f"{sid}: undeclared record key(s): {', '.join(unknown)}")

    # L8 PERSISTED PATHS — repo-relative, non-escaping, and present in the tree. The
    # doctrine's minimum list names "an absolute, escaping, or otherwise forbidden
    # persisted path"; a declared path the tree does not have is the SAME class as the
    # `.10d` crash, resolved here as a NAMED breach instead of a traceback.
    for record in surfaces:
        sid = record.get("surface_id", "<unnamed>")
        path = record.get("path")
        if not isinstance(path, str) or not path:
            breaches.append(f"{sid}: declares no path")
            continue
        if os.path.isabs(path) or path.startswith("~"):
            breaches.append(f"{sid}: path {path!r} is absolute — registry paths are repo-relative")
            continue
        if os.path.normpath(path).startswith(".."):
            breaches.append(f"{sid}: path {path!r} escapes the repository root")
            continue
        if record.get("kind") == "collection":
            if not any(p.startswith(path) for p in tracked):
                breaches.append(f"{sid}: collection path {path!r} has no tracked member")
        elif path not in tracked:
            breaches.append(f"{sid}: declared path {path!r} is not a tracked file")

    # L9 PRESENCE — the doctrine's "a missing owner, lifecycle, limit or
    # retrieval/freshness control", presence half only. Whether a limit is SATISFIED is
    # `-2.7b`'s, and the two must not both grow a comparison.
    for record in surfaces:
        sid = record.get("surface_id", "<unnamed>")
        if not str(record.get("owner", "")).strip():
            breaches.append(f"{sid}: names no owner")
        limits = record.get("limits")
        if not isinstance(limits, dict) or not limits:
            breaches.append(f"{sid}: carries no limits block")

    return breaches


def _domain(cp: dict, name: str, field: str) -> set[str]:
    node = (cp.get("identifier_domains") or {}).get(name) or {}
    values = node.get(field)
    return set(values) if isinstance(values, list) else set()


# ------------------------------------------------------------------------- reporting


def run() -> int:
    doc, raw = load_registry()
    tracked = set(inv.tracked())
    if not tracked:
        raise Fault("FLOOR: git ls-files returned nothing — not a repository checkout?")
    try:
        leaf_ids, _ = inv.task_leaf_ids()
    except SystemExit as exc:  # the helper's own derived floors
        raise Fault(f"task-tree node id domain unavailable: {exc}") from None

    breaches = check_registry(doc, raw, leaf_ids, tracked)
    # THE COMPLIANCE LEGS RUN ONLY OVER A REGISTRY THAT VALIDATED, and the skip is
    # REPORTED rather than silent. Asserting surfaces against a control plane that just
    # failed is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass arriving through the input —
    # the whole reason `-2.7a` landed before `-3.2`.
    stats = None
    if not breaches:
        breaches, stats = check_compliance(doc, node_statuses())

    surfaces = doc["surfaces"]
    scalars, arrays = walk(doc)
    per_record = [record_bytes(r) for r in surfaces]
    cp = doc.get("control_plane") or {}
    fail_safe = cp.get("fail_safe") or {}
    tighter = cp.get("tighter_limit") or {}
    print(f"live-doc-containment: registry {REGISTRY} — schema {doc.get('schema')!r}")
    print(f"live-doc-containment: read {len(surfaces)} record(s), {len(scalars)} scalar(s), "
          f"{len(arrays)} array(s) from {len(raw)} byte(s)")
    actual = {
        "records": len(surfaces),
        "record_bytes": max(per_record) if per_record else 0,
        "file_bytes": len(raw),
        "array_items": max(arrays) if arrays else 0,
        "scalar_bytes": max(scalars) if scalars else 0,
    }
    for dim in DIMENSIONS:
        cap = fail_safe.get(f"max_{dim}")
        entry = tighter.get(dim) or {}
        status = entry.get("status", "—")
        tight = entry.get("value")
        pct = f"{actual[dim] / cap * 100:5.1f} %" if isinstance(cap, int) and cap else "    — "
        tight_txt = f"tighter {tight}" if isinstance(tight, int) else f"tighter {status}"
        print(f"live-doc-containment:   {dim:<13} actual {actual[dim]:>9}  "
              f"fail-safe {str(cap):>9} ({pct})  {tight_txt}")

    # THE COMPLIANCE SET IS PRINTED BESIDE ITS VERDICT, for the reason the registry set
    # above is: a leg that examined nothing and a leg that found nothing print the same
    # word, and only the count separates them (`DOCTRINE_ENFORCEMENT.md` §9).
    if stats is None:
        print("live-doc-containment: compliance: NOT RUN — the registry legs above did "
              "not hold, and asserting surfaces against a control plane that just failed "
              "is a vacuous pass, not a green one")
    else:
        kinds = ", ".join(f"{k}={n}" for k, n in sorted(stats["per_kind"].items()))
        print(f"live-doc-containment: compliance: {stats['limited']} limited record(s) "
              f"({kinds})")
        print(f"live-doc-containment:   ceilings compared — {stats['aggregate_ceilings']} "
              f"aggregate, {stats['per_part_ceilings']} per-part over "
              f"{stats['parts']} part(s)")
        print(f"live-doc-containment:   {stats['past_target']} surface(s) past a declared "
              f"target; {stats['named_checks']} named generation/retrieval check(s) "
              "resolved against the doctrine driver")

    # FLUSH BEFORE SWITCHING STREAMS, and this is a correctness detail rather than a
    # nicety. The measured set above is written to stdout, which is block-buffered the
    # moment the driver captures it, while stderr is not -- so without this the breach
    # lines land BEFORE the numbers they are a verdict about, and the first live run of
    # this check printed exactly that. A reader who has to re-order a gate's output is a
    # reader who will misread it under time pressure.
    sys.stdout.flush()
    if breaches:
        for line in breaches:
            print(f"live-doc-containment: BREACH: {line}", file=sys.stderr)
        print(f"live-doc-containment: {len(breaches)} breach(es) — commit blocked.", file=sys.stderr)
        return EXIT_BREACH
    print("live-doc-containment: ok: the control plane is declared, honoured and closed; "
          "every record's domains, keys and paths hold; every governed surface sits inside "
          "its declared ceilings, with an owned remediation and a registered control")
    return EXIT_OK


# ------------------------------------------------------------------------ self-test


def _fixture() -> dict:
    """A minimal, WELL-FORMED registry. Every row below mutates one thing about it.

    Constructed rather than derived from the live file (`0047` rung R1): there is no
    substitution to mis-apply, so `negative_control.sh`'s exit-9 class cannot occur, and
    no row expires when the real registry grows.
    """
    return {
        "schema": "fixture/1",
        "control_plane": {
            "fail_safe": {
                "max_records": 1024,
                "max_record_bytes": 262144,
                "max_file_bytes": 8388608,
                "max_array_items": 1024,
                "max_scalar_bytes": 65536,
            },
            "tighter_limit": {
                "records": {"status": "inapplicable", "reason": "monotone"},
                "record_bytes": {"status": "derived", "value": 32768},
                "file_bytes": {"status": "inapplicable", "reason": "implied product"},
                "array_items": {"status": "inapplicable", "reason": "the record array"},
                "scalar_bytes": {"status": "refused_on_measurement", "reason": "cry-wolf rate"},
            },
            "identifier_domains": {
                "schema": {"known_schema_versions": ["fixture/1"]},
                "kind": {"values": ["collection", "singleton"]},
                # ALL FOUR LIVE VALUES, so `-3.2`'s central trap is exercised rather than
                # asserted: every `limits.kind` the domain admits is carried by a record
                # below, and each takes a different path to its inclusive ceiling.
                "limits.kind": {"values": ["fixed_aggregate", "partitioned",
                                           "authority_governed", "operation_bounded"]},
            },
            "record_keys": {
                "unknown": "fail_closed",
                "required": ["surface_id", "path", "kind", "lifecycle", "owner", "limits"],
                "optional": ["transition_debt", "generation_or_retrieval_checks"],
            },
        },
        "surfaces": [
            {
                "surface_id": "fixture-readme",
                "path": "README.md",
                "kind": "singleton",
                "lifecycle": "bounded_snapshot",
                "owner": "fixture",
                # HUGE ceilings and TINY milestones, so no row's verdict depends on what
                # README.md actually measures — only on the predicate. The one row that
                # does read a real size computes it at fixture time and pins the INCLUSIVE
                # boundary (`actual == ceiling` is silent), which is the property the
                # doctrine states and which a `>=` typo would flip.
                "limits": {
                    "kind": "fixed_aggregate",
                    "health_target": {"lines": 1, "bytes": 1, "max_line_bytes": HUGE},
                    "milestones": {"warning": {"lines": HUGE, "bytes": HUGE},
                                   "rollover_required": {"lines": HUGE, "bytes": HUGE}},
                    "ceiling": {"lines": HUGE, "bytes": HUGE, "max_line_bytes": HUGE},
                },
                "generation_or_retrieval_checks": ["MEMORY-ARCH"],
            },
            {
                "surface_id": "fixture-partitioned",
                "path": "README.md",
                "kind": "singleton",
                "lifecycle": "partitioned_canonical",
                "owner": "fixture",
                "limits": {
                    "kind": "partitioned",
                    "part_selector": {"kind": "sections", "file": "README.md",
                                      "heading_level": 2},
                    "per_part": {
                        "health_target": {"lines": HUGE, "bytes": HUGE,
                                          "max_line_bytes": HUGE},
                        "ceiling": {"lines": HUGE, "bytes": HUGE, "max_line_bytes": HUGE},
                    },
                    "aggregate": {"ceiling": {"lines": HUGE, "bytes": HUGE,
                                              "max_line_bytes": HUGE}},
                },
            },
            {
                "surface_id": "fixture-collection",
                "path": "docs/tasks/",
                "kind": "collection",
                "lifecycle": "maintained_reference",
                "owner": "fixture",
                # Status-only per-part, which is the shape most live records of this class
                # carry: no arithmetic, so no per-part ceiling and — the point of the row —
                # NO aggregate ceiling either, because the class is forbidden one.
                "limits": {"kind": "authority_governed",
                           "per_part": {"status": "derived"}},
            },
            {
                "surface_id": "fixture-operation",
                "path": "README.md",
                "kind": "singleton",
                "lifecycle": "rolling_ledger",
                "owner": "fixture",
                "limits": {
                    "kind": "operation_bounded",
                    "part_selector": {"kind": "sections", "file": "README.md",
                                      "heading_level": 2},
                    "containment": {
                        "current_window": {
                            "status": "unmet",
                            "bounding_operation": "SEAL",
                            "owner": "FIXTURE-TREE.1",
                            "per_entry": {
                                "cost_model": "prose",
                                "health_target": {"lines": HUGE, "bytes": HUGE,
                                                  "max_line_bytes": HUGE},
                                "ceiling": {"lines": HUGE, "bytes": HUGE,
                                            "max_line_bytes": HUGE},
                            },
                        }
                    },
                },
            },
        ],
    }


def _run_fixture(doc: dict, leaf_ids: set[str], tracked: set[str],
                 statuses: dict[str, str]) -> tuple[int, list[str]]:
    """Run BOTH halves over a constructed registry, returning (exit code, breaches).

    The compliance legs run only when the registry legs hold, exactly as `run()` sequences
    them — so a row that breaks the control plane is asserted against the same ordering the
    live check uses, not against a more permissive one.
    """
    raw = canonical_bytes(doc)
    try:
        breaches = check_registry(doc, raw, leaf_ids, tracked)
        if not breaches:
            breaches, _ = check_compliance(doc, statuses)
        return EXIT_OK, breaches
    except Fault as exc:
        return EXIT_FAULT, [str(exc)]


def self_test() -> int:
    import copy

    leaf_ids = {"FIXTURE-TREE.1"}
    tracked = {"README.md", "docs/tasks/FIXTURE-TREE.md"}
    # CONSTRUCTED node statuses, so no owner row expires when a real leaf closes — the
    # `-2.26` failure this tree has now met five times. One of each verdict the predicate
    # discriminates: open, finished, and parked-but-not-finished.
    statuses = {"FIXTURE-TREE.1": "pending", "FIXTURE-TREE.9": "done",
                "FIXTURE-TREE.8": "deferred"}

    def mutate(fn):
        doc = _fixture()
        fn(doc)
        return doc

    def add_unknown(d):
        d["surfaces"][0]["surprise"] = "x"

    def drop_required(d):
        del d["surfaces"][0]["owner"]

    def bad_lifecycle(d):
        d["surfaces"][0]["lifecycle"] = "not_a_class"

    def bad_kind(d):
        d["surfaces"][0]["kind"] = "folder"

    def bad_limits_kind(d):
        d["surfaces"][0]["limits"]["kind"] = "improvised"

    def absolute_path(d):
        d["surfaces"][0]["path"] = "/etc/passwd"

    def escaping_path(d):
        d["surfaces"][0]["path"] = "../outside.md"

    def untracked_path(d):
        d["surfaces"][0]["path"] = "NOT_IN_THE_TREE.md"

    def collection_no_member(d):
        d["surfaces"][0]["kind"] = "collection"
        d["surfaces"][0]["path"] = "docs/nothing/"

    def no_control_plane(d):
        del d["control_plane"]

    def unknown_schema(d):
        d["schema"] = "fixture/99"

    def open_record_keys(d):
        d["control_plane"]["record_keys"]["unknown"] = "ignore"

    def drop_dimension(d):
        del d["control_plane"]["fail_safe"]["max_scalar_bytes"]

    def bare_inapplicable(d):
        d["control_plane"]["tighter_limit"]["records"] = {"status": "inapplicable"}

    def bogus_status(d):
        d["control_plane"]["tighter_limit"]["records"]["status"] = "fine"

    def fail_safe_breach(d):
        d["control_plane"]["fail_safe"]["max_scalar_bytes"] = 4

    def over_tighter_no_debt(d):
        d["control_plane"]["tighter_limit"]["record_bytes"]["value"] = 8

    def over_tighter_with_debt(d):
        d["control_plane"]["tighter_limit"]["record_bytes"].update(
            {"value": 8, "transition_debt": {
                "baseline": {"record_bytes": 100000},
                "remediation_owner": "FIXTURE-TREE.1"}}
        )

    def debt_owner_unresolvable(d):
        over_tighter_with_debt(d)
        d["control_plane"]["tighter_limit"]["record_bytes"]["transition_debt"][
            "remediation_owner"] = "NO-SUCH-TREE.9"

    def debt_baseline_too_low(d):
        over_tighter_with_debt(d)
        d["control_plane"]["tighter_limit"]["record_bytes"]["transition_debt"][
            "baseline"] = {"record_bytes": 1}

    def no_surfaces(d):
        d["surfaces"] = []

    def owner_blank(d):
        d["surfaces"][0]["owner"] = "   "

    # ---- the COMPLIANCE mutations (`-3.2`). Index 0 is `fixed_aggregate`, 1 is
    # `partitioned`, 2 is the `authority_governed` collection, 3 is `operation_bounded`.

    def aggregate_ceiling_breached(d):
        d["surfaces"][0]["limits"]["ceiling"]["bytes"] = 1

    def partitioned_aggregate_breached(d):
        d["surfaces"][1]["limits"]["aggregate"]["ceiling"]["bytes"] = 1

    def per_part_ceiling_breached(d):
        d["surfaces"][1]["limits"]["per_part"]["ceiling"]["bytes"] = 1

    def operation_per_part_breached(d):
        blk = d["surfaces"][3]["limits"]["containment"]["current_window"]["per_entry"]
        blk["ceiling"]["bytes"] = 1

    def ceiling_exactly_at_actual(d):
        # THE INCLUSIVE BOUNDARY. `actual == ceiling` must stay silent — the doctrine's
        # ceiling "rejects only `actual > ceiling`" — and a `>=` typo flips exactly this row.
        m = inv.measure("README.md")
        d["surfaces"][0]["limits"]["ceiling"] = dict(m)

    def ceiling_one_byte_under_actual(d):
        # THE OTHER HALF OF THE BOUNDARY PAIR. With `C5` this pins the comparison exactly:
        # equal is silent, one byte more fires. A rung-R1 sweep of the constant rather than
        # a mutation of the code, so `negative_control.sh`'s exit-9 class cannot occur.
        m = inv.measure("README.md")
        d["surfaces"][0]["limits"]["ceiling"] = dict(m)
        d["surfaces"][0]["limits"]["ceiling"]["bytes"] = m["bytes"] - 1

    def unknown_limits_kind(d):
        d["control_plane"]["identifier_domains"]["limits.kind"]["values"].append("improvised")
        d["surfaces"][0]["limits"]["kind"] = "improvised"

    def aggregate_ceiling_on_collection(d):
        d["surfaces"][2]["limits"]["kind"] = "fixed_aggregate"
        d["surfaces"][2]["limits"]["ceiling"] = {"lines": HUGE, "bytes": HUGE,
                                                 "max_line_bytes": HUGE}

    def selector_matches_nothing(d):
        d["surfaces"][1]["limits"]["part_selector"]["heading_level"] = 6

    def past_target_no_debt(d):
        d["surfaces"][0]["limits"]["milestones"]["warning"] = {"lines": 1, "bytes": 1}
        d["surfaces"][0]["limits"]["milestones"]["rollover_required"] = {"lines": 1, "bytes": 1}

    def past_target_with_debt(d):
        past_target_no_debt(d)
        d["surfaces"][0]["transition_debt"] = {"remediation_owner": "FIXTURE-TREE.1"}

    def debt_owner_done(d):
        past_target_with_debt(d)
        d["surfaces"][0]["transition_debt"]["remediation_owner"] = "FIXTURE-TREE.9"

    def debt_owner_deferred(d):
        past_target_with_debt(d)
        d["surfaces"][0]["transition_debt"]["remediation_owner"] = "FIXTURE-TREE.8"

    def unmet_owner_done(d):
        d["surfaces"][3]["limits"]["containment"]["current_window"]["owner"] = "FIXTURE-TREE.9"

    def unregistered_check(d):
        d["surfaces"][0]["generation_or_retrieval_checks"] = ["NOT-A-DOCTRINE"]

    def no_named_checks(d):
        del d["surfaces"][0]["generation_or_retrieval_checks"]

    def no_limits_anywhere(d):
        # Reached by a DIRECT call below, not through `_run_fixture`: an empty `limits`
        # block is `L9`'s breach, so the registry legs stop the run before the compliance
        # floor could ever be observed. A floor nothing can reach is a floor nobody has
        # tested, which is the shape `DOCTRINE_ENFORCEMENT.md` §9 is about.
        for record in d["surfaces"]:
            record["limits"] = {}

    # (id, mutation, expected exit, substring that must appear) — `None` mutation means
    # the untouched fixture, which must be SILENT. Exit-code discriminated throughout:
    # `TOOLBOX.md` §6 records that "nonzero means it fired" read a broken check as a
    # firing one and cost a control four PASSes it had not earned.
    rows: list[tuple[str, object, int, str]] = [
        ("S0  untouched fixture is silent", None, EXIT_OK, ""),
        ("F1  undeclared record key", add_unknown, EXIT_BREACH, "undeclared record key"),
        ("F2  missing required key", drop_required, EXIT_BREACH, "missing required record key"),
        ("F3  lifecycle outside doctrine table", bad_lifecycle, EXIT_BREACH, "outside the doctrine"),
        ("F4  kind outside declared domain", bad_kind, EXIT_BREACH, "kind 'folder'"),
        ("F5  limits.kind outside domain", bad_limits_kind, EXIT_BREACH, "limits.kind"),
        ("F6  absolute path", absolute_path, EXIT_BREACH, "is absolute"),
        ("F7  escaping path", escaping_path, EXIT_BREACH, "escapes the repository"),
        ("F8  declared path not tracked", untracked_path, EXIT_BREACH, "not a tracked file"),
        ("F9  collection with no member", collection_no_member, EXIT_BREACH, "no tracked member"),
        ("F10 no control plane at all", no_control_plane, EXIT_BREACH, "declares no `control_plane`"),
        ("F11 unrecognized schema", unknown_schema, EXIT_BREACH, "outside the declared domain"),
        ("F12 record keys not fail-closed", open_record_keys, EXIT_BREACH, "unknown: fail_closed"),
        ("F13 a fail-safe dimension missing", drop_dimension, EXIT_BREACH, "max_scalar_bytes is missing"),
        ("F14 refusal with no reason", bare_inapplicable, EXIT_BREACH, "with no reason"),
        ("F15 status outside its domain", bogus_status, EXIT_BREACH, "outside ['derived'"),
        ("F16 fail-safe actually breached", fail_safe_breach, EXIT_BREACH, "FAIL-SAFE: scalar_bytes"),
        ("F17 over tighter limit, no debt", over_tighter_no_debt, EXIT_BREACH, "no transition_debt"),
        ("F18 debt owner resolves to nothing", debt_owner_unresolvable, EXIT_BREACH, "resolves to no task-tree"),
        ("F19 debt baseline below actual", debt_baseline_too_low, EXIT_BREACH, "may never rise"),
        ("F20 owner present but blank", owner_blank, EXIT_BREACH, "names no owner"),
        ("T1  over tighter limit WITH debt is silent", over_tighter_with_debt, EXIT_OK, ""),
        ("E1  empty surfaces is a FAULT, not a pass", no_surfaces, EXIT_FAULT, "FLOOR"),
        # ---- C1 INCLUSIVE CEILINGS, one row per `limits.kind` path to a ceiling.
        ("C1  fixed_aggregate over its ceiling", aggregate_ceiling_breached,
         EXIT_BREACH, "CEILING: fixture-readme"),
        ("C2  partitioned over its AGGREGATE ceiling", partitioned_aggregate_breached,
         EXIT_BREACH, "CEILING: fixture-partitioned"),
        ("C3  partitioned over its PER-PART ceiling", per_part_ceiling_breached,
         EXIT_BREACH, "part(s) over the per-part bytes ceiling"),
        ("C4  operation_bounded over its per-part ceiling", operation_per_part_breached,
         EXIT_BREACH, "CEILING: fixture-operation"),
        ("C5  actual EXACTLY AT the ceiling is silent", ceiling_exactly_at_actual,
         EXIT_OK, ""),
        ("C5b actual ONE BYTE over the ceiling fires", ceiling_one_byte_under_actual,
         EXIT_BREACH, "CEILING: fixture-readme"),
        ("C6  a limits.kind with no ceiling handler FAULTS", unknown_limits_kind,
         EXIT_FAULT, "no ceiling handler"),
        ("C7  an aggregate ceiling on a COLLECTION FAULTS", aggregate_ceiling_on_collection,
         EXIT_FAULT, "collection carrying an AGGREGATE ceiling"),
        ("C8  a selector matching 0 parts FAULTS", selector_matches_nothing,
         EXIT_FAULT, "matched 0 parts"),
        # ---- C2 AN OWNED REMEDIATION.
        ("C9  past a target with NO transition_debt", past_target_no_debt,
         EXIT_BREACH, "enters no transition_debt"),
        ("C10 past a target WITH a live owner is silent", past_target_with_debt,
         EXIT_OK, ""),
        ("C11 debt owner has FINISHED", debt_owner_done,
         EXIT_BREACH, "is `done` — a node that has finished"),
        ("C12 a DEFERRED owner is silent (still has work)", debt_owner_deferred,
         EXIT_OK, ""),
        ("C13 an unmet requirement whose owner has finished", unmet_owner_done,
         EXIT_BREACH, "`current_window` requirement is still unmet"),
        # ---- C3 A NAMED CHECK MUST BE REGISTERED.
        ("C14 a named check that is not registered", unregistered_check,
         EXIT_BREACH, "DANGLING: fixture-readme"),
        ("C15 no record names any check at all", no_named_checks,
         EXIT_FAULT, "reads is absent everywhere"),
    ]

    print("live-doc-containment --self-test: constructed fixture (0047 rung R1), "
          "exit-code discriminated")
    failed = 0
    for name, fn, want_exit, want_text in rows:
        doc = _fixture() if fn is None else mutate(fn)
        code, breaches = _run_fixture(copy.deepcopy(doc), leaf_ids, tracked, statuses)
        got_exit = code if code == EXIT_FAULT else (EXIT_BREACH if breaches else EXIT_OK)
        blob = " || ".join(breaches)
        ok = got_exit == want_exit and (want_text in blob if want_text else not breaches)
        if not ok:
            failed += 1
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<44} exit {got_exit} "
              f"(want {want_exit}){'' if ok else '  <= ' + (blob[:150] or '<silent>')}")

    # The anti-vacuity row: the live tree must clear every FLOOR before any constructed
    # row is read, so a floor that can only trip on a fixture proves nothing about the
    # instrument in service (`lane_frontier_census.py`'s `F2`, same reason).
    try:
        doc, raw = load_registry()
        scalars, arrays = walk(doc)
        live_ok = bool(doc.get("surfaces")) and bool(scalars) and bool(arrays) \
            and len(lifecycle_domain()) >= 8
    except Fault as exc:
        live_ok, arrays, scalars = False, [], []
        print(f"  live floor probe faulted: {exc}")
    if not live_ok:
        failed += 1
    print(f"  {'PASS' if live_ok else 'FAIL'}  "
          f"{'S1  the LIVE registry clears every floor':<44} "
          f"records/scalars/arrays/classes non-empty")

    # L1/L2 PROVE THE ROWS ABOVE ARE LIVE RATHER THAN INERT, by rebinding the constant each
    # one turns on IN PROCESS and requiring its verdict to FLIP (`0047` rung R1 — no file is
    # touched, so *the mutation never landed* cannot occur). This is the discipline
    # `km_catalog_duplication_probe.py`'s `S9` and `frontier_integrity.py`'s `P1`-`P5` apply:
    # a row that passes for a predicate narrowed to a constant proves nothing.
    def verdict(fn) -> int:
        case = _fixture()
        fn(case)
        code, found = _run_fixture(copy.deepcopy(case), leaf_ids, tracked, statuses)
        return code if code == EXIT_FAULT else (EXIT_BREACH if found else EXIT_OK)

    global TERMINAL_STATUSES  # noqa: PLW0603 — the rebind IS the control
    keep_terminal, TERMINAL_STATUSES = TERMINAL_STATUSES, ()
    try:
        l1_ok = verdict(debt_owner_done) == EXIT_OK and verdict(unmet_owner_done) == EXIT_OK
    finally:
        TERMINAL_STATUSES = keep_terminal
    l1_ok = l1_ok and verdict(debt_owner_done) == EXIT_BREACH
    failed += 0 if l1_ok else 1
    print(f"  {'PASS' if l1_ok else 'FAIL'}  "
          f"{'L1  emptying TERMINAL_STATUSES silences C11/C13':<44} and restoring it fires again")

    keep_entry = AGGREGATE_CEILING["partitioned"]
    AGGREGATE_CEILING["partitioned"] = None
    try:
        l2_ok = (verdict(partitioned_aggregate_breached) == EXIT_OK
                 and verdict(aggregate_ceiling_breached) == EXIT_BREACH)
    finally:
        AGGREGATE_CEILING["partitioned"] = keep_entry
    l2_ok = l2_ok and verdict(partitioned_aggregate_breached) == EXIT_BREACH
    failed += 0 if l2_ok else 1
    print(f"  {'PASS' if l2_ok else 'FAIL'}  "
          f"{'L2  blanking the partitioned entry silences C2':<44} while C1 keeps firing")

    # C16 IS CALLED DIRECTLY, and the reason is the row itself: an empty `limits` block is
    # `L9`'s breach, so the registry legs stop the run and this floor is UNREACHABLE through
    # the normal path. A floor no row can reach is a floor nobody has tested.
    empty = _fixture()
    no_limits_anywhere(empty)
    try:
        check_compliance(empty, statuses)
        c16_ok, c16_why = False, "no Fault raised"
    except Fault as exc:
        c16_ok, c16_why = "FLOOR" in str(exc), str(exc)[:90]
    if not c16_ok:
        failed += 1
    print(f"  {'PASS' if c16_ok else 'FAIL'}  "
          f"{'C16 0 limited records FAULTS (direct call)':<44} exit 2 (want 2)"
          f"{'' if c16_ok else '  <= ' + c16_why}")

    # S2 IS THE COMPLIANCE HALF OF S1, and it is the row that keeps the fixture honest: a
    # constructed registry can satisfy a predicate the LIVE one never exercises. It asserts
    # only that the legs reach a verdict over the real tree with every counter non-zero —
    # never that the verdict is green, because it is not, and a row asserting today's
    # breach set would expire the day those breaches are repaired (the `-2.26` class).
    try:
        live_doc, _ = load_registry()
        _, live_stats = check_compliance(live_doc, node_statuses())
        s2_ok = (live_stats["limited"] > 0 and live_stats["aggregate_ceilings"] > 0
                 and live_stats["per_part_ceilings"] > 0 and live_stats["parts"] > 0
                 and live_stats["named_checks"] > 0
                 and set(live_stats["per_kind"]) <= set(AGGREGATE_CEILING))
        s2_why = ", ".join(f"{k}={v}" for k, v in sorted(live_stats.items())
                           if k != "per_kind")
    except Fault as exc:
        s2_ok, s2_why = False, str(exc)[:90]
    if not s2_ok:
        failed += 1
    print(f"  {'PASS' if s2_ok else 'FAIL'}  "
          f"{'S2  the LIVE tree clears every compliance floor':<44} {s2_why}")

    print(f"live-doc-containment --self-test: {len(rows) + 5} row(s), {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_BREACH


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--self-test", action="store_true",
                    help="run the constructed-fixture rows instead of checking the tree")
    args = ap.parse_args()
    try:
        return self_test() if args.self_test else run()
    except Fault as exc:
        print(f"live-doc-containment: INSTRUMENT FAULT: {exc}", file=sys.stderr)
        print("live-doc-containment: this is exit 2 — the check could not reach a verdict, "
              "which is NOT the same as the repository being non-compliant.", file=sys.stderr)
        return EXIT_FAULT
    except Exception as exc:  # noqa: BLE001 — the whole point: never a traceback
        print(f"live-doc-containment: INSTRUMENT FAULT: unexpected "
              f"{type(exc).__name__}: {exc}", file=sys.stderr)
        print("live-doc-containment: this is exit 2 — see the `.10d` named input in this "
              "file's docstring; a crash must never read as a breach.", file=sys.stderr)
        return EXIT_FAULT


if __name__ == "__main__":
    sys.exit(main())
