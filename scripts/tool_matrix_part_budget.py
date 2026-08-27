#!/usr/bin/env python3
"""What the governed part is MADE OF, and how large a reduction of it is actually LANDABLE.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66` was registered because `LIVE-DOC-CONTAINMENT`
went RED at E3 and blocked a commit: `USER_GUIDE.md`'s `Tool matrix sweeps` part reached its
inclusive per-part ceiling. That leaf recorded, in its own words, that the derivation its
`VERIFY` step depends on **has no tracked producer** — *"making it one is owed to whoever
executes this leaf"*. This is that producer, and it reports one thing the leaf did not know
to ask for.

**FOUR READINGS, AND THE SECOND IS THE ONE THAT DECIDES AN OPERATION.**

* **SUBJECT** — the governed part, its inclusive ceiling, and its headroom in bytes and in
  transaction quanta. Read through `live_doc_inventory.per_part_state`, which is the gate's
  own measurement, so this instrument cannot disagree with the gate about how big the part is.
* **WINDOW** — the reduction sizes that can actually LAND in one commit. The lower bound is
  the ceiling's: shed at least this much and the part carries one full transaction of
  headroom again. The upper bound is a surprise, and it is the reason this mode exists:
  `live_doc_inventory._debt_row` **fails** a measurement sitting more than one allowance
  below its pinned baseline — *"lower the baseline so the ceiling can ratchet down"* — while
  [`0084`](../docs/decisions/0084-a-landed-reduction-moves-the-pin-and-a-warning-state-holds-the-record.md)
  §(a) rules that the pin moves in a **later** commit than the reduction it measures. So a
  repair larger than one allowance is unlandable in the shape the decision record prescribes.
  That contradiction is `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.35`'s, and it is *deferred*
  under the cap — which makes the window a hard constraint on any leaf repairing a part, not
  a curiosity.
* **BULLETS** — the fenced option enumeration split into its members, the `-gate` subset, and
  how many of each fit in the headroom that exists now and in the headroom the window's upper
  bound would buy. This is the derivation the leaf named; the parent's own corrected figures
  are re-derived here rather than quoted.
* **ANATOMY** — the part partitioned into its `###` blocks and, within each, into prose,
  enumerated members and readout lists. The operation `.66b` picks is chosen from this, not
  from the order three candidates happened to be written in.

**THE WINDOW IS PROBED THROUGH THE GATE'S OWN PREDICATE, NEVER RE-IMPLEMENTED.** The upper
bound is found by *calling* `_debt_row` at candidate cuts and reading whether it fails. A
second copy of that inequality here would be free to drift from the one the driver runs, which
is the failure `feedback_full_factorization` names — and a window that disagreed with the gate
would send a leaf into a commit the gate then rejects. The bound is also **negative-controlled
in-line**: the leg must be observed to FIRE one byte past the reported maximum, so a removed
or defanged predicate reports a tripped floor instead of an unbounded window.

**EVERY CLASS OF THE ANATOMY IS FLOORED ON ITS DENOMINATOR.** The classes must partition the
part EXACTLY — their summed cost equals the byte figure `per_part_state` reports — so an
extractor that matched nothing reports a floor rather than a comfortable zero. A percentage
whose denominator nobody asserted is the shape that reported *identical* on two empty files.

**THE SUBJECT IS A FLAG, NOT A LITERAL** (rung R1, `TOOLBOX.md` §6: *a parameter sweep is
usually available for free*). `--surface` and `--fence` default to the leaf's subject and can
be swept to prove any floor is live without editing a file.

**NOT A GATE**, and the exit code is instrument health: any reading prints at `0`, a tripped
floor is `2`. Whether the window is empty is a fact about the repository and prints at `0`.
The non-uniformity of that convention across the instrument set is
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.18`'s, not this file's.
"""
from __future__ import annotations

import argparse
import json
import math
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
os.chdir(ROOT)

import live_doc_inventory as L  # noqa: E402

EXIT_OK, EXIT_FLOOR = 0, 2
REGISTRY = os.environ.get("LIVE_DOC_REGISTRY", "docs/live-doc-registry.json")

DEFAULT_SURFACE = "USER_GUIDE.md"
DEFAULT_FENCE = "enum:tool-matrix-options"

# A member of the enumeration is recognised by what HEADS its bullet, never by what a bullet
# MENTIONS. USER_GUIDE.md's own prose records why: `--iverilog-compile` is cross-referenced
# eleven times inside other members, so a predicate asking "is this option named below?" keeps
# passing after the option's own entry is deleted. `ENUMERATION-PARITY` pair 6 holds the same
# distinction against the clap `Cli`; this is that rule as a measurement.
BULLET_HEAD = re.compile(r"^- `(--[A-Za-z0-9][A-Za-z0-9-]*)")
LIST_ITEM = re.compile(r"^\s*- ")
CONTINUATION = re.compile(r"^\s+\S")
SUBHEAD = re.compile(r"^### (.+?)\s*$")


class Floor(SystemExit):
    """A tripped floor: the instrument is broken, not the repository."""

    def __init__(self, msg: str) -> None:
        print(f"tool-matrix-part-budget: FLOOR: {msg}", file=sys.stderr)
        super().__init__(EXIT_FLOOR)


# ---------------------------------------------------------------------------------
# SUBJECT — read through the gate's own measurement
# ---------------------------------------------------------------------------------
def record(surface: str, registry: str = REGISTRY) -> dict:
    with open(os.path.join(ROOT, registry), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg.get("surfaces", []):
        if rec.get("path") == surface:
            return rec
    raise Floor(f"{registry} declares no record for {surface} — there is no ceiling to "
                "measure a window against")


def subject(rec: dict) -> dict:
    """The governed part as the gate measures it, plus the ceiling arithmetic around it."""
    lim, debt = rec.get("limits") or {}, rec.get("transition_debt") or {}
    live = L.per_part_state(rec["path"], lim)
    if not live:
        raise Floor(f"{rec['path']} mints no per-part health target — "
                    "per_part_state() returned nothing to bound")
    ceiling = (L._per_part_block(lim) or {}).get("ceiling") or {}
    if not ceiling.get("bytes"):
        raise Floor(f"{rec['path']} declares no per-part byte ceiling")
    baseline = debt.get("baseline") or {}
    if not baseline.get("worst_bytes"):
        raise Floor(f"{rec['path']} carries no transition-debt baseline — the stale-headroom "
                    "leg has nothing to fire against and no window is derivable")
    # THE WINDOW IS ONLY MEANINGFUL FOR THE PART THE BASELINE NAMES. `_debt_row` compares the
    # LIVE worst part against a baseline pinned on a NAMED one; if the worst part has changed
    # identity the two numbers are about different subjects and the arithmetic is nonsense.
    if live["worst_part"] != baseline.get("worst_part"):
        raise Floor(f"{rec['path']}'s worst part is {live['worst_part']!r} but its debt "
                    f"baseline is pinned on {baseline.get('worst_part')!r} — the window would "
                    "compare two different subjects")
    quantum = live.get("quantum_bytes") or 0
    allowance = debt.get("allowance_bytes") or 0
    if not quantum:
        raise Floor(f"{rec['path']} declares no ceiling_basis.quantum_bytes")
    density = (L._per_part_block(lim) or {}).get("implied_density_bytes_per_line") or 0
    return {
        "path": rec["path"],
        "part": live["worst_part"],
        "bytes": live["worst_bytes"],
        "lines": live["worst_lines"],
        "max_line_bytes": live["worst_max_line_bytes"],
        "ceiling_bytes": ceiling["bytes"],
        "ceiling_lines": ceiling.get("lines"),
        "headroom_bytes": ceiling["bytes"] - live["worst_bytes"],
        "headroom_lines": (ceiling.get("lines") or 0) - live["worst_lines"],
        "quantum_bytes": quantum,
        "allowance_bytes": allowance,
        # Reported rather than assumed equal: a record whose ceiling quantum and whose owned
        # allowance have drifted apart is a finding, and the window uses the ALLOWANCE because
        # that is the constant `_debt_row` actually reads.
        "quantum_equals_allowance": quantum == allowance,
        "transactions_free": (ceiling["bytes"] - live["worst_bytes"]) / quantum,
        "quantum_lines": math.ceil(quantum / density) if density else None,
        "baseline_bytes": baseline["worst_bytes"],
    }


# ---------------------------------------------------------------------------------
# WINDOW — probed through `_debt_row`, never re-implemented
# ---------------------------------------------------------------------------------
def _leg_fires(rec: dict, live0: dict, cut: int) -> bool:
    """Does the containment gate's stale-headroom leg reject a reduction of `cut` bytes?"""
    fails: list[str] = []
    live = dict(live0)
    live["worst_bytes"] = live0["worst_bytes"] - cut
    L._debt_row(rec["path"], rec["transition_debt"], "per_part", "over-target", live,
                rec["limits"], fails.append)
    return bool(fails)


def window(rec: dict, subj: dict) -> dict:
    """The reduction sizes landable in ONE commit, bounded below by the ceiling and above by
    the gate's stale-headroom leg — the upper bound found by asking the leg, not by arithmetic.
    """
    live0 = L.per_part_state(rec["path"], rec["limits"])
    span = subj["bytes"]
    if _leg_fires(rec, live0, 0):
        raise Floor(f"{rec['path']} already fails the stale-headroom leg at a reduction of 0 — "
                    "the record is red before this instrument touches it")
    if not _leg_fires(rec, live0, span):
        raise Floor(f"{rec['path']}'s stale-headroom leg does not fire even when the part is "
                    f"reduced to 0 B — the leg is absent or defanged, and an unbounded window "
                    "is an instrument failure, not a finding")
    lo, hi = 0, span                       # lo never fires, hi always fires
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if _leg_fires(rec, live0, mid):
            hi = mid
        else:
            lo = mid
    # THE IN-LINE NEGATIVE CONTROL: the bound is only a bound if the leg is observed to fire
    # one byte past it. Asserted rather than assumed, because a monotone search over a
    # predicate that never fires would otherwise return `span` and read like a huge window.
    if not _leg_fires(rec, live0, lo + 1):
        raise Floor(f"{rec['path']}: the stale-headroom leg does not fire at {lo + 1} B, one "
                    f"byte past the reported maximum of {lo} B — the bound is not a bound")
    floor_reduction = max(0, subj["bytes"] - (subj["ceiling_bytes"] - subj["quantum_bytes"]))
    return {
        "min_reduction": floor_reduction,
        "min_reason": "restores one full transaction of headroom under the inclusive ceiling",
        "max_reduction": lo,
        "max_reason": "one byte more trips live_doc_inventory._debt_row's stale-headroom leg, "
                      "which 0084 (a) says may only be answered by a re-pin in a LATER commit",
        "width": lo - floor_reduction,
        "empty": lo < floor_reduction,
        "resulting_headroom_at_max": subj["ceiling_bytes"] - (subj["bytes"] - lo),
        "transactions_at_max": (subj["ceiling_bytes"] - (subj["bytes"] - lo))
        / subj["quantum_bytes"],
    }


# ---------------------------------------------------------------------------------
# The part's own text, masked exactly as the gate masks it
# ---------------------------------------------------------------------------------
def part_body(surface: str, part: str, level: int = 2) -> list[str]:
    with open(os.path.join(ROOT, surface), encoding="utf-8") as fh:
        masked = L.strip_fences(fh.read())
    for name, body in L._flat_sections(masked, level):
        if name == part:
            return body
    raise Floor(f"{surface} has no level-{level} section named {part!r} — the selector and "
                "the registry disagree about what the part is")


def fence_span(body: list[str], fence: str) -> tuple[int, int]:
    """(open, close) body indices of the declared enumeration fence."""
    o = c = None
    for i, line in enumerate(body):
        if f"<!--{fence}-->" in line:
            o = i
        if f"<!--/{fence}-->" in line:
            c = i
    if o is None or c is None:
        raise Floor(f"the {fence} fence is not closed in the part: open={o}, close={c} — "
                    "ENUMERATION-PARITY reads only inside this fence, so a missing marker is "
                    "a hard failure there too")
    if c <= o:
        raise Floor(f"the {fence} fence closes at {c} before it opens at {o}")
    return o, c


# ---------------------------------------------------------------------------------
# BULLETS — the enumeration's members, sized
# ---------------------------------------------------------------------------------
def bullets(body: list[str], fence: str) -> list[dict]:
    o, c = fence_span(body, fence)
    region = list(body[o:c + 1])
    region[0] = region[0].split(f"<!--{fence}-->")[-1]
    region[-1] = region[-1].split(f"<!--/{fence}-->")[0]
    if not "".join(region).strip():
        raise Floor(f"the {fence} region is empty")
    out: list[dict] = []
    cur: dict | None = None
    for line in region:
        m = BULLET_HEAD.match(line)
        if m:
            if cur:
                out.append(cur)
            cur = {"flag": m.group(1), "lines": [line]}
        elif cur is not None:
            cur["lines"].append(line)
    if cur:
        out.append(cur)
    if not out:
        raise Floor(f"the {fence} region yielded 0 members — the bullet head pattern matched "
                    "nothing and every count below would be a comfortable zero")
    for b in out:
        b["bytes"] = len("\n".join(b["lines"]).strip().encode())
        b["gate"] = b["flag"].endswith("-gate")
        del b["lines"]
    if not any(b["gate"] for b in out):
        raise Floor(f"the {fence} region yielded 0 members whose flag ends in `-gate` — the "
                    "gate subset is the population an eleventh gate joins, so an empty one "
                    "makes the budget meaningless")
    return out


# ---------------------------------------------------------------------------------
# ANATOMY — an EXACT partition of the part, floored on its own denominator
# ---------------------------------------------------------------------------------
def anatomy(body: list[str], part: str, fence: str, level: int = 2) -> dict:
    """Every body line assigned to exactly one class, plus the reconstructed heading.

    The blocks come from the part's OWN `###` structure rather than from names written here,
    so this reads any part with the same shape. Within a block, a line is a `members` line if
    it sits inside the declared fence, a `readouts` line if it is a list item or the indented
    continuation of one, and `prose` otherwise.
    """
    o, c = fence_span(body, fence)
    heads = [i for i, line in enumerate(body) if SUBHEAD.match(line)]
    blocks: list[tuple[str, int, int]] = []
    if heads:
        blocks.append(("(preamble)", 0, heads[0]))
        for n, i in enumerate(heads):
            end = heads[n + 1] if n + 1 < len(heads) else len(body)
            blocks.append((SUBHEAD.match(body[i]).group(1), i, end))
    else:
        blocks.append(("(whole part)", 0, len(body)))

    classes = {"prose": 0, "members": 0, "readouts": 0}
    per_block: list[dict] = []
    prev_readout = False
    for name, start, end in blocks:
        cost = {"prose": 0, "members": 0, "readouts": 0}
        lines = {"prose": 0, "members": 0, "readouts": 0}
        for i in range(start, end):
            line = body[i]
            if o < i <= c:
                kind = "members"
                prev_readout = False
            elif LIST_ITEM.match(line) or (prev_readout and CONTINUATION.match(line)):
                kind = "readouts"
                prev_readout = True
            else:
                kind = "prose"
                prev_readout = False
            cost[kind] += len(line.encode()) + 1
            lines[kind] += 1
        for k in classes:
            classes[k] += cost[k]
        per_block.append({"block": name, "bytes": sum(cost.values()),
                          "lines": end - start, "by_class": cost, "lines_by_class": lines})

    heading = len(part.encode()) + level + 2
    total = heading + sum(classes.values())
    return {"heading_bytes": heading, "classes": classes, "blocks": per_block,
            "total_bytes": total}


def _floor_partition(anat: dict, subj: dict) -> None:
    """ASSERT THE DENOMINATOR, IN THE CHECK. A class that matched nothing must be visible as a
    floor, never as a small share of a number nobody re-derived."""
    if anat["total_bytes"] != subj["bytes"]:
        raise Floor(f"the anatomy sums to {anat['total_bytes']} B but the gate measures the "
                    f"part at {subj['bytes']} B — the classes do not partition the part, so "
                    "every share below is computed against a denominator that is not the "
                    "subject")


# ---------------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------------
def measure(surface: str, fence: str) -> dict:
    rec = record(surface)
    subj = subject(rec)
    win = window(rec, subj)
    body = part_body(surface, subj["part"])
    opts = bullets(body, fence)
    anat = anatomy(body, subj["part"], fence)
    _floor_partition(anat, subj)
    gates = [b for b in opts if b["gate"]]
    sizes = sorted(b["bytes"] for b in gates)
    return {
        "subject": subj, "window": win, "anatomy": anat,
        "bullets": {
            "members": len(opts), "gates": len(gates),
            "gate_bytes_min": sizes[0], "gate_bytes_max": sizes[-1],
            "gate_bytes_median": sizes[len(sizes) // 2] if len(sizes) % 2
            else (sizes[len(sizes) // 2 - 1] + sizes[len(sizes) // 2]) // 2,
            "fit_now": sum(1 for b in gates if b["bytes"] <= subj["headroom_bytes"]),
            "fit_at_max": sum(1 for b in gates
                              if b["bytes"] <= win["resulting_headroom_at_max"]),
            "largest": sorted(opts, key=lambda b: -b["bytes"])[:5],
        },
    }


def report(m: dict) -> int:
    s, w, a, b = m["subject"], m["window"], m["anatomy"], m["bullets"]
    print(f"tool-matrix-part-budget: {s['path']} / {s['part']!r}")
    print("\nSUBJECT")
    print(f"  measured      {s['bytes']:>8,d} B   {s['lines']:>5,d} lines   "
          f"max line {s['max_line_bytes']} B")
    print(f"  ceiling       {s['ceiling_bytes']:>8,d} B   {s['ceiling_lines']:>5,d} lines "
          "(inclusive)")
    print(f"  headroom      {s['headroom_bytes']:>8,d} B   {s['headroom_lines']:>5,d} lines"
          f"   = {s['transactions_free']:.2f} transactions of a measured "
          f"{s['quantum_bytes']:,d} B quantum")
    if not s["quantum_equals_allowance"]:
        print(f"  NOTE: ceiling quantum {s['quantum_bytes']:,d} B and owned allowance "
              f"{s['allowance_bytes']:,d} B have drifted apart; the window uses the allowance, "
              "which is the constant the gate reads")

    print("\nWINDOW — what one commit may actually shed")
    print(f"  min reduction {w['min_reduction']:>8,d} B   {w['min_reason']}")
    print(f"  max reduction {w['max_reduction']:>8,d} B   {w['max_reason']}")
    if w["empty"]:
        print("  VERDICT       EMPTY — no single-commit reduction both clears the ceiling "
              "and stays inside the pin; the repair needs the re-pin question settled first")
    else:
        print(f"  width         {w['width']:>8,d} B   at the maximum the part would carry "
              f"{w['resulting_headroom_at_max']:,d} B "
              f"= {w['transactions_at_max']:.2f} transactions")

    print("\nBULLETS — the fenced enumeration this part is obliged to carry")
    print(f"  {b['members']} member(s), of which {b['gates']} end in `-gate`  "
          f"(min {b['gate_bytes_min']:,d} B, median {b['gate_bytes_median']:,d} B, "
          f"max {b['gate_bytes_max']:,d} B)")
    print(f"  gate bullets that fit in the headroom TODAY:            "
          f"{b['fit_now']} of {b['gates']}")
    print(f"  gate bullets that fit at the window's maximum:          "
          f"{b['fit_at_max']} of {b['gates']}")
    for m5 in b["largest"]:
        print(f"      {m5['bytes']:>6,d} B  {m5['flag']}")

    print("\nANATOMY — an exact partition of the part")
    print(f"  {'block':<34} {'bytes':>8} {'prose':>8} {'members':>8} {'readouts':>9}")
    for blk in a["blocks"]:
        c = blk["by_class"]
        print(f"  {blk['block'][:34]:<34} {blk['bytes']:>8,d} {c['prose']:>8,d} "
              f"{c['members']:>8,d} {c['readouts']:>9,d}")
    c = a["classes"]
    print(f"  {'TOTAL (+ heading ' + str(a['heading_bytes']) + ' B)':<34} "
          f"{a['total_bytes']:>8,d} {c['prose']:>8,d} {c['members']:>8,d} {c['readouts']:>9,d}")
    print("  partition floor: the three classes plus the heading equal the gate's own "
          f"{s['bytes']:,d} B measurement")
    print("\nNOT A GATE: exit 0 is instrument health, and an EMPTY window is a fact about the "
          "repository, not a broken reading.")
    return EXIT_OK


# ---------------------------------------------------------------------------------
# Self-test — rung R1 (`0047`): constructed fixtures, no file is edited
# ---------------------------------------------------------------------------------
def _floors(fn, *a, **k) -> bool:
    """True when `fn` aborts by name rather than returning a reading — the floor's own test."""
    try:
        fn(*a, **k)
    except SystemExit:
        return True
    except Exception:
        return False
    return False


def _fixture_record(worst: int = 1000, base: int = 1000, allowance: int = 100,
                    ceiling: int = 1200, part: str = "P", quantum: int | None = None) -> dict:
    return {
        "path": "<fixture>",
        "limits": {"kind": "partitioned",
                   "per_part": {"health_target": {"bytes": 10},
                                "ceiling": {"bytes": ceiling, "lines": 100},
                                "ceiling_basis": {"quantum_bytes": quantum or allowance},
                                "implied_density_bytes_per_line": 50.0},
                   "part_selector": {"kind": "sections", "file": "<fixture>",
                                     "heading_level": 2}},
        "transition_debt": {"baseline": {"worst_bytes": base, "worst_part": part},
                            "allowance_bytes": allowance,
                            "state_at_pin": "over-target",
                            "remediation_owner": "<fixture>"},
        "_live": {"parts": 1, "parts_over_target": 1, "worst_part": part,
                  "worst_lines": 20, "worst_bytes": worst, "worst_max_line_bytes": 40,
                  "quantum_bytes": quantum or allowance},
    }


def _with_fixture_state(rec: dict, fn, *a, **k):
    """Run `fn` with `per_part_state` answering from the fixture instead of the tree."""
    real = L.per_part_state
    try:
        L.per_part_state = lambda path, lim: dict(rec["_live"])
        return fn(*a, **k)
    finally:
        L.per_part_state = real


FIXTURE_BODY = [
    "",
    "Lead-in prose that heads nothing.",
    "",
    "### Options",
    "",
    "Prose introducing the list.<!--enum:fx-->",
    "- `--alpha` does a thing, and cross-references `--beta-gate` in its body.",
    "  A continuation line of the alpha member.",
    "- `--beta-gate` runs the beta gate.",
    "- `--zzz-gate` runs a gate this file has never heard of.<!--/enum:fx-->",
    "",
    "### Readouts",
    "",
    "A paragraph of gate prose.",
    "",
    "- `12` scenarios",
    "- `coverage_gaps = []`",
    "",
]


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # ---- WINDOW ------------------------------------------------------------------
    # Hand arithmetic on the fixture: base 1000, allowance 100 ⇒ the leg fires below 900,
    # so the largest landable cut from a live 1000 is exactly 100. Ceiling 1200 with a
    # 100 B quantum ⇒ one transaction free at 1100, so the minimum cut is 0.
    rec = _fixture_record()
    win = _with_fixture_state(rec, window, rec, _with_fixture_state(rec, subject, rec))
    row("W1 the window reproduces hand arithmetic on a constructed record",
        (win["max_reduction"], win["min_reduction"]) == (100, 0),
        f"max {win['max_reduction']} B (base 1000 − allowance 100), min "
        f"{win['min_reduction']} B (ceiling 1200 − quantum 100 already ≥ 1000)")

    tight = _fixture_record(worst=1180, base=1200)
    wt = _with_fixture_state(tight, window, tight, _with_fixture_state(tight, subject, tight))
    row("W2 a part inside its ceiling but short of a transaction reports a NON-zero minimum",
        wt["min_reduction"] == 80 and wt["max_reduction"] == 80 and not wt["empty"],
        f"min {wt['min_reduction']} B, max {wt['max_reduction']} B — the window is exactly "
        "one point wide, which is a reading and not a floor")

    # AN EMPTY WINDOW IS UNREACHABLE WHILE THE CEILING IS DEBT-SIZED, and the fixture says
    # why rather than leaving the row unbuildable. With `quantum == allowance` the two bounds
    # reduce to `base <= ceiling`, which `_derive_debt_ceiling` guarantees by construction. It
    # takes a record whose ceiling quantum has DRIFTED from its owned allowance — the exact
    # divergence `subject()` reports and does not assume away — to make the window empty.
    empty = _fixture_record(worst=1180, base=1200, allowance=100, ceiling=1200, quantum=300)
    we = _with_fixture_state(empty, window, empty, _with_fixture_state(empty, subject, empty))
    row("W3 an EMPTY window is REPORTED, not floored — it is a fact about the repository",
        we["empty"] and we["min_reduction"] > we["max_reduction"],
        f"min {we['min_reduction']} B > max {we['max_reduction']} B, reachable only where the "
        "ceiling quantum and the owned allowance have drifted apart")

    # DELETE THE SUBJECT: a leg that never fires must trip the floor, not report a huge window.
    real_row = L._debt_row
    try:
        L._debt_row = lambda *a, **k: {}
        row("W4 delete the subject — a stale-headroom leg that never fires FLOORS",
            _with_fixture_state(rec, _floors, window, rec,
                                _with_fixture_state(rec, subject, rec)),
            "an unbounded window is an instrument failure, never a finding")
    finally:
        L._debt_row = real_row
    # ... and the near miss: a leg that fires only at the very bottom is still a real bound,
    # so the floor must discriminate *never fires* from *fires once*, not merely *fires rarely*.
    wide = _fixture_record(worst=1000, base=1000, allowance=999, ceiling=2000)
    ww = _with_fixture_state(wide, window, wide, _with_fixture_state(wide, subject, wide))
    row("W5 the silent half — a leg that fires only at the extreme still reports a bound",
        ww["max_reduction"] == 999 and not ww["empty"],
        f"max {ww['max_reduction']} B on an allowance one byte short of the whole part")

    # ---- SUBJECT -----------------------------------------------------------------
    moved = _fixture_record(part="P")
    moved["_live"]["worst_part"] = "SomeOtherPart"
    row("S1 a baseline pinned on a DIFFERENT part than the live worst one FLOORS",
        _with_fixture_state(moved, _floors, subject, moved),
        "the window would otherwise compare two different subjects")
    row("S2 the silent half — the same record with the names agreeing does NOT floor",
        not _with_fixture_state(rec, _floors, subject, rec),
        "the floor discriminates identity, not merely presence")

    noceil = _fixture_record()
    noceil["limits"]["per_part"]["ceiling"] = {}
    row("S3 a record with no per-part byte ceiling FLOORS",
        _with_fixture_state(noceil, _floors, subject, noceil),
        "there is nothing to measure headroom against")

    # ---- BULLETS -----------------------------------------------------------------
    bs = bullets(FIXTURE_BODY, "enum:fx")
    row("B1 a member is counted by its HEAD, not by a mention",
        len(bs) == 3 and [x["flag"] for x in bs] == ["--alpha", "--beta-gate", "--zzz-gate"],
        "the alpha member's body cross-references `--beta-gate` and yields no second member")
    row("B2 the `-gate` subset is DERIVED from the flag name, not a list held here",
        [x["flag"] for x in bs if x["gate"]] == ["--beta-gate", "--zzz-gate"],
        "a gate name this file has never seen is classified correctly")
    row("B3 a member's cost includes its continuation lines",
        bs[0]["bytes"] > len(FIXTURE_BODY[6].encode()),
        f"--alpha measures {bs[0]['bytes']} B across two lines")
    row("B4 a fence with no closing marker FLOORS",
        _floors(bullets, [ln for ln in FIXTURE_BODY if "/enum:fx" not in ln], "enum:fx"),
        "ENUMERATION-PARITY treats a missing fence as a hard failure; so does this")
    row("B5 a fence region with no member heads FLOORS",
        _floors(bullets, ["x<!--enum:fx-->", "just prose", "more<!--/enum:fx-->"], "enum:fx"),
        "a zero member count would otherwise be a comfortable zero")
    row("B6 a fence region whose members include NO gate FLOORS",
        _floors(bullets, ["x<!--enum:fx-->", "- `--alpha` a thing", "y<!--/enum:fx-->"], "enum:fx"),
        "the gate subset is the population an eleventh gate joins")

    # ---- ANATOMY -----------------------------------------------------------------
    anat = anatomy(FIXTURE_BODY, "P", "enum:fx")
    exact = len("P".encode()) + 2 + 2 + sum(len(ln.encode()) + 1 for ln in FIXTURE_BODY)
    row("A1 the classes partition the fixture EXACTLY",
        anat["total_bytes"] == exact,
        f"{anat['total_bytes']} B == heading + every body line, computed independently")
    row("A2 every class is NON-empty on a fixture built to have all three",
        all(v > 0 for v in anat["classes"].values()),
        ", ".join(f"{k}={v}" for k, v in anat["classes"].items()))
    row("A3 the blocks come from the part's own `###` structure",
        [b["block"] for b in anat["blocks"]] == ["(preamble)", "Options", "Readouts"],
        "no subsection name is written into this file")
    short = dict(anat)
    short["total_bytes"] = exact - 1
    row("A4 the partition floor FIRES when the classes do not sum to the measurement",
        _floors(_floor_partition, short, {"bytes": exact}),
        "a share computed against the wrong denominator cannot be printed silently")
    row("A5 the silent half — the unmutated partition does NOT floor",
        not _floors(_floor_partition, anat, {"bytes": exact}),
        "the floor reads the sum, not the shape")

    # ---- LIVE --------------------------------------------------------------------
    row("L1 the live subject reads through the registry and the gate's own measurement",
        not _floors(measure, DEFAULT_SURFACE, DEFAULT_FENCE),
        f"{DEFAULT_SURFACE} / {DEFAULT_FENCE}")
    row("L2 an unknown surface FLOORS rather than defaulting",
        _floors(record, "NoSuchFile.md"),
        "the subject is a flag, and a flag pointing nowhere is not a zero")

    width = max(len(r) for r, _, _ in rows)
    failed = sum(0 if ok else 1 for _, ok, _ in rows)
    for rid, ok, desc in rows:
        print(f"{'PASS' if ok else 'FAIL'}  {rid:<{width}}  {desc}")
    print(f"\n{len(rows)} row(s), {failed} failed")
    return EXIT_OK if not failed else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--surface", default=DEFAULT_SURFACE,
                    help="the governed live document (default: %(default)s)")
    ap.add_argument("--fence", default=DEFAULT_FENCE,
                    help="the ENUMERATION-PARITY fence id inside the part "
                         "(default: %(default)s)")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true", dest="self_test")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    m = measure(args.surface, args.fence)
    if args.json:
        print(json.dumps(m, indent=2, sort_keys=True))
        return EXIT_OK
    return report(m)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SystemExit:
        raise
    except Exception as exc:  # a broken probe must never read as a finding
        print(f"tool-matrix-part-budget: BROKEN: {type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(EXIT_FLOOR)
