#!/usr/bin/env python3
"""An IGNORED file that a published claim cites as its producer — `CLAIM_VERIFICATION.md` §7 item 3.

`CLAIM-VERIFICATION-ADOPTION.1b`. The standard's third adoption step is one command and one
verdict: *"run your VCS's ignored-file listing over scratch/output paths. Anything there
that produced a PUBLISHED number is a leg-3 breach."* This is that step, made re-runnable.

THE UNIVERSE IS DERIVED, NEVER LISTED — `git ls-files --others --ignored --exclude-standard`,
so a new ignored directory is in scope the day it appears and no `.gitignore` edit can move
anything out of view. Script-shaped means `.py` / `.sh` / `.pl` / `.awk`: the kinds this
repository actually runs.

THIS IS THE COMPLEMENT OF `claim_leg_census.py`, NOT A SECOND COPY OF IT, and the pairing is
the point. That census walks the **claims** and asks what they cite; this one walks the
**scratch** and asks what cites it. A producer that a claim names and that has never existed
anywhere is caught there; a producer that exists *right now* in an ignored directory is
invisible there — its basename simply fails to resolve — and is caught here, with the file
still sitting on disk to be promoted. `.cache/book_link_controls.sh` is exactly that case:
`claim_leg_census.py` reports it as a never-existing citation, and only this sweep can say
*it is right here, un-promoted.*

A BASENAME THAT IS ALSO A TRACKED FILE IS EXCLUDED, and that is correctness rather than
convenience. If `scripts/foo.py` is tracked and `.cache/foo.py` also exists, a claim citing
`foo.py` cites the tracked one — `claim_leg_census.py` already scores it `tracked` — and
flagging the ignored twin would manufacture a breach out of a filename collision.

THE CITATION LEG IS AN OVER-COUNT AND THE DIRECTION IS DELIBERATE. Matching is by basename
over tracked `*.md`, so a generic name (`probe.sh`, `repro.sh`) can match prose about
something else. The bias therefore reports MORE candidate breaches than exist, which argues
*against* the comfortable reading — the opposite direction to the one `TOOLBOX.md` §11
records going wrong. Hence: **candidates, not verdicts.** Every hit is printed with the file
and node that cites it so a reader can settle it in one look.

FLOORS at **exit 2**, because an extractor that matches nothing reads exactly like a clean
repository (`TOOLBOX.md` §7): an empty ignored listing, no script-shaped member, no tracked
`*.md` corpus, or no published claim each abort by name.

NOT A GATE. The exit code is instrument health. A repository with ten cited scratch
producers prints at exit 0 — the disposition is the owning leaf's, not a commit's.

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
sys.path.insert(0, os.path.join(ROOT, "scripts"))

import claim_leg_census as clc               # noqa: E402  fields() + tree_files, reused
import frontier_integrity as fi              # noqa: E402

SCRIPT_SUFFIXES = (".py", ".sh", ".pl", ".awk")


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def ignored_files() -> list[str]:
    """Every IGNORED file, from git itself — the standard's own §7 item 3 command."""
    return [p for p in sh("git", "ls-files", "--others", "--ignored",
                          "--exclude-standard").splitlines() if p]


def tracked_docs() -> list[str]:
    """The corpus a published claim can live in: every tracked markdown file."""
    return [p for p in sh("git", "ls-files").splitlines() if p.endswith(".md")]


def tracked_basenames() -> set[str]:
    return {os.path.basename(p) for p in sh("git", "ls-files").splitlines() if p}


def citations(names: set[str], docs: list[str]) -> dict[str, list[tuple[str, int]]]:
    """Which tracked `*.md` cite each basename, with the line number. One pass per file."""
    if not names:
        return {}
    pat = re.compile("|".join(re.escape(n) for n in sorted(names)))
    hits: dict[str, list[tuple[str, int]]] = {n: [] for n in names}
    for doc in docs:
        with open(os.path.join(ROOT, doc), encoding="utf-8", errors="replace") as fh:
            for lineno, line in enumerate(fh, 1):
                for m in pat.finditer(line):
                    hits[m.group(0)].append((doc, lineno))
    return hits


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def census(ignored: list[str], docs: list[str], tracked_bases: set[str],
           published: int) -> dict:
    """`tracked_bases` is a set of BASENAMES, not paths — see `tracked_basenames()`."""
    if not ignored:
        raise Floor("the ignored-file listing is empty — `git ls-files --others --ignored` "
                    "returned nothing, so this sweep would report a clean tree vacuously")
    if not docs:
        raise Floor("no tracked *.md — the citation corpus is empty and every candidate "
                    "would read as uncited")
    if not tracked_bases:
        raise Floor("the tracked-file universe is empty — the collision exclusion below "
                    "would then exclude nothing and every twin would be a false breach")
    if not published:
        raise Floor("no published claim exists — there is nothing for a producer to have "
                    "produced, so a zero here means nothing")

    shaped = [p for p in ignored if p.endswith(SCRIPT_SUFFIXES)]
    if not shaped:
        raise Floor(f"{len(ignored)} ignored file(s) and none is script-shaped — the "
                    "suffix filter is broken, not the repository")

    collide = [p for p in shaped if os.path.basename(p) in tracked_bases]
    candidates = [p for p in shaped if os.path.basename(p) not in tracked_bases]

    hits = citations({os.path.basename(p) for p in candidates}, docs)
    cited, uncited = [], []
    for p in sorted(candidates):
        where = hits.get(os.path.basename(p), [])
        (cited if where else uncited).append({"path": p, "cited_by": where})

    tops: dict[str, int] = {}
    for p in candidates:
        tops[p.split("/")[0]] = tops.get(p.split("/")[0], 0) + 1

    return {
        "ignored": len(ignored),
        "script_shaped": len(shaped),
        "collisions": len(collide),
        "candidates": len(candidates),
        "cited": cited,
        "uncited": uncited,
        "by_top_level": tops,
        "docs": len(docs),
        "published_claims": published,
    }


def report(res: dict) -> None:
    print(f"untracked-producers: {res['ignored']} ignored file(s), "
          f"{res['script_shaped']} script-shaped, {res['collisions']} excluded as a "
          f"tracked-basename collision ⇒ {res['candidates']} candidate(s); corpus "
          f"{res['docs']} tracked *.md over {res['published_claims']} published claim(s)")
    print()
    print("== CANDIDATES BY TOP-LEVEL DIRECTORY ==")
    for top, n in sorted(res["by_top_level"].items(), key=lambda kv: -kv[1]):
        print(f"  {top:<20} {n:>4}")
    print()
    print(f"== CITED BY A TRACKED DOCUMENT == ({len(res['cited'])} — §7 item 3's breach "
          "class. CANDIDATES, NOT VERDICTS: basename matching over-counts by design)")
    for row in res["cited"]:
        where = row["cited_by"]
        first = ", ".join(f"{d}:{n}" for d, n in where[:3])
        more = f" (+{len(where) - 3} more)" if len(where) > 3 else ""
        print(f"  {row['path']}")
        print(f"      cited at {first}{more}")
    if not res["cited"]:
        print("  (none)")
    print()
    print(f"== UNCITED == ({len(res['uncited'])} — scratch nothing published depends on; "
          "no leg-3 exposure, and NOT a cleanup instruction)")
    print()
    print("NOT A GATE: the exit code is instrument health, never the repository's "
          "compliance.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed inputs and in-process rebinding, so nothing is mutated on
    disk and `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE REAL REPOSITORY FIRST (§7's saturated-instrument trap).
    try:
        live = census(ignored_files(), tracked_docs(), tracked_basenames(),
                      len(clc.fields(fi.tree_files())))
        row("S0", live["candidates"] > 0, "the live repository clears every floor")
    except Floor as exc:
        row("S0", False, f"the live repository trips a floor: {exc}")

    DOCS = ["docs/tasks/T.md"]
    # BASENAMES, matching what `tracked_basenames()` hands the production path.
    # An earlier fixture passed full paths here and rows S3/S4 FAILED rather than passing
    # — a control catching its own divergence from the call path it exists to model.
    TRACKED = {"frontier_integrity.py", "T.md"}
    IGN = [".cache/ghost_producer.py", ".cache/quiet.sh",
           ".cache/frontier_integrity.py", "target/x/build.sh"]

    real_cit = citations

    def stub(text: str):
        def _c(names, docs):
            hits = {n: [] for n in names}
            for n in names:
                if n in text:
                    hits[n].append(("docs/tasks/T.md", 1))
            return hits
        return _c

    try:
        # S1 — a candidate NAMED by a tracked document is the breach class.
        globals()["citations"] = stub("measured with ghost_producer.py")
        r = census(IGN, DOCS, TRACKED, 5)
        cited = {c["path"] for c in r["cited"]}
        row("S1", cited == {".cache/ghost_producer.py"},
            "a cited scratch producer ⇒ `cited`, and only that one")

        # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): the same corpus with the
        # name removed must move it to `uncited`. A predicate that still fires is matching
        # prose rather than the basename.
        globals()["citations"] = stub("measured with an ad-hoc script")
        r2 = census(IGN, DOCS, TRACKED, 5)
        row("S2", not r2["cited"] and len(r2["uncited"]) == r2["candidates"],
            "subject deleted ⇒ every candidate `uncited`")

        # S3 — THE COLLISION EXCLUSION, which is correctness and not tidiness. The ignored
        # twin of a TRACKED basename must never be a candidate at all.
        row("S3", r["collisions"] == 1
            and ".cache/frontier_integrity.py" not in
            {c["path"] for c in r["cited"]} | {u["path"] for u in r["uncited"]},
            "an ignored twin of a tracked basename is excluded, not flagged")

        # S4 — and the exclusion must track the TREE, not a hardcoded name: with the
        # tracked set swept, the same twin becomes an ordinary candidate.
        globals()["citations"] = stub("measured with ghost_producer.py")
        r4 = census(IGN, DOCS, {"T.md"}, 5)
        row("S4", r4["collisions"] == 0 and r4["candidates"] == r["candidates"] + 1,
            "tracked set swept ⇒ the twin becomes a candidate (the exclusion is live)")

        # S5 — the universe is the IGNORED listing, so a build-tree script is in scope and
        # reported under its own top-level rather than silently dropped.
        row("S5", r["by_top_level"].get("target") == 1,
            "an ignored build-tree script is in the universe, bucketed by top level")

        # F1..F4 — every floor by name, at exit 2 rather than a verdict.
        for rid, args, why in (
            ("F1", ([], DOCS, TRACKED, 5), "empty ignored listing"),
            ("F2", (IGN, [], TRACKED, 5), "empty *.md corpus"),
            ("F3", (IGN, DOCS, set(), 5), "empty tracked universe"),
            ("F4", (IGN, DOCS, TRACKED, 0), "zero published claims"),
            ("F5", ([".cache/notes.txt"], DOCS, TRACKED, 5), "no script-shaped member"),
        ):
            try:
                census(*args)
                row(rid, False, f"{why} ⇒ floor did NOT fire")
            except Floor:
                row(rid, True, f"{why} ⇒ floor fires")
    finally:
        globals()["citations"] = real_cit

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"untracked-producers --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census(ignored_files(), tracked_docs(), tracked_basenames(),
                     len(clc.fields(fi.tree_files())))
    except Floor as exc:
        print(f"untracked-producers: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
