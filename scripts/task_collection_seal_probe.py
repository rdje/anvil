#!/usr/bin/env python3
"""Measure what a member LEAVING `docs/tasks/` would cost — before a byte moves.

LIVE_DOCUMENT_SIZE_CONTAINMENT.md's atomic protocol puts the proof first: step 2
classifies retained information *before* step 3 writes anything, and rule 5 requires a
duplicate PROVED rather than argued. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b` owns
that proof for this collection and names two candidate operations —

  (a) SEAL THE CLOSED TREES: a tree's file leaves the live collection at terminal status,
      retained under an ARCHIVE-RETRIEVAL descriptor (`.10b`'s operation on the INDEX,
      applied to the COLLECTION);
  (b) SPLIT AN OVERSIZED FILE into two trees, additively.

— and says the MEASUREMENT picks between them. This is that measurement.

WHAT IT MEASURES, AND WHY THE SECOND HALF IS THE INTERESTING ONE. The first half is the
collection profile every containment leaf needs: members, terminal/open split, aggregate
bytes, and how many parts sit past the registry's own per-part target. The second half is
the DEPARTURE COST — what stops working when a member is no longer a file in the tree —
and it exists because `docs/tasks/` is not what an archive candidate usually is. A closed
tree's file is not rarely-read evidence: it is the RESOLUTION TABLE for the work-unit id,
the join key `MEMORY_ARCHITECTURE.md` §8 mandates in every commit subject, and the token
`.4b2a` designated as the ONLY bound on all 14 `maintained_reference` surfaces. Git history
goes on citing a closed tree's ids forever, so a member that leaves takes those citations'
referent with it.

FOUR INDEPENDENT LEGS, reported separately and never summed — they count different things
about the same departure, and forcing disjoint arithmetic onto overlapping products is what
the doctrine's step 4 forbids by name:

  * AUTHORITY — governed-era commit-touch events over the `authority_governed` surfaces
    whose subject id resolves today and would not after the departure. This is the leg
    `live_doc_inventory.py --authority` FAILS CLOSED on (leaf `.20`), so a nonzero count
    here is a red gate in the commit that performs the seal, not a cosmetic loss.
  * OWNER — registry owner / remediation-owner ids that resolve into the departing set.
    `--debt`, `--partitions`, `--operations` and `--authority` all resolve owners against
    `docs/tasks/` rather than trusting the string.
  * PATH — tracked files OUTSIDE `docs/tasks/` that cite `docs/tasks/<TREE>.md` for a
    departing tree. Each becomes a dead pointer.
  * ID — tracked files naming a departing tree's id token at all. These do not break
    mechanically; they lose their referent, which is the failure `0056` governs.

WHAT IT IS NOT. Not a gate, and deliberately absent from `scripts/check_doctrines.sh`: the
exit code reports INSTRUMENT health — a broken extractor, a floor tripped — and never the
repository's compliance, the line `TOOLBOX.md` §10 draws for `--census` and `task_tree_digest.py`.
A departure cost of 206 events is a FINDING, printed at exit 0; a citation scan that matches
nothing anywhere is a BROKEN INSTRUMENT, and exits 1.

THE FLOORS ARE SCOPED TO THE EXTRACTOR, NOT TO THE SELECTION — the lesson `.10c1` paid for
and `.16a` re-paid ([[an-anti-vacuity-floor-must-be-scoped-to-its-construct]]). `--seal-set
none` legitimately reports zero on every leg, so a floor on "the cost is zero" would fire on
correct input. Each extractor is therefore floored against its own universe (every tree,
whatever is selected), and the selection only decides what is REPORTED.

NOTHING HERE IS RE-TYPED. The per-part target comes from `docs/live-doc-registry.json`, the
work-unit-id pattern from `.githooks/commit-msg`, the governed era from `git log
--diff-filter=A`, the node ids from the same `LEAF_ID_RE` the owner checks resolve against,
and a task file is parsed by `task_tree_digest.parse_tree`. One mechanism, never two
(`feedback_full_factorization`).

Deterministic: sorted input, no clock, no randomness, repo-relative paths only. Reads the
repository and git; mutates nothing (`DOCTRINE_ENFORCEMENT.md` §4).
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# The primitives are IMPORTED from the modules that own them rather than re-derived here.
# A forked status parser or a forked unit-id pattern would have to be re-taught every
# lesson its original already carries -- and the whole point of this probe is that the
# things it measures are the things OTHER checks resolve against.
from live_doc_inventory import (  # noqa: E402
    LEAF_ID_RE,
    REGISTRY,
    RENAME_SAFE,
    TASK_INDEX,
    _hook_era,
    _hook_subject_pattern,
    sh,
    task_index_paths,
)
from task_tree_digest import parse_tree  # noqa: E402

TASKS = "docs/tasks"
SURFACE = "docs/tasks/"
TEMPLATE = "docs/tasks/TEMPLATE.md"

# The seal boundary, and it diverges from `task_tree_digest.CLOSED_STATUSES` by one value
# ON PURPOSE. `.10b` set this boundary for the index rows and stated the reason: `deferred`
# is UNFINISHED work, so a deferred tree has not reached a terminal status and does not
# leave. Re-using the digest's set here would silently seal `OVERFLOW-DESTINATION-INSTRUMENTATION`
# and quietly move the boundary a landed leaf derived.
#
# `sealed` joined it at `.16b3a` (`0062`), which made that status terminal for the live window
# in `docs/TASK_TREE.md` itself: a sealed tree takes no further writes, which is exactly the
# property this set selects on. Leaving it out would have let two surfaces disagree about what
# "terminal" means — the shadow class `0033` exists to remove.
TERMINAL_STATUSES = {"done", "closed", "superseded", "sealed"}

# A tree id is uppercase letters/digits/hyphens with at least one hyphen -- the shape
# `docs/TASK_TREE.md` "ID Rules" fixes. Bounded on both sides so `PHASE-4` inside
# `PHASE-4-HIERARCHY` is not counted as a separate tree.
TREE_TOKEN_RE = re.compile(r"(?<![A-Za-z0-9-])([A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+)(?![A-Za-z0-9-])")
TASK_PATH_RE = re.compile(r"docs/tasks/([A-Z][A-Z0-9-]+)\.md")


# --------------------------------------------------------------------------- collection


def members() -> list[dict]:
    """Every part of the collection, with the axes the registry's target is stated on.

    `TEMPLATE.md` is excluded because the registry excludes it, and says why: it IS the
    per-part contract in executable form, so holding it to the per-part budget is circular.
    """
    paths = sorted(
        p for p in sh("git", "ls-files", TASKS).splitlines()
        if p.endswith(".md") and p != TEMPLATE
    )
    out = []
    for p in paths:
        with open(os.path.join(ROOT, p), "rb") as fh:
            blob = fh.read()
        lines = blob.split(b"\n")
        if lines and lines[-1] == b"":
            lines = lines[:-1]
        tree = parse_tree(p)
        out.append({
            "path": p,
            "tree": os.path.basename(p)[:-3],
            "status": tree["status"] or "?",
            "lines": len(lines),
            "bytes": len(blob),
            # Raw content bytes, LF and an optional preceding CR excluded -- the doctrine's
            # own "measure raw content bytes deterministically" clause.
            "max_line_bytes": max((len(ln.rstrip(b"\r")) for ln in lines), default=0),
        })
    return out


def per_part_target() -> dict:
    """The three-axis target, read from the registry that declares it — never re-typed."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg["surfaces"]:
        if rec.get("path") == SURFACE:
            return rec["limits"]["per_part"]["health_target"]
    raise SystemExit(
        f"task-collection-seal: FLOOR: {REGISTRY} declares no record for {SURFACE} — "
        "the registry reader is broken, not the repository"
    )


def over_target(m: dict, target: dict) -> list[str]:
    return [ax for ax in ("lines", "bytes", "max_line_bytes") if m[ax] > target[ax]]


# ------------------------------------------------------------------------ departure cost


def declared_ids(paths: list[str]) -> set[str]:
    """Every node id DECLARED by these task files — the domain the owner checks resolve in."""
    ids: set[str] = set()
    for p in paths:
        with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
            ids |= set(LEAF_ID_RE.findall(fh.read()))
    return ids


def authority_leg(all_paths: list[str], staying: list[str]) -> dict:
    """Governed-era commit-touch events that resolve today and would not after departure.

    This mirrors `live_doc_inventory.authority_residue()` exactly — same pattern source,
    same era derivation, same surface set, same DOMAIN — and then asks it twice: once
    against the domain as it stands, once against the domain a departure would leave.
    The difference is the cost.

    THE DOMAIN INCLUDES THE FRONT-DOOR INDEX SINCE `.16b1`, and that is the measurement
    this probe exists to move. `live_doc_inventory.task_leaf_ids()` resolves owner ids in
    the union of the collection's files and `docs/TASK_TREE_INDEX.md`; the index is not a
    member, so no selection can make it depart, and the ids it carries stay resolvable
    after any seal. Reading only the files here would report a cost the repository no
    longer pays — a probe measuring the world before the repair.
    """
    pattern, _ = _hook_subject_pattern()
    era = _hook_era()
    governed = set(sh("git", "rev-list", f"{era}..HEAD").split()) | {era}
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    surfaces = sorted(
        rec["path"] for rec in reg["surfaces"]
        if (rec.get("limits") or {}).get("kind") == "authority_governed"
    )
    # THE FRONT DOOR IS A SET SINCE `-2.6b2` (decision `0080`) — the root plus a trie of
    # bounded id shards — and the path list is IMPORTED from the module that owns the domain
    # rather than derived a second time here, so the two cannot drift. Reading the root alone
    # floored loudly the moment the shards landed, which is the good failure mode and is what
    # `-2.6b1`'s census listed this file for.
    index_paths = task_index_paths()
    index_ids = declared_ids(index_paths)
    if not index_ids:
        raise SystemExit(
            f"task-collection-seal: FLOOR: 0 node ids parsed from {TASK_INDEX} and its "
            f"{len(index_paths) - 1} shard(s) — the front-door index carries the id domain, "
            "so an empty read is a broken extractor, not an empty domain"
        )
    ids_all = declared_ids(all_paths) | index_ids
    ids_stay = declared_ids(staying) | index_ids

    touched = resolved_now = resolved_after = 0
    broken: collections.Counter = collections.Counter()
    for path in surfaces:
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
                continue
            token = m.group(0).rstrip().rstrip("—:-").strip()
            if token in ids_all:
                resolved_now += 1
                if token in ids_stay:
                    resolved_after += 1
                else:
                    broken[token.split(".")[0]] += 1
            elif token in ids_stay:  # pragma: no cover - ids_stay ⊆ ids_all by construction
                resolved_after += 1
    return {
        "surfaces": len(surfaces), "events": touched,
        "resolves_now": resolved_now, "resolves_after": resolved_after,
        "broken": resolved_now - resolved_after, "by_tree": broken,
        "ids_all": len(ids_all), "ids_after": len(ids_stay),
        "ids_in_index": len(index_ids),
        # The ids the departing FILES declare — reported beside the domain figures so a
        # reader sees both what leaves and what the index still holds. Without `.16b1`
        # these two numbers were the same thing; that they now differ IS the repair.
        "ids_departing": len(declared_ids([p for p in all_paths if p not in staying])),
    }


def owner_leg(departing: set[str], all_paths: list[str]) -> dict:
    """Registry owner ids whose tree is departing — resolved, never pattern-matched."""
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        raw = fh.read()
    ids_all = declared_ids(all_paths)
    cited = {tok for tok in re.findall(r'"([A-Z][A-Z0-9-]+(?:\.[0-9A-Za-z-]+)+)"', raw)
             if tok in ids_all}
    hit = sorted(t for t in cited if t.split(".")[0] in departing)
    return {"cited": len(cited), "broken": len(hit), "ids": hit}


def citation_legs(departing: set[str], every_tree: set[str]) -> dict:
    """Tracked files outside the collection that cite a tree by PATH or by ID.

    Both counters are computed over EVERY tree, not only the departing ones, so the floor
    below asks whether the extractor works rather than whether this selection is cheap.

    `docs/TASK_TREE_INDEX.md` IS EXCLUDED, and the exclusion is a claim rather than a
    convenience, so it is stated: that file is GENERATED from the collection by the very
    operation whose cost is being measured, so its pointers are re-derived rather than
    orphaned. Counting them would measure the generator, not the departure. It is the
    only exclusion, it is named rather than pattern-matched, and control row `P` proves
    the scan still counts every other tracked file.
    """
    index_set = set(task_index_paths())
    tracked = sorted(p for p in sh("git", "ls-files").splitlines()
                     if not p.startswith(TASKS + "/") and p not in index_set)
    path_all = path_hit = id_all = id_hit = 0
    path_trees: collections.Counter = collections.Counter()
    id_trees: collections.Counter = collections.Counter()
    path_files: set[str] = set()
    id_files: set[str] = set()
    for p in tracked:
        full = os.path.join(ROOT, p)
        if not os.path.isfile(full):
            continue
        try:
            with open(full, encoding="utf-8") as fh:
                text = fh.read()
        except (UnicodeDecodeError, OSError):
            continue  # a binary or unreadable tracked file cites nothing
        for m in TASK_PATH_RE.finditer(text):
            if m.group(1) not in every_tree:
                continue
            path_all += 1
            if m.group(1) in departing:
                path_hit += 1
                path_trees[m.group(1)] += 1
                path_files.add(p)
        for m in TREE_TOKEN_RE.finditer(text):
            if m.group(1) not in every_tree:
                continue
            id_all += 1
            if m.group(1) in departing:
                id_hit += 1
                id_trees[m.group(1)] += 1
                id_files.add(p)
    return {
        "path": {"universe": path_all, "broken": path_hit, "by_tree": path_trees,
                 "files": sorted(path_files)},
        "id": {"universe": id_all, "orphaned": id_hit, "by_tree": id_trees,
               "files": sorted(id_files)},
        "scanned": len(tracked),
    }


# ------------------------------------------------------------------------------- report


class BadSelection(Exception):
    """A caller naming a tree that does not exist — a USAGE error, never a floor.

    Discriminated from a floor on purpose: a floor exits 1 and means *the instrument is
    broken*, so collapsing "you asked for a tree I do not have" into the same code would
    let a typo read as a broken extractor. `task_tree_digest.py` draws the same line.
    """


def select(rows: list[dict], spec: list[str]) -> set[str]:
    known = {r["tree"] for r in rows}
    if spec == ["terminal"]:
        return {r["tree"] for r in rows if r["status"] in TERMINAL_STATUSES}
    if spec == ["open"]:
        return {r["tree"] for r in rows if r["status"] not in TERMINAL_STATUSES}
    if spec == ["all"]:
        return set(known)
    if spec == ["none"]:
        return set()
    unknown = [t for t in spec if t not in known]
    if unknown:
        raise BadSelection(", ".join(unknown))
    return set(spec)


def _top(counter: collections.Counter, n: int) -> str:
    return ", ".join(f"{k} ({v})" for k, v in counter.most_common(n)) or "(none)"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--seal-set", nargs="+", default=["terminal"], metavar="SPEC",
                    help="terminal (default) | open | all | none | <TREE>…  — the members "
                         "whose departure is costed. A rung-R1 parameter sweep: moving this "
                         "proves every leg is live with no file to mutate (0047).")
    ap.add_argument("--top", type=int, default=10, metavar="N",
                    help="how many trees to name per leg (default 10)")
    ap.add_argument("--json", action="store_true", help="machine-readable output")
    args = ap.parse_args()

    rows = members()
    if not rows:
        print(f"task-collection-seal: FLOOR: 0 members parsed from {TASKS}/ — the member "
              "selector is broken, not the repository", file=sys.stderr)
        return 1
    if not any(r["status"] != "?" for r in rows):
        print(f"task-collection-seal: FLOOR: none of {len(rows)} member(s) declares a "
              "`- Status:` — the status extractor is broken", file=sys.stderr)
        return 1

    target = per_part_target()
    every = {r["tree"] for r in rows}
    try:
        departing = select(rows, args.seal_set)
    except BadSelection as exc:
        print(f"task-collection-seal: no such tree(s): {exc}", file=sys.stderr)
        return 2
    staying = [r["path"] for r in rows if r["tree"] not in departing]
    all_paths = [r["path"] for r in rows]

    auth = authority_leg(all_paths, staying)
    if auth["events"] == 0:
        print("task-collection-seal: FLOOR: 0 governed-era commit-touch events over "
              f"{auth['surfaces']} authority-governed surface(s) — the git walk is broken, "
              "not the repository", file=sys.stderr)
        return 1
    own = owner_leg(departing, all_paths)
    cit = citation_legs(departing, every)
    if cit["path"]["universe"] == 0 or cit["id"]["universe"] == 0:
        print(f"task-collection-seal: FLOOR: scanning {cit['scanned']} tracked file(s) "
              f"found {cit['path']['universe']} path and {cit['id']['universe']} id "
              "citation(s) of ANY tree — the citation extractor is broken, not the "
              "repository", file=sys.stderr)
        return 1

    term = [r for r in rows if r["status"] in TERMINAL_STATUSES]
    over = [r for r in rows if over_target(r, target)]
    dep_rows = [r for r in rows if r["tree"] in departing]

    if args.json:
        json.dump({
            "target": target,
            "members": rows,
            "seal_set": sorted(departing),
            "authority": {k: (dict(v) if isinstance(v, collections.Counter) else v)
                          for k, v in auth.items()},
            "owner": own,
            "path_citations": {"universe": cit["path"]["universe"],
                               "broken": cit["path"]["broken"],
                               "by_tree": dict(cit["path"]["by_tree"]),
                               "files": cit["path"]["files"]},
            "id_citations": {"universe": cit["id"]["universe"],
                             "orphaned": cit["id"]["orphaned"],
                             "by_tree": dict(cit["id"]["by_tree"]),
                             "files": cit["id"]["files"]},
        }, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    print(f"COLLECTION  {SURFACE}   (per-part target read from {REGISTRY}: "
          f"{target['lines']} lines / {target['bytes']:,} B / {target['max_line_bytes']} B max line)")
    print(f"  members            {len(rows):>10}   aggregate {sum(r['bytes'] for r in rows):>12,} B")
    print(f"    terminal         {len(term):>10}   aggregate "
          f"{sum(r['bytes'] for r in term):>12,} B")
    print(f"    open             {len(rows) - len(term):>10}   aggregate "
          f"{sum(r['bytes'] for r in rows) - sum(r['bytes'] for r in term):>12,} B")
    print(f"  past per-part target {len(over):>8}   aggregate {sum(r['bytes'] for r in over):>12,} B")
    print()
    print(f"  worst {min(args.top, len(rows))} parts by bytes (the per-part dimension a SPLIT addresses):")
    for r in sorted(rows, key=lambda x: -x["bytes"])[:args.top]:
        print(f"    {r['bytes']:>9,} B {r['lines']:>5} lines  max-line {r['max_line_bytes']:>6,}  "
              f"[{r['status']:<9}] {r['tree']}")
    print()
    print(f"DEPARTURE COST   seal-set = {' '.join(args.seal_set)}   "
          f"({len(dep_rows)} member(s), {sum(r['bytes'] for r in dep_rows):,} B, "
          f"{auth['ids_departing']} declared node id(s) leaving the collection)")
    print(f"  AUTHORITY  {auth['broken']:>6} of {auth['resolves_now']} resolving governed-era "
          f"commit-touch events over {auth['surfaces']} surfaces would STOP resolving")
    print(f"             {'':>6}   → --authority fails closed on a nonzero residue (leaf .20)")
    print(f"             {'':>6}   domain = the collection's files ∪ {TASK_INDEX} "
          f"({auth['ids_in_index']} ids, .16b1); the index is not a member and cannot depart")
    print(f"             {'':>6}   {_top(auth['by_tree'], args.top)}")
    print(f"  OWNER      {own['broken']:>6} of {own['cited']} registry owner id(s) would stop "
          f"resolving   {', '.join(own['ids']) or '(none)'}")
    print(f"  PATH       {cit['path']['broken']:>6} of {cit['path']['universe']} "
          f"`docs/tasks/<TREE>.md` citation(s) in {len(cit['path']['files'])} tracked file(s) "
          "would go dead")
    print(f"             {'':>6}   {_top(cit['path']['by_tree'], args.top)}")
    print(f"  ID         {cit['id']['orphaned']:>6} of {cit['id']['universe']} tree-id "
          f"mention(s) in {len(cit['id']['files'])} tracked file(s) would lose their referent")
    print(f"             {'':>6}   {_top(cit['id']['by_tree'], args.top)}")
    print()
    print("  The four legs count different things about one departure and are NOT summed — "
          "the doctrine's")
    print("  step 4 forbids forcing disjoint arithmetic onto overlapping products. "
          "Exit code is INSTRUMENT")
    print("  health, never the repository's compliance: a large cost is a finding, "
          "printed at exit 0.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
