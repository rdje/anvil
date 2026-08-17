#!/usr/bin/env python3
"""What is `ROADMAP.md` MADE OF, and how much of a closed phase could the tree already tell you?

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` *Choose the storage topology from the information role*
rule 5 says content already present in a richer canonical source is **proved duplicate, then
removed with a link** — two acts, in that order. This instrument performs the first act for
`ROADMAP.md`, whose aggregate is **662 B past its inclusive ceiling** and whose largest
section is nearly half the file. The ruling and the removal are
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.11a` and `-3.11b`.

THREE LEGS, NEVER SUMMED
------------------------
**COMPOSITION** — every top-level section with its three axes, its share, and a class DERIVED
from its own heading rather than from a list here: a numbered phase is `closed_phase` when its
heading says `(done)` and `open_phase` otherwise, and everything else — the owner-directed lane
registers, `Non-goals`, the delivered banner — is `other`. The classes are not equivalent
subjects and a ruling that treats them alike is answering a question the file does not pose.
It is **partition-floored**: the sections plus the preamble must reproduce the file byte for
byte, so a section the splitter drops cannot hide inside a comfortable percentage.

**RESIDUE** — for each `closed_phase`, the distinct words surviving each of five widening
corpora, ordered by **where the contract says the content belongs** rather than by convenience:
nothing (the floored endpoint — it must cover *nothing*), the task files the section itself
LINKS TO, every task file, plus `docs/decisions/`, plus `book/src/`, then every tracked file.
Reported with an **anatomy**, because `.8a` read 37.1 % and concluded *seal* while `.8a2`
bucketed the same residue and reversed it: a percentage answers *how much*, only an anatomy
answers *what would be lost*, and only the second licenses an operation.

**STALE CLAIMS** — lines inside a `(done)` section that assert, in the present tense, that the
work is not finished. These are **CANDIDATES, never a defect count** (`pinned_git_tally_census.py`'s
discipline): the predicate is lexical, and `0054`/`0075` measured what a lexical predicate over
prose is worth. Each hit is printed with its line so a reader judges it. The leg exists because
this is the class a residue percentage is **structurally blind to** — a contradiction is a
property of two statements' *relation* and of no word — and `COMMIT.md` step 6 makes this file
the canonical phase status, so a stale in-progress claim inside a closed phase is a defect in
the one document that is supposed to settle the question.

WHAT A LOW RESIDUE DOES NOT LICENSE
-----------------------------------
`-2.27` read **0.0 % residue** over `docs/TASK_TREE.md`'s index rows and the table still carried
unique content — the **ORDER**, a property of the sequence and of no word. `ROADMAP.md`'s
equivalents are named in `-3.11a`'s acceptance and are not measurable here: the phase STATUS
label, the exit criteria, the closure argument, and the phase-to-task-tree mapping. **This
instrument sizes a candidate; it does not rule on one.**

NOT A GATE. The exit code is instrument health: a section that is 100 % duplicate prints at
**0**, and a tripped floor is **2**. Deterministic, read-only, path-agnostic (§4).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# ONE word normalizer and ONE residue anatomy in the repository, not three
# (`feedback_full_factorization`). The SUBJECT is new — a phase section, not a changelog
# entry or a metadata field — so this is a new instrument; both primitives are imported.
from changes_recoverability_probe import words  # noqa: E402
from last_updated_field_recoverability_probe import anatomy  # noqa: E402

SUBJECT = "ROADMAP.md"
SECTION_RE = re.compile(r"^## (.+)$")
PHASE_RE = re.compile(r"^Phase\b")
DONE_RE = re.compile(r"\(done\)\s*$")
LINK_RE = re.compile(r"\(docs/tasks/([A-Za-z0-9._-]+\.md)\)")

# A present-tense assertion that the work is unfinished. Deliberately NARROW: every
# alternative below is a phrase a closed section has no business carrying, and the leg
# reports CANDIDATES rather than defects precisely because the predicate is lexical.
STALE_RE = re.compile(
    r"\b(?:still\s+remains?\s+in\s+progress"
    r"|remains?\s+in\s+progress"
    r"|is\s+still\s+open"
    r"|are\s+still\s+open"
    r"|not\s+yet\s+(?:landed|delivered|implemented|closed))\b",
    re.I,
)

LAYERS = ("none", "linked_trees", "all_tasks", "+decisions", "+book", "tracked")

EXIT_OK, EXIT_FLOOR = 0, 2


class Floor(Exception):
    """A floor tripped: the instrument is broken and its numbers mean nothing."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def read(rel: str) -> str:
    with open(os.path.join(ROOT, rel), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def split_sections(text: str) -> tuple[str, list[tuple[str, str]]]:
    """(preamble, [(heading, body-including-heading)]) — a PARTITION of the file.

    Returned as a partition rather than as a lookup so the caller can floor on it: the
    preamble plus every section must reproduce the input byte for byte. A splitter that
    silently drops a section would otherwise shrink the denominator of every percentage
    below it, which is the one failure a residue report cannot show on its face.
    """
    lines = text.split("\n")
    starts = [i for i, l in enumerate(lines) if SECTION_RE.match(l)]
    if not starts:
        return text, []
    preamble = "\n".join(lines[: starts[0]])
    bounds = starts + [len(lines)]
    out = []
    for a, b in zip(starts, bounds[1:]):
        heading = SECTION_RE.match(lines[a]).group(1).strip()
        out.append((heading, "\n".join(lines[a:b])))
    return preamble, out


def classify(heading: str) -> str:
    """Derived from the heading's own words — never a list of section names kept here."""
    if PHASE_RE.match(heading):
        return "closed_phase" if DONE_RE.search(heading) else "open_phase"
    return "other"


def measure(body: str) -> dict:
    raw = body.encode()
    lines = body.split("\n")
    return {"bytes": len(raw), "lines": len(lines),
            "max_line_bytes": max((len(l.encode()) for l in lines), default=0)}


def tracked() -> list[str]:
    return [p for p in sh("git", "ls-files").splitlines() if p]


def corpus_words(paths: list[str]) -> set[str]:
    out: set[str] = set()
    for p in paths:
        try:
            out |= words(read(p))
        except OSError:
            continue
    return out


def build_corpora(subject: str, all_tracked: list[str]) -> dict[str, list[str]]:
    """The five widening corpora. THE SUBJECT IS EXCLUDED FROM EVERY ONE OF THEM.

    A surface that covers itself makes the residue 0 by construction — the trap
    `last_updated_field_recoverability_probe.py` names in its own layer list — so
    `ROADMAP.md` never appears below, and `--self-test` row `E1` proves the exclusion is
    live rather than assumed by putting the subject back and requiring the residue to
    collapse to zero.
    """
    tasks = [p for p in all_tracked if p.startswith("docs/tasks/") and p.endswith(".md")]
    decisions = [p for p in all_tracked if p.startswith("docs/decisions/") and p.endswith(".md")]
    book = [p for p in all_tracked if p.startswith("book/src/") and p.endswith(".md")]
    everything = [p for p in all_tracked
                  if p != subject and p.endswith((".md", ".rs", ".py", ".sh", ".json"))]
    return {"none": [], "all_tasks": tasks, "+decisions": tasks + decisions,
            "+book": tasks + decisions + book, "tracked": everything}


def linked_trees(body: str, all_tracked: list[str]) -> list[str]:
    """The task files this section itself links to — the contract's OWN pointer.

    Read from the section rather than from a mapping table here, so a phase that names a
    different tree tomorrow is measured against that tree without an edit
    (`0033`: the section is the authority for what it points at).
    """
    wanted = {f"docs/tasks/{m}" for m in LINK_RE.findall(body)}
    return sorted(wanted & set(all_tracked))


def profile(subject: str = SUBJECT) -> dict:
    text = read(subject)
    preamble, sections = split_sections(text)
    if not sections:
        raise Floor(f"{subject} yielded 0 top-level sections — the splitter is broken")
    rebuilt = "\n".join([preamble] + [b for _, b in sections]) if preamble else \
        "\n".join(b for _, b in sections)
    if rebuilt != text:
        raise Floor(f"{subject}'s sections do not reproduce the file — the split is lossy")
    all_tracked = tracked()
    if not all_tracked:
        raise Floor("git ls-files returned nothing — not a repository checkout?")
    corpora = build_corpora(subject, all_tracked)
    blobs = {name: corpus_words(paths) for name, paths in corpora.items()}

    rows = []
    for heading, body in sections:
        kind = classify(heading)
        row = {"heading": heading, "kind": kind, **measure(body)}
        if kind == "closed_phase":
            w = words(body)
            if not w:
                raise Floor(f"section {heading!r} yielded 0 words — the tokenizer is broken")
            linked = linked_trees(body, all_tracked)
            per = {"linked_trees": len(w - corpus_words(linked))}
            for name in ("none", "all_tasks", "+decisions", "+book", "tracked"):
                per[name] = len(w - blobs[name])
            if per["none"] != len(w):
                raise Floor("the `none` corpus covered something — the endpoint is not empty")
            row.update({"words": len(w), "residue": per, "linked": linked,
                        "surviving": sorted(w - blobs["tracked"])})
        row["stale"] = [(i + 1, l.strip()) for i, l in enumerate(body.split("\n"))
                        if kind == "closed_phase" and STALE_RE.search(l)]
        rows.append(row)
    if not any(r["kind"] == "closed_phase" for r in rows):
        raise Floor(f"{subject} declares no `(done)` phase section — nothing to measure")
    return {"subject": subject, "file": measure(text), "preamble_bytes": len(preamble.encode()),
            "sections": rows}


# ------------------------------------------------------------------------------ report


def report(prof: dict) -> None:
    f = prof["file"]
    print(f"SUBJECT   {prof['subject']}  {f['bytes']:,} B / {f['lines']:,} lines / "
          f"{f['max_line_bytes']:,} B widest line")
    print()
    print("COMPOSITION   class DERIVED from each heading; the split is floored to reproduce "
          "the file")
    print(f"  {'SECTION':<52}{'CLASS':<14}{'BYTES':>9}{'LINES':>7}{'MAXLN':>7}{'SHARE':>8}")
    for r in sorted(prof["sections"], key=lambda r: -r["bytes"]):
        print(f"  {r['heading'][:50]:<52}{r['kind']:<14}{r['bytes']:>9,}{r['lines']:>7,}"
              f"{r['max_line_bytes']:>7,}{r['bytes'] / f['bytes'] * 100:>7.1f}%")
    tally: dict[str, list[int]] = {}
    for r in prof["sections"]:
        t = tally.setdefault(r["kind"], [0, 0])
        t[0] += 1
        t[1] += r["bytes"]
    print("  " + " · ".join(f"{k} {n} section(s), {b:,} B" for k, (n, b) in sorted(tally.items()))
          + f" · preamble {prof['preamble_bytes']:,} B")

    closed = [r for r in prof["sections"] if r["kind"] == "closed_phase"]
    print()
    print("RESIDUE   distinct words surviving each widening corpus — the SUBJECT is excluded "
          "from every one")
    print(f"  {'SECTION':<52}{'WORDS':>7}" + "".join(f"{n:>13}" for n in LAYERS))
    agg = {n: 0 for n in LAYERS}
    total_words = 0
    for r in sorted(closed, key=lambda r: -r["bytes"]):
        line = f"  {r['heading'][:50]:<52}{r['words']:>7}"
        for n in LAYERS:
            line += f"{r['residue'][n]:>13}"
            agg[n] += r["residue"][n]
        total_words += r["words"]
        print(line)
    print(f"  {'ALL CLOSED PHASES':<52}{total_words:>7}"
          + "".join(f"{agg[n]:>13}" for n in LAYERS))
    print("  " + "  ".join(f"{n} {agg[n] / total_words * 100:.1f}%" for n in LAYERS))

    surviving = sorted({w for r in closed for w in r["surviving"]})
    buckets = anatomy(set(surviving))
    print()
    print(f"ANATOMY   of the {len(surviving)} word(s) surviving EVERY corpus — a percentage "
          "answers `how much`, only this answers `what would be lost`")
    for kind in ("identifier", "numeric", "prose"):
        got = buckets[kind]
        print(f"  {kind:<12}{len(got):>4}  {', '.join(got[:24]) or '—'}")

    stale = [(r["heading"], hits) for r in prof["sections"] if r["stale"] for hits in [r["stale"]]]
    scanned = sum(r["lines"] for r in closed)
    print()
    print(f"STALE CLAIMS   present-tense unfinished-work assertions inside a `(done)` section, "
          f"over {scanned:,} line(s)")
    if not stale:
        print("  none — and a zero here is a reading about TODAY, not a property of the file")
    for heading, hits in stale:
        for lineno, text in hits:
            print(f"  {heading[:44]:<46} +{lineno:<5} {text[:96]}")
    print("  CANDIDATES, never a defect count: the predicate is lexical and `0054`/`0075` "
          "measured what that is worth. Classification belongs to the owning leaf.")
    print()
    print("NOT A GATE — the exit code is instrument health. A section that is 100 % duplicate "
          "prints at 0; a tripped floor is 2.")
    print("A LOW RESIDUE DOES NOT LICENSE A REMOVAL: `-2.27` read 0.0 % over a table that "
          "still held its ORDER. See this file's docstring.")


# --------------------------------------------------------------------------- self-test


FIXTURE = """intro paragraph

## Phase 7 — Widgets (done)

The widget lane landed with sprockets and grommets.

## Phase 8 — Gizmos

Gizmos remain in progress and are not yet landed.

## Non-goals

Nothing here is a phase.
"""


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name, ok, note=""):
        rows.append((name, bool(ok), note))

    # S0 — THE LIVE TREE FIRST (TOOLBOX.md §7's saturated-instrument trap): every floor must
    # be clear on the real subject before any constructed row is readable.
    try:
        live = profile()
        closed = [r for r in live["sections"] if r["kind"] == "closed_phase"]
        row("S0  the LIVE subject clears every floor", bool(closed) and live["file"]["bytes"] > 0,
            f"{len(live['sections'])} section(s), {len(closed)} closed phase(s)")
    except Floor as exc:
        live, closed = None, []
        row("S0  the LIVE subject clears every floor", False, str(exc)[:80])

    # S1 — the split is a PARTITION. Asserted against the live file, not the fixture: a
    # constructed input the splitter was written for cannot show a real lossy split.
    if live:
        text = read(SUBJECT)
        pre, secs = split_sections(text)
        rebuilt = "\n".join([pre] + [b for _, b in secs])
        row("S1  sections + preamble reproduce the file", rebuilt == text,
            f"{len(rebuilt)} vs {len(text)} chars")
    else:
        row("S1  sections + preamble reproduce the file", False, "S0 floored")

    # S2 — CLASSIFICATION is derived from the heading, and all three verdicts are reachable.
    got = [classify(h) for h, _ in split_sections(FIXTURE)[1]]
    row("S2  classify reaches all three verdicts", got == ["closed_phase", "open_phase", "other"],
        str(got))

    # S3 — a lossy split FLOORS rather than shrinking a denominator silently.
    real = split_sections

    def lossy(text):
        pre, secs = real(text)
        return pre, secs[:-1]

    globals()["split_sections"] = lossy
    try:
        profile()
        row("S3  a lossy split FLOORS", False, "no Floor raised")
    except Floor as exc:
        row("S3  a lossy split FLOORS", "lossy" in str(exc), str(exc)[:60])
    finally:
        globals()["split_sections"] = real

    # S4 — the STALE predicate fires on the live phrasing and stays silent on the past tense.
    row("S4  stale predicate fires on the live phrasing",
        bool(STALE_RE.search("**Phase 4 still remains in progress** because the phase is")))
    row("S4b …and is silent on a past-tense near-miss",
        not STALE_RE.search("The work that remained in progress at closure is recorded there."))

    # E1 — THE SUBJECT'S EXCLUSION IS LIVE, not assumed. Put `ROADMAP.md` back into the widest
    # corpus and every residue must collapse to zero, because a surface always covers itself.
    if live:
        all_tracked = tracked()
        with_self = [p for p in all_tracked if p.endswith((".md", ".rs", ".py", ".sh", ".json"))]
        blob = corpus_words(with_self)
        left: set[str] = set()
        for r in closed:
            body = next(b for h, b in split_sections(read(SUBJECT))[1] if h == r["heading"])
            left |= words(body) - blob
        row("E1  including the subject collapses residue to 0", not left,
            f"{len(left)} word(s) survived a corpus containing the subject")
    else:
        row("E1  including the subject collapses residue to 0", False, "S0 floored")

    # E2 — the `none` endpoint covers NOTHING, which is what makes every other column a
    # comparison rather than a coincidence.
    if closed:
        row("E2  the `none` corpus covers nothing",
            all(r["residue"]["none"] == r["words"] for r in closed),
            f"{len(closed)} closed phase(s) checked")
    else:
        row("E2  the `none` corpus covers nothing", False, "S0 floored")

    print("roadmap-section-residue --self-test: rung-R1 rows (constructed input and in-process "
          "rebinding, so `exit 9` cannot occur)")
    failed = 0
    for name, ok, note in rows:
        if not ok:
            failed += 1
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<48} {note}")
    print(f"roadmap-section-residue --self-test: {len(rows)} row(s), {failed} failed")
    return EXIT_OK if failed == 0 else 1


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true", help="emit the profile as JSON")
    ap.add_argument("--self-test", action="store_true", help="run the rung-R1 rows")
    ap.add_argument("--subject", default=SUBJECT, help="the document to profile")
    args = ap.parse_args()
    try:
        if args.self_test:
            return self_test()
        prof = profile(args.subject)
    except Floor as exc:
        print(f"roadmap-section-residue: FLOOR: {exc}", file=sys.stderr)
        print("roadmap-section-residue: exit 2 — the instrument is broken and its numbers "
              "mean nothing; this is NOT a finding about the repository.", file=sys.stderr)
        return EXIT_FLOOR
    if args.json:
        json.dump(prof, sys.stdout, indent=2, sort_keys=True)
        print()
    else:
        report(prof)
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
