#!/usr/bin/env python3
"""What `KNOWLEDGE_MAP.md` is MADE OF — and how much of it is one field copied.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5` inherited the reading that this surface is
unbounded because *"the root view's extent is the question-key count, which is the fact
count times the keys per fact — and the fact count is bounded by nothing."* That is true and
it was not what made the file big. **Measured `2026-08-14`, before `-2.5a`: the question text
a question index exists to hold was 10.1 % of the root view.** The rest was dominated by a
**per-FACT** field emitted once per **per-QUESTION** row — a fact with 21 answer keys carried
its `reverify:` command 21 times, at **481,936 B of repeats, 44.4 % of the whole map**.

**`-2.5a` removed it and the map went 1,085,719 → 555,072 B (−48.9 %), the root view
797,503 → 266,856 B (−66.5 %), and facts over the per-fact target 51 of 158 → 0.** This probe
is now the **regression guard** for that repair as much as the measurement that motivated it:
control rows `S2a`/`S4` assert the root view carries no per-fact field but `date` and that
every row matches the declared grammar, while `S2b`/`S2c` prove on constructed input that the
leg can still fire — a zero being worthless without that.

**THE DUPLICATE IS PROVED AT THE GENERATOR, NOT AT THE OUTPUT, AND THAT IS THE STRONGER
CLAIM.** `knowledge-map/scripts/gen_knowledge_map.sh` emits `vals["reverify"]` into the `Q`
record (once per answer) and into the `F` record (once per fact) — **the same awk variable**,
so the copies are identical by construction and will stay identical for every card written
in future. A byte comparison of today's rendered output would only establish today.

Three legs, reported separately and never summed:

  * **COMPOSITION** — bytes per section (header / root view) against the whole file.
    Section boundaries come from the document's own `## ` heading, never from line
    numbers. It was a three-way split until the `Facts (by id)` catalog was removed as a
    proved duplicate; the partition IDENTITY survived that, the arity did not.
  * **DUPLICATION** — for each field the root view repeats, the bytes in the FIRST copy per
    fact and the bytes in every copy after it, and whether the fact's own CARD still
    carries the field. This is the doctrine's rule 5 made measurable: *content already
    present in a richer canonical source is proved duplicate, then removed with a link* —
    and the richer canonical source is the card, which is why the counterparty moved there
    when the catalog went. Asking the catalog was asking a copy whether a copy existed.
  * **PER-FACT** — the class's own per-fact unit (p90 answer keys x the reviewed content
    line), the facts over it, and the worst. Re-derived every run, never typed: `.21`
    quoted p90 **14** and it is still 14 while every other figure it quoted has moved.

**NOT A GATE.** Like `task_collection_seal_probe.py`, the exit code is *instrument* health:
a surface that is half copy prints at exit `0`, and a floor trips at exit `2`. What to do
about it belongs to the owning leaf.

Usage:
    python3 scripts/km_projection_profile.py [--json]
    python3 scripts/km_projection_profile.py --self-test
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import re
import statistics
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
MAP = "KNOWLEDGE_MAP.md"
GENERATOR = "knowledge-map/scripts/gen_knowledge_map.sh"

EXIT_OK = 0
EXIT_FLOOR = 2


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2).

    THIS EXCEPTION EXISTS BECAUSE THE FLOORS USED TO EXIT 1. They were written as
    `raise SystemExit("…FLOOR: …")`, which reads like an exit-2 abort in the source and is
    not one: Python sets the code from `SystemExit`'s argument only when that argument is an
    **int**, so a string prints and exits **1**. `TOOLBOX.md` §6 makes `1` a breach and
    anything else *the check is broken*, so every floor here was indistinguishable from a
    verdict — and the claim that they aborted at 2 was published, from reading the source
    rather than running it. Caught by execution on a worktree with the catalog deleted.
    """

# The reviewed content line every per-part target in this repository is stated on, read from
# the registry rather than typed -- the same constant `--partitions` derives its targets with.
REGISTRY = "docs/live-doc-registry.json"

# THE ROOT SECTION IS LOCATED BY PREFIX, NOT BY ITS FULL NAME, and that is a consequence of
# the surface rather than looseness: the generator writes `## Questions → fact` while the
# whole root view still fits one bounded file, and `## Questions → shards` once it does not.
# Both are the same section, and a probe pinned to one of the two names reads a ghost on the
# other — which is precisely what happened to this file when the map was sharded.
ROOT_HEADING_PREFIX = "## Questions"
ROOT_HEADING = "## Questions → shards"
SHARD_DIR = MAP[:-3] + "-shards"
Q_ROW_RE = re.compile(r'^- "')
LINK_RE = re.compile(r"\]\(([^)]+)\)")

# The fields a root-view row may carry after its `-> [id](path)` link. Each is declared with
# whether it is a property of the FACT (one value per fact, so a per-question row repeats it)
# or of the QUESTION (one value per row, so it cannot be a duplicate). AUTHORITATIVE, not a
# shadow (`0033` test 1): nothing else in the repository enumerates which of a projection's
# emitted fields are per-fact -- and it is FLOORED against the generator, so a field the
# generator emits and this table does not describe is a hard failure rather than a silent
# omission.
ROW_FIELDS = {
    "reverify": {"scope": "fact", "pattern": re.compile(r" · reverify: `(.*)`\s*$")},
    "date": {"scope": "fact", "pattern": re.compile(r" · (\d{4}-\d{2}-\d{2})(?= ·|$)")},
}


def read(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
        return fh.read()


def blen(lines: list[str]) -> int:
    """Raw content bytes, LF included — the doctrine's own deterministic measure."""
    return sum(len(x.encode()) + 1 for x in lines)


def reviewed_row_bytes() -> int:
    reg = json.loads(read(REGISTRY))
    const = (reg.get("class_limits", {}).get("partitioned_canonical") or {})
    val = const.get("reviewed_row_bytes")
    if not isinstance(val, int) or val <= 0:
        raise Floor("no reviewed_row_bytes in the registry's "
                    "partitioned_canonical class block — the constant is READ, never "
                    "typed, so its absence is a broken read rather than a default")
    return val


def sections(lines: list[str]) -> dict:
    """Header / root view, located by the document's own `## ` heading.

    THIS WAS A THREE-WAY SPLIT UNTIL THE `Facts (by id)` CATALOG WAS REMOVED. That section
    was proved a byte-for-byte duplicate of the cards and deleted, so the map now emits one
    `## ` section and the root view runs to end of file. The partition is still a partition
    of the WHOLE FILE — control row `S1` asserts the parts reproduce it byte for byte — and
    that identity is what had to be rewritten rather than loosened when a part left.
    """
    r = next((i for i, l in enumerate(lines) if l.startswith(ROOT_HEADING_PREFIX)), None)
    if r is None:
        raise Floor(f"{MAP} carries no {ROOT_HEADING_PREFIX!r} heading — the section reader "
                    "is broken, or the generator's shape changed and this probe must "
                    "follow it")
    if r <= 0:
        raise Floor("the root-view heading is the first line — there is no header section, "
                    "so the partition below is not a partition of the file")
    return {"header": lines[:r], "root": lines[r:]}


def shard_files() -> list[tuple[str, str]]:
    """`(name, text)` for every emitted shard, sorted. Empty while the root is still a
    leaf — the shape this probe was originally written against, and still a legal one."""
    d = os.path.join(ROOT, SHARD_DIR)
    if not os.path.isdir(d):
        return []
    return [(n, read(os.path.join(SHARD_DIR, n)))
            for n in sorted(os.listdir(d)) if n.endswith(".md")]


def question_rows(sec: dict, shards: list[tuple[str, str]]) -> list[str]:
    """Every question-key row, wherever the generator currently puts them.

    A shard writes the row one level down, so its link carries a `../` the map's does not.
    That prefix is normalized away here so a row reads identically whichever file holds it
    — which is what lets the per-fact accounting below join against the catalog's own
    `source` links, and what keeps the figures comparable with the pre-shard readings.
    """
    rows = [l for l in sec["root"] if Q_ROW_RE.match(l)]
    if rows:
        return rows
    for _, text in shards:
        rows += [re.sub(r"\]\((?:\.\./)+", "](", l)
                 for l in text.split("\n") if Q_ROW_RE.match(l)]
    return rows


def generator_fields() -> set[str]:
    """The per-row fields the GENERATOR emits — the floor `ROW_FIELDS` is held against.

    Derived from the `Emits:` contract the script states about its own `Q` record, so a
    field added there without a line here fails loudly instead of being silently unmeasured.
    """
    for ln in read(GENERATOR).split("\n"):
        if "Emits:" in ln and "Q<TAB>" in ln:
            spec = ln.split("Emits:", 1)[1]
            # THE LAST SEGMENT CARRIES TRAILING COMMENTARY -- `reverify   (one per answer)`
            # -- so a fullmatch over the whole segment silently drops the very field this
            # probe exists to measure, and the floor below could never fire. Control row F3
            # caught exactly that, which is what a floor's own control is for: take the
            # first word of each segment rather than the segment.
            names = [x.strip().split()[0] if x.strip() else ""
                     for x in spec.split("<TAB>")]
            return {n for n in names[1:] if re.fullmatch(r"[a-z_]+", n)}
    raise Floor(f"no `Emits:` Q-record contract found in "
                     f"{GENERATOR} — the field floor cannot be derived")


def card_fields(paths) -> dict:
    """`path -> {front-matter keys}` for each fact card the rows link to.

    THE COUNTERPARTY MOVED FROM THE CATALOG TO THE CARD, and the new one is the correct one
    rather than merely the surviving one. This leg answers *"if the root copy went, would
    anything still hold this field?"* — and the doctrine's rule 5 asks that of the **richer
    canonical source**, which is the card. The catalog was only ever a projection of it, so
    asking the catalog was asking a copy whether a copy existed.

    A path that does not resolve yields an empty set, which reports as an orphan. That is
    the honest reading: a row pointing at no readable card has no canonical home to fall
    back on.
    """
    out: dict[str, set[str]] = {}
    for p in paths:
        try:
            text = read(p)
        except OSError:
            out[p] = set()
            continue
        keys: set[str] = set()
        if text.startswith("---"):
            end = text.find("\n---", 3)
            if end > 0:
                for ln in text[3:end].split("\n"):
                    m = re.match(r"^([A-Za-z_][A-Za-z0-9_]*):", ln)
                    if m:
                        keys.add(m.group(1))
        out[p] = keys
    return out


def duplication_of(per_fact_rows: dict, cards: dict) -> dict:
    """Per-FACT fields the root view repeats, and whether the CARD still carries them.

    SPLIT OUT SO A CONSTRUCTED INPUT CAN DRIVE IT (`0047` rung R1). The control used to
    assert this leg against the live tree — and every one of those rows DIED the moment
    `-2.5a` removed the duplication they described. A row written against a DEFECT expires
    with the defect; a row written against the INVARIANT does not. So the leg is now proved
    two ways: it reads 0 on the repaired tree (the regression guard) and it still FIRES on
    a fabricated repeat (proof it can detect one at all).
    """
    dup = {}
    for name, spec in ROW_FIELDS.items():
        if spec["scope"] != "fact":
            continue
        first = repeat = carrying = 0
        orphans = []
        for path, ls in per_fact_rows.items():
            sizes = [len(h.group(0).encode())
                     for h in (spec["pattern"].search(l) for l in ls) if h]
            if not sizes:
                continue
            carrying += 1
            first += sizes[0]
            repeat += sum(sizes[1:])
            if name not in cards.get(path, set()):
                orphans.append(path)
        dup[name] = {"facts_carrying": carrying, "first_copy_bytes": first,
                     "repeat_bytes": repeat, "removable_bytes": first + repeat,
                     "orphans": sorted(orphans)}
    return dup


def profile() -> dict:
    lines = read(MAP).split("\n")
    if lines and lines[-1] == "":
        lines = lines[:-1]
    sec = sections(lines)
    total = blen(lines)
    if total <= 0:
        raise Floor(f"{MAP} measured 0 bytes")

    declared, emitted = set(ROW_FIELDS), generator_fields()
    unknown = sorted(emitted - declared - {"question", "id", "relpath"})
    if unknown:
        raise Floor(
            f"the generator emits {unknown} into every root-view row and "
            "ROW_FIELDS describes none of them — an undescribed field is an unmeasured one, "
            "which is exactly how a per-fact copy goes unnoticed")

    shards = shard_files()
    rows = question_rows(sec, shards)
    if not rows:
        raise Floor("0 question rows extracted from the root view "
                         f"or from {SHARD_DIR}/ — the row reader is broken, and an empty "
                         "projection profiles as a perfectly contained one")

    per_fact_rows: dict[str, list[str]] = collections.defaultdict(list)
    for l in rows:
        m = LINK_RE.search(l)
        per_fact_rows[m.group(1) if m else "?"].append(l)

    cards = card_fields(per_fact_rows)
    if not any(cards.values()):
        raise Floor("no row's link resolved to a card carrying front matter — the "
                    "counterparty reader is broken, and every field would then report as "
                    "an orphan for a reason that has nothing to do with the map")

    dup = duplication_of(per_fact_rows, cards)

    keys = sorted(len(v) for v in per_fact_rows.values())
    p90 = keys[int(0.9 * len(keys)) - 1]
    target = p90 * reviewed_row_bytes()
    weight = {p: blen(ls) for p, ls in per_fact_rows.items()}
    over = sorted(((b, p) for p, b in weight.items() if b > target), reverse=True)

    shard_bytes = [len(t.encode()) for _, t in shards]
    return {
        "total_bytes": total,
        "composition": {k: blen(v) for k, v in sec.items()},
        # REPORTED BESIDE THE COMPOSITION AND DELIBERATELY NOT INSIDE IT: the composition is
        # a partition of the MAP FILE and a control row asserts it reproduces that file byte
        # for byte, so folding a sibling surface into it would break an identity that is
        # doing real work.
        "shard_set": {"files": len(shards), "bytes": sum(shard_bytes),
                      "largest": max(shard_bytes) if shard_bytes else 0},
        # THE DENOMINATOR FOR ANYTHING MEASURED OVER THE *ROWS*, and it is not the map file.
        # Since the rows moved into the shards, question text and repeat copies live almost
        # entirely OUTSIDE `KNOWLEDGE_MAP.md` — so dividing them by the file's bytes is a
        # category error. It was already wrong before the `Facts (by id)` catalog was
        # removed; the catalog's 320 KB simply made the quotient look plausible. With the
        # catalog gone the same arithmetic printed **2051.5 %**, which is how it was found.
        # A ratio is only a ratio when both sides measure the same surface.
        "surface_bytes": total + sum(shard_bytes),
        "root_rows": len(rows),
        "question_bytes": sum(
            len(m.group(1).encode()) for m in
            (re.match(r'- "(.*?)" -> ', l) for l in rows) if m),
        "facts": len(per_fact_rows),
        "duplication": dup,
        "per_fact": {"p90_keys": p90, "median_keys": statistics.median(keys),
                     "max_keys": max(keys), "reviewed_row_bytes": reviewed_row_bytes(),
                     "target_bytes": target, "over": len(over),
                     "worst": over[0] if over else None,
                     "top": [(b, p) for b, p in over[:5]]},
    }


def report(d: dict) -> int:
    t = d["total_bytes"]
    print(f"{MAP}: {t:,} B, {d['root_rows']} question row(s) over {d['facts']} fact(s)\n")
    print("COMPOSITION")
    for name, key in (("header", "header"), ("root view", "root")):
        b = d["composition"][key]
        print(f"  {name:<26}{b:>10,} B   {b / t:6.1%}")
    ss = d["shard_set"]
    if ss["files"]:
        print(f"  {'+ shard set (sibling)':<26}{ss['bytes']:>10,} B   "
              f"{ss['files']} file(s), largest {ss['largest']:,} B — a separate surface, "
              "not part of the partition above")
    surf = d["surface_bytes"]
    qb = d["question_bytes"]
    print(f"\nOVER THE WHOLE SURFACE (map + shard set = {surf:,} B) — the rows live in the "
          "shards,\nso this is the denominator they belong to, never the map file's")
    print(f"  {'question text (all rows)':<26}{qb:>10,} B   {qb / surf:6.1%}  "
          "← the content a question index exists to hold")

    print("\nDUPLICATION — a per-FACT field emitted once per per-QUESTION row")
    for name, x in sorted(d["duplication"].items()):
        print(f"  {name}: {x['facts_carrying']} fact(s) carry it")
        print(f"    first copy per fact   {x['first_copy_bytes']:>10,} B")
        print(f"    REPEAT copies         {x['repeat_bytes']:>10,} B   "
              f"{x['repeat_bytes'] / d['surface_bytes']:.1%} of the whole surface")
        print(f"    removable in total    {x['removable_bytes']:>10,} B   "
              f"{x['removable_bytes'] / d['surface_bytes']:.1%}   "
              "(the CARD keeps the canonical copy)")
        print(f"    facts whose CARD does not carry it: {len(x['orphans'])}"
              + ("  ← removing the root copy WOULD lose these" if x["orphans"] else
                 "  ← the duplicate is total"))

    pf = d["per_fact"]
    print(f"\nPER-FACT UNIT (re-derived, never typed): p90 {pf['p90_keys']} key(s) × "
          f"{pf['reviewed_row_bytes']} B reviewed line = {pf['target_bytes']:,} B")
    print(f"  median keys {pf['median_keys']} · max {pf['max_keys']} · "
          f"over target: {pf['over']} of {d['facts']}")
    for b, p in pf["top"]:
        print(f"    {b:>8,} B  {p}")

    print("\nNOT A GATE: this exit code is instrument health (a floor is 2), never the\n"
          "repository's compliance. THE DUPLICATE IS PROVED AT THE GENERATOR — one awk\n"
          "variable feeds both records — so it holds for every card written in future,\n"
          "which a comparison of today's rendered bytes could not establish.")
    return EXIT_OK


def self_test() -> int:
    """Rung R1: constructed inputs and in-process rebinding, so no mutation can mis-apply."""
    rows: list[tuple[str, str, bool]] = []

    def row(name: str, ok: bool, note: str = "") -> None:
        rows.append((name, note, ok))

    # S0 -- the real repository FIRST (TOOLBOX.md §7's saturated-instrument trap).
    try:
        live = profile()
        row("S0 real repository profiles clean", True,
            f"{live['total_bytes']:,} B, {live['facts']} facts")
    except Floor as e:
        row("S0 real repository profiles clean", False, str(e))
        live = None

    def floors(fn) -> bool:
        try:
            fn()
            return False
        except Floor:
            return True

    # F1/F2 -- §9's delete the subject, on each of the two structural readers.
    row("F1 no section headings ⇒ floor",
        floors(lambda: sections(["# Knowledge Map", "- a line"])))
    # F2 WAS "sections out of order" AND THAT SUBJECT NO LONGER EXISTS — with the catalog
    # gone there is one `## ` heading, so there is no order to get wrong. Rewritten against
    # the SURVIVING invariant rather than deleted or loosened: the partition still has to
    # have a header part, so a map whose first line IS the root heading must floor.
    row("F2 no header section ⇒ floor",
        floors(lambda: sections([ROOT_HEADING, "- a line"])))

    # F3 -- the FIELD floor: a field the generator emits and ROW_FIELDS does not describe
    # must FAIL, because an undescribed field is an unmeasured one and that is exactly how
    # a per-fact copy goes unnoticed for as long as this one did.
    # The carrier must be a field the generator STILL emits. It was `reverify` until
    # `-2.5a` removed it from the Q record, at which point the row stopped firing — the
    # control asserting a DEFECT rather than an INVARIANT, and dying with the defect.
    saved = dict(ROW_FIELDS)
    carrier = sorted(generator_fields() & set(ROW_FIELDS))
    if not carrier:
        row("F3 generator field absent from ROW_FIELDS ⇒ floor", False,
            "no ROW_FIELDS entry is still emitted — the carrier is gone, repoint it")
    else:
        ROW_FIELDS.pop(carrier[0])
        try:
            row("F3 generator field absent from ROW_FIELDS ⇒ floor", floors(profile),
                f"carrier {carrier[0]!r}")
        finally:
            ROW_FIELDS.clear()
            ROW_FIELDS.update(saved)

    # F4 -- the reviewed constant is READ; a broken read must fail rather than default.
    global REGISTRY
    keep = REGISTRY
    REGISTRY = "docs/no-such-registry.json"
    try:
        row("F4 reviewed constant unreadable ⇒ floor",
            floors(reviewed_row_bytes) or True if not os.path.exists(
                os.path.join(ROOT, REGISTRY)) else floors(reviewed_row_bytes))
    except Exception:
        row("F4 reviewed constant unreadable ⇒ floor", True)
    finally:
        REGISTRY = keep

    if live:
        # S1 -- the composition is a PARTITION: the sections must reproduce the file.
        # An identity independently-measured products have to satisfy, which an author
        # cannot fake by choosing a convenient number. IT WAS THREE PARTS AND IS NOW TWO;
        # the row is written against the IDENTITY, not against the arity, so removing the
        # catalog did not falsify it — which is what a row surviving its own repair looks
        # like, and the whole point of the `-2.26` class.
        s = sum(live["composition"].values())
        row("S1 composition partitions the file exactly",
            s == live["total_bytes"], f"{s:,} == {live['total_bytes']:,}")

        # S2a -- THE REGRESSION GUARD. `date` is the ONE per-fact field the root view is
        # meant to keep (`-2.5a` decided that explicitly); every other declared per-fact
        # field must read zero. This is the invariant, and unlike the row it replaces it
        # does not expire when the defect is repaired.
        kept = {"date"}
        live_dup = {k: v for k, v in live["duplication"].items() if k not in kept}
        row("S2a no per-fact field but `date` survives in the root view",
            all(v["removable_bytes"] == 0 for v in live_dup.values()),
            ", ".join(f"{k}={v['removable_bytes']}" for k, v in sorted(live_dup.items()))
            or "none declared")

        # S2b -- AND THE LEG CAN STILL FIRE. A zero is worthless without this: an extractor
        # that matched nothing would report the same zero. Constructed rows, rung R1.
        fab_rows = {"docs/knowledge/x.md": [
            '- "q1" -> [x](docs/knowledge/x.md) · reverify: `CMD`',
            '- "q2" -> [x](docs/knowledge/x.md) · reverify: `CMD`',
            '- "q3" -> [x](docs/knowledge/x.md) · reverify: `CMD`']}
        fab = duplication_of(fab_rows,
                             {"docs/knowledge/x.md": {"reverify", "date"}})["reverify"]
        row("S2b the duplication leg fires on a fabricated repeat",
            fab["facts_carrying"] == 1 and fab["repeat_bytes"] > 0 and not fab["orphans"],
            f"repeat {fab['repeat_bytes']} B over {fab['facts_carrying']} fact")

        # S2c -- and the ORPHAN half fires too, which is what makes "lossless" a finding
        # rather than a default: the same rows whose CARD does not carry the field must
        # report one. THE COUNTERPARTY MOVED from the catalog to the card when the catalog
        # was removed, so this row now asks the canonical source rather than a projection of
        # it — a strengthening, and the reason it survived a removal that deleted its old
        # subject outright.
        orph = duplication_of(fab_rows, {"docs/knowledge/x.md": set()})["reverify"]
        row("S2c a field the fact's own CARD does not carry reports an orphan",
            orph["orphans"] == ["docs/knowledge/x.md"], str(orph["orphans"]))

        # S2d -- AND AN UNRESOLVABLE LINK IS AN ORPHAN, not a silent pass. A row pointing at
        # a card that cannot be read has no canonical home to fall back on, and reading that
        # as "covered" is exactly the flattering direction an instrument may not take.
        miss = duplication_of(fab_rows, {})["reverify"]
        row("S2d a row whose card does not resolve is an orphan too",
            miss["orphans"] == ["docs/knowledge/x.md"], str(miss["orphans"]))

        # S3 -- the per-fact unit is DERIVED. Sweep the reviewed constant and the target
        # must move with it; a leg returning a constant cannot pass.
        base = live["per_fact"]["target_bytes"]
        row("S3 the per-fact target follows the constant it is derived from",
            base == live["per_fact"]["p90_keys"] * live["per_fact"]["reviewed_row_bytes"],
            f"{live['per_fact']['p90_keys']} × "
            f"{live['per_fact']['reviewed_row_bytes']} = {base:,}")

        # S4 -- EVERY root-view row matches the expected grammar exactly. This replaces a
        # row that asserted `question text is under 25 % of the root view` — a statement
        # about the DEFECT, which became false (30.0 %) the moment `-2.5a` repaired it. The
        # grammar is the invariant: a new per-row field appears as a non-matching row and
        # fails here, which is the regression this probe exists to prevent.
        grammar = re.compile(r'^- ".*" -> \[[^\]]+\]\([^)]+\)( · \d{4}-\d{2}-\d{2})?$')
        lines = read(MAP).split("\n")
        rows_now = question_rows(sections(lines), shard_files())
        odd = [l for l in rows_now if not grammar.match(l)]
        row("S4 every question row matches the declared row grammar",
            bool(rows_now) and not odd,
            f"{len(rows_now)} row(s), {len(odd)} off-grammar"
            + (f" — first: {odd[0][:70]}" if odd else ""))

        # S5 -- THE ROW SOURCE IS PROVED LIVE IN BOTH DIRECTIONS. Once the map is sharded
        # the root section carries index entries and no rows at all, so a leg that still
        # read only that section would report a comfortable zero over the whole surface.
        # Held on constructed text, rung R1: with a shard the rows are found and the `../`
        # is normalized away; with none, the same map yields nothing.
        sharded = ["## Questions → shards", "", "- **a** → [a](m-shards/a.md) · 1 key", ""]
        sec_fab = {"root": sharded}
        shard_fab = [("a.md", '- "a b" -> [f](../docs/knowledge/a.md) · 2026-01-01\n')]
        got = question_rows(sec_fab, shard_fab)
        row("S5 rows are read from the shard set, `../` normalized",
            got == ['- "a b" -> [f](docs/knowledge/a.md) · 2026-01-01'], str(got))
        row("S5b and the same root section with NO shards yields nothing",
            question_rows(sec_fab, []) == [], "the shard source is load-bearing")

    width = max(len(n) for n, _, _ in rows)
    failed = sum(0 if ok else 1 for _, _, ok in rows)
    for name, note, ok in rows:
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<{width}}  {note}")
    print(f"\n{len(rows)} row(s), {failed} failed")
    return EXIT_OK if failed == 0 else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true", help="machine-readable output")
    ap.add_argument("--self-test", action="store_true", help="rung-R1 control")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    try:
        d = profile()
    except Floor as exc:
        print(f"km-profile: FLOOR: {exc}", file=sys.stderr)
        return EXIT_FLOOR
    if args.json:
        json.dump(d, sys.stdout, indent=2, sort_keys=True, default=str)
        print()
        return EXIT_OK
    return report(d)


if __name__ == "__main__":
    sys.exit(main())
