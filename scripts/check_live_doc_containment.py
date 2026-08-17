#!/usr/bin/env python3
"""The live-document containment checker — REGISTRY-VALIDITY legs.

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` *Registry and mechanical enforcement* asks for
**one** deterministic checker over a data-only registry, run on the resulting tree for
every commit and CI build. This is that checker. It lands in two leaves and this file
is the first half:

  * `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7a` — **this file**: the registry read as
    a DOCUMENT. Is the control plane there, well-formed and honoured? Are the identifier
    domains closed? Does an undeclared record key fail closed? Do the declared paths
    exist?
  * `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.7b` — the COMPLIANCE legs: does each
    surface actually sit inside the limits its record declares?

**WHY THAT ORDER, AND WHY IT IS NOT MERELY TIDINESS.** A compliance leg asserts surfaces
against *declarations*. Run over a control plane nothing has validated, it reports green
across records whose `limits` blocks may be missing, malformed or unbounded — and nobody
learns which. That is `DOCTRINE_ENFORCEMENT.md` §9's vacuous pass arriving through the
**input** rather than through the predicate, which is the one direction its *delete the
subject* test cannot find: the subject is still there, and it is the *authority over the
subject* that is missing. So the registry is proved finite first.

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


# ---------------------------------------------------------------------------- checks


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
          "every record's domains, keys and paths hold")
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
                "limits.kind": {"values": ["fixed_aggregate"]},
            },
            "record_keys": {
                "unknown": "fail_closed",
                "required": ["surface_id", "path", "kind", "lifecycle", "owner", "limits"],
                "optional": ["transition_debt"],
            },
        },
        "surfaces": [
            {
                "surface_id": "fixture-readme",
                "path": "README.md",
                "kind": "singleton",
                "lifecycle": "bounded_snapshot",
                "owner": "fixture",
                "limits": {"kind": "fixed_aggregate"},
            }
        ],
    }


def _run_fixture(doc: dict, leaf_ids: set[str], tracked: set[str]) -> tuple[int, list[str]]:
    """Run the legs over a constructed registry, returning (exit code, breaches)."""
    raw = canonical_bytes(doc)
    try:
        return EXIT_OK, check_registry(doc, raw, leaf_ids, tracked)
    except Fault as exc:
        return EXIT_FAULT, [str(exc)]


def self_test() -> int:
    import copy

    leaf_ids = {"FIXTURE-TREE.1"}
    tracked = {"README.md", "docs/tasks/FIXTURE-TREE.md"}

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
    ]

    print("live-doc-containment --self-test: constructed fixture (0047 rung R1), "
          "exit-code discriminated")
    failed = 0
    for name, fn, want_exit, want_text in rows:
        doc = _fixture() if fn is None else mutate(fn)
        code, breaches = _run_fixture(copy.deepcopy(doc), leaf_ids, tracked)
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

    print(f"live-doc-containment --self-test: {len(rows) + 1} row(s), {failed} failed")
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
