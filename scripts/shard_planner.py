#!/usr/bin/env python3
"""The path-compressed trie that keeps a generated index inside a one-call read.

WHY THIS IS A MODULE AND NOT A SECOND COPY. `LIVE_DOCUMENT_SIZE_CONTAINMENT.md` asks a
`generated_projection` for a *"bounded root view and shards"*, and this repository now owes
that property on more than one collection. `scripts/gen_task_index.py` grew the first
implementation at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b2` (decision
[`0080`](../docs/decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md));
`scripts/gen_dev_notes_index.py` needs the same operation over a different keyspace. A second
recursive splitter is exactly the second mechanism `feedback_full_factorization` forbids, so
the algorithm moved here at `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c1` and its first
consumer now calls it. **The move's proof is that the emitted set reproduces byte for byte** —
`python3 scripts/gen_task_index.py --check` — because a factoring that changed one byte would
be a different artifact wearing the same name.

WHAT IS HERE AND WHAT DELIBERATELY IS NOT. Here: the split, the naming, the shard directory
derivation, the wrap, the two floors that make a bound real, and the number itself. Not here:
what a member IS, how a row renders, what a shard's header says, or where the front door
lives — every one of those is a property of the collection, and a planner that decided them
would be a second generator rather than a shared operation. They arrive as callbacks.

THE BOUND IS DECLARED ONCE, HERE, AND REUSED RATHER THAN MINTED.
[`0070`](../docs/decisions/0070-a-pointer-file-is-bounded-by-its-section-set.md) sized
`MEMORY.md` at 32,768 B from ONE-CALL READABILITY (the observed token read ceiling, safety
factor 2), and [`0076`](../docs/decisions/0076-a-derived-index-is-bounded-by-its-own-read-contract.md)
§(2) transferred it to a shard on the CONTRACT PROPERTY rather than on the subject: *a shard
exists to be read in one call*. That property holds for every shard of every collection, which
is why one constant serves them all. `.19`, `0068` and `0036` §(c) forbid fitting a bound to
today's member count, and this one is independent of it.

**A CONSUMER STILL BINDS THE BOUND IN ITS OWN MODULE, AND THAT IS A CORRECTNESS PROPERTY
RATHER THAN A STYLE CHOICE.** `scripts/control_task_index_shards.py` proves the over-bound
floor can fire by REBINDING its generator's `SHARD_BOUND` to 512 in process and re-rendering
(rows `E1`/`E2`). A generator that read this module's global instead would make that rebinding
a no-op and the control would go green on an inert floor. So each generator keeps its own
module-level name, initialised from here, and passes the value INTO `plan()`.

Deterministic: a pure function of the item set. No clock, no randomness, no filesystem, no
state between runs — which is what lets a derive-and-diff cover every emitted file
(`0076` §(3)).
"""

from __future__ import annotations

import re
from typing import Callable, Iterable, Sequence

# The per-emitted-file byte bound. See the module docstring for its derivation and for why a
# consumer re-binds it in its own namespace instead of reading it from here at render time.
SHARD_BOUND = 32768

# Planning headroom, so the two-pass render cannot land a byte over the bound on a digit: a
# root's `## … (N)` heading and each index entry's count are written AFTER the tree shape is
# decided. The emitted files are asserted against the REAL bound by `assert_bounded()`
# regardless, which is the floor that actually holds the line.
PLAN_MARGIN = 128


class Floor(Exception):
    """The generator refuses to emit: a file over the bound, or a node it cannot divide."""


def slug(label: str) -> str:
    """A key's filename fragment. Truncating, which is why `assert_bounded` checks collisions."""
    return re.sub(r"[^a-z0-9]+", "-", label.lower()).strip("-")[:32] or "_"


def shard_name(keypath: Sequence[str]) -> str:
    """One shard's filename, from its key path. The Knowledge Map's convention, reused."""
    return "__".join(slug(p) for p in keypath) + ".md"


def shard_dir(index: str) -> str:
    """Where a generated index's shards live, DERIVED from the index path rather than named twice.

    The same derivation `km_shard_boundary_probe.shard_dir` makes for the map, so every
    generated collection in this repository uses one convention and they cannot come to
    disagree about it.

    Callers resolve their index path at CALL time, never at import time: a control that
    repoints the generator at a fixture must get the fixture's shard directory back, or its
    comparison reports every shard as `DIFFERS` against files it never asked about.
    """
    return (index[:-3] if index.endswith(".md") else index) + "-shards"


def wrap(text: str, width: int) -> list[str]:
    """Greedy hard-wrap at `width` columns, never splitting a word.

    Prose is hard-wrapped because maximum content-line bytes is an independent pressure axis
    the doctrine names in its own words, and `0040` called it *"the axis nobody measures"*. A
    generator that emitted one 700-byte paragraph line would put its surface past that axis on
    the day it landed.
    """
    out, line = [], ""
    for word in text.split(" "):
        if line and len(line) + 1 + len(word) > width:
            out.append(line)
            line = word
        else:
            line = f"{line} {word}" if line else word
    if line:
        out.append(line)
    return out


def plan(items: Sequence[str],
         keypath: tuple[str, ...],
         depth: int,
         budget: int,
         overhead: int,
         *,
         keys_of: Callable[[str], list[str]],
         rows_of: Callable[[Sequence[str]], list[str]],
         entry_line: Callable[[tuple[str, ...], int], str],
         render: Callable[[tuple[str, ...], list[str], bool], str],
         shard_path: Callable[[tuple[str, ...]], str],
         header_bytes: Callable[[tuple[str, ...], int], int],
         unit: str = "item") -> tuple[list[str], dict[str, str]]:
    """`(this node's rendered body, the files its descendants occupy)`.

    A PURE FUNCTION OF THE ITEM SET, recomputed from scratch on every run: no incremental
    split, no rotation, no state between runs and therefore no merge rule to get wrong — which
    is what lets a derive-and-diff cover every emitted file (`0076` §(3)).

    `overhead` is the bytes the carrying file spends on everything that is NOT this body, so
    one predicate — *does the emitted FILE fit?* — decides at the root and at every shard.

    The callbacks are the collection's own: `keys_of` is its discriminator sequence (which must
    be TOTAL — see the floor below), `rows_of` renders a leaf's members, `entry_line` renders
    one index entry, `render` renders a whole shard, `shard_path` names its file, and
    `header_bytes` measures a shard's non-body cost. `unit` only spells the floor messages.
    """
    body = rows_of(items)
    if overhead + sum(len(l.encode("utf-8")) + 1 for l in body) <= budget:
        return body, {}

    # PATH COMPRESSION IS CORRECTNESS, NOT AN OPTIMISATION. On a keyspace where every member of
    # one group agrees for a long shared prefix and differs only after it, a splitter that
    # treated one non-discriminating level as a dead end would declare the largest bucket
    # undividable. Descend until a level separates; give up only when every sequence is
    # EXHAUSTED, which a terminal full-identity key makes unreachable for distinct members.
    d = depth
    while True:
        if all(d >= len(keys_of(i)) for i in items):
            raise Floor(
                f"the node {'/'.join(keypath) or '(root)'} holds {len(items)} {unit}(s) that "
                "share every discriminator and cannot be divided — an undividable node is an "
                "unbounded file wearing a bound (0076 §(3)); the terminal key is the full "
                f"{unit}, so this means two {unit}s are equal"
            )
        groups: dict[str, list[str]] = {}
        for i in items:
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
        cbody, cfiles = plan(sub, child, d + 1, budget, header_bytes(child, len(sub)),
                             keys_of=keys_of, rows_of=rows_of, entry_line=entry_line,
                             render=render, shard_path=shard_path,
                             header_bytes=header_bytes, unit=unit)
        files.update(cfiles)
        # A child is a LEAF exactly when it produced no descendants of its own. Derived from
        # the recursion rather than sniffed from the rendered rows, so the test cannot drift
        # from the row syntax a collection happens to use.
        files[shard_path(child)] = render(child, cbody, not cfiles)
        entries.append(entry_line(child, len(sub)))

    if overhead + sum(len(l.encode("utf-8")) + 1 for l in entries) > budget:
        raise Floor(
            f"the index node {'/'.join(keypath) or '(root)'} needs {len(entries)} entries and "
            f"does not fit its {budget} B budget — the split operation divides a node whose "
            "ROWS are too big and has no branch for an index that is too WIDE. That residue is "
            "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5b3's, re-registered as "
            "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.21; this refuses to emit rather than "
            "emitting over the bound"
        )
    return entries, files


def assert_bounded(emitted: Iterable[tuple[str, str]], bound: int) -> None:
    """THE HARD FLOOR `0080` §(e) REQUIRES, over the bytes actually emitted.

    Asserted against the real bound rather than against the plan's model, so a planner that
    drifted from the renderer fails here instead of being trusted because it ran. The second
    leg is the filename collision `slug()`'s truncation makes reachable: two key paths that
    slugify alike would silently overwrite one shard with another.
    """
    paths = []
    for path, text in emitted:
        n = len(text.encode("utf-8"))
        if n > bound:
            raise Floor(f"{path} would be {n:,} B, over the {bound:,} B per-file bound — "
                        "refusing to emit; the split operation did not divide it")
        paths.append(path)
    names = [p.rsplit("/", 1)[-1] for p in paths]
    if len(set(names)) != len(names):
        dupes = sorted({n for n in names if names.count(n) > 1})
        raise Floor(f"two shard key paths slugify to the same filename ({', '.join(dupes)}) — "
                    "the name derivation truncates, so it must be widened rather than the "
                    "collision tolerated")
