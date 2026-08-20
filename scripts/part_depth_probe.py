#!/usr/bin/env python3
"""What is a PART, for each `maintained_reference` singleton — and is that depth the surface's own, or the one that produces a better number?

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires this class to declare *"fixed per-part
limits"*, and [`0091`](../docs/decisions/0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md)
fixes the method: **the depth is derived from each class's CONTRACT, never from the number
it produces**, and before minting an operation to bound a part you measure whether the part
is already partitioned below the depth the selector reads.

`0091` applied that to one `rolling_ledger` and ended with an honest limit — *"a live
population of one … a reason not to apply it to a third surface without measuring that
surface first."* This instrument is that measurement, over the **fourteen** singletons of
the `maintained_reference` class. It sizes the question; it does not rule on one.

FIVE LEGS, NEVER SUMMED
-----------------------
**ANATOMY** — every surface's `##` and `###` counts and, for three candidate selectors, the
part count, the worst part and the share of the file the partition accounts for. The three
are `_parts` at level 2 (what the registry's `sections` selector implements), `_parts` at
level 3 (the same function re-depthed), and NESTED level-3 (level 3 *within* level 2, which
no selector implements yet). **Partition-floored**: for level 2, the file preamble plus the
sections must reproduce the fence-masked file byte for byte, so a section the splitter drops
cannot hide inside a comfortable percentage.

**ADDRESSING** — the unit the repository's own readers already cite the surface BY, derived
from every tracked `*.md`: `§N`, `section N`, `step N`, `rule N`, `part N`, and anchor links
`(path#fragment)`. Each citation is resolved against the surface's own headings and reports
the LEVEL it lands on. A citation that resolves to no heading at any level is counted and
kept visible rather than dropped — it means the surface's addressable unit is finer than any
heading it has, which is a fact about the contract and not a parse failure.

**MASS** — the share of a surface's level-2 content bytes that already lies inside a `###`.
This separates *a file whose parts are one level down* from *a file where a few sections
happen to have subheadings*. A partition of the file covers more of it than it leaves out,
so the line is a strict majority; that is a definition rather than a tuned threshold, and
the measured population is bimodal well away from it.

**FLAT-SCAN SOUNDNESS** — `_parts` at level 3 is a FLAT scan: a `##` line is not a boundary,
so content before the first `###` is dropped and a level-3 part can run ACROSS a `##`
boundary. Both are measured per surface, in bytes and in parts. Wherever they are non-zero a
level-3 re-depth needs a selector that does not exist yet.

**FENCE** — `_parts` fence-masks (a `##` inside a fenced block is an example, not a
partition) while `measure()` does not, so a part's declared size can exclude bytes the
file's own ceiling counts. Reported as the masked bytes AND as an ORDERING INVERSION test:
whether the worst part under the masked measure is the same section as the worst part under
the raw one. A percentage understates this; an inversion means a per-part limit would rank
the file's largest section as one of its smallest.

NOT A GATE. The exit code is instrument health: a surface with no admissible depth prints at
**0**, and a tripped floor is **2**. Deterministic, read-only, repo-relative (§4).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

import live_doc_inventory as L  # noqa: E402  (path set above, deliberately)

REGISTRY = "docs/live-doc-registry.json"

H2 = re.compile(r"^## ")
H3 = re.compile(r"^### ")

# A sectional citation: the surface's BASENAME, then a sectional word, then a number.
# `part` is included because TOOLBOX.md's two level-2 sections are literally named `Part 1`
# and `Part 2` -- excluding it would rig the addressing leg toward level 3 on the one
# surface where the leg decides anything.
CITE_WORD = r"(?:§|section |sections |step |steps |rule |rules |part )"

# A heading that opens with its own number: `## 6. …`, `### 6.1 …`, `## Part 1 — …`.
HEAD_NUM = re.compile(r"^(?:Part\s+)?(\d+(?:\.\d+)?)[.\s—:-]")

# The addressing leg abstains below this many unambiguously-resolved citations. A 3-vs-2
# sample is not evidence about a contract, and letting it decide would be exactly the
# "rule by the number you happen to get" 0091 (c) forbids.
ADDRESSING_MIN = 5


def floor(msg: str) -> None:
    print(f"part-depth: FLOOR: {msg}", file=sys.stderr)
    raise SystemExit(2)


def population() -> list[tuple[str, str]]:
    """The class, DERIVED from the registry rather than listed here (0033 test 1)."""
    reg = json.load(open(os.path.join(ROOT, REGISTRY), encoding="utf-8"))
    out = [(r["surface_id"], r["path"]) for r in reg["surfaces"]
           if r.get("lifecycle") == "maintained_reference" and r.get("kind") == "singleton"]
    if not out:
        floor(f"no maintained_reference singleton in {REGISTRY} — the selector is broken, "
              "not the repository")
    return sorted(out, key=lambda t: t[1])


def masked_lines(path: str) -> list[str]:
    return L.strip_fences(open(os.path.join(ROOT, path), encoding="utf-8").read()).split("\n")


def raw_lines(path: str) -> list[str]:
    return open(os.path.join(ROOT, path), encoding="utf-8").read().split("\n")


def _bytes(lines: list[str]) -> int:
    return sum(len(ln.encode()) + 1 for ln in lines)


def nested_parts(path: str) -> list[dict]:
    """Level 3 WITHIN level 2 — the selector the ruling had to specify or refuse.

    IMPLEMENTED IN `live_doc_inventory`, CALLED HERE. It moved there at
    `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b1`, which is where `--partitions`,
    `--debt`, `per_part_state` and `check_live_doc_containment.measure_parts` all reach a
    part; a second copy in this instrument would be the half that drifts
    (`feedback_full_factorization`), and this probe's whole job is to be compared against
    what the registry actually reads. What survives here is the probe's NAME for one
    selector declaration, so every call site and every `--self-test` row is unchanged.

    Its three properties, and its one honest gap, are stated at
    `live_doc_inventory.nested_sections` — once, where the code is.
    """
    return L._parts({"kind": "sections", "file": path, "heading_level": 3, "nested": True})


def anatomy(path: str) -> dict:
    m = L.measure(path)
    ml = masked_lines(path)
    i2 = [i for i, ln in enumerate(ml) if H2.match(ln)]
    i3 = [i for i, ln in enumerate(ml) if H3.match(ln)]

    p2 = L._parts({"kind": "sections", "file": path, "heading_level": 2})
    p3 = L._parts({"kind": "sections", "file": path, "heading_level": 3})
    pn = nested_parts(path)

    # PARTITION FLOOR, level 2: preamble + sections must reproduce the MASKED file exactly.
    # `_parts` costs a section as `name + level + 2` for its heading line, which is the
    # heading reconstructed rather than copied, so the floor is stated against that model.
    if i2:
        pre = _bytes(ml[:i2[0]])
        if pre + sum(p["bytes"] for p in p2) != _bytes(ml):
            floor(f"{path}: level-2 partition does not reproduce the masked file "
                  f"({pre} + {sum(p['bytes'] for p in p2)} != {_bytes(ml)})")
    def agg(ps):
        return {"n": len(ps),
                "worst": max((p["bytes"] for p in ps), default=0),
                "worst_name": max(ps, key=lambda p: p["bytes"])["name"] if ps else "—",
                "cov": 100.0 * sum(p["bytes"] for p in ps) / m["bytes"] if m["bytes"] else 0.0}

    return {"measure": m, "h2": len(i2), "h3": len(i3),
            "preamble": _bytes(ml[:i2[0]]) if i2 else _bytes(ml),
            "l2": agg(p2), "l3": agg(p3), "nested": agg(pn)}


def flat_scan_damage(path: str) -> dict:
    """What `_parts(heading_level=3)` drops and what it merges across a `##` boundary."""
    ml = masked_lines(path)
    i2 = [i for i, ln in enumerate(ml) if H2.match(ln)]
    i3 = [i for i, ln in enumerate(ml) if H3.match(ln)]
    if not i3:
        return {"dropped": _bytes(ml), "spanning": 0, "applicable": False}
    dropped = _bytes(ml[:i3[0]])
    ends = i3[1:] + [len(ml)]
    spanning = sum(1 for s, e in zip(i3, ends) if any(s < x < e for x in i2))
    return {"dropped": dropped, "spanning": spanning, "applicable": True}


def mass_under_h3(path: str) -> float:
    """Share of level-2 CONTENT bytes already inside a `###`."""
    ml = masked_lines(path)
    i2 = [i for i, ln in enumerate(ml) if H2.match(ln)]
    if not i2:
        return 0.0
    b = i2 + [len(ml)]
    tot = inside = 0
    for j, i in enumerate(i2):
        body = ml[i + 1:b[j + 1]]
        tot += _bytes(body)
        k = [x for x, ln in enumerate(body) if H3.match(ln)]
        if k:
            inside += _bytes(body[k[0]:])
    return 100.0 * inside / tot if tot else 0.0


def fence_state(path: str) -> dict:
    """Masked bytes, and whether masking INVERTS which section is the worst part."""
    raw = raw_lines(path)
    ml = masked_lines(path)
    i2 = [i for i, ln in enumerate(raw) if ln.startswith("## ")]
    # BOTH sides carry the phantom byte `str.split` leaves for a trailing newline, exactly
    # as `_parts` does, so it cancels. Subtracting from `measure()` instead would report
    # -1 B on a file with no fence at all, and a negative mask is a broken instrument
    # reading as a small one.
    masked_bytes = _bytes(raw) - _bytes(ml)
    if not i2:
        return {"masked": masked_bytes, "inverted": False, "raw_worst": "—",
                "raw_worst_bytes": 0, "masked_worst_bytes": 0}
    b = i2 + [len(raw)]
    rawsec = {raw[i][3:].strip(): _bytes(raw[i:b[j + 1]]) for j, i in enumerate(i2)}
    p2 = {p["name"]: p["bytes"]
          for p in L._parts({"kind": "sections", "file": path, "heading_level": 2})}
    rw = max(rawsec, key=lambda k: rawsec[k])
    mw = max(p2, key=lambda k: p2[k]) if p2 else "—"
    return {"masked": masked_bytes, "inverted": rw != mw, "raw_worst": rw,
            "raw_worst_bytes": rawsec[rw], "masked_worst_bytes": p2.get(mw, 0)}


def corpus() -> dict[str, str]:
    return {p: open(os.path.join(ROOT, p), encoding="utf-8", errors="replace").read()
            for p in L.tracked() if p.endswith(".md")}


def anchor(text: str) -> str:
    a = re.sub(r"[^\w\s-]", "", text.lower())
    return re.sub(r"\s+", "-", a.strip())


def addressing(path: str, texts: dict[str, str]) -> dict:
    """Which heading LEVEL the repository's own citations of this surface land on."""
    base = os.path.basename(path)
    ml = masked_lines(path)
    heads = {lvl: [ln[lvl + 1:].strip() for ln in ml if ln.startswith("#" * lvl + " ")]
             for lvl in (2, 3, 4)}
    by_num: dict[str, set[int]] = {}
    by_anchor: dict[str, int] = {}
    for lvl, hs in heads.items():
        for h in hs:
            mnum = HEAD_NUM.match(h)
            if mnum:
                by_num.setdefault(mnum.group(1), set()).add(lvl)
            by_anchor.setdefault(anchor(h), lvl)

    pat = re.compile(re.escape(base) + r"(?:'s)?\s*(?:\(\w+\)\s*)?" + CITE_WORD + r"\s*(\d+(?:\.\d+)?)",
                     re.I)
    frag = re.compile(r"\]\(<?[^)\s#]*" + re.escape(base) + r"#([^)\s]+)>?\)")

    tally = {2: 0, 3: 0, 4: 0}
    ambiguous = unresolved = 0
    for text in texts.values():
        for m in pat.finditer(text):
            lv = by_num.get(m.group(1))
            if not lv:
                unresolved += 1
            elif len(lv) > 1:
                ambiguous += 1
            else:
                tally[next(iter(lv))] += 1
        for m in frag.finditer(text):
            lv = by_anchor.get(m.group(1))
            if lv is None:
                unresolved += 1
            else:
                tally[lv] += 1

    l2, l3 = tally[2], tally[3] + tally[4]
    if l3 >= ADDRESSING_MIN and l3 > l2:
        verdict = "L3"
    elif l2 >= ADDRESSING_MIN and l2 > l3:
        verdict = "L2"
    else:
        verdict = "insufficient"
    return {"l2": l2, "l3": l3, "ambiguous": ambiguous, "unresolved": unresolved,
            "verdict": verdict}


def rule(a: dict, addr: dict, mass: float) -> tuple[str, str]:
    """The two-leg rule. Neither leg alone descends; both must point down."""
    if a["h2"] == 0:
        return "inapplicable", "declares no `##` section at all — a per-part limit has no subject"
    if a["h3"] == 0:
        return "level_2", "no substructure below the selector's depth exists to descend into"
    if addr["verdict"] == "L3" and mass > 50.0:
        return "re_depth", (f"both legs point down: {addr['l3']} of "
                            f"{addr['l2'] + addr['l3']} resolved citations land at level 3, "
                            f"and {mass:.1f} % of level-2 mass is already inside a `###`")
    refused = []
    if addr["verdict"] != "L3":
        refused.append("addressing " + (f"lands at level 2 ({addr['l2']} vs {addr['l3']})"
                                        if addr["verdict"] == "L2"
                                        else f"is insufficient ({addr['l2']}/{addr['l3']} resolved"
                                             f"{', ' + str(addr['unresolved']) + ' unresolved' if addr['unresolved'] else ''})"))
    if mass <= 50.0:
        refused.append(f"mass is {mass:.1f} % (`###` refines some sections, it does not partition the file)")
    return "level_2", "; ".join(refused)


# A catalogue row: a GFM table row whose FIRST cell is a backticked repository path. That shape
# is what makes a part's members DERIVABLE, and derivable membership is the whole difference
# between a collection and a section that happens to contain a table.
ROW_MEMBER_RE = re.compile(r"^\|\s*`([A-Za-z0-9_./-]+\.(?:py|sh|md|rs|toml|json))`")
# A strict majority, for the reason 0093 (b) gives for the mass leg: a partition of a thing covers
# more of it than it leaves out. Not a tuned threshold -- a definition.
COLLECTION_SHARE = 50.0


def collection_parts(path: str) -> list[dict]:
    """Which of a surface's parts are COLLECTIONS wearing a section, and by how much.

    `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.63a`. `0091` (c) fixes the method -- the depth is
    derived from the contract, never from the number it produces -- and `0093` applied it once to
    get from `##` to `###`. This leg applies the SAME method one level further, because a part
    whose contract is *one row per member* has an addressable unit finer than any heading it owns.

    TWO LEGS, BOTH REQUIRED, mirroring `0093` (b)'s refusal to let either descend alone:

    * **SHARE** -- the fraction of the part's bytes that are member rows. A strict majority, so a
      section that merely CONTAINS a table does not qualify.
    * **RESOLUTION** -- every path a member row names must resolve to a tracked file. That is what
      makes the member set DERIVABLE rather than declared, and it is the property a completeness
      check needs. One unresolvable row and the set is hand-kept, whatever its share.

    Reported per part, never summed: a surface can hold both kinds and TOOLBOX.md does.
    """
    trackedset = set(L.tracked())
    out = []
    for name, body, lvl in L.nested_sections(masked_text(path), 3):
        total = _bytes(body)
        members, unresolved, row_bytes = [], 0, 0
        for line in body:
            m = ROW_MEMBER_RE.match(line)
            if not m:
                continue
            row_bytes += len(line.encode()) + 1
            members.append(m.group(1))
            if m.group(1) not in trackedset:
                unresolved += 1
        share = (row_bytes / total * 100) if total else 0.0
        out.append({"part": name, "bytes": total, "members": len(members),
                    "row_bytes": row_bytes, "share": round(share, 1),
                    "unresolved": unresolved,
                    "verdict": ("collection" if share > COLLECTION_SHARE and members
                                and not unresolved else "prose")})
    return out


def masked_text(path: str) -> str:
    return L.strip_fences(open(os.path.join(ROOT, path), encoding="utf-8").read())


def member_addressing(path: str, texts: dict[str, str], members: list[str]) -> dict:
    """How the repository cites this catalogue: by SECTION, or by MEMBER.

    `0093` (a)'s addressing leg, one level down and with the same discipline -- the citations
    resolve, and the count is what decides. A section citation is `TOOLBOX.md section N`; a member
    citation is the member's own path, named anywhere outside the catalogue itself.
    """
    base = os.path.basename(path)
    sec = re.compile(re.escape(base) + r"(?:'s)?\s*(?:\(\w+\)\s*)?(?:§|section |part )\s*\d",
                     re.I)
    s = m = 0
    cited = set()
    for p, text in texts.items():
        s += len(sec.findall(text))
        if p == path:
            continue
        for mem in members:
            n = text.count(mem)
            if n:
                m += n
                cited.add(mem)
    return {"section": s, "member": m, "members_cited": len(cited),
            "members_total": len(set(members)),
            "ratio": (m / s) if s else None}


def report(as_json: bool) -> int:
    pop = population()
    texts = corpus()
    rows = []
    for sid, path in pop:
        a = anatomy(path)
        addr = addressing(path, texts)
        mass = mass_under_h3(path)
        flat = flat_scan_damage(path)
        fence = fence_state(path)
        verdict, reason = rule(a, addr, mass)
        rows.append({"surface_id": sid, "path": path, "verdict": verdict, "reason": reason,
                     "anatomy": a, "addressing": addr, "mass_under_h3": round(mass, 1),
                     "flat_scan": flat, "fence": fence})

    if as_json:
        print(json.dumps(rows, indent=2, sort_keys=True))
        return 0

    print(f"{'SURFACE':44s} {'BYTES':>8s} {'##':>3s} {'###':>4s} "
          f"{'L2 n':>5s} {'L2 worst':>9s} {'L2 cov':>7s} "
          f"{'NEST n':>6s} {'NEST worst':>10s} {'MASS':>6s} {'CITES L2/L3':>12s}  VERDICT")
    for r in rows:
        a, ad = r["anatomy"], r["addressing"]
        print(f"{r['path']:44s} {a['measure']['bytes']:8d} {a['h2']:3d} {a['h3']:4d} "
              f"{a['l2']['n']:5d} {a['l2']['worst']:9d} {a['l2']['cov']:6.1f}% "
              f"{a['nested']['n']:6d} {a['nested']['worst']:10d} {r['mass_under_h3']:5.1f}% "
              f"{ad['l2']:5d}/{ad['l3']:<6d} {r['verdict']}")

    print()
    tally: dict[str, int] = {}
    for r in rows:
        tally[r["verdict"]] = tally.get(r["verdict"], 0) + 1
    print("VERDICTS  " + "  ".join(f"{k}={v}" for k, v in sorted(tally.items()))
          + f"   over {len(rows)} maintained_reference singleton(s), derived from {REGISTRY}")
    for r in rows:
        print(f"  {r['path']:44s} {r['verdict']:13s} {r['reason']}")

    print()
    print("COLLECTION PARTS — a part whose contract is one row per MEMBER has an addressable unit")
    print("                   finer than any heading it owns (`-4.63a`); both legs must hold.")
    total_coll = 0
    for _sid, path in pop:
        cps = [c for c in collection_parts(path) if c["members"]]
        for c in cps:
            if c["verdict"] != "collection" and c["share"] < 25.0:
                continue
            total_coll += c["verdict"] == "collection"
            print(f"  {path:26s} {c['part'][-44:]:46s} {c['bytes']:8d} B  "
                  f"{c['members']:3d} member(s)  {c['share']:5.1f}% rows  "
                  f"{c['unresolved']:2d} unresolved  {c['verdict']}")
    print(f"  => {total_coll} part(s) across the class are COLLECTIONS wearing a section: a strict")
    print(f"     majority of their bytes are member rows AND every named path resolves, so the")
    print(f"     member set is DERIVABLE rather than hand-declared.")
    for _sid, path in pop:
        cps = [c for c in collection_parts(path) if c["verdict"] == "collection"]
        if not cps:
            continue
        allm = []
        for name, body, lvl in L.nested_sections(masked_text(path), 3):
            if name not in {c["part"] for c in cps}:
                continue
            allm += [m.group(1) for m in (ROW_MEMBER_RE.match(l) for l in body) if m]
        ad = member_addressing(path, texts, allm)
        r = f"{ad['ratio']:.0f}x" if ad["ratio"] else "—"
        print(f"     {path}: cited BY MEMBER {ad['member']} times against {ad['section']} by "
              f"section ({r}); {ad['members_cited']} of {ad['members_total']} members cited")

    print()
    print("FLAT-SCAN SOUNDNESS — what `_parts(heading_level=3)` costs, per surface:")
    any_damage = False
    for r in rows:
        f = r["flat_scan"]
        if not f["applicable"]:
            continue
        any_damage = any_damage or f["dropped"] > 0 or f["spanning"] > 0
        print(f"  {r['path']:44s} drops {f['dropped']:7d} B before the first `###`, "
              f"{f['spanning']:2d} part(s) span a `##` boundary")
    print("  => a level-3 re-depth is UNSOUND wherever either column is non-zero: the flat scan"
          if any_damage else "  => no surface loses anything to the flat scan")
    print("     is not a nesting, so the ruling must specify a nested selector or refuse (b).")

    print()
    print("FENCE — `_parts` masks fences, `measure()` does not; an INVERSION means a per-part")
    print("        limit would rank the file's largest section as one of its smallest:")
    for r in rows:
        f = r["fence"]
        if f["masked"] == 0:
            continue
        flag = "INVERTED" if f["inverted"] else "ordering held"
        extra = (f" — raw worst is `{f['raw_worst']}` at {f['raw_worst_bytes']:,} B, "
                 f"measured at {f['masked_worst_bytes']:,} B" if f["inverted"] else "")
        print(f"  {r['path']:44s} {f['masked']:7d} B masked  {flag}{extra}")

    print()
    print("NOT A GATE: exit 0 is instrument health. This sizes the question; the ruling is the leaf's.")
    return 0


# ---------------------------------------------------------------------------
# --self-test: rung R1 throughout (0047) — swept module constants, in-process
# rebinding and constructed fixtures under `.cache/scratch/`, so there is no
# `perl -i` substitution that can silently fail to match and no tracked file to
# restore. EVERY FLOOR IS A PAIR: the row that fires and the near miss that must
# stay silent, which is `-4.2`'s measured lesson — a floor that only ever passes
# is indistinguishable from no floor.
#
# Exit codes are DISCRIMINATED rather than "nonzero means it fired": a floor
# raises SystemExit(2), a clean run returns 0, and anything else means the
# instrument is broken.
# ---------------------------------------------------------------------------

FIXTURES = os.path.join(ROOT, ".cache", "scratch", "part_depth_probe")


def _fixture(name: str, text: str) -> str:
    """Write one constructed subject and return its REPO-RELATIVE path.

    Repo-relative because every path this instrument handles is, and because
    `0031` puts scratch on the repository volume under `.cache/scratch/`.
    """
    os.makedirs(FIXTURES, exist_ok=True)
    path = os.path.join(FIXTURES, name)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    return os.path.relpath(path, ROOT)


def _floors(fn, *a, **k) -> bool:
    """True when `fn` refuses at exit 2 — the instrument's own floor code."""
    try:
        fn(*a, **k)
    except SystemExit as e:
        return e.code == 2
    return False


def self_test() -> int:
    import shutil
    import subprocess

    rows: list[tuple[str, bool, str]] = []

    def row(label: str, ok: bool, note: str = "") -> None:
        rows.append((label, ok, note))

    before = subprocess.run(["git", "status", "--porcelain"], cwd=ROOT,
                            capture_output=True, text=True).stdout

    try:
        # --- S0: the LIVE subject clears every floor FIRST. TOOLBOX.md §7's
        # saturated-instrument trap: on an already-red tree no row below could
        # be attributed to its own carrier.
        pop = population()
        live = {p: anatomy(p) for _, p in pop}
        row("S0 the live population clears every floor", True,
            f"{len(pop)} surface(s), no partition floor tripped")

        # --- P1/P2: the POPULATION floor, in both directions. A derived
        # selector that matches nothing must die loudly, not report a tidy zero.
        global REGISTRY
        real = REGISTRY
        empty = _fixture("empty-registry.json",
                         json.dumps({"surfaces": [{"surface_id": "x", "path": "README.md",
                                                   "kind": "collection",
                                                   "lifecycle": "bounded_snapshot"}]}))
        try:
            REGISTRY = empty
            row("P1 a registry with no member of the class FLOORS", _floors(population))
            REGISTRY = real
            row("P2 the real registry does not floor", not _floors(population),
                f"{len(population())} member(s)")
        finally:
            REGISTRY = real

        # --- F1/F2: the PARTITION floor. A splitter that drops a section must
        # be caught by arithmetic rather than by a comfortable percentage.
        lossy = _fixture("lossy.md", "pre\n## A\nbody\n## B\nbody\n")
        row("F2 a well-formed subject does not floor", not _floors(anatomy, lossy))
        _bytes_real = globals()["_bytes"]
        try:
            globals()["_bytes"] = lambda lines: _bytes_real(lines) + (7 if len(lines) > 3 else 0)
            row("F1 a lossy level-2 split FLOORS", _floors(anatomy, lossy))
        finally:
            globals()["_bytes"] = _bytes_real

        # --- A1/A2/A3: the ADDRESSING leg reaches BOTH verdicts and abstains
        # below its minimum. A leg that can only return one answer is not a leg.
        sub3 = _fixture("cited3.md", "# T\n## Alpha\nx\n### 6. deep\ny\n")
        sub2 = _fixture("cited2.md", "# T\n## 6. shallow\nx\n### Beta\ny\n")
        cites = lambda base, n: {"c.md": f"see {base} §6 " * n}
        row("A1 citations landing on a `###` read L3",
            addressing(sub3, cites("cited3.md", 6))["verdict"] == "L3")
        row("A2 citations landing on a `##` read L2",
            addressing(sub2, cites("cited2.md", 6))["verdict"] == "L2")
        row(f"A3 below {ADDRESSING_MIN} citations the leg ABSTAINS",
            addressing(sub3, cites("cited3.md", ADDRESSING_MIN - 1))["verdict"] == "insufficient")
        row(f"A3b at exactly {ADDRESSING_MIN} it decides",
            addressing(sub3, cites("cited3.md", ADDRESSING_MIN))["verdict"] == "L3")

        # --- R1/R2/R3: THE RULE ITSELF, in every direction it can go. This is
        # what the whole ruling rests on, so neither leg may decide alone.
        a_sub = {"h2": 2, "h3": 3}
        down = {"verdict": "L3", "l2": 0, "l3": 90, "unresolved": 0}
        up = {"verdict": "L2", "l2": 90, "l3": 0, "unresolved": 0}
        row("R1 both legs down => re_depth", rule(a_sub, down, 98.0)[0] == "re_depth")
        row("R2 addressing down, mass short => level_2", rule(a_sub, down, 49.0)[0] == "level_2")
        row("R3 mass down, addressing up => level_2", rule(a_sub, up, 98.0)[0] == "level_2")
        row("R4 no `##` at all => inapplicable",
            rule({"h2": 0, "h3": 0}, up, 0.0)[0] == "inapplicable")
        row("R5 no `###` => level_2 without consulting either leg",
            rule({"h2": 9, "h3": 0}, down, 98.0)[0] == "level_2")

        # --- N1/N2: the NESTED selector's two specified properties, asserted on
        # the LIVE population rather than on a fixture — they are what makes it
        # the selector the ruling names.
        # Coverage may RISE, and the reason is accounting rather than content: a `##`
        # section split into k parts is costed for k heading lines instead of one, and
        # the synthesized names (`Alpha / Beta`, `Alpha «preamble»`) are longer than the
        # headings they stand for. So the asserted property is one-sided — no byte is
        # DROPPED — and it is paired with N1b, which is the one a re-depth is FOR.
        lost = [p for _, p in pop if live[p]["nested"]["cov"] < live[p]["l2"]["cov"] - 0.01]
        row("N1a nested coverage never FALLS below level-2 coverage", not lost,
            f"max rise {max((live[p]['nested']['cov'] - live[p]['l2']['cov'] for _, p in pop), default=0):.2f} pp"
            " (heading accounting, not content)")
        grew = [p for _, p in pop if live[p]["nested"]["worst"] > live[p]["l2"]["worst"]]
        row("N1b a nested split never makes the worst part BIGGER", not grew,
            f"{sum(1 for _, p in pop if live[p]['nested']['worst'] < live[p]['l2']['worst'])}"
            " surface(s) improved, the rest exactly equal")
        degen = [p for _, p in pop
                 if live[p]["h3"] == 0 and live[p]["nested"]["n"] != live[p]["l2"]["n"]]
        row("N2 nested degenerates to level 2 where no `###` exists", not degen,
            f"{sum(1 for _, p in pop if live[p]['h3'] == 0)} such surface(s)")

        # --- D1: the flat-scan conclusion is NOT vacuous. If every surface lost
        # nothing to the flat scan, "specify a nested selector" would be advice
        # about a problem that does not exist.
        damaged = [p for _, p in pop
                   if flat_scan_damage(p)["applicable"]
                   and (flat_scan_damage(p)["dropped"] or flat_scan_damage(p)["spanning"])]
        row("D1 the flat scan really does lose content", bool(damaged),
            f"{len(damaged)} of {sum(1 for _, p in pop if live[p]['h3'])} surface(s) with a `###`")

        # --- I1/I2: the INVERSION test fires and is silent, on constructed
        # subjects, so neither verdict depends on today's repository.
        # `strip_fences` blanks a fenced line's CONTENT and keeps the line, so a masked
        # section still costs one byte per line. An inversion therefore needs the fenced
        # section to be WIDER rather than merely longer — which is exactly the live case:
        # `CODEBASE_ANALYSIS.md`'s `Module map` is 2,145 fenced lines that measure ~1 B
        # each. Getting this wrong is how the first draft of this row passed vacuously.
        inv = _fixture("inverted.md",
                       "# T\n## Small\n" + "\n".join("x" * 4 for _ in range(200))
                       + "\n## Fenced\n```\n"
                       + "\n".join("y" * 500 for _ in range(10)) + "\n```\n")
        plain = _fixture("plain.md", "# T\n## Small\nx\n## Big\n" + "y" * 400 + "\n")
        row("I1 a fence-dominated section INVERTS the ordering",
            fence_state(inv)["inverted"])
        row("I2 a subject with no fence does not", not fence_state(plain)["inverted"]
            and fence_state(plain)["masked"] == 0)

        # --- C1..C5: the COLLECTION leg (`-4.63a`). Both its legs must be able to
        # REFUSE, on constructed subjects, or the verdict is a constant wearing a
        # predicate — and the live population must reach both verdicts too, or the
        # ruling it feeds is about nothing.
        coll = _fixture("coll.md", "# T\n## P\n### Cat\nintro\n"
                        + "\n".join(f"| `scripts/live_doc_inventory.py` | row {i} |"
                                    + "z" * 200 for i in range(8)) + "\n")
        prose = _fixture("prose.md", "# T\n## P\n### Essay\n" + ("word " * 400) + "\n"
                         "| `scripts/live_doc_inventory.py` | one row |\n")
        unres = _fixture("unres.md", "# T\n## P\n### Cat\n"
                         + "\n".join(f"| `scripts/does_not_exist_{i}.py` | row |" + "z" * 200
                                     for i in range(8)) + "\n")
        cv = {c["part"]: c for c in collection_parts(coll)}
        pv = {c["part"]: c for c in collection_parts(prose)}
        uv = {c["part"]: c for c in collection_parts(unres)}
        row("C1 a majority-row part with resolving members is a COLLECTION",
            any(c["verdict"] == "collection" for c in cv.values()),
            f"share {max(c['share'] for c in cv.values()):.1f}%")
        row("C2 a minority-row part is PROSE — the share leg can refuse",
            all(c["verdict"] == "prose" for c in pv.values()),
            f"share {max(c['share'] for c in pv.values()):.1f}% — a section containing a table "
            "is not a collection")
        row("C3 one unresolvable member refuses it — the set must be DERIVABLE",
            all(c["verdict"] == "prose" for c in uv.values()),
            f"{max(c['unresolved'] for c in uv.values())} unresolved of "
            f"{max(c['members'] for c in uv.values())} at "
            f"{max(c['share'] for c in uv.values()):.1f}% share")
        livec = [c for _, p in pop for c in collection_parts(p) if c["members"]]
        row("C4 the LIVE population reaches BOTH verdicts",
            any(c["verdict"] == "collection" for c in livec)
            and any(c["verdict"] == "prose" for c in livec),
            f"{sum(1 for c in livec if c['verdict'] == 'collection')} collection, "
            f"{sum(1 for c in livec if c['verdict'] == 'prose')} prose")
        # DELETE THE SUBJECT (§9): with no member row recognised, nothing can qualify.
        real_re = globals()["ROW_MEMBER_RE"]
        try:
            globals()["ROW_MEMBER_RE"] = re.compile(r"^(?!)")
            row("C5 delete the subject — a blind row matcher finds NO collection",
                not any(c["verdict"] == "collection"
                        for _, p in pop for c in collection_parts(p)),
                "the row predicate is load-bearing, not incidental")
        finally:
            globals()["ROW_MEMBER_RE"] = real_re

        # --- T1: the instrument left the tracked tree alone.
        after = subprocess.run(["git", "status", "--porcelain"], cwd=ROOT,
                               capture_output=True, text=True).stdout
        row("T1 no tracked file changed", before == after)
    finally:
        shutil.rmtree(FIXTURES, ignore_errors=True)

    failed = 0
    for label, ok, note in rows:
        print(f"{'PASS' if ok else 'FAIL'}  {label:56s} {note}")
        failed += 0 if ok else 1
    print(f"\npart_depth_probe --self-test: {len(rows)} row(s), {failed} failed")
    return 0 if failed == 0 else 1

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true", help="emit every leg as JSON")
    ap.add_argument("--self-test", action="store_true", dest="self_test",
                    help="rung-R1 rows proving every floor fires AND stays silent")
    args = ap.parse_args()
    return self_test() if args.self_test else report(args.json)


if __name__ == "__main__":
    raise SystemExit(main())
