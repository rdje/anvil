#!/usr/bin/env python3
"""Generate `docs/TASK_TREE_INDEX.md` — the COMPLETE front door of `docs/tasks/`.

WHY THIS EXISTS, and it is a doctrine clause failing rather than a tidiness point.
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires that

    "A collection front door must state what completeness means. A literal table of
     contents proves every member, a generated index names its reproducible source, or
     an explicit query contract defines the complete target expansion. Presence of an
     index file alone proves none of these."

`docs/tasks/` has had no such artefact since `.10b` sealed `docs/TASK_TREE.md` to one row
per OPEN tree: that surface names 18 of 88 members and states no contract for the other
70. This file is the missing artefact, and `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b1`
owns it.

WHY IT IS THE FIRST THING `.16b` NEEDS, measured rather than asserted. All three candidate
operations on this collection's aggregate depend on it:

  * a SEAL, because a departing member takes the work-unit-id resolution with it --
    222 of 479 governed-era commit-touch events, measured by
    `scripts/task_collection_seal_probe.py --seal-set terminal`;
  * a RECLASSIFICATION to `maintained_reference`, whose containment is a "bounded
    COMPLETE MANDATORY INDEX and navigation depth" and whose minimum fail list names
    "incomplete direct navigation" outright;
  * a STANDING EXEMPTION, because a reviewed authority record cannot exempt a surface
    whose membership nobody can enumerate.

THE FOUR CONSTRAINTS, from that leaf's acceptance, and each one is a property of the
emitted file rather than an intention:

  (1) COMPLETE over the whole collection, terminal members included. The member set is
      the registry's OWN part selector re-run against `git ls-files` -- never a list
      typed here -- and the run FLOORS if it produces nothing.
  (2) BOUNDED. One identity row per member (tree, status, lane, node count, live-or-
      sealed locator) and nothing else. NEVER a frontier restatement: `0042` measured
      416 of 508 leaves re-stated into `docs/TASK_TREE.md`, and 88 rows of that prose is
      how that surface reached 337,138 B.
  (3) DERIVED. A hand-kept list mirroring an authoritative set is decision `0033`'s
      shadow on all three tests, so this generator and its output move in ONE commit --
      the discipline `KNOWLEDGE-MAP` already imposes on its own map.
  (4) IT CARRIES THE ID DOMAIN. The resolution four registry checks perform is over
      DECLARED NODE IDS (`live_doc_inventory.LEAF_ID_RE`), not over file names, so an
      index of files alone would leave those 222 events unresolvable the moment a member
      departs. The `## Node id domain` section is that domain, emitted in the declaring
      files' own `- ID: ` syntax so ONE regex reads both (`feedback_full_factorization`).

HOW COMPLETENESS IS PROVED, mechanically and on every commit. Two `ENUMERATION-PARITY`
pairs hold this file against the collection: the identity tuples (tree, status, lane,
node count, state) and the node-id domain, both at EXACT parity in both directions, both
count-floored. `--check` below is the same predicate at whole-file strength for an author
running it by hand or from a hook. A declaration of completeness that nothing re-derives
is the self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

Deterministic: sorted input, no clock, no randomness, repo-relative paths only. In its
default and `--stdout` modes it reads the repository and writes exactly one tracked file;
`--check` and `--json` mutate nothing.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# IMPORTED from the modules that own them. `LEAF_ID_RE` is the id domain every owner
# check resolves against; `parse_tree` is `.16a`'s streaming reader, which is why this
# generator costs the same on a 9 KB tree and a 571 KB one. A forked status parser or a
# forked id pattern would have to be re-taught every lesson its original already carries.
from live_doc_inventory import LEAF_ID_RE, REGISTRY, sh  # noqa: E402
from task_tree_digest import parse_tree  # noqa: E402

INDEX = "docs/TASK_TREE_INDEX.md"
SURFACE = "docs/tasks/"
FRONT_DOOR = "docs/TASK_TREE.md"

# The fenced set ids the two ENUMERATION-PARITY pairs read. Named here and in
# `scripts/check_enumeration_parity.sh`; the fence is what stops that check degrading
# back to whole-file matching, which decision `0037` measured as vacuous.
IDENTITY_SET = "task-tree-identity"
ID_DOMAIN_SET = "task-node-ids"

# Floors. Both are DERIVED rather than fitted, and both are scoped to the INSTRUMENT
# rather than to any one file -- the lesson `.10c1` paid for and `.16a` re-paid
# ([[an-anti-vacuity-floor-must-be-scoped-to-its-construct]]). A single tree that
# declares no node is a fact about the repository (`docs/tasks/RESUME-POINTER-CONTRACT.md`
# is one); a run that finds no member, or no id ANYWHERE, is a broken extractor.
MEMBER_FLOOR = 2       # the collection had 2 members on 2026-05-14 and never fewer
ID_FLOOR = 1

# ---------------------------------------------------------------- the sharded id domain
# `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b2`, executing decision
# `0080`. THE ORDER IS THE RULING: every emitted file is at or below the bound; the root
# carries the preamble, the identity table and the id-domain section; and when the root
# exceeds the bound it is the ID DOMAIN that leaves, because its read path is a LOOKUP (a
# reader holds one id and opens one file) where the identity table's is the WHOLE (it is the
# collection's completeness front door). The identity table follows only if the root still
# exceeds the bound, and `0068`'s test is why that operation counts: the collection is
# monotone, so its subject arrives by ordinary growth rather than never.

# THE BOUND IS REUSED, NEVER MINTED, and it is declared HERE because the generator is the
# authority for what it emits. `0070` sized `MEMORY.md` at 32,768 B from ONE-CALL
# READABILITY, and `0076` §(2) transferred it to a shard on the CONTRACT PROPERTY rather
# than the subject: *a shard exists to be read in one call*. A node-id shard exists for
# exactly that. `.19`, `0068` and `0036` §(c) forbid fitting a bound to today's member
# count, and this one is independent of it. `scripts/task_index_shard_boundary_probe.py`
# IMPORTS this constant rather than declaring a second copy.
SHARD_BOUND = 32768
# Planning headroom, so the two-pass render cannot land a byte over the bound on a digit:
# the root's `## Node id shards (N)` heading and each index entry's count are written AFTER
# the tree shape is decided. The emitted files are asserted against the REAL bound at the
# end regardless, which is the floor that actually holds the line.
PLAN_MARGIN = 128


def shard_dir(index: str | None = None) -> str:
    """Where the emitted shards live, derived from the index path rather than named twice.

    The same derivation `km_shard_boundary_probe.shard_dir` makes for the map, so the two
    generated collections cannot come to disagree about the convention.

    THE DEFAULT IS RESOLVED AT CALL TIME, NOT AT DEFINITION TIME, and that is a correctness
    property rather than a style choice. Written as `index: str = INDEX` it binds the module
    global ONCE at import, so a caller that repoints `INDEX` — which
    `scripts/control_task_index.py` does, to run the generator against a fixture — would get
    the REAL shard directory back and the comparison would report every shard as `DIFFERS`
    against files it was never asked about. Caught by that control's row `I1`, which is the
    whole reason a control points the generator somewhere else.
    """
    index = index or INDEX
    return (index[:-3] if index.endswith(".md") else index) + "-shards"


def tree_of(node_id: str) -> str:
    """The member a node id belongs to: its first dot-separated component."""
    return node_id.split(".")[0]


def keys_of(node_id: str) -> list[str]:
    """The ordered discriminator sequence for one node id — decision `0080` §(a).

    The tree id's hyphen tokens first (the SEMANTIC half, and the part a reader holding an
    id always knows), then the id's own dot components, then the FULL ID, which is what
    makes the sequence TOTAL.

    THE TERMINAL KEY IS LOAD-BEARING AND THE COLLISION IS STRUCTURAL, not incidental: a
    successor tree is named `<TREE>-2` (`0062`) while its predecessor already declares a
    node `<TREE>.2`, and tokenized on hyphens and dots those two ids are the SAME sequence.
    Measured at `-2.6a`: two such pairs live today, and EVERY FUTURE ROLLOVER adds another.
    A trie whose split can get stuck is not a bound (`0076` §(3)).
    """
    tree, _, rest = node_id.partition(".")
    seq = [t.lower() for t in tree.split("-") if t]
    seq += [p.lower() for p in rest.split(".") if p]
    return seq + [node_id.lower()]


def slug(label: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", label.lower()).strip("-")[:32] or "_"


def shard_name(keypath: tuple[str, ...]) -> str:
    """One shard's filename, from its key path. The KM's convention, reused."""
    return "__".join(slug(p) for p in keypath) + ".md"


def part_selector() -> dict:
    """The collection's part selector, read from the registry that declares it.

    Never a glob typed here: the registry is the local authority for what a member IS,
    and it already states the one exclusion and the reason for it (`TEMPLATE.md` is the
    per-part contract in executable form, so holding it to the per-part budget would be
    circular). Re-typing the glob would fork that decision into two places.
    """
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg["surfaces"]:
        if rec.get("path") == SURFACE:
            return rec["limits"]["part_selector"]
    raise SystemExit(
        f"task-index: FLOOR: {REGISTRY} declares no record for {SURFACE} — the registry "
        "reader is broken, not the repository"
    )


def members() -> list[str]:
    """Every member path, from the declared selector re-run against `git ls-files`."""
    sel = part_selector()
    glob = re.fullmatch(r"(.*)/\*\.md", sel["glob"])
    if not glob:
        raise SystemExit(
            f"task-index: FLOOR: {SURFACE} declares part_selector.glob {sel['glob']!r}, "
            "which this generator cannot re-run — teach it the shape; do not hand-list "
            "the members"
        )
    exclude = set(sel.get("exclude", []))
    return sorted(p for p in sh("git", "ls-files", glob.group(1)).splitlines()
                  if p.endswith(".md") and p not in exclude)


# The two Metadata fields a ROLLOVER writes, in the two directions it writes them
# (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a`, decision `0062`). Anchored, and only the
# FIRST backticked token is taken: both fields carry prose after the id, and a rollover that
# named its counterpart only in prose would be a link nothing re-derives.
CONTINUATION_FIELDS = (
    ("continues", re.compile(r"^- Continues: `([A-Z][A-Z0-9-]*)`", re.M)),
    ("successor", re.compile(r"^- Successor: `([A-Z][A-Z0-9-]*)`", re.M)),
)
NO_CONTINUATION = "—"


def continuation(path: str) -> str:
    """One member's rollover link(s), in the order a chain is read: back, then forward.

    A sealed member names its successor and a continued member names its predecessor, so this
    ONE column carries both directions of every rollover — which is what makes the link part of
    the `ENUMERATION-PARITY` identity tuple rather than prose beside it. A seal that writes the
    link in one direction only leaves the two sides of that pair unequal and FAILS the commit.
    """
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        head = fh.read(4096)          # Metadata is the first section of every member
    parts = [f"{label} `{m.group(1)}`"
             for label, pat in CONTINUATION_FIELDS for m in [pat.search(head)] if m]
    return "; ".join(parts) if parts else NO_CONTINUATION


def node_ids(path: str) -> list[str]:
    """The node ids one member DECLARES, read line-by-line at any file size.

    `LEAF_ID_RE` is `^`-anchored under `re.M`, so matching it per line is exactly the
    whole-file `findall` `live_doc_inventory.task_leaf_ids()` performs -- the same
    domain, without ever materialising a 571 KB file into one view (`.16a`).
    """
    out = []
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        for line in fh:
            m = LEAF_ID_RE.match(line)
            if m:
                out.append(m.group(1))
    return out


def collect() -> list[dict]:
    """One identity record per member. The whole data model of this index."""
    rows = []
    for path in members():
        tree = os.path.basename(path)[:-3]
        parsed = parse_tree(path)
        ids = sorted(set(node_ids(path)))
        rows.append({
            "tree": tree,
            "status": parsed["status"] or "?",
            "lane": parsed["lane"] or "?",
            "nodes": len(ids),
            # `live` while the member is a file in the collection. The word is part of
            # the parity tuple rather than decoration: an archive transition must move
            # it, and a seal that forgot to would fail the pair instead of passing.
            "state": "live",
            "locator": os.path.relpath(path, os.path.dirname(INDEX)),
            # A rollover's predecessor/successor link, BOTH directions, in the parity tuple.
            # Distinct from `state` on purpose: `state` answers "are this member's bytes still
            # in the collection", which an ARCHIVE transition moves; a SEALED member is still a
            # live file, still a part, still under the per-part limit (`0062` §(d)).
            "continuation": continuation(path),
            "ids": ids,
        })
    return rows


# Prose is hard-wrapped so the widest content line in this file stays a TABLE ROW.
# Maximum content-line bytes is an independent pressure axis the doctrine names in its
# own words, and `0040` called it "the axis nobody measures"; a generator that emitted
# one 700-byte paragraph line would put this surface past that axis on the day it landed.
WRAP = 92


def _wrap(text: str) -> list[str]:
    """Greedy hard-wrap at `WRAP` columns, never splitting a word."""
    out, line = [], ""
    for word in text.split(" "):
        if line and len(line) + 1 + len(word) > WRAP:
            out.append(line)
            line = word
        else:
            line = f"{line} {word}" if line else word
    if line:
        out.append(line)
    return out


def id_lines(ids: list[str]) -> list[str]:
    return [f"- ID: `{i}`" for i in ids]


def entry_line(keypath: tuple[str, ...], count: int) -> str:
    """One index entry, as a reader descends it: the label, the full key path, the file.

    Rendered the way `KNOWLEDGE_MAP.md`'s root index renders its own — bold label, arrow,
    link, count — so the two generated collections read the same way to a human. It is
    deliberately NOT an `INDEX_ENTRY_RE` shape (`- [text](target)`): that pattern is how
    `live_doc_inventory.index_shape()`'s flat branch counts a collection's MEMBERS, and an
    id-domain shard is not a member. `0079`'s `2026-08-17` amendment records why relying on
    that distinction as a *measurement* would be a pass on an accident of the render — so
    the eligibility there reads `distributes_members` instead, and this shape is chosen for
    the reader rather than for the checker.
    """
    return (f"- **{keypath[-1]}** → [{' '.join(keypath)}]"
            f"({os.path.basename(shard_dir())}/{shard_name(keypath)}) · {count} node ids")


SHARD_HEADER_LINES = 8


def render_shard(keypath: tuple[str, ...], body: list[str], leaf: bool) -> str:
    """One emitted shard: a header naming its regenerator, then its rows or its children.

    THE BANNER IS NOT DECORATION. `live_doc_inventory._paged_index_shape` recognises a page
    of a generated index by its own banner plus the generator path together — *a mention is
    not a declaration* — and `front_door_completeness()` walks those pages transitively. A
    shard without it would be invisible to the completeness walk, which is the reachability
    `0080` §(g) rests on.
    """
    what = "node ids" if leaf else "child shards"
    return "\n".join([
        f"# Task-tree node id domain — `{' '.join(keypath)}`",
        "",
        "<!-- GENERATED FILE — DO NOT EDIT.",
        f"     Source:     {SURFACE} (via `{REGISTRY}`'s part selector)",
        "     Regenerate: python3 scripts/gen_task_index.py",
        f"     Front door: ../{os.path.basename(INDEX)}",
        f"     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->",
        "",
        f"One node of the id-domain trie decision 0080 rules — {len(body)} {what}. Reach it by",
        "descending the front door's index with the id's own tokens; do not bookmark this path,",
        "which moves when a node splits.",
        "",
        f"<!--enum:{ID_DOMAIN_SET}-->",
        *body,
        f"<!--/enum:{ID_DOMAIN_SET}-->",
        "",
    ])


class Floor(Exception):
    """The generator refuses to emit: a file over the bound, or a node it cannot divide."""


def plan(ids: list[str], keypath: tuple[str, ...], depth: int,
         budget: int, is_root: bool, overhead: int) -> tuple[list[str], dict[str, str]]:
    """`(this node's rendered body, the files its descendants occupy)`.

    A PURE FUNCTION OF THE ID SET, recomputed from scratch on every run: no incremental
    split, no rotation, no state between runs and therefore no merge rule to get wrong —
    which is what lets a derive-and-diff cover every emitted file (`0076` §(3)).

    `overhead` is the bytes the carrying file spends on everything that is NOT this body, so
    one predicate — *does the emitted FILE fit?* — decides at the root and at every shard.
    """
    body = id_lines(ids)
    if overhead + sum(len(l.encode("utf-8")) + 1 for l in body) <= budget:
        return body, {}

    # PATH COMPRESSION IS CORRECTNESS, NOT AN OPTIMISATION, and on this keyspace it is
    # sharper than on the map's: every id of one member agrees for the whole tree-id prefix
    # and differs only after it, so a splitter that treated one non-discriminating level as
    # a dead end would declare the largest bucket undividable. Descend until a level
    # separates; give up only when every sequence is EXHAUSTED, which the terminal full id
    # makes unreachable for distinct ids.
    d = depth
    while True:
        if all(d >= len(keys_of(i)) for i in ids):
            raise Floor(
                f"the node {'/'.join(keypath) or '(root)'} holds {len(ids)} id(s) that share "
                "every discriminator and cannot be divided — an undividable node is an "
                "unbounded file wearing a bound (0076 §(3)); the terminal key is the full id, "
                "so this means two ids are equal"
            )
        groups: dict[str, list[str]] = {}
        for i in ids:
            ks = keys_of(i)
            groups.setdefault(ks[d] if d < len(ks) else "", []).append(i)
        if len(groups) > 1:
            break
        d += 1

    files: dict[str, str] = {}
    entries: list[str] = []
    for key in sorted(groups):
        child = keypath + (key,)
        sub = sorted(groups[key])
        cbody, cfiles = plan(sub, child, d + 1, budget,
                            False, SHARD_HEADER_BYTES(child, len(sub)))
        files.update(cfiles)
        files[f"{shard_dir()}/{shard_name(child)}"] = render_shard(
            child, cbody, leaf=bool(cbody and cbody[0].startswith("- ID:")))
        entries.append(entry_line(child, len(sub)))

    if overhead + sum(len(l.encode("utf-8")) + 1 for l in entries) > budget:
        raise Floor(
            f"the index node {'/'.join(keypath) or '(root)'} needs {len(entries)} entries and "
            f"does not fit its {budget} B budget — the split operation divides a node whose "
            "ROWS are too big and has no branch for an index that is too WIDE. That residue is "
            "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3's on the sibling surface; this "
            "refuses to emit rather than emitting over the bound"
        )
    return entries, files


def SHARD_HEADER_BYTES(keypath: tuple[str, ...], count: int) -> int:  # noqa: N802
    """A shard's non-body bytes, measured by rendering the header rather than estimated.

    `0076`'s probe declared its cost model a LOWER BOUND because per-file headers were not
    modelled, and `-2.6a` measured that on THIS surface the omission would change the answer
    rather than shade it — the id domain sits within a few hundred bytes of the bound. So the
    generator measures it exactly, and the probe's `--shard-header` sweep exists to show what
    the model's uncertainty costs.
    """
    empty = render_shard(keypath, [], leaf=True)
    return len(empty.encode("utf-8"))


def _root_prose(rows: list[dict], ids: list[str], sharded: bool) -> list[str]:
    """Everything in the root except the id-domain body — measured, never estimated."""
    out = [
        "# Task-tree collection index",
        "",
        "<!-- GENERATED FILE — DO NOT EDIT.",
        f"     Source:     {SURFACE} (`git ls-files`, via the part selector",
        f"                 `{REGISTRY}` declares)",
        "     Regenerate: python3 scripts/gen_task_index.py",
        "     Verify:     python3 scripts/gen_task_index.py --check",
        "     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->",
        "",
    ]
    out += _wrap(
        f"**What completeness means here.** This file is the *complete* front door of "
        f"`{SURFACE}` — a **generated index naming its reproducible source**, the second "
        "of the three proofs "
        "[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](../LIVE_DOCUMENT_SIZE_CONTAINMENT.md) "
        "accepts. Every member is here, terminal ones included. The member set is the "
        "registry's own part selector re-run against `git ls-files`, so this file cannot "
        f"fall behind the collection without failing a gate. [`{FRONT_DOOR}`](TASK_TREE.md) "
        "remains the *workflow* document and the live window over OPEN trees; it names "
        "this file as its completeness contract."
    )
    out.append("")
    out += _wrap(
        "**What it is not.** Not a second copy of any tree's frontier "
        "([`0042`](decisions/0042-task-tree-index-is-a-mixed-surface.md)): one identity "
        "row per member, and nothing a tree file already says. Open a member for its "
        "frontier, or run `python3 scripts/task_tree_digest.py` for the working set of "
        "every tree at any file size."
    )
    out.append("")
    out += _wrap(
        "**Why the `Continuation` column is here.** A tree that reaches its per-part rollover "
        "trigger is `sealed` and continued by a successor "
        "([`0062`](decisions/0062-a-part-is-rolled-over-when-it-cannot-absorb-one-more-update.md)). "
        "Both directions of that link are cells of the identity tuple below, so a rollover that "
        "names its counterpart in only one file fails `ENUMERATION-PARITY` rather than passing "
        "quietly. A `sealed` member's locator still reads `live`: it is closed to writes, not "
        "archived."
    )
    out.append("")
    out += _wrap(
        "**Why the node ids are here, and where they are.** They are the domain in which "
        "every commit subject's work-unit id resolves (`MEMORY_ARCHITECTURE.md` §8), and in "
        "which four registry checks resolve their owner ids. A member that ever leaves this "
        "collection must not take that domain with it, so the domain is held here and not "
        "only in the files — and it may **not** be replaced by a resolution rule, because "
        "a departed tree file is gone where a rule would have to reach it "
        "([`0058`](decisions/0058-a-resolution-table-cannot-be-archived-by-removal.md), "
        "[`0059`](decisions/0059-a-projection-that-must-outlive-its-source.md) §(b))."
    )
    out.append("")
    out += _wrap(
        "**How to reach one id.** The domain is a trie of **bounded** shards, ruled by "
        "[`0080`](decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md): every "
        "emitted file stays inside one read, and it is the id domain that leaves this file "
        "when it cannot — because a reader holding one id opens **one** shard, where a reader "
        "asking *what the members are* wants the whole table above. So descend the index "
        "below by the id's own tokens — the tree id's hyphen-separated words, then its dot "
        "components — and scan the shard you land on. **Do not bookmark a shard path:** the "
        "split is a pure recomputation, so a path moves when a node divides." if sharded else
        "**How to reach one id.** The domain is small enough to sit in this file, which is "
        "the same rule as the sharded case with nothing to split "
        "([`0080`](decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md)): "
        "every emitted file stays inside one read, and this one does."
    )
    out += [
        "",
        f"## Members ({len(rows)})",
        "",
        f"<!--enum:{IDENTITY_SET}-->",
        "| Tree | Status | Roadmap lane | Nodes | Locator | Continuation |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for r in rows:
        out.append(f"| `{r['tree']}` | `{r['status']}` | {r['lane']} | {r['nodes']} | "
                   f"[{r['state']}]({r['locator']}) | {r['continuation']} |")
    out += [
        f"<!--/enum:{IDENTITY_SET}-->",
        "",
        f"## Node id domain ({len(ids)})",
        "",
    ]
    out += _wrap(
        "Emitted in the declaring files' own `- ID: ` syntax, so the single pattern "
        "`live_doc_inventory.LEAF_ID_RE` reads this projection and its sources alike."
        if not sharded else
        "One entry per top-level trie node. The ids themselves are in the shards; the pattern "
        "`live_doc_inventory.LEAF_ID_RE` reads them there in the declaring files' own "
        "`- ID: ` syntax, and `ENUMERATION-PARITY` holds the union of every shard's fenced "
        "set against this collection at exact parity in both directions."
    )
    return out


def render(rows: list[dict]) -> tuple[str, dict[str, str]]:
    """`(the root document, every emitted shard)` — identity only, no frontier, no prose
    per member.

    TWO PASSES, because the root's own bytes decide whether the domain stays in it: the
    prose is rendered first so its size is MEASURED, then the id domain is planned against
    what is left of the bound. The `sharded` wording differs between the two shapes, so the
    prose is rendered a second time once the shape is known — which is why `PLAN_MARGIN`
    exists and why the emitted files are asserted against the real bound at the end.
    """
    ids = sorted({i for r in rows for i in r["ids"]})
    trial = "\n".join(_root_prose(rows, ids, True)) + "\n"
    overhead = len(trial.encode("utf-8")) + len(f"<!--/enum:{ID_DOMAIN_SET}-->\n") + 1
    body, files = plan(ids, (), 0, SHARD_BOUND - PLAN_MARGIN, True, overhead)
    sharded = bool(files)
    out = _root_prose(rows, ids, sharded)
    out += ["", f"<!--enum:{ID_DOMAIN_SET}-->"] if not sharded else [""]
    out += body
    out += [f"<!--/enum:{ID_DOMAIN_SET}-->", ""] if not sharded else [""]
    root = "\n".join(out)

    # THE HARD FLOOR `0080` §(e) REQUIRES: the bound is asserted over the bytes actually
    # emitted, not over the plan's model, so a planner that drifted from the renderer fails
    # here rather than being trusted because it ran.
    for path, text in [(INDEX, root), *sorted(files.items())]:
        n = len(text.encode("utf-8"))
        if n > SHARD_BOUND:
            raise Floor(f"{path} would be {n:,} B, over the {SHARD_BOUND:,} B per-file bound "
                        "— refusing to emit; the split operation did not divide it")
    names = [os.path.basename(p) for p in files]
    if len(set(names)) != len(names):
        dupes = sorted({n for n in names if names.count(n) > 1})
        raise Floor(f"two shard key paths slugify to the same filename ({', '.join(dupes)}) "
                    "— the name derivation truncates, so it must be widened rather than the "
                    "collision tolerated")
    return root, files


def build() -> tuple[str, dict[str, str], list[dict]]:
    """Render, with every floor asserted before a byte is written or compared."""
    rows = collect()
    if len(rows) < MEMBER_FLOOR:
        raise SystemExit(
            f"task-index: FLOOR: the declared part selector produced {len(rows)} "
            f"member(s) over {SURFACE} (floor {MEMBER_FLOOR}) — the selector is broken, "
            "not the repository"
        )
    ids = {i for r in rows for i in r["ids"]}
    if len(ids) < ID_FLOOR:
        raise SystemExit(
            f"task-index: FLOOR: 0 node ids parsed from {len(rows)} member(s) — the id "
            "extractor is broken, not the repository"
        )
    try:
        root, files = render(rows)
    except Floor as exc:
        raise SystemExit(f"task-index: FLOOR: {exc}") from exc
    return root, files, rows


def committed_shards() -> dict[str, str]:
    """Every shard the TREE currently carries, so a comparison can run in BOTH directions.

    THE SECOND DIRECTION IS THE LOAD-BEARING ONE and `-2.5b2` paid for the lesson on the
    sibling surface: the split is a pure recomputation, so a boundary change MOVES files, and
    a diff that only checks the files the generator emits is silent on the stale one left
    behind. `git ls-files` rather than a directory walk, because an untracked stray is not
    part of the committed set (`0074`'s universe rule).
    """
    d = shard_dir()
    out: dict[str, str] = {}
    for p in sh("git", "ls-files", d).splitlines():
        if p.endswith(".md"):
            with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
                out[p] = fh.read()
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true",
                    help="regenerate in memory and compare with the committed file; "
                         "exit 1 on any drift, mutating nothing")
    ap.add_argument("--stdout", action="store_true", help="write to stdout, not the file")
    ap.add_argument("--json", action="store_true", help="emit the identity data as JSON")
    args = ap.parse_args()

    text, files, rows = build()
    nids = len({i for r in rows for i in r["ids"]})

    if args.json:
        json.dump({"index": INDEX, "surface": SURFACE, "members": rows,
                   "shards": sorted(files)}, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    if args.stdout:
        sys.stdout.write(text)
        return 0

    path = os.path.join(ROOT, INDEX)
    if args.check:
        if not os.path.exists(path):
            print(f"task-index: FAIL: {INDEX} does not exist — the collection has no "
                  "complete front door. Run `python3 scripts/gen_task_index.py`.",
                  file=sys.stderr)
            return 1
        with open(path, encoding="utf-8") as fh:
            have = fh.read()
        have_shards = committed_shards()
        # THREE DIRECTIONS, the shape `-2.5b2` established: a file the generator emits that
        # the tree lacks, one the tree carries that the generator no longer emits, and one
        # present in both whose bytes differ.
        missing = sorted(set(files) - set(have_shards))
        stale = sorted(set(have_shards) - set(files))
        differ = sorted(p for p in set(files) & set(have_shards)
                        if files[p] != have_shards[p])
        if have == text and not (missing or stale or differ):
            print(f"task-index: ok: {INDEX} + {len(files)} shard(s) reproduce from "
                  f"{len(rows)} member(s) and {nids} declared node id(s)")
            return 0
        print(f"task-index: FAIL: the generated set is STALE — it does not reproduce from "
              f"{SURFACE}. Run `python3 scripts/gen_task_index.py` and commit the "
              "result in the same change.", file=sys.stderr)
        for p in missing:
            print(f"task-index:   MISSING (emitted, not committed): {p}", file=sys.stderr)
        for p in stale:
            print(f"task-index:   STALE (committed, no longer emitted): {p}", file=sys.stderr)
        for p in differ:
            print(f"task-index:   DIFFERS: {p}", file=sys.stderr)
        if have != text:
            want_lines, have_lines = text.split("\n"), have.split("\n")
            shown = 0
            for n, (w, h) in enumerate(zip(want_lines, have_lines), 1):
                if w != h and shown < 5:
                    print(f"task-index:   {INDEX} line {n}: committed {h[:100]!r}",
                          file=sys.stderr)
                    print(f"task-index:   {INDEX} line {n}: derived   {w[:100]!r}",
                          file=sys.stderr)
                    shown += 1
            if len(want_lines) != len(have_lines):
                print(f"task-index:   line count: committed {len(have_lines)}, derived "
                      f"{len(want_lines)}", file=sys.stderr)
        return 1

    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    d = os.path.join(ROOT, shard_dir())
    os.makedirs(d, exist_ok=True)
    for p, body in sorted(files.items()):
        with open(os.path.join(ROOT, p), "w", encoding="utf-8") as fh:
            fh.write(body)
    # A BOUNDARY CHANGE DELETES FILES AS WELL AS ADDING THEM, so a stray from a previous
    # shape is removed here rather than left for the derive-and-diff to report forever. The
    # hook stages this directory with `-A` for the same reason.
    for name in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        rel = f"{shard_dir()}/{name}"
        if name.endswith(".md") and rel not in files:
            os.remove(os.path.join(d, name))
    print(f"task-index: wrote {INDEX} + {len(files)} shard(s) under {shard_dir()}/: "
          f"{len(rows)} member(s), {nids} node id(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
