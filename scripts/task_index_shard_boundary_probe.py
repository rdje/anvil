#!/usr/bin/env python3
"""CANDIDATE SHARD BOUNDARIES for `docs/TASK_TREE_INDEX.md`, and whether a trie bounds every file.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6a`. The `generated_projection` class requires a
**bounded root view** and **bounded shards**, and `docs/live-doc-registry.json` records both
`unmet` for this surface with the owner `-2.6`. `-2.6` re-confirmed the adopted premise, found
both of its measured claims false, and split rather than shard. This is the tracked producer
that leaf's acceptance requires, promoted so no figure in the ruling rests on ad-hoc work
([`0075`](../docs/decisions/0075-a-proximity-predicate-is-not-an-endpoint-binding.md)'s leg-3
breach, and `-2.37`'s repayment of it).

THE BASIS IS PRINTED ABOVE EVERY FIGURE, AND THAT IS THE POINT OF THE INSTRUMENT RATHER THAN A
COURTESY. This surface is GENERATED from `docs/tasks/`, so **the commit that registers a node id
changes it** — and a leaf that registers work while measuring it publishes a figure that
reproduces at no commit. That is not hypothetical: `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.24`
published `850 lines / 42,167 B` for this file and **none of the commits that have touched it
measures either number** (`-2.6`, swept by execution), which is `-2.40`'s class a third time.
`0047` prefers removing the need over watching harder, so the basis is read from the artifact's
own headings, printed first, and CROSS-CHECKED against this probe's own walk.

FIVE LEGS, NEVER SUMMED.

  BASIS       the members and node ids the artifact DECLARES about itself, cross-checked against
              what this probe parses. A disagreement is a floor, not a footnote.

  PARTITION   five candidate boundaries over the id domain, each reported by bucket count,
              worst-bucket bytes and share, and the singleton tail. Two of them are the ones the
              registry's own `bounding_operation` names, and both are reported here so the
              refutation is a measurement rather than an argument.

  TOTALITY    is the discriminator sequence TOTAL? The tree id alone is not — every id of one
              member shares it — so a trie keyed on it reaches a node it cannot divide, and an
              undividable node is an unbounded file wearing a bound. Reported in three steps.

  TRIE        if every emitted id-domain file is a bounded node of a trie over each id's own
              token sequence, does a bound hold? File count, depth, largest node, nodes over the
              bound, and nodes that could NOT be split.

  ROOT        the root file under the ruled shape — preamble + identity table + the id-domain
              index — against the same bound, plus the member CAPACITY that leaves. A capacity is
              not a bound and is labelled as one.

THE AXIS IS RAW FILE BYTES, INCLUDING THE LF, AND THE CHOICE IS MEASURED RATHER THAN CASUAL.
The bound reused here is `0070`'s one-call-readability figure, and the check that enforces it on
the sibling surface measures `wc -c` — *"the bound is on the FILE a reader opens"*
(`knowledge-map/scripts/check_knowledge_map.sh`). The doctrine's *"excluding LF and an optional
preceding CR"* clause governs per-part health targets, which is the axis `-2.37` was corrected
on; it is a different axis from this one, and mixing them is how a 96.2 % reading becomes a
99.1 % one. Both are printed so neither can be quoted as the other.

THE COST MODEL IS A LOWER BOUND EXCEPT FOR ONE TERM, AND THAT TERM IS WHY. `0076`'s probe
modelled node sizes as row bytes alone and warned that per-file header bytes were missing; here
that omission would change the ANSWER rather than shade it — the id domain is within a few
hundred bytes of the bound, so whether a shard carries a header decides whether the trie splits
at all. So the header is modelled explicitly, as a declared constant with a `--shard-header`
sweep (rung R1), and it is the only term that is not a direct measurement.

FLOORS, because an extractor that matches nothing reads exactly like a bounded surface
(`TOOLBOX.md` §7): zero members, zero ids, a declared count disagreeing with the walk, an id
whose tree-id prefix names no declared member, or a bound below the widest single row each abort
by name at **exit 2** — distinct from any verdict, which `-2.35` exists because one instrument
got wrong.

NOT A GATE, and it changes nothing: it reads the committed artifact and mutates no file. The
generator, `ENUMERATION-PARITY`'s pairs, the hook and the registry are `-2.6b`'s to change.

Deterministic: no clock, no randomness, no network; every grouping is sorted before it is
counted, so no dict order reaches the output (`DOCTRINE_ENFORCEMENT.md` §4). Paths are
repository-root-relative.
"""

from __future__ import annotations

import argparse
import collections
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INDEX = "docs/TASK_TREE_INDEX.md"

# The two fenced sets `ENUMERATION-PARITY` pairs 8 and 9 read. Named in
# `scripts/gen_task_index.py` and in `scripts/check_enumeration_parity.sh`; a fence is what
# stops that check degrading back to whole-file matching (decision `0037`).
IDENTITY_SET = "task-tree-identity"
ID_DOMAIN_SET = "task-node-ids"

# THE ARTIFACT'S OWN DECLARED COUNTS — oracles this probe DID NOT BUILD
# (`CLAIM_VERIFICATION.md` §3 leg 2, and `0076`'s *when an artifact states a fact about itself,
# that fact is a free floor*). The generator writes both headings, so an extractor that drifts
# from them fails loudly instead of reporting a smaller surface.
MEMBERS_HEADING = re.compile(r"^## Members \(([0-9]+)\)\s*$", re.M)
DOMAIN_HEADING = re.compile(r"^## Node id domain \(([0-9]+)\)\s*$", re.M)

# The identity tuple, in the order the index publishes it. Lane and continuation are `[^|]*`
# rather than `.*` for the reason `check_enumeration_parity.sh` states: two greedy groups in one
# row pattern mis-split silently the day a seventh column appears.
IDENTITY_ROW = re.compile(
    r"^\| `([^`]+)` \| `([^`]+)` \| ([^|]*) \| ([0-9]+) \| "
    r"\[([a-z]+)\]\(([^)]*)\) \| ([^|]*) \|$"
)
# `live_doc_inventory.LEAF_ID_RE` said here in the shape the index emits.
ID_ROW = re.compile(r"^- ID: `([A-Z][A-Z0-9-]+(?:\.[0-9A-Za-z-]+)*)`")

# THE PER-SHARD BOUND IS REUSED, NEVER MINTED. `0070` derived `MEMORY.md`'s 32,768 B cap from
# ONE-CALL READABILITY, and `0076` §(2) transferred it to a knowledge-map shard on the CONTRACT
# PROPERTY rather than on the subject: *a shard exists to be read in one call*. A node-id shard
# exists for exactly that — a reader holding one id opens one file — so the number transfers with
# the property. `.19`, `0068` and `0036` §(c) forbid fitting a bound to today's member count, and
# this one is independent of it. Swept, so no row of the control can pass by agreeing with it.
DEFAULT_BOUND = 32768

# THE MODELLED PER-FILE HEADER, and the one term here that is not a measurement. A shard must
# carry a title, a generated-file note naming its regenerator, and the fenced-set markers the
# parity pair reads — the root's own equivalents measure 2,341 B, and a shard's are a fraction of
# that because the contract prose stays at the root. 384 B is the reviewed content-line width
# this repository already uses as its per-row unit (`0069`, `.4b1`), taken here as a deliberately
# GENEROUS allowance rather than a fitted one: over-stating it can only make the trie split
# earlier, which is the safe direction for a bound. Swept by `--shard-header`.
DEFAULT_SHARD_HEADER = 384

# The registry's `root_view.bounding_operation` names this partition as *"the obvious"* one.
# `-2.6` measured it empty; it is reported here so the refutation is re-runnable.
TERMINAL_STATUSES = ("done", "closed", "sealed", "superseded")


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


# --------------------------------------------------------------------------- reading


def read_index(path: str = INDEX) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        return fh.read()


def shard_dir(path: str = INDEX) -> str:
    """Where a sharded set would live, derived from the index path exactly as
    `km_shard_boundary_probe.shard_dir` derives the map's — never a second copy of a name."""
    return path[:-3] + "-shards" if path.endswith(".md") else path + "-shards"


def head_rev() -> str:
    """`HEAD`, for the BASIS line. Not a floor: an unavailable git makes the basis less
    quotable, not the measurement wrong."""
    try:
        out = subprocess.run(["git", "-C", ROOT, "rev-parse", "--short", "HEAD"],
                             capture_output=True, text=True, check=True)
        return out.stdout.strip() or "unknown"
    except Exception:                                    # noqa: BLE001 - reporting only
        return "unknown"


def fenced(text: str, setid: str, required: bool = True) -> list[str]:
    """The lines inside one declared fence, exclusive of the markers.

    Reads the same region `check_enumeration_parity.sh`'s `fenced_region` reads, so the two
    cannot come to disagree about what a declared set is. A MISSING fence is a hard failure
    there and a floor here, for the same reason — except where the caller says the fence may
    legitimately live elsewhere, which is the shape `-2.6b2` emitted.
    """
    m = re.search(rf"<!--enum:{setid}-->\n(.*?)\n<!--/enum:{setid}-->", text, re.S)
    if not m:
        if not required:
            return []
        raise Floor(f"the fence {setid!r} is absent — the artifact's section shape changed and "
                    "this extractor reads a ghost")
    return m.group(1).split("\n")


def read_shards(path: str = INDEX) -> list[str]:
    """Every emitted shard, in sorted order.

    Empty when the domain is small enough that the root still carries it inline, which is the
    shape this probe was first written against and which the generator still emits — so both
    are read, the same choice `km_shard_boundary_probe.rows_of` makes for the map.
    """
    d = os.path.join(ROOT, shard_dir(path))
    if not os.path.isdir(d):
        return []
    return [open(os.path.join(d, n), encoding="utf-8").read()
            for n in sorted(os.listdir(d)) if n.endswith(".md")]


def raw_bytes(line: str) -> int:
    """One emitted line on the axis the reused bound is ENFORCED on: its bytes plus the LF.

    `check_knowledge_map.sh` measures `wc -c`, so this is the quantity that decides whether a
    file is inside the bound. The doctrine's content axis (LF excluded) is reported beside it and
    never mixed with it.
    """
    return len(line.encode("utf-8")) + 1


def parse_text(text: str, shards: list[str] | None = None) -> dict:
    """Both declared sets, from TEXT — and from the SHARD SET where the generator now puts one.

    Split out from the file reader deliberately: `-2.28` measured a live gate whose eleven
    control rows constructed their own input and therefore never executed the extractor at all,
    so every self-test row below that can parse text does.

    `shards` IS PASSED EXPLICITLY RATHER THAN DISCOVERED, so a constructed self-test cannot
    silently fall back onto the live repository and report a floor that did not fire — the
    guard `km_shard_boundary_probe.rows_of` carries for the same reason.
    """
    members = []
    for line in fenced(text, IDENTITY_SET):
        m = IDENTITY_ROW.match(line)
        if m:
            members.append({
                "tree": m.group(1),
                "status": m.group(2),
                "lane": m.group(3),
                "nodes": int(m.group(4)),
                "state": m.group(5),
                "locator": m.group(6),
                "continuation": m.group(7),
                "bytes": raw_bytes(line),
                "content_bytes": len(line.encode("utf-8")),
            })
    ids = []
    id_lines = fenced(text, ID_DOMAIN_SET, required=not shards)
    for shard in (shards or []):
        id_lines += fenced(shard, ID_DOMAIN_SET, required=False)
    for line in id_lines:
        m = ID_ROW.match(line)
        if m:
            ids.append({"id": m.group(1), "bytes": raw_bytes(line),
                        "content_bytes": len(line.encode("utf-8"))})
    return {"members": members, "ids": ids}


def declared(text: str) -> dict:
    m1 = MEMBERS_HEADING.search(text)
    m2 = DOMAIN_HEADING.search(text)
    return {"members": int(m1.group(1)) if m1 else None,
            "ids": int(m2.group(1)) if m2 else None}


# ------------------------------------------------------------------ leg 2: the partitions


def partition(rows: list[dict], keyfn) -> dict:
    """One candidate boundary, reported by the numbers a ruling is argued from."""
    buckets: dict[str, list[int]] = collections.defaultdict(lambda: [0, 0])
    for r in rows:
        b = buckets[keyfn(r)]
        b[0] += 1
        b[1] += r["bytes"]
    total = sum(v[1] for v in buckets.values())
    worst = sorted(buckets, key=lambda k: (-buckets[k][1], k))[0]
    return {
        "buckets": len(buckets),
        "worst_key": worst,
        "worst_bytes": buckets[worst][1],
        "worst_rows": buckets[worst][0],
        "worst_share": 100.0 * buckets[worst][1] / total if total else 0.0,
        "singletons": sum(1 for v in buckets.values() if v[0] == 1),
        "total_bytes": total,
    }


def tree_of(node_id: str) -> str:
    """The member a node id belongs to: its first dot-separated component.

    This is the whole reason one keyspace carries both declared sets — the id domain's key IS
    the identity table's key, so a boundary chosen for one is a boundary for the other.
    """
    return node_id.split(".")[0]


def first_token(r: dict) -> str:
    """The tree id's first hyphen-separated token — the reader's own first word.

    `0076` §(1) chose the question's first WORD over its first LETTER because *"a letter is not
    a classification"*, and the same distinction applies to an id: `LIVE`, `PHASE`, `SEMANTIC`
    are topic words a reader holding the id already knows, where `L` is a byte.
    """
    return tree_of(r["id"]).split("-")[0].lower()


def first_letter(r: dict) -> str:
    return r["id"][:1].lower()


def member_key(r: dict) -> str:
    return tree_of(r["id"])


def keys_of(r: dict) -> list[str]:
    """The ordered discriminator sequence for one id row.

    Tree-id tokens first — the semantic half, and the part of the key a reader holding an id
    always knows — then the id's own dot components, then the FULL ID, which is what makes the
    sequence TOTAL. `0076` §(3) established the shape: a trie whose split can get stuck is not a
    bound, it is a bound with a footnote nobody reads.
    """
    tree, _, rest = r["id"].partition(".")
    seq = [t.lower() for t in tree.split("-") if t]
    seq += [p.lower() for p in rest.split(".") if p]
    return seq + [r["id"].lower()]


# ------------------------------------------------------------------ leg 3: totality


def audit_totality(ids: list[dict]) -> dict:
    """Three steps, because the interesting answer is WHICH step makes the key total."""
    trees = collections.Counter(tree_of(r["id"]) for r in ids)
    tokens = collections.Counter(tuple(k for k in keys_of(r)[:-1]) for r in ids)
    full = collections.Counter(tuple(keys_of(r)) for r in ids)
    return {
        "rows": len(ids),
        "distinct_trees": len(trees),
        "tree_collisions": sum(v - 1 for v in trees.values() if v > 1),
        "distinct_token_sequences": len(tokens),
        "token_collisions": sum(v - 1 for v in tokens.values() if v > 1),
        "distinct_full_sequences": len(full),
        "full_collisions": sum(v - 1 for v in full.values() if v > 1),
    }


# ------------------------------------------------------------------ leg 4: the trie


def index_entry_bytes(path: tuple[str, ...]) -> int:
    """One rendered index entry, as the generator would render it.

    Modelled as the sibling probe models the map's, so an entry costs more the DEEPER it sits —
    a flat `len(key) + constant` model cannot show that, and `0076`'s first draft reported a root
    index at a fraction of its real size because of it.
    """
    label = path[-1]
    full = " ".join(path)
    fname = "__".join(re.sub(r"[^a-z0-9]+", "-", p.lower()).strip("-")[:32] or "_"
                      for p in path) + ".md"
    return len(f"- **{label}** → [{full}]({fname}) · 000 node ids\n".encode("utf-8"))


def build_trie(rows: list[dict], bound: int = DEFAULT_BOUND,
               header: int = DEFAULT_SHARD_HEADER) -> dict:
    """Split any node whose EMITTED FILE would exceed `bound`, by the next discriminator.

    A pure function of the row set: no history, no merge rule, no state between runs. Two runs
    over one input emit the same tree, which is what lets a derive-and-diff cover every file
    (`0076` §(3)).

    `header` is added to every node, because here it decides the answer rather than shading it.
    """
    if not rows:
        raise Floor("no id rows — the trie has no subject")
    widest = max(r["bytes"] for r in rows) + header
    if bound < widest:
        raise Floor(f"bound {bound} B is below the widest single node file ({widest} B, one row "
                    f"plus a {header} B header) — no split operation can satisfy it, so the "
                    "number is unreachable rather than strict")

    nodes: list[dict] = []
    stuck: list[dict] = []
    max_depth = 0

    def visit(subset: list[dict], depth: int, path: tuple[str, ...]) -> int:
        nonlocal max_depth
        max_depth = max(max_depth, len(path))
        size = sum(r["bytes"] for r in subset) + header
        if size <= bound or len(subset) == 1:
            nodes.append({"path": path, "kind": "leaf", "rows": len(subset), "bytes": size})
            return size

        # PATH COMPRESSION, and it is the correctness of the split rather than an optimisation:
        # every id of one member agrees for the whole tree-id prefix and differs only after it,
        # so a level that fails to discriminate means *descend*, never *give up*.
        d = depth
        while True:
            if all(d >= len(keys_of(r)) for r in subset):
                stuck.append({"path": path, "rows": len(subset), "bytes": size})
                nodes.append({"path": path, "kind": "UNSPLITTABLE", "rows": len(subset),
                              "bytes": size})
                return size
            groups: dict[str, list[dict]] = collections.defaultdict(list)
            for r in subset:
                ks = keys_of(r)
                groups[ks[d] if d < len(ks) else ""].append(r)
            if len(groups) > 1:
                break
            d += 1

        entry = header
        for key in sorted(groups):
            visit(groups[key], d + 1, path + (key,))
            entry += index_entry_bytes(path + (key,))
        nodes.append({"path": path, "kind": "index", "rows": len(groups), "bytes": entry})
        return entry

    visit(rows, 0, ())
    return {
        "bound": bound,
        "header": header,
        "files": len(nodes),
        "depth": max_depth,
        "largest": max(n["bytes"] for n in nodes),
        "over_bound": [n for n in nodes if n["bytes"] > bound],
        "unsplittable": stuck,
        "leaves": sum(1 for n in nodes if n["kind"] == "leaf"),
        "indexes": sum(1 for n in nodes if n["kind"] == "index"),
        "top_level": sum(1 for n in nodes if len(n["path"]) == 1),
    }


# ------------------------------------------------------------------ leg 5: the root file


def root_model(text: str, parsed: dict, trie: dict, bound: int = DEFAULT_BOUND,
               shards: list[str] | None = None) -> dict:
    """The root file under the ruled shape, and the member capacity it leaves.

    Composition is MEASURED from the committed artifact rather than assumed: the remainder is
    the whole file minus the two fenced regions, which is exactly the contract prose, the
    headings and the fence markers — the part no sharding operation can move, because it is
    about the artifact rather than about any member.
    """
    total = sum(raw_bytes(l) for l in text.split("\n")[:-1]) if text.endswith("\n") \
        else sum(raw_bytes(l) for l in text.split("\n")) - 1
    ident = sum(raw_bytes(l) for l in fenced(text, IDENTITY_SET)) + \
        raw_bytes(f"<!--enum:{IDENTITY_SET}-->") + raw_bytes(f"<!--/enum:{IDENTITY_SET}-->")
    # THE DOMAIN'S BYTES ARE WHEREVER THE GENERATOR PUT THEM. Inline in the root before
    # `-2.6b2`, and the shard set after it — so this reads both and the `remainder` stays the
    # part no sharding operation can move. Reading only the root would report the domain at 0
    # and the remainder at the whole file, which is the flattering direction.
    inline = fenced(text, ID_DOMAIN_SET, required=not shards)
    domain = sum(raw_bytes(l) for l in inline)
    if inline:
        domain += (raw_bytes(f"<!--enum:{ID_DOMAIN_SET}-->")
                   + raw_bytes(f"<!--/enum:{ID_DOMAIN_SET}-->"))
    shard_bytes = sum(len(sd.encode("utf-8")) for sd in (shards or []))
    remainder = total - ident - domain
    # The root keeps the preamble and the identity table and gains one entry per TOP-LEVEL
    # id-domain node. It is a node of the identity trie under the same bound, so it splits if
    # that table ever outgrows it — which is what makes the operation's subject reachable rather
    # than hypothetical (`0068`).
    idx = sum(index_entry_bytes((f"k{i}",)) for i in range(trie["top_level"])) or \
        index_entry_bytes(("k",))
    # ONCE THE DOMAIN HAS LEFT, THE PROJECTION IS THE MEASUREMENT — and saying so is not
    # cosmetic. The emitted root's own prose ALREADY contains the index entries, so adding a
    # modelled index to it counts them twice and over-states the root by exactly that much
    # (measured at 24,156 B against an actual 21,810 B on the first run after the emission).
    # A projection that survives the thing it projected is a stale model wearing a figure.
    sharded = not inline
    projected = total if sharded else remainder + ident + idx
    per_member = (ident / len(parsed["members"])) if parsed["members"] else 0.0
    return {
        "file_bytes": total,
        "identity_bytes": ident,
        "domain_bytes": domain,
        "shard_files": len(shards or []),
        "shard_bytes": shard_bytes,
        "largest_shard": max((len(sd.encode("utf-8")) for sd in (shards or [])), default=0),
        "sharded": sharded,
        "index_bytes_modelled": idx,
        "remainder_bytes": remainder,
        "index_bytes": idx,
        "projected_bytes": projected,
        "bound": bound,
        "headroom": bound - projected,
        "share_of_bound": 100.0 * projected / bound if bound else 0.0,
        "per_member_bytes": per_member,
        "member_capacity": int((bound - projected) / per_member) if per_member else 0,
        "domain_share_of_bound": 100.0 * domain / bound if bound else 0.0,
    }


# --------------------------------------------------------------------------- the census


def census(text: str, bound: int = DEFAULT_BOUND,
           header: int = DEFAULT_SHARD_HEADER,
           shards: list[str] | None = None) -> dict:
    parsed = parse_text(text, shards)
    members, ids = parsed["members"], parsed["ids"]
    if not members:
        raise Floor("zero identity rows parsed — the row extractor is broken, and an empty "
                    "front door reads exactly like a bounded one")
    if not ids:
        raise Floor("zero node ids parsed — the id extractor is broken, and an empty domain "
                    "reads exactly like a bounded one")
    dec = declared(text)
    if dec["members"] is not None and dec["members"] != len(members):
        raise Floor(f"the artifact declares {dec['members']} member(s) and this extractor "
                    f"parsed {len(members)} — the generator's own count is the oracle, so the "
                    "extractor is wrong until proved otherwise")
    if dec["ids"] is not None and dec["ids"] != len(ids):
        raise Floor(f"the artifact declares {dec['ids']} node id(s) and this extractor parsed "
                    f"{len(ids)} — the generator's own count is the oracle")
    # A THIRD ORACLE, and it is the one that relates the two sets: every id belongs to a
    # declared member. The generator emits both from one walk, so a mismatch is this probe
    # reading one of them wrongly, never a fact about the repository.
    names = {m["tree"] for m in members}
    orphans = sorted({tree_of(r["id"]) for r in ids} - names)
    if orphans:
        raise Floor(f"{len(orphans)} id prefix(es) name no declared member "
                    f"({', '.join(orphans[:3])}) — the two sets are emitted from one walk, so "
                    "this is an extractor fault rather than a repository fact")
    trie = build_trie(ids, bound, header)
    return {
        "declared": dec,
        "members": len(members),
        "ids": len(ids),
        "members_with_ids": len({tree_of(r["id"]) for r in ids}),
        "partitions": {
            "first TOKEN of the tree id": partition(ids, first_token),
            "first LETTER": partition(ids, first_letter),
            "MEMBER (whole tree id)": partition(ids, member_key),
        },
        "totality": audit_totality(ids),
        "trie": trie,
        "root": root_model(text, parsed, trie, bound, shards),
        "named_boundaries": named_boundaries(members),
    }


def named_boundaries(members: list[dict]) -> dict:
    """The two readings of the boundary the REGISTRY names, reported rather than argued.

    `root_view.bounding_operation` says *"the obvious boundary is the locator STATE — live
    members in the root view, sealed members in a shard"*. `-2.6` measured both readings false;
    this leg is the re-runnable form, and it is here so the ruling cites a producer.
    """
    state = collections.Counter(m["state"] for m in members)
    terminal = sum(1 for m in members if m["status"] in TERMINAL_STATUSES)
    return {
        "locator_states": dict(sorted(state.items())),
        "locator_buckets": len(state),
        "terminal": terminal,
        "non_terminal": len(members) - terminal,
        "status_buckets": 2 if terminal and terminal != len(members) else 1,
    }


# --------------------------------------------------------------------------- reporting


def basis_line(res: dict, rev: str) -> str:
    return (f"BASIS: {res['members']} member(s) · {res['ids']} node id(s) · {rev} — "
            "THIS SURFACE IS ONE OF ITS OWN INPUTS: it is generated from docs/tasks/, so the "
            "commit that registers a node id moves every figure below. Quote this line with "
            "them, and re-take them at the RESULTING tree of whatever commit publishes them.")


def report(res: dict, rev: str) -> None:
    print(basis_line(res, rev))
    print(f"       declared {res['declared']['members']} / {res['declared']['ids']} — the "
          "artifact's own headings, cross-checked against this walk (floor agreed)")
    print()
    nb = res["named_boundaries"]
    print("== LEG 1 · THE BOUNDARY THE REGISTRY NAMES == reported, not argued")
    print(f"  locator STATE        {nb['locator_buckets']} bucket(s) "
          f"{nb['locator_states']} — a partition with one side is not a partition")
    print(f"  tree STATUS          {nb['status_buckets']} bucket(s): {nb['terminal']} terminal / "
          f"{nb['non_terminal']} non-terminal — non-empty, but FIXED (0076 §(1))")
    print()
    print("== LEG 2 · CANDIDATE PARTITIONS over the id domain ==")
    for name, p in res["partitions"].items():
        print(f"  {name:<26} {p['buckets']:>3} bucket(s) · worst `{p['worst_key'][:34]}` "
              f"{p['worst_bytes']:>7,} B ({p['worst_share']:4.1f} %, {p['worst_rows']} rows) "
              f"· {p['singletons']:>2} singleton(s)")
    print()
    t = res["totality"]
    print("== LEG 3 · IS THE DISCRIMINATOR TOTAL? == a node that cannot divide is not bounded")
    print(f"  the tree id alone      {t['distinct_trees']:>5} distinct / {t['rows']} rows "
          f"⇒ {t['tree_collisions']} collision(s) — NOT total")
    print(f"  + the id's components  {t['distinct_token_sequences']:>5} distinct "
          f"⇒ {t['token_collisions']} collision(s)")
    print(f"  + the full id          {t['distinct_full_sequences']:>5} distinct "
          f"⇒ {t['full_collisions']} collision(s) — "
          f"{'TOTAL' if not t['full_collisions'] else 'STILL NOT TOTAL'}")
    print()
    tr = res["trie"]
    print(f"== LEG 4 · THE ID-DOMAIN TRIE at bound {tr['bound']:,} B "
          f"(+{tr['header']} B modelled per-file header) ==")
    print(f"  files {tr['files']} ({tr['leaves']} leaf, {tr['indexes']} index) · depth "
          f"{tr['depth']} · top-level nodes {tr['top_level']} · largest {tr['largest']:,} B")
    print(f"  nodes OVER the bound: {len(tr['over_bound'])}   "
          f"nodes that could NOT be split: {len(tr['unsplittable'])}")
    for n in tr["unsplittable"][:10]:
        print(f"    UNSPLITTABLE  {'/'.join(n['path'])[:60]:<60} {n['bytes']:>7,} B")
    print()
    r = res["root"]
    print("== LEG 5 · THE ROOT FILE under the ruled shape ==")
    print(f"  committed file      {r['file_bytes']:>7,} B raw = remainder {r['remainder_bytes']:,}"
          f" + identity {r['identity_bytes']:,} + id domain {r['domain_bytes']:,}")
    if r["sharded"]:
        print(f"  MEASURED, not projected: the domain has left, so the root's own prose already"
              f" carries its {r['index_bytes_modelled']:,} B of index")
        print(f"  emitted shard set   {r['shard_files']:>7} file(s) · {r['shard_bytes']:,} B "
              f"total · largest {r['largest_shard']:,} B "
              f"({100.0 * r['largest_shard'] / r['bound']:.1f} % of the bound)")
        print(f"  root                {r['projected_bytes']:>7,} B ⇒ "
              f"{r['share_of_bound']:.1f} % of the bound, headroom {r['headroom']:,} B")
    else:
        print(f"  id domain alone     {r['domain_bytes']:>7,} B = "
              f"{r['domain_share_of_bound']:.2f} % of the bound TODAY, in the root")
        print(f"  projected root      {r['projected_bytes']:>7,} B = remainder + identity + "
              f"{r['index_bytes']:,} B of index ⇒ {r['share_of_bound']:.1f} % of the bound, "
              f"headroom {r['headroom']:,} B")
    print(f"  member CAPACITY     {r['member_capacity']:>7} more member(s) at "
          f"{r['per_member_bytes']:.1f} B each — A CAPACITY IS NOT A BOUND; the root is a node "
          "of the identity trie and splits when it crosses the bound")
    print()
    print("COST MODEL: every term is measured except the per-file header, which is declared and "
          "swept (--shard-header). NOT A GATE.")


# --------------------------------------------------------------------------- the control


def _fixture(members: list[tuple[str, str]], ids: list[str],
             declare: tuple[int, int] | None = None) -> str:
    """A constructed index document (rung R1: no file is mutated, so `0047`'s exit 9 cannot
    occur). Rendered in the generator's own shapes so the self-test rows below exercise the real
    extractor rather than a hand-built dict — `-2.28`'s lesson."""
    nm, ni = declare if declare else (len(members), len(ids))
    out = ["# Task-tree collection index", "", "Some contract prose.", "",
           f"## Members ({nm})", "", f"<!--enum:{IDENTITY_SET}-->",
           "| Tree | Status | Roadmap lane | Nodes | Locator | Continuation |",
           "| --- | --- | --- | --- | --- | --- |"]
    for tree, status in members:
        n = sum(1 for i in ids if tree_of(i) == tree)
        out.append(f"| `{tree}` | `{status}` | Some lane | {n} | "
                   f"[live](tasks/{tree}.md) | — |")
    out += [f"<!--/enum:{IDENTITY_SET}-->", "", f"## Node id domain ({ni})", "",
            f"<!--enum:{ID_DOMAIN_SET}-->"]
    out += [f"- ID: `{i}`" for i in ids]
    out += [f"<!--/enum:{ID_DOMAIN_SET}-->", ""]
    return "\n".join(out)


def self_test() -> int:
    """Rung-R1 rows: constructed text and swept parameters, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE LIVE ARTIFACT FIRST (`TOOLBOX.md` §7's saturated-instrument trap: a control on a
    # surface the instrument is already failing on proves nothing).
    try:
        live = census(read_index(), shards=read_shards())
        row("S0", live["members"] > 0 and live["ids"] > 0,
            f"the live artifact clears every floor ({live['members']} members, {live['ids']} ids)")
    except Floor as exc:
        live = None
        row("S0", False, f"the live artifact trips a floor: {exc}")

    # P1..P4 — PARSE TEXT, so the extractor is exercised rather than bypassed (`-2.28`).
    fx = _fixture([("ALPHA-ONE", "done"), ("BETA-TWO", "active")],
                  ["ALPHA-ONE", "ALPHA-ONE.1", "BETA-TWO", "BETA-TWO.1", "BETA-TWO.1.1"])
    p = parse_text(fx)
    row("P1", len(p["members"]) == 2, "two identity rows parsed from TEXT")
    row("P2", len(p["ids"]) == 5, "five id rows parsed from TEXT")
    row("P3", p["members"][0]["nodes"] == 2 and p["members"][1]["nodes"] == 3,
        "the Nodes cell is read per member, not summed")
    row("P4", declared(fx) == {"members": 2, "ids": 5},
        "the artifact's own declared counts are read from its headings")

    # P5 / P5b — THE DOMAIN MOVED AND THIS EXTRACTOR FOLLOWS IT, held in BOTH directions.
    # `-2.6b2` emitted the ids into a shard set, so a root that carries only the index has no
    # `task-node-ids` fence of its own; `P5b` passes that same root with NO shards and requires
    # the floor to fire — without it, `P5` would also pass for an extractor that had quietly
    # found the ids somewhere else.
    sharded_root = _fixture([("ALPHA-ONE", "done")], [], declare=(1, 2)).replace(
        f"<!--enum:{ID_DOMAIN_SET}-->\n<!--/enum:{ID_DOMAIN_SET}-->\n", "")
    shard_text = (f"# shard\n\n<!--enum:{ID_DOMAIN_SET}-->\n- ID: `ALPHA-ONE`\n"
                  f"- ID: `ALPHA-ONE.1`\n<!--/enum:{ID_DOMAIN_SET}-->\n")
    try:
        s5 = census(sharded_root, shards=[shard_text])
        row("P5", s5["ids"] == 2 and s5["members"] == 1,
            "ids read from the SHARD SET when the root carries only the index")
    except Floor as exc:
        row("P5", False, f"the sharded shape trips a floor: {exc}")
    try:
        census(sharded_root, shards=None)
        row("P5b", False, "the same root with NO shards ⇒ floor did NOT fire")
    except Floor:
        row("P5b", True, "the same root with NO shards ⇒ floor fires (the shard source is "
                         "load-bearing, not incidental)")

    # S1 — a node whose FILE would exceed the bound splits on the next discriminator.
    ids2 = [{"id": "ALPHA-ONE.1", "bytes": 200}, {"id": "BETA-TWO.1", "bytes": 200}]
    t1 = build_trie(ids2, bound=400, header=50)
    row("S1", t1["files"] == 3 and t1["indexes"] == 1 and not t1["unsplittable"],
        "two rows over the bound ⇒ one index + two leaves")

    # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): under a bound nothing exceeds, the
    # trie is a single file. A splitter that still splits is splitting for its own sake.
    t2 = build_trie(ids2, bound=10_000, header=50)
    row("S2", t2["files"] == 1 and t2["depth"] == 0,
        "bound above the total ⇒ exactly ONE file, depth 0")

    # S3 — THE BOUND SWEEP, the row a leg returning a constant cannot pass.
    many = [{"id": f"T{i:02d}-X.1", "bytes": 200} for i in range(16)]
    loose = build_trie(many, bound=10_000, header=50)
    tight = build_trie(many, bound=800, header=50)
    row("S3", tight["files"] > loose["files"] == 1,
        "same rows, tighter bound ⇒ strictly more files")

    # S3b — THE HEADER SWEEP, which is this probe's one modelled term. It must be load-bearing:
    # the same rows under the same bound must split when the header is large enough to push the
    # node over, and not when it is not. Without this row the constant could be anything.
    edge = [{"id": "ALPHA-ONE.1", "bytes": 300}, {"id": "BETA-TWO.1", "bytes": 300}]
    row("S3b", build_trie(edge, bound=700, header=10)["files"] == 1
        and build_trie(edge, bound=700, header=200)["files"] > 1,
        "the modelled header decides the split at the margin (it is not decoration)")

    # S4 / S4b — THE TREE ID ALONE IS NOT TOTAL, in both directions. Two ids of ONE member share
    # every tree-id token, so a key that stops there reaches a node it cannot divide.
    twins = [{"id": "ALPHA-ONE.1", "bytes": 400}, {"id": "ALPHA-ONE.2", "bytes": 400}]
    with_suffix = build_trie(twins, bound=800, header=50)
    row("S4", not with_suffix["unsplittable"] and with_suffix["files"] == 3,
        "two ids of one member ⇒ the suffix divides them")
    real = keys_of
    try:
        globals()["keys_of"] = lambda r: [t.lower() for t in tree_of(r["id"]).split("-")]
        stuck = build_trie(twins, bound=800, header=50)
        row("S4b", len(stuck["unsplittable"]) == 1 and stuck["over_bound"],
            "drop the suffix and the SAME rows are UNSPLITTABLE — it is load-bearing")
    finally:
        globals()["keys_of"] = real

    # S4c — THE ROLLOVER COLLISION, PINNED ON CONSTRUCTED INPUT RATHER THAN ON A COUNT. This
    # repository's rollover convention names a successor tree `<TREE>-2`, and its predecessor
    # already declares a node `<TREE>.2`; tokenized on hyphens and dots those two ids are the
    # SAME sequence. It is live (`-2.6a` measured two such pairs) but the count is a statement
    # about today's tree, and a row pinned to it expires the moment a tree is added — the
    # `-2.26` class. So the MECHANISM is held here and only the invariant is held live (`L2`).
    roll = [{"id": "ALPHA-ONE-2", "bytes": 90}, {"id": "ALPHA-ONE.2", "bytes": 90}]
    row("S4c", audit_totality(roll)["token_collisions"] == 1
        and audit_totality(roll)["full_collisions"] == 0,
        "a `-2` successor tree and a `.2` node tokenize alike ⇒ only the FULL id separates them")

    # S5 — DETERMINISM: two builds over inputs differing only in order must agree exactly.
    a = build_trie(list(many), bound=800, header=50)
    b = build_trie(list(reversed(many)), bound=800, header=50)
    row("S5", (a["files"], a["depth"], a["largest"]) == (b["files"], b["depth"], b["largest"]),
        "row order does not reach the output (sorted grouping)")

    # S6 — THE ROOT IS A NODE HELD TO THE SAME BOUND, which is what lets one rule meet two class
    # requirements. A fan-out wide enough must be REPORTED over the bound rather than emitted.
    fanout = [{"id": f"W{i:03d}-Q.1", "bytes": 60} for i in range(60)]
    t6 = build_trie(fanout, bound=400, header=50)
    row("S6", any(n["path"] == () for n in t6["over_bound"]) and not t6["unsplittable"],
        "a wide INDEX node is reported over the bound (the split has no branch for fanout)")
    row("S6b", index_entry_bytes(("live", "document")) > index_entry_bytes(("live",)),
        "and an entry costs more the deeper it sits — a flat model could not show that")

    # S7 / S7b — THE REGISTRY'S NAMED BOUNDARY, PROVED LIVE RATHER THAN INERT. All-`live` members
    # must report ONE bucket; a member reading anything else must report two. Without the second
    # half, "one bucket" would also be what a broken extractor reports.
    m_live = [{"state": "live", "status": "done"}, {"state": "live", "status": "active"}]
    m_mixed = [{"state": "live", "status": "done"}, {"state": "archived", "status": "done"}]
    row("S7", named_boundaries(m_live)["locator_buckets"] == 1,
        "all-`live` members ⇒ the locator partition has ONE side (it is empty, not merely small)")
    row("S7b", named_boundaries(m_mixed)["locator_buckets"] == 2,
        "one non-`live` member ⇒ TWO — the leg reads the value, it does not return a constant")
    row("S7c", named_boundaries(m_live)["terminal"] == 1
        and named_boundaries(m_live)["non_terminal"] == 1,
        "the STATUS reading is non-empty where the locator reading is empty — two different facts")

    # S8 — THE PARTITION LEG IS LIVE, and this row records the difference from `0076`: on THIS
    # keyspace the letter partition is only slightly coarser than the token partition, so the
    # letter boundary is disqualified on the doctrine's clause and NOT on the measurement.
    mixed_ids = [{"id": "LIVE-A.1", "bytes": 90}, {"id": "LOCAL-B.1", "bytes": 90},
                 {"id": "PHASE-C.1", "bytes": 90}]
    row("S8", partition(mixed_ids, first_token)["buckets"] == 3
        and partition(mixed_ids, first_letter)["buckets"] == 2,
        "three tree ids ⇒ 3 token buckets but only 2 letter buckets (`LIVE`/`LOCAL` merge)")
    row("S8b", partition(mixed_ids, member_key)["buckets"] == 3,
        "and the MEMBER partition is the finest of the three (one bucket per tree)")

    # S9 — THE ROOT MODEL reads the artifact's real composition, and its capacity leg moves with
    # the bound. A capacity that did not move with the bound would be a constant wearing a
    # measurement.
    fx2 = _fixture([("ALPHA-ONE", "done")], ["ALPHA-ONE", "ALPHA-ONE.1"])
    pp = parse_text(fx2)
    tr = build_trie(pp["ids"], bound=10_000, header=50)
    r_small = root_model(fx2, pp, tr, bound=1_000)
    r_big = root_model(fx2, pp, tr, bound=10_000)
    row("S9", r_big["member_capacity"] > r_small["member_capacity"],
        "the root's member CAPACITY rises with the bound (it is derived, not declared)")
    row("S9b", r_big["remainder_bytes"] > 0
        and r_big["file_bytes"] == r_big["remainder_bytes"] + r_big["identity_bytes"]
        + r_big["domain_bytes"],
        "and the composition is exact: remainder + identity + domain = the file")

    # F1..F6 — every floor, by name, at exit 2 rather than as a verdict (`-2.35`'s subject).
    for rid, fn, why in (
        ("F1", lambda: census(_fixture([], ["ALPHA-ONE"], declare=(0, 1))),
         "zero identity rows"),
        ("F2", lambda: census(_fixture([("ALPHA-ONE", "done")], [], declare=(1, 0))),
         "zero node ids"),
        ("F3", lambda: census(_fixture([("ALPHA-ONE", "done")], ["ALPHA-ONE"],
                                       declare=(9, 1))),
         "a declared member count disagreeing with the walk"),
        ("F4", lambda: census(_fixture([("ALPHA-ONE", "done")], ["ALPHA-ONE"],
                                       declare=(1, 99))),
         "a declared id count disagreeing with the walk"),
        ("F5", lambda: census("# Task-tree collection index\n\nno fences at all\n"),
         "a missing fence"),
        ("F6", lambda: build_trie([{"id": "A-B.1", "bytes": 4000}], bound=100, header=10),
         "a bound below the widest single node file"),
        ("F7", lambda: census(_fixture([("ALPHA-ONE", "done")],
                                       ["ALPHA-ONE", "GHOST-TREE.1"], declare=(1, 2))),
         "an id whose prefix names no declared member"),
    ):
        try:
            fn()
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")

    # F3b / F4b — and both count oracles are PROVED LIVE rather than inert: an AGREEING count
    # must NOT fire. Without these, a floor that fired on everything would pass F3 and F4.
    ok_fx = _fixture([("ALPHA-ONE", "done")], ["ALPHA-ONE", "ALPHA-ONE.1"])
    try:
        census(ok_fx)
        row("F3b", True, "agreeing declared counts ⇒ no floor (the oracles are live, not inert)")
    except Floor as exc:
        row("F3b", False, f"an agreeing fixture still fired: {exc}")
    try:
        census(re.sub(r"## Members \(1\)", "## Members (1)", ok_fx))
        row("F4b", True, "and the same fixture is stable under a no-op rewrite")
    except Floor as exc:
        row("F4b", False, f"a no-op rewrite fired: {exc}")

    # L1 — THE LIVE TREE'S OWN BASIS CROSS-CHECK, which is the leg `-2.40` earned. The declared
    # counts must equal this probe's walk on the REAL artifact, not only on a fixture: F3/F4
    # prove a fabrication fires and say nothing about the repository.
    if live is not None:
        row("L1", live["declared"]["members"] == live["members"]
            and live["declared"]["ids"] == live["ids"],
            "the live artifact's declared counts equal this walk (the basis describes the tree)")
        row("L2", live["totality"]["full_collisions"] == 0,
            "and the full-id key is TOTAL on the live tree — the invariant, never the count "
            "(a row pinned to today's collision count expires on the next rollover)")
    else:
        row("L1", False, "the live artifact could not be measured, so its basis is unchecked")
        row("L2", False, "the live artifact could not be measured, so totality is unchecked")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<5} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"task-index-shard --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--bound", type=int, default=DEFAULT_BOUND,
                    help=f"per-file byte bound to model (default {DEFAULT_BOUND}, REUSED from "
                         "0070's one-call-readability derivation via 0076 §(2))")
    ap.add_argument("--shard-header", type=int, default=DEFAULT_SHARD_HEADER,
                    help=f"modelled per-file header bytes (default {DEFAULT_SHARD_HEADER}); the "
                         "one term here that is not a measurement, so it is swept")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census(read_index(), bound=args.bound, header=args.shard_header,
                     shards=read_shards())
    except Floor as exc:
        print(f"task-index-shard: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        slim = dict(res)
        slim["trie"] = {k: v for k, v in res["trie"].items()
                        if k not in ("over_bound", "unsplittable")}
        slim["trie"]["over_bound"] = len(res["trie"]["over_bound"])
        slim["trie"]["unsplittable"] = len(res["trie"]["unsplittable"])
        slim["basis"] = {"members": res["members"], "ids": res["ids"], "rev": head_rev(),
                         "warning": "this surface is one of its own inputs"}
        print(json.dumps(slim, indent=2, sort_keys=True))
    else:
        report(res, head_rev())
    return 0


if __name__ == "__main__":
    sys.exit(main())
