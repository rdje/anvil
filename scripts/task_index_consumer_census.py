#!/usr/bin/env python3
"""WHO READS `docs/TASK_TREE_INDEX.md` — AND WHO REACHES IT WITHOUT EVER NAMING IT.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b1`, discharging the census `-2.6b`'s acceptance
requires **before a byte moves**: decision
[`0080`](../docs/decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md) rules that
this surface's node-id domain leaves the root for a trie of bounded shards, and a reader that
greps the `## Node id domain` heading or the `- ID:` grammar out of the root file stops working
the commit that happens. `-2.5c2` paid for this rule on the sibling surface; this is that rule
applied before the fact rather than after.

THE ENGINE IS IMPORTED, NEVER FORKED. `scripts/km_consumer_census.py` already owns the five
classes, their precedence, the machine/human split and the first-match-for-the-CLASS /
set-for-the-SECTIONS repair `-2.5c` earned. This module supplies a second SUBJECT — a path, two
oracles and a structure vocabulary — and reuses that engine by import. A copy would have to be
re-taught each of those lessons one at a time, which is what `feedback_full_factorization`
forbids and what `ENUMERATION-PARITY`'s pairs 6 and 7 already refused for two clap registries.
Self-test row `S4` asserts the identity of the imported functions, so a future fork fails a row
rather than passing quietly.

TWO UNIVERSES, NEVER SUMMED, AND THE SECOND IS THE REASON THIS EXISTS.

  DIRECT     every tracked file whose bytes name the index path. This is the KM census's rule
             reused unchanged, and it is the universe a `git grep` gives you.

  INDIRECT   every tracked file that reads the REGISTRY. A reader can reach this artifact by
             resolving `limits.front_door.completeness.index` and never write the path down —
             `scripts/mandatory_index_bound_probe.py` does exactly that — so a path-keyed
             census is blind to it **by construction**, which is `0074`'s shape and `-2.5c2`'s
             finding arriving on a third surface. The members of this class that are NOT in
             DIRECT are the ones a path-keyed sweep cannot see, and they are printed by name.

The INDIRECT class is a **candidate** set in `pinned_git_tally_census.py`'s sense — membership
is *reads the registry*, which is exact, but *reaches this index* is not decided here. Naming
them is the point; classifying them is the reading leaf's.

THE SUBJECT'S PATH AND BOTH ORACLES ARE DERIVED, NEVER TYPED (`0033`): the index path and its
generator come from the registry's own front-door completeness declaration, and the checker
comes from resolving that declaration's `check` id against `scripts/check_doctrines.sh`'s
registry. So the two files that MUST classify as `generator` and `checker` are named by the
enforcement surface rather than by this script.

FLOORS, because an extractor that matches nothing reads exactly like a surface with no
consumers (`TOOLBOX.md` §7): an absent registry, no front-door completeness block, an index path
that will not resolve, an unregistered `check`, an empty DIRECT universe, an empty INDIRECT
universe, or the generator/checker landing in another class each abort by name at **exit 2** —
distinct from any verdict, which is `-2.35`'s subject.

THERE IS DELIBERATELY NO FLOOR ON `structure_reader`, NOR ON *"INDIRECT has a member DIRECT
cannot see"*. The first class exists to be emptied and a floor over it would fire on the commit
that repairs it (`-2.26`); the second is a **verdict about the repository**, so an empty reading
is a finding and printing it is the whole job.

NOT A GATE. The exit code is instrument health; a repository with ten unrepaired structure
readers prints at exit 0, because the disposition belongs to the owning leaf.

Deterministic: no clock, no randomness, no network; every grouping is sorted before it is
printed. Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# THE ENGINE, IMPORTED. Row `S4` asserts these are the very objects that module defines.
from km_consumer_census import (  # noqa: E402
    CLASS_ORDER,
    MACHINE_SUFFIXES,
    Floor,
    Shape,
    classify,
    path_pattern,
    read,
    sections_read,
    tracked,
)

REGISTRY = "docs/live-doc-registry.json"
COLLECTION = "docs/tasks/"
DOCTRINE_DRIVER = "scripts/check_doctrines.sh"

# One section of the index, or the shape of one of its rows. Held as patterns over the
# CONSUMER's text: a file writing `## Node id domain` or matching `- ID: \`` is reading this
# artifact's internal layout, whatever it does with the result.
#
# EACH TOKEN CARRIES THE SECTION IT REACHES, for the reason the KM census records: a leaf moving
# ONE section needs the members of THAT section, and the union over-states the blast radius while
# hiding which member is actually reached. `0080` moves the DOMAIN and leaves the IDENTITY table
# where it is, so the split is exactly the actionable one here.
SECTION_IDENTITY = "identity_table"
SECTION_DOMAIN = "id_domain"
STRUCTURE_TOKENS = (
    ("## Members", SECTION_IDENTITY, "the identity-table section heading"),
    ("task-tree-identity", SECTION_IDENTITY, "the identity table's declared fence id"),
    ("## Node id domain", SECTION_DOMAIN, "the id-domain section heading — THE SECTION `0080` "
                                         "MOVES"),
    ("task-node-ids", SECTION_DOMAIN, "the id domain's declared fence id — THE SECTION `0080` "
                                      "MOVES"),
)
# The rendered grammar of one id row, `- ID: \`X\``, plain or regex-escaped. Kept narrow: a
# loose pattern would match ordinary prose about ids and drown the class it isolates. This is
# the grammar `0080` relocates into the shard set, so a file carrying it is the class to read.
SECTION_ID_ROW = "id_row"
ROW_SHAPE_RE = re.compile(r"- ID: \\?`")
ROW_SHAPE_WHY = "the `- ID:` row grammar, which `0080` moves into the shard set"

SECTION_ORDER = (SECTION_IDENTITY, SECTION_DOMAIN, SECTION_ID_ROW)


def shape() -> Shape:
    """This subject's structure vocabulary, in the engine's own container."""
    return Shape(tokens=STRUCTURE_TOKENS, row_re=ROW_SHAPE_RE, row_why=ROW_SHAPE_WHY,
                 row_section=SECTION_ID_ROW, order=SECTION_ORDER)


def subject() -> tuple[str, str, str]:
    """`(index, generator, checker)` — every one of them derived from a declaration."""
    reg_path = os.path.join(ROOT, REGISTRY)
    if not os.path.exists(reg_path):
        raise Floor(f"{REGISTRY} is absent — the subject and both oracles are derived from it")
    with open(reg_path, encoding="utf-8") as fh:
        reg = json.load(fh)
    comp = None
    for rec in reg.get("surfaces", []):
        if rec.get("path") == COLLECTION:
            comp = (((rec.get("limits") or {}).get("front_door") or {})
                    .get("completeness")) or None
            break
    if not comp:
        raise Floor(f"{REGISTRY} declares no front-door completeness block for {COLLECTION} — "
                    "the subject is read from that block, never typed here")
    index = comp.get("index")
    generator = comp.get("generator")
    check_id = comp.get("check")
    if not index or not os.path.exists(os.path.join(ROOT, index)):
        raise Floor(f"the declared index {index!r} does not resolve — the census would walk a "
                    "universe defined by a name nothing writes")
    if not generator or not os.path.exists(os.path.join(ROOT, generator)):
        raise Floor(f"the declared generator {generator!r} does not resolve")
    driver = os.path.join(ROOT, DOCTRINE_DRIVER)
    if not os.path.exists(driver):
        raise Floor(f"{DOCTRINE_DRIVER} is absent — the checker oracle is resolved through it")
    with open(driver, encoding="utf-8") as fh:
        rows = fh.read()
    m = re.search(rf'^\s*"{re.escape(check_id or "")}\|[^|]*\|([^"]+)"', rows, re.M)
    if not check_id or not m:
        raise Floor(f"the declared check {check_id!r} is registered in no {DOCTRINE_DRIVER} "
                    "row — the doctrine that owns this surface is unregistered, or the "
                    "extractor is broken")
    checker = m.group(1).strip()
    if not os.path.exists(os.path.join(ROOT, checker)):
        raise Floor(f"the registered check {checker} does not exist")
    return index, generator, checker


def shard_dir(index: str) -> str:
    """Where a sharded set would live, derived from the index path exactly as
    `task_index_shard_boundary_probe.shard_dir` derives it — never a second copy of a name.

    THE SHARD SET IS THE SURFACE, NOT A CONSUMER OF IT, which is the KM census's own finding:
    a universe admitting the shards reported 231 structure readers where 10 existed. Excluded
    here BEFORE the set exists, so the census does not have to be repaired by the commit that
    creates it.
    """
    return (index[:-3] if index.endswith(".md") else index) + "-shards/"


MODULE_IMPORT = "^[ \t]*(?:import|from)[ \t]+{mod}\\b"


def import_closure(seed: set[str], texts: dict[str, str]) -> tuple[set[str], list[str]]:
    """`(closure, reached-only-by-import)` over Python imports of anything already in the set.

    THE THIRD LEVEL OF `0074`'s SHAPE, AND THIS CENSUS FOUND IT ON ITSELF. The INDIRECT rule
    below seeds on *names the registry path*, and `scripts/mandatory_index_bound_probe.py` —
    the very reader `0080` §(g) names as invisible to a path-keyed grep over the INDEX — turned
    out to be invisible to a path-keyed grep over the REGISTRY too: it reads
    `L.REGISTRY` through an import and writes neither path. A universe derived from a path is
    blind to a reader that reaches that path through a MODULE, which is the same blindness one
    level deeper.

    The rule is a SYNTACTIC PROXY over the import forms this repository uses (`import m`,
    `from m import …`) and it is stated as one: it cannot see a dynamic import or an
    `importlib` call, and it is exact for everything here. Iterated to a fixpoint, so a reader
    two imports away is still reached.
    """
    closure = set(seed)
    while True:
        mods = {os.path.basename(p)[:-3]: p for p in closure if p.endswith(".py")}
        added = set()
        for p, text in texts.items():
            if p in closure or not p.endswith(".py"):
                continue
            for mod in sorted(mods):
                if re.search(MODULE_IMPORT.format(mod=re.escape(mod)), text, re.M):
                    added.add(p)
                    break
        if not added:
            break
        closure |= added
    return closure, sorted(closure - set(seed))


def census() -> dict:
    index, generator, checker = subject()
    sh = shape()
    ipat = path_pattern(index)
    rpat = path_pattern(REGISTRY)
    shards = shard_dir(index)
    trk = tracked()

    direct: list[dict] = []
    seed: set[str] = set()
    texts: dict[str, str] = {}
    for p in trk:
        if p == index or p.startswith(shards):
            continue    # the surface is not its own consumer, and neither are its shards
        try:
            text = read(p)
        except OSError:
            continue
        texts[p] = text
        if p != REGISTRY and rpat.search(text):
            seed.add(p)
        if not ipat.search(text):
            continue
        cls, why = classify(p, text, index, generator, checker, sh)
        reached = sections_read(text, sh) if cls == "structure_reader" else []
        direct.append({"path": p, "class": cls, "evidence": why,
                       "sections": [s for s, _ in reached],
                       "section_evidence": dict(reached),
                       "read_by": "machine" if p.endswith(MACHINE_SUFFIXES) else "human"})

    if not direct:
        raise Floor(f"zero tracked files name {index} — an empty universe reads exactly like a "
                    "surface with no consumers, and this one has two ENUMERATION-PARITY pairs")
    if not seed:
        raise Floor(f"zero tracked files name {REGISTRY} — the registry has readers by "
                    "construction (every mode of live_doc_inventory.py is one), so this is a "
                    "broken extractor rather than a repository fact")
    indirect, via_import = import_closure(seed, texts)

    # THE TWO ORACLE FLOORS ASSERT MEMBERSHIP, NOT CLASSIFICATION, and the distinction is the
    # KM census's own correction: `classify()` returns "generator" for `path == generator` by
    # IDENTITY, so comparing that back is a tautology. What is falsifiable is whether the
    # derived oracle appears in the universe at all — the generator or the registered check
    # ceasing to name the artifact, which is exactly how a derive-and-diff leg goes missing.
    got_gen = next((m["class"] for m in direct if m["path"] == generator), None)
    got_chk = next((m["class"] for m in direct if m["path"] == checker), None)
    if got_gen != "generator":
        raise Floor(f"{generator} classified {got_gen!r}, not 'generator' — the registry names "
                    "it, so the classifier is wrong, not the repository")
    if got_chk != "checker":
        raise Floor(f"{checker} classified {got_chk!r}, not 'checker' — same reason")

    by_class: dict[str, list[dict]] = {}
    for m in direct:
        by_class.setdefault(m["class"], []).append(m)
    named = {m["path"] for m in direct}
    return {
        "index": index,
        "generator": generator,
        "checker": checker,
        "tracked": len(trk),
        "direct": len(direct),
        "indirect_seed": len(seed),
        "indirect": len(indirect),
        "indirect_via_import": via_import,
        "indirect_only": sorted(p for p in indirect if p not in named),
        "by_class": {k: sorted(v, key=lambda m: m["path"])
                     for k, v in sorted(by_class.items())},
    }


def report(res: dict) -> None:
    print(f"task-index-consumers: {res['direct']} of {res['tracked']} tracked file(s) NAME "
          f"{res['index']}")
    print(f"  generator (oracle) {res['generator']}")
    print(f"  checker   (oracle) {res['checker']}")
    print()
    for cls in CLASS_ORDER:
        rows = res["by_class"].get(cls, [])
        mach = sum(1 for m in rows if m["read_by"] == "machine")
        print(f"  {cls:<17} {len(rows):>3}  ({mach} machine, {len(rows) - mach} human)")
    print()
    sr = res["by_class"].get("structure_reader", [])
    if sr:
        print("== STRUCTURE READERS — the only class a layout change breaks ==")
        for m in sr:
            print(f"  {m['read_by']:<7} {m['path']:<52} {'+'.join(m['sections'])}")
            print(f"          {m['evidence']}")
    else:
        print("== STRUCTURE READERS: none ==")
    print()
    print(f"== INDIRECT: {res['indirect']} tracked file(s) reach {REGISTRY} "
          f"({res['indirect_seed']} name it, {len(res['indirect_via_import'])} reach it through "
          "an import) ==")
    print("A reader can resolve limits.front_door.completeness.index and never name the path,")
    print("so a path-keyed census is blind to it BY CONSTRUCTION (0074) — and a reader that")
    print("reaches the registry through a MODULE is invisible to a path-keyed grep over the")
    print("REGISTRY too, which is the same blindness one level deeper. Reached only by import:")
    for p in res["indirect_via_import"] or ["  (none)"]:
        print(f"  {p}")
    print()
    print("Members of the indirect class NOT in the direct universe — the ones a `git grep`")
    print(f"over {res['index']} cannot see:")
    if res["indirect_only"]:
        for p in res["indirect_only"]:
            print(f"  {p}")
    else:
        print("  (none — every registry reader also names the path; a verdict, not a floor)")
    print()
    print("Two universes, never summed. The INDIRECT class is a CANDIDATE set: membership is "
          "`reaches the registry`, exact for this repository's import forms; `reaches this "
          "index` is the reading leaf's call. NOT A GATE.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed text and imported functions, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE LIVE SUBJECT FIRST (`TOOLBOX.md` §7's saturated-instrument trap).
    try:
        live = census()
        row("S0", live["direct"] > 0 and live["indirect"] > 0,
            f"the live subject clears every floor ({live['direct']} direct, "
            f"{live['indirect']} indirect)")
    except Floor as exc:
        live = None
        row("S0", False, f"the live subject trips a floor: {exc}")

    sh = shape()
    idx, gen, chk = "docs/TASK_TREE_INDEX.md", "scripts/g.py", "scripts/c.sh"

    # S1/S2/S3 — the SECTIONS are a set and each token reaches the section it declares.
    row("S1", sections_read("reads ## Members here", sh) == [(SECTION_IDENTITY,
        "the identity-table section heading")],
        "the identity heading reaches the identity section and nothing else")
    row("S2", [s for s, _ in sections_read("fenced_region task-node-ids", sh)] == [SECTION_DOMAIN],
        "the id-domain fence id reaches the domain section")
    row("S3", [s for s, _ in sections_read("## Members and ## Node id domain and - ID: `X`", sh)]
        == list(SECTION_ORDER),
        "a file reaching all three is reported with all three (sections are a SET)")

    # S4 — THE ENGINE IS IMPORTED, NOT FORKED, and this row is what keeps it that way.
    import km_consumer_census as km
    row("S4", classify is km.classify and sections_read is km.sections_read
        and path_pattern is km.path_pattern,
        "classify / sections_read / path_pattern ARE the KM census's objects (a fork fails here)")

    # S5 — precedence: the generator and the checker outrank a structure token.
    row("S5", classify(gen, "## Node id domain", idx, gen, chk, sh)[0] == "generator"
        and classify(chk, "## Node id domain", idx, gen, chk, sh)[0] == "checker",
        "generator and checker outrank a structure token (precedence is load-bearing)")
    row("S5b", classify("x.py", f"SKIP_RE={idx}", idx, gen, chk, sh)[0] == "explicit_skip",
        "an exclusion ASSIGNMENT naming the path is a skip, not a structure read")
    row("S5c", classify("x.md", f"see [the index]({idx})", idx, gen, chk, sh)[0] == "mention",
        "a link with no section token is a mention (survives any layout change)")
    row("S5d", classify("x.py", f"open('{idx}') ... '## Node id domain'", idx, gen, chk,
                        sh)[0] == "structure_reader",
        "naming the moved section IS the hazard class")

    # S6 — THE SHAPE IS A PARAMETER, PROVED BY SWEEPING IT. The KM's own vocabulary must find
    # NOTHING in this subject's text, and this subject's must find nothing in the KM's — without
    # which `shape` could be ignored and every row above would still pass.
    row("S6", not sections_read("## Node id domain", km.km_shape())
        and not sections_read("## Questions → shards", sh),
        "the two subjects' vocabularies are disjoint on each other's text (shape is live)")

    # S7 — the shard directory is DERIVED from the index path, so the census does not need
    # repairing by the commit that creates the set.
    row("S7", shard_dir("docs/TASK_TREE_INDEX.md") == "docs/TASK_TREE_INDEX-shards/",
        "the shard directory is derived from the index path, never typed")

    # F1..F3 — floors by name, at exit 2 rather than as a verdict.
    real_registry = REGISTRY
    real_driver = DOCTRINE_DRIVER
    for rid, setup, why in (
        ("F1", ("REGISTRY", "docs/no-such-registry.json"), "an absent registry"),
        ("F2", ("DOCTRINE_DRIVER", "scripts/no-such-driver.sh"),
         "an absent doctrine driver (the checker oracle)"),
    ):
        key, val = setup
        globals()[key] = val
        try:
            subject()
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")
        finally:
            globals()["REGISTRY"] = real_registry
            globals()["DOCTRINE_DRIVER"] = real_driver

    # F3 — and the oracles are PROVED LIVE rather than inert: the real registry resolves.
    try:
        i, g, c = subject()
        row("F3", i.endswith(".md") and g.endswith(".py") and c.endswith(".sh"),
            f"the real declarations resolve ({i}, {g}, {c}) — the oracles are live, not inert")
    except Floor as exc:
        row("F3", False, f"the real declarations do not resolve: {exc}")

    # S8 / S8b — THE IMPORT CLOSURE, IN BOTH DIRECTIONS. A file importing a seed module joins
    # the class; one importing something outside it does not. Without the second half, a closure
    # that swallowed every tracked `.py` would pass the first.
    seed = {"scripts/live_doc_inventory.py"}
    texts = {"scripts/live_doc_inventory.py": "REGISTRY = 'docs/live-doc-registry.json'",
             "scripts/reader.py": "import live_doc_inventory as L\n",
             "scripts/other.py": "import os\nimport sys\n",
             "scripts/prose.md": "import live_doc_inventory\n"}
    closure, via = import_closure(seed, texts)
    row("S8", "scripts/reader.py" in closure and via == ["scripts/reader.py"],
        "a file IMPORTING a seed module joins the indirect class and is reported as via-import")
    row("S8b", "scripts/other.py" not in closure and "scripts/prose.md" not in closure,
        "a file importing something outside the set does not join, and a non-`.py` never does")
    row("S8c", import_closure(seed, {**texts, "scripts/second.py":
                                     "import reader\n"})[0] >= closure | {"scripts/second.py"},
        "the closure iterates to a FIXPOINT — a reader two imports away is still reached")

    # L1 / L2 — THE LIVE TREE'S OWN CLASSES, reported rather than pinned. F1/F2 prove a
    # fabrication fires and say nothing about the repository; these say something about it, and
    # they deliberately assert STRUCTURE — that the class was computed, and that the closure
    # contains its seed — never a count, which would expire on the next commit (`-2.26`).
    if live is not None:
        row("L1", isinstance(live["indirect_only"], list),
            f"the live indirect-only class is computed and holds "
            f"{len(live['indirect_only'])} member(s) — reported, never pinned")
        row("L2", live["indirect"] >= live["indirect_seed"],
            f"the live closure contains its seed ({live['indirect_seed']} named + "
            f"{len(live['indirect_via_import'])} via import = {live['indirect']})")
    else:
        row("L1", False, "the live subject could not be measured, so the class is unchecked")
        row("L2", False, "the live subject could not be measured, so the closure is unchecked")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<5} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"task-index-consumers --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census()
    except Floor as exc:
        print(f"task-index-consumers: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
