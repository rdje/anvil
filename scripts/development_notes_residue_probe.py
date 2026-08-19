#!/usr/bin/env python3
"""What is `DEVELOPMENT_NOTES.md` MADE OF, and how much of it could `docs/decisions/` already tell you?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4a`. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.9`
asks one question in a stated order: *"Measure the overlap with docs/decisions/ first: this
file and layer C hold the same KIND of content, and the doctrine requires a duplicate PROVED
before removal, never assumed. Then choose partitioning, routing new rationale to layer C, or
freezing."* This instrument performs the first act. The ruling is `-3.4a`'s and the removal is
`-3.4b`'s — **two acts, in that order**, which is rule 5's own shape.

THE ENGINE IS ALREADY FACTORED AND THIS IS ITS THIRD CONSUMER, not a third copy.
`changes_recoverability_probe.words` and `last_updated_field_recoverability_probe.anatomy` are
the shared primitives; `roadmap_section_residue_probe.py` and `readme_section_residue_probe.py`
are the other two consumers. Each supplies only its own subject's splitter and classifier,
because those are what differ — which is `feedback_full_factorization` satisfied by scope.

THREE LEGS, NEVER SUMMED
------------------------
**COMPOSITION** — every `^## ` section with its three axes and a class DERIVED from its own
heading rather than from a list here: `dated_heading` when the heading opens with an ISO date,
`dated_in_title` when a date appears later in it, `topical_accumulator` otherwise. The third
class is the finding rather than a leftover — an *entry* has a deterministic boundary, its own
date, and an *accumulator* has none, which is exactly why this surface's `current_window` and
`seal_boundary` requirements have no answer. **Partition-floored**: preamble plus the three
classes must reproduce the file byte for byte, so a section the splitter drops cannot hide
inside a comfortable percentage.

**RESIDUE** — per class, the distinct words surviving each of five widening corpora, ordered by
where the contract says the content belongs rather than by convenience: nothing (the floored
endpoint — it must cover *nothing*), `docs/decisions/` alone (the corpus `.9` names), plus
`docs/tasks/`, plus `book/src/`, then every tracked file. Each reported with an **anatomy**,
because `.8a` read 37.1 % and concluded *seal* while `.8a2` bucketed the same residue and
reversed it: a percentage answers *how much*, only an anatomy answers *what would be lost*, and
only the second licenses an operation.

**CITATION** — how many sections in each class name a `docs/decisions/` record, a task-leaf id,
or neither. This is the leg a word residue is **structurally blind to**: whether a section is
already *joined* to layer C is a property of a reference, not of vocabulary, and `.9`'s whole
question is about that join. A section that cites a record is where the duplicate case is
sharpest; one that cites nothing is where a residue percentage is least trustworthy.

WHAT A LOW RESIDUE DOES NOT LICENSE
-----------------------------------
`-2.27` read **0.0 % residue** over `docs/TASK_TREE.md`'s index rows and the table still carried
unique content — the ORDER, a property of the sequence and of no word. This subject's
equivalents are the **chronology** (an ordered ledger's sequence is not in any word) and the
**rejected alternative**, whose value is precisely that it was NOT taken and which therefore has
no successor record to be recovered from. **This instrument sizes a candidate; it does not rule
on one.**

NOT A GATE. The exit code is instrument health: a class that is 100 % duplicate prints at **0**,
and a tripped floor is **2**. Deterministic, read-only, path-agnostic (§4).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from changes_recoverability_probe import words  # noqa: E402
from last_updated_field_recoverability_probe import anatomy  # noqa: E402

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"],
                      capture_output=True, text=True, check=True).stdout.strip()
SUBJECT = "DEVELOPMENT_NOTES.md"
EXIT_OK, EXIT_FLOOR = 0, 2

SECTION_RE = re.compile(r"^## ", re.M)
# THE FLOOR'S OWN READER, DELIBERATELY A SECOND PATTERN AND NEVER THE SPLITTER'S.
# This is not the shadow `0033` repairs by deletion — it is the opposite. A partition floor
# whose authority is the same regex the splitter used is VACUOUS by construction: the slices
# run from the first match to the end of the text, so `preamble + "".join(bodies)` reproduces
# the input for ANY pattern, including one that matches nothing. `S1` found exactly that in
# this instrument's first draft, which is the self-test earning its place on the day it landed.
HEADING_FLOOR_RE = re.compile(r"^## ", re.M)
HEAD_DATE_RE = re.compile(r"^## (\d{4}-\d{2}-\d{2})")
TITLE_DATE_RE = re.compile(r"\((\d{4}-\d{2}-\d{2})")
# A CITATION IS RESOLVED, NEVER PATTERN-GUESSED. The first draft accepted any backticked
# four-digit token and over-counted by one section, whose `1000` is a node budget and not a
# record — 0.5 %, small enough to publish and wrong enough not to. So a bare `NNNN` counts only
# when it RESOLVES against the ids `docs/decisions/` actually holds, which is a derived universe
# rather than a regex's opinion (`0033`'s preference for the source over a copy of it).
DECISION_PATH_RE = re.compile(r"\b(?:docs/decisions/)?(\d{4})-[a-z0-9-]+\.md\b")
DECISION_TICK_RE = re.compile(r"`(\d{4})`")
LEAF_RE = re.compile(r"\b[A-Z][A-Z0-9-]{2,}(?:\.[0-9A-Za-z]+)+\b")

CLASSES = ("dated_heading", "dated_in_title", "topical_accumulator")


class Floor(Exception):
    """The instrument is broken, not the repository."""


def tracked() -> list[str]:
    out = subprocess.run(["git", "-C", ROOT, "ls-files"],
                         capture_output=True, text=True, check=True).stdout.split()
    if not out:
        raise Floor("git ls-files returned nothing — not a repository checkout?")
    return out


def read(rel: str) -> str:
    with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
        return fh.read()


def split_sections(text: str) -> tuple[str, list[tuple[str, str]]]:
    """`(preamble, [(heading, body)])`, FLOORING if the pieces do not rebuild the input."""
    starts = [m.start() for m in SECTION_RE.finditer(text)]
    if not starts:
        raise Floor(f"{SUBJECT} yielded 0 sections — the splitter is broken")
    preamble = text[:starts[0]]
    bounds = starts + [len(text)]
    parts = []
    for i, st in enumerate(starts):
        seg = text[st:bounds[i + 1]]
        parts.append((seg.split("\n", 1)[0], seg))
    if preamble + "".join(b for _, b in parts) != text:
        raise Floor("the section split is LOSSY — it does not rebuild the subject byte for byte")
    seen = len(HEADING_FLOOR_RE.findall(text))
    if len(parts) != seen:
        raise Floor(f"the section split is LOSSY — {len(parts)} section(s) taken from a text "
                    f"carrying {seen} `## ` heading(s); a dropped section hides in the preamble")
    return preamble, parts


def classify(heading: str) -> str:
    if HEAD_DATE_RE.match(heading):
        return "dated_heading"
    if TITLE_DATE_RE.search(heading):
        return "dated_in_title"
    return "topical_accumulator"


def measure(body: str) -> dict:
    return {"bytes": len(body.encode()), "lines": body.count("\n") + 1}


def corpus_words(paths: list[str]) -> set[str]:
    acc: set[str] = set()
    for p in paths:
        try:
            with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
                acc |= words(fh.read())
        except (UnicodeDecodeError, OSError):
            continue
    return acc


def build_corpora(all_tracked: list[str]) -> list[tuple[str, list[str]]]:
    """The five corpora, WIDENING, in the order the contract implies. Subject excluded."""
    others = [p for p in all_tracked if p != SUBJECT]
    dec = [p for p in others if p.startswith("docs/decisions/")]
    tasks = [p for p in others if p.startswith("docs/tasks/")]
    book = [p for p in others if p.startswith("book/src/")]
    if not dec:
        raise Floor("0 files under docs/decisions/ — the corpus `.9` names is empty")
    return [
        ("nothing", []),
        ("docs/decisions/", dec),
        ("+docs/tasks/", dec + tasks),
        ("+book/src/", dec + tasks + book),
        ("every tracked file", others),
    ]


def decision_ids() -> set[str]:
    """The record ids `docs/decisions/` actually holds. Count-floored."""
    ids = {m.group(1) for f in os.listdir(os.path.join(ROOT, "docs", "decisions"))
           for m in [re.match(r"^(\d{4})-", f)] if m}
    if not ids:
        raise Floor("parsed 0 record ids from docs/decisions/ — the id extractor is broken")
    return ids


def cites(body: str, ids: set[str]) -> tuple[bool, bool]:
    """`(names a decision record, names a task-leaf id)` for one section body."""
    hit = bool(DECISION_PATH_RE.search(body)) or any(
        t in ids for t in DECISION_TICK_RE.findall(body))
    return hit, bool(LEAF_RE.search(body))


def profile() -> dict:
    text = read(SUBJECT)
    preamble, parts = split_sections(text)
    all_tracked = tracked()
    corpora = build_corpora(all_tracked)
    ids = decision_ids()

    per_class: dict[str, dict] = {
        c: {"n": 0, "bytes": 0, "lines": 0, "text": [], "cite_decision": 0,
            "cite_leaf": 0, "cite_neither": 0} for c in CLASSES
    }
    sections = []
    for heading, body in parts:
        cls = classify(heading)
        m = measure(body)
        d, l = cites(body, ids)
        b = per_class[cls]
        b["n"] += 1
        b["bytes"] += m["bytes"]
        b["lines"] += m["lines"]
        b["text"].append(body)
        b["cite_decision"] += int(d)
        b["cite_leaf"] += int(l and not d)
        b["cite_neither"] += int(not d and not l)
        sections.append({"heading": heading[3:].strip(), "class": cls, **m,
                         "cites_decision": d, "cites_leaf": l})

    total = len(text.encode())
    acc = len(preamble.encode()) + sum(b["bytes"] for b in per_class.values())
    if acc != total:
        raise Floor(f"class byte sum {acc} != subject {total} — a section was dropped")

    residue = {}
    for cls, b in per_class.items():
        if not b["n"]:
            continue
        subject_words = words("\n".join(b["text"]))
        if not subject_words:
            raise Floor(f"class {cls} tokenized to 0 words — the tokenizer is broken")
        rows = []
        for name, paths in corpora:
            left = subject_words - corpus_words(paths)
            rows.append({"corpus": name, "residue": len(left),
                         "pct": round(len(left) / len(subject_words) * 100, 1),
                         "anatomy": {k: len(v) for k, v in anatomy(left).items()},
                         "sample": sorted(left)[:12]})
        if rows[0]["residue"] != len(subject_words):
            raise Floor(f"class {cls}: the `nothing` corpus covered {len(subject_words) - rows[0]['residue']} "
                        "word(s) — the floored endpoint is not floored")
        residue[cls] = {"distinct_words": len(subject_words), "rows": rows}

    for b in per_class.values():
        b.pop("text")
    return {"subject": SUBJECT, "bytes": total, "preamble_bytes": len(preamble.encode()),
            "sections": len(parts), "per_class": per_class, "residue": residue,
            "section_list": sections}


def self_test() -> int:
    """Rung R1 (`0047`): constructed inputs and in-process rebinds — no file is touched, so
    `negative_control.sh`'s *the mutation never landed* cannot occur.

    `S1`-`S3` are the FLOORS, and a floor nobody can trip is a floor nobody has tested. `S4` is
    the discriminator: a classifier that returned one constant would pass every other row here.
    `S5` requires the LIVE subject to clear every floor before any constructed row is believed,
    which is the anti-vacuity discipline `roadmap_section_residue_probe.py` applies for the same
    reason.
    """
    rows: list[tuple[str, bool, str]] = []

    # S1 A LOSSY SPLIT FLOORS rather than silently shrinking a denominator.
    global SECTION_RE  # noqa: PLW0603 — the rebind IS the control
    keep = SECTION_RE
    try:
        SECTION_RE = re.compile(r"^## 2026-08", re.M)   # drops every other section
        try:
            split_sections("## a\nx\n## 2026-08-01 b\ny\n")
            rows.append(("S1  a lossy split FLOORS", False, "no Floor raised"))
        except Floor as exc:
            rows.append(("S1  a lossy split FLOORS", "LOSSY" in str(exc).upper(), str(exc)[:52]))
    finally:
        SECTION_RE = keep

    # S2 THE FLOORED ENDPOINT. `nothing` must cover nothing; a tokenizer that returned the empty
    # set would make every residue read 0 % and look like total recovery.
    empty_cover = words("## 2026-08-01 alpha\nbeta gamma\n") - corpus_words([])
    rows.append(("S2  the `nothing` corpus covers NOTHING",
                 empty_cover == words("## 2026-08-01 alpha\nbeta gamma\n") and bool(empty_cover),
                 f"{len(empty_cover)} word(s) survive"))

    # S3 AN EMPTY layer-C CORPUS FLOORS: `.9` names docs/decisions/ specifically, so measuring
    # against nothing and reporting a number would answer a different question.
    try:
        build_corpora(["README.md"])
        rows.append(("S3  an empty docs/decisions/ FLOORS", False, "no Floor raised"))
    except Floor as exc:
        rows.append(("S3  an empty docs/decisions/ FLOORS", "docs/decisions/" in str(exc),
                     str(exc)[:52]))

    # S4 THE CLASSIFIER DISCRIMINATES. Three constructed headings, three different classes --
    # a classifier narrowed to a constant passes none of this.
    got = (classify("## 2026-08-19 — an entry"),
           classify("## Something old (2026-04-16)"),
           classify("## Calibration notes"))
    rows.append(("S4  the classifier gives 3 headings 3 classes",
                 got == ("dated_heading", "dated_in_title", "topical_accumulator"),
                 " / ".join(got)))

    # S4b A CITATION MUST RESOLVE. A bare four-digit token that is not a record id is a number,
    # and accepting it over-counted this instrument's own published figure by one section.
    ids = {"0086"}
    resolved = cites("see `0086` for the ruling", ids)[0]
    bogus = cites("a budget of `1000` nodes", ids)[0]
    path = cites("docs/decisions/0086-a-health-target.md", ids)[0]
    rows.append(("S4b a citation RESOLVES, a bare number does not",
                 resolved and path and not bogus,
                 f"tick-id {resolved} / path {path} / bare-number {bogus}"))

    # S5 THE LIVE SUBJECT CLEARS EVERY FLOOR, so the rows above are about an instrument that
    # works in service and not only on a fixture.
    try:
        live = profile()
        s5 = (live["sections"] > 0 and live["bytes"] > 0
              and set(live["residue"]) <= set(CLASSES) and bool(live["residue"]))
        why = f"{live['sections']} section(s), {len(live['residue'])} class(es) measured"
    except Floor as exc:
        s5, why = False, str(exc)[:52]
    rows.append(("S5  the LIVE subject clears every floor", s5, why))

    print("development-notes-residue --self-test: rung R1, constructed inputs, in-process rebind")
    failed = 0
    for name, ok, why in rows:
        failed += (not ok)
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<44} {why}")
    print(f"development-notes-residue --self-test: {len(rows)} row(s), {failed} failed")
    return 0 if not failed else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0],
                                formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--worst", type=int, default=6, help="show N largest sections per class")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    try:
        prof = profile()
    except Floor as exc:
        print(f"development-notes-residue: FLOOR: {exc}", file=sys.stderr)
        return EXIT_FLOOR

    if args.json:
        json.dump(prof, sys.stdout, indent=2, sort_keys=True)
        print()
        return EXIT_OK

    t = prof["bytes"]
    print(f"development-notes-residue: {SUBJECT} — {t:,} B, {prof['sections']} section(s), "
          f"preamble {prof['preamble_bytes']:,} B")
    print("\nCOMPOSITION  (class derived from each heading; partition-floored against the file)")
    print(f"  {'class':<22}{'n':>5}{'bytes':>12}{'share':>8}{'lines':>8}"
          f"{'cite:dec':>10}{'cite:leaf':>10}{'neither':>9}")
    for c in CLASSES:
        b = prof["per_class"][c]
        print(f"  {c:<22}{b['n']:>5}{b['bytes']:>12,}{b['bytes']/t*100:>7.1f}%{b['lines']:>8,}"
              f"{b['cite_decision']:>10}{b['cite_leaf']:>10}{b['cite_neither']:>9}")
    print("  an ENTRY carries its own boundary (its date); an ACCUMULATOR carries none, which is")
    print("  why `current_window` and `seal_boundary` have no answer on this surface today.")

    print("\nRESIDUE  (distinct words surviving each widening corpus; the subject is excluded)")
    for c in CLASSES:
        if c not in prof["residue"]:
            continue
        r = prof["residue"][c]
        print(f"  {c}  —  {r['distinct_words']:,} distinct word(s)")
        print(f"    {'corpus':<22}{'residue':>9}{'pct':>8}   {'ident':>6}{'numeric':>9}{'prose':>7}")
        for row in r["rows"]:
            a = row["anatomy"]
            print(f"    {row['corpus']:<22}{row['residue']:>9,}{row['pct']:>7.1f}%   "
                  f"{a['identifier']:>6}{a['numeric']:>9}{a['prose']:>7}")
        tail = r["rows"][-1]
        print(f"    what survives EVERYTHING: {', '.join(tail['sample']) or '(nothing)'}")

    print("\nLARGEST SECTIONS PER CLASS")
    for c in CLASSES:
        rows = sorted((s for s in prof["section_list"] if s["class"] == c),
                      key=lambda s: -s["bytes"])[:args.worst]
        if not rows:
            continue
        print(f"  {c}")
        for s in rows:
            flag = "dec" if s["cites_decision"] else ("leaf" if s["cites_leaf"] else "—")
            print(f"    {s['bytes']:>9,} B {s['lines']:>5} ln  {flag:>4}  {s['heading'][:62]}")

    print("\nA RESIDUE SIZES A CANDIDATE AND DOES NOT RULE ON ONE. `-2.27` read 0.0 % over the task")
    print("index rows and they still held unique content — the ORDER, which is in no word. Here the")
    print("equivalents are the CHRONOLOGY of an ordered ledger and the REJECTED ALTERNATIVE, whose")
    print("value is that it was not taken and which therefore has no successor record to recover from.")
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
