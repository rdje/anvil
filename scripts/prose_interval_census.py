#!/usr/bin/env python3
"""INTERVAL CLAIMS PUBLISHED IN LAYER-C PROSE, and whether each names an endpoint a command can resolve.

`CLAIM-PROSE-UNMEASURED.1`. `CLAIM_VERIFICATION.md` is adopted (`0071`), and
[`0073`](../docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md)'s
own additive correction records the gap this census measures: *"legs 1 and 2 of the standard
are about numbers a command produces. This number was **prose that looked like a
measurement** — a duration, in a narrative clause, of exactly the kind no census sweeps.
That population is unmeasured here."* `claim_leg_census.py` reads the `Verification:` field
of every node in `docs/tasks/` and structurally cannot see a figure asserted mid-sentence in
a decision record. This instrument reads that other surface.

THE SCOPE RULING COMES FIRST, BECAUSE *"A NUMBER IN PROSE"* IS UNBOUNDED.

  IN SCOPE   a DURATION — `<quantity> <time-unit>` — in the tracked body prose of
             `docs/decisions/*.md` (layer C). Quantity is a numeral or a number-word;
             unit is second/minute/hour/day/week/month/year, singular or plural,
             separated by a space or a hyphen.

  EXCLUDED, each for a stated reason rather than by oversight:

    · every OTHER number in prose — counts, percentages, byte sizes, ratios, ordinals.
      That class is unbounded and has no discriminator; this one has exactly one, which
      is why it is the class worth measuring first.
    · `docs/tasks/` — layer B, and the surface `claim_leg_census.py` already owns. Widening
      that census into this population was considered and REFUSED at the tree's Open
      Question: a `Verification:` field is *expected* to name a producer, so a field that
      does not is a finding; decision prose is argument, where most sentences carry no
      number at all, so the same predicate over it would measure a different thing under
      one name. `feedback_full_factorization` forbids two mechanisms for ONE job — not one
      mechanism per job — so two surfaces with two contracts get two instruments.
    · FENCED code — an example is not a published claim; the same fence-awareness
      `check_markdown_tables.sh` and `check_book_link_targets.sh` already carry.
    · the INDEFINITE ARTICLE form — *"a day later"*, *"an hour"*. It is idiom far more
      often than measurement, and admitting it would put the cry-wolf rate below this
      instrument's own resolution. Deliberate, and it is what keeps the population
      tractable.
    · ISO DATES. `2026-06-24` is a timestamp, not an interval. Dates are read only on the
      other side of the predicate, as ENDPOINTS.

THE PREDICATE, AND ITS SCOPE IS A MEASUREMENT RATHER THAN A CHOICE. An interval claim is
`sourced` when the text around it names at least one endpoint a command can resolve — a
commit hash, an ISO date, a work-unit id, a decision-record reference, or a git invocation
— and `unsourced` when it names none. One endpoint suffices: a layer-C record carries its
own `date:` in front matter, so a single named endpoint plus the record's date is two.

  `--scope paragraph` (DEFAULT)  the enclosing block: blank-line delimited, and a list
                                 item, heading or table row starts its own.
  `--scope sentence`             the enclosing sentence alone — the phrasing the owning
                                 leaf proposed, kept as a SWEPT PARAMETER because it is
                                 the row that proves the choice was measured. Under it
                                 `0057`'s *"Seven weeks"* FIRES: its endpoint
                                 (`2026-06-24`) sits in the preceding sentence of the same
                                 paragraph. A gate on sentence scope would cry wolf on a
                                 correct claim on day one.

  List-item segmentation is equally load-bearing and equally measured: `0073`'s Consequences
  bullets carry no blank line between them, so a naive blank-line splitter merges four
  bullets into one block, inherits `UNGATED-PRACTICE-AUDIT.11` from a *different* bullet,
  and reports the seeded defect as `sourced`. The scope must be tight enough to miss that
  and loose enough to keep `0057`'s date. Both bounds are `--self-test` rows.

FLOORS, and one of them exists because `.0` did not have it. `.0` asserted its known member
had hits before counting — which catches a DEAD extractor (its first run reported `0`
because `git grep -E` is POSIX ERE where `\b` is not a word boundary) and cannot catch a
MISCALIBRATED one. `.0`'s repaired pattern was unanchored and case-sensitive, so it read
`writ`**`ten days`** in `0072` as an interval and MISSED sentence-initial `Seven weeks` in
`0057` — one false positive cancelling one false negative, both patterns reporting **17**,
and the missed member is the very one `.0`'s reasoning rests on. A count floor cannot see
that. A MEMBERSHIP floor can, and this census carries one: each declared exemplar must
contribute at least one hit, and the exemplars are swept parameters so the floor is proved
live rather than inert.

NOT A GATE. The exit code is instrument health (`0` reported, `2` a floor). Whether this
population should be gated is `CLAIM-PROSE-UNMEASURED.1`'s ruling, and the ruling needs
this number first.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The layer-C surface. DERIVED from `git ls-files`, never listed, so a record added
# tomorrow is in the population the day it lands (`0033`).
RECORD_GLOB = "docs/decisions/0*.md"

# A DURATION. Number-words are spelled out to twelve — past that English uses numerals —
# and the numeral form admits thousands separators so `1,000 days` is one hit and not the
# `000 days` a bare `[0-9]+` would take. `\b` on BOTH ends and `(?i)`: the two halves of
# the correction this census ships with.
INTERVAL_RE = re.compile(
    r"(?i)\b(one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve"
    r"|[0-9][0-9,]*(?:\.[0-9]+)?)[ -](second|minute|hour|day|week|month|year)s?\b")

# THE ENDPOINT VOCABULARY IS AUTHORITATIVE, NOT A SHADOW (`0033` test 1): no set in this
# repository enumerates *"what a command can resolve to a point in time"*, so there is
# nothing this list can silently fall out of date against. Every entry is a token a reader
# can hand to git as-is.
#
# A PRODUCER PATH IS DELIBERATELY ABSENT. `scripts/foo.py` earns leg 1 — *can the number be
# re-derived?* — and says nothing about *when*. Admitting it would score this population on
# the neighbouring question, which is `0071` §(d)'s *a number taken from a surface other
# than the one being reported*, avoided in advance rather than corrected afterwards.
ENDPOINTS: tuple[tuple[str, re.Pattern[str]], ...] = (
    # `2026-06-24` — a point git can bracket with --since/--until.
    ("iso-date", re.compile(r"\b20[0-9]{2}-[0-9]{2}-[0-9]{2}\b")),
    # `c15bc00` — a commit-shaped token inside backticks. Backticks are required: a bare
    # 7-hex run is ordinary prose in a repository that writes about digests.
    ("commit", re.compile(r"`[0-9a-f]{7,40}`")),
    # `CI-GATE-HEALTH.7`, `-2.31` — resolvable with `git log --grep`. The dotted tail must
    # start with a DIGIT, which is what keeps `CLAIM_VERIFICATION.md` and `MEMORY.md` out.
    ("work-unit", re.compile(r"\b[A-Z][A-Z0-9-]{2,}(?:\.[0-9][0-9A-Za-z]*)+\b"
                             r"|`-[0-9]+(?:\.[0-9][0-9A-Za-z]*)+`")),
    # `0057`, or the record filename. A decision record carries its own dated front matter.
    ("record", re.compile(r"`0[0-9]{3}`|\b0[0-9]{3}-[a-z][a-z0-9-]*\.md\b")),
    # An invocation that resolves a point or a range itself.
    ("git-command", re.compile(r"\bgit (?:log|show|rev-parse|rev-list|blame|describe)\b")),
)

BLANK = re.compile(r"^\s*$")
LIST_ITEM = re.compile(r"^\s*(?:[-*+]|[0-9]+[.)])\s")
HEADING = re.compile(r"^\s{0,3}#{1,6}\s")
TABLE_ROW = re.compile(r"^\s{0,3}\|")
FENCE = re.compile(r"^\s*(?:```|~~~)")
# A sentence terminator, then any closing MARKDOWN before the space. Without the second
# half a bolded sentence — `… since \`2026-06-24\`.**` — never splits, because the `.` is
# followed by `**` and not by whitespace; the whole paragraph then reads as one sentence
# and the tighter scope silently becomes the looser one. Caught by row `S9`.
SENTENCE_SPLIT = re.compile(r"(?<=[.!?:])[*_`\"')\]]*\s+")

# The membership floor's default members. Both are LANDED layer-C records that `0038` and
# `0031` forbid rewriting, so — exactly as `EVIDENCE-CITATIONS` §1 and
# `TABLE-RENDER-FIDELITY` pin their historical sets — they cannot move under the pin. They
# are a swept parameter so `--self-test` can prove the floor live rather than inert.
FLOOR_MEMBERS = ("docs/decisions/0057-the-un-bypassable-layer-is-unobserved-by-construction.md",
                 "docs/decisions/0073-a-promoted-producer-falsified-the-claim-it-was-promoted-to-preserve.md")


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def record_files() -> list[str]:
    """Every tracked layer-C record. Derived, never listed."""
    return sorted(p for p in sh("git", "ls-files", RECORD_GLOB).splitlines() if p)


def blocks(text: str) -> list[dict]:
    """Prose blocks, fenced code removed.

    A block ends at a blank line and a new one begins at a list item, heading or table row.
    The list-item rule is the load-bearing half: without it `0073`'s four unseparated
    Consequences bullets are one block and the seeded defect inherits an endpoint from a
    neighbour.
    """
    out: list[dict] = []
    cur: list[str] = []
    start = 1
    in_fence = False

    def flush() -> None:
        nonlocal cur
        if any(line.strip() for line in cur):
            out.append({"line": start, "text": "\n".join(cur)})
        cur = []

    for i, line in enumerate(text.split("\n"), start=1):
        if FENCE.match(line):
            flush()
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        if BLANK.match(line):
            flush()
            continue
        if cur and (LIST_ITEM.match(line) or HEADING.match(line) or TABLE_ROW.match(line)):
            flush()
        if not cur:
            start = i
        cur.append(line)
    flush()
    return out


def endpoints(text: str) -> list[str]:
    """Which endpoint kinds this text names. Empty ⇒ nothing a command can resolve."""
    return [name for name, rx in ENDPOINTS if rx.search(text)]


def sentence_of(block_text: str, offset: int) -> str:
    """The sentence containing `offset` within the block — the swept tighter scope."""
    flat = block_text.replace("\n", " ")
    bounds = [0] + [m.end() for m in SENTENCE_SPLIT.finditer(flat)] + [len(flat)]
    for start, end in zip(bounds, bounds[1:]):
        if start <= offset < end:
            return flat[start:end]
    return flat


def hits_in(path: str, text: str, scope: str) -> list[dict]:
    """Every interval claim in one record, with its verdict under `scope`."""
    found: list[dict] = []
    for blk in blocks(text):
        flat = blk["text"].replace("\n", " ")
        for m in INTERVAL_RE.finditer(flat):
            window = flat if scope == "paragraph" else sentence_of(blk["text"], m.start())
            kinds = endpoints(window)
            found.append({
                "path": path,
                "line": blk["line"],
                "phrase": m.group(0),
                "verdict": "sourced" if kinds else "unsourced",
                "endpoints": kinds,
            })
    return found


def census(paths: list[str], scope: str = "paragraph",
           floor_members: tuple[str, ...] = FLOOR_MEMBERS,
           texts: dict[str, str] | None = None) -> dict:
    """The population and its two buckets, with every floor named."""
    if scope not in ("paragraph", "sentence"):
        raise Floor(f"unknown scope `{scope}`")
    if not paths:
        raise Floor("no layer-C record files — the member derivation is broken, not the "
                    "repository")

    read = (lambda p: texts[p]) if texts is not None else (
        lambda p: open(os.path.join(ROOT, p), encoding="utf-8").read())

    total_blocks = 0
    rows: list[dict] = []
    for path in paths:
        text = read(path)
        total_blocks += len(blocks(text))
        rows.extend(hits_in(path, text, scope))

    if not total_blocks:
        raise Floor(f"{len(paths)} record(s) and ZERO prose blocks — the block segmenter "
                    "is broken, so every verdict below would be vacuous")
    if not rows:
        raise Floor(f"{len(paths)} record(s), {total_blocks} block(s) and ZERO interval "
                    "claims — the interval extractor matched nothing, which reads exactly "
                    "like a clean repository (`TOOLBOX.md` §7)")

    # THE MEMBERSHIP FLOOR — the one `.0` lacked. A count floor passes a predicate whose
    # membership is wrong; this one does not.
    for member in floor_members:
        if not any(r["path"] == member for r in rows):
            raise Floor(f"declared floor member contributes NO hit: {member} — the "
                        "extractor's membership is wrong even if its count looks right")

    buckets = {"sourced": 0, "unsourced": 0}
    for r in rows:
        buckets[r["verdict"]] += 1
    return {
        "scope": scope,
        "records": len(paths),
        "records_with_hits": len({r["path"] for r in rows}),
        "blocks": total_blocks,
        "hits": len(rows),
        "sourced": buckets["sourced"],
        "unsourced": buckets["unsourced"],
        "rows": rows,
    }


def report(res: dict) -> None:
    n = res["hits"]
    print(f"prose-intervals: {res['records']} layer-C record(s), {res['blocks']} prose "
          f"block(s) ⇒ {n} interval claim(s) across {res['records_with_hits']} record(s); "
          f"scope `{res['scope']}`")
    print()
    print("== THE DISCRIMINATOR == does the enclosing scope name an endpoint a command can "
          "resolve?")
    for name, note in (("sourced", "names a commit / date / work-unit / record / git call"),
                       ("unsourced", "names NONE — no reader can resolve either endpoint")):
        print(f"  {name:<10} {res[name]:>3} / {n}  ({100.0 * res[name] / n:5.1f} %)   {note}")
    print()

    if not res["sourced"] or not res["unsourced"]:
        print("VACUOUS: every hit landed in ONE bucket, so this run discriminates nothing. "
              "Report it as vacuous, never as clean (`part_change_gate.py --replay`'s rule).")
        print()

    print("== EVERY CLAIM ==")
    for r in sorted(res["rows"], key=lambda r: (r["path"], r["line"])):
        mark = "FIRES " if r["verdict"] == "unsourced" else "silent"
        why = ",".join(r["endpoints"]) if r["endpoints"] else "-"
        print(f"  {mark}  {os.path.basename(r['path'])[:44]:<44} :{r['line']:<4} "
              f"{r['phrase']:<14} {why}")
    print()
    print("NOT A GATE: the exit code is instrument health. Whether this population earns a "
          "check is `CLAIM-PROSE-UNMEASURED.1`'s ruling.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed text and in-process rebinding, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    live_paths = record_files()

    # S0 — THE REAL REPOSITORY FIRST (`TOOLBOX.md` §7's saturated-instrument trap): if the
    # live run already trips a floor, no row below discriminates anything.
    try:
        live = census(live_paths)
        row("S0", live["hits"] > 0, "the live repository clears every floor")
    except Floor as exc:
        live = None
        row("S0", False, f"the live repository trips a floor: {exc}")

    def one(text: str, scope: str = "paragraph") -> list[dict]:
        return hits_in("t.md", text, scope)

    # S1 — THE WORD-BOUNDARY HALF of the correction, replayed. `.0`'s unanchored pattern
    # read `writ`+`ten days` in `0072` as an interval. It is not one.
    row("S1", not one("a correction written days after the fact"),
        "`written days` is NOT an interval (the `\\b` half of the correction)")

    # S1b — and the repair is proved LOAD-BEARING rather than asserted, by rebinding the
    # pattern to `.0`'s own value in-process. No file is touched, so exit 9 cannot occur.
    real_rx = INTERVAL_RE
    try:
        globals()["INTERVAL_RE"] = re.compile(
            r"(one|two|three|four|five|six|seven|eight|nine|ten|[0-9]+)"
            r"[ -](hour|day|week|month|year)s?")
        row("S1b", bool(one("a correction written days after the fact")),
            "rebound to `.0`'s pattern the same text DOES match — the repair is live")
        # S1c — the CASE half, in the same rebinding. `.0`'s pattern misses a
        # sentence-initial `Seven weeks`, which is the member its own argument rests on.
        row("S1c", not one("Seven weeks, with three unrelated defects behind it."),
            "`.0`'s pattern MISSES `Seven weeks` — the false negative that cancelled S1b")
    finally:
        globals()["INTERVAL_RE"] = real_rx
    row("S1d", len(one("Seven weeks, with three unrelated defects behind it.")) == 1,
        "repaired, `Seven weeks` IS an interval (the `(?i)` half)")

    # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): prose with no duration in it
    # must yield nothing. A predicate that still reports here is matching sentences.
    row("S2", not one("The layer had not been green since `2026-06-24`, and nobody read it."),
        "subject deleted (a date, no duration) ⇒ no hit")

    # S3 — THE DISCRIMINATOR FIRES on an unsourced interval: `0073`'s seeded defect, shape
    # for shape.
    s3 = one("A claim nobody can re-run is unfalsifiable, and this one was wrong for the "
             "eight days nobody could check it.")
    row("S3", len(s3) == 1 and s3[0]["verdict"] == "unsourced",
        "an interval naming no endpoint ⇒ FIRES")

    # S4 — and stays SILENT on the same interval once an endpoint is named. Same sentence,
    # one token added: a leg returning a constant passes S3 or S4, never both.
    s4 = one("Wrong for the eight days since `2026-06-24` nobody could check it.")
    row("S4", len(s4) == 1 and s4[0]["verdict"] == "sourced" and "iso-date" in s4[0]["endpoints"],
        "the SAME interval + an ISO date ⇒ silent")

    # S5..S7 — every other endpoint kind is a real second path, swept one at a time.
    for rid, text, kind in (
        ("S5", "Wrong for the eight days after `c15bc00` landed.", "commit"),
        ("S6", "Wrong for the eight days `CI-GATE-HEALTH.7` was open.", "work-unit"),
        ("S7", "Wrong for the eight days, re-derive with git log --format=%ad.", "git-command"),
    ):
        h = one(text)
        row(rid, len(h) == 1 and h[0]["verdict"] == "sourced" and kind in h[0]["endpoints"],
            f"endpoint kind `{kind}` ⇒ silent")

    # S8 — a work-unit id must be an ID and not any dotted capitalised token. Without the
    # digit rule `CLAIM_VERIFICATION.md` and `MEMORY.md` would each read as an endpoint and
    # silence half the population for free.
    s8 = one("Wrong for the eight days `CLAIM_VERIFICATION.md` went unread.")
    row("S8", len(s8) == 1 and s8[0]["verdict"] == "unsourced",
        "a document name is NOT a work-unit id ⇒ still fires")

    # S9 — SCOPE IS LOAD-BEARING, direction 1: the owning leaf proposed SENTENCE scope, and
    # under it `0057`'s correct claim fires, because its endpoint is one sentence back.
    para = ("**The un-bypassable layer had not been green since at least `2026-06-24`.** "
            "Seven weeks, with three unrelated defects accumulated behind it.")
    row("S9", one(para, "paragraph")[0]["verdict"] == "sourced"
        and one(para, "sentence")[0]["verdict"] == "unsourced",
        "paragraph scope silent / sentence scope FIRES on the same correct claim")

    # S10 — SCOPE IS LOAD-BEARING, direction 2: list items must NOT merge. `0073`'s
    # Consequences bullets carry no blank line between them, and the neighbour names a
    # work-unit id, so a blank-line-only splitter reports the seeded defect as `sourced`.
    bullets = ("- A claim nobody can re-run is unfalsifiable, and this one was wrong for "
               "the eight days nobody could check it.\n"
               "- `UNGATED-PRACTICE-AUDIT.11` is unblocked and unchanged.")
    row("S10", [h["verdict"] for h in one(bullets)] == ["unsourced"],
        "adjacent list items are separate blocks ⇒ no endpoint is inherited")
    real_li = LIST_ITEM
    try:
        globals()["LIST_ITEM"] = re.compile(r"^(?!)")          # matches nothing
        row("S10b", [h["verdict"] for h in one(bullets)] == ["sourced"],
            "with list splitting neutered the SAME text reads `sourced` — the rule is live")
    finally:
        globals()["LIST_ITEM"] = real_li

    # S11 — FENCE AWARENESS, both ways: an example is not a published claim.
    fenced = "```\nwrong for the eight days nobody could check it\n```"
    row("S11", not one(fenced) and len(one(fenced.replace("```\n", "", 1)
                                           .replace("\n```", "", 1))) == 1,
        "a duration inside a fence is an example ⇒ excluded; unfenced ⇒ counted")

    # S12 — THE LIVE EXEMPLARS, against the real files, in both directions. This is the
    # acceptance's own demonstration and it is run rather than described.
    if live is not None:
        f57 = [r for r in live["rows"] if "0057-" in r["path"]]
        f73 = [r for r in live["rows"] if "0073-" in r["path"] and r["line"] < 110]
        row("S12", bool(f57) and all(r["verdict"] == "sourced" for r in f57),
            f"LIVE `0057` — every interval `sourced` ({len(f57)} hit(s))")
        row("S12b", bool(f73) and any(r["verdict"] == "unsourced" for r in f73),
            "LIVE `0073` — the seeded pre-correction claim FIRES")
    else:
        row("S12", False, "live census unavailable")
        row("S12b", False, "live census unavailable")

    # F1..F5 — every floor, each by name, at exit 2 rather than a verdict.
    TXT = {"a.md": "Wrong for the eight days nobody could check it."}
    for rid, args, kwargs, why in (
        ("F1", ([],), {}, "zero record files"),
        ("F2", (["a.md"],), {"texts": {"a.md": "no durations here at all"},
                             "floor_members": ()}, "zero interval claims"),
        ("F3", (["a.md"],), {"texts": {"a.md": ""}, "floor_members": ()},
         "zero prose blocks"),
        ("F4", (["a.md"],), {"texts": TXT, "floor_members": ("docs/decisions/0057-x.md",)},
         "a declared floor member contributes no hit"),
        ("F5", (["a.md"],), {"texts": TXT, "floor_members": (), "scope": "nonsense"},
         "an unknown scope"),
    ):
        try:
            census(*args, **kwargs)
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")

    # F4b — and the membership floor is PROVED LIVE rather than inert: the same input with
    # a member that IS present must pass. A floor that fires on everything is not a floor.
    try:
        census(["a.md"], texts=TXT, floor_members=("a.md",))
        row("F4b", True, "a floor member that IS present ⇒ no floor (the pin is live)")
    except Floor as exc:
        row("F4b", False, f"present floor member still fired: {exc}")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<5} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"prose-intervals --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--scope", choices=("paragraph", "sentence"), default="paragraph",
                    help="the discriminator's window (default: paragraph)")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census(record_files(), scope=args.scope)
    except Floor as exc:
        print(f"prose-intervals: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
